---
chapter: 15
title: "Woodwind Reed Instruments"
part: 4
book_pages: 394-425
pdf_pages: 405-436
stage: 2-transcribed
source_sha256: b784c3251102bead11f39a30a506441eb8833bd00c4e4b3628c22d60d9833675
generated_by: uv run harmonics-ingest assemble (edit pages/*.md, not this file)
---

<!-- page: book 394 / pdf 405 -->

# Chapter 15. Woodwind Reed Instruments

Woodwind instruments, whether excited by vibrating reeds or by air jets, have the common characteristic of using finger holes to change the pitch of the note being played. They share this feature, as we remarked in Chapter 14, with several more or less obsolete lip driven instruments such as cornetts, ophicleides, and serpents. We begin this chapter, therefore, with a rather general discussion of possible bore shapes and finger hole dispositions before looking at particular instruments in more detail.

Like nearly all musical instruments, woodwinds have evolved slowly over the centuries rather than being designed to a finished state, and it is the peculiar features left by this evolution that give them their individuality and musical character (Carse, 1939; Baines, 1967; Benade, 1986). The two real exceptions to this statement are the modern flute, designed by Theobald Boehm in the middle of last century, and the family of saxophones developed by Adolph Sax at about the same time. We should not, therefore, expect real instruments to show a complete logic of structure, though clearly they must conform to certain general rules to be musically effective. In this chapter, we discuss only reed-excited woodwinds, leaving flutes to Chapter 16.

## 15.1. Woodwind Bore Shapes

The brass-type instruments discussed in Chapter 14 have a variety of horn profiles, and each instrument maintains its musical integrity by virtue of the fact that nearly the whole length of the horn, and in particular the flaring bell mouth, is actively involved as a resonator for every note. In the case of an instrument with finger holes, the situation is quite different because the lower part of the horn resonator is partly decoupled by open holes between it and the mouthpiece. Musical coherence in the tone quality therefore requires that the acoustic properties of the horn resonator should scale simply as its length is reduced, and this requirement becomes even stronger if the resonator is to be reused in its second mode to produce an upper register.

The only bore profile to fulfill this requirement approximately is the simple

<!-- page: book 395 / pdf 406 -->

power law

$$
S (x) = a x^{\varepsilon}, \quad 0 \leq x \leq L,
\tag{15.1}
$$

where $S(x)$ is the bore area at position $x$, measured from the mouthpiece at $x = 0$, and the open end of the instrument is at $x = L$. If the point $x = 0$ is always included, then a change in the length $L$ is equivalent to rescaling of the width and length with no fundamental change in geometrical shape. Clearly, the mouthpiece must be at the fixed end $x = 0$, and this requires $\varepsilon \geq 0$, so that the mouthpiece is small rather than extremely large. We met this profile [Eq. (15.1)] in a slightly different guise in Chapter 14 where, with a negative rather than a positive value of $\varepsilon$, it served as a model for the flaring bell of a brass instrument. We discussed the behavior of these Bessel horns in detail in Section 8.8 and showed that for $\varepsilon \geq 0$ the acoustic pressure in a horn extending to $x = 0$ has the form

$$
p (x) = A x^{(1 - \varepsilon) / 2} J_{- (1 - \varepsilon) / 2} (k x),
\tag{15.2}
$$

where $J_v(z)$ is a Bessel function of order v and $k = \omega/c$ as usual. Since the bore is essentially open at x = L, neglecting radiation impedance, the normal modes occur at frequencies $\omega_n$ given by

$$
J_{- (1 - \varepsilon) / 2} \left(\frac{\omega L}{c}\right) = 0.
\tag{15.3}
$$

This verifies formally that, for a given positive flare exponent $\varepsilon$, the mode frequencies $\omega_n$ simply scale inversely with length $L$. No other horn shape has this property.

The mode frequencies derived from Eq. (15.3) correspond to impedance maxima at the mouthpiece, as is readily appreciated from the fact that the flow must vanish at x = 0, while the pressure does not vanish. The horn can therefore be driven by a pressure-controlled reed of the type discussed in Chapter 13.

The solutions of Eq. (15.3) follow from the properties of Bessel functions and, as Benade (1959) shows, there are three potential candidates for musically useful horns. If $\varepsilon = 0$, the horn becomes cylindrical and the mode series is 1, 3, 5.... Strictly speaking, the cylinder must be infinitely long to satisfy our assumption that the point $x = 0$ is included, but the result is still correct for the input impedance maxima of a finite cylinder. If $\varepsilon = 2$, the horn is conical and the mode series is 1, 2, 3.... Finally, if $\varepsilon$ is a little greater than 7, the mode series is very nearly 1, $(1\frac{1}{2})$, 2, $(2\frac{1}{2})$, 3.... The half-integral values are not exact but the integral values could form the basis of a musical horn, though the large flare rate would lead to practical difficulties.

We are left with the conclusion that useful bore profiles for reed- or lip-driven instruments using finger holes should approximate fairly closely to cylinders or cones, and this is indeed what is found in practice. For lip-driven instruments with finger holes, such as cornetts, serpents, and ophicleides, the bore is in all cases conical, leading to an instrument with a complete harmonic <!-- page: book 396 / pdf 407 --> mode series and a true fundamental rather than the pedal note of normal brass instruments. Both cylindrical and conical bores are found in the reed-driven woodwinds, however. Members of the clarinet family, with their ancestor the chalumeau, are all essentially cylindrical and possess an odd-harmonic mode series, despite the small flaring bell at the foot of the instrument. Oboes and bassoons and their ancestors the shawms, on the other hand, are close to conical in bore and possess a complete-harmonic mode series. Saxophones also have conical bores and a complete mode series. No substantial variations from these two basic horn shapes exist among the reed-driven instruments.

To be more quantitative we must now refer to our discussion of the input impedance of cylindrical and conical horns in Chapter 8. From Eqs. (8.23) and (8.33), we saw that the input impedance of a cylinder of length L and area $S = \pi a^2$ and open at its far end is

$$
Z_{\mathrm{IN}} \approx j Z_0 \tan k L^{\prime},
\tag{15.4}
$$

where $Z_0 = \rho c / S$ and $L' \approx L + 0.6a$ is the acoustic length, including the end correction 0.6a at the open mouth. From Eq. (15.4), the maxima of $Z_{IN}$ occur at frequencies $\omega_n$ given by

$$
\omega_n = (n - \frac{1}{2}) \frac{\pi c}{L^{\prime}}.
\tag{15.5}
$$

Those resonances are at 1, 3, 5 ... times the fundamental $\omega_1 = \pi c / 2L'$.

For a cone of geometrical length L with a throat opening of area $S_1$ at a distance $x_1$ from the conical vertex and open at the mouth, Eq. (8.53) similarly gives

$$
Z_{\mathrm{IN}} \approx j Z_1 \frac{\sin k L^{\prime} \sin k \theta_1}{\sin k (L^{\prime} + \theta_1)},
\tag{15.6}
$$

where $k\theta_1 = \tan^{-1}kx_1$, $Z_1 = \rho c / S_1$, and $L' \approx L + 0.6a$ as before. Provided $x_1 \ll L$ and we are dealing with just the first few modes, $\theta_1 \approx x_1$ and $Z_{\mathrm{IN}}$ has its maximum value when the denominator vanishes in Eq. (15.6), that is, for

$$
\omega_n = \frac{n \pi c}{L^{\prime} + x_1}.
\tag{15.7}
$$

To a first approximation, therefore, removal of the tip of the cone to insert the reed or mouthpiece has no effect on the resonant frequencies, which are close to those of the complete cone of length $L' + x_1$. The mode frequencies form a complete harmonic series at 1, 2, 3 ... times the fundamental $\omega_1 = \pi c / (L' + x_1)$.

A more careful calculation shows that the end correction varies slightly with frequency, and of course, our treatment of Eq. (15.6) was not exact. Neither the modes of a cylinder nor a cone are thus in a perfect harmonic relationship. This is a fact of life for all real musical instruments. What we do see from Eqs. (15.5) and (15.7), however, is that the fundamental frequency of a cylindrical instrument of given length is only about half that of a conical instrument of the same physical length. Instruments of the clarinet family thus <!-- page: book 397 / pdf 408 --> play an octave lower than the same sized instruments of the oboe or bassoon families. Bass clarinets are therefore particularly convenient for playing the lower parts of wind-ensemble music. The conical-bore equivalent, the bassoon, must be folded double to bring its 3-meter length within reach of the player's fingers.

Real instruments do not in fact adhere rigidly to cylindrical or conical bores even though this is their basic shape. Most have some sort of flaring bell at the foot, though the oboe d'amore and cor anglais have egg-shaped resonators instead. In addition, there are small variations in bore throughout all instruments to improve intonation or alignment of resonances. Finally, the reeds of conical instruments are clearly not of zero size and some form of mouthpiece is necessary for the cylindrical instruments, involving further departures from idealized geometry. We shall discuss some of these in relation to individual instruments.

## 15.2. Finger Holes

To illustrate the simplest possible situation, consider a cylindrical tube with a single hole as shown in Fig. 15.1. If the hole is closed, then, neglecting the small perturbation caused by the air under the finger, the input impedance at the mouthpiece is

$$
Z = j Z_0 \tan k L^{\prime},
\tag{15.8}
$$

where $Z_0 = \rho c / S$ and $L'$ includes the end correction $\Delta$, which is due to radiation impedance at the open end. Now, we examine the effect of a hole of cross section $S_1$ and acoustic length $l$ placed at a small distance $D$ from the open end of the pipe. At the position of the hole, the admittance presented to the pipe leading to the mouthpiece is

$$
Y = Y_{\text{hole}} + Y_{\text{pipe}} = - j \frac{S_1}{\rho c} \cot k l - j \frac{S}{\rho c} \cot k (D + \Delta),
\tag{15.9}
$$

and, if we suppose that both $l$ and $D$ are small compared with the wavelength, this can be written

$$
Y \approx - \frac{j}{\rho \omega} \bigg(\frac{S_1}{l} + \frac{S}{D + \Delta} \bigg),
\tag{15.10}
$$

![Fig. 15.1](figures/fig-15-01.png)

**Fig. 15.1.** Length relations in a tube with a side hole.

<!-- page: book 398 / pdf 409 -->

or, expressed as an impedance,

$$
Z \approx j \rho \omega \left[ \frac{l (D + \Delta)}{S_1 (D + \Delta) + S l} \right].
\tag{15.11}
$$

Now, a simple continuation of the main tube past the position of the hole by an amount $\Delta'$ would present an impedance

$$
Z \approx \frac{j \rho \omega \Delta^{\prime}}{S},
\tag{15.12}
$$

so that the effective end correction at the position of the hole is

$$
\Delta^{\prime} \approx \frac{S l (D + \Delta)}{S_1 (D + \Delta) + S l}.
\tag{15.13}
$$

The acoustic length of the tube with its open hole is therefore reduced below that of the original tube by an amount

$$
D + \Delta - \Delta^{\prime} = \frac{S_1 (D + \Delta)^2}{S_1 (D + \Delta) + S l}.
\tag{15.14}
$$

Clearly, a reduction in the area $S_1$ of the hole can be compensated, at least at these low frequencies, by an increase in the distance $D$ of the hole from the open end, and conversely (Benade, 1960b). The most we can do in this latter direction is to make the area of the hole equal to that of the pipe, in which case $S_1 = S$ and $l \approx \Delta$. From Eq. (15.14) then, the reduction in acoustic length is about

$$
D + \frac{\Delta^2}{D + 2 \Delta}.
\tag{15.15}
$$

Now, $\Delta$ is about 0.3 times the pipe diameter, and $D$ is necessarily greater than this diameter if we are going to make a row of holes, so that the length reduction given by Eq. (15.15) is very close to $D$ in this case. For smaller finger holes, however, the acoustic length reduction given by Eq. (15.14) is considerably less than $D$. When the frequency is high enough that $D$ is no longer small compared with the wavelength, then we must return to Eq. (15.9) and these simple approximations are no longer valid.

The objective of a system of finger holes in a modern wind instrument is to allow the production of a full chromatic scale throughout the compass of the instrument. We have already seen that there are basically two practical instrument bore shapes: the cone with its mode frequencies forming a complete harmonic series and the cylinder whose modes are in an odd-harmonic relationship. Instruments of the first class have the first and second modes separated by an octave containing 12 semitones, while those of the second class have their lowest 2 modes separated by a twelfth or 20 semitones. The simplest chromatic instrument therefore requires 11 finger holes in the first case and 19 in the second if the chromatic scale is to be simply realized.

<!-- page: book 399 / pdf 410 -->

Woodwind instruments, however, are the product of cultural evolution and their early forms were designed to play simple 7-tone or even 5-tone scales, thus requiring a number of finger holes comfortably less than the 10 available fingers. Various compromise fingerings allowed some of the missing semitones to be produced with moderate accuracy and instruments retained basically this simple form until the eighteenth century.

After that time the increasing use of chromatic harmonies and the adoption of equal temperament demanded that instruments be able to play with equal facility and good intonation in any key, and this led to the insertion of special keys to control extra tone holes to produce these notes. The resulting system, with the right-hand thumb in some cases doing nothing but supporting the instrument while another finger may be responsible for operating as many as five keys, is scarcely logical, but its use is hallowed by tradition, and sensitive composers can exploit the tonal variety that such an arrangement gives while avoiding its mechanical problems.

In this section, we discuss briefly some of the basic principles of fingering systems while leaving details for presentation in relation to particular instruments.

The basic disposition of finger holes in all wind instruments involves three fingers of each hand, omitting the little fingers, the left hand being that closest to the mouthpiece. These six holes provide between them enough flexibility to produce a diatonic major scale of good tuning, as shown in Fig. 15.2. The actual disposition of the semitones varies from one instrument type to another so that the fingerings shown here as F# and C# could perhaps be F# and C#. At the end of the chart are shown two forked fingerings that could give F# and C# if the normal fingerings gave sharps for these notes. Other semitones can be interpolated in a similar way.

More sophisticated schemes then added a hole, or a pair of closely spaced holes, near the foot of the instrument for the right-hand little finger, thus extending the compass downward by two semitones. The left-hand thumb, not generally used to hold the instrument, was also given a hole, and some of the

Fig. 15.2. Typical fingering chart for a wind instrument with six finger holes. Many variants exist, particularly for the semitone steps on F and C. <!-- page: book 400 / pdf 411 --> primary holes were sometimes made double to aid with the semitones. Such a scheme could easily fill out the 12 semitones of a chromatic octave scale.

<table><tr><td rowspan="3">LH</td><td>●</td><td>●</td><td>●</td><td>●</td><td>●</td><td>●</td><td>○</td><td>●</td><td>○</td></tr><tr><td>●</td><td>●</td><td>●</td><td>●</td><td>●</td><td>○</td><td>○</td><td>●</td><td>●</td></tr><tr><td>●</td><td>●</td><td>●</td><td>●</td><td>○</td><td>○</td><td>○</td><td>●</td><td>○</td></tr><tr><td rowspan="4">RH</td><td>●</td><td>●</td><td>●</td><td>○</td><td>○</td><td>○</td><td>○</td><td>●</td><td>○</td></tr><tr><td>●</td><td>●</td><td>○</td><td>○</td><td>○</td><td>○</td><td>○</td><td>○</td><td>○</td></tr><tr><td>●</td><td>○</td><td>○</td><td>○</td><td>○</td><td>○</td><td>○</td><td>●</td><td>○</td></tr><tr><td>D</td><td>E</td><td>F(#)</td><td>G</td><td>A</td><td>B</td><td>C(#)</td><td>F(#)</td><td>C(#)</td></tr></table>

![Fig. 15.2](figures/fig-15-02.png)

**Fig. 15.2.** Typical fingering chart for a wind instrument with six finger holes. Many variants exist, particularly for the semi tone steps on F and C.

In the case of instruments with conical bores overblowing an octave to the second mode, essentially the same fingerings can be used to produce the notes of the upper octave if a means can be found to produce the second rather than the first mode. For capped-reed instruments, such as bagpipe chanters, this is not attempted and a single octave must suffice.

Instruments with a cylindrical bore overblow, if at all, to a second mode that is one and a half octaves, or a musical twelfth, above the fundamental. Early instruments, such as the capped-reed krumhorns or even the chalumeau, which is the ancestor of the clarinet, did not attempt this and kept a compass extended to only a note or two past the octave. The classical clarinet, however, used a small vent hole for the left thumb to reach the upper register and then required two small keys above the normal top hole and several extra keyed holes below the lowest of the normal finger holes to fill in the missing notes and give a complete scale. We defer discussion of these complications until later.

It is easy to appreciate in a general sense the way in which a register hole can aid overblowing to the second mode in a reed instrument, though, as we see later, the real situation is more complex than initially appears. For a cylindrical instrument, all modes have a pressure maximum at the reed. The first mode has a quarter wavelength along the tube, and the second has three quarters of a wavelength, as shown in Fig. 15.3. Thus, if a small hole is opened in the bore at the point R, one-third of the way down from the reed toward the first open hole, it should have no effect on the second mode but should displace and, because of its viscous losses, reduce the Q of the first mode resonance. These effects should encourage preferential sounding of the upper mode. In principle, this mechanism requires a different register hole for each note, but in practice a single register hole can be made to suffice (Benade, 1976).

The principle is the same for a conical instrument except that there is more compromise involved in placing the register hole. The oboe actually has two register holes, one for the lower and one for the higher notes in the second register, while bassoons often have three.

Returning to the simplest 6-hole arrangement shown in Fig. 15.2, let us look briefly at the way in which hole sizes and positions can be calculated once the fingering for the scale has been defined. This is simple in concept, though the details, as set out for example by Benade (1960a) and by Nederveen (1969), are <!-- page: book 401 / pdf 412 --> quite complicated. In fact, all we have to do for the bottom register is to begin with the lowest finger hole of area $S_1$ at a distance $D$ from the foot of the instrument and adjust $S_1$ and $D$ so that the reduction in acoustic length given by Eq. (15.14) is either $12\%$ of the original acoustic length for a whole-tone step or $6\%$ for a semitone. Starting from the position of this hole, with its new end correction, we then use Eq. (15.14) to find an appropriate size and position for the next hole, and so on. The freedom allowed by the existence of two parameters, $S_1$ and $D$, for each hole allows them to be made of convenient size and spacing for the fingers, but this still leaves some freedom in choice of precise values for $S_1$ and $D$. This freedom is used in the first place to adjust the scale in the second register, where $D$ is no longer small compared with the wavelength, and to optimize forked fingerings for interpolated semitones. For instruments with extra keys, this last step can be omitted.

![Fig. 15.3](figures/fig-15-03.png)

**Fig. 15.3.** Positioning of a register hole in a cylindrical instrument, such as the clarinet. The curves show pressure standing waves for the first and second modes of the pipe.

Clearly, the solution of this hole-positioning problem is unlikely to give an exact scale over the whole compass of the instrument and there may be considerable variation between different traditions, particularly for nonkeyed instruments. Tuning deficiencies are generally adjusted by the maker by undercutting certain holes, not necessarily symmetrically, and by making slight enlargements to various sections of the bore. Modern instruments with their independent key work for all semitones have now evolved to standard patterns with little variation from one maker to another, but critical and complex instruments, such as bassoons, still benefit from careful handwork after manufacture.

## 15.3. Impedance Curves

The approach outlined above can give, at best, only a first-order approximation to the design and acoustic behavior of a woodwind instrument, since all that is calculated is the acoustic length, and thus the resonance frequency, for the first one or two modes. What we need to know, however, is a complete impedance curve, as a function of frequency, at some convenient reference point close to the reed—it is not simply the location of the major resonances that is important but also their actual impedance values and their relation to other significant resonances. Armed with this information and an appropriate description of the nonlinear behavior of the reed generator, we can then discover something about the sound-producing properties of the instrument as a whole.

There are two complementary approaches to this problem, experimental and theoretical. In both cases, we must decide on an appropriate point at which to define the impedance and thereby conceptually separate the reed generator from the instrument tube. This point, which is selected more from convenience than from any fundamental consideration, is usually taken to be the place at which the removable part of the reed and mouthpiece is attached, since the instrument below this point remains invariant as reeds and mouth- <!-- page: book 402 / pdf 413 --> pieces are changed. The closer the point is to the actual reed opening, however, the easier the curves are to interpret.

Experimental measurements of this type on many woodwind instruments have been made by Benade (1960b) and Backus (1974), among others. What is required is to measure both the acoustic pressure and acoustic volume flow at the selected point, or rather across a plane through that point. Acoustic pressure presents no problem, since all that is required is a small microphone with an acoustic impedance high enough not to upset the measurements. Acoustic volume flow is more difficult to measure, however, and several approaches have been used. The hot-wire anemometer method (Pratt et al., 1977) described for brass instruments in Chapter 14 could perhaps be used, but is complicated and not very sensitive. A second method uses a solid piston located in the measurement plane and tracked by an appropriate accelerometer or velocity transducer. The third, which is the simplest of all but loses information about the phase of the flow, involves producing and measuring a relatively high acoustic pressure in a closed cavity and using this to drive a proportional flow through a high acoustic resistance. This resistance can be produced by packing a narrow tube with fine wool or, better still, by constructing an annular capillary by centering a solid rod in a narrow metal tube (Backus, 1974). While for complete analysis we require to know both the magnitude and phase of the impedance, a knowledge of its magnitude fortunately suffices for qualitative discussion.

Another elegant method uses two spaced microphones in a tube connecting a noise source to the input of the instrument to give the acoustic impedance directly (Chung and Blaser, 1980). This has been used by Ishibashi and Idogawa (1987), though in a rather different context which we take up in Section 15.4.

Calculations can give similarly detailed information about the variation of input impedance with frequency. The essence of the method is to divide the bore of the instrument into a large number of small lengths, in each of which the geometry is adequately represented by a short length of cone or cylinder. The acoustic impedance coefficients $Z_{ij}$ representing the relationship between the pressures and acoustic volume flows $p_1$, $U_1$ and $p_2$, $U_2$ at the upper and lower ends of such a section are

$$
p_1 = Z_{11} U_1 + Z_{12} U_2,
\tag{15.16}
$$

and

$$
p_2 = Z_{21} U_1 + Z_{22} U_2,
\tag{15.17}
$$

from which we easily derive that if

$$
\left| Z_2 = \frac{p_2}{U_2} \right|
\tag{15.18}
$$

is the acoustic load attached to the end 2, then the impedance

$$
Z_1 = \frac{p_1}{U_1}
\tag{15.19}
$$

<!-- page: book 403 / pdf 414 -->

![Fig. 15.4](figures/fig-15-04.png)

**Fig. 15.4.** Dimension definitions for a side hole in a cylindrical tube.

seen at the entrance to end 1 is

$$
Z_1 = Z_{11} + \frac{Z_{12}^2}{Z_2 - Z_{22}},
\tag{15.20}
$$

where we have used the fact that $Z_{21} = Z_{12}$. The coefficients $Z_{ij}$ all have lossy resistive parts contributed by viscous and thermal effects at the tube walls.

The influence of an open or closed finger hole presents a complication since the topology is then quite different from that of a simple cone. Keefe (1982a, 1982b), however, has shown that an open or a closed hole can be adequately represented by a section of zero geometric length, described by two equations, such as Eqs. (15.16) and (15.17), and inserted in the bore at the position of the hole. Clearly, a different section is required depending upon whether the hole is open or closed. For a circular finger hole of radius b and chimney height t in a tube of radius a, as shown in Fig. 15.4, the equivalent network has the form shown in Fig. 15.5, and the imaginary parts of the series and shunt elements have the forms

$$
Z_{\mathrm{s}} = \left(\frac{\rho c}{\pi a^2}\right) \left(\frac{a}{b}\right)^2 \times \left\{\begin{array}{l l} (- j \cot k t) & \text{(closed)} \\ j k t_e & \text{(open)} \end{array} \right.,
\tag{15.21}
$$

and

$$
\boxed{Z_{\mathrm{a}} = \left(\frac{\rho c}{\pi a^2}\right) \left(\frac{a}{b}\right)^2 \times(- j k t_{\mathrm{a}}) \quad(\text{closed or open}).}
\tag{15.22}
$$

![Fig. 15.5](figures/fig-15-05.png)

**Fig. 15.5.** T-section network representing the acoustic effect of a side hole in a tube.

<!-- page: book 404 / pdf 415 -->

The exact values of $t, t_{\mathrm{e}}$, and $t_{\mathrm{a}}$ relative to the geometrical heights $t_1$ and $t_2$ are rather complicated and depend on whether the hole is open or closed and, if it is open, whether or not there is a key pad or finger poised over it. These impedances also have real parts, contributed by radiation and viscous losses, but these are not easily calculated and must generally be estimated from measurements.

The form of Eq. (15.21) reflects the fact that an open hole behaves like a shunt inertance, as we have already discussed, while a closed hole behaves like a shunt compliance because of its enclosed volume. The series element $Z_{\mathrm{a}}$ on the other hand reflects the effective increase in tube cross section in the vicinity of the hole, whether it is open or closed. Detailed expressions for $t$, $t_{\mathrm{e}}$, and $t_{\mathrm{a}}$ are given by Keefe (1982a).

Armed with this sort of information it is possible, as Plitnik and Strong (1979) showed for the oboe, to start with the radiation impedance at the open end of the instrument and work steadily up the air column toward the reference plane near the reed, using measured bore diameters at each step and inserting appropriate networks at each finger hole, depending on whether it is open or closed. Input impedance curves calculated in this way agree closely with curves measured on the same instrument.

Figure 15.6 shows impedance curves, measured at the face of the reed, for a low note and a high note fingered on the clarinet, a typical, nearly cylindrical instrument, by Backus (1974). For the low note (written $E_3$ ), the resonance peaks are quite close to an odd-harmonic series 1, 3, 5 … based on the first maximum, which itself corresponds to the fundamental of the blown note. This is very much as expected, though we note that only the first few harmonics of the fundamental are really well aligned with the impedance maxima. For the high register note (written $C_6$ ), it is the second impedance peak upon which the note is based. At first sight, there is little to indicate why it is this resonance that is the important one. This is a problem to which we return later, since it is partly a matter of performance technique.

Similarly, Fig. 15.7 shows impedance curves for a low and a high note on the oboe. For the low note $B_3^2$ , the curve shows a complete and nearly harmonic series of resonance peaks, 1, 2, 3, …, as we expect for a nearly conical horn. The lower peaks are asymmetric, which is characteristic of a cone, as we discussed in Chapter 8. The alignment of resonances with the harmonics of a note corresponding to the first peak is reasonable for the first few harmonics, but then it deteriorates. For the high-register fingering $D_6$ , the note is based on the third resonance, which is certainly the most prominent, but there are two significant lower resonances and no peak is aligned with the second harmonic. Again, this presents a problem for understanding.

There is one other aspect of finger-hole acoustic behavior that we should mention here, though its effects become apparent only when we examine the total acoustic spectrum produced by an instrument. This is the acoustic cutoff frequency of the air column, considered as that frequency above which sound <!-- page: book 405 / pdf 416 --> is radiated freely to the environment, rather than being reflected back to produce resonances.

![Fig. 15.6](figures/fig-15-06.png)

**Fig. 15.6.** Measured impedance curves for a low note and a high note fingered on a clarinet. The frequencies of the fundamental and its harmonics for the note sounded with these fingerings are shown at the foot of each graph. Note the shifted first-mode peak in the lower graph (Backus, 1974).

In the case of a brass instrument, as discussed in Chapters 8 and 14, this cutoff behavior is relatively simple and is determined by the mouth diameter and flare rate at the open end of the horn. Below cutoff, the radiation resistance increases as the square of the frequency, giving a treble boost of $6\mathrm{dB}$/octave in the radiated spectrum relative to that inside the instrument, as shown in Fig. 14.6. Above cutoff however, the radiation resistance is constant at $\rho c / S$, <!-- page: book 406 / pdf 417 --> where S is the mouth area, and the upper parts of internal and external spectra are the same. Clearly, the cutoff frequency is likely to have a significant influence on the overall brightness or mellowness of the instrument tone.

![Fig. 15.7](figures/fig-15-07.png)

**Fig. 15.7.** Measured impedance curves for a low note and a high note fingered on an oboe. Note the asymmetric shape of the lower peaks, which is a consequence of the conical bore. The frequencies of the fundamental and its harmonics for the note sounded with these fingerings is shown at the foot of each graph. Note the lower-mode peaks in the lower graph (Backus, 1974).

For an instrument with finger holes, the situation is less simple. The cutoff frequency will, of course, appear on impedance curves measured or calculated as discussed, making itself apparent as a frequency above which there are no <!-- page: book 407 / pdf 418 --> significant impedance peaks. However, as Benade (1960a) has pointed out, we can make some general comments on cutoff frequency without being as explicit as this.

For most notes of a woodwind, the lower finger holes are all open, so that the air column terminates in a lattice of open holes. The internal standing wave in the instrument generally extends well into this region, and much of the acoustic energy is radiated through these holes and through the end of the instrument, rather than simply through the first open hole. We would like to know whether there is a frequency above which this open-hole lattice simply transmits sound rather than reflecting it.

In fact, the open finger holes, as we have already seen, act as inertances, or inductive elements, in shunt with the air column. We therefore have essentially a transmission line with inductive shunt loads along it, the inductances becoming further apart and smaller in size (because the holes are larger) toward the foot of the instrument. In most cases, it is reasonable to approximate this situation with uniformly spaced equal shunt inductances along the whole open-hole part of the instrument. Indeed, this is appropriate also for a conical instrument in which both the bore and the finger holes expand toward the foot. Such a transmission line constitutes a high-pass filter that reflects low frequencies and transmits those above its cutoff. Small finger holes have high inertance and therefore give a low cutoff frequency and mellow tone, while the opposite is true of large holes.

Benade (1976) gives the result

$$
f_{\mathrm{c}} \approx 0.11 c \left(\frac{b}{a}\right) \left(\frac{1}{s l}\right)^{1 / 2}
\tag{15.23}
$$

for the cutoff frequency in hertz of an open tone-hole lattice in a pipe of diameter 2a, each hole having diameter 2b and acoustic length l, and the separation between holes being 2s. For small tone holes, as found on most woodwind instruments, the acoustic length is approximately equal to the physical length plus 1.5 times the hole radius, to account for the internal and external end corrections. His measurements show that musically satisfactory instruments have reasonably constant, or at least smoothly varying, cutoff frequencies within the range 1000–2000 Hz for oboes, 1200–2000 Hz for clarinets, and 300–600 Hz for bassoons.

## 15.4. Reed and Air Column Interaction

In Chapter 13, we discussed the behavior of pressure-controlled reed valves as acoustic generators and divided them into two classes, those blown open by the static pressure and those blown closed. The first class is represented by the lip-blowing mechanism in brass instruments and is characterized by the fact that it can act as an acoustic generator over only a very narrow frequency <!-- page: book 408 / pdf 419 --> range just above the natural frequency of the lips. The second class contains the single-reed generators of clarinets and saxophones and the double reeds of oboes and bassoons and is characterized by a broad frequency range of operation extending from low frequencies up to nearly the resonance frequency of the reed.

The fingered, lip-driven instruments, such as the cornett and serpent, clearly belong to the first family, and, apart from the fact that finger holes rather than valves are used to change the tube resonances, their sound production mechanism and performance techniques are essentially the same as those for normal valve or slide-tuned brass instruments. Their behavior has therefore been covered in the discussion of Chapter 14.

The acoustical behavior of a woodwind reed generator is entirely different from the lip generator, since it can present a negative resistance to a significant number of harmonics of the note being played. Before we consider this complication, however, we should understand the linear behavior.

Figure 15.8 shows the linear system diagram for a reed generator coupled to a pipe. The pipe, with whatever finger-hole openings are specified, is completely determined by its input impedance $Z_{\mathrm{p}}(\omega)$ or, equivalently, by the inverse of this quantity, the input admittance $Y_{\mathrm{p}}(\omega)$. Similarly, for a given blowing pressure $p_0$, the flow through the reed generator is related to the pressure acting on it from inside the mouthpiece as specified by a linear approximation $Y_{\mathrm{r}}(\omega)$ to the admittance at the operating point. Since the reed acts as a generator, the real part of $Y_{\mathrm{r}}$ is negative at the operating frequency, while the real parts of all the other admittances are positive. Finally, we must allow for the fact that the vibration of the reed itself displaces a small volume within the mouthpiece, this displacement being in phase with the pressure inside the mouthpiece at frequencies below the reed resonance, so that the associated admittance $Y_{\mathrm{s}}$ has the character of a slightly lossy compliance.

Now, for a steady oscillation of the system, we must have

$$
Y_{\mathrm{r}} (\omega) + Y_{\mathrm{s}} (\omega) + Y_{\mathrm{p}} (\omega) = 0.
\tag{15.24}
$$

This condition can be split into a relation between the imaginary parts $jB$ of these admittances:

$$
B_{\mathrm{r}} (\omega) + B_{\mathrm{s}} (\omega) + B_{\mathrm{p}} (\omega) = 0,
\tag{15.25}
$$

which serves to determine the allowable oscillation frequencies, and an in-

**Fig. 15.8.** Admittance network for an instrument pipe $Y_{\mathrm{p}}$, the flow through the reed generator $Y_{\mathrm{r}}$, and the motion of the reed $Y_{\mathrm{s}}$.

<!-- page: book 409 / pdf 420 -->

equality relating the real parts $G$,

$$
- G_{\mathrm{r}} (\omega) - G_{\mathrm{s}} (\omega) \geq G_{\mathrm{p}} (\omega),
\tag{15.26}
$$

with the sense that the amplitude of the oscillation at frequency $\omega$ will grow if the inequality is strongly satisfied, decay if it is not satisfied, and remain steady if equality prevails. Equation (15.25) can most easily be satisfied at a frequency close to an impedance maximum or minimum of the resonator, since $B_{\mathrm{p}}(\omega)$ changes sign there and goes through a large range of values. To satisfy Eq. (15.25) we require that $G_{\mathrm{p}}(\omega)$ be very small, corresponding to an impedance maximum with a high Q value. Stable oscillation of large amplitude thus occurs very close to a prominent narrow impedance peak of the resonator.

In the first correction for nonlinearity, we note that, from the discussion in Chapter 13, the large-amplitude average value of $G_{\mathrm{r}}$ is essentially the slope of the line joining two extremes of the pressure fluctuation about the operating point in Fig. 13.2. The value of $-G_{\mathrm{r}}$ therefore decreases as the oscillation amplitude increases, and this amplitude builds up until the inequality in Eq. (15.26) becomes an equality.

Before we consider other aspects of nonlinearity, we can push the linear analysis a little further. From Fig. 13.6(a), the imaginary part $B_{\mathrm{r}}$ of the reed admittance is always positive for a woodwind-type reed below its resonance frequency, and the same is true for the parallel admittance component $B_{\mathrm{s}}$ contributed by reed motion. Equation (16.25) therefore requires that $B_{\mathrm{p}}(\omega)$ should be negative at the operating frequency. Now, $B_{\mathrm{p}}$ behaves essentially like

$$
B_{\mathrm{p}} (\omega) \approx - Y_0 \cot k L,
\tag{15.27}
$$

so that $B_{\mathrm{p}}(\omega)$ goes from negative to positive as $\omega$ increases through an admittance minimum (impedance maximum) for the pipe. This means that the sounding frequency for a woodwind instrument will always be, in this linear approximation, somewhat below the frequency of the impedance peak on which it is operating.

Indeed, we can go a little further and note that, again in this linear approximation, from Fig. 13.5(a) the value of $B_{\mathrm{r}}$ increases when the blowing pressure $p_0$ is increased and also, as it happens, when the lips are relaxed so that the unblown opening of the reed is increased. Both these adjustments, though mainly the second, are made in loud playing, so that there is a tendency for the instrument to play flat unless other effects intervene or other adjustments are made.

When we come to consider nonlinear effects and harmonic generation in more detail, we see that the situation is complicated by the fact that the reed can act as a generator over a wide frequency range, which may include several impedance maxima of the instrument tube for which Eqs. (15.25) and (15.26) can be satisfied. In the linear approximation, this would simply lead to independent oscillation at an appropriate amplitude at each of the frequencies involved and a consequent nonharmonic or multiphonic sound (Backus,

<!-- page: book 410 / pdf 421 -->

1978). Such sounds can indeed be produced on most woodwinds by employing an unconventional fingering so that the instrument impedance maxima are very far from being harmonically related (Bartolozzi, 1981). Even in this nearly linear multiphonic domain, the nonlinearity of the reed flow produces very significant audible effects. Thus, if two modes with frequencies $\omega_1$ and $\omega_2$ respectively are independently excited, the reed nonlinearity will generate components with frequencies $n\omega_1 \pm m\omega_2$ , where n and m are small integers. Low-frequency beats and combination tones, which may be quite strong, are produced and the sound has a chordal character. These playing techniques are used to advantage by some contemporary composers.

In normal playing, however, such effects are unwanted and the desired sound has only harmonic components. Fortunately, it is a feature of the sort of nonlinearity exhibited by musical generators that the oscillations of different pipe modes become rigidly locked together into a precisely harmonic frequency relationship within a few cycles of the fundamental, provided the resonances are not too far from integral frequency relationships (Fletcher, 1978). This mode-locking phenomenon was explored briefly in Chapter 5. Mode locking is enhanced by increased nonlinearity, and the final mode-locked frequency is a compromise between those of the implied fundamentals of the various resonances, the weightings depending on the prominence of each component in the final sound.

These phenomena provide some idea of the complexity of the behavior of a real instrument. As the level of loudness is increased, so are the relative levels of the harmonics of the fundamental, so that upper instrument resonances contribute to a greater extent to determination of the frequency. In all registers of the instrument, nonlinearity is vital in allowing stable production of the tone.

The resonance frequency of the reed may also be an important factor in the production of some notes and in the general tone quality of the instrument, as pointed out by Thompson (1979). The real part of the reed admittance $G_r$ has its maximum negative value just below the reed resonance, as shown in Fig. 13.4(a), and the player is able to vary the frequency of this resonance over a significant range, typically between about 1 and 3 kHz, depending on the instrument. This range is such that the reed resonance can be aligned with a relatively minor peak when playing in the topmost register to produce a stable preferred oscillation. In the lower parts of the upper register, it can be aligned with one of the harmonics of the fundamental to enhance its stability and thus to select the appropriate peak from the choices shown in Figs. 15.6 or 15.7. Once this has been done, the nonlinear coupling between the two modes will lock them into coherence, particularly if there is a maximum in pipe impedance near each of the first few harmonics. The third factor assisting the player in stabilizing the oscillation upon the desired resonance peak is the impedance of the player's mouth and vocal tract. This too can be adjusted to favor the particular resonance involved.

As we discussed in Chapter 8, it is possible to treat the behavior of the air column of a wind instrument by considering, in the time domain, the reflection <!-- page: book 411 / pdf 422 --> of a sharp flow pulse injected at the mouthpiece. The behavior of the air column is then described by the integral equation (8.78). If the reflection coefficient $r(t)$ is known from measurement or calculation, and the flow characteristic of the reed generator is known in the form of Eqs. (13.6) and (13.7), then these equations can be combined and solved numerically on a computer to give the flow and pressure waveforms in the instrument. Schumacher (1981) has done this for the initial transient of the clarinet obtaining good agreement with observation, but the approach has not yet been applied in detail to any other instrument.

Direct measurement of impulse response is possible but difficult. The time and frequency domains are, however, related by a Fourier transform in the case of a linear system, and it is possible to use a frequency-domain measurement of input impedance to deduce the impulse response of the air column of an instrument, provided that phase as well as amplitude is measured. This has been done for the bassoon by Ishibashi and Idogawa (1987), who have shown that small acoustic differences between nominally identical instruments are easily detected and localized to particular parts of the bore. The impulse response is, however, very complex, with superposed reflections from all of the key holes and finger holes, whether open or closed, so that simple interpretation is nearly impossible.

## 15.5. Directionality

The directional characteristics of radiation from woodwind instruments are less simple than those of brass instruments because radiation from the open mouth of the bell is supplemented by radiation from open finger holes. For high harmonics, above the cutoff frequency of the tone hole lattice, which is typically around 1500 Hz for oboes and clarinets and 400 Hz for bassoons (Benade, 1976), the radiation is primarily from the open bell and forms a beam of half-width about $\sin^{-1}(3.8/ka)$ , where a is the bell radius and $k = \omega/c$ . This is just the same as for a brass instrument. For lower harmonics, however, radiation from the finger holes is appreciable and is not limited to the first open hole, since the standing wave generally extends with significant amplitude through the whole air column of the instrument.

Because it is small, each open finger hole acts as an isotropic source. The phase of each source is determined by the internal standing wave, and they must therefore all be exactly in phase or $180^{\circ}$ out of phase, with the sign-change positions separated by about half a wavelength for the harmonic concerned. The source amplitude may vary irregularly from one hole to the next, depending on the shape of the internal standing wave mode.

For the fundamentals of notes in the bottom register, the sources at all the finger holes are in phase. Radiation intensity is then greatest in directions at right angles to the axis of the instrument and is significantly reduced in the direction of the axis, as discussed in Section 7.3 and illustrated in Fig. 7.5(a).

For notes in the second register, or for the upper harmonics of lower notes, <!-- page: book 412 / pdf 423 --> it is necessary to consider the fact that different groups of finger-hole sources have opposite phase. Because the holes are small in diameter relative to the bore, they are shifted from their ideal positions and the result is generally to concentrate the radiated intensity into a conical shell about the axis of the instrument as illustrated in Fig. 7.5(b) and (c). Sometimes this cone may have two lobes directed respectively toward the reed end and bell end of the instrument (Meyer, 1978).

These peculiarities of radiation mean that the sound quality of an instrument can differ appreciably, depending on the position of the listener or microphone, if the environment is nearly anechoic. Fortunately, most listening environments have reflecting surfaces close to the instrument and a moderately strong diffuse reverberant sound field. In these circumstances, the sound quality that is heard is quite close to the spectral balance of the total radiated power, provided the listener is at a reasonable distance from the instrument.

These general principles apply to all reed-driven woodwind instruments. In the sections that follow, we shall examine some of these instruments individually; but, first, we examine a few further principles of performance technique that are common to all reed woodwinds.

## 15.6. Performance Technique

From Fig. 13.2, which shows the static flow characteristic of a reed and, by implication, also the essence of this characteristic at any frequency below the reed resonance, it is clear that the static blowing pressure must be high enough to bring the operating point B into the negative resistance region AC of the curve. If we neglect the acoustic pressure $p$ for the moment, then we can rewrite Eq. (13.5) for the static curve in the form

$$
U = \gamma_2 p_0^{\beta} (p_{\mathrm{e}} - p_0)^{\alpha},
\tag{15.28}
$$

where $p_c$ is the static pressure required to close the reed, $\gamma_2$ is a new constant, and the parameters have the approximate values $\alpha \approx 1$ , $\beta \approx \frac{1}{2}$ . We then find that the lowest operating blowing pressure, corresponding to the point A on the curve, is

$$
p_0^{(\mathrm{A})} = \frac{\beta p_{\mathrm{c}}}{\alpha + \beta} \approx \frac{p_{\mathrm{c}}}{3}.
\tag{15.29}
$$

To give the maximum large-signal gain, the operating point B should be set near the middle of the range AC, implying a blowing pressure $p_0^{(\mathrm{B})}$ equal to about $\frac{2}{3}p_c$ , which is enough to close the reed about two-thirds of the way from its unblown position. If the blowing pressure is significantly greater than $\frac{2}{3}p_c$ , then the reed will tend to close completely at one end of its swing, giving an airflow, and hence a sound, rich in high harmonics and rather harsh. If the blowing pressure is significantly less than $\frac{2}{3}p_c$ , the gain of the generator will be reduced and the flow will be clipped less sharply at the point A.

<!-- page: book 413 / pdf 424 -->

Blowing pressure thus gives some measure of control over loudness, but this is coupled to a change in timbre. A more direct control can be exerted by simply squeezing the reed more nearly closed with the lips. Because of the curve of the mouthpiece lay against which the reed vibrates, this may not change the closing pressure $p_e$ very significantly, but it does reduce greatly the maximum acoustic flow through the reed opening and hence the maximum acoustic amplitude.

Measurements on several clarinet and oboe players show that a nearly constant blowing pressure is used over most of the compass of the instrument, with little change between loud and soft playing. The blowing pressure is around 3 kPa (30 cm water gauge) for clarinets and 4 kPa (40 cm water-gauge) for oboes. There is, however, a small pressure reduction for low notes played softly and a significant increase for very high notes.

We have already mentioned that an adjustment with the lips of the reed resonance frequency is desirable if upper register notes are to be played stably and with good tone. It seems likely that a similar adjustment to the mouth and throat to change vocal tract resonances is even more important (Clinch et al., 1982; Backus, 1985; Johnston et al., 1986). The vocal tract presents a series of impedance minima at the lips, the lowest of which can be adjusted over a range from about 300 Hz to 1 kHz and the second from about 1 to 3 kHz. Stable sounding of a high note is promoted if one of these resonances is aligned with its fundamental, while in the low register the tone quality can be considerably enhanced by aligning a resonance with one of the harmonics of the note. We should perhaps remark, however, that the change in tone quality perceived by the player is probably greater than that heard by the listener, because the vocal tract resonance has a larger effect within the mouth than in the instrument, and the acoustic pressure in the mouth is conducted rather directly to the ear through the bones of the skull.

The subtleties of tone quality permitted by these adjustments are clearly great, and an expert player will exploit all the available adjustments of blowing pressure, reed resonance frequency, and vocal tract resonances to achieve the desired effect.

Finally, we should make some mention of transients, particularly initial transients, in woodwind instrument performance. To sound an isolated note, the player normally places the tongue against the tip of the reed to prevent vibration, increases air pressure in the mouth to normal sounding level, and then removes the tongue. Such a tongued note begins abruptly at nearly its steady level. At the other extreme, the player may compress the lips and apply blowing pressure so that the note begins very softly and then reaches its normal level as lip pressure is relaxed. Other possibilities exist, such as gradual or sudden application of pressure without tonguing or lip contraction, and, of course, one note may simply follow on from its predecessor in a legato fashion.

Our discussion allows us to appreciate the physical phenomena underlying these and other techniques. It is their subtle use by a skilled player that distinguishes music from mere sound.

<!-- page: book 414 / pdf 425 -->

## 15.7. The Clarinet

For various reasons of convenience and relative simplicity, the clarinet has been more extensively studied by acousticians than any of the other woodwinds (Backus, 1961, 1963; Worman, 1971; Wilson and Beavers, 1974; Schumacher, 1978; Stewart and Strong, 1980; Benade and Larson, 1985; Benade and Kouzoupis, 1988; Gilbert et al., 1989). It is essentially an instrument with a cylindrical bore and a single reed and in this form cannot be traced back further than the late seventeenth century, when it was known as the chalumeau. Earlier instruments, whatever their names, seem to have had double reeds.

As we have already discussed in some detail, a cylindrical pipe overblows to the musical twelfth so that if a complete scale over two registers is to be produced, even without chromatic semitones, a large number of finger holes are required. The modern clarinet, as shown in Fig. 15.9, uses a considerable number of keys, both above and below the six normal finger holes, to accomplish this. The clarinet of classical times, as shown in Fig. 15.10, necessarily possessed these extra keys, though not the associated mechanism and chromatic semitone keys (Carse, 1939, pp. 148–175).

The key system of the modern clarinet, as illustrated in Fig. 15.9, shows most of the features used on other woodwinds. There are three basic finger holes closed by the left-hand fingers on the upper part of the instrument, two surrounded by rings and one left bare. The three finger holes for the right hand on the lower part of the instrument are all surrounded by rings. Each ring is normally in a raised position. Pressing a finger to close the hole depresses the ring so that, through a system of axle rods and levers, it can be made to open or close a hole somewhere else on the instrument by use of a softly padded cap. Sometimes the fingering plan may require that two ring keys both open or close a particular complementary hole, but we do not wish the primary holes to interact. Rings allow this, since the motion of a ring by itself has no effect on the hole that it surrounds.

This part of the clarinet mechanism, designed following principles developed for the flute by Theobald Boehm in the mid-nineteenth century, is of relatively recent origin. The other keys on the instrument, clustered for operation by the little fingers of the two hands or by the side of the index finger, simply open and close individual extra holes and are of much greater antiquity in concept. These simple keys provide several holes of normal size, normally closed, above the top finger hole, and several larger holes, normally open, below the lowest finger hole. These tone holes fill the gap between first and second registers and add useful low notes below the basic compass.

The clarinet family has a number of members, extending to low-pitched bass clarinets, and is popular because of its tone, flexibility, and large musical range—two registers cover three octaves and there is a half-octave third register above these—and because the cylindrical tube means that it need be only half as long as a conical instrument of the same pitch. For traditional <!-- page: book 415 / pdf 426 --> reasons, common clarinets are pitched in the key of B♭, which means that a written C sounds a whole tone lower as B♭. To overcome playing difficulties in keys with several sharps, orchestral musicians also have clarinets pitched in A.

![Fig. 15.9](figures/fig-15-09.png)

**Fig. 15.9.** A modern oboe, bassoon, and clarinet.

The clarinet reed, as shown in Figs. 13.3(a) and 15.11, is a flat rectangular piece of cane, thinned toward the tip on the outside. In use, it is clamped against a mouthpiece, generally of plastic, which has a gently curving flattened

<!-- page: book 416 / pdf 427 -->

![Fig. 15.10](figures/fig-15-10.png)

**Fig. 15.10.** Eighteenth century oboe, bassoon, and clarinet.

![Fig. 15.11](figures/fig-15-11.png)

**Fig. 15.11.** Reeds for (a) an oboe, (b) a bassoon, and (c) a clarinet, with (d) a clarinet mouthpiece.

<!-- page: book 417 / pdf 428 -->

side, the lay, in which is a more or less rectangular window extending nearly to the tip of the reed. The curve of the lay on the mouthpiece is vital since it allows the pressure of the player's lip to shorten the freely vibrating part of the reed, thus both raising its natural resonance frequency and decreasing the size of the tip opening. For satisfactory playing, the stiffness of the reed must be carefully matched to the curve of the lay.

The tone of the clarinet, like all reed woodwinds, is rich in harmonics and is characterized in the low (chalumeau) register by an almost complete absence of the second harmonic, as indeed we would expect from the absence of this resonance peak in the input impedance curve of Fig. 15.6(a). The radiated pressure waveform for a typical low note is shown in Fig. 15.12. The second and fourth harmonics are very weak, but all harmonics from the fifth to the sixteenth appear, with the seventeenth and nineteenth missing presumably because of coincidence with impedance minima rather than maxima. The same general pattern occurs for all notes in this register.

![Fig. 15.12](figures/fig-15-12.png)

**Fig. 15.12.** Radiated sound pressure waveform and corresponding spectrum for three notes played on a clarinet (Fletcher, 1976).

<!-- page: book 418 / pdf 429 -->

For a high note in the upper (clarion) register, as shown in Figure 15.12, the second harmonic is quite strong, perhaps because it has been reinforced by reed or vocal-tract resonances, as we discussed previously, but at least partly because of the irregularity of the impedance curve at this frequency. In this upper register, the clarinet has largely lost its characteristic hollow tone.

The bore of the clarinet, while closely cylindrical over most of its length, differs significantly from this simple shape both within the mouthpiece and in the flaring bell at its foot. The bell has a significant effect on the radiation of the lower partials of the sound, particularly for low notes, and, of course, shape variations near the reed affect the tuning of all the notes. Either the perturbation methods discussed in Chapter 8 or direct calculation, as discussed in Section 15.3, can be used to determine the effects of these features (Nederveen, 1969, Chapter 4).

## 15.8. The Oboe

The modern oboe, also shown in Fig. 15.9, is of almost exactly the same length as the clarinet but has a bottom note nearly an octave higher in pitch because of its conical bore. It has a narrow double reed, as shown in Figs. 13.3(b) and 15.11, bound to a cork-jacketed narrow brass tube that is inserted tightly into the upper end of the instrument, continuing the conical bore area moderately accurately to nearly the reed tip.

Instruments of this structure date from remote antiquity and were called by many names. One term covering many instruments from the late middle ages is shawm. In the early seventeenth century, no less than seven sizes of shawms were in popular use, each with six basic finger holes, sometimes a thumb hole, and sometimes one or more extension keys below the bottom finger hole. All overblew to the octave and had essentially identical fingerings (Carse, 1939, pp. 120–147).

The classical oboe of the late eighteenth century, as shown in Fig. 15.10, was essentially a refinement of the earlier shawm, with a narrower reed, better intonation and a less strident tone. The modern oboe differs from this largely by the addition of complicated keyword to extend the range and provide conveniently for well-tuned chromatic semitones.

In the oboe of Fig. 15.9, the six basic finger holes are covered by perforated plates rather than being surrounded by rings as in the clarinet, though oboes are also made with ring-based key systems. The keys between the uppermost finger hole and the reed are not for extra notes, as in the clarinet, but rather comprise two register holes, with semiautomatic coupling, and two extra holes for the convenient playing of trills across the register break. The basic instrument uses only about two-thirds of the total length, but extra open keys are provided, to be closed by the little fingers of either hand, which extend the compass some four semitones below the normal 6-finger range to $\mathrm{B}_3^2$.

<!-- page: book 419 / pdf 430 -->

The conical semiangle for an oboe is small, typically only about $0.75^{\circ}$ , and the effect of the reed staple must be taken into account when discussing impedance curves in detail. Nevertheless, it is clear from Fig. 15.7 that impedance maxima are fairly well aligned with the first few harmonics of the fundamental for notes in the low register. We thus expect the sound output to exhibit a full harmonic spectrum and this is, indeed, what is shown in Fig. 15.13. This feature together with the relative weakness of the fundamental and the higher level of upper harmonics gives the oboe a lighter, brighter sound than that of a clarinet playing the same note. Even in its upper register, the oboe shows a high level of overtone components in its sound.

Relatively less research has been done on the oboe than on the clarinet, and the geometry of its reed makes analysis more difficult. In particular, Bernoulli forces in the narrow reed channel cannot be neglected, and the asymmetry of the resonances of the conical horn adds further complexity. The tuning of an oboe is not particularly stable, and its use as a tuning standard by orchestras is rather for reason of its clear and penetrating tone.

The modern oboe family is not as extensive as the clarinet family, but two other members, exist, the oboe d'amore and the cor anglais. Both are lower pitched than the oboe, the oboe d'amore by 3 semitones and the cor anglais by a fifth (7 semitones), and both have globular rather than simply flaring bells. This latter feature undoubtedly contributes to the mellow tone of these instruments. Both have a relatively long history but have now been brought into close accord with the oboe by use of identical keyword.

![Fig. 15.13](figures/fig-15-13.png)

**Fig. 15.13.** Radiated sound pressure waveform and corresponding spectrum for two notes played on an oboe (Fletcher, 1976).

<!-- page: book 420 / pdf 431 -->

## 15.9. The Bassoon

The bassoon, too, is a conical instrument with a double reed, but its even narrower cone semiangle, (typically $0.5^{\circ}$ ), folded tube, and traditional fingering arrangement give it an identity and sound quite distinct from that of the oboe family (Carse, 1939, pp. 181–209).

As shown in Fig. 15.9, the bassoon has a tube nearly 3 m in length, folded back at about the midpoint and provided with a metal crook or bocal, to which the reed, shown in Fig. 15.11, is attached. The usual six finger holes are all on the descending part of the tube, and early instruments had holes for both thumbs as well. Because of the great length of the tube, the finger holes are bored at a considerable angle through a purposely thickened wall, and this feature probably contributes significantly to the typical bassoon tone quality.

Early bassoons, and their higher pitched relatives, the kortholt and dulcian, had only a few keys in addition to finger and thumb holes, and even the modern bassoon has gained extra keys of only a simple type and mostly for the two thumbs, to provide some of the semitones (though some still use forked fingerings), to open vent keys, or to close keys for low notes that use the long upward extension of the tube.

The spectrum of the bassoon contains a complete range of harmonics, as expected, but the radiated fundamental is weak in the low notes because of the small tube diameter, and the tone is mellow rather than bright because of the relatively low cutoff frequency, typically 300–600 Hz. Lehman (1964) has tentatively identified two formants, a strong one at 440–500 Hz and a weaker one at 1220–1280 Hz, which may perhaps describe the characteristic timbre of the bassoon. Smith and Mercer (1974) associate such formants with the cone angle of the instrument horn.

## 15.10. The Saxophone

In many ways the family of saxophones, developed by Adolph Sax in the mid-nineteenth century, is at the opposite extreme to the bassoon. These instruments, as shown in Fig. 15.14, have a wide conical bore with a flare semiangle of nearly $2^{\circ}$ , a single clarinetlike reed, and a unified logical system of padded keys covering very large holes. The saxophone was designed, rather than having evolved, and the family has soprano, alto, tenor, and baritone members.

As expected, the saxophones all overblow to the octave and produce a spectrum with all harmonics present. The lattice cutoff frequency is relatively high, but the broad bell mouth radiates well, so that there is a strong fundamental component and strong radiation damping for higher partials. The <!-- page: book 421 / pdf 432 --> tone is thus loud and full, though some playing techniques favor a raucous rather than a mellow sound (Benade and Lutgen, 1988).

![Fig. 15.14](figures/fig-15-14.png)

**Fig. 15.14.** A modern saxophone.

## 15.11. Construction Materials

The tube walls influence the behavior of the vibrations of the air column because of the viscous and thermal losses across the boundary layer, as we discussed in Section 8.2. These losses have quite significant effect on the Q-factors of the pipe resonances, and thus on the behavior of the instrument, and vary somewhat in magnitude depending on the smoothness of the surface. Wall materials all have thermal conductivity so much greater than air, however, that there is virtually no difference between them on this score. Roughness effects become significant only when the roughness itself is significant on the scale of the boundary layer thickness, or about 0.1 mm. Most claims for difference in behavior between different wall materials are based, however, upon discussions of mechanical effects. As we shall see, taking all things into account, the acoustical differences between different wall materials are very small, though other factors can enter.

Woodwind instruments, as their name implies, are usually made from <!-- page: book 422 / pdf 433 --> wood, and the qualities that make a suitable timber are easily enumerated. The timber must be compact and hard and it must have a fine and relatively straight grain in order that it may be machined to a smooth polished finish and resist warping and cracking during seasoning and use (Robinson, 1973). Various species of ebony, rosewood, or African blackwood (grenadilla) are common for modern oboes and clarinets, while fruit woods, such as pear or apple, were used for earlier instruments, and stained maple is the normal material for bassoons. More recently, clarinets, and now oboes and even bassoons, have been made with heavy polymer materials instead of wood, initially in cheaper instruments but now often in the more expensive models as well.

While the mechanical virtues and aesthetic appeal of these different materials are easily evaluated, the same is not true of their acoustical properties. Makers and players claim to detect clear and consistent tonal differences between otherwise similar instruments made from different materials, but physical analysis suggests that these claims may be illusory. This does not mean that wall material never has any effect, and indeed demonstrations by Miller (1909) long ago showed that the thin walls of metal pipes of square cross section can vibrate with appreciable amplitude and have a very large effect on the stability and timbre of the sound. The situation is, however, quite different for the relatively thick-walled cylindrical tubes of conventional woodwinds.

It is easy to see why this is so. The physical quantity causing wall vibration is the acoustic pressure in the standing wave of the air column. This can couple to a vibration mode of the pipe walls only if there is reasonably close agreement between the resonance frequency of the wall mode and one of the harmonics of the air-column vibration and if the symmetry of the wall mode is such that the coupling coefficient does not vanish. It is quite easy to satisfy these conditions for a pipe of rectangular cross section, for the local breathing mode in which the pipe cross section tends from a square to a circle can have an arbitrarily low frequency if the walls are thin.

The case of a pipe of circular cross section is entirely different, for the breathing mode involves an actual increase in the local radius of the tube, rather than a simple shape deformation, and therefore has a very high resonance frequency. This is true even for thin metal tubes, and the audible modes that can be excited by tapping the tube wall are in fact distortional modes in which the pipe cross section becomes elliptical. These could conceivably be excited in a thin metal tube in the vicinity of a finger hole, where the bore, and thus the pressure distribution, loses its circular symmetry, but for typical wooden instruments the excitation coupling is small and the mode frequency very high.

Thus, while it is possible that the construction material has a very minor effect on tone quality, this effect is certainly so small in the woodwinds that it is completely outweighed by variations in bore dimensions, finger-hole shape, and most particularly, reed characteristics.

Only in a thin metal instrument, such as the saxophone (or the occasional obsolete metal clarinet), is the situation likely to be different, and even here <!-- page: book 423 / pdf 434 --> the wall vibration near a large open finger hole is affected much more by wall thickness than by the nature of the metal, unless one goes to something extreme, such as aluminum with its very low density or lead with its extremely high internal damping. As with wooden instruments, particular metals are favored for metal instruments largely on the basis of workability, durability, and appearance. Since cost is also important and large instruments, such as saxophones, use a great deal of metal, the usual choice is to use a metal, such as brass or occasionally nickel silver (a copper-nickel alloy), chosen for its strength and workability, and then to apply a thin plating of silver or gold or a layer of thin lacquer.

The discussion can be quantified for the strictly circular part of the bore by considering the relative compliances associated with expansion of the bore under pressure and with compression of the air in the tube. The ratio is about 0.001 for even a quite thin-walled tube, so that the compliance of the walls has virtually no effect upon the internal air modes and direct radiation from wall vibration is very small (Backus, 1964). Even rigid walls do, however, affect the damping of the air modes, and indeed this wall damping predominates over radiation damping except at very high frequencies. Details of wood grain and smoothness can affect the exact damping coefficient, but generally the difference between one material and another is small compared with the effects of sharp edges on finger holes, soft key pads, or even finger tips.

Reeds, are, of course, quite another matter, but the whole evolution of reed-driven woodwinds has relied upon the characteristics of thin, scraped natural cane, and few synthetic materials approach it in properties, although a few fiber-reinforced polymers are now being developed that are moderately satisfactory. The reed is, in any case, a short-lived creation, generally made by the player for his or her own use, adjusted by scraping with a knife, and discarded after not many hours of playing. Only for clarinets and saxophones with their simple flat reeds has it proved possible to manufacture reliable cane reeds with various grades of hardness and otherwise reproducible properties. Certainly, an analysis of desirable physical parameters can be made, but this would take us into too much detail for our present purposes.

## References

- Backus, J. (1961). Vibrations of the reed and air column in the clarinet. J. Acoust. Soc. Am. 33, 806–809.

- Backus, J. (1963). Small-vibration theory of the clarinet. J. Acoust. Soc. Am. 35, 305–313.

- Backus, J. (1964). Effect of wall material on the steady-state tone quality of woodwind instruments, J. Acoust. Soc. Am. 36, 1881–1887.

- Backus, J. (1974). Input impedance curves for the reed woodwind instruments. J. Acoust. Soc. Am. 56, 1266–1279.

- Backus, J. (1978). Multiphonic tones in the woodwind instruments. J. Acoust. Soc. Am. 63, 591–599.

<!-- page: book 424 / pdf 435 -->

- Backus, J. (1985). The effect of the player's vocal tract on woodwind instrument tone. J. Acoust. Soc. Am. 78, 17–20.

- Baines, A. (1967). “Woodwind Instruments and their History.” Faber and Faber, London.

- Bartolozzi, B. (1981). “New Sounds for Woodwinds,” 2nd ed. Oxford Univ. Press, London.

- Benade, A.H. (1959). On woodwind instrument bores. J. Acoust. Soc. Am. 31, 137-146.

- Benade, A.H. (1960a). On the mathematical theory of woodwind finger holes. J. Acoust. Soc. Am. 32, 1591–1608.

- Benade, A.H. (1960b). The physics of woodwinds. Scientific American 203(4), 145–154.

- Benade, A.H. (1976). “Fundamentals of Musical Acoustics,” pp. 430–504. Oxford Univ. Press, London and New York.

- Benade, A.H. (1986). Woodwinds: the evolutionary path since 1700, Proc. 12th Intl. Congress Acoustics, Toronto.

- Benade, A.H., and Kouzoupis, S.N. (1988). The clarinet spectrum: Theory and experiment. J. Acoust. Soc. Am. 83, 292–304.

- Benade, A.H., and Larson, C.O. (1985). Requirements and techniques for measuring the musical spectrum of the clarinet. J. Acoust. Soc. Am. 78, 1475–1498.

- Benade, A.H., and Lutgen, S.J. (1988). The saxophone spectrum. J. Acoust. Soc. Am. 83, 1900–1907.

- Carse, A. (1939). “Musical Wind Instruments.” Macmillan, London. Reprinted by DaCapo Press, New York, 1965.

- Chung, J.V., and Blaser, D.A. (1980). Transfer function method of measuring in-duct acoustic properties: I. Theory; II. Experiment. J. Acoust. Soc. Am. 68, 907–913 and 914–921.

- Clinch, P.G., Troup, G.J., and Harris, L. (1982). The importance of vocal tract resonance in clarinet and saxophone performance—A preliminary account. Acustica 50, 280–284.

- Fletcher, N.H. (1976). "Physics and Music." Heinemann, Melbourne.

- Fletcher, N.H. (1978). Mode locking in nonlinearly excited inharmonic musical oscillators. J. Acoust. Soc. Am. 64, 1566–1569.

- Gilbert, J., Kergomard, J., and Ngoya, E. (1989). Calculation of the steady-state oscillations of a clarinet using the harmonic balance technique. J. Acoust. Soc. Am. 86, 35–41.

- Ishibashi, M., and Idogawa, T. (1987). Input impulse response of the bassoon. J. Acoust. Soc. Jpn. E8, 139–144.

- Johnston, R., Clinch, P.G., and Troup, G.J. (1986). The role of vocal tract resonance in clarinet playing. Acoustics Australia 14, 67–69.

- Keefe, D.H. (1982a). Theory of the single woodwind tone hole. J. Acoust. Soc. Am. 72, 676–687.

- Keefe, D.H. (1982b). Experiments on the single woodwind tone hole. J. Acoust. Soc. Am. 72, 688–699.

- Lehman, P.R. (1964). Harmonic structure of the tone of the bassoon. J. Acoust. Soc. Am. 36, 1649–1653.

- Meyer, J. (1978). “Acoustics and the Performance of Music,” pp. 153–160. Verlag Das Musikinstrument, Frankfurt am Main.

- Miller, D.C. (1909). The influence of the material of wind-instruments on the tone quality. Science 29, 161–171.

<!-- page: book 425 / pdf 436 -->

- Nederveen, C.J. (1969). “Acoustical Aspects of Woodwind Instruments.” Frits Knuf, Amsterdam.

- Plitnik, G.R. and Strong, W.J. (1979). Numerical method for calculating input impedances of the oboe. J. Acoust. Soc. Am. 65, 816–825.

- Pratt, R.L., Elliott, S.J., and Bowsher, J.M. (1977). The measurement of the acoustic impedance of brass instruments. Acustica 38, 236–245.

- Robinson, T. (1973). "The Amateur Wind Instrument Maker." John Murray, London.

- Schumacher, R.T. (1978). Self-sustained oscillations of the clarinet: An integral equation approach. Acustica 40, 298–309.

- Schumacher, R.T. (1981). Ab initio calculations of the oscillations of a clarinet. Acustica 48, 71–85.

- Smith, R.A., and Mercer, D.M.A., (1974). Possible causes of woodwind tone colour, J. Sound Vibr. 32, 347–358.

- Stewart, S.E., and Strong, W.J. (1980). Functional model of a simplified clarinet. J. Acoust. Soc. Am. 68, 109–120.

- Thompson, S.C. (1979). The effect of the reed resonance on woodwind tone production. J. Acoust. Soc. Am. 66, 1299–1307.

- Wilson, T.A., and Beavers, G.S. (1974). Operating modes of the clarinet. J. Acoust. Soc. Am. 56, 653–658.

- Worman, W.E. (1971). Self-sustained nonlinear oscillations of medium amplitude in clarinet-like systems. Ph.D. Thesis, Case Western Reserve University, Cleveland, Ohio.
