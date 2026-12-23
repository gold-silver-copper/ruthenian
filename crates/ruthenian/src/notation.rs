//! Zapis drjeva dlja czelovjekogo: `(vidjetj ja (zvjezda mal))`.
//!
//! Glavn zapis jest rusinskij: slovo jest korjenj, i jego smysl jest odin. Anglijskij zapis jest
//! dlja udobstvogo: `see` i `know` mogut znacziti njeskoljko slovov, i to jest vopros zapisogo, a
//! nje jazykogo.
use crate::aspect::Aspect;
use crate::closed::{Closed, DETS, Det, Point, closed};
use crate::root::{Pos, roots, today};
use crate::solve::{Ambiguity, Feature, Solved, solve};
use crate::tree::{Clause, LINKS, Link, Phrase, RELATIONS, Relation, Time, Who};
use crate::word::Word;
use ruthenian_core::{Gender, Number, Person};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

/// Jazyk zapisogo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Notation {
    /// `(vidjetj ja (zvjezda mal))`.
    Ruthenian,
    /// `(see I (star small))`.
    English,
}

/// Lico, jego anglijskoje i rusinskoje slovo.
pub(crate) const PERSONS: [(&str, &str, Person, Number, Option<Gender>); 8] = [
    ("I", "ja", Person::First, Number::Singular, None),
    ("you", "ty", Person::Second, Number::Singular, None),
    (
        "he",
        "on",
        Person::Third,
        Number::Singular,
        Some(Gender::Masculine),
    ),
    (
        "she",
        "ona",
        Person::Third,
        Number::Singular,
        Some(Gender::Feminine),
    ),
    (
        "it",
        "ono",
        Person::Third,
        Number::Singular,
        Some(Gender::Neuter),
    ),
    ("we", "my", Person::First, Number::Plural, None),
    ("you_all", "vy", Person::Second, Number::Plural, None),
    ("they", "oni", Person::Third, Number::Plural, None),
];

/// Rusinskij zapis opredjeljajuszczih slovov po porjadoku [`DETS`].
const MARKS: [&str; 12] = [
    "sjej", "tot", "kazzdyj", "odin", "svoj", "moj", "tvoj", "jego", "jeje", "jego/ono", "nasz",
    "jih",
];

/// Zapis opredjeljajuszczego slovogo.
pub(crate) fn mark_name(mark: Det) -> &'static str {
    DETS.iter()
        .zip(MARKS)
        .find(|(d, _)| d.1 == mark)
        .map_or("", |(_, own)| own)
}

/// Proczitan zapis.
#[derive(Clone, Debug, Default)]
pub struct Input {
    /// Drjevo.
    pub clause: Clause,
    /// Slova, jih biblioteka nje znajet.
    pub unknown: Vec<String>,
    /// Slova zapisogo, jazze mogut znacziti njeskoljko korjenjev.
    pub choices: Vec<(String, Vec<Word>)>,
}

#[derive(Clone, Debug)]
enum Node {
    Atom(String),
    List(Vec<Node>),
}

impl Node {
    fn atom(&self) -> Option<&str> {
        match self {
            Node::Atom(text) => Some(text),
            Node::List(_) => None,
        }
    }
}

fn nodes(source: &str) -> Vec<Node> {
    let mut stack = vec![Vec::new()];
    let spaced = source.replace('(', " ( ").replace(')', " ) ");
    let close = |stack: &mut Vec<Vec<Node>>| {
        if stack.len() > 1
            && let Some(done) = stack.pop()
            && let Some(outer) = stack.last_mut()
        {
            outer.push(Node::List(done));
        }
    };
    for token in spaced.split_whitespace() {
        match token {
            "(" => stack.push(Vec::new()),
            ")" => close(&mut stack),
            word => {
                if let Some(open) = stack.last_mut() {
                    open.push(Node::Atom(word.to_owned()));
                }
            }
        }
    }
    while stack.len() > 1 {
        close(&mut stack);
    }
    let mut top = stack.pop().unwrap_or_default();
    match top.len() {
        1 => match top.remove(0) {
            Node::List(items) => items,
            atom => vec![atom],
        },
        _ => top,
    }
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

struct Reader {
    notation: Notation,
    /// Slovo zapisogo i nomjer korjenjego, jezze jest vybran vmjesto pjervogo.
    prefer: Vec<(String, usize)>,
    unknown: Vec<String>,
    choices: Vec<(String, Vec<Word>)>,
}

impl Reader {
    fn says(&self, name: &str, english: &str, ruthenian: &str) -> bool {
        name == match self.notation {
            Notation::English => english,
            Notation::Ruthenian => ruthenian,
        }
    }

    fn grid(&self, name: &str) -> Option<Closed> {
        closed().into_iter().find(|w| match self.notation {
            Notation::English => w.english() == name.replace('_', " "),
            Notation::Ruthenian => w.spell() == name,
        })
    }

    fn relation(&self, name: &str) -> Option<Relation> {
        RELATIONS
            .iter()
            .find(|r| self.says(name, r.1, r.2))
            .map(|r| r.0)
    }

    fn link(&self, name: &str) -> Option<Link> {
        LINKS
            .iter()
            .find(|l| self.says(name, l.1, l.2))
            .map(|l| l.0)
    }

    fn mark(&self, name: &str) -> Option<Det> {
        let rows = DETS.iter().zip(MARKS);
        rows.into_iter()
            .find(|((english, _), own)| self.says(name, english, own))
            .map(|(d, _)| d.1)
    }

    /// Slova pod tjem imjenjem: po forme ili po anglijskomu smyslu.
    fn candidates(&self, name: &str, pos: Pos) -> Vec<Word> {
        let bare = name.replace('_', " ");
        let by_form = |form: &str| form.trim_end_matches('\'') == name.trim_end_matches('\'');
        let english = self.notation == Notation::English;
        let mut known: Vec<Word> = roots()
            .iter()
            .filter(|r| {
                r.pos == pos && (by_form(r.form) || english && r.glosses().any(|g| g == bare))
            })
            .map(Word::Root)
            .collect();
        let built = today()
            .iter()
            .filter(|t| t.1 == pos && (by_form(t.0) || english && t.2 == bare))
            .filter_map(|t| built_word(t.0, pos));
        known.extend(built.take(4));
        if english {
            // `read` jest `czitatj`: rjedk korjenj `czitsti` stojit poslje obycznogo slovogo.
            known.sort_by_key(|word| match word {
                Word::Root(root) => (root.gloss != bare, !root.is_common()),
                _ => (false, false),
            });
        }
        if known.is_empty() {
            let read = crate::word::read(name)
                .into_iter()
                .filter(|w| w.class().pos == pos);
            known.extend(read.take(1));
        }
        // V rusinskom zapisi odna forma jest odno slovo.
        if !english {
            known.truncate(1);
        }
        known
    }

    fn word(&mut self, name: &str, pos: Pos) -> Option<Word> {
        let mut words = self.candidates(name, pos);
        if let Some((_, first)) = self.prefer.iter().find(|(own, _)| own == name)
            && *first < words.len()
        {
            words.rotate_left(*first);
        }
        if words.len() > 1 {
            self.choices.push((name.to_owned(), words.clone()));
        }
        words.into_iter().next()
    }

    fn phrase(&mut self, node: &Node) -> Option<Phrase> {
        let (name, rest): (&str, &[Node]) = match node {
            Node::Atom(name) => (name, &[]),
            Node::List(items) => (items.first()?.atom()?, items.get(1..).unwrap_or_default()),
        };
        if self.says(name, "which", "izze") {
            return Some(Phrase::new(Who::Which));
        }
        let (bare, silent) = match name.strip_prefix('_') {
            Some(bare) => (bare, true),
            None => (name, false),
        };
        if let Some(own) = PERSONS.iter().find(|p| self.says(bare, p.0, p.1)) {
            let mut phrase = Phrase::new(Who::Person(own.2, own.3, own.4));
            phrase.silent = silent;
            return Some(phrase);
        }
        if let Some(word) = self
            .grid(name)
            .filter(|w| !w.is_adverb() && w.point == Point::Which)
        {
            return Some(Phrase::new(Who::Asked(word)));
        }
        let Some(word) = self.word(name, Pos::Noun) else {
            self.unknown.push(name.to_owned());
            return None;
        };
        let mut phrase = Phrase::new(Who::Thing(word));
        for item in rest {
            self.describe(&mut phrase, item);
        }
        Some(phrase)
    }

    fn describe(&mut self, phrase: &mut Phrase, item: &Node) {
        let name = match item {
            Node::Atom(name) => name.as_str(),
            Node::List(items) => {
                if items
                    .iter()
                    .any(|i| i.atom().is_some_and(|a| self.says(a, "which", "izze")))
                {
                    // `(which sing)` i `(sing which)` jesut odno.
                    let mut items = items.clone();
                    let first = items.first().and_then(Node::atom);
                    if first.is_some_and(|a| self.says(a, "which", "izze")) && items.len() > 1 {
                        items.swap(0, 1);
                    }
                    phrase.described = Some(Box::new(self.clause(&items)));
                } else if let Some(pair) = self.pair(items) {
                    phrase.with.push(pair);
                }
                return;
            }
        };
        if let Ok(count) = name.parse::<u64>() {
            phrase.count = Some(count);
        } else if self.says(name, "one", "jedin") {
            phrase.number = Some(Number::Singular);
        } else if self.says(name, "two", "dv") {
            phrase.number = Some(Number::Dual);
        } else if self.says(name, "many", "mn") {
            // Vtoroje czislo sprosit pjervogo: `(cow one many)`.
            phrase.number = phrase.number.or(Some(Number::Plural));
        } else if self.says(name, "the", "izv") {
            phrase.known = true;
        } else if let Some(mark) = self.mark(name) {
            phrase.marks.push(mark);
        } else if let Some(word) = self.word(name, Pos::Adjective) {
            phrase.qualities.push(word);
        } else {
            self.unknown.push(name.to_owned());
        }
    }

    fn pair(&mut self, items: &[Node]) -> Option<(Relation, Phrase)> {
        let relation = self.relation(items.first()?.atom()?)?;
        Some((relation, self.phrase(items.get(1)?)?))
    }

    fn clause(&mut self, items: &[Node]) -> Clause {
        let mut out = Clause::default();
        let mut place = 0;
        let mut act = false;
        for item in items {
            if let Some(name) = item.atom().filter(|_| !act) {
                if self.says(name, "not", "nje") {
                    out.negative = true;
                } else if self.says(name, "past", "byl") {
                    out.time = Time::Past;
                } else if self.says(name, "will", "budu") {
                    out.time = Time::Future;
                } else if self.says(name, "do", "!") || name == "!" {
                    (out.time, place) = (Time::Command, 1);
                } else if let Some(word) = self.grid(name) {
                    // Vopros mozzet stojatj pjerjed glagolom.
                    out.grid.push(word);
                } else {
                    act = true;
                    out.act = self.word(name, Pos::Verb);
                    if out.act.is_none() {
                        self.unknown.push(name.to_owned());
                    }
                }
                continue;
            }
            if let Some(word) = item
                .atom()
                .and_then(|a| self.grid(a))
                .filter(|w| w.is_adverb())
            {
                out.grid.push(word);
                continue;
            }
            if let Node::List(parts) = item
                && let Some(head) = parts.first().and_then(Node::atom)
            {
                if self.relation(head).is_some() {
                    match self.pair(parts) {
                        Some(pair) => out.with.push(pair),
                        None => self.unknown.push(head.to_owned()),
                    }
                    continue;
                }
                if let Some(link) = self.link(head) {
                    let body = match parts.get(1..) {
                        Some([Node::List(inner)]) => inner.clone(),
                        rest => rest.unwrap_or_default().to_vec(),
                    };
                    let inner = self.clause(&body);
                    out.links.push((link, inner));
                    continue;
                }
            }
            // Snaczala iszczem imja, potom narjeczije: `domoj`.
            if let Some(name) = item.atom()
                && !name.starts_with('_')
                && self.candidates(name, Pos::Noun).is_empty()
                && !PERSONS.iter().any(|p| self.says(name, p.0, p.1))
                && self.grid(name).is_none()
                && let Some(word) = self.word(name, Pos::Adverb)
            {
                out.how.push(word);
                continue;
            }
            let phrase = self.phrase(item);
            match place {
                0 => out.subject = phrase,
                1 => out.object = phrase,
                _ => {}
            }
            place += 1;
        }
        out
    }
}

fn read_with(source: &str, notation: Notation, prefer: Vec<(String, usize)>) -> Input {
    let mut reader = Reader {
        notation,
        prefer,
        unknown: Vec::new(),
        choices: Vec::new(),
    };
    let clause = reader.clause(&nodes(source));
    Input {
        clause,
        unknown: reader.unknown,
        choices: reader.choices,
    }
}

/// Czitajet zapis.
pub fn read(source: &str, notation: Notation) -> Input {
    read_with(source, notation, Vec::new())
}

/// Rjeszajet zapis: [`read`] i [`solve`]. Vopros o slovi stojit pjervyj: ono jest vopros zapisogo.
///
/// ```
/// use ruthenian::{Notation, write_out};
/// let own = write_out("(vidjetj ja (zvjezda mal))", Notation::Ruthenian);
/// let english = write_out("(see I (star small))", Notation::English);
/// assert_eq!(own.text, "Vidzzu malu zvjezdu.");
/// assert_eq!(own.text, english.text);
/// ```
pub fn write_out(source: &str, notation: Notation) -> Solved {
    let input = read(source, notation);
    let mut out = solve(&input.clause);
    out.unknown = input.unknown;
    if notation == Notation::English {
        out.open.extend(aspect_question(&input.clause, &out.text));
    }
    for (name, words) in input.choices.into_iter().rev() {
        let mut others = Vec::new();
        // O vidu jest otdjeljnyj vopros.
        let pair = words.first().and_then(Word::partner);
        for (at, word) in words.iter().enumerate().skip(1).take(3) {
            if pair
                .as_ref()
                .is_some_and(|pair| pair.lemma() == word.lemma())
            {
                continue;
            }
            let other = solve(&read_with(source, notation, vec![(name.clone(), at)]).clause);
            if other.text != out.text {
                others.push((
                    format!("{} \"{}\"", word.lemma(), word.mean().english()),
                    other.text,
                ));
            }
        }
        if let (Some(first), false) = (words.first(), others.is_empty()) {
            let taken = first.lemma();
            out.open.insert(
                0,
                Ambiguity {
                    node: name,
                    feature: Feature::Word,
                    taken,
                    others,
                },
            );
        }
    }
    out
}

/// Anglijskij glagol nje govorit, trajet li djejstvije ili jest gotovo; rusinskij glagol govorit sam.
fn aspect_question(clause: &Clause, text: &str) -> Option<Ambiguity> {
    let act = clause.act.as_ref()?;
    let partner = act.partner().filter(|_| clause.time != Time::Present)?;
    let named = |word: &Word| {
        let kind = match word.aspect() {
            Some(Aspect::Finished) => "finished",
            Some(Aspect::Ongoing) => "ongoing or repeated",
            _ => "either",
        };
        format!("{} ({kind})", word.lemma())
    };
    let (taken, other) = (named(act), named(&partner));
    let mut changed = clause.clone();
    changed.act = Some(partner);
    let changed = solve(&changed).text;
    (changed != text).then(|| Ambiguity {
        node: act.lemma(),
        feature: Feature::Aspect,
        taken,
        others: vec![(other, changed)],
    })
}

/// Zapis drjeva po-rusinskomu. [`read`] czitajet jego nazad.
pub fn write(clause: &Clause) -> String {
    let mut parts: Vec<String> = Vec::new();
    match clause.time {
        Time::Present => {}
        Time::Past => parts.push("byl".into()),
        Time::Future => parts.push("budu".into()),
        Time::Command => parts.push("!".into()),
    }
    if clause.negative {
        parts.push("nje".into());
    }
    parts.push(clause.act.as_ref().map_or("?".into(), Word::lemma));
    parts.extend(clause.subject.iter().chain(&clause.object).map(phrase));
    parts.extend(clause.with.iter().map(pair));
    parts.extend(clause.grid.iter().map(|w| w.spell()));
    parts.extend(clause.how.iter().map(Word::lemma));
    for (link, inner) in &clause.links {
        let name = LINKS.iter().find(|l| l.0 == *link).map_or("", |l| l.2);
        parts.push(format!("({name} {})", write(inner)));
    }
    format!("({})", parts.join(" "))
}

fn pair((relation, inner): &(Relation, Phrase)) -> String {
    let name = RELATIONS
        .iter()
        .find(|r| r.0 == *relation)
        .map_or("", |r| r.2);
    format!("({name} {})", phrase(inner))
}

fn phrase(p: &Phrase) -> String {
    let head = match &p.who {
        Who::Thing(word) => word.lemma(),
        Who::Person(person, number, gender) => {
            let own = PERSONS
                .iter()
                .find(|r| (r.2, r.3, r.4) == (*person, *number, *gender));
            format!(
                "{}{}",
                if p.silent { "_" } else { "" },
                own.map_or("on", |r| r.1)
            )
        }
        Who::Asked(word) => word.spell(),
        Who::Which => "izze".into(),
    };
    let mut parts = vec![head];
    parts.extend(p.count.map(|n| n.to_string()));
    parts.extend(p.number.map(|n| match n {
        Number::Singular => "jedin".to_owned(),
        Number::Dual => "dv".to_owned(),
        Number::Plural => "mn".to_owned(),
    }));
    if p.known {
        parts.push("izv".into());
    }
    for mark in &p.marks {
        parts.push(mark_name(*mark).into());
    }
    parts.extend(p.qualities.iter().map(|w| w.spell()));
    parts.extend(p.with.iter().map(pair));
    parts.extend(p.described.iter().map(|clause| write(clause)));
    match parts.len() {
        1 => parts.concat(),
        _ => format!("({})", parts.join(" ")),
    }
}
