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

/// The `<distrib:uncertParameter>` element: one uncertainty statistic of the object it hangs off.
///
/// An `UncertParameter` describes a single statistical measure of the uncertainty of its parent
/// object (the mean of a parameter, the standard deviation of a species' initial amount, the
/// distribution a value is drawn from). The [`type`](UncertParameter::kind) attribute says which
/// measure it is, and the type decides which of the other attributes and children the element may
/// carry; the crate checks that partition (`distrib-20352`, `distrib-20353`, `distrib-20354`) and the
/// module documentation of [`crate::distrib`] reproduces the specification's table of types.
///
/// The value of the statistic is one of three things, and the rules make them exclusive:
///
///  * a number, in [`value`](UncertParameter::value);
///  * a reference to another object of the model, in [`var`](UncertParameter::var), so that a
///    statistic can follow a time course or a constant;
///  * a structure: the [`math`](UncertParameter::math) child, or a nested
///    [`uncert_parameters`](UncertParameter::uncert_parameters) list, for a `distribution` or an
///    `externalParameter` whose parameters are themselves statistics.
///
/// The class is also the supertype of [`UncertSpan`](crate::distrib::UncertSpan), which adds the two
/// ends of a span to the same attribute set; [`UncertStatistic`] is the reading type that accepts
/// both element names.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "uncertParameter", namespace = NS_DISTRIB)]
pub struct UncertParameter(XmlElement);

impl XmlNamedSubtype<UncertStatistic> for UncertParameter {}

impl UncertParameter {
    /// Creates a new `<distrib:uncertParameter>` element of the given `kind`: the value of the
    /// required `distrib:type` attribute, spelled as the specification spells it.
    ///
    /// The crate does not check the value here; the shipping check reports a value that is not one of
    /// the package's types under rule `distrib-20305`.
    pub fn new(document: Document, kind: &str) -> UncertParameter {
        let parameter = UncertParameter::new_empty(document);
        parameter.kind().set(&kind.to_string());
        parameter
    }

    /// The `distrib:type` attribute: which statistic this element defines.
    ///
    /// The value is an `UncertKind`: one of the ten single-value kinds (`mean`, `median`, `mode`,
    /// `variance`, `standardDeviation`, `standardError`, `coefficientOfVariation`, `kurtosis`,
    /// `skewness`, `sampleSize`), of the two distribution kinds (`distribution`, `externalParameter`),
    /// or, with [`UncertSpan`](crate::distrib::UncertSpan), of the four span kinds. The attribute is
    /// required (rule `distrib-20303`), and rule `distrib-20305` states the permitted values.
    ///
    /// The accessor is named `kind` because `type` is a Rust keyword; the XML attribute is `type`,
    /// and it is written with the Distributions namespace (`distrib:type`).
    pub fn kind(&self) -> RequiredSbmlProperty<'_, String> {
        self.required_package_property("type", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `distrib:id` attribute: an identifier for the statistic, in the package's identifier
    /// space.
    ///
    /// The `id` of a parameter does not take on the mathematical value of its
    /// [`value`](UncertParameter::value), and may not be used in mathematics; a value that other
    /// objects should refer to is carried by [`var`](UncertParameter::var) instead. Its syntax is an
    /// `SId` (rule `distrib-10302`) and it is added to the identifiers of the model (rule
    /// `distrib-10301`).
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `distrib:name` attribute: a human-readable label, with no uniqueness restriction
    /// (rule `distrib-10303`).
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `distrib:value` attribute: the number the statistic equals.
    ///
    /// It is a `double` (rule `distrib-20306`), and it may not be combined with
    /// [`var`](UncertParameter::var) (rule `distrib-20350`).
    pub fn value(&self) -> OptionalSbmlProperty<'_, f64> {
        self.optional_package_property("value", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `distrib:var` attribute: the identifier of the model object whose value the statistic
    /// takes.
    ///
    /// The value is an `SIdRef` into the identifiers of the enclosing model (rule `distrib-20307`),
    /// which is how a statistic follows a species, a parameter or a rule's assignment.
    pub fn var(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("var", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `distrib:units` attribute: the unit of [`value`](UncertParameter::value), as the
    /// identifier of a unit definition of the model or as one of the SBML base units
    /// (rule `distrib-20308`).
    ///
    /// The value is a `UnitSIdRef`, which has the syntax of an [`SId`], so it reads as one, like the
    /// core `units` attributes: a value that is not a valid identifier reads as absent, and rule
    /// `distrib-20308` (which reads the attribute itself) reports it.
    pub fn units(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("units", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `distrib:definitionURL` attribute: the URL that defines the distribution this statistic
    /// describes.
    ///
    /// It is permitted only for the `distribution` and `externalParameter` kinds (rules
    /// `distrib-20352` and `distrib-20553`), and it is the natural place for a `csymbol` URL or an
    /// ontology term.
    pub fn definition_url(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("definitionURL", NS_DISTRIB, NS_DISTRIB)
    }

    /// The `math` child of this element: the MathML formula that defines the distribution.
    ///
    /// It is permitted only for the `distribution` and `externalParameter` kinds (rule
    /// `distrib-20353`). The child is in the MathML namespace, so it is read with the core accessor.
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

    /// The `distrib:listOfUncertParameters` child, as a list of [`UncertStatistic`].
    ///
    /// A `distribution` or `externalParameter` statistic is defined by its parameters, and this is
    /// where they live: a categorical distribution has one child per category, and each of those has
    /// two children of its own. The list is permitted only for those two kinds (rule
    /// `distrib-20353`), and unlike the children of an
    /// [`Uncertainty`](crate::distrib::Uncertainty) there is no uniqueness restriction on its items.
    ///
    /// The items are of the abstract class the two element names share, so an item may be an
    /// [`UncertParameter`] or an [`UncertSpan`](crate::distrib::UncertSpan);
    /// [`UncertStatistic`] is the reading type, and its `try_downcast`
    /// says which of the two the item is.
    pub fn uncert_parameters(&self) -> OptionalSbmlChild<'_, XmlList<UncertStatistic>> {
        self.optional_package_child("listOfUncertParameters", NS_DISTRIB, false)
    }
}
