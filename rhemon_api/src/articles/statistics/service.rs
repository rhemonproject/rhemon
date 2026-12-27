// SPDX-License-Identifier: AGPL-3.0-only

use sqlx::PgPool;

use super::repository::{self, ArticleStatisticsRow, EncyclopediaStatisticsRow};
use crate::{
    articles::{ArticleLookup, FindArticleError, repository::find_article_head},
    content_language::ContentLanguage,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleStatistics {
    pub slug: String,
    pub language: ContentLanguage,
    pub revisions: i64,
    pub authors: ArticleAuthors,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArticleAuthors {
    pub people: i64,
    pub bots: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncyclopediaStatistics {
    pub articles: i64,
    pub languages: i64,
    pub revisions: i64,
}

pub async fn find_article_statistics(
    db: &PgPool,
    article: &ArticleLookup,
) -> Result<ArticleStatistics, FindArticleError> {
    let mut transaction = db.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *transaction)
        .await?;
    let head = find_article_head(&mut transaction, article)
        .await?
        .ok_or(FindArticleError::NotFound)?;
    let ArticleStatisticsRow {
        revisions,
        people,
        bots,
    } = repository::count_article_revisions(&mut transaction, head.id).await?;
    transaction.commit().await?;
    Ok(ArticleStatistics {
        slug: head.slug,
        language: ContentLanguage::from_stored(&head.language),
        revisions,
        authors: ArticleAuthors { people, bots },
    })
}

pub async fn find_encyclopedia_statistics(
    db: &PgPool,
) -> Result<EncyclopediaStatistics, sqlx::Error> {
    let EncyclopediaStatisticsRow {
        articles,
        languages,
        revisions,
    } = repository::count_encyclopedia(db).await?;
    Ok(EncyclopediaStatistics {
        articles,
        languages,
        revisions,
    })
}
