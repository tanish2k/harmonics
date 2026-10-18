//! Plain C-ABI exports of `harmonics-core` for WebAssembly.
//!
//! No JS glue: the host (an `AudioWorkletProcessor` or the main thread)
//! instantiates the module, allocates buffers with `hm_alloc_*`, and calls the
//! functions below with pointers into linear memory. Audio buffers are `f32`
//! (Web Audio); analysis buffers are `f64`.
//!
//! Inputs are clamped to safe ranges here, so a stray UI value cannot trap the
//! audio thread (the core asserts `m > 0`, `K > 0`, `R >= 0`).

use harmonics_core::analysis::sdof as cf;
use harmonics_core::drive::SineDrive;
use harmonics_core::{Sdof, SdofParams};

const TINY: f64 = 1e-12;

fn params(m: f64, k: f64, r: f64) -> SdofParams {
    SdofParams::new(m.max(TINY), k.max(TINY), r.max(0.0))
}

// ---- memory -------------------------------------------------------------

#[no_mangle]
pub extern "C" fn hm_alloc_f32(n: usize) -> *mut f32 {
    let mut v = vec![0.0f32; n];
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// # Safety
/// `p` and `n` must come from `hm_alloc_f32`.
#[no_mangle]
pub unsafe extern "C" fn hm_free_f32(p: *mut f32, n: usize) {
    drop(Vec::from_raw_parts(p, n, n));
}

#[no_mangle]
pub extern "C" fn hm_alloc_f64(n: usize) -> *mut f64 {
    let mut v = vec![0.0f64; n];
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// # Safety
/// `p` and `n` must come from `hm_alloc_f64`.
#[no_mangle]
pub unsafe extern "C" fn hm_free_f64(p: *mut f64, n: usize) {
    drop(Vec::from_raw_parts(p, n, n));
}

// ---- real-time voice: one oscillator with its excitation ------------------

/// What the voice writes to the audio buffer.
const OUT_DISPLACEMENT: u32 = 0;
const OUT_VELOCITY: u32 = 1;
const OUT_ACCELERATION: u32 = 2;

pub struct SdofVoice {
    osc: Sdof,
    drive: SineDrive,
    drive_on: bool,
    /// The force applied in the last step (N), for displays such as a force arrow.
    last_force: f64,
}

#[no_mangle]
pub extern "C" fn sdof_new(m: f64, k: f64, r: f64, sample_rate: f64) -> *mut SdofVoice {
    let voice = SdofVoice {
        osc: Sdof::new(params(m, k, r), sample_rate),
        drive: SineDrive::new(0.0, 0.0, sample_rate),
        drive_on: false,
        last_force: 0.0,
    };
    Box::into_raw(Box::new(voice))
}

/// # Safety
/// `v` must come from `sdof_new` and not be used afterwards.
#[no_mangle]
pub unsafe extern "C" fn sdof_free(v: *mut SdofVoice) {
    drop(Box::from_raw(v));
}

/// # Safety
/// `v` must come from `sdof_new`.
#[no_mangle]
pub unsafe extern "C" fn sdof_set_params(v: *mut SdofVoice, m: f64, k: f64, r: f64) {
    (*v).osc.set_params(params(m, k, r));
}

/// Set displacement and velocity ("pluck" from rest: `x0 != 0`, `v0 = 0`).
/// # Safety
/// `v` must come from `sdof_new`.
#[no_mangle]
pub unsafe extern "C" fn sdof_set_state(v: *mut SdofVoice, x: f64, vel: f64) {
    (*v).osc.set_state(x, vel);
}

/// Add a force impulse `j` (N s): the velocity jumps by `j / m` ("strike").
/// # Safety
/// `v` must come from `sdof_new`.
#[no_mangle]
pub unsafe extern "C" fn sdof_strike(v: *mut SdofVoice, j: f64) {
    let o = &mut (*v).osc;
    let dv = j / o.params().m;
    o.set_state(o.x(), o.v() + dv);
}

/// Switch the sinusoidal drive `F sin(omega t)`. Switching on starts a new
/// drive at phase zero, so the attack transient of F&R Fig. 1.15 appears.
/// # Safety
/// `v` must come from `sdof_new`.
#[no_mangle]
pub unsafe extern "C" fn sdof_set_drive(v: *mut SdofVoice, on: u32, amplitude: f64, frequency: f64) {
    let voice = &mut *v;
    let fs = voice.osc.sample_rate();
    if on != 0 && !voice.drive_on {
        voice.drive = SineDrive::new(amplitude, frequency, fs);
    } else {
        voice.drive.amplitude = amplitude;
        voice.drive.set_frequency(frequency, fs);
    }
    voice.drive_on = on != 0;
}

/// Run `n` samples and write `gain * signal` to `out`, where the signal is the
/// displacement, velocity or acceleration (`what` = 0, 1, 2).
/// # Safety
/// `v` from `sdof_new`; `out` points to `n` writable `f32`.
#[no_mangle]
pub unsafe extern "C" fn sdof_process(v: *mut SdofVoice, out: *mut f32, n: usize, what: u32, gain: f64) {
    let voice = &mut *v;
    let out = std::slice::from_raw_parts_mut(out, n);
    for o in out.iter_mut() {
        let f = if voice.drive_on { voice.drive.next_force() } else { 0.0 };
        voice.osc.step(f);
        voice.last_force = f;
        let s = match what {
            OUT_VELOCITY => voice.osc.v(),
            OUT_ACCELERATION => voice.osc.acceleration(f),
            OUT_DISPLACEMENT | _ => voice.osc.x(),
        };
        *o = (gain * s) as f32;
    }
}

/// # Safety
/// `v` must come from `sdof_new`.
#[no_mangle]
pub unsafe extern "C" fn sdof_x(v: *const SdofVoice) -> f64 {
    (*v).osc.x()
}

/// # Safety
/// `v` must come from `sdof_new`.
#[no_mangle]
pub unsafe extern "C" fn sdof_v(v: *const SdofVoice) -> f64 {
    (*v).osc.v()
}

/// The force (N) applied in the last step: zero without a drive.
/// # Safety
/// `v` must come from `sdof_new`.
#[no_mangle]
pub unsafe extern "C" fn sdof_force(v: *const SdofVoice) -> f64 {
    (*v).last_force
}

// ---- analysis for plots (main thread) --------------------------------------

/// Simulated free response: `n` samples of `x` from `x(0) = x0`, `x'(0) = v0`.
/// # Safety
/// `out` points to `n` writable `f64`.
#[no_mangle]
pub unsafe extern "C" fn sdof_free_response(
    m: f64, k: f64, r: f64, x0: f64, v0: f64, sample_rate: f64, n: usize, out: *mut f64,
) {
    let mut osc = Sdof::new(params(m, k, r), sample_rate);
    osc.set_state(x0, v0);
    let out = std::slice::from_raw_parts_mut(out, n);
    for o in out.iter_mut() {
        *o = osc.x();
        osc.step(0.0);
    }
}

/// Steady-state displacement per unit force over a grid of angular
/// frequencies: magnitude and phase (F&R Eqs. 1.60, 1.65; phase 0 to -pi).
/// # Safety
/// `omega` points to `n` readable `f64`; `mag` and `phase` to `n` writable `f64`.
#[no_mangle]
pub unsafe extern "C" fn sdof_receptance(
    m: f64, k: f64, r: f64, omega: *const f64, n: usize, mag: *mut f64, phase: *mut f64,
) {
    let p = params(m, k, r);
    let (w, mag, phase) = (
        std::slice::from_raw_parts(omega, n),
        std::slice::from_raw_parts_mut(mag, n),
        std::slice::from_raw_parts_mut(phase, n),
    );
    for i in 0..n {
        let h = cf::receptance(&p, w[i]);
        mag[i] = h.abs();
        phase[i] = h.arg();
    }
}

/// Mechanical impedance `Z = R + j(omega m - K/omega)` (F&R Eq. 1.62) over a grid.
/// # Safety
/// `omega` points to `n` readable `f64`; `re` and `im` to `n` writable `f64`.
#[no_mangle]
pub unsafe extern "C" fn sdof_impedance(
    m: f64, k: f64, r: f64, omega: *const f64, n: usize, re: *mut f64, im: *mut f64,
) {
    let p = params(m, k, r);
    let (w, re, im) = (
        std::slice::from_raw_parts(omega, n),
        std::slice::from_raw_parts_mut(re, n),
        std::slice::from_raw_parts_mut(im, n),
    );
    for i in 0..n {
        let z = cf::impedance(&p, w[i]);
        re[i] = z.re;
        im[i] = z.im;
    }
}
