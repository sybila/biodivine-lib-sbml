use crate::constants::namespaces::NS_SBML_CORE;
use crate::core::sbase::SbmlUtils;
use crate::core::{SId, Unit};
use crate::xml::{
    Document, OptionalSbmlChild, RequiredSbmlProperty, RequiredXmlProperty, XmlElement, XmlList,
};
use embed_doc_image::embed_doc_image;
use sbml_macros::{SBase, XmlWrapper};

/// The `<unitDefinition>` element of the SBML core specification.
///
/// <!-- The specification's figure, sized as on every page that shows one: never wider than the page
///      and never upscaled. The selector matches the data URI `embed_doc_image` substitutes. -->
/// <style>
/// img[src^="data:image/svg+xml"] {
///     max-width: 100%;
///     height: auto;
///     display: block;
///     margin: 1rem auto;
/// }
/// </style>
///
/// ![UML class diagram from the SBML specification: `UnitDefinition` and its list of `Unit` objects][sbml-unitdefinition]
#[embed_doc_image("sbml-unitdefinition", "docs-images/uml-unitdefinition.svg")]
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "unitDefinition", namespace = NS_SBML_CORE)]
pub struct UnitDefinition(XmlElement);

impl UnitDefinition {
    /// Creates a new `<unitDefinition>` element with the given `id`.
    pub fn new(document: Document, id: &SId) -> Self {
        let obj = UnitDefinition::new_empty(document);
        obj.id().set(id);
        obj
    }

    /// The `id` attribute of this `<unitDefinition>` element: the identifier unit references name.
    ///
    /// The attribute is required (rule `20419`), so this accessor shadows the optional
    /// [`SBase::id`](crate::core::SBase::id) every element carries, as the accessors of the other
    /// core classes with a required `id` do. A Level 1 document identifies a unit definition by
    /// its `name` instead, as it does a compartment or a species.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_sbml_property("id")
    }

    /// The `listOfUnits` child of this `<unitDefinition>` element, as a list of [`Unit`].
    pub fn units(&self) -> OptionalSbmlChild<'_, XmlList<Unit>> {
        self.optional_sbml_child("listOfUnits")
    }
}
