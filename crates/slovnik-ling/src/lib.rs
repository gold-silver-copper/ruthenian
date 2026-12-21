//! Orudija dlja rusinskogo jazykogo, njezavisimy ot slovarja: razbor formy
//! ([`analyze`]), slovoobrazovanije ([`derive`]), sintaksis ([`syntax`]),
//! pjerjevod ([`mt`], [`en_to_qru`]) i sczet po tjekstu ([`analytics`]).
//! Kazzdoje djejstvije jest mjestno i djetjerminirovano.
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
pub mod analyze;
pub use analyze::*;
pub mod mt;
pub use mt::*;
pub mod syntax;
pub use syntax::*;
pub mod derive;
pub use derive::*;
pub mod analytics;
pub use analytics::*;
pub mod en_to_qru;
pub use en_to_qru::*;
