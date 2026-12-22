//! Mjestoimjenija: licznyj rjad (§5.1), klitiki (§5.1a), vozvratnoje mjestoimjenije
//! (§5.2), pritjazzatjeljnyje (§5.3), ukazatjeljnyje (§5.4), voprositjeljnyje i
//! otnositjeljnoje (§5.5).
//!
//! Mjestoimjenija sja sklonjajut **po mjestoimjennomu sklonjeniju**. Polnoje
//! prilagatjeljnoje jest vzjalo sje sklonjenije ot mjestoimjenija (§4.2). Kazzdoje
//! mjestoimjenije imjejet formy dvojstvjennogo czislogo.
//!
//! **Mjestoimjenije nje imjejet nazvanijego.** Priznaki, po kotorym ono sja soglasujet,
//! opisyvajut jega cjelikom. Potomu pjerjeczisljenijego `Pronoun` v kodi nje jest;
//! smotri `DIRECTION.md`, `A pronoun has no name`. Sootvjetstvije jest tocznoje:
//! kazzdoje mjestoimjenije §5.1 jest odina jaczejka tablicy lico × czislo × rod, i
//! kazzdaja jaczejka jest mjestoimjenije.
//!
//! | | jedinstvjennoje | dvojstvjennoje | mnozzestvjennoje |
//! |---|---|---|---|
//! | **1 lico** | `ja` | `vje` | `my` |
//! | **2 lico** | `ty` | `va` | `vy` |
//! | **3 lico** | `on` / `ono` / `ona` po rodu | `ona` | `oni` |
//!
//! **Rod niczego nje mjenjajet kromje trjetjego licogo jedinstvjennogo czislogo.**
//! Sje jest svojstvo jazykogo, a nje njedostatok: pjervoje i vtoroje lico nje
//! imjejetje rodogo, i trjetjeje lico v dvojstvjennom i mnozzestvjennom czisli (§5.1)
//! takzze jego nje imjejet.
//!
//! # Bjez pristavki `n-` po prjedlogi
//!
//! **Pristavki `n-` po prjedlogi nje jest** (§5.1). Mjestoimjenije po prjedlogi jest
//! prostaja forma: `u jego`, a nje `*u njego`.
//!
//! ```text
//! u jego        at his          (not *u njego)
//! s jim         with him        (not *s njim)
//! k jej         to her          (not *k njej)
//! o jih         about them      (not *o njih)
//! ```
//!
//! Kazzdyj slavjanskij jazyk imjejet sju pristavku: starocjerkovnoslavjanskoje
//! `u njego`, russkoje `у него`, i takzze ukrainskij, bjelorusskij, poljskij i
//! mjezzduslavjanskij jazyk. Potomu otkaz ot jeje jest jedinstvjennoje zdjesj
//! uporjadoczenije bjez slavjanskogo obrazjecogo. No ono imjejet gluboczejszij
//! obrazjec.
//!
//! `n-` nje jest unasljedovano. Sje jest **pjerjerazlozzenije**: prjedlogi `vъn`,
//! `sъn`, `kъn` jesut njekogda imjeli nosovoj soglasnyj na konjeci. Kogda sjej
//! soglasnyj jest propal, govorjaszczije jesut ponjali granicu slovov njevjerno, i
//! `vъn jego` jest stalo `vъ njego`. Potomu pristavka jest sluczajnostj samih
//! slavjanskih jazykov. Praindojevropjejskij jazyk i sanskrit, ot kotoryma sjej
//! jazyk jest vzjal otlozznyj padjezz i dvojstvjennoje czislo, niczego podobnogo
//! nje imjejetje.
//!
//! Ustranjenije pristavki jest konsjervativno v tom samom smysli, kak
//! vosstanovljenije otlozznogo padjezzogo i dvojstvjennogo czislogo: ono
//! vozvraszczajet mjestoimjeniju formu, kotoruju ono jest imjelo do izmjenjenija,
//! kotoroje jesut sdjelali toljko slavjanskije jazyki. Ono takzze ustranjajet
//! allomorf i niczego nje stoit: formy s `nj-` nikogda nje jesut rozliczali
//! smyslogo, oni jesut zavisjeli toljko ot mjesta v prjedlozzeniji.
//!
//! # Jeszcze nje v kodi
//!
//! **Objazatjeljnostj `svoj` (§5.3).** Vozvratnoje pritjazzatjeljnoje jest
//! objazatjeljno, kogda vladjeljec jest podljezzaszczeje:
//! `on czitajet svoju knigu` (`he reads his own book`) protiv
//! `on czitajet jego knigu` (`he reads someone else's`). Sje jest sintaksis;
//! funkcijy [`reflexive_possessive`] i [`short_reflexive_possessive`] strojat
//! toljko formy.
//!
//! **Otricatjeljnyje i njeoprjedjeljennyje mjestoimjenija (§5.6).** Oni sja strojat
//! pristavkoj ot voprositjeljnym mjestoimjenijem, cjelikom praviljno, bjez
//! suppljetivizmogo:
//!
//! | pristavka | smysl | primjer |
//! |---|---|---|
//! | `ni-` | otricanije | `nikto`, `niczto`, `niczij`, `nijakyj` |
//! | `nje-` | njeoprjedjeljennoje, no izvjestnoje (`a certain`) | `njekto`, `njeczto`, `njejakyj` |
//! | `-libo` | njeoprjedjeljennoje, ljuboje (`any`) | `kto-libo`, `czto-libo` |
//! | `vjesj-` | obszczeje | `vsjakij` (`every`) |
//!
//! Otricatjeljnyje mjestoimjenija trjebujut **dvojnogo otricanijego**:
//! `nikto nje czitajet` (`nobody reads`). Otricatjeljnaja czastica sja ostavajet pri glagoli.
//! Sje pravilo jest obszczeslavjanskoje i objazatjeljnoje.
//!
//! Kogda mjezzdu pristavkoj i mjestoimjenijem jest prjedlog, pristavka sja
//! otdjeljajet, jak v starocjerkovnoslavjanskom i v russkom jazyci: `ni u kogo`
//! (`at nobody's`). Funkcijy [`who`], [`what`], [`whose`] i [`what_kind`]
//! pokazyvajut toljko prostoje slozzenije pristavkoj (`nikogo`, `niczijego`,
//! `nijakyj`).
//!
//! **Mjesto klitikov (§5.1a).** Pravila o vtorom mjesti i o porjadoci klitikov
//! jesut opisana pri [`clitic_pronoun`]. Oni jesut sintaksis, i sjej modulj jih nje
//! provjerjajet.

use crate::grammar::{Animacy, Case, Gender, Number, Person};

/// Licznoje mjestoimjenije, polnyj rjad (§5.1).
///
/// | | 1 jed. | 2 jed. | **1 dv.** | **2 dv.** | 1 mn. | 2 mn. |
/// |---|---|---|---|---|---|---|
/// | imjenitjeljnyj | `ja` | `ty` | `vje` | `va` | `my` | `vy` |
/// | vinitjeljnyj | `mjenja` | `tjebja` | `na` | `va` | `nas` | `vas` |
/// | roditjeljnyj | `mjenjego` | `tjebjego` | `naju` | `vaju` | `nas` | `vas` |
/// | **otlozznyj** | `mjenja` | `tjebja` | = dat. | = dat. | = dat. | = dat. |
/// | datjeljnyj | `mnje` | `tjebje` | `nama` | `vama` | `nam` | `vam` |
/// | tvoritjeljnyj | `mnoj` | `toboj` | `nama` | `vama` | `nami` | `vami` |
/// | mjestnyj | `mnje` | `tjebje` | `naju` | `vaju` | `nas` | `vas` |
///
/// `vje` (`we two`) i `va` (`you two`) jestje starocjerkovnoslavjanskaja formi
/// dvojstvjennogo czislogo, vosstanovljeni.
///
/// Trjetjeje lico:
///
/// | | muzz. jed. | srjedn. jed. | zzen. jed. | dvojstvjennoje | mnozzestvjennoje |
/// |---|---|---|---|---|---|
/// | imjenitjeljnyj | `on` | `ono` | `ona` | `ona` | `oni` |
/// | vinitjeljnyj | `jega` | `jega` | `ju` | `ja` | `jih` |
/// | roditjeljnyj | `jego` | `jego` | `jeje` | `jeju` | `jih` |
/// | **otlozznyj** | `jega` | `jega` | `jeje` | = dat. | = dat. |
/// | datjeljnyj | `jemu` | `jemu` | `jej` | `jima` | `jim` |
/// | tvoritjeljnyj | `jim` | `jim` | `jeju` | `jima` | `jimi` |
/// | mjestnyj | `jem` | `jem` | `jej` | `jeju` | `jih` |
///
/// Trjetjeje lico imjejet rod toljko v jedinstvjennom czisli. Dlja pjervogo i vtorogo
/// licogo rod niczego nje mjenjajet. Pristavki `n-` po prjedlogi nje jest:
/// `u jego`, `s jim`, `k jej`, `o jih`.
///
/// Tablica §5.1 nje imjejet zvatjeljnogo padjezzogo: vmjesto jego funkcija
/// vozvraszczajet imjenitjeljnyj (§3.1). Otlozznyj padjezz jest otdjeljnaja forma
/// toljko v jedinstvjennom czisli (§3.1). V dvojstvjennom i mnozzestvjennom czisli
/// on sovpadajet s datjeljnym.
///
/// ```
/// use ruthenian_core::{pronoun, Case, Gender, Number, Person};
/// use Gender::Masculine as M;
///
/// assert_eq!(pronoun(Person::First, Number::Singular, M, Case::Nominative), "ja");
/// assert_eq!(pronoun(Person::First, Number::Singular, M, Case::Genitive), "mjenjego");
/// assert_eq!(pronoun(Person::First, Number::Singular, M, Case::Ablative), "mjenja");
/// assert_eq!(pronoun(Person::First, Number::Singular, M, Case::Instrumental), "mnoj");
///
/// // The restored OCS duals.
/// assert_eq!(pronoun(Person::First, Number::Dual, M, Case::Nominative), "vje");
/// assert_eq!(pronoun(Person::Second, Number::Dual, M, Case::Nominative), "va");
///
/// // The third person inflects for gender in the singular only.
/// assert_eq!(pronoun(Person::Third, Number::Singular, M, Case::Nominative), "on");
/// assert_eq!(pronoun(Person::Third, Number::Singular, Gender::Neuter, Case::Nominative), "ono");
/// assert_eq!(pronoun(Person::Third, Number::Singular, Gender::Feminine, Case::Nominative), "ona");
/// assert_eq!(pronoun(Person::Third, Number::Dual, M, Case::Nominative), "ona");
/// assert_eq!(pronoun(Person::Third, Number::Plural, M, Case::Nominative), "oni");
///
/// // Gender is inert for the first and second persons.
/// for g in Gender::ALL {
///     assert_eq!(pronoun(Person::First, Number::Singular, g, Case::Nominative), "ja");
/// }
///
/// // §5.1 has no vocative row; §3.1's convention is that the nominative is used.
/// assert_eq!(pronoun(Person::Second, Number::Singular, M, Case::Vocative), "ty");
/// ```
pub fn pronoun(person: Person, number: Number, gender: Gender, case: Case) -> String {
    use Case::*;
    use Number::*;
    use Person::*;

    // §5.1 tabulates no vocative: the nominative is used (see `fallback`).
    let case = if case == Vocative { Nominative } else { case };
    // §3.1: the ablative is distinct only in the singular.
    let case = if case == Ablative && number != Singular {
        Dative
    } else {
        case
    };

    let form = match (person, number) {
        (First, Singular) => match case {
            Nominative => "ja",
            Accusative | Ablative => "mjenja",
            Genitive => "mjenjego",
            Dative | Locative => "mnje",
            _ => "mnoj",
        },
        (Second, Singular) => match case {
            Nominative => "ty",
            Accusative | Ablative => "tjebja",
            Genitive => "tjebjego",
            Dative | Locative => "tjebje",
            _ => "toboj",
        },
        (First, Dual) => match case {
            Nominative => "vje",
            Accusative => "na",
            Genitive | Locative => "naju",
            _ => "nama",
        },
        (Second, Dual) => match case {
            Nominative | Accusative => "va",
            Genitive | Locative => "vaju",
            _ => "vama",
        },
        (First, Plural) => match case {
            Nominative => "my",
            Accusative | Genitive | Locative => "nas",
            Dative => "nam",
            _ => "nami",
        },
        (Second, Plural) => match case {
            Nominative => "vy",
            Accusative | Genitive | Locative => "vas",
            Dative => "vam",
            _ => "vami",
        },
        (Third, Singular) => match gender {
            Gender::Feminine => match case {
                Nominative => "ona",
                Accusative => "ju",
                Genitive | Ablative => "jeje",
                Instrumental => "jeju",
                _ => "jej",
            },
            g => match case {
                Nominative => {
                    if g == Gender::Neuter {
                        "ono"
                    } else {
                        "on"
                    }
                }
                // Kak `mjenja` i `mjenjego`, `koga` i `kogo`.
                Accusative | Ablative => "jega",
                Genitive => "jego",
                Dative => "jemu",
                Instrumental => "jim",
                _ => "jem",
            },
        },
        (Third, Dual) => match case {
            Nominative => "ona",
            Accusative => "ja",
            Genitive | Locative => "jeju",
            _ => "jima",
        },
        (Third, Plural) => match case {
            Nominative => "oni",
            Accusative | Genitive | Locative => "jih",
            Dative => "jim",
            _ => "jimi",
        },
    };
    form.to_string()
}

/// Licznoje mjestoimjenije, **rjad klitikov** (§5.1a).
///
/// Kazzdoje licznoje mjestoimjenije imjejet kratkuju bjezudarnuju formu rjadom s
/// polnoj, kak v starocjerkovnoslavjanskom jazyci i v sanskriti. Russkij jazyk
/// jest utratil sje protivopostavljenije cjelikom; starocjerkovnoslavjanskij,
/// czeszskij, poljskij i mjezzduslavjanskij jazyki jesut jega sohranili.
///
/// | | polnyj vin. | **klitika vin.** | polnyj dat. | **klitika dat.** |
/// |---|---|---|---|---|
/// | 1 jed. | `mjenja` | `mja` | `mnje` | `mi` |
/// | 2 jed. | `tjebja` | `tja` | `tjebje` | `ti` |
/// | vozvratnoje | `sjebja` | **`sja`** | `sjebje` | `si` |
/// | 3 jed. muzz./srjedn. | `jega` | `go` | `jemu` | `mu` |
/// | 3 jed. zzen. | `ju` | `ju` | `jej` | `ji` |
/// | 1 mn. | `nas` | `ny` | `nam` | `ni` |
/// | 2 mn. | `vas` | `vy` | `vam` | `vi` |
/// | 3 mn. | `jih` | `jih` | `jim` | `jim` |
///
/// Stroka vozvratnogo mjestoimjenijego jest v funkciji [`clitic_reflexive`].
///
/// §5.1a dajet klitiki toljko dlja **vinitjeljnogo i datjeljnogo padjezzogo** i
/// toljko dlja jedinstvjennogo i mnozzestvjennogo czislogo; klitikov
/// dvojstvjennogo czislogo §5.1a nje dajet. Kazzdaja drugaja jaczejka
/// vozvraszczajet polnuju formu. Sje jest objavljennaja zamjena iz spiska
/// [`crate::fallback`]: vmjesto klitiki, kotoroj nje jest, funkcija jest dolzzna
/// czto-to vjernutj, i govorjaszczij by vzjal polnuju formu.
///
/// **Klitiki jesut bjezudarny i nahodjat sja na vtorom mjesti**, to jest po pjervoj
/// udarnoj czasti prjedlozzenijego. Sje jest zakon `Wackernagel`, to samoje pravilo,
/// kotoroje stavit voprositjeljnuju czasticu `li` (§10.4). Klitika nje imjejet
/// udarjenijego. Ona nje byvajet v fokusi, nje byvajet odina otvjetom i nje
/// byvajet po prjedlogi. Kazzdoje takoje mjesto trjebujet polnoj formy. Sjej pakjet
/// sjego nje provjerjajet: mjesto slovogo jest sintaksis.
///
/// ```text
/// on mi go dal          he gave it to me        (clitics second, dat before acc)
/// mnje on go dal        to ME he gave it        (focused: full form, fronted)
/// u jego                at his                  (after a preposition: full form)
/// ```
///
/// V gruppi klitikov porjadok jest **datjeljnyj pjerjed vinitjeljnym**, i
/// vozvratnoje `sja` jest posljednoje.
///
/// ```
/// use ruthenian_core::{clitic_pronoun, pronoun, Case, Gender, Number, Person};
/// use Gender::Masculine as M;
///
/// assert_eq!(clitic_pronoun(Person::First, Number::Singular, M, Case::Accusative), "mja");
/// assert_eq!(clitic_pronoun(Person::First, Number::Singular, M, Case::Dative), "mi");
/// assert_eq!(clitic_pronoun(Person::Second, Number::Singular, M, Case::Accusative), "tja");
/// assert_eq!(clitic_pronoun(Person::Third, Number::Singular, M, Case::Accusative), "go");
/// assert_eq!(clitic_pronoun(Person::Third, Number::Singular, M, Case::Dative), "mu");
/// assert_eq!(clitic_pronoun(Person::First, Number::Plural, M, Case::Accusative), "ny");
///
/// // The feminine accusative and the whole third plural are the same as the
/// // full form — §5.1a lists them that way.
/// assert_eq!(clitic_pronoun(Person::Third, Number::Singular, Gender::Feminine, Case::Accusative), "ju");
/// assert_eq!(clitic_pronoun(Person::Third, Number::Plural, M, Case::Dative), "jim");
///
/// // Outside the accusative and dative there is no clitic, so the full form
/// // stands in.
/// let full = pronoun(Person::First, Number::Singular, M, Case::Instrumental);
/// assert_eq!(clitic_pronoun(Person::First, Number::Singular, M, Case::Instrumental), full);
/// // And §5.1a lists no dual clitics at all.
/// let du = pronoun(Person::First, Number::Dual, M, Case::Accusative);
/// assert_eq!(clitic_pronoun(Person::First, Number::Dual, M, Case::Accusative), du);
/// ```
pub fn clitic_pronoun(person: Person, number: Number, gender: Gender, case: Case) -> String {
    use Case::*;
    use Number::*;
    use Person::*;

    let clitic = match (person, number, case) {
        (First, Singular, Accusative) => Some("mja"),
        (First, Singular, Dative) => Some("mi"),
        (Second, Singular, Accusative) => Some("tja"),
        (Second, Singular, Dative) => Some("ti"),
        (Third, Singular, Accusative) => Some(match gender {
            Gender::Feminine => "ju",
            _ => "go",
        }),
        (Third, Singular, Dative) => Some(match gender {
            Gender::Feminine => "ji",
            _ => "mu",
        }),
        (First, Plural, Accusative) => Some("ny"),
        (First, Plural, Dative) => Some("ni"),
        (Second, Plural, Accusative) => Some("vy"),
        (Second, Plural, Dative) => Some("vi"),
        (Third, Plural, Accusative) => Some("jih"),
        (Third, Plural, Dative) => Some("jim"),
        _ => None,
    };
    match clitic {
        Some(c) => c.to_string(),
        None => pronoun(person, number, gender, case),
    }
}

/// Vozvratnoje mjestoimjenije, polnyj rjad (§5.2).
///
/// | | |
/// |---|---|
/// | vinitjeljnyj / otlozznyj | `sjebja` |
/// | roditjeljnyj | `sjebjego` |
/// | datjeljnyj / mjestnyj | `sjebje` |
/// | tvoritjeljnyj | `soboj` |
///
/// Ono nje imjejet ni rodogo, ni czislogo: vozvratnoje mjestoimjenije ukazyvajet na
/// podljezzaszczeje, i jego sobstvjennaja forma sjego nje oprjedjeljajet.
///
/// **§5.2 nje dajet jemu imjenitjeljnogo padjezzogo.** Takoj jaczejki nje jest,
/// potomu czto vozvratnoje mjestoimjenije nje byvajet podljezzaszczim. Jesli kto
/// prosit imjenitjeljnyj padjezz, funkcija vozvraszczajet `sjebja`, formu, po
/// kotoroj sja sje mjestoimjenije nazyvajet. Sje jest objavljennaja zamjena, a nje
/// forma jazykogo.
///
/// ```
/// use ruthenian_core::{reflexive, Case};
///
/// assert_eq!(reflexive(Case::Accusative), "sjebja");
/// assert_eq!(reflexive(Case::Ablative), "sjebja");
/// assert_eq!(reflexive(Case::Genitive), "sjebjego");
/// assert_eq!(reflexive(Case::Dative), "sjebje");
/// assert_eq!(reflexive(Case::Locative), "sjebje");
/// assert_eq!(reflexive(Case::Instrumental), "soboj");
///
/// // The cell the language does not have.
/// assert_eq!(reflexive(Case::Nominative), "sjebja");
/// ```
pub fn reflexive(case: Case) -> String {
    match case {
        Case::Genitive => "sjebjego",
        Case::Dative | Case::Locative => "sjebje",
        Case::Instrumental => "soboj",
        // Accusative, ablative, and the nominative the language lacks.
        _ => "sjebja",
    }
    .to_string()
}

/// Vozvratnoje mjestoimjenije, **rjad klitikov** (§5.2): `sja` v vinitjeljnom
/// padjezzi i `si` v datjeljnom.
///
/// `sja` jest **svobodnaja klitika vtorogo mjestogo**, kak kazzdaja drugaja
/// (§5.1a), a nje svjazannyj glagoljnyj suffiks:
///
/// ```text
/// on sja myjet          he washes himself
/// myjet li sja on?      does he wash himself?
/// ```
///
/// Tak jest v starocjerkovnoslavjanskom `sę`, v czeszskom `se` i v poljskom `się`.
/// Russkoje `-sja`, kotoroje sja piszet slitno s glagolom, jest pozdnjejszeje
/// slijanije. Sjej jazyk jego nje prinimajet: inacze by odin morf imjel dvje
/// grammatici, suffiks v glagoli i mjestoimjenije v paradigmi, a on jest odina
/// klitika s odinoj rabotoj.
///
/// **Otsjuda jest i russkij vozvratnyj suffiks.** `sja` nje jest glagoljnyj
/// suffiks, pohozzij na mjestoimjenije. Ono jest klitika vinitjeljnogo padjezzogo
/// vozvratnogo mjestoimjenijego. Russkij jazyk jest ju slil s glagolom, a sjej
/// jazyk ju hranit svobodnoj.
///
/// V drugih padjezzah klitiki nje jest, i funkcija vozvraszczajet polnuju formu.
///
/// ```
/// use ruthenian_core::{clitic_reflexive, reflexive, Case};
///
/// assert_eq!(clitic_reflexive(Case::Accusative), "sja");
/// assert_eq!(clitic_reflexive(Case::Dative), "si");
///
/// // Elsewhere there is no clitic, so the full form stands in.
/// assert_eq!(clitic_reflexive(Case::Instrumental), reflexive(Case::Instrumental));
/// ```
pub fn clitic_reflexive(case: Case) -> String {
    match case {
        Case::Accusative => "sja".to_string(),
        Case::Dative => "si".to_string(),
        _ => reflexive(case),
    }
}

/// Kazzdyj padjezz odinogo licznogo mjestoimjenijego, v porjadoci §3.1.
///
/// Zakon 2: funkcija vyzyvajet [`pronoun`] i sama niczego nje vyczisljajet.
///
/// ```
/// use ruthenian_core::{pronoun_paradigm, Gender, Number, Person};
///
/// let table = pronoun_paradigm(Person::First, Number::Singular, Gender::Masculine);
/// assert_eq!(table.len(), 8);
/// assert_eq!(table[0].1, "ja");
/// ```
pub fn pronoun_paradigm(person: Person, number: Number, gender: Gender) -> Vec<(Case, String)> {
    Case::ALL
        .iter()
        .map(|&case| (case, pronoun(person, number, gender, case)))
        .collect()
}

/// Samo **mjestoimjennoje sklonjenije** (§5.4), dlja kazzdoj osnovy, kotoraja jega
/// prinimajet.
///
/// `toj` (`that`, daljnoje ukazanije) jest `pronominal("t", ..)`, i `sjej`
/// (`this`, blizkoje ukazanije) jest `pronominal("sj", ..)`. Ukazanije imjejet dvje
/// stjepjeni, kak v starocjerkovnoslavjanskom jazyci. Russkij jazyk jest utratil
/// blizkuju stjepjenj, a sjej jazyk ju hranit.
///
/// `toj` jest obrazjec cjelogo mjestoimjennogo sklonjenijego:
///
/// | | muzz. jed. | srjedn. jed. | zzen. jed. | dvojstvjennoje | mnozzestvjennoje |
/// |---|---|---|---|---|---|
/// | imjenitjeljnyj | `toj` | `to` | `ta` | `ta` | `tje` |
/// | vinitjeljnyj | `toj` / `toga` (1) | `to` | `tu` | `ta` | `tje` / `tjeh` (1) |
/// | roditjeljnyj | `togo` | `togo` | `toj` | `toju` | `tjeh` |
/// | **otlozznyj** | `toga` | `toga` | `toj` | = dat. | = dat. |
/// | datjeljnyj | `tomu` | `tomu` | `toj` | `tjema` | `tjem` |
/// | tvoritjeljnyj | `tjem` | `tjem` | `toj` | `tjema` | `tjemi` |
/// | mjestnyj | `tom` | `tom` | `toj` | `toju` | `tjeh` |
///
/// (1) oduszevljennoje slovo (§3.7). Slovo `tot` imjejet v pjervoj jaczejci
/// udvojennuju formu; smotri [`that`].
///
/// **Vinitjeljnyj padjezz oduszevljennogo slovogo jest otlozznyj `toga`, a nje
/// roditjeljnyj `togo`.** §3.7 stavit vinitjeljnyj padjezz oduszevljennogo slovogo
/// v jedinstvjennom czisli na otlozznyj, potomu czto forma na `-a`, kotoruju
/// zdjesj imjejet kazzdyj slavjanskij jazyk, prodolzzajet praindojevropjejskoje
/// `*-ōd`. `togo` zdjesj jest bylo ostatok sostojanijego do §3.1, kotoryj jest
/// rozdjelil roditjeljnyj i otlozznyj padjezz; `dobra` v §4.2 uzze jest bylo
/// vjerno. V mnozzestvjennom czisli sjej vinitjeljnyj padjezz jest roditjeljnyj
/// `tjeh`. Oduszevljennoje slovo srjednogo rodogo hranit vinitjeljnyj padjezz,
/// ravnyj imjenitjeljnomu, i tak sja soglasujet s svojim suszczestvitjeljnym
/// (§3.7).
///
/// **Tvjerdostj zavisit ot osnovy**, po pravilu §3.2: osnova jest mjagkaja toczno
/// togda, kogda ona sja konczajet na `j`. Mjagkij rjad jest tvjerdyj rjad, v
/// kotorom okonczanije s naczaljnym `o` jest napisano s `e`, a okonczanije s
/// naczaljnym `je` jest napisano s `i`: `j` samoj osnovy uzze oznaczajet
/// mjagkostj.
///
/// `sjej` sja sklonjajet takzze, na osnovi `sj-`: `sjego`, `sjemu`, `sjim`,
/// `sjem`, `sji`, `sjih`, `sjimi`. Osnova jest njeizmjenna v cjeloj paradigmi, kak
/// §2.5 trjebujet ot kazzdoga slova. Russkij jazyk piszet tam `с-` v `сим` i `сии`,
/// no sje by ukorotilo osnovu, kotoruju sjej jazyk hranit cjeloj.
///
/// Imjenitjeljnyj padjezz mnozzestvjennogo czislogo jest `tje`:
/// ostaljnoje mnozzestvjennoje czislo jest postrojeno na `tje-` (`tjeh`, `tjem`,
/// `tjemi`), i imjenitjeljnyj padjezz jest byl jedinstvjennaja jaczejka, kotoraja
/// jest byla inaja. Starocjerkovnoslavjanskij jazyk jest imjel tam `ти`, i russkij
/// jazyk jest vyrovnjal jega v `те` po toj samoj priczini.
///
/// Sje **nje** jest tablica polnogo prilagatjeljnogo. §4.2 govorit, czto jego
/// okonczanija jesut okonczanija mjestoimjenijego `toj`, no sje nazyvajet tip
/// sklonjenijego: 13 okonczanijev iz 17 jesut raznyje, potomu czto polnoje
/// prilagatjeljnoje jest stjanutaja forma `short + jь`. Oba sklonjeniji imjejetje
/// obszczim kazzdoje okonczanije s naczaljnym `o`.
///
/// Zvatjeljnyj padjezz jest ravnyj imjenitjeljnomu, i otlozznyj padjezz kromje
/// jedinstvjennogo czislogo jest ravnyj datjeljnomu. Jesli osnovu nje jest mozzno
/// proczitatj, funkcija vozvraszczajet [`crate::fallback::UNREADABLE`].
///
/// ```
/// use ruthenian_core::{pronominal, Case, Gender, Number, Animacy};
/// use Gender::Masculine as M;
/// use Animacy::Inanimate as In;
///
/// // §5.4's table, on the hard stem `t-`.
/// assert_eq!(pronominal("t", Case::Nominative, Number::Singular, M, In), "toj");
/// assert_eq!(pronominal("t", Case::Genitive, Number::Singular, M, In), "togo");
/// assert_eq!(pronominal("t", Case::Ablative, Number::Singular, M, In), "toga");
/// assert_eq!(pronominal("t", Case::Dative, Number::Singular, M, In), "tomu");
/// assert_eq!(pronominal("t", Case::Instrumental, Number::Singular, M, In), "tjem");
/// assert_eq!(pronominal("t", Case::Nominative, Number::Singular, Gender::Neuter, In), "to");
/// assert_eq!(pronominal("t", Case::Nominative, Number::Singular, Gender::Feminine, In), "ta");
/// assert_eq!(pronominal("t", Case::Genitive, Number::Dual, M, In), "toju");
/// assert_eq!(pronominal("t", Case::Nominative, Number::Plural, M, In), "tje");
/// assert_eq!(pronominal("t", Case::Genitive, Number::Plural, M, In), "tjeh");
///
/// // §3.7: the animate accusative is the ablative in the singular and the
/// // genitive in the plural.
/// let anim = Animacy::Animate;
/// assert_eq!(pronominal("t", Case::Accusative, Number::Singular, M, anim), "toga");
/// assert_eq!(pronominal("t", Case::Accusative, Number::Plural, M, anim), "tjeh");
///
/// // The soft stem `sj-`, and the four forms §5.4 cites for it.
/// assert_eq!(pronominal("sj", Case::Nominative, Number::Singular, M, In), "sjej");
/// assert_eq!(pronominal("sj", Case::Genitive, Number::Singular, M, In), "sjego");
/// assert_eq!(pronominal("sj", Case::Dative, Number::Singular, M, In), "sjemu");
/// assert_eq!(pronominal("sj", Case::Instrumental, Number::Singular, M, In), "sjim");
/// assert_eq!(pronominal("sj", Case::Locative, Number::Singular, M, In), "sjem");
/// ```
pub fn pronominal(
    stem: &str,
    case: Case,
    number: Number,
    gender: Gender,
    animacy: Animacy,
) -> String {
    use Case::*;
    use Number::*;

    let Some(s) = bound_stem(stem) else {
        return crate::fallback::UNREADABLE.to_string();
    };
    let soft = s.ends_with('j');

    let case = if case == Vocative { Nominative } else { case };
    let case = if case == Ablative && number != Singular {
        Dative
    } else {
        case
    };

    let hard = match number {
        Dual => match case {
            Nominative | Accusative => "a",
            Genitive | Locative => "oju",
            _ => "jema",
        },
        Plural => match case {
            Accusative if animacy == Animacy::Animate => "jeh",
            // `-je`, not `-i`: the rest of the plural is built on `tje-`
            // (`tjeh`, `tjem`, `tjemi`) and the nominative was the one cell
            // that was not. Russian levelled it the same way, to `те`.
            Nominative | Accusative => "je",
            Genitive | Locative => "jeh",
            Instrumental => "jemi",
            _ => "jem",
        },
        Singular => match gender {
            Gender::Feminine => match case {
                Nominative => "a",
                Accusative => "u",
                _ => "oj",
            },
            g => match case {
                // Masculine only: an animate *neuter* keeps its nominative
                // accusative, agreeing with its noun (§3.7).
                Accusative if animacy == Animacy::Animate && g == Gender::Masculine => "oga",
                Nominative | Accusative => {
                    if g == Gender::Neuter {
                        "o"
                    } else {
                        "oj"
                    }
                }
                Genitive => "ogo",
                Ablative => "oga",
                Dative => "omu",
                Instrumental => "jem",
                _ => "om",
            },
        },
    };

    // §3.2's soft alternation, applied to the ending: the stem's own `j` carries
    // the softness, so an `o` fronts to `e` and a `je` contracts to `i`.
    let ending = match soft {
        false => hard.to_string(),
        true => match hard.strip_prefix("je") {
            Some(rest) => format!("i{rest}"),
            None => match hard.strip_prefix('o') {
                Some(rest) => format!("e{rest}"),
                None => hard.to_string(),
            },
        },
    };
    crate::spelling::join(&s, &ending)
}

/// `tot` (`that`, §5.4), daljnoje ukazatjeljnoje mjestoimjenije.
///
/// **Jego imjenitjeljnyj padjezz muzzskogo rodogo jest udvojen, i ta odina
/// jaczejka jest cjelaja njepraviljnostj.** Mjestoimjennoje sklonjenije dajet
/// `toj`; tak jest v starocjerkovnoslavjanskom (`тъи`) i v ukrainskom (`той`)
/// jazyci. No russkij jazyk jest udvoil `тъ`, i `tot` jest forma, kotoruju
/// czitatjelj znajet. Udvojenije dostigajet toljko odinoj jaczejki: srjednyj rod
/// jest `to` i zzenskij `ta`, a nje `*toto` ili `*tota`. `sjej` jego nje imjejet,
/// toczno kak russkoje `сей`. Potomu `sjej` jest cjelikom praviljno, a `tot` jest
/// iskljuczenije v odinoj jaczejci, kak `kto` i `czto` v §5.5.
///
/// Vinitjeljnyj padjezz njeoduszevljennogo slovogo jest ravnyj imjenitjeljnomu,
/// potomu on takzze jest `tot`. Vinitjeljnyj padjezz oduszevljennogo slovogo jest
/// otlozznyj `toga` (§3.7) i nje jest udvojen.
///
/// Potomu sje nje jest vtoroje sklonjenije. Sje jest [`pronominal`] na osnovi `t-`
/// s odinoj njepraviljnoj jaczejkoj. Takzze jest postrojena funkcija [`who`], i
/// takzze [`what`]: po toj samoj priczini kazzdaja jest dana tablicoj.
///
/// ```
/// use ruthenian_core::{that, pronominal, Case, Gender, Number, Animacy};
/// use Gender::Masculine as M;
/// use Animacy::Inanimate as In;
///
/// assert_eq!(that(Case::Nominative, Number::Singular, M, In), "tot");
/// // The inanimate accusative is the nominative, so it doubles too.
/// assert_eq!(that(Case::Accusative, Number::Singular, M, In), "tot");
///
/// // One cell. Everything else is the plain declension.
/// assert_eq!(that(Case::Genitive, Number::Singular, M, In), "togo");
/// assert_eq!(that(Case::Ablative, Number::Singular, M, In), "toga");
/// assert_eq!(that(Case::Nominative, Number::Singular, Gender::Neuter, In), "to");
/// assert_eq!(that(Case::Nominative, Number::Singular, Gender::Feminine, In), "ta");
/// assert_eq!(that(Case::Nominative, Number::Plural, M, In), "tje");
///
/// // The animate accusative is the ablative (§3.7), so it is not the doubled
/// // form either.
/// assert_eq!(that(Case::Accusative, Number::Singular, M, Animacy::Animate), "toga");
///
/// // And the rule itself still says what the rule says.
/// assert_eq!(pronominal("t", Case::Nominative, Number::Singular, M, In), "toj");
/// ```
pub fn that(case: Case, number: Number, gender: Gender, animacy: Animacy) -> String {
    let regular = pronominal("t", case, number, gender, animacy);
    let doubled = matches!(case, Case::Nominative | Case::Vocative | Case::Accusative)
        && number == Number::Singular
        && gender == Gender::Masculine
        && regular == "toj";
    match doubled {
        true => "tot".to_string(),
        false => regular,
    }
}

/// `sjej` (`this`, §5.4), blizkoje ukazatjeljnoje mjestoimjenije, kotoroje russkij
/// jazyk jest utratil.
///
/// Ono jest cjelikom praviljno, nje kak [`that`]: sje jest [`pronominal`] na
/// mjagkoj osnovi `sj-` i niczto boljsze. Dvje stjepjeni ukazanijego jest imjel
/// starocjerkovnoslavjanskij jazyk. Sjej jazyk hranit blizkuju stjepjenj, i potomu
/// §5.4 imjejet dva slovi tam, gdje russkij jazyk imjejet toljko `этот`.
///
/// ```
/// use ruthenian_core::{this, Case, Gender, Number, Animacy::Inanimate};
/// use Gender::Masculine as M;
///
/// assert_eq!(this(Case::Nominative, Number::Singular, M, Inanimate), "sjej");
/// assert_eq!(this(Case::Genitive, Number::Singular, M, Inanimate), "sjego");
/// assert_eq!(this(Case::Dative, Number::Singular, M, Inanimate), "sjemu");
/// ```
pub fn this(case: Case, number: Number, gender: Gender, animacy: Animacy) -> String {
    pronominal("sj", case, number, gender, animacy)
}

/// **Svjazannaja** osnova, a nje citatnaja forma.
///
/// `t-` i `sj-` jestje osnovi ukazatjeljnyh mjestoimjenijev, i ni odina iz jima nje
/// imjejet glasnogo. Potomu by provjerka glasnogo, objazatjeljnaja dlja citatnoj formy
/// (smotri `lemma`), otbrosila obje. Svjazannaja morfjema nje jest slovo i nje
/// jest objazana bytj pohozza na slovo. Dostatoczno, czto ju jest mozzno napisatj.
///
/// Funkcija vozvraszczajet osnovu strocznymi bukvami, ili niczego, jesli stroku
/// nje jest mozzno proczitatj.
fn bound_stem(s: &str) -> Option<String> {
    let parsed = ruthenian_orthography::Ruthenian::parse(s).ok()?;
    let bare = parsed.word().to_lowercase();
    let ok = !bare.is_empty() && bare.chars().all(|c| c.is_ascii_alphabetic() || c == '\'');
    ok.then_some(bare)
}

/// `kto` (`who`, §5.5): oduszevljennoje, i potomu s kosvjennym vinitjeljnym
/// padjezzom.
///
/// | | `kto` (`who`) | `czto` (`what`) |
/// |---|---|---|
/// | imjenitjeljnyj | `kto` | `czto` |
/// | vinitjeljnyj | `koga` | `czto` |
/// | roditjeljnyj | `kogo` | `czego` |
/// | **otlozznyj** | `koga` | `czega` |
/// | datjeljnyj | `komu` | `czemu` |
/// | tvoritjeljnyj | `kjem` | `czem` |
/// | mjestnyj | `kom` | `czem` |
///
/// Sje jest zakrytoje slovo s njepraviljnym imjenitjeljnym padjezzom, potomu ono
/// jest dano tablicoj, a nje vyczisljeno. `kto` jest oduszevljennoje i `czto`
/// njeoduszevljennoje. Potomu `kto` imjejet kosvjennyj vinitjeljnyj padjezz, a `czto`
/// jego nje imjejet. Sjej vinitjeljnyj padjezz jest **otlozznyj** `koga`, a nje
/// roditjeljnyj `kogo`, po §3.7. Tu samuju popravku jest poluczilo `toga` v §5.4.
///
/// Otricatjeljnyj i njeoprjedjeljennyj rjad §5.6 sja stroit pristavkoj. Sje jest
/// slozzenije, a nje sklonjenije: `nikto`, `njekto`, `kto-libo`.
///
/// ```
/// use ruthenian_core::{who, Case};
/// assert_eq!(who(Case::Nominative), "kto");
/// assert_eq!(who(Case::Accusative), "koga");
/// assert_eq!(who(Case::Genitive), "kogo");
/// assert_eq!(who(Case::Ablative), "koga");
/// assert_eq!(who(Case::Dative), "komu");
/// assert_eq!(who(Case::Instrumental), "kjem");
/// assert_eq!(who(Case::Locative), "kom");
///
/// // §5.6 builds the negative and indefinite series by prefix, which is
/// // composition rather than inflection: `nikto`, `njekto`, `kto-libo`.
/// assert_eq!(format!("ni{}", who(Case::Genitive)), "nikogo");
/// ```
pub fn who(case: Case) -> String {
    match case {
        Case::Nominative | Case::Vocative => "kto",
        Case::Accusative | Case::Ablative => "koga",
        Case::Genitive => "kogo",
        Case::Dative => "komu",
        Case::Instrumental => "kjem",
        Case::Locative => "kom",
    }
    .to_string()
}

/// `czto` (`what`, §5.5): njeoduszevljennoje, potomu vinitjeljnyj padjezz jest
/// ravnyj imjenitjeljnomu. Tablica jest pri [`who`].
///
/// Tvoritjeljnyj i mjestnyj padjezz imjejetje odinu formu, `czem`. Russkij jazyk
/// piszet `чем` i `чём`, no `ё` jest udarnoje `е` (§2.3), i sjej jazyk nje piszet
/// sjego sdvigogo. Potomu obje formi sovpadajetje. Tak jest bylo i do popravki,
/// kotoraja jest ja rozdjelila po rozlicziju, kotorogo alfavit nje pjerjedavajet.
///
/// ```
/// use ruthenian_core::{what, Case};
/// assert_eq!(what(Case::Nominative), "czto");
/// assert_eq!(what(Case::Accusative), "czto");
/// assert_eq!(what(Case::Genitive), "czego");
/// assert_eq!(what(Case::Ablative), "czega");
/// assert_eq!(what(Case::Dative), "czemu");
/// // One form for both: Russian's чём is stressed чем, and §2.3 does not
/// // spell the shift.
/// assert_eq!(what(Case::Instrumental), "czem");
/// assert_eq!(what(Case::Locative), "czem");
/// ```
pub fn what(case: Case) -> String {
    match case {
        Case::Nominative | Case::Vocative | Case::Accusative => "czto",
        Case::Genitive => "czego",
        Case::Ablative => "czega",
        Case::Dative => "czemu",
        Case::Instrumental | Case::Locative => "czem",
    }
    .to_string()
}

/// Staryje formy imjenitjeljnogo padjezzogo pjerjed `-zze` (§5.5).
/// Stroki po [`Number::ALL`], stolbjeci po [`Gender::ALL`].
const RELATIVE_BASES: [[&str; Gender::ALL.len()]; Number::ALL.len()] =
    [["i", "ja", "je"], ["ja", "i", "i"], ["i", "ja", "ja"]];

/// `izze` (§5.5), **ograniczitjeljnoje** otnositjeljnoje mjestoimjenije:
/// starocjerkovnoslavjanskoje `иже`, kotoroje russkij jazyk jest utratil i
/// zamjenil slovom `который`. Sjej jazyk hranit oba: `izze` dlja
/// ograniczitjeljnyh prjedlozzenijev i `kotoryj` (obycznoje prilagatjeljnoje) dlja
/// njeograniczitjeljnyh.
///
/// Sje jest mjestoimjenije trjetjego licogo i njeizmjennoje `-zze`: `izze`,
/// `jegazze`, `jemuzze`. Ono sja soglasujet v rodi i v czisli s slovom, k
/// kotoromu sja otnosit, a padjezz jemu dajet jego sobstvjennoje prjedlozzenije:
///
/// ```text
/// czelovjek, jegazze vizzu…        the man whom I see…      (acc in its clause)
/// czelovjek, izze czitajet…        the man who reads…       (nom in its clause)
/// ```
///
/// V imjenitjeljnom padjezzi jest sohranjen staryj rjad `*jь` pjerjed `-zze`,
/// a nje novyj rjad `on`, `ona`, `ono`. Istocznik: starocjerkovnoslavjanskoje
/// [`иже`](https://en.wiktionary.org/wiki/иже#Old_Church_Slavonic).
/// `ѩже` (`jęže`) dajet `jazze`: po `j` nosovoj `*ę` dajet `a` (§2.6).
///
/// | | muzz. | zzen. | srjedn. |
/// |---|---|---|---|
/// | jedinstvjennoje | `izze` | `jazze` | `jezze` |
/// | dvojstvjennoje | `jazze` | `izze` | `izze` |
/// | mnozzestvjennoje | `izze` | `jazze` | `jazze` |
///
/// Zvatjeljnyj padjezz jest ravnyj imjenitjeljnomu, i vinitjeljnyj njeoduszevljennogo slovogo
/// tozze, kak u samogo slovogo: `to, jezze proszu`. V kosvjennyh padjezzah
/// k formi trjetjego licogo (§5.1) sja pribavljajet `-zze`.
///
/// ```
/// use ruthenian_core::{relative, Animacy::{Animate, Inanimate}, Case, Gender, Number};
/// use Gender::{Masculine as M, Neuter};
///
/// assert_eq!(relative(Case::Nominative, Number::Singular, M, Animate), "izze");
/// assert_eq!(relative(Case::Accusative, Number::Singular, M, Animate), "jegazze");
/// assert_eq!(relative(Case::Accusative, Number::Singular, M, Inanimate), "izze");
/// assert_eq!(relative(Case::Accusative, Number::Singular, Neuter, Inanimate), "jezze");
/// assert_eq!(relative(Case::Genitive, Number::Singular, M, Animate), "jegozze");
/// assert_eq!(relative(Case::Dative, Number::Singular, M, Animate), "jemuzze");
/// ```
pub fn relative(case: Case, number: Number, gender: Gender, animacy: Animacy) -> String {
    // The accusative of the noun it stands for (§3.7): only a feminine singular has its own.
    let own = match number {
        Number::Singular if gender == Gender::Feminine => true,
        Number::Singular => gender == Gender::Masculine && animacy == Animacy::Animate,
        Number::Dual => false,
        Number::Plural => animacy == Animacy::Animate,
    };
    let base = match case {
        Case::Accusative if !own => RELATIVE_BASES[number as usize][gender as usize].to_string(),
        Case::Nominative | Case::Vocative => {
            RELATIVE_BASES[number as usize][gender as usize].to_string()
        }
        _ => pronoun(Person::Third, number, gender, case),
    };
    format!("{base}zze")
}

/// Osnova pritjazzatjeljnogo prilagatjeljnogo dlja licogo i czislogo vladjeljca
/// (§5.3), ili `None`, jesli mjestoimjenije jest njeizmjenjajemyj roditjeljnyj
/// padjezz iz §5.1 (dvojstvjennoje czislo `naju`, `vaju` i cjeloje trjetjeje lico).
fn possessive_stem(person: Person, number: Number) -> Option<&'static str> {
    match (person, number) {
        (Person::First, Number::Singular) => Some("moj"),
        (Person::Second, Number::Singular) => Some("tvoj"),
        (Person::First, Number::Plural) => Some("nasz"),
        (Person::Second, Number::Plural) => Some("vasz"),
        _ => None,
    }
}

/// Pritjazzatjeljnoje mjestoimjenije, **polnaja forma** (§5.3).
///
/// | | jedinstvjennoje | dvojstvjennoje | mnozzestvjennoje |
/// |---|---|---|---|
/// | 1 lico | `moj` | `naju` | `nasz` |
/// | 2 lico | `tvoj` | `vaju` | `vasz` |
/// | trjetjeje lico | `jego` / `jeje` | `jeju` | `jih` |
/// | vozvratnoje | [`reflexive_possessive`] (`svoj`), dlja kazzdogo licogo | | |
///
/// Osnovy `moj`, `tvoj`, `nasz`, `vasz` jesut prilagatjeljnyje i sklonjajut sja
/// czerjez [`crate::adjective`] bjez osobogo sklonjenijego i bjez njepraviljnyh
/// formov. Poslje osnovy na `j` (`moj`, `tvoj`) pravilo §3.2 piszet `o`
/// okonczanijego kak `e` (`mojego`, `mojemu`, `mojem`, `mojej`, `mojeje`), a
/// poslje `sz` (`nasz`, `vasz`) pravilo 1 iz §3.8 piszet `y` kak `i`
/// (`naszij`, `naszim`, `naszije`, `naszih`). Kazzdaja jaczejka, kotoroj §5.3
/// nje nazyvajet otdjeljno, sja vyvodit po pravilu prilagatjeljnogo (§4.2).
///
/// **Trjetjeje lico nje imjejet pritjazzatjeljnogo prilagatjeljnogo.** Vmjesto jego
/// stojit njeizmjenjajemyj roditjeljnyj padjezz licznogo mjestoimjenijego iz
/// [`pronoun`] (§5.1): `jego`, `jeje`, `jeju`, `jih`. Dvojstvjennoje czislo
/// pjervogo i vtorogo licogo (`naju`, `vaju`) jest takzze roditjeljnyj padjezz
/// iz §5.1 i sja nje sklonjajet.
///
/// ```
/// use ruthenian_core::{possessive, Animacy, Case, Gender, Number, Person};
/// use Animacy::Inanimate as In;
/// use Gender::{Feminine as F, Masculine as M, Neuter as N};
/// use Number::{Dual, Plural, Singular};
/// use Person::{First, Second, Third};
///
/// // 1st singular (`moj-`) through the long soft adjective rule (§4.2, §3.2).
/// assert_eq!(possessive(First, Singular, M, Case::Nominative, Singular, M, In), "mojyj");
/// assert_eq!(possessive(First, Singular, M, Case::Nominative, Singular, N, In), "mojeje");
/// assert_eq!(possessive(First, Singular, M, Case::Nominative, Singular, F, In), "mojaja");
/// assert_eq!(possessive(First, Singular, M, Case::Genitive, Singular, M, In), "mojego");
/// assert_eq!(possessive(First, Singular, M, Case::Ablative, Singular, M, In), "mojega");
/// assert_eq!(possessive(First, Singular, M, Case::Dative, Singular, M, In), "mojemu");
/// assert_eq!(possessive(First, Singular, M, Case::Instrumental, Singular, M, In), "mojym");
/// assert_eq!(possessive(First, Singular, M, Case::Locative, Singular, M, In), "mojem");
/// assert_eq!(possessive(First, Singular, M, Case::Genitive, Singular, F, In), "mojej");
///
/// // 1st plural (`nasz-`) through the long adjective rule (§3.8 rule 1 after `sz`).
/// assert_eq!(possessive(First, Plural, M, Case::Nominative, Singular, M, In), "naszij");
/// assert_eq!(possessive(First, Plural, M, Case::Genitive, Singular, M, In), "naszogo");
/// assert_eq!(possessive(First, Plural, M, Case::Instrumental, Singular, M, In), "naszim");
///
/// // 1st/2nd dual (`naju`, `vaju`) and all 3rd person (`jego`, `jeje`, `jeju`, `jih`)
/// // are indeclinable genitives of the personal pronoun.
/// assert_eq!(possessive(First, Dual, M, Case::Dative, Plural, F, In), "naju");
/// assert_eq!(possessive(Second, Dual, M, Case::Instrumental, Singular, N, In), "vaju");
/// assert_eq!(possessive(Third, Singular, M, Case::Accusative, Singular, F, In), "jego");
/// assert_eq!(possessive(Third, Singular, F, Case::Locative, Plural, M, In), "jeje");
/// assert_eq!(possessive(Third, Dual, M, Case::Genitive, Singular, M, In), "jeju");
/// assert_eq!(possessive(Third, Plural, M, Case::Nominative, Singular, M, In), "jih");
/// ```
pub fn possessive(
    person: Person,
    possessor_number: Number,
    possessor_gender: Gender,
    case: Case,
    number: Number,
    gender: Gender,
    animacy: Animacy,
) -> String {
    match possessive_stem(person, possessor_number) {
        Some(stem) => crate::adjective::adjective(stem, case, number, gender, animacy),
        None => pronoun(person, possessor_number, possessor_gender, Case::Genitive),
    }
}

/// Pritjazzatjeljnoje mjestoimjenije, **kratkaja forma** (§5.3, §4.1).
///
/// Sklonjajet osnovy `moj`, `tvoj`, `nasz`, `vasz` czerjez
/// [`crate::short_adjective`]. Dvojstvjennoje czislo (`naju`, `vaju`) i trjetjeje
/// lico (`jego`, `jeje`, `jeju`, `jih`) jesut njeizmjenjajemyj roditjeljnyj
/// padjezz iz [`pronoun`], toczno kak v [`possessive`].
///
/// ```
/// use ruthenian_core::{short_possessive, Animacy, Case, Gender, Number, Person};
/// use Animacy::Inanimate as In;
/// use Gender::{Feminine as F, Masculine as M, Neuter as N};
/// use Number::{Dual, Plural, Singular};
/// use Person::{First, Second, Third};
///
/// assert_eq!(short_possessive(First, Singular, M, Case::Nominative, Singular, M, In), "moj");
/// assert_eq!(short_possessive(First, Singular, M, Case::Nominative, Singular, F, In), "moja");
/// assert_eq!(short_possessive(First, Singular, M, Case::Nominative, Singular, N, In), "moje");
/// assert_eq!(short_possessive(First, Singular, M, Case::Accusative, Singular, F, In), "moju");
/// assert_eq!(short_possessive(Second, Singular, M, Case::Nominative, Singular, M, In), "tvoj");
/// assert_eq!(short_possessive(First, Plural, M, Case::Nominative, Singular, M, In), "nasz");
/// assert_eq!(short_possessive(Second, Plural, M, Case::Nominative, Singular, F, In), "vasza");
/// assert_eq!(short_possessive(First, Dual, M, Case::Nominative, Singular, F, In), "naju");
/// assert_eq!(short_possessive(Third, Singular, F, Case::Nominative, Singular, M, In), "jeje");
/// ```
pub fn short_possessive(
    person: Person,
    possessor_number: Number,
    possessor_gender: Gender,
    case: Case,
    number: Number,
    gender: Gender,
    animacy: Animacy,
) -> String {
    match possessive_stem(person, possessor_number) {
        Some(stem) => crate::adjective::short_adjective(stem, case, number, gender, animacy),
        None => pronoun(person, possessor_number, possessor_gender, Case::Genitive),
    }
}

/// Vozvratnoje pritjazzatjeljnoje mjestoimjenije `svoj` (`one's own`, §5.3),
/// **polnaja forma**.
///
/// Sklonjajet osnovu `svoj` czerjez [`crate::adjective`] dlja kazzdogo licogo,
/// czislogo i rodogo vladjeljca. Kratkaja forma jest [`short_reflexive_possessive`].
///
/// ```
/// use ruthenian_core::{reflexive_possessive, Animacy, Case, Gender, Number};
/// use Animacy::Inanimate as In;
/// use Gender::{Feminine as F, Masculine as M, Neuter as N};
/// use Number::Singular;
///
/// assert_eq!(reflexive_possessive(Case::Nominative, Singular, M, In), "svojyj");
/// assert_eq!(reflexive_possessive(Case::Nominative, Singular, N, In), "svojeje");
/// assert_eq!(reflexive_possessive(Case::Nominative, Singular, F, In), "svojaja");
/// assert_eq!(reflexive_possessive(Case::Genitive, Singular, M, In), "svojego");
/// assert_eq!(reflexive_possessive(Case::Locative, Singular, N, In), "svojem");
/// assert_eq!(reflexive_possessive(Case::Genitive, Singular, F, In), "svojej");
/// assert_eq!(reflexive_possessive(Case::Accusative, Singular, M, Animacy::Animate), "svojega");
/// ```
pub fn reflexive_possessive(
    case: Case,
    number: Number,
    gender: Gender,
    animacy: Animacy,
) -> String {
    crate::adjective::adjective("svoj", case, number, gender, animacy)
}

/// Vozvratnoje pritjazzatjeljnoje mjestoimjenije `svoj` (`one's own`, §5.3),
/// **kratkaja forma**.
///
/// Sklonjajet osnovu `svoj` czerjez [`crate::short_adjective`]:
/// `on czitajet svoju knigu` (`he reads his own book`).
///
/// ```
/// use ruthenian_core::{short_reflexive_possessive, Animacy::Inanimate as In, Case, Gender, Number};
///
/// assert_eq!(short_reflexive_possessive(Case::Nominative, Number::Singular, Gender::Masculine, In), "svoj");
/// assert_eq!(short_reflexive_possessive(Case::Nominative, Number::Singular, Gender::Feminine, In), "svoja");
/// assert_eq!(short_reflexive_possessive(Case::Nominative, Number::Singular, Gender::Neuter, In), "svoje");
/// assert_eq!(short_reflexive_possessive(Case::Accusative, Number::Singular, Gender::Feminine, In), "svoju");
/// ```
pub fn short_reflexive_possessive(
    case: Case,
    number: Number,
    gender: Gender,
    animacy: Animacy,
) -> String {
    crate::adjective::short_adjective("svoj", case, number, gender, animacy)
}

/// `czij` (`whose`, §5.5), voprositjeljnoje prilagatjeljnoje na mjagkoj osnovi
/// `czij-`.
///
/// Sklonjajet osnovu `czij` czerjez [`crate::adjective`] po mjagkomu pravilu
/// §3.2 (`o` okonczanijego poslje `j` sja piszet `e`: `czijego`, `czijemu`,
/// `czijem`, `czijej`, `czijeje`). Kazzdaja jaczejka sja vyvodit po pravilu
/// prilagatjeljnogo bjez iskljuczenijev. Kratkaja forma (`czij`, `czija`,
/// `czije`, `cziju`) jest [`crate::short_adjective`] na toj zze osnovi.
///
/// Otricatjeljnyj rjad §5.6 sja stroit prostoj pristavkoj: `niczijego`.
///
/// ```
/// use ruthenian_core::{whose, short_adjective, Animacy, Case, Gender, Number};
/// use Animacy::Inanimate as In;
/// use Gender::{Feminine as F, Masculine as M, Neuter as N};
/// use Number::Singular;
///
/// assert_eq!(whose(Case::Nominative, Singular, M, In), "czijyj");
/// assert_eq!(whose(Case::Accusative, Singular, M, Animacy::Animate), "czijega");
/// assert_eq!(whose(Case::Genitive, Singular, M, In), "czijego");
/// assert_eq!(whose(Case::Ablative, Singular, M, In), "czijega");
/// assert_eq!(whose(Case::Dative, Singular, M, In), "czijemu");
/// assert_eq!(whose(Case::Instrumental, Singular, M, In), "czijym");
/// assert_eq!(whose(Case::Locative, Singular, M, In), "czijem");
/// assert_eq!(whose(Case::Nominative, Singular, N, In), "czijeje");
/// assert_eq!(whose(Case::Nominative, Singular, F, In), "czijaja");
/// assert_eq!(whose(Case::Accusative, Singular, F, In), "czijuju");
/// assert_eq!(whose(Case::Genitive, Singular, F, In), "czijej");
///
/// // Short (indefinite) forms on the same stem `czij-`.
/// assert_eq!(short_adjective("czij", Case::Nominative, Singular, M, In), "czij");
/// assert_eq!(short_adjective("czij", Case::Nominative, Singular, F, In), "czija");
/// assert_eq!(short_adjective("czij", Case::Nominative, Singular, N, In), "czije");
///
/// // §5.6 negative series by prefix composition.
/// assert_eq!(format!("ni{}", whose(Case::Genitive, Singular, M, In)), "niczijego");
/// ```
pub fn whose(case: Case, number: Number, gender: Gender, animacy: Animacy) -> String {
    crate::adjective::adjective("czij", case, number, gender, animacy)
}

/// `kotoryj` (`which`, §5.5), voprositjeljnoje i njeograniczitjeljnoje
/// otnositjeljnoje prilagatjeljnoje na tvjerdoj osnovi `kotor-`.
///
/// Sklonjajet osnovu `kotor` czerjez [`crate::adjective`]. Ograniczitjeljnoje
/// otnositjeljnoje mjestoimjenije jest [`relative`] (`izze`).
///
/// ```
/// use ruthenian_core::{which, Animacy, Case, Gender, Number};
/// use Animacy::Inanimate as In;
/// use Gender::{Feminine as F, Masculine as M, Neuter as N};
/// use Number::Singular;
///
/// assert_eq!(which(Case::Nominative, Singular, M, In), "kotoryj");
/// assert_eq!(which(Case::Accusative, Singular, M, Animacy::Animate), "kotoroga");
/// assert_eq!(which(Case::Genitive, Singular, M, In), "kotorogo");
/// assert_eq!(which(Case::Ablative, Singular, M, In), "kotoroga");
/// assert_eq!(which(Case::Dative, Singular, M, In), "kotoromu");
/// assert_eq!(which(Case::Instrumental, Singular, M, In), "kotorym");
/// assert_eq!(which(Case::Locative, Singular, M, In), "kotorom");
/// assert_eq!(which(Case::Nominative, Singular, N, In), "kotoroje");
/// assert_eq!(which(Case::Nominative, Singular, F, In), "kotoraja");
/// assert_eq!(which(Case::Genitive, Singular, F, In), "kotoroj");
/// ```
pub fn which(case: Case, number: Number, gender: Gender, animacy: Animacy) -> String {
    crate::adjective::adjective("kotor", case, number, gender, animacy)
}

/// `jakyj` (`what kind of`, §5.5), voprositjeljnoje prilagatjeljnoje na osnovi
/// `jak-`.
///
/// Korjenj jest `jak-` (a nje `kak-`), ot kotorogo takzze idut narjeczije `jak`
/// (`how`) i rjad §5.6 (`nijakyj`, `njejakyj`). Sklonjajet osnovu `jak` czerjez
/// [`crate::adjective`]; po pravilu 1 iz §3.8 bukva `y` poslje zadnjejazycznogo
/// `k` sja piszet `i` (`jakyj`, `jakim`, `jakije`, `jakih`, kak `vjelikij` i
/// `sladkij`).
///
/// ```
/// use ruthenian_core::{what_kind, Animacy, Case, Gender, Number};
/// use Animacy::Inanimate as In;
/// use Gender::{Feminine as F, Masculine as M, Neuter as N};
/// use Number::{Plural, Singular};
///
/// assert_eq!(what_kind(Case::Nominative, Singular, M, In), "jakyj");
/// assert_eq!(what_kind(Case::Accusative, Singular, M, Animacy::Animate), "jakoga");
/// assert_eq!(what_kind(Case::Genitive, Singular, M, In), "jakogo");
/// assert_eq!(what_kind(Case::Ablative, Singular, M, In), "jakoga");
/// assert_eq!(what_kind(Case::Dative, Singular, M, In), "jakomu");
/// assert_eq!(what_kind(Case::Instrumental, Singular, M, In), "jakim");
/// assert_eq!(what_kind(Case::Locative, Singular, M, In), "jakom");
/// assert_eq!(what_kind(Case::Nominative, Singular, N, In), "jakoje");
/// assert_eq!(what_kind(Case::Nominative, Singular, F, In), "jakaja");
/// assert_eq!(what_kind(Case::Genitive, Singular, F, In), "jakoj");
/// assert_eq!(what_kind(Case::Nominative, Plural, M, In), "jakije");
/// assert_eq!(what_kind(Case::Genitive, Plural, M, In), "jakih");
///
/// // §5.6 negative and indefinite series by prefix composition.
/// assert_eq!(format!("ni{}", what_kind(Case::Nominative, Singular, M, In)), "nijakyj");
/// assert_eq!(format!("nje{}", what_kind(Case::Nominative, Singular, M, In)), "njejakyj");
/// ```
pub fn what_kind(case: Case, number: Number, gender: Gender, animacy: Animacy) -> String {
    crate::adjective::adjective("jak", case, number, gender, animacy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn third_person_and_dual_possessives_are_indeclinable_genitives() {
        for (person, poss_num, poss_gen, want) in [
            (Person::Third, Number::Singular, Gender::Masculine, "jego"),
            (Person::Third, Number::Singular, Gender::Neuter, "jego"),
            (Person::Third, Number::Singular, Gender::Feminine, "jeje"),
            (Person::Third, Number::Dual, Gender::Masculine, "jeju"),
            (Person::Third, Number::Dual, Gender::Feminine, "jeju"),
            (Person::Third, Number::Plural, Gender::Masculine, "jih"),
            (Person::Third, Number::Plural, Gender::Feminine, "jih"),
            (Person::First, Number::Dual, Gender::Masculine, "naju"),
            (Person::Second, Number::Dual, Gender::Masculine, "vaju"),
        ] {
            assert_eq!(
                pronoun(person, poss_num, poss_gen, Case::Genitive),
                want,
                "must match §5.1 genitive"
            );
            for case in Case::ALL {
                for number in Number::ALL {
                    for gender in Gender::ALL {
                        for animacy in Animacy::ALL {
                            assert_eq!(
                                possessive(
                                    person, poss_num, poss_gen, case, number, gender, animacy
                                ),
                                want
                            );
                            assert_eq!(
                                short_possessive(
                                    person, poss_num, poss_gen, case, number, gender, animacy
                                ),
                                want
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn all_possessive_and_interrogative_forms_are_valid_orthography() {
        for case in Case::ALL {
            for number in Number::ALL {
                for gender in Gender::ALL {
                    for animacy in Animacy::ALL {
                        for form in [
                            reflexive_possessive(case, number, gender, animacy),
                            short_reflexive_possessive(case, number, gender, animacy),
                            whose(case, number, gender, animacy),
                            which(case, number, gender, animacy),
                            what_kind(case, number, gender, animacy),
                        ] {
                            assert!(
                                ruthenian_orthography::Ruthenian::parse(&form).is_ok(),
                                "invalid orthography: {form}"
                            );
                        }
                        for person in Person::ALL {
                            for pn in Number::ALL {
                                for pg in Gender::ALL {
                                    for form in [
                                        possessive(person, pn, pg, case, number, gender, animacy),
                                        short_possessive(
                                            person, pn, pg, case, number, gender, animacy,
                                        ),
                                    ] {
                                        assert!(
                                            ruthenian_orthography::Ruthenian::parse(&form).is_ok(),
                                            "invalid orthography: {form}"
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
