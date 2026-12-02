//! Audio-reactive effect plug-in for EffectCraft (WebAssembly ABI 1).
//! 4-band frequency spectrum visualization.
//! Deterministic: same inputs produce same output (no inter-frame state).

use std::vec::Vec;
use std::cell::RefCell;

const MANIFEST: &str = r#"{
  "api": 1,
  "id": "org.effectcraft.audio-spectrum",
  "name": "Audio Spectrum",
  "category": "Audio",
  "version": "0.1.0",
  "author": "EffectCraft contributors",
  "description": "4-band spectrum visualization. Pair with a ScriptUI panel for audio analysis.",
  "params": [
    {"id": "channel",     "name": "Channel",     "type": "popup",  "options": ["Left", "Right", "Mix"], "default": 2},
    {"id": "sub_base",    "name": "Sub Base",    "type": "slider", "default": 100, "min": 0, "max": 200},
    {"id": "base",        "name": "Base",        "type": "slider", "default": 100, "min": 0, "max": 200},
    {"id": "mid",         "name": "Mid",         "type": "slider", "default": 100, "min": 0, "max": 200},
    {"id": "treble",      "name": "Treble",      "type": "slider", "default": 100, "min": 0, "max": 200},
    {"id": "q",           "name": "Q (bar softness)", "type": "slider", "default": 50, "min": 0, "max": 100},
    {"id": "scale",       "name": "Scale",       "type": "slider", "default": 100, "min": 0, "max": 500},
    {"id": "logarithmic", "name": "Logarithmic", "type": "checkbox", "default": false},
    {"id": "sub_amp",     "name": "Sub Amp",     "type": "slider", "default": 0, "min": 0, "max": 1000, "decimals": 1},
    {"id": "base_amp",    "name": "Base Amp",    "type": "slider", "default": 0, "min": 0, "max": 1000, "decimals": 1},
    {"id": "mid_amp",     "name": "Mid Amp",     "type": "slider", "default": 0, "min": 0, "max": 1000, "decimals": 1},
    {"id": "treble_amp",  "name": "Treble Amp",  "type": "slider", "default": 0, "min": 0, "max": 1000, "decimals": 1},
    {"id": "opacity",     "name": "Opacity",     "type": "slider", "default": 80, "min": 0, "max": 100}
  ]
}"#;

thread_local! {
    static BUF: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

#[unsafe(no_mangle)]
pub extern "C" fn ec_api_version() -> i32 { 1 }

#[unsafe(no_mangle)]
pub extern "C" fn ec_manifest_ptr() -> i32 {
    MANIFEST.as_ptr() as i32
}

#[unsafe(no_mangle)]
pub extern "C" fn ec_manifest_len() -> i32 {
    MANIFEST.len() as i32
}

#[unsafe(no_mangle)]
pub extern "C" fn ec_alloc(bytes: i32) -> i32 {
    BUF.with(|b| {
        let mut b = b.borrow_mut();
        let words = (bytes.max(0) as usize).div_ceil(8);
        if b.len() < words {
            b.resize(words, 0);
        }
        b.as_mut_ptr() as i32
    })
}

fn my_ln(x: f64) -> f64 {
    if x <= 0.0 { return 0.0; }
    let mut y = 0.0;
    let mut p = x;
    while p > 1.0 { p /= 2.718281828459045; y += 1.0; }
    while p < 0.5 { p *= 2.718281828459045; y -= 1.0; }
    y + p - 1.0
}

fn bar_frac(amp: f64, gain: f64, scale: f64, log_flag: bool) -> f64 {
    let mut v = ((amp * gain / 100.0) / 1000.0) * (scale / 100.0);
    if v < 0.0 { v = 0.0; }
    if v > 1.0 { v = 1.0; }
    if log_flag && v > 0.01 {
        v = my_ln(1.0 + v * 999.0) / my_ln(1000.0);
        if v < 0.0 { v = 0.0; }
        if v > 1.0 { v = 1.0; }
    }
    v
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ec_render(
    pixels: i32, width: i32, height: i32,
    params: i32, nparams: i32,
    _time: f64, _scale: f64
) -> i32 {
    if nparams < 13 { return 1; }

    let p = unsafe { std::slice::from_raw_parts(params as *const f64, nparams as usize) };
    let w = (width.max(0) as usize).max(1);
    let h = (height.max(0) as usize).max(1);

    let sg = p[1];
    let bg = p[2];
    let mg = p[3];
    let tg = p[4];
    let q  = (p[5] / 100.0).max(0.0).min(1.0);
    let sc = p[6];
    let lf = p[7] != 0.0;
    let op = (p[12] / 100.0).max(0.0).min(1.0) as f32;

    // Compute bar heights (deterministic, no inter-frame state)
    let h0 = bar_frac(p[8].max(0.0), sg, sc, lf);
    let h1 = bar_frac(p[9].max(0.0), bg, sc, lf);
    let h2 = bar_frac(p[10].max(0.0), mg, sc, lf);
    let h3 = bar_frac(p[11].max(0.0), tg, sc, lf);

    // Layout
    let bw = w / 12;
    if bw < 1 { return 0; }
    let gap = bw * 2;
    let by = h;
    let oa = op;

    // Q controls bar edge softness: gradient width = q × bar_w/2
    let soft = (q * (bw as f64) / 2.0) as usize;
    let soft_f = soft.max(1);

    let ht: [f64; 4] = [h0, h1, h2, h3];
    let cols: [[f32; 4]; 4] = [
        [oa, 0.2*oa, 0.1*oa, oa],
        [0.2*oa, oa, 0.1*oa, oa],
        [0.1*oa, 0.4*oa, oa, oa],
        [oa, oa, 0.3*oa, oa],
    ];
    let px = pixels as *mut [f32; 4];

    for b in 0..4 {
        let bar_h = (ht[b] * h as f64) as usize;
        if bar_h < 1 { continue; }
        let x0 = b * (bw + gap) + gap / 2;
        let x1 = (x0 + bw).min(w);
        let y0 = by - bar_h.min(h);
        let c = cols[b];

        for y in y0..by {
            let row = y * w;
            for x in x0..x1 {
                let idx = row + x;
                // Edge gradient: fade alpha at bar edges
                let edge = (x - x0).min(x1 - 1 - x);
                let fade = if soft > 0 && edge < soft {
                    (edge as f32) / soft_f as f32
                } else { 1.0 };
                let ca = c[3] * fade;
                if ca <= 0.0 { continue; }

                let d = unsafe { *px.wrapping_add(idx) };
                let out_a = d[3] + ca * (1.0 - d[3]);
                if out_a > 0.0 {
                    unsafe {
                        *px.wrapping_add(idx) = [
                            (c[0] * fade / ca * ca + d[0] * (1.0 - ca)).max(0.0),
                            (c[1] * fade / ca * ca + d[1] * (1.0 - ca)).max(0.0),
                            (c[2] * fade / ca * ca + d[2] * (1.0 - ca)).max(0.0),
                            out_a,
                        ];
                    }
                }
            }
        }
    }

    0
}