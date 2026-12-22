//! Gruppy slovov, skazujemoje i porjadok.
use crate::{Animacy, Case, Gender, Number, Person, Role, feature};
use serde::{Deserialize, Serialize};
/// Objavljajet [`Prep`], spisok [`Prep::ALL`], [`Prep::word`] i [`Prep::case`] iz odinogo istocznikogo.
macro_rules! define_preps {
    ( $( $variant:ident => ($word:literal, $case:ident) ),* $(,)? ) => {
        /// Prjedlog s oprjedjeljennym upravljenijem.
        #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Copy)]
        pub enum Prep {
            $(
                #[doc = concat!("`", $word, "` s padjezzom `", stringify!($case), "`.")]
                $variant,
            )*
        }
        impl Prep {
            /// Vsje prjedlogi po smyslu.
            pub const ALL: &[Self] = &[ $( Self::$variant ),* ];
            /// Slovo prjedlogogo.
            pub const fn word(self) -> &'static str {
                match self { $( Self::$variant => $word ),* }
            }
            /// Padjezz imjennoj gruppy.
            pub const fn case(self) -> Case {
                match self { $( Self::$variant => Case::$case ),* }
            }
        }
    };
}

define_preps! {
    Iz => ("iz", Ablative), Ot => ("ot", Ablative), Do => ("do", Ablative), SFrom => ("s", Ablative),
    U => ("u", Genitive), Bjez => ("bjez", Genitive), Dlja => ("dlja", Genitive), Okolo => ("okolo", Genitive),
    Protiv => ("protiv", Genitive), Vmjesto => ("vmjesto", Genitive), Kromje => ("kromje", Genitive), Radi => ("radi", Genitive),
    K => ("k", Dative), PoAlong => ("po", Dative), Blagodarja => ("blagodarja", Dative),
    VInto => ("v", Accusative), NaOnto => ("na", Accusative), ZaInto => ("za", Accusative),
    PodUnderInto => ("pod", Accusative), Czerjez => ("czerjez", Accusative), Pro => ("pro", Accusative), Skvozj => ("skvozj", Accusative),
    SWith => ("s", Instrumental), ZaBehind => ("za", Instrumental), PodUnder => ("pod", Instrumental),
    Nad => ("nad", Instrumental), Mjezzdu => ("mjezzdu", Instrumental), Pjerjed => ("pjerjed", Instrumental),
    VIn => ("v", Locative), NaOn => ("na", Locative), O => ("o", Locative), Pri => ("pri", Locative), PoAfter => ("po", Locative),
}
/// Svjazj dvoh grupp v odinom padjezzi.
///
/// Soczinitjeljnyj sojuz, `jako` i prilozzenije strojat jeje odinako: sljedujuszczaja gruppa
/// stoit v tom zze padjezzi, czto pjervaja. Svjazi sja otliczajut toljko slovom i
/// soglasovanijem glagola:
///
/// | Svjazj | Glagol sja soglasujet |
/// |---|---|
/// | `i` | so vsjem vmjestje: `dom i kniga ljezzajetje` |
/// | `ili`, `a`, `no` | s blizzajszim: `dom ili kniga ljezzajet` |
/// | `jako`, `a nje`, prilozzenije, dvojetoczije | s pjervoj gruppoj: `knigi jako dar ljezzajut` |
///
/// Zapjataja bjerjet smysl sljedujuszczego sojuzogo: `dom, sad ili kniga ljezzajet`.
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
    /// Bjez sojuzogo, toljko zapjataja.
    Zapjataja,
    /// `jako`: `rozumjej izobrjetjenije jako poisk`.
    Jako,
    /// Prilozzenije bjez slova: `papka ~/x`.
    Prilozzenije,
    /// `a nje`: `zakon, a nje spisok`.
    ANje,
    /// Dvojetoczije pjerjed ob'jasnjenijem: `dva sczeta: znanije i dolg`.
    Dvojetoczije,
}
impl Conj {
    /// Vybirajet li svjazj odinu gruppu iz njeskoljkih.
    pub const fn alternative(self) -> bool {
        matches!(self, Self::Ili | Self::A | Self::No)
    }
    /// Forma sojuzogo; pusta, kogda gruppy djelit toljko zapjataja ili nicz.
    pub const fn word(self) -> &'static str {
        match self {
            Self::I => "i",
            Self::A => "a",
            Self::Ili => "ili",
            Self::No => "no",
            Self::Jako => "jako",
            Self::ANje => "a nje",
            Self::Zapjataja | Self::Prilozzenije | Self::Dvojetoczije => "",
        }
    }
}
/// Podczinitjeljnyj sojuz.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubConj {
    /// `czto`.
    Czto,
    /// `da`.
    Da,
    /// `kogda`.
    Kogda,
    /// `jesli`.
    Jesli,
    /// `ibo`.
    Ibo,
    /// `hotja`.
    Hotja,
    /// `poka`.
    Poka,
    /// `jako`.
    Jako,
    /// `cztoby`.
    Cztoby,
    /// `kdje`.
    Kdje,
    /// `kuda`.
    Kuda,
    /// `poczemu`.
    Poczemu,
}
impl SubConj {
    /// Forma podczinitjeljnogo sojuzogo.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Czto => "czto",
            Self::Da => "da",
            Self::Kogda => "kogda",
            Self::Jesli => "jesli",
            Self::Ibo => "ibo",
            Self::Hotja => "hotja",
            Self::Poka => "poka",
            Self::Jako => "jako",
            Self::Cztoby => "cztoby",
            Self::Kdje => "kdje",
            Self::Kuda => "kuda",
            Self::Poczemu => "poczemu",
        }
    }
}
/// Vid priczastijego (§7.12).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParticipleKind {
    /// Djejstvitjeljnoje nastojaszczego vrjemjy.
    PresentActive,
    /// Djejstvitjeljnoje proszedszego vrjemjy.
    PastActive,
    /// Stradatjeljnoje nastojaszczego vrjemjy.
    PresentPassive,
    /// Stradatjeljnoje proszedszego vrjemjy.
    PastPassive,
}
/// Priczastije pri imjeni.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "L: Deserialize<'de>"))]
pub struct ParticipleMod<L> {
    /// Glagol.
    pub verb: L,
    /// Vid priczastijego.
    pub kind: ParticipleKind,
    /// Forma.
    #[serde(default)]
    pub style: AdjStyle,
}
/// Otnositjeljnoje mjestoimjenije (§5.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum RelPron {
    /// `izze`.
    #[default]
    Izze,
    /// `kotoryj`.
    Kotoryj,
}
/// Otnositjeljnoje pridatocznoje prjedlozzenije pri imjennoj gruppi.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "L: Deserialize<'de>"))]
pub struct RelClause<L> {
    /// Otnositjeljnoje mjestoimjenije.
    #[serde(default)]
    pub pron: RelPron,
    /// Rolj mjestoimjenijego v pridatocznom prjedlozzeniji.
    pub role: Role,
    /// Prjedlog pri mjestoimjeniji, jesli jest.
    #[serde(default)]
    pub prep: Option<Prep>,
    /// Pridatocznoje prjedlozzenije.
    pub clause: Box<Clause<L>>,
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
    /// Prjedmjet sravnjenijego v otlozznom padjezzi (§4.3): `dobrjejszij brata`.
    #[serde(default)]
    pub than: Option<Box<Np<L>>>,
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
/// Vid mjestoimjenijego.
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
    /// Vozvratnoje `sjebja`.
    Reflexive,
}
/// Glavnoje slovo gruppy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "L: Deserialize<'de>"))]
pub enum Head<L> {
    /// Suszczestvitjeljnoje.
    Noun(L),
    /// Mjestoimjenije.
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
    /// Bukvaljnyj tjekst: putj, komanda, imja. On sja nje sklonjajet i nje pjerjepisyvajet.
    Literal(String),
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
    /// Izvjestnaja gruppa bjez oprjedjelitjelja: `dobryj dom`, a nje `dobr dom`.
    /// Oprjedjelitjelj uzze znaczit to zze.
    #[serde(default)]
    pub definite: bool,
    /// Czislitjeljnoje.
    #[serde(default)]
    pub numeral: Option<NumSpec>,
    /// Prilagatjeljnyje.
    #[serde(default)]
    pub adjs: Vec<AdjMod<L>>,
    /// Priczastija pri imjeni.
    #[serde(default)]
    pub participles: Vec<ParticipleMod<L>>,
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
    /// Otnositjeljnoje pridatocznoje prjedlozzenije.
    #[serde(default)]
    pub rel_clause: Option<RelClause<L>>,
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
    /// Djejepriczastije nastojaszczego vrjemjy: `czitaja`.
    Gerund,
    /// Djejepriczastije proszedszego vrjemjy: `proczitav`.
    PastGerund,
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
    /// Njeskoljko prilagatjeljnyh; pjervyj sojuz nje zvuczit: `hytra, tjepla i igriva`.
    Adjs(Vec<(Conj, AdjMod<L>)>),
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
    /// Kratkoje mjestoimjenije.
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
    /// Prilagatjeljnoje, soglasovano s podljezzaszczim: `proidi sama`.
    Depictive(AdjMod<L>),
    /// Prjedlozzenije na mjestji dopolnjenijego, obyczno infinitiv so svojimi dopolnjenijami:
    /// `mogu pisatj knigu`. Bjez podczinitjeljnogo sojuzogo jego klitiki idut ko glavnomu
    /// glagolu: `ja sja mogu uczitj`.
    Clause(Box<Clause<L>>),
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
    /// Podljezzaszczeje dajet soglasovanije, no nje zvuczit: `imjejesz siljna mnjenija`.
    #[serde(default)]
    pub silent_subject: bool,
    /// Glagol upravljajet, no nje zvuczit: `otdjeljaj smysl ot formy, mjehanizm ot politiki`.
    #[serde(default)]
    pub silent_verb: bool,
    /// Sojuz s prjezznjeju czastju prjedlozzenijego.
    #[serde(default)]
    pub link: Option<Conj>,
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
    /// Podczinitjeljnyj sojuz v naczali prjedlozzenijego.
    #[serde(default)]
    pub subordinator: Option<SubConj>,
    /// Pridatocznyje prjedlozzenija.
    #[serde(default)]
    pub subordinate: Vec<Clause<L>>,
}
/// Konczenyj znak.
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
/// Prjedlozzenije s konczenym znakom.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "L: Deserialize<'de>"))]
pub struct Sentence<L> {
    /// Czasti.
    pub clauses: Vec<Clause<L>>,
    /// Konczenyj znak.
    #[serde(default)]
    pub punctuation: Punctuation,
}
impl<L> Np<L> {
    /// Gruppa s odnim glavnym slovom.
    pub fn new(head: Head<L>) -> Self {
        Self {
            head,
            number: singular(),
            det: None,
            definite: false,
            numeral: None,
            adjs: vec![],
            participles: vec![],
            genitive_mod: None,
            pp_mods: vec![],
            rel_clause: None,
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
    /// Stavit gruppu v oprjedjeljennuju formu.
    pub fn definite(mut self) -> Self {
        self.definite = true;
        self
    }
    /// Dobavljajet prilagatjeljnoje.
    pub fn with_adj(mut self, lemma: L) -> Self {
        self.adjs.push(AdjMod {
            lemma,
            style: AdjStyle::Auto,
            than: None,
        });
        self
    }
    /// Dobavljajet priczastije pri imjeni.
    pub fn with_participle(mut self, verb: L, kind: ParticipleKind) -> Self {
        self.participles.push(ParticipleMod {
            verb,
            kind,
            style: AdjStyle::Auto,
        });
        self
    }
    /// Zadajet otnositjeljnoje pridatocznoje prjedlozzenije.
    pub fn with_relative(mut self, rel: RelClause<L>) -> Self {
        self.rel_clause = Some(rel);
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
    pub fn and(self, np: Self) -> Self {
        self.link(Conj::I, np)
    }
    /// Dobavljajet gruppu s dannoj svjazju.
    pub fn link(mut self, conj: Conj, np: Self) -> Self {
        self.coord.push((conj, np));
        self
    }
}
impl<L> Clause<L> {
    /// Prjedlozzenije s odnim skazujemym.
    pub fn new(predicate: Predicate<L>) -> Self {
        Self {
            subject: None,
            silent_subject: false,
            silent_verb: false,
            link: None,
            predicate,
            polarity: Polarity::Affirmative,
            interrogative: false,
            args: vec![],
            vocative: None,
            order: ClauseOrder::Default,
            subordinator: None,
            subordinate: vec![],
        }
    }
    /// Zadajet podczinitjeljnyj sojuz.
    pub fn with_subordinator(mut self, s: SubConj) -> Self {
        self.subordinator = Some(s);
        self
    }
    /// Dobavljajet pridatocznoje prjedlozzenije.
    pub fn with_subordinate(mut self, c: Self) -> Self {
        self.subordinate.push(c);
        self
    }
    /// Vsje czasti v njejtraljnom porjadoci.
    pub fn slots(&self) -> Vec<Slot> {
        self.subject
            .iter()
            .filter(|_| !self.silent_subject)
            .map(|_| Slot::Subject)
            .chain([Slot::Predicate])
            .chain((0..self.args.len()).map(Slot::Arg))
            .collect()
    }
    /// Vsje czasti v porjadoci, kotoryj nazyvajet [`Clause::order`].
    pub fn ordered_slots(&self) -> Vec<Slot> {
        let mut order = self.slots();
        match &self.order {
            ClauseOrder::Default | ClauseOrder::Topicalized(Role::Subject) => {}
            ClauseOrder::Topicalized(r) => order.sort_by_key(|s| {
                !matches!(s, Slot::Arg(i) if self.args.get(*i).is_some_and(|(role, _)| role == r))
            }),
            ClauseOrder::Explicit(slots) => {
                let mut normalized = Vec::new();
                for s in slots.iter().chain(&order) {
                    if order.contains(s) && !normalized.contains(s) {
                        normalized.push(*s);
                    }
                }
                order = normalized;
            }
        }
        order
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
