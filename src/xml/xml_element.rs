use crate::cancellation::CancellationCheck;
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
    ///
    /// The empty answer is the URL of the empty namespace, [`URL_EMPTY`](crate::URL_EMPTY),
    /// rather than a sentinel for "no answer": this crate models a name in no namespace as a
    /// name of the empty namespace ([`NS_EMPTY`](crate::NS_EMPTY)), whose URL is empty, so the
    /// return value compares directly with a namespace URL constant and cannot collide with
    /// the URL of a real namespace. A caller that needs "has a namespace at all" as its own
    /// question compares with [`URL_EMPTY`](crate::URL_EMPTY).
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
    pub fn has_attribute(&self, name: &str) -> bool {
        !self.0.attributes_with_local_name(name).is_empty()
    }

    /// Returns the value of the attribute with the given local name, ignoring the namespace
    /// of the attribute.
    ///
    /// When the element carries several attributes of that local name, the one in no namespace
    /// wins, and among namespaced ones the first by namespace URI (the order of
    /// [`XmlElement::attributes`]).
    pub fn get_attribute(&self, name: &str) -> Option<String> {
        self.0
            .attributes_with_local_name(name)
            .into_iter()
            .next()
            .map(|(_name, value)| value.as_str().to_string())
    }

    /// The names of every attribute of this element with the given local name, in the order of
    /// [`XmlElement::attributes`] (the attribute in no namespace first).
    pub(crate) fn attribute_names_with_local_name(&self, name: &str) -> Vec<QualifiedName> {
        self.0
            .attributes_with_local_name(name)
            .into_iter()
            .map(|(name, _value)| name)
            .collect()
    }

    /// The concatenated character data (text and CDATA) of this element and all its descendants.
    pub fn text_content(&self) -> String {
        self.0.text_content()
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
        self.0
            .set_text_content(text)
            .expect("The provided text content is not valid XML.");
    }

    /// The parent element of this element, if it has one.
    pub fn parent(&self) -> Option<XmlElement> {
        self.0.parent_element().map(XmlElement)
    }

    /// Whether this element is `local_name` in the namespace `namespace_url` (the prefix it is
    /// written with does not matter).
    pub(crate) fn has_name(&self, local_name: &str, namespace_url: &str) -> bool {
        if self.0.has_name(local_name, Some(namespace_url)) {
            return true;
        }
        // A package URL and its alias (the Level 3 Version 2 spelling libSBML writes) name the same
        // version of the package, in either direction: both sides are canonicalised, as
        // `find_child_with_name` does, because a caller may pass the namespace of another element
        // of the document, and a document may bind the alias on one element and the published URL
        // on another.
        use crate::constants::namespaces::canonical_package_url;
        self.0.local_name().as_str() == local_name
            && self.0.namespace().is_some_and(|namespace| {
                canonical_package_url(namespace.uri()) == canonical_package_url(namespace_url)
            })
    }

    /// The first child element named `local_name` in one of the SBML core namespaces.
    ///
    /// A child that spells its tag the same way in another namespace is not an SBML core element:
    /// it is the type check's report (core rule 10102), and a lookup that matched it would read
    /// the wrong element. This is how the validation passes find the document's `<model>`.
    pub(crate) fn core_child(&self, local_name: &str) -> Option<XmlElement> {
        self.0
            .child_elements()
            .into_iter()
            .find(|it| {
                it.local_name().as_str() == local_name
                    && it.namespace().is_some_and(|namespace| {
                        crate::constants::namespaces::is_core_namespace(namespace.uri())
                    })
            })
            .map(XmlElement)
    }

    /// Whether this element is one of the two **free-form payload** subobjects of SBML: the
    /// `annotation` and the `notes` element of the core namespace.
    ///
    /// The content of those two is not described by the SBML schema at all - an `Annotation` holds
    /// XML of any vocabulary, a `Notes` holds XHTML - so nothing inside them is an object of the
    /// model: an element that *spells* itself like a `parameter`, a `comp:submodel` or a `model` is
    /// payload, not a model object. A pass that treats child elements as model objects therefore
    /// still validates the payload element itself - its attributes, and the namespaces its content
    /// declares, are what rules `10401`, `10402` and the package attribute tables speak about - and
    /// does not descend into it; [`XmlElement::recursive_child_elements_outside_payload`] is the
    /// flat-descendant form of the same contract.
    ///
    /// Three parts of the test are deliberate:
    ///
    ///  * the test is on the **expanded** name, so the MathML `annotation` and `annotation-xml` of
    ///    a formula ([`crate::constants::namespaces::URL_MATHML`]) are *not* free-form payload:
    ///    they are part of the formula, the rules `10202` and `10203` police their content, and a
    ///    MathML `annotation` inside an SBML `annotation` stays content of the outer one;
    ///  * the namespace test accepts **every** published core namespace
    ///    ([`crate::constants::namespaces::is_core_namespace`]) and not just
    ///    [`URL_SBML_CORE`](crate::URL_SBML_CORE), because a Level 2 document and a Level 3
    ///    Version 1 document spell the same element in their own core namespace;
    ///  * an element in *no* namespace counts as payload as well: a document that declares no core
    ///    namespace is reported by rule `20101`, and its `annotation`/`notes` is still the payload
    ///    of that document. Only elements of some *other* namespace that happen to be called
    ///    `annotation` or `notes` are left alone.
    pub(crate) fn is_free_form_payload(&self) -> bool {
        let name = self.0.local_name();
        if name.as_str() != "annotation" && name.as_str() != "notes" {
            return false;
        }
        self.0.namespace().is_none_or(|namespace| {
            crate::constants::namespaces::is_core_namespace(namespace.uri())
        })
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
        self.0.child_element_at(index).map(XmlElement)
    }

    /// The number of child elements of this element, ignoring text and comments.
    pub(crate) fn child_element_count(&self) -> usize {
        self.0.child_element_count()
    }

    /// All descendant elements of this element, in document order.
    pub fn recursive_child_elements(&self) -> Vec<XmlElement> {
        self.0
            .descendant_elements()
            .into_iter()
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

    /// Every descendant element of this element in document order, leaving out the free-form
    /// payload subobjects and everything inside them.
    ///
    /// This is [`XmlElement::recursive_child_elements`] for a caller that treats the elements it
    /// receives as objects of the SBML model: the content of an `annotation` or a `notes` is XML of
    /// some other vocabulary ([`XmlElement::is_free_form_payload`]), so a `parameter` or a
    /// `unitDefinition` written there is not an object of the model and must neither be collected
    /// nor counted. Filtering the result of [`XmlElement::recursive_child_elements`] instead would
    /// remove the payload element and keep its content, which is exactly what has to go.
    ///
    /// The order is the document order of the retained elements, so a caller that lets a later
    /// element win over an earlier one keeps the reading it had.
    pub(crate) fn recursive_child_elements_outside_payload(&self) -> Vec<XmlElement> {
        let mut result = Vec::new();
        // A work stack rather than a filtered flat list: the children of a payload element are
        // never pushed, so the excluded part of the subtree costs nothing. Children are pushed in
        // reverse so that the stack pops them in document order.
        let mut pending: Vec<XmlElement> = self.child_elements().into_iter().rev().collect();
        while let Some(element) = pending.pop() {
            if element.is_free_form_payload() {
                continue;
            }
            pending.extend(element.child_elements().into_iter().rev());
            result.push(element);
        }
        result
    }

    /// The number of elements on the longest path from this element down to a leaf, this element
    /// included.
    ///
    /// The traversal is iterative (an explicit work stack, not recursion), so measuring a deeply
    /// nested document cannot overflow the stack. That is what makes the answer usable as a guard:
    /// the validation passes of this crate walk a document recursively, one stack frame per nesting
    /// level, so they ask this question first (see
    /// [`Sbml::validate`](crate::Sbml::validate)'s limit) instead of aborting the process on a
    /// document that nests deeper than the stack allows.
    ///
    /// The walk is a phase of the call that makes it, so it accounts for every element it visits
    /// through `check` and can be stopped like any other phase.
    ///
    /// # Errors
    ///
    /// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of
    /// the current thread has fired.
    pub(crate) fn nesting_depth(&self, check: &mut CancellationCheck) -> crate::SbmlResult<usize> {
        let mut pending: Vec<(XmlElement, usize)> = vec![(self.clone(), 1)];
        let mut deepest = 0;
        while let Some((element, depth)) = pending.pop() {
            check.tick()?;
            deepest = deepest.max(depth);
            // Children are pushed as they are: the answer is the deepest path, and a depth-first
            // order does not matter for a maximum.
            for child in element.child_elements() {
                pending.push((child, depth + 1));
            }
        }
        Ok(deepest)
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
        self.0
            .lookup_namespace(namespace.prefix())
            .is_some_and(|binding| binding.has_same_uri(namespace))
    }
}

/// Every [XmlElement] trivially implements [XmlWrapper] as well.
impl XmlWrapper for XmlElement {
    fn xml_element(&self) -> &XmlElement {
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::xml::XmlElement;
    use crate::Sbml;

    /// The elements of `document` whose local name is `local_name`, in document order.
    fn elements_named(document: &str, local_name: &str) -> Vec<XmlElement> {
        let sbml = Sbml::read_str(document).expect("the document is well-formed XML");
        sbml.root()
            .recursive_child_elements()
            .into_iter()
            .filter(|it| it.tag_name() == local_name)
            .collect()
    }

    /// Whether the single element called `local_name` of `document` is free-form payload.
    fn is_payload(document: &str, local_name: &str) -> bool {
        let elements = elements_named(document, local_name);
        assert_eq!(elements.len(), 1, "the document holds one <{local_name}>");
        elements[0].is_free_form_payload()
    }

    /// The payload test is on the *expanded* name, so every published core namespace of the
    /// `annotation` and the `notes` counts, in whichever way the document spells it, and no other
    /// namespace does.
    #[test]
    fn the_payload_of_an_annotation_or_a_notes_is_free_form() {
        // The three published core namespaces this crate writes and reads.
        for namespace in [
            crate::constants::namespaces::URL_SBML_CORE,
            "http://www.sbml.org/sbml/level3/version1/core",
            "http://www.sbml.org/sbml/level2/version5",
        ] {
            for element in ["annotation", "notes"] {
                let document = format!(
                    r#"<sbml xmlns="{namespace}" level="3" version="2">
                         <model id="m"><{element}/></model>
                       </sbml>"#
                );
                assert!(
                    is_payload(&document, element),
                    "a <{element}> in {namespace} is free-form payload"
                );
            }
        }

        // A document that binds its core namespace under a prefix (the Level 2 spelling).
        assert!(is_payload(
            r#"<sbml:sbml xmlns:sbml="http://www.sbml.org/sbml/level2/version5" level="2" version="5">
                 <sbml:model id="m"><sbml:annotation/></sbml:model>
               </sbml:sbml>"#,
            "annotation"
        ));

        // A document that declares no namespace at all: the element is still the payload of *that*
        // document, which rule `20101` reports separately.
        assert!(is_payload(
            r#"<sbml level="3" version="2"><model id="m"><annotation/></model></sbml>"#,
            "annotation"
        ));

        // The MathML `annotation`/`annotation-xml` of a formula is formula content: the rules
        // `10202` and `10203` police it, so it must not be skipped.
        let math = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
                        <model id="m"><listOfParameters><parameter id="p" constant="true">
                          <annotation xmlns="http://www.w3.org/1998/Math/MathML"/>
                        </parameter></listOfParameters></model>
                      </sbml>"#;
        assert!(!is_payload(math, "annotation"));
        let annotation_xml = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
                                 <model id="m"><listOfParameters><parameter id="p" constant="true">
                                   <annotation-xml xmlns="http://www.w3.org/1998/Math/MathML"/>
                                 </parameter></listOfParameters></model>
                               </sbml>"#;
        assert!(!is_payload(annotation_xml, "annotation-xml"));

        // An element that is spelled like the payload but belongs to another namespace: a package
        // of the standard, a foreign vocabulary, and the empty namespace *reset* by a payload.
        for foreign in [
            r#"<multi:annotation xmlns:multi="http://www.sbml.org/sbml/level3/version1/multi/version1"/>"#,
            r#"<foo:annotation xmlns:foo="https://example.org/foo"/>"#,
        ] {
            let document = format!(
                r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
                     <model id="m">{foreign}</model>
                   </sbml>"#
            );
            assert!(
                !is_payload(&document, "annotation"),
                "{foreign} is not the core annotation"
            );
        }

        // And the `notes` half: `annotation-xml` is not `annotation`, `notes` is not `note`.
        assert!(!is_payload(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
                 <model id="m"><note/></model>
               </sbml>"#,
            "note"
        ));
    }

    /// The flat-descendant form drops the payload element *and* everything inside it, and keeps
    /// the document order of what remains.
    #[test]
    fn the_descendants_outside_the_payload_are_the_model_objects() {
        let sbml = Sbml::read_str(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
                 <model id="m">
                   <annotation><parameter id="ghost" constant="true"/></annotation>
                   <notes><parameter id="also_ghost" constant="false"/></notes>
                   <listOfParameters>
                     <parameter id="arr" constant="false"/>
                     <parameter id="real" constant="true"/>
                   </listOfParameters>
                 </model>
               </sbml>"#,
        )
        .expect("the document is well-formed XML");
        let model = sbml.root().core_child("model").expect("the model resolves");

        let identifiers: Vec<String> = model
            .recursive_child_elements_outside_payload()
            .into_iter()
            .filter(|it| it.tag_name() == "parameter")
            .filter_map(|it| it.get_attribute("id"))
            .collect();
        assert_eq!(
            identifiers,
            vec!["arr".to_string(), "real".to_string()],
            "the two payload parameters are dropped, and the model's own keep the document order"
        );
        assert!(
            !model
                .recursive_child_elements_outside_payload()
                .iter()
                .any(|it| it.tag_name() == "annotation" || it.tag_name() == "notes"),
            "the payload elements themselves are dropped as well"
        );
        // The unfiltered walk still holds everything, which is what the lints and the namespace
        // declarations need: the two payload elements, their two parameters, and the model's three
        // objects.
        assert_eq!(model.recursive_child_elements().len(), 7);
    }

    /// `has_name` matches a package URL and its Level 3 Version 2 alias in both directions: an
    /// element in either spelling has the name a query in either spelling asks for.
    #[test]
    fn has_name_matches_a_package_url_and_its_alias_both_ways() {
        let published = crate::constants::namespaces::URL_PACKAGE_LAYOUT;
        let alias = "http://www.sbml.org/sbml/level3/version2/layout/version1";
        for written in [published, alias] {
            let document = format!(
                r#"<sbml xmlns="{core}" level="3" version="2" xmlns:layout="{written}"
                         layout:required="false"><model><layout:listOfLayouts/></model></sbml>"#,
                core = crate::constants::namespaces::URL_SBML_CORE,
            );
            let list = elements_named(&document, "listOfLayouts").remove(0);
            for asked in [published, alias] {
                assert!(
                    list.has_name("listOfLayouts", asked),
                    "{written} as {asked}"
                );
            }
            assert!(!list.has_name(
                "listOfLayouts",
                crate::constants::namespaces::URL_PACKAGE_QUAL
            ));
            assert!(!list.has_name("layout", published));
        }
    }
}
