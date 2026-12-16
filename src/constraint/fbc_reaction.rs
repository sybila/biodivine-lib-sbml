use crate::constants::namespaces::NS_FBC;
use crate::constants::namespaces::NS_SBML_CORE;
use crate::constraint::gene_product_association::GeneProductAssociation;
use crate::core::sbase::SbmlUtils;
use crate::core::{Reaction, SId};
use crate::xml::{
    OptionalSbmlChild, OptionalSbmlProperty, RequiredSbmlProperty, XmlElement, XmlNamedSubtype,
};
use sbml_macros::{SBase, XmlWrapper};

/// The Flux Balance Constraints view of a core `<reaction>` element: the `fbc:lowerFluxBound` and
/// `fbc:upperFluxBound` attributes and the `geneProductAssociation` child the package adds to it
/// (rules `fbc-20701` and `fbc-20702`).
///
/// The element is a core reaction in every other respect - the wrapper exists because the
/// package attributes live in the FBC namespace, which the core
/// [`Reaction`] accessors do not read - and a reaction of any document
/// that declares the package is one of these, reached through a cast from the core type.
#[derive(Clone, Debug, PartialEq, Eq, SBase, XmlWrapper)]
#[sbml_object(name = "reaction", namespace = NS_SBML_CORE)]
pub struct FbcReaction(XmlElement);

impl XmlNamedSubtype<Reaction> for FbcReaction {}

impl FbcReaction {
    /// The `id` attribute of this `<reaction>` element, read exactly as [`Reaction::id`] reads it.
    ///
    /// The package view carries its own accessor because the attribute is required (rule `21110`)
    /// and the inherited [`SBase::id`](crate::core::SBase::id) is optional, which would make a
    /// required attribute look optional to anything reading the view.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_sbml_property("id")
    }

    /// The `lowerFluxBound` attribute of this `<reaction>` element.
    pub fn lower_flux_bound(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("lowerFluxBound", NS_FBC, NS_FBC)
    }
    /// The `upperFluxBound` attribute of this `<reaction>` element.
    pub fn upper_flux_bound(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("upperFluxBound", NS_FBC, NS_FBC)
    }
    /// The `geneProductAssociation` child of this `<reaction>` element.
    pub fn gene_product_association(&self) -> OptionalSbmlChild<'_, GeneProductAssociation> {
        self.optional_package_child("geneProductAssociation", NS_FBC, false)
    }
}
