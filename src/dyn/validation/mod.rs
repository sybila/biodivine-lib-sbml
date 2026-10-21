//! The rules of the Dynamic Structures package that a table cannot state.
//!
//! Most rules of the package are data: the element tables of `constants::element` state which
//! attributes and children a class permits, `constants::package_rules` states the package-attribute
//! sets, and `constants::package_value_rules` states the data types and value spaces. This module is
//! the rest, and it is a **document pass**: the package's elements are reachable from
//! [`Event::dyn_elements`](crate::core::Event::dyn_elements) and
//! [`Compartment::spatial_components`](crate::core::Compartment::spatial_components), which nothing in
//! the typed walk visits (there is no `CanTypeCheck` implementation under `src/dyn`), so the pass
//! walks the document once and reads the tables for each element it meets.
//!
//! Three kinds of check live here, and each exists for a reason the tables cannot supply:
//!
//!  * **the content model and attribute set of a package element.** The type check applies the
//!    element tables, and it never reaches an element of this package, so this pass runs the type
//!    check over each package element itself (`type_check_problems`). Without that call the rows that
//!    describe a `dyn:` element, and the two attributes rule `dyn-20501` requires, would be inert
//!    data.
//!  * **a condition on two attributes of one element** (`dyn-20302`: exactly one of `dyn:idRef` and
//!    `dyn:metaIdRef`). No per-name table expresses a sum.
//!  * **a reference into the model** (`dyn-20306`, `dyn-20307`, `dyn-20508`), which needs the
//!    identifiers, the `metaid` values and the parameters of the model, so the pass reads them once.
//!
//! The pass reports one issue per element and rule, and it never reports a rule the crate does not
//! check (`crate::dyn` has the two buckets of the package's 50 rules).
use std::collections::{BTreeMap, BTreeSet};

use crate::cancellation::CancellationCheck;
use crate::constants::namespaces::{is_core_namespace, is_package_namespace_of, NS_DYN};
use crate::core::validation::type_check::type_check_problems;
use crate::xml::XmlElement;
use crate::{SbmlIssue, SbmlResult};

/// Report every rule of the package that this pass checks.
pub(crate) fn validate_dyn(
    root: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    if !declares_package(root) {
        return Ok(());
    }
    check_package_declaration(root, issues);

    let model = ModelIndex::of(root);
    walk(root, &model, issues, check)?;
    Ok(())
}

/// Whether the document declares a published namespace of the package on its `<sbml>` element.
///
/// The question is asked of the root's namespace declarations rather than of
/// [`Sbml::declared_package_prefix`](crate::Sbml::declared_package_prefix): that method also needs the
/// `dyn:required` attribute, so a document that declares the package and omits the attribute would
/// answer "not declared" and the rule about the missing attribute would never fire.
fn declares_package(root: &XmlElement) -> bool {
    root.element()
        .namespace_declarations()
        .into_values()
        .flatten()
        .any(|binding| is_package_namespace_of(binding.uri(), NS_DYN.0))
}

/// Whether `element` is an element of the package.
fn is_dyn_element(element: &XmlElement) -> bool {
    element
        .element()
        .namespace()
        .is_some_and(|it| is_package_namespace_of(it.uri(), NS_DYN.0))
}

/// The value of the package-namespaced attribute `name` of `element`, if it has one.
fn dyn_attribute(element: &XmlElement, name: &str) -> Option<String> {
    element
        .attributes()
        .into_iter()
        .find_map(|(attribute, value)| {
            (attribute.local_name_str() == name
                && attribute
                    .namespace()
                    .is_some_and(|it| is_package_namespace_of(it.uri(), NS_DYN.0)))
            .then(|| value.as_str().to_string())
        })
}

/// ### Rule dyn-10201
/// "In all SBML documents using the Dynamic Structures package, the `SBML` object must include a
/// value for the attribute `dyn:required` attribute."
///
/// The presence half only. The two rules about the value are rows of the value-rule table, applied by
/// the same document pass ([`crate::validation::validate_package_rules`]), and they report a value
/// that is not a boolean (`dyn-10202`) and a boolean that is not `true` (`dyn-10203`). A document that
/// omits the attribute entirely is reported here and by no value rule, which is the partition the
/// crate uses for every package's `required` attribute.
fn check_package_declaration(root: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if dyn_attribute(root, "required").is_some() {
        return;
    }
    issues.push(SbmlIssue::new(
        "dyn-10201",
        root,
        "The document declares the Dynamic Structures namespace and does not write the required \
         attribute 'dyn:required' on its <sbml> element.",
    ));
}

/// What the package's rules ask about the enclosing model, read once.
///
/// Rule `dyn-20306` asks whether a `dyn:idRef` names an object of the model, rule `dyn-20307` whether
/// a `dyn:metaIdRef` names an existing `metaid`, and rule `dyn-20508` whether a `dyn:variable` names
/// a parameter and whether that parameter is constant. All three are answered from the `<model>`
/// subtree.
struct ModelIndex {
    /// The value of every attribute whose local name is `id`, whatever namespace it is in.
    identifiers: BTreeSet<String>,
    /// The value of every attribute whose local name is `metaid`, whatever namespace it is in.
    meta_ids: BTreeSet<String>,
    /// The `constant` attribute of every `<parameter>` of the model, by the parameter's `id`.
    ///
    /// `None` is a parameter without the attribute, which the core's own required-attribute rule
    /// reports; the package's rule 20508 is about a parameter "which cannot be constant", and a
    /// parameter that does not say that it is constant is not reported under it.
    parameters: BTreeMap<String, Option<bool>>,
}

impl ModelIndex {
    /// Read the identifiers, the `metaid` values and the parameters of the document's model.
    fn of(root: &XmlElement) -> ModelIndex {
        let mut result = ModelIndex {
            identifiers: BTreeSet::new(),
            meta_ids: BTreeSet::new(),
            parameters: BTreeMap::new(),
        };
        let Some(model) = root
            .child_elements()
            .into_iter()
            .find(|it| it.tag_name() == "model")
        else {
            return result;
        };
        for element in model.recursive_child_elements() {
            // The *local* name only, and any namespace: `groups-10301` says what the `SId` namespace
            // of a model contains ("the values of the attributes `id` and `groups:id` ... plus any
            // objects defined by any other package with `package:id` attributes defined as falling in
            // the 'SId' namespace"), and the specification's own `dyn` example names a `groups:id`, so
            // a check that read the unprefixed `id` alone would report the specification.
            let mut id = None;
            let mut is_parameter = false;
            for (key, value) in element.attributes() {
                match key.local_name_str() {
                    "id" => {
                        id = Some(value.as_str().to_string());
                    }
                    "metaid" => {
                        result.meta_ids.insert(value.as_str().to_string());
                    }
                    _ => {}
                }
            }
            if element.tag_name() == "parameter" && is_core_namespace(&element.namespace_url()) {
                is_parameter = true;
            }
            // A `localParameter` is a parameter of a kinetic law, not of the model, and rule `dyn-20508`
            // asks for "an SBML parameter": the map holds the identifiers of the model's parameters and
            // nothing else, and a `dyn:variable` that names a local parameter is reported.
            if let Some(id) = id {
                if is_parameter {
                    let constant = element.attributes().into_iter().find_map(|(key, value)| {
                        (key.local_name_str() == "constant" && key.namespace().is_none())
                            .then(|| value.as_str().to_string())
                    });
                    let constant = constant.map(|it| matches!(it.as_str(), "true" | "1"));
                    result.parameters.insert(id.clone(), constant);
                }
                result.identifiers.insert(id);
            }
        }
        result
    }

    /// Whether `name` is the identifier of an object of the model.
    fn names_an_object(&self, name: &str) -> bool {
        self.identifiers.contains(name)
    }

    /// Whether `name` is the `metaid` of an object of the model.
    fn names_a_meta_id(&self, name: &str) -> bool {
        self.meta_ids.contains(name)
    }
}

/// The element-table checks of one package element, and the checks of the two classes of the package.
fn walk(
    element: &XmlElement,
    model: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    if is_dyn_element(element) {
        // The attribute and content-model half of the element's rules. The type check is the pass
        // that applies those tables, and it never reaches an element of this package (there is no
        // `CanTypeCheck` implementation under `src/dyn`), so calling it here is what makes the rows
        // that describe a `dyn:` element live data. It reports the attributes the element permits,
        // the children it permits and requires, the child it permits at most once, and the attribute
        // it requires (`dyn-20501`'s two); the package's attribute *values* are reported by the
        // value-rule table, which the same document pass applies to every element.
        issues.extend(type_check_problems(element));

        match element.tag_name().as_str() {
            "dynElement" => check_dyn_element_reference(element, model, issues),
            "spatialComponent" => check_spatial_variable(element, model, issues),
            _ => {}
        }
    }
    for child in element.child_elements() {
        walk(&child, model, issues, check)?;
    }
    Ok(())
}

/// ### Rules dyn-20302, dyn-20306 and dyn-20307
/// The reference of a `dynElement`: exactly one of the two attributes, and it names an object.
///
/// Rule `dyn-20302` is "A `DynElement` object must have a value for one (and exactly one) of the
/// attributes `dyn:idRef` or `dyn:metaIdRef`". The permitted attribute set of the same rule is a row
/// of the package-attribute table, and this function is the sum the row cannot express. The two
/// resolutions are `dyn-20306` ("must be the value of an `id` attribute on an existing object in the
/// `SId` namespace of the parent `Model`") and `dyn-20307` ("must be the value of a `metaid` attribute
/// on an existing object in the parent `Model`").
fn check_dyn_element_reference(
    element: &XmlElement,
    model: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
) {
    let id_ref = dyn_attribute(element, "idRef");
    let meta_id_ref = dyn_attribute(element, "metaIdRef");
    match (&id_ref, &meta_id_ref) {
        (None, None) => issues.push(SbmlIssue::new(
            "dyn-20302",
            element,
            "The element defines neither 'dyn:idRef' nor 'dyn:metaIdRef'; a reference names its \
             object with exactly one of the two.",
        )),
        (Some(_), Some(_)) => issues.push(SbmlIssue::new(
            "dyn-20302",
            element,
            "The element defines both 'dyn:idRef' and 'dyn:metaIdRef'; a reference names its object \
             with exactly one of the two.",
        )),
        _ => {}
    }
    if let Some(id_ref) = id_ref {
        if !model.names_an_object(&id_ref) {
            issues.push(SbmlIssue::new(
                "dyn-20306",
                element,
                format!(
                    "The value '{id_ref}' of the attribute 'dyn:idRef' is not the identifier of an \
                     object of the enclosing model."
                ),
            ));
        }
    }
    if let Some(meta_id_ref) = meta_id_ref {
        if !model.names_a_meta_id(&meta_id_ref) {
            issues.push(SbmlIssue::new(
                "dyn-20307",
                element,
                format!(
                    "The value '{meta_id_ref}' of the attribute 'dyn:metaIdRef' is not the 'metaid' \
                     of an object of the enclosing model."
                ),
            ));
        }
    }
}

/// ### Rules dyn-20508
/// "The value of a `dyn:variable` attribute on a `SpatialComponent` object must be the identifier of
/// an SBML parameter which cannot be constant."
///
/// The sentence states two conditions, and the message says which one the document broke: a value
/// that names no parameter of the model at all is a different document from one that names a
/// parameter declared `constant="true"`, and a report that did not distinguish them would claim to
/// have tested a condition it did not.
fn check_spatial_variable(element: &XmlElement, model: &ModelIndex, issues: &mut Vec<SbmlIssue>) {
    let Some(variable) = dyn_attribute(element, "variable") else {
        return;
    };
    match model.parameters.get(&variable) {
        None => issues.push(SbmlIssue::new(
            "dyn-20508",
            element,
            format!(
                "The value '{variable}' of the attribute 'dyn:variable' is not the identifier of a \
                 parameter of the enclosing model: a spatial component is placed by a parameter."
            ),
        )),
        Some(Some(true)) => issues.push(SbmlIssue::new(
            "dyn-20508",
            element,
            format!(
                "The value '{variable}' of the attribute 'dyn:variable' names a parameter declared \
                 'constant=\"true\"': a coordinate that cannot change cannot describe a position or \
                 a movement."
            ),
        )),
        Some(_) => {}
    }
}

#[cfg(test)]
mod tests;
