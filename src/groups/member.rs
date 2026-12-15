use crate::constants::namespaces::NS_GROUPS;
use crate::core::sbase::SbmlUtils;
use crate::core::{MetaId, SId};
use crate::xml::{Document, OptionalSbmlProperty, OptionalXmlProperty, XmlElement};
use sbml_macros::{SBase, XmlWrapper};

/// The `<member>` element of the Groups package specification: one reference that makes an object a
/// member of the enclosing `Group`.
///
/// A member names what it refers to in exactly one of two ways (Groups Package, Section 3.5, "The
/// `Member` class"):
///
///  * [`id_ref`](Member::id_ref), an `SId` of the model: the `id` of the component, of another
///    group, or of a `listOfMembers` container of another group;
///  * [`meta_id_ref`](Member::meta_id_ref), an XML `ID`: the `metaid` of any object of the model,
///    which is the way to refer to an object that has no identifier of its own (a rule, for
///    example).
///
/// The two are mutually exclusive and one of them is required (rule `groups-20403`). This crate does
/// not resolve either of them: [`Group::members`](crate::groups::Group::members) hands out the
/// members, and the caller finds the object they name in the model (see the module documentation for
/// a worked example).
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "member", namespace = NS_GROUPS)]
pub struct Member(XmlElement);

impl Member {
    /// Creates a new `<member>` element that refers to the object whose identifier is `id_ref`.
    pub fn new(document: Document, id_ref: SId) -> Member {
        let member = Member::new_empty(document);
        member.id_ref().set_some(&id_ref);
        member
    }

    /// The `id` attribute of this `<member>` element: the identifier of the member *reference*.
    ///
    /// It identifies the reference rather than the referenced object, which is what lets another
    /// member point at this one. It carries no mathematical meaning.
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_GROUPS, NS_GROUPS)
    }

    /// The `name` attribute of this `<member>` element: a human-readable name for the reference.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_GROUPS, NS_GROUPS)
    }

    /// The `idRef` attribute of this `<member>` element: the identifier of the object this member
    /// refers to.
    ///
    /// The value is looked up in the `SId` namespace of the enclosing model, so it names the object
    /// with that `id` (a species, a reaction, a compartment, another group, a `listOfMembers`
    /// container) or nothing. Exactly one of this attribute and [`Member::meta_id_ref`] is set
    /// (rule `groups-20403`), and a value that names no object of the model violates rule
    /// `groups-20405`.
    pub fn id_ref(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("idRef", NS_GROUPS, NS_GROUPS)
    }

    /// The `metaIdRef` attribute of this `<member>` element: the `metaid` of the object this member
    /// refers to.
    ///
    /// The `metaid` is the document-wide identifier every SBML object may carry, which is what makes
    /// an object that has no `id` (a rule, an event assignment) referable from a group. A value that
    /// names no object of the enclosing model violates rule `groups-20406`.
    pub fn meta_id_ref(&self) -> OptionalSbmlProperty<'_, MetaId> {
        self.optional_package_property("metaIdRef", NS_GROUPS, NS_GROUPS)
    }
}
