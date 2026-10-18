//! The player's airway: vocal tract, glottis and the airway below it, seen from the lips
//! (F&R section 13.3: its impedance Z_t acts in series with the instrument).
//!
//! Shape: the vocal tract area function of one adult male speaker measured by MRI, from the
//! glottis to the lips in 44 sections. Articulation follows Story (2005), JASA 117, 3231: the
//! diameter of each section is Omega(i) + q1 phi1(i) + q2 phi2(i), a neutral tract plus two
//! shape modes (Table III), so two numbers move the tongue through the vowel space; the area
//! is (pi/4) d^2. For checks we also carry three measured vowels of the same speaker from
//! Story (2008), JASA 123, 327, Table I.
//!
//! Below the glottis: one effective duct, 19.5 cm long and 9.5 mm in radius, open at its far
//! end, which reproduces the measured subglottal resonances (Hanna et al. 2018, JASA 143, 2639).
//!
//! Walls: soft tissue (`Losses::Tissue`). Air at body temperature, 37 C.

use super::air::Air;
use super::bore::{Bore, Segment};
use super::losses::Losses;
use super::radiation::Radiation;

/// Air in the airway (C).
pub const BODY_TEMPERATURE: f64 = 37.0;
/// Section length of Story's 44-section area functions (cm): c / (2 Fs) of his model.
pub const SECTION_CM: f64 = 0.396825;

/// Story (2005) Table III: neutral diameter Omega (cm) and modes phi1, phi2, glottis to lips.
pub const NEUTRAL: [f64; 44] = [
    0.636, 0.561, 0.561, 0.550, 0.598, 0.895, 1.187, 1.417, 1.380, 1.273, 1.340, 1.399, 1.433, 1.506, 1.493, 1.473, 1.499, 1.529,
    1.567, 1.601, 1.591, 1.547, 1.570, 1.546, 1.532, 1.496, 1.429, 1.425, 1.496, 1.608, 1.668, 1.757, 1.842, 1.983, 2.073, 2.123,
    2.194, 2.175, 2.009, 1.785, 1.675, 1.539, 1.405, 1.312,
];
pub const PHI1: [f64; 44] = [
    0.018, 0.001, -0.013, -0.025, -0.036, -0.048, -0.062, -0.076, -0.093, -0.111, -0.130, -0.149, -0.167, -0.183, -0.196, -0.204,
    -0.207, -0.203, -0.193, -0.175, -0.151, -0.119, -0.082, -0.041, 0.004, 0.051, 0.097, 0.141, 0.181, 0.214, 0.240, 0.257, 0.264,
    0.260, 0.246, 0.224, 0.194, 0.159, 0.122, 0.087, 0.057, 0.038, 0.034, 0.048,
];
pub const PHI2: [f64; 44] = [
    -0.013, -0.007, -0.029, -0.059, -0.088, -0.108, -0.120, -0.123, -0.118, -0.107, -0.092, -0.075, -0.056, -0.035, -0.014, 0.008,
    0.032, 0.057, 0.084, 0.111, 0.138, 0.164, 0.188, 0.206, 0.218, 0.221, 0.214, 0.195, 0.164, 0.121, 0.070, 0.013, -0.046, -0.100,
    -0.143, -0.167, -0.165, -0.132, -0.066, 0.031, 0.148, 0.264, 0.346, 0.338,
];

/// A measured vowel: section length (cm) and areas (cm^2), glottis to lips.
pub struct Vowel {
    pub name: &'static str,
    pub section_cm: f64,
    pub area: [f64; 44],
    /// Formants F1-F3 (Hz) that Story (2008) Table II calculated for this area function.
    pub formants: [f64; 3],
}

/// Story (2008) Table I (the 2002 scans) and Table II (calculated formants).
pub const VOWELS: [Vowel; 3] = [
    Vowel {
        name: "i",
        section_cm: 0.384,
        area: [
            0.51, 0.59, 0.62, 0.72, 1.24, 2.30, 3.30, 3.59, 3.22, 2.86, 3.00, 3.61, 4.39, 4.95, 5.17, 5.16, 5.18, 5.26, 5.20, 5.02, 4.71,
            4.13, 3.43, 2.83, 2.32, 1.83, 1.46, 1.23, 1.08, 0.94, 0.80, 0.67, 0.55, 0.46, 0.40, 0.36, 0.35, 0.35, 0.38, 0.51, 0.74,
            0.92, 0.96, 0.91,
        ],
        formants: [325.0, 2139.0, 2976.0],
    },
    Vowel {
        name: "ɑ",
        section_cm: 0.388,
        area: [
            0.56, 0.62, 0.66, 0.78, 0.97, 1.16, 1.12, 0.82, 0.55, 0.45, 0.37, 0.29, 0.21, 0.15, 0.16, 0.25, 0.34, 0.43, 0.54, 0.61, 0.67,
            0.98, 1.76, 2.75, 3.52, 4.08, 4.74, 5.61, 6.60, 7.61, 8.48, 9.06, 9.29, 9.26, 9.06, 8.64, 7.91, 6.98, 6.02, 5.13, 4.55,
            4.52, 4.71, 4.72,
        ],
        formants: [694.0, 942.0, 2948.0],
    },
    Vowel {
        name: "u",
        section_cm: 0.445,
        area: [
            0.54, 0.61, 0.66, 0.75, 1.13, 1.99, 2.83, 2.90, 2.52, 2.40, 2.83, 3.56, 3.99, 3.89, 3.50, 3.04, 2.64, 2.44, 2.31, 2.07, 1.80,
            1.52, 1.14, 0.74, 0.42, 0.22, 0.14, 0.20, 0.47, 0.89, 1.15, 1.42, 2.17, 3.04, 3.69, 4.70, 5.74, 5.41, 3.82, 2.34, 1.35,
            0.65, 0.29, 0.16,
        ],
        formants: [314.0, 702.0, 2298.0],
    },
];

/// Smallest area kept anywhere (cm^2): a nearly closed tongue still leaves a narrow channel.
const MIN_AREA: f64 = 0.05;

/// Areas (cm^2), glottis to lips, for the articulation (q1, q2) of Story's model.
pub fn articulate(q1: f64, q2: f64) -> [f64; 44] {
    let mut a = [0.0; 44];
    for i in 0..44 {
        let d = (NEUTRAL[i] + q1 * PHI1[i] + q2 * PHI2[i]).max(0.0);
        a[i] = (std::f64::consts::PI / 4.0 * d * d).max(MIN_AREA);
    }
    a
}

/// Mode coefficients (q1, q2) closest to a measured vowel (least squares on diameters).
pub fn coefficients(v: &Vowel) -> (f64, f64) {
    let d: Vec<f64> = v.area.iter().zip(NEUTRAL).map(|(a, o)| (4.0 * a / std::f64::consts::PI).sqrt() - o).collect();
    let (mut s11, mut s12, mut s22, mut b1, mut b2) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for i in 0..44 {
        s11 += PHI1[i] * PHI1[i];
        s12 += PHI1[i] * PHI2[i];
        s22 += PHI2[i] * PHI2[i];
        b1 += PHI1[i] * d[i];
        b2 += PHI2[i] * d[i];
    }
    let det = s11 * s22 - s12 * s12;
    ((b1 * s22 - b2 * s12) / det, (b2 * s11 - b1 * s12) / det)
}

/// A tongue position between measured shapes: the point (x, y) in the plane of Story's mode
/// coefficients, where the neutral tract sits at (0, 0) and each measured vowel at its own
/// `coefficients`. The shape is a linear blend of the two vowels and the neutral tract of the
/// triangle the point lies in (points outside the vowels' triangle move to its edge), so every
/// shape stays a mixture of measured ones. Returns the 44 areas (cm^2) and the section length (cm).
pub fn blend(x: f64, y: f64) -> ([f64; 44], f64) {
    let neutral = articulate(0.0, 0.0);
    let corners: Vec<((f64, f64), [f64; 44], f64)> = VOWELS.iter().map(|v| (coefficients(v), v.area, v.section_cm)).collect();
    // Barycentric weights of p in triangle (a, b, c).
    let bary = |p: (f64, f64), a: (f64, f64), b: (f64, f64), c: (f64, f64)| {
        let det = (b.1 - c.1) * (a.0 - c.0) + (c.0 - b.0) * (a.1 - c.1);
        let wa = ((b.1 - c.1) * (p.0 - c.0) + (c.0 - b.0) * (p.1 - c.1)) / det;
        let wb = ((c.1 - a.1) * (p.0 - c.0) + (a.0 - c.0) * (p.1 - c.1)) / det;
        (wa, wb, 1.0 - wa - wb)
    };
    let o = (0.0, 0.0);
    // The sub-triangle (neutral, vowel i, vowel j) holding p; else the one it is nearest to.
    // (vowel i, vowel j, weights, distance outside the triangle)
    type Pick = (usize, usize, (f64, f64, f64), f64);
    let mut best: Option<Pick> = None;
    for (i, j) in [(0, 1), (1, 2), (2, 0)] {
        let w = bary((x, y), o, corners[i].0, corners[j].0);
        let outside = (-w.0).max(-w.1).max(-w.2).max(0.0);
        if best.as_ref().is_none_or(|b| outside < b.3) {
            best = Some((i, j, w, outside));
        }
    }
    let (i, j, w, _) = best.unwrap();
    // Clamp to the triangle and renormalise.
    let (w0, w1, w2) = (w.0.max(0.0), w.1.max(0.0), w.2.max(0.0));
    let sum = w0 + w1 + w2;
    let (w0, w1, w2) = (w0 / sum, w1 / sum, w2 / sum);
    let mut a = [0.0; 44];
    for k in 0..44 {
        a[k] = (w0 * neutral[k] + w1 * corners[i].1[k] + w2 * corners[j].1[k]).max(MIN_AREA);
    }
    (a, w0 * SECTION_CM + w1 * corners[i].2 + w2 * corners[j].2)
}

/// The state of the glottis while playing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Glottis {
    /// Closed: the tract is a cavity closed at the larynx.
    Closed,
    /// Open with this area (cm^2): the tract continues through the glottis into the trachea.
    Open(f64),
}

/// Below the glottis: Hanna et al. (2018), one open duct (cm).
pub const SUBGLOTTAL_LENGTH_CM: f64 = 19.5;
pub const SUBGLOTTAL_RADIUS_CM: f64 = 0.95;
/// Length of the glottal opening (cm).
const GLOTTIS_LENGTH_CM: f64 = 0.3;

/// The airway seen from the lips: the tract reversed (lips first), then the glottis and the duct
/// below it if the glottis is open. Returns the bore and its far-end condition. `areas` are the
/// tract sections (cm^2) from the glottis to the lips, each `section_cm` long.
pub fn airway(areas: &[f64], section_cm: f64, glottis: Glottis) -> (Bore, Radiation) {
    let cyl = |len_cm: f64, area_cm2: f64| {
        let r = (area_cm2.max(MIN_AREA) / std::f64::consts::PI).sqrt() / 100.0;
        Segment { length: len_cm / 100.0, r_in: r, r_out: r }
    };
    let mut segments: Vec<Segment> = areas.iter().rev().map(|&a| cyl(section_cm, a)).collect();
    match glottis {
        Glottis::Closed => (Bore { segments }, Radiation::Closed),
        Glottis::Open(area) => {
            segments.push(cyl(GLOTTIS_LENGTH_CM, area));
            let sub = std::f64::consts::PI * SUBGLOTTAL_RADIUS_CM * SUBGLOTTAL_RADIUS_CM;
            segments.push(cyl(SUBGLOTTAL_LENGTH_CM, sub));
            (Bore { segments }, Radiation::Open)
        }
    }
}

/// The air in the airway.
pub fn body_air() -> Air {
    Air::at(BODY_TEMPERATURE)
}

/// Losses in the airway.
pub const AIRWAY_LOSSES: Losses = Losses::Tissue;
