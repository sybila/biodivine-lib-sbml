//! The states of a species: `speciesFeature`, its values, and the `subListOfSpeciesFeatures` group.
//!
//! A [`SpeciesFeature`] is the element a modeller reads when asking "what state is this species in".
//! It names a [`SpeciesFeatureType`](crate::multi::SpeciesFeatureType) of the species type the
//! species references, occurs as often as the species has instances of that state, and lists the
//! actual [`SpeciesFeatureValue`] objects that are set. The distinction the package makes here is
//! the one between a *type* and its *occurrences*, and it is the reason a feature carries an
//! identifier of its own: rule `multi-10309` makes it unique within the species.
//!
//! A species may also *group* features: a [`SubListOfSpeciesFeatures`] holds two or more features
//! and a [`Relation`] that says how to read them together ("and", "or", "not"). That is how the
//! package expresses a species whose state is a disjunction of component states, which a flat list
//! cannot say (rules `multi-21216` and `multi-21208`).
use crate::constants::namespaces::NS_MULTI;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{
    Document, OptionalSbmlChild, OptionalSbmlProperty, RequiredSbmlProperty, RequiredXmlProperty,
    SbmlObject, XmlElement, XmlList, XmlNamedSubtype, XmlPropertyType, XmlSupertype, XmlWrapper,
};
use sbml_macros::{SBase, XmlWrapper};
use std::fmt::Display;

/// The `relation` attribute of a [`SubListOfSpeciesFeatures`]: how its features combine.
///
/// The three values are the three Boolean connectives the package permits (rule `multi-21208` states
/// the type, and rule `multi-21215` permits `and` only when one of the involved features references
/// a feature type whose `occur` is greater than one), and they are an enumeration rather than a
/// string for the reason every value type of this crate is one: the three values are the whole of
/// the type, so a caller that matches on it cannot invent a fourth.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Relation {
    /// All of the features hold.
    And,
    /// At least one of the features holds.
    Or,
    /// The feature does not hold.
    Not,
}

impl Relation {
    /// Every value of this enumeration, in declaration order.
    pub const ALL: &'static [Self] = &[Relation::And, Relation::Or, Relation::Not];
}

impl Display for Relation {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let value = match self {
            Relation::And => "and",
            Relation::Or => "or",
            Relation::Not => "not",
        };
        write!(f, "{value}")
    }
}

impl From<Relation> for String {
    fn from(value: Relation) -> Self {
        value.to_string()
    }
}

impl TryFrom<String> for Relation {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "and" => Ok(Relation::And),
            "or" => Ok(Relation::Or),
            "not" => Ok(Relation::Not),
            _ => Err(format!("Relation '{value}' is not a value of the type.")),
        }
    }
}

impl XmlPropertyType for Relation {
    fn try_get(value: Option<&str>) -> Result<Option<Self>, String> {
        match value {
            Some(value) => Relation::try_from(value.to_string()).map(Some),
            None => Ok(None),
        }
    }

    fn set(&self) -> Option<String> {
        Some(self.to_string())
    }
}

/// A child of a `listOfSpeciesFeatures`: a [`SpeciesFeature`] or a [`SubListOfSpeciesFeatures`].
///
/// The specification defines no common superclass for the two: its own text says that a child of a
/// `listOfSpeciesFeatures` "can be a `SpeciesFeature`, or a `SubListOfSpeciesFeatures` object" (Multi
/// Package, Version 1 Release 2, Section 3.15). This type is the crate's reading type for that
/// sentence, the same way [`AbstractRule`](crate::core::AbstractRule) is the reading type for the
/// three rule elements: it accepts both element names, and `try_downcast` says which one an element
/// is.
///
/// The constructor is suppressed because the first of the two names belongs to
/// [`SpeciesFeature`]: build a feature with [`SpeciesFeature::new`] and a group with
/// [`SubListOfSpeciesFeatures::new`].
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(
    names = ["speciesFeature", "subListOfSpeciesFeatures"],
    namespace = NS_MULTI,
    constructor = false
)]
pub struct AbstractSpeciesFeature(XmlElement);

impl XmlSupertype for AbstractSpeciesFeature {}

/// The `<multi:speciesFeature>` element: the actual state of one component of a species.
///
/// Three attributes carry the meaning:
///
///  * [`species_feature_type`](SpeciesFeature::species_feature_type) names the declaration of the
///    state, which has to belong to the species type of the species the feature is in (rule
///    `multi-21404`);
///  * [`occur`](SpeciesFeature::occur) says how many instances of the state there are, and it may not
///    exceed the `occur` of the declaration (rule `multi-21405`);
///  * [`component`](SpeciesFeature::component) says *which* component of the species the state
///    belongs to, which matters when the same component occurs several times (rule `multi-21406`).
///
/// The states themselves are [`SpeciesFeatureValue`] objects of the required
/// [`values`](SpeciesFeature::values) list.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "speciesFeature", namespace = NS_MULTI)]
pub struct SpeciesFeature(XmlElement);

impl SpeciesFeature {
    /// Creates a new `<multi:speciesFeature>` element with the given `species_feature_type` and
    /// `occur`.
    pub fn new(document: Document, species_feature_type: &SId, occur: u32) -> Self {
        let feature = SpeciesFeature::new_empty(document);
        feature.species_feature_type().set(species_feature_type);
        feature.occur().set(&occur);
        feature
    }

    /// The `id` attribute of this <multi:speciesFeature> element: an identifier for the
    /// occurrence, unique within the species (rule `multi-10309`).
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_MULTI, NS_MULTI)
    }

    /// The `name` attribute of this <multi:speciesFeature> element.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_MULTI, NS_MULTI)
    }

    /// The `speciesFeatureType` attribute of this `<speciesFeature>` element: the declaration of the state, as an
    /// identifier of a [`SpeciesFeatureType`](crate::multi::SpeciesFeatureType).
    pub fn species_feature_type(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("speciesFeatureType", NS_MULTI, NS_MULTI)
    }

    /// The `occur` attribute of this `<speciesFeature>` element: how many instances of the state the species has.
    pub fn occur(&self) -> RequiredSbmlProperty<'_, u32> {
        self.required_package_property("occur", NS_MULTI, NS_MULTI)
    }

    /// The `component` attribute of this `<speciesFeature>` element: the component of the species the state
    /// belongs to, as an identifier of a
    /// [`SpeciesTypeInstance`](crate::multi::SpeciesTypeInstance), a
    /// [`SpeciesTypeComponentIndex`](crate::multi::SpeciesTypeComponentIndex) or the
    /// [`SpeciesType`](crate::multi::SpeciesType) itself.
    ///
    /// The attribute is optional: a species whose type has one instance of the component, and no
    /// component index, does not need it.
    pub fn component(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("component", NS_MULTI, NS_MULTI)
    }

    /// The `listOfSpeciesFeatureValues` child of this element, as a list of
    /// [`SpeciesFeatureValue`]: the states that are set.
    ///
    /// The list is required and it must not be empty (rules `multi-21407` and `multi-21408`); the
    /// accessor answers `None` for a document that omits it, so the rest of the element stays
    /// readable.
    pub fn values(&self) -> OptionalSbmlChild<'_, XmlList<SpeciesFeatureValue>> {
        self.optional_package_child("listOfSpeciesFeatureValues", NS_MULTI, false)
    }
}

impl XmlNamedSubtype<AbstractSpeciesFeature> for SpeciesFeature {}

/// The `<multi:subListOfSpeciesFeatures>` element: a group of features with a [`Relation`].
///
/// A group holds the features directly, without a `listOf` container: its children *are* the
/// [`SpeciesFeature`] objects (rule `multi-21211`), and the package requires at least two of them
/// (rule `multi-21216`). The [`component`](SubListOfSpeciesFeatures::component) attribute says which
/// component of the species the group describes, and the [`relation`](SubListOfSpeciesFeatures::relation)
/// says how the states of the features combine.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "subListOfSpeciesFeatures", namespace = NS_MULTI)]
pub struct SubListOfSpeciesFeatures(XmlElement);

impl SubListOfSpeciesFeatures {
    /// Creates a new `<multi:subListOfSpeciesFeatures>` element with the given `relation`.
    pub fn new(document: Document, relation: Relation) -> Self {
        let group = SubListOfSpeciesFeatures::new_empty(document);
        group.relation().set(&relation);
        group
    }

    /// The `id` attribute of this `<subListOfSpeciesFeatures>` element, unique within the species (rule `multi-10308`).
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_MULTI, NS_MULTI)
    }

    /// The `name` attribute of this `<subListOfSpeciesFeatures>` element.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_MULTI, NS_MULTI)
    }

    /// The `component` attribute of this `<subListOfSpeciesFeatures>` element: the component the grouped features describe.
    pub fn component(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("component", NS_MULTI, NS_MULTI)
    }

    /// The `relation` attribute of this `<subListOfSpeciesFeatures>` element: how the states of the grouped features
    /// combine.
    pub fn relation(&self) -> RequiredSbmlProperty<'_, Relation> {
        self.required_package_property("relation", NS_MULTI, NS_MULTI)
    }

    /// The `speciesFeature` children of this element, in document order.
    ///
    /// The package puts no `listOf` container here: the features are the element's own children,
    /// which is why this accessor answers with a vector and not with an [`XmlList`]. A `notes` or
    /// `annotation` child is not a feature and is not returned.
    pub fn species_features(&self) -> Vec<SpeciesFeature> {
        self.xml_element()
            .child_elements()
            .into_iter()
            .filter(SpeciesFeature::matches_element)
            .map(SpeciesFeature::from)
            .collect()
    }

    /// Appends `feature` as the last `speciesFeature` child of this element.
    ///
    /// The children of the element are its features, so appending is how a group grows; the
    /// `notes` and `annotation` payloads stay where the core specification puts them, before the
    /// features.
    pub fn push_species_feature(&self, feature: SpeciesFeature) {
        XmlList::<SpeciesFeature>::from(self.xml_element().clone()).push(feature);
    }
}

impl XmlNamedSubtype<AbstractSpeciesFeature> for SubListOfSpeciesFeatures {}

/// The `<multi:speciesFeatureValue>` element: one value of a [`SpeciesFeature`].
///
/// The element carries a single attribute, [`value`](SpeciesFeatureValue::value), which names a
/// [`PossibleSpeciesFeatureValue`](crate::multi::PossibleSpeciesFeatureValue) of the feature type
/// the enclosing feature refers to (rule `multi-21504`). A feature with several values says that
/// several of them hold at once, which is how the package expresses a component with more than one
/// site in the same state.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "speciesFeatureValue", namespace = NS_MULTI)]
pub struct SpeciesFeatureValue(XmlElement);

impl SpeciesFeatureValue {
    /// Creates a new `<multi:speciesFeatureValue>` element with the given `value`.
    pub fn new(document: Document, value: &SId) -> Self {
        let feature_value = SpeciesFeatureValue::new_empty(document);
        feature_value.value().set(value);
        feature_value
    }

    /// The `value` attribute of this `<speciesFeatureValue>` element: the identifier of the
    /// [`PossibleSpeciesFeatureValue`](crate::multi::PossibleSpeciesFeatureValue) that holds.
    pub fn value(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("value", NS_MULTI, NS_MULTI)
    }
}
