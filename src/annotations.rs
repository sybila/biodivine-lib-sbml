//! Typed access to the MIRIAM / RDF qualifier statements of an object's `<annotation>`.
//!
//! In practice an `<annotation>` is almost always MIRIAM RDF: an `rdf:RDF` element holding an
//! `rdf:Description` whose `rdf:about` names the annotated object by its `metaid`, and whose
//! children are qualifiers in a vocabulary namespace (`bqbiol:`, `bqmodel:`, `dc:`, ...), each
//! holding an `rdf:Bag` of `rdf:li rdf:resource="..."` entries. The rest of this crate exposes
//! the `<annotation>` element only as raw XML, so every consumer reimplements the RDF walk; this
//! module is that walk, once.
//!
//! The read API, [`qualifier_statements`], lists one [`QualifierStatement`] per
//! `(qualifier namespace, qualifier)` pair, in first-appearance order, with the resources of
//! every qualifier element of that pair in document order. [`add_qualifier_statement`] adds one
//! resource to one qualifier (reusing the qualifier element and its `rdf:Bag` when one exists,
//! creating the `annotation` / `rdf:RDF` / `rdf:Description` chain when it does not, and
//! generating a `metaid` for the object when it has none, so the `rdf:about` link always has
//! something to point at). [`remove_qualifier_statement`] removes one resource and
//! [`remove_qualifier`] removes every resource of one qualifier; both prune the containers they
//! empty (`rdf:li`, `rdf:Bag`, qualifier element, `rdf:Description`, `rdf:RDF`, and finally the
//! `<annotation>` itself) so a removal leaves no empty shells behind.
//!
//! Matching is by *expanded* name throughout: a document that binds the RDF or a qualifier
//! namespace under a prefix other than the conventional one is read the same way, and a write
//! uses the conventional prefix of the namespace it is given. Statements are read from the
//! `rdf:Description` elements whose `rdf:about` names the object's `metaid` (`#metaid`, or a
//! URI ending in `#metaid`); an object without a `metaid` has no link to check against, so
//! every `rdf:Description` of its `<annotation>` is read, which is the tolerant reading the
//! rest of the crate applies to documents it did not write.
//!
//! [`identifiers_org_url`] is the small display helper for the resource URIs this walk finds:
//! it maps the `urn:miriam:` URNs and the `purl.obolibrary.org/obo/` URLs of the OBO Foundry
//! to the `identifiers.org` URLs tools link to, and leaves every other resource alone.
//!
//! # Example
//!
//! ```rust
//! use biodivine_lib_sbml::annotations::{add_qualifier_statement, qualifier_statements};
//! use biodivine_lib_sbml::core::SBase;
//! use biodivine_lib_sbml::xml::{OptionalXmlChild, XmlProperty, XmlWrapper};
//! use biodivine_lib_sbml::{Sbml, NS_BQBIOL};
//!
//! let mut document = Sbml::read_str(r#"
//! <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
//!   <model id="m">
//!     <listOfCompartments>
//!       <compartment id="c" constant="true"/>
//!     </listOfCompartments>
//!     <listOfSpecies>
//!       <species id="s" compartment="c" initialAmount="1"
//!                hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true"/>
//!     </listOfSpecies>
//!   </model>
//! </sbml>"#)?;
//! let species = document
//!     .model()
//!     .get()
//!     .expect("a model")
//!     .species()
//!     .get()
//!     .expect("a species list")
//!     .get(0);
//! assert!(qualifier_statements(species.xml_element()).is_empty());
//!
//! // The species has no `metaid` yet: the add generates one and links the
//! // `rdf:Description` to it.
//! add_qualifier_statement(species.xml_element(), NS_BQBIOL, "is", "urn:miriam:chebi:CHEBI:15393")?;
//! assert!(species.meta_id().is_set());
//! let statements = qualifier_statements(species.xml_element());
//! assert_eq!(statements.len(), 1);
//! assert_eq!(statements[0].qualifier, "is");
//! assert_eq!(statements[0].resources, ["urn:miriam:chebi:CHEBI:15393"]);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::fmt;

use crate::constants::namespaces::{
    is_core_namespace, qualified_name, to_xml_namespace, Namespace, NS_RDF, NS_SBML_CORE,
};
use crate::core::MetaId;
use crate::xml::XmlElement;
use crate::{
    NS_BQBIOL, NS_BQMODEL, NS_DUBLIN_CORE, URL_BQBIOL, URL_BQMODEL, URL_DUBLIN_CORE, URL_RDF,
};

/// One qualifier statement of an object's `<annotation>`: every resource of one
/// `(qualifier namespace, qualifier)` pair, in document order.
///
/// The `namespace` is the *URL* of the qualifier's namespace (for example
/// `http://biomodels.net/biology-qualifiers/` for a `bqbiol:` qualifier); the prefix a
/// document binds the URL under is a spelling, not part of the statement, so it is not
/// recorded here. [`qualifier_namespace`] maps the URLs this crate knows to the
/// `(prefix, url)` pair an add writes with.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct QualifierStatement {
    /// The URL of the namespace the qualifier is written in.
    pub namespace: String,
    /// The local name of the qualifier element (for example `is`, `isDescribedBy`).
    pub qualifier: String,
    /// The `rdf:resource` values of the qualifier's `rdf:li` entries, in document order.
    pub resources: Vec<String>,
}

/// The `(prefix, url)` pair this crate writes with for a qualifier namespace URL, for the
/// vocabularies an MIRIAM annotation uses: the BioModels biology qualifiers (`bqbiol:`),
/// the BioModels model qualifiers (`bqmodel:`) and Dublin Core (`dc:`).
///
/// Returns `None` for any other URL: a qualifier in a vocabulary this crate does not know
/// is still read, and an add writes it with the `(prefix, url)` pair the caller supplies,
/// so the caller chooses the prefix.
pub fn qualifier_namespace(namespace_url: &str) -> Option<Namespace> {
    match namespace_url {
        URL_BQBIOL => Some(NS_BQBIOL),
        URL_BQMODEL => Some(NS_BQMODEL),
        URL_DUBLIN_CORE => Some(NS_DUBLIN_CORE),
        _ => None,
    }
}

/// Why an [`add_qualifier_statement`] call was refused.
///
/// Every variant is checked before anything is written, so a refused add leaves the
/// document unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnnotationError {
    /// The resource is empty: an `rdf:li` without an `rdf:resource` names nothing.
    EmptyResource,
    /// The qualifier namespace is not a usable XML namespace (an empty URL, a prefix
    /// that is not a valid XML name or a reserved prefix bound to a non-reserved URL,
    /// or the RDF namespace, which is the structure of an annotation rather than a
    /// qualifier vocabulary).
    InvalidNamespace {
        /// The namespace pair that was refused.
        namespace: Namespace,
        /// The reason the namespace is not usable.
        message: String,
    },
    /// The qualifier is not a usable XML local name.
    InvalidQualifier {
        /// The qualifier that was refused.
        qualifier: String,
        /// The reason the qualifier is not usable.
        message: String,
    },
}

impl fmt::Display for AnnotationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AnnotationError::EmptyResource => {
                write!(f, "A qualifier statement needs a non-empty resource.")
            }
            AnnotationError::InvalidNamespace { namespace, message } => {
                write!(
                    f,
                    "The qualifier namespace {namespace:?} is not usable: {message}"
                )
            }
            AnnotationError::InvalidQualifier { qualifier, message } => {
                write!(f, "The qualifier `{qualifier}` is not usable: {message}")
            }
        }
    }
}

impl std::error::Error for AnnotationError {}

/// The MIRIAM / RDF qualifier statements of the element of an object, one per
/// `(qualifier namespace, qualifier)` pair, in first-appearance order.
///
/// A statement is read from every `rdf:Description` of the object's `<annotation>` whose
/// `rdf:about` names the object's `metaid` (see the module documentation for the reading
/// of an object without one). A qualifier element contributes the `rdf:resource` values
/// of its `rdf:li` entries (in an `rdf:Bag`, `rdf:Seq` or `rdf:Alt`, or directly under the
/// qualifier), and a qualifier element carrying its own `rdf:resource` contributes that
/// one value. Repeated qualifier elements of one pair merge into one statement, in
/// document order. A qualifier element holding no resource is not a statement and
/// is not reported. An object with no `<annotation>`, or with no `rdf:Description`
/// for it, has no statements.
pub fn qualifier_statements(element: &XmlElement) -> Vec<QualifierStatement> {
    let metaid = metaid_of(element);
    let mut statements: Vec<QualifierStatement> = Vec::new();
    for description in descriptions(element, metaid.as_deref()) {
        for qualifier in description.child_elements() {
            // A qualifier is an element of some vocabulary namespace; an `rdf:` child
            // (`rdf:type`, ...) is structure, not a statement.
            if qualifier.namespace_url() == URL_RDF || qualifier.namespace_url().is_empty() {
                continue;
            }
            let namespace = qualifier.namespace_url();
            let local = qualifier.tag_name();
            let resources = qualifier_resources(&qualifier);
            // A qualifier holding no resource names nothing: it is not a statement,
            // and reporting it would list a statement with no resources, which the
            // pruning on remove never leaves behind.
            if resources.is_empty() {
                continue;
            }
            match statements
                .iter_mut()
                .find(|it| it.namespace == namespace && it.qualifier == local)
            {
                Some(statement) => statement.resources.extend(resources),
                None => statements.push(QualifierStatement {
                    namespace,
                    qualifier: local,
                    resources,
                }),
            }
        }
    }
    statements
}

/// Whether `namespace` is a usable qualifier namespace, checked without panicking.
///
/// The check goes through the `Namespace` constructors of the underlying XML layer,
/// which return a `Result` for an invalid prefix (not an NCName) and for a reserved
/// binding (`xmlns`, or `xml` bound to a URL other than the XML namespace): the
/// `qualified_name` helper that writes with a namespace panics on those, so a
/// caller-supplied namespace must be vetted here, before anything is written. The
/// RDF namespace is refused by URL, whatever prefix it is bound under: it is the
/// structure of the annotation, and a qualifier written in it would be invisible
/// to [`qualifier_statements`], which skips `rdf:` children as structure.
fn validate_qualifier_namespace(namespace: Namespace) -> Result<(), AnnotationError> {
    let invalid = |message: String| AnnotationError::InvalidNamespace { namespace, message };
    if namespace.1.is_empty() {
        return Err(invalid("the namespace URL is empty".to_string()));
    }
    if namespace.1 == URL_RDF {
        return Err(invalid(
            "the RDF namespace is the structure of an annotation, not a qualifier vocabulary"
                .to_string(),
        ));
    }
    let result = if namespace.0.is_empty() {
        biodivine_lib_xml_dom::Namespace::without_prefix(namespace.1)
    } else {
        biodivine_lib_xml_dom::Namespace::prefixed(namespace.1, namespace.0)
    };
    result.map_err(|error| invalid(error.to_string()))?;
    Ok(())
}

/// Adds one resource to one qualifier statement of the element of an object.
///
/// The qualifier element is reused when the object already has one with the same
/// namespace URL and local name (the resource is appended to its `rdf:Bag`, creating the
/// `rdf:Bag` when the qualifier holds its resources in another shape), and the
/// `annotation` / `rdf:RDF` / `rdf:Description` chain is created when it is missing.
/// The `rdf:Description` is linked to the object by `rdf:about="#metaid"`; an object
/// without a `metaid` gets a fresh one (the first `metaid-1`, `metaid-2`, ... not used
/// anywhere in the document), so the link always has a target.
///
/// Adding a resource the qualifier already holds is a no-op: the statement is not
/// duplicated.
///
/// # Errors
///
/// Returns [`AnnotationError`] for an empty resource, for a namespace / qualifier
/// that is not a usable XML name, or for the RDF namespace (which is the structure
/// of an annotation, not a qualifier vocabulary), before writing anything: a refused
/// add leaves the document unchanged and generates no `metaid`.
pub fn add_qualifier_statement(
    element: &XmlElement,
    namespace: Namespace,
    qualifier: &str,
    resource: &str,
) -> Result<(), AnnotationError> {
    if resource.trim().is_empty() {
        return Err(AnnotationError::EmptyResource);
    }
    validate_qualifier_namespace(namespace)?;
    qualified_name(namespace, qualifier).map_err(|message| {
        if qualifier.is_empty() {
            AnnotationError::InvalidQualifier {
                qualifier: qualifier.to_string(),
                message: "the qualifier is empty".to_string(),
            }
        } else {
            AnnotationError::InvalidQualifier {
                qualifier: qualifier.to_string(),
                message,
            }
        }
    })?;
    let metaid = match metaid_of(element).and_then(|value| MetaId::try_from(value.as_str()).ok()) {
        Some(metaid) => metaid.as_str().to_string(),
        None => {
            let generated = generate_metaid(element);
            set_metaid_attribute(element, &generated);
            generated
        }
    };
    add_to_element(element, &metaid, namespace, qualifier, resource);
    Ok(())
}

/// Removes one resource from one qualifier statement of the element of an object.
///
/// Returns `true` when a resource was removed. The `rdf:Bag`, the qualifier element,
/// the `rdf:Description`, the `rdf:RDF` and the `<annotation>` are pruned when the
/// removal empties them, so removing the last statement of an object removes its
/// `<annotation>` entirely. Removing a resource that is not there changes nothing and
/// returns `false`. The `metaid` is never removed: other objects may point at it.
///
/// Matching is by namespace URL and qualifier local name only: a remove has no
/// prefix to write, as a read has none to record.
pub fn remove_qualifier_statement(
    element: &XmlElement,
    namespace_url: &str,
    qualifier: &str,
    resource: &str,
) -> bool {
    remove_from_element(
        element,
        metaid_of(element).as_deref(),
        namespace_url,
        qualifier,
        Some(resource),
    )
}

/// Removes every resource of one qualifier statement of the element of an object, pruning the emptied
/// containers the same way [`remove_qualifier_statement`] does.
///
/// Returns `true` when at least one qualifier element was removed.
pub fn remove_qualifier(element: &XmlElement, namespace_url: &str, qualifier: &str) -> bool {
    remove_from_element(
        element,
        metaid_of(element).as_deref(),
        namespace_url,
        qualifier,
        None,
    )
}

/// The `identifiers.org` URL of a resource, when the resource is written in one of the
/// forms `identifiers.org` indexes, and `None` otherwise.
///
/// The forms mapped are the ones MIRIAM annotations carry:
///
/// * `urn:miriam:<prefix>:<local>` becomes `https://identifiers.org/<prefix>:<local>`
///   (`urn:miriam:pubmed:19233211` becomes `https://identifiers.org/pubmed:19233211`);
/// * an OBO Foundry PURL, `http://purl.obolibrary.org/obo/<PREFIX>_<local>` (or its
///   `https:` spelling), becomes `https://identifiers.org/<PREFIX>:<local>`
///   (`.../obo/CHEBI_15393` becomes `https://identifiers.org/CHEBI:15393`).
///
/// An `identifiers.org` URL is returned unchanged, so the mapping is idempotent. Every
/// other resource (a `urn:casq:` identifier, a plain `http:` URL, ...) is `None`: the
/// mapping is syntactic, and a resource this function does not recognize is left for
/// the caller to display as written.
pub fn identifiers_org_url(resource: &str) -> Option<String> {
    if resource.starts_with("https://identifiers.org/")
        || resource.starts_with("http://identifiers.org/")
    {
        return Some(resource.to_string());
    }
    if let Some(rest) = resource.strip_prefix("urn:miriam:") {
        let (prefix, local) = rest.split_once(':')?;
        if prefix.is_empty() || local.is_empty() {
            return None;
        }
        return Some(format!("https://identifiers.org/{rest}"));
    }
    for scheme in [
        "http://purl.obolibrary.org/obo/",
        "https://purl.obolibrary.org/obo/",
    ] {
        if let Some(rest) = resource.strip_prefix(scheme) {
            let (prefix, local) = rest.split_once('_')?;
            if prefix.is_empty() || local.is_empty() {
                return None;
            }
            return Some(format!("https://identifiers.org/{prefix}:{local}"));
        }
    }
    None
}

/// The `metaid` attribute of `element`, when it carries one.
fn metaid_of(element: &XmlElement) -> Option<String> {
    element.get_attribute("metaid")
}

/// Sets the unqualified `metaid` attribute of `element` to `metaid`.
fn set_metaid_attribute(element: &XmlElement, metaid: &str) {
    let name = biodivine_lib_xml_dom::QualifiedName::without_namespace("metaid")
        .expect("`metaid` is a valid XML name");
    element.element().set_attribute(name, metaid);
}

/// A fresh `metaid` for `element`: the first `metaid-1`, `metaid-2`, ... that no element
/// of the document uses.
fn generate_metaid(element: &XmlElement) -> String {
    let mut taken: Vec<XmlElement> = Vec::new();
    if let Some(root) = element.document_root() {
        taken.push(root.clone());
        taken.extend(root.recursive_child_elements());
    }
    let used: Vec<String> = taken
        .iter()
        .filter_map(|it| it.get_attribute("metaid"))
        .collect();
    let mut number = 1;
    loop {
        let candidate = format!("metaid-{number}");
        if !used.iter().any(|it| it == &candidate) {
            return candidate;
        }
        number += 1;
    }
}

/// The `<annotation>` children of `element` that hold RDF: their `rdf:Description`
/// children, filtered to the ones describing `metaid` (all of them, when `metaid` is
/// `None`).
fn descriptions(element: &XmlElement, metaid: Option<&str>) -> Vec<XmlElement> {
    let mut result = Vec::new();
    for child in element.child_elements() {
        if child.tag_name() != "annotation"
            || !is_core_namespace(&child.namespace_url()) && !child.namespace_url().is_empty()
        {
            continue;
        }
        for rdf in child.child_elements() {
            if !is_rdf(&rdf, "RDF") {
                continue;
            }
            for description in rdf.child_elements() {
                if !is_rdf(&description, "Description") {
                    continue;
                }
                if let Some(metaid) = metaid {
                    match rdf_attr(&description, "about") {
                        Some(about) if about_matches(&about, metaid) => result.push(description),
                        _ => {}
                    }
                } else {
                    result.push(description);
                }
            }
        }
    }
    result
}

/// Whether `about` names `metaid`: `#metaid`, `metaid` itself, or a URI ending in
/// `#metaid`.
fn about_matches(about: &str, metaid: &str) -> bool {
    about == metaid || about.ends_with(&format!("#{metaid}"))
}

/// Whether `element` is `local` in the RDF namespace.
fn is_rdf(element: &XmlElement, local: &str) -> bool {
    element.namespace_url() == URL_RDF && element.tag_name() == local
}

/// Whether `element` is an RDF container (`rdf:Bag`, `rdf:Seq` or `rdf:Alt`).
fn is_rdf_container(element: &XmlElement) -> bool {
    is_rdf(element, "Bag") || is_rdf(element, "Seq") || is_rdf(element, "Alt")
}

/// The value of `element`'s attribute with local name `local` in the RDF namespace
/// (an unqualified attribute of that name counts as well); attributes of other
/// namespaces are not the RDF attribute.
fn rdf_attr(element: &XmlElement, local: &str) -> Option<String> {
    element
        .element()
        .attributes_with_local_name(local)
        .into_iter()
        .find(|(name, _)| {
            name.namespace()
                .is_none_or(|namespace| namespace.uri() == URL_RDF)
        })
        .map(|(_, value)| value.as_str().to_string())
}

/// The resources a qualifier element holds, in document order.
fn qualifier_resources(qualifier: &XmlElement) -> Vec<String> {
    let mut resources = Vec::new();
    if let Some(resource) = rdf_attr(qualifier, "resource") {
        resources.push(resource);
    }
    for child in qualifier.child_elements() {
        if is_rdf(&child, "li") {
            if let Some(resource) = rdf_attr(&child, "resource") {
                resources.push(resource);
            }
        } else if is_rdf_container(&child) {
            for entry in child.child_elements() {
                if is_rdf(&entry, "li") {
                    if let Some(resource) = rdf_attr(&entry, "resource") {
                        resources.push(resource);
                    }
                }
            }
        }
    }
    resources
}

/// The first `<annotation>` child of `element`, created when it has none.
fn annotation_child(element: &XmlElement) -> XmlElement {
    for child in element.child_elements() {
        if child.tag_name() == "annotation"
            && (is_core_namespace(&child.namespace_url()) || child.namespace_url().is_empty())
        {
            return child;
        }
    }
    let created = XmlElement::new_qualified(element.document(), "annotation", NS_SBML_CORE);
    element.element().append_child(created.element().node());
    created
}

/// The first `rdf:RDF` child of `annotation`, created when it has none.
fn rdf_child(annotation: &XmlElement) -> XmlElement {
    for child in annotation.child_elements() {
        if is_rdf(&child, "RDF") {
            return child;
        }
    }
    let created = XmlElement::new_qualified_undeclared(annotation.document(), "RDF", NS_RDF);
    annotation.element().append_child(created.element().node());
    ensure_namespace(&created, NS_RDF);
    created
}

/// A new, detached element of `local` in `namespace`, without a namespace declaration:
/// the declaration comes from [`ensure_namespace`] once the element is in the tree.
fn new_element(document: &crate::xml::Document, local: &str, namespace: Namespace) -> XmlElement {
    XmlElement::new_qualified_undeclared(document.clone(), local, namespace)
}

/// Declares `namespace` on `element` when it is not already in scope above it.
fn ensure_namespace(element: &XmlElement, namespace: Namespace) {
    if let Some(namespace) = to_xml_namespace(namespace) {
        element.ensure_namespace(&namespace);
    }
}

/// Sets an attribute of `local` in the RDF namespace on `element`.
fn set_rdf_attribute(element: &XmlElement, local: &str, value: &str) {
    let name = qualified_name(NS_RDF, local).expect("an RDF attribute name is valid");
    element.element().set_attribute(name, value);
}

/// Removes the RDF-namespaced attribute of `local` from `element`, when it has one.
fn remove_rdf_attribute(element: &XmlElement, local: &str) {
    if let Ok(name) = qualified_name(NS_RDF, local) {
        element.element().remove_attribute(&name);
    }
}

/// Appends a detached `child` to `parent`.
fn append(parent: &XmlElement, child: &XmlElement) {
    parent.element().append_child(child.element().node());
}

/// A new `rdf:li` holding `resource`, appended to `parent` with its namespace declared.
fn append_li(parent: &XmlElement, resource: &str) {
    let document = parent.document();
    let li = new_element(&document, "li", NS_RDF);
    set_rdf_attribute(&li, "resource", resource);
    append(parent, &li);
    ensure_namespace(&li, NS_RDF);
}

/// Adds `resource` to an existing qualifier element, reusing its container when it has
/// one and converting the single-`rdf:resource` form to an `rdf:Bag` when it does not.
fn add_resource_to_qualifier(qualifier: &XmlElement, namespace: Namespace, resource: &str) {
    if rdf_attr(qualifier, "resource").as_deref() == Some(resource) {
        return;
    }
    let children = qualifier.child_elements();
    if let Some(container) = children.iter().find(|it| is_rdf_container(it)) {
        let present = container.child_elements().into_iter().any(|entry| {
            is_rdf(&entry, "li") && rdf_attr(&entry, "resource").as_deref() == Some(resource)
        });
        if !present {
            append_li(container, resource);
        }
        return;
    }
    if children.iter().any(|it| is_rdf(it, "li")) {
        let present = children.iter().any(|entry| {
            is_rdf(entry, "li") && rdf_attr(entry, "resource").as_deref() == Some(resource)
        });
        if !present {
            append_li(qualifier, resource);
        }
        return;
    }
    if let Some(existing) = rdf_attr(qualifier, "resource") {
        // The single-resource form: move it into an `rdf:Bag` and add the new resource
        // next to it, so the qualifier keeps one shape for its resources.
        let document = qualifier.document();
        let bag = new_element(&document, "Bag", NS_RDF);
        append(&bag, &new_li(&document, &existing));
        append(qualifier, &bag);
        remove_rdf_attribute(qualifier, "resource");
        ensure_namespace(&bag, NS_RDF);
        append_li(&bag, resource);
        return;
    }
    // An empty qualifier element: give it an `rdf:Bag` with the one resource.
    let document = qualifier.document();
    let bag = new_element(&document, "Bag", NS_RDF);
    append(&bag, &new_li(&document, resource));
    append(qualifier, &bag);
    ensure_namespace(qualifier, namespace);
    ensure_namespace(&bag, NS_RDF);
}

/// A new, detached `rdf:li` holding `resource`.
fn new_li(document: &crate::xml::Document, resource: &str) -> XmlElement {
    let li = new_element(document, "li", NS_RDF);
    set_rdf_attribute(&li, "resource", resource);
    li
}

/// The write half of [`add_qualifier_statement`]: the metaid is already ensured.
fn add_to_element(
    element: &XmlElement,
    metaid: &str,
    namespace: Namespace,
    qualifier: &str,
    resource: &str,
) {
    if let Some(description) = descriptions(element, Some(metaid)).into_iter().next() {
        if let Some(existing) = description
            .child_elements()
            .into_iter()
            .find(|it| it.namespace_url() == namespace.1 && it.tag_name() == qualifier)
        {
            add_resource_to_qualifier(&existing, namespace, resource);
            return;
        }
        // No qualifier of this pair yet: create it under the matching description.
        let document = element.document();
        let qualifier_element = new_element(&document, qualifier, namespace);
        let bag = new_element(&document, "Bag", NS_RDF);
        append(&bag, &new_li(&document, resource));
        append(&qualifier_element, &bag);
        append(&description, &qualifier_element);
        ensure_namespace(&qualifier_element, namespace);
        ensure_namespace(&bag, NS_RDF);
        ensure_namespace(&bag.child_elements()[0], NS_RDF);
        return;
    }
    // No description for this object yet: build the whole chain.
    let annotation = annotation_child(element);
    let rdf = rdf_child(&annotation);
    let document = element.document();
    let description = new_element(&document, "Description", NS_RDF);
    set_rdf_attribute(&description, "about", &format!("#{metaid}"));
    let qualifier_element = new_element(&document, qualifier, namespace);
    let bag = new_element(&document, "Bag", NS_RDF);
    append(&bag, &new_li(&document, resource));
    append(&qualifier_element, &bag);
    append(&description, &qualifier_element);
    append(&rdf, &description);
    ensure_namespace(&description, NS_RDF);
    ensure_namespace(&qualifier_element, namespace);
    ensure_namespace(&bag, NS_RDF);
    ensure_namespace(&bag.child_elements()[0], NS_RDF);
}

/// Removes one resource (when `resource` is `Some`) or every resource of one qualifier
/// (when it is `None`) from the descriptions of `element` for `metaid`, pruning the
/// emptied containers. Returns whether anything was removed.
fn remove_from_element(
    element: &XmlElement,
    metaid: Option<&str>,
    namespace_url: &str,
    qualifier: &str,
    resource: Option<&str>,
) -> bool {
    let mut changed = false;
    for description in descriptions(element, metaid) {
        let matching: Vec<XmlElement> = description
            .child_elements()
            .into_iter()
            .filter(|it| it.namespace_url() == namespace_url && it.tag_name() == qualifier)
            .collect();
        // Pruning is per description: only a description this call actually removed
        // from may be pruned, so a pre-existing empty description elsewhere in the
        // annotation is left alone.
        let mut touched = false;
        for qualifier_element in &matching {
            let removed = match resource {
                Some(resource) => remove_resource(qualifier_element, resource),
                None => {
                    qualifier_element.element().detach();
                    true
                }
            };
            if removed {
                changed = true;
                touched = true;
                if resource.is_some() && is_qualifier_empty(qualifier_element) {
                    qualifier_element.element().detach();
                }
            }
        }
        if touched {
            prune_empty_description(&description);
        }
    }
    changed
}

/// Removes one `resource` from a qualifier element, in every shape the qualifier can
/// hold it in. Returns whether the resource was there.
fn remove_resource(qualifier: &XmlElement, resource: &str) -> bool {
    let mut changed = false;
    if rdf_attr(qualifier, "resource").as_deref() == Some(resource) {
        remove_rdf_attribute(qualifier, "resource");
        changed = true;
    }
    for child in qualifier.child_elements() {
        if is_rdf(&child, "li") {
            if rdf_attr(&child, "resource").as_deref() == Some(resource) {
                child.element().detach();
                changed = true;
            }
        } else if is_rdf_container(&child) {
            let mut removed_here = false;
            for entry in child.child_elements() {
                if is_rdf(&entry, "li") && rdf_attr(&entry, "resource").as_deref() == Some(resource)
                {
                    entry.element().detach();
                    removed_here = true;
                }
            }
            if removed_here {
                changed = true;
                if child.child_elements().is_empty() {
                    child.element().detach();
                }
            }
        }
    }
    changed
}

/// Whether a qualifier element holds no resource any more: no child elements, no
/// `rdf:resource` attribute and no text.
fn is_qualifier_empty(qualifier: &XmlElement) -> bool {
    qualifier.child_elements().is_empty()
        && rdf_attr(qualifier, "resource").is_none()
        && qualifier.text_content().trim().is_empty()
}

/// Detaches a `description` that has no children left, and with it an `rdf:RDF` or an
/// `<annotation>` that has no children left.
fn prune_empty_description(description: &XmlElement) {
    if !description.child_elements().is_empty() {
        return;
    }
    let Some(rdf) = description.parent() else {
        return;
    };
    description.element().detach();
    if rdf.child_elements().is_empty() {
        let Some(annotation) = rdf.parent() else {
            return;
        };
        rdf.element().detach();
        if annotation.child_elements().is_empty() {
            annotation.element().detach();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::SBase;
    use crate::xml::{OptionalXmlChild, OptionalXmlProperty, XmlWrapper};
    use crate::{Sbml, NS_BQMODEL, URL_BQBIOL};

    const DOCUMENT: &str = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <listOfCompartments>
      <compartment id="c" constant="true" metaid="meta_c"/>
    </listOfCompartments>
    <listOfSpecies>
      <species id="s" compartment="c" initialAmount="1" metaid="meta_s"
               hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true"/>
    </listOfSpecies>
  </model>
</sbml>"#;

    fn document() -> Sbml {
        Sbml::read_str(DOCUMENT).expect("the test document is well-formed XML")
    }

    fn species(document: &Sbml) -> crate::core::Species {
        document
            .model()
            .get()
            .expect("a model")
            .species()
            .get()
            .expect("a species list")
            .get(0)
    }

    fn compartment(document: &Sbml) -> crate::core::Compartment {
        document
            .model()
            .get()
            .expect("a model")
            .compartments()
            .get()
            .expect("a compartment list")
            .get(0)
    }

    /// An object with no `<annotation>` has no statements.
    #[test]
    fn an_object_without_an_annotation_has_no_statements() {
        let document = document();
        assert!(qualifier_statements(species(&document).xml_element()).is_empty());
        assert!(!remove_qualifier_statement(
            species(&document).xml_element(),
            URL_BQBIOL,
            "is",
            "urn:miriam:chebi:CHEBI:15393"
        ));
    }

    /// Repeated qualifier elements merge, `rdf:li` entries of one `rdf:Bag` keep their
    /// order, and a `rdf:Description` for another `metaid` is not this object's.
    #[test]
    fn statements_merge_repeated_qualifiers_and_ignore_other_descriptions() {
        let document = Sbml::read_str(
            r##"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <listOfSpecies>
      <species id="s" compartment="c" initialAmount="1" metaid="meta_s"
               hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true">
        <annotation>
          <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
                   xmlns:bqbiol="http://biomodels.net/biology-qualifiers/">
            <rdf:Description rdf:about="#meta_s">
              <bqbiol:is>
                <rdf:Bag>
                  <rdf:li rdf:resource="urn:miriam:chebi:CHEBI:15393"/>
                  <rdf:li rdf:resource="urn:miriam:chebi:CHEBI:15394"/>
                </rdf:Bag>
              </bqbiol:is>
              <bqbiol:isDescribedBy>
                <rdf:Bag>
                  <rdf:li rdf:resource="urn:miriam:pubmed:19233211"/>
                </rdf:Bag>
              </bqbiol:isDescribedBy>
              <bqbiol:is>
                <rdf:Bag>
                  <rdf:li rdf:resource="urn:miriam:chebi:CHEBI:15395"/>
                </rdf:Bag>
              </bqbiol:is>
            </rdf:Description>
            <rdf:Description rdf:about="#someone_else">
              <bqbiol:is>
                <rdf:Bag>
                  <rdf:li rdf:resource="urn:miriam:chebi:CHEBI:99999"/>
                </rdf:Bag>
              </bqbiol:is>
            </rdf:Description>
          </rdf:RDF>
        </annotation>
      </species>
    </listOfSpecies>
  </model>
</sbml>"##,
        )
        .expect("the test document is well-formed XML");
        let statements = qualifier_statements(species(&document).xml_element());
        assert_eq!(statements.len(), 2);
        assert_eq!(statements[0].namespace, URL_BQBIOL);
        assert_eq!(statements[0].qualifier, "is");
        assert_eq!(
            statements[0].resources,
            [
                "urn:miriam:chebi:CHEBI:15393",
                "urn:miriam:chebi:CHEBI:15394",
                "urn:miriam:chebi:CHEBI:15395"
            ]
        );
        assert_eq!(statements[1].qualifier, "isDescribedBy");
        assert_eq!(statements[1].resources, ["urn:miriam:pubmed:19233211"]);
    }

    /// A `rdf:about` that is a URI ending in `#metaid` names the object, and the
    /// qualifier of a document that binds the namespaces under other prefixes is read
    /// the same way.
    #[test]
    fn statements_are_read_by_expanded_name_and_uri_about() {
        let document = Sbml::read_str(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <listOfSpecies>
      <species id="s" compartment="c" initialAmount="1" metaid="meta_s"
               hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true">
        <annotation>
          <r:RDF xmlns:r="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
                 xmlns:bio="http://biomodels.net/biology-qualifiers/">
            <r:Description r:about="http://example.org/model#meta_s">
              <bio:is><r:Bag><r:li r:resource="urn:miriam:chebi:CHEBI:15393"/></r:Bag></bio:is>
            </r:Description>
          </r:RDF>
        </annotation>
      </species>
    </listOfSpecies>
  </model>
</sbml>"#,
        )
        .expect("the test document is well-formed XML");
        let statements = qualifier_statements(species(&document).xml_element());
        assert_eq!(statements.len(), 1);
        assert_eq!(statements[0].resources, ["urn:miriam:chebi:CHEBI:15393"]);
    }

    /// Adding to an object with a `metaid` builds the whole chain linked to it, and a
    /// second add reuses the qualifier element instead of duplicating it.
    #[test]
    fn add_builds_the_chain_and_reuses_the_qualifier() {
        let document = document();
        let species = species(&document);
        add_qualifier_statement(
            species.xml_element(),
            NS_BQBIOL,
            "is",
            "urn:miriam:chebi:CHEBI:15393",
        )
        .expect("the add is valid");
        let xml = document.to_xml_string().expect("the document serializes");
        assert!(xml.contains(r##"rdf:about="#meta_s""##), "{xml}");
        assert!(xml.contains("<bqbiol:is"), "{xml}");
        assert!(xml.contains(r#"xmlns:bqbiol="http://biomodels.net/biology-qualifiers/""#));

        // The duplicate is a no-op, and the second resource joins the same Bag.
        add_qualifier_statement(
            species.xml_element(),
            NS_BQBIOL,
            "is",
            "urn:miriam:chebi:CHEBI:15393",
        )
        .expect("the duplicate add is valid");
        add_qualifier_statement(
            species.xml_element(),
            NS_BQBIOL,
            "is",
            "urn:miriam:chebi:CHEBI:15394",
        )
        .expect("the second add is valid");
        let statements = qualifier_statements(species.xml_element());
        assert_eq!(statements.len(), 1);
        assert_eq!(
            statements[0].resources,
            [
                "urn:miriam:chebi:CHEBI:15393",
                "urn:miriam:chebi:CHEBI:15394"
            ]
        );
        assert_eq!(
            document
                .to_xml_string()
                .expect("the document serializes")
                .matches("<bqbiol:is")
                .count(),
            1,
            "one qualifier element holds both resources"
        );
        assert!(document
            .validate()
            .expect("the document validates")
            .is_empty());
    }

    /// An object without a `metaid` gets one, and the `rdf:Description` points at it.
    #[test]
    fn add_generates_a_metaid_when_the_object_has_none() {
        let document = Sbml::read_str(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <listOfCompartments><compartment id="c" constant="true" metaid="metaid-1"/></listOfCompartments>
    <listOfSpecies>
      <species id="s" compartment="c" initialAmount="1"
               hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true"/>
    </listOfSpecies>
  </model>
</sbml>"#,
        )
        .expect("the test document is well-formed XML");
        let species = species(&document);
        assert!(species.meta_id().get().is_none());
        add_qualifier_statement(
            species.xml_element(),
            NS_BQBIOL,
            "is",
            "urn:miriam:chebi:CHEBI:15393",
        )
        .expect("the add is valid");
        // `metaid-1` is taken by the compartment, so the species gets the next one.
        assert_eq!(
            species.meta_id().get().map(|it| it.as_str().to_string()),
            Some("metaid-2".to_string())
        );
        let xml = document.to_xml_string().expect("the document serializes");
        assert!(xml.contains(r##"rdf:about="#metaid-2""##), "{xml}");
        assert_eq!(qualifier_statements(species.xml_element()).len(), 1);
    }

    /// Adding a qualifier the object already has in the single-`rdf:resource` form
    /// moves that resource into an `rdf:Bag` instead of dropping it.
    #[test]
    fn add_converts_the_single_resource_form_to_a_bag() {
        let document = Sbml::read_str(
            r##"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <listOfSpecies>
      <species id="s" compartment="c" initialAmount="1" metaid="meta_s"
               hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true">
        <annotation>
          <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
                   xmlns:bqbiol="http://biomodels.net/biology-qualifiers/">
            <rdf:Description rdf:about="#meta_s">
              <bqbiol:is rdf:resource="urn:miriam:chebi:CHEBI:15393"/>
            </rdf:Description>
          </rdf:RDF>
        </annotation>
      </species>
    </listOfSpecies>
  </model>
</sbml>"##,
        )
        .expect("the test document is well-formed XML");
        let species = species(&document);
        assert_eq!(
            qualifier_statements(species.xml_element())[0].resources,
            ["urn:miriam:chebi:CHEBI:15393"]
        );
        add_qualifier_statement(
            species.xml_element(),
            NS_BQBIOL,
            "is",
            "urn:miriam:chebi:CHEBI:15394",
        )
        .expect("the add is valid");
        assert_eq!(
            qualifier_statements(species.xml_element())[0].resources,
            [
                "urn:miriam:chebi:CHEBI:15393",
                "urn:miriam:chebi:CHEBI:15394"
            ]
        );
    }

    /// Removing one resource keeps the others; removing the last one prunes the
    /// `rdf:Bag`, the qualifier, the description, the `rdf:RDF` and the annotation.
    #[test]
    fn remove_prunes_the_emptied_containers() {
        let document = document();
        let species = species(&document);
        add_qualifier_statement(
            species.xml_element(),
            NS_BQBIOL,
            "is",
            "urn:miriam:chebi:CHEBI:15393",
        )
        .expect("the first add is valid");
        add_qualifier_statement(
            species.xml_element(),
            NS_BQBIOL,
            "is",
            "urn:miriam:chebi:CHEBI:15394",
        )
        .expect("the second add is valid");
        add_qualifier_statement(
            species.xml_element(),
            NS_BQMODEL,
            "isDescribedBy",
            "urn:miriam:pubmed:19233211",
        )
        .expect("the third add is valid");

        assert!(remove_qualifier_statement(
            species.xml_element(),
            URL_BQBIOL,
            "is",
            "urn:miriam:chebi:CHEBI:15393"
        ));
        let statements = qualifier_statements(species.xml_element());
        assert_eq!(statements.len(), 2);
        assert_eq!(statements[0].resources, ["urn:miriam:chebi:CHEBI:15394"]);

        // Removing what is not there changes nothing.
        let before = document.to_xml_string().expect("the document serializes");
        assert!(!remove_qualifier_statement(
            species.xml_element(),
            URL_BQBIOL,
            "is",
            "urn:miriam:chebi:CHEBI:15393"
        ));
        assert_eq!(
            before,
            document.to_xml_string().expect("the document serializes")
        );

        assert!(remove_qualifier_statement(
            species.xml_element(),
            URL_BQBIOL,
            "is",
            "urn:miriam:chebi:CHEBI:15394"
        ));
        assert!(remove_qualifier_statement(
            species.xml_element(),
            URL_BQMODEL,
            "isDescribedBy",
            "urn:miriam:pubmed:19233211"
        ));
        assert!(qualifier_statements(species.xml_element()).is_empty());
        assert!(
            !species.annotation().is_set(),
            "the empty annotation is pruned"
        );
        // The metaid stays: other objects may point at it.
        assert_eq!(
            species.meta_id().get().map(|it| it.as_str().to_string()),
            Some("meta_s".to_string())
        );
        assert!(document
            .validate()
            .expect("the document validates")
            .is_empty());
    }

    /// `remove_qualifier` drops every resource of one qualifier and leaves the others.
    #[test]
    fn remove_qualifier_drops_the_whole_qualifier() {
        let document = document();
        let species = species(&document);
        add_qualifier_statement(
            species.xml_element(),
            NS_BQBIOL,
            "is",
            "urn:miriam:chebi:CHEBI:15393",
        )
        .expect("the first add is valid");
        add_qualifier_statement(
            species.xml_element(),
            NS_BQBIOL,
            "is",
            "urn:miriam:chebi:CHEBI:15394",
        )
        .expect("the second add is valid");
        add_qualifier_statement(
            species.xml_element(),
            NS_BQMODEL,
            "isDescribedBy",
            "urn:miriam:pubmed:19233211",
        )
        .expect("the third add is valid");
        assert!(remove_qualifier(species.xml_element(), URL_BQBIOL, "is"));
        let statements = qualifier_statements(species.xml_element());
        assert_eq!(statements.len(), 1);
        assert_eq!(statements[0].qualifier, "isDescribedBy");
        assert!(!remove_qualifier(species.xml_element(), URL_BQBIOL, "is"));
    }

    /// A refused add (empty resource, unusable qualifier) writes nothing.
    #[test]
    fn a_refused_add_leaves_the_document_unchanged() {
        let document = document();
        let species = species(&document);
        let before = document.to_xml_string().expect("the document serializes");
        assert_eq!(
            add_qualifier_statement(species.xml_element(), NS_BQBIOL, "is", "  "),
            Err(AnnotationError::EmptyResource)
        );
        assert!(matches!(
            add_qualifier_statement(
                species.xml_element(),
                NS_BQBIOL,
                "not:a:name",
                "urn:miriam:x:1"
            ),
            Err(AnnotationError::InvalidQualifier { .. })
        ));
        assert_eq!(
            before,
            document.to_xml_string().expect("the document serializes")
        );
        assert!(species.meta_id().get().is_some(), "no metaid was generated");
    }

    /// A namespace pair with an invalid or reserved prefix is refused with
    /// `AnnotationError::InvalidNamespace`, not a panic: the validation goes through
    /// the `Namespace` constructors, whose `Result` names the problem. The document
    /// is unchanged and no `metaid` is generated, because the namespace is checked
    /// before the `metaid` handling writes anything.
    #[test]
    fn an_invalid_namespace_prefix_is_refused_without_a_write() {
        let document = Sbml::read_str(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
    <listOfSpecies>
      <species id="s" compartment="c" initialAmount="1"
               hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true"/>
    </listOfSpecies>
  </model>
</sbml>"#,
        )
        .expect("the test document is well-formed XML");
        let species = species(&document);
        let before = document.to_xml_string().expect("the document serializes");
        for namespace in [
            ("bad prefix", URL_BQBIOL),
            ("1bad", URL_BQBIOL),
            ("bad:prefix", URL_BQBIOL),
            ("xmlns", URL_BQBIOL),
            ("xml", "http://example.org/not-the-xml-namespace"),
            ("", ""),
        ] {
            assert!(
                matches!(
                    add_qualifier_statement(
                        species.xml_element(),
                        namespace,
                        "is",
                        "urn:miriam:chebi:CHEBI:15393"
                    ),
                    Err(AnnotationError::InvalidNamespace { .. })
                ),
                "{namespace:?} is refused"
            );
        }
        assert_eq!(
            before,
            document.to_xml_string().expect("the document serializes"),
            "a refused add writes nothing"
        );
        assert!(
            species.meta_id().get().is_none(),
            "a refused add generates no metaid"
        );
    }

    /// The RDF namespace is not a qualifier vocabulary: an add in it is refused,
    /// because `qualifier_statements` skips `rdf:` children as structure and a
    /// written `rdf:is` would be a statement the read half cannot see.
    #[test]
    fn the_rdf_namespace_is_refused_as_a_qualifier_namespace() {
        let document = document();
        let species = species(&document);
        let before = document.to_xml_string().expect("the document serializes");
        assert!(matches!(
            add_qualifier_statement(
                species.xml_element(),
                crate::NS_RDF,
                "is",
                "urn:miriam:chebi:CHEBI:15393"
            ),
            Err(AnnotationError::InvalidNamespace { .. })
        ));
        // The URL is refused whatever prefix it is bound under.
        assert!(matches!(
            add_qualifier_statement(
                species.xml_element(),
                ("bqbiol", crate::URL_RDF),
                "is",
                "urn:miriam:chebi:CHEBI:15393"
            ),
            Err(AnnotationError::InvalidNamespace { .. })
        ));
        assert_eq!(
            before,
            document.to_xml_string().expect("the document serializes")
        );
        assert!(qualifier_statements(species.xml_element()).is_empty());
    }

    /// The `identifiers.org` mapping: MIRIAM URNs and OBO PURLs become
    /// `identifiers.org` URLs, everything else is left alone.
    #[test]
    fn identifiers_org_url_maps_the_miriam_and_obo_forms() {
        assert_eq!(
            identifiers_org_url("urn:miriam:pubmed:19233211").as_deref(),
            Some("https://identifiers.org/pubmed:19233211")
        );
        assert_eq!(
            identifiers_org_url("urn:miriam:chebi:CHEBI:15393").as_deref(),
            Some("https://identifiers.org/chebi:CHEBI:15393")
        );
        assert_eq!(
            identifiers_org_url("http://purl.obolibrary.org/obo/CHEBI_15393").as_deref(),
            Some("https://identifiers.org/CHEBI:15393")
        );
        assert_eq!(
            identifiers_org_url("https://purl.obolibrary.org/obo/GO_0008150").as_deref(),
            Some("https://identifiers.org/GO:0008150")
        );
        assert_eq!(
            identifiers_org_url("https://identifiers.org/pubmed:19233211").as_deref(),
            Some("https://identifiers.org/pubmed:19233211")
        );
        assert_eq!(identifiers_org_url("urn:casq:function:FAS"), None);
        assert_eq!(identifiers_org_url("urn:miriam:pubmed"), None);
        assert_eq!(identifiers_org_url("http://example.org/x"), None);
    }

    /// The fixture models carry real MIRIAM annotations: every statement read from
    /// them is a `bqbiol:` statement with `urn:` resources.
    #[test]
    fn the_fixture_models_read_their_miriam_annotations() {
        let document = Sbml::read_path("test-inputs/model.sbml").expect("the fixture reads");
        let model = document.model().get().expect("a model");
        let statements = qualifier_statements(model.xml_element());
        assert!(!statements.is_empty(), "the model carries annotations");
        assert!(statements.iter().all(|it| it.namespace == URL_BQBIOL));
        assert!(statements
            .iter()
            .flat_map(|it| &it.resources)
            .all(|it| it.starts_with("http://identifiers.org/")));
        // The fixture model declares its species qualitatively.
        let species = model
            .qual_species()
            .get()
            .expect("a qualitative species list");
        let mut total = 0;
        for index in 0..species.len() {
            total += qualifier_statements(species.get(index).xml_element()).len();
        }
        assert!(total > 0, "the species carry annotations");
    }

    /// An add survives a serialization round trip unchanged.
    #[test]
    fn an_added_statement_round_trips() {
        let document = document();
        let compartment = compartment(&document);
        add_qualifier_statement(
            compartment.xml_element(),
            NS_BQMODEL,
            "is",
            "urn:miriam:biomodels.db:BIOMD0000000001",
        )
        .expect("the add is valid");
        let before = qualifier_statements(compartment.xml_element());
        let written = document.to_xml_string().expect("the document serializes");
        let reread = Sbml::read_str(&written).expect("the written document reads back");
        let compartment = reread
            .model()
            .get()
            .expect("a model")
            .compartments()
            .get()
            .expect("a compartment list")
            .get(0);
        assert_eq!(qualifier_statements(compartment.xml_element()), before);
    }

    /// The compartment of the fixture document is reachable through the same API as
    /// the species: the functions take the element of any object, not one class.
    #[test]
    fn the_api_works_on_any_object_element() {
        let document = document();
        let compartment = compartment(&document);
        add_qualifier_statement(
            compartment.xml_element(),
            NS_BQBIOL,
            "isPartOf",
            "urn:miriam:ncbitaxon:9606",
        )
        .expect("the add is valid");
        assert_eq!(
            qualifier_statements(compartment.xml_element())[0].qualifier,
            "isPartOf"
        );
    }

    /// A qualifier holding its resources in an `rdf:Seq` (or directly as `rdf:li`
    /// children) is read, and an add joins the shape it already has instead of
    /// inventing a second container.
    #[test]
    fn statements_read_seq_and_direct_li_shapes_and_add_joins_them() {
        let document = Sbml::read_str(
            r##"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <listOfSpecies>
      <species id="s" compartment="c" initialAmount="1" metaid="meta_s"
               hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true">
        <annotation>
          <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
                   xmlns:bqbiol="http://biomodels.net/biology-qualifiers/">
            <rdf:Description rdf:about="#meta_s">
              <bqbiol:is>
                <rdf:Seq>
                  <rdf:li rdf:resource="urn:miriam:chebi:CHEBI:15393"/>
                </rdf:Seq>
              </bqbiol:is>
              <bqbiol:isDescribedBy>
                <rdf:li rdf:resource="urn:miriam:pubmed:19233211"/>
              </bqbiol:isDescribedBy>
            </rdf:Description>
          </rdf:RDF>
        </annotation>
      </species>
    </listOfSpecies>
  </model>
</sbml>"##,
        )
        .expect("the test document is well-formed XML");
        let species = species(&document);
        let statements = qualifier_statements(species.xml_element());
        assert_eq!(statements.len(), 2);
        assert_eq!(statements[0].resources, ["urn:miriam:chebi:CHEBI:15393"]);
        assert_eq!(statements[1].resources, ["urn:miriam:pubmed:19233211"]);

        add_qualifier_statement(
            species.xml_element(),
            NS_BQBIOL,
            "isDescribedBy",
            "urn:miriam:pubmed:23973961",
        )
        .expect("the add is valid");
        let statements = qualifier_statements(species.xml_element());
        assert_eq!(
            statements[1].resources,
            ["urn:miriam:pubmed:19233211", "urn:miriam:pubmed:23973961"]
        );
        // The direct-`rdf:li` shape is kept: no `rdf:Bag` was invented.
        let xml = document.to_xml_string().expect("the document serializes");
        assert!(xml.contains("<bqbiol:isDescribedBy>"), "{xml}");
        assert!(
            !xml.contains("<bqbiol:isDescribedBy>\n                <rdf:Bag>"),
            "{xml}"
        );
    }

    /// Removing the only resource of a single-`rdf:resource` qualifier prunes the
    /// qualifier element itself, and an object without a `metaid` reads and
    /// removes the descriptions its annotation carries.
    #[test]
    fn remove_from_the_single_resource_form_and_without_a_metaid() {
        let document = Sbml::read_str(
            r##"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <listOfSpecies>
      <species id="s" compartment="c" initialAmount="1"
               hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true">
        <annotation>
          <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
                   xmlns:bqbiol="http://biomodels.net/biology-qualifiers/">
            <rdf:Description rdf:about="#whoever">
              <bqbiol:is rdf:resource="urn:miriam:chebi:CHEBI:15393"/>
            </rdf:Description>
          </rdf:RDF>
        </annotation>
      </species>
    </listOfSpecies>
  </model>
</sbml>"##,
        )
        .expect("the test document is well-formed XML");
        let species = species(&document);
        assert_eq!(qualifier_statements(species.xml_element()).len(), 1);
        assert!(remove_qualifier_statement(
            species.xml_element(),
            URL_BQBIOL,
            "is",
            "urn:miriam:chebi:CHEBI:15393"
        ));
        assert!(qualifier_statements(species.xml_element()).is_empty());
        assert!(!species.annotation().is_set());
    }

    /// `qualifier_namespace` maps exactly the three qualifier vocabularies, and a
    /// namespace written with an empty prefix (a default-namespace qualifier) is
    /// usable and readable back.
    #[test]
    fn qualifier_namespace_maps_the_three_vocabularies_and_empty_prefix_writes() {
        assert_eq!(qualifier_namespace(URL_BQBIOL), Some(NS_BQBIOL));
        assert_eq!(qualifier_namespace(crate::URL_BQMODEL), Some(NS_BQMODEL));
        assert_eq!(
            qualifier_namespace(crate::URL_DUBLIN_CORE),
            Some(crate::NS_DUBLIN_CORE)
        );
        assert_eq!(qualifier_namespace(crate::URL_RDF), None);
        assert_eq!(qualifier_namespace("http://example.org/qualifiers/"), None);

        let document = document();
        let species = species(&document);
        add_qualifier_statement(
            species.xml_element(),
            ("", URL_BQBIOL),
            "is",
            "urn:miriam:chebi:CHEBI:15393",
        )
        .expect("an empty prefix writes a default-namespace qualifier");
        assert_eq!(
            qualifier_statements(species.xml_element())[0].resources,
            ["urn:miriam:chebi:CHEBI:15393"]
        );
    }

    /// The `AnnotationError` display names the refusal, for the three variants.
    #[test]
    fn annotation_errors_display_their_refusal() {
        assert!(AnnotationError::EmptyResource
            .to_string()
            .contains("non-empty"));
        assert!(AnnotationError::InvalidNamespace {
            namespace: ("bad prefix", URL_BQBIOL),
            message: "not an NCName".to_string(),
        }
        .to_string()
        .contains("not an NCName"));
        assert!(AnnotationError::InvalidQualifier {
            qualifier: "not:a:name".to_string(),
            message: "bad local name".to_string(),
        }
        .to_string()
        .contains("not:a:name"));
    }

    /// The `identifiers.org` mapping keeps an `http:` `identifiers.org` URL and
    /// refuses malformed `urn:miriam:` / OBO forms.
    #[test]
    fn identifiers_org_url_refuses_malformed_forms() {
        assert_eq!(
            identifiers_org_url("http://identifiers.org/pubmed:19233211").as_deref(),
            Some("http://identifiers.org/pubmed:19233211")
        );
        assert_eq!(identifiers_org_url("urn:miriam::1"), None);
        assert_eq!(identifiers_org_url("urn:miriam:pubmed:"), None);
        assert_eq!(
            identifiers_org_url("http://purl.obolibrary.org/obo/CHEBI"),
            None
        );
        assert_eq!(
            identifiers_org_url("http://purl.obolibrary.org/obo/_15393"),
            None
        );
    }

    /// A qualifier element holding no resource is not a statement: an empty
    /// `<bqbiol:is/>` is not reported, next to a real statement.
    #[test]
    fn an_empty_qualifier_is_not_reported() {
        let document = Sbml::read_str(
            r##"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <listOfSpecies>
      <species id="s" compartment="c" initialAmount="1" metaid="meta_s"
               hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true">
        <annotation>
          <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
                   xmlns:bqbiol="http://biomodels.net/biology-qualifiers/">
            <rdf:Description rdf:about="#meta_s">
              <bqbiol:is/>
              <bqbiol:isDescribedBy>
                <rdf:Bag>
                  <rdf:li rdf:resource="urn:miriam:pubmed:19233211"/>
                </rdf:Bag>
              </bqbiol:isDescribedBy>
            </rdf:Description>
          </rdf:RDF>
        </annotation>
      </species>
    </listOfSpecies>
  </model>
</sbml>"##,
        )
        .expect("the test document is well-formed XML");
        let statements = qualifier_statements(species(&document).xml_element());
        assert_eq!(statements.len(), 1);
        assert_eq!(statements[0].qualifier, "isDescribedBy");
    }

    /// Pruning is per description: removing a resource from one description
    /// prunes that description when it empties, but a pre-existing empty
    /// description of the same object that the removal did not touch stays.
    #[test]
    fn remove_prunes_only_the_description_it_touched() {
        let document = Sbml::read_str(
            r##"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <listOfSpecies>
      <species id="s" compartment="c" initialAmount="1" metaid="meta_s"
               hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true">
        <annotation>
          <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
                   xmlns:bqbiol="http://biomodels.net/biology-qualifiers/">
            <rdf:Description rdf:about="#meta_s">
              <bqbiol:is>
                <rdf:Bag>
                  <rdf:li rdf:resource="urn:miriam:chebi:CHEBI:15393"/>
                </rdf:Bag>
              </bqbiol:is>
            </rdf:Description>
            <rdf:Description rdf:about="#meta_s"/>
          </rdf:RDF>
        </annotation>
      </species>
    </listOfSpecies>
  </model>
</sbml>"##,
        )
        .expect("the test document is well-formed XML");
        let species = species(&document);
        assert!(remove_qualifier_statement(
            species.xml_element(),
            URL_BQBIOL,
            "is",
            "urn:miriam:chebi:CHEBI:15393"
        ));
        let xml = document.to_xml_string().expect("the document serializes");
        assert_eq!(
            xml.matches("<rdf:Description").count(),
            1,
            "the touched description is pruned, the untouched empty one stays: {xml}"
        );
        assert!(species.annotation().is_set());
    }
}
