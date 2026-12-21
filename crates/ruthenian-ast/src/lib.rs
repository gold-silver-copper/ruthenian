//! Drjevo rusinskoj rjeczi: ot slovarjogo do stihogo.
#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(missing_docs, clippy::missing_docs_in_private_items))]
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic
    )
)]

/// Diagnosticzeskij kornjeslov.
pub mod kornjeslov;
/// Slovarj i upravljenije.
pub mod lexicon;
/// Ritm stihogo.
pub mod meter;
/// Poisk primjerov.
pub mod optics;
/// Czitaljnja cjelyh tjekstov.
pub mod reader;
/// Soglasovanije i zapisj.
pub mod realize;
/// Obrazcy rjeczi.
pub mod showcase;
/// Strojenije prjedlozzenijego.
pub mod syntax;

pub use kornjeslov::*;
pub use lexicon::*;
pub use meter::*;
pub use optics::*;
pub use reader::*;
pub use realize::*;
pub use ruthenian_core::{Animacy, Case, Gender, Number, Person};
pub use showcase::*;
pub use slovnik_ling::Pos;
pub use syntax::*;

/// Imjena priznakov iz `ruthenian_core` v zapisi `serde`.
mod feature {
    use super::*;
    use serde::{Deserialize, Deserializer, Serializer, de::Error};
    use std::fmt::Debug;
    /// Zamknutyj spisok znaczenijev.
    pub trait Feature: Copy + Debug + 'static {
        /// Vsje dopustimyje znaczenija.
        const VALUES: &'static [Self];
    }
    impl Feature for Case {
        const VALUES: &'static [Self] = &Self::ALL;
    }
    impl Feature for Animacy {
        const VALUES: &'static [Self] = &Self::ALL;
    }
    impl Feature for Number {
        const VALUES: &'static [Self] = &Self::ALL;
    }
    impl Feature for Person {
        const VALUES: &'static [Self] = &Self::ALL;
    }
    impl Feature for Gender {
        const VALUES: &'static [Self] = &Self::ALL;
    }
    impl Feature for Pos {
        const VALUES: &'static [Self] = &[
            Self::Noun,
            Self::Adjective,
            Self::Verb,
            Self::Pronoun,
            Self::Numeral,
            Self::Adverb,
            Self::Preposition,
            Self::Particle,
            Self::Conjunction,
            Self::Other,
        ];
    }
    /// Nahodit priznak po imjeni.
    fn parse<T: Feature, E: Error>(s: String) -> Result<T, E> {
        T::VALUES
            .iter()
            .copied()
            .find(|v| format!("{v:?}").eq_ignore_ascii_case(&s))
            .ok_or_else(|| E::custom(format!("Njeizvjestnyj priznak: {s}")))
    }
    /// Czitajet imja.
    pub fn deserialize<'de, T: Feature, D: Deserializer<'de>>(d: D) -> Result<T, D::Error> {
        parse(String::deserialize(d)?)
    }
    /// Piszet imja.
    pub fn serialize<T: Feature, S: Serializer>(v: &T, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(&format_args!("{v:?}"))
    }
    /// Priznak ili jego otsutstvije.
    pub mod optional {
        use super::*;
        /// Czitajet priznak.
        pub fn deserialize<'de, T: Feature, D: Deserializer<'de>>(
            d: D,
        ) -> Result<Option<T>, D::Error> {
            Option::<String>::deserialize(d)?.map(parse).transpose()
        }
        /// Piszet priznak.
        pub fn serialize<T: Feature, S: Serializer>(
            v: &Option<T>,
            s: S,
        ) -> Result<S::Ok, S::Error> {
            match v {
                Some(x) => s.serialize_some(&format!("{x:?}")),
                None => s.serialize_none(),
            }
        }
    }
}
