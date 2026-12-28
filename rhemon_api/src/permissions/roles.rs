// SPDX-License-Identifier: AGPL-3.0-only

use serde::{Serialize, Serializer};
use uuid::{Uuid, uuid};

use super::catalog::{
    CommunityPermission::{self, *},
    PlatformPermission::{self, *},
};

pub const CENTRAL_COMMUNITY: CommunityId =
    CommunityId(uuid!("636f6d6d-0000-4000-8000-000000000001"));

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, sqlx::Type)]
#[serde(transparent)]
#[sqlx(transparent)]
pub struct CommunityId(Uuid);

impl CommunityId {
    pub(crate) fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> Uuid {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct RoleId(Uuid);

impl RoleId {
    pub(crate) fn parse(input: &str) -> Option<Self> {
        Uuid::parse_str(input).ok().map(Self)
    }

    pub fn as_uuid(&self) -> Uuid {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rank(u8);

impl Rank {
    pub const MEMBER: Self = Self(0);

    pub fn value(self) -> u8 {
        self.0
    }
}

impl Serialize for Rank {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RoleScope {
    Platform,
    Community,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SystemRole {
    PlatformOwner,
    PlatformAdmin,
    PlatformModerator,
    CommunityAdmin,
    CommunityModerator,
    Member,
}

const PLATFORM_ADMIN_PERMISSIONS: &[PlatformPermission] = &[
    ContentMediaManage,
    ContentRedact,
    PlatformAuditView,
    PlatformBotsManage,
    PlatformMembersManage,
    PlatformMembersSuspend,
    PlatformMembersView,
    PlatformModerationResolve,
    PlatformModerationSuspend,
    PlatformModerationUnsuspend,
    PlatformModerationView,
    PlatformRolesAssign,
    PlatformRolesRevoke,
    PlatformRolesView,
    PlatformSettingsManage,
    PlatformSettingsView,
];

const PLATFORM_MODERATOR_PERMISSIONS: &[PlatformPermission] = &[
    ContentMediaManage,
    PlatformBotsManage,
    PlatformMembersView,
    PlatformModerationResolve,
    PlatformModerationSuspend,
    PlatformModerationUnsuspend,
    PlatformModerationView,
    PlatformRolesView,
];

const COMMUNITY_ADMIN_PERMISSIONS: &[CommunityPermission] = &[
    CommunityMembersView,
    CommunityModerationHide,
    CommunityRolesAssign,
    ContentArticleEditProtected,
    ContentArticleProtect,
];

const COMMUNITY_MODERATOR_PERMISSIONS: &[CommunityPermission] = &[
    CommunityMembersView,
    CommunityModerationHide,
    ContentArticleEditProtected,
];

const PLATFORM_ADMIN_CENTRAL_PERMISSIONS: &[CommunityPermission] = COMMUNITY_ADMIN_PERMISSIONS;

const PLATFORM_MODERATOR_CENTRAL_PERMISSIONS: &[CommunityPermission] = &[
    CommunityMembersView,
    CommunityModerationHide,
    ContentArticleEditProtected,
    ContentArticleProtect,
];

impl SystemRole {
    pub const ALL: [Self; 6] = [
        Self::PlatformOwner,
        Self::PlatformAdmin,
        Self::PlatformModerator,
        Self::CommunityAdmin,
        Self::CommunityModerator,
        Self::Member,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::PlatformOwner => "platform_owner",
            Self::PlatformAdmin => "platform_admin",
            Self::PlatformModerator => "platform_moderator",
            Self::CommunityAdmin => "community_admin",
            Self::CommunityModerator => "community_moderator",
            Self::Member => "member",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::PlatformOwner => "Platform owner",
            Self::PlatformAdmin => "Platform administrator",
            Self::PlatformModerator => "Platform moderator",
            Self::CommunityAdmin => "Community administrator",
            Self::CommunityModerator => "Community moderator",
            Self::Member => "Member",
        }
    }

    pub fn id(self) -> RoleId {
        RoleId(match self {
            Self::PlatformOwner => uuid!("726f6c65-0000-4000-8000-000000000001"),
            Self::PlatformAdmin => uuid!("726f6c65-0000-4000-8000-000000000002"),
            Self::PlatformModerator => uuid!("726f6c65-0000-4000-8000-000000000003"),
            Self::CommunityAdmin => uuid!("726f6c65-0000-4000-8000-000000000004"),
            Self::CommunityModerator => uuid!("726f6c65-0000-4000-8000-000000000005"),
            Self::Member => uuid!("726f6c65-0000-4000-8000-000000000006"),
        })
    }

    pub fn from_id(id: RoleId) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.id() == id)
    }

    pub fn parse(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.key() == key)
    }

    pub fn scope(self) -> RoleScope {
        match self {
            Self::PlatformOwner | Self::PlatformAdmin | Self::PlatformModerator | Self::Member => {
                RoleScope::Platform
            }
            Self::CommunityAdmin | Self::CommunityModerator => RoleScope::Community,
        }
    }

    pub fn rank(self) -> Rank {
        Rank(match self {
            Self::PlatformOwner => 5,
            Self::PlatformAdmin => 4,
            Self::PlatformModerator => 3,
            Self::CommunityAdmin => 2,
            Self::CommunityModerator => 1,
            Self::Member => 0,
        })
    }

    pub fn is_grantable(self) -> bool {
        !matches!(self, Self::PlatformOwner | Self::Member)
    }

    pub fn platform_permissions(self) -> &'static [PlatformPermission] {
        match self {
            Self::PlatformOwner => PlatformPermission::ALL,
            Self::PlatformAdmin => PLATFORM_ADMIN_PERMISSIONS,
            Self::PlatformModerator => PLATFORM_MODERATOR_PERMISSIONS,
            Self::CommunityAdmin | Self::CommunityModerator | Self::Member => &[],
        }
    }

    pub fn community_permissions(self) -> &'static [CommunityPermission] {
        match self {
            Self::PlatformOwner => CommunityPermission::ALL,
            Self::CommunityAdmin => COMMUNITY_ADMIN_PERMISSIONS,
            Self::CommunityModerator => COMMUNITY_MODERATOR_PERMISSIONS,
            Self::PlatformAdmin | Self::PlatformModerator | Self::Member => &[],
        }
    }

    pub fn central_community_permissions(self) -> &'static [CommunityPermission] {
        match self {
            Self::PlatformAdmin => PLATFORM_ADMIN_CENTRAL_PERMISSIONS,
            Self::PlatformModerator => PLATFORM_MODERATOR_CENTRAL_PERMISSIONS,
            _ => &[],
        }
    }

    pub fn assignable_by(self) -> &'static [Self] {
        match self {
            Self::PlatformAdmin => &[Self::PlatformOwner],
            Self::PlatformModerator | Self::CommunityAdmin => {
                &[Self::PlatformOwner, Self::PlatformAdmin]
            }
            Self::CommunityModerator => &[
                Self::PlatformOwner,
                Self::PlatformAdmin,
                Self::CommunityAdmin,
            ],
            Self::PlatformOwner | Self::Member => &[],
        }
    }
}

impl Serialize for SystemRole {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.key())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn keys_and_ids_are_unique_and_round_trip() {
        let keys: BTreeSet<&str> = SystemRole::ALL.into_iter().map(SystemRole::key).collect();
        let ids: BTreeSet<RoleId> = SystemRole::ALL.into_iter().map(SystemRole::id).collect();
        assert_eq!(keys.len(), SystemRole::ALL.len());
        assert_eq!(ids.len(), SystemRole::ALL.len());
        for role in SystemRole::ALL {
            assert_eq!(SystemRole::parse(role.key()), Some(role));
            assert_eq!(SystemRole::from_id(role.id()), Some(role));
        }
    }

    #[test]
    fn ranks_follow_the_role_order() {
        let ranks: Vec<u8> = SystemRole::ALL
            .into_iter()
            .map(|role| role.rank().value())
            .collect();
        assert_eq!(ranks, [5, 4, 3, 2, 1, 0]);
    }

    #[test]
    fn only_the_owner_manages_staff_and_holds_everything() {
        for role in SystemRole::ALL {
            assert_eq!(
                role.platform_permissions().contains(&PlatformStaffManage),
                role == SystemRole::PlatformOwner,
                "{role:?}"
            );
        }
        assert_eq!(
            SystemRole::PlatformOwner.platform_permissions(),
            PlatformPermission::ALL
        );
        assert_eq!(
            SystemRole::PlatformOwner.community_permissions(),
            CommunityPermission::ALL
        );
    }

    #[test]
    fn only_administrators_redact() {
        for role in SystemRole::ALL {
            let redacts = role.platform_permissions().contains(&ContentRedact);
            assert_eq!(
                redacts,
                matches!(role, SystemRole::PlatformOwner | SystemRole::PlatformAdmin),
                "{role:?}"
            );
        }
    }

    #[test]
    fn roles_are_assigned_only_by_higher_ranks() {
        for role in SystemRole::ALL {
            for assigner in role.assignable_by() {
                assert!(assigner.rank() > role.rank(), "{assigner:?} {role:?}");
            }
            assert_eq!(role.is_grantable(), !role.assignable_by().is_empty());
        }
    }

    #[test]
    fn scopes_separate_platform_and_community_permissions() {
        for role in SystemRole::ALL {
            match role.scope() {
                RoleScope::Platform if role != SystemRole::PlatformOwner => {
                    assert!(role.community_permissions().is_empty());
                }
                RoleScope::Community => assert!(role.platform_permissions().is_empty()),
                RoleScope::Platform => {}
            }
        }
    }
}
