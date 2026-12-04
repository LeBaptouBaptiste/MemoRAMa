// Defi « IA qu'a demander » : serveur MCP (Streamable HTTP) sur /mcp, dans le meme binaire.
// Sans session : chaque requete est traitee seule, rien n'est garde en memoire entre deux appels.
// Lecture ouverte a tous. Ecriture sur presentation d'un jeton (Authorization: Bearer) : celui d'un
// visiteur (POST /api/mcp-tokens), qui agit en son nom, ou MCP_TOKEN pour le compte « assistant ».
// Quota et regles de n'importe quel visiteur dans les deux cas.
use std::sync::Arc;

use axum::{
    Router,
    http::{header, request::Parts},
    middleware,
};
use rmcp::{
    ServerHandler,
    handler::server::{router::tool::ToolRouter, tool::Extension, wrapper::Parameters},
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
    accounts::{self, CurrentUser},
    cells::{
        self, CellSummary,
        address::Zone,
        ram::{self, CellEdit, NewCell},
        rom::{Era, Room},
    },
    problem::Problem,
    rate_limit,
    state::AppState,
};

pub const PATH: &str = "/mcp";
const MAX_QUERY_CHARS: usize = 100;
const BEARER: &str = "Bearer ";

const INSTRUCTIONS: &str = "MemoRAMa est un musée des réussites de l'Humanité entre 2006 et 2046, \
rangé dans une barrette de mémoire : chaque case (adresse hexadécimale de 0x00 à 0xFF) contient \
une invention. La ROM (0x00 à 0x3F) est la collection permanente du musée, en lecture seule. \
La RAM (0x40 à 0xFF) accueille les inventions des visiteurs, pour une durée limitée. \
Les années passées sont des réussites avérées, les années futures des « souvenirs du futur ». \
Lecture libre. Création, modification et suppression : au nom du visiteur dont le jeton \
accompagne la requête (3 cases au plus par compte). Avant toute suppression, obtenez l'accord explicite de \
l'utilisateur.";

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

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Update {
    /// Adresse de la case a modifier, en RAM (0x40 a 0xFF).
    address: String,
    /// Nouveau titre, 3 a 80 caracteres, sans lien ni balise.
    title: Option<String>,
    /// Nouvelle annee, de 2006 a 2046.
    year: Option<u16>,
    /// Nouvelle salle.
    room: Option<Room>,
    /// Nouvelle description, 10 a 400 caracteres, sans lien ni balise.
    summary: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Free {
    /// Adresse de la case a liberer, en RAM (0x40 a 0xFF).
    address: String,
    /// true seulement apres l'accord explicite de l'utilisateur ; sinon rien n'est supprime.
    #[serde(default)]
    confirm: bool,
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

/// Comparaison en temps constant : la duree ne revele pas combien de caracteres sont justes.
fn same_secret(presented: &str, expected: &str) -> bool {
    presented.len() == expected.len()
        && presented
            .bytes()
            .zip(expected.bytes())
            .fold(0, |diff, (a, b)| diff | (a ^ b))
            == 0
}

fn refusal(problem: Problem) -> String {
    problem.to_string()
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

impl Museum {
    fn new(state: AppState) -> Self {
        Self {
            state,
            tool_router: Self::tool_router(),
        }
    }

    /// Auteur des appels : le compte « assistant » avec MCP_TOKEN, ou le visiteur dont l'IA presente
    /// son jeton personnel.
    fn caller(&self, parts: &Parts) -> Option<CurrentUser> {
        let presented = parts
            .headers
            .get(header::AUTHORIZATION)?
            .to_str()
            .ok()?
            .strip_prefix(BEARER)?;
        if let Some(expected) = self.state.mcp_token.as_deref()
            && same_secret(presented, expected)
        {
            return Some(CurrentUser::assistant());
        }
        accounts::user_for_token(&self.state, presented)
    }

    fn writer(&self, parts: &Parts) -> Result<CurrentUser, String> {
        self.caller(parts).ok_or_else(|| {
            tracing::warn!("mcp write refused: missing or wrong token");
            "Jeton manquant ou invalide : sur le site, connectez-vous puis « Connecter mon IA » \
             donne un jeton à envoyer dans l'en-tête Authorization: Bearer <jeton>."
                .into()
        })
    }
}

#[tool_router]
impl Museum {
    #[tool(
        description = "Liste les inventions exposées (adresse, année, salle, époque, titre), \
                       filtrables par salle, époque et zone.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    fn list_cells(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(filter): Parameters<ListFilter>,
    ) -> Result<String, String> {
        let viewer = self.caller(&parts);
        let cells: Vec<CellSummary> = cells::visible_cells(&self.state, viewer.as_ref())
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
    fn search_cells(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(search): Parameters<Search>,
    ) -> Result<String, String> {
        let words: Vec<String> = fold(&search.query)
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        if words.is_empty() || search.query.chars().count() > MAX_QUERY_CHARS {
            return Err(format!("Recherche : de 1 à {MAX_QUERY_CHARS} caractères."));
        }
        let viewer = self.caller(&parts);
        let found: Vec<CellSummary> = cells::visible_cells(&self.state, viewer.as_ref())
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
    fn get_cell(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(at): Parameters<At>,
    ) -> Result<String, String> {
        let viewer = self.caller(&parts);
        let cell = cells::lookup(&self.state, &at.address, viewer.as_ref()).map_err(refusal)?;
        to_json(&cell)
    }

    #[tool(
        description = "Range une nouvelle invention dans une case libre de la RAM, au nom du \
                       compte « assistant » (3 cases au plus). Demande le jeton MCP.",
        annotations(destructive_hint = false, open_world_hint = false)
    )]
    async fn create_cell(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(new): Parameters<NewCell>,
    ) -> Result<String, String> {
        let user = self.writer(&parts)?;
        let cell = ram::malloc_as(&self.state, &user, new)
            .await
            .map_err(refusal)?;
        to_json(&cell)
    }

    #[tool(
        description = "Modifie une invention rangée en RAM par l'assistant : seuls les champs \
                       fournis changent. Demande le jeton MCP.",
        annotations(
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn update_cell(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(update): Parameters<Update>,
    ) -> Result<String, String> {
        let user = self.writer(&parts)?;
        let edit = CellEdit {
            title: update.title,
            year: update.year,
            room: update.room,
            summary: update.summary,
        };
        let cell = ram::edit_as(&self.state, &user, &update.address, edit)
            .await
            .map_err(refusal)?;
        to_json(&cell)
    }

    #[tool(
        description = "Libère (supprime définitivement) une case de la RAM rangée par \
                       l'assistant. Sans confirm: true, ne supprime rien et décrit la case : \
                       demandez alors l'accord explicite de l'utilisateur, puis rappelez l'outil \
                       avec confirm: true. Demande le jeton MCP.",
        annotations(
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn delete_cell(
        &self,
        Extension(parts): Extension<Parts>,
        Parameters(free): Parameters<Free>,
    ) -> Result<String, String> {
        let user = self.writer(&parts)?;
        if !free.confirm {
            let cell = ram::preview_free(&self.state, &user, &free.address).map_err(refusal)?;
            return Ok(format!(
                "Rien n'a été supprimé. La case {} contient « {} » ({}). La libérer est \
                 définitif : demandez son accord à l'utilisateur, puis rappelez delete_cell \
                 avec confirm: true.",
                cell.cell.address, cell.cell.title, cell.cell.year
            ));
        }
        let address = ram::free_as(&self.state, &user, &free.address)
            .await
            .map_err(refusal)?;
        Ok(format!("Case {address} libérée."))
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
