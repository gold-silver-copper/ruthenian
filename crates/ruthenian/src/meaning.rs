//! Smysl slovogo: tozze drjevo, i anglijskoje tolkovanije jest jego cztjenije.
use crate::affix::Sense::{self, *};
use crate::english::{Form, article, verb};
use crate::root::{Pos, Root};
use crate::word::Word;

/// Smysl jest drjevo znaczenijev, a nje tjekst.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Meaning {
    /// Smysl korjenjego.
    Root(&'static Root),
    /// Smysl affiksogo na smysli; [`Pos`] jest czastj rjeczi osnovy.
    Made(Sense, Pos, Box<Meaning>),
    /// Slozzno slovo: opredjeljenije i glavno slovo.
    Joined(Box<Meaning>, Box<Meaning>, Pos),
}

impl Word {
    /// Obyczn bukvaljn smysl.
    pub fn mean(&self) -> Meaning {
        match self {
            Word::Root(root) => Meaning::Root(root),
            Word::Affixed(affix, base) => match affix.senses.first() {
                Some(&sense) => Meaning::Made(sense, affix.from, Box::new(base.mean())),
                None => base.mean(),
            },
            Word::Joined(left, right) => {
                let pos = right.class().pos;
                Meaning::Joined(Box::new(left.mean()), Box::new(right.mean()), pos)
            }
        }
    }

    /// Vsje smysly: kazzdyj affiks mozzet imjetj njeskoljko. Pjervyj jest obyczn.
    pub fn meanings(&self) -> Vec<Meaning> {
        match self {
            Word::Affixed(affix, base) => {
                let bases = base.meanings();
                let made = |sense: &Sense, base: &Meaning| {
                    Meaning::Made(*sense, affix.from, Box::new(base.clone()))
                };
                let pairs = affix
                    .senses
                    .iter()
                    .flat_map(|s| bases.iter().map(move |b| made(s, b)));
                pairs.collect()
            }
            _ => vec![self.mean()],
        }
    }
}

impl Meaning {
    /// Czastj rjeczi togo, jezze smysl nazyvajet.
    fn pos(&self) -> Pos {
        match self {
            Meaning::Root(root) => root.pos,
            Meaning::Joined(.., pos) => *pos,
            Meaning::Made(sense, from, _) => match sense {
                Toward(_) if *from == Pos::Noun => Pos::Noun,
                Toward(_) | Again | Begin | Finish | AWhile | Once | Often | Oneself | Make
                | Become | Practise => Pos::Verb,
                Agent | Female | Doing | Tool | Quality | State | Person | Big | Thing => Pos::Noun,
                Of | Owned | Having | MadeOf | Prone | For | Active | Passive | Without => {
                    Pos::Adjective
                }
                Small | Not | Most => *from,
                Manner => Pos::Adverb,
            },
        }
    }

    /// Anglijskoje tolkovanije.
    pub fn english(&self) -> String {
        match self.pos() {
            Pos::Verb => format!("to {}", self.act(Form::Base)),
            Pos::Noun => self.thing(),
            Pos::Adjective | Pos::Adverb => self.quality(),
        }
    }

    fn act(&self, form: Form) -> String {
        match self {
            Meaning::Root(root) if root.pos == Pos::Verb => verb(root.gloss, form),
            Meaning::Made(sense, from, base) => match (sense, from) {
                (Toward(way), _) => format!("{} {way}", base.act(form)),
                (Again, _) => format!("{} again", base.act(form)),
                (Begin, _) => format!("{} {}", verb("start", form), base.act(Form::Ing)),
                (Finish, _) => format!("{} {}", verb("finish", form), base.act(Form::Ing)),
                (AWhile, _) => format!("{} for a while", base.act(form)),
                (Once, _) => format!("{} once", base.act(form)),
                (Often, _) => format!("{} often", base.act(form)),
                (Oneself, _) => format!("{} oneself", base.act(form)),
                (Not, _) => format!("not {}", base.act(form)),
                (Make, Pos::Verb) => {
                    format!("{} someone {}", verb("make", form), base.act(Form::Base))
                }
                (Make, Pos::Adjective) => format!("{} {}", verb("make", form), base.quality()),
                (Make, _) => format!("{} {}", verb("make", form), base.thing()),
                (Become, Pos::Adjective) => format!("{} {}", verb("become", form), base.quality()),
                (Become, _) => format!("{} {}", verb("become", form), article(&base.thing())),
                (Practise, _) => format!("{} {}", verb("do", form), base.thing()),
                _ => self.english(),
            },
            Meaning::Joined(left, right, _) => format!("{} ({})", right.act(form), left.english()),
            Meaning::Root(root) => root.gloss.to_owned(),
        }
    }

    fn thing(&self) -> String {
        match self {
            Meaning::Root(root) => root.gloss.to_owned(),
            // `zjemljekop`: djejstvije nad pjervoj czastju.
            Meaning::Joined(left, right, _)
                if left.pos() == Pos::Noun
                    && matches!(&**right, Meaning::Made(Doing | Agent, ..)) =>
            {
                match &**right {
                    Meaning::Made(Agent, _, base) => {
                        format!("one who {} {}", base.act(Form::Third), left.thing())
                    }
                    Meaning::Made(_, _, base) => {
                        format!("the {} of {}", base.act(Form::Ing), left.thing())
                    }
                    _ => right.thing(),
                }
            }
            Meaning::Joined(left, right, _) => match left.pos() {
                Pos::Adjective => format!("{} {}", left.quality(), right.thing()),
                _ => format!("{} {}", left.thing(), right.thing()),
            },
            Meaning::Made(sense, from, base) => match (sense, from) {
                (Agent, _) => format!("one who {}", base.act(Form::Third)),
                (Doing, _) => format!("the act of {}", base.act(Form::Ing)),
                (Once, _) => format!("one act of {}", base.act(Form::Ing)),
                (Tool, _) => format!("a tool for {}", base.act(Form::Ing)),
                (Thing, Pos::Verb) => format!("what is {}", base.act(Form::Done)),
                (Thing, Pos::Adjective) => format!("something {}", base.quality()),
                (Thing, _) => format!("something of {}", base.thing()),
                (Of, _) => format!("the {} part or kind", base.thing()),
                (Female, _) => format!("a female {}", base.thing()),
                (Small, _) => format!("a small {}", base.thing()),
                (Big, _) => format!("a big {}", base.thing()),
                (Quality, _) => format!("being {}", base.quality()),
                (State, _) => format!("the state or world of {}", base.thing()),
                (Person, Pos::Adjective) => format!("one who is {}", base.quality()),
                (Person, _) => format!("a person of {}", base.thing()),
                (Not, _) => format!("not {}", base.thing()),
                (Toward(way), _) => format!("{} {way}", base.thing()),
                _ => base.english(),
            },
        }
    }

    fn quality(&self) -> String {
        match self {
            Meaning::Root(root) => root.gloss.to_owned(),
            Meaning::Joined(left, right, _) => format!("{} {}", left.quality(), right.quality()),
            Meaning::Made(sense, from, base) => match (sense, from) {
                (Of, _) => format!("of {}", base.thing()),
                (Owned, _) => format!("belonging to {}", article(&base.thing())),
                (Having, Pos::Adjective) => format!("rather {}", base.quality()),
                (Having, _) => format!("having {}", base.thing()),
                (MadeOf, _) => format!("made of {}", base.thing()),
                (Without, _) => format!("without {}", base.thing()),
                (Prone, Pos::Verb) => format!("inclined to {}", base.act(Form::Base)),
                (Prone, _) => format!("given to {}", base.thing()),
                (For, _) => format!("for {}", base.act(Form::Ing)),
                (Active, _) => base.act(Form::Ing),
                (Passive, _) => base.act(Form::Done),
                (Small, _) => format!("small and {}", base.quality()),
                (Most, _) => format!("the most {}", base.quality()),
                (Not, _) => format!("not {}", base.quality()),
                (Manner, _) => format!("in a {} way", base.quality()),
                _ => base.english(),
            },
        }
    }
}
