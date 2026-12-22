//! Slovarnyje statji i roli dopolnjenijev.
use crate::{Case, Pos, feature};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
/// Vid glagologo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Aspect {
    /// Njesovjerszennyj.
    Imperfective,
    /// Sovjerszennyj.
    Perfective,
}
/// Stilj rjeczi.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Register {
    /// Prostoj.
    Plain,
    /// Cjerkovnyj.
    Liturgical,
    /// Stihotvornyj.
    Poetic,
}
/// Pisjmo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Script {
    /// Latinica.
    Latin,
    /// Kirillica.
    Cyrillic,
}
/// Rolj v prjedlozzeniji.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Role {
    /// Podljezzaszczeje.
    Subject,
    /// Prjamoje dopolnjenije.
    DirectObject,
    /// Kosvjennoje dopolnjenije.
    IndirectObject,
    /// Orudije.
    Instrument,
    /// Istocznik.
    Source,
    /// Mjesto.
    Location,
    /// Cjelj.
    Goal,
    /// Soputnik.
    Companion,
    /// Obraszczenije.
    Vocative,
    /// Obstojateljstvo.
    Adverbial,
}
/// Padjezz v slovarnoj statji.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Government(#[serde(with = "feature")] Case);
/// Upravljenije glagologo; otdjeljnyje roli zamjenjajut obszczeje pravilo.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ValencyFrame(BTreeMap<Role, Government>);
impl ValencyFrame {
    /// Njeperjehodnyj glagol.
    pub fn intransitive() -> Self {
        Self::default()
    }
    /// Glagol s prjamym dopolnjenijem.
    pub fn transitive() -> Self {
        Self::default().with_role(Role::DirectObject, Case::Accusative)
    }
    /// Glagol s dvoma dopolnjenijema.
    pub fn ditransitive() -> Self {
        Self::transitive().with_role(Role::IndirectObject, Case::Dative)
    }
    /// Zadajet padjezz roli.
    pub fn with_role(mut self, role: Role, case: Case) -> Self {
        self.0.insert(role, Government(case));
        self
    }
    /// Obycznyj padjezz roli.
    pub const fn default_case(role: Role) -> Case {
        match role {
            Role::Subject | Role::Adverbial => Case::Nominative,
            Role::DirectObject => Case::Accusative,
            Role::IndirectObject | Role::Goal => Case::Dative,
            Role::Instrument | Role::Companion => Case::Instrumental,
            Role::Source => Case::Ablative,
            Role::Location => Case::Locative,
            Role::Vocative => Case::Vocative,
        }
    }
    /// Padjezz pri dannom glagoli.
    pub fn case_for(&self, role: Role) -> Case {
        self.0.get(&role).map_or(Self::default_case(role), |g| g.0)
    }
}
/// Ljeksjema bjez vyvodimyh iz formy priznakov.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lexeme {
    /// Citatnaja forma.
    pub lemma: String,
    /// Czastj rjeczi.
    #[serde(with = "feature")]
    pub pos: Pos,
    /// Posljednij soglasnyj skrytoj osnovy.
    #[serde(default)]
    pub hidden_stem: Option<char>,
    /// Knizznaja forma.
    #[serde(default)]
    pub ocs_doublet: Option<String>,
    /// Upravljenije.
    #[serde(default)]
    pub valency: ValencyFrame,
    /// Vid glagologo.
    #[serde(default)]
    pub aspect: Option<Aspect>,
    /// Sobstvjenna imja sja piszet s vjelikoj bukvy vsjudu, nje toljko v naczali.
    #[serde(default)]
    pub name: bool,
}
impl Lexeme {
    /// Novaja slovarnaja statja.
    fn new(lemma: impl Into<String>, pos: Pos) -> Self {
        Self {
            lemma: lemma.into(),
            pos,
            hidden_stem: None,
            ocs_doublet: None,
            valency: ValencyFrame::default(),
            aspect: None,
            name: false,
        }
    }
    /// Suszczestvitjeljnoje.
    pub fn noun(lemma: impl Into<String>) -> Self {
        Self::new(lemma, Pos::Noun)
    }
    /// Osnova prilagatjeljnogo.
    pub fn adj(lemma: impl Into<String>) -> Self {
        Self::new(lemma, Pos::Adjective)
    }
    /// Pjerjehodnyj glagol.
    pub fn verb(lemma: impl Into<String>) -> Self {
        Self::new(lemma, Pos::Verb).with_valency(ValencyFrame::transitive())
    }
    /// Njeizmjenjajemoje slovo.
    pub fn invariable(lemma: impl Into<String>) -> Self {
        Self::new(lemma, Pos::Other)
    }
    /// Ukazyvajet soglasnyj osnovy.
    pub fn with_hidden_stem(mut self, c: char) -> Self {
        self.hidden_stem = Some(c);
        self
    }
    /// Ukazyvajet knizznyj dubljet.
    pub fn with_ocs_doublet(mut self, s: impl Into<String>) -> Self {
        self.ocs_doublet = Some(s.into());
        self
    }
    /// Ukazyvajet upravljenije.
    pub fn with_valency(mut self, v: ValencyFrame) -> Self {
        self.valency = v;
        self
    }
    /// Ukazyvajet vid.
    pub fn with_aspect(mut self, a: Aspect) -> Self {
        self.aspect = Some(a);
        self
    }
}
/// Slovarj s kljuczami.
pub trait Lexicon {
    /// Kljucz statji.
    type Id: Copy + Eq;
    /// Nahodit statju po kljuczu.
    fn resolve(&self, id: Self::Id) -> Lexeme;
}
/// Slovarj iz samih statjej.
#[derive(Clone, Copy, Default, Debug)]
pub struct DirectLexicon;
/// Dostup k statji v drjevi ili v slovarji.
pub trait ResolveLexeme<L> {
    /// Vozvraszczajet statju.
    fn resolve_lexeme(&self, item: &L) -> Lexeme;
}
impl ResolveLexeme<Lexeme> for DirectLexicon {
    fn resolve_lexeme(&self, item: &Lexeme) -> Lexeme {
        item.clone()
    }
}
impl<T: Lexicon> ResolveLexeme<T::Id> for T {
    fn resolve_lexeme(&self, item: &T::Id) -> Lexeme {
        self.resolve(*item)
    }
}
