# effectcraft-audio — Agent Instructions

## Project identity

Independent audio-reactive EffectCraft WebAssembly effect plug-in. MIT OR
Apache-2.0. No third-party source code, no commercial product references.

## Files

```
effectcraft-audio/
  Cargo.toml
  src/lib.rs         — manifest + Wasm exports + render loop + DSP
  README.md
  AGENTS.md
```

## Build

```sh
cd effectcraft-audio
cargo build --release --target wasm32-unknown-unknown
```

The result is `target/wasm32-unknown-unknown/release/effectcraft_audio.wasm`.
The plugin has no dependencies and no tests.

## Conventions

- Rust edition 2024, `wasm32-unknown-unknown` target.
- No external crate dependencies. FFT and math are self-contained.
- No `unsafe` unless unavoidable (raw pointer access for pixel buffers;
  thread-local state via `std::vec::Vec` / `std::cell::RefCell`).
- Parameter ids are `snake_case` and stable. Changing one breaks saved projects.
- Manifest `id` is `org.effectcraft.audio-spectrum` (the `ec.` prefix is
  reserved for built-in effects).

## Architecture

### Wasm exports

| export | signature | purpose |
|--------|-----------|---------|
| `ec_api_version` | `() → i32` | returns 1 (ABI 1) |
| `ec_manifest_ptr` | `() → i32` | pointer to UTF-8 manifest |
| `ec_manifest_len` | `() → i32` | manifest byte length |
| `ec_alloc` | `(bytes: i32) → i32` | allocate render buffer |
| `ec_render` | `(pixels, w, h, params, nparams, time, scale) → i32` | process frame |

### State management

Thread-local state via `thread_local! { static BUF: RefCell<Vec<u64>> }`.
The first 4 `u64` slots hold EMA-smoothed band amplitudes (as `f64::to_bits()`).
The rest is the render buffer (parameters `f64` array + pixel data).

### Parameter layout (flat `f64` array)

```
[0]  channel       — 0=Left, 1=Right, 2=Mix
[1]  sub_base      — gain 0–200 %
[2]  base          — gain 0–200 %
[3]  mid           — gain 0–200 %
[4]  treble        — gain 0–200 %
[5]  q             — smoothness 0–100
[6]  scale         — master scale 0–500 %
[7]  logarithmic   — 0.0 or 1.0
[8]  sub_amp       — band amplitude 0–1000
[9]  base_amp      — band amplitude 0–1000
[10] mid_amp       — band amplitude 0–1000
[11] treble_amp    — band amplitude 0–1000
[12] opacity       — 0–100 %
```

## What is not in this plugin

- **Audio file reading** — the Wasm sandbox has no imports. Band amplitudes
  must come from a companion ScriptUI panel or from host-computed parameters.
- **FFT** — the DSP was ported from the archived C++ AudioReactivePlugin. This
  plugin currently receives pre-analysed band amplitudes. If the companion
  script handles its own FFT, this plugin doesn't need one. If the companion
  script sends raw audio samples instead, the FFT DSP can be ported here.
- **Licensing** — never. No watermark, trial, or vendor-service code.
- **ScriptUI companion panel** — does not exist yet. The `*_amp` slider params
  exist so a panel can set them; the panel itself is not written.

## Render loop

1. Read 13 f64 params from flat buffer
2. Apply gains to raw amplitudes
3. EMA smoothing with alpha = 1 − (q/100 × 0.95)
4. Master scale: `val = (amp / 1000) × (scale / 100)`
5. Optional log mapping: `log(1 + val × 999) / log(1000)`
6. Compute bar heights (0..1) from band amplitudes
7. Draw 4 coloured bars with alpha blend

## See also

- EffectCraft plugin docs: `<effectcraft-repo>/docs/plugins.md`
- Posterize Bands example: `<effectcraft-repo>/examples/plugins/posterize-bands/`
- EffectCraft plugin publishing: `<effectcraft-repo>/docs/publishing-plugins.md`