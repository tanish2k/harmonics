---
chapter: 14
title: "Lip-Driven Brass Instruments"
part: 4
book_pages: 365-393
pdf_pages: 376-404
stage: 2-transcribed
source_sha256: b784c3251102bead11f39a30a506441eb8833bd00c4e4b3628c22d60d9833675
generated_by: uv run harmonics-ingest assemble (edit pages/*.md, not this file)
---

<!-- page: book 365 / pdf 376 -->

# Chapter 14. Lip-Driven Brass Instruments

Lip-driven wind instruments have a very long history, dating back to those made from hollow plant stems, sea shells, and animal horns (Carse, 1939; Baines, 1966); even metal trumpets roughly similar to those of the present day existed as long ago as Roman times. It is not our purpose to go extensively into the history of the development of these instruments or even to describe the large variety of forms in contemporary use. Rather, we shall concentrate on general principles and simply mention examples as they arise.

## 14.1. Historical Development of Brass Instruments

Early instruments usually had a more or less conical bore, as dictated by their origin in sea shells or animal horns, and were generally not over about half a meter in length. This yielded a fundamental in the high male vocal range around 300 Hz, and limited the repertoire to single notes or bugle calls using the first two or three more-or-less harmonically related modes. Exceptions arise in the case of instruments derived from plant stems, which are much more nearly cylindrical. An example is the didjeridu of the Australian aborigines (Fletcher, 1983), which is simply a hollowed small tree trunk 1 to 2 m long and 30 to 50 mm in internal diameter. The fundamental, played as a rhythmic drone, has a frequency around 60 Hz in typical cases, and only one upper mode is accessible, though the sound is enriched by a variety of performance techniques.

The development of these early instruments took two different paths in medieval times, both aimed at producing more flexible melodic possibilities. The small conical instruments were provided with side holes, similar to those found in the woodwinds, to allow production of notes in between the modes of the complete horn. Small cupped mouthpieces were developed to help with tone production and playing comfort, and the structure of the instrument was refined by making it from wood or metal, rather than relying on natural shapes. Sometimes two gouged wooden half-horns of semicircular section, bound together with leather, were used, though other construction methods <!-- page: book 366 / pdf 377 --> were also common. Among instruments of this type that survived in refined form through the baroque period were the cornett, usually about half a meter long and slightly curved to reflect its historical origin as an animal horn, and the serpent, a bass instrument curved to the shape of an S to make playing and carrying possible. These instruments are illustrated in Fig. 14.1. In the nineteenth century, many other variants were developed, lip-blown (Russian) bassoons, for example, and, particularly as mechanical keys began to make this practical for larger instruments, ophicleides and various keyed metal bugles for brass band use. The common construction material for these was a combination of drawn and rolled-and-soldered brass tubing. While the baroque instruments are now being recreated and used in increasing numbers, most of the later developments survive only as museum curiosities. The general principles of this chapter apply to all these instruments, though we shall defer discussion of finger holes until the chapter on woodwind instruments.

![Fig. 14.1](figures/fig-14-01.png)

**Fig. 14.1.** Some lip-blown instruments, such as the cornett (a) and the serpent (b) (to a different scale), have a conical bore and finger holes very much like those used in woodwind instruments. They are not in modern use, but modern replicas are often used in the performance of old music.

The other line of development was to increase greatly the length of the instrument and to narrow its bore so that the closely spaced upper modes became available for melodic use. Early military trumpets and bugles went some way in this direction using modes from the third to the sixth to produce familiar musical signals for camp life. Ceremonial trumpets used a greater mode range for their fanfares, and the coiled natural horns had available to them modes up to about the sixteenth and were thus able to produce an octave of complete diatonic scale, which, because of their considerable length, lay at a musically useful pitch.

The lower modes of these instruments were still playable, of course, but <!-- page: book 367 / pdf 378 --> produced notes quite widely separated in pitch. One of the earliest and most successful means developed to fill in these gaps was the slide mechanism of the medieval sackbut, the forerunner of the modern trombone, which increases the length of the narrow cylindrical part of the bore in a continuously variable manner. Most other instruments in current use, however, make use of mechanical valves, three to five in number, to switch extra lengths of tubing into the bore of the instrument. There are some problems and complexities associated with this mechanism, to which we return later, but at least the concept is simple.

It is to a discussion of the general principles underlying these long-horn, lip-driven instruments that most of the present chapter is devoted. The story falls naturally into three parts: the passive linear theory underlying the shaping of the horn flare and the associated mouthpiece to provide appropriately related resonance frequencies and impedances, the active nonlinear interaction between the lip generator and the air column, and the relation of these matters to the performance technique adopted by the player.

## 14.2. Horn Profiles

With the exception of a few instruments, such as the Swiss alphorn and the obsolete keyed bugles we mentioned previously, it is unusual to make a long horn entirely conical in shape. The bore deformations involved in curving such a long horn into a manageable form remove the basic simplicity associated with a simple cone, and the structural advantages of using nearly cylindrical tubing for much of the length of the instrument are very considerable. If the flaring part of the horn extends over a reasonable fraction of the total length, for example around one third, then there is still enough geometrical flexibility to allow the frequencies of all the modes to be adjusted to essentially any value desired. Quite apart from the structural simplicity of cylindrical tubing, its use is essential for the slide part of an instrument such as the trombone, and its use nearer to the mouthpiece enables the player of a horn or trumpet to insert extra lengths of tubing, if desired, to tune the instrument to different pitches.

A reasonable approximation to the shape of many brass instruments, particularly those from several centuries ago, is given by a cylindrical tube connected to a more-or-less conically expanding section of comparable length and terminated at the open end by a short section of more rapid flare. The proportions and flare angles of these sections vary quite widely from one instrument to another, with the more gently toned instruments typically having as much as two-thirds of their length conical (and thus having a small cone angle), while the more brightly toned trumpets and trombones have a shorter expanding section and a more pronounced flare at the bell. These proportions are, however, only one of the factors influencing tone quality (Bate, 1966; Morley-Pegge, 1960).

From our discussion in Section 8.9, we saw that such compound horns do <!-- page: book 368 / pdf 379 --> not have a simple mode distribution, though the series of input impedance maxima is more-or-less harmonic, as shown in Fig. 8.18. This lack of simplicity leads us to proceed immediately to more complex but more realistic horn profiles.

![Fig. 14.2](figures/fig-14-02.png)

**Fig. 14.2.** A family of Bessel horns given by the formula $a = b(x + x_0)^{-\gamma}$, with $x_0$ and $b$ adjusted to give the same throat and mouth diameters in each case. The parameter is the flare constant $\gamma$.

A closer approximation to the shape of a real brass instrument is given by the so-called Bessel horn, which we discussed in Chapter 8. If we take the mouth of the horn to be located at a position $x_0$ , then we can write Eq. (8.58), giving the relation between bore radius a and the distance x from the mouth of the horn, as

$$
a = b (x + x_0)^{- \gamma},
\tag{14.1}
$$

where b and $x_0$ are chosen to give the correct radii at the small and large ends and $\gamma$ defines the rate of flare, as shown in Fig. 14.2. Benade (1976, p. 409) has shown that a good approximation to the frequencies $f_n$ of the impedance maxima at the throat of such a horn is given by

$$
f_n \approx \left[ \frac{c}{4 (l + x_0)} \right] \{(2 n - 1) + \beta[ \gamma(\gamma + 1) ]^{1 / 2} \},
\tag{14.2}
$$

where c is the speed of sound, l is the length of the horn, and $\beta$ is a parameter equal to about 0.6 for $\gamma < 0.8$ and 0.7 for $\gamma > 0.8$ . This shows that, to a good approximation, the resonances of a horn with $\gamma = 1$ are given by the harmonic relation

$$
f_n \approx \frac{n c}{2 (l + x_0)}.
\tag{14.3}
$$

If $\gamma = 0$ and $x_0 = 0$, then we have the odd-harmonic result for a cylinder [Eq. (14.1)], but for other values of $\gamma$ there is no simple harmonic relation between the mode frequencies.

<!-- page: book 369 / pdf 380 -->

Such a Bessel horn can fit with very little geometric or acoustic mismatch onto a cylindrical tube of appropriate radius, provided the joint is at a distance x far enough from the mouth that the flare angle, which has the value

$$
- \frac{d a}{d x} = \frac{\gamma a}{x + x_0},
\tag{14.4}
$$

is very small. For a typical brass instrument, $x_0$ is less than 10 cm and the required radius a is about 5 mm, so that the angle is less than half a degree at 50 cm from the mouth.

While some brass instruments have Bessel-like flare constants not far from unity, instruments of the trumpet and trombone families typically have $\gamma$ closer to 0.7 (Young, 1960), so that they flare more abruptly at the mouth, as shown in Fig. 14.2. Such horns can fit even more smoothly onto cylindrical tubing, but they require shape adjustment to tune the resonances, as is indeed true for any such compound horn (Young, 1960; Kent, 1961; Cardwell, 1970; Pyle, 1975). Adjustment of the shape is usually carried out in the course of design to produce a mode series approximating $(0.7,2,3,4,\ldots)f_0$. The first resonance is very much out of alignment, produces a very weak sound, and is not used in playing. Good players can, however, use the nonlinear effects we shall discuss later in this chapter to produce a pedal note at frequency $f_0$ by relying upon cooperation with the harmonically related higher resonances.

## 14.3. Mouthpieces

Before devoting further effort to this problem, however, we must introduce the effects of another important structural element in the complete instrument, the mouthpiece cup. The size of the cup follows roughly that of the instrument as a whole, a feature that we might expect on general grounds. Details of shape vary with the traditional style of the instrument, and to a much smaller extent with the preference of individual players, but all mouthpieces have the general design shown in Fig. 14.3. The player's lips press against the smooth surface of the cup, giving them comfortable support, and the cup itself communicates with the instrument proper through a constricted passage considerably narrower than the main bore of the instrument.

Experience shows that both the cup volume and the diameter of the constricted passage have significant effects upon the performance of a given <!-- page: book 370 / pdf 381 --> mouthpiece, with the shape being a much less important variable. As we shall see, it is not so much the cup volume and constriction diameter separately but rather a combination of the two that is important.

![Fig. 14.3](figures/fig-14-03.png)

**Fig. 14.3.** Mouthpieces for (a) a trumpet and (b) a horn.

![Fig. 14.4](figures/fig-14-04.png)

**Fig. 14.4.** The linear system diagram for a mouthpiece connected to a brass instrument. Except for a small reactive component (the end correction), the radiation impedance can be taken to be nearly zero.

Figure 14.4(a) shows a system diagram of the whole instrument, while Figure 14.4(b) gives a little more detail. The volume V of the cup presents an acoustic compliance

$$
C = \frac{V}{\rho c^2},
\tag{14.5}
$$

where $\rho$ is the density and $c$ the velocity of sound in air. The constriction behaves as a series inertance:

$$
L = \frac{\rho l_{\mathrm{c}}}{S_{\mathrm{c}}},
\tag{14.6}
$$

where $l_{\mathrm{c}}$ is the length and $S_{\mathrm{c}}$ the cross-sectional area of the construction. There is an additional dissipative element $R$ in series with this inertance representing viscous and thermal losses. The instrument horn is represented by the two-port impedance $Z_{ij}$, and finally the radiation impedance at the open end of the horn can be reasonably set equal to zero, since most of the losses are those to the walls of the horn.

To gain an appreciation of the behavior of this system, we calculate the input impedance $Z_{IN}$ for a mouthpiece coupled to a simple cylindrical tube of length l and cross section S. From Eq. (8.25), the input impedance presented by the pipe to the mouthpiece is

$$
Z_{\mathrm{p}} = j Z_0 \tan k l,
\tag{14.7}
$$

where the characteristic impedance of the pipe is

$$
Z_0 = \frac{\rho c}{S},
\tag{14.8}
$$

<!-- page: book 371 / pdf 382 -->

and we can include wall losses by writing

$$
k = \frac{\omega}{c} - j \alpha .
\tag{14.9}
$$

To a reasonable approximation, the attenuation coefficient $\alpha$ for waves in the tube is given from Eq. (8.15) as

$$
\alpha \approx 2 \times 10^{- 5} \left(\frac{\omega}{S}\right)^{1 / 2}.
\tag{14.10}
$$

It is now quite easy to evaluate the input impedance $Z_{\mathrm{IN}}$ presented to the lips of the player, and we find

$$
Z_{\mathrm{IN}} = \frac{R + Z_{\mathrm{p}} + j \omega L}{1 - \omega^2 L C + j \omega C (R + Z_{\mathrm{p}})}.
\tag{14.11}
$$

We can dissect this expression graphically as shown in Fig. 14.5. Figure 14.5(a) gives the calculated input impedance for the tube alone (by setting $V = 0$ and $l_{\mathrm{c}} = 0$); Fig. 14.5(b) gives the input impedance for the mouthpiece alone (by setting $l = 0$) when loaded by the characteristic (resistive) tube impedance $Z_0$; and Fig. 14.5(c) gives the input impedance for the assembled instrument. The tube shows the expected series of impedance maxima, declining in amplitude with increasing frequency because of increasing wall losses. The mouthpiece in isolation behaves like an internally excited Helmholtz resonator with a peak driving-point impedance at the normal resonance frequency

$$
\omega_0 = (L C)^{- 1 / 2}
\tag{14.12}
$$

and a height and half-width determined by the magnitude of the loss coefficient $R$ (here $Z_0$) in series with its radiation resistance, which is not present in the combined system. The combined response shows influences from both these components, with pipe resonances that lie near the mouthpiece resonance being emphasized. The mouthpiece response is widened now, not by its own radiation resistance, but by the losses in the tube.

Because the lip generator is a pressure-controlled system that functions best when working into a very high impedance, we can see that it is important to match the mouthpiece to the instrument so that the mouthpiece resonance emphasizes impedance peaks in the major playing range. It is in fact the mouthpiece resonance frequency $\omega_0$, determined by Eq. (14.12), that is important, so that we can trade off increased mouth cup volume $V$ (and hence compliance $C$) by increasing the diameter of the constriction and hence decreasing $L$. This is, however, not an exactly balancing trade, since the characteristic impedance of the mouthpiece varies as $(L / C)^{1/2}$, and the ratio of this quantity to the characteristic tube impedance $Z_0 = \rho c / S$ determines the relative importance of the mouthpiece resonance.

The impedance of the mouthpiece also influences, to a small extent, the <!-- page: book 372 / pdf 383 --> tuning of the horn resonances, and so must be taken into account when the complete instrument is being designed (Cardwell, 1970; Backus, 1970). Equally important is the balance of resonance peak heights over the playing range, since easy transition from one resonance to another is essential if the instrument is to be musically flexible. For a careful consideration of this point, account must be taken of the radiation impedance at the flaring mouth of the horn, and this is sensitively dependent upon details of the flare characteristic, as we saw in Chapter 8.

![Fig. 14.5](figures/fig-14-05.png)

**Fig. 14.5.** Calculated input impedance of (a) a cylindrical tube of radius 10 mm and length 2 m; (b) a simple mouthcup of volume $5 \, cm^3$ , choke diameter 3 mm, and choke length 20 mm, loaded by the characteristic impedance of the tube; and (c) the mouthpiece fitted to the tube. The frequency scale is 0–1000 Hz.

Even in the linear domain, it is not possible to neglect the effects of the lip-valve generator on the tuning of the modes of the instrument as played, since the source impedance of the generator has a reactive component, as shown in Chapter 13. From that discussion, and in particular from Fig. 13.6(b), we see that the imaginary part of the lip-valve admittance $Y_{\mathrm{r}}$ is always negative, corresponding to an inductive rather than a compliant or capacitive behavior. For exact resonance and a maximum acoustic pressure in the mouthpiece, the <!-- page: book 373 / pdf 384 --> instrument must present a balancing positive acoustic admittance at the open face of the mouthpiece cup. Now, the admittance of a horn, or indeed of any multimode oscillator, has an imaginary part that rises through zero as the frequency passes through each admittance minimum (or impedance maximum). To fulfill the resonance condition, therefore, the operating frequency must lie a little above the passive resonance frequency of the mode in question. From Fig. 13.6(a), we see that exactly the opposite conclusion would be drawn for the case of a reed valve that is blown shut, as in a woodwind instrument.

Since the operating point for the mode being excited must be to the left of the imaginary axis, we see from Fig. 13.6(b) that all higher modes are also presented with a negative imaginary admittance component, though of smaller magnitude. Their frequencies will therefore be raised also, but by a smaller amount.

The actual shift in mode frequency between an instrument rigidly stopped at the mouth-cup face and one that is blown will depend on the relative magnitudes of instrument and lip impedances. Because of nonlinear effects, the pitch of a well-designed instrument is relatively stable against variations in lip admittance, but the attainable frequency variation provides both a problem for the novice and a subtle performance variable for the experienced player.

## 14.4. Radiation

It is all very well to calculate, as we have done, the internal linear characteristics of the instrument, but these must be extended to encompass the nonlinear domain and to include the radiation efficiency before we can pretend to a reasonable understanding of the instrument as a whole. Before we enter the nonlinear domain, it is worthwhile to point out a few features of the radiation behavior since this can be done within the linear approximation. Suppose that nonlinearities supplement the internal spectrum of each mode, as measured in the mouthpiece or near the throat of the bore, with a wide spectrum of harmonics. Can we say anything about the efficiency with which these harmonics are radiated and, therefore, anything about the brightness of the sound of the instrument?

If R is the resistive part of the radiation impedance at the mouth of the horn, which we take to have radius a, then a reasonable approximation to the detailed behavior shown in Fig. 8.8 is

$$
R \approx \frac{Z_0 (k a)^2}{4} \quad \text{for} \quad k a \leq 2,
$$

and

$$
R \approx Z_0 \quad \text{for} \quad k a \geq 2,
\tag{14.13}
$$

where $k = \omega / c$ and $Z_0 = \rho c / \pi a^2$. Now, for an acoustic particle velocity of rms amplitude $u$ in the horn near its mouth, the rms acoustic flow is $U = \pi a^2 u$, <!-- page: book 374 / pdf 385 --> and the total radiated power is $P = RU^2$, which gives

$$
P \approx \frac{\rho c (\pi a^2 u^2) (k a)^2}{4} \quad \text{for} \quad k a \leq 2,
$$

and

$$
P \approx \rho c (\pi a^2 u^2) \quad \text{for} \quad k a \geq 2.
\tag{14.14}
$$

In Eq. (14.14), the factor $\pi a^2u^2$ simply indicates that the radiated power is proportional to the size of the horn mouth and to the square of the acoustic velocity amplitude, which is what we might expect, but the additional factor $k^2a^2/4$ or $\omega^2a^2/4c^2$ for ka < 2 shows that low frequencies are radiated increasingly inefficiently, the low-frequency cut varying as $\omega^2$, or 6 dB per octave. This general behavior is shown in Fig. 14.6. It is fairly clear from this discussion that, if the horn mouth is narrow so that all important frequencies lie below the transition $\omega a/c = 2$, the output will show a constant treble boost of 6 dB/octave giving a very bright though not very loud sound. On the other hand, if the horn mouth is wide it will radiate more energy and sound louder, but the higher partials may lie above the transition and so not share in the treble boost, giving a consequently less brilliant sound. The frequency for which ka = 2, in this simple model, is called the cutoff frequency.

The shape of the horn, as well as its diameter, can also influence the brightness of the sound. As we saw in Chapter 8, a sharply flaring horn imposes a transmission barrier that is greater for low than for high frequencies. Thus, while a simple conical horn may let waves of all frequencies reach the mouth before being reflected, a more sharply flaring horn will begin to block the low <!-- page: book 375 / pdf 386 --> frequencies some distance before they reach its mouth. Thus, as another general rule, sharply flaring horns will produce a brighter and thinner sound than more nearly conical horns with the same mouth diameter.

![Fig. 14.6](figures/fig-14-06.png)

**Fig. 14.6.** Schematic representation of the relation between the radiated pressure amplitude and the internal pressure amplitude for a wind instrument with cut-off frequency $\omega^{*}$, where $\omega^{*}a / c = 2$, $a$ being the radius of the horn mouth.

Finally, the resonance frequency of the mouthpiece cup and its choke bore, as determined with the face of the cup rigidly covered, has a considerable influence on the distribution of impedance peak heights for the instrument, as we saw before. The allowable variation is limited if the instrument is to remain playable, but if the cup resonance frequency, which can be determined by slapping the mouth of the cup against the palm of the hand, is high because of a small cup size or a large choke bore, then high components will be favored. The opposite is true for a mouthpiece with a low cup frequency.

Again, however, we must remember that so far our discussion is entirely in the linear domain, while the mechanism of harmonic generation is essentially nonlinear. It is not until we consider this nonlinearity in detail that we can gain any real understanding of tonal quality (Benade, 1966).

We can also say something useful about the directional properties of the radiated sound using the results outlined in Chapter 8, and particularly Eq. (8.34), which gives a good approximation to the sound intensity distribution in the region in front of the horn mouth, though failing in the backward half-space. Recapitulating, we see that the radiation intensity at angle $\theta$ away from the axis of a horn with mouth radius $a$ (perhaps not including the outer part of the bell flare) has the form

$$
\left[ \frac{2 J_1 (k a \sin \theta)}{k a \sin \theta} \right]^2,
\tag{14.15}
$$

where $k = \omega / c$ and $J_1$ is a Bessel function of order 1. At low frequencies ($ka \ll 1$), this distribution is nearly independent of the angle $\theta$, but, as the frequency and hence $ka$ increases, the energy is largely concentrated into a primary lobe centered on the horn axis and with an intensity null at an angle $\theta_0$ given by

$$
\sin \theta_0 \approx \frac{3 . 8}{k a}.
\tag{14.16}
$$

Frequencies above about 200/a Hz (with a in meters) are therefore concentrated very substantially in the direction in which the horn of the instrument is pointing, giving a considerable variation in tone quality depending on listening position, unless the room is reverberant enough to diffuse the sound energy effectively through its whole volume (Martin, 1942b; Olson, 1967; Meyer, 1978).

## 14.5. Slides and Valves

The final linear part of the design of the instrument that we need to consider is the means to be used to fill in the spaces between the lower resonances so as to produce a complete range of notes in the lower compass. The natural <!-- page: book 376 / pdf 387 --> horns and trumpets of baroque times did not possess this refinement, except for an extension shank or crook that could be inserted between the mouthpiece and the main instrument to lower the whole pitch and allow it to be played in a different key. Provided the pitch change was not too great, this did not upset the harmonic relationships between the modes, but composers had to recognize that a complete scale was available only in the upper range of the instrument. Such a limitation was not acceptable to later composers, and means had to be devised to overcome it.

![Fig. 14.7](figures/fig-14-07.png)

**Fig. 14.7.** A tenor trombone. Note the considerable length of the cylindrical tube, of which the slide forms a part, and the approximate Bessel-horn shape of the flaring bell.

If we neglect consideration of the pedal note, then the largest gap to be filled is that between the second and third modes—a musical fifth with six extra notes lying within it. We have already noted that the slide of the trombone, or its ancestor the sackbut, provides an elegant solution to this problem, made possible since at least half of the length of this instrument is cylindrical, as shown in Fig. 14.7. Since the frequency ratio of the second and third modes is 2:3, it is necessary for the slide to be able to increase the effective length of the horn by about 50% between its closed and extended positions. Allowing an arm throw of about a meter, this gives a maximum acoustic length of around 3 m for mode 2 and a mode frequency of around 70 Hz, corresponding to about $C_2$ , as the lowest usable normal note on a trombone-type instrument. Below this lie the pedal notes that have more limited use. The normal tenor trombone is built with a range down to about $E_2$ , while the range of the bass trombone, without any supplementary valves, extends down to about $C_2$ . In the upper parts of the range, where the modes are more closely spaced, there will generally be two or more combinations of mode number and slide position for any given note, giving flexibility in playing. The infinitely variable slide position allows precise control of intonation and the easy production of vibrato effects. Its only drawback is the large movement required between notes, which restricts speed of execution and makes a true legato without a gliding tone nearly impossible. Many details of construction and playing for the trombone are given by Bate (1966).

The alternative approach to the problem, used on the majority of brass <!-- page: book 377 / pdf 388 --> instruments, involves a system of valves, operated by the fingers, to insert extra lengths of tubing into the cylindrical part of the horn. If we accept the limitation that each valve should have only 2 positions, then we need at least 3 valves to be used in various combinations to produce the 6 notes needed to fill in the large gap between modes 2 and 3. Most instruments are in fact provided with just 3 valves that nominally lower the pitch by 1, 2, or 3 semitones and thus, in combination, by 4, 5, or 6 semitones as well. The valves of a trumpet are shown clearly in Fig. 14.8, while those of a French horn with its longer tube length are shown in Fig. 14.9.

![Fig. 14.8](figures/fig-14-08.png)

**Fig. 14.8.** A trumpet. Note the three valves, of piston design, which insert extra lengths of tubing into the cylindrical part of the bore.

In fact, there is an arithmetic snag to this scheme. An equal-tempered semitone involves a frequency change of very nearly 6%, so that to lower the <!-- page: book 378 / pdf 389 --> frequency of a note by 1 semitone we must increase the tube length to 1.06 times its initial length. Writing this as $1 + x$, we see that a frequency shift of $n$ semitones requires an increase in tube length by $(1 + x)^n$, which is significantly greater than $1 + nx$. Thus, if the 1, 2, and 3 semitone valves are tuned exactly, semitones 4, 5, and 6 will be too sharp. A compromise must be reached, for example by tuning valve 3 flat, using $1 + 2$ for the 3 semitone shift, and reserving valve 3 for the 4, 5, and 6 semitone shifts. Such compromises are satisfactory for the higher pitched instruments in which the lip resonance can influence the sounding frequency appreciably, but in many of the lower pitched instruments it is common to find a fourth or even a fifth valve to give truer intonation. Details of these and many other features for the French horn are given by Morley-Pegge (1960) and for the trumpet by Bate (1966).

![Fig. 14.9](figures/fig-14-09.png)

**Fig. 14.9.** A French horn. Note the length of tubing involved and the extra sections inserted by the four valves, which in this case are of the French rotary design.

## 14.6. Small-Amplitude Nonlinearity

One of the most important things about the buzzing lip acoustic generator is that it is nonlinear. We discussed this in some detail in Chapter 13, and we now go on to apply this theory to elucidate the behavior of a real lip-excited instrument. We do this first in the nearly linear approximation, which applies for rather gently blown notes, and then in the large-amplitude limit when the nonlinearity is extreme.

The relation between the mouthpiece pressure and the flow through a lip valve is given by Eq. (13.6), an equation that incorporates Bernoulli flow through the lip orifice and also the effect of changes in the size of the lip orifice itself, this latter quantity being described by Eq. (13.7). For any detailed quantitative discussion, it is necessary to go back to these equations. For our present purpose, however, it will be adequate to combine them symbolically and then invert the form so that the flow U into the instrument is expressed in terms of the pressure p inside the mouthpiece by an equation of the form

$$
U = a_1 p + a_2 p^2 + a_3 p^3 + \dots ,
\tag{14.17}
$$

where the quantities $a_n$ are not just numbers but rather operators involving phase shifts that are functions of frequency. To put this properly in the frequency domain, we assume that

$$
p = \sum_n p_n \cos(n \omega t + \phi_n),
\tag{14.18}
$$

with a similar expansion for U. If we consider for the moment just a single flow component U of frequency $\omega$ and extract from the right-hand side of Eq. (14.17) only the resultant that is in phase with U, then we recall from the discussion in Chapter 13 that for a lip reed $a_1 > 0$ in a small region of $\omega$ just above the lip resonance frequency $\omega_r$ , but otherwise $a_1 < 0$ . This means, with regard to the defined direction of the flow U, that the resistive part of the impedance of the lip generator (a valve that is blown open), is negative for $\omega = \omega_r + \delta$ and otherwise positive.

<!-- page: book 379 / pdf 390 -->

Looking now at Eq. (14.17) and the expansion, Eq. (14.18), we can see that the $m$th order term gives rise to expanded terms of the form

$$
p_i p_j \dots p_k \cos[ (i \pm j \pm \dots \pm k) \omega + (\phi_i \pm \phi_j \pm \dots \pm \phi_k) ],
\tag{14.19}
$$

where $i, j, \ldots$ define the harmonics and there are m indices involved, not all necessarily different. If we collect all the terms of frequency $n\omega$ , then we have an expression of the form

$$
U_n = a_{n 1} p_n + \sum_k a_{n 2} p_{n \pm k} p_k + \sum_{j k} a_{n 3} p_{n \pm j \pm k} p_j p_k + \dots ,
\tag{14.20}
$$

and if the blowing frequency $\omega$ is just a little greater than $\omega_{\mathrm{r}}$, then $a_{11} > 0$ and $a_{n1} < 0$ for all $n > 1$. Further, the third-order coefficients $a_{n3}$ are all negative, as again we see from the discussion in Chapter 13.

Now this lip generator is to be coupled to an instrument of input impedance $Z(\omega)$ so that we can write, in an obvious notation,

$$
p_n = Z_n U_n,
\tag{14.21}
$$

and this can be substituted back in Eq. (14.20), the $Z_n$ being the values of the input impedance of the instrument at the set of harmonically related frequencies $n\omega$ .

If we suppose that only the fundamental $n = 1$ is present, then Eq. (14.20) becomes

$$
Z_1^{- 1} p_1 = a_{11} p_1 + a_{13} p_1^3 + \dots ,
\tag{14.22}
$$

and we can neglect the higher terms in the series. This leads to the relation

$$
p_1 \approx \left[ \frac{a_{11} - Z_1^{- 1}}{- a_{13}} \right]^{1 / 2},
\tag{14.23}
$$

from which, since $a_{11} > 0$ , $a_{13} < 0$ , and the real part of $Z_1$ is necessarily positive, we can see that p attains its maximum value when the input impedance Z of the instrument is a maximum. Indeed, the behavior of Z so dominates the situation that oscillation can be maintained only very close to the maximum in Z. We emphasize, however, that this argument is grossly oversimplified by the omission of phase shifts.

Now let us introduce the equation for the second harmonic $n = 2$ and suppose only $p_1$ and $p_2$ are nonzero. Then,

$$
Z_2^{- 1} p_2 = a_{21} p_2 + a_{22} p_1^2 + \dots ,
\tag{14.24}
$$

so that

$$
p_2 \approx \frac{a_{22} p_1^2}{Z_2^{- 1} - a_{21}}.
\tag{14.25}
$$

The potential problem that $Z_2^{-1}=a_{21}$ is averted because these quantities are of opposite sign, but it is clear once again that p has its maximum value if $Z_2$ is a maximum so that the frequency of the second harmonic also coincides closely with an impedance maximum of the instrument.

<!-- page: book 380 / pdf 391 -->

Indeed, if we now consider $p_2$ to be large enough to be worth including in Eq. (14.22), then this equation becomes

$$
Z_1^{- 1} p_1 = a_{11} p_1 + a_{12} p_1 p_2 + a_{13} p_1^3 + \dots ,
\tag{14.26}
$$

so that

$$
p_1 \approx \left[ \frac{a_{11} - Z_1^{- 1}}{- a_{13} + a_{12} a_{22} / (a_{21} - Z_2^{- 1})} \right]^{1 / 2}
\tag{14.27}
$$

which is clearly a generalization of Eq. (14.23). If $Z_1$ is large, then this represents only a small modification of Eq. (14.23). If $Z_1$ is small, however, as in the case of pedal notes, the expression in brackets on the right of Eq. (14.23) may be negative so that there is no real solution for $p_1$. Provided that $Z_2$ is large, the extra terms in the denominator of Eq. (14.27) may be able to reverse this sign change and give a real solution based on $p_1$ and $p_2$ together.

Details of this argument obviously require careful derivation, but it is clear that, for a note to be playable, either its fundamental frequency must coincide with an impedance maximum of the horn or, less satisfactorily, at least one of its low harmonics must coincide with such a resonance.

In the normal situation, the fundamental and several of its harmonics lie close in frequency to prominent horn resonances, so that equations such as Eq. (14.23) and Eq. (14.25) can be derived for the amplitudes of each harmonic. If a particular harmonic does not lie close to an impedance maximum, for example the second harmonic in the low range of an instrument with a cylindrical tube, then it will encounter a small value of the relevant impedance $Z_2$ in Eq. (14.25) and this will give it a very small amplitude. After allowing for this effect, however, we find quite generally within the small-amplitude nonlinear approximation that the amplitude of the nth harmonic varies as the nth power of the amplitude of the fundamental.

The exact frequency at which the note sounds depends upon the lip resonance frequency $\omega_r$ , upon the frequencies and quality factors (Q values) of all the horn resonances lying near harmonics of $\omega_r$ , and upon the general amplitude level as determined by the blowing pressure $p_0$ . The part played by the upper harmonics becomes more important as their amplitudes relative to the fundamental increase at loud playing levels. Calculation of the resulting sounding frequency is, understandably, not a simple matter!

## 14.7. Large-Amplitude Nonlinearity

As the oscillation amplitude is increased by greater blowing pressure, it becomes more and more difficult to solve the set of equations, Eqs. (14.20) and (14.21), or even to determine the coefficients $a_{nj}$ ($j = 1, 2, \ldots$) in Eq. (14.20). All we can say is that the interactions between harmonics, or harmonically driven pipe modes, become stronger and stronger, as the relative amplitudes of high harmonics increase. In the limit of very large amplitudes, however, we can <!-- page: book 381 / pdf 392 --> approach the description in a rather different and more physical way and gain some insight into the behavior. The nonlinear link in the chain is the vibrating lip generator, so let us examine it first.

Our assumption has been that the player's lips move like a simple oscillator with a single resonance frequency, or perhaps it is more accurate to say that they behave like two taut strings moving with opposite phase in their lowest vibration mode with half a wavelength across the mouthpiece width or the lip opening. This has been confirmed by Martin (1942a) for normal playing by viewing the player's lips under stroboscopic illumination through a transparent mouthpiece.

Now, since the quality factor Q (see Eq. (1.42)) of the lip vibrator is effectively very high because of impedance effects from the player's mouth, as discussed in Chapter 13, and because the lips are being driven closed by the mouth-cup pressure at a frequency slightly above their natural resonance, the lip vibration closing velocity lags nearly $90^{\circ}$ in phase behind the mouth-cup pressure. The lip opening therefore goes through its maximum value as the mouth-cup pressure reaches its maximum. The two are nearly in phase. The lip vibration cannot be exactly sinusoidal in the large-amplitude limit because of the confining effects of the cup, so that the lip opening will reach a limiting maximum value at one end and will decrease to zero at the other, no matter how large the mouth-cup pressure amplitude may become. The lips do not spend an appreciable fraction of the cycle in the closed position, however, since large oscillation amplitudes are produced by large blowing pressures, which also increase the average opening between the lips.

The general form expected for the mouth-cup pressure, and measured with real players, can now be appreciated. When the mouth-cup pressure is high, the lips are wide open, but the flow is limited by the reduced pressure drop across them. The positive-going mouth-cup pressure thus tends to saturate. The negative-going mouth-cup pressure, however, encounters nearly closed lips and can fall to a sharp minimum. Such a pressure curve measured in a trombone mouthpiece by Elliott and Bowsher (1982) is shown in Fig. 14.10. The peak amplitude of the pressure variation is nearly 3 kPa, which corresponds to a sound pressure level of nearly 160 dB in the mouthpiece. The positive-going peak is only about 1 kPa above the average level, but even this corresponds to a water-gauge pressure of 10 cm, which is an appreciable fraction of the blowing pressure, as we shall see presently. Very similar waveforms were found for the trumpet by Backus and Hundley (1971).

This discussion can be approximately quantified by using Eq. (13.2) to write the relation between volume flow $U$ and mouthpiece pressure $p$ as

$$
U \approx \gamma x (p_0 - p)^{1 / 2},
\tag{14.28}
$$

where $x$ is the lip opening and $\gamma$ is a constant. If we assume that the instrument is played exactly at resonance, then it presents a simple large acoustic resistance $R$ at the mouthpiece and

$$
p \approx U R.
\tag{14.29}
$$

<!-- page: book 382 / pdf 393 -->

![Fig. 14.10](figures/fig-14-10.png)

**Fig. 14.10.** Mouth-cup pressure and flow velocity curves measured by Elliott and Bowsher (1982) for two notes played on a trombone.

Substituting this into Eq. (14.28), we get an equation quadratic in $U$ with the solution

$$
U \approx \left(\frac{R \gamma^2 x^2}{2}\right) \left[ \left(1 + \frac{4 p_0}{R^2 \gamma^2 x^2}\right)^{1 / 2} - 1 \right].
\tag{14.30}
$$

The behavior can now be understood by examining two extreme cases. If the lip opening $x$ is small and the blowing pressure $p_0$ is large so that $4p_0 \gg R^2\gamma^2 x^2$, then the solution is approximated by

$$
U \approx \gamma x p_0^{1 / 2},
\tag{14.31}
$$

while if the lip opening is large and the blowing pressure moderate so that $4p_0 \ll R^2\gamma^2 x^2$, then

$$
U \approx \frac{p_0}{R} - \frac{p_0^2}{R^3 \gamma^2 x^2}.
\tag{14.32}
$$

Now, the area of the lip opening, represented here by $\gamma x$, is known by <!-- page: book 383 / pdf 394 --> observation to vary nearly sinusoidally with time (Martin, 1942a), so we can write

$$
\gamma x \approx a_0 + a \sin \omega t.
\tag{14.33}
$$

Thus, in the small-excitation limit represented by Eq. (14.31), the flow $U$ into the instrument is

$$
U \approx a_0 p_0^{1 / 2} + a p_0^{1 / 2} \sin \omega t,
\tag{14.34}
$$

and by Eq. (14.29), the mouthpiece pressure p is just R times this quantity. Clearly, U is nearly sinusoidal and its amplitude increases at least with the square root of the blowing pressure $p_0$ , and probably much more steeply, since a increases too.

In the large-excitation case, we must substitute Eq. (14.33) into Eq. (14.32), giving

$$
U \approx \frac{p_0}{R} - \frac{p_0^2 / R^3}{(a_0 + a \sin \omega t)^2}.
\tag{14.35}
$$

Now, $a \approx a_0$, since the lips just close each cycle, so the second term gives a very distorted periodic component. Since $4p_0 \ll R^2a_0^2$ in this limit,

$$
\frac{p_0^2}{a_0^2 R^3} \ll \frac{p_0}{R},
\tag{14.36}
$$

so that $U$ saturates near $p_0 / R$ when $\sin \omega t > 0$. When $\sin \omega t \approx -1$ however, the second term in Eq. (14.35) becomes large and negative and $U$ drops sharply to nearly zero. This is exactly the behavior shown by $U$ and $p$ in Fig. 14.10. For a more careful discussion, we must solve Eq. (14.30) exactly, and, to do justice to a real case, we must recognize that the input impedance is not a simple resistance $R$ but a complex frequency-dependent quantity, as we discuss in Section 14.8.

Once we know the mouth-cup flow waveform, it is a straightforward matter to analyze this into its components in the frequency domain and to apply these as inputs to the impedance function $Z_{IN}$ of the instrument to determine the acoustic pressure in the mouth cup. This pressure or flow can then be translated to the flow at the horn mouth, and a radiation transformation similar to that in Fig. 14.6 can be applied to find the radiated sound intensity and spectrum. Because of phase shifts and high-frequency emphasis, the radiated waveform bears little resemblance to the pressure waveform in the mouthpiece.

## 14.8. Input Impedance Curves

It is clear, from the discussion in Section 14.6 and 14.7, that the alignment of input impedance peaks for a brass instrument is very important for its acoustic response and harmonic generation, quite apart from any question of playing different notes accurately in tune. For this reason, a good deal of effort has been expended to develop accurate means for measuring the acoustic input <!-- page: book 384 / pdf 395 --> impedance curves of brass instruments at the position defined by the entry plane of the mouthpiece (Benade, 1973; Backus, 1976; Pratt et al., 1977; Elliott et al., 1982; Caussé et al., 1984).

Many of the reported studies are concerned largely with the general shape and alignment of resonances, and these do indeed follow the pattern discussed in Sections 14.2 and 14.3, with the horn profile determining the resonance frequencies and the mouthpiece cup the envelope of the impedance maxima. Instruments of good quality have several well-aligned resonances for each note so that the nonlinearity of the lip generator can bring these into cooperative response to produce a rich and stable tone. There is, however, not a great deal of difference between curves for one instrument and another (Pratt et al., 1977), so that the distinctions are very subtle.

Only a few studies report quantitative results, one of these being the work of Pratt et al. (1977), who used a hot-wire anemometer to measure flow velocity directly and a horn-loaded probe microphone to measure pressure. For various reasons, they measured the input impedance at the throat of the mouthpiece rather than at its entry face, so that the effects of the mouth-cup resonance were removed. For 2 trombones with a bore diameter (defined conventionally as the inside diameter of the inner tube of the slide) of 12.7 mm, the first 8 impedance maxima had the characteristics shown in the following table. Note that the frequency of the first impedance maximum is much less than half that of the second, as we have already remarked, while the spacing between the other resonances is close to 63 Hz. The impedance values are given in acoustic megohms ( $10^6$ Pa m $^{-3}$ s), and the characteristic impedance of the bore is about 3.5 MΩ.

<table><tr><td>Resonance number</td><td>1</td><td>2</td><td>3</td><td>4</td><td>5</td><td>6</td><td>7</td><td>8</td></tr><tr><td>Frequency (Hz)</td><td>40</td><td>115</td><td>178</td><td>241</td><td>306</td><td>367</td><td>425</td><td>488</td></tr><tr><td>Impedance (MΩ)</td><td>42</td><td>26</td><td>22</td><td>20</td><td>17</td><td>24</td><td>23</td><td>19</td></tr><tr><td>Q value</td><td>51</td><td>42</td><td>49</td><td>49</td><td>58</td><td>64</td><td>65</td><td>68</td></tr></table>

## 14.9. Transients

As with all musical instruments, the starting transient of brass instrument sound is an important identifying feature. Lip-reed instruments differ from all others by virtue of the fact that the lip generator can operate autonomously, without the assistance of the tube resonances, and indeed it is largely this feature that makes it possible to play reliably the notes in the upper registers.

Luce and Clark (1967) measured the general properties of the initial transient for brass instruments and concluded that there was a distinction in behavior between partials with frequencies respectively below or above the cutoff frequency of the instrument. They found that the relative amplitudes of partials below cutoff all built up together and reached their steady-state values nearly <!-- page: book 385 / pdf 396 --> simultaneously. Partials with frequencies above cutoff, on the other hand, built up in amplitude more slowly and reached their steady states at times that were longer the higher their frequencies lay above cutoff.

Risset and Mathews (1969) reached a similar conclusion both by analysis of instrument sounds and by subsequent synthesis of subjectively matched sounds using a computer. The delayed buildup of higher harmonics that they found did not separate so neatly into different behavior for partials below and above cutoff, but the first three harmonics for a short trumpet note reached their maximum values after only about 20 ms, while harmonics above the fifth took from 40 to 60 ms, with the higher harmonics being longer delayed. They found that this form of transient is a more important subjective clue to the identity of an instrument than is the steady-state spectrum.

A well-conceived graphical method of displaying the evolution of the sound of an instrument during the attack transient by plotting the path of a point on a tristimulus diagram describing the relative intensities of the fundamental, the midfrequency partials, and the high-frequency partials, has been devised by Pollard and Jansson (1982). We discuss this in more detail in Chapter 17 since these authors have applied their method primarily to the sounds of pipe organ ranks.

Regarded in the time domain, the vibrating lip generator sees essentially just the characteristic impedance $Z_0 = \rho c / S$ of the instrument tube when playing of a note begins, and it is not until the return of the first reflection from the open bell that the horn influences the note in any way. The time taken for this return trip is about equal to the period of the first mode, irrespective of the note actually being played, so that for a high-register note the lips may go through many oscillation periods before they receive any help from the horn. No such problem exists in woodwind instruments, or even in the finger-holed lip-reed instruments, because the tube length to the first open hole is short and the first reflection returns to the reed after only at most one cycle time for the note being played.

It would seem easiest, perhaps, to treat this transient problem in the time domain rather than the frequency domain, because of the long delay associated with building up a standing wave in the horn. Conceptually, this is simple, as our previous qualitative discussion indicates, but actual implementation of the description involves a computer simulation based on the equations for pulse propagation, dispersion, and reflection in the horn. Once a program correctly embodying this physics has been written, it is very convenient to be able to explore the effects of different physical parameters without having to make actual operating physical systems.

We shall not go into the details of this here because of the complications of pulse dispersion during travel along the horn. We note, however, that for a well-tuned horn having many harmonically related resonances, the equivalent physical outcome in the time domain is that the reflection phase shifts at the open bell vary with frequency in such a way as to cancel the transit-time <!-- page: book 386 / pdf 397 --> dispersion and generate a coherent reflected pulse at the instrument mouthpiece. This may be one of the major features distinguishing a really good instrument.

Any detailed discussion in the time domain clearly requires knowledge of the impulse response of the instrument. While this impulse response can be obtained by inverse Fourier transformation of the input impedance curve, provided both phase and amplitude are known, it is more satisfying in some ways to measure it directly in the time domain. This has been done for the trombone by Elliott et al. (1982), who showed that various features of the impulse response can be correlated qualitatively with reflections expected from discontinuities in the bore. The pattern is not simple either to measure or interpret, however, and no one appears to have carried a time-domain analysis through to a thorough treatment of the behavior of an instrument.

We have outlined the general method for treating transient behavior in the frequency domain in Chapter 5. Basically, what is involved is to write down the differential equations Eqs. (13.6), (13.9), and (13.7), which describe respectively the flow through the lips, the pressure variation in the mouth, and the lip motion, and to combine these to give the differential equation equivalent to the flow relation of Eq. (14.20) set out previously. Instead of the harmonic expansion of Eq. (14.18) for the pressure, however, we use the form

$$
p (t) = \sum_n p_n \cos(\omega_n t + \phi_n),
\tag{14.37}
$$

where the $\omega_n$ are the frequencies of the horn modes giving maximum input impedance at the lip position. As we have already seen, the frequencies $\omega_n$ usually approximate well to a harmonic series except for $\omega_1$, which lies at too low a frequency. The form of Eq. (14.37) can be regarded as a quasi-Fourier series describing $p$, extended so that it does not necessarily represent a repeating waveform. The amplitudes $p_n$ and phases $\phi_n$ are regarded as quantities that vary slowly with time, so that the actual frequency at which mode $n$ is forced to oscillate is not $\omega_{\mathrm{n}}$ but rather $\omega_n + \dot{\phi}_n$.

To these equations, we finally add the impedance relationship for the horn and mouthpiece, expressed in frequency space:

$$
p (\omega) = Z (\omega) U (\omega).
\tag{14.38}
$$

This equation contains all the complexity of the instrument when measured with steady sinusoidal signals and is simply another representation of the time-domain equation expressing the delay and distortion suffered by a sharp pressure pulse moving from the lips to the open bell and back again.

Calculation in the frequency domain, as in the time domain, involves computer-generated solutions of the equations, but it is straightforward to appreciate in a general way the effects involved. If the blowing pressure $p_0$ is suddenly raised from zero to a steady value, or indeed if some other form of pressure onset is assumed, then the lips begin to vibrate at very nearly their resonant frequency $\omega_r$ . The flow associated with this vibration has com- <!-- page: book 387 / pdf 398 --> ponents at all combination frequencies $(i \pm j \pm \cdots \pm k)\omega_{\mathrm{r}}$ , because of the nonlinearity, together with a continuous spectrum associated with the sudden onset of the vibration.

The horn equation [Eq. (14.38)] can be separated into a large (strictly infinite) number of normal mode equations representing damped linear oscillations at frequencies $\omega_n$, and these are driven both by the spectrum of the flow transient and by the harmonics of the lip frequency $\omega_{\mathrm{r}}$. When the interaction of these horn modes back on the reed is taken into account, we have a system of equations such as Eq. (5.37), one for each horn mode.

The outcome of this excitation is that the modes for which $\omega_n \approx m\omega_r$ grow to a steady amplitude and lock in phase so that

$$
\omega_n + \dot{\phi}_n = m_n (\omega_{\mathrm{r}} + \delta),
\tag{14.39}
$$

where $m_n$ is an integer and $\delta$ is a frequency shift in $\omega_r$. This is nearly always possible if the $\omega_n$ are in a nearly harmonic relationship (Fletcher, 1978), but, if this is not the case or if $\delta$ is too large relative to $\omega_r$, then the modes may split into two or more categories for each of which a mode-locking equation such as Eq. (14.39) applies. The result is a nonharmonic multiphonic sound.

At the same time as the modes supported by the lip valve are building up, the other modes, excited by the initial lip transient at their natural frequencies $\omega_n$ , decay with a time constant characteristic of the losses and stored energy in the horn. The characteristic time for this process is typically around 10 cycles for each of the modes, so that the initial transient extends over something like 10 cycles of the horn fundamental, or 50–100 ms, depending on instrument size. This is just the same conclusion we would have arrived at had we examined the initial transient in the time domain.

## 14.10. Acoustic Spectra

The steady-state and transient characteristics of the acoustic spectra of a variety of brass instruments have been measured by Luce and Clark (1967). It is useful to cite their results directly in summary form.

The duration of the attack transient is typically $50 \pm 20$ ms, independent of the note or the instrument.

The steady-state spectral envelope is characterized by a cutoff frequency below which all radiated spectral components are approximately equal in amplitude or increase gradually with frequency, and above which the amplitude decreases sharply with increasing frequency. The rate of rise below cutoff is typically 2 to 4 dB/octave, and the rate of fall above cutoff 15 to 25 dB/octave.

As the instrument is played more loudly, a greater fraction of the radiated power is contained in the partials near and above cutoff. The slope below cutoff increases and the slope above cutoff decreases as the intensity level is increased.

<!-- page: book 388 / pdf 399 -->

![Fig. 14.11](figures/fig-14-11.png)

**Fig. 14.11.** The spectral envelopes of the trumpet, trombone, and tuba, scaled in frequency as indicated, for mezzoforte playing (Luce and Clark, 1967).

The cutoff frequency is located in about the same part of the range of each instrument, so that their spectral envelopes can be appropriately scaled and superposed as shown in Fig. 14.11.

The spectral behavior of an open French horn is broadly similar to that of the other brass instruments. When the horn is hand stopped, the roll-off rate above cutoff increases to about 30 dB/octave.

## 14.11. Mutes

Mutes are especially effective in brass instruments, since all the sound is radiated from the horn mouth and so can be modified in a simple, consistent way. French horn players, as we have already noted, normally play with one hand inside the horn bell in such a position that its shape can modified to produce particular tuning or tone quality adjustments in the instrument, which is itself designed with this playing technique in mind. Other instruments are normally played with an open bell, but it is possible to insert a conical obstruction in such a way as to partially block it.

As the name implies, one purpose of a mute is to reduce the sound level of the instrument, but this reduction is almost inevitably frequency dependent so that the sound quality is also changed. Mutes of various designs therefore exploit this effect to achieve characteristic sounds that are often quite different from that of the instrument when played normally.

The variety of construction of modern mutes is illustrated by the selection shown in Fig. 14.12. Some fit tightly into the bell of the horn and must therefore have some sort of open tube leading through them, while others have cork spacers that leave an annular gap between the mute and the bell and <!-- page: book 389 / pdf 400 --> generally have no open passage through the mute, though they are usually hollow. It is clear that both types reduce the effective area of the bell opening, which we would expect to reduce the radiated intensity, and also possess resonances associated with their tubes and cavities, which we would expect to modify the shape of the radiated spectrum. A badly designed mute might also affect the tuning of valved instruments.

![Fig. 14.12](figures/fig-14-12.png)

**Fig. 14.12.** Structural details of several commonly used brass instrument mutes. The open mutes fit tightly in the instrument bell, while the closed mutes are supported on cork pads, leaving an annular opening.

Ancell (1960) has measured the acoustic behavior of several mutes applied to a cornet, and these results are typical of similar mutes on other brass instruments. Most of the mutes show an admittance maximum, or Helmholtz resonance, associated with their internal cavity at a frequency in the range 200 to 300 Hz. This resonance causes a broad dip in the radiated spectrum of the instrument in the region of the first and second harmonics over most of its compass and makes the sound thin and reedy, as well as relatively soft.

![Fig. 14.13](figures/fig-14-13.png)

**Fig. 14.13.** Spectral envelopes of the sound of a normal B$_h$ cornet and of the same instrument played with various mutes (Ancell, 1960).

<!-- page: book 390 / pdf 401 -->

All the mutes also have higher resonances, both admittance maxima and minima, associated with standing waves inside their tubes and cavities. These resonances and antiresonances all lie above about 1000 Hz and impart particular tonal qualities to the sound. Some typical spectral envelopes for cornet mutes are shown in Fig. 14.13. The sound radiated by some open-tube mutes can be further modified by the player by moving a hand or cup over the open end while playing, producing a wah-wah effect.

A study of the muted trumpet by Backus (1976) led to similar conclusions.

## 14.12. Performance Technique

We shall not attempt to go into detail about performance technique, but it is useful to consider some of the essentials in order to illustrate the physical principles set out in this chapter.

The first and most obvious thing is that the player must adjust his or her lips to vibrate at a frequency very close to that of the note to be played. This requires considerable muscular tension for high notes on instruments such as the trumpet and a great deal of skilled muscular control, since the high resonances on instruments such as the horn may be separated by only one semitone in pitch or 6% in frequency.

More than this, the player must rely upon the fact that a lip valve, because it is blown open, can be set into oscillation at its resonance frequency by relying on the player's mouth impedance rather than on the resonant impedance of the horn. The reason this is important is that, as we discussed previously, except for the broad mouth-cup resonance, the instrument initially presents only a featureless characteristic impedance $Z_0$ when regarded in the time domain, and it is not until a reflection returns from the open bell that the impedance peaks develop. The round-trip time from the mouthpiece to the bell and back is always one period of the nominal pedal note of the horn, independent of the note being played, so that the lips may have to excite anything up to 16 oscillation cycles unaided and in perfect synchrony before they are stabilized by the returning wave in the horn. Small wonder that French horn players sometimes fluff the beginnings of high notes! The different behavior of the lips and air column during this initial period imposes an attack transient on the sound of the instrument that is one of its principal identifying auditory characteristics (Luce and Clark, 1967).

To control loudness, and indeed to make a sound at all, the player must also control blowing pressure. Figure 13.5(b) shows that the negative real part of the admittance of the lip generator increases with increasing blowing pressure, and this is equivalent to increasing the negative magnitude of the coefficient $a_{11}$ in Eq. (14.20). Because the mean lip opening also increases, the coefficient $a_{13}$ does not increase to the same extent as does $a_{11}$, so that by Eq. (14.23) the amplitude of the fundamental mode $p_1$ also increases. This increase in $p_1$ increases the amplitudes of the harmonics $p_n$ by the nonlinear mechanism <!-- page: book 391 / pdf 402 --> we have discussed, so that as well as increasing in loudness, the sound also has increased harmonic development.

The actual blowing pressures used for brass instruments vary widely with the instrument and the music being played (Bouhuys, 1965). A soft, low-pitched note on the French horn can be produced with an air pressure as low as 3 cm water-gauge (0.3 kPa), while a high note played loudly on the same instrument may require more than 60 cm water-gauge (6 kPa). Trumpet players use even higher blowing pressures, up to 10 kPa, but an upper limit is set by normal diastolic blood pressure in the arteries of the neck, which is not much higher than this. Attempts to play even louder lead to dizziness or even collapse!

The pneumatic power involved in blowing an instrument is simply the product of blowing pressure and volume flow. The pressure can be easily measured by a simple, water-filled U tube connected to a fine plastic tube inserted in the corner of the lips, while the volume flow can be estimated from the length of time a note can be sustained, reckoning that the total vital capacity of the human lungs is 3–5 l. Since loud notes can be sustained for 5 to 10 s, even on the lower instruments, and soft notes for 30 s or more, this gives flow rates in the range $10^{-4}$ to $10^{-3}$ m $^3$ s $^{-1}$ , while blowing pressures range from 0.3 to perhaps 6 kPa, with low pressures being associated with low flow rates. The pneumatic input power range is thus typically from 30 mW to 10 W. Acoustic power output, measured either in a calibrated reverberant room or using multiple microphone positions in an anechoic room, typically ranges from less than 1 mW to a few hundred milliwatts, so that the maximum acoustic efficiency is no more than a few percent, which is reached for loud playing (Bouhuys, 1965). There is some disagreement about efficiencies at lower volume levels, and of course there is considerable variation depending on the skill of the player, but the average efficiency may be as low as 0.1%. It is figures of this magnitude that justify the neglect of radiation losses in comparison with wall losses in many calculations on wind instruments.

One of the more subtle points of performance technique is the extent to which the sound of the instrument can be modified by changing the configuration of the player's mouth. From a system viewpoint, of course, the vibrating lips separate two ducts each of which has its own resonances, so that some interaction is possible and direct measurements by Elliott and Bowsher (1982) show that the oscillating component of pressure in the player's mouth may have an amplitude almost one quarter of that in the instrument mouthpiece. The extent to which the amplitude and spectral formant of these internal oscillations can be altered by the player depends on the relative magnitudes of the instrument impedance and the vocal tract impedance, as we discussed in Chapter 13.

The characteristic impedance $\rho c/S$ of a typical brass instrument is of order $4 \times 10^6$ Pa m $^{-3}$ s, since S is about 1 cm $^2$ , and the resonance peaks are at least a factor 10 higher than this, as we have seen. The characteristic impedance of the vocal tract is only about $10^6$ Pa m $^{-3}$ s because of its larger cross section, <!-- page: book 392 / pdf 403 --> and its lowest resonance is around 500 Hz because of its small length. The resonance quality factors are not high because of the nature of biological tissue, but they do occur in the frequency range of the first few harmonics for most instruments. While vocal tract resonances can have an effect on instrument tone quality, this effect is perhaps less pronounced than believed by the player, because the vibrations of air in the vocal tract are communicated internally to the ears and thus have a prominence not accorded to them by an independent listener.

An extreme example of the effect of vocal tract resonances occurs in the case of primitive instruments such as the didjeridu (Fletcher, 1983), which has a bore cross section of around $10\mathrm{cm}^2$ and no mouthpiece cup. Its characteristic impedance is thus significantly less than that of the player's vocal tract, so that, though the lowest pipe resonance determines the drone pitch, there is a prominent vocal tract resonance that can be varied between about 1.5 and $2.5\mathrm{kHz}$ to provide a strong and clearly audible formant in the radiated sound.

## References

- Ancell, J.E. (1960). Sound pressure spectra of a muted cornet. J. Acoust. Soc. Am. 32, 1101–1104.

- Backus, J. (1977). “The Acoustical Foundations of Music,” 2nd ed., Chap. 12. Norton, New York.

- Backus, J. (1976). Input impedance curves for the brass instruments. J. Acoust. Soc. Am. 60, 470–480.

- Backus, J., and Hundley, T.C. (1971). Harmonic generation in the trumpet. J. Acoust. Soc. Am. 49, 509–519.

- Baines, A. (1966). "European and American Musical Instruments," Viking, New York.

- Bate, P. (1966). "The Trumpet and Trombone". Norton, New York.

- Benade, A.H. (1959). On woodwind instrument bores. J. Acoust. Soc. Am. 31, 137–146.

- Benade, A.H. (1966). Relation of air-column resonances to sound spectra produced by wind instruments. J. Acoust. Soc. Am. 40, 247–249.

- Benade, A.H. (1973). The physics of brasses. Scientific American 229(1), 24–35.

- Benade, A.H. (1976). “Fundamentals of Musical Acoustics,” pp. 391–429. Oxford University Press, New York.

- Benade, A.H., and Gans, D.J. (1968). Sound production in wind instruments. Ann. N.Y. Acad. Sci. 155, 247–263.

- Bouhuys, A. (1965). Sound-power production in wind instruments. J. Acoust. Soc. Am. 37, 453–456.

- Cardwell, W.T. (1970). Cup-mouthpiece wind instruments. U.S. Patent No. 3507181; reprinted in Kent (1977), pp. 205–215.

- Carse, A. (1939). “Musical Wind Instruments.” Macmillan, London. Reprinted by Da Capo Press, New York, 1965.

- Caussé, R., Kergomard, J., and Lurton, X. (1984). Input impedance of brass musical instruments—Comparison between experiment and numerical models. J. Acoust. Soc. Am. 75, 241–254.

- Elliott, S.J., and Bowsher, J.M. (1982). Regeneration in brass wind instruments. J. Sound Vib. 83, 181–217.

<!-- page: book 393 / pdf 404 -->

- Elliott, S.J., Bowsher, J., and Watkinson, P. (1982). Input and transfer response of brass wind instruments. J. Acoust. Soc. Am. 72, 1747–1760.

- Fletcher, N.H. (1978). Mode locking in nonlinearly excited inharmonic musical oscillators. J. Acoust. Soc. Am. 64, 1566–1569.

- Fletcher, N.H. (1983). Acoustics of the Australian didjeridu. Australian Aboriginal Studies 1, 28–37.

- Kent, E.L. (1961). Wind instrument of the cup mouthpiece type. U.S. Patent No. 2987950; reprinted in Kent (1977), “Musical Acoustics: Piano and Wind Instruments.” Dowden, Hutchinson & Ross, Stroudsburg, Pennsylvania pp. 194–204.

- Luce, D., and Clark, M. (1967). Physical correlates of brass-instrument tones. J. Acoust. Soc. Am. 42, 1232–1243.

- Martin, D.W. (1942a). Lip vibrations in a cornet mouthpiece. J. Acoust. Soc. Am. 13, 305–308.

- Martin, D.W. (1942b). Directivity and the acoustic spectra of brass wind instruments. J. Acoust. Soc. Am. 13, 309–313.

- Meyer, J. (1978). “Acoustics and the Performance of Music, pp. 37–49, 75–80, 160–173.” Verlag Das Musikinstrument, Frankfurt am Main.

- Morley-Pegge, E. (1960). "The French Horn." Ernest Benn, London.

- Olson, H.F. (1967). “Music, Physics and Engineering,” pp. 161–171, 235–236. Dover, New York.

- Pollard, H.F., and Jansson, E.V. (1982). A tristimulus method for the specification of musical timbre. Acustica 51, 162–171.

- Pratt, R.L., Elliott, S.J., and Bowsher, J.M. (1977). The measurement of the acoustic impedance of brass instruments. Acustica 38, 236–246.

- Pyle, R.W. (1975). Effective length of horns. J. Acoust. Soc. Am. 57, 1309–1317.

- Risset, J.-C., and Mathews, M.V. (1969). Analysis of musical-instrument tones. Physics Today 22 (2), 23–30.

- Young, F.J. (1960). The natural frequencies of musical horns. Acustica 10, 91–97.
