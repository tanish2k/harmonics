import marimo

__generated_with = "0.25.1"
app = marimo.App(width="medium")


@app.cell
def _():
    import marimo as mo
    import matplotlib.pyplot as plt
    import numpy as np

    import harmonics_engine as he
    from harmonics_ref import sdof as ref

    FS = 48_000.0
    return FS, he, mo, np, plt, ref


@app.cell
def _(mo):
    mo.md(r"""
    # Chapter 1 lab: the mass-spring-damper

    This notebook makes F&R Figs. 1.6, 1.12, 1.14 and 1.15 again from the engine
    (`harmonics_engine`, the Rust core through PyO3). Each plot also shows the
    reference (`harmonics_ref`: closed forms from the book, or scipy), and the last
    cell lists the largest difference.

    Model: $m\ddot{x} + R\dot{x} + Kx = f(t)$, $\alpha = R/2m$, $\omega_0^2 = K/m$, $Q = \omega_0/2\alpha$.
    """)
    return


@app.cell
def _(FS, he, np, plt, ref):
    # Fig. 1.6: free decay from x0 with v0 = 0 for alpha/omega0 = 0, 0.1, 0.5, 1.0.
    _f0, _m = 1.0, 1.0  # one cycle per second, as in the figure's time axis
    _w0 = 2 * np.pi * _f0
    _t = np.arange(int(4 * FS)) / FS
    fig_1_6, _ax = plt.subplots(figsize=(8, 3))
    err_1_6 = 0.0
    for _ratio, _style in [(0.0, "-"), (0.1, "--"), (0.5, "-."), (1.0, ":")]:
        _r = 2 * _m * _ratio * _w0  # alpha = R / 2m
        _osc = he.Sdof(_m, _m * _w0**2, _r, FS)
        _osc.set_state(1.0, 0.0)
        _x = np.asarray(_osc.free_response(len(_t)))
        err_1_6 = max(err_1_6, np.max(np.abs(_x - ref.free_displacement(_m, _m * _w0**2, _r, 1.0, 0.0, _t))))
        _ax.plot(_t, _x, _style, color="black", lw=1, label=rf"$\alpha/\omega_0 = {_ratio}$")
    _ax.axhline(0, color="gray", lw=0.5)
    _ax.set(xlabel=r"$\omega_0 t / 2\pi$", ylabel=r"$x / x_0$", title="Fig. 1.6: damped free motion")
    _ax.legend(frameon=False, fontsize=8)
    fig_1_6.tight_layout()
    fig_1_6
    return (err_1_6,)


@app.cell
def _(mo):
    q_slider = mo.ui.slider(1.0, 30.0, value=6.0, step=0.5, label="Q of the third curve")
    q_slider
    return (q_slider,)


@app.cell
def _(he, np, plt, q_slider, ref):
    # Fig. 1.12: |x| / x_s and phase against omega / omega0. The book does not print Q;
    # peak heights read from the figure are about 2, 3.5 and 6 (chapter 1 summary).
    _m, _k = 1.0, (2 * np.pi) ** 2
    _ratio = np.linspace(0.02, 2.5, 600)
    _w = _ratio * np.sqrt(_k / _m)
    fig_1_12, (_a1, _a2) = plt.subplots(2, 1, figsize=(7, 5), sharex=True)
    err_1_12 = 0.0
    for _q in (2.0, 3.5, q_slider.value):
        _r = np.sqrt(_k * _m) / _q
        _mag, _ph = (np.asarray(a) for a in he.receptance(_m, _k, _r, list(_w)))
        _h = ref.receptance(_m, _k, _r, _w)
        err_1_12 = max(err_1_12, np.max(np.abs(_mag - np.abs(_h)) * _k))
        _a1.plot(_ratio, _mag * _k, color="black", lw=1)
        _a2.plot(_ratio, np.degrees(_ph), color="black", lw=1)
    _a1.axvline(1, ls="--", color="gray", lw=0.7)
    _a2.axvline(1, ls="--", color="gray", lw=0.7)
    _a1.set(ylabel=r"$|x| / x_s$", title="Fig. 1.12: response of a driven oscillator")
    _a2.set(xlabel=r"$\omega / \omega_0$", ylabel=r"$\phi_x - \phi_F$ (deg)", yticks=[0, -90, -180])
    fig_1_12.tight_layout()
    fig_1_12
    return (err_1_12,)


@app.cell
def _(FS, he, np, plt, ref):
    # Fig. 1.14: impulse response with Q = 10. Marks at 0.37A (one decay time) and 0.14A.
    _f0, _q, _m = 1.0, 10.0, 1.0
    _m, _k, _r = ref.from_f0_q(_f0, _q, _m)
    _osc = he.Sdof(_m, _k, _r, FS)
    _osc.set_state(0.0, 1.0)  # an impulse sets the velocity
    _t = np.arange(int(10 * FS)) / FS
    _x = np.asarray(_osc.free_response(len(_t)))
    err_1_14 = np.max(np.abs(_x - ref.free_displacement(_m, _k, _r, 0.0, 1.0, _t)))
    _alpha = _r / (2 * _m)
    _amp = np.max(_x)
    fig_1_14, _ax = plt.subplots(figsize=(8, 3))
    _ax.plot(_t, _x / _amp, color="black", lw=1)
    _ax.plot(_t, np.exp(-_alpha * _t), color="gray", lw=0.7)
    _ax.plot(_t, -np.exp(-_alpha * _t), color="gray", lw=0.7)
    for _level in (np.exp(-1), np.exp(-6 * np.pi / _q)):
        _ax.axhline(_level, ls="--", color="gray", lw=0.6)
    _ax.set(xlabel="t (cycles)", ylabel="x / A", title="Fig. 1.14: impulse response, Q = 10 (dashed: 0.37A and 0.15A)")
    fig_1_14.tight_layout()
    fig_1_14
    return (err_1_14,)


@app.cell
def _(FS, he, np, plt, ref):
    # Fig. 1.15: response to a sine switched on at t = 0, Q = 10, for six drive frequencies.
    _f0, _q = 10.0, 10.0
    _m, _k, _r = ref.from_f0_q(_f0, _q, 1.0)
    _n = int(2.0 * FS)
    _t = (np.arange(_n) + 1) / FS
    fig_1_15, _axes = plt.subplots(3, 2, figsize=(9, 6), sharex=True)
    err_1_15 = 0.0
    for _ax, _ratio in zip(_axes.T.flat, (0.2, 0.8, 1.0, 1.2, 2.0, 4.0)):
        _f = _ratio * _f0
        _osc = he.Sdof(_m, _k, _r, FS)
        _x = np.asarray(_osc.drive_sine(1.0, _f, _n))
        if _ratio in (1.0, 1.2):  # scipy check on two panels (it is slow)
            _sel = slice(0, _n, 40)
            _ref = ref.driven_response_ivp(_m, _k, _r, lambda tt, f=_f: np.sin(2 * np.pi * f * tt), _t[-1], _t[_sel])
            err_1_15 = max(err_1_15, np.max(np.abs(_x[_sel] - _ref)) / np.max(np.abs(_ref)))
        _ax.plot(_t, _x / np.max(np.abs(_x)), color="black", lw=0.6)
        _ax.text(0.98, 0.85, f"f/f0 = {_ratio}", transform=_ax.transAxes, ha="right", fontsize=8)
        _ax.set_yticks([])
    fig_1_15.suptitle("Fig. 1.15: sine switched on at t = 0, Q = 10 (each panel normalised)")
    fig_1_15.tight_layout()
    fig_1_15
    return (err_1_15,)


@app.cell
def _(err_1_12, err_1_14, err_1_15, err_1_6, mo):
    mo.md(f"""
    ## Validation

    | Figure | Engine vs reference | Largest difference |
    |---|---|---|
    | 1.6 | free decay vs Eqs. 1.38, 1.40 | {err_1_6:.1e} (x0 = 1) |
    | 1.12 | receptance vs Eq. 1.60 | {err_1_12:.1e} (in units of x_s) |
    | 1.14 | impulse response vs Eq. 1.38 | {err_1_14:.1e} |
    | 1.15 | switched-on sine vs scipy DOP853 | {err_1_15:.1e} (relative) |
    """)
    return


if __name__ == "__main__":
    app.run()
