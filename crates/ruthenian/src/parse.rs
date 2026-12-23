//! Obratnyj putj: iz tjekstogo v smysl. Kazzdoje cztjenije jest dokazano: iz jego [`solve`] piszet
//! tje zze slova.
use crate::closed::{DETS, Point, closed};
use crate::english::{Form as English, article, verb as english_verb};
use crate::root::{Pos, roots, today};
use crate::solve::{LINKS, PREPOSITIONS, solve};
use ruthenian_core::{Animacy, Case, Gender, Number, Person};
use std::collections::HashMap;
use std::sync::LazyLock;

/// Odno cztjenije tjekstogo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    /// Zapis, iz jejego [`solve`] piszet tot zze tjekst.
    pub tree: String,
    /// Anglijskij pjerjevod iz togo zze drjevogo.
    pub english: String,
}

/// Forma slovogo i to, czto ona govorit.
#[derive(Clone, Debug)]
enum Shape {
    Noun(Case, Number, Gender),
    Adjective(Case, Number, Gender, bool),
    Present(Person, Number),
    Adverb,
    Command(Number),
    Past(Number),
    Infinitive,
}

/// Ljema, jeje anglijskij smysl i forma.
#[derive(Clone, Debug)]
struct Entry {
    lemma: String,
    gloss: &'static str,
    shape: Shape,
}

/// Vsje formy vsjeh prostyh slovov. Tablica sja strojit odin raz.
fn forms() -> &'static HashMap<String, Vec<Entry>> {
    static FORMS: LazyLock<HashMap<String, Vec<Entry>>> = LazyLock::new(|| {
        let mut all: HashMap<String, Vec<Entry>> = HashMap::new();
        let mut add = |form: String, lemma: &str, gloss, shape| {
            let entry = Entry {
                lemma: lemma.to_owned(),
                gloss,
                shape,
            };
            all.entry(form.to_lowercase()).or_default().push(entry);
        };
        let stored = roots()
            .iter()
            .flat_map(|r| r.glosses().map(|g| (r.form, r.pos, g)));
        for (form, pos, gloss) in stored.chain(today().iter().copied()) {
            let (stem, gender) = crate::word::cited(form, pos);
            match pos {
                Pos::Noun => {
                    for case in Case::ALL {
                        for number in Number::ALL {
                            let shape = Shape::Noun(case, number, gender);
                            add(
                                ruthenian_core::noun(&stem, case, number),
                                form,
                                gloss,
                                shape,
                            );
                        }
                    }
                }
                Pos::Adjective => {
                    for case in Case::ALL {
                        for number in Number::ALL {
                            for gender in Gender::ALL {
                                for life in Animacy::ALL {
                                    for (long, text) in [
                                        (
                                            false,
                                            ruthenian_core::short_adjective(
                                                &stem, case, number, gender, life,
                                            ),
                                        ),
                                        (
                                            true,
                                            ruthenian_core::adjective(
                                                &stem, case, number, gender, life,
                                            ),
                                        ),
                                    ] {
                                        add(
                                            text,
                                            form,
                                            gloss,
                                            Shape::Adjective(case, number, gender, long),
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
                Pos::Verb => {
                    let bare = stem.strip_suffix("sja").unwrap_or(&stem).to_owned();
                    for number in Number::ALL {
                        for person in Person::ALL {
                            let shape = Shape::Present(person, number);
                            add(
                                ruthenian_core::verb(&bare, person, number),
                                form,
                                gloss,
                                shape,
                            );
                        }
                        let order = ruthenian_core::imperative(&bare, Person::Second, number);
                        add(order, form, gloss, Shape::Command(number));
                        for gender in Gender::ALL {
                            let past = ruthenian_core::l_participle(&bare, gender, number);
                            add(past, form, gloss, Shape::Past(number));
                        }
                    }
                    add(
                        ruthenian_core::infinitive(&bare),
                        form,
                        gloss,
                        Shape::Infinitive,
                    );
                }
                Pos::Adverb => add(form.to_owned(), form, gloss, Shape::Adverb),
            }
        }
        all
    });
    &FORMS
}

/// Czastj prjedlozzenijego.
#[derive(Clone, Debug)]
enum Item {
    /// Imja: zapis, pjerjevod, padjezz, czislo, prjedlog v anglijskom.
    Name {
        tree: String,
        english: String,
        case: Case,
        number: Number,
        link: Option<&'static str>,
    },
    /// Glagol: zapis, smysl, lico, czislo, vrjemjeno.
    Act {
        lemma: String,
        gloss: &'static str,
        person: Person,
        number: Number,
        time: u8,
    },
    /// Narjeczije.
    When(String),
    /// Prostoje narjeczije i jego pjerjevod.
    Plain(String, &'static str),
    Not,
}

const PRONOUNS: [(&str, Person, Number, Gender, &str); 7] = [
    (
        "I",
        Person::First,
        Number::Singular,
        Gender::Masculine,
        "me",
    ),
    (
        "you",
        Person::Second,
        Number::Singular,
        Gender::Masculine,
        "you",
    ),
    (
        "he",
        Person::Third,
        Number::Singular,
        Gender::Masculine,
        "him",
    ),
    (
        "she",
        Person::Third,
        Number::Singular,
        Gender::Feminine,
        "her",
    ),
    ("it", Person::Third, Number::Singular, Gender::Neuter, "it"),
    ("we", Person::First, Number::Plural, Gender::Masculine, "us"),
    (
        "they",
        Person::Third,
        Number::Plural,
        Gender::Masculine,
        "them",
    ),
];

/// Njeskoljko cztjenijev odinogo mjestogo jest obyczno, no ne bez konjeca.
const LIMIT: usize = 400;

fn names(tokens: &[String]) -> Vec<(usize, Item)> {
    let mut out = Vec::new();
    let Some(first) = tokens.first() else {
        return out;
    };
    for case in Case::ALL {
        for (name, person, number, gender, object) in PRONOUNS {
            let short = matches!(case, Case::Dative | Case::Accusative)
                && ruthenian_core::clitic_pronoun(person, number, gender, case) == *first;
            if short || ruthenian_core::pronoun(person, number, gender, case) == *first {
                let english = if case == Case::Nominative {
                    name
                } else {
                    object
                };
                out.push((
                    1,
                    Item::Name {
                        tree: name.into(),
                        english: english.into(),
                        case,
                        number,
                        link: None,
                    },
                ));
            }
        }
        for word in closed()
            .into_iter()
            .filter(|w| !w.is_adverb() && w.point == Point::Which)
        {
            let asks = match word.about {
                crate::closed::About::Person => ruthenian_core::who(case),
                crate::closed::About::Thing => ruthenian_core::what(case),
                _ => continue,
            };
            let form = match word.scope {
                crate::closed::Scope::Bare => asks,
                crate::closed::Scope::None => format!("ni{asks}"),
                crate::closed::Scope::Some => format!("nje{asks}"),
            };
            if form == *first {
                let name = word.english();
                let (tree, number) = (name.replace(' ', "_"), Number::Singular);
                out.push((
                    1,
                    Item::Name {
                        tree,
                        english: name,
                        case,
                        number,
                        link: None,
                    },
                ));
            }
        }
    }
    // Prilagatjeljnyje, potom imja; vsje imjut odin padjezz, czislo i rod.
    for count in 0..tokens.len().min(4) {
        let Some(noun) = tokens.get(count) else { break };
        for entry in forms().get(noun).into_iter().flatten() {
            let Shape::Noun(case, number, gender) = entry.shape else {
                continue;
            };
            let mut governed = false;
            let mut paths: Vec<(String, String, bool, bool)> =
                vec![(String::new(), String::new(), false, false)];
            for adj in tokens.iter().take(count) {
                // `tri`, `sjedmj`: czislitjeljnoje do dvadcatjego.
                let count = (3..=20u64).find(|n| {
                    let own = |case| {
                        Animacy::ALL
                            .iter()
                            .any(|life| ruthenian_core::numeral(*n, case, gender, *life) == *adj)
                    };
                    number == Number::Plural
                        && (own(case) || *n > 4 && case == Case::Genitive && own(Case::Accusative))
                });
                if let Some(count) = count {
                    let case = match count > 4 && case == Case::Genitive {
                        true => Some(
                            ruthenian_core::numeral(
                                count,
                                Case::Genitive,
                                gender,
                                Animacy::Inanimate,
                            ) != *adj,
                        ),
                        false => None,
                    };
                    governed |= case == Some(true);
                    paths = paths
                        .into_iter()
                        .map(|(tree, english, long, _)| {
                            (
                                format!("{tree} {count}"),
                                format!("{count} {english}"),
                                long,
                                true,
                            )
                        })
                        .collect();
                    continue;
                }
                let det = DETS.iter().find(|(_, det)| {
                    Animacy::ALL
                        .iter()
                        .any(|life| det.form(case, number, gender, *life) == *adj)
                });
                if let Some((name, _)) = det {
                    let word = name.replace("a_certain", "one");
                    paths = paths
                        .into_iter()
                        .map(|(tree, english, long, _)| {
                            (
                                format!("{tree} {name}"),
                                format!("{word} {english}"),
                                long,
                                true,
                            )
                        })
                        .collect();
                    continue;
                }
                let mut seen: Vec<(&str, bool)> = Vec::new();
                for a in forms().get(adj).into_iter().flatten() {
                    if let Shape::Adjective(c, n, g, long) = a.shape
                        && (c, n, g) == (case, number, gender)
                        && !seen.iter().any(|s| s.0 == a.lemma && s.1 == long)
                    {
                        seen.push((&a.lemma, long));
                    }
                }
                let mut next = Vec::new();
                for (tree, english, _, det) in &paths {
                    for (lemma, long) in &seen {
                        let gloss = forms()
                            .get(adj)
                            .and_then(|all| all.iter().find(|a| a.lemma == *lemma))
                            .map_or("", |a| a.gloss);
                        let name = lemma.trim_end_matches('\'');
                        next.push((
                            format!("{tree} {name}"),
                            format!("{english}{gloss} "),
                            *long,
                            *det,
                        ));
                    }
                }
                paths = next;
            }
            for (tree, english, long, det) in paths {
                let counted = tree.split(' ').any(|w| w.parse::<u64>().is_ok());
                let mark = match number {
                    _ if counted => "",
                    Number::Singular => "",
                    Number::Plural => " many",
                    Number::Dual => " two",
                };
                let the = if long && !det { " the" } else { "" };
                let name = entry.lemma.trim_end_matches('\'');
                let noun = match number {
                    Number::Singular => entry.gloss.to_owned(),
                    _ => plural(entry.gloss),
                };
                let phrase = format!("{english}{noun}");
                let english = match (number, long) {
                    _ if det => phrase,
                    (_, true) => format!("the {phrase}"),
                    (Number::Singular, _) => article(&phrase),
                    (Number::Dual, _) => format!("two {phrase}"),
                    _ => phrase,
                };
                let tree = format!("({name}{tree}{mark}{the})");
                // `sjedmj volkov` stojit i podljezzaszczim, i objektom.
                let cases = match governed {
                    true => vec![Case::Nominative, Case::Accusative],
                    false => vec![case],
                };
                for case in cases {
                    let item = Item::Name {
                        tree: tree.clone(),
                        english: english.clone(),
                        case,
                        number,
                        link: None,
                    };
                    out.push((count + 1, item));
                }
            }
        }
        if out.len() > LIMIT {
            break;
        }
    }
    out
}

fn plural(noun: &str) -> String {
    match noun {
        "man" | "woman" => noun.replace("man", "men"),
        "child" => "children".into(),
        "foot" => "feet".into(),
        "tooth" => "teeth".into(),
        "wolf" => "wolves".into(),
        _ => english_verb(noun, English::Third),
    }
}

/// Vsje vozmozzny naczala ostatogo tjekstogo.
fn items(tokens: &[String]) -> Vec<(usize, Item)> {
    let mut out = Vec::new();
    let Some(first) = tokens.first() else {
        return out;
    };
    let next = tokens.get(1);
    if first == "nje" {
        out.push((1, Item::Not));
    }
    if let Some(word) = closed()
        .into_iter()
        .find(|w| w.is_adverb() && w.spell() == *first)
    {
        out.push((1, Item::When(word.english())));
    }
    for (english, prep, case) in PREPOSITIONS
        .iter()
        .filter(|p| !p.1.is_empty() && p.1 == first)
    {
        let rest = tokens.get(1..).unwrap_or_default();
        for (used, item) in names(rest) {
            if let Item::Name {
                tree,
                english: phrase,
                case: own,
                number,
                ..
            } = item
                && own == *case
                && !prep.is_empty()
            {
                let english_phrase = format!("{english} {phrase}");
                let link = Some(*english);
                out.push((
                    used + 1,
                    Item::Name {
                        tree,
                        english: english_phrase,
                        case: own,
                        number,
                        link,
                    },
                ));
            }
        }
    }
    out.extend(names(tokens));
    let act = |entry: &Entry, person, number, time| Item::Act {
        lemma: entry.lemma.clone(),
        gloss: entry.gloss,
        person,
        number,
        time,
    };
    for entry in forms().get(first).into_iter().flatten() {
        match entry.shape {
            Shape::Present(person, number) => out.push((1, act(entry, person, number, 0))),
            Shape::Command(number) => out.push((1, act(entry, Person::Second, number, 3))),
            Shape::Adverb => out.push((1, Item::Plain(entry.lemma.clone(), entry.gloss))),
            _ => {}
        }
    }
    // Slozzny vrjemjena: `jest dal`, `budu pisatj`.
    for number in Number::ALL {
        for person in Person::ALL {
            let being = ruthenian_core::bytj(person, number) == *first;
            let will = ruthenian_core::future_auxiliary(person, number) == *first;
            for entry in next.and_then(|n| forms().get(n)).into_iter().flatten() {
                match entry.shape {
                    Shape::Past(n) if being && n == number => {
                        out.push((2, act(entry, person, number, 1)));
                    }
                    Shape::Infinitive if will => out.push((2, act(entry, person, number, 2))),
                    _ => {}
                }
            }
        }
    }
    out
}

/// Bjez povtorov: odna forma mozzet stojatj v tablici njeskoljko raz.
fn distinct(items: Vec<(usize, Item)>) -> Vec<(usize, Item)> {
    let mut seen = std::collections::BTreeSet::new();
    items
        .into_iter()
        .filter(|(used, item)| seen.insert(format!("{used}{item:?}")))
        .collect()
}

/// Imja s otnositjeljnoj czastju: `baba, jazze pjejet`.
fn with_relative(tokens: &[String], used: usize, item: &Item) -> Vec<(usize, Item)> {
    let mut out = Vec::new();
    let (
        Item::Name {
            tree,
            english,
            case,
            number,
            link,
        },
        Some(word),
    ) = (item, tokens.get(used))
    else {
        return out;
    };
    let Some(bare) = tree.strip_suffix(')') else {
        return out;
    };
    // Vjelika bukva ljemy znaczit oduszevljeno; `baba` jest zzenszczina po smyslu.
    let person = tree.trim_start_matches('(').starts_with(char::is_uppercase)
        || ["woman", "grandmother", "man", "child"]
            .iter()
            .any(|w| english.ends_with(w));
    for own in [Case::Nominative, Case::Accusative, Case::Genitive] {
        let agrees = Gender::ALL.iter().any(|gender| {
            Animacy::ALL
                .iter()
                .any(|life| ruthenian_core::relative(own, *number, *gender, *life) == *word)
        });
        if !agrees {
            continue;
        }
        let which = Item::Name {
            tree: "which".into(),
            english: "which".into(),
            case: own,
            number: *number,
            link: None,
        };
        for end in (used + 2..=tokens.len()).rev() {
            let mut readings = Vec::new();
            let body = tokens.get(used + 1..end).unwrap_or_default();
            split(body, &mut vec![which.clone()], &mut readings);
            let Some(inner) = readings.iter().find_map(|items| build(items)) else {
                continue;
            };
            // `which` stojit v anglijskom prjed czastju, a v drjevi na svojem mjesti.
            let said: Vec<&str> = inner.english.split(' ').filter(|w| *w != "which").collect();
            let said = said.join(" ");
            out.push((
                end,
                Item::Name {
                    tree: format!("{bare} {})", inner.tree),
                    english: format!("{english} {} {said}", if person { "who" } else { "which" }),
                    case: *case,
                    number: *number,
                    link: *link,
                },
            ));
        }
    }
    out
}

fn split(tokens: &[String], items_so_far: &mut Vec<Item>, out: &mut Vec<Vec<Item>>) {
    if out.len() >= LIMIT {
        return;
    }
    if tokens.is_empty() {
        out.push(items_so_far.clone());
        return;
    }
    let mut all = distinct(items(tokens));
    let described: Vec<(usize, Item)> = all
        .iter()
        .flat_map(|(used, item)| with_relative(tokens, *used, item))
        .collect();
    all.extend(described);
    for (used, item) in all {
        // Odna czastj imjejet odino podljezzaszczeje i odin objekt bjez prjedlogogo.
        let role = |item: &Item| match item {
            Item::Name {
                case: Case::Nominative,
                link: None,
                ..
            } => 1,
            Item::Name {
                case: Case::Accusative | Case::Genitive,
                link: None,
                ..
            } => 2,
            Item::Name {
                case: Case::Dative | Case::Instrumental,
                link: None,
                ..
            } => 3,
            Item::Name { link: None, .. } => 9,
            _ => 0,
        };
        let own = role(&item);
        if own == 9 || own > 0 && items_so_far.iter().any(|i| role(i) == own) {
            continue;
        }
        // Odna czastj imjejet odin glagol.
        let second = matches!(item, Item::Act { .. })
            && items_so_far.iter().any(|i| matches!(i, Item::Act { .. }));
        if second {
            continue;
        }
        items_so_far.push(item);
        split(tokens.get(used..).unwrap_or_default(), items_so_far, out);
        items_so_far.pop();
    }
}

/// Glagoly bjez objekta: `idti` nikogo nje idjet.
const ALONE: [&str; 16] = [
    "go",
    "come",
    "sleep",
    "sit",
    "stand",
    "lie",
    "run",
    "fly",
    "live",
    "die",
    "fall",
    "arrive",
    "disappear",
    "shine",
    "flow",
    "grow",
];

/// Zapis i pjerjevod iz czastjev, jesli ona dajut odno prjedlozzenije.
fn build(items: &[Item]) -> Option<Reading> {
    let (lemma, gloss, person, number, time) = items.iter().find_map(|i| match i {
        Item::Act {
            lemma,
            gloss,
            person,
            number,
            time,
        } => Some((lemma, *gloss, *person, *number, *time)),
        _ => None,
    })?;
    let not = items.iter().any(|i| matches!(i, Item::Not));
    let (mut subject, mut object, mut rest, mut whens) = (None, None, Vec::new(), Vec::new());
    let never = |tree: &str| ["nobody", "nothing"].contains(&tree);
    let mut nobody = false;
    for item in items {
        match item {
            Item::Plain(lemma, gloss) => rest.push((lemma.clone(), (*gloss).to_owned())),
            Item::When(name) => {
                nobody |= name == "never" || name.starts_with("no");
                whens.push(name.clone());
            }
            Item::Name {
                tree,
                english,
                case,
                number: own,
                link,
            } => {
                nobody |= never(tree);
                match (case, link) {
                    (_, Some(link)) => rest.push((format!("({link} {tree})"), english.clone())),
                    (Case::Nominative, _) if subject.is_none() && *own == number => {
                        subject = Some((tree.clone(), english.clone()));
                    }
                    (Case::Accusative | Case::Genitive, _) if object.is_none() => {
                        object = Some((tree.clone(), english.clone()));
                    }
                    (Case::Dative, _) => {
                        rest.push((format!("(to {tree})"), format!("to {english}")))
                    }
                    (Case::Instrumental, _) => {
                        rest.push((format!("(by {tree})"), format!("with {english}")));
                    }
                    _ => return None,
                }
            }
            _ => {}
        }
    }
    if object.is_some() && ALONE.contains(&gloss) {
        return None;
    }
    let command = time == 3;
    if subject.is_none() && !command {
        let own = PRONOUNS.iter().find(|p| p.1 == person && p.2 == number)?;
        // Trjetjego licogo bjez imjenjego nje znajem: `he or she`.
        let (silent, who) = match (person, number) {
            (Person::Third, Number::Singular) => ("_", "he or she"),
            (Person::Third, _) => ("_", own.0),
            _ => ("", own.0),
        };
        subject = Some((format!("{silent}{}", own.0), who.into()));
    }
    let mut tree = String::from("(");
    tree.push_str(
        ["", "past ", "will ", "do "]
            .get(usize::from(time))
            .copied()
            .unwrap_or(""),
    );
    if not && !nobody {
        tree.push_str("not ");
    }
    tree.push_str(lemma.trim_end_matches('\''));
    let third = person == Person::Third && number == Number::Singular;
    let negative = not && !nobody;
    let act = match (time, negative) {
        (0, false) => english_verb(gloss, if third { English::Third } else { English::Base }),
        (0, true) => format!("{} not {gloss}", if third { "does" } else { "do" }),
        (1, no) => format!(
            "{}{} {}",
            if third { "has" } else { "have" },
            if no { " not" } else { "" },
            english_verb(gloss, English::Done)
        ),
        (2, no) => format!("will{} {gloss}", if no { " not" } else { "" }),
        (_, no) => format!("{}{gloss}", if no { "do not " } else { "" }),
    };
    // Vopros: `what do you see`; o podljezzaszczim: `who sees you`.
    let asks = |phrase: &str| ["who", "what"].contains(&phrase);
    let about_subject = subject.as_ref().is_some_and(|s| asks(&s.1));
    let asked = object.as_ref().filter(|o| asks(&o.1)).cloned();
    let when = whens
        .iter()
        .any(|w| ["where", "when", "how", "why", "where to"].contains(&w.as_str()));
    let question = !about_subject && (asked.is_some() || when);
    let act = match (question, time, &subject) {
        (true, 0, Some((_, who))) => {
            let not = if negative { " not" } else { "" };
            format!("{} {who}{not} {gloss}", if third { "does" } else { "do" })
        }
        (true, 1 | 2, Some((_, who))) => match act.split_once(' ') {
            Some((first, rest)) => format!("{first} {who} {rest}"),
            None => act,
        },
        _ => act,
    };
    let mut english: Vec<String> = whens.clone();
    english.extend(asked.iter().map(|o| o.1.clone()));
    for (own, phrase) in subject.iter() {
        tree.push_str(&format!(" {own}"));
        if !question {
            english.push(phrase.clone());
        }
    }
    english.push(act);
    for (own, phrase) in object.iter().chain(&rest) {
        tree.push_str(&format!(" {own}"));
        if asked.as_ref().is_none_or(|a| a.0 != *own) {
            english.push(phrase.clone());
        }
    }
    for when in &whens {
        tree.push_str(&format!(" {}", when.replace(' ', "_")));
    }
    tree.push(')');
    {
        let end = if question || about_subject { "?" } else { "" };
        Some(Reading {
            tree,
            english: english.join(" ") + end,
        })
    }
}

fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '-'))
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Klitika i polno mjestoimjenije jesut odno slovo: `ji`, `jej`.
fn full(word: String) -> String {
    for (_, person, number, gender, _) in PRONOUNS {
        for case in [Case::Dative, Case::Accusative] {
            if ruthenian_core::clitic_pronoun(person, number, gender, case) == word {
                return ruthenian_core::pronoun(person, number, gender, case);
            }
        }
    }
    word
}

fn same_words(a: &str, b: &str) -> bool {
    let all = |text: &str| -> Vec<String> { words(text).into_iter().map(full).collect() };
    let (mut a, mut b) = (all(a), all(b));
    a.sort();
    b.sort();
    a == b
}

fn clause(tokens: &[String]) -> Vec<Reading> {
    let mut all = Vec::new();
    split(tokens, &mut Vec::new(), &mut all);
    let mut out: Vec<Reading> = Vec::new();
    for reading in all.iter().filter_map(|items| build(items)) {
        if !out.contains(&reading) {
            out.push(reading);
        }
    }
    // Sojuzy: prjed jimi jest odna czastj, po jih druga.
    for (english, link) in LINKS {
        let link: Vec<String> = words(link);
        for at in 1..tokens.len().saturating_sub(link.len()) {
            if tokens.get(at..at + link.len()) != Some(&link[..]) {
                continue;
            }
            let left = clause(tokens.get(..at).unwrap_or_default());
            if left.is_empty() {
                continue;
            }
            for right in clause(tokens.get(at + link.len()..).unwrap_or_default()) {
                for left in &left {
                    let head = left.tree.strip_suffix(')').unwrap_or(&left.tree);
                    out.push(Reading {
                        tree: format!("{head} ({english} {}))", right.tree),
                        english: format!("{} {english} {}", left.english, right.english),
                    });
                }
            }
        }
    }
    out
}

/// Vsje cztjenija tjekstogo. Pusto znaczit: biblioteka jego nje rozumjet.
///
/// ```
/// let read = ruthenian::parse("Baba czitajet novu knigu.");
/// assert_eq!(read[0].english, "a woman reads a new book");
/// ```
pub fn parse(text: &str) -> Vec<Reading> {
    let whole = proven(text);
    if !whole.is_empty() {
        return whole;
    }
    // Dvje misli czerjez zapjataju: kazzdaja sja czitajet sama.
    let parts: Vec<Vec<Reading>> = text.split(',').map(proven).collect();
    if parts.len() < 2 || parts.iter().any(Vec::is_empty) {
        return whole;
    }
    let first: Vec<&Reading> = parts.iter().filter_map(|part| part.first()).collect();
    let join = |f: &dyn Fn(&Reading) -> &str, between: &str| {
        first.iter().map(|r| f(r)).collect::<Vec<_>>().join(between)
    };
    vec![Reading {
        tree: join(&|r| &r.tree, " , "),
        english: join(&|r| &r.english, ", "),
    }]
}

fn proven(text: &str) -> Vec<Reading> {
    let mut out: Vec<Reading> = Vec::new();
    for reading in clause(&words(text)).into_iter().take(LIMIT) {
        if out.iter().all(|r| r.english != reading.english)
            && same_words(&solve(&reading.tree).text, text)
        {
            out.push(reading);
        }
    }
    // Dvojstvjennoje czislo jest rjedko: takoje cztjenije stojit poslje.
    out.sort_by_key(|r| r.tree.matches(" two").count());
    out
}
