"""Reference model for bores (F&R chapter 8): direct integration of the 1-D wave equation.

The engine multiplies closed-form transfer matrices. This reference does not: it integrates
the telegrapher form of Webster's equation (F&R Eq. 8.38) with scipy, with the wall-loss
parameters evaluated at the local radius r(x):

    dp/dx = -Gamma(x) Zc(x) U,     dU/dx = -Gamma(x) / Zc(x) p,

from the open end (p = Z_L U) back to the input. Air and loss formulas follow
Benade (1968) and Keefe (1984), the same physics as the book's Eqs. 8.10-8.15.
"""

from __future__ import annotations

import numpy as np
from scipy.integrate import solve_ivp


def air(temperature: float = 20.0) -> dict:
    dt = temperature - 26.85
    return {
        "rho": 1.1769 * (1 - 0.00335 * dt),
        "c": 347.23 * (1 + 0.00166 * dt),
        "eta": 1.846e-5 * (1 + 0.0025 * dt),
    }


def propagation(a: dict, omega: float, radius: float, losses: bool = True) -> tuple[complex, complex]:
    """Gamma (1/m) and the impedance factor z (Keefe 1984)."""
    k = omega / a["c"]
    if not losses:
        return 1j * k, 1.0 + 0j
    rv = radius * np.sqrt(omega * a["rho"] / a["eta"])
    z = 1 + 0.369 / rv - 1j * (0.369 / rv + 1.149 / rv**2 + 0.303 / rv**3)
    gamma = k * (1.045 / rv + 1.080 / rv**2 + 0.750 / rv**3 + 1j * (1 + 1.045 / rv))
    return gamma, z


def input_impedance(radius_fn, length: float, freq: float, z_load: complex | None, temperature: float = 20.0,
                    losses: bool = True) -> complex:
    """Z_in of the profile r(x), 0 <= x <= length. z_load None means a closed end."""
    a = air(temperature)
    omega = 2 * np.pi * freq

    def rhs(x, y):
        p, u = y[0] + 1j * y[1], y[2] + 1j * y[3]
        r = radius_fn(x)
        g, z = propagation(a, omega, r, losses)
        zc = a["rho"] * a["c"] * z / (np.pi * r * r)
        dp, du = -g * zc * u, -g / zc * p
        return [dp.real, dp.imag, du.real, du.imag]

    if z_load is None:
        y0 = [1.0, 0.0, 0.0, 0.0]
    else:
        y0 = [z_load.real, z_load.imag, 1.0, 0.0]
    sol = solve_ivp(rhs, (length, 0.0), y0, method="DOP853", rtol=1e-11, atol=1e-14)
    p, u = sol.y[0, -1] + 1j * sol.y[1, -1], sol.y[2, -1] + 1j * sol.y[3, -1]
    return p / u
