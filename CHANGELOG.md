# Changes

English | [Deutsch](CHANGELOG.de.md)

## 24 December 2026: simpler and shorter (notation and component stay at 1.3.0)

- **Tone:** ELSE notation is meant as a suggestion and an attempt, not as a set of rules. The texts now say so.
- **Comparison with LaTeX** comes first; long paragraphs of details have become short hints.
- **Overview:** the image that did not load is gone. The LaTeX column shows every backslash again.
- **Ideas and criticism** are welcome by email to info@buen.dev instead of as issues.
- **Vector arrow:** smaller gap between letter and bracket, for example in vec(r)(t).

## 15 December 2026: overview page

- **Try it yourself:** the overview https://buendev.github.io/else-notation/ links to the input example right below
  the heading.
- **File names** such as conformance.json appear on the overview again without the message “Character not allowed”.

## 14 December 2026: examples (notation and component stay at 1.3.0)

- **New example** examples/input.html: type a formula and see it rendered, with a link to the overview of all notations.
- **Minimal example** examples/minimal.html now set in the fonts Luciole and Luciole Math.
- Both examples are also online, for example https://buendev.github.io/else-notation/examples/input.html.
- **Input example checked with a screen reader** (NVDA): the formula is a tab stop of its own, Enter opens formula
  navigation. Instead of the formula the page briefly announces “Formula rendered” or the error message, because a
  live region reads MathML only as a string of characters.
- **Error message** at the end of incomplete input now says “end of input” instead of the abbreviation EOF.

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
