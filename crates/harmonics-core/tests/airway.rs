//! The player's airway against measurements: MRI area functions (Story 2008), the impedance of
//! the vocal tract at the lips (Hanna et al. 2016; Boutin et al. 2015), and the resonances
//! below the glottis (Lulich et al. 2012).

use harmonics_core::acoustics::airway::*;
use harmonics_core::acoustics::{Bore, Radiation, Segment};
use harmonics_core::analysis::resonance::{peaks, Peak};
use std::f64::consts::PI;

fn tube(areas: &[f64], section_cm: f64) -> Bore {
    let segments = areas
        .iter()
        .map(|&a| {
            let r = (a / PI).sqrt() / 100.0;
            Segment { length: section_cm / 100.0, r_in: r, r_out: r }
        })
        .collect();
    Bore { segments }
}

fn rel(a: f64, b: f64) -> f64 {
    (a / b - 1.0).abs()
}

/// Peaks of |Z| at the lips looking into the airway.
fn airway_peaks(areas: &[f64], glottis: Glottis) -> Vec<Peak> {
    let air = body_air();
    let (b, rad) = airway(areas, SECTION_CM, glottis);
    peaks(|f| b.input_impedance(&air, AIRWAY_LOSSES, rad, 2.0 * PI * f).abs(), 20.0, 3600.0, 4000)
}

#[test]
fn formants_of_measured_vowels_match_storys_calculation() {
    // Glottis as an ideal flow source, lips radiating: formants are the peaks of U_lips / U_glottis.
    let air = body_air();
    for v in &VOWELS {
        let b = tube(&v.area, v.section_cm);
        let f: Vec<f64> = peaks(|f| b.flow_transfer(&air, AIRWAY_LOSSES, Radiation::Unflanged, 2.0 * PI * f).abs(), 150.0, 3600.0, 4000)
            .iter()
            .map(|p| p.frequency)
            .collect();
        eprintln!("/{}/: model {:?}, Story (2008) calculated {:?}", v.name, &f[..3], v.formants);
        for (k, (fk, sk)) in f.iter().zip(v.formants).enumerate() {
            // Measured: within 2-6 %; Story's own model differs from ours in the lip radiation.
            assert!(rel(*fk, sk) < 0.08, "/{}/ F{}: {fk} Hz against {sk} Hz", v.name, k + 1);
        }
    }
}

#[test]
fn closed_tract_impedance_is_near_hanna_2016() {
    // Neutral vowel, glottis closed, seen from the lips. Hanna et al. (2016) Table II, mean of
    // 7 men: maxima 210, 940, 2075, 3105 Hz with 3.9, 8.3, 12, 11 MPa s/m^3. The model's tract
    // is Story's speaker, not theirs: its cavity is smaller, so its peaks are higher.
    let p = airway_peaks(&articulate(0.0, 0.0), Glottis::Closed);
    let measured = [(210.0, 3.9e6), (940.0, 8.3e6), (2075.0, 12e6), (3105.0, 11e6)];
    for (k, (f, z)) in measured.iter().enumerate() {
        eprintln!("peak {k}: model {:.0} Hz {:.1} MPa s/m^3; measured {f} Hz {:.1}", p[k].frequency, p[k].magnitude / 1e6, z / 1e6);
        assert!(rel(p[k].frequency, *f) < 0.25, "peak {k} frequency");
        assert!(p[k].magnitude / z > 0.4 && p[k].magnitude / z < 2.5, "peak {k} height");
    }
    // The lowest peak's height is the one quantity fitted (by the wall damping).
    assert!(rel(p[0].magnitude, 3.9e6) < 0.1);
}

#[test]
fn open_airway_while_playing_is_near_boutin_2015() {
    // Trombone players, glottis open: tract peaks in 200-325 Hz and 513-985 Hz (Boutin et al.
    // 2015), far below the bore's peaks (17-26 MPa s/m^3). Heights: means 1.6 and 1.3 MPa s/m^3
    // for trombone; trumpet players show 1-10 (Chen et al. 2012). The model's are 5.4 and 2.2.
    let p = airway_peaks(&articulate(0.0, 0.0), Glottis::Open(1.0));
    eprintln!("open airway peaks: {:?}", p.iter().take(3).map(|x| (x.frequency.round(), (x.magnitude / 1e5).round() / 10.0)).collect::<Vec<_>>());
    assert!((200.0..325.0).contains(&p[0].frequency) && (513.0..985.0).contains(&p[1].frequency));
    assert!(p[0].magnitude < 10e6 && p[1].magnitude < 10e6, "tract peaks above the measured range");
}

#[test]
fn subglottal_resonances_match_lulich_2012() {
    // Seen from the glottis, the airway below it: Sg1-Sg3 of 25 men, 554, 1327, 2179 Hz.
    let air = body_air();
    let b = Bore::cylinder(SUBGLOTTAL_LENGTH_CM / 100.0, SUBGLOTTAL_RADIUS_CM / 100.0);
    let p = peaks(|f| b.input_impedance(&air, AIRWAY_LOSSES, Radiation::Open, 2.0 * PI * f).abs(), 100.0, 3000.0, 3000);
    for (k, f) in [554.0, 1327.0, 2179.0].iter().enumerate() {
        eprintln!("Sg{}: model {:.0} Hz, measured {f}", k + 1, p[k].frequency);
        assert!(rel(p[k].frequency, *f) < 0.12);
    }
}

#[test]
fn two_mode_articulation_spans_the_vowels() {
    // Story's two shape modes approximate each measured vowel. With the airway's damping the
    // close F1-F2 pair of /ɑ/ merges into one broad peak, so we check F1 (within 25 %) and the
    // vowel space: /ɑ/ has the highest F1, /i/ the highest second peak.
    let air = body_air();
    let mut f1 = Vec::new();
    let mut f2 = Vec::new();
    for v in &VOWELS {
        let (q1, q2) = coefficients(v);
        let b = tube(&articulate(q1, q2), SECTION_CM);
        let f: Vec<f64> = peaks(|f| b.flow_transfer(&air, AIRWAY_LOSSES, Radiation::Unflanged, 2.0 * PI * f).abs(), 150.0, 3600.0, 4000)
            .iter()
            .map(|p| p.frequency)
            .collect();
        eprintln!("/{}/ at q = ({q1:.2}, {q2:.2}): {:?}", v.name, &f[..2]);
        assert!(rel(f[0], v.formants[0]) < 0.25, "/{}/ F1 {} against {}", v.name, f[0], v.formants[0]);
        f1.push(f[0]);
        f2.push(f[1]);
    }
    assert!(f1[1] > f1[0] && f1[1] > f1[2], "/ɑ/ should have the highest F1: {f1:?}");
    assert!(f2[0] > f2[2], "/i/ should have a higher second peak than /u/: {f2:?}");
}

#[test]
fn blended_tongue_hits_the_measured_vowels() {
    // At each vowel's point the blend is that measured shape; at (0, 0) the neutral tract.
    for v in &VOWELS {
        let (q1, q2) = coefficients(v);
        let (a, dx) = blend(q1, q2);
        assert!((dx - v.section_cm).abs() < 1e-9);
        assert!(a.iter().zip(v.area).all(|(x, y)| (x - y.max(0.05)).abs() < 1e-9), "/{}/", v.name);
    }
    let (a, dx) = blend(0.0, 0.0);
    assert!((dx - SECTION_CM).abs() < 1e-12 && a == articulate(0.0, 0.0));
    // Far outside the triangle the shape stays a mixture: never narrower than every vowel.
    let (far, _) = blend(-30.0, 9.0);
    let neutral = articulate(0.0, 0.0);
    for (k, a) in far.iter().enumerate() {
        let lo = VOWELS.iter().map(|v| v.area[k]).fold(neutral[k], f64::min);
        assert!(*a >= lo.max(0.05) - 1e-9);
    }
}
