//! Czislitjeljnyje (§6): odino pravilo na kazzdyj rozrjad, bjez iskljuczenijev.
//!
//! **Toljko sjej modulj hranit slova, i zakony sje pozvoljajut.** Zakon
//! `Not a dictionary` govorit o otkrytyh klasah: svjedjenije o odinom
//! suszczestvitjeljnom nje jest na mjesti v pakjeti, kotoryj sklonjajet kazzdoje
//! suszczestvitjeljnoje. Czislitjeljnyje jesut *zakrytyj* klas, i jazyk jih
//! pjerjeczisljajet cjelikom. Potomu jedinicy nizze jesut to samoje, czto tablicy
//! okonczanijev: konczenyj spisok, kotoryj jest ustanovil sam jazyk.
//!
//! Kazzdoje czislo po djevjati jest postrojeno, a nje vzjato iz spiska:
//!
//! | rozrjad | pravilo | |
//! |---|---|---|
//! | vtoryj djesjatok | osnova jedinicy + `nadjesjat` | `pjatnadjesjat` |
//! | djesjatoki | jedinica + `djesjat` | `pjatjdjesjat` |
//! | sotnjy | jedinica + `sto` | `pjatjsto` |
//! | tysjaczi i daljsze | **suszczestvitjeljnoje**, kotorym upravljajet koliczestvo | `pjatj tysjaczov` |
//!
//! # Rozrjady (§6.3)
//!
//! **Odino pravilo na rozrjad, i ni v odinom rozrjadi nje jest iskljuczenijev.**
//!
//! Vtoryj djesjatok jest `N` na djesjat, na osnovi jedinicy, to jest na
//! koliczestvjennom czislitjeljnom bjez konczenogo `j` ili `je`:
//!
//! `odinnadjesjat, dvanadjesjat, trinadjesjat, czetyrnadjesjat, pjatnadjesjat, szestnadjesjat, sjedmnadjesjat, osmnadjesjat, djevjatnadjesjat`
//!
//! Djesjatoki jesut `N` djesjat, na cjeloj jedinici:
//!
//! | | | | |
//! |---|---|---|---|
//! | 20 `dvadjesjat` | 30 `tridjesjat` | 40 `czetyrjedjesjat` | 50 `pjatjdjesjat` |
//! | 60 `szestjdjesjat` | 70 `sjedmjdjesjat` | 80 `osmjdjesjat` | 90 `djevjatjdjesjat` |
//!
//! Sotnjy jesut `N` sto, takzze na cjeloj jedinici:
//!
//! `sto, dvjesto, tristo, czetyrjesto, pjatjsto, szestjsto, sjedmjsto, osmjsto, djevjatjsto`
//!
//! Russkij jazyk imjejet zdjesj czetyrje sposoby obrazovanijego, a sjej jazyk tri, po
//! odinomu na rozrjad. Ustranjeny jesut: `сорок` i `девяносто`, slova bjez
//! prozracznogo strojenijego; `-дцать`, vtoroj sposob obrazovanijego djesjatokov
//! rjadom s `-десят`; i kolebanije `-сти`/`-ста`/`-сот` v sotnjah. `dvjesto`
//! hranit `dvje`, a nje `dva`, potomu czto `sto` jest tam bylo v dvojstvjennom
//! czisli; russkoje `двести` i mjezzduslavjanskoje `dvěsto` takzze hranitje jego.
//!
//! Po sotnjah slova szkaly jesut **suszczestvitjeljnyje**, i szkala jest korotkaja,
//! kak v anglijskom jazyci: kazzdyj szag umnozzajet na tysjaczu.
//!
//! | | | | |
//! |---|---|---|---|
//! | `10³` `tysjacza` (zzen. I) | `10⁶` `miljon` | `10⁹` `biljon` | `10¹²` `triljon` |
//! | `10¹⁵` `kvadriljon` | `10¹⁸` `kvintiljon` |  |  |
//!
//! Slovogo `miljard` nje jest: ono jest iz dlinnoj szkaly, gdje by `biljon` bylo
//! `10¹²`. `q` nje jest bukva (§2.1), potomu `quadrillion` jest `kvadriljon`.
//!
//! Sji slova jesut suszczestvitjeljnyje, potomu koliczestvo upravljajet jimi, kak
//! kazzdym drugim suszczestvitjeljnym: `dvje tysjaczi` (dvojstvjennoje czislo),
//! `pjatj tysjaczov` (roditjeljnyj padjezz mnozzestvjennogo czislogo),
//! `tri miljony` (imjenitjeljnyj padjezz mnozzestvjennogo czislogo).
//!
//! Sostavnoje czislitjeljnoje sja piszet otdjeljnymi slovami, po odinomu na
//! rozrjad: `sto tridjesjat dva`, `djevjatjsto djevjatjdjesjat djevjatj`.
//!
//! Sklonjajet sja **toljko posljednoje slovo** (§6.3): `dvadjesjat pjati`,
//! a nje russkoje `двадцати пяти`, gdje sja sklonjajet kazzdaja czastj.
//! To zze slovo upravljajet suszczestvitjeljnym (§6.1).
//!
//! # Jeszcze nje v kodi
//!
//! **Upravljenije obycznym suszczestvitjeljnym (§6.1).** Tablica upravljenijego
//! jest pri `governs`. V sjem modulji ona sluzzit toljko slovam szkaly.
//! Soglasovanije obycznogo suszczestvitjeljnogo s czislitjeljnym v kosvjennyh
//! padjezzah (`s dvoma domoma`, `s pjatiju domami`) v sjem modulji nje jest.
//!
//! **Sobiratjeljnyje czislitjeljnyje i drobi (§6.6).** Sobiratjeljnyje
//! czislitjeljnyje szczitajut gruppy i mnozzestva smjeszannogo rodogo. Oni
//! upravljajut roditjeljnym padjezzom mnozzestvjennogo czislogo:
//! `dvoje, troje, czetvjero, pjatjero, szestjero, sjedmjero`; `dvoje djetjej`
//! (`two children`).
//!
//! Drobi: `polovina` (`1/2`), `trjetj` (`1/3`), `czetvjertj` (`1/4`), daljsze
//! porjadkovoje czislitjeljnoje: `pjataja czastj` (`1/5`). `poltora`
//! (`one and a half`) trjebujet dvojstvjennogo czislogo.

use crate::grammar::{Animacy, Case, Gender, Number};
use crate::noun::noun;

/// Czisla 0–10 (§6.2). Kazzdoje drugoje czislitjeljnoje jest sostavljeno iz sjim.
///
/// | | | | |
/// |---|---|---|---|
/// | 0 `nolj` | 1 `odin` | 2 `dva` | 3 `tri` |
/// | 4 `czetyrje` | 5 `pjatj` | 6 `szestj` | 7 `sjedmj` |
/// | 8 `osmj` | 9 `djevjatj` | 10 `djesjatj` |  |
///
/// `nolj` jest mjagkoje slovo muzzskogo rodogo sklonjenijego II i upravljajet
/// roditjeljnym padjezzom mnozzestvjennogo czislogo: `nolj domov`.
const UNITS: [&str; 11] = [
    "nolj", "odin", "dva", "tri", "czetyrje", "pjatj", "szestj", "sjedmj", "osmj", "djevjatj",
    "djesjatj",
];

/// Suszczestvitjeljnyje szkaly, ot najboljsza k najmjenjszemu; prjedjel jest
/// najboljszeje znaczenije tipogo `u64`.
///
/// **Korotkaja szkala**, kak v anglijskom jazyci: kazzdyj szag umnozzajet na
/// tysjaczu, potomu `biljon` jest `10⁹`, a nje `10¹²`. Slovo dlinnoj szkaly
/// `miljard`, kotoroje jest ranjsze imjel §6.3, jest ustranjeno vmjestje s jeju.
/// `q` nje jest v alfaviti (§2.1), potomu `quadrillion` jest `kvadriljon`.
const SCALES: [(u64, &str); 6] = [
    (1_000_000_000_000_000_000, "kvintiljon"),
    (1_000_000_000_000_000, "kvadriljon"),
    (1_000_000_000_000, "triljon"),
    (1_000_000_000, "biljon"),
    (1_000_000, "miljon"),
    (1_000, "tysjacza"),
];

/// Sojedinitjeljnaja osnova jedinicy: koliczestvjennoje czislitjeljnoje bjez
/// konczenogo `j` ili `je`.
///
/// Ju ispoljzujet toljko vtoryj djesjatok: `pjatj` + `nadjesjat` jest
/// `pjatnadjesjat`. Djesjatoki i sotnjy prinimajut jedinicu cjeloj
/// (`pjatjdjesjat`, `pjatjsto`).
fn unit_stem(n: u64) -> String {
    let u = UNITS[n as usize];
    u.strip_suffix("je")
        .or_else(|| u.strip_suffix('j'))
        .unwrap_or(u)
        .to_string()
}

/// Czislo do tysjaczi. `form` dajet formu toljko posljednomu slovu.
fn under_thousand(n: u64, form: Form) -> Vec<String> {
    let mut out = Vec::new();
    let (hundreds, rest) = (n / 100, n % 100);
    if hundreds > 0 {
        out.push(match hundreds {
            1 => "sto".to_string(),
            // `dvje` rather than `dva`: `sto` was historically a dual here, and
            // Russian's `двести` and Interslavic's `dvěsto` both keep it.
            2 => "dvjesto".to_string(),
            h => format!("{}sto", UNITS[h as usize]),
        });
    }
    let (tens, units) = (rest / 10, rest % 10);
    match tens {
        0 => {}
        1 if units == 0 => out.push(UNITS[10].to_string()),
        // Teens: the unit's stem carries `nadjesjat`.
        1 => out.push(format!("{}nadjesjat", unit_stem(units))),
        t => out.push(format!("{}djesjat", UNITS[t as usize])),
    }
    if units > 0 && tens != 1 {
        out.push(UNITS[units as usize].to_string());
    }
    if let Some(last) = out.last_mut() {
        *last = match form {
            Form::Cardinal(case, gender, animacy) => decline(last, case, gender, animacy),
            Form::Ordinal => ordinal_stem(last),
        };
    }
    out
}

/// Kakoj padjezz i kakoje czislo dajet slovo koliczestvogo svojemu
/// suszczestvitjeljnomu (§6.1).
///
/// Russkij roditjeljnyj padjezz jedinstvjennogo czislogo po 2–4 jest okamjenjeloje
/// soglasovanije v **dvojstvjennom** czisli. S nastojaszczim dvojstvjennym czislom
/// pravilo sja nje uproszczajet: ono propadajet.
///
/// | czislitjeljnoje | upravljajet | primjer |
/// |---|---|---|
/// | `odin` | soglasujet sja, jedinstvjennoje czislo | `odin dom` |
/// | **`dva`** | **dvojstvjennoje czislo** | `dva doma` |
/// | `tri`, `czetyrje` | imjenitjeljnyj padjezz mnozzestvjennogo czislogo | `tri domy` |
/// | `pjatj` i boljsze | roditjeljnyj padjezz mnozzestvjennogo czislogo | `pjatj domov` |
///
/// `dva doma` jest imjenitjeljnyj padjezz **dvojstvjennogo** czislogo, i tak jest
/// bylo ot naczala. Iskljuczenijego 11–14 nje jest, i pravilogo posljednoj cifry
/// nje jest: pjatj i boljsze vsjegda trjebujut roditjeljnogo padjezzogo
/// mnozzestvjennogo czislogo, a kazzdoje czislo vtorogo djesjatokogo jest boljsze
/// pjati. Sostavnym czislitjeljnym upravljajet jego **posljednoje slovo**:
/// `dvadjesjat dva doma` (dvojstvjennoje czislo), `dvadjesjat pjatj domov`
/// (roditjeljnyj padjezz mnozzestvjennogo czislogo).
///
/// V kosvjennyh padjezzah czislitjeljnoje i suszczestvitjeljnoje sja prosto
/// soglasujetje: `s dvoma domoma` (`with two houses`), `s pjatiju domami`
/// (`with five houses`).
fn governs(count: u64) -> (Case, Number) {
    match (count % 100, count % 10) {
        // The teens are not counted by their last digit — there is no 11–14
        // exception in §6.1 because five and above always take the genitive
        // plural, and a teen is above five.
        (11..=19, _) => (Case::Genitive, Number::Plural),
        (_, 1) => (Case::Nominative, Number::Singular),
        (_, 2) => (Case::Nominative, Number::Dual),
        (_, 3 | 4) => (Case::Nominative, Number::Plural),
        _ => (Case::Genitive, Number::Plural),
    }
}

/// Koliczestvjennoje czislitjeljnoje (§6).
///
/// **Toljko posljednoje slovo** prinimajet prosimyj padjezz (§6.3):
/// `sto tridjesjat dva` dajet `sto tridjesjat dvu`.
///
/// Slova szkaly jesut suszczestvitjeljnyje. Koliczestvo upravljajet jimi (§6.1),
/// a koliczestvo, ravnoje odinomu, sja nje piszet, kak pri `sto` i `tysjacza`.
/// Toljko posljednoje slovo szkaly v konjeci czislitjeljnogo prinimajet
/// kosvjennyj padjezz, hranja czislo, kotoroje jest dalo koliczestvo:
/// `dvje tysjaczama`, no `dvje tysjaczi pjatiju`.
///
/// Nolj jest slovo, a nje otsutstvije slovov: `nolj`. Ono sja sklonjajet kak
/// mjagkoje slovo muzzskogo rodogo.
///
/// ```
/// use ruthenian_core::{numeral, Case, Gender::Masculine as M, Animacy::Inanimate as In};
/// use Case::*;
///
/// // 0–10
/// assert_eq!(numeral(0, Nominative, M, In), "nolj");
/// assert_eq!(numeral(4, Nominative, M, In), "czetyrje");
/// assert_eq!(numeral(10, Nominative, M, In), "djesjatj");
///
/// // one rule per rank
/// assert_eq!(numeral(15, Nominative, M, In), "pjatnadjesjat");
/// assert_eq!(numeral(20, Nominative, M, In), "dvadjesjat");
/// assert_eq!(numeral(40, Nominative, M, In), "czetyrjedjesjat");
/// assert_eq!(numeral(90, Nominative, M, In), "djevjatjdjesjat");
/// assert_eq!(numeral(200, Nominative, M, In), "dvjesto");
/// assert_eq!(numeral(500, Nominative, M, In), "pjatjsto");
///
/// // compounds are spaced, and the last word alone declines
/// assert_eq!(numeral(132, Nominative, M, In), "sto tridjesjat dva");
/// assert_eq!(numeral(25, Nominative, M, In), "dvadjesjat pjatj");
/// assert_eq!(numeral(25, Genitive, M, In), "dvadjesjat pjati");
///
/// // The dual accusative is nominative even for animates.
/// for g in ruthenian_core::Gender::ALL {
///     assert_eq!(numeral(2, Accusative, g, ruthenian_core::Animacy::Animate),
///                numeral(2, Nominative, g, In));
/// }
/// assert_eq!(numeral(2, Nominative, ruthenian_core::Gender::Feminine, In), "dvje");
///
/// // the scale words are nouns, governed by their count
/// assert_eq!(numeral(1_000, Nominative, M, In), "tysjacza");
/// assert_eq!(numeral(2_000, Nominative, M, In), "dvje tysjaczi"); // tysjacza is feminine
/// assert_eq!(numeral(5_000, Nominative, M, In), "pjatj tysjaczov");
/// assert_eq!(numeral(1_000_000, Nominative, M, In), "miljon");
/// assert_eq!(numeral(3_000_000, Nominative, M, In), "tri miljony");
/// ```
pub fn numeral(value: u64, case: Case, gender: Gender, animacy: Animacy) -> String {
    compose(value, Form::Cardinal(case, gender, animacy))
}

/// Forma posljednogo slovogo: padjezz ili osnova prilagatjeljnogo.
enum Form {
    /// Koliczestvjennoje czislitjeljnoje (§6.4).
    Cardinal(Case, Gender, Animacy),
    /// Porjadkovoje czislitjeljnoje (§6.5).
    Ordinal,
}

/// Obszczeje strojenije rozrjadov (§6.3). Do posljednogo slovogo forma
/// nje mjenjajet ni odinogo rozrjadogo.
fn compose(value: u64, form: Form) -> String {
    if value == 0 {
        return match form {
            Form::Cardinal(case, ..) => noun(UNITS[0], case, Number::Singular),
            Form::Ordinal => format!("{}ev", UNITS[0]),
        };
    }
    let mut words: Vec<String> = Vec::new();
    let mut rest = value;

    for (unit, name) in SCALES {
        let count = rest / unit;
        if count == 0 {
            continue;
        }
        rest %= unit;
        // `tysjacza` and `miljon` are nouns: the count governs them (§6.1), and
        // a count of exactly one is left implicit, as `sto` and `tysjacza` are.
        if count > 1 {
            words.extend(under_thousand(
                count,
                Form::Cardinal(Case::Nominative, scale_gender(name), Animacy::Inanimate),
            ));
        }
        let (governed, number) = governs(count);
        words.push(match (rest, &form) {
            (0, Form::Ordinal) => format!("{}n", name.trim_end_matches('a')),
            (0, Form::Cardinal(case, ..))
                if !matches!(case, Case::Nominative | Case::Vocative | Case::Accusative) =>
            {
                noun(name, *case, number)
            }
            _ => noun(name, governed, number),
        });
    }
    if rest > 0 {
        words.extend(under_thousand(rest, form));
    }
    words.join(" ")
}

/// `tysjacza` jest zzenskogo rodogo, potomu dva pjerjed jeju jest `dvje`. Kazzdoje
/// drugoje slovo szkaly jest muzzskogo rodogo.
fn scale_gender(name: &str) -> Gender {
    match name {
        "tysjacza" => Gender::Feminine,
        _ => Gender::Masculine,
    }
}

/// Sklonjajet odino slovo czislitjeljnogo (§6.4).
///
/// Sklonjenije kazzdogo slovogo sja czitajet po jego sobstvjennoj formi, toczno
/// kak §3.2 czitajet sklonjenije suszczestvitjeljnogo: slovo na `-o` jest slovo
/// srjednogo rodogo sklonjenijego II, a slovo na soglasnyj jest czislitjeljnoje
/// sklonjenijego III. Tak §6.4 govorit o kazzdom czislitjeljnom ot pjati.
///
/// **`odin`** sja sklonjajet **po mjestoimjennomu sklonjeniju** i soglasujet sja v
/// rodi, czisli i padjezzi: `odin dom`, `odina tysjacza`, `odinogo domogo`,
/// `odinoj zzeny`. Jego imjenitjeljnyj padjezz muzzskogo rodogo jest golaja
/// osnova, kak u `tot`.
///
/// Ranjsze §6.4 jest govoril: kak polnoje prilagatjeljnoje. No oba sklonjeniji
/// sja rozliczajetje v 13 okonczanijah iz 17 (§4.2), i obje formi primjerogo,
/// `odinogo` i `odinoj`, jestje mjezzdu czetyrjmi obszczimi. Potomu primjer
/// niczego nje jest rjeszal. Rjeszajet jaczejka imjenitjeljnogo padjezzogo
/// zzenskogo rodogo: polnoje prilagatjeljnoje by dalo `odinaja`, mjestoimjennoje
/// sklonjenije dajet `odina`, i russkij jazyk imjejet `одна` (`odina tysjacza`).
///
/// Osnova jest vjezdje `odin-`, a nje `odn-`: §3.9 jest ustranil bjeglyj glasnyj
/// v kazzdom slovi, i czislitjeljnoje nje jest iskljuczenije. Russkoje `одного`
/// protiv `один` jest toczno to czerjedovanije, kotorogo `son`/`sona` uzze nje
/// imjejet.
///
/// **`dva`** jest forma **dvojstvjennogo** czislogo i imjejet toljko okonczanija
/// dvojstvjennogo czislogo, prostyje imjennyje. Ono sja sklonjajet toczno kak
/// `dom` v dvojstvjennom czisli (`doma` / `domu` / `domoma`):
///
/// | | muzz./srjedn. | zzen. |
/// |---|---|---|
/// | imjenitjeljnyj / vinitjeljnyj | `dva` | `dvje` |
/// | roditjeljnyj / mjestnyj | `dvu` | `dvu` |
/// | datjeljnyj / tvoritjeljnyj / otlozznyj | `dvoma` | `dvoma` |
///
/// V dvojstvjennom czisli vinitjeljnyj padjezz jest ravnyj imjenitjeljnomu
/// i u oduszevljennogo slovogo (§3.7): `dva` ili `dvje`, a nje `dvu`.
///
/// `tri` i `czetyrje` sja sklonjajetje kak slova mnozzestvjennogo czislogo;
/// smotri [`plural_numeral`].
///
/// `sto` jest slovo srjednogo rodogo na `-o` i sja sklonjajet kak `okno`.
///
/// Kazzdoje drugoje slovo, to jest pjatj i boljsze, vtoryj djesjatok i djesjatoki,
/// jest czislitjeljnoje sklonjenijego III (§6.4); smotri [`third_declension`].
fn decline(word: &str, case: Case, gender: Gender, animacy: Animacy) -> String {
    use Case::*;
    match word {
        // §6.4 calls this "a long adjective", but the two declensions differ in
        // thirteen of seventeen endings and the forms §6.4 actually cites —
        // `odinogo`, `odinoj` — are among the four they share. The cell that
        // separates them is the feminine nominative: the long adjective gives
        // `odinaja`, the pronominal `odina`, and Russian has `одна`. So it is
        // the pronominal declension, as §5's own words take.
        //
        // The masculine nominative is the bare stem, the way `tot`'s is, and
        // the stem is `odin-` and not `odn-` — §3.9 left no fleeting vowel
        // anywhere, and a numeral is not an exception to it.
        "odin" => match (case, gender) {
            (Nominative | Vocative, Gender::Masculine) => "odin".to_string(),
            (Accusative, Gender::Masculine) if animacy == Animacy::Inanimate => "odin".to_string(),
            _ => crate::pronoun::pronominal(word, case, Number::Singular, gender, animacy),
        },
        // §6.4: `dva` is a dual form and takes the dual endings — the plain
        // nominal ones, so `dva` / `dvu` / `dvoma` exactly as `dom` has
        // `doma` / `domu` / `domoma`.
        "dva" => match case {
            Nominative | Vocative | Accusative if gender == Gender::Feminine => "dvje".to_string(),
            Nominative | Vocative | Accusative => word.to_string(),
            Genitive | Locative => "dvu".to_string(),
            _ => "dvoma".to_string(),
        },
        "tri" => plural_numeral("tri", "trj", case, animacy),
        "czetyrje" => plural_numeral("czetyrje", "czetyrj", case, animacy),
        // A hundred is a neuter in `-o`, so it declines as `okno` does.
        w if w.ends_with("sto") => noun(w, case, Number::Singular),
        // Everything else — five and up, and every teen and ten — is a
        // declension III numeral (§6.4), which is what the higher numerals were
        // in OCS and still behave like.
        other => third_declension(other, case),
    }
}

/// `tri` i `czetyrje` sja sklonjajetje kak slova mnozzestvjennogo czislogo (§6.4).
///
/// | | `tri` | `czetyrje` |
/// |---|---|---|
/// | imjenitjeljnyj | `tri` | `czetyrje` |
/// | roditjeljnyj / mjestnyj | `trjeh` | `czetyrjeh` |
/// | datjeljnyj | `trjem` | `czetyrjem` |
/// | tvoritjeljnyj | `trjemi` | `czetyrjmi` |
///
/// `nom` jest imjenitjeljnyj padjezz, `stem` jest osnova kosvjennyh padjezzov.
/// Otlozznyj padjezz jest ravnyj datjeljnomu (§3.1). Vinitjeljnyj padjezz
/// oduszevljennogo slovogo jest roditjeljnyj (§3.7). `czetyrjmi` protiv `trjemi`:
/// osnovy sja rozliczajut, kak v russkom `четырьмя` i `тремя`.
fn plural_numeral(nom: &str, stem: &str, case: Case, animacy: Animacy) -> String {
    use Case::*;
    match case {
        Nominative | Vocative => nom.to_string(),
        // §3.7: an animate accusative plural is the genitive.
        Accusative if animacy == Animacy::Inanimate => nom.to_string(),
        Genitive | Locative | Accusative => format!("{stem}eh"),
        Dative | Ablative => format!("{stem}em"),
        Instrumental => match stem {
            // `czetyrjmi` against `trjemi`: the stems differ, as Russian's
            // `четырьмя` and `тремя` do.
            "czetyrj" => "czetyrjmi".to_string(),
            _ => format!("{stem}emi"),
        },
    }
}

/// Sklonjenije III na sobstvjennoj osnovi czislitjeljnogo (§6.4, §3.6).
///
/// `pjatj` i boljsze sja sklonjajut kak suszczestvitjeljnyje **sklonjenijego III**
/// (`notczj`): `pjatj`, `pjati`, `pjati`, `pjatj`, `pjatiju`, `pjati`. Sje jest
/// unasljedovano: boljszije czislitjeljnyje jesut byli suszczestvitjeljnyje
/// zzenskogo rodogo s osnovoj na `i` v starocjerkovnoslavjanskom jazyci, i oni
/// sja jeszcze tak sklonjajut.
fn third_declension(nom: &str, case: Case) -> String {
    use Case::*;
    let stem = nom.strip_suffix('j').unwrap_or(nom);
    match case {
        Nominative | Accusative => nom.to_string(),
        Instrumental => format!("{stem}iju"),
        _ => format!("{stem}i"),
    }
}

/// **Osnova prilagatjeljnogo** dlja porjadkovogo czislitjeljnogo (§6.5).
///
/// Porjadkovyje czislitjeljnyje jesut prilagatjeljnyje, polnyje ili kratkije:
/// `pjervyj, vtoryj, trjetjyj, czetvjertyj, pjatyj, szestyj, sjedmyj, osmyj, djevjatyj, djesjatyj`;
/// `sotyj`, `tysjacznyj`.
///
/// Toljko posljednoje slovo dajet osnovu dlja [`crate::adjective`] ili
/// [`crate::short_adjective`]. Funkcija hranit pjerjed jeju ostaljnyje slova
/// bjez izmjenjenijego: `dvadjesjat pjerv`. Sklonjajet sja toljko `pjerv`.
///
/// `nolj` dajet `noljevyj` (russkoje `нулевой`). Ot pjati po djevjatjdjesjat
/// osnova jest koliczestvjennoje czislitjeljnoje bjez konczenogo `j`.
/// Vtoryj djesjatok hranit `nadjesjat` po §6.3: `odinnadjesjatyj`.
/// V sotnjah `sto` dajet `sot-`: `dvjesotyj`. Slovo szkaly dajet osnovu
/// suszczestvitjeljnogo s `-n-` (§8.3): `dvje tysjacznyj`, `tri miljonnyj`.
///
/// ```
/// use ruthenian_core::{ordinal, adjective, Case, Number, Gender, Animacy::Inanimate};
///
/// assert_eq!(ordinal(1), "pjerv");
/// assert_eq!(ordinal(2), "vtor");
/// assert_eq!(ordinal(3), "trjetj");
/// assert_eq!(ordinal(5), "pjat");
/// assert_eq!(ordinal(21), "dvadjesjat pjerv");
/// assert_eq!(ordinal(100), "sot");
/// assert_eq!(ordinal(2_000), "dvje tysjaczn");
/// assert_eq!(ordinal(3_000_000), "tri miljonn");
///
/// let long = adjective(&ordinal(5), Case::Nominative, Number::Singular,
///                      Gender::Masculine, Inanimate);
/// assert_eq!(long, "pjatyj");
/// ```
pub fn ordinal(value: u64) -> String {
    compose(value, Form::Ordinal)
}

/// Jest li `stem` osnova porjadkovogo czislitjeljnogo iz odinogo slovogo? Otvjet sja vyczisljajet
/// iz [`ordinal`]: spisokogo slovov njet.
///
/// ```
/// use ruthenian_core::is_ordinal;
/// assert!(is_ordinal("pjerv") && is_ordinal("trjetj") && is_ordinal("sot"));
/// assert!(!is_ordinal("dobr") && !is_ordinal("dvadjesjat pjerv"));
/// ```
pub fn is_ordinal(stem: &str) -> bool {
    let hundreds = (1..10).map(|n| n * 100);
    let scales = [1_000, 1_000_000, 1_000_000_000];
    let mut values = (0..20)
        .chain((20..100).step_by(10))
        .chain(hundreds)
        .chain(scales);
    values.any(|value| ordinal(value) == stem)
}

/// Suppljetivnyje osnovy pjervyh czetyrjeh porjadkovyh czislitjeljnyh (§6.5).
const ORDINAL_UNITS: [&str; 4] = ["pjerv", "vtor", "trjetj", "czetvjert"];

/// Porjadkovaja osnova posljednogo slovogo do tysjaczi (§6.5).
fn ordinal_stem(word: &str) -> String {
    for (unit, stem) in UNITS[1..].iter().zip(ORDINAL_UNITS) {
        if word == *unit {
            return stem.to_string();
        }
    }
    match word.strip_suffix("sto") {
        Some(prefix) => format!("{prefix}sot"),
        None => word.strip_suffix('j').unwrap_or(word).to_string(),
    }
}
