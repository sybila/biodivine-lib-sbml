//! The **Layout** package: [`Layout`], the glyphs it draws and the curve segments between them.
//!
//! ## Overview
//!
//! A layout is a drawing surface with [`Dimensions`]. Each object of the model gets a glyph on it - a
//! [`CompartmentGlyph`], a [`SpeciesGlyph`] or a [`ReactionGlyph`] - and a glyph has a [`BoundingBox`]
//! on the canvas. A [`SpeciesReferenceGlyph`] links a reaction glyph to the species it consumes or
//! produces, through a [`Curve`] of [`LineSegment`]s or [`CubicBezier`]s, and [`TextGlyph`],
//! [`GeneralGlyph`] and [`ReferenceGlyph`] cover the rest of a diagram. The package is optional: a
//! document declares it with `layout:required="false"`, because a diagram does not change what a model
//! computes.
//!
//! This page adapts the *SBML Level 3 Package Specification: Layout (`layout')*, Version 1 Release 1,
//! by Ralph Gauges, Ursula Rost, Sven Sahle, Katja Wengler and Frank T. Bergmann; the text is reused
//! with the permission of the SBML Editors, whose full attribution is on the [crate root](crate).
//!
//! ## Example
//!
//! Inspect the canvas and the glyph for a species.
//! [Related SBML model](https://github.com/sybila/biodivine-lib-sbml/blob/main/test-inputs/test-layout/layout_example.xml)
//!
//! ```rust
//! use biodivine_lib_sbml::layout::{Layout, SpeciesGlyph};
//! use biodivine_lib_sbml::xml::{
//!     OptionalXmlChild, OptionalXmlProperty, RequiredXmlChild, RequiredXmlProperty,
//! };
//! use biodivine_lib_sbml::Sbml;
//!
//! let document = Sbml::read_str(r#"
//! <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"
//!       xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1" layout:required="false">
//!   <model>
//!     <listOfCompartments><compartment id="cell" constant="true"/></listOfCompartments>
//!     <listOfSpecies>
//!       <species id="S" compartment="cell" constant="false"
//!                hasOnlySubstanceUnits="false" boundaryCondition="false"/>
//!     </listOfSpecies>
//!
//!     <layout:listOfLayouts>
//!       <layout:layout layout:id="diagram">
//!         <layout:dimensions layout:width="200" layout:height="100"/>
//!         <layout:listOfSpeciesGlyphs>
//!           <layout:speciesGlyph layout:id="glyph" layout:species="S">
//!             <layout:boundingBox>
//!               <layout:position layout:x="10" layout:y="20"/>
//!               <layout:dimensions layout:width="40" layout:height="30"/>
//!             </layout:boundingBox>
//!           </layout:speciesGlyph>
//!         </layout:listOfSpeciesGlyphs>
//!       </layout:layout>
//!     </layout:listOfLayouts>
//!   </model>
//! </sbml>"#).unwrap();
//! # assert!(document.validate().unwrap().is_empty());
//! let model = document.model().get().expect("The document has a model");
//! let layout: Layout = model.layouts().get().expect("The model has a layout").get(0);
//!
//! // The canvas, and one glyph of a species.
//! assert_eq!(layout.dimensions().get().width().get(), 200.0);
//! let glyph: SpeciesGlyph = layout.species_glyphs().get().expect("glyphs").get(0);
//! assert_eq!(glyph.species().get().unwrap().as_str(), "S");
//! assert!(glyph.bounding_box().get().is_some());
//! ```
//!
//! ## Rule coverage
//!
//! Which of the package's rules this crate reports, and which it does not, is [the package's row on
//! the coverage page](crate::documentation::package_coverage#package-layout).
//!
//! ## Gaps
//!
//!  * **The geometry is data, and no rule of the appendix compares it.** The checks here are
//!    element-local: the attributes and children each class permits, the required ones, and the
//!    `xsi:type` that decides whether a curve segment is a line or a curve. The appendix states no
//!    rule about the geometry a document describes - whether a glyph lies inside the compartment
//!    glyph that contains it, or a curve connects the two glyphs it names - so none of its rules
//!    needs the diagram a renderer would draw; this crate reads positions and dimensions as data
//!    and draws nothing.
//!  * **A `<curveSegment>` is one element with two shapes.** The crate types it as the shape its
//!    `xsi:type` declares, so the children of the other shape are reported as elements the class does
//!    not permit, rather than read.
//!  * **An attribute of the Layout namespace is reported per class, by the package-attribute
//!    table.** The element tables decide the *core* attributes an element permits, which is the
//!    core half of every class's attribute-set rule; a `layout:` attribute is invisible to that
//!    check (the whitelist half of rule 10102 consults the unprefixed names only), so the package
//!    half is stated by one row per class in the `PACKAGE_ATTRIBUTE_RULES` table of
//!    `constants::element`: a permitted set for the
//!    glyphs, the layout, the five point names and the dimensions (`layout-20305`, `-20404`,
//!    `-20504`, `-20604`, `-20704`, `-20804`, `-20904`, `-21004`, `-21104`, `-21203`, `-21703`) and
//!    an empty one for nine of the ten list containers (`layout-20204`, `-20307`, `-20309`,
//!    `-20311`, `-20313`, `-20316`, `-20711`, `-20811`, `-20813`), and now one for a `boundingBox`
//!    (`layout-21304`, which permits the optional `layout:id` and no other Layout attribute) and an
//!    empty one for a `curve` (`layout-21404`). The two curve segments state their attribute-set
//!    and core-content rules (`-21501`, `-21502`, `-21504`, `-21601`, `-21602`, `-21604`) from the
//!    curve-segment check that reads the `xsi:type` discriminator
//!    (`layout::validation::curve::check_curve_segment_variant_rules`), because their id depends on
//!    that discriminator rather than on the element name, which is all the package-attribute table
//!    is keyed on; the generic attribute and child checks defer to it for a curve segment. The
//!    tenth container (`layout-21405`) has no row because no corpus document writes an attribute on
//!    one; a stray Layout attribute there is reported by no rule although the appendix forbids it
//!    ([rule coverage](crate::documentation::rule_coverage)).
//!
//! ## Where to read next
//!
//! Read [`Layout`] first: it is the entry point of every diagram, and its four glyph lists are the
//! parts of the drawing. [`GraphicalObject`] is the supertype the glyphs share, [`Curve`] is how a
//! connection is drawn, and [`Role`] says what a species does in the reaction its glyph belongs to.
//! The model the diagram belongs to is [`crate::core`], and a package written outside this crate is
//! [`crate::extension`].
//!
//! ## Outside this crate
//!
//! The book chapter on the packages of SBML is `biodivine-book/src/sbml/levels-versions-and-packages.md`, and
//! what a validation report does and does not see is `biodivine-book/src/sbml/validation.md`.

mod bounding_box;
mod curve;
mod dimensions;
mod point;
pub(crate) mod validation;

use crate::constants::namespaces::NS_LAYOUT;
use crate::core::sbase::SbmlUtils;
use crate::core::{MetaId, SId};
use crate::xml::{
    Document, OptionalSbmlChild, OptionalSbmlProperty, RequiredSbmlChild, RequiredSbmlProperty,
    RequiredXmlProperty, XmlChild, XmlElement, XmlList, XmlNamedSubtype, XmlPropertyType,
    XmlSupertype,
};
pub use bounding_box::BoundingBox;
pub use curve::{CubicBezier, Curve, LineSegment, XsiType};
pub use dimensions::Dimensions;
pub use point::Point;
use sbml_macros::{SBase, XmlWrapper};
use std::fmt::Display;
/// The `<layout>` element of the Layout package specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "layout", namespace = NS_LAYOUT)]
pub struct Layout(XmlElement);

impl Layout {
    /// Creates a new `<layout>` element with the given `id`, `dimensions`.
    pub fn new(document: Document, id: SId, dimensions: Dimensions) -> Self {
        let layout = Layout::new_empty(document);
        layout.id().set(&id);
        layout.dimensions().set_raw(dimensions.into());
        layout
    }

    /// The `id` attribute of this `<layout>` element.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("id", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `name` attribute of this `<layout>` element.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `dimensions` child of this `<layout>` element.
    pub fn dimensions(&self) -> RequiredSbmlChild<'_, Dimensions> {
        self.required_package_child("dimensions", NS_LAYOUT, false)
    }
    /// The `listOfAdditionalGraphicalObjects` child of this `<layout>` element, as a list of [`GraphicalObject`].
    pub fn additional_graph_obj(&self) -> OptionalSbmlChild<'_, XmlList<GraphicalObject>> {
        self.optional_package_child("listOfAdditionalGraphicalObjects", NS_LAYOUT, false)
    }
    /// The `listOfCompartmentGlyphs` child of this `<layout>` element, as a list of [`CompartmentGlyph`].
    pub fn compartment_glyphs(&self) -> OptionalSbmlChild<'_, XmlList<CompartmentGlyph>> {
        self.optional_package_child("listOfCompartmentGlyphs", NS_LAYOUT, false)
    }
    /// The `listOfSpeciesGlyphs` child of this `<layout>` element, as a list of [`SpeciesGlyph`].
    pub fn species_glyphs(&self) -> OptionalSbmlChild<'_, XmlList<SpeciesGlyph>> {
        self.optional_package_child("listOfSpeciesGlyphs", NS_LAYOUT, false)
    }
    /// The `listOfReactionGlyphs` child of this `<layout>` element, as a list of [`ReactionGlyph`].
    pub fn reaction_glyphs(&self) -> OptionalSbmlChild<'_, XmlList<ReactionGlyph>> {
        self.optional_package_child("listOfReactionGlyphs", NS_LAYOUT, false)
    }
    /// The `listOfTextGlyphs` child of this `<layout>` element, as a list of [`TextGlyph`].
    pub fn text_glyphs(&self) -> OptionalSbmlChild<'_, XmlList<TextGlyph>> {
        self.optional_package_child("listOfTextGlyphs", NS_LAYOUT, false)
    }
}

/// The `<layout:graphicalObject>` element: the supertype of every glyph of the Layout package, a
/// shape with an identifier, a bounding box and an optional reference to a model element.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(
    names = [
        "graphicalObject",
        "compartmentGlyph",
        "generalGlyph",
        "reactionGlyph",
        "referenceGlyph",
        "speciesGlyph",
        "speciesReferenceGlyph",
        "textGlyph"
    ],
    namespace = NS_LAYOUT
)]
pub struct GraphicalObject(XmlElement);

impl XmlSupertype for GraphicalObject {}

impl GraphicalObject {
    /// Creates a new `<layout:graphicalObject>` element with the given identifier and bounding box.
    pub fn new(document: Document, id: SId, bounding_box: BoundingBox) -> Self {
        let obj = GraphicalObject::new_empty(document);

        obj.id().set(&id);
        obj.bounding_box().set_raw(bounding_box.into());
        obj
    }

    /// The `id` attribute every glyph of the Layout package carries.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("id", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `metaidRef` attribute: the `metaid` of the model element this glyph draws.
    pub fn meta_id_ref(&self) -> OptionalSbmlProperty<'_, MetaId> {
        self.optional_package_property("metaidRef", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `boundingBox` child: the rectangle the glyph occupies.
    pub fn bounding_box(&self) -> RequiredSbmlChild<'_, BoundingBox> {
        self.required_package_child("boundingBox", NS_LAYOUT, false)
    }
}

/// The `<compartmentGlyph>` element of the Layout package specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "compartmentGlyph", namespace = NS_LAYOUT)]
pub struct CompartmentGlyph(XmlElement);

impl XmlNamedSubtype<GraphicalObject> for CompartmentGlyph {}

impl CompartmentGlyph {
    /// Creates a new `<compartmentGlyph>` element with the given `id`.
    pub fn new(document: Document, id: SId) -> Self {
        let glyph = CompartmentGlyph::new_empty(document);
        glyph.id().set(&id);
        glyph
    }

    /// The `id` attribute every glyph of the Layout package carries.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("id", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `metaidRef` attribute of this `<compartmentGlyph>` element.
    pub fn meta_id_ref(&self) -> OptionalSbmlProperty<'_, MetaId> {
        self.optional_package_property("metaidRef", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `boundingBox` child of this `<compartmentGlyph>` element.
    pub fn bounding_box(&self) -> OptionalSbmlChild<'_, BoundingBox> {
        self.optional_package_child("boundingBox", NS_LAYOUT, false)
    }

    /// The `compartment` attribute of this `<compartmentGlyph>` element.
    pub fn compartment(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("compartment", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `order` attribute of this `<compartmentGlyph>` element.
    pub fn order(&self) -> OptionalSbmlProperty<'_, f64> {
        self.optional_package_property("order", NS_LAYOUT, NS_LAYOUT)
    }
}

/// The `<speciesGlyph>` element of the Layout package specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "speciesGlyph", namespace = NS_LAYOUT)]
pub struct SpeciesGlyph(XmlElement);

impl XmlNamedSubtype<GraphicalObject> for SpeciesGlyph {}

impl SpeciesGlyph {
    /// Creates a new `<speciesGlyph>` element with the given `id`.
    pub fn new(document: Document, id: SId) -> Self {
        let glyph = SpeciesGlyph::new_empty(document);
        glyph.id().set(&id);
        glyph
    }

    /// The `id` attribute every glyph of the Layout package carries.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("id", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `metaidRef` attribute of this `<speciesGlyph>` element.
    pub fn meta_id_ref(&self) -> OptionalSbmlProperty<'_, MetaId> {
        self.optional_package_property("metaidRef", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `boundingBox` child of this `<speciesGlyph>` element.
    pub fn bounding_box(&self) -> OptionalSbmlChild<'_, BoundingBox> {
        self.optional_package_child("boundingBox", NS_LAYOUT, false)
    }

    /// The `species` attribute of this `<speciesGlyph>` element.
    pub fn species(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("species", NS_LAYOUT, NS_LAYOUT)
    }
}

/// The `<reactionGlyph>` element of the Layout package specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "reactionGlyph", namespace = NS_LAYOUT)]
pub struct ReactionGlyph(XmlElement);

impl XmlNamedSubtype<GraphicalObject> for ReactionGlyph {}

impl ReactionGlyph {
    /// Creates a new `<reactionGlyph>` element with the given `id`, `list`.
    pub fn new(document: Document, id: SId, list: XmlList<SpeciesReferenceGlyph>) -> Self {
        let glyph = ReactionGlyph::new_empty(document);
        glyph.id().set(&id);
        glyph.species_reference_glyphs().set_raw(list.into());
        glyph
    }

    /// The `id` attribute every glyph of the Layout package carries.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("id", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `metaidRef` attribute of this `<reactionGlyph>` element.
    pub fn meta_id_ref(&self) -> OptionalSbmlProperty<'_, MetaId> {
        self.optional_package_property("metaidRef", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `boundingBox` child of this `<reactionGlyph>` element.
    pub fn bounding_box(&self) -> OptionalSbmlChild<'_, BoundingBox> {
        self.optional_package_child("boundingBox", NS_LAYOUT, false)
    }

    /// The `reaction` attribute of this `<reactionGlyph>` element.
    pub fn reaction(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("reaction", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `listOfSpeciesReferenceGlyphs` child of this `<reactionGlyph>` element.
    pub fn species_reference_glyphs(
        &self,
    ) -> RequiredSbmlChild<'_, XmlList<SpeciesReferenceGlyph>> {
        self.required_package_child("listOfSpeciesReferenceGlyphs", NS_LAYOUT, false)
    }
    /// The `curve` child of this `<reactionGlyph>` element.
    pub fn curve(&self) -> OptionalSbmlChild<'_, Curve> {
        self.optional_package_child("curve", NS_LAYOUT, false)
    }
}

/// The `<speciesReferenceGlyph>` element of the Layout package specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "speciesReferenceGlyph", namespace = NS_LAYOUT)]
pub struct SpeciesReferenceGlyph(XmlElement);

impl XmlNamedSubtype<GraphicalObject> for SpeciesReferenceGlyph {}

impl SpeciesReferenceGlyph {
    /// Creates a new `<speciesReferenceGlyph>` element with the given `id`, `glyph`.
    pub fn new(document: Document, id: SId, glyph: SId) -> Self {
        let srg = SpeciesReferenceGlyph::new_empty(document);
        srg.species_glyph().set(&glyph);
        srg.id().set(&id);
        srg
    }

    /// The `id` attribute every glyph of the Layout package carries.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("id", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `metaidRef` attribute of this `<speciesReferenceGlyph>` element.
    pub fn meta_id_ref(&self) -> OptionalSbmlProperty<'_, MetaId> {
        self.optional_package_property("metaidRef", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `boundingBox` child of this `<speciesReferenceGlyph>` element.
    pub fn bounding_box(&self) -> OptionalSbmlChild<'_, BoundingBox> {
        self.optional_package_child("boundingBox", NS_LAYOUT, false)
    }

    /// The `speciesGlyph` attribute of this `<speciesReferenceGlyph>` element.
    pub fn species_glyph(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("speciesGlyph", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `speciesReference` attribute of this `<speciesReferenceGlyph>` element.
    pub fn species_reference(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("speciesReference", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `curve` child of this `<speciesReferenceGlyph>` element.
    pub fn curve(&self) -> OptionalSbmlChild<'_, Curve> {
        self.optional_package_child("curve", NS_LAYOUT, false)
    }
    /// The `role` attribute of this `<speciesReferenceGlyph>` element.
    pub fn role(&self) -> OptionalSbmlProperty<'_, Role> {
        self.optional_package_property("role", NS_LAYOUT, NS_LAYOUT)
    }
}

/// The `layout:role` of a species reference glyph (Layout Package, Section 3.3.1, "Type
/// SpeciesReferenceRole"): what the species does in the reaction the glyph belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Role {
    /// The species is a substrate of the reaction.
    Substrate,
    /// The species is a product of the reaction.
    Product,
    /// The species is a substrate that is not a main reactant of the reaction.
    Sidesubstrate,
    /// The species is a product that is not a main product of the reaction.
    Sideproduct,
    /// The species modifies the reaction without being consumed or produced.
    Modifier,
    /// The species activates the reaction.
    Activator,
    /// The species inhibits the reaction.
    Inhibitor,
    /// The role of the species is not specified.
    Undefined,
}

impl Role {
    /// Every value of this enumeration, in declaration order.
    pub const ALL: &'static [Self] = &[
        Role::Substrate,
        Role::Product,
        Role::Sidesubstrate,
        Role::Sideproduct,
        Role::Modifier,
        Role::Activator,
        Role::Inhibitor,
        Role::Undefined,
    ];
}

impl TryFrom<String> for Role {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "substrate" => Ok(Role::Substrate),
            "product" => Ok(Role::Product),
            "sidesubstrate" => Ok(Role::Sidesubstrate),
            "sideproduct" => Ok(Role::Sideproduct),
            "modifier" => Ok(Role::Modifier),
            "activator" => Ok(Role::Activator),
            "inhibitor" => Ok(Role::Inhibitor),
            "undefined" => Ok(Role::Undefined),
            _ => Err(format!("Role '{value}' is not valid role type")),
        }
    }
}

impl Display for Role {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        // The eight tokens of the specification's table (Section 3.3.1), spelled exactly as the
        // table spells them, so that a value this type writes is a value it - and the
        // specification - can read back.
        let str = match self {
            Role::Substrate => "substrate",
            Role::Product => "product",
            Role::Sidesubstrate => "sidesubstrate",
            Role::Sideproduct => "sideproduct",
            Role::Modifier => "modifier",
            Role::Activator => "activator",
            Role::Inhibitor => "inhibitor",
            Role::Undefined => "undefined",
        };

        write!(f, "{}", str)
    }
}

impl XmlPropertyType for Role {
    fn try_get(value: Option<&str>) -> Result<Option<Self>, String> {
        match value {
            // An unparsable value is an error, not "no value": a document that carries one
            // violates the rule that types the attribute (`layout-21012`), and swallowing the
            // error here would make the value read as absent instead. (The value-rule tables
            // have no row for `layout:role` yet, so the error is the caller's to report; this
            // type's part is not to hide it.)
            Some(value) => match Role::try_from(value.to_string()) {
                Ok(role) => Ok(Some(role)),
                Err(message) => Err(message),
            },
            None => Ok(None),
        }
    }

    fn set(&self) -> Option<String> {
        Some(self.to_string())
    }
}

/// The `<generalGlyph>` element of the Layout package specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "generalGlyph", namespace = NS_LAYOUT)]
pub struct GeneralGlyph(XmlElement);

impl XmlNamedSubtype<GraphicalObject> for GeneralGlyph {}

impl GeneralGlyph {
    /// Creates a new `<generalGlyph>` element with the given `id`.
    pub fn new(document: Document, id: SId) -> Self {
        let gen = GeneralGlyph::new_empty(document);
        gen.id().set(&id);
        gen
    }

    /// The `id` attribute every glyph of the Layout package carries.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("id", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `metaidRef` attribute of this `<generalGlyph>` element.
    pub fn meta_id_ref(&self) -> OptionalSbmlProperty<'_, MetaId> {
        self.optional_package_property("metaidRef", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `boundingBox` child of this `<generalGlyph>` element.
    pub fn bounding_box(&self) -> OptionalSbmlChild<'_, BoundingBox> {
        self.optional_package_child("boundingBox", NS_LAYOUT, false)
    }

    /// The `reference` attribute of this `<generalGlyph>` element.
    pub fn reference(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("reference", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `listOfSubGlyphs` child of this `<generalGlyph>` element, as a list of [`GraphicalObject`].
    pub fn sub_glyphs(&self) -> OptionalSbmlChild<'_, XmlList<GraphicalObject>> {
        self.optional_package_child("listOfSubGlyphs", NS_LAYOUT, false)
    }
    /// The `listOfReferenceGlyphs` child of this `<generalGlyph>` element, as a list of [`ReferenceGlyph`].
    pub fn reference_glyphs(&self) -> OptionalSbmlChild<'_, XmlList<ReferenceGlyph>> {
        self.optional_package_child("listOfReferenceGlyphs", NS_LAYOUT, false)
    }
    /// The `curve` child of this `<generalGlyph>` element.
    pub fn curve(&self) -> OptionalSbmlChild<'_, Curve> {
        self.optional_package_child("curve", NS_LAYOUT, false)
    }
}

/// The `<referenceGlyph>` element of the Layout package specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "referenceGlyph", namespace = NS_LAYOUT)]
pub struct ReferenceGlyph(XmlElement);

impl XmlNamedSubtype<GraphicalObject> for ReferenceGlyph {}

impl ReferenceGlyph {
    /// Creates a new `<referenceGlyph>` element with the given `id`, `glyph`.
    pub fn new(document: Document, id: SId, glyph: SId) -> Self {
        let ref_g = ReferenceGlyph::new_empty(document);
        ref_g.id().set(&id);
        ref_g.glyph().set(&glyph);
        ref_g
    }

    /// The `id` attribute every glyph of the Layout package carries.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("id", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `metaidRef` attribute of this `<referenceGlyph>` element.
    pub fn meta_id_ref(&self) -> OptionalSbmlProperty<'_, MetaId> {
        self.optional_package_property("metaidRef", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `boundingBox` child of this `<referenceGlyph>` element.
    pub fn bounding_box(&self) -> OptionalSbmlChild<'_, BoundingBox> {
        self.optional_package_child("boundingBox", NS_LAYOUT, false)
    }

    /// The `glyph` attribute of this `<referenceGlyph>` element.
    pub fn glyph(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("glyph", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `reference` attribute of this `<referenceGlyph>` element.
    pub fn reference(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("reference", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `role` attribute of this `<referenceGlyph>` element.
    pub fn role(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("role", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `curve` child of this `<referenceGlyph>` element.
    pub fn curve(&self) -> OptionalSbmlChild<'_, Curve> {
        self.optional_package_child("curve", NS_LAYOUT, false)
    }
}

/// The `<textGlyph>` element of the Layout package specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "textGlyph", namespace = NS_LAYOUT)]
pub struct TextGlyph(XmlElement);

impl XmlNamedSubtype<GraphicalObject> for TextGlyph {}

impl TextGlyph {
    /// Creates a new `<textGlyph>` element with the given `id`.
    pub fn new(document: Document, id: SId) -> Self {
        let txt = TextGlyph::new_empty(document);
        txt.id().set(&id);
        txt
    }

    /// The `id` attribute every glyph of the Layout package carries.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("id", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `metaidRef` attribute of this `<textGlyph>` element.
    pub fn meta_id_ref(&self) -> OptionalSbmlProperty<'_, MetaId> {
        self.optional_package_property("metaidRef", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `boundingBox` child of this `<textGlyph>` element.
    pub fn bounding_box(&self) -> OptionalSbmlChild<'_, BoundingBox> {
        self.optional_package_child("boundingBox", NS_LAYOUT, false)
    }

    /// The `graphicalObject` attribute of this `<textGlyph>` element.
    pub fn graphical_object(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("graphicalObject", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `text` attribute of this `<textGlyph>` element.
    pub fn text(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("text", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `originOfText` attribute of this `<textGlyph>` element.
    pub fn origin_of_text(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("originOfText", NS_LAYOUT, NS_LAYOUT)
    }
}

#[cfg(test)]
mod test {
    use crate::core::sbase::sid;
    use crate::layout::curve::XsiType;
    use crate::layout::Role;
    use crate::xml::{
        OptionalXmlChild, OptionalXmlProperty, RequiredXmlChild, RequiredXmlProperty, XmlWrapper,
    };
    use crate::Sbml;

    #[test]
    fn the_layout_example_is_clean_and_its_ids_are_the_ones_it_declares() {
        let doc = Sbml::read_path("test-inputs/test-layout/layout_example.xml").unwrap();
        let issues = doc.validate().unwrap();
        assert!(issues.is_empty());

        let model = doc.model().get().unwrap();
        let layouts = model.layouts().get().unwrap();
        let one_layout = layouts.get(0);

        assert_eq!(one_layout.id().get(), sid("layout1"));
        assert_eq!(one_layout.dimensions().get().height().get(), f64::from(600));
        assert_eq!(
            one_layout
                .additional_graph_obj()
                .get()
                .unwrap()
                .get(0)
                .id()
                .get(),
            sid("gg0")
        );
    }

    #[test]
    fn the_compartment_glyph_carries_its_id_compartment_and_position() {
        let doc = Sbml::read_path("test-inputs/test-layout/layout_example.xml").unwrap();
        assert!(doc.validate().unwrap().is_empty());

        let model = doc.model().get().unwrap();
        let layouts = model.layouts().get().unwrap();
        let comp_glyph = layouts.get(0).compartment_glyphs().get().unwrap().get(0);

        assert_eq!(comp_glyph.id().get(), sid("cg0"));
        assert_eq!(comp_glyph.compartment().get().unwrap(), sid("default"));
        assert_eq!(
            comp_glyph
                .bounding_box()
                .get()
                .unwrap()
                .position()
                .get()
                .x()
                .get(),
            f64::from(10)
        );
    }

    #[test]
    fn the_reaction_glyphs_carry_their_ids_roles_and_curve_segments() {
        let doc = Sbml::read_path("test-inputs/test-layout/layout_example.xml").unwrap();
        assert!(doc.validate().unwrap().is_empty());

        let model = doc.model().get().unwrap();
        let layouts = model.layouts().get().unwrap();
        let reactions = layouts.get(0).reaction_glyphs().get().unwrap();

        assert_eq!(reactions.get(0).id().get(), sid("rg0"));
        let sp_references = reactions.get(0).species_reference_glyphs().get();

        assert_eq!(reactions.get(2).id().get(), sid("rg2"));
        assert_eq!(reactions.get(1).reaction().get().unwrap(), sid("r1"));
        assert_eq!(sp_references.get(0).role().get().unwrap(), Role::Substrate);

        let curve1 = reactions.get(0).curve().get().unwrap();
        let curve2 = reactions.get(1).curve().get().unwrap();

        assert_eq!(
            curve1.curve_segments().get().get(0).start().get().x().get(),
            f64::from(170)
        );
        assert_eq!(
            curve2.curve_segments().get().get(0).xsi_type().get(),
            XsiType::CubicBezier
        );
    }

    #[test]
    fn the_role_tokens_round_trip() {
        // The eight tokens of the specification's table (Section 3.3.1) are read exactly and written
        // exactly: `sideproduct` used to read as `Sidesubstrate`, and `Display` used to write the
        // capitalized variant name, which no rule of the package accepts.
        assert_eq!(
            Role::try_from("sideproduct".to_string()),
            Ok(Role::Sideproduct)
        );
        assert_eq!(
            Role::try_from("sidesubstrate".to_string()),
            Ok(Role::Sidesubstrate)
        );
        assert!(Role::try_from("Sideproduct".to_string()).is_err());

        assert_eq!(Role::Sideproduct.to_string(), "sideproduct");
        assert_eq!(Role::Undefined.to_string(), "undefined");
    }

    #[test]
    fn a_role_is_written_as_the_specification_spells_it() {
        let doc = Sbml::read_path("test-inputs/test-layout/layout_example.xml").unwrap();
        let model = doc.model().get().unwrap();
        let layout = model.layouts().get().unwrap().get(0);

        // The example's species reference glyphs carry the lowercase tokens; a role this type writes
        // back must be a token the specification - and therefore the document - can carry again.
        let srg = layout
            .reaction_glyphs()
            .get()
            .unwrap()
            .get(0)
            .species_reference_glyphs()
            .get()
            .get(0);
        let role = srg.role().get().expect("the example carries a role");
        assert_eq!(role, Role::Substrate);

        srg.role().set(Some(&Role::Activator));
        assert_eq!(
            srg.xml_element().get_attribute("role"),
            Some("activator".to_string())
        );
    }
}
