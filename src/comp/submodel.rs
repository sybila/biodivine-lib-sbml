use crate::comp::Deletion;
use crate::constants::namespaces::NS_COMP;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{
    Document, OptionalSbmlChild, OptionalSbmlProperty, RequiredSbmlProperty, RequiredXmlProperty,
    XmlElement, XmlList,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<submodel>` element of the Comp (Hierarchical Model Composition) package specification: the
/// instantiation of a model inside another model.
///
/// A submodel names the model it instantiates in its `modelRef` attribute - a
/// [`ModelDefinition`](crate::comp::ModelDefinition) of the same document, an
/// [`ExternalModelDefinition`](crate::comp::ExternalModelDefinition), or the `<model>` of the
/// document itself - and may adapt the instantiation with time and extent conversion factors and
/// with a list of deletions.
///
/// The distinction the package is built on is the one between a *definition* of a model and its
/// *use*; this element is the use (`Comp Package, Section 3.3`, "The `Submodel` class").
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "submodel", namespace = NS_COMP)]
pub struct Submodel(XmlElement);

impl Submodel {
    /// Creates a new `<submodel>` element with the given `id` that instantiates `model_ref`.
    pub fn new(document: Document, id: SId, model_ref: SId) -> Submodel {
        let submodel = Submodel::new_empty(document);
        submodel.id().set(&id);
        submodel.model_ref().set(&model_ref);
        submodel
    }

    /// The `id` attribute of this `<submodel>` element: the identifier of the instantiation, which
    /// the constructs of the containing model use to name this submodel.
    ///
    /// The value is an `SId` of the *containing* model (`Comp Package, Section 3.3.2`). It may not
    /// be referenced from the mathematics of a core component, so that a tool without support for
    /// the package can ignore the comp constructs and still read a valid document.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("id", NS_COMP, NS_COMP)
    }

    /// The `name` attribute of this `<submodel>` element: a human-readable name for the submodel.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_COMP, NS_COMP)
    }

    /// The `modelRef` attribute of this `<submodel>` element: the identifier of the model this
    /// submodel instantiates.
    ///
    /// The value is resolved in the model namespace of the document, so it names a
    /// [`ModelDefinition`](crate::comp::ModelDefinition) of `<listOfModelDefinitions>`, an
    /// [`ExternalModelDefinition`](crate::comp::ExternalModelDefinition) of
    /// `<listOfExternalModelDefinitions>`, or the `<model>` of the document itself. This crate does
    /// not resolve it; the list to look it up in is
    /// [`Sbml::model_definitions`](crate::Sbml::model_definitions).
    pub fn model_ref(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("modelRef", NS_COMP, NS_COMP)
    }

    /// The `timeConversionFactor` attribute of this `<submodel>` element: the identifier of the
    /// [`Parameter`](crate::core::Parameter) of the *containing* model that converts a unit of time
    /// in the submodel into a unit of time in the containing model.
    ///
    /// The conversion is multiplicative through nested submodels: a factor on an inner submodel
    /// multiplies the factor of the submodel that contains it.
    pub fn time_conversion_factor(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("timeConversionFactor", NS_COMP, NS_COMP)
    }

    /// The `extentConversionFactor` attribute of this `<submodel>` element: the identifier of the
    /// [`Parameter`](crate::core::Parameter) of the *containing* model that converts a unit of
    /// reaction extent in the submodel into one in the containing model.
    pub fn extent_conversion_factor(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("extentConversionFactor", NS_COMP, NS_COMP)
    }

    /// The `listOfDeletions` child of this `<submodel>` element, as a list of [`Deletion`].
    ///
    /// The list holds the components that are removed from the model this submodel instantiates.
    pub fn deletions(&self) -> OptionalSbmlChild<'_, XmlList<Deletion>> {
        self.optional_package_child("listOfDeletions", NS_COMP, false)
    }
}
