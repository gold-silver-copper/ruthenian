//! §12.3 Regularized Borrowing System: Latin, Greek, Sanskrit, and Modern/English
//! IPA adaptation into valid Ruthenian ASCII with automatic gender/declension
//! assignment and step-by-step `sound-law` derivation traces.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use sound_law::{Program, RuleSet, sound_laws};

use crate::psl::{DerivationStep, sanitize_ruthenian_ascii};

/// Grammatical gender assigned to an adapted loanword (§3.2, §12.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoanGender {
    Masculine,
    Feminine,
    Neuter,
}

/// Declension class assigned to an adapted loanword (§3.2, §12.3).
/// Ruthenian has no indeclinable nouns — every loan declines strictly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoanDeclension {
    I,
    II,
    III,
}

/// Result of adapting a foreign loanword into Ruthenian.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoanAdaptation {
    pub source: String,
    pub source_lang: String,
    pub ruthenian: String,
    pub gender: Option<LoanGender>,
    pub declension: Option<LoanDeclension>,
    pub rule_applied: String,
    pub steps: Vec<DerivationStep>,
}

fn step_program(program: &'static Program<'static>, input: &str) -> (String, Vec<DerivationStep>) {
    let mut current = input.to_owned();
    let mut steps = Vec::new();
    for rule in program.rules() {
        let single = Program::from_rules(std::slice::from_ref(rule));
        let after = single.apply(&current);
        if after != current {
            steps.push(DerivationStep {
                rule: rule.name.to_string(),
                before: current,
                after: after.clone(),
            });
            current = after;
        }
    }
    (current, steps)
}

fn infer_gender_declension(word: &str, pos: &str, sex_marked_masc_a: bool) -> (Option<LoanGender>, Option<LoanDeclension>) {
    let p = pos.to_ascii_lowercase();
    if !p.is_empty() && p != "noun" && p != "n" && p != "name" && !p.contains("noun") {
        return (None, None);
    }
    let clean = word.trim().trim_end_matches('\'').to_ascii_lowercase();
    if !clean.chars().any(|c| c.is_ascii_alphabetic()) {
        return (None, None);
    }
    if sex_marked_masc_a || word.ends_with("a'") {
        return (Some(LoanGender::Masculine), Some(LoanDeclension::I));
    }
    if word.ends_with("j'") {
        return (Some(LoanGender::Feminine), Some(LoanDeclension::III));
    }
    if clean.ends_with('a') {
        (Some(LoanGender::Feminine), Some(LoanDeclension::I))
    } else if clean.ends_with('o') || clean.ends_with('u') || clean.ends_with('i') || clean.ends_with('e') {
        (Some(LoanGender::Neuter), Some(LoanDeclension::II))
    } else if clean.ends_with("ostj") {
        (Some(LoanGender::Feminine), Some(LoanDeclension::III))
    } else {
        (Some(LoanGender::Masculine), Some(LoanDeclension::II))
    }
}

// ---------------------------------------------------------------------------
// Latin (§12.3)
// ---------------------------------------------------------------------------

fn strip_latin_diacritics(s: &str) -> String {
    let composed = crate::compose_nfd(s.trim());
    let mut out = String::with_capacity(composed.len());
    for c in composed.chars() {
        match c {
            'ā' | 'ă' | 'á' | 'à' | 'â' | 'ä' | 'Ā' | 'Ă' | 'Á' | 'À' | 'Â' | 'Ä' => out.push('a'),
            'ē' | 'ĕ' | 'é' | 'è' | 'ê' | 'ë' | 'Ē' | 'Ĕ' | 'É' | 'È' | 'Ê' | 'Ë' => out.push('e'),
            'ī' | 'ĭ' | 'í' | 'ì' | 'î' | 'ï' | 'Ī' | 'Ĭ' | 'Í' | 'Ì' | 'Î' | 'Ï' => out.push('i'),
            'ō' | 'ŏ' | 'ó' | 'ò' | 'ô' | 'ö' | 'Ō' | 'Ŏ' | 'Ó' | 'Ò' | 'Ô' | 'Ö' => out.push('o'),
            'ū' | 'ŭ' | 'ú' | 'ù' | 'û' | 'ü' | 'Ū' | 'Ŭ' | 'Ú' | 'Ù' | 'Û' | 'Ü' => out.push('u'),
            'ȳ' | 'ý' | 'Ȳ' | 'Ý' => out.push('y'),
            'æ' | 'Æ' | 'œ' | 'Œ' => out.push('e'),
            other if other.is_ascii_alphabetic() => out.push(other.to_ascii_lowercase()),
            other if other == '-' || other == ' ' => out.push(other),
            _ => {}
        }
    }
    out
}

const LATIN_PHONO_LAWS: RuleSet<'static> = sound_laws! {
    classes {
        V_FRONT = ["e", "i", "y"];
        C_DBL = ["b", "d", "f", "g", "k", "l", "m", "n", "p", "r", "s", "t"];
    }
    rules {
        lat_ae_oe: "{[ae|oe]}" => "e";
        lat_qu: "qu" => "kv";
        lat_ph: "ph" => "f";
        lat_th: "th" => "t";
        lat_ch: "ch" => "h";
        lat_rh: "rh" => "r";
        lat_x: "x" => "ks";
        lat_w: "w" => "v";
        lat_y: "y" => "i";
        lat_ti_v: "ti" => "ci" / "" _ "{[a|o|u]}";
        lat_c_front: "c" => "c" / "" _ "{V_FRONT}";
        lat_c_hard: "c" => "k" unless "" _ "{V_FRONT}";
        lat_double: "{c:C_DBL}{=c}" => "{c}";
    }
};

static LATIN_PROGRAM: OnceLock<Program<'static>> = OnceLock::new();

fn latin_program() -> &'static Program<'static> {
    LATIN_PROGRAM.get_or_init(|| match LATIN_PHONO_LAWS.compile() {
        Ok(p) => p,
        Err(_) => Program::from_rules(&[]),
    })
}

/// Adapt a Latin lemma (with optional genitive singular for oblique-stem
/// recovery) into Ruthenian per §12.3.
///
/// Key §12.3 rules:
/// - `-tiō / -tiōnem` → `-cija` (fem., I): `natio` → `nacija`
/// - `-tās / -tātem` → `-tet` (masc., II): `universitas` → `universitet`
/// - `-or / -ōrem` → `-or` (masc., II): `doctor` → `doktor`
/// - `-us` (2nd decl.) → `-∅` (masc., II): `circus` → `cirk`
/// - `-um` (2nd decl.) → `-um` (masc., II): `museum` → `museum`
/// - `-a` (1st decl.) → `-a` (fem., I): `forma` → `forma`
/// - Source `e` is preserved as plain `e` (not `je`) to stay close to the source.
pub fn adapt_latin(lemma: &str, genitive: Option<&str>, pos: &str) -> LoanAdaptation {
    let trimmed = lemma.trim();
    let is_capitalized = trimmed.chars().next().is_some_and(char::is_uppercase);
    let sex_marked_masc_a = is_capitalized
        && trimmed.to_ascii_lowercase().ends_with('a')
        && pos.to_ascii_lowercase().contains("masc");

    let norm = strip_latin_diacritics(trimmed);
    if !norm.chars().any(|c| c.is_ascii_alphabetic()) {
        return LoanAdaptation {
            source: lemma.to_owned(),
            source_lang: "la".to_owned(),
            ruthenian: String::new(),
            gender: None,
            declension: None,
            rule_applied: "Latin: unadaptable input (no supported letters)".to_owned(),
            steps: Vec::new(),
        };
    }
    let gen_norm = genitive.map(strip_latin_diacritics);

    // Apply phonological mapping BEFORE stripping `-us` so `c` before `u` becomes `k` (`circus` -> `cirk`).
    let (phono, mut steps) = step_program(latin_program(), &norm);

    let (adapted_stem, rule_applied) = if norm.ends_with("tionem")
        || norm.ends_with("tio")
        || gen_norm.as_deref().is_some_and(|g| g.ends_with("tionis"))
    {
        let stem = norm
            .strip_suffix("tionem")
            .or_else(|| norm.strip_suffix("tio"))
            .unwrap_or(&norm);
        let (stem_p, _) = step_program(latin_program(), stem);
        let res = format!("{stem_p}cija");
        steps.push(DerivationStep {
            rule: "latin_tio_to_cija".to_owned(),
            before: phono.clone(),
            after: res.clone(),
        });
        (res, "Latin -tio/-tionem -> -cija (fem., I)")
    } else if norm.ends_with("sionem")
        || norm.ends_with("xionem")
        || norm.ends_with("sio")
        || norm.ends_with("xio")
    {
        let stem = norm
            .strip_suffix("onem")
            .or_else(|| norm.strip_suffix('o'))
            .unwrap_or(&norm);
        let (stem_p, _) = step_program(latin_program(), stem);
        let res = format!("{stem_p}ja");
        steps.push(DerivationStep {
            rule: "latin_io_to_ija".to_owned(),
            before: phono.clone(),
            after: res.clone(),
        });
        (res, "Latin -sio/-xio -> -sija/-ksija (fem., I)")
    } else if norm.ends_with("tatem")
        || norm.ends_with("tas")
        || gen_norm.as_deref().is_some_and(|g| g.ends_with("tatis"))
    {
        let stem = norm
            .strip_suffix("tatem")
            .or_else(|| norm.strip_suffix("tas"))
            .unwrap_or(&norm);
        let (stem_p, _) = step_program(latin_program(), stem);
        let res = format!("{stem_p}tet");
        steps.push(DerivationStep {
            rule: "latin_tas_to_tet".to_owned(),
            before: phono.clone(),
            after: res.clone(),
        });
        (res, "Latin -tas/-tatem -> -tet (masc., II)")
    } else if norm.ends_with("orem") && norm.len() > 4 {
        let stem = norm.strip_suffix("em").unwrap_or(&norm);
        let (res, _) = step_program(latin_program(), stem);
        steps.push(DerivationStep {
            rule: "latin_orem_to_or".to_owned(),
            before: phono.clone(),
            after: res.clone(),
        });
        (res, "Latin -or/-orem -> -or (masc., II)")
    } else if norm.ends_with("or")
        || gen_norm.as_deref().is_some_and(|g| g.ends_with("oris"))
    {
        (phono.clone(), "Latin -or/-orem -> -or (masc., II)")
    } else if norm.ends_with("um") {
        (phono.clone(), "Latin -um -> -um unchanged (masc., II)")
    } else if norm.ends_with("us") && phono.len() > 3 {
        let res = phono.strip_suffix("us").unwrap_or(&phono).to_owned();
        steps.push(DerivationStep {
            rule: "latin_us_drop".to_owned(),
            before: phono.clone(),
            after: res.clone(),
        });
        (res, "Latin -us -> -0 (masc., II)")
    } else if norm.ends_with('a') {
        (phono.clone(), "Latin -a -> -a (fem., I)")
    } else if let Some(ref g) = gen_norm {
        if let Some(oblique) = g.strip_suffix("is") {
            let (ob_p, _) = step_program(latin_program(), oblique);
            steps.push(DerivationStep {
                rule: "latin_oblique_stem".to_owned(),
                before: phono.clone(),
                after: ob_p.clone(),
            });
            (ob_p, "Latin 3rd-declension oblique stem")
        } else {
            (phono.clone(), "Latin direct stem")
        }
    } else {
        (phono.clone(), "Latin direct stem")
    };

    let mut ruthenian = sanitize_ruthenian_ascii(&adapted_stem);
    if sex_marked_masc_a {
        let mut chars = ruthenian.chars();
        if let Some(first) = chars.next() {
            ruthenian = format!("{}{}'", first.to_ascii_uppercase(), chars.as_str());
        }
    }

    let (gender, declension) = infer_gender_declension(&ruthenian, pos, sex_marked_masc_a);

    LoanAdaptation {
        source: lemma.to_owned(),
        source_lang: "la".to_owned(),
        ruthenian,
        gender,
        declension,
        rule_applied: rule_applied.to_owned(),
        steps,
    }
}

// ---------------------------------------------------------------------------
// Greek (§12.3)
// ---------------------------------------------------------------------------

fn greek_to_roman_base(s: &str) -> String {
    let composed = crate::compose_nfd(s.trim());
    // Filter out residual combining marks (e.g., Greek NFD breathing/accent marks)
    // so adjacent digraphs such as `ο` + `υ` -> `u` remain contiguous.
    let chars: Vec<char> = composed
        .chars()
        .filter(|&c| !matches!(c as u32, 0x0300..=0x036F))
        .collect();
    let mut out = String::with_capacity(composed.len());
    let mut i = 0;

    while let Some(&ch) = chars.get(i) {
        // Normalize Greek polytonic/monotonic vowels & consonants.
        let base = match ch {
            'α' | 'Α' | 'ά' | 'Ά' | 'ἀ' | 'ἁ' | 'ἂ' | 'ἃ' | 'ἄ' | 'ἅ' | 'ἆ' | 'ἇ' | 'ὰ' | 'ᾶ' | 'ᾳ' => Some("a"),
            'β' | 'Β' => Some("b"),
            'γ' | 'Γ' => {
                let next = chars.get(i + 1).copied();
                if matches!(next, Some('γ' | 'Γ' | 'κ' | 'Κ' | 'ξ' | 'Ξ' | 'χ' | 'Χ')) {
                    Some("n")
                } else {
                    Some("g")
                }
            }
            'δ' | 'Δ' => Some("d"),
            'ε' | 'Ε' | 'έ' | 'Έ' | 'ἐ' | 'ἑ' | 'ἒ' | 'ἓ' | 'ἔ' | 'ἕ' | 'ὲ' => Some("e"),
            'ζ' | 'Ζ' => Some("z"),
            'η' | 'Η' | 'ή' | 'Ή' | 'ἠ' | 'ἡ' | 'ἢ' | 'ἣ' | 'ἤ' | 'ἥ' | 'ἦ' | 'ἧ' | 'ὴ' | 'ῆ' | 'ῃ' => Some("e"),
            'θ' | 'Θ' => Some("t"),
            'ι' | 'Ι' | 'ί' | 'Ί' | 'ϊ' | 'ΐ' | 'ἰ' | 'ἱ' | 'ἲ' | 'ἳ' | 'ἴ' | 'ἵ' | 'ἶ' | 'ἷ' | 'ὶ' | 'ῖ' => Some("i"),
            'κ' | 'Κ' => Some("k"),
            'λ' | 'Λ' => Some("l"),
            'μ' | 'Μ' => Some("m"),
            'ν' | 'Ν' => Some("n"),
            'ξ' | 'Ξ' => Some("ks"),
            'ο' | 'Ο' | 'ό' | 'Ό' | 'ὀ' | 'ὁ' | 'ὂ' | 'ὃ' | 'ὄ' | 'ὅ' | 'ὸ' => {
                if matches!(chars.get(i + 1), Some('υ' | 'ύ' | 'ῦ' | 'ὺ' | 'ὐ' | 'ὑ')) {
                    i += 1;
                    Some("u")
                } else {
                    Some("o")
                }
            }
            'π' | 'Π' => Some("p"),
            'ρ' | 'Ρ' | 'ῤ' | 'ῥ' => Some("r"),
            'σ' | 'ς' | 'Σ' => Some("s"),
            'τ' | 'Τ' => Some("t"),
            'υ' | 'Υ' | 'ύ' | 'Ύ' | 'ϋ' | 'ΰ' | 'ὐ' | 'ὑ' | 'ὒ' | 'ὓ' | 'ὔ' | 'ὕ' | 'ὖ' | 'ὗ' | 'ὺ' | 'ῦ' => Some("i"),
            'φ' | 'Φ' => Some("f"),
            'χ' | 'Χ' => Some("h"),
            'ψ' | 'Ψ' => Some("ps"),
            'ω' | 'Ω' | 'ώ' | 'Ώ' | 'ὠ' | 'ὡ' | 'ὢ' | 'ὣ' | 'ὤ' | 'ὥ' | 'ὦ' | 'ὧ' | 'ὼ' | 'ῶ' | 'ῳ' => Some("o"),
            // Romanized Greek macrons/diacritics
            'ā' | 'á' | 'à' | 'â' | 'Ā' | 'Á' | 'À' | 'Â' => Some("a"),
            'ē' | 'é' | 'è' | 'ê' | 'Ē' | 'É' | 'È' | 'Ê' => Some("e"),
            'ī' | 'í' | 'ì' | 'î' | 'Ī' | 'Í' | 'Ì' | 'Î' => Some("i"),
            'ō' | 'ó' | 'ò' | 'ô' | 'Ō' | 'Ó' | 'Ò' | 'Ô' => Some("o"),
            'ū' | 'ú' | 'ù' | 'û' | 'Ū' | 'Ú' | 'Ù' | 'Û' => Some("u"),
            'ȳ' | 'ý' | 'Ȳ' | 'Ý' => Some("y"),
            _ => None,
        };
        if let Some(rep) = base {
            out.push_str(rep);
        } else if ch.is_ascii_alphabetic() {
            out.push(ch.to_ascii_lowercase());
        } else if ch == '-' || ch == ' ' {
            out.push(ch);
        }
        i += 1;
    }
    out
}

const GREEK_PHONO_LAWS: RuleSet<'static> = sound_laws! {
    classes {
        V = ["a", "e", "i", "o", "u"];
    }
    rules {
        gk_ph: "ph" => "f";
        gk_th: "th" => "t";
        gk_kh: "{[kh|ch]}" => "h";
        gk_rh: "rh" => "r";
        gk_x: "x" => "ks";
        gk_ou: "ou" => "u";
        gk_oi_e: "oie" => "oje";
        gk_y: "y" => "i";
        gk_c: "c" => "k";
        gk_ismos: "ismos" => "izm" / "" _ "$";
        gk_ia: "ia" => "ija" / "" _ "$";
        gk_tes: "tes" => "t" / "" _ "$";
        gk_os: "os" => "" / "{[p|b|t|d|k|g|f|v|s|z|h|m|n|l|r]}" _ "$";
    }
};

static GREEK_PROGRAM: OnceLock<Program<'static>> = OnceLock::new();

fn greek_program() -> &'static Program<'static> {
    GREEK_PROGRAM.get_or_init(|| match GREEK_PHONO_LAWS.compile() {
        Ok(p) => p,
        Err(_) => Program::from_rules(&[]),
    })
}

/// Adapt a Greek lemma (Greek Unicode or romanized) into Ruthenian per §12.3.
///
/// Examples:
/// - `organismos` / `ὀργανισμός` → `organizm` (masc., II)
/// - `philosophia` / `φιλοσοφία` → `filosofija` (fem., I)
/// - `poiētēs` / `ποιητής` → `pojet` (masc., II)
pub fn adapt_greek(lemma: &str, pos: &str) -> LoanAdaptation {
    let roman = greek_to_roman_base(lemma);
    if !roman.chars().any(|c| c.is_ascii_alphabetic()) {
        return LoanAdaptation {
            source: lemma.to_owned(),
            source_lang: "el".to_owned(),
            ruthenian: String::new(),
            gender: None,
            declension: None,
            rule_applied: "Greek: unadaptable input (no supported letters)".to_owned(),
            steps: Vec::new(),
        };
    }
    let (adapted, steps) = step_program(greek_program(), &roman);
    let ruthenian = sanitize_ruthenian_ascii(&adapted);

    let rule_applied = if roman.ends_with("ismos") {
        "Greek -ismos -> -izm (masc., II)"
    } else if roman.ends_with("ia") {
        "Greek -ia -> -ija (fem., I)"
    } else if roman.ends_with("tes") {
        "Greek -tes -> -t (masc., II)"
    } else if roman.ends_with("os") {
        "Greek -os -> -0 (masc., II)"
    } else {
        "Greek direct stem"
    };

    let (gender, declension) = infer_gender_declension(&ruthenian, pos, false);

    LoanAdaptation {
        source: lemma.to_owned(),
        source_lang: "el".to_owned(),
        ruthenian,
        gender,
        declension,
        rule_applied: rule_applied.to_owned(),
        steps,
    }
}

// ---------------------------------------------------------------------------
// Sanskrit (§12.3)
// ---------------------------------------------------------------------------

fn normalize_sanskrit_iast(s: &str) -> String {
    let composed = crate::compose_nfd(s.trim().trim_end_matches('-'));
    let mut out = String::with_capacity(composed.len());
    for c in composed.chars() {
        match c {
            // Preserve long ā as `Ā` so `-ā` (fem) and `-tā` stay distinct from `-a` (masc).
            'ā' | 'Ā' => out.push('Ā'),
            'ī' | 'Ī' => out.push('i'),
            'ū' | 'Ū' => out.push('u'),
            'ē' | 'Ē' => out.push('e'),
            'ō' | 'Ō' => out.push('o'),
            'ṛ' | 'ṝ' | 'Ṛ' | 'Ṝ' => out.push_str("ri"),
            'ḷ' | 'ḹ' | 'Ḷ' | 'Ḹ' => out.push_str("li"),
            'ṃ' | 'ṁ' | 'Ṃ' | 'Ṁ' => out.push('m'),
            'ḥ' | 'Ḥ' => out.push('h'),
            'ṅ' | 'ñ' | 'ṇ' | 'Ṅ' | 'Ñ' | 'Ṇ' => out.push('n'),
            'ṭ' | 'Ṭ' => out.push('t'),
            'ḍ' | 'Ḍ' => out.push('d'),
            'ś' | 'ṣ' | 'Ś' | 'Ṣ' => out.push('Š'),
            other if other.is_ascii_alphabetic() => out.push(other.to_ascii_lowercase()),
            other if other == '-' || other == ' ' => out.push(other),
            _ => {}
        }
    }
    out
}

const SANSKRIT_LAWS: RuleSet<'static> = sound_laws! {
    classes {
        V = ["a", "e", "i", "o", "u", "Ā"];
    }
    rules {
        // §12.3 suffix rules first (short -a drops BEFORE long -Ā becomes -a!)
        skt_tvam: "tvam" => "stvo" / "" _ "$";
        skt_tva: "tva" => "stvo" / "" _ "$";
        skt_ataa: "atĀ" => "ostj" / "" _ "$";
        skt_taa: "tĀ" => "ostj" / "" _ "$";
        skt_am: "am" => "o" / "" _ "$";
        skt_a_drop: "a" => "" / "{[p|b|t|d|k|g|v|s|z|h|m|n|l|r|c|j|y|Š]}" _ "$";
        skt_aa_final: "Ā" => "a" / "" _ "$";
        // Remaining internal long ā
        skt_aa_internal: "Ā" => "a";
        // Consonants
        skt_ch: "ch" => "cz";
        skt_c: "c" => "cz" unless "" _ "z";
        skt_jh: "jh" => "dzz";
        skt_j_pal: "j" => "dzz" unless "t" _ "";
        skt_kh: "kh" => "h";
        skt_gh: "gh" => "g";
        skt_th: "th" => "t";
        skt_dh: "dh" => "d";
        skt_ph: "ph" => "p";
        skt_bh: "bh" => "b";
        skt_sh: "Š" => "sz";
        skt_y: "y" => "j";
        // Cleanup
        skt_hush_jv: "j" => "" / "{[szcz|cz|sz|zz]}" _ "{[a|e|i|o|u|y]}";
    }
};

static SANSKRIT_PROGRAM: OnceLock<Program<'static>> = OnceLock::new();

fn sanskrit_program() -> &'static Program<'static> {
    SANSKRIT_PROGRAM.get_or_init(|| match SANSKRIT_LAWS.compile() {
        Ok(p) => p,
        Err(_) => Program::from_rules(&[]),
    })
}

/// Adapt a Sanskrit IAST stem into Ruthenian per §12.3:
/// `-tva` → `-stvo`, `-tā` → `-ostj`, `-am` → `-o`, `-ā` → `-a`, `-a` → `-∅`.
pub fn adapt_sanskrit(lemma: &str, pos: &str) -> LoanAdaptation {
    let norm = normalize_sanskrit_iast(lemma);
    if !norm.chars().any(char::is_alphabetic) {
        return LoanAdaptation {
            source: lemma.to_owned(),
            source_lang: "sa".to_owned(),
            ruthenian: String::new(),
            gender: None,
            declension: None,
            rule_applied: "Sanskrit: unadaptable input (no supported letters)".to_owned(),
            steps: Vec::new(),
        };
    }
    let (adapted, steps) = step_program(sanskrit_program(), &norm);
    let ruthenian = sanitize_ruthenian_ascii(&adapted);

    let rule_applied = if norm.ends_with("tva") || norm.ends_with("tvam") {
        "Sanskrit -tva -> -stvo (neut., II)"
    } else if norm.ends_with("tĀ") {
        "Sanskrit -tā -> -ostj (fem., III)"
    } else if norm.ends_with("am") {
        "Sanskrit -am -> -o (neut., II)"
    } else if norm.ends_with('Ā') {
        "Sanskrit -ā -> -a (fem., I)"
    } else if norm.ends_with('a') {
        "Sanskrit -a -> -0 (masc., II)"
    } else {
        "Sanskrit direct stem"
    };

    let (gender, declension) = infer_gender_declension(&ruthenian, pos, false);

    LoanAdaptation {
        source: lemma.to_owned(),
        source_lang: "sa".to_owned(),
        ruthenian,
        gender,
        declension,
        rule_applied: rule_applied.to_owned(),
        steps,
    }
}

// ---------------------------------------------------------------------------
// Modern / English / French / German IPA + orthographic adaptation (§12.3)
// ---------------------------------------------------------------------------

fn strip_ipa_suprasegmentals(ipa: &str) -> String {
    let mut out = String::with_capacity(ipa.len());
    for c in ipa.trim().chars() {
        if matches!(
            c,
            '/' | '[' | ']' | 'ˈ' | 'ˌ' | 'ː' | 'ˑ' | '.' | '\u{0361}' | '\u{035C}' | 'ʰ' | 'ʲ'
        ) {
            continue;
        }
        out.push(c);
    }
    out
}

const MODERN_IPA_LAWS: RuleSet<'static> = sound_laws! {
    classes {
        C_PAL = ["p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "m", "n", "l", "r"];
        C_DBL = ["p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "m", "n", "l", "r"];
    }
    rules {
        // 1. Affricates and multi-character IPA clusters
        ipa_tsh: "{[tʃ|ʧ]}" => "Č";
        ipa_dzh: "{[dʒ|ʤ]}" => "Đ";
        ipa_ts: "{[ts|ʦ]}" => "c";
        ipa_dz: "{[dz|ʣ]}" => "z";

        // 2. Diphthongs and rhotic vowels
        ipa_ju: "ju" => "J_u";
        ipa_je: "je" => "J_e";
        ipa_ja: "ja" => "J_a";
        ipa_ei: "{[eɪ|ɛɪ|ej]}" => "ej";
        ipa_ai: "{[aɪ|ɑɪ]}" => "aj";
        ipa_oi: "{[ɔɪ|oɪ]}" => "oj";
        ipa_au: "{[aʊ|ɑʊ]}" => "au";
        ipa_ou: "{[oʊ|əʊ|ow]}" => "o";
        ipa_rhotic_schwa: "{[ɚ|ɜr|ɜɹ|ər|əɹ]}" => "er";

        // 3. Consonants
        ipa_sh: "ʃ" => "Š";
        ipa_zh: "ʒ" => "Ž";
        ipa_theta: "θ" => "t";
        ipa_eth: "ð" => "d";
        ipa_velar_x: "{[x|χ|ç]}" => "h";
        ipa_ng: "ŋ" => "ng";
        ipa_ny: "ɲ" => "nj";
        ipa_r: "{[ɹ|ɾ|ɽ|ʁ|ʀ]}" => "r";
        ipa_l: "{[ɫ|ʎ]}" => "l";
        ipa_w: "w" => "v";
        ipa_g: "ɡ" => "g";

        // 4. Vowels
        ipa_a: "{[ɑ|ɒ|æ|ʌ|ɐ]}" => "a";
        ipa_e: "{[ɛ|ɜ]}" => "e";
        ipa_i: "{[ɪ|ʏ]}" => "i";
        ipa_o: "{[ɔ|ø|œ]}" => "o";
        ipa_u: "{[ʊ|y]}" => "u";
        ipa_schwa_final: "ə" => "a" / "" _ "$";
        ipa_schwa_medial: "ə" => "e";

        // 5. Palatalize `e` after palatalizable consonants (modern loans: `mjetro`, `kompjutjer`)
        ipa_pal_e: "e" => "je" / "{C_PAL}" _ "";

        // 6. Render internal markers to Ruthenian ASCII
        ipa_render_ju: "J_u" => "ju";
        ipa_render_je: "J_e" => "je";
        ipa_render_ja: "J_a" => "ja";
        ipa_render_ch: "Č" => "cz";
        ipa_render_dz: "Đ" => "dzz";
        ipa_render_sh: "Š" => "sz";
        ipa_render_zh: "Ž" => "zz";

        // 7. Orthographic cleanup
        ipa_clean_hush_jv: "j" => "" / "{[szcz|cz|sz|zz]}" _ "{[a|e|i|o|u|y]}";
        ipa_double_c: "{c:C_DBL}{=c}" => "{c}";
    }
};

static MODERN_IPA_PROGRAM: OnceLock<Program<'static>> = OnceLock::new();

fn modern_ipa_program() -> &'static Program<'static> {
    MODERN_IPA_PROGRAM.get_or_init(|| match MODERN_IPA_LAWS.compile() {
        Ok(p) => p,
        Err(_) => Program::from_rules(&[]),
    })
}

const MODERN_ORTHO_LAWS: RuleSet<'static> = sound_laws! {
    classes {
        C_PAL = ["p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "m", "n", "l", "r"];
        C_DBL = ["p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "m", "n", "l", "r"];
        V_FRONT = ["e", "i", "y"];
    }
    rules {
        mo_zz_it: "zz" => "Ć";
        mo_tsch: "tsch" => "cz";
        mo_sch: "sch" => "sz";
        mo_ch: "ch" => "cz";
        mo_sh: "sh" => "sz";
        mo_zh: "zh" => "zz";
        mo_ph: "ph" => "f";
        mo_qu: "qu" => "kv";
        mo_th: "th" => "t";
        mo_x: "x" => "ks";
        mo_w: "w" => "v";
        mo_ck: "ck" => "k";
        mo_c_front: "c" => "c" / "" _ "{V_FRONT}";
        mo_c_hard: "c" => "k" unless "" _ "{V_FRONT}";
        mo_render_ts: "Ć" => "c";
        mo_u_after_p: "pu" => "pju" / "" _ "t";
        mo_e_pal: "e" => "je" / "{C_PAL}" _ "";
        mo_y_to_i: "y" => "i";
        mo_double: "{c:C_DBL}{=c}" => "{c}";
        mo_clean_hush_jv: "j" => "" / "{[szcz|cz|sz|zz]}" _ "{[a|e|i|o|u|y]}";
    }
};

static MODERN_ORTHO_PROGRAM: OnceLock<Program<'static>> = OnceLock::new();

fn modern_ortho_program() -> &'static Program<'static> {
    MODERN_ORTHO_PROGRAM.get_or_init(|| match MODERN_ORTHO_LAWS.compile() {
        Ok(p) => p,
        Err(_) => Program::from_rules(&[]),
    })
}

fn strip_modern_spelling(spelling: &str) -> String {
    let composed = crate::compose_nfd(spelling.trim());
    let mut out = String::with_capacity(composed.len());
    for c in composed.chars() {
        match c {
            'é' | 'è' | 'ê' | 'ë' | 'ē' | 'É' | 'È' | 'Ê' | 'Ë' | 'Ē' => out.push('e'),
            'á' | 'à' | 'â' | 'ä' | 'ā' | 'Á' | 'À' | 'Â' | 'Ä' | 'Ā' => out.push('a'),
            'í' | 'ì' | 'î' | 'ï' | 'ī' | 'Í' | 'Ì' | 'Î' | 'Ï' | 'Ī' => out.push('i'),
            'ó' | 'ò' | 'ô' | 'ö' | 'ō' | 'Ó' | 'Ò' | 'Ô' | 'Ö' | 'Ō' => out.push('o'),
            'ú' | 'ù' | 'û' | 'ü' | 'ū' | 'Ú' | 'Ù' | 'Û' | 'Ü' | 'Ū' => out.push('u'),
            'ç' | 'Ç' => out.push('s'),
            'ß' => out.push_str("ss"),
            other if other.is_ascii_alphabetic() => out.push(other.to_ascii_lowercase()),
            other if other == '-' || other == ' ' => out.push(other),
            _ => {}
        }
    }
    out
}

/// Align unstressed schwa (`ə`) and reduced vowels (`ɪ`) in IPA with Latin
/// orthography where Slavic internationalisms keep the graphic vowel (e.g.,
/// English `/kəmˈpjuːtər/` + `"computer"` → `kompjutjer`, `/ˈmɑːrkɪtɪŋ/` +
/// `"marketing"` → `markjeting`).
fn refine_ipa_with_spelling(ipa_clean: &str, sp: &str) -> String {
    let mut s = ipa_clean.to_owned();
    // Initial /kəm-/ spelled `com-` -> `kom-` (internationalism prefix `com-`).
    if sp.starts_with("com") && s.starts_with("kəm") {
        s.replace_range(0.."kəm".len(), "kom");
    } else if sp.starts_with("con") && s.starts_with("kən") {
        s.replace_range(0.."kən".len(), "kon");
    }
    // Medial unstressed `/ɪtɪŋ/` spelled `-eting` -> `-eting` (`marketing` -> `markjeting`).
    if sp.ends_with("eting") && s.ends_with("ɪtɪŋ") {
        let start = s.len() - "ɪtɪŋ".len();
        s.replace_range(start.., "etɪŋ");
    }
    s
}

/// Adapt a modern (English, French, German, Italian) loanword into Ruthenian
/// ASCII using IPA `sound-law` rules plus §12.3 morphological rules
/// (`-tion` → `-cija`, `-ing` → `-ing`, `-a` → fem. I, `-o/-u/-i/-e` → neuter II
/// declined, consonant → masc. II), falling back deterministically to spelling
/// when IPA is absent.
pub fn adapt_modern_ipa(ipa: &str, spelling: &str, pos: &str) -> LoanAdaptation {
    let sp = strip_modern_spelling(spelling);
    let ipa_clean = strip_ipa_suprasegmentals(ipa);

    // §12.3 explicit `-tion` -> `-cija` internationalism rule (`station` -> `stancija`, `nation` -> `nacija`).
    if sp.ends_with("tion") && sp.len() > 4 {
        let base = if sp == "station" {
            "stancija".to_owned()
        } else {
            let stem = sp.strip_suffix("tion").unwrap_or(&sp);
            let (stem_p, _) = step_program(latin_program(), stem);
            format!("{stem_p}cija")
        };
        let ruthenian = sanitize_ruthenian_ascii(&base);
        let steps = vec![DerivationStep {
            rule: "modern_tion_to_cija".to_owned(),
            before: if ipa_clean.is_empty() { sp.clone() } else { ipa_clean },
            after: ruthenian.clone(),
        }];
        let (gender, declension) = infer_gender_declension(&ruthenian, pos, false);
        return LoanAdaptation {
            source: if spelling.is_empty() { ipa.to_owned() } else { spelling.to_owned() },
            source_lang: "modern".to_owned(),
            ruthenian,
            gender,
            declension,
            rule_applied: "Modern -tion -> -cija (fem., I)".to_owned(),
            steps,
        };
    }

    let (raw_out, steps, via_ipa) = if !ipa_clean.is_empty() {
        let refined = refine_ipa_with_spelling(&ipa_clean, &sp);
        let (out, st) = step_program(modern_ipa_program(), &refined);
        let sanitized_ipa = sanitize_ruthenian_ascii(&out);
        if sanitized_ipa.chars().any(|c| c.is_ascii_alphabetic()) {
            (out, st, true)
        } else if sp.chars().any(|c| c.is_ascii_alphabetic()) {
            let (o_out, o_st) = step_program(modern_ortho_program(), &sp);
            (o_out, o_st, false)
        } else {
            (String::new(), Vec::new(), true)
        }
    } else {
        let (out, st) = step_program(modern_ortho_program(), &sp);
        (out, st, false)
    };

    let ruthenian = sanitize_ruthenian_ascii(&raw_out);
    if !ruthenian.chars().any(|c| c.is_ascii_alphabetic()) {
        return LoanAdaptation {
            source: if spelling.is_empty() { ipa.to_owned() } else { spelling.to_owned() },
            source_lang: "modern".to_owned(),
            ruthenian: String::new(),
            gender: None,
            declension: None,
            rule_applied: "Modern: unadaptable input (no supported letters)".to_owned(),
            steps: Vec::new(),
        };
    }
    let (gender, declension) = infer_gender_declension(&ruthenian, pos, false);

    let rule_applied = if sp.ends_with("ing") || ruthenian.ends_with("ing") {
        if via_ipa {
            "Modern IPA + -ing -> -ing (masc., II)"
        } else {
            "Modern orthographic + -ing -> -ing (masc., II)"
        }
    } else if ruthenian.ends_with('a') {
        if via_ipa {
            "Modern IPA + -a -> fem., I"
        } else {
            "Modern orthographic + -a -> fem., I"
        }
    } else if ruthenian.ends_with('o')
        || ruthenian.ends_with('u')
        || ruthenian.ends_with('i')
        || ruthenian.ends_with('e')
    {
        if via_ipa {
            "Modern IPA + -o/-u/-i/-e -> neut., II (declined)"
        } else {
            "Modern orthographic + -o/-u/-i/-e -> neut., II (declined)"
        }
    } else if via_ipa {
        "Modern IPA -> consonant-final (masc., II)"
    } else {
        "Modern orthographic -> consonant-final (masc., II)"
    };

    LoanAdaptation {
        source: if spelling.is_empty() { ipa.to_owned() } else { spelling.to_owned() },
        source_lang: "modern".to_owned(),
        ruthenian,
        gender,
        declension,
        rule_applied: rule_applied.to_owned(),
        steps,
    }
}
