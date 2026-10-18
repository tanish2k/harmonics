---
chapter: 16
title: "Flutes and Flue Organ Pipes"
part: 4
book_pages: 426-466
pdf_pages: 437-477
stage: 2-transcribed
source_sha256: b784c3251102bead11f39a30a506441eb8833bd00c4e4b3628c22d60d9833675
generated_by: uv run harmonics-ingest assemble (edit pages/*.md, not this file)
---

<!-- page: book 426 / pdf 437 -->

# Chapter 16. Flutes and Flue Organ Pipes

Instruments of the flute type, which are made to sound by blowing a stream of air across a hole in some hollow body, are of extremely ancient origin. Their principal modern descendants are the orchestral transverse flute and the flue organ pipe, but the baroque recorder has been revived during the past 50 years and other instruments, such as the end-blown Japanese shakuhachi and the Balkan nai or panpipes, are widely heard.

The physical structure varies considerably from one instrument to another. Some have finger holes and some do not; some use the player's lips to form an air jet and some use a mechanically defined flue or windway. However, they all rely upon the effect of an air jet striking a sharp edge for their acoustical excitation. We therefore begin by considering such a system, coupled to an acoustic resonator, in some detail.

## 16.1. Dynamics of an Air Jet

The mechanics of a fluid jet entering an infinite body of the same or a different fluid is a fundamental physical and mathematical problem to which a great deal of attention has been given during the past 100 years. The literature is very extensive, and the range of the relevant parameters, such as velocity, stretches from infinitesimal through supersonic to relativistic. Only a small fraction of this range concerns us and only a small selection of the possible phenomena.

In the absence of viscosity, compressibility, or other complications, the steady flow of one semi-infinite layer of fluid across another is unstable, as was shown by Rayleigh (1896) nearly a century ago. The behavior is most simply appreciated by supposing that the two layers are separated by the plane $z = 0$ and move respectively in the positive and negative x-directions with equal speeds $\pm V / 2$. If a sinusoidal displacement in the z-direction of the form

$$
h = H \cos \left(\frac{2 \pi x}{\lambda}\right)
\tag{16.1}
$$

<!-- page: book 427 / pdf 438 -->

is imposed on the dividing surface, then the laws of fluid flow dictate that h decreases exponentially with distance away from the dividing surface, and the pressure gradients are in such directions as to cause the initial displacement to grow exponentially with time. The length scale of the physical situation is set by the wavelength of the disturbance, and the time scale is set by the time $t_0 = \lambda / V$ for two points moving with the two layers to separate by a wavelength $\lambda$ .

Detailed analysis shows that the amplitude h increases by a factor $e^{\pi}$ , or about 23, in the characteristic time $t_0$ , so that growth is rapid, with short-wavelength disturbances growing more rapidly than those of long wavelength. By symmetry, the disturbance remains stationary in our coordinate system, which means that if we move along with one of the streams so that it appears stationary and the other stream has a velocity V, then the growing wave will move relative to our observing point with velocity V/2, half that of the moving stream.

Rayleigh's analysis can be extended to the case in which one of the streams has a finite depth $b$. By imposing appropriate conditions at this boundary, the solution represents the behavior of a planar jet of thickness $2b$, constrained to have displacements that are either symmetric or antisymmetric about its midplane—disturbances that may be referred to as varicose or sinuous, respectively. Most of our concern will be with sinuous jets, as shown in Fig. 16.1, rather than with varicose jets, but the latter are acoustically important in some types of whistles in which the jet passes through an aperture rather than meeting an edge.

If we suppose the jet to move with velocity $V$ through a body of stationary fluid, then the length scale is fixed by the undisturbed jet width $2b$, and the behavior is more complicated than in our original problem. In particular, the propagation speed and growth rate of a small disturbance depend significantly on the ratio of its wavelength $\lambda$ to the jet thickness $2b$. If $k = 2\pi/\lambda$, then Rayleigh (1896) showed that the propagation velocities $u$ are

$$
u_{\text{sinuous}} = \frac{V}{1 + \coth k b},
\tag{16.2}
$$

![Fig. 16.1](figures/fig-16-01.png)

**Fig. 16.1.** (a) Sinuous and (b) varicose disturbances of a plane jet.

<!-- page: book 428 / pdf 439 -->

and

$$
u_{\text{varicose}} = \frac{V}{1 + \tanh k b}.
\tag{16.3}
$$

For very short wavelengths, the disturbances are effectively confined to the immediate environment of the two dividing surfaces and the jet thickness is irrelevant. In this case, $kb \gg 1$ and both $u_{sinuous}$ and $u_{varicose}$ approach V/2. For long wavelengths, however, the spread in jet influence in the z-direction, which is of order $\lambda$ , becomes much greater than the jet width. Equations (16.2) and (16.3) show that in this limit, as $kb \rightarrow 0$ , $u_{sinuous} \rightarrow 0$ and $u_{varicose} \rightarrow V$ . Details of the behavior are shown in Fig. 16.2, where u/V is plotted as a function of the Strouhal number kb.

The temporal growth coefficient derived by Rayleigh is more usefully converted to a spatial one so that we follow the growth of the wave as it moves along. The relevant growth relation is then $\exp(\pm \mu x)$, which includes $\sinh(\mu x)$ or $\cosh(\mu x)$, depending on the initial conditions. Rayleigh's results in this form become

$$
\mu_{\text{sinuous}} = k (\coth k b)^{1 / 2},
\tag{16.4}
$$

![Fig. 16.2](figures/fig-16-02.png)

**Fig. 16.2.** Propagation velocity $u$ and growth parameter $\mu$ for disturbances on a plane jet of thickness $2b$ and having a top-hat velocity profile with center velocity $V$.

<!-- page: book 429 / pdf 440 -->

and

$$
\mu_{\text{varicose}} = k (\tanh k b)^{1 / 2},
\tag{16.5}
$$

implying a zero growth rate in the limit of long wavelengths, and with $\mu b$ tending to $kb$, and thus to very large values, for very short wavelengths.

To go a further step toward physical reality, we must include the effects of viscosity. The steady flow of a laminar jet in a fluid of nonzero viscosity has been studied theoretically by Bickley (1937). The result for a jet issuing from a slit of zero width at x = 0 has the form

$$
V (x, z) = 0.4543 \dots \left(\frac{J^2}{\nu x}\right)^{1 / 3} \operatorname{sech}^2 \left(\frac{z}{b}\right),
\tag{16.6}
$$

where the local semithickness $b$ is given by

$$
b = 3.635 \dots \left(\frac{v^2}{J}\right)^{1 / 3} x^{2 / 3}.
\tag{16.7}
$$

Here, v is the kinematic viscosity ( $v \approx 1.5 \times 10^{-5} \, m^2 \, s^{-1}$ for air) and J is the flow integral

$$
J = \int_{- \infty}^{\infty} V^2 d z,
\tag{16.8}
$$

which is just the total momentum flux in the jet, divided by the air density. Clearly, from Eq. (16.6), the jet has a bell-shaped velocity profile that spreads with distance according to Eq. (16.7).

We can use this velocity profile in an analysis similar to that of Rayleigh to refine the predictions, without introducing any of the other effects of viscosity, such as the spreading of the jet. This was done by Savic (1941) who deduced a disturbance speed of the form

$$
u = 1.016 \dots(J \omega)^{1 / 3}
\tag{16.9}
$$

for a sinuous jet, while Drazin and Howard (1966) produced the numerical results shown in Fig. 16.3 for the same situation. Over most of the range, the wave velocity u behaves rather like Eq. (16.9) and is indeed qualitatively similar to the Rayleigh result. The growth parameter $\mu$ , however, behaves very differently, going through a maximum for $kb \approx 0.6$ and becoming negative for kb > 2.0. This more realistic analysis thus removes the catastrophic instability at high frequencies exhibited by a top-hat velocity profile and introduces a preferred wavelength $\lambda \approx 10b$ , near which instability growth of the sinuous type is most rapid.

The expansion of the jet as it travels in the x-direction can be included in the treatment by simply regarding $b$ and $V$, and hence $u$ and $\mu$, as local variables. Growth will not now be simply exponential along the jet but rather it will be concentrated along that part of the jet for which $\lambda \sim 10b$, or equivalently $\omega b / u \sim 0.6$. Further along the jet, we will reach a condition for which $kb > 2$, and disturbance will die away with further propagation.

<!-- page: book 430 / pdf 441 -->

**Fig. 16.3.** Propagation speed $u$ and growth parameter $\mu$ for sinuous disturbances on a jet with a bell-shaped velocity profile of half-width $b$ and center velocity $V$.

While this simple analysis contains many elements of the real behavior of disturbed jets, it overlooks the fact that the model applies only where the disturbance amplitude is small compared both to its wavelength and to the width of the jet. However, for a jet of width 2 mm, the peak value of $\mu$ is about $800 m^{-1}$ , so that the amplitude increases by a factor $e^{0.8}$ or about 2.2 for every millimeter of travel. Even a small disturbance may therefore easily violate this condition. When this happens, the deflection peaks break up to give an alternating street of counter-rotating vortices, as shown in Fig. 16.4. The relevance of this behavior to the acoustics of flutes is small, for reasons that we will see later, but the phenomenon can certainly be observed.

Finally, we must note that not all air jets used to excite musical instruments are laminar, and indeed many of them may be fully turbulent. The velocity profile of a turbulent jet is still bell-shaped, but not exactly the same as the $V(x,0)$ sech$^2(z / b)$ form shown by a laminar jet. However, this is still a good approximation. The half-width $b$ of the jet turns out to be proportional to the distance $x$ and the central velocity $V = V(x,0)$ varies as $x^{-1/2}$, as would be expected from conservation of the flow integral $J$ of Eq. (16.8).

The theory of turbulent jets is not well enough developed to allow a prediction of wave velocity and growth rate, though we might reasonably expect the behavior to be similar to that for a laminar jet with the ordinary viscosity replaced by a scale-dependent eddy viscosity (Fletcher and Thwaites, 1979). Measurements by Thwaites and Fletcher (1980, 1982) show that this expectation is, in the main, fulfilled. Their results show that $u / V$ has a nearly constant value of about 0.5 over a frequency range of a factor 100, with some suggestion of a slight rise to about 0.6 at the highest frequencies measured. The growth parameter $\mu$, in the combination $\mu b$, shows a peak value $\mu b \approx 0.5$ for $kb \approx 0.5$ and drops to zero for $kb > 2$ in very much the same way as <!-- page: book 431 / pdf 442 --> illustrated in Fig. 16.3, provided the wave amplitude is less than about 0.1b. For wave amplitudes about equal to b, the peak value of $\mu b$ is about 0.25 near $kb \approx 0.2$ , and $\mu b$ falls to zero rather below kb = 1.

![Fig. 16.4](figures/fig-16-04.png)

**Fig. 16.4.** Vortex street on a laminar jet emerging from a slit into an acoustic flow field normal to the center plane of the jet.

![Fig. 16.5](figures/fig-16-05.png)

**Fig. 16.5.** Evolution of the velocity profile of a plane jet emerging from a slit.

A real jet emerging from a flue slit shares some of the properties of all the jets we have discussed. Its initial velocity profile is top-hat shaped but tends toward a bell shape as vorticity diffuses in from its edges. It also gradually develops turbulence, so that its evolution in space is rather as shown in Fig. 16.5. The total behavior is therefore complex and depends on jet length.

## 16.2. Disturbance of an Air Jet

All we have written so far concerns the growth of a sinusoidal disturbance once it has been impressed upon a jet. We now look at the way in which the disturbance can be initiated by an acoustic field. The first point to note is that we will be concerned with a jet in a standing wave field near an acoustic <!-- page: book 432 / pdf 443 --> resonator, rather than in a free field. It is therefore useful to separate out the effects of acoustic pressure and acoustic flow. The former is a scalar quantity and can affect the jet only in the sense of inducing varicose modes. The acoustic flow, however, is a vector and so will induce sinuous modes, unless the flow is parallel to the jet, in which case varicose modes can be produced. In nearly all musical instruments, though not in some aperture whistles, the resonator lies on one side of the jet and it is the acoustic flow and its related sinuous modes with which we are concerned (Brown, 1935, 1937; Chanaud, 1970).

An acoustic flow field normal to an unconstrained jet has very little effect upon it but simply moves the whole jet back and forth. What is required to initiate a disturbance on the jet is some sort of shearing motion, and this is best produced by having the jet enter the flow field through a fixed slit located, let us say, at $x = 0$. If $v \exp(j\omega t)$ is the acoustic flow velocity in the $z$-direction at frequency $\omega$, which we suppose to be uniform over the whole plane of the jet, then the acoustic displacement of the jet by the flow can be written

$$
h_1 = - j \left(\frac{v}{\omega}\right) \exp j \omega t.
\tag{\((16.10)\}
$$

This, as we have remarked, has no other effect. At the point $x = 0$, however, the jet is constrained to remain still by virtue of the presence of the slit. This is equivalent to imposing on it, at the point $x = 0$, a disturbance $-h_1$, which will then propagate with velocity $u$ and grow as $\exp(\mu x)$. The total displacement of the jet at a point $x$ will therefore be

$$
h (x) = - j \left(\frac{v}{\omega}\right) \left\{\exp j \omega t - \exp \mu x \exp \left[ j \omega \left(t - \frac{x}{u}\right) \right] \right\}.
\tag{16.11}
$$

It might perhaps be more accurate to replace $\exp \mu x$ by $\cosh \mu x$ since the jet flow cannot change direction instantaneously on leaving the slit, but neither expression is exactly correct. The form of the jet displacement for the simple case in which $u$ and $\mu$ are constant along the jet is shown in Fig. 16.6. The form of the curve is fairly flat for $x < 1 / \mu$, but to the right of this point the second term in Eq. (16.11) dominates, and we have an exponentially growing wave moving to the right with a velocity $u$ that is about half the jet velocity $V$. In a real jet, we allow that $u$ and $\mu$ in Eq. (16.11) are generally functions of $x$ once the jet begins to spread, but the only real effect of this is to reduce both the <!-- page: book 433 / pdf 444 --> wavelength of the disturbance and its growth rate as it propagates along the jet.

![Fig. 16.6](figures/fig-16-06.png)

**Fig. 16.6.** A growing sinuous wave on a plane jet emerging from a slit.

The behavior of jets, as described by Eq. (16.11), has been studied experimentally by Coltman (1986(a), 1968(b), 1976, 1981) and by Fletcher and Thwaites (1979, 1983; also, Thwaites and Fletcher, 1980, 1982). The results confirm the general correctness of the theory. In the downstream region, more than about one wavelength from the flue slit, the second term is dominant and the growing wave propagates with a phase velocity u, which is about half the jet velocity V. Near the flue, however, both terms must be included and their partial cancellation leads to an apparent increase in the phase velocity of the wave.

Once the disturbance amplitude becomes significantly greater than the local jet width, other nonlinear effects intervene and, as we remarked in relation to Fig. 16.4, the wave breaks up into a vortex street. In real musical instruments, the edge with which the jet interacts is generally placed at a sufficiently small distance from the slit that this breakup has not yet occurred, so that the simple wave picture is adequate. No great complication in concept is introduced, however, if there are incipient vortices.

## 16.3. Jet-Resonator Interaction

The essence of the interaction between an air jet and a resonator, as in musical instruments of the flute family, is as shown in Fig. 16.7. The jet emerges as a more-or-less plane sheet from a flue slit, or from the player's lips, crosses an opening in the resonator, and strikes against its more-or-less sharp edge (or lip) on the far side. The nature of the resonator varies from one instrument to another; it could be a simple Helmholtz cavity with a single major resonance or an open or closed pipe with a nearly harmonic resonance series.

Even before we consider the interaction between jet and resonator in detail, we can make a few general points. The most important is that, since the deflection of the jet is the acoustic driving mechanism and since this is driven by the acoustic flow out of the mouth of the resonator, the system will work <!-- page: book 434 / pdf 445 --> best when this flow is a maximum and therefore at an acoustic admittance maximum. This is in contrast to the pressure-driven reed generators discussed in the previous two chapters, which operate at an impedance maximum of the resonator.

![Fig. 16.7](figures/fig-16-07.png)

**Fig. 16.7.** Typical jet geometries when the jet is defined by (a) a mechanical windway and (b) the player's lips.

The other point we should note is that there is a phase shift along the jet caused by the finite wave propagation speed. For a typical blowing pressure $p_0$ of 1 kPa (10 cm water gauge), the initial jet speed V is given by

$$
V = \sqrt{\frac{2 p_0}{\rho}},
\tag{16.12}
$$

where $\rho$ is the density of air, and turns out to be about $40\mathrm{ms}^{-1}$. The distance from the flue slit to the far edge of the hole in the resonator is typically $1\mathrm{cm}$, so that, since the wave speed $u$ is about $V / 2$, the delay time is about half a millisecond. Allowing for jet spreading, the delay may be even longer, so that it is comparable with the period of a resonator oscillation. Clearly, this will be important to the mechanism of excitation.

If we consider just a single mode of frequency $\omega$ in the resonator, this will induce a wave of the same frequency on the jet. The displacement associated with the wave is amplified as it propagates along the jet with the result that the jet tip flips in and out of the resonator at its sharp edge and injects a volume flow at the resonator frequency. It is clear that this process can lead to a sustained oscillation if the phase relations are right, so we now investigate the matter in two stages. First, we look at the behavior of a resonator driven by an oscillating jet, and then we connect the phase and amplitude relations for the whole system.

Several people have studied in detail the way in which a pulsating jet can drive a pipe, chief among the pioneers being Cremer and Ising (1967/1968) and Coltman (1968a, 1968b). Basically, there are two ways in which the drive can be communicated from the jet to the pipe. Either the jet is brought to rest by mixing and thereby generates an acoustic pressure that acts on the flow inside the resonator lip, or else the jet essentially contributes a volume flow that acts on the acoustic pressure inside the resonator lip, which is not zero because of the end correction. Actually, both these driving mechanisms contribute, as shown later by Elder (1973) and by Fletcher (1976a). A further discussion has been given by Yoshikawa and Saneyoshi (1980).

To see what happens, let us adopt the simplifications shown in Fig. 16.8. A jet of air of steady velocity V meets the edge of the resonator so that a fraction of cross section $S_j$ enters the resonator. This blends with an acoustic flow of average velocity $v_m$ into the mouth area $S_m$ of the resonator and, after a small mixing length $\Delta x$ , becomes an acoustic flow velocity $v_p$ into the main pipe of the resonator, the area of which is $S_p$ . It is best for us to define $S_m$ to be the part of the mouth not inside the jet, so that in our simple figure

$$
S_{\mathrm{p}} = S_{\mathrm{m}} + S_{\mathrm{j}}, \quad S_{\mathrm{p}} v_{\mathrm{p}} = (S_{\mathrm{m}} + S_{\mathrm{j}}) v_{\mathrm{m}} + S_{\mathrm{j}} V.
\tag{16.13}
$$

If we consider the momentum balance of the small parcel of air between the <!-- page: book 435 / pdf 446 --> two planes M and P then, after a little algebra and using Eqs. (16.12) and (16.13), we find

![Fig. 16.8](figures/fig-16-08.png)

**Fig. 16.8.** Definition of geometrical parameters for a jet-driven pipe.

$$
\rho \Delta x \left(\frac{d v_{\mathrm{p}}}{d t}\right) + (p_{\mathrm{p}} - p_{\mathrm{m}}) = \rho A_{\mathrm{jp}} (1 - A_{\mathrm{jp}}) V^2,
\tag{16.14}
$$

where $\rho$ is the air density, $p_p$ and $p_m$ are the pressures, assumed uniform, across planes P and M, respectively, and

$$
A_{\mathrm{jp}} = \frac{S_{\mathrm{j}}}{S_{\mathrm{p}}}.
\tag{16.15}
$$

The acoustic flows $U_m = S_mv_m$ and $U_p = S_pv_p$ can be related to the pressures $p_m$ and $p_p$ through equations of the form

$$
p_{\mathrm{m}} = p_{\mathrm{m0}} - Z_{\mathrm{m}} v_{\mathrm{m}} S_{\mathrm{m}},
\tag{16.16}
$$

and

$$
\mathsf{p}_{\mathsf{p}} = \mathsf{p}_{\mathsf{p 0}} + \mathsf{Z}_{\mathsf{p}}^{\prime} \mathsf{v}_{\mathsf{p}} \mathsf{S}_{\mathsf{p}},
\tag{16.17}
$$

where $Z_{\mathrm{m}}$ and $Z_{\mathrm{p}}'$ are impedances at frequency $\omega$ looking out from the volume between planes M and P. If we substitute these equations into Eq. (16.14) and assume that the jet oscillates with frequency $\omega$ so that $A_{\mathrm{jp}}$ in Eq. (16.15) has this same frequency variation, then we find that the pipe flow $U_{\mathrm{p}} = S_{\mathrm{p}}v_{\mathrm{p}}$ can be divided into three parts:

$$
\left| U_{\mathrm{p}} = U_{\mathrm{I}} + U_{\mathrm{II}} + U_{\mathrm{III}}, \right|
\tag{16.18}
$$

where

$$
U_{\mathrm{I}} = \left(\frac{Z_{\mathrm{m}}}{Z_{\mathrm{p}} + Z_{\mathrm{m}}}\right) S_{\mathrm{p}} V A_{\mathrm{jp}},
\tag{16.19}
$$

and

$$
U_{\mathrm{II}} = \left(\frac{\rho V^2}{Z_{\mathrm{p}} + Z_{\mathrm{m}}}\right) A_{\mathrm{jp}},
\tag{16.20}
$$

both at frequency $\omega$ , and $U_{III}$ is a small nonlinear term at frequency $2\omega$ that we can neglect. The term in $\Delta x$ in Eq. (16.14) has been used to convert the pipe impedance $Z_p^{\prime}$ on the plane P to a new value $Z_p$ evaluated at plane M.

<!-- page: book 436 / pdf 447 -->

It is clear that $U_{\mathrm{I}}$ is the pipe flow produced by the jet flow $S_{\mathrm{p}}V$ acting inside the mouth impedance $Z_{\mathrm{m}}$, while $U_{\mathrm{II}}$ is the effect produced by the dynamic jet pressure $\rho V^2$. Both of these terms, and hence $U_{\mathrm{p}}$ itself, are at a maximum when the series impedance $Z_{\mathrm{p}} + Z_{\mathrm{m}}$ is at a minimum, and this is just the resonance condition for the pipe loaded by its mouth impedance $Z_{\mathrm{m}}$.

If the frequency is not too high, then $Z_{\mathrm{m}}$ can be related to the end correction $\Delta L$ at the open mouth by

$$
Z_{\mathrm{m}} = \frac{j \rho \omega \Delta L}{S_{\mathrm{p}}},
\tag{16.21}
$$

so that using Eq. (16.15) we can write Eqs. (16.18)-(16.20) in the form

$$
U_{\mathrm{p}} = \frac{(\rho V + j \rho \omega \Delta L) V S_{\mathrm{j}}}{S_{\mathrm{p}} Z_{\mathrm{s}}},
\tag{16.22}
$$

where $VS_j$ is the jet flow into the pipe at frequency $\omega$ and $Z_s$ is the series impedance,

$$
Z_{\mathrm{s}} = Z_{\mathrm{p}} + Z_{\mathrm{m}},
\tag{16.23}
$$

also at frequency $\omega$ . From Eq. (16.22), it is clear that the two drive mechanisms, associated with the two terms in brackets, contribute driving forces that differ by $90^{\circ}$ in phase as well as behaving differently with jet velocity and frequency.

This treatment, due in the first place to Elder (1973), building on earlier work, makes assumptions about mixing behavior between planes M and P and about flow across those planes that are not fully justified, so Eq. (16.22) is therefore only a first approximation to the detailed drive behavior, but it contains most of the essential physics and is an adequate approximation for our present purposes. In most practical situations, $\omega\Delta L > V$ , so that the volume-flow mechanism dominates, but we cannot really neglect the pressure-drive term.

## 16.4. The Regenerative Excitation Mechanism

We can now put this whole analysis together into a model describing the behavior of a resonator driven by an air jet. To do this, it is most convenient to separate the generator part of the system from the resonator by a plane, such as P or M in Fig. 16.8, and work out the effective acoustic admittance of the generator as we did in the case of a vibrating reed. Our analysis will necessarily lack something in rigor, in the interests of removing nonessential complication, but it still gives a good insight into the actual behavior.

Assume, then, that the jet is short enough that it does not break up into vortices before it reaches the lip, and that the mixing of the jet with the resonator flow is so rapid that the pressure $p_{\mathrm{p}}$ and flow $U_{\mathrm{p}}$ are both uniform over the plane P in Fig. 16.8. Then, assume further that the mixing length $\Delta x$ is very small, so that, from the momentum balance equation, Eq. (16.14), and <!-- page: book 437 / pdf 448 --> the definition Eq. (16.15), we have in the limit $\Delta x\to 0$

![Fig. 16.9](figures/fig-16-09.png)

**Fig. 16.9.** Equivalent network defining the mouth admittance $Y_{\mathrm{m}}$ and jet admittance $Y_{\mathrm{j}}$ connected to the pipe admittance $Y_{\mathrm{p}}$.

$$
p_{\mathrm{p}} - p_{\mathrm{m}} \approx \frac{\rho V^2 S_{\mathrm{j}}}{S_{\mathrm{p}}} = \frac{\rho V U_{\mathrm{j}}}{S_{\mathrm{p}}},
\tag{16.24}
$$

where $p_m$ is the pressure on the plane M, assumed uniform outside the jet, $S_j$ is the sinusoidally varying area of the jet flowing into the resonator at its lip, and $U_j$ is the magnitude of this flow.

Now, as shown in Fig. 16.9, we conceptually divide the generator admittance $Y_{\mathrm{g}}$ into two parts $Y_{\mathrm{m}}$ and $Y_{\mathrm{j}}$, referring to the mouth and jet respectively, but noting, as shown by the coupling line, that the mouth flow controls the jet flow as we have already discussed.

The acoustic flow out through the mouth of the resonator is

$$
U_{\mathrm{m}} = v_{\mathrm{m}} S_{\mathrm{m}} = p_{\mathrm{m}} Y_{\mathrm{m}} \approx \frac{p_{\mathrm{m}} S_{\mathrm{p}}}{j \omega \rho \Delta L},
\tag{16.25}
$$

where $\Delta L$ is the end correction at the mouth and we have neglected the dissipative part of $Y_{\mathrm{m}}$.

Now, since $v_m$ is the same as v in Eq. (16.11), we can use that expression to give the outward displacement $h(l)$ of the jet where it meets the lip at a distance l from the flue slit. Neglecting the first term in Eq. (16.11) and omitting the implicit time variation $\exp j\omega t$ , we have

$$
h (l) \approx j \left(\frac{v_{\mathrm{m}}}{\omega}\right) \exp \mu l \exp \left(- \frac{j \omega l}{u}\right),
\tag{16.26}
$$

where $u \approx V/2$ . If we assume a top-hat velocity profile for the jet and further assume that $h(l)$ is small compared with the jet width, then the oscillating part of the jet flow into the resonator is

$$
U_{\mathrm{j}} = - V W h (l),
\tag{16.27}
$$

where $W$ is the width of the jet in its planar transverse direction.

If we use Eqs. (16.25) and (16.26), then we can write Eq. (16.27) as

$$
U_{\mathrm{j}} = - \frac{V W G}{\rho \omega^2 \Delta L} \left(\frac{S_{\mathrm{p}}}{S_{\mathrm{m}}}\right) p_{\mathrm{m}},
\tag{16.28}
$$

<!-- page: book 438 / pdf 449 -->

where we have simplified matters by writing

$$
G = \exp \mu l \exp \left(- \frac{j \omega l}{u}\right).
\tag{16.29}
$$

Now, the total flow out of the resonator across the plane $\mathrm{P}$ is

$$
U = U_{\mathrm{m}} - U_{\mathrm{j}} = p_{\mathrm{m}} \left[ \frac{S_{\mathrm{p}}}{j \rho \omega \Delta L} + \frac{V W G}{\rho \omega^2 \Delta L} \left(\frac{S_{\mathrm{p}}}{S_{\mathrm{m}}}\right) \right];
\tag{16.30}
$$

but, from Eqs. (16.24) and (16.28), $p_{\mathrm{p}}$ can be written

$$
p_{\mathrm{p}} = p_{\mathrm{m}} \left(1 - \frac{V^2 W G}{\omega^2 \Delta L S_{\mathrm{m}}}\right),
\tag{16.31}
$$

so that the total generator admittance as seen from plane P is

$$
Y_{\mathrm{g}} = U / p_{\mathrm{p}} \approx \frac{S_{\mathrm{p}}}{j \rho \omega \Delta L} + \frac{V W G}{\rho \omega^2 \Delta L} \left(\frac{S_{\mathrm{p}}}{S_{\mathrm{m}}}\right) \left[ 1 + \frac{V}{j \omega \Delta L} \right],
\tag{16.32}
$$

where we have assumed that the second term within the parentheses in Eq. (16.31) is small and have neglected still smaller terms. If we write

$$
Y_{\mathrm{g}} = Y_{\mathrm{m}} + Y_{\mathrm{j}},
\tag{16.33}
$$

thus defining the parallel combination in Fig. 16.9, then $Y_{\mathrm{m}}$ is just the first term in Eq. (16.32), and the jet admittance $Y_{\mathrm{j}}$ has the value

$$
Y_{\mathrm{j}} \approx \frac{V W}{\rho \omega^2 \Delta L} \left(\frac{S_{\mathrm{p}}}{S_{\mathrm{m}}}\right) \left[ 1 + \frac{V}{j \omega \Delta L} \right] \exp \mu l \exp \left(- \frac{j \omega l}{u}\right).
\tag{16.34}
$$

The term in square brackets, representing the flows I and II of Eq. (16.18), is never much different from unity in magnitude, but it has a phase $-\phi$, where

$$
\phi = \tan^{- 1} \left(\frac{V}{\omega \Delta L}\right),
\tag{16.35}
$$

so we can write

$$
Y_{\mathrm{j}} \approx \frac{V W}{\rho \omega^2 \Delta L} \left(\frac{S_{\mathrm{p}}}{S_{\mathrm{m}}}\right) \exp \mu l \exp \left[ - j \left(\frac{\omega l}{u} + \phi\right) \right],
\tag{16.36}
$$

where $\phi$ is generally small.

There is obviously a problem with this expression in the low-frequency limit as $\omega\rightarrow0$ . This arises because we have not defined a thickness for the jet, so that its flow into the pipe becomes infinitely large. We have also neglected the first term in Eq. (16.11), which is not justified in this limit since, by Eq. (16.4), $\mu\rightarrow0$ also. Rectification of these omissions makes $Y_j$ finite at all frequencies, but the resulting expression is complicated and amplitude dependent. We therefore restrict ourselves, in what follows, to frequencies comparable with, or greater than, the frequency of the pipe fundamental.

<!-- page: book 439 / pdf 450 -->

We can immediately see that $Y_{\mathrm{j}}$ is a negative real quantity when $\omega l / u = \pi - \phi$, and there is very nearly a half-wavelength of the disturbance on the jet, an experimental fact that seems to have been first pointed out by Coltman (1968a). Under these conditions, the resonator will sound at a frequency determined by the condition $\mathrm{Im}(Y_{\mathrm{m}} + Y_{\mathrm{p}}) = 0$, which is the same as the condition $Z_{\mathrm{s}} = 0$ implied in Eqs. (16.22) and (16.23). If the resonator is a pipe of length $L$ with open-end correction $\Delta L'$, it will thus sound at a frequency appropriate to a doubly open pipe of acoustical length $L + \Delta L' + \Delta L$.

The form of the jet admittance $Y_j$ as a function of frequency for a given blowing pressure, and hence fixed V and u, is a spiral as shown in Fig. 16.10(a). For zero frequency, the operating point on the spiral extrapolates to a phase $-\phi$ and rotates steadily clockwise around the spiral as the frequency is raised. This has interesting consequences, for the jet can act as a negative resistance generator whenever the operating point is in the left half of the plane. If $\omega^{*}$ is the frequency of the first crossing of the negative real axis and $\phi$ is small, then these generating ranges are approximately $\frac{1}{2}\omega^{*}$ to $\frac{3}{2}\omega^{*}$, $\frac{5}{2}\omega^{*}$ to $\frac{7}{2}\omega^{*}$, etc., with nongenerating or dissipative frequency ranges in between.

Another way of looking at the behavior is to keep the frequency fixed and vary the blowing pressure $p_0$, which is related to $V$ and $u$ by

$$
p_0 = \frac{1}{2} \rho V^2 \approx 2 \rho u^2.
\tag{16.37}
$$

Again, this gives a spiral, as shown in Fig. 16.10(b), and there are several pressure ranges over which the jet acts as a generator at a given frequency. The operating point rotates anticlockwise increasingly slowly as $p_0$ is raised and extrapolates to the real axis at infinite blowing pressure, though the actual <!-- page: book 440 / pdf 451 --> high-pressure behavior may be different since the approximations used in deriving Eq. (16.34) are then no longer valid.

![Fig. 16.10](figures/fig-16-10.png)

**Fig. 16.10.** General form of (a) jet admittance $Y_{\mathrm{j}}(\omega)$ for a fixed blowing pressure as a function of frequency $\omega$ and (b) jet admittance $Y_{\mathrm{j}}(p_0)$ as a function of blowing pressure $p_0$ for a fixed frequency $\omega$.

The form of the jet admittance curve has been examined experimentally by Cremer and Ising (1967/1968) and, more extensively, by Coltman (1968a, 1968b, 1976, 1981). Coltman's results are not directly interpretable in terms of our treatment because he used a model for his analysis that treated the mouth and jet as two impedances in series rather than two admittances in parallel, but he did find the expected spiral behavior. Measurements confirming our theory more directly were carried out by Fletcher and Thwaites (1979, 1983; Thwaites and Fletcher, 1980, 1982) using an active impedance tube technique. The agreement with theory is moderately good at low blowing pressures and reasonably high frequencies, but deteriorates somewhat at low frequencies and high blowing pressures, a result that is not altogether unexpected in view of the approximations in the theory.

It is interesting and important to note the effect of blowing pressure on sounding frequency in the linear approximation. Suppose we have a cylindrical pipe of length L, then its admittance has the form

$$
Y_{\mathrm{p}} = - j \left(\frac{S_{\mathrm{p}}}{\rho L}\right) \cot k L,
\tag{16.38}
$$

as shown in Fig. 16.11, if we neglect the real part. Similarly, the mouth admittance is

$$
Y_{\mathrm{m}} = - \frac{j S_{\mathrm{p}}}{\rho \omega \Delta L},
\tag{16.39}
$$

and the stability condition for the system is

$$
\mathrm{Y}_{\mathrm{j}} + \mathrm{Y}_{\mathrm{m}} + \mathrm{Y}_{\mathrm{p}} = 0.
\tag{16.40}
$$

Now, if the blowing pressure $p_0$ is adjusted so that $Y_{\mathrm{j}}$ is real and negative—the ideal situation—then, since $\operatorname{Im} Y_{\mathrm{m}} < 0$, we must have $\operatorname{Im} Y_{\mathrm{p}} > 0$, giving a <!-- page: book 441 / pdf 452 --> situation such as that at point A in Fig. 16.11. If the blowing pressure is increased, then, from Fig. 16.10(b), Im $Y_j$ becomes negative and the operating point must move to B in Fig. 16.11, giving a small increase in sounding frequency. The extent of the frequency increase necessary to achieve balance is limited because of the increasing steepness of the $Y_{\mathrm{p}}(\omega)$ curve. For a lower blowing pressure, conversely, the frequency will fall to C, and the extent of the frequency shift may be considerable because of the shape of the curve. This is illustrated in Fig. 16.12.

![Fig. 16.11](figures/fig-16-11.png)

**Fig. 16.11.** Admittance of an open pipe as a function of frequency.

![Fig. 16.12](figures/fig-16-12.png)

**Fig. 16.12.** Sounding frequencies of the modes of a low-Q organ pipe as a function of jet velocity (Coltman, 1976).

Before leaving this section on the linear theory of jet excitation, we must make brief mention of edge tones and vortices, if only because of the prominent place that they held in the jet excitation literature prior to about 1970.

Edge tones are produced when a jet impinges more or less directly on a sharp edge that is physically remote from any acoustic resonant structure (Brown, 1937; Powell, 1961; Coltman, 1976). The edge divides the jet, and the resultant flow is unstable because any fluctuation of the jet to one side of the edge or the other changes the flow pattern in the environment and this feeds back to excite the jet as it leaves the flue, as we have already seen. Phase relations for reinforcement of this instability appear to involve a phase delay on the jet that differs by $\pi/2$ between the edge-tone and organ-pipe cases because of the acoustic effect of the resonator, but the matter is not yet completely clear (Coltman, 1976). It is thus appropriate to state that the mechanism of edge-tone production is very similar to that for the jet drive of a resonator, but there is not an identifiable edge-tone component in the normal mechanism for the sounding of such a resonator.

Experimental studies show that vortices are very often produced both inside and outside the lip of a resonator driven by an air jet (Brown, 1935, 1937; Cremer and Ising, 1967/1968; Coltman 1968(a)). The significant vortices <!-- page: book 442 / pdf 453 --> are probably those shed from the sharp edge of the lip inside the pipe, and the dynamics of their interaction with the acoustic flow is difficult to understand (Howe, 1975). The fact that vortex lines are not included in the ordinary acoustic flow equations emphasizes this difficulty. The role they may have in sound production for large jet amplitudes thus remains uncertain, and a complete jet-drive theory remains to be worked out.

## 16.5. Jet Drive Nonlinearity

In the analysis of jet excitation given in Section 16.4, we have already neglected certain nonlinear terms, such as $U_{III}$ in Eq. (16.18), on the basis that their contribution to total system nonlinearity is small. We now consider the major cause of nonlinearity, which arises from the shape of the velocity profile of the jet.

We have already seen, for example in Eq. (16.6), that the velocity profile of a jet tends toward a smooth bell-shaped form that is well described by

$$
V (z) = V_0 \operatorname{sech}^2 \left(\frac{z}{b}\right),
\tag{16.41}
$$

where $V_0$ and $b$ are local parameters that vary along the jet. If we take $V_0$ and $b$ to be the values appropriate to the $x$-coordinate of the resonator lip and suppose that this lip is offset by a distance $h_0$ from the undisturbed center plane of the jet, then the flow into the resonator when the jet tip is displaced by an amount $h$ is

$$
U_{\mathrm{j}} = W \int_{- \infty}^{h_0} V_0 \operatorname{sech}^2 \left(\frac{z - h}{b}\right) d z = W b V_0 \left\{\tanh \left(\frac{h_0 - h}{b}\right) + 1 \right\}.
\tag{16.42}
$$

The form of this curve is shown in Fig. 16.13. The flow curve for a jet with a top-hat velocity profile is actually quite similar, as shown by the dotted curve in Fig. 16.13, but it has sharp changes of slope.

![Fig. 16.13](figures/fig-16-13.png)

**Fig. 16.13.** Flow $U_{\mathrm{j}}$ of a jet with deflection $h$ into the mouth of a pipe. The steady-state offset is $h_0$. The broken curve shows the flow for a jet with a top-hat velocity profile.

<!-- page: book 443 / pdf 454 -->

![Fig. 16.14](figures/fig-16-14.png)

**Fig. 16.14.** Relative levels of the first three harmonics of an organ pipe as a function of the offset $h_0$ of the jet (Fletcher and Douglas, 1980).

For the simplest case of excitation, the coordinate $h$ varies sinusoidally:

$$
h = a \cos \omega t,
\tag{16.43}
$$

and we can perform a Fourier transform of $U_{\mathrm{j}}$ from its explicit form Eq. (16.42), to determine the harmonic content of the flow (Fletcher and Douglas, 1980). If $a < b$, then the amplitude of the nth harmonic varies as $(a / b)^n$ and there is also a marked dependence on the lip offset $h_0 / b$, as shown in Fig. 16.14. If $h_0 = 0$, so that the jet strikes the lip symmetrically, then no even harmonic components are generated. Conversely, for $h_0 \approx 1.1b$, there is almost no third harmonic but the first and second harmonics are strong. (Fletcher and Douglas, 1980; Nolle, 1983). If the amplitude $a$ of the excitation exceeds $b$, then the maximum amplitudes of all harmonics in the flow are comparable, but the relative behavior of various harmonics with lip offset $h_0$ is still very similar to that shown in Fig. 16.14.

Clearly, this mechanism can lead to considerable harmonic development in the tone emitted by a resonator, particularly if it has higher resonances at frequencies that are nearly integral multiples of the frequency of the fundamental. This occurs for several simple pipe shapes, as we have already seen, <!-- page: book 444 / pdf 455 --> and indeed the mechanism discussed then largely accounts for their radiated spectra (Fletcher and Douglas, 1980).

Another aspect of the nonlinearity shown by Eq. (16.42) or Fig. 16.13 is the saturation in the jet flow $U_j$ for a large amplitude of the jet wave. There is thus an upper limit to the acoustic power input or, equivalently, a progressive fall to zero of the negative conductance of the jet-excited generator. This limit depends on the product $WbV_0$ , but $V_0$ is limited by the phase requirements for excitation of a given resonance and can be increased, within limits, only if the jet length l is increased. We shall return to this point later when we consider some individual instruments.

There are two other points about the nonlinearity of the jet drive that require comment. The first is that the flow $U_{\mathrm{II}}$ of $U_{\mathrm{j}}$, given by Eq. (16.20) and appearing in Eqs. (16.22) and (16.36) clearly involves harmonic components very similar to those associated with $U_{\mathrm{I}}$ since the profiles $V(z)$ and $V(z)^2$ are qualitatively very similar. This term is, however, generally small compared with $U_{\mathrm{I}}$ and alters the behavior very little.

Second, and rather more importantly, the presence of any upper harmonics in the pipe flow will be reflected in propagating waves of appropriate frequency on the jet and consequently in further drive terms. The effect of this interaction is relatively small unless the jet length and velocity are such that it acts as a generator at the harmonic frequency. When this happens, there will be competition between the two modes and the possibility of a transition to the higher mode (Fletcher, 1974).

The relative level of upper harmonics in the sound is greatly influenced by the frequency alignment and $Q$-values of the upper pipe resonances. Good alignment is favored, in simple cylindrical pipes, by a small ratio of pipe radius to length. In pipes or resonators of more complex geometry, particular harmonics or groups of harmonics may be particularly reinforced by resonances of the air column. We will discuss this again in relation to certain types of organ pipes.

## 16.6. Transients and Mode Transitions

The formal theory of transient behavior is easy to write down in terms of the formalism of Chapter 5, each resonator mode obeying an equation of the form

$$
\ddot{x}_n + 2 \alpha_n \dot{x}_n + \omega_n^2 x_n = g (\dot{x}_1, \dot{x}_2, \dots , \dot{x}_n, \dots),
\tag{16.44}
$$

where the function $g$ gives essentially the jet flow into the pipe for an acoustic flow $\dot{x}_n$ in the pipe mouth. The form of $g$ clearly must depend on the blowing pressure $p_0$ and must involve a different phase delay for each mode $x_n$. There will, dominantly, be a tendency for harmonic generation by the mechanism discussed in the previous section, but in any case the jet nonlinearity will tend to lock the modes together as discussed in Chapter 5.

<!-- page: book 445 / pdf 456 -->

**Fig. 16.15.** Development in time of the first three components of a flue organ pipe sound for (a) abrupt, (b) plosive, and (c) slow applications of air pressure (Fletcher 1976b).

<!-- page: book 446 / pdf 457 -->

The nature of the attack transient in the acoustic output of a jet-driven pipe depends on the form of the buildup of pressure in the mouth cavity below the flue. This may be either gradual, abrupt, or even plosive (with an overshoot on the pressure), depending on the way in which the blowing is accomplished. For mechanical systems, such as organ pipes, this depends on the key-valve mechanism, as we shall discuss in Chapter 17, while for mouth-blown instruments, it depends on the tonguing technique used by the player.

Figure 16.15 shows the calculated behavior of the first few modes of a simple organ pipe under these three types of pressure onset (Fletcher, 1976b). In each case, it takes something like 30 periods of the fundamental before the pipe settles into steady speech, though the abrupt application of pressure with no overshoot clearly gives the briefest transient. For the pipe calculated, with a fundamental of about 150 Hz, the transient duration is 0.2 to 0.3 s, in good agreement with experience.

If we look at the possibility of exciting the various modes of a simple open pipe as the blowing pressure is raised, we find pressure regimes for each nearly harmonic mode, as discussed in Section 16.4 and shown in Fig. 16.16. The allowable range is in each case a little less than shown in the figure because of losses in the pipe, but it is clear that there is a good deal of overlap, particularly in the higher modes. Each mode sounds most efficiently near the point of maximum negative conductance of the jet—the negative real axis crossing in Fig. 16.10.

The calculated behavior of a typical flue pipe as the pressure is gradually raised is shown in Fig. 16.17 (Fletcher, 1976c). The measured behavior of real pipes is very similar. It should be noted that there is a certain amount of hysteresis in the behavior—the pipe tends to remain in the mode in which it is sounding as the pressure is changed, rather than making an early transition to another mode. The low-pressure regions shown with broken lines correspond to excitation on the second loop of the spiral of Fig. 16.10 and are not significant in normal playing.

![Fig. 16.16](figures/fig-16-16.png)

**Fig. 16.16.** Pressure ranges over which each of the first four modes of a typical organ pipe or recorder can be made to sound. The points suggest preferred blowing pressures.

<!-- page: book 447 / pdf 458 -->

![Fig. 16.17](figures/fig-16-17.png)

**Fig. 16.17.** Measured overblowing behavior of a simple organ pipe (Fletcher, 1976c).

Our earlier discussion shows that it is the phase shift along the jet that determines the mode in which a pipe will sound—a longer jet can be balanced by a greater blowing pressure. It is also clear, however, that changing jet length has other effects. A long jet requires a high blowing pressure, and we can therefore have a large jet flow into the resonator and a consequently large acoustic output. However, a long jet is necessarily broad when it reaches the lip, and it is therefore relatively inefficient in generating high harmonics, so that the tone is broad rather than keen. We will come to consider these adjustments in more detail in connection with organ pipes in Chapter 17, but they apply also to other jet-excited instruments.

## 16.7. Simple Flute-Type Instruments

Acoustically, the simplest type of flutelike instrument is the panpipes, one example of which is shown in Fig. 16.18. There is a single pipe resonator for each note, made from bamboo cut so that its lower end is closed by a septum in the plant stem. The adjustment of the pipe length is then accomplished by pouring wax into the pipes.

<!-- page: book 448 / pdf 459 -->

![Fig. 16.18](figures/fig-16-18.png)

**Fig. 16.18.** Panpipes and shakuhachi.

The instrument, which generally produces a simple diatonic major scale over a compass of about $1\frac{1}{2}$ to 2 octaves, is sounded by blowing across the top of each pipe with the player's lower lip in contact with one edge of the pipe opening. The pipes are scaled so that their cross sectional area is roughly proportional to length—long pipes are relatively narrower than short pipes—a feature that we discuss again in Chapter 17 in relation to organ pipes.

An incidental effect of the scaling of pipe diameter is a consequent scaling of jet length, which aids in the sounding of high notes. Since the jet length is decreased by a factor of $1 / \sqrt{2}$ for an octave change in pitch because of this geometric constraint, it is necessary to increase the jet speed by a factor of $\sqrt{2}$ or the blowing pressure by a factor of 2 to maintain the appropriate phase relations. We shall see later that this is a common feature in playing many flutelike instruments.

Since the pipe resonators are stopped at their lower ends, their resonance frequencies follow approximately an odd-harmonic series so the second harmonic is very weak in the radiated sound, giving a characteristic hollow quality. The blowing pressure can be varied and the lip used to partly block the pipe opening, thus increasing the end correction and lowering the pitch of the sound dramatically, giving a very flexible performance repertoire in the hands of an expert player. Percussive breathy sounds can also be produced by deliberately failing to satisfy the normal regeneration conditions.

The second simple instrument we should mention is the Japanese shakuhachi [literally a reference to its length: 1 shaku is about a foot or 30 cm, hachi means 8, with the unit sun, about an inch, implied, so a “one-foot-eight”, though both longer and shorter instruments are made] also shown in Fig. 16.18. This is made from the root end of a bamboo plant and constitutes a nearly cylindrical, slightly curved, open tube. The mouth end has a bevel cut on one side that is fashioned to a sharp edge, or may even have an agate wedge inserted. The player blows across the open end but rather more into the instrument than <!-- page: book 449 / pdf 460 --> for the panpipes. Since the tube is open, odd and even harmonics are comparably strong in the radiated sound.

The shakuhachi has just five finger holes, two for the fingers of each hand and one for the left thumb, and is naturally adapted for the playing of traditional Japanese pentatonic music. Lip and blowing variations, however, along with the use of forked fingerings, allow most of the notes of the diatonic scale to be produced. These forced notes add characteristic nuances to the sound of shakuhachi music (Terada, 1906, 1907; Ando and Ohyagi, 1985; Ando, 1986; Yoshikawa and Saneyoshi, 1980).

## 16.8. The Recorder

The next family of instruments to which we direct our attention is that in which the air jet is defined by an extended slit or windway, the shape of the mouth and lip are defined by the construction of the instrument, and the notes of the scale are produced by opening finger holes. With the exception of the ocarina, an instrument in which the resonator is a globular vessel that acts as a single-mode Helmholtz resonator the frequency of which is raised as holes are opened, the instruments of this family use a cylindrical or a slightly tapering rather than flaring air column. Many whistle flutes of this type have flourished at various times, including the flageolet and the still-common penny whistle, but the only instruments to which we need give serious attention are those of the recorder family, also referred to as the English flute, Blockflöte, flûte-à-bec or flauto dolce.

Recorders have a very long history, but they are conveniently divided into renaissance recorders, reflecting the construction details up to the late 17th century, and baroque recorders, incorporating the new design features introduced by the Hotteterre family and others at about that time. Renaissance recorders have a nearly cylindrical bore and a simple outside form, while instruments of the baroque style have a tapering conical bore, two or more separately jointed sections, and decorative turning near the head and foot. Many instruments, particularly of the baroque type, have survived in playable condition and, as a result of the work of Dolmetsch and others, accurate modern reproductions are now available (Hunt, 1972; Morgan, 1981). Relatively little has been published on the acoustics of the recorder (von Lüpke, 1940; Herman, 1959; Bak, 1969/70; Lyons, 1981; Wogram and Meyer, 1984; Martin, 1987).

Baroque recorders are made in a wide range of sizes, as shown in Fig. 16.19. The normal consort consists of soprano (descant), alto, tenor, and bass, though above the soprano there is also a sopranino, only about 24 cm in total length, and below the bass a great bass about 130 cm long. The alto recorder is the usual solo instrument, with a compass of about two and a half octaves upward from $F_4$ . The sopranino lies an octave above this and the bass an octave below. The alternate instruments lie a fourth below (or a fifth above)

<!-- page: book 450 / pdf 461 -->

![Fig. 16.19](figures/fig-16-19.png)

**Fig. 16.19.** Modern recorders based upon some of the best surviving Baroque instruments: (a) alto, and, to a different scale, (b) bass (Moeck).

these pitches, the range of the descant extending down to $C_5$ . The recorders are not transposing instruments in the sense, for example, that clarinets are. Rather, the alto, sopranino, and bass have a fingering system in which the middle note (all left-hand finger holes closed) is a C, as on the bassoon, while for the descant, tenor, and great bass, this fingering is a G as on the flute or oboe. The actual finger-hole disposition is the same on all instruments however, consisting of three main finger holes for each hand, a thumb hole for the left hand, and a little finger hole for the right hand. On some instruments, the lowest two holes are doubled, while the largest instruments use simple keys to bring the finger holes within reach. A generalized fingering chart is shown in Fig. 16.20 (Hotteterre, 1707; Hunt, 1972). Note that the thumb hole serves both as a normal hole and, when half open, as an octave vent.

Even though a tapered conical tube belongs to the Bessel horn family, which we identified in Section 15.1 as being suitable for finger-hole instruments, a tapered incomplete cone excited at its wide end certainly does not fulfill the conditions expected for a suitable bore profile, so its behavior requires further discussion.

Equation (8.51) gives a general expression for the input impedance of an incomplete cone that we can apply to the present case most simply by neglecting the radiation load impedance $Z_{\mathrm{L}}$ at the open end. With this simplification, the

<!-- page: book 451 / pdf 462 -->

![Fig. 16.20](figures/fig-16-20.png)

**Fig. 16.20.** Typical fingering chart for a Baroque recorder.

input impedance is, as in Eq. (8.53),

$$
Z_{\mathrm{in}} = \frac{j \rho c}{S_1} \times \frac{\sin k L \sin k \theta_1}{\sin k (L + \theta_1)},
\tag{16.45}
$$

where $S_1$ is the cross section at the input, L is the bore length (including, if we wish, the end correction at the open end), and $\theta_1$ is related to the distance $x_1$ from the open end to the truncated apex of the cone by

$$
k \theta_1 = \tan^{- 1} k x_1.
\tag{16.46}
$$

An input impedance curve for a typical case in which $x_1$ is equal to L is shown in Fig. 16.21. Since $k\theta_1 < \pi/2$ by Eq. (16.46), it is clear from Eq. (16.45) that the input impedance zeros, which are the operating resonances for a jet-driven instrument, occur for frequencies

$$
\omega_n = \frac{n \pi c}{L},
\tag{16.47}
$$

which are independent of the taper of the pipe and are the same as those of a cylindrical pipe of the same length. The impedance maxima, however, occur when $\sin k(L + \theta_1)$ vanishes, and this raises the frequencies of the lower maxima relative to those of a cylindrical pipe so that they lie closer to one of the neighboring minima rather than midway between them.

We might speculate that one of the advantages this form of impedance curve confers on a tapered instrument relative to a cylindrical one is an increased pitch stability with blowing pressure, for the asymmetrical shape of the lower resonances tends to reduce the drop of pitch as the blowing pressure <!-- page: book 452 / pdf 463 --> is lowered, while a rising pitch at high blowing pressure is self-limiting, as we saw earlier in this chapter. However this effect is very small.

![Fig. 16.21](figures/fig-16-21.png)

**Fig. 16.21.** Input impedance at the large end of an open, tapering, truncated conical pipe, the truncated part being of the same length as the pipe itself.

A more important practical advantage may, however, have been a constructional one. The careful tuning of the best instruments requires adjustments in the diameter of the bore at various places along its length, and this can be achieved for an initially cylindrical bore only by careful and difficult handwork. When the bore is tapered, however, the necessary variations can be built into the tapered reamer used to give the final finish to the bore, with consequent ease of adjustment and reproducibility from one instrument to the next.

The actual taper of the main bore in a typical baroque recorder gives a conical semiangle between 0.5 and 1° and the diameter of the bore at the foot end is typically 0.5 to 0.7 times that at the head (Morgan, 1981). The head joint itself, which makes up about one third of the total instrument length, is usually very nearly cylindrical. This change of taper, which we shall discuss in more detail in relation to transverse flutes, has the effect of flattening slightly the lower resonances of the tube.

As we discussed in connection with Eq. (16.18), the resonance condition for the whole instrument is not actually that its impedance be a minimum at the point of entry of the jet, but rather that the impedance of the air column in series with the impedance of the mouth window be a minimum. This mouth impedance $Z_{\mathrm{m}}$ is essentially an inertance $j\omega M$, which can be evaluated from the mouth dimensions. If $\Delta L$ is the end correction at the mouth, then

$$
\tan k \Delta L = \frac{k M S}{\rho},
\tag{16.48}
$$

<!-- page: book 453 / pdf 464 -->

where $S$ is the bore cross section at the mouth. From Eq. (16.48), since $k\Delta L \ll \pi / 2$ in general,

$$
\Delta L = \frac{M S}{\rho},
\tag{16.49}
$$

but $\Delta L$ decreases slightly with increasing frequency. For an alto recorder, $\Delta L$ is typically about 40 mm in the low frequency limit and decreases to about 30 mm at the top of the range of the instrument.

This variation of $\Delta L$ together with the effect of the cylindrical form of the head joint tends to stretch the intonation of the whole instrument so that high note resonances are sharp and low note resonances flat. Such a stretching of the passive resonance behavior was measured by Lyons (1981) in a careful study of a modern copy of a high-quality Bressan instrument. In actual playing, however, as we discuss presently, it is normal to blow the relatively weakly radiating low notes as strongly as possible, thus raising their pitch, and to do the opposite for strong high notes in order to equalize the sound of the instrument over its compass. This reduces the stretching of the scale from a passive range of -30 cents on low notes and +30 cents on high notes to a range more like -10 to +10 cents, though individual notes may deviate more than this. It is possible that the residual scale stretching is in fact a preferred result since it accords with the stretched octaves generally preferred in music, as determined on average subjects in pitch estimation experiments (Sundberg and Lindqvist, 1973).

The radiated spectrum of a recorder depends on details of its construction and upon the blowing pressure, but generally the fundamental is dominant and the levels of the upper partials are low (Martin, 1987). In some instruments, the third harmonic has greater intensity than the second. This can be understood in terms of our discussion, in Section 16.5, of the offset of the dividing edge or upper lip from the center plane of the jet, though the maker generally uses this variable to ensure prompt attack and an adequately flexible blowing pressure range, rather than for tonal control. There does not seem to be any reason to associate the prominence of the third harmonic with the tapering conical bore, as some writers have done (Herman, 1959).

Performance technique on the recorder involves many subtleties, but the basic variable accessible to the player is blowing pressure. We have already seen that for a fixed windway and lip configuration there is just one blowing pressure that will make the jet present a pure negative conductance, with no reactive component, to the pipe resonator. Since the jet length is fixed and the velocity of the jet varies as the square root of the blowing pressure, this optimal pressure varies as the square of the frequency of the note being played and so increases by a factor of 4 when an octave leap is made. However, this is not what a competent player does. Each note has a considerable range of blowing pressure over which it will sound satisfactorily, as we showed in Fig. 16.16, and, in order to equalize sound output, a skilled player uses a high blowing pressure for low notes and a rather low blowing pressure for high notes, as shown in detail in Fig. 16.22. The general practice is to use a blowing pressure <!-- page: book 454 / pdf 465 --> roughly proportional to frequency, and thus increasing by a factor 2 for an octave jump, but deviations from this rule are necessary to keep the notes in tune and to allow for the sounding characteristics of the individual instrument (Martin, 1987).

![Fig. 16.22](figures/fig-16-22.png)

**Fig. 16.22.** The range of possible blowing pressures $p_0$ for each note on a typical alto recorder and the normal pressure used by a competent player (Martin, 1987).

The onset of each note can also be controlled by tonguing to interrupt the air supply so that the attack is plosive, abrupt, or gradual, giving characteristic audible effects. Legato playing, in which the pipe resonance is varied by altering the fingering while making an appropriate small change in blowing pressure, is also possible. It is difficult to play large leaps in a legato fashion because of the hysteresis associated with the overlapping pressure ranges for sounding of different notes.

## 16.9. The Flute

These days, when we speak of the flute we generally mean the transverse flute, German flute, or Querflöte. It, too, is an instrument of great antiquity and many forms, but consists of a more or less cylindrical pipe, stopped at one end, with a blowing hole near the stopped end and finger holes along its length. Its history is discussed in detail by Rockstro (1890), Baines (1967) and Bate (1975). Before baroque times, flutes were generally cylindrical, but this form was revised in the late seventeenth century, at the same time that the Renaissance recorder developed to its baroque counterpart. The Baroque flute, like the recorder, had a slightly tapered conical main bore and was divided into two <!-- page: book 455 / pdf 466 --> or more sections, the head being nearly cylindrical. It had six main finger holes, an extra hole for the right-hand little finger, and no thumb hole.

Unlike the recorder, the flute continued to develop into the eighteenth and early nineteenth centuries along lines similar to those followed by the oboe, and it progressively acquired keys between and below the six normal finger holes to allow the accurate and even playing of chromatic semitones. The classical flute produced a natural D major scale from its six finger holes without the use of forked fingerings, and five keys were provided for the notes D#, F#, G#, B#, and Ch. Some flutes had two keys for low C# and Ch below the normal compass.

In the mid-nineteenth century, various makers began to develop extended key systems, but credit is generally given to Theobald Boehm for development of a system of key rings and pads that allowed the holes to be large and properly placed and did away with auxiliary keys. Boehm originally applied his mechanism to an improved form of conical bore flute but, about 1847, he completely redesigned the whole instrument and brought it to essentially its present form (Boehm, 1871).

The modern flute, shown in Fig. 16.23, has a cylindrical bore about 19 mm in diameter, except for the head joint, which contracts slightly to about 17 mm toward the mouth or embouchure hole. It has 12 or 13 large holes and 3 small ones, all covered by padded keys, and an elegant unified system of axles and clutches that allows virtually any combination of holes to be closed without moving the fingers from their standard positions. Details of the mechanism are shown by Boehm (1871) and by Bate (1975). Most modern flutes are made of metal, silver or gold in the more expensive models, but many fine instruments were made until about 1930 using a wooden body and silver keyword.

Boehm also developed an alto flute, a transposing instrument sounding a fourth below the normal flute and now often used in jazz as well as classical music. Its mechanism is identical with that of the standard flute except that the position of the finger keys has been shifted to allow convenient handling. Modern bass flutes, sounding an octave below the normal flute, are also made but are used only rarely.

The piccolo is a small flute sounding an octave above the ordinary flute and traditionally lacking the extension keys to C# and C¶ found on the foot joint <!-- page: book 456 / pdf 467 --> of the standard flute. Piccolos are made with either cylindrical and conical bores, and the body may be of metal, wood, or plastic material. Orchestral players generally prefer conical-bored wooden piccolos, while band musicians use cylindrical metal instruments because of their brighter tone.

![Fig. 16.23](figures/fig-16-23.png)

**Fig. 16.23.** (a) A modern flute. The design and key mechanism is very close to that originally established by Boehm, and (b) a Baroque flute.

The flute is the most logically designed of all the woodwinds, and, because it is usually made of metal, good control and reproducibility can be achieved. The tone hole spacings set out by Boehm on the basis of acoustic theory supplemented by practical trials are still recognized as being close to correct, though minor refinements were made by the nineteenth French maker Louis Lot, who introduced the perforated keys now used on many of the best professional flutes, and recently by Albert Cooper, who slightly revised the tone hole positions to achieve an improved scale.

Most important to the tuning and tonal quality of a flute are the bore profile of the head joint, the size of the cavity between the embouchure hole and the stopped end, and the detailed shape of the embouchure hole (Benade and French, 1965; Benade, 1976). Of these, the most significant is the cavity above the embouchure hole, since gross mispositioning of the stopper cork defining this cavity can easily mistune the two lower registers by as much as half a semitone, relative to each other.

The physical situation is shown in Fig. 16.24 along with an analog network representation. The embouchure impedance $Z_e$ is that of an inertance M, the magnitude of which depends on the area $S_e$ and acoustic length $l_e$ of the embouchure hole:

$$
Z_{\mathrm{e}} = j M \omega = \frac{j \rho l_{\mathrm{e}} \omega}{S_{\mathrm{e}}},
\tag{16.50}
$$

where the shielding effect of the player's lips must be taken into account in evaluating $l_{\mathrm{e}}$ and $S_{\mathrm{e}}$. The impedance $Z_{\mathrm{c}}$ is simply that of an acoustic compliance $C$, so that

$$
Z_{\mathrm{c}} = \frac{1}{j \omega C} = \frac{\rho c^2}{j \omega V},
\tag{16.51}
$$

where V is the cavity volume. Now, if $Z_0$ is the characteristic impedance of the flute tube,

$$
Z_0 = \frac{\rho c}{S},
\tag{16.52}
$$

![Fig. 16.24](figures/fig-16-24.png)

**Fig. 16.24.** (a) The tapered head joint of a modern flute showing the embouchure hole and the cavity between the hole and the stopper. (b) An equivalent network showing the cavity impedance $Z_{\mathrm{c}}$ and the embouchure hole impedance $Z_{\mathrm{e}}$.

<!-- page: book 457 / pdf 468 -->

![Fig. 16.25](figures/fig-16-25.png)

**Fig. 16.25.** The dependence upon frequency of the end correction $\Delta L$, measured from the center of the embouchure hole, as a function of the distance in millimeters between the embouchure hole and the stopper, shown as a parameter.

where S is the tube cross-sectional area, then the impedance presented by the embouchure hole and cavity in combination is equivalent to an end correction $\Delta L$ , where

$$
j Z_0 \tan k \Delta L = (Z_{\mathrm{e}}^{- 1} + Z_{\mathrm{c}}^{- 1})^{- 1},
\tag{16.53}
$$

or

$$
\Delta L = \frac{c}{\omega} \tan^{- 1} \left[ \frac{M \omega}{Z_0 (1 - M C \omega^2)} \right].
\tag{16.54}
$$

The behavior of $\Delta L$ depends critically upon the cavity volume $V$, as shown in Fig. 16.25. It can be made to be nearly constant over the range 0 to $2\mathrm{kHz}$ if the stopper is set about $17\mathrm{mm}$ from the center of the embouchure hole in a normal head joint. The end correction $\Delta L$ is then about $42\mathrm{mm}$ with the player's lips in normal position. From the form of Eq. (16.54), however, it is clear that the optimum stopper position depends on the geometry of the embouchure hole and also upon the lip position used by the player.

The effect of the contraction of the bore of the head joint toward the embouchure end can be calculated from the discussion of bore perturbations set out in Chapter 8. From Eq. (8.67), if we measure x from the embouchure hole, then the unperturbed pressure modes have the form

$$
p_0 = \sin k (x + \Delta L),
\tag{16.55}
$$

and the bore has the form

$$
S (x) = S_0 + \Delta S (x).
\tag{16.56}
$$

The normalization integral $N$ of Eq. (8.70) has the value $LS_0 / 2$ if we integrate <!-- page: book 458 / pdf 469 --> over the whole tube including $\Delta L$, and the frequency shift $\delta \omega$ is given, after a little algebra, as

$$
\frac{\delta \omega}{\omega_0} = - \frac{\Delta L^{\prime}}{L} = \frac{1}{L} \int_0^L \frac{\Delta S (x)}{S_0} \cos[ 2 k (x + \Delta L) ] d x,
\tag{16.57}
$$

where $\Delta L'$ is the additional end correction due to the head-joint taper. Since $\Delta S(x)$ is appreciably negative near x = 0 and increases to zero in the length of the head, $\delta\omega/\omega_0$ is negative at all frequencies but has its greatest negative value at low frequencies, for which the cosine term is nearly unity over the whole range of x where $\Delta S$ is nonzero.

It is clear that, by adjusting the form of $\Delta S(x)$, the bore profile in the head joint, the flute maker can vary the relative positions of the mode frequencies in a systematic way. Boehm stated that the head shape should be parabolic, but measurements of flutes made by him show that his profiles were only approximately of this form. Figure 16.26 shows tuning curves calculated by Benade and French (1965) for several head shapes, and it is clear that the differences, while not large, are certainly significant. Related curves can readily be measured (Fletcher et al., 1982). Contemporary flute makers place great store by the tonal qualities of the particular profiles they use, the alignment of resonances perhaps being more important to tone quality than to tuning, <!-- page: book 459 / pdf 470 --> but the reasons for preferring one profile and the corresponding $\Delta L'/L$ curve to another are still obscure.

![Fig. 16.26](figures/fig-16-26.png)

**Fig. 16.26.** Frequency corrections caused by head-joint tapering for three different designs of a flute head joint: (a) Quantz; (b) Rudall Carte; (c) Boehm (Benade and French, 1965).

![Fig. 16.27](figures/fig-16-27.png)

**Fig. 16.27.** The embouchure hole of a modern flute. The larger dimension of the hole is $12\mathrm{mm}$, and its sides are undercut at an angle of about $7^{\circ}$.

The final crucial component of the flute head joint is the embouchure hole across which the air jet is directed. Early flutes of wood had a wall thickness at the head joint of about 5 mm and almost any hole of reasonable size, for example, 7 to 12 mm diameter, could function as an embouchure hole. For an average player, a hole about 10 mm in diameter is best, a smaller one giving a soft, constricted sound and a larger one being loud but less controlled. The reasons for this difference can be understood in part from the change in jet length and, consequently, in the blowing pressure required.

Later flutes often had an elliptical embouchure hole about 10 mm by 12 mm, but Boehm introduced a hole of nearly rectangular shape, as shown in Fig. 16.27, that has since become standard on essentially all flutes, the dimensions being quite closely 10 mm by 12 mm. In a metal flute, the wall thickness is only about 0.3 mm and an embouchure hole simply cut into the wall works rather inefficiently, particularly for low notes. The hole is therefore built up using a metal chimney about 5 mm in height, on top of which is the embouchure plate against which the player's lower lip rests. This arrangement recreates the effective wall thickness of a wooden flute, while the use of a curved metal embouchure plate allows subtle shape adjustments to give optimal lip support. Boehm recommended that the walls of the embouchure hole should not be straight, but rather undercut at an angle of about $7^{\circ}$ , and this is done also by most modern makers. There is, however, scope for much individual hand finishing in this most critical and subtle part of the flute and slight variations in matters such as embouchure plate curvature, edge sharpness, and undercutting angle undoubtedly affect the finer aspects of the response of an instrument.

Although the modern flute has been designed logically, and its key mechanism allows complete freedom in the size and placement of the tone holes, it is not possible to produce a set of primary resonances that is exactly in tune for all notes of the scale. Many flutes have less than perfect scales, being somewhat flat at the bottom of each register and sharp at the top so that the register-break semitone C#–D is too small (Coltman, 1966, 1968b). Modern rescalings of key positions help to correct this problem, though indeed it is well within the range of adjustment available to a competent player. Detailed calculation of the acoustic effect of open and closed tone holes is in fact a very complex business (Coltman, 1979; Strong et al., 1985).

<!-- page: book 460 / pdf 471 -->

## 16.10. Materials

Wooden flutes have generally been made from cocus wood or grenadilla, but novelty flutes in the eighteenth century were often made of materials as diverse as ivory, glass, or porcelain. In 1847, Boehm began making flutes from metal and chose as ideal a hard silver alloy, 900/1000 fine in silver, similar to US coin silver. (Sterling silver is 925/1000 fine.) Pure silver would, of course, be far too soft to use. The flute tubing is hard drawn and seamless and about 0.3 mm in wall thickness. The tone hole chimneys are either spun from the tube wall material or else separately cut and soldered on. The head joint is generally made from the same tubing and drawn onto a steel mandrel to give the precise shape desired. The other components of the flute are generally of comparable quality. The keyword is forged from the same silver alloy, and the springs returning the keys are, in the best flutes, made from 12 carat gold.

Of course, not all flutes use materials of this quality, and students' flutes are generally made from nickel silver, a hard copper–nickel–zinc alloy, which is then silver plated. At the other end of the price scale, some solo players have flutes made entirely of gold (usually 14 carat for strength and hardness) or even from platinum tubing with gold keys.

Certainly there are good mechanical reasons for making flutes from silver, and even more from gold. These materials are excellent to work and polish, and the great durability of the instrument makes their use a good investment. To the players of these instruments, however, the main reason for using these expensive materials is a perceived improvement in tone quality. A complication is, of course, that there is a certain amount of detailed hand finishing in building a flute, and the best makers prefer, and can afford to use, the best materials—gold because of its better working properties is superior to platinum in this sense.

Our brief discussion in Section 15.11 made it clear that the walls of even a metal flute are far too stiff to be excited into appreciable breathing modes by the internal pressure wave, indeed our analysis suggested a vibration level more than 50 dB below that of the air column. The fact that a flute is blown from one side of the tube does allow the possibility of excitation of evanescent higher modes in the head joint near the embouchure hole, however, and these could excite small quadrupole modes (elliptical distortions) in the tube walls. The level of these too, however, will also be extremely small and they do not radiate well. In any case, a small difference in wall thickness would be much more significant to vibration amplitude and resonances than any change in wall material.

Experiments by Coltman (1971) tend to confirm the view that there is no audible distinction between the sounds produced by simple flutes with tubes made from materials as diverse as copper and cardboard, so that the most likely source of any tonal differences between keyed flutes made from different metals lies with simple differences in the geometry of the head joint and embouchure hole.

<!-- page: book 461 / pdf 472 -->

## 16.11. Directional Characteristics

The radiation characteristics of a flutelike instrument are more complicated than those of reed-driven woodwinds. The reasons for this are that not only do we have a row of phase-related sources at the finger holes and pipe foot as we discussed in Section 15.5, but there is also an intense source associated with the motion of the jet in the pipe mouth.

In the case of a simple organ pipe, or a flutelike instrument with all finger holes closed, Eq. (16.13), with Fig. 16.8, predicts and experiments (Coltman, 1969; Franz et al., 1969/1970) confirm that the pipe mouth and open end act as acoustic sources of approximately equal intensity. These sources are in phase for odd harmonics and $180^{\circ}$ out of phase for even harmonics. We have already discussed the radiation from such a doublet source in Section 7.2, and it is clear that the radiation pattern is complex, with a minimum for odd harmonics in a plane normal to the pipe length and through its midpoint. We shall return to this in Section 17.7.

When some of the tone holes are open, then, since the standing wave pattern has appreciable amplitude along the whole length of the instrument tube, particularly for high notes and the upper partials of low notes (Coltman, 1979; Strong et al., 1985), radiation from these holes will contribute significantly.

As we discussed in Section 7.3, a row of open tone hole sources, all with the same phase, as we find in the low register of the instrument, concentrates the radiation pattern to some extent away from the axis of the instrument. For the second harmonic, there is some measure of the same effect with, superimposed upon it, a minimum in the normal plane, as we discussed previously. For higher notes or higher harmonics of low notes, minima develop in other directions as well (Meyer, 1978). Fortunately, in a performance situation, reflections from surrounding objects and the diffuse reverberant field in the listening room tend to average out these directional effects and a reasonably distant listener hears a sound closely related to the total radiated power spectrum.

## 16.12. Performance Technique

Details of the performance technique used by competent flute players have been examined by Coltman (1966, 1968b) and by Fletcher (1975) and are found to accord very well with what we might expect from our knowledge of the physics of sound generation by air jets. The parameters at the disposal of the player in a sustained note are the blowing pressure, the jet length, and the jet cross section, or equivalently the size and shape of the lip opening. The extent to which the player's lower lip covers the embouchure hole is also a parameter, but it is closely related to the jet length. The jet direction in relation to the edge of the embouchure hole can also be adjusted over a small range, but this is a rather subtle variation compared with the others.

<!-- page: book 462 / pdf 473 -->

![Fig. 16.28](figures/fig-16-28.png)

**Fig. 16.28.** (a) Blowing pressure $p_0$ used by experienced flute players for notes of different pitches. All measured pressures lay between the broken lines, and most were within about $30\%$ from a curve characteristic of the player and parallel to that drawn. (b) Jet length $l$ used by experienced flute players for notes of different pitches. All measured values lie between the broken lines (Fletcher, 1975).

Blowing pressure is easy to measure, using a fine tube inserted in the mouth and connected to an appropriate pressure gauge, such as, for example, a simple U-tube containing water. It is found that players universally adjust the blowing pressure $p_0$ when producing a note of nominal frequency f, so that

$$
p_0 \approx 0.8 f,
\tag{16.58}
$$

where $p_0$ is in pascals (100 Pa = 1 cm water gauge) and $f$ is in hertz. This implies a blowing pressure ranging from 2 cm water gauge for $C_4$ up to 15 cm for $C_7$. While some individuals consistently adopt somewhat higher or somewhat lower pressures, these differ by less than a factor 2 from Eq. (16.58), as is shown in Fig. 16.28(a). Players use slightly higher pressures for loud than for soft playing, but the total pressure range for a given note is usually within $\pm 30\%$ of the value given by Eq. (16.58).

In the same way, players are very consistent about the jet length they use, this parameter being easily evaluated from photographs (Fletcher, 1975). As shown in Fig. 16.28(b), the average relation is something like

$$
l \approx 0.14 f^{- 1 / 2},
\tag{16.59}
$$

where $l$ is the jet length in meters for a nominal note frequency $f$ in hertz. Equations (16.58) and (16.59), together with the fact that the wave velocity on the jet is about half the actual jet velocity, give a wave propagation delay of about a quarter of a period between the player's lip opening and the sharp edge of the embouchure plate. This is surprising at first glance since our discussion would lead us to expect nearly a half-period of delay. Two factors probably contribute. The first is that as the jet emerges from the lips it spreads <!-- page: book 463 / pdf 474 --> and slows down, so that the real time delay is longer than that given by this simple calculation. The second is that flute players normally use a blowing pressure that is as high as possible without jumping to the next mode, apparently in the interests of tone quality and pitch stability.

It is interesting to note that a competent flute player can play at will any of the first six modes on a flute with all finger holes closed, simply by adjusting blowing pressure and jet length. It is thus possible to play simple bugle calls on a flute pipe with no finger holes, though only the first few modes are used in normal playing (Sawada and Sakaba, 1980). The frequency selectivity of the air jet generator is quite effective, as shown in Fig. 16.16, although not nearly as sharp as that of a lip-valve brass instrument.

Since blowing pressure is not available as a primary parameter to control loudness, the player must do this by changing the volume flow in the jet through a change in its cross section. Photographs show that a good player uses a lip opening roughly in the form of an ellipse with an axial ratio between about 5:1 and 10:1. The lip opening is contracted for soft playing and also for high notes, as shown in Fig. 16.29.

The spectral analysis of some typical flute notes is shown in Fig. 16.30. It is clear that the harmonic development is quite considerable for low notes, though the higher harmonics are much weaker than for the reed woodwinds. Spectral analysis shows that in soft playing of low notes the level of the fundamental is nearly as high as in loud playing but the harmonic development is much reduced. For higher notes, the spectral envelope is reduced more uniformly.

Flute players customarily use a form of vibrato when playing, and it is interesting to see its origin (Fletcher, 1975). For most players, this lies in a rhythmic variation of blowing pressure $p_0$ , with an amplitude around $0.1p_0$ <!-- page: book 464 / pdf 475 --> and a frequency of 5 to 6 Hz. Analysis of the sound output shows that the level of the fundamental varies but little, while there are large variations in the levels of most of the upper harmonics. The frequency changes very little, and we may characterize the effect as being “timbre vibrato.”

![Fig. 16.29](figures/fig-16-29.png)

**Fig. 16.29.** Lip opening width $W$ and height $h$ used by experienced flute players to produce notes at different pitches and volume levels. All measured values lay between the broken lines (Fletcher, 1975).

![Fig. 16.30](figures/fig-16-30.png)

**Fig. 16.30.** Typical spectra for loud and soft notes of various pitches played by 4 different flutists. The same reference level is used in each case (Fletcher, 1975).

We recognize that some flute players do have very characteristic tonal quantities. Subtle variations are possible between the relative levels of even and odd harmonics, and this can be controlled by changing the precise direction of the jet against the lip of the embouchure. Resonance in the mouth cavity may also have some effect, though its acoustic coupling to the rest of the system is rather small (Coltman, 1973). Finally, the vibrato itself may be very characteristic in depth and frequency, and all these effects are moderated by variables such as blowing pressure and jet length.

## References

- Ando, Y. (1986). Input admittance of shakuhachis and their resonance characteristics in the playing state. J. Acoust. Soc. Jpn. E7, 99–111.

- Ando, Y., and Ohyagi, Y. (1985). Measuring and calculating methods of shakuhachi input admittance. J. Acoust. Soc. Jpn. E6, 89–101.

- Baines, A. (1967). “Woodwind Instruments and their History.” Faber and Faber, London.

<!-- page: book 465 / pdf 476 -->

- Bak, N. (1969/70). Pitch, temperature and blowing-pressure in recorder-playing. Study of treble recorders. Acustica 22, 295–299.

- Bate, P. (1975). "The Flute." Ernest Benn, London.

- Benade, A.H. (1976). “Fundamentals of Musical Acoustics,” pp. 489–504. Oxford Univ. Press, London and New York.

- Benade, A.H., and French, J.W. (1965). Analysis of the flute head joint. J. Acoust. Soc. Am. 37, 679–691.

- Bickley, W.G. (1937). The plane jet. Phil. Mag. 28, 727–731.

- Boehm, T. (1871). “The Flute and Flute-playing.” translated by D.C. Miller, Dover, New York, 1964.

- Brown, G.B. (1935). On vortex motion in gaseous jets and the origin of their sensitivity to sound. Proc. Phys. Soc. (London) 47, 703–732.

- Brown, G.B. (1937). The vortex motion causing edge tones. Proc. Phys. Soc. (London) 49, 493–507.

- Chanaud, R.C. (1970). Aerodynamic whistles. Scientific American 222 (1), 40–46.

- Coltman, J.W. (1966). Resonance and sounding frequencies of the flute. J. Acoust. Soc. Am. 40, 99–107.

- Coltman, J.W. (1968a). Sounding mechanism of the flute and organ pipe. J. Acoust, Soc. Am. 44, 983–992.

- Coltman, J.W. (1968b). Acoustics of the flute. Physics Today 21 (11), 25–32.

- Coltman, J.W. (1969). Sound radiation from the mouth of an organ pipe. J. Acoust. Soc. Am. 46, 477.

- Coltman, J.W. (1971). Effects of material on flute tone quality. J. Acoust. Soc. Am. 49, 520–523.

- Coltman, J.W. (1973). Mouth resonance effects in the flute. J. Acoust. Soc. Am. 54, 417–420.

- Coltman, J.W. (1976). Jet drive mechanisms in edge tones and organ pipes. J. Acoust. Soc. Am. 60, 725–733.

- Coltman, J.W. (1979). Acoustical analysis of the Boehm flute. J. Acoust. Soc. Am. 65, 499–506.

- Coltman, J.W. (1981). Momentum transfer in jet excitation of flute-like instruments. J. Acoust. Soc. Am. 69, 1164–1168.

- Cremer, L., and Ising, H. (1967/1968). Die selbsterregten Schwingungen von Orgelpfeifen. Acustica 19, 143–153.

- Drazin, P., and Howard, L.N. (1966). Hydrodynamic stability of parallel flow of inviscid fluid. Adv. Appl. Mech. 9, 1–89.

- Elder, S.A. (1973). On the mechanism of sound production in organ pipes. J. Acoust. Soc. Am. 54, 1554–1564.

- Fletcher, N.H. (1974). Nonlinear interactions in organ flue pipes. J. Acoust. Soc. Am. 56, 645–652.

- Fletcher, N.H. (1975). Acoustical correlates of flute performance technique. J. Acoust. Soc. Am. 57, 233–237.

- Fletcher, N.H. (1976a). Jet-drive mechanism in organ pipes. J. Acoust. Soc. Am. 60, 481–483.

- Fletcher, N.H. (1976b). Transients in the speech of organ flue pipes—A theoretical study. Acustica 34, 224–233.

- Fletcher, N.H. (1976c). Sound production by organ flue pipes. J. Acoust. Soc. Am. 60, 926–936.

- Fletcher, N.H., and Douglas, L.M. (1980). Harmonic generation in organ pipes, recorders and flutes. J. Acoust. Soc. Am. 68, 767–771.

<!-- page: book 466 / pdf 477 -->

- Fletcher, N.H., and Thwaites, S. (1979). Wave propagation on an acoustically perturbed jet. Acustica 42, 323–334.

- Fletcher, N.H., and Thwaites, S. (1983). The physics of organ pipes. Scientific American 248 (1), 94–103.

- Fletcher, N.H., Strong, W.J., and Silk, R.K. (1982). Acoustical characterization of flute head joints. J. Acoust. Soc. Am. 71, 1255–1260.

- Franz, G., Ising, H., and Meinusch, P. (1969/1970). “Schallabstrahlung von Orgelpfeifen. Acustica 22, 226–231.

- Herman, R. (1959). Observations on the acoustical characteristics of the English flute. Am. J. Phys. 27, 22–29.

- Hotteterre, J.-M. (1707). “Rudiments of the Flute, Recorder and Oboe.” Translated by P.M. Douglas, Dover, New York, 1968.

- Howe, M.S. (1975). Contributions to the theory of aerodynamic sound, with applications to excess jet noise and the theory of the flute. J. Fluid Mech. 71, 625–673.

- Hunt, E. (1972). “The Recorder and its Music.” Barrie and Jenkins, London.

- Lyons, D.H. (1981). Resonance frequencies of the recorder (English flute). J. Acoust. Soc. Am. 70, 1239–1247.

- Martin, J. (1987). Acoustics of the recorder. Ph.D. thesis, University of New England (Armidale, Australia), to be published.

- Meyer, J. (1978). “Acoustics and the Performance of Music,” pp. 83–84, 151–153. Verlag das Musikinstrument, Frankfurt am Main.

- Morgan, F. (1981). “The Recorder Collection of Frans Bruggen.” Zen-On Music Co, Tokyo.

- Nolle, A.W. (1983). Flue organ pipes: Adjustments affecting steady waveform. J. Acoust. Soc. Am. 73, 1821–1832.

- Powell, A. (1961). On the edgetone. J. Acoust. Soc. Am. 33, 395–409.

- Rayleigh, Lord (1894). “The Theory of Sound,” Vol. 2, pp. 376–414. Macmillan, New York. Reprinted by Dover, New York, 1945.

- Rockstro, R.S. (1890). “A Treatise on the Flute.” Reprinted by Musica Rara, London, 1967.

- Savic, P. (1941). On acoustically effective vortex motion in gaseous jets. Phil. Mag. 32, 245–252.

- Sawada, Y., and Sakaba, S. (1980). On the transition between the sounding modes of a flute. J. Acoust. Soc. Am. 67, 1790–1794.

- Strong, W.J., Fletcher, N.H., and Silk, R.K. (1985). Numerical calculation of flute impedances and standing waves. J. Acoust. Soc. Am. 77, 2166–2172.

- Sundberg, J. and Lindqvist, J. (1973). Musical octaves and pitch. J. Acoust. Soc. Am. 54, 922–929.

- Terada, T. (1906). On syakuhati. Proc. Tokyo Math-Phys. Soc. 3, 83–87.

- Terada, T. (1907). Acoustical investigation of the Japanese bamboo pipe, syakuhati. J. College of Sci., Tokyo 21 (10), 1–34. Reprinted in “Scientific Papers,” Vol. 1 (1904–1909), Nos. 18 (pp. 81–85) and 31 (pp. 211–232). Iwanami Syoten, Tokyo, 1939.

- Thwaites, S., and Fletcher, N.H. (1980). Wave propagation on turbulent jets. Acustica 45, 175–179.

- Thwaites, S., and Fletcher, N.H. (1982). Wave propagation on turbulent jets: II. Growth. Acustica 51, 44–49.

- Wogram, K. and Meyer, J. (1984). Zur Intonation bei Blockflöten. Acustica 55, 137–146.

- Yoshikawa, S., and Saneyoshi, J. (1980). Feedback excitation mechanism in organ pipes. J. Acoust. Soc. Jpn. E1, 175–191.
