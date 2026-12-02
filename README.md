# effectcraft-audio

Audio-reactive effect plug-in for EffectCraft (WebAssembly ABI 1).

Renders a 4-band frequency spectrum visualization: Sub Base (red), Base (green),
Mid (blue), Treble (yellow). Coloured bars animate in response to per-frame
amplitude parameters which a companion ScriptUI script feeds from the project's
audio track.

## Build

```sh
cargo build --release --target wasm32-unknown-unknown
```

Output: `target/wasm32-unknown-unknown/release/effectcraft_audio.wasm` (24 KB)

## Install

Open EffectCraft, then:

**Effect → Install Effect Plug-in…** → select the `.wasm` file.
Copied into the settings folder's `Plug-ins/`, loads on every start-up.

Or load for one session only:

**Effect → Load Effect Plug-in…** → select the `.wasm` file.

Or headless:

```sh
effectcraft-cli exec effect.plugins.load \
  '{"path": "target/wasm32-unknown-unknown/release/effectcraft_audio.wasm"}'
```

## Parameters

| # | id | name | type | default | range |
|---|----|------|------|---------|-------|
| 0 | channel | Channel | popup | 2 (Mix) | Left, Right, Mix |
| 1 | sub_base | Sub Base | slider | 100 | 0–200 |
| 2 | base | Base | slider | 100 | 0–200 |
| 3 | mid | Mid | slider | 100 | 0–200 |
| 4 | treble | Treble | slider | 100 | 0–200 |
| 5 | q | Q (smoothness) | slider | 50 | 0–100 |
| 6 | scale | Scale | slider | 100 | 0–500 |
| 7 | logarithmic | Logarithmic | checkbox | false | — |
| 8 | sub_amp | Sub Amp | slider | 0 | 0–1000 |
| 9 | base_amp | Base Amp | slider | 0 | 0–1000 |
| 10 | mid_amp | Mid Amp | slider | 0 | 0–1000 |
| 11 | treble_amp | Treble Amp | slider | 0 | 0–1000 |
| 12 | opacity | Opacity | slider | 80 | 0–100 |

Parameters 8–11 (the `*_amp` values) are the per-frame band amplitudes that a
companion ScriptUI panel updates as the audio plays. Parameters 1–7 are
user-set controls for gain, smoothing, scale, and log mapping.

## Audio input architecture

The Wasm sandbox has no imports (no file, network, or clock access). The
plug-in cannot read audio files directly. Instead:

1. **ScriptUI companion** — a `.jsx` panel (bundled with the `.wasm` in a
   `effect.plugins.install {folder}` bundle) reads the audio track via
   EffectCraft's scripting object model, runs its own FFT, and sets keyframes
   or updates the effect's `*_amp` parameters.
2. **Host-computed** — if EffectCraft's built-in Audio Spectrum effect exposes
   per-frame band values to expressions, the plug-in could read them as
   parameter inputs instead.

The companion panel is not yet written. Design it when the audio-reading
approach is settled.

## DSP pipeline

```
Raw amplitude (per-band, from script/host)
  → per-band gain (sub_base / base / mid / treble sliders)
  → EMA smoothing (Q smoothness, alpha = 1 − q × 0.95)
  → master scale
  → optional log mapping (approx ln via Newton series)
  → bar height 0..1
  → alpha-blend bars onto layer pixels
```

## Files

```
effectcraft-audio/
  Cargo.toml         — standalone build config
  src/
    lib.rs           — manifest, Wasm exports, render, DSP
  README.md          — this file
  AGENTS.md          — agent instructions
```

## License

MIT OR Apache-2.0, at your option.