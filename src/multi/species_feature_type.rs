//! The `speciesFeatureType` declaration and the values it permits.
//!
//! A component of a species type ([`SpeciesTypeInstance`](crate::multi::SpeciesTypeInstance)) is
//! described by a *feature type*: "this component has a phosphorylation state", "this component can
//! carry up to three phosphate groups". The feature type declares the states and their names, and a
//! [`SpeciesFeature`](crate::multi::SpeciesFeature) of a species picks the actual state out of that
//! declaration.
//!
//! The split matters when a reader looks at a document: a feature type says what is *possible*, and
//! a feature says what *is*. The permitted values are
//! [`PossibleSpeciesFeatureValue`] objects, and each of them carries an identifier, a name and an
//! optional reference to a [`Parameter`](crate::core::Parameter) of the model that gives it a
//! numeric meaning (rule `multi-20704` requires the parameter to exist).
use crate::constants::namespaces::NS_MULTI;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{
    Document, OptionalSbmlChild, OptionalSbmlProperty, RequiredSbmlProperty, RequiredXmlProperty,
    XmlElement, XmlList,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<multi:speciesFeatureType>` element: one kind of state a component can be in.
///
/// The [`occur`](SpeciesFeatureType::occur) attribute is the number of *instances* of the state the
/// declaring component has: a feature type with `occur="3"` says that the component carries three
/// copies of the state, and the [`SpeciesFeature`](crate::multi::SpeciesFeature) that refers to it
/// may occur at most that often (rule `multi-21405`).
///
/// The element is the parent of the feature values, which is why a reader that wants to know the
/// states of a species follows two steps: the species feature names its feature type by identifier,
/// and the feature type lists the values ([`SpeciesFeatureType::possible_species_feature_values`]).
/// The example in the [module documentation](crate::multi) walks exactly that path.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "speciesFeatureType", namespace = NS_MULTI)]
pub struct SpeciesFeatureType(XmlElement);

impl SpeciesFeatureType {
    /// Creates a new `<multi:speciesFeatureType>` element with the given `id` and `occur`.
    pub fn new(document: Document, id: &SId, occur: u32) -> Self {
        let feature_type = SpeciesFeatureType::new_empty(document);
        feature_type.id().set(id);
        feature_type.occur().set(&occur);
        feature_type
    }

    /// The `id` attribute of this `<speciesFeatureType>` element: the identifier a
    /// [`SpeciesFeature`](crate::multi::SpeciesFeature) names in its `multi:speciesFeatureType`
    /// attribute.
    ///
    /// The value is unique among the feature types of the same species type (rule `multi-10307`).
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("id", NS_MULTI, NS_MULTI)
    }

    /// The `name` attribute of this `<speciesFeatureType>` element.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_MULTI, NS_MULTI)
    }

    /// The `occur` attribute of this `<speciesFeatureType>` element: how many instances of the
    /// state the component has.
    ///
    /// The value is a positive integer (rule `multi-20604`), and a species feature that refers to
    /// this type may not occur more often than this (rule `multi-21405`).
    pub fn occur(&self) -> RequiredSbmlProperty<'_, u32> {
        self.required_package_property("occur", NS_MULTI, NS_MULTI)
    }

    /// The `listOfPossibleSpeciesFeatureValues` child of this element, as a list of
    /// [`PossibleSpeciesFeatureValue`]: the states this feature type permits.
    ///
    /// The list is required by the specification, and a document without it is reported under rule
    /// `multi-20605`; the accessor answers `None` for such a document rather than failing, so a
    /// caller can still read what is there. An empty list is reported under rule `multi-20608`.
    pub fn possible_species_feature_values(
        &self,
    ) -> OptionalSbmlChild<'_, XmlList<PossibleSpeciesFeatureValue>> {
        self.optional_package_child("listOfPossibleSpeciesFeatureValues", NS_MULTI, false)
    }
}

/// The `<multi:possibleSpeciesFeatureValue>` element: one permitted state of a feature type.
///
/// The identifier is what a [`SpeciesFeatureValue`](crate::multi::SpeciesFeatureValue) of a species
/// names, so a state of a component in a document is always one of the identifiers of this list and
/// never a free string (rule `multi-21504`).
///
/// A value that stands for a number carries the parameter that gives it that number in
/// [`numeric_value`](PossibleSpeciesFeatureValue::numeric_value), rather than a literal: the numeric
/// meaning of a state is then part of the model's mathematics, and a tool that changes the parameter
/// changes the model.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "possibleSpeciesFeatureValue", namespace = NS_MULTI)]
pub struct PossibleSpeciesFeatureValue(XmlElement);

impl PossibleSpeciesFeatureValue {
    /// Creates a new `<multi:possibleSpeciesFeatureValue>` element with the given `id`.
    pub fn new(document: Document, id: &SId) -> Self {
        let value = PossibleSpeciesFeatureValue::new_empty(document);
        value.id().set(id);
        value
    }

    /// The `id` attribute of this `<possibleSpeciesFeatureValue>` element: the value a
    /// [`SpeciesFeatureValue`](crate::multi::SpeciesFeatureValue) names.
    ///
    /// The value takes part in the identifier namespace of the model (rule `multi-10301` lists this
    /// class), and its syntax is an `SId` (rule `multi-10302`).
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("id", NS_MULTI, NS_MULTI)
    }

    /// The `name` attribute of this `<possibleSpeciesFeatureValue>` element.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_MULTI, NS_MULTI)
    }

    /// The `numericValue` attribute of this `<possibleSpeciesFeatureValue>` element: the identifier of the
    /// [`Parameter`](crate::core::Parameter) that gives this state a numeric meaning.
    ///
    /// Rule `multi-20704` requires the identifier to name a parameter of the same model; this
    /// accessor does not resolve it, because the parameter list is the caller's to search.
    pub fn numeric_value(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("numericValue", NS_MULTI, NS_MULTI)
    }
}
