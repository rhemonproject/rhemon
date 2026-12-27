// SPDX-License-Identifier: AGPL-3.0-only

use axum::{Router, extract::State, http::HeaderMap, response::Response, routing::get};

use super::find_featured_article;
use crate::{
    articles::responses::FeaturedArticleResponse, caching::respond_with_public_json,
    error::ApiError, state::AppState,
};

pub(in crate::articles) fn routes() -> Router<AppState> {
    Router::new().route("/api/v1/featured-article", get(get_featured_article))
}

async fn get_featured_article(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let featured = find_featured_article(&state.db)
        .await
        .map_err(ApiError::internal)?;
    respond_with_public_json(&headers, &FeaturedArticleResponse::from(&featured))
}
