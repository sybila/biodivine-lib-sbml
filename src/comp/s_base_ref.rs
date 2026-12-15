use crate::constants::namespaces::NS_COMP;
use crate::core::sbase::SbmlUtils;
use crate::core::{MetaId, SId};
use crate::xml::{
    Document, OptionalSbmlChild, OptionalSbmlProperty, OptionalXmlProperty, XmlElement,
    XmlSupertype,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<sBaseRef>` element of the Comp (Hierarchical Model Composition) package specification: a
/// reference to a component of a submodel.
///
/// The class is the machinery behind the package's referencing constructs: [`Port`](crate::comp::Port),
/// [`Deletion`](crate::comp::Deletion), [`ReplacedElement`](crate::comp::ReplacedElement) and [`ReplacedBy`](crate::comp::ReplacedBy) are all derived from it. It is also a
/// concrete element of its own (`Comp Package, Section 3.6`, "The `SBaseRef` class"). A reference
/// says *which* component is meant with exactly one of four mutually exclusive attributes, and it
/// may carry one child of its own kind, which is how a reference reaches into a submodel of a
/// submodel.
///
/// | attribute | refers to | namespace of the value |
/// | --- | --- | --- |
/// | `portRef` | a [`Port`](crate::comp::Port) of the submodel | the `PortSId` values of the submodel |
/// | `idRef` | the `id` of an object of the submodel | the `SId` values of the submodel |
/// | `unitRef` | the `id` of a [`UnitDefinition`](crate::core::UnitDefinition) of the submodel | the `UnitSId` values of the submodel |
/// | `metaIdRef` | the `metaid` of an object of the submodel | the whole document |
///
/// A document may also write the element as `sbaseRef`: the lower-case spelling is deprecated
/// (rule `comp-20711`, "Alternate spelling of 'sBaseRef'") but legal, so this type recognizes both
/// names and the accessors of this crate read either of them. The crate **writes** `sBaseRef`, and
/// that is the spelling a new element is created with.
///
/// The four accessors and the recursive child live here and only here. An object of a derived class
/// reads them through the supertype view - `port.upcast().id_ref()` - so a reference has exactly one
/// canonical way to be read, and a derived class declares only the attributes it adds.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(names = ["sBaseRef", "sbaseRef"], namespace = NS_COMP)]
pub struct SBaseRef(XmlElement);

impl XmlSupertype for SBaseRef {}

impl SBaseRef {
    /// Creates a new `<sBaseRef>` element that refers to the object with the identifier `id_ref`.
    pub fn new(document: Document, id_ref: SId) -> SBaseRef {
        let obj = SBaseRef::new_empty(document);
        obj.id_ref().set_some(&id_ref);
        obj
    }

    /// The `portRef` attribute of this `<sBaseRef>` element: the identifier of the [`Port`](crate::comp::Port) that
    /// stands for the referenced component.
    ///
    /// The value is read as an [`SId`] because the package's `PortSIdRef` is defined as an `SId`
    /// (`Comp Package, Section 3.1.1`, "Type `PortSIdRef`"). What distinguishes it is the namespace
    /// it is resolved in, which is the one of the referenced *submodel*, not of the containing
    /// model.
    pub fn port_ref(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("portRef", NS_COMP, NS_COMP)
    }

    /// The `idRef` attribute of this `<sBaseRef>` element: the identifier of the referenced
    /// component, used when the component has no port of its own.
    pub fn id_ref(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("idRef", NS_COMP, NS_COMP)
    }

    /// The `unitRef` attribute of this `<sBaseRef>` element: the identifier of the
    /// [`UnitDefinition`](crate::core::UnitDefinition) that is referenced.
    ///
    /// The value is a `UnitSId`, which is `SId`-shaped and therefore read as an [`SId`] here, exactly
    /// as the `units` attribute of a core [`Parameter`](crate::core::Parameter) is. The reserved unit
    /// identifiers of SBML Level 3 (Section 3.1.10 of the core specification) are not permitted as
    /// values, because a reserved unit may not be replaced or deleted; that is a rule about the
    /// value's namespace, not a property of the type.
    pub fn unit_ref(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("unitRef", NS_COMP, NS_COMP)
    }

    /// The `metaIdRef` attribute of this `<sBaseRef>` element: the `metaid` of the referenced
    /// component.
    ///
    /// Unlike the three identifier attributes, whose namespace is the referenced submodel, a
    /// `metaid` is unique across the whole document, which is why the value keeps the [`MetaId`]
    /// type here.
    pub fn meta_id_ref(&self) -> OptionalSbmlProperty<'_, MetaId> {
        self.optional_package_property("metaIdRef", NS_COMP, NS_COMP)
    }

    /// The `sBaseRef` child of this `<sBaseRef>` element: the next step of a recursive reference.
    ///
    /// The chain is read from the outside in, as the specification's own example does: a
    /// `<deletion idRef="sub_m2">` with a `<sBaseRef idRef="sub_m1">` child and a further
    /// `<sBaseRef idRef="p1">` inside it deletes the parameter `p1` of the submodel `sub_m1`, which
    /// is itself inside the submodel `sub_m2` (`Comp Package, Section 3.6.2`, "Recursive `SBaseRef`
    /// structures").
    ///
    /// A document may spell the child `sbaseRef` instead. The deprecated spelling is read through
    /// this same accessor (rule `comp-20711`), and a write produces the canonical `sBaseRef`.
    pub fn s_base_ref(&self) -> OptionalSbmlChild<'_, SBaseRef> {
        self.optional_package_child_spelled("sBaseRef", &["sbaseRef"], NS_COMP)
    }
}
