//! Dictionary-independent tools for Ruthenian. All operations are local and deterministic.
#![forbid(unsafe_code)]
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
pub mod prost_slovo;
pub use prost_slovo::*;
pub mod en_to_qru;
pub use en_to_qru::*;
