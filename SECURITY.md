# Security policy

English | [Deutsch](SECURITY.de.md)

## Scope

This policy covers the component `dist/else-notation.min.js`: the parser together with the embedded Temml and marked.
The specification (`dist/SPEC.md`, `dist/SPEC.de.md`) and the conformance tests (`dist/conformance.json`) are documents;
please report errors in them as a normal issue ("Error in the specification").

## Reporting a vulnerability

Please **do not** report a security vulnerability as a public issue. Report it privately through GitHub instead:
tab "Security", then "Report a vulnerability"
(https://github.com/buendev/else-notation/security/advisories/new). Only the publisher sees the report.

Please include:

- the release identifier (`ElseNotation.release` in the browser, or `release` in `dist/release.json`),
- the input or the page that triggers the problem,
- what happens (for example script code is executed, the page hangs) and what you expected,
- browser and operating system, and assistive technology if relevant.

## What happens next

The publisher confirms receipt, examines the report and fixes the vulnerability in the source of the component. The fix
appears with the next release in this repository. After that release the vulnerability is described in a security
advisory of this repository and in CHANGELOG.md, naming the reporter if they wish.

Only the latest release is supported; fixes are not applied to older releases.

Vulnerabilities in Temml or marked themselves should also be reported to those projects. The component takes over
fixed versions of both with its next release.
