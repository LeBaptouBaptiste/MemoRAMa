// Comptes des visiteurs : mots de passe haches (Argon2id), session par cookie HttpOnly.
use std::{
    collections::HashMap,
    ops::RangeInclusive,
    sync::{Mutex, MutexGuard, PoisonError},
};

use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use axum::{
    Json, Router,
    extract::{FromRequestParts, OptionalFromRequestParts, State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header, request::Parts},
    middleware,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};

use crate::{
    cells::QUOTA,
    problem::Problem,
    rate_limit,
    state::{AppState, now_s},
    store::User,
};

const COOKIE: &str = "memorama_session";
const SESSION_TTL_S: u64 = 7 * 24 * 3600;
const TOKEN_BYTES: usize = 32;
const USERNAME_LEN: RangeInclusive<usize> = 3..=24;
const PASSWORD_LEN: RangeInclusive<usize> = 10..=128;
/// Compte de moderation, cree au demarrage depuis ADMIN_PASSWORD ; reserve.
const ADMIN_USERNAME: &str = "admin";
/// Compte au nom duquel ecrit le serveur MCP (jeton MCP_TOKEN) ; reserve, sans mot de passe.
const ASSISTANT_USERNAME: &str = "assistant";
const RESERVED_USERNAMES: [&str; 2] = [ADMIN_USERNAME, ASSISTANT_USERNAME];

struct Session {
    username: String,
    expires_at_s: u64,
}

/// Sessions ouvertes, en memoire : un redemarrage deconnecte tout le monde.
#[derive(Default)]
pub struct Sessions(Mutex<HashMap<String, Session>>);

impl Sessions {
    fn lock(&self) -> MutexGuard<'_, HashMap<String, Session>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn open(&self, username: String, now_s: u64) -> Result<String, Problem> {
        let mut bytes = [0u8; TOKEN_BYTES];
        getrandom::fill(&mut bytes).map_err(Problem::internal)?;
        let token: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
        let session = Session {
            username,
            expires_at_s: now_s + SESSION_TTL_S,
        };
        self.lock().insert(token.clone(), session);
        Ok(token)
    }

    fn username(&self, token: &str, now_s: u64) -> Option<String> {
        self.lock()
            .get(token)
            .filter(|session| session.expires_at_s > now_s)
            .map(|session| session.username.clone())
    }

    fn close(&self, token: &str) {
        self.lock().remove(token);
    }

    pub fn purge(&self, now_s: u64) {
        self.lock()
            .retain(|_, session| session.expires_at_s > now_s);
    }
}

/// Visiteur connecte, extrait du cookie de session.
pub struct CurrentUser {
    pub username: String,
    pub admin: bool,
}

impl CurrentUser {
    /// L'assistant IA : un visiteur comme les autres (quota compris), jamais moderateur.
    pub fn assistant() -> Self {
        Self {
            username: ASSISTANT_USERNAME.to_owned(),
            admin: false,
        }
    }
}

fn session_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .find_map(|pair| pair.trim().strip_prefix(COOKIE)?.strip_prefix('='))
}

/// Visiteur derriere un jeton de session : cookie du navigateur, ou jeton MCP de son IA.
pub(crate) fn user_for_token(state: &AppState, token: &str) -> Option<CurrentUser> {
    let username = state.sessions.username(token, now_s())?;
    let admin = state.store.read().users.get(&username)?.admin;
    Some(CurrentUser { username, admin })
}

fn current_user(headers: &HeaderMap, state: &AppState) -> Option<CurrentUser> {
    user_for_token(state, session_token(headers)?)
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = Problem;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Problem> {
        current_user(&parts.headers, state)
            .ok_or_else(|| Problem::unauthorized("Connectez-vous pour continuer."))
    }
}

impl OptionalFromRequestParts<AppState> for CurrentUser {
    type Rejection = Problem;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Option<Self>, Problem> {
        Ok(current_user(&parts.headers, state))
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Credentials {
    username: String,
    password: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Me {
    username: String,
    admin: bool,
    cells_used: usize,
    quota: usize,
}

fn validate_new(credentials: &Credentials) -> Result<(), Problem> {
    let name = &credentials.username;
    let valid_name = USERNAME_LEN.contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-');
    if !valid_name || RESERVED_USERNAMES.contains(&name.as_str()) {
        return Err(Problem::bad_request(
            "Identifiant : 3 à 24 caractères parmi a-z, 0-9, _ et -.",
        ));
    }
    if !PASSWORD_LEN.contains(&credentials.password.chars().count()) {
        return Err(Problem::bad_request("Mot de passe : 10 à 128 caractères."));
    }
    Ok(())
}

// Le hachage coute volontairement cher : hors des threads du runtime async
async fn hash(password: String) -> Result<String, Problem> {
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes())
            .map(|hash| hash.to_string())
    })
    .await
    .map_err(Problem::internal)?
    .map_err(Problem::internal)
}

async fn verify(password: String, stored: String) -> Result<bool, Problem> {
    tokio::task::spawn_blocking(move || {
        PasswordHash::new(&stored).is_ok_and(|parsed| {
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok()
        })
    })
    .await
    .map_err(Problem::internal)
}

fn me(state: &AppState, username: String) -> Me {
    let data = state.store.read();
    Me {
        admin: data.users.get(&username).is_some_and(|user| user.admin),
        cells_used: data.cells_of(&username),
        quota: QUOTA,
        username,
    }
}

fn open_session(
    state: &AppState,
    username: String,
    status: StatusCode,
) -> Result<Response, Problem> {
    let token = state.sessions.open(username.clone(), now_s())?;
    let cookie = format!(
        "{COOKIE}={token}; Path=/; HttpOnly; Secure; SameSite=Strict; Max-Age={SESSION_TTL_S}"
    );
    Ok((
        status,
        [(header::SET_COOKIE, cookie)],
        Json(me(state, username)),
    )
        .into_response())
}

fn username_taken() -> Problem {
    Problem::conflict("Cet identifiant est déjà pris.")
}

async fn register(
    State(state): State<AppState>,
    body: Result<Json<Credentials>, JsonRejection>,
) -> Result<Response, Problem> {
    let Json(credentials) = body?;
    validate_new(&credentials)?;
    let taken = state.store.read().users.contains_key(&credentials.username);
    if taken {
        return Err(username_taken());
    }
    let password_hash = hash(credentials.password).await?;
    let username = credentials.username;
    state
        .store
        .update(|data| {
            if data.users.contains_key(&username) {
                return Err(username_taken());
            }
            let user = User {
                password_hash,
                admin: false,
            };
            data.users.insert(username.clone(), user);
            Ok(())
        })
        .await?;
    tracing::info!("account created");
    open_session(&state, username, StatusCode::CREATED)
}

async fn login(
    State(state): State<AppState>,
    body: Result<Json<Credentials>, JsonRejection>,
) -> Result<Response, Problem> {
    let Json(credentials) = body?;
    let stored = state
        .store
        .read()
        .users
        .get(&credentials.username)
        .map(|user| user.password_hash.clone());
    let valid = match stored {
        Some(stored) => verify(credentials.password, stored).await?,
        None => false,
    };
    if !valid {
        return Err(Problem::unauthorized(
            "Identifiant ou mot de passe incorrect.",
        ));
    }
    open_session(&state, credentials.username, StatusCode::OK)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct McpToken {
    token: String,
    expires_in_s: u64,
}

/// Jeton pour l'IA du visiteur : une session a part, qu'elle presente en Bearer sur /mcp pour
/// ecrire en son nom. Montre une seule fois, jamais mis en cache.
async fn mcp_token(
    State(state): State<AppState>,
    user: CurrentUser,
) -> Result<impl IntoResponse, Problem> {
    let token = state.sessions.open(user.username, now_s())?;
    tracing::info!("mcp token issued");
    let body = McpToken {
        token,
        expires_in_s: SESSION_TTL_S,
    };
    Ok((
        StatusCode::CREATED,
        [(header::CACHE_CONTROL, "no-store")],
        Json(body),
    ))
}

async fn whoami(State(state): State<AppState>, user: CurrentUser) -> Json<Me> {
    Json(me(&state, user.username))
}

async fn logout(State(state): State<AppState>, headers: HeaderMap) -> impl IntoResponse {
    if let Some(token) = session_token(&headers) {
        state.sessions.close(token);
    }
    let cookie = format!("{COOKIE}=; Path=/; HttpOnly; Secure; SameSite=Strict; Max-Age=0");
    (StatusCode::NO_CONTENT, [(header::SET_COOKIE, cookie)])
}

pub async fn ensure_admin(state: &AppState, password: String) -> Result<(), Problem> {
    if !PASSWORD_LEN.contains(&password.chars().count()) {
        return Err(Problem::bad_request(
            "ADMIN_PASSWORD : 10 à 128 caractères.",
        ));
    }
    let password_hash = hash(password).await?;
    state
        .store
        .update(|data| {
            let admin = User {
                password_hash,
                admin: true,
            };
            data.users.insert(ADMIN_USERNAME.to_owned(), admin);
            Ok(())
        })
        .await
}

pub fn routes(state: &AppState) -> Router<AppState> {
    Router::new()
        .route("/api/accounts", post(register))
        .route("/api/sessions", post(login))
        .route("/api/mcp-tokens", post(mcp_token))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            rate_limit::auth,
        ))
        .route("/api/sessions/current", get(whoami).delete(logout))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    fn credentials(username: &str, password: &str) -> Credentials {
        Credentials {
            username: username.into(),
            password: password.into(),
        }
    }

    #[test]
    fn accepts_simple_lowercase_usernames() {
        assert!(validate_new(&credentials("ada_lovelace-1", "0123456789")).is_ok());
    }

    #[test]
    fn rejects_bad_usernames_and_short_passwords() {
        for name in [
            "ab",
            "Ada",
            "ada lovelace",
            "ada<script>",
            "admin",
            &"a".repeat(25),
        ] {
            assert!(
                validate_new(&credentials(name, "0123456789")).is_err(),
                "{name}"
            );
        }
        assert!(validate_new(&credentials("ada", "court")).is_err());
    }

    #[test]
    fn reads_the_session_among_other_cookies() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("theme=dark; memorama_session=abc; other=1"),
        );
        assert_eq!(session_token(&headers), Some("abc"));
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("memorama_sessionx=abc"),
        );
        assert_eq!(session_token(&headers), None);
    }

    #[test]
    fn sessions_expire() {
        let sessions = Sessions::default();
        let token = sessions.open("ada".into(), 0).unwrap();
        assert_eq!(sessions.username(&token, 10).as_deref(), Some("ada"));
        assert_eq!(sessions.username(&token, SESSION_TTL_S), None);
        sessions.purge(SESSION_TTL_S);
        assert!(sessions.lock().is_empty());
    }
}
