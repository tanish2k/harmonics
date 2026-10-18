---
chapter: 5
title: "Nonlinear Systems"
---
# Chapter 5 summary: Nonlinear Systems

## Overview

This chapter gives one general method for oscillators with small nonlinear forces.
Most instruments have a nearly linear resonator: a string, a plate or an air column.
A strongly nonlinear generator drives it: a bow, a reed, the lips or an air jet.
The method writes the motion as a sinusoid with a slowly changing amplitude and phase.
It keeps only the slow parts of their rates.
The chapter checks the method on free decay and on forced resonance, and then applies it to the Duffing oscillator (Fig. 5.1).
It then treats the self-excited oscillator, which takes energy from a steady supply, with the Van der Pol oscillator as the example.
A Green function and a modal expansion change a continuous resonator into a set of single-mode oscillators with nonlinear coupling.
The last section explains why the modes of a steady tone lock into exact harmonic ratios although the resonator modes are inharmonic.
Chapters 10 and 13-16 use these results for bowed strings, reeds, lips and air jets.

## Sections

### Introduction (p. 125)
- A linear system obeys superposition: two forces together give the sum of the two separate responses. Eq. (5.1) is the linear forced oscillator.
- Real coefficients are not constant. Stiffness changes at large displacement, and damping changes when turbulence starts.
- The nonlinearity is usually small. A short power series in $y$ or $\dot{y}$ then describes each coefficient (pp. 125-126).
- Percussion and plucked instruments get a short external force. Bowed and blown instruments get a steady supply (bow speed, blowing pressure), and the force depends on the motion, Eq. (5.2).
- Examples: the bow friction depends on the relative velocity; the reed flow depends on the pressure difference (p. 126).

### 5.1. A General Method of Solution (p. 126)
- An instrument is a nearly linear resonator (left side of Eq. (5.2)) with a nonlinear generator $F$. The nonlinearity of $F$ controls the sound.
- Eq. (5.3) divides by the mass and puts the damping, the drive and the nonlinearity into one small function $g$, Eq. (5.5).
- When $g$ is small, the motion is a sinusoid at $\omega_0$ with an amplitude $a(t)$ and a phase $\phi(t)$ that change slowly, Eq. (5.7).
- The condition Eq. (5.10) keeps the velocity in the simple form Eq. (5.9). Eqs. (5.12) and (5.13) then give the exact rates of $a$ and $\phi$.
- The approximation keeps only the slow parts of these rates, $\langle\dot{a}\rangle$ and $\langle\dot{\phi}\rangle$. The frequency is $\omega_0 + \langle\dot{\phi}\rangle$, and Eq. (5.14) gives the amplitude.

### 5.2. Illustrative Examples (p. 128)
- Free damped motion: $\langle\dot{a}\rangle = -\alpha a$ and $\langle\dot{\phi}\rangle = 0$. This gives exponential decay, Eq. (5.15), when $\alpha \ll \omega_0$.
- Forced damped motion near resonance gives Eqs. (5.17) and (5.18). In the steady state the oscillator moves at the drive frequency, Eqs. (5.19)-(5.21).
- Eqs. (5.22) and (5.23) give the top of the normal resonance curve. The phase is $-90°$ at resonance, as in Fig. 1.12.
- The name of the method is "slowly varying parameters". Usually you integrate the slow equations numerically. The method is accurate only near $\omega_0$ and when small high-frequency terms are not important (p. 129).
- Duffing oscillator: the stiffness changes as $K + \beta m y^2$, Eq. (5.24) (see Open questions for two print errors). A hardening spring ($\beta > 0$) and a softening spring ($\beta < 0$) give bent resonance curves with jumps and hysteresis (Fig. 5.1).
- The Chapter 1 method gives only the steady curve and the third harmonic. The slow equations also give the transients. After a strike, the frequency moves along the backbone (the "spine") toward $\omega_0$ while the amplitude decays (pp. 129-130).

### 5.3. The Self-Excited Oscillator (p. 130)
- A self-excited oscillator controls a steady flow (air or electric current). It feeds part of the controlled flow back, in the correct phase, to drive itself. Eq. (5.25) has no explicit time.
- In the Van der Pol oscillator, Eq. (5.26), the damping is negative for $y^2 < 1$ and positive for $y^2 > 1$. Small motions grow and large motions decay.
- The motion settles on a stable limit cycle with amplitude 2. The waveform is almost sinusoidal when the parameter is not much larger than 1. It contains some odd harmonics.
- Rule 1: the rest state $y = 0$ is always a solution. It is unstable when the part of $g$ in phase with $\dot{y}$ is positive for small motions (p. 131).
- Rule 2: a stable limit cycle forms or does not form because of the details of the nonlinearity. All useful instruments reach a stable cycle with a nonzero amplitude.

### 5.4. Multimode Systems (p. 131)
- Real resonators have an infinite number of modes. In good resonators the modes are almost linear, well separated and often almost harmonic. The strong nonlinearity is in the feedback generator.
- Eq. (5.27) is a general linear wave equation with an operator $\mathcal{L}$ (for example, $\nabla^2$ or $\nabla^4$). Separation of variables gives the eigenvalue equation Eq. (5.28) with its boundary conditions.
- A point force at $\mathbf{r}_0$ gives the Green function, Eq. (5.29). The expansion in orthonormal modes, Eqs. (5.30)-(5.32), gives Eq. (5.33), with poles at $\omega = \pm\omega_n$.
- Eq. (5.34) adds the responses to many forces. Damping moves the poles a small distance off the real axis. The chapter adds damping later, together with the nonlinear terms (p. 132).
- Each mode responds mainly to force components near its own frequency. Thus each mode obeys an oscillator equation, Eq. (5.36), with the general form Eq. (5.37) and a coupling function $g_n$.
- Keep only the $N$ modes with large amplitude. This gives $2N$ slow equations for $a_n$ and $\phi_n$ (p. 133).
- The linear physics is in $\psi_n$ and $\omega_n$. The nonlinear physics is in $g_n$. A gong moves energy between its modes after a strike. Winds and bowed strings are self-excited.

### 5.5. Mode Locking in Self-Excited Systems (p. 133)
- Resonator modes are never exactly harmonic. When $g_n$ has no terms that mix modes, each mode runs at its own frequency and the waveform does not repeat.
- Steady instrument tones repeat exactly. Thus nonlinear coupling must lock the modes in frequency and in phase (Fletcher, 1978).
- For two modes with $m\omega_n \approx n\omega_m$, Eq. (5.38), the lowest term in which mode $m$ drives mode $n$ is proportional to $a_m^n a_n^{m-1}$. Its coefficient comes from the Taylor series of $g_n$ and usually decreases fast as $n$ and $m$ increase.
- Before locking, the phase combination changes quickly, so the frequency pulls change sign. After locking, the state is stable.
- Locking is easier with small inharmonicity, small integers $n$ and $m$, large amplitudes and strong nonlinearity. A strong fundamental ($m = 1$) helps most.
- The opposite conditions give multiphonics: large inharmonicity (for example, from unusual vent holes in wind instruments), a low level and a weak fundamental.

## Key equations

| Eq. | Equation | Meaning | Symbols |
|---|---|---|---|
| (5.1) | $m\frac{d^2y}{dt^2} + R\frac{dy}{dt} + Ky = F(t)$ | Linear forced oscillator | $m$ mass, $R$ resistance, $K$ stiffness |
| (5.2) | $m\frac{d^2y}{dt^2} + R\frac{dy}{dt} + Ky = F\left(y, \frac{dy}{dt}, t\right)$ | Force that depends on the motion (steady-tone instruments) | $F$ generator force |
| (5.3) | $\ddot{y} + \omega_0^2 y = g(y, \dot{y}, t)$ | Standard form for the method | $\omega_0 = \sqrt{K/m}$, Eq. (5.4) |
| (5.5) | $g = \frac{F - R\dot{y}}{m} \equiv f - 2\alpha\dot{y}$ | Small right-hand side | $f = F/m$, $2\alpha = R/m$ |
| (5.7) | $y(t) = a(t)\sin[\omega_0 t + \phi(t)]$ | Sinusoid with slow amplitude and phase | $a$ amplitude, $\phi$ phase |
| (5.10) | $\dot{a}\sin(\omega_0 t + \phi) + a\dot{\phi}\cos(\omega_0 t + \phi) = 0$ | Condition that keeps $\dot{y} = a\omega_0\cos(\omega_0 t + \phi)$, Eq. (5.9) | |
| (5.12) | $\dot{a} = \frac{g}{\omega_0}\cos(\omega_0 t + \phi)$ | Exact amplitude rate | |
| (5.13) | $\dot{\phi} = -\frac{g}{a\omega_0}\sin(\omega_0 t + \phi)$ | Exact phase rate; frequency is $\omega_0 + \langle\dot{\phi}\rangle$ | $\langle\cdot\rangle$ slow part |
| (5.14) | $a(t) = a(t_0) + \int_{t_0}^t \langle\dot{a}\rangle\,dt$ | Amplitude from the slow trend | |
| (5.15) | $y(t) \approx a(t_0)e^{-\alpha(t - t_0)}\sin(\omega_0 t + \phi_0)$ | Free damped decay from the method | print has $a(t)$ on the left |
| (5.17) | $\langle\dot{a}\rangle = \frac{f}{2\omega_0}\sin[(\omega - \omega_0)t - \phi] - \alpha a$ | Slow amplitude rate, sinusoidal drive | $\omega$ drive frequency |
| (5.18) | $\langle\dot{\phi}\rangle = -\frac{f}{2a\omega_0}\cos[(\omega - \omega_0)t - \phi]$ | Slow phase rate, sinusoidal drive | |
| (5.21) | $\cos\phi_0 = -\frac{2a\omega_0(\omega - \omega_0)}{f}$ | Steady phase; the oscillator follows the drive | $\phi_0$ force-to-motion phase |
| (5.22) | $a = -\frac{f}{2\alpha\omega_0}\sin\phi_0$ | Steady amplitude | |
| (5.23) | $\lvert a\rvert \approx \frac{f}{2\alpha\omega_0}\left[1 - \frac{(\omega - \omega_0)^2}{2\alpha^2}\right]$ | Top of the resonance curve | |
| (5.24) | $g = f(t) - 2\alpha\dot{y} - \beta y^3$ | Duffing oscillator (corrected; print has $2\alpha y$ and $\beta y^2$) | $\beta = b/m$; $\beta > 0$ hardening |
| (5.26) | $g = \varepsilon\dot{y}(1 - y^2)$ | Van der Pol generator; limit cycle amplitude 2 | print uses an upright a for $\varepsilon$ |
| (5.28) | $\mathcal{L}\psi_n + \omega_n^2\psi_n = 0$ | Mode shapes and mode frequencies | $\mathcal{L}$ linear operator |
| (5.33) | $G_\omega(\mathbf{r}, \mathbf{r}_0) = \sum_n \frac{\psi_n(\mathbf{r}_0)\psi_n(\mathbf{r})}{\omega_n^2 - \omega^2}$ | Green function as a sum of modes | orthonormal $\psi_n$, Eq. (5.32) |
| (5.36) | $\ddot{y}_n + \omega_n^2 y_n = \sum_\omega F_\omega\sin(\omega t + \theta_\omega)$ | Each mode is a driven oscillator | $y_n$ modal amplitude |
| (5.37) | $\ddot{y}_n + \omega_n^2 y_n = g_n(y_n, y_m, \dots; \dot{y}_n, \dot{y}_m, \dots)$ | Modes coupled by the nonlinear generator | $g_n$ coupling function |
| (5.38) | $m\omega_n \approx n\omega_m$ | Two modes near a ratio of small integers | $n$, $m$ integers |

## Concepts

| Term | Definition |
|---|---|
| Linear system | A system that obeys superposition. Its equations contain the dependent variable only to the first power. |
| Nonlinearity | A coefficient ($m$, $R$, $K$) or a force that depends on the displacement or the velocity. |
| Impulsive excitation | A short external force (strike, pluck). The system then moves freely. |
| Self-excited oscillator | An oscillator that controls a steady supply of energy and feeds part of it back in the correct phase. |
| Resonator and generator | The nearly linear part with modes, and the nonlinear part that supplies the force. |
| Method of slowly varying parameters | Write the motion as a sinusoid with a slow amplitude and phase. Keep only the slow parts of their rates. Also called averaging. |
| Slow trend $\langle\cdot\rangle$ | The part of a rate that changes slowly compared with $\omega_0$. |
| Duffing oscillator | An oscillator with a cubic stiffness term. |
| Hardening and softening spring | $\beta > 0$: frequency rises with amplitude. $\beta < 0$: frequency falls with amplitude. |
| Backbone (spine) | The curve of free-oscillation frequency against amplitude. The response curves bend around it. |
| Jump and hysteresis | A sudden change of amplitude at different frequencies for upward and downward sweeps. |
| Limit cycle | A closed path in the state space that nearby motions approach. Its amplitude is fixed by the system. |
| Van der Pol oscillator | A self-excited oscillator with negative damping at small amplitude and positive damping at large amplitude. |
| Quiescent state | The rest state $y = 0$. |
| Instability condition | The rest state grows when the small-signal part of $g$ in phase with $\dot{y}$ is positive. |
| Eigenfunction $\psi_n$ and eigenfrequency $\omega_n$ | A mode shape and its frequency, from Eq. (5.28) and the boundary conditions. |
| Green function $G_\omega$ | The response at $\mathbf{r}$ to a unit sinusoidal point force at $\mathbf{r}_0$. |
| Orthonormality | The integral of the product of two modes is 1 for the same mode and 0 for different modes. |
| Coupling function $g_n$ | The force on mode $n$ from damping, drive and nonlinear terms in all modes. |
| Inharmonicity | The difference between the mode frequencies and exact integer ratios. |
| Mode locking | Nonlinear coupling forces inharmonic modes into exact frequency and phase ratios. |
| Multiphonic | A sound from unlocked modes. Its waveform does not repeat. |

## Figures

| Fig. | Shows | Can we compute it? |
|---|---|---|
| 5.1 | Duffing response against frequency for $\beta > 0$ (top) and $\beta < 0$ (bottom): solid curves for one force, dotted curves for a smaller force, dash-dot backbone, broken vertical jumps with arrows (p. 130) | yes: one-term harmonic balance with damping (see `analysis::HarmonicBalance`) for two force levels; backbone $\omega_0 + 3\beta a^2/(8\omega_0)$; jumps from slow up and down sweeps of `osc::Duffing`. The figure has no scales, so match the shape only. |

## Data worth encoding

- The chapter has no tables and no measured data. Fig. 5.1 has no scales.
- Van der Pol limit cycle amplitude: 2 (p. 131).
- Fast-phase averages for the slow equations: $\langle\sin^2\theta\rangle = \langle\cos^2\theta\rangle = 1/2$, $\langle\sin^4\theta\rangle = 3/8$, $\langle\sin^2\theta\cos^2\theta\rangle = 1/8$.
- Results derived in this check from Eqs. (5.12), (5.13) and the corrected Eq. (5.24) (not printed in the book):
  - Duffing slow phase rate: add $+3\beta a^2/(8\omega_0)$ to Eq. (5.18). Backbone: $\omega = \omega_0 + 3\beta a^2/(8\omega_0)$.
  - Duffing steady curve from the slow equations: $a^2\left[\alpha^2 + \left(\omega - \omega_0 - \frac{3\beta a^2}{8\omega_0}\right)^2\right] = \left(\frac{f}{2\omega_0}\right)^2$.
  - Duffing one-term harmonic balance (good away from resonance too): $a^2\left[\left(\omega_0^2 - \omega^2 + \tfrac{3}{4}\beta a^2\right)^2 + (2\alpha\omega)^2\right] = f^2$. At $\alpha = 0$ it is Eq. (1.80) with $\beta = b/m$, $f = F_0/m$.
  - Van der Pol slow equations: $\langle\dot{a}\rangle = \frac{\varepsilon a}{2}\left(1 - \frac{a^2}{4}\right)$, $\langle\dot{\phi}\rangle = 0$. Envelope: $a^2(t) = 4/\left[1 + (4/a_0^2 - 1)e^{-\varepsilon t}\right]$. Small-signal growth rate $\varepsilon/2$.
  - General small-signal rule from Eqs. (5.12), (5.13): for $g \approx g_y\,\delta y + g_{\dot{y}}\,\delta\dot{y}$, the growth rate is $g_{\dot{y}}/2$ and the frequency shift is $-g_y/(2\omega_0)$.
- Test values computed in this check (pure Python RK4, 100-2000 steps per period; not from the book):

| Case | Parameters | Result |
|---|---|---|
| Duffing, steady fundamental amplitude | $\omega_0 = 1$, $\alpha = 0.01$, $\beta = 0.05$, $f = 0.004$ | $\omega$ = 0.98, 1.00, 1.02, 1.05: time domain 0.0900, 0.1994, 0.0889, 0.0382; harmonic balance 0.0900, 0.1995, 0.0892, 0.0382; slow equations 0.0892, 0.1995, 0.0900, 0.0398 |
| Duffing, jump band | $\omega_0 = 1$, $\alpha = 0.01$, $\beta = 0.1$, $f = 0.02$ | Harmonic-balance folds at $\omega$ = 1.0261 (lower, $a \approx 0.54$) and 1.0352 (upper, $a \approx 0.955$). Slow sweeps at $d\omega/dt = 2 \times 10^{-6}$: drop near 1.0369 (up sweep), rise near 1.0247 (down sweep), both within 0.2 % of the folds |
| Van der Pol, $\omega_0 = 1$ | $\varepsilon$ = 0.05, 0.1, 0.2 | amplitude 1.9997, 2.0000, 2.0006; third-harmonic ratio 0.0064, 0.0127, 0.0250 (perturbation value $\varepsilon/8$) |
| Van der Pol growth | $\varepsilon = 0.1$, start $10^{-4}$ | measured rate 0.052 (expected 0.050) |
| String Green function, Eq. (5.33) | $L = 1$, $c = 1$, $x_0 = 0.3$, $x = 0.7$, $k = 4$ | series with $\psi_n = \sqrt{2}\sin n\pi x$: $-0.2869629$ (10 modes: $-0.28705$); closed form $\frac{\sin kx_<\,\sin k(L - x_>)}{k\sin kL} = -0.2869629$ |

- Paper for the lock-range formulas: Fletcher, N.H. (1978), J. Acoust. Soc. Am. 64, 1566-1569. The chapter does not print them.

## Experiments and playgrounds

Most models here run in the audible range. The slow-equation views need a "slow time" display that shows the envelope and the phase over many cycles.

| Idea | Learner changes | Learner sees | Learner hears | Engine part | Check |
|---|---|---|---|---|---|
| Fast and slow views | $\alpha$, drive level $f$, detuning $\omega - \omega_0$, start $a$ and $\phi$ | Exact $y(t)$ with the slow envelope $a(t)$ on top; the slow state $(a\cos\phi, a\sin\phi)$ as a moving point | A driven tone with beats at $\lvert\omega - \omega_0\rvert$ that die out as it locks to the drive | `analysis::SlowFlow`, `osc::Sdof` | Eq. (5.15); Eqs. (5.17)-(5.23) |
| Duffing sweep | Sign and size of $\beta$, force, damping, sweep direction and rate | Response curve with stable and unstable branches; the live point jumps; backbone | A tone that gets loud, then drops or jumps suddenly | `osc::Duffing`, `analysis::HarmonicBalance` | Fig. 5.1; Eq. (1.80); jump band in Data |
| Gong glide | Strike strength, sign of $\beta$, damping | Spectrogram line that bends toward $\omega_0$ as the sound decays | Pitch falls ($\beta > 0$) or rises ($\beta < 0$) during the decay | `osc::Duffing` (free) | Backbone in Data; pp. 129-130 |
| Van der Pol start | $\varepsilon$, start amplitude or noise level | Growth from rest to the limit cycle; phase portrait; odd harmonics | A tone that swells to a fixed level; brighter and then buzzy as $\varepsilon$ increases | `osc::SelfExcited` (`VanDerPol`) | Amplitude 2 (p. 131); envelope and growth rate in Data |
| Threshold of oscillation | Supply level (for example, a blowing pressure that scales the negative damping), loss $\alpha$ | The in-phase part of $g$ against the loss; the onset point | Silence below the threshold, a tone above it | `osc::SelfExcited` with a `Generator` that reports its small-signal slope | Rule on p. 131; growth rate $g_{\dot{y}}/2 - \alpha$ ($g_{\dot{y}}$ from the generator only) |
| Green function explorer | Drive point $\mathbf{r}_0$, pickup point $\mathbf{r}$, number of modes, damping | $\lvert G_\omega\rvert$ with peaks at $\omega_n$; mode shapes; modes that vanish at a node | A struck or plucked tone that changes with the drive and pickup points | `osc::ModalBank` | Eq. (5.33); string closed form in Data |
| Mode locking lab | Inharmonicity of mode 2 (and 3), nonlinearity strength, supply level | Spectrum lines at exact or split ratios; phase difference trace (locked: flat; unlocked: slips) | A steady tone when locked; beats or a rough multiphonic when unlocked | `osc::MultimodeSelfExcited`, `analysis::ModeLock` | Conditions on p. 134; lock boundary and slip rate (see Engine parts) |

## Engine parts this chapter needs

Shared rules for all parts:
- Keep one Rust core with `f64` state. Export it through plain C-ABI functions to WASM for the AudioWorklet, and through PyO3 for the marimo notebooks (ADR 0002).
- Give each model `process(block)` for real-time audio (no allocation) and `simulate(params, t) -> arrays` for notebooks and tests.
- Build every nonlinear model as a linear core plus a force. The linear core is the exact `Transition` of `osc::Sdof` (one per mode). The force comes from a `Generator` trait.
- `Generator` trait: `force(y, v, t) -> f64` and `small_signal() -> (g_y, g_v)` for the threshold rule of p. 131. A generator can keep internal state (for example, a jet delay line). Chapters 10 and 13-16 add `BowFriction`, `ReedValve`, `LipValve` and `JetDrive` as implementations.
- Test every model against a reference solution from `ode::Dopri54` with a tight tolerance.

| Part | Inputs | Outputs | Numerical method | Validation target |
|---|---|---|---|---|
| `ode::Dopri54` (reference only) | Right-hand side closure, state, $t$ span, tolerances | Dense output of the state | Adaptive Dormand-Prince 5(4), relative tolerance $10^{-10}$; `simulate` only, not real time | Free `osc::Sdof` to $10^{-9}$ relative (Eq. (1.38)); the Duffing and Van der Pol test values in Data |
| `osc::NonlinearSdof<G: Generator>` | $\omega_0$, $\alpha$ (or $m$, $K$, $R$), generator, oversampling factor (default 4) | $y$, $\dot{y}$ per sample | Linear part exact (`Transition`); generator force by a second-order exponential integrator (ETD2RK: predictor with the held force, corrector with a linear force ramp; this needs the second phi-function of the 2x2 system, closed form like `Transition`); half-band decimator to the audio rate | $g = 0$ equals `osc::Sdof` to round-off; sinusoidal $g$ gives Eq. (1.60); second-order error decrease against `ode::Dopri54` |
| `osc::Duffing` (refined from Chapter 1) | $\omega_0$, $\alpha$, $\beta$ (or $m$, $K$, $b$, $R$), drive $f$, $\omega$ or a sweep | $y(t)$, envelope, instantaneous frequency | `NonlinearSdof` with $g = f\sin\omega t - \beta y^3$ (damping stays in the linear core). Pick the oversampling so that $h\sqrt{3\lvert\beta\rvert}\,a_{max} < 0.1$. Sweeps change $\omega$ by at most $0.02\alpha$ per decay time $1/\alpha$ (the test set uses $d\omega/dt = 2 \times 10^{-6}\,\omega_0^2$) | Harmonic-balance amplitudes in Data within 1 %; jump frequencies within 0.5 % of the harmonic-balance fold points; jump directions of Fig. 5.1; free decay follows the backbone within 0.5 %; third-harmonic ratio of Eq. (1.79) |
| `analysis::SlowFlow` | $\omega_n$ for $N$ modes, $g_n$ as closures, start $a_n$, $\phi_n$, drive frequency | $a_n(t)$, $\phi_n(t)$, instantaneous frequencies; optional $y = \sum a_n\sin(\omega_n t + \phi_n)$ | Numerical average of Eqs. (5.12) and (5.13) over the fast phase with $M = 64$ equal steps (exact for trigonometric terms below order 64); the drive enters as the slow phase $(\omega - \omega_0)t - \phi$; integrate with `ode::Dopri54`; near $a = 0$ use $u = a\cos\phi$, $v = a\sin\phi$ to remove the $1/a$ of Eq. (5.13); for $N$ modes average over one common phase $\theta$ with $\omega_n \approx n\,\omega_{ref}$ | Eq. (5.15); Eqs. (5.17)-(5.23) to round-off for the linear case; Duffing slow curve and Van der Pol envelope in Data; envelope of `NonlinearSdof` within $O(\alpha/\omega_0)$ near resonance |
| `analysis::HarmonicBalance` (refined from Chapter 1) | Same as `Duffing`, or any generator; number of harmonics $K$ | All branches $a(\omega)$, $\phi(\omega)$; stability flag; fold (jump) points; with $K \ge 3$ the third harmonic | Duffing, $K = 1$: cubic in $u = a^2$ from the harmonic-balance curve in Data; all positive real roots; stability from the eigenvalues of the slow-equation Jacobian; folds where the cubic has a double root. General $g$: Newton iteration with pseudo-arclength continuation on the steady slow equations; $K > 1$ with alternating frequency-time evaluation (FFT) | $\alpha = 0$: Eq. (1.80); $\beta = 0$: Eq. (5.23) near $\omega_0$ and $\lvert$Eq. (1.60)$\rvert$ everywhere; Fig. 5.1 shape (one or three roots, arrows); jump band in Data |
| `osc::SelfExcited` with preset `VanDerPol` | $\omega_0$, `Generator`; preset: dimensionless $\mu = \varepsilon/\omega_0$, amplitude scale $y_s$ | $y(t)$, envelope, spectrum | `NonlinearSdof` for $\mu \le 0.3$; implicit trapezoid rule with 2-3 Newton steps for larger $\mu$ (stiff relaxation motion); start from a small noise or a kick | Limit cycle 2 (p. 131) within 0.1 % for $\mu \le 0.1$; growth rate $\varepsilon/2$; Van der Pol envelope; odd harmonics only (the symmetry $y \to -y$ removes even harmonics; below $10^{-6}$ of the fundamental with a window of an exact number of periods); third-harmonic ratio $\approx \mu/8$ (Data) |
| `osc::ModalBank` (linear multimode resonator) | List of modes ($\omega_n$, $Q_n$, $\psi_n(\mathbf{r}_0)$, $\psi_n(\mathbf{r})$); force at $\mathbf{r}_0$ | Displacement or velocity at $\mathbf{r}$; complex $G_\omega$ | One exact `Transition` per mode, run in parallel and summed; frequency response from Eq. (5.33) with $2j\alpha_n\omega$ added to the denominator | String test value in Data (Eq. (5.33) against the closed form); reciprocity $G(\mathbf{r}, \mathbf{r}_0) = G(\mathbf{r}_0, \mathbf{r})$; peaks at $\omega_n$ with the set $Q_n$ |
| `osc::MultimodeSelfExcited` | `ModalBank` plus one `Generator` at $\mathbf{r}_0$ (input: $\sum\psi_n(\mathbf{r}_0)y_n$ and the velocity sum) | $a_n$, $\phi_n$, signal at $\mathbf{r}_0$, audio | Time domain: modal bank plus ETD2RK force, 4x to 8x oversampling to limit aliasing of products; slow version: `analysis::SlowFlow` with $N$ modes (p. 133) | $N = 1$ equals `osc::SelfExcited`; a linear generator gives each mode at its own $\omega_n$ (p. 134); slow and time-domain amplitudes agree within 2 % |
| `analysis::ModeLock` | $\omega_n$, $\omega_m$, $n$, $m$, Taylor coefficients of $g_n$, $g_m$, amplitudes | Detuning $\Delta = m\omega_n - n\omega_m$, lock strength $K_L$, locked (yes or no), slip rate | Reduce the two-mode slow equations to the phase combination $\Psi = m\phi_n - n\phi_m$: $\dot{\Psi} = \Delta - K_L\sin(\Psi - \Psi_0)$ (Adler form, derived, not printed) | Each trend on p. 134 (sweep one condition at a time); lock boundary $\lvert\Delta\rvert = K_L$ within 5 % of `MultimodeSelfExcited`; slip rate $\sqrt{\Delta^2 - K_L^2}$ within 2 %; locked partial ratio exact (phase-tracked error below $10^{-6}$) |

## Links to other chapters

- Chapter 1, Section 1.12 (Nonlinear Vibrations of a Simple System): Duffing by successive approximation, Eqs. (1.79)-(1.81), Fig. 1.22. This chapter adds damping and transients to it.
- Chapter 1, Section 1.7 (Forced Oscillations): Fig. 1.12 shows the $-90°$ phase at resonance that Eq. (5.22) gives.
- Chapters 2 and 3: the modes $\psi_n$ and $\omega_n$ of strings, bars, membranes and plates are inputs to Eq. (5.28) and Eq. (5.33). Section 3.14 (Nonlinear Vibrations in Plates and Shallow Shells) is a Duffing-type case.
- Chapter 4, Appendix A2 (Modal Analysis): the linear part of the multimode model.
- Chapter 8, Sections 8.5 (Impedance Curves) and 8.10 (Perturbations): inharmonic air-column modes that the generator must lock.
- Chapter 10, Sections 10.4 (Motion of Bowed Strings) and 10.9 (The Wolf Tone): bow friction as a self-exciting generator.
- Chapter 12, Section 12.4 (String Excitation by the Hammer): a nonlinear impulsive force.
- Chapter 13 (Sound Generation by Reed and Lip Vibrations), Sections 13.5 (Nonlinearity) and 13.6 (Time-Domain Approach): the reed generator in detail.
- Chapter 14, Sections 14.6 and 14.7 (Small- and Large-Amplitude Nonlinearity): the lip generator and mode locking in brass.
- Chapter 15, Section 15.4 (Reed and Air Column Interaction): reed instruments and multiphonics.
- Chapter 16, Sections 16.4 (The Regenerative Excitation Mechanism), 16.5 (Jet Drive Nonlinearity) and 16.6 (Transients and Mode Transitions): the jet generator.
- Chapter 20, Sections 20.6 (Nonlinear Mode Coupling in Tam-Tams) and 20.9 (Nonlinear Effects in Gongs): energy transfer between modes and pitch glide.

## Open questions

1. Eq. (5.24) has two print errors. With $K \to K + \beta m y^2$ and Eq. (5.5), the correct form is $g = f(t) - 2\alpha\dot{y} - \beta y^3$. The print shows $2\alpha y$ and $\beta y^2$. A $y^2$ term gives no frequency shift in the slow equations, so the engine must use $y^3$.
2. Eq. (5.15) has $a(t)$ on the left side. The right side includes the sine, so $y(t)$ is meant.
3. Eq. (5.26) prints an upright a for the Van der Pol parameter. The text on p. 131 uses an italic $a$ for this parameter and also for the amplitude ($a = 2$). The engine calls the parameter `mu` ($\mu = \varepsilon/\omega_0$, dimensionless), because Eq. (5.26) has no $\omega_0$.
4. Eqs. (5.17) and (5.18) linearize about $\omega_0$. The test values in Data show a 4 % amplitude error at $\omega = 1.05\,\omega_0$ when $\alpha = 0.01\,\omega_0$. Use `HarmonicBalance` for response curves and `SlowFlow` for transients near resonance.
5. The text on p. 129 says that integration of Eqs. (5.17) and (5.18) gives the Duffing jumps. Those equations have no $\beta$ term. Add $+3\beta a^2/(8\omega_0)$ to Eq. (5.18) (derived in Data).
6. Eq. (5.32) has no weight function. A resonator with a varying density or cross-section (a horn) needs a weight in the orthonormality integral. Check this in Chapters 8 and 13.
7. On p. 132 the text says that the unit force for $G(\mathbf{r}, \mathbf{r}_0)$ is applied at $\mathbf{r}$. Eq. (5.29) puts it at $\mathbf{r}_0$. The equation is correct.
8. The chapter gives no formula for the lock range and no numbers. The `ModeLock` targets above come from the Adler form, which is derived, not printed. Compare with Fletcher (1978) before use.
9. Data issues in `equations.json` (tool): Eq. (5.26) has the section label 5.4 but is in Section 5.3; Eqs. (5.36) and (5.37) have the label 5.5 but are in Section 5.4; Eq. (5.1) has the label "Nonlinear Systems". `chapter.md` starts with a level-3 title and ends with the Part II title page (pdf 151).
10. Fig. 5.1 has no scales. Choose test values that give the same shape (three roots in a band, jumps in the arrow directions) and do not compare pixels.
