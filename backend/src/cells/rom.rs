use serde::Serialize;

/// Salle thematique du musee.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Room {
    Energy,
    Health,
    Space,
    Digital,
    Environment,
    Mobility,
    Society,
}

impl Room {
    pub const ALL: &'static [Self] = &[
        Self::Energy,
        Self::Health,
        Self::Space,
        Self::Digital,
        Self::Environment,
        Self::Mobility,
        Self::Society,
    ];
}

/// Reussite averee, ou « souvenir du futur ».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Era {
    Past,
    Future,
}

#[derive(Debug)]
pub struct RomEntry {
    pub title: &'static str,
    pub year: u16,
    pub room: Room,
    pub era: Era,
    pub summary: &'static str,
}

// Contenu provisoire : remplace par les 34 reussites redigees par le musee.
// L'adresse d'une entree est son index (0x00, 0x01...).
pub static ROM: &[RomEntry] = &[
    RomEntry {
        title: "Les ciseaux génétiques CRISPR-Cas9",
        year: 2012,
        room: Room::Health,
        era: Era::Past,
        summary: "Emmanuelle Charpentier et Jennifer Doudna décrivent un outil capable de couper l'ADN à un endroit précis. La médecine génétique change d'échelle.",
    },
    RomEntry {
        title: "Premières ondes gravitationnelles détectées",
        year: 2015,
        room: Room::Space,
        era: Era::Past,
        summary: "Les détecteurs LIGO captent la vibration de l'espace-temps née de la fusion de deux trous noirs, un siècle après la prédiction d'Einstein.",
    },
    RomEntry {
        title: "Le télescope spatial James Webb",
        year: 2021,
        room: Room::Space,
        era: Era::Past,
        summary: "Lancé le 25 décembre 2021, il observe l'univers en infrarouge et remonte jusqu'aux premières galaxies.",
    },
    RomEntry {
        title: "Un continent alimenté à 100 % par les renouvelables",
        year: 2041,
        room: Room::Energy,
        era: Era::Future,
        summary: "Souvenir du futur : solaire, éolien et stockage couvrent toute l'année la consommation électrique d'un continent entier.",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cells::address::RAM_START;

    #[test]
    fn rom_fits_below_ram() {
        assert!(ROM.len() <= usize::from(RAM_START));
    }

    #[test]
    fn rom_years_stay_in_the_museum_range() {
        for entry in ROM {
            assert!((2006..=2046).contains(&entry.year), "{}", entry.title);
        }
    }
}
