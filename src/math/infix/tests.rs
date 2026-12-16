//! The tests of the infix layer: the precedence table, the error spans, the round trips of every
//! operator family, the opaque marker, and the property test over every `<math>` of
//! `test-inputs/`.
//!
//! The property test is the acceptance test of the module (workbench spec section 6.1): for
//! every `<math>` element of every fixture it classifies the formula as (a) a lossless round
//! trip — `parse(print(m))` is structurally equal to `m` under the normalisation of the module
//! page — or (b) flagged not-losslessly-editable, with the opaque marker asserted where the
//! printer emitted one. There are no silent skips: every covered formula lands in one of the two
//! categories, and the counts are printed.

use super::*;
use crate::constants::namespaces::NS_MATHML;
use crate::math::{Cn, CnType, Csymbol, Math, MathConstant, MathNode, MathOperator, MathSymbol};
use crate::xml::{Document, OptionalXmlProperty, SbmlObject, XmlProperty, XmlWrapper};
use crate::Sbml;
use std::collections::BTreeMap;
use std::path::Path;

/// A document to build detached nodes in.
fn document() -> Document {
    Document::parse_string("<?xml version=\"1.0\"?><probe/>").expect("A well-formed document.")
}

/// Parses `text`, failing the test with the errors when it is not a formula.
fn formula(text: &str) -> MathNode {
    parse(&document(), text)
        .unwrap_or_else(|errors| panic!("`{text}` should parse: {}", render_errors(&errors)))
}

/// The errors as one line, for a failure message.
fn render_errors(errors: &[InfixError]) -> String {
    errors
        .iter()
        .map(|it| it.to_string())
        .collect::<Vec<_>>()
        .join("; ")
}

/// Parses, prints and parses again, and answers the three trees: the first parse, the text, and
/// the second parse. The text must be lossless, and the two parses must be equal.
fn round_trip(text: &str) -> (MathNode, String, MathNode) {
    let first = formula(text);
    let printed = print(&first);
    assert!(
        printed.is_losslessly_editable(),
        "`{text}` printed as `{}` should be lossless",
        printed.text()
    );
    let second = formula(printed.text());
    assert!(
        equivalent(&first, &second),
        "`{text}` printed as `{}` does not parse back to an equal tree",
        printed.text()
    );
    let again = print(&second);
    assert_eq!(
        again.text(),
        printed.text(),
        "printing `{text}` is not idempotent"
    );
    (first, printed.text().to_string(), second)
}

// ------------------------------------------------------------------------------------------------
// The structural comparison: `parse(print(m))` equals `m` under the normalisation of the module
// page (whitespace around texts, the `type` attribute of a one-token number, the name text and
// `encoding` of a `csymbol`, namespace declarations).
// ------------------------------------------------------------------------------------------------

/// `true` when the two trees denote the same formula under the normalisation above.
fn equivalent(a: &MathNode, b: &MathNode) -> bool {
    if a.kind() != b.kind() {
        return false;
    }
    match (a, b) {
        (MathNode::Ci(x), MathNode::Ci(y)) => {
            normalize(&x.symbol()) == normalize(&y.symbol())
                && attribute(x.xml_element(), "definitionURL")
                    == attribute(y.xml_element(), "definitionURL")
                && normalize(&option_to_string(&x.units()))
                    == normalize(&option_to_string(&y.units()))
        }
        (MathNode::Cn(x), MathNode::Cn(y)) => cn_equivalent(x, y),
        (MathNode::Csymbol(x), MathNode::Csymbol(y)) => {
            // The four SBML symbols are identified by their `definitionURL`; the name text and
            // the `encoding` attribute are normalised away (the module page says so).
            definition_url(x) == definition_url(y)
        }
        (
            MathNode::Operator { operator, .. },
            MathNode::Operator {
                operator: other, ..
            },
        ) => operator == other,
        (
            MathNode::Constant { constant, .. },
            MathNode::Constant {
                constant: other, ..
            },
        ) => constant == other,
        _ => {
            // Every structural kind compares by its child elements, in order: the content model
            // fixes what the children are, and the pairwise comparison descends. An annotation
            // element (arbitrary markup) compares by its encoding and its child count, which is
            // as far as the normalisation goes; those constructs never reach this function in
            // the lossless category (the printer flags them).
            let x = a.raw_children();
            let y = b.raw_children();
            if x.len() != y.len() {
                return false;
            }
            x.iter().zip(&y).all(|(x, y)| {
                match (
                    MathNode::try_from_element(x.clone()),
                    MathNode::try_from_element(y.clone()),
                ) {
                    (Some(x), Some(y)) => equivalent(&x, &y),
                    (None, None) => annotation_equivalent(x, y),
                    _ => false,
                }
            })
        }
    }
}

/// An untyped child pair (an annotation, or anything outside the subset) compares by its tag,
/// its attributes and its child count — the normalisation has nothing finer to offer, and the
/// lossless category never contains one.
fn annotation_equivalent(x: &crate::xml::XmlElement, y: &crate::xml::XmlElement) -> bool {
    x.tag_name() == y.tag_name()
        && x.attributes()
            .iter()
            .map(|(name, value)| (name.to_string(), value.as_str().to_string()))
            .collect::<Vec<_>>()
            == y.attributes()
                .iter()
                .map(|(name, value)| (name.to_string(), value.as_str().to_string()))
                .collect::<Vec<_>>()
        && x.child_elements().len() == y.child_elements().len()
}

/// The payload tokens of a `cn`, split at its `sep` elements.
fn cn_tokens(cn: &Cn) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    for child in cn.xml_element().element().node().children() {
        if let Some(text) = child.text() {
            current.push_str(text.as_str());
        } else if child
            .as_element()
            .is_some_and(|it| it.has_name("sep", Some(NS_MATHML.1)))
        {
            tokens.push(std::mem::take(&mut current));
        }
    }
    tokens.push(current);
    tokens
}

/// Two `cn` elements are equal when their payload tokens are (whitespace normalised), their
/// units are, and — for a two-token number — their `type` attributes agree (a one-token number
/// carries no type in the text, so its `type` is normalised away).
fn cn_equivalent(x: &Cn, y: &Cn) -> bool {
    let tx = cn_tokens(x);
    let ty = cn_tokens(y);
    if tx.len() != ty.len() {
        return false;
    }
    if tx.len() == 2 {
        let type_of = |cn: &Cn| {
            cn.type_()
                .get_checked()
                .ok()
                .flatten()
                .map(|it| it.name().to_string())
                .unwrap_or_else(|| CnType::Real.name().to_string())
        };
        if type_of(x) != type_of(y) {
            return false;
        }
    }
    tx.iter()
        .zip(&ty)
        .all(|(x, y)| normalize(x) == normalize(y))
        && normalize(&cn_units(x)) == normalize(&cn_units(y))
        && x.xml_element().child_elements().len() == y.xml_element().child_elements().len()
}

/// The units value of a `cn`, whatever spelling the document uses (the rules read by local
/// name).
fn cn_units(cn: &Cn) -> String {
    cn.xml_element().get_attribute("units").unwrap_or_default()
}

/// The `definitionURL` of a `csymbol`.
fn definition_url(symbol: &Csymbol) -> Option<String> {
    symbol.definition_url().get_checked().ok().flatten()
}

/// An attribute by local name, as a plain string.
fn attribute(element: &crate::xml::XmlElement, name: &str) -> Option<String> {
    element.get_attribute(name)
}

fn option_to_string(value: &Option<String>) -> String {
    value.clone().unwrap_or_default()
}

/// The built-in operator of an `apply`, when its operator is one.
fn operator_of(apply: &crate::math::Apply) -> Option<MathOperator> {
    match apply.operator()? {
        MathNode::Operator { operator, .. } => Some(operator),
        _ => None,
    }
}

/// Whitespace normalisation: surrounding whitespace removed, runs inside collapsed.
fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

// ------------------------------------------------------------------------------------------------
// The precedence and associativity table.
// ------------------------------------------------------------------------------------------------

/// The hand-written table: the text, and the text the printer must produce for it. The pairs pin
/// the parenthesisation of every level of the ladder, in both directions (a printed string
/// re-parses to an equal tree, checked by [`round_trip`]).
#[test]
fn the_precedence_table() {
    let table = [
        // `&&` and `||` share the loosest level, left-associative, one operator per chain.
        ("a || b || c", "a || b || c"),
        ("a && b && c", "a && b && c"),
        ("a && b || c", "(a && b) || c"),
        ("(a && b) || c", "(a && b) || c"),
        ("a && (b || c)", "a && (b || c)"),
        ("a || (b && c)", "a || (b && c)"),
        ("a || (b || c)", "a || (b || c)"),
        // The call forms of the other logical operators.
        ("xor(a, b)", "xor(a, b)"),
        ("xor(a, b, c)", "xor(a, b, c)"),
        ("implies(a, b)", "implies(a, b)"),
        ("implies(a, implies(b, c))", "implies(a, implies(b, c))"),
        ("and(a)", "and(a)"),
        ("or(a)", "or(a)"),
        ("and(a, b)", "a && b"),
        ("not(a < b)", "not(a < b)"),
        ("!a", "not(a)"),
        ("!(a && b)", "not(a && b)"),
        // Relations bind tighter than the logical operators and do not chain.
        ("a < b && c < d", "a < b && c < d"),
        ("(a < b) && c", "a < b && c"),
        ("a == b", "a == b"),
        ("a != b", "a != b"),
        ("a <= b + 1", "a <= b + 1"),
        ("(a < b) == true", "(a < b) == true"),
        ("a == (b != c)", "a == (b != c)"),
        ("(a && b) == c", "(a && b) == c"),
        // Arithmetic.
        ("a + b + c", "a + b + c"),
        ("(a + b) + c", "(a + b) + c"),
        ("a + (b + c)", "a + (b + c)"),
        ("a - b - c", "a - b - c"),
        ("a - (b - c)", "a - (b - c)"),
        ("a + b - c", "a + b - c"),
        ("(a + b) - c", "a + b - c"),
        ("a * b * c", "a * b * c"),
        ("(a * b) * c", "(a * b) * c"),
        ("a * (b * c)", "a * (b * c)"),
        ("a / b / c", "a / b / c"),
        ("a * b / c", "a * b / c"),
        ("a * (b / c)", "a * (b / c)"),
        ("a + b * c", "a + b * c"),
        ("(a + b) * c", "(a + b) * c"),
        // Unary minus binds tighter than `*` and looser than `^`; next to a power the text
        // always says the grouping.
        ("-a * b", "-a * b"),
        ("a * -b", "a * -b"),
        ("-a ^ 2", "-(a ^ 2)"),
        ("-(a ^ 2)", "-(a ^ 2)"),
        ("(-a) ^ 2", "(-a) ^ 2"),
        ("- -a", "-(-a)"),
        ("-(-a)", "-(-a)"),
        // A power never nests unparenthesised, in either operand.
        ("(a ^ b) ^ c", "(a ^ b) ^ c"),
        ("a ^ (b ^ c)", "a ^ (b ^ c)"),
        ("a ^ -b", "a ^ (-b)"),
        ("a ^ (b + c)", "a ^ (b + c)"),
        // Negative literals: a `-` before a number is its sign, except before a `^`.
        ("-7", "-7"),
        ("-1.5", "-1.5"),
        ("-.5", "-.5"),
        ("-1.5e-3", "-1.5e-3"),
        ("-3 mole", "-3 mole"),
        ("-2 ^ 2", "-(2 ^ 2)"),
        ("(-2) ^ 2", "(-2) ^ 2"),
        ("2 ^ -3", "2 ^ (-3)"),
        ("a - -2", "a - -2"),
        ("a * -2", "a * -2"),
        ("-(2)", "-(2)"),
        ("-(-2)", "-(-2)"),
        // Call forms are atoms.
        ("sin(a + b)", "sin(a + b)"),
        ("exp(-k * t)", "exp(-k * t)"),
        ("factorial(n)", "factorial(n)"),
        ("factorial(a + b)", "factorial(a + b)"),
        ("log(10, x)", "log(10, x)"),
        ("log10(x)", "log10(x)"),
        ("log(x)", "log10(x)"),
        ("root(3, x)", "root(3, x)"),
        ("sqrt(x)", "sqrt(x)"),
        ("root(x)", "sqrt(x)"),
        ("min(a, b, c)", "min(a, b, c)"),
        ("max(a)", "max(a)"),
        ("quotient(a, b)", "quotient(a, b)"),
        ("rem(a, b)", "rem(a, b)"),
        ("f(x, y)", "f(x, y)"),
        ("f()", "f()"),
        // Atoms.
        ("pi", "pi"),
        ("exponentiale", "exponentiale"),
        ("INF", "INF"),
        ("NaN", "NaN"),
        ("true", "true"),
        ("false", "false"),
        ("time", "time"),
        ("avogadro", "avogadro"),
        ("rateOf(S)", "rateOf(S)"),
        ("delay(x, 2)", "delay(x, 2)"),
        // Numbers, in the spelling of their type.
        ("42", "42"),
        ("1.5", "1.5"),
        (".5", ".5"),
        ("1.5e-3", "1.5e-3"),
        ("2e+10", "2e+10"),
        ("rational(2, 3)", "rational(2, 3)"),
        ("rational(-2, 3)", "rational(-2, 3)"),
        ("3 mole", "3 mole"),
        // The structural forms: value-first pairs, the default as the odd last argument.
        ("piecewise(2, S > 1)", "piecewise(2, S > 1)"),
        ("piecewise(2, S > 1, 0)", "piecewise(2, S > 1, 0)"),
        ("piecewise(1, a, 2, b, 3)", "piecewise(1, a, 2, b, 3)"),
        ("piecewise(0)", "piecewise(0)"),
        ("lambda(x, k * x)", "lambda(x, k * x)"),
        ("lambda(x, y, x + y)", "lambda(x, y, x + y)"),
        ("lambda(x)", "lambda(x)"),
        // `otherwise` is an identifier like any other.
        ("otherwise + 1", "otherwise + 1"),
        // A whole formula at the loosest level.
        ("k1 * S1 + k2 * I1 - V", "k1 * S1 + k2 * I1 - V"),
    ];
    for (input, expected) in table {
        let node = formula(input);
        let printed = print(&node);
        assert_eq!(
            printed.text(),
            expected,
            "`{input}` should print as `{expected}`"
        );
        assert!(
            printed.is_losslessly_editable(),
            "`{input}` should be lossless"
        );
        round_trip(input);
    }
}

/// The associativity the table claims, checked on the trees (not only on the strings): the
/// right-associative forms nest to the right, the flat chains stay flat.
#[test]
fn associativity_on_the_trees() {
    // `a && b || c` is `or(and(a, b), c)`: one level, left-associative.
    let node = formula("a && b || c");
    let MathNode::Apply(apply) = node else {
        panic!("an apply")
    };
    assert_eq!(operator_of(&apply), Some(MathOperator::Or));
    let arguments = apply.arguments();
    assert_eq!(arguments.len(), 2);
    assert!(matches!(arguments[0], MathNode::Apply(_)));

    // `a + b + c` is a flat `plus` of three operands.
    let node = formula("a + b + c");
    let MathNode::Apply(apply) = node else {
        panic!("an apply")
    };
    assert_eq!(apply.argument_count(), 3);

    // `(a + b) + c` nests.
    let node = formula("(a + b) + c");
    let MathNode::Apply(apply) = node else {
        panic!("an apply")
    };
    assert_eq!(apply.argument_count(), 2);

    // `-2` is the literal; `-2 ^ 2` is `minus(power(2, 2))`; `-(2)` is `minus(2)`.
    assert!(matches!(formula("-2"), MathNode::Cn(_)));
    let MathNode::Apply(apply) = formula("-2 ^ 2") else {
        panic!("an apply")
    };
    assert_eq!(operator_of(&apply), Some(MathOperator::Minus));
    assert!(matches!(apply.arguments()[0], MathNode::Apply(_)));
    let MathNode::Apply(apply) = formula("-(2)") else {
        panic!("an apply")
    };
    assert_eq!(operator_of(&apply), Some(MathOperator::Minus));
    assert!(matches!(apply.arguments()[0], MathNode::Cn(_)));

    // `-a ^ 2` is `minus(power(a, 2))`, `(-a) ^ 2` is `power(minus(a), 2)`.
    let node = formula("-a ^ 2");
    assert!(matches!(node, MathNode::Apply(_)));
    let MathNode::Apply(apply) = node else {
        unreachable!()
    };
    assert!(matches!(apply.arguments()[0], MathNode::Apply(_)));
}

// ------------------------------------------------------------------------------------------------
// The error spans.
// ------------------------------------------------------------------------------------------------

/// The error-span table: the input, and the (start, end, message fragment) the parser must
/// answer. The spans are byte offsets; the empty span at the end of the input points just past
/// the last character.
#[test]
fn the_error_spans() {
    let table: &[(&str, usize, usize, &str)] = &[
        ("", 0, 0, "expected an expression"),
        ("+", 0, 1, "unexpected +"),
        ("a +", 3, 3, "expected an expression"),
        ("(a + b", 6, 6, "`)`"),
        ("a)", 1, 2, "unexpected )"),
        ("a $ b", 2, 3, "does not know the character"),
        ("a = b", 2, 3, "write `==`"),
        ("a <> b", 2, 4, "write `!=`"),
        ("a & b", 2, 3, "write `&&`"),
        ("a | b", 2, 3, "write `||`"),
        ("a == == b", 5, 7, "unexpected =="),
        ("a < b < c", 6, 7, "do not chain"),
        ("a == b != c", 7, 9, "do not chain"),
        ("a ^ b ^ c", 6, 7, "does not chain"),
        ("n!", 1, 2, "unexpected !"),
        ("sin()", 5, 5, "takes 1 arguments"),
        ("min()", 5, 5, "at least one argument"),
        ("delay(x)", 8, 8, "takes 2 arguments"),
        ("rateOf(S, t)", 12, 12, "takes 1 arguments"),
        ("implies(a)", 10, 10, "takes 2 arguments"),
        ("rational(1.5, 2)", 16, 16, "integer literals"),
        ("piecewise()", 11, 11, "at least one argument"),
        ("2 x +", 5, 5, "expected an expression"),
    ];
    for (input, start, end, fragment) in table {
        let errors = parse(&document(), input).expect_err(&format!("`{input}` must not parse"));
        assert!(!errors.is_empty(), "`{input}` must report an error");
        let error = &errors[0];
        assert_eq!(
            (error.start(), error.end()),
            (*start, *end),
            "`{input}`: the span of {:?} is {}..{}, expected {}..{}",
            error.message(),
            error.start(),
            error.end(),
            start,
            end
        );
        assert!(
            error.message().contains(fragment),
            "`{input}`: {:?} should contain `{fragment}`",
            error.message()
        );
        assert!(
            error.end() <= input.len() && error.start() <= error.end(),
            "`{input}`: the span {}..{} must sit inside the input",
            error.start(),
            error.end()
        );
    }
}

/// A word after a number is its units unless the syntax reserves the word: `3 time` is an error
/// (`time` is the csymbol, not units, and nothing follows the number for it to bind to), while
/// `3 && 4` is a conjunction of two numbers.
#[test]
fn a_reserved_word_after_a_number_is_not_units() {
    assert!(parse(&document(), "3 time").is_err());
    let parsed = formula("3 && 4");
    assert!(matches!(parsed, MathNode::Apply(_)));
    // A plain word is units.
    let node = formula("3 mole");
    let MathNode::Cn(cn) = node else {
        panic!("a cn")
    };
    assert_eq!(cn_units(&cn), "mole");
}

// ------------------------------------------------------------------------------------------------
// The parser never panics: token soup, truncations and deep nesting all answer errors with spans.
// ------------------------------------------------------------------------------------------------

/// A deterministic pseudo-random token soup: the parser must answer errors with spans inside the
/// input, never panic.
#[test]
fn the_parser_never_panics_on_token_soup() {
    let alphabet: Vec<char> = "abx_019 +-*^!(),<>=&|eINFNaNtimepi \t".chars().collect();
    let mut state: u64 = 0x5DEECE66D;
    let mut next = move || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 33) as usize
    };
    for length in 0..=64 {
        let text: String = (0..length)
            .map(|_| alphabet[next() % alphabet.len()])
            .collect();
        if let Err(errors) = parse(&document(), &text) {
            for error in &errors {
                assert!(
                    error.start() <= error.end() && error.end() <= text.len(),
                    "the soup `{text}` reported the span {}..{}",
                    error.start(),
                    error.end()
                );
            }
        }
    }
    // Truncations of a real formula, from both ends.
    let whole = "piecewise(lambda(x, rational(-2, 3) * time), k * S > 1 && !b, -0.5)";
    for cut in 0..=whole.len() {
        let _ = parse(&document(), &whole[..cut]);
        let _ = parse(&document(), &whole[cut..]);
    }
    // Deep nesting: refused, not crashed.
    let deep = "(".repeat(crate::MAX_DOCUMENT_DEPTH + 10)
        + "x"
        + &")".repeat(crate::MAX_DOCUMENT_DEPTH + 10);
    let errors = parse(&document(), &deep).expect_err("the depth limit must refuse it");
    assert!(errors[0].message().contains("nests deeper"));
    let minus_chain = "-".repeat(crate::MAX_DOCUMENT_DEPTH + 10) + "x";
    assert!(parse(&document(), &minus_chain).is_err());
}

/// The depth limit counts nesting, not length: a long flat formula parses, however many operands
/// it has (the guard once never gave a level back, so a sum of a few hundred terms was refused).
#[test]
fn a_long_flat_formula_is_not_too_deep() {
    let terms = crate::MAX_DOCUMENT_DEPTH * 4;
    let sum = (0..terms)
        .map(|index| format!("k{index} * -S{index}"))
        .collect::<Vec<_>>()
        .join(" + ");
    let node = formula(&sum);
    let MathNode::Apply(apply) = &node else {
        panic!("a sum")
    };
    assert_eq!(apply.argument_count(), terms);
    round_trip(&sum);
    let arguments = (0..terms)
        .map(|index| format!("f(x{index})"))
        .collect::<Vec<_>>()
        .join(", ");
    formula(&format!("max({arguments})"));
}

// ------------------------------------------------------------------------------------------------
// Round trips of every operator family, built from the typed tree (not from text).
// ------------------------------------------------------------------------------------------------

/// The arithmetic family: plus, binary and unary minus, times, divide, power, factorial.
#[test]
fn the_arithmetic_families_round_trip() {
    let doc = document();
    let cases: Vec<(MathNode, &str)> = vec![
        (
            MathNode::apply(
                doc.clone(),
                MathOperator::Plus,
                [
                    MathNode::ci(doc.clone(), "a"),
                    MathNode::ci(doc.clone(), "b"),
                ],
            ),
            "a + b",
        ),
        (
            MathNode::apply(
                doc.clone(),
                MathOperator::Minus,
                [
                    MathNode::ci(doc.clone(), "a"),
                    MathNode::integer(doc.clone(), 2),
                ],
            ),
            "a - 2",
        ),
        (
            MathNode::apply(
                doc.clone(),
                MathOperator::Minus,
                [MathNode::ci(doc.clone(), "a")],
            ),
            "-a",
        ),
        (
            MathNode::apply(
                doc.clone(),
                MathOperator::Times,
                [
                    MathNode::integer(doc.clone(), 2),
                    MathNode::ci(doc.clone(), "S"),
                ],
            ),
            "2 * S",
        ),
        (
            MathNode::apply(
                doc.clone(),
                MathOperator::Divide,
                [
                    MathNode::ci(doc.clone(), "k1"),
                    MathNode::ci(doc.clone(), "V"),
                ],
            ),
            "k1 / V",
        ),
        (
            MathNode::apply(
                doc.clone(),
                MathOperator::Power,
                [
                    MathNode::ci(doc.clone(), "x"),
                    MathNode::integer(doc.clone(), 2),
                ],
            ),
            "x ^ 2",
        ),
        (
            MathNode::apply(
                doc.clone(),
                MathOperator::Factorial,
                [MathNode::ci(doc.clone(), "n")],
            ),
            "factorial(n)",
        ),
        // A negative literal binds like a unary minus.
        (
            MathNode::apply(
                doc.clone(),
                MathOperator::Power,
                [
                    MathNode::integer(doc.clone(), -2),
                    MathNode::integer(doc.clone(), 2),
                ],
            ),
            "(-2) ^ 2",
        ),
        (
            MathNode::apply(
                doc.clone(),
                MathOperator::Minus,
                [MathNode::integer(doc.clone(), 2)],
            ),
            "-(2)",
        ),
    ];
    for (node, text) in cases {
        let printed = print(&node);
        assert_eq!(printed.text(), text);
        assert!(printed.is_losslessly_editable());
        assert!(equivalent(&node, &formula(text)));
    }
}

/// The function family: the unary call forms, `log` with and without a base, `root` with and
/// without a degree, `min`/`max`, `quotient`, `rem`, `not`.
#[test]
fn the_function_families_round_trip() {
    let doc = document();
    let x = || MathNode::ci(doc.clone(), "x");
    let cases: Vec<(MathNode, &str)> = vec![
        (
            MathNode::apply(doc.clone(), MathOperator::Exp, [x()]),
            "exp(x)",
        ),
        (
            MathNode::apply(doc.clone(), MathOperator::Ln, [x()]),
            "ln(x)",
        ),
        (
            MathNode::apply(doc.clone(), MathOperator::Sin, [x()]),
            "sin(x)",
        ),
        (
            MathNode::apply(doc.clone(), MathOperator::Arcsinh, [x()]),
            "arcsinh(x)",
        ),
        (
            MathNode::apply(doc.clone(), MathOperator::Abs, [x()]),
            "abs(x)",
        ),
        (
            MathNode::apply(doc.clone(), MathOperator::Ceiling, [x()]),
            "ceiling(x)",
        ),
        (
            MathNode::apply(doc.clone(), MathOperator::Not, [x()]),
            "not(x)",
        ),
        (MathNode::log(doc.clone(), x(), None), "log10(x)"),
        (
            MathNode::log(doc.clone(), x(), Some(MathNode::integer(doc.clone(), 10))),
            "log(10, x)",
        ),
        (MathNode::root(doc.clone(), x(), None), "sqrt(x)"),
        (
            MathNode::root(doc.clone(), x(), Some(MathNode::integer(doc.clone(), 3))),
            "root(3, x)",
        ),
        (
            MathNode::apply(
                doc.clone(),
                MathOperator::Min,
                [x(), MathNode::integer(doc.clone(), 1)],
            ),
            "min(x, 1)",
        ),
        (
            MathNode::apply(
                doc.clone(),
                MathOperator::Max,
                [
                    x(),
                    MathNode::integer(doc.clone(), 1),
                    MathNode::integer(doc.clone(), 2),
                ],
            ),
            "max(x, 1, 2)",
        ),
        (
            MathNode::apply(
                doc.clone(),
                MathOperator::Quotient,
                [x(), MathNode::integer(doc.clone(), 2)],
            ),
            "quotient(x, 2)",
        ),
        (
            MathNode::apply(
                doc.clone(),
                MathOperator::Rem,
                [x(), MathNode::integer(doc.clone(), 2)],
            ),
            "rem(x, 2)",
        ),
    ];
    for (node, text) in cases {
        let printed = print(&node);
        assert_eq!(printed.text(), text);
        assert!(
            printed.is_losslessly_editable(),
            "`{text}` must be lossless"
        );
        assert!(
            equivalent(&node, &formula(text)),
            "`{text}` must round-trip"
        );
    }
}

/// The relational and logical families.
#[test]
fn the_logical_families_round_trip() {
    let doc = document();
    let a = || MathNode::ci(doc.clone(), "a");
    let b = || MathNode::ci(doc.clone(), "b");
    let cases: Vec<(MathNode, &str)> = vec![
        (
            MathNode::apply(doc.clone(), MathOperator::Eq, [a(), b()]),
            "a == b",
        ),
        (
            MathNode::apply(doc.clone(), MathOperator::Neq, [a(), b()]),
            "a != b",
        ),
        (
            MathNode::apply(doc.clone(), MathOperator::Lt, [a(), b()]),
            "a < b",
        ),
        (
            MathNode::apply(doc.clone(), MathOperator::Leq, [a(), b()]),
            "a <= b",
        ),
        (
            MathNode::apply(doc.clone(), MathOperator::Gt, [a(), b()]),
            "a > b",
        ),
        (
            MathNode::apply(doc.clone(), MathOperator::Geq, [a(), b()]),
            "a >= b",
        ),
        (
            MathNode::apply(doc.clone(), MathOperator::And, [a(), b()]),
            "a && b",
        ),
        (
            MathNode::apply(doc.clone(), MathOperator::Or, [a(), b()]),
            "a || b",
        ),
        (
            MathNode::apply(doc.clone(), MathOperator::Xor, [a(), b()]),
            "xor(a, b)",
        ),
        (
            MathNode::apply(doc.clone(), MathOperator::Implies, [a(), b()]),
            "implies(a, b)",
        ),
        (
            MathNode::apply(doc.clone(), MathOperator::And, [a()]),
            "and(a)",
        ),
        (
            MathNode::apply(doc.clone(), MathOperator::Xor, [a()]),
            "xor(a)",
        ),
    ];
    for (node, text) in cases {
        let printed = print(&node);
        assert_eq!(printed.text(), text);
        assert!(
            printed.is_losslessly_editable(),
            "`{text}` must be lossless"
        );
        assert!(equivalent(&node, &formula(text)));
    }
}

/// A one-operand `plus` or `times` has no spelling libSBML reads back as the same tree: it is
/// flagged instead of printing as its bare operand (which would read back as the operand alone).
#[test]
fn a_one_operand_chain_is_flagged() {
    let doc = document();
    for operator in [MathOperator::Plus, MathOperator::Times] {
        let node = MathNode::apply(doc.clone(), operator, [MathNode::ci(doc.clone(), "a")]);
        let printed = print(&node);
        assert!(!printed.is_losslessly_editable(), "{}", printed.text());
        assert_eq!(printed.text(), OPAQUE_MARKER);
    }
}

/// The constants, the `csymbol` names and the user-function call.
#[test]
fn the_constants_and_symbols_round_trip() {
    let doc = document();
    for (constant, text) in [
        (MathConstant::True, "true"),
        (MathConstant::False, "false"),
        (MathConstant::Pi, "pi"),
        (MathConstant::ExponentialE, "exponentiale"),
        (MathConstant::Infinity, "INF"),
        (MathConstant::NotANumber, "NaN"),
    ] {
        let node = constant.node(doc.clone());
        let printed = print(&node);
        assert_eq!(printed.text(), text);
        assert!(printed.is_losslessly_editable());
        assert!(equivalent(&node, &formula(text)));
    }
    for (symbol, text) in [
        (MathSymbol::Time, "time"),
        (MathSymbol::Avogadro, "avogadro"),
    ] {
        let node = MathNode::csymbol(doc.clone(), symbol, text);
        let printed = print(&node);
        assert_eq!(printed.text(), text);
        assert!(equivalent(&node, &formula(text)));
    }
    // `rateOf` and `delay` denote a function of a species: the apply form.
    let rate = MathNode::apply_with(
        doc.clone(),
        MathNode::csymbol(doc.clone(), MathSymbol::RateOf, "rateOf"),
        [MathNode::ci(doc.clone(), "S")],
    );
    assert_eq!(print(&rate).text(), "rateOf(S)");
    assert!(equivalent(&rate, &formula("rateOf(S)")));
    let delay = MathNode::apply_with(
        doc.clone(),
        MathNode::csymbol(doc.clone(), MathSymbol::Delay, "delay"),
        [
            MathNode::ci(doc.clone(), "x"),
            MathNode::ci(doc.clone(), "tau"),
        ],
    );
    assert_eq!(print(&delay).text(), "delay(x, tau)");
    assert!(equivalent(&delay, &formula("delay(x, tau)")));
    // A `delay` with one argument has no text form: it is flagged.
    let short = MathNode::apply_with(
        doc.clone(),
        MathNode::csymbol(doc.clone(), MathSymbol::Delay, "delay"),
        [MathNode::ci(doc.clone(), "x")],
    );
    assert!(!print(&short).is_losslessly_editable());
    // A user function call: the operator is a `ci`.
    let call = MathNode::apply_with(
        doc.clone(),
        MathNode::ci(doc.clone(), "Rate"),
        [
            MathNode::ci(doc.clone(), "x"),
            MathNode::ci(doc.clone(), "y"),
        ],
    );
    assert_eq!(print(&call).text(), "Rate(x, y)");
    assert!(equivalent(&call, &formula("Rate(x, y)")));
}

/// The number family: every `cn` type, the units, and the `lambda`/`piecewise` forms.
#[test]
fn the_number_families_round_trip() {
    let doc = document();
    // Integer, real, e-notation and rational, with and without units.
    let integer = MathNode::integer(doc.clone(), 42);
    assert_eq!(print(&integer).text(), "42");
    let real = MathNode::cn(doc.clone(), "1.5");
    assert_eq!(print(&real).text(), "1.5");
    let e_notation = MathNode::e_notation(doc.clone(), 1.5, -3);
    assert_eq!(print(&e_notation).text(), "1.5e-3");
    let rational = MathNode::rational(doc.clone(), 2, 3);
    assert_eq!(print(&rational).text(), "rational(2, 3)");
    for node in [&integer, &real, &e_notation, &rational] {
        let printed = print(node);
        assert!(printed.is_losslessly_editable());
        assert!(equivalent(node, &formula(printed.text())));
    }
    // Units on a number: built through the `SbmlUnits` property, as a document would carry them.
    let with_units = MathNode::integer(doc.clone(), 3);
    let cn = Cn::try_from_element(with_units.xml_element().clone()).expect("a cn");
    cn.units().set(Some(&"mole".to_string()));
    assert_eq!(print(&with_units).text(), "3 mole");
    assert!(equivalent(&with_units, &formula("3 mole")));
    // The lambda and the piecewise.
    let lambda = MathNode::lambda(
        doc.clone(),
        &["x"],
        MathNode::apply(
            doc.clone(),
            MathOperator::Times,
            [
                MathNode::ci(doc.clone(), "k"),
                MathNode::ci(doc.clone(), "x"),
            ],
        ),
    );
    assert_eq!(print(&lambda).text(), "lambda(x, k * x)");
    assert!(equivalent(&lambda, &formula("lambda(x, k * x)")));
    let piecewise = MathNode::piecewise(
        doc.clone(),
        [(
            MathNode::integer(doc.clone(), 2),
            MathNode::apply(
                doc.clone(),
                MathOperator::Gt,
                [
                    MathNode::ci(doc.clone(), "S"),
                    MathNode::integer(doc.clone(), 1),
                ],
            ),
        )],
        Some(MathNode::integer(doc.clone(), 0)),
    );
    assert_eq!(print(&piecewise).text(), "piecewise(2, S > 1, 0)");
    assert!(equivalent(&piecewise, &formula("piecewise(2, S > 1, 0)")));
    // Negative numbers of every one-token type, and a signed rational.
    for (node, text) in [
        (MathNode::integer(doc.clone(), -7), "-7"),
        (MathNode::cn(doc.clone(), "-0.25"), "-0.25"),
        (MathNode::e_notation(doc.clone(), -1.5, 3), "-1.5e3"),
        (MathNode::rational(doc.clone(), -2, 3), "rational(-2, 3)"),
    ] {
        let printed = print(&node);
        assert_eq!(printed.text(), text);
        assert!(printed.is_losslessly_editable());
        assert!(
            equivalent(&node, &formula(text)),
            "`{text}` must round-trip"
        );
    }
}

/// The whole `<math>` root prints as its expression, and a subtree prints as its subtree.
#[test]
fn the_root_and_subtrees_print() {
    let doc = document();
    let math = Math::new(
        doc.clone(),
        MathNode::apply(
            doc.clone(),
            MathOperator::Times,
            [MathNode::ci(doc.clone(), "k"), MathNode::ci(doc, "S")],
        ),
    );
    let printed = print(&math.node());
    assert_eq!(printed.text(), "k * S");
    assert!(printed.is_losslessly_editable());
    // A subtree: the second operand of the product.
    let expression = math.expression().expect("an expression");
    let subtree = expression
        .raw_children()
        .into_iter()
        .nth(2)
        .and_then(MathNode::try_from_element);
    let subtree = subtree.expect("the ci of S");
    assert_eq!(print(&subtree).text(), "S");
}

// ------------------------------------------------------------------------------------------------
// The opaque marker and the not-losslessly-editable verdict.
// ------------------------------------------------------------------------------------------------

/// Reads a document whose single kinetic law holds `formula_xml` and answers its `<math>` node.
fn math_of(formula_xml: &str) -> (Sbml, MathNode) {
    let sbml = Sbml::read_str(&format!(
        r#"<?xml version="1.0"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m"><listOfReactions><reaction id="r"><kineticLaw>
    <math xmlns="http://www.w3.org/1998/Math/MathML">{formula_xml}</math>
  </kineticLaw></reaction></listOfReactions></model>
</sbml>"#
    ))
    .expect("The document is well-formed.");
    let math = sbml
        .root()
        .recursive_child_elements_filtered(|it| {
            it.namespace_url() == NS_MATHML.1 && it.tag_name() == "math"
        })
        .into_iter()
        .next()
        .expect("the formula");
    let node = MathNode::try_from_element(math).expect("a math node");
    (sbml, node)
}

/// An unsupported construct prints the marker at its place and drops the verdict: a `semantics`
/// wrapper, an `annotation-xml`, an element outside the subset (`gcd`), a `csymbol` of an
/// unknown URL, a malformed payload, a reserved identifier.
#[test]
fn the_opaque_marker_and_the_verdict() {
    // A `semantics` wrapper: the whole formula is flagged, marker included.
    let (_, node) = math_of(
        r#"<semantics><ci>x</ci><annotation encoding="text">the x</annotation></semantics>"#,
    );
    let printed = print(&node);
    assert!(!printed.is_losslessly_editable());
    assert!(printed.text().contains(OPAQUE_MARKER), "{}", printed.text());

    // An `annotation-xml` inside a `semantics`: same verdict.
    let (_, node) = math_of(
        r#"<semantics><apply><plus/><ci>x</ci><annotation-xml encoding="MathML"><cs/></annotation-xml></apply></semantics>"#,
    );
    let printed = print(&node);
    assert!(!printed.is_losslessly_editable());
    assert!(printed.text().contains(OPAQUE_MARKER));

    // An operator outside the subset: the whole `apply` that carries it prints as the marker
    // (the argument count is what the forms check, and a partial rendering would misreport it).
    let (_, node) = math_of(r#"<apply><plus/><ci>a</ci><gcd><ci>x</ci><ci>y</ci></gcd></apply>"#);
    let printed = print(&node);
    assert!(!printed.is_losslessly_editable());
    assert_eq!(printed.text(), OPAQUE_MARKER);

    // A `csymbol` whose URL is not one of the four SBML symbols (a distribution symbol).
    let (_, node) = math_of(
        r#"<apply><csymbol definitionURL="http://www.sbml.org/sbml/symbols/distrib/normal" encoding="text">normal</csymbol><ci>Q</ci></apply>"#,
    );
    let printed = print(&node);
    assert!(!printed.is_losslessly_editable());
    assert!(printed.text().contains(OPAQUE_MARKER));

    // A payload that is not a literal of its type: the `cn` prints as the marker.
    let (_, node) = math_of(r#"<cn type="integer">1.5</cn>"#);
    let printed = print(&node);
    assert!(!printed.is_losslessly_editable());
    assert!(printed.text().contains(OPAQUE_MARKER));

    // A real `cn` whose payload spells e-notation: the payload is not a literal of its type,
    // so the `cn` prints as the marker (the text `1e-5` would re-scan as an e-notation number).
    let (_, node) = math_of(r#"<cn>1e-5</cn>"#);
    let printed = print(&node);
    assert!(!printed.is_losslessly_editable());
    assert_eq!(printed.text(), OPAQUE_MARKER);

    // An identifier the syntax reserves: verbatim, verdict dropped.
    let (_, node) = math_of(r#"<ci>pi</ci>"#);
    let printed = print(&node);
    assert!(!printed.is_losslessly_editable());
    assert_eq!(printed.text(), "pi");

    // Units the grammar would re-scan differently: verbatim, verdict dropped.
    let (_, node) = math_of(
        r#"<cn xmlns:sbml="http://www.sbml.org/sbml/level3/version2/core" sbml:units="mole / litre">3</cn>"#,
    );
    let printed = print(&node);
    assert!(!printed.is_losslessly_editable());
    assert_eq!(printed.text(), "3 mole / litre");

    // A lossless control: the same document without any of the above.
    let (_, node) = math_of(r#"<apply><plus/><ci>a</ci><cn type="integer">2</cn></apply>"#);
    let printed = print(&node);
    assert!(printed.is_losslessly_editable());
    assert!(!printed.text().contains(OPAQUE_MARKER));
    assert_eq!(printed.text(), "a + 2");
}

/// The empty `<math>` root and a root with two expressions: flagged, and the marker (or nothing)
/// stands in for the content.
#[test]
fn the_malformed_roots_are_flagged() {
    let (_, node) = math_of(r#""#);
    let printed = print(&node);
    assert!(!printed.is_losslessly_editable());
    assert_eq!(printed.text(), "");

    let (_, node) = math_of(r#"<ci>a</ci><ci>b</ci>"#);
    let printed = print(&node);
    assert!(!printed.is_losslessly_editable());
    assert!(printed.text().contains(OPAQUE_MARKER));
}

// ------------------------------------------------------------------------------------------------
// The property test: every `<math>` of every fixture of `test-inputs/`.
// ------------------------------------------------------------------------------------------------

/// Every `<math>` element of every fixture of `test-inputs/` is classified as (a) a lossless
/// round trip — `parse(print(m))` parses back to a tree equal to `m` under the normalisation of
/// the module page — or (b) flagged not-losslessly-editable, with the opaque marker asserted
/// where the printer emitted one. Zero silent skips: the counts below add up to the number of
/// `<math>` elements found, and they are printed.
///
/// The counts are pinned: a fixture that gains or loses a formula, or a formula whose category
/// changes, fails here until the numbers are revisited (the failure message says which fixture
/// moved). The syntactic corpus has a walk of its own,
/// [`every_formula_of_the_syntactic_corpus_round_trips_or_is_flagged`].
#[test]
fn every_formula_of_test_inputs_round_trips_or_is_flagged() {
    let mut per_fixture: BTreeMap<String, (usize, usize, usize)> = BTreeMap::new();
    let mut totals = (0usize, 0usize, 0usize); // (total, lossless, flagged)

    let mut fixtures: Vec<String> = Vec::new();
    collect_fixtures(Path::new("test-inputs"), &mut fixtures);
    fixtures.sort();
    assert!(
        !fixtures.is_empty(),
        "the fixture directory must hold formulas"
    );

    for fixture in &fixtures {
        let sbml =
            Sbml::read_path(fixture).unwrap_or_else(|it| panic!("`{fixture}` must read: {it:?}"));
        let (total, lossless, flagged) = classify_formulas(fixture, &sbml);
        per_fixture.insert(fixture.clone(), (total, lossless, flagged));
        totals.0 += total;
        totals.1 += lossless;
        totals.2 += flagged;
    }

    // The pinned counts of the fixtures as they stand (2026-12, `test-inputs/` at this commit):
    // 235 `<math>` elements; 226 lossless; 9 flagged, every one of them with the marker or a
    // verbatim-but-lossy construct — the two `selector` applies of `arrays/arrays-example1.xml`,
    // the five distribution `csymbol`s of `distrib/`, and the two `ci` elements of
    // `multi/multi_example4.xml` that carry a `multi:speciesReference` attribute (the text form
    // drops it, so the verdict drops with it).
    eprintln!("infix formula census:");
    for (fixture, (total, lossless, flagged)) in &per_fixture {
        if *total > 0 {
            eprintln!("  {fixture}: {total} formulas, {lossless} lossless, {flagged} flagged");
        }
    }
    eprintln!(
        "  total: {} formulas, {} lossless, {} flagged",
        totals.0, totals.1, totals.2
    );
    assert_eq!(
        totals,
        (235, 226, 9),
        "the fixture census moved: {totals:?}"
    );
}

/// The same classification over every document of the SBML syntactic test suite (`./syntactic`),
/// when it is unpacked: every formula of every document that reads is a lossless round trip or
/// flagged with a reason. The counts are printed, not pinned (the corpus is not part of this
/// checkout, and its version is the maintainer's); a document that does not read is counted and
/// skipped, since reading it is what the suite tests.
///
/// The walk is ignored by default, since it reads every document of the corpus: run it with
/// `cargo test --release --lib math::infix -- --ignored`. It is a skip when the directory is
/// missing.
#[test]
#[ignore = "walks the syntactic test suite; run with --ignored"]
fn every_formula_of_the_syntactic_corpus_round_trips_or_is_flagged() {
    if !Path::new("syntactic").exists() {
        eprintln!("the syntactic corpus (`./syntactic`) is not present — skipped");
        return;
    }
    let mut documents: Vec<String> = Vec::new();
    collect_fixtures(Path::new("syntactic"), &mut documents);
    documents.sort();
    let (mut unreadable, mut totals) = (0usize, (0usize, 0usize, 0usize));
    for document in &documents {
        let Ok(sbml) = Sbml::read_path(document) else {
            unreadable += 1;
            continue;
        };
        let (total, lossless, flagged) = classify_formulas(document, &sbml);
        totals.0 += total;
        totals.1 += lossless;
        totals.2 += flagged;
    }
    eprintln!(
        "infix syntactic census: {} documents ({unreadable} unreadable), {} formulas, {} \
         lossless, {} flagged",
        documents.len(),
        totals.0,
        totals.1,
        totals.2
    );
    assert!(totals.0 > 0, "the corpus holds formulas");
}

/// Classifies every `<math>` element of one document as a lossless round trip or a flagged
/// formula, failing the test on a formula that is neither; answers (total, lossless, flagged).
fn classify_formulas(fixture: &str, sbml: &Sbml) -> (usize, usize, usize) {
    let document = sbml.root().document();
    let math_elements = sbml.root().recursive_child_elements_filtered(|it| {
        it.namespace_url() == NS_MATHML.1 && it.tag_name() == "math"
    });
    let (mut total, mut lossless, mut flagged) = (0, 0, 0);
    for element in math_elements {
        total += 1;
        let math = MathNode::try_from_element(element.clone())
            .unwrap_or_else(|| panic!("`{fixture}`: a MathML `math` must be a node"));
        let printed = print(&math);
        if printed.is_losslessly_editable() {
            // Category (a): the text parses back to an equal tree.
            let parsed = parse(&document, printed.text()).unwrap_or_else(|errors| {
                panic!(
                    "`{fixture}`: the lossless text `{}` must parse: {}",
                    printed.text(),
                    render_errors(&errors)
                )
            });
            let expression = math.children().into_iter().next();
            assert!(
                expression.is_some_and(|it| equivalent(&it, &parsed)),
                "`{fixture}`: `{}` must parse back to an equal tree",
                printed.text()
            );
            lossless += 1;
        } else {
            // Category (b): flagged. The printer emitted the marker where the loss happened,
            // or the formula holds a construct that prints verbatim but re-scans differently
            // (the scan below is the test's own reading of the printer's rules).
            assert!(
                printed.text().contains(OPAQUE_MARKER) || has_lossy_but_printable(&math),
                "`{fixture}`: `{}` is flagged but carries neither the marker nor a \
                 lossy-but-printable construct",
                printed.text()
            );
            flagged += 1;
        }
    }
    (total, lossless, flagged)
}

/// Every `.xml`/`.sbml` file under `root`, recursively.
fn collect_fixtures(root: &Path, fixtures: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    let mut entries: Vec<_> = entries.filter_map(|it| it.ok()).collect();
    entries.sort_by_key(|it| it.path());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            collect_fixtures(&path, fixtures);
        } else if path
            .extension()
            .is_some_and(|it| it == "xml" || it == "sbml")
        {
            fixtures.push(path.to_string_lossy().into_owned());
        }
    }
}

/// The test's own reading of "prints verbatim but the verdict dropped": a `cn` whose units the
/// grammar would re-scan differently, a `ci` whose text is not a plain identifier or is a
/// reserved word, a `cn` whose payload does not re-scan as a literal of its type, a constant
/// with attributes or children, or a root with content the text form drops.
fn has_lossy_but_printable(math: &MathNode) -> bool {
    for element in math
        .raw_children()
        .into_iter()
        .chain(std::iter::once(math.xml_element().clone()))
    {
        // The root's own non-whitespace text or extra children.
        if is_math_root(&element) {
            let children = element.child_elements();
            if children.len() != 1 {
                return true;
            }
            for child in element.element().node().children() {
                if let Some(text) = child.text() {
                    if !text.as_str().trim().is_empty() {
                        return true;
                    }
                }
            }
        }
    }
    for descendant in math.xml_element().recursive_child_elements() {
        match descendant.tag_name().as_str() {
            "cn" => {
                if let Some(units) = descendant.get_attribute("units") {
                    let units = units.trim();
                    if !lexical::is_identifier(units) || lexical::is_reserved(units) {
                        return true;
                    }
                    // Units on a rational: the grammar reads units off a number literal.
                    let tokens = cn_tokens_of(&descendant);
                    if tokens.len() == 2
                        && descendant
                            .get_attribute("type")
                            .is_some_and(|it| it == CnType::Rational.name())
                    {
                        return true;
                    }
                }
                // A payload that does not re-scan as a literal of its type.
                let tokens = cn_tokens_of(&descendant);
                let number_type = descendant
                    .get_attribute("type")
                    .and_then(|it| CnType::from_name(&it))
                    .unwrap_or(CnType::Real);
                match (number_type, tokens.as_slice()) {
                    (CnType::Integer, [payload]) if !lexical::is_integer(payload.trim()) => {
                        return true
                    }
                    (CnType::Real, [payload]) if !lexical::is_real(payload.trim()) => return true,
                    (CnType::ENotation, [mantissa, exponent])
                        if !lexical::is_real(mantissa.trim())
                            || !lexical::is_exponent(exponent.trim()) =>
                    {
                        return true
                    }
                    (CnType::Rational, [numerator, denominator])
                        if !lexical::is_integer(numerator.trim())
                            || !lexical::is_integer(denominator.trim()) =>
                    {
                        return true
                    }
                    (CnType::Real | CnType::Integer, [_]) => {}
                    (CnType::ENotation | CnType::Rational, [_, _]) => {}
                    _ => return true,
                }
            }
            "ci" => {
                let symbol = descendant.text_content().trim().to_string();
                if !lexical::is_identifier(&symbol) || lexical::is_reserved(&symbol) {
                    return true;
                }
                if !descendant.attributes().is_empty() || !descendant.child_elements().is_empty() {
                    return true;
                }
            }
            "true" | "false" | "pi" | "exponentiale" | "infinity" | "notanumber"
                if !descendant.attributes().is_empty()
                    || !descendant.child_elements().is_empty() =>
            {
                return true;
            }
            _ => {}
        }
    }
    false
}

/// `true` for the `<math>` root element itself.
fn is_math_root(element: &crate::xml::XmlElement) -> bool {
    element.tag_name() == "math" && element.namespace_url() == NS_MATHML.1
}

/// The payload tokens of a raw `cn` element (the test-side twin of the printer's reader).
fn cn_tokens_of(element: &crate::xml::XmlElement) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    for child in element.element().node().children() {
        if let Some(text) = child.text() {
            current.push_str(text.as_str());
        } else if child
            .as_element()
            .is_some_and(|it| it.has_name("sep", Some(NS_MATHML.1)))
        {
            tokens.push(std::mem::take(&mut current));
        }
    }
    tokens.push(current);
    tokens
}
