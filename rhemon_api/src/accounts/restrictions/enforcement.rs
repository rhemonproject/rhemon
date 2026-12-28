// SPDX-License-Identifier: AGPL-3.0-only

use serde_json::json;
use sqlx::{PgConnection, PgExecutor};

use super::repository;
use crate::{
    accounts::IdentityId,
    error::{ApiError, ErrorDetails},
    permissions::{Contribution, find_authority},
};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the account is restricted and cannot make changes")]
pub struct AccountRestricted {
    pub reason: String,
    pub expires_at: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("this account may not make this kind of contribution")]
pub struct ContributionRefused;

#[derive(Debug, thiserror::Error)]
pub enum ContributionError {
    #[error(transparent)]
    Restricted(#[from] AccountRestricted),
    #[error(transparent)]
    Refused(#[from] ContributionRefused),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl From<AccountRestricted> for ApiError {
    fn from(restricted: AccountRestricted) -> Self {
        let message = restricted.to_string();
        let mut details = ErrorDetails::new();
        details.insert("reason".to_owned(), json!(restricted.reason));
        details.insert("expires_at".to_owned(), json!(restricted.expires_at));
        Self::forbidden_with_details("account_restricted", message, details)
    }
}

impl From<ContributionRefused> for ApiError {
    fn from(refused: ContributionRefused) -> Self {
        Self::forbidden("permission_denied", refused)
    }
}

impl From<ContributionError> for ApiError {
    fn from(error: ContributionError) -> Self {
        match error {
            ContributionError::Restricted(restricted) => restricted.into(),
            ContributionError::Refused(refused) => refused.into(),
            ContributionError::Database(error) => Self::internal(error),
        }
    }
}

pub(crate) async fn is_restricted(
    executor: impl PgExecutor<'_>,
    identity: IdentityId,
) -> Result<bool, sqlx::Error> {
    Ok(repository::find_active_restriction(executor, identity)
        .await?
        .is_some())
}

pub(crate) async fn require_unrestricted(
    transaction: &mut PgConnection,
    identity: IdentityId,
) -> Result<(), ContributionError> {
    repository::share_contributions_lock(&mut *transaction, identity).await?;
    reject_active_restriction(transaction, identity).await
}

pub(crate) async fn require_contribution(
    transaction: &mut PgConnection,
    identity: IdentityId,
    required: &[Contribution],
) -> Result<(), ContributionError> {
    require_unrestricted(&mut *transaction, identity).await?;
    let held = find_authority(&mut *transaction, identity)
        .await?
        .contributions();
    if required
        .iter()
        .all(|contribution| held.contains(contribution))
    {
        Ok(())
    } else {
        Err(ContributionRefused.into())
    }
}

pub(super) async fn reject_active_restriction(
    executor: impl PgExecutor<'_>,
    identity: IdentityId,
) -> Result<(), ContributionError> {
    match repository::find_active_restriction(executor, identity).await? {
        Some(restriction) => Err(AccountRestricted {
            reason: restriction.reason,
            expires_at: restriction.expires_at,
        }
        .into()),
        None => Ok(()),
    }
}
