// SPDX-License-Identifier: AGPL-3.0-only

mod administrator;
mod audit_log;
mod authority;
mod catalog;
mod export;
mod handlers;
mod identity_search;
mod models;
mod ownership;
mod repository;
mod roles;
mod service;

pub use administrator::{AdministratorGrant, GrantAdministratorError, grant_administrator};
pub(crate) use authority::Authority;
pub use catalog::{CommunityPermission, Contribution, PlatformPermission};
pub(crate) use export::list_exported_roles;
pub(crate) use handlers::{MODERATION_RESTRICTION_MAX_DAYS, routes};
pub use ownership::{
    OwnerCandidate, OwnerInspection, OwnerTransfer, OwnershipError, PreviousOwnerRole,
    inspect_owner_candidate, set_platform_owner, show_platform_owner,
};
pub use roles::{CENTRAL_COMMUNITY, CommunityId, RoleId, SystemRole};
pub(crate) use service::{
    AuthorityChange, RoleError, authorize_in_community, authorize_in_community_in_transaction,
    authorize_platform, authorize_platform_in_transaction, find_authorities, find_authority,
    may_manage_identity,
};
