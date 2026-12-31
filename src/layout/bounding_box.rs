use crate::constants::namespaces::NS_LAYOUT;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::layout::dimensions::Dimensions;
use crate::layout::point::Point;
use crate::xml::{
    Document, OptionalSbmlProperty, RequiredSbmlChild, XmlChild, XmlDefault, XmlElement,
};
use sbml_macros::{SBase, XmlWrapper};

/// The `<boundingBox>` element of the Layout package specification.
#[derive(Clone, Debug, PartialEq, Eq, SBase, XmlWrapper)]
#[sbml_object(name = "boundingBox", namespace = NS_LAYOUT)]
pub struct BoundingBox(XmlElement);

impl XmlDefault for BoundingBox {
    /// A bounding box at the origin with zero size: its required `position` and `dimensions`
    /// children are the zero [`Point`] and zero [`Dimensions`], so no input is needed.
    fn default(document: Document) -> Self {
        BoundingBox::new(
            document.clone(),
            Point::new(document.clone(), 0.0, 0.0),
            Dimensions::new(document, 0.0, 0.0),
        )
    }
}

impl BoundingBox {
    /// Creates a new `<boundingBox>` element with the given `position`, `dimensions`.
    pub fn new(document: Document, position: Point, dimensions: Dimensions) -> Self {
        let b_box = BoundingBox::new_empty(document);
        b_box.position().set_raw(position.into_slot("position"));
        b_box.dimensions().set_raw(dimensions.into());
        b_box
    }

    /// The `id` attribute of this `<boundingBox>` element.
    ///
    /// Kept although no other item of the crate reads it: the specification gives every
    /// BoundingBox an optional `layout:id` (rule `layout-21304`: "A BoundingBox object may have
    /// the optional attribute `layout:id`. No other attributes from the SBML Level 3 Layout
    /// namespace are permitted on a BoundingBox object"), so the typed view of the class would be
    /// incomplete without it.
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_LAYOUT, NS_LAYOUT)
    }
    /// The `position` child of this `<boundingBox>` element.
    pub fn position(&self) -> RequiredSbmlChild<'_, Point> {
        self.required_package_child("position", NS_LAYOUT, false)
    }
    /// The `dimensions` child of this `<boundingBox>` element.
    pub fn dimensions(&self) -> RequiredSbmlChild<'_, Dimensions> {
        self.required_package_child("dimensions", NS_LAYOUT, false)
    }
}
