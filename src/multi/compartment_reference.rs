//! The `compartmentReference` class: the occurrence of a compartment type inside a compartment.
//!
//! The package gives compartments a type/instance split, exactly as it does for species. A
//! compartment whose `multi:isType` is `true` declares a type: a compartment that can occur several
//! times inside its parent (a mitochondrion type in a cell, say). Each occurrence is a
//! [`CompartmentReference`] of the parent compartment, with the identifier the package composes from
//! ([`id`](CompartmentReference::id)) and a
//! [`compartment`](CompartmentReference::compartment) attribute that names the compartment type it
//! instantiates (rule `multi-22004`).
//!
//! The declarations come in pairs, and the package states three constraints a reader should expect
//! to see in a document: the referenced compartment must have the same `multi:isType` as its parent
//! (rule `multi-20304`), two references to the same compartment must be told apart by an identifier
//! (rule `multi-22005`), and a compartment may not contain itself through a chain of references
//! (rule `multi-22006`).
use crate::constants::namespaces::NS_MULTI;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{
    Document, OptionalSbmlProperty, RequiredSbmlProperty, RequiredXmlProperty, XmlElement,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<multi:compartmentReference>` element: one occurrence of a compartment type.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "compartmentReference", namespace = NS_MULTI)]
pub struct CompartmentReference(XmlElement);

impl CompartmentReference {
    /// Creates a new `<multi:compartmentReference>` element that instantiates `compartment`.
    pub fn new(document: Document, compartment: &SId) -> Self {
        let reference = CompartmentReference::new_empty(document);
        reference.compartment().set(compartment);
        reference
    }

    /// The `id` attribute of this `<compartmentReference>` element, unique within the compartment it belongs to
    /// (rule `multi-10310`).
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_MULTI, NS_MULTI)
    }

    /// The `name` attribute of this `<compartmentReference>` element.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_MULTI, NS_MULTI)
    }

    /// The `compartment` attribute of this `<compartmentReference>` element: the identifier of the compartment type
    /// this reference instantiates.
    pub fn compartment(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("compartment", NS_MULTI, NS_MULTI)
    }
}
