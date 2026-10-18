"""The bore engine (PyO3) against independent references (F&R chapter 8):
SciPy special functions, direct integration of the wave equation, and openwind (Inria).
"""

import warnings

import numpy as np
import pytest
from scipy import special

import harmonics_engine as he
from harmonics_ref import bore as ref

warnings.filterwarnings("ignore", category=SyntaxWarning)


def test_bessel_j1_and_struve_h1_match_scipy():
    x = np.concatenate([np.linspace(1e-6, 12, 400), np.linspace(12, 60, 400)])
    np.testing.assert_allclose(he.bessel_j1(list(x)), special.j1(x), rtol=1e-10, atol=1e-13)
    np.testing.assert_allclose(he.struve_h1(list(x)), special.struve(1, x), rtol=1e-10, atol=1e-13)


def zin(bore, freqs, **kw):
    re, im = bore.input_impedance(list(freqs), **kw)
    return np.asarray(re) + 1j * np.asarray(im)


@pytest.mark.parametrize("losses", [False, True])
def test_cone_and_horn_match_direct_integration(losses):
    # Fig. 8.15 cone (1 m, 1 cm throat, 10 cm mouth) and an exponential horn, closed far end
    # (no radiation model involved: this checks propagation only).
    cases = [
        (he.Bore.cone(1.0, 0.005, 0.05).subdivided(0.005), lambda x: 0.005 + 0.045 * x, 1.0),
        (he.Bore.exponential(0.8, 0.006, 0.06, 3200), lambda x: 0.006 * np.exp(np.log(10) / 0.8 * x), 0.8),
    ]
    for engine_bore, r_fn, length in cases:
        for f in (90.0, 350.0, 1100.0):
            z_engine = zin(engine_bore, [f], radiation="closed", wall_losses=losses)[0]
            z_ref = ref.input_impedance(r_fn, length, f, None, losses=losses)
            # Lossless: same physics, different numerics (the horn is 3200 straight cones:
            # error ~ dx^2, measured 9e-8). Lossy: the engine takes the loss parameters at
            # each segment's mean radius, the reference at every point.
            tol = 1e-6 if not losses else 2e-4
            assert abs(z_engine - z_ref) / abs(z_ref) < tol, (f, z_engine, z_ref)


def test_curved_horn_converges_at_second_order():
    r = lambda x: 0.006 * np.exp(np.log(10) / 0.8 * x)
    z_ref = ref.input_impedance(r, 0.8, 350.0, None, losses=False)
    errs = [abs(zin(he.Bore.exponential(0.8, 0.006, 0.06, n), [350.0], radiation="closed", wall_losses=False)[0] - z_ref)
            for n in (200, 800)]
    assert 14 < errs[0] / errs[1] < 18  # 4x the segments, 16x smaller error


@pytest.fixture(scope="module")
def openwind():
    return pytest.importorskip("openwind")


@pytest.fixture(scope="module")
def ow_air(openwind):
    """openwind's air at 20 C (50 % humidity, CO2), as (rho, c, eta, gamma, nu) for our engine."""
    from openwind.continuous.physics import Physics
    p = Physics(20)
    rho, c, mu, kappa, cp, gamma = (p.rho(0), p.c(0), p.mu(0), p.kappa(0), p.Cp(0), p.gamma(0))
    return (float(rho), float(c), float(mu), float(gamma), float(np.sqrt(mu * cp / kappa)))


@pytest.mark.parametrize("diameter", [0.02, 0.10])
def test_fig_8_11_cylinders_match_openwind(openwind, ow_air, diameter):
    # Fig. 8.11: open cylinders 1 m long, 2 cm and 10 cm diameter, unflanged.
    freqs = np.linspace(40, 2000, 400)
    r = diameter / 2
    ow = openwind.ImpedanceComputation(freqs, [[0.0, r], [1.0, r]], temperature=20, losses=True,
                                      radiation_category="unflanged_non_causal")
    ours = zin(he.Bore.cylinder(1.0, r), freqs, radiation="unflanged", air=ow_air)
    # openwind solves the same equations by finite elements with exact (Bessel-function) wall
    # losses; we multiply transfer matrices with Keefe's expansion. Both use the Silva et al.
    # (2009) radiation fit ("unflanged_non_causal"; openwind's default "unflanged" is a
    # low-frequency Pade form). Measured agreement: median 6e-6 (2 cm), 1e-7 (10 cm).
    peaks_ours = [p[0] for p in he.Bore.cylinder(1.0, r).impedance_peaks(40, 2000, air=ow_air)]
    mag = np.abs(ow.impedance)
    peaks_ow = freqs[1:-1][(mag[1:-1] > mag[:-2]) & (mag[1:-1] > mag[2:])]
    for fo in peaks_ow[:8]:
        nearest = min(peaks_ours, key=lambda f: abs(f - fo))
        assert abs(nearest - fo) < max(0.001 * fo, freqs[1] - freqs[0]), (fo, nearest)
    rel = np.abs(ours - ow.impedance) / np.abs(ow.impedance)
    assert np.median(rel) < 1e-4 and rel.max() < 1e-3, (np.median(rel), rel.max())


def test_fig_8_15_cone_matches_openwind(openwind, ow_air):
    freqs = np.linspace(40, 1500, 600)
    ow = openwind.ImpedanceComputation(freqs, [[0.0, 0.005], [1.0, 0.05]], temperature=20, losses=True,
                                      radiation_category="unflanged_non_causal", spherical_waves=False)
    ours = zin(he.Bore.cone(1.0, 0.005, 0.05).subdivided(0.005), freqs, radiation="unflanged", air=ow_air)
    rel = np.abs(ours - ow.impedance) / np.abs(ow.impedance)
    # Loss parameters per 5 mm segment at the mean radius vs openwind's continuous profile.
    assert np.median(rel) < 1e-3 and rel.max() < 1e-2, (np.median(rel), rel.max())
