use crate::constants::namespaces::{NS_MULTI, NS_SBML_CORE};
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::multi::{AbstractSpeciesFeature, OutwardBindingSite};
use crate::xml::{
    Document, OptionalSbmlChild, OptionalSbmlProperty, RequiredSbmlProperty, RequiredXmlProperty,
    XmlElement, XmlList, XmlSupertype,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<species>` element of the SBML core specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "species", namespace = NS_SBML_CORE)]
pub struct Species(XmlElement);

impl XmlSupertype for Species {}

impl Species {
    /// Creates a new `<species>` element with the given `id`, `compartment`.
    ///
    /// The three required boolean attributes are written with the values that make the new
    /// species inert: `hasOnlySubstanceUnits` is `false`, and `boundaryCondition` and `constant`
    /// are `true`, so the species does not change under any reaction or rule until the caller
    /// says it does.
    pub fn new(document: Document, id: &SId, compartment: &SId) -> Self {
        let obj = Species::new_empty(document);
        obj.id().set(id);
        obj.compartment().set(compartment);
        obj.has_only_substance_units().set(&false);
        obj.boundary_condition().set(&true);
        obj.constant().set(&true);
        obj
    }

    /// The `id` attribute of this `<species>` element.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_sbml_property("id")
    }

    /// The `compartment` attribute of this `<species>` element.
    pub fn compartment(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_sbml_property("compartment")
    }

    /// The `initialAmount` attribute of this `<species>` element.
    pub fn initial_amount(&self) -> OptionalSbmlProperty<'_, f64> {
        self.optional_sbml_property("initialAmount")
    }

    /// The `initialConcentration` attribute of this `<species>` element.
    pub fn initial_concentration(&self) -> OptionalSbmlProperty<'_, f64> {
        self.optional_sbml_property("initialConcentration")
    }

    /// The `substanceUnits` attribute of this `<species>` element: the unit of its quantities.
    ///
    /// A species without the attribute inherits the `substanceUnits` of the
    /// [`Model`](crate::core::Model); whether a unit is one the specification *recommends*
    /// (Section 8.2.1) is not checked.
    pub fn substance_units(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_sbml_property("substanceUnits")
    }

    /// The `hasOnlySubstanceUnits` attribute of this `<species>` element.
    pub fn has_only_substance_units(&self) -> RequiredSbmlProperty<'_, bool> {
        self.required_sbml_property("hasOnlySubstanceUnits")
    }

    /// The `boundaryCondition` attribute of this `<species>` element.
    pub fn boundary_condition(&self) -> RequiredSbmlProperty<'_, bool> {
        self.required_sbml_property("boundaryCondition")
    }

    /// The `constant` attribute of this `<species>` element.
    pub fn constant(&self) -> RequiredSbmlProperty<'_, bool> {
        self.required_sbml_property("constant")
    }

    /// The `conversionFactor` attribute of this `<species>` element.
    pub fn conversion_factor(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_sbml_property("conversionFactor")
    }

    /// The `speciesType` attribute of this `<species>` element: the identifier of the
    /// [`SpeciesType`](crate::multi::SpeciesType) that declares the structure of this species.
    ///
    /// The attribute is optional, and the package requires it only where the species states
    /// something about its structure: a species with a
    /// [`listOfOutwardBindingSites`](Species::outward_binding_sites) or a
    /// [`listOfSpeciesFeatures`](Species::species_features) must name its type (rules `multi-21213`
    /// and `multi-21214`), because the two lists refer to the declarations of that type.
    pub fn species_type(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("speciesType", NS_MULTI, NS_MULTI)
    }

    /// The `listOfOutwardBindingSites` child of this `<species>` element, as a list of
    /// [`OutwardBindingSite`]: the binding sites of this species that are not bound inside it.
    pub fn outward_binding_sites(&self) -> OptionalSbmlChild<'_, XmlList<OutwardBindingSite>> {
        self.optional_package_child("listOfOutwardBindingSites", NS_MULTI, false)
    }

    /// The `listOfSpeciesFeatures` child of this `<species>` element, as a list of
    /// [`AbstractSpeciesFeature`]: the states this species is in.
    ///
    /// An item is either a [`SpeciesFeature`](crate::multi::SpeciesFeature) or a
    /// [`SubListOfSpeciesFeatures`](crate::multi::SubListOfSpeciesFeatures); `try_downcast` says
    /// which, and an element of any other name is not an item of the list (the container rule
    /// `multi-21209` permits only the two).
    pub fn species_features(&self) -> OptionalSbmlChild<'_, XmlList<AbstractSpeciesFeature>> {
        self.optional_package_child("listOfSpeciesFeatures", NS_MULTI, false)
    }
}
