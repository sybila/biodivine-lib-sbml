//! The `speciesTypeComponentIndex` class: a name for one occurrence of a repeated component.
//!
//! Two instances of the same species type inside one species type are two components with one
//! declaration: the instances are distinct by their identifiers, but a state or a bond has to say
//! which *occurrence* it means when the same component occurs several times. A
//! [`SpeciesTypeComponentIndex`] gives that occurrence a name of its own, names the component it
//! indexes in [`component`](SpeciesTypeComponentIndex::component), and, where the component is
//! itself composed, names the parent occurrence in
//! [`identifying_parent`](SpeciesTypeComponentIndex::identifying_parent).
//!
//! The class is the one the specification's own uniqueness example needs
//! (`sbml-level-3/version-1/multi/spec/latex_src/examples/SpeciesTypeUniquenessExample1.xml`): one
//! species type contains two instances of a type that itself contains two binding sites, and the
//! four binding sites are told apart by four component indexes.
use crate::constants::namespaces::NS_MULTI;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{
    Document, OptionalSbmlProperty, RequiredSbmlProperty, RequiredXmlProperty, XmlElement,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<multi:speciesTypeComponentIndex>` element: a name for one occurrence of a component.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "speciesTypeComponentIndex", namespace = NS_MULTI)]
pub struct SpeciesTypeComponentIndex(XmlElement);

impl SpeciesTypeComponentIndex {
    /// Creates a new `<multi:speciesTypeComponentIndex>` element with the given `id` for the
    /// component `component`.
    pub fn new(document: Document, id: &SId, component: &SId) -> Self {
        let index = SpeciesTypeComponentIndex::new_empty(document);
        index.id().set(id);
        index.component().set(component);
        index
    }

    /// The `id` attribute of this `<speciesTypeComponentIndex>` element: how a state, a bond or an outward binding site
    /// names this occurrence.
    ///
    /// The value is unique among the component indexes of the same species type (rule
    /// `multi-10305`).
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("id", NS_MULTI, NS_MULTI)
    }

    /// The `name` attribute of this `<speciesTypeComponentIndex>` element.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_MULTI, NS_MULTI)
    }

    /// The `component` attribute of this `<speciesTypeComponentIndex>` element: the identifier of the
    /// [`SpeciesTypeInstance`](crate::multi::SpeciesTypeInstance), of another
    /// [`SpeciesTypeComponentIndex`] or of the [`SpeciesType`](crate::multi::SpeciesType) this
    /// occurrence belongs to (rule `multi-20904` states the permitted targets).
    pub fn component(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("component", NS_MULTI, NS_MULTI)
    }

    /// The `identifyingParent` attribute of this `<speciesTypeComponentIndex>` element: the identifier of the component
    /// occurrence that *contains* this one.
    ///
    /// The attribute is what tells two equally named components of two equally named parents apart,
    /// and rule `multi-20907` requires it to name a component of the same species type.
    pub fn identifying_parent(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("identifyingParent", NS_MULTI, NS_MULTI)
    }
}
