# Änderungen

[English](CHANGELOG.md) | Deutsch

## 24. Dezember 2026: einfacher und kürzer (Notation und Baustein bleiben bei 1.3.0)

- **Ton:** Die ELSE-Notation versteht sich als Vorschlag und Versuch, nicht als Regelwerk. Die Texte sagen das jetzt auch so.
- **Vergleich mit LaTeX** steht am Anfang; lange Absätze mit Einzelheiten sind kurzen Hinweisen gewichen.
- **Übersicht:** Das Bild, das nicht angezeigt wurde, ist entfernt. Die LaTeX-Spalte zeigt wieder jeden Backslash.
- **Ideen und Kritik** gern per Mail an info@buen.dev statt als Issue.
- **Vektorpfeil:** kleinere Lücke zwischen Buchstabe und Klammer, zum Beispiel bei vec(r)(t).

## 15. Dezember 2026: Übersichtsseite

- **Selbst ausprobieren:** Die Übersicht https://buendev.github.io/else-notation/ verweist gleich unter der Überschrift
  auf das Beispiel mit Eingabefeld.
- **Dateinamen** wie conformance.json stehen auf der Übersicht wieder ohne die Meldung „Unerlaubtes Zeichen“.

## 14. Dezember 2026: Beispiele (Notation und Baustein bleiben bei 1.3.0)

- **Neues Beispiel** examples/input.de.html: Formel eintippen und gesetzt sehen, mit Link auf die Übersicht aller
  Schreibweisen.
- **Minimalbeispiel** examples/minimal.de.html jetzt in den Schriften Luciole und Luciole Math.
- Beide Beispiele stehen auch online, zum Beispiel https://buendev.github.io/else-notation/examples/input.de.html.
- **Eingabebeispiel mit Screenreader geprüft** (NVDA): Die Formel ist ein eigener Tab-Halt, Enter öffnet die
  Formelnavigation. Statt der Formel meldet die Seite kurz „Formel gesetzt“ oder die Fehlermeldung, denn eine
  Live-Region liest MathML nur als Zeichenkette vor.
- **Fehlermeldung** am Ende einer unfertigen Eingabe nennt jetzt „Ende der Eingabe“ statt des Kürzels EOF.

## 1.3.0 (11. Dezember 2026): erste öffentliche Fassung

- **Spezifikation** auf Deutsch (`dist/SPEC.de.md`, maßgeblich) und Englisch (`dist/SPEC.md`), Zeile für Zeile
  abgeglichen, sodass Eingabe und LaTeX in beiden Sprachen übereinstimmen.
- **Konformitätstests** (`dist/conformance.json`): Eingabe, erwartetes LaTeX und erwartetes MathML, Abschnitt und Thema
  auf Englisch und Deutsch.
- **Baustein** `dist/else-notation.min.js`: eine Skriptdatei mit Temml und marked, legt `window.ElseNotation` an. Läuft
  offline, braucht keinen Server.
- **Braille-Code ELSE für MathCAT** (`dist/mathcat`): Regeln, Patch und Tests.
- **Konformitätszeichen:** das Siegel „kompatibel mit ELSE-Notation 1.3“ auf Deutsch und Englisch, als SVG, PNG, WebP,
  PDF und EPS, auf hellem und dunklem Grund erkennbar.
- **Übersicht** aller Schreibweisen mit gesetzten Formeln unter https://buendev.github.io/else-notation/de/.
- Issue-Vorlagen für neue Schreibweisen, Fehler in der Spezifikation, Fehler im Baustein und neue Testfälle.
