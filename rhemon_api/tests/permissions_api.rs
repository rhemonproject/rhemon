// SPDX-License-Identifier: AGPL-3.0-only

#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
#[path = "common/moderation.rs"]
mod moderation;

use std::{net::SocketAddr, time::Duration};

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{
        Method, Request, StatusCode,
        header::{CACHE_CONTROL, CONTENT_TYPE, COOKIE, SET_COOKIE},
    },
};
use http_body_util::BodyExt;
use moderation::{CENTRAL_COMMUNITY, ensure_platform_owner, grant_system_role};
use rhemon_api::{
    accounts::{
        EmailVerificationLimits, IdentityId, RecipientHashKey, confirm_email_verification,
        issue_email_verification,
    },
    app::build_router,
    client_ip::TrustedProxies,
    config::{ArticleConfig, EmailVerificationConfig, RegistrationConfig, SessionConfig},
    permissions::{
        AdministratorGrant, GrantAdministratorError, OwnershipError, PreviousOwnerRole,
        grant_administrator, inspect_owner_candidate, set_platform_owner, show_platform_owner,
    },
    state::AppState,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const CLIENT: &str = "198.51.100.7";
const PASSWORD: &str = "correct horse battery staple";
const UNLIMITED_REQUESTS: u32 = 1_000;
const ROLE_CHANGES_LOCK_KEY: i64 = 0x6573_6361_7270_726f;
const WAIT_ATTEMPTS: u32 = 400;
const WAIT_STEP: Duration = Duration::from_millis(25);

const ROLES: [(&str, &str, &str); 6] = [
    (
        "726f6c65-0000-4000-8000-000000000001",
        "platform_owner",
        "Platform owner",
    ),
    (
        "726f6c65-0000-4000-8000-000000000002",
        "platform_admin",
        "Platform administrator",
    ),
    (
        "726f6c65-0000-4000-8000-000000000003",
        "platform_moderator",
        "Platform moderator",
    ),
    (
        "726f6c65-0000-4000-8000-000000000004",
        "community_admin",
        "Community administrator",
    ),
    (
        "726f6c65-0000-4000-8000-000000000005",
        "community_moderator",
        "Community moderator",
    ),
    ("726f6c65-0000-4000-8000-000000000006", "member", "Member"),
];

const PERMISSION_CATALOG: [(&str, &str); 28] = [
    ("community.members.view", "community"),
    ("community.moderation.hide", "community"),
    ("community.roles.assign", "community"),
    ("content.article.create", "contribution"),
    ("content.article.edit", "contribution"),
    ("content.article.edit_protected", "community"),
    ("content.article.protect", "community"),
    ("content.article.publish", "contribution"),
    ("content.article.restore", "contribution"),
    ("content.discussion.comment", "contribution"),
    ("content.media.manage", "platform"),
    ("content.media.upload", "contribution"),
    ("content.redact", "platform"),
    ("platform.audit.view", "platform"),
    ("platform.bots.manage", "platform"),
    ("platform.members.manage", "platform"),
    ("platform.members.suspend", "platform"),
    ("platform.members.view", "platform"),
    ("platform.moderation.resolve", "platform"),
    ("platform.moderation.suspend", "platform"),
    ("platform.moderation.unsuspend", "platform"),
    ("platform.moderation.view", "platform"),
    ("platform.roles.assign", "platform"),
    ("platform.roles.revoke", "platform"),
    ("platform.roles.view", "platform"),
    ("platform.settings.manage", "platform"),
    ("platform.settings.view", "platform"),
    ("platform.staff.manage", "platform"),
];

const OWNER_PERMISSIONS: [&str; 17] = [
    "content.media.manage",
    "content.redact",
    "platform.audit.view",
    "platform.bots.manage",
    "platform.members.manage",
    "platform.members.suspend",
    "platform.members.view",
    "platform.moderation.resolve",
    "platform.moderation.suspend",
    "platform.moderation.unsuspend",
    "platform.moderation.view",
    "platform.roles.assign",
    "platform.roles.revoke",
    "platform.roles.view",
    "platform.settings.manage",
    "platform.settings.view",
    "platform.staff.manage",
];

const ADMIN_PERMISSIONS: [&str; 16] = [
    "content.media.manage",
    "content.redact",
    "platform.audit.view",
    "platform.bots.manage",
    "platform.members.manage",
    "platform.members.suspend",
    "platform.members.view",
    "platform.moderation.resolve",
    "platform.moderation.suspend",
    "platform.moderation.unsuspend",
    "platform.moderation.view",
    "platform.roles.assign",
    "platform.roles.revoke",
    "platform.roles.view",
    "platform.settings.manage",
    "platform.settings.view",
];

const MODERATOR_PERMISSIONS: [&str; 8] = [
    "content.media.manage",
    "platform.bots.manage",
    "platform.members.view",
    "platform.moderation.resolve",
    "platform.moderation.suspend",
    "platform.moderation.unsuspend",
    "platform.moderation.view",
    "platform.roles.view",
];

const COMMUNITY_ADMIN_PERMISSIONS: [&str; 5] = [
    "community.members.view",
    "community.moderation.hide",
    "community.roles.assign",
    "content.article.edit_protected",
    "content.article.protect",
];

const MODERATOR_CENTRAL_PERMISSIONS: [&str; 4] = [
    "community.members.view",
    "community.moderation.hide",
    "content.article.edit_protected",
    "content.article.protect",
];

const COMMUNITY_MODERATOR_PERMISSIONS: [&str; 3] = [
    "community.members.view",
    "community.moderation.hide",
    "content.article.edit_protected",
];

const CONTRIBUTIONS: [&str; 6] = [
    "content.article.create",
    "content.article.edit",
    "content.article.publish",
    "content.article.restore",
    "content.discussion.comment",
    "content.media.upload",
];

fn role_id(key: &str) -> &'static str {
    ROLES.iter().find(|role| role.1 == key).unwrap().0
}

fn role_reference(key: &str, community: Option<&str>) -> Value {
    let (id, key, name) = ROLES.iter().find(|role| role.1 == key).unwrap();
    json!({ "id": id, "key": key, "name": name, "community_id": community })
}

fn role_details(key: &str, community: Option<&str>) -> Value {
    let (id, key, name) = ROLES.iter().find(|role| role.1 == key).unwrap();
    json!({ "role_id": id, "role_key": key, "role_name": name, "community_id": community })
}

fn assignment_path(identity: Uuid, role: &str, community: Option<&str>) -> String {
    let path = format!("/api/v1/identities/{identity}/roles/{}", role_id(role));
    match community {
        Some(community) => format!("{path}?community={community}"),
        None => path,
    }
}

fn central() -> Option<&'static str> {
    Some(CENTRAL_COMMUNITY)
}

#[derive(Clone)]
struct TestApp {
    router: Router,
    pool: PgPool,
}

#[derive(Debug)]
struct ApiResponse {
    status: StatusCode,
    cache_control: Option<String>,
    body: Value,
}

impl ApiResponse {
    fn error_code(&self) -> &str {
        self.body["error"]["code"].as_str().unwrap()
    }

    #[track_caller]
    fn assert_error(&self, status: StatusCode, code: &str) {
        assert_eq!(self.status, status, "{}", self.body);
        assert_eq!(self.body["error"]["code"], code, "{}", self.body);
    }

    #[track_caller]
    fn assert_target_rank(&self) {
        self.assert_error(StatusCode::FORBIDDEN, "permission_denied");
        assert_eq!(
            self.body["error"]["details"]["reason"], "target_rank",
            "{}",
            self.body
        );
    }
}

#[derive(Clone)]
struct Session {
    cookie: String,
    csrf_token: String,
    identity_id: Uuid,
}

impl TestApp {
    fn new(pool: PgPool) -> Self {
        let registration = RegistrationConfig {
            rate_limit_requests: UNLIMITED_REQUESTS,
            ..RegistrationConfig::default()
        };
        let sessions = SessionConfig {
            login_rate_limit_requests: UNLIMITED_REQUESTS,
            login_identifier_limit: UNLIMITED_REQUESTS,
            ..SessionConfig::default()
        };
        let router = build_router(AppState::new(
            pool.clone(),
            &registration,
            &EmailVerificationConfig::default(),
            &sessions,
            &ArticleConfig::default(),
            TrustedProxies::default(),
            None,
        ));
        Self { router, pool }
    }

    async fn send(
        &self,
        method: Method,
        path: &str,
        session: Option<&Session>,
        csrf: bool,
        body: Option<Value>,
    ) -> ApiResponse {
        let mut builder = Request::builder().method(method).uri(path);
        if let Some(session) = session {
            builder = builder.header(COOKIE, &session.cookie);
            if csrf {
                builder = builder.header("x-csrf-token", &session.csrf_token);
            }
        }
        let mut request = match body {
            Some(body) => builder
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
            None => builder.body(Body::empty()).unwrap(),
        };
        let peer = SocketAddr::new(CLIENT.parse().unwrap(), 50_000);
        request.extensions_mut().insert(ConnectInfo(peer));

        let response = self.router.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let cache_control = response
            .headers()
            .get(CACHE_CONTROL)
            .map(|value| value.to_str().unwrap().to_owned());
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        ApiResponse {
            status,
            cache_control,
            body,
        }
    }

    async fn get(&self, path: &str, session: &Session) -> ApiResponse {
        self.send(Method::GET, path, Some(session), false, None)
            .await
    }

    async fn change(
        &self,
        method: Method,
        path: &str,
        session: &Session,
        body: Option<Value>,
    ) -> ApiResponse {
        self.send(method, path, Some(session), true, body).await
    }

    async fn register(&self, username: &str) -> Uuid {
        let body = json!({
            "username": username,
            "email": format!("{username}@example.com"),
            "password": PASSWORD,
        });
        let response = self
            .send(
                Method::POST,
                "/api/v1/auth/register",
                None,
                false,
                Some(body),
            )
            .await;
        assert_eq!(response.status, StatusCode::ACCEPTED);
        sqlx::query_scalar("SELECT id FROM identities WHERE username = $1")
            .bind(username)
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    async fn register_verified(&self, username: &str) -> Uuid {
        let id = self.register(username).await;
        let identity_id: IdentityId = sqlx::query_scalar("SELECT id FROM users WHERE id = $1")
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .unwrap();
        let limits = EmailVerificationLimits {
            per_recipient: UNLIMITED_REQUESTS,
            per_account: UNLIMITED_REQUESTS,
            window: Duration::from_secs(3600),
        };
        let key = RecipientHashKey::from_hex(&"5e".repeat(32)).unwrap();
        let issued = issue_email_verification(
            &self.pool,
            identity_id,
            &limits,
            &key,
            Duration::from_secs(3600),
        )
        .await
        .unwrap();
        confirm_email_verification(&self.pool, issued.token.as_str())
            .await
            .unwrap();
        id
    }

    async fn log_in(&self, username: &str) -> Session {
        let body = json!({ "identifier": username, "password": PASSWORD });
        let mut request = Request::builder()
            .method(Method::POST)
            .uri("/api/v1/auth/login")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let peer = SocketAddr::new(CLIENT.parse().unwrap(), 50_000);
        request.extensions_mut().insert(ConnectInfo(peer));
        let response = self.router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let cookie = response.headers()[SET_COOKIE]
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_owned();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        Session {
            cookie,
            csrf_token: body["csrf_token"].as_str().unwrap().to_owned(),
            identity_id: body["account"]["id"].as_str().unwrap().parse().unwrap(),
        }
    }

    async fn administrator(&self, username: &str) -> Session {
        self.register_verified(username).await;
        grant_administrator(&self.pool, username).await.unwrap();
        self.log_in(username).await
    }

    async fn member(&self, username: &str) -> Session {
        self.register_verified(username).await;
        self.log_in(username).await
    }

    async fn holder(&self, username: &str, role: &str) -> Session {
        let id = self.register_verified(username).await;
        grant_system_role(&self.pool, id, role).await;
        self.log_in(username).await
    }

    async fn owner(&self, username: &str) -> Session {
        let id = self.register_verified(username).await;
        set_platform_owner(&self.pool, username, id, None)
            .await
            .unwrap();
        self.log_in(username).await
    }

    async fn assign(
        &self,
        actor: &Session,
        identity: Uuid,
        role: &str,
        community: Option<&str>,
    ) -> ApiResponse {
        let path = assignment_path(identity, role, community);
        self.change(Method::PUT, &path, actor, None).await
    }

    async fn unassign(
        &self,
        actor: &Session,
        identity: Uuid,
        role: &str,
        community: Option<&str>,
    ) -> ApiResponse {
        let path = assignment_path(identity, role, community);
        self.change(Method::DELETE, &path, actor, None).await
    }

    async fn authority_of(&self, session: &Session) -> Value {
        let response = self.get("/api/v1/account/permissions", session).await;
        assert_eq!(response.status, StatusCode::OK, "{}", response.body);
        assert_eq!(response.cache_control.as_deref(), Some("no-store"));
        response.body
    }

    async fn identity_details(&self, viewer: &Session, identity: Uuid) -> Value {
        let response = self
            .get(&format!("/api/v1/identities/{identity}"), viewer)
            .await;
        assert_eq!(response.status, StatusCode::OK, "{}", response.body);
        response.body
    }

    async fn audit_actions(&self, session: &Session) -> Vec<String> {
        let response = self.get("/api/v1/audit-log", session).await;
        assert_eq!(response.status, StatusCode::OK);
        response.body["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| entry["action"].as_str().unwrap().to_owned())
            .collect()
    }

    async fn audit_entries(&self, target: Uuid) -> Vec<(String, Option<Uuid>, Value)> {
        sqlx::query_as(
            "SELECT action, actor_id, details FROM audit_log_entries
             WHERE target_id = $1 ORDER BY occurred_at, id",
        )
        .bind(target)
        .fetch_all(&self.pool)
        .await
        .unwrap()
    }

    async fn grants_of(&self, identity: Uuid) -> Vec<(String, Option<Uuid>)> {
        sqlx::query_as(
            "SELECT role, community_id FROM role_grants
             WHERE identity_id = $1 ORDER BY role, community_id",
        )
        .bind(identity)
        .fetch_all(&self.pool)
        .await
        .unwrap()
    }

    async fn count(&self, statement: &'static str) -> i64 {
        sqlx::query_scalar(statement)
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    async fn restrict(&self, identity: Uuid) -> Uuid {
        let id = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO account_restrictions (id, identity_id, reason, created_by)
             VALUES ($1, $2, 'Repeated spam', $3)",
        )
        .bind(id)
        .bind(identity)
        .bind(Uuid::now_v7())
        .execute(&self.pool)
        .await
        .unwrap();
        id
    }

    async fn insert_identity(&self, kind: &str, username: &str) -> Uuid {
        let id = Uuid::now_v7();
        sqlx::query("INSERT INTO identities (id, kind, username) VALUES ($1, $2, $3)")
            .bind(id)
            .bind(kind)
            .bind(username)
            .execute(&self.pool)
            .await
            .unwrap();
        id
    }

    async fn wait_for_lock_waiters(&self, expected: i64) {
        for _ in 0..WAIT_ATTEMPTS {
            let waiting = self
                .count(
                    "SELECT count(*) FROM pg_stat_activity
                     WHERE datname = current_database() AND wait_event_type = 'Lock'",
                )
                .await;
            if waiting >= expected {
                return;
            }
            tokio::time::sleep(WAIT_STEP).await;
        }
        panic!("no request waited for the lock");
    }
}

fn central_uuid() -> Option<Uuid> {
    Some(Uuid::parse_str(CENTRAL_COMMUNITY).unwrap())
}

fn usernames(response: &ApiResponse) -> Vec<&str> {
    response.body["identities"]
        .as_array()
        .unwrap()
        .iter()
        .map(|identity| identity["username"].as_str().unwrap())
        .collect()
}

#[sqlx::test(migrations = "../migrations")]
async fn grants_administrators_from_the_command_line(pool: PgPool) {
    let app = TestApp::new(pool);
    app.register_verified("alice").await;

    let first = grant_administrator(&app.pool, "alice").await.unwrap();
    let second = grant_administrator(&app.pool, "alice").await.unwrap();

    assert_eq!(first, AdministratorGrant::NewlyAssigned);
    assert_eq!(second, AdministratorGrant::AlreadyAssigned);
    let session = app.log_in("alice").await;
    let authority = app.authority_of(&session).await;
    assert_eq!(authority["owner"], false);
    assert_eq!(authority["rank"], 4);
    assert_eq!(
        authority["roles"],
        json!([role_reference("platform_admin", None)])
    );
    assert_eq!(authority["platform"], json!(ADMIN_PERMISSIONS));
    let log = app.get("/api/v1/audit-log", &session).await;
    let entries = log.body["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["action"], "administrator.granted");
    assert!(entries[0]["actor"].is_null());
    assert_eq!(entries[0]["target"]["type"], "identity");
    assert_eq!(entries[0]["target"]["username"], "alice");
    assert_eq!(
        entries[0]["details"],
        json!({
            "source": "command_line",
            "role_id": role_id("platform_admin"),
            "role_key": "platform_admin",
            "newly_assigned": true,
        })
    );
}

#[sqlx::test(migrations = "../migrations")]
async fn grants_administrators_whose_username_became_reserved(pool: PgPool) {
    let app = TestApp::new(pool);
    app.register_verified("alice").await;
    sqlx::query("UPDATE identities SET username = 'rhemon'")
        .execute(&app.pool)
        .await
        .unwrap();

    let grant = grant_administrator(&app.pool, "rhemon").await.unwrap();

    assert_eq!(grant, AdministratorGrant::NewlyAssigned);
}

#[sqlx::test(migrations = "../migrations")]
async fn grants_administrators_only_to_verified_unrestricted_accounts(pool: PgPool) {
    let app = TestApp::new(pool);
    app.register("penny").await;
    let mira = app.register_verified("mira").await;
    app.restrict(mira).await;

    for username in ["penny", "nobody", "not a username"] {
        let result = grant_administrator(&app.pool, username).await;

        assert!(
            matches!(result, Err(GrantAdministratorError::UnknownAccount)),
            "{username}: {result:?}"
        );
    }
    let restricted = grant_administrator(&app.pool, "mira").await;
    assert!(
        matches!(restricted, Err(GrantAdministratorError::AccountRestricted)),
        "{restricted:?}"
    );
    assert_eq!(app.count("SELECT count(*) FROM role_grants").await, 0);
    assert_eq!(app.count("SELECT count(*) FROM audit_log_entries").await, 0);
}

#[sqlx::test(migrations = "../migrations")]
async fn grant_administrator_leaves_the_platform_owner_unchanged(pool: PgPool) {
    let app = TestApp::new(pool);
    let owner = app.owner("olivia").await;

    let grant = grant_administrator(&app.pool, "olivia").await.unwrap();

    assert_eq!(grant, AdministratorGrant::PlatformOwner);
    assert!(app.grants_of(owner.identity_id).await.is_empty());
    assert_eq!(
        app.count("SELECT count(*) FROM audit_log_entries WHERE action = 'administrator.granted'")
            .await,
        0
    );
}

#[sqlx::test(migrations = "../migrations")]
async fn inspects_owner_candidates_without_changes(pool: PgPool) {
    let app = TestApp::new(pool);
    let alice = app.register_verified("alice").await;
    let penny = app.register("penny").await;

    let inspection = inspect_owner_candidate(&app.pool, "alice").await.unwrap();
    assert_eq!(inspection.candidate.identity_id, alice);
    assert_eq!(inspection.candidate.kind, "user");
    assert!(inspection.candidate.registered_at.ends_with('Z'));
    assert!(inspection.candidate.verified);
    assert!(!inspection.candidate.restricted);
    assert!(!inspection.candidate.owner);
    assert!(inspection.current_owner.is_none());

    let pending = inspect_owner_candidate(&app.pool, "penny").await.unwrap();
    assert_eq!(pending.candidate.identity_id, penny);
    assert!(!pending.candidate.verified);
    for username in ["nobody", "not a username"] {
        let result = inspect_owner_candidate(&app.pool, username).await;
        assert!(
            matches!(result, Err(OwnershipError::UnknownAccount)),
            "{username}"
        );
    }

    assert_eq!(show_platform_owner(&app.pool).await.unwrap(), None);
    assert_eq!(
        app.count("SELECT count(*) FROM platform_ownership").await,
        0
    );
    assert_eq!(
        app.count("SELECT count(*) FROM platform_ownership_changes")
            .await,
        0
    );
    assert_eq!(app.count("SELECT count(*) FROM audit_log_entries").await, 0);
}

#[sqlx::test(migrations = "../migrations")]
async fn sets_the_first_platform_owner(pool: PgPool) {
    let app = TestApp::new(pool);
    let alice = app.register_verified("alice").await;
    let penny = app.register("penny").await;
    grant_administrator(&app.pool, "alice").await.unwrap();
    let restriction = app.restrict(alice).await;

    let mismatch = set_platform_owner(&app.pool, "alice", Uuid::now_v7(), None).await;
    assert!(matches!(
        mismatch,
        Err(OwnershipError::ConfirmationMismatch)
    ));
    let unverified = set_platform_owner(&app.pool, "penny", penny, None).await;
    assert!(matches!(
        unverified,
        Err(OwnershipError::AccountNotEligible)
    ));
    let unknown = set_platform_owner(&app.pool, "nobody", alice, None).await;
    assert!(matches!(unknown, Err(OwnershipError::UnknownAccount)));
    assert_eq!(show_platform_owner(&app.pool).await.unwrap(), None);

    let transfer = set_platform_owner(&app.pool, "alice", alice, None)
        .await
        .unwrap();

    assert!(transfer.previous_owner.is_none());
    assert_eq!(transfer.ended_restriction, Some(restriction));
    assert!(!transfer.admission_created);
    assert!(transfer.removed_platform_admin);
    assert_eq!(
        show_platform_owner(&app.pool).await.unwrap().as_deref(),
        Some("alice")
    );
    assert!(app.grants_of(alice).await.is_empty());
    let (ended, source): (bool, Option<String>) = sqlx::query_as(
        "SELECT ended_at IS NOT NULL, ended_source FROM account_restrictions WHERE id = $1",
    )
    .bind(restriction)
    .fetch_one(&app.pool)
    .await
    .unwrap();
    assert!(ended);
    assert_eq!(source.as_deref(), Some("command_line"));
    let history: Vec<(Option<Uuid>, Uuid, Option<String>, String)> = sqlx::query_as(
        "SELECT previous_owner_id, owner_id, previous_owner_role, source
         FROM platform_ownership_changes",
    )
    .fetch_all(&app.pool)
    .await
    .unwrap();
    assert_eq!(history, [(None, alice, None, "command_line".to_owned())]);

    let entries = app.audit_entries(alice).await;
    let mut actions: Vec<&str> = entries.iter().map(|entry| entry.0.as_str()).collect();
    actions.sort_unstable();
    assert_eq!(
        actions,
        [
            "account.restriction_lifted",
            "administrator.granted",
            "platform_owner.assigned"
        ]
    );
    assert!(entries.iter().all(|entry| entry.1.is_none()));
    let assigned = entries
        .iter()
        .find(|entry| entry.0 == "platform_owner.assigned")
        .unwrap();
    assert_eq!(
        assigned.2,
        json!({
            "previous_owner_id": null,
            "previous_owner_role": null,
            "ended_restriction_id": restriction,
            "admission_created": false,
            "removed_platform_admin": true,
            "removed_role_grants": 0,
            "removed_previous_owner_grants": 0,
            "source": "command_line",
        })
    );

    let again = set_platform_owner(&app.pool, "alice", alice, None).await;
    assert!(matches!(again, Err(OwnershipError::AlreadyOwner)));
    let session = app.log_in("alice").await;
    let authority = app.authority_of(&session).await;
    assert_eq!(authority["owner"], true);
    assert_eq!(authority["rank"], 5);
    assert_eq!(authority["roles"], json!([]));
    assert_eq!(authority["contributions"], json!(CONTRIBUTIONS));
}

#[sqlx::test(migrations = "../migrations")]
async fn admits_the_owner_of_a_private_instance(pool: PgPool) {
    let app = TestApp::new(pool);
    let alice = app.register_verified("alice").await;
    sqlx::query("UPDATE instance_settings SET access = 'private'")
        .execute(&app.pool)
        .await
        .unwrap();

    let transfer = set_platform_owner(&app.pool, "alice", alice, None)
        .await
        .unwrap();

    assert!(transfer.admission_created);
    let source: String =
        sqlx::query_scalar("SELECT source FROM instance_admissions WHERE identity_id = $1")
            .bind(alice)
            .fetch_one(&app.pool)
            .await
            .unwrap();
    assert_eq!(source, "command_line");
    let actions: Vec<String> = app
        .audit_entries(alice)
        .await
        .into_iter()
        .map(|entry| entry.0)
        .collect();
    assert!(
        actions.contains(&"admission.granted".to_owned()),
        "{actions:?}"
    );
}

#[sqlx::test(migrations = "../migrations")]
async fn transfers_platform_ownership(pool: PgPool) {
    let app = TestApp::new(pool);
    let alice = app.register_verified("alice").await;
    let bob = app.register_verified("bob").await;
    let carol = app.register_verified("carol").await;
    set_platform_owner(&app.pool, "alice", alice, None)
        .await
        .unwrap();

    let without_role = set_platform_owner(&app.pool, "bob", bob, None).await;
    assert!(matches!(
        without_role,
        Err(OwnershipError::PreviousOwnerRoleRequired)
    ));
    assert_eq!(
        show_platform_owner(&app.pool).await.unwrap().as_deref(),
        Some("alice")
    );

    let to_bob = set_platform_owner(
        &app.pool,
        "bob",
        bob,
        Some(PreviousOwnerRole::PlatformAdmin),
    )
    .await
    .unwrap();
    assert_eq!(
        to_bob.previous_owner.map(|owner| owner.as_uuid()),
        Some(alice)
    );
    assert!(!to_bob.removed_platform_admin);
    assert!(to_bob.ended_restriction.is_none());
    assert_eq!(
        app.grants_of(alice).await,
        [("platform_admin".to_owned(), None)]
    );
    let alice_session = app.log_in("alice").await;
    let authority = app.authority_of(&alice_session).await;
    assert_eq!(authority["owner"], false);
    assert_eq!(authority["rank"], 4);

    grant_administrator(&app.pool, "carol").await.unwrap();
    let to_carol = set_platform_owner(&app.pool, "carol", carol, Some(PreviousOwnerRole::Member))
        .await
        .unwrap();
    assert!(to_carol.removed_platform_admin);
    assert!(app.grants_of(bob).await.is_empty());
    assert!(app.grants_of(carol).await.is_empty());
    let bob_session = app.log_in("bob").await;
    let authority = app.authority_of(&bob_session).await;
    assert_eq!(authority["owner"], false);
    assert_eq!(authority["rank"], 0);
    assert_eq!(
        show_platform_owner(&app.pool).await.unwrap().as_deref(),
        Some("carol")
    );

    let history: Vec<(Option<Uuid>, Uuid, Option<String>)> = sqlx::query_as(
        "SELECT previous_owner_id, owner_id, previous_owner_role
         FROM platform_ownership_changes ORDER BY changed_at",
    )
    .fetch_all(&app.pool)
    .await
    .unwrap();
    assert_eq!(
        history,
        [
            (None, alice, None),
            (Some(alice), bob, Some("platform_admin".to_owned())),
            (Some(bob), carol, Some("member".to_owned())),
        ]
    );
    let entries = app.audit_entries(bob).await;
    let assigned = entries
        .iter()
        .find(|entry| entry.0 == "platform_owner.assigned")
        .unwrap();
    assert_eq!(assigned.2["previous_owner_id"], json!(alice));
    assert_eq!(assigned.2["previous_owner_role"], "platform_admin");
    assert_eq!(
        PreviousOwnerRole::parse("admin"),
        Some(PreviousOwnerRole::PlatformAdmin)
    );
    assert_eq!(
        PreviousOwnerRole::parse("member"),
        Some(PreviousOwnerRole::Member)
    );
    assert_eq!(PreviousOwnerRole::parse("owner"), None);
}

#[sqlx::test(migrations = "../migrations")]
async fn ownership_replaces_every_role_of_the_new_owner(pool: PgPool) {
    let app = TestApp::new(pool);
    let alice = app.register_verified("alice").await;
    let dave = app.register_verified("dave").await;
    set_platform_owner(&app.pool, "alice", alice, None)
        .await
        .unwrap();
    grant_system_role(&app.pool, dave, "platform_moderator").await;
    grant_system_role(&app.pool, dave, "community_admin").await;

    let transfer = set_platform_owner(&app.pool, "dave", dave, Some(PreviousOwnerRole::Member))
        .await
        .unwrap();

    assert!(!transfer.removed_platform_admin);
    assert_eq!(transfer.removed_role_grants, 2);
    assert!(app.grants_of(dave).await.is_empty());
    assert!(app.grants_of(alice).await.is_empty());
    let alice_session = app.log_in("alice").await;
    let authority = app.authority_of(&alice_session).await;
    assert_eq!(authority["rank"], 0);
    let entries = app.audit_entries(dave).await;
    let assigned = entries
        .iter()
        .find(|entry| entry.0 == "platform_owner.assigned")
        .unwrap();
    assert_eq!(assigned.2["removed_role_grants"], 2);
}

#[sqlx::test(migrations = "../migrations")]
async fn requires_a_session(pool: PgPool) {
    let app = TestApp::new(pool);
    let identity = Uuid::now_v7();
    let assignment = assignment_path(identity, "platform_moderator", None);

    for (method, path) in [
        (Method::GET, "/api/v1/permissions".to_owned()),
        (Method::GET, "/api/v1/account/permissions".to_owned()),
        (Method::GET, "/api/v1/roles".to_owned()),
        (
            Method::GET,
            format!("/api/v1/roles/{}", role_id("platform_admin")),
        ),
        (
            Method::GET,
            "/api/v1/role-grants?role=platform_admin".to_owned(),
        ),
        (Method::GET, "/api/v1/communities".to_owned()),
        (Method::GET, "/api/v1/identities".to_owned()),
        (Method::GET, format!("/api/v1/identities/{identity}")),
        (Method::GET, format!("/api/v1/identities/{identity}/roles")),
        (Method::GET, "/api/v1/audit-log".to_owned()),
        (Method::PUT, assignment.clone()),
        (Method::DELETE, assignment.clone()),
    ] {
        let response = app.send(method.clone(), &path, None, false, None).await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED, "{method} {path}");
    }
}

#[sqlx::test(migrations = "../migrations")]
async fn requires_the_csrf_token_for_changes(pool: PgPool) {
    let app = TestApp::new(pool);
    let owner = app.owner("olivia").await;
    let mira = app.member("mira").await;
    let path = assignment_path(mira.identity_id, "platform_moderator", None);

    for method in [Method::PUT, Method::DELETE] {
        let response = app
            .send(method.clone(), &path, Some(&owner), false, None)
            .await;

        response.assert_error(StatusCode::FORBIDDEN, "csrf_token_invalid");
    }
    assert!(app.grants_of(mira.identity_id).await.is_empty());
}

#[sqlx::test(migrations = "../migrations")]
async fn shows_the_permission_catalog_and_communities(pool: PgPool) {
    let app = TestApp::new(pool);
    let member = app.member("mira").await;

    let catalog = app.get("/api/v1/permissions", &member).await;
    assert_eq!(catalog.status, StatusCode::OK, "{}", catalog.body);
    assert_eq!(catalog.cache_control.as_deref(), Some("no-store"));
    let entries = catalog.body["permissions"].as_array().unwrap();
    let listed: Vec<(&str, &str)> = entries
        .iter()
        .map(|entry| {
            (
                entry["key"].as_str().unwrap(),
                entry["scope"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(listed, PERMISSION_CATALOG);
    for entry in entries {
        assert!(
            !entry["description"].as_str().unwrap().is_empty(),
            "{entry}"
        );
    }

    let communities = app.get("/api/v1/communities", &member).await;
    assert_eq!(communities.status, StatusCode::OK);
    assert_eq!(communities.cache_control.as_deref(), Some("no-store"));
    assert_eq!(
        communities.body,
        json!({ "communities": [{ "id": CENTRAL_COMMUNITY, "key": "rhemon", "central": true }] })
    );
}

#[sqlx::test(migrations = "../migrations")]
async fn shows_the_own_authority_of_each_role(pool: PgPool) {
    let app = TestApp::new(pool);
    let member = app.member("mira").await;
    let community_moderator = app.holder("cmod", "community_moderator").await;
    let moderator = app.holder("pete", "platform_moderator").await;
    let admin = app.administrator("alice").await;
    let owner = app.owner("olivia").await;
    let restricted = app.administrator("rex").await;
    app.restrict(restricted.identity_id).await;

    assert_eq!(
        app.authority_of(&member).await,
        json!({
            "owner": false,
            "rank": 0,
            "roles": [],
            "permissions": [],
            "platform": [],
            "communities": [],
            "contributions": CONTRIBUTIONS,
            "restriction": null,
        })
    );
    assert_eq!(
        app.authority_of(&community_moderator).await,
        json!({
            "owner": false,
            "rank": 1,
            "roles": [role_reference("community_moderator", central())],
            "permissions": [],
            "platform": [],
            "communities": [{
                "id": CENTRAL_COMMUNITY,
                "key": "rhemon",
                "central": true,
                "permissions": COMMUNITY_MODERATOR_PERMISSIONS,
            }],
            "contributions": CONTRIBUTIONS,
            "restriction": null,
        })
    );
    assert_eq!(
        app.authority_of(&moderator).await,
        json!({
            "owner": false,
            "rank": 3,
            "roles": [role_reference("platform_moderator", None)],
            "permissions": MODERATOR_PERMISSIONS,
            "platform": MODERATOR_PERMISSIONS,
            "communities": [{
                "id": CENTRAL_COMMUNITY,
                "key": "rhemon",
                "central": true,
                "permissions": MODERATOR_CENTRAL_PERMISSIONS,
            }],
            "contributions": CONTRIBUTIONS,
            "restriction": { "max_days": 30 },
        })
    );
    assert_eq!(
        app.authority_of(&admin).await,
        json!({
            "owner": false,
            "rank": 4,
            "roles": [role_reference("platform_admin", None)],
            "permissions": ADMIN_PERMISSIONS,
            "platform": ADMIN_PERMISSIONS,
            "communities": [{
                "id": CENTRAL_COMMUNITY,
                "key": "rhemon",
                "central": true,
                "permissions": COMMUNITY_ADMIN_PERMISSIONS,
            }],
            "contributions": CONTRIBUTIONS,
            "restriction": { "max_days": null },
        })
    );
    assert_eq!(
        app.authority_of(&owner).await,
        json!({
            "owner": true,
            "rank": 5,
            "roles": [],
            "permissions": OWNER_PERMISSIONS,
            "platform": OWNER_PERMISSIONS,
            "communities": [{
                "id": CENTRAL_COMMUNITY,
                "key": "rhemon",
                "central": true,
                "permissions": COMMUNITY_ADMIN_PERMISSIONS,
            }],
            "contributions": CONTRIBUTIONS,
            "restriction": { "max_days": null },
        })
    );
    assert_eq!(
        app.authority_of(&restricted).await,
        json!({
            "owner": false,
            "rank": 4,
            "roles": [role_reference("platform_admin", None)],
            "permissions": [],
            "platform": [],
            "communities": [],
            "contributions": [],
            "restriction": null,
        })
    );
}

#[sqlx::test(migrations = "../migrations")]
async fn lists_the_fixed_system_roles(pool: PgPool) {
    let app = TestApp::new(pool);
    let admin = app.administrator("alice").await;
    app.owner("olivia").await;
    let community_admin = app.holder("cora", "community_admin").await;
    let member = app.member("mira").await;

    let listed = app.get("/api/v1/roles", &admin).await;
    assert_eq!(listed.status, StatusCode::OK, "{}", listed.body);
    assert_eq!(listed.cache_control.as_deref(), Some("no-store"));
    let roles = listed.body["roles"].as_array().unwrap();
    let field =
        |name: &str| -> Vec<Value> { roles.iter().map(|role| role[name].clone()).collect() };
    assert_eq!(
        field("id"),
        ROLES.iter().map(|role| json!(role.0)).collect::<Vec<_>>()
    );
    assert_eq!(
        field("key"),
        ROLES.iter().map(|role| json!(role.1)).collect::<Vec<_>>()
    );
    assert_eq!(
        field("name"),
        ROLES.iter().map(|role| json!(role.2)).collect::<Vec<_>>()
    );
    assert_eq!(field("rank"), [5, 4, 3, 2, 1, 0].map(|rank| json!(rank)));
    assert_eq!(
        field("scope"),
        [
            "platform",
            "platform",
            "platform",
            "community",
            "community",
            "platform"
        ]
        .map(|scope| json!(scope))
    );
    assert_eq!(
        field("holder_count"),
        [
            json!(1),
            json!(1),
            json!(0),
            json!(1),
            json!(0),
            json!(null)
        ]
    );
    assert_eq!(
        field("assignable_by"),
        [
            json!([]),
            json!(["platform_owner"]),
            json!(["platform_owner", "platform_admin"]),
            json!(["platform_owner", "platform_admin"]),
            json!(["platform_owner", "platform_admin", "community_admin"]),
            json!([]),
        ]
    );
    let mut owner_permissions: Vec<&str> = OWNER_PERMISSIONS
        .into_iter()
        .chain(COMMUNITY_ADMIN_PERMISSIONS)
        .collect();
    owner_permissions.sort_unstable();
    assert_eq!(roles[0]["permissions"], json!(owner_permissions));
    assert_eq!(roles[1]["permissions"], json!(ADMIN_PERMISSIONS));
    assert_eq!(roles[2]["permissions"], json!(MODERATOR_PERMISSIONS));
    assert_eq!(roles[3]["permissions"], json!(COMMUNITY_ADMIN_PERMISSIONS));
    assert_eq!(
        roles[4]["permissions"],
        json!(COMMUNITY_MODERATOR_PERMISSIONS)
    );
    assert_eq!(roles[5]["permissions"], json!([]));
    for role in roles {
        assert!(role.get("created_at").is_none(), "{role}");
        assert!(role.get("updated_at").is_none(), "{role}");
    }

    let one = app
        .get(
            &format!("/api/v1/roles/{}", role_id("platform_moderator")),
            &community_admin,
        )
        .await;
    assert_eq!(one.status, StatusCode::OK, "{}", one.body);
    assert_eq!(one.body["role"], roles[2]);
    for missing in [Uuid::now_v7().to_string(), "not-a-role".to_owned()] {
        let response = app.get(&format!("/api/v1/roles/{missing}"), &admin).await;
        assert_eq!(response.status, StatusCode::NOT_FOUND, "{missing}");
    }

    for path in [
        "/api/v1/roles".to_owned(),
        format!("/api/v1/roles/{}", role_id("platform_admin")),
    ] {
        app.get(&path, &member)
            .await
            .assert_error(StatusCode::FORBIDDEN, "permission_denied");
    }
}

#[sqlx::test(migrations = "../migrations")]
async fn role_definitions_cannot_be_changed(pool: PgPool) {
    let app = TestApp::new(pool);
    let owner = app.owner("olivia").await;
    let admin_role = format!("/api/v1/roles/{}", role_id("platform_admin"));
    let permission = format!("{admin_role}/permissions/platform.staff.manage");

    for (method, path, body) in [
        (
            Method::POST,
            "/api/v1/roles".to_owned(),
            Some(json!({ "name": "Helpers", "permissions": [] })),
        ),
        (
            Method::PATCH,
            admin_role.clone(),
            Some(json!({ "name": "Admins" })),
        ),
        (Method::DELETE, admin_role.clone(), None),
        (Method::PUT, permission.clone(), None),
        (Method::DELETE, permission.clone(), None),
    ] {
        let response = app.change(method.clone(), &path, &owner, body).await;

        assert_eq!(response.status, StatusCode::GONE, "{method} {path}");
        assert_eq!(
            response.error_code(),
            "roles_not_editable",
            "{method} {path}"
        );
    }
    let shown = app.get(&admin_role, &owner).await;
    assert_eq!(shown.body["role"]["name"], "Platform administrator");
    assert_eq!(shown.body["role"]["permissions"], json!(ADMIN_PERMISSIONS));
}

#[sqlx::test(migrations = "../migrations")]
async fn denies_accounts_without_permissions(pool: PgPool) {
    let app = TestApp::new(pool);
    let admin = app.administrator("alice").await;
    let member = app.member("mira").await;

    let responses = [
        app.get("/api/v1/roles", &member).await,
        app.get(
            &format!("/api/v1/roles/{}", role_id("platform_admin")),
            &member,
        )
        .await,
        app.get("/api/v1/role-grants?role=platform_admin", &member)
            .await,
        app.get("/api/v1/audit-log", &member).await,
        app.get("/api/v1/audit-log?actor=alice", &member).await,
        app.get("/api/v1/identities?query=al", &member).await,
        app.get(
            "/api/v1/identities?permission=platform.moderation.resolve",
            &member,
        )
        .await,
        app.get(
            &format!("/api/v1/identities/{}", admin.identity_id),
            &member,
        )
        .await,
        app.get(
            &format!("/api/v1/identities/{}/roles", admin.identity_id),
            &member,
        )
        .await,
        app.get("/api/v1/instance/status", &member).await,
    ];
    for response in responses {
        response.assert_error(StatusCode::FORBIDDEN, "permission_denied");
    }
    let authority = app.authority_of(&member).await;
    assert_eq!(authority["platform"], json!([]));
    assert_eq!(authority["communities"], json!([]));
}

#[sqlx::test(migrations = "../migrations")]
async fn the_owner_assigns_and_removes_administrators(pool: PgPool) {
    let app = TestApp::new(pool);
    let owner = app.owner("olivia").await;
    let mira = app.member("mira").await;

    for _ in 0..2 {
        let assigned = app
            .assign(&owner, mira.identity_id, "platform_admin", None)
            .await;
        assert_eq!(assigned.status, StatusCode::NO_CONTENT, "{}", assigned.body);
    }
    assert_eq!(app.authority_of(&mira).await["rank"], 4);
    let entries = app.audit_entries(mira.identity_id).await;
    assert_eq!(
        entries,
        [(
            "role.assigned".to_owned(),
            Some(owner.identity_id),
            role_details("platform_admin", None)
        )]
    );
    let holders = app
        .get("/api/v1/role-grants?role=platform_admin", &owner)
        .await;
    assert_eq!(holders.status, StatusCode::OK, "{}", holders.body);
    let grants = holders.body["grants"].as_array().unwrap();
    assert_eq!(grants.len(), 1);
    assert_eq!(grants[0]["identity"]["username"], "mira");
    assert_eq!(grants[0]["role"], "platform_admin");
    assert_eq!(grants[0]["community_id"], json!(null));
    assert_eq!(grants[0]["granted_by"], json!(owner.identity_id));

    let removed = app
        .unassign(&owner, mira.identity_id, "platform_admin", None)
        .await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT, "{}", removed.body);
    assert_eq!(
        app.unassign(&owner, mira.identity_id, "platform_admin", None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(app.authority_of(&mira).await["rank"], 0);
    let entries = app.audit_entries(mira.identity_id).await;
    assert_eq!(entries.len(), 2);
    assert_eq!(
        entries[1],
        (
            "role.unassigned".to_owned(),
            Some(owner.identity_id),
            role_details("platform_admin", None)
        )
    );
    let log = app.get("/api/v1/audit-log?limit=1", &owner).await;
    let entry = &log.body["entries"][0];
    assert_eq!(entry["action"], "role.unassigned");
    assert_eq!(entry["actor"]["username"], "olivia");
    assert_eq!(entry["target"]["username"], "mira");
}

#[sqlx::test(migrations = "../migrations")]
async fn administrators_assign_moderators_but_not_administrators(pool: PgPool) {
    let app = TestApp::new(pool);
    ensure_platform_owner(&app.pool).await;
    let alice = app.administrator("alice").await;
    let bob = app.administrator("bob").await;
    let mira = app.member("mira").await;
    let moderator = app.holder("pete", "platform_moderator").await;
    let nina = app.member("nina").await;

    app.assign(&alice, mira.identity_id, "platform_admin", None)
        .await
        .assert_error(StatusCode::FORBIDDEN, "role_not_assignable");
    app.unassign(&alice, bob.identity_id, "platform_admin", None)
        .await
        .assert_error(StatusCode::FORBIDDEN, "role_not_assignable");
    for role in ["platform_owner", "member"] {
        for community in [None, central()] {
            app.assign(&alice, mira.identity_id, role, community)
                .await
                .assert_error(StatusCode::FORBIDDEN, "role_not_assignable");
        }
    }

    for (role, community) in [
        ("platform_moderator", None),
        ("community_admin", central()),
        ("community_moderator", central()),
    ] {
        let assigned = app.assign(&alice, mira.identity_id, role, community).await;
        assert_eq!(assigned.status, StatusCode::NO_CONTENT, "{}", assigned.body);
    }
    assert_eq!(
        app.grants_of(mira.identity_id).await,
        [
            ("community_admin".to_owned(), central_uuid()),
            ("community_moderator".to_owned(), central_uuid()),
            ("platform_moderator".to_owned(), None),
        ]
    );
    let details: Vec<Value> = app
        .audit_entries(mira.identity_id)
        .await
        .into_iter()
        .map(|entry| {
            assert_eq!(entry.0, "role.assigned");
            assert_eq!(entry.1, Some(alice.identity_id));
            entry.2
        })
        .collect();
    assert_eq!(
        details,
        [
            role_details("platform_moderator", None),
            role_details("community_admin", central()),
            role_details("community_moderator", central()),
        ]
    );

    for (role, community) in [
        ("platform_moderator", None),
        ("community_moderator", central()),
    ] {
        app.assign(&moderator, nina.identity_id, role, community)
            .await
            .assert_error(StatusCode::FORBIDDEN, "role_not_assignable");
        app.assign(&nina, moderator.identity_id, role, community)
            .await
            .assert_error(StatusCode::FORBIDDEN, "role_not_assignable");
    }

    for (role, community) in [("platform_moderator", None), ("community_admin", central())] {
        let removed = app
            .unassign(&alice, mira.identity_id, role, community)
            .await;
        assert_eq!(removed.status, StatusCode::NO_CONTENT, "{}", removed.body);
    }
    assert_eq!(
        app.grants_of(mira.identity_id).await,
        [("community_moderator".to_owned(), central_uuid())]
    );
    assert!(app.grants_of(nina.identity_id).await.is_empty());
    assert_eq!(
        app.grants_of(bob.identity_id).await,
        [("platform_admin".to_owned(), None)]
    );
}

#[sqlx::test(migrations = "../migrations")]
async fn community_administrators_assign_moderators_in_their_community(pool: PgPool) {
    let app = TestApp::new(pool);
    ensure_platform_owner(&app.pool).await;
    let elsewhere = Uuid::now_v7().to_string();
    sqlx::query("INSERT INTO communities (id, key) VALUES ($1::uuid, 'elsewhere')")
        .bind(&elsewhere)
        .execute(&app.pool)
        .await
        .unwrap();
    let cora = app.holder("cora", "community_admin").await;
    let mira = app.member("mira").await;
    let pete = app.holder("pete", "platform_moderator").await;

    let assigned = app
        .assign(&cora, mira.identity_id, "community_moderator", central())
        .await;
    assert_eq!(assigned.status, StatusCode::NO_CONTENT, "{}", assigned.body);
    assert_eq!(
        app.audit_entries(mira.identity_id).await,
        [(
            "role.assigned".to_owned(),
            Some(cora.identity_id),
            role_details("community_moderator", central())
        )]
    );

    for (role, community) in [
        ("community_moderator", Some(elsewhere.as_str())),
        ("community_admin", central()),
        ("platform_moderator", None),
    ] {
        app.assign(&cora, mira.identity_id, role, community)
            .await
            .assert_error(StatusCode::FORBIDDEN, "role_not_assignable");
    }
    app.assign(&cora, pete.identity_id, "community_moderator", central())
        .await
        .assert_target_rank();

    let holders = app
        .get(
            &format!("/api/v1/role-grants?role=community_moderator&community={CENTRAL_COMMUNITY}"),
            &cora,
        )
        .await;
    assert_eq!(holders.status, StatusCode::OK, "{}", holders.body);
    assert_eq!(holders.body["grants"][0]["identity"]["username"], "mira");
    assert_eq!(
        holders.body["grants"][0]["community_id"],
        json!(CENTRAL_COMMUNITY)
    );
    app.get("/api/v1/role-grants?role=platform_moderator", &cora)
        .await
        .assert_error(StatusCode::FORBIDDEN, "permission_denied");
    app.get(
        &format!("/api/v1/role-grants?role=community_moderator&community={elsewhere}"),
        &cora,
    )
    .await
    .assert_error(StatusCode::FORBIDDEN, "permission_denied");

    let removed = app
        .unassign(&cora, mira.identity_id, "community_moderator", central())
        .await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT, "{}", removed.body);
    assert!(app.grants_of(mira.identity_id).await.is_empty());
    assert_eq!(
        app.grants_of(pete.identity_id).await,
        [("platform_moderator".to_owned(), None)]
    );
}

#[sqlx::test(migrations = "../migrations")]
async fn validates_the_scope_of_assignments(pool: PgPool) {
    let app = TestApp::new(pool);
    ensure_platform_owner(&app.pool).await;
    let alice = app.administrator("alice").await;
    let mira = app.member("mira").await;
    let unknown_community = Uuid::now_v7().to_string();

    for method in [Method::PUT, Method::DELETE] {
        for (role, community, status, code) in [
            (
                "community_moderator",
                None,
                StatusCode::BAD_REQUEST,
                "scope_required",
            ),
            (
                "community_admin",
                None,
                StatusCode::BAD_REQUEST,
                "scope_required",
            ),
            (
                "platform_moderator",
                central(),
                StatusCode::BAD_REQUEST,
                "invalid_scope",
            ),
            (
                "community_admin",
                Some(unknown_community.as_str()),
                StatusCode::BAD_REQUEST,
                "invalid_scope",
            ),
            (
                "community_moderator",
                Some("rhemon"),
                StatusCode::BAD_REQUEST,
                "invalid_scope",
            ),
        ] {
            let path = assignment_path(mira.identity_id, role, community);
            let response = app.change(method.clone(), &path, &alice, None).await;

            assert_eq!(
                response.status, status,
                "{method} {path}: {}",
                response.body
            );
            assert_eq!(response.error_code(), code, "{method} {path}");
        }
        for path in [
            format!(
                "/api/v1/identities/{}/roles/{}",
                mira.identity_id,
                Uuid::now_v7()
            ),
            format!("/api/v1/identities/{}/roles/not-a-role", mira.identity_id),
            assignment_path(Uuid::now_v7(), "platform_moderator", None),
            format!(
                "/api/v1/identities/nobody/roles/{}",
                role_id("platform_moderator")
            ),
        ] {
            let response = app.change(method.clone(), &path, &alice, None).await;

            assert_eq!(response.status, StatusCode::NOT_FOUND, "{method} {path}");
        }
    }
    assert!(app.grants_of(mira.identity_id).await.is_empty());
}

#[sqlx::test(migrations = "../migrations")]
async fn enforces_the_rank_rule(pool: PgPool) {
    let app = TestApp::new(pool);
    let owner = app.owner("olivia").await;
    let alice = app.administrator("alice").await;
    let bob = app.administrator("bob").await;
    let pete = app.holder("pete", "platform_moderator").await;

    app.assign(&alice, bob.identity_id, "platform_moderator", None)
        .await
        .assert_target_rank();
    app.assign(&alice, alice.identity_id, "community_admin", central())
        .await
        .assert_target_rank();
    app.assign(&alice, owner.identity_id, "platform_moderator", None)
        .await
        .assert_error(StatusCode::FORBIDDEN, "owner_protected");
    app.unassign(&alice, owner.identity_id, "platform_moderator", None)
        .await
        .assert_error(StatusCode::FORBIDDEN, "owner_protected");
    app.assign(&owner, owner.identity_id, "platform_admin", None)
        .await
        .assert_error(StatusCode::FORBIDDEN, "owner_protected");

    let assigned = app
        .assign(&alice, pete.identity_id, "community_admin", central())
        .await;
    assert_eq!(assigned.status, StatusCode::NO_CONTENT, "{}", assigned.body);
    let removed = app
        .unassign(&alice, pete.identity_id, "platform_moderator", None)
        .await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT, "{}", removed.body);
    let promoted = app
        .assign(&owner, bob.identity_id, "platform_moderator", None)
        .await;
    assert_eq!(promoted.status, StatusCode::NO_CONTENT, "{}", promoted.body);

    assert_eq!(
        app.grants_of(bob.identity_id).await,
        [
            ("platform_admin".to_owned(), None),
            ("platform_moderator".to_owned(), None),
        ]
    );
    assert_eq!(
        app.grants_of(alice.identity_id).await,
        [("platform_admin".to_owned(), None)]
    );
    assert!(app.grants_of(owner.identity_id).await.is_empty());
    assert_eq!(
        app.grants_of(pete.identity_id).await,
        [("community_admin".to_owned(), central_uuid())]
    );
}

#[sqlx::test(migrations = "../migrations")]
async fn lets_accounts_resign_their_own_roles(pool: PgPool) {
    let app = TestApp::new(pool);
    ensure_platform_owner(&app.pool).await;
    let pete = app.holder("pete", "platform_moderator").await;
    let cmod = app.holder("cmod", "community_moderator").await;
    let alice = app.administrator("alice").await;

    for (session, role, community) in [
        (&pete, "platform_moderator", None),
        (&cmod, "community_moderator", central()),
        (&alice, "platform_admin", None),
    ] {
        let resigned = app
            .unassign(session, session.identity_id, role, community)
            .await;
        assert_eq!(resigned.status, StatusCode::NO_CONTENT, "{}", resigned.body);
        assert_eq!(app.authority_of(session).await["rank"], 0);
        let entries = app.audit_entries(session.identity_id).await;
        let last = entries.last().unwrap();
        assert_eq!(
            last,
            &(
                "role.unassigned".to_owned(),
                Some(session.identity_id),
                role_details(role, community)
            )
        );
    }
    assert_eq!(
        app.unassign(&pete, pete.identity_id, "platform_moderator", None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(app.count("SELECT count(*) FROM role_grants").await, 0);
}

#[sqlx::test(migrations = "../migrations")]
async fn assigns_roles_to_verified_people_only(pool: PgPool) {
    let app = TestApp::new(pool);
    let owner = app.owner("olivia").await;
    let pending = app.register("penny").await;
    let former = app.register_verified("fred").await;
    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(former)
        .execute(&app.pool)
        .await
        .unwrap();
    let bot = app.insert_identity("bot", "helper_bot").await;
    let organization = app.insert_identity("organization", "rhemon_org").await;
    let system = app.insert_identity("system", "rhemon_system").await;

    for identity in [pending, former, bot, organization, system] {
        for (role, community) in [
            ("platform_moderator", None),
            ("community_moderator", central()),
        ] {
            app.assign(&owner, identity, role, community)
                .await
                .assert_error(StatusCode::CONFLICT, "identity_not_eligible");
        }
    }
    assert_eq!(
        app.assign(&owner, Uuid::now_v7(), "platform_moderator", None)
            .await
            .status,
        StatusCode::NOT_FOUND
    );
    let bot_roles = app
        .get(&format!("/api/v1/identities/{bot}/roles"), &owner)
        .await;
    assert_eq!(bot_roles.status, StatusCode::OK);
    assert_eq!(bot_roles.body["roles"], json!([]));
    assert_eq!(app.count("SELECT count(*) FROM role_grants").await, 0);
}

#[sqlx::test(migrations = "../migrations")]
async fn requires_a_platform_owner_for_role_changes(pool: PgPool) {
    let app = TestApp::new(pool);
    let alice = app.administrator("alice").await;
    let mira = app.member("mira").await;

    app.assign(&alice, mira.identity_id, "platform_moderator", None)
        .await
        .assert_error(StatusCode::CONFLICT, "platform_owner_missing");
    app.unassign(&alice, alice.identity_id, "platform_admin", None)
        .await
        .assert_error(StatusCode::CONFLICT, "platform_owner_missing");
    assert_eq!(
        app.get("/api/v1/roles", &alice).await.status,
        StatusCode::OK
    );
    assert!(app.grants_of(mira.identity_id).await.is_empty());
    assert_eq!(
        app.grants_of(alice.identity_id).await,
        [("platform_admin".to_owned(), None)]
    );

    ensure_platform_owner(&app.pool).await;
    let assigned = app
        .assign(&alice, mira.identity_id, "platform_moderator", None)
        .await;
    assert_eq!(assigned.status, StatusCode::NO_CONTENT, "{}", assigned.body);
}

#[sqlx::test(migrations = "../migrations")]
async fn role_changes_apply_to_existing_sessions(pool: PgPool) {
    let app = TestApp::new(pool);
    let owner = app.owner("olivia").await;
    let mira = app.member("mira").await;

    assert_eq!(
        app.get("/api/v1/audit-log", &mira).await.status,
        StatusCode::FORBIDDEN
    );
    let assigned = app
        .assign(&owner, mira.identity_id, "platform_admin", None)
        .await;
    assert_eq!(assigned.status, StatusCode::NO_CONTENT, "{}", assigned.body);
    assert_eq!(
        app.get("/api/v1/audit-log", &mira).await.status,
        StatusCode::OK
    );

    let restriction = app.restrict(mira.identity_id).await;
    assert_eq!(
        app.get("/api/v1/audit-log", &mira).await.status,
        StatusCode::FORBIDDEN
    );
    sqlx::query(
        "UPDATE account_restrictions SET ended_at = clock_timestamp(), ended_by = $2
         WHERE id = $1",
    )
    .bind(restriction)
    .bind(owner.identity_id)
    .execute(&app.pool)
    .await
    .unwrap();
    assert_eq!(
        app.get("/api/v1/audit-log", &mira).await.status,
        StatusCode::OK
    );

    let removed = app
        .unassign(&owner, mira.identity_id, "platform_admin", None)
        .await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT, "{}", removed.body);
    assert_eq!(
        app.get("/api/v1/audit-log", &mira).await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(app.authority_of(&mira).await["platform"], json!([]));
}

#[sqlx::test(migrations = "../migrations")]
async fn lists_role_holders_newest_first(pool: PgPool) {
    let app = TestApp::new(pool);
    let owner = app.owner("olivia").await;
    let alice = app.administrator("alice").await;
    let mira = app.member("mira").await;
    let mut moderators = Vec::new();
    for username in ["bob", "carol", "dave"] {
        let id = app.register_verified(username).await;
        let assigned = app.assign(&owner, id, "platform_moderator", None).await;
        assert_eq!(assigned.status, StatusCode::NO_CONTENT, "{}", assigned.body);
        moderators.push(id);
    }

    let all = app
        .get("/api/v1/role-grants?role=platform_moderator", &alice)
        .await;
    assert_eq!(all.status, StatusCode::OK, "{}", all.body);
    assert_eq!(all.cache_control.as_deref(), Some("no-store"));
    let created_at = all.body["grants"][0]["created_at"].clone();
    assert!(created_at.as_str().unwrap().ends_with('Z'));
    assert_eq!(
        all.body["grants"][0],
        json!({
            "identity": {
                "id": moderators[2],
                "username": "dave",
                "display_name": "dave",
                "kind": "user"
            },
            "role": "platform_moderator",
            "community_id": null,
            "granted_by": owner.identity_id,
            "created_at": created_at
        })
    );
    assert_eq!(all.body["next_cursor"], json!(null));

    let mut paged = Vec::new();
    let mut query = "role=platform_moderator&limit=1".to_owned();
    loop {
        let page = app
            .get(&format!("/api/v1/role-grants?{query}"), &alice)
            .await;
        assert_eq!(page.status, StatusCode::OK, "{}", page.body);
        for grant in page.body["grants"].as_array().unwrap() {
            paged.push(grant["identity"]["username"].as_str().unwrap().to_owned());
        }
        let Some(cursor) = page.body["next_cursor"].as_str() else {
            break;
        };
        query = format!("role=platform_moderator&limit=1&cursor={cursor}");
    }
    assert_eq!(paged, ["dave", "carol", "bob"]);

    let administrators = app
        .get("/api/v1/role-grants?role=platform_admin", &alice)
        .await;
    let grants = administrators.body["grants"].as_array().unwrap();
    assert_eq!(grants.len(), 1);
    assert_eq!(grants[0]["identity"]["id"], json!(alice.identity_id));
    assert_eq!(grants[0]["granted_by"], json!(null));
    let owners = app
        .get("/api/v1/role-grants?role=platform_owner", &alice)
        .await;
    let grants = owners.body["grants"].as_array().unwrap();
    assert_eq!(grants.len(), 1);
    assert_eq!(grants[0]["identity"]["id"], json!(owner.identity_id));
    assert_eq!(grants[0]["role"], "platform_owner");
    assert_eq!(grants[0]["granted_by"], json!(null));
    let empty = app
        .get(
            &format!("/api/v1/role-grants?role=community_admin&community={CENTRAL_COMMUNITY}"),
            &alice,
        )
        .await;
    assert_eq!(empty.status, StatusCode::OK);
    assert_eq!(empty.body["grants"], json!([]));

    let unknown_community = format!("role=community_admin&community={}", Uuid::now_v7());
    let platform_with_community = format!("role=platform_moderator&community={CENTRAL_COMMUNITY}");
    for (query, code) in [
        ("", "invalid_role"),
        ("role=member", "invalid_role"),
        ("role=nobody", "invalid_role"),
        ("role=community_moderator", "scope_required"),
        (platform_with_community.as_str(), "invalid_scope"),
        (unknown_community.as_str(), "invalid_scope"),
        ("role=platform_moderator&cursor=later", "invalid_cursor"),
        ("role=platform_moderator&limit=0", "invalid_query"),
    ] {
        app.get(&format!("/api/v1/role-grants?{query}"), &alice)
            .await
            .assert_error(StatusCode::BAD_REQUEST, code);
    }
    app.get("/api/v1/role-grants?role=platform_moderator", &mira)
        .await
        .assert_error(StatusCode::FORBIDDEN, "permission_denied");
}

#[sqlx::test(migrations = "../migrations")]
async fn describes_the_roles_a_viewer_may_change(pool: PgPool) {
    let app = TestApp::new(pool);
    let owner = app.owner("olivia").await;
    let alice = app.administrator("alice").await;
    let pete = app.holder("pete", "platform_moderator").await;
    let cora = app.holder("cora", "community_admin").await;
    let mira = app.member("mira").await;
    let penny = app.register("penny").await;
    let roles_view = |details: &Value| {
        (
            details["owner"].clone(),
            details["rank"].clone(),
            details["manageable"].clone(),
            details["assignable_roles"].clone(),
            details["revocable_roles"].clone(),
        )
    };
    let expected =
        |owner: bool, rank: u8, manageable: bool, assignable: Vec<Value>, revocable: Vec<Value>| {
            (
                json!(owner),
                json!(rank),
                json!(manageable),
                json!(assignable),
                json!(revocable),
            )
        };

    let details = app.identity_details(&alice, mira.identity_id).await;
    assert_eq!(details["username"], "mira");
    assert_eq!(
        roles_view(&details),
        expected(
            false,
            0,
            true,
            vec![
                role_reference("platform_moderator", None),
                role_reference("community_admin", central()),
                role_reference("community_moderator", central()),
            ],
            vec![],
        )
    );
    let assigned = app
        .assign(&alice, mira.identity_id, "community_moderator", central())
        .await;
    assert_eq!(assigned.status, StatusCode::NO_CONTENT, "{}", assigned.body);
    assert_eq!(
        roles_view(&app.identity_details(&alice, mira.identity_id).await),
        expected(
            false,
            1,
            true,
            vec![
                role_reference("platform_moderator", None),
                role_reference("community_admin", central()),
            ],
            vec![role_reference("community_moderator", central())],
        )
    );
    assert_eq!(
        roles_view(&app.identity_details(&alice, pete.identity_id).await),
        expected(
            false,
            3,
            true,
            vec![
                role_reference("community_admin", central()),
                role_reference("community_moderator", central()),
            ],
            vec![role_reference("platform_moderator", None)],
        )
    );
    assert_eq!(
        roles_view(&app.identity_details(&alice, alice.identity_id).await),
        expected(
            false,
            4,
            false,
            vec![],
            vec![role_reference("platform_admin", None)],
        )
    );
    assert_eq!(
        roles_view(&app.identity_details(&alice, owner.identity_id).await),
        expected(true, 5, false, vec![], vec![])
    );
    assert_eq!(
        roles_view(&app.identity_details(&alice, penny).await),
        expected(false, 0, true, vec![], vec![])
    );
    assert_eq!(
        roles_view(&app.identity_details(&owner, alice.identity_id).await),
        expected(
            false,
            4,
            true,
            vec![
                role_reference("platform_moderator", None),
                role_reference("community_admin", central()),
                role_reference("community_moderator", central()),
            ],
            vec![role_reference("platform_admin", None)],
        )
    );
    assert_eq!(
        roles_view(&app.identity_details(&cora, mira.identity_id).await),
        expected(
            false,
            1,
            true,
            vec![],
            vec![role_reference("community_moderator", central())],
        )
    );
    assert_eq!(
        roles_view(&app.identity_details(&cora, pete.identity_id).await),
        expected(false, 3, false, vec![], vec![])
    );
}

#[sqlx::test(migrations = "../migrations")]
async fn rechecks_the_actor_under_the_role_change_lock(pool: PgPool) {
    let app = TestApp::new(pool);
    let owner = app.owner("olivia").await;
    let alice = app.administrator("alice").await;
    let mira = app.member("mira").await;

    let (first, second) = tokio::join!(
        app.assign(&owner, mira.identity_id, "platform_moderator", None),
        app.assign(&owner, mira.identity_id, "platform_moderator", None),
    );
    assert_eq!(first.status, StatusCode::NO_CONTENT, "{}", first.body);
    assert_eq!(second.status, StatusCode::NO_CONTENT, "{}", second.body);
    assert_eq!(app.audit_entries(mira.identity_id).await.len(), 1);

    let mut transaction = app.pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(ROLE_CHANGES_LOCK_KEY)
        .execute(&mut *transaction)
        .await
        .unwrap();
    sqlx::query("DELETE FROM role_grants WHERE identity_id = $1")
        .bind(alice.identity_id)
        .execute(&mut *transaction)
        .await
        .unwrap();
    let request = tokio::spawn({
        let app = app.clone();
        let alice = alice.clone();
        let target = mira.identity_id;
        async move {
            app.assign(&alice, target, "community_admin", central())
                .await
        }
    });
    app.wait_for_lock_waiters(1).await;
    transaction.commit().await.unwrap();

    request
        .await
        .unwrap()
        .assert_error(StatusCode::FORBIDDEN, "role_not_assignable");
    assert_eq!(
        app.grants_of(mira.identity_id).await,
        [("platform_moderator".to_owned(), None)]
    );
}

#[sqlx::test(migrations = "../migrations")]
async fn audit_log_entries_cannot_be_changed(pool: PgPool) {
    let app = TestApp::new(pool);
    let admin = app.administrator("alice").await;

    for statement in [
        "UPDATE audit_log_entries SET action = 'role.assigned'",
        "DELETE FROM audit_log_entries",
        "TRUNCATE audit_log_entries",
    ] {
        let error = sqlx::query(statement).execute(&app.pool).await.unwrap_err();

        assert!(
            error
                .to_string()
                .contains("audit log entries are immutable"),
            "{statement}: {error}"
        );
    }
    for method in [Method::DELETE, Method::PATCH, Method::PUT, Method::POST] {
        let response = app
            .change(method.clone(), "/api/v1/audit-log", &admin, None)
            .await;

        assert_eq!(response.status, StatusCode::METHOD_NOT_ALLOWED, "{method}");
    }
    assert_eq!(app.audit_actions(&admin).await, ["administrator.granted"]);

    sqlx::query("DELETE FROM identities WHERE username = 'alice'")
        .execute(&app.pool)
        .await
        .unwrap();
    assert_eq!(app.count("SELECT count(*) FROM audit_log_entries").await, 1);
}

#[sqlx::test(migrations = "../migrations")]
async fn pages_through_the_audit_log(pool: PgPool) {
    let app = TestApp::new(pool);
    ensure_platform_owner(&app.pool).await;
    let admin = app.administrator("alice").await;
    let bob = app.member("bob").await;
    for (role, community) in [
        ("platform_moderator", None),
        ("community_admin", central()),
        ("community_moderator", central()),
    ] {
        let assigned = app.assign(&admin, bob.identity_id, role, community).await;
        assert_eq!(assigned.status, StatusCode::NO_CONTENT, "{}", assigned.body);
    }

    let first = app.get("/api/v1/audit-log?limit=2", &admin).await;
    let cursor = first.body["next_before"].as_str().unwrap().to_owned();
    let second = app
        .get(
            &format!("/api/v1/audit-log?limit=2&before={cursor}"),
            &admin,
        )
        .await;

    let names = |page: &ApiResponse| -> Vec<String> {
        page.body["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| entry["action"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(names(&first), ["role.assigned", "role.assigned"]);
    assert_eq!(names(&second), ["role.assigned", "administrator.granted"]);
    assert_eq!(
        first.body["entries"][0]["details"]["role_key"],
        "community_moderator"
    );
    assert_eq!(
        second.body["entries"][0]["details"]["role_key"],
        "platform_moderator"
    );
    assert!(second.body["next_before"].is_string());
    let last = app
        .get(
            &format!(
                "/api/v1/audit-log?limit=2&before={}",
                second.body["next_before"].as_str().unwrap()
            ),
            &admin,
        )
        .await;
    assert!(last.body["entries"].as_array().unwrap().is_empty());
    assert!(last.body["next_before"].is_null());

    let unknown_cursor = app
        .get(
            &format!("/api/v1/audit-log?before={}", Uuid::now_v7()),
            &admin,
        )
        .await;
    assert_eq!(unknown_cursor.status, StatusCode::OK);
    assert_eq!(unknown_cursor.body["entries"].as_array().unwrap().len(), 4);

    for query in [
        "limit=0",
        "limit=101",
        "limit=x",
        "before=nope",
        "actor=not%20a%20name",
        "action=role",
        "action=role.%25",
        "target_type=Role",
        "target_id=nope",
        "from=yesterday",
        "until=2026-02-30T00:00:00Z",
    ] {
        let response = app.get(&format!("/api/v1/audit-log?{query}"), &admin).await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST, "{query}");
        assert_eq!(response.error_code(), "invalid_query");
    }
}

#[sqlx::test(migrations = "../migrations")]
async fn combines_audit_log_filters_with_paging(pool: PgPool) {
    let app = TestApp::new(pool);
    let alice = app.administrator("alice").await;
    let [carol, role, media] = [Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7()];
    sqlx::query("INSERT INTO identities (id, kind, username) VALUES ($1, 'bot', 'carol')")
        .bind(carol)
        .execute(&app.pool)
        .await
        .unwrap();
    let mut entries = Vec::new();
    for (actor, action, target_type, target, day) in [
        (Some(carol), "role.created", "role", role, 1),
        (Some(carol), "role.deleted", "role", role, 2),
        (Some(carol), "roles_archive.created", "role", role, 3),
        (Some(alice.identity_id), "role.created", "role", media, 4),
        (Some(carol), "media.removed", "media", media, 5),
        (None, "media.removed", "media", media, 6),
    ] {
        let id = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO audit_log_entries
                 (id, occurred_at, actor_id, action, target_type, target_id)
             VALUES ($1, make_timestamptz(2026, 3, $2, 12, 0, 0, 'UTC'), $3, $4, $5, $6)",
        )
        .bind(id)
        .bind(day)
        .bind(actor)
        .bind(action)
        .bind(target_type)
        .bind(target)
        .execute(&app.pool)
        .await
        .unwrap();
        entries.push(id.to_string());
    }

    let actor_id = format!("actor={carol}");
    let target_id = format!("target_id={media}");
    let everything = format!(
        "actor=carol&action=role.*&target_type=role&target_id={role}\
         &from=2026-03-01T00:00:00Z&until=2026-03-02T00:00:00Z"
    );
    let cases: [(&str, &[usize]); 10] = [
        ("actor=carol", &[4, 2, 1, 0]),
        (&actor_id, &[4, 2, 1, 0]),
        ("actor=nobody", &[]),
        ("action=role.created", &[3, 0]),
        ("action=role.*", &[3, 1, 0]),
        ("target_type=media", &[5, 4]),
        (&target_id, &[5, 4, 3]),
        (
            "from=2026-03-01T12:00:00Z&until=2026-03-03T12:00:00Z",
            &[1, 0],
        ),
        (
            "from=2026-03-02T12:00:00.000001Z&until=2026-04-01T00:00:00Z",
            &[5, 4, 3, 2],
        ),
        (&everything, &[0]),
    ];
    for (query, expected) in cases {
        let mut found = Vec::new();
        let mut cursor = String::new();
        loop {
            let path = format!("/api/v1/audit-log?limit=1&{query}{cursor}");
            let page = app.get(&path, &alice).await;
            assert_eq!(page.status, StatusCode::OK, "{query}: {}", page.body);
            assert_eq!(page.cache_control.as_deref(), Some("no-store"));
            for entry in page.body["entries"].as_array().unwrap() {
                found.push(entry["id"].as_str().unwrap().to_owned());
            }
            match page.body["next_before"].as_str() {
                Some(next) => cursor = format!("&before={next}"),
                None => break,
            }
        }
        let expected: Vec<String> = expected
            .iter()
            .map(|index| entries[*index].clone())
            .collect();
        assert_eq!(found, expected, "{query}");
    }
}

#[sqlx::test(migrations = "../migrations")]
async fn lists_identities_newest_first_and_shows_one(pool: PgPool) {
    let app = TestApp::new(pool);
    let admin = app.administrator("alice").await;
    let member = app.member("bob").await;
    let unverified = app.register("carol").await;
    let restricted = app.member("dave").await;
    app.restrict(restricted.identity_id).await;
    sqlx::query(
        "UPDATE identities SET created_at = (SELECT created_at FROM identities WHERE id = $1)
         WHERE id = $2",
    )
    .bind(member.identity_id)
    .bind(unverified)
    .execute(&app.pool)
    .await
    .unwrap();

    let denied = app.get("/api/v1/identities", &member).await;
    assert_eq!(denied.status, StatusCode::FORBIDDEN);
    let path = format!("/api/v1/identities/{}", member.identity_id);
    assert_eq!(app.get(&path, &member).await.status, StatusCode::FORBIDDEN);

    let all = app.get("/api/v1/identities", &admin).await;
    assert_eq!(all.status, StatusCode::OK, "{}", all.body);
    assert_eq!(all.cache_control.as_deref(), Some("no-store"));
    let mut tied = [member.identity_id.to_string(), unverified.to_string()];
    tied.sort_unstable();
    let expected_order = if tied[0] == unverified.to_string() {
        ["dave", "bob", "carol", "alice"]
    } else {
        ["dave", "carol", "bob", "alice"]
    };
    assert_eq!(usernames(&all), expected_order);
    assert_eq!(all.body["next_cursor"], json!(null));
    assert!(!all.body.to_string().contains("example.com"));

    let mut paged = Vec::new();
    let mut query = "limit=1".to_owned();
    loop {
        let page = app
            .get(&format!("/api/v1/identities?{query}"), &admin)
            .await;
        assert_eq!(page.status, StatusCode::OK, "{}", page.body);
        paged.extend(usernames(&page).into_iter().map(str::to_owned));
        let Some(cursor) = page.body["next_cursor"].as_str() else {
            break;
        };
        query = format!("limit=1&cursor={cursor}");
    }
    assert_eq!(paged, expected_order);

    let shown = app.get(&path, &admin).await;
    assert_eq!(shown.status, StatusCode::OK, "{}", shown.body);
    assert_eq!(shown.cache_control.as_deref(), Some("no-store"));
    assert_eq!(shown.body["username"], "bob");
    assert_eq!(shown.body["kind"], "user");
    assert_eq!(shown.body["verified"], true);
    assert_eq!(shown.body["restricted"], false);
    assert!(shown.body["created_at"].is_string());
    let restricted_path = format!("/api/v1/identities/{}", restricted.identity_id);
    assert_eq!(
        app.get(&restricted_path, &admin).await.body["restricted"],
        true
    );
    let unverified_path = format!("/api/v1/identities/{unverified}");
    assert_eq!(
        app.get(&unverified_path, &admin).await.body["verified"],
        false
    );

    let community_moderator = app.holder("erin", "community_moderator").await;
    let without_restrict = app.get(&restricted_path, &community_moderator).await;
    assert_eq!(without_restrict.status, StatusCode::OK);
    assert_eq!(without_restrict.body["restricted"], json!(null));
    let listed = app.get("/api/v1/identities", &community_moderator).await;
    assert_eq!(listed.status, StatusCode::OK);
    for identity in listed.body["identities"].as_array().unwrap() {
        assert_eq!(identity["restricted"], json!(null));
    }

    for missing in [Uuid::now_v7().to_string(), "nobody".to_owned()] {
        let response = app
            .get(&format!("/api/v1/identities/{missing}"), &admin)
            .await;
        assert_eq!(response.status, StatusCode::NOT_FOUND, "{missing}");
    }
    for (query, code) in [
        ("cursor=later", "invalid_cursor"),
        (
            "query=al&cursor=1.00000000-0000-0000-0000-000000000000",
            "invalid_query",
        ),
        (
            "permission=platform.moderation.resolve&cursor=1.00000000-0000-0000-0000-000000000000",
            "invalid_query",
        ),
    ] {
        let response = app
            .get(&format!("/api/v1/identities?{query}"), &admin)
            .await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST, "{query}");
        assert_eq!(response.error_code(), code, "{query}");
    }
}

#[sqlx::test(migrations = "../migrations")]
async fn shows_the_system_status_to_holders_of_settings_view(pool: PgPool) {
    let app = TestApp::new(pool);
    let admin = app.administrator("alice").await;
    let member = app.member("bob").await;
    let moderator = app.holder("pete", "platform_moderator").await;

    for session in [&member, &moderator] {
        app.get("/api/v1/instance/status", session)
            .await
            .assert_error(StatusCode::FORBIDDEN, "permission_denied");
    }

    sqlx::query(
        "INSERT INTO redaction_register_outbox (entry_id, kind, attempts, available_at)
         VALUES (gen_random_uuid(), 'redaction', 5, now() - interval '1 hour'),
                (gen_random_uuid(), 'redaction', 0, now() - interval '2 hours')",
    )
    .execute(&app.pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO media_blob_deletions (sha256, generation, byte_size, next_attempt_at, attempts)
         VALUES (sha256('quarantined'::bytea), gen_random_uuid(), 3, now() + interval '1 day', 0),
                (sha256('stuck'::bytea), gen_random_uuid(), 3, now() + interval '1 hour', 8)",
    )
    .execute(&app.pool)
    .await
    .unwrap();

    let status = app.get("/api/v1/instance/status", &admin).await;
    assert_eq!(status.status, StatusCode::OK, "{}", status.body);
    assert_eq!(status.cache_control.as_deref(), Some("no-store"));
    let body = &status.body;
    assert!(body["checked_at"].as_str().unwrap().ends_with('Z'));
    assert_eq!(body["database"], json!({ "state": "ok" }));
    assert_eq!(
        body["search"],
        json!({ "state": "disabled", "lag_seconds": null })
    );
    assert_eq!(body["register"], json!({ "state": "unavailable" }));
    let queues = body["queues"].as_array().unwrap();
    let names: Vec<&str> = queues
        .iter()
        .map(|queue| queue["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "email_verification",
            "password_reset",
            "media_processing",
            "media_deletion",
            "redaction_register"
        ]
    );
    let queue = |name: &str| {
        queues
            .iter()
            .find(|queue| queue["name"] == name)
            .unwrap()
            .clone()
    };
    assert_eq!(
        queue("media_deletion"),
        json!({ "name": "media_deletion", "pending": 1, "oldest_age_seconds": null, "state": "failing" })
    );
    let register = queue("redaction_register");
    assert_eq!(register["pending"], 2);
    assert_eq!(register["state"], "failing");
    let overdue = register["oldest_age_seconds"].as_i64().unwrap();
    assert!((7199..7300).contains(&overdue), "{overdue}");
    for name in ["email_verification", "password_reset"] {
        assert_eq!(
            queue(name),
            json!({ "name": name, "pending": null, "oldest_age_seconds": null, "state": "disabled" })
        );
    }
    assert_eq!(
        queue("media_processing"),
        json!({ "name": "media_processing", "pending": 0, "oldest_age_seconds": null, "state": "ok" })
    );
    assert!(!body.to_string().contains("example.com"));
}

#[sqlx::test(migrations = "../migrations")]
async fn finds_identities_by_username_prefix(pool: PgPool) {
    let app = TestApp::new(pool);
    let admin = app.administrator("alice").await;
    let handler = app.holder("jane_a", "platform_moderator").await;
    let community_moderator = app.holder("bob", "community_moderator").await;
    app.register("janeb").await;
    app.insert_identity("bot", "jane.bot").await;

    let found = app
        .get("/api/v1/identities?query=JANE", &community_moderator)
        .await;
    assert_eq!(found.status, StatusCode::OK, "{}", found.body);
    assert_eq!(found.cache_control.as_deref(), Some("no-store"));
    let mut names = usernames(&found);
    names.sort_unstable();
    assert_eq!(names, ["jane.bot", "jane_a", "janeb"]);
    assert!(!found.body.to_string().contains("example.com"));
    assert_eq!(found.body["identities"][0]["restricted"], json!(null));

    let underscore = app.get("/api/v1/identities?query=jane_", &admin).await;
    let created_at = underscore.body["identities"][0]["created_at"].clone();
    assert!(created_at.is_string());
    assert_eq!(
        underscore.body,
        json!({ "identities": [{
            "id": handler.identity_id,
            "username": "jane_a",
            "display_name": "jane_a",
            "kind": "user",
            "verified": true,
            "restricted": false,
            "created_at": created_at
        }], "next_cursor": null })
    );
    let unverified = app.get("/api/v1/identities?query=janeb", &admin).await;
    assert_eq!(unverified.body["identities"][0]["verified"], false);
    let bot = app.get("/api/v1/identities?query=jane.", &admin).await;
    assert_eq!(bot.body["identities"][0]["kind"], "bot");
    assert_eq!(bot.body["identities"][0]["verified"], true);
    assert_eq!(bot.body["identities"][0]["display_name"], "jane.bot");
    for unmatched in ["%25", "%5C", "%25jane", "_", "ane"] {
        let path = format!("/api/v1/identities?query={unmatched}");
        let response = app.get(&path, &admin).await;
        assert_eq!(response.status, StatusCode::OK, "{unmatched}");
        assert!(usernames(&response).is_empty(), "{unmatched}");
    }

    let limited = app
        .get("/api/v1/identities?query=jane&limit=2", &admin)
        .await;
    assert_eq!(usernames(&limited).len(), 2);
    for (query, expected) in [
        (
            "permission=platform.moderation.resolve",
            vec!["alice", "jane_a"],
        ),
        ("permission=reports.manage", vec!["alice", "jane_a"]),
        ("query=&permission=reports.manage", vec!["alice", "jane_a"]),
        (
            "query=ja&permission=platform.moderation.resolve",
            vec!["jane_a"],
        ),
    ] {
        let path = format!("/api/v1/identities?{query}");
        let holders = app.get(&path, &handler).await;
        assert_eq!(holders.status, StatusCode::OK, "{query}: {}", holders.body);
        assert_eq!(usernames(&holders), expected, "{query}");
    }

    app.restrict(handler.identity_id).await;
    let restricted = app.get("/api/v1/identities?query=jane_", &admin).await;
    assert_eq!(restricted.status, StatusCode::OK, "{}", restricted.body);
    assert_eq!(restricted.body["identities"][0]["restricted"], true);
    app.get(
        "/api/v1/identities?permission=platform.moderation.resolve",
        &community_moderator,
    )
    .await
    .assert_error(StatusCode::FORBIDDEN, "permission_denied");
    let holders = app
        .get(
            "/api/v1/identities?permission=platform.moderation.resolve",
            &admin,
        )
        .await;
    assert_eq!(usernames(&holders), ["alice"]);

    let too_long = format!("query={}", "a".repeat(33));
    for query in [
        "query=a%00",
        &too_long,
        "query=ja&limit=0",
        "query=ja&permission=roles.manage",
        "permission=platform.roles.view",
        "permission=nope",
        "limit=101",
    ] {
        let response = app
            .get(&format!("/api/v1/identities?{query}"), &admin)
            .await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST, "{query}");
        assert_eq!(response.error_code(), "invalid_query", "{query}");
    }
}
