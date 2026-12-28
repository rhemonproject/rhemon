// SPDX-License-Identifier: AGPL-3.0-only

use std::collections::HashMap;

use sqlx::{PgConnection, PgExecutor};
use uuid::Uuid;

use super::{
    authority::{Authority, Grant},
    models::{FoundIdentity, GrantHolder, IdentityGrant},
    roles::{CommunityId, SystemRole},
};
use crate::{
    accounts::{IdentityId, restriction_is_active},
    moderation::utc_timestamp,
    pagination::TimestampCursor,
};

const ROLE_CHANGES_LOCK_KEY: i64 = 0x6573_6361_7270_726f;

pub(super) async fn lock_role_changes(connection: &mut PgConnection) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(ROLE_CHANGES_LOCK_KEY)
        .execute(connection)
        .await?;
    Ok(())
}

pub(super) async fn share_role_changes_lock(
    connection: &mut PgConnection,
) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock_shared($1)")
        .bind(ROLE_CHANGES_LOCK_KEY)
        .execute(connection)
        .await?;
    Ok(())
}

#[derive(sqlx::FromRow)]
struct AuthorityRow {
    id: Uuid,
    member: bool,
    owner: bool,
    restricted: bool,
    roles: Vec<String>,
    communities: Vec<Option<Uuid>>,
}

pub(super) async fn find_authority(
    executor: impl PgExecutor<'_>,
    identity_id: IdentityId,
) -> Result<Authority, sqlx::Error> {
    let mut authorities = find_authorities(executor, &[identity_id.as_uuid()]).await?;
    Ok(authorities
        .remove(&identity_id.as_uuid())
        .unwrap_or_default())
}

pub(super) async fn find_authorities(
    executor: impl PgExecutor<'_>,
    identity_ids: &[Uuid],
) -> Result<HashMap<Uuid, Authority>, sqlx::Error> {
    let rows: Vec<AuthorityRow> = sqlx::query_as(concat!(
        "SELECT identities.id,
                (identities.kind = 'user'
                 AND users.id IS NOT NULL
                 AND users.verification_deadline IS NULL) AS member,
                EXISTS (SELECT 1 FROM platform_ownership
                        WHERE platform_ownership.identity_id = identities.id) AS owner,
                EXISTS (SELECT 1 FROM account_restrictions
                        WHERE account_restrictions.identity_id = identities.id AND ",
        restriction_is_active!(),
        "       ) AS restricted,
                ARRAY(SELECT role_grants.role FROM role_grants
                      WHERE role_grants.identity_id = identities.id
                      ORDER BY role_grants.role, role_grants.community_id) AS roles,
                ARRAY(SELECT role_grants.community_id FROM role_grants
                      WHERE role_grants.identity_id = identities.id
                      ORDER BY role_grants.role, role_grants.community_id) AS communities
         FROM identities
         LEFT JOIN users ON users.id = identities.id
         WHERE identities.id = ANY($1)"
    ))
    .bind(identity_ids)
    .fetch_all(executor)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| (row.id, resolve_authority(row)))
        .collect())
}

fn resolve_authority(row: AuthorityRow) -> Authority {
    let identity_id = row.id;
    let grants = row
        .roles
        .iter()
        .zip(row.communities)
        .filter_map(|(role, community)| {
            let parsed = SystemRole::parse(role).filter(|role| role.is_grantable());
            if parsed.is_none() {
                tracing::warn!(%identity_id, "ignoring a role grant with an unknown role");
            }
            parsed.map(|role| Grant {
                role,
                community: community.map(CommunityId::from_uuid),
            })
        })
        .collect();
    Authority::resolve(row.owner, row.member, row.restricted, grants)
}

pub(super) async fn find_platform_owner(
    executor: impl PgExecutor<'_>,
) -> Result<Option<IdentityId>, sqlx::Error> {
    sqlx::query_scalar("SELECT identity_id FROM platform_ownership")
        .fetch_optional(executor)
        .await
}

pub(super) async fn community_exists(
    executor: impl PgExecutor<'_>,
    community: CommunityId,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM communities WHERE id = $1)")
        .bind(community)
        .fetch_one(executor)
        .await
}

#[derive(Debug, sqlx::FromRow)]
pub(super) struct CommunityRow {
    pub(super) id: CommunityId,
    pub(super) key: String,
}

pub(super) async fn list_communities(
    executor: impl PgExecutor<'_>,
) -> Result<Vec<CommunityRow>, sqlx::Error> {
    sqlx::query_as("SELECT id, key FROM communities ORDER BY created_at, id")
        .fetch_all(executor)
        .await
}

pub(super) async fn insert_role_grant(
    connection: &mut PgConnection,
    identity_id: IdentityId,
    role: SystemRole,
    community: Option<CommunityId>,
    granted_by: Option<IdentityId>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "INSERT INTO role_grants (identity_id, role, community_id, granted_by)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT ON CONSTRAINT role_grants_key DO NOTHING",
    )
    .bind(identity_id)
    .bind(role.key())
    .bind(community)
    .bind(granted_by)
    .execute(connection)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub(super) async fn delete_role_grant(
    connection: &mut PgConnection,
    identity_id: IdentityId,
    role: SystemRole,
    community: Option<CommunityId>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "DELETE FROM role_grants
         WHERE identity_id = $1 AND role = $2 AND community_id IS NOT DISTINCT FROM $3",
    )
    .bind(identity_id)
    .bind(role.key())
    .bind(community)
    .execute(connection)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub(super) async fn delete_role_grants_of(
    connection: &mut PgConnection,
    identity_id: IdentityId,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query("DELETE FROM role_grants WHERE identity_id = $1")
        .bind(identity_id)
        .execute(connection)
        .await?;
    Ok(result.rows_affected())
}

#[derive(sqlx::FromRow)]
struct IdentityGrantRow {
    role: String,
    community_id: Option<CommunityId>,
    granted_by: Option<Uuid>,
    created_at: String,
}

pub(super) async fn list_identity_grants(
    executor: impl PgExecutor<'_>,
    identity_id: IdentityId,
) -> Result<Vec<IdentityGrant>, sqlx::Error> {
    let rows: Vec<IdentityGrantRow> = sqlx::query_as(concat!(
        "SELECT role, community_id, granted_by, ",
        utc_timestamp!("created_at"),
        " AS created_at
         FROM role_grants
         WHERE identity_id = $1
         ORDER BY role, community_id"
    ))
    .bind(identity_id)
    .fetch_all(executor)
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(|row| {
            SystemRole::parse(&row.role).map(|role| IdentityGrant {
                role,
                community_id: row.community_id,
                granted_by: row.granted_by,
                created_at: row.created_at,
            })
        })
        .collect())
}

pub(super) async fn count_role_holders(
    executor: impl PgExecutor<'_>,
) -> Result<Vec<(String, i64)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT role, count(*) FROM role_grants GROUP BY role
         UNION ALL
         SELECT 'platform_owner', count(*) FROM platform_ownership",
    )
    .fetch_all(executor)
    .await
}

macro_rules! grant_holder_columns {
    () => {
        "identities.id AS identity_id,
         identities.username,
         COALESCE(profiles.display_name, identities.username) AS display_name,
         identities.kind"
    };
}

pub(super) async fn list_role_grants(
    executor: impl PgExecutor<'_>,
    role: SystemRole,
    community: Option<CommunityId>,
    before: Option<TimestampCursor>,
    limit: i64,
) -> Result<Vec<GrantHolder>, sqlx::Error> {
    sqlx::query_as(concat!(
        "SELECT ",
        grant_holder_columns!(),
        ", role_grants.community_id,
           role_grants.granted_by, ",
        utc_timestamp!("role_grants.created_at"),
        " AS created_at,
           (extract(epoch FROM role_grants.created_at) * 1000000)::int8 AS created_at_micros
         FROM role_grants
         JOIN identities ON identities.id = role_grants.identity_id
         LEFT JOIN profiles ON profiles.identity_id = identities.id
         WHERE role_grants.role = $1
           AND role_grants.community_id IS NOT DISTINCT FROM $2
           AND (role_grants.created_at, role_grants.identity_id) < (
               COALESCE('epoch'::timestamptz + $3 * interval '1 microsecond', 'infinity'),
               $4
           )
         ORDER BY role_grants.created_at DESC, role_grants.identity_id DESC
         LIMIT $5"
    ))
    .bind(role.key())
    .bind(community)
    .bind(before.map(|cursor| cursor.micros))
    .bind(before.map_or(Uuid::max(), |cursor| cursor.id))
    .bind(limit)
    .fetch_all(executor)
    .await
}

pub(super) async fn find_owner_holder(
    executor: impl PgExecutor<'_>,
) -> Result<Option<GrantHolder>, sqlx::Error> {
    sqlx::query_as(concat!(
        "SELECT ",
        grant_holder_columns!(),
        ", NULL::uuid AS community_id,
           NULL::uuid AS granted_by, ",
        utc_timestamp!("platform_ownership.since"),
        " AS created_at,
           (extract(epoch FROM platform_ownership.since) * 1000000)::int8 AS created_at_micros
         FROM platform_ownership
         JOIN identities ON identities.id = platform_ownership.identity_id
         LEFT JOIN profiles ON profiles.identity_id = identities.id"
    ))
    .fetch_optional(executor)
    .await
}

macro_rules! found_identity_columns {
    () => {
        concat!(
            "identities.id,
             identities.username,
             COALESCE(profiles.display_name, identities.username) AS display_name,
             identities.kind,
             (identities.kind = 'bot'
                 OR (identities.kind = 'user'
                     AND users.id IS NOT NULL
                     AND users.verification_deadline IS NULL)) AS verified,
             EXISTS (
                 SELECT 1 FROM account_restrictions
                 WHERE account_restrictions.identity_id = identities.id AND ",
            restriction_is_active!(),
            "    ) AS restricted,
             to_char(identities.created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                 AS created_at,
             (extract(epoch FROM identities.created_at) * 1000000)::int8 AS created_at_micros
             FROM identities
             LEFT JOIN profiles ON profiles.identity_id = identities.id
             LEFT JOIN users ON users.id = identities.id"
        )
    };
}

pub(super) async fn find_identities_by_prefix(
    executor: impl PgExecutor<'_>,
    username_prefix: &str,
    holder_roles: Option<&[&str]>,
    limit: i64,
) -> Result<Vec<FoundIdentity>, sqlx::Error> {
    sqlx::query_as(concat!(
        "SELECT * FROM (
             SELECT ",
        found_identity_columns!(),
        "    WHERE identities.username LIKE $1
         ) AS found
         WHERE $2::text[] IS NULL
             OR (found.kind = 'user'
                 AND found.verified
                 AND NOT found.restricted
                 AND (EXISTS (
                          SELECT 1 FROM role_grants
                          WHERE role_grants.identity_id = found.id
                            AND role_grants.community_id IS NULL
                            AND role_grants.role = ANY($2))
                      OR EXISTS (
                          SELECT 1 FROM platform_ownership
                          WHERE platform_ownership.identity_id = found.id)))
         ORDER BY found.username
         LIMIT $3"
    ))
    .bind(format!("{}%", escape_like_wildcards(username_prefix)))
    .bind(holder_roles)
    .bind(limit)
    .fetch_all(executor)
    .await
}

pub(super) async fn list_identities(
    executor: impl PgExecutor<'_>,
    before: Option<TimestampCursor>,
    limit: i64,
) -> Result<Vec<FoundIdentity>, sqlx::Error> {
    sqlx::query_as(concat!(
        "SELECT ",
        found_identity_columns!(),
        " WHERE (identities.created_at, identities.id) < (
               COALESCE('epoch'::timestamptz + $1 * interval '1 microsecond', 'infinity'),
               $2
           )
         ORDER BY identities.created_at DESC, identities.id DESC
         LIMIT $3"
    ))
    .bind(before.map(|cursor| cursor.micros))
    .bind(before.map_or(Uuid::max(), |cursor| cursor.id))
    .bind(limit)
    .fetch_all(executor)
    .await
}

pub(super) async fn find_identity_overview(
    executor: impl PgExecutor<'_>,
    identity: Uuid,
) -> Result<Option<FoundIdentity>, sqlx::Error> {
    sqlx::query_as(concat!(
        "SELECT ",
        found_identity_columns!(),
        " WHERE identities.id = $1"
    ))
    .bind(identity)
    .fetch_optional(executor)
    .await
}

fn escape_like_wildcards(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        if matches!(character, '\\' | '%' | '_') {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}
