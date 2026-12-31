//! The RDF walk behind the `annotations` module: the `rdf:RDF` / `rdf:Description`
//! structure of an `<annotation>`, the qualifier elements it holds, and the
//! creation and pruning of that structure. Crate-private: the public entry points
//! are the `SBase` methods in `crate::core::SBase` and the `pub(crate)` helpers
//! of the parent module.

use crate::constants::namespaces::{
    document_core_namespace_for, is_core_namespace, qualified_name, to_xml_namespace, Namespace,
    NS_RDF,
};
use crate::xml::XmlElement;
use crate::URL_RDF;

pub(crate) fn descriptions(element: &XmlElement, metaid: Option<&str>) -> Vec<XmlElement> {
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
pub(crate) fn rdf_attr(element: &XmlElement, local: &str) -> Option<String> {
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
pub(crate) fn qualifier_resources(qualifier: &XmlElement) -> Vec<String> {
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
///
/// A new `<annotation>` is inserted before the first child element that is not a
/// `<notes>`: SBML requires `notes` and `annotation` to come before an object's
/// other children, so appending it last would write an invalid document. The
/// element is created undeclared, in the core namespace of this document, so it
/// carries no redundant namespace declaration of its own.
fn annotation_child(element: &XmlElement) -> XmlElement {
    for child in element.child_elements() {
        if child.tag_name() == "annotation"
            && (is_core_namespace(&child.namespace_url()) || child.namespace_url().is_empty())
        {
            return child;
        }
    }
    let created = XmlElement::new_qualified_undeclared(
        element.document(),
        "annotation",
        document_core_namespace_for(&element.document()),
    );
    match element.child_elements().into_iter().find(|child| {
        !(child.tag_name() == "notes"
            && (is_core_namespace(&child.namespace_url()) || child.namespace_url().is_empty()))
    }) {
        Some(sibling) => element
            .element()
            .insert_before(sibling.element().node(), created.element().node()),
        None => element.element().append_child(created.element().node()),
    }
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
pub(crate) fn set_rdf_attribute(element: &XmlElement, local: &str, value: &str) {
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

/// The write half of [`crate::core::SBase::add_qualifier_statement`]: the metaid is already ensured.
pub(crate) fn add_to_element(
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
pub(crate) fn remove_from_element(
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
