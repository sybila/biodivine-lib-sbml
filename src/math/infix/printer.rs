//! The printer: a formula node as text in the libSBML Level 3 formula subset.
//!
//! See the [`crate::math::infix`] module page for the grammar, the precedence table and the
//! strict-subset property; this file is the half of the layer that answers
//! "what does this tree look like as text?".
//!
//! # The shape of the answer
//!
//! [`print()`] answers with a [`PrintedFormula`]: the text, and the verdict whether the text is a
//! *lossless* rendering — whether parsing it back rebuilds a tree the structural comparison of
//! the module page calls equal to the one printed. A formula that holds something the subset
//! text cannot carry (an element outside the subset, a `semantics` wrapper, a number whose
//! payload is not a literal of its type, an identifier the syntax reserves, units the grammar
//! would re-scan differently) still prints, but the verdict says no, and the offending subtree
//! prints as [`OPAQUE_MARKER`] so the loss is visible where it
//! happened. The consumer (the workbench's formula editor) offers the raw XML view instead.

use crate::constants::namespaces::NS_MATHML;
use crate::math::infix::{lexical, OPAQUE_MARKER};
use crate::math::{
    Apply, Ci, Cn, CnType, Csymbol, Lambda, Math, MathConstant, MathNode, MathNodeKind,
    MathOperator, MathSymbol, Piecewise,
};
use crate::xml::{XmlElement, XmlProperty, XmlWrapper};
use crate::MAX_DOCUMENT_DEPTH;
use std::fmt::{Display, Formatter};

// The precedence levels of the subset, lowest binding first, as libSBML's Level 3 parser ranks
// them. The parser implements the same table structurally (its recursive-descent levels mirror
// these constants in order); the tests of the module pin the two against each other.
/// `&&` and `||`: one level, left-associative, so a nested chain of either carries parentheses.
const BOOLEAN: u8 = 1;
/// The comparisons, which do not chain: an operand that is a comparison carries parentheses.
const RELATIONAL: u8 = 2;
const ADDITIVE: u8 = 3;
const MULTIPLICATIVE: u8 = 4;
/// Unary minus, and a negative number literal. It binds tighter than `*` and looser than `^`.
const UNARY: u8 = 5;
/// `^`. Both operands of a power bind tighter than the power itself, so a power inside a power
/// and a unary minus inside a power always carry parentheses: `(-x) ^ 2`, `-(x ^ 2)`,
/// `(a ^ b) ^ c`, `a ^ (b ^ c)` — the forms no reader of the text can group differently.
const POWER: u8 = 6;
/// Atoms: identifiers, numbers, constants, `csymbol` names and every call form.
const ATOM: u8 = 7;
/// The level of a whole formula, and of every argument of a call.
const LOOSEST: u8 = BOOLEAN;

/// The text of a formula, and the verdict whether it is lossless.
///
/// See the [module page](crate::math::infix) for what the verdict means and what it is
/// compared against.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrintedFormula {
    text: String,
    losslessly_editable: bool,
}

impl PrintedFormula {
    /// The formula as text.
    ///
    /// An unsupported subtree appears as [`OPAQUE_MARKER`];
    /// the text of a formula that is not losslessly editable is for reading, not for parsing.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether parsing [`PrintedFormula::text`] back rebuilds a tree equal to the one printed.
    ///
    /// `false` means the formula holds something the text form cannot carry losslessly: the
    /// consumer should offer the raw XML view instead of the text editor. The verdict is
    /// *conservative*: a formula it accepts does round-trip (the property test of the module
    /// checks every `<math>` of `test-inputs/`), but a formula it refuses is not necessarily
    /// unparseable — the verdict also covers the constructs that print yet re-scan differently
    /// (units with spaces, an identifier the grammar reserves).
    pub fn is_losslessly_editable(&self) -> bool {
        self.losslessly_editable
    }
}

impl Display for PrintedFormula {
    /// Writes the text.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

/// Prints `node` as text in the libSBML Level 3 formula subset.
///
/// `node` is the `<math>` root or any subtree of one. The answer carries the
/// [lossless verdict](PrintedFormula::is_losslessly_editable); a formula the subset text cannot
/// carry in full still prints, with [`OPAQUE_MARKER`] at the
/// offending subtree.
///
/// ```rust
/// use biodivine_lib_sbml::math::infix;
/// use biodivine_lib_sbml::math::MathNode;
/// use biodivine_lib_sbml::xml::Document;
///
/// let document = Document::parse_string("<?xml version=\"1.0\"?><probe/>")
///     .expect("A well-formed document.");
/// let node = MathNode::ci(document.clone(), "k");
/// let printed = infix::print(&node);
/// assert_eq!(printed.text(), "k");
/// assert!(printed.is_losslessly_editable());
/// ```
pub fn print(node: &MathNode) -> PrintedFormula {
    let mut printer = Printer {
        out: String::new(),
        lossless: true,
    };
    match node {
        MathNode::Math(math) => printer.math_root(math),
        other => printer.expression(other, LOOSEST, 0),
    }
    PrintedFormula {
        text: printer.out,
        losslessly_editable: printer.lossless,
    }
}

/// The printing state: the output under construction, and the lossless verdict.
struct Printer {
    out: String,
    lossless: bool,
}

impl Printer {
    /// Records that the text is not a lossless rendering.
    fn flag(&mut self) {
        self.lossless = false;
    }

    /// Records an unsupported construct: the verdict drops and the marker takes the subtree's
    /// place, so the loss is visible where it happened.
    fn opaque(&mut self) {
        self.flag();
        self.out.push_str(OPAQUE_MARKER);
    }

    /// The entry point for the `<math>` root.
    ///
    /// A valid root holds exactly one expression; that expression prints as the whole formula.
    /// Any other content (a second expression, text that is not whitespace, an expression outside
    /// the subset) has no place in the text form and drops the verdict.
    fn math_root(&mut self, math: &Math) {
        let element = math.xml_element();
        for child in element.element().node().children() {
            if let Some(text) = child.text() {
                if !text.as_str().trim().is_empty() {
                    self.flag();
                }
            }
        }
        let children = element.child_elements();
        match children.len() {
            0 => self.flag(),
            1 => {
                match MathNode::try_from_element(children.into_iter().next().expect("one child")) {
                    Some(child) => self.expression(&child, LOOSEST, 0),
                    None => self.opaque(),
                }
            }
            _ => self.opaque(),
        }
    }

    /// Writes `node` as an operand that has to bind at least as tight as `required`, adding
    /// parentheses when it does not.
    fn expression(&mut self, node: &MathNode, required: u8, depth: usize) {
        if depth > MAX_DOCUMENT_DEPTH {
            // A document deeper than the crate's own depth limit is outside what this crate
            // accepts; the marker keeps the printer total instead of overflowing the stack.
            self.opaque();
            return;
        }
        if self.precedence_of(node) < required {
            self.out.push('(');
            self.emit(node, depth);
            self.out.push(')');
        } else {
            self.emit(node, depth);
        }
    }

    /// Writes `node` without parenthesising it, dispatching on its kind.
    fn emit(&mut self, node: &MathNode, depth: usize) {
        match node {
            MathNode::Ci(it) => self.ci(it),
            MathNode::Cn(it) => self.cn(it),
            MathNode::Csymbol(it) => self.csymbol(it),
            MathNode::Constant { constant, element } => self.constant(*constant, element),
            MathNode::Apply(it) => self.apply(it, depth),
            MathNode::Lambda(it) => self.lambda(it, depth),
            MathNode::Piecewise(it) => self.piecewise(it, depth),
            // An operator element on its own is not an expression (an `apply` carries it), and
            // the structural elements belong to their contexts (`bvar` to a `lambda`, `piece` to
            // a `piecewise`, …); outside them they have no text form.
            MathNode::Operator { .. }
            | MathNode::Math(_)
            | MathNode::BVar(_)
            | MathNode::Degree(_)
            | MathNode::Logbase(_)
            | MathNode::Otherwise(_)
            | MathNode::Piece(_)
            | MathNode::Semantics(_)
            | MathNode::Sep(_)
            | MathNode::Annotation(_)
            | MathNode::AnnotationXml(_) => self.opaque(),
        }
    }

    /// The precedence level of `node`, for the parenthesisation decision.
    ///
    /// A node whose shape the printer refuses (an `apply` with the wrong argument count, an
    /// operator outside an `apply`) answers [`ATOM`]: it prints as the marker, and a marker is an
    /// atom, so it never carries parentheses of its own.
    fn precedence_of(&self, node: &MathNode) -> u8 {
        if let MathNode::Cn(cn) = node {
            // A negative literal reads as a minus applied to a number: it binds like one.
            return if self.is_negative_literal(cn) {
                UNARY
            } else {
                ATOM
            };
        }
        let MathNode::Apply(apply) = node else {
            return ATOM;
        };
        let children = apply.xml_element().child_elements();
        let Some(operator) = children
            .first()
            .and_then(|it| MathNode::try_from_element(it.clone()))
        else {
            return ATOM;
        };
        let arguments = children.len().saturating_sub(1);
        let MathNode::Operator { operator, .. } = operator else {
            return ATOM;
        };
        match operator {
            MathOperator::Plus if arguments >= 2 => ADDITIVE,
            MathOperator::Times if arguments >= 2 => MULTIPLICATIVE,
            MathOperator::Minus if arguments == 1 => UNARY,
            MathOperator::Minus if arguments == 2 => ADDITIVE,
            MathOperator::Divide if arguments == 2 => MULTIPLICATIVE,
            MathOperator::Power if arguments == 2 => POWER,
            MathOperator::Eq
            | MathOperator::Neq
            | MathOperator::Lt
            | MathOperator::Leq
            | MathOperator::Gt
            | MathOperator::Geq => {
                if arguments == 2 {
                    RELATIONAL
                } else {
                    ATOM
                }
            }
            MathOperator::And | MathOperator::Or if arguments >= 2 => BOOLEAN,
            _ => ATOM,
        }
    }

    /// Whether `cn` prints with a leading minus: a one-token or e-notation number whose payload is
    /// negative (a rational prints in call form, `rational(-2, 3)`, which is an atom).
    fn is_negative_literal(&self, cn: &Cn) -> bool {
        if cn.type_().get_checked().ok().flatten() == Some(CnType::Rational) {
            return false;
        }
        self.cn_tokens(cn.xml_element())
            .and_then(|tokens| tokens.into_iter().next())
            .is_some_and(|first| first.trim_start().starts_with('-'))
    }

    /// Writes a `ci`: the identifier, verbatim when the syntax can carry it.
    fn ci(&mut self, ci: &Ci) {
        let element = ci.xml_element();
        // Child elements and attributes have no place in the text form; the identifier itself
        // prints either way (a flagged formula is for reading, not for parsing), so the loss is
        // visible rather than replaced by a marker.
        if !element.child_elements().is_empty() || !element.attributes().is_empty() {
            self.flag();
        }
        let symbol = ci.symbol();
        if !lexical::is_identifier(&symbol) || lexical::is_reserved(&symbol) {
            self.flag();
        }
        self.out.push_str(&symbol);
    }

    /// Writes a `cn`: the number of its type, then the units when it has them.
    ///
    /// The payload is read through the element's children so the `sep` position of a
    /// two-token number is preserved (the concatenated `text_content` would not be), checked
    /// against the pattern of its declared type, and written in the spelling of that type: a
    /// bare integer, a decimal, `mantissa e exponent` for e-notation and `rational(a, b)` for a
    /// rational. A payload that is not a literal of its type has no text form and prints as the
    /// marker. The `sbml:units` attribute prints as the words after the number, per the L3
    /// syntax; a value the grammar would re-scan differently (anything but a single plain word,
    /// or a reserved word) prints verbatim and drops the verdict.
    fn cn(&mut self, cn: &Cn) {
        let element = cn.xml_element();
        let Some(tokens) = self.cn_tokens(element) else {
            // A child that is not a `sep` (nor text): no text form.
            self.opaque();
            return;
        };
        let number_type = match cn.type_().get_checked() {
            Ok(number_type) => number_type.unwrap_or_default(),
            Err(_) => {
                // A `type` outside the four permitted values (rule 10207): the payload has no
                // interpretation the text form could keep.
                self.opaque();
                return;
            }
        };
        let literal = match (number_type, tokens.as_slice()) {
            (CnType::Real | CnType::Integer, [payload])
                if payload_matches(number_type, payload) =>
            {
                payload.trim().to_string()
            }
            (CnType::ENotation, [mantissa, exponent])
                if lexical::is_real(mantissa.trim()) && lexical::is_exponent(exponent.trim()) =>
            {
                format!("{}e{}", mantissa.trim(), exponent.trim())
            }
            (CnType::Rational, [numerator, denominator])
                if lexical::is_integer(numerator.trim())
                    && lexical::is_integer(denominator.trim()) =>
            {
                format!("rational({}, {})", numerator.trim(), denominator.trim())
            }
            _ => {
                self.opaque();
                return;
            }
        };
        self.out.push_str(&literal);
        if let Some(units) = element.get_attribute("units") {
            let units = units.trim();
            // The grammar reads units as a single word after the number; a value it would
            // re-scan differently prints verbatim and drops the verdict.
            if !lexical::is_identifier(units) || lexical::is_reserved(units) {
                self.flag();
            }
            if number_type == CnType::Rational {
                // Units hang off a number literal, not off a call.
                self.flag();
            }
            if !units.is_empty() {
                self.out.push(' ');
                self.out.push_str(units);
            }
        }
    }

    /// The payload tokens of a `cn`, split at its `sep` elements, or `None` when the element
    /// holds a child that is neither text nor a `sep`.
    fn cn_tokens(&self, element: &XmlElement) -> Option<Vec<String>> {
        let mut tokens: Vec<String> = Vec::new();
        let mut current = String::new();
        for child in element.element().node().children() {
            if let Some(text) = child.text() {
                current.push_str(text.as_str());
                continue;
            }
            let Some(child) = child.as_element() else {
                return None; // A comment or processing instruction inside a `cn`.
            };
            if !child.has_name("sep", Some(NS_MATHML.1)) {
                return None;
            }
            tokens.push(std::mem::take(&mut current));
        }
        tokens.push(current);
        Some(tokens)
    }

    /// Writes a bare `csymbol`: only the argument-less SBML symbols have a text form.
    fn csymbol(&mut self, symbol: &Csymbol) {
        let element = symbol.xml_element();
        if !element.child_elements().is_empty() {
            self.opaque();
            return;
        }
        let url = match symbol.definition_url().get_checked() {
            Ok(url) => url,
            Err(_) => {
                self.opaque();
                return;
            }
        };
        match url.as_deref().and_then(MathSymbol::from_url) {
            Some(MathSymbol::Time) => self.out.push_str("time"),
            Some(MathSymbol::Avogadro) => self.out.push_str("avogadro"),
            // `rateOf` and `delay` denote a function of a species and need their argument,
            // which only the `apply` form carries; a `csymbol` of any other URL denotes
            // something outside the subset (a package symbol, for example).
            _ => self.opaque(),
        }
    }

    /// Writes a constant element.
    fn constant(&mut self, constant: MathConstant, element: &XmlElement) {
        // Attributes and children have no place in the text form; the name prints either way.
        if !element.attributes().is_empty() || !element.child_elements().is_empty() {
            self.flag();
        }
        let name = match constant {
            MathConstant::True => "true",
            MathConstant::False => "false",
            MathConstant::NotANumber => "NaN",
            MathConstant::Pi => "pi",
            MathConstant::Infinity => "INF",
            MathConstant::ExponentialE => "exponentiale",
        };
        self.out.push_str(name);
    }

    /// Writes an `apply`: the operator form its operator and argument count allow, or the
    /// marker.
    ///
    /// An `apply` with a child outside the subset (an operator SBML does not permit, an argument
    /// it does not carry) prints as a whole marker: the argument count is what the forms below
    /// check, and a partial rendering would misreport it.
    fn apply(&mut self, apply: &Apply, depth: usize) {
        let children = apply.xml_element().child_elements();
        let Some(first) = children.first() else {
            self.opaque();
            return;
        };
        let Some(operator) = MathNode::try_from_element(first.clone()) else {
            self.opaque();
            return;
        };
        let mut arguments = Vec::with_capacity(children.len().saturating_sub(1));
        for child in children.iter().skip(1) {
            match MathNode::try_from_element(child.clone()) {
                Some(argument) => arguments.push(argument),
                None => {
                    self.opaque();
                    return;
                }
            }
        }
        match &operator {
            MathNode::Operator { operator, .. } => {
                self.apply_operator(*operator, &arguments, depth);
            }
            // A `ci` operator is a call to a `functionDefinition`.
            MathNode::Ci(ci) => {
                let name = ci.symbol();
                let url = ci.definition_url().get_checked();
                if !lexical::is_identifier(&name)
                    || lexical::is_reserved(&name)
                    || !ci.xml_element().attributes().is_empty()
                    || !ci.xml_element().child_elements().is_empty()
                    || url.is_err()
                    || url.is_ok_and(|it| it.is_some())
                {
                    self.opaque();
                    return;
                }
                self.call(&name, &arguments, depth);
            }
            // The two SBML symbols that denote a function of a species.
            MathNode::Csymbol(symbol) => {
                let url = match symbol.definition_url().get_checked() {
                    Ok(url) => url,
                    Err(_) => {
                        self.opaque();
                        return;
                    }
                };
                // `rateOf(S)` takes the species, `delay(x, t)` the expression and the delay.
                let (name, count) = match url.as_deref().and_then(MathSymbol::from_url) {
                    Some(MathSymbol::RateOf) => ("rateOf", 1),
                    Some(MathSymbol::Delay) => ("delay", 2),
                    _ => {
                        self.opaque();
                        return;
                    }
                };
                if arguments.len() != count {
                    self.opaque();
                    return;
                }
                self.call(name, &arguments, depth);
            }
            _ => self.opaque(),
        }
    }

    /// Writes the `apply` of a built-in operator, in the form its operator and argument count
    /// allow; anything else prints as the marker.
    fn apply_operator(&mut self, operator: MathOperator, arguments: &[MathNode], depth: usize) {
        let count = arguments.len();
        match operator {
            // The flat chains need two operands: a one-operand `plus` or `times` has no infix
            // spelling, and libSBML reads no call form for it.
            MathOperator::Plus if count >= 2 => self.chain(ADDITIVE, "+", arguments, depth),
            MathOperator::Times if count >= 2 => self.chain(MULTIPLICATIVE, "*", arguments, depth),
            MathOperator::And if count >= 2 => self.chain(BOOLEAN, "&&", arguments, depth),
            MathOperator::Or if count >= 2 => self.chain(BOOLEAN, "||", arguments, depth),
            // One operand: the call form, which libSBML reads as the same `apply`.
            MathOperator::And if count == 1 => self.call("and", arguments, depth),
            MathOperator::Or if count == 1 => self.call("or", arguments, depth),
            MathOperator::Xor if count >= 1 => self.call("xor", arguments, depth),
            MathOperator::Implies if count == 2 => self.call("implies", arguments, depth),
            MathOperator::Factorial if count == 1 => self.call("factorial", arguments, depth),
            MathOperator::Minus if count == 1 => {
                // The operand binds tighter than a power, so `-(x ^ 2)` and `-(-x)` say their
                // grouping. A number operand is always parenthesised: `-2` would read back as
                // the negative literal, while `-(2)` is the minus applied to 2.
                self.out.push('-');
                if matches!(arguments[0], MathNode::Cn(_)) {
                    self.out.push('(');
                    self.emit(&arguments[0], depth + 1);
                    self.out.push(')');
                } else {
                    self.expression(&arguments[0], POWER + 1, depth + 1);
                }
            }
            MathOperator::Minus if count == 2 => {
                self.binary(ADDITIVE, ADDITIVE + 1, "-", arguments, depth);
            }
            MathOperator::Divide if count == 2 => {
                self.binary(MULTIPLICATIVE, MULTIPLICATIVE + 1, "/", arguments, depth);
            }
            MathOperator::Power if count == 2 => {
                self.binary(POWER + 1, POWER + 1, "^", arguments, depth);
            }
            MathOperator::Eq if count == 2 => self.comparison("==", arguments, depth),
            MathOperator::Neq if count == 2 => self.comparison("!=", arguments, depth),
            MathOperator::Lt if count == 2 => self.comparison("<", arguments, depth),
            MathOperator::Leq if count == 2 => self.comparison("<=", arguments, depth),
            MathOperator::Gt if count == 2 => self.comparison(">", arguments, depth),
            MathOperator::Geq if count == 2 => self.comparison(">=", arguments, depth),
            // A `log` without a `logbase` is the base-10 logarithm; `log10` says so whatever the
            // reader's default for a one-argument `log` is.
            MathOperator::Log if count == 1 => self.call("log10", arguments, depth),
            MathOperator::Log if count == 2 && arguments[0].kind() == MathNodeKind::Logbase => {
                self.call_with_base("log", &arguments[0], &arguments[1], depth);
            }
            // A `root` without a `degree` is the square root.
            MathOperator::Root if count == 1 => self.call("sqrt", arguments, depth),
            MathOperator::Root if count == 2 => {
                if arguments[0].kind() == MathNodeKind::Degree {
                    self.call_with_base("root", &arguments[0], &arguments[1], depth);
                } else {
                    self.opaque();
                }
            }
            MathOperator::Min if count >= 1 => self.call("min", arguments, depth),
            MathOperator::Max if count >= 1 => self.call("max", arguments, depth),
            MathOperator::Quotient if count == 2 => self.call("quotient", arguments, depth),
            MathOperator::Rem if count == 2 => self.call("rem", arguments, depth),
            // The call forms of the unary functions: `abs`, `exp`, `ln`, `not`, the
            // trigonometric family and `ceiling`/`floor`.
            operator if count == 1 && is_call_form(operator) => {
                self.call(operator.name(), arguments, depth);
            }
            _ => self.opaque(),
        }
    }

    /// Writes a call-form application: `name(arg, …)`.
    fn call(&mut self, name: &str, arguments: &[MathNode], depth: usize) {
        self.out.push_str(name);
        self.out.push('(');
        for (index, argument) in arguments.iter().enumerate() {
            if index > 0 {
                self.out.push_str(", ");
            }
            self.expression(argument, LOOSEST, depth + 1);
        }
        self.out.push(')');
    }

    /// Writes `log(base, x)` / `root(degree, x)`: the special argument is the content of the
    /// `logbase`/`degree` element, which carries no text of its own.
    fn call_with_base(&mut self, name: &str, base: &MathNode, argument: &MathNode, depth: usize) {
        let inner = base.raw_children();
        let base_text = self.capture(|printer| {
            if inner.len() == 1 {
                printer.expression_of(&inner[0], depth + 1);
            }
        });
        if base_text.is_empty() {
            // The element holds something other than its one expression.
            self.opaque();
            return;
        }
        self.out.push_str(name);
        self.out.push('(');
        self.out.push_str(&base_text);
        self.out.push_str(", ");
        self.expression(argument, LOOSEST, depth + 1);
        self.out.push(')');
    }

    /// Writes a flat chain: the operands of an n-ary operator, joined by the word or symbol.
    ///
    /// Every operand has to bind tighter than the chain itself, so an operand that is the same
    /// operator nested (or one of the same level) carries parentheses — which is what keeps the
    /// parser's flat reading of a chain from swallowing a nested one.
    fn chain(&mut self, level: u8, symbol: &str, arguments: &[MathNode], depth: usize) {
        for (index, argument) in arguments.iter().enumerate() {
            if index > 0 {
                self.out.push(' ');
                self.out.push_str(symbol);
                self.out.push(' ');
            }
            self.expression(argument, level + 1, depth + 1);
        }
    }

    /// Writes a binary application, `left symbol right`, each operand at the level it has to
    /// bind at (a left-associative operator takes its own level on the left).
    fn binary(&mut self, left: u8, right: u8, symbol: &str, arguments: &[MathNode], depth: usize) {
        self.expression(&arguments[0], left, depth + 1);
        self.out.push(' ');
        self.out.push_str(symbol);
        self.out.push(' ');
        self.expression(&arguments[1], right, depth + 1);
    }

    /// Writes a comparison. Comparisons do not chain, so an operand that is one carries
    /// parentheses: `(a < b) == true`.
    fn comparison(&mut self, symbol: &str, arguments: &[MathNode], depth: usize) {
        self.binary(RELATIONAL + 1, RELATIONAL + 1, symbol, arguments, depth);
    }

    /// Writes a `lambda`: the bound variables, then the body.
    ///
    /// A `bvar` that is not exactly one plain `ci`, a second expression after the body, or a
    /// child outside the subset leaves the `lambda` without a text form, and the whole element
    /// prints as the marker.
    fn lambda(&mut self, lambda: &Lambda, depth: usize) {
        let mut names: Vec<String> = Vec::new();
        let mut body: Option<MathNode> = None;
        for child in lambda.xml_element().child_elements() {
            match MathNode::try_from_element(child) {
                Some(MathNode::BVar(bvar)) => {
                    let inner = bvar.xml_element().child_elements();
                    let ci = match inner
                        .first()
                        .and_then(|it| MathNode::try_from_element(it.clone()))
                    {
                        Some(MathNode::Ci(ci)) if inner.len() == 1 => ci,
                        _ => {
                            self.opaque();
                            return;
                        }
                    };
                    if bvar.xml_element().attributes().is_empty()
                        && lexical::is_identifier(&ci.symbol())
                        && !lexical::is_reserved(&ci.symbol())
                        && ci.xml_element().attributes().is_empty()
                        && ci.xml_element().child_elements().is_empty()
                    {
                        names.push(ci.symbol());
                    } else {
                        self.opaque();
                        return;
                    }
                }
                Some(node) if body.is_none() => body = Some(node),
                _ => {
                    self.opaque();
                    return;
                }
            }
        }
        let Some(body) = body else {
            self.opaque();
            return;
        };
        self.out.push_str("lambda(");
        for (index, name) in names.iter().enumerate() {
            if index > 0 {
                self.out.push_str(", ");
            }
            self.out.push_str(name);
        }
        if !names.is_empty() {
            self.out.push_str(", ");
        }
        self.expression(&body, LOOSEST, depth + 1);
        self.out.push(')');
    }

    /// Writes a `piecewise`: the `value, condition` pairs, then the `otherwise` value as the odd
    /// last argument, as libSBML writes it.
    ///
    /// A `piece` without exactly its two children, an `otherwise` with the wrong content, a
    /// second `otherwise`, or a child outside the subset leaves the element without a text form,
    /// and the whole `piecewise` prints as the marker.
    fn piecewise(&mut self, piecewise: &Piecewise, depth: usize) {
        let mut segments: Vec<String> = Vec::new();
        let mut otherwise_seen = false;
        for child in piecewise.xml_element().child_elements() {
            match MathNode::try_from_element(child) {
                Some(MathNode::Piece(piece)) if !otherwise_seen => {
                    let inner = piece.xml_element().child_elements();
                    if inner.len() != 2 {
                        self.opaque();
                        return;
                    }
                    let value = self.capture(|printer| printer.expression_of(&inner[0], depth + 1));
                    let condition =
                        self.capture(|printer| printer.expression_of(&inner[1], depth + 1));
                    if value.is_empty() || condition.is_empty() {
                        self.opaque();
                        return;
                    }
                    segments.push(format!("{value}, {condition}"));
                }
                Some(MathNode::Otherwise(otherwise)) if !otherwise_seen => {
                    otherwise_seen = true;
                    let inner = otherwise.xml_element().child_elements();
                    if inner.len() != 1 {
                        self.opaque();
                        return;
                    }
                    let value = self.capture(|printer| printer.expression_of(&inner[0], depth + 1));
                    if value.is_empty() {
                        self.opaque();
                        return;
                    }
                    segments.push(value);
                }
                _ => {
                    self.opaque();
                    return;
                }
            }
        }
        if segments.is_empty() {
            self.opaque();
            return;
        }
        self.out.push_str("piecewise(");
        for (index, segment) in segments.iter().enumerate() {
            if index > 0 {
                self.out.push_str(", ");
            }
            self.out.push_str(segment);
        }
        self.out.push(')');
    }

    /// Writes `raw` as an operand of the loosest level into the current output, writing nothing
    /// when the element is outside the subset (the caller reads the empty output as the refusal).
    fn expression_of(&mut self, raw: &XmlElement, depth: usize) {
        if let Some(node) = MathNode::try_from_element(raw.clone()) {
            self.expression(&node, LOOSEST, depth);
        }
    }

    /// Runs `emit` with a fresh output buffer and answers what it wrote, leaving the output
    /// that was there before in place.
    fn capture(&mut self, emit: impl FnOnce(&mut Self)) -> String {
        let saved = std::mem::take(&mut self.out);
        emit(self);
        std::mem::replace(&mut self.out, saved)
    }
}

/// The payload token of a one-token number matches the pattern of its declared type.
fn payload_matches(number_type: CnType, payload: &str) -> bool {
    match number_type {
        CnType::Integer => lexical::is_integer(payload.trim()),
        CnType::Real => lexical::is_real(payload.trim()),
        CnType::Rational | CnType::ENotation => false,
    }
}

/// `true` for the operators whose call form takes exactly one argument and prints under the
/// element name: `abs`, the trigonometric family, `exp`, `ln`, `not`, `ceiling`, `floor`.
/// (`factorial`, `sqrt` and `log10` are one-argument call forms too, printed by name above.)
fn is_call_form(operator: MathOperator) -> bool {
    matches!(
        operator,
        MathOperator::Abs
            | MathOperator::Arccos
            | MathOperator::Arccosh
            | MathOperator::Arccot
            | MathOperator::Arccoth
            | MathOperator::Arccsc
            | MathOperator::Arccsch
            | MathOperator::Arcsec
            | MathOperator::Arcsech
            | MathOperator::Arcsin
            | MathOperator::Arcsinh
            | MathOperator::Arctan
            | MathOperator::Arctanh
            | MathOperator::Ceiling
            | MathOperator::Cos
            | MathOperator::Cosh
            | MathOperator::Cot
            | MathOperator::Coth
            | MathOperator::Csc
            | MathOperator::Csch
            | MathOperator::Exp
            | MathOperator::Floor
            | MathOperator::Ln
            | MathOperator::Not
            | MathOperator::Sec
            | MathOperator::Sech
            | MathOperator::Sin
            | MathOperator::Sinh
            | MathOperator::Tan
            | MathOperator::Tanh
    )
}
