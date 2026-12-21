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
            // Transliterate any stray accented Latin or Greek/Cyrillic chars deterministically
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ā' | 'ă' | 'Á' | 'À' | 'Â' | 'Ä' => {
                out.push('a');
                last_was_space = false;
            }
            'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'É' | 'È' | 'Ê' | 'Ë' => {
                out.push('e');
                last_was_space = false;
            }
            'í' | 'ì' | 'î' | 'ï' | 'ī' | 'ĭ' | 'Í' | 'Ì' | 'Î' | 'Ï' => {
                out.push('i');
                last_was_space = false;
            }
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'ō' | 'ŏ' | 'Ó' | 'Ò' | 'Ô' | 'Ö' => {
                out.push('o');
                last_was_space = false;
            }
            'ú' | 'ù' | 'û' | 'ü' | 'ū' | 'ŭ' | 'ů' | 'Ú' | 'Ù' | 'Û' | 'Ü' => {
                out.push('u');
                last_was_space = false;
            }
            'ý' | 'ÿ' | 'ȳ' | 'Ý' => {
                out.push('y');
                last_was_space = false;
            }
            'æ' | 'Æ' | 'œ' | 'Œ' => {
                out.push('e');
                last_was_space = false;
            }
            'ß' => {
                out.push_str("ss");
                last_was_space = false;
            }
            'ç' | 'ć' | 'č' | 'Ç' | 'Ć' | 'Č' => {
                out.push_str("cz");
                last_was_space = false;
            }
            'š' | 'ś' | 'ş' | 'Š' | 'Ś' => {
                out.push_str("sz");
                last_was_space = false;
            }
            'ž' | 'ź' | 'ż' | 'Ž' | 'Ź' | 'Ż' => {
                out.push_str("zz");
                last_was_space = false;
            }
            'ñ' | 'ń' | 'ň' => {
                out.push_str("nj");
                last_was_space = false;
            }
            'ł' | 'Ł' => {
                out.push('l');
                last_was_space = false;
            }
            'ř' | 'Ř' => {
                out.push_str("rj");
                last_was_space = false;
            }
            'ť' | 'Ť' => {
                out.push_str("tj");
                last_was_space = false;
            }
            'ď' | 'Ď' => {
                out.push_str("dj");
                last_was_space = false;
            }
            'đ' | 'Đ' => {
                out.push_str("dzz");
                last_was_space = false;
            }
            'ě' | 'Ě' => {
                out.push('i');
                last_was_space = false;
            }
            'ą' | 'Ą' => {
                out.push('u');
                last_was_space = false;
            }
            'ę' | 'Ę' => {
                out.push_str("ja");
                last_was_space = false;
            }
            'þ' | 'ð' => {
                out.push('t');
                last_was_space = false;
            }
            // Digits: spell deterministically only if needed for non-alphabetic entries
            '0'..='9' => {}
            _ => {}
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
/// pjerjed ciloj osnovoj `id-`, kak v pravili `go_stem_id`.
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
            // Word-initial yat takes the prothetic j, as in the sound law
            // `prothetic_j_yat` (ѣхать -> jihatj, like *ěsti -> jisti).
            'ѣ' | 'Ѣ' if pre.is_empty() => pre.push_str("йи"),
            'ѣ' | 'Ѣ' => pre.push('и'),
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
    let lower = word.trim().to_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    let mut out = String::with_capacity(lower.len() + 8);
    let mut i = 0;

    while let Some(&c) = chars.get(i) {
        let next = chars.get(i + 1).copied();
        let next2 = chars.get(i + 2).copied();
        let next3 = chars.get(i + 3).copied();

        if c == 's' && next == Some('z') && next2 == Some('c') && next3 == Some('z') {
            out.push_str("szcz");
            i += 4;
            continue;
        }
        if c == 'd' && next == Some('z') && next2 == Some('i') {
            out.push_str("di");
            i += 3;
            continue;
        }
        if c == 'c' && next == Some('z') {
            out.push_str("cz");
            i += 2;
            continue;
        }
        if c == 's' && next == Some('z') {
            out.push_str("sz");
            i += 2;
            continue;
        }
        if c == 'c' && next == Some('h') {
            out.push('h');
            i += 2;
            continue;
        }
        if c == 'r' && next == Some('z') {
            let after_vowel = matches!(
                next2,
                Some('a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'ą' | 'ę' | 'ó')
            );
            if after_vowel {
                out.push_str("rj");
            } else {
                out.push('r');
            }
            i += 2;
            continue;
        }
        if c == 'd' && next == Some('ż') {
            out.push_str("dzz");
            i += 2;
            continue;
        }
        if c == 'd' && next == Some('ź') {
            out.push_str("dj");
            i += 2;
            continue;
        }
        if c == 'i' && next == Some('e') {
            out.push_str("je");
            i += 2;
            continue;
        }
        if c == 'i' && matches!(next, Some('a' | 'o' | 'u')) {
            out.push('j');
            i += 1;
            continue;
        }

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
        i += 1;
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
            // Word-initial yat takes the prothetic j (`prothetic_j_yat`).
            'ѣ' if out.is_empty() => out.push_str("ji"),
            'ѣ' => out.push('i'),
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
    let lower = word.trim().to_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    let mut out = String::with_capacity(lower.len() + 8);
    let mut i = 0;
    while let Some(&c) = chars.get(i) {
        if c == 'c' && chars.get(i + 1) == Some(&'h') {
            out.push('h');
            i += 2;
            continue;
        }
        match c {
            'č' => out.push_str("cz"),
            'š' => out.push_str("sz"),
            'ž' => out.push_str("zz"),
            'ř' => out.push_str("rj"),
            'ě' => out.push('i'),
            'ň' => out.push_str("nj"),
            'ť' => out.push_str("tj"),
            'ď' => out.push_str("dj"),
            'á' => out.push('a'),
            'é' => out.push('e'),
            'í' => out.push('i'),
            'ó' => out.push('o'),
            'ú' | 'ů' => out.push('u'),
            'ý' => out.push('y'),
            other => out.push(other),
        }
        i += 1;
    }
    sanitize_to_ruthenian_ascii(&out)
}

/// Deterministic Serbo-Croatian (Latin or Cyrillic) → Ruthenian converter.
pub fn sh_to_ruthenian(word: &str) -> String {
    let lower = normalize_lookup_key("sh", word);
    let has_cyr = lower
        .chars()
        .any(|c| ('\u{0400}'..='\u{04FF}').contains(&c));
    if has_cyr {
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
    let chars: Vec<char> = lower.chars().collect();
    let mut out = String::with_capacity(lower.len() + 8);
    let mut i = 0;
    while let Some(&c) = chars.get(i) {
        if c == 'd' && chars.get(i + 1) == Some(&'ž') {
            out.push_str("dzz");
            i += 2;
            continue;
        }
        match c {
            'č' | 'ć' => out.push_str("cz"),
            'š' => out.push_str("sz"),
            'ž' => out.push_str("zz"),
            'đ' => out.push_str("dzz"),
            other => out.push(other),
        }
        i += 1;
    }
    sanitize_to_ruthenian_ascii(&out)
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
        "uk" => &[("sty", "sti")],
        "be" => &[("cj", "tj"), ("czy", "czj"), ("cz", "czj")],
        "pl" => &[
            ("sjtj", "sti"),
            ("zjtj", "sti"),
            ("szc", "sti"),
            ("sc", "sti"),
            ("zc", "sti"),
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
    consonant_skeleton(word)
        .replace("dz", "d")
        .replace('h', "g")
}

/// Layer 5 cognate-aligned fallback: when a Russian lemma aligns via English
/// translations with a Ukrainian and/or Polish cognate, recover:
/// 1. Yat (`*ě`: RU `е`/`je` vs UK `і` → Ruthenian `i`),
/// 2. Second palatalization (`к`/`г`/`х` → `ц`/`з`/`с` before `і` in UK),
/// 3. Nasal reflexes (`ą`/`ę` noted in provenance when Polish cognate aligns).
///
/// Returns `(ruthenian_form, was_aligned, steps)`.
pub fn cognate_aligned_fallback(
    lang: &str,
    pos: &str,
    word: &str,
    aligned_cognates: &BTreeMap<String, Vec<String>>,
) -> (String, bool, Vec<String>) {
    let base = lemma_ortho(lang, word, pos);
    let mut steps = vec![format!("ortho({lang}): {word} -> {base}")];

    if lang == "ru" {
        if let Some(uk_list) = aligned_cognates.get("uk") {
            for uk_word in uk_list {
                let uk_qru = slavic_ortho_to_ruthenian("uk", uk_word);
                if let Some(recovered) = recover_yat_from_ru_uk(&base, &uk_qru) {
                    steps.push(format!(
                        "cognate_align(ru+uk yat): {base} + uk:{uk_word}({uk_qru}) -> {recovered}"
                    ));
                    return (sanitize_to_ruthenian_ascii(&recovered), true, steps);
                }
            }
        }
        if let Some(pl_list) = aligned_cognates.get("pl") {
            for pl_word in pl_list {
                if pl_word.contains('ą') || pl_word.contains('ę') {
                    steps.push(format!("cognate_align(ru+pl nasal evidence): pl:{pl_word}"));
                    return (base, true, steps);
                }
            }
        }
    }

    (base, false, steps)
}

/// If `ru_qru` differs from `uk_qru` solely by `je`/`e` ↔ `i` (classic yat `*ě`
/// reflex: e.g. RU `hljeb`/`hleb` vs UK `hlib`, RU `ljes` vs UK `lis`),
/// recover the Ruthenian yat `i`!
fn recover_yat_from_ru_uk(ru_qru: &str, uk_qru: &str) -> Option<String> {
    if ru_qru == uk_qru || !uk_qru.contains('i') {
        return None;
    }
    // Check if replacing `je` -> `i` or `e` -> `i` at matching consonant skeleton yields `uk_qru`
    // (allowing also UK `y` <-> RU `i` for original *i).
    let ru_skeleton: String = ru_qru
        .chars()
        .filter(|c| !matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'j'))
        .collect();
    let uk_skeleton: String = uk_qru
        .chars()
        .filter(|c| !matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'j'))
        .collect();
    if ru_skeleton.is_empty() || ru_skeleton != uk_skeleton {
        return None;
    }

    let candidate_je = ru_qru.replace("je", "i");
    if candidate_je != ru_qru && slovnik_phonology::levenshtein_chars(&candidate_je, uk_qru) <= 1 {
        return Some(candidate_je);
    }

    // Check single-vowel e -> i where uk has i
    let ru_chars: Vec<char> = ru_qru.chars().collect();
    let uk_chars: Vec<char> = uk_qru.chars().collect();
    if ru_chars.len() == uk_chars.len() {
        let mut out = String::with_capacity(ru_qru.len());
        let mut changed = false;
        for (&rc, &uc) in ru_chars.iter().zip(uk_chars.iter()) {
            if rc == 'e' && uc == 'i' {
                out.push('i');
                changed = true;
            } else {
                out.push(rc);
            }
        }
        if changed {
            return Some(out);
        }
    }

    None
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
            "hlib"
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
