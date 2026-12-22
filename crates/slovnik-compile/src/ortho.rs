//! Normalization, cross-Slavic orthographic fallback conversion, cognate-aligned
//! yat/palatalization/nasal recovery, and guaranteed valid Ruthenian ASCII sanitization.

use std::collections::BTreeMap;

use ruthenian_orthography::to_latin_mixed;
use slovnik_phonology::{be_to_ruthenian, is_valid_ruthenian_ascii, uk_to_ruthenian};

use crate::model::Provenance;
use crate::raw::GrammaticalHints;

/// Kljucz bjez udarjenija. V bjelorusskom pismji jo nje jest je:
/// Znaki jo i je razliczajut slova.
pub fn normalize_lookup_key(lang: &str, word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    for ch in word.trim().chars() {
        if lang == "be" && ch == '\u{308}' && out.ends_with('е') {
            out.pop();
            out.push('ё');
            continue;
        }
        // Strip combining diacritical stress/length marks (especially U+0301 in English translations!).
        if matches!(
            ch as u32,
            0x0300 | 0x0301 | 0x0302 | 0x0304 | 0x0306 | 0x0308 | 0x030F | 0x0311
        ) {
            continue;
        }
        let mapped = match ch {
            'ё' | 'Ё' if lang != "be" => 'е',
            'ґ' | 'Ґ' => 'г',
            '’' | '\u{02BC}' => '\'',
            other => {
                for lc in other.to_lowercase() {
                    out.push(lc);
                }
                continue;
            }
        };
        out.push(mapped);
    }
    if matches!(lang, "la" | "grc" | "sa") {
        strip_classical_macrons(&out)
    } else {
        out
    }
}

/// Strip Latin/Greek/Sanskrit length & accent marks for dictionary key lookups.
pub fn strip_classical_macrons(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.trim().chars() {
        if matches!(c as u32, 0x0300..=0x036F) {
            continue;
        }
        let mapped = match c {
            'ā' | 'ă' | 'á' | 'à' | 'â' | 'ä' | 'ą' => 'a',
            'ē' | 'ĕ' | 'é' | 'è' | 'ê' | 'ë' | 'ę' => 'e',
            'ī' | 'ĭ' | 'í' | 'ì' | 'î' | 'ï' => 'i',
            'ō' | 'ŏ' | 'ó' | 'ò' | 'ô' | 'ö' => 'o',
            'ū' | 'ŭ' | 'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ȳ' | 'ý' => 'y',
            'ᾰ' | 'ᾱ' | 'α' | 'ά' | 'ἀ' | 'ἁ' | 'ἂ' | 'ἃ' | 'ἄ' | 'ἅ' | 'ἆ' | 'ἇ' | 'ὰ' | 'ᾶ'
            | 'ᾳ' => 'α',
            'ε' | 'έ' | 'ἐ' | 'ἑ' | 'ἒ' | 'ἓ' | 'ἔ' | 'ἕ' | 'ὲ' => 'ε',
            'η' | 'ή' | 'ἠ' | 'ἡ' | 'ἢ' | 'ἣ' | 'ἤ' | 'ἥ' | 'ἦ' | 'ἧ' | 'ὴ' | 'ῆ' | 'ῃ' => {
                'η'
            }
            'ῐ' | 'ῑ' | 'ι' | 'ί' | 'ἰ' | 'ἱ' | 'ἲ' | 'ἳ' | 'ἴ' | 'ἵ' | 'ἶ' | 'ἷ' | 'ὶ' | 'ῖ'
            | 'ϊ' => 'ι',
            'ο' | 'ό' | 'ὀ' | 'ὁ' | 'ὂ' | 'ὃ' | 'ὄ' | 'ὅ' | 'ὸ' => 'ο',
            'ῠ' | 'ῡ' | 'υ' | 'ύ' | 'ὐ' | 'ὑ' | 'ὒ' | 'ὓ' | 'ὔ' | 'ὕ' | 'ὖ' | 'ὗ' | 'ὺ' | 'ῦ'
            | 'ϋ' => 'υ',
            'ω' | 'ώ' | 'ὠ' | 'ὡ' | 'ὢ' | 'ὣ' | 'ὤ' | 'ὥ' | 'ὦ' | 'ὧ' | 'ὼ' | 'ῶ' | 'ῳ' => {
                'ω'
            }
            'ῥ' | 'ῤ' => 'ρ',
            other => other,
        };
        out.push(mapped);
    }
    out
}

/// §2.1: `cz`, `sz`, `zz` and `szcz` never take `j` before a vowel
/// (`objeczjestvo` → `objeczestvo`, `andzzjelski` → `andzzelski`).
fn drop_j_after_hushing(word: &str) -> String {
    let chars: Vec<char> = word.chars().collect();
    let mut out = String::with_capacity(word.len());
    for (i, &c) in chars.iter().enumerate() {
        let before_vowel = chars
            .get(i + 1)
            .is_some_and(|n| "aeiouy".contains(n.to_ascii_lowercase()));
        let lower = out.to_ascii_lowercase();
        let after_hushing = ["cz", "sz", "zz"].iter().any(|h| lower.ends_with(h));
        if c.eq_ignore_ascii_case(&'j') && before_vowel && after_hushing {
            continue;
        }
        out.push(c);
    }
    out
}

/// Sanitize ANY candidate string into valid non-empty Ruthenian ASCII (§2.1:
/// `a`–`z` excluding `q`, `w`, `x`, plus `'`, `-`, and spaces).
pub fn sanitize_to_ruthenian_ascii(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 8);
    let mut last_was_space = false;

    for ch in raw.trim().chars() {
        if ch.is_ascii_alphabetic() {
            let lower = ch.to_ascii_lowercase();
            match lower {
                'q' => out.push('k'),
                'w' => out.push('v'),
                'x' => out.push_str("ks"),
                c => out.push(c),
            }
            last_was_space = false;
            continue;
        }
        match ch {
            '\'' | '’' | '\u{02BC}' => {
                if !out.is_empty() && !out.ends_with('\'') {
                    out.push('\'');
                }
                last_was_space = false;
            }
            '-' | '–' | '—' => {
                if !out.is_empty() && !out.ends_with('-') && !out.ends_with(' ') {
                    out.push('-');
                }
                last_was_space = false;
            }
            ' ' | '\t' | '\n' | '_' | '/' => {
                if !out.is_empty() && !last_was_space {
                    out.push(' ');
                    last_was_space = true;
                }
            }
            '0'..='9' => {}
            _ => {
                let lower = ch.to_lowercase().next().unwrap_or(ch);
                let rep = match lower {
                    'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ā' | 'ă' => Some("a"),
                    'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'æ' | 'œ' => Some("e"),
                    'í' | 'ì' | 'î' | 'ï' | 'ī' | 'ĭ' => Some("i"),
                    'ě' => Some("je"),
                    'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'ō' | 'ŏ' => Some("o"),
                    'ú' | 'ù' | 'û' | 'ü' | 'ū' | 'ŭ' | 'ů' | 'ą' => Some("u"),
                    'ý' | 'ÿ' | 'ȳ' => Some("y"),
                    'ß' => Some("ss"),
                    'ç' | 'ć' | 'č' => Some("cz"),
                    'š' | 'ś' | 'ş' => Some("sz"),
                    'ž' | 'ź' | 'ż' => Some("zz"),
                    'ñ' | 'ń' | 'ň' => Some("nj"),
                    'ł' => Some("l"),
                    'ř' => Some("rj"),
                    'ť' => Some("tj"),
                    'ď' => Some("dj"),
                    'đ' => Some("dzz"),
                    'ę' => Some("ja"),
                    'þ' | 'ð' => Some("t"),
                    _ => None,
                };
                if let Some(s) = rep {
                    out.push_str(s);
                    last_was_space = false;
                }
            }
        }
    }

    let cleaned = drop_j_after_hushing(out.trim().trim_matches('-').trim_matches('\''));
    if cleaned.chars().any(|c| c.is_ascii_alphabetic()) && is_valid_ruthenian_ascii(&cleaned) {
        return cleaned;
    }

    // Deterministic non-empty fallback for purely numeric/symbolic Wiktionary entries
    // (e.g. "1984", "C++", "π", "№") so 100% superset totality NEVER drops a record.
    let mut sym = String::from("znak-");
    for ch in raw.chars().take(12) {
        match ch {
            '0' => sym.push_str("nul"),
            '1' => sym.push_str("odin"),
            '2' => sym.push_str("dva"),
            '3' => sym.push_str("tri"),
            '4' => sym.push_str("czet"),
            '5' => sym.push_str("pjat"),
            '6' => sym.push_str("szest"),
            '7' => sym.push_str("sem"),
            '8' => sym.push_str("osm"),
            '9' => sym.push_str("dev"),
            '+' => sym.push_str("pljus"),
            '#' => sym.push_str("kriz"),
            '%' => sym.push_str("proc"),
            '&' => sym.push('i'),
            c => {
                // Encode Unicode scalar deterministically in base-20 letters (no q/w/x).
                let alphabet = b"abcdefghijklnoprstuv";
                let mut code = c as u32;
                for _ in 0..3 {
                    let idx = (code % 20) as usize;
                    if let Some(&b) = alphabet.get(idx) {
                        sym.push(b as char);
                    }
                    code /= 20;
                }
            }
        }
    }
    sym
}

/// Apply §2.1 & §3.2–§3.7 citation-form normalization to a noun
/// using gender and animacy evidence from Wiktionary:
/// 1. Masculine hushing nouns (`czj`, `szj`, `zzj`, `szczj`): strip word-final `-j`
///    (`muzzj` → `muzz`, `nozzj` → `nozz`, `meczj` → `mecz`, `kljuczj` → `kljucz`, `borszczj` → `borszcz`).
/// 2. Feminine Declension III consonant/soft i-stems: ensure trailing `'` citation mark
///    (`noczj` → `noczj'`, `myszj` → `myszj'`, `kostj` → `kostj'`).
/// 3. Animate nouns: capitalize the first ASCII letter (`drug` → `Drug`, `muzz` → `Muzz`).
pub fn apply_section_2_1_citation_form(word: &str, pos: &str, hints: &GrammaticalHints) -> String {
    // Class 6 is cited with the mark (§2.1, §7.3): `pisatj'`, `pisz-`.
    if pos == "verb"
        && word.ends_with("atj")
        && !word.contains(' ')
        && hints.softened > hints.unsoftened
    {
        return format!("{word}'");
    }
    if pos != "noun"
        || word.is_empty()
        || word.contains(' ')
        || word.starts_with('-')
        || word.ends_with('-')
        || word.starts_with("znak-")
        || !word.chars().any(|c| c.is_ascii_alphabetic())
    {
        return word.to_owned();
    }

    let mut form = word.to_owned();

    // 1. Masculine hushing nouns drop word-final `-j` (`muzzj` -> `muzz`, `nozzj` -> `nozz`).
    if hints.is_masculine() {
        let bare = form.trim_end_matches('\'');
        if (bare.ends_with("szczj")
            || bare.ends_with("czj")
            || bare.ends_with("szj")
            || bare.ends_with("zzj"))
            && let Some(stripped) = bare.strip_suffix('j')
        {
            form = stripped.to_owned();
        }
    }

    // 2. Feminine Declension III (consonant/soft i-stem) nouns take the §2.1 `'` mark
    //    (`noczj` -> `noczj'`, `myszj` -> `myszj'`, `kostj` -> `kostj'`).
    if hints.is_feminine() && !form.ends_with('\'') {
        let lower = form.to_ascii_lowercase();
        let ends_vowel = lower.ends_with(['a', 'o', 'e', 'u', 'y', 'i']);
        if !ends_vowel {
            if lower.ends_with('j') {
                form.push('\'');
            } else if lower.ends_with("szcz")
                || lower.ends_with("cz")
                || lower.ends_with("sz")
                || lower.ends_with("zz")
            {
                form.push_str("j'");
            } else {
                // Soft/hard consonant feminine i-stem (e.g. `ljubov` -> `ljubovj'`, `mat` -> `matj'`)
                form.push_str("j'");
            }
        }
    }

    // 3. Animate nouns take an initial capital ASCII letter (§2.1 / §3.7: `Drug`, `Muzz`, `Myszj'`).
    if hints.is_animate() {
        let mut chars = form.chars();
        if let Some(first) = chars.next()
            && first.is_ascii_lowercase()
        {
            let mut cap = String::with_capacity(form.len());
            cap.push(first.to_ascii_uppercase());
            cap.push_str(chars.as_str());
            form = cap;
        }
    }

    form
}

/// West and South Slavic cite an adjective in `-y` or `-i` (Czech
/// `nitrosvalový`, Polish `nowy`, Serbo-Croatian `novi`); the Ruthenian long
/// form ends in `-yj`, `-ij` (§5). A word East Slavic attests is already cited
/// that way, and an inherited adjective is cited in its short form.
pub fn long_adjective_citation(word: &str, pos: &str, provenance: &Provenance) -> String {
    let attested = |langs: &[&str]| {
        langs
            .iter()
            .any(|l| provenance.attested_sources.contains_key(*l))
    };
    let chars: Vec<char> = word.chars().collect();
    let ending = chars.len() >= 4
        && matches!(chars.last(), Some('y' | 'i'))
        && chars
            .get(chars.len() - 2)
            .is_some_and(|c| c.is_ascii_alphabetic() && !"aeiouyj".contains(*c));
    if pos == "adj"
        && ending
        && !word.contains(' ')
        && attested(&["pl", "cs", "sh"])
        && !attested(&["ru", "uk", "be", "orv"])
    {
        format!("{word}j")
    } else {
        word.to_owned()
    }
}

/// I pri pjerjevodi iz russkogo ili ukrainskogo jazyka pristavka stojit
/// pjerjed cjeloj osnovoj `id-`, kak v pravili `go_stem_id`.
fn east_slavic_go(word: &str, transliterate: impl FnOnce(&str) -> String) -> Option<String> {
    let (word, reflexive) = word.strip_suffix("ся").map_or((word, ""), |w| (w, "sja"));
    let prefix = match word {
        "іти" | "идти" => "",
        // Russian pre-1956 spelling of прийти.
        "придти" => "при",
        _ => word.strip_suffix("йти")?,
    };
    let mut form = if prefix.trim_matches('-').is_empty() {
        String::new()
    } else {
        transliterate(prefix)
    };
    if let Some(before) = form.strip_suffix("pry") {
        form = format!("{before}pri");
    }
    form.push_str("idti");
    form.push_str(reflexive);
    Some(sanitize_to_ruthenian_ascii(&form))
}

/// Convert a Russian Cyrillic word to Ruthenian ASCII via `ruthenian-orthography`.
pub fn ru_to_ruthenian(word: &str) -> String {
    let mut pre = String::with_capacity(word.len());
    for c in word.trim().chars() {
        if matches!(c as u32, 0x0300 | 0x0301 | 0x0302 | 0x0304 | 0x0308) {
            continue;
        }
        match c {
            'ё' => pre.push('е'),
            'Ё' => pre.push('Е'),
            // Yat reads as Russian `е`: `je`, also word-initially (ѣхать -> jehatj).
            'ѣ' => pre.push('е'),
            'Ѣ' => pre.push('Е'),
            'і' | 'І' => pre.push('и'),
            'ѳ' | 'Ѳ' => pre.push('ф'),
            'ѵ' | 'Ѵ' => pre.push('и'),
            other => pre.push(other),
        }
    }
    let (lat, _) = to_latin_mixed(&pre);
    sanitize_to_ruthenian_ascii(&lat)
}

/// Deterministic Polish → Ruthenian orthographic/phonological fallback converter.
pub fn pl_to_ruthenian(word: &str) -> String {
    const DIGRAPHS: &[(&str, &str)] = &[
        ("szcz", "szcz"),
        ("dzi", "di"),
        ("cz", "cz"),
        ("sz", "sz"),
        ("ch", "h"),
        ("dż", "dzz"),
        ("dź", "dj"),
        ("ie", "je"),
    ];
    let lower = word.trim().to_lowercase();
    let mut out = String::with_capacity(lower.len() + 8);
    let mut rest = lower.as_str();

    while !rest.is_empty() {
        if let Some(&(pat, rep)) = DIGRAPHS.iter().find(|&&(p, _)| rest.starts_with(p)) {
            out.push_str(rep);
            rest = rest.get(pat.len()..).unwrap_or("");
            continue;
        }
        if let Some(after) = rest.strip_prefix("rz") {
            let after_vowel = after
                .chars()
                .next()
                .is_some_and(|c| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'ą' | 'ę' | 'ó'));
            out.push_str(if after_vowel { "rj" } else { "r" });
            rest = after;
            continue;
        }
        let mut chars = rest.chars();
        let c = chars.next().unwrap_or(' ');
        if c == 'i' && matches!(chars.clone().next(), Some('a' | 'o' | 'u')) {
            out.push('j');
        } else {
            match c {
                'w' => out.push('v'),
                'ł' => out.push('l'),
                'ó' => out.push('o'),
                'ą' => out.push('u'),
                'ę' => out.push_str("ja"),
                'ż' => out.push_str("zz"),
                'ź' => out.push_str("zj"),
                'ś' => out.push_str("sj"),
                'ć' => out.push_str("tj"),
                'ń' => out.push_str("nj"),
                other => out.push(other),
            }
        }
        rest = chars.as_str();
    }

    sanitize_to_ruthenian_ascii(&out)
}

/// Deterministic Old Church Slavonic (Cyrillic) → Ruthenian converter.
pub fn ocs_to_ruthenian(word: &str) -> String {
    let lower = normalize_lookup_key("cu", word);
    let chars: Vec<char> = lower.chars().collect();
    let mut out = String::with_capacity(lower.len() * 2);
    for (idx, &c) in chars.iter().enumerate() {
        let is_last = idx + 1 == chars.len();
        match c {
            'а' => out.push('a'),
            'б' => out.push('b'),
            'в' => out.push('v'),
            'г' => out.push('g'),
            'д' => out.push('d'),
            'е' | 'є' => out.push('e'),
            'ѥ' => out.push_str("je"),
            'ж' => out.push_str("zz"),
            'ѕ' | 'з' => out.push('z'),
            'и' | 'і' | 'ї' | 'ѵ' => out.push('i'),
            'й' => out.push('j'),
            'к' => out.push('k'),
            'л' => out.push('l'),
            'м' => out.push('m'),
            'н' => out.push('n'),
            'о' | 'ѡ' | 'ѻ' => out.push('o'),
            'ѿ' => out.push_str("ot"),
            'п' => out.push('p'),
            'р' => out.push('r'),
            'с' => out.push('s'),
            'т' => out.push('t'),
            'у' | 'ѹ' | 'ꙋ' | 'ѫ' => out.push('u'),
            'ф' | 'ѳ' => out.push('f'),
            'х' => out.push('h'),
            'ц' => out.push('c'),
            'ч' => out.push_str("cz"),
            'ш' => out.push_str("sz"),
            'щ' => out.push_str("szcz"),
            'ъ' => {
                if !is_last {
                    out.push('o');
                }
            }
            'ь' => {
                if is_last {
                    out.push('j');
                } else {
                    out.push('e');
                }
            }
            'ы' => out.push('y'),
            'ѣ' => out.push_str("je"),
            'ю' => out.push_str("ju"),
            'я' | 'ꙗ' | 'ѧ' | 'ѩ' => out.push_str("ja"),
            'ѭ' => out.push_str("ju"),
            'ѯ' => out.push_str("ks"),
            'ѱ' => out.push_str("ps"),
            other => out.push(other),
        }
    }
    sanitize_to_ruthenian_ascii(&out)
}

/// Deterministic Czech → Ruthenian converter.
pub fn cs_to_ruthenian(word: &str) -> String {
    sanitize_to_ruthenian_ascii(&word.trim().to_lowercase().replace("ch", "h"))
}

/// Deterministic Serbo-Croatian (Latin or Cyrillic) → Ruthenian converter.
pub fn sh_to_ruthenian(word: &str) -> String {
    let lower = normalize_lookup_key("sh", word);
    if lower
        .chars()
        .any(|c| ('\u{0400}'..='\u{04FF}').contains(&c))
    {
        let mut out = String::with_capacity(lower.len() * 2);
        for c in lower.chars() {
            match c {
                'ћ' => out.push_str("cz"),
                'ђ' | 'џ' => out.push_str("dzz"),
                'љ' => out.push_str("lj"),
                'њ' => out.push_str("nj"),
                'ј' => out.push('j'),
                other => out.push(other),
            }
        }
        return ru_to_ruthenian(&out);
    }
    sanitize_to_ruthenian_ascii(&lower.replace("dž", "dzz"))
}

/// Deterministic Bulgarian Cyrillic → Ruthenian converter.
pub fn bg_to_ruthenian(word: &str) -> String {
    let lower = normalize_lookup_key("bg", word);
    let chars: Vec<char> = lower.chars().collect();
    let mut pre = String::with_capacity(lower.len());
    for (idx, &c) in chars.iter().enumerate() {
        if c == 'ъ' {
            if idx + 1 < chars.len() {
                pre.push('о');
            }
        } else {
            pre.push(c);
        }
    }
    ru_to_ruthenian(&pre)
}

/// Dispatch any supported Slavic language to its deterministic Layer 5
/// orthographic Ruthenian conversion.
pub fn slavic_ortho_to_ruthenian(lang: &str, word: &str) -> String {
    match lang {
        "ru" | "orv" => ru_to_ruthenian(word),
        "uk" => {
            let clean = normalize_lookup_key("uk", word);
            sanitize_to_ruthenian_ascii(&uk_to_ruthenian(&clean))
        }
        "be" => {
            let clean = normalize_lookup_key("be", word);
            sanitize_to_ruthenian_ascii(&be_to_ruthenian(&clean))
        }
        "pl" => pl_to_ruthenian(word),
        "cu" => ocs_to_ruthenian(word),
        "cs" => cs_to_ruthenian(word),
        "sh" => sh_to_ruthenian(word),
        "bg" => bg_to_ruthenian(word),
        _ => sanitize_to_ruthenian_ascii(word),
    }
}

/// Sjerbohorvatskije glagoly na -jti hranjat tu zze osnovu id-.
/// Sojuz kajti i narjeczije hajti nje jesut glagoly.
pub fn lemma_ortho(lang: &str, word: &str, pos: &str) -> String {
    if matches!(pos, "verb" | "other")
        && matches!(lang, "ru" | "uk")
        && !word.starts_with(char::is_uppercase)
    {
        let clean = normalize_lookup_key(lang, word);
        if let Some(form) = east_slavic_go(&clean, |prefix| slavic_ortho_to_ruthenian(lang, prefix))
        {
            return form;
        }
    }
    if pos != "verb" || !matches!(lang, "uk" | "be" | "bg" | "pl" | "cs" | "sh" | "cu") {
        return slavic_ortho_to_ruthenian(lang, word);
    }
    let form = slavic_ortho_to_ruthenian(lang, word);
    if form.contains(' ') {
        return form;
    }
    // The sanitizer trims a word-final apostrophe, so recover short s' from the source.
    let base = form
        .strip_suffix("sja")
        .or_else(|| form.strip_suffix("sj"))
        .or_else(|| {
            if word.trim_end().ends_with("s'") {
                form.strip_suffix('s')
            } else {
                None
            }
        });
    let mut infinitive = slavic_infinitive(lang, base.unwrap_or(&form));
    if base.is_some() {
        infinitive.push_str("sja");
    }
    infinitive
}

// In international -uvaty/-iram verbs, restore soft e and the i of -iz- stems.
fn international_verb_stem(stem: &str) -> String {
    let mut out = String::with_capacity(stem.len());
    for c in stem.chars() {
        if c == 'e'
            && out.ends_with(|p: char| p.is_ascii_alphabetic() && !"aeiouyj".contains(p))
            && !["cz", "sz", "zz"].iter().any(|h| out.ends_with(h))
        {
            out.push('j');
        }
        out.push(if c == 'y' && stem.ends_with("iz") {
            'i'
        } else {
            c
        });
    }
    out
}

fn slavic_infinitive(lang: &str, form: &str) -> String {
    if lang == "uk" {
        // The second suffix of `-ovuvaty` marks the imperfective: it is `-yva-`.
        if let Some(stem) = form.strip_suffix("ovuvaty") {
            return format!("{}ovyvatj", international_verb_stem(stem));
        }
        if let Some(stem) = form.strip_suffix("uvaty") {
            return format!("{}ovatj", international_verb_stem(stem));
        }
        if let Some(stem) = form.strip_suffix("yty")
            && ["cz", "sz", "zz"].iter().any(|h| stem.ends_with(h))
        {
            return format!("{stem}itj");
        }
    }
    if lang == "bg" {
        // Bulgarian cites the first-person singular present, not an infinitive.
        if let Some(stem) = form.strip_suffix("iram") {
            return format!("{}irovatj", international_verb_stem(stem));
        }
        if let Some(stem) = form.strip_suffix("uvam") {
            return format!("{stem}ovatj");
        }
        if form.len() > 4
            && let Some(stem) = form.strip_suffix("am")
        {
            return format!("{stem}atj");
        }
    }
    if lang == "be"
        && let Some(stem) = form.strip_suffix("ci")
        && stem.ends_with(|p: char| p.is_ascii_alphabetic() && !"aeiouy".contains(p))
    {
        return format!("{stem}ti");
    }
    // More specific endings precede the shared vowel + infinitive marker rule.
    // Polish ść/źć transliterate as sjtj/zjtj; Belarusian чы as czy.
    let endings: &[(&str, &str)] = match lang {
        "uk" => &[("sty", "sti"), ("kty", "kti"), ("gty", "gti")],
        "be" => &[("cj", "tj"), ("gczy", "gti"), ("czy", "czj"), ("cz", "czj")],
        "pl" => &[
            ("sjtj", "sti"),
            ("zjtj", "sti"),
            ("szc", "sti"),
            ("sc", "sti"),
            ("zc", "sti"),
            ("c", "czj"),
        ],
        "cs" => &[("nout", "nutj"), ("ci", "czj"), ("ct", "czj")],
        "sh" => &[
            ("jti", "idti"),
            ("irati", "irovatj"),
            ("cji", "czj"),
            ("czi", "czj"),
        ],
        _ => &[],
    };
    for &(source, target) in endings {
        if let Some(stem) = form.strip_suffix(source) {
            return format!("{stem}{target}");
        }
    }
    let marker = match lang {
        "uk" => "ty",
        "be" => "cca",
        "pl" => "cz",
        "cs" => "t",
        "sh" | "cu" => "ti",
        _ => return form.to_owned(),
    };
    if let Some(stem) = form.strip_suffix(marker)
        && stem.ends_with(['a', 'e', 'i', 'o', 'u', 'y'])
    {
        let ending = if lang == "be" { "tjsja" } else { "tj" };
        return format!("{stem}{ending}");
    }
    form.to_owned()
}

/// Restore the stem velar of an infinitive that a sister language fused.
///
/// Russian `печь` and `мочь` (`-czj`) hide the `k` and `g` that `пеку` and
/// `могу` show; the Ruthenian infinitive keeps them (§7.3: `pjekti`, `mogti`).
/// The page's own inflected forms decide; without one the spelling stays. The
/// velar may stand before a suffix (`pomaknem`, `zapobiegnę`).
///
/// Serbo-Croatian fused the prefixed verb `go` the same way, and its forms show
/// a dental instead: `podići` is `podoidti` by `podiđem`, `podigti` by `podignem`.
pub fn restore_velar_infinitive<'a>(
    lang: &str,
    infinitive: &str,
    forms: impl IntoIterator<Item = &'a str>,
) -> String {
    let (base, reflexive) = infinitive
        .strip_suffix("sja")
        .map_or((infinitive, ""), |base| (base, "sja"));
    let Some(stem) = base.strip_suffix("czj") else {
        return infinitive.to_owned();
    };
    let skeleton = consonant_skeleton(stem);
    let ending = forms.into_iter().find_map(|form| {
        let form = slavic_ortho_to_ruthenian(lang, form);
        let form = form
            .strip_suffix("sja")
            .or_else(|| form.strip_suffix("sj"))
            .unwrap_or(&form);
        match consonant_skeleton(form)
            .strip_prefix(skeleton.as_str())?
            .chars()
            .next()?
        {
            'k' => Some("kti"),
            'g' | 'h' => Some("gti"),
            'd' if lang == "sh" => Some("idti"),
            _ => None,
        }
    });
    match ending {
        Some("idti") => {
            let prefix = stem.strip_suffix('i').unwrap_or(stem);
            // `izaći` has the linking vowel of `izoidti` as `a`.
            let prefix = ["iz", "raz", "uz", "od", "ob", "pod", "nad"]
                .into_iter()
                .find(|p| prefix.strip_suffix('a') == Some(p))
                .unwrap_or(prefix);
            let prefix = if prefix == "raz" { "roz" } else { prefix };
            format!("{}{reflexive}", slovnik_ling::attach_prefix(prefix, "idti"))
        }
        Some(ending) => format!("{stem}{ending}{reflexive}"),
        None => infinitive.to_owned(),
    }
}

/// Consonant skeleton of a Ruthenian ASCII word, one symbol per consonant
/// phoneme (digraphs folded), ignoring vowels, `j` and the soft sign.
fn consonant_skeleton(word: &str) -> String {
    word.to_ascii_lowercase()
        .replace("szcz", "S")
        .replace("cz", "C")
        .replace("sz", "S")
        .replace("zz", "Z")
        .chars()
        .filter(|c| c.is_ascii_alphabetic() && !"aeiouyj".contains(*c))
        .collect()
}

/// Do two Ruthenian spellings have the same consonants, in order? Vowels, `j`
/// and the citation mark are ignored, and `g`/`h` and Belarusian `dz` folded,
/// as the regular differences between the Slavic languages are vocalic.
///
/// This is how a word is told from the others of its family: etymology trees
/// list Czech `hlavička` and `hlavolam` under `*golva`, but only `hlava` is its
/// reflex, and a reflex never gains or loses a consonant.
pub fn same_consonants(a: &str, b: &str) -> bool {
    // A vowel prefix adds no consonant (`opisatj` is not `pisatj`), so the two
    // must also agree on beginning with a vowel.
    let vowel_initial = |w: &str| {
        w.trim_start_matches(['j', 'J'])
            .chars()
            .next()
            .is_some_and(|c| "aeiouy".contains(c.to_ascii_lowercase()))
    };
    consonants(a) == consonants(b) && vowel_initial(a) == vowel_initial(b)
}

/// The consonants of a Ruthenian spelling, one symbol each, as `same_consonants` compares them.
pub fn consonants(word: &str) -> String {
    // `печь` and `пекти` are one infinitive (§7.3).
    let fused = word
        .strip_suffix("kti")
        .or_else(|| word.strip_suffix("gti"))
        .map(|stem| format!("{stem}czj"));
    consonant_skeleton(fused.as_deref().unwrap_or(word))
        .replace("dz", "d")
        .replace('h', "g")
}

/// Layer 5 cognate-aligned fallback: a lemma that aligns with a cognate through
/// an English translation takes its evidence from both spellings:
/// 1. Yat (`*ě`: RU `е` vs UK `і`) is `je` in roots (§2.6), so the Russian
///    spelling gives the form and the Ukrainian spelling joins it;
/// 2. A Polish nasal vowel (`ą`/`ę`) is noted in the provenance.
///
/// `base` is the word's own Ruthenian spelling.
/// Returns `(ruthenian_form, was_aligned, steps)`.
pub fn cognate_aligned_fallback(
    lang: &str,
    pos: &str,
    word: &str,
    base: String,
    aligned_cognates: &BTreeMap<String, Vec<String>>,
) -> (String, bool, Vec<String>) {
    let mut steps = vec![format!("ortho({lang}): {word} -> {base}")];
    let cognates = |lang: &str| aligned_cognates.get(lang).into_iter().flatten();

    if lang == "ru" {
        for uk_word in cognates("uk") {
            let uk_qru = lemma_ortho("uk", uk_word, pos);
            if is_yat_pair(&base, &uk_qru) {
                steps.push(format!(
                    "cognate_align(ru+uk yat): uk:{uk_word}({uk_qru}) -> {base}"
                ));
                return (base, true, steps);
            }
        }
        for pl_word in cognates("pl") {
            if pl_word.contains(['ą', 'ę']) {
                steps.push(format!("cognate_align(ru+pl nasal evidence): pl:{pl_word}"));
                return (base, true, steps);
            }
        }
    }
    if lang == "uk" {
        for ru_word in cognates("ru") {
            let ru_qru = lemma_ortho("ru", ru_word, pos);
            if is_yat_pair(&ru_qru, &base) {
                steps.push(format!(
                    "cognate_align(uk+ru yat): {base} + ru:{ru_word} -> {ru_qru}"
                ));
                return (ru_qru, true, steps);
            }
        }
    }

    (base, false, steps)
}

/// Whether a Russian and a Ukrainian spelling of one word differ solely by
/// `je`/`e` ↔ `i`: the two reflexes of yat `*ě` (RU `ljes`, UK `lis`; §2.6).
/// The Russian side is then the Ruthenian root vocalism.
fn is_yat_pair(ru_qru: &str, uk_qru: &str) -> bool {
    let flat = ru_qru.replace("je", "i").replace('e', "i");
    flat != ru_qru
        && uk_qru.contains('i')
        && consonants(ru_qru) == consonants(uk_qru)
        && slovnik_phonology::levenshtein_chars(&flat, uk_qru) <= 1
}

#[cfg(test)]
mod tests {
    use super::{same_consonants, slavic_ortho_to_ruthenian};

    #[test]
    fn belarusian_yo_is_not_a_stress_mark() {
        use super::normalize_lookup_key;
        assert_ne!(
            normalize_lookup_key("be", "лёс"),
            normalize_lookup_key("be", "лес")
        );
        assert_eq!(normalize_lookup_key("be", "ЛЕ\u{308}С"), "лёс");
        assert_eq!(normalize_lookup_key("ru", "ёлка"), "елка");
        assert_eq!(slavic_ortho_to_ruthenian("cu", "ѿпасти"), "otpasti");
    }

    #[test]
    fn go_fallback_preserves_prefix_and_full_stem() {
        for (lang, word, expected) in [
            ("ru", "идти", "idti"),
            ("ru", "пойти́", "poidti"),
            ("ru", "прийти", "priidti"),
            ("ru", "войти", "voidti"),
            ("ru", "найти", "naidti"),
            ("uk", "йти", "idti"),
            ("uk", "пройтися", "proidtisja"),
            ("uk", "іти", "idti"),
            ("uk", "знайти", "znaidti"),
            ("uk", "прийти", "priidti"),
            ("uk", "вийти", "vyidti"),
        ] {
            assert_eq!(super::lemma_ortho(lang, word, "verb"), expected, "{word}");
        }
        assert_eq!(super::lemma_ortho("ru", "-йти", "other"), "idti");
        assert_eq!(super::lemma_ortho("sh", "najti", "verb"), "naidti");
        assert_eq!(super::lemma_ortho("sh", "kajti", "conj"), "kajti");
        assert!(!super::lemma_ortho("ru", "Айти", "noun").ends_with("idti"));
        for word in ["бити", "пити", "лити", "сидіти"] {
            assert!(!super::lemma_ortho("uk", word, "verb").ends_with("idti"));
        }
    }

    #[test]
    fn fallback_verbs_normalize_infinitives_before_reflexives() {
        for (lang, word, expected) in [
            ("uk", "акцентувати", "akcjentovatj"),
            ("uk", "організовувати", "organizovyvatj"),
            ("uk", "роз'ясовуватися", "roz'jasovyvatjsja"),
            ("uk", "amerykanizuvaty", "amjerikanizovatj"),
            ("uk", "dokuczyty", "dokuczitj"),
            ("uk", "blagoslovljaty", "blagoslovljatj"),
            ("uk", "obdyvljatysja", "obdyvljatjsja"),
            ("uk", "нести", "nesti"),
            ("uk", "idti", "idti"),
            ("be", "adczuvacca", "adczuvatjsja"),
            ("be", "adczynjacca", "adczynjatjsja"),
            ("be", "adczynicca", "adczynitjsja"),
            ("be", "abapjercisja", "abapjertisja"),
            ("bg", "absoljutiziram", "absoljutizirovatj"),
            ("bg", "akcentiram", "akcjentirovatj"),
            ("bg", "kupuvam", "kupovatj"),
            ("bg", "objavjavam", "objavjavatj"),
            ("bg", "davam", "davatj"),
            ("bg", "znam", "znam"),
            ("be", "adzvinjecj", "adzvinjetj"),
            ("be", "apanouvacjsja", "apanouvatjsja"),
            ("be", "печы", "pjeczj"),
            ("be", "памагчы", "pamagti"),
            ("uk", "пекти", "pekti"),
            ("pl", "aksamicicz", "aksamicitj"),
            ("pl", "pracowacz", "pracovatj"),
            ("pl", "nieść", "njesti"),
            ("cs", "aksiomatizovat", "aksiomatizovatj"),
            ("cs", "minouts'", "minutjsja"),
            ("cs", "péct", "peczj"),
            ("sh", "alternirati", "alternirovatj"),
            ("sh", "učitisj", "uczitjsja"),
            ("sh", "najtisja", "naidtisja"),
            ("sh", "idti", "idti"),
            ("cu", "ѿпасти", "otpasti"),
            ("cu", "писати", "pisatj"),
            ("cu", "darovati", "darovatj"),
            ("cu", "pisatj", "pisatj"),
            ("cs", "dva slovat", "dva slovat"),
        ] {
            assert_eq!(super::lemma_ortho(lang, word, "verb"), expected, "{word}");
        }
        assert_eq!(super::lemma_ortho("cs", "automat", "noun"), "automat");
    }

    #[test]
    fn fused_velar_infinitives_take_the_consonant_of_their_forms() {
        for (lang, word, forms, expected) in [
            ("ru", "печь", vec!["печёт", "пеку"], "pjekti"),
            ("ru", "жечь", vec!["жгу"], "zzjegti"),
            ("ru", "увлечься", vec!["увлекусь"], "uvljektisja"),
            ("pl", "móc", vec!["może", "mogę"], "mogti"),
            ("cs", "moct", vec!["mohu"], "mogti"),
            ("uk", "пекти", vec![], "pekti"),
            ("ru", "печь", vec!["печёт"], "pjeczj"),
            ("sh", "pomaći", vec!["pomaknuti"], "pomakti"),
            ("pl", "zapobiec", vec!["zapobiegnę"], "zapobjegti"),
            ("sh", "podići", vec!["podignem"], "podigti"),
            ("sh", "podići", vec!["podiđem"], "podoidti"),
            ("sh", "izaći", vec!["izađem"], "izoidti"),
            ("sh", "ići", vec!["iđem"], "idti"),
            ("sh", "doći", vec!["dođem"], "doidti"),
            ("ru", "читать", vec!["читаю"], "czitatj"),
        ] {
            let base = super::lemma_ortho(lang, word, "verb");
            let restored = super::restore_velar_infinitive(lang, &base, forms);
            assert_eq!(
                restored,
                super::sanitize_to_ruthenian_ascii(expected),
                "{word}"
            );
        }
        assert!(same_consonants("pjeczj", "pjekti"));
        assert!(!same_consonants("pjetj", "pjekti"));
    }

    #[test]
    fn no_j_between_a_hushing_consonant_and_a_vowel() {
        for (raw, clean) in [
            ("objeczjestvo", "objeczestvo"),
            ("andzzjelski", "andzzelski"),
            ("szczjuka", "szczuka"),
            ("noczj", "noczj"),
            ("muzzj", "muzzj"),
            ("czitatj", "czitatj"),
        ] {
            assert_eq!(super::sanitize_to_ruthenian_ascii(raw), clean);
        }
    }

    #[test]
    fn only_direct_reflexes_join_a_root_entry() {
        // The same word in another language, across pleophony / yat / g~h.
        for (lang, word) in [
            ("ru", "голова"),
            ("uk", "голова"),
            ("pl", "głowa"),
            ("cs", "hlava"),
            ("bg", "глава"),
        ] {
            let adapted = slavic_ortho_to_ruthenian(lang, word);
            assert!(
                same_consonants(&adapted, "golova"),
                "{lang} {word} -> {adapted}"
            );
        }
        assert!(same_consonants(
            &slavic_ortho_to_ruthenian("ru", "хлеб"),
            "hljeb"
        ));
        // Members of the word family are not reflexes of the root.
        for (lang, word) in [
            ("cs", "hlavička"),
            ("cs", "hlavolam"),
            ("cs", "dvouhlavý"),
            ("pl", "ogłowa"),
            ("pl", "głowić"),
            ("ru", "головка"),
            ("bg", "главоболие"),
        ] {
            let adapted = slavic_ortho_to_ruthenian(lang, word);
            assert!(
                !same_consonants(&adapted, "golova"),
                "{lang} {word} -> {adapted}"
            );
        }
    }
}
