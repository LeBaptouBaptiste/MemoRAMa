// Defi « IA qu'a demander » : serveur MCP (Streamable HTTP) sur /mcp, dans le meme binaire.
// Sans session : chaque requete est traitee seule, rien n'est garde en memoire entre deux appels.
use std::sync::Arc;

use axum::{Router, middleware};
use rmcp::{
    ServerHandler,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{Implementation, ServerCapabilities, ServerConfig},
    schemars::{self, JsonSchema},
    tool, tool_handler, tool_router,
    transport::streamable_http_server::{
        StreamableHttpServerConfig, StreamableHttpService, session::never::NeverSessionManager,
    },
};
use serde::{Deserialize, Serialize};

use crate::{
    MAX_BODY_BYTES,
    cells::{
        self, CellSummary,
        address::Zone,
        rom::{Era, Room},
    },
    rate_limit,
    state::AppState,
};

pub const PATH: &str = "/mcp";
const MAX_QUERY_CHARS: usize = 100;

const INSTRUCTIONS: &str = "MemoRAMa est un musée des réussites de l'Humanité entre 2006 et 2046, \
rangé dans une barrette de mémoire : chaque case (adresse hexadécimale de 0x00 à 0xFF) contient \
une invention. La ROM (0x00 à 0x3F) est la collection permanente du musée, en lecture seule. \
La RAM (0x40 à 0xFF) accueille les inventions des visiteurs, pour une durée limitée. \
Les années passées sont des réussites avérées, les années futures des « souvenirs du futur ».";

/// Filtres de list_cells ; un filtre absent ne restreint rien.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ListFilter {
    /// Salle thematique.
    room: Option<Room>,
    /// past : reussite averee ; future : souvenir du futur.
    era: Option<Era>,
    /// rom : collection permanente ; ram : inventions des visiteurs.
    zone: Option<Zone>,
}

impl ListFilter {
    fn keeps(&self, cell: &CellSummary) -> bool {
        self.room.is_none_or(|room| room == cell.room)
            && self.era.is_none_or(|era| era == cell.era)
            && self.zone.is_none_or(|zone| zone == cell.zone)
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Search {
    /// Mots cherches dans le titre et la description ; casse et accents ignores.
    query: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct At {
    /// Adresse hexadecimale de la case, de 0x00 a 0xFF (par exemple 0x1F).
    address: String,
}

/// Minuscules sans accents : « Énergie » et « energie » se valent.
fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

fn to_json(value: &impl Serialize) -> Result<String, String> {
    serde_json::to_string_pretty(value).map_err(|error| {
        tracing::error!(%error, "mcp serialization failed");
        "Erreur interne : réponse illisible.".to_owned()
    })
}

#[derive(Clone)]
pub struct Museum {
    state: AppState,
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl Museum {
    fn new(state: AppState) -> Self {
        Self {
            state,
            tool_router: Self::tool_router(),
        }
    }

    #[tool(
        description = "Liste les inventions exposées (adresse, année, salle, époque, titre), \
                       filtrables par salle, époque et zone.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn list_cells(&self, Parameters(filter): Parameters<ListFilter>) -> Result<String, String> {
        let cells: Vec<CellSummary> = cells::visible_cells(&self.state, None)
            .into_iter()
            .map(|detail| detail.cell)
            .filter(|cell| filter.keeps(cell))
            .collect();
        to_json(&cells)
    }

    #[tool(
        description = "Cherche des inventions par mots-clés dans leur titre et leur description \
                       (tous les mots doivent apparaître).",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn search_cells(&self, Parameters(search): Parameters<Search>) -> Result<String, String> {
        let words: Vec<String> = fold(&search.query)
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        if words.is_empty() || search.query.chars().count() > MAX_QUERY_CHARS {
            return Err(format!("Recherche : de 1 à {MAX_QUERY_CHARS} caractères."));
        }
        let found: Vec<CellSummary> = cells::visible_cells(&self.state, None)
            .into_iter()
            .filter(|detail| {
                let text = fold(&format!("{} {}", detail.cell.title, detail.summary));
                words.iter().all(|word| text.contains(word.as_str()))
            })
            .map(|detail| detail.cell)
            .collect();
        to_json(&found)
    }

    #[tool(
        description = "Lit une case : l'invention complète, avec sa description.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn get_cell(&self, Parameters(at): Parameters<At>) -> Result<String, String> {
        let cell = cells::lookup(&self.state, &at.address, None).map_err(|p| p.to_string())?;
        to_json(&cell)
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Museum {
    fn get_info(&self) -> ServerConfig {
        let server = Implementation::new(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
            .with_title("MemoRAMa");
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(server)
            .with_instructions(INSTRUCTIONS)
    }
}

fn config() -> StreamableHttpServerConfig {
    StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_sse_keep_alive(None)
        .with_max_request_body_bytes(MAX_BODY_BYTES)
        // Site public derriere un reverse proxy : le Host varie selon le deploiement. Le DNS
        // rebinding vise les navigateurs : on refuse toute requete qui porte un en-tete Origin
        // (un client MCP n'en envoie pas, un navigateur toujours).
        .disable_allowed_hosts()
        .enforce_origin_validation()
}

pub fn routes(state: &AppState) -> Router<AppState> {
    let museum = state.clone();
    let service = StreamableHttpService::new(
        move || Ok(Museum::new(museum.clone())),
        Arc::new(NeverSessionManager::default()),
        config(),
    );
    Router::new()
        .route_service(PATH, service)
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            rate_limit::writes,
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_case_and_accents() {
        assert_eq!(fold("Énergie SOLAIRE à Noël"), "energie solaire a noel");
        assert_eq!(fold("Garçon, île, où"), "garcon, ile, ou");
    }
}
