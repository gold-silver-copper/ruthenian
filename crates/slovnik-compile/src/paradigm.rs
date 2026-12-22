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

/// The consonant before `-ti` that an inherited infinitive in `*-sti` hides, read from its own
/// l-participle: `*padlъ`, `*orstlъ`. `*paslъ` shows that it hides nothing.
pub fn root_consonant(raw: &RawEntry) -> Option<&'static str> {
    raw.forms
        .iter()
        .filter(|form| form.tags.iter().any(|t| t == "l-participle"))
        .find_map(|form| {
            let form = slovnik_phonology::normalize_psl(&form.form);
            let stem = form.strip_suffix("lъ")?;
            ["st", "d", "t", "b", "p", "s", "z"]
                .into_iter()
                .find(|last| stem.ends_with(last))
        })
}

/// The consonants the inherited infinitives in `*-sti` show, by infinitive: `*krasti` has `d`,
/// `*pasti`, "graze" and "fall", has both `s` and `d`.
pub type Roots = std::collections::BTreeMap<String, std::collections::BTreeSet<&'static str>>;

/// An inherited infinitive with its root (§7.3): `*pasti` with `*padlъ` is `padsti`, with `*paslъ`
/// it is `pasti`. A prefixed verb without a participle has the root of its base, if the base has
/// one: `*ukrasti` is `ukradsti`.
pub fn rooted_infinitive(
    proto: &str,
    own: Option<&'static str>,
    infinitive: String,
    roots: &Roots,
) -> String {
    const PREFIXES: [&str; 19] = [
        "u", "na", "za", "po", "vy", "vъ", "sъ", "ob", "o", "otъ", "ot", "orz", "jьz", "per",
        "pro", "pri", "do", "podъ", "vъz",
    ];
    let Some(base) = infinitive.strip_suffix("sti") else {
        return infinitive;
    };
    let word = slovnik_phonology::normalize_psl(proto);
    let inherited = || {
        let shown = PREFIXES
            .iter()
            .find_map(|prefix| roots.get(word.strip_prefix(prefix)?))?;
        shown.first().copied().filter(|_| shown.len() == 1)
    };
    match own.or_else(inherited) {
        Some(last) if !matches!(last, "s" | "z") => {
            ruthenian_core::verb::citation(&format!("{base}{last}"))
        }
        _ => infinitive,
    }
}

pub fn generate_entry_forms(entry: &CompiledEntry) -> Vec<WiktextractForm> {
    forms(&entry.word, &entry.pos, entry.gets_full_paradigm())
}

fn forms(lemma: &str, pos: &str, full: bool) -> Vec<WiktextractForm> {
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
