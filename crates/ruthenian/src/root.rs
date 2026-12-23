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
    /// Drugije obyczny smysly, czerjez `;`: `svjet` jest i `light`, i `world`.
    pub also: &'static str,
    /// Stupjenj jasnosti: 1 jest jadro.
    pub tier: u8,
    /// Praslavjanskoje slovo. Jim sja rozliczajut odinaki korjenjy.
    pub etymon: &'static str,
}

impl Root {
    /// Obycznoje slovo: ono zzivet vo vsjeh trjeh vostocznoslavjanskih jazycih.
    pub fn is_common(&self) -> bool {
        self.tier < 3
    }

    /// Vsje obyczny smysly, pjervyj jest glavn.
    pub fn glosses(&self) -> impl Iterator<Item = &'static str> {
        std::iter::once(self.gloss).chain(self.also.split(';').filter(|s| !s.is_empty()))
    }
}

/// Slova, jih biblioteka strojit sama, s jih sjegodnjesznjim smyslom: forma, czastj rjeczi, smysl.
///
/// Gramatika jih nje trjebujet: jih tolkovanije jest bukvaljno. Tut jest to, czto zakony nje znajut.
pub fn today() -> &'static [(&'static str, Pos, &'static str)] {
    static TODAY: LazyLock<Vec<(&'static str, Pos, &'static str)>> = LazyLock::new(|| {
        include_str!("today.tsv")
            .lines()
            .filter_map(|line| {
                let mut cells = line.split('\t');
                let (form, pos, gloss) = (cells.next()?, cells.next()?, cells.next()?);
                let pos = match pos {
                    "verb" => Pos::Verb,
                    "adj" => Pos::Adjective,
                    "adv" => Pos::Adverb,
                    _ => Pos::Noun,
                };
                Some((form, pos, gloss))
            })
            .collect()
    });
    &TODAY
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
                        "adv" => Pos::Adverb,
                        _ => Pos::Noun,
                    },
                    gloss: cells.next()?,
                    tier: cells.next()?.parse().ok()?,
                    etymon: cells.next()?,
                    also: cells.next().unwrap_or_default(),
                })
            })
            .collect()
    });
    &ROOTS
}
