---
chapter: 3
title: "Two-Dimensional Systems: Membranes and Plates"
part: 1
book_pages: 65-94
pdf_pages: 80-109
stage: 2-transcribed
source_sha256: b784c3251102bead11f39a30a506441eb8833bd00c4e4b3628c22d60d9833675
generated_by: uv run harmonics-ingest assemble (edit pages/*.md, not this file)
---

<!-- page: book 65 / pdf 80 -->

# Chapter 3. Two-Dimensional Systems: Membranes and Plates

In this chapter, we will consider two-dimensional, continuous vibrating systems, with and without stiffness. An ideal membrane, like an ideal string, has no stiffness of its own, and thus, its oscillations depend upon the restoring force supplied by an externally applied tension. A plate, on the other hand, like a bar, can vibrate with fixed or free ends and with or without external tension.

## 3.1. Wave Equation for a Rectangular Membrane

The simplest two-dimensional system we can consider is a rectangular membrane with dimensions $L_{\mathrm{x}}$ and $L_{\mathrm{y}}$, with fixed edges, and with a surface tension $T$ that is constant throughout.

Consider an element with area density $\sigma$, as shown in Fig. 3.1. It has been displaced a small distance $dz$, and the surface tension $T$ acts to restore it to equilibrium. The forces acting on the edges $dx$ have the magnitude $T dx$, and their vertical components are $-T \sin \alpha dx$ and $-T \sin \beta dx$. For small $\alpha$ and $\beta$,

$$
\sin \alpha \simeq \tan \alpha = \left(\frac{\partial z}{\partial y}\right)_{y + d y}
$$

and

$$
\sin \beta \simeq \tan \beta = \left(\frac{\partial z}{\partial y}\right)_y.
$$

Therefore,

$$
F_y = - T d x \left[ \left(\frac{\partial z}{\partial y}\right)_{y + d y} - \left(\frac{\partial z}{\partial y}\right)_y \right] = - T d x \frac{\partial^2 z}{\partial y^2} d y.
$$

Similarly, the vertical component of the forces acting on the edges $dy$ is

$$
F_{\mathrm{x}} = - T d y \frac{\partial^2 z}{\partial y^2} d x.
$$
<!-- note: as printed: the book has dy^2 in the denominator; the derivation needs dx^2 -->

The total restoring force on element $dx dy$ is $F = F_{\mathrm{x}} + F_{\mathrm{y}}$, so the equation of

<!-- page: book 66 / pdf 81 -->

![Fig. 3.1](figures/fig-3-01.png)

**Fig. 3.1.** Forces on a rectangular membrane element.

motion $(F = ma)$ becomes

$$
T d x d y \left(\frac{\partial^2 z}{\partial x^2} + \frac{\partial^2 z}{\partial y^2}\right) = \sigma d x d y \frac{\partial^2 z}{\partial t^2}
$$
<!-- note: spurious \boxed frame removed (no box in print) -->

or

$$
\frac{\partial^2 z}{\partial t^2} = \frac{T}{\sigma} \left(\frac{\partial^2 z}{\partial x^2} + \frac{\partial^2 z}{\partial y^2}\right) = c^2 \nabla^2 z.
\tag{3.1}
$$

This is a wave equation for transverse waves with a velocity $c = \sqrt{T / \sigma}$. It is easily solved by writing the deflection $z(x,y,t)$ as a product of three functions, each of a single variable: $z(x,y,t) = X(x)Y(y)T(t)$. The second derivatives are

$$
\frac{\partial^2 z}{\partial x^2} = \frac{d^2 X}{d x^2} Y T, \quad \frac{\partial^2 z}{\partial y^2} = \frac{d^2 Y}{d y^2} X T, \quad \text{and} \quad \frac{\partial^2 z}{\partial t^2} = \frac{d^2 T}{d t^2} X Y,
$$

so that the equation becomes

$$
\frac{1}{T} \frac{d^2 T}{d t^2} = \frac{c^2}{X} \frac{d^2 X}{d x^2} + \frac{c^2}{Y} \frac{d^2 Y}{d y^2}.
\tag{3.2}
$$

This equation can only be true if each side of the equation is a constant, which we denote as $-\omega^2$. This gives two equations:

$$
\frac{d^2 T}{d t^2} + \omega^2 T = 0,
$$

with solutions $T(t) = E \sin \omega t + F \cos \omega t$, and

$$
\frac{1}{X} \frac{d^2 X}{d x^2} + \frac{\omega^2}{c^2} = - \frac{1}{Y} \frac{d^2 Y}{d y^2}.
$$

<!-- page: book 67 / pdf 82 -->

Again, each side must equal a constant, which we will call $k^2$. This gives

$$
\frac{d^2 X}{d x^2} + \left(\frac{\omega^2}{c^2} - k^2\right) X = 0,
$$

with solutions $X(x) = A \sin \sqrt{(\omega^2 / c^2) - k^2} x + B \cos \sqrt{(\omega^2 / c^2) - k^2} x$, and

$$
\frac{d^2 Y}{d y^2} + k^2 Y = 0,
$$

with solutions $Y(y) = C \sin ky + D \cos ky$. For a rectangular membrane of dimensions $L_x$ by $L_y$, fixed at all four sides, the boundary conditions require that $z = 0$ for $x = 0$, $x = L_x$, $y = 0$, and $y = L_y$. From the first condition, we see that $B = 0$; from the second,

$$
A \sin \sqrt{\frac{\omega^2}{c^2} - k^2} L_{\mathrm{x}} = 0, \quad \text{so} \quad \sqrt{\frac{\omega^2}{c^2} - k^2} L_{\mathrm{x}} = m \pi , \quad \text{and}
$$

$$
X (x) = A \sin \frac{m \pi x}{L_{\mathrm{x}}},
$$

with $m = 1,2,\ldots$. From the third, $D = 0$; and from the fourth, $C\sin kL_y = 0$, so $kL_y = n\pi$ and $Y(y) = C\sin(n\pi /L_y)y$, with $n = 1,2,\ldots$. Therefore,

$$
\begin{array}{l} z_{m n} = A \sin \frac{m \pi x}{L_{\mathrm{x}}} C \sin \frac{n \pi y}{L_{\mathrm{y}}} (E \sin \omega t + F \cos \omega t) \\ \quad = \sin \frac{m \pi x}{L_{\mathrm{x}}} \sin \frac{n \pi y}{L_{\mathrm{y}}} (M \sin \omega t + N \cos \omega t), \qquad m = 1, 2, \dots . \end{array}
\tag{3.3}
$$

To determine the modal frequencies, solve $\sqrt{(\omega^2 / c^2) - k^2} = m\pi / L_{\mathrm{x}}$ for $\omega$:

$$
\omega^2 = \left(\frac{m \pi}{L_{\mathrm{x}}}\right)^2 c^2 + k^2 c^2 = \left(\frac{m \pi}{L_{\mathrm{x}}}\right)^2 c^2 + \left(\frac{n \pi}{L_{\mathrm{y}}}\right)^2 c^2,
$$

and

$$
f_{m n} = \frac{1}{2 \pi} \sqrt{\frac{T}{\sigma}} \sqrt{\frac{m^2}{L_{\mathrm{x}}^2} + \frac{n^2}{L_{\mathrm{y}}^2}}, \quad m, n = 1, 2, \dots .
\tag{3.4}
$$
<!-- note: as printed: Eq. (3.3) and the omega^2 line above give a factor 1/2, not 1/(2 pi) -->

Comparison of Eqs. (3.3) and (3.4) with Eqs. (2.13) and (2.14), which describe the modes in a string, suggests that the normal modes of a rectangular membrane might be called two-dimensional string modes. Standing waves in the x direction appear to be independent of standing waves in the y direction. Some of the modes are illustrated in Fig. 3.2.

![Fig. 3.2](figures/fig-3-02.png)

**Fig. 3.2.** Some normal modes of a rectangular membrane.

<!-- page: book 68 / pdf 83 -->

## 3.2. Square Membranes: Degeneracy

In a square membrane $(L_{\mathrm{x}} = L_{\mathrm{y}})$, $f_{mn} = f_{nm}$; the $mn$ and $nm$ modes are said to be degenerate, since they have the same frequency. Although there are now fewer allowed frequencies, there are just as many characteristic functions as in the rectangular case. In fact, the membrane can vibrate with simple harmonic motion at a frequency $f_{mn}$ with any of an infinite number of different shapes corresponding to different values of $a$ and $b$ in the equation.

$$
z (x, y, t) = (a z_{m n} + b z_{n m}) \cos \omega_{m n t} \quad \text{where} \quad a^2 + b^2 = 1.
\tag{3.5}
$$
<!-- note: as printed: t is set in the subscript of omega_mn; read as cos(omega_mn t) -->

Various combinations of $z_{13}$ and $z_{31}$ are shown in Fig. 3.3.

An important difference between a string and a membrane is in the reaction to a force applied at a single point, as shown in Fig. 3.4. A string pulled aside by a force $F$ applied a distance $x$ from one end will deflect a distance $h$ so that $T(h / x)$ and $T[h / (L - x)]$ add up to $F$. An ideal membrane, on the other hand, cannot support a point force $F$, and the displacement theoretically becomes infinite no matter how small the force! If a force $F$ is applied to a small circle <!-- page: book 69 / pdf 84 --> of radius $r$ at the center of a membrane of radius $a$, the displacement becomes

![Fig. 3.3](figures/fig-3-03.png)

**Fig. 3.3.** Degenerate modes of vibration in a square membrane corresponding to different values of $a$ and $b$ in Eq. (3.5). Arrows point to the nodal lines (Morse, 1948).

![Fig. 3.4](figures/fig-3-04.png)

**Fig. 3.4.** Reaction of a string and membrane to a force applied at a point.

$$
z = \frac{2 F}{T} \ln \frac{a}{r},
\tag{3.6}
$$
<!-- note: as printed: a force balance on the circle 2 pi r gives F/(2 pi T), not 2F/T -->

which goes to infinity as $r\to 0$ (Morse, 1948, p. 176).

## 3.3. Circular Membranes

For a circular membrane, the wave equation [Eq. (3.1)] should be written in polar coordinates by letting $x = r \cos \phi$ and $y = r \sin \phi$.

$$
\frac{\partial^2 z}{\partial t^2} = c^2 \left(\frac{\partial^2 z}{\partial r^2} + \frac{1}{r} \frac{\partial z}{\partial r} + \frac{1}{r^2} \frac{\partial^2 z}{\partial \phi^2}\right).
\tag{3.7}
$$

We write solutions of the form $z(r, \phi, t) = R(r)\Phi(\phi)e^{j\omega t}$ leading to the equations:

$$
\frac{d^2 R}{d r^2} + \frac{1}{r} \frac{d R}{d r} + \left(\frac{\omega^2}{c^2} - \frac{m^2}{r^2}\right) R = 0,
$$

and

$$
\frac{d^2 \Phi}{d \phi^2} + m^2 \Phi = 0.
\tag{3.8}
$$

The solution to the second equation is $\Phi(\phi) = Ae^{\pm jm\phi}$. The first equation is a form of Bessel's equation $(d^2y / dx^2) + (1 / x)(dy / dx) + [1 - (m^2 / x^2)]y = 0$ with $y = R$ and $x = kr = \omega r / c$. The solutions are Bessel functions of order $m$. Each of these functions $J_0(x), J_1(x), \ldots, J_m(x)$ goes to zero for several values of $x$ as shown in Fig. 3.5.

$$
J_0 (x) = 0 \quad \text{when} \quad x = 2.405, 5.520, 8.654, \dots .
$$

$$
J_1 (x) = 0 \quad \text{when} \quad x = 0, 3.6, 7.0, \dots .
$$

![Fig. 3.5](figures/fig-3-05.png)

**Fig. 3.5.** First three Bessel functions.

<!-- page: book 70 / pdf 85 -->

![Fig. 3.6](figures/fig-3-06.png)

**Fig. 3.6.** First 14 modes of an ideal membrane. The mode designation $(m, n)$ is given above each figure and the relative frequency below. To convert these to actual frequencies, multiply by $(2.405 / 2\pi a)\sqrt{T / \sigma}$, where $a$ is the membrane radius.

The nth zero of $J_m(kr)$ gives the frequency of the $(m,n)$ mode, which has m nodal diameters and n nodal circles (including one at the boundary). In the fundamental $(0,1)$ mode, the entire membrane moves in phase. The first 14 modes of an ideal membrane and their relative frequencies are given in Fig. 3.6.

## 3.4. Real Membranes: Stiffness and Air Loading

The normal mode frequencies of real membranes may be quite different from those of an ideal membrane given in Fig. 3.6. The principal effects in the membrane acting to change the mode frequencies are air loading, bending stiffness, and stiffness to shear. In general, air loading lowers the modal frequencies, while the other two effects tend to raise them. In thin membranes, air loading is usually the dominant effect.

The effect on frequency of the air loading depends upon the comparative velocities for waves in the membrane and in air, and also upon whether the air is confined in any way. A confined volume of air (as in a kettledrum, for example) will raise the frequency of the axisymmetric modes, especially the $(0,1)$ mode. When a membrane vibrates in an unconfined sea of air, however, all the modal frequencies are lowered, the modes of lowest frequency being lowered the most. The confining effect of the kettle enhances this frequency lowering in the non-axisymmetric modes such as $(1,1)$ and $(2,1)$ (Rossing, 1982b). Further discussion will be given in Chapter 18.

Stiffness to shear is a second-order effect whose effect on frequency can be considerable if the amplitude of vibration is not small. Stiffness to shear is encountered when one tries to distort a sheet of paper so that it will fit snugly around a bowling ball, for example (Morse and Ingard, 1968). It is quite different from bending stiffness, which is encountered when the paper is rolled up. Bending stiffness will be discussed in Section 3.12.

<!-- page: book 71 / pdf 86 -->

## 3.5. Waves in a Thin Plate

A plate may be likened to a two-dimensional bar or a membrane with stiffness. Like a bar, it can transmit compressional waves, shear waves, torsional waves, or bending waves; and it can have three different boundary conditions: free, clamped, or simply supported (hinged).

A plate might be expected to transmit longitudinal (compressional) waves at the same velocity as a bar: $c_L = \sqrt{E/\rho}$ . This is not quite the case, however, since the slight lateral expansion that accompanies a longitudinal compression is constrained in the plane of the plate, thus adding a little additional stiffness. The correct expression for the velocity of longitudinal waves in an infinite plate is

$$
c_{\mathrm{L}} = \sqrt{\frac{E}{\rho(1 - \nu^2)}},
\tag{3.9}
$$

where $v$ is Poisson's ratio ($v \simeq 0.3$ for most materials).

Actually, pure longitudinal waves [Fig. 3.7(a)] occur only in solids whose dimensions in all directions are greater than a wavelength. These waves travel at a speed $c_L^{\prime}$ , which is slightly less than the quasi-longitudinal waves [Fig. 3.7(b)] that propagate in a bar or a plate (see Cremer et al., 1973).

$$
c_{\mathrm{L}}^{\prime} = \sqrt{\frac{E (1 - \nu)}{\rho(1 + \nu) (1 - 2 \nu)}}.
\tag{3.10}
$$
<!-- note: v -> \nu (Poisson's ratio; print uses Greek nu, velocity v has a different glyph) -->

Transverse waves in a solid involve mainly shear deformations, although both shear stresses and normal stresses may be involved. Solids not only <!-- page: book 72 / pdf 87 --> resist changes in volume (as do fluids), but they resist changes in shape as well. Plane transverse waves occur in bodies that are large compared to the wavelength in all three dimensions, but also in flat plates of uniform thickness (see Chapter 2 in Cremer et al., 1973). Transverse waves propagate at the same speed as torsional waves in a circular rod ($c_{\mathrm{T}} = \sqrt{G/\rho}$). The shear modulus $G$ is considerably smaller than Young's modulus $E$, so transverse and torsional waves propagate at roughly $60\%$ of the speed of longitudinal waves. The radiation of sound in both cases is rather insignificant compared to the case of bending waves, which we now discuss.

![Fig. 3.7](figures/fig-3-07.png)

**Fig. 3.7.** (a) Pure longitudinal wave in an infinite solid. (b) Quasi-longitudinal wave in a bar or plate.

The equation of motion for bending or flexural waves in a plate is

$$
\frac{\partial^2 z}{\partial t^2} + \frac{E h^2}{1 2 \rho(1 - \nu^2)} \nabla^4 z = 0,
\tag{3.11}
$$
<!-- note: v -> \nu (Poisson's ratio; print uses Greek nu, velocity v has a different glyph) -->

where $\rho$ is density, $v$ is Poisson's ratio, $E$ is Young's modulus, and $h$ is the plate thickness. For harmonic solutions, $z = Z(x,y)e^{j\omega t}$:

$$
\nabla^4 Z - \frac{1 2 \rho(1 - \nu^2) \omega^2}{E h^2} Z = \nabla^4 Z - k^4 Z = 0,
\tag{3.12}
$$
<!-- note: v -> \nu (Poisson's ratio; print uses Greek nu, velocity v has a different glyph) -->

where

$$
k^2 = \frac{\sqrt{1 2} \omega}{h} \sqrt{\frac{\rho(1 - \nu^2)}{E}} = \frac{\sqrt{1 2} \omega}{c_{\mathrm{L}} h}.
$$
<!-- note: v -> \nu (Poisson's ratio; print uses Greek nu, velocity v has a different glyph) -->

Bending waves in a plate are dispersive; that is, their velocity $v$ depends upon the frequency

$$
v (f) = \omega / k = \sqrt{\omega h c_{\mathrm{L}} / \sqrt{12}} = \sqrt{1 . 8 f h c_{\mathrm{L}}}.
\tag{3.13}
$$

The frequency of a bending wave is proportional to $k^2$:

$$
f = \omega / 2 \pi = 0.0459 h c_{\mathrm{L}} k^2.
\tag{3.14}
$$

The values of $k$ that correspond to the normal modes of vibration depend, of course, on the boundary conditions.

## 3.6. Circular Plates

For a circular plate, $\nabla^2$ is expressed in polar coordinates, and $Z(r,\phi)$ can be a solution of either $(\nabla^2 + k^2)Z = 0$ or $(\nabla^2 - k^2)Z = 0$. Solutions of the first equation contain the ordinary Bessel functions $J_m(kr)$, and solutions to the second, the hyperbolic Bessel functions $I_m(kr) = j^{-m}J_m(jkr)$. Thus, the possible solutions are given by a linear combination of these Bessel functions times an angular function:

$$
Z (r, \phi) = \cos(m \phi + \alpha) [ A J_m (k r) + B I_m (k r) ].
\tag{3.15}
$$

<!-- page: book 73 / pdf 88 -->

If the plate is clamped at its edge $r = a$, then $Z = 0$ and $\partial Z / \partial r = 0$. The first of these conditions is satisfied if $AJ_m(ka) + BI_m(ka) = 0$, and the second if $AJ_m'(ka) + BI_m'(ka) = 0$.

The allowed values of k are labeled $k_{mn}$ , where m gives the number of nodal diameters and n the number of nodal circles in the corresponding normal mode:

$$
\begin{array}{c c c} k_{01} = 3.189 / a, & k_{11} = 4.612 / a, & k_{21} = 5.904 / a, \\ k_{02} = 6.306 / a, & k_{12} = 7.801 / a, & k_{22} = 9.400 / a, \\ k_{03} = 9.425 / a, & k_{13} = 10.965 / a, & k_{23} = 12.566 / a, \\ [ k_{m n} \to(2 n + m) \pi / 2 a \quad \text{as} & n \to \infty ]. \end{array}
$$

The corresponding mode frequencies are given in Table 3.1.

**Table 3.1.** Vibration frequencies of a circular plate with clamped edge.

<table><tr><td>$f_{01} = 0.4694c_L h/a^2$</td><td>$f_{11} = 2.08f_{01}$</td><td>$f_{21} = 3.41f_{01}$</td><td>$f_{31} = 5.00f_{01}$</td><td>$f_{41} = 6.82f_{01}$</td></tr><tr><td>$f_{02} = 3.89f_{01}$</td><td>$f_{12} = 5.95f_{01}$</td><td>$f_{22} = 8.28f_{01}$</td><td>$f_{32} = 10.87f_{01}$</td><td>$f_{42} = 13.71f_{01}$</td></tr><tr><td>$f_{03} = 8.72f_{01}$</td><td>$f_{13} = 11.75f_{01}$</td><td>$f_{23} = 15.06f_{01}$</td><td>$f_{33} = 18.63f_{01}$</td><td>$f_{43} = 22.47f_{01}$</td></tr></table>

A plate with a free edge is more difficult to handle mathematically. The boundary conditions used by Kirchhoff lead to a rather complicated expression for $k_{mn}$, which reduces to $(2n + m)\pi / 2r$ for large $ka$ (see Rayleigh, 1894). The $(2,0)$ mode is now the fundamental mode; the modal frequencies are given in Table 3.2. The mode frequencies for a plate with a simply supported (hinged) edge are given in Table 3.3.

**Table 3.2.** Vibration frequencies of a circular plate with free edge.

<table><tr><td>—</td><td>—</td><td>$f_{20} = 0.2413c_{\text{L}}h/a^2$</td><td>$f_{30} = 2.328f_{20}$</td><td>$f_{40} = 4.11f_{20}$</td><td>$f_{50} = 6.30f_{20}$</td></tr><tr><td>$f_{01} = 1.73f_{20}$</td><td>$f_{11} = 3.91f_{20}$</td><td>$f_{21} = 6.71f_{20}$</td><td>$f_{31} = 10.07f_{20}$</td><td>$f_{41} = 13.92f_{20}$</td><td>$f_{51} = 18.24f_{20}$</td></tr><tr><td>$f_{02} = 7.34f_{20}$</td><td>$f_{12} = 11.40f_{20}$</td><td>$f_{22} = 15.97f_{20}$</td><td>$f_{32} = 21.19f_{20}$</td><td>$f_{42} = 27.18f_{20}$</td><td>$f_{52} = 33.31f_{20}$</td></tr></table>

**Table 3.3.** Vibration frequencies of a circular plate with a simply supported edge.

<table><tr><td>$f_{01} = 0.2287c_L h/a^2$</td><td>$f_{11} = 2.80f_{01}$</td><td>$f_{21} = 5.15f_{01}$</td></tr><tr><td>$f_{02} = 5.98f_{01}$</td><td>$f_{12} = 9.75f_{01}$</td><td>$f_{22} = 14.09f_{01}$</td></tr><tr><td>$f_{03} = 14.91f_{01}$</td><td>$f_{13} = 20.66f_{01}$</td><td>$f_{23} = 26.99f_{01}$</td></tr></table>

The frequencies in Tables 3.1–3.3 are derived mainly from calculations given by Leissa (1969). Measurements on two large brass plates by Waller (1938) are in good agreement with the data in Table 3.2. Some modes of circular plates are shown in Fig. 3.8.

Chladni (1802) observed that the addition of one nodal circle raised the frequency of a circular plate by about the same amount as adding two nodal <!-- page: book 74 / pdf 89 --> diameters, a relationship that Rayleigh (1894) calls Chladni's law. For large values of $ka$, $ka \simeq(m + 2n)\pi / 2$, so that $f$ is proportional to $(m + 2n)^2$. The modal frequencies in a variety of circular plates can be fitted to families of curves: $f_{mn} = c(m + 2n)^p$. In flat plates, $p = 2$, but in nonflat plates (cymbals, bells, etc.), $p$ is generally less than 2 (Rossing, 1982c).

![Fig. 3.8](figures/fig-3-08.png)

**Fig. 3.8.** Vibrational modes of circular plates: (a) free edge and (b) clamped or simply supported edge. The mode number $(n, m)$ gives the number of nodal diameters and circles, respectively.

## 3.7. Elliptical Plates

The frequencies of an elliptical plate of moderately small eccentricity with a clamped edge are given approximately by the formula (Leissa, 1969)

$$
f \approx \frac{0 . 291 c_{\mathrm{L}} h}{a^2} \sqrt{1 + \frac{2}{3} \left(\frac{a}{b}\right)^2 + \left(\frac{a}{b}\right)^4},
\tag{3.16}
$$

where $a$ and $b$ are the semimajor and semiminor axes. An elliptical plate with $a/b = 2$ has frequencies $34\%$ greater than a circular plate with the same area.

<!-- page: book 75 / pdf 90 -->

Waller (1950) shows Chladni patterns and gives relative frequencies for elliptical plates with $a/b = 2$ and $a/b = 5/4$. The nodal patterns resemble those in rectangular plates of similar shape.

## 3.8. Rectangular Plates

Since each edge of a rectangular plate can have any of the three boundary conditions listed in Section 3.5 (free, clamped, or simply supported), there are 27 different combinations of boundary conditions, and each leads to a different set of vibrational modes. Our discussions will be limited to three cases in which the same boundary conditions apply to all four edges.

### 3.8.1. Simply Supported Edges

The equation of motion is easily solved by writing the solutions as a product of three functions of single variables, as in the rectangular membrane (Section 3.1).

The displacement amplitude is given by

$$
Z = A \sin \frac{(m + 1) \pi x}{L_{\mathrm{x}}} \sin \frac{(n + 1) \pi y}{L_{\mathrm{y}}},
\tag{3.17}
$$
<!-- note: braces added around the second denominator L_y -->

where $L_x$ and $L_y$ are the plate dimensions, and m and n are integers (beginning with zero). The corresponding vibration frequencies are

$$
f_{m n} = 0.453 c_{\mathrm{L}} h \left[ \left(\frac{m + 1}{L_{\mathrm{x}}}\right)^2 + \left(\frac{n + 1}{L_{\mathrm{y}}}\right)^2 \right].
\tag{3.18}
$$

The displacement is similar to that of a rectangular membrane, but the modal frequencies are not. Note that the nodal lines are parallel to the edges; this is not the case for plates with free or clamped edges, as we shall see.

It is convenient to describe a mode in a rectangular plate by $(m,n)$, where $m$ and $n$ are the numbers of nodal lines in the y and x directions, respectively (not counting nodes at the edges). To do this, we use $m + 1$ and $n + 1$ in Eq. (3.17) rather than $m$ and $n$, as in a rectangular membrane [Eq. (3.4)]. Thus, the fundamental mode is designated $(0,0)$ rather than $(1,1)$.

### 3.8.2. Free Edges

Calculating the modes of a rectangular plate with free edges was described by Rayleigh as a problem “of great difficulty.” However, Rayleigh’s own methods lead to approximate solutions that are close to measured values, and refinements by Ritz bring them even closer. Results of many subsequent investigations are summarized by Leissa (1969).

The limiting shapes of a rectangle are the square plate and the thin bar. The

<!-- page: book 76 / pdf 91 -->

modes of a thin bar with free ends have frequencies [from Eq. (2.63)]

$$
f_n = \frac{0 . 113 h}{L^2} \sqrt{\frac{E}{\rho}} [ 3.0112^2, 5^2, \dots , (2 n + 1)^2 ].
\tag{3.19}
$$

The nth mode has $n + 1$ nodal lines perpendicular to the axis of the bar. As the bar takes on appreciable width, bending along one axis causes bending in a perpendicular direction. This comes about because the upper part of the bar above the neutral axis (see Fig. 2.16) becomes longer (and thus narrower), while the lower part becomes shorter (and thus wider). We have already seen how Poisson's constant v is a measure of the lateral contraction that accompanies a longitudinal expansion in a plate (Section 3.5) and how the factor $1 - v^2$ appears in the expression for both longitudinal and bending wave velocities [Eqs. (3.9) and (3.13)].

Several bending modes in a rectangular plate can be derived from the bending modes of a bar. The $(m,0)$ modes might be expected to have nodal lines parallel to one pair of sides, and the $(0,n)$ modes would have nodes parallel to the other pair of sides. Because of the coupling between bending motions in the two directions, however, the modes are not pure bar modes. The nodal lines become curved, and the plate takes on a sort of saddle shape (i.e., concave in one direction but convex in the perpendicular direction). This can be called anticlastic bending, and it is quite evident in the modes of two different rectangular plates shown in Fig. 3.9.

![Fig. 3.9](figures/fig-3-09.png)

**Fig. 3.9.** Chladni patterns showing the vibrational modes of rectangular plates of different shapes: (a) $L_{\mathrm{x}} / L_{\mathrm{y}} = 2$; (b) $L_{\mathrm{x}} / L_{\mathrm{y}} = 3/2$ (Waller, 1949).

<!-- page: book 77 / pdf 92 -->

![Fig. 3.10](figures/fig-3-10.png)

**Fig. 3.10.** Mixing of the $(2,0)$ and $(0,2)$ modes in rectangular plates with different $L_{\mathrm{x}} / L_{\mathrm{y}}$ ratios (after Waller, 1961).

It is interesting to note how the combinations develop in a rectangle as $L_{\mathbf{x}} / L_{\mathbf{y}}$ approaches unity. Fig. 3.10 shows the shapes of two modes that are descendants of the (2,0) and (0,2) beam modes in rectangles of varying $L_{\mathbf{x}} / L_{\mathbf{y}}$. When $L_{\mathbf{x}} \gg L_{\mathbf{y}}$, the (2,0) and (0,2) modes appear quite independent. However, as $L_{\mathbf{y}} \to L_{\mathbf{x}}$, the beam modes mix together to form two new modes. In the square, the mixing is complete, and two combinations are possible depending upon whether the component modes are in phase or out of phase.

Frequencies for the modes that have as their bases the (2,0) and (0,2) beam modes are shown in Fig. 3.11. The frequencies have been normalized to $L_{\mathrm{x}}$, and the normalized frequency of the (2,0) mode is seen to be relatively independent of $L_{\mathrm{y}}$. The dashed curves are obtained from an approximate formula using the Rayleigh method, whereas the solid curves are from a more exact numerical calculation (Warburton, 1954).

![Fig. 3.11](figures/fig-3-11.png)

**Fig. 3.11.** Normalized frequencies for the $(2,0)$ and $(0,2)$ modes (and modes based on combinations of these) in rectangular plates with free edges and varying $L_{\mathrm{x}} / L_{\mathrm{y}}$ ratios (from Warburton, 1954). $B = 2.21(L_{\mathrm{x}}^2 / h)\sqrt{\rho(1 - v^2) / E}$.

<!-- page: book 78 / pdf 93 -->

## 3.9. Square Plates

It is obvious from Fig. 3.10 that in plates with $L_{\mathrm{x}} \gg L_{\mathrm{y}}$ (or $L_{\mathrm{y}} \gg L_{\mathrm{x}}$), two normal modes are similar to the (2,0) and (0,2) beam modes, with nodal lines nearly parallel to the edges. As the plate becomes more nearly square, these modes are replaced by normal modes that are essentially linear combinations of the beam modes. The nodal patterns of the two modes can be understood from the graphical construction in Fig. 3.12. Zeros denote regions in which the contributions from the (2,0) and (0,2) modes cancel each other and lead to nodes. The $(2,0) + (0,2)$ and $(2,1) - (0,2)$ modes are sometimes referred to as the ring mode and X mode, respectively, on account of the shapes of their nodal patterns.

From Fig. 3.11, it is clear that the $(2,0)+(0,2)$ ring mode has a higher frequency than the $(2,0)-(0,2)$ X mode. In the X mode, the bending motions characteristic of the $(2,0)$ and $(0,2)$ beam modes aid each other through an elastic interaction that we call Poisson coupling, since its strength de-

$$
\text{(not an equation: row (c) of Fig. 3.12, which the figure shows)}
$$
<!-- note: MinerU read row (c) of the Fig. 3.12 diagram as an equation; the figure crop already contains it -->

![Fig. 3.12](figures/fig-3-12.png)

**Fig. 3.12.** Graphical construction of combination modes in a square isotropic plate: (a) $(2,0 - 0,2)$, X mode; (b) $(2,0 + 0,2)$, ring mode; (c) $(2,1 - 1,2)$ mode; and (d) $(2,1 + 1,2)$ mode.

<!-- page: book 79 / pdf 94 -->

![Fig. 3.13](figures/fig-3-13.png)

**Fig. 3.13.** The first 10 modes of an isotropic square plate with free edges. The modes are designated by $m$ and $n$, the numbers of nodal lines in the two directions, and the relative frequencies for a plate with $v = 0.3$ are given below the figures.

pends upon the value of Poisson's constant. In the $(2,0) + (0,2)$ ring mode, however, there is an added stiffness due to the fact that the $(2,0)$ and $(0,2)$ bending motions oppose each other. Thus, the Poisson coupling splits a modal degeneracy that otherwise would have existed in a square plate. The ratio of the $(2,0 + 0,2)$ and $(2,0 - 0,2)$ mode frequencies is (Warburton, 1954)

$$
\frac{f +}{f -} = \sqrt{\frac{1 + 0 . 7 2 0 5 \nu}{1 - 0 . 7 2 0 5 \nu}}.
\tag{3.20}
$$
<!-- note: v -> \nu (Poisson's ratio) -->

Also shown in Fig. 3.12 are the $(2,1) - (1,2)$ and $(2,1) + (1,2)$ modes, which have the same frequency as the $(2,1)$ and $(1,2)$ modes, since Poisson coupling does not aid or oppose either combination. Thus, any of these four modes can be excited depending upon where the driving force is applied. There are, in fact, a large number of degenerate modes, all linear combinations of the $(2,1)$ and $(1,2)$ modes, which can be excited.

The first 10 modes of an isotropic square plate with free edges are shown in Fig. 3.13. The mode of lowest frequency, the (1, 1) mode, is a twisting mode in which opposite corners move in phase. Its frequency is given by

$$
f_{1 1} = \frac{c_{\mathrm{T}}}{2 L_{\mathrm{y}}} = \frac{h}{L_{\mathrm{x}} L_{\mathrm{y}}} \sqrt{\frac{G}{\rho}} = \frac{h}{L^2} \sqrt{\frac{E}{2 \rho(1 + \nu)}} = \frac{h c_{\mathrm{L}}}{L^2} \sqrt{\frac{1 - \nu}{2}},
\tag{3.21}
$$
<!-- note: v -> \nu (Poisson's ratio) -->

where the torsional wave velocity $c_T$ from Fig. 2.23 is used (subject to the restriction that $L_x > 6h$ ). In this equation, h is the thickness and G is the shear modulus.

Note that the (2, 1) and (1, 2) modes form a degenerate pair, as do the (3, 0) and (0, 3) modes. However, Poisson coupling removes the degeneracy in the case of the $(3, 1)/(1, 3)$ pair just as it does in the $(2, 0)/(0, 2)$ case. The general rule is that a nondegenerate pair of modes $(m, n \pm n, m)$ exists in a square plate when $m - n = \pm 2, 4, 6, \ldots$.

<!-- page: book 80 / pdf 95 -->

![Fig. 3.14](figures/fig-3-14.png)

**Fig. 3.14.** Modal frequencies of an isotropic aluminum plate ($L_x$ constant). Lines representing the (1, 1) and (2, 2) twisting modes have a slope of 1; lines representing the (0, 2) and (0, 3) bending modes have a slope of 2 (from Caldersmith and Rossing, 1983).

The modal frequencies in an aluminum plate with a varying length to width ratio are shown in Fig. 3.14. In this case, $L_{\mathrm{x}}$ was kept constant as $L_{\mathrm{y}}$ was varied, so the frequency of the (3,0) mode, for example, is unchanged. The (1,1) mode has a slope of 1, as predicted by Eq. (3.19). The (0,3) bending mode has a slope of 2, as does the (0,2) mode above and below the region of $L_{\mathrm{x}} = L_{\mathrm{y}}$. The (2,1) mode, which combines twisting and bending motions, has a slope of about $\frac{4}{3}$.

<!-- page: book 81 / pdf 96 -->

## 3.10. Square and Rectangular Plates with Clamped Edges

The first eight modes of a square plate with clamped edges are shown in Fig. 3.15. There is considerable variation in the mode designation by various authors, and so we have used the same designation that was used in Section 3.8.1 for a plate with simply supported edges: m and n are the numbers of nodes in the directions of the y and x axes, respectively, not counting the nodes at the edges. The fundamental $(0,0)$ mode has a frequency: $f_{00} = 1.654c_Lh/L^2$ , where h is the thickness, L is length, and $c_L = \sqrt{E/\rho(1 - v^2)}$ is the longitudinal wave velocity (Leissa, 1969). The relative frequencies of the modes are given below the patterns in Fig. 3.15.

Comparing the modes of the square plate with clamped edges to one with free edges, we note that

1. the (1, 1) mode has a frequency nearly 10 times greater than the (1, 1) mode in a free plate.

2. three other modes exist below the (1, 1) mode in the clamped plate.

3. the X mode and ring mode are only about $0.5\%$ different in frequency, and the diameter of the ring node is smaller than it is in a free plate.

4. nondegenerate mode pairs $(m, n \pm n, m)$ exist when $m - n = \pm 2, 4, 6, \ldots$, as in the free plates, but the transition from modes characteristic of rectangular plates to those of square plates changes much more abruptly as $L_x \to L_y$ in clamped plates than in free plates (Warburton, 1954).

Relative frequencies of rectangular plates with clamped edges (from Leissa, 1969) are given in Table 3.4. The actual frequencies can be obtained by multiplying the relative frequencies by $1.654c_{\mathrm{L}}h / L_{\mathrm{y}}^2$.

![Fig. 3.15](figures/fig-3-15.png)

**Fig. 3.15.** Modal patterns for the first eight modes of a square plate with clamped edges. Relative frequencies are given below the patterns.

<!-- page: book 82 / pdf 97 -->

**Table 3.4.** Relative vibrational frequencies of rectangular plates with clamped edges.

<table><tr><td>Mode</td><td>Mode</td><td>$L_x/L_y = 1$</td><td>1.5</td><td>2</td><td>2.5</td><td>3</td><td>∞</td></tr><tr><td>(0,0)</td><td></td><td>1.00</td><td>0.75</td><td>0.68</td><td>0.66</td><td>0.64</td><td>0.62</td></tr><tr><td>(0,1)</td><td></td><td>2.04</td><td>1.88</td><td>1.82</td><td>1.79</td><td>1.78</td><td>1.72</td></tr><tr><td>(1,0)</td><td></td><td>2.04</td><td>1.16</td><td>0.88</td><td></td><td></td><td></td></tr><tr><td>(1,1)</td><td></td><td>3.01</td><td>2.27</td><td>2.02</td><td>1.91</td><td>1.86</td><td>1.72</td></tr></table>

## 3.11. Rectangular Wood Plates

Wood can be described as an orthotropic material; it has different mechanical properties along three perpendicular axes (longitudinal, radial, and tangential, which we denote by L, R, and T). Thus, there are three elastic moduli and six Poisson's ratios, although they are related by expressions of the form (Wood Handbook, 1974)

$$
\frac{\nu_{i j}}{E_i} = \frac{\nu_{j i}}{E_j}, \qquad i, j = \mathrm{L}, \mathrm{R}, \mathrm{T}.
$$
<!-- note: v -> \nu (Poisson's ratio) -->

Most plates in musical instruments are quarter-cut plates (the log is split or sawed along two radii); the growth rings lie perpendicular to the plate. For a quarter-cut plate, the axes L and R lie in the plane and the axis T in the direction of the thickness. Thus, the constants of interest are $E_{\mathrm{L}}, E_{\mathrm{R}}, \nu_{\mathrm{LR}}$, and $\nu_{\mathrm{RL}} = \nu_{\mathrm{LR}} E_{\mathrm{R}} / E_{\mathrm{L}}$.

To describe the vibrational modes of wood plates generally requires four elastic constants. These may be Young's moduli along $(E_{\mathrm{x}})$ and across $(E_{\mathrm{y}})$ the grain, the in-plane shear modulus $G$, and the larger of the two Poisson ratios $\nu_{\mathrm{xy}}$. For a quarter-cut plate in the xy plane, $E_{\mathrm{x}} = E_{\mathrm{L}}, E_{\mathrm{y}} = E_{\mathrm{R}}, G = G_{\mathrm{LR}}, \nu_{\mathrm{xy}} = \nu_{\mathrm{LR}}$, and $\nu_{\mathrm{yx}} = \nu_{\mathrm{RL}}$. For other plate orientations, the elastic constants of the plate may be combinations with other elastic constants of the wood (see Fig. 1 in McIntyre and Woodhouse, 1986).

Since $E_L > E_R$ in wood, the modal patterns in Fig. 3.13 that are particularly characteristic of a square plate will not exist in square wood plates. However, the corresponding modal patterns may appear in rectangular wood plates when the ratio of length (along the grain) to width (across the grain) is

$$
\frac{L_{\mathrm{x}}}{L_{\mathrm{y}}} = \left(\frac{E_{\mathrm{L}}}{E_{\mathrm{R}}}\right)^{1 / 4}.
$$

For Sitka spruce, for example, $E_{\mathrm{L}} / E_{\mathrm{R}} = 12.8$, $v_{\mathrm{RL}} = 0.029$, and $v_{\mathrm{LR}} = 0.37$ (Wood Handbook, 1974). Thus $(2,0 \pm 0,2)$ combination modes of the type in Fig. 3.15, for example, might be expected in a rectangular plate with $L_{\mathrm{x}} / L_{\mathrm{y}} = 1.9$. (This is somewhat greater than the value 1.5, which has appeared several places in the literature.)

<!-- page: book 83 / pdf 98 -->

![Fig. 3.16](figures/fig-3-16.png)

**Fig. 3.16.** Modal frequencies of a quarter-cut spruce plate $(L_{\mathrm{x}}$ constant). The (1,1) twisting mode has a slope of 1; the (0,2) bending mode has a slope of 2 (Caldersmith and Rossing, 1983).

The modal frequencies of a quarter-cut spruce plate are shown in Fig. 3.16. The $(2,0\pm0,2)$ ring mode and X mode occur at about $L_x/L_y=2$ , as expected. The curve relating the frequency of the $(1,1)$ mode to $L_x/L_y$ has a slope of one, as in the aluminum plate in Fig. 3.14, and for the $(2,0)$ mode, the slope is two.

Some modal patterns obtained in the same spruce plate are shown in Fig. 3.17. The (2,0) and (0,2) beam modes appear relatively unmodified when $L_{\mathrm{x}} / L_{\mathrm{y}}$ is well above or below the critical ratio of 2.08 where the X mode and ring mode appear. Note that the (2,0) and (0,2) modes mix oppositely in phase for $L_{\mathrm{x}} / L_{\mathrm{y}}$ above and below 2.08.

Modes of vibration closely resembling the X mode and ring mode, along with the (1, 1) twisting mode, have been used by violin makers for centuries to tune the top and back plates of violins before assembling the instruments. If a plate is held with the fingers at a nodal line and tapped at an antinode, the trained ear of a skilled violin maker can ascertain whether the plate has a clear and full ring. In recent years, many violin makers, following the lead of Carleen

<!-- page: book 84 / pdf 99 -->

![Fig. 3.17](figures/fig-3-17.png)

**Fig. 3.17.** Modal shapes of the $A(2,0) + B(0,2)$ combination modes in a quarter-cut spruce plate. In (a) and (e), $|A| \ll 1$ (opposite in sign in the two cases). In (f) and (j), $|B| \ll 1$. In (c) and (h), $A / B = \pm 1$ (Caldersmith and Rossing, 1983).

Hutchins, have used Chladni patterns to test and guide the tuning of these three important modes (see Fig. 3.18).

Many of the formulas in Chapters 2 and 3 for vibrations of bars and plates of isotropic material are easily modified for wood by substituting $E_{\mathrm{y}}$ or $E_{\mathrm{x}}$ for $E$ and $\nu_{\mathrm{yx}} \nu_{\mathrm{xy}}$ for $\nu^2$. For example, Eqs. (3.18) and (3.19) become

$$
f_{m n} = 0.453 h \Bigg[ c_{\mathrm{x}} \bigg(\frac{m + 1}{L_{\mathrm{x}}} \bigg)^2 + c_{\mathrm{y}} \bigg(\frac{n + 1}{L_{\mathrm{y}}} \bigg)^2 \Bigg ],
\tag{3.18'}
$$

where

$$
c_{\mathrm{x}} = \sqrt{E_{\mathrm{x}} / \rho \left(1 - \nu_{\mathrm{x}} \nu_{\mathrm{y}}\right)} \quad \text{and} \quad c_{\mathrm{y}} = \sqrt{E_{\mathrm{y}} / \rho \left(1 - \nu_{\mathrm{x}} \nu_{\mathrm{y}}\right)}
$$
<!-- note: v -> \nu (Poisson's ratio) -->

and

$$
f_n = \frac{0 . 113 h}{L^2} c_{\mathrm{x}}, c_{\mathrm{y}} [ (3.0112)^2, 5^2, \dots , (2 n + 1)^2 ].
\tag{3.19'}
$$

<!-- page: book 85 / pdf 100 -->

![Fig. 3.18](figures/fig-3-18.png)

**Fig. 3.18.** Chladni patterns showing two modes of vibration in the top and back of a viola (Hutchins, 1977).

The torsional stiffness $D_{xy}$ of a wooden plate depends upon $E_x$ , $E_y$ , and G, but it can be approximated by the geometric average $\sqrt{D_xD_y}$ of the bending stiffness in the x and y directions (Caldersmith, 1984). Thus, Eq. (3.21) can be written as

$$
f_{1 1} = \frac{h}{L_{\mathrm{x}} L_{\mathrm{y}}} \sqrt{\frac{G}{p}} \approx \frac{h c_{\mathrm{y}} c_{\mathrm{x}}}{L_{\mathrm{y}} L_{\mathrm{x}}} \sqrt{\frac{1 - \sqrt{V_{\mathrm{yx}} V_{\mathrm{xy}}}}{2}}.
\tag{3.21'}
$$
<!-- note: as printed: this inserted line prints p, V_yx V_xy and I where rho, nu_yx nu_xy and 1 are meant -->

The analogue to Eq. (2.73) is, approximately,

$$
G = \frac{\sqrt{E_{\mathrm{x}} E_{\mathrm{y}}}}{2 (1 + \sqrt{\nu_{\mathrm{x}} \nu_{\mathrm{y}}})}.
\tag{2.73'}
$$
<!-- note: v -> \nu (Poisson's ratio) -->

## 3.12. Bending Stiffness in a Membrane

In Chapter 2, we described a stiff string as being slightly barlike and added a term to the equation of motion to represent the bending stiffness. We follow the same approach now by describing a stiff membrane as being slightly platelike, and we add a term to the equation of motion [Eq. (3.1) or (3.7)] to represent the bending stiffness:

$$
\frac{\partial^2 z}{\partial t^2} = \frac{T}{\sigma} \nabla^2 z - \frac{h^2 E}{1 2 \rho(1 - \nu^2)} \nabla^4 z = c^2 \nabla^2 z - S^4 \nabla^4 z,
\tag{3.22}
$$
<!-- note: v -> \nu (Poisson's ratio) -->

where $T$ is tension, $\sigma$ is mass per unit area, $h$ is thickness, $E$ is Young's modulus, $\rho$ is density, $v$ is Poisson's ratio, and $v$ is the velocity of transverse waves in the membrane without stiffness.

Assuming a solution $z = AJ_m(kr)\cos m\theta \cos \omega t$ leads to the equation

$$
k^2 + \frac{k^2 S^4}{c^4} - \frac{\omega^2}{c^2} = 0.
\tag{3.23}
$$
<!-- note: as printed: consistent with Eqs. (3.22) and (3.24) the middle term is k^4 S^4 / c^2 -->

<!-- page: book 86 / pdf 101 -->

Solving for the frequency gives

$$
f = \frac{\omega}{2 \pi} = \frac{c k}{2 \pi} \sqrt{1 + \frac{k^2 S^4}{c^2}}.
\tag{3.24}
$$

For a typical Mylar membrane used on a kettledrum, $E = 3.5 \times 10^9 \, \mathrm{N/m^2}$, $h = 1.9 \times 10^{-4} \, \mathrm{m}$, $a(\text{radius}) = 0.328 \, \mathrm{m}$, $\rho = 1.38 \times 10^3 \, \mathrm{kg/m^3}$, and $\sigma = 0.262 \, \mathrm{kg/m^2}$, so that $c = 100 \, \mathrm{m/s}$, $S^4 = 8.7 \times 10^{-3} \, \mathrm{m^4/s^2}$. With $k = 10 \, \mathrm{m^{-1}}$, the $k^2S^4/v^2$ term in Eq. (3.22) is about $10^{-4}$, so the frequency of the drum is raised about $0.5\%$ by the effect of bending stiffness. In other drums, the frequency change may be as large as $1\%$.

## 3.13. Shallow Spherical Shells

Vibrations of curved shells have been extensively studied, both theoretically and experimentally, by various investigators. In addition to the flexural modes of vibration found in a flat plate, a curved shell has many longitudinal, torsional, and thickness shear modes. Fortunately, the lowest modes in a <!-- page: book 87 / pdf 102 --> shallow shell are mainly flexural, and thus a simple theory of transverse vibrations is quite accurate for treating the lowest modes.

![Fig. 3.19](figures/fig-3-19.png)

**Fig. 3.19.** Calculated motion center B and frequency $\omega$ for vibrations of amplitude A on a thin spherical-cap shell of dome height H. The normal mode frequency for small-amplitude vibrations is $\omega_0$ (Fletcher, 1985).

Equation (3.11) for a flat plate can be suitably modified to describe a shallow spherical shell by adding a term $\nabla^2 F / R$, where $R$ is the radius of curvature of the shell, and $F$ is Airy's stress function:

$$
\frac{\partial^2 z}{\partial t^2} + \frac{E h^2}{12 \rho(1 - \nu^2)} \nabla^4 z + \frac{\nabla^2 F}{R} = 0.
\tag{3.25}
$$

A second equation, in which $h$ is the shell thickness, completes the problem (Johnson and Reissner, 1958):

$$
\nabla^4 F - \frac{hE\nabla^2z}{R} = 0.
\tag{3.26}
$$

![Fig. 3.20](figures/fig-3-20.png)

**Fig. 3.20.** Calculated motion center $B$ and frequency $\omega$ for vibrations of amplitude $A$ on a spherical-cap shell of dome height $H$ when the normalized shell thickness $h / H$ has the value shown as a parameter. The normal mode frequency for small-amplitude vibrations is $\omega_0$. The broken curve shows the limited range behavior of a moderately thin everted shell (Fletcher, 1985).

<!-- page: book 88 / pdf 103 -->

The modal frequencies of a spherical shell are generally somewhat greater than those of a flat plate. In a clamped edge shell whose apex height $H$ (above the edge plane) equals shell thickness $h$, for example, the fundamental mode has a frequency about $40\%$ greater than that of a flat plate with the same radius and thickness (Kalnins, 1963). Other modal frequencies for a shell with a clamped edge are given in Kalnins (1963) and for a free edge in Reissner (1955).

In a very thin shell, in which flexural rigidity makes a minor contribution to the restoring force, the frequency of the fundamental mode initially decreases with amplitude A, as shown in Fig. 3.19. After reaching a minimum at an amplitude $A \simeq 0.8H$ , it increases with amplitude (Fletcher, 1985).

When the shell is not ideally thin, the flexural rigidity cannot be ignored, the frequency can be calculated by using a variational method (Reissner, 1964). The results for values of $h / H$ up to 2.0 are shown in Fig. 3.20. Again, the fundamental frequency in each case falls initially with increasing amplitude, reaches a minimum, and then rises again to exceed the original frequency $\omega_0$ for $A$ greater than about $2H$ (Fletcher, 1985).

Also shown in Figs. 3.19 and 3.29 are calculated values of B, the centroid of the oscillation. For very thin shells $(h \leq 0.3H)$ , there is a second equilibrium position with B < -H, but this is stable only for small amplitude vibrations, and for which the mode frequency is less than $\omega_0$ .

In a curved shell, there are five possible edge conditions (free, fixed, clamped, hinged, and simply supported), whereas in a flat plate there are only three (free, clamped, and simply supported). The clamped and simply supported conditions allow the edges of a shell to move tangentially, so that inextensional modes can occur (Grossman et al., 1969).

## 3.14. Nonlinear Vibrations in Plates and Shallow Shells

Equation (3.11) can be extended to large-amplitude vibrations by adding a term of the form $-N\nabla^2z$ , where N includes both radial and transverse stresses. Physically, this represents an amplitude-dependent, membrane-type restoring force due to stretching the plate on the outside of the bulge, compressing it on the inside. The frequency of the fundamental mode rises approximately with the square of the amplitude (Fletcher, 1985):

$$
f \simeq f_0 \left[ 1 + 0.16 \left(\frac{A}{h}\right)^2 \right].
\tag{3.27}
$$

Thus, a flat plate is said to exhibit hardening spring behavior (see Section 1.11). In a shallow spherical shell, the nonlinearity at large amplitude can be either of the hardening or softening spring type, depending upon the curvature. In a shell with a fixed edge, softening occurs when the apex height $H$ exceeds the thickness $h$. When $H = 2h$ and $A = h$, for example, the frequency is about $10\%$ less than its small-amplitude value (Grossman et al., 1969).

The softening effect at moderately large amplitude offsets some of the <!-- page: book 89 / pdf 104 --> increase in vibrational frequency with curvature. Again using as an example a shell with a fixed edge having $H = 2h$, at small amplitude the fundamental frequency is approximately twice that of a flat plate, but the ratio diminishes to 1.6 when $A = h$.

Spherical, cylindrical, and conical shells all show nonlinear behavior of the softening spring type at moderately large amplitude. A shell with two independent radii of curvature $R_{\mathrm{x}}$ and $R_{\mathrm{y}}$ can show either hardening or softening behavior, however. For most ratios of $R_{\mathrm{x}} / R_{\mathrm{y}}$, shells with a rectangular edge, for example, show an initial softening followed by a hardening at very large amplitude. The hyperbolic parabola $(R_{\mathrm{x}} / R_{\mathrm{y}} = -1)$, however, shows the same type of hardening behavior as a flat plate (Leissa and Kadi, 1971).

An interesting case of nonlinear frequency shift has been noted in a small gong used in Chinese opera. The gong, which has a slightly domed striking surface, surrounded by conical shoulders, glides upward by about two semitones after being struck (Rossing and Fletcher, 1983). That is, the frequency at the large initial amplitude is some $12\%$ lower than at small amplitude, thus illustrating a nonlinearity of the softening spring type shown in Fig. 3.19.

Nonlinear behavior at large amplitude gives rise to harmonics of the fundamental frequency. For small amplitudes, the amplitude $A_2$ of the second harmonic varies with $A_1^2$ and that of the third harmonic $A_3$ with $A_1^3$, where $A_1$ is the fundamental amplitude. For $A_1 \geq H$, however, the motion becomes more nearly symmetric, and $A_2$ decreases with increasing $A_1$. Indeed, in the thin-shell approximation, $A_2$ is zero for $A_1 \geq 0.8H$ (Fletcher, 1985). In approximations of higher order, the influence of $A_2$ on $A_3$, etc., is taken into account, and the harmonic structure changes in a rather complex way with amplitude.

## 3.15. Driving Point Impedance

In Section 1.7, we discussed the mechanical impedance $\tilde{Z}$ (and its reciprocal, the mobility or mechanical admittance $\tilde{Y}$) of a simple oscillator. In Fig. 1.13(a), the real part of the admittance reaches its maximum value at resonance, while the imaginary part goes through zero. On the Nyquist plot in Fig. 1.13(b), the entire frequency span from $\omega = 0$ to $\omega \to \infty$ represents a complete circle.

In a more complex system, the impedance depends upon the location at which the force $\tilde{F}$ and the velocity $\tilde{v}$ are measured. If the force $\tilde{F}$ is applied at a single point and the velocity $\tilde{v}$ is measured at the same point, the quotient $\tilde{F} (\mathbf{n}_1) / \tilde{v} (\mathbf{n}_1) = \tilde{Z}$, is called the driving-point impedance. Measuring $\tilde{F}$ and $\tilde{v}$ at different locations gives a transfer impedance.

The driving point impedance is often measured by means of an impedance head, which incorporates both a force transducer and accelerometer, as shown in Fig. 3.21. Both transducers employ piezoelectric crystals, and the accelerometer has an inertial mass attached to the crystal, as shown. Since <!-- page: book 90 / pdf 105 --> attaching the impedance head adds mass $m$ to the structure, the measured impedance $Z_1'$ is the true driving point impedance $Z_1$ plus the impedance $j\omega m$ of the added mass $m$ below the force transducer:

![Fig. 3.21](figures/fig-3-21.png)

**Fig. 3.21.** Impedance head consisting of an accelerometer and force transducer.

$$
Z_1^{\prime} = Z_1 + j \omega m.
\tag{3.28}
$$

The second term can be minimized by placing the force transducer next to the structure and making its mass as small as possible.

In practice, the impedance head is generally attached to an electromagnetic shaker, which furnishes the driving force or excitation. The output of the accelerometer is integrated to obtain a velocity signal, which is divided by the force to obtain the admittance (or vice versa for impedance). The driving force may be a swept sinusoid, random noise, or pseudorandom noise. When random noise is used, it is necessary to employ a real-time spectrum analyzer to obtain the admittance or impedance of the structure as a function of frequency (often called the frequency response function).

### 3.15.1. Impedance of Infinite Bars and Thin Plates

The input impedance for longitudinal waves in an infinitely long bar is simply $\mu c_{\mathrm{L}}$, where $\mu$ is the mass per unit length and $c_{\mathrm{L}}$ is the longitudinal wave speed. The input impedance for flexural waves is a little more difficult to calculate, since the speed of flexural waves is frequency dependent (Section 2.15), and also because in flexure, there are exponentially decaying near fields in addition to the propagating waves (Cremer et al., 1973). The impedance is

$$
\tilde{Z} (f) = \mu v (f) \frac{1 + j}{2}.
\tag{3.29}
$$

The impedance is complex and increases with $\sqrt{f}$, as does the flexural wave speed $v(f)$, up to a certain limiting frequency.

<!-- page: book 91 / pdf 106 -->

The input impedance of a thin, isotropic, infinite plate, on the other hand, turns out to be real and independent of the frequency (Cremer et al., 1973):

$$
Z = 8 \sqrt{B \sigma} = 8 \sqrt{\frac{E \sigma}{1 - \nu^2} \frac{h^3}{1 2}},
\tag{3.30}
$$
<!-- note: v -> \nu (Poisson's ratio) -->

where $B$ is the flexural stiffness, $\sigma$ is the mass per unit area, $h$ is the thickness, and $v$ is Poisson's ratio.

### 3.15.2. Impedance of Finite Bars and Plates

When the driving point impedance or admittance of a finite structure is plotted as a function of frequency, a series of maxima and minima are added to the curves for the corresponding infinite structure. The normalized driving-point impedance at one end of a bar with free ends is shown in Fig. 3.22. The heavily damped curve $(\delta = 1)$ approximates Eq. (3.29) for an infinite bar, while the lightly damped curve $(\delta = 0.01)$ has sharp maxima and minima.

The minima in Fig. 3.22 correspond to normal modes of the bar, whereas

![Fig. 3.22](figures/fig-3-22.png)

**Fig. 3.22.** Normalized driving-point impedance at one end of a bar with free ends. Note that the horizontal axis is proportional to $\sqrt{f}$; the normalized impedance, which includes a factor $1/f$, decreases with frequency even though the actual driving-point impedance increases as $\sqrt{f}$. Three different values of damping are shown (Snowdon, 1965).

<!-- page: book 92 / pdf 107 -->

![Fig. 3.23](figures/fig-3-23.png)

**Fig. 3.23.** Driving-point admittance of a rectangular plate with simply-supported edges: (a) driven at the center and (b) driven off center (after Cremer et al., 1973).

the maxima occur at frequencies for which the bar vibrates with a nodal line passing through the driving point. Impedance minima (admittance maxima) correspond to resonances, while impedance maxima (admittance minima) correspond to antiresonances.

The driving-point admittance at two different locations on a rectangular plate with simply supported edges is shown in Fig. 3.23. In these graphs, resonances corresponding to normal modes of the plate give rise to maxima on the curves. Note that some normal modes are excited at both driving points but some are not (when a node occurs too near the driving point).

## References

- Caldersmith, G.W. (1984). Vibrations of orthotropic rectangular plates. Acustica 56, 144–152.

- Caldersmith, G., and Rossing, T.D. (1983). Ring modes, X-modes and Poisson coupling. Catgut Acoust. Soc. Newsletter, No. 39, 12–14.

- Caldersmith, G., and Rossing, T.D. (1984). Determination of modal coupling in vibrating rectangular plates. Applied Acoustics 17, 33–44.

- Chladni, E.F.F. (1802). "Die Akustik," 2nd ed. Breitkopf u. Härtel, Leipzig.

- Cremer, L. (1984). “The Physics of the Violin.” Translated by J.S. Allen, M.I.T. Press, Cambridge, Massachusetts.

- Cremer, L., Heckl, M., and Ungar, E.E. (1973). “Structure-Borne Sound,” Chapter 4. Springer-Verlag, Berlin and New York.

<!-- page: book 93 / pdf 108 -->

- Fletcher, N.H. (1985). Nonlinear frequency shifts in quasispherical-cap shells: Pitch glide in Chinese gongs. J. Acoust. Soc. Am. 78, 2069–2073.

- French, A.P. (1971). “Vibrations and Waves,” p. 181ff. Norton, New York.

- Grossman, P.L., Koplik, B., and Yu, Y-Y. (1969). Nonlinear vibrations of shallow spherical shells. J. Appl. Mech. 36, 451–458.

- Hearmon, R.F.S. (1961). “Introduction to Applied Anisotropic Elasticity.” Oxford Univ. Press, London.

- Hutchins, C.M. (1977). Another piece of the free plate tap tone puzzle. Catgut Acoust. Soc. Newsletter, No. 28, 22.

- Hutchins, C.M. (1981). The acoustics of violin plates. Scientific American 245 (4), 170.

- Johnson, M.W., and Reissner, E. (1958). On transverse vibrations of shallow spherical shells. Q. Appl. Math. 15, 367–380.

- Kalnins. A. (1963). Free nonsymmetric vibrations of shallow spherical shells. Proc. 4th U.S. Cong. Appl. Mech., 225–233. Reprinted in “Vibrations: Beams, Plates, and Shells” (A. Kalnins and C.L. Dym, eds.), Dowden, Hutchinson and Ross, Stroudsburg, Pennsylvania 1976.

- Kinsler, L.E., Frey, A.R., Coppens, A.B., and Sanders, J.V. (1982). “Fundamentals of Acoustics,” 3rd ed., Chapter 4. Wiley, New York.

- Leissa, A.W. (1969). "Vibration of Plates," NASA SP-160, NASA, Washington, D.C.

- Leissa, A.W., and Kadi, A.S. (1971). Curvature effects on shallow spherical shell vibrations, J. Sound Vibr. 16, 173–187.

- McIntyre, M.E., and Woodhouse, J. (1984/1985/1986). On measuring wood properties, Parts 1, 2, and 3, J. Catgut Acoust. Soc. No. 42, 11–25; No. 43, 18–24; and No. 45, 14–23.

- Morse, P.M. (1948). “Vibration and Sound,” Chapter 5. McGraw-Hill, New York. Reprinted 1976, Acoustical Soc. Am., Woodbury, New York.

- Morse, P.M., and Ingard, K.U. (1968). Chapter 5. “Theoretical Acoustics,” McGraw-Hill, New York. Reprinted 1986, Princeton Univ. Press, Princeton, New Jersey.

- Rayleigh, Lord (1894). “The Theory of Sound,” Vol. 1, 2nd ed., Chapters 9 and 10. Macmillan, New York. Reprinted by Dover, New York, 1945.

- Reissner, E. (1946). On vibrations of shallow spherical shells. J. Appl. Phys. 17, 1038–1042.

- Reissner, E. (1955). On axi-symmetrical vibrations of shallow spherical shells. Q. Appl. Math. 13, 279–290.

- Rossing, T.D. (1982a). “The Science of Sound,” Chapters 2 and 13. Addison-Wesley, Reading, Massachusetts.

- Rossing, T.D. (1982b). The physics of kettledrums. Scientific American 247 (5), 172–178.

- Rossing, T.D. (1982c). Chladni's law for vibrating plates. American J. Physics 50, 271–274.

- Rossing, T.D., and Fletcher, N.H. (1983). Nonlinear vibrations in plates and gongs. J. Acoust. Soc. Am. 73, 345–351.

- Snowdon, J.C. (1965). Mechanical impedance of free–free beams. J. Acoust. Soc. Am. 37, 240–249.

- Ver, I.L., and Holmer, C.I. (1971). Interaction of sound waves with solid structures. In "Noise and Vibration Control" (L.L. Beranek, ed.). McGraw-Hill, New York.

- Waller, M.D. (1938). “Vibrations of free circular plates. Part I: Normal modes. Proc. Phys. Soc. 50, 70–76.

- Waller, M.D. (1949). Vibrations of free rectangular plates. Proc. Phys. Soc. London B62, 277–285.

<!-- page: book 94 / pdf 109 -->

- Waller, M.D. (1950). Vibrations of free elliptical plates. Proc. Phys. Soc. London B63, 451–455.

- Waller, M.D. (1961). "Chladni Figures: A study in Symmetry." Bell, London.

- Warburton, G.B. (1954). The vibration of rectangular plates. Proc. Inst. Mech. Eng. A168, 371–384.

- Wood Handbook (1974). Mechanical properties of wood. In “Wood Handbook: Wood as an Engineering Material.” U.S. Forest Products Laboratory, Madison, Wisconsin.
