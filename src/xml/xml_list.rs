use crate::core::SBase;
use crate::xml::{XmlElement, XmlWrapper};
use biodivine_lib_xml_dom::XmlError;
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
/// ```rust
/// use biodivine_lib_sbml::core::{Compartment, SId};
/// use biodivine_lib_sbml::xml::{XmlChildDefault, XmlWrapper};
/// use biodivine_lib_sbml::Sbml;
///
/// let document = Sbml::default();
/// let model = document.model().get_or_create();
/// let compartments = model.compartments().get_or_create();
/// let xml = document.xml_element().document();
/// compartments.push(Compartment::new(xml.clone(), &SId::try_from("c1").unwrap(), true));
/// compartments.push(Compartment::new(xml, &SId::try_from("c2").unwrap(), false));
/// assert_eq!(compartments.len(), 2);
///
/// for compartment in &compartments {
///     assert_eq!(compartment.xml_element().tag_name(), "compartment");
/// }
///
/// let removed = compartments.remove(1);
/// assert_eq!(removed.xml_element().tag_name(), "compartment");
/// assert_eq!(compartments.len(), 1);
/// ```
#[derive(Clone, Debug)]
pub struct XmlList<Type: XmlWrapper> {
    element: XmlElement,
    // Rust does not allow a generic type parameter which is not used inside the struct, and a
    // generic collection needs one. `PhantomData` is the standard way of saying "this type
    // parameter is intentionally unused".
    _marker: PhantomData<Type>,
}

/// Two lists are equal when they are the same list element, as every wrapper of this crate compares
/// (see [`XmlWrapper`]). The impl is written out rather than derived because a derive would require
/// the item type to be comparable as well, which the element comparison does not need.
impl<Type: XmlWrapper> PartialEq for XmlList<Type> {
    fn eq(&self, other: &Self) -> bool {
        self.element == other.element
    }
}

impl<Type: XmlWrapper> Eq for XmlList<Type> {}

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

/// The error a checked insertion into an [`XmlList`] produces.
///
/// [`XmlList::insert_checked`] and [`XmlList::push_checked`] fail in the two ways an insertion
/// can: the value is not an item of the list, so it would never read back as one, or the DOM
/// refuses to attach it to the list tag (it belongs to another document, it is the document root,
/// or attaching it would create a cycle). Every failure leaves the document unchanged.
#[non_exhaustive]
#[derive(Debug, thiserror::Error)]
pub enum XmlListError {
    /// The value is not an item of the list ([`XmlWrapper::is_list_item`]), which it would then
    /// never read back as.
    #[error("The element `{element}` is not an item of the list `{list}`.")]
    NotAnItem {
        /// The fully qualified name of the refused value.
        element: String,
        /// The fully qualified name of the list tag.
        list: String,
    },
    /// The DOM refused to attach the value to the list tag.
    #[error(transparent)]
    Xml(#[from] XmlError),
}

impl<Type: XmlWrapper> XmlWrapper for XmlList<Type> {
    fn xml_element(&self) -> &XmlElement {
        &self.element
    }
}

impl<Type: XmlWrapper> XmlList<Type> {
    /// The items of the list: the child elements its item type accepts
    /// ([`XmlWrapper::is_list_item`]), in document order.
    ///
    /// Every read, count and position of the list goes through this, so a child that is not an
    /// item - the `notes` or `annotation` of the list itself, or an element of another class -
    /// is never handed out as one and does not shift the position of the items around it.
    ///
    /// The items are filtered lazily: counting and indexing stop at what they need and never
    /// collect the items themselves (the DOM hands out the child handles of one element at once).
    fn items(&self) -> impl Iterator<Item = XmlElement> {
        self.element
            .element()
            .child_elements()
            .into_iter()
            .map(XmlElement::new)
            .filter(|it| Type::is_list_item(it))
    }

    /// Whether `value` may be inserted into this list: it has to read back as one of its items.
    fn check_item(&self, value: &XmlElement) -> Result<(), XmlListError> {
        if Type::is_list_item(value) {
            Ok(())
        } else {
            Err(XmlListError::NotAnItem {
                element: value.full_name(),
                list: self.element.full_name(),
            })
        }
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
        self.items().nth(index).map(Type::from)
    }

    /// Insert a new element into the list at the given position.
    ///
    /// The element is placed before the item at `index`, or after every child of the list when
    /// `index` is the length of the list (or more).
    ///
    /// # Panics
    ///
    /// Panics if `value` is not an item of this list ([`XmlWrapper::is_list_item`]), which it
    /// would then never read back as, or if it cannot be attached to the list tag (it is the
    /// document root, or it belongs to another document). Use
    /// [`XmlList::insert_checked`] to handle either failure without panicking.
    pub fn insert(&self, index: usize, value: Type) {
        self.insert_checked(index, value)
            .unwrap_or_else(|error| panic!("{error}"));
    }

    /// Insert a new element into the list at the given position, without panicking.
    ///
    /// The element is placed before the item at `index`, or after every child of the list when
    /// `index` is the length of the list (or more), exactly as [`XmlList::insert`] places it.
    /// Inserting an item that is already in the list moves it: the element is placed before
    /// the item at `index` in the list as it stands, not at a position counted after the
    /// move.
    ///
    /// # Errors
    ///
    /// Returns [`XmlListError::NotAnItem`] if `value` is not an item of this list
    /// ([`XmlWrapper::is_list_item`]), which it would then never read back as, and
    /// [`XmlListError::Xml`] if the DOM refuses to attach it to the list tag (it belongs to
    /// another document, it is the document root, or attaching it would create a cycle).
    /// The document is unchanged when an error is returned.
    pub fn insert_checked(&self, index: usize, value: Type) -> Result<(), XmlListError> {
        let value: XmlElement = value.into();
        self.check_item(&value)?;
        let child = value.into_element().node();
        let parent = self.element.element();
        // Placing the value before the item at `index` (rather than at a child position
        // counted before the insertion) is what makes moving an item that is already in
        // this list land before that item: the DOM resolves the sibling after detaching
        // the value from wherever it was.
        match self.get_checked(index) {
            Some(sibling) => {
                parent.insert_before_checked(sibling.xml_element().element().node(), child)
            }
            None => parent.append_child_checked(child),
        }
        .map_err(XmlListError::Xml)
    }

    /// Remove an element at the given position and return the removed value.
    ///
    /// # Panics
    ///
    /// Panics if `index >= len`. Use [`XmlList::remove_checked`] to handle that without
    /// panicking.
    pub fn remove(&self, index: usize) -> Type {
        self.remove_checked(index)
            .unwrap_or_else(|| panic!("Item at position {index} does not exist."))
    }

    /// Remove an element at the given position and return the removed value, or `None`
    /// if `index >= len`.
    pub fn remove_checked(&self, index: usize) -> Option<Type> {
        let element = self.items().nth(index)?;
        element.element().detach();
        Some(Type::from(element))
    }

    /// Append an element at the end of the list, as a stack pushes.
    ///
    /// # Panics
    ///
    /// Panics if `value` is not an item of this list or cannot be attached to the list
    /// tag. Use [`XmlList::push_checked`] to handle either failure without panicking.
    pub fn push(&self, value: Type) {
        self.push_checked(value)
            .unwrap_or_else(|error| panic!("{error}"));
    }

    /// Append an element at the end of the list, as a stack pushes, without panicking.
    ///
    /// # Errors
    ///
    /// As [`XmlList::insert_checked`]: [`XmlListError::NotAnItem`] if `value` is not an
    /// item of this list, and [`XmlListError::Xml`] if the DOM refuses to attach it to
    /// the list tag. The document is unchanged when an error is returned.
    pub fn push_checked(&self, value: Type) -> Result<(), XmlListError> {
        let value: XmlElement = value.into();
        self.check_item(&value)?;
        self.element
            .element()
            .append_child_checked(value.into_element().node())
            .map_err(XmlListError::Xml)
    }

    /// Remove the element at the end of the list and return it, as a stack pops.
    ///
    /// # Panics
    ///
    /// Panics if the list is already empty. Use [`XmlList::pop_checked`] to handle that
    /// without panicking.
    pub fn pop(&self) -> Type {
        self.pop_checked()
            .unwrap_or_else(|| panic!("Cannot pop an element from an empty XML list."))
    }

    /// Remove the element at the end of the list and return it, as a stack pops, or
    /// `None` if the list is already empty.
    pub fn pop_checked(&self) -> Option<Type> {
        let element = self.items().last()?;
        element.element().detach();
        Some(Type::from(element))
    }

    /// Read the element at the end of the list without removing it, as a stack peeks.
    ///
    /// # Panics
    ///
    /// Panics if the list is already empty. Use [`XmlList::top_checked`] to handle that
    /// without panicking.
    pub fn top(&self) -> Type {
        self.top_checked()
            .unwrap_or_else(|| panic!("Cannot read the top element of an empty XML list."))
    }

    /// Read the element at the end of the list without removing it, as a stack peeks, or
    /// `None` if the list is already empty.
    pub fn top_checked(&self) -> Option<Type> {
        self.items().last().map(Type::from)
    }

    /// Get the number of items contained in the list.
    ///
    /// This walks the child nodes of the wrapped tag (text, comments and the children that are not
    /// items do not count), so it is proportional to the length of the list; a caller that needs
    /// the items as well reads them through [`XmlList::iter`] or [`XmlList::as_vec`], which walk
    /// the children only once.
    pub fn len(&self) -> usize {
        self.items().count()
    }

    /// Check if the list is empty.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// A vector of all the elements contained in the list, in order.
    pub fn as_vec(&self) -> Vec<Type> {
        self.items().map(Type::from).collect()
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
            elements: self.items().collect::<Vec<_>>().into_iter(),
            _marker: PhantomData,
        }
    }
}

// The blanket impl is not a shortcut: `XmlList` is one type for two kinds of list. The first is the
// typed list of SBML objects (`XmlList<Species>`, which 67 accessors of this crate return). The
// second is the *untyped payload* list of a package the crate does not type (`XmlList<XmlElement>`,
// which `extension::tests` builds through the blanket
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
    use super::{XmlList, XmlListError};
    use crate::core::Compartment;
    use crate::xml::XmlElement;
    use crate::xml::{
        OptionalXmlChild, RequiredXmlProperty, XmlChild, XmlChildDefault, XmlWrapper,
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

        // A second compartment, built in the same document, joins the list after the first.
        let compartment2 = Compartment::new(
            compartment1.xml_element().document(),
            &crate::core::sbase::sid("comp2"),
            false,
        );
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

        let expected = ["comp2", "comp1"];
        let id = |item: Compartment| item.id().get().as_str().to_string();
        assert_eq!(content.iter().map(id).collect::<Vec<_>>(), expected);
        assert_eq!(
            content.as_vec().into_iter().map(id).collect::<Vec<_>>(),
            expected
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
    }

    /// A Level 3 Version 2 model whose `listOfCompartments` carries, beside its items, the
    /// children every SBML object may carry and one element of another class; `extra` is added to
    /// the model.
    fn mixed_list(extra: &str) -> Sbml {
        Sbml::read_str(&format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"
                     xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1"
                     comp:required="true">
                 <model id="m">
                   <listOfCompartments>
                     <notes><p xmlns="http://www.w3.org/1999/xhtml">A note.</p></notes>
                     <annotation><x xmlns="urn:x"/></annotation>
                     <compartment id="a" constant="true"/>
                     <comp:listOfReplacedElements/>
                     <parameter id="p" constant="true"/>
                     <compartment id="b" constant="true"/>
                   </listOfCompartments>
                   {extra}
                 </model>
               </sbml>"#
        ))
        .expect("The test document is well-formed XML.")
    }

    fn ids(list: &XmlList<Compartment>) -> Vec<String> {
        list.iter().map(|it| it.id().get().to_string()).collect()
    }

    /// A list reads, counts and indexes only its items: the `notes`, the `annotation`, a package's
    /// object child and an element of another class are children of the list, not items of it.
    #[test]
    fn a_list_reads_only_its_items() {
        let document = mixed_list("");
        let model = document.model().get().unwrap();
        let list = model.compartments().get().unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(ids(&list), ["a", "b"]);
        assert_eq!(list.get(1).id().get().as_str(), "b");
        assert!(list.get_checked(2).is_none());
        assert_eq!(list.as_vec().len(), 2);
        assert_eq!(list.xml_element().child_elements().len(), 6);

        // Positions are item positions: an insertion at 1 lands directly before the item at 1, and
        // the children that are not items stay where they were.
        let document_handle = list.xml_element().document();
        let c = Compartment::new(document_handle.clone(), &crate::core::sbase::sid("c"), true);
        list.insert(1, c);
        assert_eq!(ids(&list), ["a", "c", "b"]);
        let removed = list.remove(0);
        assert_eq!(removed.id().get().as_str(), "a");
        assert_eq!(ids(&list), ["c", "b"]);
        let names = list
            .xml_element()
            .child_elements()
            .iter()
            .map(|it| it.tag_name())
            .collect::<Vec<_>>();
        // `c` went directly before `b`, the item at position 1, and `a` left from the front.
        assert_eq!(
            names,
            [
                "notes",
                "annotation",
                "listOfReplacedElements",
                "parameter",
                "compartment",
                "compartment"
            ]
        );
    }

    /// An element that would not read back as an item is not pushed: it would vanish from the list.
    #[test]
    fn a_list_refuses_an_element_that_is_not_its_item() {
        let document = mixed_list("");
        let list = document
            .model()
            .get()
            .unwrap()
            .compartments()
            .get()
            .unwrap();
        let parameter = crate::core::Parameter::new(
            list.xml_element().document(),
            &crate::core::sbase::sid("q"),
            true,
        );
        let pushed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            list.push(Compartment::from(parameter.xml_element().clone()))
        }));
        assert!(pushed.is_err());
        let inserted = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            list.insert(0, Compartment::from(parameter.xml_element().clone()))
        }));
        assert!(inserted.is_err());
        assert_eq!(list.len(), 2);
    }

    /// An untyped list still skips the children every object may carry, and a subclass with an
    /// element name of its own is an item of its superclass's list: a Multi `intraSpeciesReaction`
    /// is a reaction of the model.
    #[test]
    fn an_untyped_list_and_a_subclass_list_read_their_items() {
        let document = mixed_list(
            r#"<listOfReactions xmlns:multi="http://www.sbml.org/sbml/level3/version1/multi/version1">
                 <annotation/>
                 <reaction id="r" reversible="false"/>
                 <multi:intraSpeciesReaction id="i" reversible="false"/>
               </listOfReactions>"#,
        );
        let model = document.model().get().unwrap();
        let list = model.compartments().get().unwrap();
        let untyped = XmlList::<XmlElement>::from(list.xml_element().clone());
        assert_eq!(untyped.len(), 3, "the two compartments and the parameter");

        let reactions = model.reactions().get().unwrap();
        let ids = reactions
            .iter()
            .map(|it| it.id().get().to_string())
            .collect::<Vec<_>>();
        assert_eq!(ids, ["r", "i"]);
    }

    /// The children every object may carry, as the list reads them, are the ones the element
    /// tables grant every object.
    #[test]
    fn the_object_children_are_the_ones_every_object_permits() {
        let mut names = crate::xml::xml_object::OBJECT_CHILDREN
            .iter()
            .map(|(_, name)| *name)
            .collect::<Vec<_>>();
        names.sort();
        let mut table = crate::constants::element::ALLOWED_SBASE_CHILDREN.to_vec();
        table.sort();
        assert_eq!(names, table);
    }

    /// An `uncertainty` is an object child in the Distributions draft schema and the item of a
    /// `listOfUncertainties` in the release, so an untyped list of uncertainties reads its items,
    /// and an `uncertainty` on another list is still not one of the list's items.
    #[test]
    fn an_untyped_list_of_uncertainties_reads_its_items() {
        let document = Sbml::read_str(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"
                     xmlns:distrib="http://www.sbml.org/sbml/level3/version1/distrib/version1"
                     distrib:required="true">
                 <model id="m">
                   <listOfParameters>
                     <distrib:uncertainty/>
                     <parameter id="p" constant="true">
                       <distrib:listOfUncertainties>
                         <distrib:uncertainty/>
                         <distrib:uncertainty/>
                       </distrib:listOfUncertainties>
                     </parameter>
                   </listOfParameters>
                 </model>
               </sbml>"#,
        )
        .expect("The test document is well-formed XML.");
        let model = document.model().get().unwrap();
        let parameters = model.parameters().get().unwrap();
        let untyped = XmlList::<XmlElement>::from(parameters.xml_element().clone());
        assert_eq!(
            untyped.len(),
            1,
            "the parameter, not the list's own uncertainty"
        );
        let uncertainties = parameters.get(0).xml_element().child_elements()[0].clone();
        let untyped = XmlList::<XmlElement>::from(uncertainties);
        assert_eq!(untyped.len(), 2);
    }

    /// The checked removals answer `None` on an empty list and out of range instead of
    /// panicking, while the panicking forms keep panicking; once an item is there, the
    /// checked forms read and remove it exactly as the panicking ones do.
    #[test]
    fn the_checked_removals_answer_none_instead_of_panicking() {
        let document = Sbml::default();
        let model = document.model().get_or_create();
        let list = model.compartments().get_or_create();
        assert!(list.is_empty());
        assert!(list.remove_checked(0).is_none());
        assert!(list.remove_checked(5).is_none());
        assert!(list.pop_checked().is_none());
        assert!(list.top_checked().is_none());

        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { list.get(5) })).is_err()
        );
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { list.remove(0) })).is_err()
        );
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { list.pop() })).is_err());
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { list.top() })).is_err());
        assert!(list.is_empty());

        let compartment = Compartment::new(
            document.xml_element().document(),
            &crate::core::sbase::sid("only"),
            true,
        );
        list.push_checked(compartment).unwrap();
        assert_eq!(
            list.top_checked().unwrap().id().get().as_str(),
            "only",
            "top reads without removing"
        );
        assert_eq!(list.len(), 1);
        assert!(list.remove_checked(1).is_none());
        assert_eq!(list.pop_checked().unwrap().id().get().as_str(), "only");
        assert!(list.pop_checked().is_none());
        assert!(list.is_empty());
    }

    /// A checked insertion refuses a value built in another document and a value that is
    /// not an item of the list, leaving the list and the refused value unchanged.
    #[test]
    fn the_checked_insertions_refuse_foreign_and_non_item_values() {
        let document = mixed_list("");
        let list = document
            .model()
            .get()
            .unwrap()
            .compartments()
            .get()
            .unwrap();
        assert_eq!(ids(&list), ["a", "b"]);

        let other = Sbml::default();
        let foreign = Compartment::new(
            other.xml_element().document(),
            &crate::core::sbase::sid("foreign"),
            true,
        );
        assert!(matches!(
            list.push_checked(foreign.clone()),
            Err(XmlListError::Xml(_))
        ));
        assert!(matches!(
            list.insert_checked(0, foreign.clone()),
            Err(XmlListError::Xml(_))
        ));
        assert_eq!(ids(&list), ["a", "b"]);
        assert!(
            foreign.xml_element().parent().is_none(),
            "the refused value stays detached in its own document"
        );

        let parameter = crate::core::Parameter::new(
            list.xml_element().document(),
            &crate::core::sbase::sid("q"),
            true,
        );
        let not_an_item = Compartment::from(parameter.xml_element().clone());
        assert!(matches!(
            list.push_checked(not_an_item.clone()),
            Err(XmlListError::NotAnItem { .. })
        ));
        assert!(matches!(
            list.insert_checked(1, not_an_item),
            Err(XmlListError::NotAnItem { .. })
        ));
        assert_eq!(ids(&list), ["a", "b"]);
    }

    /// Checked insertions place an item before the item at the index, append past the end,
    /// and move an item that is already in the list before the item at the index.
    #[test]
    fn the_checked_insertions_place_and_move_items() {
        let document = mixed_list("");
        let list = document
            .model()
            .get()
            .unwrap()
            .compartments()
            .get()
            .unwrap();
        let document_handle = list.xml_element().document();
        let new = |id: &str| {
            Compartment::new(document_handle.clone(), &crate::core::sbase::sid(id), true)
        };

        // An index past the end appends, as `insert` does; an index in range goes before
        // the item at that position.
        list.insert_checked(99, new("c")).unwrap();
        assert_eq!(ids(&list), ["a", "b", "c"]);
        list.insert_checked(0, new("d")).unwrap();
        assert_eq!(ids(&list), ["d", "a", "b", "c"]);
        list.insert_checked(2, new("e")).unwrap();
        assert_eq!(ids(&list), ["d", "a", "e", "b", "c"]);

        // Moving `b` (at position 3) to position 1 puts it before `a`, the item at
        // position 1 as the list stands, and moving `d` to position 4 puts it before
        // `c`; inserting an item before itself changes nothing.
        list.insert_checked(1, list.get(3)).unwrap();
        assert_eq!(ids(&list), ["d", "b", "a", "e", "c"]);
        list.insert_checked(4, list.get(0)).unwrap();
        assert_eq!(ids(&list), ["b", "a", "e", "d", "c"]);
        list.insert_checked(1, list.get(1)).unwrap();
        assert_eq!(ids(&list), ["b", "a", "e", "d", "c"]);

        // The checked stack ends agree with the panicking ones on a non-empty list.
        list.push_checked(new("f")).unwrap();
        assert_eq!(list.top_checked().unwrap().id().get().as_str(), "f");
        assert_eq!(list.pop_checked().unwrap().id().get().as_str(), "f");
        assert_eq!(list.remove_checked(0).unwrap().id().get().as_str(), "b");
        assert_eq!(ids(&list), ["a", "e", "d", "c"]);
        assert!(list.remove_checked(4).is_none());
    }
}
