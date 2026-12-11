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
//! # The resolution scope, and why it is the whole document
//!
//! The lookup is the one every rule migrated here has always used: the first element of the whole
//! document that carries an attribute of the given local name - in any namespace - whose value is
//! the reference's raw text. The scope is deliberately **not** the one of the
//! [`ModelIndex`](crate::validation::ModelIndex) the distributions and dynamic structures passes
//! read: that index walks the subtree below the `<model>` and leaves the payload out, so it does
//! not hold the model's own identifier, the identifiers of the Layout package (whose elements live
//! below `<layout>`, a sibling of the model), elements outside the model's subtree, or the content
//! of an `annotation` or `notes`. The Layout reference rules name that difference in their own
//! texts: `layout-21111` and `layout-20911` demand "the id of an existing GraphicalObject (or
//! derived) element *in the Layout*", which is content the model-wide index never sees. A rule
//! whose specification text asks for a narrower scope - the FBC flux-bound and gene-product rules,
//! which resolve against the model's typed lists - keeps its own resolution and is not a caller of
//! this helper; the helper unifies the check and the report, not a lookup the rules disagree on.
//!
//! The module is private like its siblings: `pub(crate)` in a private `mod`, so it adds no public
//! path.

use crate::core::sbase::SbmlUtils;
use crate::xml::XmlElement;
use crate::SbmlIssue;

/// Checks that the raw value of a reference attribute names an existing element, and reports the
/// reference under `rule` with `message` when it does not.
///
/// * `element` is the object the reference is an attribute of; it is the issue's element;
/// * `raw` is the reference's raw text, exactly as the attribute holds it;
/// * `attribute` is the local name of the attribute the reference is read through - `id` for the
///   `SIdRef` attributes and `metaid` for a `metaidRef` - matched in any namespace;
/// * `targets` are the tag names the rule permits the reference to name; an empty slice asks only
///   that the value name some element, whatever its tag (the layout rules `20808`, `20908` and
///   `21108` demand "an element", nothing more);
/// * `message` is the report text, which every rule of this family states once and keeps for
///   itself;
/// * `issues` receives the report when the reference does not resolve.
///
/// The returned value is the element the lookup found, whatever its tag: a caller whose rule also
/// compares the found element with another reference (the layout rules `20509`, `20609`, `20709`
/// and `21009` compare it against the `metaidRef` value) needs it exactly as it saw it before the
/// check ran, and a caller whose rule only asks the existence question drops it.
///
/// A rule whose report text depends on what the lookup found calls
/// [`check_reference_with_message`] instead.
pub(crate) fn check_reference<T: SbmlUtils>(
    element: &T,
    raw: &str,
    attribute: &str,
    targets: &[&str],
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
    targets: &[&str],
    rule: &str,
    message: impl FnOnce(&str, Option<&str>) -> String,
    issues: &mut Vec<SbmlIssue>,
) -> Option<XmlElement> {
    let found = element.find_element_by_attribute(attribute, raw);
    let found_tag = found.as_ref().map(|found| found.tag_name());
    let resolves = match found_tag.as_deref() {
        Some(tag) => targets.is_empty() || targets.contains(&tag),
        None => false,
    };
    if !resolves {
        let message = message(raw, found_tag.as_deref());
        issues.push(SbmlIssue::new(rule, element.xml_element(), message));
    }
    found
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
            &["compartment"],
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
            &["compartment"],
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
            &["compartment"],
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
            &[],
            "layout-20808",
            "Attribute [reference] does not refer to an existing element!",
            &mut issues,
        );
        assert!(issues.is_empty());
        check_reference(
            &species(&sbml),
            "no_such_id",
            "id",
            &[],
            "layout-20808",
            "Attribute [reference] does not refer to an existing element!",
            &mut issues,
        );
        assert_eq!(issues.len(), 1);
    }
}
