// SPDX-License-Identifier: AGPL-3.0-only

use sqlx::{PgConnection, PgPool};

use crate::articles::ArticleId;

#[derive(sqlx::FromRow)]
pub(super) struct ArticleStatisticsRow {
    pub(super) revisions: i64,
    pub(super) people: i64,
    pub(super) bots: i64,
}

#[derive(sqlx::FromRow)]
pub(super) struct EncyclopediaStatisticsRow {
    pub(super) articles: i64,
    pub(super) languages: i64,
    pub(super) revisions: i64,
}

pub(super) async fn count_article_revisions(
    connection: &mut PgConnection,
    article: ArticleId,
) -> Result<ArticleStatisticsRow, sqlx::Error> {
    sqlx::query_as(
        "SELECT count(*) AS revisions,
                count(DISTINCT article_revisions.author_identity_id)
                    FILTER (WHERE identities.kind = 'user') AS people,
                count(DISTINCT article_revisions.author_identity_id)
                    FILTER (WHERE identities.kind = 'bot') AS bots
         FROM article_revisions
         JOIN identities ON identities.id = article_revisions.author_identity_id
         WHERE article_revisions.article_id = $1",
    )
    .bind(article)
    .fetch_one(connection)
    .await
}

pub(super) async fn count_encyclopedia(
    pool: &PgPool,
) -> Result<EncyclopediaStatisticsRow, sqlx::Error> {
    sqlx::query_as(
        "SELECT (SELECT count(*) FROM articles) AS articles,
                (SELECT count(DISTINCT language) FROM articles WHERE language <> 'und')
                    AS languages,
                (SELECT count(*) FROM article_revisions) AS revisions",
    )
    .fetch_one(pool)
    .await
}
