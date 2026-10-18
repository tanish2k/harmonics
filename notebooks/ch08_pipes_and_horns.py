import marimo

__generated_with = "0.25.1"
app = marimo.App(width="medium")


@app.cell
def _():
    import warnings

    import marimo as mo
    import matplotlib.pyplot as plt
    import numpy as np

    import harmonics_engine as he

    warnings.filterwarnings("ignore")
    return he, mo, np, plt


@app.cell
def _(mo):
    mo.md(r"""
    # Chapter 8 lab: pipes and horns

    This notebook makes F&R's chapter 8 figures again from the engine (`acoustics::Bore`, through
    PyO3). The last cell compares the engine with the independent solver openwind (Inria).
    Figures use 26.85 C (300 K), the book's reference temperature, unless they say otherwise.
    """)
    return


@app.cell
def _(he, np, plt):
    # Figs. 8.3-8.6: characteristic impedance, phase velocity and attenuation against r_v.
    _f = np.geomspace(5, 20000, 400)
    _rows = np.array(he.propagation(list(_f), 0.01))
    _rv, _alpha, _v, _zr, _zi = _rows.T
    fig_8_3, _ax = plt.subplots(1, 3, figsize=(11, 3))
    _ax[0].semilogx(_rv, _zr, "k", label="Re")
    _ax[0].semilogx(_rv, -_zi, "k--", label="-Im")
    _ax[0].set(xlabel="$r_v$", title="Figs. 8.3-8.4: $Z_0 / (\\rho c/S)$")
    _ax[0].legend(frameon=False)
    _ax[1].semilogx(_rv, _v, "k")
    _ax[1].set(xlabel="$r_v$", title="Fig. 8.5: $v / c$")
    _ax[2].semilogx(_rv, _alpha / np.sqrt(_f), "k")
    _ax[2].set(xlabel="$r_v$", title="Fig. 8.6: $\\alpha / \\sqrt{f}$ (a = 1 cm)")
    for _a in _ax:
        _a.axvspan(_rv.min(), 3, color="0.9")  # Keefe's expansion needs r_v > ~2-3
    fig_8_3.tight_layout()
    fig_8_3
    return


@app.cell
def _(he, np, plt):
    # Figs. 8.7-8.9: radiation impedance, flanged and unflanged, and the end correction.
    _ka = np.linspace(0.01, 4, 400)
    _rf, _xf = (np.asarray(v) for v in he.radiation_impedance(list(_ka), "flanged"))
    _ru, _xu = (np.asarray(v) for v in he.radiation_impedance(list(_ka), "unflanged"))
    fig_8_7, _ax = plt.subplots(1, 2, figsize=(10, 3.2))
    _ax[0].plot(_ka, _rf, "k", label="R, flanged (exact)")
    _ax[0].plot(_ka, _xf, "k--", label="X, flanged")
    _ax[0].plot(_ka, _ru, "C0", label="R, unflanged (Silva fit)")
    _ax[0].plot(_ka, _xu, "C0--", label="X, unflanged")
    _ax[0].set(xlabel="ka", ylabel="$Z / (\\rho c / \\pi a^2)$", title="Figs. 8.7, 8.8")
    _ax[0].legend(frameon=False, fontsize=8)
    # End correction from the reflection coefficient R = -|R| exp(-2jkl).
    for _name, _r, _x, _c in (("flanged", _rf, _xf, "k"), ("unflanged", _ru, _xu, "C0")):
        _z = _r + 1j * _x
        _refl = (_z - 1) / (_z + 1)
        _l = -np.angle(-_refl) / (2 * _ka)
        _ax[1].plot(_ka, _l, _c, label=_name)
    _ax[1].scatter([0, 1, 2, 3], [0.6133, 0.527, 0.417, 0.308], color="C3", zorder=3, label="Levine-Schwinger (exact)")
    _ax[1].set(xlabel="ka", ylabel="$\\Delta / a$", title="Fig. 8.9: end correction", ylim=(0, 0.9))
    _ax[1].legend(frameon=False, fontsize=8)
    fig_8_7.tight_layout()
    fig_8_7
    return


@app.cell
def _(he, np, plt):
    # Fig. 8.11: |Z_in / Z0| of open cylinders 1 m long, 2 cm and 10 cm in diameter.
    _f = np.linspace(20, 2000, 2000)
    fig_8_11, _ax = plt.subplots(2, 1, figsize=(9, 5), sharex=True)
    peaks_8_11 = {}
    for _a, _d in zip(_ax, (0.02, 0.10)):
        _b = he.Bore.cylinder(1.0, _d / 2)
        _re, _im = _b.input_impedance(list(_f), radiation="unflanged", temperature=26.85)
        _z0 = 1.1769 * 347.23 / (np.pi * (_d / 2) ** 2)
        _a.semilogy(_f, np.hypot(_re, _im) / _z0, "k", lw=0.8)
        peaks_8_11[_d] = _b.impedance_peaks(20, 2000, temperature=26.85)
        _a.set(ylabel="$|Z_{in}/Z_0|$", title=f"Fig. 8.11 ({'a' if _d == 0.02 else 'b'}): diameter {_d * 100:.0f} cm")
    _ax[1].set(xlabel="frequency (Hz)")
    fig_8_11.tight_layout()
    fig_8_11
    return (peaks_8_11,)


@app.cell
def _(he, np, plt):
    # Fig. 8.15: a cone 1 m long, 1 cm throat, 10 cm mouth, relative to rho c / S1.
    _f = np.linspace(20, 2000, 2000)
    _b = he.Bore.cone(1.0, 0.005, 0.05).subdivided(0.005)
    _re, _im = _b.input_impedance(list(_f), radiation="unflanged", temperature=26.85)
    _z1 = 1.1769 * 347.23 / (np.pi * 0.005**2)
    fig_8_15, _ax = plt.subplots(figsize=(9, 2.8))
    _ax.semilogy(_f, np.hypot(_re, _im) / _z1, "k", lw=0.8)
    _ax.set(xlabel="frequency (Hz)", ylabel="$|Z_{in}| / (\\rho c/S_1)$", title="Fig. 8.15: conical horn")
    peaks_8_15 = _b.impedance_peaks(20, 2000, temperature=26.85)
    fig_8_15.tight_layout()
    fig_8_15
    return (peaks_8_15,)


@app.cell
def _(he, np, plt):
    # Fig. 8.18: impedance maxima of a compound horn (cylinder, then cone) against the conical
    # fraction. Book dimensions are not printed; a fit gives L = 2 m and a mouth/throat ratio of 17.5.
    _L, _r1 = 2.0, 0.006
    _fracs = np.linspace(0.02, 1.0, 50)
    _tracks = []
    for _fr in _fracs:
        _cyl = he.Bore.cylinder(max(_L * (1 - _fr), 1e-4), _r1)
        _b = _cyl.then(he.Bore.cone(_L * _fr, _r1, 17.5 * _r1))
        _tracks.append([p[0] for p in _b.impedance_peaks(20, 400, radiation="open", wall_losses=False, temperature=26.85)][:6])
    fig_8_18, _ax = plt.subplots(figsize=(6, 4))
    for _n in range(6):
        _ax.plot(_fracs, [t[_n] if len(t) > _n else np.nan for t in _tracks], "k")
    _ax.set(xlabel="fraction of the length that is conical", ylabel="impedance maxima (Hz)", title="Fig. 8.18: compound horn")
    fig_8_18.tight_layout()
    fig_8_18
    return


@app.cell
def _(he, np, plt):
    # Eqs. 8.77-8.82: the reflection function of a 1 m pipe, ideal and real.
    _fs, _n = 48000, 8192
    fig_r, _ax = plt.subplots(figsize=(9, 2.8))
    for _rad, _loss, _style, _lab in (("open", False, "0.6", "ideal open, no losses: -δ(t - 2L/c)"),
                                      ("unflanged", True, "k", "unflanged end, wall losses")):
        _r = np.asarray(he.Bore.cylinder(1.0, 0.01).reflection_function(_fs, _n, radiation=_rad, wall_losses=_loss, temperature=26.85))
        _t = np.arange(_n) / _fs * 1000
        _sel = _t < 15
        _ax.plot(_t[_sel], _r[_sel], _style, lw=1, label=_lab)
    _ax.axvline(2 * 1.0 / 347.23 * 1000, color="C3", ls=":", label="2L/c")
    _ax.set(xlabel="time (ms)", ylabel="r(t) per sample", title="Reflection function of a 1 m pipe (2 cm bore)")
    _ax.legend(frameon=False, fontsize=8)
    fig_r.tight_layout()
    fig_r
    return


@app.cell
def _(he, np):
    # Validation against openwind (finite elements, exact Bessel-function wall losses) with the
    # same air and the same radiation fit.
    import openwind
    from openwind.continuous.physics import Physics

    _p = Physics(20)
    _air = (float(_p.rho(0)), float(_p.c(0)), float(_p.mu(0)), float(_p.gamma(0)), float(np.sqrt(_p.mu(0) * _p.Cp(0) / _p.kappa(0))))
    validation = []
    for _name, _geom, _bore in (
        ("cylinder 1 m, 2 cm", [[0, 0.01], [1, 0.01]], he.Bore.cylinder(1, 0.01)),
        ("cylinder 1 m, 10 cm", [[0, 0.05], [1, 0.05]], he.Bore.cylinder(1, 0.05)),
        ("cone 1 m, 1-10 cm", [[0, 0.005], [1, 0.05]], he.Bore.cone(1, 0.005, 0.05).subdivided(0.005)),
    ):
        _f = np.linspace(40, 2000, 400)
        _ow = openwind.ImpedanceComputation(_f, _geom, temperature=20, losses=True, radiation_category="unflanged_non_causal")
        _re, _im = _bore.input_impedance(list(_f), radiation="unflanged", air=_air)
        _rel = np.abs(np.asarray(_re) + 1j * np.asarray(_im) - _ow.impedance) / np.abs(_ow.impedance)
        validation.append((_name, float(np.median(_rel)), float(_rel.max())))
    return (validation,)


@app.cell
def _(mo, peaks_8_11, peaks_8_15, validation):
    _rows = "\n".join(f"| {n} | {m:.1e} | {x:.1e} |" for n, m, x in validation)
    _p11 = ", ".join(f"{p[0]:.1f}" for p in peaks_8_11[0.02][:5])
    _p15 = ", ".join(f"{p[0]:.1f}" for p in peaks_8_15[:5])
    mo.md(f"""
    ## Validation

    | Bore | Median difference from openwind | Largest difference |
    |---|---|---|
    {_rows}

    First impedance peaks (300 K):

    - Fig. 8.11 (a), 2 cm pipe: {_p11} Hz. Reference value for the first peak: 84.8 Hz.
    - Fig. 8.15, cone: {_p15} Hz.
    """)
    return


if __name__ == "__main__":
    app.run()
