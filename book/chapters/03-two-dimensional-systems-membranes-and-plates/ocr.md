---
chapter: 3
title: "Two-Dimensional Systems: Membranes and Plates"
book_pages: 65-94
pdf_pages: 80-109
stage: 1-ocr
note: Raw OCR text layer. Prose is reliable; equations and symbols are not.
---

# Chapter 3. Two-Dimensional Systems: Membranes and Plates

<!-- page: book 65 / pdf 80 -->

CHAPTER 3
Two-Dimensional Systems:
Membranes and Plates
In this chapter, we will consider two-dimensional, continuous vibrating systems, with and without stiffness. An ideal membrane, like an ideal string, has
no stiffness of its own, and thus, its oscillations depend upon the restoring force
supplied by an externally applied tension. A plate, on the other hand, like a
bar, can vibrate with fixed or free ends and with or without external tension.
3.1. Wave Equation for a Rectangular Membrane
The simplest two-dimensional system we can consider is a rectangular membrane with dimensions Lx and Ly , with fixed edges, and with a surface tension
T that is constant throughout.
Consider an element with area density (J, as shown in Fig. 3.1. It has been
displaced a small distance dz, and the surface tension T acts to restore it to
equilibrium. The forces acting on the edges dx have the magnitude T dx, and
their vertical components are - Tsin a dx and - Tsin {3 dx. For small a and {3,
Sllla . ~ tan a = (8Z) ~
8y y+dy
and
Therefore,
Fy = _Tdx[(8Z) _(8Z)J= _Tdx82~dy. 8y y+dy 8y y 8y
Similarly, the vertical component of the forces acting on the edges dy is
a2z
Fx = - Tdy al dx.
The total restoring force on element dx dy is F = Fx + Fy , so the equation of

<!-- page: book 66 / pdf 81 -->

z
r--------7------~ __ ~--y
x
x + dx
x
Fig. 3.1. Forces on a rectangular membrane element.
motion (F = rna) becomes
( iJ2z iJ2Z) iJ2z
Tdxdy iJx2 + iJy2 = (J'dxdy iJt2
or
iJ2z T (iJ2z iJ2z) iJt2 =; iJx2 + iJy2 = c2 V2 z. (3.1)
This is a wave equation for transverse waves with a velocity c = .j1%. It
is easily solved by writing the deflection z(x, y, t) as a product of three functions, each of a single variable: z(x, y, t) = X(x) Y(y) T(t). The second derivatives are
and
so that the equation becomes
1 d2T c2 d2X c2 d2y --=--+-- T dt2 X dx2 Y dy2 . (3.2)
This equation can only be true if each side of the equation is a constant, which
we denote as _w2• This gives two equations:
d2 T
dt 2 + w2T = 0,
with solutions T(t) = E sin wt + F cos wt, and
1 d2X w 2 1 d2 y --+----- X dx2 c2 - Y dy2 .

![Fig. 3.1](figures/fig-3-01.png)

<!-- page: book 67 / pdf 82 -->

Again, each side must equal a constant, which we will call k2• This gives
~:: + (~ - k2 ) X = 0,
with solutions X(x) = ASinJ(w2/c2 ) - k 2 x + BcosJ(W2/C2 ) - k 2 x, and
d2 y
dy2 + PY=O,
with solutions Y(y) = C sin ky + D cos kyo For a rectangular membrane of
dimensions Lx by Ly, fixed at all four sides, the boundary conditions require
that Z = ° for x = 0, x = Lx, y = 0, and y = Ly. From the first condition, we
see that B = 0; from the second,
so
X(x) = A sin mnx , Lx
and
with m = 1, 2, .... From the third, D = 0; and from the fourth, C sin kLy = 0,
so kLy = nn and Y(y) = Csin(nn/Ly)Y, with n = 1,2, .... Therefore,
. mnx C . nny ( . ) Zmn = Asmy- smT Esmwt + Fcoswt x y
. mnx . nny ( . ) = Sln--sm- M smwt + N cos wt , Lx Ly
m = 1, 2, . .. . (3.3)
To determine the modal frequencies, solve J(W2/C2 ) - k 2 = mn/Lx for w:
and
J. =~ fi mn 2n~u m, n = 1,2, .... (3.4)
Comparison ofEqs. (3.3) and (3.4) with Eqs. (2.13) and (2.14), which describe
the modes in a string, suggests that the normal modes of a rectangular
membrane might be called two-dimensional string modes. Standing waves in
the x direction appear to be independent of standing waves in the y direction.
Some of the modes are illustrated in Fig. 3.2.
DCJBEE [[]' [8' , I , I
, , -T-,-- " ... "
m = n = 1 m = 2, n = 1 m = 1, n = 2 m = n = 2 m = 3, n = 1 m = 3, n = 2
Fig. 3.2. Some normal modes of a rectangular membrane.

![Fig. 3.2](figures/fig-3-02.png)

<!-- page: book 68 / pdf 83 -->

3.2. Square Membranes: Degeneracy
In a square membrane (Lx = Ly), fmn = !"m; the mn and nm modes are said
to be degenerate, since they have the same frequency. Although there are now
fewer allowed frequencies, there are just as many characteristic functions as in
the rectangular case. In fact, the membrane can vibrate with simple harmonic
motion at a frequency fmn with any of an infinite number of different shapes
corresponding to different values of a and b in the equation.
Z(x, y, t) = (azmn + bznm ) cos Wmnt where a2 + b2 = 1. (3.5)
Various combinations of Z13 and Z31 are shown in Fig. 3.3.
An important difference between a string and a membrane is in the reaction
to a force applied at a single point, as shown in Fig. 3.4. A string pulled aside
by a force F applied a distance x from one end will deflect a distance h so that
T(h/x) and T[h/(L - x)] add up to F. An ideal membrane, on the other hand,
cannot support a point force F, and the displacement theoretically becomes
infinite no matter how small the force! If a force F is applied to a small circle
Fig. 3.3. Degenerate modes of vibration in a square membrane corresponding to
different values of a and b in Eq. (3.5). Arrows point to the nodal lines (Morse, 1948).
F
F
Fig. 3.4. Reaction of a string and membrane to a force applied at a point.

![Fig. 3.3](figures/fig-3-03.png)

![Fig. 3.4](figures/fig-3-04.png)

<!-- page: book 69 / pdf 84 -->

1.0
fm{x)
0.5
0
-0.5
3.3. Circular Membranes 69
of radius r at the center of a membrane of radius a, the displacement becomes
2F a
z = -In- (3.6) T r'
which goes to infinity as r -+ 0 (Morse, 1948, p. 176).
3.3. Circular Membranes
For a circular membrane, the wave equation [Eq. (3.1)] should be written in
polar coordinates by letting x = r cos ifJ and y = r sin ifJ.
02Z (iJ2z 1 oz 1 02z)
ot2 = c2 or2 + r or + r2 oifJ2 . (3.7)
We write solutions of the form z(r, ifJ, t) = R(r)<I>(ifJ)eicot leading to the
equations:
and (3.8)
d2<1>
difJ2 + m2<1> = O.
The solution to the second equation is <I>(ifJ) = Ae±im(,6. The first equation is a
form ofBessel's equation (d 2y/dx2) + (1/x)(dy/dx) + [1 - (m2/x2)]y = o with
y = R and x = kr = wr/c. The solutions are Bessel functions of order m. Each
of these functions Jo(x), J1 (x), ... , Jm(x) goes to zero for several values of x as
shown in Fig. 3.5.
Jo(x) = 0 when x = 2.405, 5.520, 8.654, ....
J1(x) = 0 when x = 0, 3.6, 7.0, ....
--1._ I I I
0 2 3 4 5 6 7 8 9
x
Fig. 3.5. First three Bessel functions.
10

![Fig. 3.5](figures/fig-3-05.png)

<!-- page: book 70 / pdf 85 -->

OcDffi©@@
1.000 1.594 2.136 2.296 2.653 2.918
®@(@oo@)~ 3.156 3.501 3.600 3.652 4.060 4.154
Fig. 3.6. First 14 modes of an ideal membrane. The mode designation (m,n) is given
above each figure and the relative ~uency below. To convert these to actual frequencies, multiply by (2.405/21ta)~ T/(J, where a is the membrane radius.
The nth zero of lm(kr) gives the frequency of the (m, n) mode, which has m
nodal diameters and n nodal circles (including one at the boundary). In the
fundamental (0,1) mode, the entire membrane moves in phase. The first 14
modes of an ideal membrane and their relative frequencies are given in Fig. 3.6.
3.4. Real Membranes: Stiffness and Air Loading
The normal mode frequencies of real membranes may be quite different from
those of an ideal membrane given in Fig. 3.6. The principal effects in the
membrane acting to change the mode frequencies are air loading, bending
stiffness, and stiffness to shear. In general, air loading lowers the modal
frequencies, while the other two effects tend to raise them. In thin membranes,
air loading is usually the dominant effect.
The effect on frequency of the air loading depends upon the comparative
velocities for waves in the membrane and in air, and also upon whether the
air is confined in any way. A confined volume of air (as in a kettledrum,
for example) will raise the frequency of the axisymmetric modes, especially
the (0,1) mode. When a membrane vibrates in an unconfined sea of air,
however, all the modal frequencies are lowered, the modes oflowest frequency
being lowered the most. The confining effect of the kettle enhances this
frequency lowering in the non-axisymmetric modes such as (1,1) and (2,1)
(Rossing, 1982b). Further discussion will be given in Chapter 18.
Stiffness to shear is a second-order effect whose effect on frequency can be
considerable if the amplitude of vibration is not small. Stiffness to shear is
encountered when one tries to distort a sheet of paper so that it will fit snugly
around a bowling ball, for example (Morse and Ingard, 1968). It is quite
different from bending stiffness, which is encountered when the paper is rolled
up. Bending stiffness will be discussed in Section 3.12.

![Fig. 3.6](figures/fig-3-06.png)

<!-- page: book 71 / pdf 86 -->

3.5. Waves in a Thin Plate
A plate may be likened to a two-dimensional bar or a membrane with stiffness.
Like a bar, it can transmit compressional waves, shear waves, torsional waves,
or bending waves; and it can have three different boundary conditions: free,
clamped, or simply supported (hinged).
A plate might be expected to transmit longitudinal (compressional) waves
at the same velocity as a bar: CL = .JEiP. This is not quite the case, however,
since the slight lateral expansion that accompanies a longitudinal compression
is constrained in the plane ofthe plate, thus adding a little additional stiffness.
The correct expression for the velocity of longitudinal waves in an infinite
plate is
(3.9)
where v is Poisson's ratio (v ~ 0.3 for most materials).
Actually, pure longitudinal waves [Fig. 3.7(a)] occur only in solids whose
dimensions in all directions are greater than a wavelength. These waves
travel at a speed c~, which is slightly less than the quasi-longitudinal waves
[Fig. 3.7(b)] that propagate in a bar or a plate (see Cremer et aI., 1973).
E(1 - v) C~ = (3.10) p(1 + v)(1 - 2v)'
Transverse waves in a solid involve mainly shear deformations, although
both shear stresses and normal stresses may be involved. Solids not only
r-.
+------ A ------>
(a)
.--- r-- _r--"
..... - '-....J
- -'---'-
A
(b)
Fig. 3.7. (a) Pure longitudinal wave in an infinite solid. (b) Quasi-longitudinal wave in
a bar or plate.

![Fig. 3.7](figures/fig-3-07.png)

<!-- page: book 72 / pdf 87 -->

resist changes in volume (as do fluids), but they resist changes in shape as
well. Plane transverse waves occur in bodies that are large compared to the
wavelength in all three dimensions, but also in flat plates of uniform thickness
(see Chapter 2 in Cremer et aI., 1973). Transverse wa~ropagate at the same
speed as torsional waves in a circular rod (cT = y'G/p). The shear modulus
G is considerably smaller than Young's modulus E, so transverse and torsional
waves propagate at roughly 60% of the speed of longitudinal waves. The
radiation of sound in both cases is rather insignificant compared to the case
of bending waves, which we now discuss.
The equation of motion for bending or flexural waves in a plate is
(3.11)
where p is density, v is Poisson's ratio, E is Young's modulus, and h is the plate
thickness. For harmonic solutions, Z = Z(x, y) ejwt:
(3.12)
where
Bending waves in a plate are dispersive; that is, their velocity v depends upon
the frequency
v(f) = w/k = J whcdJ12 = J1.8fhcL. (3.13)
The frequency of a bending wave is proportional to k2 :
f = w/2n = 0.0459hcL F (3.14)
The values of k that correspond to the normal modes of vibration depend, of
course, on the boundary conditions.
3.6. Circular Plates
For a circular plate, V2 is expressed in polar coordinates, and Z(r, rjJ) can be a
solution of either (V2 + k2)Z = 0 or (V2 - k2)Z = o. Solutions of the first
equation contain the ordinary Bessel functions lm(kr), and solutions to the
second, the hyperbolic Bessel functions Im(kr) = rm 1m (jkr). Thus, the possible
solutions are given by a linear combination of these Bessel functions times an
angular function:
Z(r, rjJ) = cos(mrjJ + ex) [A1m(kr) + B1m(kr)]. (3.15)

<!-- page: book 73 / pdf 88 -->

If the plate is clamped at its edge r = a, then Z = 0 and oZjor = O. The first
of these conditions is satisfied if A1m(ka) + B1m(ka) = 0, and the second if
Al;"(ka) + BI~(ka) = O.
The allowed values of k are labeled kmn' where m gives the number of nodal
diameters and n the number of nodal circles in the corresponding normal
mode:
kOl = 3.189ja,
k02 = 6.306ja,
kll = 4.612ja,
k12 = 7.801ja,
k03 = 9.425ja, k13 = 1O.965ja,
[kmn -4 (2n + m)nj2a as
k21 = 5.904ja,
k22 = 9.400ja,
k23 = 12.566ja,
n -4 <Xl].
The corresponding mode frequencies are given in Table 3.1.
Table 3.1. Vibration frequencies of a circular plate with clamped edge.
fOI = 0.4694cL h/a2
f02 = 3.89fol
f03 = 8.72fol
f" = 2.08fol
f12 = 5.95fol
fl3 = 11.75fol
f21 = 3.41fol
f22 = 8.28fol
f23 = 15.06fol
f31 = 5.oofol
f32 = 1O.87fol
f33 = 18.63fol
f41 = 6.82fol
f42 = 13.71fol
f43 = 22.47fol
A plate with a free edge is more difficult to handle mathematically. The
boundary conditions used by Kirchoff lead to a rather complicated expression
for kmn' which reduces to (2n + m)nj2r for large ka (see Rayleigh, 1894). The
(2,0) mode is now the fundamental mode; the modal frequencies are given in
Table 3.2. The mode frequencies for a plate with a simply supported (hinged)
edge are given in Table 3.3.
Table 3.2. Vibration frequencies of a circular plate with free edge.
[01 = 1.73f20
[02 = 7.34f20
f" = 3.91f20
fl2 = 11.40f20
f20 = 0.2413cL h/a2
f21 = 6.71f20
f22 = 15.97f20
f30 = 2.328f20
f31 = 10.07 f20
f32 = 21.19f20
f40 = 4.11f20
f41 = 13.92f20
f42 = 27.18f20
Table 3.3. Vibration frequencies of a circular
plate with a simply supported edge.
fOI = 0.2287cL h/a2
f02 = 5.98fol
f03 = 14.91fol
fll = 2.80fol
f12 = 9.75fol
f13 = 20.66fol
f21 = 5.15fol
f22 = 14.09fol
f23 = 26.99fol
f50 = 6.30f20
f51 = 18.24f20
f52 = 33.31f20
The frequencies in Tables 3.1-3.3 are derived mainly from calculations
given by Leissa (1969). Measurements on two large brass plates by Waller
(1938) are in good agreement with the data in Table 3.2. Some modes of
circular plates are shown in Fig. 3.8.
Chladni (1802) observed that the addition of one nodal circle raised the
frequency of a circular plate by about the same amount as adding two nodal

<!-- page: book 74 / pdf 89 -->

(2,0) (0,1) (3,0) (1,1)
E8©OO@
(4,0) (5,0) (2,1) (0,2)
@@w(@)
(a)
OCDEB©
®@®@
(b)
Fig. 3.8. Vibrational modes of circular plates: (a) free edge and (b) clamped or simply
supported edge. The mode number (n, m) gives the number of nodal diameters and
circles, respectively.
diameters, a relationship that Rayleigh (1894) calls Chladni's law. For large
values of ka, ka ~ (m + 2n)nI2, so that f is proportional to (m + 2n)2. The
modal frequencies in a variety of circular plates can be fitted to families of
curves: fmn = c(m + 2n)P. In flat plates, p = 2, but in nonflat plates (cymbals,
bells, etc.), p is generally less than 2 (Rossing, 1982c).
3.7. Elliptical Plates
The frequencies of an elliptical plate of moderately small eccentricity with a
clamped edge are given approximately by the formula (Leissa, 1969)
2 (a)2 (a)4 1 +3 b + b ' (3.16)
where a and b are the semimajor and semiminor axes. An elliptical plate with
alb = 2 has frequencies 34% greater than a circular plate with the same area.

![Fig. 3.8](figures/fig-3-08.png)

<!-- page: book 75 / pdf 90 -->

Waller (1950) shows Chladni patterns and gives relative frequencies for
elliptical plates with alb = 2 and alb = 5/4. The nodal patterns resemble those
in rectangular plates of similar shape.
3.S. Rectangular Plates
Since each edge of a rectangular plate can have any of the three boundary
conditions listed in Section 3.5 (free, clamped, or simply supported), there are
27 different combinations of boundary conditions, and each leads to a different
set of vibrational modes. Our discussions will be limited to three cases in
which the same boundary conditions apply to all four edges.
3.8.1. Simply Supported Edges
The equation of motion is easily solved by writing the solutions as a
product of three functions of single variables, as in the rectangular membrane
(Section 3.1).
The displacement amplitude is given by
Z A · (m + 1)nx . (n + 1)ny = SIn SIn ,
Lx Ly (3.17)
where Lx and Ly are the plate dimensions, and m and n are integers (beginning
with zero). The corresponding vibration frequencies are
fmn = 0.453cL h [ (m ~ 1 Y + (n ~ 1 Y 1 (3.18)
The displacement is similar to that of a rectangular membrane, but the modal
frequencies are not. Note that the nodal lines are parallel to the edges; this is
not the case for plates with free or clamped edges, as we shall see.
It is convenient to describe a mode in a rectangular plate by (m, n), where
m and n are the numbers of nodal lines in the y and x directions, respectively
(not counting nodes at the edges). To do this, we use m + 1 and n + 1 in
Eq. (3.17) rather than m and n, as in a rectangular membrane [Eq. (3.4)]. Thus,
the fundamental mode is designated (0,0) rather than (1, 1).
3.8.2. Free Edges
Calculating the modes of a rectangular plate with free edges was described
by Rayleigh as a problem "of great difficulty." However, Rayleigh's own
methods lead to approximate solutions that are close to measured values, and
refinements by Ritz bring them even closer. Results of many subsequent
investigations are summarized by Leissa (1969).
The limiting shapes of a rectangle are the square plate and the thin bar. The

<!-- page: book 76 / pdf 91 -->

modes of a thin bar with free ends have frequencies [from Eq. (2.63)]
0.113h fp 2 2 2 f" = - 2- -[3.0112,5, . . . , (2n + 1) ]. L P (3.19)
The nth mode has n + 1 nodal lines perpendicular to the axis of the bar. As the
bar takes on appreciable width, bending along one axis causes bending in a
perpendicular direction. This comes about because the upper part of the bar
above the neutral axis (see Fig. 2.16) becomes longer (and thus narrower),
while the lower part becomes shorter (and thus wider). We have already
seen how Poisson's constant v is a measure of the lateral contraction that
accompanies a longitudinal expansion in a plate (Section 3.5) and how the
factor 1 - v2 appears in the expression for both longitudinal and bending
wave velocities [Eqs. (3.9) and (3.13)].
Several bending modes in a rectangular plate can be derived from the
bending modes of a bar. The (m,O) modes might be expected to have nodal
lines parallel to one pair of sides, and the (0, n) modes would have nodes
parallel to the other pair of sides. Because of the coupling between bending
motions in the two directions, however, the modes are not pure bar modes.
The nodal lines become curved, and the plate takes on a sort of saddle shape
(i.e., concave in one direction but convex in the perpendicular direction). This
can be called anticlastic bending, and it is quite evident in the modes of two
different rectangular plates shown in Fig. 3.9.
o 2 3 4
o
2
o 2 3 4
o
2
3
Fig. 3.9. Chladni patterns showing the vibrational modes of rectangular plates of
different shapes: (a) Lx/Ly = 2; (b) Lx/Ly = 3/2 (Waller, 1949).

![Fig. 3.9](figures/fig-3-09.png)

<!-- page: book 77 / pdf 92 -->

(2,0) - (0,2)
I I I
(2,0)
LxLy = 4
ITJJ
2
[I]
3/2
[]
12/11
[TIl
21/20
~ 1
(2,0) + (0, 2)
(0,2)3 § ~g D [Q]
Fig. 3.10. Mixing ofthe (2, 0) and (0, 2) modes in rectangular plates with different Lx/Ly
ratios (after Waller, 1961).
It is interesting to note how the combinations develop in a rectangle as
LxlLy approaches unity. Fig. 3.10 shows the shapes of two modes that are
descendents of the (2,0) and (0,2) beam modes in rectangles of varying Lxi Ly.
When Lx » Ly , the (2,0) and (0, 2) modes appear quite independent. However,
as Ly - LX' the beam modes mix together to form two new modes. In the
square, the mixing is complete, and two combinations are possible depending
upon whether the component modes are in phase or out of phase.
Frequencies for the modes that have as their bases the (2,0) and (0,2) beam
modes are shown in Fig. 3.11. The frequencies have been normalized to LX'
and the normalized frequency of the (2,0) mode is seen to be relatively
independent of Ly • The dashed curves are obtained from an approximate
formula using the Rayleigh method, whereas the solid curves are from a more
exact numerical calculation (Warburton, 1954).
3.0
2.5
Bf
2.0
1.5
1.0
0.5
o
(2,0)
m
(0,2)
~ /
0.5 0.6
(2,0) J (0,2)
@]
-:::--::
/
/~ ~ (20)-
/
r " (0,2)
0.7 0.8 0.9 1.0
Lx/Ly
Fig. 3.11. Normalized frequencies for the (2,0) and (0,2) modes (and modes based on
combinations of these) in rectangular plates with free edges and varying Lx/Ly ratios
(from Warburton, 1954). B = 2.21 (L;/h)J p(1 - v2 )/E.

![Fig. 3.10](figures/fig-3-10.png)

![Fig. 3.11](figures/fig-3-11.png)

<!-- page: book 78 / pdf 93 -->

3.9. Square Plates
It is obvious from Fig. 3.10 that in plates with Lx » Ly (or Ly » Lx), two
normal modes are similar to the (2,0) and (0,2) beam modes, with nodal lines
nearly parallel to the edges. As the plate becomes more nearly square, these
modes are replaced by normal modes that are essentially linear combinations
of the beam modes. The nodal patterns of the two modes can be understood
from the graphical construction in Fig. 3.12. Zeros denote regions in which
the contributions from the (2,0) and (0,2) modes cancel each other and lead
to nodes. The (2,0) + (0, 2) and (2, I) - (0, 2) modes are sometimes referred to
as the ring mode and X mode, respectively, on account of the shapes of their
nodal patterns.
From Fig. 3.11, it is clear that the (2,0) + (0,2) ring mode has a higher
frequency than the (2,0) - (0,2) X mode. In the X mode, the bending motions
characteristic of the (2,0) and (0,2) beam modes aid each other through
an elastic interaction that we call Poisson coupling, since its strength de-
[] +
~ =
0 - 0 , ,
+ ,'j:,: + , 0 - 0
(a)
=
~
[] + bd =
+ 0 + , ,
0 - ,~
+
(b)
"0 + ~
B +
~ + -
- + - - +
+p - 0
0 - d -
- ,0 + 0
(c)
0 + ,0 + ~
B +
~ - + =
- + -
+ -
b, + o -
- '0, + 0
0- 0,+
(d)
+ 0 - 0 ~ Fig. 3.12. Graphical construction of combination modes in a square isotropic plate:
(a) (2,0 - 0,2), X mode; (b) (2,0 + 0,2), ring mode; (c) (2,1 - 1,2) mode; and
(d) (2, 1 + 1,2) mode.

![Fig. 3.12](figures/fig-3-12.png)

<!-- page: book 79 / pdf 94 -->

(1,1) (2,0) - (0,2) (2,0) + (0,2) (2,1) (1,2)
EE~LQJtEEb6 1.00 1.52 1.94 2.71 2.71
~[ll@Dirn 4.81 5.1 0 5.1 0 5.30 6.00
Fig. 3.13. The first 10 modes of an isotropic square plate with free edges. The modes are
designated hy m and n, the numbers of nodal lines in the two directions, and the relative
frequencies for a plate with v = 0.3 are given below the figures.
pends upon the value of Poisson's constant. In the (2,0) + (0,2) ring mode,
however, there is an added stiffness due to the fact that the (2,0) and (0,2)
bending motions oppose each other. Thus, the Poisson coupling splits a modal
degeneracy that otherwise would have existed in a square plate. The ratio of
the (2,0 + 0,2) and (2,0 - 0,2) mode frequencies is (Warburton, 1954)
f+ 1 + 0.7205v
f- 1 - 0.7205v· (3.20)
Also shown in Fig. 3.12 are the (2,1) - (1,2) and (2,1) + (1,2) modes, which
have the same frequency as the (2, 1) and (1,2) modes, since Poisson coupling
does not aid or oppose either combination. Thus, any of these four modes can
be excited depending upon where the driving force is applied. There are, in
fact, a large number of degenerate modes, all linear combinations of the (2, 1)
and (1,2) modes, which can be excited.
The first 10 modes of an isotropic square plate with free edges are shown
in Fig. 3.13. The mode oflowest frequency; the (1,1) mode, is a twisting mode
in which opposite corners move in phase. Its frequency is given by
CT hfGh~hcL~
fll =2Ly = LxLy~p= U~~= U~~-2-' (3.21)
where the torsional wave velocity CT from Fig. 2.23 is used (subject to the
restriction that Lx > 6h). In this equation, h is the thickness and G is the shear
modulus.
Note that the (2, 1) and (1,2) modes form a degenerate pair, as do the (3,0)
and (0,3) modes. However, Poisson coupling removes the degeneracy in the
case of the (3,1)/(1,3) pair just as it does in the (2,0)/(0,2) case. The general
rule is that a nondegenerate pair of modes (m, n ± n, m) exists in a square plate
when m - n = ± 2, 4, 6, ....

![Fig. 3.13](figures/fig-3-13.png)

<!-- page: book 80 / pdf 95 -->

1000
800
600
400
200
100
0.4
[Ill
(3,0)
IfIl
(2,2)
[ill---">--<lL.....A..........,iiL-l.........-
(2,0)
0.6 0.8 1.0 1.5 2.0 2.5
Fig. 3.14. Modal frequencies of an isotropic aluminum plate (Lx constant). Lines representing the (1, 1) and (2, 2) twisting modes have a slope of 1; lines representing the (0, 2)
and (0,3) bending modes have a slope of 2 (from Caldersmith and Rossing, 1983).
The modal frequencies in an aluminum plate with a varying length to width
ratio are shown in Fig. 3.14. In this case, Lx was kept constant as Ly was varied,
so the frequency of the (3,0) mode, for example, is unchanged. The (1,1) mode
has a slope of 1, as predicted by Eq. (3.19). The (0,3) bending mode has a
slope of 2, as does the (0,2) mode above and below the region of Lx = Ly • The
(2,1) mode, which combines twisting and bending motions, has a slope of
about 1.

![Fig. 3.14](figures/fig-3-14.png)

<!-- page: book 81 / pdf 96 -->

3.10. Square and Rectangular Plates with Clamped Edges
The first eight modes of a square plate with clamped edges are shown in
Fig. 3.15. There is considerable variation in the mode designation by various
authors, and so we have used the same designation that was used in Section
3.8.1 for a plate with simply supported edges: m and n are the numbers of nodes
in the directions of the y and x axes, respectively, not counting the nodes at
the edges. The fundamental (0,0) mode has a fre uenc: 00 = 1.654cL h/L2 ,
where his the thickness,L islength,andcL = E/p(1 - v2 ) is the longitudinal
wave velocity (Leissa, 1969). The relative frequencies of the modes are given
below the patterns in Fig. 3.15.
Comparing the modes of the square plate with clamped edges to one with
free edges, we note that
1. the (1,1) mode has a frequency nearly 10 times greater than the (1, 1) mode
in a free plate.
2. three other modes exist below the (1, 1) mode in the clamped plate.
3. the X mode and ring mode are only about 0.5% different in frequency, and
the diameter of the ring node is smaller than it is in a free plate.
4. nondegenerate mode pairs (m, n ± n, m) exist when m - n = ± 2, 4, 6, ... ,
as in the free plates, but the transition from modes characteristic of rectangular plates to those of square plates changes much more abruptly as
Lx --+ Ly in clamped plates than in free plates (Warburton, 1954).
Relative frequencies of rectangular plates with clamped edges (from Leissa,
1969) are given in Table 3.4. The actual frequencies can be obtained by
multiplying the relative frequencies by 1.654cL h/L;.
OrnaEB
1.00 2.04 2.04 3.01
(2,0) - (0,2) (2,0)+ (0,2) (2,1) (1,2)
~[QJHE[±j 3.66 3.67 4.58 4.58
Fig. 3.15. Modal patterns for the first eight modes of a square plate with clamped edges.
Relative frequencies are given below the patterns.

![Fig. 3.15](figures/fig-3-15.png)

<!-- page: book 82 / pdf 97 -->

Table 3.4. Relative vibrational frequencies of rectangular plates with clamped edges.
Mode Mode Lx/Ly = 1 1.5 2 2.5 3 00
(0,0) CJ 1.00 0.75 0.68 0.66 0.64 0.62
(0,1) ~ 2.04 1.88 1.82 1.79 1.78 1.72
(1,0) IT] 2.04 1.16 0.88
(1,1) EB 3.01 '2..27 2.02 1.91 1.86 1.72
3.11. Rectangular Wood Plates
Wood can be described as an orthotropic material; it has different mechanical
properties along three perpendicular axes (longitudinal, radial, and tangential,
which we denote by L, R, and T). Thus, there are three elastic moduli and six
Poisson's ratios, although they are related by expressions of the form (Wood
Handbook,1974)
i,j = L, R, T.
Most plates in musical instruments are quarter-cut plates (the log is split or
sawed along two radii); the growth rings lie perpendicular to the plate. For a
quarter-cut plate, the axes Land R lie in the plane and the axis T in the
direction of the thickness. Thus, the constants of interest are EL , ER , VLR, and
VRL = VLRER/EL·
To describe the vibrational modes of wood plates generally requires four
elastic constants. These may be Young's moduli along (Ex) and across (Ey) the
grain, the in-plane shear modulus G, and the larger of the two Poisson ratios
vxy ' For a quarter-cut plate in the xy plane, Ex = EL, Ey = ER, G = GLR, vxy =
VLR, and Vyx = VRL' For other plate orientations, the elastic constants of the
plate may be combinations with other elastic constants of the wood (see
Fig. 1 in McIntyre and Woodhouse, 1986).
Since EL > ER in wood, the modal patterns in Fig. 3.13 that are particularly
characteristic of a square plate will not exist in square wood plates. However,
the corresponding modal patterns may appear in rectangular wood plates
when the ratio of length (along the grain) to width (across the grain) is
Lx = (EL)1/4
Ly ER
For Sitka spruce, for example, EdER = 12.8, VRL = 0.029, and vLR = 0.37
(Wood Handbook, 1974). Thus (2,0 ± 0,2) combination modes ofthe type in
Fig. 3.15, for example, might be expected in a rectangular plate with Lx/Ly =
1.9. (This is somewhat greater than the value 1.5, which has appeared several
places in the literature.)

<!-- page: book 83 / pdf 98 -->

600~-------''------'----Tr--'
500
400
300
[I]]
(2,0)
13
(0,2)
EEl +
(1,1)
100~ ________ ~ ____ ~ ____ ~ __ ~
1 1.5 2 2.5 3
Fig. 3.16. Modal frequencies of a quarter-cut spruce plate (Lx constant). The (1,1)
twisting mode has a slope of 1; the (0,2) bending mode has a slope of 2 (Caldersmith
and Rossing, 1983).
The modal frequencies of a quarter-cut spruce plate are shown in Fig. 3.16.
The (2, 0 ± 0,2) ring mode and X mode occur at about Lx/Ly = 2, as expected.
The curve relating the frequency of the (1, 1) mode to Lx/Ly has a slope of one,
as in the aluminum plate in Fig. 3.14, and for the (2,0) mode, the slope is two.
Some modal patterns obtained in the same spruce plate are shown in
Fig. 3.17. The (2,0) and (0,2) beam modes appear relatively unmodified when
Lxi Ly is well above or below the critical ratio of 2.08 where the X mode and
ring mode appear. Note that the (2, 0) and (0, 2) modes mix oppositely in phase
for Lx/Ly above and below 2.08.
Modes of vibration closely resembling the X mode and ring mode, along
with the (1, 1) twisting mode, have been used by violin makers for centuries to
tune the top and back plates of violins before assembling the instruments. If
a plate is held with the fingers at a nodal line and tapped at an antinode, the
trained ear of a skilled violin maker can ascertain whether the plate has a clear
and full ring. In recent years, many violin makers, following the lead of Carleen

![Fig. 3.16](figures/fig-3-16.png)

<!-- page: book 84 / pdf 99 -->

(a)
(b)
(c)
(d)
(e) l"
Fig. 3.17. Modal shapes of the A(2,0) + B(0,2) combination modes in a quarter-cut
spruce plate. In (a) and (e), IAI « 1 (opposite in sign in the two cases). In (f) and (j),
IBI « 1. In (c) and (h), Al B = ± 1 (Caldersmith and Rossing, 1983).
Hutchins, have used Chladni patterns to test and guide the tuning of these
three important modes (see Fig. 3.18).
Many of the formulas in Chapters 2 and 3 for vibrations of bars and plates
of isotropic material are easily modified for wood by substituting Ey or Ex for
E and Vyx vxy for v2 • For example, Eqs. (3.18) and (3.19) become
[ (m + 1)2 (n + 1)2J Imn = 0.453h ex ---y;- + Cy 4 ' (3.18')
where
and
and
0.113h 2 2 2 f" = ~CX, cy[(3.01l2) ,5 , ... ,(2n + 1) ]. (3.19')

![Fig. 3.17](figures/fig-3-17.png)

<!-- page: book 85 / pdf 100 -->

Fig. 3.18. Chladni patterns showing two modes of vibration in the top and back of a
viola (Hutchins, 1977).
The torsional stiffness Dxy of a wooden plate depends upon Ex> Ey, and G, but
it can be approximated by the geometric average J DxDy of the bending
stiffness in the x and y directions (Caldersmith, 1984). Thus, Eq. (3.21) can be
written as
J; - ~ {G _ hcycx 11 11 - LxLy~P - LyLx~
The analogue to Eq. (2.73) is, approximately,
G = JE:E; . 2(1 +~)
3.12. Bending Stiffness in a Membrane
~
2 (3.21')
(2.73')
In Chapter 2, we described a stiff string as being slightly barlike and added a
term to the equation of motion to represent the bending stiffness. We follow
the same approach now by describing a stiff membrane as being slightly
platelike, and we add a term to the equation of motion [Eq. (3.1) or (3.7)] to
represent the bending stiffness:
lPz T 2 h2 E 4 2 2 4 4
8t2 = -;;- V z - 12p(1 _ y2) V Z = C V z - S V z, (3.22)
where T is tension, (J is mass per unit area, h is thickness, E is Young's modulus,
p is density, y is Poisson's ratio, and v is the velocity oftransverse waves in the
membrane without stiffness.
Assuming a solution z = AJm(kr) cos mBcos (J)t leads to the equation
k2S4 (J)2
k2 + - - - = O. (3.23)
c4 c2

![Fig. 3.18](figures/fig-3-18.png)

<!-- page: book 86 / pdf 101 -->

Solving for the frequency gives
W Ckp:!-2S4 1=-2 =-2 1 +-2 . 1C 1C C
(3.24)
For a typical Mylar membrane used on a kettledrum, E = 3.5 X 109 N/m2,
h = 1.9 X 10-4 m, a (radius) = 0.328 m, p = 1.38 X 103 kg/m3, and 0" = 0.262
kg/m2, so that c = 100 mis, S4 = 8.7 X 10-3 m4/s2. With k = 10 m-l, the
k 2S4/V2 term in Eq. (3.22) is about 10-4, so the frequency of the drum is raised
about 0.5% by the effect of bending stiffness. In other drums, the frequency
change may be as large as 1%.
3.13. Shallow Spherical Shells
Vibrations of curved shells have been extensively studied, both theoretically
and experimentally, by various investigators. In addition to the flexural modes
of vibration found in a flat plate, a curved shell has many longitudinal,
torsional, and thickness shear modes. Fortunately, the lowest modes in a
0
B
-1
H
-2
1.5
1.0
00
000
0.5
0
0 2
A
H
Fig. 3.19. Calculated motion center B and frequency 00 for vibrations of amplitude A
on a thin spherical-cap shell of dome height H. The normal mode frequency for
small-amplitude vibrations is 000 (Fletcher, 1985).

![Fig. 3.19](figures/fig-3-19.png)

<!-- page: book 87 / pdf 102 -->

shallow shell are mainly flexural, and thus a simple theory of transverse
vibrations is quite accurate for treating the lowest modes.
Equation (3.11) for a flat plate can be suitably modified to describe a
shallow spherical shell by adding a term V2F/R, where R is the radius of
curvature of the shell, and F is Airy's stress function:
02Z Eh2 V2F
ot2 + 12p(1 _ v2) V4z + R = O. (3.25)
A second equation, in which h is the shell thickness, completes the problem
(Johnson and Reissner, 1958):
0
B -1
H
-2
1.4
1.2
1.0
W
Wo
0.8
0.6
0.4
0
... --" 0.2
"' " ,
,
\
0.2\
\
V4F _ hEV2 z = 0 R .
A
H
(3.26)
2
Fig. 3.20. Calculated motion center B and frequency w for vibrations of amplitude A
on a spherical-cap shell of dome height H when the normalized shell thickness h/H has
the value shown as a parameter. The normal mode frequency for small-amplitude
vibrations is woo The broken curve shows the limited range behavior of a moderately
thin everted shell (Fletcher, 1985).

![Fig. 3.20](figures/fig-3-20.png)

<!-- page: book 88 / pdf 103 -->

The modal frequencies of a spherical shell are generally somewhat greater
than those of a flat plate. In a clamped edge shell whose apex height H (above
the edge plane) equals shell thickness h, for example, the fundamental mode
has a frequency about 40% greater than that of a flat plate with the same radius
and thickness (Kalnins, 1963). Other modal frequencies for a shell with a
clamped edge are given in Kalnins (1963) and for a free edge in Reissner (1955).
In a very thin shell, in which flexural rigidity makes a minor contribution
to the restoring force, the frequency of the fundamental mode initially decreases
with amplitude A, as shown in Fig. 3.19. After reaching a minimum at an
amplitude A ~ 0.8H, it increases with amplitude (Fletcher, 1985).
When the shell is not ideally thin, the flexural rigidity cannot be ignored,
the frequency can be calculated by using a variational method (Reissner, 1964).
The results for values of hjH up to 2.0 are shown in Fig. 3.20. Again, the
fundamental frequency in each case falls initially with increasing amplitude,
reaches a minimum, and then rises again to exceed the original frequency Wo
for A greater than about 2H (Fletcher, 1985).
Also shown in Figs. 3.19 and 3.29 are calculated values of B, the centroid
of the oscillation. For very thin shells (h ::<;;; 0.3H), there is a second equilibrium
position with B < - H, but this is stable only for small amplitude vibrations,
and for which the mode frequency is less than woo
In a curved shell, there are five possible edge conditions (free, fixed, clamped,
hinged, and simply supported), whereas in a flat plate there are only three
(free, clamped, and simply supported). The clamped and simply supported
conditions allow the edges of a shell to move tangentially, so that inextensional
modes can occur (Grossman et aI., 1969).
3.14. Nonlinear Vibrations in Plates and Shallow Shells
Equation (3.11) can be extended to large-amplitude vibrations by adding a
term ofthe form - NV2 z, where N includes both radial and transverse stresses.
Physically, this represents an amplitude-dependent, membrane-type restoring
force due to stretching the plate On the outside of the bulge, compressing it On
the inside. The frequency of the fundamental mode rises approximately with
the square of the amplitude (Fletcher, 1985):
(3.27)
Thus, a flat plate is said to exhibit hardening spring beha vior (see Section 1.11).
In a shallow spherical shell, the nonlinearity at large amplitude can be
either of the hardening or softening spring type, depending upon the curvature.
In a shell with a fixed edge, softening occurs when the apex height H exceeds
the thickness h. When H = 2h and A = h, for example, the frequency is about
10% less than its small-amplitude value (Grossman et aI., 1969).
The softening effect at moderately large amplitude offsets some of the

<!-- page: book 89 / pdf 104 -->

increase in vibrational frequency with curvature. Again using as an example
a shell with a fixed edge having H = 2h, at small amplitude the fundamental
frequency is approximately twice that of a flat plate, but the ratio diminishes
to 1.6 when A = h.
Spherical, cylindrical, and conical shells all show nonlinear behavior of
the softening spring type at moderately large amplitude. A shell with two
independent radii of curvature Rx and Ry can show either hardening or
softening behavior, however. For most ratios of Rx/Ry, shells with a rectangular edge, for example, show an initial softening followed by a hardening
at very large amplitude. The hyperbolic parabola (Rx/Ry = -1), however,
shows the same type of hardening behavior as a flat plate (Leissa and Kadi,
1971).
An interesting case of nonlinear frequency shift has been noted in a small
gong used in Chinese opera. The gong, which has a slightly domed striking
surface, surrounded by conical shoulders, glides upward by about two semitones after being struck (Rossing and Fletcher, 1983). That is, the frequency
at the large initial amplitude is some 12% lower than at small amplitude, thus
illustrating a nonlinearity of the softening spring type shown in Fig. 3.19.
Nonlinear behavior at large amplitude gives rise to harmonics of the
fundamental frequency. For small amplitudes, the amplitude A2 of the second
harmonic varies with A~ and that of the third harmonic A3 with A~, where Al
is the fundamental amplitude. For Al ~ H, however, the motion becomes
more nearly symmetric, and A2 decreases with increasing A 1 • Indeed, in
the thin-shell approximation, A2 is zero for Al ~ O.8H (Fletcher, 1985). In
approximations of higher order, the influence of A2 on A 3, etc., is taken into
account, and the harmonic structure changes in a rather complex way with
amplitude.
3.15. Driving Point Impedance
In Section 1.7, we discussed the mechanical impedance Z (and its reciprocal,
the mobility or mechanical admittance Y') ofa simple oscillator. In Fig. 1.13(a),
the real part of the admittance reaches its maximum value at resonance, while
the imaginary part goes through zero. On the Nyquist plot in Fig. 1.13(b), the
entire frequency span from co = 0 to co -+ 00 represents a complete circle.
In a more complex system, the impedance depends upon the location at
which the force F and the velocity i5 are measured. If the force F is applied at
a single point and the velocity i5 is measured at the same point, the quotient
F(nd/i5(nd = Z, is called the driving-point impedance. Measuring F and i5 at
different locations gives a transfer impedance.
The driving point impedance is often measured by means of an impedance
head, which incorporates both a force transducer and accelerometer, as
shown in Fig. 3.21. Both transducers employ piezoelectric crystals, and the
accelerometer has an inertial mass attached to the crystal, as shown. Since

<!-- page: book 90 / pdf 105 -->

Excitation
Acceleration
outpu:t~:::!.-~~~~r
Force
,-LL-L.L...<...L.<.'i;---output
Test structure
Fig. 3.21. Impedance head consisting of an accelerometer and force transducer.
attaching the impedance head adds mass m to the structure, the measured
impedance Z~ is the true driving point impedance Zl plus the impedance jwm
of the added mass m below the force transducer:
Z~ = Zl + jwm. (3.28)
The second term can be minimized by placing the force transducer next to the
structure and making its mass as small as possible.
In practice, the impedance head is generally attached to an electromagnetic
shaker, which furnishes the driving force or excitation. The output of the
accelerometer is integrated to obtain a velocity signal, which is divided by the
force to obtain the admittance (or vice versa for impedance). The driving force
may be a swept sinusoid, random noise, or pseudorandom noise. When
random noise is used, it is necessary to employ a real-time spectrum analyzer
to obtain the admittance or impedance of the structure as a function of
frequency "(of ten called the frequency response function).
3.15.1. Impedance of Infinite Bars and Thin Plates
The input impedance for longitudinal waves in an infinitely long bar is simply
JlCL' where Jl is the mass per unit length and CL is the longitudinal wave speed.
The input impedance for flexural waves is a little more difficult to calculate,
since the speed of flexural waves is frequency dependent (Section 2.15), and
also because in flexure, there are exponentially decaying near fields in addition
to the propagating waves (Cremer et ai., 1973). The impedance is
- l+j Z(f) = Jlv(f)-2-· (3.29)
I
The impedance is complex and increases with fl, as does the flexural iwave
speed v(f), up to a certain limiting frequency.

![Fig. 3.21](figures/fig-3-21.png)

<!-- page: book 91 / pdf 106 -->

The input impedance of a thin, isotropic, infinite plate, on the other hand,
turns out to be real and independent of the frequency (Cremer et aI., 1973):
(3.30)
where B is the flexural stiffness, (J is the mass per unit area, h is the thickness,
and v is Poisson's ratio.
3.15.2. Impedance of Finite Bars and Plates
When the driving point impedance or admittance of a finite structure is plotted
as a function of frequency, a series of maxima and minima are added to the
curves for the corresponding infinite structure. The normalized driving-point
impedance at one end of a bar with free ends is shown in Fig. 3.22. The heavily
damped curve (<5 = 1) approximates Eq. (3.29) for an infinite bar, while the
lightly damped curve (<5 = 0.01) has sharp maxima and minima.
The minima in Fig. 3.22 correspond to normal modes of the bar, whereas
-
-
-
10 ~
-
I -
- ......... DE = 0.01 I
I
:: DE = 0.1 I - L ~l .~ )1 ~ -
- ) Dr = 1.0~
::: ( \r-"---lL jA j;, =---. l. -
I ,v( 'If 'I ~
- I Y - \.. I
== 1/ : 1/ -
- f ~ V I10- 3
~I j I I I I I I I I I I I
o 2 3 4 5 6 7 8 9 10 11 12
Fig. 3.22. Normalized driving-point impedance at one end of a bar with free ends. Note
that the horizontal axis is proportional to Jl; the normalized impedance, which
includes a factor II!, decreases with frequency even though the actual driving-point
impedance increases as Jl. Three different values of damping are shown (Snowdon,
1965).

![Fig. 3.22](figures/fig-3-22.png)

<!-- page: book 92 / pdf 107 -->

100
90
80
70
0
'" 60
:,
00 50 .2
0
N 40
30
20
10
Drive _ 1, -+
pOint ~f L....:.....Jf
~- ~ 1-\
1'\
1\ \ r-'
I--
I
I
I
1\
\
\
100
90
80
70
1
/ \
I
6O :,
00 50 .2
~ ~
I 30
20
10
Drive - I, - t pOint ~~
r- - -
--
\ 7'/
/
I
I
\1
o W ~ 60 WIOOIW 1~16O
Frequency (Hz)
o W ~ 60 W 1001WI~ 6O
Frequency (Hz)
(a) (b)
Fig. 3.23. Driving-point admittance of a rectangular plate with simply-supported
edges: (a) driven at the center and (b) driven off center (after Cremer et aI., 1973).
the maxima occur at frequencies for which the bar vibrates with a nodal line
passing through the driving point. Impedance minima (admittance maxima)
correspond to resonances, while impedance maxima (admittance minima)
correspond to antiresonances.
The driving-point admittance at two different locations on a rectangular
plate with simply supported edges is shown in Fig. 3.23. In these graphs,
resonances corresponding to normal modes of the plate give rise to maxima
on the curves. Note that some normal modes are excited at both driving points
but some are not (when a node occurs too near the driving point).
References
Caldersmith, G.W. (1984). Vibrations of orthotropic rectangular plates. Acustica 56,
144- 152.
Caldersmith, G., and Rossing, T.D. (1983). Ring modes, X-modes and Poisson coupling.
Catgut Acoust. Soc. Newsletter, No. 39,12- 14.
Caldersmith, G., and Rossing, T.D. (1984). Determination of modal coupling in vibrating
rectangular plates. Applied Acoustics 17, 33-44.
Chladni, E.F.F. (1802). "Die Akustik," 2nd ed. Breitkopf u. Hartel, Leipzig.
Cremer, L. (1984). "The Physics of the Violin." Translated by J.S. Allen, M.I.T. Press,
Cambridge, Massachusetts.
Cremer, L., Heckl, M., and Ungar, E.E. (1973). "Structure-Borne Sound," Chapter 4.
Springer-Verlag, Berlin and New York.

![Fig. 3.23](figures/fig-3-23.png)

<!-- page: book 93 / pdf 108 -->

Fletcher, N.H. (1985). Nonlinear frequency shifts in quasispherical-cap shells: Pitch
glide in Chinese gongs. J. Acoust. Soc. Am. 78, 2069-2073.
French, A.P. (1971). "Vibrations and Waves," p. 181ff. Norton, New York.
Grossman, P.L., Koplik, B., and Yu, Y-Y. (1969). Nonlinear vibrations of shallow
spherical shells. J. Appl. Mech. 36,451-458.
Hearmon, R.F.S. (1961). "Introduction to Applied Anisotropic Elasticity." Oxford
Univ. Press, London.
Hutchins, C.M. (1977). Another piece of the free plate tap tone puzzle. Catgut Acoust.
Soc. Newsletter, No. 28, 22.
Hutchins, C.M. (1981). The acoustics ofviolin plates. Scientific American 245 (4), 170.
Johnson, M.W., and Reissner, E. (1958). On transverse vibrations of shallow spherical
shells. Q. Appl. Math. 15, 367-380.
Kalnins. A. (1963). Free nonsymmetric vibrations of shallow spherical shells. Proc. 4th
U.S. Congo Appl. Mech., 225-233. Reprinted in "Vibrations: Beams, Plates, and
Shells" (A. Kalnins and C.L. Dym, eds.), Dowden, Hutchinson and Ross, Stroudsburg, Pennsylvania 1976.
Kinsler, L.E., Frey, A.R., Coppens, A.B., and Sanders, J.V. (1982). "Fundamentals of
Acoustics," 3rd ed., Chapter 4. Wiley, New York.
Leissa, A.W. (1969). "Vibration of Plates," NASA SP-160, NASA, Washington, D.C.
Leissa, A.W., and Kadi, A.S. (1971). Curvature effects on shallow spherical shell
vibrations, J. Sound Vibr. 16, 173-187.
McIntyre, M.E., and Woodhouse, J. (1984/1985/1986). On measuring wood properties,
Parts 1, 2, and 3, J. Catgut Acoust. Soc. No. 42, 11-25; No. 43, 18-24; and
No. 45, 14-23.
Morse, P.M. (1948). "Vibration and Sound," Chapter 5. McGraw-Hill, New York.
Reprinted 1976, Acoustical Soc. Am., Woodbury, New York.
Morse, P.M., and Ingard, K.U. (1968). Chapter 5. "Theoretical Acoustics," McGrawHill, New York. Reprinted 1986, Princeton Univ. Press, Princeton, New Jersey.
Rayleigh, Lord (1894). "The Theory of Sound," Vol. 1, 2nd ed., Chapters 9 and 10.
Macmillan, New York. Reprinted by Dover, New York, 1945.
Reissner, E. (1946). On vibrations of shallow spherical shells. J. Appl. Phys. 17,
1038-1042.
Reissner, E. (1955). On axi-symmetrical vibrations of shallow spherical shells. Q. Appl.
Math. 13,279-290.
Rossing, T.D. (1982a). "The Science of Sound," Chapters 2 and 13. Addison-Wesley,
Reading, Massachusetts.
Rossing, T.D. (1982b). The physics of kettledrums. Scientific American 247 (5), 172-178.
Rossing, T.D. (1982c). Chladni's law for vibrating plates. American J. Physics 50,
271-274.
Rossing, T.D., and Fletcher, N.H. (1983). Nonlinear vibrations in plates and gongs. J.
Acoust. Soc. Am. 73, 345-351.
Snowdon, J.C. (1965). Mechanical impedance of free-free beams. J. Acoust. Soc. Am.
37,240-249.
Ver, I.L., and Holmer, C.I. (1971). Interaction of sound waves with solid structures. In
"Noise and Vibration Control" (L.L. Beranek, ed.). McGraw-Hill, New York.
Waller, M.D. (1938). "Vibrations of free circular plates. Part I: Normal modes. Proc.
Phys. Soc. SO, 70-76.
Waller, M.D. (1949). Vibrations offree rectangular plates. Proc. Phys. Soc. London B62,
277-285.

<!-- page: book 94 / pdf 109 -->

Waller, M.D. (1950). Vibrations of free elliptical plates. Proc. Phys. Soc. London B63,
451-455.
Waller, M.D. (1961). "Chladni Figures: A study in Symmetry." Bell, London.
Warburton, G.B. (1954). The vibration of rectangular plates. Proc. Inst. Mech. Eng.
Al68,371-384.
Wood Handbook (1974). Mechanical properties of wood. In "Wood Handbook:
Wood as an Engineering Material." U.S. Forest Products Laboratory, Madison,
Wisconsin.
