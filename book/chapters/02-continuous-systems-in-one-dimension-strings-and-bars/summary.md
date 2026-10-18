---
chapter: 2
title: "Continuous Systems in One Dimension: Strings and Bars"
---
# Chapter 2 summary: Continuous Systems in One Dimension: Strings and Bars

## Overview

This chapter changes the few masses and springs of Chapter 1 into a continuous string and a continuous bar.
A chain of $N$ masses has $N$ transverse modes. When $N$ becomes large, the chain acts as a string.
The string obeys the one-dimensional wave equation. Its motion is two waves that travel in opposite directions, or a sum of standing modes with harmonic frequencies.
The pluck point, the hammer and the bow set the mode amplitudes. A driven end, a moving support and three loss mechanisms change the modes and their decay.
A bar has longitudinal, bending and torsional waves. Bending waves obey a fourth-order equation, so they are dispersive and the bar modes are not harmonic.
A small bending stiffness makes the overtones of a real string sharp. This inharmonicity is important for piano tuning.
The guitar, violin, harpsichord, piano and mallet chapters use these models.

## Sections

### 2.1. Linear Array of Oscillators (p. 33)
- Three masses that move in a plane have six normal modes: three transverse and three longitudinal (Fig. 2.1).
- Each added mass adds one transverse mode and one longitudinal mode. A chain of $N$ masses has $N$ transverse modes (Fig. 2.2).
- When $N$ increases, the mode shapes become the sine shapes of a continuous string.

### 2.2. Transverse Wave Equation for a String (p. 35)
- The net force on a short segment is the difference of the $y$ components of the tension at its two ends, Eqs. (2.1) and (2.2) (Fig. 2.3).
- For a small slope, Newton's second law gives the wave equation with $c^2 = T/\mu$, Eq. (2.4).

### 2.3. General Solution of the Wave Equation: Traveling Waves (p. 36)
- d'Alembert's solution adds a wave $f_1(ct - x)$ that moves to the right and a wave $f_2(ct + x)$ that moves to the left, Eq. (2.5).
- The two functions can have any shape. Together they can match any initial displacement and any initial velocity.

### 2.4. Reflection at Fixed and Free Ends (p. 36)
- At a fixed end, $f_1 = -f_2$. A pulse comes back inverted, Eq. (2.7).
- At a free end (a massless ring on a smooth rod), the slope is zero. A pulse comes back with the same sign, Eq. (2.8b) (Fig. 2.4).
- An image pulse behind the end explains both cases. Real supports, such as a bridge, are almost fixed but move a little.

### 2.5. Simple Harmonic Solutions to the Wave Equation (p. 37)
- Sinusoidal traveling waves use the wave number $k = \omega/c = 2\pi/\lambda$, Eq. (2.9).
- The complex form is $\tilde{A}e^{j(\omega t - kx)} + \tilde{B}e^{j(\omega t + kx)}$, Eq. (2.10).

### 2.6. Standing Waves (p. 38)
- Two fixed ends give standing waves: $\sin kx$ times a sinusoid in time, Eq. (2.12).
- The condition $\sin kL = 0$ gives harmonic mode frequencies $f_n = nc/2L$, Eq. (2.13).
- The general motion is a sum of modes with amplitudes $C_n$ and phases $\phi_n$, Eqs. (2.14) and (2.15).

### 2.7. Energy of a Vibrating String (p. 39)
- Each mode stores the energy $E_n = \omega_n^2\mu L C_n^2/4$, Eq. (2.16).
- The total energy is the sum of the mode energies.

### 2.8. Plucked String: Time and Frequency Analyses (p. 39)
- A pluck at the center excites only the odd modes. Their amplitudes fall as $1/n^2$ and their signs alternate (Fig. 2.5).
- In time, the pluck becomes two pulses that move in opposite directions (Fig. 2.6).
- A pluck at $1/m$ of the length removes every $m$th harmonic. For $m = 5$, harmonics 5, 10 and 15 are missing (Fig. 2.7).
- Fourier integrals of the initial velocity and the initial displacement give the mode amplitudes, Eqs. (2.17) and (2.18). Eq. (2.20) is the result for the 1/5 pluck.
- Two corners move around a parallelogram. The force on the support is a rectangular wave (Fig. 2.8).

### 2.9. Struck String (p. 42)
- A strike gives an initial velocity and no initial displacement.
- At the contact point, a hard narrow hammer of mass $M$ slows down exponentially with $\tau = Mc/2T$, Eqs. (2.21)-(2.23) (Fig. 2.9).
- For a very light hammer, the mode energies do not fall with frequency, but they are zero at multiples of $1/\beta$. Here $\beta$ is the strike point as a fraction of $L$ (Fig. 2.10a).
- For a heavier hammer, the envelope falls by 6 dB per octave above mode $n_m = 0.73M_s/M$ (Fig. 2.10b).

### 2.10. Bowed String (p. 45)
- Helmholtz found that a bowed string has two straight parts and one sharp corner. The corner goes around a curved envelope once in each period.
- At each point, the displacement is a triangle wave and the velocity has two values (Fig. 2.11).
- The bow pulls the string (stick) until the corner arrives. Then the string slips back until the bow catches it again (Fig. 2.12).
- The envelope is two parabolas. Its height increases with bow speed and when the bow is nearer to one end.

### 2.11. Driven String: Impedance (p. 47)
- A force $Fe^{j\omega t}$ at the end of an infinite string makes one outgoing wave, Eqs. (2.24)-(2.26) (Fig. 2.13).
- The input impedance of this string is real: the characteristic impedance $Z_0 = T/c = \sqrt{T\mu} = \mu c$, Eq. (2.28).
- A finite string with a fixed far end has the purely reactive impedance $-jZ_0\cot kL$, Eq. (2.34). Its zeros are resonances and its poles are antiresonances.

### 2.12. Motion of the End Supports (p. 48)
- A support with a mass-like reactance raises the mode frequencies a little. A spring-like reactance lowers them. The real part takes energy away.
- For a mass $m$ at one end, the modes obey $\cot kL = (m/M)kL$ with $M = \mu L$, Eq. (2.38). A graph gives the roots (Fig. 2.14).
- The mode series becomes a little compressed. The lowest mode moves most.

### 2.13. Damping (p. 50)
- Three mechanisms remove energy: air viscosity, internal friction in the material, and energy flow into the supports.
- Air (2.13.1, p. 50): a thin string is a weak dipole radiator, but viscous drag acts on it, Eq. (2.39). The decay time is $\tau_1$, Eq. (2.40).
- Internal (2.13.2, p. 51): a complex Young's modulus $E_1 + iE_2$ gives $\tau_2 = E_1/(\pi f E_2)$, Eqs. (2.41) and (2.42).
- Supports (2.13.3, p. 51): a support with conductance $G$ gives $\tau_3 = 1/(8\mu L f^2 G)$, Eq. (2.44).
- The decay rates add, Eq. (2.45) (Fig. 2.15). For upper partials, $\tau$ varies as $1/\sqrt{f}$ (air), $1/f$ (internal) and $1/f^2$ (supports).

### 2.14. Longitudinal Vibrations of a String or Thin Bar (p. 53)
- Hooke's law on a bar segment gives a wave equation with the speed $c_L = \sqrt{E/\rho}$, Eqs. (2.46)-(2.48) (Fig. 2.16).
- This speed does not change with tension. A string and a thin bar of the same material have the same $c_L$.
- Two fixed ends or two free ends give $f_n = nc_L/2L$, Eq. (2.50). One fixed end and one free end give only odd $m$ in $f_m = mc_L/4L$, Eq. (2.51).

### 2.15. Bending Waves in a Bar (p. 54)
- Bending stretches one side of the neutral axis and compresses the other side (Fig. 2.17).
- The bending moment is $-ESK^2\,\partial^2 y/\partial x^2$, Eq. (2.55). $K$ is the radius of gyration of the cross section, Eq. (2.54) (Fig. 2.18).
- The shear force and Newton's law give a fourth-order equation, Eq. (2.56).
- The bending wave speed is $v = \sqrt{\omega K c_L}$ (p. 56). It increases with frequency, so the bar is dispersive.
- The solution has two oscillating parts and two exponential parts, Eqs. (2.57)-(2.59). Each end needs two boundary conditions.

### 2.16. Bars with Fixed and Free Ends (p. 57)
- Free end: $y'' = y''' = 0$. Hinged end: $y = y'' = 0$. Clamped end: $y = y' = 0$ (Fig. 2.19).
- Free-free: $\cosh(\omega L/v)\cos(\omega L/v) = 1$, Eq. (2.61), gives Eq. (2.63). The ratios are 1, 2.756, 5.404, 8.933 (Table 2.1).
- Clamped-free: $\cot(\omega L/2v) = \pm\tanh(\omega L/2v)$ gives Eq. (2.64). Fig. 2.20 shows the graphical roots.
- Hinged-hinged: the frequencies increase as $m^2$, Eq. (2.65).
- Fig. 2.21 shows the mode shapes and the relative frequencies for the three bars.

### 2.17. Vibrations of Thick Bars: Rotary Inertia and Shear Deformation (p. 60)
- The Euler-Bernoulli model is correct for a long, thin bar.
- In a thick bar, rotary inertia and shear deformation lower the frequencies, mostly of the higher modes. The Timoshenko model includes both effects.
- The section gives no equations.

### 2.18. Vibrations of a Stiff String (p. 61)
- Eq. (2.66) adds a bending term to the string equation.
- For small stiffness, Eq. (2.67) gives the mode frequencies with $\beta = (2K/L)\sqrt{ES/T}$. The term with $n^2$ makes the upper modes sharp.
- Piano tuners stretch the octaves for this reason. In a 108-cm upright piano, the 4th harmonic of C4 is about 4 cents sharp (Kent, 1982).
- On a bowed string, stiffness rounds the Helmholtz corner. This gives jitter and a flat pitch at high bow force.

### 2.19. Dispersion in Stiff and Loaded Strings: Cutoff Frequency (p. 61)
- An ideal string has $\omega = ck$. All frequencies travel at the same speed (Fig. 2.22a).
- For a stiff string, $\omega$ curves up with $k$, Eq. (2.68). The phase velocity and the group velocity are different, Eq. (2.69).
- A string with beads of mass $m$ at spacing $a$ has a sine-shaped dispersion curve, Eq. (2.70). It has the cutoff frequency $f_c = (1/\pi)\sqrt{T/ma}$, Eq. (2.71).
- At the cutoff, the group velocity is zero. The number of modes equals the number of beads.

### 2.20. Torsional Vibrations of a Bar (p. 63)
- Twist waves are not dispersive. Their speed is $c_T = \sqrt{GK_T/\rho I}$, Eq. (2.72). For a round rod, $c_T = \sqrt{G/\rho}$.
- Square and flat bars have a lower $c_T$ (Fig. 2.23). The shear modulus is $G = E/2(1 + \nu)$, Eq. (2.73).
- Torsional modes follow the longitudinal pattern: $nc_T/2L$ for two free ends.
- A bow also excites torsional waves. On violin strings, $c_T$ is 2 to 7.6 times the transverse speed.

## Key equations

| Eq. | Equation | Meaning | Symbols |
|---|---|---|---|
| (2.4) | $\frac{\partial^2 y}{\partial t^2} = c^2\frac{\partial^2 y}{\partial x^2}$ | Transverse wave equation of a string | $c = \sqrt{T/\mu}$; $T$ tension, $\mu$ mass per length |
| (2.5) | $y = f_1(ct - x) + f_2(ct + x)$ | Two traveling waves (d'Alembert) | $f_1$ moves right, $f_2$ moves left |
| (2.7), (2.8b) | $f_1(ct) = -f_2(ct)$; $f_1(ct) = f_2(ct)$ | Reflection at a fixed end; at a free end | end at $x = 0$ |
| (2.13) | $y_n = (A_n\sin\omega_n t + B_n\cos\omega_n t)\sin\frac{\omega_n x}{c}$ | Modes of a string with two fixed ends | $f_n = nc/2L$; $L$ length |
| (2.16) | $E_n = \frac{\omega_n^2\mu L}{4}C_n^2$ | Energy of one mode | $C_n = \sqrt{A_n^2 + B_n^2}$ |
| (2.17), (2.18) | $A_n = \frac{2}{\omega_n L}\int_0^L \dot{y}(x,0)\sin\frac{n\pi x}{L}dx$, $B_n = \frac{2}{L}\int_0^L y(x,0)\sin\frac{n\pi x}{L}dx$ | Mode amplitudes from the initial state | $y(x,0)$, $\dot{y}(x,0)$ initial shape and velocity |
| (2.20) | $B_n = \frac{25h}{2n^2\pi^2}\sin\frac{n\pi}{5}$ | Pluck at $L/5$ with height $h$ | zero for $n = 5, 10, 15$ |
| (2.22) | $v(t) = Ve^{-t/\tau}$, $\tau = Mc/2T$ | Contact velocity of a hard hammer on a long string | $M$ hammer mass, $V$ hammer speed |
| (2.28) | $Z_0 = T/c = \sqrt{T\mu} = \mu c$ | Characteristic impedance | |
| (2.34) | $\tilde{Z}_{\mathrm{in}} = -jZ_0\cot kL$ | Input impedance with a fixed far end | $k = \omega/c$ |
| (2.38) | $\cot kL = \frac{m}{M}kL$ | Mode condition with a mass at one end | $m$ end mass, $M = \mu L$ string mass |
| (2.40) | $\tau_1 = \frac{\rho}{2\pi\rho_a f}\frac{2M^2}{2\sqrt{2}M + 1}$ | Decay time from air viscosity | here $M = (r/2)\sqrt{2\pi f/\eta_a}$; $\rho$ wire density, $r$ radius |
| (2.42) | $\tau_2 = \frac{1}{\pi f}\frac{E_1}{E_2}$ | Decay time from internal friction | $E = E_1 + iE_2$ |
| (2.44) | $\tau_3 = (8\mu L f^2 G)^{-1}$ | Decay time from support loss | $G$ support conductance |
| (2.45) | $1/\tau = 1/\tau_1 + 1/\tau_2 + 1/\tau_3$ | Total decay time | |
| (2.48) | $\frac{\partial^2 w}{\partial t^2} = c_L^2\frac{\partial^2 w}{\partial x^2}$ | Longitudinal wave equation | $c_L = \sqrt{E/\rho}$; $w$ axial displacement |
| (2.50), (2.51) | $f_n = n\frac{c_L}{2L}$; $f_m = m\frac{c_L}{4L}$, $m$ odd | Longitudinal modes: same ends; fixed-free | |
| (2.56) | $\frac{\partial^2 y}{\partial t^2} = -\frac{EK^2}{\rho}\frac{\partial^4 y}{\partial x^4}$ | Bending wave equation (Euler-Bernoulli) | $K$ radius of gyration; phase speed $v = \sqrt{\omega K c_L}$ |
| (2.61) | $\cosh\frac{\omega L}{v}\cos\frac{\omega L}{v} = 1$ | Mode condition of a free-free bar | |
| (2.63), (2.64) | $f_n = \frac{\pi K}{8L^2}\sqrt{\frac{E}{\rho}}\,[3.011^2, 5^2, 7^2, \dots]$; $[1.194^2, 2.988^2, 5^2, \dots]$ | Free-free bar; clamped-free bar | |
| (2.65) | $f_m = \frac{\pi K}{2L^2}\sqrt{\frac{E}{\rho}}\,m^2$ | Hinged-hinged bar (factor corrected, see Open questions) | $m = 1, 2, 3, \dots$ |
| (2.66) | $\mu\frac{\partial^2 y}{\partial t^2} = T\frac{\partial^2 y}{\partial x^2} - ESK^2\frac{\partial^4 y}{\partial x^4}$ | Stiff string | $S$ cross-section area, $E$ Young's modulus |
| (2.67) | $f_n = nf_1^\circ\left[1 + \beta + \beta^2 + \frac{n^2\pi^2}{8}\beta^2\right]$ | Stiff-string mode frequencies | $\beta = (2K/L)\sqrt{ES/T}$; $f_1^\circ$ without stiffness |
| (2.70), (2.71) | $\omega = 2\sqrt{\frac{T}{ma}}\sin\frac{ka}{2}$; $f_c = \frac{1}{\pi}\sqrt{\frac{T}{ma}}$ | Bead-string dispersion and cutoff (argument corrected, see Open questions) | $m$ bead mass, $a$ spacing |
| (2.72), (2.73) | $c_T = \sqrt{\frac{GK_T}{\rho I}}$; $G = \frac{E}{2(1 + \nu)}$ | Torsional wave speed; shear modulus | $K_T$ torsion factor, $\rho I$ polar inertia per length, $\nu$ Poisson's ratio |

## Concepts

| Term | Definition |
|---|---|
| Continuous system | A system whose mass and stiffness spread along its length, not in separate parts. |
| Linear density $\mu$ | Mass per unit length of a string (kg/m). |
| Wave equation | A second-order equation in $x$ and $t$ whose solutions travel at one speed. |
| Traveling wave | A shape that moves along the string without a change of form. |
| d'Alembert solution | The sum of one wave that moves right and one wave that moves left. |
| Fixed end / free end | An end with $y = 0$ (pulse inverts) / an end with zero slope (pulse keeps its sign). |
| Wave number $k$ | $2\pi$ divided by the wavelength; $\omega/c$ for a nondispersive wave. |
| Standing wave | A fixed shape that oscillates in time. Two equal waves in opposite directions make it. |
| Harmonic series | Mode frequencies that are integer multiples of the lowest frequency. |
| Frequency analysis | Finding the mode amplitudes of a motion (Fourier analysis). |
| Time analysis | Following the shape of the string in time as traveling pulses. |
| Helmholtz motion | Bowed-string motion with one sharp corner that goes around a parabolic envelope. |
| Stick-slip | The bow holds the string for part of the period, and the string slips back for the rest. |
| Characteristic impedance $Z_0$ | Force divided by velocity for a single traveling wave: $\sqrt{T\mu}$. |
| Input impedance | Force divided by velocity at the driven point of a finite system. |
| Conductance $G$ | The real part of the admittance (velocity divided by force) of a support. |
| Complex Young's modulus | $E_1 + iE_2$. The imaginary part describes internal loss (relaxation). |
| Longitudinal wave | A wave with motion along the axis of the bar or string. |
| Bending (flexural) wave | A transverse wave in a bar that the bending stiffness drives. |
| Neutral axis | The line in a bent bar that does not change length. |
| Radius of gyration $K$ | $\sqrt{(1/S)\int z^2\,dS}$. It measures how far the cross-section area is from the neutral axis. |
| Bending moment / shear force | The torque and the transverse force that act across a cut through a bent bar. |
| Dispersion | A wave speed that changes with frequency. A pulse then changes shape as it travels. |
| Euler-Bernoulli bar | The thin-bar model with bending stiffness only. |
| Timoshenko bar | The thick-bar model that adds rotary inertia and shear deformation. |
| Inharmonicity | Overtone frequencies that are not integer multiples of the fundamental. |
| Stretched octave | Tuning octaves a little wider than 2:1 to match sharp string overtones. |
| Cent | 1/1200 of an octave. |
| Phase velocity $v_\phi$ | $\omega/k$: the speed of one crest. |
| Group velocity $v_g$ | $d\omega/dk$: the speed of the envelope of a wave packet. |
| Loaded string | A light string with equal beads at equal spacing. |
| Cutoff frequency $f_c$ | The highest frequency that can travel on a loaded string. |
| Torsional wave | A twist wave in a bar or string. |
| Shear modulus $G$ | The ratio of shear stress to shear strain (in Section 2.20; $G$ is also support conductance in 2.13.3). |
| Poisson's ratio $\nu$ | The ratio of side contraction to axial extension. |

## Figures

| Fig. | Shows | Can we compute it? |
|---|---|---|
| 2.1 | The six normal modes of three masses in a plane (p. 34) | yes: `osc::Mdof` with transverse and longitudinal springs |
| 2.2 | Transverse mode shapes for 1 to 24 masses (p. 34) | yes: `osc::Mdof` chain; shapes $\sin(n\pi j/(N+1))$ |
| 2.3 | String segment with the tension at both ends (p. 35) | no: schematic drawing |
| 2.4 | Pulse reflection at a fixed end and at a free end, with image pulses (p. 37) | yes: Eq. (2.5) with Eqs. (2.7), (2.8b) |
| 2.5 | Center pluck as a sum of odd modes; amplitudes 1, 1/9, 1/25, 1/49 (p. 39) | yes: Eq. (2.18) for a triangle shape |
| 2.6 | Center-plucked string at seven times in half a period (p. 40) | yes: Eq. (2.5) or mode sum Eq. (2.14) |
| 2.7 | Log spectrum of a pluck at $L/5$ (p. 41) | yes: $20\log_{10}\lvert B_n\rvert$ from Eq. (2.20) |
| 2.8 | Pluck at $L/5$ through half a period; support force against time (p. 41) | yes: traveling waves; force $= -T\,\partial y/\partial x$ at the end |
| 2.9 | Long string after a strike by a hard narrow hammer (p. 44) | yes: Eqs. (2.22), (2.23) with the delay $\lvert x - x_0\rvert/c$ |
| 2.10 | Mode energy envelopes for a strike at fraction $\beta$: light and heavier hammer (p. 44) | (a) yes: energy $\propto \sin^2(n\pi\beta)$; (b) yes with a hammer simulation (Hall, 1986 model) |
| 2.11 | Displacement and velocity of a bowed string at $L/4$, $L/2$, $3L/4$ (p. 45) | yes: ideal Helmholtz motion |
| 2.12 | Helmholtz corner path; bow and string displacement at the contact point (p. 46) | yes: ideal Helmholtz motion |
| 2.13 | Forces on the driven end ring (p. 47) | no: schematic drawing |
| 2.14 | Graphical roots of $\cot kL = (m/M)kL$ for $m/M$ = 1 and 2 (p. 49) | yes: Eq. (2.38) with a root finder |
| 2.15 | Decay times $\tau_1$, $\tau_2$, $\tau_3$ against $\ln f_1$ (p. 52) | partly: Eqs. (2.40), (2.42), (2.44), (2.45) with $L \propto 1/f_1$; the figure has no scales |
| 2.16 | Axial forces and displacements on a bar segment (p. 53) | no: schematic drawing |
| 2.17 | Bending strain; bending moments and shear forces (p. 54) | no: schematic drawing |
| 2.18 | Radius of gyration for a bar, a rod and a tube (p. 55) | yes: Eq. (2.54) |
| 2.19 | Boundary conditions for free, supported and clamped ends (p. 57) | no: table of conditions |
| 2.20 | $\tan$, $\cot$ and $\pm\tanh$ of $\omega L/2v$ with the roots (p. 59) | yes: plot of the functions; roots of Eq. (2.62) |
| 2.21 | Bending mode shapes and relative frequencies: free-free, clamped-free, hinged-hinged (p. 60) | yes: Euler-Bernoulli roots and shapes |
| 2.22 | $\omega$ against $k$: ideal, stiff and loaded string (p. 62) | yes: Eqs. (2.68), (2.70) |
| 2.23 | Torsional speed for round, square and flat bars (p. 63) | yes: Saint-Venant torsion constants (not in this chapter) |

## Data worth encoding

- Pluck at $L/5$ (p. 42): $B_1 = 0.7444h$, $B_2 = 0.3011h$, $B_3 = 0.1338h$, $B_4 = 0.0465h$, $B_5 = 0$, $B_6 = -0.0207h$.
- Pluck at $L/5$, total energy check (computed here): $\sum E_n = 25Th^2/8L$, equal to the initial strain energy $\frac{T}{2}\int (\partial y/\partial x)^2 dx$.
- Center pluck (Fig. 2.5): relative amplitudes 1, 0, 1/9, 0, 1/25, 0, 1/49; signs +, -, +, -.
- Hammer (p. 43): $\tau = Mc/2T$; final contact displacement $VMc/2T$.
- Hammer spectra (p. 44): knee at $n_m = 0.73M_s/M$; Fig. 2.10(b) uses $M = 0.4\beta M_s$ (Hall, 1986).
- Air (p. 50): $\rho_a \cong 1.2\ \mathrm{kg/m^3}$; $\eta_a \cong 1.5 \times 10^{-5}\ \mathrm{m^2/s}$; $M$ = 0.3 to 1.0 for harpsichord strings.
- Air-damping limits (computed here from Eq. (2.40)): $\tau_1 \to \rho r^2/(2\rho_a\eta_a)$ at low frequency; $\tau_1 \propto \rho r/\sqrt{f}$ at high frequency.
- Internal loss (p. 51): $E_2/E_1$ below $10^{-4}$ in hard crystals, larger in metals, up to $10^{-1}$ in some polymers.
- Table 2.1, free-free bar: $f_1 = 3.5607(K/L^2)\sqrt{E/\rho}$; ratios 2.756, 5.404, 8.933; wavelengths $1.330L$, $0.800L$, $0.572L$, $0.445L$; nodes (1-m bar) 0.224, 0.776 / 0.132, 0.500, 0.868 / 0.094, 0.356, 0.644, 0.906 / 0.073, 0.277, 0.500, 0.723, 0.927.
- Clamped-free bar (p. 59-60): $f_1 = 0.5598(K/L^2)\sqrt{E/\rho}$; ratios 6.267, 17.55, 34.39 (print says 35.39; see Open questions).
- Fig. 2.21 relative frequencies (multiply by $(\pi K/L^2)\sqrt{E/\rho}$): free-free 1.133, 3.125, 6.125, 10.125; clamped-free 0.1782, 1.116, 3.125, 6.125; hinged-hinged 0.50, 2.00, 4.50, 8.00.
- Roots $\omega L/2v$ in units of $\pi/4$: free-free 3.011, 5, 7, ...; clamped-free 1.194, 2.988, 5, 7, ...
- Radius of gyration (Fig. 2.18): bar of thickness $h$: $h/\sqrt{12}$; rod of radius $a$: $a/2$; tube with radii $a$, $b$: $\sqrt{a^2 + b^2}/2$.
- Round string: $K = a/2$, $\beta = (a^2/L)\sqrt{\pi E/T}$ (p. 61).
- Piano inharmonicity (Kent, 1982): 108-cm upright, 4th harmonic of C4 about 4 cents sharp; about 18 cents for C5.
- Torsion (Fig. 2.23): $c_T/\sqrt{G/\rho}$ = 1 (round), 0.92 (square), 0.74 ($w = 2h$), $2h/w$ ($w > 6h$).
- Aluminum (p. 63): $\nu = 0.33$, $G = 0.376E$, $c_T/c_L = 0.61$ for a round rod.
- Violin strings (p. 63): steel E string at 660 Hz, $v_T \approx 7.5c$; gut E string, $v_T/c \cong 2$; measured $v_T/c$ = 2.6 to 7.6 (violin), 5.7 (steel cello string); torsional damping 1 % to 7.7 %.

## Experiments and playgrounds

String frequencies are in the audio range, so most playgrounds play the model output directly.
The bead chain and the long-string hammer view use a slow-motion view; their sound uses the same model at audio rate.

| Idea | Learner changes | Learner sees | Learner hears | Engine part | Check |
|---|---|---|---|---|---|
| Beads to string | Number of beads $N$ (1 to 64), bead mass, tension | Mode shapes; mode frequencies against $n$; the cutoff line | Each mode tone; the mode series becomes harmonic as $N$ grows | `osc::Mdof` (bead preset), `analysis::Dispersion` | Fig. 2.2; Eqs. (2.70), (2.71); limit Eq. (2.13) |
| Pulse on a rope | End type (fixed, free, mass, spring), pulse width | Pulse and its image pulse; reflected sign | A click train at the round-trip rate | `string::Waveguide` | Fig. 2.4; Eqs. (2.7), (2.8b) |
| Pluck lab | Pluck point $\beta$, pickup point, pluck height | String shape in slow motion (two moving corners); mode spectrum with missing harmonics | Hollow tone at the center; thin, bright tone near the end | `string::Modal`, `string::Waveguide`, `analysis::Spectrum` | Eq. (2.20) values; Figs. 2.5-2.8 |
| Modes or waves | Toggle: mode sum or traveling waves; number of modes | Both shapes on one plot; the difference; Gibbs ripple with few modes | The same tone from both methods | `string::Modal`, `string::Waveguide` | Eqs. (2.5), (2.14); energy Eq. (2.16) |
| Hammer lab | Hammer mass $M/M_s$, strike point $\beta$, hammer speed | Contact motion; mode energy envelope with zeros at multiples of $1/\beta$ | Light hammer: bright; heavy hammer: dull | `string::FiniteDiff` with hammer | Eqs. (2.22), (2.23); Figs. 2.9, 2.10; $n_m = 0.73M_s/M$ |
| Ideal bow | Bow point, bow speed, observation point | Corner on the parabolic envelope; triangle displacement; two-level velocity | A bright sawtooth-like tone; loudness follows bow speed | `string::Helmholtz` | Figs. 2.11, 2.12 |
| Drive the string | Drive frequency, $L$, $T$, $\mu$, far-end type | $\lvert Z_{\mathrm{in}}\rvert$ with zeros and poles; standing-wave pattern | A driven tone that is loud at the resonances | `analysis::StringImpedance`, `analysis::FreqResponse` | Eqs. (2.28), (2.34) |
| Heavy bridge | End mass ratio $m/M$ | Graphical solution; mode frequencies against harmonic positions | Small detuning of the overtones | `analysis::StringImpedance` + `string::Modal` | Eq. (2.38); Fig. 2.14 |
| Why strings die | Material (steel, gut, nylon), radius, length, $E_2/E_1$, support $G$ | $\tau_1$, $\tau_2$, $\tau_3$ and $\tau$ for each partial; the dominant mechanism | Metal string rings bright; gut string loses its top partials fast | `damping::StringLoss` + `string::Modal` | Eqs. (2.40)-(2.45); Fig. 2.15 slopes |
| Rod squeal | Rod length, material, end type | Longitudinal mode frequencies against transverse ones | A high, harmonic squeal | `bar::Longitudinal` | Eqs. (2.50), (2.51) |
| Bar lab | End types (free, clamped, hinged), length, thickness, material, strike point | Mode shapes, nodes, frequency ratios | An inharmonic clang; strike at a node removes that mode | `bar::Euler` + `osc::Resonator` | Table 2.1; Fig. 2.21; Eqs. (2.63)-(2.65) |
| Stiff string | Wire radius, tension, length (or $\beta$) | Partial error in cents against $n$; stretched-octave curve | Beats between the stiff string and a pure harmonic reference | `string::Modal` (stiff) or `string::FiniteDiff` | Eq. (2.67); Kent value (4 cents) |
| Dispersion | Model (ideal, stiff, beads), parameters | $\omega(k)$; phase and group velocity; a pulse that spreads | Stiff: a falling chirp after a click; beads: no sound above $f_c$ | `analysis::Dispersion`, `string::FiniteDiff` | Eqs. (2.68)-(2.71); Fig. 2.22 |
| Twist waves | Cross-section shape, $\nu$, material | $c_T$ against $c_L$ and against the transverse speed of a string | Torsional mode tones of a free bar | `bar::Torsional` | Eqs. (2.72), (2.73); Fig. 2.23 |

## Engine parts this chapter needs

Shared rules (same as Chapter 1):
- Write one Rust core with `f64` state. Expose it through plain C-ABI exports for the WASM AudioWorklet and through PyO3 for the Python wheel (ADR 0002).
- Give each model `process(block)` for real-time audio (no allocation) and `simulate(params, t) -> arrays` for notebooks and tests.
- Compare each model with a closed-form result of this chapter in unit tests.
- Drop modes above $0.45f_s$. Check stability limits before the first sample.

| Part | Inputs | Outputs | Numerical method | Validation target |
|---|---|---|---|---|
| `osc::Mdof` (reuse; bead-chain preset) | $N$, bead mass $m$, spacing $a$, tension $T$, end types | Mode frequencies and shapes; $x_j(t)$ | Symmetric tridiagonal eigenproblem; time response as a sum of `osc::Sdof` modes | Fig. 2.2 shapes; fixed ends: $\omega_n = 2\sqrt{T/ma}\sin(n\pi/2(N+1))$, all below $2\pi f_c$ of Eq. (2.71); large $N$ gives Eq. (2.13) |
| `string::Modal` | $L$, $T$, $\mu$ (or $f_1$); stiffness $\beta$; $\tau_n$ per mode; excitation (pluck point and shape, strike velocity, any $y(x,0)$, $\dot{y}(x,0)$); pickup point | Mode table ($f_n$, $A_n$, $B_n$, $\tau_n$); $y(x,t)$; pickup audio; support force | Closed-form coefficients for a triangle; Gauss-Legendre quadrature of Eqs. (2.17), (2.18) for other shapes; render with `osc::Resonator` or `synth::PartialBank` | Eq. (2.20) to $10^{-4}h$; Fig. 2.5 ratios; Fig. 2.7 zeros; $\sum E_n = 25Th^2/8L$ for the 1/5 pluck (Eq. (2.16)); Eq. (2.67) for small $\beta$ |
| `string::Waveguide` | $f_1$ (or $L$, $c$), sample rate, end reflections (-1, +1, or a filter), loss filter from $\tau(f)$, stiffness allpass, excitation, pickup | Audio; $y(x,t)$ snapshots; end force | Two delay lines for $f_1$ and $f_2$ (Eq. (2.5)); Thiran allpass for the fractional delay; loss filter once per round trip; allpass chain for dispersion | Fig. 2.4 signs (Eqs. (2.7), (2.8b)); same samples as `string::Modal` for a lossless pluck (Figs. 2.6, 2.8); pitch error below 0.1 cent; rectangular end force of Fig. 2.8 |
| `string::FiniteDiff` (stiff, lossy string with hammer) | $L$, $T$, $\mu$, $E$, $S$, $K$, loss terms, grid size, end types; hammer mass $M$, speed $V$, point $\beta L$ | $y$ on the grid; audio; contact force | Explicit second-order scheme for Eq. (2.66) with frequency-dependent damping; time step from the von Neumann bound; hammer as a point mass coupled by Eq. (2.21) | Eqs. (2.22), (2.23) before the first reflection (Fig. 2.9); Fig. 2.10(a) zeros; Fig. 2.10(b) -6 dB/oct above $n_m$; Eq. (2.67); Eq. (2.13) at $E = 0$ |
| `string::Helmholtz` (ideal bowed motion, kinematic) | $f_1$, bow point $\beta$, bow speed $v_b$, observation point $x$ | $y(x,t)$, $v(x,t)$, corner position, audio | Closed form: one corner on two parabolas; mode amplitudes $\propto 1/n^2$ | Fig. 2.11: triangle displacement, two-level velocity with duty set by $x/L$; Fig. 2.12(B) stick and slip; envelope $\propto v_b/\beta$ |
| `analysis::StringImpedance` | $T$, $\mu$, $L$, far end (fixed, free, mass $m$, spring, complex $Z$), frequency grid | $\tilde{Z}_{\mathrm{in}}(\omega)$; standing-wave pattern; mode roots | Transmission-line algebra in complex `f64`; Brent root finder between the poles of $\cot$ | Eq. (2.28); Eq. (2.34): zeros at $kL = (n - \frac{1}{2})\pi$, poles at $kL = n\pi$; Eq. (2.38) and Fig. 2.14; $m \to \infty$ gives $kL = n\pi$ |
| `damping::StringLoss` | $r$, $\rho$, $\mu$, $L$, $E_2/E_1$ (constant or table), support $G$, $\rho_a$, $\eta_a$ | $\tau_1$, $\tau_2$, $\tau_3$, $\tau$ for each mode frequency | Pure formulas | Eqs. (2.40), (2.42), (2.44), (2.45); low-frequency limit $\rho r^2/(2\rho_a\eta_a)$; partial slopes $f^{-1/2}$, $f^{-1}$, $f^{-2}$ (p. 52); Fig. 2.15 shape |
| `bar::Longitudinal` | $L$, $E$, $\rho$, end types | $f_n$; audio | Formulas; or `string::Waveguide` with $c_L$ | Eqs. (2.50), (2.51) |
| `bar::Euler` (Euler-Bernoulli modes) | $L$, $K$ (or shape), $E$, $\rho$, end type at each end, damping, strike point | Mode frequencies, shapes, node positions; audio | Roots of the 4x4 boundary determinant for $\lambda = \omega L/v$ by bracketed root finding; write $\cos\lambda\cosh\lambda = \pm 1$ as $\cos\lambda = \pm\,\mathrm{sech}\,\lambda$ to avoid overflow; shapes from Eq. (2.59) | Table 2.1 (ratios and nodes); Fig. 2.21 numbers; Eqs. (2.63)-(2.65) (corrected factor in Eq. (2.65)); clamped-free $f_2/f_1 = 6.267$ |
| `bar::Torsional` | $L$, $G$ (or $E$, $\nu$), $\rho$, cross-section | $c_T$; $f_n$ | Eq. (2.72) with a shape factor (Saint-Venant torsion constant) | Eq. (2.73): $\nu = 0.33$ gives $G = 0.376E$ and $c_T/c_L = 0.61$; Fig. 2.23 factors 1, 0.92, 0.74 |
| `analysis::Dispersion` | Model (ideal, stiff, beads) and its parameters | $\omega(k)$, $v_\phi$, $v_g$, $f_c$ | Closed forms; analytic $d\omega/dk$ | Eqs. (2.68)-(2.71); Fig. 2.22; $v_g = 0$ at the cutoff; bead curve equals `osc::Mdof` eigenvalues |
| `analysis::Spectrum` | Audio block, window type | Magnitude in dB; partial peaks with cents error | Windowed FFT; parabolic peak interpolation | Fig. 2.7 levels from Eq. (2.20); stiff-string cents from Eq. (2.67) |

## Links to other chapters

- Chapter 3, Section 3.1 (Wave Equation for a Rectangular Membrane): the wave equation in two dimensions.
- Chapter 3, Section 3.5 (Waves in a Thin Plate): bending waves and dispersion in two dimensions.
- Chapter 3, Sections 3.4 (Real Membranes: Stiffness and Air Loading) and 3.12 (Bending Stiffness in a Membrane): stiffness added to a membrane, as in Section 2.18.
- Chapter 4, Sections 4.7 (Systems with Many Masses), 4.9 (Vibrating String Coupled to a Soundboard) and 4.10 (Two Strings Coupled by a Bridge): the moving support of Section 2.12 becomes a coupled system.
- Chapter 5, Section 5.3 (The Self-Excited Oscillator): the bow as a self-excited drive.
- Chapter 6, Section 6.1 (Plane Waves) and Chapter 8, Section 8.1 (Infinite Cylindrical Pipes): the same wave equation and characteristic impedance in air.
- Chapter 7, Sections 7.1 (Simple Multipole Sources) and 7.5 (Line Sources): a thin string is a weak dipole (p. 50).
- Chapter 9, Section 9.3 (Force Exerted by the String): the support force of a plucked string (Fig. 2.8).
- Chapter 10, Section 10.4 (Motion of Bowed Strings): Helmholtz motion with friction, corner rounding and torsion (the text points there on p. 45).
- Chapter 11, Sections 11.3 and 11.4 (harpsichord): air damping of thin wires.
- Chapter 12, Sections 12.3 (Piano Strings), 12.4 (String Excitation by the Hammer), 12.6 (Sound Decay) and 12.7 (Tuning and Inharmonicity): hammer models, stiffness and stretched octaves (the text points to Chapter 12 on pp. 42 and 44).
- Chapter 13, Section 13.1 (Basic Reed Generators): a reed is a clamped-free bar.
- Chapter 19, Sections 19.1 (Glockenspiel), 19.2 (The Marimba), 19.3 (Tuning the Bars), 19.5 (The Xylophone) and 19.8 (Chimes): free-free bending modes, Table 2.1 and thick bars.

## Open questions

1. Print errors in equations (kept as printed in `chapter.md`):
   - Eq. (2.11) starts with "$y +$"; "$y =$" is meant.
   - Eq. (2.19) uses $\geqq$ as the second relation sign; $\leqq$ is meant.
   - Eq. (2.20): the second integral has no factor $5h/4$. The final result is correct ($B_1 = 0.7444h$ checks).
   - Eq. (2.29): both terms have $-kx$; the second term needs $+kx$.
   - Eq. (2.34) writes $\tilde{u}(x,t)$; $\tilde{u}(0,t)$ is meant.
   - Eq. (2.37): the exponents have no $j$. $-e^{-jkx} + e^{jkx} = 2j\sin kx$, so the factor $2j$ goes into $\tilde{A}$.
   - Eq. (2.38): the middle term is garbled. The chain $\omega^2 m/kT = km/\mu = (m/M)kL$ is correct.
   - Eq. (2.39) prints $n^2$; the text defines the radius $r$, so $r^2$ is meant.
   - The unnumbered equation before Eq. (2.57) prints $EK^4$; $EK^2$ is meant (from $v^4 = \omega^2EK^2/\rho$).
   - The unnumbered ratio before Eq. (2.61) has "$\cosh + \sin$" in the right denominator; $\cosh - \cos$ is meant. The cross-multiplied line after it confirms this.
   - Eq. (2.65) prints $2\pi K/2L^2$. Fig. 2.21(c) (0.5, 2, 4.5, 8) and beam theory give $\pi K/2L^2$.
   - Eq. (2.68), first line: $4k^2$ is printed where $4\pi^2K^2$ is meant, and $\sqrt{T/\rho}$ means $\sqrt{T/\mu}$. With this, $\alpha = K^2ES/2T$.
   - Eq. (2.70) prints $\sin ka$. The maximum at $k = \pi/a$ (p. 62) and the slope $\sqrt{Ta/m}$ in Fig. 2.22(c) need $\sin(ka/2)$.
2. Print errors in the text:
   - p. 43 points to Eqs. (2.24) and (2.25) for the long-string solution; Eqs. (2.22) and (2.23) fit.
   - p. 49 applies the $x = 0$ condition "to Eq. (2.11)"; Eq. (2.29) fits.
   - p. 53 writes the strain as $\partial\omega/\partial x$; $\partial w/\partial x$ is meant (print or OCR).
   - p. 59 gives $f_4 = 35.39f_1$ for the clamped-free bar; $(7/1.194)^2 \approx 34.4$, and beam tables give 34.39.
   - p. 60 says Eq. (2.65) is lower than Eq. (2.64). The hinged values (0.5) are above the clamped-free values (0.178) and below the free-free values (1.133). Eq. (2.63) fits.
3. Eq. (2.41) uses $i$, but the rest of the book uses $j$. The engine must choose one sign convention for $E_2$ with $e^{j\omega t}$, so that $E_2 > 0$ gives decay.
4. Eq. (2.67) is a small-$\beta$ result (Morse, 1948). The text does not say which end conditions it assumes. For hinged ends, the exact result is $f_n = nf_1^\circ\sqrt{1 + Bn^2}$. Compare both with `string::FiniteDiff` before use.
5. Fig. 2.15 is schematic. Validate the slopes and the crossing order, not pixel values.
6. Fig. 2.10(b) needs Hall's (1986) hammer model. Chapter 12 may give it; confirm.
7. The pluck shape in Section 2.9 is said to vary "from 0 to $2h$", but Eq. (2.19) uses height $h$. Use $h$ as the peak height in tests.
8. Section 2.17 gives no equations for the Timoshenko bar. `bar::Euler` will overestimate the high modes of thick bars. Chapter 19 may need a Timoshenko part.
9. Fig. 2.23 factors need Saint-Venant torsion constants, which the chapter does not give. Use a standard table and cite it.
