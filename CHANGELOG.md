# Changelog

While the version is 0.x, a change in the bytes written for an unchanged input raises the minor
version and is listed here.

## 0.1.1

- Every float function (`sin`, `cos`, `atan2`, `acos`, `hypot`, `powi`) is computed with `libm`, so
  the G-code of arcs written as chords is the same bytes on every system. A `clippy.toml` bans the
  `std` float functions. No fixture changed.

## 0.1.0

First release, cut from the Curvyo repository with its history, under `MIT OR Apache-2.0`.

- G-code: CNC dialects and canonical RS274/NGC text with its translation per controller.
- Laser: GRBL, grblHAL, Smoothieware, FluidNC and Marlin dialects.
- Plotter: HPGL, GP-GL, CutcutGo G-code, DXF R12, Design Space SVG.
- Embroidery: DST, JEF, EXP, PES, VP3, XXX, U01 writers and readers, thread charts.
