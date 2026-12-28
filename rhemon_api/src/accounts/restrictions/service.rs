// SPDX-License-Identifier: AGPL-3.0-only

use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    models::{OwnRestriction, Restriction, RestrictionPage, RestrictionState},
    repository,
};
use crate::{
    accounts::{IdentityId, find_active_identity, find_identity},
    moderation::{ModerationNotice, PageRequest, StateFilter},
    permissions::{
        Authority, AuthorityChange, MODERATION_RESTRICTION_MAX_DAYS, PlatformPermission, RoleError,
        authorize_platform, find_authorities, may_manage_identity,
    },
};

const IDENTITY_TARGET: &str = "identity";
const SECONDS_PER_DAY: i64 = 86_400;
const RESTRICTING: &[PlatformPermission] = &[
    PlatformPermission::PlatformMembersSuspend,
    PlatformPermission::PlatformModerationSuspend,
];
const LIFTING: &[PlatformPermission] = &[
    PlatformPermission::PlatformMembersSuspend,
    PlatformPermission::PlatformModerationUnsuspend,
];

#[derive(Debug, thiserror::Error)]
pub(super) enum RestrictionError {
    #[error("the account, bot or restriction does not exist")]
    NotFound,
    #[error("an account cannot restrict itself")]
    CannotRestrictSelf,
    #[error("the account or bot is already restricted")]
    AlreadyRestricted,
    #[error("the restriction has already ended")]
    Ended,
    #[error("the restriction must expire in the future")]
    ExpiryNotInFuture,
    #[error("moderators can only set and lift restrictions of at most {max_days} days")]
    ExceedsAuthority { max_days: i64 },
    #[error(transparent)]
    Authority(#[from] RoleError),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

pub(super) async fn restrict_identity(
    pool: &PgPool,
    actor: IdentityId,
    identity: Uuid,
    notice: &ModerationNotice,
) -> Result<Restriction, RestrictionError> {
    let mut change = AuthorityChange::begin(pool, actor, RESTRICTING).await?;
    let identity = find_active_identity(change.connection(), identity)
        .await?
        .ok_or(RestrictionError::NotFound)?;
    if identity == actor {
        return Err(RestrictionError::CannotRestrictSelf);
    }
    change.require_platform_owner().await?;
    change.require_manageable_identity(identity).await?;
    repository::lock_contributions(change.connection(), identity).await?;
    if !notice.expires_in_future(change.connection()).await? {
        return Err(RestrictionError::ExpiryNotInFuture);
    }
    if let Some(max_days) = restriction_limit_days(&change)
        && !expires_within(change.connection(), notice.expires_at(), max_days).await?
    {
        return Err(RestrictionError::ExceedsAuthority { max_days });
    }
    repository::close_expired_restriction(change.connection(), identity).await?;
    let id = Uuid::now_v7();
    if !repository::insert_restriction(change.connection(), id, identity, notice, actor).await? {
        return Err(RestrictionError::AlreadyRestricted);
    }
    let mut restriction = repository::read_restriction(change.connection(), id).await?;
    restriction.liftable = change
        .actor_authority()
        .is_some_and(|authority| may_lift(authority, &restriction));
    change
        .record(
            "account.restricted",
            IDENTITY_TARGET,
            identity.as_uuid(),
            json!({ "restriction_id": id, "expires_at": restriction.expires_at }),
        )
        .await?;
    change.commit().await?;
    Ok(restriction)
}

pub(super) async fn lift_restriction(
    pool: &PgPool,
    actor: IdentityId,
    id: Uuid,
    note: Option<&str>,
) -> Result<Restriction, RestrictionError> {
    let mut change = AuthorityChange::begin(pool, actor, LIFTING).await?;
    let identity = repository::find_restricted_identity(change.connection(), id)
        .await?
        .ok_or(RestrictionError::NotFound)?;
    change.require_platform_owner().await?;
    change.require_manageable_identity(identity).await?;
    if let Some(max_days) = restriction_limit_days(&change) {
        let current = repository::read_restriction(change.connection(), id).await?;
        if !within_days(current.duration_seconds, max_days) {
            return Err(RestrictionError::ExceedsAuthority { max_days });
        }
    }
    if !repository::end_restriction(change.connection(), id, actor, note).await? {
        return Err(RestrictionError::Ended);
    }
    let restriction = repository::read_restriction(change.connection(), id).await?;
    change
        .record(
            "account.restriction_lifted",
            IDENTITY_TARGET,
            identity.as_uuid(),
            json!({ "restriction_id": id, "expires_at": restriction.expires_at }),
        )
        .await?;
    change.commit().await?;
    Ok(restriction)
}

pub(super) async fn find_own_restriction(
    pool: &PgPool,
    identity: IdentityId,
) -> Result<Option<OwnRestriction>, sqlx::Error> {
    repository::find_active_restriction(pool, identity).await
}

pub(super) async fn list_identity_restrictions(
    pool: &PgPool,
    actor: IdentityId,
    identity: Uuid,
    page: PageRequest,
) -> Result<RestrictionPage, RestrictionError> {
    let authority = authorize_platform(pool, actor, RESTRICTING).await?;
    let identity = find_identity(pool, identity)
        .await?
        .ok_or(RestrictionError::NotFound)?;
    let mut restrictions =
        repository::list_identity_restrictions(pool, identity, page.before, page.fetch_limit())
            .await?;
    mark_liftable(pool, actor, &authority, &mut restrictions).await?;
    Ok(restriction_page(page, restrictions))
}

pub(super) async fn list_restrictions(
    pool: &PgPool,
    actor: IdentityId,
    state: StateFilter,
    page: PageRequest,
) -> Result<RestrictionPage, RestrictionError> {
    let authority = authorize_platform(pool, actor, RESTRICTING).await?;
    let mut restrictions =
        repository::list_restrictions(pool, state.active_only(), page.before, page.fetch_limit())
            .await?;
    mark_liftable(pool, actor, &authority, &mut restrictions).await?;
    Ok(restriction_page(page, restrictions))
}

fn restriction_limit_days(change: &AuthorityChange) -> Option<i64> {
    let authority = change.actor_authority()?;
    if authority.holds_platform(PlatformPermission::PlatformMembersSuspend) {
        None
    } else {
        Some(MODERATION_RESTRICTION_MAX_DAYS)
    }
}

async fn expires_within(
    connection: &mut sqlx::PgConnection,
    expires_at: Option<&str>,
    max_days: i64,
) -> Result<bool, sqlx::Error> {
    match expires_at {
        Some(expires_at) => repository::expires_within_days(connection, expires_at, max_days).await,
        None => Ok(false),
    }
}

fn within_days(duration_seconds: Option<i64>, max_days: i64) -> bool {
    duration_seconds.is_some_and(|seconds| seconds <= max_days * SECONDS_PER_DAY)
}

fn may_lift(authority: &Authority, restriction: &Restriction) -> bool {
    if restriction.state != RestrictionState::Active {
        return false;
    }
    authority.holds_platform(PlatformPermission::PlatformMembersSuspend)
        || (authority.holds_platform(PlatformPermission::PlatformModerationUnsuspend)
            && within_days(
                restriction.duration_seconds,
                MODERATION_RESTRICTION_MAX_DAYS,
            ))
}

async fn mark_liftable(
    pool: &PgPool,
    actor: IdentityId,
    authority: &Authority,
    restrictions: &mut [Restriction],
) -> Result<(), sqlx::Error> {
    let targets: Vec<Uuid> = restrictions
        .iter()
        .map(|restriction| restriction.identity.id)
        .collect();
    let target_authorities = find_authorities(pool, &targets).await?;
    for restriction in restrictions {
        let target_id = IdentityId::from_uuid(restriction.identity.id);
        let target = target_authorities
            .get(&restriction.identity.id)
            .cloned()
            .unwrap_or_default();
        restriction.liftable = may_lift(authority, restriction)
            && may_manage_identity(actor, authority, target_id, &target);
    }
    Ok(())
}

fn restriction_page(page: PageRequest, mut restrictions: Vec<Restriction>) -> RestrictionPage {
    let next_cursor = page.truncate(&mut restrictions, |restriction| restriction.id);
    RestrictionPage {
        restrictions,
        next_cursor,
    }
}
