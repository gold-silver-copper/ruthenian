//! Rjeszenije prjedlozzenijego. Czelovjek davajet malo, a zakony nahodjat ostaljno.
//!
//! Kazzdyj uzl imjejet mnozzestvo vozmozznyh znaczenijev kazzdogo priznakogo. Zakon toljko
//! udaljajet znaczenija, poetomu rjezuljtat nje zavisit od porjadokogo zakonov.
use crate::aspect::Aspect;
use crate::closed::{About, Det, Point, Scope};
use crate::tree::{Clause, LINKS, Link, Phrase, Relation, Time, Who};
use crate::word::Word;
use ruthenian_core::{Animacy, Case, Gender, Number, Person};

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
    /// Vid glagologo: trajet ili jest gotovo.
    Aspect,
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
        Feature::Word | Feature::Aspect => Vec::new(),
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
    /// Slova zapisogo, jih biblioteka nje znajet.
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

/// Anglijskije glagoly, u kotoryh mjesto jest cjelj putjego: `put on` jest `put onto`.
const MOVING: [&str; 8] = [
    "put", "lay", "throw", "place", "set", "hang", "drop", "pour",
];

/// Czem czastj jest svjazana s prjedyduszczej.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Joint {
    /// Glavna czastj.
    Main,
    /// Otnositjeljna: ona stojit pri svojem imjeni, a nje v konjeci.
    Relative,
    /// Sojuz.
    Link(Link),
}

struct Builder {
    nodes: Vec<Node>,
    laws: Vec<Law>,
    /// Nomjer tjekuszczej czasti.
    clause: usize,
    /// Vsje czasti i jih svjazji.
    joints: Vec<Joint>,
    /// Imja, jego otnositjeljna czastj opisyvajet, i jego oduszevljennostj.
    described: Option<(usize, Animacy)>,
}

fn bit<T: PartialEq>(all: &[(&str, T)], value: T) -> u32 {
    all.iter().position(|x| x.1 == value).map_or(0, |i| 1 << i)
}

const AGREE: [Feature; 3] = [Feature::Case, Feature::Number, Feature::Gender];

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

    fn same(&mut self, a: usize, b: usize, features: &[Feature], why: &str) {
        for f in features {
            self.laws.push(Law::Same((a, *f), (b, *f), why.to_owned()));
        }
    }

    /// Novaja czastj: jeje uzly sut otdjeljny.
    fn part(&mut self, joint: Joint, clause: &Clause) -> usize {
        let outer = self.clause;
        self.clause = self.joints.len();
        self.joints.push(joint);
        let own = self.clause;
        self.clause(clause);
        self.clause = outer;
        own
    }

    fn phrase(&mut self, phrase: &Phrase) -> usize {
        match &phrase.who {
            Who::Which => {
                let life = self.described.map_or(Animacy::Inanimate, |d| d.1);
                let id = self.node("izze", Head::Relative(life), Vec::new());
                self.is((id, Feature::Person), 1, "it stands for a noun");
                if let Some((noun, _)) = self.described {
                    let why = "a relative agrees with the noun it describes";
                    self.same(id, noun, &[Feature::Number, Feature::Gender], why);
                }
                id
            }
            Who::Person(person, number, gender) => {
                let name = crate::notation::PERSONS
                    .iter()
                    .find(|p| (p.2, p.3) == (*person, *number))
                    .map_or("", |p| p.1);
                let id = self.node(name, Head::Pronoun, Vec::new());
                if let Some(node) = self.nodes.get_mut(id) {
                    node.silent = phrase.silent;
                }
                self.is(
                    (id, Feature::Person),
                    bit(&PERSONS, *person),
                    "the person itself",
                );
                self.is(
                    (id, Feature::Number),
                    bit(&NUMBERS, *number),
                    "the person itself",
                );
                if let Some(gender) = gender {
                    self.is(
                        (id, Feature::Gender),
                        bit(&GENDERS, *gender),
                        "the person itself",
                    );
                }
                id
            }
            Who::Asked(word) => {
                let id = self.node(&word.spell(), Head::Asked(*word), Vec::new());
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
                id
            }
            Who::Thing(word) => self.thing(phrase, word),
        }
    }

    fn thing(&mut self, phrase: &Phrase, word: &Word) -> usize {
        let class = word.class();
        let id = self.node(&word.lemma(), Head::Noun, vec![word.clone()]);
        self.is((id, Feature::Person), 1, "a noun is third person");
        self.is(
            (id, Feature::Gender),
            bit(&GENDERS, class.gender),
            "the noun itself",
        );
        if let Some(number) = phrase.number {
            self.is(
                (id, Feature::Number),
                bit(&NUMBERS, number),
                "the number is given",
            );
        }
        if let Some(count) = phrase.count {
            let set = match count {
                1 => 1,
                2 => 4,
                _ => 2,
            };
            self.is((id, Feature::Number), set, format!("{count} things"));
            let det = self.node(&count.to_string(), Head::Det(Det::Count(count)), Vec::new());
            self.same(det, id, &AGREE, "a numeral agrees with its noun");
        }
        for mark in &phrase.marks {
            let det = self.node(&word.lemma(), Head::Det(*mark), Vec::new());
            self.same(det, id, &AGREE, "it agrees with its noun");
        }
        // Po `moj`, `sjej`, `kazzdyj` vjeszczj jest izvjestna: forma jest dolga.
        let known = phrase.known || phrase.marks.iter().any(|m| *m != Det::One);
        for quality in &phrase.qualities {
            let adj = self.node(&quality.lemma(), Head::Adjective, vec![quality.clone()]);
            if known {
                self.is((adj, Feature::Style), 2, "the thing is known");
            }
            self.same(adj, id, &AGREE, "an adjective agrees with its noun");
        }
        for (relation, inner) in &phrase.with {
            self.related(*relation, inner, false);
        }
        if let Some(clause) = &phrase.described {
            let life = if class.animate {
                Animacy::Animate
            } else {
                Animacy::Inanimate
            };
            let before = self.described.replace((id, life));
            let own = self.part(Joint::Relative, clause);
            self.described = before;
            if let Some(node) = self.nodes.get_mut(id) {
                node.relative = Some(own);
            }
        }
        id
    }

    fn related(&mut self, relation: Relation, phrase: &Phrase, moving: bool) {
        let id = self.phrase(phrase);
        let (preposition, case) = relation.governs();
        if let Some(node) = self.nodes.get_mut(id) {
            node.preposition = preposition;
        }
        // `kladu na stol`, no `ljezzit na stoli`: glagol dvizzenijego trjebujet cjelj.
        let (case, why) = match (case, moving) {
            (Case::Locative, true) => (Case::Accusative, "the verb moves it there"),
            (case, _) => (case, "the relation takes this case"),
        };
        self.is((id, Feature::Case), bit(&CASES, case), why);
    }

    fn clause(&mut self, clause: &Clause) {
        // `ni-` jest otricanije cjelogo prjedlozzenijego.
        let none = |p: &Phrase| matches!(p.who, Who::Asked(w) if w.scope == Scope::None);
        let negative = clause.negative
            || clause.grid.iter().any(|w| w.scope == Scope::None)
            || clause.subject.iter().chain(&clause.object).any(none);
        // Gotovo djejstvije nje jest nynje: `napisatj'` v nastojaszczem jest `pisatj'`.
        let finished = clause
            .act
            .as_ref()
            .filter(|act| clause.time == Time::Present && act.aspect() == Some(Aspect::Finished));
        let ongoing = finished.and_then(Word::partner);
        let why = match (&finished, &ongoing) {
            (Some(_), Some(_)) => "what goes on now is not finished, so the ongoing verb is taken",
            _ => "the time is given",
        };
        let alone = finished.is_some() && ongoing.is_none();
        let act = ongoing.or(clause.act.clone());
        let name = act.as_ref().map(Word::lemma).unwrap_or_default();
        let verb = self.node(&name, Head::Verb, act.into_iter().collect());
        if let Some(node) = self.nodes.get_mut(verb) {
            node.negative = negative;
        }
        let tense = match clause.time {
            Time::Present => 1,
            Time::Past => 2,
            Time::Future => 4,
            Time::Command => 8,
        };
        self.is((verb, Feature::Tense), tense, why);
        if alone {
            let why = "a finished act is not going on now, and its ongoing verb is not known";
            self.is((verb, Feature::Tense), 4, why);
        }
        if clause.time == Time::Command {
            self.is(
                (verb, Feature::Person),
                bit(&PERSONS, Person::Second),
                "a command",
            );
        }
        let moving = clause.act.as_ref().is_some_and(|word| {
            let gloss = crate::root::today()
                .iter()
                .find(|t| t.0 == word.lemma())
                .map(|t| t.2);
            MOVING.contains(&gloss.unwrap_or(word.root().gloss))
        });
        for word in &clause.grid {
            self.node(&word.spell(), Head::Adverb(*word), Vec::new());
        }
        if let Some(subject) = &clause.subject {
            let id = self.phrase(subject);
            let set = bit(&CASES, Case::Nominative);
            self.is((id, Feature::Case), set, "it is the subject");
            let features = [Feature::Person, Feature::Number, Feature::Gender];
            self.same(verb, id, &features, "a verb agrees with its subject");
        }
        if let Some(object) = &clause.object {
            let id = self.phrase(object);
            let (case, why) = match negative {
                true => (Case::Genitive, "the object of a negated verb"),
                false => (Case::Accusative, "it is the object"),
            };
            self.is((id, Feature::Case), bit(&CASES, case), why);
        }
        for (relation, phrase) in &clause.with {
            self.related(*relation, phrase, moving);
        }
        for word in &clause.how {
            self.node(&word.lemma(), Head::Plain(word.lemma()), Vec::new());
        }
        for (link, inner) in &clause.links {
            self.part(Joint::Link(*link), inner);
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

/// Rjeszajet prjedlozzenije: drjevo dajet malo, a zakony nahodjat ostaljno.
///
/// Drjevo mozzno strojitj samo ili czitatj iz zapisogo ([`crate::notation`]).
pub fn solve(clause: &Clause) -> Solved {
    let mut b = Builder {
        nodes: Vec::new(),
        laws: Vec::new(),
        clause: 0,
        joints: vec![Joint::Main],
        described: None,
    };
    b.clause(clause);
    let Builder {
        mut nodes,
        laws,
        joints: links,
        ..
    } = b;
    let mut out = Solved::default();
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
    out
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

/// Vsje czasti po porjadoku, kazzdaja so svojim sojuzom.
fn render_all(nodes: &[Node], links: &[Joint]) -> String {
    let mut text = String::new();
    let mut asks = false;
    for (clause, link) in links.iter().enumerate() {
        let own: Vec<Node> = nodes
            .iter()
            .filter(|n| n.clause == clause)
            .cloned()
            .collect();
        let link = match link {
            Joint::Relative => continue,
            Joint::Main => "",
            Joint::Link(link) => LINKS.iter().find(|l| l.0 == *link).map_or("", |l| l.3),
        };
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
                    // `napiszu`: gotov glagol v nastojaszczej formi govorit o buduszczem.
                    2 if word.aspect() == Some(Aspect::Finished) => {
                        ruthenian_core::verb(bare, person, number)
                    }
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
