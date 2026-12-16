//! The scan: every site in a model that refers to one identifier.
//!
//! [`references_to`] walks the model in document order - the `<model>` element (or the
//! `<comp:modelDefinition>` it was given) and its descendants, without entering a nested model,
//! whose objects have an `SId` namespace of their own - with the content of `notes` and
//! `annotation` left out, because that content is XML of another vocabulary and an element or an
//! attribute spelled like a model object there is not one (the same reading the validation passes
//! take) - and answers with every place whose value is the identifier:
//!
//!  * the reference attributes of the [table], matched on the local tag name of the
//!    carrying element, its namespace, and the local name and namespace of the attribute, so the
//!    document's prefix bindings do not matter;
//!  * the text of every MathML `ci` element, trimmed, that names the model's object: a formula
//!    refers to an identifier through the text of its `ci` elements, and that is a reference site
//!    like any other - except where a nearer declaration shadows the model's object, which is a
//!    `ci` inside a `lambda` that binds the name as a `bvar` (the `bvar` itself included) and a
//!    `ci` inside a kinetic law that declares a local parameter of that name. The `ci` elements
//!    of a flagged formula are sites too - the flag of the infix text layer is about the text form
//!    of a formula, not about the identity of what it names;
//!  * the `comp` chain references (`idRef`, `portRef`, `unitRef`, `metaIdRef`), wherever in the
//!    document they sit: their value resolves in a *submodel*, which may be the model that was
//!    asked about, so a chain reference that spells the identifier is listed for the caller to
//!    judge. The rename functions list them and never rewrite them.
//!
//! The scope is the one [`resolve`](crate::xml::OptionalSbmlProperty::resolve) uses for a single
//! reference, and the rename shares its predicates (`crate::core::reference`).
//!
//! A declaration is not a reference site: the `id` attribute that *holds* the identifier names
//! the object itself. The rename functions collect the declarations themselves, and the pair
//! [`references_to_metaid`] / [`rename_metaid`](super::rename_metaid) does the same job for
//! `metaid` values, over the whole document (a `metaid` is unique in the document, rule `10307`).
//!
//! The walk compares values as they are written (attribute values exactly, `ci` text trimmed):
//! an identifier never contains whitespace, so a value that differs only by whitespace is a
//! different value, and reporting it as a reference would be a guess.

use biodivine_lib_xml_dom::QualifiedName;

use crate::constants::namespaces::{is_core_namespace, URL_MATHML};
use crate::core::reference::is_model;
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
/// The sites are the reference attributes of the [table] whose value is `sid` -
/// `SId` and unit-identifier references, in every package the table covers - and the `ci`
/// elements of the model's formulas whose trimmed text is `sid` and that no `lambda` or local
/// parameter shadows. The walk covers the model (or the model definition) it is given, not the
/// other models of the document; the `comp` chain references are the exception, listed wherever
/// they sit (see the [module documentation](self)). The declaration of `sid` (the `id` attribute
/// that holds it) is not a site; use the element's own `id` property for that.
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
        &walk_document(model),
        sid,
        &[ReferenceKind::SId, ReferenceKind::UnitSId],
        Scope::Model,
    )
    .into_iter()
    .map(|site| site.into_public(sid))
    .collect()
}

/// Every site of `model` that refers to the `metaid` value `metaid`, in document order.
///
/// The sites are the `metaidRef` attributes of the [table] whose value is `metaid`:
/// the layout glyphs' `layout:metaidRef`, the groups member's `groups:metaIdRef` and the dyn
/// element's `dyn:metaIdRef`. The `comp` chain references are sites too (they are rows of the
/// table); the rename functions do not rewrite them, and the module page of [`super`] states the
/// limitation. A `metaid` is unique in the whole document (rule `10307`), so the walk covers the
/// whole document `model` belongs to, every model definition included.
pub fn references_to_metaid(model: &Model, metaid: &str) -> Vec<ReferenceSite> {
    collect(
        &walk_document(model),
        metaid,
        &[ReferenceKind::MetaId],
        Scope::Document,
    )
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

/// One element of the document walk, and whether it belongs to the model the walk was asked
/// about.
pub(crate) struct Walked {
    /// The element.
    pub(crate) element: XmlElement,
    /// Whether the element is the model itself or one of its descendants outside every nested
    /// model: the elements whose identifiers are in the model's `SId` namespace.
    pub(crate) in_model: bool,
}

/// Which part of the walk a collection reads.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scope {
    /// The model's own elements, plus the `comp` chain references of the whole document.
    Model,
    /// Every element of the document (the `metaid` space).
    Document,
}

/// Every element of the document `model` belongs to, in document order, with the content of
/// `notes` and `annotation` left out, each marked with whether it belongs to `model` (see
/// [`Walked::in_model`]). A detached model is its own document.
pub(crate) fn walk_document(model: &Model) -> Vec<Walked> {
    let model = model.xml_element().clone();
    let mut root = model.clone();
    while let Some(parent) = root.parent() {
        root = parent;
    }
    let mut walked = Vec::new();
    // A work stack, children pushed in reverse so that it pops them in document order.
    let mut pending = vec![(root.clone(), root == model)];
    while let Some((element, in_model)) = pending.pop() {
        for child in element.child_elements().into_iter().rev() {
            if child.is_free_form_payload() {
                continue;
            }
            let child_in_model = if child == model {
                true
            } else if is_model(&child) {
                false
            } else {
                in_model
            };
            pending.push((child, child_in_model));
        }
        walked.push(Walked { element, in_model });
    }
    walked
}

/// Whether a declaration nearer than the model shadows the identifier `name` at the `ci` element
/// `ci`: an enclosing `lambda` that binds `name` as a `bvar`, or an enclosing kinetic law that
/// declares a local parameter `name` (a `localParameter`, or the `parameter` of a Level 2 kinetic
/// law). Such a `ci` names the bound variable or the local parameter, not the model's object.
pub(crate) fn is_shadowed(ci: &XmlElement, name: &str) -> bool {
    let mut current = Some(ci.clone());
    while let Some(element) = current {
        if is_model(&element) {
            return false;
        }
        let tag = element.tag_name();
        let namespace = element.namespace_url();
        if tag == "lambda" && namespace == URL_MATHML {
            let binds = element.child_elements().into_iter().any(|bvar| {
                bvar.tag_name() == "bvar"
                    && bvar
                        .child_elements()
                        .into_iter()
                        .any(|it| it.tag_name() == "ci" && it.interpreted_text() == name)
            });
            if binds {
                return true;
            }
        }
        if tag == "kineticLaw" && is_core_namespace(&namespace) {
            let declares = element.child_elements().into_iter().any(|list| {
                matches!(
                    list.tag_name().as_str(),
                    "listOfLocalParameters" | "listOfParameters"
                ) && list
                    .child_elements()
                    .into_iter()
                    .any(|it| is_local_parameter(&it) && has_id(&it, name))
            });
            if declares {
                return true;
            }
        }
        current = element.parent();
    }
    false
}

/// A local parameter of a kinetic law: a Level 3 `localParameter`, or a `parameter` in the
/// `listOfParameters` of a Level 2 kinetic law. Its identifier is scoped to the kinetic law.
pub(crate) fn is_local_parameter(element: &XmlElement) -> bool {
    if !is_core_namespace(&element.namespace_url()) {
        return false;
    }
    match element.tag_name().as_str() {
        "localParameter" => true,
        "parameter" => element
            .parent()
            .and_then(|list| list.parent())
            .is_some_and(|law| law.tag_name() == "kineticLaw"),
        _ => false,
    }
}

/// Whether the element carries an attribute with the local name `id` whose value is `value`.
fn has_id(element: &XmlElement, value: &str) -> bool {
    element
        .attributes()
        .into_iter()
        .any(|(name, text)| name.local_name_str() == "id" && text.as_str() == value)
}

/// Collects the sites of the walk whose value is `value`: the reference attributes whose kind is
/// in `kinds`, and - for an `SId` collection - the `ci` elements whose trimmed text is `value`
/// and that nothing shadows.
///
/// In the [`Scope::Model`] collection, a site counts when its element belongs to the model, and
/// a `comp` chain reference (a row the rename never rewrites) counts wherever it sits; in the
/// [`Scope::Document`] collection, every element counts. `ci` sites are collected exactly when
/// `kinds` holds [`ReferenceKind::SId`].
pub(crate) fn collect(
    walked: &[Walked],
    value: &str,
    kinds: &[ReferenceKind],
    scope: Scope,
) -> Vec<Site> {
    let math = kinds.contains(&ReferenceKind::SId);
    let mut sites = Vec::new();
    for Walked { element, in_model } in walked {
        let in_scope = scope == Scope::Document || *in_model;
        let is_mathml_ci = element.tag_name() == "ci" && element.namespace_url() == URL_MATHML;
        if math
            && in_scope
            && is_mathml_ci
            && element.interpreted_text() == value
            && !is_shadowed(element, value)
        {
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
            if !entry.carries(element) || !entry.attribute_matches(&name) {
                continue;
            }
            if !kinds.contains(&entry.kind) || !(in_scope || !entry.rewritten) {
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
