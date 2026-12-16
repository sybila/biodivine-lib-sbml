//! The lexical rules the printer and the parser share.
//!
//! Both halves of the infix layer have to answer the same question about a piece of text — "is
//! this an identifier the syntax can carry, a number the syntax can spell, or a word the syntax
//! reserves for itself?" — and they have to answer it the same way, or the printer would emit a
//! string the parser reads back differently. The patterns live here once, and the tests of the
//! module pin them against each other (a printed string re-parses, an identifier re-prints).

/// `true` when `text` is a plain identifier: an ASCII letter or an underscore, followed by
/// letters, digits or underscores.
///
/// This is the identifier syntax of the infix subset. An SBML `SId` additionally permits a colon
/// (and the level-2 vocabulary permits a few more names), which the infix text form does not use:
/// an identifier outside this pattern has no text form, and the printer reports the formula as
/// not losslessly editable instead of emitting a string the parser would split.
pub(crate) fn is_identifier(text: &str) -> bool {
    let mut chars = text.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_alphabetic() && first != '_' {
        return false;
    }
    chars.all(|it| it.is_ascii_alphanumeric() || it == '_')
}

/// `true` when `text` is an integer literal: an optional minus and one or more digits.
pub(crate) fn is_integer(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    !digits.is_empty() && digits.bytes().all(|it| it.is_ascii_digit())
}

/// `true` when `text` is a real literal without an exponent: an integer, a decimal fraction
/// (`1.5`, `.5`) or a signed version of either.
///
/// A payload with an exponent is *not* a real literal of this syntax: `1e-5` is an e-notation
/// number, and a `cn` that spells a real that way has a payload the text form cannot carry
/// losslessly (see the printer's documentation).
pub(crate) fn is_real(text: &str) -> bool {
    if is_integer(text) {
        return true;
    }
    let text = text.strip_prefix('-').unwrap_or(text);
    match text.split_once('.') {
        // Digits on both sides of the point, at least one digit overall beyond the first part.
        Some((left, right)) => {
            let left_ok = left.is_empty() || left.bytes().all(|it| it.is_ascii_digit());
            let right_ok = !right.is_empty() && right.bytes().all(|it| it.is_ascii_digit());
            left_ok && right_ok
        }
        // `.5`: no integer part, digits after the point.
        None if text.starts_with('.') => {
            text.len() > 1 && text[1..].bytes().all(|it| it.is_ascii_digit())
        }
        None => false,
    }
}

/// `true` when `text` is the exponent token of an e-notation number: an optional sign and one or
/// more digits.
pub(crate) fn is_exponent(text: &str) -> bool {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    !digits.is_empty() && digits.bytes().all(|it| it.is_ascii_digit())
}

/// `true` when `text` is a word the infix syntax reserves: an operator, a constant, one of the
/// SBML `csymbol` names, or one of the syntax keywords.
///
/// A reserved word cannot be the payload of a `ci`, the name of a `bvar` or the name of a user
/// function call: the parser reads those positions as syntax, not as identifiers. The printer
/// checks an identifier against this table and reports the formula as not losslessly editable
/// when an identifier collides with a reserved word.
pub(crate) fn is_reserved(word: &str) -> bool {
    KEYWORDS.contains(&word)
}

/// Every reserved word, in the order the grammar pages list them.
const KEYWORDS: &[&str] = &[
    // The operator names that are spelled as function calls (the symbol operators — `+`, `==`,
    // `&&`, … — are not words and need no entry). `and`, `or`, `xor`, `implies` and `not` are
    // call forms too, as libSBML reads them.
    "abs",
    "and",
    "arccos",
    "arccosh",
    "arccot",
    "arccoth",
    "arccsc",
    "arccsch",
    "arcsec",
    "arcsech",
    "arcsin",
    "arcsinh",
    "arctan",
    "arctanh",
    "ceiling",
    "cos",
    "cosh",
    "cot",
    "coth",
    "csc",
    "csch",
    "exp",
    "factorial",
    "floor",
    "implies",
    "ln",
    "log",
    "log10",
    "max",
    "min",
    "not",
    "or",
    "quotient",
    "rem",
    "root",
    "sec",
    "sech",
    "sin",
    "sinh",
    "sqrt",
    "tan",
    "tanh",
    "xor",
    // The constants, spelled as the syntax spells them (not as the element names: the elements
    // are `notanumber` and `infinity`, the text is `NaN` and `INF`).
    "true",
    "false",
    "pi",
    "exponentiale",
    "INF",
    "NaN",
    // The four SBML `csymbol` names.
    "time",
    "avogadro",
    "delay",
    "rateOf",
    // The syntax keywords.
    "piecewise",
    "rational",
    "lambda",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers() {
        assert!(is_identifier("x"));
        assert!(is_identifier("k1"));
        assert!(is_identifier("_a_1"));
        assert!(is_identifier("Rate_Law_for_reaction"));
        assert!(!is_identifier(""));
        assert!(!is_identifier("1x"));
        assert!(!is_identifier("a b"));
        assert!(!is_identifier("a-b"));
        assert!(!is_identifier("a:b"));
        assert!(!is_identifier("π"));
    }

    #[test]
    fn numbers() {
        assert!(is_integer("0"));
        assert!(is_integer("-12"));
        assert!(!is_integer("1.5"));
        assert!(!is_integer("1e3"));
        assert!(!is_integer("+1"));
        assert!(!is_integer(""));

        assert!(is_real("0"));
        assert!(is_real("1.5"));
        assert!(is_real(".5"));
        assert!(is_real("-1.5"));
        assert!(!is_real("1."));
        assert!(!is_real(".一半"));
        assert!(!is_real("1e-5"));

        assert!(is_exponent("0"));
        assert!(is_exponent("-3"));
        assert!(is_exponent("+7"));
        assert!(!is_exponent(""));
        assert!(!is_exponent("-"));
        assert!(!is_exponent("3.0"));
    }

    #[test]
    fn reserved_words_are_exactly_the_keywords() {
        for word in KEYWORDS {
            assert!(is_reserved(word), "{word} must be reserved");
        }
        assert!(!is_reserved("x"));
        assert!(!is_reserved("mole"));
        // `otherwise` is not syntax: the default of a `piecewise` is its odd last argument.
        assert!(!is_reserved("otherwise"));
        // The element names of `NaN`/`INF` are not the text spellings.
        assert!(!is_reserved("notanumber"));
        assert!(!is_reserved("infinity"));
        // The symbol operators are not words.
        assert!(!is_reserved("plus"));
        assert!(!is_reserved("eq"));
    }
}
