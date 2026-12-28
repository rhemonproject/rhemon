// SPDX-License-Identifier: AGPL-3.0-only

use serde_json::json;
use sqlx::PgPool;

use super::{repository, roles::SystemRole};
use crate::{
    accounts::{Username, find_verified_user_by_username, is_restricted},
    audit::{AuditEvent, record_audit_event},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdministratorGrant {
    NewlyAssigned,
    AlreadyAssigned,
    PlatformOwner,
}

#[derive(Debug, thiserror::Error)]
pub enum GrantAdministratorError {
    #[error("no verified account has this username")]
    UnknownAccount,
    #[error("the account is restricted; lift the restriction before granting")]
    AccountRestricted,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

pub async fn grant_administrator(
    pool: &PgPool,
    username: &str,
) -> Result<AdministratorGrant, GrantAdministratorError> {
    let username =
        Username::parse(username).map_err(|_| GrantAdministratorError::UnknownAccount)?;

    let mut transaction = pool.begin().await?;
    repository::lock_role_changes(&mut transaction).await?;
    let user_id = find_verified_user_by_username(&mut *transaction, &username)
        .await?
        .ok_or(GrantAdministratorError::UnknownAccount)?;
    if repository::find_platform_owner(&mut *transaction).await? == Some(user_id) {
        return Ok(AdministratorGrant::PlatformOwner);
    }
    if is_restricted(&mut *transaction, user_id).await? {
        return Err(GrantAdministratorError::AccountRestricted);
    }

    let role = SystemRole::PlatformAdmin;
    let newly_assigned =
        repository::insert_role_grant(&mut transaction, user_id, role, None, None).await?;
    if !newly_assigned {
        return Ok(AdministratorGrant::AlreadyAssigned);
    }
    record_audit_event(
        &mut transaction,
        AuditEvent {
            actor: None,
            action: "administrator.granted",
            target_type: "identity",
            target_id: user_id.as_uuid(),
            details: json!({
                "source": "command_line",
                "role_id": role.id(),
                "role_key": role.key(),
                "newly_assigned": true,
            }),
        },
    )
    .await?;
    transaction.commit().await?;
    Ok(AdministratorGrant::NewlyAssigned)
}
