//! The component mapping of a product: which reactant component becomes which product component.
//!
//! A rule-based model has to say where the components of a reactant end up. The core species
//! reference of a reaction says *which species* is consumed and produced, and the package adds one
//! [`SpeciesTypeComponentMapInProduct`] per component of the product species reference, naming the
//! reactant species reference and the two components:
//!
//!  * [`reactant`](SpeciesTypeComponentMapInProduct::reactant) names the reactant species reference
//!    the component comes from (rule `multi-21904`);
//!  * [`reactant_component`](SpeciesTypeComponentMapInProduct::reactant_component) and
//!    [`product_component`](SpeciesTypeComponentMapInProduct::product_component) name the two
//!    components: rules `multi-21905` and `multi-21906` require each identifier to name a
//!    component object (a [`SpeciesTypeInstance`](crate::multi::SpeciesTypeInstance), a
//!    [`SpeciesTypeComponentIndex`](crate::multi::SpeciesTypeComponentIndex) or the
//!    [`SpeciesType`](crate::multi::SpeciesType) itself), and Section 3.24 of the specification says
//!    the first names a component of the *reactant* species and the second of the *product*.
//!
//! The list lives on the *product* species reference
//! ([`SpeciesReference::species_type_component_maps`](crate::core::SpeciesReference::species_type_component_maps)),
//! which is why a mapping is read from the product side and points back at the reactant.
use crate::constants::namespaces::NS_MULTI;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{
    Document, OptionalSbmlProperty, RequiredSbmlProperty, RequiredXmlProperty, XmlElement,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<multi:speciesTypeComponentMapInProduct>` element: one reactant-to-product component map.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "speciesTypeComponentMapInProduct", namespace = NS_MULTI)]
pub struct SpeciesTypeComponentMapInProduct(XmlElement);

impl SpeciesTypeComponentMapInProduct {
    /// Creates a new `<multi:speciesTypeComponentMapInProduct>` element mapping
    /// `reactant_component` of the species reference `reactant` to `product_component`.
    pub fn new(
        document: Document,
        reactant: &SId,
        reactant_component: &SId,
        product_component: &SId,
    ) -> Self {
        let map = SpeciesTypeComponentMapInProduct::new_empty(document);
        map.reactant().set(reactant);
        map.reactant_component().set(reactant_component);
        map.product_component().set(product_component);
        map
    }

    /// The `id` attribute of this `<speciesTypeComponentMapInProduct>` element, which the package permits and does not require.
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_MULTI, NS_MULTI)
    }

    /// The `name` attribute of this `<speciesTypeComponentMapInProduct>` element.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_MULTI, NS_MULTI)
    }

    /// The `reactant` attribute of this `<speciesTypeComponentMapInProduct>` element: the identifier of the reactant species
    /// reference the mapped component comes from.
    pub fn reactant(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("reactant", NS_MULTI, NS_MULTI)
    }

    /// The `reactantComponent` attribute of this `<speciesTypeComponentMapInProduct>` element: the component of the reactant
    /// species type.
    pub fn reactant_component(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("reactantComponent", NS_MULTI, NS_MULTI)
    }

    /// The `productComponent` attribute of this `<speciesTypeComponentMapInProduct>` element: the component of the product species
    /// type.
    pub fn product_component(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("productComponent", NS_MULTI, NS_MULTI)
    }
}
