# ELSE-Notation 1.3.0

[English](SPEC.md) | Deutsch

Normative Beschreibung der ELSE-Notation, eines Standards für die Mathe-Eingabe als Text. Stand: Referenzumsetzung, Commit 2b6cff6a5291.

- **Zielformat:** MathML Core (W3C). Der Weg führt über LaTeX als Zwischenform: Spalte „LaTeX“ ist normativ, das MathML in
  `conformance.json` entsteht daraus mit temml.
- **Grundlage:** erweitertes AsciiMath-Profil mit deutschem Dezimalkomma; Semikolon trennt Felder.
- **Konformität:** Eine Umsetzung ist konform, wenn sie für jede Zeile in `conformance.json` aus `input` dasselbe `latex`
  (Leerraum zählt nicht) oder dasselbe MathML erzeugt.
- **Sprachen:** Dies ist der deutsche Master. Die englische Fassung SPEC.md ist eine Übersetzung aus derselben Quelle,
  Zeile für Zeile geprüft: Eingabe und LaTeX sind gleich, nur Text in Anführungszeichen ist übersetzt, und Wörter, die der
  Parser in der Sprache der Seite setzt („für“ in Fallunterscheidungen, auf englischen Seiten „for“), stehen dort englisch.
  `conformance.json` übernimmt Eingabe, LaTeX und MathML aus dieser Fassung.
- **Herausgeber:** Knut Büttner. Änderungen nur über Releases der ELSE-Notation, Vorschläge über Issues (GOVERNANCE.de.md).
- **Lizenz dieser Datei:** CC BY-ND 4.0. Konformitätstests: CC BY 4.0. Baustein: LicenseRef-else-notation.

Argumente von Funktionen und Verteilungen, Elemente einer Menge und Grenzen eines Intervalls trennt das Semikolon, in der Eingabe und in der gesetzten Formel: B(25; 0,2), min(0,5; 1,5), {1; 2; 3,5}, [1; 2,3]. Das Komma ist Dezimalzeichen. Eine Eingabe wie [1,2,3] ist mehrdeutig; sie wird nicht gesetzt, der Parser meldet den Fehler. Beim Zahlenformat Dezimalpunkt steht in der gesetzten Formel das Komma: B(25, 0.2).

## Mathematik

### Grundelemente

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Zahl | 2 | `2` | 2 |
| Dezimalzahl | 3,5 | `3,5` | 3{,}5 |
| Variable | x | `x` | x |
| Konstante π | pi | `pi` | \pi |
| Eulersche Zahl | e | `e` | e |
| Konstante mal Variable | 2 pi r | `2 pi r` | 2\pi r |
| Klammern | (x+1) | `(x+1)` | (x + 1) |

### Vergleiche & Relationen

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Gleich | a=b | `a=b` | a = b |
| Offenes Ergebnis (Aufgabe) | 3+5= | `3+5=` | 3 + 5 = |
| Ungleich | a!=b | `a!=b` | a \neq b |
| Kleiner / größer | x<y | `x<y` | x < y |
| Kleiner oder gleich | x<=y | `x<=y` | x \le y |
| Größer oder gleich | x>=y | `x>=y` | x \ge y |
| Plus-Minus | x +- 3 | `x +- 3` | x \pm 3 |
| Verteilt wie (Stochastik) | X sim B(n;0,3) | `X sim B(n;0,3)` | X \sim B(n; 0{,}3) |
| Ungefähr gleich | pi ~~ 3,14 | `pi ~~ 3,14` | \pi \approx 3{,}14 |
| Identisch gleich, kongruent modulo | a -= b | `a -= b` | a \equiv b |
| Ungefähr (Fortsetzungszeile) | ~~ 45 [mg] | `~~ 45 [mg]` | {} \approx 45\,[\text{mg}] |
| Gegen +∞ | x -> oo | `x -> oo` | x \to \infty |
| Gegen -∞ | x -> -oo | `x -> -oo` | x \to -\infty |

### Arithmetik

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Addition | a+b | `a+b` | a + b |
| Subtraktion | a-b | `a-b` | a - b |
| Multiplikation | a*b | `a*b` | a \cdot b |
| Division einfach | a/b | `a/b` | \frac{a}{b} |
| Bruchschreibweise | (a+b)/(a-b) | `(a+b)/(a-b)` | \frac{a + b}{a - b} |
| Gemischter Bruch | mixed(4;3;5) | `mixed(4;3;5)` | 4\frac{3}{5} |
| Teilt | 3 mid 12 | `3 mid 12` | 3 \mid 12 |
| Teilt nicht | 5 !mid 12 | `5 !mid 12` | 5 \nmid 12 |
| Potenz | x^2 | `x^2` | x^{2} |
| Index | a_(n-1) | `a_(n-1)` | a_{n - 1} |
| Doppelindex | x_(1,2) | `x_(1,2)` | x_{1, 2} |
| Index aus Ziffer und Buchstabe | a_1n | `a_1n` | a_{1n} |
| Dezimalzahl im Index | f_(0,5)(x) | `f_(0,5)(x)` | f_{0{,}5}(x) |
| Fakultät | n! | `n!` | n! |
| Quadratwurzel | sqrt(x) | `sqrt(x)` | \sqrt{x} |
| n-te Wurzel | root(3)(x) | `root(3)(x)` | \sqrt[3]{x} |
| Betrag | abs(x) | `abs(x)` | \lvert x\rvert |
| Abrunden | floor(x) | `floor(x)` | \lfloor x\rfloor |
| Aufrunden | ceil(x) | `ceil(x)` | \lceil x\rceil |
| Rest / Modulo | mod(a;b) | `mod(a;b)` | a\bmod b |
| Minimum | min(a;b) | `min(a;b)` | \min(a; b) |
| Maximum | max(a;b) | `max(a;b)` | \max(a; b) |
| ggT | gcd(a;b) | `gcd(a;b)` | \gcd(a; b) |
| kgV | lcm(a;b) | `lcm(a;b)` | \operatorname{lcm}(a; b) |
| Ganzzahldivision | 8:4 | `8:4` | 8 \mathbin{:} 4 |
| Runden | round(x) | `round(x)` | \operatorname{round}(x) |
| Prozent | 100% | `100%` | 100\% |

Ein Index ohne Klammer reicht über die Buchstaben und Ziffern, die ohne Lücke folgen: a_mn, a_m1 und a_1n sind je ein Index. Hinter einer Ziffer gilt das nur für die Indexbuchstaben i bis n; a_1x bleibt das Produkt aus a_1 und x. Im geklammerten Index sind zwei einzelne Ziffern von 1 bis 9 mit Komma ein Doppelindex: x_(1,2). Jede andere Zahl mit Komma bleibt eine Dezimalzahl, zum Beispiel 0,5 oder 1,25. Mit einem Leerzeichen hinter dem Komma ist es immer ein Doppelindex: a_(1, 5).

Hochzahl und Index klammert man rund: x^(2), a_(n-1). Geschweifte Klammern ohne Semikolon direkt nach ^ oder _, wie in LaTeX, ersetzt die Eingabe durch runde und sagt das an; in älteren Dokumenten werden sie ebenso gelesen. Sonst stehen geschweifte Klammern für eine Menge.

### Funktionen

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Sinus | sin(x) | `sin(x)` | \sin(x) |
| Kosinus | cos(x) | `cos(x)` | \cos(x) |
| Tangens | tan(x) | `tan(x)` | \tan(x) |
| Arkussinus | arcsin(x) | `arcsin(x)` | \arcsin(x) |
| Arkuskosinus | arccos(x) | `arccos(x)` | \arccos(x) |
| Arkustangens | arctan(x) | `arctan(x)` | \arctan(x) |
| Kotangens | cot(deg(45)) | `cot(deg(45))` | \cot(45^{\circ}) |
| Gradzahl (freistehend) | 45° | `45°` | 45^{\circ} |
| Exponentialfunktion | exp(x) | `exp(x)` | \exp(x) |
| Natürlicher Logarithmus | ln(x) | `ln(x)` | \ln(x) |
| Logarithmus zur Basis 10 | log(x) | `log(x)` | \log(x) |
| Logarithmus zur Basis a | log_(a)(x) | `log_(a)(x)` | \log_{a}(x) |
| Umkehrfunktion | f^(-1)(x) | `f^(-1)(x)` | f^{-1}(x) |
| Verkettung | f @ g | `f @ g` | f \circ g |
| Verkettung mit Argument | (f @ g)(x) | `(f @ g)(x)` | (f \circ g)(x) |

Die Basis des Logarithmus gehört in Klammern: log_(a)(x). Ohne Klammern zieht der Index alles Folgende an sich; die Zeile wird ohne Fehlermeldung falsch gesetzt.

Der Exponent (-1) direkt vor dem Argument ist die Umkehrfunktion: f^(-1)(x). Jeder andere geklammerte Exponent vor dem Argument ist die Ableitung dieser Ordnung, f^(2)(x) (siehe Analysis).

### Analysis

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Grenzwert | lim_(x->a) f(x) | `lim_(x->a) f(x)` | \lim_{x \to a} f(x) |
| Grenzwert, rechtsseitig | lim_(x->0^+) f(x) | `lim_(x->0^+) f(x)` | \lim_{x \to 0^{+}} f(x) |
| Grenzwert, linksseitig | lim_(x->a^-) f(x) | `lim_(x->a^-) f(x)` | \lim_{x \to a^{-}} f(x) |
| Ableitung 1. Ordnung | f'(x) | `f'(x)` | f'(x) |
| Ableitung 2. Ordnung | f''(x) | `f''(x)` | f''(x) |
| Ableitung 3. Ordnung | f'''(x) | `f'''(x)` | f'''(x) |
| Ableitung n. Ordnung (Expo-Schreibweise) | f^(2)(x) | `f^(2)(x)` | f^{(2)}(x) |
| Ableitung, Quotientenschreibweise | (dy)/(dx) | `(dy)/(dx)` | \frac{dy}{dx} |
| Summe | sum_(i=1)^n a_i | `sum_(i=1)^n a_i` | \sum_{i = 1}^{n} a_{i} |
| Produkt | prod_(i=1)^n a_i | `prod_(i=1)^n a_i` | \prod_{i = 1}^{n} a_{i} |
| Integral, bestimmt | int_a^b (f(x)) dx | `int_a^b (f(x)) dx` | \int_{a}^{b} (f(x))\,dx |
| Integral, mit Zahlen | int_0^1 (x^2) dx | `int_0^1 (x^2) dx` | \int_{0}^{1} (x^{2})\,dx |
| Integral, allgemein | int(f(x);x) | `int(f(x);x)` | \int f(x)\,dx |
| Integral, allgemein (alt.) | int f(x) dx | `int f(x) dx` | \int f(x)\,dx |
| Auswertungsklammer (Hauptsatz) | [F(x)]_a^b | `[F(x)]_a^b` | [F(x)]_{a}^{b} |
| Fallunterscheidung | cases((x^2::x>=0)(-x::x<0)) | `cases((x^2::x>=0)(-x::x<0))` | \begin{cases}x^{2} & \text{für } x \ge 0\\ -x & \text{für } x < 0\end{cases} |
| Gleichungssystem | cases((x+y=2)(x-y=0)) | `cases((x+y=2)(x-y=0))` | \begin{cases}x + y = 2\\ x - y = 0\end{cases} |
| Lambda / Abbildung | lambda(x;x^2) | `lambda(x;x^2)` | x\mapsto x^{2} |
| Indizierte Funktion (Kurvenschar) | f_n(x) | `f_n(x)` | f_{n}(x) |
| Indizierte Funktion mit Argument | K_1(t) | `K_1(t)` | K_{1}(t) |
| Partielle Ableitung | (del f)/(del x) | `(del f)/(del x)` | \frac{\partial f}{\partial x} |
| Nabla-Operator | nabla f | `nabla f` | \nabla f |
| Gradient | grad(f) | `grad(f)` | \operatorname{grad}(f) |
| Divergenz | div(vec(F)) | `div(vec(F))` | \operatorname{div}(\vec{F}) |
| Rotation | rot(vec(F)) | `rot(vec(F))` | \operatorname{rot}(\vec{F}) |
| Rotation (englisch curl) | curl(vec(F)) | `curl(vec(F))` | \operatorname{rot}(\vec{F}) |
| Doppelintegral | iint_D (f(x;y)) dA | `iint_D (f(x;y)) dA` | \iint_{D} (f(x; y))\,dA |
| Dreifachintegral | iiint_V (f) dV | `iiint_V (f) dV` | \iiint_{V} (f)\,dV |
| Kurvenintegral, geschlossen | oint_C (f) ds | `oint_C (f) ds` | \oint_{C} (f)\,ds |
| Faltung (Sternoperator) | f ** g | `f ** g` | f \ast g |
| Vektorwertige Funktion | vec(r)(t) | `vec(r)(t)` | \vec{r}(t) |
| Funktion mit Dach | hat(N)(t) | `hat(N)(t)` | \hat{N}(t) |
| Kurvenintegral mit Vektordifferential | int_C vec(F)*d vec(r) | `int_C vec(F)*d vec(r)` | \int_{C} \vec{F} \cdot d\vec{r} |
| Doppelintegral ohne Grenzen | iint f dA | `iint f dA` | \iint f\,dA |

Beim bestimmten Integral gehört der Integrand in Klammern: int_a^b (f(x)) dx. Ohne Klammern bricht die Zeile ab, sobald rechts etwas folgt. Unendlich heißt oo bzw. -oo.

iint, iiint und oint schreibt man wie int: Grenzen mit _ und ^, der Integrand in Klammern, das Differential dahinter. del ist das runde d der partiellen Ableitung, nabla der Nabla-Operator. grad, div und rot (auch curl) werden aufrecht gesetzt; curl erscheint als rot. Zwei Sterne \*\* sind der Sternoperator, etwa für die Faltung; eine Potenz schreibt man mit ^. Folgt auf \*\* eine Zahl (x\*\*2), fragt die Vorschau nach, ob x^2 gemeint ist. Das Rechenfeld rechnet weder \*\* noch grad, div und rot.

Ohne Grenzen steht hinter iint, iiint und oint wie bei int der Integrand und dann das Differential: iint f dA, iint f dx dy. Das Differential darf ein Vektor sein, d vec(r); mit Malpunkt davor ist es ein Faktor des Skalarprodukts: int_C vec(F)\*d vec(r). Ein Vektorpfeil über einem einzelnen Namen darf ein Argument bekommen: vec(r)(t) ist die vektorwertige Funktion r an der Stelle t, mehrere Argumente trennt das Semikolon, vec(r)(u;v). Ebenso darf ein Name mit Dach ein Argument bekommen: hat(N)(t) ist die Einheitsnormale an der Stelle t. vec(1;2;3) bleibt der Spaltenvektor, und zwei Klammern direkt hintereinander wie (x-1)(x+2) bleiben ein Fehler; dort fehlt der Malpunkt.

cases ohne :: ist ein Gleichungssystem: die Gleichungen untereinander mit der geschweiften Klammer links, ohne „für“. Stehen in einem cases Zeilen mit und ohne ::, trägt nur die Zeile mit :: ihre Bedingung mit „für“; eine Zeile ohne :: steht allein, etwa der letzte Fall mit Text: cases((x::x>0)(0 "sonst")).

### Lineare Algebra

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Skalarprodukt | vec(a)*vec(b) | `vec(a)*vec(b)` | \vec{a} \cdot \vec{b} |
| Betrag (Vektorlänge) | abs(vec(a)) | `abs(vec(a))` | \lvert \vec{a}\rvert |
| Skalarprodukt mit Winkelklammern | <<u;v>> | `<<u;v>>` | \langle u; v\rangle |
| Norm (Vektor) | norm(vec(a)) | `norm(vec(a))` | \lVert \vec{a}\rVert |
| Spaltenvektor | vec(1;2;3) | `vec(1;2;3)` | \begin{pmatrix}1\\2\\3\end{pmatrix} |
| Vektor mit Name | vec(p)=vec(x;y;z-3) | `vec(p)=vec(x;y;z-3)` | \vec{p} = \begin{pmatrix}x\\y\\z - 3\end{pmatrix} |
| Matrix | mat((a;b)(c;d)) | `mat((a;b)(c;d))` | \begin{pmatrix}a & b\\ c & d\end{pmatrix} |
| Erweiterte Matrix | mat((a;b::c)(d;e::f)) | `mat((a;b::c)(d;e::f))` | \left(\begin{array}{cc\|c}a & b & c\\ d & e & f\end{array}\right) |
| Matrix mit Punkten | mat((a_11;...;a_1n)(vdots;ddots;vdots)(a_m1;...;a_mn)) | `mat((a_11;...;a_1n)(vdots;ddots;vdots)(a_m1;...;a_mn))` | \begin{pmatrix}a_{11} & \ldots & a_{1n}\\ \vdots & \ddots & \vdots\\ a_{m1} & \ldots & a_{mn}\end{pmatrix} |
| Determinante | det(A) | `det(A)` | \det(A) |
| Vektorpfeil | vec(a) | `vec(a)` | \vec{a} |
| Vektorprodukt | vec(a) xx vec(b) | `vec(a) xx vec(b)` | \vec{a} \times \vec{b} |

### Stochastik

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Binomialkoeffizient | binom(n;k) | `binom(n;k)` | \binom{n}{k} |
| Binomialkoeffizient (Alias) | binco(n;k) | `binco(n;k)` | \binom{n}{k} |
| Fakultät | n! | `n!` | n! |
| Wahrscheinlichkeit | P(X <= k) | `P(X <= k)` | \mathrm{P}(X \le k) |
| Bedingte Wahrscheinlichkeit | P(A \| B) | `P(A \| B)` | \mathrm{P}(A \mid B) |
| Bedingte Wahrscheinlichkeit (IQB-Form) | P_A(B) | `P_A(B)` | \mathrm{P}_{A}(B) |
| Binomialverteilung (IQB-Form) | P_p^n(X = k) | `P_p^n(X = k)` | \mathrm{P}_{p}^{n}(X = k) |
| Varianz | Var(X) | `Var(X)` | \operatorname{Var}(X) |
| Dichte der Normalverteilung | phi(x) | `phi(x)` | \varphi(x) |
| Verteilungsangabe | X sim B(n;p) | `X sim B(n;p)` | X \sim B(n; p) |
| Binomialverteilung, P(X = k) | dbinom(n;p;k) | `dbinom(n;p;k)` | \operatorname{dbinom}(n; p; k) |
| Kumulierte Binomialverteilung, P(X <= k) | cbinom(n;p;k) | `cbinom(n;p;k)` | \operatorname{cbinom}(n; p; k) |
| Quantil der Binomialverteilung | qbinom(q;n;p) | `qbinom(q;n;p)` | \operatorname{qbinom}(q; n; p) |
| Hypergeometrisch, P(X = k) | dhyper(N;M;n;k) | `dhyper(N;M;n;k)` | \operatorname{dhyper}(N; M; n; k) |
| Hypergeometrisch kumuliert, P(X <= k) | chyper(N;M;n;k) | `chyper(N;M;n;k)` | \operatorname{chyper}(N; M; n; k) |
| Poisson, P(X = k) | dpoisson(~l;k) | `dpoisson(~l;k)` | \operatorname{dpoisson}(\lambda; k) |
| Poisson kumuliert, P(X <= k) | cpoisson(~l;k) | `cpoisson(~l;k)` | \operatorname{cpoisson}(\lambda; k) |
| Normalverteilung, Dichte | dnormal(x;mu;sigma) | `dnormal(x;mu;sigma)` | \operatorname{dnormal}(x; \mu; \sigma) |
| Kumulierte Normalverteilung | cnormal(x;mu;sigma) | `cnormal(x;mu;sigma)` | \operatorname{cnormal}(x; \mu; \sigma) |
| Quantil der Normalverteilung | qnormal(q;mu;sigma) | `qnormal(q;mu;sigma)` | \operatorname{qnormal}(q; \mu; \sigma) |
| Zufallszahl von 1 bis n | rand(n) | `rand(n)` | \operatorname{rand}(n) |
| Zufallsliste, k Zahlen von 1 bis n | rand(n;k) | `rand(n;k)` | \operatorname{rand}(n; k) |
| Häufigkeitstabelle einer Liste | frequency(rand(n;k)) | `frequency(rand(n;k))` | \operatorname{frequency}(\operatorname{rand}(n; k)) |
| Anzahl eines Werts in einer Liste | frequency(rand(n;k);w) | `frequency(rand(n;k);w)` | \operatorname{frequency}(\operatorname{rand}(n; k); w) |

binom(n;k) ist ausschließlich der Binomialkoeffizient (Alias: binco). Die Verteilungen tragen ein Präfix: d = Einzelwahrscheinlichkeit bzw. Dichte, c = kumuliert, q = Quantil. Für λ ist die Kurzform ~l zu verwenden, weil lambda die Abbildung bezeichnet.

Das P der Wahrscheinlichkeit steht aufrecht, auch mit Index. Kursiv bleibt es dort, wo kein Wahrscheinlichkeitsoperator gemeint ist: bei Punktnamen mit Koordinaten, P(1|2), und bei Funktionen mit kleinem Argument, P(t).

### Mengen & Logik

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Menge | set(1;2;3;4) | `set(1;2;3;4)` | \{1; 2; 3; 4\} |
| Menge (Kurzschreibweise) | {1;2;3} | `{1;2;3}` | \{1; 2; 3\} |
| Menge mit Bedingung | set(x::"x ist Primzahl") | `set(x::"x ist Primzahl")` | \{x\mid \text{x ist Primzahl}\} |
| Element von | 3 in P | `3 in P` | 3 \in P |
| Nicht Element von | 4 !in P | `4 !in P` | 4 \notin P |
| Echte Teilmenge | A sub B | `A sub B` | A \subset B |
| Teilmenge oder gleich | A sube B | `A sube B` | A \subseteq B |
| Vereinigung | A uu B | `A uu B` | A \cup B |
| Durchschnitt | A nn B | `A nn B` | A \cap B |
| Differenzmenge | A \ B | `A \ B` | A \backslash B |
| Leere Menge | O/ | `O/` | \emptyset |
| Potenzmenge | powset(P) | `powset(P)` | \mathcal{P}(P) |
| Schreibschrift | cc(L) | `cc(L)` | \mathcal{L} |
| Schreibschrift mit Argument | cc(L)(f) | `cc(L)(f)` | \mathcal{L}(f) |
| Negation | not A | `not A` | \neg A |
| Konjunktion | A and B | `A and B` | A \land B |
| Disjunktion | A or B | `A or B` | A \lor B |
| Implikation | A => B | `A => B` | A \Rightarrow B |
| Äquivalenz | A <=> B | `A <=> B` | A \Leftrightarrow B |
| Allquantor | AA x | `AA x` | \forall x |
| Existenzquantor | EE x | `EE x` | \exists x |
| Negation nach einem Pfeil | p => not q | `p => not q` | p \Rightarrow \neg q |

cc(L) setzt einen lateinischen Buchstaben in Schreibschrift, wie in ASCIIMath, etwa für die Laplace-Transformation cc(L)(f). In der Marburger Mathematikschrift steht davor Punkt 5 als Ankündigung einer besonderen typografischen Auszeichnung (BSKDL Mathematikschrift 2015, 3.4); im Punktschriftdruck erklärt das eine Anmerkung des Übertragers vor der ersten Formel mit Schreibschrift. Steht ein gewöhnlicher Buchstabe direkt daneben (a cc(L)) oder steht die Schreibschrift in einem Index oder Exponenten, wird die Formel nicht übertragen, weil das Regelwerk dafür kein Zeichen nennt. not darf hinter jedem Pfeil und jeder Relation stehen: p => not q, p <=> not q, p and not q.

### Zahlenmengen

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Natürliche Zahlen | NN | `NN` | \mathbb{N} |
| Natürliche Zahlen mit 0 | NN_0 | `NN_0` | \mathbb{N}_0 |
| Ganze Zahlen | ZZ | `ZZ` | \mathbb{Z} |
| Ganze Zahlen ≥ 0 | ZZ_0 | `ZZ_0` | \mathbb{Z}_0 |
| Negative ganze Zahlen mit 0 | ZZ_0^- | `ZZ_0^-` | \mathbb{Z}_0^- |
| Positive ganze Zahlen mit 0 | ZZ_0^+ | `ZZ_0^+` | \mathbb{Z}_0^+ |
| Rationale Zahlen | QQ | `QQ` | \mathbb{Q} |
| Reelle Zahlen | RR | `RR` | \mathbb{R} |
| Positive reelle Zahlen | RR^+ | `RR^+` | \mathbb{R}^{+} |
| Positive reelle Zahlen mit 0 | RR_0^+ | `RR_0^+` | \mathbb{R}_{0}^{+} |
| Komplexe Zahlen | CC | `CC` | \mathbb{C} |

### Intervalle

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Abgeschlossenes Intervall | [0; 1] | `[0; 1]` | [0; 1] |
| Offenes Intervall | ]0; 1[ | `]0; 1[` | ]0; 1[ |
| Halboffenes Intervall (links offen) | ]0; 1] | `]0; 1]` | ]0; 1] |
| Halboffenes Intervall (rechts offen) | [0; 1[ | `[0; 1[` | [0; 1[ |
| Intervall bis Unendlich | [0; oo[ | `[0; oo[` | [0; \infty[ |

Zwischen den Grenzen steht das Semikolon, in der Eingabe und in der gesetzten Formel. Das Komma ist Dezimalzeichen, deshalb trennt es keine Grenzen: [0,5; 1,5].

Beim Zahlenformat Dezimalpunkt trennt das Komma, wie international üblich: [0.5, 1.5].

### Geometrie

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Überstreichung | bar(AB) | `bar(AB)` | \overline{AB} |
| Dreieck | triangle(ABC) | `triangle(ABC)` | \triangle ABC |
| Winkel | angle(BAC) | `angle(BAC)` | \angle\,BAC |
| Parallel | g \|\| h | `g \|\| h` | g \parallel h |
| Nicht parallel | g !\|\| h | `g !\|\| h` | g \nparallel h |
| Senkrecht | g _\|_ h | `g _\|_ h` | g \perp h |
| Kongruent | triangle(ABC) ~= triangle(DEF) | `triangle(ABC) ~= triangle(DEF)` | \triangle ABC \cong \triangle DEF |
| Punkt (2D) | P(1\|2) | `P(1\|2)` | P(1 \mid 2) |
| Punkt (3D) | P(1\|2\|3) | `P(1\|2\|3)` | P(1 \mid 2 \mid 3) |
| Unbenannter Punkt (3D) | (1\|2\|3) | `(1\|2\|3)` | (1 \mid 2 \mid 3) |
| Punkt mit Index | S_(12)(0\|-3\|0) | `S_(12)(0\|-3\|0)` | S_{12}(0 \mid -3 \mid 0) |
| Bildpunkt (Spiegelung, Projektion) | A' | `A'` | A' |
| Zweites Bild | A'' | `A''` | A'' |
| Bildpunkt mit Koordinaten | A'(3\|4\|5) | `A'(3\|4\|5)` | A'(3 \mid 4 \mid 5) |
| Bildpunkt mit Index | A_1'(3\|4) | `A_1'(3\|4)` | A_{1}'(3 \mid 4) |
| Bilddreieck | A'B'C' | `A'B'C'` | A'B'C' |
| Bildgerade | g' | `g'` | g' |
| Parametrische Gerade | L=set(vec(0,8+0,4*t;0,2+0,6*t;t)::t in RR) | `L=set(vec(0,8+0,4*t;0,2+0,6*t;t)::t in RR)` | L = \{\begin{pmatrix}0{,}8 + 0{,}4 \cdot t\\0{,}2 + 0{,}6 \cdot t\\t\end{pmatrix}\mid t \in \mathbb{R}\} |

Der Strich hinter einem Funktionsnamen ist die Ableitung, hinter einem Punkt-, Geraden- oder Ebenennamen das Bild einer Abbildung: f'(x) gegenüber A'(3|4). Typografische Apostrophe aus Word und das Prime-Zeichen werden wie der gerade Apostroph gelesen.

### Komplexe Zahlen

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Konjugiert komplex | conj(z) | `conj(z)` | \bar{z} |
| Konjugiert komplex (Stern) | z^* | `z^*` | z^{\ast} |

### Text in Formeln

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Textliteral | "Hallo" | `"Hallo"` | \text{Hallo} |
| Texteinschub in Formel | x in RR "mit" x > 0 | `x in RR "mit" x > 0` | x \in \mathbb{R}\;\text{mit}\;x > 0 |
| Lücke (rot gesetzt) | 5 - ? | `5 - ?` | 5 - \class{else-gap}{\text{?}} |
| Lücke im Exponenten | x^(5*?) | `x^(5*?)` | x^{5 \cdot \class{else-gap}{\text{?}}} |

Das Fragezeichen ist in einer Formel immer eine Lücke. Die Sprachausgabe sagt "Fragezeichen", der Punktschrift-Druck setzt das Vollzeichen und erklärt es in einer Anmerkung. Im Fließtext ist ? ein Satzzeichen; dort schreibt man die Lücke kursiv: \_?\_. Die früheren Schreibweisen \_xxx\_ und \_...\_ sowie Kästchen wie □ sind in Formeln keine Lücke mehr und werden mit einem Hinweis abgelehnt.

### Griechische Buchstaben

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Griechisch α | alpha | `alpha` | \alpha |
| Griechisch β | beta | `beta` | \beta |
| Griechisch γ | gamma | `gamma` | \gamma |
| Griechisch Ω | Omega | `Omega` | \Omega |
| Griechisch φ | phi | `phi` | \varphi |
| Griechisch φ (ausgeschrieben) | varphi | `varphi` | \varphi |
| Griechisch α (Kurzform) | ~a | `~a` | \alpha |
| Griechisch β (Kurzform) | ~b | `~b` | \beta |
| Griechisch φ (Kurzform) | ~f | `~f` | \varphi |
| Griechisch χ (Kurzform) | ~c | `~c` | \chi |
| Lambda (Kurzform klein) | ~l | `~l` | \lambda |
| Lambda (Kurzform groß) | ~L | `~L` | \Lambda |

## Chemie

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Summenformel (Wasser) | H_2O | `H_2O` | H_{2}O |
| Chemisches Ion | Na^+ | `Na^+` | Na^{+} |
| Chemisches Ion | Cl^- | `Cl^-` | Cl^{-} |
| Chemisches Ion (2-wertig) | Ca^(2+) | `Ca^(2+)` | Ca^{2+} |
| Chemisches Ion (komplex) | SO_4^(2-) | `SO_4^(2-)` | SO_{4}^{2-} |
| Chemisches Ion | H_3O^+ | `H_3O^+` | H_{3}O^{+} |
| Chemisches Ion | OH^- | `OH^-` | OH^{-} |
| Ion mit variabler Ladung | A^"n+" | `A^"n+"` | A^{\text{n+}} |
| Reaktionspfeil | A -> B | `A -> B` | A \to B |
| Gleichgewichtspfeil | a*A + b*B rlh c*C + d*D | `a*A + b*B rlh c*C + d*D` | a \cdot A + b \cdot B \rightleftharpoons c \cdot C + d \cdot D |

Feste Ladungszahlen stehen geklammert, Ca^(2+); variable Ladungszahlen gehören in Anführungszeichen, A^"n+" — geklammert wären sie ein Parserfehler.

## Sonderfälle & Fortgeschrittene Schreibweisen

### Äquivalenzumformungen (Schritt-Notation)

Nach einer Gleichung kann mit einem senkrechten Strich ein Rechenschritt angehängt werden, der zeigt, was auf beiden Seiten angewendet wird – üblich beim Vorrechnen von Umformungen.

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Schritt: Wurzel ziehen | x=8 \|^(1/3) | `x=8 \|^(1/3)` | x = 8 \quad \mid {}^{\frac{1}{3}} |

Weitere Operatoren nach dem Strich sind ebenso möglich, z. B. \*2, -3, :5, entsprechend der jeweiligen Rechenart.

### Zeilenfortsetzung

Beginnt eine Zeile direkt mit einem Vergleichsoperator, wird sie als Fortsetzung der vorherigen Gleichung gelesen – die linke Seite muss nicht wiederholt werden:

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Fortsetzung mit = | =2*8 | `=2*8` | {} = 2 \cdot 8 |
| Fortsetzung mit <= | <= 5 | `<= 5` | {} \le 5 |

Funktioniert ebenso mit >=, !=, => und ~~ am Zeilenanfang.

### Satzzeichen am Formelende

Ein einzelner Punkt oder ein einzelnes Komma am Ende einer Formel ist ein Satzzeichen des Satzes, direkt angehängt oder nach einem Leerzeichen. Es steht hinter der Formel und gehört nicht zur Rechnung. 3,5 bleibt eine Dezimalzahl, drei Punkte bleiben die Auslassung, das Fragezeichen bleibt die Lücke.

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Punkt am Satzende | f(x) = x^2. | `f(x) = x^2.` | f(x) = x^{2}\mathpunct{.} |
| Komma im Satz | x = 3, | `x = 3,` | x = 3\mathpunct{,} |

### Einheiten- und Label-Suffix

Ein Ausdruck in eckigen Klammern am Ende einer Formel hängt eine Einheit oder ein Label an:

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Einheit (Bruch) | x [kg/m] | `x [kg/m]` | x\,\class{else-unit}{[\mathrm{kg}/\mathrm{m}]} |
| Nummerierung/Label | x [1] | `x [1]` | x\,[1] |

Im Rechenfeld gilt: Außerhalb eckiger Klammern ist jeder Buchstabe eine Variable, nie eine Einheit. 2a, 3t und 5m sind also Zahl mal Variable. Eine Einheit steht nur in eckigen Klammern am Ende der Formel und wird beim Rechnen unverändert an das Ergebnis gehängt: 3*4 [m] ergibt 12 [m]. Das Rechenfeld rechnet die Einheit nicht um und rechnet nicht mit gemischten Einheiten. Das Ergebnis steht hinter dem Pfeil => als Formel in Backticks, mehrere Lösungen mit or verbunden (x = 2 or x = -2), Lösungen von solve und nsolve als set(...), Vektoren als vec(...) und Matrizen als mat(...).

### Formelblock-Titel und Teilaufgaben

Ein eigener, mehrzeiliger Formelblock kann einen Titel bekommen, der als Bildunterschrift erscheint. Der Titel steht in der ersten Zeile des Blocks, direkt hinter dem Wort math, zum Beispiel "math Aufgabe 3". Zeilen innerhalb des Blocks, die mit „a) ", „b) " usw. beginnen, bekommen eigene Teilaufgaben-Marken – praktisch für mehrteilige Aufgaben, bei denen jede Teilaufgabe einzeln referenzierbar bleiben soll.

Als Marke am Zeilenanfang gelten „a) ", „1) ", „1. ", „(1) " und „(a) ", jeweils mit einem Leerzeichen danach. Die Marke bleibt so stehen, wie sie im Original steht, und wird nie als Teil der Formel gelesen. Zwei Ausnahmen schützen echte Terme: „(1) + 2" (eingeklammerte Zahl, danach ein Operator) ist ein Term, und Dezimalzahlen wie 1.5 oder 3,5 haben keine Lücke und sind Zahlen.

Beispiel: Der Block unten trägt den Titel „Aufgabe 3" und hat drei Teilaufgaben.

``` math Aufgabe 3
a) log_(2)(8)
b) log_(3)(27)
c) log_(10)(1000)
```

### Linienprobe für Funktionsgraphen

Eine Probe der drei Linienarten taktiler Funktionsgraphen in ihrer Reihenfolge: f gestrichelt, g gepunktet, h strich-punkt-punktiert (beim SpotDot-Export: f durchgezogen, g gestrichelt, h gepunktet). Die Zeile in die Eingabe setzen und mit Alt + Umschalt + B als Grafik erzeugen:

plot(f(x) = x^2; g(x) = (1/4)*x^2; h(x) = -x^2 + 1; xMin=-3; xMax=3; yMin=-3; yMax=10; title=Linienprobe; labelMode=braille; output=fuser; grid=true; gridValues=true; export=pdf-landscape)
