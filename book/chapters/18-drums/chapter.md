---
chapter: 18
title: "Drums"
part: 5
book_pages: 497-532
pdf_pages: 506-541
stage: 2-transcribed
source_sha256: b784c3251102bead11f39a30a506441eb8833bd00c4e4b3628c22d60d9833675
generated_by: uv run harmonics-ingest assemble (edit pages/*.md, not this file)
---

<!-- page: book 497 / pdf 506 -->

# Chapter 18. Drums

Drums are practically as old as the human race. With the exception of the human voice, they are our oldest musical instruments. The earliest drums were probably chunks of wood or stone placed over holes in the earth. Then it was discovered that more sound could be obtained from hollow tree trunks, the ancestors of our contemporary log drums.

No one knows where the first membrane drum was made, but some ancient drums are at least 5000 years old. Skins of animals or fish were stretched across hollow tree trunks, and the drums were probably struck with the bare hands. Later progress in skin drums led to bowls or shells with special shapes and various means for applying tension to the drum heads. Drums acquired religious as well as musical importance, and drum making became an important ritual in several cultures. A detailed history of drums is given by Blades (1970).

Modern drums can be divided into two groups: those that convey a strong sense of pitch, and those that do not. In the former group are the kettledrums, tabla, boobams; in the latter group are the bass drum, snare drum, tenor drum, tom-toms, bongos, congas, and countless other drums, mainly of African and Oriental origin.

As vibrating systems, drums can be divided into three categories: those consisting of a single membrane coupled to an enclosed air cavity (e.g., kettledrums); those consisting of a single membrane open to the air on both sides (e.g., tom-toms, congas); and those consisting of two membranes coupled by an enclosed air cavity (e.g., bass drums, snare drums).

Other ways of categorizing drums are according to their ethnic origin (e.g., Oriental, African, Latin American) or according to the types of musical performance with which they are associated (e.g., symphonic, military, jazz, ethnic dance, and marching bands).

Steel drums and wooden slot drums, whose vibrating members are more platelike than membranelike, will be discussed in Chapter 19.

<!-- page: book 498 / pdf 507 -->

## 18.1. Kettledrums

Kettledrums, or timpani, are usually considered to be the most important drums in modern orchestras. While ancient in origin, their preeminence in orchestras dates from the invention of screw tensioning devices in the seventeenth century. The timpanist in a symphony orchestra plays on three to five timpani of various sizes, each tunable over a range of about a musical fifth. Berlioz's "Grande Messe des Morts" calls for 16 timpani to be played by 10 players. During the last century, various mechanisms were developed for changing the tension to tune the drumheads rapidly. Most modern timpani have a pedal-operated tensioning mechanism in addition to six or eight tensioning screws around the rim of the kettle. The pedal typically allows the player to vary the tension over a range of at least 3:1, which corresponds to a tuning range in excess of a musical sixth.

At one time most timpani heads were calfskin, but this material has gradually given way to Mylar (polyethylene terephthalate). Calfskin heads require a great deal of hand labor to prepare and great skill to tune properly. Some orchestral timpanists prefer them for concert work under the conditions of controlled humidity, but use Mylar when touring. Mylar is insensitive to humidity and is easier to tune because of its homogeneity. A thickness of 0.19 mm (0.0075 in.) is considered standard for Mylar timpani heads. Timpani kettles are roughly hemispherical; copper is the preferred material, although fiberglass and other materials are frequently used.

Although the modes of vibration of an ideal membrane are not harmonic, a carefully tuned kettledrum is known to sound a strong principal note plus two or more harmonic overtones. Lord Rayleigh (1894) recognized the principal note as coming from the (11) mode (see Section 3.3) and identified overtones about a perfect fifth $(f / f_1 = 1.50)$, a major seventh (1.88), and an octave (2.00) above the principal tone. He identified these overtones as originating from the (21), (31), and (12) modes, respectively, which in an ideal membrane should have frequencies of 1.34, 1.66, and 1.83 times the (11) mode. Rayleigh's results are quite remarkable, considering the equipment available to him. More recent measurements (Benade, 1976; Rossing and Kvistad, 1976) have indicated that the (11), (21), and (31) modes in a timpani have frequencies nearly in the ratios $1:1.5:2$. The (41) and (51) modes typically have ratios of 2.44 and 2.90 times the fundamental (11) mode, and these are within about half a semitone of the ratios 2.5 and 3. Thus, the family of modes having one to five nodal diameters radiate prominent partial tones having frequency ratios nearly $2:3:4:5:6$, which give the timpani a strong sense of pitch.

How are the inharmonic modes of an ideal circular membrane (see Section 3.3) shifted in frequency so that a series of prominent harmonic partials appears in the sound of a carefully tuned kettledrum? Four effects appear to contribute (see Section 3.4):

<!-- page: book 499 / pdf 508 -->

(1) the membrane vibrates in a sea of air, and the mass of this air sloshing back and forth lowers the frequencies of the principal modes of vibration;

(2) the air enclosed by the kettle has resonances of its own that will interact with the modes of the membrane that have similar shapes;

(3) the bending stiffness of the membrane, like the stiffness of piano strings, raises the frequencies of the higher overtones; and

(4) drumheads have a rather large stiffness to shear, so they resist the type of distortion needed to deflect a membrane without wrinkling it (or to wrap it around a bowling ball).

Our studies have shown that air loading, which lowers the modes of low frequency, is mainly responsible for establishing the harmonic relationship of kettledrum modes; the other effects only fine tune the frequencies but may have considerable effect on the rate of decay of the sound (Rossing, 1982a). The stiffness of the air enclosed in the kettle raises the frequencies of the axial-symmetric modes, especially the (01) mode (Morse, 1948).

## 18.2. Bending Stiffness

In Section 3.12, the effect of bending stiffness was estimated by adding a platelike term to the membrane equation. For a typical timpani drum head, modal frequencies were found to be raised by about 0.5%.

A more detailed analysis considers the radial part of the modal function:

$$
U_m (r) = A J_m \left(k_1 r\right) + B J_m \left(k_2 r\right),
\tag{18.1}
$$

where $J_m$ is the cylindrical Bessel function of order $m$. The vanishing of the membrane displacement at $r = a$ gives

$$
U_m (a) = A J_m (k_1 a) + B J_m (k_2 a) = 0.
\tag{18.2}
$$

The assumption of a “hinged” boundary condition at $r = a$ is reasonable and implies that

$$
U_m^{\prime \prime} (a) = A k_1^2 J_m^{\prime \prime} (k_1 a) + B k_2^2 J_m^{\prime \prime} (k_2 a) = 0,
\tag{18.3}
$$

with

$$
J_m^{\prime \prime} (\xi) = \frac{d^2}{d \xi^2} J_m (\xi).
\tag{18.4}
$$

For nontrivial solutions of Eqs. (18.3) and (18.4) for $A$ and $B$, we must have

$$
\begin{array}{l} \frac{J_m (k_2 a)}{k_2^2 J_m^{\prime \prime} (k_2 a)} = \frac{J_m (k_1 a)}{k_1^2 J_m^{\prime \prime} (k_1 a)} \\ \qquad = \frac{- a^2 J_m (k_1 a)}{k_1 a J_m^{\prime} (k_1 a) + (k_1^2 a^2 - m^2) J_m (k_1 a)}, \end{array}
\tag{18.5}
$$

where the last equality follows from the Bessel differential equation.

<!-- page: book 500 / pdf 509 -->

Since $k_2a\gg 1$ , we may use asymptotic behavior,

$$
J_m (i k_2 a) \simeq \text{constant} \frac{e^{k_2 a}}{\sqrt{k_2 a}},
\tag{18.6}
$$

so that in Eq. (18.5), we have (using terms from Section 3.12)

$$
\frac{J_m (k_2 a)}{k_2^2 J_m^{\prime \prime} (k_2 a)} \simeq \frac{1}{k_2^2} \simeq \frac{S^4}{c^2}.
\tag{18.7}
$$

In the absence of stiffness effects, the membrane modal wave numbers $k_{mn}^0$ are determined by the equation

$$
J_m (k_{m n}^0 a) = 0.
\tag{18.8}
$$

The shifts in modal wave numbers may be estimated by writing

$$
k_1 = k_{m n}^0 + \Delta k_{m n}
\tag{18.9}
$$

and using the approximation

$$
J_m (k_1 a) \simeq J_m^{\prime} (k_{m n}^0 a) (a \Delta k_{m n})
\tag{18.10}
$$

in Eq. (18.5). Using the values for $S$, $a$, and $c$ in Section 3.12, we find

$$
\frac{\Delta k_{m n}}{k_{m n}^0} \simeq - \frac{S^4}{c^2 a^2} = - 8.1 \times 10^{- 6}.
\tag{18.11}
$$

Finally, we evaluate

$$
\frac{\Delta \omega_{m n}}{\omega_{m n}^0} = \frac{\Delta \omega_{m n}}{k_{m n}^0 c}
\tag{18.12}
$$

using

$$
\begin{array}{c} \omega_{m n} = \sqrt{c^2 k_1^2 + k_1^4 S^4} = \sqrt{c^2 (k_{m n}^0)^2 + (k_{m n}^0)^4 S^4} \\ \qquad + \left(\frac{d \omega}{d k_1}\right)_{k_1} \Delta k_{m n} + \dots \end{array}
\tag{18.13}
$$

to find

$$
\frac{\Delta \omega_{m n}}{\omega_{m n}^0} \simeq \left(1 + 2 \frac{S^4}{c^4} \left(\omega_{m n}^0\right)^2\right) \left(- \frac{S^4}{c^2 a^2}\right) \simeq 6.2 \times 10^{- 4} - 8.1 \times 10^{- 6}
\tag{18.14}
$$

for $\omega_{mn}^0 / 2\pi = 600\mathrm{Hz}$.

This more detailed analysis of bending stiffness effects thus gives essentially the same result as the analysis in Section 3.12. These effects are indeed negligible for modes of musical interest.

## 18.3. Piston Approximation for Air Loading

In order to estimate the effects of air loading, we consider the effective air mass loading for a piston in an infinite baffle. It is given by (Kinsler and Frey, 1962):

$$
m = \frac{\rho_0 c_a \pi a^2 X_1}{\omega},
\tag{18.15}
$$

<!-- page: book 501 / pdf 510 -->

![Fig. 18.1](figures/fig-18-01.png)

**Fig. 18.1.** The effective surface density of the air load for a circular piston in a very large baffle. The dashed curve gives the surface density of a timpani head for a comparison.

where $X_1$ is the piston reactance function, $\rho_0$ is the density of air, and $c_a$ is the velocity of sound. For frequencies $f < c_a / 4\pi a$, $X_1 \simeq(16/3)(fa/c_a)$, so that $m = (8/3)\rho_0a^3$. This is equivalent to the air in a disc with the radius of the piston and a thickness $8a / 3\pi$. At higher frequency, the air load decreases as $1/f^2$, becoming negligible compared with the membrane mass above $500\mathrm{Hz}$ or so. The surface density of the air load for a piston in a baffle is given in Fig. 18.1.

![Fig. 18.2](figures/fig-18-02.png)

**Fig. 18.2.** Wave velocity as a function of frequency for a timpani membrane at two different tensions without a kettle. The dashed curves are the wave velocities in unloaded membranes $(c = (T / \sigma)^{1/2})$, while the solid curves include air loading estimated from the equivalent piston model (Mills, 1980).

<!-- page: book 502 / pdf 511 -->

The effective air loading on a rigid baffled piston the size and mass of a typical kettledrum would shift the frequencies of the lowest modes by as much as 40% at low tension, somewhat less at high tension.

The velocities of transverse waves in a 0.19-mm (0.0075-in.)-thick Mylar timpani membrane are shown in Fig. 18.2. The observed wave velocities are determined from the frequencies of the principal vibrational modes, and the wave velocities have been calculated using the mass of the membrane alone and by adding the air mass predicted by the piston model (as shown in Fig. 18.1).

The equivalent piston model gives us a ball-park estimate for the effect of air loading, but it appears to overestimate the effect below about 350 Hz [except for the fundamental (01) mode] and to underestimate it above 350 Hz, as seen from Fig. 18.2. Thus we look for a more exact method of calculating air loading.

## 18.4. Green Function Method for Calculating Air Loading

A more accurate determination of the effects of air loading can be made by applying the Green function technique. The timpani can be modeled as a rigid cylindrical kettle enclosure of length L and radius a, capped by a membrane and with a rigid bottom except for a small circular vent hole at the bottom (Christian et al., 1984).

The incremental pressure $p$ of the air satisfies the wave equation

$$
\overline{{\left(\nabla^2 \frac{1}{c_a^2} - \frac{\partial^2}{\partial t^2}\right) p = 0}},
\tag{18.16}
$$

where $c_a$ is the speed of sound in air. For a given normal mode of the timpani, the pressure may be written as $p = p(\mathbf{r})e^{-i\omega t}$ with

$$
\left(\nabla^2 + \frac{\omega^2}{c_a^2}\right) p (\mathbf{r}) = 0.
\tag{18.17}
$$

In order to take into account the effect of inside-air loading on the membrane, it is convenient to use the Neumann–Green function, $G_{\mathrm{in}}(\mathbf{r}|\mathbf{r}')$ . For points inside the kettle enclosure, $G_{\mathrm{in}}(\mathbf{r}|\mathbf{r}') \left[ = G_{\mathrm{in}}(\rho, \phi, z|\rho', \phi', z') \right]$ satisfies the equations

$$
\left| \begin{array}{l} \left(\nabla^2 + \frac{\omega^2}{c_a^2}\right) G_{\mathrm{in}} (\mathbf{r} | \mathbf{r}^{\prime}) \\ = \left[ \frac{1}{\rho} \frac{\partial}{\partial \rho} \left(\rho \frac{\partial}{\partial \rho}\right) + \frac{1}{\rho^2} \frac{\partial^2}{\partial \phi^2} + \frac{\partial^2}{\partial z^2} + \frac{\omega^2}{c_a^2} \right] G_{\mathrm{in}} (\rho , \phi , z | \rho^{\prime}, \phi^{\prime}, z^{\prime}) \\ = - 4 \pi \delta(\mathbf{r} - \mathbf{r}^{\prime}) = - 4 \pi \frac{\delta(\rho - \rho^{\prime})}{\rho} \delta(\phi - \phi^{\prime}) \delta(z - z^{\prime}); \end{array} \right.
\tag{18.18}
$$

<!-- page: book 503 / pdf 512 -->

$$
G_{\mathrm{in}} (\mathbf{r} | \mathbf{r}^{\prime}) = G_{\mathrm{in}} (\mathbf{r}^{\prime} | \mathbf{r});
\tag{18.19}
$$

and

$$
\frac{\partial G_{\mathrm{in}}}{\partial \rho^{\prime}} (\mathbf{r} | \mathbf{r}^{\prime}) \Bigg |_{\rho^{\prime} = a} = \frac{\partial G_{\mathrm{in}}}{\partial z^{\prime}} (\mathbf{r} | \mathbf{r}^{\prime}) \Bigg |_{z^{\prime} = 0, L} = 0.
\tag{18.20}
$$

Neglecting sound reflections from the walls of the room and assuming an infinite and rigid plane baffle, expressions can be developed for the pressure inside and outside the membrane.

The pressure at points r inside the kettle enclosure can be written

$$
\begin{array}{c} p (\mathbf{r}) = \frac{1}{4 \pi} \int_0^a \rho^{\prime} d \rho^{\prime} \int_0^{2 \pi} d \phi^{\prime} G_{\mathrm{in}} (\rho , \phi , z | \rho^{\prime}, \phi^{\prime}, L) \frac{\partial p}{\partial z^{\prime}} (\rho^{\prime}, \phi^{\prime}, L_{-}) \\ - \frac{1}{4 \pi} \int_0^{a_{\mathrm{v}}} \rho^{\prime} d \rho^{\prime} \int^{2 \pi} d \phi^{\prime} G_{\mathrm{in}} (\rho , \phi , z | \rho^{\prime}, \phi^{\prime}, 0) \frac{\partial p}{\partial z^{\prime}} (\rho^{\prime}, \phi^{\prime}, 0), \end{array}
\tag{18.21}
$$

where $p(\rho', \phi', L_-)$ is the pressure on the kettle side of the membrane, and the Green's function inside the kettle is given by

$$
\begin{array}{l} G_{\mathrm{in}} (\rho , \phi , z | \rho^{\prime}, \phi^{\prime}, z^{\prime}) = - 4 \pi \sum_{m = - \infty}^{\infty} \frac{e^{i m (\phi - \phi^{\prime})}}{2 \pi} \\ \qquad \times \sum_{n = 1}^{\infty} \frac{J_m [ y_{m n} (\rho / a) ] J_m [ y_{m n} (\rho^{\prime} / a) ]}{a^2 (1 - m^2 / y_{m n}^2) J_m^2 (y_{m n})} \\ \qquad \times \frac{\cos(\gamma_{m n} z_{<}) \cos[ \gamma_{m n} (L - z_{>}) ]}{\gamma_{m n} \sin(\gamma_{m n} L)}. \end{array}
\tag{18.22}
$$

Similarly, the pressure outside can be written

$$
p (\rho , \phi , L_{+}) = - \frac{1}{4 \pi} \int_0^a \rho^{\prime} d \rho^{\prime} \int_0^{2 \pi} d \phi^{\prime} G_{\mathrm{out}} (\rho , \phi , L_{+} | \rho^{\prime}, \phi^{\prime}, L) \frac{\partial p}{\partial z^{\prime}} \left(\rho^{\prime}, \phi^{\prime}, 0\right),
\tag{18.23}
$$

where the Green function above the membrane is given by

$$
\begin{array}{l} G_{\mathrm{out}} (\mathbf{r} | \mathbf{r}^{\prime}) = \frac{e^{i (\omega / c_a) \sqrt{(x - x^{\prime})^2 + (y - y^{\prime})^2 + (z - z^{\prime})^2}}}{\sqrt{(x - x^{\prime})^2 + (y - y^{\prime})^2 + (z - z^{\prime})^2}} \\ \qquad + \frac{e^{i (\omega / c_a) \sqrt{(x - x^{\prime})^2 + (y - y^{\prime})^2 + (z + z^{\prime} - 2 L)^2}}}{\sqrt{(x - x^{\prime})^2 + (y - y^{\prime})^2 + (z + z^{\prime} - 2 L)^2}} \end{array} .
\tag{18.24}
$$

These results can be used with the membrane equation of motion to calculate the modes of vibration of the air-loaded membrane. A similar calculation can be made to determine the modes of a timpani membrane without a kettle and without a baffle (Christian et al., 1984).

The modal frequencies calculated for a membrane with and without a kettle are given in Table 18.1. Also given are the frequencies of an ideal membrane at the same tension. Note the downward shift in frequency of all the modes, especially those of low frequency.

<!-- page: book 504 / pdf 513 -->

**Table 18.1.** Calculated timpani modal frequencies (with and without kettle) for tension $T = 3990 \, \mathrm{N/m}$. For comparison, ideal membrane frequencies for the same tension are listed.

<table><tr><td rowspan="2">Mode mn</td><td rowspan="2">Ideal $f_{mn}$ (Hz)</td><td rowspan="2">Ideal $f_{mn}/f_{11}$</td><td colspan="2">With kettle</td><td colspan="2">Without kettle</td></tr><tr><td>$f_{mn}$ (Hz)</td><td>$f_{mn}/f_{11}$</td><td>$f_{mn}$ (Hz)</td><td>$f_{mn}/f_{11}$</td></tr><tr><td>01</td><td>143</td><td>0.63</td><td>131</td><td>0.87</td><td>89</td><td>0.54</td></tr><tr><td>11</td><td>228</td><td>1.00</td><td>150</td><td>1.00</td><td>165</td><td>1.00</td></tr><tr><td>21</td><td>306</td><td>1.34</td><td>227</td><td>1.51</td><td>237</td><td>1.44</td></tr><tr><td>02</td><td>328</td><td>1.44</td><td>253</td><td>1.68</td><td>257</td><td>1.55</td></tr><tr><td>31</td><td>380</td><td>1.66</td><td>299</td><td>1.99</td><td>308</td><td>1.92</td></tr><tr><td>12</td><td>417</td><td>1.83</td><td>352</td><td>2.34</td><td>343</td><td>2.08</td></tr><tr><td>41</td><td>452</td><td>1.98</td><td>370</td><td>2.46</td><td>377</td><td>2.28</td></tr><tr><td>22</td><td>501</td><td>2.20</td><td>411</td><td>2.74</td><td>424</td><td>2.57</td></tr><tr><td>51</td><td>522</td><td>2.29</td><td>434</td><td>2.93</td><td>445</td><td>2.69</td></tr><tr><td>32</td><td>581</td><td>2.55</td><td>492</td><td>3.28</td><td>501</td><td>3.04</td></tr><tr><td>61</td><td>591</td><td>2.61</td><td>507</td><td>3.38</td><td>512</td><td>3.10</td></tr><tr><td>13</td><td>605</td><td>2.66</td><td>507</td><td>3.38</td><td>525</td><td>3.18</td></tr><tr><td>42</td><td>658</td><td>2.89</td><td>570</td><td>3.80</td><td>578</td><td>3.50</td></tr></table>

## 18.5. Comparison of Calculated and Measured Modes for a Timpani Membrane

The modal frequencies calculated with the Green function technique agree very well with those measured in a timpani membrane both with and without the kettle, as shown in Table 18.2. Note that the tension is different in the two cases, although the frequency of the fundamental (11) mode is essentially the same.

Note that the (11), (21), (31), and (41) modes, which had frequencies in the inharmonic ratios of 1.00 : 1.34 : 1.66 : 1.98 in the ideal membrane, are shifted into the nearly harmonic ratios 1.00 : 1.50 : 1.97 : 2.44 in the case of the membrane with the kettle and to a tolerable 1.00 : 1.47 : 1.91 : 2.36 ratio without a kettle. Even without the kettle, an air-loaded timpani membrane conveys a fairly definite sense of pitch.

The interaction of the air enclosed by the kettle with the various modes of the membrane is not unlike that encountered in the guitar in Chapter 9. Each membrane mode may be thought of as driving kettle modes having the same symmetry in the plane of the membrane. If the membrane and kettle mode frequencies are close together, the interaction will be strong.

The normal modes of a 26-in.-diameter Ludwig kettle are shown in Fig. 18.3. These modes were observed by covering the kettle with a rigid cover having small holes through which a driving tube and probe microphone could be inserted. In every case, the kettle modes are higher in frequency than the membrane modes (see Table 18.1) to which they couple (Rossing et al., 1982).

<!-- page: book 505 / pdf 514 -->

**Table 18.2.** Calculated and experimental timpani modal frequencies (with and without the kettle).a $^a$ From Christian et al., 1984.

<table><tr><td rowspan="2">Mode mn</td><td colspan="4">With kettle (T = 5360 N/m)</td><td colspan="4">Without kettle (T = 4415 N/m)</td></tr><tr><td>Calculated $f_{mn}$ (Hz)</td><td>Experimental $f_{mn}$ (Hz)</td><td>Calculated $f_{mn}/f_{11}$</td><td>Experimental $f_{mn}/f_{11}$</td><td>Calculated $f_{mn}$ (Hz)</td><td>Experimental $f_{mn}$ (Hz)</td><td>Calculated $f_{mn}/f_{11}$</td><td>Experimental $f_{mn}/f_{11}$</td></tr><tr><td>01</td><td>138</td><td>140</td><td>0.80</td><td>0.81</td><td>93</td><td>92</td><td>0.54</td><td>0.54</td></tr><tr><td>11</td><td>172</td><td>172</td><td>1.00</td><td>1.00</td><td>173</td><td>173</td><td>1.00</td><td>1.00</td></tr><tr><td>21</td><td>261</td><td>258</td><td>1.52</td><td>1.50</td><td>249</td><td>253</td><td>1.44</td><td>1.47</td></tr><tr><td>02</td><td>291</td><td>284</td><td>1.69</td><td>1.65</td><td>270</td><td>266</td><td>1.56</td><td>1.54</td></tr><tr><td>31</td><td>344</td><td>340</td><td>2.00</td><td>1.97</td><td>322</td><td>330</td><td>1.86</td><td>1.91</td></tr><tr><td>12</td><td>390</td><td>344</td><td>2.27</td><td>2.00</td><td>367</td><td>365</td><td>2.08</td><td>2.12</td></tr><tr><td>41</td><td>427</td><td>420</td><td>2.48</td><td>2.44</td><td>394</td><td>408</td><td>2.28</td><td>2.36</td></tr><tr><td>22</td><td>471</td><td>493</td><td>2.74</td><td>2.86</td><td>445</td><td>443</td><td>2.57</td><td>2.63</td></tr><tr><td>03</td><td>511</td><td>467</td><td>2.97</td><td>2.71</td><td>458</td><td>459</td><td>2.65</td><td>2.66</td></tr><tr><td>51</td><td>506</td><td>501</td><td>2.94</td><td>2.91</td><td>467</td><td>485</td><td>2.70</td><td>2.81</td></tr></table>

<!-- page: book 506 / pdf 515 -->

**Table 18.3.** Experimental and calculated timpani modal frequencies for four different kettle volumes.a,b $^a$ From Christian et al., 1984.
 $^b$ The tensions in the four cases are slightly different. The theoretical tensions were adjusted in each case so as to give $f_{11}(\text{calc.}) = f_{11}(\text{expt.})$ .
 $^c$ $V_0 = 0.14 \, m^3$ .

<table><tr><td rowspan="2">Mode mn</td><td colspan="3">$V_0 = 0.14 \text{m}^{3\text{c}}$</td><td colspan="3">$0.75V_0^{\text{c}}$</td><td colspan="3">$0.5V_0^{\text{c}}$</td><td colspan="3">$0.25V_0^{\text{c}}$</td></tr><tr><td>Experimental $f_{mn}$ (Hz)</td><td>Experimental $f_{mn}/f_{11}$</td><td>Calculated $F_{mn}/f_{11}$</td><td>Experimental $f_{mn}$ (Hz)</td><td>Experimental $f_{mn}/f_{11}$</td><td>Calculated $F_{mn}/f_{11}$</td><td>Experimental $f_{mn}$ (Hz)</td><td>Experimental $f_{mn}/f_{11}$</td><td>Calculated $F_{mn}/f_{11}$</td><td>Experimental $f_{mn}$ (Hz)</td><td>Experimental $f_{mn}/f_{11}$</td><td>Calculated $F_{mn}/f_{11}$</td></tr><tr><td>01</td><td>141</td><td>0.83</td><td>0.80</td><td>160</td><td>0.94</td><td>0.92</td><td>182</td><td>1.12</td><td>1.07</td><td></td><td></td><td></td></tr><tr><td>11</td><td>170</td><td>1.00</td><td>1.00</td><td>171</td><td>1.00</td><td>1.00</td><td>165</td><td>1.00</td><td>1.00</td><td>148</td><td>1.00</td><td>1.00</td></tr><tr><td>21</td><td>255</td><td>1.50</td><td>1.52</td><td>260</td><td>1.52</td><td>1.54</td><td>259</td><td>1.57</td><td>1.56</td><td>248</td><td>1.67</td><td>1.65</td></tr><tr><td>02</td><td>281</td><td>1.65</td><td>1.68</td><td>295</td><td>1.73</td><td>1.75</td><td>301</td><td>1.82</td><td>1.82</td><td></td><td></td><td></td></tr><tr><td>31</td><td>337</td><td>1.98</td><td>2.00</td><td>345</td><td>2.02</td><td>2.03</td><td>346</td><td>2.10</td><td>2.08</td><td>338</td><td>2.28</td><td>2.23</td></tr><tr><td>41</td><td>416</td><td>2.45</td><td>2.48</td><td>425</td><td>2.49</td><td>2.51</td><td>427</td><td>2.59</td><td>2.57</td><td>423</td><td>2.86</td><td>2.79</td></tr><tr><td>22</td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td></td><td>465</td><td>3.14</td><td>3.05</td></tr><tr><td>03</td><td>488</td><td>2.87</td><td>2.97</td><td>486</td><td>2.84</td><td>2.90</td><td>491</td><td>2.98</td><td>3.01</td><td>496</td><td>3.35</td><td>3.31</td></tr><tr><td>51</td><td>495</td><td>2.91</td><td>2.94</td><td>507</td><td>2.96</td><td>2.99</td><td>509</td><td>3.08</td><td>3.05</td><td>507</td><td>3.43</td><td>3.32</td></tr><tr><td>32</td><td>556</td><td>3.27</td><td>3.29</td><td></td><td></td><td></td><td></td><td></td><td></td><td>587</td><td>3.97</td><td>3.71</td></tr><tr><td>61</td><td>573</td><td>3.37</td><td>3.40</td><td>585</td><td>3.42</td><td>3.45</td><td>588</td><td>3.56</td><td>3.53</td><td>604</td><td>4.08</td><td>3.85</td></tr></table>

<!-- page: book 507 / pdf 516 -->

![Fig. 18.3](figures/fig-18-03.png)

**Fig. 18.3.** Normal modes of the air in a rigidly capped kettle for three different air volumes.

Also shown in Fig. 18.3 are the air modes in the kettle when the volume is reduced to one-half and one-quarter of the original volume by partly filling the kettle with water. The effect on the membrane modal frequencies of reducing the kettle volume was similarly determined (Rossing et al., 1982).

The effect on the membrane modal frequencies of reducing the volume of the kettle is shown in Table 18.3. Note that reducing the kettle volume raises the frequencies of the axial-symmetric (01), (02), and (03) modes but lowers the frequencies of the other modes. This can be understood by noting that the average air flow velocity (and hence the effective momentum) will be slightly greater when the available volume is decreased. The harmonic tuning of the $(m, 1)$ modes is pretty well retained when the volume is reduced by 25%, but it is lost when the volume is reduced to half its original volume. Note that again the modal frequencies, calculated by the Green function technique, show good agreement with the experimentally measured frequencies.

From the results in Table 18.3 it might be concluded that the size of a timpani kettle is quite near its optimum value insofar as fine tuning the most prominent partials into a harmonic series.

## 18.6. Timpani Sound

The sound spectra obtained by striking a 26-in.-diameter kettledrum in its normal place (about one-fourth of the way from the edge to the center) and at the center are shown in Fig. 18.4 (also see Table 18.4). Note that the fundamental mode (01) appears much stronger when the drum is struck at the center, as do the other symmetrical modes ((02), (03)). These modes damp out <!-- page: book 508 / pdf 517 --> rather quickly, however, so they do not produce much of a drum sound. In fact, striking the drum at the center produces quite a dull, thumping sound.

![Fig. 18.4](figures/fig-18-04.png)

**Fig. 18.4.** Sound spectra from a 65-cm timpani tuned to $\mathrm{E}_3$: (a) approximately 0.03 s after striking at the normal point, (b) approximately 1 s later, (c) approximately 0.03 s after striking at the center, and (d) approximately 1 s later (from Rossing and Kvistad, 1976).

A blow at the normal strike point, however, excites the harmonic (11), (21), (31), and (41) modes, and these modes decay more slowly than the (01), (02), and (03) modes. Even in the case of the center blow, the (11) and (21) partials are more prominent after 1s (Fig. 18.4(d)).

Most observers identify the pitch of the timpani as corresponding to that of the (11) partial. It is a little surprising that the pitch of timpani corresponds to the pitch of the principal tone rather than the missing fundamental of the harmonic series, which would be an octave lower. Apparently, the strengths and durations of the overtones are insufficient, compared to the principal tone, <!-- page: book 509 / pdf 518 --> to establish the harmonic series of the missing fundamental. Some timpanists report that a gentle stroke at the proper spot with a soft beater can produce a rather indistinct sound an octave below the nominal pitch (Brindle, 1970). It is possible to make the following observations from Table 18.4:

**Table 18.4.** Decay times for a 26-in.-diameter timpani membrane with and without a kettle.$^a$

<table><tr><td rowspan="3">Mode mn</td><td colspan="4">With kettle</td><td colspan="4">Without kettle</td></tr><tr><td colspan="2">T = 5360 N/m</td><td colspan="2">T = 3710 N/m</td><td colspan="2">T = 4415 N/m</td><td colspan="2">T = 2820 N/m</td></tr><tr><td>$f_{mn}$ (Hz)</td><td>$\tau_{60}$ (s)</td><td>$f_{mn}$ (Hz)</td><td>$\tau_{60}$ (s)</td><td>$f_{mn}$ (Hz)</td><td>$\tau_{60}$ (s)</td><td>$f_{mn}$ (Hz)</td><td>$\tau_{60}$ (s)</td></tr><tr><td>01 monopole</td><td>140</td><td>&lt;0.3</td><td>128</td><td>0.4</td><td>93</td><td>0.8</td><td>73</td><td>1.5</td></tr><tr><td>11 dipole</td><td>172</td><td>0.8</td><td>145</td><td>2.3</td><td>173</td><td>2.5</td><td>139</td><td>3.4</td></tr><tr><td>21 quadrupole</td><td>258</td><td>1.7</td><td>218</td><td>3.7</td><td>249</td><td>3.3</td><td>204</td><td>3.4</td></tr><tr><td>02</td><td>284</td><td>0.4</td><td>235</td><td>0.3</td><td>270</td><td>0.4</td><td>214</td><td>&lt;0.3</td></tr><tr><td>31</td><td>340</td><td>2.7</td><td>287</td><td>4.6</td><td>322</td><td>2.6</td><td>267</td><td>4.6</td></tr><tr><td>12</td><td>344</td><td>0.5</td><td>303</td><td>2.5</td><td>367</td><td>&lt;0.3</td><td>295</td><td>1.3</td></tr><tr><td>41</td><td>420</td><td>1.7</td><td>354</td><td>4.3</td><td>394</td><td>2.8</td><td>330</td><td>4.2</td></tr><tr><td>22</td><td>493</td><td>0.5</td><td>394</td><td>0.9</td><td>445</td><td>0.7</td><td>364</td><td>1.2</td></tr><tr><td>03</td><td>467</td><td>&lt;0.3</td><td>383</td><td>0.5</td><td>458</td><td>&lt;0.3</td><td>353</td><td>&lt;0.3</td></tr><tr><td>51</td><td>501</td><td>2.6</td><td>421</td><td>4.1</td><td>467</td><td>2.1</td><td>392</td><td>4.2</td></tr></table>

$^a$ After Christian et al., 1984.

1. The harmonically tuned (11), (21), (31), and (41) modes decay much more slowly than the other modes, especially the (01), (02), and (03) modes.

2. The (01) mode, which acts as a monopole source, decays rapidly; the baffled (11) mode and the unbaffled (01) mode, which act as dipole sources, decay less rapidly; the baffled (21) mode and the unbaffled (11) mode decay still less rapidly.

3. Increasing the tension increases the frequency of a given mode and thus the radiation efficiency, resulting in a shorter decay time. (Monopole radiation efficiency goes as $f^2$ ; dipole as $f^4$ ; and quadrupole as $f^6$ .)

The Green function technique can be used to predict decay times of various modes with and without a kettle over a wide range of tension (Christian et al., 1984). The calculated values are in reasonably good agreement with the measured decay times.

## 18.7. Radiation and Sound Decay

There are four possible mechanisms for energy loss and the resulting damping of a membrane: (1) radiation of sound, (2) mechanical loss in the membrane, (3) viscothermal loss in the confined air, and (4) mechanical loss in the kettle walls. Our investigations indicate that radiation accounts for a major part of <!-- page: book 510 / pdf 519 --> the damping of a kettledrum membrane. Nevertheless, kettle loss cannot be ruled out completely in light of the general feeling that timpani with copper kettles sound different from those with kettles of fiberglass or other synthetic material. By the same token, the preference for the sound of calfskin drumheads suggests that the energy loss in the membrane itself may not be ignorable.

![Fig. 18.5](figures/fig-18-05.png)

**Fig. 18.5.** Radiation from a vibrating membrane: (a) monopole radiation from a baffled membrane vibrating in its (01) mode; (b) dipole radiation from an unbaffled membrane vibrating in its (01) mode; (c) dipole radiation from a baffled membrane vibrating in its (11) mode; (d) quadrupole radiation from an unbaffled membrane vibrating in its (11) mode; and (e) quadrupole radiation from a baffled membrane vibrating in its (21) mode.

A baffled membrane vibrating in its (01) mode (a monopole source) radiates its energy very rapidly, and hence this mode damps out rapidly, as compared with modes that act as dipole or quadrupole sources (see Chapter 7). If the kettle (which acts as a baffle) is removed, the (01) mode damps out less rapidly since it acts as a dipole source, as shown in Fig. 18.5. The (11) mode normally acts as a dipole source, but when the kettle is removed, it acts as a quadrupole source and radiates away its energy less rapidly.

Polar plots showing the sound radiation pattern from a small (40-cm-diameter) kettledrum in an anechoic room are shown in Fig. 18.6 (Fleischer, 1988). Note that the number of maxima for each mode equals twice the number of nodal diameters. Compare the first three plots to Fig. 18.5(a), (c), and (e).

## 18.8. The Kettle

We have already shown that the kettle fine-tunes the modes of the musically significant partials (Section 18.5) and increases their decay times by acting as a baffle (Section 18.7). Although the fine-tuning of the modes depends upon the kettle volume, the effect of kettle shape does not appear to be very significant (Tubis and Davis, 1986; Davis, 1989).

The bottom of the kettle nearly always has a small vent hole to equalize the average air pressure inside and outside. It has been suggested (Benade,

<!-- page: book 511 / pdf 520 -->

![Fig. 18.6](figures/fig-18-06.png)

**Fig. 18.6.** Sound radiation from a 40-cm-diameter kettledrum. The number of maxima is twice the number of nodal diameters (Fleischer, 1988).

<!-- page: book 512 / pdf 521 -->

1976) that viscous friction in the air at the vent hole is the principal cause of the large damping of the (01) mode, and that the open vent hole prevents the rise in frequency that would ordinarily occur due to the added stiffness of the air enclosed by the kettle. Experimental observations by Christian et al. (1984) were in disagreement with both of these theories, however.

Closing the vent hole with a rubber stopper has little or no effect on the decay time of the (01) mode and lowers the modal frequency by a very small amount, typically 0.4%. At one tension, for example, the observed frequency of $135.4 \pm 0.1$ Hz and the decay time of $0.29 \pm 0.05$ s with the vent hole open only changed to $134.9 \pm 0.1$ Hz and $0.29 \pm 0.05$ s with the vent hole plugged. This is consistent with the observations of several experienced timpanists who could hear no consistent difference in the sound of the timpani with the vent hole closed or open.

## 18.9. Bass Drums

The bass drum is capable of radiating the most power of all the instruments in the orchestra. (A peak acoustical power of 20 W was observed by Sivian et al., 1931.) A concert bass drum usually has a diameter of 80–100 cm (32–40 in.), although smaller drums (50–75 cm or 20–30 in.) are popular in marching bands. Most bass drums have two heads, set at different tensions, but single-headed “gong” drums are widely used when a more defined pitch is appropriate. Mylar heads with a thickness of 0.010 in. (0.25 mm) are widely used, although calfskin heads are preferred by some percussionists for large concert bass drums.

Most drummers tune the batter or beating head to a greater tension than the carry or resonating head; some percussionists suggest that the difference be as much as 75% (giving an interval of about a fourth; see Noonan, 1951). Levine (1978) recommends tuning the carry head higher than the batter head for orchestral music but lower than the batter head in solo or small ensemble playing. A distinctive timbre results from setting both heads at the same tension, but the prominent partials in the 70–300-Hz range appear to be stronger (initially) and to decay faster when the carry head is tuned below the batter head (Rossing, 1987).

Modal frequencies of an 82-cm-diameter bass drum are given in Table 18.5. Frequencies of the (01), (11), (21), (31), and (41) modes fall surprisingly near a harmonic series, and if their partials were the only ones heard, the bass drum sound would be expected to have a rather definite pitch. In the frequency range above 200 Hz, however, there are many inharmonic partials that sound louder since the ear discriminates against sounds of low frequency. Fletcher and Bassett (1978) found 160 partials in the frequency range 200–1100 Hz, although their scheme for associating these partials with vibrational modes of the membrane appears to be incorrect (Rossing, 1987).

<!-- page: book 513 / pdf 522 -->

**Table 18.5.** Modal frequencies in the bass drum head.a

<table><tr><td>Mode</td><td>Carry head at lower tension</td><td>Heads at same tension</td></tr><tr><td>01</td><td>39</td><td>44, 104</td></tr><tr><td>11</td><td>80</td><td>76, 82</td></tr><tr><td>21</td><td>121</td><td>120</td></tr><tr><td>31</td><td>162</td><td>160</td></tr><tr><td>41</td><td>204</td><td>198</td></tr><tr><td>51</td><td>248</td><td>240</td></tr></table>

$^a$ Rossing, 1987.

Coupling between the two heads gives rise to an interesting doublet effect in the lowest modes. When the two heads were at the same tension, for example, we observed a pair of (01) modes at 44 and 104 Hz and a pair of (11) modes at 76 and 82 Hz. The (01) pair are the modes of a simple two-mass oscillator whose frequencies are given in Section 4.4 as $f_1=f_0$ and $f_2=\sqrt{f_o^2+2f_c^2}$ , where $f_o$ is the frequency of either head, and the coupling frequency $f_c$ depends upon the stiffness of the air volume and the membrane masses. Setting the heads to the same tension tends to maximize this coupling.

From the two frequencies for the (01) modal pair given in Table 18.5, we calculate $f_c = 67 \mathrm{~Hz}$. However, the equivalent piston model (assuming a piston with area equal to one-half the total membrane area and with a mass equal to one-half the mass of the head) gives a somewhat higher value of $f_c = 89 \mathrm{~Hz}$. Obviously, a more refined calculation of air loading using Green functions is called for (compare Section 18.4).

Removing the carry head changes the modal frequencies but little from the values in the first column in Table 18.5 (for the carry head tuned below the batter head). Decay rates vary from 3 to 9 dB/s when the carry head is at a lower tension than the batter head; this increases to 6–11 dB/s when the heads are at the same tension. Removing the carry head gives decay rates from 3 to 8 dB/s, about the same as the preferred playing arrangement of unequal tensions in the two heads. Decay times are quite dependent upon the acoustical environment, however, because of the long wavelengths at these low frequencies.

The average tension of a membrane increases when it vibrates at finite amplitude. The increase in the average tension $\Delta T$ is proportional to the square of the displacement amplitude d, and the frequency is proportional to the square root of $T_0 + \Delta T$ :

$$
f (z) = \frac{1}{2 \pi} \sqrt{\frac{T_0 + K d^2}{\sigma}}.
\tag{18.25}
$$

Thus, each mode will have a greater frequency just after the drum is struck, decreasing as the amplitude dies down. When a bass drum is struck a full <!-- page: book 514 / pdf 523 --> blow, a typical value for the initial amplitude is 6 mm, which results in an upward frequency shift of about 10%, or nearly a whole tone on the musical scale (Cahoon, 1970). Of course, the pitch shift is made less noticeable by the downward pitch shift with increasing sound intensity, a well-known psychoacoustical effect that is especially strong at low frequency (see, for example, Chapter 7 in Rossing, 1982b).

## 18.10. Side Drums

Another drum that belongs to the family of untuned membranophones is the snare or side drum. The orchestral snare drum is a two-headed instrument about 35 cm (14 in.) in diameter and 13–20 cm (5–8 in.) deep. Strands or cables of wire or gut are stretched across the lower or snare head. When the upper or batter head is struck, the lower head vibrates against the snares. Alternatively, the snares can be moved away from the lower head. The modern side drum is a descendant of a long line of military drums; snares were probably added about the time it appeared in jazz bands and dance orchestras. Variants of the side drum include the parade drum and the tenor drum, which are considerably deeper than the snare drum (30–50 cm). The parade drum is equipped with snares, but the tenor drum normally is not.

![Fig. 18.7](figures/fig-18-07.png)

**Fig. 18.7.** Sound spectra from a 36-cm-diameter side drum. Solid curves resulted from striking the drum at the center; for the dashed curves, the drum was struck about midway between the center and the rim. Upper curves were recorded at the time of strike, lower curves are delayed 0.5 s.

<!-- page: book 515 / pdf 524 -->

**Table 18.6.** Modal frequencies in a 36-cm side drum.$^a$

<table><tr><td>Mode</td><td>Batter head (Hz)</td><td>Snare head (Hz)</td><td>Drum (Hz)</td></tr><tr><td>01</td><td>227</td><td>299</td><td>182, 330</td></tr><tr><td>11</td><td>284</td><td>331</td><td>278, 341</td></tr><tr><td>21</td><td>403</td><td>507</td><td>403</td></tr><tr><td>02</td><td>445</td><td>616</td><td>442</td></tr><tr><td>31</td><td>513</td><td>674</td><td>512</td></tr><tr><td>12</td><td>555</td><td>582</td><td>556</td></tr><tr><td>41</td><td>619</td><td>859</td><td>619</td></tr></table>

$^a$ Zhao, 1990.

Side drum heads are nearly always made of polyester. Batter heads are 0.13–0.36 mm (0.005–0.014 in.) thick, while snare heads are much thinner, typically 0.08 mm (0.003 in) in thickness.

Sound spectra from a 36-cm (14-in.) diameter side drum (without snares), struck at the center and away from the center, are shown in Fig. 18.7. The symmetric (01) mode at 195 Hz dominates the spectrum initially, but it loses energy so rapidly (by sound radiation) that after a half second it has fallen below some of the antisymmetric modes ((11), (31), (41)). The second (01) mode, in which the two heads move oppositely, is weak because of the large difference in thickness (mass) of the two heads. The antisymmetric modes radiate more strongly when the drum is struck off center.

Frequencies of a few modes of vibration are given in Table 18.6. In order to measure the modes of each head, the opposite head was damped (with sandbags); thus, the frequencies are for the drumhead backed by the enclosed air. The heads were set to playing tension by a professional percussionist. The behavior of drums with snares will be discussed in Section 18.13.

## 18.11. Tom-Toms

Tom-toms range from 20 to 45 cm (8 to 18 in.) in diameter and from 20 to 50 cm (8 to 20 in.) in depth, and they may have either one or two heads. Although generally classified as untuned drums, tom-toms do convey an identifiable pitch, especially the single-headed type.

Heads with a center dot or patch of greater thickness than the rest of the head are achieving some popularity. These are said to give a “centered”, slightly “tubby” sound with a more distinct pitch, which results from shifting the lowest partials into a more nearly harmonic relationship.

Table 18.7 gives some modal frequencies of a 30-cm (12-in.), single-head tom-tom with center patches of varying diameter. Note the shift of the modal frequencies toward a harmonic sequence. Addition of the dots was found to increase the decay times of nearly all the modes as well. In this experiment, the heads were of 0.19-mm (0.0075-in.)-thick Mylar, and the dots were of the same material 0.25-mm (0.010-in.)-thick (Rossing, 1977).

<!-- page: book 516 / pdf 525 -->

**Table 18.7.** Modal frequencies of a $30\mathrm{-cm}$ tom-tom with and without center dots.

<table><tr><td rowspan="2">Mode</td><td colspan="2">No dot</td><td colspan="2">8.9-cm dot</td><td colspan="2">11.4-cm dot</td><td colspan="2">14-cm dot</td></tr><tr><td>f</td><td>$f/f_{01}$</td><td>f</td><td>$f/f_{01}$</td><td>f</td><td>$f/f_{01}$</td><td>f</td><td>$f/f_{01}$</td></tr><tr><td>01</td><td>147</td><td>1</td><td>144</td><td>1</td><td>142</td><td>1</td><td>140</td><td>1</td></tr><tr><td>11</td><td>318</td><td>2.16</td><td>307</td><td>2.13</td><td>305</td><td>2.15</td><td>289</td><td>2.06</td></tr><tr><td>21</td><td>461</td><td>3.14</td><td>455</td><td>3.16</td><td>450</td><td>3.17</td><td>434</td><td>3.10</td></tr><tr><td>02</td><td>526</td><td>3.58</td><td>522</td><td>3.63</td><td>485</td><td>3.42</td><td>474</td><td>3.39</td></tr><tr><td>31</td><td>591</td><td>4.02</td><td>583</td><td>4.05</td><td>581</td><td>4.09</td><td>566</td><td>4.04</td></tr><tr><td>12</td><td>684</td><td>4.65</td><td></td><td></td><td>681</td><td>4.80</td><td></td><td></td></tr><tr><td>41</td><td>703</td><td>4.78</td><td>693</td><td>4.81</td><td>701</td><td>4.94</td><td>693</td><td>4.95</td></tr></table>

Whereas a tom-tom with one head has a single fundamental mode of the (01) type, adding a second head adds a second (01) mode, as in the side drum. Since the volume is greater than the side drum, however, the two (01) modes are closer in frequency than those in Table 18.6. In a 32-cm tom-tom, Bork and Meyer measured (01) mode frequencies of 101 and $191\mathrm{Hz}$, while the frequency of the (11) mode was $179\mathrm{Hz}$. They found that sound radiation into the far field is more efficient for the two-headed drum (Bork, 1983).

When a tom-tom is struck a hard blow, the deflection of the drumhead may be great enough to cause a significant change in the tension, which <!-- page: book 517 / pdf 526 --> momentarily raises the frequencies of all modes of vibration and thus the apparent pitch. The fundamental frequency in a 33-cm (13-in.) tom-tom, for example, was found to be about 8% (slightly more than a semitone) greater during the first 0.2 s after the strike than after a second or more (Rose, 1978), resulting in a perceptible pitch glide. An even greater pitch change of 160¢ (about 10%) was observed by Bork and Meyer in a 32-cm tom-tom (Bork, 1983).

![Fig. 18.8](figures/fig-18-08.png)

**Fig. 18.8.** Dependence of frequency on amplitude for a 33-cm tom-tom head vibrating in its fundamental mode. The vertical axis is the square of the ratio of the frequency to the low-amplitude frequency. The tension was 351 N/m, which is at the low end of the normal playing range for this drum (Rose, 1978).

The pitch glide can be enhanced by adding a Mylar ring to load the outer portion of the drumhead. This is apparently due to the added stiffness to shear of the thicker membrane. The changes in frequency with amplitude in an ordinary drumhead and in a ring-loaded drumhead are shown in Fig. 18.8. These data are for the fundamental mode in a 33-cm (13-in.) tom-tom at fairly low tension (Rose, 1978). The frequency change is diminished when the tension is increased.

## 18.12. Onset and Decay of Drum Sound

When a drumhead is sharply struck near the center, most of the energy initially appears in the circularly symmetric (01) and (02) modes, but by the end of the first second, the sound spectrum includes many partials radiated by modes that received energy from the (01) and (02) modes to which they were coupled by nonlinear processes (see Chapter 5). At the same time the spectral peaks associated with the (01) and (02) modes narrow substantially.

The sound decay time depends on a number of factors, such as the type of drumhead, the tension, the kettle weight and material, and especially the way in which the drum is supported. Changing the length of the arm on which a drum is supported, for example, can change the decay time of the fundamental from 5.5 s to 0.6 s, and adding mass to the kettle tends to lengthen the decay time (Bork, 1983). Decay times measured in the same drum with several different types of heads are given in Table 18.8. The 60-dB decay time of the higher (01) mode and that observed in the one-third-octave band at 500 Hz are given. The double-layer Pin Stripe head and the center-loaded Controlled Sound (CS) head are seen to have shorter decay times, especially at the higher frequency.

**Table 18.8.** Decay times of a 32-cm tom-tom with various heads.$^a$

<table><tr><td>Head</td><td>Mass (g)</td><td>Thickness (mm)</td><td>$T_{60}$: (01) (s)</td><td>$T_{60}$: 500 Hz (s)</td></tr><tr><td>Ambassador</td><td>50</td><td>0.3</td><td>0.9</td><td>2.5</td></tr><tr><td>Diplomat</td><td>40</td><td>0.25</td><td>0.8</td><td>2.7</td></tr><tr><td>Emperor</td><td>75</td><td>0.46</td><td>1.05</td><td>2.5</td></tr><tr><td>Pin stripe (2 layers)</td><td>62</td><td>0.35</td><td>1.0</td><td>1.4</td></tr><tr><td>Controlled Sound (composite)</td><td>50</td><td>0.3–0.4</td><td>1.0</td><td>1.1</td></tr></table>

$^a$ Bork, 1983.

<!-- page: book 518 / pdf 527 -->

## 18.13. Snare Action

The coupling between the snares and the snare head depends upon the mass and the tension of the snares. At a sufficiently large amplitude of the snare head, properly adjusted snares will leave the head at some point during the vibration cycle and then return to strike it, thus giving the snare drum its characteristic sound. The larger the tension on the snares, the larger the amplitude needed for this to take place.

Velocities of the snare head and snares in one snare drum are shown in Fig. 18.9. The snare velocity initially follows a sine curve whose period is greater than that of the snare head. Therefore, the snare head reverses its direction first, and the snares lose contact with the head. The smooth snare curve is disturbed when the snares, vibrating back ($v_{\mathrm{s}} < 0$), meet the head which is already moving in the opposite direction ($v_{\mathrm{h}} > 0$). Through the impact, higher modes of vibration are excited in the snares as well as the snare head.

For the snares to sound at all requires a certain amplitude of the snare head. This critical amplitude increases with the snare tension. The snare tension is optimum when both the head and the snares are moving at maximum

![Fig. 18.9](figures/fig-18-09.png)

**Fig. 18.9.** Velocity waveforms for snares $(v_{\mathrm{s}})$ and snare head $(v_{\mathrm{h}})$ in a snare drum. Arrow marks the time at which snares first strike the head (Bork, 1983).

<!-- page: book 519 / pdf 528 -->

**Fig. 18.10.** Sound spectrum of a snare drum for three blow strengths and two values of snare tension (0.03 N and 0.06 N) (Bork, 1983).

<!-- page: book 520 / pdf 529 -->

speed in opposite directions at the moment of contact. In this case, the impact is the greatest.

Figure 18.10 shows sound spectra for a drum with three blow strengths and two snare tensions. At low snare tension, the medium blow causes the head to exceed its critical amplitude (Fig. 18.10(b)), whereas at the higher tension the strongest blow is required (Fig. 18.10(f)). Note that the damping effect of the snares, as shown by a broadening of the fundamental head resonance peak, is greater at low snare tension (Fig. 18.10(a)).

## 18.14. Indian Drums

Nowhere in the world is the drum considered to be a more important musical instrument than in India. Foremost among the drums of India are the tabla and mrdanga of North India and South India, respectively. The overtones of both these drums are tuned harmonically by loading the drumhead with a paste of starch, gum, iron oxide, charcoal, or other materials.

The tabla is a drum with a rather thick head made from three layers of animal skin (calf, sheep, goat, or buffalo skins are apparently used in different regions). The innermost and outermost layers are annular, and the layers are braided together at their outer edge and fastened to a leather hoop. Small straws or strings are placed around the edge between the outer and middle head.

Tension is applied to the head by means of a long leather thong that weaves back and forth (normally 16 times) between the top and bottom of the drum. The tension in the thong can be changed by moving small wooden cylinders up or down, and fine-tuning of the head is accomplished by upward or downward taps on the hoop with a small hammer.

To the center of the head is applied a circular patch of black paste that is built up in many thin layers. The paste consists of boiled rice and water with heavy particles, such as iron oxide or manganese dust, added to increase the density. Each layer is allowed to dry and is then rubbed with a smooth stone until tiny cracks appear in the surface. The patch ends up with a slightly convex surface.

The tabla we have described is usually played along with a larger drum, called by various names: banya, bayan, bhaya, dugga, or left-handed tabla. The head of this larger drum is also loaded, but slightly off center, and the shell may be of clay, wood, or metal. In the usual mode of playing, the player has the edge of the palm resting on the widest portion of the unloaded membrane, and this constraint causes the nodal patterns to be quite symmetrical. Releasing palm pressure produces a sound of different quality. A tabla pair is shown in Fig. 18.11.

The mrdanga or mrdangam is an ancient, two-headed drum that functions, in many respects, as a tabla and banya combined into one. The smaller head, like that of the tabla, is loaded with a patch of dried paste, while the larger <!-- page: book 521 / pdf 530 --> head is normally loaded with a paste of wheat and water shortly before playing. A mrdanga is shown in Fig. 18.12.

![Fig. 18.11](figures/fig-18-11.png)

**Fig. 18.11.** Tabla.

**Fig. 18.12.** Mrdanga.

The acoustical properties of these drums have been studied by a succession of Indian scientists beginning with Nobel laureate C.V. Raman. Raman and his colleagues recognized that the first four overtones of the tabla are harmonics of the fundamental. Later they identified the five harmonics as coming from nine normal modes of vibration, several of which have the same frequencies. The fundamental is from the (01) mode; the second harmonic is from the (11) mode; the (21) and (02) modes supply the third harmonic; the (31) and (12) modes similarly supply the fourth harmonic; and three modes, the (41), (03), and (22), contribute to the fifth harmonic.

Figure 18.13 shows Chladni patterns of six different modes, all of which have frequencies near the third harmonic. These patterns, published by Raman in 1934, were obtained by sprinkling fine sand on the membrane before or immediately after the stroke. The sand gathers along the nodes (lines of least vibration) and thus forms a map of the vibration pattern excited by that stroke. Figure 18.13(a) shows the (02) mode and Fig. 18.13(f) the (21) mode; the other four modes are combinations of the (02) and (21) normal modes. Note that exciting any of the modes in Fig. 18.13 will result in a third harmonic partial.

Figure 18.14, also from Raman's paper, shows how the mode in Fig. 18.10(c) can be excited by touching the membrane with two fingers and striking it with a third. It is easy for us to excite these modes by driving the membrane at the proper frequency with an audio amplifier and a suitably placed loudspeaker, but these were not available to Raman in 1934.

Figure 18.15 shows the patterns of the nine normal modes corresponding to the five harmonics and also some of the combination modes that have <!-- page: book 522 / pdf 531 --> vibration frequencies corresponding to the five tuned harmonics. The normal modes are designated by two numbers: the first indicates the number of nodal diameters, the second the number of nodal circles.

![Fig. 18.13](figures/fig-18-13.png)

**Fig. 18.13.** Chladni patterns of six different modes of the tabla, all of which have frequencies near the third harmonic. The (02) and (21) normal modes are shown in (a) and (f), respectively; the other modes are combinations of these (from Raman, 1934).

Chladni patterns indicate that most of the vibrational energy is confined to the loaded portion of the drumhead. This is accentuated by the restraining action of a rather stiff annular leather flap in loose contact with the peripheral <!-- page: book 523 / pdf 532 --> portion of the drumhead. Thus, the head is essentially divided into three concentric regions. The tabla player uses these concentric regions to obtain three distinctly different sounds, which can be described as “tun” (center), “tin” (unloaded portion), and “na” (outermost portion).

![Fig. 18.14](figures/fig-18-14.png)

**Fig. 18.14.** Method used to excite the mode in Fig. 18.13(c). Two fingers damp the membrane at the two nodes, and a third finger strikes it at a point $90^{\circ}$ away (from Raman, 1934).

![Fig. 18.15](figures/fig-18-15.png)

**Fig. 18.15.** Nodal patterns of the nine normal modes plus seven of the combination modes that correspond to the five harmonics of a tabla or mrdanga head.

In order to study the effect of the center patch on the modes of vibration and the sound of a drum, the sound spectrum was measured at 32 stages (roughly each three layers) during application of a patch to the head of a mrdanga. The paste was prepared by kneading together roughly equal volumes of overcooked rice and a black powder composed of manganese and iron oxide. The area at the center of the head was cleaned, dried, and scraped with a knife to raise the nap and provide good adhesion. A thin layer of overcooked rice was first smeared onto this surface as glue, and then a small lump of the paste was applied. It was smeared out evenly with a swirling motion by the thumb. The excess was scraped away with a knife, and a smooth rock was used to pack and polish the mixture by rubbing the surface. The resulting spectral frequencies are shown in Fig. 18.16.

Note the five harmonic partials in the sound of the fully loaded membrane. Note also that several of these partials originate from two or three modes of vibration tuned to have the same frequency by appropriately loading the membrane. This is similar to the behavior Raman noted in the tabla.

Studies by Ramakrishna and Sondhi (1954) at the Indian Institute of Science in Bangalore and by De (1978) in Santiniketan, West Bengal, have indicated that the areal density of the loaded portion of the membrane should <!-- page: book 524 / pdf 533 --> be approximately ten times as great as the unloaded portion (which is typically around 0.02–0.03 g/cm$^2$). The total mass of the loaded portion is in the range of 9–15 g for different tabla. We estimate that the mrdanga patch in Fig. 18.16, which was about 3 mm thick at the center, had a total mass of 29 g and an areal density of 0.8 g/cm$^2$. The density of the dry paste was about 2.8 g/cm$^3$.

![Fig. 18.16](figures/fig-18-16.png)

**Fig. 18.16.** Frequencies of prominent partials in the sound spectra of the mrdanga with no patch and at various stages during application of the patch (from Rossing and Sykes, 1982).

Figure 18.17 compares the sound spectra from the “din” stroke with no patch, with about half the layers in place, and with the finished patch. The differences are rather striking. The fundamental (01) mode has moved down <!-- page: book 525 / pdf 534 --> in frequency from 295 Hz to 144 Hz, slightly more than one octave. The other modes have moved by varying amounts into a nearly harmonic frequency relationship.

![Fig. 18.17](figures/fig-18-17.png)

**Fig. 18.17.** Sound spectra from the din stroke with no patch, with about half the layers in place, and with the finished patch.

## 18.15. Japanese Drums

More than 50 years ago, Jûicha Obata and his colleagues at the Tokyo Imperial University made acoustical studies of several Japanese drums. It appears that little has been published, at least in Western journals, since that time.

The o-daiko is a large drum consisting of two cowhide membranes stretched tightly across the ends of a wooden cylinder 50–100 cm in diameter and about 1 m in length. The drum, hanging freely in a wooden frame, is struck with large felt-padded beaters. It is often used in religious functions at shrines, where its deep rumbling sound adds solemnity to the occasion. It occasionally appears in orchestral pieces, such as Orff's “Prometheus” (1968). The o-daiko is shown in Fig. 18.18(a).

<!-- page: book 526 / pdf 535 -->

![Fig. 18.18](figures/fig-18-18.png)

**Fig. 18.18.** Japanese drums: (a) O-daiko, (b) turi-daiko, and (c) kotodumi.

Obata and Tesima (1935) found modes of vibration in the o-daiko to be somewhat similar to those in the bass drum (Table 18.5). Pairs of (01) modes were found to have frequencies that ranged from about 168 Hz and 193 Hz under conditions of high humidity to 202 Hz and 227 Hz at low humidity; in the higher mode of each pair, the two membranes move in opposite directions. The next mode at 333 Hz was identified as the (11) mode, and the (21) mode was at 468 Hz.

Mode frequencies are given in Table 18.9. Since air loading is substantial for a large membrane, it is quite surprising that the observed frequencies are

**Table 18.9.** Modal frequencies of the Japanese o-daiko.a

<table><tr><td>Mode</td><td>Frequency</td><td>$f/f_{01}$</td><td>$f/f_{01}$(ideal)</td><td>$f/f_{11}$</td><td>$f/f_{11}$(ideal)</td></tr><tr><td>01</td><td>202</td><td>1.00</td><td>1.00</td><td>0.61</td><td>0.63</td></tr><tr><td>01</td><td>227</td><td>1.12</td><td></td><td>0.68</td><td></td></tr><tr><td>11</td><td>333</td><td>1.65</td><td>1.59</td><td>1.00</td><td>1.00</td></tr><tr><td></td><td>383</td><td>1.90</td><td></td><td>1.15</td><td></td></tr><tr><td>21</td><td>468</td><td>2.32</td><td>2.13</td><td>1.41</td><td>1.34</td></tr><tr><td>02</td><td>492</td><td>2.44</td><td>2.29</td><td>1.48</td><td>1.44</td></tr><tr><td>31</td><td>544</td><td>2.69</td><td>2.65</td><td>1.63</td><td>1.66</td></tr><tr><td>12</td><td>621</td><td>3.07</td><td>2.92</td><td>1.86</td><td>1.83</td></tr><tr><td>41</td><td>695</td><td>3.44</td><td>3.15</td><td>2.09</td><td>1.98</td></tr><tr><td></td><td>739</td><td>3.66</td><td></td><td>2.22</td><td></td></tr><tr><td></td><td>865</td><td>4.28</td><td></td><td>2.60</td><td></td></tr><tr><td></td><td>905</td><td>4.48</td><td></td><td>2.72</td><td></td></tr><tr><td></td><td>1023</td><td>5.06</td><td></td><td>2.07</td><td></td></tr></table>

$^a$ Adapted from Obata and Tesima, 1935. <!-- page: book 527 / pdf 536 --> in such good agreement with the theoretical values for an unloaded membrane. This would suggest that the membrane itself has a large mass and a high tension compared with Western drums. The absence of a harmonic relationship between modal frequencies indicates that the drum has an indefinite pitch.

The turi-daiko, shown in Fig. 18.18(b), is a small hanging drum used in Japanese drama and in the classical orchestra. The cylindrical wooden bodies of these taiko or drums are usually hollowed out of a single log. Obata and Tesima (1935) measured the modal frequencies of a shallow turi-daiko 29 cm in diameter with a length of 7 cm. A single (01) mode was observed to have a frequency of 195 Hz. Their experiments showed that the fundamental frequency is lowered by increasing the length (volume) of the drum.

The wooden body of the tudumi or tsuzumi has a dumbbell shape, and the faces, which are larger in diameter than the body, consist of leather heads stretched over iron rings and secured by stitching [see Fig. 18.18(c)]. The faces are connected by hemp cords, which allow the drummer to vary the tension. There are two different sizes of tudumi, called o-kawa and kotodumi. The faces of the larger o-kawa are usually cowhide, while the smaller kotudumi has deerhide faces.

The kotudumi produces four different tones, designated as “ta,” “ti,” “pu,” and “po,” according to the manner of grasping the cords and striking the face. For the ta and ti tones, the cords are tightly grasped, giving the membrane its maximum tension. The pu and po tones begin at high membrane tension, but immediately after the stroke they are loosened, causing a gradual lowering in pitch of the tone. Differences between ta and ti or between pu and po are created by differences in the manner of striking, namely, the number of fingers used and the length of the stroke.

Obata and Ozawa (1931) found the fundamental frequencies of the ta and ti (around 300 Hz) to be about one tone higher than the pu and po (around 270 Hz). They found a prominent partial about three times the fundamental frequency, but their assumption that this is from the (12) mode (which has a frequency 2.9 times that of the (01) mode in an unloaded membrane) is probably not justified.

The larger o-kawa is usually struck with a gloved hand. In spite of its larger size, it has a fundamental frequency about an octave higher than the kotudumi, because it has greater tension. It, too, has a prominent third-harmonic partial in its sound spectrum (Obata and Ozawa, 1931).

## 18.16. Indonesian Drums

Drums are very important instruments in both Balinese and Javanese gamelans. The drummer in a gamelan sets the tempo and thus, in a sense, conducts the gamelan. Nearly all kendang or drums in the gamelan are two headed, and they come in various sizes. Shown in Fig. 18.19 are a large kendang gending and a small kendang ciblon. Note the difference in the cross sections <!-- page: book 528 / pdf 537 --> of the carved shells. The sound spectrum of a Balinese kendang is shown in Fig. 18.20. The nearly harmonic overtones give the drum a fairly definite pitch.

![Fig. 18.19](figures/fig-18-19.png)

**Fig. 18.19.** Javanese drums: (a) kendang gending and (b) kendang ciblon (from Lindsay, 1979).

![Fig. 18.20](figures/fig-18-20.png)

**Fig. 18.20.** Sound spectrum of a Balinese drum (from Rossing and Shepherd, 1982).

## 18.17. Latin American Drums

Musicologists point out that much of what is considered Latin American music had its roots in Africa. Perhaps that is one reason why various types of drums play such an important role. Although many interesting drums are found throughout Central and South America, we will consider only three familiar ones that have found their way into dance orchestras and jazz ensembles: bongo drums, conga drums, and timbales.

<!-- page: book 529 / pdf 538 -->

The conga drum evolved from an African drum that was constructed from a hollowed-out tree. Nowadays, they are usually constructed of long strips of wood, grooved and glued together, and a tensioning mechanism is added to tune the heads. Head diameters measure from 23 cm to 30 cm (9 in. to 12 in.), and their pitches are in the range of $C_3-C_4$ (131–262 Hz). The individual drums are sometimes designated “quinto,” “conga,” and “tumba” (from small to large, respectively).

There are three basic sounds on the conga:

(1) an open tone produced by striking the rim with the palm of the hand, allowing the fingers to slap on the head;

(2) a slap produced by striking the drum with the palm of the hand near the rim, allowing the fingers to be slapped onto the head; and

(3) a bass tone, in which the fleshy part of the hand strikes the center of the head and rebounds, allowing the head to vibrate freely in its fundamental mode.

Other important sounds are called the “wave” (or heel-and-toe), in which the striking hand makes a rocking motion, and the closed tone, produced by striking the drum at or near the center with the palm of the hand, which remains in contact long enough to damp the head.

Sound spectra of the open tone, slap, and bass tone are shown in Fig. 18.21. The first two peaks, which occur around $80\mathrm{Hz}$ and $240\mathrm{Hz}$, appear to be caused by pistonlike (01) motion of the head coupled to the first two pipelike modes of the tubular body. The next peak, around $420\mathrm{Hz}$ (not present in the bass tone where the drum is struck at the center), corresponds to the (11) mode <!-- page: book 530 / pdf 539 --> in the head. The peak at 620 Hz probably results from the (21) mode, but we have not verified this experimentally.

![Fig. 18.21](figures/fig-18-21.png)

**Fig. 18.21.** Sound spectra for three different strokes on a conga drum: —, open tone; ----, slap; ····, bass tone.

Bongo drums have the highest pitch among Latin American drums. They are played in pairs, and range from about 15 cm to 25 cm (6 in. to 10 in.) in diameter. Their wooden shells are conical in shape, and the heads are usually goat skin. In the original version, the skins were nailed to the shell, but most modern bongos have tensioning screws.

Timbales were originally small kettle drums, consisting of animal hide stretched over wooden bowls. Modern timbales usually have metal shells with about 30–35-cm (12–14-in.) diameters. The shells are either totally open at the bottom or they have a sound hole about the size of a hand. They are played with light wooden sticks, and they may be struck on the shell as well as on the head.

## 18.18. Tambourines

The tambourine is a very old instrument. Mentioned in the Old Testament, it was well known in ancient Asian cultures. It became a favorite instrument of the Gypsies in Spain, and has remained so in modern times. Shells of modern tambourines may be either wood or metal, and the heads, which range from 15 cm to 30 cm (6 in. to 12 in.) in diameter, may be either calfskin or plastic. Tensioning screws may or may not be provided for tuning the heads.

What distinguishes tambourines from other drums are the metal discs or jingles, about 5 cm in diameter, attached to wires set in a series of slots around the drum. The instrument is played by shaking, striking, or even rubbing the head with a moistened thumb. Needless to say, the tambourine produces a wide variety of different sounds.

## 18.19. Friction Drums

Not all drums are played by striking. In the lion's roar or string drum, a gut string passes through the head where it is held by a knot and a washer. The player slides a soft piece of leather along the rosined string to create a growling noise not unlike the roar of a lion, hence the name.

In the cuica, a drum from Latin America (Brazil), a wooden stick is fastened to the inside of the drumhead. The player rubs the rosined stick with a damp sponge or leather, producing a sound similar to that of the lion's roar but somewhat higher in pitch.

## References

- Benade, A.H. (1976). “Fundamentals of Musical Acoustics.” Oxford Univ. Press, London and New York.

- Blades, J. (1970). “Percussion Instruments and Their History.” Faber and Faber, London.

<!-- page: book 531 / pdf 540 -->

- Bork, I. (1983). “Entwicklung von akustischen Optimierungsverfahren für Stabspiele und Membraninstrumente.” PTB report, Project 5267, Braunschweig, Germany (unpublished).

- Brindle, R.S. (1970). “Contemporary Percussion.” Oxford Univ. Press, London and New York.

- Cahoon, D.E. (1970). "Frequency-Time Analysis of the Bass Drum Sound." M.S. thesis, Brigham Young University, Provo, Utah.

- Christian, R.S., Davis, R.E., Tubis, A., Anderson, C.A., Mills, R.I., and Rossing, T.D. (1984). Effects of air loading on timpani membrane vibrations. J. Acoust. Soc. Am. 76, 1336–1345.

- Davis, R.E. (1989). “Mathematical Modeling of the Orchestral Timpani.” Ph.D. thesis, Purdue University, West Lafayette, Indiana.

- De, S. (1978). Experimental study of the vibration characteristics of a loaded kettle-drum. Acustica 40, 206–210.

- Fleischer H. (1988). “Die Pauke: Mechanischer Schwinger und akustiche Strahler.” München, Univ. der Bundeswehr.

- Fletcher, H., and Bassett, I.G. (1978). Some experiments with the bass drum. J. Acoust. Soc. Am. 64, 1570–1576.

- Kinsler, L.E., and Frey A.R. (1962). “Fundamentals of Acoustics,” 2nd ed. Wiley, New York.

- Levine, D. (1978). Drum tension and muffling techniques. The Instrumentalist, June 1978. Reprinted in “Percussion Anthology,” pp. 545–547. The Instrumentalist, Evanston, Illinois, 1980.

- Lindsay, J. (1979). "Javanese Gamelan." Oxford, Singapore.

- Mills, R.I. (1980). “The Timpani as a Vibrating Circular Membrane: An Analysis of Several Secondary Effects.” M.S. thesis, Northern Illinois University, DeKalb, Illinois.

- Morse, P.M. (1948). "Vibration and Sound," 2nd ed. McGraw-Hill, New York.

- Noonan, J.P. (1951). The concert bass drum. The Instrumentalist, October 1951. Reprinted in “Percussion Anthology,” pp. 53–54. The Instrumentalist, Evanston, Illinois, 1980.

- Obata, J. and Ozawa, Y. (1931). Acoustical investigation of some Japanese musical instruments. Part III. The tudumi, drums with dumb-bell-shaped bodies. Proc. Phys.-Math. Soc. Jpn. 13 (3), 93–105.

- Obata, J. and Tesima, T. (1935). Experimental studies on the sound and vibration of drum. J. Acoust. Soc. Am. 6, 267–274.

- Ramakrishna, B.S., and Sondhi, M.M. (1954). Vibrations of Indian musical drums regarded as composite membranes. J. Acoust. Soc. Am. 26, 523–529.

- Raman, C.V. (1934). The Indian musical drum. Proc. Indian Acad. Sci. A1, 179–188. Reprinted in “Musical Acoustics: Selected Reprints,” ed. T.D. Rossing, Am. Assn. Phys. Teach., College Park, MD, 1988.

- Rayleigh, Lord (1894). “The Theory of Sound,” 2nd ed, Vol. I, p. 348. Macmillan, New York. Reprinted by Dover, New York, 1945.

- Rose, C.D. (1978). “A New Drumhead Design: An Analysis of the Nonlinear Behavior of a Compound Membrane.” M.S. thesis, Northern Illinois University, DeKalb, Illinois.

- Rossing, T.D. (1977). Acoustics of percussion instruments—Part II. The Physics Teacher 15, 278–288.

- Rossing, T.D. (1982a). The physics of kettledrums. Scientific American 247 (5), 172–178.

<!-- page: book 532 / pdf 541 -->

- Rossing, T.D. (1982b). “The Science of Sound.” Addison-Wesley, Reading, Massachusetts.

- Rossing, T.D. (1987). Acoustical behavior of a bass drum. 14th Meeting Acoust. Soc. Am., Miami (abstract in J. Acoust. Soc. Am. 82, S69).

- Rossing, T.D., and Kvistad, G. (1976), Acoustics of timpani: Preliminary studies. The Percussionist 13, 90–96.

- Rossing, T.D., and Shepherd, R.B. (1982). Acoustics of gamelan instruments. Percussive Notes 19 (3), 73–83. Reprinted in “Musical Acoustics: Selected Reprints,” ed. T.D. Rossing, Am. Assn. Phys. Teach., College Park, MD, 1988.

- Rossing, T.D., and Sykes, W.A. (1982). Acoustics of Indian drums. Percussive Notes 19 (3), 58–67.

- Rossing, T.D., Anderson, C.A., and Mills, R.I. (1982). Acoustics of timpani. Percussive Notes 19 (3), 18–31.

- Sivian, L.J., Dunn, H.K., and White, S.D. (1931). Absolute amplitudes of spectra of certain musical instruments and orchestras. J. Acoust. Soc. Am. 2, 330.

- Tubis, A., and Davis, R.E. (1986). Kettle-shape dependence of timpani normal modes, Paper K2-7. 12th Int'l. Congress on Acoustics, Toronto.

- Zhao, H. (1990). “Acoustics of Snare Drums: An Experimental Study of the Modes of Vibration, Mode Coupling and Sound Radiation Pattern,” M.S. thesis, Northern Illinois University.
