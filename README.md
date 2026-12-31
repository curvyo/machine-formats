# machine-formats-core

Machine file formats as pure functions: a typed job in, the bytes or text of one machine's format
out (embroidery formats also read back in). Pure Rust, no filesystem, network, clock or threads,
and no dependency beyond `serde`, `thiserror` and `libm`. It builds for `wasm32-unknown-unknown`.

| Family | Formats | Job type |
|---|---|---|
| `gcode` | CNC G-code dialects and canonical RS274/NGC text, with its translation per controller | `Program` |
| `laser` | laser G-code, dialect rows for GRBL, grblHAL, Smoothieware, FluidNC and Marlin | `LaserProgram` |
| `plotter` | HPGL, GP-GL, CutcutGo G-code, DXF R12 and Design Space SVG | `PlotterJob`, `PlotterMachine` |
| `embroidery` | DST, JEF, EXP, PES, VP3, XXX and U01: writers and readers, thread charts | `StitchJob` |

**Not built:** Ruida, Epilog and xTool writers (Curvyo spec 1n95, slices H to J). No code exists for them.

```rust
use machine_formats_core::embroidery::{
    Format, Stitch, StitchJob, StitchKind, StitchPoint, ThreadColour,
};

let at = |x, y, kind| Stitch { at: StitchPoint::new(x, y), kind };
let stitches = [
    at(0, 0, StitchKind::Normal),
    at(50, 0, StitchKind::Normal),
    at(50, 0, StitchKind::End),
];
let threads = [ThreadColour::rgb(0xC8, 0x10, 0x2E)];
let names = ["Red".to_owned()];
let job = StitchJob {
    producer: "my-app",
    label: "demo",
    stitches: &stitches,
    threads: &threads,
    names: &names,
};
let bytes = Format::Dst.write(&job).unwrap();
let back = Format::Dst.read(&bytes);
assert!(!back.truncated);
```

## Goldens and releases

Every writer has golden files in `tests/fixtures/`. A byte-for-byte change of a written file for
an unchanged input is a visible change for every user of a machine, so while the version is 0.x
it raises the minor version and is listed in the release notes (`CHANGELOG.md`). A release tag is
`v` plus the crate's version; CI fails on a tag that differs. The crate is not on crates.io for
now (`publish = false`).

## Where the doc comments point

The crate was built inside the Curvyo repository, https://github.com/curvyo/curvyo (public).
About 200 doc comments cite its ADRs, specs and acceptance criteria (for example `ADR g155`,
`specs/bkdk-canonical-machine-interface`, `S1-C38`). They stay as written: they say why a
byte is what it is, and the cited documents are readable there. The `(curvyo ...)` markers in
canonical G-code text are part of that format and are not a dependency.

## Licence

`MIT OR Apache-2.0`, at your choice: see `LICENSE-MIT` and `LICENSE-APACHE`. Relicensed from
AGPL-3.0-or-later to MIT OR Apache-2.0 by its author, 2026-12-27. The embroidery module ports
parts of pyembroidery (MIT); its notice is in `NOTICE.md`.

## Contributing

Pull requests are welcome. Every commit needs a `Signed-off-by` line (Developer Certificate of
Origin 1.1): `git commit -s`, and `git rebase --signoff` for existing commits. Commits before `b55a25b` predate the DCO check. Before a push:
`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`. A contribution is
licensed under `MIT OR Apache-2.0`, like the crate.
