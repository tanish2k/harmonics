---
chapter: 3
title: "Two-Dimensional Systems: Membranes and Plates"
---
# Chapter 3 summary: Two-Dimensional Systems: Membranes and Plates

## Overview

This chapter extends the string and the bar of Chapter 2 to two dimensions.
A membrane gets its restoring force from tension only, so it is a 2-D string. A plate gets its restoring force from bending stiffness, so it is a 2-D bar.
The chapter finds the normal modes of rectangular and circular membranes, and of circular, elliptical, rectangular and square plates with free, clamped and simply supported edges.
Membrane modes use sines or Bessel functions, and their frequencies are not harmonic. Plate modes have frequencies that scale with $c_L h / L^2$.
In square and nearly square plates, modes mix. Poisson coupling then gives the ring mode and the X mode, which violin makers use to tune plates.
Wood plates are orthotropic, so the same patterns occur at a length-to-width ratio set by the stiffness ratio.
Later sections add bending stiffness to a membrane, curvature (shallow shells), large-amplitude effects (pitch glide), and the driving-point impedance of bars and plates.
These results are the base for drums, cymbals, gongs, bells and the plates of guitars and violins.

## Sections

### Introduction (p. 65)
- The chapter treats continuous 2-D vibrators with and without stiffness.
- A membrane has no stiffness of its own. It needs external tension, as a string does.
- A plate has stiffness, as a bar does. Its edges can be free or held, with or without tension.

### 3.1. Wave Equation for a Rectangular Membrane (p. 65)
- A force balance on a small element under uniform tension $T$ gives the 2-D wave equation, Eq. (3.1), with speed $c = \sqrt{T/\sigma}$ (Fig. 3.1).
- Separation of variables gives three ordinary equations, Eq. (3.2) and the equations after it.
- Fixed edges give products of sines, Eq. (3.3), and the mode frequencies of Eq. (3.4).
- The modes behave as two independent sets of string modes, one along $x$ and one along $y$ (Fig. 3.2).

### 3.2. Square Membranes: Degeneracy (p. 68)
- When $L_x = L_y$, the $(m,n)$ and $(n,m)$ modes have one frequency. They are degenerate.
- Any mix $a z_{mn} + b z_{nm}$ with $a^2 + b^2 = 1$ is also a normal mode, Eq. (3.5). Its nodal lines change with $a$ and $b$ (Fig. 3.3).
- A string under a point force takes a triangle shape with finite deflection. A membrane under a point force has a deflection that grows without limit, Eq. (3.6) and Fig. 3.4.

### 3.3. Circular Membranes (p. 69)
- In polar coordinates the wave equation becomes Eq. (3.7). It separates into a radial Bessel equation and an angular equation, Eq. (3.8).
- The radial part is $J_m(kr)$ with $k = \omega/c$. The fixed edge sets $ka$ equal to a zero of $J_m$ (Fig. 3.5).
- Mode $(m,n)$ has $m$ nodal diameters and $n$ nodal circles, and the edge counts as one circle.
- Fig. 3.6 gives the first modes and their frequencies relative to the $(0,1)$ mode. The ratios are not integers.

### 3.4. Real Membranes: Stiffness and Air Loading (p. 70)
- Air loading lowers mode frequencies. Bending stiffness and shear stiffness raise them.
- In thin membranes, air loading is the largest effect. Free air lowers the lowest modes most.
- An enclosed air volume (a kettle) raises the axisymmetric modes, mainly $(0,1)$. It increases the drop of modes such as $(1,1)$ and $(2,1)$. Chapter 18 gives details.
- Shear stiffness matters only at large amplitude. Bending stiffness comes back in Section 3.12.

### 3.5. Waves in a Thin Plate (p. 71)
- A plate carries longitudinal, shear, torsional and bending waves. Each edge can be free, clamped or simply supported.
- In a plate, the longitudinal speed $c_L$ includes the factor $1 - \nu^2$, Eq. (3.9). In a large solid, the speed $c'_L$ is Eq. (3.10) (Fig. 3.7).
- Shear and torsional waves move at about 60 % of the longitudinal speed. They radiate little sound.
- The bending wave equation is fourth order in space, Eq. (3.11). Its harmonic form is Eq. (3.12).
- Bending waves are dispersive: speed grows as $\sqrt{f}$, Eq. (3.13), and frequency grows as $k^2$, Eq. (3.14).

### 3.6. Circular Plates (p. 72)
- The solution mixes ordinary and modified Bessel functions with a $\cos(m\phi + \alpha)$ factor, Eq. (3.15).
- A clamped edge needs zero displacement and zero slope. This gives the $k_{mn}a$ values on p. 73 and Table 3.1.
- For a free edge, $(2,0)$ is the lowest mode (Table 3.2). Table 3.3 gives the simply supported edge.
- Chladni's law: one more nodal circle raises the frequency about as much as two more nodal diameters. For a flat plate, $f \propto (m + 2n)^2$ at high order; curved plates have a smaller exponent (Fig. 3.8).

### 3.7. Elliptical Plates (p. 74)
- Eq. (3.16) estimates the frequency of a clamped ellipse with small eccentricity.
- An ellipse with $a/b = 2$ has higher frequencies than a circle of equal area.
- Nodal patterns of ellipses look like those of rectangles with a similar shape.

### 3.8. Rectangular Plates (p. 75)
- Three edge conditions on four edges give 27 cases. The chapter treats only the cases with the same condition on all edges.
- 3.8.1 Simply supported edges: the shapes are sines, Eq. (3.17), and the frequencies follow Eq. (3.18). Nodal lines stay parallel to the edges.
- In plates, $(m,n)$ counts interior nodal lines, so the fundamental is $(0,0)$. This differs from the membrane convention.
- 3.8.2 Free edges: there is no closed form. Rayleigh-Ritz methods and the Leissa (1969) survey give the values.
- A narrow free plate acts as a free bar, Eq. (3.19). Poisson's ratio couples bending in the two directions, so nodal lines curve (anticlastic bending, Fig. 3.9).
- As $L_x/L_y$ goes to 1, the $(2,0)$ and $(0,2)$ beam modes mix into two new modes (Fig. 3.10, Fig. 3.11).

### 3.9. Square Plates (p. 78)
- Adding or subtracting the $(2,0)$ and $(0,2)$ sign patterns predicts the nodal lines of the ring mode and the X mode (Fig. 3.12).
- Poisson coupling helps the X mode and adds stiffness to the ring mode. The ring mode is higher, Eq. (3.20).
- The sum and difference of $(2,1)$ and $(1,2)$ keep the same frequency, so these stay degenerate.
- The lowest free mode is the $(1,1)$ twisting mode, Eq. (3.21). Fig. 3.13 gives the first 10 free modes for $\nu = 0.3$.
- A pair $(m,n)$ and $(n,m)$ splits when $m - n$ is an even number. Fig. 3.14 shows measured frequencies of an aluminum plate against $L_x/L_y$.

### 3.10. Square and Rectangular Plates with Clamped Edges (p. 81)
- The clamped square fundamental is $f_{00} = 1.654\,c_L h/L^2$ (Fig. 3.15).
- Compared with a free plate, the clamped $(1,1)$ mode is about 10 times higher, and three modes lie below it.
- The clamped X mode and ring mode differ by only about 0.5 %.
- Table 3.4 gives relative frequencies for $L_x/L_y$ from 1 to infinity.

### 3.11. Rectangular Wood Plates (p. 82)
- Wood is orthotropic: it has different properties along the grain (L), across the rings (R) and through the rings (T). The Poisson's ratios obey a reciprocity rule (p. 82).
- A quarter-cut plate needs four constants: $E_x$, $E_y$, $G$ and $\nu_{xy}$.
- Square-plate patterns occur in a wood plate when $L_x/L_y = (E_L/E_R)^{1/4}$. For Sitka spruce this ratio is about 1.9 (Fig. 3.16, Fig. 3.17).
- Violin makers use the ring mode, the X mode and the twisting mode to tune free plates (Fig. 3.18).
- Isotropic formulas change for wood when you replace $E$ by $E_x$ or $E_y$ and $\nu^2$ by $\nu_{xy}\nu_{yx}$. Eqs. (3.18'), (3.19'), (3.21') and (2.73') show this.

### 3.12. Bending Stiffness in a Membrane (p. 85)
- A stiff membrane gets a fourth-order term, as a stiff string does in Chapter 2, Eq. (3.22).
- A Bessel trial solution gives a dispersion relation, Eq. (3.23), and the frequency of Eq. (3.24).
- For a Mylar timpani head the stiffness term is very small (p. 86).

### 3.13. Shallow Spherical Shells (p. 86)
- A curved shell has more mode types, but its lowest modes are mostly flexural.
- A curvature term with Airy's stress function $F$ adds to the plate equation, Eqs. (3.25) and (3.26).
- Curvature raises frequencies. A clamped shell with dome height equal to its thickness is about 40 % above the flat plate.
- In a thin shell, frequency first falls with amplitude, has a minimum near $A \approx 0.8H$, then rises (Fig. 3.19). Thicker shells behave in the same way (Fig. 3.20).
- A shell has five possible edge conditions. Some let the edge move in its plane.

### 3.14. Nonlinear Vibrations in Plates and Shallow Shells (p. 88)
- At large amplitude, a flat plate stretches. This hardening effect raises the frequency about as $(A/h)^2$, Eq. (3.27).
- A shallow shell can harden or soften. With a fixed edge, it softens when its dome height is more than its thickness.
- Spherical, cylindrical and conical shells soften. Shells with two curvatures can do both.
- A small Chinese opera gong glides up about two semitones after a strike, because it softens at large amplitude.
- Nonlinearity makes harmonics. At small amplitude, $A_2 \propto A_1^2$ and $A_3 \propto A_1^3$.

### 3.15. Driving Point Impedance (p. 89)
- Driving-point impedance uses force and velocity at one point. Transfer impedance uses two points.
- An impedance head holds a force gauge and an accelerometer (Fig. 3.21). Its own mass adds to the result, Eq. (3.28).
- A shaker drives the structure with a swept sine or noise. The result is the frequency response function.
- 3.15.1: An infinite bar has a complex flexural impedance that grows as $\sqrt{f}$, Eq. (3.29). An infinite thin plate has a real, constant impedance, Eq. (3.30).
- 3.15.2: A finite structure adds peaks and dips to the infinite curve (Fig. 3.22). Impedance minima are resonances. Impedance maxima are antiresonances.
- The drive point decides which modes appear. A mode with a node near the drive point is missing (Fig. 3.23).

## Key equations

| Eq. | Equation | Meaning | Symbols |
|---|---|---|---|
| (3.1) | $\frac{\partial^2 z}{\partial t^2} = c^2\nabla^2 z$ | Membrane wave equation | $c = \sqrt{T/\sigma}$; $T$ tension per unit length, $\sigma$ mass per unit area |
| (3.3) | $z_{mn} = \sin\frac{m\pi x}{L_x}\sin\frac{n\pi y}{L_y}(M\sin\omega t + N\cos\omega t)$ | Rectangular membrane modes, fixed edges | $m, n = 1, 2, \ldots$ |
| (3.4) | $f_{mn} = \frac{1}{2}\sqrt{\frac{T}{\sigma}}\sqrt{\frac{m^2}{L_x^2} + \frac{n^2}{L_y^2}}$ | Rectangular membrane frequencies (print has $1/2\pi$; see Open questions) | $L_x$, $L_y$ sides |
| (3.5) | $z = (a z_{mn} + b z_{nm})\cos\omega_{mn}t$, $a^2 + b^2 = 1$ | Degenerate mode mix in a square membrane | $a$, $b$ mix weights |
| (3.7) | $\frac{\partial^2 z}{\partial t^2} = c^2\left(\frac{\partial^2 z}{\partial r^2} + \frac{1}{r}\frac{\partial z}{\partial r} + \frac{1}{r^2}\frac{\partial^2 z}{\partial \phi^2}\right)$ | Wave equation in polar form | $r$, $\phi$ |
| (3.8), p. 70 | $z = J_m(kr)\cos(m\phi)e^{j\omega t}$, $f_{mn} = \frac{j_{mn}}{2\pi a}\sqrt{T/\sigma}$ | Circular membrane modes | $j_{mn}$ $n$-th zero of $J_m$; $a$ radius |
| (3.9) | $c_L = \sqrt{\frac{E}{\rho(1 - \nu^2)}}$ | Longitudinal wave speed in a plate | $E$ Young's modulus, $\rho$ density, $\nu$ Poisson's ratio |
| (3.11) | $\frac{\partial^2 z}{\partial t^2} + \frac{Eh^2}{12\rho(1 - \nu^2)}\nabla^4 z = 0$ | Bending wave equation of a thin plate | $h$ thickness |
| p. 72 | $k^2 = \frac{\sqrt{12}\,\omega}{c_L h}$ | Bending wavenumber | $k$ wavenumber |
| (3.13) | $v(f) = \sqrt{1.8 f h c_L}$ | Bending wave speed (dispersive) | $v$ phase velocity |
| (3.14) | $f = 0.0459\,h c_L k^2$ | Frequency from wavenumber | constant $= 1/(2\pi\sqrt{12})$ |
| (3.15) | $Z = \cos(m\phi + \alpha)[AJ_m(kr) + BI_m(kr)]$ | Circular plate mode shape | $I_m$ modified Bessel function |
| (3.16) | $f \approx \frac{0.291 c_L h}{a^2}\sqrt{1 + \frac{2}{3}\left(\frac{a}{b}\right)^2 + \left(\frac{a}{b}\right)^4}$ | Clamped elliptical plate, fundamental | $a$, $b$ semi-axes |
| (3.18) | $f_{mn} = 0.453\,c_L h\left[\left(\frac{m+1}{L_x}\right)^2 + \left(\frac{n+1}{L_y}\right)^2\right]$ | Simply supported rectangular plate | $m, n = 0, 1, \ldots$ count interior nodal lines |
| (3.19) | $f_n = \frac{0.113h}{L^2}\sqrt{\frac{E}{\rho}}[3.0112^2, 5^2, \ldots, (2n+1)^2]$ | Free bar limit of a narrow plate | $L$ length |
| (3.20) | $\frac{f_+}{f_-} = \sqrt{\frac{1 + 0.7205\nu}{1 - 0.7205\nu}}$ | Ring mode to X mode ratio, free square plate | $f_+$ ring, $f_-$ X |
| (3.21) | $f_{11} = \frac{h c_L}{L^2}\sqrt{\frac{1 - \nu}{2}}$ | Twisting mode of a free square plate | valid for $L_x > 6h$ |
| p. 82 | $\frac{L_x}{L_y} = \left(\frac{E_L}{E_R}\right)^{1/4}$ | Wood plate ratio for square-like modes | $E_L$, $E_R$ along and across grain |
| (3.18') | $f_{mn} = 0.453h\left[c_x\left(\frac{m+1}{L_x}\right)^2 + c_y\left(\frac{n+1}{L_y}\right)^2\right]$ | Orthotropic simply supported plate | $c_x = \sqrt{E_x/\rho(1 - \nu_x\nu_y)}$, $c_y$ likewise |
| (3.22) | $\frac{\partial^2 z}{\partial t^2} = c^2\nabla^2 z - S^4\nabla^4 z$ | Membrane with bending stiffness | $S^4 = \frac{h^2E}{12\rho(1 - \nu^2)}$ |
| (3.24) | $f = \frac{ck}{2\pi}\sqrt{1 + \frac{k^2S^4}{c^2}}$ | Frequency of a stiff membrane mode | $k = j_{mn}/a$ |
| (3.25), (3.26) | $\ddot z + \frac{Eh^2}{12\rho(1 - \nu^2)}\nabla^4 z + \frac{\nabla^2 F}{R} = 0$, $\nabla^4 F = \frac{hE}{R}\nabla^2 z$ | Shallow spherical shell | $R$ radius of curvature, $F$ Airy stress function |
| (3.27) | $f \simeq f_0\left[1 + 0.16\left(\frac{A}{h}\right)^2\right]$ | Large-amplitude plate (hardening) | $A$ amplitude |
| (3.28) | $Z'_1 = Z_1 + j\omega m$ | Impedance head mass correction | $m$ mass below the force gauge |
| (3.29) | $\tilde{Z}(f) = \mu v(f)\frac{1 + j}{2}$ | Flexural input impedance, infinite bar | $\mu$ mass per unit length |
| (3.30) | $Z = 8\sqrt{B\sigma}$, $B = \frac{Eh^3}{12(1 - \nu^2)}$ | Input impedance, infinite thin plate (real, constant) | $B$ flexural stiffness |

## Concepts

| Term | Definition |
|---|---|
| Membrane | A thin sheet with no stiffness. Tension gives all of its restoring force. |
| Plate | A thin flat solid. Bending stiffness gives its restoring force. |
| Area density $\sigma$ | Mass per unit area of a membrane or plate. |
| Surface tension $T$ | Force per unit length of edge in a stretched membrane. |
| Separation of variables | Writing $z(x,y,t)$ as a product of one-variable functions to get ordinary equations. |
| Mode $(m,n)$ (membrane) | Rectangle: half-waves along $x$ and $y$. Circle: $m$ nodal diameters, $n$ nodal circles with the edge included. |
| Mode $(m,n)$ (plate) | Numbers of interior nodal lines (rectangle) or nodal diameters and circles (circle). Edge use differs by boundary; see Open questions. |
| Degenerate modes | Different mode shapes with the same frequency. Any mix of them is also a mode. |
| Nodal line | A line on the surface that does not move in a mode. |
| Bessel function $J_m$ | Radial solution of the wave equation in a circle. |
| Modified Bessel function $I_m$ | Growing (non-oscillating) radial solution; needed for plates. |
| Bessel zero $j_{mn}$ | The $n$-th value of $x$ where $J_m(x) = 0$. It sets circular membrane frequencies. |
| Air loading | Air that moves with the surface. It adds mass and lowers frequencies. |
| Shear stiffness | Resistance of a sheet to stretch into a curved shape (as paper on a ball). |
| Bending (flexural) stiffness $B$ | Resistance to bending: $Eh^3/12(1 - \nu^2)$ per unit width. |
| Poisson's ratio $\nu$ | Ratio of side contraction to length extension. About 0.3 for most materials. |
| Quasi-longitudinal wave | Compression wave in a bar or plate, with free side motion. |
| Bending wave | Transverse wave in a plate. Its speed grows with $\sqrt{f}$ (dispersion). |
| Dispersion | Wave speed that changes with frequency. |
| Free / clamped / simply supported | Edge free to move; edge with zero motion and zero slope; edge with zero motion and free rotation (hinged). |
| Chladni pattern | Sand on a driven plate collects on the nodal lines and shows the mode. |
| Chladni's law | One nodal circle adds about as much frequency as two nodal diameters. |
| Anticlastic bending | Bending in one direction makes opposite curvature in the other direction. |
| Beam mode | A plate mode that looks like a mode of a bar, for example $(2,0)$. |
| Ring mode / X mode | Sum and difference of the $(2,0)$ and $(0,2)$ beam modes. Nodal line is a ring or an X. |
| Poisson coupling | Elastic coupling between bending in two directions. It splits ring and X frequencies. |
| Twisting mode $(1,1)$ | Lowest free-plate mode. Opposite corners move together. |
| Orthotropic | Different elastic properties along three perpendicular axes, as in wood. |
| Quarter-cut plate | Wood cut along radii, so the growth rings are perpendicular to the plate. |
| Shallow spherical shell | A slightly curved plate (a dome). Curvature adds membrane stiffness. |
| Airy stress function $F$ | A potential whose derivatives give the in-plane stresses in a shell. |
| Hardening / softening | Frequency rises / falls as amplitude increases. |
| Pitch glide | Pitch change during a note decay, caused by a nonlinear stiffness. |
| Driving-point impedance | Force divided by velocity at the same point. |
| Transfer impedance | Force at one point divided by velocity at another point. |
| Impedance head | A sensor with a force gauge and an accelerometer in one body. |
| Frequency response function | Admittance or impedance as a function of frequency. |
| Resonance / antiresonance | Impedance minimum (admittance peak) / impedance maximum (admittance dip). |

## Figures

| Fig. | Shows | Can we compute it? |
|---|---|---|
| 3.1 | Forces on a membrane element (p. 66) | no: schematic drawing |
| 3.2 | Nodal patterns of six rectangular membrane modes (p. 67) | yes: zero lines of Eq. (3.3) |
| 3.3 | Three mixes of $z_{13}$ and $z_{31}$ in a square membrane (p. 68) | yes: Eq. (3.5); the $a$, $b$ values are not printed, so fit them |
| 3.4 | Point force on a string and on a membrane (p. 68) | yes: triangle for the string, log profile of Eq. (3.6) for the membrane |
| 3.5 | $J_0$, $J_1$, $J_2$ for $0 \le x \le 10$ (p. 69) | yes: `special::bessel` |
| 3.6 | First 12 circular membrane modes with relative frequencies (p. 70) | yes: ratios of Bessel zeros $j_{mn}/j_{01}$ |
| 3.7 | Pure and quasi-longitudinal waves (p. 71) | no: schematic drawing |
| 3.8 | Circular plate nodal patterns, free and clamped edges (p. 74) | yes: Eq. (3.15) with edge conditions, or FEM |
| 3.9 | Chladni photos of free rectangular plates, $L_x/L_y$ = 2 and 3/2 (p. 76) | partly: FEM gives the patterns; the photos are measured |
| 3.10 | $(2,0)$/$(0,2)$ mode shapes for $L_x/L_y$ from 4 to 1 (p. 77) | yes: FEM sweep of a free rectangular plate |
| 3.11 | Normalized frequency $Bf$ of the two modes against $L_x/L_y$ (p. 77) | yes: FEM sweep; normalization $B$ is in the caption; needs $\nu$ (not printed) |
| 3.12 | Sign-pattern construction of four combination modes (p. 78) | yes: sum of sign maps of the beam-mode products |
| 3.13 | First 10 modes of a free square plate, $\nu = 0.3$, with ratios (p. 79) | yes: FEM (free Kirchhoff plate) |
| 3.14 | Measured mode frequencies of an aluminum plate against $L_x/L_y$ (p. 80) | partly: FEM gives the lines; the points are measured data; plate size not given |
| 3.15 | First 8 modes of a clamped square plate with ratios (p. 81) | yes: FEM (clamped plate) |
| 3.16 | Measured mode frequencies of a quarter-cut spruce plate (p. 83) | partly: orthotropic FEM; points are measured; $G$, $h$ and size not given |
| 3.17 | Chladni photos of $A(2,0) + B(0,2)$ modes in spruce (p. 84) | partly: FEM shapes; photos are measured |
| 3.18 | Chladni patterns on viola top and back plates (p. 85) | no: measured photos; plate outline not given |
| 3.19 | Thin spherical cap: centre $B/H$ and $\omega/\omega_0$ against $A/H$ (p. 86) | no: the model (Fletcher, 1985) is not in this chapter; digitize the curves |
| 3.20 | Same as Fig. 3.19 for $h/H$ from 0.2 to 2.0 (p. 87) | no: same reason as Fig. 3.19 |
| 3.21 | Impedance head (p. 90) | no: schematic drawing |
| 3.22 | Driving-point impedance at the end of a free bar, $\delta_E$ = 0.01, 0.1, 1.0 (p. 91) | yes: modal sum of free-free bar modes (Chapter 2) with a loss factor; normalization needs a check |
| 3.23 | Driving-point admittance of a simply supported plate, centre and off-centre drive (p. 92) | yes: modal sum with Eqs. (3.17), (3.18); plate size and damping not given, so fit them |

## Data worth encoding

- Bessel zeros (p. 69): $J_0$: 2.405, 5.520, 8.654. $J_1$: printed 3.6, 7.0; exact values are 3.832 and 7.016.
- Circular membrane ratios (Fig. 3.6), $(m,n)$: ratio: (0,1) 1.000; (1,1) 1.594; (2,1) 2.136; (0,2) 2.296; (3,1) 2.653; (1,2) 2.918; (4,1) 3.156; (2,2) 3.501; (0,3) 3.600; (5,1) 3.652; (3,2) 4.060; (6,1) 4.154. Multiply by $(2.405/2\pi a)\sqrt{T/\sigma}$.
- Clamped circular plate $k_{mn}a$ (p. 73): 3.189, 4.612, 5.904; 6.306, 7.801, 9.400; 9.425, 10.965, 12.566 (rows $n$ = 1, 2, 3; columns $m$ = 0, 1, 2). Limit $(2n + m)\pi/2$. See Open questions for two values.
- Table 3.1 (clamped circular plate): $f_{01} = 0.4694\,c_L h/a^2$; ratios $f_{mn}/f_{01}$ for $m$ = 0 to 4:
  - $n = 1$: 1, 2.08, 3.41, 5.00, 6.82
  - $n = 2$: 3.89, 5.95, 8.28, 10.87, 13.71
  - $n = 3$: 8.72, 11.75, 15.06, 18.63, 22.47
- Table 3.2 (free circular plate): $f_{20} = 0.2413\,c_L h/a^2$; ratios $f_{mn}/f_{20}$ for $m$ = 0 to 5:
  - $n = 0$: -, -, 1, 2.328, 4.11, 6.30
  - $n = 1$: 1.73, 3.91, 6.71, 10.07, 13.92, 18.24
  - $n = 2$: 7.34, 11.40, 15.97, 21.19, 27.18, 33.31
- Table 3.3 (simply supported circular plate): $f_{01} = 0.2287\,c_L h/a^2$; ratios for $m$ = 0 to 2:
  - $n = 1$: 1, 2.80, 5.15
  - $n = 2$: 5.98, 9.75, 14.09
  - $n = 3$: 14.91, 20.66, 26.99
- All table values match the page images (checked in stage 2).
- Elliptical plate: constant 0.291 in Eq. (3.16); $a/b = 2$ is about 34 % above a circle of equal area (p. 74).
- Rectangular plate constants: 0.453 (Eq. (3.18), equals $\pi/(2\sqrt{12})$); 0.113 and 3.0112 (Eq. (3.19)); 0.0459 (Eq. (3.14)).
- Free square plate, $\nu = 0.3$ (Fig. 3.13): (1,1) 1.00; (2,0)-(0,2) 1.52; (2,0)+(0,2) 1.94; (2,1) 2.71; (1,2) 2.71; (2,2) 4.81; (3,0) 5.10; (0,3) 5.10; (3,1)-(1,3) 5.30; (3,1)+(1,3) 6.00.
- Clamped square plate (Fig. 3.15): $f_{00} = 1.654\,c_L h/L^2$; (0,0) 1.00; (1,0) 2.04; (0,1) 2.04; (1,1) 3.01; (2,0)-(0,2) 3.66; (2,0)+(0,2) 3.67; (2,1) 4.58; (1,2) 4.58.
- Table 3.4 (clamped rectangular plates, relative to $1.654\,c_L h/L_y^2$), for $L_x/L_y$ = 1, 1.5, 2, 2.5, 3, infinity:
  - (0,0): 1.00, 0.75, 0.68, 0.66, 0.64, 0.62
  - (0,1): 2.04, 1.88, 1.82, 1.79, 1.78, 1.72
  - (1,0): 2.04, 1.16, 0.88, -, -, -
  - (1,1): 3.01, 2.27, 2.02, 1.91, 1.86, 1.72
- Poisson coupling constant 0.7205 (Eq. (3.20)). Typical $\nu \approx 0.3$ (p. 71).
- Fig. 3.11 normalization: $B = 2.21(L_x^2/h)\sqrt{\rho(1 - \nu^2)/E}$.
- Sitka spruce (p. 82): $E_L/E_R = 12.8$, $\nu_{RL} = 0.029$, $\nu_{LR} = 0.37$. Predicted ratio 1.9; measured ring/X ratio about 2.08 (p. 83).
- Mylar timpani head (p. 86): $E = 3.5 \times 10^9$ N/m², $h = 1.9 \times 10^{-4}$ m, $a = 0.328$ m, $\rho = 1.38 \times 10^3$ kg/m³, $\sigma = 0.262$ kg/m², $c = 100$ m/s, $S^4 = 8.7 \times 10^{-3}$ m⁴/s². This gives $T = c^2\sigma \approx 2620$ N/m (computed).
- Shells: clamped shell with $H = h$ is about 40 % above a flat plate (p. 88). Fixed edge, $H = 2h$: about 2 times the flat plate at small amplitude, 1.6 times at $A = h$, and about 10 % lower frequency at $A = h$ (pp. 88-89).
- Thin cap (Fig. 3.19): frequency minimum near $A \approx 0.8H$; second harmonic is zero for $A_1 \ge 0.8H$ (p. 89). Fig. 3.20: frequency is above $\omega_0$ for $A$ above about $2H$.
- Opera gong: pitch rises about two semitones; initial frequency about 12 % low (p. 89).
- Fig. 3.22: loss factors $\delta_E$ = 0.01, 0.1, 1.0; horizontal axis $(L/4)\sqrt{\omega/c_L K}$.
- Fig. 3.23: frequency range 0 to 160 Hz; centre drive and off-centre drive.

## Experiments and playgrounds

Most plate and membrane modes are in the audible range, so no time-scale control is necessary.
Each playground shows the field in a WebGPU canvas and plays the sound through the AudioWorklet.

| Idea | Learner changes | Learner sees | Learner hears | Engine part | Check |
|---|---|---|---|---|---|
| Rectangular drum | $L_x$, $L_y$, $T$, $\sigma$, strike point, pickup point | Animated mode shapes; nodal lines; spectrum lines with mode labels | An inharmonic drum tone; some modes go silent when the strike is on their nodal line | `modal::Membrane` (rectangle) + `osc::Resonator` bank | Eq. (3.4) with factor 1/2; Fig. 3.2 |
| Degenerate square | Mix angle for $a$, $b$; small detune of $L_y$ | Nodal line that turns and bends as the mix changes | One steady tone; with detune, beats between the two modes | `modal::Membrane`, `viz::Chladni` | Eq. (3.5); Fig. 3.3 |
| String versus membrane | Loaded radius $r$, force $F$, tension | Triangle (string) and log funnel (membrane) | No sound (static case) | `analysis::PointLoad` (closed form) | Eq. (3.6) with the corrected factor; Fig. 3.4 |
| Circular drum | Radius $a$, $T$, $\sigma$, strike radius and angle | Bessel modes in 3-D; strike map; spectrum against harmonic grid | A drum tone with inharmonic partials; a centre strike gives only $(0,n)$ modes | `modal::Membrane` (circle), `special::bessel`, `osc::Resonator` | Fig. 3.5, Fig. 3.6; zeros on p. 69 |
| Draw-a-drum (FDTD) | Outline (drawn), tension, stiffness $S^4$, damping, strike | Wave field spreading and reflecting; mode peaks in a live spectrum | The sound of the drawn shape; brighter partials as stiffness rises | `fdtd::Membrane2d` | Eq. (3.4) for a rectangle; Fig. 3.6 for a circle; Eq. (3.24) |
| Wave speeds in a plate | Material, $h$, frequency | $c_L$, $c'_L$, $c_T$ and $v(f)$ curves; a click that spreads in time | A click that turns into a down-chirp after distance (high frequencies arrive first) | `material::Isotropic`, `fdtd::Plate2d` | Eqs. (3.9), (3.10), (3.13), (3.14) |
| Chladni plate | Shape (circle, square, rectangle), edge type, $L_x/L_y$, $\nu$, drive frequency (sweep) | Sand that collects on nodal lines; the driving-point admittance curve with a cursor | The drive tone gets loud at each resonance | `modal::PlateModes` (FEM data), `viz::Chladni`, `analysis::DrivingPoint` | Fig. 3.8, Fig. 3.13, Fig. 3.15; Tables 3.1-3.4 |
| Ring and X modes | $\nu$, $L_x/L_y$ near 1 | The two beam modes mix into ring and X shapes; frequency curves that veer apart | Two tones; the interval between them grows with $\nu$ | `osc::Mdof` (two coupled beam modes) and `modal::PlateModes` | Eq. (3.20); Fig. 3.10, Fig. 3.11, Fig. 3.12 |
| Wood plate tuning | $E_L/E_R$, $G$, $\nu_{LR}$, $L_x/L_y$, $h$; tap point | Mode lines against $L_x/L_y$; the ratio where ring and X appear | Tap tones of modes (1,1), X and ring, as a violin maker hears them | `material::Orthotropic`, `modal::PlateModes` (orthotropic FEM data) | p. 82 ratio $(E_L/E_R)^{1/4}$; Eq. (3.18'); Fig. 3.16, Fig. 3.17 |
| Stiff timpani head | $h$, $E$ of the head, tension, mode $(m,n)$ | Ideal and stiff frequencies side by side; percent shift | Upper partials a little sharp | `modal::Membrane` with Eq. (3.24) correction, `fdtd::Membrane2d` | Eq. (3.24); Mylar data on p. 86 |
| Gong pitch glide | Dome height $H$, thickness $h$, strike strength | Frequency against amplitude; decay of amplitude in time | Pitch that glides up (softening shell) or down (flat plate, hardening) | `osc::Duffing` (plate preset), `osc::ShellCap` | Eq. (3.27); Fig. 3.19; gong data on p. 89 |
| Impedance head lab | Drive point on bar or plate, loss factor, head mass $m$ | $\lvert Z\rvert$ or $\lvert Y\rvert$ against frequency; Nyquist circles; missing modes at nodes | Swept-sine response that swells at resonances | `analysis::DrivingPoint`, `analysis::FreqResponse` | Eqs. (3.28)-(3.30); Fig. 3.22, Fig. 3.23 |

## Engine parts this chapter needs

Shared rules for all parts:
- Keep one Rust core with `f64` state. Export it through plain C-ABI functions to WASM for the AudioWorklet, and through PyO3 for the marimo notebooks (ADR 0002).
- Give each model `process(block)` for real-time audio (no allocation) and `simulate(params, t) -> arrays` for notebooks and tests.
- Compute plate modes offline with scikit-fem. Ship them as versioned data files in dimensionless form ($\lambda^2$, shapes on a grid). Scale them at run time.
- Use WebGPU only for display (field textures and particles). Keep the physics in the Rust core.

| Part | Inputs | Outputs | Numerical method | Validation target |
|---|---|---|---|---|
| `special::bessel` | Order $m$, argument $x$ | $J_m$, $J'_m$, $I_m$, $I'_m$; zeros $j_{mn}$; plate edge roots | Power series for small $x$, asymptotic form for large $x$, backward recurrence between; Newton iteration for zeros from McMahon start values | Zeros on p. 69 (exact values); Fig. 3.5; clamped roots against Table 3.1 ratios (all within 0.1 %) |
| `modal::Membrane` | Shape (rectangle or circle), $L_x$, $L_y$ or $a$, $T$, $\sigma$, optional $S^4$, strike and pickup points, $Q$ per mode | Mode list ($f$, shape, gain); audio through an `osc::Resonator` bank or `synth::PartialBank` | Closed form: Eq. (3.3) and Eq. (3.4) (factor 1/2); $J_m(j_{mn}r/a)\cos m\phi$; gain = shape at strike times shape at pickup; stiffness shift by Eq. (3.24) | Eq. (3.4) to round-off; Fig. 3.6 ratios (exact Bessel values; printed values within 0.6 %); Fig. 3.2 nodal lines; Eq. (3.24) with the p. 86 data |
| `fdtd::Membrane2d` | Grid size, $\Delta x$, mask (shape), $c$, $S^4$, loss, strike, pickup | Field $z(x,y,t)$ (texture for WebGPU), pickup audio, energy | Explicit leapfrog; 5-point Laplacian; 13-point biharmonic for stiffness; CFL limit $c\Delta t/\Delta x \le 1/\sqrt{2}$ (stricter with $S^4$); oversampled audio | Spectral peaks of a rectangle against Eq. (3.4) (error falls as $\Delta x^2$); circle against Fig. 3.6 within the staircase error; energy constant with zero loss; Eq. (3.24) shift |
| `fdtd::Plate2d` | Grid, mask, $E$, $\rho$, $\nu$, $h$, edge type, loss, force input | Field, pickup audio, drive-point velocity | Explicit scheme for Eq. (3.11) with a 13-point biharmonic stencil; ghost points for clamped and free edges; stability limit on $\Delta t \propto \Delta x^2$ | Simply supported rectangle against Eq. (3.18) (exact modes on the grid); dispersion against Eq. (3.13); free square against Fig. 3.13 ratios; clamped square against Fig. 3.15 |
| `fem::plate_modes` (offline Python, scikit-fem) | Outline (circle, ellipse, rectangle, violin plate), edge type, isotropic $\nu$ or orthotropic $D_x$, $D_y$, $D_{xy}$; optional shell curvature $R$ | Dimensionless $\lambda^2$, mode shapes on a grid, nodal-line polylines, modal masses | Kirchhoff plate with Morley elements; generalized eigenproblem $K\phi = \omega^2 M\phi$ (sparse shift-invert); shell term from Eqs. (3.25), (3.26) | Tables 3.1-3.3 (within 0.5 %); Table 3.4; Fig. 3.13 and Fig. 3.15 ratios; Eqs. (3.16), (3.18), (3.20), (3.21); Fig. 3.10 and Fig. 3.11 sweeps; orthotropic Eq. (3.18') and p. 82 ratio; Kalnins value (+40 %) on p. 88 |
| `modal::PlateModes` (run time) | Data set id, material ($E$, $\rho$, $\nu$ or $c_L$), $h$, size, strike and pickup points, $Q$ per mode | Mode frequencies and shapes; audio through `osc::Resonator`; shapes for `viz::Chladni` | Scale $\lambda^2$ by $c_L h/L^2$ (Eq. (3.14)); bilinear interpolation of shapes; closed form for simply supported rectangles (Eqs. (3.17), (3.18)) | Equal to the FEM data to round-off; Eq. (3.18) exact; Tables 3.1-3.4 |
| `viz::Chladni` (WebGPU) | Shape grids, complex mix weights, drive frequency, particle count | Field shading, nodal lines, sand particles | Fragment shader for $\lvert Z\rvert$; compute shader moves particles down the gradient of $\lvert Z\rvert^2$ with noise | Nodal lines of Fig. 3.2, Fig. 3.6, Fig. 3.8, Fig. 3.12, Fig. 3.13, Fig. 3.15; mixes of Fig. 3.3 and Fig. 3.10 |
| `analysis::DrivingPoint` | Mode list (frequency, shape, modal mass, $Q$), drive point, response point, head mass $m$ | Complex driving-point and transfer impedance and admittance; magnitude, phase, Nyquist data | Modal sum $\tilde{Y} = j\omega\sum_n \phi_n(x_d)\phi_n(x_r)/[M_n(\omega_n^2 - \omega^2 + j\omega\omega_n/Q_n)]$; added mass by Eq. (3.28); infinite limits Eqs. (3.29), (3.30) | Fig. 3.23 (a centre drive excites only modes with odd sine indices $m+1$ and $n+1$ in Eq. (3.17)); Fig. 3.22 (free-free bar modes from Chapter 2); Eq. (3.30) as the mean level of a large damped plate; one mode equals `analysis::FreqResponse` |
| `material::Isotropic`, `material::Orthotropic` | $E$, $\rho$, $\nu$, $G$; or $E_L$, $E_R$, $G_{LR}$, $\nu_{LR}$ | $c_L$, $c'_L$, $c_T$, $v(f)$, $B$, $S^4$, $\nu_{RL}$, $c_x$, $c_y$ | Pure formulas | Eqs. (3.9), (3.10), (3.13), (3.14), (2.73'); reciprocity rule on p. 82; Mylar values on p. 86 ($c = 100$ m/s, $S^4 = 8.7 \times 10^{-3}$) |
| `osc::Mdof` (reuse from Chapter 1) | Two beam modes, coupling stiffness from $\nu$ | Ring and X frequencies and shapes | Symmetric 2x2 eigenproblem | Eq. (3.20); veering curves of Fig. 3.11 near $L_x/L_y = 1$ |
| `osc::Duffing` (reuse) and `osc::ShellCap` (new) | $f_0$, $h$ or $H$, amplitude, loss, strike | $x(t)$, instantaneous frequency, harmonics | Duffing preset fitted to Eq. (3.27); `ShellCap` uses a quadratic plus cubic stiffness, RK4 with oversampling | Eq. (3.27) at small $A/h$; Fig. 3.19 minimum near $A \approx 0.8H$; gong glide of about 12 % (p. 89) |
| `analysis::PointLoad` | $F$, $T$, $a$, loaded radius $r$ | Static profile of string and membrane | Closed form | Eq. (3.6) (corrected factor; see Open questions); Fig. 3.4 shape |

## Links to other chapters

- Chapter 1, Section 1.7 (Forced Oscillations): impedance, mobility and the Nyquist plot come back in Section 3.15.
- Chapter 1, Section 1.12 (Nonlinear Vibrations of a Simple System): hardening and softening springs explain Section 3.14.
- Chapter 2, Sections 2.5 and 2.6 (Simple Harmonic Solutions; Standing Waves): string modes, Eqs. (2.13) and (2.14), are the 1-D form of Eqs. (3.3) and (3.4).
- Chapter 2, Sections 2.15 and 2.16 (Bending Waves in a Bar; Bars with Fixed and Free Ends): Eq. (2.63) gives the free-bar limit of Eq. (3.19); Fig. 2.16 shows the neutral axis.
- Chapter 2, Section 2.18 (Vibrations of a Stiff String): the same method gives the stiff membrane of Section 3.12.
- Chapter 2, Section 2.20 (Torsional Vibrations of a Bar): $c_T$ (Fig. 2.23) and Eq. (2.73) feed Eqs. (3.21) and (2.73').
- Chapter 4, Sections 4.7 and 4.8 (Systems with Many Masses; Graphical Representation of Frequency Response Functions): mode mixing and response curves of plates.
- Chapter 5, Section 5.4 (Multimode Systems): nonlinear coupling of plate and shell modes.
- Chapter 7, Section 7.6 (Radiation from a Plane Source in a Baffle): sound radiation from vibrating plates.
- Chapter 9, Sections 9.4 and 9.5: modes of guitar plates and coupling of the top plate to the air cavity.
- Chapter 10, Section 10.5 (Violin Body Vibrations): free-plate tuning with the ring mode, the X mode and the twisting mode.
- Chapter 18 (Drums), Sections 18.2, 18.3 and 18.8: bending stiffness, air loading and the kettle (the text points there on p. 70).
- Chapter 20, Sections 20.1-20.2, 20.8-20.9, 20.11: cymbal modes (Chladni's law with $p < 2$), gong pitch glide, bell plates.
- Chapter 21 (Bells): curved shells and modal families.

## Open questions

1. Eq. (3.4) prints $1/2\pi$. Eq. (3.3) and the $\omega^2$ line before Eq. (3.4) give $f = \omega/2\pi = (c/2)\sqrt{\cdots}$. Use the factor 1/2. The review file marks this "as printed".
2. Eq. (3.6) prints $2F/T$. A force balance on the circle of radius $r$ gives $z = (F/2\pi T)\ln(a/r)$. Check Morse (1948, p. 176) before use.
3. Eq. (3.23) prints $k^2S^4/c^4$. Eqs. (3.22) and (3.24) need $k^4S^4/c^2$. Eq. (3.24) is correct.
4. The p. 86 example writes $k^2S^4/v^2$ and points to Eq. (3.22). It means $k^2S^4/c^2$ in Eq. (3.24). With $k = 10$ m⁻¹ this term is about $10^{-4}$, so the rise is about 0.005 %, not 0.5 %. Compare with Chapter 18, Section 18.2.
5. The $J_1$ zeros on p. 69 (3.6, 7.0) are rough. Use 3.832 and 7.016. The zero at $x = 0$ gives no membrane mode.
6. Fig. 3.6 has 12 modes, but the caption says 14. The printed ratios for (5,1) and (6,1) are 3.652 and 4.154; Bessel zeros give 3.647 and 4.132. Use a tolerance of 0.6 % against the print.
7. On p. 73, $k_{22}a = 9.400$ and $k_{23}a = 12.566$ do not agree with Table 3.1. The clamped edge equation gives 9.197 and 12.402, which give the table ratios 8.28 and 15.06. 12.566 is the asymptotic value $4\pi$. Also $k_{01}a$ is 3.196, not 3.189. Use computed roots.
8. Eq. (3.16) at $a = b$ gives $0.475\,c_L h/a^2$, which is 1.2 % above Table 3.1. For $a/b = 2$ it gives 37 %, not 34 %. Use the formula only as an estimate.
9. Eq. (3.20) with $\nu = 0.3$ gives 1.246. Fig. 3.13 gives $1.94/1.52 = 1.276$. Use FEM as the reference and Eq. (3.20) with a 3 % tolerance.
10. Eq. (3.21') prints $p$, $V_{yx}V_{xy}$ and "I" where $\rho$, $\nu_{yx}\nu_{xy}$ and 1 are meant. The first display on p. 65 has $\partial y^2$ under $F_x$; it must be $\partial x^2$. Eq. (3.5) sets $t$ in the subscript. All stay "as printed" in `chapter.md`.
11. Text errors: p. 78 writes $(2,1) - (0,2)$ for the X mode, which is $(2,0) - (0,2)$. p. 80 cites Eq. (3.19) for the twisting slope; Eq. (3.21) fits. p. 88 cites Figs. 3.19 and 3.29; Fig. 3.20 fits. p. 88 cites Section 1.11 for hardening; Section 1.12 fits.
12. Mode labels differ. The Fig. 3.8 caption gives $(n, m)$, but the text gives $m$ diameters and $n$ circles. Clamped and simply supported plates count the edge circle ($f_{01}$ is the fundamental); free plates do not ($f_{20}$). Rectangular plates start at $(0,0)$; membranes start at $(1,1)$. The engine must store the convention with each data set.
13. Eq. (3.19') writes "$c_x, c_y$". It means $c_x$ or $c_y$, set by the direction of the bar. Confirm.
14. Fig. 3.17 names panels (f) to (j), but the right column has no labels. Assume (f) to (j) are the right column from top to bottom.
15. Wood data are incomplete: $G_{LR}$, plate size and thickness for Fig. 3.16 are not given. Find them in Chapter 10 or in McIntyre and Woodhouse (1986).
16. The shell curves (Figs. 3.19, 3.20) need the Fletcher (1985) model. Chapter 20, Section 20.9 may give it. Until then, `osc::ShellCap` can only match the shape of the curves.
17. Eq. (3.27) does not name the edge condition or the mode. Find the source (Fletcher, 1985) before using 0.16 as a test constant.
18. Fig. 3.22: the normalization (with $K$ and a $1/f$ factor) needs Chapter 2 and Snowdon (1965). Fig. 3.23: plate size and damping are not given, so fit them.
19. Air loading (Section 3.4) has no formula here. Membrane models without air loading will be too high in frequency for real drums. Chapter 18 gives the correction.
