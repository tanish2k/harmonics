---
chapter: 4
title: "Coupled Vibrating Systems"
part: 1
book_pages: 95-124
pdf_pages: 110-139
stage: 2-transcribed
source_sha256: b784c3251102bead11f39a30a506441eb8833bd00c4e4b3628c22d60d9833675
generated_by: uv run harmonics-ingest assemble (edit pages/*.md, not this file)
---

<!-- page: book 95 / pdf 110 -->

# Chapter 4. Coupled Vibrating Systems

## 4.1. Coupling Between Two Identical Vibrators

In Chapter 1, we considered the free vibrations of a two-mass system with three springs of equal stiffness; we found that there were two normal modes of vibration. Such a system could have been viewed as consisting of two separate mass/spring vibrators coupled together by the center spring (see Fig. 1.20). If the coupling spring were made successively weaker, the two modes would become closer and closer in frequency.

A similar behavior is exhibited by two simple pendulums connected by a spring, as in Fig. 4.1. Each pendulum, vibrating independently at small amplitude, has a frequency given by

$$
f_0 = \frac{1}{2 \pi} \sqrt{\frac{g}{l}},
$$

where $l$ is the length of the pendulum and $g$ is the acceleration of gravity. The coupled system has two normal modes of vibration given by

$$
f_1 = \frac{1}{2 \pi} \sqrt{\frac{g}{l}} \quad \text{and} \quad f_2 = \frac{1}{2 \pi} \sqrt{\left(\frac{g}{l} + \frac{2 K_{\mathrm{c}}}{m}\right)},
\tag{4.1}
$$

where $K_c$ is the spring constant and m is mass. The pendulums move in phase in the mode of lower frequency and in opposite phase in the mode of higher frequency.

The coupling can be expressed in terms of a coupling frequency $\omega_{\mathrm{c}} = \sqrt{K_{\mathrm{c}} / m}$, in which case $\omega_1^2 = \omega_0^2$ and $\omega_2^2 = \omega_0^2 + 2\omega_{\mathrm{c}}^2$. If either pendulum is clamped in place, the other pendulum oscillates at a frequency $\omega^2 = \omega_0^2 + \omega_{\mathrm{c}}^2$. This is not a normal mode frequency, however. If the system is started with pendulum A at its rest position and pendulum B in a displaced position, for example, the resulting motion changes with time. During each swing, pendulum B gives up some of its motion to pendulum A until pendulum B finds itself at rest and pendulum A has all the motion. Then, the process reverses. The exchange of energy between the two pendulums takes place at a rate that depends on the coupling frequency $\omega_{\mathrm{c}}$.

<!-- page: book 96 / pdf 111 -->

![Fig. 4.1](figures/fig-4-01.png)

**Fig. 4.1.** Two simple pendulums coupled by a spring.

## 4.2. Normal Modes

Solution of the equations of motion to obtain the normal modes is relatively easy in this case. The equations of motion for small vibrations are

$$
m \ddot{x}_{\mathrm{A}} + \frac{m g}{l} x_{\mathrm{A}} + K (x_{\mathrm{A}} - x_{\mathrm{B}}) = 0,
\tag{4.2a}
$$

and

$$
m \ddot{x}_{\mathrm{B}} + \frac{m g}{l} x_{\mathrm{B}} + K (x_{\mathrm{B}} - x_{\mathrm{A}}) = 0.
\tag{4.2b}
$$

These can be rewritten in terms of $\omega_0$ and $\omega_c$, previously defined:

$$
\ddot{x}_{\mathrm{A}} + (\omega_0^2 + \omega_{\mathrm{c}}^2) x_{\mathrm{A}} - \omega_{\mathrm{c}}^2 x_{\mathrm{B}} = 0,
\tag{4.3a}
$$

and

$$
\ddot{x}_{\mathbf{B}} + (\omega_0^2 + \omega_{\mathrm{c}}^2) x_{\mathbf{B}} - \omega_{\mathrm{c}}^2 x_{\mathbf{A}} = 0.
\tag{4.3b}
$$

If the two equations are added together, we obtain

$$
\frac{d^2}{d t^2} (x_{\mathrm{A}} + x_{\mathrm{B}}) + \omega_0^2 (x_{\mathrm{A}} + x_{\mathrm{B}}) = 0.
\tag{4.4a}
$$

If they are subtracted, we obtain

$$
\frac{d^2}{d t^2} (x_{\mathrm{A}} - x_{\mathrm{B}}) + (\omega_0^2 + 2 \omega_{\mathrm{c}}^2) (x_{\mathrm{A}} - x_{\mathrm{B}}) = 0.
\tag{4.4b}
$$

These are equations for simple harmonic motion. In the first, the variable is $(x_{\mathrm{A}} + x_{\mathrm{B}})$ , and the frequency is $\omega_0/2\pi$ . In the second, the variable is $(x_{\mathrm{A}} - x_{\mathrm{B}})$ , and the frequency is $\sqrt{\omega_0^2 + 2\omega_c^2}/2\pi$ . These represent the two normal modes described previously.

It is sometimes desirable to define normal coordinates $q_1$ and $q_2$ along which displacements can take place independently. In this case, $\mathbf{q}_1 = \mathbf{x}_{\mathrm{A}} + \mathbf{x}_{\mathrm{B}}$ <!-- page: book 97 / pdf 112 --> and $\mathbf{q}_2 = \mathbf{x}_{\mathrm{A}} - \mathbf{x}_{\mathrm{B}}$; the normal coordinates are rotated $45^{\circ}$ from the old, as shown in Fig. 4.2. Thus, the transformation from $(x_{\mathrm{A}}, x_{\mathrm{B}})$, the coordinates of the individual pendulum, to $(q_1, q_2)$, the normal coordinates, can be found geometrically. In mode 1, the system oscillates along the coordinate $q_1$ with amplitude $Q_1$ and angular frequency $\omega_1$, and in mode 2 it oscillates along $q_2$ with amplitude $Q_2$ and angular frequency $\omega_2$. [The actual frequencies are given by Eq. (4.1).] Thus, $x_{\mathrm{A}}$ and $x_{\mathrm{B}}$ can be written as

![Fig. 4.2](figures/fig-4-02.png)

**Fig. 4.2.** Relationship of the normal coordinates $(q_1, q_2)$ of two coupled oscillators to the individual coordinates $(x_{\mathrm{A}}, x_{\mathrm{B}})$.

$$
x_{\mathrm{A}} = \frac{Q_1}{\sqrt{2}} \cos \omega_1 t + \frac{Q_2}{\sqrt{2}} \cos \omega_2 t,
\tag{4.5a}
$$

and

$$
x_{\mathrm{B}} = \frac{Q_1}{\sqrt{2}} \cos \omega_1 t - \frac{Q_2}{\sqrt{2}} \cos \omega_2 t.
\tag{4.5b}
$$

$Q_1$ and $Q_2$ are determined by the initial displacements.

If the system is given an initial displacement $x_{\mathbf{A}}(0) = A_0$, $x_{\mathbf{B}}(0) = 0$, then $Q_1 = A_0 / \sqrt{2}$, $Q_2 = A_0 / \sqrt{2}$, and Eqs. (4.5) become

$$
x_{\mathrm{A}} = \frac{A_0}{2} (\cos \omega_1 t + \cos \omega_2 t),
\tag{4.6a}
$$

and

$$
x_{\mathrm{B}} = \frac{A_0}{2} (\cos \omega_1 t - \cos \omega_2 t).
\tag{4.6b}
$$

These equations can be rewritten:

$$
x_{\mathrm{A}} = A_0 \cos \left(\frac{\omega_2 - \omega_1}{2} t\right) \cos \left(\frac{\omega_2 + \omega_1}{2} t\right),
\tag{4.7a}
$$

<!-- page: book 98 / pdf 113 -->

![Fig. 4.3](figures/fig-4-03.png)

**Fig. 4.3.** Motion of two coupled pendulums with flashlight bulbs attached to the bobs. Pendulum B had an initial displacement; pendulum A had none. Note the exchange of kinetic energy at a rate $\omega_m / \pi$, and also note the effect of damping (from French, 1971).

and

$$
x_{\mathrm{B}} = A_0 \sin \left(\frac{\omega_2 - \omega_1}{2} t\right) \sin \left(\frac{\omega_2 + \omega_1}{2} t\right).
\tag{4.7b}
$$

These can be interpreted as oscillations at a frequency $\bar{\omega} = (\omega_2 + \omega_1) / 2$ with the amplitude modulated at a frequency $\omega_m = (\omega_2 - \omega_1) / 2$. Note that the oscillations of the two pendulums at frequency $\bar{\omega}$ are $90^{\circ}$ different in phase, and so are the oscillations in the amplitude at frequency $\omega_m$. The photograph of two coupled pendulums in Fig. 4.3 illustrates this.

## 4.3. Weak and Strong Coupling

In the case we have been discussing, the average frequency and modulation frequency are

$$
\bar{f} = \frac{\omega_2 + \omega_1}{4 \pi} = \frac{1}{4 \pi} (\sqrt{\omega_0^2 + 2 \omega_{\mathrm{c}}^2} + \omega_0),
\tag{4.8}
$$

and

$$
f_m = \frac{\omega_2 - \omega_1}{4 \pi} = \frac{1}{4 \pi} (\sqrt{\omega_0^2 + 2 \omega_{\mathrm{c}}^2} - \omega_0).
$$

In the weak coupling case, $\omega_{\mathrm{c}} \ll \omega_0$, so we can write

$$
\bar{f} = \frac{1}{4 \pi} \Bigg[ \omega_0 \bigg(1 + \frac{2 \omega_{\mathrm{c}}^2}{\omega_0^2} \bigg)^{1 / 2} + \omega_0 \Bigg ] \simeq \frac{\omega_0}{2 \pi} \bigg(1 + \frac{\omega_{\mathrm{c}}^2}{2 \omega_0^2} \bigg),
\tag{4.9a}
$$

and

$$
f_m = \frac{1}{4 \pi} \left[ \omega_0 \left(1 + \frac{2 \omega_{\mathrm{c}}^2}{\omega_0^2}\right)^{1 / 2} - \omega_0 \right] \simeq \frac{\omega_{\mathrm{c}}^2}{4 \pi \omega_0}.
\tag{4.9b}
$$

When the coupling is weak, we can neglect the energy stored in the coupling <!-- page: book 99 / pdf 114 --> spring and characterize the motion as an interchange of energy between pendulum A and pendulum B at a rate given by $f_m$. The pendulum whose amplitude is increasing is the one that is lagging in phase by $90^{\circ}$, as expected for a vibrator absorbing power from a driving force at resonance. The two pendulums alternate as the driver and the driven. When it comes to rest, the driver suddenly changes phase by $180^{\circ}$ so that it can become the driven vibrator.

![Fig. 4.4](figures/fig-4-04.png)

**Fig. 4.4.** Motion of two strongly coupled pendulums with $\omega_{\mathrm{c}} = 2\omega_0$.

In the case where $\omega_{\mathrm{c}} = 2\omega_0$ (a strong coupling), $\bar{f} = 2f_0$ and $f_m = f_0$. The modulation frequency is half the average frequency, so the excursions are alternately large and small. The kinetic energy is exchanged rapidly between the two bobs, as shown in Fig. 4.4. The normal mode frequencies in this case are in a $3:1$ ratio: $f_1 = f_0$ and $f_2 = 3f_0$. The initial conditions that give the motion in Fig. 4.4 are $x_{\mathrm{A}}(0) = A_0$ and $x_{\mathrm{B}}(0) = 0$; that is, bob B is held at its rest point while bob A is displaced and both are released together.

Note that the motions shown in Fig. 4.4 are described by Eqs. (4.6a) and (4.6b), but they could also be obtained graphically from Fig. 4.2 by marking off appropriate time intervals between $A_0 / 2$ and $-A_0 / 2$ along both the $q_1$ and $q_2$ axes. The displacements $x_{\mathrm{A}}$ and $x_{\mathrm{B}}$ at each time are found by projecting $q_1(t)$ and $q_2(t)$ on the appropriate axis and adding them.

In the case of two coupled pendulums, the lower frequency $\omega_1$ is independent of the coupling strength; this is not true of all coupled oscillations. What is generally true, however, is that the separation between $\omega_1$ and $\omega_2$ increases with the coupling strength, as shown in Fig. 4.5.

![Fig. 4.5](figures/fig-4-05.png)

**Fig. 4.5.** Dependence of the mode frequencies on the coupling strength for two coupled pendulums.

<!-- page: book 100 / pdf 115 -->

## 4.4. Forced Vibrations

We have seen how in a two-mass vibrating system, the motion of each mass can be described as a superposition of two normal modes. For free vibrations, the amplitudes and phases are determined by the initial conditions. In a system driven in steady state, on the other hand, the amplitudes and phases depend upon the driving frequency. Our intuition tells us that large amplitudes will occur when the driving frequency is close to one of the normal mode frequencies.

Consider the two-mass system in Fig. 4.6. The normal mode angular frequencies are $\omega_1 = \sqrt{K / m} = \omega_0$ and $\omega_2 = \sqrt{(K / m) + (2K_{\mathrm{c}} / m)} = \sqrt{\omega_0^2 + 2\omega_{\mathrm{c}}^2}$. Suppose that a driving force $F_0\cos \omega t$ is applied to mass $A$. The equations of motion are

$$
\ddot{x}_{\mathrm{A}} + (\omega_0^2 + \omega_{\mathrm{c}}^2) x_{\mathrm{A}} - \omega_{\mathrm{c}}^2 x_{\mathrm{B}} = \frac{F_0}{m} \cos \omega t,
\tag{4.10a}
$$

and

$$
\ddot{x}_{\mathbf{B}} + (\omega_0^2 + \omega_{\mathbf{c}}^2) x_{\mathbf{B}} - \omega_{\mathbf{c}}^2 x_{\mathbf{A}} = 0.
\tag{4.10b}
$$

Again, we introduce normal coordinates $q_1 = x_{\mathrm{A}} + x_{\mathrm{B}}$ and $q_2 = x_{\mathrm{A}} - x_{\mathrm{B}}$; we add and subtract Eqs. (4.10a) and (4.10b) to obtain

$$
\ddot{q}_1 + \omega_1^2 q_1 = \frac{F_0}{m} \cos \omega t,
\tag{4.11a}
$$

and

$$
\ddot{q}_2 + \omega_2^2 q_2 = \frac{F_0}{m} \cos \omega t,
\tag{4.11b}
$$

where $\omega_1^2 = \omega_0^2$ and $\omega_2^2 = \omega_0^2 + 2\omega_{\mathrm{c}}^2$. Note that the same driving force appears in both normal mode equations.

These are the equations of two harmonic oscillators with natural frequencies $\omega_1$ and $\omega_2$ and with no damping. The steady-state solutions are [see Eq. (1.39)]

$$
q_1 = \frac{F_0 / m}{\omega_1^2 - \omega^2} \cos \omega t,
\tag{4.12a}
$$

and

$$
q_2 = \frac{F_0 / m}{\omega_2^2 - \omega^2} \cos \omega t.
\tag{4.12b}
$$

![Fig. 4.6](figures/fig-4-06.png)

**Fig. 4.6.** Two-mass oscillator (compare Fig. 4.1.).

<!-- page: book 101 / pdf 116 -->

The displacements of the masses A and B are

$$
\begin{array}{l} x_{\mathrm{A}} = \frac{q_1 + q_2}{2} = \frac{F_0}{2 m} \frac{\omega_1^2 - \omega^2 + \omega_2^2 - \omega^2}{(\omega_1^2 - \omega^2) (\omega_2^2 - \omega^2)} \cos \omega t \\ = \frac{F_0}{m} \frac{(\omega_1^2 + \omega_{\mathrm{c}}^2) - \omega^2}{(\omega_1^2 - \omega^2) (\omega_2^2 - \omega^2)} \cos \omega t, \end{array}
\tag{4.13a}
$$

and

$$
\begin{array}{l} x_{\mathrm{B}} = \frac{q_1 - q_2}{2} = \frac{F_0}{2 m} \frac{\omega_2^2 - \omega^2 - \omega_1^2 + \omega^2}{(\omega_1^2 - \omega^2) (\omega_2^2 - \omega^2)} \cos \omega t \\ = \frac{F_0}{m} \frac{\omega_{\mathrm{c}}^2}{(\omega_1^2 - \omega^2) (\omega_2^2 - \omega^2)} \cos \omega t. \end{array}
\tag{4.13b}
$$

The steady-state displacement amplitudes as functions of $\omega$, from Eq. (4.13), are shown in Fig. 4.7(a). Below the first resonance $\omega_1$, the displacements $x_{\mathrm{A}}$ and $x_{\mathrm{B}}$ are in the same direction, whereas above the second resonance $\omega_2$, they are in opposite directions. With no damping, the amplitudes approach infinity at the resonance and the phase jumps abruptly. If damping were included, the phase would vary smoothly as one goes through the resonances.

Note that at a frequency $\omega_A$ lying between $\omega_1$ and $\omega_2$ , $x_A$ goes to zero. This is called an antiresonance, and it occurs at the natural frequency at which mass B would oscillate if mass A were fixed. We can easily calculate this frequency using Eq. (4.13a). $x_A$ goes to zero when

$$
\omega^2 = \omega_1^2 + \omega_{\mathbf{c}}^2 = \omega_{\mathbf{A}}^2 = \omega_2^2 - \omega_{\mathbf{c}}^2.
\tag{4.14}
$$

At this frequency, $\omega_1^2 -\omega^2 = -\omega_c^2$ and $\omega_2^2 - \omega^2 = \omega_{\mathrm{c}}^2$, so Eq. (4.13b) gives the result

$$
\left. \frac{x_{\mathrm{B}}}{\cos \omega t} \right|_{\omega_{\mathrm{A}}} = \frac{F_0}{m} \frac{\omega_{\mathrm{c}}^2}{\left(- \omega_{\mathrm{c}}^2\right) \left(\omega_{\mathrm{c}}^2\right)} = \frac{- F_0}{m} \frac{1}{\omega_{\mathrm{c}}^2} = \frac{- F_0}{K_{\mathrm{c}}}.
$$

This result appears somewhat paradoxical, for it says that at $\omega = \omega_{\mathrm{A}}$ the driven mass does not move but the other mass does. There are several ways to deal with this paradox (for example, any real driving force cannot have a single frequency $\omega$, because this would imply that it has existed since $t = -\infty$), but it is perhaps best to note that the paradox does not exist in a real system with damping, however small. In such a system, $x_{\mathrm{A}}$ and $x_{\mathrm{B}}$ both have minimum values at $\omega_{\mathrm{A}}$, but neither one is zero.

The response of a similar system with damping is shown in Fig. 4.8. If $\omega_1$ and $\omega_2$ are separated by an amount that is several times greater than their line widths, then the two normal modes are excited independently at these frequencies. Below $\omega_1$, both masses move in phase with the driving force. At $\omega_1$, they lag the driving force by $90^{\circ}$ (see Fig. 1.8), and above $\omega_1$, the phase difference is $180^{\circ}$. Between $\omega_A$ and $\omega_2$, mass A again moves in phase with the driving force, while above $\omega_2$ mass B does so.

<!-- page: book 102 / pdf 117 -->

![Fig. 4.7](figures/fig-4-07.png)

**Fig. 4.7.** Frequency response of the two-mass coupled system in Fig. 4.6 to a driving force applied to mass A. (a) Amplitudes of $x_{\mathrm{A}}$ and $x_{\mathrm{B}}$. (b) Absolute values of amplitude on a logarithmic scale. (c) Phases of masses A and B with respect to the driving force.

<!-- page: book 103 / pdf 118 -->

![Fig. 4.8](figures/fig-4-08.png)

**Fig. 4.8.** (a) Amplitude of mass A or mass B as functions of driving frequency when a force is applied to mass A. (b) Phases of masses A and B with respect to the driving force. (c) Phase difference between $x_{\mathrm{A}}$ and $x_{\mathrm{B}}$.

## 4.5. Coupled Electrical Circuits

We have already seen in Chapter 1 the usefulness of equivalent electrical circuits in understanding mechanical oscillatory systems. We will now consider some examples of coupled electrical circuits that are the bases of useful equivalent circuits.

The electrical circuit shown in Fig. 4.9 consists of two RLC circuits having natural frequencies $\omega_a$ and $\omega_b$ when there is no coupling:

$$
\omega_{\mathrm{a}} = \frac{1}{\sqrt{L_{\mathrm{a}} C_{\mathrm{a}}}} \quad \text{and} \quad \omega_{\mathrm{b}} = \frac{1}{\sqrt{L_{\mathrm{b}} C_{\mathrm{b}}}}.
$$

![Fig. 4.9](figures/fig-4-09.png)

**Fig. 4.9.** Two RLC circuits coupled by mutual inductance $M$.

<!-- page: book 104 / pdf 119 -->

We consider the effect of coupling through the mutual inductance M existing between the two inductors. The voltage equations in the two loops are

$$
L_{\mathrm{a}} \frac{d i_{\mathrm{a}}}{d t} + M \frac{d i_{\mathrm{b}}}{d t} + R_{\mathrm{a}} i_{\mathrm{a}} + \frac{1}{C_{\mathrm{a}}} \int i_{\mathrm{a}} d t = 0,
$$

and

$$
L_{\mathrm{b}} \frac{d i_{\mathrm{b}}}{d t} + M \frac{d i_{\mathrm{a}}}{d t} + R_{\mathrm{b}} i_{\mathrm{b}} + \frac{1}{C_{\mathrm{b}}} \int i_{\mathrm{b}} d t = 0.
\tag{4.15}
$$

Differentiating and dividing by $L_{\mathrm{a}}$ and $L_{\mathrm{b}}$ gives

$$
\ddot{i}_{\mathrm{a}} + \frac{M}{L_{\mathrm{a}}} \ddot{i}_{\mathrm{b}} + \frac{R_{\mathrm{a}}}{L_{\mathrm{a}}} \dot{i}_{\mathrm{a}} + \frac{1}{L_{\mathrm{a}} C_{\mathrm{a}}} i_{\mathrm{a}} = 0,
$$
<!-- note: double dot on the first i_a lost; spurious \boxed frame removed (no box in print) -->

and

$$
\ddot{i_{\mathrm{b}}} + \frac{M}{L_{\mathrm{b}}} \ddot{i_{\mathrm{a}}} + \frac{R_{\mathrm{b}}}{L_{\mathrm{b}}} \dot{i_{\mathrm{b}}} + \frac{1}{L_{\mathrm{b}} C_{\mathrm{b}}} i_{\mathrm{b}} = 0.
$$

Assuming harmonic solutions $i_{\mathrm{a}} = I_{\mathrm{a}}e^{j\omega t}$ and $i_{\mathrm{b}} = I_{\mathrm{b}}e^{j\omega t}$, replacing $1 / L_{\mathrm{a}}C_{\mathrm{a}}$ and $1 / L_{\mathrm{b}}C_{\mathrm{b}}$ by $\omega_{\mathrm{a}}^2$ and $\omega_{\mathrm{b}}^2$, and assuming $R_{\mathrm{a}}$ and $R_{\mathrm{b}}$ to be small, we obtain

$$
(\omega^2 - \omega_{\mathrm{a}}^2) I_{\mathrm{a}} = - \omega^2 \frac{M}{L_{\mathrm{a}}} I_{\mathrm{b}},
$$

and

$$
(\omega^2 - \omega_{\mathrm{b}}^2) I_{\mathrm{b}} = - \omega^2 \frac{M}{L_{\mathrm{b}}} I_{\mathrm{a}}.
\tag{4.16}
$$

Multiplying these two equations together gives

$$
(\omega^2 - \omega_{\mathrm{a}}^2) (\omega^2 - \omega_{\mathrm{b}}^2) = \omega^4 \frac{M^2}{L_{\mathrm{a}} L_{\mathrm{b}}} = k^2 \omega^4,
\tag{4.17}
$$
<!-- note: bold M -> M (the mutual inductance of Eq. (4.16), not a matrix) -->

where $k^2 = M^2 / L_{\mathrm{a}}L_{\mathrm{b}}$ is the coupling coefficient. Solving for $\omega$ gives the resonance frequencies.

A particularly simple case occurs when $\omega_{\mathrm{a}}^2 = \omega_{\mathrm{b}}^2$. Then,

$$
\begin{array}{c} (\omega^2 - \omega_{\mathrm{a}}^2)^2 = k^2 \omega^4, \\ \omega^2 - \omega_{\mathrm{a}}^2 = \pm k \omega^2, \end{array}
$$

and

$$
\omega = \pm \frac{\omega_{\mathrm{a}}}{\sqrt{1 \pm k}}.
$$

The two positive frequencies are

$$
\omega_1 = \frac{\omega_{\mathrm{a}}}{\sqrt{1 + k}} \quad \text{and} \quad \omega_2 = \frac{\omega_{\mathrm{a}}}{\sqrt{1 - k}}
\tag{4.18}
$$

<!-- page: book 105 / pdf 120 -->

![Fig. 4.10](figures/fig-4-10.png)

**Fig. 4.10.** Behavior of the circuit of Fig. 4.9 for three values of the coupling constant $k$.

The current amplitudes for three different values of coupling are shown in Fig. 4.10. With tight coupling, a pronounced dip occurs between the peaks at $\omega_1$ and $\omega_2$.

If the two circuits are identical $(L_{\mathrm{a}} = L_{\mathrm{b}} = L$ and $C_\mathrm{a} = C_\mathrm{b} = C)$,

$$
\omega_1 = \frac{1}{\sqrt{C (L + M)}} \quad \text{and} \quad \omega_2 = \frac{1}{\sqrt{C (L - M)}}.
\tag{4.19}
$$

These values are shown in Fig. 4.11.

Next, we consider the circuit shown in Fig. 4.12, which consists of two $LC$ circuits plus a coupling capacitor $C_c$. The differential equations are

$$
L_{\mathrm{a}} \ddot{i}_{\mathrm{a}} + \frac{1}{C_{\mathrm{a}}} i_{\mathrm{a}} + \frac{1}{C_{\mathrm{c}}} (i_{\mathrm{a}} - i_{\mathrm{b}}) = 0,
$$

![Fig. 4.11](figures/fig-4-11.png)

**Fig. 4.11.** Variation of modal frequencies with mutual inductance $M$ of identical coupled circuits.

<!-- page: book 106 / pdf 121 -->

![Fig. 4.12](figures/fig-4-12.png)

**Fig. 4.12.** Two $LC$ circuits coupled by a coupling capacitor $C_c$.

and

$$
L_{\mathrm{b}} \ddot{i}_{\mathrm{b}} + \frac{1}{C_{\mathrm{b}}} i_{\mathrm{b}} + \frac{1}{C_{\mathrm{c}}} (i_{\mathrm{b}} - i_{\mathrm{a}}) = 0.
\tag{4.20}
$$

Again, assuming harmonic solutions, $i_{\mathrm{a}} = I_1e^{j\omega t}$ and $i_{\mathrm{b}} = I_2e^{j\omega t}$, leads to

$$
- \omega^2 I_{\mathrm{a}} + \frac{1}{L_{\mathrm{a}}} \left(\frac{1}{C_{\mathrm{a}}} + \frac{1}{C_{\mathrm{c}}}\right) I_{\mathrm{a}} - \frac{1}{L_{\mathrm{a}} C_{\mathrm{c}}} I_{\mathrm{b}} = 0,
$$

and

$$
- \omega^2 I_{\mathrm{b}} + \frac{1}{L_{\mathrm{b}}} \left(\frac{1}{C_{\mathrm{b}}} + \frac{1}{C_{\mathrm{c}}}\right) I_{\mathrm{b}} - \frac{1}{L_{\mathrm{b}} C_{\mathrm{c}}} I_{\mathrm{a}} = 0,
$$

from which

$$
\left(\omega^2 - \omega_{\mathrm{a}}^2\right) I_{\mathrm{a}} = - \omega_{\mathrm{ac}}^2 I_{\mathrm{b}},
$$
<!-- note: J -> I (current amplitudes I_a, I_b) -->

and

$$
(\omega^2 - \omega_{\mathrm{b}}^2) I_{\mathrm{b}} = - \omega_{\mathrm{bc}}^2 I_{\mathrm{a}},
\tag{4.21}
$$

where $\omega_{\mathrm{a}}^2 = (1 / L_{\mathrm{a}}C_{\mathrm{a}}) + (1 / L_{\mathrm{a}}C_{\mathrm{c}})$, $\omega_{\mathrm{b}}^2 = (1 / L_{\mathrm{b}}C_{\mathrm{b}}) + (1 / L_{\mathrm{b}}C_{\mathrm{c}})$, $\omega_{\mathrm{ac}}^2 = 1 / L_{\mathrm{a}}C_{\mathrm{c}}$, and $\omega_{\mathrm{bc}}^2 = 1 / L_{\mathrm{b}}C_{\mathrm{c}}$. Multiplying the above equations together gives

$$
(\omega^2 - \omega_{\mathrm{a}}^2) (\omega^2 - \omega_{\mathrm{b}}^2) = \frac{1}{L_{\mathrm{a}} L_{\mathrm{b}} C_{\mathrm{c}}^2} = \omega_{\mathrm{ac}}^2 \omega_{\mathrm{bc}}^2.
\tag{4.22}
$$

In the case $\omega_{\mathrm{a}} = \omega_{\mathrm{b}}$, we obtain

$$
\left(\omega^2 - \omega_{\mathrm{a}}^2\right) = \pm \omega_{\mathrm{ac}} \omega_{\mathrm{bc}} = \pm \omega_{\mathrm{c}}^2,
$$

from which $\omega = \sqrt{\omega_{\mathrm{a}}^2 \pm \omega_{\mathrm{c}}^2}$, and we obtain the two frequencies

$$
\omega_1 = \sqrt{\omega_{\mathrm{a}}^2 - \omega_{\mathrm{c}}^2} = \omega_{\mathrm{a}} \sqrt{1 - k},
$$

and

$$
\omega_2 = \sqrt{\omega_{\mathrm{a}}^2 + \omega_{\mathrm{c}}^2} = \omega_{\mathrm{a}} \sqrt{1 + k}.
\tag{4.23}
$$

In the special case where $L_{\mathrm{a}} = L_{\mathrm{b}} = L$ and $C_{\mathrm{a}} = C_{\mathrm{b}} = C$, we can designate

$$
\omega_1 = \sqrt{\omega_{\mathrm{a}}^2 - \omega_{\mathrm{c}}^2} \quad \text{as} \quad \omega_0,
$$

SO

$$
\omega_2 = \sqrt{\omega_0^2 + 2 \omega_{\mathrm{c}}^2},
\tag{4.24}
$$

<!-- page: book 107 / pdf 122 -->

![Fig. 4.13](figures/fig-4-13.png)

**Fig. 4.13.** Normal mode frequencies of the circuit in Fig. 4.12. The dashed lines indicate the uncoupled case ($k \to 0$ or $C_{\mathrm{c}} \to \infty$).

as in the mechanical systems shown in Figs. 4.1 and 4.6. Thus, the circuit in Fig. 4.12 is the electrical analogue for both these systems, where the coupling capacitor $C_{\mathrm{c}}$ takes the place of the spring $K_{\mathrm{c}}$.

It is instructive to plot $\omega$ as a function of $\omega_{\mathrm{b}}$ from Eq. (4.22). When $\omega_{\mathrm{c}} = 0$ (no coupling), we obtain two straight lines (the dashed lines in Fig. 4.13). For $\omega_{\mathrm{c}} > 0$, we obtain two curves that approach the dashed lines asymptotically. At $\omega_{\mathrm{b}} = \omega_{\mathrm{a}}, \omega = \sqrt{\omega_{\mathrm{a}}^2 \pm \omega_{\mathrm{c}}^2}$ as in Eq. (4.23). Note that in both limits $\omega_{\mathrm{b}} \ll \omega_{\mathrm{a}}$ and $\omega_{\mathrm{b}} \gg \omega_{\mathrm{a}}$ the normal mode frequencies $\omega_1$ and $\omega_2$ approach those of the uncoupled modes $\omega_{\mathrm{a}}$ and $\omega_{\mathrm{b}}$, and the normal modes resemble those of the uncoupled $LC$ circuits.

## 4.6. Forced Vibration of a Two-Mass System

A coupled system with wide application is the two-mass system in which a sinusoidal driving force is applied to mass $m_1$ , as shown in Fig. 4.14. This system is the prototype, for example, of a bass reflex loudspeaker system, a guitar with the ribs fixed, and the dynamic absorber used to damp machine vibrations. The equivalent electrical circuit is also shown in Fig. 4.14.

The equations of motion for the two-mass system in Fig. 4.14 are

$$
m_1 \ddot{x}_1 + K_1 x_1 + K_2 (x_1 - x_2) = F_0 \sin \omega t,
$$

and

$$
m_2 \ddot{x}_2 + K_2 (x_2 - x_1) = 0.
$$

<!-- page: book 108 / pdf 123 -->

![Fig. 4.14](figures/fig-4-14.png)

**Fig. 4.14.** Two-mass vibrator (a) and its equivalent electrical circuit (b).

Solutions of these equations lead to expressions for the displacement amplitudes:

$$
\begin{array}{r l} X_1 & = \frac{(K_2 - \omega^2 m_2) F_0}{(K_1 + K_2 - \omega^2 m_1) (K_2 - \omega^2 m_2) - K_2^2} \\ & = \frac{F_0 (\omega_2^2 - \omega^2)}{m_1 [ \omega_1^2 (1 + K_2 / K_1) - \omega^2 ] (\omega_2^2 - \omega^2) - K_2 \omega_2^2}, \end{array}
\tag{4.25a}
$$

and

$$
\begin{array}{r l} X_2 & = \frac{k_2 F_0}{(K_1 + K_2 - \omega^2 m_1) (K_2 - \omega^2 m_2) - K_2^2} \\ & = \frac{F_0 \omega_2^2}{m_1 [ \omega_1^2 (1 + K_2 / K_1) - \omega^2 ] (\omega_2^2 - \omega^2) - K_2 \omega_2^2}. \end{array}
\tag{4.25b}
$$
<!-- note: as printed: k_2 in the first numerator means the spring constant K_2 -->

Like the two-mass system discussed in Section 4.4, this system has two resonances and one antiresonance. $X_1$ goes to zero at the antiresonance frequency $\omega = \omega_2$, and both $X_1$ and $X_2$ approach infinity when the denominator goes to zero.

A dynamic absorber consists of a small mass $m_2$ and spring $K_2$ attached to the primary vibrating system and selected so that $\omega_1 = \omega_2$. Then, the amplitude of mass $m_1$ goes to zero at the original resonance frequency $\omega_1$. Similarly, a bass reflex speaker is often designed so that the resonance frequency $\omega_2$ of the enclosure is the same as that of the loudspeaker cone $\omega_1$. Then, the cone is restrained from moving at its resonance frequency.

In a guitar or violin, $m_1$ and $K_1$ represent the mass and spring constant of the top plate, $m_2$ is the effective mass of the air in the sound hole, and $K_2$ is the spring constant of the enclosed air. In most instruments, $\omega_2$ is substantially less than $\omega_1$, however.

<!-- page: book 109 / pdf 124 -->

## 4.7. Systems with Many Masses

Consider the system in Fig. 4.15 with four masses and five springs. External forces $f_i$ may act on any or all of the masses, so we have four equations of motion:

$$
\begin{array}{c} m_1 \ddot{x}_1 + K_1 x_1 - K_2 (x_2 - x_1) = F_1, \\ m_2 \ddot{x}_2 + K_2 (x_2 - x_1) - K_3 (x_3 - x_2) = F_2, \\ m_3 \ddot{x}_3 + K_3 (x_3 - x_2) - K_4 (x_4 - x_3) = F_3, \end{array}
$$

and

$$
m_4 \ddot{x}_4 + K_4 (x_4 - x_3) + K_5 x_4 = F_4.
\tag{4.26}
$$

Adding the four equations gives

$$
\sum_{i = 1}^4 m_i \ddot{x}_i = \sum_{i = 1}^4 F_i - K_1 x_1 - K_5 x_4.
\tag{4.27}
$$

Assuming harmonic solutions, $x_i = X_i\sin \omega t$ leads to four algebraic equations, in which the coefficients of $X_1$ to $X_4$ form the determinant:

$$
\Delta = \left| \begin{array}{c c c c} d_1 & - K_2 & 0 & 0 \\ - K_2 & d_2 & - K_3 & 0 \\ 0 & 0 & d_3 & - K_4 \\ 0 & 0 & - K_4 & d_4 \end{array} \right|,
$$
<!-- note: as printed: row 3 of the determinant has 0 where -K_3 is meant (compare the matrix of X_1 below) -->

where $d_1 = K_1 + K_2 - m_1\omega^2$, $d_2 = K_2 + K_3 - m_2\omega^2$, $d_3 = K_3 + K_4 - m_3\omega^2$, and $d_4 = K_4 + K_5 - m_4\omega^2$. The amplitude $X_1$ is given by

$$
X_1 = \frac{1}{\Delta} \left| \begin{array}{c c c c} F_1 & - K_2 & 0 & 0 \\ F_2 & d_2 & - K_3 & 0 \\ F_3 & - K_3 & d_3 & - K_4 \\ F_4 & 0 & - K_4 & d_4 \end{array} \right|,
$$

and the other three amplitudes are given by analogous expressions (Jacobson and Ayre, 1958).

![Fig. 4.15](figures/fig-4-15.png)

**Fig. 4.15.** Four-mass vibrating system.

<!-- page: book 110 / pdf 125 -->

## 4.8. Graphical Representation of Frequency Response Functions

There are several ways to represent the frequency response function of a vibrating system (see the appendix to this chapter). One useful representation is a mobility plot illustrated in Fig. 4.16 for a lightly damped system with two degrees of freedom [a linear two-mass system as in Fig. 1.20(a), for example]. If a force $F$ is applied to mass $m_1$, the driving-point mobility is $\dot{x}_1 / F$ and the transfer mobility is $\dot{x}_2 / F$.

Note that individual mode curves in Fig. 4.16 have slopes of $\pm6$ dB/octave above and below resonance, as discussed in Appendix A.1. Their phases relative to the driving force are not indicated, however. In Fig. 4.16(a), both curves have the same phase (and thus are additive) below the first resonance <!-- page: book 111 / pdf 126 --> and above the second one. Between the two resonances, they are subtractive, however, which leads to an antiresonance where they cross. The opposite situation occurs in the transfer mobility curves in Fig. 4.16(b), where the curves are additive between the resonances but subtractive elsewhere. [This same behavior is noted in Fig. 4.7(b).]

![Fig. 4.16](figures/fig-4-16.png)

**Fig. 4.16.** Mobility plot for a lightly damped system with two degrees of freedom: (a) driving-point mobility and (b) transfer mobility. The lighter curves indicate the contributions from the two normal modes of the system (after Ewins, 1984).

There is a general rule that if two consecutive modes have modal constants with the same sign, then there will be an antiresonance at some frequency between the natural frequencies of the two modes. If they have opposite signs, there will not be an antiresonance, but just a minimum, as in Fig. 4.16(b). The modal constant is the product of two eigenvector elements, one at the drive point and one at the response point. In the case of driving-point mobility, the two points are the same, so the modal constant must be positive. This leads to alternating resonances and antiresonances, as appear in the driving-point admittance (mobility) curves in Fig. 3.22 and also in the driving-point impedance (reciprocal of mobility) curve in Fig. 3.21.

Figure 4.17 shows an example of a transfer mobility curve of a system with four degrees of freedom (four normal modes). The compliance of this structure is positive over part of the frequency range and negative over part of it. The modal constant in this example changes sign from the first to the second mode (resulting in an antiresonance) but not from the second to the third mode for the driving and the observation points selected.

![Fig. 4.17](figures/fig-4-17.png)

**Fig. 4.17.** Example of a transfer mobility curve for a lightly damped structure with four degrees of freedom. The lighter curves indicate the contributions from the four normal modes, which contribute to the frequency response function (after Ewins, 1984).

<!-- page: book 112 / pdf 127 -->

## 4.9. Vibrating String Coupled to a Soundboard

In Section 2.12, we considered a string terminated by a nonrigid end support (such as the bridge of a string instrument). If the support is masslike, the resonance frequencies will be raised slightly (as if the string were shortened). On the other hand, if the support is springlike, the resonance frequencies will be lowered (as if the string were lengthened).

When the string is terminated at a structure that has resonances of its own (such as the soundboard of a piano or the top plate of a guitar), the situation becomes a little more complicated. Below each resonance of the structure, the termination appears springlike, while above each resonance it appears masslike. Thus, the structural resonances tend to push the string resonances away from the structural resonance frequency, or to split each string resonance into two resonances, one above and one below the soundboard resonance. More correctly described, two new modes of vibration have been created, both of which are combinations of a string mode and a structural mode. This is similar to the behavior of the coupled mechanical and electrical vibrating systems we have considered (see Fig. 4.10 and 4.11).

![Fig. 4.18](figures/fig-4-18.png)

**Fig. 4.18.** Normal mode splitting as a function of the ratio of string mass $m$ to soundboard mass $M$ times the mode number $n$ on the string when the resonance frequencies of the string and soundboard mode are the same. $\Omega_{+}$ and $\Omega_{-}$ are the mode angular frequencies in the coupled system, and Q-values for the soundboard appear on each curve (Gough, 1981).

<!-- page: book 113 / pdf 128 -->

![Fig. 4.19](figures/fig-4-19.png)

**Fig. 4.19.** Normal mode frequencies of a string coupled to a soundboard as a function of their uncoupled frequencies $\omega_{\mathrm{s}}$ and $\omega_{\mathrm{B}}$: (a) weak coupling and (b) strong coupling (Gough, 1981).

<!-- page: book 114 / pdf 129 -->

Gough (1981) discusses systems both with weak coupling and strong coupling when $\omega_n = \omega_B$ (string and structural resonances at the same frequency). Weak coupling occurs when $m/n^2M < \pi^2/4Q_B$ , where m/M is the ratio of the string mass to the effective mass of the structural resonance, n is the number of the resonant mode excited on the string, and $Q_B$ is the Q value of the structural resonance.

In the weak coupling limit, the coupling does not perturb the frequencies of the two normal modes (when the unperturbed frequencies of the string and soundboard coincide). However, the damping of the two modes is modified by the coupling.

In the strong coupling limit $m/n^2M > \pi^2/4Q_B^2$ , however, the coupling splits the resonance frequencies of the normal modes symmetrically about the unperturbed frequencies and both modes now have the same Q value of $2Q_B$ . At the lower frequency, the string and soundboard move in phase, whereas at the higher frequency, they move in opposite phase.

Figure 4.18 shows the frequency splitting as a function of $m/n^2M$ when the string and soundboard mode frequencies coincide ( $\omega_n = \omega_B$ ). $\Omega_{+}$ and $\Omega_{-}$ are the mode frequencies in the coupled system, and n is the number of the string mode.

The frequencies of the normal modes, when the resonance frequencies of the string and soundboard are different, are shown in Fig. 4.19 for the weak and strong coupling cases. The mode frequencies are given by the solid curves and the half-widths of the resonances by the dashed curves (Gough, 1981).

## 4.10. Two Strings Coupled by a Bridge

In most string instruments, several strings (from 4 in a violin to more than 200 in a piano) are supported by the same bridge. This leads to coupling between the strings, which may be strong or weak, depending upon the relative impedances of the bridge and strings. The discussion of coupled piano strings by Weinreich (1977) and the discussion of violin strings by Gough (1981) are especially recommended.

Although an exact description of the interaction of two strings coupled to a common bridge would require the solution of three simultaneous equations describing the three normal modes of the system in the coupling direction, the problem can be simplified by recognizing that the string resonances are generally much sharper than those of the bridge and soundboard. Thus, close to a string resonance, the impedance of the bridge can be considered to be a slowly varying function of frequency.

We consider first the case of two identical strings. When the impedance of the bridge is mainly reactive, the coupling produces a repulsion between the frequencies of the normal modes, as shown in Fig. 4.20(a). [This is quite similar to the behavior of the string–soundboard coupling in Fig. 4.19(b).] When the impedance of the bridge is mainly resistive, however (as it will be at <!-- page: book 116 / pdf 131 --> a resonance of the soundboard), the frequencies of the normal modes coalesce over a region close to the crossover frequency, as shown in Fig. 4.20(b). Outside this region, the modes are equally damped by the bridge impedance, but inside this region, the damping of the normal modes approaches maximum and minimum values at coincidence (Gough, 1981).

<!-- page: book 115 / pdf 130 -->

![Fig. 4.20](figures/fig-4-20.png)

**Fig. 4.20.** The normal modes of two identical strings coupled together by a bridge: (a) reactive coupling and (b) resistive coupling. $\omega_2$ and $\omega_1$ are the unperturbed string frequencies; $\Omega_{+}$ and $\Omega_{-}$ are the frequencies of the coupled system. The solid curves are the frequencies and the dashed curves give the half-widths. The dash-dot lines give the frequencies of the strings without coupling (Gough, 1981).

![Fig. 4.21](figures/fig-4-21.png)

**Fig. 4.21.** The normal modes of two nonidentical strings with resistive coupling. Solid curves give the frequencies and dashed curves the line widths (Gough, 1981).

Additional cases are of interest. Figure 4.21 represents the case in which the admittance of the coupling bridge is complex. Frequencies of the two normal modes are given for several different phases of the coupling admittance. Figure 4.22 represents the coupling of two nonidentical strings with resistive coupling. The coupling still tends to pull the frequencies of the normal modes together [as in Fig. 4.20(b)], but they coincide only when the unperturbed frequencies are equal ( $\omega_1 = \omega_2$ ). As $\omega_2 - \omega_1 \rightarrow 0$ , the damping of one mode approaches zero, while the damping of the other mode increases toward a maximum value.

Several interesting effects of strings coupled by a bridge are observed in musical instruments. The compound decay curve for piano sound is a direct result of coupling between unison strings. The initial decay is fast while the strings vibrate in phase, but as they fall out of phase, a slower decay rate characterizes the aftersound (Weinreich, 1977). A violin player can simulate the effect of a vibrato on the lowest open string by placing a finger on the next string at the position corresponding to an octave above the bowed string and rocking the finger back and forth to vary the intensity of the octave harmonic (Gough, 1981).

<!-- page: book 117 / pdf 132 -->

![Fig. 4.22](figures/fig-4-22.png)

**Fig. 4.22.** The normal modes of a two-string system coupled by a bridge with a complex impedance. The dotted curve represents the greatest reactance, the solid curve the least (after Weinreich, 1977).

## Appendix A.1. Structural Dynamics and Frequency Response Functions

To determine the dynamical behavior of a structure in the laboratory, we frequently apply a force $\mathbf{F}$ at some point $(x,y,z)$ and determine the response of the structure at the same point or some other point $(x',y',z')$. To describe the response, we may measure displacement $\mathbf{r}$, velocity $\mathbf{v}$, or acceleration $\mathbf{a}$. In the simplest case, $\mathbf{F}$, $\mathbf{r}$, $\mathbf{v}$, and $\mathbf{a}$ are in the same direction, so we speak of $F$, $x$, $v$, and $a$. Some examples of methods used to measure these variables are as follows:

$F$ can be measured with a load cell or force transducer;

$a$ can be measured with an accelerometer;

v can be measured with a phonograph cartridge and stylus or it can be determined by integrating a; probing the near-field sound with a microphone provides a pretty good estimate of v at a point on a surface nearby; and

$x$ can be determined by holographic interferometry or by integrating $v$ or $a$.

From these measured variables, we can construct one or more frequency response functions of interest. These include mobility $(v / F)$, acceleration $(a / F)$, <!-- page: book 119 / pdf 134 --> compliance $(x/F)$ , impedance $(F/v)$ , dynamic mass $(F/a)$ , and stiffness $(F/x)$ . The logarithmic minigraphs in Fig. A.4.1 illustrate how these relate to the static parameters stiffness K, mass m, and resistance R. If $(x,y,z)=(x',y',z')$ , we use the prefix driving point (e.g., driving-point mobility); otherwise, we use the prefix transfer.

<!-- page: book 118 / pdf 133 -->

![Fig. A4.1](figures/fig-4-a4-01.png)

**Fig. A4.1.** Six examples of frequency response functions showing (a) compliance, (b) mobility, (c) acceleration, (d) stiffness, (e) impedance, and (f) dynamic mass as functions of frequency. Individual curves are drawn for single elements having constants mass, resistance, and stiffness, respectively.

![Fig. A4.2](figures/fig-4-a4-02.png)

**Fig. A4.2.** Three examples of frequency response functions of a lightly damped oscillator with a single degree of freedom (after Ewins, 1984).

Combining all three elements (mass, stiffness, and resistance) into an oscillator having a single degree of freedom with light damping leads to the frequency response functions in Fig. A.4.2 (only three of the six functions are shown). Note the $\pm 6$ dB/octave slopes at high and low frequency in the mobility plot, the $-12$ dB/octave slope in the compliance plot, and the $+12$ dB/octave slope in the acceleration plot, consistent with Fig. A.4.1.

Figures A.4.1 and A.4.2 show logarithms of absolute values of the parameters of interest and therefore are devoid of information about phase. To represent the phase as well as magnitude of the frequency response function of interest, a second graph is often added, as in Fig. A.4.3. At a resonance, the phase changes by $180^{\circ}$ (0 to $180^{\circ}$ in the compliance plot, $90^{\circ}$ to $270^{\circ}$ in the mobility plot, or $180^{\circ}$ to $360^{\circ}$ in the acceleration plot), as indicated in Figs. 1.12 or 4.8.

Two other ways of indicating phase are shown in Figs. A.4.4 and A.4.5. In Fig. A.4.4, the real and imaginary parts of the frequency response functions are separately plotted as functions of frequency. In Fig. A.4.5, the imaginary <!-- page: book 121 / pdf 136 --> part is plotted as a function of the real part, with frequency shown as a parameter on the curve (Nyquist plots).

<!-- page: book 120 / pdf 135 -->

![Fig. A4.3](figures/fig-4-a4-03.png)

**Fig. A4.3.** Plots of frequency response functions showing both magnitude and phase.

![Fig. A4.4](figures/fig-4-a4-04.png)

**Fig. A4.4.** Real and imaginary parts of several frequency response functions: (a) compliance, (b) mobility, and (c) acceleration.

![Fig. A4.5](figures/fig-4-a4-05.png)

**Fig. A4.5.** Nyquist plots show real and imaginary parts of (a) compliance, (b) mobility, and (c) acceleration.

## Appendix A.2. Modal Analysis

Modal analysis may be defined as the process of describing the dynamic properties of an elastic structure in terms of its normal modes of vibration. Many papers have appeared recently describing the application of modal analysis to a wide range of structures from fresh apples to large aircraft. Papers on modal analysis generally deal with either mathematical modal analysis or modal testing.

In mathematical modal analysis, one attempts to uncouple the structural equations of motion by means of some suitable transformation, so that the uncoupled equations can be solved. The frequency response of the structure can then be found by summing the respective modal responses in accordance with their degree of participation in the structural motion.

In experimental modal testing, one excites the structure at one or more points and determines the response at one or more points. From these sets of data, the natural frequencies (eigenfrequencies), mode shapes (eigenfunctions), and damping parameters are determined, often by the use of multidimensional curve-fitting routines on a digital computer. In fact it is the availability of digital computers and sophisticated software that accounts for the growing popularity of modal analysis.

Modal testing may be done with sinusoidal, random, pseudorandom, or impulsive excitation. In the case of sinusoidal excitation, the force may be applied at a single point or at several locations. The response may be measured mechanically (with accelerometers or velocity sensors), optically, or indirectly by observing the radiated sound field. Several good reviews of modal testing with impact excitation have appeared in the literature (Ewins, 1984; Allemang and Brown, 1987; Ramsey, 1975/1976; Marshall, 1986; Halvorsen and Brown, <!-- page: book 122 / pdf 137 --> 1977), and this technique has been applied to violins (Marshall, 1985; Jansson et al., 1986), pianos (Suzuki, 1986; Kindel and Wang, 1987), guitars (Popp et al., 1985), handbells (Hansen and Rossing, 1986), steel drums (Hansen and Rossing, 1987), and other musical instruments.

In modal testing with impact excitation, an accelerometer is typically attached to the structure at some key point and the structure is tapped at a number of points on a grid with a hammer having a force transducer or load cell. Each force and acceleration waveform is Fourier transformed, and a transfer function $H(\omega)$ is calculated. If a force is applied at $i$ and the response is measured at $j$, the transfer function $H_{ij}(\omega)$ gives the best estimate of the frequency response function

$$
H_{i j} (\omega) = \frac{S_i^{*} (\omega) S_j (\omega)}{S_i^{*} (\omega) S_i (\omega)} = \frac{G_{i j}}{G_{i i}},
$$

where $S_i^{*}(\omega)$ is the complex conjugate of the force spectrum $S_i(\omega)$ , $G_{ii}$ is the power spectrum of the exciting force, and $G_{ij}$ is the cross spectrum of the force and response.

Several different algorithms may be used to extract the modal parameters from the measured frequency response functions. Single-degree-of-freedom methods include a “peak picking” method, which uses the imaginary (quadrature) component of the response function as the modal coordinate, and a “circle fit” method, which fits the best circle to the data in the Argand plane [whose coordinates are the real and imaginary parts of the response function, as in the Nyquist plot in Fig. A.4.5(a)]. Multidegree-of-freedom methods generally use a least-squares method to select the modal parameters that minimize the differences between the measured frequency response function and the function found by summing the contribution from the individual modes. Still other methods, such as the complex exponential method and the Ibrahim method, do the curve fitting in the time domain (Ewins, 1984).

## Appendix A.3. Finite Element Analysis

The finite element method is a powerful numerical analysis method that can be used to calculate the vibrational modes of elastic structures. The method assumes that a structure or system can be modeled by an assemblage of building blocks (called elements) connected only at discrete points (called nodes). A complex structure is often divided into a number of familiar sub-structures, such as plates, beams, shells, and lumped masses.

This concept of modeling a system as a collection of discrete points was introduced by Courant (1943). His suggestion, that the Rayleigh–Ritz approach using an assumed response function for the system could be applied to triangular elements, became the mathematical basis for finite element analysis. The actual finite element terminology was later introduced by Clough (1960) and others. Clough's method became widely adopted because digital computers were available to perform the complex numerical calculations.

<!-- page: book 123 / pdf 138 -->

Finite element analysis is essentially an extension of matrix structural analysis methods that have been applied to beams and trusses for some time. This analysis is based on a set of equations of the form

$$
(\mathbf{u}) (\mathsf{K}) = (\mathbf{F}),
$$
<!-- note: as printed: the matrix product is (K)(u) = (F) -->

where (u) is a displacement vector, (F) is a force vector, and (K) is the stiffness matrix in which a typical element $K_{ij}$ gives the force $F_i$ at the ith node due to a unit displacement $u_j$ at the jth node.

General purpose finite element codes, such as NASTRAN, ANSYS, SAP, and ADINA, include routines for solving the equations of motion in matrix form.

$$
(\mathsf{M}) (\ddot{u}) + (\mathsf{R}) (\dot{u}) + (\mathsf{K}) (u) = (F) \cos(\omega t + \gamma),
$$

where (M), (R), and (K) are the mass, damping and stiffness matrices. Smaller programs adapted from these large, general purpose systems have made it possible to apply finite element methods to structures of modest size using microcomputers.

To improve the efficiency of finite element calculations, so-called “eigen-value economizer” routines are often used. These routines reduce the size of the dynamical matrix by condensing it around master nodes (Rieger, 1986). Guidance in the selection of such nodes can often be obtained from the results of modal testing. In this and others ways, modal analysis and finite element analysis have become complementary methods for studying the dynamical behavior of large and small structures, including musical instruments.

## References

- Allemang, R.J., and Brown, D.L. (1987). Experimental modal analysis. In “Handbook of Experimental Mechanics” (A.S. Kabayashi ed.). Prentice-Hall, Englewood Cliffs, New Jersey.

- Clough, R.W. (1960). The finite method in plane stress analysis. Proc. 2nd ASCE Conf. on Electronic Computation, Pittsburgh, Pennsylvania.

- Courant, R. (1943). Variational methods for the solution of problems of equilibrium and vibrations. Bull. Am. Math. Soc. 49, 1.

- Ewins, D.J. (1984). “Modal Testing: Theory and Practice.” Research Studies Press, Letchworth, England.

- French, A.P. (1971) "Vibrations and Waves," W.W. Norton, New York.

- Gough, C.E. (1981). The theory of string resonances on musical instruments. Acustica 49, 124–141.

- Halvorsen, W.G., and Brown, D.L. (1977). Impulse techniques for structural frequency response testing. Sound and Vibration 11 (11), 8–21.

- Hansen, U.J., and Rossing, T.D. (1986). Modal analysis of a handbell (abstract). J. Acoust. Soc. Am. 79, S92.

- Hansen, U.J., and Rossing, T.D. (1987). Modal analysis of a Caribbean steel drum (abstract). J. Acoust. Soc. Am. 82, S68.

- Jacobson, L.S., and Ayre, R.S. (1958). “Engineering Vibrations.” McGraw-Hill, New York.

<!-- page: book 124 / pdf 139 -->

- Jansson, E., Bork, I., and Meyer, J. (1986). Investigation into the acoustical properties of the violin. Acustica 62, 1–15.

- Kindel, J. and Wang, I. (1987), Modal analysis and finite element analysis of a piano soundboard, Proc. 5th Int'l Conf. on Modal Analysis (IMAC), 1545–1549.

- Marshall, K.D. (1986). Modal analysis of a violin. J. Acoust. Soc. Am. 77, 695–709.

- Marshall, K.D. (1987). Modal analysis: A primer on theory and practice. J. Catgut Acoust. Soc. 46, 7–17.

- Popp, J., Hansen, U., Rossing. T.D., and Strong, W.Y. (1985). Modal analysis of classical and folk guitars (abstract). J. Acoust. Soc. Am. 77, S45.

- Ramsey, K.A. (1975/1976). Effective measurements for structural dynamics testing. Sound and Vibration 9 (11), 24–34; 10 (4), 18–31.

- Rieger, N.F. (1986). The relationship between finite element analysis and modal analysis. Sound and Vibration 20 (1), 20–31.

- Suzuki, H. (1986). Vibration and sound radiation of a piano soundboard. J. Acoust. Soc. Am. 80, 1573–1582.

- Weinreich, G. (1977). Coupled piano strings. J. Acoust. Soc. Am. 62, 1474-1784.
