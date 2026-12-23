//! Korjenjy: jedinstvjennyje dannyje jazykogo.
use std::sync::LazyLock;

/// Czastj rjeczi, jaku mozzet imjetj slovo, sozdano iz korjenjego.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Pos {
    /// Suszczestvitjeljnoje.
    Noun,
    /// Glagol.
    Verb,
    /// Prilagatjeljnoje.
    Adjective,
    /// Narjeczije.
    Adverb,
}

/// Odin korjenj.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Root {
    /// Prostoje slovo korjenjego v citatnoj formi.
    pub form: &'static str,
    /// Czastj rjeczi prostogo slovogo.
    pub pos: Pos,
    /// Korotk anglijskij smysl.
    pub gloss: &'static str,
    /// Stupjenj jasnosti: 1 jest jadro.
    pub tier: u8,
    /// Praslavjanskoje slovo. Jim sja rozliczajut odinaki korjenjy.
    pub etymon: &'static str,
}

/// Vsje korjenjy biblioteky.
pub fn roots() -> &'static [Root] {
    static ROOTS: LazyLock<Vec<Root>> = LazyLock::new(|| {
        include_str!("roots.tsv")
            .lines()
            .filter_map(|line| {
                let mut cells = line.split('\t');
                Some(Root {
                    form: cells.next()?,
                    pos: match cells.next()? {
                        "verb" => Pos::Verb,
                        "adj" => Pos::Adjective,
                        _ => Pos::Noun,
                    },
                    gloss: cells.next()?,
                    tier: cells.next()?.parse().ok()?,
                    etymon: cells.next()?,
                })
            })
            .collect()
    });
    &ROOTS
}
