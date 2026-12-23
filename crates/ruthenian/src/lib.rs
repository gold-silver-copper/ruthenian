//! Rusinskij jazyk iz korjenjev: slova, formy, smysl i prjedlozzenija.
#![forbid(unsafe_code)]

/// Affiksy i jih smysl.
pub mod affix;
/// Vid glagologo i jego para.
pub mod aspect;
/// Sjetka mjestoimjennyh slovov.
pub mod closed;
/// Anglijskije okonczanija.
pub mod english;
/// Smysl.
pub mod meaning;
/// Zapis drjeva po-rusinskomu i po-anglijskomu.
pub mod notation;
/// Cztjenije tjekstogo.
pub mod parse;
/// Korjenjy.
pub mod root;
/// Rjeszenije prjedlozzenijego.
pub mod solve;
/// Drjevo prjedlozzenijego.
pub mod tree;
/// Drjevo slovogo.
pub mod word;

pub use affix::{AFFIXES, Affix, Sense};
pub use aspect::Aspect;
pub use closed::{Closed, closed};
pub use meaning::Meaning;
pub use notation::{Input, Notation, write, write_out};
pub use parse::{Reading, parse};
pub use root::{Pos, Root, roots, today};
pub use solve::{Ambiguity, Clash, Reason, Solved, solve};
pub use tree::{Clause, Link, Phrase, Relation, Time, Who};
pub use word::{Class, Word, plain, read, read_from};
