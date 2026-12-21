# DIN 76 Thread Undercut for SolidCraft

A SolidCraft plugin that cuts a **thread undercut to DIN 76-1:2025-10** into a part:

- **Form A / B** for external threads (bolt, shaft at a shoulder)
- **Form C / D** for internal threads (tapped hole at the hole bottom or a step)

You only select the thread face and the face where the thread ends. The plugin works out the
diameter, pitch, internal/external and the dimensions from the standard by itself.

![Screenshot](docs/Screenshot.png)

## What's new in 0.3.0

- User interface translated to English. No functional changes.

## Installation

1. Download `din76-freistich.zip` from **Releases**.
2. In SolidCraft (desktop), choose **Settings > Plugins > Install plugin…** and select the ZIP file.
3. A **DIN 76 Undercut** button appears in the ribbon under **Model**.

The plugin needs no files, folders or special permissions.

Updating from 0.2.x: after the update SolidCraft asks you to approve the plugin again, because the package has changed.

## Usage

1. Click **DIN 76 Undercut**.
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
*Freistich DIN 76-A M10x1.5*. You can edit, suppress or delete it like any other feature.

## What the plugin calculates

- **Internal or external** is detected from the normal of the thread face.
- **Nominal diameter**: for external threads it is the Ø of the face. A tapped hole may be modelled
  with the nominal Ø or with the tap drill Ø (D − 1.0825·P to D − P). For fine threads the nominal Ø
  is rounded (to 0.1 mm below 5 mm, otherwise to 0.5 mm).
- **Standard values** from Table 1 (external) or Table 2 (internal): g1 min, g2 max, radius r and
  undercut Ø dg.
- **Profile**: the base length is g1 min, with the radius r at the shoulder. The flank is at 30°
  and only gets steeper if the undercut would otherwise be longer than g2 max. For internal threads
  the hole is widened to the nominal Ø D over the width of the undercut.

## Checks and error messages

The plugin stops with a message at the affected field if:

- the thread face is not cylindrical, or the end face is not planar or not perpendicular
  to the axis
- the two faces belong to different bodies
- there is no material behind the end face (external: the shoulder is not larger than the thread Ø;
  internal: no hole bottom or step is selected)
- the shaft or hole is shorter than the undercut, or the wall is too thin
- the Ø is not a coarse thread size and no pitch is selected

## Limitations

- Coarse threads M1 to M68 are detected automatically; pitches from 0.2 to 6 mm.
- The plugin does not rerun by itself. If you change the diameter later, delete the undercut
  and create it again.

## Building from source

The plugin is written in Rust (`src/lib.rs`, interface in `wit/plugin.wit`):

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
```

Then copy the `.wasm` file from `target/wasm32-unknown-unknown/release/` as
`din76-freistich.wasm` next to `plugin.json` and pack both, together with the `icons` folder,
into a ZIP file.

## Compatibility

Requires SolidCraft **0.68.0** or later (plugin interface `commands@0.2`).

## License

MIT, see [LICENSE](LICENSE).

The dimensions are taken from DIN 76-1:2025-10. The plugin does not replace the standard. Check
critical parts against the original standard.
