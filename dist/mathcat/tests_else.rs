// Tests for the braille code "ELSE" (input: MathML as produced by the parser of ELSE notation, without annotations).
// The expected values were first obtained with MathCAT 0.7.2 (NVDA 2026.2) and an emulation of the ASCIIMath
// cleanup; they pass unchanged against MathCAT main b6bbaec with the rules in Rules/Braille/ELSE
// (only the differences to ASCIIMath, which they include).
// The tests else_en_* (09.12.2026) use synthetic MathML as it appears in English textbooks (bold vectors, square
// matrices, punctuation, function application without brackets ...). They check that such MathML is written in
// ELSE notation ("the notation writes meaning, not English typography").
use crate::common::*;
use anyhow::Result;

/// The name of the braille code (directory Rules/Braille/ELSE, BrailleCode preference value).
const CODE: &str = "ELSE";

#[test]
fn else_basic_sum() -> Result<()> {
    // ELSE input: a + b * c
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>a</mi><mo>+</mo><mi>b</mi><mo>⋅</mo><mi>c</mi></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"a+b*c"##)?;
    return Ok(());
}

#[test]
fn else_basic_paren() -> Result<()> {
    // ELSE input: (a + b) * c
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo form="prefix" stretchy="false">(</mo><mi>a</mi><mo>+</mo><mi>b</mi><mo form="postfix" stretchy="false">)</mo><mo>⋅</mo><mi>c</mi></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"(a+b)*c"##)?;
    return Ok(());
}

#[test]
fn else_basic_unary() -> Result<()> {
    // ELSE input: -(a + b)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo>−</mo><mo form="prefix" stretchy="false">(</mo><mi>a</mi><mo>+</mo><mi>b</mi><mo form="postfix" stretchy="false">)</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"-(a+b)"##)?;
    return Ok(());
}

#[test]
fn else_basic_neg_pow() -> Result<()> {
    // ELSE input: (-3)^2
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo form="prefix" stretchy="false">(</mo><mo form="prefix" stretchy="false">−</mo><mn>3</mn><msup><mo form="postfix" stretchy="false">)</mo><mn>2</mn></msup></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"(-3)^2"##)?;
    return Ok(());
}

#[test]
fn else_basic_pow_neg() -> Result<()> {
    // ELSE input: -3^2
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo>−</mo><msup><mn>3</mn><mn>2</mn></msup></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"-3^2"##)?;
    return Ok(());
}

#[test]
fn else_basic_frac_paren() -> Result<()> {
    // ELSE input: (a + b)/(c - d)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mrow><mi>c</mi><mo>−</mo><mi>d</mi></mrow></mfrac></semantics></math>"##;
    test_braille(CODE, expr, r##"(a+b)/(c-d)"##)?;
    return Ok(());
}

#[test]
fn else_basic_frac_chain() -> Result<()> {
    // ELSE input: a/b/c
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mfrac><mfrac><mi>a</mi><mi>b</mi></mfrac><mi>c</mi></mfrac></semantics></math>"##;
    test_braille(CODE, expr, r##"(a/b)/c"##)?;
    return Ok(());
}

#[test]
fn else_basic_pow_frac() -> Result<()> {
    // ELSE input: x^(a/b)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><msup><mi>x</mi><mfrac><mi>a</mi><mi>b</mi></mfrac></msup></semantics></math>"##;
    test_braille(CODE, expr, r##"x^(a/b)"##)?;
    return Ok(());
}

#[test]
fn else_basic_pow_chain() -> Result<()> {
    // ELSE input: x^(y^z)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><msup><mi>x</mi><msup><mi>y</mi><mi>z</mi></msup></msup></semantics></math>"##;
    test_braille(CODE, expr, r##"x^(y^z)"##)?;
    return Ok(());
}

#[test]
fn else_limit_juxtaposition() -> Result<()> {
    // ELSE input: n(n+1)/2
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mfrac><mrow><mi>n</mi><mo form="prefix" stretchy="false">(</mo><mi>n</mi><mo>+</mo><mn>1</mn><mo form="postfix" stretchy="false" lspace="0em" rspace="0em">)</mo></mrow><mn>2</mn></mfrac></semantics></math>"##;
    test_braille(CODE, expr, r##"(n(n+1))/2"##)?;
    return Ok(());
}

#[test]
fn else_nest_frac() -> Result<()> {
    // ELSE input: (1 + 1/(1 + 1/x))/(2 + y)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mfrac><mrow><mn>1</mn><mo>+</mo><mfrac><mn>1</mn><mrow><mn>1</mn><mo>+</mo><mfrac><mn scriptlevel="2" style="math-depth:2;">1</mn><mi scriptlevel="2" style="math-depth:2;">x</mi></mfrac></mrow></mfrac></mrow><mrow><mn>2</mn><mo>+</mo><mi>y</mi></mrow></mfrac></semantics></math>"##;
    test_braille(CODE, expr, r##"(1+1/(1+1/x) )/(2+y)"##)?;
    return Ok(());
}

#[test]
fn else_nest_root() -> Result<()> {
    // ELSE input: sqrt(1 + sqrt(1 + x))
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><msqrt><mrow><mn>1</mn><mo>+</mo><msqrt><mrow><mn>1</mn><mo>+</mo><mi>x</mi></mrow></msqrt></mrow></msqrt></semantics></math>"##;
    test_braille(CODE, expr, r##"sqrt(1+sqrt(1+x))"##)?;
    return Ok(());
}

#[test]
fn else_nest_root_n() -> Result<()> {
    // ELSE input: root(3)(x^2 + 1)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mroot><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>1</mn></mrow><mn>3</mn></mroot></semantics></math>"##;
    test_braille(CODE, expr, r##"root(3)(x^2+1)"##)?;
    return Ok(());
}

#[test]
fn else_nest_pow() -> Result<()> {
    // ELSE input: (x^2 + 1)^(n+1)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo form="prefix" stretchy="false">(</mo><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>1</mn><msup><mo form="postfix" stretchy="false">)</mo><mrow><mi>n</mi><mo>+</mo><mn>1</mn></mrow></msup></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"(x^2+1)^(n+1)"##)?;
    return Ok(());
}

#[test]
fn else_nest_pow_root() -> Result<()> {
    // ELSE input: sqrt(x^2 + y^2)^3
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><msup><msqrt><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup></mrow></msqrt><mn>3</mn></msup></semantics></math>"##;
    test_braille(CODE, expr, r##"sqrt(x^2+y^2)^3"##)?;
    return Ok(());
}

#[test]
fn else_nest_mixed() -> Result<()> {
    // ELSE input: mixed(4;3;5)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mn>4</mn><mfrac><mn>3</mn><mn>5</mn></mfrac></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"mixed(4;3;5)"##)?;
    return Ok(());
}

#[test]
fn else_nest_frac_in_root() -> Result<()> {
    // ELSE input: sqrt((a + b)/(c - d))
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><msqrt><mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mrow><mi>c</mi><mo>−</mo><mi>d</mi></mrow></mfrac></msqrt></semantics></math>"##;
    test_braille(CODE, expr, r##"sqrt( (a+b)/(c-d) )"##)?;
    return Ok(());
}

#[test]
fn else_idx_simple() -> Result<()> {
    // ELSE input: a_n + a_(n-1)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><msub><mi>a</mi><mi>n</mi></msub><mo>+</mo><msub><mi>a</mi><mrow><mi>n</mi><mo>−</mo><mn>1</mn></mrow></msub></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"a_n+a_(n-1)"##)?;
    return Ok(());
}

#[test]
fn else_idx_double() -> Result<()> {
    // ELSE input: x_(1,2)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><msub><mi>x</mi><mn>1,2</mn></msub></semantics></math>"##;
    test_braille(CODE, expr, r##"x_(1,2)"##)?;
    return Ok(());
}

#[test]
fn else_idx_both() -> Result<()> {
    // ELSE input: x_1^2
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><msubsup><mi>x</mi><mn>1</mn><mn>2</mn></msubsup></semantics></math>"##;
    test_braille(CODE, expr, r##"x_1^2"##)?;
    return Ok(());
}

#[test]
fn else_idx_multi() -> Result<()> {
    // ELSE input: A_(i j)^(k l)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><msubsup><mi>A</mi><mrow><mi mathvariant="normal">i</mi><mi>j</mi></mrow><mrow><mi>k</mi><mi>l</mi></mrow></msubsup></semantics></math>"##;
    test_braille(CODE, expr, r##"A_(ij)^(kl)"##)?;
    return Ok(());
}

#[test]
fn else_idx_chem() -> Result<()> {
    // ELSE input: SO_4^(2-)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>S</mi><msubsup><mi>O</mi><mn>4</mn><mrow><mn>2</mn><mo lspace="0em" rspace="0em">−</mo></mrow></msubsup></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"SO_4^(2-)"##)?;
    return Ok(());
}

#[test]
fn else_idx_fn() -> Result<()> {
    // ELSE input: f_n(x)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><msub><mi>f</mi><mi>n</mi></msub><mo form="prefix" stretchy="false">(</mo><mi>x</mi><mo form="postfix" stretchy="false">)</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"f_n(x)"##)?;
    return Ok(());
}

#[test]
fn else_idx_log() -> Result<()> {
    // ELSE input: log_(a)(x)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><msub><mi>log</mi><mi>a</mi></msub><mo>⁡</mo><mo form="prefix" stretchy="false">(</mo><mi>x</mi><mo form="postfix" stretchy="false">)</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"log_(a)(x)"##)?;
    return Ok(());
}

#[test]
fn else_idx_prime() -> Result<()> {
    // ELSE input: f'(x) + f''(x)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><msup><mi>f</mi><mo lspace="0em" rspace="0em" class="tml-prime prime-pad">′</mo></msup><mo form="prefix" stretchy="false">(</mo><mi>x</mi><mo form="postfix" stretchy="false">)</mo><mo>+</mo><msup><mi>f</mi><mrow><mo lspace="0em" rspace="0em" class="tml-prime prime-pad">′</mo><mo lspace="0em" rspace="0em" class="tml-prime">′</mo></mrow></msup><mo form="prefix" stretchy="false">(</mo><mi>x</mi><mo form="postfix" stretchy="false">)</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"f'(x)+f''(x)"##)?;
    return Ok(());
}

#[test]
fn else_idx_ableitung_n() -> Result<()> {
    // ELSE input: f^(2)(x)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><msup><mi>f</mi><mrow><mo form="prefix" stretchy="false" lspace="0em" rspace="0em">(</mo><mn>2</mn><mo form="postfix" stretchy="false" lspace="0em" rspace="0em">)</mo></mrow></msup><mo form="prefix" stretchy="false">(</mo><mi>x</mi><mo form="postfix" stretchy="false">)</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"f^(2) (x)"##)?;
    return Ok(());
}

#[test]
fn else_mat_2x2() -> Result<()> {
    // ELSE input: mat((a;b)(c;d))
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo fence="true" form="prefix">(</mo><mtable columnalign="center center"><mtr><mtd style="padding-left:0em;"><mi>a</mi></mtd><mtd style="padding-right:0em;"><mi>b</mi></mtd></mtr><mtr><mtd style="padding-left:0em;"><mi>c</mi></mtd><mtd style="padding-right:0em;"><mi>d</mi></mtd></mtr></mtable><mo fence="true" form="postfix">)</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"mat((a;b)(c;d))"##)?;
    return Ok(());
}

#[test]
fn else_mat_aug() -> Result<()> {
    // ELSE input: mat((a;b::c)(d;e::f))
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo fence="true" form="prefix">(</mo><mtable columnalign="center center center"><mtr><mtd style="padding-left:0pt;padding-right:5.9776pt;"><mi>a</mi></mtd><mtd style="padding-left:5.9776pt;padding-right:5.9776pt;border-right:0.06em solid;"><mi>b</mi></mtd><mtd style="padding-left:5.9776pt;padding-right:0pt;"><mi>c</mi></mtd></mtr><mtr><mtd style="padding-left:0pt;padding-right:5.9776pt;"><mi>d</mi></mtd><mtd style="padding-left:5.9776pt;padding-right:5.9776pt;border-right:0.06em solid;"><mi mathvariant="normal">e</mi></mtd><mtd style="padding-left:5.9776pt;padding-right:0pt;"><mi>f</mi></mtd></mtr></mtable><mo fence="true" form="postfix">)</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"mat((a;b::c)(d;e::f))"##)?;
    return Ok(());
}

#[test]
fn else_mat_dots() -> Result<()> {
    // ELSE input: mat((a_11;...;a_1n)(vdots;ddots;vdots)(a_m1;...;a_mn))
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo fence="true" form="prefix">(</mo><mtable columnalign="center center center"><mtr><mtd style="padding-left:0em;"><msub><mi>a</mi><mn>11</mn></msub></mtd><mtd><mo>…</mo></mtd><mtd style="padding-right:0em;"><mrow><msub><mi>a</mi><mn>1</mn></msub><mi>n</mi></mrow></mtd></mtr><mtr><mtd style="padding-left:0em;"><mrow><mi>⋮</mi><mspace width="0pt" height="14.944pt"/></mrow></mtd><mtd><mo>⋱</mo></mtd><mtd style="padding-right:0em;"><mrow><mi>⋮</mi><mspace width="0pt" height="14.944pt"/></mrow></mtd></mtr><mtr><mtd style="padding-left:0em;"><msub><mi>a</mi><mrow><mi>m</mi><mn>1</mn></mrow></msub></mtd><mtd><mo>…</mo></mtd><mtd style="padding-right:0em;"><msub><mi>a</mi><mrow><mi>m</mi><mi>n</mi></mrow></msub></mtd></mtr></mtable><mo fence="true" form="postfix">)</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"mat((a_(11);...;a_1 n)(vdots; ddots; vdots)(a_(m1);...;a_(mn)))"##)?;
    return Ok(());
}

#[test]
fn else_vec_col() -> Result<()> {
    // ELSE input: vec(1;2;3)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo fence="true" form="prefix">(</mo><mtable columnalign="center"><mtr><mtd style="padding-left:0em;padding-right:0em;"><mn>1</mn></mtd></mtr><mtr><mtd style="padding-left:0em;padding-right:0em;"><mn>2</mn></mtd></mtr><mtr><mtd style="padding-left:0em;padding-right:0em;"><mn>3</mn></mtd></mtr></mtable><mo fence="true" form="postfix">)</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"vec(1;2;3)"##)?;
    return Ok(());
}

#[test]
fn else_vec_arrow() -> Result<()> {
    // ELSE input: vec(a) xx vec(b)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mover><mi>a</mi><mo stretchy="false" style="transform:scale(0.75) translate(10%, 30%);">→</mo></mover><mo>×</mo><mover><mi>b</mi><mo stretchy="false" style="transform:scale(0.75) translate(10%, 30%);">→</mo></mover></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"vec(a) xx vec(b)"##)?;
    return Ok(());
}

#[test]
fn else_vec_abs() -> Result<()> {
    // ELSE input: abs(vec(a))
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo form="prefix" stretchy="false">|</mo><mover><mi>a</mi><mo stretchy="false" style="transform:scale(0.75) translate(10%, 30%);">→</mo></mover><mo form="postfix" stretchy="false">|</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"abs(vec(a))"##)?;
    return Ok(());
}

#[test]
fn else_vec_norm() -> Result<()> {
    // ELSE input: norm(vec(a))
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo form="prefix" stretchy="false">‖</mo><mover><mi>a</mi><mo stretchy="false" style="transform:scale(0.75) translate(10%, 30%);">→</mo></mover><mo form="postfix" stretchy="false">‖</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"norm(vec(a))"##)?;
    return Ok(());
}

#[test]
fn else_det() -> Result<()> {
    // ELSE input: det(A)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mrow><mi>det</mi><mo>⁡</mo></mrow><mo form="prefix" stretchy="false">(</mo><mi>A</mi><mo form="postfix" stretchy="false">)</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"det(A)"##)?;
    return Ok(());
}

#[test]
fn else_cases() -> Result<()> {
    // ELSE input: cases((x^2::x>=0)(-x::x<0))
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo fence="true" form="prefix">{</mo><mtable><mtr><mtd class="tml-left" style="padding-left:0em;padding-right:0em;"><msup><mi>x</mi><mn>2</mn></msup></mtd><mtd class="tml-left" style="padding-left:1em;padding-right:0em;"><mrow><mtext>für </mtext><mi>x</mi><mo>≥</mo><mn>0</mn></mrow></mtd></mtr><mtr><mtd class="tml-left" style="padding-left:0em;padding-right:0em;"><mrow><mo>−</mo><mi>x</mi></mrow></mtd><mtd class="tml-left" style="padding-left:1em;padding-right:0em;"><mrow><mtext>für </mtext><mi>x</mi><mo>&lt;</mo><mn>0</mn></mrow></mtd></mtr></mtable><mo fence="true" form="postfix"/></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"cases((x^2::x>=0)(-x::x<0))"##)?;
    return Ok(());
}

#[test]
fn else_fn_trig() -> Result<()> {
    // ELSE input: sin(x)^2 + cos(x)^2 = 1
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mrow><mi>sin</mi><mo>⁡</mo></mrow><mo form="prefix" stretchy="false">(</mo><mi>x</mi><msup><mo form="postfix" stretchy="false">)</mo><mn>2</mn></msup><mo>+</mo><mrow><mi>cos</mi><mo>⁡</mo></mrow><mo form="prefix" stretchy="false">(</mo><mi>x</mi><msup><mo form="postfix" stretchy="false">)</mo><mn>2</mn></msup><mo>=</mo><mn>1</mn></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"sin(x)^2+cos(x)^2 = 1"##)?;
    return Ok(());
}

#[test]
fn else_fn_trig_pow() -> Result<()> {
    // ELSE input: sin(x^2)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mrow><mi>sin</mi><mo>⁡</mo></mrow><mo form="prefix" stretchy="false">(</mo><msup><mi>x</mi><mn>2</mn></msup><mo form="postfix" stretchy="false">)</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"sin(x^2)"##)?;
    return Ok(());
}

#[test]
fn else_fn_exp() -> Result<()> {
    // ELSE input: e^(-x^2/2)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><msup><mi mathvariant="normal">e</mi><mfrac><mrow><mo lspace="0em" rspace="0em">−</mo><msup><mi>x</mi><mn scriptlevel="2">2</mn></msup></mrow><mn>2</mn></mfrac></msup></semantics></math>"##;
    test_braille(CODE, expr, r##"e^( (-x^2)/2)"##)?;
    return Ok(());
}

#[test]
fn else_fn_ln() -> Result<()> {
    // ELSE input: ln(x) + log(y)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mrow><mi>ln</mi><mo>⁡</mo></mrow><mo form="prefix" stretchy="false">(</mo><mi>x</mi><mo form="postfix" stretchy="false">)</mo><mo>+</mo><mrow><mi>log</mi><mo>⁡</mo></mrow><mo form="prefix" stretchy="false">(</mo><mi>y</mi><mo form="postfix" stretchy="false">)</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"ln(x)+log(y)"##)?;
    return Ok(());
}

#[test]
fn else_fn_def() -> Result<()> {
    // ELSE input: f(x) = (x^2 - 1)/(x + 1)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>f</mi><mo form="prefix" stretchy="false">(</mo><mi>x</mi><mo form="postfix" stretchy="false">)</mo><mo>=</mo><mfrac><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>−</mo><mn>1</mn></mrow><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow></mfrac></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"f(x) = (x^2-1)/(x+1)"##)?;
    return Ok(());
}

#[test]
fn else_fn_lambda() -> Result<()> {
    // ELSE input: lambda(x;x^2)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>x</mi><mo>↦</mo><msup><mi>x</mi><mn>2</mn></msup></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"lambda(x;x^2)"##)?;
    return Ok(());
}

#[test]
fn else_ana_sum() -> Result<()> {
    // ELSE input: sum_(k=1)^n k^2
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><msubsup><mo movablelimits="false">∑</mo><mrow><mi>k</mi><mo>=</mo><mn>1</mn></mrow><mi>n</mi></msubsup><msup><mi>k</mi><mn>2</mn></msup></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"sum_(k=1)^n k^2"##)?;
    return Ok(());
}

#[test]
fn else_ana_prod() -> Result<()> {
    // ELSE input: prod_(i=1)^n a_i
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><msubsup><mo movablelimits="false">∏</mo><mrow><mi mathvariant="normal">i</mi><mo>=</mo><mn>1</mn></mrow><mi>n</mi></msubsup><msub><mi>a</mi><mi mathvariant="normal">i</mi></msub></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"prod_(i=1)^n a_i"##)?;
    return Ok(());
}

#[test]
fn else_ana_int() -> Result<()> {
    // ELSE input: int_a^b (f(x)) dx
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><msubsup><mo movablelimits="false">∫</mo><mi>a</mi><mi>b</mi></msubsup><mo form="prefix" stretchy="false">(</mo><mi>f</mi><mo form="prefix" stretchy="false">(</mo><mi>x</mi><mo form="postfix" stretchy="false">)</mo><mo form="postfix" stretchy="false">)</mo><mspace width="0.1667em"/><mi>d</mi><mi>x</mi></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"int_a^b (f(x)) dx"##)?;
    return Ok(());
}

#[test]
fn else_ana_int_general() -> Result<()> {
    // ELSE input: int(f(x);x)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo movablelimits="false">∫</mo><mi>f</mi><mo form="prefix" stretchy="false">(</mo><mi>x</mi><mo form="postfix" stretchy="false">)</mo><mspace width="0.1667em"/><mi>d</mi><mi>x</mi></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"int f(x) dx"##)?;
    return Ok(());
}

#[test]
fn else_ana_lim() -> Result<()> {
    // ELSE input: lim_(x->0) sin(x)/x = 1
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><msub><mi>lim</mi><mrow><mi>x</mi><mo>→</mo><mn>0</mn></mrow></msub><mo>⁡</mo><mspace width="0.1667em"/><mfrac><mrow><mrow><mi>sin</mi><mo>⁡</mo></mrow><mo form="prefix" stretchy="false">(</mo><mi>x</mi><mo form="postfix" stretchy="false" lspace="0em" rspace="0em">)</mo></mrow><mi>x</mi></mfrac><mo>=</mo><mn>1</mn></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"lim_(x->0) (sin(x))/x = 1"##)?;
    return Ok(());
}

#[test]
fn else_ana_lim_display() -> Result<()> {
    // ELSE input (display block, parsed to munder): lim_(h->0) ((e^h - 1)/h) = 1
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><munder><mi>lim</mi><mrow><mi>h</mi><mo>→</mo><mn>0</mn></mrow></munder><mo>⁡</mo><mrow><mo fence="true" form="prefix">(</mo><mfrac><mrow><msup><mi mathvariant="normal">e</mi><mi>h</mi></msup><mo>−</mo><mn>1</mn></mrow><mi>h</mi></mfrac><mo fence="true" form="postfix">)</mo></mrow><mo>=</mo><mn>1</mn></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"lim_(h->0) ( (e^h-1)/h) = 1"##)?;
    return Ok(());
}

#[test]
fn else_ana_diffquot() -> Result<()> {
    // ELSE input: (dy)/(dx)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></semantics></math>"##;
    test_braille(CODE, expr, r##"dy/dx"##)?;
    return Ok(());
}

#[test]
fn else_ana_eval() -> Result<()> {
    // ELSE input: [F(x)]_a^b
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo form="prefix" stretchy="false">[</mo><mi>F</mi><mo form="prefix" stretchy="false">(</mo><mi>x</mi><mo form="postfix" stretchy="false">)</mo><msubsup><mo form="postfix" stretchy="false">]</mo><mi>a</mi><mi>b</mi></msubsup></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"[F(x)]_a^b"##)?;
    return Ok(());
}

#[test]
fn else_set_list() -> Result<()> {
    // ELSE input: set(1;2;3)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo form="prefix" stretchy="false">{</mo><mn>1</mn><mo separator="true">,</mo><mn>2</mn><mo separator="true">,</mo><mn>3</mn><mo form="postfix" stretchy="false">}</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"set(1;2;3)"##)?;
    return Ok(());
}

#[test]
fn else_set_cond() -> Result<()> {
    // ELSE input: set(x::x in RR)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo form="prefix" stretchy="false">{</mo><mi>x</mi><mo lspace="0.22em" rspace="0.22em" stretchy="false">|</mo><mi>x</mi><mo>∈</mo><mi>ℝ</mi><mo form="postfix" stretchy="false">}</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"set(x::x in RR)"##)?;
    return Ok(());
}

#[test]
fn else_set_ops() -> Result<()> {
    // ELSE input: A uu B nn C
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>A</mi><mo>∪</mo><mi>B</mi><mo>∩</mo><mi>C</mi></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"A uu B nn C"##)?;
    return Ok(());
}

#[test]
fn else_set_sub() -> Result<()> {
    // ELSE input: A sube B
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>A</mi><mo>⊆</mo><mi>B</mi></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"A sube B"##)?;
    return Ok(());
}

#[test]
fn else_set_interval() -> Result<()> {
    // ELSE input: ]0; 1]
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo form="postfix" stretchy="false">]</mo><mn>0</mn><mo separator="true">,</mo><mn>1</mn><mo form="postfix" stretchy="false">]</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"]0;1]"##)?;
    return Ok(());
}

#[test]
fn else_set_interval_inf() -> Result<()> {
    // ELSE input: [0; oo[
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo form="prefix" stretchy="false">[</mo><mn>0</mn><mo separator="true">,</mo><mi>∞</mi><mo form="prefix" stretchy="false">[</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"[0; oo["##)?;
    return Ok(());
}

#[test]
fn else_set_numbers() -> Result<()> {
    // ELSE input: x in RR^+
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>x</mi><mo>∈</mo><msup><mi>ℝ</mi><mo lspace="0em" rspace="0em">+</mo></msup></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"x in RR^+"##)?;
    return Ok(());
}

#[test]
fn else_logic_impl() -> Result<()> {
    // ELSE input: A => B
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>A</mi><mo stretchy="false">⇒</mo><mi>B</mi></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"A => B"##)?;
    return Ok(());
}

#[test]
fn else_logic_iff() -> Result<()> {
    // ELSE input: A <=> B
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>A</mi><mo stretchy="false">⇔</mo><mi>B</mi></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"A <=> B"##)?;
    return Ok(());
}

#[test]
fn else_logic_quant() -> Result<()> {
    // ELSE input: AA x in RR: x^2 >= 0
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>∀</mi><mi>x</mi><mo>∈</mo><mi>ℝ</mi><mo lspace="0.2222em" rspace="0.2222em">:</mo><msup><mi>x</mi><mn>2</mn></msup><mo>≥</mo><mn>0</mn></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"AA x in RR:x^2 >= 0"##)?;
    return Ok(());
}

#[test]
fn else_logic_not() -> Result<()> {
    // ELSE input: not A and B or C
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo form="prefix" stretchy="false">¬</mo><mi>A</mi><mo>∧</mo><mi>B</mi><mo>∨</mo><mi>C</mi></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"not A and B or C"##)?;
    return Ok(());
}

#[test]
fn else_rel_chain() -> Result<()> {
    // ELSE input: a <= b != c
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>a</mi><mo>≤</mo><mi>b</mi><mo>≠</mo><mi>c</mi></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"a <= b != c"##)?;
    return Ok(());
}

#[test]
fn else_rel_approx() -> Result<()> {
    // ELSE input: pi ~~ 3,14
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>π</mi><mo>≈</mo><mn>3,14</mn></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"pi ~~ 3,14"##)?;
    return Ok(());
}

#[test]
fn else_stoch_binom() -> Result<()> {
    // ELSE input: binom(n;k)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo fence="true">(</mo><mfrac linethickness="0px"><mi>n</mi><mi>k</mi></mfrac><mo fence="true">)</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"binom(n;k)"##)?;
    return Ok(());
}

#[test]
fn else_stoch_p() -> Result<()> {
    // ELSE input: P(A | B)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mrow><mi mathvariant="normal">P</mi></mrow><mo form="prefix" stretchy="false">(</mo><mi>A</mi><mo lspace="0.22em" rspace="0.22em" stretchy="false">|</mo><mi>B</mi><mo form="postfix" stretchy="false">)</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"P(A|B)"##)?;
    return Ok(());
}

#[test]
fn else_stoch_dist() -> Result<()> {
    // ELSE input: X sim B(n; p)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>X</mi><mo>∼</mo><mi>B</mi><mo form="prefix" stretchy="false">(</mo><mi>n</mi><mo separator="true">,</mo><mi>p</mi><mo form="postfix" stretchy="false">)</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"X sim B(n;p)"##)?;
    return Ok(());
}

#[test]
fn else_stoch_fn() -> Result<()> {
    // ELSE input: dbinom(n;p;k)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>dbinom</mi><mo>⁡</mo><mo form="prefix" stretchy="false">(</mo><mi>n</mi><mo separator="true">,</mo><mi>p</mi><mo separator="true">,</mo><mi>k</mi><mo form="postfix" stretchy="false">)</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"dbinom(n;p;k)"##)?;
    return Ok(());
}

#[test]
fn else_stoch_fact() -> Result<()> {
    // ELSE input: n!/(k!*(n-k)!)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mfrac><mrow><mi>n</mi><mo form="postfix" stretchy="false" lspace="0em" rspace="0em">!</mo></mrow><mrow><mi>k</mi><mo form="postfix" stretchy="false">!</mo><mo>⋅</mo><mo form="prefix" stretchy="false">(</mo><mi>n</mi><mo>−</mo><mi>k</mi><mo form="postfix" stretchy="false">)</mo><mo form="postfix" stretchy="false" lspace="0em" rspace="0em">!</mo></mrow></mfrac></semantics></math>"##;
    test_braille(CODE, expr, r##"(n!)/(k!*(n-k)!)"##)?;
    return Ok(());
}

#[test]
fn else_unit_simple() -> Result<()> {
    // ELSE input: x [kg/m]
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>x</mi><mspace width="0.1667em"/><mrow class="else-unit"><mo form="prefix" stretchy="false" lspace="0em" rspace="0em" aria-hidden="true">[</mo><mrow><mtext/><mi>kg</mi></mrow><mi>/</mi><mrow><mi mathvariant="normal">m</mi></mrow><mo form="postfix" stretchy="false" lspace="0em" rspace="0em" aria-hidden="true">]</mo></mrow></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"x [kg/m]"##)?;
    return Ok(());
}

#[test]
fn else_text_literal() -> Result<()> {
    // ELSE input: x in RR "mit" x > 0
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>x</mi><mo>∈</mo><mi>ℝ</mi><mspace width="0.2778em"/><mtext>mit</mtext><mspace width="0.2778em"/><mi>x</mi><mo>&gt;</mo><mn>0</mn></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"x in RR "mit" x > 0"##)?;
    return Ok(());
}

#[test]
fn else_text_set() -> Result<()> {
    // ELSE input: set(x::"x ist Primzahl")
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mo form="prefix" stretchy="false">{</mo><mi>x</mi><mo lspace="0.22em" rspace="0.22em" stretchy="false">|</mo><mtext>x ist Primzahl</mtext><mo form="postfix" stretchy="false">}</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"set(x::"x ist Primzahl")"##)?;
    return Ok(());
}

#[test]
fn else_text_percent() -> Result<()> {
    // ELSE input: 100% + 5%
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mn>100</mn><mi>%</mi><mo>+</mo><mn>5</mn><mi>%</mi></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"100%+5%"##)?;
    return Ok(());
}

#[test]
fn else_text_degree() -> Result<()> {
    // ELSE input: sin(deg(45))
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mrow><mi>sin</mi><mo>⁡</mo></mrow><mo form="prefix" stretchy="false">(</mo><msup><mn>45</mn><mo lspace="0em" rspace="0em">∘</mo></msup><mo form="postfix" stretchy="false">)</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"sin(45°)"##)?;
    return Ok(());
}

#[test]
fn else_geo_bar() -> Result<()> {
    // ELSE input: bar(AB)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><menclose notation="top" class="tml-overline"><mrow><mi>A</mi><mi>B</mi></mrow></menclose></semantics></math>"##;
    test_braille(CODE, expr, r##"bar(AB)"##)?;
    return Ok(());
}

#[test]
fn else_geo_triangle() -> Result<()> {
    // ELSE input: triangle(ABC)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>△</mi><mi>A</mi><mi>B</mi><mi>C</mi></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"triangle(ABC)"##)?;
    return Ok(());
}

#[test]
fn else_geo_angle() -> Result<()> {
    // ELSE input: angle(BAC)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>∠</mi><mspace width="0.1667em"/><mi>B</mi><mi>A</mi><mi>C</mi></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"angle(BAC)"##)?;
    return Ok(());
}

#[test]
fn else_geo_point() -> Result<()> {
    // ELSE input: P(1|2|3)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>P</mi><mo form="prefix" stretchy="false">(</mo><mn>1</mn><mo lspace="0.22em" rspace="0.22em" stretchy="false">|</mo><mn>2</mn><mo lspace="0.22em" rspace="0.22em" stretchy="false">|</mo><mn>3</mn><mo form="postfix" stretchy="false">)</mo></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"P(1|2|3)"##)?;
    return Ok(());
}

#[test]
fn else_geo_parallel() -> Result<()> {
    // ELSE input: g || h
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>g</mi><mo>∥</mo><mi>h</mi></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"g || h"##)?;
    return Ok(());
}

#[test]
fn else_greek() -> Result<()> {
    // ELSE input: alpha + beta = pi
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>α</mi><mo>+</mo><mi>β</mi><mo>=</mo><mi>π</mi></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"alpha+beta = pi"##)?;
    return Ok(());
}

#[test]
fn else_greek_var() -> Result<()> {
    // ELSE input: phi(x) + varphi
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mi>φ</mi><mo form="prefix" stretchy="false">(</mo><mi>x</mi><mo form="postfix" stretchy="false">)</mo><mo>+</mo><mi>φ</mi></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"phi(x)+phi"##)?;
    return Ok(());
}

#[test]
fn else_num_decimal() -> Result<()> {
    // ELSE input: 3,5 + 0,25
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mn>3,5</mn><mo>+</mo><mn>0,25</mn></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"3,5+0,25"##)?;
    return Ok(());
}

#[test]
fn else_num_grouped() -> Result<()> {
    // ELSE input: 1 000 000 + 2
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><mn>1000000</mn><mo>+</mo><mn>2</mn></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"1000000+2"##)?;
    return Ok(());
}

#[test]
fn else_umlaut_ident() -> Result<()> {
    // ELSE input: V_rück = k_rück*c
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML" lang="de" xml:lang="de"><semantics><mrow><msub><mi>V</mi><mtext>rück</mtext></msub><mo>=</mo><msub><mi>k</mi><mtext>rück</mtext></msub><mo>⋅</mo><mi>c</mi></mrow></semantics></math>"##;
    test_braille(CODE, expr, r##"V_("rück") = k_("rück")*c"##)?;
    return Ok(());
}

#[test]
fn else_en_fett_vektor_mi() -> Result<()> {
    // MathML as in English textbooks (fett-vektor-mi)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi mathvariant="bold">v</mi><mo>=</mo><mn>2</mn><mi mathvariant="bold">u</mi><mo>+</mo><mi mathvariant="bold">w</mi></math>"##;
    test_braille(CODE, expr, r##"vec(v) = 2 vec(u)+vec(w)"##)?;
    return Ok(());
}

#[test]
fn else_en_fett_null_mn() -> Result<()> {
    // MathML as in English textbooks (fett-null-mn)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi mathvariant="bold">v</mi><mo>≠</mo><mn mathvariant="bold">0</mn></math>"##;
    test_braille(CODE, expr, r##"vec(v) != vec(0)"##)?;
    return Ok(());
}

#[test]
fn else_en_fett_index() -> Result<()> {
    // MathML as in English textbooks (fett-index)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><msub><mi mathvariant="bold">v</mi><mn>1</mn></msub><mo>+</mo><msub><mi mathvariant="bold">v</mi><mn>2</mn></msub></math>"##;
    test_braille(CODE, expr, r##"vec(v)_1+vec(v)_2"##)?;
    return Ok(());
}

#[test]
fn else_en_matrix_eckig() -> Result<()> {
    // MathML as in English textbooks (matrix-eckig)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>A</mi><mo>=</mo><mrow><mo>[</mo><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr><mtr><mtd><mn>3</mn></mtd><mtd><mn>4</mn></mtd></mtr></mtable><mo>]</mo></mrow></math>"##;
    test_braille(CODE, expr, r##"A = mat((1;2)(3;4))"##)?;
    return Ok(());
}

#[test]
fn else_en_vektor_eckig() -> Result<()> {
    // MathML as in English textbooks (vektor-eckig)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mo>[</mo><mtable><mtr><mtd><mn>1</mn></mtd></mtr><mtr><mtd><mn>2</mn></mtd></mtr></mtable><mo>]</mo></mrow></math>"##;
    test_braille(CODE, expr, r##"vec(1;2)"##)?;
    return Ok(());
}

#[test]
fn else_en_determinante_striche() -> Result<()> {
    // MathML as in English textbooks (determinante-striche)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mo>|</mo><mtable><mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr><mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr></mtable><mo>|</mo></mrow></math>"##;
    test_braille(CODE, expr, r##"det(mat((a;b)(c;d)))"##)?;
    return Ok(());
}

#[test]
fn else_en_pfeil_folgt() -> Result<()> {
    // MathML as in English textbooks (pfeil-folgt)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>p</mi><mo>⟹</mo><mi>q</mi></math>"##;
    test_braille(CODE, expr, r##"p => q"##)?;
    return Ok(());
}

#[test]
fn else_en_pfeil_aequivalent() -> Result<()> {
    // MathML as in English textbooks (pfeil-aequivalent)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>p</mi><mo>⟺</mo><mi>q</mi></math>"##;
    test_braille(CODE, expr, r##"p <=> q"##)?;
    return Ok(());
}

#[test]
fn else_en_pfeil_lang() -> Result<()> {
    // MathML as in English textbooks (pfeil-lang)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>x</mi><mo>⟶</mo><mn>0</mn></math>"##;
    test_braille(CODE, expr, r##"x -> 0"##)?;
    return Ok(());
}

#[test]
fn else_en_gleichungsnummer() -> Result<()> {
    // MathML as in English textbooks (gleichungsnummer)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mtable><mlabeledtr><mtd><mtext>(1.2)</mtext></mtd><mtd><mi>y</mi><mo>=</mo><mn>2</mn><mi>x</mi></mtd></mlabeledtr></mtable></math>"##;
    test_braille(CODE, expr, r##"y=2x [1.2]"##)?;
    return Ok(());
}

#[test]
fn else_en_tabelle_eine_zeile() -> Result<()> {
    // MathML as in English textbooks (tabelle-eine-zeile)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mtable><mtr><mtd><mi>y</mi><mo>=</mo><mn>2</mn><mi>x</mi></mtd></mtr></mtable></math>"##;
    test_braille(CODE, expr, r##"y=2x"##)?;
    return Ok(());
}

#[test]
fn else_en_satzzeichen_komma() -> Result<()> {
    // MathML as in English textbooks (satzzeichen-komma)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>x</mi><mo>=</mo><mn>2</mn><mo>,</mo></math>"##;
    test_braille(CODE, expr, r##"x = 2,"##)?;
    return Ok(());
}

#[test]
fn else_en_satzzeichen_semikolon() -> Result<()> {
    // MathML as in English textbooks (satzzeichen-semikolon)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>x</mi><mo>=</mo><mn>2</mn><mo>;</mo></math>"##;
    test_braille(CODE, expr, r##"x = 2,"##)?;
    return Ok(());
}

#[test]
fn else_en_satzzeichen_doppelpunkt() -> Result<()> {
    // MathML as in English textbooks (satzzeichen-doppelpunkt)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>=</mo><mn>2</mn><mi>x</mi><mo>:</mo></math>"##;
    test_braille(CODE, expr, r##"f(x) = 2x."##)?;
    return Ok(());
}

#[test]
fn else_en_satzzeichen_im_mrow() -> Result<()> {
    // MathML as in English textbooks (satzzeichen-im-mrow)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>y</mi><mo>=</mo><mfrac><mn>1</mn><mi>x</mi></mfrac></mrow><mo>.</mo></math>"##;
    test_braille(CODE, expr, r##"y = 1/x."##)?;
    return Ok(());
}

#[test]
fn else_en_verkettung_ring() -> Result<()> {
    // MathML as in English textbooks (verkettung-ring)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>(</mo><mi>f</mi><mo>∘</mo><mi>g</mi><mo>)</mo><mo>(</mo><mi>x</mi><mo>)</mo><mo>=</mo><mi>f</mi><mo>(</mo><mi>g</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>)</mo></math>"##;
    test_braille(CODE, expr, r##"(f @ g)(x) = f(g(x))"##)?;
    return Ok(());
}

#[test]
fn else_en_grad_ring() -> Result<()> {
    // MathML as in English textbooks (grad-ring)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><msup><mn>60</mn><mo>∘</mo></msup></math>"##;
    test_braille(CODE, expr, r##"60°"##)?;
    return Ok(());
}

#[test]
fn else_en_teilt() -> Result<()> {
    // MathML as in English textbooks (teilt)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>3</mn><mo>∣</mo><mn>12</mn></math>"##;
    test_braille(CODE, expr, r##"3 mid 12"##)?;
    return Ok(());
}

#[test]
fn else_en_teilt_nicht() -> Result<()> {
    // MathML as in English textbooks (teilt-nicht)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>5</mn><mo>∤</mo><mn>12</mn></math>"##;
    test_braille(CODE, expr, r##"5 !mid 12"##)?;
    return Ok(());
}

#[test]
fn else_en_bedingte_wahrscheinlichkeit() -> Result<()> {
    // MathML as in English textbooks (bedingte-wahrscheinlichkeit)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>P</mi><mo>(</mo><mi>A</mi><mo>∣</mo><mi>B</mi><mo>)</mo></math>"##;
    test_braille(CODE, expr, r##"P(A|B)"##)?;
    return Ok(());
}

#[test]
fn else_en_menge_mid() -> Result<()> {
    // MathML as in English textbooks (menge-mid)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>{</mo><mi>x</mi><mo>∣</mo><mi>x</mi><mo>&gt;</mo><mn>0</mn><mo>}</mo></math>"##;
    test_braille(CODE, expr, r##"set(x::x > 0)"##)?;
    return Ok(());
}

#[test]
fn else_en_menge_doppelpunkt() -> Result<()> {
    // MathML as in English textbooks (menge-doppelpunkt)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>{</mo><mi>x</mi><mo>:</mo><mi>x</mi><mo>&gt;</mo><mn>0</mn><mo>}</mo></math>"##;
    test_braille(CODE, expr, r##"set(x::x > 0)"##)?;
    return Ok(());
}

#[test]
fn else_en_winkelklammer() -> Result<()> {
    // MathML as in English textbooks (winkelklammer)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>⟨</mo><mi mathvariant="bold">u</mi><mo>,</mo><mi mathvariant="bold">v</mi><mo>⟩</mo></math>"##;
    test_braille(CODE, expr, r##"<<vec(u);vec(v)>>"##)?;
    return Ok(());
}

#[test]
fn else_en_stern_faltung() -> Result<()> {
    // MathML as in English textbooks (stern-faltung)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>(</mo><mi>f</mi><mo>∗</mo><mi>g</mi><mo>)</mo><mo>(</mo><mi>t</mi><mo>)</mo></math>"##;
    test_braille(CODE, expr, r##"(f ** g)(t)"##)?;
    return Ok(());
}

#[test]
fn else_en_stern_konjugiert() -> Result<()> {
    // MathML as in English textbooks (stern-konjugiert)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><msup><mi>z</mi><mo>∗</mo></msup></math>"##;
    test_braille(CODE, expr, r##"z^*"##)?;
    return Ok(());
}

#[test]
fn else_en_partiell() -> Result<()> {
    // MathML as in English textbooks (partiell)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mrow><mo>∂</mo><mi>f</mi></mrow><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac></math>"##;
    test_braille(CODE, expr, r##"(del f)/(del x)"##)?;
    return Ok(());
}

#[test]
fn else_en_nabla_grad() -> Result<()> {
    // MathML as in English textbooks (nabla-grad)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>∇</mo><mi>f</mi></math>"##;
    test_braille(CODE, expr, r##"grad(f)"##)?;
    return Ok(());
}

#[test]
fn else_en_nabla_div() -> Result<()> {
    // MathML as in English textbooks (nabla-div)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>∇</mo><mo>⋅</mo><mi mathvariant="bold">F</mi></math>"##;
    test_braille(CODE, expr, r##"div(F)"##)?;
    return Ok(());
}

#[test]
fn else_en_nabla_rot() -> Result<()> {
    // MathML as in English textbooks (nabla-rot)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>∇</mo><mo>×</mo><mi mathvariant="bold">F</mi></math>"##;
    test_braille(CODE, expr, r##"rot(F)"##)?;
    return Ok(());
}

#[test]
fn else_en_nabla_laplace() -> Result<()> {
    // MathML as in English textbooks (nabla-laplace)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><msup><mo>∇</mo><mn>2</mn></msup><mi>f</mi></math>"##;
    test_braille(CODE, expr, r##"nabla^2 f"##)?;
    return Ok(());
}

#[test]
fn else_en_doppelintegral() -> Result<()> {
    // MathML as in English textbooks (doppelintegral)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><msub><mo>∬</mo><mi>D</mi></msub><mi>f</mi><mo>(</mo><mi>x</mi><mo>,</mo><mi>y</mi><mo>)</mo><mi>d</mi><mi>A</mi></math>"##;
    test_braille(CODE, expr, r##"iint_D f(x;y) dA"##)?;
    return Ok(());
}

#[test]
fn else_en_dreifachintegral() -> Result<()> {
    // MathML as in English textbooks (dreifachintegral)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>∭</mo><mi>f</mi><mi>d</mi><mi>V</mi></math>"##;
    test_braille(CODE, expr, r##"iiint f dV"##)?;
    return Ok(());
}

#[test]
fn else_en_kurvenintegral() -> Result<()> {
    // MathML as in English textbooks (kurvenintegral)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><msub><mo>∮</mo><mi>C</mi></msub><mi>f</mi><mi>d</mi><mi>s</mi></math>"##;
    test_braille(CODE, expr, r##"oint_C f ds"##)?;
    return Ok(());
}

#[test]
fn else_en_lambda_eigenwert() -> Result<()> {
    // MathML as in English textbooks (lambda-eigenwert)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>A</mi><mi mathvariant="bold">x</mi><mo>=</mo><mi>λ</mi><mi mathvariant="bold">x</mi></math>"##;
    test_braille(CODE, expr, r##"A vec(x) = ~l vec(x)"##)?;
    return Ok(());
}

#[test]
fn else_en_bruch_vor_klammer() -> Result<()> {
    // MathML as in English textbooks (bruch-vor-klammer)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mn>1</mn><mn>2</mn></mfrac><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo></math>"##;
    test_braille(CODE, expr, r##"1/2*(x+1)"##)?;
    return Ok(());
}

#[test]
fn else_en_bruch_vor_pi() -> Result<()> {
    // MathML as in English textbooks (bruch-vor-pi)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>V</mi><mo>=</mo><mfrac><mn>4</mn><mn>3</mn></mfrac><mi>π</mi><msup><mi>r</mi><mn>3</mn></msup></math>"##;
    test_braille(CODE, expr, r##"V = 4/3*pi r^3"##)?;
    return Ok(());
}

#[test]
fn else_en_grenzwert_einseitig() -> Result<()> {
    // MathML as in English textbooks (grenzwert-einseitig)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><munder><mo movablelimits="true">lim</mo><mrow><mi>x</mi><mo>→</mo><msup><mrow><mfrac><mi>π</mi><mn>2</mn></mfrac></mrow><mo>−</mo></msup></mrow></munder><mi>tan</mi><mi>x</mi></math>"##;
    test_braille(CODE, expr, r##"lim_(x->(pi/2)^- ) tan(x)"##)?;
    return Ok(());
}

#[test]
fn else_en_funktion_log_index() -> Result<()> {
    // MathML as in English textbooks (funktion-log-index)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><msub><mi>log</mi><mn>2</mn></msub><mo>&#x2061;</mo><mi>x</mi></math>"##;
    test_braille(CODE, expr, r##"log_(2)(x)"##)?;
    return Ok(());
}

#[test]
fn else_en_funktion_arcsin() -> Result<()> {
    // MathML as in English textbooks (funktion-arcsin)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><msup><mi>sin</mi><mrow><mo>−</mo><mn>1</mn></mrow></msup><mo>&#x2061;</mo><mi>x</mi></math>"##;
    test_braille(CODE, expr, r##"arcsin(x)"##)?;
    return Ok(());
}

#[test]
fn else_en_funktion_produkt() -> Result<()> {
    // MathML as in English textbooks (funktion-produkt)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>sin</mi><mi>x</mi><mi>cos</mi><mi>x</mi></math>"##;
    test_braille(CODE, expr, r##"sin(x) cos(x)"##)?;
    return Ok(());
}

#[test]
fn else_en_variable_vor_funktion() -> Result<()> {
    // MathML as in English textbooks (variable-vor-funktion)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>x</mi><mi>sin</mi><mo>(</mo><mi>x</mi><mo>)</mo></math>"##;
    test_braille(CODE, expr, r##"x sin(x)"##)?;
    return Ok(());
}

#[test]
fn else_en_funktion_ln_quadrat() -> Result<()> {
    // MathML as in English textbooks (funktion-ln-quadrat)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><msup><mi>ln</mi><mn>2</mn></msup><mo>(</mo><mi>x</mi><mo>)</mo></math>"##;
    test_braille(CODE, expr, r##"ln(x)^2"##)?;
    return Ok(());
}

#[test]
fn else_en_wurzel_vor_klammer() -> Result<()> {
    // MathML as in English textbooks (wurzel-vor-klammer)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><msqrt><mn>2</mn></msqrt><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo></math>"##;
    test_braille(CODE, expr, r##"sqrt(2)*(x+1)"##)?;
    return Ok(());
}

#[test]
fn else_en_index_vor_klammer() -> Result<()> {
    // MathML as in English textbooks (index-vor-klammer)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><msub><mi>a</mi><mn>1</mn></msub><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo></math>"##;
    test_braille(CODE, expr, r##"a_1(x+1)"##)?;
    return Ok(());
}

#[test]
fn else_en_drei_klammern() -> Result<()> {
    // MathML as in English textbooks (drei-klammern)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>3</mn><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo><mo>(</mo><mi>x</mi><mo>−</mo><mn>2</mn><mo>)</mo></math>"##;
    test_braille(CODE, expr, r##"3(x+1)*(x-2)"##)?;
    return Ok(());
}

#[test]
fn else_en_intervall_offen() -> Result<()> {
    // MathML as in English textbooks (intervall-offen)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>x</mi><mo>∈</mo><mo>(</mo><mn>0</mn><mo>,</mo><mi>∞</mi><mo>)</mo></math>"##;
    test_braille(CODE, expr, r##"x in ]0; oo["##)?;
    return Ok(());
}

#[test]
fn else_en_intervall_rechts_offen() -> Result<()> {
    // MathML as in English textbooks (intervall-rechts-offen)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>[</mo><mn>0</mn><mo>,</mo><mn>1</mn><mo>)</mo></math>"##;
    test_braille(CODE, expr, r##"[0;1["##)?;
    return Ok(());
}

#[test]
fn else_en_intervall_halboffen() -> Result<()> {
    // MathML as in English textbooks (intervall-halboffen)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>x</mi><mo>∈</mo><mo>(</mo><mn>0</mn><mo>,</mo><mn>3</mn><mo>]</mo></math>"##;
    test_braille(CODE, expr, r##"x in ]0;3]"##)?;
    return Ok(());
}

#[test]
fn else_en_punkt_paar() -> Result<()> {
    // MathML as in English textbooks (punkt-paar)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>P</mi><mo>=</mo><mo>(</mo><mn>2</mn><mo>,</mo><mn>3</mn><mo>)</mo></math>"##;
    test_braille(CODE, expr, r##"P = (2|3)"##)?;
    return Ok(());
}

#[test]
fn else_en_funktion_zwei_argumente() -> Result<()> {
    // MathML as in English textbooks (funktion-zwei-argumente)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>f</mi><mo>(</mo><mi>x</mi><mo>,</mo><mi>y</mi><mo>)</mo><mo>=</mo><mi>x</mi><mi>y</mi></math>"##;
    test_braille(CODE, expr, r##"f(x;y) = xy"##)?;
    return Ok(());
}

#[test]
fn else_en_text_bedingung() -> Result<()> {
    // MathML as in English textbooks (text-bedingung)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>x</mi><mo>&gt;</mo><mn>0</mn><mtext> for all </mtext><mi>x</mi><mo>∈</mo><mi>A</mi></math>"##;
    test_braille(CODE, expr, r##"x > 0 "for all" x in A"##)?;
    return Ok(());
}

#[test]
fn else_en_fall_komma_if() -> Result<()> {
    // MathML as in English textbooks (fall-komma-if)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>=</mo><mrow><mo>{</mo><mtable><mtr><mtd><mi>x</mi><mo>,</mo></mtd><mtd><mtext>if </mtext><mi>x</mi><mo>≥</mo><mn>0</mn></mtd></mtr><mtr><mtd><mo>−</mo><mi>x</mi><mo>,</mo></mtd><mtd><mtext>otherwise</mtext></mtd></mtr></mtable></mrow></math>"##;
    test_braille(CODE, expr, r##"f(x) = cases((x::x>=0)(-x::"otherwise"))"##)?;
    return Ok(());
}

#[test]
fn else_en_negation_tilde_praefix() -> Result<()> {
    // MathML as in English textbooks (negation-tilde-praefix)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>∼</mo><mo>(</mo><mi>p</mi><mo>∧</mo><mi>q</mi><mo>)</mo></math>"##;
    test_braille(CODE, expr, r##"not(p and q)"##)?;
    return Ok(());
}

#[test]
fn else_en_mengendifferenz() -> Result<()> {
    // MathML as in English textbooks (mengendifferenz)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>A</mi><mo>∖</mo><mi>B</mi></math>"##;
    test_braille(CODE, expr, r##"A \ B"##)?;
    return Ok(());
}

#[test]
fn else_en_mittelpunkt() -> Result<()> {
    // MathML as in English textbooks (mittelpunkt)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>2</mn><mo>·</mo><mn>3</mn></math>"##;
    test_braille(CODE, expr, r##"2*3"##)?;
    return Ok(());
}

#[test]
fn else_en_geschwungen_groesser() -> Result<()> {
    // MathML as in English textbooks (geschwungen-groesser)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>x</mi><mo>⩾</mo><mn>0</mn></math>"##;
    test_braille(CODE, expr, r##"x >= 0"##)?;
    return Ok(());
}

#[test]
fn else_en_dachvektor() -> Result<()> {
    // MathML as in English textbooks (dachvektor)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mover><mi>ı</mi><mo>^</mo></mover><mo>+</mo><mover><mi>ȷ</mi><mo>^</mo></mover></math>"##;
    test_braille(CODE, expr, r##"hat(i)+hat(j)"##)?;
    return Ok(());
}

#[test]
fn else_en_tausender_dezimal() -> Result<()> {
    // MathML as in English textbooks (tausender-dezimal)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>1,234,567.89</mn></math>"##;
    test_braille(CODE, expr, r##"1234567.89"##)?;
    return Ok(());
}

#[test]
fn else_en_wort_gleich() -> Result<()> {
    // MathML as in English textbooks (wort-gleich)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mtext>Area</mtext><mo>=</mo><mn>12</mn></math>"##;
    test_braille(CODE, expr, r##""Area" = 12"##)?;
    return Ok(());
}

#[test]
fn else_en_eckig_gruppe_ende() -> Result<()> {
    // MathML as in English textbooks (eckig-gruppe-ende)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>3</mn><mo>[</mo><mn>2</mn><mo>+</mo><mi>x</mi><mo>]</mo></math>"##;
    test_braille(CODE, expr, r##"3(2+x)"##)?;
    return Ok(());
}

#[test]
fn else_en_zahlenformat_tausender() -> Result<()> {
    // MathML as in English textbooks (zahlenformat-tausender)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>A</mi><mo>=</mo><mn>12,500</mn></math>"##;
    test_braille(CODE, expr, r##"A = 12500"##)?;
    return Ok(());
}

#[test]
fn else_en_leerraum_backslash() -> Result<()> {
    // MathML as in English textbooks (leerraum-backslash)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>x</mi><mo>=</mo><mn>2</mn><mspace width="1em"/><mtext>and</mtext><mspace width="1em"/><mi>y</mi><mo>=</mo><mn>3</mn></math>"##;
    test_braille(CODE, expr, r##"x = 2 "and" y = 3"##)?;
    return Ok(());
}

#[test]
fn else_en_funktion_ohne_klammer() -> Result<()> {
    // MathML as in English textbooks (funktion-ohne-klammer)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>sin</mi><mo>&#x2061;</mo><mi>t</mi></math>"##;
    test_braille(CODE, expr, r##"sin(t)"##)?;
    return Ok(());
}

#[test]
fn else_en_funktion_potenz() -> Result<()> {
    // MathML as in English textbooks (funktion-potenz)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><msup><mi>sin</mi><mn>2</mn></msup><mo>&#x2061;</mo><mi>t</mi><mo>+</mo><msup><mi>cos</mi><mn>2</mn></msup><mo>&#x2061;</mo><mi>t</mi><mo>=</mo><mn>1</mn></math>"##;
    test_braille(CODE, expr, r##"sin(t)^2+cos(t)^2 = 1"##)?;
    return Ok(());
}

#[test]
fn else_en_betragsstriche() -> Result<()> {
    // MathML as in English textbooks (betragsstriche)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>|</mo><mi>x</mi><mo>-</mo><mn>1</mn><mo>|</mo><mo>&lt;</mo><mn>2</mn></math>"##;
    test_braille(CODE, expr, r##"abs(x-1) < 2"##)?;
    return Ok(());
}

#[test]
fn else_en_vorzeichen_plus() -> Result<()> {
    // MathML as in English textbooks (vorzeichen-plus)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>x</mi><mo>=</mo><mo>+</mo><mn>3</mn></math>"##;
    test_braille(CODE, expr, r##"x = 3"##)?;
    return Ok(());
}

#[test]
fn else_en_funktionsname_verklebt() -> Result<()> {
    // MathML as in English textbooks (funktionsname-verklebt)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>b</mi><mi>ln</mi><mo>&#x2061;</mo><mi>x</mi></math>"##;
    test_braille(CODE, expr, r##"b ln(x)"##)?;
    return Ok(());
}

#[test]
fn else_en_einseitiger_grenzwert() -> Result<()> {
    // MathML as in English textbooks (einseitiger-grenzwert)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>t</mi><mo>→</mo><msup><mrow><mfrac><mi>π</mi><mn>2</mn></mfrac></mrow><mo>-</mo></msup></math>"##;
    test_braille(CODE, expr, r##"t -> (pi/2)^-"##)?;
    return Ok(());
}

#[test]
fn else_en_leerraum_am_ende() -> Result<()> {
    // MathML as in English textbooks (leerraum-am-ende)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>x</mi><mo>=</mo><mn>2</mn><mspace width="1em"/></math>"##;
    test_braille(CODE, expr, r##"x = 2"##)?;
    return Ok(());
}

#[test]
fn else_en_integral_funktion() -> Result<()> {
    // MathML as in English textbooks (integral-funktion)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>∫</mo><mi>x</mi><mi>sin</mi><mi>x</mi><mi>d</mi><mi>x</mi></math>"##;
    test_braille(CODE, expr, r##"int x sin(x) dx"##)?;
    return Ok(());
}

#[test]
fn else_en_index_funktion() -> Result<()> {
    // MathML as in English textbooks (index-funktion)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><msub><mi>f</mi><mi>x</mi></msub><mo>(</mo><mi>x</mi><mo>,</mo><mi>y</mi><mo>)</mo></math>"##;
    test_braille(CODE, expr, r##"f_x(x;y)"##)?;
    return Ok(());
}

// Decisions of 09.12.2026 (2): a bold uppercase letter is the plain letter, script letters are cc(L),
// a system of equations is cases((...)(...)) without "::", a bold function stays vec(r)(t).

#[test]
fn else_en_fett_matrix_gross() -> Result<()> {
    // MathML as in English textbooks (fett-matrix-gross): a bold uppercase letter is a matrix, written plain
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi mathvariant="bold">A</mi><mi mathvariant="bold">x</mi><mo>=</mo><mi mathvariant="bold">b</mi></math>"##;
    test_braille(CODE, expr, r##"A vec(x) = vec(b)"##)?;
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><msup><mi mathvariant="bold-italic">M</mi><mi>T</mi></msup><mo>=</mo><mi mathvariant="bold-italic">M</mi></math>"##;
    test_braille(CODE, expr, r##"M^T = M"##)?;
    return Ok(());
}

#[test]
fn else_en_fett_gross_akzent() -> Result<()> {
    // MathML as in English textbooks (fett-gross-akzent): unit normal N with a hat
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mover><mi mathvariant="bold">N</mi><mo>^</mo></mover><mo>(</mo><mi>t</mi><mo>)</mo></math>"##;
    test_braille(CODE, expr, r##"hat(N)(t)"##)?;
    return Ok(());
}

#[test]
fn else_en_fett_zahlenmenge() -> Result<()> {
    // MathML as in English textbooks (fett-zahlenmenge): only after an element or subset sign a number set
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>λ</mi><mo>∈</mo><mi mathvariant="bold">R</mi></math>"##;
    test_braille(CODE, expr, r##"~l in RR"##)?;
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>x</mi><mo>∈</mo><msup><mi mathvariant="bold">R</mi><mi>n</mi></msup></math>"##;
    test_braille(CODE, expr, r##"x in RR^n"##)?;
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>A</mi><mo>⊆</mo><mi mathvariant="bold">N</mi></math>"##;
    test_braille(CODE, expr, r##"A sube NN"##)?;
    return Ok(());
}

#[test]
fn else_en_fett_gross_kein_zahlenbereich() -> Result<()> {
    // MathML as in English textbooks (fett-gross-kein-zahlenbereich): points P, Q and a curve R(t) are plain letters
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi mathvariant="bold">P</mi><mo>+</mo><mi mathvariant="bold">Q</mi><mo>=</mo><mi mathvariant="bold">Q</mi><mo>+</mo><mi mathvariant="bold">P</mi></math>"##;
    test_braille(CODE, expr, r##"P+Q = Q+P"##)?;
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi mathvariant="bold">R</mi><mo>(</mo><mi>t</mi><mo>)</mo><mo>=</mo><mi mathvariant="bold">r</mi><mo>(</mo><mi>u</mi><mo>(</mo><mi>t</mi><mo>)</mo><mo>)</mo></math>"##;
    test_braille(CODE, expr, r##"R(t) = vec(r)(u(t))"##)?;
    return Ok(());
}

#[test]
fn else_en_fett_ziffer() -> Result<()> {
    // MathML as in English textbooks (fett-ziffer): a bold digit 1-9 is emphasis, the bold zero is the zero vector
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn mathvariant="bold">2</mn><mi>x</mi><mo>+</mo><mn mathvariant="bold">12</mn><mo>≠</mo><mn mathvariant="bold">0</mn></math>"##;
    test_braille(CODE, expr, r##"2x+12 != vec(0)"##)?;
    return Ok(());
}

#[test]
fn else_en_fett_funktion() -> Result<()> {
    // MathML as in English textbooks (fett-funktion): a vector-valued function stays vec(r)(t)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi mathvariant="bold">r</mi><mo>(</mo><mi>t</mi><mo>)</mo><mo>=</mo><mo>(</mo><mi>cos</mi><mi>t</mi><mo>,</mo><mi>sin</mi><mi>t</mi><mo>)</mo></math>"##;
    test_braille(CODE, expr, r##"vec(r)(t) = (cos(t)|sin(t))"##)?;
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><msup><mi mathvariant="bold">r</mi><mo>′</mo></msup><mo>(</mo><mi>t</mi><mo>)</mo></math>"##;
    test_braille(CODE, expr, r##"vec(r)'(t)"##)?;
    return Ok(());
}

#[test]
fn else_en_schreibschrift() -> Result<()> {
    // MathML as in English textbooks (schreibschrift): mathvariant="script" and the letterlike script letters are cc(L)
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi mathvariant="script">L</mi><mo>{</mo><mi>f</mi><mo>}</mo><mo>=</mo><mi>F</mi></math>"##;
    test_braille(CODE, expr, r##"cc(L) set(f) = F"##)?;
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>a</mi><mo>⁢</mo><mi mathvariant="script">B</mi></math>"##;
    test_braille(CODE, expr, r##"a cc(B)"##)?;
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>x</mi><mo>=</mo><mn>2</mn><mi>𝒜</mi></math>"##;
    test_braille(CODE, expr, r##"x = 2 cc(A)"##)?;
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi mathvariant="bold-script">F</mi><mo>,</mo><mi mathvariant="script">g</mi></math>"##;
    test_braille(CODE, expr, r##"cc(F), cc(g)"##)?;
    return Ok(());
}

#[test]
fn else_en_gleichungssystem() -> Result<()> {
    // MathML as in English textbooks (gleichungssystem): one cell per row
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mo>{</mo><mtable><mtr><mtd><mi>x</mi><mo>+</mo><mi>y</mi><mo>=</mo><mn>2</mn></mtd></mtr><mtr><mtd><mi>x</mi><mo>−</mo><mi>y</mi><mo>=</mo><mn>0</mn></mtd></mtr></mtable></mrow></math>"##;
    test_braille(CODE, expr, r##"cases((x+y=2)(x-y=0))"##)?;
    return Ok(());
}

#[test]
fn else_en_gleichungssystem_ausgerichtet() -> Result<()> {
    // MathML as in English textbooks (gleichungssystem-ausgerichtet): columns aligned at the relation are joined
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mo>{</mo><mtable><mtr><mtd><mi>x</mi><mo>+</mo><mi>y</mi></mtd><mtd><mo>=</mo><mn>2</mn></mtd></mtr><mtr><mtd><mi>x</mi><mo>−</mo><mi>y</mi></mtd><mtd><mo>=</mo><mn>0</mn></mtd></mtr></mtable></mrow></math>"##;
    test_braille(CODE, expr, r##"cases((x+y=2)(x-y=0))"##)?;
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mo>{</mo><mtable><mtr><mtd><mn>2</mn><mi>x</mi><mo>+</mo><mi>y</mi></mtd><mtd><mo>≥</mo></mtd><mtd><mn>4</mn></mtd></mtr><mtr><mtd><mi>y</mi></mtd><mtd><mo>&lt;</mo></mtd><mtd><mn>3</mn></mtd></mtr></mtable></mrow></math>"##;
    test_braille(CODE, expr, r##"cases((2x+y>=4)(y<3))"##)?;
    return Ok(());
}

#[test]
fn else_en_fall_leere_spalte() -> Result<()> {
    // MathML as in English textbooks (fall-leere-spalte): an empty spacer column between value and condition is left out
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>=</mo><mrow><mo>{</mo><mtable><mtr><mtd><msup><mi>x</mi><mn>2</mn></msup></mtd><mtd></mtd><mtd><mi>x</mi><mo>≤</mo><mn>1</mn></mtd></mtr><mtr><mtd><mn>3</mn></mtd><mtd><mspace width="1em"/></mtd><mtd><mi>x</mi><mo>&gt;</mo><mn>1</mn></mtd></mtr></mtable></mrow></math>"##;
    test_braille(CODE, expr, r##"f(x) = cases((x^2::x<=1)(3::x>1))"##)?;
    // a column with only the word "if"
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>C</mi><mo>(</mo><mi>n</mi><mo>)</mo><mo>=</mo><mrow><mo>{</mo><mtable><mtr><mtd><mn>5</mn><mi>n</mi></mtd><mtd><mtext>if</mtext></mtd><mtd><mn>0</mn><mo>&lt;</mo><mi>n</mi><mo>&lt;</mo><mn>10</mn></mtd></mtr><mtr><mtd><mn>50</mn></mtd><mtd><mtext>if</mtext></mtd><mtd><mi>n</mi><mo>≥</mo><mn>10</mn></mtd></mtr></mtable></mrow></math>"##;
    test_braille(CODE, expr, r##"C(n) = cases((5n::0<n<10)(50::n>=10))"##)?;
    return Ok(());
}

#[test]
fn else_en_doppelpfeil_aequivalenz() -> Result<()> {
    // MathML as in English textbooks (doppelpfeil-aequivalenz): the biconditional ↔ (and ⟷) is <=>, not ASCIIMath harr
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>p</mi><mo>↔</mo><mo>¬</mo><mi>q</mi></math>"##;
    test_braille(CODE, expr, r##"p <=> not q"##)?;
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>p</mi><mo>⟷</mo><mi>q</mi></math>"##;
    test_braille(CODE, expr, r##"p <=> q"##)?;
    return Ok(());
}

#[test]
fn else_en_ell_variable() -> Result<()> {
    // MathML as in English textbooks (ell-variable): the script l (U+2113) is an ordinary variable, the plain l
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>ℓ</mi><mo>=</mo><mn>2</mn><mi>𝒜</mi></math>"##;
    test_braille(CODE, expr, r##"l = 2 cc(A)"##)?;
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>A</mi><mo>=</mo><mi>ℓ</mi><mo>⁢</mo><mi>w</mi><mo>,</mo><msub><mi>a</mi><mi>ℓ</mi></msub></math>"##;
    test_braille(CODE, expr, r##"A = lw, a_l"##)?;
    return Ok(());
}

#[test]
fn else_en_empty_set_braces() -> Result<()> {
    // MathML as in English textbooks (empty-set-braces): an empty pair of braces {} is the empty set O/, as ∅
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mrow><mi>B</mi><mo>=</mo><mrow><mo fence="false">{</mo><mo fence="false">}</mo></mrow></mrow><mo>.</mo></mrow></math>"##;
    test_braille(CODE, expr, r##"B = O/."##)?;
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>A</mi><mo>=</mo><mrow><mo>{</mo><mrow/><mo>}</mo></mrow></math>"##;
    test_braille(CODE, expr, r##"A = O/"##)?;
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mo>{</mo><mi>∅</mi><mo>}</mo></mrow><mo>=</mo><mrow><mo>{</mo><mrow><mo>{</mo><mo>}</mo></mrow><mo>}</mo></mrow></math>"##;
    test_braille(CODE, expr, r##"set(O/) = set(O/)"##)?;
    return Ok(());
}

#[test]
fn else_en_hyphen() -> Result<()> {
    // MathML as in English textbooks (hyphen): a hyphen in an mtext is the minus sign of ELSE
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>x</mi><mtext>-</mtext><mi>y</mi></mrow></math>"##;
    test_braille(CODE, expr, r##"x-y"##)?;
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><msup><mn>40</mn><mo>∘</mo></msup><mtext>-</mtext><msup><mn>50</mn><mo>∘</mo></msup><mtext>-</mtext><msup><mn>90</mn><mo>∘</mo></msup></mrow></math>"##;
    test_braille(CODE, expr, r##"40°-50°-90°"##)?;
    return Ok(());
}

#[test]
fn else_en_degree_units() -> Result<()> {
    // MathML as in English textbooks (degree-units): °C and °F, also where MathCAT makes them one character
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>25°F</mn></math>"##;
    test_braille(CODE, expr, r##"25°F"##)?;
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mn>21</mn><mtext>°C</mtext></mrow></math>"##;
    test_braille(CODE, expr, r##"21°C"##)?;
    return Ok(());
}

#[test]
fn else_en_degree_final_punctuation() -> Result<()> {
    // MathML as in English textbooks (degree-final-punctuation): the punctuation after the degree sign in one mn is not text
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>B</mi><mo>=</mo><mn>35°.</mn></mrow></math>"##;
    test_braille(CODE, expr, r##"B = 35°."##)?;
    return Ok(());
}

#[test]
fn else_en_tilde_not_in_row() -> Result<()> {
    // MathML as in English textbooks (tilde-not-in-row): a tilde in front of a group is the negation, also in a longer row
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mtext>~</mtext><mo stretchy="false">(</mo><mi>p</mi><mo>∧</mo><mi>q</mi><mo stretchy="false">)</mo><mo>≡</mo><mi>r</mi></mrow></math>"##;
    test_braille(CODE, expr, r##"not(p and q) -= r"##)?;
    // in a list of symbols it stays the symbol
    let expr = r##"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mo>∼</mo><mo>,</mo><mo>∨</mo></mrow></math>"##;
    test_braille(CODE, expr, r##"sim , or"##)?;
    return Ok(());
}
