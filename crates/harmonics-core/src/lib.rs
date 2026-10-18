//! Physical models of musical instruments, after Fletcher & Rossing,
//! *The Physics of Musical Instruments* ("F&R").
//!
//! Every model is written once, here, in `f64`. The same code runs in native
//! tests, in the browser (WASM in an `AudioWorklet`, see `harmonics-wasm`) and
//! in Python notebooks. Each model cites the book equations it implements, and
//! the tests check it against those equations.
//!
//! Modules
//! - [`osc`]: lumped oscillators (F&R ch. 1).
//! - [`drive`]: excitation signals (forces) for the oscillators.
//! - [`analysis`]: closed-form results (free response, frequency response) and peak finding.
//! - [`acoustics`]: air columns, pipes and horns (F&R ch. 8).
//! - [`instrument`]: playable instruments: a lip or reed valve blown into a bore (F&R ch. 13-14).
//! - [`special`], [`fft`], [`linalg`]: Bessel/Struve functions, a radix-2 FFT, least squares.

pub mod acoustics;
pub mod analysis;
pub mod complex;
pub mod drive;
pub mod fft;
pub mod instrument;
pub mod linalg;
pub mod osc;
pub mod special;

pub use complex::C64;
pub use osc::sdof::{Damping, Sdof, SdofParams};
