//! Productive, not necessarily attested, formations (§8). Affix meaning
//! describes the operation, not a dictionary definition of its result.
use crate::Pos::{self, *};
use ruthenian_core::spelling::{Palatal, join, mutate_present_stem, palatalize};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const DEVERBAL: &[(&str, &str)] = &[
    ("nije", "action"),
    ("tjelj", "agent"),
    ("tjeljstvo", "activity of the agent"),
    ("tjeljka", "female agent"),
    ("ba", "concrete action"),
    ("ok", "single instance"),
    ("lo", "instrument"),
];
const NOMINAL: &[(&str, &str)] = &[
    ("ostj", "abstract quality"),
    ("stvo", "collective"),
    ("nik", "person concerned with"),
    ("ica", "female or thing"),
    ("ka", "female or diminutive"),
    ("jec", "member"),
    ("iszcze", "place or augmentative"),
    ("ok", "diminutive"),
    ("jek", "diminutive"),
    ("cze", "diminutive"),
];
const ADJECTIVAL: &[(&str, &str)] = &[
    ("n", "related to"),
    ("sk", "of a place or people"),
    ("ov", "belonging to"),
    ("in", "belonging to"),
    ("liv", "inclined to"),
    ("at", "provided with"),
    ("jenn", "made of"),
];
const VERBAL: &[(&str, &str)] = &[
    ("ova", "do or be"),
    ("i", "cause"),
    ("nu", "once"),
    ("a", "durative"),
    ("yva", "secondary imperfective"),
];
const VERB_PREFIXES: &[(&str, &str)] = &[
    ("po", "perfective"),
    ("na", "onto, a quantity"),
    ("za", "behind, beginning"),
    ("pri", "arrival"),
    ("pjerje", "across, again"),
    ("vy", "out"),
    ("do", "completion"),
    ("ot", "away"),
    ("pod", "under"),
    ("nad", "over"),
    ("raz", "apart"),
    ("s", "together, down"),
    ("u", "away, completion"),
    ("v", "into"),
    ("iz", "out of"),
    ("pro", "through"),
];
const OTHER_PREFIXES: &[(&str, &str)] = &[
    ("nje", "negation"),
    ("bjez", "without"),
    ("so", "together"),
    ("pra", "ancestral"),
    ("naj", "superlative"),
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DerivedWord {
    pub word: String,
    pub pos: Pos,
    pub gloss: String,
    pub rule: String,
    pub step: usize,
    pub source: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Segmentation {
    pub prefix: String,
    pub root: String,
    pub suffix: String,
}

fn strip<'a>(w: &'a str, endings: &[&str]) -> &'a str {
    endings.iter().find_map(|e| w.strip_suffix(e)).unwrap_or(w)
}
fn stem(w: &str, pos: Pos) -> &str {
    match pos {
        Noun => strip(w, &["ja", "je", "a", "o", "j"]),
        Adjective => strip(w, &["yj", "ij"]),
        Verb => strip(w, &["tj"]),
        _ => w,
    }
}

/// Accept citation forms or roots. A bare soft root must retain its final j.
pub fn compound(left: &str, right: &str) -> String {
    if left.is_empty() {
        return right.into();
    }
    if right.is_empty() {
        return left.into();
    }
    let left = left.trim_end_matches(['\'', '-']).to_lowercase();
    let left = stem(&left, Adjective);
    let s = stem(left, Noun);
    let soft = ["j", "je", "ja"].iter().any(|e| left.ends_with(e))
        || ["cz", "sz", "zz"].iter().any(|e| s.ends_with(e));
    format!("{}{right}", join(s, if soft { "je" } else { "o" }))
}

fn suffix_word(s: &str, source: Pos, target: Pos, suffix: &str) -> String {
    let base = if source == Verb {
        let root = strip(s, &["ova", "je", "i", "a"]);
        match suffix {
            "ba" => format!("{root}j"),
            "ok" | "ova" | "i" | "a" if root.ends_with('y') => format!("{root}j"),
            "yva" if root.ends_with('y') => strip(root, &["y"]).into(),
            "ok" | "yva" | "ova" | "i" | "nu" | "a" => root.to_owned(),
            "nije"
                if s.ends_with('i') && s.chars().filter(|&c| "aeiouy".contains(c)).count() > 1 =>
            {
                join(&mutate_present_stem(strip(s, &["i"])), "je")
            }
            _ => s.to_owned(),
        }
    } else {
        match (s, suffix) {
            // These example-specific allomorphs (§8) are not general vowel loss.
            (_, "sk" | "stvo") if s.ends_with("ss") => strip(s, &["s"]).into(),
            ("otjec", "ov") => "otc".into(),
            ("okn", "cze") => "okon".into(),
            ("dvig", "nu") => "dvi".into(),
            (_, "stvo" | "nik" | "ka" | "ica" | "jec" | "iszcze" | "jek" | "jenn" | "i") => {
                palatalize(s, Palatal::First)
            }
            _ => s.to_owned(),
        }
    };
    let formed = join(&base, suffix);
    match target {
        Adjective if !matches!(suffix, "ov" | "in") => format!("{formed}yj"),
        Verb => format!("{formed}tj"),
        _ => formed,
    }
}

pub fn generate_word_family(root: &str, pos: Pos) -> Vec<DerivedWord> {
    let bare = root.trim_end_matches(['\'', '-']).to_lowercase();
    let s = if root.ends_with('-') {
        bare.as_str()
    } else {
        stem(&bare, pos)
    };
    let mut out = Vec::new();
    if s.is_empty() || !matches!(pos, Noun | Adjective | Verb) {
        return out;
    }
    let mut emit = |word: String, target, rule: String, meaning: &str| {
        out.push(DerivedWord {
            word,
            pos: target,
            rule,
            gloss: format!("{meaning}: {root}"),
            step: 1,
            source: root.into(),
        })
    };
    let prefixes = if pos == Verb {
        VERB_PREFIXES
    } else {
        OTHER_PREFIXES
    };
    for &(p, m) in prefixes {
        if p == "naj" && pos != Adjective {
            continue;
        }
        let word = if p == "naj" {
            ruthenian_core::superlative(s)
        } else {
            format!("{p}{}", root.trim_end_matches('-').to_lowercase())
        };
        if word != "?" {
            emit(word, pos, format!("{p}-"), m);
        }
    }
    for (target, affixes) in [
        (Noun, if pos == Verb { DEVERBAL } else { NOMINAL }),
        (Adjective, ADJECTIVAL),
        (Verb, VERBAL),
    ] {
        if pos == Verb && target == Adjective {
            continue;
        }
        for &(a, m) in affixes {
            let rule = if target == Noun {
                format!("-{a}")
            } else {
                format!("-{a}-")
            };
            emit(suffix_word(s, pos, target, a), target, rule, m);
        }
    }
    out
}

/// Prefer the longest successful prefix, then the longest suffix. Also try
/// roots obscured by first palatalization and the §8 example allomorphs.
pub fn segment_slavic_word(word: &str, known_roots: &BTreeSet<String>) -> Option<Segmentation> {
    let w = word.trim_end_matches('\'').to_lowercase();
    let mut prefixes: Vec<_> = VERB_PREFIXES
        .iter()
        .chain(OTHER_PREFIXES)
        .map(|p| p.0)
        .filter(|p| w.starts_with(p))
        .collect();
    prefixes.sort_by_key(|p| std::cmp::Reverse(p.len()));
    prefixes.push("");
    for p in prefixes {
        let rest = w.strip_prefix(p)?;
        for (cut, _) in rest
            .char_indices()
            .skip(1)
            .chain(std::iter::once((rest.len(), ' ')))
        {
            let Some((base, suffix)) = rest.split_at_checked(cut) else {
                continue;
            };
            if base.is_empty() {
                continue;
            }
            let mut roots = BTreeSet::from([base.to_owned()]);
            for (to, from) in [
                ("cz", "k"),
                ("cz", "c"),
                ("zz", "g"),
                ("sz", "h"),
                ("otc", "otjec"),
                ("okon", "okn"),
                ("dvi", "dvig"),
            ] {
                if let Some(b) = base.strip_suffix(to) {
                    roots.insert(format!("{b}{from}"));
                }
            }
            for root in roots {
                if !known_roots.contains(&root) {
                    continue;
                }
                let valid = matches!(
                    suffix,
                    "" | "jejszij" | "ejszij" | "yj" | "ij" | "tj" | "a" | "o" | "je" | "ja" | "j"
                ) || [NOMINAL, DEVERBAL, ADJECTIVAL, VERBAL]
                    .iter()
                    .flat_map(|a| a.iter())
                    .any(|(a, _)| strip(suffix, &["yj", "ij", "tj"]) == *a || suffix == *a);
                let deverbal = ["a", "i", "je", "ova", "nu"].iter().any(|theme| {
                    suffix
                        .strip_prefix(theme)
                        .is_some_and(|rest| DEVERBAL.iter().any(|(a, _)| rest == *a))
                });
                if valid || deverbal {
                    return Some(Segmentation {
                        prefix: p.into(),
                        root,
                        suffix: suffix.into(),
                    });
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formations() {
        for (root, pos, word) in [
            ("czitatj", Verb, "czitanije"),
            ("czitatj", Verb, "czitatjelj"),
            ("vidjetj", Verb, "vidjenije"),
            ("boritj", Verb, "borjba"),
            ("brositj", Verb, "brosok"),
            ("mytj", Verb, "mylo"),
            ("dobryj", Adjective, "dobrostj"),
            ("czelovjek", Noun, "czelovjeczstvo"),
            ("uk-", Noun, "ucznik"),
            ("car", Noun, "carica"),
            ("ruka", Noun, "ruczka"),
            ("bor", Noun, "borjec"),
            ("dom", Noun, "domiszcze"),
            ("okno", Noun, "okoncze"),
            ("dom", Noun, "domnyj"),
            ("russ", Noun, "russkyj"),
            ("otjec", Noun, "otcov"),
            ("zzena", Noun, "zzenin"),
            ("czastj", Noun, "czastlivyj"),
            ("boroda", Noun, "borodatyj"),
            ("djerjevo", Noun, "djerjevjennyj"),
            ("car", Noun, "carovatj"),
            ("bjel", Adjective, "bjelitj"),
            ("dvig-", Noun, "dvinutj"),
            ("sjed-", Noun, "sjedatj"),
            ("napisatj", Verb, "napisyvatj"),
        ] {
            assert!(
                generate_word_family(root, pos)
                    .iter()
                    .any(|x| x.word == word),
                "{root} -> {word}"
            );
        }
    }
    #[test]
    fn compounds() {
        for (l, r, w) in [
            ("voda", "provod", "vodoprovod"),
            ("polje", "vodstvo", "poljevodstvo"),
            ("czern", "zjem", "czernozjem"),
        ] {
            assert_eq!(compound(l, r), w);
        }
    }
    #[test]
    fn segments() {
        let roots = BTreeSet::from(["uk".into(), "dom".into(), "domn".into()]);
        assert_eq!(segment_slavic_word("ucznik", &roots).unwrap().root, "uk");
        assert_eq!(
            segment_slavic_word("bjezdomnyj", &roots).unwrap().suffix,
            "nyj"
        );
    }

    #[test]
    fn compound_linker() {
        for (left, right, stem) in [
            ("nozz", "djel", "nozz"),
            ("dusz", "spasjenije", "dusz"),
            ("noczj'", "ljeg", "nocz"),
            ("vracz", "djel", "vracz"),
            ("borszcz", "var", "borszcz"),
            ("myszj'", "lov", "mysz"),
        ] {
            assert_eq!(compound(left, right), format!("{stem}e{right}"));
            assert_eq!(compound(left, ""), left);
            assert_eq!(compound("", right), right);
        }
    }
    #[test]
    fn affix_boundaries() {
        for (root, pos, rule, expected) in [
            ("russ", Noun, "-stvo", "russtvo"),
            ("mytj", Verb, "-yva-", "myvatj"),
            ("czitatj", Verb, "-ok", "czitok"),
            ("czitatj", Verb, "-ba", "czitjba"),
        ] {
            assert!(
                generate_word_family(root, pos)
                    .iter()
                    .any(|f| f.rule == rule && f.word == expected),
                "{root}{rule}"
            );
        }
        for root in ["mytj", "czitatj"] {
            for derived in generate_word_family(root, Verb) {
                assert!(
                    !derived
                        .word
                        .as_bytes()
                        .windows(2)
                        .any(|pair| pair.iter().all(|b| b"aeiouy".contains(b))),
                    "{}",
                    derived.word
                );
            }
        }
        let s = segment_slavic_word("najdobrjejszij", &BTreeSet::from(["dobr".into()])).unwrap();
        assert_eq!(
            (s.prefix.as_str(), s.root.as_str(), s.suffix.as_str()),
            ("naj", "dobr", "jejszij")
        );
    }
}
