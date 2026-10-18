---
chapter: 1
title: "Free and Forced Vibrations of Simple Systems"
part: 1
book_pages: 3-32
pdf_pages: 18-47
stage: 2-transcribed
source_sha256: b784c3251102bead11f39a30a506441eb8833bd00c4e4b3628c22d60d9833675
generated_by: uv run harmonics-ingest assemble (edit pages/*.md, not this file)
---

<!-- page: book 3 / pdf 18 -->

# Chapter 1. Free and Forced Vibrations of Simple Systems

Mechanical, acoustical, or electrical vibrations are the sources of sound in musical instruments. Some familiar examples are the vibrations of strings (violin, guitar, piano, etc), bars or rods (xylophone, glockenspiel, chimes, clarinet reed), membranes (drums, banjo), plates or shells (cymbal, gong, bell), air in a tube (organ pipe, brass and woodwind instruments, marimba resonator), and air in an enclosed container (drum, violin, or guitar body).

In most instruments, sound production depends upon the collective behavior of several vibrators, which may be weakly or strongly coupled together. This coupling, along with nonlinear feedback, may cause the instrument as a whole to behave as a complex vibrating system, even though the individual elements are relatively simple vibrators.

In the first seven chapters, we will discuss the physics of mechanical and acoustical oscillators, the way in which they may be coupled together, and the way in which they radiate sound. Since we are not discussing electronic musical instruments, we will not deal with electrical oscillators except as they help us, by analogy, to understand mechanical and acoustical oscillators.

Many objects are capable of vibrating or oscillating. Mechanical vibrations require that the object possess two basic properties: a stiffness or springlike quality to provide a restoring force when displaced and inertia, which causes the resulting motion to overshoot the equilibrium position. From an energy standpoint, oscillators have a means for storing potential energy (spring), a means for storing kinetic energy (mass), and a means by which energy is gradually lost (damper). Vibratory motion involves the alternating transfer of energy between its kinetic and potential forms.

The inertial mass may be either concentrated in one location or distributed throughout the vibrating object. If it is distributed, it is usually the mass per unit length, area, or volume that is important. Vibrations in distributed mass systems may be viewed as standing waves.

The restoring forces depend upon the elasticity or the compressibility of some material. Most vibrating bodies obey Hooke's law; that is, the restoring force is proportional to the displacement from equilibrium, at least for small displacement.

<!-- page: book 4 / pdf 19 -->

## 1.1. Simple Harmonic Motion in One Dimension

The simplest kind of periodic motion is that experienced by a point mass moving along a straight line with an acceleration directed toward a fixed point and proportional to the distance from that point. This is called simple harmonic motion, and it can be described by a sinusoidal function of time $t$: $x(t) = A \sin 2\pi ft$, where the amplitude $A$ describes the maximum extent of the motion, and the frequency $f$ tells us how often it repeats.

The period of the motion is given by

$$
T = \frac{1}{f}.
\tag{1.1}
$$

That is, each $T$ seconds the motion repeats itself.

A simple example of a system that vibrates with simple harmonic motion is the mass–spring system shown in Fig. 1.1. We assume that the amount of stretch x is proportional to the restoring force F (which is true in most springs if they are not stretched too far), and that the mass slides freely without loss of energy. The equation of motion is easily obtained by combining Hooke's law, F = -Kx, with Newton's second law, $F = ma = m\ddot{x}$ . Thus,

$$
m \ddot{x} = - K x
$$

and

$$
m \ddot{x} + K x = 0,
$$

where

$$
\ddot{x} = \frac{d^2 x}{d t^2}.
$$

The constant $K$ is called the spring constant or stiffness of the spring (expressed in newtons per meter). We define a constant $\omega_0 = \sqrt{K / m}$, so that the equation of motion becomes

$$
\ddot{x} + \omega_0^2 x = 0.
\tag{1.2}
$$

This well-known equation has these solutions:

$$
x = A \cos(\omega_0 t + \phi)
\tag{1.3}
$$

![Fig. 1.1](figures/fig-1-01.png)

**Fig. 1.1.** Simple mass–spring vibrating system.

<!-- page: book 5 / pdf 20 -->

![Fig. 1.2](figures/fig-1-02.png)

**Fig. 1.2.** Relative phase of displacement $x$, velocity $v$, and acceleration $a$ of a simple vibrator.

or

$$
x = B \cos \omega_0 t + C \sin \omega_0 t,
\tag{1.4}
$$

from which we recognize $\omega_0$ as the natural angular frequency of the system.
The natural frequency $f_0$ of our simple oscillator is given by $f_0 = (1/2\pi)\sqrt{K/M}$ , and the amplitude by $\sqrt{B^2 + C^2}$ or by A; $\phi$ is the initial phase of the motion. Differentiation of the displacement x with respect to time gives corresponding expressions for the velocity v and acceleration a:

$$
v = \dot{x} = - \omega_0 A \sin(\omega_0 t + \phi),
\tag{1.5}
$$

and

$$
a = \ddot{x} = - \omega_0^2 A \cos(\omega_0 t + \phi).
\tag{1.6}
$$

The displacement, velocity, and acceleration are shown in Fig. 1.2. Note that the velocity $v$ leads the displacement by $\pi / 2$ radians ($90^{\circ}$), and the acceleration leads (or lags) by $\pi$ radians ($180^{\circ}$).

Solutions to second-order differential equations have two arbitrary constants. In Eq. (1.3) they are $A$ and $\phi$; in Eq. (1.4) they are $B$ and $C$. Another alternative is to describe the motion in terms of constants $x_0$ and $v_0$, the displacement and velocity when $t = 0$. Setting $t = 0$ in Eq. (1.3) gives $x_0 = A\cos \phi$, and setting $t = 0$ in Eq. (1.5) gives $v_0 = -\omega_0A\sin \phi$. From these we can obtain expressions for $A$ and $\phi$ in terms of $x_0$ and $v_0$:

$$
A = \sqrt{x_0^2 + \left(\frac{v_0}{\omega_0}\right)^2},
$$

and

$$
\phi = \tan^{- 1} \left(\frac{- v_0}{\omega_0 x_0}\right).
\tag{1.7}
$$

Alternatively, we could have set $t = 0$ in Eq. (1.4) and its derivative to obtain $B = x_0$ and $C = v_0 / \omega_0$ from which

$$
x = x_0 \cos \omega_0 t + \frac{v_0}{\omega_0} \sin \omega_0 t.
\tag{1.8}
$$

<!-- page: book 6 / pdf 21 -->

## 1.2. Complex Amplitudes

Another approach to solving linear differential equations is to use exponential functions and complex variables. In this description of the motion, the amplitude and the phase of an oscillating quantity, such as displacement or velocity, are expressed by a complex number; the differential equation of motion is transformed into a linear algebraic equation. The advantages of this formulation will become more apparent when we consider driven oscillators.

This alternate approach is based on the mathematical identity $e^{\pm j\omega_0t} = \cos \omega_0t \pm j\sin \omega_0t$, where $j = \sqrt{-1}$. In these terms, $\cos \omega_0t = \mathrm{Re}(e^{\pm j\omega_0t})$, where Re stands for the "real part of." Equation (1.3) can be written

$$
\begin{array}{r l} x & = A \cos(\omega_0 t + \phi) = \mathrm{Re} [ A e^{j (\omega_0 t + \phi)} ] = \mathrm{Re} (A e^{j \phi} e^{j \omega_0 t}) \\ & = \mathrm{Re} (\tilde{A} e^{j \omega_0 t}). \end{array}
\tag{1.9}
$$

The quantity $\tilde{A}=Ae^{j\phi}$ is called the complex amplitude of the motion and represents the complex displacement at t=0. The complex displacement $\tilde{x}$ is written

$$
\tilde{x} = \widetilde{A} e^{j \omega_0 t}.
\tag{1.10}
$$

The complex velocity $\tilde{v}$ and acceleration $\tilde{a}$ become

$$
\tilde{v} = j \omega_0 \tilde{A} e^{j \omega_0 t} = j \omega_0 \tilde{x},
\tag{1.11}
$$

and

$$
\tilde{a} = - \omega_0^2 \tilde{A} e^{j \omega_0 t} = - \omega_0^2 \tilde{x}.
\tag{1.12}
$$
<!-- note: i -> j in the exponent -->

Each of these complex quantities can be thought of as a rotating vector or phasor rotating in the complex plane with angular velocity $\omega_0$ , as shown in Fig. 1.3. The real time dependence of each quantity can be obtained from the projection on the real axis of the corresponding complex quantities as they rotate with angular velocity $\omega_0$ .

![Fig. 1.3](figures/fig-1-03.png)

**Fig. 1.3.** Phasor representation of the complex displacement, velocity, and acceleration of a linear oscillator.

<!-- page: book 7 / pdf 22 -->

## 1.3. Superposition of Two Harmonic Motions in One Dimension

Frequently, the motion of a vibrating system can be described by a linear combination of the vibrations induced by two or more separate harmonic excitations. Provided we are dealing with a linear system, the displacement at any time is the sum of the individual displacements resulting from each of the harmonic excitations. This important principle is known as the principle of linear superposition. A linear system is one in which the presence of one vibration does not alter the response of the system to other vibrations, or one in which doubling the excitation doubles the response.

### 1.3.1. Two Harmonic Motions Having the Same Frequency

One case of interest is the superposition of two harmonic motions having the same frequency. If the two individual displacements are

$$
\tilde{x}_1 = A_1 e^{j (\omega t + \phi_1)}
$$

and

$$
\tilde{x}_2 = A_2 e^{j (\omega t + \phi_2)},
$$

their linear superposition results in a motion given by

$$
\tilde{x}_1 + \tilde{x}_2 = (A_1 e^{j \phi_1} + A_2 e^{j \phi_2}) e^{j \omega t} = A e^{j (\omega t + \phi)}.
\tag{1.13}
$$

The phasor representation of this motion is shown in Fig. 1.4.

Expressions for $A$ and $\phi$ can easily be obtained by adding the phasors $A_1e^{j\omega \phi_1}$ and $A_2e^{j\omega \phi_2}$ to obtain

$$
A = \sqrt{(A_1 \cos \phi_1 + A_2 \cos \phi_2)^2 + (A_1 \sin \phi_1 + A_2 \sin \phi_2)^2},
\tag{1.14}
$$

and

$$
\tan \phi = \frac{A_1 \sin \phi_1 + A_2 \sin \phi_2}{A_1 \cos \phi_1 + A_2 \cos \phi_2}.
\tag{1.15}
$$

![Fig. 1.4](figures/fig-1-04.png)

**Fig. 1.4.** Phasor representation of two simple harmonic motions having the same frequency.

<!-- page: book 8 / pdf 23 -->

What we have really done, of course, is to add the real and imaginary parts of $\tilde{x}_1$ and $\tilde{x}_2$ to obtain the resulting complex displacement $\tilde{x}$ . The real displacement is

$$
x = \operatorname{Re} (\tilde{x}) = A \cos(\omega t + \phi).
\tag{1.16}
$$

The linear combination of two simple harmonic vibrations with the same frequency leads to another simple harmonic vibration at this same frequency.

### 1.3.2. More Than Two Harmonic Motions Having the Same Frequency

The addition of more than two phasors is accomplished by drawing them in a chain, head to tail, to obtain a single phasor that rotates with angular velocity $\omega$ . This phasor has an amplitude given by

$$
A = \sqrt{(\sum A_n \cos \phi_n)^2 + (\sum A_n \sin \phi_n)^2},
\tag{1.17}
$$

and a phase angle $\phi$ obtained from

$$
\tan \phi = \frac{\sum A_n \sin \phi_n}{\sum A_n \cos \phi_n}
\tag{1.18}
$$

The real displacement is the projection of the resultant phasor on the real axis, and this is equal to the sum of the real parts of all the component phasors:

$$
x = A \cos(\omega t + \phi) = \sum A_n \cos(\omega t + \phi_n.)
\tag{1.19}
$$

### 1.3.3. Two Harmonic Motions with Different Frequencies: Beats

If two simple harmonic motions with frequencies $f_1$ and $f_2$ are combined, the resultant expression is

$$
\tilde{x} = \tilde{x}_1 + \tilde{x}_2 = A_1 e^{j (\omega_1 t + \phi_1)} + A_2 e^{j (\omega_2 t + \phi_2)},
\tag{1.20}
$$

where $A, \omega$, and $\phi$ express the amplitude, the angular frequency, and the phase of each simple harmonic vibration.

The resulting motion is not simple harmonic, so it cannot be represented by a single phasor or expressed by a simple sine or cosine function. If the ratio of $\omega_2$ to $\omega_1$ (or $\omega_1$ to $\omega_2$) is a rational number, the motion is periodic with an angular frequency given by the largest common divisor of $\omega_2$ and $\omega_1$. Otherwise, the motion is a nonperiodic oscillation that never repeats itself.

The linear superposition of two simple harmonic vibrations with nearly the same frequency leads to periodic amplitude variations or beats. If the angular frequency $\omega_2$ is written as

$$
\omega_2 = \omega_1 + \Delta \omega,
\tag{1.21}
$$

the resulting displacement becomes

$$
\begin{array}{r l} \tilde{x} & = A_1 e^{j (\omega_1 t + \phi_1)} + A_2 e^{j (\omega_1 t + \Delta \omega t + \phi_2)} \\ & = [ A_1 e^{j \phi_1} + A_2 e^{j (\phi_2 + \Delta \omega t)} ] e^{j \omega_1 t}. \end{array}
\tag{1.22}
$$

<!-- page: book 9 / pdf 24 -->

We can express this in terms of a time-dependent amplitude $A(t)$ and a time-dependent phase $\phi(t)$:

$$
\tilde{x} = A (t) e^{j (\omega_1 t + \phi(t))},
\tag{1.23}
$$

where

$$
A (t) = \sqrt{A_1^2 + A_2^2 + 2 A_1 A_2 \cos(\phi_1 - \phi_2 - \Delta \omega t)},
\tag{1.24}
$$

and

$$
\tan \phi(t) = \frac{A_1 \sin \phi_1 + A_2 \sin(\phi_2 + \Delta \omega t)}{A_1 \cos \phi_1 + A_2 \cos(\phi_2 + \Delta \omega t)}.
\tag{1.25}
$$

The resulting vibration could be regarded as approximately simple harmonic motion with angular frequency $\omega_1$ and with both amplitude and phase varying slowly at frequency $\Delta\omega/2\pi$ . The amplitude varies between the limits $A_1 + A_2$ and $|A_1 - A_2|$ .

In the special case where the amplitudes $A_1$ and $A_2$ are equal and $\phi_1$ and $\phi_2 = 0$, the amplitude equation [Eq. (1.24)] becomes

$$
A (t) = A_1 \sqrt{2 + 2 \cos \Delta \omega_1 t}
\tag{1.26}
$$

and the phase equation [Eq. (1.25)] becomes

$$
\tan \phi(t) = \frac{\sin \Delta \omega_1 t}{1 + \cos \Delta \omega_1 t}.
\tag{1.27}
$$

Thus, the amplitude varies between $2A_1$ and 0, and the beating becomes very pronounced.

The displacement waveform (the real part of $\tilde{x}$) is illustrated in Fig. 1.5. This waveform resembles the waveform obtained by modulating the amplitude of the vibration at a frequency $\Delta \omega / 2\pi$, but they are not the same. Amplitude modulation results from nonlinear behavior in a system, which generates spectral components having frequencies $\omega_1$ and $\omega_1 \pm \Delta \omega$. The spectrum of the waveform in Fig. 1.5. has spectral components $\omega_1$ and $\omega_1 + \Delta \omega$ only.

Audible beats are heard whenever two sounds of nearly the same frequency reach the ear. The perception of combination tones and beats is discussed in Chapter 8 of Rossing (1982) and other introductory texts on musical acoustics.

![Fig. 1.5](figures/fig-1-05.png)

**Fig. 1.5.** Waveform resulting from linear superposition of simple harmonic motions with angular frequencies $\omega_1$ and $\omega_2$.

<!-- page: book 10 / pdf 25 -->

## 1.4. Energy

The potential energy $E_p$ of our mass–spring system is equal to the work done in stretching or compressing the spring:

$$
E_{\mathrm{p}} = - \int_0^x F d x = \int_0^x K x d x = \frac{1}{2} K x^2.
\tag{1.28}
$$

Using the expression for $x$ in Eq. (1.3) gives

$$
E_{\mathrm{p}} = \frac{1}{2} K A^2 \cos^2 (\omega_0 t + \phi).
\tag{1.29}
$$

The kinetic energy is $E_{\mathrm{k}} = \frac{1}{2} mv^2$, and using the expression for $v$ in Eq. (1.5) gives

$$
E_{\mathrm{k}} = \frac{1}{2} m \omega_0^2 A^2 \sin^2 (\omega_0 t + \phi) = \frac{1}{2} K A^2 \sin^2 (\omega_0 t + \phi).
\tag{1.30}
$$

The total energy $E$ is then

$$
E = E_{\mathrm{p}} + E_{\mathrm{k}} = \frac{1}{2} K A^2 = \frac{1}{2} m \omega_0^2 A^2 = \frac{1}{2} m U^2,
\tag{1.31}
$$

where U is the maximum velocity. The total energy in our loss-free system is constant and is equal either to the maximum potential energy (at maximum displacement) or the maximum kinetic energy (at the midpoint).

## 1.5. Damped Oscillations

There are many different mechanisms that can contribute to the damping of an oscillating system. Sliding friction is one example, and viscous drag in a fluid is another. In the latter case, the drag force $F_r$ is proportional to the velocity:

$$
F_r = - R \dot{x},
$$

where $R$ is the mechanical resistance. The drag force is added to the equation of motion:

$$
m \ddot{x} + R \dot{x} + K x = 0
$$

or

$$
\ddot{x} + 2 \alpha \dot{x} + \omega_0^2 x = 0,
\tag{1.32}
$$

where $\alpha = R / 2m$ and $\omega_0^2 = K / m$.

We assume a complex solution $\tilde{x} = \tilde{A}e^{\gamma t}$ and substitute into Eq. (1.32) to obtain

$$
(\gamma^2 + 2 \alpha \gamma + \omega_0^2) \widetilde{A} e^{\gamma t} = 0.
\tag{1.33}
$$
<!-- note: square belongs on omega_0, not on the bracket -->

This requires that $\gamma^2 + 2\alpha \gamma + \omega_0^2 = 0$ or that

$$
\gamma = - \alpha \pm \sqrt{\alpha^2 - \omega_0^2} = - \alpha \pm j \sqrt{\omega_0^2 - \alpha^2} = - \alpha \pm j \omega_{\mathrm{d}},
\tag{1.34}
$$

where $\omega_{\mathrm{d}} = \sqrt{\omega_0^2 - \alpha^2}$ is the natural angular frequency of the damped oscillator (which is less than that of the same oscillator without damping). The <!-- page: book 11 / pdf 26 --> general solution is a sum of terms constructed by using each of the two values of $\gamma$:

![Fig. 1.6](figures/fig-1-06.png)

**Fig. 1.6.** Displacement of a harmonic oscillator with $v_0 = 0$ for different values of damping. The relaxation time is given by $1 / \alpha$. Critical damping occurs when $\alpha = \omega_0$.

$$
\tilde{x} = e^{- \alpha t} (\tilde{A}_1 e^{j \omega_d t} + \tilde{A}_2 e^{- j \omega_d t}).
\tag{1.35}
$$

The real part of this solution, which gives the time history of the displacement, can be written in several different ways as in the loss-free case. The expressions that correspond to Eqs. (1.3) and (1.4) are

$$
x = A e^{- \alpha t} \cos(\omega_{\mathrm{d}} t + \phi),
\tag{1.36}
$$

and

$$
x = e^{- \alpha t} (B \cos \omega_{\mathrm{d}} t + C \sin \omega_{\mathrm{d}} t).
\tag{1.37}
$$

Setting $t = 0$ in Eq. (1.37) and its derivatives gives the displacement in terms of the initial displacement $x_0$ and initial velocity $v_0$:

$$
x = e^{- \alpha t} (x_0 \cos \omega_{\mathrm{d}} t + \frac{v_0 + \alpha x_0}{\omega_{\mathrm{d}}} \sin \omega_{\mathrm{d}} t).
\tag{1.38}
$$

Figure 1.6 shows a few cycles of the displacement for different values of $\alpha$ when $v_0 = 0$.

The amplitude of the damped oscillator is given by $x_0 e^{-\alpha t}$, and its motion is not strictly periodic. Nevertheless, the time between zero crossings in the same direction remains constant and equal to $T_{\mathrm{d}} = 1 / f_{\mathrm{d}} = 2\pi /\omega_{\mathrm{d}}$, which is defined as the period of the oscillation. The time interval between successive maxima is also $T_{\mathrm{d}}$, but the maxima and minima are not exactly halfway between the zeros.

One measure of the damping is the time required for the amplitude to decrease to 1/e of its initial value $x_0$ . This time, $\tau$ , is called by various names, such as decay time, lifetime, relaxation time, and characteristic time; it is given by

$$
\tau = \frac{1}{\alpha} = \frac{2 m}{R}.
\tag{1.39}
$$

When $\alpha \geq \omega_0$, the system is no longer oscillatory. When the mass is <!-- page: book 12 / pdf 27 --> displaced, it returns asymptotically to its rest position. For $\alpha = \omega_0$, the system is critically damped, and the displacement is

$$
x_c = x_0 (1 + \alpha t) e^{- \alpha t}.
\tag{1.40}
$$

For $\alpha >\omega_0$ , the system is overdamped and returns to its rest position even more slowly.

It is quite obvious that the energy of a damped oscillator decreases with time. The rate of energy loss can be found by taking the time derivative of the total energy:

$$
\begin{array}{r} d / d t (E_{\mathrm{p}} + E_{\mathrm{K}}) = d / d t [ \frac{1}{2} K x^2 + \frac{1}{2} m \dot{x}^2 ] = K x \dot{x} + m \dot{x} \ddot{x} \\ = \dot{x} (K x + m \ddot{x}) = \dot{x} (- R \dot{x}) = - 2 \alpha m \dot{x}^2, \end{array}
\tag{1.41}
$$

where use has been made of Eq. (1.32). Equation (1.41) tells us that the rate of energy loss is the friction force $-R\dot{x}$ times the velocity $\dot{x}$.

Often a $Q$ factor or quality factor is used to compare the spring force to the damping force:

$$
Q = \frac{K x_0}{R \omega_0 x_0} = \frac{K}{R \omega_0} = \frac{\omega_0}{2 \alpha}.
\tag{1.42}
$$

## 1.6. Other Simple Vibrating Systems

Besides the mass–spring system already described, the following are familiar examples of systems that vibrate in simple harmonic motion.

### 1.6.1. A Spring of Air

A piston of mass $m$, free to move in a cylinder of area-$S$ and length-$L$ [see Fig. 1.7(a)], vibrates in much the same manner as a mass attached to a spring. The spring constant of the confined air turns out to be $K = \gamma p_{\mathrm{a}}S / L$, so the

![Fig. 1.7](figures/fig-1-07.png)

**Fig. 1.7.** Simple vibrating systems: (a) piston in a cylinder; (b) Helmholtz resonator with neck of length $L$; (c) Helmholtz resonator without a neck; and (d) simple pendulum.

<!-- page: book 13 / pdf 28 -->

natural frequency is

$$
f_0 = \frac{1}{2 \pi} \sqrt{\frac{\gamma p_{\mathrm{a}} S}{m L}},
\tag{1.43}
$$

where $p_{\mathrm{a}}$ is atmospheric pressure, $m$ is the mass of the piston, and $\gamma$ is a constant that is 1.4 for air.

### 1.6.2. Helmholtz Resonator

In the Helmholtz resonator shown in Fig. 1.7(b), the mass of air in the neck serves as the piston and the large volume of air V as the spring. The mass of air in the neck and the spring constant of the confined air are given by the expressions

$$
m = \rho S L,
$$

and

$$
K = \rho S^2 c^2 / V,
\tag{1.44}
$$

where $\rho$ is the air density and $c$ is the speed of sound.

The natural frequency of vibration is given by

$$
f_0 = \frac{1}{2 \pi} \sqrt{\frac{K}{m}} = \frac{c}{2 \pi} \sqrt{\frac{S}{V L}}.
\tag{1.45}
$$

Note that the smaller the neck diameter, the lower the natural frequency of vibration, a result which may appear surprising at first glance.

The Helmholtz resonator in Fig. 1.7(c) has no neck to delineate the vibrating mass, but the effective length can be estimated by taking twice the “end correction” of a flanged tube (which is $8/3\pi \cong 0.85$ times the radius a). Thus,

$$
m = \rho S L = \rho(\pi a^2) \left(\frac{16 a}{3 \pi}\right) = 5.33 \rho a^3.
\tag{1.46}
$$

The natural frequency of a neckless Helmholtz resonator with a large face is thus expressed as

$$
f_0 = \frac{c}{2 \pi} \sqrt{\frac{1 . 85 a}{V}}.
\tag{1.47}
$$

If the face of the resonator surrounding the hole is not large, the natural frequency will be slightly smaller. The Helmholtz resonator is discussed in Section 6.5 and the end correction in Section 8.3.

### 1.6.3. Simple Pendulum

A simple pendulum, consisting of a mass $m$ attached to a string of length $l$ [Fig. 1.7(d)], oscillates in simple harmonic motion provided that $x \ll l$. Assuming that the mass of the string is much less than $m$, the natural frequency

<!-- page: book 14 / pdf 29 -->

is given by

$$
f_0 = \frac{1}{2 \pi} \sqrt{\frac{g}{l}},
\tag{1.48}
$$

where $g$ is the acceleration due to gravity. Note that the frequency does not depend on the mass.

### 1.6.4. Electrical RLC Circuit

In the electrical circuit, shown in Fig. 1.8, the voltages across the inductor, the resistor, and the capacitor, respectively, should add to zero:

$$
L \frac{d i}{d t} + R i + \frac{1}{C} \int i d t = 0.
$$

Differentiating each term leads to an equation that is analogous to Eq. (1.32) for the simple mechanical oscillator:

$$
L \ddot{i} + R \dot{i} + \frac{1}{C} i = 0
$$

or

$$
\ddot{i} + 2 \alpha \dot{i} + \omega_0^2 i = 0,
\tag{1.49}
$$

where $\alpha = R / 2L$ and $\omega_0^2 = 1 / LC$.

The solution to Eq. (1.49) can be written as

$$
i = I_0 e^{- \alpha t} \cos(\omega_{\mathrm{d}} t + \phi),
\tag{1.50}
$$

which represents a current oscillating at a frequency $\sqrt{\omega_0^2-\alpha^2}/2\pi$ , with an amplitude that decays exponentially. If $\alpha \ll \omega_0$ (small damping), the frequency of oscillation is approximately

$$
f_0 = \frac{\omega_0}{2 \pi} = \frac{1}{2 \pi \sqrt{L C}},
\tag{1.51}
$$

and the current has a waveform similar to that shown in Fig. 1.6.

![Fig. 1.8](figures/fig-1-08.png)

**Fig. 1.8.** Simple electrical oscillator with inductance $L$, resistance $R$, and capacitance $C$.

<!-- page: book 15 / pdf 30 -->

### 1.6.5. Combinations of Springs and Masses

Several combinations of masses and springs are shown in Fig. 1.9, along with their resonance frequencies. Note the effect of combining springs in series and parallel combinations. Two springs with spring constants $K_1$ and $K_2$ will have a combined spring constant $K_{\mathrm{p}} = K_1 + K_2$ when connected in parallel but only $K_{\mathrm{s}} = K_1K_2 / (K_1 + K_2)$ in series. When $K_1 = K_2$, the parallel and series values become $2K_1$ and $K_1 / 2$, respectively. The combinations in Fig. 1.9 all have a single degree of freedom. In Section 1.12, we discuss two-mass systems with two degrees of freedom; that is, the two masses move independently.

![Fig. 1.9](figures/fig-1-09.png)

**Fig. 1.9.** Mass–spring combinations that vibrate at single frequencies:
(a) $f_0 = (1/2\pi)\sqrt{K/2m}$ ; (b) $f_0 = (1/2\pi)\sqrt{2K/m}$ ; (c) $f_0 = (1/2\pi)\sqrt{K/2m}$ ;
(d) $f_0 = (1/2\pi)\sqrt{K/4m}$ ; and (e) $f_0 = (1/2\pi)\sqrt{K/m}$ .

### 1.6.6. Longitudinal and Transverse Oscillations of a Mass-Spring System

Consider the vibrating system shown in Fig. 1.10. Each spring has a spring constant $K$, a relaxed length $a_0$, and a stretched length $a$. Thus, each spring exerts a tension $K(a - a_0)$ on the mass when it is in its equilibrium position <!-- page: book 16 / pdf 31 --> $(x = 0)$. When the mass is displaced a distance $x$, the net restoring force is the difference between the two tensions:

![Fig. 1.10](figures/fig-1-10.png)

**Fig. 1.10.** Longitudinal (a) and transverse (b) oscillations of a mass–spring system.

$$
F_x = K (a - x - a_0) - K (a + x - a_0) = - 2 K x.
\tag{1.52}
$$

The natural frequency for longitudinal vibration is thus given by

$$
f_l = \frac{1}{2 \pi} \sqrt{\frac{2 K}{m}}.
\tag{1.53}
$$

Now, consider transverse vibrations of the same systems, as shown in Fig. 1.10(b). When the mass is displaced a distance y from its equilibrium position, the restoring force is due to the y component of the tension:

$$
\begin{array}{l} F_y = - 2 K (\sqrt{a^2 + y^2} - a_0) \sin \theta = - 2 K (\sqrt{a^2 + y^2} - a_0) \frac{y}{\sqrt{a^2 + y^2}} \\ = - 2 K y \left(1 - \frac{a_0}{\sqrt{a^2 + y^2}}\right). \end{array}
\tag{1.54}
$$

For small deflection $y$, the force can be written as

$$
\begin{array}{c} F_y = - 2 K y \left[ 1 - \frac{a_0}{a} \left(1 + \frac{y^2}{a^2}\right)^{- 1 / 2} \right] \\ \cong - 2 K y \left(1 - \frac{a_0}{a}\right) - \frac{K a_0}{a^3} y^3. \end{array}
\tag{1.55}
$$

When the springs are stretched to several times their relaxed length $(a\gg a_0)$, the force is approximately $-2Ky$, and the natural frequency is practically the same as the frequency for longitudinal vibrations given in Eq. (1.53):

$$
f_{\mathrm{t}} \cong \frac{1}{2 \pi} \sqrt{\frac{2 K}{m}}.
\tag{1.56}
$$

When the springs are stretched only a small amount from their relaxed length $(a\cong a_0)$, however, the first term in Eq. (1.55) becomes very small, so the vibration frequency is considerably smaller than that given in Eqs. (1.53) and (1.56). Furthermore, the contribution from the cubic term in Eq. (1.55) takes on increased importance, making the vibration nonsinusoidal for all but the smallest amplitude.

## 1.7. Forced Oscillations

When a simple oscillator is driven by an external force $f(t)$, as shown in Fig. 1.11, the equation of motion Eq. (1.32) then becomes

$$
m \ddot{x} + R \dot{x} + K x = f (t).
\tag{1.57}
$$

<!-- page: book 17 / pdf 32 -->

![Fig. 1.11](figures/fig-1-11.png)

**Fig. 1.11.** A damped harmonic oscillator with driving force $f(t)$.

The driving force $f(t)$ may have harmonic time dependence, it may be impulsive, or it may even be a random function of time. For the case of a sinusoidal driving force $f(t) = F\cos \omega t$ turned on at some time, the solution to Eq. (1.57) consists of two parts: a transient term containing two arbitrary constants, and a steady-state term that depends only on $F$ and $\omega$.

To obtain the steady-state solution, it is advantageous to write the equation of motion in complex form:

$$
m \ddot{\tilde{x}} + R \dot{\tilde{x}} + K \tilde{x} = F e^{j \omega t}.
\tag{1.58}
$$
<!-- note: double dot and dot over x-tilde lost; i -> j (F has no tilde in print) -->

Since this equation is linear in x and the right-hand side is a harmonic function with angular frequency $\omega$ , in the steady state the left-hand side should be harmonic with the same frequency. Thus, we replace $\tilde{x}$ by $\widetilde{A}e^{j\omega t}$ and obtain

$$
\tilde{A} e^{j \omega t} (- \omega^2 m + j \omega R + K) = F e^{j \omega t}.
\tag{1.59}
$$

The complex displacement is

$$
\tilde{x} = \frac{F e^{j \omega t}}{K - \omega^2 m + j \omega R} = \frac{\tilde{F} / m}{\omega_0^2 - \omega^2 + j \omega 2 \alpha},
\tag{1.60}
$$

where $\widetilde{F} = Fe^{j\omega t}$, $\omega_0^2 = K / m$, and $\alpha = R / 2m$.

Differentiation of $\tilde{x}$ gives the complex velocity $\tilde{v}$:

$$
\tilde{v} = \frac{F e^{j \omega t}}{R + j (\omega m - K / \omega)} = \frac{\tilde{F} \omega / m}{2 \omega \alpha + j \left(\omega^2 - \omega_0^2\right)}.
\tag{1.61}
$$

The mechanical impedance $\tilde{Z}$ is defined as $\tilde{F} / \tilde{v}$:

$$
\tilde{Z} = \tilde{F} / \tilde{v} = R + j (\omega m - K / \omega) = R + j X_m,
\tag{1.62}
$$

where $X_m = \omega m - K / \omega$ is the mechanical reactance. The actual steady-state displacement is given by the real part of Eq. (1.60):

$$
x = \mathrm{Re} \frac{\widetilde{F}}{j \omega \widetilde{Z}} = \frac{F}{\omega Z} \sin(\omega t + \phi).
\tag{1.63}
$$

A quantity $x_s = F/K = F/m\omega_0^2$ can be defined as the static displacement of the oscillator produced by a constant force of magnitude F. At very low frequency, the displacement amplitude will approach F/K, and the oscillator is said to be stiffness dominated. When $\omega = \omega_d$ , the amplitude becomes

$$
x_0 = F / 2 \alpha m \omega_0 = Q x_{\mathrm{s}}.
\tag{1.64}
$$

<!-- page: book 18 / pdf 33 -->

In other words, $Q$ becomes a sort of amplification factor, which is the ratio of the displacement amplitude at resonance ($\omega_0 = \omega$) to the static displacement.

At high frequency $(\omega \gg \omega_0)$, the displacement falls toward zero. The frequency response of a simple oscillator for different values of $\alpha$ (or $Q$) is shown in Fig. 1.12(a). The magnitude of $x$ is less than $x_{\mathrm{s}}$ for frequencies above $\omega_0\sqrt{2 - \delta^2}$ (where $\delta = 1 / Q = 2\alpha /\omega_0$), which, for small values of $\alpha$, is about $\sqrt{2}\omega_0$. If $\alpha >\omega_0 / \sqrt{2}$, $x < x_{\mathrm{s}}$ at all frequencies.

The phase angle between the displacement and the driving force is the phase

![Fig. 1.12](figures/fig-1-12.png)

**Fig. 1.12.** Frequency dependence of the magnitude $x$ and phase $(\phi_x - \phi_F)$ of the displacement of a linear harmonic oscillator.

<!-- page: book 19 / pdf 34 -->

angle of the denominator in Eq. (1.60):

$$
\phi_x - \phi_F = \tan^{- 1} \frac{2 \alpha \omega}{\omega^2 - \omega_0^2}.
\tag{1.65}
$$

At low frequency $(\omega \cong 0)$, $\phi_x - \phi_F = 0$. When $\omega = \omega_0$, $\phi_x - \phi_F = 90^\circ$, and at high frequency $(\omega \gg \omega_0)$, $\phi_x - \phi_F \cong 180^\circ$, as shown in Fig. 1.12(b).

There are other convenient ways to represent the frequency response of a simple oscillator. One way is to show how the real and imaginary parts of the mechanical impedance $\tilde{Z}(=\tilde{F}/\tilde{v})$ or the mechanical admittance (mobility) $\tilde{Y}=1/\tilde{Z}(=\tilde{v}/\tilde{F})$ vary with frequency. At resonance, the real part of the admittance has its maximum value, while that of the impedance remains equal to R at all frequencies. The imaginary parts of both quantities are zero at resonance. Figure 1.13 shows the real and imaginary parts of the mechanical impedance and admittance for an oscillator of the same type as in Fig. 1.12. The graph of imaginary part versus the real part in Fig. 1.12(c) is sometimes called a Nyquist plot.

![Fig. 1.13](figures/fig-1-13.png)

**Fig. 1.13.** Real and imaginary parts of the mechanical impedance and admittance for a harmonic oscillator of the same type as in Fig. 1.12: (a) mechanical impedance; (b) mechanical admittance or mobility; (c) Nyquist plot showing the imaginary part of admittance versus the real part, with frequency as a parameter.

<!-- page: book 20 / pdf 35 -->

## 1.8. Transient Response of an Oscillator

When a driving force is first applied to an oscillator, the motion can be quite complicated. We expect to find periodic motions at the natural frequency $f_0$ of the oscillator as well as the driving frequency f (or at all its component frequencies if the driving force is not harmonic). If the oscillator is heavily damped, the transient motion decays rapidly, and the oscillator quickly settles in to its steady-state motion. If the damping is small, however, the transient behavior may continue for many cycles of oscillation. If the driving frequency f is close to the natural frequency $f_0$ , for example, strong beats may be observed.

In Section 1.5, the $Q$ factor was defined by the equation $Q = \omega_0 / 2\alpha = \omega_0\tau / 2$, where $\tau$ is the time required for the amplitude of a free damped oscillator to decrease to $1 / e (= 0.37)$ of its initial value. Thus, the decay time $\tau$ encompasses $Q / \pi$ cycles of vibration. For $Q = 10$, for example, the amplitude falls to $37\%$ of its initial value in just over three cycles, and it reaches $14\%$ after six cycles, as shown in Fig. 1.14.

If we suddenly apply a sinusoidal excitation with frequency $f$ to an oscillator at rest, we observe aspects of both the impulsive response illustrated in Fig. 1.14 and the steady-state response discussed in Section 1.7. The shock of the start of the vibration excites the natural oscillation of the system with frequency $f_0$, and this dies away with a characteristic decay time $\tau$. Simultaneously, there is present the forced oscillation at frequency $f$, and the resulting motion is a superposition of these two components. The simplest case is that in which the exciting frequency $f$ is the same as the resonance <!-- page: book 21 / pdf 36 --> frequency $f_0$, for the whole motion then builds steadily toward its final amplitude with time constant $\tau$. More generally, however, we expect to see the presence of both frequencies $f$ and $f_0$ during the duration $\tau$ of the attack transient and, if $f$ is close to $f_0$, these may combine to produce beats at frequency $|f - f_0|$. These possibilities are illustrated in Fig. 1.15.

![Fig. 1.14](figures/fig-1-14.png)

**Fig. 1.14.** Response of a damped oscillator (Q = 10) to impulsive excitation (by the application of a large force for a very short time, for example). The amplitude falls to 37% of its initial value in time $\tau$ , which corresponds to $Q/\pi$ cycles.

![Fig. 1.15](figures/fig-1-15.png)

**Fig. 1.15.** Response of a simple oscillator to a sinusoidal force applied suddenly. The ratio $f / f_0$ varies from 0.2 to 4.0, and $Q = 10$ in each case. Note that the scale of amplitude is different in each case (from Fletcher, 1982).

Mathematically, the problem is one of finding the appropriate general solution of Eq. (1.57). Because Eq. (1.57) is a linear equation, the general solution is a combination of the general solution of the homogeneous equation, Eq. (1.32), and a particular solution of Eq. (1.57), which we take to be the steady-state solution [Eq. (1.63)].

$$
x = A e^{- \alpha t} \cos(\omega_{\mathrm{d}} t + \phi) + \frac{F}{\omega Z} \sin(\omega t + \theta),
\tag{1.66}
$$

where $A$ and $\phi$ are arbitrary constants to be determined by the initial conditions. If the damping is small, $\omega_{\mathrm{d}}$ can be replaced by $\omega_0$.

When the driving frequency matches the natural frequency $(\omega = \omega_0)$ , the amplitude builds up exponentially to its final value without beats, as shown in Fig. 1.15(c). Note that irrespective of how the oscillator starts its motion, it eventually settles down to this steady-state motion.

<!-- page: book 22 / pdf 37 -->

## 1.9. Two-Dimensional Harmonic Oscillator

An interesting oscillating system is the one shown in Fig. 1.16, which results from adding a second pair of springs to the system in Fig. 1.11. The displacement of the mass m from its equilibrium position is given by coordinates x and y, and both pairs of springs exert restoring forces. For a displacement in the x direction, the restoring force is approximately $F_x = -2K_Ax - 2K_Bx(1 - b_0/b)$ , where $b_0$ is the unstretched length of one of a pair of springs. For a displacement in the y direction, the restoring force is $F_y = -2K_By - 2K_By(1 - a_0/a)$ .

When the mass is allowed to move in two dimensions, some interesting coupling phenomena occur. The potential energy of the system can be written as

$$
\begin{array}{c} E_{\mathrm{p}} = \frac{1}{2} K_{\mathrm{A}} [ \sqrt{(a + x)^2 + y^2} - a_0 ]^2 + \frac{1}{2} K_{\mathrm{A}} [ \sqrt{(a - x)^2 + y^2} - a_0 ]^2 \\ \qquad + \frac{1}{2} K_{\mathrm{B}} [ \sqrt{(b + y)^2 + x^2} - b_0 ]^2 + \frac{1}{2} K_{\mathrm{B}} [ \sqrt{(b - y)^2 + x^2} - b_0 ]^2. \end{array}
\tag{1.67}
$$

$F_x$ is obtained by differentiating Eq. (1.67). If we retain terms only to third order in $x$ and $y$, we obtain the expression

$$
F_{\mathrm{x}} \cong - 2 (K_{\mathrm{A}} + K_{\mathrm{B}}) x + \frac{2 K_{\mathrm{B}} b_0}{b} x + \left(\frac{2 K_{\mathrm{A}} a_0}{a^3} + \frac{2 K_{\mathrm{B}} b_0}{b^3}\right) x y^2 - \frac{K_{\mathrm{B}} b_0}{b^3} x^3.
\tag{1.68}
$$

Note that the third term, which is of third order, couples the $x$ and $y$ motions. For small amplitudes of vibration, however, the $x$ and $y$ motions are independent. Thus, we can solve the independent equations of motion,

$$
\ddot{x} + \frac{2 K_{\mathrm{A}} + 2 K_{\mathrm{B}} (1 - b_0 / b)}{m} x = 0,
$$

and

$$
\ddot{y} + \frac{2 K_{\mathrm{A}} (1 - a_0 / a) + 2 K_{\mathrm{B}}}{m} y = 0,
\tag{1.69}
$$

![Fig. 1.16](figures/fig-1-16.png)

**Fig. 1.16.** Two-dimensional oscillator consisting of a mass $m$ and two pairs of springs.

<!-- page: book 23 / pdf 38 -->

![Fig. 1.17](figures/fig-1-17.png)

**Fig. 1.17.** Two-dimensional oscillator of Fig. 1.16 rotated through an angle $\theta$. The normal modes remain unchanged, but the normal coordinates are no longer $x$ and $y$.

to obtain two independent or normal modes of vibration with natural frequencies:

$$
f_1 = \frac{1}{2 \pi} \sqrt{\frac{2 K_{\mathrm{A}} + 2 K_{\mathrm{B}} (1 - b_0 / b)}{m}},
$$

and

$$
f_2 = \frac{1}{2 \pi} \sqrt{\frac{2 K_{\mathrm{A}} (1 - a_0 / a) + 2 K_{\mathrm{B}}}{m}}.
\tag{1.70}
$$

When $a_0$ and $b_0$ are much smaller than a and b, $f_1$ and $f_2$ differ only slightly. When this oscillating system is set up on an air table and the mass is initially set into motion at $45^{\circ}$ to the x and y axes, a slowly changing Lissajous figure is observed as the x and y components of motion change their relative phases.

Since each of the normal modes corresponds to motion along one coordinate only, we call the x and y coordinates the normal coordinates of the motion. In general, the normal coordinates of a two-dimensional oscillator will not be the x and y axes. If the springs were oriented at angles $\theta$ to the axes, for example, the normal coordinates (which still lie in the directions of the springs) would be $\psi_1 = x\cos \theta +y\sin \theta$ and $\psi_2 = y\cos \theta -x\sin \theta$ as illustrated in Fig. 1.17.

## 1.10. Graphical Representations of Vibrations: Lissajous Figures

There are several useful ways to represent a vibrating object with a graphic display device, such as a cathode-ray oscilloscope or an X–Y plotter. Perhaps the most common way is to make a plot of position (or velocity) versus time <!-- page: book 24 / pdf 39 --> by incorporating a transducer that gives an electrical output proportional to position (or velocity). With a multiple-trace oscilloscope, the position, velocity, and acceleration waveforms may be combined, giving a display of the type shown in Fig. 1.2.

![Fig. 1.18](figures/fig-1-18.png)

**Fig. 1.18.** Two useful displays of (a) force $F(t)$ and (b) displacement $x(t)$ from which the phase angle $\phi$ can be determined.

Another useful display combines force and displacement [Eq. (1.63)] or force and velocity. This can be done by displaying force and displacement as functions of time, as in Fig. 1.18(a), or by making a plot of displacement as a function of time, as in Fig. 1.18(b). In Fig. 1.18(a), the phase angle $\phi$ would be determined as a fraction of the total period (multiplied by $360^{\circ}$ to obtain the phase angle in degrees). In Fig. 1.18(b), the phase angle is obtained from the relationship

$$
\phi = \sin^{- 1} \frac{B}{A}.
\tag{1.71}
$$

Note that the display must be centered when measuring $A$ and $B$.

Two related harmonic motions with different frequencies are often represented in a display like that of Fig. 1.18(b). If $\omega_2 = \omega_1 + \Delta\omega$ , as in Eq. (1.19), the display will cycle between a straight line ( $\phi = 0, 180^{\circ}$ ), a horizontal or vertical ellipse ( $\phi = 90^{\circ}, 270^{\circ}$ ), and ellipses of other orientations, as $\phi$ advances with a frequency $\Delta\omega/2\pi$ .

When $\omega_2$ and $\omega_1$ are related by the relationship $m\omega_1=n\omega_2$ , where m and n are integers, stable patterns result. These patterns are called Lissajous figures in honor of Jules Antoine Lissajous. Examples of such figures are shown in Fig. 1.19.

![Fig. 1.19](figures/fig-1-19.png)

**Fig. 1.19.** Lissajous figures obtained by displaying $\cos \omega_2 t$ versus $\cos \omega_1 t$, where $m\omega_1 = n\omega_2$ for different integers $m, n$.

<!-- page: book 25 / pdf 40 -->

## 1.11. Normal Modes of Two-Mass Systems

Further understanding of normal modes and normal coordinates of oscillating systems comes from considering the two-mass system in Fig. 1.20(a). The analysis is simplified by letting all three spring constants and both masses be the same. Letting $x_1$ and $x_2$ be the displacements of the two masses, we write the equations of motion:

$$
m \ddot{x}_1 + K x_1 + K (x_1 - x_2) = 0,
$$

and

$$
m \ddot{x}_2 + K x_2 + K (x_2 - x_1) = 0.
\tag{1.72}
$$

In order to find the normal modes, we assume harmonic solutions $x_1 = A_1\cos \omega t$ and $x_2 = A_2\cos \omega t$, and substitute them into Eq. (1.72) to obtain

$$
- \omega^2 A_1 + \frac{2 K}{m} A_1 - \frac{K}{m} A_2 = 0,
$$

and

$$
- \omega^2 A_2 + \frac{2 K}{m} A_2 - \frac{K}{m} A_1 = 0.
$$

Letting $K / m = \omega_0^2$ as before, these equations can be written as

$$
(\omega^2 - 2 \omega_0^2) A_1 + \omega_0^2 A_2 = 0,
$$

and

$$
\omega_0^2 A_1 + \left(\omega^2 - 2 \omega_0^2\right) A_2 = 0.
\tag{1.73}
$$

The normal mode frequencies are obtained by setting the determinant of the coefficients equal to zero:

$$
\left| \begin{array}{cc} \omega^2 - 2 \omega_0^2 & \omega_0^2 \\ \omega_0^2 & \omega^2 - 2 \omega_0^2 \end{array} \right| = 0 = \omega^4 - 4 \omega_0^2 \omega^2 + 4 \omega_0^4 - \omega_0^4,
\tag{1.74}
$$
<!-- note: spurious \boxed frame removed (no box in print) -->

from which $\omega^2 = 2\omega_0^2 \pm \omega_0^2$ and $\omega = \omega_0, \sqrt{3}\omega_0$.

It is easy to deduce the nature of these normal modes. The one with angular frequency $\omega_0 (= K / m)$ describes the two masses moving together in the same <!-- page: book 26 / pdf 41 --> direction $(x_1 = x_2)$ so that the center spring is not stretched. Thus, each mass is acted on by one spring, and the frequency is the same as the one-mass system in Fig. 1.1. The normal mode of higher frequency $\sqrt{3}\omega_0$ consists of the masses moving in opposite directions $(x_1 = -x_2)$, so that the center spring is stretched twice as much as either of the end springs.

![Fig. 1.20](figures/fig-1-20.png)

**Fig. 1.20.** Oscillating systems consisting of two masses and three springs. In (a) the masses move in a line; in (b) they move in a plane, so transverse oscillations are possible as well as longitudinal oscillations.

This result can be obtained in a more formal way by substituting each value of $\omega$ into the Eq. (1.73), in turn, and solving for $A_1$ and $A_2$:

$$
\omega = \omega_0: \quad \left(\omega_0^2 - 2 \omega_0^2\right) A_1 + \omega_0^2 A_2 = 0 \quad \text{from which} \quad A_1 = A_2,
$$

and

$$
\omega = \sqrt{3} \omega_0: \quad(3 \omega_0^2 - 2 \omega_0^2) A_1 + \omega_0^2 A_2 = 0 \quad \text{from which} \quad A_1 = - A_2.
\tag{1.75}
$$

The normal coordinates are thus written as

$$
\psi_1 = x_1 + x_2 \quad \text{and} \quad \psi_2 = x_1 - x_2.
$$

Now, consider the two-mass system in Fig. 1.20(b), where each mass is free to move in two directions. We define four coordinates $\mathbf{x}_1, \mathbf{x}_2, \mathbf{y}_1,$ and $\mathbf{y}_2$. By analogy with the one-dimensional oscillator, we can see that there are now four normal modes: two transverse modes (motion in the y directions) and two longitudinal modes (motion in the x directions). Each longitudinal mode will be higher in frequency than the corresponding transverse mode, as in the one-mass system discussed in Section 1.6.4. Each mode can be described as motion along a normal coordinate. A system given an initial excitation along a single normal coordinate (or vibrating in a single normal mode) would ideally remain in that same normal mode of vibration until it runs out of energy. We will return to this subject in a later chapter.

## 1.12. Nonlinear Vibrations of a Simple System

Thus far, we have dealt almost exclusively with linear systems in which the restoring force is proportional to the displacement. Vibrations of such a system are harmonic; the equations of motion are linear differential equations. The sum of any two solutions to a linear differential equation is itself a solution. Thus, we construct a linear combination of simple solutions to fit the particular requirements of the problem of interest; this is known as the principle of superposition.

Nonlinear equations are more difficult to solve. Vibrations of a nonlinear system can no longer be expected to be simple harmonic motion. The principle of superposition does not hold; doubling the force does not necessarily double the response. The response of a nonlinear system may depend on both the frequency and the amplitude of the excitation.

Let us first consider a simple system with a cubic term in the restoring force: $F_{\mathrm{x}} = -kx - bx^3$. One such system could be the mass-spring system in Section 1.6.6, where $b$ is found to be $Ka_0 / a^3$ for transverse oscillations. If the amplitude <!-- page: book 27 / pdf 42 --> is small, the ratio $x^3 / a^3$ is so small that the cubic force term can be ignored; this is an example of a linear approximation. For increasing amplitude, however, a point is reached where this is no longer advisable.

The nonlinear equation of motion is

$$
m \ddot{x} = - K x - b x^3 - F_0 \cos \omega t.
\tag{1.76}
$$

As a first approximation to $x$, we select $x_1 = A\cos \omega t$ and substitute into the right hand side of Eq. (1.76) to obtain a second approximation

$$
m \ddot{x}_2 = - K A \cos \omega t - b A^3 \cos^3 \omega t - F_0 \cos \omega t,
\tag{1.77}
$$

where $x_2$ is the second approximation to the exact value of $x$.

Using the identity $\cos^3 x = 3 / 4\cos x + 1 / 4\cos 3x$ gives

$$
\ddot{x}_2 = - \left(\frac{K A}{m} + \frac{3 b A^3}{4 m} + \frac{F_0}{m}\right) \cos \omega t - \frac{b A^3}{4 m} \cos 3 \omega t.
\tag{1.78}
$$

Integration of Eq. (1.78) gives

$$
x_2 = \left(\frac{K A}{m \omega^2} + \frac{3 b A^3}{4 m \omega^2} + \frac{F_0}{m \omega^2}\right) \cos \omega t + \frac{b A^3}{36 m \omega^2} \cos 3 \omega t.
\tag{1.79}
$$

This process of successive approximation, sometimes called Duffing's method, works well if $b$, $A$, and $F_0$ are sufficiently small. Note that the term $bx^3$ in the force is responsible for the generation of a third harmonic (cos $3\omega t$ term in the expression for $x_2$).

If we equate the $\cos \omega t$ term in Eq. (1.79) to $A\cos \omega t$, which was our first approximation for $x$, we obtain

$$
A \omega^2 = \frac{K}{m} A + \frac{3bA^3}{4m} + \frac{F_0}{m}
$$

or

$$
A^2 = \frac{4 m}{3 b} \left(\omega^2 - \frac{K}{m} - \frac{F_0}{m A}\right).
\tag{1.80}
$$

The relationship of amplitude to frequency (for a given driving force $F_0$ ) from Eq. (1.80) is shown in Fig. 1.21. Note that the curve is double valued for a certain range of frequency. The dotted curve, obtained by setting $F_0=0$ in Eq. (1.80), describes free oscillations of the system.

When $b$ is positive, the effective spring constant increases with amplitude; we call this a hardening spring system. In a hardening spring system, the free-oscillation frequency increases with amplitude. When $b$ is negative, the effective spring constant and the frequency decrease with increasing amplitude; this is called a softening spring system. Response curves for softening and hardening spring systems are shown in Fig. 1.22. Damping has been added in order to limit the amplitude.

Many other types of nonlinear oscillators exist in physics, and their equations of motion are, in general, more difficult to solve than the one we have <!-- page: book 28 / pdf 43 --> briefly discussed. In an oscillator with several normal modes (and normal coordinates $\psi_1,\psi_2,\ldots ,\psi_j$), the spring constant $K_i$ used in the equation describing the normal mode may include a function of other normal coordinates: $K_i = K^0 + K^1(\psi_j)$. In general, this leads to coupling between the normal modes at a finite amplitude of oscillation. Forces resulting from this nonlinear coupling may be added to the driving force in the equation of motion:

![Fig. 1.21](figures/fig-1-21.png)

**Fig. 1.21.** Amplitude versus frequency for a nonlinear oscillating system. The dashed curve represents free oscillations.

$$
m_i \ddot{\psi}_i + R \dot{\psi}_i + K^{\circ} \psi_i = f (t) + \sum F_{i j} (\psi_j).
\tag{1.81}
$$

In musical instruments, we encounter quite a number of cases where the forcing function $f(t)$ depends upon the vibration amplitude of the system being driven. The force between a violin bow and string, for example, depends upon their relative velocities, and the air flow through a clarinet reed depends upon the pressure difference across it. Nonlinearities of these types, however, are quite different from the nonlinear vibrations of simple systems discussed in this section.

![Fig. 1.22](figures/fig-1-22.png)

**Fig. 1.22.** (a) Response curves for oscillating system with softening spring behavior at small and large amplitudes. (b) Response curve for hardening spring behavior. (c) Response curve illustrating amplitude jumps at certain frequencies that lead to hysteresis.

<!-- page: book 29 / pdf 44 -->

## Appendix A.1. Alternative Ways of Expressing Harmonic Motion

We have written the solutions to the equation $\ddot{x} +\omega_0^2 x = 0$ in three ways:

$$
x = A \cos(\omega_0 t + \phi),
\tag{1.2}
$$

$$
x = B \cos \omega_0 t + C \sin \omega_0 t,
\tag{1.3}
$$

and

$$
x = \mathrm{Re} (\tilde{A} e^{j \omega_0 t}),
\tag{A1.1}
$$

where

$$
\widetilde{A} = A e^{j \phi} = A \cos \phi + j A \sin \phi .
\tag{A1.2}
$$

In order to establish a relationship between these constants, we can expand the cosine in Eq. (1.2):

$$
x = A \cos \phi \cos \omega_0 t - A \sin \phi \sin \omega_0 t.
\tag{A1.3}
$$

Comparison with Eq. (1.3) gives the relationships

$$
\begin{array}{l} B = A \cos \phi , \\ C = - A \sin \phi , \end{array}
$$
<!-- note: spurious \left| \right| bars removed (no bars in print) -->

and

$$
\phi = \operatorname{arc} \tan(- C / B).
\tag{A1.4}
$$

Comparing Eq. (1.3) with Eq. (A1.2), it is clear that

$$
\mathrm{Re} (\widetilde{A}) = A \cos \phi = B,
$$

and

$$
\operatorname{Im} (\tilde{A}) = A \sin \phi = - C.
$$

Yet, a fourth useful form is obtained by writing $x = De^{pt}$ and noting that this will be a solution to the differential equation when $p^2 = -\omega_0^2$ or $p = \pm i\omega_0$. The general solution can then be written as

$$
x = \tilde{D} e^{j \omega_0 t} + \tilde{D}^{*} e^{- j \omega_0 t}.
\tag{A1.5}
$$

$\widetilde{D}$ and $\widetilde{D}^*$ are complex conjugates, as are $e^{j\omega_0t}$ and $e^{-j\omega_0t}$, of course; thus, the general solution is real (since any number added to its complex conjugate is real).

Expanding the exponentials in Eq. (A1.5) gives

$$
x = \widetilde{D} \cos \omega_0 t + j \widetilde{D} \sin \omega_0 t + \widetilde{D}^{*} \cos \omega_0 t - j D^{*} \sin \omega_0 t.
$$

Comparison with Eq. (A1.1) gives

$$
\widetilde{D} + \widetilde{D}^{*} = 2 \operatorname{Re} (\widetilde{D}) = A \cos \phi ,
$$

<!-- page: book 30 / pdf 45 -->

and

$$
j (\tilde{D} - \tilde{D}^{*}) = - 2 \operatorname{Im} (\tilde{D}) = - A \sin \phi .
\tag{A1.6}
$$

To summarize, we have four forms of the solution given by Eqs. (1.2), (1.3), (A1.1), and (A1.5). Each form includes two arbitrary constants. Although in Eqs. (A1.1) and (A1.5) the constants are complex, $x$ is real in each case. In Eq. (A1.5), the real displacement $x$ is obtained by taking the real part of a complex displacement $x$; in Eq. (A1.5), however, the real displacement is obtained by adding two terms that are complex conjugates.

## Appendix A.2. Equivalent Electrical Circuit for a Simple Oscillator

Many mechanical systems are mathematically equivalent to corresponding electrical systems. It is often helpful to represent a mechanical oscillating system by an equivalent electrical circuit, so that electrical network theory can be applied. The simple mechanical oscillator in Fig. 1.11 [and in Fig. A1.1(a)], for example, can be represented by the equivalent electrical circuit in Fig. A1.1(c). In the two electrical circuits, we identify velocity $\dot{x}$ with current i, displacement x with charge q, and force $f(t)$ with voltage $v(t)$ . Mass m is then analogous to inductance L and stiffness to reciprocal capacitance l/C; resistance R appears in both circuits.

The mechanical and electrical impedances are

$$
Z_{\mathrm{m}} = R + j X_{\mathrm{m}} = R + j (\omega m - K / \omega),
\tag{A1.7a}
$$

and

$$
Z_{\mathrm{e}} = R + j X_{\mathrm{e}} = R + j (\omega L - 1 / \omega C).
\tag{A1.7b}
$$

The resonance frequencies are

$$
f_0 = \frac{1}{2 \pi} \sqrt{\frac{K}{m}},
$$

![Fig. A1.1](figures/fig-1-a1-01.png)

**Fig. A1.1.** (a) A simple mechanical oscillator. (b) Its equivalent electrical circuit. (c) Circuit of electrical analogs.

<!-- page: book 31 / pdf 46 -->

![Fig. A1.2](figures/fig-1-a1-02.png)

**Fig. A1.2.** Mechanical oscillating systems and their equivalent electrical circuits.

and

$$
f_0 = \frac{1}{2 \pi \sqrt{L C}}.
\tag{A1.8}
$$

The oscillator in Fig. A1.1(a) is represented by a series circuit, because all the elements experience the same displacement x. If the force were applied to the end of the spring opposite the mass, as in Fig. A1.2(a), the system would be represented by the parallel circuit shown in Fig. A1.2(b). Similarly, the system in Fig. A1.2(c) has the equivalent circuit shown in Fig. A1.2(d).

The reciprocal of electrical impedance is electrical admittance. In mechanical systems, the reciprocal of impedance is called mechanical admittance or mobility. Mobility Y is velocity divided by force.

Note that the oscillating system in Fig. A1.2(a) is represented by a circuit [Fig. A1.2(b)] in which the two reactive elements $(1 / K$ and $m)$ are in parallel.

![Fig. A1.3](figures/fig-1-a1-03.png)

**Fig. A1.3.** Frequency response of the oscillating system shown in Fig. A1.2(a) as represented by the equivalent circuit in Fig. A1.2(b).

<!-- page: book 32 / pdf 47 -->

At the natural frequency $\omega_0$ , $\dot{x}$ has a minimum rather than a maximum value (although the velocity of the mass $\dot{x}_m$ does not). This behavior is called an antiresonance rather than a resonance. At an antiresonance, the driving point impedance reaches its maximum value and the admittance (mobility) reaches a minimum.

## References

- Arnold, T.W., and Case, W. (1982). Nonlinear effects in a simple mechanical system. Am. J. Phys. 50, 220.

- Beyer, R.T. (1974). “Nonlinear Acoustics” (Naval Sea Systems Command), Chapter 2.

- Crawford, F.S. Jr. (1965). “Waves.” Berkeley Physics, Vol. 3, Chapter 1. McGraw-Hill, New York.

- Fletcher, N.H. (1982). Transient response and the musical characteristics of bowed-string instruments. Proc. Wollongong Coop. Workshop on the Acoustics of Stringed Instruments (A. Segal, ed.). University of Wollongong, Australia.

- Kinsler, L.E., Frey, A.R., Coppens, A.B., and Sanders, J.V. (1982). “Fundamentals of Acoustics,” 3rd ed., Chapter 1. Wiley, New York.

- Lee, E.W. (1960). Non-linear vibrations. Contemp. Phys. 2, 143.

- Main, I.G. (1978). “Vibrations and Waves in Physics.” Cambridge Univ. Press, London and New York.

- Morse, P.M. (1948). “Vibration and Sound,” 2nd ed., Chapter 2. McGraw-Hill, New York. Reprinted 1976, Acoustical Soc. Am., Woodbury, New York.

- Rossing, T.D. (1982). “The Science of Sound,” Addison-Wesley, Reading, Massachusetts.

- Skudrzyk, E. (1968). “Simple and Complex Vibrating Systems,” Chapters 1 and 2. Pennsylvania State University, University Park, Pennsylvania.
