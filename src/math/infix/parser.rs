//! The parser: text in the libSBML Level 3 formula subset as a formula node.
//!
//! See the [`crate::math::infix`] module page for the grammar and the error model; this file is
//! the half of the layer that answers "what tree does this text denote?".
//!
//! # The shape of the answer
//!
//! [`parse`] builds a detached [`MathNode`] tree in the document the caller passes (the tree
//! enters a document when the caller attaches it, exactly like the construction helpers of
//! [`MathNode`]); on failure it answers with the syntax errors, each
//! carrying the byte span it was found at, so an editor can underline it. An identifier the
//! model does not declare is *not* a syntax error — the validation layer reports unknown
//! identifiers — so a successful parse says nothing about the formula being valid SBML.
//!
//! The parser never panics: arbitrary input (token soup, truncated expressions, unbalanced
//! parentheses) produces error results with spans, and input that nests deeper than
//! [`MAX_DOCUMENT_DEPTH`] is refused instead of overflowing the stack.

use crate::math::infix::lexical;
use crate::math::{Cn, CnType, MathConstant, MathNode, MathOperator, MathSymbol};
use crate::xml::{Document, OptionalXmlProperty, SbmlObject};
use crate::MAX_DOCUMENT_DEPTH;
use std::fmt::{Display, Formatter};

/// One syntax error, at the byte span it was found at.
///
/// The spans are byte offsets into the input text (UTF-8), which is what an editor that maps the
/// text to its own offset space needs; [`InfixError::end`] is exclusive, so an empty span at the
/// end of the input points just past the last character.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InfixError {
    start: usize,
    end: usize,
    message: String,
}

impl InfixError {
    /// The first byte of the span the error was found at.
    pub fn start(&self) -> usize {
        self.start
    }

    /// The byte just past the last byte of the span (exclusive).
    pub fn end(&self) -> usize {
        self.end
    }

    /// What is wrong, in one sentence.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl Display for InfixError {
    /// Writes the message with its span.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} (at bytes {}..{})",
            self.message, self.start, self.end
        )
    }
}

/// Parses `text` as a formula of the subset, building the tree in `document`.
///
/// The answer is the single expression the text denotes, as a detached [`MathNode`] in
/// `document`; the caller attaches it to a formula (or to an object's formula site) with the
/// accessors of [`Math`](crate::math::Math).
///
/// On failure the answer is every error the parse found — in this version, the first fatal one,
/// each with its [byte span](InfixError) — and no tree. Unknown identifiers are not errors:
/// the parser builds a `ci` for every identifier the grammar permits, and the validation layer
/// reports the ones the model does not declare.
///
/// ```rust
/// use biodivine_lib_sbml::math::infix;
/// use biodivine_lib_sbml::xml::Document;
///
/// let document = Document::parse_string("<?xml version=\"1.0\"?><probe/>")
///     .expect("A well-formed document.");
/// let node = infix::parse(&document, "k1 * S1 + 2").expect("The text is a formula.");
/// // The tree is detached, like every node the construction helpers build; attaching it is
/// // the caller's step, and printing it back gives the text.
/// assert_eq!(infix::print(&node).text(), "k1 * S1 + 2");
/// ```
pub fn parse(document: &Document, text: &str) -> Result<MathNode, Vec<InfixError>> {
    let tokens = match tokenize(text) {
        Ok(tokens) => tokens,
        Err(error) => return Err(vec![error]),
    };
    let parser = Parser {
        document,
        text,
        tokens,
        position: 0,
        depth: 0,
    };
    parser.run()
}

/// The token kinds of the subset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A number literal: integer, decimal or e-notation, as the tokenizer grouped it.
    Number,
    /// An identifier or a reserved word: `[A-Za-z_][A-Za-z0-9_]*`.
    Ident,
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    /// The prefix `!` of `not`.
    Bang,
    LParen,
    RParen,
    Comma,
    /// `&&`, the `and` chain.
    AndAnd,
    /// `||`, the `or` chain.
    OrOr,
    /// `==`.
    Eq,
    /// `!=`.
    Neq,
    Lt,
    Leq,
    Gt,
    Geq,
}

impl Kind {
    /// The spelling of the token for an error message, when it has one.
    fn spelling(self) -> Option<&'static str> {
        match self {
            Kind::Number => Some("a number"),
            Kind::Ident => None, // The text carries the word.
            Kind::Plus => Some("+"),
            Kind::Minus => Some("-"),
            Kind::Star => Some("*"),
            Kind::Slash => Some("/"),
            Kind::Caret => Some("^"),
            Kind::Bang => Some("!"),
            Kind::LParen => Some("("),
            Kind::RParen => Some(")"),
            Kind::Comma => Some(","),
            Kind::AndAnd => Some("&&"),
            Kind::OrOr => Some("||"),
            Kind::Eq => Some("=="),
            Kind::Neq => Some("!="),
            Kind::Lt => Some("<"),
            Kind::Leq => Some("<="),
            Kind::Gt => Some(">"),
            Kind::Geq => Some(">="),
        }
    }
}

/// One token, with the span it covers in the input text.
#[derive(Clone, Copy, Debug)]
struct Token<'a> {
    kind: Kind,
    start: usize,
    end: usize,
    text: &'a str,
}

/// Splits `text` into tokens.
///
/// An input character the syntax does not know answers an error at its span; the parse does not
/// run on a text it cannot read to the end.
fn tokenize(text: &str) -> Result<Vec<Token<'_>>, InfixError> {
    let mut tokens: Vec<Token<'_>> = Vec::new();
    let bytes = text.as_bytes();
    let mut position = 0;
    while position < bytes.len() {
        let byte = bytes[position];
        if byte.is_ascii_whitespace() {
            position += 1;
            continue;
        }
        let (kind, end) = if byte.is_ascii_digit()
            || (byte == b'.'
                && bytes
                    .get(position + 1)
                    .is_some_and(|it| it.is_ascii_digit()))
        {
            scan_number(text, position)?
        } else if byte.is_ascii_alphabetic() || byte == b'_' {
            let mut end = position + 1;
            while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
                end += 1;
            }
            (Kind::Ident, end)
        } else {
            let (kind, width) = match byte {
                b'+' => (Kind::Plus, 1),
                b'-' => (Kind::Minus, 1),
                b'*' => (Kind::Star, 1),
                b'/' => (Kind::Slash, 1),
                b'^' => (Kind::Caret, 1),
                b'!' => match bytes.get(position + 1) {
                    Some(b'=') => (Kind::Neq, 2),
                    _ => (Kind::Bang, 1),
                },
                b'(' => (Kind::LParen, 1),
                b')' => (Kind::RParen, 1),
                b',' => (Kind::Comma, 1),
                b'=' => match bytes.get(position + 1) {
                    Some(b'=') => (Kind::Eq, 2),
                    _ => return Err(misspelled(position, 1, "=", "==")),
                },
                b'&' => match bytes.get(position + 1) {
                    Some(b'&') => (Kind::AndAnd, 2),
                    _ => return Err(misspelled(position, 1, "&", "&&")),
                },
                b'|' => match bytes.get(position + 1) {
                    Some(b'|') => (Kind::OrOr, 2),
                    _ => return Err(misspelled(position, 1, "|", "||")),
                },
                b'<' => match bytes.get(position + 1) {
                    Some(b'=') => (Kind::Leq, 2),
                    Some(b'>') => return Err(misspelled(position, 2, "<>", "!=")),
                    _ => (Kind::Lt, 1),
                },
                b'>' => match bytes.get(position + 1) {
                    Some(b'=') => (Kind::Geq, 2),
                    _ => (Kind::Gt, 1),
                },
                _ => {
                    let character = text[position..]
                        .chars()
                        .next()
                        .expect("a byte is a character");
                    return Err(InfixError {
                        start: position,
                        end: position + character.len_utf8(),
                        message: format!("the syntax does not know the character '{character}'"),
                    });
                }
            };
            (kind, position + width)
        };
        tokens.push(Token {
            kind,
            start: position,
            end,
            text: &text[position..end],
        });
        position = end;
    }
    Ok(tokens)
}

/// The error for an operator spelling of another formula syntax that libSBML does not read (`=`
/// for equality, `<>` for inequality, a single `&` or `|`), naming the spelling it does read.
fn misspelled(start: usize, width: usize, found: &str, spelling: &str) -> InfixError {
    InfixError {
        start,
        end: start + width,
        message: format!("`{found}` is not an operator of the syntax; write `{spelling}`"),
    }
}

/// Scans the number literal that starts at `start`, including the e-notation exponent when the
/// characters after the mantissa form one (`e`, `E`, an optional sign, digits).
///
/// A letter that follows the mantissa without forming an exponent is *not* part of the number:
/// `2 e5` is a number and an identifier (which the grammar reads as units), while `2e5` is one
/// e-notation literal.
fn scan_number(text: &str, start: usize) -> Result<(Kind, usize), InfixError> {
    let bytes = text.as_bytes();
    let mut position = start;
    while position < bytes.len() && bytes[position].is_ascii_digit() {
        position += 1;
    }
    if position < bytes.len() && bytes[position] == b'.' {
        position += 1;
        while position < bytes.len() && bytes[position].is_ascii_digit() {
            position += 1;
        }
    }
    // The e-notation exponent: `e` or `E`, an optional sign, at least one digit.
    let mut lookahead = position;
    if lookahead < bytes.len() && (bytes[lookahead] == b'e' || bytes[lookahead] == b'E') {
        lookahead += 1;
        if lookahead < bytes.len() && (bytes[lookahead] == b'+' || bytes[lookahead] == b'-') {
            lookahead += 1;
        }
        if lookahead < bytes.len() && bytes[lookahead].is_ascii_digit() {
            while lookahead < bytes.len() && bytes[lookahead].is_ascii_digit() {
                lookahead += 1;
            }
            position = lookahead;
        }
    }
    Ok((Kind::Number, position))
}

/// The parser state: the document the tree is built in, the tokens, and the reading position.
struct Parser<'a, 'b> {
    document: &'b Document,
    text: &'a str,
    tokens: Vec<Token<'a>>,
    position: usize,
    depth: usize,
}

impl<'a, 'b> Parser<'a, 'b> {
    /// Reads one expression and requires the end of the input after it.
    fn run(mut self) -> Result<MathNode, Vec<InfixError>> {
        let node = self.expression()?;
        if let Some(token) = self.peek_token() {
            return Err(vec![self.unexpected(token)]);
        }
        Ok(node)
    }

    /// The token at the reading position, or `None` at the end of the input.
    fn peek_token(&self) -> Option<Token<'a>> {
        self.tokens.get(self.position).copied()
    }

    /// The kind of the token at the reading position, for the lookahead decisions.
    fn peek(&self) -> Option<Kind> {
        self.peek_token().map(|it| it.kind)
    }

    /// The word of the identifier token at the reading position, when it is one.
    fn peek_word(&self) -> Option<&'a str> {
        match self.peek_token() {
            Some(token) if token.kind == Kind::Ident => Some(token.text),
            _ => None,
        }
    }

    /// Consumes the token at the reading position.
    fn advance(&mut self) -> Token<'a> {
        let token = self
            .tokens
            .get(self.position)
            .copied()
            .expect("the caller only advances past a token it peeked at");
        self.position += 1;
        token
    }

    /// Consumes the token at the reading position when it has the given kind.
    fn eat(&mut self, kind: Kind) -> bool {
        if self.peek() == Some(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    /// The error for the token at the reading position: what was expected is the caller's, so
    /// the message names what was found.
    fn unexpected(&self, token: Token<'a>) -> InfixError {
        let found = match token.kind.spelling() {
            Some(spelling) => spelling.to_string(),
            None => format!("the identifier `{}`", token.text),
        };
        InfixError {
            start: token.start,
            end: token.end,
            message: format!("unexpected {found}"),
        }
    }

    /// The error at the end of the input.
    fn unexpected_end(&self, expected: &str) -> InfixError {
        InfixError {
            start: self.text.len(),
            end: self.text.len(),
            message: format!("expected {expected}, found the end of the formula"),
        }
    }

    /// Consumes the token at the reading position when it has the given kind, or answers the
    /// error that names what was expected.
    fn expect(&mut self, kind: Kind, what: &str) -> Result<Token<'a>, Vec<InfixError>> {
        if self.eat(kind) {
            Ok(self
                .tokens
                .get(self.position.saturating_sub(1))
                .copied()
                .expect("the token was just consumed"))
        } else {
            Err(vec![match self.peek_token() {
                Some(token) => self.unexpected(token),
                None => self.unexpected_end(what),
            }])
        }
    }

    /// Runs `read` one level of nesting deeper, refusing input that nests deeper than the crate's
    /// document depth limit (a recursion guard: the parser is recursive descent). The level is
    /// given back when `read` returns, so the limit counts nesting, not the length of the input.
    fn nested<T>(
        &mut self,
        read: impl FnOnce(&mut Self) -> Result<T, Vec<InfixError>>,
    ) -> Result<T, Vec<InfixError>> {
        self.enter().map_err(|it| vec![it])?;
        let result = read(self);
        self.depth -= 1;
        result
    }

    /// Records one level of nesting; [`Parser::nested`] is the only caller, and it gives the
    /// level back.
    fn enter(&mut self) -> Result<(), InfixError> {
        self.depth += 1;
        if self.depth > MAX_DOCUMENT_DEPTH {
            self.depth -= 1;
            return Err(InfixError {
                start: self.text.len(),
                end: self.text.len(),
                message: format!(
                    "the expression nests deeper than the {} levels of a document this crate \
                     accepts",
                    MAX_DOCUMENT_DEPTH
                ),
            });
        }
        Ok(())
    }

    /// A whole expression: the loosest level of the precedence ladder.
    fn expression(&mut self) -> Result<MathNode, Vec<InfixError>> {
        self.nested(|parser| parser.boolean())
    }

    /// The `&&`/`||` level: one precedence, left-associative, and a run of one operator is a flat
    /// chain (`a && b || c` is `or(and(a, b), c)`, as libSBML reads it).
    fn boolean(&mut self) -> Result<MathNode, Vec<InfixError>> {
        let mut accumulator = self.relational()?;
        let mut flat: Option<MathOperator> = None;
        loop {
            let operator = match self.peek() {
                Some(Kind::AndAnd) => MathOperator::And,
                Some(Kind::OrOr) => MathOperator::Or,
                _ => break,
            };
            self.advance();
            let right = self.relational()?;
            accumulator = self.extend(accumulator, &mut flat, operator, right);
        }
        Ok(accumulator)
    }

    /// Appends `right` to the accumulator: an operand of the same flat operator extends the
    /// chain node built here, anything else wraps it in a binary application.
    ///
    /// `flat` is the chain state of the level being read: `None` unless the accumulator *is* the
    /// chain node this level built (a parenthesised group that happens to hold the same operator
    /// is not — its shape is fixed by its parentheses).
    fn extend(
        &self,
        accumulator: MathNode,
        flat: &mut Option<MathOperator>,
        operator: MathOperator,
        right: MathNode,
    ) -> MathNode {
        if *flat == Some(operator) {
            accumulator.push(right);
            accumulator
        } else {
            *flat = Some(operator);
            MathNode::apply(self.document.clone(), operator, [accumulator, right])
        }
    }

    /// The relational level: one comparison, non-associative. `a < b < c` is refused rather than
    /// guessed: libSBML reads it as one n-ary comparison, other syntaxes as a nested one.
    fn relational(&mut self) -> Result<MathNode, Vec<InfixError>> {
        let left = self.additive()?;
        let Some(operator) = self.peek().and_then(relational_operator) else {
            return Ok(left);
        };
        self.advance();
        let right = self.additive()?;
        if let Some(token) = self.peek_token() {
            if relational_operator(token.kind).is_some() {
                return Err(vec![InfixError {
                    start: token.start,
                    end: token.end,
                    message: "comparisons do not chain; parenthesize one of them".to_string(),
                }]);
            }
        }
        Ok(MathNode::apply(
            self.document.clone(),
            operator,
            [left, right],
        ))
    }

    /// The `+`/`-` level: `+` extends a flat chain, `-` wraps in a binary application.
    fn additive(&mut self) -> Result<MathNode, Vec<InfixError>> {
        let mut accumulator = self.multiplicative()?;
        let mut flat = false;
        loop {
            let operator = match self.peek() {
                Some(Kind::Plus) => MathOperator::Plus,
                Some(Kind::Minus) => MathOperator::Minus,
                _ => break,
            };
            self.advance();
            let right = self.multiplicative()?;
            if operator == MathOperator::Plus && flat {
                accumulator.push(right);
            } else {
                accumulator =
                    MathNode::apply(self.document.clone(), operator, [accumulator, right]);
                flat = operator == MathOperator::Plus;
            }
        }
        Ok(accumulator)
    }

    /// The `*`/`/` level: `*` extends a flat chain, `/` wraps in a binary application.
    fn multiplicative(&mut self) -> Result<MathNode, Vec<InfixError>> {
        let mut accumulator = self.unary()?;
        let mut flat = false;
        loop {
            let operator = match self.peek() {
                Some(Kind::Star) => MathOperator::Times,
                Some(Kind::Slash) => MathOperator::Divide,
                _ => break,
            };
            self.advance();
            let right = self.unary()?;
            if operator == MathOperator::Times && flat {
                accumulator.push(right);
            } else {
                accumulator =
                    MathNode::apply(self.document.clone(), operator, [accumulator, right]);
                flat = operator == MathOperator::Times;
            }
        }
        Ok(accumulator)
    }

    /// The unary level: `-` and the `!` of `not` bind tighter than `*` and looser than `^`.
    fn unary(&mut self) -> Result<MathNode, Vec<InfixError>> {
        // The guard here as well as in `expression`: a chain of prefixes recurses without
        // passing through the binary levels.
        self.nested(|parser| {
            if let Some(node) = parser.prefix(Self::unary)? {
                return Ok(node);
            }
            parser.power()
        })
    }

    /// A prefix operator at the reading position, applied to the operand `operand` reads, or
    /// `None` when there is none.
    ///
    /// A `-` directly before a number literal is the sign of the number (`-2` is the `cn` `-2`,
    /// as libSBML reads it) unless the number is the base of a `^`: `-2 ^ 2` is `-(2 ^ 2)`.
    fn prefix(
        &mut self,
        operand: fn(&mut Self) -> Result<MathNode, Vec<InfixError>>,
    ) -> Result<Option<MathNode>, Vec<InfixError>> {
        match self.peek() {
            Some(Kind::Minus) => {
                self.advance();
                if self.signed_number_follows() {
                    return self.number(true).map(Some);
                }
                let node = operand(self)?;
                Ok(Some(MathNode::apply(
                    self.document.clone(),
                    MathOperator::Minus,
                    [node],
                )))
            }
            Some(Kind::Bang) => {
                self.advance();
                let node = operand(self)?;
                Ok(Some(MathNode::apply(
                    self.document.clone(),
                    MathOperator::Not,
                    [node],
                )))
            }
            _ => Ok(None),
        }
    }

    /// Whether the token at the reading position is a number literal that a `-` just consumed
    /// signs: a number (with its units word, if any) that is not the base of a `^`.
    fn signed_number_follows(&self) -> bool {
        if self.peek() != Some(Kind::Number) {
            return false;
        }
        let mut next = self.position + 1;
        if let Some(token) = self.tokens.get(next) {
            if token.kind == Kind::Ident && !lexical::is_reserved(token.text) {
                next += 1;
            }
        }
        self.tokens.get(next).map(|it| it.kind) != Some(Kind::Caret)
    }

    /// The `^` level. The exponent may carry prefixes (`x ^ -2`), and a second `^` is refused:
    /// libSBML and MathML-oriented tools disagree about how `a ^ b ^ c` groups, so the text has
    /// to say it with parentheses.
    fn power(&mut self) -> Result<MathNode, Vec<InfixError>> {
        let base = self.primary()?;
        if !self.eat(Kind::Caret) {
            return Ok(base);
        }
        let exponent = self.exponent()?;
        if let Some(token) = self.peek_token() {
            if token.kind == Kind::Caret {
                return Err(vec![InfixError {
                    start: token.start,
                    end: token.end,
                    message: "`^` does not chain; write `a ^ (b ^ c)` or `(a ^ b) ^ c`"
                        .to_string(),
                }]);
            }
        }
        Ok(MathNode::apply(
            self.document.clone(),
            MathOperator::Power,
            [base, exponent],
        ))
    }

    /// The exponent of a `^`: prefixes, then an atom.
    fn exponent(&mut self) -> Result<MathNode, Vec<InfixError>> {
        self.nested(|parser| {
            if let Some(node) = parser.prefix(Self::exponent)? {
                return Ok(node);
            }
            parser.primary()
        })
    }

    /// The atom level: a parenthesised expression, a number, or an identifier in one of its
    /// syntactic roles.
    fn primary(&mut self) -> Result<MathNode, Vec<InfixError>> {
        match self.peek() {
            Some(Kind::LParen) => {
                self.advance();
                let inner = self.expression()?;
                self.expect(Kind::RParen, "`)`")?;
                Ok(inner)
            }
            Some(Kind::Number) => self.number(false),
            Some(Kind::Ident) => self.ident(),
            _ => Err(vec![match self.peek_token() {
                Some(token) => self.unexpected(token),
                None => self.unexpected_end("an expression"),
            }]),
        }
    }

    /// A number literal, negated when a `-` signed it, with the units word the grammar allows
    /// after it.
    fn number(&mut self, negative: bool) -> Result<MathNode, Vec<InfixError>> {
        let token = self.advance();
        let text = token.text;
        let sign = if negative { "-" } else { "" };
        let node = if let Some((mantissa, exponent)) = split_exponent(text) {
            self.e_notation(&format!("{sign}{mantissa}"), exponent)
        } else if lexical::is_integer(text) {
            self.one_token_number(CnType::Integer, &format!("{sign}{text}"))
        } else if lexical::is_real(text) {
            // A missing `type` attribute means `real` (prose Section 3.4.2); the parser writes
            // the type anyway, which is the same number.
            self.one_token_number(CnType::Real, &format!("{sign}{text}"))
        } else {
            return Err(vec![InfixError {
                start: token.start,
                end: token.end,
                message: format!("`{text}` is not a number of the syntax"),
            }]);
        };
        // The units word: a single plain identifier after a number is its `sbml:units` (the L3
        // syntax writes `3 mole`); a reserved word is syntax, not units.
        if let Some(word) = self.peek_word() {
            if !lexical::is_reserved(word) {
                let units = self.advance().text.to_string();
                let cn = Cn::try_from_element(node.xml_element().clone())
                    .expect("the number builder made a `cn`");
                cn.units().set(Some(&units));
            }
        }
        Ok(node)
    }

    /// A one-token `cn` of the given type.
    fn one_token_number(&self, number_type: CnType, payload: &str) -> MathNode {
        let node = MathNode::cn(self.document.clone(), payload);
        let cn = Cn::try_from_element(node.xml_element().clone())
            .expect("the number builder made a `cn`");
        cn.type_().set_some(&number_type);
        node
    }

    /// An e-notation `cn`: the mantissa, the `sep`, the exponent.
    fn e_notation(&self, mantissa: &str, exponent: &str) -> MathNode {
        let node = MathNode::cn(self.document.clone(), mantissa);
        let cn = Cn::try_from_element(node.xml_element().clone())
            .expect("the number builder made a `cn`");
        cn.type_().set_some(&CnType::ENotation);
        node.push(MathNode::sep(self.document.clone()));
        let document = self.document.clone();
        let text = document
            .create_text(exponent)
            .expect("A number is valid XML text.");
        node.xml_element().element().append_child(text);
        node
    }

    /// An identifier in one of its syntactic roles: a reserved word does its job, and anything
    /// else is a `ci` — a function call when a `(` follows, an identifier reference otherwise.
    fn ident(&mut self) -> Result<MathNode, Vec<InfixError>> {
        let token = self.advance();
        let word = token.text;
        match word {
            "and" => self.arguments_at_least_one(MathOperator::And),
            "or" => self.arguments_at_least_one(MathOperator::Or),
            "xor" => self.arguments_at_least_one(MathOperator::Xor),
            "implies" => self.arguments_exact(MathOperator::Implies, 2),
            "factorial" => self.arguments_exact(MathOperator::Factorial, 1),
            "sqrt" => self.arguments_exact(MathOperator::Root, 1),
            "log10" => self.arguments_exact(MathOperator::Log, 1),
            "true" => Ok(MathConstant::True.node(self.document.clone())),
            "false" => Ok(MathConstant::False.node(self.document.clone())),
            "pi" => Ok(MathConstant::Pi.node(self.document.clone())),
            "exponentiale" => Ok(MathConstant::ExponentialE.node(self.document.clone())),
            "INF" => Ok(MathConstant::Infinity.node(self.document.clone())),
            "NaN" => Ok(MathConstant::NotANumber.node(self.document.clone())),
            "time" => Ok(MathNode::csymbol(
                self.document.clone(),
                MathSymbol::Time,
                "time",
            )),
            "avogadro" => Ok(MathNode::csymbol(
                self.document.clone(),
                MathSymbol::Avogadro,
                "avogadro",
            )),
            "rateOf" | "delay" => {
                // `rateOf(S)` takes the species, `delay(x, t)` the expression and the delay.
                let (symbol, count) = if word == "rateOf" {
                    (MathSymbol::RateOf, 1)
                } else {
                    (MathSymbol::Delay, 2)
                };
                self.expect(Kind::LParen, "`(` after the symbol")?;
                let arguments = self.argument_list()?;
                self.expect(Kind::RParen, "`)`")?;
                if arguments.len() != count {
                    return Err(vec![InfixError {
                        start: self.text.len(),
                        end: self.text.len(),
                        message: format!(
                            "`{word}` takes {count} arguments, found {}",
                            arguments.len()
                        ),
                    }]);
                }
                let operator = MathNode::csymbol(self.document.clone(), symbol, word);
                Ok(MathNode::apply_with(
                    self.document.clone(),
                    operator,
                    arguments,
                ))
            }
            "piecewise" => self.piecewise(),
            "lambda" => self.lambda(),
            "rational" => self.rational(),
            word if call_form(word).is_some() => {
                // The call forms of the unary family take exactly one argument.
                let operator = call_form(word).expect("just checked");
                self.arguments_exact(operator, 1)
            }
            "log" | "root" => {
                let special = if word == "log" {
                    MathOperator::Log
                } else {
                    MathOperator::Root
                };
                let wrapper = if word == "log" {
                    MathNode::logbase
                } else {
                    MathNode::degree
                };
                self.expect(Kind::LParen, "`(` after the function name")?;
                let first = self.expression()?;
                if self.eat(Kind::Comma) {
                    let second = self.expression()?;
                    self.expect(Kind::RParen, "`)`")?;
                    let base = wrapper(self.document.clone(), first);
                    Ok(MathNode::apply_with(
                        self.document.clone(),
                        special.node(self.document.clone()),
                        [base, second],
                    ))
                } else {
                    self.expect(Kind::RParen, "`)`")?;
                    Ok(MathNode::apply_with(
                        self.document.clone(),
                        special.node(self.document.clone()),
                        [first],
                    ))
                }
            }
            "min" | "max" => {
                let operator = if word == "min" {
                    MathOperator::Min
                } else {
                    MathOperator::Max
                };
                self.arguments_at_least_one(operator)
            }
            "quotient" | "rem" => {
                let operator = if word == "quotient" {
                    MathOperator::Quotient
                } else {
                    MathOperator::Rem
                };
                self.arguments_exact(operator, 2)
            }
            "not" => self.arguments_exact(MathOperator::Not, 1),
            _ => {
                if lexical::is_reserved(word) {
                    // Unreachable while `KEYWORDS` and the arms above list the same words; the
                    // arm keeps the invariant checked at run time instead of by eye.
                    return Err(vec![InfixError {
                        start: token.start,
                        end: token.end,
                        message: format!("`{word}` is reserved by the syntax"),
                    }]);
                }
                if self.peek() == Some(Kind::LParen) {
                    // A call to a `functionDefinition`: the operator is the `ci` itself.
                    self.expect(Kind::LParen, "`(` after the function name")?;
                    let arguments = self.argument_list()?;
                    self.expect(Kind::RParen, "`)`")?;
                    let operator = MathNode::ci(self.document.clone(), word);
                    return Ok(MathNode::apply_with(
                        self.document.clone(),
                        operator,
                        arguments,
                    ));
                }
                Ok(MathNode::ci(self.document.clone(), word))
            }
        }
    }

    /// `min(…)`/`max(…)`: one or more arguments.
    fn arguments_at_least_one(
        &mut self,
        operator: MathOperator,
    ) -> Result<MathNode, Vec<InfixError>> {
        self.expect(Kind::LParen, "`(` after the function name")?;
        let arguments = self.argument_list()?;
        self.expect(Kind::RParen, "`)`")?;
        if arguments.is_empty() {
            return Err(vec![InfixError {
                start: self.text.len(),
                end: self.text.len(),
                message: format!("`{}` needs at least one argument, found 0", operator.name()),
            }]);
        }
        Ok(MathNode::apply(self.document.clone(), operator, arguments))
    }

    /// A call form with an exact argument count: `f(a, b)` of the built-in operators.
    fn arguments_exact(
        &mut self,
        operator: MathOperator,
        count: usize,
    ) -> Result<MathNode, Vec<InfixError>> {
        self.expect(Kind::LParen, "`(` after the function name")?;
        let arguments = self.argument_list()?;
        self.expect(Kind::RParen, "`)`")?;
        if arguments.len() != count {
            return Err(vec![self.wrong_argument_count(
                operator,
                &count.to_string(),
                count,
            )]);
        }
        Ok(MathNode::apply(self.document.clone(), operator, arguments))
    }

    /// The argument-count error, pointing at the end of the input it was reading.
    fn wrong_argument_count(
        &self,
        operator: MathOperator,
        expected: &str,
        found: usize,
    ) -> InfixError {
        InfixError {
            start: self.text.len(),
            end: self.text.len(),
            message: format!(
                "`{}` takes {expected} arguments, found {found}",
                operator.name()
            ),
        }
    }

    /// The comma-separated expressions inside a `(` that is already consumed.
    fn argument_list(&mut self) -> Result<Vec<MathNode>, Vec<InfixError>> {
        let mut arguments = Vec::new();
        if self.peek() == Some(Kind::RParen) {
            return Ok(arguments);
        }
        arguments.push(self.expression()?);
        while self.eat(Kind::Comma) {
            arguments.push(self.expression()?);
        }
        Ok(arguments)
    }

    /// `piecewise(value, condition, …, default)`: value-first pairs, and an odd trailing
    /// argument is the `otherwise` value, as libSBML writes it.
    fn piecewise(&mut self) -> Result<MathNode, Vec<InfixError>> {
        self.expect(Kind::LParen, "`(` after `piecewise`")?;
        let mut arguments = self.argument_list()?;
        self.expect(Kind::RParen, "`)`")?;
        if arguments.is_empty() {
            return Err(vec![InfixError {
                start: self.text.len(),
                end: self.text.len(),
                message: "`piecewise` needs at least one argument".to_string(),
            }]);
        }
        let otherwise = if arguments.len() % 2 == 1 {
            arguments.pop()
        } else {
            None
        };
        let mut pieces: Vec<(MathNode, MathNode)> = Vec::new();
        let mut arguments = arguments.into_iter();
        while let (Some(value), Some(condition)) = (arguments.next(), arguments.next()) {
            pieces.push((value, condition));
        }
        Ok(MathNode::piecewise(
            self.document.clone(),
            pieces,
            otherwise,
        ))
    }

    /// `lambda(x, y, body)`: the leading comma-separated identifiers are the bound variables and
    /// the rest is the body (the last identifier before the `)` is the body when it stands
    /// alone).
    fn lambda(&mut self) -> Result<MathNode, Vec<InfixError>> {
        self.expect(Kind::LParen, "`(` after `lambda`")?;
        let mut names: Vec<&'a str> = Vec::new();
        while let Some(Token {
            kind: Kind::Ident, ..
        }) = self.peek_token()
        {
            // A leading identifier is a bound variable when a comma follows it; the last
            // identifier before the body's operators is the body's first token.
            let comma = self
                .tokens
                .get(self.position + 1)
                .is_some_and(|it| it.kind == Kind::Comma);
            if !comma {
                break;
            }
            names.push(self.advance().text);
            self.advance(); // The comma.
        }
        let body = self.expression()?;
        self.expect(Kind::RParen, "`)`")?;
        let names: Vec<&str> = names;
        Ok(MathNode::lambda(self.document.clone(), &names, body))
    }

    /// `rational(numerator, denominator)`: the two-token number of the subset, in call form.
    /// Either integer may carry a sign.
    fn rational(&mut self) -> Result<MathNode, Vec<InfixError>> {
        self.expect(Kind::LParen, "`(` after `rational`")?;
        let numerator = self.number_token()?;
        self.expect(Kind::Comma, "`,` between numerator and denominator")?;
        let denominator = self.number_token()?;
        let (numerator, denominator) = (numerator.as_str(), denominator.as_str());
        self.expect(Kind::RParen, "`)`")?;
        if !lexical::is_integer(numerator) || !lexical::is_integer(denominator) {
            return Err(vec![InfixError {
                start: self.text.len(),
                end: self.text.len(),
                message: "the arguments of `rational` are integer literals".to_string(),
            }]);
        }
        let node = MathNode::cn(self.document.clone(), numerator);
        let cn = Cn::try_from_element(node.xml_element().clone())
            .expect("the number builder made a `cn`");
        cn.type_().set_some(&CnType::Rational);
        node.push(MathNode::sep(self.document.clone()));
        let document = self.document.clone();
        let text = document
            .create_text(denominator)
            .expect("A number is valid XML text.");
        node.xml_element().element().append_child(text);
        Ok(node)
    }

    /// A bare number token, with an optional `-` sign and without the units word (the arguments
    /// of `rational` carry none).
    fn number_token(&mut self) -> Result<String, Vec<InfixError>> {
        let sign = if self.eat(Kind::Minus) { "-" } else { "" };
        match self.peek() {
            Some(Kind::Number) => Ok(format!("{sign}{}", self.advance().text)),
            _ => Err(vec![match self.peek_token() {
                Some(token) => self.unexpected(token),
                None => self.unexpected_end("a number"),
            }]),
        }
    }
}

/// The comparison a token spells, when it spells one.
fn relational_operator(kind: Kind) -> Option<MathOperator> {
    match kind {
        Kind::Eq => Some(MathOperator::Eq),
        Kind::Neq => Some(MathOperator::Neq),
        Kind::Lt => Some(MathOperator::Lt),
        Kind::Leq => Some(MathOperator::Leq),
        Kind::Gt => Some(MathOperator::Gt),
        Kind::Geq => Some(MathOperator::Geq),
        _ => None,
    }
}

/// Splits an e-notation literal into its mantissa and exponent, or `None` when the text is not
/// e-notation (the tokenizer only groups an exponent when the characters form one).
fn split_exponent(text: &str) -> Option<(&str, &str)> {
    let position = text.find(['e', 'E'])?;
    Some((&text[..position], &text[position + 1..]))
}

/// The built-in operators whose call form takes exactly one argument and is spelled as the
/// element name.
fn call_form(word: &str) -> Option<MathOperator> {
    match word {
        "abs" => Some(MathOperator::Abs),
        "arccos" => Some(MathOperator::Arccos),
        "arccosh" => Some(MathOperator::Arccosh),
        "arccot" => Some(MathOperator::Arccot),
        "arccoth" => Some(MathOperator::Arccoth),
        "arccsc" => Some(MathOperator::Arccsc),
        "arccsch" => Some(MathOperator::Arccsch),
        "arcsec" => Some(MathOperator::Arcsec),
        "arcsech" => Some(MathOperator::Arcsech),
        "arcsin" => Some(MathOperator::Arcsin),
        "arcsinh" => Some(MathOperator::Arcsinh),
        "arctan" => Some(MathOperator::Arctan),
        "arctanh" => Some(MathOperator::Arctanh),
        "ceiling" => Some(MathOperator::Ceiling),
        "cos" => Some(MathOperator::Cos),
        "cosh" => Some(MathOperator::Cosh),
        "cot" => Some(MathOperator::Cot),
        "coth" => Some(MathOperator::Coth),
        "csc" => Some(MathOperator::Csc),
        "csch" => Some(MathOperator::Csch),
        "exp" => Some(MathOperator::Exp),
        "floor" => Some(MathOperator::Floor),
        "ln" => Some(MathOperator::Ln),
        "sec" => Some(MathOperator::Sec),
        "sech" => Some(MathOperator::Sech),
        "sin" => Some(MathOperator::Sin),
        "sinh" => Some(MathOperator::Sinh),
        "tan" => Some(MathOperator::Tan),
        "tanh" => Some(MathOperator::Tanh),
        _ => None,
    }
}
