//! Stateless Slovnik JSON API, shared by Rust and the browser.
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic
    )
)]

#[cfg(target_arch = "wasm32")]
mod ffi;
mod router;
pub use router::dispatch_json;

#[cfg(test)]
mod tests;
