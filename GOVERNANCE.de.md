# Governance

[English](GOVERNANCE.md) | Deutsch

## Wie ELSE-Notation entsteht und sich ändert

### 1. Wer entscheidet

- **Herausgeber** von ELSE-Notation ist Knut Büttner. Er entscheidet über die Spezifikation, die Konformitätstests und den Baustein.
- Ein Herausgeber hält die Notation einheitlich. So gibt es eine verlässliche Fassung, auf die Schulen, Verlage und Software bauen können.
- Ideen, Fragen und Kritik aus der Praxis sind willkommen und prägen die Notation. Jeder Vorschlag wird gelesen und beantwortet.
- Der Herausgeber begründet jede Entscheidung öffentlich im zugehörigen Issue.

### 2. Wie Vorschläge eingereicht werden

- Vorschläge, Fehlermeldungen und neue Testfälle kommen als **Issue** in dieses Repo. Dafür gibt es Vorlagen: „Neue Schreibweise“, „Fehler in der Spezifikation“, „Fehler im Baustein“, „Neuer Testfall“.
- Ein guter Vorschlag nennt die Eingabe, die erwartete Ausgabe (MathML) und den Anlass, zum Beispiel eine Formelsammlung, ein Schulbuch oder eine Braillezeile, auf der eine Formel falsch ankommt.
- Die Diskussion ist öffentlich. Jede und jeder kann mitreden.
- **Issues statt Pull Requests.** Jedes Release entsteht aus der Referenzumsetzung des Herausgebers, damit Spezifikation, Tests und Baustein immer zusammenpassen. Deshalb werden Änderungen dort umgesetzt und nicht per Pull Request in diesem Repo. Wer trotzdem einen Pull Request stellt, dessen Inhalt wird in ein Issue übernommen und dort aufgegriffen; es geht nichts verloren.
- Sicherheitslücken im Baustein bitte nicht als öffentliches Issue melden, sondern wie in "SECURITY.md" beschrieben.

### 3. Wie Entscheidungen fallen

1. Ein Issue wird geprüft: Ist die Schreibweise eindeutig, passt sie zu den Grundsätzen der Spezifikation, liest sie sich mit Screenreader und Braillezeile, und was ändert sie an bestehenden Dokumenten?
2. Der Herausgeber entscheidet: angenommen, abgelehnt oder zurückgestellt, mit Begründung.
3. Angenommenes wird **nur in der Referenzumsetzung** umgesetzt, mit Tests, und erscheint mit dem nächsten Release hier.

### 4. Versionen

ELSE-Notation folgt Semantic Versioning (SemVer 2.0.0), bezogen auf die Notation:

| Teil | Wann | Beispiel |
|---|---|---|
| Hauptversion (2.0.0) | Eine bisher gültige Eingabe ergibt eine andere Ausgabe oder wird abgelehnt. | Eine Schreibweise bekommt eine neue Bedeutung. |
| Nebenversion (1.3.0) | Neue Schreibweisen kommen hinzu, alle bisherigen Eingaben bleiben gleich. | Eine neue Funktion. |
| Fehlerversion (1.2.1) | Der Baustein weicht von der Spezifikation ab und wird ihr angeglichen, oder ein Text wird klarer. | Ein falscher Index wird korrigiert. |

- Jede Version erscheint als **Release** in diesem Repo: Spezifikation, Tests und Baustein, mit Änderungsliste und Signatur.
- Veraltete Schreibweisen werden nicht still entfernt. Sie stehen in der Liste „Altbestand“ mit der neuen Form und gelten mindestens bis zur nächsten Hauptversion weiter.
- Das Konformitätszeichen nennt immer die Fassung („kompatibel mit ELSE-Notation 1.3“).

### 5. Lizenzen

| Bestandteil | Lizenz | Datei |
|---|---|---|
| Spezifikation | CC BY-ND 4.0 (unverändert weitergeben) | LICENSES/CC-BY-ND-4.0.txt |
| Konformitätstests | CC BY 4.0 | LICENSES/CC-BY-4.0.txt |
| Baustein | Nutzungslizenz „unverändert nutzen erlaubt“, SPDX LicenseRef-else-notation | LICENSES/LicenseRef-else-notation.txt |
| Name und Konformitätszeichen | Lizenz für das Konformitätszeichen | KONFORMITAET.md |

Jede Datei trägt ihre SPDX-Kennung nach REUSE.

### 6. Beiträge und Rechte

Wer einen Vorschlag oder Testfall einreicht, erklärt sich damit einverstanden, dass der Herausgeber ihn für ELSE-Notation nutzen, ändern und unter den genannten Lizenzen veröffentlichen darf. Namen werden auf Wunsch in der Änderungsliste genannt.

### 7. Umgang miteinander

Sachlich, freundlich, barrierefrei. Beiträge, die Menschen herabsetzen, werden entfernt.

---
