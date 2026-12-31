//! One check for "this reference must name an existing X".
//!
//! The layout, qualitative dynamics and flux balance constraints packages each spelled the same
//! validation question about their reference attributes by hand: read the raw value of the
//! attribute, resolve it to the element of the document it names, test the element's tag against
//! the targets the rule permits, and report the references that fail under the rule whose text
//! names the class's attribute. [`check_reference`] is that question once: the resolution, the
//! tag test and the report have one shape, and every call keeps its own rule id, message text and
//! set of targets.
//!
//! # Reference targets
//!
//! The lookup reads the per-call model index, which holds every element of the enclosing model
//! (in document order, free-form payload such as notes and annotations excluded) under the
//! values of its attributes, so a reference resolves in one index read instead of a scan of
//! the document per reference. A value may be carried by objects of different classes - rule
//! `10301` reports the duplicate, but the reference still has a rightful target - so the
//! resolution takes the first element of a *permitted* class, not the first element with the
//! value. Rules with typed targets check both the namespace and the local name. Layout
//! references such as `layout-21111` can name package objects, so the index covers every
//! element of the model, not only the typed core lists. An element with no enclosing model
//! falls back to the document scan of [`SbmlUtils::find_elements_by_attribute`]. Rules that
//! resolve against a particular typed list, such as FBC flux bounds, use that list.

use crate::constants::namespaces::{is_core_namespace, is_package_namespace_of};
use crate::core::sbase::SbmlUtils;
use crate::core::Model;
use crate::xml::XmlElement;
use crate::SbmlIssue;

/// Checks that the raw value of a reference attribute names an existing element, and reports the
/// reference under `rule` with `message` when it does not.
///
/// * `element` is the object the reference is an attribute of; it is the issue's element;
/// * `raw` is the reference's raw text, exactly as the attribute holds it;
/// * `attribute` is the local name of the attribute the reference is read through - `id` for the
///   `SIdRef` attributes and `metaid` for a `metaidRef`;
/// * `targets` gives the conventional package prefix and permitted local names. The empty prefix
///   selects the core namespace. `None` asks only
///   that the value name some element, whatever its tag (the layout rules `20808`, `20908` and
///   `21108` demand "an element", nothing more);
/// * `message` is the report text, which every rule of this family states once and keeps for
///   itself;
/// * `issues` receives the report when the reference does not resolve.
///
/// The returned value is the element the lookup resolved to: the first element carrying the
/// value that is of a permitted class, when there is one. When no element of a permitted class
/// carries the value, it is the first element carrying the value, whatever its tag: a caller
/// whose rule also compares the found element with another reference (the layout rules
/// `20509`, `20609`, `20709` and `21009` compare it against the `metaidRef` value) needs it
/// exactly as it saw it before the check ran, and a caller whose rule only asks the existence
/// question drops it.
///
/// A rule whose report text depends on what the lookup found calls
/// [`check_reference_with_message`] instead.
pub(crate) fn check_reference<T: SbmlUtils>(
    element: &T,
    raw: &str,
    attribute: &str,
    targets: Option<(&str, &[&str])>,
    rule: &str,
    message: &str,
    issues: &mut Vec<SbmlIssue>,
) -> Option<XmlElement> {
    check_reference_with_message(
        element,
        raw,
        attribute,
        targets,
        rule,
        move |_, _| message.to_string(),
        issues,
    )
}

/// [`check_reference`] for the one rule whose report text is built from what the lookup found:
/// `message` builds it from the raw value and the tag of the element the lookup found, if any.
/// Everything else - the resolution, the tag test, the report and the returned element - is the
/// same; see [`check_reference`] for the parameters.
pub(crate) fn check_reference_with_message<T: SbmlUtils>(
    element: &T,
    raw: &str,
    attribute: &str,
    targets: Option<(&str, &[&str])>,
    rule: &str,
    message: impl FnOnce(&str, Option<&str>) -> String,
    issues: &mut Vec<SbmlIssue>,
) -> Option<XmlElement> {
    let candidates = reference_candidates(element, attribute, raw);
    // The first element of a permitted class, if any: a value carried by objects of
    // different classes resolves to the one the rule expects, wherever the other objects
    // carrying it stand in document order.
    let resolved = candidates
        .iter()
        .find(|candidate| is_permitted(candidate, targets))
        .cloned();
    if resolved.is_none() {
        // The message names the first element carrying the value, as the lookup saw it: an
        // identifier that belongs to something of another class is reported with that class.
        let found_tag = candidates.first().map(|candidate| candidate.tag_name());
        let message = message(raw, found_tag.as_deref());
        issues.push(SbmlIssue::new(rule, element.xml_element(), message));
    }
    // With no permitted element, the first carrier comes back, so the callers that compare
    // it with a second reference keep seeing the element the value names first.
    resolved.or_else(|| candidates.into_iter().next())
}

/// Whether `candidate` is of a class `targets` permits: any element when `targets` is `None`,
/// otherwise an element whose local name is listed and whose namespace is the core namespace
/// (empty prefix) or a published namespace of the package the prefix names.
fn is_permitted(candidate: &XmlElement, targets: Option<(&str, &[&str])>) -> bool {
    match targets {
        None => true,
        Some((package, names)) => {
            let url = candidate.namespace_url();
            names.contains(&candidate.tag_name().as_str())
                && if package.is_empty() {
                    is_core_namespace(&url)
                } else {
                    is_package_namespace_of(&url, package)
                }
        }
    }
}

/// The elements that carry `attribute` with the value `raw`, in document order.
///
/// Through the per-call model index when the element sits inside a model - the walk
/// registers the index once per model, so every reference of the model reads the same
/// table - and through the document scan otherwise. The two readings agree on the
/// elements they hold: the index covers the enclosing model, which is where every
/// reference of this family names its target.
fn reference_candidates<T: SbmlUtils>(element: &T, attribute: &str, raw: &str) -> Vec<XmlElement> {
    if Model::for_child_element(element.xml_element()).is_some() {
        return crate::validation::with_model_index_of(element.xml_element(), |index| {
            index.elements_by_attribute(attribute, raw).to_vec()
        });
    }
    element.find_elements_by_attribute(attribute, raw)
}

#[cfg(test)]
mod tests {
    use super::{check_reference, check_reference_with_message};
    use crate::core::Species;
    use crate::Sbml;

    /// A Level 3 Version 1 document with one compartment (`c`) and one species (`s`) in it.
    fn document() -> Sbml {
        Sbml::read_str(
            r#"<?xml version="1.0" encoding="UTF-8"?>
               <sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                     level="3" version="1">
                 <model id="the_model">
                   <listOfCompartments>
                     <compartment id="c" size="1" constant="true"/>
                   </listOfCompartments>
                   <listOfSpecies>
                     <species id="s" compartment="c" initialConcentration="1"
                              hasOnlySubstanceUnits="false" boundaryCondition="false"
                              constant="false"/>
                   </listOfSpecies>
                 </model>
               </sbml>"#,
        )
        .expect("the document is well-formed XML")
    }

    /// The document's `<species>` element, as the wrapper the check is called through.
    fn species(sbml: &Sbml) -> Species {
        let element = sbml
            .root()
            .recursive_child_elements()
            .into_iter()
            .find(|it| it.tag_name() == "species")
            .expect("the document holds a species");
        Species::from(element)
    }

    /// An identifier that names a permitted tag resolves, and the found element comes back.
    #[test]
    fn a_reference_to_a_permitted_tag_resolves() {
        let sbml = document();
        let mut issues = Vec::new();
        let found = check_reference(
            &species(&sbml),
            "c",
            "id",
            Some(("", &["compartment"])),
            "qual-20308",
            "Attribute [compartment] does not refer to an existing Compartment element!",
            &mut issues,
        );
        assert!(issues.is_empty());
        assert_eq!(
            found.map(|it| it.tag_name()).as_deref(),
            Some("compartment")
        );
    }

    /// A document in which a `<parameter>` carries the same `id` as a `<compartment>`, the
    /// parameter first in document order: the shape of issue #103, where the first carrier
    /// shadowed the permitted one.
    fn document_with_duplicate_id() -> Sbml {
        Sbml::read_str(
            r#"<?xml version="1.0" encoding="UTF-8"?>
               <sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                     level="3" version="1">
                 <model id="the_model">
                   <listOfParameters>
                     <parameter id="c" value="1" constant="true"/>
                   </listOfParameters>
                   <listOfCompartments>
                     <compartment id="c" size="1" constant="true"/>
                   </listOfCompartments>
                   <listOfSpecies>
                     <species id="s" compartment="c" initialConcentration="1"
                              hasOnlySubstanceUnits="false" boundaryCondition="false"
                              constant="false"/>
                   </listOfSpecies>
                 </model>
               </sbml>"#,
        )
        .expect("the document is well-formed XML")
    }

    /// An identifier carried first by an element of another class still resolves to the
    /// element of the permitted class: the resolution is by id *and* class, and the
    /// permitted element comes back, not the first carrier.
    #[test]
    fn a_reference_resolves_to_a_permitted_class_behind_another_class_with_the_same_id() {
        let sbml = document_with_duplicate_id();
        let mut issues = Vec::new();
        let found = check_reference(
            &species(&sbml),
            "c",
            "id",
            Some(("", &["compartment"])),
            "qual-20308",
            "Attribute [compartment] does not refer to an existing Compartment element!",
            &mut issues,
        );
        assert!(issues.is_empty());
        assert_eq!(
            found.map(|it| it.tag_name()).as_deref(),
            Some("compartment")
        );
    }

    /// When no element of a permitted class carries the value, the report names the first
    /// carrier and that carrier comes back, as before: the duplicate-id fix must not turn a
    /// genuinely wrong-class reference into a silent one.
    #[test]
    fn a_reference_with_no_permitted_carrier_names_the_first_carrier() {
        let sbml = document_with_duplicate_id();
        let mut issues = Vec::new();
        let found = check_reference_with_message(
            &species(&sbml),
            "c",
            "id",
            Some(("", &["reaction"])),
            "layout-20708",
            |raw, tag| format!("'{raw}' names {tag:?}"),
            &mut issues,
        );
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].message(), "'c' names Some(\"parameter\")");
        assert_eq!(found.map(|it| it.tag_name()).as_deref(), Some("parameter"));
    }

    /// An identifier that names an element of another tag does not resolve: one report with the
    /// fixed text, and the found element comes back whatever its tag, because the callers that
    /// compare it with a second reference need it exactly as the lookup saw it.
    #[test]
    fn a_reference_to_an_unpermitted_tag_reports_once_and_returns_the_found_element() {
        let sbml = document();
        let mut issues = Vec::new();
        let found = check_reference(
            &species(&sbml),
            "s",
            "id",
            Some(("", &["compartment"])),
            "qual-20308",
            "Attribute [compartment] does not refer to an existing Compartment element!",
            &mut issues,
        );
        assert_eq!(issues.len(), 1);
        assert_eq!(
            issues[0].message(),
            "Attribute [compartment] does not refer to an existing Compartment element!"
        );
        assert_eq!(found.map(|it| it.tag_name()).as_deref(), Some("species"));
    }

    /// An identifier that names nothing does not resolve either, and the message builder of the
    /// dynamic form sees no tag to name.
    #[test]
    fn a_reference_to_nothing_reports_once_without_a_tag() {
        let sbml = document();
        let mut issues = Vec::new();
        check_reference_with_message(
            &species(&sbml),
            "no_such_id",
            "id",
            Some(("", &["compartment"])),
            "qual-20308",
            |raw, tag| format!("'{raw}' names {tag:?}"),
            &mut issues,
        );
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].message(), "'no_such_id' names None");
    }

    /// An empty target list asks only that the value name some element, whatever its tag.
    #[test]
    fn an_empty_target_list_accepts_any_element() {
        let sbml = document();
        let mut issues = Vec::new();
        check_reference(
            &species(&sbml),
            "s",
            "id",
            None,
            "layout-20808",
            "Attribute [reference] does not refer to an existing element!",
            &mut issues,
        );
        assert!(issues.is_empty());
        check_reference(
            &species(&sbml),
            "no_such_id",
            "id",
            None,
            "layout-20808",
            "Attribute [reference] does not refer to an existing element!",
            &mut issues,
        );
        assert_eq!(issues.len(), 1);
    }
}
