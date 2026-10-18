# The player: airway and lips (research notes)

Notes for the wind-instrument player model (F&R chapters 13-15). Two research passes on
2026-10-18 collected measured data with sources. Values marked "secondary" come from a paper
that quotes the original. The engine uses the values in the "Used in" column.

## 1. Vocal tract shape (MRI)

| Data | Values | Source | Used in |
|---|---|---|---|
| Neutral tract diameter and two shape modes, 44 sections of 0.396825 cm | Table III: Omega(i), phi1(i), phi2(i) | Story (2005), JASA 117(5) 3231-3254 | `airway::NEUTRAL`, `PHI1`, `PHI2` |
| Measured vowels /i/, /ɑ/, /u/ of the same speaker (2002 scans), 44 sections | Table I areas; section length 0.384, 0.388, 0.445 cm | Story (2008), JASA 123(1) 327-335 (PMC2377017) | `airway::VOWELS` |
| Calculated formants of those vowels (Hz) | /i/ 325, 2139, 2976; /ɑ/ 694, 942, 2948; /u/ 314, 702, 2298 | Story (2008), Table II | test `formants_of_measured_vowels_match_storys_calculation` |

- The 1996 tables (Story, Titze and Hoffman, JASA 100, 537) are behind a paywall. Story's LeTalker
  code has them as data files, but they carry no licence, so they are not in this repository.
- The 2008 table was read through a web extraction tool and checked three ways. Check it against the
  journal PDF before any public use.

## 2. Below the glottis

| Data | Values | Source | Used in |
|---|---|---|---|
| Effective subglottal duct, men | 19.5 cm, radius 9.5 mm, open end, losses 5 x visco-thermal | Hanna et al. (2018), JASA 143(5) 2639-2650 | `SUBGLOTTAL_LENGTH_CM`, `SUBGLOTTAL_RADIUS_CM`, `TISSUE_LOSS_FACTOR` |
| Subglottal resonances, 25 men | Sg1 554, Sg2 1327, Sg3 2179 Hz | Lulich et al. (2012), JASA 132(4) 2592, Table III | test `subglottal_resonances_match_lulich_2012` |
| Lungs as a load | about 2 MPa s/m^3 from 70 Hz; trachea rho c/S about 1 MPa s/m^3 | Fletcher et al. (2006), JASA 119(2) 1205 | not used (open end chosen) |
| Trachea, anatomical | generation 0: l = 10 cm, r = 0.80 cm | Lulich (2006), MIT PhD thesis, Table 2.1 | drawing only |

## 3. Vocal tract impedance seen from the lips (MPa s/m^3)

| Condition | Peaks (Hz / height) | Source | Model |
|---|---|---|---|
| Neutral, glottis closed, 7 men, not playing | 210/3.9, 940/8.3, 2075/12, 3105/11; minima 25, 585, 1415, 2465 Hz | Hanna et al. (2016), JASA 139(5) 2924, Table II | 197/3.75 (fitted), 1152/9.6, 2381/5.4, 3448/9.7 |
| Wall values, men | L_t 1.4e3 kg/m^4, C_t 2.9e-8 m^3/Pa, l 0.17 m, r 10 mm | Hanna et al. (2016), Table III | wall mass 15 kg/m^2, stiffness 3.7e5 Pa/m |
| Trombone players, playing | peak 1 at 200-325 Hz (mean 1.6), peak 2 at 513-985 Hz (mean 1.3); bore peaks 17-26 | Boutin et al. (2015), JASA 137(3) 1195 | 292 Hz / 5.4, 597 Hz / 2.2 (too high) |
| Trombone at the playing frequency | B♭2: R 0.95, X 0.76; B♭3: R 2.6, X 0.98 | Boutin et al., SMAC 2013, Table 1 | about 2.6 + 2.2j near 200 Hz |
| Trumpet players | f1 100-350 Hz, f2 500-1400 Hz; tract 1-10 (a few 10-20); no tuning to the note | Chen, Smith and Wolfe (2012), JASA 131(1) 722 | inside the range |
| Didgeridoo, high tongue | peaks about 1.5, 2.1, 2.8 kHz, 2-10; minima of the sound envelope at tract maxima | Tarnopolsky et al. (2005, Nature 436:39; 2006, JASA 119(2) 1194) | dips near most strong maxima (not a test yet) |

The wall damping (24,000 Pa s/m per unit area) is fitted to the 210 Hz peak height. It is much
larger than Ishizaka et al.'s single-patch values (1000-1600).

## 4. Blowing pressures

| Instrument | Values | Source |
|---|---|---|
| Trumpet, threshold | p0 = K f, K about 4-8 Pa/Hz (three players) | Fletcher and Tarnopolsky (1999), JASA 105(2) 874 |
| Trumpet, playing | C4 2.0/3.9/6.6 kPa, C5 3.3/6.3/13, C6 6.7/11/24 (p/mf/f, one player) | same, Fig. 6 |
| Trombone | B♭2 about 1.4 kPa, F4 about 2.8-3 kPa (mp) | Boutin et al. (2015) |
| Didgeridoo | 0.8-2 kPa, flow 0.1-0.3 L/s | Tarnopolsky et al. (2006) |
| Clarinet | 2.7 kPa (p) to 3.8-4.1 kPa (f), 11 players | Pàmies-Vilà et al. (2018), Front. Psychol. 9:617 |

## 5. Lips

### Playing frequency against the bore resonance (the target)

| Data | Value | Source |
|---|---|---|
| Trumpet, 4 players, 2160 notes, regimes 3-6 | +15.5 cents on average (SD 12.7); all players 8-20 cents | Eveno et al. (2014), Acta Acustica 100(2) 362 |
| Trombone, 10 players | 85 % of samples above the peak, +1.1 % (about +19 cents) | Boutin et al. (2015) |
| Trombone, lipping | about half a semitone up and a tone down around the peak | Boutin, Smith and Wolfe (2020), JASA 147(6) |

### Models

| Model | Key parameters | Result | Source |
|---|---|---|---|
| 2-D swinging and stretching lip | b 7 mm, d 2 mm, hinge (0, 4) mm, Q 3 (0.5 when closed), m = 1.5/((2 pi)^2 f) kg, k = 1.5 f N/m; swept flow included | trumpet modes II-VI: +30, +5, -15, -28, -33 cents | Adachi and Sato (1996), JASA 99(2) 1200 |
| 1-DOF outward, linear stability, artificial lips | b 9-18 mm, h0 0.25-0.7 mm, f 182-237 Hz, Q 6-12, 1/mu 0.04-0.11 m^2/kg | sounding frequency above both lip and bore resonance | Cullen, Gilbert and Campbell (2000), Acta Acustica 86(4) 704 |
| 1-DOF outward on a 18-mode trombone | h0 0.5 mm, W 12 mm, 1/mu 0.11, Q 7 | +68 to +161 cents at threshold | Velut et al. (2017), Acta Acustica 103(1) 132 |
| 2-DOF (outward + inward), linear stability | 167 / 242 Hz, Q 3.68 / 3.6, 1/mu +0.19 / -0.19 m^2/kg, width 7 mm, H 1 mm | crosses the resonance smoothly | Richards (2003), PhD thesis, Edinburgh |

### Real lips

- Mechanical response (trombone players): an outward resonance below the note (Q 1.2-2.4) and a
  weaker inward one above it; every note lies between them (Newton et al. 2008, JASA EL 123(1);
  Newton 2009 thesis).
- High-speed video, trombone: peak open area about 48, 32, 14, 5 mm^2 at B♭1, B♭2, F3, F4; open
  fraction 49-80 % (Bromage et al. 2010, Acta Acustica 96(4) 603).
- Swept flow at B♭2: 180 cm^3/s peak to peak against 400 cm^3/s total (Boutin et al. 2015).

### What the model does with this

- With the lips at 0.8 times the resonance and the airway on, the one-mass lips play modes 2-4 at
  +18, +14 and +11 cents (players +15): test `trumpet_with_the_airway_plays_like_players`.
- The swept flow is in the model (`Valve::swept_area`) and in the threshold. In this one-mass model
  it makes the notes sharper (+41, +30, +22 cents), so the presets leave it at 0.
- Next: a two-mass lip (Richards' parameters as a start), and lip Q nearer the human 1.2-2.4.
