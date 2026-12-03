// zodiac_stars — the sixteen brightest stars of each of the twelve zodiac
// constellations, for Tinsel's horizon sky (user, session 3).
//
// SOURCE: the Yale Bright Star Catalogue, 5th revised edition (Hoffleit &
// Warren, 1991; Yale University Observatory), as distributed by the
// Harvard-Smithsonian CfA Telescope Data Center
// (http://tdc-www.harvard.edu/catalogs/bsc5.html), read from the JSON
// conversion by Bretton Wade (https://github.com/brettonw/YaleBrightStarCatalog,
// MIT License, Copyright (c) 2016 Bretton Wade). Extracted for Tinsel: J2000
// right ascension (hours), declination (degrees), visual magnitude and B-V
// colour index; each sign's stars are the sixteen brightest the catalogue
// names in that constellation. The comment on each line gives its Harvard
// Revised (HR) number and catalogue name.
//
// Signs in order from 0: Aries, Taurus, Gemini, Cancer, Leo, Virgo, Libra,
// Scorpius, Sagittarius, Capricornus, Aquarius, Pisces.

#[allow(dead_code)] // sign: which constellation (kept for later: faint figure lines, a star's sign)
pub struct Star { pub sign: u8, pub ra: f32, pub dec: f32, pub mag: f32, pub ci: f32 }

pub const ZODIAC: [Star; 192] = [
    Star { sign: 0, ra: 2.1196, dec: 23.462, mag: 2.00, ci: 1.15 }, // Ari HR 617 13Alp Ari
    Star { sign: 0, ra: 1.9107, dec: 20.808, mag: 2.64, ci: 0.13 }, // Ari HR 553 6Bet Ari
    Star { sign: 0, ra: 2.8331, dec: 27.261, mag: 3.63, ci: -0.10 }, // Ari HR 838 41 Ari
    Star { sign: 0, ra: 3.1938, dec: 19.727, mag: 4.35, ci: 1.03 }, // Ari HR 951 57Del Ari
    Star { sign: 0, ra: 2.7985, dec: 29.247, mag: 4.51, ci: 1.11 }, // Ari HR 824 39 Ari
    Star { sign: 0, ra: 2.9869, dec: 21.340, mag: 4.63, ci: 0.04 }, // Ari HR 887 48Eps Ari
    Star { sign: 0, ra: 2.9869, dec: 21.340, mag: 4.63, ci: 0.04 }, // Ari HR 888 48Eps Ari
    Star { sign: 0, ra: 2.7242, dec: 27.707, mag: 4.66, ci: -0.13 }, // Ari HR 801 35 Ari
    Star { sign: 0, ra: 1.8922, dec: 19.294, mag: 4.75, ci: -0.04 }, // Ari HR 546 5Gam2Ari
    Star { sign: 0, ra: 1.9655, dec: 23.596, mag: 4.79, ci: 0.28 }, // Ari HR 569 9Lam Ari
    Star { sign: 0, ra: 1.8922, dec: 19.296, mag: 4.83, ci: 0.60 }, // Ari HR 545 5Gam1Ari
    Star { sign: 0, ra: 3.2484, dec: 21.044, mag: 4.89, ci: -0.01 }, // Ari HR 972 58Zet Ari
    Star { sign: 0, ra: 2.1570, dec: 25.940, mag: 4.98, ci: 0.33 }, // Ari HR 623 14 Ari
    Star { sign: 0, ra: 2.1094, dec: 22.648, mag: 5.03, ci: 0.11 }, // Ari HR 613 12Kap Ari
    Star { sign: 0, ra: 3.3792, dec: 20.742, mag: 5.09, ci: 1.24 }, // Ari HR 1015 63Tau2Ari
    Star { sign: 0, ra: 1.9559, dec: 17.817, mag: 5.10, ci: 0.92 }, // Ari HR 563 8Iot Ari
    Star { sign: 1, ra: 4.5987, dec: 16.509, mag: 0.85, ci: 1.54 }, // Tau HR 1457 87Alp Tau
    Star { sign: 1, ra: 5.4382, dec: 28.608, mag: 1.65, ci: -0.13 }, // Tau HR 1791 112Bet Tau
    Star { sign: 1, ra: 3.7914, dec: 24.105, mag: 2.87, ci: -0.09 }, // Tau HR 1165 25Eta Tau
    Star { sign: 1, ra: 5.6274, dec: 21.142, mag: 3.00, ci: -0.19 }, // Tau HR 1910 123Zet Tau
    Star { sign: 1, ra: 4.4777, dec: 15.871, mag: 3.40, ci: 0.18 }, // Tau HR 1412 78The2Tau
    Star { sign: 1, ra: 4.0113, dec: 12.490, mag: 3.47, ci: -0.12 }, // Tau HR 1239 35Lam Tau
    Star { sign: 1, ra: 4.4769, dec: 19.180, mag: 3.53, ci: 1.01 }, // Tau HR 1409 74Eps Tau
    Star { sign: 1, ra: 3.4136, dec: 9.029, mag: 3.60, ci: 0.89 }, // Tau HR 1030 1Omi Tau
    Star { sign: 1, ra: 3.8194, dec: 24.053, mag: 3.63, ci: -0.09 }, // Tau HR 1178 27 Tau
    Star { sign: 1, ra: 4.3299, dec: 15.628, mag: 3.65, ci: 0.99 }, // Tau HR 1346 54Gam Tau
    Star { sign: 1, ra: 3.7479, dec: 24.113, mag: 3.70, ci: -0.11 }, // Tau HR 1142 17 Tau
    Star { sign: 1, ra: 3.4528, dec: 9.733, mag: 3.74, ci: -0.09 }, // Tau HR 1038 2Xi Tau
    Star { sign: 1, ra: 4.3822, dec: 17.543, mag: 3.76, ci: 0.98 }, // Tau HR 1373 61Del1Tau
    Star { sign: 1, ra: 4.4763, dec: 15.962, mag: 3.84, ci: 0.95 }, // Tau HR 1411 77The1Tau
    Star { sign: 1, ra: 3.7638, dec: 24.368, mag: 3.87, ci: -0.07 }, // Tau HR 1149 20 Tau
    Star { sign: 1, ra: 4.0526, dec: 5.989, mag: 3.91, ci: 0.03 }, // Tau HR 1251 38Nu Tau
    Star { sign: 2, ra: 7.7553, dec: 28.026, mag: 1.14, ci: 1.00 }, // Gem HR 2990 78Bet Gem
    Star { sign: 2, ra: 6.6285, dec: 16.399, mag: 1.93, ci: 0.00 }, // Gem HR 2421 24Gam Gem
    Star { sign: 2, ra: 7.5767, dec: 31.888, mag: 1.98, ci: 0.03 }, // Gem HR 2891 66Alp Gem
    Star { sign: 2, ra: 6.3827, dec: 22.514, mag: 2.88, ci: 1.64 }, // Gem HR 2286 13Mu Gem
    Star { sign: 2, ra: 7.5767, dec: 31.889, mag: 2.88, ci: 0.04 }, // Gem HR 2890 66Alp Gem
    Star { sign: 2, ra: 6.7322, dec: 25.131, mag: 2.98, ci: 1.40 }, // Gem HR 2473 27Eps Gem
    Star { sign: 2, ra: 6.2479, dec: 22.507, mag: 3.28, ci: 1.60 }, // Gem HR 2216 7Eta Gem
    Star { sign: 2, ra: 6.7548, dec: 12.896, mag: 3.36, ci: 0.43 }, // Gem HR 2484 31Xi Gem
    Star { sign: 2, ra: 7.3354, dec: 21.982, mag: 3.53, ci: 0.34 }, // Gem HR 2777 55Del Gem
    Star { sign: 2, ra: 7.7408, dec: 24.398, mag: 3.57, ci: 0.93 }, // Gem HR 2985 77Kap Gem
    Star { sign: 2, ra: 7.3016, dec: 16.540, mag: 3.58, ci: 0.11 }, // Gem HR 2763 54Lam Gem
    Star { sign: 2, ra: 6.8798, dec: 33.961, mag: 3.60, ci: 0.10 }, // Gem HR 2540 34The Gem
    Star { sign: 2, ra: 7.0685, dec: 20.570, mag: 3.79, ci: 0.79 }, // Gem HR 2650 43Zet Gem
    Star { sign: 2, ra: 7.4288, dec: 27.798, mag: 3.79, ci: 1.03 }, // Gem HR 2821 60Iot Gem
    Star { sign: 2, ra: 7.5987, dec: 26.896, mag: 4.06, ci: 1.54 }, // Gem HR 2905 69Ups Gem
    Star { sign: 2, ra: 6.4827, dec: 20.212, mag: 4.15, ci: -0.13 }, // Gem HR 2343 18Nu Gem
    Star { sign: 3, ra: 8.2753, dec: 9.186, mag: 3.52, ci: 1.48 }, // Cnc HR 3249 17Bet Cnc
    Star { sign: 3, ra: 8.7447, dec: 18.154, mag: 3.94, ci: 1.08 }, // Cnc HR 3461 47Del Cnc
    Star { sign: 3, ra: 8.7783, dec: 28.760, mag: 4.02, ci: 1.01 }, // Cnc HR 3475 48Iot Cnc
    Star { sign: 3, ra: 8.9748, dec: 11.858, mag: 4.25, ci: 0.14 }, // Cnc HR 3572 65Alp Cnc
    Star { sign: 3, ra: 8.7214, dec: 21.469, mag: 4.66, ci: 0.02 }, // Cnc HR 3449 43Gam Cnc
    Star { sign: 3, ra: 8.0846, dec: 13.118, mag: 5.12, ci: 0.01 }, // Cnc HR 3163 8 Cnc
    Star { sign: 3, ra: 8.3344, dec: 27.218, mag: 5.14, ci: 0.47 }, // Cnc HR 3262 18Chi Cnc
    Star { sign: 3, ra: 9.1560, dec: 22.046, mag: 5.14, ci: 0.97 }, // Cnc HR 3627 77Xi Cnc
    Star { sign: 3, ra: 8.9541, dec: 15.323, mag: 5.20, ci: 0.15 }, // Cnc HR 3561 62Omi1Cnc
    Star { sign: 3, ra: 8.9924, dec: 32.419, mag: 5.20, ci: 0.93 }, // Cnc HR 3575 64Sig3Cnc
    Star { sign: 3, ra: 8.9277, dec: 27.928, mag: 5.22, ci: 1.00 }, // Cnc HR 3540 58Rho2Cnc
    Star { sign: 3, ra: 9.1291, dec: 10.668, mag: 5.24, ci: -0.11 }, // Cnc HR 3623 76Kap Cnc
    Star { sign: 3, ra: 8.1294, dec: 21.582, mag: 5.30, ci: 0.63 }, // Cnc HR 3176 10Mu 2Cnc
    Star { sign: 3, ra: 8.5451, dec: 20.441, mag: 5.33, ci: 1.25 }, // Cnc HR 3366 33Eta Cnc
    Star { sign: 3, ra: 9.2538, dec: 14.941, mag: 5.34, ci: 1.32 }, // Cnc HR 3669 82Pi 2Cnc
    Star { sign: 3, ra: 8.5266, dec: 18.094, mag: 5.35, ci: 1.56 }, // Cnc HR 3357 31The Cnc
    Star { sign: 4, ra: 10.1395, dec: 11.967, mag: 1.35, ci: -0.11 }, // Leo HR 3982 32Alp Leo
    Star { sign: 4, ra: 11.8177, dec: 14.572, mag: 2.14, ci: 0.09 }, // Leo HR 4534 94Bet Leo
    Star { sign: 4, ra: 11.2351, dec: 20.524, mag: 2.56, ci: 0.12 }, // Leo HR 4357 68Del Leo
    Star { sign: 4, ra: 10.3329, dec: 19.842, mag: 2.61, ci: 1.15 }, // Leo HR 4057 41Gam1Leo
    Star { sign: 4, ra: 9.7642, dec: 23.774, mag: 2.98, ci: 0.80 }, // Leo HR 3873 17Eps Leo
    Star { sign: 4, ra: 11.2373, dec: 15.429, mag: 3.34, ci: -0.01 }, // Leo HR 4359 70The Leo
    Star { sign: 4, ra: 10.2782, dec: 23.417, mag: 3.44, ci: 0.31 }, // Leo HR 4031 36Zet Leo
    Star { sign: 4, ra: 9.6858, dec: 9.892, mag: 3.52, ci: 0.49 }, // Leo HR 3852 14Omi Leo
    Star { sign: 4, ra: 10.1222, dec: 16.763, mag: 3.52, ci: -0.03 }, // Leo HR 3975 30Eta Leo
    Star { sign: 4, ra: 10.3329, dec: 19.841, mag: 3.80, ci: 0.60 }, // Leo HR 4058 41Gam2Leo
    Star { sign: 4, ra: 10.5469, dec: 9.307, mag: 3.85, ci: -0.14 }, // Leo HR 4133 47Rho Leo
    Star { sign: 4, ra: 9.8794, dec: 26.007, mag: 3.88, ci: 1.22 }, // Leo HR 3905 24Mu Leo
    Star { sign: 4, ra: 11.3987, dec: 10.529, mag: 3.94, ci: 0.41 }, // Leo HR 4399 78Iot Leo
    Star { sign: 4, ra: 11.3523, dec: 6.029, mag: 4.05, ci: -0.06 }, // Leo HR 4386 77Sig Leo
    Star { sign: 4, ra: 11.6158, dec: -0.824, mag: 4.30, ci: 1.00 }, // Leo HR 4471 91Ups Leo
    Star { sign: 4, ra: 9.5287, dec: 22.968, mag: 4.31, ci: 1.54 }, // Leo HR 3773 4Lam Leo
    Star { sign: 5, ra: 13.4199, dec: -11.161, mag: 0.98, ci: -0.23 }, // Vir HR 5056 67Alp Vir
    Star { sign: 5, ra: 13.0363, dec: 10.959, mag: 2.83, ci: 0.94 }, // Vir HR 4932 47Eps Vir
    Star { sign: 5, ra: 13.5782, dec: -0.596, mag: 3.37, ci: 0.11 }, // Vir HR 5107 79Zet Vir
    Star { sign: 5, ra: 12.9267, dec: 3.397, mag: 3.38, ci: 1.58 }, // Vir HR 4910 43Del Vir
    Star { sign: 5, ra: 11.8449, dec: 1.765, mag: 3.61, ci: 0.55 }, // Vir HR 4540 5Bet Vir
    Star { sign: 5, ra: 12.6943, dec: -1.449, mag: 3.65, ci: 0.36 }, // Vir HR 4825 29Gam Vir
    Star { sign: 5, ra: 12.6943, dec: -1.449, mag: 3.68, ci: 0.60 }, // Vir HR 4826 29Gam Vir
    Star { sign: 5, ra: 14.7708, dec: 1.893, mag: 3.72, ci: -0.01 }, // Vir HR 5511 109 Vir
    Star { sign: 5, ra: 14.7177, dec: -5.658, mag: 3.88, ci: 0.38 }, // Vir HR 5487 107Mu Vir
    Star { sign: 5, ra: 12.3318, dec: -0.667, mag: 3.89, ci: 0.02 }, // Vir HR 4689 15Eta Vir
    Star { sign: 5, ra: 11.7643, dec: 6.529, mag: 4.03, ci: 1.51 }, // Vir HR 4517 3Nu Vir
    Star { sign: 5, ra: 14.2669, dec: -6.001, mag: 4.08, ci: 0.52 }, // Vir HR 5338 99Iot Vir
    Star { sign: 5, ra: 12.0868, dec: 8.733, mag: 4.12, ci: 0.98 }, // Vir HR 4608 9Omi Vir
    Star { sign: 5, ra: 14.2149, dec: -10.274, mag: 4.19, ci: 1.33 }, // Vir HR 5315 98Kap Vir
    Star { sign: 5, ra: 14.0274, dec: 1.544, mag: 4.26, ci: 0.10 }, // Vir HR 5264 93Tau Vir
    Star { sign: 5, ra: 13.1658, dec: -5.539, mag: 4.38, ci: -0.01 }, // Vir HR 4963 51The Vir
    Star { sign: 6, ra: 15.2834, dec: -9.383, mag: 2.61, ci: -0.11 }, // Lib HR 5685 27Bet Lib
    Star { sign: 6, ra: 14.8480, dec: -16.042, mag: 2.75, ci: 0.15 }, // Lib HR 5531 9Alp2Lib
    Star { sign: 6, ra: 15.0678, dec: -25.282, mag: 3.29, ci: 1.70 }, // Lib HR 5603 20Sig Lib
    Star { sign: 6, ra: 15.6171, dec: -28.135, mag: 3.58, ci: 1.38 }, // Lib HR 5794 39Ups Lib
    Star { sign: 6, ra: 15.6443, dec: -29.778, mag: 3.66, ci: -0.17 }, // Lib HR 5812 40Tau Lib
    Star { sign: 6, ra: 15.5921, dec: -14.789, mag: 3.91, ci: 1.01 }, // Lib HR 5787 38Gam Lib
    Star { sign: 6, ra: 15.8971, dec: -16.729, mag: 4.15, ci: 1.02 }, // Lib HR 5908 46The Lib
    Star { sign: 6, ra: 14.9531, dec: -4.346, mag: 4.49, ci: 0.32 }, // Lib HR 5570 16 Lib
    Star { sign: 6, ra: 15.2037, dec: -19.792, mag: 4.54, ci: -0.08 }, // Lib HR 5652 24Iot1Lib
    Star { sign: 6, ra: 15.5696, dec: -10.064, mag: 4.62, ci: 1.01 }, // Lib HR 5777 37 Lib
    Star { sign: 6, ra: 15.6991, dec: -19.679, mag: 4.74, ci: 1.57 }, // Lib HR 5838 43Kap Lib
    Star { sign: 6, ra: 15.9698, dec: -14.279, mag: 4.88, ci: -0.10 }, // Lib HR 5941 48 Lib
    Star { sign: 6, ra: 15.0162, dec: -8.519, mag: 4.92, ci: 0.00 }, // Lib HR 5586 19Del Lib
    Star { sign: 6, ra: 14.8503, dec: -2.299, mag: 4.94, ci: 0.98 }, // Lib HR 5535 11 Lib
    Star { sign: 6, ra: 15.4033, dec: -10.322, mag: 4.94, ci: 0.44 }, // Lib HR 5723 31Eps Lib
    Star { sign: 6, ra: 15.6714, dec: -23.818, mag: 4.96, ci: 1.33 }, // Lib HR 5824 42 Lib
    Star { sign: 7, ra: 16.4901, dec: -26.432, mag: 0.96, ci: 1.83 }, // Sco HR 6134 21Alp Sco
    Star { sign: 7, ra: 17.5601, dec: -37.104, mag: 1.63, ci: -0.22 }, // Sco HR 6527 35Lam Sco
    Star { sign: 7, ra: 17.6220, dec: -42.998, mag: 1.87, ci: 0.40 }, // Sco HR 6553 The Sco
    Star { sign: 7, ra: 16.8361, dec: -34.293, mag: 2.29, ci: 1.15 }, // Sco HR 6241 26Eps Sco
    Star { sign: 7, ra: 16.0056, dec: -22.622, mag: 2.32, ci: -0.12 }, // Sco HR 5953 7Del Sco
    Star { sign: 7, ra: 17.7081, dec: -39.030, mag: 2.41, ci: -0.22 }, // Sco HR 6580 Kap Sco
    Star { sign: 7, ra: 16.0906, dec: -19.806, mag: 2.62, ci: -0.07 }, // Sco HR 5984 8Bet1Sco
    Star { sign: 7, ra: 17.5127, dec: -37.296, mag: 2.69, ci: -0.22 }, // Sco HR 6508 34Ups Sco
    Star { sign: 7, ra: 16.5981, dec: -28.216, mag: 2.82, ci: -0.25 }, // Sco HR 6165 23Tau Sco
    Star { sign: 7, ra: 15.9809, dec: -26.114, mag: 2.89, ci: -0.19 }, // Sco HR 5944 6Pi Sco
    Star { sign: 7, ra: 16.3531, dec: -25.593, mag: 2.89, ci: 0.13 }, // Sco HR 6084 20Sig Sco
    Star { sign: 7, ra: 17.7931, dec: -40.127, mag: 3.03, ci: 0.51 }, // Sco HR 6615 Iot1Sco
    Star { sign: 7, ra: 16.8645, dec: -38.047, mag: 3.08, ci: -0.20 }, // Sco HR 6247 Mu 1Sco
    Star { sign: 7, ra: 17.2026, dec: -43.239, mag: 3.33, ci: 0.41 }, // Sco HR 6380 Eta Sco
    Star { sign: 7, ra: 16.8723, dec: -38.017, mag: 3.57, ci: -0.21 }, // Sco HR 6252 Mu 2Sco
    Star { sign: 7, ra: 16.9097, dec: -42.361, mag: 3.62, ci: 1.37 }, // Sco HR 6271 Zet2Sco
    Star { sign: 8, ra: 18.4029, dec: -34.385, mag: 1.85, ci: -0.03 }, // Sgr HR 6879 20Eps Sgr
    Star { sign: 8, ra: 18.9211, dec: -26.297, mag: 2.02, ci: -0.22 }, // Sgr HR 7121 34Sig Sgr
    Star { sign: 8, ra: 19.0435, dec: -29.880, mag: 2.60, ci: 0.08 }, // Sgr HR 7194 38Zet Sgr
    Star { sign: 8, ra: 18.3499, dec: -29.828, mag: 2.70, ci: 1.38 }, // Sgr HR 6859 19Del Sgr
    Star { sign: 8, ra: 18.4662, dec: -25.422, mag: 2.81, ci: 1.04 }, // Sgr HR 6913 22Lam Sgr
    Star { sign: 8, ra: 19.1627, dec: -21.024, mag: 2.89, ci: 0.35 }, // Sgr HR 7264 41Pi Sgr
    Star { sign: 8, ra: 18.0968, dec: -30.424, mag: 2.99, ci: 1.00 }, // Sgr HR 6746 10Gam2Sgr
    Star { sign: 8, ra: 18.2938, dec: -36.762, mag: 3.11, ci: 1.56 }, // Sgr HR 6832 Eta Sgr
    Star { sign: 8, ra: 18.7609, dec: -26.991, mag: 3.17, ci: -0.11 }, // Sgr HR 7039 27Phi Sgr
    Star { sign: 8, ra: 19.1157, dec: -27.671, mag: 3.32, ci: 1.19 }, // Sgr HR 7234 40Tau Sgr
    Star { sign: 8, ra: 18.9622, dec: -21.107, mag: 3.51, ci: 1.18 }, // Sgr HR 7150 37Xi 2Sgr
    Star { sign: 8, ra: 19.0781, dec: -21.742, mag: 3.77, ci: 1.01 }, // Sgr HR 7217 39Omi Sgr
    Star { sign: 8, ra: 18.2294, dec: -21.059, mag: 3.86, ci: 0.23 }, // Sgr HR 6812 13Mu Sgr
    Star { sign: 8, ra: 19.3612, dec: -17.847, mag: 3.93, ci: 0.22 }, // Sgr HR 7340 44Rho1Sgr
    Star { sign: 8, ra: 19.3981, dec: -40.616, mag: 3.97, ci: -0.10 }, // Sgr HR 7348 Alp Sgr
    Star { sign: 8, ra: 19.3773, dec: -44.459, mag: 4.01, ci: -0.10 }, // Sgr HR 7337 Bet1Sgr
    Star { sign: 9, ra: 21.7840, dec: -16.127, mag: 2.87, ci: 0.29 }, // Cap HR 8322 49Del Cap
    Star { sign: 9, ra: 20.3502, dec: -14.781, mag: 3.08, ci: 0.79 }, // Cap HR 7776 9Bet Cap
    Star { sign: 9, ra: 20.3009, dec: -12.545, mag: 3.57, ci: 0.94 }, // Cap HR 7754 6Alp2Cap
    Star { sign: 9, ra: 21.6682, dec: -16.662, mag: 3.68, ci: 0.32 }, // Cap HR 8278 40Gam Cap
    Star { sign: 9, ra: 21.4444, dec: -22.411, mag: 3.74, ci: 1.00 }, // Cap HR 8204 34Zet Cap
    Star { sign: 9, ra: 21.0991, dec: -17.233, mag: 4.07, ci: -0.01 }, // Cap HR 8075 23The Cap
    Star { sign: 9, ra: 20.8637, dec: -26.919, mag: 4.11, ci: 1.64 }, // Cap HR 7980 18Ome Cap
    Star { sign: 9, ra: 20.7682, dec: -25.271, mag: 4.14, ci: 0.43 }, // Cap HR 7936 16Psi Cap
    Star { sign: 9, ra: 20.2941, dec: -12.508, mag: 4.24, ci: 1.07 }, // Cap HR 7747 5Alp1Cap
    Star { sign: 9, ra: 21.3708, dec: -16.834, mag: 4.28, ci: 0.90 }, // Cap HR 8167 32Iot Cap
    Star { sign: 9, ra: 21.1188, dec: -25.006, mag: 4.50, ci: 1.61 }, // Cap HR 8080 24 Cap
    Star { sign: 9, ra: 21.4787, dec: -21.807, mag: 4.51, ci: 0.91 }, // Cap HR 8213 36 Cap
    Star { sign: 9, ra: 21.6180, dec: -19.466, mag: 4.68, ci: -0.17 }, // Cap HR 8260 39Eps Cap
    Star { sign: 9, ra: 21.7110, dec: -18.866, mag: 4.73, ci: 0.88 }, // Cap HR 8288 43Kap Cap
    Star { sign: 9, ra: 20.3444, dec: -12.759, mag: 4.76, ci: -0.05 }, // Cap HR 7773 8Nu Cap
    Star { sign: 9, ra: 20.4810, dec: -17.814, mag: 4.78, ci: 0.38 }, // Cap HR 7822 11Rho Cap
    Star { sign: 10, ra: 21.5260, dec: -5.571, mag: 2.91, ci: 0.83 }, // Aqr HR 8232 22Bet Aqr
    Star { sign: 10, ra: 22.0964, dec: -0.320, mag: 2.96, ci: 0.98 }, // Aqr HR 8414 34Alp Aqr
    Star { sign: 10, ra: 22.9108, dec: -15.821, mag: 3.27, ci: 0.05 }, // Aqr HR 8709 76Del Aqr
    Star { sign: 10, ra: 23.1574, dec: -21.172, mag: 3.66, ci: 1.22 }, // Aqr HR 8812 88 Aqr
    Star { sign: 10, ra: 22.8769, dec: -7.580, mag: 3.74, ci: 1.64 }, // Aqr HR 8698 73Lam Aqr
    Star { sign: 10, ra: 20.7946, dec: -9.496, mag: 3.77, ci: 0.00 }, // Aqr HR 7950 2Eps Aqr
    Star { sign: 10, ra: 22.3609, dec: -1.387, mag: 3.84, ci: -0.05 }, // Aqr HR 8518 48Gam Aqr
    Star { sign: 10, ra: 23.3828, dec: -20.101, mag: 3.97, ci: 1.10 }, // Aqr HR 8892 98 Aqr
    Star { sign: 10, ra: 22.8265, dec: -13.593, mag: 4.01, ci: 1.57 }, // Aqr HR 8679 71Tau2Aqr
    Star { sign: 10, ra: 22.5893, dec: -0.118, mag: 4.02, ci: -0.09 }, // Aqr HR 8597 62Eta Aqr
    Star { sign: 10, ra: 22.2806, dec: -7.783, mag: 4.16, ci: 0.98 }, // Aqr HR 8499 43The Aqr
    Star { sign: 10, ra: 23.2649, dec: -9.088, mag: 4.21, ci: 1.11 }, // Aqr HR 8841 91Psi1Aqr
    Star { sign: 10, ra: 23.2387, dec: -6.049, mag: 4.22, ci: 1.56 }, // Aqr HR 8834 90Phi Aqr
    Star { sign: 10, ra: 22.1073, dec: -13.870, mag: 4.27, ci: -0.07 }, // Aqr HR 8418 33Iot Aqr
    Star { sign: 10, ra: 23.2984, dec: -9.182, mag: 4.39, ci: -0.15 }, // Aqr HR 8858 93Psi2Aqr
    Star { sign: 10, ra: 23.4341, dec: -20.642, mag: 4.39, ci: 1.47 }, // Aqr HR 8906 99 Aqr
    Star { sign: 11, ra: 1.5247, dec: 15.346, mag: 3.62, ci: 0.97 }, // Psc HR 437 99Eta Psc
    Star { sign: 11, ra: 23.2861, dec: 3.282, mag: 3.69, ci: 0.92 }, // Psc HR 8852 6Gam Psc
    Star { sign: 11, ra: 23.9885, dec: 6.863, mag: 4.01, ci: 0.42 }, // Psc HR 9072 28Ome Psc
    Star { sign: 11, ra: 23.6658, dec: 5.626, mag: 4.13, ci: 0.51 }, // Psc HR 8969 17Iot Psc
    Star { sign: 11, ra: 1.7566, dec: 9.158, mag: 4.26, ci: 0.96 }, // Psc HR 510 110Omi Psc
    Star { sign: 11, ra: 1.0491, dec: 7.890, mag: 4.28, ci: 0.96 }, // Psc HR 294 71Eps Psc
    Star { sign: 11, ra: 23.4661, dec: 6.379, mag: 4.28, ci: 1.07 }, // Psc HR 8916 10The Psc
    Star { sign: 11, ra: 2.0341, dec: 2.764, mag: 4.33, ci: 0.03 }, // Psc HR 596 113Alp Psc
    Star { sign: 11, ra: 0.0327, dec: -6.014, mag: 4.41, ci: 1.63 }, // Psc HR 9089 30 Psc
    Star { sign: 11, ra: 0.8114, dec: 7.585, mag: 4.43, ci: 1.50 }, // Psc HR 224 63Del Psc
    Star { sign: 11, ra: 1.6905, dec: 5.487, mag: 4.44, ci: 1.36 }, // Psc HR 489 106Nu Psc
    Star { sign: 11, ra: 23.7008, dec: 1.780, mag: 4.50, ci: 0.20 }, // Psc HR 8984 18Lam Psc
    Star { sign: 11, ra: 1.1943, dec: 30.090, mag: 4.51, ci: 1.09 }, // Psc HR 352 83Tau Psc
    Star { sign: 11, ra: 23.0646, dec: 3.820, mag: 4.53, ci: -0.12 }, // Psc HR 8773 4Bet Psc
    Star { sign: 11, ra: 0.0889, dec: -5.708, mag: 4.61, ci: 1.04 }, // Psc HR 3 33 Psc
    Star { sign: 11, ra: 1.8926, dec: 3.188, mag: 4.62, ci: 0.94 }, // Psc HR 549 111Xi Psc
];
