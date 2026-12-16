//! Rule 20104: the `<sbml>` container element must declare the XML Namespace for any SBML
//! Level 3 packages used within the SBML document, and the declaration must be consistent with
//! the values of the `level` and `version` attributes on the `sbml` element.
//!
//! # The reading
//!
//! The rule has two halves, and the check states each one the way the text does:
//!
//!  * a package namespace is **used** by the document when an element or an attribute of it
//!    resolves to a published package URL - the same reading the object index takes
//!    ([`package_of_namespace_url`](crate::constants::namespaces::package_of_namespace_url)),
//!    prefix-agnostic and payload-excluded, because the content of a `notes` or an `annotation`
//!    is XML of some other vocabulary;
//!  * the `<sbml>` container element **declares** a namespace when one of its own namespace
//!    declarations binds that URL, under any prefix. A declaration on a descendant does not make
//!    the container element declare it: the rule names the container element, and a document
//!    whose `<model>` binds the package prefix leaves the `<sbml>` element without the
//!    declaration the rule asks for.
//!
//! A URL is compared in its canonical form, because the Level 3 Version 2 alias of a published
//! URL and the published URL are two spellings of one package namespace: a document that binds
//! the alias below the container element and the published URL on it still declares the package
//! it uses, and the rule is about the package, not about the spelling.
//!
//! The consistency half compares the level the package URL names with the document's `level`
//! attribute. The version attribute is *not* comparable: a package URL names the package's own
//! version and the SBML generation its version was published against, and the specification uses
//! a package published against Level 3 Version 1 unchanged in a Level 3 Version 2 document, so a
//! `version` mismatch of that kind is the specification's own practice, not an inconsistency. A
//! URL whose level segment does not parse is silent (task brief 3.4), and so is every namespace
//! this crate's table does not know: a package the crate does not publish a URL set for is not
//! one the check can decide is a package at all.
//!
//! Every violation is reported on the `<sbml>` element itself, once per offending URL: the rule
//! is about the container element's declarations, not about the elements that use the package.
//!
//! # What libSBML does
//!
//! libSBML is silent on a document that binds a package prefix below the `<sbml>` element (it
//! does not read the package's content at all, and it states no rule about the missing
//! declaration), and the suite has no document for the rule. The specification text states the
//! requirement and decides; the disagreement is recorded here rather than in a known difference,
//! because no corpus document is affected (task document section 5).

use std::collections::BTreeSet;

use crate::cancellation::CancellationCheck;
use crate::constants::namespaces::{canonical_package_url, package_of_namespace_url};
use crate::constants::version::document_level_version;
use crate::xml::XmlElement;
use crate::SbmlIssue;
use crate::SbmlResult;

/// The SBML namespace-URL shape every published namespace of the specification has.
const URL_PREFIX: &str = "http://www.sbml.org/sbml/level";

/// Reports every package namespace the document uses but the `<sbml>` container element does not
/// declare, and every declaration that names a level other than the document's.
///
/// The walk is one traversal of the document outside the payload subtrees, so it accounts for one
/// step per visited element and is cancellable like every other phase of
/// [`crate::Sbml::validate`]. A document the crate does not read as a modelled pair, or that is
/// not a Level 3 document, is silent: the root rules report the first condition, and the second
/// is a condition of the Level 3 specifications alone.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of
/// the current thread has fired while the document was being walked.
pub(crate) fn validate_package_namespace_declarations(
    root: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    let Some(level_version) = document_level_version(root) else {
        return Ok(());
    };
    if level_version.level() != 3 {
        return Ok(());
    }

    // The root itself is scanned for attributes as well: a package attribute on the `<sbml>`
    // element (the FBC `required` attribute is one) is a use of the package namespace, and the
    // root is the one element whose attributes the container rule is about.
    let mut used: BTreeSet<String> = BTreeSet::new();
    let elements = std::iter::once(root.clone())
        .chain(root.recursive_child_elements_outside_payload())
        .collect::<Vec<_>>();
    for element in &elements {
        check.tick()?;
        collect_package_urls(element, &mut used);
    }

    let declared: BTreeSet<String> = root
        .element()
        .namespace_declarations()
        .into_values()
        .flatten()
        .map(|binding| canonical_package_url(binding.uri()).to_string())
        .collect();

    for url in &used {
        if !declared.contains(url) {
            let package = package_of_namespace_url(url).unwrap_or_default();
            let message = format!(
                "The <sbml> element does not declare the XML namespace '{url}' of the {package} \
                 package, whose elements or attributes the document uses."
            );
            issues.push(SbmlIssue::new("20104", root, message));
            continue;
        }
        // The level the URL names must be the level the element declares. A URL the level parser
        // does not read is silent: the table publishes none that fail it, and a check stays
        // silent about what it cannot establish (task brief 3.4).
        if let Some(url_level) = sbml_level_of_url(url) {
            if url_level != level_version.level() {
                let message = format!(
                    "The XML namespace '{url}' declared on the <sbml> element is published for \
                     SBML Level {url_level}, but the element declares Level {}.",
                    level_version.level()
                );
                issues.push(SbmlIssue::new("20104", root, message));
            }
        }
    }
    Ok(())
}

/// Collects the published package URLs the element or its attributes resolve to.
///
/// The URL is stored in its canonical form: the Level 3 Version 2 alias of a published URL and
/// the published URL are two spellings of one package namespace, and the rule is about the
/// package, so a document that binds the alias anywhere and the published URL on the container
/// element (or the other way round) declares the package it uses.
fn collect_package_urls(element: &XmlElement, used: &mut BTreeSet<String>) {
    let url = element.namespace_url();
    if package_of_namespace_url(&url).is_some() {
        used.insert(canonical_package_url(&url).to_string());
    }
    for (key, _) in element.attributes() {
        if let Some(namespace) = key.namespace() {
            let url = namespace.uri();
            if package_of_namespace_url(url).is_some() {
                used.insert(canonical_package_url(url).to_string());
            }
        }
    }
}

/// The SBML level a namespace URL names, or `None` when its level segment does not parse.
fn sbml_level_of_url(url: &str) -> Option<u32> {
    let rest = url.strip_prefix(URL_PREFIX)?;
    rest.split('/').next()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use crate::test_support::rules_of;

    /// A Level 3 document that declares the Groups package below the `<sbml>` element or on it,
    /// and uses it in the model body.
    fn document(declare_on_root: bool) -> String {
        let declaration = if declare_on_root {
            r#" xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1""#
        } else {
            ""
        };
        let model_declaration = if declare_on_root {
            ""
        } else {
            r#" xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1""#
        };
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"{declaration} level="3" version="1">
  <model{model_declaration}>
    <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
    <listOfSpecies>
      <species id="s" compartment="c" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/>
    </listOfSpecies>
    <groups:listOfGroups>
      <groups:group groups:id="the_group">
        <groups:listOfMembers><groups:member groups:sid="s"/></groups:listOfMembers>
      </groups:group>
    </groups:listOfGroups>
  </model>
</sbml>"#
        )
    }

    /// Rule 20104: a package the document uses must have its namespace declared on the `<sbml>`
    /// container element, not on a descendant.
    #[test]
    fn a_package_namespace_declared_below_the_container_element_is_reported() {
        let rules = rules_of(&document(false));
        assert!(
            rules.contains("20104"),
            "the document breaks rule 20104: {rules:?}"
        );
        let rules = rules_of(&document(true));
        assert!(
            !rules.contains("20104"),
            "the similar document is fine: {rules:?}"
        );
    }
}
