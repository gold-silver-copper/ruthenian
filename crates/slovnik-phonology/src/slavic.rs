//! Zakony slavjanskih jazykov: kak slovo iz drugogo slavjanskogo jazyka vhodit v rusinskij jazyk.

use std::sync::OnceLock;

use ruthenian_orthography::to_latin_mixed;
use sound_law::{Program, RuleSet, sound_laws};

use crate::loans::{compile_or_empty, step_program};
use crate::{be_to_ruthenian, is_valid_ruthenian_ascii, uk_to_ruthenian};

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

/// Po `cz`, `sz`, `zz`, `szcz` pjerjed glasnym nje jest `j` (§2.1): `objeczjestvo` → `objeczestvo`.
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

/// Iz ljuboj stroki djelajet njepustoje slovo v rusinskih bukvah `ASCII` (§2.1): `a`–`z` bjez `q`,
/// `w`, `x`, i znaki `'`, `-` i probjel.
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

/// Russkoje slovo v rusinskih bukvah po `ruthenian-orthography`.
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
            // Vostocznyje otvjety nosovyh i jotovanyh: `мѫжь` → `muzz`, `мѣсѧць` → `mjesjac`.
            'ꙗ' | 'ѧ' | 'ѩ' => pre.push('я'),
            'Ꙗ' | 'Ѧ' | 'Ѩ' => pre.push('Я'),
            'ѫ' | 'ꙋ' => pre.push('у'),
            'Ѫ' | 'Ꙋ' => pre.push('У'),
            'ѭ' => pre.push('ю'),
            'ѥ' => pre.push('е'),
            'ꙑ' => pre.push('ы'),
            'ѡ' => pre.push('о'),
            other => pre.push(other),
        }
    }
    let (lat, _) = to_latin_mixed(&pre);
    sanitize_to_ruthenian_ascii(&lat)
}

/// Bukvy raznyh pisjmjenov v odinom zapisi: strocznyje, bjez udarjenija i dolgoty. Glagolica i
/// stara kirillica idut v kirillicu, a sjerbska kirillica v latinicu.
fn letters(lang: &str, word: &str) -> String {
    // U+2C00 `Ⰰ` i dalje, v porjadku Unicode; `ⱈ` i `ⱒ` oba dajut `х`.
    const GLAGOLITIC: &str = "абвгдежѕзиіїђклмнопрстуфхѡпщцчшъьѣхюѧѧеѩѫѭѳѵ";
    let mut out = String::with_capacity(word.len() + 8);
    for c in crate::compose_nfd(word.trim()).chars() {
        let c = match c.to_lowercase().next().unwrap_or(c) {
            'ѝ' | 'ӣ' => 'и',
            'ѐ' => 'е',
            'ӯ' => 'у',
            c => c,
        };
        match c {
            '\u{0300}'..='\u{036F}' | '\u{0484}' => {}
            'Ⰰ'..='ⱟ' => {
                out.extend(GLAGOLITIC.chars().nth((c as usize - 'Ⰰ' as usize) % 0x30));
            }
            'á' if lang != "ru" => out.push('a'),
            'ȁ' | 'à' | 'ȃ' | 'â' | 'ā' if lang != "pl" => out.push('a'),
            'ȅ' | 'è' | 'ȇ' | 'ê' | 'ē' | 'é' => out.push('e'),
            'ȉ' | 'ì' | 'ȋ' | 'î' | 'ī' | 'í' => out.push('i'),
            'ȍ' | 'ò' | 'ȏ' | 'ô' | 'ō' => out.push('o'),
            'ó' if lang != "pl" => out.push('o'),
            'ȕ' | 'ù' | 'ȗ' | 'û' | 'ū' | 'ú' => out.push('u'),
            'ȑ' | 'ŕ' | 'ȓ' => out.push('r'),
            'ý' | 'ȳ' => out.push('y'),
            _ if matches!(lang, "sh" | "mk") => match SERBIAN.iter().find(|(cyr, _)| *cyr == c) {
                Some((_, latin)) => out.push_str(latin),
                None => out.push(c),
            },
            _ => out.push(c),
        }
    }
    out
}

/// Sjerbska kirillica i latinica imjut odin i tot zze sostav bukvov.
const SERBIAN: &[(char, &str)] = &[
    ('а', "a"),
    ('б', "b"),
    ('в', "v"),
    ('г', "g"),
    ('д', "d"),
    ('ђ', "đ"),
    ('е', "e"),
    ('ж', "ž"),
    ('з', "z"),
    ('и', "i"),
    ('ј', "j"),
    ('к', "k"),
    ('л', "l"),
    ('љ', "lj"),
    ('м', "m"),
    ('н', "n"),
    ('њ', "nj"),
    ('о', "o"),
    ('п', "p"),
    ('р', "r"),
    ('с', "s"),
    ('т', "t"),
    ('ћ', "ć"),
    ('у', "u"),
    ('ф', "f"),
    ('х', "h"),
    ('ц', "c"),
    ('ч', "č"),
    ('џ', "dž"),
    ('ш', "š"),
    ('ѓ', "đ"),
    ('ќ', "ć"),
    ('ѕ', "z"),
];

/// Poljskije zakony: `rz` < `*rʲ`, `ię`/`ią` < `*ę`, tvjerdyje `ę`/`ą` < `*ǫ`, `ia`/`io` pjerjed
/// tvjerdym zubnym < `*ě`/`*e`, `dzi`/`ci` < `*dʲ`/`*tʲ`.
const POLISH_LAWS: RuleSet<'static> = sound_laws! {
    classes {
        V = ["a", "e", "i", "o", "u", "y", "ą", "ę", "ó"];
        HARD_DENTAL = ["t", "d", "s", "z", "n", "r", "ł"];
        PAIRED = ["b", "p", "v", "f", "m", "t", "d", "s", "z", "n", "r", "l", "k", "g"];
        CONS = ["b", "p", "w", "f", "m", "t", "d", "s", "z", "n", "ń", "r", "l", "ł", "k", "g", "c", "ć", "h", "Č", "Š", "Ž"];
    }
    rules {
        // Native `d`, `t`, `r` are `dzi`, `ci`, `rz` here: `di`, `ti`, `ri` keep a vowel of a loan.
        pl_loan_ija: "ia" => "Ija" / "{[d|t|r|l|f|ch]}" _ "$";
        pl_loan_ija_in_phrase: "ia" => "Ija" / "{[d|t|r|l|f|ch]}" _ " ";
        pl_loan_i: "i" => "I" / "{[d|t|r|l|ch]}" _ "{[a|o|u]}";
        pl_prze: "prze" => "pierie" / "^" _ "";
        // `*gvě`, `*kvě` kept their velar in the west only: `gwiazda`, `kwiat`.
        pl_zv: "gwi" => "zwi" / "" _ "{[a|e]}";
        pl_cv: "kwi" => "cwi" / "" _ "{[a|e]}";
        pl_rzy: "rzy" => "ri";
        pl_rz_nasal: "rz{[ą|ę]}" => "ria";
        pl_rz_vowel: "rz" => "ri" / "" _ "{V}";
        pl_rz: "rz" => "r";
        pl_dzh: "{[dż|drz]}" => "dŽ";
        pl_ch_hush: "cz" => "Č";
        pl_sh: "sz" => "Š";
        pl_zh: "ż" => "Ž";
        pl_x: "ch" => "h";
        pl_umlaut: "i{[a|o|ó]}" => "ie" / "{[b|p|w|m|c|dz|s|z|n]}" _ "{HARD_DENTAL}" unless "" _ "n{V}";
        pl_soft_nasal: "i{[ą|ę]}" => "ia";
        pl_hush_nasal: "{[ą|ę]}" => "a" / "{[Č|Š|Ž|c|j]}" _ "";
        pl_l_nasal: "{[ą|ę]}" => "ia" / "l" _ "";
        pl_hard_nasal: "{[ą|ę]}" => "u";
        pl_soft_d: "dź" => "dJ";
        pl_soft_d_i: "dzi" => "di";
        pl_soft_t: "ć" => "tJ";
        pl_soft_t_i: "ci" => "ti";
        pl_y_hush: "y" => "i" / "{[Č|Š|Ž|c]}" _ "";
        pl_y_loan: "y" => "i" / "{[s|z]}" _ "jn";
        pl_soft_s_cluster: "ś" => "s" / "" _ "{CONS}";
        pl_soft_z_cluster: "ź" => "z" / "" _ "{CONS}";
        pl_soft_n_cluster: "ń" => "n" / "" _ "{[s|Č|c|Š]}";
        pl_soft_s: "ś" => "sJ";
        pl_soft_z: "ź" => "zJ";
        pl_soft_n: "ń" => "nJ";
        pl_dz: "dz" => "dŽ";
        pl_ek: "ek" => "ok" / "{CONS}" _ "$";
        pl_soft_l: "l" => "lJ" / "" _ "{CONS}";
        pl_soft_l_final: "l" => "lJ" / "" _ "$";
        pl_w: "w" => "v";
        pl_hard_l: "ł" => "l";
        pl_o: "ó" => "o";
        pl_ija: "ja" => "ija" / "{[c|s|z|d|t|n|r|f|p|g|k|b|v|m]}" _ "$";
        pl_glide: "i" => "j" / "{[b|p|v|f|m|t|d|s|z|n|r|l|k|g|h]}" _ "{[a|e|o|u]}";
        pl_e: "e" => "je" / "{PAIRED}" _ "";
        pl_render_i: "I" => "i";
        pl_render_ch: "Č" => "cz";
        pl_render_sh: "Š" => "sz";
        pl_render_zh: "Ž" => "zz";
        pl_render_j: "J" => "j";
    }
};

/// Czeszskije zakony: `h` < `*g`, `ů` < `*o`, `ou` < `*u`/`*ǫ`, `ř` < `*rʲ`, slogovyje `l`, `r`.
const CZECH_LAWS: RuleSet<'static> = sound_laws! {
    classes {
        PAIRED = ["b", "p", "v", "f", "m", "t", "d", "s", "z", "n", "r", "l", "k", "g"];
        CONS = ["b", "p", "v", "f", "m", "t", "d", "ť", "ď", "s", "z", "n", "ň", "r", "ř", "l", "k", "g", "c", "x", "č", "š", "ž"];
        VOWEL = ["a", "e", "ě", "i", "o", "u", "ů", "y"];
        FRONT_JER = ["na", "ne", "ně", "ni", "no", "ny", "nostj", "nik", "nica", "ska", "ske", "ski", "sko", "sky", "stvo", "stvi", "ca", "ce"];
    }
    rules {
        cs_x: "ch" => "x";
        cs_g: "h" => "g";
        cs_zv: "gvě" => "zvě";
        cs_cv: "kvě" => "cvě";
        cs_pre: "pře" => "pere" / "^" _ "";
        cs_ice: "ice" => "ica" / "" _ "$";
        cs_hush_e: "e" => "a" / "{[č|š|ž]}" _ "$";
        cs_ek: "ek" => "ok" / "{CONS}" _ "$";
        cs_ost: "ost" => "ostj" / "{[a|e|i|o|u|y]}{CONS*}" _ "$";
        cs_front_jer: "l" => "lj" / "{VOWEL}" _ "{FRONT_JER}$";
        cs_tel: "tel" => "telj" / "" _ "$";
        cs_ou: "ou" => "u" / "{CONS}" _ "" unless "^{[p|d|z]}" _ "";
        cs_uo: "ů" => "o";
        cs_syllabic_l: "l" => "ol" / "^{CONS}{CONS*}" _ "{CONS}";
        cs_syllabic_r_back: "r" => "or" / "^{CONS*}{[k|g|x]}" _ "{CONS}";
        cs_syllabic_r: "r" => "er" / "^{CONS*}{CONS}" _ "{CONS}" unless "o" _ "";
        cs_ri: "ři" => "ri";
        cs_r_vowel: "ř" => "rj" / "" _ "{[a|e|ě|o|u]}";
        cs_r_final: "ř" => "rj" / "" _ "$";
        cs_r: "ř" => "r";
        cs_yat: "ě" => "je";
        cs_e: "e" => "je" / "{PAIRED}" _ "";
        cs_soft_t: "ť" => "tj";
        cs_soft_d: "ď" => "dj";
        cs_soft_n: "ň" => "nj";
        cs_soft_l: "ľ" => "lj";
        cs_ch: "č" => "cz";
        cs_sh: "š" => "sz";
        cs_zh: "ž" => "zz";
        cs_render_x: "x" => "h";
    }
};

/// Sjerbohorvatskije zakony: `ije` < `*ě`, `ć` < `*tj`, `đ` < `*dj`, slogovoje `r`.
const SERBO_CROATIAN_LAWS: RuleSet<'static> = sound_laws! {
    classes {
        PAIRED = ["b", "p", "v", "f", "m", "t", "d", "s", "z", "n", "r", "l", "k", "g"];
        CONS = ["b", "p", "v", "f", "m", "t", "d", "s", "z", "n", "r", "l", "k", "g", "c", "h", "ć", "č", "đ", "š", "ž"];
        VOWEL = ["a", "e", "i", "o", "u"];
        FRONT_JER = ["na", "ne", "ni", "no", "nostj", "nik", "nica", "nice", "ska", "ske", "ski", "sko", "stvo", "stvi", "ca", "ce"];
    }
    rules {
        sh_yat: "ije" => "je" / "{[v|l|t|s|m|b|d|r|sn]}" _ "";
        sh_ac: "ac" => "ec" / "{CONS}" _ "$";
        sh_syllabic_r_back: "r" => "or" / "^{CONS*}{[k|g|h]}" _ "{CONS}";
        sh_syllabic_r: "r" => "er" / "^{CONS*}{CONS}" _ "{CONS}" unless "o" _ "";
        sh_ost: "ost" => "ostj" / "{VOWEL}{CONS*}" _ "$";
        sh_front_jer: "l" => "lj" / "{VOWEL}" _ "{FRONT_JER}$";
        sh_e: "e" => "je" / "{PAIRED}" _ "";
        sh_tj: "ć" => "tcz" / "{VOWEL}" _ "{VOWEL}" unless "" _ "i$";
        sh_tj_edge: "ć" => "cz";
        sh_dj: "{[đ|dž]}" => "dzz";
        sh_ch: "č" => "cz";
        sh_sh: "š" => "sz";
        sh_zh: "ž" => "zz";
    }
};

/// Bolgarskije zakony po russkomu czitaniju bukvov: `я` mjezzdu soglasnymi < `*ě`, `щ` < `*tj`.
const BULGARIAN_LAWS: RuleSet<'static> = sound_laws! {
    classes {
        CONS = ["б", "в", "г", "д", "ж", "з", "к", "л", "м", "н", "п", "р", "с", "т", "ф", "х", "ц", "ч", "ш"];
        PAIRED = ["б", "в", "м", "п", "ф", "т", "д", "с", "з", "н", "р", "к", "г"];
        VOWEL = ["а", "е", "и", "о", "у", "ю", "я"];
        FRONT_JER = ["на", "не", "ни", "но", "ность", "ник", "ница", "ска", "ски", "ско", "ство", "ци", "ца", "це"];
    }
    rules {
        bg_ost: "ост" => "ость" / "{[а|е|и|о|у|я|ъ]}{CONS*}" _ "$";
        bg_front_jer: "л" => "ль" / "{VOWEL}" _ "{FRONT_JER}$";
        bg_jer_final: "ъ" => "" / "" _ "$";
        bg_syllabic_l: "{[ъл|лъ]}" => "ол" / "{CONS}" _ "{CONS}";
        bg_syllabic_r_back: "{[ър|ръ]}" => "ор" / "{[к|г|х]}" _ "{CONS}";
        bg_syllabic_r: "{[ър|ръ]}" => "ер" / "{CONS}" _ "{CONS}";
        bg_jer: "ъ" => "о";
        bg_yat: "я" => "е" / "^{CONS*}{PAIRED}" _ "{CONS}";
        bg_labial: "я" => "ля" / "{[б|в|м|п]}" _ "$";
        bg_tj: "щ" => "тч" / "{[а|е|о|у|я]}" _ "{[а|е|и|о|у|я]}";
        bg_tj_final: "щ" => "чь" / "{[а|е|о|у|я]}" _ "$";
        bg_dj: "жд" => "дж";
    }
};

/// Ukrainskije zakony po rusinskomu zapisu: `и` < `*i`, a po `k`, `g`, `h` jest `*y`.
const UKRAINIAN_LAWS: RuleSet<'static> = sound_laws! {
    classes {
        PAIRED = ["b", "p", "v", "f", "m", "t", "d", "s", "z", "n", "r", "l", "k", "g"];
        CONS = ["b", "p", "v", "f", "m", "t", "d", "s", "z", "n", "r", "l", "c"];
    }
    rules {
        // A prefix before `-nja-` took a `j` from `йму`: `прийняти`, `відійняти`.
        uk_njati: "{[yj|ij]}nja" => "ynja" / "r" _ "tj";
        uk_njati_linked: "{[y|i]}jnja" => "nja" / "{CONS}" _ "tj";
        uk_adjective: "yj" => "Yj";
        uk_imperfective: "yva" => "Yva" / "" _ "tj";
        uk_prefix_vy: "vy" => "vY" / "^" _ "";
        uk_i: "y" => "i" / "{[b|p|v|f|m|t|d|s|z|n|r|l|c]}" _ "" unless "" _ "$";
        uk_y: "Y" => "y";
        uk_initial_yat: "ji" => "je" / "^" _ "";
        uk_soft_c: "cja" => "ca" / "" _ "$";
        uk_soft_c_final: "cj" => "c" / "" _ "$";
        uk_sk: "{c:[s|c|z]}jk" => "{c}k";
        uk_ostj: "istj" => "ostj" / "" _ "$";
        uk_velar_adjective: "y" => "i" / "{[k|g|h]}" _ "j$";
        uk_e: "e" => "je" / "{PAIRED}" _ "";
        uk_long: "{c:CONS}{=c}ja" => "{c}ije" / "" _ "$";
        uk_vocalized_l: "ov" => "ol" / "^{[b|v|d|z|m|t|s|zz|sz|cz]}" _ "{CONS}";
        uk_prothetic_v: "v" => "" / "^" _ "u";
    }
};

/// Bjelorusskije zakony: mjagkije `дз`, `ц` < `*dʲ`, `*tʲ`; tvjerdyje `р`, `ж`, `ш`, `ч`, `ц`.
const BELARUSIAN_LAWS: RuleSet<'static> = sound_laws! {
    classes {
        PAIRED = ["b", "p", "v", "f", "m", "t", "d", "s", "z", "n", "r", "l", "k", "g"];
        CONS = ["b", "p", "v", "f", "m", "t", "d", "s", "z", "n", "l", "k", "g"];
    }
    rules {
        be_soft_d: "dz" => "d" / "" _ "{[j|i]}";
        be_soft_t: "c" => "t" / "" _ "{[j|i]}";
        be_long: "{c:CONS}{=c}je" => "{c}ije" / "" _ "$";
        be_hard: "y" => "i" / "{[r|z|c]}" _ "" unless "" _ "$";
        be_e: "e" => "je" / "{PAIRED}" _ "";
        be_vocalized_l: "ov" => "ol" / "^{[b|v|d|z|m|t|s|zz|sz|cz]}" _ "{CONS}";
        be_prothetic_v: "v" => "" / "^" _ "u";
    }
};

/// Slavjanskije jazyki, kotoryje imjut zakony.
pub const LANGUAGES: &[&str] = &[
    "ru", "uk", "be", "pl", "cs", "sk", "sh", "mk", "bg", "cu", "orv",
];

/// Putj slova po zakonam jego jazyka: toljko zakony, kotoryje jega izmjenili.
pub(crate) fn steps(lang: &str, word: &str) -> Vec<crate::DerivationStep> {
    let start = match lang {
        "uk" | "be" => east_slavic_letters(lang, word),
        _ => letters(lang, word),
    };
    step_program(laws(lang), &start).1
}

/// Zakony odinogo jazykogo, sobranyje odin raz.
fn laws(lang: &str) -> &'static Program<'static> {
    macro_rules! once {
        ($laws:expr) => {{
            static PROGRAM: OnceLock<Program<'static>> = OnceLock::new();
            PROGRAM.get_or_init(|| compile_or_empty(&$laws))
        }};
    }
    match lang {
        "pl" => once!(POLISH_LAWS),
        "cs" | "sk" => once!(CZECH_LAWS),
        "sh" | "mk" => once!(SERBO_CROATIAN_LAWS),
        "bg" => once!(BULGARIAN_LAWS),
        "uk" => once!(UKRAINIAN_LAWS),
        "be" => once!(BELARUSIAN_LAWS),
        _ => once!(RuleSet::new(&[], &[])),
    }
}

/// Starocjerkovnoslavjanskoje pisjmo jest blizko k praslavjanskomu: bukvy idut v praslavjanskij
/// zapis, i dalje rabotajut tje zze zakony [`crate::derive_psl`].
fn ocs_to_ruthenian(word: &str) -> String {
    let letters = letters("cu", word)
        .replace(['ѹ', 'ꙋ'], "у")
        .replace("оу", "у")
        .replace("ъі", "ы")
        .replace("ъи", "ы");
    // A Latin spelling is already past these laws.
    if letters.is_ascii() {
        return sanitize_to_ruthenian_ascii(&letters);
    }
    let mut out = String::with_capacity(letters.len());
    for c in letters.chars() {
        match c {
            'а' => out.push('a'),
            'б' => out.push('b'),
            'в' => out.push('v'),
            'г' => out.push('g'),
            'д' => out.push('d'),
            'е' | 'є' => out.push('e'),
            'ѥ' => out.push_str("je"),
            'ж' if out.ends_with('ž') => {}
            'ж' => out.push('ž'),
            'ѕ' | 'з' | 'ꙃ' => out.push('z'),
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
            'у' => out.push('u'),
            'ф' | 'ѳ' => out.push('f'),
            'х' => out.push('x'),
            'ц' => out.push('c'),
            'ч' => out.push('č'),
            'ш' => out.push('š'),
            'щ' => out.push('ť'),
            'ъ' => out.push('ъ'),
            'ь' => out.push('ь'),
            'ы' | 'ꙑ' => out.push('y'),
            'ѣ' => out.push('ě'),
            'ю' => out.push_str("ju"),
            'я' | 'ꙗ' => out.push_str("ja"),
            'ѧ' => out.push('ę'),
            'ѩ' => out.push_str("ję"),
            'ѫ' => out.push('ǫ'),
            'ѭ' => out.push_str("jǫ"),
            'ѯ' => out.push_str("ks"),
            'ѱ' => out.push_str("ps"),
            other => out.push(other),
        }
    }
    let out = out.replace("žd", "ď").replace("št", "ť");
    let words: Vec<String> = out
        .split_whitespace()
        .map(|word| crate::derive_psl(&format!("*{word}")).output)
        .collect();
    sanitize_to_ruthenian_ascii(&words.join(" "))
}

/// Ukrainskoje ili bjelorusskoje slovo v rusinskih bukvah, poka bjez zakonov.
fn east_slavic_letters(lang: &str, word: &str) -> String {
    let clean = normalize_lookup_key(lang, word);
    sanitize_to_ruthenian_ascii(&match lang {
        "uk" => uk_to_ruthenian(&clean),
        _ => be_to_ruthenian(&clean.replace('ў', "в")),
    })
}

/// Zakony ukrainskogo ili bjelorusskogo jazyka nad slovom v rusinskih bukvah.
fn east_slavic_laws(lang: &str, latin: &str) -> String {
    sanitize_to_ruthenian_ascii(&laws(lang).apply(latin))
}

/// Dvojnoj soglasnyj jest toljko na granici czastjev slovogo: `vvjesti`, `dlinnyj`, `otdatj`.
/// Ni odin prjefiks i ni odin sufiks nje dajet `cc`, `ff`, `gg`, `hh`, `kk`, `ll`, `mm`, `pp`
/// ili `rr`, i takoj soglasnyj zajmatogo slovogo jest odin: `programma` → `programa`.
fn single_consonants(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    for c in word.chars() {
        // `ь` pjerjed `j` jest `i`, kak v nasljedovanyh slovah: `судья` → `sudija`.
        if c == 'j'
            && out.ends_with('j')
            && !out
                .trim_end_matches('j')
                .ends_with(|p: char| "aeiouy'".contains(p.to_ascii_lowercase()))
            && out.len() > 1
        {
            out.pop();
            out.push('i');
        }
        let same = |p: char| p.eq_ignore_ascii_case(&c);
        if !("cfghjklmpr".contains(c) && out.ends_with(same)) {
            out.push(c);
        }
    }
    out
}

/// Slovo ljubogo slavjanskogo jazyka v rusinskoj forme po zakonam togo jazyka.
pub fn slavic_ortho_to_ruthenian(lang: &str, word: &str) -> String {
    single_consonants(&match lang {
        "ru" | "orv" => ru_to_ruthenian(word),
        // Statja citujet i staryje slova (`ꙗщъ`): jih czitajut staryje zakony.
        "uk" | "be" if word.contains(['ꙗ', 'ѥ', 'ѧ', 'ѩ', 'ѫ', 'ѭ', 'ѣ', 'ѡ', 'ꙋ', 'ꙑ']) => {
            ru_to_ruthenian(word)
        }
        "uk" | "be" => east_slavic_laws(lang, &east_slavic_letters(lang, word)),
        "pl" => sanitize_to_ruthenian_ascii(&laws(lang).apply(&letters(lang, word))),
        "cu" => ocs_to_ruthenian(word),
        "cs" | "sk" => sanitize_to_ruthenian_ascii(&laws(lang).apply(&letters(lang, word))),
        "sh" | "mk" => sanitize_to_ruthenian_ascii(&laws(lang).apply(&letters(lang, word))),
        "bg" => ru_to_ruthenian(&laws(lang).apply(&letters(lang, word))),
        _ => sanitize_to_ruthenian_ascii(word),
    })
}

/// Imja djejstvija na `*-ьje` imjejet v kazzdom jazyci svoj konjec (cz. `-ní`, polj. `-nie`, sjerb.
/// `-nje`), a rusinskij konjec jest `-ije`.
fn verbal_noun(lang: &str, form: String) -> String {
    let endings: &[&str] = match lang {
        "cs" | "sk" => &["ni", "ti", "nje"],
        "pl" => &["nje", "tje"],
        "sh" | "mk" => &["nje"],
        _ => &[],
    };
    let stem = endings.iter().find_map(|end| form.strip_suffix(end));
    match stem.filter(|s| s.len() > 2 && s.ends_with(['a', 'e'])) {
        Some(stem) => format!(
            "{stem}{}ije",
            form.get(stem.len()..=stem.len()).unwrap_or("n")
        ),
        None => form,
    }
}

/// Konczit li sja osnova soglasnym (nje `j`)?
fn after_consonant(stem: &str) -> bool {
    stem.ends_with(|c: char| c.is_ascii_alphabetic() && !"aeiouyj".contains(c))
}

/// Zapadnyje i juzznyje jazyky imjut dolgoje prilagatjeljnoje na `-y`, `-i`, bjelorusskij na
/// `-ы`, `-і`; rusinskoje jest na `-yj`, `-ij` (§5).
fn long_adjective(lang: &str, form: String) -> String {
    let hard = form.strip_suffix(['y', 'i']).filter(|stem| {
        stem.len() > 1
            && !form.contains(' ')
            && stem.ends_with(|c: char| c.is_ascii_alphabetic() && !"aeiouyj".contains(c))
    });
    match (lang, hard) {
        ("pl" | "be" | "cs" | "sk" | "bg" | "mk", Some(_)) => format!("{form}j"),
        // Sjerbohorvatskoje `-i` jest `-y`, krome kak po zadnjem i szipjaszczem.
        ("sh", Some(stem)) if stem.ends_with(['k', 'g', 'h']) || stem.ends_with("cz") => {
            format!("{form}j")
        }
        ("sh", Some(stem)) if stem.ends_with("sz") || stem.ends_with("zz") => format!("{form}j"),
        ("sh", Some(stem)) => format!("{stem}yj"),
        _ => form,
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
    if pos == "noun" {
        return verbal_noun(lang, slavic_ortho_to_ruthenian(lang, word));
    }
    if pos == "adj" {
        return long_adjective(lang, slavic_ortho_to_ruthenian(lang, word));
    }
    if pos != "verb"
        || !matches!(
            lang,
            "uk" | "be" | "bg" | "mk" | "pl" | "cs" | "sk" | "sh" | "cu"
        )
    {
        return slavic_ortho_to_ruthenian(lang, word);
    }
    // The Ukrainian and Belarusian laws of vowels start from the finished infinitive.
    let east = matches!(lang, "uk" | "be");
    let form = if east {
        east_slavic_letters(lang, word)
    } else {
        slavic_ortho_to_ruthenian(lang, word)
    };
    if form.contains(' ') {
        return form;
    }
    // The sanitizer trims a word-final apostrophe, so recover short s' from the source.
    // Bolgarskoje `търся` nje imjejet vozvratnogo `sja`: bolgarskij i makjedonskij piszut jega otdjeljno.
    let reflexive = !matches!(lang, "bg" | "mk");
    let base = form
        .strip_suffix("sja")
        .filter(|_| reflexive)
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
    if east {
        return east_slavic_laws(lang, &infinitive);
    }
    infinitive
}

/// Mjezzdunarodnaja osnova glagola: mjagkoje `e` i `i` v `-iz-` vozvraszczajut sja.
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

/// `ustanovlja` → `ustanov-`: `l` po gubnom jest toljko v pjervom lici.
fn labial_without_l(stem: &str) -> &str {
    stem.strip_suffix('l')
        .filter(|s| s.ends_with(['b', 'p', 'v', 'm', 'f']))
        .unwrap_or(stem)
}

/// Infinitiv drugogo jazyka dajet rusinskij konjec `-tj`, `-ti`.
fn slavic_infinitive(lang: &str, form: &str) -> String {
    if lang == "uk" {
        // The second suffix of `-ovuvaty` marks the imperfective: it is `-yva-`.
        if let Some(stem) = form.strip_suffix("ovuvaty") {
            return format!("{}ovyvatj", international_verb_stem(stem));
        }
        if let Some(stem) = form.strip_suffix("uvaty") {
            return format!("{}ovatj", international_verb_stem(stem));
        }
        // `-іти` is `*-ěti` and `-ити` is `*-iti`: `чорніти` is `czernjetj`, `чорнити` `czernitj`.
        if let Some(stem) = form
            .strip_suffix("ity")
            .filter(|stem| after_consonant(stem))
        {
            let hush = ["cz", "sz", "zz"].iter().any(|h| stem.ends_with(h));
            return format!("{stem}{}", if hush { "etj" } else { "jetj" });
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
        // `-на` jest pjervoje lico klasa `*-nǫti`; `-я` po soglasnom jest klas na `-itj`.
        if let Some(stem) = form.strip_suffix("na").filter(|s| after_consonant(s)) {
            return format!("{stem}nutj");
        }
        if let Some(stem) = form.strip_suffix("ja").filter(|s| after_consonant(s)) {
            return format!("{}itj", labial_without_l(stem));
        }
    }
    if lang == "mk" {
        // Makjedonskij slovarj piszet trjetjeje lico.
        for (source, target) in [("a", "atj"), ("i", "itj"), ("nje", "nutj"), ("ne", "nutj")] {
            if let Some(stem) = form.strip_suffix(source) {
                return format!("{stem}{target}");
            }
        }
    }
    if lang == "be"
        && let Some(stem) = form.strip_suffix("ci")
        && stem.ends_with(|p: char| p.is_ascii_alphabetic() && !"aeiouy".contains(p))
    {
        return format!("{stem}ti");
    }
    // More specific endings precede the shared vowel + infinitive marker rule.
    // Polish ść/źć transliterate as stj/ztj; Belarusian чы as czy.
    let endings: &[(&str, &str)] = match lang {
        "uk" => &[("sty", "sti"), ("kty", "kti"), ("gty", "gti")],
        "be" => &[("cj", "tj"), ("gczy", "gti"), ("czy", "czj"), ("cz", "czj")],
        "pl" => &[
            ("stj", "sti"),
            ("ztj", "zti"),
            ("szc", "sti"),
            ("sc", "sti"),
            ("zc", "zti"),
            ("c", "czj"),
        ],
        "cs" | "sk" => &[
            ("ci", "czj"),
            ("ct", "czj"),
            ("ati", "atj"),
            ("iti", "itj"),
            ("uti", "utj"),
            ("yti", "ytj"),
            ("jeti", "jetj"),
        ],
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
        "sk" => "tj",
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

/// Ubirajet dolgotu i udarjenije iz latinskogo, grjeczeskogo i sanskritskogo slova dlja poiska.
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

#[cfg(test)]
mod tests {
    use super::slavic_ortho_to_ruthenian;

    #[test]
    fn every_law_compiles() {
        for laws in [
            super::POLISH_LAWS,
            super::CZECH_LAWS,
            super::SERBO_CROATIAN_LAWS,
            super::BULGARIAN_LAWS,
            super::UKRAINIAN_LAWS,
            super::BELARUSIAN_LAWS,
        ] {
            if let Err(e) = laws.compile() {
                panic!("{e}");
            }
        }
    }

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
            ("uk", "obdyvljatysja", "obdivljatjsja"),
            ("uk", "нести", "njesti"),
            ("uk", "idti", "idti"),
            ("be", "adczuvacca", "adczuvatjsja"),
            ("be", "adczynjacca", "adczinjatjsja"),
            ("be", "adczynicca", "adczinitjsja"),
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
            ("uk", "пекти", "pjekti"),
            ("pl", "aksamicicz", "aksamititj"),
            ("pl", "pracowacz", "pracovatj"),
            ("pl", "nieść", "njesti"),
            ("pl", "mediana", "mjediana"),
            ("pl", "radiowy", "radiovy"),
            ("pl", "fotografia", "fotografija"),
            ("pl", "dzień", "djenj"),
            ("pl", "teoria gier", "tjeorija gjer"),
            ("pl", "natrafiać", "natrafjatj"),
            ("cs", "aksiomatizovat", "aksiomatizovatj"),
            ("cs", "minouts'", "minutjsja"),
            ("cs", "péct", "pjeczj"),
            ("sh", "alternirati", "altjernirovatj"),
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

    /// Czech, Serbian and Bulgarian do not write whether `l` is soft; the suffix tells it. A
    /// syllabic `l` (`*pьlnъ`, `*vьlna`) has no vowel before it in the source, and `-ka` is `*-ъka`.
    #[test]
    fn a_front_jer_softens_l_where_the_source_does_not_write_it() {
        for (lang, word, pos, expected) in [
            ("cs", "nepálský", "adj", "njepaljskyj"),
            ("cs", "digitální", "adj", "digitaljnij"),
            ("cs", "plný", "adj", "polnyj"),
            ("cs", "vlna", "noun", "volna"),
            ("cs", "cihelka", "noun", "cigjelka"),
            ("cs", "nahálnost", "noun", "nagaljnostj"),
            ("cs", "dálnice", "noun", "daljnica"),
            ("sh", "okolnost", "noun", "okoljnostj"),
            ("bg", "околност", "noun", "okoljnostj"),
            ("sh", "realno", "adv", "rjealjno"),
            ("sh", "digitalni", "adj", "digitaljnyj"),
            ("bg", "адмиралство", "noun", "admiraljstvo"),
            ("bg", "пълно", "adv", "polno"),
            ("bg", "пълност", "noun", "polnostj"),
        ] {
            assert_eq!(super::lemma_ortho(lang, word, pos), expected, "{word}");
        }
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
}
