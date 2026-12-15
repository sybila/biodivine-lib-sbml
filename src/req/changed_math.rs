use crate::constants::namespaces::NS_REQ;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{
    Document, OptionalSbmlProperty, RequiredSbmlProperty, RequiredXmlProperty, XmlElement,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<changedMath>` element of the Required Elements package specification: a statement that
/// another package, or a custom annotation, changes the mathematical meaning of the object that
/// carries it.
///
/// The package exists because SBML Level 3 lets a package change what a model *means*. A submodel of
/// the Hierarchical Model Composition package may contain an event that assigns a value to a
/// parameter, and a spatial package may turn a compartment into a bounded region with an implied
/// size; a consumer that does not understand those packages reads a model that is complete and
/// wrong. A `changedMath` is how the document says so: the model component that is affected carries
/// one, its [`changed_by`](ChangedMath::changed_by) names the package or annotation that changes the
/// interpretation, and its [`viable_without_change`](ChangedMath::viable_without_change) says whether
/// a consumer that does not understand that package still has a usable model component.
///
/// The element hangs off `SBase`, so *every* SBML object may carry one
/// ([`SBase::changed_maths`](crate::core::SBase::changed_maths)). What it does not do is change
/// anything by itself: a `changedMath` has no mathematics of its own, which is why the package cannot
/// change a model's meaning (the package is declared with `req:required="false"`, rule `req-10103`)
/// and why the specification says a `changedMath` may not itself carry one.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "changedMath", namespace = NS_REQ)]
pub struct ChangedMath(XmlElement);

impl ChangedMath {
    /// Creates a new `<changedMath>` element that names `changed_by` as the package or annotation
    /// that changes the interpretation.
    ///
    /// The second required attribute, `req:viableWithoutChange`, has no safe default — `true`
    /// claims the object is usable without the change and `false` claims the opposite — so the
    /// caller sets it through [`ChangedMath::viable_without_change`].
    pub fn new(document: Document, changed_by: String) -> ChangedMath {
        let changed_math = ChangedMath::new_empty(document);
        changed_math.changed_by().set(&changed_by);
        changed_math
    }

    /// The `id` attribute of this `<changedMath>` element: the identifier of the statement.
    ///
    /// It is an `SId` of the containing model and carries no mathematical meaning; the specification
    /// notes that it cannot be used in a formula.
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_REQ, NS_REQ)
    }

    /// The `name` attribute of this `<changedMath>` element: a human-readable name for the statement.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_REQ, NS_REQ)
    }

    /// The `changedBy` attribute of this `<changedMath>` element: the URL of the package namespace or
    /// of the custom annotation namespace that changes the meaning of the object.
    ///
    /// The value is a URL rather than an identifier, because the thing that changes the meaning is a
    /// *namespace*: the specification's examples name
    /// `http://www.sbml.org/sbml/level3/version1/distrib/version1` for a function definition whose
    /// mathematics the Distributions package replaces with a draw from a distribution.
    ///
    /// # Panics
    ///
    /// The attribute is required, so the typed read of a document that omits it panics. A document
    /// like that is reported by rule `req-20203`, and its element is not walked.
    pub fn changed_by(&self) -> RequiredSbmlProperty<'_, String> {
        self.required_package_property("changedBy", NS_REQ, NS_REQ)
    }

    /// The `viableWithoutChange` attribute of this `<changedMath>` element: whether a consumer that
    /// does not understand the package named by [`changed_by`](ChangedMath::changed_by) still has a
    /// usable interpretation of the object.
    ///
    /// The specification states two criteria for the value, "complete" and "workable": a component
    /// whose mathematics is incomplete is not viable, and one whose mathematics is complete is viable
    /// if the modeler judges that the alternative version still makes sense. The attribute is
    /// required (rule `req-20203`), and it is a boolean (rule `req-10205`).
    ///
    /// # Panics
    ///
    /// The attribute is required, so the typed read of a document that omits it panics, exactly as
    /// [`changed_by`](ChangedMath::changed_by) does. A value that is not a boolean panics as well;
    /// a document like that is reported by rule `req-10205`, the value rule the document pass
    /// applies to every element.
    pub fn viable_without_change(&self) -> RequiredSbmlProperty<'_, bool> {
        self.required_package_property("viableWithoutChange", NS_REQ, NS_REQ)
    }
}
