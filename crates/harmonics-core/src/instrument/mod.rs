//! Playable instruments: excitation mechanisms coupled to resonators (F&R chapters 13-14).

pub mod wind;

pub use wind::{operating_point, threshold, Valve, ValveKind, WindInstrument, WindSample};
