//! Playable instruments: excitation mechanisms coupled to resonators (F&R chapters 13-14).

pub mod wind;

pub use wind::{modal_threshold, operating_point, threshold, Valve, ValveKind, WindInstrument, WindSample};
