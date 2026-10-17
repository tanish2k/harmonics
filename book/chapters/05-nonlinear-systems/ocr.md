---
chapter: 5
title: "Nonlinear Systems"
book_pages: 125-136
pdf_pages: 140-151
stage: 1-ocr
note: Raw OCR text layer. Prose is reliable; equations and symbols are not.
---

# Chapter 5. Nonlinear Systems

<!-- page: book 125 / pdf 140 -->

CHAPTER 5
Nonlinear Systems
Many of the mechanical elements comprising a musical instrument behave
approximately as linear systems. By this we mean that the acoustic output is
a linear function of the mechanical input, so that the output obtained from
two inputs applied simultaneously is just the sum of the outputs that would
be obtained if they were applied separately. For this statement to be true for
the instrument as a whole, it must also be true for all its parts, so that
deflections must be proportional to applied forces, flows to applied pressures,
and so on. Mathematically, this property is reflected in the requirement that
the differential equations describing the behavior ofthe system are also linear,
in the sense that the dependent variable occurs only to the first power. An
example is the equation for the displacement y of a simple harmonic oscillator
under the action of an applied force F(t):
d2 y dy
m dt2 + R dt + Ky = F(t), (5.1)
where m, R, and K are respectively the mass, damping coefficient, and spring
coefficient, all of which are taken to be constants. Then, if Yl (t) is the solution
for F(t) = F1(t), and Y2(t) that for F(t) = F2(t), the solution for F = Fl + F2
will be Y = Yl + h.
A little consideration shows, of course, that this description must be an oversimplification (Beyer, 1974). Mass is indeed conserved (apart from relativistic
effects), but spring coefficients cannot remain constant when displacements
approach the original dimensions of the system, nor can we expect damping
behavior to remain unchanged when turbulence or other complicated effects
intervene. It is therefore important to know how to treat such nonlinearities
mathematically so that we can make use of these techniques when we come
to examine the behavior of real musical instruments. Mathematically, the
problem is one of solving equations like Eq. (5.1) when at least one of the
coefficients m, R, or K depends on the dependent variable y. In interesting
practical cases, we will nearly always be concerned with small deviations from
linearity, so that these coefficients can be expanded as rapidly convergent

<!-- page: book 126 / pdf 141 -->

power series in y or dy/dt, provided y is small compared with the dimensions
of the system.
One sort of problem exemplified by Eq. (5.1) is a percussion instrument or
a plucked string instrument in which the forcing function F(t) is external, of
limited duration, and given quite explicitly. The behavior of such impulsively
excited oscillators or resonators is relatively simple, as we shall see presently.
More complex, more interesting, and inherently more nonlinear is the
situation encountered in steady-tone instruments, such as bowed strings or
windblown pipes. Here, the forcing function F(t) consists of a steady external
part (the bow velocity or the blowing pressure) whose effect on the system is
somehow determined by the existing amplitude of the oscillation. Thus, for
example, the force between a bow and a string depends upon their relative
velocities, while the flow through a reed valve depends upon the pressure
difference across it. In this case, Eq. (5.1) is generalized to
d2y dy ( dy ) mdt2 +Rdt +Ky=F y'dt,t , (5.2)
where again m, R, and K may be weak functions of y. For such a system, as
we shall see presently, the whole behavior depends quite crucially upon the
various nonlinearities present in the coefficients and in the function F.
5.1. A General Method of Solution
The systems we shall meet in musical instruments will ultimately prove to be
much more complex than described by an equation like Eq. (5.2) since musical
oscillators such as strings, plates or air columns generally have infinitely many
possible vibrational modes rather than just a single one, but we can learn
a great deal as a necessary preliminary by studying the nonlinear oscillator
described by Eq. (5.2). In fact, musical instruments generally consist of a nearly
linear resonator, the string, plate, or air column, described by the left-hand
side ofEq. (5.2), excited by a generator F, which has quite nonlinear behavior.
The nonlinearity in F is crucial to the description of the system.
For convenience of notation, we rewrite Eq. (5.2) in the form
ji + w~y = g(y, y, t), (5.3)
where a dot signifies d/dt, Wo is the resonant frequency,
_ (K)1/2 Wo - , m
(5.4)
and
F-Ry 9 = =1 - 211.Y,
m
(5.5)
where we have written 1 = F /m and 211. = R/m.

<!-- page: book 127 / pdf 142 -->

If the damping, nonlinearity, and driving force on the system are all small,
so that g ~ 0 in Eq. (5.3), then the solution has the sinusoidal form
y(t) = a sin(wot + ¢J), (5.6)
where a is the amplitude and ¢J is the phase of the oscillation. If g is not
identically zero but is small compared with the terms on the left side of
Eq. (5.3), then it is reasonable to suppose that the true solution may have
a form like
y(t) = a(t)sin[wot + ¢J(t)], (5.7)
where a and ¢J are both slowly varying functions of time. Now from Eq. (5.7),
it is clear that
y = asin(wot + ¢J) + a(wo + ~)cos(wot + ¢J). (5.8)
This is a rather complicated expression, and it is clear that a given behavior
of y and y as functions of time could be described in several ways depending
on how this functional dependence was partitioned between a and ~. There is
a great simplification if we can arrange matters so that
(5.9)
which requires that
asin(wot + ¢J) + a~cos(wot + ¢J) = o. (5.10)
If we assume Eq. (5.10) to have been satisfied and substitute Eqs. (5.7) and (5.9)
into Eq. (5.3), then we find
(5.11)
Since Eqs. (5.10) and (5.11) must be satisfied simultaneously, we can solve for
a and ~ to obtain
and
a = JLcos(wot + ¢J),
Wo
. g. ¢J = --sm(wot + ¢J),
awo
where g is written in terms of y and y given by Eqs. (5.7) and (5.9).
(5.12)
(5.13)
The essence of the approximation is now to neglect all terms in Eqs. (5.12)
and (5.13) except those that vary slowly in comparison with woo The resulting
trends are then denoted by <ci) and <h, respectively. When Eqs. (5.12) and
(5.13) are substituted back into Eq. (5.7), we find that the effective frequency
at a given time tis Wo + <h, and the amplitude is
a(t) = a(to) + It <ci) dt. to
(5.14)
Within this approximation, it is thus possible to calculate the entire behavior

<!-- page: book 128 / pdf 143 -->

ofthe system once its initial state is known. We shall use this formalism quite
extensively in our later discussion.
5.2. Illustrative Examples
If this approach is to be convincing, then it is necessary, of course, that it
reproduce, with adequate accuracy, the standard results for simple cases. To
see that this does happen without undue labor, let us examine a few typical
examples.
First, consider the simple damped system with no external forcing. For this
case, in Eq. (S.5), 1 = 0 and g = -2aY. Thus, from Eq. (S.12), <d) = -aa,
while from Eq. (S.13), <h = O. The solution is therefore
(S.lS)
which is in adequate agreement with the exact solution, provided a « wo0
Next, take the case of a damped harmonic oscillator driven at some
frequency w that is close to its reSOnance. Here,
g = Isinwt - 2ay,
so that, from Eqs. (S.12) and (S.13),
and
<d) = 21 sin[(w - wo)t - ¢] - aa,
Wo
. 1 <¢) = ---cos[(w - wo)t - ¢]. 2awo
(S.16)
(S.17)
(S.18)
The actual motion of the system clearly depends upon the amplitude and
phase of its initial state, but the important thing to check is the final steady
state as t -+ 00. If <h is to be constant, then from Eq. (S.18), we must have
so that
. 1
<¢) = --2 -cos¢o·
awo
The requirement that Eqs. (S.19) and (S.20) be consistent gives
2awo(w - wo)
1 cos¢o =
(S.19)
(S.20)
(S.21)
so that the oscillator vibrates with frequency Wo + <h = w, in synchronism
with the external force. The steady amplitude for which <d) = 0 is given by
Eq.(S.17)as
1 . A. a = ---Sln'l'O' 2awo
(S.22)

<!-- page: book 129 / pdf 144 -->

or, using Eq. (5.21),
f [ 4a2wMw - WO)2 J1 /
2 lal = -- 1 - ----=-~-""""--'--- 2awo f2
~ L[l _ (w - wofJ,
2awo 2a2 (5.23)
which is the response near the top of a normal resonance curve. The phase
difference rPo between the force and the resulting displacement is also correctly
given, being - 90° at resonance (as shown in Fig. 1.12).
The method set out in Section 5.1 is called, for obvious reasons, the method
of slowly varying parameters (Van der Pol, 1934; Bogoliubov and Mitropolsky,
1961; and Morse and Ingard, 1968). In nearly all cases, it allows us to calculate
the entire time evolution of the system from a given initial state simply by
integrating Eqs. (5.17) and (5.18), a procedure that must generally be carried
out numerically. The results again agree quite closely with the exact solutions,
where these can be obtained, subject only to the restrictions that w is close to
Wo and that small terms of higher frequency are neglected in the solution.
The method can also be used in an obvious way to follow the behavior
of nonlinear oscillators. A simple example is the case in which the spring
parameter K of the oscillator gets progressively stiffer or weaker as the
displacement y increases, for example, as K ~ K + f3my2. This example was
treated by a different method in Chapter 1. Referring now to Eqs. (5.3)-(5.5),
we find that
g = f(t) - 2ay - f3y2. (5.24)
The resulting form of Eq. (5.3) is known as Duffing's equation. Some of its
more interesting properties have been discussed by Prosperetti (1976) and by
Ueda (1979). This expression [Eq. (5.24)J can be simply inserted in the < ... )
forms of Eqs. (5.12) and (5.13), and these equations integrated to give the
behavior.
If f(t) is a sinusoidal excitation offrequency w, then we can readily calculate
the steady response curve of the oscillator. Two cases were shown in Fig. 1.22,
that for f3 = him> 0, which corresponds to a spring that hardens with increasing amplitude, and that for f3 = him < 0, which corresponds to a softening
spring. The overhanging part of the curve represents an unstable situation and
the oscillator exhibits amplitude transitions with hysteresis, as shown by the
broken lines in Fig. 5.1. These transitions are given by integration ofEqs. (5.17)
and (5.18).
It is useful at this stage to recall the treatment of Duffing's equation given
in Chapter 1. The solution given by Eqs. (1.79) and (1.80) similarly describes
the steady-state resonance curve of Fig. 5.1, or the earlier Fig. 1.22, and indeed
gives information about the third harmonic as well. Our present method,
however, allows us, in addition, to calculate the approach to the steady state
or to follow other time-varying phenomena. If f(t) is zero after an initial
impulsive supply of energy, for example, then the equations show that, as the
amplitude decays toward zero in a more or less exponential manner, the

<!-- page: book 130 / pdf 145 -->

~ r---------------~--------~~~~~
B "-
1
-<
I
'"
P<O
- - ---
Frequency
Fig. 5.1. The steady frequency response of a nonlinear oscillator of the Duffing type
excited by an external sinusoidal force. The dotted curves show the response for a
smaller exciting force, while the vertical broken lines show transitions as the frequency
is swept with a constant exciting force.
frequency glides from its large-amplitude value toward its limiting smallamplitude value along the spine of the curve.
5.3. The Self-Excited Oscillator
Of particular interest in musical instruments, and indeed in many fields of
electronic technology as well, is an oscillator that is arranged so as to modulate
some external steady flow of air, electricity, or some other quantity, with
a part of the resulting modulated flow then being fed back in an appropriate
phase to excite the oscillator. The system equation has the general form
ji + m~y = g(y, y), (5.25)
where the form of g depends on the arrangement of the system, and the
magnitude of g is related to the magnitude of the external force, which provides
energy to drive the oscillator.

![Fig. 5.1](figures/fig-5-01.png)

<!-- page: book 131 / pdf 146 -->

The best known case is the Van der Pol (1934) oscillator, for which
g = ya(1 - y). (5.26)
Inserting this into Eq. (5.3), we see that the damping of the oscillator is negative for y < 1 and positive for y > 1. Oscillations of small amplitude thus
tend to grow, while oscillations of large amplitude are damped. There is a stable
oscillation regime or "limit cycle" of amplitude a = 2 for which the energy
losses when y > 1 just balance the energy gains when y < 1. The oscillations
are fairly closely sinusoidal, provided a is not very much greater than unity
but, of course, there is some admixture of higher odd harmonics.
The behavior of a Van der Pol oscillator and indeed of other similar selfexcited systems is well encompassed by our formalism, and simple insertion
of the appropriate form of g(y,y) into the < ... > forms of Eqs. (5.12) and (5.13)
provides a prescription from which the development of the system can be
calculated. Discussion of specific cases will be left until the underlying physical
systems have been introduced, but a few general comments are in order. The
most important are the observations that the quiescent state y = 0 is always
a possible solution, but that this state is unstable to small fluctuations by, by,
if the part of g(by, by) in phase with by is positive. If this is true, then such
fluctuations will lead to growth of the displacement y. The second important
set of generalizations inquires whether or not the oscillation settles into
a stable limit cycle. This depends on the detail of the nonlinearity and thus
upon the physics of the system. Clearly, all musically useful systems do settle
to a stable cycle of nonzero amplitude.
5.4. Multimode Systems
All real systems of finite extent have an infinite number of possible vibration
modes and, in musically useful resonators, these modes are generally nearly
linear in behavior and have well-separated characteristic frequencies, often in
nearly harmonic relationship. This does not mean that musical oscillating
systems are nearly linear, but rather that such systems usually consist of
a nearly linear multimode resonator excited by some nonlinear feedback
mechanism.
Suppose that the equation describing wavelike propagation in the oscillator
has the form
(5.27)
where !l' is some linear differential operator typically involving V2 or V4•
If we separate variables by writing solutions to this equation as products
of spatial functions and a time variation like sin mt, then the eigenvalue
equation is
(5.28)
where the eigenfrequencies m" are determined from the requirement that the

<!-- page: book 132 / pdf 147 -->

eigenfunctions IjJn should satisfy appropriate boundary conditions, usually
IjJn = 0 or VljJn = 0, at the surfaces of the resonator.
If we extend Eq. (5.27) to include on the right side a force of unit magnitude
(in appropriate units) and frequency ro applied at the point ro then this
equation becomes
(5.29)
where t5(r - ro) is the Dirac delta function, and we have written IjJ as
G,)r, ro), which is the Green function for the system at frequency ro, taken to
obey the same boundary conditions as do the IjJn. If we assume that GOJ can be
expanded as
n
and substitute this into Eq. (5.29), then, using Eq. (5.28),
L an(ro; - ro2 )ljJn(r) = t5(r - ro)· n
(5.30)
(5.31)
If we multiply both sides by IjJn(r) and integrate over the whole volume of the
resonator using the usual orthonormality condition
f IjJn(r)ljJm(r) dr = t5nm, (5.32)
then we find an expression for an that, substituted back into Eq. (5.30), gives
(5.33)
Clearly, this Green function has simple poles at ro = ± ron' where the ron are
the resonance frequencies ofthe system.
Since the resonator system is assumed to be linear, and since G(r, ro) is the
response caused by a force of unit magnitude and frequency ro applied at r,
we can write the general response 'I' to a set of forces of different frequencies
ro and phases () and distributed over the resonator like the functions FOJ(r)
as the simple sum
'P(r, t) = ~ [f GOJ(r, ro)FOJ(ro) droJ sin (rot + (). (5.34)
This formulation does not include damping. It could be included as an
extension to the linear theory and has the effect of moving the poles of GOJ
slightly off the real axis, but it is more conveniently incorporated along with
nonlinear effects at a later stage.
The essential feature of Eq. (5.34) for our present purpose is expressed
by Eq. (5.33), which shows that the mode IjJn with frequency ron is excited
principally by force components with frequency ro lying close to ron. Indeed,
if we write the excitation of this nth mode in the form
(5.35)

<!-- page: book 133 / pdf 148 -->

when it is being driven at frequency m by a force Fw(ro) applied at the point
ro, then Eqs. (5.33) and (5.34) are equivalent to the sum of the results from
the set of differential equations:
jill + m;y" = L Fw sin(mt + Ow)· (5.36) w
If we retain in Eq. (5.36) only those force components Fw with frequencies
near m", then we can apply the method of slowly varying parameters as
developed previously for a simple oscillator. The forcing term on the right side
can be written to include the damping term - 2otlly" and, in a general situation,
it will contain driving forces with frequencies near m" derived from nonlinear
terms involving many of the other modes of the system. In general, therefore,
Eq. (5.36) has the form
(5.37)
and we omit from gIl' as explicitly evaluated, all terms except those for which
the frequency is close to m".
Equation (5.37) is a shorthand way of writing an infinite set of coupled
differential equations, one for each of the modes m". In practice, however, the
very high frequency modes will have small excitation amplitudes, so that the
system can be reduced to a finite and indeed relatively small set of N coupled
equations describing those modes that are appreciably excited. Each of these
equations can be manipulated to give (an) and (~,,), and the resulting 2N
equations can be easily integrated numerically to define the behavior of the
system.
Clearly, the linear physics of a musical system resides in the study of the
modes t/ln and their characteristic frequencies m", while the nonlinear physics
involves elucidation ofthe coupling functions gn. Both these matters are quite
specific to individual systems, so we will not consider particular examples at
this stage of our discussion.
As with simple oscillators, so multimode systems can be divided into those
that are purely dissipative and can be excited only by an impulsive or timevarying external force, and those that are self-exciting with only a steady
external supply of energy. Gongs are typical examples of the former class and
can exhibit many interesting phenomena as energy is passed back and forth
between the modes by the agency of the nonlinear coupling terms gn. Musical
instruments producing steady tones, such as winds or bowed strings, belong
to the second class.
5.5. Mode Locking in Self-Excited Systems
For many musical resonators, such as stretched strings or air columns in pipes,
the normal mode frequencies are very nearly, but not quite, in integral ratio.
Precisely harmonic systems do not exist. Now, if the coupling function gn in

<!-- page: book 134 / pdf 149 -->

Eq. (5.37) is linear or has no nonlinear terms involving combinations of
different modes, then the system becomes essentially uncoupled and each
mode takes on an excitation frequency close to its natural frequency Wn' These
frequencies are never precisely in integer ratios, so the resulting total excitation
has a nonrepeating waveform.
Sustained tones from real musical instruments do, however, have precisely
repeating waveforms, apart from deliberate vibrato effects, and so their individual modes must be somehow locked into precise frequency and phase
relationships despite the inharmonicities of the natural resonances. It is
important to see how this is accomplished (Fletcher, 1978).
Consider a system for which just two modes are appreciably excited by the
feedback mechanism and suppose that their natural frequencies Wn and wm are
related approximately, but not exactly, as the ratio of the two small integers
nand m:
(5.38)
Now, from Eq. (5.38), the leading nonlinear term by which mode m can provide
a driving force at nearly the frequency of mode n involves the amplitudes
an and am in the form a;:'a:;,-l. Similarly, mode n can influence mode m in
proportion to a:;'a;:'-l. The coefficients of these terms depend upon the Taylor
expansion of the nonlinear driving functions gn and gm' respectively, and
generally decrease sharply as nand m increase. These two functions will be of
the same general form but may differ in detail. The directions in which the
frequencies of modes m and n are pushed by their <~> terms in Eq. (5.13) will
depend upon the combinations of phase angles rPn and rPm involved, and these
will vary rapidly if the two modes are not locked together. Once locking
occurs, however, this represents a stable situation. This argument can be
generalized to the case of more than two interacting modes.
The conditions favoring mode locking are thus that the inharmonicity of
the modes not be too great, that the integers nand m linking the modes be as
small as possible, that the mode amplitudes be large, and that the nonlinearity
of the coupling function be as large as possible. When these conditions are
fulfilled, then all modes contributing to an instrumental sound will rapidly
settle down to give a phase and frequency locked repetitive waveform. This
situation is specially favored when one of the dominant modes excited by
the feedback mechanism is the fundamental, for then m = 1 and the integer
combination is as simple as possible.
Conversely, the conditions favoring nonlocking of modes and thus the
production of complex multi phonic effects are great mode inharmonicity
(often produced by peculiar venting arrangements in wind instruments), a
low excitation level, and preferential excitation of modes other than the
fundamental. The complexity of the possible variations on this theme makes
it desirable to consider it in the context of particular instruments. We shall
therefore return to make use of this discussion and of the more precise
analytical results derived in this section at several stages in our treatment of
musical instruments.

<!-- page: book 135 / pdf 150 -->

References
Beyer, R.T. (1974). "Nonlinear Acoustics," pp. 60-90. U.S. Naval Sea Systems
Command.
Bogoliubov, N.N., and Mitropolsky, Y.A. (1961). "Asymptotic Methods in the Theory
of Non-linear Oscillations." Hindustan, New Delhi, and Gordon & Breach,
New York.
Fletcher, N.H. (1978). Mode locking in nonlinearly excited inharmonic musical oscillators. J. Acoust. Soc. Am. 64,1566-1569.
Morse, P.M., and Ingard, K.U. (1968). "Theoretical Acoustics," pp. 828-882. McGrawHill, New York. Reprinted 1986, Princeton Univ. Press, Princeton, New Jersey.
Prosperetti, A. (1976). Subharmonics and ultraharmonics in the forced oscillations of
weakly nonlinear systems. Am. J. Phys. 44, 548-554.
Ueda, Y. (1979). Randomly transitional phenomena in the system governed by Dulling's
equation. J. Statistical Phys. 20, 181-196.
Van der Pol, B. (1934). The nonlinear theory of electric oscillations. Proc. 1.R.E. 22,
1051-1086.

<!-- page: book 136 / pdf 151 -->

Part II
Sound Waves
