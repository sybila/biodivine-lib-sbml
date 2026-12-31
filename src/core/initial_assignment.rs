use crate::constants::namespaces::NS_SBML_CORE;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::math::{Math, MathNode};
use crate::xml::{
    Document, OptionalChild, OptionalXmlChild, RequiredSbmlProperty, RequiredXmlProperty,
    XmlElement,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<initialAssignment>` element of the SBML core specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "initialAssignment", namespace = NS_SBML_CORE)]
pub struct InitialAssignment(XmlElement);

impl InitialAssignment {
    /// Creates a new `<initialAssignment>` element with the given `symbol`.
    pub fn new(document: Document, symbol: &SId) -> Self {
        let obj = InitialAssignment::new_empty(document);
        obj.symbol().set(symbol);
        obj
    }

    /// The `symbol` attribute of this `<initialAssignment>` element.
    pub fn symbol(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_sbml_property("symbol")
    }

    /// The `math` child of this `<initialAssignment>` element.
    pub fn math(&self) -> OptionalChild<'_, Math> {
        self.optional_math_child("math")
    }

    /// The MathML formula of this object as a typed node, or `None` when it has no `math` child.
    ///
    /// [`math`](Self::math) gives the raw element instead; attaching a new formula to a site is
    /// `self.math().set(Math::new(document, node))`.
    pub fn math_node(&self) -> Option<MathNode> {
        self.math().get().map(|it| it.node())
    }

    /// Replace the `math` child of this element with a new formula holding `expression`.
    ///
    /// The formula is built in this element's document, so the MathML namespace declaration
    /// lands on the new `<math>` element; a `math` child already present is replaced in
    /// place, and one that is absent is appended.
    pub fn set_math(&self, expression: MathNode) {
        crate::math::set_math_child(&self.math(), expression);
    }

    /// Replace the `math` child of this element with the formula `text` denotes, in the
    /// libSBML Level 3 infix syntax.
    ///
    /// On a parse error the element keeps the formula it had.
    ///
    /// # Errors
    ///
    /// Returns every error the parse found when `text` is not a formula of the subset.
    pub fn set_math_infix(&self, text: &str) -> Result<(), Vec<crate::math::infix::InfixError>> {
        crate::math::set_math_child_infix(&self.math(), text)
    }
}
