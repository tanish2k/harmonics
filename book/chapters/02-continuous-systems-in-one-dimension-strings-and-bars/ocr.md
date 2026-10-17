---
chapter: 2
title: "Continuous Systems in One Dimension: Strings and Bars"
book_pages: 33-64
pdf_pages: 48-79
stage: 1-ocr
note: Raw OCR text layer. Prose is reliable; equations and symbols are not.
---

# Chapter 2. Continuous Systems in One Dimension: Strings and Bars

<!-- page: book 33 / pdf 48 -->

CHAPTER 2
Continuous Systems in One Dimension:
Strings and Bars
In the last chapter, we considered vibrating systems consisting of one or more
masses, springs, and dampers. In this chapter, we will focus on systems in
which these elements are distributed continuously throughout the system
rather than appearing as discrete elements. We begin with a system composed
of several discrete elements, then allow the number of elements to grow larger,
eventually leading to a continuum.
2.1. Linear Array of Oscillators
The oscillating system with two masses in Fig. 1.20 was shown to have
two transverse vibrational modes and two longitudinal modes. In both the
longitudinal and transverse pairs, there is a mode of low frequency in which
the masses move in the same direction and a mode of higher frequency in
which they move in opposite directions.
The normal modes of a three-mass oscillator are shown in Fig. 2.l. The
masses are constrained to move in a plane, and so there are six normal modes
of vibration, three longitudinal and three transverse. Each longitudinal mode
will be higher in frequency than the corresponding transverse mode. If the
masses were free to move in three dimensions, there would be 3 x 3 = 9
normal modes, three longitudinal and six transverse.
Increasing the number of masses and springs in our linear array increases
the number of normal modes. Each new mass adds one longitudinal mode and
(provided the masses move in a plane) one transverse mode. The modes of
transverse vibration for mass/spring systems with N = 1 to 24 masses are
shown in Fig. 2.2; note that as the number of masses increases, the system
takes on a wavelike appearance. A similar diagram could be drawn for the
longitudinal modes.
As the number of masses in our linear system increases, we take less and
less notice of the individual elements, and our system begins to resemble a
vibrating string with mass distributed uniformly along its length. Presumably,
we could describe the vibrations of a vibrating string by writing N equations

<!-- page: book 34 / pdf 49 -->

Fig. 2.1. Normal modes of a three-mass oscillator. Transverse mode (a) has the lowest
frequency and longitudinal mode (f) the highest.
Mode 2 3 4 5 ... 24
N = 1 ~
N=2 ~ ~
N=3 ~ ~ AY'
N=4 ~ ~ ~ V'v
N = 5 ~~ ............ ~ ~
N=24~ "V 'V" • •••
Fig. 2.2. Modes of transverse vibration for mass/spring systems with different numbers
of masses. A system with N masses has N modes.

![Fig. 2.1](figures/fig-2-01.png)

![Fig. 2.2](figures/fig-2-02.png)

<!-- page: book 35 / pdf 50 -->

of motion for N equally spaced masses and letting N go to infinity, but it is
much simpler to consider the shape of the string as a whole.
2.2. Transverse Wave Equation for a String
The study of vibrating strings has a long history. Pythagoras is said to have
observed how the division of a stretched string into two segments gave
pleasing sounds when the lengths of these two segments had a simple ratio
(2: 1, 3: 1, 3: 2, etc.). These are examples of normal modes of a string fixed
at its ends. Closer examination of the motion of a string reveals that the
normal modes depend upon the mass of the string, its length, the tension
applied, and the end conditions.
Consider a uniform string (Fig. 2.3) with linear density J.1. (kg/m) stretched
to a tension T (newtons). The net force dF, restoring segments ds to its
equilibrium position, is the difference between the y components of T at the
two ends of the segment:
dFy = (T sin lJ)x+dx - (T sin lJ)x.
Applying the Taylor's series expansion f(x + dx) = f(x) + of (x) dx + ... to
T sin lJ and keeping first-order terms gives ax
dF = [(T . ll) o(T sin lJ) d ] _ (T . ll) = o(T sin lJ) d
y sm {7 x + ax x sm u x ax x.
x
T
I
I
I dy
I
I
----------------~ dx I
I
I
I
I
I
I
I
I
I
I
I
x + dx
Fig. 2.3. Segments of a string with tension T.
(2.1)

![Fig. 2.3](figures/fig-2-03.png)

<!-- page: book 36 / pdf 51 -->

For small displacement y, sin e can be replaced by tan e, which is also iJy/iJx:
d = iJ(T iJy/iJx) d = T iJ2y d (2.2) Fy iJx x iJx2 x.
The mass of the segment ds is j,tds, so Newton's second law of motion becomes
iJ2y iJ2y
T iJx2 dx = (j,tds) iJt2 . (2.3)
Since dy is small, ds ~ dx. Also, we write c2 = T/j,t and obtain
iJ2y T iJ2y 2 iJ2y -=--=c - (2.4) iJt2 j,t iJx2 iJx2·
This is the well-known equation for transverse waves in a vibrating string.
2.3. General Solution of the Wave Equation: Traveling Waves
The general solution of Eq. (2.4) can be written in a form credited to
d'Alembert (1717-1783):
y = I1(ct - x) + I2(ct + x). (2.5)
The function 11 (ct - x) represents a wave traveling to the right with a velocity
c; similarly, I2(ct + x) represents a wave traveling to the left with the same
velocity. The nature of functions 11 and 12 is arbitrary; they could be sinusoidal
or they could describe impulsive waves, for example. In fact, the two independent functions 11 and 12 can be chosen so that their sum represents any
desired initial displacement y(x, 0) and velocity iJy/iJt = y(x, 0).
Differentiation of Eq. (2.5) by x and t leads to
iJy/iJx = - I~ + 12,
and (2.6)
iJy/iJt = c(f~ + I;),
where I{ and I~ are derivatives of the two functions with respect to their
arguments.
2.4. Reflection at Fixed and Free Ends
In order to understand wave reflection at the ends of a string, we first consider
what happens to a single pulse at fixed and free ends of a string, as indicated
in Fig. 2.4. By fixed end, we understand that the string is securely fastened,
but free end requires some explanation. We need to maintain tension in the
x direction, but we want the string to move freely in the y direction. Thus, we
imagine it is fastened to a massless ring that slides up and down on a rod
without friction.

<!-- page: book 37 / pdf 52 -->

, I I \
I \ \
I \ \
------_.,-- ----------,---, \ .. ~-----
\
\
" I \
.-+ \
\ I
----~ '---
(b)
Fig. 2.4. Reflection ofa pulse at a fixed end (a) and at a free end (b). In (a) the appropriate
boundary condition can be met by having an imaginary pulse of opposite phase meet
the real pulse at x = O. In (b) the imaginary pulse has the same phase.
1. At a fixed end, y = o. Assuming that the string is fixed at x = 0, the
general solution [Eq. (2.5)] becomes
y = 0 = fl(ct - 0) + f2(ct + 0),
from which
fl(ct) = -f2(ct).
Thus, an up pulse reflects as a down pulse, as shown in Fig. 2.4(a).
2. At a free end, oy/ox = 0 because no transverse force is possible.
Thus, from Eq. (2.6),
f~ (ct) = f~(ct).
Integration of Eq. (2.8a) gives
An up pulse now reflects as an up pulse, as shown in Fig. 2.4(b).
(2.7)
(2.8a)
(2.8b)
Of couse, many other end conditions are possible. For example, the string
may be attached to a string with a different linear density /1, to a spring, or to
a mass. A particularly important case is that of an end support that is nearly
fixed but yields slightly, such as the bridge of a piano or violin.
2.5. Simple Harmonic Solutions to the Wave Equation
In order to see how simple harmonic motions are propagated along a string,
we let the functions fl and f2 in the general solution [Eq. (2.5)J each consist

![Fig. 2.4](figures/fig-2-04.png)

<!-- page: book 38 / pdf 53 -->

of a sine term and a cosine term
y(x,t) = Asin~(et - x) + Bcos w (et - x) + Csin w (et + x)
e e e
+ Dcos~(et + x) = Asin(wt - kx) + Bcos(wt - kx) e
+ C sin(wt + kx) + D cos(wt + kx),
where k = wje = 2nj). is known as the wave number.
Alternatively, we could have used the complex notation
ji(x, t) = Aei(wt-kx) + Bei(wt+kX),
where ji, A, and B are complex. In this case, y(x, t) = Re ji(x, t).
2.6. Standing Waves
(2.9)
(2.10)
Consider a string of length L fixed at x = 0 and x = L. The first condition
y(O, t) = 0 requires that A = - C and B = - D in Eq. (2.9), so
y + A [sin(wt - kx) - sin(wt + kx)] + B[cos(wt - kx) - cos(wt + kx)].
(2.11)
Using the sum and difference formulas, sin(x ± y) = sinxcosy ± cosxsiny
and cos(x ± y) = cosxcosy += sinxsiny,
y = 2A sin kx cos wt - 2B sin kx sin wt
= 2[A cos wt - B sin wt] sin kx. (2.12)
The second condition y(L, t) = 0 requires that sin kL = 0 or wLje = nn.
This restricts w to values Wn = nnejL or In = n(ej2L). Thus, the string has
normal modes of vibration:
(2.13)
These modes are harmonic, because each In is n times i1 = ej2L.
The general solution of a vibrating string with fixed ends can be written as
a sum of the normal modes:
y = L (Ansinwnt + Bn cos wnt) sin knx, (2.14) n
and the amplitude of the nth mode is Cn = J A; + B;. At any point
y(x, t) = L yix, t). n
Alternatively, the general solution could be written as
y = L Cnsin(wnt + ,pn)sinknx, (2.15) n
where Cn is the amplitude of the nth mode and ,pn is its phase.

<!-- page: book 39 / pdf 54 -->

2.7. Energy of a Vibrating String
When a string vibrates in one of its normal modes, the kinetic and potential
energies alternately take on their maximum value, which is equal to the total
energy,just as in the simple mass-spring system discussed in Section 1.3. Thus,
the energy of a mode can be calculated by considering either the kinetic or the
potential energy. The maximum kinetic energy of a segment vibrating in its
nth mode is
Integrating over the entire length gives
E = W~P.L(A2 + B2) = w~p.L C2
" 4 " " 4 II·
(2.16)
The potential and kinetic energies of each mode have a time average value
that is E,,/2. The total energy of the string can be found by summing up the
energy in each normal mode:
2.8. Plucked String: Time and Frequency Analyses
When a string is excited by bowing, plucking, or striking, the resulting vibration
can be considered to be a combination of several modes of vibration. For
example, if the string is plucked at its center, the resulting vibration will consist
of the fundamental plus the odd-numbered harmonics. Fig. 2.5 illustrates how
the modes associated with the odd-numbered harmonics, when each is present
in the right proportion, add up at one instant in time to give the initial shape
of the center-plucked string. Modes 3, 7, 11, etc., must be opposite in phase
from modes, 1, 5, and 9 in order to give maximum displacement at the center,
as shown at the top. Finding the normal mode spectrum of a string given its
initial displacement calls for frequency analysis or Fourier analysis.
~Ha=O"" Relative
~1 amplitude Phase ., Spectrum
1 + "c::I
~
::s 2 0 ~ 3 .1.
9 e
4 0
~
'" bO
5 ...L 0
25 + ....l
~
6 0 11
7 ...L Frequency 49
Fig. 2.5. Frequency analysis of a string plucked at its center. Odd-numbered modes of
vibration add up in appropriate amplitude and phase to give the shape of the string.

![Fig. 2.5](figures/fig-2-05.png)

<!-- page: book 40 / pdf 55 -->

t=O
--_ t =ioT
-- ___
... ~---- <..-. ----+-........ 1
~ __ --- --____ t = sT
---
:::..::-------
___ sa
~----
----~ 4- t=±T
--- ---~
-----_ --- t =-toT
"'- -?.ooe.-- ./
....... -::::!'!!--' <---~ .............
--- t=iT
-- t =1T
Fig. 2.6. Time analysis of the motion of a string plucked at its midpoint through one
half cycle. Motion can be thought of as due to two pulses traveling in opposite
directions.
Since all the modes shown in Fig. 2.5 have different frequencies of vibration,
they quickly get out of phase, and the shape of the string changes rapidly after
plucking. The shape of the string at each moment can be obtained by adding
the normal modes at that particular time, but it is more difficult to do so
because each of the modes will be at a different point in its cycle. The resolution
of the string motion into two pulses that propagate in opposite directions on
the string, which we might call time analysis, is illustrated in Fig. 2.6. If the
string is plucked at a point other than its center, the spectrum or recipe of the
constituent modes is different, of course. For example, if the string is plucked
! of the distance from one end, the spectrum of mode amplitudes shown in
Fig. 2.7 is obtained. Note that the 5th harmonic is missing. Plucking the string
t of the distance from the end suppresses the 4th harmonic, etc. (In Fig. 2.5,
plucking it at t the distance eliminated the 2nd harmonic as well as other
even-numbered ones.)
A time analysis of the string plucked at ! of its length is shown in Fig. 2.8.
A bend racing back and forth within a parallelogram boundary can be viewed
as the resultant of two pulses (dashed lines) traveling in opposite directions.

![Fig. 2.6](figures/fig-2-06.png)

<!-- page: book 41 / pdf 56 -->

\/
o f Sf 10f lSf
Fig. 2.7. Spectrum of a string plucked one-fifth of the distance from one end.
O.OST
O.lT ~~~~7~- __ - ./ /~~_ _~ ~ __ ~ 7 ----...<./ - ---. ./ ~ ~
</~-~--...;;.------ 0.2T -----=-"'-_-_-_- ./ - - _ _-......:==----;7,..----
-- - --" -? «--
<' /~---~-- = i- _ _ _./ ... _-_----;:.-::...... ___ _
- - ""%l _ "
-- - - " ...,. ~
0.3T
<" ~-==--- - // ~ - - ..." == -....;: - - - -,.....:/ /' -~ --:
O.4T /~--- ~~--
O.ST//~------J,-~-/:7-----_
--- /' <1--~
F(t) lL-.............. _. _--,r
o 0.2 0.4 0.6 0.8 1.0
tiT
Fig. 2.8. Time analysis through one half cycle ofthe motion of a string plucked one-fifth
of the distance from one end. The motion can be thought of as due to two pulses
[representing the two terms in Eq. (2.5)] moving in opposite directions (dashed curves).
The resultant motion consists of two bends, one moving clockwise and the other
counterclockwise around a parallelogram. The normal force on the end support, as a
function of time, is shown at the bottom.

![Fig. 2.7](figures/fig-2-07.png)

![Fig. 2.8](figures/fig-2-08.png)

<!-- page: book 42 / pdf 57 -->

Each of these pulses can be described by one term in d' Alembert's solution
[Eq. (2.5)].
Each of the normal modes described in Eq. (2.13) has two coefficients An
and Bn whose values depend upon the initial excitation of the string. These
coefficients can be determined by Fourier analysis. Multiplying each side of
Eq. (2.14) and its time derivative by sin mnxlL and integrating from 0 to L
gives the following formulae for the Fourier coefficients:
2 fL . nnx An = -- y(x, 0) sm - dx,
wnL 0 L
(2.17)
2 fL . nnx Bn = - y (x, 0) sm-dx.
L 0 L (2.18)
Using these formulae, we can calculate the Fourier coefficients for the string
of length L plucked with amplitude h at one-fifth of its length, as shown in the
time analysis in Fig. 2.8. The initial conditions are
y(x,O) = 0,
5h
y(x, 0) = LX,
= .5h(1 _~) 4 L'
o ~ X ~ LIS, (2.19)
LIS ~ x ~ L.
Using the first condition in Eq. (2.17) gives An = O. Using the second condition
in Eq. (2.18) gives
B = - - x sm-dx + - 1 - - sm-dx 2 fLIS 5h . nnx 2 fL ( x). nnx
n L 0 L L L LIS L L
25h . nn = 2n2 n2 sm S ' (2.20)
The individual Bn's become: Bl = 0.7444h, B2 = 0.3011h, B3 = 0.1338h,
B4 = 0.0465h, Bs = 0, B6 = -0.0207h, etc. Figure 2.7 shows 20 10glBnl for
n = 0 to 15. Note that Bn = 0 for n = 5, 10, 15, etc., which is the signature of
a string plucked at liS of its length.
2.9. Struck String
In considering the plucked string, we assumed an initial displacement (varying
from 0 to 2h along the length of the string) but a zero initial velocity (everywhere) at t = O. Now, we consider the opposite set of conditions: zero initial
displacement with a specified initial velocity. This velocity could be imparted
by a hard hammer that strikes the string at t = 0, for example. Of course, a
blow by a real hammer does not instantly impart a velocity to the string; in

<!-- page: book 43 / pdf 58 -->

fact, the nature of the initial velocity depends in a complicated way on a
number of factors, such as the compliance of the hammer. Various models
of hammer-string interaction are discussed in a series of papers by Hall
(1986, 1987a,b).
Suppose that the string is struck by a hard, narrow hammer having a
velocity V. After a short time t, a portion of the string with length 2ct and mass
2p,ct is set into motion. As this mass increases and becomes comparable to the
hammer mass M, the hammer is slowed down and would eventually be
stopped. With a string of finite length, however, reflected impulses return while
the hammer still has appreciable velocity, and these reflected impulses interact
with the hammer in a rather complicated way, causing it to be thrown back
from the string.
At the point of contact, the string and hammer together satisfy the equation
Mo2y = T ~(Oy) ot2 ox ' (2.21)
while elsewhere the string continues to satisfy Eq. (2.4). The discontinuity in
the string slope ~ (;~). according to Eq. (2.21), is responsible for the force
that slows down the hammer. Equation (2.21) is satisfied at the contact point
by a velocity
v(t) = Ve-t1t, (2.22)
where, = Mc/2T may be termed the deceleration time (Hall, 1986). The
corresponding displacement is
y(t) = V,(1 - e-t1t). (2.23)
The displacement at the contact point approaches VMc/2T, and the velocity
approaches zero. If the string were very long, the displacement and velocity
elsewhere on the string could be found by substituting t - [(x - xo)/c] for t
in Eqs. (2.24) and (2.25), as shown in Fig. 2.9.
Only when the string is very long or the hammer is very light does the
hammer stop, as in Fig. 2.9. In a string of finite length, reflected pulses return
from both ends of the strings and interact with the moving hammer in a fairly
complicated way. Eventually, the hammer is thrown clear of the string, and
the string vibrates freely in its normal modes.
In general, the harmonic amplitudes in the vibration spectrum of a struck
string fall off less rapidly with frequency than those of the plucked strings
shown in Figs. 2.5 and 2.7. For a very light hammer whose mass M is much
less than the mass of the string Ms, the spectrum dips to zero for harmonic
numbers that are multiples of l/P (where the string is struck at a fraction P
of its length), but otherwise does not falloff with frequency, as shown in
Fig. 2.1O(a). (The spectrum of sound radiated by a piano, which may be
quite different from the vibration spectrum of the string, will be discussed in
Chapter 12).

<!-- page: book 44 / pdf 59 -->

$
::2-
Q)
> ..!l
>.
~
" I::
"
"1j "
0
~
44 2. Continuous Systems in One Dimension: Strings and Bars
-%~-
v
v
Fig. 2.9. Displacement and velocity of a long string at successive times after being struck
by a hard narrow hammer having a velocity V.
If the hammer mass is small but not negligible compared to the mass of the
string, the spectrum envelope falls off as l/n (6 dB/octave) above a mode
number given by nm = 0.73 Ms/M, as shown in Fig. 2.10(b). Note that for
high harmonic (mode) numbers, there are missing modes between those in
Fig.2.10(a).
The effect of hammer compliance and application to pianos will be discussed
in Chapter 12.
0
-10
-20
0 fdf3 2fdf3 3fdf3
Frequency
(a)
o
~-IO
" I::
" " "1j
o
~
-20
o fdf3 2f,/f3 3fdf3 4f,/f3 5fdf3
Frequency
(b)
Fig. 2.10. Spectrum envelopes for a string struck at a fraction P of its length: (a) hammer
mass M « string mass Ms; (b) M = 0.4 PMs (from Hall, 1986).

![Fig. 2.9](figures/fig-2-09.png)

![Fig. 2.10](figures/fig-2-10.png)

<!-- page: book 45 / pdf 60 -->

2.10. Bowed String
The motion of a bowed string has interested physicists for many years, and
much has been written on the subject. In this chapter, we give only a brief
description of some of the important features; the subject will be discussed
more fully in a later chapter on string instruments.
As the bow is drawn across the string of a violin, the string appears to
vibrate back and forth smoothly between two curved boundaries, much like
a string vibrating in its fundamental mode. However, this appearance of
simplicity is deceiving. Over a hundred years ago, Helmholtz (1877) showed
that the string more nearly forms two straight lines with a sharp bend at the
point of intersection. This bend races around the curved path that we see,
making one round trip each period of the vibration.
To observe the string motion, Helmholtz constructed a vibration microscope, consisting of an eyepiece attached to a tuning fork. This was driven in
sinusoidal motion parallel to the string, and the eyepiece was focused on a
bright-colored spot on the string. When Helmholtz bowed the string, he saw
a Lissajous figure (see Section 1.10). The figure was stationary when the tuning
fork frequency was an integral fraction of the string frequency. Helmholtz
noted that the displacement of the string followed a triangular pattern at
whatever point he observed it, as shown in Fig. 2.11. The velocity waveform
at each point alternates between two values.
Other early work on the subject was published by Krigar-Menzel and
Raps (1891) and by Nobel laureate c.V. Raman (1918). More recent experiments by Schelleng (1973), McIntyre, et al. (1981), Lawergren (1980), Kondo
and Kubata (1983), and by others have verified these early findings and have
greatly added to our understanding of bowed strings. An excellent discussion
of the bowed string is given by Cremer (1981).
The motion of a bowed string is shown in Fig. 2.12. A time analysis in
Fig. 2.12(A) shows the Helmholtz-type motion of the string; as the bow moves
ahead at a constant speed, the bend races around a curved path. Fig. 2.l2(B)
shows the position of the point of contact at successive times; the letters
correspond to the frames in Fig. 2.12(A). Note that there is a single bend in
the bowed string, whereas in the plucked string (Fig. 2.8), we had a double
bend.
y(t)~
v(t)
/"vAv ~
(a) (b) (e)
Fig. 2.11. Displacement and velocity of a bowed string at three positions along its
length: (a) at x = Lj4, (b) at the center, and (c) at x = 3Lj4.

![Fig. 2.11](figures/fig-2-11.png)

<!-- page: book 46 / pdf 61 -->

<tr---------------> (,' Ii) ...... -------------- (~-----------------) (b)
~' --~ --------------
~----------- .... + --... _;;. (c)
+
...... -------------- --------------- -------------...
---
(d)
(e)
4t~=::.:---c::::: ::: T --:~ (f) ....... ~)
-------------- + --------..:!---
-----------", ......
------------_ .....
(A)
_ ... ....
i:: /~/
(g) E (a) ~/ (h) (it/"
~ (g)
-;:; (b) (f M'd . f'b . - ---- ----- ------- 1 pomt 0 VI ratIOn is .----- ---(e)-------- Rest-point of string
(h) (c) \d)
Time
(B)
Fig. 2.12. Motion of a bowed string. (A) Time analysis of the motion, showing the shape
of the string at eight successive times during the cycle. (B) Displacement of the bow
(dashed line) and the string at the point of contact (solid line) at successive times. The
letters correspond to the letters in (A).
The action of the bow on the string is often described as a stick and slip
action. The bow drags the string along until the bend arrives [from (a) in
Fig. 2.12(A)] and triggers the slipping action of the string until it is picked up
by the bow once again [frame (c)]. From (c) to (i), the string moves at th:feed
of the bow. The velocity of the bend up and down the string is the usual T//1.
The envelope around which the bend races [the dashed curve in Fig.
2.12(A)] is composed of two parabolas with a maximum amplitude that is
proportional, within limits, to the bow velocity. It also increases as the string
is bowed nearer to one end.
The actual string motion may be a superposition of several Helmholtz-type
motions. Also, if the bowing point is at an integral fraction of the length, so
that certain harmonics are not excited, the displacement curves take on

![Fig. 2.12](figures/fig-2-12.png)

<!-- page: book 47 / pdf 62 -->

ripples. These and many other details of bowed string motion are treated
elegantly by Cremer (1981).
2.11. Driven String: Impedance
One way to excite a string is to apply a transverse force f(t) to one end. We
first consider an infinite string with tension T and a transverse force J(t) =
FeiCfJt as shown in Fig. 2.13. Since the string is infinitely long and the force is
applied at the left end, the solution consists only of waves moving to the right.
y(x, t) = Aei(CfJt-k,x),
where A is a complex constant giving the amplitude and the phase with respect
to the driving force and k = ro/c = 21[/)...
Since there is no mass concentrated at x = 0, the driving force should
balance the transverse component of the tension:
F = -TsinO ~ -T(oYlox) x=O.
Substitution of J(t) = F eiCfJt and y(x, t) = Aei(CfJt-k,x) gives
FeiCfJt = jkTAeiCfJt
or
A = F/jkT,
so
-jF . ~(x t) = --eJ(CfJt-k,x) 'kT .
The velocity u = oy/ot becomes
u(x t) = Fro ei(CfJt-k,x) = Fc ei(CfJt-k,x)
'kT T .
(2.24)
(2.25)
(2.26)
We define the mechanical input impedance Zin as the ratio of force to velocity
at the driving point, so
(2.27)
Fig. 2.13. Forces at x = 0 on a string free to move in the y direction.

![Fig. 2.13](figures/fig-2-13.png)

<!-- page: book 48 / pdf 63 -->

In a string of infinite length (or a string terminated so that no reflections
occur), tin equals the characteristic impedance Zo, which is a real quantity;
the input impedance is purely resistive in an infinite string.
T
Zo = - = ~ = }lC. C
(2.28)
The behavior of a string of finite length is more complicated because ay/ax
at x = 0 depends upon the reflected wave as well.
ji(x, t) = Aej(wl-kx) + Bej(wl-kx). (2.29)
Assume that the string is fixed at x = L and driven at x = 0 as before.
Substitution of Eq. (2.29) into Eq. (2.24) gives
Fe jw1 = TUkA- jkB)e jW1.
The boundary condition at x = L gives
o = Ae-jkL + BejkL.
Solving Eqs. (2.30) and (2.31) together gives
and
from which
and
_ Fe jkL
A=----
2jkTcoskL'
_ Fe-jkL
B=----- - 2jkT cos kL'
_( ) _ !:..- sin k(L - x) jwl
y x, t - k k e, T cos L
_( ) _ jwF sin k(L - x) jwl U x, t - k k e. T cos L
The input impedance at x = 0 is
(2.30)
(2.31)
(2.32)
(2.33)
- -jkT Zin = J(t)jfi(x, t) = --cot kL = - jZo cot kL. (2.34) w
This impedance is purely reactive and varies from 0 (kL = n/2, 3n/2, etc.) to
±joo (kL = 0, n, etc.). These are the resonances and antiresonances of the
string, respectively.
2.12. Motion of the End Supports
In Section 2.6, we considered the string to be terminated by two rigid end
supports (y = 0 at x = 0 and x = L). We will now consider what happens
when one of the end supports is not completely rigid.

<!-- page: book 49 / pdf 64 -->

We can generally describe the termination by writing its complex impedance. If the imaginary part of the complex impedance is masslike, the
resonances of the string will be raised slightly above those given by Eq. (2.13);
ifit is springlike, on the other hand, the resonance frequencies will be lowered.
The real part of the complex impedance is indicative of the rate of energy
transfer from the spring to the support (the bridge and soundboard of a guitar,
for example).
Let us consider a string fixed at x = 0 and terminated at x = L by a support
that can be characterized by a mass m. The transverse force exerted on the
mass by the string is - T(oY;OX)x=L. By Newton's second law,
- T(OY/OX)L = m(02y;ot2)L. (2.35)
Applying the boundary condition at x = 0 to Eq. (2.11) gives
o = Aeirot + Reirot,
so A = - R, and the harmonic solution becomes
y(x, t) = A( - e-kx + ekx)eirot = A sin kxeirot.
Substituting Eq. (2.37) into Eq. (2.35) gives
- kTA cos kL eirot = - co2mA sin kL eirot,
and
co2m ky2m km m
cot kL = - = --- = -kL kT T p. M '
(2.36)
(2.37)
(2.38)
where M = p.L is the total mass of the string. The transcendental equation,
Eq. (2.38), can be solved graphically, as shown in Fig. 2.14, for two values of
m/M. As m» M, the roots approach the values k = mr for the string fixed at
x = L as well as at x = O. Note that the normal mode frequencies obtained
Fig. 2.14. Graphical solution of cot kL = (m/ M)kL.

![Fig. 2.14](figures/fig-2-14.png)

<!-- page: book 50 / pdf 65 -->

from Eq. (2.38) are slightly compressed from the harmonic relationship; the
frequency of the lowest mode is raised slightly more than the second.
2.13. Damping
Damping of vibrating strings can generally be attributed to three different loss
mechanisms: (1) air damping, (2) internal damping, and (3) transfer of energy
to other vibrating systems. The damping due to these mechanisms will vary
with frequency, and their contributions will be comparable in size in many
systems. (Fletcher, 1976, 1977).
2.13.1. Air Damping
A vibrating string is not a good sound radiator. The reason for this is that
the string acts as a dipole source, producing a compression in front and a
rarefaction behind as it moves; its radius is so small that these effectively cancel
each other. This does not mean, however, that the string has little interaction
with the air. Viscous flow of air around the moving string may be the major
cause of damping of its vibrations under some conditions.
The complex problem of viscous drag on a vibrating string was solved
long ago by Stokes, who showed that the force on the string has two components. One is an additional masslike load that lowers the mode frequencies
very slightly; the other produces exponential decay of amplitude.
Over a range of wire diameters and frequencies encountered in musical
instruments, the retarding force experienced by a cylinder of length Land
radius r moving with a velocity v and frequency j is
2 2(fi 1) Fr = 2n pa/vn L Ai + 2M2 ' (2.39)
where M = (rI2)J2njl'1a, Pa(~ 1.2 kgjm3) is the density of air, and '1a(~ 1.5 X
10- 5 m2/s) is the kinematic viscosity. For typical harpsichord strings, M is in
the range of 0.3 to 1.0.
Since Fr oc v, the rate of loss varies as v2, which is proportional to kinetic
energy. Thus, for oscillation at a single frequency, the amplitude should decay
exponentially with a decay time constant t.
p 2M2
71 = 27rp.i 2..r2M + l' (2.40)
The decay time is proportional to the wire density, but depends in a more
complicated way on wire radius and frequency. t 1 oc pr2 at low frequency and
tl oc prl.Jl at high frequency.

<!-- page: book 51 / pdf 66 -->

2.13.2. Internal Damping
String material has so far been characterized by its radius, its density, and its
Young's modulus, but more can be said than this. All real materials show an
elastic behavior in which, when a stress is applied, an instantaneous strain
occurs and then, over some characteristic time T, the strain increases slightly.
This second elongation may be moderately large or extremely small, and the
time T may be anything from less than a millisecond to many seconds. In
viscoelastic materials, the second elongation increases slowly but without
limit.
Such behavior can be represented by making the Young's modulus for the
material complex:
(2.41)
According to a relaxation formula attributable to Debye, E2 has a peak at
the relaxation frequency w = liT. Equation (2.41) can, however, be used in the
more general case where many relaxation times contribute, both E1 and E2
varying with frequency. This behavior is simple to understand, E1 being
contributed by normal elastic bond distortions and E2 by relaxation processes
such as dislocation motion or the movement of kinks in polymer chains.
Typically E21E1 may be less than 10-4 in hard crystals, rather larger in
metals, and perhaps as large as 10-1 in some polymer materials, though in
such cases it may also depend on temperature. One elastic constant is really
inadequate to describe even isotropic materials, but we shall neglect this added
complication here.
By substituting Eq. (2.41) into the equation of motion, the decay time for
this internal damping can be found to be
1 E1
T2 = --.
nf E2 (2.42)
Clearly, internal damping is a material property independent of string
radius, length, or tension. It is generally negligible for solid metal strings but
may become the prime damping mechanism for gut or nylon strings or, more
particularly, for strings of nylon overspun with metal. The decay time due to
this mechanism is clearly shortest at high frequencies if, as is often the case,
E1 is nearly independent offrequency.
2.13.3. Energy Loss Through the Supports
In considering energy transfer to a movable support (and through it to
other vibrating systems), it is easier to consider admittance than impedance.
Admittance (the reciprocal of impedance) is the ratio of velocity to force, and
its real part G is called conductance.
For a given string mode n, the velocity imparted to the support can be
written
(2.43)

<!-- page: book 52 / pdf 67 -->

" \ ,'2 \'3
In r "-
, E2 ~G
'I X
\ PI' ,
PI' "- ~
\
'>('T
\
"
In!1
Fig. 2.15. Schematic behavior of decay times '; caused by various mechanisms as
functions of the fundamental frequency 11 of the string, which is assumed to be varied
by changing only the string length. '1 is determined by air damping, '2 by internal
damping, and, 3 by loss to the support. Arrows indicate the directions in which the
curves would be shifted by an increase in the string radius r, the density tension T, and
the imaginary part of the Young's modulus E2 , and by the mechanical conductivity G
of the bridge (Fletcher, 1976).
where Fn is the vertical component of the force and (J( is a constant. An analysis
of the energy loss process again leads to an exponential energy decay with a
time constant given by (Fletcher, 1977)
(2.44)
When all three mechanisms contribute to damping, the decay time , is
obtained by adding reciprocals:
(2.45)
This relationship is shown schematically in Fig. 2.15 on the assumption
that G and E2 are independent of frequency. The curves show the various
contributions to the decay time as functions of frequency on the assumption
that we are dealing with a single string whose frequency is raised by reducing
its length. Also indicated are the directions in which the various curves would
move in response to increases in various string parameters. The curve for the
resultant decay time is a smoothed lower envelope to the individual decay time
curves.
In most musical instruments, the rate at which energy is transferred from
the string to the bridge and soundboard is quite small. For thin metal strings,
the decay time is determined mostly by air viscosity, and so the decay time for
the upper partials varies as 1/J]: For instruments with gut or nylon strings,
internal damping becomes dominant for most modes, and the decay time for

![Fig. 2.15](figures/fig-2-15.png)

<!-- page: book 53 / pdf 68 -->

the upper partials varies as l/f Such strings therefore have a much less
brilliant sound than do metal strings. If a finger tip is used to stop the string
or if the bridge is so light that end losses predominate, the decay time for the
upper partials varies more nearly as 1/f2.
2.14. Longitudinal Vibrations of a String or Thin Bar
Longitudinal waves in a string are much less common than transverse waves.
Nevertheless, they do occur, and they may give rise to standing waves or
longitudinal modes of vibration. Unlike transverse waves, their velocity (and
hence their frequency) does not change with tension (except for possible
changes in the physical properties of the string). Longitudinal waves in a thin
bar travel at the same velocity as do longitudinal waves in a string ofthe same
material.
When a bar is strained, elastic forces are produced. Consider a short
segment of length dx of a bar having a cross section area S, as shown in
Fig. 2.16. The plane at x moves a distance w to the right while the plane at
x + dx moves a distance w + dw. The stress is given by f/S and the strain
(change in length per unit of original length) by ow/ax. If E is Young's
modulus, Hooke's law can be written
f ow
S = E ax· (2.46)
Expanding f + df in a Taylor's series, and differentiating Eq. (2.46) gives
of 02W
df = f(x + dx) - f(x) = ax dx = SE ox2 dx. (2.47)
The mass segment under consideration is pS dx, and thus, the equation of
motion becomes
02W 02W
pS dx ot2 = SE ox2 dx,
_-
02W E 02W 02W __ -c2 _
ot2 - p ox2 - L ox2 .
(2.48)
This is a one-dimensional wave equation for waves with a velocity CL = JEiP.
w w+dw r--o r-----""\
f
1·1 I I ~ f+df
x x+dx
Fig. 2.16. Forces and strains in a short segment of a bar (or string).

![Fig. 2.16](figures/fig-2-16.png)

<!-- page: book 54 / pdf 69 -->

The general solution of Eq. (2.48) has the same form as the equation for
transverse waves in a string:
(2.49)
The normal modes of vibration depend upon the end conditions. If both ends
are fixed, or if both ends are free, the mode frequencies are given by
n = 1,2,3, ... , (2.50)
and for a bar fixed at one end and free at the other,
m = 1,3,5, .... (2.51)
If the bar (or string) is terminated by a movable support, the modal frequencies
are found by methods similar to that described in Section 2.12.
2.15. Bending Waves in a Bar
A bar or rod is capable of transverse vibrations in somewhat the same manner
as a string. The dependence of the frequency on tension is more complicated
than it is in a string, however. In fact, a bar vibrates quite nicely under zero
tension, the elastic forces within the bar supplying the necessary restoring force
in this case.
When a bar is bent, the outer part is stretched and the inner part is
compressed. Somewhere in between is a neutral axis whose length remains
unchanged, as shown in Fig. 2.17. A filament located at a distance z below the
neutral axis is compressed by an amount d¢J. The strain is z d¢Jjdx, and the
amount of force required to produce the strain is
(2.52)
where dS is the cross sectional area of the filament and E is Young's modulus.
• dx .. F(x + dx)
M(x)L, , x 0-A-f. + (~ -1-"
F(x) 'Je)
(a) (b)
Fig. 2.17. (a) Bending strains in a bar. (b) Bending moments and shear forces in a bar.

![Fig. 2.17](figures/fig-2-17.png)

<!-- page: book 55 / pdf 70 -->

~
~ K=a/2
Fig. 2.1S. Radii of gyration for some simple shapes.
The moment of this force about the center line is dM = [E dS z(df/J/dx)]z,
and so the total moment to compress all the filaments is
M = f dM = E ~~ f Z2 dS. (2.53)
It is customary to define a constant K called the radius of gyration of the cross
section such that
(2.54)
where S = f dS is the total cross section. The radius of gyration for a few
familiar shapes is shown in Fig. 2.18. The bending moment is thus
M = Edf/J SK2 ~ -ESK2 o2y dx - ox2' (2.55)
( 02y) since df/J ~ - ox2 dx for small df/J.
The bending moment is not the same for every part of the bar. In order to
keep the bar in equilibrium, there must be a shearing force F with a moment
F dx, as shown in Fig. 2.17(b).
F dx = (M + dM) - M = dM,
and
oM 203y
F = a; = -ESK ox3'
But the shearing force F is not constant, either; the net force dF = (oF/ox)dx
produces an acceleration perpendicular to the axis of the bar. The equation

![Fig. 2.18](figures/fig-2-18.png)

<!-- page: book 56 / pdf 71 -->

of motion is
(OF) 02y
ax dx = (pS dx) ot2
04y 02y
- ESK2 ox4 = pS 7ft2 (2.56)
02y EK2 04y
ot2 -p ox4 •
This is a fourth-order differential equation. It is not possible to construct
a general solution from transverse waves traveling with velocity v, as in
the longitudinal case. The velocity of transverse waves is, in fact, quite
dependent on frequency; that is, the bar has dispersion.
We write the complex displacement as ji = Y(x)eiwt;
02- o4y- d4y. 2 _ EK2 d4y ~ = _w2Veiwt d - Jwt y ot2 ~I an ox4 - dx4e , so -w = -p dx4
or
where
v2 = wK.jEjP = wKcL •
Note that the wave velocity v(f) is proportional to fo.
We now write Y(x) = Ae YX and substitute
or
w2 2 _ + Y - -2' v
w
Y= ±-
v
or
w
±j-.
v
(2.57)
The complete solution is a sum of four terms, each corresponding to one of
the roots of Eq. (2.57):
ji(x, t) = eiwt(Aewx/v + Be-wx/v + Ceiwx/v + De-iwx/V ). (2.58)
Since e±x = cosh x ± sinh x and e±ix = cos x ± jsinx, another way of
writing Eq. (2.58) is
y = cos(wt + r/J) [ A cosh- + Bsmh- + Ccos- + Dsm- , (2.59) wx . wx wx . wXJ
v v v v
where A, B, C, and D are now real constants (Kinsler et at, 1982).

<!-- page: book 57 / pdf 72 -->

Since the equation of motion is a fourth-order equation, we have four
arbitrary constants. We thus need four boundary conditions (two at each end)
to determine them.
2.16. Bars with Fixed and Free Ends
We will consider three different end conditions for a bar: free, supported
(hinged), and clamped. For each of these, we can write a pair of boundary
conditions. At a free end, there is no torque and no shearing force, so the
second and third derivatives are both zero, as given in Fig. 2.19. At a simply
supported (or hinged) end, there is no displacement and no torque, so y and
its second derivative are zero. At a clamped end, y and its first derivative are
zero.
1. Example I: A bar oflength L free at both ends. The boundary conditions
at x = 0 become
(J2y (W)2 (Jx2 = 0 = cos(wt + r/J) -;- (A - C),
and
(J3 y (W)3 (Jx3 = 0 = cos(wt + r/J) -;- (B - D),
from which A = C and B = D, so the general solution [Eq. (2.59)J becomes
[ ( wx wx) (. wx . wx)] y(x, t) = cos(wt + r/J) A cosh ---;- + cos ---;- + B smh ---;- + sm---;- .
(2.60)
At x = L, the boundary conditions become
(J2y (W)2 [( wL WL) (Jx2 = 0 = cos(wt + r/J) -;- A cosh ---;- - cos---;-
( . hwL . WL)] + B sm ---;- - sm ---;- ,
Free end
Supported end
Clamped end y = 0, oy/ox = °
Fig. 2.19. Three different end conditions for a bar.

![Fig. 2.19](figures/fig-2-19.png)

<!-- page: book 58 / pdf 73 -->

03y (W)3 [( wL WL) OX3 = 0 = COS(wt + <b) -; A sinh ~ + sin--;;-
+ ( wL WL)] B cosh --;;- - cos --;;- .
These equations can have a common solution only for certain values of w.
Setting the expressions in brackets equal to zero, and dividing the first by the
second gives
cosh wL/v - cos wL/v sinh wL/v - sin wL/v
sinh wL/v + sin wL/v cosh wL/v + sin wL/v .
Cross multiply and note that sin2 x + cos2 X = cosh2 X - sinh2 x = 1:
cosh2 wL/v - 2 cosh wL/v cos wL/v + cos2 wL/v = sinh2 wL/v - sin2 wL/v,
wL wL 2 - 2cosh-cos- = 0,
v v
or
wL 1 cosh- = ----cV coswL/v (2.61)
This equation could be solved by graphing the two functions, but this is
not very practical since the hyperbolic cosine increases exponentially. An
alternative is to make use of the indentities:
and
so that Eq. (2.61) becomes
x tan-= 2
1 - cosx
1 + cos x
cosh x - 1
cosh x + 1 '
wL wL
tanTv = ±tanh 2v-. (2.62)
A graph of these two functions is shown in Fig. 2.20. The intersections of
these curves give roots wL/2v = n/4 (3.011, 5, ... ). But v2 = wKJE[P, so
w2 = (v2n2/4L2)(3.0112, 52, 72, .... ), and the allowed frequencies are given by
nKfE 222 2 In = 8L2 \1';[3.011 ,5 ,7 , ... , (2n + 1) ]. (2.63)
The frequencies and nodal positions for the first four bending vibrational
modes of a bar with free ends are given in Table 2.1. Note that the frequencies
are not harmonically related as they were for longitudinal modes.

<!-- page: book 59 / pdf 74 -->

2.0
o
\ I I
I \ / \ I¥- tan wL/2v \ \ \
\ / \ \ \1/ JI. tanh wL/2v \
\ /
/
~ // , / ,
V , / , , cotwL/2v , ',,6 ",/ , jI " ,
I~ , /'
cot wL/2v----> , I , , / , -tanhwL/2v
I---- , j/ " JI
1.0
-1.0
tmt"~/
,
,
\
\
\
\
-2.0
o n/4 n/2 3n/4
wL/2v
n 5n/4 3n/2
Fig. 2.20. Curves showing tangent, cotangent, and hyperbolic tangent functions (from
Kinsler et aI., "Fundamentals of Acoustics," 3rd ed., copyright © 1982, John Wiley &
Sons, Inc. Reprinted by permission).
2. Example II: A bar of length of L clamped at x = 0 and free at x = L. The
boundary conditions at x = 0 now lead to the result that A + C = 0 = B + D.
The transcendental equation, which gives the allowed values of frequency, is
now [see equation 3.55 in Kinsler et al. (1982)]
wL wL
cot-2 = +tanh-.
v - 2v
Again, we obtain the frequencies by using Fig. 2.20:
nK {E 2 2 2 2 fn = 8L2 y-,;-[1.194 ,2.988 ,5 , ... , (2n - 1) ]. (2.64)
These frequencies are in the ratios f2 = 6.267 fl' f3 = 17.55fl, f4 = 35.39 fl'
Table 2.1. Characteristics of transverse vibrations in a bar
with free ends.
Frequency
(Hz)
I, = 3.5607K/L2 jE/p
2.7561,
5.4041,
8.9331,
Wavelength
(m)
1.330L
0.800L
0.572L
0.445L
Nodal positions
(m from end of l-m bar)
0.224,0.776
0.132,0.500,0.868
0.094, 0.356, 0.644, 0.906
0.073,0.277,0.500,0.723,0.927

![Fig. 2.20](figures/fig-2-20.png)

<!-- page: book 60 / pdf 75 -->

V<::-------~::>_:::)
(~)
1.133 -----------
~~ 3.125 ~ 1.116 <_-.:-.:-~:::=~ 2.00
-----' ~-~ ------, ~------ _ ---- ---- --- 6.125 -_ .. --.---- - ---- 3.125 --- --- ---- 4.50 "------ "------ --------- "v\ '------ '------
~:=~~:=:.".>0 10 125 ~-------:.>--- --<.') ~,-----~<> V:-_--~:=:~ . =-------~ 6.125 «=:~ 8.00
(a) (b) (c)
Fig. 2.21. Bending vibrations of (a) a bar with two free ends, (b) a bar with one clamped
end and one free end, and (c) a bar with two supported (hinged) ends. The numbers are
relative frequencies; to obtain actual frequencies, multiply by (nK/L2 )JEiP.
etc. The lowest frequency has the frequency i1 = O.5598K/ L 2 JEiP, which is
only about i of the lowest frequency of the same bar with two free ends.
3. Example III: A bar oflength L with simple supports (hinges) at the ends.
The frequencies are given by
in = ~:~ ~m2 m = 1,2,3, .... (2.65)
These frequencies are considerably lower than those given by Eq. (2.64), since
the bending wavelengths are longer than the corresponding modes of the free
bar, as shown in Fig. 2.21.
2.17. Vibrations of Thick Bars:
Rotary Inertia and Shear Deformation
Thus far, we have considered transverse motion of the bar due to the bending
moment only. Such a simplified model is often called the Euler-Bernoulli
beam. It is essentially correct for a long, thin bar or rod. The Timoshenko
beam, a model that considers rotary inertia and shear stress, is prefered in
considering thick bars.
As a beam bends, the various elements rotate through some small angle.
The rotary inertia is thus equivalent to an increase in mass and results in a
:;~ight lowering of vibrational frequencies, especially the higher ones.
Shear forces, which we considered in deriving the equation of motion
[Eq. (2.56)], tend to deform the bar; in particular they cause rectangular
elements to become parallelograms and thus decrease the transverse deflection
slightly. Therefore, the frequencies of the higher modes are decreased slightly
in a thick bar as compared with a thin one.

![Fig. 2.21](figures/fig-2-21.png)

<!-- page: book 61 / pdf 76 -->

2.18. Vibrations of a Stiff String
In real strings, the restoring force is partly due to the applied tension and
partly due to the stiffness ofthe string (although the former usually dominates).
Thus, the equation of motion of a flexible string [Eq. (2.4)] can be modified
by adding a term appropriate to bending stiffness:
82y _ 82y 284 y
Jl. 8t2 - T 8x2 - ESK 8x4 • (2.66)
In this equation, Jl. is mass per unit length, T is tension, E is Young's modulus,
S is the cross-sectional areas and K is the radius of gyration, as before.
Solving this equation is difficult, but if the stiffness of the string is small, the
mode frequencies can be written (Morse, 1948) as
2 2 o 2 nn 2 in = nil [1 + /3 + /3 + -8-/3 ], (2.67)
where N is the fundamental frequency ofthe same string without stiffness and
/3 = (2K/L)JES/T. For a string with a circular cross section, K is half the
radius a, so /3 = (a2/L)JnE/T. The second two terms in Eq. (2.67) raise the
frequency of all the modes, but the fourth term depends upon n2 and thus
stretches the intervals between the higher modes.
String stiffness is of considerable importance in the tuning of piano strings.
To minimize beating between the upper strings and the inharmonic overtones
of the lower strings, octaves are stretched to ratios that are greater than 2 : 1.
In a 108-cm (42-inch) upright piano, for example, the fourth harmonic of C4
(middle C) is about 4 cents (0.2%) sharp, but this increases to about 18 cents
(1.1%) for Cs (Kent, 1982). In a large grand piano with long strings, inharmonicity is considerably less, but in small spinets it is substantially greater.
The stiffness of a violin string is of considerable importance when it is
excited by bowing. In our discussion of Helmholtz-type motion in Section
2.10, we envisioned a very sharp bend propagating back and forth on an ideal
string with great flexibility. On a real string, however, the bend is rounded
appreciably by the stiffness of the string (and to a lesser extent by damping of
high-frequency components). The rounded Helmholtz bend is sharpened each
time it passes the bow, however, and so the resultant motion represents
an equilibrium between the rounding and sharpening process. Two effects
that depend upon rounding of the Helmholtz corner are noise due to small
variations in period (jitter) and the note flattening with increased bow pressure
(Cremer, 1981; McIntyre and Woodhouse, 1982).
2.19. Dispersion in Stiff and Loaded Strings: Cutoff Frequency
Waves on an ideal string travel without dispersion; that is, the wave velocity
is independent of frequency. Thus, a pulse does not change its shape as it
propagates back and forth on an ideal, lossless string. Two sources of dispersion
in real strings are stiffness and mass loading. In addition, loss mechanisms in
strings are frequency dependent.

<!-- page: book 62 / pdf 77 -->

w w
I£....----..... k "------..k
(a) (b) (c)
Fig. 2.22. Graphs of w versus k for (a) an ideal string, (b) a stiff string, and (c) a string
loaded with masses spaced a distance a apart.
In an ideal string, wand k are related by the simple expression w = ck, so
the wave velocity equals the slope ofthe line obtained by plotting w versus k,
as in Fig. 2.22(a). In order to draw a graph of w versus k for a stiff string, we
write Eq. (2.67) as
Wn = 2n 2: A (1+ P + p2 + :~: ~ n2)
= k A (1+ p + p2 + ~:s k2)
= k A (1+ p + p2 + IXk2). (2.68)
The graph of Eq. (2.68) is shown in Fig. 2.22(b). When the graph of w versus
k is a curved line, we observe two different wave velocities: a phase velocity viP
and a group velocity vg • These are given by
viP = w/k and Vg = dw/dk. (2.69)
The phase velocity is the velocity of a wave crest or a given phase angle,
whereas the group velocity is the velocity of the wave envelope of a given
amplitude of the wave packet.
For a string loaded with equally spaced masses, dispersion of a different
type is observed. The dispersion relationship can be written (see p. 76 in
Crawford, 1965) as
w(k) = 2 {T sin ka, ..;;;;;; (2.70)
where a is the spacing between beads of mass m. The maximum value of w
is 2.jTlma, which occurs when k = 'trIa. The allowed values of k between
o and 'trIa equal the number of normal modes of the system, which is also
equal to the number of equally spaced masses.
The maximum value of w divided by 2n is called the cutoff frequency !c:
!c = ~ {T. (2.71)
n ..;;;;;;
It represents the highest frequency of wave disturbance that can propagate on
the loaded string. Note that when k = n/a, the group velocity Vg = dw/dk = O.

![Fig. 2.22](figures/fig-2-22.png)

<!-- page: book 63 / pdf 78 -->

2.20. Torsional Vibrations of a Bar
Torsional waves are a third type of wave motion possible in a bar or rod.
The equation of motion for torsional waves is derived by equating the net
torque acting on an element of the bar to the product of moment of inertia
and angular acceleration. Young's modulus is replaced by the shear modulus.
The resulting wave equation is quite similar to the equation for longitudinal
waves.
Torsional waves in a bar, like compressional waves (but unlike bending
waves), are nondispersive; that is, they have a wave velocity that is independent
of frequency
(2.72)
where KT is the torsional stiffness factor that relates a twist to the shearing
strain produced, pI is the polar moment of inertia per unit length, p is density,
and G is the shear modulus. For a circular rod, KT ~ I, so the velocity is .JGiP; for square and rectangular bars, it is slightly less, as shown in Fig. 2.23.
In many materials the shear modulus G is related to the Young's modulus
E and Poisson's ratio v by the equation
G= E
2(1 + v) (2.73)
In aluminum, for example, v = 0.33, so G = 0.376E, and the ratio of torsional
to longitudinal wave velocity in a circular aluminum rod is 0.61.
The torsional modes of vibration of a bar with free ends have frequencies
that equal the torsional wave velocity times n/2L in direct analogy to the
longitudinal modes. (If one end of the bar is clamped,. the frequencies become
m/4L (m = 1,3,5, ... ).
Bowing a violin string excites torsional waves as well as transverse waves.
For a steel E string tuned to 660 Hz, the torsional wave speed VT is about
7.5 times the transverse wave speed c, but for a gut E string, VT/C ~ 2
(Schelleng, 1973). Gillan and Elliott (1989) found values of VT/C from 2.6 to 7.6
in violin strings and 5.7 for a steel cello string. Furthermore, they found
damping factors from 1% to 7.7%, which suggests that torsional damping is
dominated by internal damping in the string rather than reflection losses at
the bridge and nut. Torsional waves change the effective compliance of the
string and affect the mechanics of the bow/string interaction in other ways
as well (Cremer, 1981).
h~ ~ ~6h
CT = (2h/w)JG/P
Fig. 2.23. Torsional wave velocities for bars with different cross sections.

![Fig. 2.23](figures/fig-2-23.png)

<!-- page: book 64 / pdf 79 -->

References
Crawford, F.s., Jr. (1965). "Waves," Chapter 2. McGraw-Hill, New York.
Cremer, L. (1981). "Physik der Geige." Hirtzel Verlag, Stuttgart. English translation by
J.S. Allen, MIT Press, Cambridge, Massachusetts, 1984.
Fletcher, N.H. (1976). Plucked strings-a review. Catgut Acoust. Soc. Newsletter,
No. 26,13-17.
Fletcher, N.H. (1977). Analysis of the design and performance of harpsichords. Acustica
37, 139-147.
Gillan, F.S., and Elliott, S.J. (1989). Measurement of the torsional modes of vibration
of strings on instruments of the violin family. J. Sound Vib. 130, 347-351.
Hall, D.E. (1986). Piano string excitation in the case of small ham~er mass.
J. Acoust. Soc. Am. 79,141-147.
Hall, D.E. (1987a). Piano string excitation II: General solution for a hard narrow
hammer. J. Acoust. Soc. Am. 81, 535-546.
Hall, D.E. (1987b). Piano string excitation III: General solution for a soft narrow
hammer. J. Acoust. Soc. Am. 81, 547-555.
Helmholtz, H.L.F. (1877). "On the Sensations of Tone," 4th ed., trans. A.J. Ellis
(Dover, New York, 1954).
Kent, E.L. (1982). Influence of irregular patterns in the inharmonicity of piano-tone
partials upon piano tuning practice. Das Musikinstrument 31, 1008-1013.
Kinsler, L.E., Frey, A.R., Coppens, A.B., and Sanders, J.V. (1982). "Fundamentals of
Acoustics," 3rd ed., Chapters 2 and 3. New York.
Kondo, M., and Kubota, H. (1983). A new identification expression of Helmholtz
waves. SMAC 83. (A. Askenfelt, S. Felicetti, E. Jansson, and J. Sundberg, eds.),
pp. 245-261. Royal Swedish Acad. Music, Stockholm.
Krigar-Menzel, O. and Raps, A. (1981), Aus der Sitzungberichten, Ann. Phys. Chem.
44,613-641.
Lawergren B. (1980). On the motion of bowed violin strings. Acustica 44,194-206.
McIntyre, M.E., Schumacher, R.T., and Woodhouse, J. (1981). Aperiodicity of bowed
string motion. Acustica 49,13-32.
McIntyre, M.E., and Woodhouse, J. (1982). The acoustics of stringed musical
instruments. Interdisc. Sci. Rev. 3, 157-173. Reprinted in "Musical Acoustics:
Selected Reprints" (T.D. Rossing, ed.), Am. Assn. Physics Teach., College Park,
Maryland, 1988.
Morse, P.M. (1948). "Vibration and Sound," 2nd ed., Chapters 3 and 4. McGraw-Hill,
New York. Reprinted by Acoust. Soc. Am., Woodbury, New York, 1982.
Raman, e.V. (1918). On the mechanical theory of the vibrations of bowed strings and
of musical instruments of the violin family, with experimental verification of
the results: Part I. Indian Assoc. Cultivation Sci. Bull. 15, 1-158. Excerpted
in "Musical Acoustics, Part I" (e.M. Hutchins, ed.) Dowden, Hutchinson, and
Ross, Stroudsburg, Pennsylvania, 1975.
Rossing, T.D. (1982). "The Science of Sound," Chapters 10 and 13. Addison-Wesley,
Reading, Massachusetts.
Schelleng, J.e. (1973). The bowed string and the player. J. Acoust. Soc. Am. 53, 26-41.
Schelleng, le. (1974). The physics ofthe bowed string. Scientific Am. 235(1), 87-95.
Weinreich, G. (1979). The coupled motions of piano strings. Scientific Am. 240(1),
118-27.
