pub mod address;
pub mod rom;

use axum::{Json, Router, extract::Path, routing::get};
use serde::Serialize;

use crate::problem::Problem;
use address::{Address, Zone};
use rom::{Era, ROM, RomEntry, Room};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CellSummary {
    address: Address,
    zone: Zone,
    title: &'static str,
    year: u16,
    room: Room,
    era: Era,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CellDetail {
    #[serde(flatten)]
    cell: CellSummary,
    summary: &'static str,
}

fn summarize(address: Address, entry: &'static RomEntry) -> CellSummary {
    CellSummary {
        address,
        zone: address.zone(),
        title: entry.title,
        year: entry.year,
        room: entry.room,
        era: entry.era,
    }
}

fn rom_cells() -> impl Iterator<Item = (Address, &'static RomEntry)> {
    // ROM.len() <= RAM_START (teste dans rom.rs) : l'index tient dans un u8
    (0u8..)
        .zip(ROM)
        .map(|(index, entry)| (Address(index), entry))
}

async fn list_cells() -> Json<Vec<CellSummary>> {
    Json(rom_cells().map(|(a, e)| summarize(a, e)).collect())
}

async fn get_cell(Path(raw): Path<String>) -> Result<Json<CellDetail>, Problem> {
    let address = Address::parse(&raw)
        .ok_or_else(|| Problem::bad_request("Adresse attendue en hexadécimal, de 0x00 à 0xFF."))?;
    let entry = ROM
        .get(usize::from(address.0))
        .ok_or_else(|| Problem::not_found(format!("La case {address} est vide.")))?;
    Ok(Json(CellDetail {
        cell: summarize(address, entry),
        summary: entry.summary,
    }))
}

async fn list_rooms() -> Json<&'static [Room]> {
    Json(Room::ALL)
}

pub fn routes() -> Router {
    Router::new()
        .route("/api/rooms", get(list_rooms))
        .route("/api/cells", get(list_cells))
        .route("/api/cells/{address}", get(get_cell))
}
