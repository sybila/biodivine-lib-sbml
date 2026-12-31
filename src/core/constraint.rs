use crate::constants::namespaces::NS_SBML_CORE;
use crate::core::sbase::SbmlUtils;
use crate::math::{Math, MathNode};
use crate::xml::{
    Document, OptionalChild, OptionalSbmlChild, OptionalXmlChild, XmlDefault, XmlElement,
};
use embed_doc_image::embed_doc_image;
use sbml_macros::{SBase, XmlWrapper};

/// The `<constraint>` element of the SBML core specification.
///
/// <!-- The specification's figure, sized as on every page that shows one: never wider than the page
///      and never upscaled. The selector matches the data URI `embed_doc_image` substitutes. -->
/// <style>
/// img[src^="data:image/svg+xml"] {
///     max-width: 100%;
///     height: auto;
///     display: block;
///     margin: 1rem auto;
/// }
/// </style>
///
/// ![UML class diagram from the SBML specification: `Constraint`, with its `math` and its `message`][sbml-constraint]
#[embed_doc_image("sbml-constraint", "docs-images/uml-constraint.svg")]
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "constraint", namespace = NS_SBML_CORE)]
pub struct Constraint(XmlElement);

impl XmlDefault for Constraint {
    fn default(document: Document) -> Self {
        Constraint::new_empty(document)
    }
}

impl Constraint {
    /// The `math` child of this `<constraint>` element.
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

    /// The `message` child of this `<constraint>` element.
    ///
    /// The `message` element is an SBML core element (the Level 2 XML schema declares it inside
    /// the `Constraint` complexType, unprefixed in every document of the test suite); its
    /// *content* is the XHTML one (the schema's `xsd:any namespace="http://www.w3.org/1999/xhtml"`
    /// and the classbox's `message: (any: { namespace=... })` describe the content, not the
    /// element). The accessor reads it through the document's own core namespace, as every core
    /// child accessor does: the Level 2 namespaces differ from the one this crate writes with, and
    /// a fixed-namespace lookup would find no message in a Level 2 document.
    pub fn message(&self) -> OptionalSbmlChild<'_, XmlElement> {
        self.optional_sbml_child("message")
    }
}
