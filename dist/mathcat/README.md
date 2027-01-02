# MathCAT braille code "ELSE"

A braille code for [MathCAT](https://github.com/daisy/MathCAT) that writes MathML in ELSE notation, a standard for maths input as text (specified in SPEC.md of this repository). It is ASCIIMath with a few differences, so readers who know ASCIIMath feel at home at once.

**Status:** built and tested against daisy/MathCAT commit f44ec1d2 (main of 1 January 2027, 0.8.0-alpha.1), ready to be included in MathCAT.

## What it offers

- ELSE as a braille code of its own in MathCAT, next to ASCIIMath and the other text codes.
- In NVDA, ELSE appears in Settings → Math → Braille code without any change to NVDA, also with zipped rules.
- The rules build on the ASCIIMath rules and contain only the differences. Improvements to ASCIIMath reach ELSE automatically.
- Any braille code can include files of another code, also from zipped rules as the NVDA add-on ships them.
- 170 braille tests, and the complete MathCAT test suite passes with the patch.

## Files

| File | Content |
|---|---|
| mathcat-else.patch | The complete change as one patch against f44ec1d2: the rules folder, the registration of the code in "src/braille.rs" (same cleanup as ASCIIMath, same cell width as the other text codes), the feature "braille-else" in "Cargo.toml", ELSE among the text codes in "Rules/Braille/shared\_rules.yaml", includes across folders in "src/speech.rs" with their test, the braille tests and the counting tool |
| Rules/Braille/ELSE/ | The four rule files, the same as in the patch |
| tests\_else.rs | The braille tests, the same file as "tests/braille/ELSE/once.rs" in the patch |
| braille\_cells.rs | Counts braille cells per braille code for a list of MathML expressions, the same file as "examples/braille\_cells.rs" in the patch |
| LICENSE-MathCAT.txt | MIT licence of MathCAT, from whose ASCIIMath rules the ELSE rules are derived |

## Integration

ELSE is a folder of its own, "Rules/Braille/ELSE", as Neil Soiffer suggested. Each of its four files pulls in the corresponding ASCIIMath file with "- include:" and contains only the differences.

How the files combine:

- "ELSE\_Rules.yaml": rules with names of their own (else-…) come before the include, so they are tried before the ASCIIMath rules for the same tag. Rules after the include that have the name and tag of an ASCIIMath rule replace it. Two ASCIIMath rules that ELSE does not use are switched off with "match: false()".
- "unicode.yaml" and "unicode-full.yaml": the ASCIIMath table, followed by the characters that differ. For a duplicate character the last entry wins, and MathCAT writes a log message.
- "definitions.yaml": the ASCIIMath definitions, followed by the complete lists "AddSpacing" and "FunctionNames", which replace the included lists of the same name.

The ELSE tests in MathCAT's test suite make sure that ELSE output stays as specified when ASCIIMath changes.

Rule names start with "else-", test names with "else\_". Units carry the class "else-unit" in the MathML.

## Includes across folders ("src/speech.rs")

The NVDA add-on ships the rules as one zip file per folder and unpacks a folder when it is needed. With the patch, an include that points into another folder ("../ASCIIMath/…") also unpacks the folder of the included file. This lets any braille code build on another one, not only ELSE. The test "include\_unzips\_target\_directory" covers it.

Checked with rules zipped as in the add-on ("package-rules", with and without "--minimize", ELSE as the first code): 200 of 200 expressions come out correctly, with the same output as with unzipped rules.

## Tests

- 170 braille tests in MathCAT's format. 82 use MathML as produced by the ELSE parser. 88 (else\_en\_…) use MathML as found in English textbooks (bold vectors, square matrices, punctuation, function application without brackets and so on) and check that it is written as ELSE notation: the notation records meaning, not typography.
- Full MathCAT test suite with the patch applied ("cargo test --release"): 14,868 passed, 0 failed, 893 skipped (marked "ignore" in MathCAT itself). "cargo test --release --test braille ELSE": 170 of 170.
- On the MathMLData corpus (236,463 distinct expressions) every expression gets an ELSE output.
- SHA-256 of mathcat-else.patch: 6654d5be0701e629771ec149041d7b3f6e9f4f51fcca1418a13004ae794d7282.

## Build and test

Rust is installed via rustup.

    git clone https://github.com/daisy/MathCAT.git
    cd MathCAT
    git checkout f44ec1d2
    git apply /path/to/mathcat-else.patch
    cargo test --test braille ELSE
    cargo test --release

On Windows, clone with "core.autocrlf=false". MathCAT's own ".gitattributes" asks for CRLF in ".rs" and ".yaml" files, so git shows CRLF in the new files after applying; this does not come from the patch.

The NVDA add-on lists every folder under "Rules/Braille" that contains a "\_Rules.yaml" file, also when zipped. A MathCAT release containing ELSE therefore offers the code there without further changes.

## Live test in NVDA

Tested on 10 December 2026 with a real NVDA, not only the engine, with the patch in its version for b6bbaec. The version for f44ec1d2 has been tested with the engine, not yet live in NVDA.

- **Build:** daisy/MathCAT b6bbaec with the patch of that date, and NSoiffer/MathCATForPython built against it exactly like its own
  release job (rust-64): "libmathcat\_py.pyd" for 64-bit Windows, Python 3.13. The ELSE tests pass in Rust and through
  the Python binding NVDA uses.
- **NVDA:** a portable copy of NVDA 2026.3.2 with "libmathcat\_py.pyd" and "include\\nvda-mathcat\\assets\\Rules"
  replaced. NVDA logs "MathCAT 0.7.15-alpha.1 installed", and ELSE shows up in Settings → Math → Braille code.
- **Sample:** 1,000 random expressions (fixed seed) from the MathMLData corpus (canonicalized, at least three leaves),
  displayed in Chrome; each "&lt;math&gt;" element focused via UI Automation and the NVDA braille viewer read twice.
- **Result:** 999 of 1,000 show exactly the engine's ELSE output on the braille line (complete, or as the start of a
  longer output where the viewer's line of 40 cells ends); stable reading, no error in the NVDA log. The last one, an
  empty pair of braces, is written as the empty set "O/" by the rule "else-empty-set", which has its own test.
