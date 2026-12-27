// SPDX-License-Identifier: AGPL-3.0-only

use axum::{
    Router,
    extract::{Path, State, rejection::PathRejection},
    http::HeaderMap,
    response::Response,
    routing::get,
};
use serde::Serialize;

use super::{
    ArticleAuthors, ArticleStatistics, EncyclopediaStatistics, find_article_statistics,
    find_encyclopedia_statistics,
};
use crate::{
    articles::handlers::{parse_article_path, respond_with_article_json},
    caching::respond_with_public_json,
    error::ApiError,
    state::AppState,
};

pub(in crate::articles) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/statistics", get(get_encyclopedia_statistics))
        .route(
            "/api/v1/articles/{article}/statistics",
            get(get_article_statistics),
        )
}

#[derive(Serialize)]
struct ArticleStatisticsResponse {
    revisions: i64,
    authors: ArticleAuthorsResponse,
}

#[derive(Serialize)]
struct ArticleAuthorsResponse {
    people: i64,
    bots: i64,
}

impl From<&ArticleStatistics> for ArticleStatisticsResponse {
    fn from(statistics: &ArticleStatistics) -> Self {
        let ArticleAuthors { people, bots } = statistics.authors;
        Self {
            revisions: statistics.revisions,
            authors: ArticleAuthorsResponse { people, bots },
        }
    }
}

#[derive(Serialize)]
struct EncyclopediaStatisticsResponse {
    articles: i64,
    languages: i64,
    revisions: i64,
}

impl From<EncyclopediaStatistics> for EncyclopediaStatisticsResponse {
    fn from(statistics: EncyclopediaStatistics) -> Self {
        Self {
            articles: statistics.articles,
            languages: statistics.languages,
            revisions: statistics.revisions,
        }
    }
}

async fn get_article_statistics(
    State(state): State<AppState>,
    path: Result<Path<String>, PathRejection>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let lookup = parse_article_path(path)?;
    let statistics = find_article_statistics(&state.db, &lookup).await?;
    respond_with_article_json(
        &headers,
        &lookup,
        statistics.language,
        &statistics.slug,
        &ArticleStatisticsResponse::from(&statistics),
    )
}

async fn get_encyclopedia_statistics(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let statistics = find_encyclopedia_statistics(&state.db)
        .await
        .map_err(ApiError::internal)?;
    respond_with_public_json(&headers, &EncyclopediaStatisticsResponse::from(statistics))
}
