//! The `outwardBindingSite` class: a binding site of a species that is not bound inside it.
//!
//! A binding site of a species can be in three situations, and the package separates them by where
//! the fact is written:
//!
//!  * the site is bound to another site *inside* the species: the species type declares it as an
//!    [`InSpeciesTypeBond`](crate::multi::InSpeciesTypeBond);
//!  * the site is bound to a site of another species: the *rule* that forms the bond says so, and a
//!    [`SpeciesTypeComponentMapInProduct`](crate::multi::SpeciesTypeComponentMapInProduct) records
//!    which component of the reactant becomes which component of the product;
//!  * the site is free: it is an [`OutwardBindingSite`] of the species, with a
//!    [`binding_status`](OutwardBindingSite::binding_status) that says whether it is free or merely
//!    not fixed by the document.
//!
//! The element is what a tool that matches rules against a compartment of species reads: the
//! outward sites are the ones a candidate partner can bind to, and
//! [`component`](OutwardBindingSite::component) says which component of the species type the site
//! is (rule `multi-21305`).
use crate::constants::namespaces::NS_MULTI;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{
    Document, OptionalSbmlProperty, OptionalXmlProperty, RequiredSbmlProperty, RequiredXmlProperty,
    XmlElement,
};
use sbml_macros::{SBase, XmlWrapper};
use std::fmt::Display;

/// The `bindingStatus` attribute of an [`OutwardBindingSite`]: whether the site is bound.
///
/// The three values are the whole of the type (rule `multi-21304` states it). `unbound` and `bound`
/// are facts about this species in the model as it stands; `either` says that the document does not
/// decide, which is what a species in a rule of a rule-based model states about a site the rule does
/// not constrain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BindingStatus {
    /// The site is bound to another species.
    Bound,
    /// The site is not bound.
    Unbound,
    /// The document does not say whether the site is bound.
    Either,
}

impl BindingStatus {
    /// Every value of this enumeration, in declaration order.
    pub const ALL: &'static [Self] = &[
        BindingStatus::Bound,
        BindingStatus::Unbound,
        BindingStatus::Either,
    ];
}

impl Display for BindingStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let value = match self {
            BindingStatus::Bound => "bound",
            BindingStatus::Unbound => "unbound",
            BindingStatus::Either => "either",
        };
        write!(f, "{value}")
    }
}

impl From<BindingStatus> for String {
    fn from(value: BindingStatus) -> Self {
        value.to_string()
    }
}

impl TryFrom<String> for BindingStatus {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "bound" => Ok(BindingStatus::Bound),
            "unbound" => Ok(BindingStatus::Unbound),
            "either" => Ok(BindingStatus::Either),
            _ => Err(format!(
                "BindingStatus '{value}' is not a value of the type."
            )),
        }
    }
}

impl crate::xml::XmlPropertyType for BindingStatus {
    fn try_get(value: Option<&str>) -> Result<Option<Self>, String> {
        match value {
            Some(value) => BindingStatus::try_from(value.to_string()).map(Some),
            None => Ok(None),
        }
    }

    fn set(&self) -> Option<String> {
        Some(self.to_string())
    }
}

/// The `<multi:outwardBindingSite>` element: a binding site of a species that is not bound inside it.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "outwardBindingSite", namespace = NS_MULTI)]
pub struct OutwardBindingSite(XmlElement);

impl OutwardBindingSite {
    /// Creates a new `<multi:outwardBindingSite>` element with the given `binding_status` and
    /// `component`.
    pub fn new(document: Document, binding_status: BindingStatus, component: &SId) -> Self {
        let site = OutwardBindingSite::new_empty(document);
        site.binding_status().set_some(&binding_status);
        site.component().set(component);
        site
    }

    /// The `id` attribute of this `<outwardBindingSite>` element, which the package permits and does
    /// not require (rule `multi-21303`).
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_MULTI, NS_MULTI)
    }

    /// The `name` attribute of this `<outwardBindingSite>` element.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_MULTI, NS_MULTI)
    }

    /// The `bindingStatus` attribute of this `<outwardBindingSite>` element, when the document
    /// writes one: whether the site is bound.
    ///
    /// Rule `multi-21303` makes the attribute required together with `component`, and the accessor
    /// is optional anyway: the corpus's own pass documents state an outward binding site with a
    /// component and no status (`multi-21213-pass-00-01`, `multi-21305-pass-00-01`), so a required
    /// read would panic on a document the crate accepts and does not report. The requirement is the
    /// one the crate's rule tables leave unchecked on purpose, and [`crate::multi`] names the
    /// omission beside the rules this crate does not report.
    pub fn binding_status(&self) -> OptionalSbmlProperty<'_, BindingStatus> {
        self.optional_package_property("bindingStatus", NS_MULTI, NS_MULTI)
    }

    /// The `component` attribute of this `<outwardBindingSite>` element: the binding site component of the species
    /// type, as an identifier of a [`SpeciesTypeInstance`](crate::multi::SpeciesTypeInstance), a
    /// [`SpeciesTypeComponentIndex`](crate::multi::SpeciesTypeComponentIndex) or the
    /// [`SpeciesType`](crate::multi::SpeciesType) itself.
    pub fn component(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("component", NS_MULTI, NS_MULTI)
    }
}
