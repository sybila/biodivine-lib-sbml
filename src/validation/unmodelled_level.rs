//! The `unmodelled-level` lint: the document declares a level and version this crate does not read.
//!
//! SBML has more levels and versions than any one library implements. A document that declares one
//! of them is a valid SBML document, and this crate parses it and can read its `level` and
//! `version` attributes - but no object model resolves for it, so *nothing* in it is checked, and a
//! report of "no issues" would say the opposite of what it means. The lint is how the crate says
//! what it did: the document was read, and its content was not validated because the crate has no
//! tables for its level and version.
//!
//! The lint fires for a document whose **root element is a published SBML root** (so rule 20101
//! does not already name the problem) but whose declared level and version is not a pair this crate
//! models. A root that is not a published SBML root at all is a *different* condition - the
//! document is not read as SBML, rule 20101 reports it, and the lint stays silent, so the two
//! cases remain distinguishable in a report.
//!
//! Like the other library lints of this crate, it is a
//! [`LibraryLint`](crate::validation::RuleKind::LibraryLint) of
//! [`Info`](crate::SbmlIssueSeverity::Info) severity: no rule of the SBML standard requires the check, and the document
//! is not invalid because of it. See [`crate::validation`] for the two kinds of issue.

use crate::cancellation::CancellationCheck;
use crate::constants::namespaces::level_version_of_namespace;
use crate::constants::version::{
    document_level_version, root_is_published_sbml_root, LevelVersion,
};
use crate::xml::XmlElement;
use crate::{SbmlIssue, SbmlResult};

/// Reports the `unmodelled-level` lint for a document whose level and version this crate does not
/// model.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
/// current thread has fired.
pub(crate) fn validate_unmodelled_level(
    root: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    if !root_is_published_sbml_root(root) || document_level_version(root).is_some() {
        return Ok(());
    }

    // The message names the pair the document declares. A missing level half falls back to what the
    // root's namespace pins, which is the pair the resolution rule reads
    // (`crate::constants::version`); the version half needs no fallback of its own: the only
    // published root that can be here with a missing attribute half is Level 1's - every other
    // root's pinned pair is modelled, so the resolution succeeds and the lint stays silent - and
    // Level 1's namespace covers both of the level's versions without pinning one, so such a
    // document is named by its level alone rather than with an empty version half.
    let (namespace_level, _) = level_version_of_namespace(&root.namespace_url());
    let level = root
        .get_attribute("level")
        .unwrap_or_else(|| namespace_level.to_string());
    let version = root.get_attribute("version").unwrap_or_default();
    let declared = if version.is_empty() {
        format!("Level {level}")
    } else {
        format!("Level {level} Version {version}")
    };
    let modelled = LevelVersion::ALL
        .iter()
        .map(|it| format!("Level {} Version {}", it.level(), it.version()))
        .collect::<Vec<_>>()
        .join(", ");
    let message = format!(
        "The document declares SBML {declared}, which this library does not \
         model ({modelled} are modelled), so no object model resolves for it and its content is not \
         validated. Only the rules about the document root are checked."
    );
    issues.push(SbmlIssue::new("unmodelled-level", root, message));
    Ok(())
}

#[cfg(test)]
mod tests {

    use crate::validation::RuleKind;
    use crate::{RuleSet, Sbml, SbmlIssue, SbmlIssueSeverity};

    /// The `unmodelled-level` issues of a document, in the order the document reports them.
    ///
    /// The tests are about this lint, so they filter by rule id: a document whose level this crate
    /// does not model also gets the root rules' reports (a Level 1 document without its attributes
    /// is reported by `20102` and `20103`), and those must not decide whether the lint is reported.
    fn lint_issues(document: &str) -> Vec<SbmlIssue> {
        Sbml::read_str(document)
            .expect("the document is well-formed XML")
            .validate()
            .expect("the tests register no cancellation trigger")
            .into_iter()
            .filter(|issue| issue.rule() == "unmodelled-level")
            .collect()
    }

    /// The lint is a library lint of `Info` severity, so it cannot take part in the comparison
    /// against the SBML test suite: the suite's expectation files list specification rule ids, and
    /// a lint that classified as one would turn a document the suite expects to pass into a
    /// fictitious mismatch.
    #[test]
    fn the_lint_is_a_library_lint_of_info_severity() {
        let descriptor = RuleSet::CORE
            .get("unmodelled-level")
            .expect("the lint is registered in the rule table");
        assert_eq!(descriptor.kind, RuleKind::LibraryLint);
        assert_eq!(descriptor.severity, SbmlIssueSeverity::Info);
        assert!(
            !RuleSet::CORE.is_spec_rule("unmodelled-level"),
            "a lint is not a rule of the SBML standard"
        );
    }

    /// The lint fires for a published level and version this crate does not model, names the pair,
    /// and stays silent for a modelled one. The firing itself is also pinned at the crate root
    /// (`Sbml`'s test of every published root); this is the unit-level half of the same fact, where
    /// the message is the behaviour under test.
    #[test]
    fn the_lint_names_the_pair_the_document_declares() {
        // A Level 1 Version 2 document: the namespace is a published root, the pair is not modelled.
        let issues = lint_issues(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level1" level="1" version="2">
                 <model id="m"/>
               </sbml>"#,
        );
        assert_eq!(issues.len(), 1);
        let issue = issues.first().unwrap();
        assert_eq!(issue.severity(), SbmlIssueSeverity::Info);
        assert_eq!(issue.kind(), RuleKind::LibraryLint);
        assert!(
            issue.message().contains("declares SBML Level 1 Version 2"),
            "{}",
            issue.message()
        );
        // A modelled pair resolves an object model, so the lint has nothing to say.
        assert!(lint_issues(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
                     <model id="m"/>
                   </sbml>"#
        )
        .is_empty());
    }

    /// A half of the pair the document leaves out falls back to what the root's namespace pins,
    /// which is the pair the resolution rule reads. The Level 1 namespace pins no version (it
    /// covers both of the level's versions), so such a document is named by its level alone rather
    /// than with an empty version half - the missing attributes are the root rules' reports.
    #[test]
    fn a_missing_half_of_the_pair_falls_back_to_the_namespace() {
        let issues = lint_issues(r#"<sbml xmlns="http://www.sbml.org/sbml/level1"/>"#);
        assert_eq!(issues.len(), 1);
        let message = issues.first().unwrap().message();
        assert!(
            message.contains("declares SBML Level 1,"),
            "the level half comes from the namespace: {message}"
        );
        assert!(
            !message.contains("Version ,"),
            "no empty version half in the message: {message}"
        );

        // Every other published root pins a modelled pair, so a document that leaves the
        // attributes out resolves through its namespace and the lint stays silent - the fallback
        // above is about the level half only.
        assert!(lint_issues(r#"<sbml xmlns="http://www.sbml.org/sbml/level2"/>"#).is_empty());
    }
}
