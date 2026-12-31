//! The helpers the test modules of this crate share.
//!
//! The question "which rules does this document report?" is asked by the test modules of a dozen
//! packages, and it used to be answered by a private copy of the same four lines in each of them.
//! The copies drifted in their return types and their panic messages without meaning to; the
//! helpers here are the one answer. A test that asserts on the *order* of a report or on its
//! *multiplicities* keeps a local variant (a set hides a repeated report, and an ordered
//! comparison is the assertion the test is about), and says why in one line.
//!
//! The module is test-only: nothing a caller of the crate can reach is declared here.

use crate::{Sbml, ValidationProfile};
use std::collections::BTreeSet;

/// The rule ids `document` reports, as a sorted set.
///
/// `document` is parsed and validated end to end under the *complete* profile, like the corpus
/// tools: a test asserts a rule is in (or out of) the report of the whole rule table, not of the
/// subset the recommended profile leaves out. The set is what a test asserts a rule is in (or out
/// of) without pinning the order or the count of a whole report.
pub(crate) fn rules_of(document: &str) -> BTreeSet<String> {
    Sbml::read_str(document)
        .expect("The test document is well-formed XML.")
        .validate_profile(&ValidationProfile::complete(), &[])
        .expect("Validation of a test document cannot be cancelled.")
        .into_iter()
        .map(|issue| issue.rule().to_string())
        .collect()
}

/// Whether `id` is one of the seven undeclared-unit rules
/// (`RECOMMENDED_EXCLUDED_RULES` in `crate::validation::profile`): the modelling rules a
/// `complete()` report carries that the recommended profile leaves out, so a test of some
/// other rule filters them through this one predicate instead of writing the ids out.
pub(crate) fn is_undeclared_unit_rule(id: &str) -> bool {
    crate::validation::profile::RECOMMENDED_EXCLUDED_RULES.contains(&id)
}

/// The rule ids an already-read document reports, as a sorted set.
///
/// The fixture half of [`rules_of`]: for the tests that read their documents from `test-inputs/`
/// and want the same set without parsing them twice.
pub(crate) fn rules_of_sbml(document: &Sbml) -> BTreeSet<String> {
    document
        .validate_profile(&ValidationProfile::complete(), &[])
        .expect("Validation of a test document cannot be cancelled.")
        .into_iter()
        .map(|issue| issue.rule().to_string())
        .collect()
}

/// The rule ids an already-read document reports apart from the undeclared-unit family, as a
/// sorted set: [`rules_of_sbml`] with the seven ids [`is_undeclared_unit_rule`] names
/// filtered out.
pub(crate) fn rules_of_sbml_without_undeclared_units(document: &Sbml) -> BTreeSet<String> {
    rules_of_sbml(document)
        .into_iter()
        .filter(|id| !is_undeclared_unit_rule(id))
        .collect()
}

/// A Level 3 Version 1 document that declares the given packages and carries `model_body` as the
/// content of its `<model>`.
///
/// Each pair is `(prefix, required)`: the package prefix and the value of the package's `required`
/// attribute on the `<sbml>` container. The namespace URL of each prefix is the one this crate
/// models ([`written_url_of`](crate::constants::namespaces::written_url_of)), which is the URL the
/// inline test headers of the single-version packages spell out. The helper fits the headers that
/// are *only* this shape - a Level 2 document, a document that binds a second version of a package,
/// a model with an `id` or with boilerplate around the varying body, and a header that appears only
/// in prose, keep their own text.
pub(crate) fn l3_document(packages: &[(&str, &str)], model_body: &str) -> String {
    let mut declarations = String::new();
    let mut requirements = String::new();
    for (prefix, required) in packages {
        let url = crate::constants::namespaces::written_url_of(prefix)
            .unwrap_or_else(|| panic!("The prefix {prefix} is a package of this crate."));
        declarations.push_str(&format!(r#" xmlns:{prefix}="{url}""#));
        requirements.push_str(&format!(r#" {prefix}:required="{required}""#));
    }
    format!(
        r#"<sbml xmlns="{core}"{declarations} level="3" version="1"{requirements}>
             <model>
               {model_body}
             </model>
           </sbml>"#,
        core = crate::URL_SBML_CORE,
    )
}
