//! Machine file formats as pure functions: a typed job in, the bytes or text of one machine's
//! format out (and, for embroidery, back in). Four families: `gcode` (CNC G-code dialects and
//! canonical RS274/NGC text), `laser` (laser G-code), `plotter` (HPGL, GP-GL, `CutcutGo` G-code,
//! DXF R12, Design Space SVG) and `embroidery` (DST, JEF, EXP, PES, VP3, XXX, U01).
//!
//! No filesystem, network, clock or threads; the caller passes everything in. The crate was built
//! inside <https://github.com/curvyo/curvyo>, so many doc comments cite that repository's ADRs,
//! specs and criteria; the README says how to read them.

#![forbid(unsafe_code)]
#![cfg_attr(
    test,
    allow(clippy::unwrap_used, clippy::expect_used, clippy::float_cmp)
)]

pub mod embroidery;
pub mod gcode;
pub mod laser;
pub mod plotter;
pub mod units;

/// The crate's version: equal to its release tag without the `v` (S1-C38).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Compiles and runs the README's usage sketch as a doc test.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
