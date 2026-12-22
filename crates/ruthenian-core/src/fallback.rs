//! Objavljenyje zamjeny, i jedinstvjennoje mjesto, kdje jest vozmozzno vvesti
//! novuju.
//!
//! Zakon 4: **kazzdaja funkcija jest polna, i kazzdaja zamjena jest
//! objavljena.** Funkcija jest polna, kogda ona vozvraszczajet stroku dlja
//! kazzdogo vhodogo. Kdje jazyk nje imjejet formy dlja jaczejki, funkcija
//! vozvraszczajet *nazvanuju* zamjenu iz sjega modulja — nikogda njeopisanuju
//! dogadku i nikogda pustotu.
//!
//! Dobavitj zamjenu znaczit dobavitj tu funkciju, stroku v tablicu polnoty v
//! `DIRECTION.md` i tjest, kotoryj ju vyzyvajet. Provjerka
//! `every_fallback_exercised` padajet, jesli takij tjest nje suszczestvujet.
//! Potomu nje jest vozmozzno vvesti zamjenu tiho.
//!
//! # Polnyj spisok
//!
//! | Vyzov | Vozvraszczajet | Poczemu |
//! |---|---|---|
//! | `reflexive(Nominative)` | `sjebja` | §5.2 nje davajet vozvratnomu mjestoimjeniju imjenitjeljnogo padjezzogo: ono nikogda nje jest podljezzaszczeje. Na jego mjesti stojit citatnaja forma. |
//! | `imperative(w, First \| Third, Singular)` | nastojaszczeje vrjemja, izjavitjeljnoje naklonjenije | §7.10 stroit sji formy opisatjeljno; to jest forma, k kotoroj sja prisojedinjajet czastica. |
//! | `pronoun(_, _, _, Vocative)` | imjenitjeljnyj padjezz | Tablica §5.1 nje imjejet stroki zvatjeljnogo padjezzogo; po pravilu §3.1 na jego mjesti stojit imjenitjeljnyj. |
//! | `clitic_reflexive` kromje vinitjeljnogo i datjeljnogo padjezzogo | polnoje vozvratnoje mjestoimjenije | §5.2 davajet `sja` i `si` i niczego boljsze. |
//! | `clitic_pronoun` kromje jaczejkov iz §5.1a | polnaja forma | §5.1a davajet klitiki dlja vinitjeljnogo i datjeljnogo padjezzogo, v jedinstvjennom i mnozzestvjennom czisli. Klitiki dvojstvjennogo czislogo nje suszczestvujut. |
//! | priczastija nastojaszczego vrjemjy, djejepriczastije nastojaszczego vrjemjy i stradatjeljnoje priczastije proszedszego vrjemjy ot `bytj` | [`ABSENT`] | Svjazka nje imjejet tjeh formov (§7.9, §7.12). |
//! | ljubaja funkcija, jesli citatnaja forma nje jest czitajema | [`UNREADABLE`] | Smotri nizze. |
//!
//! # Njeczitajemaja citatnaja forma
//!
//! Citatnaja forma, kotoroj `ruthenian-orthography` nje czitajet — `""`,
//! `"'"`, `"дом"`, `"x'y'z"` — nje imjejet osnovy dlja sklonjenijego, a signatury
//! vozvraszczajut `String`. Kazzdaja funkcija vozvraszczajet [`UNREADABLE`]
//! dlja takogo vhodogo, odinakovo, cztoby vyzyvajuszczij nje prinjal oszibki
//! odnoj czasti rjeczi za vyvod drugoj.
//!
//! Ona namjerjenno **nje** jest pohozza na rusinskoje slovo: vyzyvajuszczij,
//! kotoryj ju propuskajet, poluczajet vidnyj znak, a nje to, czto sja czitajet
//! kak forma.

/// Citatnaja forma jest czitajema, no jaczejka nje suszczestvujet (§7.12).
/// Znak `-` nje jest ni slovo, ni znak oszibki [`UNREADABLE`].
pub const ABSENT: &str = "-";

/// To, czto kazzdaja funkcija vozvraszczajet dlja citatnoj formy, kotoroj
/// orfografija nje czitajet.
///
/// To nje jest slovo: `?` sovsjem nje vhodit v rusinskij alfavit (§2.1),
/// potomu ono nikogda nje sovpadajet s nastojaszczej formoj.
pub const UNREADABLE: &str = "?";

/// Istina, kogda forma jest zamjena dlja njeczitajemoj citatnoj formy, a nje
/// slovo.
///
/// ```
/// use ruthenian_core::{noun, Case, Number};
/// use ruthenian_core::fallback::is_unreadable;
///
/// assert!(is_unreadable(&noun("", Case::Nominative, Number::Singular)));
/// assert!(is_unreadable(&noun("дом", Case::Nominative, Number::Singular)));
/// assert!(!is_unreadable(&noun("dom", Case::Nominative, Number::Singular)));
/// ```
pub fn is_unreadable(form: &str) -> bool {
    form == UNREADABLE
}
