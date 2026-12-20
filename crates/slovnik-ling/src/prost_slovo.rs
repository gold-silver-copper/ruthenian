//! Analytic register (§§3–5 of PROST_SLOVO.md). Citation conversion is
//! mechanical. Clause conversion is a heuristic reading, not a unique inverse:
//! without a dictionary e.g. `doma` could itself be a feminine lemma.
use crate::{MorphAnalysis, Pos, analyze_form, governed_cases};
use ruthenian_core::{Case, Number, Person, imperative};
use serde::{Deserialize, Serialize};

pub fn to_prost_word(lemma: &str, pos: Pos) -> String {
    let lower = lemma.to_lowercase();
    let w = lower.trim_end_matches('\'');
    match pos {
        Pos::Adjective => w
            .strip_suffix("yj")
            .or_else(|| w.strip_suffix("ij"))
            .unwrap_or(w)
            .into(),
        Pos::Verb => match w {
            "bytj" => "je".into(),
            // §3.3 cites the actual present stems, not the regularized
            // infinitives used by the six productive conjugations.
            "klastj" => "kladi".into(),
            "pjektj" => "pjeki".into(),
            "mogtj" => "mogi".into(),
            "idti" => "idi".into(),
            "njesti" => "njesi".into(),
            "vjesti" => "vjedi".into(),
            "sjestj" => "sjadi".into(),
            "pastj" => "padi".into(),
            "pomogtj" | "pomoczj" => "pomogi".into(),
            "zzitj" => "zzivi".into(),
            "plytj" => "plyvi".into(),
            "njestj" | "njesitj" => "nosi".into(),
            "vjestj" | "vjeditj" => "vodi".into(),
            "vjezti" | "vjeztj" | "vjezitj" => "vozi".into(),
            _ => {
                let form = imperative(&lower, Person::Second, Number::Singular);
                if form == "?" { w.to_owned() } else { form }
            }
        },
        Pos::Numeral if w == "dvje" => "dva".into(),
        Pos::Preposition if w == "ot" => "od".into(),
        Pos::Preposition if w == "v" => "u".into(),
        Pos::Preposition if w == "pjerjed" => "prjed".into(),
        Pos::Pronoun => match w {
            "vje" => "my",
            "va" => "vy",
            _ => w,
        }
        .into(),
        _ => w.into(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProstToken {
    pub source: String,
    pub target: String,
    pub gloss: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProstTranslation {
    pub output: String,
    pub tokens: Vec<ProstToken>,
}

const NOUNS: &str = "voda slovo okno djerjevo dom gorod morje kraj brat zzena sluga vracz son djenj otjec noczj' drug kniga konj polje ruka zjemlja maszina dvjerj centr rabota stol czelovjek doroga";
const ADJECTIVES: &str = "dobr krasn star nov vjelik mal prost kazzd nasz vasz kotor bjel tih";
const VERBS: &str = "bytj kladitj pjekitj mogitj hotjetj vidjetj iditj voditj nositj znatj pitj datj czitatj pisatj' govoritj imatj mytj ljubitj otvoritj zzivitj pomogitj rabotatj pomogtj";
fn has(list: &str, w: &str) -> bool {
    list.split_whitespace().any(|x| x == w)
}
fn reading(word: &str, prev: &str) -> Option<MorphAnalysis> {
    let governed = governed_cases(prev);
    let forms = analyze_form(word, None);
    forms
        .into_iter()
        .filter_map(|a| {
            let score = match a.form.as_str() {
                "copula" | "future" | "comparative" | "superlative" => 0,
                "personal" | "who" | "what" | "relative" | "that" | "this" => 1,
                "clitic" if matches!(a.case, Some(Case::Accusative | Case::Dative)) => 2,
                "cardinal" | "irregular_present" => 3,
                _ if a.pos == Pos::Noun && has(NOUNS, &a.lemma) => 4,
                _ if a.pos == Pos::Adjective && has(ADJECTIVES, &a.lemma) => 4,
                _ if a.pos == Pos::Verb && has(VERBS, &a.lemma) => 4,
                "infinitive" => 5,
                "long"
                    if ["yj", "ij", "aja", "oje", "uju", "yje", "ymi"]
                        .iter()
                        .any(|x| word.ends_with(x)) =>
                {
                    6
                }
                "l_participle"
                    if [
                        "al", "ala", "ali", "alo", "il", "ila", "ili", "ilo", "jel", "jela",
                        "jeli", "jelo",
                    ]
                    .iter()
                    .any(|x| word.ends_with(x)) =>
                {
                    7
                }
                "present"
                    if ["jet", "jesz", "it", "isz", "jut", "jat", "jemy", "imy"]
                        .iter()
                        .any(|x| word.ends_with(x)) =>
                {
                    8
                }
                "noun"
                    if a.lemma == word
                        || a.case.is_some_and(|c| governed.contains(&c))
                        || word.ends_with("ogo") && a.case == Some(Case::Genitive) =>
                {
                    10
                }
                _ => return None,
            };
            let mismatch = !governed.is_empty() && !a.case.is_some_and(|c| governed.contains(&c));
            let noncanonical = match a.pos {
                Pos::Noun => a.lemma != word,
                Pos::Pronoun => a.lemma != word,
                Pos::Verb => a.form == "imperative",
                Pos::Adjective => !has(ADJECTIVES, &a.lemma),
                _ => false,
            };
            Some(((score, mismatch, noncanonical, a.lemma.len()), a))
        })
        .min_by_key(|x| x.0)
        .map(|x| x.1)
}

fn clause(words: &[String], out: &mut Vec<ProstToken>) {
    let mut prev = String::new();
    let mut comp = false;
    let mut nominal = false;
    let mut conditional = words
        .iter()
        .find(|w| w.eq_ignore_ascii_case("by"))
        .map(|word| ProstToken {
            source: word.clone(),
            target: "bud by".into(),
            gloss: "COND".into(),
        });
    let mut condition_position = None;
    let mut auxiliary = false;
    let mut items = Vec::new();
    let mut reflexive = None;
    let mut question = None;
    let mut subject = None;
    let mut predicate = None;
    let mut objects = Vec::new();
    let mut owner = None;
    for (i, word) in words.iter().enumerate() {
        let lower = word.to_ascii_lowercase();
        let w = lower.as_str();
        let mut item = ProstToken {
            source: word.clone(),
            target: lower.clone(),
            gloss: "invariant".into(),
        };
        match w {
            "sja" | "sjebja" => {
                item.target = "sja".into();
                item.gloss = "REFL".into();
                reflexive = Some(item);
                continue;
            }
            "li" => {
                item.gloss = "Q".into();
                question = Some(item);
                continue;
            }
            "jesli" => {
                item.target = "je li".into();
                item.gloss = "if".into();
            }
            "by" if condition_position.is_none() => {
                condition_position = Some(items.len());
                continue;
            }
            "nje" | "ne" => {
                item.target = "ne".into();
                item.gloss = "NEG".into();
            }
            "czy" | "i" | "a" | "tak" | "da" | "je" => {}
            "czem" | "nezzeli" if comp => {
                item.target = "od".into();
                comp = false;
            }
            _ if !governed_cases(w).is_empty() => {
                item.target = to_prost_word(w, Pos::Preposition);
                item.gloss = "PREP".into();
                nominal = false;
            }
            _ => {
                if let Some(a) = reading(w, &prev) {
                    let mut target = to_prost_word(&a.lemma, a.pos);
                    item.gloss = format!("{}: {}", a.form, a.lemma);
                    let is_nominal = matches!(a.pos, Pos::Noun | Pos::Pronoun);
                    if is_nominal && comp {
                        target = format!("od {target}");
                        comp = false;
                    } else if is_nominal && nominal && a.case == Some(Case::Genitive) {
                        target = format!("na {target}");
                    }
                    if a.pos != Pos::Adjective {
                        nominal = is_nominal;
                    }
                    item.target = match a.form.as_str() {
                        "future" => "bud".into(),
                        "copula" => "je".into(),
                        // High second-position by moves immediately before its predicate.
                        "l_participle" => {
                            let marked = conditional.is_some() || auxiliary;
                            items.extend(conditional.take());
                            if a.lemma == "bytj" {
                                "by".into()
                            } else if marked {
                                target
                            } else {
                                format!("by {target}")
                            }
                        }
                        "comparative" => {
                            comp = true;
                            format!("po {target}")
                        }
                        "superlative" => format!("naj {target}"),
                        "relative" => "czto".into(),
                        "personal" | "clitic"
                            if a.number == Some(Number::Dual)
                                && a.person == Some(Person::Third) =>
                        {
                            "oni".into()
                        }
                        _ => target,
                    };
                    // High V li S (including an initial future auxiliary) → S V … li.
                    if question.is_some()
                        && subject.is_none()
                        && predicate == Some(0)
                        && items.len() == 1
                        && is_nominal
                        && a.case == Some(Case::Nominative)
                    {
                        subject = Some(item);
                        nominal = false;
                        continue;
                    }
                    if a.pos == Pos::Verb {
                        predicate = Some(items.len());
                        auxiliary =
                            a.form == "copula" || (a.form == "l_participle" && a.lemma == "bytj");
                    }
                    // A prenominal third-person genitive follows the head in Prost (§4.4).
                    if matches!(w, "jeje" | "jego" | "jih")
                        && words
                            .get(i + 1)
                            .and_then(|x| reading(&x.to_lowercase(), w))
                            .is_some_and(|b| matches!(b.pos, Pos::Noun | Pos::Adjective))
                    {
                        item.target = format!("na {}", to_prost_word(&a.lemma, a.pos));
                        owner = Some(item);
                        nominal = false;
                        continue;
                    }
                    if a.pos == Pos::Noun && owner.is_some() {
                        items.push(item);
                        items.extend(owner.take());
                        prev = lower;
                        continue;
                    }
                    // Move a weak object out of the High second-position cluster.
                    if a.form == "clitic" && predicate.is_none() {
                        if a.case == Some(Case::Dative) {
                            item.target = format!("na {}", item.target);
                        }
                        objects.push(item);
                        continue;
                    }
                }
            }
        }
        items.push(item);
        prev = lower;
    }
    if let Some(token) = reflexive {
        let at = predicate.map_or(items.len(), |i| i + 1);
        items.insert(at, token);
    }
    if !objects.is_empty() {
        let at = predicate.map_or(items.len(), |i| {
            i + 1 + usize::from(items.get(i + 1).is_some_and(|item| item.gloss == "REFL"))
        });
        items.splice(at..at, objects);
    }
    // With no identifiable predicate, retain the original particle position.
    if let (Some(at), Some(token)) = (condition_position, conditional) {
        items.insert(at, token);
    }
    items.extend(owner);
    items.extend(question);
    out.extend(subject);
    out.extend(items);
}

/// Alignments follow target order; a particle expansion is one aligned span.
pub fn transduce_to_prost(ruthenian_text: &str) -> ProstTranslation {
    let mut tokens = Vec::new();
    let mut words = Vec::new();
    let mut word = String::new();
    for c in ruthenian_text.chars().chain(std::iter::once('\0')) {
        if c.is_alphabetic() || c == '\'' {
            word.push(c);
            continue;
        }
        if !word.is_empty() {
            words.push(std::mem::take(&mut word));
        }
        if !c.is_whitespace() {
            clause(&words, &mut tokens);
            words.clear();
            if c != '\0' {
                tokens.push(ProstToken {
                    source: c.into(),
                    target: c.into(),
                    gloss: "PUNCT".into(),
                });
            }
        }
    }
    let mut output = String::new();
    for t in &tokens {
        if !output.is_empty() && t.gloss != "PUNCT" {
            output.push(' ');
        }
        output.push_str(&t.target);
    }
    ProstTranslation { output, tokens }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn citation() {
        for (w, p, target) in [
            ("Drug", Pos::Noun, "drug"),
            ("noczj'", Pos::Noun, "noczj"),
            ("dobryj", Pos::Adjective, "dobr"),
            ("czitatj", Pos::Verb, "czitaj"),
            ("pisatj'", Pos::Verb, "piszi"),
            ("vidjetj", Pos::Verb, "vidi"),
            ("govoritj", Pos::Verb, "govori"),
            ("njesitj", Pos::Verb, "nosi"),
            ("dvje", Pos::Numeral, "dva"),
            ("iz", Pos::Preposition, "iz"),
        ] {
            assert_eq!(to_prost_word(w, p), target);
        }
    }
    #[test]
    fn section_three_verb_stems() {
        for (lemma, target) in [
            ("klastj", "kladi"),
            ("pjektj", "pjeki"),
            ("mogtj", "mogi"),
            ("idti", "idi"),
            ("njesti", "njesi"),
            ("vjesti", "vjedi"),
            ("sjestj", "sjadi"),
            ("pastj", "padi"),
            ("hotjetj", "hoti"),
            ("pomogtj", "pomogi"),
            ("pomoczj", "pomogi"),
            ("zzitj", "zzivi"),
            ("plytj", "plyvi"),
        ] {
            assert_eq!(to_prost_word(lemma, Pos::Verb), target, "{lemma}");
        }
    }
    #[test]
    fn section_five() {
        for (high, prost) in [
            ("ja imaju dva brata", "ja imaj dva brat"),
            (
                "star brat zzivit v vjelikom gorodi",
                "star brat zzivi u vjelik gorod",
            ),
            (
                "on vodit maszinu kazzd djenj",
                "on vodi maszina kazzd djenj",
            ),
            (
                "ja jesm byl vidjel novyj dom jeje",
                "ja je by vidi nov dom na ona",
            ),
            (
                "czy ty budjesz pitj morje vodu?",
                "czy ty bud pij morje voda?",
            ),
            (
                "oni nje znajut slovo czto my govorimy",
                "oni ne znaj slovo czto my govori",
            ),
            (
                "jesli ty hotisz, ja by pomogil",
                "je li ty hoti, ja bud by pomogi",
            ),
            (
                "tak sja govorit v naszom gorodi",
                "tak govori sja u nasz gorod",
            ),
            ("voda nje jest dobra", "voda ne je dobr"),
        ] {
            assert_eq!(transduce_to_prost(high).output, prost, "{high}");
        }
    }
    #[test]
    fn clauses() {
        for (high, prost) in [
            ("ja jesm czital knigu", "ja je czitaj kniga"),
            ("ja jesm byl czital", "ja je by czitaj"),
            ("ja czital by knigu", "ja bud by czitaj kniga"),
            (
                "jesli by ty czital, ja by vidjel",
                "je li ty bud by czitaj, ja bud by vidi",
            ),
            ("czitajesz li ty knigu?", "ty czitaj kniga li?"),
            ("budjesz li ty pitj vodu?", "ty bud pij voda li?"),
            ("pjerjed", "prjed"),
            ("dorogi", "doroga"),
            ("hoczesz", "hoti"),
            ("pomog", "by pomogi"),
            ("ja by pomog", "ja bud by pomogi"),
            ("on jest dobrjejszij brata", "on je po dobr od brat"),
            ("najdobrjejszij gorod", "naj dobr gorod"),
            ("ja go vidzzu", "ja vidi on"),
            ("ja vidzzu jeje novyj dom", "ja vidi nov dom na ona"),
            ("Ja czital knigu.", "ja by czitaj kniga."),
            ("ja budu czitatj", "ja bud czitaj"),
            ("jesli on sja myjet", "je li on myj sja"),
            ("dom bratogo", "dom na brat"),
            ("on jest starjejsz mjenja", "on je po star od ja"),
            ("najvjeliczejsz gorod", "naj vjelik gorod"),
            ("ty li budjesz pitj vodu?", "ty bud pij voda li?"),
            ("ja by vidjel dom", "ja bud by vidi dom"),
            ("voda nje jest dobra", "voda ne je dobr"),
        ] {
            assert_eq!(transduce_to_prost(high).output, prost, "{high}");
        }
    }
}
