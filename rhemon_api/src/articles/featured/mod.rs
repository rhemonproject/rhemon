// SPDX-License-Identifier: AGPL-3.0-only

mod handlers;
mod service;

pub(super) use handlers::routes;
pub use service::{FeaturedArticle, find_featured_article};
