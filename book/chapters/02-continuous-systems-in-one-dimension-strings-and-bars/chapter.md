---
chapter: 2
title: "Continuous Systems in One Dimension: Strings and Bars"
part: 1
book_pages: 33-64
pdf_pages: 48-79
stage: 2-transcribed
source_sha256: b784c3251102bead11f39a30a506441eb8833bd00c4e4b3628c22d60d9833675
generated_by: uv run harmonics-ingest assemble (edit pages/*.md, not this file)
---

<!-- page: book 33 / pdf 48 -->

# Chapter 2. Continuous Systems in One Dimension: Strings and Bars

In the last chapter, we considered vibrating systems consisting of one or more masses, springs, and dampers. In this chapter, we will focus on systems in which these elements are distributed continuously throughout the system rather than appearing as discrete elements. We begin with a system composed of several discrete elements, then allow the number of elements to grow larger, eventually leading to a continuum.

## 2.1. Linear Array of Oscillators

The oscillating system with two masses in Fig. 1.20 was shown to have two transverse vibrational modes and two longitudinal modes. In both the longitudinal and transverse pairs, there is a mode of low frequency in which the masses move in the same direction and a mode of higher frequency in which they move in opposite directions.

The normal modes of a three-mass oscillator are shown in Fig. 2.1. The masses are constrained to move in a plane, and so there are six normal modes of vibration, three longitudinal and three transverse. Each longitudinal mode will be higher in frequency than the corresponding transverse mode. If the masses were free to move in three dimensions, there would be $3 \times 3 = 9$ normal modes, three longitudinal and six transverse.

Increasing the number of masses and springs in our linear array increases the number of normal modes. Each new mass adds one longitudinal mode and (provided the masses move in a plane) one transverse mode. The modes of transverse vibration for mass/spring systems with $N = 1$ to 24 masses are shown in Fig. 2.2; note that as the number of masses increases, the system takes on a wavelike appearance. A similar diagram could be drawn for the longitudinal modes.

As the number of masses in our linear system increases, we take less and less notice of the individual elements, and our system begins to resemble a vibrating string with mass distributed uniformly along its length. Presumably, we could describe the vibrations of a vibrating string by writing N equations

<!-- page: book 34 / pdf 49 -->

![Fig. 2.1](figures/fig-2-01.png)

**Fig. 2.1.** Normal modes of a three–mass oscillator. Transverse mode (a) has the lowest frequency and longitudinal mode (f) the highest.

![Fig. 2.2](figures/fig-2-02.png)

**Fig. 2.2.** Modes of transverse vibration for mass/spring systems with different numbers of masses. A system with $N$ masses has $N$ modes.

<!-- page: book 35 / pdf 50 -->

of motion for $N$ equally spaced masses and letting $N$ go to infinity, but it is much simpler to consider the shape of the string as a whole.

## 2.2. Transverse Wave Equation for a String

The study of vibrating strings has a long history. Pythagoras is said to have observed how the division of a stretched string into two segments gave pleasing sounds when the lengths of these two segments had a simple ratio (2:1, 3:1, 3:2, etc.). These are examples of normal modes of a string fixed at its ends. Closer examination of the motion of a string reveals that the normal modes depend upon the mass of the string, its length, the tension applied, and the end conditions.

Consider a uniform string (Fig. 2.3) with linear density $\mu$ (kg/m) stretched to a tension T (newtons). The net force dF, restoring segments ds to its equilibrium position, is the difference between the y components of T at the two ends of the segment:

$$
d F_{\mathrm{y}} = (T \sin \theta)_{x + d x} - (T \sin \theta)_x.
$$

Applying the Taylor's series expansion $f(x + dx) = f(x) + \frac{\partial f(x)}{\partial x} dx + \cdots$ to $T \sin \theta$ and keeping first-order terms gives

$$
d F_{\mathrm{y}} = \left[ (T \sin \theta)_x + \frac{\partial(T \sin \theta)}{\partial x} d x \right] - (T \sin \theta)_x = \frac{\partial(T \sin \theta)}{\partial x} d x.
\tag{2.1}
$$

![Fig. 2.3](figures/fig-2-03.png)

**Fig. 2.3.** Segments of a string with tension $T$.

<!-- page: book 36 / pdf 51 -->

For small displacement $y$, $\sin \theta$ can be replaced by $\tan \theta$, which is also $\frac{\partial y}{\partial x}$:

$$
d F_{\mathrm{y}} = \frac{\partial(T \partial y / \partial x)}{\partial x} d x = T \frac{\partial^2 y}{\partial x^2} d x.
\tag{2.2}
$$

The mass of the segment $ds$ is $\mu ds$, so Newton's second law of motion becomes

$$
T \frac{\partial^2 y}{\partial x^2} d x = (\mu d s) \frac{\partial^2 y}{\partial t^2}.
\tag{2.3}
$$

Since $dy$ is small, $ds \cong dx$. Also, we write $c^2 = T / \mu$ and obtain

$$
\frac{\partial^2 y}{\partial t^2} = \frac{T}{\mu} \frac{\partial^2 y}{\partial x^2} = c^2 \frac{\partial^2 y}{\partial x^2}.
\tag{2.4}
$$

This is the well-known equation for transverse waves in a vibrating string.

## 2.3. General Solution of the Wave Equation: Traveling Waves

The general solution of Eq. (2.4) can be written in a form credited to d'Alembert (1717–1783):

$$
y = f_1 (c t - x) + f_2 (c t + x).
\tag{2.5}
$$

The function $f_1(ct - x)$ represents a wave traveling to the right with a velocity $c$; similarly, $f_2(ct + x)$ represents a wave traveling to the left with the same velocity. The nature of functions $f_1$ and $f_2$ is arbitrary; they could be sinusoidal or they could describe impulsive waves, for example. In fact, the two independent functions $f_1$ and $f_2$ can be chosen so that their sum represents any desired initial displacement $y(x,0)$ and velocity $\partial y / \partial t = \dot{y}(x,0)$.

Differentiation of Eq. (2.5) by $x$ and $t$ leads to

and

$$
\begin{array}{c} \partial y / \partial x = - f_1^{\prime} + f_2^{\prime}, \\ \partial y / \partial t = c (f_1^{\prime} + f_2^{\prime}), \end{array}
\tag{2.6}
$$

where $f_1'$ and $f_2'$ are derivatives of the two functions with respect to their arguments.

## 2.4. Reflection at Fixed and Free Ends

In order to understand wave reflection at the ends of a string, we first consider what happens to a single pulse at fixed and free ends of a string, as indicated in Fig. 2.4. By fixed end, we understand that the string is securely fastened, but free end requires some explanation. We need to maintain tension in the x direction, but we want the string to move freely in the y direction. Thus, we imagine it is fastened to a massless ring that slides up and down on a rod without friction.

<!-- page: book 37 / pdf 52 -->

![Fig. 2.4](figures/fig-2-04.png)

**Fig. 2.4.** Reflection of a pulse at a fixed end (a) and at a free end (b). In (a) the appropriate boundary condition can be met by having an imaginary pulse of opposite phase meet the real pulse at $x = 0$. In (b) the imaginary pulse has the same phase.

1. At a fixed end, $y = 0$. Assuming that the string is fixed at $x = 0$, the general solution [Eq. (2.5)] becomes

$$
y = 0 = f_1 (c t - 0) + f_2 (c t + 0),
$$

from which

$$
f_1 (c t) = - f_2 (c t).
\tag{2.7}
$$

Thus, an up pulse reflects as a down pulse, as shown in Fig. 2.4(a).

2. At a free end, $\partial y / \partial x = 0$ because no transverse force is possible. Thus, from Eq. (2.6),

$$
f_1^{\prime} (c t) = f_2^{\prime} (c t).
\tag{2.8a}
$$

Integration of Eq. (2.8a) gives

$$
f_1 (c t) = f_2 (c t).
\tag{2.8b}
$$

An up pulse now reflects as an up pulse, as shown in Fig. 2.4(b).

Of course, many other end conditions are possible. For example, the string may be attached to a string with a different linear density $\mu$ , to a spring, or to a mass. A particularly important case is that of an end support that is nearly fixed but yields slightly, such as the bridge of a piano or violin.

## 2.5. Simple Harmonic Solutions to the Wave Equation

In order to see how simple harmonic motions are propagated along a string, we let the functions $f_1$ and $f_2$ in the general solution [Eq. (2.5)] each consist

<!-- page: book 38 / pdf 53 -->

of a sine term and a cosine term

$$
\begin{array}{r l} y (x, t) & = A \sin \frac{\omega}{c} (c t - x) + B \cos \frac{\omega}{c} (c t - x) + C \sin \frac{\omega}{c} (c t + x) \\ & \quad + D \cos \frac{\omega}{c} (c t + x) = A \sin(\omega t - k x) + B \cos(\omega t - k x) \\ & \quad + C \sin(\omega t + k x) + D \cos(\omega t + k x), \end{array}
\tag{2.9}
$$

where $k = \omega /c = 2\pi /\lambda$ is known as the wave number.

Alternatively, we could have used the complex notation

$$
\tilde{y} (x, t) = \tilde{A} e^{j (\omega t - k x)} + \tilde{B} e^{j (\omega t + k x)},
\tag{2.10}
$$

where $\tilde{y},\tilde{A}$, and $\tilde{B}$ are complex. In this case, $y(x,t) = \operatorname{Re}\tilde{y}(x,t)$.

## 2.6. Standing Waves

Consider a string of length $L$ fixed at $x = 0$ and $x = L$. The first condition $y(0, t) = 0$ requires that $A = -C$ and $B = -D$ in Eq. (2.9), so

$$
y + A [ \sin(\omega t - k x) - \sin(\omega t + k x) ] + B [ \cos(\omega t - k x) - \cos(\omega t + k x) ].
\tag{2.11}
$$

Using the sum and difference formulas, $\sin(x\pm y) = \sin x\cos y\pm \cos x\sin y$ and $\cos(x\pm y) = \cos x\cos y\mp \sin x\sin y,$

$$
\begin{array}{c} y = 2 A \sin k x \cos \omega t - 2 B \sin k x \sin \omega t \\ = 2 [ A \cos \omega t - B \sin \omega t ] \sin k x. \end{array}
\tag{2.12}
$$

The second condition $y(L, t) = 0$ requires that $\sin kL = 0$ or $\omega L / c = n\pi$. This restricts $\omega$ to values $\omega_n = n\pi c / L$ or $f_n = n(c / 2L)$. Thus, the string has normal modes of vibration:

$$
y_n (x, t) = (A_n \sin \omega_n t + B_n \cos \omega_n t) \sin \frac{\omega_n x}{c}.
\tag{2.13}
$$

These modes are harmonic, because each $f_n$ is $n$ times $f_1 = c / 2L$.

The general solution of a vibrating string with fixed ends can be written as a sum of the normal modes:

$$
y = \sum_n (A_n \sin \omega_n t + B_n \cos \omega_n t) \sin k_n x,
\tag{2.14}
$$

and the amplitude of the nth mode is $C_n = \sqrt{A_n^2 + B_n^2}$. At any point $y(x,t) = \sum_n y_n(x,t)$.

Alternatively, the general solution could be written as

$$
y = \sum_n C_n \sin(\omega_n t + \phi_n) \sin k_n x,
\tag{2.15}
$$

where $C_n$ is the amplitude of the nth mode and $\phi_n$ is its phase.

<!-- page: book 39 / pdf 54 -->

## 2.7. Energy of a Vibrating String

When a string vibrates in one of its normal modes, the kinetic and potential energies alternately take on their maximum value, which is equal to the total energy, just as in the simple mass-spring system discussed in Section 1.3. Thus, the energy of a mode can be calculated by considering either the kinetic or the potential energy. The maximum kinetic energy of a segment vibrating in its nth mode is

$$
d E_n = \frac{\omega_n^2 \mu}{2} (A_n^2 + B_n^2) \sin^2 \frac{n \pi x}{L} d x.
$$

Integrating over the entire length gives

$$
E_n = \frac{\omega_n^2 \mu L}{4} (A_n^2 + B_n^2) = \frac{\omega_n^2 \mu L}{4} C_n^2.
\tag{2.16}
$$

The potential and kinetic energies of each mode have a time average value that is $E_n/2$ . The total energy of the string can be found by summing up the energy in each normal mode:

$$
E = \sum_n E_n.
$$
<!-- note: spurious \left| \right| bars removed (no bars in print) -->

## 2.8. Plucked String: Time and Frequency Analyses

When a string is excited by bowing, plucking, or striking, the resulting vibration can be considered to be a combination of several modes of vibration. For example, if the string is plucked at its center, the resulting vibration will consist of the fundamental plus the odd-numbered harmonics. Fig. 2.5 illustrates how the modes associated with the odd-numbered harmonics, when each is present in the right proportion, add up at one instant in time to give the initial shape of the center-plucked string. Modes 3, 7, 11, etc., must be opposite in phase from modes, 1, 5, and 9 in order to give maximum displacement at the center, as shown at the top. Finding the normal mode spectrum of a string given its initial displacement calls for frequency analysis or Fourier analysis.

![Fig. 2.5](figures/fig-2-05.png)

**Fig. 2.5.** Frequency analysis of a string plucked at its center. Odd-numbered modes of vibration add up in appropriate amplitude and phase to give the shape of the string.

<!-- page: book 40 / pdf 55 -->

![Fig. 2.6](figures/fig-2-06.png)

**Fig. 2.6.** Time analysis of the motion of a string plucked at its midpoint through one half cycle. Motion can be thought of as due to two pulses traveling in opposite directions.

Since all the modes shown in Fig. 2.5 have different frequencies of vibration, they quickly get out of phase, and the shape of the string changes rapidly after plucking. The shape of the string at each moment can be obtained by adding the normal modes at that particular time, but it is more difficult to do so because each of the modes will be at a different point in its cycle. The resolution of the string motion into two pulses that propagate in opposite directions on the string, which we might call time analysis, is illustrated in Fig. 2.6. If the string is plucked at a point other than its center, the spectrum or recipe of the constituent modes is different, of course. For example, if the string is plucked $\frac{1}{5}$ of the distance from one end, the spectrum of mode amplitudes shown in Fig. 2.7 is obtained. Note that the 5th harmonic is missing. Plucking the string $\frac{1}{4}$ of the distance from the end suppresses the 4th harmonic, etc. (In Fig. 2.5, plucking it at $\frac{1}{2}$ the distance eliminated the 2nd harmonic as well as other even-numbered ones.)

A time analysis of the string plucked at $\frac{1}{5}$ of its length is shown in Fig. 2.8. A bend racing back and forth within a parallelogram boundary can be viewed as the resultant of two pulses (dashed lines) traveling in opposite directions.

<!-- page: book 41 / pdf 56 -->

![Fig. 2.7](figures/fig-2-07.png)

**Fig. 2.7.** Spectrum of a string plucked one-fifth of the distance from one end.

![Fig. 2.8](figures/fig-2-08.png)

**Fig. 2.8.** Time analysis through one half cycle of the motion of a string plucked one-fifth of the distance from one end. The motion can be thought of as due to two pulses [representing the two terms in Eq. (2.5)] moving in opposite directions (dashed curves). The resultant motion consists of two bends, one moving clockwise and the other counterclockwise around a parallelogram. The normal force on the end support, as a function of time, is shown at the bottom.

<!-- page: book 42 / pdf 57 -->

Each of these pulses can be described by one term in d'Alembert's solution [Eq. (2.5)].

Each of the normal modes described in Eq. (2.13) has two coefficients $A_n$ and $B_n$ whose values depend upon the initial excitation of the string. These coefficients can be determined by Fourier analysis. Multiplying each side of Eq. (2.14) and its time derivative by $\sin m\pi x / L$ and integrating from 0 to $L$ gives the following formulae for the Fourier coefficients:

$$
A_n = \frac{2}{\omega_n L} \int_0^L \dot{y} (x, 0) \sin \frac{n \pi x}{L} d x,
\tag{2.17}
$$

$$
B_n = \frac{2}{L} \int_0^L y (x, 0) \sin \frac{n \pi x}{L} d x.
\tag{2.18}
$$

Using these formulae, we can calculate the Fourier coefficients for the string of length L plucked with amplitude h at one-fifth of its length, as shown in the time analysis in Fig. 2.8. The initial conditions are

$$
\begin{array}{ll} \dot{y}(x, 0) = 0, & \\ y(x, 0) = \frac{5 h}{L} x, & 0 \leq x \geq L / 5, \\ = \frac{5 h}{4} \left(1 - \frac{x}{L}\right), & L / 5 \leq x \geq L. \end{array}
\tag{2.19}
$$
<!-- note: spurious \left| \right| bars removed; second relation sign is a printed \geqq (as printed, \leq is meant) -->

Using the first condition in Eq. (2.17) gives $A_n = 0$. Using the second condition in Eq. (2.18) gives

$$
\begin{array}{l} B_n = \frac{2}{L} \int_0^{L / 5} \frac{5 h}{L} x \sin \frac{n \pi x}{L} d x + \frac{2}{L} \int_{L / 5}^L \left(1 - \frac{x}{L}\right) \sin \frac{n \pi x}{L} d x \\ = \frac{25 h}{2 n^2 \pi^2} \sin \frac{n \pi}{5}. \end{array}
\tag{2.20}
$$

The individual $B_n$'s become: $B_1 = 0.7444h$, $B_2 = 0.3011h$, $B_3 = 0.1338h$, $B_4 = 0.0465h$, $B_5 = 0$, $B_6 = -0.0207h$, etc. Figure 2.7 shows $20\log |B_n|$ for $n = 0$ to 15. Note that $B_n = 0$ for $n = 5, 10, 15$, etc., which is the signature of a string plucked at $1/5$ of its length.

## 2.9. Struck String

In considering the plucked string, we assumed an initial displacement (varying from 0 to $2h$ along the length of the string) but a zero initial velocity (everywhere) at $t = 0$. Now, we consider the opposite set of conditions: zero initial displacement with a specified initial velocity. This velocity could be imparted by a hard hammer that strikes the string at $t = 0$, for example. Of course, a blow by a real hammer does not instantly impart a velocity to the string; in <!-- page: book 43 / pdf 58 --> fact, the nature of the initial velocity depends in a complicated way on a number of factors, such as the compliance of the hammer. Various models of hammer–string interaction are discussed in a series of papers by Hall (1986, 1987a,b).

Suppose that the string is struck by a hard, narrow hammer having a velocity $V$. After a short time $t$, a portion of the string with length $2ct$ and mass $2\mu ct$ is set into motion. As this mass increases and becomes comparable to the hammer mass $M$, the hammer is slowed down and would eventually be stopped. With a string of finite length, however, reflected impulses return while the hammer still has appreciable velocity, and these reflected impulses interact with the hammer in a rather complicated way, causing it to be thrown back from the string.

At the point of contact, the string and hammer together satisfy the equation

$$
M \frac{\partial^2 y}{\partial t^2} = T \Delta \left(\frac{\partial y}{\partial x}\right),
\tag{2.21}
$$

while elsewhere the string continues to satisfy Eq. (2.4). The discontinuity in the string slope $\Delta\left(\frac{\partial y}{\partial x}\right)$, according to Eq. (2.21), is responsible for the force that slows down the hammer. Equation (2.21) is satisfied at the contact point by a velocity

$$
v (t) = V e^{- t / \tau},
\tag{2.22}
$$

where $\tau = Mc / 2T$ may be termed the deceleration time (Hall, 1986). The corresponding displacement is

$$
y (t) = V \tau(1 - e^{- t / \tau})
\tag{2.23}
$$

The displacement at the contact point approaches $VMc/2T$, and the velocity approaches zero. If the string were very long, the displacement and velocity elsewhere on the string could be found by substituting $t - [(x - x_0)/c]$ for $t$ in Eqs. (2.24) and (2.25), as shown in Fig. 2.9.

Only when the string is very long or the hammer is very light does the hammer stop, as in Fig. 2.9. In a string of finite length, reflected pulses return from both ends of the strings and interact with the moving hammer in a fairly complicated way. Eventually, the hammer is thrown clear of the string, and the string vibrates freely in its normal modes.

In general, the harmonic amplitudes in the vibration spectrum of a struck string fall off less rapidly with frequency than those of the plucked strings shown in Figs. 2.5 and 2.7. For a very light hammer whose mass $M$ is much less than the mass of the string $M_{\mathrm{s}}$, the spectrum dips to zero for harmonic numbers that are multiples of $1 / \beta$ (where the string is struck at a fraction $\beta$ of its length), but otherwise does not fall off with frequency, as shown in Fig. 2.10(a). (The spectrum of sound radiated by a piano, which may be quite different from the vibration spectrum of the string, will be discussed in Chapter 12).

<!-- page: book 44 / pdf 59 -->

![Fig. 2.9](figures/fig-2-09.png)

**Fig. 2.9.** Displacement and velocity of a long string at successive times after being struck by a hard narrow hammer having a velocity $V$.

If the hammer mass is small but not negligible compared to the mass of the string, the spectrum envelope falls off as 1/n (6 dB/octave) above a mode number given by $n_m=0.73 M_s/M$ , as shown in Fig. 2.10(b). Note that for high harmonic (mode) numbers, there are missing modes between those in Fig. 2.10(a).

The effect of hammer compliance and application to pianos will be discussed in Chapter 12.

![Fig. 2.10](figures/fig-2-10.png)

**Fig. 2.10.** Spectrum envelopes for a string struck at a fraction $\beta$ of its length: (a) hammer mass $M \ll$ string mass $M_s$; (b) $M = 0.4\beta M_s$ (from Hall, 1986).

<!-- page: book 45 / pdf 60 -->

## 2.10. Bowed String

The motion of a bowed string has interested physicists for many years, and much has been written on the subject. In this chapter, we give only a brief description of some of the important features; the subject will be discussed more fully in a later chapter on string instruments.

As the bow is drawn across the string of a violin, the string appears to vibrate back and forth smoothly between two curved boundaries, much like a string vibrating in its fundamental mode. However, this appearance of simplicity is deceiving. Over a hundred years ago, Helmholtz (1877) showed that the string more nearly forms two straight lines with a sharp bend at the point of intersection. This bend races around the curved path that we see, making one round trip each period of the vibration.

To observe the string motion, Helmholtz constructed a vibration microscope, consisting of an eyepiece attached to a tuning fork. This was driven in sinusoidal motion parallel to the string, and the eyepiece was focused on a bright-colored spot on the string. When Helmholtz bowed the string, he saw a Lissajous figure (see Section 1.10). The figure was stationary when the tuning fork frequency was an integral fraction of the string frequency. Helmholtz noted that the displacement of the string followed a triangular pattern at whatever point he observed it, as shown in Fig. 2.11. The velocity waveform at each point alternates between two values.

Other early work on the subject was published by Krigar–Menzel and Raps (1891) and by Nobel laureate C.V. Raman (1918). More recent experiments by Schelleng (1973), McIntyre, et al. (1981), Lawergren (1980), Kondo and Kubata (1983), and by others have verified these early findings and have greatly added to our understanding of bowed strings. An excellent discussion of the bowed string is given by Cremer (1981).

The motion of a bowed string is shown in Fig. 2.12. A time analysis in Fig. 2.12(A) shows the Helmholtz-type motion of the string; as the bow moves ahead at a constant speed, the bend races around a curved path. Fig. 2.12(B) shows the position of the point of contact at successive times; the letters correspond to the frames in Fig. 2.12(A). Note that there is a single bend in the bowed string, whereas in the plucked string (Fig. 2.8), we had a double bend.

![Fig. 2.11](figures/fig-2-11.png)

**Fig. 2.11.** Displacement and velocity of a bowed string at three positions along its length: (a) at $x = L / 4$, (b) at the center, and (c) at $x = 3L / 4$.

<!-- page: book 46 / pdf 61 -->

![Fig. 2.12](figures/fig-2-12.png)

**Fig. 2.12.** Motion of a bowed string. (A) Time analysis of the motion, showing the shape of the string at eight successive times during the cycle. (B) Displacement of the bow (dashed line) and the string at the point of contact (solid line) at successive times. The letters correspond to the letters in (A).

The action of the bow on the string is often described as a stick and slip action. The bow drags the string along until the bend arrives [from (a) in Fig. 2.12(A)] and triggers the slipping action of the string until it is picked up by the bow once again [frame (c)]. From (c) to (i), the string moves at the speed of the bow. The velocity of the bend up and down the string is the usual $\sqrt{T / \mu}$.

The envelope around which the bend races [the dashed curve in Fig. 2.12(A)] is composed of two parabolas with a maximum amplitude that is proportional, within limits, to the bow velocity. It also increases as the string is bowed nearer to one end.

The actual string motion may be a superposition of several Helmholtz-type motions. Also, if the bowing point is at an integral fraction of the length, so that certain harmonics are not excited, the displacement curves take on <!-- page: book 47 / pdf 62 --> ripples. These and many other details of bowed string motion are treated elegantly by Cremer (1981).

## 2.11. Driven String: Impedance

One way to excite a string is to apply a transverse force $f(t)$ to one end. We first consider an infinite string with tension T and a transverse force $\tilde{f}(t)=Fe^{j\omega t}$ as shown in Fig. 2.13. Since the string is infinitely long and the force is applied at the left end, the solution consists only of waves moving to the right.

$$
y(x, t) = \tilde{A} e^{j(\omega t - k x)},
$$
<!-- note: i -> j in the exponent; needless array wrapper removed -->

where $\widetilde{A}$ is a complex constant giving the amplitude and the phase with respect to the driving force and $k = \omega / c = 2\pi / \lambda$.

Since there is no mass concentrated at $x = 0$, the driving force should balance the transverse component of the tension:

$$
\tilde{F} = - T \sin \theta \cong - T (\partial \tilde{y} / \partial x) \quad x = 0.
\tag{2.24}
$$
<!-- note: hat -> tilde on y -->

Substitution of $\tilde{f}(t) = Fe^{j\omega t}$ and $\tilde{y}(x,t) = \tilde{A} e^{j(\omega t - kx)}$ gives

$$
F e^{j \omega t} = j k T \widetilde{A} e^{j \omega t}
$$

or

$$
\widetilde{A} = F / j k T,
\tag{2.25}
$$

SO

$$
\tilde{y} (x, t) = \frac{- j F}{k T} e^{j (\omega t - k x)}.
$$

The velocity $\tilde{u} = \partial \tilde{y} /\partial t$ becomes

$$
\tilde{u} (x, t) = \frac{F \omega}{k T} e^{j (\omega t - k x)} = \frac{F c}{T} e^{j (\omega t - k x)}.
\tag{2.26}
$$

We define the mechanical input impedance $Z_{\mathrm{in}}$ as the ratio of force to velocity at the driving point, so

$$
Z_{\mathrm{in}} = \frac{\tilde{f} (t)}{\tilde{u} (0 , t)}.
\tag{2.27}
$$

![Fig. 2.13](figures/fig-2-13.png)

**Fig. 2.13.** Forces at $x = 0$ on a string free to move in the $y$ direction.

<!-- page: book 48 / pdf 63 -->

In a string of infinite length (or a string terminated so that no reflections occur), $\tilde{Z}_{in}$ equals the characteristic impedance $Z_0$ , which is a real quantity; the input impedance is purely resistive in an infinite string.

$$
Z_0 = \frac{T}{c} = \sqrt{T \mu} = \mu c.
\tag{2.28}
$$

The behavior of a string of finite length is more complicated because $\partial \tilde{y} /\partial x$ at $x = 0$ depends upon the reflected wave as well.

$$
\tilde{y} (x, t) = \tilde{A} e^{j (\omega t - k x)} + \tilde{B} e^{j (\omega t - k x)}.
\tag{2.29}
$$

Assume that the string is fixed at $x = L$ and driven at $x = 0$ as before. Substitution of Eq. (2.29) into Eq. (2.24) gives

$$
F e^{j \omega t} = T (j k \widetilde{A} - j k \widetilde{B}) e^{j \omega t}.
\tag{2.30}
$$
<!-- note: o -> \omega in both exponents -->

The boundary condition at $x = L$ gives

$$
0 = \widetilde{A} e^{- j k L} + \widetilde{B} e^{j k L}.
\tag{2.31}
$$

Solving Eqs. (2.30) and (2.31) together gives

$$
\widetilde{A} = \frac{F e^{j k L}}{2 j k T \cos k L},
$$

and

$$
\tilde{B} = \frac{F e^{- j k L}}{- 2 j k T \cos k L},
$$

from which

$$
\tilde{y} (x, t) = \frac{F}{k T} \frac{\sin k (L - x)}{\cos k L} e^{j \omega t},
\tag{2.32}
$$

and

$$
\tilde{u} (x, t) = \frac{j \omega F}{k T} \frac{\sin k (L - x)}{\cos k L} e^{j \omega t}.
\tag{2.33}
$$

The input impedance at $x = 0$ is

$$
\tilde{Z}_{\mathrm{in}} = f (t) / \tilde{u} (x, t) = \frac{- j k T}{\omega} \cot k L = - j Z_0 \cot k L.
\tag{2.34}
$$

This impedance is purely reactive and varies from 0 ($kL = \pi/2$, $3\pi/2$, etc.) to $\pm j\infty$ ($kL = 0$, $\pi$, etc.). These are the resonances and antiresonances of the string, respectively.

## 2.12. Motion of the End Supports

In Section 2.6, we considered the string to be terminated by two rigid end supports (y = 0 at x = 0 and x = L). We will now consider what happens when one of the end supports is not completely rigid.

<!-- page: book 49 / pdf 64 -->

We can generally describe the termination by writing its complex impedance. If the imaginary part of the complex impedance is masslike, the resonances of the string will be raised slightly above those given by Eq. (2.13); if it is springlike, on the other hand, the resonance frequencies will be lowered. The real part of the complex impedance is indicative of the rate of energy transfer from the spring to the support (the bridge and soundboard of a guitar, for example).

Let us consider a string fixed at $x = 0$ and terminated at $x = L$ by a support that can be characterized by a mass $m$. The transverse force exerted on the mass by the string is $-T(\partial \tilde{y} / \partial x)_{x = L}$. By Newton's second law,

$$
- T (\partial \tilde{y} / \partial x)_L = m (\partial^2 \tilde{y} / \partial t^2)_L.
\tag{2.35}
$$

Applying the boundary condition at $x = 0$ to Eq. (2.11) gives

$$
0 = \tilde{A} e^{j \omega t} + \tilde{B} e^{j \omega t},
\tag{2.36}
$$

so $\tilde{A} = -\tilde{B}$, and the harmonic solution becomes

$$
\tilde{y} (x, t) = \tilde{A} (- e^{- k x} + e^{k x}) e^{j \omega t} = \tilde{A} \sin k x e^{j \omega t}.
\tag{2.37}
$$

Substituting Eq. (2.37) into Eq. (2.35) gives

$$
- k T \tilde{A} \cos k L e^{j \omega t} = - \omega^2 m \tilde{A} \sin k L e^{j \omega t},
$$

and

$$
\cot k L = \frac{\omega^2 m}{k T} = \frac{k y^2 m}{T} \frac{k m}{\mu} = \frac{m}{M} k L,
\tag{2.38}
$$

where $M = \mu L$ is the total mass of the string. The transcendental equation, Eq. (2.38), can be solved graphically, as shown in Fig. 2.14, for two values of $m / M$. As $m \gg M$, the roots approach the values $k = n\pi$ for the string fixed at $x = L$ as well as at $x = 0$. Note that the normal mode frequencies obtained <!-- page: book 50 / pdf 65 --> from Eq. (2.38) are slightly compressed from the harmonic relationship; the frequency of the lowest mode is raised slightly more than the second.

![Fig. 2.14](figures/fig-2-14.png)

**Fig. 2.14.** Graphical solution of $\cot kL = (m / M)kL$.

## 2.13. Damping

Damping of vibrating strings can generally be attributed to three different loss mechanisms: (1) air damping, (2) internal damping, and (3) transfer of energy to other vibrating systems. The damping due to these mechanisms will vary with frequency, and their contributions will be comparable in size in many systems. (Fletcher, 1976, 1977).

### 2.13.1. Air Damping

A vibrating string is not a good sound radiator. The reason for this is that the string acts as a dipole source, producing a compression in front and a rarefaction behind as it moves; its radius is so small that these effectively cancel each other. This does not mean, however, that the string has little interaction with the air. Viscous flow of air around the moving string may be the major cause of damping of its vibrations under some conditions.

The complex problem of viscous drag on a vibrating string was solved long ago by Stokes, who showed that the force on the string has two components. One is an additional masslike load that lowers the mode frequencies very slightly; the other produces exponential decay of amplitude.

Over a range of wire diameters and frequencies encountered in musical instruments, the retarding force experienced by a cylinder of length L and radius r moving with a velocity v and frequency f is

$$
F_{\mathrm{r}} = 2 \pi^2 \rho_{\mathrm{a}} f v n^2 L \left(\frac{\sqrt{2}}{M} + \frac{1}{2 M^2}\right),
\tag{2.39}
$$

where $M = (r/2)\sqrt{2\pi f/\eta_{\mathrm{a}}}$ , $\rho_{\mathrm{a}}(\cong 1.2 \, \mathrm{kg/m^3})$ is the density of air, and $\eta_{\mathrm{a}}(\cong 1.5 \times 10^{-5} \, \mathrm{m^2/s})$ is the kinematic viscosity. For typical harpsichord strings, M is in the range of 0.3 to 1.0.

Since $F_r \propto v$ , the rate of loss varies as $v^2$ , which is proportional to kinetic energy. Thus, for oscillation at a single frequency, the amplitude should decay exponentially with a decay time constant $\tau$ .

$$
\tau_1 = \frac{\rho}{2 \pi \rho_{\mathrm{a}} f} \frac{2 M^2}{2 \sqrt{2} M + 1}.
\tag{2.40}
$$

The decay time is proportional to the wire density, but depends in a more complicated way on wire radius and frequency. $\tau_1 \propto \rho r^2$ at low frequency and $\tau_1 \propto \rho r / \sqrt{f}$ at high frequency.

<!-- page: book 51 / pdf 66 -->

### 2.13.2. Internal Damping

String material has so far been characterized by its radius, its density, and its Young's modulus, but more can be said than this. All real materials show an elastic behavior in which, when a stress is applied, an instantaneous strain occurs and then, over some characteristic time $\tau$, the strain increases slightly. This second elongation may be moderately large or extremely small, and the time $\tau$ may be anything from less than a millisecond to many seconds. In viscoelastic materials, the second elongation increases slowly but without limit.

Such behavior can be represented by making the Young's modulus for the material complex:

$$
E = E_1 + iE_2.
\tag{2.41}
$$

According to a relaxation formula attributable to Debye, $E_2$ has a peak at the relaxation frequency $\omega = 1 / \tau$. Equation (2.41) can, however, be used in the more general case where many relaxation times contribute, both $E_1$ and $E_2$ varying with frequency. This behavior is simple to understand, $E_1$ being contributed by normal elastic bond distortions and $E_2$ by relaxation processes such as dislocation motion or the movement of kinks in polymer chains. Typically $E_2 / E_1$ may be less than $10^{-4}$ in hard crystals, rather larger in metals, and perhaps as large as $10^{-1}$ in some polymer materials, though in such cases it may also depend on temperature. One elastic constant is really inadequate to describe even isotropic materials, but we shall neglect this added complication here.

By substituting Eq. (2.41) into the equation of motion, the decay time for this internal damping can be found to be

$$
\tau_2 = \frac{1}{\pi f} \frac{E_1}{E_2}.
\tag{2.42}
$$

Clearly, internal damping is a material property independent of string radius, length, or tension. It is generally negligible for solid metal strings but may become the prime damping mechanism for gut or nylon strings or, more particularly, for strings of nylon overspun with metal. The decay time due to this mechanism is clearly shortest at high frequencies if, as is often the case, $E_1$ is nearly independent of frequency.

### 2.13.3. Energy Loss Through the Supports

In considering energy transfer to a movable support (and through it to other vibrating systems), it is easier to consider admittance than impedance. Admittance (the reciprocal of impedance) is the ratio of velocity to force, and its real part G is called conductance.

For a given string mode $n$, the velocity imparted to the support can be written

$$
v_n = \alpha G F_n,
\tag{2.43}
$$

<!-- page: book 52 / pdf 67 -->

![Fig. 2.15](figures/fig-2-15.png)

**Fig. 2.15.** Schematic behavior of decay times $\tau_i$ caused by various mechanisms as functions of the fundamental frequency $f_1$ of the string, which is assumed to be varied by changing only the string length. $\tau_1$ is determined by air damping, $\tau_2$ by internal damping, and $\tau_3$ by loss to the support. Arrows indicate the directions in which the curves would be shifted by an increase in the string radius $r$, the density tension $T$, and the imaginary part of the Young's modulus $E_2$, and by the mechanical conductivity $G$ of the bridge (Fletcher, 1976).

where $F_n$ is the vertical component of the force and $\alpha$ is a constant. An analysis of the energy loss process again leads to an exponential energy decay with a time constant given by (Fletcher, 1977)

$$
\tau_3 = (8 \mu L f^2 G)^{- 1}.
\tag{2.44}
$$

When all three mechanisms contribute to damping, the decay time $\tau$ is obtained by adding reciprocals:

$$
1 / \tau = 1 / \tau_1 + 1 / \tau_2 + 1 / \tau_3.
\tag{2.45}
$$

This relationship is shown schematically in Fig. 2.15 on the assumption that G and $E_2$ are independent of frequency. The curves show the various contributions to the decay time as functions of frequency on the assumption that we are dealing with a single string whose frequency is raised by reducing its length. Also indicated are the directions in which the various curves would move in response to increases in various string parameters. The curve for the resultant decay time is a smoothed lower envelope to the individual decay time curves.

In most musical instruments, the rate at which energy is transferred from the string to the bridge and soundboard is quite small. For thin metal strings, the decay time is determined mostly by air viscosity, and so the decay time for the upper partials varies as $1 / \sqrt{f}$. For instruments with gut or nylon strings, internal damping becomes dominant for most modes, and the decay time for <!-- page: book 53 / pdf 68 --> the upper partials varies as 1/f. Such strings therefore have a much less brilliant sound than do metal strings. If a finger tip is used to stop the string or if the bridge is so light that end losses predominate, the decay time for the upper partials varies more nearly as $1/f^2$ .

## 2.14. Longitudinal Vibrations of a String or Thin Bar

Longitudinal waves in a string are much less common than transverse waves. Nevertheless, they do occur, and they may give rise to standing waves or longitudinal modes of vibration. Unlike transverse waves, their velocity (and hence their frequency) does not change with tension (except for possible changes in the physical properties of the string). Longitudinal waves in a thin bar travel at the same velocity as do longitudinal waves in a string of the same material.

When a bar is strained, elastic forces are produced. Consider a short segment of length $dx$ of a bar having a cross section area $S$, as shown in Fig. 2.16. The plane at $x$ moves a distance $w$ to the right while the plane at $x + dx$ moves a distance $w + dw$. The stress is given by $f / S$ and the strain (change in length per unit of original length) by $\partial \omega / \partial x$. If $E$ is Young's modulus, Hooke's law can be written

$$
\frac{f}{S} = E \frac{\partial w}{\partial x}.
\tag{2.46}
$$

Expanding $f + df$ in a Taylor's series, and differentiating Eq. (2.46) gives

$$
d f = f (x + d x) - f (x) = \frac{\partial f}{\partial x} d x = S E \frac{\partial^2 w}{\partial x^2} d x.
\tag{2.47}
$$

The mass segment under consideration is $\rho S dx$, and thus, the equation of motion becomes

$$
\rho S d x \frac{\partial^2 w}{\partial t^2} = S E \frac{\partial^2 w}{\partial x^2} d x,
$$

$$
\frac{\partial^2 w}{\partial t^2} = \frac{E}{\rho} \frac{\partial^2 w}{\partial x^2} = c_L^2 \frac{\partial^2 w}{\partial x^2}.
\tag{2.48}
$$

This is a one-dimensional wave equation for waves with a velocity $c_L = \sqrt{E / \rho}$.

![Fig. 2.16](figures/fig-2-16.png)

**Fig. 2.16.** Forces and strains in a short segment of a bar (or string).

<!-- page: book 54 / pdf 69 -->

The general solution of Eq. (2.48) has the same form as the equation for transverse waves in a string:

$$
w = f_1 (c_L t - x) + f_2 (c_L t + x).
\tag{2.49}
$$

The normal modes of vibration depend upon the end conditions. If both ends are fixed, or if both ends are free, the mode frequencies are given by

$$
f_n = n \frac{c_{\mathrm{L}}}{2 L} \quad n = 1, 2, 3, \dots ,
\tag{2.50}
$$

and for a bar fixed at one end and free at the other,

$$
f_m = m \frac{c_{\mathrm{L}}}{4 L} \quad m = 1, 3, 5, \dots .
\tag{2.51}
$$

If the bar (or string) is terminated by a movable support, the modal frequencies are found by methods similar to that described in Section 2.12.

## 2.15. Bending Waves in a Bar

A bar or rod is capable of transverse vibrations in somewhat the same manner as a string. The dependence of the frequency on tension is more complicated than it is in a string, however. In fact, a bar vibrates quite nicely under zero tension, the elastic forces within the bar supplying the necessary restoring force in this case.

When a bar is bent, the outer part is stretched and the inner part is compressed. Somewhere in between is a neutral axis whose length remains unchanged, as shown in Fig. 2.17. A filament located at a distance z below the neutral axis is compressed by an amount $d\phi$ . The strain is $z d\phi/dx$ , and the amount of force required to produce the strain is

$$
E d S z \frac{d \phi}{d x},
\tag{2.52}
$$

where $dS$ is the cross sectional area of the filament and $E$ is Young's modulus.

![Fig. 2.17](figures/fig-2-17.png)

**Fig. 2.17.** (a) Bending strains in a bar. (b) Bending moments and shear forces in a bar.

<!-- page: book 55 / pdf 70 -->

![Fig. 2.18](figures/fig-2-18.png)

**Fig. 2.18.** Radii of gyration for some simple shapes.

The moment of this force about the center line is $dM = [E \, dS \, z(d\phi/dx)]z$, and so the total moment to compress all the filaments is

$$
M = \int d M = E \frac{d \phi}{d x} \int z^2 d S.
\tag{2.53}
$$

It is customary to define a constant $K$ called the radius of gyration of the cross section such that

$$
K^2 = \frac{1}{S} \int z^2 d S,
\tag{2.54}
$$

where $S = \int dS$ is the total cross section. The radius of gyration for a few familiar shapes is shown in Fig. 2.18. The bending moment is thus

$$
M = E \frac{d \phi}{d x} S K^2 \cong - E S K^2 \frac{\partial^2 y}{\partial x^2},
\tag{2.55}
$$

since $d\phi \cong -\left(\frac{\partial^2y}{\partial x^2}\right)dx$ for small $d\phi$.

The bending moment is not the same for every part of the bar. In order to keep the bar in equilibrium, there must be a shearing force F with a moment F dx, as shown in Fig. 2.17(b).

$$
F d x = (M + d M) - M = d M,
$$

and

$$
F = \frac{\partial M}{\partial x} = - E S K^2 \frac{\partial^3 y}{\partial x^3}.
$$

But the shearing force $F$ is not constant, either; the net force $dF = (\partial F / \partial x)dx$ produces an acceleration perpendicular to the axis of the bar. The equation

<!-- page: book 56 / pdf 71 -->

of motion is

$$
\begin{array}{c} \left(\frac{\partial F}{\partial x}\right) d x = (\rho S d x) \frac{\partial^2 y}{\partial t^2} \\ - E S K^2 \frac{\partial^4 y}{\partial x^4} = \rho S \frac{\partial^2 y}{\partial t^2} \\ \frac{\partial^2 y}{\partial t^2} = - \frac{E K^2}{\rho} \frac{\partial^4 y}{\partial x^4}. \end{array}
\tag{2.56}
$$
<!-- note: spurious \left| \right| bars removed (no bars in print) -->

This is a fourth-order differential equation. It is not possible to construct a general solution from transverse waves traveling with velocity v, as in the longitudinal case. The velocity of transverse waves is, in fact, quite dependent on frequency; that is, the bar has dispersion.

We write the complex displacement as $\tilde{y} = \tilde{Y}(x)e^{j\omega t}$,

$$
\frac{\partial^2 \tilde{y}}{\partial t^2} = - \omega^2 \tilde{Y} e^{j \omega t} \quad \text{and} \quad \frac{\partial^4 \tilde{y}}{\partial x^4} = \frac{d^4 \tilde{Y}}{d x^4} e^{j \omega t}, \quad \text{so} \quad - \omega^2 \tilde{Y} = - \frac{E K^2}{\rho} \frac{d^4 \tilde{Y}}{d x^4}
$$

or

$$
\frac{d^4 \widetilde{Y}}{d x^4} = \frac{\rho \omega^2}{E K^4} \widetilde{Y} = \frac{\omega^4}{v^4} \widetilde{Y}
$$

where

$$
v^2 = \omega K \sqrt{E / \rho} = \omega K c_{\mathrm{L}},
$$

Note that the wave velocity $v(f)$ is proportional to $\sqrt{\omega}$.

We now write $\widetilde{Y} (x) = \widetilde{A} e^{\gamma x}$ and substitute

$$
\gamma^4 A e^{\gamma x} = \frac{\omega^4}{v^4} A e^{\gamma x},
$$

$$
\gamma^2 = \pm \frac{\omega^2}{v^2},
$$

or

$$
\gamma = \pm \frac{\omega}{v} \quad \text{or} \quad \pm j \frac{\omega}{v}.
\tag{2.57}
$$

The complete solution is a sum of four terms, each corresponding to one of the roots of Eq. (2.57):

$$
\tilde{y} (x, t) = e^{j \omega t} (\tilde{A} e^{\omega x / v} + \tilde{B} e^{- \omega x / v} + \tilde{C} e^{j \omega x / v} + \tilde{D} e^{- j \omega x / v}).
\tag{2.58}
$$

Since $e^{\pm x} = \cosh x \pm \sinh x$ and $e^{\pm jx} = \cos x \pm j \sin x$, another way of writing Eq. (2.58) is

$$
y = \cos(\omega t + \phi) \left[ A \cosh \frac{\omega x}{v} + B \sinh \frac{\omega x}{v} + C \cos \frac{\omega x}{v} + D \sin \frac{\omega x}{v} \right],
\tag{2.59}
$$

where $A, B, C,$ and $D$ are now real constants (Kinsler et al., 1982).

<!-- page: book 57 / pdf 72 -->

Since the equation of motion is a fourth-order equation, we have four arbitrary constants. We thus need four boundary conditions (two at each end) to determine them.

## 2.16. Bars with Fixed and Free Ends

We will consider three different end conditions for a bar: free, supported (hinged), and clamped. For each of these, we can write a pair of boundary conditions. At a free end, there is no torque and no shearing force, so the second and third derivatives are both zero, as given in Fig. 2.19. At a simply supported (or hinged) end, there is no displacement and no torque, so $y$ and its second derivative are zero. At a clamped end, $y$ and its first derivative are zero.

1. Example I: A bar of length $L$ free at both ends. The boundary conditions at $x = 0$ become

$$
\frac{\partial^2 y}{\partial x^2} = 0 = \cos(\omega t + \phi) \left(\frac{\omega}{v}\right)^2 (A - C),
$$

and

$$
\frac{\partial^3 y}{\partial x^3} = 0 = \cos(\omega t + \phi) \left(\frac{\omega}{v}\right)^3 (B - D),
$$

from which $A = C$ and $B = D$, so the general solution [Eq. (2.59)] becomes

$$
y (x, t) = \cos(\omega t + \phi) \left[ A \left(\cosh \frac{\omega x}{v} + \cos \frac{\omega x}{v}\right) + B \left(\sinh \frac{\omega x}{v} + \sin \frac{\omega x}{v}\right) \right].
\tag{2.60}
$$

At $x = L$, the boundary conditions become

$$
\begin{array}{l} \frac{\partial^2 y}{\partial x^2} = 0 = \cos(\omega t + \phi) \left(\frac{\omega}{v}\right)^2 \left[ A \left(\cosh \frac{\omega L}{v} - \cos \frac{\omega L}{v}\right) \right. \\ \qquad \qquad \qquad \qquad + B \left(\sinh \frac{\omega L}{v} - \sin \frac{\omega L}{v}\right) \Bigg ], \end{array}
$$

Free end

$$
\partial^2 y / \partial x^2 = 0, \partial^3 y / \partial x^3 = 0
$$

Supported end

$$
y = 0, \partial^2 y / \partial x^2 = 0
$$
<!-- note: garbage \hline array and bars from the support icon of Fig. 2.19 removed -->

Clamped end

$$
y = 0, \partial y / \partial x = 0
$$

![Fig. 2.19](figures/fig-2-19.png)

**Fig. 2.19.** Three different end conditions for a bar.

<!-- page: book 58 / pdf 73 -->

$$
\begin{array}{r l} \frac{\partial^3 y}{\partial x^3} = 0 & = \cos(\omega t + \phi) \left(\frac{\omega}{v}\right)^3 \left[ A \left(\sinh \frac{\omega L}{v} + \sin \frac{\omega L}{v}\right) \right. \\ & \quad + B \left(\cosh \frac{\omega L}{v} - \cos \frac{\omega L}{v}\right) \Bigg ]. \end{array}
$$

These equations can have a common solution only for certain values of $\omega$ . Setting the expressions in brackets equal to zero, and dividing the first by the second gives

$$
\frac{\cosh \omega L / v - \cos \omega L / v}{\sinh \omega L / v + \sin \omega L / v} = \frac{\sinh \omega L / v - \sin \omega L / v}{\cosh \omega L / v + \sin \omega L / v}.
$$

Cross multiply and note that $\sin^2 x + \cos^2 x = \cosh^2 x - \sinh^2 x = 1$:

$\cosh^2\omega L / v - 2\cosh \omega L / v\cos \omega L / v + \cos^2\omega L / v = \sinh^2\omega L / v - \sin^2\omega L / v,$

$$
2 - 2 \cosh \frac{\omega L}{v} \cos \frac{\omega L}{v} = 0,
$$

or

$$
\cosh \frac{\omega L}{v} = \frac{1}{\cos \omega L / v}.
\tag{2.61}
$$

This equation could be solved by graphing the two functions, but this is not very practical since the hyperbolic cosine increases exponentially. An alternative is to make use of the indentities:

$$
\tan \frac{x}{2} = \sqrt{\frac{1 - \cos x}{1 + \cos x}}
$$

and

$$
\tanh \frac{x}{2} = \sqrt{\frac{\cosh x - 1}{\cosh x + 1}},
$$

so that Eq. (2.61) becomes

$$
\tan \frac{\omega L}{2 v} = \pm \tanh \frac{\omega L}{2 v}.
\tag{2.62}
$$

A graph of these two functions is shown in Fig. 2.20. The intersections of these curves give roots $\omega L / 2v = \pi /4$ (3.011, 5, ...). But $v^2 = \omega K\sqrt{E / \rho}$, so $\omega^2 = (v^2\pi^2 /4L^2)$ ($3.011^2$, $5^2$, $7^2$, ...), and the allowed frequencies are given by

$$
f_n = \frac{\pi K}{8 L^2} \sqrt{\frac{E}{\rho}} [ 3.011^2, 5^2, 7^2, \dots , (2 n + 1)^2 ].
\tag{2.63}
$$

The frequencies and nodal positions for the first four bending vibrational modes of a bar with free ends are given in Table 2.1. Note that the frequencies are not harmonically related as they were for longitudinal modes.

<!-- page: book 59 / pdf 74 -->

![Fig. 2.20](figures/fig-2-20.png)

**Fig. 2.20.** Curves showing tangent, cotangent, and hyperbolic tangent functions (from Kinsler et al., “Fundamentals of Acoustics,” 3rd ed., copyright © 1982, John Wiley & Sons, Inc. Reprinted by permission).

2. Example II: A bar of length of L clamped at x = 0 and free at x = L. The boundary conditions at x = 0 now lead to the result that $A + C = 0 = B + D$ . The transcendental equation, which gives the allowed values of frequency, is now [see equation 3.55 in Kinsler et al. (1982)]

$$
\cot \frac{\omega L}{2 v} = \pm \tanh \frac{\omega L}{2 v}.
$$

Again, we obtain the frequencies by using Fig. 2.20:

$$
f_n = \frac{\pi K}{8 L^2} \sqrt{\frac{E}{\rho}} [ 1.194^2, 2.988^2, 5^2, \dots , (2 n - 1)^2 ].
\tag{2.64}
$$

These frequencies are in the ratios $f_2 = 6.267f_1, f_3 = 17.55f_1, f_4 = 35.39f_1$.

**Table 2.1.** Characteristics of transverse vibrations in a bar with free ends.

<table><tr><td>Frequency (Hz)</td><td>Wavelength (m)</td><td>Nodal positions (m from end of 1-m bar)</td></tr><tr><td>$f_1 = 3.5607K/L^2\sqrt{E/\rho}$</td><td>1.330L</td><td>0.224, 0.776</td></tr><tr><td>$2.756f_1$</td><td>0.800L</td><td>0.132, 0.500, 0.868</td></tr><tr><td>$5.404f_1$</td><td>0.572L</td><td>0.094, 0.356, 0.644, 0.906</td></tr><tr><td>$8.933f_1$</td><td>0.445L</td><td>0.073, 0.277, 0.500, 0.723, 0.927</td></tr></table>

<!-- page: book 60 / pdf 75 -->

![Fig. 2.21](figures/fig-2-21.png)

**Fig. 2.21.** Bending vibrations of (a) a bar with two free ends, (b) a bar with one clamped end and one free end, and (c) a bar with two supported (hinged) ends. The numbers are relative frequencies; to obtain actual frequencies, multiply by $(\pi K / L^2)\sqrt{E / \rho}$.

etc. The lowest frequency has the frequency $f_1 = 0.5598K / L^2\sqrt{E / \rho}$, which is only about $\frac{1}{6}$ of the lowest frequency of the same bar with two free ends.

3. Example III: A bar of length $L$ with simple supports (hinges) at the ends. The frequencies are given by

$$
f_n = \frac{2 \pi K}{2 L^2} \sqrt{\frac{E}{\rho}} m^2 \quad m = 1, 2, 3, \dots .
\tag{2.65}
$$

These frequencies are considerably lower than those given by Eq. (2.64), since the bending wavelengths are longer than the corresponding modes of the free bar, as shown in Fig. 2.21.

## 2.17. Vibrations of Thick Bars: Rotary Inertia and Shear Deformation

Thus far, we have considered transverse motion of the bar due to the bending moment only. Such a simplified model is often called the Euler–Bernoulli beam. It is essentially correct for a long, thin bar or rod. The Timoshenko beam, a model that considers rotary inertia and shear stress, is preferred in considering thick bars.

As a beam bends, the various elements rotate through some small angle. The rotary inertia is thus equivalent to an increase in mass and results in a slight lowering of vibrational frequencies, especially the higher ones.

Shear forces, which we considered in deriving the equation of motion [Eq. (2.56)], tend to deform the bar; in particular they cause rectangular elements to become parallelograms and thus decrease the transverse deflection slightly. Therefore, the frequencies of the higher modes are decreased slightly in a thick bar as compared with a thin one.

<!-- page: book 61 / pdf 76 -->

## 2.18. Vibrations of a Stiff String

In real strings, the restoring force is partly due to the applied tension and partly due to the stiffness of the string (although the former usually dominates). Thus, the equation of motion of a flexible string [Eq. (2.4)] can be modified by adding a term appropriate to bending stiffness:

$$
\mu \frac{\partial^2 y}{\partial t^2} = T \frac{\partial^2 y}{\partial x^2} - E S K^2 \frac{\partial^4 y}{\partial x^4}.
\tag{2.66}
$$

In this equation, $\mu$ is mass per unit length, $T$ is tension, $E$ is Young's modulus, $S$ is the cross-sectional areas and $K$ is the radius of gyration, as before.

Solving this equation is difficult, but if the stiffness of the string is small, the mode frequencies can be written (Morse, 1948) as

$$
f_n = n f_1^{\circ} [ 1 + \beta + \beta^2 + \frac{n^2 \pi^2}{8} \beta^2 ],
\tag{2.67}
$$

where $f_1^\circ$ is the fundamental frequency of the same string without stiffness and $\beta = (2K / L)\sqrt{ES / T}$. For a string with a circular cross section, $K$ is half the radius $a$, so $\beta = (a^2 / L)\sqrt{\pi E / T}$. The second two terms in Eq. (2.67) raise the frequency of all the modes, but the fourth term depends upon $n^2$ and thus stretches the intervals between the higher modes.

String stiffness is of considerable importance in the tuning of piano strings. To minimize beating between the upper strings and the inharmonic overtones of the lower strings, octaves are stretched to ratios that are greater than 2 : 1. In a 108-cm (42-inch) upright piano, for example, the fourth harmonic of $C_4$ (middle C) is about 4 cents (0.2%) sharp, but this increases to about 18 cents (1.1%) for $C_5$ (Kent, 1982). In a large grand piano with long strings, inharmonicity is considerably less, but in small spinets it is substantially greater.

The stiffness of a violin string is of considerable importance when it is excited by bowing. In our discussion of Helmholtz-type motion in Section 2.10, we envisioned a very sharp bend propagating back and forth on an ideal string with great flexibility. On a real string, however, the bend is rounded appreciably by the stiffness of the string (and to a lesser extent by damping of high-frequency components). The rounded Helmholtz bend is sharpened each time it passes the bow, however, and so the resultant motion represents an equilibrium between the rounding and sharpening process. Two effects that depend upon rounding of the Helmholtz corner are noise due to small variations in period (jitter) and the note flattening with increased bow pressure (Cremer, 1981; McIntyre and Woodhouse, 1982).

## 2.19. Dispersion in Stiff and Loaded Strings: Cutoff Frequency

Waves on an ideal string travel without dispersion; that is, the wave velocity is independent of frequency. Thus, a pulse does not change its shape as it propagates back and forth on an ideal, lossless string. Two sources of dispersion in real strings are stiffness and mass loading. In addition, loss mechanisms in strings are frequency dependent.

<!-- page: book 62 / pdf 77 -->

![Fig. 2.22](figures/fig-2-22.png)

**Fig. 2.22.** Graphs of $\omega$ versus $k$ for (a) an ideal string, (b) a stiff string, and (c) a string loaded with masses spaced a distance $a$ apart.

In an ideal string, $\omega$ and $k$ are related by the simple expression $\omega = ck$, so the wave velocity equals the slope of the line obtained by plotting $\omega$ versus $k$, as in Fig. 2.22(a). In order to draw a graph of $\omega$ versus $k$ for a stiff string, we write Eq. (2.67) as

$$
\begin{array}{l} \omega_n = 2 \pi \frac{n}{2 L} \sqrt{\frac{T}{\rho}} \bigg(1 + \beta + \beta^2 + \frac{4 k^2}{8 L^2} \frac{E S}{T} n^2 \bigg) \\ = k \sqrt{\frac{T}{\rho}} \bigg(1 + \beta + \beta^2 + \frac{K^2 E S}{2 T} k^2 \bigg) \\ = k \sqrt{\frac{T}{\rho}} \bigg(1 + \beta + \beta^2 + \alpha k^2 \bigg). \end{array}
\tag{2.68}
$$
<!-- note: spurious \left| \right| bars removed (no bars in print) -->

The graph of Eq. (2.68) is shown in Fig. 2.22(b). When the graph of $\omega$ versus $k$ is a curved line, we observe two different wave velocities: a phase velocity $v_{\phi}$ and a group velocity $v_{\mathrm{g}}$. These are given by

$$
v_{\phi} = \omega / k \quad \text{and} \quad v_{\mathrm{g}} = d \omega / d k.
\tag{2.69}
$$

The phase velocity is the velocity of a wave crest or a given phase angle, whereas the group velocity is the velocity of the wave envelope of a given amplitude of the wave packet.

For a string loaded with equally spaced masses, dispersion of a different type is observed. The dispersion relationship can be written (see p. 76 in Crawford, 1965) as

$$
\omega(k) = 2 \sqrt{\frac{T}{m a}} \sin k a,
\tag{2.70}
$$

where $a$ is the spacing between beads of mass $m$. The maximum value of $\omega$ is $2\sqrt{T / ma}$, which occurs when $k = \pi / a$. The allowed values of $k$ between 0 and $\pi / a$ equal the number of normal modes of the system, which is also equal to the number of equally spaced masses.

The maximum value of $\omega$ divided by $2\pi$ is called the cutoff frequency $f_{\mathrm{c}}$:

$$
f_{\mathrm{c}} = \frac{1}{\pi} \sqrt{\frac{T}{m a}}.
\tag{2.71}
$$

It represents the highest frequency of wave disturbance that can propagate on the loaded string. Note that when $k = \pi/a$ , the group velocity $v_g = d\omega/dk = 0$ .

<!-- page: book 63 / pdf 78 -->

## 2.20. Torsional Vibrations of a Bar

Torsional waves are a third type of wave motion possible in a bar or rod. The equation of motion for torsional waves is derived by equating the net torque acting on an element of the bar to the product of moment of inertia and angular acceleration. Young's modulus is replaced by the shear modulus. The resulting wave equation is quite similar to the equation for longitudinal waves.

Torsional waves in a bar, like compressional waves (but unlike bending waves), are nondispersive; that is, they have a wave velocity that is independent of frequency

$$
c_{\mathrm{T}} = \sqrt{\frac{G K_{\mathrm{T}}}{\rho I}},
\tag{2.72}
$$

where $K_T$ is the torsional stiffness factor that relates a twist to the shearing strain produced, $\rho I$ is the polar moment of inertia per unit length, $\rho$ is density, and G is the shear modulus. For a circular rod, $K_T \cong I$ , so the velocity is $\sqrt{G/\rho}$ ; for square and rectangular bars, it is slightly less, as shown in Fig. 2.23.

In many materials the shear modulus $G$ is related to the Young's modulus $E$ and Poisson's ratio $\nu$ by the equation

$$
G = \frac{E}{2 (1 + \nu)}.
\tag{2.73}
$$

In aluminum, for example, $v = 0.33$, so $G = 0.376E$, and the ratio of torsional to longitudinal wave velocity in a circular aluminum rod is 0.61.

The torsional modes of vibration of a bar with free ends have frequencies that equal the torsional wave velocity times n/2L in direct analogy to the longitudinal modes. (If one end of the bar is clamped, the frequencies become m/4L (m = 1, 3, 5, …).

Bowing a violin string excites torsional waves as well as transverse waves. For a steel E string tuned to 660 Hz, the torsional wave speed $v_T$ is about 7.5 times the transverse wave speed c, but for a gut E string, $v_T/c \cong 2$ (Schelleng, 1973). Gillan and Elliott (1989) found values of $v_T/c$ from 2.6 to 7.6 in violin strings and 5.7 for a steel cello string. Furthermore, they found damping factors from 1% to 7.7%, which suggests that torsional damping is dominated by internal damping in the string rather than reflection losses at the bridge and nut. Torsional waves change the effective compliance of the string and affect the mechanics of the bow/string interaction in other ways as well (Cremer, 1981).

![Fig. 2.23](figures/fig-2-23.png)

**Fig. 2.23.** Torsional wave velocities for bars with different cross sections.

<!-- page: book 64 / pdf 79 -->

## References

- Crawford, F.S., Jr. (1965). "Waves," Chapter 2. McGraw-Hill, New York.

- Cremer, L. (1981). “Physik der Geige.” Hirtzel Verlag, Stuttgart. English translation by J.S. Allen, MIT Press, Cambridge, Massachusetts, 1984.

- Fletcher, N.H. (1976). Plucked strings—a review. Catgut Acoust. Soc. Newsletter, No. 26, 13–17.

- Fletcher, N.H. (1977). Analysis of the design and performance of harpsichords. Acustica 37, 139–147.

- Gillan, F.S., and Elliott, S.J. (1989). Measurement of the torsional modes of vibration of strings on instruments of the violin family. J. Sound Vib. 130, 347–351.

- Hall, D.E. (1986). Piano string excitation in the case of small hammer mass. J. Acoust. Soc. Am. 79, 141–147.

- Hall, D.E. (1987a). Piano string excitation II: General solution for a hard narrow hammer. J. Acoust. Soc. Am. 81, 535–546.

- Hall, D.E. (1987b). Piano string excitation III: General solution for a soft narrow hammer. J. Acoust. Soc. Am. 81, 547–555.

- Helmholtz, H.L.F. (1877). “On the Sensations of Tone,” 4th ed., trans. A.J. Ellis (Dover, New York, 1954).

- Kent, E.L. (1982). Influence of irregular patterns in the inharmonicity of piano-tone partials upon piano tuning practice. Das Musikinstrument 31, 1008–1013.

- Kinsler, L.E., Frey, A.R., Coppens, A.B., and Sanders, J.V. (1982). “Fundamentals of Acoustics,” 3rd ed., Chapters 2 and 3. New York.

- Kondo, M., and Kubota, H. (1983). A new identification expression of Helmholtz waves. SMAC 83. (A. Askenfelt, S. Felicetti, E. Jansson, and J. Sundberg, eds.), pp. 245–261. Royal Swedish Acad. Music, Stockholm.

- Krigar-Menzel, O. and Raps, A. (1981), Aus der Sitzungberichten, Ann. Phys. Chem. 44, 613–641.

- Lawergren B. (1980). On the motion of bowed violin strings. Acustica 44, 194–206.

- McIntyre, M.E., Schumacher, R.T., and Woodhouse, J. (1981). Aperiodicity of bowed string motion. Acustica 49, 13–32.

- McIntyre, M.E., and Woodhouse, J. (1982). The acoustics of stringed musical instruments. Interdisc. Sci. Rev. 3, 157–173. Reprinted in “Musical Acoustics: Selected Reprints” (T.D. Rossing, ed.), Am. Assn. Physics Teach., College Park, Maryland, 1988.

- Morse, P.M. (1948). “Vibration and Sound,” 2nd ed., Chapters 3 and 4. McGraw-Hill, New York. Reprinted by Acoust. Soc. Am., Woodbury, New York, 1982.

- Raman, C.V. (1918). On the mechanical theory of the vibrations of bowed strings and of musical instruments of the violin family, with experimental verification of the results: Part I. Indian Assoc. Cultivation Sci. Bull. 15, 1–158. Excerpted in “Musical Acoustics, Part I” (C.M. Hutchins, ed.) Dowden, Hutchinson, and Ross, Stroudsburg, Pennsylvania, 1975.

- Rossing, T.D. (1982). “The Science of Sound,” Chapters 10 and 13. Addison-Wesley, Reading, Massachusetts.

- Schelleng, J.C. (1973). The bowed string and the player. J. Acoust. Soc. Am. 53, 26–41.

- Schelleng, J.C. (1974). The physics of the bowed string. Scientific Am. 235(1), 87–95.

- Weinreich, G. (1979). The coupled motions of piano strings. Scientific Am. 240(1), 118–27.
