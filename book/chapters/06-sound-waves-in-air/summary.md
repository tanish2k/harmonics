---
chapter: 6
title: "Sound Waves in Air"
---
# Chapter 6 summary: Sound Waves in Air

## Overview

This chapter gives the physics of sound in air that all the wind, string-body and room topics use later.
It derives the wave equation for small pressure changes and gets the speed of sound from the bulk modulus and the density of air.
It then treats plane waves and simple spherical waves, and the ratio of pressure to particle velocity (the wave impedance).
It defines sound pressure level, intensity and intensity level, and it shows the equal-loudness curves of human hearing.
It shows what happens when a wave meets a change of impedance, and how air, walls and thin boundary layers absorb sound.
The last section defines the acoustic impedance and three small lumped elements: inertance, compliance and resistance.
A Helmholtz resonator made from these elements shows how to draw an acoustic circuit and solve it like an electric circuit.
Pipes, horns, finger holes, mouthpieces and instrument air cavities in later chapters use these tools.

## Sections

### Introduction (p. 139)
- We hear pressure changes at the ear drums. Bone conduction and body vibration are not part of normal hearing.
- The hearing range is about 20 Hz to 20 kHz. The sensitivity falls below about 100 Hz and above about 10 kHz.
- Most information in speech and music is between 100 Hz and 3 kHz. Vowels use 300 Hz to 3 kHz; consonants use frequencies above about 1 kHz.

### 6.1. Plane Waves (p. 139)
- A fluid has no shear stiffness. Thus only longitudinal waves travel in air.
- Far from the source, the wave fronts are planes and one coordinate $x$ is sufficient. A slab of thickness $dx$ changes its volume by the factor $1 + \partial\xi/\partial x$, Eq. (6.1) (Fig. 6.1).
- The bulk modulus $K$ connects pressure to the relative change of volume, Eqs. (6.2) and (6.3). Newton's law for the slab gives Eq. (6.4).
- Together, these give the wave equation for the displacement $\xi$, Eq. (6.5), and for the pressure $p$, Eq. (6.6).
- Sound in free air is adiabatic, because heat cannot flow between compressions and rarefactions in the available time. Thus $K = \gamma p_a$ with $\gamma = 1.4$, Eq. (6.9).
- The speed of sound is $c = \sqrt{\gamma p_a/\rho}$, Eq. (6.11). It changes as $\sqrt{T}$, Eq. (6.13), but not with the atmospheric pressure. It is about 343 m/s at room temperature, Eq. (6.14).
- Any wave shape that moves at speed $c$ in either direction is a solution, Eq. (6.12). At one frequency, the solution is a sum of two complex exponentials, Eq. (6.15). The book uses $e^{j\omega t}$. Texts that use $e^{-i\omega t}$ write $-i$ where this book writes $j$.
- In a plane wave, pressure and particle velocity are in phase: $p = \rho c u$, Eq. (6.18). The wave impedance $z = \rho c$ is a property of the medium, Eqs. (6.19) and (6.20). Its unit is the rayl.
- Eq. (6.21) is the wave equation in three dimensions.
- The theory is linear because $p \ll p_a$. This is a good approximation even inside a trumpet. Nonlinear effects become measurable only at higher levels (p. 143).

### 6.2. Spherical Waves (p. 143)
- At one frequency, the wave equation becomes the Helmholtz equation, Eq. (6.22). Eq. (6.23) gives the Laplacian in spherical coordinates.
- For a wave without angle dependence, the substitution $p = \psi/r$ gives a one-dimensional equation, Eq. (6.25). The solution is an outgoing wave and an incoming wave, each with amplitude $1/r$, Eq. (6.26).
- The particle velocity has an extra factor $1 + 1/jkr$, Eq. (6.28). Near the source ($kr < 1$), the velocity is large and has a phase shift relative to the pressure.
- The wave impedance depends on $kr$, Eq. (6.29). It is small and reactive near the source. It goes to $\rho c$ far from the source.
- Waves with angle dependence come back in Chapter 7.

### 6.3. Sound Pressure Level and Intensity (p. 145)
- The ear covers a pressure range of about $10^6$ and responds almost logarithmically. Thus we use a decibel scale.
- The sound pressure level is $L_p = 20\log_{10}(p/p_0)$, with rms values and $p_0 = 20\ \mu\mathrm{Pa}$, Eq. (6.30). A pressure of 1 Pa gives about 94 dB. Pain starts near 120 dB. Music is usually 40 to 100 dB.
- An A-weighting filter removes low and high frequencies where the ear is less sensitive. The result is in dB(A). The A curve has almost the opposite shape of the 0-phon contour.
- Equal-loudness contours give the SPL that sounds equally loud at each frequency (Fig. 6.2). The phon value of a contour is its SPL at 1 kHz.
- The intensity $I$ is the power per unit area. The intensity level is $L_I = 10\log_{10}(I/I_0)$ with $I_0 = 10^{-12}$ W m$^{-2}$, Eq. (6.31). For a plane wave, $L_p$ and $L_I$ are almost equal.
- A standing wave can have a high SPL and a low intensity, because its two waves carry energy in opposite directions.
- For a plane wave with rms values, $I = \rho c u^2 = p^2/\rho c = pu$, Eq. (6.32). For a spherical wave, only $I = p^2/\rho c$ is correct, Eq. (6.33). The near-field part of $u$ carries no net power.
- The total power through a sphere, Eq. (6.34), does not change with $r$. A source of 1 mW gives about 79 dB at 1 m and 59 dB at 10 m without reflections (p. 147). This is typical of a musical instrument.
- An amplifier needs much more power because of transients and because a loudspeaker changes only about 1 % of its electrical power into sound (p. 147).

### 6.4. Reflection, Diffraction, and Absorption (p. 147)
- A slow change of the medium bends the wave (refraction). A sudden change, such as a wall, reflects most of the wave.
- At a plane boundary, the pressure and the particle velocity are continuous, Eqs. (6.35) and (6.36). These conditions give the pressure reflection and transmission coefficients, Eqs. (6.37) and (6.38).
- If $z_2 > z_1$, the reflected pressure keeps its sign. If $z_2 < z_1$, the sign changes. A large mismatch in either direction reflects almost all the energy, Eqs. (6.39) and (6.40).
- When $z_2 \gg z_1$, the transmitted pressure is almost $2A$, but this wave carries almost no energy.
- The same equations apply to complex impedances. Then the coefficients change with frequency (p. 148).
- Ray (geometrical) reflection is useful only for large flat surfaces, such as the walls of a hall. A small object scatters in all directions, and the scattered intensity increases as the sixth power of its size (p. 149).
- Objects with a size near the wavelength give complex scattering. Their shadows have diffracted, unclear edges.
- Air absorbs sound. Eq. (6.41) adds an attenuation constant $\alpha$ to the wavenumber. Above about 50 % relative humidity, water vapor causes most of the loss. Eq. (6.42) gives approximate values.
- At 10 kHz, the loss is about 0.1 dB/m. This makes the sound at the back of a large hall less bright (p. 150).
- Absorption at walls, furniture and audience sets the reverberation time $T_{60}$. The Sabine equation gives it, Eq. (6.43).
- In tubes and near surfaces, viscous and thermal boundary layers absorb energy. Their thickness decreases as $f^{-1/2}$, Eq. (6.44). In instruments it is about 0.1 mm. Chapter 8 continues this topic.

### 6.5. Acoustic Components at Low Frequencies (p. 150)
- Parts much smaller than a wavelength (mouthpiece cups, finger holes, f-holes) have a uniform pressure and a simple behavior.
- The acoustic impedance $Z = p/U$ uses the volume flow $U = Su$, Eq. (6.45). Its unit, Pa s m$^{-3}$, is called the acoustic ohm.
- A duct without end has the characteristic impedance $Z_0 = \rho c/S$, Eq. (6.46). A tube of 20 mm diameter has about 1.4 acoustic megohms. The admittance is $Y = 1/Z$, Eq. (6.47). Eq. (6.48) writes $Z$ and $Y$ as a real part plus an imaginary part.
- The air in a short open tube moves as one mass. Its inertance is $\rho L/S$, and its impedance is $j\omega\rho L/S$, Eqs. (6.49) and (6.50).
- An open end adds an end correction: $0.62a$ without a flange and $0.85a$ with a large flange. Eq. (6.51) gives the effective length. A hole in a thin plate has $L' \approx S^{1/2}$, Eq. (6.52).
- A closed cavity is a spring. Its compliance is $V/\rho c^2$, and its impedance is $\rho c^2/(j\omega V)$, Eqs. (6.53)-(6.57).
- A fine mesh or a plug of fibre is a resistance $R$, Eqs. (6.58) and (6.59).
- The circuit analogy maps pressure to voltage and volume flow to current. An inertance acts as an inductance; a compliance acts as a capacitance.
- Fig. 6.3 shows a Helmholtz resonator driven by an outside pressure, (a) and (c), and by a small piston in the wall, (b) and (d).
- Pressure drive: the neck inertance and the resistance are in series with the cavity, Eqs. (6.60)-(6.62). The resonance is $\omega_0 = c\sqrt{S/L'V}$, Eq. (6.63). At $\omega_0$, the flow is $p_1/R$, the input impedance is a minimum, and the cavity pressure is a maximum.
- Piston drive: the neck is short-circuited, and the piston injects a flow $U_1$ into the cavity, Eqs. (6.64) and (6.65). The mechanical impedance at the piston is a maximum at $\omega_0$, Eq. (6.66).
- The Helmholtz resonator is the acoustic form of the mass-spring oscillator of Chapter 1.

## Key equations

| Eq. | Equation | Meaning | Symbols |
|---|---|---|---|
| (6.3) | $p = -K\frac{\partial\xi}{\partial x}$ | Pressure from the strain of the air | $K$ bulk modulus, $\xi$ particle displacement |
| (6.4) | $-\frac{\partial p}{\partial x} = \rho\frac{\partial^2\xi}{\partial t^2}$ | Newton's law for a slab of air | $\rho$ density |
| (6.10) | $\frac{\partial^2 p}{\partial t^2} = c^2\frac{\partial^2 p}{\partial x^2}$ | 1-D wave equation for pressure | $c$ speed of sound |
| (6.11) | $c^2 = \frac{K}{\rho} = \frac{\gamma p_a}{\rho}$ | Speed of sound (adiabatic) | $\gamma = 1.4$, $p_a$ atmospheric pressure |
| (6.12) | $p(x,t) = f_1(x - ct) + f_2(x + ct)$ | Two waves that travel in opposite directions | $f_1$, $f_2$ any shapes |
| (6.13) | $c(T) = (T/T_0)^{1/2}c(T_0)$ | Temperature dependence of $c$ | $T$ absolute temperature |
| (6.14) | $c \approx 332(1 + 0.00166\,\Delta T)$ m s$^{-1}$ | Practical speed of sound | $\Delta T$ temperature in °C, 50 % humidity |
| (6.15) | $p = Ae^{-jkx}e^{j\omega t} + Be^{jkx}e^{j\omega t}$ | Frequency-domain plane waves | $k = \omega/c$; $A$ right, $B$ left |
| (6.18) | $p = \rho c u$ | Pressure and particle velocity in a plane wave | $u = \partial\xi/\partial t$ |
| (6.20) | $\rho c \approx 428(1 - 0.0017\,\Delta T)$ kg m$^{-2}$ s$^{-1}$ | Wave impedance of air | rayl |
| (6.26) | $p = \left(\frac{A}{r}e^{-jkr} + \frac{B}{r}e^{jkr}\right)e^{j\omega t}$ | Simple spherical waves | $r$ distance from the source |
| (6.28) | $u = \frac{A}{r\rho c}\left(1 + \frac{1}{jkr}\right)e^{-jkr}e^{j\omega t}$ | Particle velocity of an outgoing spherical wave | near-field term $1/jkr$ |
| (6.29) | $z = \rho c\,\frac{jkr}{1 + jkr}$ | Spherical wave impedance | $kr$ distance in radians of phase |
| (6.30) | $L_p = 20\log_{10}(p/p_0)$ | Sound pressure level | $p_0 = 20\ \mu$Pa rms |
| (6.31) | $L_I = 10\log_{10}(I/I_0)$ | Intensity level | $I_0 = 10^{-12}$ W m$^{-2}$ |
| (6.32) | $I = \rho c u^2 = p^2/\rho c = pu$ | Plane-wave intensity | rms values |
| (6.34) | $P = 4\pi r^2 p(r)^2/\rho c$ | Power of a spherical wave | $P$ does not change with $r$ |
| (6.37) | $\frac{B}{A} = \frac{z_2 - z_1}{z_2 + z_1}$ | Pressure reflection coefficient | $z_1$, $z_2$ wave impedances |
| (6.40) | $\frac{I_t}{I_0} = \frac{4z_2z_1}{(z_2 + z_1)^2}$ | Transmitted fraction of intensity | Eq. (6.39) gives the reflected fraction |
| (6.41) | $k \to \frac{\omega}{c} - j\alpha$ | Attenuation in the wavenumber | $\alpha$ in Np/m; $8686\alpha$ in dB/km |
| (6.43) | $T_{60} = \frac{0.161V}{\sum_i \alpha_i S_i}$ | Sabine reverberation time | $V$ in m³, $S_i$ in m², $\alpha_i$ absorption coefficients |
| (6.44) | $\delta_v \approx 1.6\times10^{-3}f^{-1/2}$, $\delta_t \approx 1.9\times10^{-3}f^{-1/2}$ | Boundary-layer thicknesses (m) | $f$ in Hz |
| (6.45) | $Z = p/U = p/Su$ | Acoustic impedance | $U$ volume flow |
| (6.46) | $Z_0 = \rho c/S$ | Characteristic impedance of a duct | $S$ cross-section area |
| (6.50) | $Z_t = (\rho L/S)\,\omega j$ | Inertance of a short tube | $L' = L + \Delta L$ with end correction, Eq. (6.51) |
| (6.57) | $Z_c = \frac{\rho c^2}{V}\frac{1}{j\omega}$ | Compliance of a cavity | $V$ volume |
| (6.62) | $U = \frac{p_1}{R + j(\rho L'\omega/S - \rho c^2/V\omega)}$ | Flow into a pressure-driven Helmholtz resonator | $R$ acoustic resistance |
| (6.63) | $\omega_0 = c\left(\frac{S}{L'V}\right)^{1/2}$ | Helmholtz resonance | neck area $S$, effective length $L'$ |
| (6.66) | $Z_{\mathrm{mech}} = \frac{pS_1^2}{U_1} = \frac{(Z_r + Z_t)Z_cS_1^2}{Z_r + Z_t + Z_c}$ | Mechanical impedance at a piston in the cavity wall | $S_1$ piston area |

## Concepts

| Term | Definition |
|---|---|
| Acoustic pressure $p$ | The small change of pressure above and below the atmospheric pressure $p_a$. |
| Particle displacement $\xi$ | The displacement of a small part of the air from its rest position. |
| Particle velocity $u$ | The velocity $\partial\xi/\partial t$ of a small part of the air. |
| Bulk modulus $K$ | The pressure change divided by the relative volume decrease. For sound in air, $K = \gamma p_a = \rho c^2$. |
| Adiabatic | A change without heat flow. Sound in free air is adiabatic. |
| Isothermal | A change at constant temperature. It applies only at very low frequencies in narrow tubes or at extremely high frequencies. |
| Ratio of specific heats $\gamma$ | $C_p/C_v$. It is 1.4 for air. |
| Longitudinal wave | A wave where the medium moves along the direction of travel. |
| Plane wave | A wave whose fronts are flat planes. It depends on one coordinate only. |
| Spherical wave | A wave that spreads from a point. Its amplitude decreases as $1/r$. |
| Wavenumber $k$ | $\omega/c$, the phase change per metre. |
| Helmholtz equation | The wave equation at one frequency: $\nabla^2 p + k^2 p = 0$. |
| Wave impedance $z$ | Pressure divided by particle velocity. For a plane wave it is $\rho c$. Also called specific acoustic impedance. |
| Rayl | The unit of wave impedance, Pa s m$^{-1}$. |
| Near field | The region $kr < 1$ near a source, where velocity is large and out of phase with pressure. |
| Far field | The region $kr \gg 1$, where a spherical wave acts like a plane wave. |
| Sound pressure level (SPL) $L_p$ | Pressure on a decibel scale relative to 20 µPa rms. |
| Phon | The loudness level of a sound: the SPL of an equally loud 1 kHz tone. |
| Equal-loudness contour | A curve of SPL against frequency for one loudness level. |
| MAF | Minimum audible field: the lowest audible level of a sine tone, heard with both ears. |
| A-weighting, dB(A) | A filter that follows the ear at low levels, and the level after this filter. |
| Intensity $I$ | Acoustic power that goes through a unit area (W m$^{-2}$). |
| Intensity level $L_I$ | Intensity on a decibel scale relative to $10^{-12}$ W m$^{-2}$. |
| Reflection coefficient | Reflected pressure amplitude divided by incident pressure amplitude. |
| Transmission coefficient | Transmitted pressure amplitude divided by incident pressure amplitude. |
| Impedance mismatch | A large ratio between two impedances. It causes almost total reflection. |
| Refraction | A change of direction when the wave speed changes. |
| Scattering | Re-radiation of a wave by an object in all directions. |
| Diffraction | Bending of a wave around an edge into the shadow region. |
| Attenuation constant $\alpha$ | The rate of amplitude decay with distance, in nepers per metre. |
| Reverberation time $T_{60}$ | The time for the sound level in a room to fall by 60 dB. |
| Absorption coefficient $\alpha_i$ | The fraction of incident sound energy that a surface absorbs. |
| Boundary layer | A thin layer near a wall where viscosity ($\delta_v$) or heat flow ($\delta_t$) acts. |
| Volume flow $U$ | $Su$: the volume of air that goes through an area per second. Also called volume velocity. |
| Acoustic impedance $Z$ | Pressure divided by volume flow. Unit: acoustic ohm (Pa s m$^{-3}$). |
| Characteristic impedance $Z_0$ | $\rho c/S$: the input impedance of a duct with no reflection. |
| Acoustic admittance $Y$ | $1/Z$. $Y = G + jB$ (conductance and susceptance). |
| Inertance | $\rho L/S$: the mass-like (inductive) property of air in a short tube. |
| End correction $\Delta L$ | The extra length of air that moves with the air at an open end. |
| Compliance | $V/\rho c^2$: the spring-like (capacitive) property of air in a cavity. |
| Acoustic resistance $R$ | The loss part of an impedance, from viscosity, heat flow or radiation. |
| Helmholtz resonator | A cavity with a neck. The neck is an inertance and the cavity is a compliance. |
| Mechanical input impedance | Force divided by velocity at a mechanical drive point, here $pS_1^2/U_1$. |

## Figures

| Fig. | Shows | Can we compute it? |
|---|---|---|
| 6.1 | A slab of air ABCD that a plane wave moves and stretches to A'B'C'D' (p. 140) | no: schematic drawing (an animation of Eq. (6.1) can show the same idea) |
| 6.2 | Equal-loudness contours from 0 to 120 phon, 20 Hz to 20 kHz, with the threshold of hearing (p. 145) | no: measured data (Fletcher and Munson, 1933); we can draw ISO 226 contours for comparison |
| 6.3 | Helmholtz resonator with pressure drive (a) and piston drive (b), and their acoustic circuits (c), (d) (p. 153) | no: schematic drawing; but the response of each circuit is computable from Eqs. (6.60)-(6.66) |

## Data worth encoding

- Ratio of specific heats of air: $\gamma = 1.4$ (p. 141).
- Speed of sound: $c \approx 332(1 + 0.00166\,\Delta T)$ m/s at 50 % relative humidity; about 343 m/s at room temperature (Eq. (6.14)). No dependence on atmospheric pressure (p. 142).
- Wave impedance of air: $\rho c \approx 428(1 - 0.0017\,\Delta T)$ rayl (Eq. (6.20)). This gives about 413 rayl at 20 °C (computed).
- Isothermal behavior occurs only below about 0.1 Hz in a 20 mm tube, or at extremely high frequencies (p. 141).
- Near field: $kr < 1$, closer than about $\lambda/6$ (p. 144).
- Hearing: 20 Hz to 20 kHz; sensitivity falls below 100 Hz and above 10 kHz; vowels 300 Hz to 3 kHz; consonants above about 1 kHz (p. 139).
- Levels: $p_0 = 20\ \mu$Pa rms; 1 Pa ≈ 94 dB; pain ≈ 120 dB; music 40 to 100 dB; $I_0 = 10^{-12}$ W m$^{-2}$ (pp. 145-146).
- Point source of 1 mW: about 79 dB at 1 m and 59 dB at 10 m in free space (p. 147).
- Loudspeaker efficiency about 1 %; amplifier power of order 100 W (p. 147).
- Air attenuation, Eq. (6.42): $\alpha \approx 4\times10^{-7}f$ Np/m for 100 Hz to 1 kHz; $\alpha \approx 1\times10^{-10}f^2$ Np/m for 2 kHz to 100 kHz. Conversion: $8686\alpha$ dB/km.
- Humidity effects (p. 149): below 20 % relative humidity, $\alpha$ can be up to 10 times larger. In dry air, $\alpha$ is about 30 times larger below 100 Hz and about 4 times smaller between 10 kHz and 100 kHz.
- About 0.1 dB/m at 10 kHz in a hall (p. 150).
- Sabine constant 0.161 s/m (Eq. (6.43)). Typical $T_{60}$: 0.7 s (small chamber-music hall), 1.7 to 2 s (large concert hall), up to 10 s (large cathedral) (p. 150).
- Boundary layers: $\delta_v \approx 1.6\times10^{-3}f^{-1/2}$ m, $\delta_t \approx 1.9\times10^{-3}f^{-1/2}$ m; about 0.1 mm in instruments (Eq. (6.44), p. 150).
- Characteristic impedance of a 20 mm tube: $Z_0 \approx 1.4\times10^6$ acoustic ohms (p. 151).
- End corrections: $0.62a$ (unflanged circular pipe), $0.85a$ (flanged); hole in a thin plate $L' \approx S^{1/2}$ (p. 152, Eq. (6.52)).
- Fig. 6.2 contour levels: 0 (threshold) and 10 to 120 phon in steps of 10.
- The chapter has no tables.

## Experiments and playgrounds

Most effects in this chapter are in the audible range. Absolute levels in a browser are not calibrated.
Each playground shows dB values as numbers and plays relative gain only.

| Idea | Learner changes | Learner sees | Learner hears | Engine part | Check |
|---|---|---|---|---|---|
| Sound in a tube | Pulse shape, temperature, tube length | Pressure and velocity pulses that travel in step; arrival time | A click and its echo; the echo delay changes with temperature | `wave::Waveguide1d`, `air::Medium` | Eqs. (6.11), (6.12), (6.18); Fig. 6.1 as an animation |
| Temperature and pitch | Air temperature, humidity | $c$, $\rho c$, wavelength of a note | A pipe tone that goes sharp when the air gets warm | `air::Medium`, `wave::Waveguide1d` (closed loop) | Eqs. (6.13), (6.14), (6.20) |
| Near field | Distance $r$, frequency | $\lvert z\rvert/\rho c$ and phase against $kr$; velocity and pressure amplitudes | Bass boost of a velocity microphone close to the source | `wave::Spherical` | Eqs. (6.28), (6.29) |
| Distance and level | Source power, distance | SPL, intensity, 6 dB drop per doubling of distance | A tone that gets quieter with distance (relative gain) | `wave::Spherical`, `analysis::Level` | Eqs. (6.30), (6.34); 79 dB and 59 dB values (p. 147) |
| Equal loudness | Tone frequency and level | The tone as a point on the contours; its phon value | Two tones at different frequencies set to one phon value | `psycho::Loudness`, `analysis::Level` | Fig. 6.2 (shape only) |
| Echo at a boundary | $z_2/z_1$ (log slider), complex $z_2$ | Incident, reflected and transmitted pulses; energy bars that add to 1 | An echo whose polarity flips when $z_2 < z_1$ | `wave::Waveguide1d` (scattering junction), `analysis::Interface` | Eqs. (6.37)-(6.40) |
| Air absorption | Distance (1 m to 100 m), humidity | $\alpha(f)$ curve; spectrum of the received sound | Music that loses brightness with distance | `air::Absorption` | Eq. (6.42); 0.1 dB/m at 10 kHz (p. 150) |
| Room reverberation | Room volume, surface materials and areas | $T_{60}$; decay curve in dB | A clap or note in the room | `room::Sabine`, `room::Reverb` | Eq. (6.43); $T_{60}$ values on p. 150 |
| Bottle builder | $V$, neck $L$ and radius $a$, flange type, wool plug ($R$) | $f_0$, $Q$, flow and cavity pressure against frequency, input impedance | Blowing noise filtered by the resonator; a tap response | `lumped::Helmholtz` + `osc::Sdof` | Eqs. (6.62), (6.63); Fig. 6.3(a), (c) |
| Piston-driven box | Piston area $S_1$, cavity, port | $\lvert Z_{\mathrm{mech}}\rvert$ with its peak at $f_0$; port flow | A small speaker in a box with a port (bass-reflex idea) | `lumped::Network` with `lumped::Piston` | Eqs. (6.64)-(6.66); Fig. 6.3(b), (d) |
| Acoustic circuit builder | Elements (inertance, compliance, resistance, sources) and connections | Input impedance and node pressures against frequency | White noise through the circuit transfer function | `lumped::Network` | Eqs. (6.45)-(6.48), (6.60)-(6.66) |

## Engine parts this chapter needs

Shared rules for all parts:
- Keep one Rust core with `f64` state. Export it through plain C-ABI functions to WASM for the AudioWorklet, and through PyO3 for the marimo notebooks (ADR 0002).
- Give each model `process(block)` for real-time audio (no allocation) and `simulate(params, t) -> arrays` for notebooks and tests.
- Use SI units everywhere. Store complex amplitudes as peak values. Convert to rms only in `analysis::Level`.
- Use separate names for symbols that the book uses twice (see Open questions 3).

This chapter replaces the Chapter 1 `lumped` presets with three layers: elements (`lumped::Element`), circuits (`lumped::Network`) and presets (`lumped::Helmholtz` and others).
The mechanical presets of Chapter 1 (pendulum, spring combinations) and the RLC circuit stay in `lumped::mech` and `analysis::Analog`.

| Part | Inputs | Outputs | Numerical method | Validation target |
|---|---|---|---|---|
| `air::Medium` | Temperature (°C), relative humidity, $p_a$ | $c$, $\rho$, $\rho c$, $K$, $\gamma$, $\eta$, $\kappa$, $C_p$, wavelength at $f$, $\delta_v(f)$, $\delta_t(f)$ | Ideal-gas formulas: Eq. (6.11) with Eq. (6.13); small humidity term; Eq. (6.44) for the boundary layers | Eq. (6.14) within 0.3 % for 0 to 35 °C; Eq. (6.20) within 0.5 %; $K = \gamma p_a = \rho c^2$, Eq. (6.54); constants 1.6e-3 and 1.9e-3 of Eq. (6.44) |
| `air::Absorption` | $f$, temperature, humidity, distance | $\alpha(f)$ in Np/m and dB/km; audio filter coefficients | ISO 9613-1 model (not in the book), with Eq. (6.42) as a coarse check; fit a low-order IIR filter to $e^{-\alpha(f)r}$ | Eq. (6.42) within a factor of 3 at 50 % humidity (set the final tolerance after a first run); 0.1 dB/m at 10 kHz (p. 150); $8686\alpha$ conversion |
| `wave::Waveguide1d` (plane waves in air) | Length, $c$ and $z$ from `air::Medium`, terminations, loss filter, source, pickup | $p(x,t)$, $u(x,t)$, audio | Two delay lines for $f_1$ and $f_2$ (Eq. (6.12)); $p = p^+ + p^-$, $u = (p^+ - p^-)/z$; scattering junction from Eqs. (6.37), (6.38); fractional delay by Thiran allpass; share the delay-line core with `string::Waveguide` | Eq. (6.18) for a single wave; Eqs. (6.37), (6.38) at a junction; Eq. (6.39) plus Eq. (6.40) equal 1 to round-off; travel time $L/c$ to one sample |
| `fdtd::Air1d` | Grid, $c$, $\rho$, area $S(x)$ or impedance $z(x)$, boundaries, source | $p$ and $u$ fields; pickup audio; energy | Staggered-grid leapfrog on $\partial p/\partial t = -K\,\partial u/\partial x$ and $\rho\,\partial u/\partial t = -\partial p/\partial x$ (from Eqs. (6.3), (6.4)); CFL limit $c\Delta t/\Delta x \le 1$; radial mode solves $\psi = rp$ (Eq. (6.25)) | Speed from Eq. (6.11); $p/u = \rho c$ (Eq. (6.19)); reflection at a step in $\rho c$ (Eq. (6.37)); $1/r$ decay of Eq. (6.26) in radial mode |
| `wave::Spherical` (point source) | Source strength $A$ or power $P$, distance $r$, $f$, medium | $p$, $u$, $z(kr)$, $I$, $L_p$; audio with delay $r/c$, gain $1/r$ and absorption filter | Closed form Eqs. (6.26), (6.28), (6.29), (6.34); fractional delay for a moving listener | Eq. (6.29) limits: $\lvert z\rvert/\rho c \to 1$ for $kr \gg 1$, $\to kr$ for $kr \ll 1$; Eq. (6.34) independent of $r$; 79 dB at 1 m and 59 dB at 10 m for 1 mW (p. 147) |
| `analysis::Level` | Signal block or complex amplitude; reference values | rms, $L_p$, $L_I$, dB(A), level sums | Eqs. (6.30), (6.31); running rms; A-weighting IIR from IEC 61672 (not in the book) | 1 Pa gives 93.98 dB; for a plane wave $L_I - L_p = 10\log_{10}(p_0^2/\rho c I_0) \approx -0.1$ dB at 20 °C (computed from Eqs. (6.30)-(6.32)); A curve close to the inverse of the 0-phon contour (Fig. 6.2, shape only) |
| `psycho::Loudness` | $f$, $L_p$ or phon value | Phon value; SPL on a contour; threshold | Tabulated contours with log-frequency interpolation (ISO 226 data; Fig. 6.2 digitized only for comparison) | Contour SPL equals the phon value at 1 kHz; dip near 3 to 4 kHz and threshold shape of Fig. 6.2 |
| `analysis::Interface` | Complex $z_1$, $z_2$ | $B/A$, $C/A$, $I_r/I_0$, $I_t/I_0$ | Complex closed form, Eqs. (6.37)-(6.40) | Eq. (6.39) plus Eq. (6.40) equal 1; $z_2 = z_1$ gives $B = 0$; $z_2 \to \infty$ gives $B/A \to 1$ and $C/A \to 2$ |
| `room::Sabine` and `room::Reverb` | Volume $V$, list of $(S_i, \alpha_i)$, $c$ | $T_{60}$; reverberant audio | Eq. (6.43) (option: $24\ln 10\,V/(c\sum\alpha_i S_i)$ to follow temperature); feedback delay network with line gains set from $T_{60}$ | Eq. (6.43); $T_{60}$ of the synthesized impulse response (Schroeder backward integration) within 5 % of the target |
| `lumped::Element` (acoustic) | Inertance from $\rho$, $L$, $S$ and an end type; compliance from $V$, $\rho c^2$; resistance $R$ | Complex $Z(\omega)$ in acoustic ohms; element values $M$, $C$, $R$ | Eqs. (6.50), (6.57), (6.59); end correction $0.62a$ or $0.85a$, Eq. (6.51); thin-plate hole $L' \approx S^{1/2}$, Eq. (6.52) | Eq. (6.46): $Z_0 \approx 1.4$ MΩ for a 20 mm tube; Eq. (6.52) within 5 % of $2 \times 0.85a$ for a circular hole |
| `lumped::Piston` (transformer) | Piston area $S_1$ | Mechanical-acoustic coupling: $F = pS_1$, $U = S_1 v$ | Ideal transformer with ratio $S_1$ | Eq. (6.66): $Z_{\mathrm{mech}} = Z S_1^2$; a piston on a closed cavity gives the stiffness $\gamma p_a S^2/V$ of Eq. (1.43) |
| `lumped::Network` | Nodes; elements; pressure sources $p_1$; flow sources $U_1$; pistons | $Z_{\mathrm{in}}(\omega)$; node pressures and branch flows; transfer functions; audio | Frequency domain: complex nodal analysis per frequency. Time domain: state space with one state per inertance and compliance; exact discretization by matrix exponential (as in `osc::Sdof`), or trapezoidal rule with prewarping | Fig. 6.3(c) circuit equals Eqs. (6.60)-(6.62); Fig. 6.3(d) circuit equals Eqs. (6.64)-(6.66); time response of one resonator equals `osc::Sdof` to round-off |
| `lumped::Helmholtz` (preset) | $V$, neck $S$ (or radius $a$), $L$, end type, $R$ or $Q$, medium | $\omega_0$, $Q$, $M$, $C$; `osc::Sdof` parameters | Eq. (6.63) with $L' = L + \Delta L$; map to `osc::Sdof` with volume displacement as the coordinate: $m = \rho L'/S$, $K = \rho c^2/V$, $R = R$, force $= p_1$ | Eq. (6.63); $\lvert U\rvert$ of Eq. (6.62) with peak $p_1/R$ at $\omega_0$; equals Eq. (1.45) for $\Delta L = 0$ and Eq. (1.47) for a neckless hole |

## Links to other chapters

- Chapter 1, Section 1.6 (Other Simple Vibrating Systems): the first Helmholtz resonator. Eq. (6.63) equals Eq. (1.45) with $L$ replaced by $L'$ (the text points there on p. 153).
- Chapter 1, Appendix A.2 (Equivalent Electrical Circuit): the same circuit analogy, now for acoustic elements.
- Chapter 2, Sections 2.2 and 2.3, and Chapter 3: the same wave equation for strings and membranes (p. 142).
- Chapter 4, Section 4.5 (Coupled Electrical Circuits): circuits with several lumped elements.
- Chapter 7 (Sound Radiation): waves with angle dependence, multipole sources, and the radiation loss at an open end (pp. 145, 154).
- Chapter 8, Sections 8.1 (Infinite Cylindrical Pipes), 8.2 (Wall Losses), 8.3 (Finite Cylindrical Pipes) and 8.4 (Radiation from a Pipe): characteristic impedance, boundary-layer losses and end corrections (pp. 150, 152).
- Chapter 9, Section 9.5 (Coupling of the Top Plate to the Air Cavity): a Helmholtz cavity driven by a moving wall, as in Fig. 6.3(b).
- Chapter 10 (Bowed String Instruments): the f-holes and the air resonance of the violin body (p. 151).
- Chapter 14, Section 14.3 (Mouthpieces): the mouthpiece cup as a small lumped component (p. 151). Sections 14.6 and 14.7: nonlinear effects at high levels (p. 143).
- Chapter 15, Section 15.2 (Finger Holes): holes as inertances with end corrections (p. 151).
- Chapter 17 (Pipe Organs): very low notes that the body feels (p. 139) and long reverberation in churches (p. 150).
- Chapter 18, Sections 18.3 (Piston Approximation for Air Loading) and 18.8 (The Kettle): enclosed air as a compliance.
- Chapter 19, Section 19.4 (Resonators): tube resonators under mallet bars.

## Open questions

1. Eq. (6.44): the text calls $C_p$ the specific heat per unit volume, but the formula divides by $\rho C_p$. The value $1.9\times10^{-3}$ needs $C_p$ per unit mass (about 1005 J kg$^{-1}$ K$^{-1}$ with $\kappa = 0.026$ W m$^{-1}$ K$^{-1}$). Use the per-mass value in the engine.
2. Eq. (6.42) has no value between 1 kHz and 2 kHz, and its two lines do not meet. Decide: use ISO 9613-1, or interpolate in log-log form. ISO 9613-1 also gives the temperature and humidity effects of p. 149.
3. The book uses one symbol for two quantities: $\alpha$ (air attenuation, Eq. (6.41), and wall absorption coefficient, Eq. (6.43)); $B$ (reflected amplitude, Eqs. (6.15), (6.35), and susceptance, Eq. (6.48)). $K$ is a bulk modulus here but a spring constant in Chapter 1. $L$ is a tube length, not an inductance. The engine API must use different names.
4. Eqs. (6.30)-(6.34) use rms values; Eq. (6.15) and Eq. (6.26) use peak amplitudes. Confirm the factor $1/\sqrt{2}$ at every boundary between the two.
5. Fig. 6.2 is the 1933 Fletcher-Munson data. Modern ISO 226 contours differ, mainly at low frequencies. Decide which data set to ship, and check the license of the ISO table values.
6. Eq. (6.62) prints $\rho c^2/V\omega$. The meaning is $\rho c^2/(V\omega)$.
7. Eq. (6.63) ignores $R$, and the text says $Z_{\mathrm{mech}}$ of Eq. (6.66) has its maximum at $\omega_0$. With $R > 0$, the exact peak moves a little. Test the peak position with a tolerance that depends on $Q$.
8. The chapter gives no formula for the $Q$ of a Helmholtz resonator. Eq. (6.62) gives $Q = \omega_0\rho L'/(SR)$ (derived, not printed). $R$ must include wall loss and radiation loss (Chapters 7 and 8).
9. The Sabine constant 0.161 equals $24\ln 10/c$ for $c \approx 343$ m/s (derived). Decide whether `room::Sabine` keeps 0.161 or uses $c$ from `air::Medium`.
10. Eq. (6.52) ignores the plate thickness. Chapter 15 may give a better hole model. The end corrections 0.62$a$ and 0.85$a$ are low-frequency limits; Section 8.3 gives more detail.
11. The scan has printed pp. 152 and 153 in reverse order (pdf 166 and 165). `chapter.md` follows the printed order, but some text joins near pp. 151-154 and at Eq. (6.56) are wrong (see the stage-2 report).
