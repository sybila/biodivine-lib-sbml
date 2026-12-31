//! The generic, untyped element wrapper: the escape hatch to the raw document.
//!
//! `biodivine-lib-xml-dom` has no WASM layer of its own, so this crate provides the minimal one
//! the workbench needs (workbench spec, section 5.4): the identity of an element (its node id, its
//! name, its namespace), its attributes (including the *unparsed* values, which is what the UI
//! shows and repairs for broken documents), its position in the tree, its serialisation, and the
//! structural [`path`](XmlElement::path) that addresses it from the root.
//!
//! [`typed`](XmlElement::typed) dispatches an element to its typed class through the generated
//! dispatch table (`src/generated/dispatch.rs`, workbench spec section 5.2); an element no typed
//! class matches stays with this generic wrapper (`typed()` answers `undefined`).

use biodivine_lib_xml_dom::{Namespace, QualifiedName};
use wasm_bindgen::prelude::*;

use crate::error::ValueFailure;

/// Refuses to attach `child` under `target`, or under a descendant of `target`, where the
/// library's attaching members would panic.
///
/// The library's editing members (`Math::set_expression`, `Math::push`, the package `push_*`
/// members) attach through the DOM's panicking operations, which refuse a node of another
/// document, the document root, and a node that is `target` itself or one of its ancestors (a
/// cycle). A JavaScript caller reaches every one of those cases (a handle kept across a re-parse
/// belongs to the old document), so the generated members ask this function first and fail with a
/// [`ValueFailure`] naming `class` instead of trapping.
pub(crate) fn check_attachable(
    target: &biodivine_lib_sbml::xml::XmlElement,
    child: &biodivine_lib_sbml::xml::XmlElement,
    class: &str,
) -> Result<(), ValueFailure> {
    let target = target.element();
    let child = child.element();
    let refusal = if !child.node().belongs_to(&target.document()) {
        Some("the value belongs to another document")
    } else if target
        .document()
        .root()
        .is_some_and(|root| root.node().ptr_eq(&child.node()))
    {
        Some("the value is the document root")
    } else if child.node().ptr_eq(&target.node()) || child.node().is_ancestor_of(&target.node()) {
        Some("the value is this object or one of its ancestors")
    } else {
        None
    };
    match refusal {
        Some(message) => Err(ValueFailure::refused(class, message)),
        None => Ok(()),
    }
}

/// One element of the document, as a handle that keeps the document alive.
///
/// The wrapper owns the library's `XmlElement` handle, which is cheap to clone and keeps the
/// underlying document alive, so an element outlives the call that produced it. `free()` empties
/// the handle; every method of a freed element fails with the `SbmlFreedError` instead of
/// trapping.
#[wasm_bindgen]
#[derive(Clone)]
pub struct XmlElement {
    inner: Option<biodivine_lib_sbml::xml::XmlElement>,
}

impl XmlElement {
    /// Wraps a library element handle.
    pub fn from_rust(inner: biodivine_lib_sbml::xml::XmlElement) -> Self {
        Self { inner: Some(inner) }
    }

    /// The library handle, or the failure of a freed object.
    fn this(&self) -> Result<&biodivine_lib_sbml::xml::XmlElement, ValueFailure> {
        match &self.inner {
            Some(inner) => Ok(inner),
            None => Err(ValueFailure::freed("XmlElement")),
        }
    }

    /// The library handle, or the failure of a freed object.
    pub fn rust(&self) -> Result<biodivine_lib_sbml::xml::XmlElement, ValueFailure> {
        Ok(self.this()?.clone())
    }

    /// Builds the qualified name of an attribute from its local name and optional namespace URI.
    fn attribute_name(name: &str, namespace: Option<&str>) -> Result<QualifiedName, ValueFailure> {
        match namespace {
            None => QualifiedName::without_namespace(name)
                .map_err(|message| ValueFailure::new("", None, message.to_string())),
            Some(uri) => {
                let namespace = Namespace::without_prefix(uri)
                    .map_err(|message| ValueFailure::new("", None, message.to_string()))?;
                QualifiedName::with_namespace(name, &namespace)
                    .map_err(|message| ValueFailure::new("", None, message.to_string()))
            }
        }
    }
}

impl XmlElement {
    /// Empties the handle, for a Rust caller: every later method fails with the
    /// `SbmlFreedError` instead of trapping. It is not exported: JavaScript's `free()` is the
    /// one `wasm-bindgen` generates, which releases the object.
    pub fn free(&mut self) {
        self.inner = None;
    }
}

#[wasm_bindgen]
impl XmlElement {
    /// The identity of the underlying node: the fast handle the workbench resolves elements by
    /// while its document is live (workbench spec, section 4.4).
    #[wasm_bindgen(js_name = nodeId)]
    pub fn node_id(&self) -> Result<String, ValueFailure> {
        Ok(self.this()?.element().node().id().to_string())
    }

    /// The local name of the element (without any namespace prefix).
    #[wasm_bindgen(js_name = localName)]
    pub fn local_name(&self) -> Result<String, ValueFailure> {
        Ok(self.this()?.tag_name())
    }

    /// The namespace prefix bound to the element's namespace, when one is attached.
    #[wasm_bindgen]
    pub fn prefix(&self) -> Result<Option<String>, ValueFailure> {
        Ok(self
            .this()?
            .element()
            .qualified_name()
            .namespace()
            .and_then(|namespace| namespace.prefix_str().map(|prefix| prefix.to_string())))
    }

    /// The URL of the element's namespace (the empty string for an element in no namespace).
    #[wasm_bindgen(js_name = namespaceUri)]
    pub fn namespace_uri(&self) -> Result<String, ValueFailure> {
        Ok(self.this()?.namespace_url())
    }

    /// Every attribute of the element, as `{ name, namespaceUri, value }` entries.
    ///
    /// `value` is the **unparsed** text: a malformed value is shown here exactly as the document
    /// spells it, which is what lets the UI repair it (workbench spec, section 5.1, rule 3).
    #[wasm_bindgen]
    pub fn attributes(&self) -> Result<js_sys::Array, ValueFailure> {
        let array = js_sys::Array::new();
        for (name, value) in self.this()?.element().attributes() {
            let entry = js_sys::Object::new();
            set(&entry, "name", &JsValue::from_str(name.local_name_str()));
            set(
                &entry,
                "namespaceUri",
                &JsValue::from_str(name.namespace().map(|ns| ns.uri()).unwrap_or("")),
            );
            set(&entry, "value", &JsValue::from_str(value.as_str()));
            array.push(&entry.into());
        }
        Ok(array)
    }

    /// The unparsed value of one attribute, or `null` when it is not set.
    ///
    /// `namespace` is the attribute's namespace URI; core attributes are in no namespace, so they
    /// are read with `attribute(name)` alone.
    #[wasm_bindgen]
    pub fn attribute(
        &self,
        name: &str,
        namespace: Option<String>,
    ) -> Result<Option<String>, ValueFailure> {
        let name = Self::attribute_name(name, namespace.as_deref())?;
        Ok(self
            .this()?
            .element()
            .attribute(&name)
            .map(|value| value.as_str().to_string()))
    }

    /// The unparsed value of the attribute with the given *local* name, in any namespace, or
    /// `null` when the element carries no attribute of that local name.
    ///
    /// The namespace-free counterpart of [`attribute`](Self::attribute): it reads by local name
    /// alone (the Rust `XmlElement::get_attribute`), so a package attribute is reached without
    /// knowing its namespace URI — `qual:id`, `rdf:about`, `sbml:units`. When the element
    /// carries several attributes of the local name, the one in no namespace wins, and among
    /// namespaced ones the first by namespace URI, as the Rust reading defines it.
    #[wasm_bindgen(js_name = attributeByLocalName)]
    pub fn attribute_by_local_name(&self, name: &str) -> Result<Option<String>, ValueFailure> {
        Ok(self.this()?.get_attribute(name))
    }

    /// Sets one attribute to `value`, declaring `namespace` (a namespace URI) when it is given.
    #[wasm_bindgen(js_name = setAttribute)]
    pub fn set_attribute(
        &self,
        name: &str,
        value: &str,
        namespace: Option<String>,
    ) -> Result<(), ValueFailure> {
        let name = Self::attribute_name(name, namespace.as_deref())?;
        let attribute = name.local_name_str().to_string();
        self.this()?
            .element()
            .set_attribute_checked(name, value)
            .map_err(|message| ValueFailure::new(attribute, None, message.to_string()))
    }

    /// Removes one attribute, and returns its unparsed value when it was set.
    #[wasm_bindgen(js_name = removeAttribute)]
    pub fn remove_attribute(
        &self,
        name: &str,
        namespace: Option<String>,
    ) -> Result<Option<String>, ValueFailure> {
        let name = Self::attribute_name(name, namespace.as_deref())?;
        Ok(self
            .this()?
            .element()
            .remove_attribute(&name)
            .map(|value| value.as_str().to_string()))
    }

    /// The parent element, or `null` for the root.
    #[wasm_bindgen]
    pub fn parent(&self) -> Result<Option<XmlElement>, ValueFailure> {
        Ok(self
            .this()?
            .element()
            .node()
            .parent_element()
            .map(|element| {
                XmlElement::from_rust(biodivine_lib_sbml::xml::XmlElement::new(element))
            }))
    }

    /// The element children, in document order.
    #[wasm_bindgen(js_name = childElements)]
    pub fn child_elements(&self) -> Result<Vec<XmlElement>, ValueFailure> {
        Ok(self
            .this()?
            .element()
            .node()
            .child_elements()
            .into_iter()
            .map(|element| XmlElement::from_rust(biodivine_lib_sbml::xml::XmlElement::new(element)))
            .collect())
    }

    /// The index of this element among its parent's **element** children, or `null` for the root.
    ///
    /// The structural path uses this index; note that the DOM node index (which counts text and
    /// comment nodes too) would shift with every re-serialization, while the element index is the
    /// one that addresses the object model.
    #[wasm_bindgen(js_name = indexInParent)]
    pub fn index_in_parent(&self) -> Result<Option<u32>, ValueFailure> {
        let element = self.this()?;
        let Some(parent) = element.element().node().parent_element() else {
            return Ok(None);
        };
        let parent = biodivine_lib_sbml::xml::XmlElement::new(parent);
        let index = parent
            .child_elements()
            .iter()
            .position(|sibling| sibling == element);
        Ok(index.map(|index| index as u32))
    }

    /// The structural path of this element from the document root, for example
    /// `sbml/model[1]/listOfSpecies[3]/species[12]`.
    ///
    /// Every segment is a local name, and every segment below the root carries the element's
    /// index among *all* child elements of its parent, not only those of the same name (so
    /// `model[1]` is a model preceded by `<notes>`, workbench spec, section 4.4). The path survives undo and redo, which re-parse the document
    /// and change node ids, so the workbench falls back to it when the live node id no longer
    /// resolves.
    #[wasm_bindgen]
    pub fn path(&self) -> Result<String, ValueFailure> {
        let mut segments: Vec<String> = Vec::new();
        let mut current = Some(self.rust()?);
        while let Some(element) = current {
            let parent = element.element().node().parent_element();
            let segment = match &parent {
                Some(parent) => {
                    let parent = biodivine_lib_sbml::xml::XmlElement::new(parent.clone());
                    let index = parent
                        .child_elements()
                        .iter()
                        .position(|sibling| sibling == &element)
                        .map(|index| index.to_string());
                    match index {
                        Some(index) => format!("{}[{index}]", element.tag_name()),
                        None => element.tag_name(),
                    }
                }
                None => element.tag_name(),
            };
            segments.push(segment);
            current = parent.map(biodivine_lib_sbml::xml::XmlElement::new);
        }
        segments.reverse();
        Ok(segments.join("/"))
    }

    /// Serialises the subtree rooted at this element.
    #[wasm_bindgen(js_name = toXmlString)]
    pub fn to_xml_string(&self) -> Result<String, ValueFailure> {
        Ok(self.this()?.element().to_string())
    }

    /// The text content of the element (its descendants' text concatenated).
    #[wasm_bindgen(js_name = textContent)]
    pub fn text_content(&self) -> Result<String, ValueFailure> {
        Ok(self.this()?.element().node().text_content())
    }

    /// The typed class of this element (`Species`, `Reaction`, ...), or `undefined` when the
    /// element is not a typed object: a render-package element, a `<listOf*>` container, a
    /// fabricated tag — those stay with this generic wrapper.
    ///
    /// The dispatch table is generated (`src/generated/dispatch.rs`, workbench spec section 5.2):
    /// the library's own identity check (`SbmlObject::matches_element`) applied most-specific
    /// first, so a `<layout:curveSegment xsi:type="CubicBezier">` answers the `CubicBezier`
    /// class and a `<rateRule>` the `RateRule` class, never their supertypes.
    #[wasm_bindgen]
    pub fn typed(&self) -> Result<JsValue, ValueFailure> {
        Ok(crate::generated::dispatch::dispatch(&self.rust()?).unwrap_or(JsValue::UNDEFINED))
    }
}

/// Sets one property on a fresh JavaScript object (the calls cannot fail).
fn set(object: &js_sys::Object, key: &str, value: &JsValue) {
    js_sys::Reflect::set(&object.into(), &key.into(), value).ok();
}
