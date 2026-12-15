use crate::comp::SBaseRef;
use crate::constants::namespaces::NS_COMP;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{
    Document, OptionalSbmlProperty, OptionalXmlProperty, RequiredSbmlProperty, RequiredXmlProperty,
    XmlElement, XmlNamedSubtype, XmlSubtype,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<port>` element of the Comp (Hierarchical Model Composition) package specification: a named
/// interface through which other models interact with a [`Submodel`](crate::comp::Submodel).
///
/// A port is the modeler's statement "this is a point through which this model is meant to be
/// connected". The package does not enforce the use of ports - they are an advisory construct - and
/// what a port corresponds to is said by the attributes it inherits from [`SBaseRef`]
/// (`Comp Package, Section 3.2.3`, "The `Port` class").
///
/// The inherited references are read through the supertype view: `port.upcast().id_ref()` names the
/// component the port exposes.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "port", namespace = NS_COMP)]
pub struct Port(XmlElement);

impl XmlNamedSubtype<SBaseRef> for Port {}

impl Port {
    /// Creates a new `<port>` element with the given `id` that refers to the identifier `id_ref`.
    pub fn new(document: Document, id: SId, id_ref: SId) -> Port {
        let port = Port::new_empty(document);
        port.id().set(&id);
        port.upcast().id_ref().set_some(&id_ref);
        port
    }

    /// The `id` attribute of this `<port>` element: the port identifier, of the package's own
    /// `PortSId` type.
    ///
    /// The value lives in a namespace of its own inside its model (`Comp Package, Section 3.2.1`),
    /// so a port identifier may repeat an `SId` of the same model without a collision. This accessor
    /// reads `comp:id`, which is the attribute a port carries; the core `id` attribute of
    /// [`SBase`](crate::core::SBase) is a different attribute and is not part of a port's content
    /// model.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("id", NS_COMP, NS_COMP)
    }

    /// The `name` attribute of this `<port>` element: a human-readable name for the port.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_COMP, NS_COMP)
    }
}
