use crate::core::SBase;
use crate::xml::{XmlElement, XmlWrapper};
use std::marker::PhantomData;

/// [XmlList] is a generic implementation of [XmlWrapper] that represents a typed list of
/// elements. That is, each child node of the wrapped tag represents one instance of
/// a particular [XmlWrapper] type.
///
/// The actual type of the list items (generic parameter `Type`) has to implement
/// [XmlWrapper] so that each child element can be wrapped into the correct typed structure.
/// This conversion is infallible: an element is wrapped as `Type` regardless of whether it
/// actually is a valid `Type`, and validity is decided by the validation layer.
///
/// The list tag must not contain any other content other than the list items.
///
/// ## Example
///
/// ```
/// use biodivine_lib_sbml::core::Compartment;
/// use biodivine_lib_sbml::xml::{OptionalXmlChild, XmlWrapper};
/// use biodivine_lib_sbml::Sbml;
///
/// let document = Sbml::read_path("test-inputs/model.sbml").expect("a readable document");
/// let model = document.model().get().expect("the document has a model");
/// let compartments = model.compartments().get().expect("a list of compartments");
///
/// assert_eq!(compartments.len(), 1);
/// for compartment in &compartments {
///     // Every item is the typed wrapper of one child element.
///     assert_eq!(compartment.xml_element().tag_name(), "compartment");
/// }
///
/// // A new item is attached to the end of the list and can be removed again.
/// compartments.push(Compartment::new_empty(document.xml_element().document()));
/// assert_eq!(compartments.len(), 2);
/// let removed = compartments.remove(1);
/// assert_eq!(removed.xml_element().tag_name(), "compartment");
/// ```
#[derive(Clone, Debug)]
pub struct XmlList<Type: XmlWrapper> {
    element: XmlElement,
    // Rust does not allow a generic type parameter which is not used inside the struct, and a
    // generic collection needs one. `PhantomData` is the standard way of saying "this type
    // parameter is intentionally unused".
    _marker: PhantomData<Type>,
}

impl<Type: XmlWrapper> From<XmlList<Type>> for XmlElement {
    fn from(element: XmlList<Type>) -> Self {
        element.element
    }
}

impl<Type: XmlWrapper> From<XmlElement> for XmlList<Type> {
    fn from(element: XmlElement) -> Self {
        XmlList {
            element,
            _marker: PhantomData,
        }
    }
}

impl<Type: XmlWrapper> XmlWrapper for XmlList<Type> {
    fn xml_element(&self) -> &XmlElement {
        &self.element
    }
}

impl<Type: XmlWrapper> XmlList<Type> {
    /// Map an "outside" index referencing a child element to an "inside" index referencing
    /// a proper XML node (i.e. accounting for text and comments).
    ///
    /// Returns `None` if the index does not exist.
    fn remap_index(&self, mut outside_index: usize) -> Option<usize> {
        for (inside_index, child) in self.element.element().children().iter().enumerate() {
            if child.as_element().is_some() {
                if outside_index == 0 {
                    return Some(inside_index);
                }
                outside_index -= 1;
            }
        }
        None
    }

    /// Get the element of this list at the position specified by `index`.
    ///
    /// # Panics
    ///
    /// Panics if the specified item does not exist.
    pub fn get(&self, index: usize) -> Type {
        self.get_checked(index)
            .unwrap_or_else(|| panic!("No XML element at position {index}."))
    }

    /// Get the element of this list at the position specified by `index`, or `None`
    /// if such position does not exist.
    pub fn get_checked(&self, index: usize) -> Option<Type> {
        self.element.get_child_at(index).map(Type::from)
    }

    /// Insert a new element into the list at the given position.
    ///
    /// # Panics
    ///
    /// Panics if `value` cannot be attached to the list tag (it is the document root, or it
    /// belongs to another document).
    pub fn insert(&self, index: usize, value: Type) {
        let index = self
            .remap_index(index)
            .unwrap_or_else(|| self.element.element().children().len());
        let value: XmlElement = value.into();
        self.element
            .element()
            .insert_child(index, value.into_element().node());
    }

    /// Remove an element at the given position and return the removed value.
    ///
    /// # Panics
    ///
    /// Panics if `index >= len`.
    pub fn remove(&self, index: usize) -> Type {
        let Some(element) = self.element.get_child_at(index) else {
            panic!("Item at position {index} does not exist.");
        };
        element.element().detach();
        Type::from(element)
    }

    /// Append an element at the end of the list, as a stack pushes.
    ///
    /// # Panics
    ///
    /// Panics if `value` cannot be attached to the list tag.
    pub fn push(&self, value: Type) {
        self.insert(self.len(), value)
    }

    /// Remove the element at the end of the list and return it, as a stack pops.
    ///
    /// # Panics
    ///
    /// Panics if the list is already empty.
    pub fn pop(&self) -> Type {
        let Some(index) = self.len().checked_sub(1) else {
            panic!("Cannot pop an element from an empty XML list.")
        };
        self.remove(index)
    }

    /// Read the element at the end of the list without removing it, as a stack peeks.
    ///
    /// # Panics
    ///
    /// Panics if the list is already empty.
    pub fn top(&self) -> Type {
        let Some(index) = self.len().checked_sub(1) else {
            panic!("Cannot read the top element of an empty XML list.")
        };
        self.get(index)
    }

    /// Get the number of elements contained in the list.
    ///
    /// This walks the child nodes of the wrapped tag (text and comments do not count), so it is
    /// proportional to the length of the list; a caller that needs the items as well reads them
    /// through [`XmlList::iter`] or [`XmlList::as_vec`], which walk the children only once.
    pub fn len(&self) -> usize {
        self.element.child_element_count()
    }

    /// Check if the list is empty.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// A vector of all the elements contained in the list, in order.
    pub fn as_vec(&self) -> Vec<Type> {
        self.element
            .child_elements()
            .into_iter()
            .map(Type::from)
            .collect()
    }

    /// An iterator over the elements of the list.
    ///
    /// The child elements are read once, when the iterator is created, and every item is then
    /// the typed wrapper of one of them; the iterator is therefore linear in the length of the
    /// list, unlike a loop over [`XmlList::get`] positions, which reads the children for every
    /// position. A `for item in &list` loop is this iterator: a shared reference to a list
    /// implements [`IntoIterator`].
    ///
    /// The return type is opaque: the iterator type is an implementation detail, so this
    /// signature promises an [`Iterator`] over the items and nothing about how the items are
    /// stored. A caller who needs the exact length of an iterator (rather than of the list) reads
    /// it from `<&XmlList<Type> as IntoIterator>::IntoIter`, which is the same iterator under the
    /// name [`IntoIterator`] gives it.
    pub fn iter(&self) -> impl Iterator<Item = Type> + '_ {
        self.concrete_iter()
    }

    /// The iterator of [`XmlList::iter`], with its type written down.
    ///
    /// [`XmlList::iter`] returns an opaque type (D15 in `docs/design/decisions.md`), so the only
    /// place that can name this one is the [IntoIterator] impl, whose `IntoIter` is an associated
    /// type. The construction lives here so that the two entry points cannot drift.
    fn concrete_iter(&self) -> XmlListIterator<'_, Type> {
        XmlListIterator {
            elements: self.element.child_elements().into_iter(),
            _marker: PhantomData,
        }
    }
}

// The blanket impl is not a shortcut: `XmlList` is one type for two kinds of list. The first is the
// typed list of SBML objects (`XmlList<Species>`, which 67 accessors of this crate return). The
// second is the *untyped payload* list of a package the crate does not type (`XmlList<XmlElement>`,
// which `examples/basic_example.rs` and `extension::tests` build through the blanket
// `XmlChildDefault` impl of `xml/xml_child.rs`). The validation engine needs the impl as well:
// `core::validation` walks a list as an object of its own, so `XmlList<T>: SBase` has to hold for
// every item type, and narrowing the bound to `T: SBase` does not compile. Nor are the fifteen
// accessors a list then inherits a surface that means nothing on a container: the core derives
// every `ListOf` class from `SBase`, rule `20232` gives a `listOfEvents` its own `id`, `name`,
// `metaid` and `sboTerm`, and the element tables hand every list the `notes` and `annotation` of
// any other object, which is why the validator walks a list at all. What a list does not offer is
// the surface of its *items*: `list.id()` reads the container. Splitting the two into a second list
// type would re-type every list-returning signature of the crate, so the type stays one.
impl<T: XmlWrapper> SBase for XmlList<T> {}

/// An iterator over the elements of a [XmlList], created by [XmlList::iter] and by the
/// [IntoIterator] impl of `&XmlList`.
///
/// The iterator reads the child elements once, when it is created, so advancing it does not
/// walk the document again. Every item is the typed wrapper of one child element, exactly as
/// [`XmlList::get`] returns for the item's position.
///
/// The type is declared here and not exported: [`XmlList::iter`] returns an opaque [`Iterator`],
/// and the only path to this type from outside the crate is the `IntoIter` associated type of
/// `&XmlList` (D15 in `docs/design/decisions.md`). It is `pub` because that associated type has to
/// be nameable by the trait's implementation, not because it is part of the crate's surface.
pub struct XmlListIterator<'a, T: XmlWrapper> {
    elements: std::vec::IntoIter<XmlElement>,
    _marker: PhantomData<&'a XmlList<T>>,
}

impl<T: XmlWrapper> Iterator for XmlListIterator<'_, T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.elements.next().map(T::from)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.elements.size_hint()
    }
}

impl<T: XmlWrapper> ExactSizeIterator for XmlListIterator<'_, T> {
    fn len(&self) -> usize {
        self.elements.len()
    }
}

// Iterating a list by reference is the `iter()` above, so that `for item in &list` reads the list
// the same way an explicit `list.iter()` loop does (and no other iteration protocol exists: an
// owned `XmlList` does not implement `IntoIterator`, because the list is a shared handle to the
// document's elements and consuming it would suggest ownership it does not have).
impl<'a, Type: XmlWrapper> IntoIterator for &'a XmlList<Type> {
    type Item = Type;
    type IntoIter = XmlListIterator<'a, Type>;

    fn into_iter(self) -> Self::IntoIter {
        self.concrete_iter()
    }
}

#[cfg(test)]
mod tests {
    use crate::core::Compartment;
    use crate::xml::{
        OptionalXmlChild, RequiredXmlProperty, XmlChild, XmlDefault, XmlProperty, XmlWrapper,
    };
    use crate::Sbml;

    /// A list of children inserts, removes, pushes and pops its items, and the items keep their
    /// identity across the operations: the `listOfCompartments` of a real model, with a second
    /// compartment built in the same document.
    #[test]
    fn a_list_of_children_inserts_removes_pushes_and_pops_its_items() {
        let doc = Sbml::read_path("test-inputs/model.sbml").unwrap();
        let model = doc.model().get().unwrap();
        let list = model.compartments();

        assert!(list.is_set());
        assert_eq!(list.simple_name(), "listOfCompartments");
        assert_eq!(
            list.parent().xml_element().element(),
            model.xml_element().element()
        );
        let content = list.get().unwrap();
        assert_eq!(content.len(), 1);
        let compartment1 = content.get(0);
        assert!(compartment1.constant().get());
        assert_eq!(compartment1.id().get().as_str(), "comp1");

        // A second compartment, built in the same document, joins the list in the middle.
        let compartment2: Compartment = Compartment::default(compartment1.xml_element().document());
        compartment2
            .constant()
            .set_raw("false".to_string())
            .unwrap();
        compartment2.id().set_raw("comp2".to_string()).unwrap();
        content.insert(1, compartment2.clone());
        assert_eq!(content.len(), 2);
        assert_eq!(
            content.get(0).xml_element().element(),
            compartment1.xml_element().element()
        );
        assert_eq!(
            content.get(1).xml_element().element(),
            compartment2.xml_element().element()
        );

        // Removing an item shifts the rest, and pushing puts one back at the end.
        content.remove(0);
        assert_eq!(content.len(), 1);
        assert_eq!(
            content.get(0).xml_element().element(),
            compartment2.xml_element().element()
        );
        content.push(compartment1.clone());
        assert_eq!(content.len(), 2);
        assert_eq!(
            content.get(0).xml_element().element(),
            compartment2.xml_element().element()
        );
        assert_eq!(
            content.get(1).xml_element().element(),
            compartment1.xml_element().element()
        );

        // Popping removes the last item, and `top` reads it without taking it away.
        assert_eq!(
            content.top().xml_element().element(),
            compartment1.xml_element().element()
        );
        content.pop();
        assert_eq!(content.len(), 1);
        assert_eq!(
            content.get(0).xml_element().element(),
            compartment2.xml_element().element()
        );

        // The opaque iterator of `XmlList::iter` yields the same items, in the same order, as the
        // indexed reads: it is the one walk of the children, not a second view of them.
        assert_eq!(content.iter().count(), content.len());
        assert_eq!(
            content
                .iter()
                .map(|item| item.id().get().as_str().to_string())
                .collect::<Vec<_>>(),
            content
                .as_vec()
                .iter()
                .map(|item| item.id().get().as_str().to_string())
                .collect::<Vec<_>>()
        );
    }
}
