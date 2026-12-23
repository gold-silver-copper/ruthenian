//! Mjestoimjennyje slova iz sjetky: ukazanije i vopros, a nje spisok slovov.
//!
//! Priczina: `poczemu`, `potomu`, `posjemu`.
//!
//! |  | kto | czto | gdje | kuda | otkuda | kogda | kako | koliko | kakov |
//! |---|---|---|---|---|---|---|---|---|---|
//! | `k-` vopros | kto | czto | gdje | kuda | otkuda | kogda | kako | koliko | kakov |
//! | `t-` tot | tot | to | tamo | tuda | ottuda | togda | tako | toliko | takov |
//! | `sj-` sjej | sjej | sje | zdje | suda | otsuda | sjegda | sjako | sjeliko | sjakov |
//! | `in-` drugoj | in | ino | indje | inuda | otinuda | inogda | inako | inoliko | inakov |
//! | `vsj-` vjesj | vjesj | vsje | vjezdje | vsjuda | otvsjuda | vsjegda | vsjako | vsjeliko | vsjakov |

use ruthenian_core::{Animacy, Case, Gender, Number, Person};

/// Na czto slovo ukazyvajet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Point {
    /// Vopros.
    Which,
    /// Daljeko.
    That,
    /// Blizko.
    This,
    /// Drugoje.
    Other,
    /// Vsjo.
    Every,
}

/// O czem slovo sprosit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum About {
    /// Czelovjek.
    Person,
    /// Vjeszczj.
    Thing,
    /// Mjesto.
    Place,
    /// Cjelj putjego.
    Goal,
    /// Naczalo putjego.
    Source,
    /// Vrjemjeno.
    Time,
    /// Sposob.
    Manner,
    /// Czislo.
    Amount,
    /// Kaczestvo.
    Kind,
    /// Priczina.
    Reason,
}

/// Obszcza czastica pjerjed slovom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scope {
    /// Bjez czasticy.
    Bare,
    /// `ni-`: nikto. Glagol pri jem imjejet `nje`.
    None,
    /// `nje-`: njekto.
    Some,
}

/// Odno slovo sjetky.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Closed {
    /// Czastica.
    pub scope: Scope,
    /// Ukazanije.
    pub point: Point,
    /// Vopros.
    pub about: About,
}

/// Opredjeljajuszcze slovo pjerjed imjenjem: `sjej`, `moj`, `kazzdyj`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Det {
    /// `sjej`.
    This,
    /// `tot`.
    That,
    /// `kazzdyj`.
    Every,
    /// `odin`.
    One,
    /// `svoj`.
    Own,
    /// `sjedmj`: czislitjeljnoje ljubogo czislogo.
    Count(u64),
    /// `moj`, `tvoj`, `jego`: lico, czislo i rod vladjeljego.
    Of(Person, Number, Gender),
}

/// Anglijskije nazvanija opredjeljajuszczih slovov.
pub const DETS: [(&str, Det); 12] = [
    ("this", Det::This),
    ("that", Det::That),
    ("every", Det::Every),
    ("a_certain", Det::One),
    ("own", Det::Own),
    (
        "my",
        Det::Of(Person::First, Number::Singular, Gender::Masculine),
    ),
    (
        "your",
        Det::Of(Person::Second, Number::Singular, Gender::Masculine),
    ),
    (
        "his",
        Det::Of(Person::Third, Number::Singular, Gender::Masculine),
    ),
    (
        "her",
        Det::Of(Person::Third, Number::Singular, Gender::Feminine),
    ),
    (
        "its",
        Det::Of(Person::Third, Number::Singular, Gender::Neuter),
    ),
    (
        "our",
        Det::Of(Person::First, Number::Plural, Gender::Masculine),
    ),
    (
        "their",
        Det::Of(Person::Third, Number::Plural, Gender::Masculine),
    ),
];

impl Det {
    /// Forma pri imjeni.
    pub fn form(self, case: Case, number: Number, gender: Gender, life: Animacy) -> String {
        match self {
            Det::This => ruthenian_core::this(case, number, gender, life),
            Det::That => ruthenian_core::that(case, number, gender, life),
            Det::Every => ruthenian_core::adjective("kazzd", case, number, gender, life),
            Det::One => ruthenian_core::numeral(1, case, gender, life),
            Det::Count(value) => ruthenian_core::numeral(value, case, gender, life),
            Det::Own => ruthenian_core::short_reflexive_possessive(case, number, gender, life),
            Det::Of(person, own, sex) => {
                ruthenian_core::short_possessive(person, own, sex, case, number, gender, life)
            }
        }
    }
}

const POINTS: [Point; 5] = [
    Point::Which,
    Point::That,
    Point::This,
    Point::Other,
    Point::Every,
];
const ABOUTS: [About; 10] = [
    About::Person,
    About::Thing,
    About::Place,
    About::Goal,
    About::Source,
    About::Time,
    About::Manner,
    About::Amount,
    About::Kind,
    About::Reason,
];

/// Vsja sjetka; czasticy stojat toljko pri voprosi.
pub fn closed() -> Vec<Closed> {
    let mut all = Vec::new();
    for about in ABOUTS {
        for point in POINTS {
            all.push(Closed {
                scope: Scope::Bare,
                point,
                about,
            });
        }
        for scope in [Scope::None, Scope::Some] {
            all.push(Closed {
                scope,
                point: Point::Which,
                about,
            });
        }
    }
    all
}

impl Closed {
    /// Pisjmo slovogo.
    pub fn spell(self) -> String {
        let (hard, soft, linked) = match self.point {
            Point::Which => ("k", "k", "ko"),
            Point::That => ("t", "t", "to"),
            Point::This => ("s", "sj", "sje"),
            Point::Other => ("in", "in", "ino"),
            Point::Every => ("vsj", "vsj", "vsje"),
        };
        let word = match (self.about, self.point) {
            // Czetyrje slova jazyk hranit cjelymi, jako vsji slavjanskije jazyki.
            (About::Place, Point::Which) => "gdje".into(),
            (About::Place, Point::That) => "tamo".into(),
            (About::Place, Point::This) => "zdje".into(),
            (About::Place, Point::Every) => "vjezdje".into(),
            (About::Place, Point::Other) => "indje".into(),
            (About::Person, Point::Which) => "kto".into(),
            (About::Thing, Point::Which) => "czto".into(),
            (About::Person, Point::That) => "tot".into(),
            (About::Person, Point::This) => "sjej".into(),
            (About::Person, Point::Other) => "in".into(),
            (About::Person, Point::Every) => "vjesj".into(),
            // Priczina jest `po` i datjeljnyj padjezz.
            (About::Reason, Point::Which) => "poczemu".into(),
            (About::Reason, Point::That) => "potomu".into(),
            (About::Reason, Point::This) => "posjemu".into(),
            (About::Reason, Point::Other) => "poinomu".into(),
            (About::Reason, Point::Every) => "povsjemu".into(),
            (About::Thing, _) => linked.to_owned(),
            (About::Goal, _) => format!("{hard}uda"),
            (About::Source, _) => format!("ot{hard}uda"),
            (About::Time, _) => format!("{linked}gda"),
            (About::Manner, _) => format!("{soft}ako"),
            (About::Amount, _) => format!("{linked}liko"),
            (About::Kind, _) => format!("{soft}akov"),
        };
        match self.scope {
            Scope::Bare => word,
            Scope::None => format!("ni{word}"),
            Scope::Some => format!("nje{word}"),
        }
    }

    /// Anglijskoje slovo.
    pub fn english(self) -> String {
        let (which, noun) = match self.about {
            About::Person => ("who", "one"),
            About::Thing => ("what", "thing"),
            About::Place => ("where", "where"),
            About::Goal => ("where to", "where"),
            About::Source => ("from where", "where"),
            About::Time => ("when", "time"),
            About::Manner => ("how", "way"),
            About::Amount => ("how much", "amount"),
            About::Kind => ("what kind", "kind"),
            About::Reason => ("why", "reason"),
        };
        let path = match self.about {
            About::Goal => "to ",
            About::Source => "from ",
            _ => "",
        };
        match (self.scope, self.point, self.about) {
            (Scope::None, _, About::Person) => "nobody".into(),
            (Scope::None, _, About::Thing) => "nothing".into(),
            (Scope::None, _, About::Time) => "never".into(),
            (Scope::None, _, About::Reason) => "for no reason".into(),
            (Scope::Some, _, About::Reason) => "for some reason".into(),
            (Scope::None, _, About::Manner | About::Amount | About::Kind) => {
                format!("in no {noun}")
            }
            (Scope::None, ..) => format!("{path}no{noun}"),
            (Scope::Some, _, About::Person) => "somebody".into(),
            (Scope::Some, _, About::Time) => "once".into(),
            (Scope::Some, _, About::Manner | About::Amount | About::Kind) => {
                format!("in some {noun}")
            }
            (Scope::Some, ..) => format!("{path}some{noun}"),
            (_, Point::Which, _) => which.into(),
            (_, Point::That, About::Place) => "there".into(),
            (_, Point::This, About::Place) => "here".into(),
            (_, Point::That, About::Goal | About::Source) => format!("{path}there"),
            (_, Point::This, About::Goal | About::Source) => format!("{path}here"),
            (_, Point::That, About::Time) => "then".into(),
            (_, Point::This, About::Time) => "now".into(),
            (_, Point::Other, About::Time) => "sometimes".into(),
            (_, Point::Every, About::Time) => "always".into(),
            (_, Point::That, About::Reason) => "therefore".into(),
            (_, _, About::Reason) => match self.point {
                Point::This => "for this reason".into(),
                Point::Other => "for another reason".into(),
                _ => "for every reason".into(),
            },
            (_, Point::That, About::Manner) => "so".into(),
            (_, Point::This, About::Manner) => "thus".into(),
            (_, Point::Other, About::Manner) => "otherwise".into(),
            (_, Point::That, About::Amount) => "so much".into(),
            (_, Point::That, About::Kind) => "such".into(),
            (_, Point::That, _) => format!("that {noun}"),
            (_, Point::This, _) => format!("this {noun}"),
            (_, Point::Other, About::Place | About::Goal | About::Source) => {
                format!("{path}elsewhere")
            }
            (_, Point::Other, _) => format!("another {noun}"),
            (_, Point::Every, About::Manner | About::Amount | About::Kind) => {
                format!("in every {noun}")
            }
            (_, Point::Every, _) => format!("{path}every{noun}"),
        }
    }

    /// Nje jest li to imja: `gdje`, `kogda`, `kako`?
    pub fn is_adverb(self) -> bool {
        !matches!(self.about, About::Person | About::Thing | About::Kind)
    }
}
