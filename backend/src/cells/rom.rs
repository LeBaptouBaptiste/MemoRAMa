use std::ops::RangeInclusive;

use rmcp::schemars::{self, JsonSchema};
use serde::{Deserialize, Serialize};

/// Annees couvertes par le musee.
pub const MUSEUM_YEARS: RangeInclusive<u16> = 2006..=2046;
/// Annee du musee : avant, des reussites averees ; apres, des souvenirs du futur.
pub const MUSEUM_YEAR: u16 = 2026;

/// Salle thematique du musee.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Era {
    Past,
    Future,
}

impl Era {
    pub fn of(year: u16) -> Self {
        if year > MUSEUM_YEAR {
            Self::Future
        } else {
            Self::Past
        }
    }
}

#[derive(Debug)]
pub struct RomEntry {
    pub title: &'static str,
    pub year: u16,
    pub room: Room,
    pub era: Era,
    pub summary: &'static str,
}

const fn entry(
    year: u16,
    room: Room,
    era: Era,
    title: &'static str,
    summary: &'static str,
) -> RomEntry {
    RomEntry {
        title,
        year,
        room,
        era,
        summary,
    }
}

// Collection permanente, dans l'ordre chronologique : l'adresse d'une entree est son index
// (0x00, 0x01...), si bien que se promener dans la ROM revient a remonter le temps.
pub static ROM: &[RomEntry] = &[
    entry(
        2006,
        Room::Health,
        Era::Past,
        "Des cellules adultes redeviennent souches",
        "Shinya Yamanaka reprogramme des cellules de peau en cellules souches capables de tout devenir, avec seulement quatre gènes. Prix Nobel 2012.",
    ),
    entry(
        2007,
        Room::Digital,
        Era::Past,
        "Le smartphone à écran tactile",
        "Un écran sensible au doigt remplace le clavier : l'ordinateur tient dans la poche, et Internet suit partout.",
    ),
    entry(
        2007,
        Room::Society,
        Era::Past,
        "Envoyer de l'argent par SMS",
        "Au Kenya, M-Pesa permet de payer et d'épargner avec un simple téléphone. Des millions de personnes sans compte bancaire entrent dans l'économie.",
    ),
    entry(
        2010,
        Room::Mobility,
        Era::Past,
        "La voiture électrique de grande série",
        "Les premières voitures électriques produites par centaines de milliers arrivent chez les concessionnaires : rouler sans pot d'échappement devient ordinaire.",
    ),
    entry(
        2012,
        Room::Health,
        Era::Past,
        "Les ciseaux génétiques CRISPR-Cas9",
        "Emmanuelle Charpentier et Jennifer Doudna décrivent un outil capable de couper l'ADN à un endroit précis. La médecine génétique change d'échelle.",
    ),
    entry(
        2012,
        Room::Digital,
        Era::Past,
        "Les machines apprennent à voir",
        "Un réseau de neurones profond écrase le concours de reconnaissance d'images ImageNet. L'apprentissage profond lance la vague de l'IA moderne.",
    ),
    entry(
        2012,
        Room::Society,
        Era::Past,
        "Les cours en ligne ouverts à tous",
        "Les grandes universités publient leurs cours gratuitement sur Internet. Des millions d'élèves suivent les meilleurs professeurs depuis chez eux.",
    ),
    entry(
        2013,
        Room::Health,
        Era::Past,
        "L'hépatite C devient guérissable",
        "Une nouvelle génération d'antiviraux guérit plus de neuf malades sur dix en quelques semaines de comprimés.",
    ),
    entry(
        2015,
        Room::Space,
        Era::Past,
        "Premières ondes gravitationnelles détectées",
        "Les détecteurs LIGO captent la vibration de l'espace-temps née de la fusion de deux trous noirs, un siècle après la prédiction d'Einstein.",
    ),
    entry(
        2015,
        Room::Environment,
        Era::Past,
        "L'accord de Paris sur le climat",
        "Près de deux cents pays s'engagent ensemble à contenir le réchauffement nettement sous 2 °C. Une première à l'échelle de la planète.",
    ),
    entry(
        2017,
        Room::Energy,
        Era::Past,
        "La batterie géante qui stabilise le réseau",
        "En Australie-Méridionale, une batterie de 100 mégawatts construite en cent jours prouve que le stockage peut soutenir tout un réseau électrique.",
    ),
    entry(
        2018,
        Room::Mobility,
        Era::Past,
        "Le premier train à hydrogène",
        "En Allemagne, un train de voyageurs roule à l'hydrogène en service commercial. Il ne rejette que de la vapeur d'eau.",
    ),
    entry(
        2019,
        Room::Space,
        Era::Past,
        "La première image d'un trou noir",
        "Huit radiotélescopes reliés en un œil grand comme la Terre photographient l'ombre du trou noir de la galaxie M87.",
    ),
    entry(
        2020,
        Room::Health,
        Era::Past,
        "Les vaccins à ARN messager",
        "Mis au point en moins d'un an, ils protègent des milliards de personnes contre la Covid-19. Katalin Karikó et Drew Weissman reçoivent le prix Nobel 2023.",
    ),
    entry(
        2020,
        Room::Energy,
        Era::Past,
        "Le solaire, électricité la moins chère de l'histoire",
        "L'Agence internationale de l'énergie le constate : dans les régions bien ensoleillées, aucune centrale ne produit moins cher qu'un panneau photovoltaïque.",
    ),
    entry(
        2020,
        Room::Digital,
        Era::Past,
        "AlphaFold prédit la forme des protéines",
        "Une IA résout un problème vieux de cinquante ans : déduire la forme 3D d'une protéine de sa séquence. Prix Nobel de chimie 2024.",
    ),
    entry(
        2021,
        Room::Space,
        Era::Past,
        "Le télescope spatial James Webb",
        "Lancé le 25 décembre 2021, il observe l'univers en infrarouge et remonte jusqu'aux premières galaxies.",
    ),
    entry(
        2021,
        Room::Mobility,
        Era::Past,
        "Un hélicoptère vole sur Mars",
        "Ingenuity réussit le premier vol motorisé sur une autre planète, dans une atmosphère cent fois plus légère que la nôtre.",
    ),
    entry(
        2021,
        Room::Health,
        Era::Past,
        "Le premier vaccin contre le paludisme",
        "L'Organisation mondiale de la santé recommande pour la première fois un vaccin contre une maladie parasitaire qui tue surtout des enfants.",
    ),
    entry(
        2022,
        Room::Energy,
        Era::Past,
        "L'ignition de la fusion nucléaire",
        "Au laboratoire national de Livermore, une réaction de fusion produit plus d'énergie que les lasers n'en ont apporté. Le Soleil en laboratoire, pour quelques milliardièmes de seconde.",
    ),
    entry(
        2022,
        Room::Space,
        Era::Past,
        "On dévie un astéroïde",
        "La sonde DART percute Dimorphos et raccourcit son orbite de 32 minutes : l'humanité sait désormais pousser un caillou menaçant.",
    ),
    entry(
        2023,
        Room::Environment,
        Era::Past,
        "Le traité sur la haute mer",
        "Les Nations unies adoptent le premier traité qui protège la vie marine dans les eaux internationales, près des deux tiers de l'océan.",
    ),
    entry(
        2028,
        Room::Society,
        Era::Future,
        "Internet pour tous",
        "La dernière région sans connexion est raccordée. Chaque école de la planète a désormais accès au savoir en ligne.",
    ),
    entry(
        2029,
        Room::Health,
        Era::Future,
        "Un vaccin contre le VIH",
        "Après quarante ans de recherche, un vaccin protège durablement contre le virus du sida.",
    ),
    entry(
        2030,
        Room::Environment,
        Era::Future,
        "Un tiers des océans protégé",
        "L'objectif « 30 x 30 » est tenu : 30 % des mers sont devenues des réserves, et les poissons reviennent.",
    ),
    entry(
        2031,
        Room::Mobility,
        Era::Future,
        "Le premier vol commercial sans émission",
        "Un avion régional électrique relie deux villes avec des passagers payants, dans le silence de ses hélices.",
    ),
    entry(
        2033,
        Room::Digital,
        Era::Future,
        "L'ordinateur quantique qui corrige ses erreurs",
        "Une machine quantique tient ses calculs assez longtemps pour simuler de nouvelles molécules, hors de portée des supercalculateurs.",
    ),
    entry(
        2034,
        Room::Energy,
        Era::Future,
        "Des batteries recyclées à 95 %",
        "Lithium, nickel et cobalt sont récupérés presque entièrement. Les vieilles batteries deviennent la première mine du continent.",
    ),
    entry(
        2036,
        Room::Society,
        Era::Future,
        "La traduction instantanée universelle",
        "Une oreillette traduit les conversations en direct dans plus de mille langues, y compris les moins parlées.",
    ),
    entry(
        2037,
        Room::Space,
        Era::Future,
        "Les premiers pas humains sur Mars",
        "Après sept mois de voyage, un équipage international pose le pied sur la planète rouge.",
    ),
    entry(
        2038,
        Room::Environment,
        Era::Future,
        "L'acier sans charbon",
        "Les grandes aciéries réduisent le minerai à l'hydrogène vert. L'industrie la plus émettrice divise ses rejets par dix.",
    ),
    entry(
        2040,
        Room::Health,
        Era::Future,
        "Le paludisme éradiqué",
        "Plus aucun cas n'est recensé. Après la variole, c'est la deuxième grande maladie humaine rayée de la carte.",
    ),
    entry(
        2041,
        Room::Energy,
        Era::Future,
        "Un continent alimenté à 100 % par les renouvelables",
        "Solaire, éolien et stockage couvrent toute l'année la consommation électrique d'un continent entier.",
    ),
    entry(
        2044,
        Room::Energy,
        Era::Future,
        "La fusion raccordée au réseau",
        "La première centrale à fusion livre son électricité en continu, sans déchet à vie longue.",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cells::address::RAM_START;

    const ROM_SIZE: usize = 34;

    #[test]
    fn rom_holds_the_whole_collection_below_ram() {
        assert_eq!(ROM.len(), ROM_SIZE);
        assert!(ROM.len() <= usize::from(RAM_START));
    }

    #[test]
    fn rom_years_stay_in_the_museum_range() {
        for entry in ROM {
            assert!(MUSEUM_YEARS.contains(&entry.year), "{}", entry.title);
        }
    }

    #[test]
    fn rom_is_chronological() {
        assert!(ROM.windows(2).all(|pair| pair[0].year <= pair[1].year));
    }

    #[test]
    fn era_matches_the_year() {
        for entry in ROM {
            assert_eq!(entry.era, Era::of(entry.year), "{}", entry.title);
        }
    }

    #[test]
    fn every_room_has_exhibits() {
        for room in Room::ALL {
            assert!(ROM.iter().any(|entry| entry.room == *room), "{room:?}");
        }
    }

    #[test]
    fn texts_hold_neither_html_nor_links() {
        for entry in ROM {
            for text in [entry.title, entry.summary] {
                assert!(!text.contains(['<', '>']), "{text}");
                assert!(!text.contains("http") && !text.contains("www."), "{text}");
            }
        }
    }
}
