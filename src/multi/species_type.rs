//! The `speciesType` hierarchy: the structure a species is made of.
//!
//! The core specification says that a species is an amount of one substance in one compartment. The
//! `multi` package says that a species can be *assembled* from components of several species types,
//! and that each component can be in one of several states. This module is the declaration half of
//! that picture: a [`MultiSpeciesType`] lists the components a species type is made of
//! ([`SpeciesTypeInstance`]), the states a component can be in
//! ([`SpeciesFeatureType`]) and the bonds between components
//! ([`InSpeciesTypeBond`]); a [`BindingSiteSpeciesType`] is the
//! same declaration for a component that is a binding site of another type.
//!
//! The two classes are two *element names* of one class in the specification's object model:
//! `<multi:speciesType>` and `<multi:bindingSiteSpeciesType>`. That is how the released
//! specification writes them (Multi Package, Version 1 Release 2, Section 3.8 and the examples
//! it ships), and it is how every document of the SBML syntactic corpus that binds the package
//! writes them. The package does not use `xsi:type` anywhere: the schema of this repository
//! (`RelaxNG/sbml-multi/sbml-multi.rng`, Version 1 Release 0.6) contains no `xsi:type` attribute at
//! all, and neither does the released LaTeX source or its companion MathML schema.
//!
//! The crate therefore reads the hierarchy the way the Layout package reads a graphical object: a
//! [`SpeciesType`] accepts either element name and answers, through `try_downcast`, which of the two
//! the element is. A [`SpeciesType`] value whose element is neither name cannot be built through
//! [`SbmlObject::try_from_element`](crate::xml::SbmlObject::try_from_element), so an element name
//! this crate does not know is never silently read as the base class.
//!
//! ## The ordering of the children
//!
//! The four lists of a species type are optional, and the package states three things about them
//! that a reader of one list should keep in mind: a list that is present must not be empty (rule
//! `multi-20405`), a species type holds at most one of each (rules `multi-20406`, `multi-20409`,
//! `multi-20412`, `multi-20415`), and a [`BindingSiteSpeciesType`] may not carry a list of
//! instances at all, because a binding site is an atomic component (rule `multi-20501`).
use crate::constants::namespaces::NS_MULTI;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::multi::{
    InSpeciesTypeBond, SpeciesFeatureType, SpeciesTypeComponentIndex, SpeciesTypeInstance,
};
use crate::xml::{
    Document, OptionalSbmlChild, OptionalSbmlProperty, RequiredSbmlProperty, RequiredXmlProperty,
    XmlElement, XmlList, XmlNamedSubtype, XmlSupertype,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `speciesType` element of the `multi` package: the *declaration* of a species structure.
///
/// A species type is the type-level half of the package, and a `species` is the instance-level one:
/// a species names its type in its `multi:speciesType` attribute
/// ([`Species::species_type`](crate::core::Species::species_type)), and the states the species has
/// are [`SpeciesFeature`](crate::multi::SpeciesFeature) objects of the feature types this element
/// declares.
///
/// There is a second element name in this hierarchy. `<multi:bindingSiteSpeciesType>` declares a
/// species type that is a *binding site*: a component that other components bind to inside the
/// species ([`InSpeciesTypeBond`]) or across its boundary
/// ([`OutwardBindingSite`](crate::multi::OutwardBindingSite)). The released specification states the
/// difference as one rule: a binding site may not itself be composed of components (rule
/// `multi-20501`).
///
/// The constructor of this type is suppressed, because the first of its element names belongs to
/// [`MultiSpeciesType`]: `new_empty` here would have to guess which of the two classes the caller
/// means. Build a plain species type with [`MultiSpeciesType::new_empty`] and a binding site with
/// [`BindingSiteSpeciesType::new_empty`].
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(
    names = ["speciesType", "bindingSiteSpeciesType"],
    namespace = NS_MULTI,
    constructor = false
)]
pub struct SpeciesType(XmlElement);

impl XmlSupertype for SpeciesType {}

impl SpeciesType {
    /// The `id` attribute of this `<speciesType>` element: the identifier a `species` names in its
    /// `multi:speciesType` attribute, and a `speciesTypeInstance` in its own.
    ///
    /// The value is an `SId` of the enclosing model (rule `multi-10302` states the syntax), and it is
    /// unique among the species types of the model (rule `multi-10301`, which extends the core
    /// identifier rule to this class).
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("id", NS_MULTI, NS_MULTI)
    }

    /// The `name` attribute of this `<speciesType>` element: a human-readable name, which carries no
    /// semantics.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_MULTI, NS_MULTI)
    }

    /// The `compartment` attribute of this `<speciesType>` element: the identifier of the compartment the
    /// species type is located in.
    ///
    /// The attribute is optional, and a species type without one is located where the species that
    /// references it is, unless the reference is qualified per component (see
    /// [`SpeciesTypeInstance::compartment_reference`]). Rule `multi-20404` requires a value that is
    /// the identifier of a compartment of the model.
    pub fn compartment(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("compartment", NS_MULTI, NS_MULTI)
    }

    /// The `listOfSpeciesFeatureTypes` child of this element, as a list of
    /// [`SpeciesFeatureType`]: the states every component of this type can be in.
    pub fn species_feature_types(&self) -> OptionalSbmlChild<'_, XmlList<SpeciesFeatureType>> {
        self.optional_package_child("listOfSpeciesFeatureTypes", NS_MULTI, false)
    }

    /// The `listOfSpeciesTypeInstances` child of this element, as a list of
    /// [`SpeciesTypeInstance`]: the components this type is made of.
    ///
    /// A [`BindingSiteSpeciesType`] has no such list (rule `multi-20501`), because a binding site is
    /// an atomic component.
    pub fn species_type_instances(&self) -> OptionalSbmlChild<'_, XmlList<SpeciesTypeInstance>> {
        self.optional_package_child("listOfSpeciesTypeInstances", NS_MULTI, false)
    }

    /// The `listOfSpeciesTypeComponentIndexes` child of this element, as a list of
    /// [`SpeciesTypeComponentIndex`]: names for components that occur more than once, so that a
    /// state or a bond can say *which* of them it means.
    pub fn species_type_component_indexes(
        &self,
    ) -> OptionalSbmlChild<'_, XmlList<SpeciesTypeComponentIndex>> {
        self.optional_package_child("listOfSpeciesTypeComponentIndexes", NS_MULTI, false)
    }

    /// The `listOfInSpeciesTypeBonds` child of this element, as a list of [`InSpeciesTypeBond`]: the
    /// pairs of binding sites that are bound to each other inside this type.
    pub fn in_species_type_bonds(&self) -> OptionalSbmlChild<'_, XmlList<InSpeciesTypeBond>> {
        self.optional_package_child("listOfInSpeciesTypeBonds", NS_MULTI, false)
    }
}

/// The `<multi:speciesType>` element: a species type that is composed of other species types.
///
/// This is the ordinary case, and the element name the specification's class diagram calls
/// `MultiSpeciesType`: a type whose components are [`SpeciesTypeInstance`] objects
/// ([`SpeciesType::species_type_instances`]), each of which names another species type.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "speciesType", namespace = NS_MULTI)]
pub struct MultiSpeciesType(XmlElement);

impl MultiSpeciesType {
    /// The `multi:id` attribute of this element, read exactly as [`SpeciesType::id`] reads it.
    ///
    /// The attribute is required (rule `multi-20403`), and the subclass carries its own accessor because
    /// the inherited [`SBase::id`](crate::core::SBase::id) is optional, which would make the
    /// required attribute look optional to anything reading the subclass.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("id", NS_MULTI, NS_MULTI)
    }

    /// Creates a new `<multi:speciesType>` element with the given `id`.
    pub fn new(document: Document, id: &SId) -> Self {
        let species_type = MultiSpeciesType::new_empty(document);
        species_type.id().set(id);
        species_type
    }
}

impl XmlNamedSubtype<SpeciesType> for MultiSpeciesType {}

/// The `<multi:bindingSiteSpeciesType>` element: a species type that is a binding site.
///
/// A binding site is an atomic component: it declares no [`SpeciesTypeInstance`] (rule
/// `multi-20501`), and other components bind to it through
/// [`InSpeciesTypeBond`] or
/// [`OutwardBindingSite`](crate::multi::OutwardBindingSite).
///
/// The element name is the released specification's own (Multi Package, Version 1 Release 2,
/// Section 3.8.7, and every example that uses a binding site); the RelaxNG schema in this repository
/// predates it and defines the class only in prose, which is why the crate reads the shape from the
/// released specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "bindingSiteSpeciesType", namespace = NS_MULTI)]
pub struct BindingSiteSpeciesType(XmlElement);

impl BindingSiteSpeciesType {
    /// The `multi:id` attribute of this element, read exactly as [`SpeciesType::id`] reads it.
    ///
    /// The attribute is required (rule `multi-20403`), and the subclass carries its own accessor because
    /// the inherited [`SBase::id`](crate::core::SBase::id) is optional, which would make the
    /// required attribute look optional to anything reading the subclass.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("id", NS_MULTI, NS_MULTI)
    }

    /// Creates a new `<multi:bindingSiteSpeciesType>` element with the given `id`.
    pub fn new(document: Document, id: &SId) -> Self {
        let species_type = BindingSiteSpeciesType::new_empty(document);
        species_type.id().set(id);
        species_type
    }
}

impl XmlNamedSubtype<SpeciesType> for BindingSiteSpeciesType {}
