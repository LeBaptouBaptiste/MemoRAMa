// Limitation de debit par client, en fenetre fixe : assez pour freiner le spam et la force brute.
use std::{
    collections::HashMap,
    sync::{Mutex, PoisonError},
};

use axum::{
    extract::{Request, State},
    http::{HeaderMap, Method},
    middleware::Next,
    response::Response,
};

use crate::{
    problem::Problem,
    state::{AppState, now_s},
};

// Pose par Caddy (Charon, deploy/caddy/Caddyfile), qui ecrase la valeur envoyee par le client. Le
// conteneur n'est joignable que par Caddy ; en acces direct (dev), tous les clients partagent la meme
// fenetre.
const CLIENT_IP_HEADER: &str = "x-real-ip";
const DIRECT_CLIENT: &str = "direct";

struct Window {
    start_s: u64,
    hits: u32,
}

pub struct RateLimiter {
    max_hits: u32,
    window_s: u64,
    windows: Mutex<HashMap<String, Window>>,
}

impl RateLimiter {
    pub fn new(max_hits: u32, window_s: u64) -> Self {
        Self {
            max_hits,
            window_s,
            windows: Mutex::new(HashMap::new()),
        }
    }

    fn allow(&self, client: &str, now_s: u64) -> bool {
        let mut windows = self.windows.lock().unwrap_or_else(PoisonError::into_inner);
        let window = windows.entry(client.to_owned()).or_insert(Window {
            start_s: now_s,
            hits: 0,
        });
        if now_s >= window.start_s + self.window_s {
            *window = Window {
                start_s: now_s,
                hits: 0,
            };
        }
        window.hits += 1;
        window.hits <= self.max_hits
    }

    pub fn purge(&self, now_s: u64) {
        let mut windows = self.windows.lock().unwrap_or_else(PoisonError::into_inner);
        windows.retain(|_, window| now_s < window.start_s + self.window_s);
    }
}

fn client(headers: &HeaderMap) -> &str {
    headers
        .get(CLIENT_IP_HEADER)
        .and_then(|value| value.to_str().ok())
        .unwrap_or(DIRECT_CLIENT)
}

async fn limit(limiter: &RateLimiter, request: Request, next: Next) -> Result<Response, Problem> {
    if !limiter.allow(client(request.headers()), now_s()) {
        tracing::warn!(path = %request.uri().path(), "rate limited");
        return Err(Problem::too_many_requests());
    }
    Ok(next.run(request).await)
}

/// Connexion et creation de compte : freine la force brute.
pub async fn auth(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, Problem> {
    limit(&state.auth_limiter, request, next).await
}

/// Ecritures (MALLOC, FREE, signalements) ; la lecture reste libre.
pub async fn writes(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, Problem> {
    if matches!(*request.method(), Method::GET | Method::HEAD) {
        return Ok(next.run(request).await);
    }
    limit(&state.write_limiter, request, next).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_past_the_limit_then_reopens_with_the_next_window() {
        let limiter = RateLimiter::new(2, 60);
        assert!(limiter.allow("a", 0));
        assert!(limiter.allow("a", 10));
        assert!(!limiter.allow("a", 20));
        assert!(limiter.allow("b", 20), "chaque client a sa fenetre");
        assert!(limiter.allow("a", 60));
    }

    #[test]
    fn purge_forgets_closed_windows() {
        let limiter = RateLimiter::new(1, 60);
        assert!(limiter.allow("a", 0));
        limiter.purge(59);
        assert_eq!(limiter.windows.lock().unwrap().len(), 1);
        limiter.purge(60);
        assert!(limiter.windows.lock().unwrap().is_empty());
    }
}
