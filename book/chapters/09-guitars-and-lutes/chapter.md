---
chapter: 9
title: "Guitars and Lutes"
part: 3
book_pages: 207-234
pdf_pages: 219-246
stage: 2-transcribed
source_sha256: b784c3251102bead11f39a30a506441eb8833bd00c4e4b3628c22d60d9833675
generated_by: uv run harmonics-ingest assemble (edit pages/*.md, not this file)
---

<!-- page: book 207 / pdf 219 -->

# Chapter 9. Guitars and Lutes

The modern six-string guitar is a descendant of the sixteenth-century Spanish vihuela, which has its roots in antiquity. Although Boccherini and other composers of the eighteenth century included the guitar in some of their chamber music, the establishment of the guitar as a concert instrument took place largely in the nineteenth century. Fernando Sor (1778–1839) was the first of a long line of Spanish virtuosos and composers for the guitar.

The Spanish luthier Antonio de Torres (1817–1892) contributed much to the development of the modern classical guitar when he enlarged the body and introduced a fan-shaped pattern of braces to the top plate. Francisco Tarrega (1852–1909), perhaps the greatest of all nineteenth century players, introduced the apoyando stroke and generally extended the expressive capabilities of the guitar. Excellent accounts of the historical development of the guitar are given by Jahnel (1981) and by Turnbull (1974).

## 9.1. Design and Construction of Guitars

The modern guitar, shown in Fig. 9.1, has 6 strings, about $65\mathrm{cm}$ in length, tuned to $\mathrm{E}_2$, $\mathrm{A}_2$, $\mathrm{D}_3$, $\mathrm{G}_3$, $\mathrm{B}_3$, and $\mathrm{E}_4$ ($f = 82, 110, 147, 196, 247$, and $330\mathrm{Hz}$). The top is usually cut from spruce or redwood, planed to a thickness of about $2.5\mathrm{mm}$. The back, also about $2.5\mathrm{mm}$ thick, is usually a hardwood, such as rosewood, mahogany, or maple. Both the top and back plates are braced, the bracing of the top plate being one of the critical design parameters.

Acoustic guitars generally fall into one of four families of design: classical, flamenco, flat top (or folk), and arch top. Classical and flamenco guitars have nylon strings; flat top and arch top guitars have steel strings. Steel string guitars usually have a steel rod embedded inside the neck, and their sound-boards are provided with crossed bracing. Several designs for bracing are shown in Fig. 9.2.

<!-- page: book 208 / pdf 220 -->

![Fig. 9.1](figures/fig-9-01.png)

**Fig. 9.1.** An exploded view of a guitar, showing its construction (Rossing, 1982a).

![Fig. 9.2](figures/fig-9-02.png)

**Fig. 9.2.** Various designs for bracing a guitar soundboard: (a) traditional (Torres) fan bracing; (b) Bouchet (France); (c) Ramirez (Spain); (d) crossed bracing (Rossing, 1982a).

## 9.2. The Guitar as a System of Coupled Vibrators

The guitar can be considered to be a system of coupled vibrators. The plucked strings radiate only a small amount of sound directly, but they excite the bridge and top plate, which in turn transfer energy to the air cavity, ribs, and back plate. Sound is radiated efficiently by the vibrating plates and through the sound hole.

Figure 9.3 is a simple schematic of a guitar. At low frequency, the top plate transmits energy to the back via both the ribs and the air cavity; the bridge essentially acts as part of the top plate. At high frequency, however, most of the sound is radiated by the top plate, and the mechanical properties of the bridge may become significant.

Most of these elements have already been discussed separately. Vibrations of a plucked string were discussed in Section 2.8; plates were discussed in Chapter 3; coupled systems were discussed in Chapter 4; and sound radiation was discussed in Chapter 7. We now proceed to examine them in more detail and apply them to the guitar.

<!-- page: book 209 / pdf 221 -->

![Fig. 9.3](figures/fig-9-03.png)

**Fig. 9.3.** Simple schematic of a guitar. At low frequency, sound is radiated by the top and back plates and the soundhole. At high frequency, most of the sound is radiated by the top plate.

(High frequency)

(Low frequency)

## 9.3. Force Exerted by the String

The force exerted by a plucked string on the bridge can be estimated by reference to Fig. 2.8. To a first approximation, the force normal to the top plate will be $T \sin \theta$, and the force parallel to the top plate $T \cos \theta$, where $T$ is the string tension and $\theta$ is the angle between the string and the plate.

The tension $T$ changes during the cycle, however, as the length of the string changes (see Fig. 2.8). If the string has a cross-sectional area $A$ and an elastic (Young's) modulus $E$, we can write

$$
T = T_0 + \Delta T = T_0 + \frac{E A}{L_0} \Delta L.
$$

For small $\theta$, the transverse and longitudinal forces become

$$
\begin{array}{l} F_{\mathrm{T}} = (T_0 + \Delta T) \sin \theta , \\ F_{\mathrm{L}} = (T_0 + \Delta T) \cos \theta \simeq T_0 + \Delta T = T_0 + \frac{E A}{L_0} \Delta L. \end{array}
$$

The change in the transverse force during a cycle is primarily due to the change in the direction or slope. If the string is displaced through a distance d at a point $\beta L_0$ from the bridge and then released,

$$
\sin \theta_1 \simeq \frac{d}{\beta L_0} \quad \text{and} \quad \sin \theta_2 = \frac{d}{(1 - \beta) L_0}.
$$

The change in the longitudinal force, on the other hand, is due mainly to the slight change in length of the string during the cycle. The maximum value

<!-- page: book 210 / pdf 222 -->

![Fig. 9.4](figures/fig-9-04.png)

**Fig. 9.4.** Waveform of the force on a guitar bridge when a string is plucked with a displacement $d = \frac{1}{5}$ of the distance from the bridge to the nut (similar waveforms were calculated by Houtsma et al., 1975).

of $\Delta L$ is given by

$$
\begin{array}{c} \Delta L_{\mathrm{max}} = \sqrt{\beta^2 L_0^2 + d^2} + \sqrt{(1 - \beta)^2 L_0^2 + d^2} - L_0 \\ \simeq \frac{d^2}{2 L_0} \times \frac{1}{\beta(1 - \beta)}. \end{array}
$$

The minimum value of $\Delta L$ is

$$
\begin{array}{l} \Delta L_{\min} = \sqrt{4 \beta^2 L_0^2 + \frac{(1 - 2 \beta)^2 L_0^2}{(1 - \beta)^2 L_0^2} d^2} + \sqrt{(1 - 2 \beta)^2 L_0^2 + \frac{(1 - 2 \beta)^2 L_0^2}{(1 - \beta)^2 L_0^2} d^2} - L_0 \\ \simeq \frac{d^2}{2 L_0} \times \frac{1 - 2 \beta}{2 \beta(1 - \beta)^2}. \end{array}
$$

For $\beta = 1 / 5$, $\Delta L_{\mathrm{max}} = 3.13d^2 /L_0$, $\Delta L_{\mathrm{min}} = 0.94d^2 /L_0$, $\sin \theta_1 = 5d / L_0$, and $\sin \theta_2 = (5 / 4)d / L_0$. The force waveforms are shown in Fig. 9.4.

For a typical high-E nylon string, $L_0 = 65 \, cm$ , $A = 0.36 \, mm^2$ , $E = 5 \times 10^8 \, N/m^2$ and $T_0 = 82 \, N$ . For a deflection d = 3 mm, $T_0d/L_0 = 0.38 \, N$ and $EAd^2/L_0^2 = 0.038 \, N$ , so the maximum transverse force is roughly 16 times greater than the maximum increase in longitudinal force; more importantly, the amplitude of the transverse force pulses is about 40 times greater than the longitudinal pulses and they couple more efficiently to the top plate. However, the longitudinal force pulses are proportional to $d^2$ compared to d for the transverse pulses, so the difference diminishes with increasing amplitude.

The elastic (Young's) modulus for steel is about 40 times greater than for nylon, and static string tensions are about $50\%$ greater, so the longitudinal and transverse force amplitudes will be more nearly equal.

Note that both $F_T$ and $F_L$ increase in amplitude as $\beta$ is made smaller; in fact for $\beta \ll 1$ , both are proportional to $1/\beta$ , so plucking nearer the bridge not only leads to greater forces on the bridge but also to an emphasis on the higher harmonics. A larger plucking force is required to achieve the same deflection d, however.

The waveforms and spectra of the transverse bridge force for an ideal flexible string plucked at its center ($\beta = \frac{1}{2}$), one-fifth ($\beta = \frac{1}{5}$), and one-twentieth

<!-- page: book 211 / pdf 223 -->

![Fig. 9.5](figures/fig-9-05.png)

**Fig. 9.5.** Waveforms and spectra of the transverse bridge force for a string plucked at its center (a), at $\frac{1}{5}$ of its length (b), and at $\frac{1}{20}$ of its length (c) from the bridge. Also shown above the waveforms are the string shapes at successive intervals during the vibration period (Fletcher, 1976b).

<!-- page: book 212 / pdf 224 -->

$(\beta = \frac{1}{20})$ of its length from the bridge are shown in Fig. 9.5. Also shown above the waveforms are the string shapes at successive intervals during the vibration period (compare Fig. 2.8). Note that each $\beta$th harmonic is missing from the spectra. Fourier analysis of the transverse force gives the following expression for the amplitude $F_n$ of $n$th harmonic (Fletcher, 1976a):

$$
F_n = \frac{2 d T_0}{n \pi L_0} \frac{1}{\beta(1 - \beta)} \sin \beta n \pi .
$$

Well below the first missing harmonic, $\sin \beta n\pi \simeq \beta n\pi$ , so

$$
F_n \simeq \frac{2 d T_0}{L_0} \quad n \beta \ll 1.
$$

The discussion thus far has assumed an ideal flexible string, rigid end supports, and a plectrum that is ideally sharp and hard. In the case of a soft broad plectrum, the initial shape of the string before release is two straight segments joined by a smooth curve rather than a sharp angle. If the width of the soft plectrum is $\delta$, then modes with wavelengths shorter than about $2\delta$ are excited very little. This is equivalent to a high-frequency cutoff in the string spectrum at a mode number $n \simeq L / \delta$ (Fletcher, 1976a).

Some effects of string stiffness were discussed in Sections 2.18 and 2.19 and of nonrigid end supports in Section 2.12. If one of the supports is not rigid, nonlinear mode coupling causes the missing harmonics to be excited, typically with a time constant of 0.1 s (Legge and Fletcher, 1984).

It is well known by guitar players that guitar strings, especially the lower strings which are wrapped, become “dead” after a short period of playing. The aging problem is especially critical for steel strings. This problem has been studied theoretically and experimentally in steel strings (Allen, 1976) and in nylon strings (Hanson, 1985), and the conclusion seems to be that the main cause is increased damping due to foreign material that quickly becomes imbedded between the windings. Boiling the strings in a cleaning solution often rejuvenates them.

The tension needed to bring a string to the right pitch depends, of course, on the mass of the string, which in turn depends upon its diameter. Players select strings of different gauges, and thus string tensions vary from one instrument to another. Nylon strings typically require tensions of 50 to 80 N, whereas steel strings require tensions of 100 to 180 N. There appears to be some advantage in selecting string gauges in such a way that the tensions in all six strings will be nearly the same (Houtsma, 1975).

## 9.4. Modes of Vibration of Component Parts

A guitar top plate vibrates in many modes; those of low frequency bear considerable resemblance to the modes of a rectangular plate described in Chapter 3. The mode shape and frequencies change quite markedly when <!-- page: book 213 / pdf 225 --> the braces are added, however, and in addition, they are totally different if the plate is tested with its edge free, clamped, or simply supported (hinged). Relatively few studies of guitar top plate modes, especially with a free edge, have been reported.

![Fig. 9.6](figures/fig-9-06.png)

**Fig. 9.6.** Vibration modes of a guitar plate blank (without braces) with a free edge (adapted from Rossing, 1982b).

Figure 9.6 shows the observed mode shapes and frequencies of a guitar plate without braces (with a free edge), and Fig. 9.7 shows the modes calculated for a plate with traditional fan bracing (also with a free edge), which are reported to be in good agreement with observed mode frequencies and shapes (Richardson and Roberts, 1985). Mode shapes and frequencies for the first five modes in a classical guitar sans back are shown in Fig. 9.8. These are also in reasonably good agreement with the modes calculated by Richardson and Roberts (1985) for a clamped edge, although the actual boundary condition probably is somewhere between clamped and hinged.

Obviously, the observed modal shapes and frequencies of the top plate depend upon the exact boundary conditions and acoustic environment during testing. A very convenient and readily reproducible arrangement is to immobilize the back and ribs of the guitar (in sand, for example) and to close the soundhole; a number of guitars have been tested in this way by various investigators.

Figure 9.9(a) shows the modes of a folk guitar top measured with the back and ribs in sand and the soundhole closed by a lightweight sheet of balsa wood. The modes are quite similar to those of the classical guitar in Fig. 9.8, except that the (1,0) mode now occurs at a higher frequency than the (0,1) mode, and the (2,0) mode has moved up in frequency and changed its shape because of the crossed bracing.

Generally, the back plate of a guitar is rather simply braced with a center strip and three (most classical guitars) or four (folk guitars) cross braces, as <!-- page: book 214 / pdf 226 --> shown in Fig. 9.9(b). Some vibrational modes of the back are shown in Fig. 9.9(b).

![Fig. 9.7](figures/fig-9-07.png)

**Fig. 9.7.** Vibration modes of a classical guitar top plate with traditional fan bracing (adapted from Richardson and Roberts, 1985).

![Fig. 9.8](figures/fig-9-08.png)

**Fig. 9.8.** Vibration modes of a classical guitar top plate glued to fixed ribs but without the back (Jansson, 1971).

Also shown in Fig. 9.9 are the modes of the air cavity of a folk guitar. These were measured with the top, back, and ribs immobilized in sand but with the soundhole open. The lowest mode is the Helmholtz resonance, whose frequency is determined by the cavity volume and the soundhole diameter.$^1$ Higher air modes resemble the standing waves in a rectangular box.

Frequencies of the principal modes of the top plate, back plate, and air cavity in two folk guitars and two classical guitars are given in Table 9.1. The

$^1$ There is also a small dependence upon the cavity shape and the soundhole placement, but these are usually not variables in guitar design. The term “Helmholtz resonance” is sometimes applied to the lowest resonance of the guitar (around 90–100 Hz), but this resonance involves considerable motion of the top and back plates.

<!-- page: book 215 / pdf 227 -->

![Fig. 9.9](figures/fig-9-09.png)

**Fig. 9.9.** (a) Modes of a folk guitar top (Martin D-28) with the back and ribs in sand. (b) Modes of the back with the top and ribs in sand. (c) Modes of the air cavity with the guitar body in sand. Modal designations are given above the figures and modal frequencies below (Rossing et al., 1985).

**Table 9.1.** Frequencies of the principal modes of the top plate, back plate, and air cavity in four guitars.$^a$

<table><tr><td>Top plate</td><td>(0,0)</td><td>(0,1)</td><td>(1,0)</td><td>(0,2)</td><td>(1,1)</td><td>(0,3)</td><td>(2,0)</td><td>(1,2)</td></tr><tr><td colspan="9">Folk</td></tr><tr><td>Martin D-28</td><td>163</td><td>326</td><td>390</td><td>431</td><td>643</td><td>733</td><td>756</td><td></td></tr><tr><td>Martin D-35</td><td>135</td><td>219</td><td>313</td><td>397</td><td>576</td><td>626</td><td>648</td><td>777</td></tr><tr><td colspan="9">Classical</td></tr><tr><td>Kohno 30</td><td>183</td><td>388</td><td>296</td><td>466</td><td>558</td><td></td><td>616</td><td>660</td></tr><tr><td>Conrad</td><td>163</td><td>261</td><td>228</td><td>382</td><td>474</td><td></td><td>497</td><td></td></tr><tr><td>Back plate</td><td>(0,0)</td><td>(0,1)</td><td>(0,2)</td><td>(1,0)</td><td>(0,3)</td><td>(1,1)</td><td>(2,0)</td><td>(1,2)</td></tr><tr><td colspan="9">Folk</td></tr><tr><td>Martin D-28</td><td>165</td><td>257</td><td>337</td><td>369</td><td>480</td><td>509</td><td>678</td><td>693</td></tr><tr><td>Martin D-35</td><td>160</td><td>231</td><td>306</td><td>354</td><td>467</td><td>501</td><td>677</td><td></td></tr><tr><td colspan="9">Classical</td></tr><tr><td>Kohno 30</td><td>204</td><td>285</td><td>368</td><td>417</td><td>537</td><td>566</td><td>646</td><td>856</td></tr><tr><td>Conrad</td><td>229</td><td>277</td><td>344</td><td>495</td><td>481</td><td>573</td><td>830</td><td>611</td></tr><tr><td>Air cavity</td><td>$H(A_0)$(Helmholtz)</td><td>$A_1$(0,1)</td><td>$A_2$(1,0)</td><td>$A_3$(1,1)</td><td>$A_4$(0,2)</td><td>$A_5$(2,0)</td><td></td><td></td></tr><tr><td colspan="9">Folk</td></tr><tr><td>Martin D-28</td><td>121</td><td>383</td><td>504</td><td>652</td><td>722</td><td>956</td><td></td><td></td></tr><tr><td>Martin D-35</td><td>118</td><td>392</td><td>512</td><td>666</td><td>730</td><td>975</td><td></td><td></td></tr><tr><td colspan="9">Classical</td></tr><tr><td>Kohno 30</td><td>118</td><td>396</td><td>560</td><td>674</td><td>780</td><td></td><td></td><td></td></tr><tr><td>Conrad</td><td>127</td><td>391</td><td>558</td><td>711</td><td>772</td><td>1033</td><td></td><td></td></tr></table>

$^a$ From Rossing et al. (1985).

<!-- page: book 216 / pdf 228 -->

main difference is in the relative frequencies of the (1, 0) and (0, 1) modes in the top plates. In the fan-braced classical guitars, the (0, 1) mode occurs at a higher frequency than the (1, 0) mode, while in the cross-braced top plate of the folk guitars and in all the back plates, the reverse is true. In the Martin D-28, the fundamental modes of the top plate and back plate are tuned to almost the same frequency.

## 9.5. Coupling of the Top Plate to the Air Cavity: Two-Oscillator Model

If we ignore, for the moment, motion of the back plate and ribs, the guitar can be viewed as a two-mass vibrating system of the type discussed in Chapter 4, particularly Section 4.6. The two-mass model and its electrical equivalent circuit are shown in Fig. 9.10. The vibrating strings apply a force $F(t)$ to the top plate, whose mass and stiffness are represented by $m_{\mathrm{p}}$ and $k_{\mathrm{p}}$. A second piston of mass $m_{\mathrm{h}}$ represents the mass of air in the soundhole, and the volume $V$ of enclosed air acts as the second spring.

The equivalent electrical circuit in Fig. 9.10(b), one of several possible choices for representing Fig. 9.10(a), is an acoustical impedance representation (Beranek, 1954). The equivalent voltage is the force applied to the top plate divided by the effective top plate area, and the equivalent currents are volume velocities (in m³/s). The following symbols are used:

$M_{\mathrm{p}} = m_{\mathrm{p}} / A_{\mathrm{p}}^2$ is the inertance (mass/area) of the top plate $(\mathrm{kg} / \mathrm{m}^4)$,

$M_{\mathrm{h}} = m_{\mathrm{h}} / A_{\mathrm{n}}^2$ is the inertance of air in the soundhole $(\mathrm{kg} / \mathrm{m}^4)$,

$C_{\mathrm{p}} = A^2 / K_{\mathrm{p}}$ is the compliance of the top plate $(\mathrm{N} / \mathrm{m}^5)$,

$C_{\mathrm{v}} = V / \rho c^2$ is the compliance of the enclosed air $(\mathrm{N} / \mathrm{m}^5)$

$U_p$ is the volume velocity of the top plate (m $^3$ /s),

$U_h$ is the volume velocity of air in the soundhole ( $m^3/s$ ),

$R_{\mathrm{p}}$ is the loss (mechanical and radiative) in the top plate,

$R_{\mathrm{h}}$ is the due to radiation from the soundhole, and

$R_v$ is the loss in the enclosure.

![Fig. 9.10](figures/fig-9-10.png)

**Fig. 9.10.** (a) Two-mass model representing the motion of a guitar with a rigid back plate and ribs. (b) Equivalent electrical circuit for the two-mass model. The equivalent currents are volume velocities (Rossing et al., 1985).

<!-- page: book 217 / pdf 229 -->

![Fig. 9.11](figures/fig-9-11.png)

**Fig. 9.11.** Low-frequency response curve for a Martin D-28 folk guitar with its back plate and ribs immobilized in sand. The bridge was driven on its treble side by a sinusoidal force of constant amplitude, and the acceleration was recorded at the driving point.

The two-mass model predicts two resonances with an antiresonance between them. At the lower resonance, air flows out of the soundhole in phase with the inward moving top plate. In the equivalent circuit in Fig. 9.9(b), this corresponds to $U_{\mathrm{p}}$ and $U_{\mathrm{v}}$ being essentially in phase (they would be exactly in phase if $R_{\mathrm{h}} = R_{\mathrm{v}} = 0$). At the upper resonance, $U_{\mathrm{p}}$ and $U_{\mathrm{h}}$ are essentially opposite in phase; that is, air moves into the soundhole when the top plate moves inward. The antiresonance represents the Helmholtz resonance of the enclosure; $U_{\mathrm{v}}$ and $U_{\mathrm{h}}$ are equal and opposite, and thus $U_{\mathrm{p}}$ is a minimum. This behavior, which is dominant in a guitar at low frequency, is analogous to that of a loudspeaker in a bass reflex enclosure (Caldersmith, 1978).

In Fig. 9.11, the response curve for a folk guitar, with its back and ribs immobilized, illustrates the two-mass model. The two resonances occur at $f_1$ and $f_2$ and the antiresonance at $f_{\mathrm{A}}$. The two resonances $f_1$ and $f_2$ will span the lowest top plate mode $f_{\mathrm{p}}$ and the Helmholtz resonance $f_{\mathrm{A}}$; that is, $f_{\mathrm{A}}$ and $f_{\mathrm{p}}$ will lie between $f_1$ and $f_2$. In fact, it can be shown that $f_1^2 + f_2^2 = f_{\mathrm{A}}^2 + f_{\mathrm{p}}^2$ (Ross and Rossing, 1979; Christensen and Vistisen, 1980). If $f_{\mathrm{p}} > f_{\mathrm{A}}$ (as it is in most guitars, $f_{\mathrm{A}}$ will lie closer to $f_1$ than to $f_2$ (Meyer, 1974).

## 9.6. Coupling to the Back Plate: Three-Oscillator Model

A three-oscillator model that includes the motion of the back is shown in Fig. 9.12 along with its electrical equivalent circuit. The ribs are immobilized, so that the coupling of the top plate to the back plate is via the enclosed air.

<!-- page: book 218 / pdf 230 -->

![Fig. 9.12](figures/fig-9-12.png)

**Fig. 9.12.** (a) Three-mass model of a guitar representing coupled motion of the top plate, back plate, and enclosed air. (b) Equivalent electrical circuit for three-mass model. Symbols are similar to those used in Fig. 9.10 (Rossing et al., 1985).

![Fig. 9.13](figures/fig-9-13.png)

**Fig. 9.13.** Frequency response curve predicted by the three-mass model. A third resonance and a second antiresonance have been added to the response curve of the two-mass model.

Additional circuit elements are the mass $M_{\mathrm{b}}$, compliance $C_{\mathrm{b}}$, loss $R_{\mathrm{b}}$, and volume velocity $U_{\mathrm{b}}$ of the back plate.

The response curve for the three-mass model has a third resonance and a second antiresonance, as shown in Fig. 9.13. In addition $f_1$ has been moved to a slightly lower frequency, and $f_2$ may be moved either upward (for $f_{\mathrm{b}} < f_{\mathrm{p}}$) or downward (for $f_{\mathrm{b}} > f_{\mathrm{p}}$), depending upon the resonance frequencies $f_{\mathrm{p}}$ and $f_{\mathrm{b}}$ of the top and back alone (Christensen, 1982). In most guitars, $f_{\mathrm{b}} > f_{\mathrm{p}}$, so both $f_1$ and $f_2$ are shifted downward by interaction with the flexible back (Meyer, 1974).

The three-mass model predicts that $f_1^2 + f_2^2 = f_A^2 + f_B^2$ . This relationship has been verified by experimental measurements in several guitars with the ribs immobilized (Rossing, et al., 1985).

## 9.7. Resonances of a Guitar Body

The frequency response of a guitar is characterized by a series of resonances and antiresonances. In order to determine the vibrational configuration of the instrument at each of its major resonances, it is usually driven sinusoidally at <!-- page: book 219 / pdf 231 --> one or more points, and its motion observed optically, acoustically, electrically, or mechanically. Optical sensing techniques include holographic interferometry (Stetson, 1981) and laser velocimetry (Boullosa, 1981). Acoustical detection techniques have included using an array of microphones (Strong et al., 1982) and scanning with a single microphone (Ross and Rossing, 1979). An electrical pickup relies on variation in capacitance as the instrument vibrates, and a mechanical pickup consists of an accelerometer or a velocity transducer of very small mass (such as a phonograph cartridge).

The response function depends upon the location of the driving point and sensing point and also on how the guitar is supported. A driving point on the bridge is usually selected, but for at least one prominent resonance there is a nodal line near the bridge, and thus it may be overlooked when the drive point or the sensing point lies on the bridge. It is difficult to overemphasize the importance of clearly describing the driving and sensing points and the method of support when reporting experimental results. Suspending the guitar by rubber bands has proved to be quite a satisfactory test configuration.

The configuration of a guitar at one of its resonances is often called a mode of vibration, but it is not necessarily a normal mode or eigenmode of the system. A resonance may result from exciting two or more normal modes. Only when the spacing of the normal modes is large compared with their natural widths does the vibration pattern at a resonance closely resemble that of a normal mode of vibration (Arnold and Weinreich, 1982).

When a guitar is driven at the bridge, the lowest resonance is usually a barlike bending mode. In the Martin D-28 folk guitar that we tested, it occurred at 55 Hz, and probably has little or no musical importance because it lies well below the lowest string frequency. Barlike bending modes at higher frequencies should not be overlooked, however.

Most guitars have three strong resonances in the 100–200 Hz range due to coupling between the (0,0) top and back modes and the $A_0$ (Helmholtz) air mode. In addition to the coupling via air motion discussed in Section 9.6, the top and back plates in a free guitar are coupled through the motion of the ribs. At the lowest of the three resonances, however, the top and back plates move in opposite directions (i.e., the guitar “breathes” in and out of the soundhole), and so the motion of the free guitar is very little different from the case in which the ribs are clamped. In the D-28, this breathing mode occurs at 102 Hz.

The other two resonances that result from $(0,0)$ -type motion of the component parts usually occur a little above and below 200 Hz, depending upon the stiffness of the top and back plates. In the D-28, they occur at 193 and 204 Hz, as shown in Fig. 9.14. Note the motion of the air in the soundhole; in the upper two resonances, it moves in the same direction as the top plate, thus resulting in strong radiation of sound. At the middle resonance, the lower ribs and tail block move opposite to the main part of the top and back plates. Thus, clamping the ribs lowers this resonance considerably (from 193 to 169 Hz in the D-28; compare Fig. 9.13).

The $(1,0)$ modes in the top plate, back plate, and air cavity generally combine to give at least one strong resonance around 300 Hz in a classical

<!-- page: book 220 / pdf 232 -->

![Fig. 9.14](figures/fig-9-14.png)

**Fig. 9.14.** Vibrational motion of a freely supported Martin D-28 folk guitar at three strong resonances in the low-frequency range.

376 Hz

![Fig. 9.15](figures/fig-9-15.png)

**Fig. 9.15.** Vibrational configurations of a Martin D-28 guitar at two resonances resulting from “see-saw” motion of the (1,0) type.

![Fig. 9.16](figures/fig-9-16.png)

**Fig. 9.16.** Time-averaged holographic interferograms of top-plate modes of a guitar (Guitar BR11). The resonant frequencies and $Q$ values of each mode are shown below the interferograms (Richardson and Roberts, 1985).

<!-- page: book 221 / pdf 233 -->

guitar but closer to 400 Hz in a cross-braced folk guitar. In the D-28, this coupling is quite strong at 377 Hz. Motion of the (0,1) type also leads to fairly strong resonances around 400 Hz in most guitars (Fig. 9.15).

Above 400 Hz, the coupling between top and back plate modes appears to be relatively weak, and so the observed resonances are due to resonances in one or the other of the two plates. A fairly prominent $(2,0)$ top plate resonance is usually observed in classical guitars around 550 Hz, but this mode is much less prominent in folk guitars. Vibrational configurations of a classical guitar top plate at its principal resonance are shown in Fig. 9.16.

## 9.8. Response to String Forces

In Section 9.3, we considered the parallel and perpendicular forces a string exerts on the bridge when it is plucked. The parallel force at twice the fundamental string frequency was found to be small at ordinary playing amplitudes but increases quadratically, so it can become a factor in loud playing. This force exerts a torque whose magnitude depends upon the bridge height and which could be a factor if it occurred at a frequency near a resonance of the $(0,1)$, $(0,2)$, or similar mode having a node near the bridge.

There are, of course, an infinite number of planes in which the string can vibrate; we consider the directions parallel and perpendicular to the bridge. The force parallel to the bridge encourages rocking motion, and thus it can easily excite resonances of the (1,0) type. A perpendicular force anywhere on the bridge can excite the fundamental (0,0) resonances, and if it is applied at the treble or bass sides, it can excite the (1,0) resonances as well.

The effect of various string forces can be better understood by referring to the holographic interferograms in Fig. 9.17. These show the distortion of the top plate that results from static perpendicular and parallel bridge forces and also a torque caused by twisting one of the center strings.

![Fig. 9.17](figures/fig-9-17.png)

**Fig. 9.17.** Holographic interferograms showing top plate distortions for (a) a static force at 1.0 N applied to the sixth string parallel to the bridge, (b) a force of 0.5 N applied to the first string perpendicular to the bridge, (c) a longitudinal force of 2.0 N applied to the first string, and (d) a torque caused by twisting the third string one full turn (Jansson, 1982).

<!-- page: book 222 / pdf 234 -->

![Fig. 9.18](figures/fig-9-18.png)

**Fig. 9.18.** Decay rates of guitar tone for different plucking directions (Jansson, 1983).

Presumably, a player can greatly alter the tone of a guitar by adjusting the angle through which the string is plucked. Not only do forces parallel and perpendicular to the bridge excite different sets of resonances, but they result in tones that have different decay rates, as shown in Fig. 9.18. When the string is plucked perpendicular to the top plate, a strong but rapidly decaying tone is obtained. When the string is plucked parallel to the plate, on the other hand, a weaker but longer tone results. Thus, a guitar tone can be regarded as having a compound decay rate, as shown in Fig. 9.18(c). The spectra of the initial and final parts of the tone vary substantially, as do the decay rates.

![Fig. 9.19](figures/fig-9-19.png)

**Fig. 9.19.** Finger motion and resulting string motion of apoyando and tirando strokes. In the apoyando stroke, the finger comes to rest on an adjacent string; in the tirando stroke, it rises enough to clear it (after Taylor, 1978).

<!-- page: book 223 / pdf 235 -->

Classical guitarists use primarily two strokes, called apoyando and tirando (sometimes called the rest and free strokes). The fingernail acts as sort of a ramp, converting some of the horizontal motion of the finger into vertical motion of the string, as shown in Fig. 9.19. Although the apoyando stroke tends to induce slightly more vertical string motion, there is little difference between the two strokes in this regard. The player can change the balance between horizontal and vertical string motion by varying the angle of the fingertip, however (Taylor, 1978).

## 9.9. Sound Radiation

Sound radiation from a guitar, like any musical instrument, depends on direction and frequency. Even with sinusoidal excitation at a single point (such as the bridge), the radiated sound field is complicated, because several different modes of vibration with different patterns of radiation will be excited at the same time. As pointed out in Section 7.6, some low-frequency modes will radiate quite efficiently when driven well above their natural frequency. This tends to smooth out the sound spectrum, even when measured in a single direction. Figure 9.20 shows the sound spectrum one meter in front of a Martin D-28 folk guitar in an anechoic room when a sinusoidal force of $0.15\mathrm{N}$ is applied to the treble side of the bridge. Also shown is the mechanical frequency response curve (acceleration level versus frequency). Note that most of the <!-- page: book 224 / pdf 236 --> mechanical resonances result in peaks in the radiated sound, but that the strong resonances around 376 Hz and 436 Hz [which represent “seesaw” motion (see Fig. 9.15)] do not radiate strongly in this direction. The “air pumping” mode at 102 Hz radiates efficiently through the soundhole.

![Fig. 9.20](figures/fig-9-20.png)

**Fig. 9.20.** Mechanical frequency response and sound spectrum 1 m in front of a Martin D-28 folk guitar driven by a sinusoidal force of 0.15 N applied to the treble side of the bridge. Solid curve, sound spectrum; dashed curves, acceleration level at the driving point.

![Fig. 9.21](figures/fig-9-21.png)

**Fig. 9.21.** Sound radiation patterns at four resonance frequencies in a Martin D-28 folk guitar (compare with Figs. 9.14 and 9.15, which show the corresponding vibrational configurations) (from Popp and Rossing, 1986).

Figure 9.21 shows polar sound radiation patterns in an anechoic room for the modes at 102, 204, 376, and 436 Hz. The modes at 102 and 204 Hz radiate quite efficiently in all directions, as would be expected in view of their mode shapes (see Fig. 9.14). Radiation at 376 Hz, however, shows a dipole character, and at 436 a strong quadrupole character is apparent, as expected from Fig. 9.15 (Popp and Rossing, 1986).

In an ordinary listening room, the directionality of the sound radiation is obscured by reflections from the walls, ceiling, and other surfaces. Furthermore, the sound spectrum for plucked notes will be quite different from that obtained by applying a sinusoidal driving force to the bridge. Nevertheless, quite a different sound spectrum can be expected at every different location in the room.

## 9.10. Resonances, Radiated Sound, and Quality

The output spectrum of the guitar may be constructed by multiplying the bridge force spectrum (Fig. 9.5) by the frequency response function of the guitar body. This is greatly complicated, however, by the rapid change in the force spectrum with time after the pluck (see Fig. 9.18 and related text).

Caldersmith and Jansson (1980) measured the initial sound level and the rate of sound decay for played notes on guitars of high and medium quality. They found that both the initial sound level and the rate of decay replicate the frequency response curve of the guitar, as shown in Fig. 9.22. At strong resonances, however, the initial levels are slightly lower, and the levels decay faster than predicted by the frequency response curves.

<!-- page: book 225 / pdf 237 -->

![Fig. 9.22](figures/fig-9-22.png)

**Fig. 9.22.** Comparison of the sound level of the fundamentals of played notes (bars) to the guitar frequency response function (solid curve) with its level adjusted for a good fit. A graph of the rate of sound decay (dB/s) versus frequency similarly follows the frequency response curve (Caldersmith and Jansson, 1980).

The results of these experiments suggested one criterion for quality in a guitar. The high-quality guitar had both a higher initial sound level and a faster decay rate than the guitar of medium quality, especially for the sixth string, and it would probably be the instrument of choice in a concert hall. However, the instrument with the slower decay rate might well be preferred for playing slow music in a small, quiet room.

Some extensive listening tests were conducted at the Physikalisch-Technische Bundesanstalt in Braunschweig, Germany, to try to correlate quality in guitars to their measured frequency response (Meyer, 1983a). Some of the features that showed the greatest correlation with high quality were

1. the peak level of the third resonance (around $400\mathrm{Hz}$),

2. the amount by which this resonance stands above the resonance curve level,

3. the sharpness $(Q$ value) of this resonance,

4. the average level of third octaves in the range 80–125 Hz,

5. the average level of third octaves in the range 250–400 Hz,

6. the average level of third octaves in the range 315–500 Hz,

7. the average level of third octaves in the range 80–1000 Hz, and

8. the peak level of the second resonance (around $200\mathrm{Hz}$).

### Negative correlations were found with

1. the sharpness $(Q)$ of first resonance (around $100\mathrm{Hz}$),

2. the average level of third octaves in the range 160–250 Hz,

3. the maximum of the third octave levels above $1250\mathrm{Hz}$, and

4. splitting of the second resonance into two peaks.

<!-- page: book 226 / pdf 238 -->

![Fig. 9.23](figures/fig-9-23.png)

**Fig. 9.23.** Examples of asymmetric top plates.

It is interesting to note the importance of the (0, 1)-type resonance around $400\mathrm{Hz}$ in determining guitar quality. Meyer's experiments indicate that the resonance peak should be tall and sharp, thus boosting the sound level of a rather narrow band of frequencies. However, in most guitars the bridge lies close to the nodal line for the (0, 1) mode, and so it does not drive this mode very efficiently.

In a second paper, Meyer (1983b) explores the dependence of this resonance, as well as other quality features, on the constructional details of the guitar, such as number and spacing of struts, addition of transverse braces, size and shape of the bridge, etc. For example, he finds using fewer struts, varying their spacing, adding transverse bracing, and reducing the size of the bridge to have desirable effects.

Although most classical guitars are symmetrical around their center plane, a number of luthiers have had considerable success by introducing varying degrees of asymmetry into their designs. Most asymmetrical designs use shorter but thicker struts on the treble side, thus making the plate stiffer. Three such top plate designs are shown in Fig. 9.23.

The very asymmetric design in Fig. 9.23(c) was proposed by Kasha (1974) and developed by luthiers R. Schneider, G. Eban, and others. It has a split asymmetric bridge (outlined by the dashed line) and closely spaced struts of varying length. A waist bar (WB) bridges the two long struts and the soundhole liner.

## 9.11. Electric Guitars

Although it is possible to attach a contact microphone or some other type of pickup to an acoustic guitar, the electric guitar has developed as a distinctly different instrument. Most electric guitars employ electromagnetic pickups, although piezoelectric pickups are also used.

<!-- page: book 227 / pdf 239 -->

Electric guitars may have either a solid wood body or a hollow body. Vibrations of the body are relatively unimportant, and since the strings transfer relatively little energy to the body, electric guitars are characterized by a long sustain time. The solid-body electric guitar is less susceptible to acoustic feedback (from loudspeaker to guitar) than an amplified acoustic guitar or a hollow-body electric guitar.

An electromagnetic pickup consists of a coil with a permanent magnet. The vibrating steel strings cause changes in the magnetic flux through the coil, thus inducing electrical signals in the coil. Most pickups provide a separate magnet pole piece for each string. The coil windings surround all six pole pieces, or else six individual coils are connected in a series. The pole pieces, which are adjustable in height, are usually set to be about 1.5 mm below the vibrating string.

Because of the low level of the string-induced signal, guitar pickups are especially susceptible to picking up stray 60-Hz hum from AC power lines. This led to the development to “humbucking” pickups, which combine the outputs of two coils wound in opposite directions so that stray pickup will be largely cancelled.

Most electric guitars have two or three pickups mounted at various positions along the strings that favor various harmonics, as shown in Fig. 9.24(b). The front pickup (nearest the fingerboard) provides the strongest fundamental, whereas the rear pickup (nearest the bridge) is more sensitive to higher harmonics. Switches or individual gain controls allow the guitarist to mix the signals from the pickups as desired.

Most piezoelectric pickups employ a ceramic material, such as lead zirconate titanate (PZT). Piezoelectric pickups may be in direct contact with the string (at the bridge saddle, for example) or they may be placed in contact with the bridge or soundboard of an acoustic guitar.

An important type of electric guitar is the bass guitar or electric bass, widely used in rock and jazz bands. The electric bass generally has four strings tuned in fourths $(E_1, A_1, D_2, G_2)$ and a longer fretboard (90 cm) than the normal electric guitar.

![Fig. 9.24](figures/fig-9-24.png)

**Fig. 9.24.** (a) Electromagnetic pickup for a guitar. (b) Arrangement of multiple pickups to sample various modes of vibration of the string.

<!-- page: book 228 / pdf 240 -->

![Fig. 9.25](figures/fig-9-25.png)

**Fig. 9.25.** Fret placement. According to the rule of eighteen, each fret is placed $1/18$ of the remaining distance $d$ to the bridge saddle, or $x = d/18$. (Greater accuracy is obtained by using 17.817 rather than 18.)

## 9.12. Frets and Compensation

Spacing the frets on the fretboard presents some interesting design problems. Semitone intervals on the scale of equal temperament correspond to frequency ratios of 1.05946. This is very near the ratio 18:17, which has led to the well-known rule of eighteen. This rule states that each fret should be placed $\frac{1}{18}$ of the remaining distance to the bridge, as shown in Fig. 9.25. Obviously, the fret spacing $x$ decreases as one moves down the fingerboard.

Since the ratio $\frac{18}{17}$ equals 1.05882 rather than 1.05946 (an error of about 0.0690), each semitone interval will be slightly flat if the rule of eighteen is used to locate the frets. By the time the twelfth fret is reached, the octave will be 12 cents ($\frac{12}{100}$ semitone) flat, which is noticeable to the ear. Thus, for best tuning, the more exact figure 17.817 should be used in place of 18; in other words, each fret should be placed 0.05613 of the remaining distance to the bridge.

Another problem in guitar design is the fact that pressing down a string against a fret increases the tension slightly. This effect is much greater in steel strings than nylon, since a much greater force is required to produce the same elongation. Fretted notes will tend to be sharp compared to open ones. The greater the clearance between strings and frets, the greater this sharpening effect will be.

To compensate for this change in tension in fingering fretted notes, the actual distance from the nut to the saddle is made slightly greater than the scale length used to determine the fret spacings. This small extra length is called the string compensation, and it usually ranges from 1 to 5 mm on acoustic guitars but may be greater on an electric bass. Bass strings require more compensation than treble strings, and steel strings require considerably more than nylon strings. A guitar with a high action (larger clearance between strings and frets) requires more compensation than one with a lower action. Some electric guitars have bridges that allow easy adjustment of compensation for each individual string.

## 9.13. Lutes

The lute, which probably originated in the Near East, became the most popular instrument throughout much of Europe in the sixteenth and seventeenth centuries. (The name lute appears to have come from the Arabic phrase “al-oud,” which means “made of wood.”) Many different designs and varia- <!-- page: book 229 / pdf 241 --> tions on the basic design have existed through the ages. The long lute, having a neck longer than the body, dates back to at least 2000 B.C. and has modern descendants in several different countries (e.g., the tar of Turkey and Iran, the sitar and vina of India, the bouzouki of Greece, the tambura of India and Yugoslavia, and the ruan of China). The short lute, which dates from about 800 B.C., is the ancestor of the European lute as well as many other plucked string instruments around the world.

Instruments of the sixteenth century generally had 11 strings in 6 courses (all but the uppermost consisting of 2 unison strings), which might be tuned to $A_2$ , $D_3$ , $G_3$ , $B_3$ , $E_4$ , and $A_4$ , although the tuning was often changed to fit the music being played. Sometimes the lower 3 courses were tuned in octaves. In the seventeenth century, an increasing number of bass courses were added; these usually ran alongside the fingerboard, so that they were unalterable in pitch during playing. Lundberg (1988) describes a family of Italian sixteenth/seventeenth century lutes as follows:

Small octave: four courses, string length $30~\mathrm{cm}$;

Descant: seven courses, string length 44 cm;

Alto: seven courses, string length 58 cm;

Tenor: seven courses, string length 67 cm;

Bass: seven courses, string length 78 cm;

Octave bass: seven courses, string length 94 cm.

The pear-shaped body of the lute is fabricated by gluing together a number (from 9 up to as many as 37) of thin wooden ribs. The table or soundboard is usually fabricated from spruce, 2.5 to 3 mm thick, although other woods, such as cedar and cypress, have also been used. The table is braced by transverse bars (typically seven) above, below, and at the soundhole (see Jahnel, 1981). A sixteenth century lute is shown in Fig. 9.26.

Only a few studies on the acoustical behavior of lutes have been reported. Firth (1977) measured the input admittance (driving point mobility) at the treble end of the bridge and the radiated sound level 1 m away, which are shown in Fig. 9.27.

Firth associates the peak at 132 Hz with the “Helmholtz air mode” and the peaks at 304, 395, and 602 Hz with resonances in the top plate. Figure 9.28 illustrates 5 such resonances and also shows how the positions of the nodal

![Fig. 9.26](figures/fig-9-26.png)

**Fig. 9.26.** A sixteenth-century lute.

<!-- page: book 230 / pdf 242 -->

![Fig. 9.27](figures/fig-9-27.png)

**Fig. 9.27.** (a) Mechanical input impedance (mobility at the treble end of a lute bridge and (b) sound pressure level $1\mathrm{m}$ from top plate (belly) (Firth, 1977). (a)

![Fig. 9.28](figures/fig-9-28.png)

**Fig. 9.28.** (a) Barring pattern and nodal patterns in the top plate of a lute at five resonances and (b) locations of nodes compared to the bridge and the bars (Firth, 1977).

lines are related to the locations of the bars. The modes at 515 and 652 Hz are not excited to any extent by a force applied to the bridge because they have nodes very close to the bridge.

## 9.14. Other Plucked String Instruments

A sampling of plucked string instruments is shown in Fig. 9.29. The ud from Iraq has a common ancestry with the European lute. The mandolin is a descendant of the mandola, a small lute of the seventeenth century. Citterns were popular in Europe during the sixteenth and seventeenth centuries.

<!-- page: book 231 / pdf 243 -->

![Fig. 9.29](figures/fig-9-29.png)

**Fig. 9.29.** Plucked string instruments: (a) ud (Iraq), (b) p'i–p'a (China), (c) mandolin (Italy), (d) gekkin (Japan), (e) cittern (seventeenth-century Europe), (f) balalaika (Russia), (g) sitar (North India), (h) vina (South India), and (i) tampura (India).

The Chinese p'i-p'a has four strings tuned to $A_2$ , $D_3$ , $E_3$ , and $A_3$ . The top plate of wu-t'ung wood carries the frets, and the back is carved from a solid piece of red sandalwood or maple. The bamboo bridge lies near the end of the top plate [see Fig. 9.27(b)]. Major resonances in the top plate occur about 450, 550, and 650 Hz (Feng, 1984).

The sitar is the principal string instrument of North India. The main strings <!-- page: book 232 / pdf 244 --> are tuned in fourths, fifths, and octaves to approximately $F_3^{\#}$ , $C_2^{\#}$ , $G_2^{\#}$ , $G_3^{\#}$ , $C_3^{\#}$ , $C_4^{\#}$ , and $C_5^{\#}$ . There are also 11 sympathetic strings tuned to the notes of the raga. The measured and calculated inharmonicities are small (Benade and Messenger, 1982). The high, curved frets allow the player to perform with vibrato and glissando, and the curved bridge leads to both amplitude and frequency modulation due to rolling and sliding of the string.

The tambura (or tampura) of India is a four-string instrument used to accompany singing and other string instruments (such as the sitar). The strings of the ladies' tambura are tuned to nominal frequencies of 180, 240, 240, and 120 Hz; those of the larger gents' tambura are tuned at 120, 160, 160, and 80 Hz (Sengupta et al., 1985). The tumba, a resonator made from a dried gourd, is attached to the hollow wooden neck.

A string of cotton, called the jwari or jurali (life giver), is carefully placed between the string and the bridge so that the strings buzz against the bridge. If the instrument is played without the thread, the curved bridge creates a nonlinear modulation effect by periodically changing the effective string length (Houtsma and Burns, 1982).

## References

- Allen, J.B. (1976). On the aging of steel guitar strings. Catgut Acoust. Soc. Newsletter, No. 26, 27–29.

- Arnold, E.B., and Weinreich, G. (1982). Acoustical spectroscopy of violins. J. Acoust. Soc. Am. 72, 1739–1746.

- Benade, A.H. and Messenger, W.G. (1982). Sitar spectrum properties. J. Acoust. Soc. Am. 71, S83 (abstract).

- Beranek, L.L. (1954). “Acoustics,” Reprinted by Acoust. Soc. Am., Woodbury, New York, 1986. Section 3.4. McGraw-Hill, New York.

- Boullosa, R.R. (1981). The use of transient excitation for guitar frequency response testing. Catgut Acoust. Soc. Newsletter, No. 36, 17.

- Caldersmith, G. (1978). Guitar as a reflex enclosure. J. Acoust. Soc. Am. 63, 1566–1575.

- Caldersmith, G.W., and Jansson, E.V. (1980). Frequency response and played tones of guitars. Quarterly Report STL-QPSR 4/1980, Department of Speech Technology and Music Acoustics, Royal Institute of Technology (KTH), Stockholm.

- Christensen, O. (1982). Qualitative models for low frequency guitar function. J. Guitar Acoustics, No. 6, 10–25.

- Christensen, O., and Vistisen, R.B. (1980). Simple model for low-frequency guitar function. J. Acoust. Soc. Am. 68, 758–766.

- Feng S.-Y. (1984). Some acoustical measurements on the Chinese musical instrument P'i-P'a. J. Acoust. Soc. Am. 75, 599–602.

- Firth, I. (1977). Some measurements on the lute. Catgut Acoust. Soc. Newsletter, No. 27, 12.

- Fletcher, N.H. (1976a). Plucked strings—a review. Catgut Acoust. Soc. Newsletter, No. 26, 13–17.

- Fletcher, N.H. (1976b). “Physics and Music.” Heinemann Educational Australia, Richmond, Victoria.

<!-- page: book 233 / pdf 245 -->

- Hanson. R. (1985). Comparison of new and “dead” nylon strings. J. Acoust. Soc. Am. 78, S34 (abstract).

- Houtsma, A.J.M. (1975). Fret positions and string parameters for fretted string instruments. J. Acoust. Soc. Am. 58, S131 (abstract).

- Houtsma, A.J.M., Boland, R.P., and Adler, N. (1975). A force transformation model for the bridge of acoustic lute-type instruments. J. Acoust. Soc. Am. 58, S131 (abstract).

- Houtsma, A.J.M., and Burns, E.M. (1982). Temporal and spectral characteristics of tambura tones. J. Acoust. Soc. Am. 71, S83.

- Jahnel, F. (1981). “Manual of Guitar Technology.” Verlag Das Musikinstrument, Frankfurt am Main.

- Jansson, E.V. (1971). A study of acoustical and hologram interferometric measurements on the top plate vibrations of a guitar. Acustica 25, 95–100.

- Jansson, E.V. (1982). Fundamentals of the guitar tone. J. Guitar Acoustics, No. 6, 26–41.

- Jansson, E.V. (1983). Acoustics for the guitar player. In “Function, Construction, and Quality of the Guitar” (E.V. Jansson ed.). Royal Swedish Academy of Music, Stockholm.

- Kasha, M. (1974). Physics and the perfect sound. In “Brittanica Yearbook of Science and the Future.” Encyclopedia Britannica, Chicago.

- Legge, K.A., and Fletcher, N.H. (1984). Nonlinear generation of missing modes on a vibrating string. J. Acoust. Soc. Am. 76, 5–12.

- Lundberg, R. (1987). Historical lute construction: The Erlangen lectures. Am. Lutherie 12, 32–47.

- Meyer, J. (1974). Die abstimmung der grundresonanzen von guitarren. Das Musikinstrument 23, 179–86; English translation in J. Guitar Acoustics, No. 5, 19 (1982).

- Meyer, J. (1983a). Quality aspects of the guitar tone. In “Function, Construction, and Quality of the Guitar” (E.V. Jansson, ed.). Royal Swedish Academy of Music, Stockholm.

- Meyer, J. (1983b). The function of the guitar body and its dependence upon constructional details (E.V. Jansson, ed.). Royal Swedish Academy of Music, Stockholm.

- Popp. J., and Rossing, T.D. (1986). Sound radiation from classical and folk guitars. International Symposium on Musical Acoustics, West Hartford, Connecticut, July 20–23.

- Richardson, B.E., and Roberts, G.W. (1985). The adjustment of mode frequencies in guitars: A study by means of holographic interferometry and finite element analysis. Proc. SMAC 83. Royal Swedish Academy of Music, Stockholm.

- Ross, R.E., and Rossing, T.D. (1979). Plate vibrations and resonances of classical and folk guitars. J. Acoust. Soc. Am. 65, 72; also Ross, R.E. (1979), “The acoustics of the guitar: An analysis of the effect of bracing stiffness on resonance placement,” unpublished M.S. thesis, Northern Illinois University.

- Rossing, T.D. (1981). Physics of guitars: An introduction. J. Guitar Acoustics, No. 4, 45–67.

- Rossing, T.D. (1982a). “The Science of Sound.” Addison-Wesley, Reading, Massachusetts. Chap. 10.

- Rossing, T.D. (1982b). Plate vibrations and applications to guitars. J. Guitar Acoustics, No. 6, 65–73.

- Rossing, T.D. (1983/1984). An introduction to guitar acoustics. Guild of American Luthiers Quarterly 11 (4), 12–18 and 12 (1), 20–29.

<!-- page: book 234 / pdf 246 -->

- Rossing, T.D., Popp, J., and Polstein, D. (1985). Acoustical response of guitars. Proc. SMAC 83. Royal Swedish Academy of Music, Stockholm.

- Sengupta, R., Bannerjee, B.M., Sengupta, S., and Nag, D. (1985). Tonal qualities of the Indian tampura. Proc. SMAC 83. Royal Swedish Academy of Music, Stockholm.

- Stetson, K.A. (1981). On modal coupling in string instrument bodies. J. Guitar Acoustics, No. 3, 23–31.

- Strong, W.Y., Beyer, T.B., Bowen, D.J., Williams, E.G., and Maynard, J.D. (1982). Studying a guitar's radiation properties with nearfield holography. J. Guitar Acoustics, No. 6, 50–59.

- Taylor, J. (1978). “Tone Production on the Classical Guitar.” Musical New Services, Ltd., London.

- Turnbull, H. (1974) “The Guitar from the Renaissance to the Present Day.” Batsford, London.
