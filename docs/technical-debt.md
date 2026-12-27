# Technical debt

Known debts of machine-formats-core. None moves a written byte; the goldens in `tests/` check each fix.

- **Percent stays `u8`.** The laser `flow` and `BlockChange::Flow`, and the `Switch` `level`/`value`, are bare whole percent.
  Next step: one `Percent` newtype in `src/units.rs` across the laser program and `Switch`, in a 0.x minor release.
- **Public-API follow-ups** (doc and type polish): the consts `CHORD_TOLERANCE`, `PECK_CLEAR_MM`, `PECK_REENTRY_MM`,
  `DEFAULT_CHANGE_HEIGHT_MM` and `DEFAULT_SPIN_UP_S` are bare `f64` (use `Mm`/`Seconds`); `embroidery::Extents` has four bare
  `i32` tenths although `TenthMm` exists; `Length` (`gpgl_step_um`) and `MmPerMin` (`z_feed`) accept zero or negative values,
  and `units_of` floors the step at 1 (document it or add a range note); `src/gcode/canonical/to_cnc.rs` (558 lines) and
  `block.rs` (506 lines) are over 500 lines.
- **Doc comments cite Curvyo.** About 200 doc lines name Curvyo specs, ADR and question ids, criterion numbers and Curvyo's app
  (https://github.com/curvyo/curvyo, public). Next step: qualify them as Curvyo's (link plus path) or strip them. Do not
  touch `SET_Z_AGAIN`, `REMOVE_CLIP` (written bytes) or the `(curvyo ...)` markers (wire grammar).
- **16 functions over 60 lines**, among them `laser/writer.rs` `write_marked`, `gcode/mod.rs` `write`,
  `gcode/canonical/parse.rs` `parse` and `laser/canonical/to_laser.rs` `instruction`; most are one match over the instruction
  kinds. Next step: a behaviour-preserving split when each is next touched.
