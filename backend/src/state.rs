use std::{
    io,
    path::Path,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use crate::{accounts::Sessions, problem::Problem, rate_limit::RateLimiter, store::Store};

const AUTH_ATTEMPTS: u32 = 10;
const AUTH_WINDOW_S: u64 = 10 * 60;
const WRITES: u32 = 30;
const WRITE_WINDOW_S: u64 = 60;
const SWEEP_EVERY: Duration = Duration::from_secs(60);
const MIN_MCP_TOKEN_CHARS: usize = 32;

pub fn now_s() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// Etat partage par toutes les routes.
#[derive(Clone)]
pub struct AppState {
    pub(crate) store: Arc<Store>,
    pub(crate) sessions: Arc<Sessions>,
    pub(crate) auth_limiter: Arc<RateLimiter>,
    pub(crate) write_limiter: Arc<RateLimiter>,
    /// Jeton qui ouvre l'ecriture par MCP ; sans lui, le serveur MCP est en lecture seule.
    pub(crate) mcp_token: Option<Arc<str>>,
}

impl AppState {
    pub fn in_memory() -> Self {
        Self::with(Store::in_memory())
    }

    /// Charge les donnees de `dir` (cree au besoin).
    pub fn open(dir: &Path) -> io::Result<Self> {
        Store::open(dir).map(Self::with)
    }

    fn with(store: Store) -> Self {
        Self {
            store: Arc::new(store),
            sessions: Arc::default(),
            auth_limiter: Arc::new(RateLimiter::new(AUTH_ATTEMPTS, AUTH_WINDOW_S)),
            write_limiter: Arc::new(RateLimiter::new(WRITES, WRITE_WINDOW_S)),
            mcp_token: None,
        }
    }

    /// Ouvre l'ecriture par MCP a qui presente ce jeton (au moins 32 caracteres).
    pub fn with_mcp_token(mut self, token: &str) -> Result<Self, Problem> {
        // Un secret cree avec `echo` finit souvent par un saut de ligne
        let token = token.trim();
        if token.chars().count() < MIN_MCP_TOKEN_CHARS {
            return Err(Problem::bad_request(format!(
                "MCP_TOKEN : au moins {MIN_MCP_TOKEN_CHARS} caractères."
            )));
        }
        self.mcp_token = Some(token.into());
        Ok(self)
    }

    /// Cree ou met a jour le compte de moderation `admin` avec ce mot de passe.
    pub async fn ensure_admin(&self, password: String) -> Result<(), Problem> {
        crate::accounts::ensure_admin(self, password).await
    }

    /// Libere les cases expirees, oublie les sessions et fenetres de debit perimees.
    pub async fn sweep(&self, now_s: u64) {
        self.sessions.purge(now_s);
        self.auth_limiter.purge(now_s);
        self.write_limiter.purge(now_s);
        let expired = self.store.read().has_expired(now_s);
        if !expired {
            return;
        }
        // Un echec de sauvegarde est deja journalise par le store ; on retentera au prochain tour
        if let Ok(freed) = self.store.update(|data| Ok(data.sweep(now_s))).await {
            tracing::info!(freed, "expired cells freed");
        }
    }

    pub fn spawn_sweeper(&self) {
        let state = self.clone();
        tokio::spawn(async move {
            let mut ticks = tokio::time::interval(SWEEP_EVERY);
            loop {
                ticks.tick().await;
                state.sweep(now_s()).await;
            }
        });
    }
}
