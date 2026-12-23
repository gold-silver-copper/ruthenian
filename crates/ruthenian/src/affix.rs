//! Affiksy: kazzdyj jest odina stroka tablicy.
use crate::root::Pos::{self, Adjective, Adverb, Noun, Verb};
use ruthenian_core::Gender::{self, Feminine, Masculine, Neuter};

/// Smysl affiksogo. Anglijskoje tolkovanije strojit [`crate::meaning`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sense {
    /// Napravljenije djejstvijego: anglijskoje slovo po glagoli.
    Toward(&'static str),
    /// Znovu.
    Again,
    /// Naczinatj.
    Begin,
    /// Dovoditj do konjeca.
    Finish,
    /// Njekotoroje vrjemjeno.
    AWhile,
    /// Odin raz.
    Once,
    /// Mnogo raz.
    Often,
    /// Sam sjebja.
    Oneself,
    /// Djelatj takim ili djelatj to.
    Make,
    /// Stavatj takim.
    Become,
    /// Zanimatj sja tjem.
    Practise,
    /// Tot, kto djelajet.
    Agent,
    /// Zzenszczina.
    Female,
    /// Djejstvije.
    Doing,
    /// Orudije.
    Tool,
    /// Kaczestvo.
    Quality,
    /// Sostojanije ili grupa.
    State,
    /// Czelovjek, izze imjejet djelo s tjem.
    Person,
    /// Malo.
    Small,
    /// Vjeliko.
    Big,
    /// Vjeszczj, izze imjejet to kaczestvo.
    Thing,
    /// Otnositjeljno togo.
    Of,
    /// Prinadljezzit jemu.
    Owned,
    /// Imjejet to.
    Having,
    /// Sdjelan iz togo.
    MadeOf,
    /// Sklonjen k tomu.
    Prone,
    /// Sluzzit tomu.
    For,
    /// Izze djelajet.
    Active,
    /// Izze jest sdjelan.
    Passive,
    /// Nje.
    Not,
    /// Bjez togo.
    Without,
    /// Najboleje.
    Most,
    /// Takim obrazom.
    Manner,
}

/// Oduszevljennostj novogo suszczestvitjeljnogo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Life {
    /// Oduszevljeno.
    Yes,
    /// Njeoduszevljeno.
    No,
    /// Kak osnova.
    Same,
}

/// Odin affiks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Affix {
    /// Pisjmo bjez divisogo.
    pub shape: &'static str,
    /// Pristavka li jest?
    pub prefix: bool,
    /// Czastj rjeczi osnovy.
    pub from: Pos,
    /// Czastj rjeczi novogo slovogo.
    pub to: Pos,
    /// Rod i oduszevljennostj novogo suszczestvitjeljnogo.
    pub noun: (Gender, Life),
    /// Mjenjajet li sja zadnjejazycznyj pjerjed suffiksom (`ruka`, `ruczka`)?
    pub soft: bool,
    /// Smysly po porjadoku: pjervyj jest obyczn.
    pub senses: &'static [Sense],
}

const fn pre(shape: &'static str, pos: Pos, senses: &'static [Sense]) -> Affix {
    Affix {
        shape,
        prefix: true,
        from: pos,
        to: pos,
        noun: (Masculine, Life::Same),
        soft: false,
        senses,
    }
}

const fn noun(
    shape: &'static str,
    from: Pos,
    gender: Gender,
    life: Life,
    soft: bool,
    senses: &'static [Sense],
) -> Affix {
    Affix {
        shape,
        prefix: false,
        from,
        to: Noun,
        noun: (gender, life),
        soft,
        senses,
    }
}

const fn other(
    shape: &'static str,
    from: Pos,
    to: Pos,
    soft: bool,
    senses: &'static [Sense],
) -> Affix {
    Affix {
        shape,
        prefix: false,
        from,
        to,
        noun: (Masculine, Life::No),
        soft,
        senses,
    }
}

use Life::{No, Same, Yes};
use Sense::*;

/// Vsje affiksy.
pub static AFFIXES: &[Affix] = &[
    // Pristavky glagologo.
    pre("po", Verb, &[AWhile, Begin, Finish]),
    pre("na", Verb, &[Toward("onto"), Toward("in quantity")]),
    pre("za", Verb, &[Begin, Toward("behind")]),
    pre("pri", Verb, &[Toward("up to")]),
    pre("pjerje", Verb, &[Again, Toward("across")]),
    pre("vy", Verb, &[Toward("out")]),
    pre("do", Verb, &[Finish, Toward("up to")]),
    pre("ot", Verb, &[Toward("away")]),
    pre("pod", Verb, &[Toward("under"), Toward("up close")]),
    pre("nad", Verb, &[Toward("over")]),
    pre("roz", Verb, &[Toward("apart")]),
    pre("s", Verb, &[Toward("together"), Toward("down")]),
    pre("u", Verb, &[Toward("away"), Finish]),
    pre("v", Verb, &[Toward("into")]),
    pre("iz", Verb, &[Toward("out of")]),
    pre("voz", Verb, &[Toward("up"), Again]),
    pre("vz", Verb, &[Toward("up")]),
    pre("ob", Verb, &[Toward("around")]),
    pre("o", Verb, &[Toward("around")]),
    pre("pro", Verb, &[Toward("through")]),
    // Pristavky inyh slovov.
    pre("nje", Verb, &[Not]),
    pre("nje", Noun, &[Not]),
    pre("nje", Adjective, &[Not]),
    pre("nje", Adverb, &[Not]),
    pre("naj", Adjective, &[Most]),
    // Pristavky mjesta i stupjenjego na imjeni: `porjadok`, `proholoda`, `nagoroda`.
    pre("po", Noun, &[Toward("along")]),
    pre("na", Noun, &[Toward("on")]),
    pre("za", Noun, &[Toward("behind")]),
    pre("pri", Noun, &[Toward("near")]),
    pre("pro", Noun, &[Toward("slight")]),
    pre("ob", Noun, &[Toward("around")]),
    pre("pod", Noun, &[Toward("under")]),
    pre("s", Noun, &[Toward("together")]),
    pre("u", Noun, &[Toward("at")]),
    pre("pjerjed", Noun, &[Toward("before")]),
    pre("pra", Noun, &[Toward("ancient")]),
    pre("po", Adjective, &[Small]),
    // Glagoly.
    other("i", Noun, Verb, true, &[Practise, Make]),
    other("i", Adjective, Verb, true, &[Make]),
    other("i", Verb, Verb, true, &[Make]),
    other("je", Adjective, Verb, true, &[Become]),
    other("je", Noun, Verb, true, &[Become]),
    other("a", Verb, Verb, false, &[Often]),
    other("va", Verb, Verb, false, &[Often]),
    other("yva", Verb, Verb, false, &[Often]),
    other("nu", Verb, Verb, false, &[Once]),
    other("ova", Noun, Verb, false, &[Practise]),
    other("ova", Adjective, Verb, false, &[Make]),
    other("ova", Verb, Verb, false, &[Often]),
    other("a", Noun, Verb, true, &[Practise]),
    other("sja", Verb, Verb, false, &[Oneself]),
    // Suszczestvitjeljnyje ot glagologo.
    noun("nije", Verb, Neuter, No, false, &[Doing]),
    noun("tjelj", Verb, Masculine, Yes, false, &[Agent]),
    noun("ba", Verb, Feminine, No, true, &[Doing]),
    noun("lo", Verb, Neuter, No, false, &[Tool]),
    noun("", Verb, Masculine, No, false, &[Doing]),
    noun("a", Verb, Feminine, No, false, &[Doing]),
    noun("ok", Verb, Masculine, No, true, &[Once, Doing]),
    noun("ka", Verb, Feminine, No, true, &[Doing, Tool]),
    noun("tj", Verb, Feminine, No, false, &[Doing]),
    noun("j", Verb, Feminine, No, false, &[Doing]),
    noun("jec", Verb, Masculine, Yes, true, &[Agent]),
    noun("ja", Verb, Feminine, No, false, &[Thing, Doing]),
    noun("snj", Verb, Feminine, No, false, &[Thing, Doing]),
    noun("nja", Verb, Feminine, No, true, &[Doing]),
    noun("ivo", Verb, Neuter, No, false, &[Thing]),
    noun("va", Verb, Feminine, No, false, &[Doing]),
    noun("aka", Verb, Masculine, Yes, false, &[Agent]),
    noun("jezz", Verb, Masculine, No, true, &[Doing]),
    noun("szczik", Verb, Masculine, Yes, false, &[Agent]),
    noun("un", Verb, Masculine, Yes, false, &[Agent]),
    noun("acz", Verb, Masculine, Yes, false, &[Agent]),
    noun("ar", Verb, Masculine, Yes, false, &[Agent]),
    noun("nik", Verb, Masculine, Yes, true, &[Agent]),
    // Suszczestvitjeljnyje ot suszczestvitjeljnogo.
    noun("stvo", Noun, Neuter, No, true, &[State]),
    noun("nik", Noun, Masculine, Yes, true, &[Person]),
    noun("ica", Noun, Feminine, Same, true, &[Female, Small]),
    noun("ka", Noun, Feminine, Same, true, &[Small, Female]),
    noun("ina", Noun, Feminine, No, true, &[Of, Thing]),
    noun("jec", Noun, Masculine, Same, true, &[Person, Small]),
    noun("iszcze", Noun, Neuter, No, true, &[Big]),
    noun("ok", Noun, Masculine, Same, true, &[Small]),
    noun("ik", Noun, Masculine, Same, true, &[Small, Person]),
    noun("a", Adjective, Feminine, No, false, &[Quality]),
    noun("oda", Adjective, Feminine, No, false, &[Quality]),
    noun("arj", Noun, Masculine, Yes, false, &[Person]),
    noun("jel", Noun, Masculine, Yes, true, &[Person]),
    noun("a", Noun, Feminine, No, false, &[Thing]),
    noun("ko", Noun, Neuter, Same, true, &[Small]),
    noun("ar", Noun, Masculine, Yes, false, &[Person]),
    noun("ak", Noun, Masculine, Yes, false, &[Person]),
    noun("ije", Noun, Neuter, No, true, &[State]),
    noun("ja", Noun, Feminine, No, false, &[Of, Thing]),
    noun("ba", Noun, Feminine, No, true, &[State]),
    noun("ota", Noun, Feminine, No, false, &[State]),
    noun("oba", Noun, Feminine, No, false, &[State]),
    noun("ynja", Noun, Feminine, Yes, false, &[Female]),
    noun("anin", Noun, Masculine, Yes, true, &[Person]),
    noun("acz", Noun, Masculine, Yes, false, &[Person]),
    noun("uh", Noun, Masculine, Yes, false, &[Person]),
    noun("jato", Noun, Neuter, Yes, true, &[Small]),
    noun("czik", Noun, Masculine, Same, false, &[Small, Person]),
    noun("szczik", Noun, Masculine, Yes, false, &[Person]),
    noun("uszka", Noun, Feminine, Same, true, &[Small]),
    noun("av", Noun, Masculine, No, false, &[Of]),
    noun("jezz", Noun, Masculine, No, true, &[State]),
    // Suszczestvitjeljnyje ot prilagatjeljnogo.
    noun("ostj", Adjective, Feminine, No, false, &[Quality]),
    noun("stvo", Adjective, Neuter, No, true, &[Quality]),
    noun("ota", Adjective, Feminine, No, false, &[Quality]),
    noun("ina", Adjective, Feminine, No, true, &[Thing, Quality]),
    noun("izna", Adjective, Feminine, No, true, &[Quality]),
    noun("ik", Adjective, Masculine, Yes, true, &[Person, Thing]),
    noun("ica", Adjective, Feminine, Same, true, &[Thing, Female]),
    noun("ok", Adjective, Masculine, No, true, &[Thing]),
    noun("ka", Adjective, Feminine, No, true, &[Thing]),
    noun("jec", Adjective, Masculine, Yes, true, &[Person]),
    noun("ak", Adjective, Masculine, Yes, false, &[Person]),
    noun("j", Adjective, Feminine, No, false, &[Quality]),
    noun("o", Adjective, Neuter, No, false, &[Quality]),
    noun("ije", Adjective, Neuter, No, true, &[Quality]),
    noun("ja", Adjective, Feminine, No, false, &[Thing, Quality]),
    noun("da", Adjective, Feminine, No, false, &[Quality]),
    noun("ysz", Adjective, Masculine, Yes, false, &[Person]),
    noun("jezzj", Adjective, Feminine, No, true, &[State]),
    noun("acz", Adjective, Masculine, Yes, false, &[Person]),
    noun("uk", Adjective, Masculine, Yes, false, &[Person]),
    // Prilagatjeljnyje.
    other("n", Noun, Adjective, true, &[Of, Having]),
    other("sk", Noun, Adjective, true, &[Of]),
    other("ov", Noun, Adjective, false, &[Of, Owned]),
    other("in", Noun, Adjective, true, &[Owned]),
    other("liv", Noun, Adjective, true, &[Prone]),
    other("at", Noun, Adjective, false, &[Having]),
    other("ist", Noun, Adjective, true, &[Having]),
    other("jenn", Noun, Adjective, true, &[MadeOf, Of]),
    other("jan", Noun, Adjective, true, &[MadeOf]),
    other("n", Verb, Adjective, true, &[For]),
    other("tjeljn", Verb, Adjective, false, &[For]),
    other("liv", Verb, Adjective, false, &[Prone]),
    other("k", Verb, Adjective, false, &[Prone]),
    other("uszcz", Verb, Adjective, false, &[Active]),
    other("t", Verb, Adjective, false, &[Passive]),
    other("l", Noun, Adjective, false, &[Having]),
    other("ij", Noun, Adjective, true, &[Of]),
    other("iv", Noun, Adjective, true, &[Prone]),
    other("av", Noun, Adjective, false, &[Having]),
    other("jenjk", Adjective, Adjective, true, &[Small]),
    other("iljn", Adjective, Adjective, true, &[Having]),
    other("jem", Verb, Adjective, false, &[Passive]),
    other("ovat", Adjective, Adjective, false, &[Having]),
    // Narjeczije.
    other("o", Adjective, Adverb, false, &[Manner]),
];

/// Slozzno prilagatjeljnoje bjez suffiksogo: `bjelonog` imjejet bjelu nogu.
pub static HAVING: Affix = Affix {
    shape: "",
    prefix: false,
    from: Noun,
    to: Adjective,
    noun: (Masculine, No),
    soft: false,
    senses: &[Having],
};

/// `bjez-` strojit prilagatjeljnoje iz suszczestvitjeljnogo so suffiksom.
pub static WITHOUT: Affix = Affix {
    shape: "bjez",
    prefix: true,
    from: Noun,
    to: Adjective,
    noun: (Masculine, No),
    soft: true,
    senses: &[Without],
};
