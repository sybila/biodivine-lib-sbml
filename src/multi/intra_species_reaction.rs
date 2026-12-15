//! The `intraSpeciesReaction` class: a reaction that happens inside one species.
//!
//! The core specification says that a reaction consumes and produces species of a compartment. The
//! package adds a second reading for a reaction that happens *inside* a single species: a bond
//! forms or breaks between two components of one composed species, so the reactant and the product
//! are components of the same species rather than species of the compartment (Multi Package,
//! Version 1 Release 2, Section 3.21).
//!
//! The element is written as a child of the model's `listOfReactions` with the package's own name:
//! `<multi:intraSpeciesReaction>` instead of `<reaction>`. Its content model is the content model of
//! a reaction, so the crate reads it as a [`Reaction`] view: `upcast` gives the reactants, products,
//! modifiers, the kinetic law and the core attributes, all of which stay in the core namespace
//! (`sbml-level-3/version-1/multi/spec/latex_src/examples/simmune_Ecad.xml` writes one).
//!
//! The two elements cannot be told apart by a typed accessor on the model, because the model has one
//! `listOfReactions` list: read it with [`Model::reactions`](crate::core::Model::reactions) and
//! downcast every item with `try_downcast`, which succeeds for a `<multi:intraSpeciesReaction>` and
//! fails for a core `<reaction>`. A reaction of the core that takes part in a species' interior
//! states the fact in its own `multi:isIntraSpeciesReaction` attribute
//! ([`Reaction::is_intra_species_reaction`](crate::core::Reaction::is_intra_species_reaction)), which
//! is the other half of the package's treatment of reactions.
use crate::constants::namespaces::NS_MULTI;
use crate::core::sbase::SbmlUtils;
use crate::core::{Reaction, SId};
use crate::xml::{
    Document, OptionalSbmlProperty, OptionalXmlProperty, SbmlObject, XmlElement, XmlSubtype,
    XmlWrapper,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<multi:intraSpeciesReaction>` element: a reaction that happens inside one species.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "intraSpeciesReaction", namespace = NS_MULTI)]
pub struct IntraSpeciesReaction(XmlElement);

impl IntraSpeciesReaction {
    /// Creates a new `<multi:intraSpeciesReaction>` element with the given `id` in `compartment`,
    /// and `reversible` set to `false` (the attribute is required on the core element this one
    /// shares its content model with, and a new reaction is not reversible).
    pub fn new(document: Document, id: &SId, compartment: &SId) -> Self {
        let reaction = IntraSpeciesReaction::new_empty(document);
        reaction.id().set_some(id);
        reaction.compartment().set_some(compartment);
        reaction.reversible().set_some(&false);
        reaction
    }

    /// The `id` attribute of this element.
    ///
    /// The attribute is the core one: the package adds the element name, not a second identifier
    /// namespace, so the value takes part in the identifier uniqueness of the model exactly as the
    /// identifier of a reaction does.
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_sbml_property("id")
    }

    /// The `compartment` attribute of this element: the compartment the reaction is located in.
    pub fn compartment(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_sbml_property("compartment")
    }

    /// The `reversible` attribute of this element.
    pub fn reversible(&self) -> OptionalSbmlProperty<'_, bool> {
        self.optional_sbml_property("reversible")
    }
}

impl XmlSubtype<Reaction> for IntraSpeciesReaction {
    fn try_cast_from_super(value: &Reaction) -> Option<Self> {
        // The element name and the namespace are the whole of the difference between this class and
        // a core reaction, so the check is the identity check of the type.
        Self::matches_element(value.xml_element()).then(|| Self::from(value.xml_element().clone()))
    }
}
