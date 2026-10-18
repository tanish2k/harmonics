---
chapter: 8
title: "Pipes and Horns"
---
# Chapter 8 summary: Pipes and Horns

## Overview

Chapters 6 and 7 treated sound in open space. This chapter treats the sound field inside the bore of a wind instrument.
In an infinite rigid tube, the plane wave travels without change. Cross-modes travel only above a cutoff frequency, so below it they stay near their source.
Viscous and thermal boundary layers at the wall make the wave number complex. The wave becomes slower and decays, and a narrow tube loses more than a wide tube.
A finite tube with a load impedance at its far end has an input impedance. This quantity connects the air column to the reed, lips or jet of later chapters.
An open end is not a perfect pressure node. Its radiation impedance adds an end correction and a radiation loss that grows with $ka$.
The second half treats horns: the Webster equation, the horn function $F$, the exponential, catenoidal, conical and Bessel families, and compound horns.
The chapter ends with tools for any bore: a perturbation rule for small bore changes, a chain of short conical segments, and Schumacher's reflection function in the time domain.
These tools are the base of the engine's bore model (`bore::Profile`, `bore::Tmm`, radiation, impedance and reflection function).

## Sections

### Introduction (p. 172)
- The chapter moves from free-field waves to the field inside a tube.
- The order is: simple pipes first, then more complex bores. Radiation from the open end and finger holes joins the two topics.
- The generators (reed, lips, air jet) need a separate study. Chapter 13 and later chapters give it.

### 8.1. Infinite Cylindrical Pipes (p. 172)
- With rigid, smooth and adiabatic walls, a plane wave travels as in free air, Eqs. (8.1), (8.2). The ratio $p/U$ is $\rho c/S$ at every point, Eq. (8.3).
- The rigid-wall condition, Eq. (8.4), applied to the wave equation in cylindrical coordinates, Eq. (8.5), gives the duct modes of Eq. (8.6). Mode $(m,n)$ has $m$ nodal diameters and $n$ nodal circles (Fig. 8.1).
- Each mode has its own axial wave number, Eq. (8.7). It travels only above the cutoff of Eq. (8.8). Below cutoff, the mode decays within less than one radius.
- The first cutoffs are $1.84\,c/a$ for $(1,0)$, $3.05\,c/a$ for $(2,0)$ and $3.80\,c/a$ for $(0,1)$ (p. 174). Thus only pipes wider than about 2/3 of a wavelength carry cross-modes.
- Near holes and mouthpieces, the evanescent modes change the local flow (Fig. 8.2). Only the plane wave carries energy far along the pipe, so the pipe acts as a low-pass filter for a source.
- The impedance of a higher mode is real above cutoff, infinite at cutoff and imaginary below it (p. 175).

### 8.2. Wall Losses (p. 175)
- Two loss mechanisms act at the wall: viscous drag on the moving air and heat exchange with the wall.
- Their size depends on the ratio of the pipe radius to the boundary-layer thickness: $r_v$, Eq. (8.10), and $r_t$, Eq. (8.11). Near 300 K, Eqs. (8.12) and (8.13) give numeric forms.
- The losses make $Z_0$ complex (Figs. 8.3, 8.4) and make $k = \omega/v - j\alpha$ complex. The change in $Z_0$ is important only for $r_v < 10$.
- For $r_v < 10$ the phase velocity $v$ is clearly less than $c$ (Fig. 8.5). For $r_v < 6$ the attenuation is more than one neper per wavelength (Fig. 8.6).
- Eqs. (8.14) and (8.15) are first-order formulas for $v$ and $\alpha$ (Benade's form of Rayleigh's results). They are good for $r_v > 10$ and usable down to $r_v \approx 3$. Here $\gamma \approx 1.40$.
- For main bores, a complex $k$ with a real $Z_0$ is sufficient. Narrow tubes, for example finger holes, need the full curves.

### 8.3. Finite Cylindrical Pipes (p. 178)
- A pipe from $x = 0$ to $x = L$ with a load $Z_L$ at $x = L$ carries two waves, Eqs. (8.16), (8.17). The load fixes their ratio $B/A$, Eqs. (8.18)-(8.20).
- The power reflection is Eq. (8.21). A purely reactive load reflects all power; a load with a real part absorbs some.
- The input impedance follows as Eqs. (8.22) and (8.23). This is the central formula of the chapter.
- A stopped far end gives Eq. (8.24); an ideally open far end ($Z_L = 0$) gives Eq. (8.25). With an open input, the resonances are odd quarter-waves, Eq. (8.26), or whole half-waves, Eq. (8.27).
- A real open end has a small but finite $Z_L$. For a large flange, Rayleigh's piston result gives the series of Eqs. (8.29), (8.30) (Fig. 8.7).
- For $ka \ll 1$ the load is a mass, Eq. (8.31). It acts as an extra length $0.85a$, Eq. (8.32). For $ka > 2$ the load is close to $Z_0$ and most energy leaves the pipe.
- Without a flange (Levine and Schwinger), $R$ is about 0.5 times and $X$ about 0.7 times the flanged values at low $ka$ (Fig. 8.8). The end correction is $0.61a$, Eq. (8.33). It decreases as $ka$ increases (Fig. 8.9).

### 8.4. Radiation from a Pipe (p. 183)
- The radiated power is proportional to the radiation resistance $R$. Below $ka = 2$ (the reflection cutoff) it rises by 6 dB per octave; above it, it is constant.
- The flanged pipe has the piston beam of Eq. (8.34).
- The unflanged pipe radiates into all angles, $0$ to $180°$. Fig. 8.10 shows its patterns and directivity index for $ka$ from 0.5 to 3.83. The beam becomes narrower as $ka$ increases.

### 8.5. Impedance Curves (p. 183)
- For $r_v > 10$, put the complex $k$ of Eqs. (8.14), (8.15) into Eq. (8.23) and keep $Z_0$ real.
- An ideally open lossy pipe gives Eq. (8.35). Peaks reach $Z_0\coth\alpha L$ and dips reach $Z_0\tanh\alpha L$. Because $\alpha \propto \omega^{1/2}$, the extremes become smaller at high frequency.
- For a stopped far end, invert the bracket of Eq. (8.35).
- Fig. 8.11 compares pipes of 1 m length and 2 cm and 10 cm diameter. Wall loss limits the low peaks of the narrow pipe. Radiation limits the high peaks of the wide pipe.
- The extremes are nearly harmonic but slightly stretched, because the end correction decreases with frequency.
- On a log scale, the admittance curve is the impedance curve upside down. Later chapters need both views.
- Organ pipes use cylinders with different ends (open, stopped, slots, chimneys). The same theory applies with a different $Z_L$.

### 8.6. Horns (p. 186)
- A horn is a duct whose length is large compared with its width. The chapter treats straight horns with a circular section.
- The Helmholtz equation, Eqs. (8.36), (8.37), separates in only 11 coordinate systems. For horns, only the conical horn and the oblate spheroidal (hyperboloid) horn of Fig. 8.12 are of interest.
- The hyperboloid horn joins a cylinder smoothly and has a single-mode wave with curved fronts. A finite length destroys this property at the mouth.
- With approximately spherical wavefronts (Fig. 8.13), the change of volume gives the Webster equation, Eq. (8.38). Webster used plane fronts and the geometric area. This plane-wave form is good only for slow flare.
- The substitution of Eq. (8.39) with Eq. (8.40) gives Eq. (8.41) (Benade and Jansson form).
- The horn function $F = a''/a$ sets a local cutoff: a wave travels where $k^2 > F$ and decays where $k^2 < F$, Eq. (8.42). Geometry gives $F \approx 1/(R_LR_T)$, Eq. (8.43) (Fig. 8.14). Eq. (8.44) is the general form.
- Salmon horns have a constant $F = m^2$, Eqs. (8.45)-(8.47). Special cases: exponential, Eq. (8.48); catenoidal, Eq. (8.49); conical, Eq. (8.50). A cone has $F = 0$, so it has no cutoff.

### 8.7. Finite Conical and Exponential Horns (p. 191)
- Textbook horns with a large mouth act as impedance transformers. Exponential and catenoidal horns are efficient above cutoff; a cone becomes efficient slowly.
- The throat impedance of a truncated cone with any load is Eq. (8.51); of an exponential horn, Eq. (8.52). Wall loss is hard to add, because the loss changes along the horn.
- Eq. (8.51) is valid from either end. A flaring cone has $L > 0$; a tapering cone has $L < 0$.
- An ideally open cone gives Eq. (8.53). Its impedance zeros are those of a cylinder of the same length. For the open-end reactance, add about $0.6$ times the open-end radius.
- The impedance peaks follow Eq. (8.54), or Eq. (8.55). Seen from the narrow end, they are higher than those of a cylinder. For a nearly complete cone they approach $kx_2 = n\pi$: all harmonics, as for a pipe of length $x_2$ open at both ends (Fig. 8.15).
- A stopped cone gives Eq. (8.56), with zeros from Eq. (8.57). A tapering cone with a small $kx_2$ acts as a complete cone of length $x_1$.
- Only cylinders and cones combine a constant cutoff with harmonic modes. Ayers et al. (1985) correct common errors about cones.

### 8.8. Bessel Horns (p. 194)
- Bessel horns have $S = Bx^{-2\varepsilon}$, Eq. (8.58). $\varepsilon = 0$ is a cylinder and $\varepsilon = -1$ a cone. With $\varepsilon > 0$ the horn flares fast near $x = 0$, the mouth (Fig. 8.16).
- For an ideally open mouth at $x = 0$, the plane-wave solution is a Bessel function, Eqs. (8.59), (8.60). Joined segments also need the Neumann function $N_{\varepsilon+1/2}$ (Pyle, 1975).
- In the plane-wave approximation $F$ goes to infinity at the mouth, so all frequencies reflect. Low frequencies reflect deeper inside the horn (Fig. 8.17(a)).
- With spherical waves, $F$ has a finite maximum (Fig. 8.17(b)). Above it the waves leave freely; below it some energy tunnels through the barrier.
- Accurate models need the Neumann terms for radiation and a local wall loss that changes along the horn (Kergomard, 1981).

### 8.9. Compound Horns (p. 196)
- Brass bores are about half cylinder, then a flaring bell. Modern bells are close to Bessel horns; older and mellow instruments are closer to cones.
- A cone with $Z_L = 0$ gives Eq. (8.61). Used as the load of a cylinder, it gives the peak condition Eq. (8.62), which becomes Eq. (8.63). A cylinder with an exponential horn gives Eq. (8.64).
- Fig. 8.18 shows the first six peak frequencies against the conical fraction of the length. Total length and end areas stay constant. Near a 50 % conical fraction, the modes are nearly harmonic.
- A full model adds the radiation load, wall losses and a complete impedance curve.

### 8.10. Perturbations (p. 198)
- A small bore change, Eqs. (8.65)-(8.67), put into the Webster equation, gives Eq. (8.68). Projection on the mode gives the frequency shift of Eqs. (8.69), (8.70).
- For a local enlargement, Eq. (8.71), the shift is Eq. (8.72). It depends on $d(p_0p_0')/dx$ at the change.
- An enlargement near a pressure maximum lowers the mode. Near a velocity maximum it raises the mode. A constriction does the opposite.
- In a pipe open at $x = 0$ and closed at $x = L$, an enlargement near the open end raises all modes. Near the closed end it lowers all modes.
- At $x = 2L/3$, the bracket is $-0.5$ for mode 1 and $+1$ for mode 2. So the change lowers mode 1 and raises mode 2.

### 8.11. Numerical Calculations (p. 200)
- Any bore can be cut into short conical sections. As the sections get shorter, the model becomes exact (within the plane-wave or spherical-wave approximation).
- Start at the open end with the radiation load of Fig. 8.8. Apply Eq. (8.51) section by section back to the throat. Use a complex $k$ from Eqs. (8.14), (8.15) in each short section.
- The same pass can give the pressure along the bore.
- Short cylinders with Eq. (8.23) also work, but they need many more sections for a flaring horn.

### 8.12. The Time Domain (p. 200)
- Time-domain models suit transients and also steady tones. Their approximations differ from those of frequency-domain models.
- The input pressure is the flow convolved with the impulse response $G(t)$, Eqs. (8.73)-(8.75). $G(t)$ is long, because the impedance peaks are sharp.
- Split $G$ into an instant part $Z_0\delta(t)$ and a delayed part, Eq. (8.76). The delayed part starts only after the first echo returns.
- Schumacher's reflection function $r(t)$ is the transform of the reflection coefficient, Eq. (8.77). Eq. (8.78) gives $p(t)$ from $U(t)$ and the past of $p$. $r(t)$ is much shorter than $G(t)$.
- For an ideally open cylinder, $r(t)$ is a negative delta at $\tau = 2L/c$, Eqs. (8.79)-(8.82). Then Eqs. (8.83), (8.84) follow.
- A pressure-controlled generator (reed, lips) makes the $U$ terms small. This gives Eq. (8.85): a quarter-wave resonator at $c/4L$.
- For a nearly complete cone, the flow terms dominate near the apex. This gives Eq. (8.86): a half-wave resonator at $c/2L$.
- Real brass bores fall between these two cases, with dispersed echoes. Measure $r(t)$ or compute it from $Z(\omega)$.

## Key equations

| Eq. | Equation | Meaning | Symbols |
|---|---|---|---|
| (8.3) | $Z_0 = \frac{p}{U} = \frac{\rho c}{S}$ | Characteristic impedance of a tube | $S$ area, $U$ volume flow |
| (8.6)-(8.8) | $p_{mn} \propto \cos(m\phi)J_m\!\left(\frac{\pi q_{mn}r}{a}\right)e^{j(\omega t - k_{mn}x)}$, $k_{mn}^2 = \left(\frac{\omega}{c}\right)^2 - \left(\frac{\pi q_{mn}}{a}\right)^2$, $\omega_c = \frac{\pi q_{mn}c}{a}$ | Duct cross-modes and their cutoff | $J_m'(\pi q_{mn}) = 0$ |
| (8.9) | $u = \frac{j}{\rho\omega}\nabla p$ | Particle velocity from the pressure field | time factor $e^{j\omega t}$ |
| (8.10), (8.11) | $r_v = \left(\frac{\omega\rho}{\eta}\right)^{1/2}a$, $r_t = \left(\frac{\omega\rho C_p}{\kappa}\right)^{1/2}a$ | Radius over viscous and thermal boundary-layer thickness | $\eta$ viscosity, $\kappa$ heat conductivity, $C_p$ per unit mass |
| (8.12), (8.13) | $r_v \approx 632.8af^{1/2}(1 - 0.0029\Delta T)$, $r_t \approx 532.2af^{1/2}(1 - 0.0031\Delta T)$ | Numeric forms near 300 K | $a$ in m, $f$ in Hz, $\Delta T$ from 300 K |
| (8.14) | $v \approx c\left[1 - \frac{1}{r_v\sqrt2} - \frac{\gamma-1}{r_t\sqrt2}\right] \approx c\left[1 - \frac{1.65\times10^{-3}}{af^{1/2}}\right]$ | Phase velocity in a tube | first order in $1/r_v$ |
| (8.15) | $\alpha \approx \frac{\omega}{c}\left[\frac{1}{r_v\sqrt2} + \frac{\gamma-1}{r_t\sqrt2}\right] \approx \frac{3\times10^{-5}f^{1/2}}{a}$ | Attenuation by wall losses (Np/m) | $k = \omega/v - j\alpha$ |
| (8.20), (8.21) | $\frac{B}{A} = e^{-2jkL}\frac{Z_L - Z_0}{Z_L + Z_0}$, $R = \left\lvert\frac{Z_L - Z_0}{Z_L + Z_0}\right\rvert^2$ | Wave ratio and power reflection at a load | this $R$ is a power ratio, not a resistance |
| (8.23) | $Z_{IN} = Z_0\frac{Z_L\cos kL + jZ_0\sin kL}{jZ_L\sin kL + Z_0\cos kL}$ | Input impedance of a loaded cylinder | lossy pipe: complex $k$ |
| (8.24)-(8.27) | $Z_{IN}^{(ST)} = -jZ_0\cot kL$, $Z_{IN}^{(OP)} = jZ_0\tan kL$; $\omega^{(ST)} = \frac{(2n-1)\pi c}{2L}$, $\omega^{(OP)} = \frac{n\pi c}{L}$ | Stopped and ideally open pipes; resonances for an open input | |
| (8.29), (8.30) | $R = Z_0\left[\frac{(ka)^2}{2} - \frac{(ka)^4}{2^2\cdot3} + \cdots\right]$, $X = \frac{Z_0}{\pi k^2a^2}\left[\frac{(2ka)^3}{3} - \frac{(2ka)^5}{3^2\cdot5} + \cdots\right]$ | Radiation load of a flanged pipe | closed forms: $R = Z_0[1 - J_1(2ka)/ka]$, $X = Z_0\mathbf{H}_1(2ka)/ka$ |
| (8.31)-(8.33) | $Z^{(F)} \approx jZ_0k\frac{8a}{3\pi}$; $\Delta^{(F)} = \frac{8a}{3\pi} \approx 0.85a$; $\Delta^{(0)} \approx 0.61a$ | Low-frequency end corrections, flanged and unflanged | Levine–Schwinger exact: $0.6133a$ |
| (8.34) | $\left[\frac{2J_1(ka\sin\theta)}{ka\sin\theta}\right]^2$ | Intensity pattern of a flanged pipe | $\theta$ from the axis |
| (8.35) | $Z_{IN} = Z_0\frac{\tanh\alpha L + j\tan(\omega L/v)}{1 + j\tanh\alpha L\tan(\omega L/v)}$ | Lossy, ideally open pipe | peaks $Z_0\coth\alpha L$, dips $Z_0\tanh\alpha L$ |
| (8.38) | $\frac{1}{S}\frac{\partial}{\partial x}\left(S\frac{\partial p}{\partial x}\right) = \frac{1}{c^2}\frac{\partial^2 p}{\partial t^2}$ | Webster horn equation | $x$ along the axis (or wavefront coordinate) |
| (8.39)-(8.41) | $p = \psi S^{-1/2}$, $S = \pi a^2$, $\psi'' + \left(k^2 - \frac{a''}{a}\right)\psi = 0$ | Benade–Jansson form | |
| (8.42)-(8.44) | $k^2 \gtrless F = \frac{1}{a}\frac{d^2a}{dx^2} \approx \frac{1}{R_LR_T}$ | Horn function and local cutoff | $R_L$, $R_T$ wall radii of curvature |
| (8.46)-(8.50) | $a = a_0[\cosh mx + T\sinh mx]$; $T = 1$: $a_0e^{mx}$; $T = 0$: $a_0\cosh mx$; cone $a_0(1 + x/x_0)$ | Salmon family, $F = m^2$ | cutoff $f_c = mc/2\pi$ |
| (8.47) | $p = \frac{p_0}{a}e^{j\omega t}e^{-j\sqrt{k^2 - m^2}\,x}$ | Wave in a Salmon horn | no propagation for $k < m$ |
| (8.51) | $Z_{IN} = \frac{\rho c}{S_1}\frac{jZ_L\frac{\sin k(L-\theta_2)}{\sin k\theta_2} + \frac{\rho c}{S_2}\sin kL}{Z_L\frac{\sin k(L+\theta_1-\theta_2)}{\sin k\theta_1\sin k\theta_2} - \frac{j\rho c}{S_2}\frac{\sin k(L+\theta_1)}{\sin k\theta_1}}$ | Throat impedance of a truncated cone | $k\theta_i = \tan^{-1}kx_i$, $x_i$ from the apex |
| (8.52) | $Z_{IN} = \frac{\rho c}{S_1}\frac{Z_L\cos(bL+\theta) + j\frac{\rho c}{S_2}\sin bL}{jZ_L\sin bL + \frac{\rho c}{S_2}\cos(bL-\theta)}$ | Throat impedance of an exponential horn | $b^2 = k^2 - m^2$, $\theta = \tan^{-1}(m/b)$ |
| (8.53)-(8.55) | $Z_{IN} = j\frac{\rho c}{S_1}\frac{\sin kL\sin k\theta_1}{\sin k(L+\theta_1)}$; peaks at $kL = n\pi - \tan^{-1}kx_1$ | Ideally open cone | zeros at $\sin kL = 0$ |
| (8.56), (8.57) | $Z_{IN} = j\frac{\rho c}{S_1}\frac{\sin k(L-\theta_2)\sin k\theta_1}{\sin k(L+\theta_1-\theta_2)}$; zeros at $(kx_2 - \tan^{-1}kx_2) - kx_1 = n\pi$ | Stopped cone | print has $k_1x_1$ |
| (8.58)-(8.60) | $S = Bx^{-2\varepsilon}$; $p(x) = Ax^{\varepsilon+1/2}J_{\varepsilon+1/2}(kx)$ | Bessel horn, open mouth at $x = 0$ | plane-wave $F = \varepsilon(\varepsilon+1)/x^2$ (computed) |
| (8.61)-(8.64) | $Z_c = \frac{j\rho c}{S_1}\left(\cot kL_1 + \frac{1}{kx_1}\right)^{-1}$; $\tan kL_2 - \cot kL_1 - \frac{1}{kx_1} = 0$; $\tan kL_2 - \frac{b}{k}\cot bL_1 - \frac{m}{k} = 0$ | Compound horn: cylinder $L_2$ + cone or exponential $L_1$ | peak (sounding) frequencies |
| (8.69), (8.70), (8.72) | $\delta\omega = -\frac{c^2}{2\omega_0N}\int S_0\frac{d}{dx}\left(\frac{\delta S}{S_0}\right)p_0\frac{dp_0}{dx}dx$, $N = \int S_0p_0^2dx$; local: $\delta\omega = \frac{c^2\Delta}{2\omega_0N}\left[\frac{d}{dx}\left(p_0\frac{dp_0}{dx}\right)\right]_{x_0}$ | Mode shift by a bore change | (8.72) assumes $S_0$ constant near $x_0$ |
| (8.75), (8.76) | $p(t) = \int_{-\infty}^tG(t-t')U(t')dt'$, $G = Z_0\delta(t) + \tilde G(t)$ | Impulse-response form | |
| (8.77), (8.78) | $r(\omega) = \frac{Z - Z_0}{Z + Z_0}$; $p(t) = Z_0U(t) + \int_0^\infty r(t')[Z_0U(t-t') + p(t-t')]dt'$ | Reflection function method (Schumacher) | |
| (8.80)-(8.86) | $r = -\delta(t - \tau)$, $\tau = 2L/c$; $p(t) = p(t - 2\tau)$ (cylinder, $c/4L$); $U(t) = U(t - \tau)$ (cone, $c/2L$) | Ideal cylinder and cone in the time domain | print error in (8.81), see Open questions |

## Concepts

| Term | Definition |
|---|---|
| Plane-wave mode $(0,0)$ | The only duct mode with net axial flow. It travels at all frequencies. |
| Cross-mode (higher mode) $(m,n)$ | A duct mode with $m$ nodal diameters and $n$ nodal circles in pressure. |
| Cutoff frequency $\omega_c$ | The lowest frequency at which a cross-mode travels, Eq. (8.8). |
| Evanescent mode | A mode below cutoff. It decays with distance and only changes the local flow. |
| Characteristic impedance $Z_0$ | $p/U$ of one traveling wave, $\rho c/S$ in a lossless tube. |
| Viscous and thermal boundary layer | Thin layers at the wall where the air has shear and heat exchange. |
| $r_v$, $r_t$ | Pipe radius divided by the viscous or thermal layer thickness. |
| Phase velocity $v$ | Speed of the wave phase in a lossy tube; less than $c$. |
| Attenuation coefficient $\alpha$ | Amplitude decay per metre (Np/m). |
| Complex wave number | $k = \omega/v - j\alpha$. It holds both effects of wall loss. |
| Load (terminating) impedance $Z_L$ | $p/U$ at the far end of a duct. |
| Input impedance $Z_{IN}$ | $p/U$ at the driven end. Its peaks and dips set the playing behavior. |
| Stopped pipe / ideally open pipe | $Z_L = \infty$ / $Z_L = 0$. |
| Radiation impedance $R + jX$ | The load that the outside air puts on an open end. |
| Flanged / unflanged end | Open end in a large baffle / open end of a thin-walled pipe in free space. |
| End correction $\Delta$ | Extra length that gives the open-end reactance: $X \approx Z_0k\Delta$. |
| Reflection cutoff | $ka \approx 2$. Below it the open end reflects most energy; above it most energy leaves. |
| Directivity index (DI) | On-axis intensity level minus the level of an isotropic source with the same power. |
| Impedance peak / admittance peak | Resonances for a pressure-controlled generator (reed, lips) / for a flow-controlled generator (jet). |
| Mode stretching | Small upward shift of high modes relative to a harmonic series. |
| Horn | A duct whose area changes along its length. |
| Webster equation | 1-D wave equation for a duct of changing area, Eq. (8.38). |
| Separable coordinates | Coordinates in which the Helmholtz equation splits into 1-D equations; 11 systems exist. |
| Horn function $F$ | $a''/a$. A local cutoff: waves travel where $k^2 > F$. |
| Flare constant $m$ | Rate of area growth in a Salmon horn; $F = m^2$. |
| Salmon family | Horns with constant $F$: exponential, catenoidal, conical (limit). |
| Truncated cone (frustum) | A cone without its tip. $x_1$, $x_2$ are the distances of its ends from the apex. |
| Bessel horn | $a = bx^{-\varepsilon}$. A model of brass bells. |
| Neumann function $N_\nu$ | Second Bessel solution; needed for joined segments and mouth radiation. |
| Tunneling | Leak of wave energy through a region where $k^2 < F$. |
| Compound horn | A bore made of joined segments of different types. |
| Bore perturbation | A small local change of area that shifts mode frequencies. |
| Plane-wave / spherical-wave approximation | Wavefronts taken as flat / as spherical caps centered on the local cone apex. |
| Transfer (chain) method | Cut the bore into short segments and carry $Z$ from the open end to the throat. |
| Impulse response $G(t)$ | Input pressure for a unit flow impulse; the transform of $Z(\omega)$. |
| Reflection function $r(t)$ | Transform of $r(\omega) = (Z - Z_0)/(Z + Z_0)$; the echo of a pulse seen from the throat. |
| Quarter-wave / half-wave resonator | Cylinder closed at the drive end ($c/4L$, odd harmonics) / complete cone ($c/2L$, all harmonics). |

## Figures

| Fig. | Shows | Can we compute it? |
|---|---|---|
| 8.1 | Pressure and transverse flow of modes (1,0), (2,0), (0,1) in a cross-section (p. 173) | yes: $\cos(m\phi)J_m(\pi q_{mn}r/a)$ from Eq. (8.6); flow from Eq. (8.9) |
| 8.2 | Flow lines along the duct for (0,0), (1,0), (0,1) above cutoff and (1,0), (0,1) below it (p. 175) | yes: Eqs. (8.6), (8.7), (8.9) at a frequency just above or below Eq. (8.8) |
| 8.3 | $\mathrm{Re}[Z_0/(\rho c/S)]$ against $r_v$, 0.1 to 100 (p. 176) | yes: Zwikker–Kosten model (not in the book); 16.9 at $r_v = 0.1$, 1.86 at 1, 1.037 at 10 (computed) |
| 8.4 | $\mathrm{Im}[-Z_0/(\rho c/S)]$ against $r_v$ (p. 177) | yes: same model; 1.54 at $r_v = 1$, 0.049 at 10 (computed) |
| 8.5 | $v/c$ against $r_v$ (p. 177) | yes: same model; 0.042 at $r_v = 0.1$, 0.394 at 1, 0.906 at 10 (computed) |
| 8.6 | $\alpha/f$ against $r_v$ (p. 178) | yes: same model with $c = 347.4$ m/s; 0.040 at $r_v = 1$, $2.10\times10^{-3}$ at 10 (computed) |
| 8.7 | $R$ and $X$ of a baffled piston (flanged pipe) against $ka$, 0.01 to 20 (p. 181) | yes: $1 - J_1(2ka)/ka$ and $\mathbf{H}_1(2ka)/ka$; series Eqs. (8.29), (8.30) only below $ka \approx 1$ |
| 8.8 | $R$ and $X$ of an unflanged pipe end against $ka$ (p. 182) | yes: Levine–Schwinger integrals (not in the book) |
| 8.9 | $\Delta/a$ of an unflanged pipe against $ka$, 0 to 3.8 (p. 182) | yes: Levine–Schwinger; 0.613 at 0, 0.527 at 1, 0.417 at 2, 0.308 at 3 (computed) |
| 8.10 | Polar patterns of an unflanged pipe for $ka$ = 0.5, 1, 1.5, 2, 3, 3.83 with DI values (p. 184) | yes, with work: Levine–Schwinger directivity (not in the book); DI values as checks |
| 8.11 | $\lvert Z_{IN}/Z_0\rvert$ to 2 kHz for open pipes, 1 m long, 2 cm and 10 cm diameter (p. 185) | yes: Eq. (8.35) form with Eqs. (8.14), (8.15) and an unflanged end; frequencies match; heights only roughly (Open questions) |
| 8.12 | Oblate spheroidal coordinates and a hyperboloid horn joined to a cylinder (p. 187) | yes: geometry only (coordinate lines) |
| 8.13 | Spherical-cap wavefront of area $S$ in a horn (p. 188) | no: schematic drawing |
| 8.14 | Radii of curvature $R_L$ and $R_T$ of a horn wall (p. 190) | no: schematic drawing; Eq. (8.43) gives the use |
| 8.15 | $Z_{IN}/Z_M$ to 1.3 kHz of a cone 1 m long, 1 cm to 10 cm diameter (p. 193) | yes: Eq. (8.51) or a conical chain with radiation; frequencies match; heights do not (Open questions) |
| 8.16 | Shape of a Bessel horn with $\varepsilon > 0$ (p. 194) | yes: $a = bx^{-\varepsilon}$; $\varepsilon$ and $b$ are not printed, so choose them |
| 8.17 | Horn function $F$ of a Bessel horn: (a) plane-wave, (b) spherical-wave (p. 195) | (a) yes: $F = \varepsilon(\varepsilon+1)/x^2$; (b) no: needs the Benade–Jansson spherical method, not given |
| 8.18 | First six peak frequencies of a cylinder-plus-cone horn against the conical fraction (p. 197) | yes: Eq. (8.63); dimensions not printed; a fit gives $L_1 + L_2 = 2.0$ m and mouth/throat radius ratio 17.5 at $c = 343$ m/s (computed) |

## Data worth encoding

Values printed in the chapter:
- Duct cutoffs (p. 174): $(1,0)$ at $1.84\,c/a$, $(2,0)$ at $3.05\,c/a$, $(0,1)$ at $3.80\,c/a$. Exact zeros of $J_m'$: 1.8412, 3.0542, 3.8317 (computed).
- Cross-modes need a diameter of more than about 2/3 of a wavelength (p. 174). Exact: $0.586\lambda$ for $(1,0)$ (computed).
- An evanescent mode far below cutoff decays by a factor $e$ in less than one radius (p. 174). Exact decay length at low frequency: $a/1.841 = 0.54a$ (computed).
- Eq. (8.12): $r_v = 632.8\,af^{1/2}$, temperature factor $-0.0029$ per K. Eq. (8.13): $r_t = 532.2\,af^{1/2}$, $-0.0031$ per K. Reference 300 K (27 °C).
- Eq. (8.14): $1.65\times10^{-3}$. Eq. (8.15): $3\times10^{-5}$ (with $a$ in m, $f$ in Hz, $\alpha$ in Np/m). $\gamma = 1.40$ (p. 178).
- Validity: $Z_0$ changes for $r_v < 10$; for $r_v < 1$, Re and Im of $Z_0$ are nearly equal and go as $r_v^{-1}$ (p. 176). Eqs. (8.14), (8.15) are good for $r_v > 10$ and usable to $r_v = 3$ (p. 177).
- $v$ clearly less than $c$ for $r_v < 10$; $\alpha > 1/\lambda$ for $r_v < 6$ (p. 177).
- Flanged series coefficients: $1/2$, $1/(2^2\cdot3) = 1/12$, $1/(2^2\cdot3^2\cdot4) = 1/144$ for $R$; $1/3$, $1/(3^2\cdot5) = 1/45$, $1/(3^2\cdot5^2\cdot7) = 1/1575$ for $X$ (Eqs. (8.29), (8.30)).
- End corrections: $8a/3\pi = 0.8488a \approx 0.85a$ flanged, Eq. (8.32); $0.61a$ unflanged, Eq. (8.33); about $0.6$ times the open-end radius for a narrow cone (p. 192).
- Unflanged versus flanged at $ka \ll 1$: $R \times 0.5$, $X \times 0.7$ (p. 181). Computed from Levine–Schwinger: 0.500 and 0.722.
- Reflection cutoff $ka = 2$; radiated power rises 6 dB per octave below it, flat above it (p. 183). $Z^{(F)} \approx Z_0$ for $ka > 2$ (p. 180).
- Fig. 8.10 (unflanged directivity index): $ka$ = 0.5, 1.0, 1.5, 2, 3, 3.83 gives DI = 1.1, 2.8, 4.8, 6.6, 9.6, 11.8 dB. Radial scale 40 dB.
- Lossy pipe extremes: $Z_0\coth\alpha L$ (peaks), $Z_0\tanh\alpha L$ (dips) (p. 185); neglect the change of $Z_0$ for $r_v > 10$ (p. 183).
- Fig. 8.11 geometry: $L = 1$ m, diameters 2 cm and 10 cm, open far end, range 0 to 2 kHz.
- Fig. 8.15 geometry: $L = 1$ m, throat diameter 1 cm, mouth diameter 10 cm; scale $Z_M = \rho c/S_1$. Then $x_1 = L/9 = 0.111$ m (computed).
- Separable coordinate systems for the Helmholtz equation: 11 (p. 187).
- Salmon parameters: $T = 1$ exponential, $T = 0$ catenoidal, $T = 1/mx_0$ with $m \to 0$ conical; cone apex at $-x_0$, half-angle $\tan^{-1}(a_0/x_0)$ (pp. 190-191).
- Bessel horn: $\varepsilon = 0$ cylinder, $\varepsilon = -1$ cone, $\varepsilon > 0$ flaring mouth (p. 194).
- Brass bores: nearly cylindrical for about half the length (p. 196). Fig. 8.18: a 50 % conical fraction gives nearly harmonic modes.
- Perturbation at $x_0 = 2L/3$ in an open-closed pipe: bracket $\cos(2\pi/3) = -0.5$ for mode 1 and $\cos 2\pi = +1$ for mode 2 (p. 199).
- Time domain: $\tau = 2L/c$; cylinder driven by a reed: $c/4L$; complete cone: $c/2L$ (pp. 202-203).
- Air density, viscosity, conductivity and $C_p$ are not printed. Use 300 K values in tests: $\rho = 1.177$ kg/m³, $\eta = 1.846\times10^{-5}$ Pa s, $\kappa = 0.0262$ W/(m K), $C_p = 1007$ J/(kg K), $c = 347.4$ m/s. These give 632.9 and 532.7 in Eqs. (8.12), (8.13) (computed).

Computed reference values (this check; scripts in the review notes):
- Eq. (8.14) constant: $\frac{1}{\sqrt2}\left(\frac{1}{632.8} + \frac{0.4}{532.2}\right) = 1.649\times10^{-3}$. Eq. (8.15) constant: $2\pi\cdot1.649\times10^{-3}/347.4 = 2.98\times10^{-5}$. Both agree with print.
- In terms of $r_v$: $\frac{1}{r_v\sqrt2} + \frac{\gamma-1}{r_t\sqrt2} = 1.043/r_v$, with $r_t/r_v = \sqrt{Pr} = 0.841$. Keefe (1984) gives 1.045.
- Zwikker–Kosten exact versus Eqs. (8.14), (8.15):

| $r_v$ | Re $Z_0$ | $-$Im $Z_0$ | $v/c$ exact | $v/c$ Eq. (8.14) | $\alpha/f$ exact (s/m) | $\alpha/f$ Eq. (8.15) |
|---|---|---|---|---|---|---|
| 0.1 | 16.92 | 16.89 | 0.0422 | (invalid) | 0.428 | 0.189 |
| 1 | 1.859 | 1.536 | 0.394 | (invalid) | 0.0399 | 0.0189 |
| 3 | 1.101 | 0.283 | 0.752 | 0.652 | $9.37\times10^{-3}$ | $6.29\times10^{-3}$ |
| 10 | 1.0367 | 0.0489 | 0.9062 | 0.8957 | $2.10\times10^{-3}$ | $1.89\times10^{-3}$ |
| 30 | 1.0123 | 0.0137 | 0.9664 | 0.9652 | $6.51\times10^{-4}$ | $6.29\times10^{-4}$ |
| 100 | 1.0037 | 0.0038 | 0.9897 | 0.9896 | $1.91\times10^{-4}$ | $1.89\times10^{-4}$ |

- $\alpha\lambda = 1$ at $r_v = 7.5$ (exact model) and at $r_v = 6.6$ (Eq. (8.15)).
- Low-$r_v$ limit: $Z_0 \to 1.69(1 - j)/r_v$ in units of $\rho c/S$; $v/c \to r_v/2.37$.
- Typical $r_v$: clarinet bore ($a = 7.5$ mm, 147 Hz) 58; trumpet bore ($a = 5.85$ mm, 233 Hz) 57; flute ($a = 9.5$ mm, 262 Hz) 97; tone hole ($a = 3$ mm, 200 Hz) 27. Main bores are in the range of Eqs. (8.14), (8.15).
- Flanged end (exact): $R/Z_0$, $X/Z_0$ = 0.0050, 0.0847 at $ka = 0.1$; 0.4233, 0.6468 at 1; 1.0330, 0.5349 at 2; 1.0922, 0.1594 at 3. $X$ maximum 0.693 at $ka = 1.32$; $R$ maximum 1.132 at $ka = 2.57$; $R = X$ at $ka = 1.377$.
- Series Eqs. (8.29), (8.30) with three terms: within 0.3 % up to $ka = 1$; at $ka = 1.5$, $X$ is 3.8 % high; at $ka = 2$, $R$ is 7.6 % and $X$ 34 % high.
- Unflanged end (Levine–Schwinger), $ka$: $\lvert R\rvert$, $\Delta/a$, $R/Z_0$, $X/Z_0$:

| $ka$ | $\lvert R\rvert$ | $\Delta/a$ | $R/Z_0$ | $X/Z_0$ |
|---|---|---|---|---|
| 0 | 1 | 0.6133 | 0 | 0 |
| 0.1 | 0.9951 | 0.611 | 0.00248 | 0.0612 |
| 0.5 | 0.8964 | 0.582 | 0.0595 | 0.298 |
| 1.0 | 0.6951 | 0.527 | 0.238 | 0.558 |
| 1.5 | 0.5008 | 0.471 | 0.532 | 0.703 |
| 2.0 | 0.3462 | 0.417 | 0.836 | 0.655 |
| 2.5 | 0.2332 | 0.364 | 1.006 | 0.481 |
| 3.0 | 0.1543 | 0.308 | 1.040 | 0.316 |
| 3.5 | 0.1009 | 0.242 | 1.005 | 0.203 |

- Unflanged: $\lvert R\rvert = 0.5$ at $ka = 1.50$; $X$ maximum 0.710 at $ka = 1.62$; $R$ maximum 1.040 at $ka = 2.93$; $R = X$ at $ka = 1.76$. Low $ka$: $\lvert R\rvert \approx e^{-(ka)^2/2}$.
- Fig. 8.11 model (300 K, Eqs. (8.14), (8.15), Levine–Schwinger end), first peaks and dips of $\lvert Z_{IN}/Z_0\rvert$:
  - 2 cm pipe: peaks 84.8 Hz (36.1), 256.3 Hz (20.6), 428.1 Hz (15.7), 1978 Hz (6.2); first dip 170.5 Hz (0.039).
  - 10 cm pipe: peaks 84.0 Hz (140), 252.4 Hz (45), 421.0 Hz (22), 1952 Hz (2.3); first dip 168.0 Hz (0.0135).
  - Eq. (8.35) alone ($Z_L = 0$): first peak $\coth\alpha L$ = 35.8 (2 cm), 179 (10 cm). Exact Zwikker–Kosten loss: 36.0 at 84.80 Hz (2 cm).
  - Stretch of the 12th peak relative to $(2n-1)f_1$: +25 cents (2 cm), +19 cents (10 cm).
- Fig. 8.15 (Eq. (8.55), $Z_L = 0$, lossless): $kL$ = 2.836, 5.717, 8.659, 11.653, 14.687 for peaks 1-5; 154.8, 312.1, 472.7, 636.2, 801.8 Hz at $c = 343$ m/s. Zeros: $171.5n$ Hz; $166.4n$ Hz with $0.6133a_2$ added.
- Fig. 8.18 (Eq. (8.63), fitted $L_1 + L_2 = 2.0$ m, ratio 17.5, $c = 343$ m/s): cylinder end 42.9, 128.7, 214.4, 300.2, 386.0, 471.8 Hz; at 0.5 and at 1.0: 80.9, 162.1, 243.8, 326.0, 408.7, 492.0 Hz. RMS error to the figure 1.2 %.
- Perturbation, Eq. (8.72) for a cylinder: $\delta\omega/\omega_0 = (\Delta V/V)\cos 2kx_0$, with $x_0$ from the open end (derived from Eqs. (8.70), (8.72)).
- Reflection function of an open pipe ($L = 1$ m, $a = 1$ cm, 300 K, 44.1 kHz): area $\int r\,dt = -1.0000$; minimum at 5.78 ms; $2L/c = 5.76$ ms; $2(L + 0.61a)/c = 5.79$ ms.

## Experiments and playgrounds

Each playground uses the Rust core through WASM. Impedance plots use log scales, as in the book. Sound uses the AudioWorklet.
Until Chapter 13 adds a reed or a jet, the bore sounds by an impulse, noise or a click train through `bore::Reflection`.

| Idea | Learner changes | Learner sees | Learner hears | Engine part | Check |
|---|---|---|---|---|---|
| Duct modes | Mode $(m,n)$, frequency relative to cutoff, radius | Pressure map of the section; flow lines along the duct; decay length below cutoff | A source in a wide duct: high frequencies above cutoff get through, below cutoff only the plane wave | `bore::DuctModes`, `viz::Field2d` | Eqs. (8.6)-(8.9); Figs. 8.1, 8.2; cutoffs 1.841, 3.054, 3.832 $c/a$ |
| Narrow or wide tube | Radius $a$, frequency, temperature | $r_v$, $v/c$, $\alpha$; the four curves of Figs. 8.3-8.6 with a marker; book formula against exact model | A click after 1, 10 and 50 m of tube: duller and weaker in a narrow tube | `acoustics::Air`, `bore::Loss` | Eqs. (8.10)-(8.15); Figs. 8.3-8.6; table above |
| Pipe impedance lab | Length, radius, far end (open, stopped, flanged, unflanged), loss model on or off | $\lvert Z_{IN}\rvert$ and admittance; peaks in Hz and cents from harmonic | Impulse response of the pipe; a narrow pipe rings longer in the bass, a wide pipe loses its treble | `bore::Tmm`, `bore::Radiation`, `bore::Resonances` | Eqs. (8.23)-(8.27), (8.35); Fig. 8.11 peak table |
| Open end | $ka$; flanged or unflanged | $R$, $X$, $\lvert R\rvert$ and $\Delta/a$ against $ka$; reflected pulse | A pulse echo from the open end: it becomes weaker and smoother as $ka$ grows | `bore::Radiation` | Eqs. (8.29)-(8.33); Figs. 8.7-8.9; Levine–Schwinger table |
| Bell directivity | $ka$, listener angle | Polar plot and DI | Off-axis listener loses the treble at high $ka$ | `radiation::PipeEnd` | Eq. (8.34); Fig. 8.10 DI values |
| Horn function | Profile type (exponential, catenoidal, Bessel, cone), flare $m$ or $\varepsilon$, frequency | $a(x)$, $F(x)$ and the line $k^2$; the region where the wave decays | Noise through an exponential horn: a clear low cutoff at $mc/2\pi$ | `bore::Profile`, `bore::Webster` | Eqs. (8.41)-(8.50); Figs. 8.14, 8.16, 8.17(a) |
| Cylinder or cone | Shape (cylinder, cone), apex distance $x_1$, drive end | $Z_{IN}$ peaks; ratio of peaks; $p(t)$ of a click | Closed cylinder: odd harmonics (hollow); cone: all harmonics | `bore::Tmm`, `bore::Reflection` | Eqs. (8.53)-(8.57), (8.85), (8.86); Fig. 8.15 |
| Compound horn | Conical fraction $L_1/(L_1 + L_2)$ | Peak frequencies against the fraction; inharmonicity in cents | A chord of the first six peak frequencies; it becomes harmonic near 0.5 | `bore::Tmm`, `bore::Resonances` | Eq. (8.63); Fig. 8.18 |
| Bore tuning by bumps | Position and size of a bulge or a constriction | $\delta f$ per mode from Eq. (8.72) and from the full model | Modes 1 and 2 as tones; the interval changes | `bore::Perturbation`, `bore::Tmm` | Eq. (8.72); $x_0 = 2L/3$ gives $-0.5$, $+1$ (p. 199) |
| Echo train | Length, end type, losses | $r(t)$ and $G(t)$ side by side; the length of each | The click train of a pipe; a periodic tone from Eq. (8.85) | `bore::Reflection` | Eqs. (8.77)-(8.86); $\int r\,dt = -1$ |

## Engine parts this chapter needs

Shared rules for all parts:
- Keep one Rust core with `f64` state. Export it through plain C-ABI functions to WASM for the AudioWorklet, and through PyO3 for the marimo notebooks (ADR 0002).
- Use the existing `C64` type with the book's time factor $e^{j\omega t}$. A wave toward $+x$ is $e^{-jkx}$ with $k = \omega/v - j\alpha$.
- Use acoustic impedance $p/U$ in Pa s/m³ everywhere. Store $Z/Z_0$ only for plots.
- Give each part a frequency-domain function for notebooks and tests. Give audio parts `process(block)` with no allocation.

Transfer matrices for `bore::Tmm` (standard forms, my notation; $[p_1, U_1]^T = M[p_2, U_2]^T$, input side 1):
- Cylinder, length $L$, propagation $\Gamma = jk$ (complex), characteristic impedance $Z_c$:
  $M = \begin{pmatrix}\cosh\Gamma L & Z_c\sinh\Gamma L\\ \sinh\Gamma L/Z_c & \cosh\Gamma L\end{pmatrix}$. With $Z_L$ it gives Eq. (8.23); with $Z_L = 0$ it gives Eq. (8.35).
- Cone frustum, apex distances $x_1$, $x_2$, $L = x_2 - x_1$, areas $S_1$, $S_2$ (lossless):
  $A = \frac{x_2}{x_1}\cos kL - \frac{\sin kL}{kx_1}$, $B = j\frac{\rho c}{\sqrt{S_1S_2}}\sin kL$,
  $C = j\frac{\sqrt{S_1S_2}}{\rho c}\left[\left(1 + \frac{1}{k^2x_1x_2}\right)\sin kL - \frac{L}{kx_1x_2}\cos kL\right]$, $D = \frac{x_1}{x_2}\cos kL + \frac{\sin kL}{kx_2}$.
  $AD - BC = 1$. This matrix reproduces Eq. (8.51) for any $Z_L$ to round-off (checked). A tapering cone has $L < 0$.

| Part | Inputs | Outputs | Numerical method | Validation target |
|---|---|---|---|---|
| `acoustics::Air` | Temperature, static pressure, humidity | $c$, $\rho$, $\eta$, $\kappa$, $C_p$, $\gamma$, Pr; $r_v(a,f)$, $r_t(a,f)$; boundary-layer thicknesses | Ideal gas; Sutherland laws for $\eta$ and $\kappa$; $r_t = r_v\sqrt{Pr}$ | Eqs. (8.12), (8.13) at 300 K: 632.8 and 532.2 within 0.2 % (model gives 632.9, 532.7); slopes $-0.0029$ and $-0.0031$ per K within $10^{-4}$; Chapter 6 Eq. (6.44) $\delta_v = a/r_v$ |
| `bore::Profile` | Segments: cylinder $(L, a)$, cone $(L, a_1, a_2)$; or radius samples; later side holes | Segment list; $a(x)$, $S(x)$, volume; horn function $F(x)$ | Exact geometry; $F = a''/a$ from the analytic shape or by finite differences | Salmon $F = m^2$; Bessel $F = \varepsilon(\varepsilon+1)/x^2$; cone $F = 0$ (Eqs. (8.44)-(8.50), (8.58)) |
| `bore::Loss` | $a$, $\omega$, `Air`, model: `None`, `Book` (Eqs. (8.14), (8.15)), `Keefe`, `ZwikkerKosten` | $\Gamma(\omega)$, $Z_c(\omega)$ | `ZwikkerKosten`: $\Gamma = jk\sqrt{\frac{1 + (\gamma-1)F_t}{1 - F_v}}$, $Z_c = \frac{\rho c/S}{\sqrt{(1 - F_v)(1 + (\gamma-1)F_t)}}$, $F(x) = \frac{2J_1(xe^{-j\pi/4})}{xe^{-j\pi/4}J_0(xe^{-j\pi/4})}$; `Keefe`: series in $1/r_v$ for real time | Table of computed values above (Figs. 8.3-8.6); `Book` equals Eqs. (8.14), (8.15) to round-off; `ZwikkerKosten` tends to `Book` as $r_v \to \infty$ (at $r_v = 100$: $v$ within 0.01 %, $\alpha$ within 1.1 %); $\alpha\lambda = 1$ at $r_v = 7.5$ |
| `bore::Tmm` | `Profile`, `Loss`, load $Z_L(\omega)$, $\omega$ grid | $Z_{IN}(\omega)$; $p(x)$, $U(x)$ along the bore; $r(\omega)$ | Matrices above; per short segment use the mean radius for loss; chain from the open end to the throat (Section 8.11) | Cylinder equals Eq. (8.23); cone equals Eq. (8.51); exponential horn from many short cones converges to Eq. (8.52) (both closed forms checked here against a direct solution to $10^{-15}$); Eqs. (8.24)-(8.27), (8.53), (8.56) limits; $\det M = 1$ |
| `bore::Radiation` | $a$, $\omega$, type: closed, ideal open, flanged, unflanged | $Z_L = R + jX$; $\lvert R\rvert$; end correction $\Delta(ka)$ | Flanged: $J_1$ and Struve $\mathbf{H}_1$ (shared with `radiation::BaffledPiston` of Chapter 7). Unflanged: Levine–Schwinger integrals tabulated once, or a rational fit (for example Silva et al., 2009) for real time | $\Delta^{(F)}/a \to 0.8488$; $\Delta^{(0)}/a \to 0.6133$; Levine–Schwinger table above within 0.5 %; Figs. 8.7-8.9 shapes; low-$ka$ ratios 0.500 and 0.722 (book 0.5, 0.7) |
| `radiation::PipeEnd` (directivity) | $ka$, angle, flanged or unflanged | Far-field intensity pattern, DI, radiated power | Flanged: Eq. (8.34). Unflanged: Levine–Schwinger far field | DI = 1.1, 2.8, 4.8, 6.6, 9.6, 11.8 dB at $ka$ = 0.5, 1, 1.5, 2, 3, 3.83 (Fig. 8.10), within 0.3 dB; radiated power $\frac{1}{2}R\lvert U\rvert^2$ |
| `bore::Resonances` | $Z_{IN}(\omega)$ function | Peak and dip frequencies, heights, $Q$; cents from a harmonic series | Coarse grid, then a Brent or parabolic refinement; or complex roots of $1/Z_{IN}$ | Fig. 8.11 model table above (peaks, dips, stretch); Eq. (8.55) roots $kL$ = 2.836, 5.717, ...; Eq. (8.63) roots for Fig. 8.18; Eq. (8.35) peak $\coth\alpha L$ = 35.8 |
| `bore::Perturbation` | `Profile`, mode $n$, $\delta S(x)$ | $\delta\omega$ per mode | Eq. (8.69) with $p_0$ from `bore::Tmm`; general local form $\delta\omega = \frac{c^2\Delta}{2\omega_0NS_0(x_0)}\left[\frac{d}{dx}(S_0p_0p_0')\right]_{x_0}$ (from Eq. (8.69) by parts) | Against `bore::Tmm` with a 1 % area step over 2 mm at $x_0 = 2L/3$: ratios 1.005 (mode 1) and 0.990 (mode 2), so within 1 %; signs of p. 199 |
| `bore::Webster` (cross-check) | $S(x)$, $\omega$, end condition | $p(x)$, $U(x)$, $Z_{IN}$ | Integrate $p' = -j\omega\rho U/S$, $U' = -j\omega Sp/(\rho c^2)$ with RK4 on a fine grid | Equals `bore::Tmm` for cones to $10^{-8}$; Eqs. (8.47), (8.60) for exponential and Bessel horns |
| `bore::Reflection` | `bore::Tmm` result, sample rate | $r(t)$, $G(t)$; real-time engine for Eq. (8.78) | $r(\omega)$ on a fine grid, inverse FFT with a smooth low-pass window; for audio: partitioned convolution, or a digital waveguide with a delay $2L/c$ and fitted loss and end filters | $\int r\,dt = r(0) = -1$ for an open end; onset near $2(L + 0.61a)/c$ (5.79 ms for 1 m at 300 K); precursor below 0.2 % of the peak; $p(t)$ of Eq. (8.78) equals the inverse FFT of $Z(\omega)U(\omega)$; Eqs. (8.85), (8.86) periods $4L/c$ and $2L/c$ |
| `bore::DuctModes` (display only) | $a$, $(m,n)$, $\omega$ | Mode shape, $k_{mn}$, cutoff, decay length | Closed form Eqs. (8.6)-(8.9) | Cutoffs 1.8412, 3.0542, 3.8317 $c/a$; Figs. 8.1, 8.2 |

Modern refinements to note in the code (the book uses older forms):
- Wall loss: Eqs. (8.14), (8.15) are first order in $1/r_v$. The Zwikker–Kosten model (exact for a rigid cylinder) and Keefe's (1984) series add higher terms. At $r_v = 10$ the book $\alpha$ is 10 % low and $v$ is 1.2 % low (about 20 cents). Kergomard (1981) treats horns.
- Radiation: Eqs. (8.29), (8.30) assume a flat piston in a flange. The exact flanged-pipe end correction is about $0.8216a$ (Norris and Sheng, 1989; check before use). For the unflanged pipe, use the Levine–Schwinger result (0.6133a) or a published fit to it.
- Horns: the 1-D models fail for strong flare. Multimodal or finite-element models handle bells; the Benade–Jansson spherical method is between the two.
- Time domain: Schumacher's method is the base of later work (McIntyre, Schumacher and Woodhouse, 1983; waveguide models).

## Links to other chapters

- Chapter 2, Sections 2.11 (Driven String: Impedance) and 2.12 (Motion of the End Supports): the same load-impedance algebra, applied to a string.
- Chapter 6, Sections 6.1, 6.2 and 6.5: $Z_0 = \rho c/S$ (Eq. (6.46)); boundary layers (Eq. (6.44), $\delta_v = a/r_v$); end corrections (Eq. (6.51), 0.62a and 0.85a); spherical waves (Eqs. (6.26), (6.27)) for cones and for Eq. (8.86).
- Chapter 7, Section 7.6: piston beam (Eq. (7.30)) and impedance (Eqs. (7.32)-(7.34)); Eqs. (8.29), (8.30), (8.34) repeat them for a pipe.
- Chapter 13 (Sound Generation by Reed and Lip Vibrations), Sections 13.4 (Reed Generators Coupled to Horns) and 13.6 (Time-Domain Approach): the generators that drive these bores.
- Chapter 14 (Lip-Driven Brass Instruments), Sections 14.2 (Horn Profiles), 14.4 (Radiation), 14.8 (Input Impedance Curves): Bessel bells, compound horns, measured $Z_{IN}$.
- Chapter 15 (Woodwind Reed Instruments), Sections 15.1 (Woodwind Bore Shapes), 15.2 (Finger Holes), 15.3 (Impedance Curves): cones, tone holes, narrow tubes with large wall loss.
- Chapter 16 (Flutes and Flue Organ Pipes), Section 16.3 (Jet-Resonator Interaction): admittance peaks of open pipes.
- Chapter 17 (Pipe Organs), Sections 17.3, 17.4 and 17.7: cylindrical and conical ranks, stopped pipes, end shapes, radiation from flue pipes.

## Open questions

1. Eq. (8.57) prints $k_1x_1$. From $k(L - \theta_2) = n\pi$ with $L = x_2 - x_1$ the term is $kx_1$. The review marks this "as printed".
2. Eq. (8.71) prints $\delta S(y)$. It must be $\delta S(x)$. The review marks this "as printed".
3. Eq. (8.81) prints $e^{-j\omega L/c}$. Eq. (8.80) gives $e^{-2j\omega L/c}$, and only that gives $\tau = 2L/c$. The result $-\delta(t - \tau)$ also needs $1/2\pi$. Eqs. (8.73), (8.74) have no $1/2\pi$. The engine must fix one Fourier convention and test it with $\int r\,dt = -1$.
4. The $(0,1)$ cutoff on p. 174 is $3.80\,c/a$. The first zero of $J_0' = -J_1$ is 3.8317. Use 3.8317.
5. P. 174 calls a factor $e$ "about 10 dB". A factor $e$ in amplitude is 8.7 dB.
6. P. 177: $\alpha > 1/\lambda$ for $r_v < 6$. Eq. (8.15) gives 6.6 and the exact model gives 7.5. Treat 6 as a rough value.
7. Eq. (8.14) is linear in $1/r_v$. The form $v = c/(1 + 1.045/r_v)$ is much closer to the exact model (0.9054 against 0.9062 at $r_v = 10$; Eq. (8.14) gives 0.8957). Tuning tests must use `ZwikkerKosten` or `Keefe`.
8. Fig. 8.11 heights do not fully agree with a modern model. For the 2 cm pipe the first three peaks agree (36, 21, 16 against about 35, 20, 15). Near 2 kHz the figure shows about 9; the model gives 6.2 (7.5 without radiation). For the 10 cm pipe, peaks 2 to 4 in the figure are 1.5 to 4 times the model values (about 200, 45, 20 against 45, 22, 13); above 1.5 kHz they agree. The book does not state its radiation model. Use the figure for frequencies, and for heights below 500 Hz only.
9. Fig. 8.15 heights do not follow any simple model: they rise to the third peak (about 40) and then fall. Lossless with radiation gives 16.8, 14.4, 11.1, ...; lossy with radiation gives 3.6, 5.5, 5.8, .... The figure was probably sampled on a coarse frequency grid. The extreme frequencies agree within 2 %.
10. Mode stretching (p. 186): the text gives the end correction as the cause and says the wide pipe stretches more. With the dispersion of Eq. (8.14) included, the narrow pipe stretches more (+25 against +19 cents at the 12th peak). Check this with measured data before a test depends on it.
11. Fig. 8.18 has no printed dimensions. A fit gives $L_1 + L_2 = 2.0$ m and $a_2/a_1 = 17.5$ ($c = 343$ m/s). In this lossless model with $Z_L = 0$, a cylinder of length $L$ plus a cone of length $L$ has exactly the peaks of a full cone of length $2L$ with the same end ratio (from Eq. (8.63) by trigonometry). So the curves at fractions 0.5 and 1.0 meet. The figure agrees within reading error.
12. Eq. (8.72) holds only where $S_0$ is constant. For a horn, use the general local form in `bore::Perturbation` (derived from Eq. (8.69)).
13. Eq. (8.35) keeps $Z_0$ real. At $r_v = 10$, Im $Z_0$ is already $-0.049\,\rho c/S$. Finger holes and narrow leadpipes need the complex $Z_c$.
14. Lossy cones: the book does not say how to add loss to Eq. (8.51). `bore::Tmm` uses the complex $k$ in the trigonometric terms. Decide by test whether the $1/(kx)$ terms also take the complex $k$; the difference is second order.
15. End-correction constants differ: 0.61a here, 0.62a in Chapter 6, 0.6133a (Levine–Schwinger). Use 0.6133a in the engine. For the flanged pipe, the book's $0.85a$ is the piston value; the exact pipe value is lower (about 0.82a).
16. Fig. 8.10 needs the Levine–Schwinger far field, which the chapter does not give. Find the formula in Levine and Schwinger (1948) before `radiation::PipeEnd` is built.
17. Fig. 8.17(b) and the spherical-wave horn function need the Benade–Jansson method (1974). The chapter gives only the idea.
18. Naming: this request names `acoustics::Air`; the Chapter 6 summary proposes `air::Medium` for the same role. Use one name in all summaries.
19. P. 192 compares the peaks of a nearly complete cone ($kx_2 \approx n\pi$) with an open cylinder of length $x_2/2$. The condition $kx_2 = n\pi$ gives $nc/2x_2$: the resonances of a cylinder of length $x_2$ open at both ends. Use $kx_2 = n\pi$ as the test.
20. Bessel horn coordinates: $x$ is measured from the mouth, and the bore lies at $x > 0$. `bore::Profile` must convert this to its own axis (input at $x = 0$).
