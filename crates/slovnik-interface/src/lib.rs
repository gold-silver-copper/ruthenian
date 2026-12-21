//! Intjerfjejs sajta Slovnik kak dannyje, vyvedjennyje po pravilam jazykogo.
//!
//! Kazzdoje slovo intjerfjejsogo jest objavljeno odin raz v [`lemmas`] s jego
//! istocznikom (praslavjanskij etimon, knizznyj dubljet §2.6a, zaimstvovanije
//! ili proizvodnoje slovo). Kazzdaja stroka v [`catalog`] jest fraza iz
//! [`phrase`], gdji sklonjenije, soglasovanije i upravljenije vypolnjajet
//! sam dvizzok `ruthenian_core` i `slovnik_ling`.

#![forbid(unsafe_code)]
#![cfg_attr(not(test), deny(missing_docs, clippy::missing_docs_in_private_items))]

/// Katalog strok intjerfjejsogo, marszrutov i struktura `ui_qru.json`.
pub mod catalog;
/// Slovarj objavljenyh slovov intjerfjejsogo i jih vyvod iz istocznikov.
pub mod lemmas;
/// Grammaticzeskoje postrojenije fraz s soglasovanijem i upravljenijem.
pub mod phrase;

pub use catalog::{
    ROUTE_ALIAS_SPECS, STRINGS, StringSpec, UiQruCatalog, build_ui_qru_catalog, generate_strings,
    render_strings_json,
};
pub use lemmas::{
    LEMMAS, LemmaId, LemmaPos, LemmaSpec, Mark, ParticipleKind, ResolvedLemma, SlovnikLexicon,
    Source, all_lemmas, find_spec, resolve_lemma,
};
pub use phrase::{
    AbbrevSpec, AdjMod, AdjStyle, Cap, DECLARED_TOKENS, Det, Head, Np, NumSpec, Part, PronKind,
    Token, VerbForm, numeral_governs, render_phrase,
};
