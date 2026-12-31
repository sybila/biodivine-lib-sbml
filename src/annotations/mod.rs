//! Typed access to the MIRIAM / RDF qualifier statements of an object's `<annotation>`.
//!
//! In practice an `<annotation>` is almost always MIRIAM RDF: an `rdf:RDF` element holding an
//! `rdf:Description` whose `rdf:about` names the annotated object by its `metaid`, and whose
//! children are qualifiers in a vocabulary namespace (`bqbiol:`, `bqmodel:`, `dc:`, ...), each
//! holding an `rdf:Bag` of `rdf:li rdf:resource="..."` entries. The rest of this crate exposes
//! the `<annotation>` element only as raw XML, so every consumer reimplements the RDF walk; this
//! module is that walk, once.
//!
//! The API is four default methods of [`SBase`](crate::core::SBase), next to its
//! `notes` / `annotation` setters: [`crate::core::SBase::qualifier_statements`] lists one
//! [`QualifierStatement`] per `(qualifier namespace, qualifier)` pair, in first-appearance
//! order, with the resources of every qualifier element of that pair in document order.
//! [`crate::core::SBase::add_qualifier_statement`] adds one resource to one qualifier (reusing the
//! qualifier element and its `rdf:Bag` when one exists, creating the `annotation` /
//! `rdf:RDF` / `rdf:Description` chain when it does not, and generating a `metaid` for
//! the object when it has none, so the `rdf:about` link always has something to point
//! at). [`crate::core::SBase::remove_qualifier_statement`] removes one resource and
//! [`crate::core::SBase::remove_qualifier`] removes every resource of one qualifier; both prune the
//! containers they empty (`rdf:li`, `rdf:Bag`, qualifier element, `rdf:Description`,
//! `rdf:RDF`, and finally the `<annotation>` itself) so a removal leaves no empty
//! shells behind.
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
//! use biodivine_lib_sbml::core::SBase;
//! use biodivine_lib_sbml::xml::{OptionalXmlChild, XmlProperty};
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
//! assert!(species.qualifier_statements().is_empty());
//!
//! // The species has no `metaid` yet: the add generates one and links the
//! // `rdf:Description` to it.
//! species.add_qualifier_statement(NS_BQBIOL, "is", "urn:miriam:chebi:CHEBI:15393")?;
//! assert!(species.meta_id().is_set());
//! let statements = species.qualifier_statements();
//! assert_eq!(statements.len(), 1);
//! assert_eq!(statements[0].qualifier, "is");
//! assert_eq!(statements[0].resources, ["urn:miriam:chebi:CHEBI:15393"]);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::fmt;

use crate::constants::namespaces::{qualified_name, Namespace};
use crate::core::MetaId;
use crate::xml::XmlElement;
use crate::{
    NS_BQBIOL, NS_BQMODEL, NS_DUBLIN_CORE, URL_BQBIOL, URL_BQMODEL, URL_DUBLIN_CORE, URL_RDF,
};

mod rdf;

#[cfg(test)]
mod tests;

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

/// Why an [`crate::core::SBase::add_qualifier_statement`] call was refused.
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
pub(crate) fn qualifier_statements_of(element: &XmlElement) -> Vec<QualifierStatement> {
    let metaid = metaid_of(element);
    let mut statements: Vec<QualifierStatement> = Vec::new();
    for description in rdf::descriptions(element, metaid.as_deref()) {
        for qualifier in description.child_elements() {
            // A qualifier is an element of some vocabulary namespace; an `rdf:` child
            // (`rdf:type`, ...) is structure, not a statement.
            if qualifier.namespace_url() == URL_RDF || qualifier.namespace_url().is_empty() {
                continue;
            }
            let namespace = qualifier.namespace_url();
            let local = qualifier.tag_name();
            let resources = rdf::qualifier_resources(&qualifier);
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
/// to [`crate::core::SBase::qualifier_statements`], which skips `rdf:` children as structure.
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
pub(crate) fn add_qualifier_statement_to(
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
    let metaid = ensure_metaid(element);
    rdf::add_to_element(element, &metaid, namespace, qualifier, resource);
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
pub(crate) fn remove_qualifier_statement_from(
    element: &XmlElement,
    namespace_url: &str,
    qualifier: &str,
    resource: &str,
) -> bool {
    rdf::remove_from_element(
        element,
        metaid_of(element).as_deref(),
        namespace_url,
        qualifier,
        Some(resource),
    )
}

/// Removes every resource of one qualifier statement of the element of an object, pruning the emptied
/// containers the same way [`crate::core::SBase::remove_qualifier_statement`] does.
///
/// Returns `true` when at least one qualifier element was removed.
pub(crate) fn remove_qualifier_from(
    element: &XmlElement,
    namespace_url: &str,
    qualifier: &str,
) -> bool {
    rdf::remove_from_element(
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

/// Whether any element of the document already uses `candidate` as its `metaid`.
fn metaid_is_taken(element: &XmlElement, candidate: &str) -> bool {
    let Some(root) = element.document_root() else {
        return false;
    };
    let mut taken = vec![root.clone()];
    taken.extend(root.recursive_child_elements());
    taken
        .iter()
        .any(|it| it.get_attribute("metaid").as_deref() == Some(candidate))
}

/// The `metaid` an add writes to: the object's own when it has a valid one, otherwise
/// the `metaid` adopted from an existing `rdf:Description` of its annotation (see
/// [`ensure_metaid`]).
fn ensure_metaid(element: &XmlElement) -> String {
    if let Some(metaid) = metaid_of(element).and_then(|value| MetaId::try_from(value.as_str()).ok())
    {
        return metaid.as_str().to_string();
    }
    // No usable metaid: reuse the first description of the annotation, when there
    // is one, so statements it already holds stay readable under the new metaid.
    if let Some(description) = rdf::descriptions(element, None).into_iter().next() {
        if let Some(about) = rdf::rdf_attr(&description, "about") {
            let candidate = about
                .strip_prefix('#')
                .map(str::to_string)
                .or_else(|| about.rsplit_once('#').map(|(_, local)| local.to_string()))
                .unwrap_or(about);
            if MetaId::try_from(candidate.as_str()).is_ok() && !metaid_is_taken(element, &candidate)
            {
                set_metaid_attribute(element, &candidate);
                return candidate;
            }
        }
        let generated = generate_metaid(element);
        set_metaid_attribute(element, &generated);
        rdf::set_rdf_attribute(&description, "about", &format!("#{generated}"));
        return generated;
    }
    let generated = generate_metaid(element);
    set_metaid_attribute(element, &generated);
    generated
}
