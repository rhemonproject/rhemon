// SPDX-License-Identifier: AGPL-3.0-only

use axum::{
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    response::Response,
};
use serde::{Deserialize, Serialize};

use super::{
    authority::Authority,
    catalog::{CommunityPermission, PlatformPermission},
    models::{FoundIdentity, RoleReference},
    repository,
    roles::{CENTRAL_COMMUNITY, Rank, SystemRole},
    service::{RoleError, describe_manageable_roles, find_authority},
};
use crate::{
    accounts::{CurrentSession, private_json},
    error::ApiError,
    pagination::{PageSize, TimestampCursor},
    state::AppState,
};

const HOLDER_SEARCH_PERMISSIONS: [PlatformPermission; 2] = [
    PlatformPermission::PlatformModerationResolve,
    PlatformPermission::PlatformRolesView,
];
const ASSIGNABLE_PERMISSION: PlatformPermission = PlatformPermission::PlatformModerationResolve;
const LEGACY_ASSIGNABLE_PERMISSION_KEY: &str = "reports.manage";
const RESTRICTION_PERMISSIONS: [PlatformPermission; 2] = [
    PlatformPermission::PlatformMembersSuspend,
    PlatformPermission::PlatformModerationSuspend,
];
const MAX_QUERY_CHARACTERS: usize = 32;

#[derive(Deserialize)]
pub(super) struct IdentitySearchQuery {
    query: Option<String>,
    permission: Option<String>,
    cursor: Option<String>,
    limit: Option<String>,
}

#[derive(Serialize)]
struct IdentitySearchResponse {
    identities: Vec<FoundIdentity>,
    next_cursor: Option<String>,
}

pub(super) async fn show_matching_identities(
    State(state): State<AppState>,
    CurrentSession(session): CurrentSession,
    query: Result<Query<IdentitySearchQuery>, QueryRejection>,
) -> Result<Response, ApiError> {
    let authority = authorize_member_view(&state, session.user_id).await?;
    let invalid_query = |message: &str| ApiError::invalid_request("invalid_query", message);
    let Query(query) = query.map_err(|_| invalid_query("the query parameters are malformed"))?;
    let page_size = PageSize::parse(query.limit.as_deref())
        .map_err(|error| ApiError::invalid_request("invalid_query", error))?;
    let holder_of = query
        .permission
        .as_deref()
        .map(|key| {
            (key == ASSIGNABLE_PERMISSION.key() || key == LEGACY_ASSIGNABLE_PERMISSION_KEY)
                .then_some(ASSIGNABLE_PERMISSION)
                .ok_or_else(|| invalid_query("permission must be platform.moderation.resolve"))
        })
        .transpose()?;
    if holder_of.is_some() && !authority.holds_any_platform(&HOLDER_SEARCH_PERMISSIONS) {
        return Err(RoleError::PermissionDenied.into());
    }
    let requested_prefix = query
        .query
        .as_deref()
        .map(str::trim)
        .filter(|prefix| !prefix.is_empty());
    let cursor = query
        .cursor
        .as_deref()
        .map(|cursor| {
            TimestampCursor::parse(cursor).ok_or_else(|| {
                ApiError::invalid_request(
                    "invalid_cursor",
                    "cursor must be a value returned as next_cursor",
                )
            })
        })
        .transpose()?;
    let (mut identities, next_cursor) = match (requested_prefix, holder_of) {
        (None, None) => {
            let fetched = i64::from(page_size.get()) + 1;
            let mut identities = repository::list_identities(&state.db, cursor, fetched)
                .await
                .map_err(ApiError::internal)?;
            let next_cursor = truncate_to_page(&mut identities, page_size);
            (identities, next_cursor)
        }
        (prefix, holder_of) => {
            if cursor.is_some() {
                return Err(invalid_query(
                    "cursor is only available without query and permission",
                ));
            }
            let prefix = prefix
                .map(|prefix| {
                    parse_prefix(prefix)
                        .ok_or_else(|| invalid_query("query must have at most 32 characters"))
                })
                .transpose()?
                .unwrap_or_default();
            let holder_roles = holder_of.map(roles_holding);
            let identities = repository::find_identities_by_prefix(
                &state.db,
                &prefix,
                holder_roles.as_deref(),
                i64::from(page_size.get()),
            )
            .await
            .map_err(ApiError::internal)?;
            (identities, None)
        }
    };
    if !authority.holds_any_platform(&RESTRICTION_PERMISSIONS) {
        for identity in &mut identities {
            identity.restricted = None;
        }
    }
    Ok(private_json(IdentitySearchResponse {
        identities,
        next_cursor: next_cursor.map(|cursor| cursor.to_string()),
    }))
}

#[derive(Serialize)]
struct IdentityDetails {
    #[serde(flatten)]
    identity: FoundIdentity,
    owner: bool,
    rank: Rank,
    manageable: bool,
    assignable_roles: Vec<RoleReference>,
    revocable_roles: Vec<RoleReference>,
}

pub(super) async fn show_identity(
    State(state): State<AppState>,
    CurrentSession(session): CurrentSession,
    path: Result<Path<String>, PathRejection>,
) -> Result<Response, ApiError> {
    let authority = authorize_member_view(&state, session.user_id).await?;
    let Path(id) = path.map_err(|_| ApiError::NotFound)?;
    let id = uuid::Uuid::try_parse(&id).map_err(|_| ApiError::NotFound)?;
    let mut identity = repository::find_identity_overview(&state.db, id)
        .await
        .map_err(ApiError::internal)?
        .ok_or(ApiError::NotFound)?;
    if !authority.holds_any_platform(&RESTRICTION_PERMISSIONS) {
        identity.restricted = None;
    }
    let target = crate::accounts::IdentityId::from_uuid(identity.id);
    let eligible = identity.kind == "user" && identity.verified;
    let roles = describe_manageable_roles(&state.db, &authority, session.user_id, target, eligible)
        .await
        .map_err(ApiError::internal)?;
    Ok(private_json(IdentityDetails {
        identity,
        owner: roles.owner,
        rank: roles.rank,
        manageable: roles.manageable,
        assignable_roles: roles.assignable,
        revocable_roles: roles.revocable,
    }))
}

async fn authorize_member_view(
    state: &AppState,
    actor: crate::accounts::IdentityId,
) -> Result<Authority, ApiError> {
    let authority = find_authority(&state.db, actor)
        .await
        .map_err(ApiError::internal)?;
    if authority.holds_platform(PlatformPermission::PlatformMembersView)
        || authority
            .holds_in_community(CommunityPermission::CommunityMembersView, CENTRAL_COMMUNITY)
    {
        Ok(authority)
    } else {
        Err(RoleError::PermissionDenied.into())
    }
}

fn roles_holding(permission: PlatformPermission) -> Vec<&'static str> {
    SystemRole::ALL
        .into_iter()
        .filter(|role| role.is_grantable() && role.platform_permissions().contains(&permission))
        .map(SystemRole::key)
        .collect()
}

fn truncate_to_page(
    identities: &mut Vec<FoundIdentity>,
    page_size: PageSize,
) -> Option<TimestampCursor> {
    let size = usize::from(page_size.get());
    if identities.len() <= size {
        return None;
    }
    identities.truncate(size);
    identities.last().map(FoundIdentity::cursor)
}

fn parse_prefix(input: &str) -> Option<String> {
    let prefix = input.to_lowercase();
    let is_valid =
        prefix.chars().count() <= MAX_QUERY_CHARACTERS && !prefix.chars().any(char::is_control);
    is_valid.then_some(prefix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_bounds_the_prefix() {
        assert_eq!(parse_prefix("Jane_"), Some("jane_".to_owned()));
        assert_eq!(parse_prefix("%"), Some("%".to_owned()));
        assert_eq!(parse_prefix(&"a".repeat(32)), Some("a".repeat(32)));
        for input in ["a\0b", &"a".repeat(33)] {
            assert_eq!(parse_prefix(input), None, "{input:?}");
        }
    }
}
