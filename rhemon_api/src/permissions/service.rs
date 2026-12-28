// SPDX-License-Identifier: AGPL-3.0-only

use std::collections::HashMap;

use serde_json::json;
use sqlx::{PgConnection, PgExecutor, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{
    authority::Authority,
    catalog::{CommunityPermission, PlatformPermission},
    models::{GrantHolderView, IdentityGrantView, RoleReference, RoleView},
    repository,
    roles::{CommunityId, RoleId, RoleScope, SystemRole},
};
use crate::{
    accounts::{IdentityId, find_identity, find_verified_user},
    audit::{AuditEvent, record_audit_event},
    pagination::{PageSize, TimestampCursor},
};

const IDENTITY_TARGET: &str = "identity";

#[derive(Debug, thiserror::Error)]
pub enum RoleError {
    #[error("you do not have the permissions required for this action")]
    PermissionDenied,
    #[error("the account holds an equal or higher role")]
    TargetRank,
    #[error("the platform owner cannot be changed this way")]
    OwnerProtected,
    #[error("no platform owner is set; run `rhemon_api set-platform-owner` first")]
    PlatformOwnerMissing,
    #[error("this role cannot be assigned or removed by you")]
    RoleNotAssignable,
    #[error("the role does not exist")]
    RoleNotFound,
    #[error("the account or bot does not exist")]
    IdentityNotFound,
    #[error("the role is not assigned to this account or bot")]
    AssignmentNotFound,
    #[error("only verified accounts can hold roles")]
    IdentityNotEligible,
    #[error("community roles need a community")]
    ScopeRequired,
    #[error("the community does not match the role or does not exist")]
    InvalidScope,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

pub(crate) async fn find_authority(
    executor: impl PgExecutor<'_>,
    identity_id: IdentityId,
) -> Result<Authority, sqlx::Error> {
    repository::find_authority(executor, identity_id).await
}

pub(crate) async fn find_authorities(
    executor: impl PgExecutor<'_>,
    identity_ids: &[Uuid],
) -> Result<HashMap<Uuid, Authority>, sqlx::Error> {
    repository::find_authorities(executor, identity_ids).await
}

pub(crate) fn may_manage_identity(
    actor_id: IdentityId,
    actor: &Authority,
    target_id: IdentityId,
    target: &Authority,
) -> bool {
    !target.is_owner() && actor_id != target_id && outranks(actor, target, None)
}

pub(crate) async fn authorize_platform(
    executor: impl PgExecutor<'_>,
    identity_id: IdentityId,
    accepted: &[PlatformPermission],
) -> Result<Authority, RoleError> {
    let authority = repository::find_authority(executor, identity_id).await?;
    require_platform(&authority, accepted)?;
    Ok(authority)
}

pub(crate) async fn authorize_platform_in_transaction(
    connection: &mut PgConnection,
    identity_id: IdentityId,
    accepted: &[PlatformPermission],
) -> Result<Authority, RoleError> {
    repository::share_role_changes_lock(connection).await?;
    authorize_platform(&mut *connection, identity_id, accepted).await
}

pub(crate) async fn authorize_in_community(
    executor: impl PgExecutor<'_>,
    identity_id: IdentityId,
    permission: CommunityPermission,
    community: CommunityId,
) -> Result<Authority, RoleError> {
    let authority = repository::find_authority(executor, identity_id).await?;
    if authority.holds_in_community(permission, community) {
        Ok(authority)
    } else {
        Err(RoleError::PermissionDenied)
    }
}

pub(crate) async fn authorize_in_community_in_transaction(
    connection: &mut PgConnection,
    identity_id: IdentityId,
    permission: CommunityPermission,
    community: CommunityId,
) -> Result<Authority, RoleError> {
    repository::share_role_changes_lock(connection).await?;
    authorize_in_community(&mut *connection, identity_id, permission, community).await
}

fn require_platform(
    authority: &Authority,
    accepted: &[PlatformPermission],
) -> Result<(), RoleError> {
    if authority.holds_any_platform(accepted) {
        Ok(())
    } else {
        Err(RoleError::PermissionDenied)
    }
}

pub(crate) struct AuthorityChange {
    transaction: Transaction<'static, Postgres>,
    actor: Option<IdentityId>,
    authority: Authority,
}

impl AuthorityChange {
    pub(crate) async fn begin(
        pool: &PgPool,
        actor: IdentityId,
        accepted: &[PlatformPermission],
    ) -> Result<Self, RoleError> {
        Self::begin_when(pool, actor, |authority| {
            authority.holds_any_platform(accepted)
        })
        .await
    }

    async fn begin_when(
        pool: &PgPool,
        actor: IdentityId,
        allowed: impl Fn(&Authority) -> bool,
    ) -> Result<Self, RoleError> {
        if !allowed(&repository::find_authority(pool, actor).await?) {
            return Err(RoleError::PermissionDenied);
        }
        let mut transaction = pool.begin().await?;
        repository::lock_role_changes(&mut transaction).await?;
        let authority = repository::find_authority(&mut *transaction, actor).await?;
        if !allowed(&authority) {
            return Err(RoleError::PermissionDenied);
        }
        Ok(Self {
            transaction,
            actor: Some(actor),
            authority,
        })
    }

    pub(crate) async fn begin_from_command_line(pool: &PgPool) -> Result<Self, RoleError> {
        let mut transaction = pool.begin().await?;
        repository::lock_role_changes(&mut transaction).await?;
        Ok(Self {
            transaction,
            actor: None,
            authority: Authority::default(),
        })
    }

    pub(crate) fn connection(&mut self) -> &mut PgConnection {
        &mut self.transaction
    }

    pub(crate) fn actor_authority(&self) -> Option<&Authority> {
        self.actor.map(|_| &self.authority)
    }

    pub(crate) async fn platform_owner(&mut self) -> Result<Option<IdentityId>, RoleError> {
        Ok(repository::find_platform_owner(self.connection()).await?)
    }

    pub(crate) async fn require_platform_owner(&mut self) -> Result<IdentityId, RoleError> {
        self.platform_owner()
            .await?
            .ok_or(RoleError::PlatformOwnerMissing)
    }

    pub(crate) async fn require_manageable_identity(
        &mut self,
        target: IdentityId,
    ) -> Result<(), RoleError> {
        self.require_manageable(target, None).await
    }

    async fn require_manageable(
        &mut self,
        target: IdentityId,
        community: Option<CommunityId>,
    ) -> Result<(), RoleError> {
        if self.platform_owner().await? == Some(target) {
            tracing::warn!(
                actor_id = ?self.actor,
                "refused a change aimed at the platform owner"
            );
            return Err(RoleError::OwnerProtected);
        }
        let Some(actor) = self.actor else {
            return Ok(());
        };
        if actor == target {
            return Err(RoleError::TargetRank);
        }
        let target_authority = repository::find_authority(self.connection(), target).await?;
        if outranks(&self.authority, &target_authority, community) {
            Ok(())
        } else {
            Err(RoleError::TargetRank)
        }
    }

    pub(crate) async fn record(
        &mut self,
        action: &'static str,
        target_type: &'static str,
        target_id: Uuid,
        mut details: serde_json::Value,
    ) -> Result<(), RoleError> {
        if self.actor.is_none()
            && let Some(details) = details.as_object_mut()
        {
            details.insert("source".to_owned(), "command_line".into());
        }
        let event = AuditEvent {
            actor: self.actor,
            action,
            target_type,
            target_id,
            details,
        };
        record_audit_event(self.connection(), event).await?;
        Ok(())
    }

    pub(crate) async fn commit(self) -> Result<(), RoleError> {
        self.transaction.commit().await?;
        Ok(())
    }
}

pub(crate) fn outranks(
    actor: &Authority,
    target: &Authority,
    community: Option<CommunityId>,
) -> bool {
    match community {
        Some(community) => actor.community_rank(community) > target.community_rank(community),
        None => actor.platform_rank() > target.platform_rank(),
    }
}

pub(crate) fn may_assign(
    actor: &Authority,
    role: SystemRole,
    community: Option<CommunityId>,
) -> bool {
    match role {
        SystemRole::PlatformAdmin => actor.holds_platform(PlatformPermission::PlatformStaffManage),
        SystemRole::PlatformModerator | SystemRole::CommunityAdmin => {
            actor.holds_platform(PlatformPermission::PlatformRolesAssign)
        }
        SystemRole::CommunityModerator => {
            actor.holds_platform(PlatformPermission::PlatformRolesAssign)
                || community.is_some_and(|community| {
                    actor.holds_in_community(CommunityPermission::CommunityRolesAssign, community)
                })
        }
        SystemRole::PlatformOwner | SystemRole::Member => false,
    }
}

pub(crate) fn may_revoke(
    actor: &Authority,
    role: SystemRole,
    community: Option<CommunityId>,
) -> bool {
    match role {
        SystemRole::PlatformAdmin => actor.holds_platform(PlatformPermission::PlatformStaffManage),
        SystemRole::PlatformModerator | SystemRole::CommunityAdmin => {
            actor.holds_platform(PlatformPermission::PlatformRolesRevoke)
        }
        SystemRole::CommunityModerator => {
            actor.holds_platform(PlatformPermission::PlatformRolesRevoke)
                || community.is_some_and(|community| {
                    actor.holds_in_community(CommunityPermission::CommunityRolesAssign, community)
                })
        }
        SystemRole::PlatformOwner | SystemRole::Member => false,
    }
}

fn may_view_roles(authority: &Authority) -> bool {
    authority.holds_platform(PlatformPermission::PlatformRolesView)
        || authority.holds_in_any_community(CommunityPermission::CommunityRolesAssign)
}

pub(crate) fn scope_of(
    role: SystemRole,
    community: Option<CommunityId>,
) -> Result<Option<CommunityId>, RoleError> {
    match (role.scope(), community) {
        (RoleScope::Platform, None) => Ok(None),
        (RoleScope::Platform, Some(_)) => Err(RoleError::InvalidScope),
        (RoleScope::Community, None) => Err(RoleError::ScopeRequired),
        (RoleScope::Community, Some(community)) => Ok(Some(community)),
    }
}

pub(crate) async fn list_roles(
    pool: &PgPool,
    actor: IdentityId,
) -> Result<Vec<RoleView>, RoleError> {
    let authority = repository::find_authority(pool, actor).await?;
    if !may_view_roles(&authority) {
        return Err(RoleError::PermissionDenied);
    }
    let counts = repository::count_role_holders(pool).await?;
    Ok(SystemRole::ALL
        .into_iter()
        .map(|role| RoleView::new(role, holder_count(role, &counts)))
        .collect())
}

pub(crate) async fn show_role(
    pool: &PgPool,
    actor: IdentityId,
    id: RoleId,
) -> Result<RoleView, RoleError> {
    let authority = repository::find_authority(pool, actor).await?;
    if !may_view_roles(&authority) {
        return Err(RoleError::PermissionDenied);
    }
    let role = SystemRole::from_id(id).ok_or(RoleError::RoleNotFound)?;
    let counts = repository::count_role_holders(pool).await?;
    Ok(RoleView::new(role, holder_count(role, &counts)))
}

fn holder_count(role: SystemRole, counts: &[(String, i64)]) -> Option<i64> {
    if role == SystemRole::Member {
        return None;
    }
    Some(
        counts
            .iter()
            .filter(|(key, _)| key == role.key())
            .map(|(_, count)| count)
            .sum(),
    )
}

pub(crate) async fn list_identity_roles(
    pool: &PgPool,
    actor: IdentityId,
    identity: Uuid,
) -> Result<Vec<IdentityGrantView>, RoleError> {
    let authority = repository::find_authority(pool, actor).await?;
    if !may_view_roles(&authority) {
        return Err(RoleError::PermissionDenied);
    }
    let identity_id = find_identity(pool, identity)
        .await?
        .ok_or(RoleError::IdentityNotFound)?;
    Ok(repository::list_identity_grants(pool, identity_id)
        .await?
        .into_iter()
        .map(IdentityGrantView::from)
        .collect())
}

pub(crate) struct GrantPage {
    pub(crate) grants: Vec<GrantHolderView>,
    pub(crate) next_cursor: Option<TimestampCursor>,
}

pub(crate) async fn list_role_grants(
    pool: &PgPool,
    actor: IdentityId,
    role: SystemRole,
    community: Option<CommunityId>,
    before: Option<TimestampCursor>,
    page_size: PageSize,
) -> Result<GrantPage, RoleError> {
    let community = scope_of(role, community)?;
    let authority = repository::find_authority(pool, actor).await?;
    let allowed = authority.holds_platform(PlatformPermission::PlatformRolesView)
        || community.is_some_and(|community| {
            authority.holds_in_community(CommunityPermission::CommunityRolesAssign, community)
        });
    if !allowed {
        return Err(RoleError::PermissionDenied);
    }
    if let Some(community) = community
        && !repository::community_exists(pool, community).await?
    {
        return Err(RoleError::InvalidScope);
    }
    if role == SystemRole::PlatformOwner {
        let grants = repository::find_owner_holder(pool)
            .await?
            .filter(|_| before.is_none())
            .map(|holder| holder.into_view(role))
            .into_iter()
            .collect();
        return Ok(GrantPage {
            grants,
            next_cursor: None,
        });
    }
    let size = usize::from(page_size.get());
    let mut holders = repository::list_role_grants(
        pool,
        role,
        community,
        before,
        i64::from(page_size.get()) + 1,
    )
    .await?;
    let next_cursor = if holders.len() > size {
        holders.truncate(size);
        holders.last().map(|holder| holder.cursor())
    } else {
        None
    };
    Ok(GrantPage {
        grants: holders
            .into_iter()
            .map(|holder| holder.into_view(role))
            .collect(),
        next_cursor,
    })
}

pub(crate) async fn assign_role(
    pool: &PgPool,
    actor: IdentityId,
    identity: Uuid,
    role_id: RoleId,
    community: Option<CommunityId>,
) -> Result<(), RoleError> {
    let role = SystemRole::from_id(role_id).ok_or(RoleError::RoleNotFound)?;
    if !role.is_grantable() {
        return Err(RoleError::RoleNotAssignable);
    }
    let community = scope_of(role, community)?;
    require_known_community(pool, community).await?;
    let mut change = AuthorityChange::begin_when(pool, actor, |authority| {
        may_assign(authority, role, community)
    })
    .await
    .map_err(not_assignable)?;
    change.require_platform_owner().await?;
    require_community(&mut change, community).await?;
    let identity_id = match find_verified_user(change.connection(), identity).await? {
        Some(identity_id) => identity_id,
        None if find_identity(change.connection(), identity)
            .await?
            .is_some() =>
        {
            return Err(RoleError::IdentityNotEligible);
        }
        None => return Err(RoleError::IdentityNotFound),
    };
    change.require_manageable(identity_id, community).await?;

    if !repository::insert_role_grant(
        change.connection(),
        identity_id,
        role,
        community,
        Some(actor),
    )
    .await?
    {
        return Ok(());
    }
    change
        .record(
            "role.assigned",
            IDENTITY_TARGET,
            identity_id.as_uuid(),
            role_details(role, community),
        )
        .await?;
    change.commit().await
}

pub(crate) async fn unassign_role(
    pool: &PgPool,
    actor: IdentityId,
    identity: Uuid,
    role_id: RoleId,
    community: Option<CommunityId>,
) -> Result<(), RoleError> {
    let role = SystemRole::from_id(role_id).ok_or(RoleError::RoleNotFound)?;
    if !role.is_grantable() {
        return Err(RoleError::RoleNotAssignable);
    }
    let community = scope_of(role, community)?;
    require_known_community(pool, community).await?;
    let resigning = identity == actor.as_uuid();
    let mut change = AuthorityChange::begin_when(pool, actor, |authority| {
        resigning || may_revoke(authority, role, community)
    })
    .await
    .map_err(not_assignable)?;
    let identity_id = find_identity(change.connection(), identity)
        .await?
        .ok_or(RoleError::IdentityNotFound)?;
    change.require_platform_owner().await?;
    require_community(&mut change, community).await?;
    if !resigning {
        change.require_manageable(identity_id, community).await?;
    }

    if !repository::delete_role_grant(change.connection(), identity_id, role, community).await? {
        return Err(RoleError::AssignmentNotFound);
    }
    change
        .record(
            "role.unassigned",
            IDENTITY_TARGET,
            identity_id.as_uuid(),
            role_details(role, community),
        )
        .await?;
    change.commit().await
}

fn not_assignable(error: RoleError) -> RoleError {
    match error {
        RoleError::PermissionDenied => RoleError::RoleNotAssignable,
        error => error,
    }
}

async fn require_known_community(
    pool: &PgPool,
    community: Option<CommunityId>,
) -> Result<(), RoleError> {
    match community {
        Some(community) if !repository::community_exists(pool, community).await? => {
            Err(RoleError::InvalidScope)
        }
        _ => Ok(()),
    }
}

async fn require_community(
    change: &mut AuthorityChange,
    community: Option<CommunityId>,
) -> Result<(), RoleError> {
    match community {
        Some(community)
            if !repository::community_exists(change.connection(), community).await? =>
        {
            Err(RoleError::InvalidScope)
        }
        _ => Ok(()),
    }
}

fn role_details(role: SystemRole, community: Option<CommunityId>) -> serde_json::Value {
    json!({
        "role_id": role.id(),
        "role_key": role.key(),
        "role_name": role.name(),
        "community_id": community,
    })
}

pub(crate) struct ManageableRoles {
    pub(crate) owner: bool,
    pub(crate) rank: super::roles::Rank,
    pub(crate) manageable: bool,
    pub(crate) assignable: Vec<RoleReference>,
    pub(crate) revocable: Vec<RoleReference>,
}

pub(crate) async fn describe_manageable_roles(
    pool: &PgPool,
    viewer: &Authority,
    viewer_id: IdentityId,
    target_id: IdentityId,
    eligible: bool,
) -> Result<ManageableRoles, sqlx::Error> {
    let owner = repository::find_platform_owner(pool).await? == Some(target_id);
    let target = repository::find_authority(pool, target_id).await?;
    let communities = repository::list_communities(pool).await?;
    let held = repository::list_identity_grants(pool, target_id).await?;
    let is_self = viewer_id == target_id;
    let protected = owner || is_self;

    let mut assignable = Vec::new();
    if eligible && !protected {
        for role in SystemRole::ALL
            .into_iter()
            .filter(|role| role.is_grantable())
        {
            let scopes: Vec<Option<CommunityId>> = match role.scope() {
                RoleScope::Platform => vec![None],
                RoleScope::Community => communities.iter().map(|row| Some(row.id)).collect(),
            };
            for community in scopes {
                let already_held = held
                    .iter()
                    .any(|grant| grant.role == role && grant.community_id == community);
                if !already_held
                    && may_assign(viewer, role, community)
                    && outranks(viewer, &target, community)
                {
                    assignable.push(RoleReference::new(role, community));
                }
            }
        }
    }
    let revocable = held
        .iter()
        .filter(|grant| {
            is_self
                || (!owner
                    && may_revoke(viewer, grant.role, grant.community_id)
                    && outranks(viewer, &target, grant.community_id))
        })
        .map(|grant| RoleReference::new(grant.role, grant.community_id))
        .collect();

    Ok(ManageableRoles {
        owner,
        rank: target.platform_rank(),
        manageable: !protected && outranks(viewer, &target, None),
        assignable,
        revocable,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::permissions::{authority::Grant, roles::CENTRAL_COMMUNITY};

    fn holder(owner: bool, grants: &[(SystemRole, Option<CommunityId>)]) -> Authority {
        Authority::resolve(
            owner,
            true,
            false,
            grants
                .iter()
                .map(|(role, community)| Grant {
                    role: *role,
                    community: *community,
                })
                .collect(),
        )
    }

    #[test]
    fn administrators_do_not_appoint_administrators() {
        let admin = holder(false, &[(SystemRole::PlatformAdmin, None)]);
        let owner = holder(true, &[]);
        assert!(!may_assign(&admin, SystemRole::PlatformAdmin, None));
        assert!(may_assign(&owner, SystemRole::PlatformAdmin, None));
        assert!(may_assign(&admin, SystemRole::PlatformModerator, None));
        assert!(may_assign(
            &admin,
            SystemRole::CommunityAdmin,
            Some(CENTRAL_COMMUNITY)
        ));
    }

    #[test]
    fn community_administrators_only_appoint_community_moderators() {
        let community_admin = holder(
            false,
            &[(SystemRole::CommunityAdmin, Some(CENTRAL_COMMUNITY))],
        );
        assert!(may_assign(
            &community_admin,
            SystemRole::CommunityModerator,
            Some(CENTRAL_COMMUNITY)
        ));
        assert!(!may_assign(
            &community_admin,
            SystemRole::CommunityAdmin,
            Some(CENTRAL_COMMUNITY)
        ));
        assert!(!may_assign(
            &community_admin,
            SystemRole::PlatformModerator,
            None
        ));
        assert!(!may_revoke(
            &community_admin,
            SystemRole::CommunityAdmin,
            Some(CENTRAL_COMMUNITY)
        ));
    }

    #[test]
    fn moderators_assign_nothing() {
        let moderator = holder(false, &[(SystemRole::PlatformModerator, None)]);
        for role in SystemRole::ALL {
            assert!(!may_assign(&moderator, role, Some(CENTRAL_COMMUNITY)));
            assert!(!may_assign(&moderator, role, None));
        }
    }

    #[test]
    fn nobody_assigns_the_owner_or_members() {
        let owner = holder(true, &[]);
        for role in [SystemRole::PlatformOwner, SystemRole::Member] {
            assert!(!may_assign(&owner, role, None));
            assert!(!may_revoke(&owner, role, Some(CENTRAL_COMMUNITY)));
        }
    }

    #[test]
    fn peers_do_not_outrank_each_other() {
        let first = holder(false, &[(SystemRole::PlatformAdmin, None)]);
        let second = holder(false, &[(SystemRole::PlatformAdmin, None)]);
        let moderator = holder(false, &[(SystemRole::PlatformModerator, None)]);
        assert!(!outranks(&first, &second, None));
        assert!(outranks(&first, &moderator, None));
        assert!(!outranks(&moderator, &first, None));
        assert!(outranks(&holder(true, &[]), &first, None));
    }

    #[test]
    fn scopes_follow_the_role() {
        assert!(matches!(
            scope_of(SystemRole::PlatformModerator, Some(CENTRAL_COMMUNITY)),
            Err(RoleError::InvalidScope)
        ));
        assert!(matches!(
            scope_of(SystemRole::CommunityModerator, None),
            Err(RoleError::ScopeRequired)
        ));
        assert_eq!(
            scope_of(SystemRole::CommunityAdmin, Some(CENTRAL_COMMUNITY)).unwrap(),
            Some(CENTRAL_COMMUNITY)
        );
    }
}
