# ELSE notation 1.3.0

English | [Deutsch](SPEC.de.md)

ELSE notation is a suggestion for typing maths as plain text: simple to write, easy to read, also with a screen reader and
a braille display. It builds on AsciiMath. It is an attempt, not a set of rules; use whatever helps you.

## Compared with LaTeX

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Fraction notation | (a+b)/(a-b) | `(a+b)/(a-b)` | \frac{a + b}{a - b} |
| n-th root | root(3)(x) | `root(3)(x)` | \sqrt\[3\]{x} |
| Integral, with numbers | int\_0^1 (x^2) dx | `int_0^1 (x^2) dx` | \int\_{0}^{1} (x^{2})\\,dx |
| Column vector | vec(1;2;3) | `vec(1;2;3)` | \begin{pmatrix}1\\\2\\\3\end{pmatrix} |
| Matrix | mat((a;b)(c;d)) | `mat((a;b)(c;d))` | \begin{pmatrix}a & b\\\ c & d\end{pmatrix} |
| System of equations | cases((x+y=2)(x-y=0)) | `cases((x+y=2)(x-y=0))` | \begin{cases}x + y = 2\\\ x - y = 0\end{cases} |

The examples use the decimal comma, so a semicolon separates values: vec(0,5; 2). With a decimal point a comma works too.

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
| Less than / greater than | x\<y | `x<y` | x \< y |
| Less than or equal to | x\<=y | `x<=y` | x \le y |
| Greater than or equal to | x>=y | `x>=y` | x \ge y |
| Plus or minus | x +- 3 | `x +- 3` | x \pm 3 |
| Distributed as (stochastics) | X sim B(n;0,3) | `X sim B(n;0,3)` | X \sim B(n; 0{,}3) |
| Approximately equal to | pi ~~ 3,14 | `pi ~~ 3,14` | \pi \approx 3{,}14 |
| Identical, congruent modulo | a -= b | `a -= b` | a \equiv b |
| Approximately (continuation line) | ~~ 45 \[mg\] | `~~ 45 [mg]` | {} \approx 45\\,\[\text{mg}\] |
| Towards +∞ | x -> oo | `x -> oo` | x \to \infty |
| Towards -∞ | x -> -oo | `x -> -oo` | x \to -\infty |

### Arithmetic

If a subscript or exponent has several parts, round brackets help: a_(n-1), x^(2n).

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Addition | a+b | `a+b` | a + b |
| Subtraction | a-b | `a-b` | a - b |
| Multiplication | a\*b | `a*b` | a \cdot b |
| Simple division | a/b | `a/b` | \frac{a}{b} |
| Fraction notation | (a+b)/(a-b) | `(a+b)/(a-b)` | \frac{a + b}{a - b} |
| Mixed number | mixed(4;3;5) | `mixed(4;3;5)` | 4\frac{3}{5} |
| Divides | 3 mid 12 | `3 mid 12` | 3 \mid 12 |
| Does not divide | 5 !mid 12 | `5 !mid 12` | 5 \nmid 12 |
| Power | x^2 | `x^2` | x^{2} |
| Subscript | a\_(n-1) | `a_(n-1)` | a\_{n - 1} |
| Double subscript | x\_(1,2) | `x_(1,2)` | x\_{1, 2} |
| Subscript of digit and letter | a\_1n | `a_1n` | a\_{1n} |
| Decimal number in the subscript | f\_(0,5)(x) | `f_(0,5)(x)` | f\_{0{,}5}(x) |
| Factorial | n! | `n!` | n! |
| Square root | sqrt(x) | `sqrt(x)` | \sqrt{x} |
| n-th root | root(3)(x) | `root(3)(x)` | \sqrt\[3\]{x} |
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
| Percent | 100% | `100%` | 100\\% |

### Functions

The base of the logarithm goes in brackets: log_(a)(x).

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
| Logarithm to base a | log\_(a)(x) | `log_(a)(x)` | \log\_{a}(x) |
| Inverse function | f^(-1)(x) | `f^(-1)(x)` | f^{-1}(x) |
| Composition | f @ g | `f @ g` | f \circ g |
| Composition with argument | (f @ g)(x) | `(f @ g)(x)` | (f \circ g)(x) |

### Calculus

In integrals with bounds the integrand goes in brackets. Infinity is written oo.

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Limit | lim\_(x->a) f(x) | `lim_(x->a) f(x)` | \lim\_{x \to a} f(x) |
| Limit from the right | lim\_(x->0^+) f(x) | `lim_(x->0^+) f(x)` | \lim\_{x \to 0^{+}} f(x) |
| Limit from the left | lim\_(x->a^-) f(x) | `lim_(x->a^-) f(x)` | \lim\_{x \to a^{-}} f(x) |
| Derivative, 1st order | f'(x) | `f'(x)` | f'(x) |
| Derivative, 2nd order | f''(x) | `f''(x)` | f''(x) |
| Derivative, 3rd order | f'''(x) | `f'''(x)` | f'''(x) |
| Derivative, n-th order (exponent notation) | f^(2)(x) | `f^(2)(x)` | f^{(2)}(x) |
| Derivative, quotient notation | (dy)/(dx) | `(dy)/(dx)` | \frac{dy}{dx} |
| Sum | sum\_(i=1)^n a\_i | `sum_(i=1)^n a_i` | \sum\_{i = 1}^{n} a\_{i} |
| Product | prod\_(i=1)^n a\_i | `prod_(i=1)^n a_i` | \prod\_{i = 1}^{n} a\_{i} |
| Integral, definite | int\_a^b (f(x)) dx | `int_a^b (f(x)) dx` | \int\_{a}^{b} (f(x))\\,dx |
| Integral, with numbers | int\_0^1 (x^2) dx | `int_0^1 (x^2) dx` | \int\_{0}^{1} (x^{2})\\,dx |
| Integral, indefinite | int(f(x);x) | `int(f(x);x)` | \int f(x)\\,dx |
| Integral, indefinite (alt.) | int f(x) dx | `int f(x) dx` | \int f(x)\\,dx |
| Evaluation bracket (fundamental theorem) | \[F(x)\]\_a^b | `[F(x)]_a^b` | \[F(x)\]\_{a}^{b} |
| Case distinction | cases((x^2::x>=0)(-x::x\<0)) | `cases((x^2::x>=0)(-x::x<0))` | \begin{cases}x^{2} & \text{for } x \ge 0\\\ -x & \text{for } x \< 0\end{cases} |
| System of equations | cases((x+y=2)(x-y=0)) | `cases((x+y=2)(x-y=0))` | \begin{cases}x + y = 2\\\ x - y = 0\end{cases} |
| Lambda / mapping | lambda(x;x^2) | `lambda(x;x^2)` | x\mapsto x^{2} |
| Indexed function (family of curves) | f\_n(x) | `f_n(x)` | f\_{n}(x) |
| Indexed function with argument | K\_1(t) | `K_1(t)` | K\_{1}(t) |
| Partial derivative | (del f)/(del x) | `(del f)/(del x)` | \frac{\partial f}{\partial x} |
| Nabla operator | nabla f | `nabla f` | \nabla f |
| Gradient | grad(f) | `grad(f)` | \operatorname{grad}(f) |
| Divergence | div(vec(F)) | `div(vec(F))` | \operatorname{div}(\vec{F}) |
| Curl (rot) | rot(vec(F)) | `rot(vec(F))` | \operatorname{rot}(\vec{F}) |
| Curl (English name curl) | curl(vec(F)) | `curl(vec(F))` | \operatorname{rot}(\vec{F}) |
| Double integral | iint\_D (f(x;y)) dA | `iint_D (f(x;y)) dA` | \iint\_{D} (f(x; y))\\,dA |
| Triple integral | iiint\_V (f) dV | `iiint_V (f) dV` | \iiint\_{V} (f)\\,dV |
| Line integral, closed | oint\_C (f) ds | `oint_C (f) ds` | \oint\_{C} (f)\\,ds |
| Convolution (star operator) | f \*\* g | `f ** g` | f \ast g |
| Vector-valued function | vec(r)(t) | `vec(r)(t)` | \vec{r}(t) |
| Function with a hat | hat(N)(t) | `hat(N)(t)` | \hat{N}(t) |
| Line integral with vector differential | int\_C vec(F)\*d vec(r) | `int_C vec(F)*d vec(r)` | \int\_{C} \vec{F} \cdot d\vec{r} |
| Double integral without bounds | iint f dA | `iint f dA` | \iint f\\,dA |

### Linear algebra

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Scalar product | vec(a)\*vec(b) | `vec(a)*vec(b)` | \vec{a} \cdot \vec{b} |
| Absolute value (vector length) | abs(vec(a)) | `abs(vec(a))` | \lvert \vec{a}\rvert |
| Inner product with angle brackets | \<\<u;v>> | `<<u;v>>` | \langle u; v\rangle |
| Norm (vector) | norm(vec(a)) | `norm(vec(a))` | \lVert \vec{a}\rVert |
| Column vector | vec(1;2;3) | `vec(1;2;3)` | \begin{pmatrix}1\\\2\\\3\end{pmatrix} |
| Named vector | vec(p)=vec(x;y;z-3) | `vec(p)=vec(x;y;z-3)` | \vec{p} = \begin{pmatrix}x\\\y\\\z - 3\end{pmatrix} |
| Matrix | mat((a;b)(c;d)) | `mat((a;b)(c;d))` | \begin{pmatrix}a & b\\\ c & d\end{pmatrix} |
| Augmented matrix | mat((a;b::c)(d;e::f)) | `mat((a;b::c)(d;e::f))` | \left(\begin{array}{cc\|c}a & b & c\\\ d & e & f\end{array}\right) |
| Matrix with dots | mat((a\_11;...;a\_1n)(vdots;ddots;vdots)(a\_m1;...;a\_mn)) | `mat((a_11;...;a_1n)(vdots;ddots;vdots)(a_m1;...;a_mn))` | \begin{pmatrix}a\_{11} & \ldots & a\_{1n}\\\ \vdots & \ddots & \vdots\\\ a\_{m1} & \ldots & a\_{mn}\end{pmatrix} |
| Determinant | det(A) | `det(A)` | \det(A) |
| Vector arrow | vec(a) | `vec(a)` | \vec{a} |
| Vector product | vec(a) xx vec(b) | `vec(a) xx vec(b)` | \vec{a} \times \vec{b} |

### Stochastics

In the distributions d stands for single probability or density, c for cumulative, q for quantile. λ is written ~l for short, because lambda denotes the mapping.

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Binomial coefficient | binom(n;k) | `binom(n;k)` | \binom{n}{k} |
| Binomial coefficient (alias) | binco(n;k) | `binco(n;k)` | \binom{n}{k} |
| Factorial | n! | `n!` | n! |
| Probability | P(X \<= k) | `P(X <= k)` | \mathrm{P}(X \le k) |
| Conditional probability | P(A \| B) | `P(A \| B)` | \mathrm{P}(A \mid B) |
| Conditional probability (IQB form) | P\_A(B) | `P_A(B)` | \mathrm{P}\_{A}(B) |
| Binomial distribution (IQB form) | P\_p^n(X = k) | `P_p^n(X = k)` | \mathrm{P}\_{p}^{n}(X = k) |
| Variance | Var(X) | `Var(X)` | \operatorname{Var}(X) |
| Density of the normal distribution | phi(x) | `phi(x)` | \varphi(x) |
| Distribution statement | X sim B(n;p) | `X sim B(n;p)` | X \sim B(n; p) |
| Binomial distribution, P(X = k) | dbinom(n;p;k) | `dbinom(n;p;k)` | \operatorname{dbinom}(n; p; k) |
| Cumulative binomial distribution, P(X \<= k) | cbinom(n;p;k) | `cbinom(n;p;k)` | \operatorname{cbinom}(n; p; k) |
| Quantile of the binomial distribution | qbinom(q;n;p) | `qbinom(q;n;p)` | \operatorname{qbinom}(q; n; p) |
| Hypergeometric, P(X = k) | dhyper(N;M;n;k) | `dhyper(N;M;n;k)` | \operatorname{dhyper}(N; M; n; k) |
| Hypergeometric cumulative, P(X \<= k) | chyper(N;M;n;k) | `chyper(N;M;n;k)` | \operatorname{chyper}(N; M; n; k) |
| Poisson, P(X = k) | dpoisson(~l;k) | `dpoisson(~l;k)` | \operatorname{dpoisson}(\lambda; k) |
| Poisson cumulative, P(X \<= k) | cpoisson(~l;k) | `cpoisson(~l;k)` | \operatorname{cpoisson}(\lambda; k) |
| Normal distribution, density | dnormal(x;mu;sigma) | `dnormal(x;mu;sigma)` | \operatorname{dnormal}(x; \mu; \sigma) |
| Cumulative normal distribution | cnormal(x;mu;sigma) | `cnormal(x;mu;sigma)` | \operatorname{cnormal}(x; \mu; \sigma) |
| Quantile of the normal distribution | qnormal(q;mu;sigma) | `qnormal(q;mu;sigma)` | \operatorname{qnormal}(q; \mu; \sigma) |
| Random number from 1 to n | rand(n) | `rand(n)` | \operatorname{rand}(n) |
| Random list, k numbers from 1 to n | rand(n;k) | `rand(n;k)` | \operatorname{rand}(n; k) |
| Frequency table of a list | frequency(rand(n;k)) | `frequency(rand(n;k))` | \operatorname{frequency}(\operatorname{rand}(n; k)) |
| Count of one value in a list | frequency(rand(n;k);w) | `frequency(rand(n;k);w)` | \operatorname{frequency}(\operatorname{rand}(n; k); w) |

### Sets & logic

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Set | set(1;2;3;4) | `set(1;2;3;4)` | \\{1; 2; 3; 4\\} |
| Set (short notation) | {1;2;3} | `{1;2;3}` | \\{1; 2; 3\\} |
| Set with condition | set(x::"x is prime") | `set(x::"x is prime")` | \\{x\mid \text{x is prime}\\} |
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
| Equivalence | A \<=> B | `A <=> B` | A \Leftrightarrow B |
| Universal quantifier | AA x | `AA x` | \forall x |
| Existential quantifier | EE x | `EE x` | \exists x |
| Negation after an arrow | p => not q | `p => not q` | p \Rightarrow \neg q |

### Number sets

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Natural numbers | NN | `NN` | \mathbb{N} |
| Natural numbers with 0 | NN\_0 | `NN_0` | \mathbb{N}\_0 |
| Integers | ZZ | `ZZ` | \mathbb{Z} |
| Integers ≥ 0 | ZZ\_0 | `ZZ_0` | \mathbb{Z}\_0 |
| Negative integers with 0 | ZZ\_0^- | `ZZ_0^-` | \mathbb{Z}\_0^- |
| Positive integers with 0 | ZZ\_0^+ | `ZZ_0^+` | \mathbb{Z}\_0^+ |
| Rational numbers | QQ | `QQ` | \mathbb{Q} |
| Real numbers | RR | `RR` | \mathbb{R} |
| Positive real numbers | RR^+ | `RR^+` | \mathbb{R}^{+} |
| Positive real numbers with 0 | RR\_0^+ | `RR_0^+` | \mathbb{R}\_{0}^{+} |
| Complex numbers | CC | `CC` | \mathbb{C} |

### Intervals

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Closed interval | \[0; 1\] | `[0; 1]` | \[0; 1\] |
| Open interval | \]0; 1\[ | `]0; 1[` | \]0; 1\[ |
| Half-open interval (open on the left) | \]0; 1\] | `]0; 1]` | \]0; 1\] |
| Half-open interval (open on the right) | \[0; 1\[ | `[0; 1[` | \[0; 1\[ |
| Interval to infinity | \[0; oo\[ | `[0; oo[` | \[0; \infty\[ |

### Geometry

After a function the prime is the derivative, f'(x); after a point or line it is the image of a mapping, A'(3|4).

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Overline | bar(AB) | `bar(AB)` | \overline{AB} |
| Triangle | triangle(ABC) | `triangle(ABC)` | \triangle ABC |
| Angle | angle(BAC) | `angle(BAC)` | \angle\\,BAC |
| Parallel | g \|\| h | `g \|\| h` | g \parallel h |
| Not parallel | g !\|\| h | `g !\|\| h` | g \nparallel h |
| Perpendicular | g \_\|\_ h | `g _\|_ h` | g \perp h |
| Congruent | triangle(ABC) ~= triangle(DEF) | `triangle(ABC) ~= triangle(DEF)` | \triangle ABC \cong \triangle DEF |
| Point (2D) | P(1\|2) | `P(1\|2)` | P(1 \mid 2) |
| Point (3D) | P(1\|2\|3) | `P(1\|2\|3)` | P(1 \mid 2 \mid 3) |
| Unnamed point (3D) | (1\|2\|3) | `(1\|2\|3)` | (1 \mid 2 \mid 3) |
| Point with subscript | S\_(12)(0\|-3\|0) | `S_(12)(0\|-3\|0)` | S\_{12}(0 \mid -3 \mid 0) |
| Image point (reflection, projection) | A' | `A'` | A' |
| Second image | A'' | `A''` | A'' |
| Image point with coordinates | A'(3\|4\|5) | `A'(3\|4\|5)` | A'(3 \mid 4 \mid 5) |
| Image point with subscript | A\_1'(3\|4) | `A_1'(3\|4)` | A\_{1}'(3 \mid 4) |
| Image triangle | A'B'C' | `A'B'C'` | A'B'C' |
| Image line | g' | `g'` | g' |
| Parametric line | L=set(vec(0,8+0,4\*t;0,2+0,6\*t;t)::t in RR) | `L=set(vec(0,8+0,4*t;0,2+0,6*t;t)::t in RR)` | L = \\{\begin{pmatrix}0{,}8 + 0{,}4 \cdot t\\\0{,}2 + 0{,}6 \cdot t\\\t\end{pmatrix}\mid t \in \mathbb{R}\\} |

### Complex numbers

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Complex conjugate | conj(z) | `conj(z)` | \bar{z} |
| Complex conjugate (star) | z^\* | `z^*` | z^{\ast} |

### Text in formulas

A question mark in a formula is a gap to fill in.

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Text literal | "Hello" | `"Hello"` | \text{Hello} |
| Text inserted in a formula | x in RR "with" x > 0 | `x in RR "with" x > 0` | x \in \mathbb{R}\\;\text{with}\\;x > 0 |
| Gap (set in red) | 5 - ? | `5 - ?` | 5 - \class{else-gap}{\text{?}} |
| Gap in an exponent | x^(5\*?) | `x^(5*?)` | x^{5 \cdot \class{else-gap}{\text{?}}} |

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

Charges with a number go in brackets, charges with a letter in quotation marks.

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Molecular formula (water) | H\_2O | `H_2O` | H\_{2}O |
| Chemical ion | Na^+ | `Na^+` | Na^{+} |
| Chemical ion | Cl^- | `Cl^-` | Cl^{-} |
| Chemical ion (divalent) | Ca^(2+) | `Ca^(2+)` | Ca^{2+} |
| Chemical ion (complex) | SO\_4^(2-) | `SO_4^(2-)` | SO\_{4}^{2-} |
| Chemical ion | H\_3O^+ | `H_3O^+` | H\_{3}O^{+} |
| Chemical ion | OH^- | `OH^-` | OH^{-} |
| Ion with variable charge | A^"n+" | `A^"n+"` | A^{\text{n+}} |
| Reaction arrow | A -> B | `A -> B` | A \to B |
| Equilibrium arrow | a\*A + b\*B rlh c\*C + d\*D | `a*A + b*B rlh c*C + d*D` | a \cdot A + b \cdot B \rightleftharpoons c \cdot C + d \cdot D |

## Special cases & advanced notations

### Equivalence transformations (step notation)

The calculation step follows a vertical bar, also for example |-3 or |:5.

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Step: take the root | x=8 \|^(1/3) | `x=8 \|^(1/3)` | x = 8 \quad \mid {}^{\frac{1}{3}} |

### Line continuation

A line may begin with the relation sign; there is no need to repeat the left-hand side.

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Continuation with = | =2\*8 | `=2*8` | {} = 2 \cdot 8 |
| Continuation with \<= | \<= 5 | `<= 5` | {} \le 5 |

### Punctuation at the end of a formula

A full stop or comma at the end belongs to the sentence, not to the calculation.

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Full stop at the end of a sentence | f(x) = x^2. | `f(x) = x^2.` | f(x) = x^{2}\mathpunct{.} |
| Comma within a sentence | x = 3, | `x = 3,` | x = 3\mathpunct{,} |

### Unit and label suffix

Units and numbers go in square brackets at the end.

| Topic | Input | Output | LaTeX |
|---|---|---|---|
| Unit (fraction) | x \[kg/m\] | `x [kg/m]` | x\\,\class{else-unit}{\[\mathrm{kg}/\mathrm{m}\]} |
| Numbering / label | x \[1\] | `x [1]` | x\\,\[1\] |

### Formula-block title and sub-tasks

A formula block can have a title and sub-tasks:

``` math Task 3
a) log_(2)(8)
b) log_(3)(27)
c) log_(10)(1000)
```

## About this page

Ideas and criticism are welcome by email to [info@buen.dev](mailto:info@buen.dev). For developers: the examples
are also available as test cases with LaTeX and MathML in [conformance.json](conformance.json). As of commit 6f6a8798a0f4.
Publisher: Knut Büttner. Licence of this text: CC BY-ND 4.0.
