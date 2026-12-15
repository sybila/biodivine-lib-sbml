//! The formula as text: the printer of the libSBML Level 3 formula subset.
//!
//! [`crate::math`] is the typed tree of a formula; this module is the *text* of the same
//! formula, in the syntax libSBML calls its Level 3 formula syntax. This commit carries the
//! printer half — [`print`] answers what a tree looks like as text, together with the verdict
//! whether the text is a lossless rendering; the parser half (text back to a tree) follows in
//! the next commit of this branch, and the module page below grows with it.
//!
//! ## Example
//!
//! ```rust
//! use biodivine_lib_sbml::math::infix;
//! use biodivine_lib_sbml::math::MathNode;
//! use biodivine_lib_sbml::xml::Document;
//!
//! let document = Document::parse_string("<?xml version=\"1.0\"?><probe/>")
//!     .expect("A well-formed document.");
//! let node = MathNode::ci(document.clone(), "k");
//! let printed = infix::print(&node);
//! assert_eq!(printed.text(), "k");
//! assert!(printed.is_losslessly_editable());
//! ```
//!
//! ## What the text form cannot carry
//!
//! Some content of a formula has no text in the subset, and the printer says so instead of
//! losing it silently: an element outside the subset (a `selector` of the arrays package, a
//! `gcd` of MathML, …), a `semantics` wrapper with its `annotation` or `annotation-xml`, a
//! `csymbol` whose `definitionURL` is not one of the four SBML symbols, a structure the content
//! models fix and the text cannot restate, a payload that is not a literal of its type. Every
//! one of them prints as the opaque marker `«unsupported»` **at the offending subtree**, and
//! [`PrintedFormula::is_losslessly_editable`] answers `false`. The consumer offers the raw XML
//! view instead.

mod lexical;
mod printer;

pub use printer::{print, PrintedFormula};

/// The marker the printer writes where the subset text cannot carry a subtree.
///
/// The marker is not a string the parser accepts (its characters are outside the syntax), so a
/// formula that contains one is visibly not editable as text — which is what
/// [`PrintedFormula::is_losslessly_editable`] reports.
pub const OPAQUE_MARKER: &str = "«unsupported»";