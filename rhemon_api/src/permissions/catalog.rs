// SPDX-License-Identifier: AGPL-3.0-only

use std::collections::BTreeSet;

use serde::{Serialize, Serializer};

macro_rules! permission_kind {
    ($name:ident { $($variant:ident => $key:literal, $description:literal;)+ }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name {
            $($variant,)+
        }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant,)+];

            pub fn key(self) -> &'static str {
                match self {
                    $(Self::$variant => $key,)+
                }
            }

            pub fn description(self) -> &'static str {
                match self {
                    $(Self::$variant => $description,)+
                }
            }

            pub fn parse(key: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|permission| permission.key() == key)
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.key())
            }
        }
    };
}

permission_kind!(PlatformPermission {
    ContentMediaManage => "content.media.manage",
        "Remove media of other accounts so that it is no longer delivered.";
    ContentRedact => "content.redact",
        "Irreversibly redact published content from stored history.";
    PlatformAuditView => "platform.audit.view", "Read the audit log.";
    PlatformBotsManage => "platform.bots.manage",
        "Grant and revoke bot capabilities, disable, enable and retire bots.";
    PlatformMembersManage => "platform.members.manage",
        "Admit accounts, withdraw admissions and manage invitations.";
    PlatformMembersSuspend => "platform.members.suspend",
        "Restrict accounts and bots for any duration and lift any restriction.";
    PlatformMembersView => "platform.members.view", "Search and view accounts and bots.";
    PlatformModerationResolve => "platform.moderation.resolve",
        "Assign, assess and decide reports.";
    PlatformModerationSuspend => "platform.moderation.suspend",
        "Restrict accounts and bots for a limited time.";
    PlatformModerationUnsuspend => "platform.moderation.unsuspend",
        "Lift restrictions of a limited time.";
    PlatformModerationView => "platform.moderation.view",
        "Read reports, including their case files.";
    PlatformRolesAssign => "platform.roles.assign",
        "Assign moderator and community roles.";
    PlatformRolesRevoke => "platform.roles.revoke",
        "Remove moderator and community roles.";
    PlatformRolesView => "platform.roles.view", "View roles and who holds them.";
    PlatformSettingsManage => "platform.settings.manage",
        "Change who can read Rhemon and who can register.";
    PlatformSettingsView => "platform.settings.view",
        "View the status of the database, search and background queues.";
    PlatformStaffManage => "platform.staff.manage",
        "Assign and remove the platform administrator role.";
});

permission_kind!(CommunityPermission {
    CommunityMembersView => "community.members.view", "View the members of the community.";
    CommunityModerationHide => "community.moderation.hide",
        "Remove and restore comments in discussions of the community.";
    CommunityRolesAssign => "community.roles.assign",
        "Assign and remove the community moderator role in the community.";
    ContentArticleEditProtected => "content.article.edit_protected",
        "Change protected articles of the community.";
    ContentArticleProtect => "content.article.protect",
        "Protect articles of the community and lift protections.";
});

permission_kind!(Contribution {
    ArticleCreate => "content.article.create", "Create articles and drafts of new articles.";
    ArticleEdit => "content.article.edit",
        "Edit articles, their drafts, addresses, languages and translations.";
    ArticlePublish => "content.article.publish", "Publish changes immediately.";
    ArticleRestore => "content.article.restore", "Restore and revert revisions.";
    DiscussionComment => "content.discussion.comment", "Write and edit comments.";
    MediaUpload => "content.media.upload", "Upload and release media.";
});

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionScope {
    Platform,
    Community,
    Contribution,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CatalogEntry {
    pub key: &'static str,
    pub scope: PermissionScope,
    pub description: &'static str,
}

pub fn permission_catalog() -> Vec<CatalogEntry> {
    let platform = PlatformPermission::ALL
        .iter()
        .map(|permission| CatalogEntry {
            key: permission.key(),
            scope: PermissionScope::Platform,
            description: permission.description(),
        });
    let community = CommunityPermission::ALL
        .iter()
        .map(|permission| CatalogEntry {
            key: permission.key(),
            scope: PermissionScope::Community,
            description: permission.description(),
        });
    let contributions = Contribution::ALL.iter().map(|contribution| CatalogEntry {
        key: contribution.key(),
        scope: PermissionScope::Contribution,
        description: contribution.description(),
    });
    let mut entries: Vec<CatalogEntry> = platform.chain(community).chain(contributions).collect();
    entries.sort_unstable_by_key(|entry| entry.key);
    entries
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct PermissionSet<P: Ord>(BTreeSet<P>);

impl<P: Ord> Default for PermissionSet<P> {
    fn default() -> Self {
        Self(BTreeSet::new())
    }
}

impl<P: Ord + Copy> PermissionSet<P> {
    pub fn contains(&self, permission: P) -> bool {
        self.0.contains(&permission)
    }

    pub fn contains_any(&self, accepted: &[P]) -> bool {
        accepted
            .iter()
            .any(|permission| self.0.contains(permission))
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = P> + '_ {
        self.0.iter().copied()
    }

    pub(crate) fn extend(&mut self, permissions: impl IntoIterator<Item = P>) {
        self.0.extend(permissions);
    }
}

impl<P: Ord> FromIterator<P> for PermissionSet<P> {
    fn from_iter<I: IntoIterator<Item = P>>(permissions: I) -> Self {
        Self(permissions.into_iter().collect())
    }
}

pub type PlatformPermissionSet = PermissionSet<PlatformPermission>;
pub type CommunityPermissionSet = PermissionSet<CommunityPermission>;

#[cfg(test)]
mod tests {
    use super::*;

    fn keys_match_the_stored_format(key: &str) -> bool {
        let segments: Vec<&str> = key.split('.').collect();
        segments.len() >= 2
            && segments.iter().all(|segment| {
                segment.starts_with(|character: char| character.is_ascii_lowercase())
                    && segment
                        .chars()
                        .all(|character| character.is_ascii_lowercase() || character == '_')
            })
    }

    #[test]
    fn keys_are_unique_sorted_and_well_formed() {
        let catalog = permission_catalog();
        let keys: Vec<&str> = catalog.iter().map(|entry| entry.key).collect();
        let unique: BTreeSet<&str> = keys.iter().copied().collect();

        assert_eq!(unique.len(), keys.len());
        assert!(keys.is_sorted());
        for entry in &catalog {
            assert!(keys_match_the_stored_format(entry.key), "{}", entry.key);
            assert!(!entry.description.is_empty());
        }
    }

    #[test]
    fn variants_are_ordered_by_key() {
        assert!(PlatformPermission::ALL.is_sorted());
        assert!(
            PlatformPermission::ALL
                .iter()
                .map(|permission| permission.key())
                .is_sorted()
        );
        assert!(CommunityPermission::ALL.is_sorted());
        assert!(
            CommunityPermission::ALL
                .iter()
                .map(|permission| permission.key())
                .is_sorted()
        );
        assert!(Contribution::ALL.is_sorted());
        assert!(
            Contribution::ALL
                .iter()
                .map(|contribution| contribution.key())
                .is_sorted()
        );
    }

    #[test]
    fn keys_round_trip_and_reject_legacy_keys() {
        for permission in PlatformPermission::ALL {
            assert_eq!(
                PlatformPermission::parse(permission.key()),
                Some(*permission)
            );
        }
        for permission in CommunityPermission::ALL {
            assert_eq!(
                CommunityPermission::parse(permission.key()),
                Some(*permission)
            );
        }
        for legacy in [
            "roles.manage",
            "reports.manage",
            "articles.protect",
            "system.view",
        ] {
            assert_eq!(PlatformPermission::parse(legacy), None);
            assert_eq!(CommunityPermission::parse(legacy), None);
        }
        assert_eq!(PlatformPermission::parse("Platform.Audit.View"), None);
    }
}
