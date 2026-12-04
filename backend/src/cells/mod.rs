pub mod address;
pub mod ram;
pub mod rom;
pub mod text;

use axum::{Json, Router, extract::Path, extract::State, middleware, routing::get, routing::post};
use serde::Serialize;

use crate::{
    accounts::CurrentUser,
    problem::Problem,
    rate_limit,
    state::{AppState, now_s},
    store::{Data, RamCell},
};
use address::{Address, Zone};
pub use ram::QUOTA;
use rom::{Era, ROM, RomEntry, Room};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CellSummary {
    pub(crate) address: Address,
    pub(crate) zone: Zone,
    pub(crate) title: String,
    pub(crate) year: u16,
    pub(crate) room: Room,
    pub(crate) era: Era,
    #[serde(flatten)]
    ram: Option<RamMeta>,
}

/// Ce que le visiteur sait d'une case RAM.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RamMeta {
    mine: bool,
    expires_in_s: u64,
    /// Masquee apres trop de signalements : seul un modérateur la voit encore.
    hidden: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CellDetail {
    #[serde(flatten)]
    pub(crate) cell: CellSummary,
    pub(crate) summary: String,
}

fn rom_cell(address: Address, entry: &RomEntry) -> CellDetail {
    CellDetail {
        cell: CellSummary {
            address,
            zone: address.zone(),
            title: entry.title.to_owned(),
            year: entry.year,
            room: entry.room,
            era: entry.era,
            ram: None,
        },
        summary: entry.summary.to_owned(),
    }
}

fn ram_cell(
    address: Address,
    cell: &RamCell,
    viewer: Option<&CurrentUser>,
    now_s: u64,
) -> CellDetail {
    CellDetail {
        cell: CellSummary {
            address,
            zone: address.zone(),
            title: cell.title.clone(),
            year: cell.year,
            room: cell.room,
            era: Era::of(cell.year),
            ram: Some(RamMeta {
                mine: viewer.is_some_and(|user| user.username == cell.owner),
                expires_in_s: cell.expires_at_s.saturating_sub(now_s),
                hidden: ram::is_hidden(cell),
            }),
        },
        summary: cell.summary.clone(),
    }
}

/// Une case expiree n'existe plus ; une case masquee n'existe plus que pour la moderation.
fn visible(cell: &RamCell, viewer: Option<&CurrentUser>, now_s: u64) -> bool {
    cell.expires_at_s > now_s && (!ram::is_hidden(cell) || viewer.is_some_and(|user| user.admin))
}

fn rom_cells() -> impl Iterator<Item = (Address, &'static RomEntry)> {
    // ROM.len() <= RAM_START (teste dans rom.rs) : l'index tient dans un u8
    (0u8..)
        .zip(ROM)
        .map(|(index, entry)| (Address(index), entry))
}

fn ram_cells<'a>(
    data: &'a Data,
    viewer: Option<&'a CurrentUser>,
    now_s: u64,
) -> impl Iterator<Item = CellDetail> + 'a {
    data.cells
        .iter()
        .filter(move |(_, cell)| visible(cell, viewer, now_s))
        .map(move |(&index, cell)| ram_cell(Address(index), cell, viewer, now_s))
}

/// Toutes les cases visibles, ROM puis RAM, par adresse croissante.
fn all_cells(data: &Data, viewer: Option<&CurrentUser>, now_s: u64) -> Vec<CellDetail> {
    rom_cells()
        .map(|(address, entry)| rom_cell(address, entry))
        .chain(ram_cells(data, viewer, now_s))
        .collect()
}

/// Case visible a cette adresse ; None si elle est vide (ou masquee pour ce visiteur).
fn find_cell(
    data: &Data,
    address: Address,
    viewer: Option<&CurrentUser>,
    now_s: u64,
) -> Option<CellDetail> {
    if let Some(entry) = ROM.get(usize::from(address.0)) {
        return Some(rom_cell(address, entry));
    }
    data.cells
        .get(&address.0)
        .filter(|cell| visible(cell, viewer, now_s))
        .map(|cell| ram_cell(address, cell, viewer, now_s))
}

pub fn parse_address(raw: &str) -> Result<Address, Problem> {
    Address::parse(raw)
        .ok_or_else(|| Problem::bad_request("Adresse attendue en hexadécimal, de 0x00 à 0xFF."))
}

fn empty(address: Address) -> Problem {
    Problem::not_found(format!("La case {address} est vide."))
}

/// Les cases visibles pour ce visiteur, ROM puis RAM.
pub fn visible_cells(state: &AppState, viewer: Option<&CurrentUser>) -> Vec<CellDetail> {
    all_cells(&state.store.read(), viewer, now_s())
}

/// La case visible a l'adresse `raw` (« 0x1F »), sinon 400 ou 404.
pub fn lookup(
    state: &AppState,
    raw: &str,
    viewer: Option<&CurrentUser>,
) -> Result<CellDetail, Problem> {
    let address = parse_address(raw)?;
    find_cell(&state.store.read(), address, viewer, now_s()).ok_or_else(|| empty(address))
}

async fn list_cells(
    State(state): State<AppState>,
    viewer: Option<CurrentUser>,
) -> Json<Vec<CellSummary>> {
    let cells = visible_cells(&state, viewer.as_ref());
    Json(cells.into_iter().map(|detail| detail.cell).collect())
}

async fn get_cell(
    State(state): State<AppState>,
    viewer: Option<CurrentUser>,
    Path(raw): Path<String>,
) -> Result<Json<CellDetail>, Problem> {
    lookup(&state, &raw, viewer.as_ref()).map(Json)
}

async fn list_rooms() -> Json<&'static [Room]> {
    Json(Room::ALL)
}

pub fn routes(state: &AppState) -> Router<AppState> {
    Router::new()
        .route("/api/rooms", get(list_rooms))
        .route("/api/cells", get(list_cells).post(ram::malloc))
        .route("/api/cells/{address}", get(get_cell).delete(ram::free))
        .route("/api/cells/{address}/reports", post(ram::report))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            rate_limit::writes,
        ))
}
