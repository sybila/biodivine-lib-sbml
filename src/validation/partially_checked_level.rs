//! The `partially-checked-level` lint: the document declares a Level 2 version, which the crate
//! models and checks against the rules of its appendices - but a report without errors on it
//! still leaves open what the rule system does not reach.
//!
//! The W9 stages of the rule-coverage programme landed the Level 2 rules: every machine-readable
//! rule the Level 2 appendices state is implemented, recorded with its reason (the module
//! documentation of [`crate::validation`](crate::documentation::validation) names the recorded
//! ids), or excluded from the programme, and the per-version numbers are the rows of
//! [rule coverage](crate::documentation::rule_coverage). What a report without errors on a Level
//! 2 document still leaves open: the recorded and excluded ids; the XML schema as a whole - the
//! crate answers a schema violation with the element-specific rule the violation actually breaks,
//! by the design the type check's module documentation states; and, at Version 1, the rules the
//! revision states inline in its main document rather than in an appendix (the coverage matrix
//! holds no Version 1 rows, and the checks that run at Version 1 are the ones the Version 1 prose
//! states). The lint says so in the report itself, where a reader of an empty-looking report
//! looks, rather than only in the documentation.
//!
//! The lint fires once per document whose declared level and version resolve to a Level 2 version.
//! A level the crate does not model at all is `unmodelled-level`'s case, and the two never fire
//! together. The corpus harness reads all five Level 2 versions (W9 landed them one at a time,
//! Version 5 first), so a Level 2 document is also a gated document: the lint is part of the report
//! the gate records for it, a reminder that a report without errors on a Level 2 document is not
//! the same claim one on a Level 3 document makes.
//!
//! Like the other library lints of this crate, it is a
//! [`LibraryLint`](crate::validation::RuleKind::LibraryLint) of
//! [`Info`](crate::SbmlIssueSeverity::Info) severity: the document is not invalid because of it.

use crate::cancellation::CancellationCheck;
use crate::constants::version::document_level_version;
use crate::xml::XmlElement;
use crate::{SbmlIssue, SbmlResult};

/// Reports the `partially-checked-level` lint for a document of a Level 2 version.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
/// current thread has fired.
pub(crate) fn validate_partially_checked_level(
    root: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    let Some(declared) = document_level_version(root) else {
        return Ok(());
    };
    if declared.level() != 2 {
        return Ok(());
    }
    let inline_rules = if declared.version() == 1 {
        " The Version 1 revision states its rules inline in its main document rather than in an \
         appendix, so the coverage matrix holds no Version 1 rows: the checks that run at Version \
         1 are the ones the Version 1 prose states."
    } else {
        ""
    };
    let message = format!(
        "The document declares SBML Level 2 Version {}, which this library reads and checks \
         against the rules of that version. A report without errors still does not mean the \
         document is valid: a small number of the rules are recorded with their reason or excluded \
         from the programme, the XML schema as a whole is not checked (the crate answers a schema \
         violation with the element-specific rule the violation actually breaks), and the rule \
         coverage page of the library's documentation lists the rules checked for each level and \
         version.{}",
        declared.version(),
        inline_rules
    );
    issues.push(SbmlIssue::new("partially-checked-level", root, message));
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::validation::RuleKind;
    use crate::{RuleSet, Sbml, SbmlIssueSeverity};

    /// The number of `partially-checked-level` issues a document reports.
    fn lint_count(document: &str) -> usize {
        Sbml::read_str(document)
            .expect("the document is well-formed XML")
            .validate()
            .expect("validation cannot be cancelled here")
            .iter()
            .filter(|issue| issue.rule() == "partially-checked-level")
            .count()
    }

    #[test]
    fn every_level_2_version_gets_the_note_once() {
        for version in 1..=5 {
            // Level 2 Version 1's namespace is the one without a version suffix.
            let namespace = match version {
                1 => "http://www.sbml.org/sbml/level2".to_string(),
                _ => format!("http://www.sbml.org/sbml/level2/version{version}"),
            };
            let document = format!(
                r#"<sbml xmlns="{namespace}" level="2" version="{version}"><model id="m"/></sbml>"#
            );
            assert_eq!(lint_count(&document), 1, "Level 2 Version {version}");
        }
    }

    #[test]
    fn level_3_and_an_unmodelled_level_do_not_get_the_note() {
        for version in 1..=2 {
            let document = format!(
                r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version{version}/core" level="3" version="{version}"><model id="m"/></sbml>"#
            );
            assert_eq!(lint_count(&document), 0, "Level 3 Version {version}");
        }
        let level_1 = r#"<sbml xmlns="http://www.sbml.org/sbml/level1" level="1" version="2"><model name="m"/></sbml>"#;
        assert_eq!(lint_count(level_1), 0);
    }

    #[test]
    fn the_note_is_an_informational_library_lint() {
        let descriptor = RuleSet::CORE
            .get("partially-checked-level")
            .expect("the lint is registered");
        assert_eq!(descriptor.kind, RuleKind::LibraryLint);
        assert_eq!(descriptor.severity, SbmlIssueSeverity::Info);
    }
}
