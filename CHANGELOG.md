# Changes

English | [Deutsch](CHANGELOG.de.md)

## 1.3.0 (11 December 2026): first public version

- **Specification** in German (`dist/SPEC.de.md`, the master) and English (`dist/SPEC.md`), checked row by row so that
  input and LaTeX match in both languages.
- **Conformance tests** (`dist/conformance.json`): input, expected LaTeX and expected MathML, with section and topic in
  English and German.
- **Component** `dist/else-notation.min.js`: one script file with Temml and marked, creates `window.ElseNotation`. Works
  offline, needs no server.
- **Braille code ELSE for MathCAT** (`dist/mathcat`): rules, patch and tests.
- **Conformance mark:** the seal "compatible with ELSE notation 1.3" in German and English, as SVG, PNG, WebP, PDF and
  EPS, readable on light and dark backgrounds.
- **Overview** of all notations with rendered formulas on https://buendev.github.io/else-notation/.
- Issue templates for new notations, errors in the specification, bugs in the component and new test cases.
