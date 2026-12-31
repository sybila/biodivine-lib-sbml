//! The references bridge: [`SbmlDocument::references_to`], [`SbmlDocument::references_to_metaid`],
//! [`SbmlDocument::rename_sid`] and [`SbmlDocument::rename_metaid`] (task A4, workbench spec
//! section 6.2), and the identifier checks of the library's `references::identifiers` module:
//! the syntax predicates [`is_sid`], [`is_unit_sid`], [`is_xml_id`], [`is_sbo_term`] and
//! [`is_known_sbo_term`] (module-level functions over plain strings), and the
//! [`SbmlDocument::is_sid_free`] / [`SbmlDocument::suggest_free_sid`] family (with `*In`
//! scoped variants) for whether an identifier is already taken in a model and what free
//! name to propose instead.
//!
//! The four methods are the workbench's window on the library's `references` module: the scan
//! ([`references_to`] and
//! [`references_to_metaid`]) answers "who
//! refers to this identifier", and the rename
//! ([`rename_sid`] and
//! [`rename_metaid`]) changes a declaration and
//! every reference to it in one call. The bridge adds no behaviour of its own: it calls the
//! library directly and converts the sites to plain JavaScript objects (the layer ships no wasm
//! objects to the UI, workbench spec section 4.4 — an exported class does not implement `JsCast`
//! anyway, so a class instance could not ride inside a plain object).
//!
//! # The site shape
//!
//! Both families of methods answer a plain array of site objects. A **reference site**
//! (`referencesTo`, `referencesToMetaid`) is:
//!
//! ```jsonc
//! {
//!   "kind": "attribute",       // or "mathIdentifier": the text of a MathML <ci> element
//!   "class": "speciesReference", // the local tag name of the carrying element
//!   "classNamespace": "…",     // the namespace URL of the carrying element
//!   "attribute": "species",    // the attribute's local name, or null for a <ci> text site
//!   "attributeNamespace": null, // the attribute's namespace URL, or null
//!   "refKind": "SId",          // "SId" | "UnitSId" | "MetaId"; null for a <ci> text site
//!   "path": "sbml/model[0]/listOfReactions[2]/reaction[0]/listOfReactants[0]/speciesReference[0]",
//!   "nodeId": "…",             // the live node id (the handle's fast half, spec section 4.4)
//!   "value": "species_7"       // the value as the document writes it
//! }
//! ```
//!
//! A **rename site** (`renameSid`, `renameMetaid`) carries what the rename did instead:
//!
//! ```jsonc
//! {
//!   "kind": "declaration",     // or "attribute" | "mathIdentifier"
//!   "class": "parameter", "classNamespace": "…",
//!   "attribute": "id",         // the attribute's local name, or null for a <ci> text site
//!   "attributeNamespace": null, // the attribute's namespace URL, or null
//!   "path": "…", "nodeId": "…",
//!   "old": "p80", "new": "zzP80",
//!   "rewritten": true          // false: the comp chain reference the v1 rename lists but does
//!                              // not write (its value resolves in a submodel's namespace)
//! }
//! ```
//!
//! The rename sites carry no `refKind`: the library's `RenameSite` reports the attribute's
//! local name and namespace, but not the identifier space of the reference. The reference sites
//! carry no `old`/`new`/`rewritten`, and the rename sites no `value`.
//!
//! # The failure shape
//!
//! A refused rename fails with the layer's structured error
//! ([`ValueFailure`]): the boundary throws an `Error` whose `name` is
//! `SbmlValueError` and whose `rename` field is `{ kind, value, message }`, with `kind` one of
//! `invalidNewId`, `alreadyTaken` or `unknown` (the markers of
//! [`RenameFailure`](crate::error::RenameFailure)). The dialog reads the marker alone; it never
//! parses the message. A refusal writes nothing: the library checks before it writes, so the
//! document is byte-identical after a refused rename.
//!
//! A document without a `<model>` element has no references: the scan answers an empty array,
//! and a rename refuses (there is nothing to rename).
//!
//! # The scope
//!
//! `referencesTo`, `renameSid`, `isSidFree` and `suggestFreeSid` work in the document's
//! `<model>`. A `<comp:modelDefinition>` is a model of its own, with an `SId` namespace of its
//! own, so its objects are reached with [`referencesToIn`](SbmlDocument::references_to_in),
//! [`renameSidIn`](SbmlDocument::rename_sid_in), [`isSidFreeIn`](SbmlDocument::is_sid_free_in)
//! and [`suggestFreeSidIn`](SbmlDocument::suggest_free_sid_in), which take the model or
//! model-definition element to work in. The `comp` chain references are listed wherever they
//! sit, and a `metaid` is document-wide, so the metaid pair needs no scope. The library's
//! `references` module page states the rest of the scope (shadowing by local parameters and
//! `lambda` bound variables). The free checks keep the `SId`, unit and `metaid` spaces apart
//! the way the rename does: a unit definition, a local parameter or a `comp` port does not
//! make an `SId` taken, and a predefined unit name is taken as a unit identifier without a
//! declaration; a syntactically invalid value is never free.
//!
//! # Cost
//!
//! Both families walk the document once per call — the same walk the library's own round trips
//! use. On the 320 KB cholesterol fixture a `referencesTo` call measures under a
//! millisecond (the scan is a tree walk plus one attribute comparison per element); a rename
//! adds the writes and the site collection. The workbench calls them from the worker on user
//! action, never per keystroke.

use biodivine_lib_sbml::comp::ModelDefinition;
use biodivine_lib_sbml::core::Model;
use biodivine_lib_sbml::references::{
    is_known_sbo_term as rust_is_known_sbo_term, is_metaid_free, is_sbo_term as rust_is_sbo_term,
    is_sid as rust_is_sid, is_sid_free, is_unit_sid as rust_is_unit_sid, is_unit_sid_free,
    is_xml_id as rust_is_xml_id, references_to, references_to_metaid, rename_metaid, rename_sid,
    suggest_free_sid, suggest_free_unit_sid, ReferenceKind, ReferenceSiteKind, RenameSiteKind,
};
use biodivine_lib_sbml::xml::{OptionalXmlChild, SbmlObject};
use wasm_bindgen::prelude::*;

use crate::document::SbmlDocument;
use crate::element::XmlElement;
use crate::error::ValueFailure;

/// The reference-site kind, as the boundary spells it.
fn reference_site_kind(kind: &ReferenceSiteKind) -> &'static str {
    match kind {
        ReferenceSiteKind::Attribute(_) => "attribute",
        ReferenceSiteKind::MathIdentifier => "mathIdentifier",
    }
}

/// The identifier space of an attribute site, as the boundary spells it.
fn reference_kind_space(kind: &ReferenceKind) -> &'static str {
    match kind {
        ReferenceKind::SId => "SId",
        ReferenceKind::UnitSId => "UnitSId",
        ReferenceKind::MetaId => "MetaId",
    }
}

/// The rename-site kind, as the boundary spells it.
fn rename_site_kind(kind: RenameSiteKind) -> &'static str {
    match kind {
        RenameSiteKind::Declaration => "declaration",
        RenameSiteKind::Attribute => "attribute",
        RenameSiteKind::MathIdentifier => "mathIdentifier",
    }
}

/// One reference site as a plain JavaScript object (the schema of the module page).
fn reference_site_object(site: &biodivine_lib_sbml::references::ReferenceSite) -> JsValue {
    let entry = js_sys::Object::new();
    set(
        &entry,
        "kind",
        &JsValue::from_str(reference_site_kind(&site.kind)),
    );
    set(
        &entry,
        "class",
        &JsValue::from_str(site.element.tag_name().as_str()),
    );
    set(
        &entry,
        "classNamespace",
        &JsValue::from_str(site.element.namespace_url().as_str()),
    );
    set(
        &entry,
        "attribute",
        &match &site.attribute {
            Some(attribute) => JsValue::from_str(attribute),
            None => JsValue::NULL,
        },
    );
    set(
        &entry,
        "attributeNamespace",
        &match &site.namespace {
            Some(namespace) => JsValue::from_str(namespace),
            None => JsValue::NULL,
        },
    );
    let ref_kind = match &site.kind {
        ReferenceSiteKind::Attribute(kind) => Some(reference_kind_space(kind)),
        ReferenceSiteKind::MathIdentifier => None,
    };
    set(
        &entry,
        "refKind",
        &match ref_kind {
            Some(kind) => JsValue::from_str(kind),
            None => JsValue::NULL,
        },
    );
    set(&entry, "path", &structural_path(&site.element));
    set(
        &entry,
        "nodeId",
        &JsValue::from_str(&node_id(&site.element)),
    );
    set(&entry, "value", &JsValue::from_str(&site.value));
    entry.into()
}

/// One rename site as a plain JavaScript object (the schema of the module page).
fn rename_site_object(site: &biodivine_lib_sbml::references::RenameSite) -> JsValue {
    let entry = js_sys::Object::new();
    set(
        &entry,
        "kind",
        &JsValue::from_str(rename_site_kind(site.kind)),
    );
    set(
        &entry,
        "class",
        &JsValue::from_str(site.element.tag_name().as_str()),
    );
    set(
        &entry,
        "classNamespace",
        &JsValue::from_str(site.element.namespace_url().as_str()),
    );
    set(
        &entry,
        "attribute",
        &match &site.attribute {
            Some(attribute) => JsValue::from_str(attribute),
            None => JsValue::NULL,
        },
    );
    set(
        &entry,
        "attributeNamespace",
        &match &site.namespace {
            Some(namespace) => JsValue::from_str(namespace),
            None => JsValue::NULL,
        },
    );
    set(&entry, "path", &structural_path(&site.element));
    set(
        &entry,
        "nodeId",
        &JsValue::from_str(&node_id(&site.element)),
    );
    set(&entry, "old", &JsValue::from_str(&site.old));
    set(&entry, "new", &JsValue::from_str(&site.new));
    set(&entry, "rewritten", &JsValue::from_bool(site.rewritten));
    entry.into()
}

/// The structural path of a library element, as the generic wrapper computes it. The handle is
/// freshly built and cannot be freed, so the `Result` cannot fail.
fn structural_path(element: &biodivine_lib_sbml::xml::XmlElement) -> JsValue {
    let path = XmlElement::from_rust(element.clone())
        .path()
        .unwrap_or_default();
    JsValue::from_str(&path)
}

/// The live node id of a library element.
fn node_id(element: &biodivine_lib_sbml::xml::XmlElement) -> String {
    element.element().node().id().to_string()
}

/// Sets one property on a fresh JavaScript object (the calls cannot fail).
fn set(object: &js_sys::Object, key: &str, value: &JsValue) {
    js_sys::Reflect::set(&object.into(), &key.into(), value).ok();
}

#[wasm_bindgen]
impl SbmlDocument {
    /// Every site of the document that refers to the identifier `sid`, in document order: the
    /// reference attributes of the library's reference table whose value is `sid`, and the text
    /// of the MathML `ci` elements that spell it (workbench spec, section 6.2; task A4).
    ///
    /// The sites are plain objects — the schema is the module page of this crate's
    /// `references` module and the crate's `BINDINGS.md`. A document without a `<model>` element
    /// has no references and answers an empty array.
    #[wasm_bindgen(js_name = referencesTo)]
    pub fn references_to(&self, sid: &str) -> Result<js_sys::Array, ValueFailure> {
        let document = self.handle()?;
        let array = js_sys::Array::new();
        if let Some(model) = document.model().get() {
            for site in references_to(&model, sid) {
                array.push(&reference_site_object(&site));
            }
        }
        Ok(array)
    }

    /// Every site of the document that refers to the `metaid` value `metaid`: the `metaidRef`
    /// attributes of the library's reference table (the layout glyphs, the groups member, the dyn
    /// element, and the `comp` chain references the rename does not rewrite).
    ///
    /// A `metaid` is unique across the whole document, so the scan walks all of it: the sites
    /// inside a `<comp:modelDefinition>` (or anywhere else outside the `<model>`) are included,
    /// and the pair needs no scoped variant.
    ///
    /// The sites are plain objects, like [`referencesTo`](SbmlDocument::references_to).
    #[wasm_bindgen(js_name = referencesToMetaid)]
    pub fn references_to_metaid(&self, metaid: &str) -> Result<js_sys::Array, ValueFailure> {
        let document = self.handle()?;
        let array = js_sys::Array::new();
        if let Some(model) = document.model().get() {
            for site in references_to_metaid(&model, metaid) {
                array.push(&reference_site_object(&site));
            }
        }
        Ok(array)
    }

    /// Renames the identifier `old` to `new` — the declaration and every reference to it in one
    /// call — and answers the sites the rename acted on, in document order (declarations first).
    ///
    /// A site with `rewritten: false` is a `comp` chain reference the version 1 rename **lists
    /// but does not write**: its value resolves in the namespace of a submodel rather than in the
    /// enclosing model. A refused rename (an invalid new value, a taken one, an old value the
    /// document does not declare) throws the layer's structured error carrying the `rename`
    /// marker (`{ kind, value, message }`) and leaves the document byte-identical. Renaming an
    /// identifier to itself is a no-op that answers an empty array; a document without a
    /// `<model>` element refuses the rename.
    #[wasm_bindgen(js_name = renameSid)]
    pub fn rename_sid(&self, old: &str, new: &str) -> Result<js_sys::Array, ValueFailure> {
        self.rename(old, new, false)
    }

    /// [`referencesTo`](SbmlDocument::references_to) in the model or `comp` model definition
    /// `scope` (an element of this document): the sites that name `sid` in that model's own
    /// `SId` namespace, plus the `comp` chain references of the document that spell it.
    ///
    /// Fails when `scope` is not a `<model>` or `<comp:modelDefinition>` element of this document.
    #[wasm_bindgen(js_name = referencesToIn)]
    pub fn references_to_in(
        &self,
        scope: &XmlElement,
        sid: &str,
    ) -> Result<js_sys::Array, ValueFailure> {
        let model = self.scope_model(scope)?;
        let array = js_sys::Array::new();
        for site in references_to(&model, sid) {
            array.push(&reference_site_object(&site));
        }
        Ok(array)
    }

    /// [`renameSid`](SbmlDocument::rename_sid) in the model or `comp` model definition `scope`
    /// (an element of this document): the way to rename an object of a model definition, whose
    /// `SId` namespace is its own.
    ///
    /// Fails like `renameSid`, and when `scope` is not a `<model>` or `<comp:modelDefinition>`
    /// element of this document.
    #[wasm_bindgen(js_name = renameSidIn)]
    pub fn rename_sid_in(
        &self,
        scope: &XmlElement,
        old: &str,
        new: &str,
    ) -> Result<js_sys::Array, ValueFailure> {
        let model = self.scope_model(scope)?;
        self.rename_in(&model, old, new, false)
    }

    /// Renames the `metaid` value `old` to `new` — the declaration and every `metaidRef`
    /// reference the table lists — and answers the sites the rename acted on.
    ///
    /// Like the scan, the rename covers the whole document, model definitions included: the
    /// declaration may sit anywhere, and the taken check reads every `metaid` of the document.
    /// The failure and no-op semantics are the ones of [`renameSid`](SbmlDocument::rename_sid).
    #[wasm_bindgen(js_name = renameMetaid)]
    pub fn rename_metaid(&self, old: &str, new: &str) -> Result<js_sys::Array, ValueFailure> {
        self.rename(old, new, true)
    }

    /// Whether `sid` is free in the document's `<model>`: syntactically valid, and not the
    /// `id` of any object of the model's `SId` space (unit definitions, local parameters and
    /// `comp` ports do not make a value taken). A document without a `<model>` element
    /// refuses, like [`renameSid`](SbmlDocument::rename_sid).
    #[wasm_bindgen(js_name = isSidFree)]
    pub fn is_sid_free(&self, sid: &str) -> Result<bool, ValueFailure> {
        Ok(is_sid_free(&self.document_model()?, sid))
    }

    /// [`isSidFree`](SbmlDocument::is_sid_free) in the model or `comp` model definition
    /// `scope` (an element of this document): the way to ask about a definition's own
    /// `SId` namespace.
    #[wasm_bindgen(js_name = isSidFreeIn)]
    pub fn is_sid_free_in(&self, scope: &XmlElement, sid: &str) -> Result<bool, ValueFailure> {
        Ok(is_sid_free(&self.scope_model(scope)?, sid))
    }

    /// Whether `unit_sid` is free in the unit space of the document's `<model>`: not a
    /// predefined unit name, and not the `id` of any `<unitDefinition>` of the model. The
    /// `SId` space is separate: an `SId` does not make a unit identifier taken.
    #[wasm_bindgen(js_name = isUnitSidFree)]
    pub fn is_unit_sid_free(&self, unit_sid: &str) -> Result<bool, ValueFailure> {
        Ok(is_unit_sid_free(&self.document_model()?, unit_sid))
    }

    /// [`isUnitSidFree`](SbmlDocument::is_unit_sid_free) in the model or `comp` model
    /// definition `scope`.
    #[wasm_bindgen(js_name = isUnitSidFreeIn)]
    pub fn is_unit_sid_free_in(
        &self,
        scope: &XmlElement,
        unit_sid: &str,
    ) -> Result<bool, ValueFailure> {
        Ok(is_unit_sid_free(&self.scope_model(scope)?, unit_sid))
    }

    /// Whether `metaid` is free in the whole document: syntactically valid, and not the
    /// `metaid` of any element, model definitions included. The document's `<model>` is
    /// only the anchor that reaches the document, as in [`renameMetaid`](SbmlDocument::rename_metaid).
    #[wasm_bindgen(js_name = isMetaidFree)]
    pub fn is_metaid_free(&self, metaid: &str) -> Result<bool, ValueFailure> {
        Ok(is_metaid_free(&self.document_model()?, metaid))
    }

    /// Proposes a free `SId` derived from `base` in the document's `<model>`: the base
    /// itself when it is a valid and free `SId`, otherwise the first free name of
    /// `base_2`, `base_3`, ... (a non-`SId` base is sanitised first). The answer is always
    /// syntactically valid and free at the time of the call.
    #[wasm_bindgen(js_name = suggestFreeSid)]
    pub fn suggest_free_sid(&self, base: &str) -> Result<String, ValueFailure> {
        Ok(suggest_free_sid(&self.document_model()?, base).to_string())
    }

    /// [`suggestFreeSid`](SbmlDocument::suggest_free_sid) in the model or `comp` model
    /// definition `scope`.
    #[wasm_bindgen(js_name = suggestFreeSidIn)]
    pub fn suggest_free_sid_in(
        &self,
        scope: &XmlElement,
        base: &str,
    ) -> Result<String, ValueFailure> {
        Ok(suggest_free_sid(&self.scope_model(scope)?, base).to_string())
    }

    /// Proposes a free unit identifier derived from `base` in the unit space of the
    /// document's `<model>`: the same sequence as [`suggestFreeSid`](SbmlDocument::suggest_free_sid),
    /// checked against the `<unitDefinition>` identifiers and the predefined unit names.
    #[wasm_bindgen(js_name = suggestFreeUnitSid)]
    pub fn suggest_free_unit_sid(&self, base: &str) -> Result<String, ValueFailure> {
        Ok(suggest_free_unit_sid(&self.document_model()?, base).to_string())
    }

    /// [`suggestFreeUnitSid`](SbmlDocument::suggest_free_unit_sid) in the model or `comp`
    /// model definition `scope`.
    #[wasm_bindgen(js_name = suggestFreeUnitSidIn)]
    pub fn suggest_free_unit_sid_in(
        &self,
        scope: &XmlElement,
        base: &str,
    ) -> Result<String, ValueFailure> {
        Ok(suggest_free_unit_sid(&self.scope_model(scope)?, base).to_string())
    }
}

impl SbmlDocument {
    /// The shared body of the two renames: the model, then the library's rename of the asked
    /// identifier space, then the sites as plain objects.
    fn rename(&self, old: &str, new: &str, metaid: bool) -> Result<js_sys::Array, ValueFailure> {
        let document = self.handle()?;
        let Some(model) = document.model().get() else {
            return Err(ValueFailure::new(
                "",
                None,
                "the document has no `<model>` element; there is nothing to rename",
            ));
        };
        self.rename_in(&model, old, new, metaid)
    }

    /// The document's `<model>`, for the unscoped free checks and suggestions: a document
    /// without one refuses, as the rename does.
    fn document_model(&self) -> Result<Model, ValueFailure> {
        let document = self.handle()?;
        document.model().get().ok_or_else(|| {
            ValueFailure::new(
                "",
                None,
                "the document has no `<model>` element; there is nothing to ask about",
            )
        })
    }

    /// The model a scoped call works in: `scope` itself, when it is a `<model>` or a
    /// `<comp:modelDefinition>` element of this document.
    fn scope_model(&self, scope: &XmlElement) -> Result<Model, ValueFailure> {
        let document = self.handle()?;
        let element = scope.rust()?;
        let ours = element
            .element()
            .node()
            .belongs_to(&document.root().document());
        let is_model =
            Model::matches_element(&element) || ModelDefinition::matches_element(&element);
        if !ours || !is_model {
            return Err(ValueFailure::refused(
                "SbmlDocument",
                "the scope is not a `<model>` or `<comp:modelDefinition>` element of this document",
            ));
        }
        Ok(Model::from(element))
    }

    /// The library's rename in `model`, with the sites as plain objects.
    fn rename_in(
        &self,
        model: &Model,
        old: &str,
        new: &str,
        metaid: bool,
    ) -> Result<js_sys::Array, ValueFailure> {
        let sites = if metaid {
            rename_metaid(model, old, new)
        } else {
            rename_sid(model, old, new)
        };
        let sites = sites.map_err(|error| {
            ValueFailure::new("", None, refusal_message(old, new)).with_rename(error.into())
        })?;
        let array = js_sys::Array::new();
        for site in sites {
            array.push(&rename_site_object(&site));
        }
        Ok(array)
    }
}

/// The message of a refused rename: the marker field carries the kinds, the message is the
/// human-readable half.
fn refusal_message(old: &str, new: &str) -> String {
    format!("the rename of `{old}` to `{new}` was refused; the `rename` field says why")
}

/// Whether `value` conforms to the **SId** syntax: a letter or underscore, followed by
/// letters, digits and underscores. Module-level: the question needs no document.
#[wasm_bindgen(js_name = isSid)]
pub fn is_sid(value: &str) -> bool {
    rust_is_sid(value)
}

/// Whether `value` conforms to the **UnitSId** syntax, the same syntax as `SId` for the
/// identifier space of unit definitions.
#[wasm_bindgen(js_name = isUnitSid)]
pub fn is_unit_sid(value: &str) -> bool {
    rust_is_unit_sid(value)
}

/// Whether `value` conforms to the **ID** syntax of XML 1.0, the type of a `metaid`
/// (hyphens and colons included, unlike an `SId`).
#[wasm_bindgen(js_name = isXmlId)]
pub fn is_xml_id(value: &str) -> bool {
    rust_is_xml_id(value)
}

/// Whether `value` conforms to the **SBO term** syntax: `SBO:` followed by seven digits.
/// Syntax only — see [`isKnownSboTerm`] for whether the bundled ontology holds it.
#[wasm_bindgen(js_name = isSboTerm)]
pub fn is_sbo_term(value: &str) -> bool {
    rust_is_sbo_term(value)
}

/// Whether `value` is a syntactically valid SBO term that the bundled Systems Biology
/// Ontology table holds.
#[wasm_bindgen(js_name = isKnownSboTerm)]
pub fn is_known_sbo_term(value: &str) -> bool {
    rust_is_known_sbo_term(value)
}
