#![allow(unused_parens, unexpected_cfgs)]
//! Material Color Utilities in Rust: HCT color space, tonal palettes and dynamic color schemes – the
//! color system of Material 3, rule for rule as in Google's material-color-utilities
//! (https://github.com/material-foundation/material-color-utilities).
//!
//! Part of MaterialOS Kit. Based on the Rust port `material-colors` 0.5.0
//! (https://github.com/Aiving/material-colors, MIT OR Apache-2.0); reduced to what the kit needs:
//! no image quantization, scoring, theme builder, blending, serde or no_std backends, and no
//! third-party crates. The rules for all variants and spec versions stay complete, because Google's
//! dynamic color code shares them across variants.
#![warn(clippy::all, clippy::pedantic, clippy::nursery, clippy::cargo)]
#![allow(
    // pedantic lints
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names,
    clippy::module_name_repetitions,
    clippy::must_use_candidate,
    clippy::unreadable_literal,
    clippy::used_underscore_binding,
    clippy::similar_names,
    clippy::unnecessary_wraps,
    // pedantic lints for later
    clippy::doc_markdown,
    clippy::too_many_lines,
    clippy::missing_panics_doc,
    clippy::missing_errors_doc,
    clippy::implicit_hasher,  // we use ahash on Scheme
    // nursery lints for later
    clippy::while_float,
    clippy::cognitive_complexity,
    clippy::derive_ord_xor_partial_ord,
)]

extern crate alloc;

pub mod color;
pub mod contrast;
pub mod dislike;
pub mod dynamic_color;
pub mod error;
pub mod hct;
pub mod palette;
pub mod scheme;
pub mod temperature;
pub mod utils;

pub use error::Error;
