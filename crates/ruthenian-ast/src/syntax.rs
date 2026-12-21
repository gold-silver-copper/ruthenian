//! Gruppy slovov, skazujemoje i porjadok.
use crate::{Animacy, Case, Gender, Number, Person, Role, feature};
use serde::{Deserialize, Serialize};
/// Prjedlog s oprjedjeljennym upravljenijem.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Copy)]
pub enum Prep {
    /// `iz` s padjezzom `Ablative`.
    Iz,
    /// `ot` s padjezzom `Ablative`.
    Ot,
    /// `do` s padjezzom `Ablative`.
    Do,
    /// `s` s padjezzom `Ablative`.
    SFrom,
    /// `u` s padjezzom `Genitive`.
    U,
    /// `bjez` s padjezzom `Genitive`.
    Bjez,
    /// `dlja` s padjezzom `Genitive`.
    Dlja,
    /// `okolo` s padjezzom `Genitive`.
    Okolo,
    /// `protiv` s padjezzom `Genitive`.
    Protiv,
    /// `vmjesto` s padjezzom `Genitive`.
    Vmjesto,
    /// `kromje` s padjezzom `Genitive`.
    Kromje,
    /// `radi` s padjezzom `Genitive`.
    Radi,
    /// `k` s padjezzom `Dative`.
    K,
    /// `po` s padjezzom `Dative`.
    PoAlong,
    /// `blagodarja` s padjezzom `Dative`.
    Blagodarja,
    /// `v` s padjezzom `Accusative`.
    VInto,
    /// `na` s padjezzom `Accusative`.
    NaOnto,
    /// `za` s padjezzom `Accusative`.
    ZaInto,
    /// `pod` s padjezzom `Accusative`.
    PodUnderInto,
    /// `czerjez` s padjezzom `Accusative`.
    Czerjez,
    /// `pro` s padjezzom `Accusative`.
    Pro,
    /// `skvozj` s padjezzom `Accusative`.
    Skvozj,
    /// `s` s padjezzom `Instrumental`.
    SWith,
    /// `za` s padjezzom `Instrumental`.
    ZaBehind,
    /// `pod` s padjezzom `Instrumental`.
    PodUnder,
    /// `nad` s padjezzom `Instrumental`.
    Nad,
    /// `mjezzdu` s padjezzom `Instrumental`.
    Mjezzdu,
    /// `pjerjed` s padjezzom `Instrumental`.
    Pjerjed,
    /// `v` s padjezzom `Locative`.
    VIn,
    /// `na` s padjezzom `Locative`.
    NaOn,
    /// `o` s padjezzom `Locative`.
    O,
    /// `pri` s padjezzom `Locative`.
    Pri,
    /// `po` s padjezzom `Locative`.
    PoAfter,
}
impl Prep {
    /// Vsje prjedlogi po smyslu.
    pub const ALL: [Self; 33] = [
        Self::Iz,
        Self::Ot,
        Self::Do,
        Self::SFrom,
        Self::U,
        Self::Bjez,
        Self::Dlja,
        Self::Okolo,
        Self::Protiv,
        Self::Vmjesto,
        Self::Kromje,
        Self::Radi,
        Self::K,
        Self::PoAlong,
        Self::Blagodarja,
        Self::VInto,
        Self::NaOnto,
        Self::ZaInto,
        Self::PodUnderInto,
        Self::Czerjez,
        Self::Pro,
        Self::Skvozj,
        Self::SWith,
        Self::ZaBehind,
        Self::PodUnder,
        Self::Nad,
        Self::Mjezzdu,
        Self::Pjerjed,
        Self::VIn,
        Self::NaOn,
        Self::O,
        Self::Pri,
        Self::PoAfter,
    ];
    /// Slovo prjedlogogo.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Iz => "iz",
            Self::Ot => "ot",
            Self::Do => "do",
            Self::SFrom | Self::SWith => "s",
            Self::U => "u",
            Self::Bjez => "bjez",
            Self::Dlja => "dlja",
            Self::Okolo => "okolo",
            Self::Protiv => "protiv",
            Self::Vmjesto => "vmjesto",
            Self::Kromje => "kromje",
            Self::Radi => "radi",
            Self::K => "k",
            Self::PoAlong | Self::PoAfter => "po",
            Self::Blagodarja => "blagodarja",
            Self::VInto | Self::VIn => "v",
            Self::NaOnto | Self::NaOn => "na",
            Self::ZaInto | Self::ZaBehind => "za",
            Self::PodUnderInto | Self::PodUnder => "pod",
            Self::Czerjez => "czerjez",
            Self::Pro => "pro",
            Self::Skvozj => "skvozj",
            Self::Nad => "nad",
            Self::Mjezzdu => "mjezzdu",
            Self::Pjerjed => "pjerjed",
            Self::O => "o",
            Self::Pri => "pri",
        }
    }
    /// Padjezz imjennoj gruppy.
    pub const fn case(self) -> Case {
        match self {
            Self::Iz | Self::Ot | Self::Do | Self::SFrom => Case::Ablative,
            Self::U
            | Self::Bjez
            | Self::Dlja
            | Self::Okolo
            | Self::Protiv
            | Self::Vmjesto
            | Self::Kromje
            | Self::Radi => Case::Genitive,
            Self::K | Self::PoAlong | Self::Blagodarja => Case::Dative,
            Self::VInto
            | Self::NaOnto
            | Self::ZaInto
            | Self::PodUnderInto
            | Self::Czerjez
            | Self::Pro
            | Self::Skvozj => Case::Accusative,
            Self::SWith
            | Self::ZaBehind
            | Self::PodUnder
            | Self::Nad
            | Self::Mjezzdu
            | Self::Pjerjed => Case::Instrumental,
            Self::VIn | Self::NaOn | Self::O | Self::Pri | Self::PoAfter => Case::Locative,
        }
    }
}
/// Soczinitjeljnyj sojuz.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Copy)]
pub enum Conj {
    /// `i`.
    I,
    /// `a`.
    A,
    /// `ili`.
    Ili,
    /// `no`.
    No,
}
impl Conj {
    /// Forma sojuzogo.
    pub const fn word(self) -> &'static str {
        match self {
            Self::I => "i",
            Self::A => "a",
            Self::Ili => "ili",
            Self::No => "no",
        }
    }
}
/// Forma prilagatjeljnogo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, Copy)]
pub enum AdjStyle {
    /// Po oprjedjeljennosti.
    #[default]
    Auto,
    /// Polnaja.
    Long,
    /// Kratkaja.
    Short,
    /// Sravnitjeljnaja.
    Comparative,
    /// Prjevoshodnaja.
    Superlative,
}
/// Prilagatjeljnoje pri imjeni.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "L: Deserialize<'de>"))]
pub struct AdjMod<L> {
    /// Osnova.
    pub lemma: L,
    /// Forma.
    #[serde(default)]
    pub style: AdjStyle,
}
/// Oprjedjelitjelj.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Copy)]
pub enum Det {
    /// `sjej`.
    This,
    /// `tot`.
    That,
    /// `vsj`.
    Every,
    /// `kotoryj`.
    Which,
    /// `kakoj`.
    WhatKind,
    /// `czej`.
    Whose,
    /// Pritjazzatjeljnoje.
    Possessive {
        /// Lico vladjeljcogo.
        #[serde(with = "feature")]
        person: Person,
        /// Czislo vladjeljcogo.
        #[serde(with = "feature")]
        poss_number: Number,
        /// Rod vladjeljcogo.
        #[serde(with = "feature")]
        poss_gender: Gender,
    },
    /// Vozvratnoje pritjazzatjeljnoje.
    ReflexivePossessive,
}
/// Zapisj czislitjeljnogo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Copy)]
pub enum NumSpec {
    /// Slovami.
    Words(u64),
    /// Ciframi.
    Digits(u64),
}
/// Vid mistoimjenijego.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Copy)]
pub enum PronKind {
    /// Licznoje.
    Personal(#[serde(with = "feature")] Person),
    /// `sjej`.
    This,
    /// `tot`.
    That,
    /// `kto`.
    Who,
    /// `czto`.
    What,
    /// Otnositjeljnoje.
    Relative,
}
/// Glavnoje slovo gruppy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "L: Deserialize<'de>"))]
pub enum Head<L> {
    /// Suszczestvitjeljnoje.
    Noun(L),
    /// Mistoimjenije.
    Pronoun {
        /// Vid.
        kind: PronKind,
        /// Czislo.
        #[serde(with = "feature")]
        number: Number,
        /// Rod.
        #[serde(with = "feature")]
        gender: Gender,
    },
    /// Prilagatjeljnoje v roli suszczestvitjeljnogo.
    SubstAdj {
        /// Osnova.
        lemma: L,
        /// Rod.
        #[serde(with = "feature")]
        gender: Gender,
        /// Oduszevljenostj.
        #[serde(with = "feature")]
        animacy: Animacy,
    },
}
/// Czislo bjez osobogo ukazanija.
fn singular() -> Number {
    Number::Singular
}
/// Imjennaja gruppa.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "L: Deserialize<'de>"))]
pub struct Np<L> {
    /// Oprjedjelitjelj.
    #[serde(default)]
    pub det: Option<Det>,
    /// Czislitjeljnoje.
    #[serde(default)]
    pub numeral: Option<NumSpec>,
    /// Prilagatjeljnyje.
    #[serde(default)]
    pub adjs: Vec<AdjMod<L>>,
    /// Glavnoje slovo.
    pub head: Head<L>,
    /// Czislo.
    #[serde(default = "singular", with = "feature")]
    pub number: Number,
    /// Roditjeljnyj padjezz.
    #[serde(default)]
    pub genitive_mod: Option<Box<Np<L>>>,
    /// Prjedlozznyje gruppy.
    #[serde(default)]
    pub pp_mods: Vec<Pp<L>>,
    /// Soczinjennyje gruppy.
    #[serde(default)]
    pub coord: Vec<(Conj, Np<L>)>,
}
/// Prjedlozznaja gruppa.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "L: Deserialize<'de>"))]
pub struct Pp<L> {
    /// Prjedlog.
    pub prep: Prep,
    /// Imjennaja gruppa.
    pub object: Np<L>,
}
/// Vrjemja i naklonjenije.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, Copy)]
pub enum TenseMood {
    /// Infinitiv.
    Infinitive,
    /// Nastojaszczeje.
    #[default]
    Present,
    /// Buduszczeje.
    Future,
    /// Pjerfjekt.
    Perfect,
    /// Davno proszedszeje.
    Pluperfect,
    /// Uslovnoje.
    Conditional,
    /// Povjelitjeljnoje.
    Imperative,
}
/// Utvjerzzdjenije ili otricanije.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, Copy)]
pub enum Polarity {
    /// Utvjerzzdjenije.
    #[default]
    Affirmative,
    /// Otricanije.
    Negative,
}
/// Zalog.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, Copy)]
pub enum Voice {
    /// Djejstvitjeljnyj.
    #[default]
    Active,
    /// Stradatjeljnyj.
    Passive,
}
/// Imjennaja czastj skazujemogo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "L: Deserialize<'de>"))]
pub enum CopulaComp<L> {
    /// Prilagatjeljnoje.
    Adj(AdjMod<L>),
    /// Imjennaja gruppa.
    Np(Np<L>),
    /// Prjedlozznaja gruppa.
    Pp(Pp<L>),
}
/// Skazujemoje.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "L: Deserialize<'de>"))]
pub enum Predicate<L> {
    /// Glagoljnoje.
    Verbal {
        /// Glagol.
        verb: L,
        /// Vrjemja.
        #[serde(default)]
        tense: TenseMood,
        /// Zalog.
        #[serde(default)]
        voice: Voice,
        /// Vozvratnostj.
        #[serde(default)]
        reflexive: bool,
    },
    /// So svjazkoj.
    Copular {
        /// Vrjemja.
        #[serde(default)]
        tense: TenseMood,
        /// Imjennaja czastj.
        complement: CopulaComp<L>,
    },
}
/// Dopolnjenije ili obstojateljstvo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "L: Deserialize<'de>"))]
pub enum Arg<L> {
    /// Imjennaja gruppa.
    Np(Np<L>),
    /// Prjedlozznaja gruppa.
    Pp(Pp<L>),
    /// Kratkoje mistoimjenije.
    CliticPron {
        /// Lico.
        #[serde(with = "feature")]
        person: Person,
        /// Czislo.
        #[serde(with = "feature")]
        number: Number,
        /// Rod.
        #[serde(with = "feature")]
        gender: Gender,
    },
    /// Narjeczije.
    Adverb(L),
}
/// Czastj prjedlozzenijego.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Copy)]
pub enum Slot {
    /// Podljezzaszczeje.
    Subject,
    /// Skazujemoje.
    Predicate,
    /// Nomjer dopolnjenijego ot nolja.
    Arg(usize),
}
/// Porjadok slovov.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ClauseOrder {
    /// Njejtraljnyj porjadok.
    #[default]
    Default,
    /// Rolj v naczali.
    Topicalized(Role),
    /// Zadannyj porjadok.
    Explicit(Vec<Slot>),
}
/// Prostoje prjedlozzenije.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "L: Deserialize<'de>"))]
pub struct Clause<L> {
    /// Podljezzaszczeje.
    #[serde(default)]
    pub subject: Option<Np<L>>,
    /// Skazujemoje.
    pub predicate: Predicate<L>,
    /// Otricanije.
    #[serde(default)]
    pub polarity: Polarity,
    /// Vopros s `li`.
    #[serde(default)]
    pub interrogative: bool,
    /// Dopolnjenija.
    #[serde(default)]
    pub args: Vec<(Role, Arg<L>)>,
    /// Obraszczenije.
    #[serde(default)]
    pub vocative: Option<Np<L>>,
    /// Porjadok slovov.
    #[serde(default)]
    pub order: ClauseOrder,
}
/// Konjecznyj znak.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default, Copy)]
pub enum Punctuation {
    /// Toczka.
    #[default]
    Period,
    /// Voprositjeljnyj znak.
    Question,
    /// Voskljicatjeljnyj znak.
    Exclamation,
}
/// Prjedlozzenije s konjecznym znakom.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "L: Deserialize<'de>"))]
pub struct Sentence<L> {
    /// Czasti.
    pub clauses: Vec<Clause<L>>,
    /// Konjecznyj znak.
    #[serde(default)]
    pub punctuation: Punctuation,
}
/// Cilyj tjekst.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "L: Deserialize<'de>"))]
pub struct Document<L> {
    /// Prjedlozzenija.
    pub sentences: Vec<Sentence<L>>,
}
impl<L> Np<L> {
    /// Gruppa s odnim glavnym slovom.
    pub fn new(head: Head<L>) -> Self {
        Self {
            head,
            number: singular(),
            det: None,
            numeral: None,
            adjs: vec![],
            genitive_mod: None,
            pp_mods: vec![],
            coord: vec![],
        }
    }
    /// Gruppa s suszczestvitjeljnym.
    pub fn noun(lemma: L) -> Self {
        Self::new(Head::Noun(lemma))
    }
    /// Zadajet czislo.
    pub fn with_number(mut self, n: Number) -> Self {
        self.number = n;
        if let Head::Pronoun { number, .. } = &mut self.head {
            *number = n;
        }
        self
    }
    /// Zadajet oprjedjelitjelj.
    pub fn with_det(mut self, d: Det) -> Self {
        self.det = Some(d);
        self
    }
    /// Dobavljajet prilagatjeljnoje.
    pub fn with_adj(mut self, lemma: L) -> Self {
        self.adjs.push(AdjMod {
            lemma,
            style: AdjStyle::Auto,
        });
        self
    }
    /// Zadajet czislitjeljnoje.
    pub fn with_numeral(mut self, n: NumSpec) -> Self {
        self.numeral = Some(n);
        self
    }
    /// Dobavljajet zavisimuju gruppu v roditjeljnom padjezzi.
    pub fn with_genitive(mut self, np: Self) -> Self {
        self.genitive_mod = Some(Box::new(np));
        self
    }
    /// Dobavljajet prjedlozznuju gruppu.
    pub fn with_pp(mut self, pp: Pp<L>) -> Self {
        self.pp_mods.push(pp);
        self
    }
    /// Sojedinjajet gruppy sojuzom `i`.
    pub fn and(mut self, np: Self) -> Self {
        self.coord.push((Conj::I, np));
        self
    }
}
impl<L> Clause<L> {
    /// Prjedlozzenije s odnim skazujemym.
    pub fn new(predicate: Predicate<L>) -> Self {
        Self {
            subject: None,
            predicate,
            polarity: Polarity::Affirmative,
            interrogative: false,
            args: vec![],
            vocative: None,
            order: ClauseOrder::Default,
        }
    }
    /// Vsje czasti v njejtraljnom porjadoci.
    pub fn slots(&self) -> Vec<Slot> {
        self.subject
            .iter()
            .map(|_| Slot::Subject)
            .chain([Slot::Predicate])
            .chain((0..self.args.len()).map(Slot::Arg))
            .collect()
    }
}
/// Upravljenije czislitjeljnogo v prjamyh padjezzah.
pub const fn numeral_governs(value: u64) -> (Case, Number) {
    match (value % 100, value % 10) {
        (11..=14, _) => (Case::Genitive, Number::Plural),
        (_, 1) => (Case::Nominative, Number::Singular),
        (_, 2) => (Case::Nominative, Number::Dual),
        (_, 3 | 4) => (Case::Nominative, Number::Plural),
        _ => (Case::Genitive, Number::Plural),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn government() {
        for p in Prep::ALL {
            assert!(
                slovnik_ling::governed_cases(p.word()).contains(&p.case()),
                "{p:?}"
            )
        }
    }
    #[test]
    fn numerals() {
        use Case::*;
        use Number::*;
        for (values, pair) in [
            (&[1, 21][..], (Nominative, Singular)),
            (&[2, 22], (Nominative, Dual)),
            (&[3, 4, 23], (Nominative, Plural)),
            (&[0, 5, 11, 12, 13, 14, 25], (Genitive, Plural)),
        ] {
            for &n in values {
                assert_eq!(numeral_governs(n), pair)
            }
        }
    }
}
