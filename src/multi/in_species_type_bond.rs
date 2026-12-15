//! The `inSpeciesTypeBond` class: two binding sites bound to each other inside a species type.
//!
//! A species type declares binding sites as [`BindingSiteSpeciesType`](crate::multi::BindingSiteSpeciesType)
//! components. Whether two of them are bound is a property of the *type*, not of one species: the
//! package says that an [`InSpeciesTypeBond`] "describes the binding relationship between two
//! binding sites within a species type", and a species of that type therefore inherits the bond.
//!
//! The two ends are [`binding_site1`](InSpeciesTypeBond::binding_site1) and
//! [`binding_site2`](InSpeciesTypeBond::binding_site2), each of which names a
//! [`SpeciesTypeInstance`](crate::multi::SpeciesTypeInstance) or a
//! [`SpeciesTypeComponentIndex`](crate::multi::SpeciesTypeComponentIndex) that ultimately refers to
//! a binding site (rules `multi-21104` and `multi-21105`), and the two may not name the same binding
//! site (rule `multi-21106`).
//!
//! A binding site that participates in a bond is *not* an outward binding site of the species: rule
//! `multi-21306` states the exclusion, and [`Species`](crate::core::Species)'s
//! [`outward_binding_sites`](crate::core::Species::outward_binding_sites) lists only the sites that
//! remain free.
use crate::constants::namespaces::NS_MULTI;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{
    Document, OptionalSbmlProperty, RequiredSbmlProperty, RequiredXmlProperty, XmlElement,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<multi:inSpeciesTypeBond>` element: a bond between two binding sites of one species type.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "inSpeciesTypeBond", namespace = NS_MULTI)]
pub struct InSpeciesTypeBond(XmlElement);

impl InSpeciesTypeBond {
    /// Creates a new `<multi:inSpeciesTypeBond>` element between the two given binding sites.
    pub fn new(document: Document, binding_site1: &SId, binding_site2: &SId) -> Self {
        let bond = InSpeciesTypeBond::new_empty(document);
        bond.binding_site1().set(binding_site1);
        bond.binding_site2().set(binding_site2);
        bond
    }

    /// The `id` attribute of this `<inSpeciesTypeBond>` element, unique among the bonds of the same species type
    /// (rule `multi-10306`).
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_MULTI, NS_MULTI)
    }

    /// The `name` attribute of this `<inSpeciesTypeBond>` element.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_MULTI, NS_MULTI)
    }

    /// The `bindingSite1` attribute of this `<inSpeciesTypeBond>` element: the first end of the bond.
    pub fn binding_site1(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("bindingSite1", NS_MULTI, NS_MULTI)
    }

    /// The `bindingSite2` attribute of this `<inSpeciesTypeBond>` element: the second end of the bond.
    pub fn binding_site2(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("bindingSite2", NS_MULTI, NS_MULTI)
    }
}
