---
chapter: 1
title: "Free and Forced Vibrations of Simple Systems"
book_pages: 3-32
pdf_pages: 18-47
stage: 1-ocr
note: Raw OCR text layer. Prose is reliable; equations and symbols are not.
---

# Chapter 1. Free and Forced Vibrations of Simple Systems

<!-- page: book 3 / pdf 18 -->

CHAPTER 1
Free and Forced Vibrations
of Simple Systems
Mechanical, acoustical, or electrical vibrations are the sources of sound in
musical instruments. Some familiar examples are the vibrations of strings
(violin, guitar, piano, etc), bars or rods (xylophone, glockenspiel, chimes,
clarinet reed), membranes (drums, banjo), plates or shells (cymbal, gong,
bell), air in a tube (organ pipe, brass and woodwind instruments, marimba
resonator), and air in an enclosed container (drum, violin, ~r guitar body).
In most instruments, sound production depends upon the collective behavior of several vibrators, which may be weakly or strongly coupled together.
This coupling, along with nonlinear feedback, may cause the instrument as a
whole to behave as a complex vibrating system, even though the individual
elements are relatively simple vibrators.
In the first seven chapters, we will discuss the physics of mechanical and
acoustical oscillators, the way in which they may be coupled together, and the
way in which they radiate sound. Since we are not discussing electronic
musical instruments, we will not deal with electrical oscillators except as they
help us, by analogy, to understand mechanical and acoustical oscillators.
Many objects are capable of vibrating or oscillating. Mechanical vibrations
require that the object possess two basic properties: a stiffness or springlike
quality to provide a restoring force when displaced and inertia, which cause~
the resulting motion to overshoot the equilibrium position. From an energy
standpoint, oscillators have a means for storing potential energy (spring), a
means for storing kinetic energy (mass), and a means by which energy is
gradually lost (damper). Vibratory motion involves the alternating transfer of
energy between its kinetic and potential forms.
The inertial mass may be either concentrated in one location or distributed
throughout the vibrating object. If it is distributed, it is usually the mass per
unit length, area, or volume that is important. Vibrations in distributed mass
systems may be viewed as standing waves.
The restoring forces depend upon the elasticity or the compressibility of
some material. Most vibrating bodies obey Hooke's law; that is, the restoring
force is proportional to the displacement from equilibrium, at least for small
displacement.

<!-- page: book 4 / pdf 19 -->

1.1. Simple Harmonic Motion in One Dimension
The simplest kind of periodic motion is that experienced by a point mass
moving along a straight line with an acceleration directed toward a fixed
point and proportional to the distance from that point. This is called simple
harmonic motion, and it can be described by a sinusoidal function of time
t: x(t) = A sin 2nft, where the amplitude A describes the maximum extent of
the motion, and the frequency f tells us how often it repeats.
The period of the motion is given by
1 T=y.
That is, each T seconds the motion repeats itself.
(1.1)
A simple example of a system that vibrates with simple harmonic motion
is the mass-spring system shown in Fig. 1.1. We assume that the amount of
stretch x is proportional to the restoring force F (which is true in most springs
if they are not stretched too far), and that the mass slides freely without loss
of energy. The equation of motion is easily obtained by combining Hooke's
law, F = - Kx, with Newton's second law, F = ma = mx. Thus,
mx = -Kx
and
mx + Kx = 0,
where
The constant K is called the spring constant or stiffness of the spring
(expressed in newtons per meter). We define a constant Wo = JK/m, so that
the equation of motion becomes
x + w6x = 0.
This well-known equation has these solutions:
x = A cos(wot + cfJ)
x
Fig. 1.1. Simple mass-spring vibrating system.
(1.2)
(1.3)

![Fig. 1.1](figures/fig-1-01.png)

<!-- page: book 5 / pdf 20 -->

t=O
A
I
Xo
1.1. Simple Harmonic Motion in One Dimension 5
a . ...
./
. -" ./ .
o k-.....!..-~.;------'------7<"=---~---~---~ wot + rP ./ 1C 1C,
v
' . , .
Fig. 1.2. Relative phase of displacement x, velocity v, and acceleration a of a simple
vibrator.
or
x = Bcoswot + Csinwot, (1.4)
from which we recognize Wo as the natural angular frequency of the system.
The natural frequency 10 of our simple oscillator is given by 10 =
(1/2n)JK/M, and the amplitude by JB2 + C2 or byA; tP is the initial phase
of the motion. Differentiation of the displacement x with respect to time gives
corresponding expressions for the velocity v and acceleration a:
(1.5)
and
a = x = -w~ A cos(wot + cf». (1.6)
The displacement, velocity, and acceleration are shown in Fig. 1.2. Note that
the velocity v leads the displacement by n/2 radians (90°), and the acceleration
leads (or lags) by n radians (180°).
Solutions to second-order differential equations have two arbitrary constants. In Eq. (1.3) they are A and tP; in Eq. (1.4) they are Band C. Another
alternative is to describe the motion in terms of constants Xo and Vo,
the displacement and velocity when t = O. Setting t = 0 in Eq. (1.3) gives
Xo = A cos tP, and setting t = 0 in Eq. (1.5) gives vo = - woA sin tP. From
these we can obtain expressions for A and tP in terms of Xo [,nd vo:
A= 2 (VO)2 Xo + Wo '
and (1.7)
Alternatively, we could have set t = 0 in Eq. (1.4) and its derivative to obtain
B = Xo and C = vo/wo from which
Vo . x = xocoswot + -SlDwot.
Wo
(1.8)

![Fig. 1.2](figures/fig-1-02.png)

<!-- page: book 6 / pdf 21 -->

1.2. Complex Amplitudes
Another approach to solving linear differential equations is to use exponential
functions and complex variables. In this description of the motion, the amplitude and the phase of an oscillating quantity, such as displacement or velocity,
are expressed by a complex number; the differential equation of motion is
transformed into a linear algebraic equation. The advantages of this formulation will become more apparent when we consider driven oscillators.
This alternate approach is based on the mathematical identity e ±iroot =
coswot ±jsinwot, where j =.j=1. In these terms, cos wot = Re(e±iroot),
where Re stands for the "real part of." Equation (1.3) can be written
x = A cos(wot + </J) = Re[Aei(root+tPl] = Re(AeitPeiwot)
= Re(Aeiroot). (1.9)
The quantity A = AeitP is called the complex amplitude of the motion and
represents the complex displacement at t = O. The complex displacement x is
written
The complex velocity iJ and acceleration i1 become
iJ = jWoAeiroot = jwox,
and
(1.10)
(1.11)
(1.12)
Each of these complex quantities can be thought of as a rotating vector or
phasor rotating in the complex plane with angular velocity wo, as shown in
Fig. 1.3. The real time dependence of each quantity can be obtained from the
projection on the real axis of the corresponding complex quantities as they
rotate with angular velocity Woo
Fig. 1.3. Phasor representation of the complex displacement, velocity, and acceleration
of a linear oscillator.

![Fig. 1.3](figures/fig-1-03.png)

<!-- page: book 7 / pdf 22 -->

1.3. Superposition of Two Harmonic Motions in One Dimension
Frequently, the motion of a vibrating system can be described by a linear
combination of the vibrations induced by two or more separate harmonic
excitations. Provided we are dealing with a linear system, the displacement at
any time is the sum of the individual displacements resulting from each of the
harmonic excitations. This important principle is known as the principle of
linear superposition. A linear system is one in which the presence of one
vibration does not alter the response of the system to other vibrations, or one
in which doubling the excitation doubles the response.
1.3.1. Two Harmonic Motions Having the Same Frequency
One case of interest is the superposition of two harmonic motions having the
same frequency. If the two individual displacements are
Xl = Al ej(wt+,pl)
and
their linear superposition results in a motion given by
Xl + X2 = (A l e j,pl + A2ej,p2)ejwt = Aej(wt+,p). (1.13)
The phasor representation of this motion is shown in Fig. 1.4.
Expressions for A and rP can easily be obtained by adding the phasors
A l ejW,pl and A2ejW,p2 to obtain
A = J(A I cos rPI + A2 cos rP2f + (A I sin rPI + A2 sin rP2)2, (1.14)
and
(1.15)
-~
Fig. 1.4. Phasor representation of two simple harmonic motions having the same
frequency.

![Fig. 1.4](figures/fig-1-04.png)

<!-- page: book 8 / pdf 23 -->

What we have really done, of course, is to add the real and imaginary parts
of Xl and x2 to obtain the resulting complex displacement x. The real displacement is
x = Re(x) = A cos(wt + rP). (1.16)
The linear combination of two simple harmonic vibrations with the same
frequency leads to another simple harmonic vibration at this same frequency.
1.3.2. More Than Two Harmonic Motions Having the Same Frequency
The addition of more than two phasors is accomplished by drawing them in a
chain, head to tail, to obtain a single phasor that rotates with angular velocity
w. This phasor has an amplitude given by
A = J(I An cos rPn)2 + (I An sin rPn)2,
and a phase angle rP obtained from
,/, I An sin rPn tan,!, = =-----"----'-"-
IAncosrPn
(1.17)
(1.18)
The real displacement is the projection of the resultant phasor on the real axis,
and this is equal to the sum of the real parts of all the component phasors:
x = A cos(wt + ¢) = ~ An cos(wt + ¢n.) (1.19)
1.3.3. Two Harmonic Motions with Different Frequencies: Beats
If two simple harmonic motions with frequencies 11 and 12 are combined, the
resultant expression is
(1.20)
where A, w, and rP express the amplitude, the angular frequency, and the phase
of each simple harmonic vibration.
The resulting motion is not simple harmonic, so it cannot be represented
by a single phasor or expressed by a simple sine or cosine function. If the ratio
of W2 to W1 (or W1 to w2) is a rational number, the motion is periodic with
an angular frequency given by the largest common divisor of W2 and w1 •
Otherwise, the motion is a nonperiodic oscillation that never repeats itself.
The linear superposition of two simple harmonic vibrations with nearly the
same frequency leads to periodic amplitude variations or beats. If the angular
frequency W2 is written as
W2 = W1 + L\w,
the resulting displacement becomes
X = A 1e i(w,t+!,6,) + A2 e i(w,t+4wt+!,62)
= [A1 e i !,6, + A2 e i(!,62+4wt)]e iw,t.
(1.21)
(1.22)

<!-- page: book 9 / pdf 24 -->

We can express this in terms of a time-dependent amplitude A(t) and a
time-dependent phase ,p(t):
x = A(t)ei(w1t+,p(t)), (1.23)
where
and
"'( ) A 1 sin,p1 + A2 sin(,p2 + L\cot) ~pt= . A1 COS,p1 + A2 COS(,p2 + L\cot) (1.25)
The resulting vibration could be regarded as approximately simple harmonic motion with angular frequency COl and with both amplitude and phase
varying slowly at frequency L\co/2n. The amplitude varies between the limits
A1 + A2 and IA1 - A21.
In the special case where the amplitudes A1 and A2 are equal and ,p1 and
,p2 = 0, the amplitude equation [Eq. (1.24)] becomes
A(t) = A1J2 + 2cosL\co1t (1.26)
and the phase equation [Eq. (1.25)] becomes
"'( ) sin L\C01 t tan p t = -,-----:=--
1 + cos L\co1 t (1.27)
Thus, the amplitude varies between 2A1 and 0, and the beating becomes very
pronounced.
The displacement waveform (the real part of x) is illustrated in Fig. 1.5. This
waveform resembles the waveform obtained by modulating the amplitude of
the vibration at a frequency L\co/2n, but they are not the same. Amplitude
modulation results from nonlinear behavior in a system, which generates
spectral components having frequencies COl and COl ± L\co. The spectrum of
the waveform in Fig. 1.5. has spectral components COl and COl + L\co only.
Audible beats are heard whenever two sounds of nearly the same frequency
reach the ear. The perception of combination tones and beats is discussed in
Chapter 8 of Rossing (1982) and other introductory texts on musical acoustics.
Fig. 1.5. Waveform resulting from linear superposition of simple harmonic motions
with angular frequencies WI and W 2 •

![Fig. 1.5](figures/fig-1-05.png)

<!-- page: book 10 / pdf 25 -->

1.4. Energy
The potential energy Ep of our mass-spring system is equal to the work done
in stretching or compressing the spring:
jx jx 1
Ep = - J 0 F dx = J 0 Kx dx = 2. Kx 2• (1.28)
Using the expression for x in Eq. (1.3) gives
Ep = !KA2 cos 2 (wot + rjJ). (1.29)
The kinetic energy is Ek = tmv2 , and using the expression for v in Eq. (1.5)
gIves
Ek = tmw~A2 sin2 (wot + rjJ) = tKA2 sin2 (wot + rjJ). (1.30)
The total energy E is then
(1.31)
where V is the maximum velocity. The total energy in our loss-free system is
constant and is equal either to the maximum potential energy (at maximum
displacement) or the maximum kinetic energy (at the midpoint).
1.5. Damped Oscillations
There are many different mechanisms that can contribute to the damping of
an oscillating system. Sliding friction is one example, and viscous drag in a
fluid is another. In the latter case, the drag force Fr is proportional to the
velocity:
where R is the mechanical resistance. The drag force is added to the equation
of motion:
mx + Rx + Kx = 0
or
x + 2ed + w~x = 0,
where rx = RI2m and w~ = Kim.
(1.32)
We assume a complex solution x = Ae yt and substitute into Eq. (1.32) to
obtain
(y2 + 2rxy + w~)Aeyt = O. (1.33)
This requires that y2 + 2rxy + w~ = 0 or that
y = -rx ± Jrx2 - w~ = -rx ±jJw~ - rx2 = -rx ±jwd , (1.34)
where Wd = J w~ - rx 2 is the natural angular frequency of the damped oscillator (which is less than that of the same oscillator without damping). The

<!-- page: book 11 / pdf 26 -->

cc=o --
cc/wo = 0.1 - - -
cc/wo = 0.5 - - - - -
cc/wo = 1.0 ..... .
1.5. Damped Oscillations 11
Fig. 1.6. Displacement of a harmonic oscillator with Vo = 0 for different values of
damping. The relaxation time is given by l/rx. Critical damping occurs when rx = Woo
general solution is a sum of terms constructed by using each of the two values
ofy:
(1.35)
The real part of this solution, which gives the time history of the displacement, can be written in several different ways as in the loss-free case. The
expressions that correspond to Eqs. (1.3) and (1.4) are
(1.36)
and
(1.37)
Setting t = 0 in Eq. (1.37) and its derivatives gives the displacement in terms
of the initial displacement Xo and initial velocity Vo:
(1.38)
Figure 1.6 shows a few cycles ofthe displacement for different values of rx when
Vo = O.
The amplitude of the damped oscillator is given by xoe-lXt, and its motion
is not strictly periodic. Nevertheless, the time between zero crossings in the
same direction remains constant and equal to 'T.J = 11fd = 2nlwd, which is
defined as the period of the oscillation. The time interval between successive
maxima is also 'T.J, but the maxima and minima are not exactly halfway
between the zeros.
One measure of the damping is the time required for the amplitude to
decrease to lie of its initial value Xo' This time, r, is called by various names,
such as decay time, lifetime, relaxation time, and characteristic time; it is given
by
1 2m
r=-=-.
IX R (1.39)
When IX ~ wo, the system is no longer oscillatory. When the mass is

![Fig. 1.6](figures/fig-1-06.png)

<!-- page: book 12 / pdf 27 -->

displaced, it returns asymptotically to its rest position. For 0( = wo, the system
is critically damped, and the displacement is
(1.40)
For 0( > wo, the system is overdamped and returns to its rest position even
more slowly.
It is quite obvious that the energy of a damped oscillator decreases with
time. The rate of energy loss can be found by taking the time derivative of the
total energy:
dldt(Ep + Ed = dldt[!Kx 2 + !mx 2 ] = Kxx + mxx
= x(Kx + mx) = x( -Rx) = -20(mx 2 , (1.41)
where use has been made ofEq. (1.32). Equation (1.41) tells us that the rate of
energy loss is the friction force - Rx times the velocity x.
Often a Q factor or quality factor is used to compare the spring force to the
damping force:
Q=--=-=-. Kxo K Wo
Rwoxo Rwo 20( (1.42)
1.6. Other Simple Vibrating Systems
Besides the mass-spring system already described, the following are familiar
examples of systems that vibrate in simple harmonic motion.
1.6.1. A Spring of Air
A piston of mass m, free to move in a cylinder of area-S and length-L [see
Fig. 1.7(a)], vibrates in much the same manner as a mass attached to a spring.
The spring constant of the confined air turns out to be K = YPaSIL, so the
,
r_-a--'" " '--- --~
V ~2~L~
x
mg
(a) (b) (c) (d)
Fig. 1.7. Simple vibrating systems: (a) piston in a cylinder; (b) Helmholtz resonator with
neck oflength L; (c) Helmholtz resonator without a neck; and (d) simple pendulum.

![Fig. 1.7](figures/fig-1-07.png)

<!-- page: book 13 / pdf 28 -->

natural frequency is
fc =~ JYPa S, o 2n mL (1.43)
where Pa is atmospheric pressure, m is the mass of the piston, and 'Y is a
constant that is 1.4 for air.
1.6.2. Helmholtz Resonator
In the Helmholtz resonator shown in Fig. 1.7(b), the mass of air in the neck
serves as the piston and the large volume of air V as the spring. The mass of
air in the neck and the spring constant of the confined air are given by the
expressions
m = pSL,
and
K = pS2C2/V,
where p is the air density and c is the speed of sound.
The natural frequency of vibration is given by
fo =2~~= ;njl;·
(1.44)
(1.45)
Note that the smaller the neck diameter, the lower the natural frequency of
vibration, a result which may appear surprising at first glance.
The Helmholtz resonator in Fig. 1.7(c) has no neck to delineate the
vibrating mass, but the effective length can be estimated by taking twice the
"end correction" of a flanged tube (which is 8/3n ~ 0.85 times the radius a).
Thus,
(16a) m = pSL = p(na2 ) ~ = 5.33pa3• (1.46)
The natural frequency of a neckless Helmholtz resonator with a large face is
thus expressed as
I" = ~ J1.85a )0 2n V· (1.47)
If the face of the resonator surrounding the hole is not large, the natural
frequency will be slightly smaller. The Helmholtz resonator is discussed in
Section 6.5 and the end correction in Section 8.3.
1.6.3. Simple Pendulum
A simple pendulum, consisting of a mass m attached to a string of length I
[Fig. 1.7(d)], oscillates in simple harmonic motion provided that x « I. Assuming that the mass of the string is much less than m, the natural frequency

<!-- page: book 14 / pdf 29 -->

is given by
1 rg
10 = 2nVl' (1.48)
where g is the acceleration due to gravity. Note that the frequency does not
depend on the mass.
1.6.4. Electrical RLC Circuit
In the electrical circuit, shown in Fig. 1.8, the voltages across the inductor, the
resistor, and the capacitor, respectively, should add to zero:
di 1 f L dt + Ri + C i dt = O.
Differentiating each term leads to an equation that is analogous to Eq. (1.32)
for the simple mechanical oscillator:
.. . 1
Li + Ri + Ci = 0
or
i" + 2exi + w5 i = 0,
where ex = RI2L and w5 = 11Le.
The solution to Eq. (1.49) can be written as
i = Joe-at COS(Wdt + rP),
(1.49)
(1.50)
which represents a current oscillating at a frequency J w5 - ex 2 /2n, with an
amplitude that decays exponentially. If ex « Wo (small damping), the frequency
of oscillation is approximately
Wo 1
10 = 2n = 2nJLC' (1.51)
and the current has a waveform similar to that shown in Fig. 1.6.
R
c
Fig. 1.8. Simple electrical oscillator with inductance L, resistance R, and capacitance C.

![Fig. 1.8](figures/fig-1-08.png)

<!-- page: book 15 / pdf 30 -->

1.6.S. Combinations of Springs and Masses
Several combinations of masses and springs are shown in Fig. 1.9, along with
their resonance frequencies. Note the effect of combining springs in series and
parallel combinations. Two springs with spring constants K 1 and K 2 will have
a combined spring constant Kp = Kl + K2 when connected in parallel but
only K. = K 1K 2/(K1 + K 2 ) in series. When Kl = K 2 , the parallel and series
values become 2K 1 and K d2, respectively. The combinations in Fig. 1.9 all
have a single degree offreedom. In Section 1.12, we discuss two-mass systems
with two degrees of freedom; that is, the two masses move independently.
K
(a) (b) (c) (d) (e)
Fig. 1.9. MaSS]ring combinations that vibrate at single frequencies:
(a) fo = (1/27t) K/2m; (b) fo = (1/27t)J2K/m; (c) fo = (1/27t)JK/2m;
(d) fo = (1/27t)JK/4m; and (e) fo = (1/27t)JK/m.
1.6.6. Longitudinal and Transverse Oscillations
of a Mass-Spring System
Consider the vibrating system shown in Fig. 1.10. Each spring has a spring
constant K, a relaxed length ao, and a stretched length a. Thus, each spring
exerts a tension K(a - ao) on the mass when it is in its equilibrium position
(a) (b)
Fig. 1.10. Longitudinal (a) and transverse (b) oscillations of a mass-spring system.

![Fig. 1.9](figures/fig-1-09.png)

![Fig. 1.10](figures/fig-1-10.png)

<!-- page: book 16 / pdf 31 -->

(x = 0). When the mass is displaced a distance x, the net restoring force is the
difference between the two tensions:
Fx = K(a - x - ao) - K(a + x - ao) = -2Kx. (1.52)
The natural frequency for longitudinal vibration is thus given by
j, = 2
1
n J3§-. (1.53)
Now, consider transverse vibrations of the same systems, as shown in
Fig. 1.10(b). When the mass is displaced a distance y from its equilibrium
position, the restoring force is due to the y component of the tension:
For small deflection y, the force can be written as
[ ao ( y2)-1/2] Fy = - 2Ky 1 - ~ 1 + a2
(1.55)
When the springs are stretched to several times their relaxed length (a » ao),
the force is approximately - 2Ky, and the natural frequency is practically the
same as the frequency for longitudinal vibrations given in Eq. (1.53):
r ~ ~ f2K (1.56) Jt - 2n -,J-;;;.
When the springs are stretched only a small amount from their relaxed
length (a ~ ao), however, the first term in Eq. (1.55) becomes very small, so the
vibration frequency is considerably smaller than that given in Eqs. (1.53) and
(1.56). Furthermore, the contribution from the cubic term in Eq. (1.55) takes
on increased importance, making the vibration nonsinusoidal for all but the
smallest amplitude.
1.7. Forced Oscillations
When a simple oscillator is driven by an external force f(t), as shown in
Fig. 1.11, the equation of motion Eq. (1.32) then becomes
mx + Rx + Kx = f(t). (1.57)

<!-- page: book 17 / pdf 32 -->

f(t)
Fig. 1.11. A damped harmonic oscillator with driving force f(t).
The driving force f(t) may have harmonic time dependence, it may be
impulsive, or it may even be a random function of time. For the case of a
sinusoidal driving force f(t) = F cos wt turned on at some time, the solution
to Eq. (1.57) consists of two parts: a transient term containing two arbitrary
constants, and a steady-state term that depends only on F and w.
To obtain the steady-state solution, it is advantageous to write the equation
of motion in complex form:
(1.58)
Since this equation is linear in x and the right-hand side is a harmonic
function with angular frequency w, in the steady state the left-hand side should
be harmonic with the same frequency. Thus, we replace x by Aeirot and obtain
Aeirot( -w2m + jwR + K) = Feirot•
The complex displacement is
(1.59)
_ Feirot Flm
x = = (1.60) K - w2m + jwR w5 - w2 + jw2rx'
where F = Feirot, w5 = Kim, and rx = R12m.
Differentiation of x gives the complex velocity v:
_ Feirot Fwlm
v = R + j(wm _ Klw) = 2wrx + j(w2 _ (5)" (1.61)
The mechanical impedance Z is defined as F Iv:
Z = Flv = R + j(wm - Klw) = R + jXm , (1.62)
where X m = wm - Klw is the mechanical reactance. The actual steady-state
displacement is given by the real part of Eq. (1.60):
x = Re. F_ = ~sin(wt + rP). }wZ wZ (1.63)
A quantity Xs = FIK = Flmw5 can be defined as the static displacement of
the oscillator produced by a constant force of magnitude F. At very low
frequency, the displacement amplitude will approach PIK, and the oscillator is said to be stiffness dominated. When W = Wd, the amplitude becomes
Xo = F 12rxmwo = Qx •. (1.64)

![Fig. 1.11](figures/fig-1-11.png)

<!-- page: book 18 / pdf 33 -->

In other words, Q becomes a sort of amplification factor, which is the ratio of
the displacement amplitude at resonance (coo = co) to the static displacement.
At high frequency (co » coo), the displacement falls toward zero. The frequency response of a simple oscillator for different values of a (or Q) is shown
in ,g. 1.12(a). The magnitude of x is less than x. for frequencies above
COo 2 - 15 2 (where 15 = l/Q = 2a/coo), which, for small values of a, is about
ficoo. If a> coo/fi, x < x. at all frequencies.
The phase angle between the displacement and the driving force is the phase
x/x,
3
-900
resistance
dominated
~----~-------L-------L------~----~~-w/wo
0.5 1.0 1.5 2.0 2.5
(a)
-1800 ~ ____ --r.. ______ ....L... ____ """;;: ___ =-"'; _____ -'-- w/wo
0.5 1.0 1.5 2.0 2.5
(b)
Fig. 1.12. Frequency dependence of the magnitude x and phase ({fox - (foF) of the
displacement of a linear harmonic oscillator.

![Fig. 1.12](figures/fig-1-12.png)

<!-- page: book 19 / pdf 34 -->

angle of the denominator in Eq. (1.60):
-1 2aw
rPx - rPF = tan 2 2 • W -wo (1.65)
At low frequency (w ~ 0), rPx - rPF = O. When w = wo, rPx - rPF = 90°, and at
high frequency (w » wo), rPx - rPF ~ 180°, as shown in Fig. 1.12(b).
There are other convenient ways to represent the frequency response of a
simple oscillator. One way is to show how the real and imaginary parts of the
mechanical impedance Z( =PjiJ) or the mechanical admittance (mobility)
Y = IjZ( = vjP) vary with frequency. At resonance, the real part of the admittance has its maximum value, while that of the impedance remains equal to R
at all frequencies. The imaginary parts of both quantities are zero at resonance.
Figure 1.13 shows the real and imaginary parts of the mechanical impedance
and admittance for an oscillator of the same type as in Fig. 1.12. The graph
of imaginary part versus the real part in Fig. 1.12(c) is sometimes called a
Nyquist plot.
_./'
...-"'---- B
o~--------~~--------------~f
r--------+--------~~G
(a)
y
(c)
O~~~----~r-------~----~~f
(b)
Fig. 1.13. Real and imaginary parts of the mechanical impedance and admittance
for a harmonic oscillator of the same type as in Fig. 1.12: (a) mechanical impedance;
(b) mechanical admittance or mobility; (c) Nyquist plot showing the imaginary part of
admittance versus the real part, with frequency as a parameter.

![Fig. 1.13](figures/fig-1-13.png)

<!-- page: book 20 / pdf 35 -->

1.S. Transient Response of an Oscillator
When a driving force is first applied to an oscillator, the motion can be quite
complicated. We expect to find periodic motions at the natural frequency 10
of the oscillator as well as the driving frequency I (or at all its component
frequencies if the driving force is not harmonic). If the oscillator is heavily
damped, the transient motion decays rapidly, and the oscillator quickly settles
in to its steady-state motion. If the damping is small, however, the transient
behavior may continue for many cycles of oscillation. If the driving frequency
I is close to the natural frequency 10' for example, strong beats may be
observed.
In Section 1.5, the Q factor was defined by the equation Q = wo/2a =
woT/2, where T is the time required for the amplitude of a free damped
oscillator to decrease to l/e(=0.37) of its initial value. Thus, the decay
time T encompasses Qhr cycles of vibration. For Q = 10, for example, the
amplitude falls to 37070 of its initial value in just over three cycles, and it
reaches 14% after six cycles, as shown in Fig. 1.14.
If we suddenly apply a sinusoidal excitation with frequency I to an oscillator at rest, we observe aspects of both the impulsive response illustrated in
Fig. 1.14 and the steady-state response discussed in 'Section 1.7. The shock
of the start of the vibration excites the natural oscillation of the system
with frequency 10' and this dies away with a characteristic decay time r.
Simultaneously, there is present the forced oscillation at frequency f, and the
resulting motion is a superposition of these two components. The simplest
case is that in which the exciting frequency I is the same as the resonance
A
0.37A
O.l4A
O~+-+-+-~-b~-+-+~~~~~+-7-~~
Fig. 1.14. Response of a damped oscillator (Q = 10) to impulsive excitation (by the
application of a large force for a very short time, for example). The amplitude falls to
37% of its initial value in time T, which corresponds to Q/n cycles.

![Fig. 1.14](figures/fig-1-14.png)

<!-- page: book 21 / pdf 36 -->

f ifo = 0.2 1'--I---+--+--t---t--J<--t--f---1--.
0.8 r-tH+l+H+lI+H+l+tthfttttttH+ll+HtttH+
4.0 H+H'H-YW ....
Fig. 1.15. Response of a simple oscillator to a sinusoidal force applied suddenly. The
ratio f ifo varies from 0.2 to 4.0, and Q = 10 in each case. Note that the scale of
amplitude is different in each case (from Fletcher, 1982).
frequency fo, for the whole motion then builds steadily toward its final
amplitude with time constant 1:. More generally, however, we expect to see the
presence of both frequencies f and fo during the duration 1: of the attack
transient and, if f is close to fo, these may combine to produce beats at
frequency If - fol. These possibilities are illustrated in Fig. 1.15.
Mathematically, the problem is one of finding the appropriate general
solution of Eq. (1.57). Because Eq. (1.57) is a linear equation, the general
solution is a combination of the general solution of the homogeneous equation, Eq. (1.32), and a particular solution ofEq. (1.57), which we take to be the
steady-state solution [Eq. (1.63)].
x = Ae-at COS(Wdt + <fo) + ~sin (wt + 8), wZ (1.66)
where A and <fo are arbitrary constants to be determined by the initial conditions. If the damping is small, Wd can be replaced by Woo
When the driving frequency matches the natural frequency (w = wo), the
amplitude builds up exponentially to its final value without beats, as shown
in Fig. 1.15(c). Note that irrespective of how the oscillator starts its motion, it
eventually settles down to this steady-state motion.

![Fig. 1.15](figures/fig-1-15.png)

<!-- page: book 22 / pdf 37 -->

1.9. Two-Dimensional Harmonic Oscillator
An interesting oscillating system is the one shown in Fig. 1.16, which
results from adding a second pair of springs to the system in Fig. 1.11. The
displacement of the mass m from its equilibrium position is given by coordinates x and y, and both pairs of springs exert restoring forces. For a
displacement in the x direction, the restoring force is approximately F" =
- 2K A x - 2K BX(1 - bo/b), where bo is the unstretched length of one of a pair
of springs. For a displacement in the y direction, the restoring force is Fy =
-2KBY - 2KBy(1 - ao/a).
When the mass is allowed to move in two dimensions, some interesting
coupling phenomena occur. The potential energy of the system can be written
as
Ep = !KA[j(a + X)2 + y2 - ao]2 + !KA[j(a - X)2 + y2 - ao]2
+ !KB[j(b + y)2 + x 2 - bO]2 + !KB[j(b - y)2 + x 2 - boY (1.67)
Fx is obtained by differentiating Eq. (1.67). If we retain terms only to third
order in x and y, we obtain the expression
'" 2KBbo (2KAao 2KBbo) 2 KBbo 3 Fx = -2(KA + KB)x +-b-x + ~+~ xy -fi3x.
(1.68)
Note that the third term, which is of third order, couples the x and y motions.
For small amplitudes of vibration, however, the x and y motions are independent. Thus, we can solve the independent equations of motion,
and
.. 2KA + 2KB(1 - bo/b) 0
x+ X= ,
m
.. 2KA(1 - ao/a) + 2KB 0
y+ y= , m
(1.69)
Fig. 1.16. Two-dimensional oscillator consisting of a mass m and two pairs of springs.

![Fig. 1.16](figures/fig-1-16.png)

<!-- page: book 23 / pdf 38 -->

y
r-------~---;----x
Fig. 1.17. Two-dimensional oscillator of Fig. 1.16 rotated through an angle O. The
normal modes remain unchanged, but the normal coordinates are no longer x and y.
to obtain two independent or nonnal modes of vibration with natural
frequencies:
and (1.70)
When ao and bo are much smaller than a and b,Il and 12 differ only slightly.
When this oscillating system is set up on an air table and the mass is initially
set into motion at 45° to the x and y axes, a slowly changing Lissajous figure
is observed as the x and y components of motion change their relative phases.
Since each of the nonnal modes corresponds to motion along one coordinate only, we call the x and y coordinates the nonnal coordinates of the
motion. In general, the nonnal coordinates of a two-dimensional oscillator
will not be the x and y axes. If the springs were oriented at angles () to the axes,
for example, the nonnal coordinates (which still lie in the directions of the
springs) would be 1/11 = xcos() + ysin() and 1/12 = ycos() - xsin() as illustrated in Fig. 1.17.
1.10. Graphical Representations of Vibrations: Lissajous Figures
There are several useful ways to represent a vibrating object with a graphic
display device, such as a cathode-ray oscilloscope or an X-Y plotter. Perhaps
the most common way is to make a plot of position (or velocity) versus time

![Fig. 1.17](figures/fig-1-17.png)

<!-- page: book 24 / pdf 39 -->

x(t)
---'--7--+--7---''''--F(t)
(b)
Fig. 1.18. Two useful displays of (a) force F(t) and (b) displacement x(t) from which the
phase angle ¢i can be determined.
by incorporating a transducer that gives an electrical output proportional
to position (or velocity). With a multiple-trace oscilloscope, the position,
velocity, and acceleration waveforms may be combined, giving a display of
the type shown in Fig. 1.2.
Another useful display combines force and displacement [Eq. (1.63)] or
force and velocity. This can be done by displaying force and displacement as
functions of time, as in Fig. 1.18(a), or by making a plot of displacement as a
function of time, as in Fig. 1.18(b). In Fig. 1.18(a), the phase angle ,p would be
determined as a fraction of the total period (multiplied by 360° to obtain the
phase angle in degrees). In Fig. 1.18(b), the phase angle is obtained from the
relationship
,p = sin-l~. (1.71)
Note that the display must be centered when measuring A and B.
Two related harmonic motions with different frequencies are often represented in a display like that of Fig. 1.18(b). If W 2 = W 1 + ~w, as in Eq. (1.19),
the display will cycle between a straight line (,p = 0, 180°), a horizontal or
vertical ellipse (,p = 90°,270°), and ellipses of other orientations, as,p advances
with a frequency ~w/2n.
When W 2 and W 1 are related by the relationship mW1 = nw2 , where m and
n are integers, stable patterns result. These patterns are called Lissajous figures
in honor of Jules Antoine Lissajous. Examples of such figures are shown in
Fig. 1.19.
80amCJJJ
m=l
n=2
3
2
2 3
Fig. 1.19. Lissajous figures obtained by displaying cos W 2 t versus cos W 1 t, where
mW1 = nW2 for different integers m, n.

![Fig. 1.18](figures/fig-1-18.png)

![Fig. 1.19](figures/fig-1-19.png)

<!-- page: book 25 / pdf 40 -->

1.11. Normal Modes of Two-Mass Systems
Further understanding of normal modes and normal coordinates of oscillating systems comes from considering the two-mass system in Fig. 1.20(a).
The analysis is simplified by letting all three spring constants and both masses
be the same. Letting Xl and X2 be the displacements of the two masses, we write
the equations of motion:
mXI + KXI + K(XI - x 2) = 0,
and (1.72)
mX2 + KX2 + K(X2 - Xl) = 0.
In order to find the normal modes, we assume harmonic solutions Xl =
A I cos wt and X2 = A2 cos wt, and substitute them into Eq. (1.72) to obtain
2 2K K -w Al +-AI--A2 =0,
m m
and
2 2K K
-WA2+-A2--AI=0.
m m
Letting Kim = W6 as before, these equations can be written as
(w2 - 2w6)AI + W6A2 = 0,
and
W6AI + (w2 - 2W6)A2 = 0.
(l.73)
The normal mode frequencies are obtained by setting the determinant of the
coefficients equal to zero:
I W2 - 2w6 w6 I 4 2 2 4 4
2 2 2 2 = ° = W - 4wow + 4wo - wo, Wo W - Wo (1.74)
from which w2 = 2w6 ± w6 and W = Wo, J3wo.
It is easy to deduce the nature of these normal modes. The one with angular
frequency woe = Kim) describes the two masses moving together in the same
(a)
(b)
Fig. 1.20. Oscillating systems consisting of two masses and three springs. In (a) the
masses move in a line; in (b) they move in a plane, so transverse oscillations are possible
as well as longitudinal oscillations.

![Fig. 1.20](figures/fig-1-20.png)

<!-- page: book 26 / pdf 41 -->

direction (Xl = X 2 ) so that the center spring is not stretched. Thus, each mass
is acted on by one spring, and the frequency is the same as the one-mass
system in Fig. 1.1. The normal mode of higher frequency )3wo consists of the
masses moving in opposite directions (Xl = -X2), so that the center spring is
stretched twice as much as either of the end springs.
This result can be obtained in a more formal way by substituting each value
of w into the Eq. (1.73), in turn, and solving for Al and A2 :
and
w = )3wo: (3w~ - 2w~)Al + W~A2 = 0
The normal coordinates are thus written as
and
from which
(1.75)
from which
Now, consider the two-mass system in Fig. 1.20(b), where each mass is free
to move in two directions. We define four coordinates Xl' x2 , Yl' and Y2. By
analogy with the one-dimensional oscillator, we can see that there are now
four normal modes: two transverse modes (motion in the y directions) and two
longitudinal modes (motion in the X directions). Each longitudinal mode will
be higher in frequency than the corresponding transverse mode, as in the
one-mass system discussed in Section 1.6.4. Each mode can be described
as motion along a normal coordinate. A system given an initial excitation
along a single normal coordinate (or vibrating in a single normal mode) would
ideally remain in that same normal mode of vibration until it runs out of
energy. We will return to this subject in a later chapter.
1.12. Nonlinear Vibrations of a Simple System
Thus far, we have dealt almost exclusively with linear systems in which the
restoring force is proportional to the displacement. Vibrations of such a
system are harmonic; the equations of motion are linear differential equations.
The sum of any two solutions to a linear differential equation is itself a
solution. Thus, we construct a linear combination of simple solutions to fit the
particular requirements of the problem of interest; this is known as the
principle of superposition.
Nonlinear equations are more difficult to solve. Vibrations of a nonlinear
system can nO longer be expected to be simple harmonic motion. The principle
of superposition does not hold; doubling the force does not necessarily double
the response. The response of a nonlinear system may depend On both the
frequency and the amplitude of the excitation.
Let us first consider a simple system with a cubic term in the restoring force:
Fx = - kx - br. One such system could be the mass-spring system in Section
1.6.6, where b is found to be Kao/ tt for transverse oscillations. If the amplitude

<!-- page: book 27 / pdf 42 -->

is small, the ratio x 3/a3 is so small that the cubic force term can be ignored;
this is an example of a linear approximation. For increasing amplitude, however, a point is reached where this is no longer advisable.
The nonlinear equation of motion is
mx = - Kx - bx3 - Fo cos rot. (1.76)
As a first approximation to x, we select Xl = A cos rot and substitute into the
right hand side of Eq. (1.76) to obtain a second approximation
mxz = - KA cos rot - bA 3 cos3 rot - Fo cos rot,
where Xz is the second approximation to the exact value of x.
Using the identity cos3 x = 3/4 cos x + 1/4cos3x gives
.. (KA 3bA3 Fo) bA3 X z = - - + --+ - cos rot - --cos3rot. m 4m m 4m
Integration of Eq. (1.78) gives
( KA 3bA3 Fo ) bA3 X2 = --2 + --2 + --2 cos rot + -36 2 cos 3rot.
mro 4mro mro mro
(1.77)
(1.78)
(1.79)
This process of successive approximation, sometimes called Duffing's method,
works well if b, A, and Fo are sufficiently small. Note that the term bx3 in the
force is responsible for the generation of a third harmonic (cos 3rot term in the
expression for x 2 ).
If we equate the cos rot term in Eq. (1.79) to A cos rot, which was our first
approximation for x, we obtain
Aro2 = K A + 3bA 3 + Fo m 4m m
or (1.80)
The relationship of amplitude to frequency (for a given driving force Fo) from
Eq. (1.80) is shown in Fig. 1.21. Note that the curve is double valued for a
certain range of frequency. The dotted curve, obtained by setting Fo = 0 in
Eq. (1.80), describes free oscillations of the system.
When b is positive, the effective spring constant increases with amplitude;
we call this a hardening spring system. In a hardening spring system, the
free-oscillation frequency increases with amplitude. When b is negative, the
effective spring constant and the frequency decrease with increasing amplitude; this is called a softening spring system. Response curves for softening
and hardening spring systems are shown in Fig. 1.22. Damping has been added
in order to limit the amplitude.
Many other types of nonlinear oscillators exist in physics, and their equations of motion are, in general, more difficult to solve than the one we have

<!-- page: book 28 / pdf 43 -->

A
28 1. Free and Forced Vibrations of Simple Systems
A
/
/
Kim
/
/
/
Fig. 1.21. Amplitude versus frequency for a nonlinear oscillating system. The dashed
curve represents free oscillations.
briefly discussed. In an oscillator with several normal modes (and normal
coordinates 1/11' 1/12' ... , I/Ij), the spring constant Ki used in the equation
describing the normal mode may include a function of other normal coordinates: Ki = KO + K1(I/IJ In general, this leads to coupling between the
normal modes at a finite amplitude of oscillation. Forces resulting from this
nonlinear coupling may be added to the driving force in the equation of
motion:
(1.81 )
In musical instruments, we encounter quite a number of cases where the
forcing function f(t) depends upon the vibration amplitude ofthe system being
driven. The force between a violin bow and string, for example, depends upon
their relative velocities, and the air flow through a clarinet reed depends upon
the pressure difference across it. Nonlinearities of these types, however, are
quite different from the nonlinear vibrations of simple systems discussed in
this section.
A A
/
w
(a) (b) (e)
Fig. 1.22. (a) Response curves for oscillating system with softening spring behavior
at small and large amplitudes. (b) Response curve for hardening spring behavior.
(c) Response curve illustrating amplitude jumps at certain frequencies that lead to
hysteresis.
w

![Fig. 1.21](figures/fig-1-21.png)

![Fig. 1.22](figures/fig-1-22.png)

<!-- page: book 29 / pdf 44 -->

APPENDIX
A.t. Alternative Ways of Expressing Harmonic Motion
We have written the solutions to the equation x + W6x = 0 in three ways:
x = A cos(wot + ,p), (1.2)
x = Bcoswot + C sin wot, (1.3)
and
x = Re(Aejwo) , (A 1. I)
where
A = Aejql = A cos,p + jA sin,p. (Al.2)
In order to establish a relationship between these constants, we can expand
the cosine in Eq. (1.2):
x = Acos,pcoswot - A sin,psin wot.
Comparison with Eq. (1.3) gives the relationships
B = Acos,p,
C = -Asin,p,
and
,p = arc tan( - C/ B).
Comparing Eq. (1.3) with Eq. (Al.2), it is clear that
Re(A) = A cos,p = B,
and
Im(A) = Asin,p = -c.
(A 1.3)
(AlA)
Yet, a fourth useful form is obtained by writing x = Dept and noting
that this will be a solution to the differential equation when p2 = - W6 or
p = ± iwo. The general solution can then be written as
(A 1.5)
fj and fj* are complex conjugates, as are eiwot and e-iwot, of course; thus, the
general solution is real (since any number added to its complex conjugate is
real).
Expanding the exponentials in Eq. (A1.5) gives
Comparison with Eq. (AU) gives
fj + fj* = 2 Re(fj) = A cos,p,

<!-- page: book 30 / pdf 45 -->

and
j(D - D*) = - 2 Im(D) = - A sin ¢J. (A 1.6)
To summarize, we have four forms of the solution given by Eqs. (1.2), (1.3),
(AU), and (Al.5). Each form includes two arbitrary constants. Although in
Eqs. (AU) and (A1.5) the constants are complex, x is real in each case. In
Eq. (Al.5), the real displacement x is obtained by taking the real part of a
complex displacement x; in Eq. (A1.5), however, the real displacement is
obtained by adding two terms that are complex conjugates.
A.2. Equivalent Electrical Circuit for a Simple Oscillator
Many mechanical systems are mathematically equivalent to corresponding
electrical systems. It is often helpful to represent a mechanical oscillating
system by an equivalent electrical circuit, so that electrical network theory can
be applied. The simple mechanical oscillator in Fig. 1.11 [and in Fig. AU(a)],
for example, can be represented by the equivalent electrical circuit in
Fig. AU(c). In the two electrical circuits, we identify velocity x with current
i, displacement x with charge q, and force fit) with voltage v(t). Mass m is
then analogous to inductance L and stiffness to reciprocal capacitance IjC;
resistance R appears in both circuits.
The mechanical and electrical impedances are
Zm = R + jXm = R + j(wm - Klw), (A1.7a)
and
Ze = R + jXe = R + j(wL - 1/we). (A1.7b)
The resonance frequencies are
fO=;n~'
I(t) m V(t)
~
R
mx + Rx + Kx = I(t) di q Ldi+Ri+C= V(t)
(a) (b) (c)
Fig. ALl. (a) A simple mechanical oscillator. (b) Its equivalent electrical circuit. (c)
Circuit of electrical analogs.

![Fig. A1.1](figures/fig-1-a1-01.png)

<!-- page: book 31 / pdf 46 -->

K
m
R m
(a)
(b)
K R
~~f(t) 1-+ 1-+
Xm X
(c)
(d)
Fig. Al.2. Mechanical oscillating systems and their equivalent electrical circuits.
and (A1.B)
1
fo = 2nJLC·
The oscillator in Fig. Al.1(a) is represented by a series circuit, because all
the elements experience the same displacement x. If the force were applied to
the end of the spring opposite the mass, as in Fig. A1.2(a), the system would
be represented by the parallel circuit shown in Fig. A1.2(b). Similarly, the
system in Fig. A1.2(c) has the equivalent circuit shown in Fig. A1.2(d).
The reciprocal of electrical impedance is electrical admittance. In mechanical systems, the reciprocal of impedance is called mechanical admittance or
mobility. Mobility Y is velocity divided by force.
Note that the oscillating system in Fig. A1.2(a) is represented by a circuit
[Fig. A1.2(b)] in which the two reactive elements (11K and m) are in parallel.
Frequency
Fig. Al.3. Frequency response of the oscillating system shown in Fig. A1.2(a) as
represented by the equivalent circuit in Fig. A1.2(b).

![Fig. A1.2](figures/fig-1-a1-02.png)

![Fig. A1.3](figures/fig-1-a1-03.png)

<!-- page: book 32 / pdf 47 -->

At the natural frequency Wo, x has a minimum rather than a maximum value
(although the velocity of the mass xm does not). This behavior is called an
antiresonance rather than a resonance. At an anti resonance, the driving point
impedance reaches its maximum value and the admittance (mobility) reaches
a minimum.
References
Arnold, T.W., and Case, W. (1982). Nonlinear effects in a simple mechanical system.
Am. J. Phys. 50, 220.
Beyer, R.T. (1974). "Nonlinear Acoustics" (Naval Sea Systems Command), Chapter 2.
Crawford, F.S. Jr. (1965). "Waves." Berkeley Physics, Vol. 3, Chapter 1. McGraw-Hill,
New York.
Fletcher, N.H. (1982). Transient response and the musical characteristics of bowedstring instruments. Proc. Wollongong Coop. Workshop on the Acoustics of Stringed
Instruments (A. Segal, ed.). University ofWollongong, Australia.
Kinsler, L.E., Frey, A.R., Coppens, A.B., and Sanders, J.V. (1982). "Fundamentals of
Acoustics," 3rd ed., Chapter 1. Wiley, New York.
Lee, E.W. (1960). Non-linear vibrations. Contemp. Phys. 2, 143.
Main, I.G. (1978). "Vibrations and Waves in Physics." Cambridge Univ. Press, London
and New York.
Morse, P.M. (1948). "Vibration and Sound," 2nd ed., Chapter 2. McGraw-Hill,
New York. Reprinted 1976, Acoustical Soc. Am., Woodbury, New York.
Rossing, T.D. (1982). "The Science of Sound," Addison-Wesley, Reading, Massachusetts.
Skudrzyk, E. (1968). "Simple and Complex Vibrating Systems," Chapters 1 and 2.
Pennsylvania State University, University Park, Pennsylvania.
