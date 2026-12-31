use crate::constants::namespaces::NS_SBML_CORE;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::math::{Math, MathNode};
use crate::xml::{
    Document, OptionalChild, OptionalSbmlChild, OptionalXmlChild, RequiredSbmlProperty,
    RequiredXmlProperty, XmlElement,
};
use embed_doc_image::embed_doc_image;
use sbml_macros::{SBase, XmlWrapper};

/// The `<functionDefinition>` element of the SBML core specification.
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
/// ![UML class diagram from the SBML specification: `FunctionDefinition` and the `math` that defines it][sbml-functiondefinition]
#[embed_doc_image("sbml-functiondefinition", "docs-images/uml-functiondefinition.svg")]
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "functionDefinition", namespace = NS_SBML_CORE)]
pub struct FunctionDefinition(XmlElement);

impl FunctionDefinition {
    /// Creates a new `<functionDefinition>` element with the given `id`.
    pub fn new(document: Document, id: &SId) -> Self {
        let obj = FunctionDefinition::new_empty(document);
        obj.id().set(id);
        obj
    }

    /// Try to find an instance of a [FunctionDefinition] element for the given child element.
    ///
    /// The child can be any SBML tag, as long as one of its transitive parents is a
    /// [FunctionDefinition] element. If this is not satisfied, the method returns `None`.
    pub fn for_child_element(child: &XmlElement) -> Option<Self> {
        Self::search_in_parents(child, "functionDefinition")
    }

    /// The `id` attribute of this `<functionDefinition>` element: the name a formula calls the
    /// function by.
    ///
    /// The attribute is required (rule `20307`), so this accessor shadows the optional
    /// [`SBase::id`](crate::core::SBase::id) every element carries, as the accessors of the other
    /// core classes with a required `id` do.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_sbml_property("id")
    }

    /// The `math` child of this `<functionDefinition>` element.
    pub fn math(&self) -> OptionalChild<'_, Math> {
        self.optional_math_child("math")
    }

    /// The `drawFromDistribution` child of this `<functionDefinition>` element, when the
    /// Distributions package applies.
    ///
    /// The draft schema of the package makes the element an optional child of a function
    /// definition: instead of a formula, the function's value is drawn from a distribution named by
    /// the child, and each input of the distribution supplies one parameter of the function
    /// ([`crate::distrib`] documents the two generations of the package). The child is in the
    /// Distributions namespace, so it is read with the package accessor and not with the MathML one.
    pub fn draw_from_distribution(
        &self,
    ) -> OptionalSbmlChild<'_, crate::distrib::DrawFromDistribution> {
        self.optional_package_child(
            "drawFromDistribution",
            crate::constants::namespaces::NS_DISTRIB,
            false,
        )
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
