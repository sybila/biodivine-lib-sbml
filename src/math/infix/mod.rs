//! The formula as text: a printer and a parser for the libSBML Level 3 formula subset.
//!
//! [`crate::math`] is the typed tree of a formula; this module is the *text* of the same
//! formula, in the syntax libSBML calls its Level 3 formula syntax. It answers the two questions
//! a formula editor asks:
//!
//!  * [`print()`] — what does this tree look like as text? ([`PrintedFormula`])
//!  * [`parse`] — what tree does this text denote? (errors with [byte spans](InfixError))
//!
//! The two are a pair: the property test of this module parses the print of every `<math>`
//! element of `test-inputs/` (and of the syntactic test suite, when it is unpacked) and compares
//! the result with the tree it started from, under the documented normalisation below.
//!
//! ## Example
//!
//! ```rust
//! use biodivine_lib_sbml::math::infix;
//! use biodivine_lib_sbml::xml::Document;
//!
//! let document = Document::parse_string("<?xml version=\"1.0\"?><probe/>")
//!     .expect("A well-formed document.");
//! // Value-first pairs, and the odd last argument is the default.
//! let formula = infix::parse(&document, "piecewise(2, k * S > 1 && S != 0, 0)")
//!     .expect("The text is a formula.");
//! let printed = infix::print(&formula);
//! assert!(printed.is_losslessly_editable());
//! assert_eq!(printed.text(), "piecewise(2, k * S > 1 && S != 0, 0)");
//! ```
//!
//! ## The syntax
//!
//! The subset is a **documented strict subset of the libSBML Level 3 formula syntax**: every
//! string the printer emits is spelled the way libSBML's documented L3 formula syntax
//! (`SBML_parseL3Formula`) spells the construct it denotes, and the boundaries below say where
//! the subset stops. **The claim is a design property, not a machine-checked one**: libSBML is
//! not available in the environment this crate is developed in, so "libSBML parses every emitted
//! string identically" has been checked against libSBML's *documented* syntax only. Machine-
//! verifying it needs a reference run: feed every printed string to libSBML's formula parser and
//! compare the trees (see *Verifying the subset claim* below).
//!
//! Where the subset is stricter than libSBML, the module says so; the one spelling libSBML may
//! not read the same way is called out in the boundaries (`rational(a, b)`).
//!
//! ### Grammar
//!
//! The grammar, lowest binding first (EBNF; `[ X ]` optional, `{ X }` zero or more):
//!
//! ```text
//! formula        ::= boolean
//! boolean        ::= relational { ("&&" | "||") relational }   (one level, left-associative)
//! relational     ::= additive [ ("==" | "!=" | "<" | "<=" | ">" | ">=") additive ]
//!                    (a second comparison is an error: comparisons do not chain)
//! additive       ::= multiplicative { ("+" | "-") multiplicative }
//!                    ("+" extends a flat `plus` chain; "-" wraps a binary `minus`)
//! multiplicative ::= unary { ("*" | "/") unary }
//!                    ("*" extends a flat `times` chain; "/" wraps a binary `divide`)
//! unary          ::= ("-" | "!") unary | power
//!                    (a "-" directly before a number is its sign, unless the number is the
//!                     base of a "^": `-2` is the number, `-2 ^ 2` is `-(2 ^ 2)`)
//! power          ::= primary [ "^" exponent ]          (a second "^" is an error)
//! exponent       ::= ("-" | "!") exponent | primary
//! primary        ::= "(" formula ")"
//!                   | number [ units ]
//!                   | "pi" | "exponentiale" | "true" | "false" | "INF" | "NaN"
//!                   | "time" | "avogadro"
//!                   | "rateOf" "(" formula ")" | "delay" "(" formula "," formula ")"
//!                   | function "(" [ formula { "," formula } ] ")"
//!                   | "piecewise" "(" formula { "," formula } ")"
//!                     (value, condition pairs; an odd last argument is the default)
//!                   | "lambda" "(" { identifier "," } formula ")"
//!                   | "rational" "(" ["-"] integer "," ["-"] integer ")"
//!                   | identifier
//! identifier     ::= [A-Za-z_] [A-Za-z0-9_]*           (not a reserved word)
//! number         ::= integer | decimal | mantissa ("e" | "E") ["+" | "-"] digits
//! units          ::= identifier                         (a single plain word)
//! ```
//!
//! `function` is the name of a built-in operator with a call form or the name of a
//! `functionDefinition` of the model. The built-in call forms: `abs`, `exp`, `ln`, `log10`,
//! `log` (one argument, base 10, or `log(base, x)`), `sqrt`, `root(degree, x)` (or one argument,
//! the square root), `factorial`, `ceiling`, `floor`, `min`, `max`, `quotient`, `rem`, `not`,
//! `and`, `or`, `xor`, `implies` and the trigonometric family. An identifier the model does not
//! declare is **not a parse error**: the parser builds a `ci` for it, and the validation layer
//! reports what the model does not know.
//!
//! ### Precedence and associativity
//!
//! The levels of the grammar, lowest binding first, which are libSBML's:
//!
//! | level | operators | associativity |
//! | --- | --- | --- |
//! | 1 | `&&`, `\|\|` | left (one level; a run of one operator is a flat chain) |
//! | 2 | `==`, `!=`, `<`, `<=`, `>`, `>=` | none (one comparison) |
//! | 3 | `+`, binary `-` | left (`+` chains flat) |
//! | 4 | `*`, `/` | left (`*` chains flat) |
//! | 5 | unary `-`, `!` | — |
//! | 6 | `^` | none (one power; write the parentheses) |
//! | 7 | atoms: numbers, identifiers, constants, call forms, parenthesised formulas | — |
//!
//! The printer adds parentheses wherever two readers of the text could group it differently,
//! even where libSBML's table would not need them: an operand of a chain that is a chain of the
//! same level (`(a + b) + c`, `(a && b) || c`), an operand of a comparison that is a comparison
//! (`(a < b) == true`), and both operands of a power that are a power or a unary minus
//! (`-(x ^ 2)`, `(-x) ^ 2`, `x ^ (-2)`, `(a ^ b) ^ c`). The flat chains are why the first rule
//! exists: a chain reads back flat, and a nested tree has to say so.
//!
//! ### The operator families, with one worked example each
//!
//! | family | text | from the tree |
//! | --- | --- | --- |
//! | arithmetic | `2 * S + k1 / V` | `plus[times[2, S], divide[k1, V]]` |
//! | unary minus | `-(x ^ 2)`; `(-x) ^ 2`; `-(2)` is the minus of 2 | `minus[power[x, 2]]` |
//! | power | `x ^ 2`, `(x ^ 2) ^ 3` | `power[power[x, 2], 3]` |
//! | factorial | `factorial(n)` | `apply[factorial, n]` |
//! | functions | `exp(-k * t)`, `sin(x)`, `abs(x)`, `ln(x)`, `ceiling(x)` | `apply[exp, …]` |
//! | logarithms | `log10(x)` (a `log` without `logbase`); `log(2, x)` with a base | `apply[log, logbase(2), x]` |
//! | roots | `sqrt(x)` (a `root` without `degree`); `root(3, x)` the cube root | `apply[root, degree(3), x]` |
//! | relational | `k * S <= Ki`, `a == b`, `a != b` | `apply[leq, …]` |
//! | logical | `a && b \|\| c` reads as `(a && b) \|\| c`; `not(x)` (or `!x`); `xor(a, b)`; `implies(a, b)` | the corresponding applies |
//! | piecewise | `piecewise(2, S > 1, 0)`: value, condition, …, default | `piecewise[piece(2, S>1), otherwise(0)]` |
//! | constants | `pi`, `exponentiale`, `true`, `false`, `INF`, `NaN` | the constant elements |
//! | csymbols | `time`, `avogadro`, `rateOf(S)`, `delay(x, tau)` | the `csymbol` elements and applies |
//! | user functions | `Rate(x, y)` — a call whose operator is a `ci` | `apply[ci(Rate), x, y]` |
//! | integers | `42`, `-7` | `cn type="integer"` |
//! | reals | `1.5`, `.5`, `-0.25` | `cn` (a missing `type` is `real`) |
//! | e-notation | `1.5e-3`, `-2e5` | `cn type="e-notation"` with a `sep` |
//! | rationals | `rational(2, 3)`, `rational(-2, 3)` | `cn type="rational"` with a `sep` |
//! | units on a number | `3 mole`, `1.5e-3 kg` | the `sbml:units` attribute of a `cn` |
//! | lambda | `lambda(x, k * x)` | `lambda[bvar(x), …]` |
//!
//! ### What the text form cannot carry
//!
//! Some content of a formula has no text in the subset, and the printer says so instead of
//! losing it silently:
//!
//!  * an element outside the subset (a `selector` of the arrays package, a `gcd` of MathML, …),
//!    a `semantics` wrapper, an `annotation` or an `annotation-xml`, a `csymbol` whose
//!    `definitionURL` is not one of the four SBML symbols (the distribution symbols, for
//!    example);
//!  * a structure the content models fix and the text cannot restate: a `bvar` that is not one
//!    plain `ci`, a `piece` without its two children, an `apply` with an argument count the
//!    operator's text form does not take (a `plus` or `times` of fewer than two operands, a
//!    comparison of more than two, a `delay` without its delay);
//!  * a payload that is not a literal of its type: a `cn type="integer"` holding `1.5`, a real
//!    `cn` whose payload spells e-notation (`1e-5` re-scans as an e-notation number), a `ci`
//!    whose text is not a plain identifier.
//!
//! Every one of those prints as the opaque marker `«unsupported»` **at the offending subtree**
//! (except the last family, which prints verbatim — a flagged formula is for reading, not for
//! parsing), and [`PrintedFormula::is_losslessly_editable`] answers `false`. A formula the
//! printer flags is not necessarily unparseable: the verdict is conservative and also covers the
//! constructs that print but re-scan differently (units with spaces or operators, an identifier
//! that collides with a reserved word). The consumer offers the raw XML view instead.
//!
//! ### Round-trip normalisation
//!
//! The property test compares `parse(print(m))` with `m` under this normalisation, and nothing
//! else:
//!
//!  * **Whitespace**: the text of a `ci`, the payload tokens of a `cn` and the units value are
//!    compared with surrounding whitespace removed (MathML payloads are routinely written on
//!    their own lines).
//!  * **`cn` type attributes**: a one-token number carries no type in the text, so the comparison
//!    ignores the `type` attribute of one-token `cn` elements (`2` and `<cn type="integer">2</cn>`
//!    are the same number in the text); a two-token number keeps its type, because the text
//!    spells e-notation and rational differently and the `sep` position is part of the payload.
//!  * **`csymbol` name text**: the four SBML symbols are identified by their `definitionURL`;
//!    the text carries the name, the comparison ignores what the document's name text says, and
//!    the `encoding` attribute (fixed to `text` for these symbols) is ignored as well.
//!  * **Namespace declarations**: the parser builds undeclared elements; declarations are not
//!    compared.
//!
//! Attributes the text form drops (`definitionURL` on a `ci`, attributes on a constant) make the
//! formula flagged, so a formula the verdict accepts carries none of them.
//!
//! ### Boundaries of the subset (stricter than libSBML)
//!
//!  * **No juxtaposition**: `3 S` is *not* a multiplication (and is not even a number-with-units
//!    times a species — a word after a number *is* its units); multiplication is always `*`.
//!  * **Units are one word**: the grammar reads `sbml:units` after a number as a single plain
//!    identifier. A units value with spaces or operators (`mole / litre`) prints verbatim and
//!    flags the formula; libSBML's own unit-expression parsing after a number is more
//!    permissive, and this subset deliberately stops at the single word.
//!  * **No chained comparisons, no chained powers**: `a < b < c` (an n-ary comparison for
//!    libSBML) and `a ^ b ^ c` (whose grouping tools disagree about) are syntax errors that ask
//!    for parentheses.
//!  * **No `%` and no relational call forms** (`eq(a, b)`, …): the subset reads neither, and
//!    spells the trees they might denote with `rem(a, b)` and the infix comparisons.
//!  * **`rational(a, b)` is this subset's spelling** for the MathML `rational` `cn` type; it is
//!    the least certain corner of the strict-subset claim (libSBML writes a rational number as a
//!    division), and the reference run below is what would settle it.
//!  * **Other syntaxes' spellings are refused with a hint**: `=` (write `==`), `<>` (write `!=`),
//!    a single `&` or `|`; the postfix `!` of a factorial is not syntax (`factorial(n)` is).
//!  * **One expression per formula**: trailing input after the expression is an error, and a
//!    `<math>` root with more than one expression prints as the marker.
//!  * **Depth**: input that nests deeper than [`MAX_DOCUMENT_DEPTH`](crate::MAX_DOCUMENT_DEPTH)
//!    (the crate's document depth limit) is refused, so the recursive-descent parser cannot
//!    overflow the stack on adversarial input. The limit counts nesting, not length: a sum of
//!    any number of terms parses.
//!
//! ### Verifying the subset claim
//!
//! Machine-verifying "every emitted string libSBML parses identically" needs a reference run
//! this environment cannot do: build libSBML, feed it every string [`print()`] emits over the
//! corpus (and the syntactic test suite), and compare the formula tree libSBML builds with the
//! tree the string denotes here. Two normalisations are needed even in such a run: libSBML may
//! nest what this subset flattens (`+`, `*`, `&&`, `||` are associative, so both denote the same
//! formula), and libSBML builds `sqrt(x)` and `log10(x)` with an explicit `degree` 2 or
//! `logbase` 10 where this subset leaves the default implicit.
//!
//! ## Errors
//!
//! [`parse`] never panics and never guesses: arbitrary input (token soup, truncated expressions,
//! unbalanced parentheses) answers [`InfixError`] values with the [byte span](InfixError::start)
//! each was found at, so an editor can underline them. The current version answers with the
//! *first* fatal error in a vector (the shape allows more); unknown identifiers are not errors —
//! they are `ci` nodes the validation layer reports.
//!
//! ## Where to read next
//!
//! [`crate::math`] is the tree this module renders and rebuilds; [`print()`] and [`parse`] are the
//! two entry points; [`PrintedFormula`] and [`InfixError`] are the two answers.
//!
//! Outside this crate, the workbench's formula editor is the consumer that motivated the module
//! (workbench spec section 6.1, task B1), and the infix bridge of the WASM bindings
//! (`biodivine-lib-sbml-wasm-sys`, task A3) is its next consumer.

mod lexical;
mod parser;
mod printer;

pub use parser::{parse, InfixError};
pub use printer::{print, PrintedFormula};

#[cfg(test)]
mod tests;

/// The marker the printer writes where the subset text cannot carry a subtree.
///
/// The marker is not a string the parser accepts (its characters are outside the syntax), so a
/// formula that contains one is visibly not editable as text — which is what
/// [`PrintedFormula::is_losslessly_editable`] reports.
pub const OPAQUE_MARKER: &str = "«unsupported»";
