# ELSE notation 1.3.0

English | [Deutsch](SPEC.de.md)

Normative description of ELSE notation, a standard for maths input as text. As of: reference implementation, commit be891bf7906b.

- **Target format:** MathML Core (W3C). The route is via LaTeX as an intermediate form: the column "LaTeX" is normative,
  the MathML in `conformance.json` is generated from it with temml.
- **Basis:** extended AsciiMath profile with the German decimal comma; the semicolon separates fields.
- **Conformance:** An implementation conforms if, for every case in `conformance.json`, it produces from `input` the same
  `latex` (white space does not count) or the same MathML.
- **Languages:** This English version is a translation of the German master (SPEC.de.md). Both are generated from the same
  source and checked row by row: input and LaTeX are the same, only text in quotation marks is translated, and words that
  the parser writes in the language of the page ("for" in case distinctions, "für" on German pages) appear in English.
  `conformance.json` takes input, LaTeX and MathML from the German master.
- **Publisher:** Knut Büttner. Changes only through releases of ELSE notation, proposals through issues (GOVERNANCE.md).
- **Licence of this file:** CC BY-ND 4.0. Conformance tests: CC BY 4.0. Component: LicenseRef-else-notation.

The examples are written with the **decimal comma** (3,5), as in the German master; the function arguments are separated by semicolons. With the **decimal point** number format, write the point instead (3.5) and separate with the comma, as is usual internationally: B(25, 0.2), [0.5, 1.5]; the semicolon is still accepted. The words in quotation marks inside formulas are output as text unchanged.

Arguments of functions and distributions, elements of a set and the bounds of an interval are separated by the semicolon, in the input and in the typeset formula: B(25; 0,2), min(0,5; 1,5), {1; 2; 3,5}, [1; 2,3]. The comma is the decimal sign. An input such as [1,2,3] is ambiguous; it is not typeset, the parser reports the error. With the decimal point number format the typeset formula shows the comma: B(25, 0.2).

## Mathematics

### Basic elements

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Number | 2 | `2` | 2 |
| Decimal number | 3,5 | `3,5` | 3{,}5 |
| Variable | x | `x` | x |
| Constant π | pi | `pi` | \pi |
| Euler's number | e | `e` | e |
| Constant times variable | 2 pi r | `2 pi r` | 2\pi r |
| Brackets | (x+1) | `(x+1)` | (x + 1) |

### Comparisons & relations

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Equals | a=b | `a=b` | a = b |
| Open result (exercise) | 3+5= | `3+5=` | 3 + 5 = |
| Not equal | a!=b | `a!=b` | a \neq b |
| Less than / greater than | x<y | `x<y` | x < y |
| Less than or equal to | x<=y | `x<=y` | x \le y |
| Greater than or equal to | x>=y | `x>=y` | x \ge y |
| Plus or minus | x +- 3 | `x +- 3` | x \pm 3 |
| Distributed as (stochastics) | X sim B(n;0,3) | `X sim B(n;0,3)` | X \sim B(n; 0{,}3) |
| Approximately equal to | pi ~~ 3,14 | `pi ~~ 3,14` | \pi \approx 3{,}14 |
| Identical, congruent modulo | a -= b | `a -= b` | a \equiv b |
| Approximately (continuation line) | ~~ 45 [mg] | `~~ 45 [mg]` | {} \approx 45\,[\text{mg}] |
| Towards +∞ | x -> oo | `x -> oo` | x \to \infty |
| Towards -∞ | x -> -oo | `x -> -oo` | x \to -\infty |

### Arithmetic

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Addition | a+b | `a+b` | a + b |
| Subtraction | a-b | `a-b` | a - b |
| Multiplication | a*b | `a*b` | a \cdot b |
| Simple division | a/b | `a/b` | \frac{a}{b} |
| Fraction notation | (a+b)/(a-b) | `(a+b)/(a-b)` | \frac{a + b}{a - b} |
| Mixed number | mixed(4;3;5) | `mixed(4;3;5)` | 4\frac{3}{5} |
| Divides | 3 mid 12 | `3 mid 12` | 3 \mid 12 |
| Does not divide | 5 !mid 12 | `5 !mid 12` | 5 \nmid 12 |
| Power | x^2 | `x^2` | x^{2} |
| Subscript | a_(n-1) | `a_(n-1)` | a_{n - 1} |
| Double subscript | x_(1,2) | `x_(1,2)` | x_{1, 2} |
| Subscript of digit and letter | a_1n | `a_1n` | a_{1n} |
| Decimal number in the subscript | f_(0,5)(x) | `f_(0,5)(x)` | f_{0{,}5}(x) |
| Factorial | n! | `n!` | n! |
| Square root | sqrt(x) | `sqrt(x)` | \sqrt{x} |
| n-th root | root(3)(x) | `root(3)(x)` | \sqrt[3]{x} |
| Absolute value | abs(x) | `abs(x)` | \lvert x\rvert |
| Round down | floor(x) | `floor(x)` | \lfloor x\rfloor |
| Round up | ceil(x) | `ceil(x)` | \lceil x\rceil |
| Remainder / modulo | mod(a;b) | `mod(a;b)` | a\bmod b |
| Minimum | min(a;b) | `min(a;b)` | \min(a; b) |
| Maximum | max(a;b) | `max(a;b)` | \max(a; b) |
| Greatest common divisor | gcd(a;b) | `gcd(a;b)` | \gcd(a; b) |
| Least common multiple | lcm(a;b) | `lcm(a;b)` | \operatorname{lcm}(a; b) |
| Integer division | 8:4 | `8:4` | 8 \mathbin{:} 4 |
| Round | round(x) | `round(x)` | \operatorname{round}(x) |
| Percent | 100% | `100%` | 100\% |

A subscript without brackets runs over the letters and digits that follow without a gap: a_mn, a_m1 and a_1n are one subscript each. After a digit this holds only for the index letters i to n; a_1x stays the product of a_1 and x. In a bracketed subscript, two single digits from 1 to 9 with a comma are a double subscript: x_(1,2). Any other number with a comma stays a decimal number, for example 0,5 or 1,25. With a space after the comma it is always a double subscript: a_(1, 5).

Superscripts and subscripts are grouped with round brackets: x^(2), a_(n-1). Curly brackets without a semicolon directly after ^ or _, as in LaTeX, are replaced with round ones as you type, and you are told so; in older documents they are read the same way. Everywhere else curly brackets stand for a set.

### Functions

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Sine | sin(x) | `sin(x)` | \sin(x) |
| Cosine | cos(x) | `cos(x)` | \cos(x) |
| Tangent | tan(x) | `tan(x)` | \tan(x) |
| Arcsine | arcsin(x) | `arcsin(x)` | \arcsin(x) |
| Arccosine | arccos(x) | `arccos(x)` | \arccos(x) |
| Arctangent | arctan(x) | `arctan(x)` | \arctan(x) |
| Cotangent | cot(deg(45)) | `cot(deg(45))` | \cot(45^{\circ}) |
| Degrees (standalone) | 45° | `45°` | 45^{\circ} |
| Exponential function | exp(x) | `exp(x)` | \exp(x) |
| Natural logarithm | ln(x) | `ln(x)` | \ln(x) |
| Logarithm to base 10 | log(x) | `log(x)` | \log(x) |
| Logarithm to base a | log_(a)(x) | `log_(a)(x)` | \log_{a}(x) |
| Inverse function | f^(-1)(x) | `f^(-1)(x)` | f^{-1}(x) |
| Composition | f @ g | `f @ g` | f \circ g |
| Composition with argument | (f @ g)(x) | `(f @ g)(x)` | (f \circ g)(x) |

The base of the logarithm belongs in brackets: log_(a)(x). Without brackets the subscript pulls in everything that follows; the line is set wrongly without an error message.

The exponent (-1) directly before the argument is the inverse function: f^(-1)(x). Any other bracketed exponent before the argument is the derivative of that order, f^(2)(x) (see Calculus).

### Calculus

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Limit | lim_(x->a) f(x) | `lim_(x->a) f(x)` | \lim_{x \to a} f(x) |
| Limit from the right | lim_(x->0^+) f(x) | `lim_(x->0^+) f(x)` | \lim_{x \to 0^{+}} f(x) |
| Limit from the left | lim_(x->a^-) f(x) | `lim_(x->a^-) f(x)` | \lim_{x \to a^{-}} f(x) |
| Derivative, 1st order | f'(x) | `f'(x)` | f'(x) |
| Derivative, 2nd order | f''(x) | `f''(x)` | f''(x) |
| Derivative, 3rd order | f'''(x) | `f'''(x)` | f'''(x) |
| Derivative, n-th order (exponent notation) | f^(2)(x) | `f^(2)(x)` | f^{(2)}(x) |
| Derivative, quotient notation | (dy)/(dx) | `(dy)/(dx)` | \frac{dy}{dx} |
| Sum | sum_(i=1)^n a_i | `sum_(i=1)^n a_i` | \sum_{i = 1}^{n} a_{i} |
| Product | prod_(i=1)^n a_i | `prod_(i=1)^n a_i` | \prod_{i = 1}^{n} a_{i} |
| Integral, definite | int_a^b (f(x)) dx | `int_a^b (f(x)) dx` | \int_{a}^{b} (f(x))\,dx |
| Integral, with numbers | int_0^1 (x^2) dx | `int_0^1 (x^2) dx` | \int_{0}^{1} (x^{2})\,dx |
| Integral, indefinite | int(f(x);x) | `int(f(x);x)` | \int f(x)\,dx |
| Integral, indefinite (alt.) | int f(x) dx | `int f(x) dx` | \int f(x)\,dx |
| Evaluation bracket (fundamental theorem) | [F(x)]_a^b | `[F(x)]_a^b` | [F(x)]_{a}^{b} |
| Case distinction | cases((x^2::x>=0)(-x::x<0)) | `cases((x^2::x>=0)(-x::x<0))` | \begin{cases}x^{2} & \text{for } x \ge 0\\ -x & \text{for } x < 0\end{cases} |
| System of equations | cases((x+y=2)(x-y=0)) | `cases((x+y=2)(x-y=0))` | \begin{cases}x + y = 2\\ x - y = 0\end{cases} |
| Lambda / mapping | lambda(x;x^2) | `lambda(x;x^2)` | x\mapsto x^{2} |
| Indexed function (family of curves) | f_n(x) | `f_n(x)` | f_{n}(x) |
| Indexed function with argument | K_1(t) | `K_1(t)` | K_{1}(t) |
| Partial derivative | (del f)/(del x) | `(del f)/(del x)` | \frac{\partial f}{\partial x} |
| Nabla operator | nabla f | `nabla f` | \nabla f |
| Gradient | grad(f) | `grad(f)` | \operatorname{grad}(f) |
| Divergence | div(vec(F)) | `div(vec(F))` | \operatorname{div}(\vec{F}) |
| Curl (rot) | rot(vec(F)) | `rot(vec(F))` | \operatorname{rot}(\vec{F}) |
| Curl (English name curl) | curl(vec(F)) | `curl(vec(F))` | \operatorname{rot}(\vec{F}) |
| Double integral | iint_D (f(x;y)) dA | `iint_D (f(x;y)) dA` | \iint_{D} (f(x; y))\,dA |
| Triple integral | iiint_V (f) dV | `iiint_V (f) dV` | \iiint_{V} (f)\,dV |
| Line integral, closed | oint_C (f) ds | `oint_C (f) ds` | \oint_{C} (f)\,ds |
| Convolution (star operator) | f ** g | `f ** g` | f \ast g |
| Vector-valued function | vec(r)(t) | `vec(r)(t)` | \vec{r}(t) |
| Function with a hat | hat(N)(t) | `hat(N)(t)` | \hat{N}(t) |
| Line integral with vector differential | int_C vec(F)*d vec(r) | `int_C vec(F)*d vec(r)` | \int_{C} \vec{F} \cdot d\vec{r} |
| Double integral without bounds | iint f dA | `iint f dA` | \iint f\,dA |

In the definite integral the integrand belongs in brackets: int_a^b (f(x)) dx. Without brackets the line breaks off as soon as something follows on the right. Infinity is written oo or -oo.

iint, iiint and oint are written like int: bounds with _ and ^, the integrand in brackets, the differential after it. del is the curly d of the partial derivative, nabla the nabla operator. grad, div and rot (also curl) are set upright; curl appears as rot. Two stars \*\* are the star operator, for example for convolution; a power is written with ^. If a number follows \*\* (x\*\*2), the preview asks whether x^2 is meant. The calculation field calculates neither \*\* nor grad, div and rot.

Without bounds, iint, iiint and oint are followed by the integrand and then the differential, as with int: iint f dA, iint f dx dy. The differential may be a vector, d vec(r); with a multiplication dot before it, it is a factor of the scalar product: int_C vec(F)\*d vec(r). A vector arrow over a single name may take an argument: vec(r)(t) is the vector-valued function r at t; several arguments are separated by a semicolon, vec(r)(u;v). A name with a hat may take an argument in the same way: hat(N)(t) is the unit normal at t. vec(1;2;3) stays the column vector, and two brackets directly after each other such as (x-1)(x+2) remain an error; the multiplication dot is missing there.

cases without :: is a system of equations: the equations one below the other with the curly bracket on the left, without "for". If a cases contains rows with and without ::, only a row with :: carries its condition with "for" (on German pages "für"); a row without :: stands alone, for example the last case with text: cases((x::x>0)(0 "otherwise")).

### Linear algebra

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Scalar product | vec(a)*vec(b) | `vec(a)*vec(b)` | \vec{a} \cdot \vec{b} |
| Absolute value (vector length) | abs(vec(a)) | `abs(vec(a))` | \lvert \vec{a}\rvert |
| Inner product with angle brackets | <<u;v>> | `<<u;v>>` | \langle u; v\rangle |
| Norm (vector) | norm(vec(a)) | `norm(vec(a))` | \lVert \vec{a}\rVert |
| Column vector | vec(1;2;3) | `vec(1;2;3)` | \begin{pmatrix}1\\2\\3\end{pmatrix} |
| Named vector | vec(p)=vec(x;y;z-3) | `vec(p)=vec(x;y;z-3)` | \vec{p} = \begin{pmatrix}x\\y\\z - 3\end{pmatrix} |
| Matrix | mat((a;b)(c;d)) | `mat((a;b)(c;d))` | \begin{pmatrix}a & b\\ c & d\end{pmatrix} |
| Augmented matrix | mat((a;b::c)(d;e::f)) | `mat((a;b::c)(d;e::f))` | \left(\begin{array}{cc\|c}a & b & c\\ d & e & f\end{array}\right) |
| Matrix with dots | mat((a_11;...;a_1n)(vdots;ddots;vdots)(a_m1;...;a_mn)) | `mat((a_11;...;a_1n)(vdots;ddots;vdots)(a_m1;...;a_mn))` | \begin{pmatrix}a_{11} & \ldots & a_{1n}\\ \vdots & \ddots & \vdots\\ a_{m1} & \ldots & a_{mn}\end{pmatrix} |
| Determinant | det(A) | `det(A)` | \det(A) |
| Vector arrow | vec(a) | `vec(a)` | \vec{a} |
| Vector product | vec(a) xx vec(b) | `vec(a) xx vec(b)` | \vec{a} \times \vec{b} |

### Stochastics

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Binomial coefficient | binom(n;k) | `binom(n;k)` | \binom{n}{k} |
| Binomial coefficient (alias) | binco(n;k) | `binco(n;k)` | \binom{n}{k} |
| Factorial | n! | `n!` | n! |
| Probability | P(X <= k) | `P(X <= k)` | \mathrm{P}(X \le k) |
| Conditional probability | P(A \| B) | `P(A \| B)` | \mathrm{P}(A \mid B) |
| Conditional probability (IQB form) | P_A(B) | `P_A(B)` | \mathrm{P}_{A}(B) |
| Binomial distribution (IQB form) | P_p^n(X = k) | `P_p^n(X = k)` | \mathrm{P}_{p}^{n}(X = k) |
| Variance | Var(X) | `Var(X)` | \operatorname{Var}(X) |
| Density of the normal distribution | phi(x) | `phi(x)` | \varphi(x) |
| Distribution statement | X sim B(n;p) | `X sim B(n;p)` | X \sim B(n; p) |
| Binomial distribution, P(X = k) | dbinom(n;p;k) | `dbinom(n;p;k)` | \operatorname{dbinom}(n; p; k) |
| Cumulative binomial distribution, P(X <= k) | cbinom(n;p;k) | `cbinom(n;p;k)` | \operatorname{cbinom}(n; p; k) |
| Quantile of the binomial distribution | qbinom(q;n;p) | `qbinom(q;n;p)` | \operatorname{qbinom}(q; n; p) |
| Hypergeometric, P(X = k) | dhyper(N;M;n;k) | `dhyper(N;M;n;k)` | \operatorname{dhyper}(N; M; n; k) |
| Hypergeometric cumulative, P(X <= k) | chyper(N;M;n;k) | `chyper(N;M;n;k)` | \operatorname{chyper}(N; M; n; k) |
| Poisson, P(X = k) | dpoisson(~l;k) | `dpoisson(~l;k)` | \operatorname{dpoisson}(\lambda; k) |
| Poisson cumulative, P(X <= k) | cpoisson(~l;k) | `cpoisson(~l;k)` | \operatorname{cpoisson}(\lambda; k) |
| Normal distribution, density | dnormal(x;mu;sigma) | `dnormal(x;mu;sigma)` | \operatorname{dnormal}(x; \mu; \sigma) |
| Cumulative normal distribution | cnormal(x;mu;sigma) | `cnormal(x;mu;sigma)` | \operatorname{cnormal}(x; \mu; \sigma) |
| Quantile of the normal distribution | qnormal(q;mu;sigma) | `qnormal(q;mu;sigma)` | \operatorname{qnormal}(q; \mu; \sigma) |
| Random number from 1 to n | rand(n) | `rand(n)` | \operatorname{rand}(n) |
| Random list, k numbers from 1 to n | rand(n;k) | `rand(n;k)` | \operatorname{rand}(n; k) |
| Frequency table of a list | frequency(rand(n;k)) | `frequency(rand(n;k))` | \operatorname{frequency}(\operatorname{rand}(n; k)) |
| Count of one value in a list | frequency(rand(n;k);w) | `frequency(rand(n;k);w)` | \operatorname{frequency}(\operatorname{rand}(n; k); w) |

binom(n;k) is exclusively the binomial coefficient (alias: binco). The distributions carry a prefix: d = single probability or density, c = cumulative, q = quantile. For λ use the short form ~l, because lambda denotes the mapping.

The P of probability is upright, also with a subscript. It stays italic where no probability operator is meant: for point names with coordinates, P(1|2), and for functions with a small argument, P(t).

### Sets & logic

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Set | set(1;2;3;4) | `set(1;2;3;4)` | \{1; 2; 3; 4\} |
| Set (short notation) | {1;2;3} | `{1;2;3}` | \{1; 2; 3\} |
| Set with condition | set(x::"x is prime") | `set(x::"x is prime")` | \{x\mid \text{x is prime}\} |
| Element of | 3 in P | `3 in P` | 3 \in P |
| Not an element of | 4 !in P | `4 !in P` | 4 \notin P |
| Proper subset | A sub B | `A sub B` | A \subset B |
| Subset or equal | A sube B | `A sube B` | A \subseteq B |
| Union | A uu B | `A uu B` | A \cup B |
| Intersection | A nn B | `A nn B` | A \cap B |
| Set difference | A \ B | `A \ B` | A \backslash B |
| Empty set | O/ | `O/` | \emptyset |
| Power set | powset(P) | `powset(P)` | \mathcal{P}(P) |
| Script letter | cc(L) | `cc(L)` | \mathcal{L} |
| Script letter with argument | cc(L)(f) | `cc(L)(f)` | \mathcal{L}(f) |
| Negation | not A | `not A` | \neg A |
| Conjunction | A and B | `A and B` | A \land B |
| Disjunction | A or B | `A or B` | A \lor B |
| Implication | A => B | `A => B` | A \Rightarrow B |
| Equivalence | A <=> B | `A <=> B` | A \Leftrightarrow B |
| Universal quantifier | AA x | `AA x` | \forall x |
| Existential quantifier | EE x | `EE x` | \exists x |
| Negation after an arrow | p => not q | `p => not q` | p \Rightarrow \neg q |

cc(L) sets a Latin letter in script, as in ASCIIMath, for example for the Laplace transform cc(L)(f). In German Marburg maths braille it is preceded by dot 5, the announcement of a special typographic distinction (BSKDL Mathematikschrift 2015, 3.4); in braille print a transcriber's note before the first formula with a script letter explains it. If an ordinary letter stands directly next to it (a cc(L)) or the script letter is in a subscript or exponent, the formula is not transcribed, because the rules name no sign for that. not may follow every arrow and every relation: p => not q, p <=> not q, p and not q.

### Number sets

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Natural numbers | NN | `NN` | \mathbb{N} |
| Natural numbers with 0 | NN_0 | `NN_0` | \mathbb{N}_0 |
| Integers | ZZ | `ZZ` | \mathbb{Z} |
| Integers ≥ 0 | ZZ_0 | `ZZ_0` | \mathbb{Z}_0 |
| Negative integers with 0 | ZZ_0^- | `ZZ_0^-` | \mathbb{Z}_0^- |
| Positive integers with 0 | ZZ_0^+ | `ZZ_0^+` | \mathbb{Z}_0^+ |
| Rational numbers | QQ | `QQ` | \mathbb{Q} |
| Real numbers | RR | `RR` | \mathbb{R} |
| Positive real numbers | RR^+ | `RR^+` | \mathbb{R}^{+} |
| Positive real numbers with 0 | RR_0^+ | `RR_0^+` | \mathbb{R}_{0}^{+} |
| Complex numbers | CC | `CC` | \mathbb{C} |

### Intervals

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Closed interval | [0; 1] | `[0; 1]` | [0; 1] |
| Open interval | ]0; 1[ | `]0; 1[` | ]0; 1[ |
| Half-open interval (open on the left) | ]0; 1] | `]0; 1]` | ]0; 1] |
| Half-open interval (open on the right) | [0; 1[ | `[0; 1[` | [0; 1[ |
| Interval to infinity | [0; oo[ | `[0; oo[` | [0; \infty[ |

The semicolon stands between the bounds, in the input and in the typeset formula. The comma is the decimal sign here, so it does not separate bounds: [0,5; 1,5].

With the decimal point number format the comma separates the bounds, as is usual internationally: [0.5, 1.5].

### Geometry

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Overline | bar(AB) | `bar(AB)` | \overline{AB} |
| Triangle | triangle(ABC) | `triangle(ABC)` | \triangle ABC |
| Angle | angle(BAC) | `angle(BAC)` | \angle\,BAC |
| Parallel | g \|\| h | `g \|\| h` | g \parallel h |
| Not parallel | g !\|\| h | `g !\|\| h` | g \nparallel h |
| Perpendicular | g _\|_ h | `g _\|_ h` | g \perp h |
| Congruent | triangle(ABC) ~= triangle(DEF) | `triangle(ABC) ~= triangle(DEF)` | \triangle ABC \cong \triangle DEF |
| Point (2D) | P(1\|2) | `P(1\|2)` | P(1 \mid 2) |
| Point (3D) | P(1\|2\|3) | `P(1\|2\|3)` | P(1 \mid 2 \mid 3) |
| Unnamed point (3D) | (1\|2\|3) | `(1\|2\|3)` | (1 \mid 2 \mid 3) |
| Point with subscript | S_(12)(0\|-3\|0) | `S_(12)(0\|-3\|0)` | S_{12}(0 \mid -3 \mid 0) |
| Image point (reflection, projection) | A' | `A'` | A' |
| Second image | A'' | `A''` | A'' |
| Image point with coordinates | A'(3\|4\|5) | `A'(3\|4\|5)` | A'(3 \mid 4 \mid 5) |
| Image point with subscript | A_1'(3\|4) | `A_1'(3\|4)` | A_{1}'(3 \mid 4) |
| Image triangle | A'B'C' | `A'B'C'` | A'B'C' |
| Image line | g' | `g'` | g' |
| Parametric line | L=set(vec(0,8+0,4*t;0,2+0,6*t;t)::t in RR) | `L=set(vec(0,8+0,4*t;0,2+0,6*t;t)::t in RR)` | L = \{\begin{pmatrix}0{,}8 + 0{,}4 \cdot t\\0{,}2 + 0{,}6 \cdot t\\t\end{pmatrix}\mid t \in \mathbb{R}\} |

The prime after a function name is the derivative; after a point, line or plane name it is the image of a mapping: f'(x) as opposed to A'(3|4). Typographic apostrophes from Word and the prime character are read like the straight apostrophe.

### Complex numbers

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Complex conjugate | conj(z) | `conj(z)` | \bar{z} |
| Complex conjugate (star) | z^* | `z^*` | z^{\ast} |

### Text in formulas

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Text literal | "Hello" | `"Hello"` | \text{Hello} |
| Text inserted in a formula | x in RR "with" x > 0 | `x in RR "with" x > 0` | x \in \mathbb{R}\;\text{with}\;x > 0 |
| Gap (set in red) | 5 - ? | `5 - ?` | 5 - \class{else-gap}{\text{?}} |
| Gap in an exponent | x^(5*?) | `x^(5*?)` | x^{5 \cdot \class{else-gap}{\text{?}}} |

In a formula the question mark is always a gap. Speech output says "question mark", the braille print uses the full cell and explains it in a transcriber's note. In running text ? is a punctuation mark; there you write the gap in italics: \_?\_. The former spellings \_xxx\_ and \_...\_ and boxes such as □ are no longer gaps in formulas and are rejected with a hint.

### Greek letters

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Greek α | alpha | `alpha` | \alpha |
| Greek β | beta | `beta` | \beta |
| Greek γ | gamma | `gamma` | \gamma |
| Greek Ω | Omega | `Omega` | \Omega |
| Greek φ | phi | `phi` | \varphi |
| Greek φ (spelled out) | varphi | `varphi` | \varphi |
| Greek α (short form) | ~a | `~a` | \alpha |
| Greek β (short form) | ~b | `~b` | \beta |
| Greek φ (short form) | ~f | `~f` | \varphi |
| Greek χ (short form) | ~c | `~c` | \chi |
| Lambda (short form, lower case) | ~l | `~l` | \lambda |
| Lambda (short form, upper case) | ~L | `~L` | \Lambda |

## Chemistry

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Molecular formula (water) | H_2O | `H_2O` | H_{2}O |
| Chemical ion | Na^+ | `Na^+` | Na^{+} |
| Chemical ion | Cl^- | `Cl^-` | Cl^{-} |
| Chemical ion (divalent) | Ca^(2+) | `Ca^(2+)` | Ca^{2+} |
| Chemical ion (complex) | SO_4^(2-) | `SO_4^(2-)` | SO_{4}^{2-} |
| Chemical ion | H_3O^+ | `H_3O^+` | H_{3}O^{+} |
| Chemical ion | OH^- | `OH^-` | OH^{-} |
| Ion with variable charge | A^"n+" | `A^"n+"` | A^{\text{n+}} |
| Reaction arrow | A -> B | `A -> B` | A \to B |
| Equilibrium arrow | a*A + b*B rlh c*C + d*D | `a*A + b*B rlh c*C + d*D` | a \cdot A + b \cdot B \rightleftharpoons c \cdot C + d \cdot D |

Fixed charge numbers are bracketed, Ca^(2+); variable charge numbers belong in quotation marks, A^"n+" — bracketed they would be a parser error.

## Special cases & advanced notations

### Equivalence transformations (step notation)

After an equation a calculation step can be appended with a vertical bar, showing what is applied to both sides – usual when working through rearrangements.

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Step: take the root | x=8 \|^(1/3) | `x=8 \|^(1/3)` | x = 8 \quad \mid {}^{\frac{1}{3}} |

Further operators after the bar are possible in the same way, for example \*2, -3, :5, according to the operation in question.

### Line continuation

If a line begins directly with a comparison operator, it is read as a continuation of the previous equation – the left-hand side does not have to be repeated:

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Continuation with = | =2*8 | `=2*8` | {} = 2 \cdot 8 |
| Continuation with <= | <= 5 | `<= 5` | {} \le 5 |

Works in the same way with >=, !=, => and ~~ at the start of a line.

### Punctuation at the end of a formula

A single full stop or a single comma at the end of a formula is a punctuation mark of the sentence, attached directly or after a space. It is set after the formula and is not part of the calculation. 3,5 stays a decimal number, three dots stay the ellipsis, the question mark stays the gap.

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Full stop at the end of a sentence | f(x) = x^2. | `f(x) = x^2.` | f(x) = x^{2}\mathpunct{.} |
| Comma within a sentence | x = 3, | `x = 3,` | x = 3\mathpunct{,} |

### Unit and label suffix

An expression in square brackets at the end of a formula attaches a unit or a label:

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Unit (fraction) | x [kg/m] | `x [kg/m]` | x\,\class{else-unit}{[\mathrm{kg}/\mathrm{m}]} |
| Numbering / label | x [1] | `x [1]` | x\,[1] |

In the calculation field, outside square brackets every letter is a variable and never a unit. So 2a, 3t and 5m are a number times a variable. A unit is written only in square brackets at the end of the formula and is attached unchanged to the result: 3*4 [m] gives 12 [m]. The calculation field does not convert the unit and does not calculate with mixed units. The result is written behind the arrow => as a formula in backticks, several solutions joined with or (x = 2 or x = -2), the solutions of solve and nsolve as set(...), vectors as vec(...) and matrices as mat(...).

### Formula-block title and sub-tasks

A multi-line formula block of its own can get a title, which appears as a caption. The title goes in the first line of the block, directly after the word math, for example "math Task 3". Lines within the block that begin with "a) ", "b) " and so on get sub-task marks of their own – practical for multi-part tasks in which each sub-task is to remain individually referable.

The marks "a) ", "1) ", "1. ", "(1) " and "(a) " at the start of a line count, each followed by one space. The mark stays as it is in the original and is never read as part of the formula. Two exceptions protect real terms: "(1) + 2" (a number in brackets followed by an operator) is a term, and decimal numbers such as 1.5 or 3,5 have no gap and are numbers.

Example: the block below has the title "Task 3" and three sub-tasks.

``` math Task 3
a) log_(2)(8)
b) log_(3)(27)
c) log_(10)(1000)
```

### Line sample for function graphs

A sample of the three line styles of tactile function graphs, in their order: f dashed, g dotted, h dash-dot-dot (in the SpotDot export: f solid, g dashed, h dotted). Put the line into the input and create the graph with Alt + Shift + B:

plot(f(x) = x^2; g(x) = (1/4)*x^2; h(x) = -x^2 + 1; xMin=-3; xMax=3; yMin=-3; yMax=10; title=Line sample; labelMode=braille; output=fuser; grid=true; gridValues=true; export=pdf-landscape)
