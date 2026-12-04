// Mise en page d'un terminal de 80 colonnes : regles, colonnes, retour a la ligne, dump hexa.
// Les largeurs se comptent en caracteres (les accents tiennent une colonne).

pub const WIDTH: usize = 80;
const BYTES_PER_LINE: usize = 16;
const ELLIPSIS: char = '…';

pub fn rule(fill: char) -> String {
    fill.to_string().repeat(WIDTH)
}

/// Titre de section : « -- Titre ------... » sur toute la largeur.
pub fn section(title: &str) -> String {
    let head = format!("-- {title} ");
    let rest = WIDTH.saturating_sub(head.chars().count());
    format!("{head}{}", "-".repeat(rest))
}

/// Coupe au besoin avec « … » pour tenir dans `width` colonnes.
pub fn fit(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        return text.to_owned();
    }
    let kept: String = text.chars().take(width.saturating_sub(1)).collect();
    format!("{}{ELLIPSIS}", kept.trim_end())
}

/// `left` colle a gauche, `right` colle a droite, sur une ligne de WIDTH colonnes.
pub fn spread(left: &str, right: &str) -> String {
    let used = left.chars().count() + right.chars().count();
    let gap = WIDTH.saturating_sub(used).max(1);
    format!("{left}{}{right}", " ".repeat(gap))
}

/// Retour a la ligne par mots ; un mot plus long que la ligne est coupe.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let needed = line.chars().count() + usize::from(!line.is_empty()) + word.chars().count();
        if !line.is_empty() && needed > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
        while line.chars().count() > width {
            let head: String = line.chars().take(width).collect();
            line = line.chars().skip(width).collect();
            lines.push(head);
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// Dump facon `hexdump -C` : adresse de la case, decalage, 16 octets en hexa, puis en ASCII.
pub fn hexdump(cell: &str, bytes: &[u8]) -> Vec<String> {
    bytes
        .chunks(BYTES_PER_LINE)
        .enumerate()
        .map(|(index, chunk)| {
            let hex: Vec<String> = chunk.iter().map(|byte| format!("{byte:02X}")).collect();
            let ascii: String = chunk
                .iter()
                .map(|&byte| {
                    if byte.is_ascii_graphic() || byte == b' ' {
                        char::from(byte)
                    } else {
                        '.'
                    }
                })
                .collect();
            let offset = index * BYTES_PER_LINE;
            let hex_width = BYTES_PER_LINE * 3 - 1;
            format!(
                "{cell}:{offset:04X}  {:<hex_width$}  |{ascii}|",
                hex.join(" ")
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn width_of(line: &str) -> usize {
        line.chars().count()
    }

    #[test]
    fn rules_and_sections_span_the_terminal() {
        assert_eq!(width_of(&rule('=')), WIDTH);
        assert_eq!(width_of(&section("Dump mémoire")), WIDTH);
        assert!(section("Dump mémoire").starts_with("-- Dump mémoire --"));
    }

    #[test]
    fn spread_pins_text_to_both_edges() {
        let line = spread("MemoRAMa", "0x1F");
        assert_eq!(width_of(&line), WIDTH);
        assert!(line.starts_with("MemoRAMa ") && line.ends_with(" 0x1F"));
    }

    #[test]
    fn fit_truncates_with_an_ellipsis() {
        assert_eq!(fit("Énergie", 10), "Énergie");
        assert_eq!(fit("Le télescope spatial", 10), "Le télesc…");
        assert_eq!(width_of(&fit(&"é".repeat(100), 30)), 30);
    }

    #[test]
    fn wrap_keeps_words_and_width() {
        let text =
            "Un écran sensible au doigt remplace le clavier : l'ordinateur tient dans la poche.";
        let lines = wrap(text, 30);
        assert!(lines.iter().all(|line| width_of(line) <= 30), "{lines:?}");
        assert_eq!(lines.join(" "), text);
        assert_eq!(
            wrap(&"x".repeat(25), 10),
            ["x".repeat(10), "x".repeat(10), "x".repeat(5)]
        );
        assert!(wrap("   ", 10).is_empty());
    }

    #[test]
    fn hexdump_shows_bytes_and_printable_ascii() {
        let lines = hexdump("0x1F", "Énergie: 100 %, solaire!".as_bytes());
        assert_eq!(lines.len(), 2);
        assert_eq!(
            lines[0],
            "0x1F:0000  C3 89 6E 65 72 67 69 65 3A 20 31 30 30 20 25 2C  |..nergie: 100 %,|"
        );
        assert!(lines[1].starts_with("0x1F:0010  20 73 6F"));
        assert!(lines[1].ends_with("  | solaire!|"));
        assert!(lines.iter().all(|line| width_of(line) <= WIDTH));
    }
}
