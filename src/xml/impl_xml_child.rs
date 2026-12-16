use crate::constants::namespaces::{qualified_name as make_qualified_name, Namespace};
use crate::xml::xml_child::{OptionalXmlChild, RequiredXmlChild};
use crate::xml::{XmlChild, XmlElement, XmlWrapper};
use biodivine_lib_xml_dom::QualifiedName;
use std::marker::PhantomData;

/// [DynamicChild] is an implementation of [XmlChild] that uses a child name given
/// at runtime. It is less efficient (and idiomatic) than using a special type for
/// individual children, but it is useful if the tag name is dynamic or otherwise
/// not known at compile time.
///
/// A `DynamicChild` is always in no namespace.
pub struct DynamicChild<'a, T: XmlWrapper> {
    parent: &'a XmlElement,
    name: String,
    _marker: PhantomData<T>,
}

/// [Child] is an implementation of [XmlChild] that uses a tag name that is known
/// at compile time. As such, it is faster than [DynamicChild], but less flexible.
pub struct Child<'a, T: XmlWrapper> {
    parent: &'a XmlElement,
    name: &'static str,
    namespace: Namespace,
    _marker: PhantomData<T>,
}

/// An [OptionalXmlChild] extension of a [DynamicChild].
pub struct OptionalDynamicChild<'a, T: XmlWrapper>(DynamicChild<'a, T>);
/// A [RequiredXmlChild] extension of a [DynamicChild].
pub struct RequiredDynamicChild<'a, T: XmlWrapper>(DynamicChild<'a, T>);

/// An [OptionalXmlChild] extension of a [Child].
pub struct OptionalChild<'a, T: XmlWrapper>(Child<'a, T>);
/// A [RequiredXmlChild] extension of a [Child].
pub struct RequiredChild<'a, T: XmlWrapper>(Child<'a, T>);

impl<T: XmlWrapper> DynamicChild<'_, T> {
    /// Create a new instance of a [DynamicChild] for the given `parent` and `name`.
    pub fn new<'a>(parent: &'a XmlElement, name: &str) -> DynamicChild<'a, T> {
        DynamicChild {
            parent,
            name: name.to_string(),
            _marker: PhantomData,
        }
    }
}

impl<T: XmlWrapper> Child<'_, T> {
    /// Create a new instance of a [Child] for the given `parent`, `name` and `namespace`.
    pub fn new<'a>(
        parent: &'a XmlElement,
        name: &'static str,
        namespace: Namespace,
    ) -> Child<'a, T> {
        Child {
            parent,
            name,
            namespace,
            _marker: PhantomData,
        }
    }
}

impl<T: XmlWrapper> OptionalDynamicChild<'_, T> {
    /// Create a new instance of an [OptionalDynamicChild] for the given `parent` and `name`.
    pub fn new<'a>(parent: &'a XmlElement, name: &str) -> OptionalDynamicChild<'a, T> {
        OptionalDynamicChild(DynamicChild::new(parent, name))
    }
}

impl<T: XmlWrapper> RequiredDynamicChild<'_, T> {
    /// Create a new instance of a [RequiredDynamicChild] for the given `parent` and `name`.
    pub fn new<'a>(parent: &'a XmlElement, name: &str) -> RequiredDynamicChild<'a, T> {
        RequiredDynamicChild(DynamicChild::new(parent, name))
    }
}

impl<T: XmlWrapper> OptionalChild<'_, T> {
    /// Create a new instance of an [OptionalChild] for the given `parent`, `name` and `namespace`.
    pub fn new<'a>(
        parent: &'a XmlElement,
        name: &'static str,
        namespace: Namespace,
    ) -> OptionalChild<'a, T> {
        OptionalChild(Child::new(parent, name, namespace))
    }
}

impl<T: XmlWrapper> RequiredChild<'_, T> {
    /// Create a new instance of a [RequiredChild] for the given `parent`, `name` and `namespace`.
    pub fn new<'a>(
        parent: &'a XmlElement,
        name: &'static str,
        namespace: Namespace,
    ) -> RequiredChild<'a, T> {
        RequiredChild(Child::new(parent, name, namespace))
    }
}

impl<T: XmlWrapper> XmlChild<T> for DynamicChild<'_, T> {
    fn parent(&self) -> &XmlElement {
        self.parent
    }

    fn simple_name(&self) -> &str {
        self.name.as_str()
    }
}

impl<T: XmlWrapper> XmlChild<T> for Child<'_, T> {
    fn parent(&self) -> &XmlElement {
        self.parent
    }

    fn simple_name(&self) -> &str {
        self.name
    }

    fn namespace(&self) -> Option<Namespace> {
        Some(self.namespace)
    }

    fn qualified_name(&self, _write_doc: bool) -> Result<QualifiedName, String> {
        make_qualified_name(self.namespace, self.name)
    }
}

impl<T: XmlWrapper> XmlChild<T> for OptionalDynamicChild<'_, T> {
    fn parent(&self) -> &XmlElement {
        self.0.parent
    }

    fn simple_name(&self) -> &str {
        self.0.name.as_str()
    }
}

impl<T: XmlWrapper> XmlChild<T> for RequiredDynamicChild<'_, T> {
    fn parent(&self) -> &XmlElement {
        self.0.parent
    }

    fn simple_name(&self) -> &str {
        self.0.name.as_str()
    }
}

impl<T: XmlWrapper> XmlChild<T> for OptionalChild<'_, T> {
    fn parent(&self) -> &XmlElement {
        self.0.parent
    }

    fn simple_name(&self) -> &str {
        self.0.name
    }

    fn namespace(&self) -> Option<Namespace> {
        self.0.namespace()
    }

    fn qualified_name(&self, write_doc: bool) -> Result<QualifiedName, String> {
        self.0.qualified_name(write_doc)
    }
}

impl<T: XmlWrapper> XmlChild<T> for RequiredChild<'_, T> {
    fn parent(&self) -> &XmlElement {
        self.0.parent
    }

    fn simple_name(&self) -> &str {
        self.0.name
    }

    fn namespace(&self) -> Option<Namespace> {
        self.0.namespace()
    }

    fn qualified_name(&self, write_doc: bool) -> Result<QualifiedName, String> {
        self.0.qualified_name(write_doc)
    }
}

impl<T: XmlWrapper> OptionalXmlChild<T> for OptionalDynamicChild<'_, T> {}
impl<T: XmlWrapper> OptionalXmlChild<T> for OptionalChild<'_, T> {}
impl<T: XmlWrapper> RequiredXmlChild<T> for RequiredDynamicChild<'_, T> {}
impl<T: XmlWrapper> RequiredXmlChild<T> for RequiredChild<'_, T> {}

/// Writes the tag of the element the child is looked up on and the child's name.
///
/// The element itself is not printed: a child is a handle on one element of a document, and the
/// tag plus the name identify it without walking the tree. The implementation is hand-written
/// rather than derived: a derived one would require `T: Debug`, and `T` is the *element* type of
/// the view, which has nothing to do with whether the accessor can be printed. The `..` that ends
/// the output stands for the parts that were not printed.
impl<T: XmlWrapper> std::fmt::Debug for DynamicChild<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DynamicChild")
            .field("element", &self.parent.tag_name())
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

/// Writes the tag of the element the child is looked up on and the child's name.
///
/// The namespace is not printed either: it is fixed by the accessor's declaration, while the name
/// and the element identify the child - the same convention the property layer's hand-written
/// implementations follow. Hand-written for the reason [`DynamicChild`]'s implementation gives.
impl<T: XmlWrapper> std::fmt::Debug for Child<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Child")
            .field("element", &self.parent.tag_name())
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

/// Writes the name of the wrapper and the child view it holds.
///
/// See [`DynamicChild`]'s implementation for why these are hand-written.
impl<T: XmlWrapper> std::fmt::Debug for OptionalDynamicChild<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("OptionalDynamicChild")
            .field(&self.0)
            .finish()
    }
}

/// Writes the name of the wrapper and the child view it holds.
///
/// See [`DynamicChild`]'s implementation for why these are hand-written.
impl<T: XmlWrapper> std::fmt::Debug for RequiredDynamicChild<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("RequiredDynamicChild")
            .field(&self.0)
            .finish()
    }
}

/// Writes the name of the wrapper and the child view it holds.
///
/// See [`DynamicChild`]'s implementation for why these are hand-written.
impl<T: XmlWrapper> std::fmt::Debug for OptionalChild<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("OptionalChild").field(&self.0).finish()
    }
}

/// Writes the name of the wrapper and the child view it holds.
///
/// See [`DynamicChild`]'s implementation for why these are hand-written.
impl<T: XmlWrapper> std::fmt::Debug for RequiredChild<'_, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("RequiredChild").field(&self.0).finish()
    }
}

#[cfg(test)]
mod tests {
    use crate::constants::namespaces::{NS_EMPTY, NS_SBML_CORE};
    use crate::core::SBase;
    use crate::xml::{
        OptionalXmlChild, RequiredDynamicChild, RequiredXmlChild, XmlChild, XmlElement, XmlWrapper,
    };
    use crate::Sbml;

    /// An optional child reads, clears and replaces the element behind it: `is_set`, `get`,
    /// `clear` and `set` on the `notes` of a real model, including the old child a replacement
    /// returns.
    #[test]
    fn an_optional_child_reads_clears_and_replaces_its_element() {
        let doc = Sbml::read_path("test-inputs/model.sbml").unwrap();
        let model = doc.model().get().unwrap();

        let notes = model.notes();
        assert!(notes.is_set(), "the notes of the model are set");
        assert_eq!(notes.simple_name(), "notes");
        assert_eq!(
            notes.parent().xml_element().element(),
            model.xml_element().element(),
            "the child is looked up on the model element"
        );
        assert_eq!(notes.get().unwrap().tag_name(), "notes");

        // Clearing the child removes it and returns what was there.
        assert!(notes.clear().is_some(), "the old notes child is returned");
        assert!(!notes.is_set());

        // Setting a child where none is returns nothing, and the child is there again.
        let replacement =
            XmlElement::new_qualified(model.xml_element().document(), "notes", NS_SBML_CORE);
        assert!(notes.set(replacement).is_none());
        assert!(notes.is_set());
    }

    /// A required child of a name decided at run time writes, replaces and clears its element:
    /// the dynamic form of [`RequiredChild`](crate::xml::RequiredChild), which a caller outside
    /// the object model needs when the child is not one the object model types.
    #[test]
    fn a_required_dynamic_child_writes_replaces_and_clears_its_element() {
        let doc = Sbml::read_path("test-inputs/model.sbml").unwrap();
        let model = doc.model().get().unwrap();

        let req_child: RequiredDynamicChild<'_, XmlElement> =
            RequiredDynamicChild::new(model.xml_element(), "required");
        assert!(req_child.get_raw().is_none());
        assert_eq!(req_child.simple_name(), "required");
        assert_eq!(
            req_child.parent().xml_element().element(),
            model.xml_element().element()
        );

        let element =
            XmlElement::new_qualified(model.xml_element().document(), "required", NS_EMPTY);
        req_child.set_raw(element.clone());
        assert!(req_child.get_raw().is_some());

        // Replacing a child returns the one it displaced, detached, and the new one is readable in
        // its place.
        let replacement =
            XmlElement::new_qualified(model.xml_element().document(), "required", NS_EMPTY);
        replacement.set_text_content("Some additional content");
        let old_child = req_child.set(replacement);
        assert_eq!(old_child, element);
        assert!(old_child.parent().is_none());
        assert_eq!(req_child.get().text_content(), "Some additional content");

        req_child.clear_raw();
        assert!(req_child.get_raw().is_none());
    }

    /// A child is never set to an element that is still attached: the element is not moved away
    /// from its owner, the document is left as it was, and the same holds for the element the child
    /// already is. Clearing the element first is the way to move it.
    #[test]
    fn a_child_is_not_set_to_an_attached_element() {
        let doc = Sbml::read_path("test-inputs/model.sbml").unwrap();
        let model = doc.model().get().unwrap();
        let compartments = model
            .compartments()
            .get()
            .expect("The model has compartments.");
        let other =
            XmlElement::new_qualified(model.xml_element().document(), "model", NS_SBML_CORE);
        // `Element::clone` copies the handle, so `other` is the node now in the document.
        doc.root().element().append_child(other.element().clone());
        assert_eq!(other.parent().as_ref(), Some(doc.root()));
        let other = crate::core::Model::from(other);
        let before = doc.to_xml_string().unwrap();

        let moved = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            other.compartments().set(compartments.clone())
        }));
        assert!(moved.is_err(), "An attached list is refused.");
        assert_eq!(
            doc.to_xml_string().unwrap(),
            before,
            "A refused set changes nothing."
        );
        assert_eq!(model.compartments().get(), Some(compartments.clone()));

        let again = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            model.compartments().set(compartments.clone())
        }));
        assert!(
            again.is_err(),
            "The element a child already is is attached too."
        );
        assert_eq!(doc.to_xml_string().unwrap(), before);

        // Moving is two steps: take the list out, then set it. The list ends up under the second
        // model of the document, which the serialized document shows.
        let taken = model.compartments().clear().expect("The list is there.");
        assert!(taken.xml_element().parent().is_none());
        assert_eq!(other.compartments().set(taken.clone()), None);
        assert_eq!(other.compartments().get(), Some(taken.clone()));
        assert!(model.compartments().get().is_none());
        assert_eq!(
            taken.xml_element().parent().as_ref(),
            Some(other.xml_element())
        );
        let after = doc.to_xml_string().unwrap();
        let second_model = &after[after.rfind("<model").expect("Two models are written.")..];
        assert!(second_model.contains("<listOfCompartments"), "{after}");
        assert_eq!(after.matches("<listOfCompartments").count(), 1, "{after}");
    }
}
