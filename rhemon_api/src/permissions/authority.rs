// SPDX-License-Identifier: AGPL-3.0-only

use serde::Serialize;

use super::{
    catalog::{
        CommunityPermission, CommunityPermissionSet, Contribution, PlatformPermission,
        PlatformPermissionSet,
    },
    roles::{CENTRAL_COMMUNITY, CommunityId, Rank, SystemRole},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub(crate) struct Grant {
    pub(crate) role: SystemRole,
    pub(crate) community: Option<CommunityId>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Authority {
    owner: bool,
    member: bool,
    restricted: bool,
    grants: Vec<Grant>,
}

impl Authority {
    pub(super) fn resolve(owner: bool, member: bool, restricted: bool, grants: Vec<Grant>) -> Self {
        if !member {
            return Self::default();
        }
        Self {
            owner,
            member,
            restricted: restricted && !owner,
            grants,
        }
    }

    pub(crate) fn is_owner(&self) -> bool {
        self.owner
    }

    pub(crate) fn grants(&self) -> &[Grant] {
        &self.grants
    }

    fn roles(&self) -> impl Iterator<Item = SystemRole> + '_ {
        self.owner
            .then_some(SystemRole::PlatformOwner)
            .into_iter()
            .chain(self.grants.iter().map(|grant| grant.role))
    }

    pub(crate) fn platform_permissions(&self) -> PlatformPermissionSet {
        if self.restricted {
            return PlatformPermissionSet::default();
        }
        self.roles()
            .flat_map(|role| role.platform_permissions().iter().copied())
            .collect()
    }

    pub(crate) fn holds_platform(&self, permission: PlatformPermission) -> bool {
        self.platform_permissions().contains(permission)
    }

    pub(crate) fn holds_any_platform(&self, accepted: &[PlatformPermission]) -> bool {
        self.platform_permissions().contains_any(accepted)
    }

    pub(crate) fn community_permissions(&self, community: CommunityId) -> CommunityPermissionSet {
        let mut permissions = CommunityPermissionSet::default();
        if self.restricted {
            return permissions;
        }
        if self.owner {
            permissions.extend(
                SystemRole::PlatformOwner
                    .community_permissions()
                    .iter()
                    .copied(),
            );
        }
        for grant in &self.grants {
            if grant.community == Some(community) {
                permissions.extend(grant.role.community_permissions().iter().copied());
            }
            if community == CENTRAL_COMMUNITY && grant.community.is_none() {
                permissions.extend(grant.role.central_community_permissions().iter().copied());
            }
        }
        permissions
    }

    pub(crate) fn holds_in_community(
        &self,
        permission: CommunityPermission,
        community: CommunityId,
    ) -> bool {
        self.community_permissions(community).contains(permission)
    }

    pub(crate) fn holds_in_any_community(&self, permission: CommunityPermission) -> bool {
        self.communities()
            .into_iter()
            .any(|community| self.holds_in_community(permission, community))
    }

    pub(crate) fn communities(&self) -> Vec<CommunityId> {
        let mut communities: Vec<CommunityId> = self
            .grants
            .iter()
            .filter_map(|grant| grant.community)
            .collect();
        if self.owner || self.grants.iter().any(|grant| grant.community.is_none()) {
            communities.push(CENTRAL_COMMUNITY);
        }
        communities.sort_unstable();
        communities.dedup();
        communities.retain(|community| !self.community_permissions(*community).is_empty());
        communities
    }

    pub(crate) fn contributions(&self) -> &'static [Contribution] {
        if self.member && !self.restricted {
            Contribution::ALL
        } else {
            &[]
        }
    }

    pub(crate) fn platform_rank(&self) -> Rank {
        self.roles()
            .map(SystemRole::rank)
            .max()
            .unwrap_or(Rank::MEMBER)
    }

    pub(crate) fn community_rank(&self, community: CommunityId) -> Rank {
        let platform_roles = self
            .owner
            .then_some(SystemRole::PlatformOwner)
            .into_iter()
            .chain(
                self.grants
                    .iter()
                    .filter(|grant| grant.community.is_none())
                    .map(|grant| grant.role),
            );
        let community_roles = self
            .grants
            .iter()
            .filter(|grant| grant.community == Some(community))
            .map(|grant| grant.role);
        platform_roles
            .chain(community_roles)
            .map(SystemRole::rank)
            .max()
            .unwrap_or(Rank::MEMBER)
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::permissions::catalog::{
        CommunityPermission::*,
        PlatformPermission::{self, *},
    };

    fn platform(role: SystemRole) -> Grant {
        Grant {
            role,
            community: None,
        }
    }

    fn central(role: SystemRole) -> Grant {
        Grant {
            role,
            community: Some(CENTRAL_COMMUNITY),
        }
    }

    fn other_community() -> CommunityId {
        CommunityId::from_uuid(Uuid::from_u128(7))
    }

    #[test]
    fn the_owner_holds_everything_everywhere() {
        let owner = Authority::resolve(true, true, false, Vec::new());
        assert_eq!(
            owner.platform_permissions().iter().collect::<Vec<_>>(),
            PlatformPermission::ALL
        );
        for community in [CENTRAL_COMMUNITY, other_community()] {
            for permission in CommunityPermission::ALL {
                assert!(owner.holds_in_community(*permission, community));
            }
        }
        assert_eq!(owner.platform_rank().value(), 5);
        assert_eq!(owner.community_rank(other_community()).value(), 5);
    }

    #[test]
    fn the_owner_is_never_restricted() {
        let owner = Authority::resolve(true, true, true, Vec::new());
        assert!(!owner.contributions().is_empty());
        assert!(owner.holds_platform(PlatformStaffManage));
    }

    #[test]
    fn restrictions_remove_every_permission_but_not_the_rank() {
        let admin =
            Authority::resolve(false, true, true, vec![platform(SystemRole::PlatformAdmin)]);
        assert!(admin.platform_permissions().is_empty());
        assert!(admin.community_permissions(CENTRAL_COMMUNITY).is_empty());
        assert!(admin.contributions().is_empty());
        assert_eq!(admin.platform_rank().value(), 4);
    }

    #[test]
    fn platform_staff_moderates_only_the_central_community() {
        let moderator = Authority::resolve(
            false,
            true,
            false,
            vec![platform(SystemRole::PlatformModerator)],
        );
        assert!(moderator.holds_in_community(CommunityModerationHide, CENTRAL_COMMUNITY));
        assert!(moderator.holds_in_community(ContentArticleProtect, CENTRAL_COMMUNITY));
        assert!(!moderator.holds_in_community(CommunityRolesAssign, CENTRAL_COMMUNITY));
        assert!(!moderator.holds_in_community(CommunityModerationHide, other_community()));
        assert!(!moderator.holds_platform(ContentRedact));
        assert!(!moderator.holds_platform(PlatformStaffManage));
    }

    #[test]
    fn community_roles_never_grant_platform_permissions() {
        let community_admin = Authority::resolve(
            false,
            true,
            false,
            vec![central(SystemRole::CommunityAdmin)],
        );
        assert!(community_admin.platform_permissions().is_empty());
        assert!(community_admin.holds_in_community(CommunityRolesAssign, CENTRAL_COMMUNITY));
        assert!(!community_admin.holds_in_community(CommunityRolesAssign, other_community()));
        assert_eq!(community_admin.platform_rank().value(), 2);
        assert_eq!(community_admin.community_rank(CENTRAL_COMMUNITY).value(), 2);
        assert_eq!(community_admin.community_rank(other_community()).value(), 0);
    }

    #[test]
    fn bots_and_unverified_accounts_hold_nothing() {
        let bot = Authority::resolve(
            true,
            false,
            false,
            vec![platform(SystemRole::PlatformAdmin)],
        );
        assert!(!bot.is_owner());
        assert!(bot.platform_permissions().is_empty());
        assert!(bot.contributions().is_empty());
        assert_eq!(bot.platform_rank(), Rank::MEMBER);
    }

    #[test]
    fn members_contribute_until_restricted() {
        let member = Authority::resolve(false, true, false, Vec::new());
        assert_eq!(member.contributions(), Contribution::ALL);
        assert!(member.platform_permissions().is_empty());
        assert!(member.communities().is_empty());
        let restricted = Authority::resolve(false, true, true, Vec::new());
        assert!(restricted.contributions().is_empty());
    }

    #[test]
    fn platform_ranks_cover_community_roles() {
        let both = Authority::resolve(
            false,
            true,
            false,
            vec![
                Grant {
                    role: SystemRole::CommunityAdmin,
                    community: Some(other_community()),
                },
                platform(SystemRole::PlatformModerator),
            ],
        );
        assert_eq!(both.platform_rank().value(), 3);
        assert_eq!(both.community_rank(other_community()).value(), 3);
        assert_eq!(both.communities(), {
            let mut expected = vec![CENTRAL_COMMUNITY, other_community()];
            expected.sort_unstable();
            expected
        });
    }
}
