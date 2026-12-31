//! The MIRIAM / RDF qualifier statements of an element: [`XmlElement::qualifier_statements`],
//! [`XmlElement::add_qualifier_statement`], [`XmlElement::remove_qualifier_statement`] and
//! [`XmlElement::remove_qualifier`], over the library's `annotations` module, plus the
//! [`identifiers_org_url`] display helper.
//!
//! The methods are on the generic element wrapper because a qualifier statement belongs to
//! *any* object of the document, not to one typed class. A statement answers a plain object:
//!
//! ```jsonc
//! {
//!   "namespace": "http://biomodels.net/biology-qualifiers/", // the qualifier namespace URL
//!   "qualifier": "is",          // the qualifier local name
//!   "resources": ["urn:miriam:chebi:CHEBI:15393"] // in document order
//! }
//! ```
//!
//! An add names its qualifier by namespace *URL*: the library's `Namespace` is a static
//! `(prefix, url)` pair, so a write is possible for the namespaces the library knows
//! (`bqbiol:`, `bqmodel:` and `dc:`) and a refusal names the URL that is not one of
//! them. The RDF namespace is the structure of an annotation, not a qualifier
//! vocabulary, so it is not one of them. A remove matches by namespace URL and
//! qualifier local name alone, so it needs no known-namespace check. A refused add
//! throws a `SbmlValueError` and writes nothing.

use biodivine_lib_sbml::annotations;
use biodivine_lib_sbml::xml::Namespace;
use wasm_bindgen::prelude::*;

use crate::element::XmlElement;
use crate::error::ValueFailure;

/// The static `(prefix, url)` pair of a known qualifier namespace URL, for a write.
fn known_qualifier_namespace(namespace_url: &str) -> Result<Namespace, ValueFailure> {
    match namespace_url {
        biodivine_lib_sbml::URL_BQBIOL => Ok(biodivine_lib_sbml::NS_BQBIOL),
        biodivine_lib_sbml::URL_BQMODEL => Ok(biodivine_lib_sbml::NS_BQMODEL),
        biodivine_lib_sbml::URL_DUBLIN_CORE => Ok(biodivine_lib_sbml::NS_DUBLIN_CORE),
        _ => Err(ValueFailure::new(
            "",
            None,
            format!("unknown qualifier namespace URL `{namespace_url}`"),
        )),
    }
}

#[wasm_bindgen]
impl XmlElement {
    /// The MIRIAM / RDF qualifier statements of this element, one per
    /// `(qualifier namespace, qualifier)` pair in first-appearance order, as plain objects
    /// with `namespace`, `qualifier` and `resources` fields (see the module page).
    #[wasm_bindgen(js_name = qualifierStatements)]
    pub fn qualifier_statements(&self) -> Result<js_sys::Array, ValueFailure> {
        let array = js_sys::Array::new();
        for statement in annotations::qualifier_statements(&self.rust()?) {
            let entry = js_sys::Object::new();
            set(
                &entry,
                "namespace",
                &JsValue::from_str(&statement.namespace),
            );
            set(
                &entry,
                "qualifier",
                &JsValue::from_str(&statement.qualifier),
            );
            let resources = js_sys::Array::new();
            for resource in &statement.resources {
                resources.push(&JsValue::from_str(resource));
            }
            set(&entry, "resources", &resources.into());
            array.push(&entry.into());
        }
        Ok(array)
    }

    /// Adds one resource to one qualifier statement of this element, reusing the qualifier
    /// element when one exists and building the `annotation` / `rdf:RDF` / `rdf:Description`
    /// chain (with a generated `metaid` when the element has none) when it does not.
    ///
    /// `namespaceUrl` must be the URL of a known qualifier namespace (`bqbiol:`, `bqmodel:`
    /// or `dc:`); a refusal throws a `SbmlValueError` and writes nothing.
    #[wasm_bindgen(js_name = addQualifierStatement)]
    pub fn add_qualifier_statement(
        &self,
        namespace_url: &str,
        qualifier: &str,
        resource: &str,
    ) -> Result<(), ValueFailure> {
        annotations::add_qualifier_statement(
            &self.rust()?,
            known_qualifier_namespace(namespace_url)?,
            qualifier,
            resource,
        )
        .map_err(|error| ValueFailure::new("", None, error.to_string()))
    }

    /// Removes one resource from one qualifier statement of this element, pruning the
    /// containers the removal empties. Answers whether a resource was removed.
    #[wasm_bindgen(js_name = removeQualifierStatement)]
    pub fn remove_qualifier_statement(
        &self,
        namespace_url: &str,
        qualifier: &str,
        resource: &str,
    ) -> Result<bool, ValueFailure> {
        Ok(annotations::remove_qualifier_statement(
            &self.rust()?,
            namespace_url,
            qualifier,
            resource,
        ))
    }

    /// Removes every resource of one qualifier statement of this element, pruning the
    /// containers it empties. Answers whether a qualifier element was removed.
    #[wasm_bindgen(js_name = removeQualifier)]
    pub fn remove_qualifier(
        &self,
        namespace_url: &str,
        qualifier: &str,
    ) -> Result<bool, ValueFailure> {
        Ok(annotations::remove_qualifier(
            &self.rust()?,
            namespace_url,
            qualifier,
        ))
    }
}

/// The `identifiers.org` URL of a resource, or `null` when it is in no mapped form: a
/// `urn:miriam:` URN or an OBO Foundry PURL.
#[wasm_bindgen(js_name = identifiersOrgUrl)]
pub fn identifiers_org_url(resource: &str) -> Option<String> {
    annotations::identifiers_org_url(resource)
}

/// Sets one property on a fresh JavaScript object (the calls cannot fail).
fn set(object: &js_sys::Object, key: &str, value: &JsValue) {
    js_sys::Reflect::set(&object.into(), &key.into(), value).ok();
}
