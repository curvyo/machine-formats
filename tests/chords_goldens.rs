//! Helical arcs written as `G1` chords (ADR vtqk of the Curvyo repository: the same bytes on every
//! system): one canonical program with helixes of several radii and sweeps, translated to every
//! dialect that cuts a helix into chords and compared with `tests/fixtures/chords/helix.<key>.gcode`.
//! The chord points and the chord count come from `libm`, so the files hold on native and in wasm
//! (the wasm run is the same file in Node). `CURVYO_UPDATE_GOLDEN=1` rewrites the files natively;
//! review the diff.

#![allow(clippy::unwrap_used, missing_docs)]

use machine_formats_core::gcode::canonical::{Facts, Setup, parse, write_dialect};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen_test::wasm_bindgen_test as test;

const INPUT: &str = include_str!("fixtures/chords/helix.ngc");

type Golden = (&'static str, &'static str);

const GOLDENS: [Golden; 7] = [
    (
        "duet",
        include_str!("fixtures/chords/helix.mill-duet.gcode"),
    ),
    (
        "mach3",
        include_str!("fixtures/chords/helix.mill-mach3.gcode"),
    ),
    (
        "mach4",
        include_str!("fixtures/chords/helix.mill-mach4.gcode"),
    ),
    (
        "smoothie",
        include_str!("fixtures/chords/helix.mill-smoothie.gcode"),
    ),
    (
        "uccnc",
        include_str!("fixtures/chords/helix.mill-uccnc.gcode"),
    ),
    (
        "masso",
        include_str!("fixtures/chords/helix.mill-masso.gcode"),
    ),
    (
        "generic",
        include_str!("fixtures/chords/helix.mill-generic.gcode"),
    ),
];

fn translate(key: &str) -> String {
    write_dialect(
        &parse(INPUT).unwrap(),
        key,
        &Facts::default(),
        &Setup::default(),
    )
    .unwrap()
    .text
}

#[test]
fn a_helix_is_written_as_the_same_chords_in_every_dialect_that_cuts_one() {
    for (name, golden) in GOLDENS {
        let key = format!("mill-{name}");
        let text = translate(&key);
        #[cfg(not(target_arch = "wasm32"))]
        if std::env::var_os("CURVYO_UPDATE_GOLDEN").is_some() {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/chords")
                .join(format!("helix.{key}.gcode"));
            std::fs::write(path, &text).unwrap();
            continue;
        }
        assert!(
            golden == text,
            "helix.{key}.gcode differs from its golden, first line that differs: {:?}",
            golden.lines().zip(text.lines()).find(|(a, b)| a != b)
        );
        assert!(
            text.lines().filter(|l| l.starts_with("G1 X")).count() > 40,
            "{key} has chords"
        );
    }
}
