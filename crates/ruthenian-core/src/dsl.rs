//! Zapisj, kotoroj jest napisana grammatika.
//!
//! Fonologiczeskije pravila sja tu objavljajut v zapisi pjerjepisyvanijego
//! `SPE`, `A → B / C _ D`: `A` sja stanovit `B`, kogda `C` stojit pjerjed jim i
//! `D` za jim. To jest obycznyj sposob pisatj takije pravila ot knigi
//! `The Sound Pattern of English` (1968). Makrosy nizze pozvoljajut ishodnomu
//! kodu `Rust` *bytj* toj zapisiju. Potomu pravilo sja czitajet tak, kak jego
//! stavit §3.8, i dvuurovnjevyje orudija kompjutjernoj morfologijy (`lexc`,
//! `twolc`) by uznali jego vid.
//!
//! Dva makrosa, dva vida:
//!
//! - [`rewrites!`] — uporjadoczenyje pravila na **szovi**: oni pjerjepisyvajut
//!   naczalo okonczanijego po posljednoj bukvi osnovy: `"y" => "i" / [k g h] _ ;`
//! - [`letters!`] — njeuporjadoczenyje sootvjetstvija bukvov na **kraji
//!   osnovy**: `k => cz`, palatalizacijy i czeredovanija nastojaszczej osnovy.
//!
//! Objavljenija jesut konstanty, a nje sozdanyj kod. Odin interprjetator v
//! `spelling.rs` primjenjajet spisok [`Rewrite`] po porjadoku. Tak porjadok
//! jest fakt o spisoci, a nje o rjadi blokov `if` v funkciji. V tom jest
//! glavnyj smysl: pravilo 1 i pravilo 2 iz §3.8 zavisitje ot porjadoka, a
//! porjadok, skrytyj v upravljeniji, jest njevidim, poka nje navrjedit.

/// Odno pjerjepisyvanije na szovi osnovy i okonczanijego.
///
/// Objavljajet sja kak `FROM => TO / [CLASS] _ ;` — ili `/ [CLASS] _ V ;`,
/// kogda pravilo djejstvujet toljko tam, kdje za pjerjepisanoj bukvoj stojit
/// glasnyj. Tak sja skoljzjaszczij `j` rozliczajet ot `j`, kotoryj jest
/// mjagkij znak (§3.8, pravilo 2).
#[derive(Debug, Clone, Copy)]
pub struct Rewrite {
    /// S czem sja okonczanije dolzzno naczinatj.
    pub from: &'static str,
    /// To, czto zamjenjajet naczalo okonczanijego.
    pub to: &'static str,
    /// Posljednyje bukvy osnovy, kotoryje zapuskajut pravilo. Oni sja sravnivajut
    /// kak **bukvy**, s uczetom digrafov, nikogda kak otdjeljnyje znaki.
    pub after: &'static [&'static str],
    /// Ograniczivajet pravilo sluczajem, kogda `from` stojit prjamo pjerjed
    /// glasnym.
    pub only_before_vowel: bool,
}

/// Objavljajet uporjadoczenyj spisok pjerjepisyvanijev na szovi v zapisi
/// `SPE`.
///
/// ```text
/// rewrites! {
///     pub const SEAM = [
///         "j" => ""  / [zz sz cz szcz] _ V ;
///         "y" => "i" / [k g h zz sz cz szcz] _ ;
///     ];
/// }
/// ```
///
/// **Porjadok spisokogo jest porjadok primjenjenijego.** Pravilo, vyvod
/// kotorogo pitajet sljedujuszczeje pravilo, dolzzno stojatj pjerjed jim, i
/// pjerjestavitj dva zavisimaja pravili znaczit izmjenitj jazyk. Potomu porjadok
/// stojit v objavljeniji, kotoroje pokazyvajet `diff`, s primjerom v
/// `spelling.rs`.
macro_rules! rewrites {
    (
        $(#[$meta:meta])*
        pub const $name:ident = [
            $( $from:literal => $to:literal / [ $($class:ident)+ ] _ $($v:ident)? ; )+
        ];
    ) => {
        $(#[$meta])*
        pub const $name: &[$crate::dsl::Rewrite] = &[
            $(
                $crate::dsl::Rewrite {
                    from: $from,
                    to: $to,
                    after: &[ $( stringify!($class) ),+ ],
                    only_before_vowel: $crate::dsl::rewrites!(@vowel $($v)?),
                }
            ),+
        ];
    };
    (@vowel V) => { true };
    (@vowel) => { false };
    (@vowel $other:ident) => {
        compile_error!("after `_` only `V` (before a vowel) is meaningful")
    };
}

/// Objavljajet sootvjetstvija bukvov — pary `k => cz`, kotoryje sja
/// primjenjajut k posljednoj bukvi osnovy.
///
/// ```text
/// letters! {
///     /// §2.4 — the first palatalization.
///     pub const FIRST = [ k => cz, g => zz, h => sz, c => cz ];
/// }
/// ```
///
/// Sootvjetstvije **nje** jest uporjadoczeno tak, kak [`rewrites!`]: k dannoj
/// osnovi podhodit nje boljeje odnoj pary. Iskljuczenije: kdje odin istocznik
/// jest konjec drugogo, dlinnjejszij dolzzen stojatj pjervym (`ov` pjerjed `v`
/// v czeredovanijah).
macro_rules! letters {
    (
        $(
            $(#[$meta:meta])*
            pub const $name:ident = [ $( $from:ident => $to:ident ),+ $(,)? ];
        )+
    ) => {
        $(
            $(#[$meta])*
            pub const $name: &[(&str, &str)] = &[
                $( (stringify!($from), stringify!($to)) ),+
            ];
        )+
    };
}

pub(crate) use letters;
pub(crate) use rewrites;

/// Tablica okonczanijev odnogo sklonjenijego: jaczejka dlja kazzdoj pary
/// (padjezz, czislo), do kotoroj dohodit rozrjeszenije sinkretizma, i `None`
/// tam, kdje ono nje dohodit.
///
/// Jaczejka `None` jest **utvjerzzdjenije** — *rozrjeszenije nikogda nje
/// posylajet sjego padjezzogo sjuda*. Provjerka `paradigm_totality` djelajet to
/// utvjerzzdjenije provjerjenym, a nje toljko ozzidajemym: ona provodit
/// kazzdoje grammaticzeskoje soczetanije czerjez otkrytyj `API` i padajet,
/// jesli hotja by odno popadajet na pustuju jaczejku.
pub struct Paradigm {
    /// Stolbjec jedinstvjennogo czislogo.
    pub sg: &'static [(crate::grammar::Case, Cell)],
    /// Stolbjec dvojstvjennogo czislogo.
    pub du: &'static [(crate::grammar::Case, Cell)],
    /// Stolbjec mnozzestvjennogo czislogo.
    pub pl: &'static [(crate::grammar::Case, Cell)],
}

/// Okonczanije i palatalizacija, kotoruju ono zapuskajet, ili `None` dlja
/// njedostizzimoj jaczejki.
pub type Cell = Option<(&'static str, crate::spelling::Palatal)>;

impl Paradigm {
    /// Jaczejka dlja **rozrjeszenogo** padjezzogo. Vyzyvajuszczij snaczala
    /// rozrjeszajet sinkretizm §3.1 i §3.7, potomu tablica hranit toljko rozlicznyje
    /// formy.
    pub(crate) fn cell(
        &self,
        case: crate::grammar::Case,
        number: crate::grammar::Number,
    ) -> Option<(&'static str, crate::spelling::Palatal)> {
        use crate::grammar::Number;
        let column = match number {
            Number::Singular => self.sg,
            Number::Dual => self.du,
            Number::Plural => self.pl,
        };
        column
            .iter()
            .find(|(c, _)| *c == case)
            .and_then(|(_, cell)| *cell)
    }
}

/// Objavljajet tablicy okonczanijev v tom zze vidi, v kotorom jih pjeczatajut
/// §3.3–§3.6: stroka dlja padjezzogo, stolbjec dlja czislogo.
///
/// ```text
/// paradigm! {
///     /// §3.3 — declension II masculine.
///     pub const II_MASCULINE = [
///         //   singular       dual     plural
///         nom: "",             "a",    "y";
///         voc: (First "je"),   -,      -;
///         ...
///     ];
/// }
/// ```
///
/// Jaczejka jest stroka okonczanijego, ili `(Palatalization "ending")`, jesli
/// okonczanije zapuskajet palatalizaciju, ili `-`, jesli rozrjeszenije padjezzov
/// do jaczejki nikogda nje dohodit.
macro_rules! paradigm {
    (
        $(
            $(#[$meta:meta])*
            pub const $name:ident = [
                $( $case:ident : $sg:tt , $du:tt , $pl:tt ; )+
            ];
        )+
    ) => {
        $(
            $(#[$meta])*
            pub(crate) const $name: $crate::dsl::Paradigm = $crate::dsl::Paradigm {
                sg: &[ $( ($crate::dsl::paradigm!(@case $case), $crate::dsl::paradigm!(@cell $sg)) ),+ ],
                du: &[ $( ($crate::dsl::paradigm!(@case $case), $crate::dsl::paradigm!(@cell $du)) ),+ ],
                pl: &[ $( ($crate::dsl::paradigm!(@case $case), $crate::dsl::paradigm!(@cell $pl)) ),+ ],
            };
        )+
    };
    (@case nom) => { $crate::grammar::Case::Nominative };
    (@case voc) => { $crate::grammar::Case::Vocative };
    (@case acc) => { $crate::grammar::Case::Accusative };
    (@case gen) => { $crate::grammar::Case::Genitive };
    (@case abl) => { $crate::grammar::Case::Ablative };
    (@case dat) => { $crate::grammar::Case::Dative };
    (@case ins) => { $crate::grammar::Case::Instrumental };
    (@case loc) => { $crate::grammar::Case::Locative };
    (@cell -) => { None };
    (@cell $end:literal) => { Some(($end, $crate::spelling::Palatal::None)) };
    (@cell ( $pal:ident $end:literal )) => {
        Some(($end, $crate::spelling::Palatal::$pal))
    };
}

pub(crate) use paradigm;

/// Nahodit stroku s kljuczem `key` i vozvraszczajet jaczejku iz stolbjeca
/// `col`. `None` znaczit, czto stroka nje suszczestvujet ili czto jaczejka jest
/// `-`; dlja kazzdoj tablicy provjerka dokazyvajet, czto dostizzimyje zaprosy
/// takogo otvjeta nikogda nje vidjat.
pub(crate) fn lookup<K: PartialEq, const N: usize>(
    rows: &'static [(K, [Cell; N])],
    key: K,
    col: usize,
) -> Option<(&'static str, crate::spelling::Palatal)> {
    rows.iter()
        .find(|(k, _)| *k == key)
        .and_then(|(_, cells)| cells[col])
}

/// Objavljajet obszczuju tablicu okonczanijev — ljuboj kljucz stroki, ljuboje
/// czislo stolbjecov.
///
/// [`paradigm!`] jest czastnyj sluczaj v vidi suszczestvitjeljnogo. Sjej makros
/// sluzzit vidam, kotoryje nje jesut padjezz na czislo: polnoje
/// prilagatjeljnoje (stroka padjezzogo, pjatj stolbjecov soglasovanijego) i
/// njeproszedszeje vrjemja glagologo (stroka licogo i czislogo, odin stolbjec
/// na kazzdoje sprjazzenije).
///
/// ```text
/// table! {
///     pub const NON_PAST: [(Person, Number); 2] = [
///         //                              1st       2nd
///         (Person::Second, Number::Singular) => "jesz", "isz";
///     ];
/// }
/// ```
macro_rules! table {
    (
        $(#[$meta:meta])*
        pub const $name:ident : [$key:ty ; $n:tt] = [
            $( $k:expr => $( $cell:tt ),+ ; )+
        ];
    ) => {
        $(#[$meta])*
        pub(crate) const $name: &[($key, [$crate::dsl::Cell; $n])] = &[
            $( ($k, [ $( $crate::dsl::table!(@cell $cell) ),+ ]) ),+
        ];
    };
    (@cell -) => { None };
    (@cell $end:literal) => { Some(($end, $crate::spelling::Palatal::None)) };
    (@cell ( $pal:ident $end:literal )) => {
        Some(($end, $crate::spelling::Palatal::$pal))
    };
}

pub(crate) use table;
