//! Defines [`Math`], the typed layer over the MathML subset that SBML formulas use: [`MathNode`],
//! the declared element types of the subset, and the closed operator and constant sets.
//!
//! ## Overview
//!
//! SBML does not define formulas itself: wherever a model needs an expression, it holds a `math` element
//! of the MathML namespace with an expression of the subset the SBML specification fixes. This module is
//! that subset, typed: a formula can be read, navigated, built and edited through Rust types instead of
//! element names. A `math` element is the one place where that namespace appears, and the only node of a
//! formula that declares it ([`Math`]).
//!
//! This page adapts the *SBML Level 3 Version 2 Core* specification and *MathML 2.0*, a W3C
//! recommendation, as distributed by the SBML Team; the text is reused with the permission of the SBML
//! Editors, whose full attribution is on the [crate root](crate).
//!
//! ## Example
//!
//! ```rust
//! use biodivine_lib_sbml::core::*;
//! use biodivine_lib_sbml::math::*;
//! use biodivine_lib_sbml::xml::{OptionalXmlChild, XmlWrapper};
//! use biodivine_lib_sbml::Sbml;
//!
//! let document = Sbml::read_str(r#"<?xml version="1.0"?>
//!   <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
//!     <model id="m"><listOfReactions><reaction id="r"><kineticLaw>
//!       <math xmlns="http://www.w3.org/1998/Math/MathML">
//!         <apply><times/><ci>k1</ci><ci>S1</ci></apply>
//!       </math></kineticLaw></reaction></listOfReactions></model>
//!   </sbml>"#).expect("The document is well formed.");
//! let model = document.model().get().expect("The document has a model.");
//! let law = model.reactions().get().expect("reactions").get(0).kinetic_law().get();
//! let formula = law.expect("a kinetic law").math().get().expect("a formula");
//!
//! // `MathNode` is a tree: the children of the root, and the parent of a child.
//! let expression = formula.node().children().into_iter().next().expect("The formula is not empty.");
//! assert_eq!(expression.element_name(), "apply");
//! assert_eq!(expression.parent().unwrap().element_name(), "math");
//!
//! // A formula can also be built; `Math::new` writes the one namespace declaration it needs.
//! let handle = document.xml_element().document();
//! let built = Math::new(handle.clone(), MathNode::apply(handle.clone(), MathOperator::Divide,
//!     [MathNode::ci(handle.clone(), "k1"), MathNode::integer(handle, 2)]));
//! assert_eq!(built.expression().unwrap().element_name(), "apply");
//! ```
//! ## What the subset contains
//!
//! The subset is the list rule `10202` permits inside a `math` element, plus the element itself: 73 names
//! in three groups. 15 **structural elements** (`apply`, `ci`, `cn`, `lambda`, `piecewise`, the two
//! annotation elements and the rest) are declared types of this module; 52 **operators** and 6
//! **constants** have no content and are the two closed enumerations
//! [`MathOperator`] and [`MathConstant`].
//! [`MathNode`] is the sum type over all of them, and the counts and the name list
//! are pinned against the crate's validation constants by the tests in `src/math/tests.rs`, so the typed
//! layer and the rules cannot drift apart.
//!
//! ## Gaps
//!
//!  * **Nothing here validates.** A formula that breaks a rule is still readable, editable and writable
//!    through this layer: the rules are the validation layer's, which reports them like any other issue,
//!    and the permissive accessors are what lets a caller repair a document.
//!  * **A number is not interpreted.** The payload of a `cn` is a token sequence whose meaning depends on
//!    its `type`, on the model's units and on the MathML semantics: [`Cn::payload`](crate::math::Cn::payload)
//!    returns what the document says, and interpreting it is the consumer's job.
//!  * **The whole of MathML is not covered, and one operation is destructive.** An element outside the
//!    subset stays reachable through the raw element of its parent; but replacing the content of a formula
//!    ([`MathNode::set_children`](crate::math::MathNode::set_children)) detaches every child of the
//!    replaced region, including one this layer cannot describe.
//!
//! ## Where to read next
//!
//! Read [`Math`] first: it is the root, and it is how a formula is attached to a site
//! of the object model. Then [`MathNode`] for navigation and rendering, and
//! [`MathNode::apply`](crate::math::MathNode::apply) for building one, in the element order the
//! specification fixes. The element types ([`Apply`], [`Cn`]) are the
//! accessors of a node's content, and [`crate::core`] is where the formula sites are. The text form
//! of the same formulas — the libSBML Level 3 formula subset, printed and parsed — is [`infix`].
//!
//! ## Outside this crate
//!
//! The book's chapter on formulas is `biodivine-book/src/sbml/formulas.md`, and the sites a formula hangs
//! on are `biodivine-book/src/sbml/the-object-model.md`.
//!
mod elements;
pub mod infix;
mod node;
mod operator;
mod units;

use crate::constants::namespaces::NS_MATHML;
use crate::math::infix::InfixError;
use crate::xml::{Document, XmlChild, XmlDefault, XmlElement, XmlWrapper};
use sbml_macros::XmlWrapper;
use std::fmt::{Display, Formatter};

pub use elements::{
    Annotation, AnnotationXml, Apply, BVar, Ci, Cn, CnType, Csymbol, Degree, Lambda, Logbase,
    Otherwise, Piece, Piecewise, Semantics, Sep,
};
pub use node::{MathNode, MathNodeKind};
pub use operator::{MathArity, MathConstant, MathOperator, MathSymbol};
pub use units::SbmlUnits;

/// The MathML `math` element: the root of a formula.
///
/// Wherever an SBML object needs an expression, it has an optional (or, for the qualitative-model
/// `functionTerm`, required) child of this type; the typed accessors of those objects
/// (`KineticLaw::math_node`, `Constraint::math_node`, …) return the root as a [`MathNode`], which is
/// what a caller navigates.
///
/// The element belongs to the MathML namespace, following rule 10201. It is the only node of a
/// formula that declares that namespace: a formula built through the construction helpers of
/// [`MathNode`] carries the declaration here and nowhere else.
///
/// The content model of a `math` element is a single expression (a `lambda` inside a
/// `functionDefinition`, everything else anywhere). This type does not insist on that: a document
/// with no expression, or with several, is still readable and editable, and the validation layer
/// reports what is wrong with it.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper)]
#[sbml_object(name = "math", namespace = NS_MATHML)]
pub struct Math(XmlElement);

impl Math {
    /// A new formula in `document` whose single expression is `expression`.
    ///
    /// This is the one-step form of [`Math::new_empty`] followed by [`Math::set_expression`], which
    /// is what attaching a formula to one of the object model's formula sites looks like:
    /// `kinetic_law.math().set(Math::new(document, node))`.
    ///
    /// ```rust
    /// use biodivine_lib_sbml::math::*;
    /// use biodivine_lib_sbml::xml::Document;
    ///
    /// let document = Document::parse_string("<?xml version=\"1.0\"?><probe/>")
    ///     .expect("A well-formed document.");
    /// let formula = Math::new(document.clone(), MathNode::ci(document, "x"));
    /// assert_eq!(
    ///     formula.to_string(),
    ///     "<math xmlns=\"http://www.w3.org/1998/Math/MathML\"><ci>x</ci></math>"
    /// );
    /// ```
    pub fn new(document: Document, expression: MathNode) -> Math {
        let formula = Math::new_empty(document);
        formula.set_expression(expression);
        formula
    }

    /// A new formula in `document` whose single expression is the formula `text` denotes,
    /// in the libSBML Level 3 infix syntax ([`infix::parse`]).
    ///
    /// This is [`Math::new`] over a parsed expression, so the MathML namespace declaration
    /// lands on the new `<math>` element exactly as it does for a built formula. On failure
    /// the answer is every error the parse found, and no formula is built.
    pub fn from_infix(document: Document, text: &str) -> Result<Math, Vec<InfixError>> {
        let expression = infix::parse(&document, text)?;
        Ok(Math::new(document, expression))
    }

    /// This formula as a typed node.
    ///
    /// The node is the root of the tree a caller navigates; it costs nothing, because it holds the
    /// element rather than a copy of it.
    pub fn node(&self) -> MathNode {
        MathNode::Math(self.clone())
    }

    /// The top-level expressions of this formula, as typed nodes.
    ///
    /// A valid `math` element has exactly one; a document with several, or with none, is reported by
    /// the validation layer, and this accessor describes what the document holds. A top-level
    /// element outside the subset is skipped, because there is no typed node for it — use
    /// [`MathNode::raw_children`] on [`Math::node`] to see every child element.
    pub fn nodes(&self) -> Vec<MathNode> {
        self.node().children()
    }

    /// The expression this formula contains, or `None` when it has none this layer can describe.
    ///
    /// This is the entry point for reading a formula: it is the first of [`Math::nodes`].
    pub fn expression(&self) -> Option<MathNode> {
        self.node().children().into_iter().next()
    }

    /// Replace the content of this formula with a single expression.
    ///
    /// Every child element of the `math` element is detached (including one this layer cannot
    /// describe) and `expression` is attached in its place. The expression is given the MathML
    /// namespace declaration if the root does not already make it visible, which is what keeps a
    /// formula correct when the root is written with a prefix (see [`MathNode::push`]).
    pub fn set_expression(&self, expression: MathNode) {
        self.node().set_children([expression]);
    }

    /// Append a node as the last child of this formula.
    ///
    /// Prefer [`Math::set_expression`] for a formula with a single expression, which is what the
    /// specification describes; this method is here for the (invalid, but editable) documents that
    /// have more than one, and for a caller that wants to build the content step by step.
    pub fn push(&self, node: MathNode) {
        self.node().push(node);
    }

    /// Detach every child element of this formula.
    pub fn clear(&self) {
        self.node().clear_children();
    }
}

impl XmlDefault for Math {
    fn default(document: Document) -> Self {
        Math::new_empty(document)
    }
}

/// Replaces the `math` child behind `view` with a new formula holding `expression`.
///
/// The one implementation of every formula site's `set_math`: the formula is built in the
/// view's document with [`Math::new`], so the MathML namespace declaration lands on the new
/// `<math>` element, and the child view replaces (or, when the site has none, appends) it.
/// An expression attached elsewhere is moved, as [`MathNode::push`] moves any node it is
/// given.
pub(crate) fn set_math_child<C: XmlChild<Math>>(view: &C, expression: MathNode) {
    let formula = Math::new(view.parent().document(), expression);
    XmlChild::set_raw(view, XmlWrapper::xml_element(&formula).clone());
}

/// Replaces the `math` child behind `view` with the formula `text` denotes.
///
/// The infix form of [`set_math_child`], through [`Math::from_infix`]: on a parse error
/// nothing is replaced, so the site keeps the formula it had.
pub(crate) fn set_math_child_infix<C: XmlChild<Math>>(
    view: &C,
    text: &str,
) -> Result<(), Vec<InfixError>> {
    let formula = Math::from_infix(view.parent().document(), text)?;
    XmlChild::set_raw(view, XmlWrapper::xml_element(&formula).clone());
    Ok(())
}

impl Display for Math {
    /// Renders the whole formula as XML, from the element tree.
    ///
    /// The rendering is the `math` element and its content, exactly as
    /// [`MathNode`] renders a node: what the document holds, with its namespace declarations.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.xml_element().element())
    }
}

#[cfg(test)]
mod tests;
