use crate::xml::XmlWrapper;
use biodivine_lib_xml_dom::xml_spec::Text;
use biodivine_lib_xml_dom::{Document, Element, Namespace, QualifiedName};
use std::collections::BTreeMap;

/// A thin, type-safe wrapper around a single [`Element`] of a [`Document`].
///
/// Internally, an `XmlElement` is just a handle to an element of a
/// [biodivine_lib_xml_dom] document. Such a handle is cheap to clone, thread-safe and
/// keeps the underlying element alive, so no external locking or reference counting is
/// necessary. This is a deliberate change from the previous design, which wrapped the
/// document in an `Arc<RwLock<..>>`.
///
/// The wrapper adds the small set of convenience operations that the SBML object model
/// needs on top of the raw [biodivine_lib_xml_dom] API. Access to the underlying element
/// is explicit through [`XmlElement::element`] and [`XmlElement::into_element`]; the
/// `XmlElement` intentionally does **not** dereference to [`Element`], so the set of
/// available operations is visible in one place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct XmlElement(Element);

impl XmlElement {
    /// Wrap an existing [biodivine_lib_xml_dom] element.
    pub fn new(element: Element) -> XmlElement {
        XmlElement(element)
    }

    /// Create a new, detached element with the given local `name` in the given `namespace`.
    ///
    /// The namespace is declared on the new element if it is not already in scope, so that the
    /// resulting element serializes correctly wherever it is later attached.
    ///
    /// ## The core namespace is resolved against the document
    ///
    /// The SBML core namespace is the one case in which the requested namespace is a *marker*
    /// rather than a literal URL: the core namespace of a document is the namespace of *its* level
    /// and version, and [`URL_SBML_CORE`](crate::URL_SBML_CORE) names only one of them (the
    /// namespace this crate writes with). An element created in the core namespace therefore joins
    /// the level of the document it is created for, so that adding a compartment to a Level 3
    /// Version 1 document produces a Level 3 Version 1 `<compartment>` and not a document that
    /// mixes two core namespaces. Every namespace that is not the core one is used literally.
    ///
    /// # Panics
    ///
    /// Panics if `name` is not a valid XML name, or if `namespace` is not a valid XML namespace.
    /// The constant SBML namespaces are always valid.
    pub fn new_qualified(
        document: Document,
        name: &str,
        namespace: crate::constants::namespaces::Namespace,
    ) -> XmlElement {
        let namespace = if namespace.1 == crate::URL_SBML_CORE {
            crate::constants::namespaces::document_core_namespace_for(&document)
        } else {
            namespace
        };
        let qualified_name = crate::constants::namespaces::qualified_name(namespace, name)
            .expect("The provided element name is not a valid XML name.");
        let element = XmlElement(document.create_element(qualified_name));
        if let Some(namespace) = crate::constants::namespaces::to_xml_namespace(namespace) {
            element.ensure_namespace(&namespace);
        }
        element
    }

    /// Create a new, detached element with the given local `name` in the given `namespace`,
    /// **without** declaring that namespace on it.
    ///
    /// This is the sibling of [`XmlElement::new_qualified`] for the one situation in which
    /// declaring the namespace on every created element is wrong: building a whole subtree at once,
    /// where the namespace belongs on the *root* of the new subtree and would otherwise be repeated
    /// on every node below it. The element's name still *is* the qualified name; only the
    /// declaration is missing, and the caller is responsible for it.
    ///
    /// The declaration then comes from whichever of these applies:
    ///
    ///  * the subtree root is attached below an element that already makes the namespace visible
    ///    (the usual case: a formula's `math` element declares MathML once), or
    ///  * [`XmlElement::ensure_namespace`] is called on the subtree root, which is what
    ///    `MathNode::push` does for a subtree that enters a live document and what a caller does for
    ///    a subtree that is serialized on its own.
    ///
    /// # Panics
    ///
    /// As [`XmlElement::new_qualified`]: the name has to be a valid XML name and the namespace a
    /// valid XML namespace, which the constant SBML namespaces always are.
    pub(crate) fn new_qualified_undeclared(
        document: Document,
        name: &str,
        namespace: crate::constants::namespaces::Namespace,
    ) -> XmlElement {
        let qualified_name = crate::constants::namespaces::qualified_name(namespace, name)
            .expect("The provided element name is not a valid XML name.");
        XmlElement(document.create_element(qualified_name))
    }

    /// A reference to the underlying [biodivine_lib_xml_dom] element.
    pub fn element(&self) -> &Element {
        &self.0
    }

    /// Consume this wrapper and return the underlying [biodivine_lib_xml_dom] element.
    pub fn into_element(self) -> Element {
        self.0
    }

    /// The document to which this element belongs.
    pub fn document(&self) -> Document {
        self.0.document()
    }

    /// The expanded (qualified) name of this element.
    pub fn qualified_name(&self) -> QualifiedName {
        self.0.qualified_name()
    }

    /// The local name of this element (without any namespace prefix).
    pub fn tag_name(&self) -> String {
        self.0.local_name().as_str().to_string()
    }

    /// The fully qualified name of this element, including the namespace prefix if one is
    /// attached to the name (e.g. `layout:speciesGlyph`).
    pub fn full_name(&self) -> String {
        self.0.qualified_name().to_string()
    }

    /// The URL of the namespace of this element, or an empty string if the element is in no
    /// namespace.
    pub fn namespace_url(&self) -> String {
        self.0
            .namespace()
            .map(|it| it.uri().to_string())
            .unwrap_or_default()
    }

    /// The attributes of this element, keyed by their expanded name.
    ///
    /// The map is a copy of the element's attribute list; use [`XmlElement::get_attribute`] to
    /// read a single attribute, which does not copy the list.
    pub fn attributes(&self) -> BTreeMap<QualifiedName, Text> {
        self.0.attributes()
    }

    /// Returns `true` if this element has an attribute with the given local name, ignoring
    /// the namespace of the attribute.
    ///
    /// The lookup is a single attribute read in the common case (an attribute in no namespace),
    /// and a walk of the attribute list only in the case of an attribute that a package
    /// namespace qualifies.
    pub fn has_attribute(&self, name: &str) -> bool {
        // The attributes of the document's elements order by namespace first (the attribute in no
        // namespace sorts before the ones a namespace qualifies), so an unprefixed match - if
        // there is one - is the first attribute of this local name. Look it up directly, and
        // walk the attribute list only when no such attribute exists.
        if let Ok(unqualified) = QualifiedName::without_namespace(name) {
            if self
                .0
                .attribute_without_namespace(unqualified.local_name())
                .is_some()
            {
                return true;
            }
        }
        self.attributes()
            .keys()
            .any(|it| it.local_name_str() == name)
    }

    /// Returns the value of the attribute with the given local name, ignoring the namespace
    /// of the attribute.
    ///
    /// The lookup is a single attribute read in the common case (an attribute in no namespace),
    /// and a walk of the attribute list only in the case of an attribute that a package
    /// namespace qualifies.
    pub fn get_attribute(&self, name: &str) -> Option<String> {
        // See [XmlElement::has_attribute]: an unprefixed match is the first attribute of this
        // local name, so the direct lookup answers the common case, and the walk below covers
        // the namespaced ones.
        if let Ok(unqualified) = QualifiedName::without_namespace(name) {
            if let Some(value) = self.0.attribute_without_namespace(unqualified.local_name()) {
                return Some(value.as_str().to_string());
            }
        }
        self.attributes()
            .iter()
            .find(|(key, _value)| key.local_name_str() == name)
            .map(|(_key, value)| value.as_str().to_string())
    }

    /// The concatenated text content of this element and all its descendants.
    pub fn text_content(&self) -> String {
        let mut result = String::new();
        for node in self.0.descendants() {
            if let Some(text) = node.text() {
                result.push_str(text.as_str());
            }
        }
        result
    }

    /// The text content of this element with the surrounding whitespace removed.
    ///
    /// MathML payloads are routinely written on their own lines (`<ci>\n  x\n</ci>`), and the
    /// XML data model keeps that whitespace, so it has to be ignored where the text is
    /// *interpreted* as an SBML value (typically an identifier inside a `ci` or `bvar` element).
    /// The document keeps the original text: use [XmlElement::text_content] to read the payload
    /// verbatim.
    ///
    /// This is the XML Schema `collapse` facet as far as the SBML attribute types need it: only
    /// the whitespace *surrounding* the value is removed, because every SBML attribute type is a
    /// single token. A value whose meaning depends on whitespace *inside* it (a sequence of
    /// tokens such as the MathML `cn` payload) is not collapsed here.
    pub(crate) fn interpreted_text(&self) -> String {
        self.text_content().trim().to_string()
    }

    /// Replace the content of this element with a single text node containing `text`.
    ///
    /// # Panics
    ///
    /// Panics if `text` contains characters that cannot appear in an XML document.
    #[track_caller]
    pub fn set_text_content(&self, text: &str) {
        for child in self.0.children() {
            child.detach();
        }
        if !text.is_empty() {
            let text = self
                .0
                .document()
                .create_text(text)
                .expect("The provided text content is not valid XML.");
            self.0.append_child(text);
        }
    }

    /// The parent element of this element, if it has one.
    pub fn parent(&self) -> Option<XmlElement> {
        self.0
            .parent()
            .and_then(|it| it.as_element())
            .map(XmlElement)
    }

    /// The nearest element at or above this one that has the given local name in an accepted
    /// namespace.
    ///
    /// The namespace is tested by the caller's predicate rather than compared with one URL, because
    /// the same element name belongs to a different namespace in every level and in every published
    /// version of a package: a search for a `<transition>` has to accept whichever Qual namespace the
    /// document binds, and a search for a `<model>` has to accept the core namespace of whichever
    /// level the document declares.
    ///
    /// This is the element-level half of the validation layer's typed parent search
    /// (`SbmlUtils::search_in_parents_matching`), which wraps the result in the class it is called
    /// on; a caller that has no type to build from uses this one.
    pub(crate) fn ancestor_matching(
        &self,
        local_name: &str,
        accept_namespace: impl Fn(&str) -> bool,
    ) -> Option<XmlElement> {
        let mut current = Some(self.clone());
        while let Some(element) = current {
            if element.tag_name() == local_name
                && accept_namespace(element.namespace_url().as_str())
            {
                return Some(element);
            }
            current = element.parent();
        }
        None
    }

    /// The root element of the containing document, even if this element itself is detached.
    pub fn document_root(&self) -> Option<XmlElement> {
        self.0.document().root().map(XmlElement)
    }

    /// The immediate child elements of this element.
    pub fn child_elements(&self) -> Vec<XmlElement> {
        self.0
            .child_elements()
            .into_iter()
            .map(XmlElement)
            .collect()
    }

    /// A version of [`XmlElement::child_elements`] with an additional filter.
    pub fn child_elements_filtered<P: FnMut(&XmlElement) -> bool>(
        &self,
        mut predicate: P,
    ) -> Vec<XmlElement> {
        self.child_elements()
            .into_iter()
            .filter(|it| predicate(it))
            .collect()
    }

    /// The `index`-th child element of this element, ignoring text and comments.
    pub fn get_child_at(&self, index: usize) -> Option<XmlElement> {
        self.0
            .child_elements()
            .into_iter()
            .nth(index)
            .map(XmlElement)
    }

    /// All descendant elements of this element, in document order.
    pub fn recursive_child_elements(&self) -> Vec<XmlElement> {
        self.0
            .descendants()
            .into_iter()
            .filter_map(|it| it.as_element())
            .map(XmlElement)
            .collect()
    }

    /// A version of [`XmlElement::recursive_child_elements`] with an additional filter.
    pub fn recursive_child_elements_filtered<P: FnMut(&XmlElement) -> bool>(
        &self,
        mut predicate: P,
    ) -> Vec<XmlElement> {
        self.recursive_child_elements()
            .into_iter()
            .filter(|it| predicate(it))
            .collect()
    }

    /// Make sure that `namespace` is in scope for this element, declaring it on the element
    /// itself if it is not already visible.
    ///
    /// This is the "idiomatic namespace introduction" used when a new element or attribute
    /// is created in a namespace (for example an SBML package) that the surrounding document
    /// does not declare yet. Existing declarations are never rewritten or removed.
    pub fn ensure_namespace(&self, namespace: &Namespace) {
        if !self.is_namespace_in_scope(namespace) {
            self.0.declare_namespace(namespace.clone());
        }
    }

    /// Returns `true` if the effective in-scope binding for the prefix of `namespace` binds
    /// that prefix to the URI of `namespace`.
    fn is_namespace_in_scope(&self, namespace: &Namespace) -> bool {
        let wanted_prefix = namespace.prefix().cloned();
        match self
            .0
            .namespaces_in_scope()
            .into_iter()
            .find(|(prefix, _binding)| *prefix == wanted_prefix)
        {
            Some((_prefix, Some(binding))) => binding.has_same_uri(namespace),
            _ => false,
        }
    }
}

/// Every [XmlElement] trivially implements [XmlWrapper] as well.
impl XmlWrapper for XmlElement {
    fn xml_element(&self) -> &XmlElement {
        self
    }
}
