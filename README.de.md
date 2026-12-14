# ELSE-Notation

[English](README.md) | Deutsch

<img src="siegel/svg/elsenotation_siegel_de.svg" width="160" alt="Siegel: kompatibel mit ELSE-Notation 1.3">

Die ELSE-Notation (englisch ELSE notation) ist ein Standard für die Mathe-Eingabe als Text: lesbar für Menschen, eindeutig für Maschinen, gut auf
Screenreader und Braillezeile. Herausgeber: Knut Büttner.

| Datei | Inhalt | Lizenz |
|---|---|---|
| `dist/SPEC.md` (en), `dist/SPEC.de.md` (de) | Spezifikation (Eingabe, Ausgabe, LaTeX als Zwischenform, Zielformat MathML Core); die deutsche Fassung ist der Master, die englische eine Übersetzung, Zeile für Zeile geprüft | CC BY-ND 4.0 |
| `dist/conformance.json` | Konformitätstests: Eingabe, erwartetes LaTeX, erwartetes MathML; Abschnitt und Thema englisch (`section`, `topic`) und deutsch (`section_de`, `topic_de`) | CC BY 4.0 |
| `dist/else-notation.min.js` | der Parser als fertiger Baustein (`window.ElseNotation`), mit Temml und marked | LicenseRef-else-notation (LICENSE.md); Temml und marked: MIT |
| `dist/release.json` | Version, Commit, SHA-256 aller Dateien | – |
| `dist/mathcat/` | Braillecode ELSE für MathCAT: Regeln, Patch und Tests (Englisch, mit eigener README.md) | MIT (`dist/mathcat/LICENSE-MathCAT.txt`) |
| `CHANGELOG.md` (en), `CHANGELOG.de.md` (de) | Änderungen je Fassung | CC BY-ND 4.0 |
| `examples/minimal.html` (en), `examples/minimal.de.html` (de) | Minimalbeispiel: bindet den Baustein in eine Seite ein | CC BY-ND 4.0 |
| examples/input.html (en), examples/input.de.html (de) | Zweites Beispiel: Eingabefeld für eine Formel, die Ausgabe folgt beim Tippen | CC BY-ND 4.0 |
| docs/ | Website des Standards (GitHub Pages): Übersicht aller Schreibweisen, die Beispiele und der Baustein zum Ausprobieren, Schriften in docs/fonts/ | Übersicht und Beispiele: CC BY-ND 4.0; Baustein: LicenseRef-else-notation; Schrift Luciole: CC BY 4.0, Luciole Math: SIL OFL 1.1 |
| `siegel/` | Konformitätszeichen als Bild, Deutsch und Englisch (SVG, PNG, WebP, PDF, EPS), mit Erzeugerskript | LicenseRef-else-notation-siegel; Schrift Luciole: CC BY 4.0 |

Jedes Release erzeugt der Herausgeber aus seiner Referenzumsetzung, damit Spezifikation, Tests und Baustein immer
zusammenpassen. Vorschläge und Fragen sind als Issue willkommen (GOVERNANCE.de.md).

Weitere Texte: GOVERNANCE.de.md (wie über den Standard entschieden und wie er versioniert wird), SECURITY.de.md (wie man
eine Sicherheitslücke im Baustein meldet), LICENSE.md (Lizenz des Bausteins), KONFORMITAET.md (Lizenz für das Konformitätszeichen). Zu jedem englischen Text gibt es daneben
die deutsche Fassung (`*.de.md`). Wo es einen Rechtstext in beiden Sprachen gibt, ist die deutsche Fassung maßgeblich,
die englische eine Übersetzung.

## Baustein in eine Seite einbinden

Das Minimalbeispiel `examples/minimal.de.html` zeigt alles in einer Datei (englisch: `examples/minimal.html`). Schritt für Schritt:

1. `dist/else-notation.min.js` als einziges Skript laden. Es enthält Temml (erzeugt das MathML aus LaTeX) und marked
   (setzt den Text mit den Formeln zu HTML), beide unverändert und unter der MIT-Lizenz (Hinweise im Kopf der Datei), und
   legt `window.ElseNotation` an. Lädt die Seite `temml` oder `marked` schon selbst, bleiben deren Fassungen unberührt;
   der Baustein setzt die beiden globalen Namen nur, wenn sie fehlen.
2. `ElseNotation.renderDocument(text)` aufrufen. Der Text ist Markdown; Formeln stehen in Backticks (`` `x^2` ``) oder in
   einem Block mit der Kennung `math` (drei Backticks, dann `math`). Zurück kommt ein Objekt: `html` enthält die Seite mit
   MathML, `collector` die einzelnen Formeln.

Die Seite im Browser öffnen genügt; ein Server und ein Netz sind nicht nötig. Text und Formeln stehen in Luciole und
Luciole Math; die Seiten laden beide Schriften aus docs/fonts/. Der Baustein läuft auch ohne sie, mit den Schriften der
eigenen Seite.

Das zweite Beispiel examples/input.de.html (englisch: examples/input.html) wandelt eine Formel beim Tippen um und
verweist auf die Übersicht aller Schreibweisen. Beide Beispiele online: https://buendev.github.io/else-notation/examples/minimal.de.html
und https://buendev.github.io/else-notation/examples/input.de.html.

Weitere Angaben zum Baustein:

- `ElseNotation.convertMathExpression(eingabe, anzeigeModus)` wandelt eine einzelne Formel (ohne Markdown) um und liefert
  `linear`, `latex` und `mathml`. `anzeigeModus` ist `true` für abgesetzte, `false` für Formeln im Fließtext.
- `ElseNotation.release` nennt die Release-Kennung (dieselbe wie `release` in `dist/release.json`).
- Zahlenformat: Standard ist das Dezimalkomma. Auf englischen Seiten `data-number-format="point"` am `html`-Element setzen,
  dann gilt `3.5` und `f(a, b)`.
- Sprache: Die Formeln tragen die Sprache aus dem `lang`-Attribut des `html`-Elements, ohne Angabe Deutsch.

## Konformitätszeichen

Ein Produkt, das die Konformitätstests einer Fassung besteht, darf das Siegel dieser Fassung tragen (Lizenz für das Konformitätszeichen, KONFORMITAET.md).
Die Kapsel in der Mitte nennt die Fassung, der Alt-Text sagt sie ausgeschrieben („kompatibel mit ELSE-Notation 1.3“, englisch „compatible with ELSE notation 1.3“).
Dateien, Mindestgröße und Neuerzeugung für eine neue Fassung: `siegel/README.de.md`. Das Siegel wird nicht verändert,
nur als Ganzes verkleinert oder vergrößert.

Übersicht aller Schreibweisen mit gesetzten Formeln: https://buendev.github.io/else-notation/de/ (englisch:
https://buendev.github.io/else-notation/).

Kontakt: github@buen.dev
