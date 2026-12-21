//! Proto-Slavic → Ruthenian (§2.6) diachronic `sound-law` compiler with
//! step-by-step derivation traces and minimal justified overrides.
//!
//! Internally, all phonological rules operate over single-scalar Slavic
//! phonemic symbols (`č š ž ŝ ć đ Ž x ě ǫ ę ъ ь ľ ň ř ś`) so cluster rules,
//! pleophony, and right-to-left iterative Havlík's law never collide with
//! multi-character Ruthenian ASCII digraphs (`cz sz zz szcz tcz dzz`). The
//! final rendering stage emits valid Ruthenian ASCII (§2.1–§2.6).

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use sound_law::{Program, RuleSet, sound_laws};

/// One firing rule in a step-by-step sound-law derivation trace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DerivationStep {
    pub rule: String,
    pub before: String,
    pub after: String,
}

/// The Ruthenian name of a sound law, by the family its rule belongs to. One
/// table serves the compiled articles and the live derivation tool.
pub fn sound_law_label(rule: &str) -> &'static str {
    let rule = rule.trim();
    let starts = |prefixes: &[&str]| prefixes.iter().any(|p| rule.starts_with(p));
    if rule == "havlik" {
        "Zakon Gavlika"
    } else if starts(&["strong_hard_jer"]) {
        "Siljnyj tvjerdyj jer"
    } else if starts(&["strong_soft_jer"]) {
        "Siljnyj mjagkij jer"
    } else if starts(&["weak_hard_jer"]) {
        "Slabyj tvjerdyj jer"
    } else if starts(&["weak_soft_jer"]) {
        "Slabyj mjagkij jer"
    } else if starts(&["tense_jer"]) {
        "Naprjazzennyj jer"
    } else if starts(&["liquid_jer", "syllabic_", "tautosyllabic_"]) {
        "Jer pri plavnom"
    } else if starts(&["yat_"]) {
        "Jatj v i"
    } else if starts(&["pleophony", "telt_"]) {
        "Polnoglasije"
    } else if starts(&["init_or_", "init_ol_", "liquid_metathesis"]) {
        "Mjetatjeza plavnyh"
    } else if starts(&["nasal_e"]) {
        "Nosovoj *e v ja"
    } else if starts(&["nasal_o"]) {
        "Nosovoj *o v u"
    } else if starts(&["additive_", "final_kt_tj", "kt_front"]) {
        "Refljeks *tj / *dj"
    } else if starts(&["cluster_", "tcz_to_szcz", "dzz_to_zzd"]) {
        "Soczetanija *stj / *zdj"
    } else if starts(&["velar_infinitive", "infinitive_", "render_inf"]) {
        "Infinitiv na -tj"
    } else if starts(&["init_ji"]) {
        "Naczaljnoje *ji v i"
    } else if starts(&["init_"]) {
        "Naczaljnoje *je v o"
    } else if starts(&["dl_tl"]) {
        "Uproszczenije *dl, *tl"
    } else if starts(&["gv_front", "kv_front", "second_palatalization"]) {
        "Vtoraja palatalizacija"
    } else if starts(&["first_palatalization"]) {
        "Pjervaja palatalizacija"
    } else if starts(&["labial_j", "sonorant_j", "fricative_j", "soft_son"]) {
        "Smjagczenije pjerjed j"
    } else if starts(&["dz_to_z"]) {
        "*dz v z"
    } else if rule == "render_je" {
        "Zapisj mjagkogo je"
    } else if rule == "render_ja" {
        "Zapisj mjagkogo ja"
    } else if starts(&["render_hush", "ch_to_x"]) {
        "Zapisj szipjaszczih i h"
    } else if starts(&["clean_"]) {
        "Orfograficzeskaja norma (§2)"
    } else if rule == "override" {
        "Normativnoje pravilo (§2.6)"
    } else {
        "Zvukovoj zakon"
    }
}

/// Complete trace of deriving a Ruthenian form from a Proto-Slavic etymon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DerivationTrace {
    pub input: String,
    pub normalized: String,
    pub output: String,
    pub steps: Vec<DerivationStep>,
    /// Present only when a documented etymological override applied.
    pub override_reason: Option<String>,
    /// Intermediate form rendered with the East Slavic non-Ukrainian yat
    /// reflex (`*ě → je/e`) for exact commuting-square Russian projection.
    pub russian_yat_form: String,
    /// True when the etymon contained at least one yat (`*ě`) that became `i`.
    pub has_yat: bool,
}

/// A documented, etymologically justified override for genuinely irregular or
/// spec-prescribed outcomes that cannot follow mechanically from §2.6 laws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PslOverride {
    pub normalized_proto: &'static str,
    pub ruthenian: &'static str,
    pub russian_yat_form: &'static str,
    pub reason: &'static str,
}

const PSL_OVERRIDES: &[PslOverride] = &[
    PslOverride {
        normalized_proto: "světja",
        ruthenian: "svjetcza",
        russian_yat_form: "svjetcza",
        reason: "RUTHENIAN.md §2.6 and §2.6a explicitly prescribe `svjetcza` (keeping root `svjet-` visible rather than Ukrainian yat-reflex `svitcza`).",
    },
    PslOverride {
        normalized_proto: "svěťa",
        ruthenian: "svjetcza",
        russian_yat_form: "svjetcza",
        reason: "Wiktionary spelling of *světja; RUTHENIAN.md §2.6 and §2.6a explicitly prescribe `svjetcza`.",
    },
    PslOverride {
        normalized_proto: "pьsati",
        ruthenian: "pisatj'",
        russian_yat_form: "pisatj",
        reason: "RUTHENIAN.md §6 cites the verb as `pisatj'` (class 6, `pisz-`), with the East Slavic root vowel of the present stem, not the mechanical `psatj`.",
    },
];

/// Return the checked-in table of justified Proto-Slavic overrides.
pub fn psl_overrides() -> &'static [PslOverride] {
    PSL_OVERRIDES
}

/// Normalize a Proto-Slavic headword (from Wiktionary `ProtoSlavic.jsonl` or
/// user input):
/// - strips leading `*` and surrounding whitespace,
/// - lowercases Unicode letters (including `Ž`, `Č`, `Š`, `Ě`, etc.),
/// - normalizes Cyrillic homoglyphs found in Wiktionary dumps (`а`→`a`, `о`→`o`, `р`→`p`, `е`→`e`, `с`→`s`, `х`→`x`),
/// - strips accent, tone, and length diacritics while preserving phonemic
///   `ě`, `ǫ`, `ę`, `ъ`, `ь`, `č`, `š`, `ž`, `ť`, `ď`, `ľ`, `ň`, `ř`, `ś`,
///   and combining syllabic ring `\u{0325}`.
pub fn normalize_psl(proto: &str) -> String {
    let trimmed = proto.trim().trim_start_matches('*');
    // Strip Wiktionary optional post-prepositional `(n)` (`vъ(n)`, `sъ(n)`, `kъ(n)` — not adopted per §1/§5.1).
    let trimmed = trimmed.strip_suffix("(n)").unwrap_or(trimmed);
    // Compose NFD base + combining pairs (e.g. e+030C->ě, e+0328->ę, o+0328->ǫ, d+030C->ď)
    // BEFORE stripping accent/tone/length marks.
    let composed = crate::compose_nfd(trimmed);
    let mut out = String::with_capacity(composed.len());

    for ch in composed.chars() {
        // Skip combining accent / tone / length marks, but keep U+0325 (syllabic ring below).
        if matches!(
            ch as u32,
            0x0300 | 0x0301 | 0x0302 | 0x0303 | 0x0304 | 0x0306 | 0x030B | 0x030F | 0x0311
        ) {
            continue;
        }
        if ch == '\u{0325}' {
            out.push(ch);
            continue;
        }

        // Map Cyrillic visual confusables & precomposed accented Proto-Slavic vowels.
        let mapped =
            match ch {
                // Cyrillic homoglyphs attested in ProtoSlavic.jsonl (`ěsninа`, `роlъ vъtora`)
                'а' | 'А' => 'a',
                'е' | 'Е' => 'e',
                'о' | 'О' => 'o',
                'р' | 'Р' => 'p',
                'с' | 'С' => 's',
                'х' | 'Х' => 'x',
                'і' | 'І' => 'i',
                // Precomposed Proto-Slavic accented / long vowels
                'á' | 'à' | 'â' | 'ã' | 'ā' | 'ă' | 'ȁ' | 'ȃ' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ā' => {
                    'a'
                }
                'é' | 'è' | 'ê' | 'ẽ' | 'ē' | 'ĕ' | 'ȅ' | 'ȇ' | 'É' | 'È' | 'Ê' | 'Ẽ' | 'Ē' => {
                    'e'
                }
                'í' | 'ì' | 'î' | 'ĩ' | 'ī' | 'ĭ' | 'ȉ' | 'ȋ' | 'Í' | 'Ì' | 'Î' | 'Ĩ' | 'Ī' => {
                    'i'
                }
                'ó' | 'ò' | 'ô' | 'õ' | 'ō' | 'ŏ' | 'ő' | 'ȍ' | 'ȏ' | 'Ó' | 'Ò' | 'Ô' | 'Õ'
                | 'Ō' => 'o',
                'ú' | 'ù' | 'û' | 'ũ' | 'ū' | 'ŭ' | 'ű' | 'ȕ' | 'ȗ' | 'Ú' | 'Ù' | 'Û' | 'Ũ'
                | 'Ū' => 'u',
                'ý' | 'ỳ' | 'ŷ' | 'ỹ' | 'ȳ' | 'Ý' | 'Ỳ' | 'Ŷ' | 'Ỹ' | 'Ȳ' => 'y',
                'ǭ' | 'Ǭ' | 'Ǫ' => 'ǫ',
                'Ę' => 'ę',
                'Ě' => 'ě',
                'Č' => 'č',
                'Š' => 'š',
                'Ž' => 'ž',
                'Ť' => 'ť',
                'Ď' => 'ď',
                'Ľ' => 'ľ',
                'Ň' => 'ň',
                'Ř' => 'ř',
                'Ś' => 'ś',
                'ŕ' | 'Ŕ' => 'r',
                'ĺ' | 'Ĺ' => 'l',
                'ǹ' | 'Ǹ' => 'n',
                'Ъ' => 'ъ',
                'Ь' => 'ь',
                other => {
                    if other.is_ascii_uppercase() {
                        other.to_ascii_lowercase()
                    } else {
                        other
                    }
                }
            };
        out.push(mapped);
    }

    out
}

/// Ordered Common Slavic → East Slavic → Ruthenian (§2.6) sound-law rules.
///
/// Internal symbols used before the final ASCII rendering rules:
/// - `ŝ` = `szcz` (`*stj`/`*skj`/`*sť`/`*šč`)
/// - `Ž` = `zzdzz` (`*zdj`/`*zgj`/`*zď`/`*ždž`)
/// - `ć` = additive `tcz` (`*tj`/`*ť`/`*kt` before front vowel)
/// - `đ` = additive `dzz` (`*dj`/`*ď`)
/// - `Ä` = iotated `ja` (from `*ę` after non-hushing)
/// - `Ъ` / `Ь` = strong hard / soft jer (Havlík's law)
/// - `ᵂ` / `ᵽ` = weak hard / soft jer (Havlík's law)
pub const PSL_LAWS: RuleSet<'static> = sound_laws! {
    classes {
        C = [
            "p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "c", "x",
            "m", "n", "l", "r", "j",
            "č", "š", "ž", "ŝ", "ć", "đ", "Ž",
            "ľ", "ň", "ř", "ś"
        ];
        C_NO_J = [
            "p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "c", "x",
            "m", "n", "l", "r",
            "č", "š", "ž", "ŝ", "ć", "đ", "Ž",
            "ľ", "ň", "ř", "ś"
        ];
        C_NOT_HUSH = [
            "p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "c", "x",
            "m", "n", "l", "r", "ľ", "ň", "ř", "ś"
        ];
        HUSH = ["č", "š", "ž", "ŝ", "ć", "đ", "Ž"];
        HUSH_OR_J = ["č", "š", "ž", "ŝ", "ć", "đ", "Ž", "j"];
        HUSH_OR_C = ["č", "š", "ž", "ŝ", "ć", "đ", "Ž", "c", "j"];
        LABIAL = ["p", "b", "v", "m"];
        LIQUID = ["l", "r"];
        SOFT_SON = ["ľ", "ň", "ř", "ś"];
        V_FULL = ["a", "e", "i", "o", "u", "y", "ě", "ǫ", "ę", "Ä"];
        V_FRONT = ["e", "i", "ě", "ę"];
        V_PLAIN = ["a", "e", "i", "o", "u", "y", "Ä"];
        V_BACK = ["a", "o", "u"];
        JER = ["ъ", "ь"];
        NEXT_SYL = ["a", "e", "i", "o", "u", "y", "ě", "Ä", "Ъ", "Ь", "ᵂ", "ᵽ", "ᵴ"];
        // Non-vowel word-internal consonants for Havlík's law syllable scan
        // (deliberately excludes space and hyphen so multi-word entries scan per word).
        NON_V = [
            "p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "c", "x",
            "m", "n", "l", "r", "j",
            "č", "š", "ž", "ŝ", "ć", "đ", "Ž",
            "ľ", "ň", "ř", "ś"
        ];
        VOICED_OBST = ["b", "d", "g", "z", "ž", "đ", "Ž"];
        SOFT_KEEP_BEFORE = ["k", "g", "b", "m", "n", "p", "s", "t", "v", "z", "c", "č", "š", "ž"];
        PALATALIZABLE_C = ["p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "x", "m", "n", "l", "r"];
        PALATALIZABLE_OR_HUSH = [
            "p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "x", "m", "n", "l", "r",
            "č", "š", "ž", "ŝ", "ć", "đ", "Ž"
        ];
        BACK_OR_CONS = [
            "a", "o", "u", "y",
            "p", "b", "t", "d", "k", "g", "f", "v", "s", "z", "c", "x",
            "m", "n", "l", "r", "č", "š", "ž", "ŝ", "ć", "đ", "Ž"
        ];
    }
    maps {
        SOFT_BASE = [
            "ľ" => "l",
            "ň" => "n",
            "ř" => "r",
            "ś" => "s"
        ];
        SON_J = [
            "n" => "ň",
            "l" => "ľ",
            "r" => "ř"
        ];
        FRIC_J = [
            "s" => "š",
            "z" => "ž",
            "x" => "š"
        ];
        RENDER_HUSH = [
            "č" => "cz",
            "š" => "sz",
            "ž" => "zz",
            "ŝ" => "szcz",
            "ć" => "tcz",
            "đ" => "dzz",
            "Ž" => "zzdzz",
            "x" => "h"
        ];
    }
    agreements {
        // Havlík's Law: jer before weak jer (ᵂ/ᵽ/ᵴ) -> strong (Ъ/Ь);
        // jer before full vowel, strong jer, or word end ("") -> weak (ᵂ/ᵽ).
        HAVLIK = [
            ("ъ", "ᵂ") => "Ъ", ("ъ", "ᵽ") => "Ъ", ("ъ", "ᵴ") => "Ъ",
            ("ь", "ᵂ") => "Ь", ("ь", "ᵽ") => "Ь", ("ь", "ᵴ") => "Ь",
            ("ъ", "a") => "ᵂ", ("ъ", "e") => "ᵂ", ("ъ", "i") => "ᵂ", ("ъ", "o") => "ᵂ",
            ("ъ", "u") => "ᵂ", ("ъ", "y") => "ᵂ", ("ъ", "ě") => "ᵂ", ("ъ", "Ä") => "ᵂ",
            ("ъ", "Ъ") => "ᵂ", ("ъ", "Ь") => "ᵂ", ("ъ", "") => "ᵂ",
            ("ь", "a") => "ᵽ", ("ь", "e") => "ᵽ", ("ь", "i") => "ᵽ", ("ь", "o") => "ᵽ",
            ("ь", "u") => "ᵽ", ("ь", "y") => "ᵽ", ("ь", "ě") => "ᵽ", ("ь", "Ä") => "ᵽ",
            ("ь", "Ъ") => "ᵽ", ("ь", "Ь") => "ᵽ", ("ь", "") => "ᵽ",
        ];
    }
    rules {
        // 1. Input normalization inside sound-law
        ch_to_x: "ch" => "x";
        syllabic_r: "r\u{0325}" => "ьr";
        syllabic_l: "l\u{0325}" => "ьl";
        syllabic_n: "n\u{0325}" => "ьn";

        // 2. East Slavic 2nd palatalization across v, and dz -> z (§2.4)
        kv_front: "kv" => "cv" / "" _ "{V_FRONT}";
        gv_front: "gv" => "zv" / "" _ "{V_FRONT}";
        dz_to_z: "dz" => "z";

        // 3. Consonant-cluster iotation & velar infinitives (before *tj/*dj)
        cluster_stj: "{[stj|skj|sť|šč]}" => "ŝ";
        cluster_zdj: "{[zdj|zgj|zď|ždž]}" => "Ž";
        velar_infinitive: "{[kti|gti|ťi]}" => "čᵴ" / "" _ "$";
        // Word-final *ktь / *ťь (*noťь -> noczj, *peťь -> pjeczj, *moťь -> moczj, §3.6)
        final_kt_tj_jer: "{[kt|ť|tj]}" => "č" / "" _ "ь$";
        additive_tj: "{[tj|ť]}" => "ć";
        additive_dj: "{[dj|ď]}" => "đ";
        kt_front: "kt" => "ć" / "" _ "{V_FRONT}";
        labial_j: "{c:LABIAL}j" => "{c}ľ";
        sonorant_j: "{c:[n|l|r]}j" => "{c|SON_J}";
        fricative_j: "{c:[s|z|x]}j" => "{c|FRIC_J}";

        // 4. East Slavic initial *jь- > i- and *(j)e- > o- before C + front vowel (§2.6)
        init_ji_to_i: "jь" => "i" / "^" _ "{C}";
        init_je_to_o: "{[je|e]}" => "o" / "^" _ "{C_NOT_HUSH}{V_FRONT}";

        // 5. Initial *orT- / *olT- metathesis -> roT- / loT-
        init_or_metathesis: "or" => "ro" / "^" _ "{C}";
        init_ol_metathesis: "ol" => "lo" / "^" _ "{C}";

        // 6. East Slavic pleophony (*TorT, *TolT, *TelT, *TerT — §2.6)
        pleophony_tort: "o{l:LIQUID}" => "o{l}o" / "{C}" _ "{C}";
        pleophony_telt_hush: "el" => "elo" / "{HUSH}" _ "{C}";
        pleophony_telt: "el" => "olo" / "{C_NOT_HUSH}" _ "{C}";
        pleophony_tert: "er" => "ere" / "{C}" _ "{C}";

        // 7. Tautosyllabic liquid + jer (*ČьlT -> ČelT, *TъlT/*TьlT -> TolT, *TъrT -> TorT, *TьrT -> TjerT)
        // and *CľьvV -> CľevV (*pľьvati -> pljevatj, *bľьvati -> bljevatj)
        liquid_jer_v: "ľьv" => "ľev" / "" _ "{V_FULL}";
        tautosyllabic_hush_il: "ьl" => "el" / "{HUSH}" _ "{C}";
        tautosyllabic_ul: "{[ъl|ьl]}" => "ol" / "{C}" _ "{C}";
        tautosyllabic_ur: "ъr" => "or" / "{C}" _ "{C}";
        tautosyllabic_ir: "ьr" => "er" / "{C}" _ "{C}";

        // 8. East Slavic cluster simplification (*dl, *tl -> l — §2.6)
        dl_tl_to_l: "{[dl|tl]}" => "l";

        // 9. Denasalization (*ǫ -> u, *ę -> ja / a after hushing — §2.6)
        nasal_o: "ǫ" => "u";
        nasal_e_after_hush: "ę" => "a" / "{HUSH_OR_J}" _ "";
        nasal_e_after_soft: "ę" => "a" / "{SOFT_SON}" _ "";
        nasal_e: "ę" => "Ä";
        // Backing of *ě -> a after hushing consonants (NOT after j: *jěxati stays jě-)
        yat_after_hush: "ě" => "a" / "{HUSH}" _ "";

        // 10. Tense jers before j + jer (long adjective endings -ъjь / -ьjь)
        tense_jer_back: "ъ" => "y" / "" _ "j{JER}";
        tense_jer_front: "ь" => "i" / "" _ "j{JER}";

        // 11. Havlík's Law (right-to-left iterative strong/weak jer classification)
        havlik[rtl, iterative]: "{j:JER}" => "{j|HAVLIK[n]}" / "" _ "{gap:NON_V*}{n:NEXT_SYL?}";
        strong_hard_jer: "Ъ" => "o";
        strong_soft_jer: "Ь" => "e";
        // Weak hard jer before j + vowel survives as Ruthenian hard-sign separator `'` (*obъjězdъ -> ob'jizd)
        weak_hard_jer_before_j: "ᵂ" => "'" / "{C_NO_J}" _ "j";
        weak_hard_jer: "ᵂ" => "";

        // 12. Infinitive reduction (§7.3: Class-5 / monosyllabic -ěti -> -jetj;
        //     other -ti -> -tj after vowel; -sti stays -sti)
        infinitive_eti: "ěti" => "etᵽ" / "" _ "$";
        infinitive_ti: "ti" => "tᵽ" / "{V_FULL}" _ "$";

        // 13. Yat reflex (*ě -> i — Ukrainian reflex, §2.6)
        yat_to_i: "ě" => "i";

        // 14. Post-jer voicing assimilation on s + voiced obstruent (e.g. *sъdorvъ -> zdorov)
        s_voicing_zdorov: "s" => "z" / "^" _ "dorov";

        // 15. Resolve weak soft jer ᵽ
        // Keep softness before j + vowel first (*orǫžьje -> oruzzjje, *kopьje -> kopjje, *sъčęstьje -> szczęstjje)
        weak_soft_jer_before_j: "ᵽ" => "j" / "{C_NO_J}" _ "j";
        // Drop after vowels, c, or j (never take final soft sign)
        weak_soft_jer_after_v: "ᵽ" => "" / "{V_PLAIN}" _ "";
        weak_soft_jer_after_c_j: "ᵽ" => "" / "{[c|j]}" _ "";
        // Word-final soft sign after palatalizable or hushing consonants
        // (*pętь -> pjatj, *dьnь -> djenj, *noťь/*nočь -> noczj, *myšь -> myszj, §3.2/§3.6)
        weak_soft_jer_final: "ᵽ" => "j" / "{PALATALIZABLE_OR_HUSH}" _ "$";
        // Drop medial weak soft jers after hushing consonants (§3.8 rule 2a: no j before V/C)
        weak_soft_jer_after_hush_medial: "ᵽ" => "" / "{HUSH}" _ "";
        // Keep medial soft sign after l before consonant (*tolьko -> toljko, *bolьnъ -> boljn)
        weak_soft_jer_medial_l: "ᵽ" => "j" / "{[l|ľ]}" _ "{SOFT_KEEP_BEFORE}";
        // Drop remaining medial weak soft jers (*bьrati -> bratj, *sьrdьce -> sjerdcje, *sъlnьce -> solncje)
        weak_soft_jer_medial_drop: "ᵽ" => "";

        // 16. Resolve precomposed soft sonorants (ľ, ň, ř, ś)
        soft_son_before_front: "{s:SOFT_SON}" => "{s|SOFT_BASE}" / "" _ "{[e|i|Ä]}";
        soft_son_before_back: "{s:SOFT_SON}{v:V_BACK}" => "{s|SOFT_BASE}j{v}";
        soft_son_before_y: "{s:SOFT_SON}y" => "{s|SOFT_BASE}i";
        soft_son_final: "{s:SOFT_SON}" => "{s|SOFT_BASE}j" / "" _ "$";
        soft_son_before_j: "{s:SOFT_SON}" => "{s|SOFT_BASE}" / "" _ "j";
        soft_son_before_c: "{s:SOFT_SON}" => "{s|SOFT_BASE}" / "" _ "{C}";

        // 17. Render to Ruthenian ASCII (§2.1–§2.3)
        // `e` stays bare `e` after hushing consonants and after `j`; becomes `je` elsewhere
        render_je: "e" => "je" unless "{HUSH_OR_J}" _ "";
        render_ja: "Ä" => "ja";
        render_hush_and_x: "{h:[č|š|ž|ŝ|ć|đ|Ž|x]}" => "{h|RENDER_HUSH}";
        render_inf_soft_j: "ᵴ" => "j";

        // 18. Orthographic cleanup matching `ruthenian-orthography`
        // No `j` before a vowel after hushing consonants (§2.2, §3.8 rule 2)
        clean_hush_jv: "j" => "" / "{[szcz|cz|sz|zz]}" _ "{[a|e|i|o|u|y]}";
        // No `j` after `c` before vowel or word-finally
        clean_c_j_final: "j" => "" / "c" _ "$";
        // Collapse accidental triple/double j (preserve `jje`/`jja`/`jju` after consonant for `-ьje`)
        clean_jjj: "jjj" => "jj";
        clean_jj_end: "jj" => "j" / "" _ "$";
        clean_jj_before_c: "jj" => "j" / "" _ "{[p|b|t|d|k|g|f|v|s|z|c|h|m|n|l|r]}";
        clean_jj_after_v: "jj" => "j" / "{[a|e|i|o|u|y]}" _ "";
    }
};

static PSL_PROGRAM: OnceLock<Program<'static>> = OnceLock::new();

/// Return the compiled Proto-Slavic → Ruthenian `sound-law` program.
pub fn psl_program() -> &'static Program<'static> {
    PSL_PROGRAM.get_or_init(|| match PSL_LAWS.compile() {
        Ok(p) => p,
        Err(_) => Program::from_rules(&[]),
    })
}

/// Insert Ruthenian orthographic separators `'` only if a sequence would be
/// rejected or misread by `ruthenian_orthography::Ruthenian::parse`, and strip
/// any characters outside the Ruthenian ASCII alphabet.
pub(crate) fn sanitize_ruthenian_ascii(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c == '\'' || c == ' ' || c == '-' {
            out.push(c);
        } else if c.is_ascii_alphabetic() {
            let lc = c.to_ascii_lowercase();
            match lc {
                'q' => out.push('k'),
                'w' => out.push('v'),
                'x' => out.push_str("ks"),
                _ => out.push(c),
            }
        }
    }
    // Collapse any repeated apostrophes and trim leading apostrophes.
    let mut cleaned = String::with_capacity(out.len());
    let mut prev_sep = false;
    for c in out.chars() {
        if c == '\'' {
            if !prev_sep && !cleaned.is_empty() {
                cleaned.push(c);
                prev_sep = true;
            }
        } else {
            cleaned.push(c);
            prev_sep = false;
        }
    }
    cleaned
}

fn step_program_with_yat_fork(
    program: &'static Program<'static>,
    normalized: &str,
) -> (String, String, bool, Vec<DerivationStep>) {
    let mut current = normalized.to_owned();
    let mut steps = Vec::new();
    let mut has_yat = false;
    let mut pre_yat_snapshot: Option<String> = None;
    let mut yat_rule_idx: Option<usize> = None;

    let rules = program.rules();
    for (idx, rule) in rules.iter().enumerate() {
        if rule.name.as_ref() == "yat_to_i" {
            has_yat = current.contains('ě');
            if has_yat {
                pre_yat_snapshot = Some(current.replace('ě', "e"));
                yat_rule_idx = Some(idx);
            }
        }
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

    let output = sanitize_ruthenian_ascii(&current);
    let russian_yat_form = match (pre_yat_snapshot, yat_rule_idx) {
        (Some(mut ru_cur), Some(idx)) => {
            for rule in rules.get((idx + 1)..).unwrap_or(&[]) {
                let single = Program::from_rules(std::slice::from_ref(rule));
                ru_cur = single.apply(&ru_cur);
            }
            sanitize_ruthenian_ascii(&ru_cur)
        }
        _ => output.clone(),
    };

    (output, russian_yat_form, has_yat, steps)
}

/// Mechanically derive a Ruthenian form from Proto-Slavic without applying overrides.
pub fn derive_psl_mechanical(proto: &str) -> DerivationTrace {
    let normalized = normalize_psl(proto);
    let (output, russian_yat_form, has_yat, steps) =
        step_program_with_yat_fork(psl_program(), &normalized);
    DerivationTrace {
        input: proto.to_owned(),
        normalized,
        output,
        steps,
        override_reason: None,
        russian_yat_form,
        has_yat,
    }
}

/// Derive a Ruthenian form from a Proto-Slavic etymon using the §2.6 `sound-law`
/// rules, stepping through `Program::rules()` for a full trace, and applying a
/// documented override only when explicitly listed in [`psl_overrides`].
pub fn derive_psl(proto: &str) -> DerivationTrace {
    let mut trace = derive_psl_mechanical(proto);
    if let Some(ov) = PSL_OVERRIDES
        .iter()
        .find(|o| o.normalized_proto == trace.normalized)
    {
        let before = trace.output.clone();
        if before != ov.ruthenian {
            trace.steps.push(DerivationStep {
                rule: "override".to_owned(),
                before,
                after: ov.ruthenian.to_owned(),
            });
        }
        trace.output = ov.ruthenian.to_owned();
        trace.russian_yat_form = ov.russian_yat_form.to_owned();
        trace.override_reason = Some(ov.reason.to_owned());
    }
    trace
}
