# ELSE-Notation – Siegel

[English](README.md) | Deutsch

Ein Siegel in Deutsch und Englisch. Farben und Schrift wie bei else und Text. Set. Fly!: `#1F3864`, `#2E74B5`, `#B84A47`, Schrift Luciole Bold als Pfade.
Hinter dem Siegel liegt eine weiße Scheibe, etwas größer als der äußere Ring. Der schmale weiße Rand hebt das Siegel
auf dunklem Grund ab (zum Beispiel im Dark Mode); auf weißem Grund fällt er nicht auf.

| | Deutsch | Englisch |
|---|---|---|
| oben | ELSE-NOTATION | ELSE NOTATION |
| Claim unten | LESBAR. EINDEUTIG. FÜR ALLE. | READABLE. UNAMBIGUOUS. FOR ALL. |
| Kapsel Mitte | 1.3 | 1.3 |
| Punktschrift | e (Punkte 1-5), n (Punkte 1-3-4-5) | dieselben |

Die Kapsel nennt die Fassung, wie GOVERNANCE.de.md es für das Konformitätszeichen verlangt. Der Alt-Text (`aria-label`) sagt es ausgeschrieben: „kompatibel mit ELSE-Notation 1.3“ (englisch „compatible with ELSE notation 1.3“).
Für eine neue Fassung im Ordner `siegel/` so neu erzeugen: `python source/build_siegel.py <Schriftordner> svg 1.4 --alle` (der Schriftordner enthält Luciole-Bold.ttf und Luciole-Bold-Italic.ttf; mit `--alle` auch PNG, WebP, PDF und EPS; braucht fonttools, cairosvg und Pillow). Die Dateien heißen `elsenotation_siegel_<de|en>…`.

| Ordner | Inhalt |
|---|---|
| `svg/` | Vektor, mit Alt-Text als `aria-label` |
| `pdf/`, `eps/` | Vektor für Druck und Druckerei |
| `png/` | 256, 512, 1024, 2048 px, außerhalb der weißen Scheibe transparent |
| `webp/` | 1024 px, für das Web |

Mindestgröße: 30 mm im Druck bzw. 160 px am Bildschirm.
Schrift: Luciole, CC BY 4.0, © 2024–2025 Laurent Bourcellier, Jonathan Fabreguettes, Daniel Flipo.
