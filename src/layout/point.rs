use crate::constants::namespaces::NS_LAYOUT;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{
    Document, OptionalSbmlProperty, RequiredSbmlProperty, RequiredXmlProperty, XmlDefault,
    XmlElement, XmlWrapper,
};
use sbml_macros::{SBase, XmlWrapper};

/// The point of a Layout package diagram: the `<position>` of a bounding box, and the `<start>`,
/// `<end>`, `<basePoint1>` and `<basePoint2>` of a curve segment.
///
/// The five names share this wrapper because they are the same shape (a point in the diagram's
/// coordinate system); which one an element is decides where it may appear, which the validation
/// tables check.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(
    names = ["position", "start", "end", "basePoint1", "basePoint2"],
    namespace = NS_LAYOUT
)]
pub struct Point(XmlElement);

impl XmlDefault for Point {
    /// The point at the origin: `x` and `y` are its only required attributes, and zero
    /// needs no input from the caller.
    fn default(document: Document) -> Self {
        Point::new(document, 0.0, 0.0)
    }
}

impl Point {
    /// Creates a new `<position>` element (the point of a bounding box) with the given `x` and `y`.
    pub fn new(document: Document, x: f64, y: f64) -> Self {
        let obj = Point::new_empty(document);
        obj.x().set(&x);
        obj.y().set(&y);
        obj
    }

    /// This point as the element of the slot `name` of its parent: `position` in a bounding box,
    /// `start`, `end`, `basePoint1` or `basePoint2` in a curve segment.
    ///
    /// Every point of the Layout package shares this wrapper, and [`Point::new`] builds a
    /// `<position>`, but the element a slot holds must carry the slot's name. A constructor that
    /// takes a point therefore places it through this method: a point of another name is rebuilt
    /// under the slot's name, with its attributes and its children (`notes`, `annotation`) moved
    /// over, and a point that already has the name is used as it is.
    pub(crate) fn into_slot(self, name: &str) -> XmlElement {
        let element = self.xml_element();
        if element.tag_name() == name {
            return self.into();
        }
        let renamed = XmlElement::new_qualified(element.document(), name, NS_LAYOUT);
        for (attribute, value) in element.element().attributes() {
            renamed
                .element()
                .set_attribute_checked(attribute, value.as_str())
                .expect("An attribute of a point is a valid attribute of the renamed point.");
        }
        // `children` is a snapshot of the child list, so moving a child out of `element` does not
        // disturb the iteration.
        for child in element.element().node().children() {
            renamed.element().append_child(child);
        }
        renamed
    }

    /// The `id` attribute of this point element.
    ///
    /// Kept although no other item of the crate reads it: the specification gives every Point an
    /// optional `layout:id` (rule `layout-21203`: "A Point object must have the required
    /// attributes `layout:x` and `layout:y` and may have the optional attributes `layout:id` and
    /// `layout:z`"), so the typed view of the class would be incomplete without it.
    pub fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_package_property("id", NS_LAYOUT, NS_LAYOUT)
    }

    /// The `x` attribute of this point element.
    pub fn x(&self) -> RequiredSbmlProperty<'_, f64> {
        self.required_package_property("x", NS_LAYOUT, NS_LAYOUT)
    }

    /// The `y` attribute of this point element.
    pub fn y(&self) -> RequiredSbmlProperty<'_, f64> {
        self.required_package_property("y", NS_LAYOUT, NS_LAYOUT)
    }

    /// The `z` attribute of this point element.
    pub fn z(&self) -> OptionalSbmlProperty<'_, f64> {
        self.optional_package_property("z", NS_LAYOUT, NS_LAYOUT)
    }
}
