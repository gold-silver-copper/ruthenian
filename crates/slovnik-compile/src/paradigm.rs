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
/// `*pasti` has `s` with the meaning "graze" and `d` with the meaning "fall".
pub type Roots = BTreeMap<String, BTreeMap<&'static str, String>>;

/// The prefixes of inherited words.
const PREFIXES: [&str; 20] = [
    "bez", "u", "na", "za", "po", "vy", "vъ", "sъ", "ob", "o", "otъ", "ot", "orz", "jьz", "per",
    "pro", "pri", "do", "podъ", "vъz",
];

/// The first meaning of a page.
pub fn first_meaning(raw: &RawEntry) -> String {
    let gloss = raw.senses.iter().find_map(|sense| sense.glosses.first());
    gloss
        .and_then(|gloss| gloss.split([',', ';', '(']).next())
        .unwrap_or_default()
        .trim()
        .to_owned()
}

/// An inherited infinitive with its root (§7.3): `*pasti` with `*padlъ` is `padsti`, with `*paslъ`
/// it is `pasti`. A prefixed verb without a participle has the root of its base, if the base has
/// one: `*ukrasti` is `ukradsti`.
pub fn rooted_infinitive(
    proto: &str,
    own: Option<&'static str>,
    infinitive: String,
    roots: &Roots,
) -> String {
    let Some(base) = infinitive.strip_suffix("sti") else {
        return infinitive;
    };
    let word = slovnik_phonology::normalize_psl(proto);
    let inherited = || {
        let shown = PREFIXES
            .iter()
            .find_map(|prefix| roots.get(word.strip_prefix(prefix)?))?;
        shown.keys().next().copied().filter(|_| shown.len() == 1)
    };
    match own.or_else(inherited) {
        Some(last) if !matches!(last, "s" | "z") => {
            ruthenian_core::verb::citation(&format!("{base}{last}"))
        }
        _ => infinitive,
    }
}

/// An inherited noun with the root its suffix `*-tь`, `*-slo`, `*-sla` hides (§7.3). Its own page
/// names the relative that shows it: `*strastь` is from `*stradati`, `*mastь` from `*mazati`,
/// `*veslo` from `*vezti`, `*volstь` from `*volsti` with `*voldlъ`. A bare root counts only when it
/// is long enough to be no accident: `*sold-`, but not `*myd-` for `*myslь`. A prefixed noun
/// follows its base in `nouns`: `*napastь`, `*pastь`.
pub fn rooted_noun(
    raw: &RawEntry,
    proto: &str,
    roots: &Roots,
    nouns: &BTreeMap<String, String>,
) -> Option<String> {
    let of_base = PREFIXES.iter().find_map(|prefix| {
        let base = nouns.get(proto.strip_prefix(prefix)?)?;
        Some(format!("{prefix}{base}"))
    });
    if of_base.is_some() {
        return of_base;
    }
    let (base, suffix) = ["stь", "slo", "sla"]
        .iter()
        .find_map(|end| Some((proto.strip_suffix(end)?, *end)))
        .filter(|(base, _)| !base.ends_with('o'))?;
    let text = raw.etymology_text.as_deref().unwrap_or_default();
    let named = raw
        .etymology_templates
        .iter()
        .flat_map(|t| t.args.keys().filter_map(|key| t.arg_str(key)))
        .chain(text.split([' ', ',', '(', ')', '.', ';', ':']))
        .filter(|word| word.starts_with('*'))
        .map(slovnik_phonology::normalize_psl)
        // An Indo-European form, `*tetḱ-`, has letters no Slavic word has.
        .filter(|word| {
            let word = word.trim_end_matches('-');
            word.chars()
                .all(|c| c.is_ascii_lowercase() || "čšžěęǫьъľňřťď".contains(c))
        });
    let shown = named.into_iter().find_map(|word| {
        let whole = !word.ends_with('-');
        let word = word.trim_end_matches('-');
        // `*zavistь` is `*za-` and `*viděti`: the base may stand after a prefix.
        (0..base.len())
            .filter(|at| base.is_char_boundary(*at))
            .filter_map(|at| base.get(at..))
            .filter(|tail| tail.chars().count() >= 2)
            .find_map(|tail| {
                let rest = word.strip_prefix(tail)?;
                if let Some(roots) = roots.get(word).filter(|_| rest == "sti") {
                    return roots
                        .iter()
                        .find(|(_, meaning)| roots.len() == 1 || text.contains(meaning.as_str()))
                        .map(|(last, _)| *last);
                }
                ["d", "t", "z", "b"]
                    .into_iter()
                    .find(|last| rest.starts_with(last))
                    .filter(|_| rest.len() > 1 && whole || word.chars().count() >= 4)
            })
    })?;
    match (shown, suffix) {
        ("s", _) => None,
        ("z", "stь") => Some(format!("{base}ztь")),
        _ => Some(format!("{base}{shown}{suffix}")),
    }
}

/// An inherited word made from such a noun keeps its root: `*čisliti` from `*čislo` is
/// `czitslitj`. `*pastyřь` may be from `*pasti`, "graze", so the letters decide nothing there.
pub fn rooted_derivative(
    proto: &str,
    roots: &Roots,
    nouns: &BTreeMap<String, String>,
) -> Option<String> {
    let stem = |word: &str| word.trim_end_matches(['o', 'a', 'ь']).to_owned();
    nouns.iter().find_map(|(noun, own)| {
        let (plain, own) = (stem(noun), stem(own));
        let own_s = roots
            .get(&format!("{plain}i"))
            .is_some_and(|last| last.contains_key("s"));
        if own_s || plain.chars().count() < 4 {
            return None;
        }
        std::iter::once(&"").chain(&PREFIXES).find_map(|prefix| {
            let rest = proto.strip_prefix(prefix)?.strip_prefix(plain.as_str())?;
            (!rest.is_empty() && rest != "i").then(|| format!("{prefix}{own}{rest}"))
        })
    })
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
