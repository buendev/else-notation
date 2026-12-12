# Governance

English | [Deutsch](GOVERNANCE.de.md)

> **Translation.** This English version is a translation. The German version (GOVERNANCE.de.md) is binding.

## How ELSE notation is made and changed

### 1. Who decides

- The **publisher** of ELSE notation is Knut Büttner. The publisher decides on the specification, the conformance tests and the component.
- One publisher keeps the notation consistent, so that there is one reliable version that schools, publishers and software can build on.
- Ideas, questions and criticism from users are welcome and shape the notation. Every proposal is read and answered.
- The publisher explains every decision publicly in the corresponding issue.

### 2. How proposals are submitted

- Proposals, bug reports and new test cases come as an **issue** in this repository. There are templates for this: "New notation", "Error in the specification", "Bug in the component", "New test case".
- A good proposal states the input, the expected output (MathML) and the reason, for example a formula collection, a school textbook or a braille display on which a formula arrives wrongly.
- The discussion is public. Anyone can join in.
- **Issues instead of pull requests.** Every release is generated from the publisher's reference implementation, so that specification, tests and component always match. That is why changes are made there, not by pull request in this repository. If you open a pull request anyway, its content is carried over into an issue and taken up there, so nothing is lost.
- Please do not report security vulnerabilities in the component as a public issue, but as described in "SECURITY.md".

### 3. How decisions are made

1. An issue is examined: Is the notation unambiguous, does it fit the principles of the specification, does it read well with a screen reader and a braille display, and what does it change in existing documents?
2. The publisher decides: accepted, rejected or deferred, with reasons.
3. What is accepted is implemented **only in the reference implementation**, with tests, and appears here with the next release.

### 4. Versions

ELSE notation follows Semantic Versioning (SemVer 2.0.0), applied to the notation:

| Part | When | Example |
|---|---|---|
| Major version (2.0.0) | An input that was valid so far gives a different output or is rejected. | A notation gets a new meaning. |
| Minor version (1.3.0) | New notations are added; all previous inputs stay the same. | A new function. |
| Patch version (1.2.1) | The component deviates from the specification and is brought into line with it, or a text becomes clearer. | A wrong subscript is corrected. |

- Every version appears as a **release** in this repository: specification, tests and component, with a list of changes and a signature.
- Outdated notations are not removed silently. They are listed under "legacy notations" (Altbestand) together with the new form and remain valid at least until the next major version.
- The conformance mark always states the version ("compatible with ELSE notation 1.3").

### 5. Licences

| Component | Licence | File |
|---|---|---|
| Specification | CC BY-ND 4.0 (share unchanged) | LICENSES/CC-BY-ND-4.0.txt |
| Conformance tests | CC BY 4.0 | LICENSES/CC-BY-4.0.txt |
| Component | Licence "use unchanged permitted", SPDX LicenseRef-else-notation | LICENSES/LicenseRef-else-notation.txt |
| Name and conformance mark | Licence for the conformance mark | KONFORMITAET.md |

Every file carries its SPDX identifier according to REUSE.

### 6. Contributions and rights

Anyone who submits a proposal or test case agrees that the publisher may use it for ELSE notation, change it and publish it under the licences stated. Names are mentioned in the list of changes on request.

### 7. How we treat each other

Objective, friendly, accessible. Contributions that disparage people are removed.

---
