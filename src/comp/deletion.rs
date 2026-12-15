use crate::comp::SBaseRef;
use crate::constants::namespaces::NS_COMP;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{
    Document, OptionalSbmlProperty, OptionalXmlProperty, XmlElement, XmlNamedSubtype, XmlSubtype,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<deletion>` element of the Comp (Hierarchical Model Composition) package specification: an
/// instruction to remove one component of a submodel when the submodel is instantiated.
///
/// A deletion is an [`SBaseRef`] that names the component to remove, plus an optional identifier and
/// name of its own. What a deletion *means* - the removed object is inaccessible, its children and
/// substructure go with it, and deleting an already deleted object is not an error - belongs to the
/// specification (`Comp Package, Section 3.3.4`, "The `Deletion` class").
///
/// The reference is read through the supertype view: `deletion.upcast().id_ref()`.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "deletion", namespace = NS_COMP)]
pub struct Deletion(XmlElement);

impl XmlNamedSubtype<SBaseRef> for Deletion {}

impl Deletion {
    /// Creates a new `<deletion>` element that refers to the identifier `id_ref`.
    pub fn new(document: Document, id_ref: SId) -> Deletion {
        let deletion = Deletion::new_empty(document);
        deletion.upcast().id_ref().set_some(&id_ref);
        deletion
    }

    /// The `id` attribute of this `<deletion>` element: the identifier of this deletion operation.
    ///
    /// The identifier has no mathematical meaning. It exists so that another construct can name the
    /// deletion, which is what the `deletion` attribute of a
    /// [`ReplacedElement`](crate::comp::ReplacedElement) does - an enclosing model may even delete a
    /// deletion.
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_COMP, NS_COMP)
    }

    /// The `name` attribute of this `<deletion>` element: a human-readable name for the deletion.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_COMP, NS_COMP)
    }
}
