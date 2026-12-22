//! Stupjeni glasnogo v praslavjanskom korjenji.
//!
//! Staryj korjenj nje jest `tek` ili `tok`, a `t_k` s mjestom dlja glasnogo.
//! Glasnyj vybirajet slovoobrazovanije: glagol `*tekti` imjejet `e`, a slova
//! `*tokъ` i `*točiti` imjut `o`. Sjej modulj strojit taky slova iz odinogo
//! korjenja. On nje znajet, jest li slovo zasvjedjetjeljstvovano.
//!
//! | Glasnyj korjenjego | Vtoraja stupjenj | Primjer |
//! |---|---|---|
//! | `e` | `o` | `*nesti` → `*nositi` |
//! | `ę` | `ǫ` | `*gręzti` → `*grǫziti` |
//! | `ě` iz dolgogo `*ē` | `a` | `*lězti` → `*laziti` |
//! | `ě` iz diftongogo | nje jest | `*věděti` |

use serde::{Deserialize, Serialize};

use crate::psl::{DerivationStep, normalize_psl};

/// Istocznik jatjego. Pismo praslavjanskogo slovogo jego nje pokazyvajet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum YatSource {
    /// Dolgoje `*ē`: `*lēź-` → `*lězti`.
    LongE,
    /// Diftong: `*waid-` → `*věděti`.
    Diphthong,
    /// Istocznik nje jest izvjestjen.
    Unknown,
}

/// Czitajet istocznik jatjego iz baltoslavjanskoj formy.
///
/// ```
/// use slovnik_phonology::{YatSource, yat_source};
/// assert_eq!(yat_source("*lḗˀźtei"), YatSource::LongE);
/// assert_eq!(yat_source("*waistei"), YatSource::Diphthong);
/// assert_eq!(yat_source("*sektei"), YatSource::Unknown);
/// ```
pub fn yat_source(balto_slavic: &str) -> YatSource {
    // The infinitive ending is itself a diphthong and says nothing of the root.
    let root = balto_slavic.strip_suffix("tei").unwrap_or(balto_slavic);
    let mut previous = ' ';
    for c in root.chars() {
        let c = match c {
            'ē' | 'ḗ' | 'ḕ' => return YatSource::LongE,
            'á' | 'à' | 'ã' => 'a',
            'é' | 'è' | 'ẽ' => 'e',
            'í' | 'ì' => 'i',
            // Accent and glottal marks stand between the two halves (`*skáiˀd-`).
            '\u{0300}'..='\u{036F}' | 'ˀ' | 'ʔ' => continue,
            other => other,
        };
        if c == 'i' && matches!(previous, 'a' | 'e' | 'o') {
            return YatSource::Diphthong;
        }
        previous = c;
    }
    YatSource::Unknown
}

/// Slovo na vtoroj stupjeni glasnogo i vsje szagi k jemu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GradeWord {
    /// Praslavjanskaja forma so zvjezdoczkoj.
    pub proto: String,
    /// Suffiks: `-ъ` ili `-iti`.
    pub affix: String,
    /// Istina dlja glagola, lozz dlja suszczestvitjeljnogo.
    pub verb: bool,
    /// Praslavjanskije szagi po porjadoku.
    pub steps: Vec<DerivationStep>,
}

/// Praslavjanskije glasnyje.
const VOWELS: &str = "aeiouyěęǫъь";

/// Strojit slova na vtoroj stupjeni ot osnovy na soglasnyj. Osnova s drugym
/// czislom glasnyh ili bjez soglasnogo v konjeci nje dajet niczego.
///
/// ```
/// use slovnik_phonology::{YatSource, grade_words};
/// let words = |stem: &str, yat| -> Vec<String> {
///     grade_words(stem, yat).into_iter().map(|w| w.proto).collect()
/// };
/// assert_eq!(words("tek", YatSource::Unknown), ["*tokъ", "*točiti"]);
/// assert_eq!(words("lěz", YatSource::LongE), ["*lazъ", "*laziti"]);
/// assert!(words("věd", YatSource::Diphthong).is_empty());
/// ```
pub fn grade_words(stem: &str, yat: YatSource) -> Vec<GradeWord> {
    let stem = normalize_psl(stem);
    let stem = stem.trim_end_matches('-');
    let mut vowels = stem.char_indices().filter(|(_, c)| VOWELS.contains(*c));
    let (Some((at, vowel)), None) = (vowels.next(), vowels.next()) else {
        return Vec::new();
    };
    let (onset, rest) = stem.split_at(at);
    let coda = rest.trim_start_matches(vowel);
    let (rule, grade) = match (vowel, yat) {
        ('e', _) => ("ablaut_e_o", 'o'),
        ('ę', _) => ("ablaut_nasal", 'ǫ'),
        ('ě', YatSource::LongE) => ("ablaut_yat_a", 'a'),
        _ => return Vec::new(),
    };
    if coda.is_empty() {
        return Vec::new();
    }
    let graded = format!("{onset}{grade}{coda}");
    // `č`, `ž` and `š` arose before the front vowel; before a back one the velar stays.
    let hard = match onset.chars().last() {
        Some('č') => Some('k'),
        Some('ž') => Some('g'),
        Some('š') => Some('x'),
        _ => None,
    };
    let root = match (hard, onset.char_indices().last()) {
        (Some(velar), Some((cut, _))) => {
            let (head, _) = onset.split_at(cut);
            format!("{head}{velar}{grade}{coda}")
        }
        _ => graded.clone(),
    };
    let step = |rule: &str, before: &str, after: &str| DerivationStep {
        rule: rule.to_owned(),
        before: before.to_owned(),
        after: after.to_owned(),
    };
    [("ъ", false), ("iti", true)]
        .into_iter()
        .map(|(affix, verb)| {
            let mut steps = vec![step(rule, stem, &graded)];
            if root != graded {
                steps.push(step("ablaut_velar", &graded, &root));
            }
            let joined = format!("{root}{affix}");
            steps.push(step("affix", &root, &joined));
            let soft = if verb {
                first_palatalization(&root)
            } else {
                root.clone()
            };
            let word = format!("{soft}{affix}");
            if word != joined {
                steps.push(step("first_palatalization", &joined, &word));
            }
            GradeWord {
                proto: format!("*{word}"),
                affix: format!("-{affix}"),
                verb,
                steps,
            }
        })
        .collect()
}

/// Pjervaja palatalizacija posljednogo soglasnogo pjerjed pjerjednym glasnym.
fn first_palatalization(root: &str) -> String {
    for (from, to) in [('k', 'č'), ('g', 'ž'), ('x', 'š')] {
        if let Some(head) = root.strip_suffix(from) {
            return format!("{head}{to}");
        }
    }
    root.to_owned()
}

#[cfg(test)]
mod tests {
    use super::{YatSource, grade_words, yat_source};
    use crate::derive_psl;

    #[test]
    fn grades_reach_ruthenian_through_the_sound_laws() {
        for (stem, yat, noun, verb) in [
            ("tek", YatSource::Unknown, "tok", "toczitj"),
            ("nes", YatSource::Unknown, "nos", "nositj"),
            ("ved", YatSource::Unknown, "vod", "voditj"),
            ("vert", YatSource::Unknown, "vorot", "vorotitj"),
            ("lěz", YatSource::LongE, "laz", "lazitj"),
            ("čes", YatSource::Unknown, "kos", "kositj"),
        ] {
            let words = grade_words(stem, yat);
            let qru: Vec<_> = words.iter().map(|w| derive_psl(&w.proto).output).collect();
            assert_eq!(qru, [noun, verb], "{stem}");
        }
    }

    #[test]
    fn only_alternating_vowels_make_grades() {
        for stem in ["", "-", "sta", "pi", "nesti", "bi", "klad", "sěk"] {
            assert!(grade_words(stem, YatSource::Unknown).is_empty(), "{stem}");
        }
    }

    #[test]
    fn the_ending_does_not_look_like_a_root_diphthong() {
        assert_eq!(yat_source("*sḗˀstei"), YatSource::LongE);
        assert_eq!(yat_source("*skáiˀdīˀtei"), YatSource::Diphthong);
        assert_eq!(yat_source("*tektei"), YatSource::Unknown);
    }
}
