//! Diachronic and synchronic phonology, `sound-law` compilers, loanword
//! adaptation, commuting-square projections, East Slavic orthography, and
//! live sound-law playground for Ruthenian (`docs/RUTHENIAN.md` §2, §7.11, §12.3).
//!
//! All library code is `#![forbid(unsafe_code)]`, panic-free, 100% deterministic
//! (`BTreeMap`/`BTreeSet` only, no `HashMap`, no system clock/OS randomness),
//! and WASM-compatible (zero `std::fs` usage).

#![forbid(unsafe_code)]

pub mod commuting;
pub mod east_slavic_ortho;
pub mod loans;
pub mod ocs_doublet;
pub mod phonetics;
pub mod playground;
pub mod psl;

pub use commuting::{
    levenshtein_chars, normalize_cyrillic_for_compare, project_to_polish_approx,
    project_to_russian, project_to_ukrainian, project_trace_to_russian, project_trace_to_ukrainian,
};
pub use east_slavic_ortho::{
    RoundTripReport, be_to_ruthenian, ruthenian_to_be, ruthenian_to_uk, uk_to_ruthenian,
    verify_be_round_trip, verify_uk_round_trip,
};
pub use loans::{
    LoanAdaptation, LoanDeclension, LoanGender, adapt_greek, adapt_latin, adapt_modern_ipa,
    adapt_sanskrit,
};
pub use ocs_doublet::{DoubletResult, generate_ocs_doublet, is_eligible_for_ocs_doublet};
pub use phonetics::{
    IpaTranscription, NonceWord, PhonemeStats, PhonotacticReport, generate_nonce_words,
    phoneme_stats, syllabify, to_ipa, validate_phonotactics,
};
pub use playground::{PlaygroundOutput, PlaygroundWordResult, run_custom_rules};
pub use psl::{
    DerivationStep, DerivationTrace, PslOverride, derive_psl, derive_psl_mechanical, normalize_psl,
    psl_overrides, psl_program,
};

/// Check that every character in `s` belongs to the valid Ruthenian ASCII
/// alphabet (§2.1: `a`–`z` excluding `q`, `w`, `x`, plus `'`, `-`, and spaces).
pub fn is_valid_ruthenian_ascii(s: &str) -> bool {
    s.chars().all(|c| {
        if c == '\'' || c == '-' || c == ' ' {
            true
        } else if c.is_ascii_alphabetic() {
            !matches!(c.to_ascii_lowercase(), 'q' | 'w' | 'x')
        } else {
            false
        }
    })
}
