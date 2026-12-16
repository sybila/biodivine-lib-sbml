use crate::constants::namespaces::NS_DYN;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{Document, OptionalSbmlProperty, OptionalXmlProperty, XmlElement};
use sbml_macros::{SBase, XmlWrapper};

/// The `<dyn:spatialComponent>` element: one participant of a compartment, placed on a coordinate
/// axis of that compartment.
///
/// A compartment has no geometry of its own in the core specification, and the Dynamic Structures
/// package adds none: what it adds is a list of components that say *which* object of the model is a
/// coordinate of the compartment and *along which axis*. The list hangs off the compartment
/// ([`Compartment::spatial_components`](crate::core::Compartment::spatial_components)), its items
/// are `spatialComponent` elements, and the object each one places is named by a **parameter of the
/// model** ([`variable`](SpatialComponent::variable)), not by an `id` of its own.
///
/// ## The two required attributes
///
/// Rule `dyn-20501` makes both attributes required, which the schema agrees with:
///
///  * [`spatial_index`](SpatialComponent::spatial_index) is the axis, an enumeration of nine values
///    that separates position (`cartesianX`, `cartesianY`, `cartesianZ`), rotation (`alpha`, `beta`,
///    `gamma`) and force (`F_x`, `F_y`, `F_z`), and rule `dyn-20504` is what refuses a tenth;
///  * [`variable`](SpatialComponent::variable) is the `id` of a parameter of the model whose value is
///    the coordinate. Rule `dyn-20508` requires a parameter and forbids one declared
///    `constant="true"`, because a coordinate that cannot change cannot describe a movement.
///
/// The values are read as they are written: [`spatial_index`](SpatialComponent::spatial_index)
/// answers a `String`, not a closed Rust enumeration, so a document that writes a value the rule does
/// not permit is readable and reported under `dyn-20504` rather than refused at the property. The
/// appendix's list is in [`crate::dyn`](crate::dyn#the-spatialkind-values), and the comparison the
/// crate makes ignores case.
///
/// ## What the element does not carry
///
/// The appendix states the core half of the content model (rule `dyn-20503`, notes and annotation
/// only) and no package half, so a `dyn:` child of a `spatialComponent` is reported under core rule
/// 10102; and rule `dyn-20502` grants `metaid` and `sboTerm` without stating that no other core
/// attribute is permitted, so a core attribute on the element is reported under 10102 as well.
/// [`crate::dyn`](crate::dyn#where-a-wrong-namespace-attribute-or-child-is-reported) has the table and the reason.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "spatialComponent", namespace = NS_DYN)]
pub struct SpatialComponent(XmlElement);

impl SpatialComponent {
    /// Creates a new `<dyn:spatialComponent>` element with neither required attribute.
    ///
    /// The result violates rule `dyn-20501` until both are set, which is why
    /// [`SpatialComponent::new_at`] exists; this one is for a caller that writes the two itself.
    pub fn new(document: Document) -> SpatialComponent {
        SpatialComponent::new_empty(document)
    }

    /// Creates a new `<dyn:spatialComponent>` element that places `variable` on the axis
    /// `spatial_index`, spelled as the specification spells it (`cartesianX`, `alpha`, `F_x`).
    pub fn new_at(document: Document, spatial_index: &str, variable: &SId) -> SpatialComponent {
        let component = SpatialComponent::new(document);
        component
            .spatial_index()
            .set(Some(&spatial_index.to_string()));
        component.variable().set(Some(variable));
        component
    }

    /// The `dyn:id` attribute: an optional identifier for the component itself.
    ///
    /// Rule `dyn-20501` permits it beside `dyn:name`; it names the `spatialComponent`, not the object
    /// the component places (that is [`variable`](SpatialComponent::variable)), and the appendix
    /// states no uniqueness rule for it.
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_DYN, NS_DYN)
    }

    /// The `dyn:name` attribute: a human-readable label for the component, with no uniqueness
    /// restriction (rule `dyn-20501`).
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_DYN, NS_DYN)
    }

    /// The `dyn:spatialIndex` attribute: the axis this component places its variable on.
    ///
    /// The attribute is required (rule `dyn-20501`), and its value must be one of the nine the
    /// appendix lists (rule `dyn-20504`): `cartesianX`, `cartesianY`, `cartesianZ` for a position,
    /// `alpha`, `beta`, `gamma` for a rotation, and `F_x`, `F_y`, `F_z` for a force when the
    /// participant moves. The crate compares the value without regard to case, so the value this
    /// accessor answers is the document's spelling rather than a normalized one.
    pub fn spatial_index(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("spatialIndex", NS_DYN, NS_DYN)
    }

    /// The `dyn:variable` attribute: the identifier of the parameter whose value is this
    /// component's coordinate.
    ///
    /// The attribute is required (rule `dyn-20501`), its syntax is an `SIdRef` (`dyn-20506`), and the
    /// value must name a **parameter of the model that is not `constant="true"`** (`dyn-20508`).
    /// Reading the parameter itself is
    /// [`Model::parameters`](crate::core::Model::parameters) and
    /// [`Parameter::constant`](crate::core::Parameter::constant).
    pub fn variable(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("variable", NS_DYN, NS_DYN)
    }
}
