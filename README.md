# DIN 76 and DIN 509 Undercuts for SolidCraft

A SolidCraft plugin that cuts standard undercuts ("Freistiche") into a part:

- **DIN 76-1:2025-10, thread undercuts**
  - **Form A / B** for external threads (bolt, shaft at a shoulder)
  - **Form C / D** for internal threads (tapped hole at the hole bottom or a step)
- **DIN 509:2006-12, shaft undercuts**
  - **Form E** (cylinder machined)
  - **Form F** (cylinder and face machined)

You only select the cylindrical face and the face where it ends. The plugin takes the diameter from
the part and the dimensions from the standard.

![Thread undercut to DIN 76](docs/din76.png)

![Shaft undercut to DIN 509](docs/din509.png)

## What's new in 0.4.3

- Fixed: a second undercut of the same form and size in one design failed with "another feature is
  called …". It now works, and its features are numbered, for example *Undercut DIN 76-A M10x1.5 (2)*.

## What's new in 0.4.2

- Fixed: for internal threads modelled with the tap drill Ø, the 30° flank now runs out at the wall of
  the hole. Before, it ended at the nominal Ø with a step down to the hole.

## What's new in 0.4.1

- Fixed: tapped holes modelled with a tap drill Ø exactly on the detection limit were not recognised.
  The most common case is **Ø 6.8 for M8**, which is now detected as M8x1.25.
- Changed as a result: with pitch `auto`, Ø 1.3 is now detected as M1.6 (before: M1.7) and Ø 2.1 as
  M2.5 (before: M2.6). For M1.7 and M2.6, model the hole with the nominal Ø.

## What's new in 0.4.0

- New command **DIN 509**: undercuts form E and F for shafts, for normal loading or increased
  fatigue strength.
- Error messages and the names of new features and sketches are now in English.
- The ribbon button **DIN 76 Undercut** is now called **DIN 76**.
- The repository is called `Solidcraft-Gewindefreistiche-DIN76` (from 0.4.0 to 0.4.3 it was named `Solidcraft-Freistiche-DIN76-DIN509`).

## Installation

1. Download `din76-freistich.zip` from **Releases**.
2. In SolidCraft (desktop), choose **Settings > Plugins > Install plugin…** and select the ZIP file.
3. The buttons **DIN 76** and **DIN 509** appear in the ribbon under **Model**.

The plugin needs no files, folders or special permissions.

**Updating from 0.3.0 or earlier:** the repository has been renamed, so SolidCraft may not find this
update by itself. Install the new ZIP file once by hand. SolidCraft then asks you to approve the
plugin again, because the package has changed.

## DIN 76: thread undercut

1. Click **DIN 76**.
2. **Thread face**: select the cylindrical face of the thread, i.e. the outside of the bolt
   or the wall of the hole.
3. **Shoulder / end face**: select the planar face where the thread ends: the shoulder on the bolt,
   the bottom of the hole or a step inside the hole. It must be perpendicular to the thread axis
   and belong to the same body.
4. Settings:

| Field | Meaning |
|---|---|
| **Form** | *Standard* (A external, C internal) or *Short* (B external, D internal) |
| **Pitch P** | `auto` takes the coarse thread pitch for the diameter. For fine threads, choose the pitch (0.2 to 6 mm). |
| **Hole modelled with** | Internal threads only: `Detect automatically`, `Nominal Ø D` or `Tap drill Ø` |

5. Click **Create undercut**.

The result is a regular **Revolve (cut)** with a sketch in the timeline, for example
*Undercut DIN 76-A M10x1.5*. You can edit, suppress or delete it like any other feature.

### What the plugin calculates

- **Internal or external** is detected from the normal of the thread face.
- **Nominal diameter**: for external threads it is the Ø of the face. A tapped hole may be modelled
  with the nominal Ø or with the tap drill Ø (D − 1.0825·P to D − P). For fine threads the nominal Ø
  is rounded (to 0.1 mm below 5 mm, otherwise to 0.5 mm).
- **Standard values** from Table 1 (external) or Table 2 (internal): g1 min, g2 max, radius r and
  undercut Ø dg.
- **Profile**: the base length is g1 min, with the radius r at the shoulder. The flank is at 30°
  and only gets steeper if the undercut would otherwise be longer than g2 max. For internal threads
  the flank runs out at the wall of the hole as modelled, i.e. at the tap drill Ø or the nominal Ø.

## DIN 509: shaft undercut

1. Click **DIN 509**.
2. **Shaft face**: select the cylindrical outside face of the shaft, modelled with the finished
   diameter d1.
3. **Shoulder face**: select the planar face where the shaft ends. It must be perpendicular to the
   shaft axis and belong to the same body.
4. Settings:

| Field | Meaning |
|---|---|
| **Form** | *E* (cylinder machined) or *F* (cylinder and face machined) |
| **Loading** | *Normal* or *Increased fatigue strength* (shafts over 18 mm) |
| **Radius r** | `auto` takes the smallest radius for the diameter. Otherwise choose one that the table allows for it. |

5. Click **Create undercut**.

The result is named after the form, radius and depth, for example *Undercut DIN 509-F 0.6x0.3*.
Form F is one **Revolve (cut)**. Form E is usually two features: a small fillet that joins the
shoulder, and the cut.

### Dimensions used

| Loading | Shaft Ø d1 (mm) | r | t1 | f | t2 (form F) |
|---|---|---|---|---|---|
| Normal | over 1.6 to 3 | 0.2 | 0.1 | 1 | 0.1 |
| Normal | over 3 to 18 | 0.4 | 0.2 | 2 | 0.1 |
| Normal | over 10 to 18 | 0.6 | 0.2 | 2 | 0.1 |
| Normal | over 18 to 80 | 0.6 | 0.3 | 2.5 | 0.2 |
| Normal | over 18 to 80 | 0.8 | 0.3 | 2.5 | 0.2 |
| Normal | over 80 | 1 | 0.4 | 4 | 0.3 |
| Normal | over 80 | 1.2 | 0.4 | 4 | 0.3 |
| Increased | over 18 to 50 | 1 | 0.2 | 2.5 | 0.1 |
| Increased | over 18 to 50 | 1.2 | 0.2 | 2.5 | 0.1 |
| Increased | over 50 to 80 | 1.6 | 0.3 | 4 | 0.2 |
| Increased | over 80 to 125 | 2.5 | 0.4 | 5 | 0.3 |
| Increased | over 125 | 4 | 0.5 | 7 | 0.3 |

The run-out to the shaft is at 15°. For form F the flank at the shoulder is at 8°.

## Checks and error messages

The plugin stops with a message at the affected field if:

- the thread or shaft face is not cylindrical, or the shoulder or end face is not planar or not
  perpendicular to the axis
- the two faces belong to different bodies
- there is not enough material behind the shoulder or end face
- the shaft or hole is shorter than the undercut, or the wall is too thin
- DIN 76: the Ø is not a coarse thread size and no pitch is selected
- DIN 509: a hole is selected, or the standard has no undercut for the chosen Ø, loading and radius

## Limitations

- DIN 76: coarse threads M1 to M68 are detected automatically; pitches from 0.2 to 6 mm.
- DIN 509: shafts only (no holes), forms E and F only.
- The plugin does not rerun by itself. If you change the diameter later, delete the undercut
  and create it again.

## Building from source

The plugin is written in Rust (`src/lib.rs`, interface in `wit/plugin.wit`). You also need
[`wasm-tools`](https://github.com/bytecodealliance/wasm-tools):

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/din76_freistich_src.wasm -o din76-freistich.wasm
```

Then pack `din76-freistich.wasm`, `plugin.json` and the `icons` folder into `din76-freistich.zip`.

## Compatibility

Requires SolidCraft **0.68.0** or later (plugin interface `commands@0.2`).

## License

MIT, see [LICENSE](LICENSE).

The dimensions are taken from DIN 76-1:2025-10 and DIN 509:2006-12. The plugin does not replace the
standards. Check critical parts against the original standards.
