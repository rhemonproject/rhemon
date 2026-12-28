// SPDX-License-Identifier: AGPL-3.0-only

use axum::{
    Router,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
    response::Response,
    routing::{get, put},
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use super::{
    audit_log::show_audit_log,
    authority::Authority,
    catalog::{CatalogEntry, Contribution, PlatformPermission, permission_catalog},
    identity_search::{show_identity, show_matching_identities},
    models::{GrantHolderView, IdentityGrantView, RoleReference, RoleView},
    repository,
    roles::{CENTRAL_COMMUNITY, CommunityId, Rank, RoleId, SystemRole},
    service::{
        RoleError, assign_role, find_authority, list_identity_roles, list_role_grants, list_roles,
        show_role, unassign_role,
    },
};
use crate::{
    accounts::{ContributorSession, CsrfProtectedSession, CurrentSession, private_json},
    error::{ApiError, ErrorDetails},
    pagination::{PageSize, TimestampCursor},
    state::AppState,
};

pub(crate) const MODERATION_RESTRICTION_MAX_DAYS: i64 = 30;

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/permissions", get(show_permission_catalog))
        .route("/api/v1/account/permissions", get(show_account_permissions))
        .route("/api/v1/roles", get(show_roles).post(reject_role_change))
        .route(
            "/api/v1/roles/{role_id}",
            get(show_one_role)
                .patch(reject_role_change)
                .delete(reject_role_change),
        )
        .route(
            "/api/v1/roles/{role_id}/permissions/{permission}",
            put(reject_role_change).delete(reject_role_change),
        )
        .route("/api/v1/role-grants", get(show_role_grants))
        .route("/api/v1/communities", get(show_communities))
        .route("/api/v1/identities", get(show_matching_identities))
        .route("/api/v1/identities/{identity_id}", get(show_identity))
        .route(
            "/api/v1/identities/{identity_id}/roles",
            get(show_identity_roles),
        )
        .route(
            "/api/v1/identities/{identity_id}/roles/{role_id}",
            put(add_role_assignment).delete(remove_role_assignment),
        )
        .route("/api/v1/audit-log", get(show_audit_log))
}

impl From<RoleError> for ApiError {
    fn from(error: RoleError) -> Self {
        match error {
            RoleError::PermissionDenied => ApiError::forbidden("permission_denied", error),
            RoleError::TargetRank => {
                let mut details = ErrorDetails::new();
                details.insert("reason".to_owned(), json!("target_rank"));
                ApiError::forbidden_with_details("permission_denied", error, details)
            }
            RoleError::OwnerProtected => ApiError::forbidden("owner_protected", error),
            RoleError::RoleNotAssignable => ApiError::forbidden("role_not_assignable", error),
            RoleError::PlatformOwnerMissing => ApiError::conflict("platform_owner_missing", error),
            RoleError::RoleNotFound
            | RoleError::IdentityNotFound
            | RoleError::AssignmentNotFound => ApiError::NotFound,
            RoleError::IdentityNotEligible => ApiError::conflict("identity_not_eligible", error),
            RoleError::ScopeRequired => ApiError::invalid_request("scope_required", error),
            RoleError::InvalidScope => ApiError::invalid_request("invalid_scope", error),
            RoleError::Database(error) => ApiError::internal(error),
        }
    }
}

#[derive(Serialize)]
struct PermissionCatalogResponse {
    permissions: Vec<CatalogEntry>,
}

async fn show_permission_catalog(CurrentSession(_): CurrentSession) -> Response {
    private_json(PermissionCatalogResponse {
        permissions: permission_catalog(),
    })
}

#[derive(Serialize)]
struct CommunityAuthority {
    id: CommunityId,
    key: String,
    central: bool,
    permissions: Vec<&'static str>,
}

#[derive(Serialize)]
struct RestrictionAuthority {
    max_days: Option<i64>,
}

#[derive(Serialize)]
struct AccountPermissionsResponse {
    owner: bool,
    rank: Rank,
    roles: Vec<RoleReference>,
    permissions: Vec<PlatformPermission>,
    platform: Vec<PlatformPermission>,
    communities: Vec<CommunityAuthority>,
    contributions: &'static [Contribution],
    restriction: Option<RestrictionAuthority>,
}

pub(crate) fn restriction_authority(authority: &Authority) -> Option<Option<i64>> {
    if authority.holds_platform(PlatformPermission::PlatformMembersSuspend) {
        Some(None)
    } else if authority.holds_platform(PlatformPermission::PlatformModerationSuspend) {
        Some(Some(MODERATION_RESTRICTION_MAX_DAYS))
    } else {
        None
    }
}

async fn show_account_permissions(
    State(state): State<AppState>,
    CurrentSession(session): CurrentSession,
) -> Result<Response, ApiError> {
    let authority = find_authority(&state.db, session.user_id)
        .await
        .map_err(ApiError::internal)?;
    let community_keys = repository::list_communities(&state.db)
        .await
        .map_err(ApiError::internal)?;
    let communities = authority
        .communities()
        .into_iter()
        .map(|community| CommunityAuthority {
            id: community,
            key: community_keys
                .iter()
                .find(|row| row.id == community)
                .map(|row| row.key.clone())
                .unwrap_or_default(),
            central: community == CENTRAL_COMMUNITY,
            permissions: authority
                .community_permissions(community)
                .iter()
                .map(|permission| permission.key())
                .collect(),
        })
        .collect();
    let platform: Vec<PlatformPermission> = authority.platform_permissions().iter().collect();
    Ok(private_json(AccountPermissionsResponse {
        owner: authority.is_owner(),
        rank: authority.platform_rank(),
        roles: authority
            .grants()
            .iter()
            .map(|grant| RoleReference::new(grant.role, grant.community))
            .collect(),
        permissions: platform.clone(),
        platform,
        communities,
        contributions: authority.contributions(),
        restriction: restriction_authority(&authority)
            .map(|max_days| RestrictionAuthority { max_days }),
    }))
}

#[derive(Serialize)]
struct RolesResponse {
    roles: Vec<RoleView>,
}

#[derive(Serialize)]
struct RoleResponse {
    role: RoleView,
}

async fn show_roles(
    State(state): State<AppState>,
    CurrentSession(session): CurrentSession,
) -> Result<Response, ApiError> {
    let roles = list_roles(&state.db, session.user_id).await?;
    Ok(private_json(RolesResponse { roles }))
}

async fn show_one_role(
    State(state): State<AppState>,
    CurrentSession(session): CurrentSession,
    Path(role_id): Path<String>,
) -> Result<Response, ApiError> {
    let role_id = parse_role_id(&role_id)?;
    let role = show_role(&state.db, session.user_id, role_id).await?;
    Ok(private_json(RoleResponse { role }))
}

async fn reject_role_change(CsrfProtectedSession(_): CsrfProtectedSession) -> ApiError {
    ApiError::gone(
        "roles_not_editable",
        "roles are fixed system roles and cannot be created or changed",
    )
}

#[derive(Deserialize)]
struct RoleGrantsQuery {
    role: Option<String>,
    community: Option<String>,
    cursor: Option<String>,
    limit: Option<String>,
}

#[derive(Serialize)]
struct RoleGrantsResponse {
    grants: Vec<GrantHolderView>,
    next_cursor: Option<String>,
}

async fn show_role_grants(
    State(state): State<AppState>,
    CurrentSession(session): CurrentSession,
    query: Result<Query<RoleGrantsQuery>, QueryRejection>,
) -> Result<Response, ApiError> {
    let invalid_query = |message: &str| ApiError::invalid_request("invalid_query", message);
    let Query(query) = query.map_err(|_| invalid_query("the query parameters are malformed"))?;
    let role = query
        .role
        .as_deref()
        .and_then(SystemRole::parse)
        .filter(|role| *role != SystemRole::Member)
        .ok_or_else(|| {
            ApiError::invalid_request(
                "invalid_role",
                "role must be the key of a role that can be held explicitly",
            )
        })?;
    let community = parse_community(query.community.as_deref())?;
    let page_size = PageSize::parse(query.limit.as_deref())
        .map_err(|error| ApiError::invalid_request("invalid_query", error))?;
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
    let page = list_role_grants(
        &state.db,
        session.user_id,
        role,
        community,
        cursor,
        page_size,
    )
    .await?;
    Ok(private_json(RoleGrantsResponse {
        grants: page.grants,
        next_cursor: page.next_cursor.map(|cursor| cursor.to_string()),
    }))
}

#[derive(Serialize)]
struct CommunityView {
    id: CommunityId,
    key: String,
    central: bool,
}

#[derive(Serialize)]
struct CommunitiesResponse {
    communities: Vec<CommunityView>,
}

async fn show_communities(
    State(state): State<AppState>,
    CurrentSession(_): CurrentSession,
) -> Result<Response, ApiError> {
    let communities = repository::list_communities(&state.db)
        .await
        .map_err(ApiError::internal)?
        .into_iter()
        .map(|row| CommunityView {
            central: row.id == CENTRAL_COMMUNITY,
            id: row.id,
            key: row.key,
        })
        .collect();
    Ok(private_json(CommunitiesResponse { communities }))
}

#[derive(Serialize)]
struct IdentityRolesResponse {
    roles: Vec<IdentityGrantView>,
}

async fn show_identity_roles(
    State(state): State<AppState>,
    CurrentSession(session): CurrentSession,
    Path(identity_id): Path<String>,
) -> Result<Response, ApiError> {
    let identity_id = parse_identity_id(&identity_id)?;
    let roles = list_identity_roles(&state.db, session.user_id, identity_id).await?;
    Ok(private_json(IdentityRolesResponse { roles }))
}

#[derive(Deserialize)]
struct AssignmentQuery {
    community: Option<String>,
}

async fn add_role_assignment(
    State(state): State<AppState>,
    ContributorSession(session): ContributorSession,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<AssignmentQuery>, QueryRejection>,
) -> Result<StatusCode, ApiError> {
    let (identity_id, role_id, community) = parse_assignment(path, query)?;
    assign_role(&state.db, session.user_id, identity_id, role_id, community).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove_role_assignment(
    State(state): State<AppState>,
    ContributorSession(session): ContributorSession,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<AssignmentQuery>, QueryRejection>,
) -> Result<StatusCode, ApiError> {
    let (identity_id, role_id, community) = parse_assignment(path, query)?;
    unassign_role(&state.db, session.user_id, identity_id, role_id, community).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn parse_assignment(
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<AssignmentQuery>, QueryRejection>,
) -> Result<(Uuid, RoleId, Option<CommunityId>), ApiError> {
    let Path((identity_id, role_id)) = path.map_err(|_| ApiError::NotFound)?;
    let Query(query) = query.map_err(|_| {
        ApiError::invalid_request("invalid_query", "the query parameters are malformed")
    })?;
    Ok((
        parse_identity_id(&identity_id)?,
        parse_role_id(&role_id)?,
        parse_community(query.community.as_deref())?,
    ))
}

fn parse_role_id(input: &str) -> Result<RoleId, ApiError> {
    RoleId::parse(input).ok_or(ApiError::NotFound)
}

fn parse_identity_id(input: &str) -> Result<Uuid, ApiError> {
    Uuid::parse_str(input).map_err(|_| ApiError::NotFound)
}

fn parse_community(input: Option<&str>) -> Result<Option<CommunityId>, ApiError> {
    input
        .map(|input| {
            Uuid::parse_str(input)
                .map(CommunityId::from_uuid)
                .map_err(|_| RoleError::InvalidScope.into())
        })
        .transpose()
}
