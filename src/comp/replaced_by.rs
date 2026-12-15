use crate::comp::SBaseRef;
use crate::constants::namespaces::NS_COMP;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{
    Document, OptionalXmlProperty, RequiredSbmlProperty, RequiredXmlProperty, XmlElement,
    XmlNamedSubtype, XmlSubtype,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<replacedBy>` element of the Comp (Hierarchical Model Composition) package specification: a
/// statement that the object holding it is replaced by a component of a submodel.
///
/// It is the converse of [`ReplacedElement`](crate::comp::ReplacedElement), and the two differ in
/// more than direction. A `replacedBy` carries no conversion factor - the modeler knows the scale of
/// the object being pointed to and writes the references to match - and it may not point into a
/// package namespace other than the one the holding object belongs to, because a tool that
/// understands only one package has to be able to follow the reference (`Comp Package, Section
/// 3.4.4`, "The `ReplacedBy` class").
///
/// The core `id` of the holding object stays [`SBase::id`](crate::core::SBase::id): a `replacedBy`
/// adds no identifier of its own. The reference it makes is read through the supertype view, for
/// example `replaced_by.upcast().port_ref()`.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "replacedBy", namespace = NS_COMP)]
pub struct ReplacedBy(XmlElement);

impl XmlNamedSubtype<SBaseRef> for ReplacedBy {}

impl ReplacedBy {
    /// Creates a new `<replacedBy>` element that replaces the holder with the port `port_ref` of the
    /// submodel `submodel_ref`.
    pub fn new(document: Document, submodel_ref: SId, port_ref: SId) -> ReplacedBy {
        let replaced_by = ReplacedBy::new_empty(document);
        replaced_by.submodel_ref().set(&submodel_ref);
        replaced_by.upcast().port_ref().set_some(&port_ref);
        replaced_by
    }

    /// The `submodelRef` attribute of this `<replacedBy>` element: the identifier of the
    /// [`Submodel`](crate::comp::Submodel) that holds the object replacing this one.
    ///
    /// As on a [`ReplacedElement`](crate::comp::ReplacedElement), the submodel establishes the
    /// namespace the inherited reference attributes are resolved in; rule `comp-21103` requires the
    /// attribute, and rule `comp-21104` requires the value to name a
    /// [`Submodel`](crate::comp::Submodel) of the holding object's own model.
    pub fn submodel_ref(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("submodelRef", NS_COMP, NS_COMP)
    }
}
