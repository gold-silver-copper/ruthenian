//! Rjeszenije prjedlozzenijego. Czelovjek davajet malo, a zakony nahodjat ostaljno.
//!
//! Kazzdyj uzl imjejet mnozzestvo vozmozznyh znaczenijev kazzdogo priznakogo. Zakon toljko
//! udaljajet znaczenija, poetomu rjezuljtat nje zavisit od porjadokogo zakonov.
use crate::closed::{About, Point, Scope};
use crate::root::{Pos, roots};
use crate::word::Word;
use ruthenian_core::{Animacy, Case, Gender, Number, Person};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

/// Priznak uzlogo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Feature {
    /// Slovo iz njeskoljkov podobnyh.
    Word,
    /// Padjezz.
    Case,
    /// Czislo.
    Number,
    /// Rod.
    Gender,
    /// Lico.
    Person,
    /// Vrjemjeno.
    Tense,
    /// Kratka ili dolga forma prilagatjeljnogo.
    Style,
}

const CASES: [(&str, Case); 7] = [
    ("nominative", Case::Nominative),
    ("genitive", Case::Genitive),
    ("dative", Case::Dative),
    ("accusative", Case::Accusative),
    ("instrumental", Case::Instrumental),
    ("locative", Case::Locative),
    ("ablative", Case::Ablative),
];
const NUMBERS: [(&str, Number); 3] = [
    ("singular", Number::Singular),
    ("plural", Number::Plural),
    ("dual", Number::Dual),
];
const GENDERS: [(&str, Gender); 3] = [
    ("masculine", Gender::Masculine),
    ("feminine", Gender::Feminine),
    ("neuter", Gender::Neuter),
];
const PERSONS: [(&str, Person); 3] = [
    ("third", Person::Third),
    ("first", Person::First),
    ("second", Person::Second),
];
const TENSES: [&str; 4] = ["present", "past", "future", "command"];
const STYLES: [&str; 2] = ["a new description", "the known one"];

fn names(feature: Feature) -> Vec<&'static str> {
    match feature {
        Feature::Word => Vec::new(),
        Feature::Case => CASES.iter().map(|x| x.0).collect(),
        Feature::Number => NUMBERS.iter().map(|x| x.0).collect(),
        Feature::Gender => GENDERS.iter().map(|x| x.0).collect(),
        Feature::Person => PERSONS.iter().map(|x| x.0).collect(),
        Feature::Tense => TENSES.to_vec(),
        Feature::Style => STYLES.to_vec(),
    }
}

/// Zakon, izze jest udalil znaczenija.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reason {
    /// Uzl, jako czelovjek jest jega nazval.
    pub node: String,
    /// Priznak.
    pub feature: Feature,
    /// Znaczenija, jazze sut ostali.
    pub left: Vec<String>,
    /// Priczina.
    pub because: String,
}

/// Otkryt vopros: zakony dopuskajut njeskoljko, i tjekst zavisit ot vyborogo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ambiguity {
    /// Uzl.
    pub node: String,
    /// Priznak.
    pub feature: Feature,
    /// Vybrano znaczenije.
    pub taken: String,
    /// Drugije znaczenija i jih tjekst.
    pub others: Vec<(String, String)>,
}

/// Dva zakona, jazze nje mogut bytj vmjestje.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clash {
    /// Uzl.
    pub node: String,
    /// Priznak.
    pub feature: Feature,
    /// Priczina, jazze nje jest prinjata.
    pub refused: String,
}

/// Otvjet: vsjegda s tjekstom.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Solved {
    /// Gotovo prjedlozzenije.
    pub text: String,
    /// Bukvaljno anglijskoje tolkovanije slovov.
    pub literal: String,
    /// Priczina kazzdogo rjeszenijego.
    pub why: Vec<Reason>,
    /// Otkryty voprosy.
    pub open: Vec<Ambiguity>,
    /// Protivorjeczija.
    pub clashes: Vec<Clash>,
    /// Czasti vhodogo, jih biblioteka nje jest ponjala.
    pub unknown: Vec<String>,
}

#[derive(Clone, Debug)]
enum Head {
    Verb,
    Noun,
    Adjective,
    /// Licno mjestoimjenije i jego mjesto v zapisi.
    Pronoun,
    /// `kto`, `czto` i jih `ni-`, `nje-`.
    Asked(crate::Closed),
    /// `sjej`, `moj`, `kazzdyj` pjerjed imjenjem.
    Det(crate::closed::Det),
    /// Prostoje narjeczije: `domoj`.
    Plain(String),
    /// `izze`, `jazze` v otnositjeljnoj czasti.
    Relative(Animacy),
    /// `gdje`, `kogda`, `vsjegda`: stojit pjerjed glagolom.
    Adverb(crate::Closed),
}

#[derive(Clone, Debug)]
struct Node {
    /// Czastj prjedlozzenijego, v jej uzl stojit.
    clause: usize,
    name: String,
    head: Head,
    words: Vec<Word>,
    preposition: &'static str,
    /// Mnozzestva znaczenijev: bit jest porjadok v spisku.
    sets: [(Feature, u32); 7],
    negative: bool,
    /// Uzl jest izvjestn i nje jest napisan.
    silent: bool,
    /// Otnositjeljna czastj, jaza opisyvajet to imja.
    relative: Option<usize>,
}

const FEATURES: [Feature; 7] = [
    Feature::Word,
    Feature::Case,
    Feature::Number,
    Feature::Gender,
    Feature::Person,
    Feature::Tense,
    Feature::Style,
];

type Var = (usize, Feature);

enum Law {
    Is(Var, u32, String),
    Same(Var, Var, String),
}

/// Vhod: `(verb subject object …)`, gdje slovo jest anglijskij smysl ili rusinskaja ljema.
#[derive(Clone, Debug)]
enum Tree {
    Atom(String),
    List(Vec<Tree>),
}

fn read_tree(source: &str) -> Tree {
    let mut stack = vec![Vec::new()];
    let spaced = source.replace('(', " ( ").replace(')', " ) ");
    for token in spaced.split_whitespace() {
        match token {
            "(" => stack.push(Vec::new()),
            ")" => {
                if stack.len() > 1
                    && let Some(done) = stack.pop()
                    && let Some(outer) = stack.last_mut()
                {
                    outer.push(Tree::List(done));
                }
            }
            word => {
                if let Some(open) = stack.last_mut() {
                    open.push(Tree::Atom(word.to_owned()));
                }
            }
        }
    }
    while stack.len() > 1 {
        if let (Some(done), Some(outer)) = (stack.pop(), stack.last_mut()) {
            outer.push(Tree::List(done));
        }
    }
    let mut top = stack.pop().unwrap_or_default();
    match top.len() {
        1 => top.remove(0),
        _ => Tree::List(top),
    }
}

/// Slova dlja anglijskogo smyslogo ili ljemy.
fn lookup(name: &str, pos: Pos, prefer: &[(String, usize)]) -> Vec<Word> {
    let mut words = candidates(name, pos);
    if let Some((_, first)) = prefer.iter().find(|(node, _)| node == name)
        && *first < words.len()
    {
        words.rotate_left(*first);
    }
    words
}

/// Rozobrany slova.
type Known = HashMap<(&'static str, Pos), Option<Word>>;

/// Drjevo slovogo, jezze biblioteka strojit sama. Rozbor jest dolg, poetomu sja djelajet odin raz.
fn built_word(form: &'static str, pos: Pos) -> Option<Word> {
    static KNOWN: LazyLock<Mutex<Known>> = LazyLock::new(Mutex::default);
    let known = KNOWN
        .lock()
        .ok()
        .and_then(|known| known.get(&(form, pos)).cloned());
    known.unwrap_or_else(|| {
        let word = crate::word::read(form)
            .into_iter()
            .find(|w| w.class().pos == pos);
        if let Ok(mut known) = KNOWN.lock() {
            known.insert((form, pos), word.clone());
        }
        word
    })
}

fn candidates(name: &str, pos: Pos) -> Vec<Word> {
    let bare = name.replace('_', " ");
    let mut known: Vec<Word> = roots()
        .iter()
        .filter(|r| {
            r.pos == pos
                && (r.glosses().any(|g| g == bare) || r.form.trim_end_matches('\'') == name)
        })
        .map(Word::Root)
        .collect();
    known.sort_by_key(|w| w.root().gloss != bare);
    // Potom slova, jih biblioteka strojit sama: `czitatj`, `gorodsk`.
    let built = crate::root::today().iter().filter(|(form, kind, gloss)| {
        *kind == pos && (*gloss == bare || form.trim_end_matches('\'') == name)
    });
    let built = built.filter_map(|(form, ..)| built_word(form, pos));
    let known: Vec<Word> = known.into_iter().chain(built.take(4)).collect();
    if !known.is_empty() {
        return known;
    }
    let read = crate::word::read(name)
        .into_iter()
        .filter(|w| w.class().pos == pos);
    read.take(1).collect()
}

pub(crate) const PREPOSITIONS: [(&str, &str, Case); 26] = [
    ("in", "v", Case::Locative),
    ("on", "na", Case::Locative),
    ("into", "v", Case::Accusative),
    ("onto", "na", Case::Accusative),
    ("to", "", Case::Dative),
    ("toward", "k", Case::Dative),
    ("with", "s", Case::Instrumental),
    ("by", "", Case::Instrumental),
    ("without", "bjez", Case::Genitive),
    ("from", "ot", Case::Ablative),
    ("of", "", Case::Genitive),
    ("under", "pod", Case::Instrumental),
    ("across", "czerjez", Case::Accusative),
    ("through", "skvozj", Case::Accusative),
    ("over", "nad", Case::Instrumental),
    ("before", "pjerjed", Case::Instrumental),
    ("behind", "za", Case::Instrumental),
    ("between", "mjezzdu", Case::Instrumental),
    ("out_of", "iz", Case::Ablative),
    ("up_to", "do", Case::Ablative),
    ("near", "okolo", Case::Genitive),
    ("at", "u", Case::Genitive),
    ("for", "dlja", Case::Genitive),
    ("against", "protiv", Case::Genitive),
    ("instead_of", "vmjesto", Case::Genitive),
    ("about", "o", Case::Locative),
];

/// Slovo sjetky po anglijskomu smyslu ili po pisjmu.
fn grid(name: &str) -> Option<crate::Closed> {
    let bare = name.replace('_', " ");
    crate::closed()
        .into_iter()
        .find(|w| w.english() == bare || w.spell() == name)
}

/// Sojuzy: anglijskoje slovo i rusinskoje so zapjatojej, jesli ona nuzzna.
pub(crate) const LINKS: [(&str, &str); 7] = [
    ("that", ", czto"),
    ("if", ", jesli"),
    ("because", ", potomu czto"),
    ("when", ", kogda"),
    ("and", " i"),
    ("but", ", no"),
    ("or", " ili"),
];

/// Anglijskije glagoly, u kotoryh `in` i `on` jesut cjelj putjego: `put on` jest `put onto`. Glagol
/// `go` govorit `into` sam, a `go in the night` jest mjesto ili vrjemjeno.
const MOVING: [&str; 8] = [
    "put", "lay", "throw", "place", "set", "hang", "drop", "pour",
];

struct Builder {
    nodes: Vec<Node>,
    laws: Vec<Law>,
    unknown: Vec<String>,
    /// Slovo, jezze jest vybrano vmjesto pjervogo.
    prefer: Vec<(String, usize)>,
    /// Nomjer tjekuszczej czasti i koliko jih jest.
    clause: usize,
    clauses: usize,
    /// Sojuzy czastjev po porjadoku.
    links: Vec<String>,
    /// Imja, jego otnositjeljna czastj opisyvajet, i jego oduszevljennostj.
    described: Option<(usize, Animacy)>,
}

fn bit<T: PartialEq>(all: &[(&str, T)], value: T) -> u32 {
    all.iter().position(|x| x.1 == value).map_or(0, |i| 1 << i)
}

impl Builder {
    fn node(&mut self, name: &str, head: Head, words: Vec<Word>) -> usize {
        let full = |feature: Feature| match feature {
            Feature::Word => 1,
            _ => (1u32 << names(feature).len()) - 1,
        };
        self.nodes.push(Node {
            clause: self.clause,
            name: name.to_owned(),
            sets: FEATURES.map(|f| (f, full(f))),
            head,
            words,
            preposition: "",
            negative: false,
            silent: false,
            relative: None,
        });
        self.nodes.len() - 1
    }

    fn is(&mut self, var: Var, set: u32, why: impl Into<String>) {
        self.laws.push(Law::Is(var, set, why.into()));
    }

    fn noun(&mut self, tree: &Tree) -> Option<usize> {
        let (name, rest): (&str, &[Tree]) = match tree {
            Tree::Atom(name) => (name, &[]),
            Tree::List(items) => match items.split_first() {
                Some((Tree::Atom(name), rest)) => (name, rest),
                _ => return None,
            },
        };
        if name == "which"
            && let Some((noun, life)) = self.described
        {
            let id = self.node(name, Head::Relative(life), Vec::new());
            self.is((id, Feature::Person), 1, "it stands for a noun");
            for f in [Feature::Number, Feature::Gender] {
                let why = "\"which\" agrees with the noun it describes".to_owned();
                self.laws.push(Law::Same((id, f), (noun, f), why));
            }
            return Some(id);
        }
        // `_she`: podljezzaszcze jest izvjestno i nje jest napisano.
        let (name, silent) = match name.strip_prefix('_') {
            Some(bare) => (bare, true),
            None => (name, false),
        };
        let pronoun = match name {
            "I" => Some((1, 0)),
            "we" => Some((1, 1)),
            "you" => Some((2, 0)),
            "he" | "she" | "it" => Some((0, 0)),
            "they" => Some((0, 1)),
            _ => None,
        };
        if let Some((person, number)) = pronoun {
            let id = self.node(name, Head::Pronoun, Vec::new());
            if let Some(node) = self.nodes.get_mut(id) {
                node.silent = silent;
            }
            self.is(
                (id, Feature::Person),
                1 << person,
                format!("the word \"{name}\""),
            );
            self.is(
                (id, Feature::Number),
                1 << number,
                format!("the word \"{name}\""),
            );
            let gender = match name {
                "he" => Some(Gender::Masculine),
                "she" => Some(Gender::Feminine),
                "it" => Some(Gender::Neuter),
                _ => None,
            };
            if let Some(gender) = gender {
                self.is(
                    (id, Feature::Gender),
                    bit(&GENDERS, gender),
                    format!("the word \"{name}\""),
                );
            }
            return Some(id);
        }
        if let Some(word) = grid(name).filter(|w| !w.is_adverb() && w.point == Point::Which) {
            let id = self.node(name, Head::Asked(word), Vec::new());
            self.is((id, Feature::Person), 1, "it asks for a third person");
            self.is((id, Feature::Number), 1, "it has no plural");
            let gender = match word.about {
                About::Person => Gender::Masculine,
                _ => Gender::Neuter,
            };
            self.is(
                (id, Feature::Gender),
                bit(&GENDERS, gender),
                "its own gender",
            );
            return Some(id);
        }
        let words = lookup(name, Pos::Noun, &self.prefer);
        if words.is_empty() {
            self.unknown.push(name.to_owned());
            return None;
        }
        let id = self.node(name, Head::Noun, words.clone());
        self.is((id, Feature::Person), 1, "a noun is third person");
        if let Some(word) = words.first() {
            let gender = word.class().gender;
            self.is(
                (id, Feature::Gender),
                bit(&GENDERS, gender),
                format!("{} itself", word.lemma()),
            );
        }
        for item in rest {
            match item {
                Tree::Atom(mark) if mark.parse::<u64>().is_ok() => {
                    let value = mark.parse().unwrap_or(1);
                    let set = match value {
                        1 => 1,
                        2 => 4,
                        _ => 2,
                    };
                    self.is((id, Feature::Number), set, format!("\"{mark}\" things"));
                    let count = crate::closed::Det::Count(value);
                    let det = self.node(mark, Head::Det(count), Vec::new());
                    for f in [Feature::Case, Feature::Number, Feature::Gender] {
                        let why = format!("\"{mark}\" agrees with its noun");
                        self.laws.push(Law::Same((det, f), (id, f), why));
                    }
                }
                Tree::Atom(mark) if mark == "many" => self.is((id, Feature::Number), 2, "\"many\""),
                Tree::Atom(mark) if mark == "one" => self.is((id, Feature::Number), 1, "\"one\""),
                Tree::Atom(mark) if mark == "two" => self.is((id, Feature::Number), 4, "\"two\""),
                Tree::Atom(name) if name == "the" => {
                    self.nodes.get_mut(id)?.name = format!("the {}", self.nodes.get(id)?.name);
                }
                Tree::Atom(name) if crate::closed::DETS.iter().any(|d| d.0 == name) => {
                    let Some((_, det)) = crate::closed::DETS.iter().find(|d| d.0 == name) else {
                        continue;
                    };
                    let det = self.node(name, Head::Det(*det), Vec::new());
                    for f in [Feature::Case, Feature::Number, Feature::Gender] {
                        let why = format!("\"{name}\" agrees with its noun");
                        self.laws.push(Law::Same((det, f), (id, f), why));
                    }
                }
                Tree::Atom(name) => {
                    let words = lookup(name, Pos::Adjective, &self.prefer);
                    if words.is_empty() {
                        self.unknown.push(name.clone());
                        continue;
                    }
                    let adj = self.node(name, Head::Adjective, words);
                    // Po `moj`, `sjej`, `kazzdyj` vjeszczj jest izvjestna: forma jest dolga.
                    let known = rest.iter().any(|t| {
                        matches!(t, Tree::Atom(a) if a == "the" || a != "a_certain"
                            && crate::closed::DETS.iter().any(|d| d.0 == a))
                    });
                    if known {
                        self.is((adj, Feature::Style), 2, "\"the\"");
                    }
                    for f in [Feature::Case, Feature::Number, Feature::Gender] {
                        let why =
                            format!("\"{name}\" agrees with \"{}\"", self.nodes.get(id)?.name);
                        self.laws.push(Law::Same((adj, f), (id, f), why));
                    }
                }
                Tree::List(parts)
                    if parts
                        .iter()
                        .any(|p| matches!(p, Tree::Atom(a) if a == "which")) =>
                {
                    let life = self.nodes.get(id).and_then(|n| n.words.first());
                    let life = match life.is_some_and(|w| w.class().animate) {
                        true => Animacy::Animate,
                        false => Animacy::Inanimate,
                    };
                    let (outer, before) = (self.clause, self.described.replace((id, life)));
                    self.clause = self.clauses;
                    self.clauses += 1;
                    self.links.push(RELATIVE.to_owned());
                    if let Some(node) = self.nodes.get_mut(id) {
                        node.relative = Some(self.clause);
                    }
                    // `(which sing)` i `(sing which)` jesut odno.
                    let mut parts = parts.clone();
                    if matches!(parts.first(), Some(Tree::Atom(a)) if a == "which")
                        && parts.len() > 1
                    {
                        parts.swap(0, 1);
                    }
                    self.clause(&Tree::List(parts));
                    self.clause = outer;
                    self.described = before;
                }
                Tree::List(_) => self.adjunct(item, false),
            }
        }
        Some(id)
    }

    /// Czastj v prjedlozzenji: `(that …)`, `(if …)`, `(because …)`, `(and …)`.
    fn inner(&mut self, tree: &Tree) -> bool {
        let Tree::List(items) = tree else {
            return false;
        };
        let Some((Tree::Atom(head), rest)) = items.split_first() else {
            return false;
        };
        let Some((_, link)) = LINKS.iter().find(|l| l.0 == head) else {
            return false;
        };
        let body = match rest {
            [Tree::List(inner)] => Tree::List(inner.clone()),
            _ => Tree::List(rest.to_vec()),
        };
        let outer = self.clause;
        self.clause = self.clauses;
        self.clauses += 1;
        self.links.push((*link).to_owned());
        self.clause(&body);
        self.clause = outer;
        true
    }

    fn adjunct(&mut self, tree: &Tree, moving: bool) {
        if let Tree::List(items) = tree
            && let [Tree::Atom(name), inner] = &items[..]
            && let Some((_, word, case)) = PREPOSITIONS.iter().find(|p| p.0 == name)
            && let Some(id) = self.noun(inner)
        {
            if let Some(node) = self.nodes.get_mut(id) {
                node.preposition = word;
            }
            // `kladu na stol`, no `ljezzit na stoli`: glagol dvizzenijego trjebujet cjelj.
            let (case, why) = match (*case, moving) {
                (Case::Locative, true) => (Case::Accusative, "the verb moves it there".to_owned()),
                (case, _) => (case, format!("\"{name}\" takes this case")),
            };
            self.is((id, Feature::Case), bit(&CASES, case), why);
        } else {
            self.unknown.push(format!("{tree:?}"));
        }
    }

    fn clause(&mut self, tree: &Tree) {
        let items = match tree {
            Tree::List(items) => items.clone(),
            atom => vec![atom.clone()],
        };
        let mut items = items.into_iter().peekable();
        let (mut negative, mut tense) = (false, None);
        let mut head = None;
        let mut first = Vec::new();
        for item in items.by_ref() {
            match item {
                Tree::Atom(word) => match word.as_str() {
                    "not" => negative = true,
                    "past" | "did" => tense = Some(1),
                    "will" => tense = Some(2),
                    "do" | "!" => tense = Some(3),
                    // `(where go you)`: vopros mozzet stojatj pjerjed glagolom.
                    _ if grid(&word).is_some() => first.push(Tree::Atom(word)),
                    _ => {
                        head = Some(word);
                        break;
                    }
                },
                Tree::List(_) => break,
            }
        }
        let Some(name) = head else { return };
        let items: Vec<Tree> = first.into_iter().chain(items).collect();
        // `ni-` jest otricanije cjelogo prjedlozzenijego.
        negative |= items.iter().any(
            |item| matches!(item, Tree::Atom(a) if grid(a).is_some_and(|w| w.scope == Scope::None)),
        );
        let words = lookup(&name, Pos::Verb, &self.prefer);
        if words.is_empty() {
            self.unknown.push(name.clone());
        }
        let verb = self.node(&name, Head::Verb, words);
        if let Some(node) = self.nodes.get_mut(verb) {
            node.negative = negative;
        }
        if let Some(tense) = tense {
            self.is((verb, Feature::Tense), 1 << tense, "the mark of time");
        } else {
            self.is((verb, Feature::Tense), 1, "no mark of time: the present");
        }
        let moving = self
            .nodes
            .get(verb)
            .and_then(|n| n.words.first())
            .is_some_and(|word| {
                let gloss = crate::root::today()
                    .iter()
                    .find(|t| t.0 == word.lemma())
                    .map(|t| t.2);
                MOVING.contains(&gloss.unwrap_or(word.root().gloss))
            });
        let mut place = usize::from(tense == Some(3));
        if place == 1 {
            self.is(
                (verb, Feature::Person),
                bit(&PERSONS, Person::Second),
                "a command",
            );
        }
        for item in items {
            let adjunct = matches!(&item, Tree::List(parts)
                if matches!(parts.first(), Some(Tree::Atom(p)) if PREPOSITIONS.iter().any(|x| x.0 == p)));
            if adjunct {
                self.adjunct(&item, moving);
                continue;
            }
            if let Tree::Atom(name) = &item
                && let Some(word) = grid(name).filter(|w| w.is_adverb())
            {
                self.node(name, Head::Adverb(word), Vec::new());
                continue;
            }
            if self.inner(&item) {
                continue;
            }
            // `domoj` nje jest imja, no moglo by bytj: snaczala iszczem imja.
            if let Tree::Atom(name) = &item
                && lookup(name, Pos::Noun, &[]).is_empty()
                && let Some(word) = lookup(name, Pos::Adverb, &[]).first()
            {
                self.node(name, Head::Plain(word.lemma()), Vec::new());
                continue;
            }
            let Some(id) = self.noun(&item) else { continue };
            match place {
                0 => {
                    self.is(
                        (id, Feature::Case),
                        bit(&CASES, Case::Nominative),
                        "it is the subject",
                    );
                    for f in [Feature::Person, Feature::Number, Feature::Gender] {
                        let why = format!("\"{name}\" agrees with its subject");
                        self.laws.push(Law::Same((verb, f), (id, f), why));
                    }
                }
                _ => {
                    let (case, why) = match negative {
                        true => (Case::Genitive, "the object of a negated verb"),
                        false => (Case::Accusative, "it is the object"),
                    };
                    self.is((id, Feature::Case), bit(&CASES, case), why);
                }
            }
            place += 1;
        }
    }
}

fn get(nodes: &[Node], (id, feature): Var) -> u32 {
    nodes
        .get(id)
        .and_then(|n| n.sets.iter().find(|s| s.0 == feature))
        .map_or(0, |s| s.1)
}

fn set(nodes: &mut [Node], (id, feature): Var, value: u32) {
    if let Some(slot) = nodes
        .get_mut(id)
        .and_then(|n| n.sets.iter_mut().find(|s| s.0 == feature))
    {
        slot.1 = value;
    }
}

fn shown(feature: Feature, node: &Node, set: u32) -> Vec<String> {
    let all: Vec<String> = match feature {
        Feature::Word => node.words.iter().map(Word::lemma).collect(),
        _ => names(feature).into_iter().map(str::to_owned).collect(),
    };
    all.into_iter()
        .enumerate()
        .filter(|(i, _)| set & (1 << i) != 0)
        .map(|(_, n)| n)
        .collect()
}

/// Rjeszajet prjedlozzenije, dano jako `(verb subject object …)`.
///
/// ```
/// let solved = ruthenian::solve("(vjedsti I (cow young))");
/// assert_eq!(solved.text, "Vjedu molodu korovu.");
/// ```
pub fn solve(source: &str) -> Solved {
    let (mut out, words) = solve_with(source, Vec::new());
    // Drugoje slovo mozzet imjetj inyj rod, poetomu dlja njego vsjo sja rjeszajet znovu.
    for (name, choices) in words {
        let mut others = Vec::new();
        for (at, word) in choices.iter().enumerate().skip(1).take(3) {
            let (other, _) = solve_with(source, vec![(name.clone(), at)]);
            if other.text != out.text {
                let label = format!("{} \"{}\"", word.lemma(), word.mean().english());
                others.push((label, other.text));
            }
        }
        if let (Some(first), false) = (choices.first(), others.is_empty()) {
            out.open.insert(
                0,
                Ambiguity {
                    node: name,
                    feature: Feature::Word,
                    taken: first.lemma(),
                    others,
                },
            );
        }
    }
    out
}

/// Uzly s njeskoljkom vozmozznom slovom.
type Choices = Vec<(String, Vec<Word>)>;

fn solve_with(source: &str, prefer: Vec<(String, usize)>) -> (Solved, Choices) {
    let mut b = Builder {
        nodes: Vec::new(),
        laws: Vec::new(),
        unknown: Vec::new(),
        prefer,
        clause: 0,
        clauses: 1,
        links: vec![String::new()],
        described: None,
    };
    b.clause(&read_tree(source));
    let Builder {
        mut nodes,
        laws,
        unknown,
        links,
        ..
    } = b;
    let mut out = Solved {
        unknown,
        ..Solved::default()
    };
    let mut changed = true;
    let mut refused = Vec::new();
    while changed {
        changed = false;
        for (at, law) in laws.iter().enumerate() {
            let (targets, mask, why) = match law {
                Law::Is(var, mask, why) => (vec![*var], *mask, why),
                Law::Same(a, b, why) => (vec![*a, *b], get(&nodes, *a) & get(&nodes, *b), why),
            };
            for var in targets {
                let old = get(&nodes, var);
                let new = old & mask;
                let Some(node) = nodes.get(var.0).cloned() else {
                    continue;
                };
                if new == 0 {
                    if !refused.contains(&at) {
                        refused.push(at);
                        out.clashes.push(Clash {
                            node: node.name,
                            feature: var.1,
                            refused: why.clone(),
                        });
                    }
                } else if new != old {
                    set(&mut nodes, var, new);
                    changed = true;
                    out.why.push(Reason {
                        left: shown(var.1, &node, new),
                        node: node.name,
                        feature: var.1,
                        because: why.clone(),
                    });
                }
            }
        }
    }
    // Uzly, jazze sut svjazany, vybirajut vmjestje: vybor na odinom uzli idjet po zakonam.
    let choose = |nodes: &[Node], var: Var, value: u32| -> Vec<Node> {
        let mut next = nodes.to_vec();
        set(&mut next, var, value);
        for _ in 0..next.len() {
            for law in &laws {
                if let Law::Same(a, b, _) = law {
                    let both = get(&next, *a) & get(&next, *b);
                    if both != 0 {
                        set(&mut next, *a, both);
                        set(&mut next, *b, both);
                    }
                }
            }
        }
        next
    };
    out.text = render_all(&nodes, &links);
    let mut asked: Vec<Vec<(String, String)>> = Vec::new();
    for id in 0..nodes.len() {
        for feature in FEATURES {
            let have = get(&nodes, (id, feature));
            if have.count_ones() < 2 {
                continue;
            }
            let Some(node) = nodes.get(id) else { continue };
            let first = have & have.wrapping_neg();
            let mut others = Vec::new();
            for i in 0..32 {
                let one = 1u32 << i;
                if have & one != 0 && one != first {
                    let text = render_all(&choose(&nodes, (id, feature), one), &links);
                    if text != out.text {
                        others.push((shown(feature, node, one).concat(), text));
                    }
                }
            }
            if !others.is_empty() && !asked.contains(&others) {
                asked.push(others.clone());
                out.open.push(Ambiguity {
                    node: node.name.clone(),
                    feature,
                    taken: shown(feature, node, first).concat(),
                    others,
                });
            }
        }
    }
    let literal = nodes
        .iter()
        .filter_map(|n| n.words.first())
        .map(|w| format!("{} = {}", w.lemma(), w.mean().english()));
    out.literal = literal.collect::<Vec<_>>().join("; ");
    let words = nodes.into_iter().filter(|n| n.words.len() > 1);
    (
        out,
        words
            .map(|n| (n.name.trim_start_matches("the ").to_owned(), n.words))
            .collect(),
    )
}

fn pick<T: Copy>(node: &Node, feature: Feature, all: &[(&str, T)], default: T) -> T {
    let have = node.sets.iter().find(|s| s.0 == feature).map_or(1, |s| s.1);
    all.get(have.trailing_zeros() as usize)
        .map_or(default, |x| x.1)
}

fn index(node: &Node, feature: Feature) -> usize {
    node.sets
        .iter()
        .find(|s| s.0 == feature)
        .map_or(0, |s| s.1.trailing_zeros() as usize)
}

/// Znak otnositjeljnoj czasti: ona stojit pri svojem imjeni, a nje v konjeci.
const RELATIVE: &str = "\u{0}";

/// Vsje czasti po porjadoku, kazzdaja so svojim sojuzom.
fn render_all(nodes: &[Node], links: &[String]) -> String {
    let mut text = String::new();
    let mut asks = false;
    for (clause, link) in links.iter().enumerate() {
        let own: Vec<Node> = nodes
            .iter()
            .filter(|n| n.clause == clause)
            .cloned()
            .collect();
        if link == RELATIVE {
            continue;
        }
        let part = render(&own, nodes);
        let bare = part.trim_end_matches(['.', '?']);
        asks |= clause == 0 && part.ends_with('?');
        if bare.is_empty() {
            continue;
        }
        if clause == 0 || text.is_empty() {
            text.push_str(bare);
            continue;
        }
        let mut chars = bare.chars();
        let first = chars
            .next()
            .map(|c| c.to_lowercase().to_string())
            .unwrap_or_default();
        text.push_str(&format!("{link} {first}{}", chars.as_str()));
    }
    let mut text = text.trim_end_matches(',').replace(",,", ",");
    if !text.is_empty() {
        text.push(if asks { '?' } else { '.' });
    }
    text
}

fn render(nodes: &[Node], whole: &[Node]) -> String {
    let mut words: Vec<String> = Vec::new();
    let mut verb: Vec<String> = Vec::new();
    let mut after = Vec::new();
    for (id, node) in nodes.iter().enumerate() {
        let case = pick(node, Feature::Case, &CASES, Case::Nominative);
        let number = pick(node, Feature::Number, &NUMBERS, Number::Singular);
        let gender = pick(node, Feature::Gender, &GENDERS, Gender::Masculine);
        let person = pick(node, Feature::Person, &PERSONS, Person::Third);
        let word = node.words.get(index(node, Feature::Word));
        // `sjedmj volkov`: ot pjati czislitjeljnoje v imjenitjeljnom upravljajet roditjeljnym.
        let counted = nodes
            .iter()
            .skip(id + 1)
            .take_while(|n| matches!(n.head, Head::Det(_) | Head::Adjective));
        let governed = matches!(case, Case::Nominative | Case::Accusative)
            && counted.clone().any(|n| {
                matches!(n.head, Head::Det(crate::closed::Det::Count(n)) if !(1..=4).contains(&(n % 10)) || (11..=14).contains(&(n % 100)))
            });
        let given = case;
        let case = if governed { Case::Genitive } else { case };
        match node.head {
            Head::Verb => {
                let Some(word) = word else { continue };
                let lemma = word.spell();
                let reflexive = lemma.ends_with("sja");
                let bare = lemma.strip_suffix("sja").unwrap_or(&lemma);
                let form = match index(node, Feature::Tense) {
                    1 => ruthenian_core::perfect(bare, person, number, gender),
                    2 => ruthenian_core::future(bare, person, number),
                    3 => ruthenian_core::imperative(bare, person, number),
                    _ => ruthenian_core::verb(bare, person, number),
                };
                // `ni-` trjebujet `nje` pri glagoli: `nikto nje znajet`.
                let nobody = nodes.iter().any(|n| {
                    matches!(n.head, Head::Asked(w) | Head::Adverb(w) if w.scope == Scope::None)
                });
                if node.negative || nobody {
                    verb.push("nje".into());
                }
                verb.push(form);
                if reflexive {
                    verb.push("sja".into());
                }
            }
            Head::Noun | Head::Pronoun => {
                let mut phrase: Vec<String> = Vec::new();
                if !node.preposition.is_empty() {
                    phrase.push(node.preposition.into());
                }
                let animate = word.is_some_and(|w| w.class().animate);
                let animacy = if animate {
                    Animacy::Animate
                } else {
                    Animacy::Inanimate
                };
                for adj in nodes.iter().skip(id + 1) {
                    if let Head::Det(det) = adj.head {
                        // Opredjeljajuszcze slovo stojit prjed vsjimi prilagatjeljnymi.
                        let at = usize::from(!node.preposition.is_empty());
                        let own = match det {
                            crate::closed::Det::Count(_) => given,
                            _ => case,
                        };
                        phrase.insert(at, det.form(own, number, gender, animacy));
                        continue;
                    }
                    let Head::Adjective = adj.head else { break };
                    let Some(stem) = adj.words.get(index(adj, Feature::Word)) else {
                        continue;
                    };
                    let stem = stem.spell();
                    phrase.push(match index(adj, Feature::Style) {
                        0 => ruthenian_core::short_adjective(&stem, case, number, gender, animacy),
                        _ => ruthenian_core::adjective(&stem, case, number, gender, animacy),
                    });
                }
                match (word, &node.head) {
                    (Some(word), _) => {
                        phrase.push(ruthenian_core::noun(&word.spell(), case, number))
                    }
                    // Podljezzaszcze-mjestoimjenije jest vidno v glagoli.
                    (None, _) if node.silent => {}
                    // Lico `on`, `ona` glagol nje pokazyvajet, poetomu ono ostajet.
                    (None, _) if case == Case::Nominative && person != Person::Third => {}
                    _ => phrase.push(ruthenian_core::pronoun(person, number, gender, case)),
                }
                // Otnositjeljna czastj: `baba, jazze pjejet,`.
                if let Some(clause) = node.relative {
                    let own: Vec<Node> = whole
                        .iter()
                        .filter(|n| n.clause == clause)
                        .cloned()
                        .collect();
                    let inner = render(&own, whole);
                    let inner = inner.trim_end_matches(['.', '?']);
                    let mut chars = inner.chars();
                    let first = chars.next().map(|c| c.to_lowercase().to_string());
                    if let (Some(first), Some(last)) = (first, phrase.last_mut()) {
                        last.push_str(&format!(", {first}{},", chars.as_str()));
                    }
                }
                if given == Case::Nominative {
                    words.extend(phrase)
                } else {
                    after.extend(phrase)
                }
            }
            Head::Adjective => {}
            Head::Det(_) => {}
            Head::Relative(life) => {
                let mut phrase = vec![ruthenian_core::relative(case, number, gender, life)];
                if !node.preposition.is_empty() {
                    phrase.insert(0, node.preposition.into());
                }
                words.splice(0..0, phrase);
            }
            Head::Plain(ref word) => after.push(word.clone()),
            Head::Adverb(word) => words.push(word.spell()),
            Head::Asked(word) => {
                let form = match word.about {
                    About::Person => ruthenian_core::who(case),
                    _ => ruthenian_core::what(case),
                };
                let form = match word.scope {
                    Scope::Bare => form,
                    Scope::None => format!("ni{form}"),
                    Scope::Some => format!("nje{form}"),
                };
                let mut phrase = vec![form];
                if !node.preposition.is_empty() {
                    phrase.insert(0, node.preposition.into());
                }
                // Vopros stojit v naczali: `Kogo vidisz?`.
                if word.scope == Scope::Bare {
                    words.splice(0..0, phrase);
                } else if case == Case::Nominative {
                    words.extend(phrase);
                } else {
                    after.extend(phrase);
                }
            }
        }
    }
    words.extend(verb);
    words.extend(after);
    let text = words.join(" ");
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => {
            let asks = nodes.iter().any(|n| {
                matches!(n.head, Head::Asked(w) | Head::Adverb(w)
                    if w.scope == Scope::Bare && w.point == Point::Which)
            });
            let end = if asks { '?' } else { '.' };
            format!("{}{}{end}", first.to_uppercase(), chars.as_str())
        }
        None => String::new(),
    }
}
