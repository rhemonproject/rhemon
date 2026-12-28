// SPDX-License-Identifier: AGPL-3.0-only

use serde::Serialize;
use sqlx::PgPool;

use super::roles::{CommunityId, RoleId, SystemRole};
use crate::{
    accounts::IdentityId,
    moderation::utc_timestamp,
    pagination::{EXPORT_PAGE_SIZE, ExportPage},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct ExportedRoleCursor {
    role: SystemRole,
    community_id: Option<CommunityId>,
}

#[derive(sqlx::FromRow)]
struct ExportedRoleRow {
    role: String,
    community_id: Option<CommunityId>,
    assigned_at: String,
}

#[derive(Serialize)]
pub(crate) struct ExportedRole {
    id: RoleId,
    key: SystemRole,
    name: &'static str,
    community_id: Option<CommunityId>,
    assigned_at: String,
}

pub(crate) async fn list_exported_roles(
    pool: &PgPool,
    account: IdentityId,
    after: Option<ExportedRoleCursor>,
) -> Result<ExportPage<ExportedRole, ExportedRoleCursor>, sqlx::Error> {
    let rows: Vec<ExportedRoleRow> = sqlx::query_as(concat!(
        "SELECT role, community_id, ",
        utc_timestamp!("created_at"),
        " AS assigned_at
         FROM role_grants
         WHERE identity_id = $1
           AND ($2::text IS NULL
                OR (role, COALESCE(community_id, '00000000-0000-0000-0000-000000000000'::uuid))
                   > ($2, COALESCE($3, '00000000-0000-0000-0000-000000000000'::uuid)))
         ORDER BY role, COALESCE(community_id, '00000000-0000-0000-0000-000000000000'::uuid)
         LIMIT $4"
    ))
    .bind(account)
    .bind(after.map(|cursor| cursor.role.key()))
    .bind(after.and_then(|cursor| cursor.community_id))
    .bind(EXPORT_PAGE_SIZE)
    .fetch_all(pool)
    .await?;
    let roles: Vec<ExportedRole> = rows
        .into_iter()
        .filter_map(|row| {
            SystemRole::parse(&row.role).map(|role| ExportedRole {
                id: role.id(),
                key: role,
                name: role.name(),
                community_id: row.community_id,
                assigned_at: row.assigned_at,
            })
        })
        .collect();
    Ok(ExportPage::from_rows(roles, |role: &ExportedRole| {
        ExportedRoleCursor {
            role: role.key,
            community_id: role.community_id,
        }
    }))
}
