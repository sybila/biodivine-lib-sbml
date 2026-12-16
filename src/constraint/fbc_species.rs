use crate::constants::namespaces::NS_FBC;
use crate::constants::namespaces::NS_SBML_CORE;
use crate::core::sbase::SbmlUtils;
use crate::core::{SId, Species};
use crate::xml::{OptionalSbmlProperty, RequiredSbmlProperty, XmlElement, XmlNamedSubtype};
use sbml_macros::{SBase, XmlWrapper};

/// The Flux Balance Constraints view of a core `<species>` element: the `fbc:charge` and
/// `fbc:chemicalFormula` attributes the package adds to it (rule `fbc-20301`, which states the
/// whole attribute set).
///
/// The element is a core species in every other respect - the wrapper exists because the package
/// attributes live in the FBC namespace, which the core [`Species`]
/// accessors do not read - and a species of any document that declares the package is one of
/// these, reached through a cast from the core type.
#[derive(Clone, Debug, PartialEq, Eq, SBase, XmlWrapper)]
#[sbml_object(name = "species", namespace = NS_SBML_CORE)]
pub struct FbcSpecies(XmlElement);

impl XmlNamedSubtype<Species> for FbcSpecies {}

impl FbcSpecies {
    /// The `id` attribute of this `<species>` element, read exactly as [`Species::id`] reads it.
    ///
    /// The package view carries its own accessor because the attribute is required (rule `20623`)
    /// and the inherited [`SBase::id`](crate::core::SBase::id) is optional, which would make a
    /// required attribute look optional to anything reading the view.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_sbml_property("id")
    }

    /// The `charge` attribute of this `<species>` element.
    pub fn charge(&self) -> OptionalSbmlProperty<'_, u32> {
        self.optional_package_property("charge", NS_FBC, NS_FBC)
    }
    /// The `chemicalFormula` attribute of this `<species>` element.
    pub fn formula(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("chemicalFormula", NS_FBC, NS_FBC)
    }
}
