//! Ocziszczenije tjekstogo do normativnoga rusinskoga pisjma i rozbor anglijskogo
//! tolkovanija na korotkije varianty.

use ruthenian_orthography::to_latin_mixed;

/// Privodit ukrainskije, bjelorusskije, sjerbskije, bolgarskije i
/// starocjerkovnoslavjanskije kirilliczeskije bukvy k osnovnoj russkoj
/// kirillici, da `ruthenian_orthography::to_latin_mixed` nikogda nje tjerjajet
/// rozszirjenyh slavjanskih bukvov (`і`, `ї`, `є`, `ґ`, `ў`, `ѣ`, `ѫ`, `ѧ` i
/// drugih). Jatj `ѣ` dajet `е` (§2.6), nosovyje `ѫ` i `ѧ` dajut `у` i `я`.
fn normalize_extended_cyrillic(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 8);
    for ch in raw.chars() {
        if ('\u{0300}'..='\u{036F}').contains(&ch) {
            continue;
        }
        let lower = ch.to_lowercase().next().unwrap_or(ch);
        let mapped = match lower {
            'і' | 'ѵ' => Some("и"),
            'ї' => Some("йи"),
            'є' | 'ё' | 'ѣ' => Some("е"),
            'ґ' => Some("г"),
            'ў' => Some("в"),
            'ѫ' => Some("у"),
            'ѧ' => Some("я"),
            'ѳ' => Some("ф"),
            'ѕ' => Some("з"),
            'ћ' => Some("ч"),
            'ђ' | 'џ' => Some("дж"),
            'љ' => Some("ль"),
            'њ' => Some("нь"),
            'ј' => Some("й"),
            _ => None,
        };
        if let Some(rep) = mapped {
            if ch.is_uppercase() {
                let mut chars = rep.chars();
                if let Some(first) = chars.next() {
                    for u in first.to_uppercase() {
                        out.push(u);
                    }
                    out.push_str(chars.as_str());
                }
            } else {
                out.push_str(rep);
            }
        } else {
            out.push(ch);
        }
    }
    out
}

/// Skladyvajet nadstrocznuju ili slavjanskuju latinskuju bukvu (v malom rjegistri) v `ASCII`.
fn fold_diacritic(lower: char) -> Option<&'static str> {
    Some(match lower {
        'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ā' | 'ă' | 'ą' => "a",
        'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' => "e",
        'ě' => "je",
        'í' | 'ì' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' => "i",
        'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'ō' | 'ŏ' | 'ő' => "o",
        'ú' | 'ù' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => "u",
        'ý' | 'ÿ' => "y",
        'ć' | 'č' | 'ç' => "cz",
        'š' | 'ś' | 'ş' => "sz",
        'ž' | 'ź' | 'ż' => "zz",
        'ł' | 'ĺ' | 'ľ' => "l",
        'ń' | 'ň' | 'ñ' => "nj",
        'ř' | 'ŕ' => "r",
        'ť' | 'ţ' => "tj",
        'ď' | 'đ' => "dj",
        _ => return None,
    })
}

/// Ocziszczajet stroku, uzze pisanuju po-rusinski (ili v zapisi istoriczeskih
/// korjenjev), do czista normativnoga rusinskoga pisjma `ASCII`, bjez pravilov dlja
/// anglijskih digrafov (sohranjajet `cz`, `sz`, `zz`, `szcz`, `ja`, `je`, `jo`,
/// `ju`, `'`).
pub fn sanitize_ruthenian_ascii(raw: &str) -> String {
    let seed = if raw.chars().any(|c| ('\u{0400}'..='\u{052F}').contains(&c)) {
        to_latin_mixed(&normalize_extended_cyrillic(raw)).0
    } else {
        raw.to_owned()
    };
    let mut out = String::with_capacity(seed.len() + 4);
    for ch in seed.chars() {
        match ch {
            'Q' => out.push('K'),
            'W' => out.push('V'),
            'X' => out.push_str("Ks"),
            'q' => out.push('k'),
            'w' => out.push('v'),
            'x' => out.push_str("ks"),
            'A'..='Z'
            | 'a'..='z'
            | '0'..='9'
            | ' '
            | '.'
            | ','
            | ';'
            | ':'
            | '!'
            | '?'
            | '-'
            | '('
            | ')'
            | '['
            | ']'
            | '/'
            | '%'
            | '+'
            | '='
            | '*'
            | '<'
            | '>'
            | '\''
            | '·'
            | '→'
            | '—'
            | '–'
            | '…'
            | '§'
            | '≤'
            | '≥'
            | '×'
            | '≠'
            | '✓'
            | '\n' => out.push(ch),
            'ь' | 'ъ' | '’' | 'ʼ' => out.push('\''),
            'α' => out.push('a'),
            'β' => out.push('b'),
            '²' => out.push_str("^2"),
            _ => {
                let lower = ch.to_lowercase().next().unwrap_or(ch);
                if let Some(rep) = fold_diacritic(lower) {
                    if ch.is_uppercase() {
                        out.push_str(&capitalize_first(rep));
                    } else {
                        out.push_str(rep);
                    }
                }
            }
        }
    }
    out
}

/// Djelajet pjervuju bukvu vjelikoj.
fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => {
            let mut out = String::with_capacity(s.len());
            out.push(c.to_ascii_uppercase());
            out.push_str(chars.as_str());
            out
        }
        None => String::new(),
    }
}

/// Udaljajet iz tolkovanija vsje vstavki v skobkah.
fn strip_parentheticals(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0usize;
    for c in text.chars() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

/// Djelit anglijskoje tolkovanije na korotkije slovarnyje varianty (v malyh
/// bukvah; odino slovo ili dva slovi, toljko prostyje bukvy `ASCII`). Varianty,
/// pohozzije na prjedlozzenije, i formy s ciframi, djefisami ili bukvami nje iz
/// `ASCII` otbrasyvajet: zamjena slovo za slovom nje dajet vjernogo
/// pjerjevodogo.
pub fn gloss_alternatives(gloss: &str) -> Vec<String> {
    let stripped = strip_parentheticals(gloss);
    let mut out = Vec::new();
    for alt in stripped.split([',', ';', '/']) {
        let alt = alt.trim().trim_end_matches(['.', '!', '?', ':']);
        let mut words: Vec<&str> = alt.split_whitespace().collect();
        // "a surname", "a village", "an abbreviation": an indefinite article marks
        // a category label, not an equivalent, so the alternative is skipped.
        if words
            .first()
            .is_some_and(|w| matches!(w.to_ascii_lowercase().as_str(), "a" | "an"))
        {
            continue;
        }
        while words
            .first()
            .is_some_and(|w| matches!(w.to_ascii_lowercase().as_str(), "to" | "the"))
        {
            words.remove(0);
        }
        if words.is_empty() || words.len() > 2 {
            continue;
        }
        if !words
            .iter()
            .all(|w| w.len() >= 2 && w.chars().all(|c| c.is_ascii_alphabetic()))
        {
            continue;
        }
        let joined = words.join(" ").to_ascii_lowercase();
        if !out.contains(&joined) {
            out.push(joined);
        }
    }
    out
}
