// SPDX-License-Identifier: AGPL-3.0-only

#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
#[path = "common/moderation.rs"]
mod moderation;
#[path = "common/undetermined_articles.rs"]
mod undetermined_articles;

use std::{net::SocketAddr, num::NonZeroUsize, time::Duration};

use axum::{
    body::Body,
    extract::ConnectInfo,
    http::{
        Method, Request, StatusCode,
        header::{AUTHORIZATION, CACHE_CONTROL, CONTENT_TYPE},
    },
};
use http_body_util::BodyExt;
use moderation::{ApiResponse, BOT_RULES_VERSION, Session, TestApp, document, licence, parse_id};
use rhemon_api::{
    accounts::BotSettings,
    app::build_router,
    client_ip::TrustedProxies,
    config::{
        ArticleConfig, BotConfig, DraftConfig, EmailVerificationConfig, RegistrationConfig,
        SessionConfig,
    },
    state::AppState,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use tower::ServiceExt;
use undetermined_articles::insert_undetermined_article;
use uuid::Uuid;

const GENEROUS_LIMIT: u32 = 10_000;
const DOCUMENT_WRITES: usize = 4;

fn statistics_app(pool: PgPool) -> TestApp {
    let mut app = TestApp::new(pool.clone());
    let sessions = SessionConfig {
        login_rate_limit_requests: GENEROUS_LIMIT,
        login_identifier_limit: GENEROUS_LIMIT,
        ..SessionConfig::default()
    };
    let articles = ArticleConfig {
        creation_limit: GENEROUS_LIMIT,
        publish_limit: GENEROUS_LIMIT,
        document_write_concurrency: NonZeroUsize::new(DOCUMENT_WRITES).unwrap(),
        ..ArticleConfig::default()
    };
    let bots = BotConfig {
        article_cooldown: Duration::ZERO,
        ..BotConfig::default()
    };
    let state = AppState::new(
        pool,
        &RegistrationConfig::default(),
        &EmailVerificationConfig::default(),
        &sessions,
        &articles,
        TrustedProxies::default(),
        None,
    )
    .with_drafts(&DraftConfig::default())
    .with_bots(
        BotSettings::new(&bots, NonZeroUsize::new(DOCUMENT_WRITES).unwrap())
            .with_rules_version(Some(BOT_RULES_VERSION)),
    );
    app.router = build_router(state);
    app
}

struct Article {
    id: Uuid,
    slug: String,
    head: Uuid,
}

async fn create_article(app: &TestApp, author: &Session, language: &str) -> Article {
    let slug = format!("article-{}", Uuid::now_v7().simple());
    let created = app
        .write(
            Method::POST,
            "/api/v1/articles",
            author,
            json!({
                "slug": slug,
                "language": language,
                "document": document("article", "First"),
                "licence": licence()
            }),
        )
        .await
        .expect(StatusCode::CREATED);
    Article {
        id: parse_id(&created.body["id"]),
        slug,
        head: parse_id(&created.body["revision"]["id"]),
    }
}

fn revision_body(base: Uuid, title: &str) -> Value {
    json!({
        "base_revision_id": base,
        "summary": "Edit",
        "document": document("article", title),
        "licence": licence()
    })
}

async fn edit(app: &TestApp, author: &Session, article: &mut Article, title: &str) {
    let published = app
        .write(
            Method::POST,
            &format!("/api/v1/articles/{}/revisions", article.id),
            author,
            revision_body(article.head, title),
        )
        .await
        .expect(StatusCode::CREATED);
    article.head = parse_id(&published.body["revision"]["id"]);
}

async fn writing_bot(app: &TestApp, owner: &Session, username: &str) -> String {
    let created = app
        .write(
            Method::POST,
            "/api/v1/bots",
            owner,
            json!({
                "username": username,
                "description": "Fixes common spelling mistakes.",
                "rules": { "version": BOT_RULES_VERSION }
            }),
        )
        .await
        .expect(StatusCode::CREATED);
    let bot = parse_id(&created.body["bot"]["id"]);
    sqlx::query(
        "INSERT INTO bot_capability_grants (id, bot_id, capability, granted_by)
         VALUES ($1, $2, 'articles.edit', gen_random_uuid())",
    )
    .bind(Uuid::now_v7())
    .bind(bot)
    .execute(&app.pool)
    .await
    .unwrap();
    let body = format!("rbt_{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let secret = format!("{body}{:08x}", crc32fast::hash(body.as_bytes()));
    sqlx::query(
        "INSERT INTO bot_tokens
             (id, bot_id, name, token_hash, last_four, scopes, created_by, created_at, expires_at)
         VALUES ($1, $2, 'ci', $3, $4, ARRAY['articles.edit'], $5, now(),
                 now() + interval '1 day')",
    )
    .bind(Uuid::now_v7())
    .bind(bot)
    .bind(Sha256::digest(secret.as_bytes()).to_vec())
    .bind(&secret[secret.len() - 4..])
    .bind(owner.user_id)
    .execute(&app.pool)
    .await
    .unwrap();
    secret
}

async fn edit_as_bot(app: &TestApp, token: &str, article: &mut Article, title: &str) {
    let mut request = Request::post(format!("/api/v1/articles/{}/revisions", article.id))
        .header(AUTHORIZATION, format!("Bearer {token}"))
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(revision_body(article.head, title).to_string()))
        .unwrap();
    let peer = SocketAddr::new("192.0.2.10".parse().unwrap(), 50_000);
    request.extensions_mut().insert(ConnectInfo(peer));
    let response = app.router.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    assert_eq!(status, StatusCode::CREATED, "{body}");
    article.head = parse_id(&body["revision"]["id"]);
}

async fn statistics_of(app: &TestApp, path: &str) -> ApiResponse {
    app.read(path, None).await.expect(StatusCode::OK)
}

#[sqlx::test(migrations = "../migrations")]
async fn counts_revisions_and_authors_with_bots_apart(pool: PgPool) {
    let app = statistics_app(pool);
    let jane = app.sign_in("jane").await;
    let omar = app.sign_in("omar").await;
    let token = writing_bot(&app, &jane, "typo_bot").await;
    let mut article = create_article(&app, &jane, "en").await;
    edit(&app, &omar, &mut article, "Second").await;
    edit(&app, &jane, &mut article, "Third").await;
    edit_as_bot(&app, &token, &mut article, "Fourth").await;
    edit_as_bot(&app, &token, &mut article, "Fifth").await;
    let other = create_article(&app, &omar, "en").await;

    let statistics = statistics_of(&app, &format!("/api/v1/articles/{}/statistics", article.id))
        .await
        .body;
    let untouched = statistics_of(&app, &format!("/api/v1/articles/{}/statistics", other.id))
        .await
        .body;

    assert_eq!(
        statistics,
        json!({ "revisions": 5, "authors": { "people": 2, "bots": 1 } })
    );
    assert_eq!(
        untouched,
        json!({ "revisions": 1, "authors": { "people": 1, "bots": 0 } })
    );
}

#[sqlx::test(migrations = "../migrations")]
async fn caches_article_statistics_only_at_the_current_address(pool: PgPool) {
    let app = statistics_app(pool);
    let jane = app.sign_in("jane").await;
    let article = create_article(&app, &jane, "en").await;

    let by_address = statistics_of(
        &app,
        &format!("/api/v1/articles/en:{}/statistics", article.slug),
    )
    .await;
    let by_id = statistics_of(&app, &format!("/api/v1/articles/{}/statistics", article.id)).await;

    assert_eq!(by_address.headers[CACHE_CONTROL], "public, max-age=60");
    assert_eq!(by_id.headers[CACHE_CONTROL], "public, no-cache");
    assert_eq!(by_address.body, by_id.body);
}

#[sqlx::test(migrations = "../migrations")]
async fn answers_unknown_articles_with_not_found(pool: PgPool) {
    let app = statistics_app(pool);

    app.read(
        &format!("/api/v1/articles/{}/statistics", Uuid::now_v7()),
        None,
    )
    .await
    .expect_error(StatusCode::NOT_FOUND, "not_found");
    app.read("/api/v1/articles/en:missing/statistics", None)
        .await
        .expect_error(StatusCode::NOT_FOUND, "not_found");
}

#[sqlx::test(migrations = "../migrations")]
async fn counts_articles_languages_and_revisions(pool: PgPool) {
    let app = statistics_app(pool);
    let empty = statistics_of(&app, "/api/v1/statistics").await;
    assert_eq!(
        empty.body,
        json!({ "articles": 0, "languages": 0, "revisions": 0 })
    );
    assert_eq!(empty.headers[CACHE_CONTROL], "public, max-age=60");

    let jane = app.sign_in("jane").await;
    let mut english = create_article(&app, &jane, "en").await;
    edit(&app, &jane, &mut english, "Second").await;
    create_article(&app, &jane, "en").await;
    create_article(&app, &jane, "de").await;
    insert_undetermined_article(
        &app.pool,
        Uuid::now_v7(),
        jane.user_id,
        "undetermined",
        "Undetermined",
        &document("article", "Undetermined"),
    )
    .await;

    let counted = statistics_of(&app, "/api/v1/statistics").await.body;

    assert_eq!(
        counted,
        json!({ "articles": 4, "languages": 2, "revisions": 5 })
    );
}
