// SPDX-License-Identifier: AGPL-3.0-only

use serde_json::json;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{repository, roles::SystemRole};
use crate::{
    accounts::{IdentityId, Username},
    audit::{AuditEvent, record_audit_event},
    instance::{AdmissionSource, InstanceAccess, insert_admission, read_settings},
    moderation::utc_timestamp,
};

const IDENTITY_TARGET: &str = "identity";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviousOwnerRole {
    PlatformAdmin,
    Member,
}

impl PreviousOwnerRole {
    pub fn parse(input: &str) -> Option<Self> {
        match input {
            "admin" => Some(Self::PlatformAdmin),
            "member" => Some(Self::Member),
            _ => None,
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::PlatformAdmin => SystemRole::PlatformAdmin.key(),
            Self::Member => SystemRole::Member.key(),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum OwnershipError {
    #[error("no account has this username")]
    UnknownAccount,
    #[error("only verified accounts of people can become the platform owner")]
    AccountNotEligible,
    #[error("the confirmation does not match the identity id of the account")]
    ConfirmationMismatch,
    #[error("the account is already the platform owner")]
    AlreadyOwner,
    #[error("a platform owner exists; choose --previous-owner admin or --previous-owner member")]
    PreviousOwnerRoleRequired,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

#[derive(Debug, sqlx::FromRow)]
pub struct OwnerCandidate {
    pub identity_id: Uuid,
    pub kind: String,
    pub registered_at: String,
    pub verified: bool,
    pub restricted: bool,
    pub owner: bool,
}

#[derive(Debug)]
pub struct OwnerInspection {
    pub candidate: OwnerCandidate,
    pub current_owner: Option<String>,
}

#[derive(Debug)]
pub struct OwnerTransfer {
    pub previous_owner: Option<IdentityId>,
    pub ended_restriction: Option<Uuid>,
    pub admission_created: bool,
    pub removed_platform_admin: bool,
    pub removed_role_grants: u64,
    pub removed_previous_owner_grants: u64,
}

pub async fn show_platform_owner(pool: &PgPool) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT identities.username
         FROM platform_ownership
         JOIN identities ON identities.id = platform_ownership.identity_id",
    )
    .fetch_optional(pool)
    .await
}

pub async fn inspect_owner_candidate(
    pool: &PgPool,
    username: &str,
) -> Result<OwnerInspection, OwnershipError> {
    let username = Username::parse(username).map_err(|_| OwnershipError::UnknownAccount)?;
    let mut connection = pool.acquire().await?;
    let candidate = find_candidate(&mut connection, &username)
        .await?
        .ok_or(OwnershipError::UnknownAccount)?;
    let current_owner = show_platform_owner(pool).await?;
    Ok(OwnerInspection {
        candidate,
        current_owner,
    })
}

async fn find_candidate(
    connection: &mut PgConnection,
    username: &Username,
) -> Result<Option<OwnerCandidate>, sqlx::Error> {
    sqlx::query_as(concat!(
        "SELECT identities.id AS identity_id, identities.kind, ",
        utc_timestamp!("identities.created_at"),
        " AS registered_at,
           (identities.kind = 'user'
            AND users.id IS NOT NULL
            AND users.verification_deadline IS NULL) AS verified,
           EXISTS (SELECT 1 FROM account_restrictions
                   WHERE account_restrictions.identity_id = identities.id
                     AND account_restrictions.ended_at IS NULL
                     AND (account_restrictions.expires_at IS NULL
                          OR account_restrictions.expires_at > now())) AS restricted,
           EXISTS (SELECT 1 FROM platform_ownership
                   WHERE platform_ownership.identity_id = identities.id) AS owner
         FROM identities
         LEFT JOIN users ON users.id = identities.id
         WHERE identities.username = $1"
    ))
    .bind(username.as_str())
    .fetch_optional(connection)
    .await
}

pub async fn set_platform_owner(
    pool: &PgPool,
    username: &str,
    confirmation: Uuid,
    previous_owner_role: Option<PreviousOwnerRole>,
) -> Result<OwnerTransfer, OwnershipError> {
    let username = Username::parse(username).map_err(|_| OwnershipError::UnknownAccount)?;
    let mut transaction = pool.begin().await?;
    repository::lock_role_changes(&mut transaction).await?;
    let candidate = find_candidate(&mut transaction, &username)
        .await?
        .ok_or(OwnershipError::UnknownAccount)?;
    if candidate.identity_id != confirmation {
        return Err(OwnershipError::ConfirmationMismatch);
    }
    if !candidate.verified {
        return Err(OwnershipError::AccountNotEligible);
    }
    let owner = IdentityId::from_uuid(candidate.identity_id);
    let previous_owner = repository::find_platform_owner(&mut *transaction).await?;
    if previous_owner == Some(owner) {
        return Err(OwnershipError::AlreadyOwner);
    }
    let previous_owner_role = match (previous_owner, previous_owner_role) {
        (Some(_), None) => return Err(OwnershipError::PreviousOwnerRoleRequired),
        (Some(_), Some(role)) => Some(role),
        (None, _) => None,
    };

    let ended_restriction = end_active_restriction(&mut transaction, owner).await?;
    let settings = read_settings(&mut *transaction).await?;
    let admission_created = settings.access == InstanceAccess::Private
        && insert_admission(&mut transaction, owner, AdmissionSource::CommandLine).await?;
    let removed_platform_admin =
        repository::delete_role_grant(&mut transaction, owner, SystemRole::PlatformAdmin, None)
            .await?;
    let removed_role_grants = repository::delete_role_grants_of(&mut transaction, owner).await?;
    let removed_previous_owner_grants = match previous_owner {
        Some(previous) => repository::delete_role_grants_of(&mut transaction, previous).await?,
        None => 0,
    };

    sqlx::query(
        "INSERT INTO platform_ownership (identity_id) VALUES ($1)
         ON CONFLICT (singleton) DO UPDATE
         SET identity_id = EXCLUDED.identity_id, since = clock_timestamp()",
    )
    .bind(owner)
    .execute(&mut *transaction)
    .await?;
    if let (Some(previous), Some(PreviousOwnerRole::PlatformAdmin)) =
        (previous_owner, previous_owner_role)
    {
        repository::insert_role_grant(
            &mut transaction,
            previous,
            SystemRole::PlatformAdmin,
            None,
            None,
        )
        .await?;
    }
    sqlx::query(
        "INSERT INTO platform_ownership_changes
             (id, previous_owner_id, owner_id, previous_owner_role, source)
         VALUES ($1, $2, $3, $4, 'command_line')",
    )
    .bind(Uuid::now_v7())
    .bind(previous_owner)
    .bind(owner)
    .bind(previous_owner_role.map(PreviousOwnerRole::key))
    .execute(&mut *transaction)
    .await?;

    if let Some(restriction) = ended_restriction {
        record(
            &mut transaction,
            "account.restriction_lifted",
            owner,
            json!({ "restriction_id": restriction, "source": "command_line" }),
        )
        .await?;
    }
    if admission_created {
        record(
            &mut transaction,
            "admission.granted",
            owner,
            json!({ "admission_source": "command_line", "source": "command_line" }),
        )
        .await?;
    }
    record(
        &mut transaction,
        "platform_owner.assigned",
        owner,
        json!({
            "previous_owner_id": previous_owner,
            "previous_owner_role": previous_owner_role.map(PreviousOwnerRole::key),
            "ended_restriction_id": ended_restriction,
            "admission_created": admission_created,
            "removed_platform_admin": removed_platform_admin,
            "removed_role_grants": removed_role_grants,
            "removed_previous_owner_grants": removed_previous_owner_grants,
            "source": "command_line",
        }),
    )
    .await?;
    transaction.commit().await?;

    Ok(OwnerTransfer {
        previous_owner,
        ended_restriction,
        admission_created,
        removed_platform_admin,
        removed_role_grants,
        removed_previous_owner_grants,
    })
}

async fn end_active_restriction(
    connection: &mut PgConnection,
    identity: IdentityId,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "UPDATE account_restrictions
         SET ended_at = greatest(clock_timestamp(), created_at), ended_source = 'command_line'
         WHERE identity_id = $1
           AND ended_at IS NULL
           AND (expires_at IS NULL OR expires_at > now())
         RETURNING id",
    )
    .bind(identity)
    .fetch_optional(connection)
    .await
}

async fn record(
    connection: &mut PgConnection,
    action: &'static str,
    target: IdentityId,
    details: serde_json::Value,
) -> Result<(), sqlx::Error> {
    record_audit_event(
        connection,
        AuditEvent {
            actor: None,
            action,
            target_type: IDENTITY_TARGET,
            target_id: target.as_uuid(),
            details,
        },
    )
    .await
}
