//! `ruthenian-core` paradigm emission (`forms[]` for `slovnik-qru.jsonl`)
//! and PCFP (`compute_pcfp`) paradigm table extraction for Ruthenian vs
//! real Wiktionary Russian, Ukrainian, and Polish noun paradigms.

use std::collections::BTreeMap;

use ruthenian_core::{
    Animacy, Case, Gender, Number, Person, adjective, comparative, fallback, imperative,
    infinitive, l_participle, noun, past_active_participle, past_gerund, past_passive_participle,
    present_active_participle, present_gerund, present_passive_participle, short_adjective,
    superlative, verb,
};
use slovnik_ling::ParadigmTable;

use crate::model::{CompiledEntry, WiktextractForm};
use crate::ortho::normalize_lookup_key;
use crate::raw::RawEntry;

fn case_tag(c: Case) -> &'static str {
    match c {
        Case::Nominative => "nominative",
        Case::Vocative => "vocative",
        Case::Accusative => "accusative",
        Case::Genitive => "genitive",
        Case::Ablative => "ablative",
        Case::Dative => "dative",
        Case::Instrumental => "instrumental",
        Case::Locative => "locative",
    }
}

fn number_tag(n: Number) -> &'static str {
    match n {
        Number::Singular => "singular",
        Number::Dual => "dual",
        Number::Plural => "plural",
    }
}

fn gender_tag(g: Gender) -> &'static str {
    match g {
        Gender::Masculine => "masculine",
        Gender::Feminine => "feminine",
        Gender::Neuter => "neuter",
    }
}

fn person_tag(p: Person) -> &'static str {
    match p {
        Person::First => "first-person",
        Person::Second => "second-person",
        Person::Third => "third-person",
    }
}

fn push_if_valid(out: &mut Vec<WiktextractForm>, form: String, tags: Vec<String>) {
    if !form.is_empty() && !fallback::is_unreadable(&form) && form != fallback::ABSENT {
        out.push(WiktextractForm { form, tags });
    }
}

fn adj_stem(lemma: &str) -> &str {
    let clean = lemma.trim_end_matches('\'');
    clean
        .strip_suffix("yj")
        .or_else(|| clean.strip_suffix("ij"))
        .unwrap_or(clean)
}

/// V infinitivi na -sti skrytyj soglasnyj vidjen v priczastiji na -l:
/// *pasl i *padl dajut raznyje osnovy odnogo napisanija *pasti.
pub fn hidden_stem(raw: &RawEntry, lemma: &str) -> Option<char> {
    if raw.pos != "verb" || !lemma.ends_with("sti") {
        return None;
    }
    raw.forms
        .iter()
        .filter(|form| form.tags.iter().any(|t| t == "l-participle"))
        .find_map(|form| {
            slovnik_phonology::normalize_psl(&form.form)
                .strip_suffix("lъ")?
                .chars()
                .last()
                .filter(|c| matches!(c, 's' | 'd' | 't'))
        })
}

/// Skrytyj soglasnyj iz priczastijego oprjedjeljajet vsju paradigmu.
pub fn generate_entry_forms(entry: &CompiledEntry) -> Vec<WiktextractForm> {
    forms(
        &entry.word,
        &entry.pos,
        entry.gets_full_paradigm(),
        entry.hidden_stem,
    )
}

/// Generate `ruthenian-core` inflectional `forms[]` for a Ruthenian entry.
///
/// When `full` is `true` (all Slavic-attested, Layer 1–3, Layer 5, and
/// IPA-attested Layer 4 entries), emits the COMPLETE paradigm (all 24
/// Case × Number cells for nouns; full conjugation + participles + gerunds
/// for verbs; long/short/comparative/superlative for adjectives).
/// When `full` is `false` (pure English spelling tail), emits compact
/// diagnostic forms to keep `slovnik-qru.jsonl` lean while every entry still
/// carries inflected forms.
pub fn generate_forms(lemma: &str, pos: &str, full: bool) -> Vec<WiktextractForm> {
    forms(lemma, pos, full, None)
}

fn forms(lemma: &str, pos: &str, full: bool, hidden: Option<char>) -> Vec<WiktextractForm> {
    if lemma.is_empty() || lemma.contains(' ') || lemma.starts_with('-') || lemma.ends_with('-') {
        return Vec::new();
    }
    let mut out = Vec::new();

    match pos {
        "noun" => {
            if full {
                for n in Number::ALL {
                    for c in Case::ALL {
                        let f = noun(lemma, c, n);
                        push_if_valid(
                            &mut out,
                            f,
                            vec![case_tag(c).to_owned(), number_tag(n).to_owned()],
                        );
                    }
                }
            } else {
                for (c, n) in [
                    (Case::Nominative, Number::Singular),
                    (Case::Genitive, Number::Singular),
                    (Case::Ablative, Number::Singular),
                    (Case::Locative, Number::Singular),
                    (Case::Nominative, Number::Dual),
                    (Case::Nominative, Number::Plural),
                    (Case::Genitive, Number::Plural),
                ] {
                    let f = noun(lemma, c, n);
                    push_if_valid(
                        &mut out,
                        f,
                        vec![case_tag(c).to_owned(), number_tag(n).to_owned()],
                    );
                }
            }
        }
        "verb" => {
            use ruthenian_core::{Sti, VerbLemma};
            let lemma = match hidden.map(Sti::try_from) {
                None => VerbLemma::Citation(lemma),
                Some(Ok(c)) => VerbLemma::Sti(lemma, c),
                Some(Err(_)) => return Vec::new(),
            };
            push_if_valid(&mut out, infinitive(lemma), vec!["infinitive".to_owned()]);
            if full {
                for n in Number::ALL {
                    for p in Person::ALL {
                        push_if_valid(
                            &mut out,
                            verb(lemma, p, n),
                            vec![
                                "present".to_owned(),
                                person_tag(p).to_owned(),
                                number_tag(n).to_owned(),
                            ],
                        );
                    }
                }
                for (p, n) in [
                    (Person::Second, Number::Singular),
                    (Person::Third, Number::Singular),
                    (Person::First, Number::Dual),
                    (Person::Second, Number::Dual),
                    (Person::First, Number::Plural),
                    (Person::Second, Number::Plural),
                    (Person::Third, Number::Plural),
                ] {
                    push_if_valid(
                        &mut out,
                        imperative(lemma, p, n),
                        vec![
                            "imperative".to_owned(),
                            person_tag(p).to_owned(),
                            number_tag(n).to_owned(),
                        ],
                    );
                }
                for n in Number::ALL {
                    for g in Gender::ALL {
                        push_if_valid(
                            &mut out,
                            l_participle(lemma, g, n),
                            vec![
                                "l-participle".to_owned(),
                                gender_tag(g).to_owned(),
                                number_tag(n).to_owned(),
                            ],
                        );
                    }
                }
                push_if_valid(
                    &mut out,
                    present_active_participle(lemma),
                    vec![
                        "participle".to_owned(),
                        "present".to_owned(),
                        "active".to_owned(),
                    ],
                );
                push_if_valid(
                    &mut out,
                    past_active_participle(lemma),
                    vec![
                        "participle".to_owned(),
                        "past".to_owned(),
                        "active".to_owned(),
                    ],
                );
                push_if_valid(
                    &mut out,
                    present_passive_participle(lemma),
                    vec![
                        "participle".to_owned(),
                        "present".to_owned(),
                        "passive".to_owned(),
                    ],
                );
                push_if_valid(
                    &mut out,
                    past_passive_participle(lemma),
                    vec![
                        "participle".to_owned(),
                        "past".to_owned(),
                        "passive".to_owned(),
                    ],
                );
                push_if_valid(
                    &mut out,
                    present_gerund(lemma),
                    vec!["gerund".to_owned(), "present".to_owned()],
                );
                push_if_valid(
                    &mut out,
                    past_gerund(lemma),
                    vec!["gerund".to_owned(), "past".to_owned()],
                );
            } else {
                for (p, n) in [
                    (Person::First, Number::Singular),
                    (Person::Third, Number::Singular),
                    (Person::Third, Number::Plural),
                ] {
                    push_if_valid(
                        &mut out,
                        verb(lemma, p, n),
                        vec![
                            "present".to_owned(),
                            person_tag(p).to_owned(),
                            number_tag(n).to_owned(),
                        ],
                    );
                }
                push_if_valid(
                    &mut out,
                    l_participle(lemma, Gender::Masculine, Number::Singular),
                    vec![
                        "l-participle".to_owned(),
                        "masculine".to_owned(),
                        "singular".to_owned(),
                    ],
                );
            }
        }
        "adj" => {
            let s = adj_stem(lemma);
            if s.is_empty() {
                return out;
            }
            if full {
                for g in Gender::ALL {
                    for c in Case::ALL {
                        push_if_valid(
                            &mut out,
                            adjective(s, c, Number::Singular, g, Animacy::Inanimate),
                            vec![
                                "long".to_owned(),
                                case_tag(c).to_owned(),
                                "singular".to_owned(),
                                gender_tag(g).to_owned(),
                            ],
                        );
                    }
                    push_if_valid(
                        &mut out,
                        short_adjective(
                            s,
                            Case::Nominative,
                            Number::Singular,
                            g,
                            Animacy::Inanimate,
                        ),
                        vec![
                            "short".to_owned(),
                            "nominative".to_owned(),
                            "singular".to_owned(),
                            gender_tag(g).to_owned(),
                        ],
                    );
                }
                for c in [
                    Case::Nominative,
                    Case::Genitive,
                    Case::Dative,
                    Case::Instrumental,
                    Case::Locative,
                ] {
                    push_if_valid(
                        &mut out,
                        adjective(s, c, Number::Plural, Gender::Masculine, Animacy::Inanimate),
                        vec![
                            "long".to_owned(),
                            case_tag(c).to_owned(),
                            "plural".to_owned(),
                        ],
                    );
                }
            } else {
                for g in Gender::ALL {
                    push_if_valid(
                        &mut out,
                        adjective(s, Case::Nominative, Number::Singular, g, Animacy::Inanimate),
                        vec![
                            "long".to_owned(),
                            "nominative".to_owned(),
                            "singular".to_owned(),
                            gender_tag(g).to_owned(),
                        ],
                    );
                }
            }
            push_if_valid(&mut out, comparative(s), vec!["comparative".to_owned()]);
            push_if_valid(&mut out, superlative(s), vec!["superlative".to_owned()]);
        }
        _ => {}
    }

    out
}

/// Build a 12-cell (6 standard Slavic cases × sg/pl) `ParadigmTable` for a
/// Ruthenian noun so `compute_pcfp` can compare Ruthenian directly on the same
/// 12-cell grid as Russian/Ukrainian/Polish, plus a full 24-cell Ruthenian table.
pub fn ruthenian_noun_pcfp_12(lemma: &str) -> ParadigmTable {
    let mut cells = BTreeMap::new();
    for (num_key, num) in [("sg", Number::Singular), ("pl", Number::Plural)] {
        for (case_key, c) in [
            ("nom", Case::Nominative),
            ("gen", Case::Genitive),
            ("dat", Case::Dative),
            ("acc", Case::Accusative),
            ("ins", Case::Instrumental),
            ("loc", Case::Locative),
        ] {
            cells.insert(format!("{case_key}_{num_key}"), noun(lemma, c, num));
        }
    }
    ParadigmTable {
        lemma: lemma.to_owned(),
        cells,
    }
}

pub fn ruthenian_noun_pcfp_24(lemma: &str) -> ParadigmTable {
    let mut cells = BTreeMap::new();
    for n in Number::ALL {
        for c in Case::ALL {
            cells.insert(
                format!("{}_{}", case_tag(c), number_tag(n)),
                noun(lemma, c, n),
            );
        }
    }
    ParadigmTable {
        lemma: lemma.to_owned(),
        cells,
    }
}

/// Extract a clean 12-cell noun `ParadigmTable` (`nom`/`gen`/`dat`/`acc`/`ins`/`loc` × `sg`/`pl`)
/// from a real Wiktionary `RawEntry` in `Russian.jsonl`, `Ukrainian.jsonl`, or `Polish.jsonl`.
/// Returns `None` if fewer than all 12 core cells are present.
pub fn extract_wiktionary_noun_pcfp(lang: &str, entry: &RawEntry) -> Option<ParadigmTable> {
    if entry.pos != "noun" || entry.forms.len() < 10 || entry.word.contains(' ') {
        return None;
    }
    let mut cells: BTreeMap<String, String> = BTreeMap::new();
    for f in &entry.forms {
        if f.form.is_empty()
            || f.form == "-"
            || f.form == "—"
            || f.form == "no-table-tags"
            || f.tags.iter().any(|t| {
                t == "table-tags"
                    || t == "inflection-template"
                    || t == "romanization"
                    || t == "class"
            })
        {
            continue;
        }
        let num = if f.tags.iter().any(|t| t == "singular") {
            "sg"
        } else if f.tags.iter().any(|t| t == "plural") {
            "pl"
        } else {
            continue;
        };
        let case = if f.tags.iter().any(|t| t == "nominative") {
            "nom"
        } else if f.tags.iter().any(|t| t == "genitive") {
            "gen"
        } else if f.tags.iter().any(|t| t == "dative") {
            "dat"
        } else if f.tags.iter().any(|t| t == "accusative") {
            "acc"
        } else if f.tags.iter().any(|t| t == "instrumental") {
            "ins"
        } else if f
            .tags
            .iter()
            .any(|t| t == "locative" || t == "prepositional")
        {
            "loc"
        } else {
            continue;
        };
        let key = format!("{case}_{num}");
        cells
            .entry(key)
            .or_insert_with(|| normalize_lookup_key(lang, &f.form));
    }
    if cells.len() == 12 && cells.values().all(|v| !v.is_empty()) {
        Some(ParadigmTable {
            lemma: normalize_lookup_key(lang, &entry.word),
            cells,
        })
    } else {
        None
    }
}
