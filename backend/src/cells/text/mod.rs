// Mode terminal (defi « curl-moi ça ») : `curl site/0x1F` renvoie la case en texte de 80 colonnes,
// `curl site/` le sommaire. Un navigateur recoit toujours le front.
mod layout;

use axum::{
    extract::State,
    http::{HeaderMap, StatusCode, Uri, header},
    response::{IntoResponse, Response},
};

use super::{
    CellDetail, CellSummary,
    address::{Address, Zone},
    all_cells,
    rom::{Era, MUSEUM_YEAR, Room},
};
use crate::{
    state::{AppState, now_s},
    static_files,
};
use layout::{WIDTH, fit, hexdump, rule, section, spread, wrap};

const TERMINAL_AGENTS: [&str; 3] = ["curl/", "wget/", "httpie/"];
const TEXT_PLAIN: &str = "text/plain; charset=utf-8";
const SITE_PLACEHOLDER: &str = "<site>";
const MAX_HOST_LEN: usize = 253;
/// Une ligne de zeros : ce que contient une case vide.
const EMPTY_BYTES: [u8; 16] = [0; 16];

fn header_str(headers: &HeaderMap, name: header::HeaderName) -> &str {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
}

fn wants_text(headers: &HeaderMap) -> bool {
    let agent = header_str(headers, header::USER_AGENT).to_ascii_lowercase();
    let accept = header_str(headers, header::ACCEPT);
    TERMINAL_AGENTS
        .iter()
        .any(|prefix| agent.starts_with(prefix))
        || (accept.contains("text/plain") && !accept.contains("text/html"))
}

/// Nom du site pour les commandes suggerees ; l'en-tete Host n'est repris que s'il est sain.
fn site(headers: &HeaderMap) -> &str {
    let host = header_str(headers, header::HOST);
    let sane = !host.is_empty()
        && host.len() <= MAX_HOST_LEN
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':'));
    if sane { host } else { SITE_PLACEHOLDER }
}

impl Room {
    fn label(self) -> &'static str {
        match self {
            Self::Energy => "Énergie",
            Self::Health => "Santé",
            Self::Space => "Espace",
            Self::Digital => "Numérique",
            Self::Environment => "Environnement",
            Self::Mobility => "Mobilité",
            Self::Society => "Société",
        }
    }
}

fn era_label(era: Era) -> &'static str {
    match era {
        Era::Past => "Réussite avérée",
        Era::Future => "Souvenir du futur",
    }
}

fn zone_label(zone: Zone) -> &'static str {
    match zone {
        Zone::Rom => "ROM, collection permanente",
        Zone::Ram => "RAM, exposition temporaire",
    }
}

/// « il y a 14 ans », « dans 5 ans », « cette année », par rapport a l'annee du musee.
fn time_from_museum(year: u16) -> String {
    let delta = i32::from(year) - i32::from(MUSEUM_YEAR);
    let count = delta.unsigned_abs();
    let unit = if count > 1 { "ans" } else { "an" };
    match delta {
        0 => "cette année".to_owned(),
        d if d < 0 => format!("il y a {count} {unit}"),
        _ => format!("dans {count} {unit}"),
    }
}

fn finish(lines: Vec<String>) -> String {
    let mut text = lines.join("\n");
    text.push('\n');
    text
}

fn card(cells: &[CellDetail], index: usize, site: &str) -> String {
    let detail = &cells[index];
    let cell = &detail.cell;
    let previous = &cells[(index + cells.len() - 1) % cells.len()].cell.address;
    let next = &cells[(index + 1) % cells.len()].cell.address;
    let facts = format!(
        "{}, {}  |  {}  |  {}",
        cell.year,
        time_from_museum(cell.year),
        cell.room.label(),
        era_label(cell.era)
    );

    let mut lines = vec![
        spread(
            "MemoRAMa",
            &format!("{}  {}", cell.address, zone_label(cell.zone)),
        ),
        rule('='),
        String::new(),
    ];
    lines.extend(wrap(&cell.title, WIDTH));
    lines.push(fit(&facts, WIDTH));
    lines.push(String::new());
    lines.extend(wrap(&detail.summary, WIDTH));
    lines.push(String::new());
    lines.push(section("Dump mémoire"));
    lines.extend(hexdump(
        &cell.address.to_string(),
        detail.summary.as_bytes(),
    ));
    lines.push(rule('='));
    lines.push(fit(
        &format!("Précédente : curl {site}/{previous}    Suivante : curl {site}/{next}"),
        WIDTH,
    ));
    lines.push(fit(&format!("Sommaire : curl {site}/"), WIDTH));
    finish(lines)
}

fn empty_card(address: Address, site: &str) -> String {
    let story = match address.zone() {
        Zone::Rom => "Case de ROM vide : le musée n'y a encore rien gravé.".to_owned(),
        Zone::Ram => format!(
            "Personne n'a encore rien rangé ici. Ouvrez {site}/{address} dans un navigateur, \
             connectez-vous et tapez MALLOC pour y ranger votre invention."
        ),
    };
    let mut lines = vec![
        spread("MemoRAMa", &format!("{address}  case libre")),
        rule('='),
        String::new(),
    ];
    lines.extend(wrap(&story, WIDTH));
    lines.push(String::new());
    lines.push(section("Dump mémoire"));
    lines.extend(hexdump(&address.to_string(), &EMPTY_BYTES));
    lines.push(rule('='));
    lines.push(fit(&format!("Sommaire : curl {site}/"), WIDTH));
    finish(lines)
}

fn index_row(cell: &CellSummary) -> String {
    let start = format!(
        "{:<6}  {:<5}  {:<13}  ",
        // Display d'Address ignore la largeur : on passe par la chaine
        cell.address.to_string(),
        cell.year,
        cell.room.label()
    );
    let room_for_title = WIDTH - start.chars().count();
    format!("{start}{}", fit(&cell.title, room_for_title))
}

fn index(cells: &[CellDetail], site: &str) -> String {
    let mut lines = vec![
        spread("MemoRAMa", "musée des réussites humaines, 2006-2046"),
        rule('='),
        format!("{:<6}  {:<5}  {:<13}  Invention", "Case", "Année", "Salle"),
    ];
    lines.extend(cells.iter().map(|detail| index_row(&detail.cell)));
    lines.push(rule('='));
    lines.push(fit(&format!("Ouvrir une case : curl {site}/0x1F"), WIDTH));
    finish(lines)
}

fn text(status: StatusCode, body: String) -> Response {
    let headers = [
        (header::CONTENT_TYPE, TEXT_PLAIN),
        (header::VARY, "User-Agent, Accept"),
    ];
    (status, headers, body).into_response()
}

/// Hors API : la version texte pour un terminal, sinon le front.
pub async fn page(State(state): State<AppState>, headers: HeaderMap, uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let address = Address::parse(path);
    if !wants_text(&headers) || (!path.is_empty() && address.is_none()) {
        return static_files::serve(uri, headers).await;
    }
    let site = site(&headers);
    let cells = all_cells(&state.store.read(), None, now_s());
    let Some(address) = address else {
        return text(StatusCode::OK, index(&cells, site));
    };
    match cells
        .iter()
        .position(|detail| detail.cell.address == address)
    {
        Some(position) => text(StatusCode::OK, card(&cells, position, site)),
        None => text(StatusCode::NOT_FOUND, empty_card(address, site)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    fn headers(pairs: &[(header::HeaderName, &'static str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in pairs {
            map.insert(name.clone(), HeaderValue::from_static(value));
        }
        map
    }

    #[test]
    fn recognises_terminals_but_not_browsers() {
        assert!(wants_text(&headers(&[(header::USER_AGENT, "curl/8.11.1")])));
        assert!(wants_text(&headers(&[(header::USER_AGENT, "Wget/1.25")])));
        assert!(wants_text(&headers(&[(header::ACCEPT, "text/plain")])));
        let browser = headers(&[
            (header::USER_AGENT, "Mozilla/5.0 (X11; Linux x86_64)"),
            (header::ACCEPT, "text/html,text/plain;q=0.9"),
        ]);
        assert!(!wants_text(&browser));
    }

    #[test]
    fn repeats_only_a_sane_host() {
        assert_eq!(
            site(&headers(&[(header::HOST, "memorama.example:8080")])),
            "memorama.example:8080"
        );
        assert_eq!(
            site(&headers(&[(header::HOST, "evil.example/<script>")])),
            SITE_PLACEHOLDER
        );
        assert_eq!(site(&HeaderMap::new()), SITE_PLACEHOLDER);
    }

    #[test]
    fn speaks_of_time_relative_to_the_museum() {
        assert_eq!(time_from_museum(2012), "il y a 14 ans");
        assert_eq!(time_from_museum(2025), "il y a 1 an");
        assert_eq!(time_from_museum(MUSEUM_YEAR), "cette année");
        assert_eq!(time_from_museum(2041), "dans 15 ans");
    }
}
