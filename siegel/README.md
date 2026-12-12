# ELSE notation – seal

English | [Deutsch](README.de.md)

One seal in German and English. Colours and font as in else and Text. Set. Fly!: `#1F3864`, `#2E74B5`, `#B84A47`, font Luciole Bold as paths.
Behind the seal lies a white disc, slightly larger than the outer ring. The narrow white brim makes the seal stand
out on dark backgrounds (for example in dark mode); on a white background it does not show.

| | German | English |
|---|---|---|
| top | ELSE-NOTATION | ELSE NOTATION |
| claim at the bottom | LESBAR. EINDEUTIG. FÜR ALLE. | READABLE. UNAMBIGUOUS. FOR ALL. |
| capsule in the middle | 1.3 | 1.3 |
| braille | e (dots 1-5), n (dots 1-3-4-5) | the same |

The capsule states the version, as GOVERNANCE.md requires for the conformance mark. The alt text (`aria-label`) says it in full: "compatible with ELSE notation 1.3" (German "kompatibel mit ELSE-Notation 1.3").
To generate the seal for a new version, run this in the folder `siegel/`: `python source/build_siegel.py <fonts-folder> svg 1.4 --alle` (the fonts folder contains Luciole-Bold.ttf and Luciole-Bold-Italic.ttf; with `--alle` also PNG, WebP, PDF and EPS; needs fonttools, cairosvg and Pillow). The files are called `elsenotation_siegel_<de|en>…`.

| Folder | Content |
|---|---|
| `svg/` | vector, with the alt text as `aria-label` |
| `pdf/`, `eps/` | vector for printing and print shops |
| `png/` | 256, 512, 1024, 2048 px, transparent outside the white disc |
| `webp/` | 1024 px, for the web |

Minimum size: 30 mm in print or 160 px on screen.
Font: Luciole, CC BY 4.0, © 2024–2025 Laurent Bourcellier, Jonathan Fabreguettes, Daniel Flipo.
