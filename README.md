# ELSE notation

English | [Deutsch](README.de.md)

<img src="siegel/svg/elsenotation_siegel_en.svg" width="160" alt="Seal: compatible with ELSE notation 1.3">

ELSE notation is a suggestion for typing maths as plain text: simple to write, easy to read, also with a screen reader and
a braille display. It builds on AsciiMath. It is an attempt, not a set of rules; ideas and criticism are welcome.

| Meaning | ELSE notation | LaTeX |
|---|---|---|
| Fraction | `(a+b)/(a-b)` | `\frac{a + b}{a - b}` |
| Cube root | `root(3)(x)` | `\sqrt[3]{x}` |
| Integral | `int_0^1 (x^2) dx` | `\int_{0}^{1} (x^{2})\,dx` |
| Column vector | `vec(1;2;3)` | `\begin{pmatrix}1\\2\\3\end{pmatrix}` |
| Matrix | `mat((a;b)(c;d))` | `\begin{pmatrix}a & b\\ c & d\end{pmatrix}` |

- [All notations with rendered formulas](https://buendev.github.io/else-notation/)
- [Try it yourself](https://buendev.github.io/else-notation/examples/input.html)

## Using it in your own page

Load `dist/else-notation.min.js` as the only script, then:

```js
ElseNotation.convertMathExpression('(a+b)/(a-b)', true).mathml  // one formula, true = display
ElseNotation.renderDocument(text).html                          // Markdown with formulas in backticks
```

No server is needed. Complete examples: `examples/minimal.html` and `examples/input.html`.

- **Decimal point instead of comma:** set `data-number-format="point"` on the `html` element.
- **Language of the formulas:** taken from the `lang` attribute of the `html` element, German if there is none.
- **Included:** Temml and marked. If your page already loads them, your versions are left alone.

## What is where

| File | Content | Licence |
|---|---|---|
| `dist/SPEC.md`, `dist/SPEC.de.md` | All notations compared with LaTeX | CC BY-ND 4.0 |
| `dist/conformance.json` | The same examples as test cases for developers | CC BY 4.0 |
| `dist/else-notation.min.js` | The component | [LICENSE.md](LICENSE.md); Temml and marked: MIT |
| `dist/mathcat/` | Braille code ELSE for MathCAT | MIT |
| `examples/`, `docs/` | Examples and website | CC BY-ND 4.0; font Luciole: CC BY 4.0, Luciole Math: SIL OFL 1.1 |
| `siegel/` | Seal as an image | [KONFORMITAET.md](KONFORMITAET.md) |

If your own program supports the notation and passes the test cases, it may show the seal (KONFORMITAET.md).

Join in: [GOVERNANCE.md](GOVERNANCE.md). Report a vulnerability: [SECURITY.md](SECURITY.md). Changes:
[CHANGELOG.md](CHANGELOG.md). For the licence texts the German version applies.

Publisher: Knut Büttner. Ideas, questions and criticism are welcome by email to [info@buen.dev](mailto:info@buen.dev).
