# Sicherheitsrichtlinie

[English](SECURITY.md) | Deutsch

## Geltungsbereich

Diese Richtlinie gilt für den Baustein `dist/else-notation.min.js`: den Parser mit dem eingebetteten Temml und marked.
Die Spezifikation (`dist/SPEC.md`, `dist/SPEC.de.md`) und die Konformitätstests (`dist/conformance.json`) sind Texte;
Fehler darin bitte als normales Issue melden („Fehler in der Spezifikation“).

## Sicherheitslücke melden

Eine Sicherheitslücke bitte **nicht** als öffentliches Issue melden, sondern vertraulich über GitHub:
Reiter „Security“, dann „Report a vulnerability“
(https://github.com/buendev/else-notation/security/advisories/new). Die Meldung sieht nur der Herausgeber.

Bitte angeben:

- die Release-Kennung (`ElseNotation.release` im Browser oder `release` in `dist/release.json`),
- die Eingabe oder die Seite, die das Problem auslöst,
- was passiert (zum Beispiel wird Skriptcode ausgeführt, die Seite hängt) und was zu erwarten wäre,
- Browser und Betriebssystem, bei Bedarf das Hilfsmittel (Screenreader, Braillezeile).

## Wie es weitergeht

Der Herausgeber bestätigt den Eingang, prüft die Meldung und behebt die Lücke in der Quelle des Bausteins. Die
Behebung erscheint mit dem nächsten Release in diesem Repo. Danach beschreibt ein Sicherheitshinweis (Security
Advisory) dieses Repos die Lücke, ebenso CHANGELOG.de.md, auf Wunsch mit dem Namen der meldenden Person.

Unterstützt wird nur das jeweils neueste Release; ältere Releases bekommen keine Korrekturen.

Lücken in Temml oder marked selbst bitte auch diesen Projekten melden. Der Baustein übernimmt korrigierte Fassungen
beider mit dem nächsten Release.
