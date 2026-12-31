use crate::constants::namespaces::{NS_MATHML, NS_QUAL};
use crate::core::sbase::SbmlUtils;
use crate::math::{Math, MathNode};
use crate::xml::{
    Document, RequiredChild, RequiredSbmlProperty, RequiredXmlChild, RequiredXmlProperty, XmlChild,
    XmlElement, XmlNamedSubtype, XmlSupertype, XmlWrapper,
};
use sbml_macros::{SBase, XmlWrapper};

/// A term of a qualitative transition: a `defaultTerm` or a `functionTerm`.
///
/// The first of the two names belongs to the concrete [`DefaultTerm`], so the identity-derived
/// constructor is suppressed: `new_empty(document)` here would build a `<defaultTerm>`, which is
/// what [`DefaultTerm::new_empty`] is for. A term of a known kind is built through the concrete type
/// and read back through this supertype with `try_cast_from_super`.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(names = ["defaultTerm", "functionTerm"], namespace = NS_QUAL, constructor = false)]
pub struct AbstractTerm(XmlElement);

impl XmlSupertype for AbstractTerm {}

/// The `<defaultTerm>` element of the Qual (Qualitative Models) package specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "defaultTerm", namespace = NS_QUAL)]
pub struct DefaultTerm(XmlElement);

impl XmlNamedSubtype<AbstractTerm> for DefaultTerm {}

impl DefaultTerm {
    /// Creates a new `<defaultTerm>` element with the given `result_level`.
    pub fn new(document: Document, result_level: u32) -> DefaultTerm {
        let obj = DefaultTerm::new_empty(document);
        obj.result_level().set(&result_level);
        obj
    }

    /// The `resultLevel` attribute of this `<defaultTerm>` element.
    pub fn result_level(&self) -> RequiredSbmlProperty<'_, u32> {
        self.required_package_property("resultLevel", NS_QUAL, NS_QUAL)
    }
}

/// The `<functionTerm>` element of the Qual (Qualitative Models) package specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "functionTerm", namespace = NS_QUAL)]
pub struct FunctionTerm(XmlElement);

impl XmlNamedSubtype<AbstractTerm> for FunctionTerm {}

impl FunctionTerm {
    /// Creates a new `<functionTerm>` element with the given `result_level`, `math`.
    pub fn new(document: Document, result_level: u32, math: Math) -> FunctionTerm {
        let obj = FunctionTerm::new_empty(document);
        obj.result_level().set(&result_level);
        obj.math().set_raw(math.into());
        obj
    }
    /// The `resultLevel` attribute of this `<functionTerm>` element.
    pub fn result_level(&self) -> RequiredSbmlProperty<'_, u32> {
        self.required_package_property("resultLevel", NS_QUAL, NS_QUAL)
    }

    /// The `math` child of this term.
    ///
    /// A `functionTerm` is the one formula site whose accessor is *not* optional. Two things are
    /// worth knowing about that:
    ///
    ///  * **What the validation layer checks** is the cardinality rule `qual-20804` states ("may
    ///    contain exactly one MathML `qual:math` element"): a second `math` child is a uniqueness
    ///    violation of the type check, and a missing one is reported by the required-children
    ///    check under the same rule - which also makes the term's typed view unusable, so the
    ///    walk names the term in its `not-validated` report instead of reading its formula.
    ///    The rule's own token is `qual:math`, but that token is the specification's outlier: its
    ///    prose calls the child `math`, its schema points at the core MathML `math` element, and
    ///    every document of the test suite writes it in the MathML namespace - which is what this
    ///    accessor and the check read.
    ///
    /// The non-optional accessor is a design choice of this crate — it keeps the content models'
    /// asymmetry visible — and the panic below is its own contract, not something a document check
    /// protects the caller from. Use [`FunctionTerm::math_node`] for the typed form, which has the
    /// same contract.
    ///
    /// # Panics
    ///
    /// Reading the child ([`RequiredXmlChild::get`]) panics when the element has none.
    pub fn math(&self) -> RequiredChild<'_, Math> {
        RequiredChild::new(self.xml_element(), "math", NS_MATHML)
    }

    /// The MathML formula of this term as a typed node.
    ///
    /// This is the one formula site whose accessor is *not* optional; [`FunctionTerm::math`]
    /// explains what the validation layer does and does not check about that, and why the choice of
    /// a mandatory accessor is this crate's rather than the specification's.
    ///
    /// # Panics
    ///
    /// Panics when the term has no `math` child, exactly as [`FunctionTerm::math`].
    pub fn math_node(&self) -> MathNode {
        self.math().get().node()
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
