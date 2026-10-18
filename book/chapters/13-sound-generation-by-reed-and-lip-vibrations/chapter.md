---
chapter: 13
title: "Sound Generation by Reed and Lip Vibrations"
part: 4
book_pages: 347-364
pdf_pages: 358-375
stage: 2-transcribed
source_sha256: b784c3251102bead11f39a30a506441eb8833bd00c4e4b3628c22d60d9833675
generated_by: uv run harmonics-ingest assemble (edit pages/*.md, not this file)
---

<!-- page: book 347 / pdf 358 -->

# Chapter 13. Sound Generation by Reed and Lip Vibrations

Wind instruments are made to sound either by blowing a jet of air across some sort of opening, as in whistles, flutes, and flue organ pipes, or by buzzing together the lips or a thin reed and its support, as in trumpets, saxophones or oboes, or indeed as in the human voice. In this chapter, we shall discuss only this second class of sound generators—vibrating reeds—and defer discussion of air jet generators to Chapter 16.

As we shall see, there are two fundamentally different types of reed generators—those in which the blowing pressure tends to force the reed valve open (the human larynx, buzzing lips in brass instruments, and harmonium reeds) and those in which the blowing pressure tends to force the reed valve closed (clarinets, oboes and related woodwinds, and organ reed pipes). The first type can act as a sound generator over only a very narrow fundamental frequency range just above the resonance frequency of the reed, and can do so in some cases even without the aid of a resonant pipe. The second type can act as a generator over a wide frequency range below the reed resonance, but generally requires some sort of pipe resonator to which it is coupled. Both have their important and distinctive places in musical instrument design.

Despite these differences in behavior, we will find it convenient to develop a formal treatment of both reed types in a unified way and then to point out the differences; but first let us look at the simplest possible case in order to understand the basic principles.

## 13.1. Basic Reed Generators

A vibrating reed generator is basically a pressure-controlled valve, and the two possible configurations are shown in Fig. 13.1. In both cases, the blowing pressure $p_0$ (relative to atmospheric pressure) is applied from the left, and it is clear that if $p_0 > 0$ the valve in Fig. 13.1(a) is blown closed by the pressure while the valve in Fig. 13.1(b) is blown open. The two cases are interchanged if $p_0 < 0$. In the simplest system, $p_0$ is regarded as constant, and we are concerned with the behavior of flow through the valve as a function of the internal control pressure $p$.

<!-- page: book 348 / pdf 359 -->

![Fig. 13.1](figures/fig-13-01.png)

**Fig. 13.1.** The two basic types of a pressure-controlled valve. In each case, the valve cap is held open or closed by a spring. In (a), the blowing pressure $p_0$ tends to blow the valve closed, while in (b) the blowing pressure tends to open the valve. The internal pressure $p$ is the control variable and the coordinate $x$ gives the position of the cap relative to its seat.

For our initial discussion, let us consider the situation shown in Fig. 13.1(a), which is an idealization of the reed generator in an oboe, clarinet, or organ reed pipe, the cap-and-spring combination being then in reality a flexible reed of cane or brass (Backus, 1961). Let us suppose that $x$ measures the position of the valve cap relative to its seat and that $x_0$ is its equilibrium position, so that $x_0 < 0$ in Fig. 13.1(a) and $x_0 > 0$ in Fig. 13.1(b). Then, for a simple spring,

$$
(x - x_0) = \gamma(p_0 - p),
\tag{13.1}
$$

where $\gamma$ depends on the compliance of the spring and the area of the valve cap. Now, the area of the opening between the valve cap and its seat is proportional to $x$, and, since the pressures are high enough that we may assume Bernoulli's equation to apply, the steady volume flow $U$ through the valve can be written

$$
U = \gamma_1 | x | (p_0 - p)^{1 / 2},
\tag{13.2}
$$

where $\gamma_1$ is another constant. Combining Eqs. (13.1) and (13.2), we find

$$
U = | \gamma_1 x_0 (p_0 - p)^{1 / 2} + \gamma_2 (p_0 - p)^{3 / 2} |,
\tag{13.3}
$$

where $\gamma_1$ and $\gamma_2$ are positive constants, and we remember that for the case we are considering $x_0 < 0$. If we suppose that the control pressure $p$ is small compared with the blowing pressure $p_0$, then it is useful to plot $U$ in terms of $(p_0 - p)$ as shown in Fig. 13.2. Here, the full line refers to the valve configuration of Fig. 13.1(a), which is the case we are discussing. Setting $p$ equal to zero for the moment, we see that over the range OA the flow increases with increasing blowing pressure $p_0$ because the valve position changes little from <!-- page: book 349 / pdf 360 --> $x_0$ and the flow increases as $p_0^{1/2}$ by Bernoulli's equation. For higher pressures, however, the valve deflection begins to dominate the flow behavior, and $U$ decreases with increasing $p_0$ until at C the valve is completely closed.

![Fig. 13.2](figures/fig-13-02.png)

**Fig. 13.2.** The steady flow characteristic of a pressure-controlled valve of the type shown in Fig. 13.1(a) (solid line). The valve is blown completely closed at point C. The valve admittance is negative over the range AC. The broken line shows, to a different scale, the static flow behavior of a valve with a configuration as in Fig. 13.1(b).

Now, suppose that the internal pressure p is an acoustic pressure that varies sinusoidally at some characteristic frequency $\omega$ but with the restriction that $p \ll p_0$ . Provided that $\omega$ is very much less than the resonance frequency $\omega_r$ of the valve system as determined by the mass of the valve cap and the compliance of the spring, then the valve displacement will follow the pressure $p_0 - p$ and the flow will still be given by Eq. (13.3). From an acoustic point of view, we are concerned with the acoustic admittance $Y_r$ of the valve as seen from its output side, and this is given, for blowing pressure $p_0$ , by

$$
Y_{\mathrm{r}} = \left. - \frac{\partial U}{\partial p} \right|_{p_0} = \frac{\partial U}{\partial(p_0 - p)} \Bigg |_{p = 0},
\tag{13.4}
$$

the negative sign arising because of the direction assigned to the flow U. The second form of writing relates $Y_r$ explicitly to Fig. 13.2, from which we see that the acoustic admittance of the valve is positive over the range OA and negative over the range AC.

Since at low frequencies there is no phase shift between pressure p and flow U, a negative admittance implies a negative conductance, which means that the valve is then supplying energy to the acoustic field p rather than dissipating it. Thus, over the whole range AC, and especially at a point such as B near the middle of this range, this pressure-controlled valve is operating as a negative-resistance generator at the acoustic frequency $\omega$ . We can also see that as $\omega$ approaches the resonance frequency $\omega_r$ of the valve, phase shifts will begin to <!-- page: book 350 / pdf 361 --> appear and the behavior will become less simple. The existence of a threshold blowing pressure $p_0^{*}$ , corresponding to point A, below which the valve is ineffective as a generator, and an upper limit $p_0^c$ , corresponding to the closing point C, are important features of the behavior to which we will return later.

We can now consider briefly the valve configuration shown in Fig. 13.1(b), corresponding to the buzzing lips of a trumpet player. The analysis leading to Eq. (13.3) is still applicable, but we must now take the equilibrium valve displacement $x_0$ to be positive. The steady flow curve is now shown as the broken curve in Fig. 13.2, and it is clear that there is no region of negative conductance. For such a valve, as we shall see later, we must rely upon the phase shifts that occur near the valve resonance frequency to achieve acoustic generation.

## 13.2. Detailed Discussion of a Reed Generator

With these basic principles of operation in mind, we can now return to a more thorough and detailed consideration of the operation of a pressure-controlled-valve acoustic generator. It is clear that we must include a more detailed representation of the resonance characteristics of the valve itself and, in addition, we should take account of the flow inertia of the air in the valve channel and of Bernoulli pressures on the valve cap. We might also consider the difference between the opening geometry of a real reed generator and of the idealized models of Fig. 13.1. We can include the effects of nonlinearity in the system by allowing the acoustic pressure p to contain an arbitrary number of Fourier components, but for the present we will concentrate on linear aspects of the problem and return to this complication later.

Figure 13.3 shows examples of several real acoustic generators as found in musical instruments. It is clear that the open area of the valve is not simply proportional to the deflection of a typical point on the reed (or valve cap), so we will generalize by assuming proportionality to $|x|^{\alpha}$. Similarly, the Bernoulli <!-- page: book 351 / pdf 362 --> flow law may be slightly modified by geometry, so that an appropriate generalization of Eq. (13.2) for the static flow is

![Fig. 13.3](figures/fig-13-03.png)

**Fig. 13.3.** Typical reed generator configurations: (a) clarinet or saxophone, (b) oboe or bassoon, (c) organ reed pipe, and (d) lips.

$$
U = \gamma_1 | x |^{\alpha} (p_0 - p)^{\beta},
\tag{13.5}
$$

where $\alpha \approx 1$, $\beta \approx \frac{1}{2}$. In fact, measurements on a clarinet reed and mouthpiece (Backus, 1963) have shown that $\alpha \approx \frac{4}{3}$, $\beta \approx \frac{2}{3}$ over a reasonable range in this case, so that this generalization is important.

We must recognize, however, that not all of the pressure difference $p_0 - p$ is available to maintain the flow when we are considering the acoustic situation; rather, some of it must act against the acoustic inertance of the air in the reed channel to accelerate it. To take account of this, we can invert Eq. (13.5) and generalize it to the form

$$
p_0 - p = \gamma_3 | x |^{- \alpha / \beta} U^{1 / \beta} + \gamma_4 | x |^{- 1} \left(\frac{\partial U}{\partial t}\right),
\tag{13.6}
$$

where the second term on the right describes the air inertance and $\gamma_3$ and $\gamma_4$ are constants, $\gamma_3$ related to $\gamma_1$ and $\gamma_4$ to the geometry of the valve channel.

Finally, we need to generalize the equation of motion of the reed itself from the static form of Eq. (13.1) to a form allowing for reed resonance and for Bernoulli force. The reed may in fact have several mechanical resonances, but we limit consideration to the fundamental with frequency $\omega_r$ , for it is generally this mode that is most effective in the action of the valve. For a reed in the form of a cantilever beam, the second resonance is, in any case, at a frequency approaching $6\omega_r$ , so it is normally outside our range of consideration. In generalized form, the equation of motion of the reed itself is thus

$$
m_{\mathrm{r}} \left[ \frac{d^2 x}{d t^2} + \gamma_5 \omega_{\mathrm{r}} \frac{d x}{d t} + \omega_{\mathrm{r}}^2 (x - x_0) \right] = \gamma_6 (p_0 - p) + \gamma_7 | x |^{- 2} U^2.
\tag{13.7}
$$

Here, $m_{\mathrm{r}}$ is the reed mass, $\gamma_5$ is related to the reed damping (the quality factor $Q$ of the reed resonance is $1 / \gamma_5$), $\gamma_6$ to the geometry of the exposed reed faces, and $\gamma_7$ (which gives the Bernoulli force) to the geometry of the internal flow in the narrow part of the valve gap. Both $\gamma_5$ and $\gamma_6$ are positive, while $\gamma_7 > 0$ for the clarinet configuration and $\gamma_7 < 0$ for the trumpet configuration.

Equations (13.6) and (13.7) express the essential physics of the problem. They are clearly quite nonlinear because of the exponents and products involved, so that anything like a complete solution is entirely out of the question unless we resort to numerical methods. It is possible, however, to find a simple solution in the linear approximation in which the quantities p, x, and U vary sinusoidally with frequency $\omega$ and small amplitude about their equilibrium values. We can then use the definition in Eq. (13.4) to evaluate the small-signal acoustic admittance $Y_r$ , and this tells us a great deal about the behavior of the system.

The resulting expressions, which apply to the two possible reed configurations of Fig. 13.1 simply by changing the sign of $x_0$, are complicated (Fletcher,

<!-- page: book 352 / pdf 363 -->

1979a, 1979b), and we will not give them here; it is, rather, the general behavior that is important, and this can be described in various ways.

Consider first a clarinetlike reed [Fig. 13.1(a)] of the type discussed in the previous section, blown hard enough to bring it into the generating regime (point B in Fig. 13.2). The first thing in which we are interested is the acoustic conductance—the real part of the admittance—and this is shown in Fig. 13.4(a) for several values of the damping coefficient $\gamma_5$. It is clear that a negative conductance, and thus generating behavior, is maintained nearly up to the reed resonance $\omega_{\mathrm{r}}$, but that for $\omega >\omega_{\mathrm{r}}$ the reed is dissipative. We also note that for rather large damping ($\gamma_5\gtrsim 0.3$) the frequency response of the generator is smooth over its range of operation, while for small damping ($\gamma_5 < 0.1$) there is a sharp negative peak in the conductance just below $\omega_{\mathrm{r}}$. We will see later that the highly damped type of generator is characteristic of reeds in instruments such as the clarinet, while the lightly damped and sharply resonant case is typical of the metal reeds in organ pipes.

Turning now to reeds of the type shown in Fig. 13.1(b) and exemplified by the vibrating lips of a brass instrument player, we find an entirely different situation as shown in Figure 13.4(b). The valve conductance is positive, and therefore dissipative, over the whole frequency range except for a small region just above the resonance frequency $\omega_r$ , and then only if $\gamma_5 \lesssim 0.5$ . There is no way in which a generator of this type can be made to function over a wide frequency range, and its resonance frequency is best adjusted to be a little below the operating frequency of the oscillator that it is to drive.

There is one other contribution to the acoustic admittance of the reed generator that we have so far omitted from consideration but which should be included for completeness. In Eq. (13.6), the acoustic flow $U$ was simply the flow through the reed opening, but to this we should really add the acoustic flow $U'$ associated with the physical motion of the reed surface. Taking the flow as positive into the instrument and defining $x$ as in Fig. 13.1, we can write

$$
\left| \gamma_8 \frac{d x}{d t}, \right.
\tag{13.8}
$$

where the coefficient $\gamma_8$ is proportional to the area of the vibrating face of the reed as seen from the instrument bore. There is an additional acoustic admittance, $Y_r^{\prime} = -\partial U^{\prime}/\partial p$ , associated with this mechanism that simply adds to the flow admittance $Y_r$ with which we have been concerned. For a clarinet-type reed, which operates well below its resonance, -x is nearly in phase with the mouthpiece pressure p so that, from Eq. (13.8), $-U^{\prime}$ leads p by nearly $90^{\circ}$ and $Y_r^{\prime}$ is therefore essentially positive imaginary, or compliant. Similarly, for a trumpet-type lip valve, $Y_r^{\prime}$ has a negative imaginary part and is inertive. In most situations, $Y_r^{\prime} \ll Y_r$ , and it can therefore be neglected in our discussion.

It may not have escaped notice that the curve in Fig. 13.4(b) for the real part of the acoustic admittance looks very much like the curve in Fig. 1.13 for the imaginary part of the admittance (mobility) of a simple mechanical oscillator, while the curve in Fig. 13.4(a) is essentially the negative of this <!-- page: book 353 / pdf 364 --> quantity. Similarly, if we were to plot the imaginary parts of $Y_{\mathrm{r}}$, we would find simple bell-shaped curves in the upper or lower half-planes and centered on $\omega_{\mathrm{r}}$; these are clearly similar to the real part of the admittance of a simple oscillator.

![Fig. 13.4](figures/fig-13-04.png)

**Fig. 13.4.** The real part of the acoustic admittance $Y_{\mathrm{r}}$ for (a) a clarinetlike reed generator, and (b) a trumpetlike lip generator, each blown above the threshold pressure $p_0^*$. The parameters on the curves give damping coefficients $\gamma_5$, and $\omega_{\mathrm{r}}$ is the reed resonance frequency (Fletcher, 1979b).

The reason for this correspondence is simple. The alternating flow through the reed valve is, broadly speaking, proportional to the reed opening and thus <!-- page: book 354 / pdf 365 --> to reed displacement (with a minus sign for the clarinetlike case); but reed displacement is $90^{\circ}$ behind reed velocity in its phase, equivalent to a factor -j. Thus, the frequency behavior of the real and imaginary parts of the reed generator acoustic admittance is interchanged relative to those of a simple mechanical oscillator, and there is a difference in sign between the two possible reed-valve configurations.

![Fig. 13.5](figures/fig-13-05.png)

**Fig. 13.5.** Complex admittance $Y_r$ as a function of blowing pressure $p_0$ for reed generators in (a) a blown-closed and (b) a blown-open configuration. The threshold pressure $p_0^*$ and the closing pressure $p_0^c$ for case (a) are shown.

Another instructive way to plot the reed generator admittance is as a diagram on the complete complex plane, with either blowing pressure or frequency as a parameter (Fletcher, 1979b). Figure 13.5 shows this behavior as a function of blowing pressure $p_0$ for both reed configurations. The generation threshold pressure $p_0^*$ is clearly shown. For a reed that is blown closed, Fig. 13.5(a), the reactive part of $Y_{\mathrm{r}}$ is capacitive above the threshold blowing pressure $p_0^*$, while for a reed that is blown open, Fig. 13.5(b), it is inductive. In the first case, the increase of $Y_{\mathrm{r}}$ is limited by closing of the reed at $p_0^c$, while in the second case the increase of $Y_{\mathrm{r}}$ is unlimited, provided that the assumptions embodied in the equations remain valid. In real situations, of course, these assumptions are violated at large values of $p_0$ and the high pressure behavior is modified.

In Fig. 13.6, the complex admittance $Y_{\mathrm{r}}$ is plotted with $\omega$ as a parameter and for various values of the blowing pressure $p_0$. The reed acts as an acoustic generator only in the left half-plane. It is useful to recall that the corresponding Nyquist plot in Fig. 1.13 for the admittance of a simple damped mechanical oscillator is a circle passing through the origin with its center on the positive real axis. To a first approximation, this plot is simply rotated through $+90^{\circ}$ (multiplied by $j$) to give the curves in Fig. 13.6(a), and through $-90^{\circ}$ (multiplied by $-j$) to give Fig. 13.6(b), as we pointed out before. The details are, of course, rather more complex than this.

<!-- page: book 355 / pdf 366 -->

![Fig. 13.6](figures/fig-13-06.png)

**Fig. 13.6.** Complex admittance $Y_{\mathrm{r}}$ as a function of frequency for reed generators in (a) a blown-closed and (b) a blown-open configuration. Blowing pressure $p_0$ is shown as a parameter in kilopascals for the particular reed calculated, which has $p_0^* \approx 0.5 \mathrm{kPa}$ (Fletcher et al., 1982).

It is worth remarking that measurements on practical blown-reed generators confirm this calculated behavior in good quantitative detail (Fletcher et al., 1982). We shall see later how it is related to the sounding behavior of real wind instruments.

## 13.3. Effect of Reservoir Impedance

So far in this discussion, we have assumed that the blowing pressure $p_0$ remains constant, without acoustic fluctuations, but a little thought shows that this can be achieved only if the reservoir volume is infinite. In real musical instruments, not only is the immediate reservoir volume (the player's mouth) quite small but it is also connected to the player's vocal tract, which may have resonances near the frequency of the reed generator. We must examine the possible effects of such physical limitations.

To do so, we need just one more equation to supplement Eqs. (13.6) and (13.7) by describing the effect upon the reservoir pressure $p_0$ of the acoustic flow $U$ through the reed into the instrument. The steady flow component $U_0$ is exactly balanced by the flow from the player's lungs (or from the blower in an organ), and we can simply make the replacement

$$
p_0 \rightarrow p_0 - Z_{\mathrm{t}} U,
\tag{13.9}
$$

where $Z_t$ is the impedance of the vocal tract (or air reservoir) and the negative sign arises from the definition of the flow direction for U. We must now insert this modified expression [Eq. (13.9)] into both Eqs. (13.6) and (13.7).

There are several ways in which we can proceed. The first is to note <!-- page: book 356 / pdf 367 --> that the reed usually drives some sort of pipe or horn with an acoustic impedance that we can denote by $Z_p$ . Clearly, the mouthpiece pressure p and acoustic flow U are related by

$$
p = Z_{\mathrm{p}} U.
\tag{13.10}
$$

In Eqs (13.6) and (13.7), therefore, the substitution of Eq. (13.9) along with Eq. (13.10) leads to the relation

$$
p_0 - p \rightarrow p_0 - (Z_{\mathrm{p}} + Z_{\mathrm{t}}) U.
\tag{13.11}
$$

The reservoir impedance $Z_t$ thus appears in series with the pipe-resonator impedance $Z_p$ . In real instruments, the pipe is a high-quality resonator and sound is produced at a frequency close to one of its impedance maxima, as we see later. The vocal tract is, in contrast, of generally lower impedance and has resonances of lower quality. Thus, $Z_t \ll Z_p$ , and the vocal tract will generally have only a small effect on the sound of the instrument (Backus, 1985), though in some cases this small effect may be very significant. Thus, Clinch et al. (1982), Benade (1986), and Johnson et al. (1986) argue that vocal tract resonance is an important aid to register changes in clarinetlike instruments, while Fletcher (1983) shows that vocal tract resonances can have pronounced formant effects in some instruments that have particularly low characteristic horn impedance.

The other important way in which reservoir impedance can influence reed behavior is in the matter of autonomous oscillation in the absence of an external resonator. This is important in long-tube brass instruments where the lips must be buzzed at the correct frequency during the initial transient before reflections return from the bell of the instrument.

It is easiest to see how this can happen by considering the player's mouth as a small cavity of volume $V$. Its acoustic impedance is thus

$$
Z_{\mathrm{t}} = - \frac{j \rho c^2}{V \omega}.
\tag{13.12}
$$

Now, for a buzzing lip valve, as shown in Fig. 13.1(b), the flow U is nearly in phase with the displacement x, so that the term $-\gamma_6Z_tU$ inserted into Eq. (13.7) by Eq. (13.9) has phase $+90^{\circ}$ relative to x and so is in phase with dx/dt. It therefore acts to cancel the damping term in dx/dt on the left side of Eq. (13.7). If the mouth volume V is small, then the effective damping may become negative so that autonomous oscillation at the resonance frequency of the lip valve can occur. A closer analysis shows that there is a relation between threshold blowing pressure for autonomous oscillation and mouth cavity volume of the form shown in Fig. 13.7.

When the same argument is applied to a reed valve of the woodwind type, as exemplified in Fig. 13.1(a), we see that the flow U has opposite phase to the valve displacement x. We therefore conclude that the mouth-cavity effect increases the effective reed damping in this case and does not lead to oscillation. The fact that it is possible to make an oboe or bassoon reed “crow” by <!-- page: book 357 / pdf 368 --> blowing it when detached from the instrument may be attributed to the effect of the Bernoulli force term in Eq. (13.7) or to other more subtle effects (St. Hilaire et al., 1971).

![Fig. 13.7](figures/fig-13-07.png)

**Fig. 13.7.** Pressure threshold for self-oscillation of a blown-open reed supplied with air from a reservoir of specified volume. Details of the scales on each axis depend on the properties of the reed.

## 13.4. Reed Generators Coupled to Horns

We have just seen that reeds that are blown open can vibrate near their natural resonance frequency without the aid of any external resonator, provided that there is a reservoir of limited volume associated with their air supply. Such reeds, which are used in instruments such as the harmonium, mouth organ, and accordion, can be blown either by pressure or by suction, with appropriate choice of $x_0$ . Indeed, if $x_0$ is chosen to be zero and the reed allowed to pass completely through its equilibrium plane, then it will sound equally well with pressure or suction.

Most reed instruments, however, employ a reed in conjunction with some sort of pipe resonator, and it is now appropriate to examine the coupling between these two systems, the one passive and the other active. As we will see later, nonlinear effects can become very important in determining this interaction, but for the present we will be content with a discussion of the first-order linear case. The first thing we must note is that since reed generators are pressure-controlled devices they must operate at the input to a resonator that presents to them a maximum pressure variation—an input impedance maximum for the resonator. It is simplest to discuss this for a cylindrical pipe <!-- page: book 358 / pdf 369 --> and then to indicate how we can extend the argument to horns of other geometries.

As we saw in Eq. (8.35) of Chapter 8, the input admittance of an open cylindrical pipe of length $l$ and cross section $S$ that is damped predominantly by wall losses can be written in the form

$$
Y_{\mathrm{p}} = \left(\frac{S}{\rho c}\right) \left(\frac{H + j \tan k l}{1 + j H \tan k l}\right),
\tag{13.13}
$$

where $\rho$ is the density and $c$ the velocity of sound in air, $k = \omega / c$, and $H$, which decreases with increasing frequency, is the height of the admittance maxima, or depth of the admittance minima, relative to the characteristic pipe admittance $S / \rho c$. The impedance maxima, or admittance minima, near which oscillation can occur are the odd harmonics for which $kl = (2n + 1)\pi / 2$ or

$$
\omega_{\mathbf{p}}^{(n)} = \frac{(2 n + 1) \pi c}{2 l}.
\tag{13.14}
$$

The real part of $Y_p$ is always positive (dissipative), but, from Eq. (13.13), the imaginary part is negative just below an impedance maximum and positive just above. In order that the whole coupled system should be in resonance and that the oscillation should grow, we require that

$$
\mathrm{Im} Y_{\mathrm{r}} = - \mathrm{Im} Y_{\mathrm{p}},
\tag{13.15}
$$

and

$$
- \operatorname{Re} Y_{\mathrm{r}} > \operatorname{Re} Y_{\mathrm{p}}.
\tag{13.16}
$$

Since, as we saw in Fig. 13.6(a), $\operatorname{Im} Y_{\mathrm{r}} > 0$ for a reed that is blown closed, as in woodwinds, this requires that $\operatorname{Im} Y_{\mathrm{p}} < 0$, which implies that the operating frequency $\omega$ should be slightly below a pipe resonance:

$$
\omega = \omega_{\mathrm{p}}^{(n)} - \delta .
\tag{13.17}
$$

Conversely, for a reed blown open as in brass instruments, $\operatorname{Im} Y_{\mathrm{r}} < 0$ as shown in Fig. 13.6(b), so that we must have $\operatorname{Im} Y_{\mathrm{p}} > 0$ and

$$
\omega = \omega_{\mathrm{p}}^{(n)} + \delta .
\tag{13.18}
$$

Thus, for a properly cooperative oscillation, a woodwind reed instrument should sound slightly flat of the normal stopped-pipe resonance because of the dynamics of the reed, and a brass instrument slightly sharp. This is, however, a conclusion reached by considering only a single resonance in the linear approximation. Nonlinearities and multiple resonances may change the behavior of real instruments.

To determine whether the pipe will in fact sound and, if so, in which of its modes, we must use Eq. (13.16). Neglecting nonlinear effects, that mode will sound, preferentially, for which the inequality is most strongly satisfied. The behavior is very different for different types of reed generators.

<!-- page: book 359 / pdf 370 -->

The reed of a woodwind instrument is heavily damped by the player's lips, and the damping is enhanced by the mouth-volume effect discussed in Section 13.3. The real part of the reed admittance is therefore negative and nearly flat up to the reed resonance, as illustrated by the curve for $\gamma_5 = 0.3$ in Fig. 13.4(a). The reed resonance frequency is also typically 6 to 10 times the frequency of the lowest mode of the pipe, so that the oscillation condition [Eq. (13.16)] may be satisfied by several of the lower pipe modes. Typically, however, as given by Eq. (13.13) and illustrated in Fig. 8.11, the mode of lowest frequency has the highest relative impedance $H$ (or lowest relative admittance $1 / H$), so that the instrument sounds this lowest mode.

The metal reed of an organ pipe, though geometrically similar to a clarinet reed, behaves very differently. It has very little damping, so that its admittance is even more sharply peaked than is the curve for $\gamma_5 = 0.1$ in Fig. 13.4(a), and its resonance frequency $\omega_{\mathrm{r}}$ is comparable with the frequency of the first pipe resonance. In these circumstances, $\mathrm{Re}(Y_{\mathrm{r}})$ is sufficiently large at a frequency just below $\omega_{\mathrm{r}}$ that the inequality [Eq. (13.16)] can be satisfied almost anywhere except near an impedance minimum for the pipe. The resonance frequency of the reed therefore dominates the behavior over a wide frequency range near the first pipe resonance, and tuning is achieved by changing the vibrating length of the reed tongue rather than by adjusting the pipe resonator. The sound is strongest when the resonances of the two parts of the system are aligned.

Finally, the behavior of a lip reed, as in a trumpet or horn, is as illustrated in Fig. 13.4(b). The frequency range over which $\mathrm{Re}(Y_{\mathrm{r}})$ is negative is narrow, and the effective damping is small because of the mouth-volume effect discussed in Section 13.3. The behavior is therefore similar to, or even more extreme than, the curve labeled for $\gamma_5 = 0.03$ in Fig. 13.4(b). The lip resonance once again dominates the behavior, and Eq. (13.16) can be satisfied only in a narrow frequency range just above $\omega_{\mathrm{r}}$. There will generally be only one pipe resonance in this range, and the oscillation will drive it. It may be possible to satisfy Eq. (13.16) and produce an oscillation over a considerable range between the pipe resonances, but the sound will be weak compared with that from a well-aligned and cooperating pipe resonance.

We should note again from Eq. (13.11) that if we include the effects of the player's vocal tract, its impedance $Z_t$ simply adds to the pipe impedance $Z_p$ . The player has many accessible variables with which to influence even the linear behavior of an instrument!

All these remarks also apply qualitatively to reeds coupled to horn resonators of shapes other than cylindrical. Indeed, in the linear, small-amplitude approximation we have been using, there is nothing that need be added to cover this more general case. The difference arises when we consider vibrations of larger amplitude and with significant harmonic development, for then the nonlinearities of the reed generator assume an important or even a dominant role.

<!-- page: book 360 / pdf 371 -->

## 13.5. Nonlinearity

In musical instruments involving plucked strings or struck metal plates, nonlinearity came to our attention as an interesting addendum to the description of the behavior of a system that was well described by the linear approximation. The same is not true of instruments producing sustained notes, whether the fundamental oscillator be a bowed string, a vibrating reed, or a deflecting jet. In all these cases of self-regenerating oscillation, nonlinear phenomena determine the onset and decay of oscillation, the amplitude of the steady state, and the harmonic content of the sound. We shall attempt to cover only a few of these points here.

The relation between pressure p and flow U set out in Eqs. (13.6) and (13.7) is clearly a nonlinear one, as also is the simpler quasi-static expression of Eq. (13.3). This means that if we assume a simple variation of pressure at frequency $\omega$ ,

$$
p = p_1 \sin \omega t,
\tag{13.19}
$$

the resulting flow $U$ will contain, as well as terms of frequency $\omega$, terms with frequencies $n\omega$, where $n = 2, 3, 4 \ldots$. The amplitude $U_n$ of the term of frequency $n\omega$ will vary as $p_1^n$ provided $p_1$ is sufficiently small. These higher frequency terms will then interact with the horn, which is fortunately a very nearly linear system, so that the component $U_n \sin n\omega t$ in the flow will give rise to a pressure

$$
p_n = Z_{\mathrm{p}} (\mathrm{n} \omega) U_n \sin n \omega t
\tag{13.20}
$$

at the mouthpiece.

If the reed is of a woodwind type, then generally its resonance frequency $\omega_r$ will be much higher than the fundamental frequency $\omega$, and the motion of the reed, as described by Eq. (13.7), will follow the pressure signal obtained by combining Eq. (13.19) with terms such as those from Eq. (13.20). When this reed deflection x is combined with this new expression for p and inserted in the flow equation [Eq. (13.6)], then a rich harmonic spectrum results with each component rigorously locked in frequency and phase to the fundamental (Fletcher, 1978).

The situation is a little different for an organ reed pipe or the lip generator of a brass instrument, both of which operate with the fundamental $\omega$ almost equal to the reed resonance $\omega_{\mathrm{r}}$. From Eq. (13.7), the reed displacement response $x$ is almost unaffected by these higher frequencies and remains sinusoidal. However, the flow equation [Eq. (13.6)] is sufficiently nonlinear that many phase-locked harmonics of large amplitude are generated, even when $x$ itself is sinusoidal.

Work along these lines was first reported by Benade and Gans (1968) and was further developed for clarinetlike systems by Worman (1971), Wilson and Beavers (1974), and Schumacher (1978). The spectrum generated depends in detail on the geometry of the reed and the resonance properties of the instrument tube, and for that reason we defer its consideration to Chapter 15.

<!-- page: book 361 / pdf 372 -->

It is worthwhile to note, however, the common property of nearly all nonlinear systems that, when the amplitudes of the fundamental and its harmonics are small, the amplitude of the nth harmonic varies as the nth power of the amplitude of the fundamental. Increasing loudness is therefore always associated with increasing harmonic development. At large amplitudes, this rule no longer holds, and the relative harmonic levels in the spectrum approach a limiting distribution.

The case of brass-instrument-type lip generators has similarly been investigated by Backus and Hundley (1971), building on earlier work by Luce and Clark (1967) and on the experimental verification by Martin (1942) that the motion of the lips when playing a brass instrument is essentially sinusoidal. Again, we defer detailed discussion to Chapter 14.

As a brief example of the importance of the resonance properties of the instrument horn in determining reed behavior, we may contrast the case of the saxophone and the clarinet, both of which have flat cane reeds attached to rather similar mouthpieces. The horn of the saxophone is a nearly complete cone and therefore, as we saw in Chapter 8, it has a complete set of impedance maxima at frequencies near $n\omega_1$ . The very general form of the nonlinearity of Eqs. (13.6) and (13.7) leads us to expect a complete set of harmonic components in the flow that can interact back to produce harmonic driving components through Eq. (13.20). This is what is observed.

For the clarinet, however, the instrument tube is essentially cylindrical and has impedance maxima only at frequencies near $(2n - 1)\omega_1$ . Thus, though the reed motion produces flow components at all harmonics of the fundamental $\omega_1$ , only the odd harmonics can react back through Eq. (13.20) to produce driving pressures and so attain large amplitude. This effect is clear in the spectra of low notes on the clarinet which show a very weak second harmonic and consequently a nearly symmetrical waveform. High notes are less affected because the tube impedance behaves less regularly with complex fingerings.

Brass instruments, as we shall see in the next chapter, generally have a flaring bore so designed that impedance peaks are well aligned in frequency with harmonics of the played fundamental. This alignment is clearly important for a rich tone to be produced and for the pitch to remain stable as the loudness and harmonic content are varied (Benade and Gans, 1968; Benade, 1973).

Finally, we note that sometimes, in either brass or more particularly woodwind instruments, conditions may be modified by using special fingerings or lip positions so that the reed generator can drive, simultaneously, two horn resonances, $\omega_1$ and $\omega_2$ , that are not harmonically related. The nonlinearity of the flow through the reed will then generate all sum and difference frequencies $n\omega_1 \pm m\omega_2$ to produce a broadband, multiphonic sound (Bartolozzi, 1981; Backus, 1978). Reliable production of such sounds requires a reed, such as in a clarinet, that can present a negative acoustic conductance over an appreciable frequency range, together with a set of horn resonances that is sufficiently inharmonic to defeat the natural tendency of nonlinear systems to achieve frequency locking (Fletcher, 1978).

<!-- page: book 362 / pdf 373 -->

## 13.6. Time-Domain Approach

In all this development, we have adopted what amounts to a frequency-domain approach, since we have considered the behavior of a single component of frequency $\omega$ and then gone on to more complex cases by combining the effects of components of different frequencies. This is perfectly correct provided that we remember, as we have done, that the reed-generator system is not linear, so that we cannot simply add the effects of terms of different frequency or amplitude, but must consider the cross-product terms as well. This is extremely complicated if more than about three harmonics of the fundamental are considered, so that in practice we are limited to small-amplitude excitations of the system.

In woodwind and brass instruments, at realistic playing levels, the reed or lip generator is generally driven into a highly nonlinear part of its characteristic. The air column in the horn of the instrument, however, retains its essentially linear behavior. In these circumstances, it is simpler to treat the whole system in the time domain rather than going to the frequency domain. The reed or lip generator, nonlinearities and all, is completely described by a set of differential equations, as discussed in Section 13.2, and this formulation is naturally in the time domain. These equations have pressures and flows that are coupled to the horn of the instrument, and their behavior can also be expressed in the time domain as discussed in Section 8.12. Rather than a differential equation, this involves an integral equation that describes the effect of reflections from the open end of the horn and from finger holes or other discontinuities along its length.

Approximate analytical solution of these equations is nearly impossible without assuming a sinusoidal oscillation, which is equivalent to transforming to the frequency domain. It is, however, quite straightforward to solve the equations directly, using numerical methods on a small computer for a particular system. This solution can be carried out for an arbitrarily large excitation level and leads directly to the pressure and flow waveforms and hence to the waveform and spectrum of the radiated sound. Schumacher (1981) has done this for the case of the clarinet, with calculated waveforms agreeing well with those found experimentally, but there does not yet appear to be any published treatment of a lip-driven brass instrument. The difficulties of the method arise from devising an adequate model for the behavior of the generator and in relating the reflection characteristics of the horn to its physical profile, rather than from any mathematical problems.

The time-domain approach has the added advantage that it is able to treat quite simply the starting and finishing transients of the sound, and indeed the starting transient is calculated automatically as the program begins its integration of the equations. This is important, since transients make a very large contribution to the individuality of musical sounds. The frequency-domain approach, in contrast, works best for steady sounds, and special methods must be used if we wish to examine transients (Fletcher, 1976).

<!-- page: book 363 / pdf 374 -->

Starting transients in brass instruments, with their long horns, are particularly important, since for high notes the lip generator must go through several cycles of its oscillation before any reflection returns from the horn mouth to stabilize and reinforce the motion.

Despite these differences, one domain is simply the Fourier transform of the other, and the same information is available, in principle, from either approach, though nonlinearity forbids simple transformation. Which one is more appropriate depends on the information we are seeking about the system. In what follows, we will mostly carry out our discussion in the frequency domain, since it relates naturally to the normal modes that are a unifying theme of this book.

## References

- Backus, J. (1961). Vibrations of the reed and air column in the clarinet. J. Acoust. Soc. Am. 33, 806–809.

- Backus, J. (1963). Small-vibration theory of the clarinet. J. Acoust. Soc. Am. 35, 305–313; erratum (1977) 61, 1381–1383.

- Backus, J. (1978). Multiphonic tones in the woodwind instruments. J. Acoust. Soc. Am. 63, 591–599.

- Backus, J. (1985). The effect of the player's vocal tract on woodwind instrument tone. J. Acoust. Soc. Am. 78, 17–20.

- Backus, J., and Hundley, T.C. (1971). Harmonic generation in the trumpet. J. Acoust. Soc. Am. 49, 509–519.

- Bartolozzi, B. (1981). “New Sounds for Woodwinds.” 2nd ed. Oxford Univ. Press, London and New York.

- Benade, A.H. (1973). The physics of brasses. Sci. Am. 299(1), 24–35.

- Benade, A.H. (1986). Interactions between the player's windway and the air column of a musical instrument. Cleveland Clinic Quart. 53 (1), 27–32.

- Benade, A.H., and Gans, D.J. (1968). Sound production in wind instruments. Ann. N.Y. Acad Sci. 155, 247–263.

- Clinch, P.G., Troup, G.J., and Harris, L. (1982). The importance of vocal tract resonance in clarinet and saxophone performance—A preliminary account. Acustica 50, 280–284.

- Fletcher, N.H. (1976). Transients in the speech of organ flue pipes—A theoretical study. Acustica 34, 224–233.

- Fletcher, N.H. (1978). Mode locking in non-linearly excited inharmonic musical oscillators. J. Acoust. Soc. Am. 64, 1566–1569.

- Fletcher, N.H. (1979a). Air flow and sound generation in musical wind instruments. Ann. Rev. Fluid Mech. 11, 123–146.

- Fletcher, N.H. (1979b). Excitation mechanisms in woodwind and brass instruments. Acustica 43, 63–72; erratum (1982) 50, 155–159.

- Fletcher, N.H. (1983). Acoustics of the Australian didjeridu. Australian Aboriginal Studies 1, 28–37.

- Fletcher, N.H., Silk, R.K., and Douglas, L.M. (1982). Acoustic admittance of air-driven reed generators. Acustica 50, 155–159.

<!-- page: book 364 / pdf 375 -->

- Johnston, R., Clinch, P.G., and Troup, G.J. (1986). The role of vocal tract resonance in clarinet playing. Acoustics Australia 14, 67–69.

- Luce, D., and Clark, M. (1967). Physical correlates to brass-instrument tones. J. Acoust. Soc. Am. 42, 1232–1243.

- Martin, D.W. (1942). Lip vibrations in a cornet mouthpiece. J. Acoust. Soc. Am. 13, 305–308.

- St. Hilaire, A.O., Wilson, T.A., and Beavers, G.S. (1971). Aerodynamic excitation of the harmonium reed. J. Fluid Mech. 49, 803–816.

- Schumacher, R.T. (1978). Self-sustained oscillations of the clarinet: An integral equation approach. Acustica 40, 298–309.

- Schumacher, R.T. (1981). Ab initio calculations of the oscillations of a clarinet. Acustica 48, 71–85.

- Wilson, T.A., and Beavers, G.S. (1974). Operating modes of the clarinet. J. Acoust. Soc. Am. 56, 653–658.

- Worman, W.E. (1971). Self-sustained nonlinear oscillations of medium amplitude in clarinet-like systems. PhD thesis, Case Western Reserve University, Cleveland, Ohio. University Microfilms, Ann Arbor, Michigan (ref. 71–22869).
