---
chapter: 7
title: "Sound Radiation"
---
# Chapter 7 summary: Sound Radiation

## Overview

Chapter 6 described sound waves. This chapter describes how a vibrating body makes them.
It starts with ideal point sources: the monopole, the dipole and two types of quadrupole. Each step up this series multiplies the far pressure by one more factor $k$, so low-frequency efficiency falls fast.
Pairs and lines of point sources show interference. Sources less than about half a wavelength apart add their pressures; sources farther apart add their powers.
A pulsating sphere gives the radiation load on a volume source: a resistance (energy loss) and a mass of moving air.
A thin vibrating cylinder is a line dipole. This is why strings radiate almost no sound directly.
A plane source in an infinite baffle gives the Rayleigh integral. For a rigid circular piston it gives the $2J_1(x)/x$ beam and the radiation impedance $\rho c S(A + jB)$.
The chapter ends with real instruments without a large baffle: timpani, piano, cymbals, gongs and bells.
These results explain why the body of an instrument, not the string, makes the sound, and why plate modes with many nodal lines radiate weakly.

## Sections

### Introduction (p. 156)
- Chapter 6 treated waves in tubes and cavities. This chapter treats the opposite problem: how a vibrating solid makes a sound wave.
- The order is: multipole sources, vibrating cylinders (strings), then large flat bodies (plates and membranes).
- Radiation from the air columns of wind instruments comes in Chapter 8.

### 7.1. Simple Multipole Sources (p. 156)
- A monopole is a pulsating sphere with a radius that goes to zero. Its strength is the volume flow amplitude $Q$, Eq. (7.1).
- The spherical wave of Chapter 6, Eqs. (7.2) and (7.3), matched at the surface, gives the monopole pressure, Eq. (7.4). For $ka \ll 1$ the result does not depend on $a$.
- For a constant $Q$, monopole power grows as $\omega^2$, Eq. (7.5).
- A dipole is two opposite monopoles at a small spacing $dz$ (Fig. 7.1), with moment $\mu = Q\,dz$. Its field is the $z$ derivative of the monopole field, Eq. (7.7).
- Dipole power grows as $\omega^4$, Eq. (7.8). The pattern is $\cos\theta$, so the sound goes mostly along the axis.
- A mirror image with a sign change makes a dipole from a monopole. A second mirror makes an axial quadrupole (four poles on a line) or a lateral quadrupole (four poles on a square) (Fig. 7.2).
- A sphere that changes between a prolate and an oblate shape is a quadrupole.
- The far fields of the series grow as $k$, $k^2$ and $k^3$, Eqs. (7.9)-(7.11). Each order adds an angle factor and decreases the efficiency at low frequency.

### 7.2. Pairs of Point Sources (p. 159)
- Two monopoles at spacing $d$, of the same or opposite sign (Fig. 7.3), give the far pressure of Eq. (7.12).
- The intensity pattern is $\cos^2$ (same sign) or $\sin^2$ (opposite sign) of $\frac{1}{2}kd\cos\theta$, Eq. (7.13). For large $kd$ it has many zeros.
- The total power is simple, Eq. (7.14): $P/P_0 = 2(1 \pm \sin kd/kd)$ (Fig. 7.4).
- For $kd \ll 1$, the pair gives 4 times (same sign) or zero times (opposite sign) the power of one source. The pressures add (coherent sum).
- For $kd > 3$, the pair gives about 2 times the power of one source for any phase. The powers add (incoherent sum). This rule applies to any two sources.

### 7.3. Arrays of Point Sources (p. 161)
- A line of $2N$ equal sources at spacing $d$ is a model for finger holes and for plates divided by nodal lines, Eqs. (7.15) and (7.16).
- Closed sums give the co-phase pattern, Eq. (7.17), and the alternating-phase (antiphase) pattern, Eq. (7.18).
- A co-phase line has a main lobe at $\theta = 90°$ with height $2N$ and width about $\lambda/Nd$ (Fig. 7.5(a)).
- When $kd > 2\pi$, the co-phase line adds lobes on cones at the angles of Eq. (7.19) (Fig. 7.5(b)).
- An antiphase line with $kd < \pi$ radiates about as much as one source. The air flows in closed loops between neighbors.
- When $kd > \pi$, the antiphase line radiates on cones at the angles of Eq. (7.20) (Fig. 7.5(c)). The total power is then about the sum of the single-source powers.
- A 2-D grid of antiphase cells behaves in the same way. Free plate modes of instruments are nearly always in the weak case, because bending waves are slower than sound in air. Bells are the exception.

### 7.4. Radiation from a Spherical Source (p. 163)
- When a pulsating volume (for example a closed drum) is small relative to the wavelength, its shape has little effect. The pulsating sphere is then a good model.
- Eq. (7.21) gives the pressure for all $ka$. Eq. (7.22) gives the power, with the limits Eq. (7.23) for $ka \gg 1$ and Eq. (7.24) for $ka \ll 1$.
- For a fixed surface velocity, the power per unit area grows as $(ka)^2$ and then stays constant. Most instruments work at $ka < 1$, so a larger body radiates better.
- The air load on the surface is $F = (R_m + jX_m)u$, Eq. (7.25) (Fig. 7.6). $R_m$ is the radiation resistance. $X_m$ is the mass of air that moves with the surface.
- $R_m$ grows as $(ka)^2$ up to $\rho c S$. $X_m$ grows as $ka$ below $ka = 1$ and falls as $(ka)^{-1}$ above it.
- The acoustic $R$ and $X$ of Chapter 6 are the mechanical values divided by $S^2$.

### 7.5. Line Sources (p. 165)
- A vibrating string is modeled as an infinite cylinder of radius $a$ that moves sideways. This is a line dipole.
- For $ka \ll 1$, the intensity falls as $1/r$ (cylindrical waves), Eq. (7.26). The power per unit length is Eq. (7.27). Both grow as $\omega^3 a^4$.
- For real string diameters and frequencies, direct radiation is very small.
- In higher string modes, neighboring segments move in antiphase and are closer than half a wavelength in air. This cancels even more sound (Section 7.3).
- Direct radiation from a cylinder is important only for large radii, for example the tubes of tubular bells.

### 7.6. Radiation from a Plane Source in a Baffle (p. 166)
- No instrument is a plane source in an infinite baffle. But this case has a simple general solution, and a finite enclosure changes the result only by a moderate amount.
- Each area element $dS$ is a monopole of strength $u\,dS$. The baffle doubles its pressure, because the sound goes into the half-space ($2\pi$) only, Eq. (7.28) (Fig. 7.7).
- The far field is a 2-D spatial Fourier transform of the normal velocity $u(\mathbf{r}')$, Eq. (7.29). This is Rayleigh's result.
- A rigid circular piston gives the directivity factor $2J_1(ka\sin\theta)/(ka\sin\theta)$, Eq. (7.30). For $ka \ll 1$ the half-space pattern is uniform.
- The main beam ends at $ka\sin\theta = 3.83$, Eq. (7.31). Above $ka \approx 4$ the beam width decreases nearly as $1/ka$. The first side lobe is about 18 dB down.
- The force on the piston is $\rho c S u(A + jB)$, Eqs. (7.32)-(7.34). $A$ and $B$ have the same limits as the sphere load of Eq. (7.25). Chapter 8 gives the exact forms.
- A membrane mode is not a rigid piston. Only the axisymmetric $J_0$ modes have a net volume flow, so only they have a monopole part. Modes with nodal diameters radiate much less.
- A plate with nodal lines acts as an antiphase array. Only the uncancelled cells near the center and the edges radiate.
- A plate radiates strong beams only when its bending wave speed is more than $c$. At 1 kHz this needs a steel plate about 10 mm thick (p. 168).
- A point force on a plate also excites modes far below the drive frequency. Their nodal lines are far apart, so they radiate well. This makes the response of a large forced plate (a piano soundboard) smoother.

### 7.7. Unbaffled Radiators (p. 169)
- Real instruments have no large baffle. Timpani close one side of the membrane. The piano case partly separates the two sides of the soundboard. Cymbals, gongs and bells have no baffle.
- A one-sided radiator without a baffle sends sound into $4\pi$, not $2\pi$. At $ka > 4$ the sound goes forward in a beam, so little changes.
- At $ka < 1$ the radiation resistance halves, so the power falls by 3 dB. The forward intensity falls by 6 dB.
- A wall behind the player gives back 3 dB in the bass. A near floor reflection gives 3 dB more.
- The two sides of a piano soundboard move in antiphase. A path of about 2 m between them limits the cancellation to frequencies below about 70 Hz.
- A flat radiator open on both sides (cymbal, tam-tam) is a dipole at low frequencies. Its resistance per side follows Eq. (7.35).
- Less radiation also means less radiation damping, so the sound decays more slowly.
- In a bell, the inside and the outside of the shell do not cancel. A mode that looks like a quadrupole can change the inside volume and make an inside-to-outside dipole. Chapter 21 continues this topic.

## Key equations

| Eq. | Equation | Meaning | Symbols |
|---|---|---|---|
| (7.4) | $p(r) = \frac{j\omega\rho}{4\pi r}Qe^{-jkr}$ | Monopole pressure | $Q$ volume flow amplitude; $k = \omega/c$; time factor $e^{j\omega t}$ |
| (7.5) | $P = \frac{\omega^2\rho Q^2}{8\pi c}$ | Monopole power | $\rho$ air density, $c$ sound speed |
| (7.7) | $p = \frac{\omega^2\rho}{4\pi c r}\left(1 + \frac{1}{jkr}\right)e^{-jkr}\mu\cos\theta$ | Dipole pressure, near and far field | $\mu = Q\,dz$ dipole moment; sign: see Open questions |
| (7.8) | $P = \frac{\omega^4\rho\mu^2}{24\pi c^3}$ | Dipole power | |
| (7.9)-(7.11) | $p_m = jk\frac{\rho cQ}{4\pi r}e^{-jkr}$, $p_d = -k^2\frac{\rho cQ\,dz}{4\pi r}\cos(r,z)e^{-jkr}$, $p_q = -jk^3\frac{\rho cQ\,dz\,dx}{4\pi r}\cos(r,z)\cos(r,x)e^{-jkr}$ | Far fields of monopole, dipole, lateral quadrupole | $\cos(r,z)$ direction cosine; axial quadrupole: $x \to z$ |
| (7.13) | $\lvert p\rvert^2 = \left(\frac{\omega\rho Q}{2\pi r}\right)^2\left[\cos^2; \sin^2\right]\left(\tfrac{1}{2}kd\cos\theta\right)$ | Intensity pattern of a source pair | $d$ spacing; $\cos^2$ same sign, $\sin^2$ opposite sign |
| (7.14) | $P = \frac{\omega^2\rho Q^2}{4\pi c}\left[1 \pm \frac{\sin kd}{kd}\right]$ | Power of a source pair | $P/P_0 = 2(1 \pm \sin kd/kd)$ |
| (7.17) | $p_+ \approx \frac{j\omega\rho Q}{4\pi r}e^{-jkr}\frac{\sin(Nkd\cos\theta)}{\sin(\frac{1}{2}kd\cos\theta)}$ | Co-phase line of $2N$ sources | |
| (7.18) | $p_- \approx \frac{j\omega\rho Q}{4\pi r}e^{-jkr}\frac{(-1)^N\sin(Nkd\cos\theta)}{\cos(\frac{1}{2}kd\cos\theta)}$ | Antiphase line of $2N$ sources | a factor $j$ is missing in print (phase only) |
| (7.19), (7.20) | $\theta^* = \cos^{-1}\frac{2n\pi}{kd}$; $\theta^* = \cos^{-1}\frac{(2n-1)\pi}{kd}$ | Cone angles of extra lobes (co-phase; antiphase) | $n = 1, 2, \ldots$ |
| (7.21) | $p(r) = \frac{j\rho cka^2u}{r}\frac{1 - jka}{1 + k^2a^2}e^{-jk(r-a)}$ | Pulsating sphere pressure, all $ka$ | $a$ radius, $u$ surface velocity |
| (7.22)-(7.24) | $P = \frac{2\pi\rho ck^2a^4u^2}{1 + k^2a^2}$ | Pulsating sphere power | $\to 2\pi\rho ca^2u^2$ ($ka \gg 1$); $\to 2\pi\rho c(ka)^2a^2u^2$ ($ka \ll 1$) |
| (7.25) | $F = \rho cS\frac{k^2a^2 + jka}{1 + k^2a^2}u = (R_m + jX_m)u$ | Radiation load on a sphere | $S = 4\pi a^2$ |
| (7.26) | $I \approx \frac{\pi\rho\omega^3a^4u^2}{4c^2r}\cos^2\phi$ | Intensity of a vibrating cylinder ($ka \ll 1$) | print has $\cos\phi$; see Open questions |
| (7.27) | $P \approx \frac{\pi^2\rho\omega^3a^4u^2}{4c^2}$ | Power per unit length of a vibrating cylinder | $a$ cylinder radius |
| (7.28) | $dp(\mathbf{r}) = \frac{j\omega\rho}{2\pi r}e^{-jk\lvert\mathbf{r}-\mathbf{r}'\rvert}u(\mathbf{r}')\,dS$ | Baffled area element (monopole times 2) | $u$ normal velocity |
| (7.29) | $p(r,\theta,\phi) = \frac{j\omega\rho}{2\pi r}e^{-jkr}\int_S\int e^{jkr'\sin\theta\cos(\phi-\phi')}u(\mathbf{r}')r'\,d\phi'\,dr'$ | Rayleigh far field of a baffled plane source | 2-D spatial Fourier transform of $u$ |
| (7.30) | $p \approx \tfrac{1}{2}j\omega\rho ua^2\frac{e^{-jkr}}{r}\left[\frac{2J_1(ka\sin\theta)}{ka\sin\theta}\right]$ | Far field of a baffled rigid piston | $J_1$ Bessel function |
| (7.31) | $\theta^* = \sin^{-1}(3.83/ka)$ | Edge of the main beam | 3.83 = first zero of $J_1$ |
| (7.32), (7.33) | $F = \rho cSu(A + jB)$, $A = 1 - \frac{J_1(2ka)}{ka}$ | Piston radiation resistance | $A \to \frac{1}{2}(ka)^2$ ($ka \ll 1$); $A \to 1$ ($ka \gg 1$) |
| (7.34) | $B = \frac{1}{\pi k^2a^2}\left[\frac{(2ka)^3}{3} - \frac{(2ka)^5}{3^2\cdot 5} + \cdots\right]$ | Piston radiation reactance | the series equals $\mathbf{H}_1(2ka)/ka$ (Struve function; not named in print); $B \to 8ka/3\pi$, $B \to 2/\pi ka$ |
| (7.35) | $R_m \approx 3\times10^{-2}\rho cS(ka)^4$ ($ka < 2$); $R_m \approx \rho cS$ ($ka > 3$) | Resistance per side of an unbaffled disk open on both sides | $S = \pi a^2$ |

## Concepts

| Term | Definition |
|---|---|
| Source strength $Q$ | Volume flow amplitude of a small source (m³/s). |
| Monopole (point source) | A pulsating sphere in the limit of zero radius. It radiates the same in all directions. |
| Dipole | Two opposite monopoles very close together. Example: a small sphere that moves to and fro. |
| Dipole moment $\mu$ | $Q\,dz$: strength times spacing, kept finite as $dz \to 0$. |
| Quadrupole (axial, lateral) | Two opposite dipoles. Axial: four poles on a line. Lateral (planar): four poles on a square. No net dipole moment. |
| Multipole order | Monopole, dipole, quadrupole. Each order adds a factor $k$ to the far pressure. |
| Near field / far field | Near field: $kr \lesssim 1$, terms in $1/jkr$ matter. Far field: $kr \gg 1$, pressure falls as $1/r$. |
| Acoustic intensity | Power per unit area, $\lvert p\rvert^2/2\rho c$ in the far field. |
| Radiated power $P$ | Intensity integrated over a closed surface around the source. |
| $P_0$ | Power of one isolated monopole of strength $Q$, Eq. (7.5). |
| Coherent sum | Sources closer than about half a wavelength: the pressures add, with their phases. |
| Incoherent sum | Sources farther apart than about half a wavelength: the powers add, phase has no effect. |
| Co-phase / antiphase array | All sources in phase / sign alternates from one source to the next. |
| Extra lobe angle $\theta^*$ | A direction where all array sources add in phase again (cone around the array axis). |
| Radiation efficiency | Radiated power relative to that of an ideal source of the same size and velocity. |
| Pulsating sphere | A sphere whose radius oscillates. Model of any small volume source. |
| Radiation impedance $R_m + jX_m$ | Force on the radiating surface divided by its velocity. |
| Radiation resistance $R_m$ | Real part of the radiation impedance. It removes energy as sound. |
| Radiation reactance $X_m$ | Imaginary part. It acts as a mass of air that moves with the surface. |
| Acoustic impedance $R + jX$ | Pressure divided by volume flow; the mechanical value divided by $S^2$ (Chapter 6). |
| Line source | A long cylinder (string) that vibrates sideways. It is a line dipole with cylindrical waves. |
| Infinite baffle | A rigid plane around the source. It stops flow from front to back and limits sound to a half-space. |
| Rayleigh integral | Far pressure of a baffled plane source as a Fourier transform of its velocity, Eq. (7.29). |
| Rigid piston | A flat disk with the same velocity at all points. |
| Directivity factor | Far pressure at angle $\theta$ divided by the pressure on the axis. For a piston: $2J_1(x)/x$. |
| Main beam, side lobe | Main beam: the region inside the first zero. Side lobes: smaller peaks outside it. |
| Struve function $\mathbf{H}_1$ | Special function in the piston reactance $B$. The book gives only its series. |
| Flexible piston | A disk whose velocity changes across its surface, as in a membrane mode. |
| Net volume flow | Integral of the velocity over the surface. If it is not zero, the source has a monopole part. |
| Coincidence | Bending wave speed in a plate equal to the sound speed in air. Above it, plates radiate strong beams. |
| One-sided / two-sided radiator | Only one face radiates (timpani) / both faces radiate in antiphase (cymbal, piano soundboard). |
| Solid angle $2\pi$ / $4\pi$ | Half-space (baffled) / full space (unbaffled). |
| Radiation damping | Loss of vibration energy by radiated sound. It shortens the decay. |

## Figures

| Fig. | Shows | Can we compute it? |
|---|---|---|
| 7.1 | Dipole geometry: $\pm Q$, spacing $dz$, distances $r_+$, $r$, $r_-$ (p. 157) | no: schematic drawing |
| 7.2 | Monopole, dipole, axial and planar quadrupole made by mirror images (p. 158) | no: schematic drawing; the fields follow from Eqs. (7.9)-(7.11) |
| 7.3 | Two monopoles and the path difference $d\cos\theta$ (p. 159) | no: schematic drawing |
| 7.4 | $P/P_0$ against $kd$ from 0 to 20, pairs $(++)$ and $(+-)$ (p. 160) | yes: $2(1 \pm \sin kd/kd)$ from Eq. (7.14) |
| 7.5 | Lobes of a co-phase line (low and high $kd$) and of an antiphase line (p. 162) | yes: polar plots of Eqs. (7.17), (7.18); cones from Eqs. (7.19), (7.20); $N$ and $kd$ are not printed, so choose them |
| 7.6 | $R_m$ and $X_m$ of a pulsating sphere against $ka$, log scales, $10^{-2}$ to 20 (p. 164) | yes: Eq. (7.25) |
| 7.7 | Plane source in an infinite baffle, with the coordinates of Eq. (7.29) (p. 166) | no: schematic drawing |

## Data worth encoding

- Multipole power slopes for constant source strength: monopole $\omega^2$, dipole $\omega^4$ (Eqs. (7.5), (7.8)); quadrupole $\omega^6$ follows from Eq. (7.11) (computed).
- Pair limits (Fig. 7.4): $P/P_0 = 4$ or 0 at $kd \to 0$; $P/P_0 \to 2$ for $kd \gg 1$. The text uses $kd > 3$ as the threshold for incoherent addition (p. 160).
- Pair extremes (computed from Eq. (7.14)): the $(+-)$ peak is 2.43 and the $(++)$ dip is 1.57, both at $kd = 4.49$.
- Co-phase line: main lobe height $2N$, width about $2\pi/Nkd = \lambda/Nd$ (p. 162). Extra lobes start at $kd = 2\pi$. Antiphase line: lobes start at $kd = \pi$ (pp. 162-163).
- Sphere load (computed from Eq. (7.25)): $R_m = X_m = 0.5\,\rho cS$ at $ka = 1$; at $ka = 0.01$, $R_m = 10^{-4}$ and $X_m = 10^{-2}$ (units $\rho cS$), as in Fig. 7.6.
- Sphere air mass at $ka \ll 1$: $X_m/\omega \to \rho S a = 3 \times$ (mass of air the sphere displaces) (computed from Eq. (7.25)).
- Piston: first $J_1$ zero 3.83 (Eq. (7.31)); exact 3.8317. The beam narrows linearly with frequency above $ka = 4$ (p. 167).
- Piston side lobe: about $-18$ dB (p. 167). Exact: $-17.6$ dB at $ka\sin\theta = 5.136$ (computed).
- Piston impedance (computed from Eqs. (7.33), (7.34)): $A = B$ at $ka = 1.377$; $B$ has its maximum 0.693 at $ka = 1.32$.
- Series coefficients of Eq. (7.33): $1/2$, $1/12$, $1/144$; of Eq. (7.34): $1/3$, $1/45$, $1/1575$. Three terms are within 0.3 % up to $ka = 1$; at $ka = 2$ the error is more than 7 % (computed).
- Unbaffled one-sided radiator (p. 169): at $ka < 1$, power $-3$ dB and forward intensity $-6$ dB; at $ka > 4$, no change.
- Room help (pp. 169-170): a wall behind the player gives $+3$ dB in the bass; a near floor gives $+3$ dB more (relative to anechoic conditions).
- Piano soundboard (p. 170): about 2 m between the two sides; front-back cancellation only below about 70 Hz.
- Coincidence (p. 168): a steel plate about 10 mm thick at 1 kHz.
- Unbaffled two-sided disk (Eq. (7.35)): $0.03\,\rho cS(ka)^4$ per side for $ka < 2$; $\rho cS$ for $ka > 3$. A rigid disk with added mass $8\rho a^3/3$ gives $8/(27\pi^2) = 0.0300$ per side (computed), which agrees.
- Air density and sound speed are not given in this chapter. Use the Chapter 6 values and record them in the test fixtures.

## Experiments and playgrounds

Each playground draws the field with `viz::PressureField2d` (WebGPU) and plays sound through the AudioWorklet.
For listening tests, `radiation::Filter` converts a source velocity into the pressure at a listener position.

| Idea | Learner changes | Learner sees | Learner hears | Engine part | Check |
|---|---|---|---|---|---|
| Multipole ladder | Order (monopole, dipole, axial or lateral quadrupole), frequency, source strength | Animated pressure field; polar pattern; power against frequency with slopes of 6, 12 and 18 dB per octave | Noise through the radiation filter of each order; the bass gets weaker for each higher order | `radiation::Multipole`, `radiation::Filter`, `viz::PressureField2d` | Eqs. (7.5), (7.8), (7.9)-(7.11); Fig. 7.2 |
| Two-source lab | Spacing $d$, phase (0 or $\pi$), frequency, listener angle | Interference field; the Fig. 7.4 curve with a cursor; zero lines of intensity | A tone that disappears at the zero angles; an antiphase pair that is nearly silent in the bass | `radiation::PointArray`, `viz::PressureField2d` | Eqs. (7.13), (7.14); Fig. 7.4 |
| Line array as a plate model | $N$, $d$, co-phase or alternating, frequency | Polar lobes; cones that open when $kd$ passes $2\pi$ (co-phase) or $\pi$ (antiphase) | The antiphase line stays quiet until $kd > \pi$, then gets loud quickly | `radiation::PointArray`, `viz::PressureField2d` | Eqs. (7.17)-(7.20); Fig. 7.5 |
| Breathing sphere | Radius $a$, frequency, surface velocity | $R_m$ and $X_m$ on log scales with a marker; added air mass; power per unit area | At constant velocity, loudness grows up to $ka \approx 1$ and then stays constant | `radiation::Sphere` | Eqs. (7.21)-(7.25); Fig. 7.6 |
| Why strings are quiet | String diameter, frequency, mode number | String power per unit length next to the power of a sphere (body) with the same velocity, in dB | The direct string sound beside the body sound; the string is very faint | `radiation::Cylinder`, `radiation::Sphere` | Eq. (7.27); Eq. (7.26) with $\cos^2\phi$ |
| Piston beam | Radius $a$, frequency ($ka$ from 0.1 to 20), listener angle | Polar plot of $2J_1(x)/x$; $A$ and $B$ against $ka$ | A listener off the axis loses the treble as $ka$ increases | `radiation::BaffledPiston`, `radiation::Filter` | Eqs. (7.30), (7.31), (7.33), (7.34) |
| Mode radiation | A membrane or plate mode from Chapter 3, frequency | Velocity map; far-field pattern; radiation efficiency against $ka$ | Modes with a net volume flow are loud; modes with nodal diameters are faint | `radiation::Rayleigh`, `modal::Membrane`, `modal::PlateModes` | Eq. (7.29); piston limit Eq. (7.30); ordering of Section 7.6 (p. 168) |
| Forced plate | Drive point and frequency on a plate | Power from each mode; the sum against frequency | A swept tone; the sum is smoother than the drive-point response | `analysis::DrivingPoint`, `radiation::Rayleigh` | pp. 168-169 (smoothing by modes below the drive frequency) |
| Baffle, wall and floor | Baffled, one-sided or two-sided; wall distance; floor on or off | Forward intensity and total power in dB against $ka$ | Thinner bass without a baffle; the wall gives the bass back | `radiation::Unbaffled`, image sources in `radiation::PointArray` | p. 169 ($-3$ dB, $-6$ dB); pp. 169-170 ($+3$ dB, $+3$ dB); Eq. (7.35) |
| Radiation damping | Oscillator mass and stiffness, radiator size, one-sided or two-sided | Decay curve; $Q$ from internal loss and from radiation | A tap tone that rings longer when the two sides cancel (gong) | `osc::Sdof` + `radiation::Load` | Eq. (7.25) or Eq. (7.33) as a damping term; Eq. (7.35) |

## Engine parts this chapter needs

Shared rules for all parts:
- Keep one Rust core with `f64` state. Export it through plain C-ABI functions to WASM for the AudioWorklet, and through PyO3 for the marimo notebooks (ADR 0002).
- Use the existing `C64` type with the book's time factor $e^{j\omega t}$. An outgoing wave is then $e^{-jkr}$.
- Give each part a frequency-domain function (`pressure(point, omega) -> C64`, `impedance(omega) -> C64`) for notebooks and tests. Give audio parts `process(block)` with no allocation.
- Keep the radiation physics in the Rust core. Use WebGPU only for display.

| Part | Inputs | Outputs | Numerical method | Validation target |
|---|---|---|---|---|
| `radiation::Multipole` | Order (monopole, dipole, axial or lateral quadrupole), $Q$, spacing, axis, $\omega$, $\rho$, $c$, field point | Complex $p$ (near and far field), particle velocity, intensity, total power | Closed form from the monopole Green function $e^{-jkr}/4\pi r$; finite-spacing image sources, and analytic derivatives for the point limit | Eqs. (7.4), (7.5), (7.7), (7.8), (7.9)-(7.11) to round-off; finite pair tends to Eq. (7.7) as $dz \to 0$; power slopes 6, 12, 18 dB per octave |
| `radiation::PointArray` | Positions and complex strengths $Q_i$, $\omega$; optional rigid image planes (wall, floor, baffle) | Field at points, far-field directivity, total power | Direct sum. Exact power: $P = \frac{\omega^2\rho}{8\pi c}\sum_i\sum_j Q_iQ_j^*\frac{\sin kd_{ij}}{kd_{ij}}$ (Eq. (7.14) extended to $n$ sources); sphere quadrature as a cross-check | Eq. (7.14) and Fig. 7.4 to round-off; Eqs. (7.17), (7.18) (with the factor $j$), (7.19), (7.20); Fig. 7.5 lobes; low and high $kd$ limits of a $2N$ line |
| `radiation::Sphere` | $a$, $u$, $\omega$, $\rho$, $c$ | $p(r)$, $P$, $R_m + jX_m$, added air mass | Closed form | Eqs. (7.21)-(7.25); Fig. 7.6 ($R_m = X_m = 0.5\rho cS$ at $ka = 1$); Eq. (7.23) and Eq. (7.24) limits |
| `radiation::Cylinder` (line source) | $a$, $u$, $\omega$, $\rho$, $c$ | Intensity pattern, power per unit length | Exact 2-D solution with $H_1^{(2)}(kr)$; closed form for $ka \ll 1$ | Eq. (7.27); Eq. (7.26) with $\cos^2\phi$ (the exact solution at $ka = 0.01$ agrees to 0.05 %, computed); error of the small-$ka$ form falls as $(ka)^2$ |
| `special::bessel` (extend from Chapter 3) and `special::struve` | Order, argument $x$ | $J_1$, $Y_0$, $Y_1$, $H_1^{(2)}$, Struve $\mathbf{H}_0$, $\mathbf{H}_1$ | Power series for small $x$, asymptotic forms for large $x$; a rational approximation of $\mathbf{H}_1$ for real-time use | $J_1$ zero 3.8317 (Eq. (7.31) prints 3.83); Eqs. (7.33), (7.34) series below $ka = 0.5$ and limits for large $ka$; reference values from SciPy in a notebook test |
| `radiation::BaffledPiston` | $a$, $u$, $\omega$, angle $\theta$, $\rho$, $c$ | Directivity $D(\theta)$, far pressure, $A(ka)$, $B(ka)$, $R_m + jX_m$, power $\frac{1}{2}\rho cSAu^2$ | Closed form with $J_1$ and $\mathbf{H}_1$ | Eq. (7.30); first zero Eq. (7.31); side lobe $-17.6$ dB (book: about $-18$ dB); Eqs. (7.33), (7.34) limits; far-field power integrated over the half-space equals $\frac{1}{2}\rho cSAu^2$ |
| `radiation::Rayleigh` | Normal velocity on a grid in a baffled plane (from `modal::Membrane` or `modal::PlateModes`), $\omega$ | Far-field directivity, total power, radiation efficiency, pressure on a plane near the source | Far field: zero-padded 2-D FFT of $u$ (Eq. (7.29)). Near field: direct sum of Eq. (7.28) elements with a self-term correction. Power: integral over the hemisphere | Uniform disk gives Eq. (7.30) and $A$ of Eq. (7.33); a small source gives 2 times Eq. (7.4); circular membrane $(0,1)$ has a monopole slope and $(1,1)$ a dipole slope at low $ka$ (p. 168) |
| `radiation::Unbaffled` | One-sided or two-sided, $a$, $\omega$, $\rho$, $c$ | $R_m$ per side, intensity and power relative to the baffled case | One-sided: baffled piston values with $R_m \times \frac{1}{2}$ and intensity $\times \frac{1}{4}$ at $ka < 1$, a smooth blend to the baffled values at $ka > 4$ (model choice; document it). Two-sided: rigid-disk dipole at low $ka$, $\rho cS$ at high $ka$ | p. 169 values ($-3$ dB power, $-6$ dB intensity at $ka < 1$; no change at $ka > 4$); Eq. (7.35) low-$ka$ constant against $8/(27\pi^2) = 0.0300$; Eq. (7.35) high-$ka$ limit |
| `radiation::Load` | An `osc::Sdof` ($m$, $R$, $K$), a radiator (`Sphere`, `BaffledPiston`, `Unbaffled`) | Effective mass $m + X_m/\omega$, total resistance $R + R_m$, radiated power, radiation $Q$ | Frequency domain: exact. Time domain: fit $R_m(\omega) + jX_m(\omega)$ with a low-order rational function and add its states to the `osc::Sdof` state | Radiated power of the loaded `osc::Sdof` equals $\frac{1}{2}R_m\lvert u\rvert^2$ from Eq. (7.25) or Eq. (7.33); the fit is within 1 % for $ka$ from 0.01 to 10 |
| `radiation::Filter` (AudioWorklet) | Source velocity signal, radiator type, size, listener angle and distance | Pressure signal at the listener | Biquad cascade fitted to the exact transfer function of the radiator; pure delay $r/c$ | Magnitude within 0.5 dB of `radiation::Sphere` and `radiation::BaffledPiston` from 20 Hz to 20 kHz; Eq. (7.31) zero at the right frequency for an off-axis listener |
| `viz::PressureField2d` (WebGPU) | Source list from any radiation part, field plane, grid size, $\omega$, time | Textures: $\mathrm{Re}\{p\,e^{j\omega t}\}$ (animation), $\lvert p\rvert$ in dB, intensity arrows; polar overlay | Rust computes the complex field once per parameter change; the shader rotates the phase $e^{j\omega t}$ each frame (f32 on the GPU) | Lobe and zero angles of Fig. 7.5 match Eqs. (7.19), (7.20); field values equal `radiation::PointArray` within f32 tolerance; near-field $1/jkr$ term of Eq. (7.7) visible at $kr < 1$ |

## Links to other chapters

- Chapter 1, Section 1.7 (Forced Oscillations): the radiation load acts as a resistance and a mass on `osc::Sdof`.
- Chapter 2: string modes with antiphase segments explain the weak line source of Section 7.5.
- Chapter 3: membrane and plate modes give the velocity maps for Section 7.6. Eq. (3.13) gives the bending wave speed for the coincidence condition.
- Chapter 6, Sections 6.2 and 6.5 (Spherical Waves; Acoustic Components at Low Frequencies): Eqs. (6.26) and (6.28) give Eqs. (7.2) and (7.3); Eqs. (6.45) and (6.48) define $R$ and $X$.
- Chapter 8, Section 8.4 (Radiation from a Pipe): exact piston impedance with Bessel and Struve functions; radiation from open pipe ends and horns.
- Chapter 9, Section 9.9 (Sound Radiation): radiation from the guitar body.
- Chapter 10, Section 10.7 (Sound Radiation): multipole expansion of the violin field (10.7.1) and radiation at high frequencies (10.7.2).
- Chapter 12, Section 12.5.2 (Sound Radiation): radiation from the piano soundboard; the forced plate of Section 7.6 and the two-sided case of Section 7.7.
- Chapter 14, Section 14.4 (Radiation): radiation from the bell of brass instruments.
- Chapter 15, Section 15.2 (Finger Holes): open finger holes as a set of point sources (Section 7.3 names this case).
- Chapter 17, Section 17.7 (Sound Radiation from Flue Pipes).
- Chapter 18, Sections 18.3, 18.4 and 18.7 (Piston Approximation for Air Loading; Green Function Method for Calculating Air Loading; Radiation and Sound Decay): timpani as a one-sided radiator.
- Chapter 19, Section 19.8 (Chimes): direct radiation from large tubes.
- Chapter 20 (Cymbals, Gongs, Plates, and Steel Drums): two-sided radiators and Eq. (7.35).
- Chapter 21, Section 21.11 (Sound Radiation): curved shells and the inside-to-outside dipole.

## Open questions

1. Eq. (7.26) prints $\cos\phi$. A line dipole needs $\cos^2\phi$. Only $\cos^2\phi$ integrates to Eq. (7.27), and an exact Hankel-function solution confirms it. The review file marks this "as printed".
2. Eq. (7.18) misses a factor $j$. The sum of Eq. (7.16) gives $j(-1)^N\sin(Nx)/\cos(x/2)$ with $x = kd\cos\theta$ (checked numerically). Only the phase changes. The review file marks this "as printed".
3. Sign of Eq. (7.7). Fig. 7.1 puts $+Q$ at the top. Then Eq. (7.6) gives $-\partial/\partial z$ and the opposite sign of the printed result. Eq. (7.10) has the other sign. Only the dipole direction changes. The engine must define the direction of $\mu$ and test against Eq. (7.6).
4. Array power (pp. 162-163). The text gives $NP_0$ (high $kd$) and $N^2P_0$ (low $kd$), but the line has $2N$ sources. An incoherent sum gives $2NP_0$; a coherent sum gives $(2N)^2P_0$. The main-lobe height $2N$ agrees with $2N$ sources. Check before using these limits as tests.
5. The piano estimate (p. 170): half a wavelength of 2 m is 86 Hz at $c = 343$ m/s, not 70 Hz. Treat the value as a rough estimate.
6. The coincidence example (p. 168): Eq. (3.13) with $c_L = 5200$ m/s gives about 12.6 mm of steel at 1 kHz. This agrees with "about 10 mm".
7. Eq. (7.35) does not say how $R_m$ changes between $ka = 2$ and $ka = 3$. At $ka = 2$ the low formula gives $0.48\,\rho cS$. The reactance of an unbaffled disk is not given. Use Olson (1957) or a boundary-element solution for this range.
8. Section 7.6 gives no table of radiation efficiency for membrane and plate modes. The engine must compute it with `radiation::Rayleigh`. The free-edge flexible piston of Morse (1948, pp. 329-332) is a possible check case.
9. Section 7.7 gives decibel values for $ka < 1$ and $ka > 4$ only. The blend between them in `radiation::Unbaffled` is a model choice. A boundary-element model of a disk in an enclosure can check it.
10. Eq. (7.12) writes the exponent as $1/2\,jkd\cos\theta$. Read it as $\frac{1}{2}jkd\cos\theta$.
11. Eq. (7.16) was split into two blocks by MinerU. The review joins them under key 7.16 and drops `p0174.e2`.
12. The text uses $kd > 3$ for "more than half a wavelength" (p. 160). Half a wavelength is $kd = \pi$. Tests must use the curve of Eq. (7.14), not a step at 3.
