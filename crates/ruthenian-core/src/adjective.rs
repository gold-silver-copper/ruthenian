//! Prilagatjeljnyje: dva sklonjeniji iz §4 i stjepjeni iz §4.3.
//!
//! **Dvje paradigmi, potomu dvje funkciji** (`DIRECTION.md`). Polnaja forma jest
//! oprjedjeljennaja i imjejet mjestoimjennoje sklonjenije; kratkaja forma jest
//! njeoprjedjeljennaja i imjejet imjennoje sklonjenije. To jestje dvje raznaja
//! tablici, a nje dvje jaczejci odinoj tablicy.
//!
//! Protivopostavljenije jest **oprjedjeljennostj**, jedinstvjennoje v rusinskom
//! jazyci: artikljego nje jest. Inacze, czem v russkom jazyci, kratkaja forma
//! stojajet nje toljko v skazujemom: `on jest dobr` (`he is good`) protiv
//! `on jest dobryj` (`he is the good one`).
//!
//! Funkcijy prinimajut **osnovu**, kotoraja jest i imjenitjeljnyj padjezz
//! muzzskogo rodogo kratkoj formy — `dobr`. To jest to zze soglaszenije, czto u
//! suszczestvitjeljnyh, gdje §2.5 djelajet citatnuju formu osnovoj.
//!
//! # Polnaja i kratkaja forma (§4)
//!
//! Rusinskij jazyk hranit **starocjerkovnoslavjanskoje protivopostavljenije
//! polnoj i kratkoj formy**. To jest rozliczije po oprjedjeljennosti,
//! jedinstvjennoje v jazyci. Artikljego nje jest.
//!
//! | | Forma | Znaczenije | Sklonjenije |
//! |---|---|---|---|
//! | **kratkaja** | `dobr muzz` | `a good man` — njeoprjedjeljennoje | kak **suszczestvitjeljnoje** |
//! | **polnaja** | `dobryj muzz` | `the good man` — oprjedjeljennoje | **mjestoimjennoje** |
//!
//! Polnaja forma *jest* kratkaja forma i anaforiczeskoje mjestoimjenije `j-`:
//! starocjerkovnoslavjanskoje `dobrъ` + `jь` → `dobrъjь`. Ottuda jest i
//! roditjeljnyj padjezz na `-ogo` (§3.1). Tak prilagatjeljnoje jest istocznik
//! novogo roditjeljnogo padjezzogo suszczestvitjeljnyh, i oba sklonjeniji jestje
//! topjerj vidimo odina sistema.
//!
//! Inacze, czem v russkom jazyci, kratkaja forma **nje** jest ograniczena
//! skazujemym. Ona jest njeoprjedjeljennoje prilagatjeljnoje i imjejet polnoje
//! sklonjenije: [`short_adjective`] davajet vsje padjezzi i vsje czisla.
//!
//! # Jeszcze nje v kodi
//!
//! Tot modulj strojit formy. On nje provjerjajet, gdje forma stojajet v
//! prjedlozzeniji. Potomu sljedujuszczije pravila iz §4 jesut tu toljko
//! opisana.
//!
//! ## Skazujemoje prinimajet obje formi, i rozliczije jest sohranjeno
//!
//! Protivopostavljenije jest oprjedjeljennostj, a nje mjesto v prjedlozzeniji.
//! Potomu obje formi jestje pravilni poslje svjazki, i ona znaczitje raznoje:
//!
//! ```text
//! on jest dobr        he is good            (indefinite predication)
//! on jest dobryj      he is the good one    (definite, identifying)
//! ```
//!
//! Starocjerkovnoslavjanskij jazyk stavit kratkuju formu v skazujemoje, a
//! russkij jazyk ograniczivajet ju skazujemym; no oba opisyvajetje pravilo
//! *mjestogo*. Rusinskij jazyk jest sdjelal rozliczije smyslovym. Zaprjet odinoj
//! formy v odinom mjesti by ubral rozliczije, kotoroje sistema uzze imjejet.
//! Skazujemoje jest prosto jeszcze odino mjesto, gdje jazyk vyrazzajet
//! oprjedjeljennostj.
//!
//! Svjazka sja soglasujet po rodu i czislu, kak obyczno. Prilagatjeljnoje v
//! skazujemom sja soglasujet s podljezzaszczim v **imjenitjeljnom** padjezzi v
//! oboju formu: tvoritjeljnogo padjezzogo v skazujemom nje jest (§10.2).
//!
//! ## Soglasovanije s suszczestvitjeljnym
//!
//! Prilagatjeljnoje sja soglasujet s glavnym slovom v padjezzi, czisli, rodi i
//! oduszevljennosti. Funkcijy togo moduljego prinimajut tje znaczenija ot
//! vyzyvajuszcza koda i jih nje provjerjajut: soglasovanije jest djelo inyh
//! moduljev.
//!
//! ## Upravljenije sravnitjeljnoj stjepjeni
//!
//! Sravnitjeljnaja stjepjenj upravljajet **otlozznym** padjezzom prjedmjetogo
//! sravnjenijego: `dobrjejszij brata` (`better than the brother`). To jest
//! nasljedovannyj otlozznyj padjezz sravnjenijego. Russkij jazyk tu imjejet
//! roditjeljnyj padjezz, a sanskrit imjejet sam otlozznyj. [`comparative`] strojit
//! toljko osnovu i padjezzogo sosjednogo slovogo nje provjerjajet.

use std::borrow::Cow;

use crate::fallback::UNREADABLE;
use crate::grammar::{Animacy, Case, Gender, Number};
use crate::spelling::{Palatal, join, palatalize};

/// Jest li to godnaja osnova prilagatjeljnogo?
///
/// Prilagatjeljnyje nje imjejut ni znakogo na konjeci slovogo, ni svojej boljszoj
/// bukvy oduszevljennosti. Oni sja soglasujut s glavnym suszczestvitjeljnym, i
/// oba fakta prihoditje ot jego. No osnova i tak jest slovo: ona imjejet toljko
/// bukvy alfavitogo iz §2.1 i imjejet glasnyj. Funkcija vozvraszczajet osnovu malymi
/// bukvami ili `None`.
fn stem(word: &str) -> Option<String> {
    let parsed = ruthenian_orthography::Ruthenian::parse(word).ok()?;
    let bare = parsed.word().to_lowercase();
    let ok = !bare.is_empty()
        && bare.chars().all(|c| c.is_ascii_alphabetic() || c == '\'')
        && bare.chars().any(|c| "aeiouy".contains(c));
    ok.then_some(bare)
}

/// **Kratkoje**, njeoprjedjeljennoje prilagatjeljnoje — imjennoje sklonjenije
/// (§4.1).
///
/// Jego okonczanija jesut **toczno** okonczanija suszczestvitjeljnogo, potomu
/// funkcija niczego nje povtorjajet. Ona vyzyvajet tu zze tablicu, czto i
/// `noun`, i s vinitjeljnym padjezzom oduszevljennyh, kotoryj prinadljezzit
/// imjennomu sklonjeniju, a nje suszczestvitjeljnym kak czasti rjeczi.
///
/// `dobr` (`good`):
///
/// | Padjezz | Muzz. rod, jed. cz. | Srjed. rod, jed. cz. | Zzen. rod, jed. cz. | Dvojstvjennoje | Mnozzestvjennoje |
/// |---|---|---|---|---|---|
/// | imjenitjeljnyj | `dobr` | `dobro` | `dobra` | `dobra` | `dobry` |
/// | zvatjeljnyj | `dobrje` | `dobro` | `dobro` | `dobra` | `dobry` |
/// | vinitjeljnyj | `dobr` / `dobra` `¹` | `dobro` | `dobru` | `dobra` | `dobry` / `dobrov` `¹` |
/// | roditjeljnyj | `dobrogo` | `dobrogo` | `dobry` | `dobru` | `dobrov` |
/// | **otlozznyj** | `dobra` | `dobra` | `dobry` | `dobroma` | `dobrom` |
/// | datjeljnyj | `dobru` | `dobru` | `dobri` | `dobroma` | `dobrom` |
/// | tvoritjeljnyj | `dobrom` | `dobrom` | `dobroj` | `dobroma` | `dobrami` |
/// | mjestnyj | `dobri` | `dobri` | `dobri` | `dobru` | `dobrah` |
///
/// `¹` oduszevljennoje (§3.7).
///
/// **Stolbjec dvojstvjennogo czislogo i stolbjec mnozzestvjennogo pokazyvajetje
/// muzzskoj rod.** Tablica davajet odin stolbjec tam, gdje sklonjenije trjebujet
/// tri stolbjecy, i ostaljnoje rjeszajet pravilo §4.1: okonczanija jesut
/// okonczanija suszczestvitjeljnogo. Potomu dvojstvjennoje czislo zzenskogo
/// rodogo jest `dobrama` protiv muzzskogo `dobroma` (`zzenama` iz §3.5 protiv
/// `domoma` iz §3.3), a imjenitjeljnyj padjezz mnozzestvjennogo czislogo
/// srjednogo rodogo jest `dobra` protiv `dobry`. Polnoje sklonjenije imjejet odino
/// dvojstvjennoje i odino mnozzestvjennoje czislo dlja vsjeh rodov, kak `toj`
/// (§5.4).
///
/// **Kratkaja forma takzze oznaczajet oduszevljennostj** (§4.2). Okonczanija
/// §4.1 jesut okonczanija suszczestvitjeljnogo, a vinitjeljnyj padjezz
/// oduszevljennyh jest sovpadjenije *imjennogo sklonjenijego*, a nje svojstvo
/// suszczestvitjeljnyh kak czasti rjeczi. Potomu vsje, czto imjejet imjennoje
/// sklonjenije, jego nasljedujet. `ruthenian_core::design` §2 zapisyvajet, czto
/// starocjerkovnoslavjanskoje kratkoje prilagatjeljnoje imjejet sklonjenije
/// suszczestvitjeljnogo, i to jest to zze utvjerzzdjenije.
///
/// ```text
/// vizzu dobr dom          I see the good house      (inanimate: acc = nom)
/// vizzu dobra druga       I see the good friend     (animate sg: acc = ABL)
/// vizzu dobrov drugov     I see the good friends    (animate pl: acc = gen)
/// ```
///
/// ```
/// use ruthenian_core::{short_adjective as short, Case, Number, Gender, Animacy};
/// use Animacy::Inanimate as In;
///
/// // §4.1, the masculine column
/// assert_eq!(short("dobr", Case::Nominative, Number::Singular, Gender::Masculine, In), "dobr");
/// assert_eq!(short("dobr", Case::Vocative, Number::Singular, Gender::Masculine, In), "dobrje");
/// assert_eq!(short("dobr", Case::Genitive, Number::Singular, Gender::Masculine, In), "dobrogo");
/// assert_eq!(short("dobr", Case::Locative, Number::Singular, Gender::Masculine, In), "dobri");
///
/// // the neuter and feminine columns
/// assert_eq!(short("dobr", Case::Nominative, Number::Singular, Gender::Neuter, In), "dobro");
/// assert_eq!(short("dobr", Case::Nominative, Number::Singular, Gender::Feminine, In), "dobra");
/// assert_eq!(short("dobr", Case::Instrumental, Number::Singular, Gender::Feminine, In), "dobroj");
///
/// // The short form marks animacy too (§4.2's note): acc = ablative in the
/// // singular, genitive in the plural.
/// let anim = Animacy::Animate;
/// assert_eq!(short("dobr", Case::Accusative, Number::Singular, Gender::Masculine, anim), "dobra");
/// assert_eq!(short("dobr", Case::Accusative, Number::Plural, Gender::Masculine, anim), "dobrov");
/// ```
pub fn short_adjective(
    word: &str,
    case: Case,
    number: Number,
    gender: Gender,
    animacy: Animacy,
) -> String {
    let Some(s) = stem(word) else {
        return UNREADABLE.to_string();
    };
    let Some((ending, palatal)) = crate::noun::nominal(gender, case, number, animacy) else {
        return crate::fallback::UNREADABLE.to_string();
    };
    let stem = palatalize(&s, palatal);
    let ending = soften_after_j(&stem, ending);
    join(&stem, &ending)
}

/// Mjagkoje sootvjetstvije okonczanijego poslje osnovy na `j` (§3.2):
/// `o` v naczali okonczanijego sja piszet `e` (`mojego`, `mojemu`, `mojej`,
/// `moje`, `czijego`, `czijej`), a ostaljnyje okonczanija sja ostavajut
/// bjez izmjenjenijego (`mojyj`, `mojym`, `mojaja`, `mojuju`).
fn soften_after_j<'a>(stem: &str, ending: &'a str) -> Cow<'a, str> {
    if stem.ends_with('j')
        && let Some(rest) = ending.strip_prefix('o')
    {
        return format!("e{rest}").into();
    }
    ending.into()
}

/// **Polnoje**, oprjedjeljennoje prilagatjeljnoje — mjestoimjennoje sklonjenije
/// (§4.2).
///
/// `dobryj`. Okonczanija sljedujut tipu mjestoimjenijego `toj`; czto to znaczit,
/// govorit [`LONG_ADJECTIVE`].
///
/// | Padjezz | Muzz. rod, jed. cz. | Srjed. rod, jed. cz. | Zzen. rod, jed. cz. | Dvojstvjennoje | Mnozzestvjennoje |
/// |---|---|---|---|---|---|
/// | imjenitjeljnyj | `dobryj` | `dobroje` | `dobraja` | `dobraja` | `dobryje` |
/// | vinitjeljnyj | `dobryj` / `dobra` `¹` | `dobroje` | `dobruju` | `dobraja` | `dobryje` / `dobryh` `¹` |
/// | roditjeljnyj | `dobrogo` | `dobrogo` | `dobroj` | `dobroju` | `dobryh` |
/// | **otlozznyj** | `dobra` | `dobra` | `dobroj` | `dobryma` | `dobrym` |
/// | datjeljnyj | `dobromu` | `dobromu` | `dobroj` | `dobryma` | `dobrym` |
/// | tvoritjeljnyj | `dobrym` | `dobrym` | `dobroj` | `dobryma` | `dobrymi` |
/// | mjestnyj | `dobrom` | `dobrom` | `dobroj` | `dobroju` | `dobryh` |
///
/// `¹` oduszevljennoje (§3.7).
///
/// Polnyje prilagatjeljnyje **nje imjejut zvatjeljnogo padjezzogo**: na jego
/// mjesti stojajet imjenitjeljnyj, kak v kazzdom izmjerjennom jazyci.
///
/// ```
/// use ruthenian_core::{adjective as long, Case, Number, Gender, Animacy};
/// use Animacy::Inanimate as In;
///
/// assert_eq!(long("dobr", Case::Nominative, Number::Singular, Gender::Masculine, In), "dobryj");
/// assert_eq!(long("dobr", Case::Nominative, Number::Singular, Gender::Neuter, In), "dobroje");
/// assert_eq!(long("dobr", Case::Nominative, Number::Singular, Gender::Feminine, In), "dobraja");
/// assert_eq!(long("dobr", Case::Dative, Number::Singular, Gender::Masculine, In), "dobromu");
/// assert_eq!(long("dobr", Case::Instrumental, Number::Singular, Gender::Masculine, In), "dobrym");
/// assert_eq!(long("dobr", Case::Nominative, Number::Plural, Gender::Masculine, In), "dobryje");
/// assert_eq!(long("dobr", Case::Genitive, Number::Plural, Gender::Masculine, In), "dobryh");
///
/// // The feminine singular is one form in five cells.
/// for case in [Case::Genitive, Case::Ablative, Case::Dative, Case::Instrumental, Case::Locative] {
///     assert_eq!(long("dobr", case, Number::Singular, Gender::Feminine, In), "dobroj");
/// }
///
/// // Long adjectives have no vocative: the nominative is used (§4.2).
/// assert_eq!(
///     long("dobr", Case::Vocative, Number::Singular, Gender::Masculine, In),
///     long("dobr", Case::Nominative, Number::Singular, Gender::Masculine, In)
/// );
/// ```
pub fn adjective(
    word: &str,
    case: Case,
    number: Number,
    gender: Gender,
    animacy: Animacy,
) -> String {
    let Some(s) = stem(word) else {
        return UNREADABLE.to_string();
    };
    let Some(ending) = pronominal(case, number, gender, animacy) else {
        return crate::fallback::UNREADABLE.to_string();
    };
    if ending == "yj" && matches!(s.as_str(), "jak" | "nijak" | "njejak") {
        return format!("{s}{ending}");
    }
    let ending = soften_after_j(&s, ending);
    join(&s, &ending)
}

crate::dsl::table! {
    /// Okonczanija iz §4.2 — rjad na padjezz, pjatj stolbjecov soglasovanijego.
    ///
    /// Mjestoimjennoje sklonjenije **nje** imjejet palatalizacijy: kazzdoje
    /// okonczanije imjejet v naczali glasnyj, kotoryj nje jest `-i` iz jatja,
    /// potomu pravila 4 i 5 iz §3.8 tu nje imjejetje mjestogo. Rod jest rozliczije
    /// toljko jedinstvjennogo czislogo: §4.2 i §5.4 oba davajetje odin stolbjec
    /// dvojstvjennogo czislogo i odin stolbjec mnozzestvjennogo.
    ///
    /// Kosvjennyje padjezzi zzenskogo rodogo jedinstvjennogo czislogo imjejut
    /// odinu formu, `-oj`, v pjati padjezzah. Roditjeljnyj i mjestnyj padjezz
    /// dvojstvjennogo czislogo imjejetje `-oju`, a nje imjennoje `-u`: kazzdoje
    /// okonczanije na `o-` sovpadajet s okonczanijem mjestoimjenijego `toj`, i to
    /// jest byla jedinstvjennaja jaczejka, gdje ta dvje tablici nje jestje
    /// sovpadala. Tam jest stojalo imjennoje dvojstvjennoje `domu`, prinjatoje
    /// po oszibci, poka korpus toj oszibki nje jest pokazal.
    ///
    /// **«Okonczanija mjestoimjenijego `toj`» znaczit *tip* sklonjenijego, a nje
    /// tje zze okonczanija.** 12 iz 17 rozlicznyh okonczanijev jesut inyje, jako
    /// polnoje prilagatjeljnoje jest stjanutaja forma «kratkaja forma + `jь`»:
    /// `dobryj` protiv `toj`, `dobryje` protiv `tje`, `dobrym` protiv `tjem`.
    /// Sovpadajut pjatj okonczanijev: roditjeljnoje `-ogo`, datjeljnoje `-omu`,
    /// mjestnoje `-om`, kosvjennoje zzenskoje `-oj` i dvojstvjennoje `-oju`.
    ///
    /// **Gdje polnoje i kratkoje sklonjenije sovpadajetje.** V dvojstvjennom i v
    /// mnozzestvjennom czisli ona nikogda nje sovpadajetje. V jedinstvjennom
    /// czisli ona sovpadajetje v czetyrjeh mjestah:
    ///
    /// - roditjeljnyj padjezz muzzskogo i srjednogo rodogo (`dobrogo` — po §3.1
    ///   imjennoje sklonjenije jest vzjalo `-ogo` iz mjestoimjennogo);
    /// - otlozznyj padjezz muzzskogo i srjednogo rodogo (`dobra` — oba rjady
    ///   imjejut `-a`);
    /// - vinitjeljnyj padjezz oduszevljennyh muzzskogo rodogo (`dobra` — po §3.7
    ///   oba padjezza stojajetje v otlozznom);
    /// - tvoritjeljnyj padjezz zzenskogo rodogo (`dobroj` — okonczanije `-oj`
    ///   pjervogo sklonjenijego sovpadajet s kosvjennym `-oj` polnoj formy).
    ///
    /// V vsjeh ostaljnyh jaczejkah — v imjenitjeljnom, zvatjeljnom, datjeljnom,
    /// mjestnom, v tvoritjeljnom muzzskogo i srjednogo rodogo, v roditjeljnom i
    /// otlozznom zzenskogo rodogo i v cjelom dvojstvjennom i mnozzestvjennom czisli
    /// — dvje formi jesut rozliczny.
    pub const LONG_ADJECTIVE: [Case; 5] = [
        //                     m sg    n sg    f sg    dual    plural
        Case::Nominative   =>  "yj",   "oje",  "aja",  "aja",  "yje";
        Case::Accusative   =>  -,      -,      "uju",  -,      -;
        Case::Genitive     =>  "ogo",  "ogo",  "oj",   "oju",  "yh";
        Case::Ablative     =>  "a",    "a",    "oj",   -,      -;
        Case::Dative       =>  "omu",  "omu",  "oj",   "yma",  "ym";
        Case::Instrumental =>  "ym",   "ym",   "oj",   "yma",  "ymi";
        Case::Locative     =>  "om",   "om",   "oj",   "oju",  "yh";
    ];
}

/// Svodit sovpadjenija iz §4.2 i potom nahodit jaczejku.
///
/// Polnoje prilagatjeljnoje nje imjejet zvatjeljnogo padjezzogo (stojajet
/// imjenitjeljnyj). Otlozznyj padjezz imjejet svoju formu toljko v jedinstvjennom
/// czisli. Vinitjeljnyj padjezz jest po §3.7: svoja forma toljko v zzenskom
/// rodi jedinstvjennogo czislogo (`-uju`), inacze imjenitjeljnyj, otlozznyj ili
/// roditjeljnyj po czislu i oduszevljennosti. Zamjetka §4.2: v vinitjeljnom
/// padjezzi oduszevljennyh muzzskogo rodogo jedinstvjennogo czislogo polnaja i
/// kratkaja forma sovpadajetje (`dobra`), rjadom s roditjeljnym (`dobrogo`),
/// otlozznym (`dobra`) i tvoritjeljnym zzenskogo rodogo (`dobroj`)
/// jedinstvjennogo czislogo.
///
/// # Obje formi oznaczajetje oduszevljennostj, i obje sja soglasujetje s suszczestvitjeljnym
///
/// Prilagatjeljnoje sja soglasujet s glavnym slovom v padjezzi. Tam, gdje §3.7
/// stavit oduszevljennoje suszczestvitjeljnoje v **otlozznyj** padjezz v
/// jedinstvjennom czisli i v **roditjeljnyj** v mnozzestvjennom, tuda idjet i
/// prilagatjeljnoje — v ljuboj formi:
///
/// ```text
/// vizzu dobr dom          I see the good house      (inanimate: acc = nom)
/// vizzu dobra druga       I see the good friend     (animate sg: acc = ABL)
/// vizzu dobrov drugov     I see the good friends    (animate pl: acc = gen)
/// ```
///
/// Iz tablicam vyhoditje dva sljedstviji. Pjervoje — kratkaja forma takzze
/// oznaczajet oduszevljennostj; to govorit [`short_adjective`]. Vtoroje jest tu.
///
/// **Dvje formi sovpadajetje v vinitjeljnom padjezzi jedinstvjennogo czislogo
/// oduszevljennyh**: obje davajetje `dobra`, jako ona uzze sovpadajetje v
/// otlozznom. Potomu `vizzu dobra druga` jest pravilno i s oprjedjeljennym, i s
/// njeoprjedjeljennym prilagatjeljnym. Rozliczije po oprjedjeljennosti jest
/// snjato v tjeh jaczejkah jedinstvjennogo czislogo, gdje dvje paradigmi
/// sovpadajetje (`dobrogo`, `dobra`, `dobroj`). Tak djelajet vsjakaja sistema
/// padjezzov, i to nje jest oszibka.
fn pronominal(
    case: Case,
    number: Number,
    gender: Gender,
    animacy: Animacy,
) -> Option<&'static str> {
    use Case::*;
    use Number::*;

    let column = match (number, gender) {
        (Singular, Gender::Masculine) => 0,
        (Singular, Gender::Neuter) => 1,
        (Singular, Gender::Feminine) => 2,
        (Dual, _) => 3,
        (Plural, _) => 4,
    };
    let case = match case {
        Vocative => Nominative,
        Ablative if number != Singular => Dative,
        Accusative => match (number, gender, animacy) {
            (Singular, Gender::Feminine, _) => Accusative,
            // The neuter never takes the singular oblique accusative: it must
            // agree with a noun whose accusative is the nominative (§3.7).
            (Singular, Gender::Neuter, _) => Nominative,
            (Dual, _, _) => Nominative,
            (Singular, Gender::Masculine, Animacy::Animate) => Ablative,
            (Plural, _, Animacy::Animate) => Genitive,
            _ => Nominative,
        },
        c => c,
    };
    crate::dsl::lookup(LONG_ADJECTIVE, case, column).map(|(e, _)| e)
}

/// Osnova sravnitjeljnoj stjepjeni (§4.3): `-jejsz-`, s **pjervoj**
/// palatalizacijej.
///
/// Stjepjeni jesut pravilnyje, bjez suppljetivnyh formov:
///
/// | Stjepjenj | Obrazovanije | Primjer |
/// |---|---|---|
/// | polozzitjeljnaja | — | `dobr` / `dobryj` |
/// | sravnitjeljnaja | `-jejsz-` | `dobrjejszij` |
/// | prjevoshodnaja | `naj-` + sravnitjeljnaja | `najdobrjejszij` |
///
/// To jest slovoobrazovanije, a nje jaczejka. Potomu otvjet jest osnova, kotoruju
/// sklonjajetje [`adjective`] i [`short_adjective`], kak ljubuju inuju. Tak
/// sravnitjeljnaja i prjevoshodnaja stjepjenj imjejetje i polnuju, i kratkuju
/// formu. Polnaja forma jest `dobrjejszij`, a nje `*dobrjejszyj`, jako pjervoje
/// pravilo §3.8 piszet `y` kak `i` poslje `sz`.
///
/// **Poslje osnovy na `k`, `g`, `h`, `c` i na szipjaszczij suffiks tjerjajet
/// svoj `j`.** Osnovy na `k`, `g`, `h`, `c` prinimajut pjervuju palatalizaciju
/// (`cz`, `zz`, `sz`, `cz`), a poslje kazzdogo iz czetyrjeh szipjaszczih
/// soglasnyh (`zz`, `sz`, `cz`, `szcz`) pravilo 2 iz §3.8 ubirajet `j`
/// suffiksogo `-jejsz-`: `dorog` → `dorozz` → `dorozzejsz` (a nje
/// `*dorozzjejsz`), `vjelik` → `vjeliczejsz`, `tih` → `tiszejsz`, `horosz` →
/// `horoszejsz`.
///
/// ```text
/// dobr   → dobrjejsz     dobrjejszij      (rule 1: y is written i after sz)
/// dorog  → dorozzejsz    dorozzejszij     (first palatalization, then rule 2)
/// tih    → tiszejsz      tiszejszij
/// vjelik → vjeliczejsz   vjeliczejszij
/// horosz → horoszejsz    horoszejszij     (rule 2 directly)
/// ```
///
/// ```
/// use ruthenian_core::{comparative, adjective, short_adjective};
/// use ruthenian_core::{Case, Number, Gender, Animacy::Inanimate};
///
/// assert_eq!(comparative("dobr"), "dobrjejsz");
/// // The first palatalization: a velar stem changes before the front vowel, and
/// // the suffix then loses its glide, because `zz` is hard (§3.8 rule 2).
/// assert_eq!(comparative("dorog"), "dorozzejsz");
/// assert_eq!(comparative("tih"), "tiszejsz");
///
/// // And it declines as an ordinary adjective.
/// let c = comparative("dobr");
/// assert_eq!(
///     adjective(&c, Case::Nominative, Number::Singular, Gender::Masculine, Inanimate),
///     "dobrjejszij"
/// );
/// assert_eq!(
///     short_adjective(&c, Case::Nominative, Number::Singular, Gender::Masculine, Inanimate),
///     "dobrjejsz"
/// );
/// ```
pub fn comparative(word: &str) -> String {
    let Some(s) = stem(word) else {
        return UNREADABLE.to_string();
    };
    join(&palatalize(&s, Palatal::First), "jejsz")
}

/// Osnova prjevoshodnoj stjepjeni (§4.3): pristavka `naj-` i sravnitjeljnaja
/// stjepjenj.
///
/// `naj-` sljedujet starocjerkovnoslavjanskomu, ukrainskomu, bjelorusskomu,
/// poljskomu i mjezzduslavjanskomu jazyku protiv russkogo analiticzeskogo
/// `самый`.
///
/// ```
/// use ruthenian_core::superlative;
/// assert_eq!(superlative("dobr"), "najdobrjejsz");
/// assert_eq!(superlative("dorog"), "najdorozzejsz");
/// ```
pub fn superlative(word: &str) -> String {
    let c = comparative(word);
    if c == UNREADABLE {
        return c;
    }
    format!("naj{c}")
}

/// Osnova prilagatjeljnogo s svojimi slovarnymi faktami.
///
/// Struktura hranit osnovu i niczto inoje — zakon 3.
///
/// ```
/// use ruthenian_core::{Adjective, Case, Number, Gender, Animacy::Inanimate};
///
/// let dobr = Adjective::new("dobr");
/// assert_eq!(dobr.long(Case::Genitive, Number::Singular, Gender::Masculine, Inanimate), "dobrogo");
/// assert_eq!(dobr.short(Case::Nominative, Number::Singular, Gender::Feminine, Inanimate), "dobra");
/// assert_eq!(dobr.long_paradigm(Inanimate).len(), 72);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adjective {
    /// Osnova, kak ona jest dana: imjenitjeljnyj padjezz muzzskogo rodogo
    /// kratkoj formy.
    stem: String,
}

impl Adjective {
    /// Prinimajet osnovu — imjenitjeljnyj padjezz muzzskogo rodogo kratkoj
    /// formy, `dobr`.
    ///
    /// ```
    /// use ruthenian_core::Adjective;
    /// assert_eq!(Adjective::new("dobr").stem(), "dobr");
    /// ```
    pub fn new(stem: &str) -> Self {
        Self {
            stem: stem.to_string(),
        }
    }

    /// Osnova, kak ona jest dana.
    ///
    /// ```
    /// use ruthenian_core::Adjective;
    /// assert_eq!(Adjective::new("dorog").stem(), "dorog");
    /// ```
    pub fn stem(&self) -> &str {
        &self.stem
    }

    /// Odina jaczejka polnogo, oprjedjeljennogo sklonjenijego.
    ///
    /// ```
    /// use ruthenian_core::{Adjective, Case, Number, Gender, Animacy::Inanimate};
    /// let a = Adjective::new("dobr");
    /// assert_eq!(a.long(Case::Locative, Number::Singular, Gender::Masculine, Inanimate), "dobrom");
    /// ```
    pub fn long(&self, case: Case, number: Number, gender: Gender, animacy: Animacy) -> String {
        adjective(&self.stem, case, number, gender, animacy)
    }

    /// Odina jaczejka kratkogo, njeoprjedjeljennogo sklonjenijego.
    ///
    /// ```
    /// use ruthenian_core::{Adjective, Case, Number, Gender, Animacy::Inanimate};
    /// let a = Adjective::new("dobr");
    /// assert_eq!(a.short(Case::Locative, Number::Singular, Gender::Masculine, Inanimate), "dobri");
    /// ```
    pub fn short(&self, case: Case, number: Number, gender: Gender, animacy: Animacy) -> String {
        short_adjective(&self.stem, case, number, gender, animacy)
    }

    /// Kazzdaja jaczejka polnogo sklonjenijego: 8 padjezzov × 3 czisla × 3 rody.
    ///
    /// Zakon 2 — funkcija vyzyvajet [`Adjective::long`] i sama niczego nje
    /// vyczisljajet.
    ///
    /// ```
    /// use ruthenian_core::{Adjective, Animacy::Inanimate};
    /// assert_eq!(Adjective::new("dobr").long_paradigm(Inanimate).len(), 72);
    /// ```
    pub fn long_paradigm(&self, animacy: Animacy) -> Vec<(Case, Number, Gender, String)> {
        self.walk(animacy, true)
    }

    /// Kazzdaja jaczejka kratkogo sklonjenijego: 8 padjezzov × 3 czisla × 3 rody.
    ///
    /// ```
    /// use ruthenian_core::{Adjective, Animacy::Inanimate};
    /// assert_eq!(Adjective::new("dobr").short_paradigm(Inanimate).len(), 72);
    /// ```
    pub fn short_paradigm(&self, animacy: Animacy) -> Vec<(Case, Number, Gender, String)> {
        self.walk(animacy, false)
    }

    /// Prohodit 72 jaczejci odinoj paradigmy: rod, potom czislo, potom
    /// padjezz.
    ///
    /// `long` vybirajet polnoje ili kratkoje sklonjenije. Oba spiska strojit
    /// odina funkcija, potomu porjadok jaczejkov v jeju jest vsjegda tot zze.
    fn walk(&self, animacy: Animacy, long: bool) -> Vec<(Case, Number, Gender, String)> {
        let mut out = Vec::with_capacity(72);
        for gender in Gender::ALL {
            for number in Number::ALL {
                for case in Case::ALL {
                    let form = match long {
                        true => self.long(case, number, gender, animacy),
                        false => self.short(case, number, gender, animacy),
                    };
                    out.push((case, number, gender, form));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_and_short_coincide_in_exact_documented_singular_cells() {
        use Animacy::*;
        use Case::*;
        use Gender::*;
        use Number::*;

        for s in [
            "dobr", "dorog", "tih", "vjelik", "horosz", "moj", "czij", "nasz", "jak",
        ] {
            for number in Number::ALL {
                for gender in Gender::ALL {
                    for animacy in Animacy::ALL {
                        for case in Case::ALL {
                            let long = adjective(s, case, number, gender, animacy);
                            let short = short_adjective(s, case, number, gender, animacy);
                            let should_coincide = number == Singular
                                && matches!(
                                    (case, gender, animacy),
                                    (Genitive | Ablative, Masculine | Neuter, _)
                                        | (Accusative, Masculine, Animate)
                                        | (Instrumental, Feminine, _)
                                );
                            assert_eq!(
                                long == short,
                                should_coincide,
                                "{s} {case:?}.{number:?}.{gender:?}.{animacy:?}: long={long:?} short={short:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn comparative_of_velar_c_and_hushing_stems() {
        assert_eq!(comparative("dobr"), "dobrjejsz");
        assert_eq!(comparative("dorog"), "dorozzejsz");
        assert_eq!(comparative("tih"), "tiszejsz");
        assert_eq!(comparative("vjelik"), "vjeliczejsz");
        assert_eq!(comparative("kuc"), "kuczejsz");
        assert_eq!(comparative("horosz"), "horoszejsz");
        assert_eq!(comparative("svjezz"), "svjezzejsz");
        assert_eq!(comparative("gorjacz"), "gorjaczejsz");
        assert_eq!(comparative("obszcz"), "obszczejsz");

        assert_eq!(superlative("dorog"), "najdorozzejsz");
        assert_eq!(
            adjective(
                &comparative("dorog"),
                Case::Nominative,
                Number::Singular,
                Gender::Masculine,
                Animacy::Inanimate
            ),
            "dorozzejszij"
        );
        assert_eq!(
            short_adjective(
                &comparative("dorog"),
                Case::Vocative,
                Number::Singular,
                Gender::Masculine,
                Animacy::Inanimate
            ),
            "dorozzejsze"
        );
    }
}
