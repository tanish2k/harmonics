---
chapter: 4
title: "Coupled Vibrating Systems"
book_pages: 95-124
pdf_pages: 110-139
stage: 1-ocr
note: Raw OCR text layer. Prose is reliable; equations and symbols are not.
---

# Chapter 4. Coupled Vibrating Systems

<!-- page: book 95 / pdf 110 -->

CHAPTER 4
Coupled Vibrating Systems
4.1. Coupling Between Two Identical Vibrators
In Chapter 1, we considered the free vibrations of a two-mass system with
three springs of equal stiffness; we found that there were two normal modes of
vibration. Such a system could have been viewed as consisting oftwo separate
mass/spring vibrators coupled together by the center spring (see Fig. 1.20). If
the coupling spring were made successively weaker, the two modes would
become closer and closer in frequency.
A similar behavior is exhibited by two simple pendulums connected by
a spring, as in Fig. 4.1. Each pendulum, vibrating independently at small
amplitude, has a frequency given by
1 (g
fo = 211: ~l'
where 1 is the length of the pendulum and g is the acceleration of gravity.
The coupled system has two normal modes of vibration given by
1 (g
fl = 211: ~l and (4.1)
where Kc is the spring constant and m is mass. The pendulums move in phase
in the mode of lower frequency and in opposite phase in the mode of higher
frequency.
The coupling can be expressed in terms of a coupling frequency Wc =
JKc/m, in which case w~ = w~ and w~ = w~ + 2w;. If either pendulum is
clamped in place, the other pendulum oscillates at a frequency w2 = w~ + w;.
This is not a normal mode frequency, however. If the system is started with
pendulum A at its rest position and pendulum B in a 'displaced position,
for example, the resulting motion changes with time. During each swing,
pendulum B gives up some of its motion to pendulum A until pendulum B
finds itself at rest and pendulum A has all the motion. Then, the process
reverses. The exchange of energy between the two pendulums takes place at
a rate that depends on the coupling frequency Wc.

<!-- page: book 96 / pdf 111 -->

m m
-X B
Fig. 4.1. Two simple pendulums coupled by a spring.
4.2. Normal Modes
Solution of the equations of motion to obtain the normal modes is relatively
easy in this case. The equations of motion for small vibrations are
and
These can be rewritten in terms of Wo and We' previously defined:
xA + (w6 + W:)XA - W:XB = 0,
and
XB + (W6 + w:)xB - W:XA = O.
If the two equations are added together, we obtain
d2
dt 2 (XA + xB) + W6(XA + xB) = o.
If they are subtracted, we obtain
d2 2 2 ) dt 2 (XA - xB) + (wo + 2we )(XA - XB = O.
(4.2a)
(4.2b)
(4.3 a)
(4.3b)
(4.4a)
(4.4b)
These are equations for simple harmonic motion. In the first, the variable is
(XA + xB ), and the frequenc is W /2n. In the second, the variable is (XA - xB ),
and the frequency is W6 + 2w: /2n. These represent the two normal modes
described previously.
It is sometimes desirable to define normal coordinates ql and q2 along
which displacements can take place independently. In this case, ql = XA + XB

![Fig. 4.1](figures/fig-4-01.png)

<!-- page: book 97 / pdf 112 -->

------------~--------~--XA
Fig. 4.2. Relationship of the normal coordinates (ql' q2) oftwo coupled oscillators to
the individual coordinates (XA,XB).
and q2 = XA - XB; the normal coordinates are rotated 45° from the old, as
shown in Fig. 4.2. Thus, the transformation from (XA' xB), the coordinates of
the individual pendulum, to (Q1,q2)' the normal coordinates, can be found
geometrically. In mode 1, the system oscillates along the coordinate Q1 with
amplitude Q1 and angular frequency w1, and in mode 2 it oscillates along Q2
with amplitude Q2 and angular frequency w2 • [The actual frequencies are
given by Eq. (4.1).] Thus, XA and XB can be written as
Q1 Q2
XA = j2cosw1 t + j2COSW2t, (4.5a)
and
Q1 Q2
X B = j2cosw1 t - j2cosw2t. (4.5b)
Q1 and Q2 are determined by the initial displacements.
If the system is given an initial displacement xA(O) = Ao, xB(O) = 0, then
Q1 = Ao/j2, Q2 = Ao/j2, and Eqs. (4.5) become
(4.6a)
and
Ao
XB = T(cosw1 t - cosw2t). (4.6b)
These equations can be rewritten:
(4.7a)

![Fig. 4.2](figures/fig-4-02.png)

<!-- page: book 98 / pdf 113 -->

Fig. 4.3. Motion of two coupled pendulums with flashlight bulbs attached to the bobs.
Pendulum B had an initial displacement; pendulum A had none. Note the exchange
of kinetic energy at a rate OJm/n, and also note the effect of damping (from French, 1971).
and
X B = Aosin(W2; w 1 t) sin (W2 ; W1 t)' (4.7b)
These can be interpreted as oscillations at a frequency OJ = (W2 + w1 )/2 with
the amplitude modulated at a frequency Wm = (W2 - w1 )/2. Note that the
oscillations of the two pendulums at frequency OJ are 90° different in phase,
and so are the oscillations in the amplitude at frequency Wm. The photograph
of two coupled pendulums in Fig. 4.3 illustrates this.
4.3. Weak and Strong Coupling
In the case we have been discussing, the average frequency and modulation
frequency are
and (4.8)
In the weak coupling case, Wc « wo, so we can write
- 1 [ ( 2W2)1/2 ] W ( w2 ) I = 4n Wo 1 + W6c + Wo ~ 2; 1 + 2;6 ' (4.9a)
and
1m = 4~ [ Wo (1 + 2~~ y/2 - Wo ] ~ 4:io. (4.9b)
When the coupling is weak, we can neglect the energy stored in the coupling

![Fig. 4.3](figures/fig-4-03.png)

<!-- page: book 99 / pdf 114 -->

Fig. 4.4. Motion of two strongly coupled pendulums with We = 2wo.
spring and characterize the motion as an interchange of energy between
pendulum A and pendulum B at a rate given by fm. The pendulum whose
amplitude is increasing is the one that is lagging in phase by 90°, as expected
for a vibrator absorbing power from a driving force at resonance. The two
pendulums alternate as the driver and the driven. When it comes to rest,
the driver suddenly changes phase by 180° so that it can become the driven
vibrator.
In the case where We = 2wo (a strong coupling), 1 = 2fo and fm = fo.
The modulation frequency is half the average frequency, so the excursions are
alternately large and small. The kinetic energy is exchanged rapidly between
the two bobs, as shown in Fig. 4.4. The normal mode frequencies in this case
are in a 3: 1 ratio: fl = fo and f2 = 3fo. The initial conditions that give
the motion in Fig. 4.4 are xA(O) = Ao and xB(O) = 0; that is, bob B is held at
its rest point while bob A is displaced and both are released together.
Note that the motions shown in Fig. 4.4 are described by Eqs. (4.6a) and
(4.6b), but they could also be obtained graphically from Fig. 4.2 by marking
off appropriate time intervals between Ao/2 and - Ao/2 along both the q 1 and
q2 axes. The displacements XA and XB at each time are found by projecting
ql (t) and q2(t) on the appropriate axis and adding them.
In the case of two coupled pendulums, the lower frequency WI is independent
of the coupling strength; this is not true of all coupled oscillations. What is
generally true, however, is that the separation between WI and W 2 increases
with the coupling strength, as shown in Fig. 4.5.
w
~------Wl
Fig. 4.5. Dependence ofthe mode frequencies on the coupling strength for two coupled
pendulums.

![Fig. 4.4](figures/fig-4-04.png)

![Fig. 4.5](figures/fig-4-05.png)

<!-- page: book 100 / pdf 115 -->

4.4. Forced Vibrations
We have seen how in a two-mass vibrating system, the motion of each mass
can be described as a superposition of two normal modes. For free vibrations,
the amplitudes and phases are determined by the initial conditions. In a system
driven in steady state, on the other hand, the amplitudes and phases depend
upon the driving frequency. Our intuition tells us that large amplitudes
will occur when the driving frequency is close to one of the normal mode
frequencies.
Consider the two-mass system in Fig. 4.6. The normal mode an ular frequencies are WI = JK/m = Wo and W 2 = J(K/m) + (2Kc/m) = w6 + 2w;.
Suppose that a driving force Fo cos wt is applied to mass A. The equations
of motion are
(4. lOa)
and
(4. lOb)
Again, we introduce normal coordinates qi = XA + X B and q2 = XA - X B;
we add and subtract Eqs. (4. lOa) and (4. lOb) to obtain
and
.. 2 Fo q2 + w2q2 = -cos wt, m
(4.lla)
(4.llb)
where wi = w6 and w~ = w6 + 2w;. Note that the same driving force appears
in both normal mode equations.
These are the equations of two harmonic oscillators with natural frequencies
WI and W 2 and with no damping. The steady-state solutions are [see Eq. (1.39)]
Fo/m
qi = 2 2 coswt, WI -w
(4.l2a)
and
Fo/m
q2 = 2 2 coswt.
W2 -w
(4.l2b)
Fig. 4.6. Two-mass oscillator (compare Fig. 4.1.).

![Fig. 4.6](figures/fig-4-06.png)

<!-- page: book 101 / pdf 116 -->

The displacements of the masses A and Bare
Fo wi - w2 + w~ - w2
-2 (2 2)( 2 2)COSWt m wt - w W2 - W
(4.13a)
and
qt - q2 Fo w~ - w2 - wi + w2
XB= 2 =-2 (2 2)( 2 2)COSWt m W t - W W2 - W
Fo w; - (2 2)( 2 2)COSWt. m W t - W W2 - W (4.13b)
The steady-state displacement amplitudes as functions of w, from Eq. (4.13),
are shown in Fig. 4.7(a). Below the first resonance Wt, the displacements XA
and X B are in the same direction, whereas above the second resonance W 2 ,
they are in opposite directions. With no damping, the amplitudes approach
infinity at the resonance and the phase jumps abruptly. If damping were
included, the phase would vary smoothly as one goes through the resonances.
Note that at a frequency WA lying between W t and W 2 , XA goes to zero.
This is called an anti resonance, and it occurs at the natural frequency at which
mass B would oscillate if mass A were fixed. We can easily calculate this
frequency using Eq. (4.13a). XA goes to zero when
(4.14)
At this frequency, wi - w2 = -w; and w~ - w2 = w;, so Eq. (4.13b) gives
the result
XB I
coswt "'A
Fo w;
m (-w;)(w;)
This result appears somewhat paradoxical, for it says that at w = WA the
driven mass does not move but the other mass does. There are several ways
to deal with this paradox (for example, any real driving force cannot have
a single frequency w, because this would imply that it has existed since
t = -(0), but it is perhaps best to note that the paradox does not exist in
a real system with damping, however small. In such a system, XA and XB both
have minimum values at WA' but neither one is zero.
The response of a similar system with damping is shown in Fig. 4.8. If Wt
and W2 are separated by an amount that is several times greater than their
line widths, then the two normal modes are excited independently at these
frequencies. Below wt , both masses move in phase with the driving force.
At Wt, they lag the driving force by 90° (see Fig. 1.8), and above Wt, the phase
difference is 180°. Between WA and W2' mass A again moves in phase with
the driving force, while above W2 mass B does so.

<!-- page: book 102 / pdf 117 -->

X A
coswt
I
I
I
I
I
I
I
F (~+~) : o K K, I
o f----,.,.,-;..' --/;;;,.--7.-;:-:=::Z w WII
I log-- XA I
coswt
-360°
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
(a)
~--~W~I-~WLA-W~2--~W
(b)
(e)
XB
coswt
Fo
K ~~-~-~~~~w
IOgl~1 coswt lUi I I
I I
I I
I I
I I
I I
I I
I
I
I
I
I
I
I
I
I.l...-....,:I~_-,!,. __ .:;,O.W WI W 2
I
I
I r-------
I
I
I
I
I
Fig. 4.7. Frequency response of the two-mass coupled system in Fig. 4.6 to a driving
force applied to mass A. (a) Amplitudes of X A and XB' (b) Absolute values of amplitude
on a logarithmic scale. (c) Phases of masses A and B with respect to the driving force.

![Fig. 4.7](figures/fig-4-07.png)

<!-- page: book 103 / pdf 118 -->

(c)
4.5. Coupled Electrical Circuits 103
-180° tPA I I ______ ______ L ______
I I I
I I
I I
I I I
tPA - ~ I I
18:!..-_-_-_-_-_-_1_-_-_-_-.,y I
W 2
Fig. 4.8. (a) Amplitude of mass A or mass B as functions of driving frequency when a
force is applied to mass A. (b) Phases of masses A and B with respect to the driving
force. (c) Phase difference between X A and X B.
4.5. Coupled Electrical Circuits
We have, already seen in Chapter 1 the usefulness of equivalent electrical
circuits in understanding mechanical oscillatory systems. We will now consider some examples of coupled electrical circuits that are the bases of useful
equivalent circuits.
The electrical circuit shown in Fig. 4.9 consists of two RLC circuits having
natural frequencies Wa and Wb when there is no coupling:
1 1 W = -== and Wb = .
a JLaCa JLbCb
c.
Fig. 4.9. Two RLC circuits coupled by mutual inductance M.

![Fig. 4.8](figures/fig-4-08.png)

![Fig. 4.9](figures/fig-4-09.png)

<!-- page: book 104 / pdf 119 -->

We consider the effect of coupling through the mutual inductance M existing between the two inductors. The voltage equations in the two loops
are
and (4.15)
dib dia . 1 f' Lb -d + M -d + Rb1b + - Ib dt = 0.
t t Cb
Differentiating and dividing by La and Lb gives
MoO R. 1
ia + Lib + La ia + L C ia = 0, a a a a
and
Assuming harmonic solutions ia = laeiwt and ib = Ibeiwt, replacing 1jLaCa and
1jLbCb by w; and w~, and assuming Ra and Rb to be small, we obtain
and
222M (w - wa)la = -w -lb'
La
222M (W - wb)lb = -W -lao
Lb
Multiplying these two equations together gives
M2
(w2 _ ( 2)(W2 _ ( 2) = w4 __ = k2w4
a b LaLb '
(4.16)
(4.17)
where k2 = M2jLaLb is the coupling coefficient. Solving for w gives the
resonance frequencies.
A particularly simple case occurs when w; = w~. Then,
(w2 _ W;)2 = k2w4,
w2 - w; = ±kw2,
and
W=±J1±k'
The two positive frequencies are
and (4.18)

<!-- page: book 105 / pdf 120 -->

I
W
Fig. 4.10. Behavior of the circuit of Fig. 4.9 for three values ofthe coupling constant k.
The current amplitudes for three different values of coupling are shown in
Fig. 4.10. With tight coupling, a pronounced dip occurs between the peaks
at Wi and W z·
If the two circuits are identical (La = Lb = Land Ca = Cb = C),
1 1
Wi = and W z = . (4.19)
JC(L + M) JC(L - M)
These values are shown in Fig. 4.11.
Next, we consider the circuit shown in Fig. 4.12, which consists of two LC
circuits plus a coupling capacitor Ce . The differential equations are
.. 1 1
L.ia + -ia + -(ia - ib) = 0, Ca Ce
W
I 2wo ___________ ----I
1
I
1
I
1
1 Wo 1
___ ___ -_-_-_-_-_-_-_-_-_.:::w~
I
I
1
I
'-----------...!I-~M L/2 L
Fig. 4.11. Variation of modal frequencies with mutual inductance M of identical
coupled circits.

![Fig. 4.10](figures/fig-4-10.png)

![Fig. 4.11](figures/fig-4-11.png)

<!-- page: book 106 / pdf 121 -->

I-' 000000 I 000000 '-l
Ca La Lb Cb
Cc
Fig. 4.12. Two LC circuits coupled by a coupling capacitor Ce •
and
(4.20)
Again, assuming harmonic solutions, ia = 11 e jrot and ib = 12 ejrot, leads to
-w I +- -+- I ---I =0 2 1 (1 1) 1
a La Ca Cc a La Cc b ,
and
from which
and (4.21)
(W2 - w~)lb = -w~Ja,
where w; = (l/LaCa) + (l/LaCJ, w~ = (l/LbCb) + (l/LbCc), w;c = l/LaCc,
and w~c = l/LbCc' Multiplying the above equations together gives
1
(w2 - W;)(W2 - w~) = L L C2 = W;cW~c· abc
In the case Wa = Wb' we obtain
(w2 - w;) = ±wacwbc = ±w;,
from which W = J w; ± w;, and we obtain the two frequencies
WI = J w; - w; = waJl=k,
and
W2 = J w; + w; = waJi+k.
(4.22)
(4.23)
In the special case where La = Lb = Land Ca = Cb = C, we can designate
as
so (4.24)

![Fig. 4.12](figures/fig-4-12.png)

<!-- page: book 107 / pdf 122 -->

w
,
JW; + W: ------------ ,," I ,
1 '
,
W2
, , , ,
I,," W. - ----------7Y.....----------
"I , 1
,," 1 JWa c 2_W2 -------~--- ,
,
"
" " " ,
,
O~--------------~W~a------------.. Wb
Fig. 4.13. Normal mode frequencies ofthe circuit in Fig. 4.l2. The dashed lines indicate
the uncoupled case (k -+ 0 or Co -+ 00).
as in the mechanical systems shown in Figs. 4.1 and 4.6. Thus, the circuit in
Fig. 4.12 is the electrical analogue for both these systems, where the coupling
capacitor Ce takes the place of the spring Ke •
lt is instructive to plot ()) as a function of ())b from Eq. (4.22). When ())e = 0
(no coupling), we obtain two straight lines (the dashed lines in Fig. 4.13). For
())e > 0, we obtain two curves that approach the dashed lines asymptotically.
At ())b = ())a' ()) = J ())~ ± ())~ as in Eq. (4.23). Note that in both limits ())b « ())a
and ())b» ())a the normal mode frequencies ())1 and ())2 approach those of
the uncoupled modes ())a and ())b' and the normal modes resemble those of the
uncoupled LC circuits.
4.6. Forced Vibration of a Two-Mass System
A coupled system with wide application is the two-mass system in which a
sinusoidal driving force is applied to mass ml , as shown in Fig. 4.14. This
system is the prototype, for example, of a bass reflex loudspeaker system,
a guitar with the ribs fixed, and the dynamic absorber used to damp machine
vibrations. The equivalent electrical circuit is also shown in Fig. 4.14.
The equations of motion for the two-mass system in Fig. 4.14 are
and

![Fig. 4.13](figures/fig-4-13.png)

<!-- page: book 108 / pdf 123 -->

(a) (b)
Fig. 4.14. Two-mass vibrator (a) and its equivalent electrical circuit (b).
Solutions of these equations lead to expressions for the displacement
amplitudes:
(K2 - w2m2)Fo
Xl = (Kl + K2 - w2ml )(K2 - w2m2) - K~
Fo(w~ - w2 ) (4.25a)
and
X _ k2 Fo
2 - (Kl + K2 - w2ml )(K2 - w2m2) - K~
Fow~ (4.25b) ml[wi(l + K 2/KI ) - W2](W~ - w2) - K2W~'
Like the two-mass system discussed in Section 4.4, this system has two resonances and one antiresonance. X I goes to zero at the antiresonance frequency
w = w2, and both Xl and X 2 approach infinity when the denominator goes
to zero.
A dynamic absorber consists of a small mass m2 and spring K2 attached
to the primary vibrating system and selected so that WI = w2 • Then, the
amplitude of mass ml goes to zero at the original resonance frequency WI'
Similarly, a bass reflex speaker is often designed so that the resonance frequency
W2 of the enclosure is the same as that of the loudspeaker cone WI' Then, the
cone is restrained from moving at its resonance frequency.
In a guitar or violin, ml and KI represent the mass and spring constant
of the top plate, m2 is the effective mass of the air in the sound hole, and
K2 is the spring constant of the enclosed air. In most instruments, W2 is
substantially less than WI' however.

![Fig. 4.14](figures/fig-4-14.png)

<!-- page: book 109 / pdf 124 -->

4.7. Systems with Many Masses
Consider the system in Fig. 4.15 with four masses and five springs. External
forces!; may act on any or all of the masses, so we have four equations of
motion:
and
mlxl + Klxl - K 2 (X2 - Xl) = F l ,
m2x2 + K 2(X2 - Xl) - K 3(X3 - x 2) = F2,
m3 x3 + K 3(X3 - x 2) - K 4(X4 - x 3) = F3,
Adding the four equations gives
4 4 L miXi = L Fi - Klxl - K SX 4 ·
i=l i=l
(4.26)
(4.27)
Assuming harmonic solutions, Xi = Xi sin wt leads to four algebraic equations,
in which the coefficients of Xl to X4 form the determinant:
dl -K2 0 0
A= -K2 d2 -K3 0
0 0 d3 -K4
0 0 -K4 d4
where dl = Kl + K2 - ml w 2, d2 = K2 + K3 - m2w2, d3 = K3 + K4 -
m3w2, and d4 = K4 + Ks - m4w2. The amplitude Xl is given by
Fl -K2 0 0
1 F2 d2 -K3 0
Xl =-A F3 -K3 d3 -K4
F4 0 -K4 d4
and the other three amplitudes are given by analogous expressions (Jacobson
and Ayre, 1958).
Fig. 4.15. Four-mass vibrating system.

![Fig. 4.15](figures/fig-4-15.png)

<!-- page: book 110 / pdf 125 -->

4.8. Graphical Representation of Frequency Response Functions
There are several ways to represent the frequency response function of a
vibrating system (see the appendix to this chapter). One useful representation
is a mobility plot illustrated in Fig. 4.16 for a lightly damped system with two
degrees offreedom [a linear two-mass system as in Fig. L20(a}, for example].
If a force F is applied to mass ml' the driving-point mobility is xdF and
the transfer mobility is x2/F.
Note that individual mode curves in Fig. 4.16 have slopes of ± 6 dB/octave
above and below resonance, as discussed in Appendix A.L Their phases
relative to the driving force are not indicated, however. In Fig. 4.16(a}, both
curves have the same phase (and thus are additive) below the first resonance
0.----------------------------------,
(a)
_100L--L~~~_L ________ L_~ ____ _L __ ~ __ ~i
50 100 200 500
Frequency (Hz)
0.-----------------------------------,
(b)
-100L-~_L~~_L __________ L_ ____ _L __ ~ __ ~
50 100 200 500
Frequency (Hz)
Fig. 4.16. Mobility plot for a lightly damped system with two degrees of freedom: (a)
driving-point mobility and (b) transfer mobility. The lighter curves indicate the contributions from the two normal modes of the system (after Ewins, 1984).

![Fig. 4.16](figures/fig-4-16.png)

<!-- page: book 111 / pdf 126 -->

and above the second one. Between the two resonances, they are subtractive,
however, which leads to an antiresonance where they cross. The opposite
situation occurs in the transfer mobility curves in Fig. 4.16(b), where the curves
are additive between the resonances but subtractive elsewhere. [This same
behavior is noted in Fig. 4.7(b).]
There is a general rule that if two consecutive modes have modal constants
with the same sign, then there will be an antiresonance at some frequency
between the natural frequencies of the two modes. If they have opposite signs,
there will not be an antiresonance, but just a minimum, as in Fig. 4.16(b).
The modal constant is the product of two eigenvector elements, one at the
drive point and one at the response point. In the case of driving-point mobility,
the two points are the same, so the modal constant must be positive. This
leads to alternating resonances and antiresonances, as appear in the drivingpoint admittance (mobility) curves in Fig. 3.22 and also in the driving-point
impedance (reciprocal of mobility) curve in Fig. 3.21.
Figure 4.17 shows an example of a transfer mobility curve of a system with
four degrees off reed om (four normal modes). The compliance ofthis structure
is positive over part of the frequency range and negative over part of it. The
modal constant in this example changes sign from the first to the second mode
(resulting in an antiresonance) but not from the second to the third mode for
the driving and the observation points selected.
~ i
e '"
I%l
~
.t>
]
0
:::;
40
20
0
5 10
Frequency (Hz)
50 100
Fig. 4.17. Example of a transfer mobility curve for a lightly damped structure with four
degrees of freedom. The lighter curves indicate the contributions from the four normal
modes, which contribute to the frequency response function (after Ewins, 1984).

![Fig. 4.17](figures/fig-4-17.png)

<!-- page: book 112 / pdf 127 -->

4.9. Vibrating String Coupled to a Soundboard
In Section 2.12, we considered a string terminated by a nonrigid end support
(such as the bridge of a string instrument). If the support is masslike, the
resonance frequencies will be raised slightly (as if the string were shortened).
On the other hand, if the support is springlike, the resonance frequencies will
be lowered (as if the string were lengthened).
When the string is terminated at a structure that has resonances of its own
(such as the soundboard of a piano or the top plate of a guitar), the situation
becomes a little more complicated. Below each resonance of the structure,
the termination appears springlike, while above each resonance it appears
masslike. Thus, the structural resonances tend to push the string resonances
away from the structural resonance frequency, or to split each string resonance
into two resonances, one above and one below the soundboard resonance.
More correctly described, two new modes of vibration have been created,
both of which are combinations of a string mode and a structural mode. This
is similar to the behavior of the coupled mechanical and electrical vibrating
systems we have considered (see Fig. 4.10 and 4.11).
0.08 1---1---t--+---+---+-----t-.~ ... ·r_~71
0.06
I
c:
I 0
8 0.04 +
c:
0.Q2
10 30 40
Fig. 4.18. Normal mode splitting as a function of the ratio of string mass m to
sound board mass M times the mode number n on the string when the resonance
frequencies of the string and soundboard mode are the same. 0+ and 0_ are the mode
angular frequencies in the coupled system, and Q-values for the sound board appear
on each curve (Gough, 1981).

![Fig. 4.18](figures/fig-4-18.png)

<!-- page: book 113 / pdf 128 -->

co
<)
a
om
0
-0.01
- 0.02 I ;/;"7 -' I
" "
- " .J
" ..-
'" r-' ./" .... // -
_ ........
- 0.02 - 0.01 o om 0.Q2
Ws - W o
W8
0.08
0.04
;19 0
- 0.04
- 0.08
l..L..
- 0.08
---
- 0.04 o
Ws-Wo
WB
! ----!----- - -
0.04 0.08
Fig. 4.19. Normal mode frequencies of a string coupled to a soundboard as a function of their uncoupled frequencies OJ, and OJB:
(a) weak coupling and (b) strong coupling (Gough, 1981).
.J:>
:.0
<:
0:
..,
e 5'
OQ
CIl
....
::l.
::J
OQ
()
o
c::
'E..
o
0-
....
o
I»
CIl
o
c::
::J
0-
0-
o
I»
a.
.....
I.;J

<!-- page: book 114 / pdf 129 -->

Gough (1981) discusses systems both with weak coupling and strong coupling when Wn = WB (string and structural resonances at the same frequency).
Weak coupling occurs when mln2M < '?/4QB' where mlMis the ratio of
the string mass to the effective mass of the structural resonance, n is the
number of the resonant mode excited on the string, and QB is the Q value
of the structural resonance.
In the weak coupling limit, the coupling does not perturb the frequencies
of the two normal modes (when the unperturbed frequencies of the string and
soundboard coincide). However, the damping of the two modes is modified
by the coupling.
In the strong coupling limit m/~M > '?/4~, however, the coupling splits
the resonance frequencies of the normal modes symmetrically about the
unperturbed frequencies and both modes now have the same Q value of 2QB'
At the lower frequency, the string and soundboard move in phase, whereas at
the higher frequency, they move in opposite phase.
Figure 4.18 shows the frequency splitting as a function of m/n2 M when
the string and soundboard mode frequencies coincide (wn = WB)' n+ and 'L
are the mode frequencies in the coupled system, and n is the number of the
string mode.
The frequencies of the normal modes, when the resonance frequencies of
the string and soundboard are different, are shown in Fig. 4.19 for the weak
and strong coupling cases. The mode frequencies are given by the solid curves
and the half-widths of the resonances by the dashed curves (Gough, 1981).
4.10. Two Strings Coupled by a Bridge
In most string instruments, several strings (from 4 in a violin to more than
200 in a piano) are supported by the same bridge. This leads to coupling
between the strings, which may be strong or weak, depending upon the relative
impedances of the bridge and strings. The discussion of coupled piano strings
by Weinreich (1977) and the discussion of violin strings by Gough (1981) are
especially recommended.
Although an exact description of the interaction of two strings coupled to
a common bridge would require the solution of three simultaneous equations
describing the three normal modes of the system in the coupling direction,
the problem can be simplified by recognizing that the string resonances are
generally much sharper than those of the bridge and soundboard. Thus, close
to a string resonance, the impedance of the bridge can be considered to be
a slowly varying function of frequency.
We consider first the case of two identical strings. When the impedance of
the bridge is mainly reactive, the coupling produces a repulsion between the
frequencies of the normal modes, as shown in Fig. 4.20(a). [This is quite
similar to the behavior of the string-soundboard coupling in Fig. 4.19(b).J
When the impedance of the bridge is mainly resistive, however (as it will be at

<!-- page: book 115 / pdf 130 -->

JI s0.011 I
-0.02 -0.01 o
WZ-WI
WI
0.01
9
I
..
c:
0.02
0.02 I A
I ' !( I 0.01 1 /'; j
--- I '
- - I , I
\
9
,
//
,
- 0.01 1 / / . { , I'
./ I"
-' I / I /" //
./ ,//
- 0.02 1L.......L.
- 0.02 - 0.01 o
W z -WI
WI
/
I
/
,
I "-----
0.01 0.02
Fig. 4.20. The normal modes oftwo identical strings coupled together by a bridge: (a) reactive coupling and (b) resistive coupling.
W 2 and W t are the unperturbed string frequencies; Q+ and Q_ are the frequencies of the coupled system. The solid curves are
the frequencies and the dashed curves give the half-widths. The dash-dot lines give the frequencies of the strings without coupling
(Gough, 1981).
-
o
en
S.
::t
oa
(j
o
!:
'0
8:
cr'
'<
I»
t:I:'
::l.
Co
o/l
-
U\
-

<!-- page: book 116 / pdf 131 -->

<3
I <3 +1
c:
/
/
0.01 I-~~-+~~~~~~-----:,L-----I:.~-r'/~
/
/
/
/
o i"''--::..t-.:-=--"';~:l."":::/-:;;-::'?;::IIj- _ _'-'_ ...... "' .... /.7
/
/
/
/
/
/ --_/-------- /
- 0.01 !----r-~fl___o-L-~~~~~~ -+-~~----I
/
/
/
/
/
/
-0.01 o 0.01
Fig. 4.21. The normal modes of two nonidentical strings with resistive coupling. Solid
curves give the frequencies and dashed curves the line widths (Gough, 1981).
a resonance of the soundboard), the frequencies of the normal modes coalesce
over a region close to the crossover frequency, as shown in Fig. 4.20(b).
Outside this region, the modes are equally damped by the bridge impedance,
but inside this region, the damping of the normal modes approaches maximum
and minimum values at coincidence (Gough, 1981).
Additional cases are of interest. Figure 4.21 represents the case in which
the admittance of the coupling bridge is complex. Frequencies of the two
normal modes are given for several different phases of the coupling admittance.
Figure 4.22 represents the coupling of two nonidentical strings with resistive
coupling. The coupling still tends to pull the frequencies of the normal modes
together [as in Fig. 4.20(b)], but they coincide only when the unperturbed
frequencies are equal (Wl = w2 ). As w2 - wl -t 0, the damping of one mode
approaches zero, while the damping of the other mode increases toward
a maximum value.
Several interesting effects of strings coupled by a bridge are observed in
musical instruments. The compound decay curve for piano sound is a direct
result of coupling between unison strings. The initial decay is fast while the
strings vibrate in phase, but as they fall out of phase, a slower decay rate
characterizes the aftersound (Weinreich, 1977). A violin player can simulate
the effect of a vibrato on the lowest open string by placing a finger on the next
string at the position corresponding to an octave above the bowed string and
rocking the finger back and forth to vary the intensity ofthe octave harmonic
(Gough, 1981).

![Fig. 4.21](figures/fig-4-21.png)

<!-- page: book 117 / pdf 132 -->

S
I S
+1
c:
Fig. 4.22. The normal modes of a two-string system coupled by a bridge with a complex
impedance. The dotted curve represents the greatest reactance, the solid curve the least
(after Weinreich, 1977).
APPENDIX
A.t. Structural Dynamics and Frequency Response Functions
To determine the dynamical behavior of a structure in the laboratory, we
frequently apply a force F at some point (x, y, z) and determine the response
of the structure at the same point or some other point (x',y',z'). To describe
the response, we may measure displacement r, velocity v, or acceleration a. In
the simplest case, F, r, v, and a are in the same direction, so we speak of
F, x, v, and a. Some examples of methods used to measure these variables are
as follows:
F can be measured with a load cell or force transducer;
a can be measured with an accelerometer;
v can be measured with a phonograph cartridge and stylus or it can be
determined by integrating a; probing the near-field sound with a microphone provides a pretty good estimate of vat a point on a surface nearby;
and
x can be determined by holographic interferometry or by integrating v
or a.
From these measured variables, we can construct one or more frequency
response functions of interest. These include mobility (v/F), accelerance (a/F),

![Fig. 4.22](figures/fig-4-22.png)

<!-- page: book 118 / pdf 133 -->

.9
Compliance
Constant:
logf
(a)
Stiffness
Constant:
logf
(d)
- 6 dB/octave
-12 dB/octave
/]12 dB/octave
6 dB/octave
Mobility (Admittance)
Constant:
B. -1/,,,,,,
B,.=w/K
logf
(b)
Impedance
Constant
XrJI = rom
X. -K/w
logf
(e)
Accelerance
I Constant: /1 12 dB/octave
6 dB/octave Ol) .9 6 dB/octave
logf
(c)
Mass
Constant:
- 6 dB/octave -6 dB/octave
log f '1- 12 dB/octave
(f)
Fig. A4.1. Six examples offrequency response functions showing (a) compliance, (b) mobility, (c) accelerance, (d) stiffness, (e) impedance, and (f) dynamic mass as functions of frequency. Individual curves are drawn for single elements
having constants mass, resistance, and stiffness, respectively.
00
-
!'-
(j
o
o
Po
Eo
til
1

<!-- page: book 119 / pdf 134 -->

Frequency (Hz)
(a)
103 N/m ~ i
'" E
e
-60
10
Frequency (Hz)
(b)
~ - 20 10 kg ---""7""'1\ - --::,.£----1 I
e
10
Frequency (Hz)
(c)
100
100
Fig. A4.2. Three examples of frequency response functions of a lightly damped oscillator with a single degree offreedom (after Ewins, 1984).
compliance (x/F), impedance (F/v), dynamic mass (F/a), and stiffness (F/x).
The logarithmic minigraphs in Fig. A.4.1 illustrate how these relate to the
static parameters stiffness K, mass m, and resistance R. If (x, y, z) = (x', y', z'),
we use the prefix driving point (e.g., driving-point mobility); otherwise, we use
the prefix transfer.
Combining all three elements (mass, stiffness, and resistance) into an oscillator having a single degree of freedom with light damping leads to the
frequency response functions in Fig. A.4.2 (only three of the six functions
are shown). Note the ± 6 dB/octave slopes at high and low frequency in
the mobility plot, the -12 dB/octave slope in the compliance plot, and the
+ 12 dB/octave slope in the accelerance plot, consistent with Fig. A.4.1.
Figures A.4.1 and A.4.2 show logarithms of absolute values of the parameters
of interest and therefore are devoid of information about phase. To represent
the phase as well as magnitude of the frequency response function of interest,
a second graph is often added, as in Fig. A.4.3. At a resonance, the phase
changes by 1800 (0 to 1800 in the compliance plot, 900 to 2700 in the mobility
plot, or 1800 to 3600 in the accelerance plot), as indicated in Figs. 1.12 or 4.8.
Two other ways of indicating phase are shown in Figs. A.4.4 and A.4.5. In
Fig. A.4.4, the real and imaginary parts of the frequency response functions
are separately plotted as functions of frequency. In Fig. A.4.5, the imaginary

<!-- page: book 120 / pdf 135 -->

A
i J O~----~F~re-qu-e-nc~y~(H~Z-I------~IOO
"l~----11 i J 0
"lJ
Frequency (HzI 100
(al (bl
n O~----~F~re-qU-e-nC~y~(H~Z-I------~IOO
(el
Fig. A4.3. Plots of frequency response functions showing both magnitude and phase.
~ E
';' 3,----------------,
o I
'" 1S 0 I---=+I=~-----" /
1l
0:
~ -3L-______ ~ ______ ~
E' 0 20 40
8 Frequency (Hz)
~ (a)
';' 3
o O~------~--------~
r
on
oj
,g -5
"
~-10~ ______ ~ ______ ~
~ 0 20 40 c.. g Frequency (Hz)
U
~ I
g 0.5
'" 1S £ 0
:g - 0.5 L
O-------2
:c0
=----------:-:'
~ Frequency (Hz)
(b)
~ 0.5,-----------,
I
g
~ o~---~JTI(~~--~
,g
»
]-0.5 :,-0-~--2;;;;0;------4-;-!.0 o
~ Frequency (Hz)
~ I 50.----------------,
g
'" 1S 01------=~2==----4 1\
" u
0:
oj
~ - 500;;.----------,20:;0:--------4,.::0
u
..:: Frequency (Hz)
~ (c)
7 l00.-------~---------- g
~ 50
,g
1l O~------~------~
0:
oj
~ - 5°"O~-------2c-0---------,.J40
1:l ..:: Frequency (Hz)
Fig. A4.4. Real and imaginary parts of several frequency response functions: (a)
compliance, (b) mobility, and (c) accelerance.

![Fig. A4.3](figures/fig-4-a4-03.png)

![Fig. A4.4](figures/fig-4-a4-04.png)

<!-- page: book 121 / pdf 136 -->

1m 1m 1m
----::::.-+-=:::::-----Re
w ~----+----Re
-----=:::.......&....:::~-- Re
(a) (b) (c)
Fig. A4.5. Nyquist plots show real and imaginary parts of (a) compliance, (b) mobility,
and (c) accelerance.
part is plotted as a function of the real part, with frequency shown as a
parameter on the curve (Nyquist plots).
A.2. Modal Analysis
Modal analysis may be defined as the process of describing the dynamic
properties of an elastic structure in terms of its normal modes of vibration.
Many papers have appeared recently describing the application of modal
analysis to a wide range of structures from fresh apples to large aircraft. Papers
on modal analysis generally deal with either mathematical modal analysis or
modal testing.
In mathematical modal analysis, one attempts to uncouple the structural
equations of motion by means of some suitable transformation, so that the
uncoupled equations can be solved. The frequency response of the structure
can then be found by summing the respective modal responses in accordance
with their degree of participation in the structural motion.
In experimental modal testing, one excites the structure at one or more
points and determines the response at one or more points. From these sets of
data, the natural frequencies (eigenfrequencies), mode shapes (eigenfunctions),
and damping parameters are determined, often by the use of multidimensional
curve-fitting routines on a digital computer. In fact it is the availability of
digital computers and sophisticated software that accounts for the growing
popularity of modal analysis.
Modal testing may be done with sinusoidal, random, pseudorandom, or
impulsive excitation. In the case of sinusoidal excitation, the force may be
applied at a single point or at several locations. The response may be measured
mechanically (with accelerometers or velocity sensors), optically, or indirectly
by observing the radiated sound field. Several good reviews of modal testing
with impact excitation have appeared in the literature (Ewins, 1984; Allemang
and Brown, 1987; Ramsey, 1975/1976; Marshall, 1986; Halvorsen and Brown,

![Fig. A4.5](figures/fig-4-a4-05.png)

<!-- page: book 122 / pdf 137 -->

1977), and this technique has been applied to violins (Marshall, 1985; Jansson
et aI., 1986), pianos (Suzuki, 1986; Kindel and Wang, 1987), guitars (Popp et
aI., 1985), handbells (Hansen and Rossing, 1986), steel drums (Hansen and
Rossing, 1987), and other musical instruments.
In modal testing with impact excitation, an accelerometer is typically
attached to the structure at some key point and the structure is tapped at
a number of points on a grid with a hammer having a force transducer or
load cell. Each force and acceleration waveform is Fourier transformed, and
a transfer function H (w) is calculated. If a force is applied at i and the response
is measured at j, the transfer function Hij(w) gives the best estimate of the
frequency response function
H..(w) = S;*(w)Siw) = G;j
1] S;*(w)S;(w) G;;'
where S;*(w) is the complex conjugate of the force spectrum S;(w), G;; is the
power spectrum of the exciting force, and Gij is the cross spectrum of the force
and response.
Several different algorithms may be used to extract the modal parameters
from the measured frequency response functions. Single-degree-of-freedom
methods include a "peak picking" method, which uses the imaginary (quadrature) component of the response function as the modal coordinate, and a
"circle fit" method, which fits the best circle to the data in the Argand plane
[whose coordinates are the real and imaginary parts of the response function,
as in the Nyquist plot in Fig. A.4.5(a)]. Multidegree-of-freedom methods
generally use a least-squares method to select the modal parameters that
minimize the differences between the measured frequency response function
and the function found by summing the contribution from the individual
modes. Still other methods, such as the complex exponential method and the
Ibrahim method, do the curve fitting in the time domain (Ewins, 1984).
A.3. Finite Element Analysis
The finite element method is a powerful numerical analysis method that can
be used to calculate the vibrational modes of elastic structures. The method
assumes that a structure or system can be modeled by an assemblage of
building blocks (called elements) connected only at discrete points (called
nodes). A complex structure is often divided into a number of familiar substructures, such as plates, beams, shells, and lumped masses.
This concept of modeling a system as a collection of discrete points was
introduced by Courant (1943). His suggestion, that the Rayleigh-Ritz approach
using an assumed response function for the system could be applied to triangular elements, became the mathematical basis for finite element analysis.
The actual finite element terminology was later introduced by Clough (1960)
and others. Clough's method became widely adopted because digital computers were available to perform the complex numerical calculations.

<!-- page: book 123 / pdf 138 -->

Finite element analysis is essentially an extension of matrix structural
analysis methods that have been applied to beams and trusses for some time.
This analysis is based on a set of equations of the form
(u)(K) = (F),
where (u) is a displacement vector, (F) is a force vector, and (K) is the stiffness
matrix in which a typical element Kij gives the force Fi at the ith node due
to a unit displacement uj at the jth node.
General purpose finite element codes, such as NASTRAN, ANSYS, SAP,
and ADINA, include routines for solving the equations of motion in matrix
form.
(M)(u) + (R)(u) + (K)(u) = (F) cos(wt + ')'),
where (M), (R), and (K) are the mass, damping and stiffness matrices. Smaller
programs adapted from these large, general purpose systems have made it
possible to apply finite element methods to structures of modest size using
microcomputers.
To improve the efficiency of finite element calculations, so-called "eigenvalue economizer" routines are often used. These routines reduce the size of
the dynamical matrix by condensing it around master nodes (Rieger, 1986).
Guidance in the selection of such nodes can often be obtained from the results
of modal testing. In this and others ways, modal analysis and finite element
analysis have become complementary methods for studying the dynamical
behavior of large and small structures, including musical instruments.
References
Allemang, R.J., and Brown, D.L. (1987). Experimental modal analysis. In "Handbook
of Experimental Mechanics" (A.S. Kabayashi ed.). Prentice-Hall, Englewood
Cliffs, New Jersey.
Clough, R.W. (1960). The finite method in plane stress analysis. Proc. 2nd ASCE Conf
on Electronic Computation, Pittsburgh, Pennsylvania.
Courant, R. (1943). Variational methods for the solution of problems of equilibrium
and vibrations. Bull. Am. Math. Soc. 49,1.
Ewins, D.J. (1984). "Modal Testing: Theory and Practice." Research Studies Press,
Letchworth, England.
French, A.P. (1971) "Vibrations and Waves," W.W. Norton, New York.
Gough, C.E. (1981). The theory of string resonances on musical instruments. Acustica
49, 124-141.
Halvorsen, W.G., and Brown, D.L. (1977). Impulse techniques for structural frequency
response testing. Sound and Vibration 11 (11), 8-21.
Hansen, UJ., and Rossing, T.D. (1986). Modal analysis of a handbell (abstract). J.
Acoust. Soc. Am. 79, S92.
Hansen, V.J., and Rossing, T.D. (1987). Modal analysis of a Caribbean steel drum
(abstract). J. Acoust. Soc. Am. 82, 868.
Jacobson, L.8., and Ayre, R.8. (1958). "Engineering Vibrations." McGraw-Hill, New
York.

<!-- page: book 124 / pdf 139 -->

Jansson, E., Bork, I., and Meyer, J. (1986). Investigation into the acoustical properties
of the violin. Acustica 62, 1-15.
Kindel, 1. and Wang, I. (1987), Modal analysis and finite element analysis of a piano
soundboard, Proc. 5th Int'l Conf. on Modal Analysis (I MAC), 1545-1549.
Marshall, KD. (1986). Modal analysis of a violin. J. Acoust. Soc. Am. 77, 695-709.
Marshall, KD. (1987). Modal analysis: A primer on theory and practice. J. Catgut
Acoust. Soc. 46, 7-17.
Popp, 1., Hansen, u., Rossing. T.D., and Strong, W.Y. (1985). Modal analysis of
classical and folk guitars (abstract). J. Acoust. Soc. Am. 77, S45.
Ramsey, KA. (1975/1976). Effective measurements for structural dynamics testing.
Sound and Vibration 9 (11), 24-34; 10 (4), 18-31.
Rieger, N.F. (1986). The relationship between finite element analysis and modal analysis.
Sound and Vibration 20 (1), 20-31.
Suzuki, H. (1986). Vibration and sound radiation of a piano soundboard. J. Acoust.
Soc. Am. 80,1573-1582.
Weinreich, G. (1977). Coupled piano strings. J. Acoust. Soc. Am. 62, 1474-1784.
