"""The Rust engine (via PyO3) against the numpy/scipy reference (F&R chapter 1).

The Rust tests check the engine against closed forms in Rust. These tests
use independent code: numpy closed forms written from the book, and scipy's
DOP853 integrator for driven motion.
"""

import numpy as np
import pytest

import harmonics_engine as he
from harmonics_ref import sdof as ref

FS = 48_000.0


@pytest.mark.parametrize("q", [0.2, 0.5, 2.0, 10.0, 300.0])
def test_free_response_matches_reference_closed_form(q):
    m, k, r = ref.from_f0_q(150.0, q, 0.02)
    osc = he.Sdof(m, k, r, FS)
    osc.set_state(1e-3, 0.3)
    n = 12_000
    x = np.asarray(osc.free_response(n))
    t = np.arange(n) / FS
    expected = ref.free_displacement(m, k, r, 1e-3, 0.3, t)
    scale = np.max(np.abs(expected))
    assert np.max(np.abs(x - expected)) < 1e-11 * scale


def test_suddenly_applied_sine_matches_scipy_fig_1_15():
    # F&R Fig. 1.15: Q = 10, drive at f/f0 = 1.2, force switched on at t = 0.
    f0, q = 100.0, 10.0
    m, k, r = ref.from_f0_q(f0, q, 0.01)
    f = 1.2 * f0
    n = int(0.3 * FS)
    osc = he.Sdof(m, k, r, FS)
    x = np.asarray(osc.drive_sine(1.0, f, n))
    t = (np.arange(n) + 1) / FS  # the engine reports x after each step
    expected = ref.driven_response_ivp(m, k, r, lambda tt: np.sin(2 * np.pi * f * tt), t[-1], t)
    scale = np.max(np.abs(expected))
    # The sampled force is held over each step; the error is second order in the step.
    assert np.max(np.abs(x - expected)) < 2e-4 * scale


def test_receptance_matches_eq_1_60():
    m, k, r = ref.from_f0_q(200.0, 25.0, 0.01)
    w = 2 * np.pi * np.geomspace(20.0, 2000.0, 101)
    mag, phase = (np.asarray(a) for a in he.receptance(m, k, r, list(w)))
    h = ref.receptance(m, k, r, w)
    np.testing.assert_allclose(mag, np.abs(h), rtol=1e-12)
    np.testing.assert_allclose(phase, np.angle(h), atol=1e-12)


def test_engine_rejects_invalid_parameters():
    with pytest.raises(ValueError):
        he.Sdof(0.0, 1.0, 0.0, FS)
