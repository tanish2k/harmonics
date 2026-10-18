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

// ---- bores: pipes and horns (F&R ch. 8) ---------------------------------------------------
//
// A bore is passed as `n_points` (x, r) pairs (f64, metres), x increasing: a piecewise-linear
// profile. `radiation`: 0 closed, 1 ideal open, 2 unflanged, 3 flanged, 4 matched (no echo).
// `losses`: 0 none,
// 1 Keefe wall losses. Cones longer than 5 mm are split so the losses follow the radius.

use harmonics_core::acoustics::{Air, Bore, Losses, Radiation};
use harmonics_core::analysis::resonance;
use std::f64::consts::PI;

unsafe fn bore_from(points: *const f64, n_points: usize) -> Bore {
    let p = std::slice::from_raw_parts(points, 2 * n_points);
    let pts: Vec<(f64, f64)> = p.chunks(2).map(|c| (c[0], c[1].max(1e-5))).collect();
    Bore::from_points(&pts).subdivided(0.005)
}

fn rad(code: u32) -> Radiation {
    match code {
        0 => Radiation::Closed,
        1 => Radiation::Open,
        3 => Radiation::Flanged,
        4 => Radiation::Matched,
        _ => Radiation::Unflanged,
    }
}

fn los(code: u32) -> Losses {
    if code == 2 {
        return Losses::Tissue;
    }
    if code == 0 { Losses::None } else { Losses::Keefe }
}

/// Points (x, r) of a standard shape into `out` (2 * n_out f64); returns the number of points.
/// kind: 0 cylinder, 1 cone, 2 exponential, 3 Bessel (exponent `epsilon`, F&R Eq. 8.58).
/// # Safety
/// `out` points to 2 * n_out writable f64.
#[no_mangle]
pub unsafe extern "C" fn bore_shape(kind: u32, length: f64, r_in: f64, r_out: f64, epsilon: f64, n_out: usize, out: *mut f64) -> usize {
    let n = n_out.max(2) - 1;
    let bore = match kind {
        0 => Bore::cylinder(length, r_in).subdivided(length / n as f64),
        1 => Bore::cone(length, r_in, r_out).subdivided(length / n as f64),
        2 => Bore::exponential(length, r_in, r_out, n),
        _ => Bore::bessel(length, r_in, r_out, epsilon.max(0.05), n),
    };
    let out = std::slice::from_raw_parts_mut(out, 2 * n_out);
    let mut x = 0.0;
    out[0] = 0.0;
    out[1] = bore.input_radius();
    for (i, s) in bore.segments.iter().enumerate().take(n_out - 1) {
        x += s.length;
        out[2 * (i + 1)] = x;
        out[2 * (i + 1) + 1] = s.r_out;
    }
    bore.segments.len().min(n_out - 1) + 1
}

/// Input impedance at `n_freqs` frequencies (Hz) into `re` and `im` (Pa s / m^3).
/// # Safety
/// Pointers to the stated numbers of f64.
#[no_mangle]
pub unsafe extern "C" fn bore_impedance(
    points: *const f64, n_points: usize, temperature: f64, radiation: u32, losses: u32,
    freqs: *const f64, n_freqs: usize, re: *mut f64, im: *mut f64,
) {
    let bore = bore_from(points, n_points);
    let air = Air::at(temperature);
    let f = std::slice::from_raw_parts(freqs, n_freqs);
    let (re, im) = (std::slice::from_raw_parts_mut(re, n_freqs), std::slice::from_raw_parts_mut(im, n_freqs));
    for i in 0..n_freqs {
        let z = bore.input_impedance(&air, los(losses), rad(radiation), 2.0 * PI * f[i]);
        re[i] = z.re;
        im[i] = z.im;
    }
}

/// Maxima of |Z_in| (admittance = 0) or of |1/Z_in| (admittance = 1) between f_lo and f_hi:
/// up to `max_peaks` (frequency, height, Q) triples into `out`. Returns the number found.
/// # Safety
/// `out` points to 3 * max_peaks writable f64.
#[no_mangle]
pub unsafe extern "C" fn bore_peaks(
    points: *const f64, n_points: usize, temperature: f64, radiation: u32, losses: u32,
    admittance: u32, f_lo: f64, f_hi: f64, max_peaks: usize, out: *mut f64,
) -> usize {
    let bore = bore_from(points, n_points);
    let air = Air::at(temperature);
    let (r, l) = (rad(radiation), los(losses));
    let mag = |f: f64| {
        let z = bore.input_impedance(&air, l, r, 2.0 * PI * f).abs();
        if admittance != 0 { 1.0 / z } else { z }
    };
    let found = resonance::peaks(mag, f_lo, f_hi, 3000);
    let out = std::slice::from_raw_parts_mut(out, 3 * max_peaks);
    for (i, p) in found.iter().take(max_peaks).enumerate() {
        out[3 * i] = p.frequency;
        out[3 * i + 1] = p.magnitude;
        out[3 * i + 2] = p.q;
    }
    found.len().min(max_peaks)
}

/// Pressure and flow along the bore for unit input flow at `freq`: up to `max_rows` rows of
/// (x, |p|, arg p, |U|, arg U) into `out`. Returns the number of rows.
/// # Safety
/// `out` points to 5 * max_rows writable f64.
#[no_mangle]
pub unsafe extern "C" fn bore_field(
    points: *const f64, n_points: usize, temperature: f64, radiation: u32, losses: u32,
    freq: f64, max_rows: usize, out: *mut f64,
) -> usize {
    let bore = bore_from(points, n_points);
    let rows = bore.field(&Air::at(temperature), los(losses), rad(radiation), 2.0 * PI * freq, 1);
    let step = (rows.len() as f64 / max_rows as f64).ceil().max(1.0) as usize;
    let out = std::slice::from_raw_parts_mut(out, 5 * max_rows);
    let mut n = 0;
    for (x, p, u) in rows.iter().step_by(step).chain(rows.last()) {
        if n == max_rows {
            break;
        }
        out[5 * n..5 * n + 5].copy_from_slice(&[*x, p.abs(), p.arg(), u.abs(), u.arg()]);
        n += 1;
    }
    n
}

/// Pressure and flow at `n_x` positions `xs` (m from the input) for a unit input flow, at each
/// of `n_freqs` frequencies (Hz): out[(f * n_x + i) * 4 ..] = p.re, p.im, U.re, U.im. The bore
/// is refined like `bore_modal` (cones cut at 5 % radius change), so it matches the fitted model.
/// # Safety
/// `points` 2 n_points f64, `freqs` n_freqs f64, `xs` n_x f64, `out` 4 n_freqs n_x writable f64.
#[no_mangle]
pub unsafe extern "C" fn bore_field_at(
    points: *const f64, n_points: usize, temperature: f64, radiation: u32, losses: u32,
    freqs: *const f64, n_freqs: usize, xs: *const f64, n_x: usize, out: *mut f64,
) {
    let p = std::slice::from_raw_parts(points, 2 * n_points);
    let pts: Vec<(f64, f64)> = p.chunks(2).map(|c| (c[0], c[1].max(1e-5))).collect();
    let bore = Bore::from_points(&pts).refined(1.05);
    let air = Air::at(temperature);
    let (fr, xs) = (std::slice::from_raw_parts(freqs, n_freqs), std::slice::from_raw_parts(xs, n_x));
    let out = std::slice::from_raw_parts_mut(out, 4 * n_freqs * n_x);
    for (k, &f) in fr.iter().enumerate() {
        for (i, (pp, uu)) in bore.field_at(&air, los(losses), rad(radiation), 2.0 * PI * f, xs).into_iter().enumerate() {
            out[(k * n_x + i) * 4..(k * n_x + i) * 4 + 4].copy_from_slice(&[pp.re, pp.im, uu.re, uu.im]);
        }
    }
}

/// Radiated far-field pressure for a unit flow impulse at the input: `n` samples at `fs`.
/// # Safety
/// `out` points to n writable f64; n must be a power of two.
#[no_mangle]
pub unsafe extern "C" fn bore_impulse_response(
    points: *const f64, n_points: usize, temperature: f64, radiation: u32, losses: u32,
    fs: f64, n: usize, out: *mut f64,
) {
    let bore = bore_from(points, n_points);
    let ir = bore.radiated_impulse_response(&Air::at(temperature), los(losses), rad(radiation), fs, n);
    std::slice::from_raw_parts_mut(out, n).copy_from_slice(&ir);
}

/// Reflection function r(t) at the input (F&R Eqs. 8.77-8.82): `n` samples at `fs`.
/// # Safety
/// `out` points to n writable f64; n must be a power of two.
#[no_mangle]
pub unsafe extern "C" fn bore_reflection(
    points: *const f64, n_points: usize, temperature: f64, radiation: u32, losses: u32,
    fs: f64, n: usize, out: *mut f64,
) {
    let bore = bore_from(points, n_points);
    let r = bore.reflection_function(&Air::at(temperature), los(losses), rad(radiation), fs, n);
    std::slice::from_raw_parts_mut(out, n).copy_from_slice(&r);
}

/// Characteristic impedance rho c / S of the input, for normalising Z_in.
#[no_mangle]
pub extern "C" fn bore_z0(temperature: f64, r_in: f64) -> f64 {
    Air::at(temperature).rho_c() / (PI * r_in * r_in)
}

/// Speed of sound at a temperature.
#[no_mangle]
pub extern "C" fn air_c(temperature: f64) -> f64 {
    Air::at(temperature).c
}

// ---- wind instruments: modal bores and blown valves (F&R ch. 13-15) ------------------------
//
// A modal bore crosses the ABI in flat form: [z_inf, then omega, q, a, b, c, d per mode]
// (`ModalBore::to_flat`). Valve `kind`: 0 lips (outward striking), 1 reed (inward striking).

use harmonics_core::acoustics::{ModalBore, TunableBore};
use harmonics_core::analysis::pitch;
use harmonics_core::instrument::{modal_threshold, Valve, ValveKind, WindInstrument};

/// Cones are cut so their radius changes by at most 5 % per piece; cylinders stay whole.
const REFINE_RATIO: f64 = 1.05;

unsafe fn bore_refined(points: *const f64, n_points: usize) -> Bore {
    let p = std::slice::from_raw_parts(points, 2 * n_points);
    let pts: Vec<(f64, f64)> = p.chunks(2).map(|c| (c[0], c[1].max(1e-5))).collect();
    Bore::from_points(&pts).refined(REFINE_RATIO)
}

unsafe fn write_modal(m: &ModalBore, max_modes: usize, out: *mut f64) -> usize {
    let n = m.modes.len().min(max_modes);
    let flat = m.to_flat();
    std::slice::from_raw_parts_mut(out, 1 + 6 * max_modes)[..1 + 6 * n].copy_from_slice(&flat[..1 + 6 * n]);
    n
}

fn valve(kind: u32, frequency: f64, q: f64, mu: f64, width: f64, rest_opening: f64, swept_area: f64) -> Valve {
    Valve {
        swept_area: swept_area.max(0.0),
        kind: if kind == 1 { ValveKind::Reed } else { ValveKind::Lips },
        frequency: frequency.max(1.0),
        q: q.max(0.1),
        mu: mu.max(1e-6),
        width: width.max(1e-5),
        rest_opening: rest_opening.max(0.0),
    }
}

/// Modal fit of a bore between f_lo and f_max (`ModalBore::fit`): the flat form into `out`
/// (1 + 6 max_modes f64). Returns the number of modes.
/// # Safety
/// `points` holds 2 n_points f64; `out` 1 + 6 max_modes writable f64.
#[no_mangle]
pub unsafe extern "C" fn bore_modal(
    points: *const f64, n_points: usize, temperature: f64, radiation: u32, losses: u32,
    f_lo: f64, f_max: f64, max_modes: usize, out: *mut f64,
) -> usize {
    let bore = bore_refined(points, n_points);
    let m = ModalBore::fit(&bore, &Air::at(temperature), los(losses), rad(radiation), f_lo, f_max, max_modes);
    write_modal(&m, max_modes, out)
}

/// A bore `pre` + cylinder of variable length and `radius` + `post` (valve loops, a slide),
/// with the fixed parts computed once up to 1.4 f_max. Either part may have no points.
/// # Safety
/// `pre` holds 2 n_pre f64, `post` 2 n_post f64.
#[no_mangle]
pub unsafe extern "C" fn tunable_new(
    pre: *const f64, n_pre: usize, radius: f64, post: *const f64, n_post: usize,
    temperature: f64, radiation: u32, losses: u32, f_max: f64,
) -> *mut TunableBore {
    let (a, b) = (bore_refined(pre, n_pre), bore_refined(post, n_post));
    let tb = TunableBore::new(&a, radius.max(1e-5), &b, &Air::at(temperature), los(losses), rad(radiation), 1.4 * f_max);
    Box::into_raw(Box::new(tb))
}

/// # Safety
/// `tb` must come from `tunable_new` and not be used afterwards.
#[no_mangle]
pub unsafe extern "C" fn tunable_free(tb: *mut TunableBore) {
    drop(Box::from_raw(tb));
}

/// Modal fit with the cylinder `length` metres long; as `bore_modal`.
/// # Safety
/// `tb` from `tunable_new`; `out` 1 + 6 max_modes writable f64.
#[no_mangle]
pub unsafe extern "C" fn tunable_fit(tb: *const TunableBore, length: f64, f_lo: f64, f_max: f64, max_modes: usize, out: *mut f64) -> usize {
    let m = ModalBore::fit_response(&(*tb).response(length.max(0.0)), f_lo, f_max, max_modes);
    write_modal(&m, max_modes, out)
}

/// Lowest breath pressure (Pa) that starts the valve on the modal bore, and the frequency (Hz)
/// it starts at, into `out` (2 f64). The vocal tract (`tract`, n_tract modes; 0 for none) adds
/// in series. Returns 1, or 0 if it does not start below p_max.
/// # Safety
/// `modes` holds 1 + 6 n_modes f64, `tract` 1 + 6 n_tract f64; `out` 2 writable f64.
#[no_mangle]
pub unsafe extern "C" fn wind_threshold(
    modes: *const f64, n_modes: usize, tract: *const f64, n_tract: usize, temperature: f64,
    kind: u32, frequency: f64, q: f64, mu: f64, width: f64, rest_opening: f64, swept_area: f64,
    f_lo: f64, f_hi: f64, p_max: f64, out: *mut f64,
) -> u32 {
    let m = ModalBore::from_flat(std::slice::from_raw_parts(modes, 1 + 6 * n_modes));
    let t = if n_tract == 0 { ModalBore::default() } else { ModalBore::from_flat(std::slice::from_raw_parts(tract, 1 + 6 * n_tract)) };
    let v = valve(kind, frequency, q, mu, width, rest_opening, swept_area);
    match modal_threshold(&m, &t, &v, Air::at(temperature).rho, f_lo, f_hi.max(f_lo + 1.0), p_max) {
        Some((p, f)) => {
            std::slice::from_raw_parts_mut(out, 2).copy_from_slice(&[p, f]);
            1
        }
        None => 0,
    }
}

/// Pitch of `x` (NSDF, McLeod and Wyvill 2005): [frequency, clarity] into `out`. Returns 1, or
/// 0 for a silent or aperiodic signal.
/// # Safety
/// `x` holds n f64; `out` 2 writable f64.
#[no_mangle]
pub unsafe extern "C" fn pitch_nsdf(x: *const f64, n: usize, fs: f64, f_lo: f64, f_hi: f64, out: *mut f64) -> u32 {
    match pitch::nsdf(std::slice::from_raw_parts(x, n), fs, f_lo, f_hi) {
        Some(p) => {
            std::slice::from_raw_parts_mut(out, 2).copy_from_slice(&[p.frequency, p.clarity]);
            1
        }
        None => 0,
    }
}

/// A blown instrument for the audio thread: valve + modal bore (`WindInstrument`).
pub struct WindVoice {
    inst: WindInstrument,
}

/// A silent voice (no bore modes yet) with lips at 200 Hz.
#[no_mangle]
pub extern "C" fn wind_new(sample_rate: f64, temperature: f64) -> *mut WindVoice {
    let inst = WindInstrument::new(ModalBore::default(), Valve::lips(200.0), Air::at(temperature).rho, sample_rate);
    Box::into_raw(Box::new(WindVoice { inst }))
}

/// # Safety
/// `w` must come from `wind_new` and not be used afterwards.
#[no_mangle]
pub unsafe extern "C" fn wind_free(w: *mut WindVoice) {
    drop(Box::from_raw(w));
}

/// Swap the bore; a sounding note glides to the new resonances.
/// # Safety
/// `w` from `wind_new`; `modes` holds 1 + 6 n_modes f64.
#[no_mangle]
pub unsafe extern "C" fn wind_set_modes(w: *mut WindVoice, modes: *const f64, n_modes: usize) {
    (*w).inst.set_bore(ModalBore::from_flat(std::slice::from_raw_parts(modes, 1 + 6 * n_modes)));
}

/// Set the player's vocal tract, as modes of its impedance seen from the lips (n_modes = 0:
/// an ideal reservoir, mouth pressure = breath pressure).
/// # Safety
/// `w` from `wind_new`; `modes` holds 1 + 6 n_modes f64 (may be dangling when n_modes = 0).
#[no_mangle]
pub unsafe extern "C" fn wind_set_tract(w: *mut WindVoice, modes: *const f64, n_modes: usize) {
    let t = if n_modes == 0 { ModalBore::default() } else { ModalBore::from_flat(std::slice::from_raw_parts(modes, 1 + 6 * n_modes)) };
    (*w).inst.set_tract(t);
}

/// # Safety
/// `w` from `wind_new`.
#[no_mangle]
pub unsafe extern "C" fn wind_set_valve(w: *mut WindVoice, kind: u32, frequency: f64, q: f64, mu: f64, width: f64, rest_opening: f64, swept_area: f64) {
    (*w).inst.set_valve(valve(kind, frequency, q, mu, width, rest_opening, swept_area));
}

/// Mouth pressure target (Pa) with rise and fall times (s).
/// # Safety
/// `w` from `wind_new`.
#[no_mangle]
pub unsafe extern "C" fn wind_set_breath(w: *mut WindVoice, pressure: f64, rise: f64, fall: f64) {
    (*w).inst.set_breath(pressure, rise, fall);
}

/// # Safety
/// `w` from `wind_new`.
#[no_mangle]
pub unsafe extern "C" fn wind_set_noise(w: *mut WindVoice, level: f64) {
    (*w).inst.set_noise(level);
}

/// Run n samples. Writes gain x radiated pressure (Pa at 1 m) to `radiated`, and, when the
/// pointers are not null, the valve opening (m), mouthpiece pressure (Pa), flow (m^3/s) and
/// mouth pressure behind the valve (Pa).
/// # Safety
/// `w` from `wind_new`; each non-null pointer holds n writable f32.
#[no_mangle]
pub unsafe extern "C" fn wind_process(
    w: *mut WindVoice, n: usize, gain: f64, radiated: *mut f32, opening: *mut f32, p: *mut f32, u: *mut f32, mouth: *mut f32,
) {
    let inst = &mut (*w).inst;
    let slice = |ptr: *mut f32| if ptr.is_null() { None } else { Some(std::slice::from_raw_parts_mut(ptr, n)) };
    let (mut r, mut o, mut pp, mut uu, mut mm) = (slice(radiated), slice(opening), slice(p), slice(u), slice(mouth));
    for i in 0..n {
        let out = inst.step();
        let s = inst.last;
        if let Some(r) = r.as_deref_mut() {
            r[i] = (gain * out) as f32;
        }
        if let Some(o) = o.as_deref_mut() {
            o[i] = s.opening as f32;
        }
        if let Some(pp) = pp.as_deref_mut() {
            pp[i] = s.p as f32;
        }
        if let Some(uu) = uu.as_deref_mut() {
            uu[i] = s.u as f32;
        }
        if let Some(mm) = mm.as_deref_mut() {
            mm[i] = s.p_mouth as f32;
        }
    }
}

/// Pressure in the player's mouth now (Pa).
/// # Safety
/// `w` from `wind_new`.
#[no_mangle]
pub unsafe extern "C" fn wind_mouth_pressure(w: *const WindVoice) -> f64 {
    (*w).inst.last.p_mouth
}

// ---- the player's airway (F&R section 13.3) ------------------------------------------------
//
// Tongue position (x, y) in the plane of Story's (2005) mode coefficients, blending the measured
// vowels with the neutral tract (airway::blend); `glottis` is the glottal area in cm^2 (0:
// closed). See harmonics_core::acoustics::airway.

use harmonics_core::acoustics::airway::{self as aw, Glottis};
use harmonics_core::acoustics::BoreResponse;

fn glottis(area: f64) -> Glottis {
    if area > 0.0 { Glottis::Open(area) } else { Glottis::Closed }
}

/// Modal model of the airway impedance seen from the lips, up to f_max (Hz): the flat form into
/// `out` (1 + 6 max_modes f64). Returns the number of modes.
/// # Safety
/// `out` holds 1 + 6 max_modes writable f64.
#[no_mangle]
pub unsafe extern "C" fn airway_modal(q1: f64, q2: f64, glottis_area: f64, f_max: f64, max_modes: usize, out: *mut f64) -> usize {
    let (areas, dx) = aw::blend(q1, q2);
    let (b, rad) = aw::airway(&areas, dx, glottis(glottis_area));
    let resp = BoreResponse::of(&b, &aw::body_air(), aw::AIRWAY_LOSSES, rad, 1.4 * f_max);
    let m = ModalBore::fit_broad(&resp, 60.0, f_max, 6.0, 1e-3);
    write_modal(&m, max_modes, out)
}

/// The airway's profile from the lips inward: up to `max_points` (x, r) pairs in m (a step is two
/// points at one x). Returns the number of points; the end condition is open (glottis open) or
/// closed.
/// # Safety
/// `out` holds 2 max_points writable f64.
#[no_mangle]
pub unsafe extern "C" fn airway_profile(q1: f64, q2: f64, glottis_area: f64, max_points: usize, out: *mut f64) -> usize {
    let (areas, dx) = aw::blend(q1, q2);
    let (b, _) = aw::airway(&areas, dx, glottis(glottis_area));
    let out = std::slice::from_raw_parts_mut(out, 2 * max_points);
    let mut n = 0;
    let mut x = 0.0;
    for s in &b.segments {
        for (xx, r) in [(x, s.r_in), (x + s.length, s.r_out)] {
            if n < max_points {
                out[2 * n] = xx;
                out[2 * n + 1] = r;
                n += 1;
            }
        }
        x += s.length;
    }
    n
}

/// The 44 tract areas (cm^2), glottis to lips, and the section length (cm) as the return value.
/// # Safety
/// `out` holds 44 writable f64.
#[no_mangle]
pub unsafe extern "C" fn airway_areas(q1: f64, q2: f64, out: *mut f64) -> f64 {
    let (areas, dx) = aw::blend(q1, q2);
    std::slice::from_raw_parts_mut(out, 44).copy_from_slice(&areas);
    dx
}

/// Articulation (q1, q2) closest to measured vowel i (0 /i/, 1 /ɑ/, 2 /u/) into `out`.
/// # Safety
/// `out` holds 2 writable f64.
#[no_mangle]
pub unsafe extern "C" fn airway_vowel(i: usize, out: *mut f64) {
    let (q1, q2) = aw::coefficients(&aw::VOWELS[i.min(2)]);
    std::slice::from_raw_parts_mut(out, 2).copy_from_slice(&[q1, q2]);
}
