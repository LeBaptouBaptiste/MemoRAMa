// Comptes, MALLOC / FREE, quota, TTL, signalements, moderation et limitation de debit.
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use memorama::{AppState, app, now_s};
use serde_json::{Value, json};
use tower::ServiceExt;

const PASSWORD: &str = "correct horse battery";
const ADMIN_PASSWORD: &str = "moderation-2026";
const HOUR_S: u64 = 3600;

struct Museum {
    state: AppState,
    router: Router,
}

struct Reply {
    status: StatusCode,
    cookie: Option<String>,
    body: Value,
}

impl Museum {
    fn new() -> Self {
        let state = AppState::in_memory();
        let router = app(state.clone());
        Self { state, router }
    }

    async fn send(
        &self,
        method: &str,
        path: &str,
        session: Option<&str>,
        body: Option<Value>,
    ) -> Reply {
        let mut request = Request::builder().method(method).uri(path);
        if let Some(session) = session {
            request = request.header(header::COOKIE, session);
        }
        let body = match body {
            Some(json) => {
                request = request.header(header::CONTENT_TYPE, "application/json");
                Body::from(json.to_string())
            }
            None => Body::empty(),
        };
        let response = self
            .router
            .clone()
            .oneshot(request.body(body).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let cookie = response.headers().get(header::SET_COOKIE).map(|value| {
            value
                .to_str()
                .unwrap()
                .split(';')
                .next()
                .unwrap()
                .to_owned()
        });
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        Reply {
            status,
            cookie,
            body,
        }
    }

    /// Cree un compte et renvoie son cookie de session.
    async fn visitor(&self, username: &str) -> String {
        let reply = self
            .send(
                "POST",
                "/api/accounts",
                None,
                Some(json!({ "username": username, "password": PASSWORD })),
            )
            .await;
        assert_eq!(reply.status, StatusCode::CREATED, "{}", reply.body);
        reply.cookie.unwrap()
    }

    async fn admin(&self) -> String {
        self.state
            .ensure_admin(ADMIN_PASSWORD.into())
            .await
            .unwrap();
        let reply = self
            .send(
                "POST",
                "/api/sessions",
                None,
                Some(json!({ "username": "admin", "password": ADMIN_PASSWORD })),
            )
            .await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        reply.cookie.unwrap()
    }

    async fn malloc(&self, session: &str, extra: Value) -> Reply {
        let mut body = json!({
            "title": "Le lit qui fait le café",
            "year": 2031,
            "room": "society",
            "summary": "Il vous réveille avec l'odeur du café, et refait le lit tout seul."
        });
        body.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        self.send("POST", "/api/cells", Some(session), Some(body))
            .await
    }

    async fn addresses(&self, session: Option<&str>) -> Vec<String> {
        let reply = self.send("GET", "/api/cells", session, None).await;
        reply
            .body
            .as_array()
            .unwrap()
            .iter()
            .map(|cell| cell["address"].as_str().unwrap().to_owned())
            .collect()
    }
}

#[tokio::test]
async fn register_login_whoami_logout() {
    let museum = Museum::new();
    let session = museum.visitor("ada").await;

    let me = museum
        .send("GET", "/api/sessions/current", Some(&session), None)
        .await;
    assert_eq!(me.status, StatusCode::OK);
    assert_eq!(
        me.body,
        json!({ "username": "ada", "admin": false, "cellsUsed": 0, "quota": 3 })
    );

    let again = museum
        .send(
            "POST",
            "/api/accounts",
            None,
            Some(json!({ "username": "ada", "password": PASSWORD })),
        )
        .await;
    assert_eq!(again.status, StatusCode::CONFLICT);

    let wrong = museum
        .send(
            "POST",
            "/api/sessions",
            None,
            Some(json!({ "username": "ada", "password": "mauvais mot de passe" })),
        )
        .await;
    assert_eq!(wrong.status, StatusCode::UNAUTHORIZED);
    assert_eq!(wrong.cookie, None);

    let login = museum
        .send(
            "POST",
            "/api/sessions",
            None,
            Some(json!({ "username": "ada", "password": PASSWORD })),
        )
        .await;
    assert_eq!(login.status, StatusCode::OK);

    let logout = museum
        .send("DELETE", "/api/sessions/current", Some(&session), None)
        .await;
    assert_eq!(logout.status, StatusCode::NO_CONTENT);
    let gone = museum
        .send("GET", "/api/sessions/current", Some(&session), None)
        .await;
    assert_eq!(gone.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn session_cookie_is_locked_down() {
    let museum = Museum::new();
    let reply = museum
        .send(
            "POST",
            "/api/accounts",
            None,
            Some(json!({ "username": "ada", "password": PASSWORD })),
        )
        .await;
    assert!(reply.cookie.unwrap().starts_with("memorama_session="));
    let request = Request::post("/api/accounts")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({ "username": "alan", "password": PASSWORD }).to_string(),
        ))
        .unwrap();
    let response = museum.router.clone().oneshot(request).await.unwrap();
    let cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    for flag in ["HttpOnly", "Secure", "SameSite=Strict"] {
        assert!(cookie.contains(flag), "{cookie}");
    }
}

#[tokio::test]
async fn rejects_invalid_accounts_as_problem_details() {
    let museum = Museum::new();
    for body in [
        json!({ "username": "admin", "password": PASSWORD }),
        json!({ "username": "<b>", "password": PASSWORD }),
        json!({ "username": "ada", "password": "court" }),
        json!({ "username": "ada" }),
    ] {
        let reply = museum
            .send("POST", "/api/accounts", None, Some(body.clone()))
            .await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(reply.body["status"], 400, "{body}");
    }
}

#[tokio::test]
async fn malloc_needs_a_session_and_fills_the_first_free_ram_cell() {
    let museum = Museum::new();
    let anonymous = museum
        .send(
            "POST",
            "/api/cells",
            None,
            Some(json!({ "title": "x", "year": 2030, "room": "energy", "summary": "y" })),
        )
        .await;
    assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);

    let ada = museum.visitor("ada").await;
    let first = museum.malloc(&ada, json!({})).await;
    assert_eq!(first.status, StatusCode::CREATED, "{}", first.body);
    assert_eq!(first.body["address"], "0x40");
    assert_eq!(first.body["zone"], "ram");
    assert_eq!(first.body["era"], "future");
    assert_eq!(first.body["mine"], true);
    assert_eq!(first.body["expiresInS"], 48 * HOUR_S);

    let chosen = museum
        .malloc(&ada, json!({ "address": "0x9A", "year": 2016 }))
        .await;
    assert_eq!(chosen.body["address"], "0x9A");
    assert_eq!(chosen.body["era"], "past");

    let alan = museum.visitor("alan").await;
    let taken = museum.malloc(&alan, json!({ "address": "0x9A" })).await;
    assert_eq!(taken.status, StatusCode::CONFLICT);
    let detail = museum
        .send("GET", "/api/cells/0x40", Some(&alan), None)
        .await;
    assert_eq!(detail.body["mine"], false);
    assert!(museum.addresses(None).await.contains(&"0x9A".to_owned()));
}

#[tokio::test]
async fn quota_is_three_cells_per_account() {
    let museum = Museum::new();
    let ada = museum.visitor("ada").await;
    for _ in 0..3 {
        assert_eq!(
            museum.malloc(&ada, json!({})).await.status,
            StatusCode::CREATED
        );
    }
    let fourth = museum.malloc(&ada, json!({})).await;
    assert_eq!(fourth.status, StatusCode::CONFLICT);
    let me = museum
        .send("GET", "/api/sessions/current", Some(&ada), None)
        .await;
    assert_eq!(me.body["cellsUsed"], 3);
}

#[tokio::test]
async fn validates_every_field_of_an_invention() {
    let museum = Museum::new();
    let ada = museum.visitor("ada").await;
    for (extra, expected) in [
        (
            json!({ "title": "<script>alert(1)</script>" }),
            StatusCode::BAD_REQUEST,
        ),
        (
            json!({ "summary": "Plus d'infos sur https://exemple.com ici." }),
            StatusCode::BAD_REQUEST,
        ),
        (
            json!({ "summary": "Rendez-vous sur exemple.fr pour tout savoir." }),
            StatusCode::BAD_REQUEST,
        ),
        (json!({ "year": 1999 }), StatusCode::BAD_REQUEST),
        (json!({ "room": "kitchen" }), StatusCode::BAD_REQUEST),
        (json!({ "ttlS": 8 * 24 * HOUR_S }), StatusCode::BAD_REQUEST),
        (json!({ "owner": "alan" }), StatusCode::BAD_REQUEST),
        (json!({ "address": "0x10" }), StatusCode::FORBIDDEN),
        (json!({ "address": "0x100" }), StatusCode::BAD_REQUEST),
    ] {
        let reply = museum.malloc(&ada, extra.clone()).await;
        assert_eq!(reply.status, expected, "{extra} -> {}", reply.body);
    }
    assert_eq!(
        museum.addresses(None).await.len(),
        34,
        "rien n'a ete alloue"
    );
}

#[tokio::test]
async fn free_is_for_the_owner_or_the_moderator() {
    let museum = Museum::new();
    let ada = museum.visitor("ada").await;
    let alan = museum.visitor("alan").await;
    museum.malloc(&ada, json!({ "address": "0x40" })).await;
    museum.malloc(&ada, json!({ "address": "0x41" })).await;

    let stranger = museum
        .send("DELETE", "/api/cells/0x40", Some(&alan), None)
        .await;
    assert_eq!(stranger.status, StatusCode::FORBIDDEN);
    let rom = museum
        .send("DELETE", "/api/cells/0x01", Some(&ada), None)
        .await;
    assert_eq!(rom.status, StatusCode::FORBIDDEN);

    let owner = museum
        .send("DELETE", "/api/cells/0x40", Some(&ada), None)
        .await;
    assert_eq!(owner.status, StatusCode::NO_CONTENT);
    let empty = museum.send("GET", "/api/cells/0x40", None, None).await;
    assert_eq!(empty.status, StatusCode::NOT_FOUND);

    let admin = museum.admin().await;
    let moderated = museum
        .send("DELETE", "/api/cells/0x41", Some(&admin), None)
        .await;
    assert_eq!(moderated.status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn cells_expire_with_their_ttl() {
    let museum = Museum::new();
    let ada = museum.visitor("ada").await;
    let reply = museum.malloc(&ada, json!({ "ttlS": HOUR_S })).await;
    assert_eq!(reply.body["expiresInS"], HOUR_S);

    museum.state.sweep(now_s() + HOUR_S - 60).await;
    assert!(museum.addresses(None).await.contains(&"0x40".to_owned()));
    museum.state.sweep(now_s() + HOUR_S + 1).await;
    assert!(!museum.addresses(None).await.contains(&"0x40".to_owned()));
    let me = museum
        .send("GET", "/api/sessions/current", Some(&ada), None)
        .await;
    assert_eq!(me.body["cellsUsed"], 0, "la case expiree rend du quota");
}

#[tokio::test]
async fn three_reports_hide_a_cell_except_from_the_moderator() {
    let museum = Museum::new();
    let ada = museum.visitor("ada").await;
    museum.malloc(&ada, json!({})).await;

    let own = museum
        .send("POST", "/api/cells/0x40/reports", Some(&ada), None)
        .await;
    assert_eq!(own.status, StatusCode::CONFLICT);

    let alan = museum.visitor("alan").await;
    for _ in 0..2 {
        let reply = museum
            .send("POST", "/api/cells/0x40/reports", Some(&alan), None)
            .await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT);
    }
    for name in ["grace", "linus"] {
        let reporter = museum.visitor(name).await;
        museum
            .send("POST", "/api/cells/0x40/reports", Some(&reporter), None)
            .await;
    }
    assert!(!museum.addresses(None).await.contains(&"0x40".to_owned()));
    let hidden = museum
        .send("GET", "/api/cells/0x40", Some(&alan), None)
        .await;
    assert_eq!(hidden.status, StatusCode::NOT_FOUND);

    let admin = museum.admin().await;
    let seen = museum
        .send("GET", "/api/cells/0x40", Some(&admin), None)
        .await;
    assert_eq!(seen.body["hidden"], true);
}

#[tokio::test]
async fn login_attempts_are_rate_limited() {
    let museum = Museum::new();
    let attempt = json!({ "username": "ada", "password": "mauvais mot de passe" });
    for _ in 0..10 {
        let reply = museum
            .send("POST", "/api/sessions", None, Some(attempt.clone()))
            .await;
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    }
    let blocked = museum
        .send("POST", "/api/sessions", None, Some(attempt))
        .await;
    assert_eq!(blocked.status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn oversized_bodies_are_refused() {
    let museum = Museum::new();
    let ada = museum.visitor("ada").await;
    let reply = museum
        .malloc(&ada, json!({ "summary": "a".repeat(20_000) }))
        .await;
    assert_eq!(reply.status, StatusCode::PAYLOAD_TOO_LARGE);
}
