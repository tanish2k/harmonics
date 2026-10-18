---
chapter: 5
title: "Nonlinear Systems"
part: 1
book_pages: 125-136
pdf_pages: 140-150
stage: 2-transcribed
source_sha256: b784c3251102bead11f39a30a506441eb8833bd00c4e4b3628c22d60d9833675
generated_by: uv run harmonics-ingest assemble (edit pages/*.md, not this file)
---

<!-- page: book 125 / pdf 140 -->

# Chapter 5. Nonlinear Systems
Many of the mechanical elements comprising a musical instrument behave approximately as linear systems. By this we mean that the acoustic output is a linear function of the mechanical input, so that the output obtained from two inputs applied simultaneously is just the sum of the outputs that would be obtained if they were applied separately. For this statement to be true for the instrument as a whole, it must also be true for all its parts, so that deflections must be proportional to applied forces, flows to applied pressures, and so on. Mathematically, this property is reflected in the requirement that the differential equations describing the behavior of the system are also linear, in the sense that the dependent variable occurs only to the first power. An example is the equation for the displacement $y$ of a simple harmonic oscillator under the action of an applied force $F(t)$:

$$
m \frac{d^2 y}{d t^2} + R \frac{d y}{d t} + K y = F (t),
\tag{5.1}
$$

where $m, R$, and $K$ are respectively the mass, damping coefficient, and spring coefficient, all of which are taken to be constants. Then, if $y_1(t)$ is the solution for $F(t) = F_1(t)$, and $y_2(t)$ that for $F(t) = F_2(t)$, the solution for $F = F_1 + F_2$ will be $y = y_1 + y_2$.

A little consideration shows, of course, that this description must be an oversimplification (Beyer, 1974). Mass is indeed conserved (apart from relativistic effects), but spring coefficients cannot remain constant when displacements approach the original dimensions of the system, nor can we expect damping behavior to remain unchanged when turbulence or other complicated effects intervene. It is therefore important to know how to treat such nonlinearities mathematically so that we can make use of these techniques when we come to examine the behavior of real musical instruments. Mathematically, the problem is one of solving equations like Eq. (5.1) when at least one of the coefficients $m$, $R$, or $K$ depends on the dependent variable $y$. In interesting practical cases, we will nearly always be concerned with small deviations from linearity, so that these coefficients can be expanded as rapidly convergent <!-- page: book 126 / pdf 141 --> power series in $y$ or $dy / dt$, provided $y$ is small compared with the dimensions of the system.

One sort of problem exemplified by Eq. (5.1) is a percussion instrument or a plucked string instrument in which the forcing function $F(t)$ is external, of limited duration, and given quite explicitly. The behavior of such impulsively excited oscillators or resonators is relatively simple, as we shall see presently.

More complex, more interesting, and inherently more nonlinear is the situation encountered in steady-tone instruments, such as bowed strings or windblown pipes. Here, the forcing function $F(t)$ consists of a steady external part (the bow velocity or the blowing pressure) whose effect on the system is somehow determined by the existing amplitude of the oscillation. Thus, for example, the force between a bow and a string depends upon their relative velocities, while the flow through a reed valve depends upon the pressure difference across it. In this case, Eq. (5.1) is generalized to

$$
m \frac{d^2 y}{d t^2} + R \frac{d y}{d t} + K y = F \left(y, \frac{d y}{d t}, t\right),
\tag{5.2}
$$

where again $m, R$, and $K$ may be weak functions of $y$. For such a system, as we shall see presently, the whole behavior depends quite crucially upon the various nonlinearities present in the coefficients and in the function $F$.

## 5.1. A General Method of Solution

The systems we shall meet in musical instruments will ultimately prove to be much more complex than described by an equation like Eq. (5.2) since musical oscillators such as strings, plates or air columns generally have infinitely many possible vibrational modes rather than just a single one, but we can learn a great deal as a necessary preliminary by studying the nonlinear oscillator described by Eq. (5.2). In fact, musical instruments generally consist of a nearly linear resonator, the string, plate, or air column, described by the left-hand side of Eq. (5.2), excited by a generator F, which has quite nonlinear behavior. The nonlinearity in F is crucial to the description of the system.

For convenience of notation, we rewrite Eq. (5.2) in the form

$$
\ddot{y} + \omega_0^2 y = g (y, \dot{y}, t),
\tag{5.3}
$$

where a dot signifies $d / dt$, $\omega_0$ is the resonant frequency,

$$
\omega_0 = \left(\frac{K}{m}\right)^{1 / 2},
\tag{5.4}
$$

and

$$
g = \frac{F - R \dot{y}}{m} \equiv f - 2 \alpha \dot{y},
\tag{5.5}
$$

where we have written $f \equiv F / m$ and $2\alpha \equiv R / m$.

<!-- page: book 127 / pdf 142 -->

If the damping, nonlinearity, and driving force on the system are all small, so that $g \to 0$ in Eq. (5.3), then the solution has the sinusoidal form

$$
y (t) = a \sin(\omega_0 t + \phi),
\tag{5.6}
$$

where $a$ is the amplitude and $\phi$ is the phase of the oscillation. If $g$ is not identically zero but is small compared with the terms on the left side of Eq. (5.3), then it is reasonable to suppose that the true solution may have a form like

$$
y (t) = a (t) \sin[ \omega_0 t + \phi(t) ],
\tag{5.7}
$$

where $a$ and $\phi$ are both slowly varying functions of time. Now from Eq. (5.7), it is clear that

$$
\dot{y} = \dot{a} \sin(\omega_0 t + \phi) + a (\omega_0 + \dot{\phi}) \cos(\omega_0 t + \phi).
\tag{5.8}
$$

This is a rather complicated expression, and it is clear that a given behavior of y and $\dot{y}$ as functions of time could be described in several ways depending on how this functional dependence was partitioned between $\dot{a}$ and $\dot{\phi}$ . There is a great simplification if we can arrange matters so that

$$
\dot{y} = a \omega_0 \cos(\omega_0 t + \phi),
\tag{5.9}
$$

which requires that

$$
\dot{a} \sin(\omega_0 t + \phi) + a \dot{\phi} \cos(\omega_0 t + \phi) = 0.
\tag{5.10}
$$

If we assume Eq. (5.10) to have been satisfied and substitute Eqs. (5.7) and (5.9) into Eq. (5.3), then we find

$$
\dot{a} \omega_0 \cos(\omega_0 t + \phi) - a \omega_0 \dot{\phi} \sin(\omega_0 t + \phi) = g.
\tag{5.11}
$$

Since Eqs. (5.10) and (5.11) must be satisfied simultaneously, we can solve for $\dot{a}$ and $\dot{\phi}$ to obtain

$$
\dot{a} = \frac{g}{\omega_0} \cos(\omega_0 t + \phi),
\tag{5.12}
$$

and

$$
\dot{\phi} = - \frac{g}{a \omega_0} \sin(\omega_0 t + \phi),
\tag{5.13}
$$

where $g$ is written in terms of $y$ and $\dot{y}$ given by Eqs. (5.7) and (5.9).

The essence of the approximation is now to neglect all terms in Eqs. (5.12) and (5.13) except those that vary slowly in comparison with $\omega_0$. The resulting trends are then denoted by $\langle \dot{a} \rangle$ and $\langle \dot{\phi} \rangle$, respectively. When Eqs. (5.12) and (5.13) are substituted back into Eq. (5.7), we find that the effective frequency at a given time $t$ is $\omega_0 + \langle \dot{\phi} \rangle$, and the amplitude is

$$
a (t) = a (t_0) + \int_{t_0}^t \langle \dot{a} \rangle d t.
\tag{5.14}
$$
<!-- note: spurious left bar removed (no bar in print) -->

Within this approximation, it is thus possible to calculate the entire behavior <!-- page: book 128 / pdf 143 --> of the system once its initial state is known. We shall use this formalism quite extensively in our later discussion.

## 5.2. Illustrative Examples

If this approach is to be convincing, then it is necessary, of course, that it reproduce, with adequate accuracy, the standard results for simple cases. To see that this does happen without undue labor, let us examine a few typical examples.

First, consider the simple damped system with no external forcing. For this case, in Eq. (5.5), $f = 0$ and $g = -2\alpha \dot{y}$. Thus, from Eq. (5.12), $\langle \dot{a} \rangle = -\alpha a$, while from Eq. (5.13), $\langle \dot{\phi} \rangle = 0$. The solution is therefore

$$
a (t) \approx a (t_0) e^{- \alpha(t - t_0)} \sin(\omega_0 t + \phi_0),
\tag{5.15}
$$
<!-- note: as printed: the left side a(t) stands for the displacement y(t), because the right side includes the sine factor -->

which is in adequate agreement with the exact solution, provided $\alpha \ll \omega_0$.

Next, take the case of a damped harmonic oscillator driven at some frequency $\omega$ that is close to its resonance. Here,

$$
g = f \sin \omega t - 2 \alpha \dot{y},
\tag{5.16}
$$

so that, from Eqs. (5.12) and (5.13),

$$
\langle \dot{a} \rangle = \frac{f}{2 \omega_0} \sin[ (\omega - \omega_0) t - \phi ] - \alpha a,
\tag{5.17}
$$

and

$$
\langle \dot{\phi} \rangle = - \frac{f}{2 a \omega_0} \cos[ (\omega - \omega_0) t - \phi ].
\tag{5.18}
$$

The actual motion of the system clearly depends upon the amplitude and phase of its initial state, but the important thing to check is the final steady state as $t \to \infty$. If $\langle \dot{\phi} \rangle$ is to be constant, then from Eq. (5.18), we must have

$$
\phi = (\omega - \omega_0) t + \phi_0,
\tag{5.19}
$$

so that

$$
\langle \dot{\phi} \rangle = - \frac{f}{2 a \omega_0} \cos \phi_0.
\tag{5.20}
$$

The requirement that Eqs. (5.19) and (5.20) be consistent gives

$$
\cos \phi_0 = - \frac{2 a \omega_0 (\omega - \omega_0)}{f},
\tag{5.21}
$$

so that the oscillator vibrates with frequency $\omega_0 + \langle\dot{\phi}\rangle = \omega$ , in synchronism with the external force. The steady amplitude for which $\langle\dot{a}\rangle = 0$ is given by Eq. (5.17) as

$$
a = - \frac{f}{2 \alpha \omega_0} \sin \phi_0,
\tag{5.22}
$$

<!-- page: book 129 / pdf 144 -->

or, using Eq. (5.21),

$$
\begin{array}{c} | a | = \frac{f}{2 \alpha \omega_0} \left[ 1 - \frac{4 a^2 \omega_0^2 (\omega - \omega_0)^2}{f^2} \right]^{1 / 2} \\ \approx \frac{f}{2 \alpha \omega_0} \left[ 1 - \frac{(\omega - \omega_0)^2}{2 \alpha^2} \right], \end{array}
\tag{5.23}
$$

which is the response near the top of a normal resonance curve. The phase difference $\phi_0$ between the force and the resulting displacement is also correctly given, being $-90^{\circ}$ at resonance (as shown in Fig. 1.12).

The method set out in Section 5.1 is called, for obvious reasons, the method of slowly varying parameters (Van der Pol, 1934; Bogoliubov and Mitropolsky, 1961; and Morse and Ingard, 1968). In nearly all cases, it allows us to calculate the entire time evolution of the system from a given initial state simply by integrating Eqs. (5.17) and (5.18), a procedure that must generally be carried out numerically. The results again agree quite closely with the exact solutions, where these can be obtained, subject only to the restrictions that $\omega$ is close to $\omega_0$ and that small terms of higher frequency are neglected in the solution.

The method can also be used in an obvious way to follow the behavior of nonlinear oscillators. A simple example is the case in which the spring parameter $K$ of the oscillator gets progressively stiffer or weaker as the displacement $y$ increases, for example, as $K \to K + \beta my^2$. This example was treated by a different method in Chapter 1. Referring now to Eqs. (5.3)-(5.5), we find that

$$
g = f (t) - 2 \alpha y - \beta y^2.
\tag{5.24}
$$
<!-- note: as printed: with K -> K + beta m y^2 and Eq. (5.5), the intended form is g = f(t) - 2 alpha ydot - beta y^3 (dot on y and cube lost in print) -->

The resulting form of Eq. (5.3) is known as Duffing's equation. Some of its more interesting properties have been discussed by Prosperetti (1976) and by Ueda (1979). This expression [Eq. (5.24)] can be simply inserted in the $\langle\cdots\rangle$ forms of Eqs. (5.12) and (5.13), and these equations integrated to give the behavior.

If $f(t)$ is a sinusoidal excitation of frequency $\omega$ , then we can readily calculate the steady response curve of the oscillator. Two cases were shown in Fig. 1.22, that for $\beta = b/m > 0$ , which corresponds to a spring that hardens with increasing amplitude, and that for $\beta = b/m < 0$ , which corresponds to a softening spring. The overhanging part of the curve represents an unstable situation and the oscillator exhibits amplitude transitions with hysteresis, as shown by the broken lines in Fig. 5.1. These transitions are given by integration of Eqs. (5.17) and (5.18).

It is useful at this stage to recall the treatment of Duffing's equation given in Chapter 1. The solution given by Eqs. (1.79) and (1.80) similarly describes the steady-state resonance curve of Fig. 5.1, or the earlier Fig. 1.22, and indeed gives information about the third harmonic as well. Our present method, however, allows us, in addition, to calculate the approach to the steady state or to follow other time-varying phenomena. If $f(t)$ is zero after an initial impulsive supply of energy, for example, then the equations show that, as the amplitude decays toward zero in a more or less exponential manner, the <!-- page: book 130 / pdf 145 --> frequency glides from its large-amplitude value toward its limiting small-amplitude value along the spine of the curve.

![Fig. 5.1](figures/fig-5-01.png)

**Fig. 5.1.** The steady frequency response of a nonlinear oscillator of the Duffing type excited by an external sinusoidal force. The dotted curves show the response for a smaller exciting force, while the vertical broken lines show transitions as the frequency is swept with a constant exciting force.

## 5.3. The Self-Excited Oscillator

Of particular interest in musical instruments, and indeed in many fields of electronic technology as well, is an oscillator that is arranged so as to modulate some external steady flow of air, electricity, or some other quantity, with a part of the resulting modulated flow then being fed back in an appropriate phase to excite the oscillator. The system equation has the general form

$$
\ddot{y} + \omega_0^2 y = g (y, \dot{y}),
\tag{5.25}
$$

where the form of g depends on the arrangement of the system, and the magnitude of g is related to the magnitude of the external force, which provides energy to drive the oscillator.

<!-- page: book 131 / pdf 146 -->

The best known case is the Van der Pol (1934) oscillator, for which

$$
g = \dot{y} \mathrm{a} (1 - y^2).
\tag{5.26}
$$
<!-- note: bold a -> upright a, as printed; this a is the Van der Pol parameter (often written epsilon), not the amplitude a of Eq. (5.7) -->

Inserting this into Eq. (5.3), we see that the damping of the oscillator is negative for $y^2 < 1$ and positive for $y^2 > 1$ . Oscillations of small amplitude thus tend to grow, while oscillations of large amplitude are damped. There is a stable oscillation regime or “limit cycle” of amplitude a = 2 for which the energy losses when y > 1 just balance the energy gains when y < 1. The oscillations are fairly closely sinusoidal, provided a is not very much greater than unity but, of course, there is some admixture of higher odd harmonics.

The behavior of a Van der Pol oscillator and indeed of other similar self-excited systems is well encompassed by our formalism, and simple insertion of the appropriate form of $g(y,\dot{y})$ into the $\langle\cdots\rangle$ forms of Eqs. (5.12) and (5.13) provides a prescription from which the development of the system can be calculated. Discussion of specific cases will be left until the underlying physical systems have been introduced, but a few general comments are in order. The most important are the observations that the quiescent state y=0 is always a possible solution, but that this state is unstable to small fluctuations $\delta y$ , $\delta\dot{y}$ , if the part of $g(\delta y,\delta\dot{y})$ in phase with $\delta\dot{y}$ is positive. If this is true, then such fluctuations will lead to growth of the displacement y. The second important set of generalizations inquires whether or not the oscillation settles into a stable limit cycle. This depends on the detail of the nonlinearity and thus upon the physics of the system. Clearly, all musically useful systems do settle to a stable cycle of nonzero amplitude.

## 5.4. Multimode Systems

All real systems of finite extent have an infinite number of possible vibration modes and, in musically useful resonators, these modes are generally nearly linear in behavior and have well-separated characteristic frequencies, often in nearly harmonic relationship. This does not mean that musical oscillating systems are nearly linear, but rather that such systems usually consist of a nearly linear multimode resonator excited by some nonlinear feedback mechanism.

Suppose that the equation describing wavelike propagation in the oscillator has the form

$$
\mathcal{L} \psi - \frac{\partial^2 \psi}{\partial t^2} = 0,
\tag{5.27}
$$

where L is some linear differential operator typically involving $\nabla^2$ or $\nabla^4$ . If we separate variables by writing solutions to this equation as products of spatial functions and a time variation like $\sin\omega t$ , then the eigenvalue equation is

$$
\mathcal{L} \psi_n + \omega_n^2 \psi_n = 0
\tag{5.28}
$$

where the eigenfrequencies $\omega_n$ are determined from the requirement that the <!-- page: book 132 / pdf 147 --> eigenfunctions $\psi_n$ should satisfy appropriate boundary conditions, usually $\psi_n = 0$ or $\nabla \psi_n = 0$, at the surfaces of the resonator.

If we extend Eq. (5.27) to include on the right side a force of unit magnitude (in appropriate units) and frequency $\omega$ applied at the point $r_0$ then this equation becomes

$$
\mathcal{L} G_{\omega} + \omega^2 G_{\omega} = - \delta(\mathbf{r} - \mathbf{r}_0),
\tag{5.29}
$$

where $\delta(\mathbf{r}-\mathbf{r}_0)$ is the Dirac delta function, and we have written $\psi$ as $G_{\omega}(\mathbf{r},\mathbf{r}_0)$ , which is the Green function for the system at frequency $\omega$ , taken to obey the same boundary conditions as do the $\psi_n$ . If we assume that $G_{\omega}$ can be expanded as

$$
G_{\omega} (\mathbf{r}, \mathbf{r}_0) = \sum_n a_n \psi_n (\mathbf{r}),
\tag{5.30}
$$

and substitute this into Eq. (5.29), then, using Eq. (5.28),

$$
\sum_n a_n (\omega_n^2 - \omega^2) \psi_n (\mathbf{r}) = \delta(\mathbf{r} - \mathbf{r}_0).
\tag{5.31}
$$

If we multiply both sides by $\psi_n(\mathbf{r})$ and integrate over the whole volume of the resonator using the usual orthonormality condition

$$
\int \psi_n (\mathbf{r}) \psi_m (\mathbf{r}) \mathbf{d r} = \delta_{n m},
\tag{5.32}
$$

then we find an expression for $a_n$ that, substituted back into Eq. (5.30), gives

$$
G_{\omega} (\mathbf{r}, \mathbf{r}_0) = \sum_n \frac{\psi_n (\mathbf{r}_0) \psi_n (\mathbf{r})}{\omega_n^2 - \omega^2}.
\tag{5.33}
$$

Clearly, this Green function has simple poles at $\omega = \pm \omega_n$, where the $\omega_n$ are the resonance frequencies of the system.

Since the resonator system is assumed to be linear, and since $G(\mathbf{r}, \mathbf{r}_0)$ is the response caused by a force of unit magnitude and frequency $\omega$ applied at $\mathbf{r}$, we can write the general response $\Psi$ to a set of forces of different frequencies $\omega$ and phases $\theta$ and distributed over the resonator like the functions $F_{\omega}(\mathbf{r})$ as the simple sum

$$
\Psi(\mathbf{r}, t) = \sum_{\omega} \left[ \int G_{\omega} (\mathbf{r}, \mathbf{r}_0) F_{\omega} (\mathbf{r}_0) \mathbf{d r}_0 \right] \sin(\omega t + \theta).
\tag{5.34}
$$

This formulation does not include damping. It could be included as an extension to the linear theory and has the effect of moving the poles of $G_{\omega}$ slightly off the real axis, but it is more conveniently incorporated along with nonlinear effects at a later stage.

The essential feature of Eq. (5.34) for our present purpose is expressed by Eq. (5.33), which shows that the mode $\psi_n$ with frequency $\omega_n$ is excited principally by force components with frequency $\omega$ lying close to $\omega_n$ . Indeed, if we write the excitation of this nth mode in the form

$$
y_n = a_n \sin(\omega t + \phi_n) \psi_n (\mathbf{r}),
\tag{5.35}
$$

<!-- page: book 133 / pdf 148 -->

when it is being driven at frequency $\omega$ by a force $F_{\omega}(\mathbf{r}_0)$ applied at the point $r_0$ , then Eqs. (5.33) and (5.34) are equivalent to the sum of the results from the set of differential equations:

$$
\ddot{y}_n + \omega_n^2 y_n = \sum_{\omega} F_{\omega} \sin(\omega t + \theta_{\omega}).
\tag{5.36}
$$

If we retain in Eq. (5.36) only those force components $F_{\omega}$ with frequencies near $\omega_n$, then we can apply the method of slowly varying parameters as developed previously for a simple oscillator. The forcing term on the right side can be written to include the damping term $-2\alpha_n\dot{y}_n$ and, in a general situation, it will contain driving forces with frequencies near $\omega_n$ derived from nonlinear terms involving many of the other modes of the system. In general, therefore, Eq. (5.36) has the form

$$
\ddot{y}_n + \omega_n^2 y_n = g_n (y_n, y_m, \dots ; \dot{y}_n, \dot{y}_m, \dots),
\tag{5.37}
$$

and we omit from $g_n$, as explicitly evaluated, all terms except those for which the frequency is close to $\omega_n$.

Equation (5.37) is a shorthand way of writing an infinite set of coupled differential equations, one for each of the modes $\omega_n$ . In practice, however, the very high frequency modes will have small excitation amplitudes, so that the system can be reduced to a finite and indeed relatively small set of N coupled equations describing those modes that are appreciably excited. Each of these equations can be manipulated to give $\langle\dot{a}_n\rangle$ and $\langle\dot{\phi}_n\rangle$ , and the resulting 2N equations can be easily integrated numerically to define the behavior of the system.

Clearly, the linear physics of a musical system resides in the study of the modes $\psi_n$ and their characteristic frequencies $\omega_n$, while the nonlinear physics involves elucidation of the coupling functions $g_n$. Both these matters are quite specific to individual systems, so we will not consider particular examples at this stage of our discussion.

As with simple oscillators, so multimode systems can be divided into those that are purely dissipative and can be excited only by an impulsive or time-varying external force, and those that are self-exciting with only a steady external supply of energy. Gongs are typical examples of the former class and can exhibit many interesting phenomena as energy is passed back and forth between the modes by the agency of the nonlinear coupling terms $g_n$ . Musical instruments producing steady tones, such as winds or bowed strings, belong to the second class.

## 5.5. Mode Locking in Self-Excited Systems

For many musical resonators, such as stretched strings or air columns in pipes, the normal mode frequencies are very nearly, but not quite, in integral ratio. Precisely harmonic systems do not exist. Now, if the coupling function $g_n$ in

<!-- page: book 134 / pdf 149 -->

Eq. (5.37) is linear or has no nonlinear terms involving combinations of different modes, then the system becomes essentially uncoupled and each mode takes on an excitation frequency close to its natural frequency $\omega_n$ . These frequencies are never precisely in integer ratios, so the resulting total excitation has a nonrepeating waveform.

Sustained tones from real musical instruments do, however, have precisely repeating waveforms, apart from deliberate vibrato effects, and so their individual modes must be somehow locked into precise frequency and phase relationships despite the inharmonicities of the natural resonances. It is important to see how this is accomplished (Fletcher, 1978).

Consider a system for which just two modes are appreciably excited by the feedback mechanism and suppose that their natural frequencies $\omega_n$ and $\omega_m$ are related approximately, but not exactly, as the ratio of the two small integers n and m:

$$
m \omega_n \approx n \omega_m.
\tag{5.38}
$$

Now, from Eq. (5.38), the leading nonlinear term by which mode $m$ can provide a driving force at nearly the frequency of mode $n$ involves the amplitudes $a_n$ and $a_m$ in the form $a_m^na_n^{m - 1}$. Similarly, mode $n$ can influence mode $m$ in proportion to $a_n^ma_m^{n - 1}$. The coefficients of these terms depend upon the Taylor expansion of the nonlinear driving functions $g_n$ and $g_m$, respectively, and generally decrease sharply as $n$ and $m$ increase. These two functions will be of the same general form but may differ in detail. The directions in which the frequencies of modes $m$ and $n$ are pushed by their $\langle \dot{\phi} \rangle$ terms in Eq. (5.13) will depend upon the combinations of phase angles $\phi_n$ and $\phi_m$ involved, and these will vary rapidly if the two modes are not locked together. Once locking occurs, however, this represents a stable situation. This argument can be generalized to the case of more than two interacting modes.

The conditions favoring mode locking are thus that the inharmonicity of the modes not be too great, that the integers n and m linking the modes be as small as possible, that the mode amplitudes be large, and that the nonlinearity of the coupling function be as large as possible. When these conditions are fulfilled, then all modes contributing to an instrumental sound will rapidly settle down to give a phase and frequency locked repetitive waveform. This situation is specially favored when one of the dominant modes excited by the feedback mechanism is the fundamental, for then m = 1 and the integer combination is as simple as possible.

Conversely, the conditions favoring nonlocking of modes and thus the production of complex multiphonic effects are great mode inharmonicity (often produced by peculiar venting arrangements in wind instruments), a low excitation level, and preferential excitation of modes other than the fundamental. The complexity of the possible variations on this theme makes it desirable to consider it in the context of particular instruments. We shall therefore return to make use of this discussion and of the more precise analytical results derived in this section at several stages in our treatment of musical instruments.

<!-- page: book 135 / pdf 150 -->

## References

- Beyer, R.T. (1974). “Nonlinear Acoustics,” pp. 60–90. U.S. Naval Sea Systems Command.

- Bogoliubov, N.N., and Mitropolsky, Y.A. (1961). “Asymptotic Methods in the Theory of Non-linear Oscillations.” Hindustan, New Delhi, and Gordon & Breach, New York.

- Fletcher, N.H. (1978). Mode locking in nonlinearly excited inharmonic musical oscillators. J. Acoust. Soc. Am. 64, 1566–1569.

- Morse, P.M., and Ingard, K.U. (1968). "Theoretical Acoustics," pp. 828–882. McGraw-Hill, New York. Reprinted 1986, Princeton Univ. Press, Princeton, New Jersey.

- Prosperetti, A. (1976). Subharmonics and ultraharmonics in the forced oscillations of weakly nonlinear systems. Am. J. Phys. 44, 548–554.

- Ueda, Y. (1979). Randomly transitional phenomena in the system governed by Duffing's equation. J. Statistical Phys. 20, 181–196.

- Van der Pol, B. (1934). The nonlinear theory of electric oscillations. Proc. I.R.E. 22, 1051–1086.
