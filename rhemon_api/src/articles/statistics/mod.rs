// SPDX-License-Identifier: AGPL-3.0-only

mod handlers;
mod repository;
mod service;

pub(super) use handlers::routes;
pub use service::{
    ArticleAuthors, ArticleStatistics, EncyclopediaStatistics, find_article_statistics,
    find_encyclopedia_statistics,
};
