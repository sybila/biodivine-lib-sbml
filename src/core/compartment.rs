use crate::constants::namespaces::{NS_DYN, NS_MULTI, NS_SBML_CORE};
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::multi::CompartmentReference;
use crate::r#dyn::SpatialComponent;
use crate::xml::{
    Document, OptionalSbmlChild, OptionalSbmlProperty, RequiredSbmlProperty, RequiredXmlProperty,
    XmlDefault, XmlElement, XmlList,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<compartment>` element of the SBML core specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "compartment", namespace = NS_SBML_CORE)]
pub struct Compartment(XmlElement);

impl XmlDefault for Compartment {
    fn default(document: Document) -> Self {
        Compartment::new(document, true)
    }
}

impl Compartment {
    /// Creates a new `<compartment>` element with the given `is_constant`.
    pub fn new(document: Document, is_constant: bool) -> Self {
        let cmp = Compartment::new_empty(document);
        cmp.constant().set(&is_constant);
        cmp
    }

    /// The `id` attribute of this `<compartment>` element.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_sbml_property("id")
    }

    /// The `spatialDimensions` attribute of this `<compartment>` element.
    pub fn spatial_dimensions(&self) -> OptionalSbmlProperty<'_, f64> {
        self.optional_sbml_property("spatialDimensions")
    }

    /// The `size` attribute of this `<compartment>` element.
    pub fn size(&self) -> OptionalSbmlProperty<'_, f64> {
        self.optional_sbml_property("size")
    }

    /// The `units` attribute of this `<compartment>` element: the unit of its `size`.
    ///
    /// A compartment without the attribute inherits the unit its `spatialDimensions` selects
    /// from the `volumeUnits`, `areaUnits` and `lengthUnits` of the
    /// [`Model`](crate::core::Model) (Section 4.2.4).
    pub fn units(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_sbml_property("units")
    }

    /// The `constant` attribute of this `<compartment>` element.
    pub fn constant(&self) -> RequiredSbmlProperty<'_, bool> {
        self.required_sbml_property("constant")
    }

    /// The `<dyn:listOfSpatialComponents>` child of this compartment, when the Dynamic Structures
    /// package applies: the participants this compartment places on its coordinate axes.
    ///
    /// The list is optional, rule `dyn-20401` permits at most one of it per compartment, and rule
    /// `dyn-20402` requires it to hold at least one component when it is present, so `None` and an
    /// empty list mean different things. Each item is a [`SpatialComponent`]: a parameter of the
    /// model, the axis it is a coordinate of, and the optional identifier and name of the component
    /// itself. The package adds no geometry: what a compartment's coordinates *mean* is the
    /// consumer's business, and rule `dyn-20507` says only that they are Cartesian.
    pub fn spatial_components(&self) -> OptionalSbmlChild<'_, XmlList<SpatialComponent>> {
        self.optional_package_child("listOfSpatialComponents", NS_DYN, false)
    }

    /// The `isType` attribute of this `<compartment>` element: whether the compartment is a
    /// compartment *type* rather than an occurrence of one.
    ///
    /// The attribute is required on every compartment of a document that declares the
    /// [`multi`](crate::multi) package (rule `multi-20303`), and the value decides how the rest of the
    /// package reads the compartment: a compartment type is what a
    /// [`CompartmentReference`] of another compartment names (rule `multi-20304` requires the two
    /// `isType` values to agree).
    pub fn is_type(&self) -> RequiredSbmlProperty<'_, bool> {
        self.required_package_property("isType", NS_MULTI, NS_MULTI)
    }

    /// The `compartmentType` attribute of this `<compartment>` element: the identifier of the
    /// compartment type this compartment is an instance of, for a document that does not use
    /// [`compartment_references`](Compartment::compartment_references).
    ///
    /// Rule `multi-20305` forbids the attribute on a compartment whose `multi:isType` is `true`,
    /// because a type is not an instance of another type.
    pub fn compartment_type(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("compartmentType", NS_MULTI, NS_MULTI)
    }

    /// The `listOfCompartmentReferences` child of this `<compartment>` element, as a list of
    /// [`CompartmentReference`]: the compartment types that occur inside this one.
    pub fn compartment_references(&self) -> OptionalSbmlChild<'_, XmlList<CompartmentReference>> {
        self.optional_package_child("listOfCompartmentReferences", NS_MULTI, false)
    }
}
