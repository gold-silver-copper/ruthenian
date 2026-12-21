use super::{Response, Value, json};
use ruthenian_core::*;
use ruthenian_orthography::Ruthenian;
use std::fmt::Debug;

fn label(feature: impl Debug) -> String {
    format!("{feature:?}")
}

pub(super) fn noun_table(lemma: &str) -> Response {
    let n = Noun::new(lemma);
    if fallback::is_unreadable(&n.form(Case::Nominative, Number::Singular)) {
        return Err(format!("invalid noun: {lemma}"));
    }
    // Nominal::read is private. Reflect §3.2 only for the metadata;
    // the core remains responsible for every surface form.
    let parsed = Ruthenian::parse(lemma).map_err(|e| e.to_string())?;
    let marked = parsed.is_marked();
    let lower = parsed.word().to_ascii_lowercase();
    let animacy = if lemma.starts_with(char::is_uppercase) {
        Animacy::Animate
    } else {
        Animacy::Inanimate
    };
    let (stem, gender, declension) =
        if let Some(stem) = lower.strip_suffix("ja").or_else(|| lower.strip_suffix('a')) {
            (
                stem,
                if marked {
                    Gender::Masculine
                } else {
                    Gender::Feminine
                },
                "I",
            )
        } else if let Some(stem) = lower.strip_suffix("je").or_else(|| lower.strip_suffix('o')) {
            (stem, Gender::Neuter, "II")
        } else if let Some(stem) = lower.strip_suffix('j').filter(|_| marked) {
            (stem, Gender::Feminine, "III")
        } else {
            (
                lower.strip_suffix('j').unwrap_or(&lower),
                Gender::Masculine,
                "II",
            )
        };
    let paradigm: Vec<_> = n
        .paradigm()
        .into_iter()
        .map(|(case, number, form)| json!({"case":label(case),"number":label(number),"form":form}))
        .collect();
    Ok(
        json!({"lemma":lemma,"gender":label(gender),"animacy":label(animacy),"declension":declension,"stem":stem,"paradigm":paradigm}),
    )
}

pub(super) fn adj_table(lemma: &str) -> Response {
    // Long-form citation (`dobryj`, `sinij`) -> bare stem.
    let lower = lemma.to_lowercase();
    let cited = lower.trim_end_matches('\'');
    let stem = cited
        .strip_suffix("yj")
        .or_else(|| cited.strip_suffix("ij"))
        .unwrap_or(cited)
        .to_owned();
    let adj = Adjective::new(&stem);
    if fallback::is_unreadable(&adj.long(
        Case::Nominative,
        Number::Singular,
        Gender::Masculine,
        Animacy::Inanimate,
    )) {
        return Err(format!("invalid adjective: {lemma}"));
    }
    let mut long = Vec::new();
    let mut short = Vec::new();
    for a in Animacy::ALL {
        let cell = |(c, n, g, form): (Case, Number, Gender, String)| json!({"case":label(c),"number":label(n),"gender":label(g),"animacy":label(a),"form":form});
        long.extend(adj.long_paradigm(a).into_iter().map(cell));
        short.extend(adj.short_paradigm(a).into_iter().map(cell));
    }
    Ok(
        json!({"lemma":lemma,"stem":stem,"long":long,"short":short,"comparative":comparative(&stem),"superlative":superlative(&stem)}),
    )
}

pub(super) fn verb_table(lemma: &str) -> Response {
    let inf = infinitive(lemma);
    if fallback::is_unreadable(&inf) {
        return Err(format!("expected a verb infinitive in -tj: {lemma}"));
    }
    let mut present = Vec::new();
    let mut commands = Vec::new();
    let mut past = Vec::new();
    for n in Number::ALL {
        for p in Person::ALL {
            let cell = |form: String| json!({"person":label(p),"number":label(n),"form":form});
            // The copula has its own present; no rule derives it from `bytj`.
            let form = if inf == "bytj" {
                bytj(p, n)
            } else {
                verb(lemma, p, n)
            };
            present.push(cell(form));
            commands.push(cell(imperative(lemma, p, n)));
        }
        for g in Gender::ALL {
            past.push(json!({"gender":label(g),"number":label(n),"form":l_participle(lemma,g,n)}));
        }
    }
    let copula = bytj(Person::First, Number::Singular);
    let l = l_participle(lemma, Gender::Masculine, Number::Singular);
    let future = future_auxiliary(Person::First, Number::Singular);
    Ok(
        json!({"lemma":lemma,"infinitive":inf,"non_past":present,"imperative":commands,"l_participle":past,
        "participles":{
            "present_active":present_active_participle(lemma),"past_active":past_active_participle(lemma),
            "present_passive":present_passive_participle(lemma),"past_passive":past_passive_participle(lemma),
            "present_gerund":present_gerund(lemma),"past_gerund":past_gerund(lemma)},
        "examples":{"perfect":format!("{copula} {l}"),"pluperfect":format!("{copula} byl {l}"),
            "future":format!("{future} {inf}"),"conditional":format!("{l} by")}}),
    )
}

pub(super) fn pronouns(
    kind: &str,
    person: Option<Value>,
    number: Option<String>,
    gender: Option<String>,
) -> Response {
    let person = person
        .map(|v| match v {
            Value::String(s) => s,
            _ => v.to_string(),
        })
        .unwrap_or_else(|| "3".into());
    let p = match person.to_ascii_lowercase().as_str() {
        "1" | "first" => Person::First,
        "2" | "second" => Person::Second,
        "3" | "third" => Person::Third,
        _ => return Err(format!("invalid person: {person}")),
    };
    let n = match number
        .as_deref()
        .unwrap_or("sg")
        .to_ascii_lowercase()
        .as_str()
    {
        "sg" | "singular" => Number::Singular,
        "du" | "dual" => Number::Dual,
        "pl" | "plural" => Number::Plural,
        other => return Err(format!("invalid number: {other}")),
    };
    let g = match gender
        .as_deref()
        .unwrap_or("m")
        .to_ascii_lowercase()
        .as_str()
    {
        "m" | "masculine" => Gender::Masculine,
        "f" | "feminine" => Gender::Feminine,
        "n" | "neuter" => Gender::Neuter,
        other => return Err(format!("invalid gender: {other}")),
    };
    let mut paradigm = Vec::new();
    for c in Case::ALL {
        let form = match kind {
            "personal" => pronoun(p, n, g, c),
            "clitic" => clitic_pronoun(p, n, g, c),
            "reflexive" => reflexive(c),
            "clitic_reflexive" => clitic_reflexive(c),
            "this" | "that" => {
                for a in Animacy::ALL {
                    let form = if kind == "this" {
                        this(c, n, g, a)
                    } else {
                        that(c, n, g, a)
                    };
                    paradigm.push(json!({"case":label(c),"animacy":label(a),"form":form}));
                }
                continue;
            }
            "who" => who(c),
            "what" => what(c),
            "relative" => relative(c, n, g),
            _ => return Err(format!("invalid pronoun kind: {kind}")),
        };
        paradigm.push(json!({"case":label(c),"form":form}));
    }
    Ok(
        json!({"kind":kind,"person":label(p),"number":label(n),"gender":label(g),"paradigm":paradigm}),
    )
}

pub(super) fn numerals(value: u64) -> Value {
    let mut paradigm = Vec::new();
    for c in Case::ALL {
        for g in Gender::ALL {
            for a in Animacy::ALL {
                paradigm.push(json!({"case":label(c),"gender":label(g),"animacy":label(a),"form":numeral(value,c,g,a)}));
            }
        }
    }
    json!({"value":value,"cardinal":numeral(value,Case::Nominative,Gender::Masculine,Animacy::Inanimate),"ordinal":ordinal(value),"paradigm":paradigm})
}
