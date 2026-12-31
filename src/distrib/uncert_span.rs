use crate::constants::namespaces::NS_DISTRIB;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::distrib::UncertStatistic;
use crate::math::{Math, MathNode};
use crate::xml::{
    Document, OptionalChild, OptionalSbmlChild, OptionalSbmlProperty, RequiredSbmlProperty,
    RequiredXmlProperty, XmlElement, XmlList, XmlNamedSubtype,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<distrib:uncertSpan>` element: an uncertainty statistic that is a range rather than a
/// number.
///
/// The class is any [`UncertParameter`](crate::distrib::UncertParameter) whose type is one of the
/// four span kinds (`confidenceInterval`, `credibleInterval`, `interquartileRange`, `range`), plus
/// the two-ended form of `externalParameter`. It adds the two ends of the span and keeps the
/// attributes of its supertype:
///
///  * [`value_lower`](UncertSpan::value_lower) and [`value_upper`](UncertSpan::value_upper), two
///    numbers;
///  * [`var_lower`](UncertSpan::var_lower) and [`var_upper`](UncertSpan::var_upper), two references
///    into the model.
///
/// Exactly one of the two forms may define each end (rules `distrib-20550` and `distrib-20551`), and
/// a span may leave an end undefined; the specification says what a half-defined span means (see
/// "The `UncertSpan` class" in the package specification). A span may not carry [`value`](UncertSpan::value),
/// [`var`](UncertSpan::var) or [`definition_url`](UncertSpan::definition_url), and no `math` child or
/// nested parameter list (rules `distrib-20553` and `distrib-20554`).
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "uncertSpan", namespace = NS_DISTRIB)]
pub struct UncertSpan(XmlElement);

impl XmlNamedSubtype<UncertStatistic> for UncertSpan {}

impl UncertSpan {
    /// Creates a new `<distrib:uncertSpan>` element of the given `kind`: the value of the required
    /// `distrib:type` attribute.
    ///
    /// The crate does not check the value here; a value that is not one of the package's span kinds
    /// is reported under rule `distrib-20552`.
    pub fn new(document: Document, kind: &str) -> UncertSpan {
        let span = UncertSpan::new_empty(document);
        span.kind().set(&kind.to_string());
        span
    }

    /// The `distrib:type` attribute: which span statistic this element defines.
    ///
    /// The permitted values are `confidenceInterval`, `credibleInterval`, `interquartileRange`,
    /// `range` and `externalParameter` (rule `distrib-20552`). The attribute is required (rule
    /// `distrib-20503`). The accessor is named `kind` because `type` is a Rust keyword.
    pub fn kind(&self) -> RequiredSbmlProperty<'_, String> {
        self.required_package_property("type", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `distrib:id` attribute, in the identifier space of the package (rules `distrib-10301`
    /// and `distrib-10302`).
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `distrib:name` attribute, with no uniqueness restriction (rule `distrib-10303`).
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `distrib:value` attribute inherited from `UncertParameter`.
    ///
    /// The class inherits the attribute, and no span kind permits it (rule `distrib-20553`); it is
    /// reachable here because a document may carry it and a caller may want to see what the document
    /// wrote.
    pub fn value(&self) -> OptionalSbmlProperty<'_, f64> {
        self.optional_package_property("value", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `distrib:var` attribute inherited from `UncertParameter`, which no span kind permits
    /// (rule `distrib-20553`).
    pub fn var(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("var", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `distrib:units` attribute, the unit of the two ends of the span (rule `distrib-20308`).
    ///
    /// It reads as an [`SId`], as [`UncertParameter::units`](crate::distrib::UncertParameter::units)
    /// does, for the reason given there.
    pub fn units(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("units", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `distrib:definitionURL` attribute inherited from `UncertParameter`, which no span kind
    /// permits (rule `distrib-20553`).
    pub fn definition_url(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("definitionURL", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `distrib:valueLower` attribute: the lower end of the span, as a number (rule
    /// `distrib-20505`).
    pub fn value_lower(&self) -> OptionalSbmlProperty<'_, f64> {
        self.optional_package_property("valueLower", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `distrib:valueUpper` attribute: the upper end of the span, as a number (rule
    /// `distrib-20507`).
    pub fn value_upper(&self) -> OptionalSbmlProperty<'_, f64> {
        self.optional_package_property("valueUpper", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `distrib:varLower` attribute: the lower end of the span, as a reference into the model
    /// (rule `distrib-20504`).
    pub fn var_lower(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("varLower", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `distrib:varUpper` attribute: the upper end of the span, as a reference into the model
    /// (rule `distrib-20506`).
    pub fn var_upper(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("varUpper", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `math` child of this element: the MathML formula that defines the distribution the span
    /// describes.
    ///
    /// The class inherits the child from [`UncertParameter`](crate::distrib::UncertParameter), and only
    /// the four span kinds are forbidden it (rule `distrib-20554`): the specification lets an
    /// `externalParameter` be either class, and that kind may define its distribution by a formula
    /// instead of by an ontology URL. The child is in the MathML namespace, so it is read with the core
    /// accessor rather than with a package one.
    pub fn math(&self) -> OptionalChild<'_, Math> {
        self.optional_math_child("math")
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

    /// The `distrib:listOfUncertParameters` child inherited from `UncertParameter`, as a list of
    /// [`UncertStatistic`].
    ///
    /// The four span kinds may not carry it (rule `distrib-20554`, reported by the package's document
    /// pass); an `externalParameter` span may, and that is how a span whose parameters are themselves
    /// statistics is written.
    pub fn uncert_parameters(&self) -> OptionalSbmlChild<'_, XmlList<UncertStatistic>> {
        self.optional_package_child("listOfUncertParameters", NS_DISTRIB, false)
    }
}
