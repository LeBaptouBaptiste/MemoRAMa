// Zone RAM : MALLOC alloue une case a un visiteur connecte, FREE la libere, la TTL la libere seule.
use std::{collections::BTreeSet, ops::RangeInclusive};

use axum::{
    Json,
    extract::{Path, State, rejection::JsonRejection},
    http::StatusCode,
};
use rmcp::schemars::{self, JsonSchema};
use serde::Deserialize;

use super::{
    CellDetail,
    address::{Address, RAM_START, Zone},
    empty, parse_address, ram_cell,
    rom::{MUSEUM_YEARS, Room},
};
use crate::{
    accounts::CurrentUser,
    problem::Problem,
    state::{AppState, now_s},
    store::{Data, RamCell},
};

/// Cases RAM par compte (le moderateur n'en a pas).
pub const QUOTA: usize = 3;
const HIDE_AFTER_REPORTS: usize = 3;
const HOUR_S: u64 = 3600;
const DEFAULT_TTL_S: u64 = 48 * HOUR_S;
const TTL_S: RangeInclusive<u64> = HOUR_S..=7 * 24 * HOUR_S;
const TITLE_LEN: RangeInclusive<usize> = 3..=80;
const SUMMARY_LEN: RangeInclusive<usize> = 10..=400;

pub fn is_hidden(cell: &RamCell) -> bool {
    cell.reported_by.len() >= HIDE_AFTER_REPORTS
}

/// Une invention a ranger en RAM (MALLOC sur le site, create_cell par MCP).
#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewCell {
    /// Case voulue (0x40 a 0xFF) ; a defaut, la premiere case libre.
    address: Option<String>,
    /// Titre, 3 a 80 caracteres, sans lien ni balise.
    title: String,
    /// Annee de la reussite, de 2006 a 2046.
    year: u16,
    room: Room,
    /// Description, 10 a 400 caracteres, sans lien ni balise.
    summary: String,
    /// Duree de vie en secondes, de 3600 (1 h) a 604800 (7 jours) ; 48 h par defaut.
    ttl_s: Option<u64>,
}

/// Modification d'une case : seuls les champs fournis changent.
pub struct CellEdit {
    pub title: Option<String>,
    pub year: Option<u16>,
    pub room: Option<Room>,
    pub summary: Option<String>,
}

/// Caracteres invisibles qui pourraient maquiller un texte (zero-width, inversion bidi).
fn is_invisible(c: char) -> bool {
    matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}')
}

/// « exemple.com », « site.fr/page » : un point colle a un caractere, suivi de deux lettres.
fn looks_like_domain(word: &str) -> bool {
    word.match_indices('.').any(|(dot, _)| {
        let before = word[..dot].chars().next_back();
        let after = word[dot + 1..]
            .chars()
            .take_while(char::is_ascii_alphabetic)
            .count();
        before.is_some_and(char::is_alphanumeric) && after >= 2
    })
}

fn contains_link(text: &str) -> bool {
    let lower = text.to_lowercase();
    lower.contains("://")
        || lower.contains("www.")
        || text.split_whitespace().any(looks_like_domain)
}

/// Texte d'un visiteur : longueur bornee, ni HTML, ni lien, ni caractere de controle.
fn clean_text(field: &str, value: &str, len: RangeInclusive<usize>) -> Result<String, Problem> {
    let text = value.trim();
    if !len.contains(&text.chars().count()) {
        let (min, max) = (len.start(), len.end());
        return Err(Problem::bad_request(format!(
            "{field} : entre {min} et {max} caractères."
        )));
    }
    if text
        .chars()
        .any(|c| c.is_control() || is_invisible(c) || c == '<' || c == '>')
    {
        return Err(Problem::bad_request(format!(
            "{field} : texte simple uniquement, sans balise."
        )));
    }
    if contains_link(text) {
        return Err(Problem::bad_request(format!(
            "{field} : les liens ne sont pas acceptés."
        )));
    }
    Ok(text.to_owned())
}

fn museum_year(year: u16) -> Result<u16, Problem> {
    if MUSEUM_YEARS.contains(&year) {
        return Ok(year);
    }
    let (first, last) = (MUSEUM_YEARS.start(), MUSEUM_YEARS.end());
    Err(Problem::bad_request(format!(
        "Année : de {first} à {last}."
    )))
}

impl NewCell {
    fn into_cell(self, owner: &str, now_s: u64) -> Result<RamCell, Problem> {
        let ttl_s = self.ttl_s.unwrap_or(DEFAULT_TTL_S);
        if !TTL_S.contains(&ttl_s) {
            return Err(Problem::bad_request(
                "Durée de vie : entre 1 heure et 7 jours.",
            ));
        }
        Ok(RamCell {
            owner: owner.to_owned(),
            title: clean_text("Titre", &self.title, TITLE_LEN)?,
            year: museum_year(self.year)?,
            room: self.room,
            summary: clean_text("Description", &self.summary, SUMMARY_LEN)?,
            expires_at_s: now_s + ttl_s,
            reported_by: BTreeSet::new(),
        })
    }
}

fn ram_address(raw: &str) -> Result<Address, Problem> {
    let address = parse_address(raw)?;
    match address.zone() {
        Zone::Ram => Ok(address),
        Zone::Rom => Err(Problem::forbidden(format!(
            "La ROM est en lecture seule : la RAM commence à {}.",
            Address(RAM_START)
        ))),
    }
}

fn allocate(
    data: &mut Data,
    cell: RamCell,
    wanted: Option<Address>,
    user: &CurrentUser,
    now_s: u64,
) -> Result<Address, Problem> {
    data.sweep(now_s);
    if !user.admin && data.cells_of(&user.username) >= QUOTA {
        return Err(Problem::conflict(format!(
            "Vous occupez déjà {QUOTA} cases : libérez-en une avec FREE."
        )));
    }
    let address = match wanted {
        Some(address) if data.cells.contains_key(&address.0) => {
            return Err(Problem::conflict(format!(
                "La case {address} est déjà occupée."
            )));
        }
        Some(address) => address,
        None => (RAM_START..=u8::MAX)
            .find(|index| !data.cells.contains_key(index))
            .map(Address)
            .ok_or_else(|| Problem::conflict("La RAM est pleine. Revenez plus tard."))?,
    };
    data.cells.insert(address.0, cell);
    Ok(address)
}

/// MALLOC au nom de `user` : valide l'invention, l'alloue et renvoie la case creee.
pub async fn malloc_as(
    state: &AppState,
    user: &CurrentUser,
    new: NewCell,
) -> Result<CellDetail, Problem> {
    let wanted = new.address.as_deref().map(ram_address).transpose()?;
    let now = now_s();
    let cell = new.into_cell(&user.username, now)?;
    let shown = cell.clone();
    let address = state
        .store
        .update(|data| allocate(data, cell, wanted, user, now))
        .await?;
    tracing::info!(cell = %address, "allocated");
    Ok(ram_cell(address, &shown, Some(user), now))
}

/// MALLOC : POST /api/cells
pub async fn malloc(
    State(state): State<AppState>,
    user: CurrentUser,
    body: Result<Json<NewCell>, JsonRejection>,
) -> Result<(StatusCode, Json<CellDetail>), Problem> {
    let Json(new) = body?;
    let cell = malloc_as(&state, &user, new).await?;
    Ok((StatusCode::CREATED, Json(cell)))
}

/// Seul l'auteur de la case ou un moderateur peut la liberer ou la modifier.
fn check_owner(cell: &RamCell, user: &CurrentUser, action: &str) -> Result<(), Problem> {
    if cell.owner == user.username || user.admin {
        return Ok(());
    }
    Err(Problem::forbidden(format!(
        "Seul l'auteur de la case ou un modérateur peut la {action}."
    )))
}

fn owned_cell<'a>(
    data: &'a mut Data,
    address: Address,
    user: &CurrentUser,
    action: &str,
) -> Result<&'a mut RamCell, Problem> {
    let cell = data
        .cells
        .get_mut(&address.0)
        .ok_or_else(|| empty(address))?;
    check_owner(cell, user, action)?;
    Ok(cell)
}

/// FREE au nom de `user` ; renvoie l'adresse liberee.
pub async fn free_as(state: &AppState, user: &CurrentUser, raw: &str) -> Result<Address, Problem> {
    let address = ram_address(raw)?;
    state
        .store
        .update(|data| {
            owned_cell(data, address, user, "libérer")?;
            data.cells.remove(&address.0);
            Ok(())
        })
        .await?;
    tracing::info!(cell = %address, moderation = user.admin, "freed");
    Ok(address)
}

/// Ce que FREE libererait, sans rien toucher : memes verifications que free_as.
pub fn preview_free(
    state: &AppState,
    user: &CurrentUser,
    raw: &str,
) -> Result<CellDetail, Problem> {
    let address = ram_address(raw)?;
    let now = now_s();
    let data = state.store.read();
    let cell = data
        .cells
        .get(&address.0)
        .filter(|cell| cell.expires_at_s > now)
        .ok_or_else(|| empty(address))?;
    check_owner(cell, user, "libérer")?;
    Ok(ram_cell(address, cell, Some(user), now))
}

/// Modification au nom de `user` : memes regles de contenu que MALLOC.
pub async fn edit_as(
    state: &AppState,
    user: &CurrentUser,
    raw: &str,
    edit: CellEdit,
) -> Result<CellDetail, Problem> {
    let address = ram_address(raw)?;
    let title = edit
        .title
        .map(|t| clean_text("Titre", &t, TITLE_LEN))
        .transpose()?;
    let summary = edit
        .summary
        .map(|t| clean_text("Description", &t, SUMMARY_LEN))
        .transpose()?;
    let year = edit.year.map(museum_year).transpose()?;
    if title.is_none() && summary.is_none() && year.is_none() && edit.room.is_none() {
        return Err(Problem::bad_request(
            "Rien à modifier : indiquez au moins un champ.",
        ));
    }
    let now = now_s();
    let cell = state
        .store
        .update(|data| {
            data.sweep(now);
            let cell = owned_cell(data, address, user, "modifier")?;
            cell.title = title.unwrap_or_else(|| cell.title.clone());
            cell.summary = summary.unwrap_or_else(|| cell.summary.clone());
            cell.year = year.unwrap_or(cell.year);
            cell.room = edit.room.unwrap_or(cell.room);
            Ok(cell.clone())
        })
        .await?;
    tracing::info!(cell = %address, moderation = user.admin, "edited");
    Ok(ram_cell(address, &cell, Some(user), now))
}

/// FREE : DELETE /api/cells/{address}
pub async fn free(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(raw): Path<String>,
) -> Result<StatusCode, Problem> {
    free_as(&state, &user, &raw).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Signalement : POST /api/cells/{address}/reports. Un par compte ; masquee au-dela du seuil.
pub async fn report(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(raw): Path<String>,
) -> Result<StatusCode, Problem> {
    let address = ram_address(&raw)?;
    let hidden = state
        .store
        .update(|data| {
            let cell = data
                .cells
                .get_mut(&address.0)
                .ok_or_else(|| empty(address))?;
            if cell.owner == user.username {
                return Err(Problem::conflict(
                    "Vous ne pouvez pas signaler votre propre case.",
                ));
            }
            cell.reported_by.insert(user.username.clone());
            Ok(is_hidden(cell))
        })
        .await?;
    if hidden {
        tracing::warn!(cell = %address, "hidden after reports");
    }
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spots_links_but_not_ordinary_punctuation() {
        for text in [
            "voir exemple.com",
            "https://x",
            "WWW.site",
            "site.fr/page",
            "(lien.io)",
        ] {
            assert!(contains_link(text), "{text}");
        }
        for text in [
            "Prix Nobel 2012.",
            "Version 3.5 du moteur",
            "J.-C. et etc.",
            "fin. Debut",
        ] {
            assert!(!contains_link(text), "{text}");
        }
    }

    #[test]
    fn cleans_and_bounds_texts() {
        assert_eq!(
            clean_text("Titre", "  Le laser  ", TITLE_LEN).unwrap(),
            "Le laser"
        );
        for text in [
            "ab",
            "<b>gras</b>",
            "ligne\nsuivante",
            "cache\u{200B}",
            "voir a.com",
        ] {
            assert!(clean_text("Titre", text, TITLE_LEN).is_err(), "{text:?}");
        }
    }
}
