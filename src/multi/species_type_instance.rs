//! The `speciesTypeInstance` class: one component of a composed species type.
//!
//! A [`SpeciesTypeInstance`] is the declaration "this species type contains a component of species
//! type X", and its identifier is what a state, a bond or an outward binding site names when it has
//! to say *which* component it means. The referenced type is named by
//! [`species_type`](SpeciesTypeInstance::species_type) and resolved by the caller, because the
//! identifier lives in the model's namespace and the list to search is the model's (rule
//! `multi-20805` states the requirement).
//!
//! A component may be located in a compartment of its own: a species type can describe a complex
//! whose subunits sit in different compartments, and
//! [`compartment_reference`](SpeciesTypeInstance::compartment_reference) names the
//! [`CompartmentReference`](crate::multi::CompartmentReference) that says which one (rule
//! `multi-20806`).
use crate::constants::namespaces::NS_MULTI;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{
    Document, OptionalSbmlProperty, RequiredSbmlProperty, RequiredXmlProperty, XmlElement,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<multi:speciesTypeInstance>` element: one component of a composed species type.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "speciesTypeInstance", namespace = NS_MULTI)]
pub struct SpeciesTypeInstance(XmlElement);

impl SpeciesTypeInstance {
    /// Creates a new `<multi:speciesTypeInstance>` element with the given `id` that instantiates
    /// `species_type`.
    pub fn new(document: Document, id: &SId, species_type: &SId) -> Self {
        let instance = SpeciesTypeInstance::new_empty(document);
        instance.id().set(id);
        instance.species_type().set(species_type);
        instance
    }

    /// The `id` attribute of this `<speciesTypeInstance>` element: how a state, a bond or an outward binding site
    /// names this component.
    ///
    /// The value is unique among the instances of the same species type (rule `multi-10304`).
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("id", NS_MULTI, NS_MULTI)
    }

    /// The `name` attribute of this `<speciesTypeInstance>` element.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_MULTI, NS_MULTI)
    }

    /// The `speciesType` attribute of this `<speciesTypeInstance>` element: the identifier of the
    /// [`SpeciesType`](crate::multi::SpeciesType) this component instantiates.
    pub fn species_type(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("speciesType", NS_MULTI, NS_MULTI)
    }

    /// The `compartmentReference` attribute of this `<speciesTypeInstance>` element: the identifier of the
    /// [`CompartmentReference`](crate::multi::CompartmentReference) that locates this component.
    ///
    /// It is optional: the specification says it "can be used to indicate which sub-compartment in
    /// a composite compartment the speciesTypeInstance is located in" (Section 3.11.3), and rule
    /// `multi-20806` requires the value, when present, to name a
    /// [`CompartmentReference`](crate::multi::CompartmentReference) of the same model, which this
    /// accessor does not resolve.
    pub fn compartment_reference(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("compartmentReference", NS_MULTI, NS_MULTI)
    }
}
