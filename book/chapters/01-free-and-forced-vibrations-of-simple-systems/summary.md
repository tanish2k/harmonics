---
chapter: 1
title: "Free and Forced Vibrations of Simple Systems"
---
# Chapter 1 summary: Free and Forced Vibrations of Simple Systems

## Overview

This chapter gives the mathematics of the simplest vibrator: one mass on one spring.
It starts with free motion without loss, then adds damping, a driving force, a second dimension, a second mass and a cubic spring force.
Complex amplitudes and phasors change the differential equations into algebra.
The chapter defines the quality factor $Q$, the mechanical impedance, the mobility and the normal modes.
Later chapters treat a string, a plate or an air column as a set of these oscillators, so every instrument chapter uses these tools.
The resonance curve and the attack transient explain how a resonator selects frequencies and how a note starts.
The nonlinear section shows a frequency that changes with amplitude, new harmonics and sudden jumps in amplitude.
An appendix maps each mechanical element to an electrical element.

## Sections

### Introduction (p. 3)
- Instruments make sound with mechanical, acoustical or electrical vibrations. Often several coupled vibrators work together.
- A vibrator needs stiffness (a restoring force) and inertia (mass). A damper removes energy.
- During each cycle, energy moves between the kinetic form and the potential form.
- Most restoring forces obey Hooke's law when the displacement is small.

### 1.1. Simple Harmonic Motion in One Dimension (p. 4)
- Newton's second law and Hooke's law give $\ddot{x} + \omega_0^2 x = 0$ with $\omega_0 = \sqrt{K/m}$, Eq. (1.2).
- The solution is a cosine with an amplitude and a phase, Eq. (1.3), or a cosine plus a sine, Eq. (1.4).
- Velocity leads displacement by 90°. Acceleration is 180° from displacement (Fig. 1.2).
- The initial displacement $x_0$ and initial velocity $v_0$ set the two constants, Eqs. (1.7) and (1.8).

### 1.2. Complex Amplitudes (p. 6)
- The real motion is the real part of $\tilde{A}e^{j\omega_0 t}$, with $j = \sqrt{-1}$, Eq. (1.9).
- The complex amplitude $\tilde{A} = Ae^{j\phi}$ holds the amplitude and the phase in one number.
- Each time derivative multiplies the complex quantity by $j\omega_0$, Eqs. (1.11) and (1.12).
- A phasor is a vector that turns at $\omega_0$ in the complex plane. Its projection on the real axis is the real motion (Fig. 1.3).

### 1.3. Superposition of Two Harmonic Motions in One Dimension (p. 7)
- In a linear system, the total response is the sum of the responses to each excitation.
- Motions at one frequency add head to tail as phasors. The result is one sinusoid at that frequency, Eqs. (1.13)-(1.19), Fig. 1.4.
- Motions at two frequencies repeat only when the frequency ratio is a rational number (p. 8).
- Close frequencies give beats. The envelope moves between $A_1 + A_2$ and $\lvert A_1 - A_2 \rvert$ at the difference frequency, Eq. (1.24), Fig. 1.5.
- Beats are not amplitude modulation. A beat signal has two spectral lines; an amplitude-modulated signal has three (p. 9).

### 1.4. Energy (p. 10)
- Potential energy is $\frac{1}{2}Kx^2$, Eq. (1.28). Kinetic energy is $\frac{1}{2}mv^2$.
- The two energies change as $\cos^2$ and $\sin^2$. Without loss, their sum stays constant, Eq. (1.31).

### 1.5. Damped Oscillations (p. 10)
- A viscous force $-R\dot{x}$ gives $\ddot{x} + 2\alpha\dot{x} + \omega_0^2 x = 0$ with $\alpha = R/2m$, Eq. (1.32).
- A trial solution $e^{\gamma t}$ gives two roots, Eq. (1.34). For small damping, the motion is a decaying cosine at $\omega_d = \sqrt{\omega_0^2 - \alpha^2}$, Eqs. (1.36)-(1.38).
- The amplitude falls to $1/e$ in the decay time $\tau = 1/\alpha = 2m/R$, Eq. (1.39).
- At $\alpha = \omega_0$ the system is critically damped, Eq. (1.40). Above that value it is overdamped and does not oscillate (Fig. 1.6).
- The power loss is $R\dot{x}^2$, Eq. (1.41). The quality factor is $Q = \omega_0/2\alpha$, Eq. (1.42).

### 1.6. Other Simple Vibrating Systems (p. 12)
- A piston on a trapped column of air has stiffness $\gamma p_a S/L$. Eq. (1.43) gives its frequency.
- In a Helmholtz resonator, the air in the neck is the mass and the air in the cavity is the spring, Eqs. (1.44) and (1.45). A narrower neck gives a lower frequency.
- A hole without a neck gets an effective neck length from the end correction, Eqs. (1.46) and (1.47).
- A pendulum, Eq. (1.48), and an RLC circuit, Eqs. (1.49)-(1.51), obey the same equation as the mass and spring.
- Spring constants add in parallel. Their reciprocals add in series (p. 15, Fig. 1.9).
- A mass between two stretched springs has the longitudinal frequency of Eq. (1.53). The transverse force has a linear term and a cubic term, Eq. (1.55).
- When the springs are only a little stretched ($a \cong a_0$), the transverse frequency is low and the motion is not sinusoidal.

### 1.7. Forced Oscillations (p. 16)
- A driving force $f(t)$ gives Eq. (1.57). The solution has a transient part and a steady-state part.
- For a drive $Fe^{j\omega t}$, the steady state is algebra: Eq. (1.60) for displacement and Eq. (1.61) for velocity.
- The mechanical impedance is $\tilde{Z} = \tilde{F}/\tilde{v} = R + jX_m$, Eq. (1.62). The mobility (admittance) is $1/\tilde{Z}$.
- Stiffness controls the response below resonance, resistance at resonance, and mass above resonance (Fig. 1.12).
- At resonance, the amplitude is $Q$ times the static displacement $F/K$, Eq. (1.64).
- The displacement lags the force by 0° at low frequency, 90° at resonance and 180° at high frequency, Eq. (1.65). Fig. 1.13 shows impedance, mobility and a Nyquist plot.

### 1.8. Transient Response of an Oscillator (p. 20)
- After an impulse, the free decay holds about $Q/\pi$ cycles in one decay time (Fig. 1.14).
- A sinusoidal force that starts suddenly excites the natural frequency and the drive frequency together, Eq. (1.66).
- Near resonance, the two parts beat at $\lvert f - f_0 \rvert$ during the attack. At $f = f_0$, the amplitude grows smoothly to its final value (Fig. 1.15).

### 1.9. Two-Dimensional Harmonic Oscillator (p. 22)
- A mass between two crossed spring pairs has the exact potential energy of Eq. (1.67).
- The force to third order, Eq. (1.68), has an $xy^2$ term. This term couples the two directions.
- For small amplitudes, $x$ and $y$ are independent normal modes. Eqs. (1.69) and (1.70) give their frequencies.
- Close mode frequencies make the orbit change slowly between a line and an ellipse. Rotated springs give rotated normal coordinates (Fig. 1.17).

### 1.10. Graphical Representations of Vibrations: Lissajous Figures (p. 23)
- An oscilloscope can show signals against time or one signal against another (Fig. 1.18).
- On an X-Y display of force and displacement, the phase is $\sin^{-1}(B/A)$, Eq. (1.71). The display must be centered.
- Integer frequency ratios $m\omega_1 = n\omega_2$ give stable Lissajous figures (Fig. 1.19).

### 1.11. Normal Modes of Two-Mass Systems (p. 25)
- Two equal masses and three equal springs give two coupled equations, Eq. (1.72).
- The determinant condition, Eq. (1.74), gives $\omega_0$ (masses move together) and $\sqrt{3}\omega_0$ (masses move in opposite directions).
- The normal coordinates are $x_1 + x_2$ and $x_1 - x_2$. A system started in one normal mode stays in that mode.
- When the masses can also move sideways, there are four modes: two longitudinal and two transverse (Fig. 1.20b).

### 1.12. Nonlinear Vibrations of a Simple System (p. 26)
- A cubic force term $bx^3$ stops superposition. The response then depends on the amplitude.
- Successive approximation (Duffing's method) gives a third harmonic, Eq. (1.79), and an amplitude-frequency relation, Eq. (1.80).
- The response curve bends and has more than one value over a frequency range (Fig. 1.21).
- A hardening spring ($b > 0$) raises the frequency with amplitude. A softening spring ($b < 0$) lowers it.
- With damping, the amplitude jumps at some frequencies and shows hysteresis (Fig. 1.22).
- In a system with many modes, nonlinear terms couple the modes, Eq. (1.81). Bows and reeds are a different case: their driving force depends on the motion.

### Appendix A.1. Alternative Ways of Expressing Harmonic Motion (p. 29)
- The free solution has four equal forms: amplitude and phase, cosine and sine, real part of a complex exponential, and a pair of complex conjugates.
- Eqs. (A1.3)-(A1.6) convert the constants from one form to another.

### Appendix A.2. Equivalent Electrical Circuit for a Simple Oscillator (p. 30)
- The impedance analogy maps force to voltage, velocity to current, mass to inductance, stiffness to $1/C$, and resistance to resistance (Fig. A1.1).
- Eqs. (A1.7a) and (A1.7b) give the two impedances. Eq. (A1.8) gives the circuit resonance.
- A force on the far end of the spring gives a parallel circuit (Fig. A1.2).
- That drive point has an antiresonance at $f_0$: the velocity is a minimum and the impedance is a maximum (Fig. A1.3).

## Key equations

| Eq. | Equation | Meaning | Symbols |
|---|---|---|---|
| (1.2) | $\ddot{x} + \omega_0^2 x = 0$ | Free motion without loss | $\omega_0 = \sqrt{K/m}$; $K$ stiffness, $m$ mass |
| (1.3) | $x = A\cos(\omega_0 t + \phi)$ | General free solution | $A$ amplitude, $\phi$ initial phase |
| (1.8) | $x = x_0\cos\omega_0 t + \frac{v_0}{\omega_0}\sin\omega_0 t$ | Free solution from the initial state | $x_0$, $v_0$ at $t = 0$ |
| (1.14) | $A = \sqrt{(A_1\cos\phi_1 + A_2\cos\phi_2)^2 + (A_1\sin\phi_1 + A_2\sin\phi_2)^2}$ | Amplitude of two motions at one frequency | $A_n$, $\phi_n$ of each part |
| (1.24) | $A(t) = \sqrt{A_1^2 + A_2^2 + 2A_1A_2\cos(\phi_1 - \phi_2 - \Delta\omega t)}$ | Beat envelope | $\Delta\omega = \omega_2 - \omega_1$ |
| (1.31) | $E = \frac{1}{2}KA^2 = \frac{1}{2}m\omega_0^2A^2$ | Total energy is constant without loss | $E$ total energy |
| (1.32) | $\ddot{x} + 2\alpha\dot{x} + \omega_0^2 x = 0$ | Damped free motion | $\alpha = R/2m$; $R$ mechanical resistance |
| (1.34) | $\gamma = -\alpha \pm j\omega_d$ | Roots of the damped equation | $\omega_d = \sqrt{\omega_0^2 - \alpha^2}$ |
| (1.38) | $x = e^{-\alpha t}\left(x_0\cos\omega_d t + \frac{v_0 + \alpha x_0}{\omega_d}\sin\omega_d t\right)$ | Damped motion from the initial state | as above |
| (1.39) | $\tau = 1/\alpha = 2m/R$ | Decay time to $1/e$ of the amplitude | $\tau$ decay time |
| (1.40) | $x_c = x_0(1 + \alpha t)e^{-\alpha t}$ | Critically damped return ($\alpha = \omega_0$) | $x_c$ displacement |
| (1.42) | $Q = \frac{K}{R\omega_0} = \frac{\omega_0}{2\alpha}$ | Quality factor | $Q$ |
| (1.45) | $f_0 = \frac{c}{2\pi}\sqrt{\frac{S}{VL}}$ | Helmholtz resonator frequency | $S$ neck area, $L$ neck length, $V$ cavity volume, $c$ sound speed |
| (1.47) | $f_0 = \frac{c}{2\pi}\sqrt{\frac{1.85a}{V}}$ | Neckless Helmholtz resonator | $a$ hole radius |
| (1.51) | $f_0 = \frac{1}{2\pi\sqrt{LC}}$ | RLC circuit frequency (small damping) | $L$ inductance, $C$ capacitance |
| (1.55) | $F_y \cong -2Ky\left(1 - \frac{a_0}{a}\right) - \frac{Ka_0}{a^3}y^3$ | Transverse force of two stretched springs | $a_0$ relaxed length, $a$ stretched length |
| (1.60) | $\tilde{x} = \frac{\tilde{F}/m}{\omega_0^2 - \omega^2 + j2\alpha\omega}$ | Steady-state forced displacement | $\tilde{F} = Fe^{j\omega t}$ |
| (1.62) | $\tilde{Z} = R + j(\omega m - K/\omega)$ | Mechanical impedance | $X_m = \omega m - K/\omega$ reactance |
| (1.64) | $x_0 = F/2\alpha m\omega_0 = Qx_s$ | Amplitude gain at resonance | $x_s = F/K$ static displacement |
| (1.65) | $\phi_x - \phi_F = \tan^{-1}\frac{2\alpha\omega}{\omega^2 - \omega_0^2}$ | Phase of displacement relative to force | see Open questions for the branch |
| (1.66) | $x = Ae^{-\alpha t}\cos(\omega_d t + \phi) + \frac{F}{\omega Z}\sin(\omega t + \theta)$ | Transient plus steady state after switch-on | $A$, $\phi$ from initial state |
| (1.70) | $f_2 = \frac{1}{2\pi}\sqrt{\frac{2K_A(1 - a_0/a) + 2K_B}{m}}$ | Frequency of the $y$ mode of the 2-D oscillator ($f_1$ is the $x$ mode) | $K_A$, $K_B$ spring pairs |
| (1.74) | $\begin{vmatrix}\omega^2 - 2\omega_0^2 & \omega_0^2 \\ \omega_0^2 & \omega^2 - 2\omega_0^2\end{vmatrix} = 0$ | Gives $\omega = \omega_0$ and $\sqrt{3}\omega_0$ | two masses, three springs |
| (1.80) | $A^2 = \frac{4m}{3b}\left(\omega^2 - \frac{K}{m} - \frac{F_0}{mA}\right)$ | Duffing amplitude-frequency curve | $b$ cubic stiffness, $F_0$ drive |
| (1.81) | $m_i\ddot{\psi}_i + R\dot{\psi}_i + K^0\psi_i = f(t) + \sum F_{ij}(\psi_j)$ | Normal modes with nonlinear coupling | $\psi_i$ normal coordinate |

## Concepts

| Term | Definition |
|---|---|
| Simple harmonic motion | Sinusoidal motion of a mass whose restoring force is proportional to its displacement. |
| Natural angular frequency $\omega_0$ | The angular frequency of free motion without loss: $\sqrt{K/m}$. |
| Period $T$ | The time for one cycle: $1/f$. |
| Initial phase $\phi$ | The angle of the motion at $t = 0$. |
| Complex amplitude $\tilde{A}$ | One complex number that holds the amplitude and the initial phase. |
| Phasor | A vector in the complex plane that turns at the angular frequency. Its real part is the physical value. |
| Linear system | A system where the response to a sum of inputs is the sum of the responses. |
| Superposition | Adding solutions of a linear equation to make a new solution. |
| Beats | A slow rise and fall of amplitude when two close frequencies add. |
| Mechanical resistance $R$ | The ratio of a viscous damping force to velocity. |
| Damping constant $\alpha$ | $R/2m$. It sets the rate of the exponential decay. |
| Damped frequency $\omega_d$ | The angular frequency of free damped motion. It is lower than $\omega_0$. |
| Decay time $\tau$ | The time for the amplitude to fall to $1/e$ (37 %). |
| Critical damping | The smallest damping that stops oscillation: $\alpha = \omega_0$. |
| Overdamped | Damping above critical. The mass returns to rest without oscillation. |
| Quality factor $Q$ | $\omega_0/2\alpha$. High $Q$ means slow decay and a sharp resonance. |
| Helmholtz resonator | A cavity with a neck. The neck air is the mass and the cavity air is the spring. |
| End correction | Extra effective length of air that moves with the air at an open end. |
| Degree of freedom | One independent coordinate that the system can move along. |
| Steady state | The motion that remains after the transient decays. It is at the drive frequency. |
| Transient | The free motion at the natural frequency that a sudden change starts. |
| Mechanical impedance $\tilde{Z}$ | Complex force divided by complex velocity. |
| Reactance $X_m$ | The imaginary part of the impedance: $\omega m - K/\omega$. |
| Mobility $\tilde{Y}$ | Complex velocity divided by complex force. Also called mechanical admittance. |
| Static displacement $x_s$ | The displacement that a constant force $F$ makes: $F/K$. |
| Stiffness / resistance / mass controlled | The element that sets the response below, at and above resonance. |
| Nyquist plot | Imaginary part against real part of a response, with frequency as the parameter. |
| Normal mode | A motion pattern where all parts move at one frequency with fixed amplitude ratios. |
| Normal coordinate | A coordinate that follows one normal mode only. |
| Lissajous figure | The curve of one sinusoid against another on an X-Y display. |
| Nonlinear system | A system where doubling the force does not double the response. |
| Hardening spring | Stiffness increases with displacement ($b > 0$). Frequency increases with amplitude. |
| Softening spring | Stiffness decreases with displacement ($b < 0$). Frequency decreases with amplitude. |
| Duffing's method | Successive approximation for a cubic stiffness term, starting from a sinusoid. |
| Jump / hysteresis | A sudden change of amplitude that occurs at different frequencies for upward and downward sweeps. |
| Impedance analogy | Force maps to voltage and velocity to current; mass to $L$, stiffness to $1/C$. |
| Antiresonance | A frequency where the drive-point velocity is a minimum and the impedance is a maximum. |

## Figures

| Fig. | Shows | Can we compute it? |
|---|---|---|
| 1.1 | Mass on a spring fixed to a wall (p. 4) | no: schematic drawing |
| 1.2 | Displacement, velocity and acceleration against phase (p. 5) | yes: Eqs. (1.3), (1.5), (1.6) |
| 1.3 | Phasors of displacement, velocity and acceleration (p. 6) | yes: Eqs. (1.10)-(1.12) |
| 1.4 | Two phasors at one frequency added head to tail (p. 7) | yes: Eqs. (1.13)-(1.15) |
| 1.5 | Beat waveform with its envelope (p. 9) | yes: real part of Eq. (1.20), envelope Eq. (1.24) |
| 1.6 | Free decay for $\alpha/\omega_0$ = 0, 0.1, 0.5, 1.0 with $v_0 = 0$ (p. 11) | yes: Eqs. (1.38) and (1.40) |
| 1.7 | Piston in a cylinder, two Helmholtz resonators, pendulum (p. 12) | no: schematic drawing |
| 1.8 | RLC circuit (p. 14) | no: schematic drawing |
| 1.9 | Five mass and spring combinations with their frequencies (p. 15) | yes: series and parallel spring rules |
| 1.10 | Longitudinal and transverse motion of a mass between two springs (p. 15) | no: schematic drawing (frequencies from Eqs. (1.53), (1.56)) |
| 1.11 | Driven mass, spring and damper (p. 17) | no: schematic drawing |
| 1.12 | Amplitude $x/x_s$ and phase against $\omega/\omega_0$ for three damping values (p. 18) | yes: Eqs. (1.60) and (1.65); $Q$ values are not printed |
| 1.13 | Impedance, mobility and Nyquist plot against frequency (p. 19) | yes: Eq. (1.62) and its reciprocal |
| 1.14 | Impulse response with $Q = 10$, marks at 0.37$A$ and 0.14$A$ (p. 20) | yes: Eq. (1.36) |
| 1.15 | Response to a suddenly applied sinusoid, $f/f_0$ = 0.2 to 4.0, $Q = 10$ (p. 21) | yes: Eq. (1.66) with zero initial state, or time integration of Eq. (1.57) |
| 1.16 | Mass with two perpendicular spring pairs (p. 22) | no: schematic drawing |
| 1.17 | The same oscillator rotated by $\theta$ (p. 23) | no: schematic drawing |
| 1.18 | Force and displacement against time, and as an X-Y ellipse (p. 24) | yes: two sinusoids with a phase offset, Eq. (1.71) |
| 1.19 | Lissajous figures for five $m:n$ ratios (p. 24) | yes: $\cos\omega_2 t$ against $\cos\omega_1 t$ (phase offset not given) |
| 1.20 | Two masses and three springs, in a line and in a plane (p. 25) | no: schematic drawing (modes from Eq. (1.74)) |
| 1.21 | Amplitude against $\omega^2$ for a cubic spring, with the free curve dashed (p. 28) | yes: Eq. (1.80) |
| 1.22 | Damped response curves: softening, hardening, and jumps (p. 28) | yes: harmonic balance with damping, or a slow frequency sweep in time |
| A1.1 | Mechanical oscillator and two equivalent circuits (p. 30) | no: schematic drawing |
| A1.2 | Mechanical systems and their equivalent circuits (p. 31) | no: schematic drawing |
| A1.3 | Velocity against frequency at the drive point and at the mass (p. 31) | yes: mobility of the parallel circuit in Fig. A1.2(b) |

## Data worth encoding

- Ratio of specific heats for air: $\gamma = 1.4$ (p. 13).
- Flanged end correction: $8/(3\pi) \cong 0.85$ times the radius (p. 13).
- Neckless Helmholtz resonator: effective length $16a/(3\pi)$, mass $5.33\rho a^3$, constant $1.85 = 3\pi^2/16$ (Eqs. (1.46), (1.47)).
- Spring combinations (Fig. 1.9): $2\pi f_0$ = $\sqrt{K/2m}$, $\sqrt{2K/m}$, $\sqrt{K/2m}$, $\sqrt{K/4m}$, $\sqrt{K/m}$ for (a)-(e). The springs have no mass.
- Series and parallel springs: $K_p = K_1 + K_2$, $K_s = K_1K_2/(K_1 + K_2)$ (p. 15).
- Fig. 1.6 parameter set: $\alpha/\omega_0$ = 0, 0.1, 0.5, 1.0; $v_0 = 0$.
- Fig. 1.14 test values: $Q = 10$; 37 % of the amplitude after $\tau$ ($Q/\pi \approx 3.2$ cycles); about 14 % after six cycles.
- Fig. 1.15 parameter set: $Q = 10$; $f/f_0$ = 0.2, 0.8, 1.0, 1.2, 2.0, 4.0 (source: Fletcher, 1982).
- Fig. 1.12 curves: peak heights read from the figure are about 6, 3.5 and 2.1. This gives $Q \approx 6$, 3.5 and 2 (estimate, not printed).
- Fig. 1.12 crossing rule: $\lvert x \rvert < x_s$ for $\omega > \omega_0\sqrt{2 - 1/Q^2}$ (p. 18).
- Fig. 1.19 ratios $(m, n)$: (1, 2), (1, 1), (3, 2), (2, 1), (3, 1).
- Two masses and three equal springs: mode frequency ratio $\sqrt{3} \approx 1.732$ (Eq. (1.74)).
- Fig. A1.3: the drive-point velocity is a minimum at $f_0$ and equals the mass velocity at $\sqrt{2}f_0$ (computed from the circuit with $R = 0$).
- The chapter has no tables of measured data.

## Experiments and playgrounds

Many systems in this chapter vibrate below 20 Hz (pendulum, air-table masses).
Each playground needs a time-scale control that moves the motion into the audible range.
The "hears" column assumes that control.

| Idea | Learner changes | Learner sees | Learner hears | Engine part | Check |
|---|---|---|---|---|---|
| Mass-spring lab | $m$, $K$, $x_0$, $v_0$ | $x$, $v$, $a$ traces; turning phasor; energy bars that trade places | A pure tone at $f_0$; pitch rises with $K$ and falls with $m$ | `osc::Sdof` ($R = 0$) | Eqs. (1.8), (1.31); Fig. 1.2, Fig. 1.3 |
| Phasor adder | Amplitude and phase of 2 to 8 parts at one frequency | Head-to-tail chain and resultant phasor | Loudness change; silence when the parts cancel | `synth::PartialBank` | Eqs. (1.17), (1.18); Fig. 1.4 |
| Beats versus AM | $f_1$, $\Delta f$, $A_1$, $A_2$; toggle to amplitude modulation | Waveform, envelope, spectrum with two lines (beats) or three lines (AM) | Beats at $\Delta f$; the AM version sounds different | `synth::PartialBank` | Eqs. (1.24), (1.26); Fig. 1.5 |
| Damping lab | $R$ (or $Q$), $x_0$, $v_0$ | Decay curves; roots $\gamma$ in the complex plane; regime label | A plucked ping that gets shorter; a dull thud at critical damping | `osc::Sdof`, `osc::Resonator` | Eqs. (1.34), (1.38)-(1.40); Fig. 1.6, Fig. 1.14 |
| Bottle resonator | Cavity volume $V$, neck length $L$, neck area $S$; neckless hole radius $a$ | $f_0$ readout; mass and spring parts of the air | Noise through the resonator (blowing) or a tap response | `lumped::helmholtz` + `osc::Resonator` | Eqs. (1.45), (1.47) |
| Resonance curve | Drive frequency (sweep), $Q$ | $\lvert x \rvert/x_s$ and phase against $\omega/\omega_0$; impedance; Nyquist circle | A driven tone that gets loud near $f_0$ | `analysis::FreqResponse`, `osc::Sdof` | Eqs. (1.60)-(1.65); Fig. 1.12, Fig. 1.13 |
| Attack transient | $f/f_0$, $Q$, switch-on time | Waveform during the attack with beats | Beats at $\lvert f - f_0 \rvert$ during the attack; a smooth swell at $f = f_0$ | `osc::Sdof` with gated sinusoidal force | Eq. (1.66); Fig. 1.15 |
| Stretched springs | Stretch ratio $a/a_0$, amplitude, direction (longitudinal or transverse) | $f_l$ and $f_t$; transverse waveform; spectrum | Transverse pitch drops near $a = a_0$; odd harmonics appear | `osc::Planar2d` (one spring pair) | Eqs. (1.53)-(1.56) |
| Air-table oscillator | $K_A$, $K_B$, $a_0/a$, $b_0/b$, launch angle, rotation $\theta$ | Orbit that changes slowly from line to ellipse | Stereo: $x$ left, $y$ right; beating between the two mode tones | `osc::Planar2d` | Eqs. (1.68)-(1.70); Fig. 1.16, Fig. 1.17 |
| Lissajous scope | $m:n$ ratio, phase, small detuning | Lissajous figure; phase from $B/A$ | The musical interval $m:n$ (for example, 3:2 is a fifth) | `synth::PartialBank` (X-Y view in the web layer) | Eq. (1.71); Fig. 1.18, Fig. 1.19 |
| Two-mass modes | Initial displacements of both masses; spring constants | Motion split into $\psi_1$ and $\psi_2$; mode shapes | One tone for a pure mode; two tones (ratio 1.732) for a mixed start | `osc::Mdof` | Eqs. (1.72)-(1.75); Fig. 1.20 |
| Duffing jump | Sign and size of $b$, $F_0$, $R$, sweep direction | Response curve with jumps and hysteresis; spectrum with a third harmonic | Pitch bends with amplitude; a sudden jump in loudness | `osc::Duffing`, `analysis::HarmonicBalance` | Eqs. (1.79), (1.80); Fig. 1.21, Fig. 1.22 |
| Mechanical-electrical twin | One slider set shared by a mass-spring model and an RLC circuit; series or parallel drive | Same curves for both; antiresonance for the parallel case | The same tone from both models | `analysis::Analog` | Eqs. (A1.7a), (A1.7b), (A1.8); Fig. A1.3 |

## Engine parts this chapter needs

Shared rules for all parts:
- Write one Rust core with `f64` state. Expose it through plain C-ABI exports for the AudioWorklet and through PyO3 for the Python wheel (ADR 0002).
- Give each model two calls: `process(block)` for real-time audio (no allocation) and `simulate(params, t) -> arrays` for notebooks and tests.
- Compare every model with a closed-form equation from this chapter in unit tests.

| Part | Inputs | Outputs | Numerical method | Validation target |
|---|---|---|---|---|
| `osc::Sdof` (mass, spring, damper) | $m$, $K$, $R$ (or $f_0$, $Q$); $x_0$, $v_0$; force $f(t)$ | $x$, $v$, $a$, $E_p$, $E_k$ per sample | Exact discrete state transition of the 2x2 linear system per step (valid for all damping regimes); input held over each step | Eq. (1.38) to round-off; Eq. (1.40) at $\alpha = \omega_0$; Eq. (1.39); Eq. (1.31) energy constant at $R = 0$; Eq. (1.41) loss rate; Fig. 1.6, Fig. 1.14 |
| `osc::Resonator` (audio modal filter) | $f_0$, $Q$, gain, sample rate | Filtered audio | Two-pole recursion from the impulse-invariant map of Eq. (1.36) | Impulse response equals Eq. (1.36) with $\alpha = \omega_0/2Q$; magnitude shape of Eq. (1.61) for $f_0 \ll f_s/2$ |
| `analysis::FreqResponse` | $m$, $K$, $R$, frequency grid | Complex $\tilde{x}$, $\tilde{v}$, $\tilde{Z}$, $\tilde{Y}$; magnitude and phase | Closed-form complex evaluation; phase with `atan2` | Eqs. (1.60)-(1.65); peak $\approx Qx_s$ (Eq. (1.64)); crossing at $\omega_0\sqrt{2 - 1/Q^2}$; mobility circle of diameter $1/R$ (Fig. 1.13c) |
| `synth::PartialBank` | List of (amplitude, frequency, phase); optional AM | Audio; resultant phasor | Phase accumulators in `f64`, wrapped each sample | Eqs. (1.17), (1.18), (1.24); envelope limits $A_1 + A_2$ and $\lvert A_1 - A_2 \rvert$; Fig. 1.5 |
| `lumped` presets | Geometry and material values ($S$, $L$, $V$, $a$, $\rho$, $c$, $\gamma$, $p_a$, $l$, $g$; circuit $L$, $C$) | Equivalent $m$, $K$, $R$, $f_0$ | Pure formulas | Eqs. (1.43)-(1.48), (1.51); Fig. 1.9 values; constant 1.85 in Eq. (1.47) |
| `osc::Planar2d` (mass on spring pairs) | $m$, $K_A$, $K_B$, $a$, $a_0$, $b$, $b_0$, rotation $\theta$, initial state | $x(t)$, $y(t)$, energy | Störmer-Verlet with force $= -\nabla E_p$ from the exact geometry of Eq. (1.67); oversampling for audio | Small-amplitude frequencies Eqs. (1.53), (1.56), (1.69), (1.70); series of Eq. (1.67) equals Eq. (1.68) (checked with SymPy); energy drift bound |
| `osc::Mdof` (chain of masses) | Mass list, spring list, damping, initial state, forces | Mode frequencies, mode shapes, $x_i(t)$ | Symmetric generalized eigenproblem; time response as a sum of `Sdof` modes | Eq. (1.74): $\omega_0$ and $\sqrt{3}\omega_0$; Eq. (1.75): $A_1 = \pm A_2$; Fig. 1.20(a) |
| `osc::Duffing` | $m$, $K$, $b$, $R$, drive $F_0$, $\omega$ (or sweep) | $x(t)$, spectrum, envelope | RK4 or Verlet with 4x to 8x oversampling; slow sweep up and down | Third-harmonic ratio of Eq. (1.79) for small $b$; steady amplitude on the curve of Eq. (1.80); jumps of Fig. 1.22 |
| `analysis::HarmonicBalance` | Same as `Duffing` | All real amplitude branches against $\omega$, with a stability flag | Solve the cubic in $A$ from Eq. (1.80) (damping term added) for each $\omega$ | Eq. (1.80); free curve at $F_0 = 0$; Fig. 1.21 shape |
| `analysis::Analog` | Mechanical network (series or parallel) or RLC values | Equivalent circuit values; drive-point and mass mobility | Map $m \to L$, $1/K \to C$, $R \to R$; complex network algebra | Eqs. (A1.7a), (A1.7b), (A1.8); Fig. A1.3: minimum at $f_0$, crossing at $\sqrt{2}f_0$ |

## Links to other chapters

- Chapter 2, Section 2.1 (Linear Array of Oscillators): the two-mass chain grows into many masses and then a string. Normal modes become standing waves.
- Chapter 2, Sections 2.11 (Driven String: Impedance) and 2.13 (Damping): impedance and $Q$ return for strings.
- Chapter 3, Section 3.2 (Square Membranes: Degeneracy): equal mode frequencies, like the 2-D oscillator with equal spring pairs.
- Chapter 4 (Coupled Vibrating Systems): normal modes, weak and strong coupling, forced two-mass systems, coupled circuits and modal analysis extend Sections 1.7, 1.11 and A.2.
- Chapter 5 (Nonlinear Systems): a general method replaces Duffing's method. Self-excited oscillators and mode locking extend Eq. (1.81).
- Chapter 6, Section 6.5 (Acoustic Components at Low Frequencies): the Helmholtz resonator in detail (the text points there on p. 13).
- Chapter 8, Section 8.3 (Finite Cylindrical Pipes): the end correction (the text points there on p. 13).
- Chapter 9, Section 9.5 (Coupling of the Top Plate to the Air Cavity): the guitar body as a Helmholtz resonator coupled to a plate oscillator.
- Chapter 10, Sections 10.4 (Motion of Bowed Strings) and 10.9 (The Wolf Tone): friction force that depends on velocity; coupled modes and beats.
- Chapter 12, Section 12.6 (Sound Decay): coupled unison strings give beats and two decay rates.
- Chapter 13 (Sound Generation by Reed and Lip Vibrations): reed flow that depends on the pressure difference (p. 28).
- Chapter 18, Section 18.3 (Piston Approximation for Air Loading): enclosed air acts as a spring, as in Section 1.6.1.
- Chapter 19, Section 19.4 (Resonators): tube resonators under marimba bars.
- Chapter 20, Sections 20.6 and 20.9: nonlinear mode coupling and pitch glide in tam-tams and gongs.
- Chapter 21, Section 21.5 (Sound Decay and Warble): beats between close mode pairs in bells.

## Open questions

1. Eq. (1.65) uses $\tan^{-1}$. The engine must use $-\mathrm{atan2}(2\alpha\omega, \omega_0^2 - \omega^2)$ to get the full range 0 to $-180°$. Fig. 1.12(b) shows negative angles; the text on p. 19 gives positive angles.
2. Eq. (1.63) does not define $\phi$. From the algebra, $\phi = -\arg\tilde{Z}$. Check this before use.
3. The text before Eq. (1.64) (p. 17) says $\omega = \omega_d$. The result $Qx_s$ is exact at $\omega = \omega_0$, as p. 18 says. The page image shows $\omega_d$, so this is a print error.
4. Print errors in equations (kept as printed in `chapter.md`):
   - a stray period inside the bracket of Eq. (1.19);
   - $\Delta\omega_1$ in Eqs. (1.26) and (1.27), where $\Delta\omega$ is meant;
   - no tilde on the last $D^*$ in the expansion of Eq. (A1.5) (p. 29);
   - $K^\circ$ in Eq. (1.81), which the text writes as $K^0$; $R$ in Eq. (1.81) has no subscript $i$.
5. Print errors in the text:
   - p. 22 gives $F_y$ with $K_B$ twice; Eq. (1.69) implies $2K_B y + 2K_A y(1 - a_0/a)$.
   - p. 22 points to Fig. 1.11 for the spring pair; Fig. 1.10 fits.
   - p. 26 writes $\omega_0 (= K/m)$ without the root.
   - p. 26 points to Section 1.6.4; Section 1.6.6 fits. p. 15 points to Section 1.12; Section 1.11 fits.
   - p. 19 points to Fig. 1.12(c); Fig. 1.13(c) fits. p. 30 names Eq. (A1.5) twice; the first is Eq. (A1.1).
6. The appendix (p. 29) prints tags (1.2) and (1.3) for the forms that are Eqs. (1.3) and (1.4) in Section 1.1. Thus `equations.json` has two entries each for tags 1.2 and 1.3.
7. Fig. 1.12 is a sketch. All curves reach zero at $\omega/\omega_0 = 2.5$, but Eq. (1.60) gives about 0.19 there for $Q = 6$. Validate peak height and position, not pixels.
8. Fig. 1.14 marks 14 % after six cycles. Eq. (1.36) gives $e^{-6\pi/10} \approx 0.15$. Use a tolerance of 0.01.
9. Fig. 1.19 does not give the phase between the two signals. The playground must expose the phase, and the test must fit it.
10. Eq. (1.80) has no damping, but Fig. 1.22 includes damping. `HarmonicBalance` needs a damped extension. Chapter 5 may give it; confirm.
11. Eq. (1.56) is the limit $a \gg a_0$. For a general stretch, Eq. (1.55) gives $f_t = \frac{1}{2\pi}\sqrt{2K(1 - a_0/a)/m}$. Use the general form in the engine.
12. Audio mapping: decide one time-scale rule for slow systems, so that pitch and visual motion stay consistent.
