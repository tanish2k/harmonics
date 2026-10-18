"""Reference models for the mass-spring-damper (F&R chapter 1).

Slow and plain on purpose: these functions follow the book's equations
line by line, so the Rust engine can be tested against them.
"""

from __future__ import annotations

import numpy as np
from scipy.integrate import solve_ivp


def from_f0_q(f0: float, q: float, m: float) -> tuple[float, float, float]:
    """(m, K, R) from natural frequency, quality factor and mass (Eq. 1.42: Q = omega0 / 2 alpha)."""
    w0 = 2 * np.pi * f0
    return m, m * w0**2, m * w0 / q


def free_displacement(m: float, k: float, r: float, x0: float, v0: float, t: np.ndarray) -> np.ndarray:
    """Eq. 1.38 (underdamped), Eq. 1.40 generalised (critical), and the overdamped form."""
    t = np.asarray(t, dtype=float)
    alpha = r / (2 * m)
    w0sq = k / m
    q = alpha**2 - w0sq
    if abs(q) <= 1e-12 * w0sq:
        return np.exp(-alpha * t) * (x0 + (v0 + alpha * x0) * t)
    if q < 0:
        wd = np.sqrt(-q)
        return np.exp(-alpha * t) * (x0 * np.cos(wd * t) + (v0 + alpha * x0) / wd * np.sin(wd * t))
    b = np.sqrt(q)
    return x0 * (np.exp((b - alpha) * t) + np.exp(-(b + alpha) * t)) / 2 + (v0 + alpha * x0) * (
        np.exp((b - alpha) * t) - np.exp(-(b + alpha) * t)
    ) / (2 * b)


def receptance(m: float, k: float, r: float, omega: np.ndarray) -> np.ndarray:
    """Complex x/F in the steady state (Eq. 1.60): 1 / (K - m omega^2 + j omega R)."""
    omega = np.asarray(omega, dtype=float)
    return 1.0 / (k - m * omega**2 + 1j * omega * r)


def driven_response_ivp(m: float, k: float, r: float, force, t_end: float, t_eval: np.ndarray) -> np.ndarray:
    """Integrate m x'' + R x' + K x = force(t) from rest with scipy (tight tolerances)."""

    def rhs(t, s):
        x, v = s
        return [v, (force(t) - r * v - k * x) / m]

    sol = solve_ivp(rhs, (0.0, t_end), [0.0, 0.0], t_eval=t_eval, method="DOP853", rtol=1e-11, atol=1e-14)
    return sol.y[0]
