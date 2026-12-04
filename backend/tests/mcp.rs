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
    let message = json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": tool, "arguments": arguments }
    });
    let reply = post(router, message, &[]).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let result = &reply.body["result"];
    let text = result["content"][0]["text"].as_str().unwrap_or_default();
    (result["isError"] == json!(true), text.to_owned())
}

fn museum() -> Router {
    app(AppState::in_memory())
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
    for name in ["list_cells", "search_cells", "get_cell"] {
        assert!(names.contains(&name), "{names:?}");
    }
    let list = tools.iter().find(|t| t["name"] == "list_cells").unwrap();
    assert_eq!(list["annotations"]["readOnlyHint"], true);
    assert!(list["inputSchema"].to_string().contains("health"), "{list}");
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
