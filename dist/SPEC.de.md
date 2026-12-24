# ELSE-Notation 1.3.0

[English](SPEC.md) | Deutsch

Die ELSE-Notation ist ein Vorschlag, Mathe als einfachen Text zu tippen: unkompliziert zu schreiben und gut zu lesen, auch
mit Screenreader und Braillezeile. Sie baut auf AsciiMath auf. Sie ist ein Versuch und kein Regelwerk; nehmen Sie, was hilft.

## Vergleich mit LaTeX

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Bruchschreibweise | (a+b)/(a-b) | `(a+b)/(a-b)` | \frac{a + b}{a - b} |
| n-te Wurzel | root(3)(x) | `root(3)(x)` | \sqrt\[3\]{x} |
| Integral, mit Zahlen | int\_0^1 (x^2) dx | `int_0^1 (x^2) dx` | \int\_{0}^{1} (x^{2})\\,dx |
| Spaltenvektor | vec(1;2;3) | `vec(1;2;3)` | \begin{pmatrix}1\\\2\\\3\end{pmatrix} |
| Matrix | mat((a;b)(c;d)) | `mat((a;b)(c;d))` | \begin{pmatrix}a & b\\\ c & d\end{pmatrix} |
| Gleichungssystem | cases((x+y=2)(x-y=0)) | `cases((x+y=2)(x-y=0))` | \begin{cases}x + y = 2\\\ x - y = 0\end{cases} |

Die Beispiele nutzen das Dezimalkomma, deshalb trennt ein Semikolon mehrere Werte: vec(0,5; 2).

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
| Kleiner / größer | x\<y | `x<y` | x \< y |
| Kleiner oder gleich | x\<=y | `x<=y` | x \le y |
| Größer oder gleich | x>=y | `x>=y` | x \ge y |
| Plus-Minus | x +- 3 | `x +- 3` | x \pm 3 |
| Verteilt wie (Stochastik) | X sim B(n;0,3) | `X sim B(n;0,3)` | X \sim B(n; 0{,}3) |
| Ungefähr gleich | pi ~~ 3,14 | `pi ~~ 3,14` | \pi \approx 3{,}14 |
| Identisch gleich, kongruent modulo | a -= b | `a -= b` | a \equiv b |
| Ungefähr (Fortsetzungszeile) | ~~ 45 \[mg\] | `~~ 45 [mg]` | {} \approx 45\\,\[\text{mg}\] |
| Gegen +∞ | x -> oo | `x -> oo` | x \to \infty |
| Gegen -∞ | x -> -oo | `x -> -oo` | x \to -\infty |

### Arithmetik

Besteht ein Index oder Exponent aus mehreren Teilen, helfen runde Klammern: a_(n-1), x^(2n).

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Addition | a+b | `a+b` | a + b |
| Subtraktion | a-b | `a-b` | a - b |
| Multiplikation | a\*b | `a*b` | a \cdot b |
| Division einfach | a/b | `a/b` | \frac{a}{b} |
| Bruchschreibweise | (a+b)/(a-b) | `(a+b)/(a-b)` | \frac{a + b}{a - b} |
| Gemischter Bruch | mixed(4;3;5) | `mixed(4;3;5)` | 4\frac{3}{5} |
| Teilt | 3 mid 12 | `3 mid 12` | 3 \mid 12 |
| Teilt nicht | 5 !mid 12 | `5 !mid 12` | 5 \nmid 12 |
| Potenz | x^2 | `x^2` | x^{2} |
| Index | a\_(n-1) | `a_(n-1)` | a\_{n - 1} |
| Doppelindex | x\_(1,2) | `x_(1,2)` | x\_{1, 2} |
| Index aus Ziffer und Buchstabe | a\_1n | `a_1n` | a\_{1n} |
| Dezimalzahl im Index | f\_(0,5)(x) | `f_(0,5)(x)` | f\_{0{,}5}(x) |
| Fakultät | n! | `n!` | n! |
| Quadratwurzel | sqrt(x) | `sqrt(x)` | \sqrt{x} |
| n-te Wurzel | root(3)(x) | `root(3)(x)` | \sqrt\[3\]{x} |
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
| Prozent | 100% | `100%` | 100\\% |

### Funktionen

Die Basis des Logarithmus steht in Klammern: log_(a)(x).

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
| Logarithmus zur Basis a | log\_(a)(x) | `log_(a)(x)` | \log\_{a}(x) |
| Umkehrfunktion | f^(-1)(x) | `f^(-1)(x)` | f^{-1}(x) |
| Verkettung | f @ g | `f @ g` | f \circ g |
| Verkettung mit Argument | (f @ g)(x) | `(f @ g)(x)` | (f \circ g)(x) |

### Analysis

Bei Integralen mit Grenzen steht der Integrand in Klammern. Unendlich schreibt man oo.

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Grenzwert | lim\_(x->a) f(x) | `lim_(x->a) f(x)` | \lim\_{x \to a} f(x) |
| Grenzwert, rechtsseitig | lim\_(x->0^+) f(x) | `lim_(x->0^+) f(x)` | \lim\_{x \to 0^{+}} f(x) |
| Grenzwert, linksseitig | lim\_(x->a^-) f(x) | `lim_(x->a^-) f(x)` | \lim\_{x \to a^{-}} f(x) |
| Ableitung 1. Ordnung | f'(x) | `f'(x)` | f'(x) |
| Ableitung 2. Ordnung | f''(x) | `f''(x)` | f''(x) |
| Ableitung 3. Ordnung | f'''(x) | `f'''(x)` | f'''(x) |
| Ableitung n. Ordnung (Expo-Schreibweise) | f^(2)(x) | `f^(2)(x)` | f^{(2)}(x) |
| Ableitung, Quotientenschreibweise | (dy)/(dx) | `(dy)/(dx)` | \frac{dy}{dx} |
| Summe | sum\_(i=1)^n a\_i | `sum_(i=1)^n a_i` | \sum\_{i = 1}^{n} a\_{i} |
| Produkt | prod\_(i=1)^n a\_i | `prod_(i=1)^n a_i` | \prod\_{i = 1}^{n} a\_{i} |
| Integral, bestimmt | int\_a^b (f(x)) dx | `int_a^b (f(x)) dx` | \int\_{a}^{b} (f(x))\\,dx |
| Integral, mit Zahlen | int\_0^1 (x^2) dx | `int_0^1 (x^2) dx` | \int\_{0}^{1} (x^{2})\\,dx |
| Integral, allgemein | int(f(x);x) | `int(f(x);x)` | \int f(x)\\,dx |
| Integral, allgemein (alt.) | int f(x) dx | `int f(x) dx` | \int f(x)\\,dx |
| Auswertungsklammer (Hauptsatz) | \[F(x)\]\_a^b | `[F(x)]_a^b` | \[F(x)\]\_{a}^{b} |
| Fallunterscheidung | cases((x^2::x>=0)(-x::x\<0)) | `cases((x^2::x>=0)(-x::x<0))` | \begin{cases}x^{2} & \text{für } x \ge 0\\\ -x & \text{für } x \< 0\end{cases} |
| Gleichungssystem | cases((x+y=2)(x-y=0)) | `cases((x+y=2)(x-y=0))` | \begin{cases}x + y = 2\\\ x - y = 0\end{cases} |
| Lambda / Abbildung | lambda(x;x^2) | `lambda(x;x^2)` | x\mapsto x^{2} |
| Indizierte Funktion (Kurvenschar) | f\_n(x) | `f_n(x)` | f\_{n}(x) |
| Indizierte Funktion mit Argument | K\_1(t) | `K_1(t)` | K\_{1}(t) |
| Partielle Ableitung | (del f)/(del x) | `(del f)/(del x)` | \frac{\partial f}{\partial x} |
| Nabla-Operator | nabla f | `nabla f` | \nabla f |
| Gradient | grad(f) | `grad(f)` | \operatorname{grad}(f) |
| Divergenz | div(vec(F)) | `div(vec(F))` | \operatorname{div}(\vec{F}) |
| Rotation | rot(vec(F)) | `rot(vec(F))` | \operatorname{rot}(\vec{F}) |
| Rotation (englisch curl) | curl(vec(F)) | `curl(vec(F))` | \operatorname{rot}(\vec{F}) |
| Doppelintegral | iint\_D (f(x;y)) dA | `iint_D (f(x;y)) dA` | \iint\_{D} (f(x; y))\\,dA |
| Dreifachintegral | iiint\_V (f) dV | `iiint_V (f) dV` | \iiint\_{V} (f)\\,dV |
| Kurvenintegral, geschlossen | oint\_C (f) ds | `oint_C (f) ds` | \oint\_{C} (f)\\,ds |
| Faltung (Sternoperator) | f \*\* g | `f ** g` | f \ast g |
| Vektorwertige Funktion | vec(r)(t) | `vec(r)(t)` | \vec{r}(t) |
| Funktion mit Dach | hat(N)(t) | `hat(N)(t)` | \hat{N}(t) |
| Kurvenintegral mit Vektordifferential | int\_C vec(F)\*d vec(r) | `int_C vec(F)*d vec(r)` | \int\_{C} \vec{F} \cdot d\vec{r} |
| Doppelintegral ohne Grenzen | iint f dA | `iint f dA` | \iint f\\,dA |

### Lineare Algebra

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Skalarprodukt | vec(a)\*vec(b) | `vec(a)*vec(b)` | \vec{a} \cdot \vec{b} |
| Betrag (Vektorlänge) | abs(vec(a)) | `abs(vec(a))` | \lvert \vec{a}\rvert |
| Skalarprodukt mit Winkelklammern | \<\<u;v>> | `<<u;v>>` | \langle u; v\rangle |
| Norm (Vektor) | norm(vec(a)) | `norm(vec(a))` | \lVert \vec{a}\rVert |
| Spaltenvektor | vec(1;2;3) | `vec(1;2;3)` | \begin{pmatrix}1\\\2\\\3\end{pmatrix} |
| Vektor mit Name | vec(p)=vec(x;y;z-3) | `vec(p)=vec(x;y;z-3)` | \vec{p} = \begin{pmatrix}x\\\y\\\z - 3\end{pmatrix} |
| Matrix | mat((a;b)(c;d)) | `mat((a;b)(c;d))` | \begin{pmatrix}a & b\\\ c & d\end{pmatrix} |
| Erweiterte Matrix | mat((a;b::c)(d;e::f)) | `mat((a;b::c)(d;e::f))` | \left(\begin{array}{cc\|c}a & b & c\\\ d & e & f\end{array}\right) |
| Matrix mit Punkten | mat((a\_11;...;a\_1n)(vdots;ddots;vdots)(a\_m1;...;a\_mn)) | `mat((a_11;...;a_1n)(vdots;ddots;vdots)(a_m1;...;a_mn))` | \begin{pmatrix}a\_{11} & \ldots & a\_{1n}\\\ \vdots & \ddots & \vdots\\\ a\_{m1} & \ldots & a\_{mn}\end{pmatrix} |
| Determinante | det(A) | `det(A)` | \det(A) |
| Vektorpfeil | vec(a) | `vec(a)` | \vec{a} |
| Vektorprodukt | vec(a) xx vec(b) | `vec(a) xx vec(b)` | \vec{a} \times \vec{b} |

### Stochastik

Bei den Verteilungen steht d für Einzelwahrscheinlichkeit oder Dichte, c für kumuliert, q für Quantil. λ schreibt man kurz ~l, weil lambda die Abbildung bezeichnet.

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Binomialkoeffizient | binom(n;k) | `binom(n;k)` | \binom{n}{k} |
| Binomialkoeffizient (Alias) | binco(n;k) | `binco(n;k)` | \binom{n}{k} |
| Fakultät | n! | `n!` | n! |
| Wahrscheinlichkeit | P(X \<= k) | `P(X <= k)` | \mathrm{P}(X \le k) |
| Bedingte Wahrscheinlichkeit | P(A \| B) | `P(A \| B)` | \mathrm{P}(A \mid B) |
| Bedingte Wahrscheinlichkeit (IQB-Form) | P\_A(B) | `P_A(B)` | \mathrm{P}\_{A}(B) |
| Binomialverteilung (IQB-Form) | P\_p^n(X = k) | `P_p^n(X = k)` | \mathrm{P}\_{p}^{n}(X = k) |
| Varianz | Var(X) | `Var(X)` | \operatorname{Var}(X) |
| Dichte der Normalverteilung | phi(x) | `phi(x)` | \varphi(x) |
| Verteilungsangabe | X sim B(n;p) | `X sim B(n;p)` | X \sim B(n; p) |
| Binomialverteilung, P(X = k) | dbinom(n;p;k) | `dbinom(n;p;k)` | \operatorname{dbinom}(n; p; k) |
| Kumulierte Binomialverteilung, P(X \<= k) | cbinom(n;p;k) | `cbinom(n;p;k)` | \operatorname{cbinom}(n; p; k) |
| Quantil der Binomialverteilung | qbinom(q;n;p) | `qbinom(q;n;p)` | \operatorname{qbinom}(q; n; p) |
| Hypergeometrisch, P(X = k) | dhyper(N;M;n;k) | `dhyper(N;M;n;k)` | \operatorname{dhyper}(N; M; n; k) |
| Hypergeometrisch kumuliert, P(X \<= k) | chyper(N;M;n;k) | `chyper(N;M;n;k)` | \operatorname{chyper}(N; M; n; k) |
| Poisson, P(X = k) | dpoisson(~l;k) | `dpoisson(~l;k)` | \operatorname{dpoisson}(\lambda; k) |
| Poisson kumuliert, P(X \<= k) | cpoisson(~l;k) | `cpoisson(~l;k)` | \operatorname{cpoisson}(\lambda; k) |
| Normalverteilung, Dichte | dnormal(x;mu;sigma) | `dnormal(x;mu;sigma)` | \operatorname{dnormal}(x; \mu; \sigma) |
| Kumulierte Normalverteilung | cnormal(x;mu;sigma) | `cnormal(x;mu;sigma)` | \operatorname{cnormal}(x; \mu; \sigma) |
| Quantil der Normalverteilung | qnormal(q;mu;sigma) | `qnormal(q;mu;sigma)` | \operatorname{qnormal}(q; \mu; \sigma) |
| Zufallszahl von 1 bis n | rand(n) | `rand(n)` | \operatorname{rand}(n) |
| Zufallsliste, k Zahlen von 1 bis n | rand(n;k) | `rand(n;k)` | \operatorname{rand}(n; k) |
| Häufigkeitstabelle einer Liste | frequency(rand(n;k)) | `frequency(rand(n;k))` | \operatorname{frequency}(\operatorname{rand}(n; k)) |
| Anzahl eines Werts in einer Liste | frequency(rand(n;k);w) | `frequency(rand(n;k);w)` | \operatorname{frequency}(\operatorname{rand}(n; k); w) |

### Mengen & Logik

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Menge | set(1;2;3;4) | `set(1;2;3;4)` | \\{1; 2; 3; 4\\} |
| Menge (Kurzschreibweise) | {1;2;3} | `{1;2;3}` | \\{1; 2; 3\\} |
| Menge mit Bedingung | set(x::"x ist Primzahl") | `set(x::"x ist Primzahl")` | \\{x\mid \text{x ist Primzahl}\\} |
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
| Äquivalenz | A \<=> B | `A <=> B` | A \Leftrightarrow B |
| Allquantor | AA x | `AA x` | \forall x |
| Existenzquantor | EE x | `EE x` | \exists x |
| Negation nach einem Pfeil | p => not q | `p => not q` | p \Rightarrow \neg q |

### Zahlenmengen

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Natürliche Zahlen | NN | `NN` | \mathbb{N} |
| Natürliche Zahlen mit 0 | NN\_0 | `NN_0` | \mathbb{N}\_0 |
| Ganze Zahlen | ZZ | `ZZ` | \mathbb{Z} |
| Ganze Zahlen ≥ 0 | ZZ\_0 | `ZZ_0` | \mathbb{Z}\_0 |
| Negative ganze Zahlen mit 0 | ZZ\_0^- | `ZZ_0^-` | \mathbb{Z}\_0^- |
| Positive ganze Zahlen mit 0 | ZZ\_0^+ | `ZZ_0^+` | \mathbb{Z}\_0^+ |
| Rationale Zahlen | QQ | `QQ` | \mathbb{Q} |
| Reelle Zahlen | RR | `RR` | \mathbb{R} |
| Positive reelle Zahlen | RR^+ | `RR^+` | \mathbb{R}^{+} |
| Positive reelle Zahlen mit 0 | RR\_0^+ | `RR_0^+` | \mathbb{R}\_{0}^{+} |
| Komplexe Zahlen | CC | `CC` | \mathbb{C} |

### Intervalle

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Abgeschlossenes Intervall | \[0; 1\] | `[0; 1]` | \[0; 1\] |
| Offenes Intervall | \]0; 1\[ | `]0; 1[` | \]0; 1\[ |
| Halboffenes Intervall (links offen) | \]0; 1\] | `]0; 1]` | \]0; 1\] |
| Halboffenes Intervall (rechts offen) | \[0; 1\[ | `[0; 1[` | \[0; 1\[ |
| Intervall bis Unendlich | \[0; oo\[ | `[0; oo[` | \[0; \infty\[ |

### Geometrie

Der Strich ist bei Funktionen die Ableitung, f'(x), bei Punkten und Geraden das Bild einer Abbildung, A'(3|4).

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Überstreichung | bar(AB) | `bar(AB)` | \overline{AB} |
| Dreieck | triangle(ABC) | `triangle(ABC)` | \triangle ABC |
| Winkel | angle(BAC) | `angle(BAC)` | \angle\\,BAC |
| Parallel | g \|\| h | `g \|\| h` | g \parallel h |
| Nicht parallel | g !\|\| h | `g !\|\| h` | g \nparallel h |
| Senkrecht | g \_\|\_ h | `g _\|_ h` | g \perp h |
| Kongruent | triangle(ABC) ~= triangle(DEF) | `triangle(ABC) ~= triangle(DEF)` | \triangle ABC \cong \triangle DEF |
| Punkt (2D) | P(1\|2) | `P(1\|2)` | P(1 \mid 2) |
| Punkt (3D) | P(1\|2\|3) | `P(1\|2\|3)` | P(1 \mid 2 \mid 3) |
| Unbenannter Punkt (3D) | (1\|2\|3) | `(1\|2\|3)` | (1 \mid 2 \mid 3) |
| Punkt mit Index | S\_(12)(0\|-3\|0) | `S_(12)(0\|-3\|0)` | S\_{12}(0 \mid -3 \mid 0) |
| Bildpunkt (Spiegelung, Projektion) | A' | `A'` | A' |
| Zweites Bild | A'' | `A''` | A'' |
| Bildpunkt mit Koordinaten | A'(3\|4\|5) | `A'(3\|4\|5)` | A'(3 \mid 4 \mid 5) |
| Bildpunkt mit Index | A\_1'(3\|4) | `A_1'(3\|4)` | A\_{1}'(3 \mid 4) |
| Bilddreieck | A'B'C' | `A'B'C'` | A'B'C' |
| Bildgerade | g' | `g'` | g' |
| Parametrische Gerade | L=set(vec(0,8+0,4\*t;0,2+0,6\*t;t)::t in RR) | `L=set(vec(0,8+0,4*t;0,2+0,6*t;t)::t in RR)` | L = \\{\begin{pmatrix}0{,}8 + 0{,}4 \cdot t\\\0{,}2 + 0{,}6 \cdot t\\\t\end{pmatrix}\mid t \in \mathbb{R}\\} |

### Komplexe Zahlen

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Konjugiert komplex | conj(z) | `conj(z)` | \bar{z} |
| Konjugiert komplex (Stern) | z^\* | `z^*` | z^{\ast} |

### Text in Formeln

Ein Fragezeichen in der Formel ist eine Lücke zum Ausfüllen.

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Textliteral | "Hallo" | `"Hallo"` | \text{Hallo} |
| Texteinschub in Formel | x in RR "mit" x > 0 | `x in RR "mit" x > 0` | x \in \mathbb{R}\\;\text{mit}\\;x > 0 |
| Lücke (rot gesetzt) | 5 - ? | `5 - ?` | 5 - \class{else-gap}{\text{?}} |
| Lücke im Exponenten | x^(5\*?) | `x^(5*?)` | x^{5 \cdot \class{else-gap}{\text{?}}} |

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

Ladungen mit Zahl stehen in Klammern, Ladungen mit Buchstaben in Anführungszeichen.

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Summenformel (Wasser) | H\_2O | `H_2O` | H\_{2}O |
| Chemisches Ion | Na^+ | `Na^+` | Na^{+} |
| Chemisches Ion | Cl^- | `Cl^-` | Cl^{-} |
| Chemisches Ion (2-wertig) | Ca^(2+) | `Ca^(2+)` | Ca^{2+} |
| Chemisches Ion (komplex) | SO\_4^(2-) | `SO_4^(2-)` | SO\_{4}^{2-} |
| Chemisches Ion | H\_3O^+ | `H_3O^+` | H\_{3}O^{+} |
| Chemisches Ion | OH^- | `OH^-` | OH^{-} |
| Ion mit variabler Ladung | A^"n+" | `A^"n+"` | A^{\text{n+}} |
| Reaktionspfeil | A -> B | `A -> B` | A \to B |
| Gleichgewichtspfeil | a\*A + b\*B rlh c\*C + d\*D | `a*A + b*B rlh c*C + d*D` | a \cdot A + b \cdot B \rightleftharpoons c \cdot C + d \cdot D |

## Sonderfälle & Fortgeschrittene Schreibweisen

### Äquivalenzumformungen (Schritt-Notation)

Der Rechenschritt steht hinter einem senkrechten Strich, auch zum Beispiel |-3 oder |:5.

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Schritt: Wurzel ziehen | x=8 \|^(1/3) | `x=8 \|^(1/3)` | x = 8 \quad \mid {}^{\frac{1}{3}} |

### Zeilenfortsetzung

Eine Zeile darf mit dem Vergleichszeichen beginnen, die linke Seite muss man nicht wiederholen.

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Fortsetzung mit = | =2\*8 | `=2*8` | {} = 2 \cdot 8 |
| Fortsetzung mit \<= | \<= 5 | `<= 5` | {} \le 5 |

### Satzzeichen am Formelende

Punkt oder Komma am Ende gehören zum Satz, nicht zur Rechnung.

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Punkt am Satzende | f(x) = x^2. | `f(x) = x^2.` | f(x) = x^{2}\mathpunct{.} |
| Komma im Satz | x = 3, | `x = 3,` | x = 3\mathpunct{,} |

### Einheiten- und Label-Suffix

Einheiten und Nummern stehen in eckigen Klammern am Ende.

| Thema | Eingabe | Ausgabe | LaTeX |
|---|---|---|---|
| Einheit (Bruch) | x \[kg/m\] | `x [kg/m]` | x\\,\class{else-unit}{\[\mathrm{kg}/\mathrm{m}\]} |
| Nummerierung/Label | x \[1\] | `x [1]` | x\\,\[1\] |

### Formelblock-Titel und Teilaufgaben

Ein Formelblock kann einen Titel und Teilaufgaben haben:

``` math Aufgabe 3
a) log_(2)(8)
b) log_(3)(27)
c) log_(10)(1000)
```

## Zu dieser Seite

Ideen und Kritik gern per Mail an [info@buen.dev](mailto:info@buen.dev). Für Entwickler: Die Beispiele
gibt es auch als Testfälle mit LaTeX und MathML in [conformance.json](conformance.json). Stand: Commit 9a6969d2e6cd.
Herausgeber: Knut Büttner. Lizenz dieses Textes: CC BY-ND 4.0.
