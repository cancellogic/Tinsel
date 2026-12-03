// northern_stars — the brighter stars beyond the zodiac, for the aurora
// yard's look up toward the zenith (user, session 3: "we add Yale bright
// stars, look up to the sky above the mountain tops").
//
// SOURCE: the Yale Bright Star Catalogue, 5th revised edition (Hoffleit &
// Warren, 1991; Yale University Observatory), as distributed by the
// Harvard-Smithsonian CfA Telescope Data Center
// (http://tdc-www.harvard.edu/catalogs/bsc5.html), read from the JSON
// conversion by Bretton Wade (https://github.com/brettonw/YaleBrightStarCatalog,
// MIT License, Copyright (c) 2016 Bretton Wade). Extracted for Tinsel: every
// star of visual magnitude 4.5 or brighter north of declination -15, outside
// the twelve zodiac constellations (zodiac_stars.rs has theirs); J2000 right
// ascension (hours), declination (degrees), visual magnitude, B-V colour
// index; brightest first. The comment gives its constellation, Harvard
// Revised (HR) number and name.

pub struct NStar { pub ra: f32, pub dec: f32, pub mag: f32, pub ci: f32 }

#[allow(clippy::approx_constant)] // magnitudes of 3.14 are starlight, not pi
pub const NORTH: [NStar; 379] = [
    NStar { ra: 14.2610, dec: 19.183, mag: -0.04, ci: 1.23 }, // Boo HR 5340 Arcturus
    NStar { ra: 18.6156, dec: 38.784, mag: 0.03, ci: 0.00 }, // Lyr HR 7001 Vega
    NStar { ra: 5.2782, dec: 45.998, mag: 0.08, ci: 0.80 }, // Aur HR 1708 Capella
    NStar { ra: 5.2423, dec: -8.202, mag: 0.12, ci: -0.03 }, // Ori HR 1713 Rigel
    NStar { ra: 7.6550, dec: 5.225, mag: 0.38, ci: 0.42 }, // CMi HR 2943 Procyon
    NStar { ra: 5.9195, dec: 7.407, mag: 0.50, ci: 1.85 }, // Ori HR 2061 Betelgeuse
    NStar { ra: 19.8464, dec: 8.868, mag: 0.77, ci: 0.22 }, // Aql HR 7557 Altair
    NStar { ra: 20.6905, dec: 45.280, mag: 1.25, ci: 0.09 }, // Cyg HR 7924 Deneb
    NStar { ra: 5.4189, dec: 6.350, mag: 1.64, ci: -0.22 }, // Ori HR 1790 Bellatrix
    NStar { ra: 5.6036, dec: -1.202, mag: 1.70, ci: -0.19 }, // Ori HR 1903 Alnilam
    NStar { ra: 12.9005, dec: 55.960, mag: 1.77, ci: -0.02 }, // UMa HR 4905 Alioth
    NStar { ra: 3.4054, dec: 49.861, mag: 1.79, ci: 0.48 }, // Per HR 1017 Mirfak
    NStar { ra: 11.0621, dec: 61.751, mag: 1.79, ci: 1.07 }, // UMa HR 4301 Dubhe
    NStar { ra: 13.7923, dec: 49.313, mag: 1.86, ci: -0.19 }, // UMa HR 5191 Alkaid
    NStar { ra: 5.9921, dec: 44.947, mag: 1.90, ci: 0.03 }, // Aur HR 2088 Menkalinan
    NStar { ra: 9.4598, dec: -8.659, mag: 1.98, ci: 1.44 }, // Hya HR 3748 Alphard
    NStar { ra: 15.9917, dec: 25.920, mag: 2.00, ci: 0.10 }, // ? HR 5958 
    NStar { ra: 2.5302, dec: 89.264, mag: 2.02, ci: 0.60 }, // UMi HR 424 Polaris
    NStar { ra: 5.6793, dec: -1.943, mag: 2.05, ci: -0.21 }, // Ori HR 1948 Alnitak
    NStar { ra: 0.1398, dec: 29.091, mag: 2.06, ci: -0.11 }, // And HR 15 Alpheratz
    NStar { ra: 1.1622, dec: 35.621, mag: 2.06, ci: 1.58 }, // And HR 337 Mirach
    NStar { ra: 5.7959, dec: -9.670, mag: 2.06, ci: -0.17 }, // Ori HR 2004 Saiph
    NStar { ra: 14.8451, dec: 74.156, mag: 2.08, ci: 1.47 }, // UMi HR 5563 Kochab
    NStar { ra: 17.5822, dec: 12.560, mag: 2.08, ci: 0.15 }, // Oph HR 6556 Rasalhague
    NStar { ra: 3.1361, dec: 40.956, mag: 2.12, ci: -0.05 }, // Per HR 936 Algol
    NStar { ra: 20.3705, dec: 40.257, mag: 2.20, ci: 0.68 }, // Cyg HR 7796 Sadr
    NStar { ra: 0.6751, dec: 56.537, mag: 2.23, ci: 1.17 }, // Cas HR 168 Schedar
    NStar { ra: 5.5334, dec: -0.299, mag: 2.23, ci: -0.22 }, // Ori HR 1852 Mintaka
    NStar { ra: 15.5781, dec: 26.715, mag: 2.23, ci: -0.02 }, // CrB HR 5793 Alphecca
    NStar { ra: 17.9434, dec: 51.489, mag: 2.23, ci: 1.52 }, // Dra HR 6705 Eltanin
    NStar { ra: 2.0650, dec: 42.330, mag: 2.26, ci: 1.37 }, // And HR 603 Almach
    NStar { ra: 0.1530, dec: 59.150, mag: 2.27, ci: 0.34 }, // Cas HR 21 Caph
    NStar { ra: 13.3987, dec: 54.925, mag: 2.27, ci: 0.02 }, // UMa HR 5054 Mizar
    NStar { ra: 11.0307, dec: 56.383, mag: 2.37, ci: -0.02 }, // UMa HR 4295 Merak
    NStar { ra: 21.7364, dec: 9.875, mag: 2.39, ci: 1.53 }, // Peg HR 8308 Enif
    NStar { ra: 23.0629, dec: 28.083, mag: 2.42, ci: 1.67 }, // Peg HR 8775 Scheat
    NStar { ra: 11.8972, dec: 53.695, mag: 2.44, ci: 0.00 }, // UMa HR 4554 Phecda
    NStar { ra: 21.3097, dec: 62.586, mag: 2.44, ci: 0.22 }, // Cep HR 8162 Alderamin
    NStar { ra: 20.7702, dec: 33.970, mag: 2.46, ci: 1.03 }, // Cyg HR 7949 53Eps Cyg
    NStar { ra: 0.9451, dec: 60.717, mag: 2.47, ci: -0.15 }, // Cas HR 264 Navi
    NStar { ra: 23.0794, dec: 15.205, mag: 2.49, ci: -0.04 }, // Peg HR 8781 Markab
    NStar { ra: 3.0380, dec: 4.090, mag: 2.53, ci: 1.64 }, // Cet HR 911 Menkar
    NStar { ra: 16.6193, dec: -10.567, mag: 2.56, ci: 0.02 }, // Oph HR 6175 13Zet Oph
    NStar { ra: 5.9954, dec: 37.213, mag: 2.62, ci: -0.08 }, // Aur HR 2095 Mahasim
    NStar { ra: 15.7378, dec: 6.426, mag: 2.65, ci: 1.17 }, // Ser HR 5854 Unukalhai
    NStar { ra: 1.4303, dec: 60.235, mag: 2.68, ci: 0.13 }, // Cas HR 403 Ruchbah
    NStar { ra: 13.9114, dec: 18.398, mag: 2.68, ci: 0.58 }, // Boo HR 5235 Muphrid
    NStar { ra: 4.9499, dec: 33.166, mag: 2.69, ci: 1.53 }, // Aur HR 1577 Kabdhilinan
    NStar { ra: 14.7498, dec: 27.074, mag: 2.70, ci: 0.97 }, // Boo HR 5506 Izar
    NStar { ra: 19.7710, dec: 10.613, mag: 2.72, ci: 1.52 }, // Aql HR 7525 Tarazed
    NStar { ra: 16.2391, dec: -3.694, mag: 2.74, ci: 1.58 }, // Oph HR 6056 Yed Prior
    NStar { ra: 16.3999, dec: 61.514, mag: 2.74, ci: 0.91 }, // Dra HR 6132 14Eta Dra
    NStar { ra: 5.5906, dec: -5.910, mag: 2.77, ci: -0.24 }, // Ori HR 1899 Nair Al Saif
    NStar { ra: 16.5037, dec: 21.490, mag: 2.77, ci: 0.94 }, // Her HR 6148 Kornephoros
    NStar { ra: 17.7246, dec: 4.567, mag: 2.77, ci: 1.16 }, // Oph HR 6603 Cebalrai
    NStar { ra: 5.1308, dec: -5.086, mag: 2.79, ci: 0.13 }, // Eri HR 1666 Cursa
    NStar { ra: 17.5072, dec: 52.301, mag: 2.79, ci: 0.98 }, // Dra HR 6536 Rastaban
    NStar { ra: 16.6881, dec: 31.603, mag: 2.81, ci: 0.65 }, // Her HR 6212 40Zet Her
    NStar { ra: 0.2206, dec: 15.184, mag: 2.83, ci: -0.23 }, // Peg HR 39 Algenib
    NStar { ra: 3.9022, dec: 31.884, mag: 2.85, ci: 0.12 }, // Per HR 1203 44Zet Per
    NStar { ra: 19.7496, dec: 45.131, mag: 2.87, ci: -0.03 }, // Cyg HR 7528 Al Fawaris
    NStar { ra: 3.9642, dec: 40.010, mag: 2.89, ci: -0.18 }, // Per HR 1220 45Eps Per
    NStar { ra: 7.4525, dec: 8.289, mag: 2.90, ci: -0.09 }, // CMi HR 2845 Gomeisa
    NStar { ra: 12.9338, dec: 38.318, mag: 2.90, ci: -0.12 }, // CVn HR 4915 Chara
    NStar { ra: 3.0799, dec: 53.506, mag: 2.93, ci: 0.70 }, // Per HR 915 23Gam Per
    NStar { ra: 22.7167, dec: 30.221, mag: 2.94, ci: 0.86 }, // Peg HR 8650 Matar
    NStar { ra: 3.9672, dec: -13.509, mag: 2.95, ci: 1.59 }, // Eri HR 1231 Zaurak
    NStar { ra: 5.0328, dec: 43.823, mag: 2.99, ci: 0.54 }, // Aur HR 1605 Haldus
    NStar { ra: 19.0902, dec: 13.863, mag: 2.99, ci: 0.01 }, // Aql HR 7235 Deneb el Okab
    NStar { ra: 2.1591, dec: 34.987, mag: 3.00, ci: 0.14 }, // Tri HR 622 4Bet Tri
    NStar { ra: 3.7154, dec: 47.788, mag: 3.01, ci: -0.13 }, // Per HR 1122 39Del Per
    NStar { ra: 11.1611, dec: 44.499, mag: 3.01, ci: 1.14 }, // UMa HR 4335 52Psi UMa
    NStar { ra: 14.5346, dec: 38.308, mag: 3.03, ci: 0.19 }, // Boo HR 5435 Seginus
    NStar { ra: 2.3224, dec: -2.978, mag: 3.04, ci: 1.42 }, // Cet HR 681 Mira
    NStar { ra: 10.3721, dec: 41.499, mag: 3.05, ci: 1.59 }, // UMa HR 4069 Tania Australis
    NStar { ra: 15.3455, dec: 71.834, mag: 3.05, ci: 0.05 }, // UMi HR 5735 Pherkad
    NStar { ra: 19.2093, dec: 67.662, mag: 3.07, ci: 1.00 }, // Dra HR 7310 Altais
    NStar { ra: 19.5120, dec: 27.960, mag: 3.08, ci: 1.13 }, // Cyg HR 7417 Albireo
    NStar { ra: 8.9232, dec: 5.946, mag: 3.11, ci: 1.00 }, // Hya HR 3547 Hydrobius
    NStar { ra: 9.3509, dec: 34.392, mag: 3.13, ci: 1.55 }, // Lyn HR 3705 40Alp Lyn
    NStar { ra: 8.9868, dec: 48.042, mag: 3.14, ci: 0.19 }, // UMa HR 3569 Talitha
    NStar { ra: 17.2505, dec: 24.839, mag: 3.14, ci: 0.08 }, // Her HR 6410 Sarin
    NStar { ra: 17.2508, dec: 36.809, mag: 3.16, ci: 1.44 }, // Her HR 6418 67Pi Her
    NStar { ra: 5.1086, dec: 41.234, mag: 3.17, ci: -0.18 }, // Aur HR 1641 Hoedus II
    NStar { ra: 9.5476, dec: 51.677, mag: 3.17, ci: 0.46 }, // UMa HR 3775 Sarir
    NStar { ra: 17.1464, dec: 65.715, mag: 3.17, ci: -0.12 }, // Dra HR 6396 Aldhibain
    NStar { ra: 4.8307, dec: 6.961, mag: 3.19, ci: 0.45 }, // Ori HR 1543 Tabit
    NStar { ra: 16.9611, dec: 9.375, mag: 3.20, ci: 1.15 }, // Oph HR 6299 27Kap Oph
    NStar { ra: 21.2156, dec: 30.227, mag: 3.20, ci: 0.99 }, // Cyg HR 8115 64Zet Cyg
    NStar { ra: 23.6558, dec: 77.632, mag: 3.21, ci: 1.03 }, // Cep HR 8974 Errai
    NStar { ra: 20.1884, dec: -0.821, mag: 3.23, ci: -0.07 }, // Aql HR 7710 65The Aql
    NStar { ra: 21.4777, dec: 70.561, mag: 3.23, ci: -0.22 }, // Cep HR 8238 Alfirk
    NStar { ra: 16.3054, dec: -4.692, mag: 3.24, ci: 0.96 }, // Oph HR 6075 Yed Posterior
    NStar { ra: 18.9824, dec: 32.689, mag: 3.24, ci: -0.05 }, // Lyr HR 7178 Sulafat
    NStar { ra: 18.3552, dec: -2.899, mag: 3.26, ci: 0.94 }, // Ser HR 6869 58Eta Ser
    NStar { ra: 0.6555, dec: 30.861, mag: 3.27, ci: 1.28 }, // And HR 165 31Del And
    NStar { ra: 15.4155, dec: 58.966, mag: 3.29, ci: 1.16 }, // Dra HR 5744 Edasich
    NStar { ra: 12.2571, dec: 57.032, mag: 3.31, ci: 0.08 }, // UMa HR 4660 Megrez
    NStar { ra: 17.9838, dec: -9.774, mag: 3.34, ci: 0.99 }, // Oph HR 6698 Sinistra
    NStar { ra: 22.1809, dec: 58.201, mag: 3.35, ci: 1.57 }, // Cep HR 8465 21Zet Cep
    NStar { ra: 5.4079, dec: -2.397, mag: 3.36, ci: -0.17 }, // Ori HR 1788 28Eta Ori
    NStar { ra: 8.5044, dec: 60.718, mag: 3.36, ci: 0.84 }, // UMa HR 3323 Muscida
    NStar { ra: 19.4250, dec: 3.115, mag: 3.36, ci: 0.32 }, // Aql HR 7377 30Del Aql
    NStar { ra: 1.9066, dec: 63.670, mag: 3.38, ci: -0.15 }, // Cas HR 542 Segin
    NStar { ra: 8.7796, dec: 6.419, mag: 3.38, ci: 0.68 }, // Hya HR 3482 11Eps Hya
    NStar { ra: 3.0863, dec: 38.840, mag: 3.39, ci: 1.65 }, // Per HR 921 Gorgonea Tertia
    NStar { ra: 22.6910, dec: 10.831, mag: 3.40, ci: -0.09 }, // Peg HR 8634 Homam
    NStar { ra: 1.8847, dec: 29.579, mag: 3.41, ci: 0.49 }, // Tri HR 544 Mothallah
    NStar { ra: 17.7743, dec: 27.721, mag: 3.42, ci: 0.75 }, // Her HR 6623 86Mu Her
    NStar { ra: 20.7548, dec: 61.839, mag: 3.43, ci: 0.92 }, // Cep HR 7957 3Eta Cep
    NStar { ra: 0.8183, dec: 57.816, mag: 3.44, ci: 0.57 }, // Cas HR 219 Achird
    NStar { ra: 19.1041, dec: -4.883, mag: 3.44, ci: -0.09 }, // Aql HR 7236 Al Thalimain
    NStar { ra: 1.1432, dec: -10.182, mag: 3.45, ci: 1.16 }, // Cet HR 334 Dheneb
    NStar { ra: 10.2849, dec: 42.914, mag: 3.45, ci: 0.03 }, // UMa HR 4033 Tania Borealis
    NStar { ra: 18.8347, dec: 33.363, mag: 3.45, ci: 0.00 }, // Lyr HR 7106 Sheliak
    NStar { ra: 2.7217, dec: 3.236, mag: 3.47, ci: 0.09 }, // Cet HR 804 Kaffaljidhma
    NStar { ra: 15.2584, dec: 33.315, mag: 3.47, ci: 0.95 }, // Boo HR 5681 49Del Boo
    NStar { ra: 19.9793, dec: 19.492, mag: 3.47, ci: 1.57 }, // Sge HR 7635 12Gam Sge
    NStar { ra: 11.3080, dec: 33.094, mag: 3.48, ci: 1.40 }, // UMa HR 4377 Alula Borealis
    NStar { ra: 17.2441, dec: 14.390, mag: 3.48, ci: 1.44 }, // Her HR 6406 Rasalgethi
    NStar { ra: 22.8334, dec: 24.602, mag: 3.48, ci: 0.93 }, // Peg HR 8684 Sadalbari
    NStar { ra: 15.0324, dec: 40.391, mag: 3.50, ci: 0.97 }, // Boo HR 5602 Nekkar
    NStar { ra: 22.8280, dec: 66.201, mag: 3.52, ci: 1.05 }, // Cep HR 8694 32Iot Cep
    NStar { ra: 15.8270, dec: -3.430, mag: 3.53, ci: -0.04 }, // Ser HR 5881 32Mu Ser
    NStar { ra: 16.7149, dec: 38.922, mag: 3.53, ci: 0.92 }, // Her HR 6220 44Eta Her
    NStar { ra: 22.1700, dec: 6.198, mag: 3.53, ci: 0.08 }, // Peg HR 8450 Biham
    NStar { ra: 3.7208, dec: -9.763, mag: 3.54, ci: 0.92 }, // Eri HR 1136 Rana
    NStar { ra: 5.5856, dec: 9.934, mag: 3.54, ci: -0.18 }, // Ori HR 1879 Meissa
    NStar { ra: 5.7826, dec: -14.822, mag: 3.55, ci: 0.10 }, // Lep HR 1998 14Zet Lep
    NStar { ra: 0.3238, dec: -8.824, mag: 3.56, ci: 1.22 }, // Cet HR 74 Deneb Kaitos Schemali
    NStar { ra: 11.3224, dec: -14.779, mag: 3.56, ci: 1.12 }, // Crt HR 4382 12Del Crt
    NStar { ra: 1.6332, dec: 48.628, mag: 3.57, ci: 1.28 }, // And HR 464 Nembus
    NStar { ra: 18.3509, dec: 72.733, mag: 3.57, ci: 0.49 }, // Dra HR 6927 44Chi Dra
    NStar { ra: 14.5305, dec: 30.371, mag: 3.58, ci: 1.30 }, // Boo HR 5429 25Rho Boo
    NStar { ra: 1.4004, dec: -8.183, mag: 3.60, ci: 1.06 }, // Cet HR 402 45The Cet
    NStar { ra: 5.2934, dec: -6.844, mag: 3.60, ci: -0.11 }, // Ori HR 1735 20Tau Ori
    NStar { ra: 9.0604, dec: 47.157, mag: 3.60, ci: 0.00 }, // UMa HR 3594 Talitha Australis
    NStar { ra: 10.1765, dec: -12.354, mag: 3.61, ci: 1.01 }, // Hya HR 3994 41Lam Hya
    NStar { ra: 23.0320, dec: 42.326, mag: 3.62, ci: -0.09 }, // And HR 8762 1Omi And
    NStar { ra: 20.6258, dec: 14.595, mag: 3.63, ci: 0.44 }, // Del HR 7882 Rotanev
    NStar { ra: 14.0731, dec: 64.376, mag: 3.65, ci: -0.05 }, // Dra HR 5291 Thuban
    NStar { ra: 0.6162, dec: 53.897, mag: 3.66, ci: -0.20 }, // Cas HR 153 17Zet Cas
    NStar { ra: 9.5255, dec: 63.062, mag: 3.67, ci: 0.33 }, // UMa HR 3757 23 UMa
    NStar { ra: 15.7698, dec: 15.422, mag: 3.67, ci: 0.06 }, // Ser HR 5867 Chow
    NStar { ra: 15.4638, dec: 29.106, mag: 3.68, ci: 0.28 }, // CrB HR 5747 Nusakan
    NStar { ra: 4.8534, dec: 5.605, mag: 3.69, ci: -0.17 }, // Ori HR 1552 3Pi 4Ori
    NStar { ra: 17.9627, dec: 29.248, mag: 3.70, ci: 0.94 }, // Her HR 6703 92Xi Her
    NStar { ra: 5.9401, dec: -14.168, mag: 3.71, ci: 0.33 }, // Lep HR 2085 16Eta Lep
    NStar { ra: 11.7675, dec: 47.779, mag: 3.71, ci: 1.18 }, // UMa HR 4518 Al Kaphrah
    NStar { ra: 15.8469, dec: 4.478, mag: 3.71, ci: 0.15 }, // Ser HR 5892 37Eps Ser
    NStar { ra: 19.9219, dec: 6.407, mag: 3.71, ci: 0.86 }, // Aql HR 7602 Alshain
    NStar { ra: 4.9042, dec: 2.441, mag: 3.72, ci: -0.18 }, // Ori HR 1567 8Pi 5Ori
    NStar { ra: 5.9921, dec: 54.285, mag: 3.72, ci: 1.00 }, // Aur HR 2077 33Del Aur
    NStar { ra: 21.0822, dec: 43.928, mag: 3.72, ci: 1.65 }, // Cyg HR 8079 62Xi Cyg
    NStar { ra: 21.2465, dec: 38.046, mag: 3.72, ci: 0.39 }, // Cyg HR 8130 65Tau Cyg
    NStar { ra: 1.8577, dec: -10.335, mag: 3.73, ci: 1.14 }, // Cet HR 539 Baten Kaitos
    NStar { ra: 3.5488, dec: -9.458, mag: 3.73, ci: 0.88 }, // Eri HR 1084 Ran
    NStar { ra: 18.1225, dec: 9.564, mag: 3.73, ci: 0.12 }, // Oph HR 6771 72 Oph
    NStar { ra: 5.0413, dec: 41.076, mag: 3.75, ci: 1.22 }, // Aur HR 1612 Haedus
    NStar { ra: 16.3653, dec: 19.153, mag: 3.75, ci: 0.27 }, // Her HR 6095 20Gam Her
    NStar { ra: 17.7982, dec: 2.707, mag: 3.75, ci: 0.04 }, // Oph HR 6629 62Gam Oph
    NStar { ra: 17.8921, dec: 56.873, mag: 3.75, ci: 1.18 }, // Dra HR 6688 Grumium
    NStar { ra: 22.4862, dec: 58.415, mag: 3.75, ci: 0.60 }, // Cep HR 8571 27Del Cep
    NStar { ra: 2.8449, dec: 55.896, mag: 3.76, ci: 1.68 }, // Per HR 834 Miram
    NStar { ra: 22.1169, dec: 25.345, mag: 3.76, ci: 0.44 }, // Peg HR 8430 24Iot Peg
    NStar { ra: 3.7532, dec: 42.579, mag: 3.77, ci: 0.42 }, // Per HR 1135 41Nu Per
    NStar { ra: 19.2851, dec: 53.369, mag: 3.77, ci: 0.96 }, // Cyg HR 7328 1Kap Cyg
    NStar { ra: 20.6606, dec: 15.912, mag: 3.77, ci: -0.06 }, // Del HR 7906 Sualocin
    NStar { ra: 22.5215, dec: 50.282, mag: 3.77, ci: 0.01 }, // Lac HR 8585 7Alp Lac
    NStar { ra: 19.4951, dec: 51.730, mag: 3.79, ci: 0.14 }, // Cyg HR 7420 10Iot2Cyg
    NStar { ra: 20.2272, dec: 46.741, mag: 3.79, ci: 1.28 }, // Cyg HR 7735 31 Cyg
    NStar { ra: 3.1583, dec: 44.857, mag: 3.80, ci: 0.98 }, // Per HR 941 Misam
    NStar { ra: 9.8498, dec: 59.039, mag: 3.80, ci: 0.29 }, // UMa HR 3888 29Ups UMa
    NStar { ra: 15.5800, dec: 10.537, mag: 3.80, ci: 0.26 }, // Ser HR 5788 13Del Ser
    NStar { ra: 15.5800, dec: 10.539, mag: 3.80, ci: 0.26 }, // Ser HR 5789 13Del Ser
    NStar { ra: 17.6578, dec: 46.006, mag: 3.80, ci: -0.18 }, // Her HR 6588 85Iot Her
    NStar { ra: 5.6458, dec: -2.600, mag: 3.81, ci: -0.24 }, // Ori HR 1931 48Sig Ori
    NStar { ra: 9.3141, dec: 36.802, mag: 3.82, ci: 0.06 }, // Lyn HR 3690 38 Lyn
    NStar { ra: 16.5152, dec: 1.984, mag: 3.82, ci: 0.01 }, // Oph HR 6149 Marfik
    NStar { ra: 19.7898, dec: 18.534, mag: 3.82, ci: 1.41 }, // Sge HR 7536 7Del Sge
    NStar { ra: 23.6261, dec: 46.458, mag: 3.82, ci: 1.01 }, // And HR 8961 16Lam And
    NStar { ra: 3.7386, dec: 32.288, mag: 3.83, ci: 0.05 }, // Per HR 1131 Atik
    NStar { ra: 10.8885, dec: 34.215, mag: 3.83, ci: 1.04 }, // LMi HR 4247 Praecipua
    NStar { ra: 18.1257, dec: 28.762, mag: 3.83, ci: -0.03 }, // Her HR 6779 103Omi Her
    NStar { ra: 19.8029, dec: 70.268, mag: 3.83, ci: 0.89 }, // Dra HR 7582 Tyl
    NStar { ra: 11.5234, dec: 69.331, mag: 3.84, ci: 1.62 }, // Dra HR 4434 Gianfar
    NStar { ra: 15.7124, dec: 26.296, mag: 3.84, ci: 0.00 }, // CrB HR 5849 8Gam CrB
    NStar { ra: 18.3950, dec: 21.770, mag: 3.84, ci: 1.18 }, // Her HR 6895 109 Her
    NStar { ra: 15.9409, dec: 15.662, mag: 3.85, ci: 0.48 }, // Ser HR 5933 41Gam Ser
    NStar { ra: 18.5868, dec: -8.244, mag: 3.85, ci: 1.33 }, // Sct HR 6973 Alp Sct
    NStar { ra: 17.9376, dec: 37.251, mag: 3.86, ci: 1.35 }, // Her HR 6695 91The Her
    NStar { ra: 0.9459, dec: 38.499, mag: 3.87, ci: 0.13 }, // And HR 269 37Mu And
    NStar { ra: 4.6363, dec: -14.304, mag: 3.87, ci: 1.09 }, // Eri HR 1481 Sceptrum
    NStar { ra: 12.5581, dec: 69.788, mag: 3.87, ci: -0.13 }, // Dra HR 4787 5Kap Dra
    NStar { ra: 9.2394, dec: 2.314, mag: 3.88, ci: -0.06 }, // Hya HR 3665 22The Hya
    NStar { ra: 2.9405, dec: -8.898, mag: 3.89, ci: 1.11 }, // Eri HR 874 Azha
    NStar { ra: 16.3290, dec: 46.313, mag: 3.89, ci: -0.15 }, // Her HR 6092 22Tau Her
    NStar { ra: 19.9384, dec: 35.083, mag: 3.89, ci: 1.02 }, // Cyg HR 7615 21Eta Cyg
    NStar { ra: 8.4277, dec: -3.906, mag: 3.90, ci: -0.02 }, // ? HR 3314 
    NStar { ra: 19.8746, dec: 1.006, mag: 3.90, ci: 0.89 }, // Aql HR 7570 55Eta Aql
    NStar { ra: 9.6643, dec: -1.143, mag: 3.91, ci: 1.32 }, // Hya HR 3845 35Iot Hya
    NStar { ra: 17.0048, dec: 30.926, mag: 3.92, ci: -0.01 }, // Her HR 6324 58Eps Her
    NStar { ra: 21.2637, dec: 5.248, mag: 3.92, ci: 0.53 }, // Equ HR 8131 Kitalpha
    NStar { ra: 4.6053, dec: -3.353, mag: 3.93, ci: -0.21 }, // Eri HR 1463 48Nu Eri
    NStar { ra: 7.6874, dec: -9.551, mag: 3.93, ci: 1.02 }, // Mon HR 2970 26Alp Mon
    NStar { ra: 20.9529, dec: 41.167, mag: 3.94, ci: 0.02 }, // Cyg HR 8028 58Nu Cyg
    NStar { ra: 2.9043, dec: 52.763, mag: 3.95, ci: 0.74 }, // Per HR 854 18Tau Per
    NStar { ra: 13.3990, dec: 54.922, mag: 3.95, ci: 0.13 }, // UMa HR 5055 Mizar
    NStar { ra: 22.7755, dec: 23.566, mag: 3.95, ci: 1.07 }, // Peg HR 8667 47Lam Peg
    NStar { ra: 5.8582, dec: 39.149, mag: 3.97, ci: 1.13 }, // Aur HR 2012 32Nu Aur
    NStar { ra: 9.0107, dec: 41.783, mag: 3.97, ci: 0.44 }, // ? HR 3579 
    NStar { ra: 18.0108, dec: 2.932, mag: 3.97, ci: 0.02 }, // Oph HR 6714 67 Oph
    NStar { ra: 2.0572, dec: 72.421, mag: 3.98, ci: -0.01 }, // Cas HR 580 50 Cas
    NStar { ra: 6.2476, dec: -6.275, mag: 3.98, ci: 1.32 }, // Mon HR 2227 5Gam Mon
    NStar { ra: 20.2579, dec: 47.714, mag: 3.98, ci: 1.52 }, // Cyg HR 7751 32 Cyg
    NStar { ra: 2.2886, dec: 33.847, mag: 4.01, ci: 0.02 }, // Tri HR 664 9Gam Tri
    NStar { ra: 13.4204, dec: 54.988, mag: 4.01, ci: 0.16 }, // UMa HR 5062 Alcor
    NStar { ra: 16.0315, dec: 58.565, mag: 4.01, ci: 0.52 }, // Dra HR 5986 13The Dra
    NStar { ra: 20.4899, dec: 30.369, mag: 4.01, ci: 0.40 }, // Cyg HR 7834 41 Cyg
    NStar { ra: 4.7584, dec: -3.255, mag: 4.02, ci: -0.15 }, // Eri HR 1520 57Mu Eri
    NStar { ra: 18.9937, dec: 15.068, mag: 4.02, ci: 1.08 }, // Aql HR 7176 13Eps Aql
    NStar { ra: 19.0280, dec: -5.739, mag: 4.02, ci: 1.09 }, // Aql HR 7193 12 Aql
    NStar { ra: 21.5664, dec: 45.592, mag: 4.02, ci: 0.89 }, // Cyg HR 8252 73Rho Cyg
    NStar { ra: 5.0570, dec: 60.442, mag: 4.03, ci: 0.92 }, // Cam HR 1603 10Bet Cam
    NStar { ra: 18.0909, dec: 2.499, mag: 4.03, ci: 0.86 }, // Oph HR 6752 70 Oph
    NStar { ra: 20.5536, dec: 11.303, mag: 4.03, ci: -0.13 }, // Del HR 7852 Deneb Dulfim
    NStar { ra: 3.9828, dec: 35.791, mag: 4.04, ci: 0.01 }, // Per HR 1228 Menkib
    NStar { ra: 4.1444, dec: 47.713, mag: 4.04, ci: -0.03 }, // Per HR 1273 48 Per
    NStar { ra: 4.1978, dec: -6.837, mag: 4.04, ci: 0.33 }, // Eri HR 1298 Beid
    NStar { ra: 18.9223, dec: 43.946, mag: 4.04, ci: 1.59 }, // Lyr HR 7157 13 Lyr
    NStar { ra: 3.1511, dec: 49.613, mag: 4.05, ci: 0.59 }, // Per HR 937 Iot Per
    NStar { ra: 14.4199, dec: 51.851, mag: 4.05, ci: 0.50 }, // Boo HR 5404 Asellus Primus
    NStar { ra: 0.7890, dec: 24.267, mag: 4.06, ci: 1.12 }, // And HR 215 34Zet And
    NStar { ra: 1.7277, dec: 50.689, mag: 4.07, ci: -0.04 }, // Per HR 496 Phi Per
    NStar { ra: 2.6581, dec: 0.329, mag: 4.07, ci: -0.22 }, // Cet HR 779 82Del Cet
    NStar { ra: 4.9395, dec: 13.514, mag: 4.07, ci: 1.15 }, // Ori HR 1580 9Omi2Ori
    NStar { ra: 6.9032, dec: -12.039, mag: 4.07, ci: 1.43 }, // CMa HR 2574 14The CMa
    NStar { ra: 13.8246, dec: 15.798, mag: 4.07, ci: 1.52 }, // Boo HR 5200 5Ups Boo
    NStar { ra: 21.3681, dec: 19.804, mag: 4.08, ci: 1.11 }, // Peg HR 8173 1 Peg
    NStar { ra: 21.7251, dec: 58.780, mag: 4.08, ci: 2.35 }, // Cep HR 8316 Garnet Star
    NStar { ra: 1.6133, dec: 41.406, mag: 4.09, ci: 0.54 }, // And HR 458 50Ups And
    NStar { ra: 5.6151, dec: 9.291, mag: 4.09, ci: 0.95 }, // Ori HR 1907 40Phi2Ori
    NStar { ra: 15.8123, dec: 18.142, mag: 4.09, ci: 1.62 }, // Ser HR 5879 35Kap Ser
    NStar { ra: 2.7367, dec: 49.228, mag: 4.12, ci: 0.49 }, // Per HR 799 13The Per
    NStar { ra: 6.0397, dec: 9.647, mag: 4.12, ci: 0.16 }, // Ori HR 2124 61Mu Ori
    NStar { ra: 9.8580, dec: -14.847, mag: 4.12, ci: 0.92 }, // Hya HR 3903 39Ups1Hya
    NStar { ra: 21.7441, dec: 25.645, mag: 4.13, ci: 0.43 }, // Peg HR 8315 10Kap Peg
    NStar { ra: 22.2662, dec: 37.749, mag: 4.13, ci: 1.46 }, // Lac HR 8498 1 Lac
    NStar { ra: 4.2483, dec: 48.409, mag: 4.14, ci: 0.95 }, // Per HR 1303 51Mu Per
    NStar { ra: 5.3991, dec: -7.808, mag: 4.14, ci: 0.96 }, // Ori HR 1784 29 Ori
    NStar { ra: 15.5488, dec: 31.359, mag: 4.14, ci: -0.13 }, // CrB HR 5778 4The CrB
    NStar { ra: 23.6735, dec: 44.334, mag: 4.14, ci: -0.08 }, // And HR 8976 19Kap And
    NStar { ra: 7.1978, dec: -0.493, mag: 4.15, ci: -0.01 }, // Mon HR 2714 22Del Mon
    NStar { ra: 15.9598, dec: 26.878, mag: 4.15, ci: 1.23 }, // CrB HR 5947 13Eps CrB
    NStar { ra: 0.5500, dec: 62.932, mag: 4.16, ci: 0.14 }, // Cas HR 130 15Kap Cas
    NStar { ra: 8.6276, dec: 5.704, mag: 4.16, ci: 0.00 }, // Hya HR 3410 4Del Hya
    NStar { ra: 14.2731, dec: 46.088, mag: 4.18, ci: 0.08 }, // Boo HR 5351 19Lam Boo
    NStar { ra: 18.7610, dec: 20.546, mag: 4.19, ci: 0.46 }, // Her HR 7061 110 Her
    NStar { ra: 22.2506, dec: 57.044, mag: 4.19, ci: 0.28 }, // Cep HR 8494 23Eps Cep
    NStar { ra: 22.7782, dec: 12.173, mag: 4.19, ci: 0.50 }, // Peg HR 8665 46Xi Peg
    NStar { ra: 5.5131, dec: 5.948, mag: 4.20, ci: -0.14 }, // Ori HR 1839 32 Ori
    NStar { ra: 16.5684, dec: 42.437, mag: 4.20, ci: -0.01 }, // Her HR 6168 35Sig Her
    NStar { ra: 3.4845, dec: 59.940, mag: 4.21, ci: 0.41 }, // ? HR 1035 
    NStar { ra: 5.6793, dec: -1.943, mag: 4.21, ci: 0.50 }, // Ori HR 1949 Alnitak
    NStar { ra: 10.4647, dec: 36.707, mag: 4.21, ci: 0.90 }, // LMi HR 4100 31Bet LMi
    NStar { ra: 18.3460, dec: 71.338, mag: 4.22, ci: -0.10 }, // Dra HR 6920 43Phi Dra
    NStar { ra: 18.7863, dec: -4.748, mag: 4.22, ci: 1.10 }, // Sct HR 7063 Bet Sct
    NStar { ra: 20.4930, dec: 62.994, mag: 4.22, ci: 0.20 }, // Cep HR 7850 2The Cep
    NStar { ra: 20.7610, dec: 30.720, mag: 4.22, ci: 1.05 }, // Cyg HR 7942 52 Cyg
    NStar { ra: 2.8431, dec: 38.319, mag: 4.23, ci: 0.34 }, // Per HR 840 16 Per
    NStar { ra: 3.6082, dec: 48.193, mag: 4.23, ci: -0.06 }, // Per HR 1087 37Psi Per
    NStar { ra: 16.7661, dec: 82.037, mag: 4.23, ci: 0.89 }, // UMi HR 6322 22Eps UMi
    NStar { ra: 19.8427, dec: 32.914, mag: 4.23, ci: 1.82 }, // Cyg HR 7564 Chi Cyg
    NStar { ra: 21.2903, dec: 39.395, mag: 4.23, ci: 0.12 }, // Cyg HR 8143 67Sig Cyg
    NStar { ra: 21.7799, dec: 49.309, mag: 4.23, ci: -0.12 }, // Cyg HR 8335 81Pi 2Cyg
    NStar { ra: 1.1458, dec: 86.257, mag: 4.25, ci: 1.21 }, // ? HR 285 
    NStar { ra: 1.1584, dec: 47.242, mag: 4.25, ci: -0.07 }, // And HR 335 42Phi And
    NStar { ra: 2.7354, dec: -13.859, mag: 4.25, ci: -0.14 }, // Cet HR 811 89Pi Cet
    NStar { ra: 4.6115, dec: 41.265, mag: 4.25, ci: 1.22 }, // Per HR 1454 58 Per
    NStar { ra: 8.3806, dec: 43.188, mag: 4.25, ci: 1.55 }, // Lyn HR 3275 Alsciaukat
    NStar { ra: 14.4587, dec: 75.696, mag: 4.25, ci: 1.44 }, // UMi HR 5430 5 UMi
    NStar { ra: 5.9989, dec: 45.937, mag: 4.26, ci: 1.72 }, // Aur HR 2091 35Pi Aur
    NStar { ra: 12.5624, dec: 41.358, mag: 4.26, ci: 0.59 }, // CVn HR 4785 Chara
    NStar { ra: 13.1979, dec: 27.878, mag: 4.26, ci: 0.57 }, // Com HR 4983 43Bet Com
    NStar { ra: 16.1462, dec: 44.935, mag: 4.26, ci: -0.07 }, // Her HR 6023 11Phi Her
    NStar { ra: 17.6902, dec: -12.875, mag: 4.26, ci: 0.08 }, // Ser HR 6581 56Omi Ser
    NStar { ra: 2.7490, dec: 10.114, mag: 4.27, ci: 0.31 }, // Cet HR 813 87Mu Cet
    NStar { ra: 5.1524, dec: -8.754, mag: 4.27, ci: -0.19 }, // Eri HR 1679 69Lam Eri
    NStar { ra: 20.7776, dec: 16.124, mag: 4.27, ci: 1.04 }, // Del HR 7948 12Gam2Del
    NStar { ra: 2.4693, dec: 8.460, mag: 4.28, ci: -0.06 }, // Cet HR 718 73Xi 2Cet
    NStar { ra: 4.1097, dec: 50.351, mag: 4.29, ci: 0.02 }, // Per HR 1261 47Lam Per
    NStar { ra: 4.9008, dec: 66.343, mag: 4.29, ci: 0.03 }, // Cam HR 1542 9Alp Cam
    NStar { ra: 5.3262, dec: -13.177, mag: 4.29, ci: -0.26 }, // Lep HR 1756 6Lam Lep
    NStar { ra: 9.6181, dec: 81.326, mag: 4.29, ci: 1.48 }, // ? HR 3751 
    NStar { ra: 21.7575, dec: 61.121, mag: 4.29, ci: 0.52 }, // Cep HR 8334 10Nu Cep
    NStar { ra: 22.0632, dec: 64.628, mag: 4.29, ci: 0.34 }, // Cep HR 8417 Kurhah
    NStar { ra: 22.1664, dec: 33.178, mag: 4.29, ci: 0.46 }, // Peg HR 8454 29Pi 2Peg
    NStar { ra: 23.6356, dec: 43.268, mag: 4.29, ci: -0.10 }, // And HR 8965 17Iot And
    NStar { ra: 8.7204, dec: 3.399, mag: 4.30, ci: -0.20 }, // Hya HR 3454 7Eta Hya
    NStar { ra: 18.9084, dec: 36.899, mag: 4.30, ci: 1.68 }, // Lyr HR 7139 12Del2Lyr
    NStar { ra: 20.2233, dec: 56.568, mag: 4.30, ci: 0.11 }, // Cyg HR 7740 33 Cyg
    NStar { ra: 15.4082, dec: 37.377, mag: 4.31, ci: 0.31 }, // Boo HR 5733 Alkalurops
    NStar { ra: 7.4694, dec: 8.926, mag: 4.32, ci: 1.43 }, // CMi HR 2854 4Gam CMi
    NStar { ra: 8.7729, dec: -13.548, mag: 4.32, ci: 0.90 }, // Hya HR 3484 12 Hya
    NStar { ra: 15.7343, dec: 77.794, mag: 4.32, ci: 0.04 }, // UMi HR 5903 16Zet UMi
    NStar { ra: 20.6390, dec: -1.105, mag: 4.32, ci: 0.95 }, // Aql HR 7884 71 Aql
    NStar { ra: 1.1851, dec: 55.150, mag: 4.33, ci: 0.17 }, // Cas HR 343 Marfark
    NStar { ra: 17.3471, dec: -12.847, mag: 4.33, ci: 0.03 }, // Ser HR 6446 53Nu Ser
    NStar { ra: 18.3310, dec: 36.064, mag: 4.33, ci: 1.17 }, // Lyr HR 6872 1Kap Lyr
    NStar { ra: 8.1432, dec: -2.984, mag: 4.34, ci: 0.97 }, // Mon HR 3188 29Zet Mon
    NStar { ra: 17.4419, dec: 4.140, mag: 4.34, ci: 1.50 }, // Oph HR 6498 49Sig Oph
    NStar { ra: 21.7419, dec: 17.350, mag: 4.34, ci: 1.17 }, // Peg HR 8313 9 Peg
    NStar { ra: 6.2563, dec: 29.498, mag: 4.35, ci: 1.02 }, // Aur HR 2219 44Kap Aur
    NStar { ra: 6.9546, dec: 58.422, mag: 4.35, ci: 0.85 }, // Lyn HR 2560 15 Lyn
    NStar { ra: 0.6147, dec: 33.719, mag: 4.36, ci: -0.14 }, // And HR 154 29Pi And
    NStar { ra: 3.5096, dec: 47.995, mag: 4.36, ci: 1.35 }, // Per HR 1052 35Sig Per
    NStar { ra: 4.8435, dec: 8.900, mag: 4.36, ci: 0.01 }, // Ori HR 1544 2Pi 2Ori
    NStar { ra: 5.2205, dec: -12.941, mag: 4.36, ci: -0.10 }, // Lep HR 1705 4Kap Lep
    NStar { ra: 8.8072, dec: 5.838, mag: 4.36, ci: -0.04 }, // Hya HR 3492 13Rho Hya
    NStar { ra: 12.4490, dec: 28.268, mag: 4.36, ci: 1.13 }, // Com HR 4737 15Gam Com
    NStar { ra: 17.5369, dec: 86.586, mag: 4.36, ci: 0.02 }, // UMi HR 6789 Yildun
    NStar { ra: 18.1460, dec: 20.814, mag: 4.36, ci: -0.16 }, // Her HR 6787 102 Her
    NStar { ra: 18.7462, dec: 37.605, mag: 4.36, ci: 0.19 }, // Lyr HR 7056 6Zet1Lyr
    NStar { ra: 18.7837, dec: 18.181, mag: 4.36, ci: 0.13 }, // Her HR 7069 111 Her
    NStar { ra: 19.2728, dec: 38.134, mag: 4.36, ci: 1.26 }, // Lyr HR 7314 21The Lyr
    NStar { ra: 19.6120, dec: -1.286, mag: 4.36, ci: -0.08 }, // Aql HR 7447 Al Thalimain
    NStar { ra: 22.4922, dec: 47.707, mag: 4.36, ci: 1.68 }, // Lac HR 8572 5 Lac
    NStar { ra: 0.6426, dec: 29.312, mag: 4.37, ci: 0.87 }, // And HR 163 30Eps And
    NStar { ra: 2.2167, dec: 8.847, mag: 4.37, ci: 0.89 }, // Cet HR 649 65Xi 1Cet
    NStar { ra: 19.6683, dec: 18.014, mag: 4.37, ci: 0.78 }, // Sge HR 7479 Sham
    NStar { ra: 19.6841, dec: 17.476, mag: 4.37, ci: 1.05 }, // Sge HR 7488 6Bet Sge
    NStar { ra: 16.9001, dec: 10.165, mag: 4.38, ci: -0.08 }, // Oph HR 6281 25Iot Oph
    NStar { ra: 4.8816, dec: -5.453, mag: 4.39, ci: 0.25 }, // Eri HR 1560 61Ome Eri
    NStar { ra: 8.0377, dec: 2.334, mag: 4.39, ci: 1.25 }, // ? HR 3145 
    NStar { ra: 19.2293, dec: 39.146, mag: 4.39, ci: -0.15 }, // Lyr HR 7298 Aladfar
    NStar { ra: 20.1481, dec: 77.711, mag: 4.39, ci: -0.05 }, // Cep HR 7750 1Kap Cep
    NStar { ra: 23.4230, dec: 23.404, mag: 4.40, ci: 0.61 }, // Peg HR 8905 68Ups Peg
    NStar { ra: 5.5803, dec: 9.489, mag: 4.41, ci: -0.16 }, // Ori HR 1876 37Phi1Ori
    NStar { ra: 5.9064, dec: 20.276, mag: 4.41, ci: 0.59 }, // Ori HR 2047 54Chi1Ori
    NStar { ra: 11.3031, dec: 31.529, mag: 4.41, ci: 0.59 }, // UMa HR 4375 Alula Australis
    NStar { ra: 17.5123, dec: 26.111, mag: 4.41, ci: 1.44 }, // Her HR 6526 Maasym
    NStar { ra: 17.9751, dec: 30.189, mag: 4.41, ci: 0.39 }, // Her HR 6707 94Nu Her
    NStar { ra: 23.1316, dec: 75.388, mag: 4.41, ci: 0.80 }, // Cep HR 8819 33Pi Cep
    NStar { ra: 0.9534, dec: 23.418, mag: 4.42, ci: 0.94 }, // And HR 271 38Eta And
    NStar { ra: 3.7690, dec: -12.102, mag: 4.42, ci: 1.63 }, // Eri HR 1162 26Pi Eri
    NStar { ra: 6.1262, dec: 14.768, mag: 4.42, ci: -0.17 }, // Ori HR 2159 67Nu Ori
    NStar { ra: 4.2545, dec: -7.653, mag: 4.43, ci: 0.82 }, // Eri HR 1325 Keid
    NStar { ra: 14.6858, dec: 13.728, mag: 4.43, ci: 0.05 }, // Boo HR 5478 30Zet Boo
    NStar { ra: 15.7741, dec: 7.353, mag: 4.43, ci: 0.60 }, // Ser HR 5868 27Lam Ser
    NStar { ra: 20.3977, dec: 32.190, mag: 4.43, ci: 1.33 }, // Cyg HR 7806 39 Cyg
    NStar { ra: 20.7243, dec: 15.074, mag: 4.43, ci: 0.32 }, // Del HR 7928 11Del Del
    NStar { ra: 21.2986, dec: 34.897, mag: 4.43, ci: -0.11 }, // Cyg HR 8146 66Ups Cyg
    NStar { ra: 22.3927, dec: 52.229, mag: 4.43, ci: 1.02 }, // Lac HR 8538 3Bet Lac
    NStar { ra: 6.3961, dec: 4.593, mag: 4.44, ci: 0.18 }, // Mon HR 2298 8Eps Mon
    NStar { ra: 8.6459, dec: 3.341, mag: 4.44, ci: 1.21 }, // Hya HR 3418 Minchir
    NStar { ra: 19.4784, dec: 24.665, mag: 4.44, ci: 1.50 }, // Vul HR 7405 Lucida Anseris
    NStar { ra: 5.2050, dec: -11.869, mag: 4.45, ci: -0.10 }, // Lep HR 1696 3Iot Lep
    NStar { ra: 18.0292, dec: 1.305, mag: 4.45, ci: 0.02 }, // Oph HR 6723 68 Oph
    NStar { ra: 19.2592, dec: 73.356, mag: 4.45, ci: 1.25 }, // Dra HR 7352 60Tau Dra
    NStar { ra: 19.5682, dec: 7.379, mag: 4.45, ci: 1.17 }, // Aql HR 7429 38Mu Aql
    NStar { ra: 5.2215, dec: 2.861, mag: 4.46, ci: 1.19 }, // Ori HR 1698 17Rho Ori
    NStar { ra: 14.5780, dec: 29.745, mag: 4.46, ci: 0.36 }, // Boo HR 5447 28Sig Boo
    NStar { ra: 22.6753, dec: 44.276, mag: 4.46, ci: 1.33 }, // Lac HR 8632 11 Lac
    NStar { ra: 3.3390, dec: 29.048, mag: 4.47, ci: 1.55 }, // ? HR 999 
    NStar { ra: 3.8253, dec: 65.526, mag: 4.47, ci: 1.88 }, // ? HR 1155 
    NStar { ra: 4.9548, dec: 53.752, mag: 4.47, ci: -0.02 }, // Cam HR 1568 7 Cam
    NStar { ra: 4.9758, dec: 1.714, mag: 4.47, ci: 1.40 }, // Ori HR 1601 10Pi 6Ori
    NStar { ra: 6.7977, dec: 2.412, mag: 4.47, ci: 1.11 }, // Mon HR 2506 18 Mon
    NStar { ra: 6.1990, dec: 14.209, mag: 4.48, ci: -0.18 }, // Ori HR 2199 70Xi Ori
    NStar { ra: 6.3271, dec: 59.011, mag: 4.48, ci: 0.01 }, // Lyn HR 2238 2 Lyn
    NStar { ra: 9.1479, dec: 51.605, mag: 4.48, ci: 0.27 }, // UMa HR 3619 15 UMa
    NStar { ra: 10.1238, dec: 35.245, mag: 4.48, ci: 0.18 }, // LMi HR 3974 21 LMi
    NStar { ra: 19.6074, dec: 50.221, mag: 4.48, ci: 0.38 }, // Cyg HR 7469 13The Cyg
    NStar { ra: 10.1323, dec: -0.372, mag: 4.49, ci: -0.04 }, // Sex HR 3981 15Alp Sex
    NStar { ra: 21.2414, dec: 10.007, mag: 4.49, ci: 0.50 }, // Equ HR 8123 7Del Equ
    NStar { ra: 22.2313, dec: 39.715, mag: 4.49, ci: 1.39 }, // ? HR 8485 
    NStar { ra: 6.5484, dec: 7.333, mag: 4.50, ci: 0.00 }, // Mon HR 2385 13 Mon
    NStar { ra: 9.5804, dec: 52.051, mag: 4.50, ci: 0.01 }, // UMa HR 3799 26 UMa
    NStar { ra: 13.7877, dec: 17.457, mag: 4.50, ci: 0.48 }, // Boo HR 5185 4Tau Boo
];
