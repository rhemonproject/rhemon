// SPDX-License-Identifier: AGPL-3.0-only

use sqlx::PgPool;

use crate::articles::{
    ArticlePage, ArticlePreview, ArticleSummary, previews::load_previews,
    repository::find_featured_candidates,
};

const FEATURED_CANDIDATES: i64 = 5;

#[derive(Debug, Clone)]
pub struct FeaturedArticle {
    pub day: String,
    pub article: Option<(ArticleSummary, ArticlePreview)>,
}

pub async fn find_featured_article(db: &PgPool) -> Result<FeaturedArticle, sqlx::Error> {
    let (day, candidates) = find_featured_candidates(db, FEATURED_CANDIDATES).await?;
    let page = ArticlePage {
        articles: candidates.into_iter().map(ArticleSummary::from).collect(),
        next_cursor: None,
    };
    let mut previews = load_previews(db, &page).await?;
    let article = page.articles.into_iter().find_map(|article| {
        let preview = previews.remove(&article.article_id)?;
        preview.image.is_some().then_some((article, preview))
    });
    Ok(FeaturedArticle { day, article })
}
