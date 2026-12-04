// Serveur MCP : outils de lecture, puis ecriture au nom du compte « assistant ».
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use memorama::{AppState, app};
use serde_json::{Value, json};
use tower::ServiceExt;

const PROTOCOL: &str = "2025-06-18";
const TOKEN: &str = "jeton-de-test-0123456789abcdef-0123456789";
const BEARER: &str = "Bearer jeton-de-test-0123456789abcdef-0123456789";

struct Reply {
    status: StatusCode,
    body: Value,
}

async fn post(router: &Router, message: Value, extra: &[(&str, &str)]) -> Reply {
    let mut request = Request::post("/mcp")
        .header(header::HOST, "memorama.test")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ACCEPT, "application/json, text/event-stream")
        .header("mcp-protocol-version", PROTOCOL);
    for (name, value) in extra {
        request = request.header(*name, *value);
    }
    let request = request.body(Body::from(message.to_string())).unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body = serde_json::from_slice(&bytes)
        .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()));
    Reply { status, body }
}

/// Appelle un outil ; renvoie (en erreur ?, texte de la reponse).
async fn call(router: &Router, tool: &str, arguments: Value) -> (bool, String) {
    call_with(router, tool, arguments, &[]).await
}

async fn call_as_assistant(router: &Router, tool: &str, arguments: Value) -> (bool, String) {
    call_with(router, tool, arguments, &[("authorization", BEARER)]).await
}

async fn call_with(
    router: &Router,
    tool: &str,
    arguments: Value,
    extra: &[(&str, &str)],
) -> (bool, String) {
    let message = json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": tool, "arguments": arguments }
    });
    let reply = post(router, message, extra).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let result = &reply.body["result"];
    let text = result["content"][0]["text"].as_str().unwrap_or_default();
    (result["isError"] == json!(true), text.to_owned())
}

fn museum() -> Router {
    app(AppState::in_memory())
}

/// Musee dont l'assistant peut ecrire (MCP_TOKEN configure).
fn writable_museum() -> Router {
    app(AppState::in_memory().with_mcp_token(TOKEN).unwrap())
}

fn invention(title: &str) -> Value {
    json!({
        "title": title, "year": 2031, "room": "energy",
        "summary": "Des panneaux solaires imprimés comme du papier peint, posés en une heure."
    })
}

#[tokio::test]
async fn initializes_without_a_session() {
    let message = json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": {
            "protocolVersion": PROTOCOL, "capabilities": {},
            "clientInfo": { "name": "test", "version": "1" }
        }
    });
    let reply = post(&museum(), message, &[]).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body["result"]["serverInfo"]["name"], "memorama");
    assert!(
        reply.body["result"]["instructions"]
            .as_str()
            .unwrap()
            .contains("ROM")
    );
}

#[tokio::test]
async fn lists_the_tools_with_their_schemas() {
    let message = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" });
    let reply = post(&museum(), message, &[]).await;
    let tools = reply.body["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    for name in [
        "list_cells",
        "search_cells",
        "get_cell",
        "create_cell",
        "update_cell",
        "delete_cell",
    ] {
        assert!(names.contains(&name), "{names:?}");
    }
    let list = tools.iter().find(|t| t["name"] == "list_cells").unwrap();
    assert_eq!(list["annotations"]["readOnlyHint"], true);
    assert!(list["inputSchema"].to_string().contains("health"), "{list}");
    let delete = tools.iter().find(|t| t["name"] == "delete_cell").unwrap();
    assert_eq!(delete["annotations"]["destructiveHint"], true);
}

#[tokio::test]
async fn filters_the_collection() {
    let (error, text) = call(
        &museum(),
        "list_cells",
        json!({ "room": "health", "era": "future" }),
    )
    .await;
    assert!(!error, "{text}");
    let cells: Vec<Value> = serde_json::from_str(&text).unwrap();
    assert!(!cells.is_empty());
    assert!(
        cells
            .iter()
            .all(|c| c["room"] == "health" && c["era"] == "future"),
        "{text}"
    );
    let (_, all) = call(&museum(), "list_cells", json!({})).await;
    assert_eq!(serde_json::from_str::<Vec<Value>>(&all).unwrap().len(), 34);
}

#[tokio::test]
async fn searches_without_minding_case_or_accents() {
    let (error, text) = call(
        &museum(),
        "search_cells",
        json!({ "query": "FUSION reseau" }),
    )
    .await;
    assert!(!error, "{text}");
    assert!(text.contains("La fusion raccordée au réseau"), "{text}");
    let (error, _) = call(&museum(), "search_cells", json!({ "query": "   " })).await;
    assert!(error);
}

#[tokio::test]
async fn reads_a_cell_or_explains_why_not() {
    let (error, text) = call(&museum(), "get_cell", json!({ "address": "0x01" })).await;
    assert!(!error, "{text}");
    assert!(text.contains("Le smartphone à écran tactile"), "{text}");
    let (error, text) = call(&museum(), "get_cell", json!({ "address": "0x80" })).await;
    assert!(error && text.contains("vide"), "{text}");
    let (error, text) = call(&museum(), "get_cell", json!({ "address": "rue" })).await;
    assert!(error && text.contains("hexadécimal"), "{text}");
}

#[tokio::test]
async fn refuses_browsers() {
    let message = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" });
    let reply = post(&museum(), message, &[("origin", "https://evil.example")]).await;
    assert_eq!(reply.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn writes_need_the_token() {
    let writable = writable_museum();
    let (error, text) = call(&writable, "create_cell", invention("Le papier solaire")).await;
    assert!(error && text.contains("Jeton manquant"), "{text}");
    let wrong = [(
        "authorization",
        "Bearer jeton-de-test-0123456789abcdef-012345678X",
    )];
    let (error, _) = call_with(
        &writable,
        "create_cell",
        invention("Le papier solaire"),
        &wrong,
    )
    .await;
    assert!(error);
    let (error, text) = call_as_assistant(&museum(), "create_cell", invention("Le papier")).await;
    assert!(error && text.contains("Jeton manquant"), "{text}");
}

#[tokio::test]
async fn the_assistant_creates_edits_then_frees_with_confirmation() {
    let museum = writable_museum();
    let (error, text) =
        call_as_assistant(&museum, "create_cell", invention("Le papier solaire")).await;
    assert!(!error, "{text}");
    let created: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(created["address"], "0x40");
    assert_eq!(created["mine"], true);

    let edit = json!({ "address": "0x40", "title": "Le papier peint solaire", "year": 2033 });
    let (error, text) = call_as_assistant(&museum, "update_cell", edit).await;
    assert!(!error, "{text}");
    let (_, text) = call(&museum, "get_cell", json!({ "address": "0x40" })).await;
    assert!(
        text.contains("Le papier peint solaire") && text.contains("2033"),
        "{text}"
    );
    assert!(text.contains("imprimés comme du papier peint"), "{text}");

    let (error, text) =
        call_as_assistant(&museum, "delete_cell", json!({ "address": "0x40" })).await;
    assert!(!error && text.contains("Rien n'a été supprimé"), "{text}");
    let (error, _) = call(&museum, "get_cell", json!({ "address": "0x40" })).await;
    assert!(
        !error,
        "la case doit survivre a une suppression non confirmee"
    );

    let confirmed = json!({ "address": "0x40", "confirm": true });
    let (error, text) = call_as_assistant(&museum, "delete_cell", confirmed).await;
    assert!(!error && text.contains("0x40 libérée"), "{text}");
    let (error, _) = call(&museum, "get_cell", json!({ "address": "0x40" })).await;
    assert!(error);
}

#[tokio::test]
async fn the_rom_and_the_rules_hold_for_the_assistant() {
    let museum = writable_museum();
    let edit = json!({ "address": "0x01", "title": "Le smartphone pliable" });
    let (error, text) = call_as_assistant(&museum, "update_cell", edit).await;
    assert!(error && text.contains("lecture seule"), "{text}");
    let (error, text) =
        call_as_assistant(&museum, "delete_cell", json!({ "address": "0x01" })).await;
    assert!(error && text.contains("lecture seule"), "{text}");

    let mut linked = invention("Le papier solaire");
    linked["summary"] = json!("Toute la documentation est sur papier-solaire.example.");
    let (error, text) = call_as_assistant(&museum, "create_cell", linked).await;
    assert!(error && text.contains("liens"), "{text}");

    let (error, text) =
        call_as_assistant(&museum, "update_cell", json!({ "address": "0x40" })).await;
    assert!(
        error && text.contains("vide") || text.contains("Rien à modifier"),
        "{text}"
    );

    for title in ["Invention un", "Invention deux", "Invention trois"] {
        let (error, text) = call_as_assistant(&museum, "create_cell", invention(title)).await;
        assert!(!error, "{text}");
    }
    let (error, text) = call_as_assistant(&museum, "create_cell", invention("De trop")).await;
    assert!(error && text.contains("FREE"), "{text}");
}

#[tokio::test]
async fn the_assistant_cannot_touch_a_visitor_cell() {
    let museum = writable_museum();
    let account = json!({ "username": "ada", "password": "correct horse battery" });
    let request = Request::post("/api/accounts")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(account.to_string()))
        .unwrap();
    let response = museum.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
    let cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    let session = cookie.split(';').next().unwrap().to_owned();
    let request = Request::post("/api/cells")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, session)
        .body(Body::from(invention("Le papier d'Ada").to_string()))
        .unwrap();
    let response = museum.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);

    let edit = json!({ "address": "0x40", "title": "Volé" });
    let (error, text) = call_as_assistant(&museum, "update_cell", edit).await;
    assert!(error && text.contains("Seul l'auteur"), "{text}");
    let confirmed = json!({ "address": "0x40", "confirm": true });
    let (error, text) = call_as_assistant(&museum, "delete_cell", confirmed).await;
    assert!(error && text.contains("Seul l'auteur"), "{text}");
}

#[tokio::test]
async fn nobody_can_register_as_the_assistant() {
    let account = json!({ "username": "assistant", "password": "correct horse battery" });
    let request = Request::post("/api/accounts")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(account.to_string()))
        .unwrap();
    let response = museum().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[test]
fn a_short_token_is_refused() {
    assert!(AppState::in_memory().with_mcp_token("trop-court").is_err());
    assert!(
        AppState::in_memory()
            .with_mcp_token(&format!("{TOKEN}\n"))
            .is_ok()
    );
}

/// Inscrit un visiteur et renvoie son cookie de session.
async fn register(museum: &Router, username: &str) -> String {
    let account = json!({ "username": username, "password": "correct horse battery" });
    let request = Request::post("/api/accounts")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(account.to_string()))
        .unwrap();
    let response = museum.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
    let cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    cookie.split(';').next().unwrap().to_owned()
}

async fn issue_token(museum: &Router, session: Option<&str>) -> (StatusCode, Value) {
    let mut request = Request::post("/api/mcp-tokens");
    if let Some(session) = session {
        request = request.header(header::COOKIE, session);
    }
    let response = museum
        .clone()
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn a_visitor_token_needs_a_login() {
    let (status, _) = issue_token(&museum(), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_visitor_ai_writes_in_their_name_without_mcp_token() {
    let museum = museum();
    let session = register(&museum, "grace").await;
    let (status, body) = issue_token(&museum, Some(&session)).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["expiresInS"], json!(7 * 24 * 3600));
    let bearer = format!("Bearer {}", body["token"].as_str().unwrap());
    let auth = [("authorization", bearer.as_str())];

    let (error, text) = call_with(
        &museum,
        "create_cell",
        invention("Le papier de Grace"),
        &auth,
    )
    .await;
    assert!(!error, "{text}");
    let cell: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(cell["mine"], json!(true), "{text}");

    // La case est bien a Grace : sa session de navigateur peut la liberer
    let request = Request::delete("/api/cells/0x40")
        .header(header::COOKIE, session)
        .body(Body::empty())
        .unwrap();
    let response = museum.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}
