// SPDX-License-Identifier: AGPL-3.0-only

use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::repository;
use crate::{
    accounts::IdentityId,
    articles::ArticleId,
    articles::repository::find_article_community,
    error::{ApiError, ErrorDetails},
    permissions::{CommunityPermission, find_authority},
};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the article is protected from changes")]
pub struct ArticleProtected {
    pub expires_at: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum EditArticleError {
    #[error(transparent)]
    Protected(#[from] ArticleProtected),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl From<ArticleProtected> for ApiError {
    fn from(protected: ArticleProtected) -> Self {
        let message = protected.to_string();
        let mut details = ErrorDetails::new();
        details.insert("expires_at".to_owned(), json!(protected.expires_at));
        Self::forbidden_with_details("article_protected", message, details)
    }
}

pub(in crate::articles) async fn require_editable(
    connection: &mut PgConnection,
    article: ArticleId,
    actor: IdentityId,
) -> Result<(), EditArticleError> {
    let Some(protection) = repository::find_active_protection(&mut *connection, article).await?
    else {
        return Ok(());
    };
    if may_edit_protected(connection, article, actor).await? {
        return Ok(());
    }
    Err(ArticleProtected {
        expires_at: protection.expires_at,
    }
    .into())
}

pub(in crate::articles) async fn may_edit_protected(
    connection: &mut PgConnection,
    article: ArticleId,
    actor: IdentityId,
) -> Result<bool, sqlx::Error> {
    let Some(community) = find_article_community(&mut *connection, article).await? else {
        return Ok(false);
    };
    let authority = find_authority(connection, actor).await?;
    Ok(authority.holds_in_community(CommunityPermission::ContentArticleEditProtected, community))
}

pub(in crate::articles) async fn require_translations_editable(
    connection: &mut PgConnection,
    translation_group: Uuid,
    actor: IdentityId,
) -> Result<(), EditArticleError> {
    for article in
        repository::find_protected_translations(&mut *connection, translation_group).await?
    {
        require_editable(connection, article, actor).await?;
    }
    Ok(())
}
