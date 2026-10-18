---
chapter: 4
title: "Coupled Vibrating Systems"
---
# Chapter 4 summary: Coupled Vibrating Systems

## Overview

This chapter studies vibrators that share energy through a link, such as a spring, an inductance, a capacitor or a bridge.
Two identical coupled vibrators have two normal modes, and the gap between their frequencies grows with the coupling.
When only one vibrator starts, the energy moves to the other one and back at the beat rate.
A driven two-mass system has two resonances with an antiresonance between them; damping makes the peaks finite.
Coupled electrical circuits obey the same equations, so they are good models of the mechanical systems.
The chapter then shows how to plot frequency response functions (FRFs) and how modal constants make antiresonances.
The last sections apply these ideas to a string on a soundboard and to two strings on one bridge (the cause of the double decay of piano tones).
An appendix adds the six FRF types, modal testing and finite element analysis.

## Sections

### 4.1. Coupling Between Two Identical Vibrators (p. 95)
- Two pendulums joined by a spring $K_c$ (Fig. 4.1) have one in-phase mode at $f_0$ and one out-of-phase mode at a higher frequency, Eq. (4.1).
- The coupling frequency $\omega_c = \sqrt{K_c/m}$ sets the gap: $\omega_1 = \omega_0$, $\omega_2^2 = \omega_0^2 + 2\omega_c^2$.
- If you clamp one pendulum, the other moves at $\omega^2 = \omega_0^2 + \omega_c^2$. This is not a normal mode of the free system.
- If only one pendulum starts with a displacement, the motion moves between the two pendulums over time.

### 4.2. Normal Modes (p. 96)
- The equations of motion, Eqs. (4.2) and (4.3), have a coupling term $-\omega_c^2 x$ in each line.
- The sum and the difference of the two equations give two independent oscillators, Eq. (4.4).
- The normal coordinates $q_1$, $q_2$ turn the axes by $45^\circ$ (Fig. 4.2). Eq. (4.5) writes each pendulum as a sum of the two modes.
- Start with $x_A(0) = A_0$, $x_B(0) = 0$: Eqs. (4.6) and (4.7) give a carrier at $\bar{\omega}$ with an envelope at $\omega_m$. The two envelopes are $90^\circ$ apart (Fig. 4.3).

### 4.3. Weak and Strong Coupling (p. 98)
- Eq. (4.8) gives the mean frequency $\bar{f}$ and the modulation frequency $f_m$.
- For weak coupling ($\omega_c \ll \omega_0$), $f_m \approx \omega_c^2/4\pi\omega_0$, Eq. (4.9). The energy then moves slowly between the pendulums, and the energy in the spring is small.
- The pendulum that gains amplitude lags by $90^\circ$. The driver changes phase by $180^\circ$ when it stops, and the roles change.
- For $\omega_c = 2\omega_0$ the mode ratio is 3:1, $\bar{f} = 2f_0$ and $f_m = f_0$ (Fig. 4.4).
- The gap $\omega_2 - \omega_1$ always grows with coupling (Fig. 4.5). For pendulums, $\omega_1$ does not change.

### 4.4. Forced Vibrations (p. 100)
- A force $F_0\cos\omega t$ on mass A of the system in Fig. 4.6 gives Eq. (4.10). The normal coordinates give two driven oscillators with the same force, Eqs. (4.11) and (4.12).
- Eq. (4.13) gives $x_A$ and $x_B$. Below $\omega_1$ the masses move together; above $\omega_2$ they move in opposite directions (Fig. 4.7).
- Mass A stops at the antiresonance $\omega_A$, Eq. (4.14). This is the frequency of mass B when mass A is held. At $\omega_A$, mass B still moves with amplitude $-F_0/K_c$ (p. 101).
- Damping makes the peaks finite and the phase curves smooth. Neither mass then stops fully at $\omega_A$ (Fig. 4.8).

### 4.5. Coupled Electrical Circuits (p. 103)
- Two RLC loops with mutual inductance $M$ (Fig. 4.9) give Eqs. (4.15) and (4.16). Their product gives Eq. (4.17) with $k^2 = M^2/L_aL_b$.
- Equal loop frequencies give $\omega_{1,2} = \omega_a/\sqrt{1 \pm k}$, Eq. (4.18), and Eq. (4.19) for identical loops (Fig. 4.11). Tight coupling gives two peaks with a dip between them (Fig. 4.10).
- Two LC loops with a common capacitor $C_c$ (Fig. 4.12) give Eqs. (4.20)-(4.22). Equal loops give $\omega = \omega_a\sqrt{1 \mp k}$, Eq. (4.23).
- With identical loops, Eq. (4.24) has the same form as the pendulum result. So $C_c$ is the electrical analog of $K_c$.
- A plot of $\omega$ against $\omega_b$ (Fig. 4.13) shows two curves that avoid each other near $\omega_b = \omega_a$ and follow the uncoupled lines far away.

### 4.6. Forced Vibration of a Two-Mass System (p. 107)
- Mass $m_1$ on spring $K_1$ carries mass $m_2$ on spring $K_2$, and a force drives $m_1$ (Fig. 4.14). This is a model for a bass reflex box, a guitar with fixed ribs, and a dynamic absorber.
- Eq. (4.25) gives the amplitudes $X_1$ and $X_2$. $X_1$ is zero at $\omega = \omega_2 = \sqrt{K_2/m_2}$ (antiresonance).
- Tune $\omega_2$ to $\omega_1$ and the primary mass stops at its old resonance. A dynamic absorber and a tuned bass reflex box use this.
- In a guitar or violin, $m_1$, $K_1$ are the top plate and $m_2$, $K_2$ are the air in the sound hole and the air in the box. Usually $\omega_2 < \omega_1$.

### 4.7. Systems with Many Masses (p. 109)
- Four masses and five springs (Fig. 4.15) give four coupled equations, Eq. (4.26).
- The sum of the equations, Eq. (4.27), removes the internal spring forces.
- Harmonic motion gives a $4 \times 4$ determinant $\Delta$ with $d_i = K_i + K_{i+1} - m_i\omega^2$ on the diagonal. Cramer's rule gives each amplitude (p. 109).

### 4.8. Graphical Representation of Frequency Response Functions (p. 110)
- A mobility plot shows the total FRF and the curve of each mode (Fig. 4.16). Each mode curve has slopes of $\pm 6$ dB/octave away from its peak.
- In a driving-point mobility, the two mode terms subtract between the peaks. This gives an antiresonance. In a transfer mobility they add between the peaks and give only a shallow minimum.
- Rule: two neighbor modes with modal constants of the same sign give an antiresonance; opposite signs give a minimum only. The modal constant is the product of the mode-shape values at the drive point and the response point.
- A driving-point FRF therefore alternates resonances and antiresonances. Fig. 4.17 shows a transfer FRF with four modes.

### 4.9. Vibrating String Coupled to a Soundboard (p. 112)
- Below a soundboard resonance, the bridge acts as a spring; above it, the bridge acts as a mass. So the board mode pushes string modes away from its frequency.
- The correct view is two new normal modes, each a mix of a string mode and a board mode.
- Weak or strong coupling depends on $m/n^2M$ against a limit set by $Q_B$ (p. 114). $m$ is the string mass, $M$ the effective board mass, $n$ the string mode number.
- Weak coupling at coincidence changes the damping of the two modes, not their frequencies. Strong coupling splits the frequencies symmetrically, and each mode gets $Q = 2Q_B$. In the lower mode, string and board move in phase (p. 114). Fig. 4.18 shows the split.
- Fig. 4.19 shows the mode frequencies and half-widths against the detuning $\omega_s - \omega_B$ for weak and strong coupling.

### 4.10. Two Strings Coupled by a Bridge (p. 114)
- Many strings share one bridge, from 4 on a violin to more than 200 on a piano. The bridge couples them.
- Near a string resonance, the bridge impedance changes slowly. This makes a two-mode model possible.
- A reactive bridge pushes the two mode frequencies apart (Fig. 4.20(a)). A resistive bridge pulls them together over a small detuning range, and the two decay rates go to a maximum and a minimum there (Fig. 4.20(b)).
- For nonidentical strings with resistive coupling, the frequencies meet only at zero detuning. One mode then has almost no bridge damping (Fig. 4.21). A complex bridge impedance gives the family of curves in Fig. 4.22.
- Result for instruments: piano unisons decay fast while in phase and slowly after they drift out of phase (double decay). A finger on a second violin string can give a vibrato-like effect.

### Appendix A.1. Structural Dynamics and Frequency Response Functions (p. 117)
- You measure force with a load cell, acceleration with an accelerometer, velocity by integration or near-field sound, and displacement by integration or holographic interferometry.
- Six FRFs exist: compliance $x/F$, mobility $v/F$, accelerance $a/F$, and their inverses: stiffness $F/x$, impedance $F/v$, dynamic mass $F/a$. "Driving point" means the same point; "transfer" means different points.
- On log-log axes each element (mass, resistance, stiffness) is a straight line with slope 0, $\pm 6$ or $\pm 12$ dB/octave (Fig. A4.1). A damped single-degree-of-freedom (SDOF) oscillator follows these lines away from its peak (Fig. A4.2).
- Three ways show phase: magnitude plus phase (Fig. A4.3), real and imaginary parts (Fig. A4.4), and the Nyquist plot (Fig. A4.5). The phase changes by $180^\circ$ through each resonance.

### Appendix A.2. Modal Analysis (p. 121)
- Modal analysis describes a structure by its normal modes. It has a mathematical form (uncouple the equations) and an experimental form (modal testing).
- In an impact test, a hammer with a force gauge taps grid points, and an accelerometer measures the response. The FRF estimate is $H_{ij} = G_{ij}/G_{ii}$ (p. 122).
- SDOF fits use peak picking (imaginary part) or a circle fit in the Nyquist plane. Multi-mode fits use least squares in frequency, or time-domain methods.
- The method was used on violins, pianos, guitars, handbells and steel drums.

### Appendix A.3. Finite Element Analysis (p. 122)
- FEM models a structure as elements joined at nodes. The stiffness matrix gives the force at one node from a unit displacement at another.
- The dynamic form is $(M)\ddot{u} + (R)\dot{u} + (K)u = F\cos(\omega t + \gamma)$ (p. 123).
- Reduction to master nodes makes the matrices smaller. Modal tests help to choose these nodes. FEM and modal testing support each other.

## Key equations

| Eq. | Equation | Meaning | Symbols |
|---|---|---|---|
| (4.1) | $f_1 = \frac{1}{2\pi}\sqrt{\frac{g}{l}}$, $f_2 = \frac{1}{2\pi}\sqrt{\frac{g}{l} + \frac{2K_c}{m}}$ | Modes of two coupled pendulums | $l$ length, $g$ gravity, $K_c$ coupling spring |
| p. 95 | $\omega_c^2 = K_c/m$, $\omega_2^2 = \omega_0^2 + 2\omega_c^2$ | Coupling frequency | $\omega_0$ single pendulum |
| (4.3) | $\ddot{x}_A + (\omega_0^2 + \omega_c^2)x_A - \omega_c^2 x_B = 0$ | Coupled equations (and A, B swapped) | $x_A$, $x_B$ displacements |
| (4.4) | $\frac{d^2}{dt^2}(x_A \pm x_B) + \omega_{1,2}^2(x_A \pm x_B) = 0$ | Uncoupled normal-mode equations | $q_{1,2} = x_A \pm x_B$ |
| (4.7) | $x_A = A_0\cos\omega_m t\cos\bar{\omega}t$, $x_B = A_0\sin\omega_m t\sin\bar{\omega}t$ | Energy exchange (beats) | $\bar{\omega} = (\omega_2 + \omega_1)/2$, $\omega_m = (\omega_2 - \omega_1)/2$ |
| (4.8) | $\bar{f} = \frac{\omega_2 + \omega_1}{4\pi}$, $f_m = \frac{\omega_2 - \omega_1}{4\pi}$ | Mean and modulation frequency | |
| (4.9) | $\bar{f} \simeq \frac{\omega_0}{2\pi}\left(1 + \frac{\omega_c^2}{2\omega_0^2}\right)$, $f_m \simeq \frac{\omega_c^2}{4\pi\omega_0}$ | Weak-coupling limits | $\omega_c \ll \omega_0$ |
| (4.12) | $q_{1,2} = \frac{F_0/m}{\omega_{1,2}^2 - \omega^2}\cos\omega t$ | Forced normal coordinates (no damping) | $F_0$ force on mass A |
| (4.13) | $x_A = \frac{F_0}{m}\frac{\omega_1^2 + \omega_c^2 - \omega^2}{(\omega_1^2 - \omega^2)(\omega_2^2 - \omega^2)}\cos\omega t$, $x_B = \frac{F_0}{m}\frac{\omega_c^2}{(\omega_1^2 - \omega^2)(\omega_2^2 - \omega^2)}\cos\omega t$ | Driven two-mass response | |
| (4.14), p. 101 | $\omega_A^2 = \omega_1^2 + \omega_c^2$; $x_B(\omega_A) = -F_0/K_c$ | Antiresonance of mass A | $\omega_A$ |
| (4.17) | $(\omega^2 - \omega_a^2)(\omega^2 - \omega_b^2) = k^2\omega^4$ | Inductive coupling | $k^2 = M^2/L_aL_b$ |
| (4.18), (4.19) | $\omega_{1,2} = \frac{\omega_a}{\sqrt{1 \pm k}} = \frac{1}{\sqrt{C(L \pm M)}}$ | Inductive coupling, equal loops | $M$ mutual inductance |
| (4.22) | $(\omega^2 - \omega_a^2)(\omega^2 - \omega_b^2) = \omega_{ac}^2\omega_{bc}^2$ | Capacitive coupling | $\omega_a^2 = \frac{1}{L_a}\left(\frac{1}{C_a} + \frac{1}{C_c}\right)$, $\omega_{ac}^2 = \frac{1}{L_aC_c}$ |
| (4.23), (4.24) | $\omega_{1,2} = \omega_a\sqrt{1 \mp k}$; $\omega_2 = \sqrt{\omega_0^2 + 2\omega_c^2}$ | Capacitive coupling, equal loops | $k = \omega_c^2/\omega_a^2$ (see Open questions) |
| (4.25) | $X_1 = \frac{(K_2 - \omega^2m_2)F_0}{D}$, $X_2 = \frac{K_2F_0}{D}$, $D = (K_1 + K_2 - \omega^2m_1)(K_2 - \omega^2m_2) - K_2^2$ | Two-mass vibrator (Fig. 4.14) | print has $k_2$ for $K_2$ |
| (4.26) | $m_i\ddot{x}_i + K_i(x_i - x_{i-1}) - K_{i+1}(x_{i+1} - x_i) = F_i$ | Chain of four masses | $x_0 = x_5 = 0$ |
| (4.27) | $\sum m_i\ddot{x}_i = \sum F_i - K_1x_1 - K_5x_4$ | Internal forces cancel | |
| p. 109 | $\Delta = \det[\text{tridiagonal}(-K_i, d_i, -K_{i+1})]$, $X_1 = \Delta_1/\Delta$ | Amplitudes by Cramer's rule | $d_i = K_i + K_{i+1} - m_i\omega^2$ |
| p. 114 | weak: $\frac{m}{n^2M} < \frac{\pi^2}{4Q_B}$; strong: $\frac{m}{n^2M} > \frac{\pi^2}{4Q_B^2}$ | String-soundboard coupling limit (as printed; see Open questions) | $m$ string mass, $M$ board mass, $Q_B$ board Q |
| p. 117-119 | $x/F$, $v/F$, $a/F$, $F/x$, $F/v$, $F/a$ | The six FRFs | compliance, mobility, accelerance, stiffness, impedance, dynamic mass |
| p. 122 | $H_{ij}(\omega) = \frac{S_i^*S_j}{S_i^*S_i} = \frac{G_{ij}}{G_{ii}}$ | FRF estimate from a tap test | $G_{ij}$ cross spectrum, $G_{ii}$ force power spectrum |
| p. 123 | $(M)\ddot{u} + (R)\dot{u} + (K)u = (F)\cos(\omega t + \gamma)$ | FEM equation of motion | mass, damping, stiffness matrices |

## Concepts

| Term | Definition |
|---|---|
| Coupling | A link (spring, inductance, capacitor, bridge) that lets two vibrators exchange energy |
| Normal mode | A motion in which all parts move at one frequency with fixed amplitude ratios |
| Normal coordinate | A combination of displacements that moves as one independent oscillator ($q = x_A \pm x_B$) |
| Coupling frequency $\omega_c$ | $\sqrt{K_c/m}$; a measure of coupling strength |
| Weak coupling | $\omega_c \ll \omega_0$; slow energy exchange; small frequency gap |
| Strong coupling | Large frequency gap; fast energy exchange (Fig. 4.4) |
| Energy exchange (beats) | Envelope motion at $\omega_m$ when only one vibrator starts |
| Antiresonance | A frequency where the response at the drive point goes to zero (no damping) or to a minimum |
| Coupling coefficient $k$ | Dimensionless coupling of two circuits; $k^2 = M^2/L_aL_b$ for inductive coupling |
| Avoided crossing (veering) | Two coupled mode frequencies approach but do not cross as a parameter changes (Fig. 4.13) |
| Dynamic absorber | Small tuned mass and spring that stops a primary mass at its resonance |
| Driving-point FRF | Force and response at the same point |
| Transfer FRF | Force and response at different points |
| Compliance, mobility, accelerance | $x/F$, $v/F$, $a/F$ |
| Dynamic stiffness, impedance, dynamic mass | $F/x$, $F/v$, $F/a$ |
| Modal constant | Product of the mode-shape values at the drive point and the response point |
| Nyquist plot | Imaginary part against real part of an FRF; one mode makes a circle |
| Mode splitting | One string mode becomes two coupled modes near a board resonance |
| Reactive coupling | Bridge impedance mainly imaginary; mode frequencies repel |
| Resistive coupling | Bridge impedance mainly real; mode frequencies attract, decay rates split |
| Double decay | Fast first decay and slow later decay of coupled unison strings |
| Modal testing | Measurement of FRFs at many points to find mode frequencies, shapes and damping |
| Peak picking, circle fit | SDOF methods to get modal parameters from a measured FRF |
| Finite element method | Numerical model of a structure from elements joined at nodes |
| Master nodes | Nodes kept when the FEM matrices are reduced |

## Figures

| Fig. | Shows | Can we compute it? |
|---|---|---|
| 4.1 | Two pendulums joined by a spring (p. 96) | no: schematic drawing |
| 4.2 | Normal axes $q_1$, $q_2$ at $45^\circ$ to $x_A$, $x_B$ (p. 97) | yes: draw the rotated axes |
| 4.3 | Photo of two coupled pendulums with lamps (p. 98) | no: measured photo; `osc::Mdof` with light damping gives the same envelope pattern |
| 4.4 | $x_A$, $x_B$ for $\omega_c = 2\omega_0$ (p. 99) | yes: Eq. (4.6) with $\omega_2 = 3\omega_0$ |
| 4.5 | $\omega_1$, $\omega_2$ against $\omega_c$ (p. 99) | yes: Eq. (4.1) |
| 4.6 | Two masses, three springs (p. 100) | no: schematic drawing |
| 4.7 | Amplitudes (linear and log) and phases of the undamped driven system (p. 102) | yes: Eq. (4.13) |
| 4.8 | Damped amplitude and phase of A and B; phase difference (p. 103) | yes: complex solve of Eq. (4.10) with damping; damping value not printed |
| 4.9 | Two RLC loops with mutual inductance (p. 103) | no: circuit drawing |
| 4.10 | Current against $\omega$ for three values of $k$ (p. 105) | yes: complex solve of Eq. (4.15); $R$ and $k$ values not printed |
| 4.11 | $\omega_1$, $\omega_2$ against $M$ from 0 to $L$ (p. 105) | yes: Eq. (4.19) |
| 4.12 | Two LC loops with a coupling capacitor (p. 106) | no: circuit drawing |
| 4.13 | Mode frequencies against $\omega_b$ (p. 107) | yes: roots of Eq. (4.22) |
| 4.14 | Two-mass vibrator and its circuit (p. 108) | no: schematic drawing |
| 4.15 | Four masses and five springs (p. 109) | no: schematic drawing |
| 4.16 | Driving-point and transfer mobility of a 2-DOF system with mode curves (p. 110) | yes: modal sum; peaks near 100 and 225 Hz read from the plot |
| 4.17 | Transfer mobility of a 4-DOF system with mode curves (p. 111) | yes: modal sum; peaks near 3.2, 10, 20, 40 Hz read from the plot |
| 4.18 | Mode splitting against $m/n^2M$ for $Q_B$ = 10 to $\infty$ (p. 112) | yes: string-board eigenvalue problem; see Open questions for the $Q_B$ limits |
| 4.19 | String-board mode frequencies and half-widths against detuning, weak and strong (p. 113) | yes: same model; coupling values not printed, so fit them |
| 4.20 | Two identical strings, reactive and resistive bridge (p. 115) | yes: two-string bridge model; fit the coupling value |
| 4.21 | Two nonidentical strings, resistive coupling (p. 116) | yes: same model |
| 4.22 | Two strings, complex bridge impedance, several phases (p. 117) | yes: same model with complex admittance (Weinreich, 1977) |
| A4.1 | Six FRF types for single elements, log-log (p. 118) | yes: straight lines from $m$, $R$, $K$ |
| A4.2 | Compliance, mobility, accelerance of a damped SDOF (p. 119) | yes: SDOF with $K \approx 3 \times 10^6$ N/m, $m \approx 190$ kg, $Q \approx 40$ (read from the plot) |
| A4.3 | Magnitude and phase of three FRFs (p. 120) | yes: `analysis::FreqResponse` |
| A4.4 | Real and imaginary parts of three FRFs at 20 Hz (p. 120) | yes: SDOF at 20 Hz; $\mathrm{Re}\,Y$ peak near 0.8 m s⁻¹/N gives $R \approx 1.25$ N s/m |
| A4.5 | Nyquist circles of compliance, mobility, accelerance (p. 121) | yes: SDOF FRF in the complex plane |

## Data worth encoding

- Pendulum strong-coupling case: $\omega_c = 2\omega_0$ gives $f_1 = f_0$, $f_2 = 3f_0$, $\bar{f} = 2f_0$, $f_m = f_0$ (p. 99). Use it as an exact test.
- FRF slopes on log-log axes (Fig. A4.1, p. 119): compliance 0 then $-12$ dB/oct; mobility $+6$ then $-6$ dB/oct; accelerance $+12$ then 0 dB/oct. The inverse FRFs have the opposite slopes.
- Phase change through one resonance (p. 119): compliance $0^\circ$ to $180^\circ$, mobility $90^\circ$ to $270^\circ$, accelerance $180^\circ$ to $360^\circ$ (lag convention).
- Fig. 4.18: curves for $Q_B$ = 10, 12, 17, 25, 50, $\infty$; axis $m/n^2M$ from 0 to 0.04; split up to about 0.09. The curves start at about 0, 2.5, 5, 7.5, 10 and 12.5 $\times 10^{-3}$.
- Fig. 4.16: 2-DOF peaks near 100 Hz and 225 Hz; driving-point antiresonance near 175 Hz; scale dB re 1 m s⁻¹/N.
- Fig. 4.17: 4-DOF peaks near 3.2, 10, 20 and 40 Hz; antiresonance near 7.5 Hz; minima near 15 Hz and 29 Hz.
- Fig. A4.2 (read from the plot): low-frequency compliance $-130$ dB re 1 m/N ($K \approx 3.2 \times 10^6$ N/m), resonance near 20 Hz, peak compliance near $-98$ dB ($Q \approx 40$).
- Fig. A4.4 (read from the plot): $f_0 = 20$ Hz; peak $\mathrm{Re}\,Y \approx 0.8$, peak $\mathrm{Im}$ compliance $\approx -6.5 \times 10^{-3}$ m/N, peak $\mathrm{Im}$ accelerance $\approx 100$ m s⁻²/N. All three give $R \approx 1.2$-$1.3$ N s/m.
- String count on one bridge: 4 (violin) to more than 200 (piano) (p. 114).
- Plot ranges for the two-string figures: Fig. 4.20 and Fig. 4.21 use detuning $\pm 0.02$ and $\pm 0.01$ of $\omega_1$; Fig. 4.19(b) uses $\pm 0.08$ of $\omega_B$; Fig. 4.22 uses normalized units $\pm 3$.

## Experiments and playgrounds

Pendulum frequencies are below the audible range. Those playgrounds map the motion to audio with a time-scale control (for example, 1 Hz becomes 220 Hz).

| Idea | Learner changes | Learner sees | Learner hears | Engine part | Check |
|---|---|---|---|---|---|
| Coupled pendulums | $K_c$ (or $\omega_c/\omega_0$), start positions of A and B, damping | Animated bobs; $x_A(t)$, $x_B(t)$; energy of each bob; mode plot of Fig. 4.2 | Two tones (time-scaled) whose loudness moves from one to the other at $f_m$ | `osc::Mdof` (pendulum preset) | Eqs. (4.7)-(4.9); Fig. 4.3 envelope; Fig. 4.4 at $\omega_c = 2\omega_0$ |
| Mode gap against coupling | $\omega_c$, or $M$, or $C_c$, and the detuning $\omega_b/\omega_a$ | Mode frequencies against the parameter; avoided crossing | Two tones that come close but never meet | `osc::Mdof`, `circuit::CoupledLoops` | Fig. 4.5; Eq. (4.19) and Fig. 4.11; Eq. (4.22) and Fig. 4.13 |
| Drive a two-mass system | Drive frequency (sweep), damping, which mass to observe | $\lvert x_A\rvert$, $\lvert x_B\rvert$, phases, phase difference; cursor at $\omega_A$ | The drive tone through mass A goes quiet at $\omega_A$; through mass B it does not | `analysis::FreqResponse` (MDOF), `osc::Mdof` | Eqs. (4.13), (4.14); $x_B(\omega_A) = -F_0/K_c$; Figs. 4.7, 4.8 |
| Dynamic absorber and bass reflex | $m_2$, $K_2$ (tuning ratio $\omega_2/\omega_1$), $m_1$, $K_1$, damping | $X_1$ and $X_2$ curves; the notch in $X_1$ moves with $\omega_2$ | Swept tone of the main mass with a silent gap at the tuned frequency | `analysis::FreqResponse`, `osc::Mdof` (two-mass preset) | Eq. (4.25) with $K_2$; $X_1 = 0$ at $\omega_2$ |
| FRF gallery | $m$, $K$, $R$ of one SDOF; FRF type (six); view (log magnitude, phase, real and imaginary, Nyquist) | The same resonance in all views; slopes of 6 and 12 dB/oct | A swept sine that swells at $f_0$ | `analysis::FreqResponse` (SDOF, exists in `analysis::sdof`) | Figs. A4.1-A4.5; values of Fig. A4.2 and Fig. A4.4 |
| Modal-sum lab | Number of modes (2 to 4), mode frequencies, Q values, drive and response points on a chain | Total FRF with each mode curve; antiresonances that appear and vanish as points move | Response tones; a missing note at a node | `analysis::DrivingPoint` (modal sum) | Figs. 4.16, 4.17; same-sign rule on p. 111 |
| Virtual tap test | Tap points on a simulated chain or plate; hammer tip (pulse width); noise level; number of averages | Force and response signals; $H_{ij}$ and coherence; peak-pick and circle-fit results against the true modes | The tap sounds at each point | `analysis::TransferEstimate`, `modal::Fit`, `modal::PlateModes` | Eq. on p. 122; fitted modes within 1 % of the model; Fig. A4.5 circle |
| String on a soundboard | $m/n^2M$, $Q_B$, detuning of string and board mode, pluck point | $\Omega_\pm$ and half-widths against detuning; mode shapes (in phase, out of phase) | A split partial that beats, or a partial that dies fast, near the board resonance | `coupled::StringSoundboard`, `string::Modal` | Fig. 4.18; Fig. 4.19; $Q = 2Q_B$ at strong coupling (p. 114) |
| Piano unison | Mistuning in cents, bridge admittance (size and phase from resistive to reactive), hammer unevenness, number of strings (2 or 3) | Decay curve in dB with two slopes; $\Omega_\pm$ and decay rates against mistuning | Fast first decay, then a long aftersound; beats when the mistuning is large | `coupled::BridgeStrings`, `string::BridgeJunction` | Figs. 4.20-4.22; double decay described on p. 116 |
| Coupled circuits | $L$, $C$, $R$, $M$ or $C_c$ | Loop currents against frequency; peak split; dip between peaks | Two coupled audio-rate resonators: one tone or two | `circuit::CoupledLoops` | Eqs. (4.17)-(4.19), (4.22)-(4.24); Figs. 4.10, 4.11, 4.13 |

## Engine parts this chapter needs

Shared rules for all parts:
- Keep one Rust core with `f64` state. Export it through plain C-ABI functions to WASM for the AudioWorklet, and through PyO3 for the marimo notebooks (ADR 0002).
- Give each model `process(block)` for real-time audio (no allocation) and `simulate(params, t) -> arrays` for notebooks and tests.
- Reuse `osc::Sdof` (exists and is tested) for each mode of a modal model. Its exact discrete transition is valid for all damping values.
- Store complex FRFs as `C64` (the type in `complex.rs`). Use one sign convention ($e^{j\omega t}$, phase as lag) in all parts.

| Part | Inputs | Outputs | Numerical method | Validation target |
|---|---|---|---|---|
| `osc::Mdof` (extend from Chapters 1 and 2) | Mass matrix, stiffness matrix, damping matrix (or modal Q values); force on each mass; initial state; presets: coupled pendulums ($\omega_0$, $\omega_c$), Fig. 4.6, Fig. 4.14, chain of $N$ masses | Mode frequencies, mass-normalized shapes; $x_i(t)$; energy of each mass; audio | Symmetric generalized eigenproblem (Cholesky, then Jacobi or QL); proportional damping: sum of `osc::Sdof` modes; general damping: exact discrete transition of the $2N$ state-space system (matrix exponential by scaling and squaring) | Eq. (4.1); Eq. (4.4) modes; Eqs. (4.7), (4.8) beat times; Eq. (4.9) for small $\omega_c$; Fig. 4.4 (3:1); Fig. 4.5; Eq. (4.27) at every step |
| `analysis::FreqResponse` (extend to MDOF) | Same matrices; drive point(s); response point(s); frequency grid; FRF type (six) | Complex FRF; magnitude, phase, real, imaginary, Nyquist data | Complex LU solve of $(K - \omega^2M + j\omega R)X = F$ per frequency | Eq. (4.13) at $R = 0$; Eq. (4.14) and $x_B(\omega_A) = -F_0/K_c$; Eq. (4.25) (with $K_2$); Cramer result on p. 109 (with the corrected row 3); Figs. 4.7, 4.8; Fig. A4.1 slopes; Fig. A4.2 values |
| `analysis::DrivingPoint` (reuse from Chapter 3) | Mode list (frequency, Q, modal mass, shape values at drive and response points) | FRF and each mode term; modal constants with sign; list of antiresonances | Modal sum $\sum_r \phi_r(j)\phi_r(k)/[m_r(\omega_r^2 - \omega^2 + j\omega\omega_r/Q_r)]$, times $j\omega$ for mobility | Same as `analysis::FreqResponse` for proportional damping (to $10^{-12}$ relative); Figs. 4.16, 4.17 shapes; same-sign rule (p. 111) |
| `circuit::CoupledLoops` (extend `analysis::Analog` from Chapter 1) | $L_a$, $C_a$, $R_a$, $L_b$, $C_b$, $R_b$; $M$ or $C_c$ | Mode frequencies; loop currents against frequency; time response | $2 \times 2$ eigenproblem and complex solve; map $C_c \to K_c$ for the mechanical twin | Eqs. (4.17)-(4.19); Eqs. (4.22)-(4.24); Fig. 4.10, Fig. 4.11, Fig. 4.13; same modes as `osc::Mdof` for Fig. 4.6 |
| `coupled::StringSoundboard` | String: $T$, $\mu$, $L$ (or $f_1$ and mass $m$), loss; board mode: $M$, $\omega_B$, $Q_B$; mode number $n$; pluck and pickup | $\Omega_\pm$, Q of each coupled mode, mode mix; bridge force; audio | Per string mode: complex root of the end condition $\tan kL = -Tk/[M(\omega_B^2 - \omega^2 + j\omega\omega_B/Q_B)]$ near $kL = n\pi$ (Newton from the uncoupled values); for audio, `string::Waveguide` ended by a digital board resonator | Fig. 4.18: the $Q_B = \infty$ curve, $\Delta\Omega/\omega = (2/\pi)\sqrt{m/2n^2M}$ (0.090 at 0.04); Fig. 4.19 shapes; $Q = 2Q_B$ in strong coupling (p. 114); Chapter 2 limits (mass end raises, spring end lowers; Eq. (2.38)) |
| `coupled::BridgeStrings` (two or three strings, one bridge) | String frequencies $\omega_1$, $\omega_2$ (mistuning), string impedance $Z_0$, bridge admittance $Y = G + jB$ near the string frequency, initial amplitudes | Complex eigenvalues $\Omega_\pm$ (frequency and decay rate), mode vectors, envelope $A(t)$ in dB, audio | $2 \times 2$ (or $3 \times 3$) complex eigenproblem from the Weinreich (1977) model; time response as a sum of damped modes through `osc::Sdof` | Figs. 4.20(a) (repulsion for imaginary $Y$) and 4.20(b) (attraction and decay split for real $Y$); Fig. 4.21 (one decay rate goes to zero at $\omega_1 = \omega_2$); Fig. 4.22; two-slope decay (p. 116) |
| `string::BridgeJunction` | Two or three `string::Waveguide` lines; bridge admittance as a digital filter | Audio with coupled decay; bridge force | Scattering junction of the delay lines at a common bridge point; passive filter for $Y(\omega)$ | Its decay rates and frequencies match `coupled::BridgeStrings` within 1 %; energy never grows with a passive $Y$ |
| `analysis::TransferEstimate` | Force signal, response signal, window, block length, averages | $H_{ij}(\omega) = G_{ij}/G_{ii}$; coherence | Welch averaging of cross and auto spectra (FFT) | Eq. on p. 122; recovers the `analysis::FreqResponse` FRF of a test system to 1 % with noise input; coherence near 1 without added noise |
| `modal::Fit` | Measured complex FRF, frequency bands of the modes | $\omega_r$, $Q_r$, modal constant (with sign) per mode | Peak picking on the imaginary part; algebraic circle fit in the Nyquist plane; multi-mode rational-fraction least squares | Recovers the modes of synthetic FRFs (Figs. 4.16, 4.17, A4.4) within 0.1 % in frequency and 2 % in Q; Fig. A4.5 circle |
| `fem::reduce` (offline Python, with `fem::plate_modes` from Chapter 3) | Full $K$, $M$ matrices; master DOF list | Reduced $K$, $M$; low modes | Static (Guyan) reduction to master DOFs; then the generalized eigenproblem | Low modes of the reduced model within 1 % of the full model (p. 123 idea); a chain of springs reduces exactly at zero mass of the slave nodes |

## Links to other chapters

- Chapter 1, Section 1.7 (Forced Oscillations): the SDOF FRFs (Eqs. (1.60)-(1.65)) are the base of Appendix A.1 and of each mode term in Section 4.8.
- Chapter 1, Section 1.11 (Normal Modes of Two-Mass Systems): Fig. 1.20 and Eq. (1.74) start Section 4.1.
- Chapter 1, Appendix A.1: mechanical-electrical analogs come back in Section 4.5 and Fig. 4.14(b).
- Chapter 2, Section 2.12 (Motion of the End Supports): a masslike or springlike end support explains the mode shifts of Section 4.9.
- Chapter 3, Sections 3.9-3.11: ring and X modes of plates are an avoided crossing of two coupled modes, as in Fig. 4.13.
- Chapter 3, Section 3.15 (Driving Point Impedance): Figs. 3.22 and 3.23 show the resonance and antiresonance pattern of Section 4.8.
- Chapter 5, Sections 5.4 and 5.5 (Multimode Systems; Mode Locking): nonlinear coupling of modes.
- Chapter 6, Section 6.5 (Acoustic Components at Low Frequencies): the air spring and air mass of the bass reflex and guitar models of Section 4.6.
- Chapter 9, Sections 9.2, 9.5 and 9.6: the guitar as coupled vibrators; two-oscillator and three-oscillator models.
- Chapter 10, Sections 10.6 and 10.9 (The Bridge; The Wolf Tone): strong string-body coupling.
- Chapter 11, Section 11.6 (The Clavichord): sound decay of coupled strings.
- Chapter 12, Sections 12.5 and 12.6 (The Soundboard; Sound Decay): double decay of piano unisons (Weinreich).
- Chapters 20 and 21: modal testing of steel drums and handbells (cited in Appendix A.2).

## Open questions

1. The weak-coupling limit on p. 114 prints $\pi^2/4Q_B$ and the strong limit prints $\pi^2/4Q_B^2$. Only one form can be correct. A model of a string fixed at one end and joined at the other end to a board SDOF gives a split of $\frac{\omega}{2}\sqrt{\frac{8m}{\pi^2n^2M} - \frac{1}{Q_B^2}}$. This gives the limit $\pi^2/8Q_B^2$ and $Q = 2Q_B$. Its $Q_B = \infty$ curve agrees with Fig. 4.18 (0.090 at 0.04). But the curves of Fig. 4.18 start at about $1/(8Q_B)$ (0, 2.5, ..., 12.5 $\times 10^{-3}$), not at $\pi^2/8Q_B^2$. Only $Q_B = 10$ agrees. Check Gough (1981) for the definition of $M$ and the labels.
2. Fig. 4.19(a) and Fig. 4.20(a) show the same curves with different axis labels. Fig. 4.19(a) is "weak coupling", but its curves show a clear avoided crossing. This does not agree with the text on p. 114 (no frequency change at coincidence). Check Gough (1981).
3. On p. 116 the text swaps Figs. 4.21 and 4.22. The captions and the art agree with each other: Fig. 4.21 is two nonidentical strings with resistive coupling; Fig. 4.22 is a complex bridge impedance (Weinreich).
4. On p. 111 the text says that the modal constant of Fig. 4.17 changes sign from mode 1 to mode 2 and gives an antiresonance. The rule on the same page says that the same sign gives an antiresonance. The plot (antiresonance between modes 1 and 2, minima after) agrees with the rule. Use the rule.
5. Print errors kept "as printed" in `chapter.md`: Eq. (4.25b) has $k_2$ for $K_2$; row 3 of $\Delta$ (p. 109) has 0 where $-K_3$ goes; the FEM line on p. 123 writes $(u)(K)$ for $(K)(u)$.
6. Wrong cross-references: p. 100 cites Eq. (1.39) (a decay time); Eq. (1.60) with $R = 0$ fits. p. 101 cites Fig. 1.8 (a circuit) for the $90^\circ$ lag; Fig. 1.12 fits. p. 111 calls Fig. 3.22 an admittance and Fig. 3.21 an impedance; Fig. 3.23 (plate admittance) and Fig. 3.22 (bar impedance) fit.
7. The text does not define $k$ for capacitive coupling (Eq. (4.23)). For equal loops, $k = \omega_c^2/\omega_a^2 = C/(C + C_c)$. This agrees with the caption of Fig. 4.13 ($k \to 0$ when $C_c \to \infty$). Confirm.
8. The normal coordinates change scale. Section 4.2 turns the axes by $45^\circ$ and uses $Q/\sqrt{2}$. Section 4.4 uses $q = x_A \pm x_B$ and $x = (q_1 \pm q_2)/2$. The engine must use mass-normalized shapes and convert only for display. The text after Eq. (4.20) also writes $I_1$, $I_2$ for $I_a$, $I_b$.
9. Section 4.10 gives no equations. `coupled::BridgeStrings` needs Weinreich (1977) and Gough (1981). Chapter 12, Section 12.6 may give more. The axis unit of Fig. 4.22 ($\pm 3$, $\pm 6$) is a scaled detuning. Find the scale before using it as a test.
10. Figs. 4.8, 4.10, 4.16, 4.17, 4.19-4.22 do not print their parameter values. Tests can check shapes, sign rules and limits, but numbers must come from fits or from the sources (Ewins, 1984; Gough, 1981; Weinreich, 1977).
11. Figs. 4.19, 4.20 and A4.1 are printed sideways. The crops keep that turn. The web reader must turn them $90^\circ$ clockwise for display.
