//! The `partially-checked-level` lint: the document declares a level this crate reads, but checks
//! against only a small part of that level's rules.
//!
//! Level 2 documents are modelled (`docs/design/decisions.md`, D3): they open with the typed object
//! model and their attribute sets, required children and defaults are those of their own version.
//! What the crate checks of them, though, is mostly the rules Level 2 shares with Level 3: the rules
//! only Level 2 states were never implemented, so a Level 2 version is checked against roughly a fifth
//! of its rules, against nearly three quarters for Level 3 Version 2 (the per-version numbers are the
//! rows of [rule coverage](crate::documentation::rule_coverage)). A Level 2 report without errors
//! therefore says much less than a Level 3 one, and this lint says so in the report itself, where a
//! reader of an empty-looking report looks, rather than only in the documentation.
//!
//! The lint fires once per document whose declared level and version resolve to a Level 2 version.
//! A level the crate does not model at all is `unmodelled-level`'s case, and the two never fire
//! together. The corpus harness reads the Level 2 versions one at a time as W9 lands them
//! (Version 5 first), so a Level 2 document is now also a gated document: the lint is part of the
//! report the gate records for it, a reminder that a report without errors on a Level 2 document
//! says less than the same report on a Level 3 one.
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
    let message = format!(
        "The document declares SBML Level 2 Version {}, which this library reads but checks \
         against only part of the rules of that version: most of the rules that only Level 2 \
         states are not checked, so a report without errors does not mean the document is valid. \
         The rule coverage page of the library's documentation lists the rules checked for each \
         level and version.",
        declared.version()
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
