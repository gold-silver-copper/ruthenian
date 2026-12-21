//! Suszczestvitjeljnyje: §3.1 i §3.3–§3.6a, vsje osmj padjezzov v vsjeh trjeh
//! czislah.
//!
//! **Tvjerdyje** okonczanija stojajut nizze, jaczejka za jaczejkoj, i tje
//! tablicy jesut norma. Mjagkij rjad nje imit svojej tablicy: po §3.2 on jest
//! `j` i tvjerdoje okonczanije, a `o` sja piszet `e` poslje `j`. Funkcija
//! [`soften`] jest to pravilo. Zvatjeljnyj padjezz jedinstvjennogo czislogo jest
//! jedinstvjennaja jaczejka, do kotoroj pravilo nje dohodit (`domje` protiv
//! `konju`); §3.1 nazyvajet ta dva okonczaniji prjamo.
//!
//! Prjezzdje kazzdoje sklonjenije jest imjelo dvje tablici, tvjerduju i
//! mjagkuju. Dovod jest byl takoj: pravilo jest vjerno v 14 jaczejkah i njevjerno
//! v odinoj, i provjerka takogo pravilogo jest trudnjejszaja provjerki tablicy. To
//! jest byla oszibka dvazzdy. Iskljuczenije jest dvje jaczejci, i ono jest
//! nazvano. A poka mjagkij rjad jest byl pisan otdjeljno, on jest pjerjestal
//! sovpadatj s tvjerdym: to zze smjagczennoje `-y` jest bylo pisano `-i` v §3.5
//! i `-ji` v §3.3, i nikto togo nje jest zamjetil.
//!
//! # Osmj padjezzov (§3.1)
//!
//! | Padjezz | Sokraszczenije | Funkcija |
//! |---|---|---|
//! | imjenitjeljnyj | im. | podljezzaszczeje; citatnaja forma |
//! | zvatjeljnyj | zv. | obraszczenije |
//! | vinitjeljnyj | vin. | prjamoje dopolnjenije |
//! | roditjeljnyj | rod. | prinadljezznostj, otnoszenije |
//! | **otlozznyj** | otl. | istocznik, proishozzdjenije, dvizzenije *ot* czega, priczina, sravnjenije |
//! | datjeljnyj | dat. | kosvjennoje dopolnjenije, poluczatjelj |
//! | tvoritjeljnyj | tv. | srjedstvo, soprovozzdjenije, skazujemoje |
//! | mjestnyj | mjest. | mjesto, tjema (`about`) |
//!
//! ## Poczemu rusinskij jazyk imit otlozznyj padjezz i otkuda on jest
//!
//! Obyczno govorjat, czto slavjanskije jazyki jesut «potirjali otlozznyj
//! padjezz». To nje jest tak: **oni jesut potirjali roditjeljnyj i jesut dali
//! formu otlozznogo padjezzogo funkciji roditjeljnogo.**
//!
//! - Praindojevropjejskij roditjeljnyj padjezz jedinstvjennogo czislogo
//!   tjematiczeskih osnovov jest byl `*-osyo`; otlozznyj jest byl `*-ōd`.
//! - Slavjanskoje okonczanije `-a` roditjeljnogo padjezzogo jedinstvjennogo
//!   czislogo `o`-osnovov (russkoje `дома`, starocjerkovnoslavjanskoje `доma`) jest
//!   zakonomirnoje prodolzzenije **`*-ōd`**, to jest otlozznogo padjezzogo.
//! - Praindojevropjejskoje `*-osyo` jest isczezlo iz slavjanskim
//!   suszczestvitjeljnym, no ono jest cjelo v sklonjeniji mjestoimjenijev i
//!   prilagatjeljnyh kak **`-ogo`**: russkoje `того`, `доброго`;
//!   starocjerkovnoslavjanskoje `того`, `доброѥго`. Kazzdyj slavjanskij jazyk
//!   jeszcze imit to okonczanije.
//!
//! Tak kazzdyj slavjanskij jazyk i sjegodnja imit oba okonczaniji; inoje jest
//! toljko jeju raspredjeljenije. Rusinskij jazyk vozvraszczajet jima
//! nasljedovannyje funkcijy:
//!
//! | | Rusinskij | Istocznik |
//! |---|---|---|
//! | roditjeljnyj jed. cz. (muzz. i srjed. rod) | `-ogo` | praindojevropjejskoje `*-osyo`, sohranjennoje v slavjanskom prilagatjeljnom |
//! | **otlozznyj jed. cz. (muzz. i srjed. rod)** | `-a` | praindojevropjejskoje `*-ōd`, nasljedovannaja forma otlozznogo padjezzogo |
//!
//! Potomu `doma` znaczit `from the house`, i to jest pjervoje znaczenije toj
//! formy, a `domogo` znaczit `of the house`. Czelovjek, kotoryj govorit na
//! ljubom slavjanskom jazyci, czitajet obje formi bjez obuczenijego.
//!
//! ## Gdje otlozznyj padjezz imit svoju formu i gdje nje imit
//!
//! Otlozznyj padjezz nje imit svojej formy vjezdje. Izmjerjeno po rodstvjennym
//! jazykom:
//!
//! | | otlozznyj nje sovpadajet s… | praindojevropjejskij | sanskrit |
//! |---|---|---|---|
//! | jedinstvjennoje czislo, muzzskoj rod | roditjeljnym | ✓ | 81 % |
//! | jedinstvjennoje czislo, srjednij rod | roditjeljnym | ✓ | 85 % |
//! | **jedinstvjennoje czislo, zzenskij rod** | roditjeljnym | ✗ | **1 %** |
//! | dvojstvjennoje czislo | datjeljnym | ✗ | 0 % |
//! | mnozzestvjennoje czislo | datjeljnym | ✗ | 0 % |
//!
//! Rusinskij jazyk sljedujet tomu toczno. Otlozznyj padjezz imit **svoju formu
//! toljko v jedinstvjennom czisli muzzskogo i srjednogo rodogo**; v inyh
//! mjestah on sovpadajet:
//!
//! - **zzenskij rod, jedinstvjennoje czislo** — otlozznyj = roditjeljnyj (kak v
//!   praindojevropjejskom jazyci i v sanskriti, 99 %);
//! - **dvojstvjennoje czislo** — otlozznyj = datjeljnyj = tvoritjeljnyj;
//! - **mnozzestvjennoje czislo** — otlozznyj = datjeljnyj.
//!
//! Potomu cjena novogo padjezzogo jest tak mala: on dobavljajet **odinu
//! jaczejku** k dvoma paradigmama iz czetyrjem (`II_MASCULINE` i `II_NEUTER`).
//! V kodi to djelajet [`resolve`] i jaczejka `abl` tablicov.
//!
//! ## Zvatjeljnyj padjezz
//!
//! Toljko v jedinstvjennom czisli, kak v kazzdom jazyci, kotoryj jego imit: v
//! mnozzestvjennom czisli imjenitjeljnyj = zvatjeljnyj v 90–100 %
//! (praindojevropjejskij 100 %, sanskrit 99 %, starocjerkovnoslavjanskij 90 %,
//! ukrainskij 99 %). Potomu rusinskij jazyk nje imit zvatjeljnogo padjezzogo
//! mnozzestvjennogo czislogo: na jego mjesti stojajet imjenitjeljnyj.
//!
//! Okonczanija sljedujut starocjerkovnoslavjanskomu i ukrainskomu jazyku; ta
//! dva jazyka tu poczti sovpadajetje:
//!
//! | | Rusinskij | Starocjerkovnoslavjanskij | Ukrainskij |
//! |---|---|---|---|
//! | muzzskoj rod, tvjerdyj | `-je` | `-e` (34 %) | `-e` (51 %) |
//! | muzzskoj rod, mjagkij | `-ju` | `-ju` (9 %) | `-ju` (7 %) |
//! | zzenskij rod | `-o` | `-o` (42 %) | `-o` (25 %) |
//! | srjednij rod | = imjenitjeljnyj | `-o` = im. (45 %) | = im. |
//!
//! ## Dvojstvjennoje czislo
//!
//! Tri raznyje formy, nikogda nje boljsze. I v sanskriti, i v
//! starocjerkovnoslavjanskom jazyci — v jazyci s osmjju padjezzami i v jazyci s
//! sjedmjju — padjezzi dvojstvjennogo czislogo sovpadajut v tje zze tri gruppy
//! v 99–100 %:
//!
//! | Gruppa | Padjezzi | Rusinskoje okonczanije (tvjerdyj muzzskoj rod) |
//! |---|---|---|
//! | prjamaja | im. = zv. = vin. | `-a` |
//! | priimjennaja | rod. = mjest. | `-u` |
//! | kosvjennaja | dat. = tv. = otl. | `-oma` |
//!
//! Istoczniki: starocjerkovnoslavjanskije `-a` / `-u` / `-oma`, rodstvjennyje
//! sanskritskim `-au` / `-yoḥ` / `-bhyām`. Dvojstvjennoje czislo oznaczajet
//! rovno dva prjedmjeta.
//!
//! ## Jatj, mjestnyj padjezz i dvje palatalizaciji
//!
//! Starocjerkovnoslavjanskij jazyk razliczajet zvatjeljnyj i mjestnyj padjezz
//! jedinstvjennogo czislogo po proishozzdjeniju:
//!
//! | | Starocjerkovnoslavjanskij | iz czega |
//! |---|---|---|
//! | zvatjeljnyj jed. cz. | `dome` | praindojevropjejskoje `*-e`, golyj glasnyj osnovy v stupjeni `e` |
//! | mjestnyj jed. cz. | `domě` | praindojevropjejskoje `*-oi`, diftong, kotoryj jest stal **jatjem** (`ě`) |
//!
//! Dva raznaja okonczaniji. Potom vostocznoslavjanskije jazyki jesut postupili s
//! jatjem po-raznomu:
//!
//! | | `ě` davajet | Sljedstvije |
//! |---|---|---|
//! | russkij | `e` | **sovpadjenije** — razliczije jest potirjano |
//! | bjelorusskij | `e` | sovpadjenije |
//! | **ukrainskij** | **`i`** | **razliczije jest sohranjeno**, kak inyj glasnyj |
//!
//! Rusinskij jazyk razdjeljajet refljeks jatjego v korjenjah i v imjennyh
//! okonczanijah (pravilo §2.6 / §3.2):
//! - **v korjenjah** jatj `*ě` davajet **`je`** (vostocznoslavjanskij obrazjec:
//!   `*lěsъ` → `ljes`, `*světъ` → `svjet`, `*věra` → `vjera`, `*rěka` → `rjeka`,
//!   `*sněgъ` → `snjeg`, `*květъ` → `cvjet`, `*svěťa` → `svjetcza`);
//! - **v imjennyh okonczanijah** jatj ostajet sja **`-i`** (`domi`, `polji`,
//!   `okni`, `ruci`, `nozi`).
//!
//! Sje razdjeljenije hranit dva vazznaja morfologiczeskaja razliczija: mjestnyj
//! padjezz jedinstvjennogo czislogo (`domi`) nje sovpadajet s zvatjeljnym
//! (`domje`), a mjagkij srjednij rod (`polji` v mjestnom i dvojstvjennom) nje
//! sovpadajet s imjenitjeljnym (`polje`), izbjegaja sjedmikratnogo sovpadjenija.
//! Toj zze razdjel hranit i ekavskij sjerbohorvatskij jazyk (`svet`/`reka`/`sneg`
//! v korjenjah pri `ruci`/`nozi` v okonczanijah).
//!
//! **Vtoraja palatalizacija djelajet to zze djelo v soglasnom.** Jatj iz `*-oi`
//! vyzyvajet *vtoruju* palatalizaciju soglasnyh `k`, `g`, `h`, a zvatjeljnoje
//! `-e` vyzyvajet *pjervuju*. Potomu osnovy na `k`, `g`, `h` razliczajut ta dva
//! padjezza dvazzdy — v glasnom i v soglasnom:
//!
//! | | pjervaja palatalizacija (zv. `-je`) | vtoraja palatalizacija (mjest. `-i`) |
//! |---|---|---|
//! | `k` | `cz` | `c` |
//! | `g` | `zz` | `z` |
//! | `h` | `sz` | `s` |
//!
//! `drug` → zvatjeljnyj `druzze`, mjestnyj `druzi`.
//!
//! Sohranjatj li vtoruju palatalizaciju — to jest nastojaszczij vybor.
//! Izmjerjennyj otvjet: **rusinskij jazyk stojajet s ukrainskim i
//! starocjerkovnoslavjanskim protiv russkogo**. V datjeljnom i mjestnom padjezzi
//! jedinstvjennogo czislogo zzenskih osnovov na `k`, `g`, `h`:
//!
//! | | vtoraja palatalizacija jest primjenjena |
//! |---|---|
//! | ukrainskij | **99 %** (`sobaka` → `sobaci`) |
//! | starocjerkovnoslavjanskij | 66 % (`noga` → `nozě`) |
//! | **russkij** | **0 %** (`sobaka` → `sobake`) |
//!
//! Russkij jazyk jest ustranil ju polnostjju. Rusinskij jazyk ju
//! sohranjajet: ona jest nasljedovana, ona jest pravilna, i ona hranit razliczije
//! padjezzov, kotoroje by bjez jeje stojalo toljko na glasnom.
//!
//! # Jeszcze nje v kodi
//!
//! - **Funkcijy padjezzov.** Tablica funkcijev v naczali togo moduljego jest
//!   opisanije. Tot modulj strojit formy; on nje provjerjajet, v kakoj funkciji
//!   padjezz stojajet.
//! - **Dvojstvjennoje czislo s czislitjeljnym `dva`.** Po §3.1 dvojstvjennoje
//!   czislo jest **objazatjeljno** s czislitjeljnym `dva`. Tot modulj davajet
//!   formy dvojstvjennogo czislogo, no on nje trjebujet jih poslje `dva`.
//! - **Soglasovanije razliczajet sovpavszije formy.** `doma` jest i otlozznyj
//!   padjezz jedinstvjennogo czislogo, i imjenitjeljnyj dvojstvjennogo (§3.3).
//!   Ta dvje formi razliczajet soglasovanije: suszczestvitjeljnoje v dvojstvjennom
//!   czisli trjebujet prilagatjeljnoje i glagol v dvojstvjennom czisli. Tot
//!   modulj soglasovanijego nje provjerjajet.
//! - **Soglasovanije suszczestvitjeljnyh muzzskogo rodogo na `-a`.** Po §3.5
//!   `sluga'` imit formy pjervogo sklonjenijego, no soglasovanije muzzskogo
//!   rodogo: `moj sluga'`, nje `moja`. Tot modulj davajet toljko formy slova; rod
//!   czitajet citatnaja forma, a soglasovanije jest djelo inyh moduljev.

use crate::fallback::UNREADABLE;
use crate::grammar::{Animacy, Case, Gender, Number};
use crate::lemma::{Declension, Nominal};
use crate::spelling::{Palatal, join, palatalize};

/// Kotoryj iz czetyrjem naborom okonczanijev prinimajet citatnaja forma.
///
/// Vtoroje sklonjenije razliczajet rod, a pjervoje i trjetoje jego nje
/// razliczajetje. Potomu to pjerjeczisljenije jest sklonjenije i toljko to
/// razliczije rodogo, kotoroje jest vazzno.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Set {
    /// §3.3 — vtoroje sklonjenije, muzzskoj rod: `dom`, `konj`, `drug`.
    IiMasculine,
    /// §3.4 — vtoroje sklonjenije, srjednij rod: `okno`, `polje`, `czudoviszcze`, `taksi`.
    IiNeuter,
    /// §3.5 — pjervoje sklonjenije, suszczestvitjeljnyje na `-a`: `zzena`,
    /// `kniga`, `zjemlja`, `nacija`, `sluga'`.
    I,
    /// §3.6 — trjetoje sklonjenije, zzenskij rod na soglasnyj: `noczj'`,
    /// `kostj'`.
    Iii,
}

/// Sklonjajet suszczestvitjeljnoje.
///
/// Citatnaja forma sama hranit svoj rod, oduszevljennostj, sklonjenije i
/// tvjerdostj (§2.1, §3.2), potomu niczto inoje nje jest nudzzno. Jesli slovo
/// nje jest citatnaja forma, funkcija vozvraszczajet `UNREADABLE`.
///
/// ```
/// use ruthenian_core::{noun, Case, Number};
///
/// // §3.3, the hard masculine
/// assert_eq!(noun("dom", Case::Nominative, Number::Singular), "dom");
/// assert_eq!(noun("dom", Case::Vocative, Number::Singular), "domje");
/// assert_eq!(noun("dom", Case::Genitive, Number::Singular), "domogo");
/// assert_eq!(noun("dom", Case::Ablative, Number::Singular), "doma");
/// assert_eq!(noun("dom", Case::Locative, Number::Singular), "domi");
/// assert_eq!(noun("dom", Case::Nominative, Number::Plural), "domy");
///
/// // The velar stem distinguishes the vocative from the locative twice over —
/// // first palatalization against second (§3.1).
/// assert_eq!(noun("Drug", Case::Vocative, Number::Singular), "druzze");
/// assert_eq!(noun("Drug", Case::Locative, Number::Singular), "druzi");
///
/// // §3.6, and the mark that makes it feminine rather than a soft masculine
/// assert_eq!(noun("noczj'", Case::Instrumental, Number::Singular), "noczjju");
/// assert_eq!(noun("konj", Case::Instrumental, Number::Singular), "konjem");
/// ```
pub fn noun(word: &str, case: Case, number: Number) -> String {
    let Some(n) = Nominal::read(word) else {
        return UNREADABLE.to_string();
    };
    let set = match (n.declension, n.gender) {
        (Declension::I, _) => Set::I,
        (Declension::III, _) => Set::Iii,
        (Declension::II, Gender::Neuter) => Set::IiNeuter,
        (Declension::II, _) => Set::IiMasculine,
    };
    let case = resolve(set, case, number, n.animacy);
    let Some((ending, palatal)) = ending(set, n.soft, n.bare_nom, case, number) else {
        return UNREADABLE.to_string();
    };
    join(&palatalize(&n.stem, palatal), &ending)
}

/// Svodit sovpadajuszczije padjezzi, tak czto tablica nizze imit odin rjad na
/// kazzduju *formu*.
///
/// §3.1: zvatjeljnyj padjezz jest toljko v jedinstvjennom czisli (v inyh
/// czislah stojajet imjenitjeljnyj); dvojstvjennoje czislo imit tri formy
/// (im. = zv. = vin., rod. = mjest., dat. = tv. = otl.); otlozznyj padjezz
/// sovpadajet s datjeljnym v dvojstvjennom i v mnozzestvjennom czisli. Potom
/// §3.7 stavit vinitjeljnyj padjezz oduszevljennyh suszczestvitjeljnyh na
/// otlozznyj v jedinstvjennom czisli i na roditjeljnyj v mnozzestvjennom.
///
/// Suszczestvitjeljnyje muzzskogo rodogo na `-a` (§3.5) tu nje jesut
/// iskljuczenije: `vizzu slugu` imit vinitjeljnyj padjezz pjervogo sklonjenijego
/// na `-u`, a nje otlozznyj padjezz muzzskogo rodogo. Forma sljedujet
/// sklonjeniju, a nje rodu.
pub(crate) fn resolve(set: Set, case: Case, number: Number, animacy: Animacy) -> Case {
    use Case::*;
    use Number::*;

    // §3.1: no vocative plural, and the dual vocative is the nominative.
    if case == Vocative && number != Singular {
        return Nominative;
    }
    // §3.1: the ablative is distinct only in the singular.
    if case == Ablative && number != Singular {
        return Dative;
    }
    if case == Accusative {
        return match (set, number, animacy) {
            // The dual accusative is the nominative in every paradigm (§3.3).
            (_, Dual, _) => Nominative,
            // §3.7: the singular's oblique accusative belongs to **declension
            // II masculine alone**. §3.5 states it outright for `sluga'`
            // ("vizzu slugu — declension I accusative -u, not the masculine
            // ablative"), the neuter keeps its nominative (`vizzu okno`, as
            // every Slavic language has it), and declension III patterns with
            // the other feminines (`vizzu myszj`, Russian `вижу мышь`).
            (Set::I, Singular, _) => Accusative,
            (Set::IiNeuter | Set::Iii, Singular, _) => Nominative,
            (Set::IiMasculine, Singular, Animacy::Animate) => Ablative,
            // §3.7: the plural genitive-accusative reaches **every** animate
            // noun, the neuter included — the adjective's one plural column
            // could not agree with a neuter noun that opted out.
            (_, Plural, Animacy::Animate) => Genitive,
            (_, _, Animacy::Inanimate) => Nominative,
        };
    }
    case
}

/// **Mjagkoje** sootvjetstvije tvjerdogo okonczanijego (§3.2).
///
/// Odino pravilo: `j` i tvjerdoje okonczanije, a `o` sja piszet `e` poslje
/// `j`. Ono stojajet na mjesti trjeh zamjenov, kotoryje jesut byli v §3.2 prjezzdje
/// — `je` vmjesto `o`, `ju` vmjesto `u`, `i` vmjesto `y`. Potomu mjagkij rjad
/// nje trjebujet svojej tablicy.
///
/// ```text
/// ""  -> j        ogo -> jego     oj -> jej      y -> jy
/// a   -> ja       om  -> jem      i  -> ji       ov -> jev
/// u   -> ju       oma -> jema     o  -> je       am -> jam
/// ```
///
/// Zvatjeljnyj padjezz jedinstvjennogo czislogo muzzskogo i zzenskogo rodogo
/// jest jaczejka, do kotoroj pravilo nje dohodit: §3.1 nazyvajet tje
/// okonczanija prjamo (`konju`, `zjemljo`), i jih nje mozzno vyvoditj iz
/// tvjerdyh. Kromje togo, zaimstvovanija srjednogo rodogo na `-i`, `-u` i
/// inoje `-e` (§12.3: `taksi`, `kenguru`, `kafe`) hranjat goluju osnovu v
/// imjenitjeljnom, zvatjeljnom i vinitjeljnom padjezzi jedinstvjennogo czislogo.
///
/// **Tvoritjeljnyj padjezz na `-jej` nje jest iskljuczenije** (§3.5). On jest
/// `oj`, v kotorom `o` sja piszet `e` poslje `j`, toczno kak `ogo` davajet `jego`.
/// Russkoje `землёй` jest udarnoje `землей`, a §2.3 togo sdvigogo nje piszet;
/// potomu oba jazyka tu sovpadajetje bjez osobogo pravilogo.
///
/// Pravilo nje trogajet `-jy`. Roditjeljnyj padjezz `zjemljy` i datjeljnyj
/// `zjemlji` zvuczat odinakovo, no na pisjmi ona nje sovpadajetje (§3.2), i
/// tak mjagkij rjad hranit razliczije padjezzov, kotoroje imit tvjerdyj rjad.
fn soften(hard: &str) -> String {
    match hard.strip_prefix('o') {
        _ if hard.is_empty() => "j".to_string(),
        Some(rest) => format!("je{rest}"),
        None => format!("j{hard}"),
    }
}

crate::dsl::paradigm! {
    /// §3.3 — vtoroje sklonjenije, muzzskoj rod, tvjerdyj rjad. `dom`, `drug`.
    ///
    /// Toljko tvjerdyj rjad stojajet v tablici, tu i nizze; mjagkij rjad
    /// vyvodit [`soften`]. To nje jest ekonomija mjestogo. Tak mjagkij rjad
    /// vsjegda sovpadajet s tvjerdym; poka on jest byl pisan otdjeljno, on nje
    /// jest sovpadal.
    ///
    /// `Second` stojajet toljko pri `-i` iz jatja (§3.8, pravilo 5). Inoje `-i`
    /// jest toljko `-y`, pisanoje po pravilu 1: imjenitjeljnyj padjezz
    /// mnozzestvjennogo czislogo `drugi`, roditjeljnyj `knigi`. Takoje `-i` nje
    /// jest iz jatja i nje vyzyvajet palatalizacijy. Toljko potomu `knigi`
    /// (roditjeljnyj) i `knizi` (datjeljnyj) nje sovpadajetje. Zvatjeljnoje
    /// `-je` jest jedinstvjennoje mjesto pjervoj palatalizacijy v imjennom
    /// sklonjeniji: `druzze`, `otjecze`.
    ///
    /// # Tvjerdyj rjad: `dom` (`house`, osnova `dom-`)
    ///
    /// | Padjezz | Jedinstvjennoje | Dvojstvjennoje | Mnozzestvjennoje |
    /// |---|---|---|---|
    /// | imjenitjeljnyj | `dom` | `doma` | `domy` |
    /// | zvatjeljnyj | `domje` | `doma` | `domy` |
    /// | vinitjeljnyj | `dom` / `doma` `¹` | `doma` | `domy` / `domov` `¹` |
    /// | roditjeljnyj | `domogo` | `domu` | `domov` |
    /// | **otlozznyj** | `doma` | `domoma` | `domom` |
    /// | datjeljnyj | `domu` | `domoma` | `domom` |
    /// | tvoritjeljnyj | `domom` | `domoma` | `domami` |
    /// | mjestnyj | `domi` | `domu` | `domah` |
    ///
    /// `¹` oduszevljennyje suszczestvitjeljnyje prinimajut tu formu v vinitjeljnom
    /// padjezzi (§3.7).
    ///
    /// # Mjagkij rjad: `konj` (`horse`, osnova `kon-`)
    ///
    /// | Padjezz | Jedinstvjennoje | Dvojstvjennoje | Mnozzestvjennoje |
    /// |---|---|---|---|
    /// | imjenitjeljnyj | `konj` | `konja` | `konjy` |
    /// | zvatjeljnyj | `konju` | `konja` | `konjy` |
    /// | vinitjeljnyj | `konja` | `konja` | `konjev` |
    /// | roditjeljnyj | `konjego` | `konju` | `konjev` |
    /// | **otlozznyj** | `konja` | `konjema` | `konjem` |
    /// | datjeljnyj | `konju` | `konjema` | `konjem` |
    /// | tvoritjeljnyj | `konjem` | `konjema` | `konjami` |
    /// | mjestnyj | `konji` | `konju` | `konjah` |
    ///
    /// # Osnova na `k`, `g`, `h`: `drug` (`friend`, oduszevljennoje, osnova `drug-`)
    ///
    /// | Padjezz | Jedinstvjennoje | Dvojstvjennoje | Mnozzestvjennoje |
    /// |---|---|---|---|
    /// | imjenitjeljnyj | `drug` | `druga` | `drugi` |
    /// | zvatjeljnyj | `druzze` | `druga` | `drugi` |
    /// | vinitjeljnyj | `druga` | `druga` | `drugov` |
    /// | roditjeljnyj | `drugogo` | `drugu` | `drugov` |
    /// | **otlozznyj** | `druga` | `drugoma` | `drugom` |
    /// | datjeljnyj | `drugu` | `drugoma` | `drugom` |
    /// | tvoritjeljnyj | `drugom` | `drugoma` | `drugami` |
    /// | mjestnyj | `druzi` | `drugu` | `drugah` |
    ///
    /// Imjenitjeljnyj padjezz mnozzestvjennogo czislogo `drugi` jest `-y`,
    /// pisanoje po pravilu 1. Zvatjeljnyj `druzze` imit **pjervuju**
    /// palatalizaciju, a mjestnyj `druzi` imit **vtoruju**: ta dvje jaczejci nje
    /// sovpadajetje ni v soglasnom, ni v glasnom (§3.8).
    ///
    /// **O sovpadjeniji formov.** `doma` jest i otlozznyj padjezz jedinstvjennogo
    /// czislogo, i imjenitjeljnyj dvojstvjennogo. To jest nasljedovano, to nje
    /// jest oszibka: starocjerkovnoslavjanskij jazyk imit toczno to zze
    /// sovpadjenije (roditjeljnyj padjezz jedinstvjennogo czislogo `-a` =
    /// imjenitjeljnyj dvojstvjennogo `-a`), jako oba okonczaniji prodolzzajetje
    /// raznyje praindojevropjejskije okonczanija, kotoryje jesut zakonomirno
    /// sovpali. Formy razliczajet soglasovanije: suszczestvitjeljnoje v
    /// dvojstvjennom czisli trjebujet prilagatjeljnoje i glagol v dvojstvjennom
    /// czisli.
    ///
    /// # O datjeljnom padjezzi muzzskogo rodogo (§3.6a)
    ///
    /// Ukrainskij jazyk jest rasprostranil `-ovi` iz `u`-osnovam na **65 %**
    /// suszczestvitjeljnyh muzzskogo rodogo (`domovi`). Takoje pravilo jest
    /// privljekatjeljno: datjeljnyj padjezz by togda nikogda nje sovpadal s
    /// otlozznym na `-a` i s mjestnym na `-i`. No rusinskij jazyk prinimajet
    /// **`-u`**.
    ///
    /// `-u` jest starocjerkovnoslavjanskoje okonczanije (37 %). Jego imjat
    /// russkij, bjelorusskij, poljskij i starocjerkovnoslavjanskij jazyki, a
    /// `-ovi` jest ukrainskoje novszestvo iz mala klassa osnovov. Zadacza jest
    /// «najblizze k starocjerkovnoslavjanskomu, najblizze k vsjem slavjanskim
    /// jazykom», i `-u` pobjezzdajet i tam, i tam. Ono sozdajet sovpadjenije:
    /// datjeljnyj padjezz jedinstvjennogo czislogo `domu` = roditjeljnyj i
    /// mjestnyj dvojstvjennogo `domu`. To sovpadjenije jest nasljedovano iz
    /// starocjerkovnoslavjanska jazyka, kotoryj imit toczno to zze.
    pub const II_MASCULINE = [
        //   singular        dual      plural
        nom: "",             "a",      "y";
        voc: (First "je"),   -,        -;
        acc: -,              -,        -;
        gen: "ogo",          "u",      "ov";
        abl: "a",            -,        -;
        dat: "u",            "oma",    "om";
        ins: "om",           "oma",    "ami";
        loc: (Second "i"),   "u",      "ah";
    ];

    /// §3.4 — vtoroje sklonjenije, srjednij rod. `okno`.
    ///
    /// Okonczanije `-i` dvojstvjennogo czislogo prodolzzajet
    /// starocjerkovnoslavjanskoje `-ě` (`dvě selě`), potomu ono jest iz jatja i
    /// vyzyvajet palatalizaciju. Zvatjeljnyj padjezz srjednogo rodogo jest
    /// imjenitjeljnyj v kazzdom izmjerjennom jazyci: sanskrit 84 % `∅`,
    /// starocjerkovnoslavjanskij 45 %.
    ///
    /// # Tvjerdyj rjad: `okno` (`window`, osnova `okn-`)
    ///
    /// | Padjezz | Jedinstvjennoje | Dvojstvjennoje | Mnozzestvjennoje |
    /// |---|---|---|---|
    /// | imjenitjeljnyj | `okno` | `okni` | `okna` |
    /// | zvatjeljnyj | `okno` | `okni` | `okna` |
    /// | vinitjeljnyj | `okno` | `okni` | `okna` / `oknov` `¹` |
    /// | roditjeljnyj | `oknogo` | `oknu` | `oknov` |
    /// | **otlozznyj** | `okna` | `oknoma` | `oknom` |
    /// | datjeljnyj | `oknu` | `oknoma` | `oknom` |
    /// | tvoritjeljnyj | `oknom` | `oknoma` | `oknami` |
    /// | mjestnyj | `okni` | `oknu` | `oknah` |
    ///
    /// `¹` oduszevljennyje suszczestvitjeljnyje prinimajut tu formu v vinitjeljnom
    /// padjezzi (§3.7).
    ///
    /// # Mjagkij rjad: `polje` (`field`, osnova `pol-`)
    ///
    /// Imjenitjeljnyj `polje`, roditjeljnyj `poljego`, otlozznyj `polja`,
    /// datjeljnyj `polju`, tvoritjeljnyj `poljem`, mjestnyj `polji`;
    /// dvojstvjennoje czislo `polji` / `polju` / `poljema`; mnozzestvjennoje
    /// czislo `polja` / `poljev` / `poljem` / `poljami` / `poljah`.
    ///
    /// Mjestnyj padjezz i dvojstvjennoje czislo imitje `polji`, a nje `polje`,
    /// i tu pravilo §3.2 pokazyvajet svoju cjenu. Oba okonczaniji jestje `-i` iz
    /// jatja, potomu oba davajetje mjagkoje `-ji`. S okonczanijem `-je` ona by
    /// sovpala s imjenitjeljnym padjezzom, i `polje` by stojalo v sjedmi
    /// jaczejkah: imjenitjeljnyj, zvatjeljnyj i vinitjeljnyj padjezz
    /// jedinstvjennogo czislogo, vsje tri jaczejki dvojstvjennogo czislogo i
    /// mjestnyj padjezz jedinstvjennogo. Tvjerdyj srjednij rod razliczajet `okno`
    /// i `okni`, a mjagkij topjerj razliczajet `polje` i `polji`.
    ///
    /// # Mjagkij rjad na szipjaszczij: `czudoviszcze` (osnova `czudoviszcz-`)
    ///
    /// Po pravilu 2 iz §3.8 bukva `j` sja nje piszet poslje `cz`, `sz`, `zz`,
    /// `szcz` pjerjed glasnym. Potomu mjagkije suszczestvitjeljnyje srjednogo
    /// rodogo na szipjaszczij imjat citatnuju formu na `-e`, a nje na `-je`
    /// (`czudoviszcze`, `pljetcze`, `lozze`), i sklonjajut sja toczno kak `polje`
    /// bjez `j`: imjenitjeljnyj `czudoviszcze`, roditjeljnyj `czudoviszczego`,
    /// otlozznyj `czudoviszcza`, datjeljnyj `czudoviszczu`, tvoritjeljnyj
    /// `czudoviszczem`, mjestnyj `czudoviszczi`; dvojstvjennoje czislo
    /// `czudoviszczi` / `czudoviszczu` / `czudoviszczema`; mnozzestvjennoje
    /// czislo `czudoviszcza` / `czudoviszczev` / `czudoviszczem` /
    /// `czudoviszczami` / `czudoviszczah`.
    ///
    /// # Zaimstvovanija na glasnyj (§12.3): `taksi`, `kenguru`, `kafe`
    ///
    /// Zaimstvovanija na `-o` (`mjetro`, `kino`) sklonjajut sja kak `okno`
    /// (`mjetrogo`, `mjetru`). Zaimstvovanija na `-i`, `-u` ili na `-e` nje
    /// poslje `j` i nje poslje szipjaszczogo (`taksi`, `kenguru`, `kafe`) hranjat
    /// svoju citatnuju formu v imjenitjeljnom, zvatjeljnom i vinitjeljnom padjezzi
    /// jedinstvjennogo czislogo, a v ostaljnyh jaczejkah prinimajut mjagkij rjad
    /// sjej tablicy: `taksi`, roditjeljnyj `taksijego`, otlozznyj `taksija`,
    /// datjeljnyj `taksiju`, tvoritjeljnyj `taksijem`, mjestnyj `taksiji`;
    /// dvojstvjennoje czislo `taksiji` / `taksiju` / `taksijema`; mnozzestvjennoje
    /// czislo `taksija` / `taksijev` / `taksijem` / `taksijami` / `taksijah`.
    pub const II_NEUTER = [
        //   singular        dual           plural
        nom: "o",            (Second "i"),  "a";
        voc: "o",            -,             -;
        acc: -,              -,             -;
        gen: "ogo",          "u",           "ov";
        abl: "a",            -,             -;
        dat: "u",            "oma",         "om";
        ins: "om",           "oma",         "ami";
        loc: (Second "i"),   "u",           "ah";
    ];

    /// §3.5 — pjervoje sklonjenije. `zzena`, `kniga` i (mjagkoje) `zjemlja`.
    ///
    /// Roditjeljnoje `-y` nje jest iz jatja: `kniga` -> `knigi` toljko po
    /// pravilu 1, protiv datjeljnogo i mjestnogo `knizi`. Pjervoje sklonjenije
    /// hranit svoj vinitjeljnyj padjezz (`slugu`), potomu to jest jedinstvjennaja
    /// tablica s jaczejkoj `acc`.
    ///
    /// # Tvjerdyj rjad: `zzena` (`woman`, osnova `zzen-`)
    ///
    /// | Padjezz | Jedinstvjennoje | Dvojstvjennoje | Mnozzestvjennoje |
    /// |---|---|---|---|
    /// | imjenitjeljnyj | `zzena` | `zzeni` | `zzeny` |
    /// | zvatjeljnyj | `zzeno` | `zzeni` | `zzeny` |
    /// | vinitjeljnyj | `zzenu` | `zzeni` | `zzeny` / `zzenov` `¹` |
    /// | roditjeljnyj | `zzeny` | `zzenu` | `zzenov` |
    /// | **otlozznyj** | `zzeny` | `zzenama` | `zzenam` |
    /// | datjeljnyj | `zzeni` | `zzenama` | `zzenam` |
    /// | tvoritjeljnyj | `zzenoj` | `zzenama` | `zzenami` |
    /// | mjestnyj | `zzeni` | `zzenu` | `zzenah` |
    ///
    /// `¹` oduszevljennyje suszczestvitjeljnyje prinimajut tu formu v vinitjeljnom
    /// padjezzi (§3.7).
    ///
    /// Otlozznyj padjezz jedinstvjennogo czislogo **jest forma roditjeljnogo**,
    /// kak v praindojevropjejskom jazyci i v sanskriti (99 %). Datjeljnyj i
    /// mjestnyj padjezz sovpadajetje: oba prodolzzajetje starocjerkovnoslavjanskoje
    /// `-ě`, i ona sovpadajetje v starocjerkovnoslavjanskom, v russkom i v
    /// ukrainskom jazyci (ukrainskoje `-i` 55 % v oboju jaczejku). Razliczatj ja
    /// by bylo novszestvo, a nje sohranjenije starogo.
    ///
    /// # Zzenskij rod na `k`, `g`, `h`: `kniga` (`book`, osnova `knig-`)
    ///
    /// Imjenitjeljnyj `kniga`, zvatjeljnyj `knigo`, vinitjeljnyj `knigu`,
    /// roditjeljnyj i otlozznyj `knigi` (toljko pravilo pisjmogo), **datjeljnyj i
    /// mjestnyj `knizi`** (vtoraja palatalizacija `g` → `z`), tvoritjeljnyj
    /// `knigoj`; dvojstvjennoje czislo `knizi` / `knigu` / `knigama`;
    /// mnozzestvjennoje czislo `knigi` / `knigov` / `knigam` / `knigami` /
    /// `knigah`.
    ///
    /// Roditjeljnyj padjezz `knigi` i datjeljnyj i mjestnyj `knizi` razliczajet
    /// toljko palatalizacija: glasnyj jest tot zze. To jest toczno ukrainskij
    /// obrazjec (`knyhy` / `knyzi`). Russkij jazyk jego jest potirjal: tam
    /// stojajut `книги` i `книге` s cjelym `г`.
    ///
    /// # Mjagkij rjad: `zjemlja` (`earth`, osnova `zjeml-`)
    ///
    /// Imjenitjeljnyj `zjemlja`, zvatjeljnyj `zjemljo`, vinitjeljnyj `zjemlju`,
    /// roditjeljnyj i otlozznyj `zjemljy`, datjeljnyj i mjestnyj `zjemlji`,
    /// tvoritjeljnyj `zjemljej`; dvojstvjennoje czislo `zjemlji` / `zjemlju` /
    /// `zjemljama`; mnozzestvjennoje czislo `zjemljy` / `zjemljev` / `zjemljam` /
    /// `zjemljami` / `zjemljah`.
    ///
    /// # Osnovy na glasnyj: `nacija` (`nation`, osnova `naci-`)
    ///
    /// Osnova mozzet imjetj glasnyj na konjeci, i v sklonjeniji niczto nje jest inoje.
    /// Pravilo 3 iz §3.8 stavit mjagkij znak v okonczanije, a nje v osnovu.
    /// Potomu `nacija` jest `naci-` i tje zze okonczanija, kotoryje prinimajet
    /// `zjemlja`:
    ///
    /// Imjenitjeljnyj `nacija`, zvatjeljnyj `nacijo`, vinitjeljnyj `naciju`,
    /// roditjeljnyj i otlozznyj `nacijy`, datjeljnyj i mjestnyj `naciji`,
    /// tvoritjeljnyj `nacijej`; dvojstvjennoje czislo `naciji` / `naciju` /
    /// `nacijama`; mnozzestvjennoje czislo `nacijy` / `nacijev` / `nacijam` /
    /// `nacijami` / `nacijah`.
    ///
    /// **`nacija` trjebujet toljko osnovu na glasnyj.** Slogi `ija`, `ijy`,
    /// `iji` prosto stojajut v slovi. Russkij jazyk davajet tomu klassu svoj
    /// obrazjec (`нация`, `нации`, `нацией`). Rusinskij jazyk jego nje davajet: to
    /// by bylo czetvjertoje sklonjenije dlja klassogo, kotoryj uzze sklonjajet
    /// pjervoje. Tot klass nje jest mal — zaimstvovanija na `-cija` i `-ija` iz
    /// §12.3 jesut mnogije i produktivnyje — i potomu on jest nazvan tu, a nje
    /// ostavljen dlja dogadki pri kazzdom zaimstvovaniji.
    ///
    /// **Mjagkoje sklonjenije toczno sootvjetstvujet tvjerdomu, jaczejka v
    /// jaczejku.** To jest provjerka dlja pravilogo §3.2, i ono ju
    /// prohodit:
    ///
    /// | | roditjeljnyj jed. cz. | datjeljnyj i mjestnyj jed. cz. | dvojstvjennoje czislo | imjenitjeljnyj mn. cz. |
    /// |---|---|---|---|---|
    /// | tvjerdoje `zzena` | `zzeny` | `zzeni` | `zzeni` | `zzeny` |
    /// | mjagkoje `zjemlja` | `zjemljy` | `zjemlji` | `zjemlji` | `zjemljy` |
    /// | mjagkoje `nacija` | `nacijy` | `naciji` | `naciji` | `nacijy` |
    ///
    /// Datjeljnyj i mjestnyj padjezz sovpadajetje, kak trjebujet zamjetka pod
    /// tablicoj `zzena`; roditjeljnyj stojajet otdjeljno ot jima; mnozzestvjennoje
    /// czislo stojajet vmjestje s roditjeljnym. To jest tot zze porjadok czetyrjeh
    /// jaczejkov v oboju rjadu, jako mjagkije okonczanija *jesut* tvjerdyje s
    /// `j`. Ni odinoj jaczejki nje jest bylo nudzzno vybiratj; kazzdaja vyhodit sama.
    ///
    /// Prjezzdje tje jaczejki jesut byli rjeszeny po odinoj, i odino sovpadjenije
    /// jest zaminjalo inoje. Datjeljnyj na `-ji` i mjestnyj na `-i` jestje lomala
    /// to sovpadjenije, kotoroje tot razdjel opravdyvajet. Okonczanije `-je` iz
    /// jatja poslje mjagkoj osnovy jest to popravilo, no togda `polje` jest
    /// poglotilo svoj mjestnyj padjezz i svoje dvojstvjennoje czislo, a
    /// smjagczennoje `-y` jest bylo pisano `-i` tu i `-ji` v §3.3, i ni odina
    /// zapisj nje jest byla oszibka sama po sjebje. Odin vyvod rjeszajet vsje
    /// tje voprosy razom, i to jest dovod za odin vyvod.
    ///
    /// **Tu rusinskij jazyk rashodit s russkim i idjet za
    /// starocjerkovnoslavjanskim.** Russkij jazyk imit `земле`, `коне`, `поле`
    /// tam, gdje rusinskij imit `zjemlji`, `konji`, `polji`.
    /// Starocjerkovnoslavjanskij imit `земли`, `кони`, `поли`: mjagkije osnovy
    /// jesut prinjali mjestnyj padjezz `-i` iz `jo`-osnovam, a nje jatj iz
    /// `o`-osnovam. Tak starjejszij jazyk stojajet na storoni rusinskogo, a §1
    /// prinimajet grammatiku iz starocjerkovnoslavjanska jazyka i zvuki iz russka.
    /// To jest grammatika.
    ///
    /// # Suszczestvitjeljnyje muzzskogo rodogo na `-a`
    ///
    /// `sluga'` (`servant`), `vojevoda'` (`commander`), `junosza'` (`youth`) —
    /// muzzskoj rod po smyslu i po soglasovaniju, no `-a` po formi. Oni jesut
    /// v vsjeh slavjanskih jazykah, i starocjerkovnoslavjanskij jazyk jih imit.
    ///
    /// Oni **imjat formy pjervogo sklonjenijego i soglasovanije muzzskogo
    /// rodogo**, i v tom razdjeljeniji jest vsja sutj:
    ///
    /// ```text
    /// moj sluga'         my servant        — masculine adjective (moj, not moja)
    /// vizzu slugu        I see the servant — declension I accusative -u, not the
    ///                                        masculine ablative
    /// o sluzi            about the servant — declension I locative, with the second
    ///                                        palatalization g -> z
    /// ```
    ///
    /// Forma sljedujet sklonjeniju; soglasovanije sljedujet rodu. Niczto inoje
    /// nje jest osobo: paradigma jest vjezdje paradigma slovogo `zzena`. Potomu
    /// `sluga'` davajet zvatjeljnyj `slugo`, datjeljnyj i mjestnyj `sluzi`,
    /// dvojstvjennoje czislo `sluzi` / `slugu` / `slugama`, mnozzestvjennoje
    /// czislo `slugi` / `slugov` / `slugam` / `slugami` / `slugah` i tvoritjeljnyj
    /// padjezz jedinstvjennogo czislogo `slugoj`.
    ///
    /// (`slugi`, a nje `slugy`: pjervoje pravilo §3.8 piszet `y` kak `i` poslje
    /// `k`, `g`, `h`, i `kniga` → `knigi` vysze jest to zze pravilo pri tom zze
    /// soglasnom.)
    ///
    /// To govorit znak `'` (§2.1): `-a` prjedskazyvajet zzenskij rod, i
    /// suszczestvitjeljnoje muzzskogo rodogo na `-a` jest toczno tot sluczaj,
    /// dlja kotorogo znak jest. Oduszevljennoje slovo imit oba znaka: `Sluga'`.
    ///
    /// # Staryje raznosklonjajemyje slova na `-mja` (§3.9)
    ///
    /// §3.9 ustranjajet raznosklonjajemyje osnovy (`vrjemja`/`vrjemjeni`,
    /// `imja`/`imjeni`, `djetja`). Potomu slova `vrjemja`, `imja`, `sjemja`,
    /// `znamja`, `pljemja`, `Djetja` sklonjajut sja tu kak pravilnoje mjagkoje
    /// pjervoje sklonjenije, toczno kak `zjemlja`: `vrjemja`, `vrjemjo`,
    /// `vrjemju`, `vrjemjy`, `vrjemji`, `vrjemjej`; `imja`, `imjy`, `imji`,
    /// `imjej`.
    pub const I = [
        //   singular        dual           plural
        nom: "a",            (Second "i"),  "y";
        voc: "o",            -,             -;
        acc: "u",            -,             -;
        gen: "y",            "u",           "ov";
        abl: "y",            -,             -;
        dat: (Second "i"),   "ama",         "am";
        ins: "oj",           "ama",         "ami";
        loc: (Second "i"),   "u",           "ah";
    ];

    /// §3.6 — trjetoje sklonjenije, nasljedovannoje praindojevropjejskoje
    /// sklonjenije `i`-osnovov. `noczj'`, `kostj'`.
    ///
    /// Tu nje jest pary tvjerdogo i mjagkogo rjadogo: okonczanija jesut sobstvjennyje, i
    /// [`soften`] jih nikogda nje trogajet. Imjenitjeljnoje `-i` mnozzestvjennogo
    /// czislogo jest svoj glasnyj `i`-osnovy, a nje jatj, potomu ono nje
    /// vyzyvajet palatalizacijy — a `-i` dvojstvjennogo czislogo ju vyzyvajet.
    ///
    /// # `noczj'` (`night`, osnova `nocz-`)
    ///
    /// | Padjezz | Jedinstvjennoje | Dvojstvjennoje | Mnozzestvjennoje |
    /// |---|---|---|---|
    /// | imjenitjeljnyj | `noczj` | `noczi` | `noczi` |
    /// | zvatjeljnyj | `noczi` | `noczi` | `noczi` |
    /// | vinitjeljnyj | `noczj` | `noczi` | `noczi` / `noczev` `¹` |
    /// | roditjeljnyj | `noczi` | `noczu` | `noczev` |
    /// | **otlozznyj** | `noczi` | `noczjma` | `noczam` |
    /// | datjeljnyj | `noczi` | `noczjma` | `noczam` |
    /// | tvoritjeljnyj | `noczjju` | `noczjma` | `noczami` |
    /// | mjestnyj | `noczi` | `noczu` | `noczah` |
    ///
    /// `¹` oduszevljennyje suszczestvitjeljnyje prinimajut tu formu v vinitjeljnom
    /// padjezzi (§3.7).
    ///
    /// Pjerjed glasnym `j` v okonczanijah jest **skoljzjaszczij zvuk**, potomu
    /// pravilo 2 iz §3.8 ubirajet jego poslje `cz`: mnozzestvjennoje czislo jest
    /// `noczev`, `noczam`, `noczami`, `noczah`, a nje `*noczjev`, a roditjeljnyj
    /// i mjestnyj dvojstvjennogo czislogo jest `noczu`. To jesut russkije `ночей`,
    /// `ночам`, `ночами`, `ночах`, i ni odino iz tjem slovom nje imit `ь`. Tam,
    /// gdje `j` nje stojit pjerjed glasnym, ono jest **mjagkij znak** (pravilo 3
    /// iz §3.8) i sja ostavajet: imjenitjeljnyj padjezz jest `noczj`,
    /// tvoritjeljnoje jedinstvjennogo czislogo jest `noczjju`, kosvjennaja forma
    /// dvojstvjennogo czislogo jest `noczjma`.
    ///
    /// Osnova, kotoraja nje jest sama palataljna, hranit vsje `j`: `kostj'`
    /// davajet `kostjev`, `kostjam`, `kostjami`, `kostjah`.
    ///
    /// To jest nasljedovannoje praindojevropjejskoje sklonjenije `i`-osnovov. V
    /// jedinstvjennom czisli mnogije jego formy sovpadajut (`-i` v roditjeljnom,
    /// otlozznom, datjeljnom i mjestnom padjezzi) — v rusinskom jazyci tak zze,
    /// kak v russkom, ukrainskom i starocjerkovnoslavjanskom. Tvoritjeljnoje
    /// `-jju` hranit mjagkij znak *i* prinimajet okonczanije, kak russkoje
    /// `ночью`.
    pub const III = [
        //   singular        dual           plural
        nom: "j",            (Second "i"),  "i";
        voc: "i",            -,             -;
        acc: -,              -,             -;
        gen: "i",            "ju",          "jev";
        abl: "i",            -,             -;
        dat: (Second "i"),   "jma",         "jam";
        ins: "jju",          "jma",         "jami";
        loc: (Second "i"),   "ju",          "jah";
    ];
}

/// Vozvraszczajet tablicu okonczanijev dlja naborogo.
fn table(set: Set) -> &'static crate::dsl::Paradigm {
    match set {
        Set::IiMasculine => &II_MASCULINE,
        Set::IiNeuter => &II_NEUTER,
        Set::I => &I,
        Set::Iii => &III,
    }
}

/// Okonczanije odinoj jaczejki, tvjerdoje ili mjagkoje.
///
/// Mjagkije zvatjeljnyje formy muzzskogo i zzenskogo rodogo iz §3.1 (`konju`,
/// `zjemljo`) i golaja osnova zaimstvovanijev srjednogo rodogo na `-i`, `-u`,
/// `-e` (`bare_nom`, §12.3: `taksi`, `kenguru`, `kafe`) v imjenitjeljnom i
/// zvatjeljnom padjezzi jedinstvjennogo czislogo jesut jaczejki, do kotoryh
/// [`soften`] nje dohodit. `None` znaczit, czto svjedjennyj padjezz jest popal
/// na jaczejku `-`. Tjest `paradigm_totality` dokazyvajet, czto togo nikogda
/// nje byvajet: zapasnoje znaczenije v vyzyvajuszczoj funkciji jest nazvano,
/// no ono nikogda nje jest nudzzno.
///
/// **Mjagkije zvatjeljnyje formy jesut nazvany, a nje vyvjedjeny, i to jest
/// topjerj vybor, a nje poczinka** (§3.5). Pravilo §3.2 by dalo `zjemlje` iz
/// tvjerda `-o` i `konje` iz tvjerda `-je`. Datjeljnyj i mjestnyj padjezz
/// topjerj imitje `-ji`, potomu tje formy by ni s czem nje sovpali.
/// Iskljuczenije jest sohranjeno radi svojej cjeny: `-jo` ostavljajet vidimym
/// tvjerdoje zvatjeljnoje `-o`, a `-je` by jego skrylo; `konju` jest prjamo
/// starocjerkovnoslavjanskoje `коню`. §3.1 davajet oba okonczaniji, i tak jest i daljsze.
///
/// To nudzzno skazatj, jako prjezznjaja priczina jest isczezla. Poka datjeljnyj
/// padjezz jest byl `zjemlje`, zvatjeljnyj na `-je` by s jim sovpal, i
/// katjegorija, kotoruju §3.1 vozvraszczajet, by isczezla. Togo davljenijego
/// uzze nje jest. Rusinskij jazyk hranit ta dva okonczaniji, jako ona jestje
/// dobrjejszaja, a nje potomu, czto inogo vyborogo nje jest.
fn ending(
    set: Set,
    soft: bool,
    bare_nom: bool,
    case: Case,
    number: Number,
) -> Option<(String, Palatal)> {
    let (hard, palatal) = table(set).cell(case, number)?;
    if bare_nom && number == Number::Singular && matches!(case, Case::Nominative | Case::Vocative) {
        return Some((String::new(), Palatal::None));
    }
    if !soft || set == Set::Iii {
        return Some((hard.to_string(), palatal));
    }
    if case == Case::Vocative && number == Number::Singular {
        let voc = match set {
            Set::IiMasculine => "ju",
            Set::I => "jo",
            // Neuter vocative equals the nominative, so it follows `soften` ("o" -> "je").
            Set::IiNeuter | Set::Iii => return Some((soften(hard), palatal)),
        };
        return Some((voc.to_string(), Palatal::None));
    }
    Some((soften(hard), palatal))
}

/// Imjennoje sklonjenije po rodu soglasovanijego.
///
/// §4.1: okonczanija kratkoj formy prilagatjeljnogo jesut okonczanija
/// suszczestvitjeljnogo, **toczno** — i s sovpadjenijem po oduszevljennosti,
/// kotoroje prinadljezzit imjennomu sklonjeniju, a nje suszczestvitjeljnym kak
/// czasti rjeczi. To jest tot vhod, i potomu `short_adjective` niczego nje
/// povtorjajet: ono *jest* ta tablica.
///
/// Osnovy prilagatjeljnyh jesut vsjegda tvjerdy — §1 ustranjajet mjagkije osnovy
/// prilagatjeljnyh — potomu paramjetrogo tvjerdosti tu nje jest.
pub(crate) fn nominal(
    gender: Gender,
    case: Case,
    number: Number,
    animacy: Animacy,
) -> Option<(&'static str, crate::spelling::Palatal)> {
    let set = match gender {
        Gender::Masculine => Set::IiMasculine,
        Gender::Neuter => Set::IiNeuter,
        Gender::Feminine => Set::I,
    };
    table(set).cell(resolve(set, case, number, animacy), number)
}

/// Czto citatnaja forma suszczestvitjeljnogo govorit o slovi (§3.2, §3.7). Vsje
/// czetyrje fakty sja czitajut iz napisanija; niczto nje jest hranjeno otdjeljno.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    /// Njeizmjennaja osnova malymi bukvami (§2.5); `?` dlja njeczitajemoj stroki.
    pub stem: String,
    /// Rod, po kotoromu sja s slovom soglasujut drugije slova.
    pub gender: Gender,
    /// Oduszevljenostj: boljszaja pjervaja bukva citatnoj formy (§3.7).
    pub animacy: Animacy,
    /// Nomjer sklonjenija: `1`, `2` ili `3` (§3.2).
    pub declension: u8,
}

/// Suszczestvitjeljnoje s svojimi slovarnymi faktami, tak czto pri vyzovi
/// nudzzna toljko grammatika.
///
/// Struktura hranit citatnuju formu i niczto inoje — zakon 3. Rod,
/// oduszevljennostj, sklonjenije, tvjerdostj i osnovu ona kazzdyj raz
/// vyczisljajet iz citatnoj formy, jako hranjenaja kopija jest polje, kotoroje
/// mozzet pjerjestatj sovpadatj s istocznikom.
///
/// ```
/// use ruthenian_core::{Noun, Case, Number};
///
/// let dom = Noun::new("dom");
/// assert_eq!(dom.form(Case::Genitive, Number::Singular), "domogo");
/// assert_eq!(dom.form(Case::Nominative, Number::Dual), "doma");
/// assert_eq!(dom.paradigm().len(), 24);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Noun {
    /// Citatnaja forma, kak ona jest dana: s znakom `'` i s boljszoj bukvoj,
    /// jesli ona jih imit. Inyh poljev struktura nje imit (zakon 3).
    lemma: String,
}

impl Noun {
    /// Prinimajet citatnuju formu.
    ///
    /// ```
    /// use ruthenian_core::Noun;
    /// assert_eq!(Noun::new("Drug").lemma(), "Drug");
    /// ```
    pub fn new(lemma: &str) -> Self {
        Self {
            lemma: lemma.to_string(),
        }
    }

    /// Citatnaja forma, kak ona jest dana, s cjelymi znakami i s boljszoj
    /// bukvoj.
    ///
    /// Oba fakta jestje morfologija (§2.1), potomu funkcija jih nje ubirajet:
    /// `Sluga'` jest oduszevljennoje suszczestvitjeljnoje muzzskogo rodogo
    /// pjervogo sklonjenijego, i vsje tri fakty stojajut v stroci.
    ///
    /// ```
    /// use ruthenian_core::Noun;
    /// assert_eq!(Noun::new("Sluga'").lemma(), "Sluga'");
    /// ```
    pub fn lemma(&self) -> &str {
        &self.lemma
    }

    /// To, czto dvizzok czitajet iz citatnoj formy: osnova, rod, oduszevljenostj
    /// i sklonjenije (§3.2, §3.7).
    ///
    /// Funkcija jest polna (zakon 4): dlja stroki, kotoraja nje jest citatnaja
    /// forma, osnova jest `?`, kak v [`Noun::form`], i ostaljnyje polja znaczenija
    /// nje imut.
    ///
    /// ```
    /// use ruthenian_core::{Gender, Noun};
    /// let r = Noun::new("czudoviszcze").reading();
    /// assert_eq!((r.stem.as_str(), r.gender, r.declension), ("czudoviszcz", Gender::Neuter, 2));
    /// assert_eq!(Noun::new("").reading().stem, "?");
    /// ```
    pub fn reading(&self) -> Reading {
        match Nominal::read(&self.lemma) {
            Some(n) => Reading {
                stem: n.stem,
                gender: n.gender,
                animacy: n.animacy,
                declension: match n.declension {
                    Declension::I => 1,
                    Declension::II => 2,
                    Declension::III => 3,
                },
            },
            None => Reading {
                stem: UNREADABLE.to_string(),
                gender: Gender::Masculine,
                animacy: Animacy::Inanimate,
                declension: 2,
            },
        }
    }

    /// Odina jaczejka. To jest tot zze putj kodogo, czto v [`noun`], jako to
    /// *jest* [`noun`].
    ///
    /// ```
    /// use ruthenian_core::{Noun, Case, Number};
    /// assert_eq!(Noun::new("zzena").form(Case::Vocative, Number::Singular), "zzeno");
    /// ```
    pub fn form(&self, case: Case, number: Number) -> String {
        noun(&self.lemma, case, number)
    }

    /// Kazzdaja jaczejka paradigmy: 8 padjezzov × 3 czisla, v porjadoci §3.1.
    ///
    /// Zakon 2 — funkcija vyzyvajet [`Noun::form`] i sama niczego nje
    /// vyczisljajet, potomu forma i paradigma vsjegda sovpadajetje. Sovpadjenije
    /// formov jest vidimo kak povtornyje formy, ono nje jest skryto propuskom: `doma`
    /// stojajet i kak otlozznyj padjezz jedinstvjennogo czislogo, i kak
    /// imjenitjeljnyj dvojstvjennogo. To jest nasljedovano iz
    /// starocjerkovnoslavjanska jazyka i nje jest oszibka.
    ///
    /// ```
    /// use ruthenian_core::{Noun, Case, Number};
    ///
    /// let dom = Noun::new("dom");
    /// let table = dom.paradigm();
    /// assert_eq!(table.len(), 24);
    /// assert!(table.contains(&(Case::Ablative, Number::Singular, "doma".to_string())));
    /// assert!(table.contains(&(Case::Nominative, Number::Dual, "doma".to_string())));
    /// ```
    pub fn paradigm(&self) -> Vec<(Case, Number, String)> {
        let mut out = Vec::with_capacity(24);
        for number in Number::ALL {
            for case in Case::ALL {
                out.push((case, number, self.form(case, number)));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hushing_soft_neuter_declines_like_polje_without_j() {
        use Case::*;
        use Number::*;

        let expected = [
            (Nominative, Singular, "czudoviszcze"),
            (Vocative, Singular, "czudoviszcze"),
            (Accusative, Singular, "czudoviszcze"),
            (Genitive, Singular, "czudoviszczego"),
            (Ablative, Singular, "czudoviszcza"),
            (Dative, Singular, "czudoviszczu"),
            (Instrumental, Singular, "czudoviszczem"),
            (Locative, Singular, "czudoviszczi"),
            (Nominative, Dual, "czudoviszczi"),
            (Genitive, Dual, "czudoviszczu"),
            (Dative, Dual, "czudoviszczema"),
            (Nominative, Plural, "czudoviszcza"),
            (Accusative, Plural, "czudoviszcza"),
            (Genitive, Plural, "czudoviszczev"),
            (Dative, Plural, "czudoviszczem"),
            (Instrumental, Plural, "czudoviszczami"),
            (Locative, Plural, "czudoviszczah"),
        ];
        for (c, n, want) in expected {
            assert_eq!(noun("czudoviszcze", c, n), want, "czudoviszcze {c:?}.{n:?}");
        }

        // Animate neuter keeps nominative in singular (§3.7: `vizzu czudoviszcze`)
        // and takes genitive in plural.
        assert_eq!(noun("Czudoviszcze", Accusative, Singular), "czudoviszcze");
        assert_eq!(noun("Czudoviszcze", Accusative, Plural), "czudoviszczev");

        // Other hushing consonants (`zz`, `cz`, `sz`).
        assert_eq!(noun("lozze", Genitive, Singular), "lozzego");
        assert_eq!(noun("lozze", Locative, Singular), "lozzi");
        assert_eq!(noun("pljetcze", Instrumental, Singular), "pljetczem");
        assert_eq!(noun("klisze", Genitive, Plural), "kliszev");
    }

    #[test]
    fn vowel_final_loans_decline_as_neuter_declension_ii() {
        use Case::*;
        use Number::*;

        let taksi = [
            (Nominative, Singular, "taksi"),
            (Vocative, Singular, "taksi"),
            (Accusative, Singular, "taksi"),
            (Genitive, Singular, "taksijego"),
            (Ablative, Singular, "taksija"),
            (Dative, Singular, "taksiju"),
            (Instrumental, Singular, "taksijem"),
            (Locative, Singular, "taksiji"),
            (Nominative, Dual, "taksiji"),
            (Genitive, Dual, "taksiju"),
            (Dative, Dual, "taksijema"),
            (Nominative, Plural, "taksija"),
            (Accusative, Plural, "taksija"),
            (Genitive, Plural, "taksijev"),
            (Dative, Plural, "taksijem"),
            (Instrumental, Plural, "taksijami"),
            (Locative, Plural, "taksijah"),
        ];
        for (c, n, want) in taksi {
            assert_eq!(noun("taksi", c, n), want, "taksi {c:?}.{n:?}");
        }

        // `-u` and bare `-e` loans follow the same rule (no double vowels like *kenguruu).
        assert_eq!(noun("kenguru", Nominative, Singular), "kenguru");
        assert_eq!(noun("kenguru", Genitive, Singular), "kengurujego");
        assert_eq!(noun("kenguru", Dative, Singular), "kenguruju");
        assert_eq!(noun("kenguru", Nominative, Plural), "kenguruja");
        assert_eq!(noun("kenguru", Genitive, Plural), "kengurujev");

        // Animate neuter loan keeps nominative in singular, genitive in plural.
        assert_eq!(noun("Kjenguru", Accusative, Singular), "kjenguru");
        assert_eq!(noun("Kjenguru", Accusative, Plural), "kjengurujev");

        assert_eq!(noun("kafe", Nominative, Singular), "kafe");
        assert_eq!(noun("kafe", Genitive, Singular), "kafejego");
        assert_eq!(noun("kafe", Locative, Singular), "kafeji");
        assert_eq!(noun("kafe", Nominative, Plural), "kafeja");

        // Contrast with `-je` vowel-stem neuter (`zdanije`) and `-o` loan (`mjetro`).
        assert_eq!(noun("zdanije", Nominative, Singular), "zdanije");
        assert_eq!(noun("zdanije", Genitive, Singular), "zdanijego");
        assert_eq!(noun("mjetro", Nominative, Singular), "mjetro");
        assert_eq!(noun("mjetro", Genitive, Singular), "mjetrogo");
        assert_eq!(noun("mjetro", Dative, Singular), "mjetru");
    }

    #[test]
    fn leveled_n_stems_decline_as_soft_declension_i() {
        use Case::*;
        use Number::*;

        assert_eq!(noun("vrjemja", Nominative, Singular), "vrjemja");
        assert_eq!(noun("vrjemja", Genitive, Singular), "vrjemjy");
        assert_eq!(noun("vrjemja", Locative, Singular), "vrjemji");
        assert_eq!(noun("vrjemja", Instrumental, Singular), "vrjemjej");
        assert_eq!(noun("vrjemja", Nominative, Plural), "vrjemjy");
        assert_eq!(noun("vrjemja", Genitive, Plural), "vrjemjev");

        assert_eq!(noun("imja", Nominative, Singular), "imja");
        assert_eq!(noun("imja", Genitive, Singular), "imjy");
        assert_eq!(noun("imja", Dative, Singular), "imji");
        assert_eq!(noun("imja", Instrumental, Singular), "imjej");
    }

    #[test]
    fn nominative_singular_preserves_every_citation_form() {
        for lemma in [
            "dom",
            "Drug",
            "konj",
            "nozz",
            "okno",
            "mjetro",
            "polje",
            "zdanije",
            "czudoviszcze",
            "Czudoviszcze",
            "lozze",
            "pljetcze",
            "taksi",
            "kenguru",
            "Kjenguru",
            "kafe",
            "mjenju",
            "zzena",
            "zjemlja",
            "nacija",
            "vrjemja",
            "imja",
            "Sluga'",
            "djadja'",
            "noczj'",
            "kostj'",
        ] {
            let expected = lemma.trim_end_matches('\'').to_lowercase();
            assert_eq!(
                noun(lemma, Case::Nominative, Number::Singular),
                expected,
                "{lemma} must round-trip in nominative singular"
            );
        }
    }
}
