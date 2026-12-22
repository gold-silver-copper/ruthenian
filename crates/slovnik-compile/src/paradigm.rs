//! `ruthenian-core` paradigm emission (`forms[]` for `slovnik-qru.jsonl`)
//! and PCFP (`compute_pcfp`) paradigm table extraction for Ruthenian vs
//! real Wiktionary Russian, Ukrainian, and Polish noun paradigms.

use ruthenian_core::{
    Animacy, Case, Gender, Number, Person, adjective, comparative, fallback, imperative,
    infinitive, l_participle, noun, past_active_participle, past_gerund, past_passive_participle,
    present_active_participle, present_gerund, present_passive_participle, short_adjective,
    superlative, verb,
};

use crate::model::{CompiledEntry, WiktextractForm};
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
            // `*orstlъ`: a stem in `-st` hides nothing but what the grammar knows (`rosti`).
            slovnik_phonology::normalize_psl(&form.form)
                .strip_suffix("lъ")
                .filter(|stem| !stem.ends_with("st"))?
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
