//! Prjedlozzenije jako drjevo korjenjev i gramatiky. Ono nje jest zapisano na nijakom jazyci: tekst
//! strojit [`crate::solve`], a zapis dlja czelovjekogo czitajet [`crate::notation`].
use crate::closed::{Closed, Det};
use crate::word::Word;
use ruthenian_core::{Case, Gender, Number, Person};

/// Vrjemjeno djejstvijego.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Time {
    /// Nynje.
    #[default]
    Present,
    /// Ranje.
    Past,
    /// Potom.
    Future,
    /// Povjeljenije.
    Command,
}

/// Otnoszenije imjenjego k djejstviju ili k drugomu imjeni.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Relation {
    /// Vnutri.
    In,
    /// Na povjerhnosti.
    On,
    /// Vnutrj.
    Into,
    /// Na povjerhnostj.
    Onto,
    /// Komu.
    To,
    /// K czemu.
    Toward,
    /// S kjem.
    With,
    /// Czem.
    By,
    /// Bjez czego.
    Without,
    /// Ot czego.
    From,
    /// Czego.
    Of,
    /// Pod czem.
    Under,
    /// Czerjez czto.
    Across,
    /// Skvozj czto.
    Through,
    /// Nad czem.
    Over,
    /// Pjerjed czem.
    Before,
    /// Za czem.
    Behind,
    /// Mjezzdu czem.
    Between,
    /// Iz czego.
    OutOf,
    /// Do czego.
    UpTo,
    /// Okolo czego.
    Near,
    /// U czego.
    At,
    /// Dlja czego.
    For,
    /// Protiv czego.
    Against,
    /// Vmjesto czego.
    InsteadOf,
    /// O czem.
    About,
}

/// Otnoszenije, jego anglijskoje slovo, rusinskij zapis, prjedlog i padjezz.
pub const RELATIONS: [(Relation, &str, &str, &str, Case); 26] = [
    (Relation::In, "in", "v", "v", Case::Locative),
    (Relation::On, "on", "na", "na", Case::Locative),
    (Relation::Into, "into", "v>", "v", Case::Accusative),
    (Relation::Onto, "onto", "na>", "na", Case::Accusative),
    (Relation::To, "to", "komu", "", Case::Dative),
    (Relation::Toward, "toward", "k", "k", Case::Dative),
    (Relation::With, "with", "s", "s", Case::Instrumental),
    (Relation::By, "by", "czem", "", Case::Instrumental),
    (Relation::Without, "without", "bjez", "bjez", Case::Genitive),
    (Relation::From, "from", "ot", "ot", Case::Ablative),
    (Relation::Of, "of", "kogo", "", Case::Genitive),
    (Relation::Under, "under", "pod", "pod", Case::Instrumental),
    (
        Relation::Across,
        "across",
        "czerjez",
        "czerjez",
        Case::Accusative,
    ),
    (
        Relation::Through,
        "through",
        "skvozj",
        "skvozj",
        Case::Accusative,
    ),
    (Relation::Over, "over", "nad", "nad", Case::Instrumental),
    (
        Relation::Before,
        "before",
        "pjerjed",
        "pjerjed",
        Case::Instrumental,
    ),
    (Relation::Behind, "behind", "za", "za", Case::Instrumental),
    (
        Relation::Between,
        "between",
        "mjezzdu",
        "mjezzdu",
        Case::Instrumental,
    ),
    (Relation::OutOf, "out_of", "iz", "iz", Case::Ablative),
    (Relation::UpTo, "up_to", "do", "do", Case::Ablative),
    (Relation::Near, "near", "okolo", "okolo", Case::Genitive),
    (Relation::At, "at", "u", "u", Case::Genitive),
    (Relation::For, "for", "dlja", "dlja", Case::Genitive),
    (
        Relation::Against,
        "against",
        "protiv",
        "protiv",
        Case::Genitive,
    ),
    (
        Relation::InsteadOf,
        "instead_of",
        "vmjesto",
        "vmjesto",
        Case::Genitive,
    ),
    (Relation::About, "about", "o", "o", Case::Locative),
];

impl Relation {
    /// Prjedlog i padjezz.
    pub fn governs(self) -> (&'static str, Case) {
        let row = RELATIONS.iter().find(|r| r.0 == self);
        row.map_or(("", Case::Genitive), |r| (r.3, r.4))
    }
}

/// Svjazj dvuh prjedlozzenijev.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Link {
    /// Czto.
    That,
    /// Jesli.
    If,
    /// Potomu czto.
    Because,
    /// Kogda.
    When,
    /// I.
    And,
    /// No.
    But,
    /// Ili.
    Or,
    /// Druga myslj po zapjatoj.
    Next,
}

/// Svjazj, jeje anglijskoje slovo, rusinskij zapis i tekst.
pub const LINKS: [(Link, &str, &str, &str); 8] = [
    (Link::That, "that", "czto", ", czto"),
    (Link::If, "if", "jesli", ", jesli"),
    (Link::Because, "because", "potomu", ", potomu czto"),
    (Link::When, "when", "kogda", ", kogda"),
    (Link::And, "and", "i", " i"),
    (Link::But, "but", "no", ", no"),
    (Link::Or, "or", "ili", " ili"),
    (Link::Next, "next", "dalje", ","),
];

/// O czem imja govorit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Who {
    /// Imja iz korjenjego.
    Thing(Word),
    /// Lico: ja, ty, on.
    Person(Person, Number, Option<Gender>),
    /// Vopros ili otricanije: kto, niczto.
    Asked(Closed),
    /// Imja, jezze otnositjeljna czastj opisyvajet.
    Which,
}

/// Imja so vsjem, czto o jem skazano.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Phrase {
    /// Glavno.
    pub who: Who,
    /// Czislo, jesli jest dano.
    pub number: Option<Number>,
    /// Tocznoje koliczestvo.
    pub count: Option<u64>,
    /// Vjeszczj jest izvjestna.
    pub known: bool,
    /// `sjej`, `moj`, `kazzdyj`.
    pub marks: Vec<Det>,
    /// Prilagatjeljnyje.
    pub qualities: Vec<Word>,
    /// Drugije imjena pri jem: dom bratrogo.
    pub with: Vec<(Relation, Phrase)>,
    /// Czastj, jaza jego opisyvajet.
    pub described: Option<Box<Clause>>,
    /// Izvjestno i nje napisano.
    pub silent: bool,
}

impl Phrase {
    /// Imja bjez opisanijego.
    pub fn new(who: Who) -> Phrase {
        Phrase {
            who,
            number: None,
            count: None,
            known: false,
            marks: Vec::new(),
            qualities: Vec::new(),
            with: Vec::new(),
            described: None,
            silent: false,
        }
    }
}

/// Odno prjedlozzenije.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Clause {
    /// Djejstvije. Bjez jego slovo nje jest izvjestno bibliotjeci.
    pub act: Option<Word>,
    /// Vrjemjeno.
    pub time: Time,
    /// Otricanije.
    pub negative: bool,
    /// Kto djelajet.
    pub subject: Option<Phrase>,
    /// Nad czem.
    pub object: Option<Phrase>,
    /// Drugije imjena.
    pub with: Vec<(Relation, Phrase)>,
    /// `gdje`, `kogda`, `nikogda`.
    pub grid: Vec<Closed>,
    /// Narjeczija.
    pub how: Vec<Word>,
    /// Drugije prjedlozzenija so svjazjami.
    pub links: Vec<(Link, Clause)>,
}
