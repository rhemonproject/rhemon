// SPDX-License-Identifier: AGPL-3.0-only

use serde::Serialize;
use uuid::Uuid;

use super::roles::{CommunityId, Rank, RoleId, RoleScope, SystemRole};
use crate::pagination::TimestampCursor;

#[derive(Debug, Serialize)]
pub(crate) struct RoleView {
    pub(crate) id: RoleId,
    pub(crate) key: SystemRole,
    pub(crate) name: &'static str,
    pub(crate) scope: RoleScope,
    pub(crate) rank: Rank,
    pub(crate) permissions: Vec<&'static str>,
    pub(crate) assignable_by: &'static [SystemRole],
    pub(crate) holder_count: Option<i64>,
}

impl RoleView {
    pub(crate) fn new(role: SystemRole, holder_count: Option<i64>) -> Self {
        let platform = role
            .platform_permissions()
            .iter()
            .map(|permission| permission.key());
        let community = role
            .community_permissions()
            .iter()
            .map(|permission| permission.key());
        let mut permissions: Vec<&'static str> = platform.chain(community).collect();
        permissions.sort_unstable();
        Self {
            id: role.id(),
            key: role,
            name: role.name(),
            scope: role.scope(),
            rank: role.rank(),
            permissions,
            assignable_by: role.assignable_by(),
            holder_count,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) struct RoleReference {
    pub(crate) id: RoleId,
    pub(crate) key: SystemRole,
    pub(crate) name: &'static str,
    pub(crate) community_id: Option<CommunityId>,
}

impl RoleReference {
    pub(crate) fn new(role: SystemRole, community_id: Option<CommunityId>) -> Self {
        Self {
            id: role.id(),
            key: role,
            name: role.name(),
            community_id,
        }
    }
}

#[derive(Debug)]
pub(crate) struct IdentityGrant {
    pub(crate) role: SystemRole,
    pub(crate) community_id: Option<CommunityId>,
    pub(crate) granted_by: Option<Uuid>,
    pub(crate) created_at: String,
}

#[derive(Debug, Serialize)]
pub(crate) struct IdentityGrantView {
    #[serde(flatten)]
    pub(crate) role: RoleReference,
    pub(crate) granted_by: Option<Uuid>,
    pub(crate) created_at: String,
}

impl From<IdentityGrant> for IdentityGrantView {
    fn from(grant: IdentityGrant) -> Self {
        Self {
            role: RoleReference::new(grant.role, grant.community_id),
            granted_by: grant.granted_by,
            created_at: grant.created_at,
        }
    }
}

#[derive(Debug, sqlx::FromRow)]
pub(crate) struct GrantHolder {
    identity_id: Uuid,
    username: String,
    display_name: String,
    kind: String,
    community_id: Option<CommunityId>,
    granted_by: Option<Uuid>,
    created_at: String,
    created_at_micros: i64,
}

impl GrantHolder {
    pub(crate) fn cursor(&self) -> TimestampCursor {
        TimestampCursor {
            micros: self.created_at_micros,
            id: self.identity_id,
        }
    }

    pub(crate) fn into_view(self, role: SystemRole) -> GrantHolderView {
        GrantHolderView {
            identity: HolderIdentity {
                id: self.identity_id,
                username: self.username,
                display_name: self.display_name,
                kind: self.kind,
            },
            role,
            community_id: self.community_id,
            granted_by: self.granted_by,
            created_at: self.created_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct HolderIdentity {
    id: Uuid,
    username: String,
    display_name: String,
    kind: String,
}

#[derive(Debug, Serialize)]
pub(crate) struct GrantHolderView {
    identity: HolderIdentity,
    role: SystemRole,
    community_id: Option<CommunityId>,
    granted_by: Option<Uuid>,
    created_at: String,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub(crate) struct FoundIdentity {
    pub(crate) id: Uuid,
    pub(crate) username: String,
    pub(crate) display_name: String,
    pub(crate) kind: String,
    pub(crate) verified: bool,
    pub(crate) restricted: Option<bool>,
    pub(crate) created_at: String,
    #[serde(skip)]
    pub(crate) created_at_micros: i64,
}

impl FoundIdentity {
    pub(crate) fn cursor(&self) -> TimestampCursor {
        TimestampCursor {
            micros: self.created_at_micros,
            id: self.id,
        }
    }
}
