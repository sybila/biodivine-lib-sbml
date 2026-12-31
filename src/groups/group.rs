use crate::constants::namespaces::NS_GROUPS;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::groups::Member;
use crate::xml::{
    Document, OptionalSbmlChild, OptionalSbmlProperty, RequiredSbmlProperty, RequiredXmlProperty,
    XmlChild, XmlElement, XmlList, XmlProperty, XmlPropertyType,
};
use sbml_macros::{SBase, XmlWrapper};
use std::fmt::Display;

/// The `groups:kind` of a [`Group`]: what the grouping of its members means.
///
/// The package defines the value space rather than a structure: the type is Section 3.2, "Type
/// `GroupKind`", of the Groups Package, and what the values mean is Section 3.3.2, "The `kind`
/// attribute". The three values are the three relationships a modeller can state without
/// saying anything else about the model:
///
///  * [`Classification`](GroupKind::Classification): the members have an *is-a* relation to the
///    group. A group of ATP would collect the species that are pools of ATP in different
///    compartments.
///  * [`Partonomy`](GroupKind::Partonomy): the members have a *part-of* relation to the group. A
///    group could stand for a cellular structure whose parts are the compartments it contains.
///  * [`Collection`](GroupKind::Collection): the grouping is a convenience with no implied relation,
///    used to talk about several unrelated components at once (a phenotype, for example).
///
/// The type is an enumeration rather than a string for the same reason [`FbcType`] is one: the three
/// values are the whole of the type, so a caller that matches on it cannot invent a fourth. A value
/// outside the set does not parse, which is why the rule that reports it (`groups-20305`) is a row of
/// the value-rule table rather than a consequence of this read.
///
/// [`FbcType`]: crate::constraint::FbcType
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GroupKind {
    /// The members are instances of the group: an *is-a* relation.
    Classification,
    /// The members are parts of the group: a *part-of* relation.
    Partonomy,
    /// The grouping implies no relation between the members.
    Collection,
}

impl GroupKind {
    /// Every value of this enumeration, in declaration order.
    pub const ALL: &'static [Self] = &[
        GroupKind::Classification,
        GroupKind::Partonomy,
        GroupKind::Collection,
    ];
}

impl Display for GroupKind {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let value = match self {
            GroupKind::Classification => "classification",
            GroupKind::Partonomy => "partonomy",
            GroupKind::Collection => "collection",
        };
        write!(f, "{value}")
    }
}

impl From<GroupKind> for String {
    fn from(value: GroupKind) -> Self {
        value.to_string()
    }
}

impl TryFrom<String> for GroupKind {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "classification" => Ok(GroupKind::Classification),
            "partonomy" => Ok(GroupKind::Partonomy),
            "collection" => Ok(GroupKind::Collection),
            _ => Err(format!("GroupKind '{value}' is not a value of the type.")),
        }
    }
}

impl XmlPropertyType for GroupKind {
    fn try_get(value: Option<&str>) -> Result<Option<Self>, String> {
        match value {
            Some(value) => match GroupKind::try_from(value.to_string()) {
                Ok(kind) => Ok(Some(kind)),
                Err(message) => Err(message),
            },
            None => Ok(None),
        }
    }

    fn set(&self) -> Option<String> {
        Some(self.to_string())
    }
}

/// The `<group>` element of the Groups package specification: a set of model components that belong
/// together, with a [`kind`](Group::kind) that says how.
///
/// The package is deliberately semantics-free: a group states membership and the *kind* of
/// relationship, and nothing else about the model follows from it. Nothing in the mathematics of the
/// model changes, which is why a document that uses the package declares it with
/// `groups:required="false"` (rule `groups-20103`), and why an interpreter that ignores the package
/// reads a valid model.
///
/// What the package does give you is a way to name a set of components. A model of a metabolic
/// network can put all the species and reactions of one pathway into a group and annotate the group
/// once, instead of copying the same annotation onto every component; the group then answers "which
/// components belong to this pathway" with [`Group::members`], and nesting answers it for larger
/// sets (Groups Package, Section 4, "The semantics of groups").
///
/// The members are references rather than containment: a [`Member`] names the component it makes a
/// member by `groups:idRef` or by `groups:metaIdRef`, and this crate does not resolve the name for
/// you (see the module documentation).
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "group", namespace = NS_GROUPS)]
pub struct Group(XmlElement);

impl Group {
    /// Creates a new `<group>` element with the given `kind`.
    ///
    /// The identifier is optional in the package, so a group created this way has none: set one with
    /// [`Group::id`] when another construct has to name the group.
    pub fn new(document: Document, kind: GroupKind) -> Group {
        let group = Group::new_empty(document);
        group.kind().set(&kind);
        group
    }

    /// The `id` attribute of this `<group>` element: the identifier of the group.
    ///
    /// The identifier is an `SId` of the containing model, and it carries no mathematical meaning: a
    /// member of another group may name this group through `groups:idRef`, which is how groups
    /// nest.
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_GROUPS, NS_GROUPS)
    }

    /// The `name` attribute of this `<group>` element: a human-readable name for the group.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_GROUPS, NS_GROUPS)
    }

    /// The `kind` attribute of this `<group>` element: how the members belong to the group.
    ///
    /// The attribute is required, so the typed read of a document that states no kind panics; a
    /// document like that is reported by rule `groups-20303` and its group is not walked.
    pub fn kind(&self) -> RequiredSbmlProperty<'_, GroupKind> {
        self.required_package_property("kind", NS_GROUPS, NS_GROUPS)
    }

    /// The `listOfMembers` child of this `<group>` element, as a list of [`Member`].
    ///
    /// The container carries an optional identifier and name of its own, which is the shorthand the
    /// package provides for "all the members of this group at once": a `Member` of another group can
    /// name the container instead of naming each member, and the members of the list then belong to
    /// both groups (Groups Package, Section 3.4, "The `ListOfMembers` class"). Read them with
    /// [`Group::member_list_id`] and [`Group::member_list_name`].
    pub fn members(&self) -> OptionalSbmlChild<'_, XmlList<Member>> {
        self.optional_package_child("listOfMembers", NS_GROUPS, false)
    }

    /// The `groups:id` of this group's `listOfMembers` child, if the group has one.
    ///
    /// The value is a *value* accessor rather than a property handle for the reason
    /// [`Model::active_objective`](crate::core::Model::active_objective) gives: the attribute
    /// belongs to the container, and [`Group::members`] hands out the `XmlList` over it rather than a
    /// type of its own, so a handle cannot borrow the element. `None` means either that the group has
    /// no `listOfMembers` child or that the container carries no identifier, and a value that is not
    /// a valid `SId` also reads as `None`.
    pub fn member_list_id(&self) -> Option<SId> {
        let list = self.members().get_raw()?;
        OptionalSbmlProperty::<SId>::new(&list, "id", NS_GROUPS, NS_GROUPS)
            .get_checked()
            .ok()
            .flatten()
    }

    /// The `groups:name` of this group's `listOfMembers` child, if the group has one.
    ///
    /// The counterpart of [`Group::member_list_id`], with the same two meanings of `None`.
    pub fn member_list_name(&self) -> Option<String> {
        let list = self.members().get_raw()?;
        OptionalSbmlProperty::<String>::new(&list, "name", NS_GROUPS, NS_GROUPS)
            .get_checked()
            .ok()
            .flatten()
    }
}
