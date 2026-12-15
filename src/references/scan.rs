//! The scan: every site in a model that refers to one identifier.
//!
//! [`references_to`] walks the model's subtree in document order - the `<model>` element itself
//! and its descendants, plus the `<comp:listOfModelDefinitions>` subtree when the document
//! declares the composition package (a model definition is a sibling of the `<model>` element,
//! and its objects are part of the same document) - with the content of `notes` and `annotation`
//! left out, because that
//! content is XML of another vocabulary and an element or an attribute spelled like a model
//! object there is not one (the same reading the validation passes take) - and answers with every
//! place whose value is the identifier:
//!
//!  * the reference attributes of the [table](super::table), matched on the local tag name of the
//!    carrying element, its namespace, and the local name and namespace of the attribute, so the
//!    document's prefix bindings do not matter;
//!  * the text of every MathML `ci` element, trimmed: a formula refers to an identifier through
//!    the text of its `ci` elements, and that is a reference site like any other. The `ci`
//!    elements of a flagged formula are sites too - the flag of the infix text layer is about the
//!    text form of a formula, not about the identity of what it names (the rename functions
//!    rewrite `ci` text everywhere, and the module page of [`super`] states it).
//!
//! A declaration is not a reference site: the `id` attribute that *holds* the identifier names
//! the object itself. The rename functions collect the declarations themselves, and the pair
//! [`references_to_metaid`] / [`rename_metaid`](super::rename_metaid) does the same job for
//! `metaid` values.
//!
//! The walk compares values as they are written (attribute values exactly, `ci` text trimmed):
//! an identifier never contains whitespace, so a value that differs only by whitespace is a
//! different value, and reporting it as a reference would be a guess.

use biodivine_lib_xml_dom::QualifiedName;

use crate::core::Model;
use crate::references::table::{self, ReferenceEntry, ReferenceKind};
use crate::xml::{XmlElement, XmlWrapper};

/// What a [`ReferenceSite`] is: a reference attribute, or the text of a MathML `ci` element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceSiteKind {
    /// The site is the attribute `attribute` of the element, holding an identifier of the kind
    /// the value carries.
    Attribute(ReferenceKind),
    /// The site is the text of a MathML `ci` element: the element names an identifier, and the
    /// text is where it is written.
    MathIdentifier,
}

/// One site of a model that refers to an identifier.
///
/// The sites come from [`references_to`] and [`references_to_metaid`] in document order. A site
/// holds the element that carries the reference (for a `ci` site, the `ci` element itself), the
/// attribute's local name and namespace URL when the site is an attribute, the kind of the
/// reference, and the value as the document writes it (which is the identifier that was asked
/// for).
#[derive(Debug, Clone)]
pub struct ReferenceSite {
    /// The element that carries the reference: the object the attribute belongs to, or the
    /// `ci` element whose text names the identifier.
    pub element: XmlElement,
    /// The local name of the reference attribute, or `None` for a `ci` text site.
    pub attribute: Option<String>,
    /// The namespace URL the attribute is written in, or `None` when the site is a `ci` text site
    /// or the attribute is in no namespace (every core attribute).
    pub namespace: Option<String>,
    /// What the site is.
    pub kind: ReferenceSiteKind,
    /// The value as the document writes it.
    pub value: String,
}

/// Every site of `model` that refers to the identifier `sid`, in document order.
///
/// The sites are the reference attributes of the [table](super::table) whose value is `sid` -
/// `SId` and unit-identifier references, in every package the table covers - and the `ci`
/// elements of the model's formulas whose trimmed text is `sid`. The walk covers the model's
/// subtree and, when the document declares the composition package, its
/// `<comp:listOfModelDefinitions>` subtree (the model definitions are siblings of the `<model>`
/// element, and their objects are part of the same document). The declaration of `sid` (the
/// `id` attribute that holds it) is not a site; use the element's own `id` property for that.
///
/// The values in the content of `notes` and `annotation` are not sites: that content is XML of
/// another vocabulary.
///
/// # Example
///
/// ```rust
/// use biodivine_lib_sbml::references::{references_to, ReferenceSiteKind};
/// use biodivine_lib_sbml::xml::{OptionalXmlChild, XmlWrapper};
/// use biodivine_lib_sbml::Sbml;
///
/// let document = Sbml::read_str(r#"
/// <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
///   <model id="m">
///     <listOfCompartments>
///       <compartment id="c" constant="true"/>
///     </listOfCompartments>
///     <listOfSpecies>
///       <species id="s" compartment="c" initialAmount="1"
///                hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true"/>
///     </listOfSpecies>
///   </model>
/// </sbml>"#)?;
/// let model = document.model().get().expect("a model");
/// let sites = references_to(&model, "c");
/// assert_eq!(sites.len(), 1);
/// assert_eq!(sites[0].attribute.as_deref(), Some("compartment"));
/// assert!(matches!(sites[0].kind, ReferenceSiteKind::Attribute(_)));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn references_to(model: &Model, sid: &str) -> Vec<ReferenceSite> {
    collect(
        model,
        sid,
        &[ReferenceKind::SId, ReferenceKind::UnitSId],
        true,
    )
    .into_iter()
    .map(|site| site.into_public(sid))
    .collect()
}

/// Every site of `model` that refers to the `metaid` value `metaid`, in document order.
///
/// The sites are the `metaidRef` attributes of the [table](super::table) whose value is `metaid`:
/// the layout glyphs' `layout:metaidRef`, the groups member's `groups:metaIdRef` and the dyn
/// element's `dyn:metaIdRef`. The `comp` chain references are sites too (they are rows of the
/// table); the rename functions do not rewrite them, and the module page of [`super`] states the
/// limitation.
pub fn references_to_metaid(model: &Model, metaid: &str) -> Vec<ReferenceSite> {
    collect(model, metaid, &[ReferenceKind::MetaId], false)
        .into_iter()
        .map(|site| site.into_public(metaid))
        .collect()
}

/// One site as the scan and the rename functions collect it: the element, the attribute's
/// qualified name (or `None` for a `ci` text site) and the row of the table it matched (or
/// `None` for a `ci` text site).
pub(crate) struct Site {
    /// The element that carries the reference.
    pub(crate) element: XmlElement,
    /// The attribute's qualified name, or `None` for a `ci` text site.
    pub(crate) name: Option<QualifiedName>,
    /// The row of the table the site matched, or `None` for a `ci` text site.
    pub(crate) entry: Option<&'static ReferenceEntry>,
}

impl Site {
    /// The public form of the site, with `value` (the identifier asked for) attached.
    fn into_public(self, value: &str) -> ReferenceSite {
        let kind = match &self.entry {
            Some(entry) => ReferenceSiteKind::Attribute(entry.kind),
            None => ReferenceSiteKind::MathIdentifier,
        };
        ReferenceSite {
            element: self.element.clone(),
            attribute: self
                .name
                .as_ref()
                .map(|name| name.local_name_str().to_string()),
            namespace: self
                .name
                .as_ref()
                .and_then(|name| name.namespace())
                .map(|namespace| namespace.uri().to_string()),
            kind,
            value: value.to_string(),
        }
    }
}

/// The model element and its descendants in document order, with the content of `notes` and
/// `annotation` left out.
///
/// The walk covers the `<comp:listOfModelDefinitions>` subtree as well, when the document has
/// one: a model definition is a sibling of the `<model>` element under the `<sbml>` root, and
/// its parameters, rules and formulas are objects of the same document whose references and
/// declarations a rename has to see. The references *inside* a model definition that point back
/// at the model (the composition's conversion factors, for one) are sites like any other; the
/// chain references of the `comp` package are rows of the table the rename lists without
/// rewriting, wherever they sit.
pub(crate) fn walk_model(model: &Model) -> Vec<XmlElement> {
    let root = model.xml_element();
    let mut elements = vec![root.clone()];
    elements.extend(root.recursive_child_elements_outside_payload());
    // The model definitions of the composition package, when the document declares it.
    if let Some(sbml) = root.parent() {
        for child in sbml.child_elements() {
            let is_model_definitions = child.tag_name() == "listOfModelDefinitions"
                && crate::constants::namespaces::is_package_namespace_of(
                    &child.namespace_url(),
                    "comp",
                );
            if is_model_definitions {
                let descendants = child.recursive_child_elements_outside_payload();
                elements.push(child.clone());
                elements.extend(descendants);
            }
        }
    }
    elements
}

/// Collects the sites of `model` whose value is `value`: the reference attributes whose kind is
/// in `kinds`, and - when `math` is set - the `ci` elements whose trimmed text is `value`.
pub(crate) fn collect(
    model: &Model,
    value: &str,
    kinds: &[ReferenceKind],
    math: bool,
) -> Vec<Site> {
    let mut sites = Vec::new();
    for element in walk_model(model) {
        let is_mathml_ci = element.tag_name() == "ci"
            && element.namespace_url() == crate::constants::namespaces::URL_MATHML;
        if math && is_mathml_ci && element.interpreted_text() == value {
            sites.push(Site {
                element: element.clone(),
                name: None,
                entry: None,
            });
        }
        let tag = element.tag_name();
        for (name, text) in element.attributes() {
            let local = name.local_name_str().to_string();
            let Some(entry) = table::index().get(&(tag.as_str(), local.as_str())) else {
                continue;
            };
            if !entry.carries(&element) || !entry.attribute_matches(&name) {
                continue;
            }
            if !kinds.contains(&entry.kind) {
                continue;
            }
            if text.as_str() == value {
                sites.push(Site {
                    element: element.clone(),
                    name: Some(name),
                    entry: Some(entry),
                });
            }
        }
    }
    sites
}
