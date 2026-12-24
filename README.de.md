# ELSE-Notation

[English](README.md) | Deutsch

<img src="siegel/svg/elsenotation_siegel_de.svg" width="160" alt="Siegel: kompatibel mit ELSE-Notation 1.3">

Die ELSE-Notation ist ein Vorschlag, Mathe als einfachen Text zu tippen: unkompliziert zu schreiben und gut zu lesen, auch
mit Screenreader und Braillezeile. Sie baut auf AsciiMath auf. Sie ist ein Versuch und kein Regelwerk; Ideen und Kritik sind
willkommen.

| Gemeint ist | ELSE-Notation | LaTeX |
|---|---|---|
| Bruch | `(a+b)/(a-b)` | `\frac{a + b}{a - b}` |
| Dritte Wurzel | `root(3)(x)` | `\sqrt[3]{x}` |
| Integral | `int_0^1 (x^2) dx` | `\int_{0}^{1} (x^{2})\,dx` |
| Spaltenvektor | `vec(1;2;3)` | `\begin{pmatrix}1\\2\\3\end{pmatrix}` |
| Matrix | `mat((a;b)(c;d))` | `\begin{pmatrix}a & b\\ c & d\end{pmatrix}` |

- [Alle Schreibweisen mit gesetzten Formeln](https://buendev.github.io/else-notation/de/)
- [Selbst ausprobieren](https://buendev.github.io/else-notation/examples/input.de.html)

## In eine eigene Seite einbinden

`dist/else-notation.min.js` als einziges Skript laden, dann:

```js
ElseNotation.convertMathExpression('(a+b)/(a-b)', true).mathml  // eine Formel, true = abgesetzt
ElseNotation.renderDocument(text).html                          // Markdown mit Formeln in Backticks
```

Ein Server ist nicht nötig. Vollständige Beispiele: `examples/minimal.de.html` und `examples/input.de.html`.

- **Dezimalpunkt statt Komma:** `data-number-format="point"` am `html`-Element setzen.
- **Sprache der Formeln:** kommt aus dem `lang`-Attribut des `html`-Elements, ohne Angabe Deutsch.
- **Enthalten sind** Temml und marked. Lädt die Seite sie schon selbst, bleiben deren Fassungen unberührt.

## Was wo liegt

| Datei | Inhalt | Lizenz |
|---|---|---|
| `dist/SPEC.de.md`, `dist/SPEC.md` | Alle Schreibweisen im Vergleich mit LaTeX | CC BY-ND 4.0 |
| `dist/conformance.json` | Dieselben Beispiele als Testfälle für Entwickler | CC BY 4.0 |
| `dist/else-notation.min.js` | Der Baustein | [LICENSE.md](LICENSE.md); Temml und marked: MIT |
| `dist/mathcat/` | Braillecode ELSE für MathCAT | MIT |
| `examples/`, `docs/` | Beispiele und Webseite | CC BY-ND 4.0; Schrift Luciole: CC BY 4.0, Luciole Math: SIL OFL 1.1 |
| `siegel/` | Siegel als Bild | [KONFORMITAET.md](KONFORMITAET.md) |

Wer die Notation in einem eigenen Programm umsetzt und die Testfälle besteht, darf das Siegel zeigen (KONFORMITAET.md).

Mitreden: [GOVERNANCE.de.md](GOVERNANCE.de.md). Sicherheitslücke melden: [SECURITY.de.md](SECURITY.de.md). Änderungen:
[CHANGELOG.de.md](CHANGELOG.de.md). Bei den Lizenztexten gilt die deutsche Fassung.

Herausgeber: Knut Büttner. Ideen, Fragen und Kritik gern per Mail an [info@buen.dev](mailto:info@buen.dev).
