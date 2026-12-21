//! The version exceptions of a rule's severity and category.
//!
//! A rule row in [`RuleSet::CORE`](crate::RuleSet::CORE) states one severity and one category per
//! rule id, and the rows take their values from the newest level and version that defines the
//! rule - Level 3, in practice. The specification states different values for the same rule at
//! another level and version: the unit-consistency and SBO-branch rules (`105xx`, `107xx`) are
//! *validation* rules of the Level 2 appendices rather than the consistency rules of Level 3, the
//! declared-unit rules (`20507` to `20509`, `20608`) are validation rules of Level 2 rather than
//! modeling practices, and several rules state a different severity there too (the suite's Level 2
//! expectation files are the measurement: `10511`, say, is an Error of Level 2 Versions 2 and 3
//! and a Warning from Version 4 on, and the formula-type rules are Warnings of Level 2 Version 1).
//!
//! The exceptions live here rather than in the rule rows because a row holds one value per id
//! while an exception holds one per rule *and* version. The table is consulted in two places, and
//! only there:
//!
//!   * at issue creation ([`SbmlIssue::new`](crate::SbmlIssue::new) and
//!     [`SbmlIssue::new_in`](crate::SbmlIssue::new_in)), which reads the document's level and
//!     version from the reported element and applies the matching exception to the severity and
//!     the category the descriptor states;
//!   * by a [`ValidationProfile`](crate::ValidationProfile), through the issue's own category:
//!     the report filter asks [`includes_id`](crate::ValidationProfile::includes_id) of the issue's
//!     category, which for a Level 2 issue is the category the table states, so a profile that
//!     leaves a category out filters the Level 2 issues of that category exactly as it filters
//!     the Level 3 ones. The work-skipping of
//!     [`enabled_for`](crate::ValidationProfile::enabled_for) decides before any document version
//!     is read, so it runs an analysis when the profile keeps the row's category *or* any category
//!     this table states for one of its rules: a profile that keeps the Validation category runs
//!     the declared-unit analysis, whose Level 2 issues carry that category, and the report filter
//!     then drops the Level 3 issues it does not keep (the test in `src/validation/profile.rs`
//!     pins both halves).
//!
//! The table states no Level 3 rows: the Level 3 values are the rows' own values, and a test pins
//! that no row applies at Level 3, so the Level 3 report cannot move through it. The values are
//! the suite's expectation files; a test pins the table against them over the whole corpus
//! (skipped when the suite is not unpacked), so an exception cannot drift from the documents it
//! was taken from.

use crate::constants::version::LevelVersion;
use crate::{RuleCategory, SbmlIssueSeverity};

/// One exception: the severity and/or the category a rule states at some versions of the
/// specification, in place of the values of its row.
///
/// A `None` field states no exception - the row's own value stands for it.
pub(crate) struct SeverityException {
    /// The rule id the exception applies to.
    pub rule: &'static str,
    /// The level-and-version pairs the exception applies to.
    pub versions: &'static [LevelVersion],
    /// The severity the rule states at those versions, or `None` for no exception.
    pub severity: Option<SbmlIssueSeverity>,
    /// The category the rule states at those versions, or `None` for no exception.
    pub category: Option<RuleCategory>,
}

impl SeverityException {
    /// A row that states a severity only.
    const fn severity(
        rule: &'static str,
        versions: &'static [LevelVersion],
        s: SbmlIssueSeverity,
    ) -> Self {
        SeverityException {
            rule,
            versions,
            severity: Some(s),
            category: None,
        }
    }

    /// A row that states a category only.
    const fn category(
        rule: &'static str,
        versions: &'static [LevelVersion],
        c: RuleCategory,
    ) -> Self {
        SeverityException {
            rule,
            versions,
            severity: None,
            category: Some(c),
        }
    }
}

/// Every Level 2 version the crate models, in ascending order.
const L2_ALL: &[LevelVersion] = &[
    LevelVersion::L2V1,
    LevelVersion::L2V2,
    LevelVersion::L2V3,
    LevelVersion::L2V4,
    LevelVersion::L2V5,
];

/// Level 2 Versions 2 to 5 (the versions whose text states the `105xx`/`107xx` rules).
const L2_V2_PLUS: &[LevelVersion] = &[
    LevelVersion::L2V2,
    LevelVersion::L2V3,
    LevelVersion::L2V4,
    LevelVersion::L2V5,
];

/// Level 2 Versions 1 to 3 - the versions whose suite documents state the Error severity of the
/// `105xx` family (Version 4 turned the family into Warnings, which the rows already carry).
/// Version 1 states no numbered rule (the coverage matrix holds no Version 1 row), but the
/// Version 1 prose states the unit requirements and the suite's Version 1 documents pin the
/// severity - W9 adjudicated the missing rows in favour of the prose and the suite, as it did
/// for the checks themselves.
const L2_V1_TO_V3: &[LevelVersion] = &[LevelVersion::L2V1, LevelVersion::L2V2, LevelVersion::L2V3];

/// Level 2 Versions 2 and 3 - the versions whose suite documents state the Error severity of the
/// `107xx` family (Version 4 turned the family into Warnings, which the rows already carry).
const L2_V2_V3: &[LevelVersion] = &[LevelVersion::L2V2, LevelVersion::L2V3];

/// Level 2 Version 3 alone - the first version whose text states `10561` to `10563` and
/// `10712`/`10713`/`10716`/`10717`.
const L2_V3: &[LevelVersion] = &[LevelVersion::L2V3];

/// Level 2 Version 1 alone - the version whose suite documents state the Warning severity of the
/// formula-type and graph rules.
const L2_V1: &[LevelVersion] = &[LevelVersion::L2V1];

/// The exceptions of the rule table, one row per (rule, value, version set).
///
/// A rule holds two rows - one for the severity, one for the category - when the two cover
/// different version sets; [`exceptions_for`] merges what matches. The rows are grouped by
/// family; the group comments name the shape the rows share, which the tests pin against the
/// suite's expectation files.
pub(crate) static SEVERITY_EXCEPTIONS: &[SeverityException] = &[
    // The formula-type rules (`10209` to `10213`) and the two graph rules (`10601`, `21212`):
    // Errors of Level 3 and of Level 2 Versions 2 to 5, Warnings of Level 2 Version 1 (the
    // suite's `l2v1` expectation files). Their categories need no row: the Level 2 appendices
    // state them as validation rules, which is what the rows carry.
    SeverityException::severity("10209", L2_V1, SbmlIssueSeverity::Warning),
    SeverityException::severity("10211", L2_V1, SbmlIssueSeverity::Warning),
    SeverityException::severity("10213", L2_V1, SbmlIssueSeverity::Warning),
    SeverityException::severity("10214", L2_V1, SbmlIssueSeverity::Warning),
    SeverityException::severity("10216", L2_V1, SbmlIssueSeverity::Warning),
    SeverityException::severity("21212", L2_V1, SbmlIssueSeverity::Warning),
    SeverityException::severity("10601", L2_V1, SbmlIssueSeverity::Warning),
    // 10212 carries the Warning of Level 2 Version 1 on top of the category row below: the
    // Level 3 Version 2 appendix states it as a consistency rule, the Level 2 appendices as a
    // validity rule.
    SeverityException::severity("10212", L2_V1, SbmlIssueSeverity::Warning),
    SeverityException::category("10212", L2_ALL, RuleCategory::Validation),
    // 10218 (the malformed-MathML rule): the suite's Version 1 documents state it as a Warning
    // (the rows carry the Level 3 Error), as they state 10209-10213 at Version 1.
    SeverityException::severity("10218", L2_V1, SbmlIssueSeverity::Warning),
    // The unit-consistency family (`105xx`): validation rules of the Level 2 appendices, Errors
    // of Level 2 Versions 2 and 3, Warnings from Version 4 on (the rows carry the Level 3
    // values: Consistency, Warning). `10561` to `10563` state no Version 2 text, so their
    // exceptions start at Version 3, as their checks do. The checks run at Level 2 Version 1
    // too (its prose states the unit requirements without the rule numbers): the rules whose
    // suite Version 1 documents expect an Error carry a Version 1 row (`L2_V1_TO_V3`), and the
    // rest need none - `10501`'s Version 1 documents expect the Warning its row carries, and
    // `10521` to `10523` cannot fire there, because Version 1 has no initial assignments.
    SeverityException::severity("10501", L2_V2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10501", L2_ALL, RuleCategory::Validation),
    SeverityException::severity("10511", L2_V1_TO_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10511", L2_ALL, RuleCategory::Validation),
    SeverityException::severity("10512", L2_V1_TO_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10512", L2_ALL, RuleCategory::Validation),
    SeverityException::severity("10513", L2_V1_TO_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10513", L2_ALL, RuleCategory::Validation),
    SeverityException::severity("10521", L2_V2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10521", L2_ALL, RuleCategory::Validation),
    SeverityException::severity("10522", L2_V2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10522", L2_ALL, RuleCategory::Validation),
    SeverityException::severity("10523", L2_V2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10523", L2_ALL, RuleCategory::Validation),
    SeverityException::severity("10531", L2_V1_TO_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10531", L2_ALL, RuleCategory::Validation),
    SeverityException::severity("10532", L2_V1_TO_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10532", L2_ALL, RuleCategory::Validation),
    SeverityException::severity("10533", L2_V1_TO_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10533", L2_ALL, RuleCategory::Validation),
    SeverityException::severity("10541", L2_V1_TO_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10541", L2_ALL, RuleCategory::Validation),
    SeverityException::severity("10551", L2_V1_TO_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10551", L2_ALL, RuleCategory::Validation),
    SeverityException::severity("10561", L2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10561", L2_V3_PLUS, RuleCategory::Validation),
    SeverityException::severity("10562", L2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10562", L2_V3_PLUS, RuleCategory::Validation),
    SeverityException::severity("10563", L2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10563", L2_V3_PLUS, RuleCategory::Validation),
    // The SBO-branch rules (`107xx`): validation rules of the Level 2 appendices (Consistency at
    // Level 3), Errors of Level 2 Versions 2 and 3, Warnings from Version 4 on. `10712`, `10713`,
    // `10716` and `10717` state no Version 2 text, so their exceptions start at Version 3, as
    // their branch rows do.
    SeverityException::severity("10701", L2_V2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10701", L2_V2_PLUS, RuleCategory::Validation),
    SeverityException::severity("10702", L2_V2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10702", L2_V2_PLUS, RuleCategory::Validation),
    SeverityException::severity("10703", L2_V2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10703", L2_V2_PLUS, RuleCategory::Validation),
    SeverityException::severity("10704", L2_V2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10704", L2_V2_PLUS, RuleCategory::Validation),
    SeverityException::severity("10705", L2_V2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10705", L2_V2_PLUS, RuleCategory::Validation),
    SeverityException::severity("10706", L2_V2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10706", L2_V2_PLUS, RuleCategory::Validation),
    SeverityException::severity("10707", L2_V2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10707", L2_V2_PLUS, RuleCategory::Validation),
    SeverityException::severity("10708", L2_V2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10708", L2_V2_PLUS, RuleCategory::Validation),
    SeverityException::severity("10709", L2_V2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10709", L2_V2_PLUS, RuleCategory::Validation),
    SeverityException::severity("10710", L2_V2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10710", L2_V2_PLUS, RuleCategory::Validation),
    SeverityException::severity("10711", L2_V2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10711", L2_V2_PLUS, RuleCategory::Validation),
    SeverityException::severity("10712", L2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10712", L2_V3_PLUS, RuleCategory::Validation),
    SeverityException::severity("10713", L2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10713", L2_V3_PLUS, RuleCategory::Validation),
    SeverityException::severity("10716", L2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10716", L2_V3_PLUS, RuleCategory::Validation),
    SeverityException::severity("10717", L2_V3, SbmlIssueSeverity::Error),
    SeverityException::category("10717", L2_V3_PLUS, RuleCategory::Validation),
    // `10714` and `10715`, the CompartmentType and SpeciesType: stated at Level 2 Versions 3 to 5
    // alone (the two classes do not exist at Level 3 and the table states no row for them there).
    // Their rows carry the Error of a validation rule without a Level 3 document, which is what
    // Version 3 states; Versions 4 and 5 state the Warning, so only those two versions need a
    // row. The category needs none: the Level 2 appendices state them as validation rules, which
    // is what the rows carry.
    SeverityException::severity("10714", L2_V4_PLUS, SbmlIssueSeverity::Warning),
    SeverityException::severity("10715", L2_V4_PLUS, SbmlIssueSeverity::Warning),
    // The declared-unit rules (`20507` to `20509`, `20608`): validation rules of the Level 2
    // appendices (modeling practices at Level 3), Errors at every Level 2 version - the Version 1
    // specification states no numbered rule of them, but its prose states the requirements (the
    // compartment-units and species-units sections) and the suite's Version 1 documents expect the
    // reports, so W9.1 turned the checks on at Version 1 too (the module documentation of
    // `declared_units.rs` names the adjudication).
    SeverityException {
        rule: "20507",
        versions: L2_ALL,
        severity: Some(SbmlIssueSeverity::Error),
        category: Some(RuleCategory::Validation),
    },
    SeverityException {
        rule: "20508",
        versions: L2_ALL,
        severity: Some(SbmlIssueSeverity::Error),
        category: Some(RuleCategory::Validation),
    },
    SeverityException {
        rule: "20509",
        versions: L2_ALL,
        severity: Some(SbmlIssueSeverity::Error),
        category: Some(RuleCategory::Validation),
    },
    SeverityException {
        rule: "20608",
        versions: L2_ALL,
        severity: Some(SbmlIssueSeverity::Error),
        category: Some(RuleCategory::Validation),
    },
    // The W9.4 reaction rules: the suite's Version 1 documents state a Warning severity where
    // the rows carry the Error of the validation rules - the Version 1 expectation files carry
    // the bracketed note that the Version 1 text does not define the shape as an error while
    // other Levels and Versions do (`21124` and `21131`), the W9.1 reading of the Version 1
    // documents. Their categories need no row: the Level 2 appendices state them as validation
    // rules, which is what the rows carry.
    SeverityException::severity("21124", L2_V1, SbmlIssueSeverity::Warning),
    SeverityException::severity("21131", L2_V1, SbmlIssueSeverity::Warning),
];

/// Level 2 Versions 3 to 5 - the versions whose text states `10561` to `10563` and
/// `10712`/`10713`/`10716`/`10717`.
const L2_V3_PLUS: &[LevelVersion] = &[LevelVersion::L2V3, LevelVersion::L2V4, LevelVersion::L2V5];

/// Level 2 Versions 4 and 5 - the versions whose text states the material-entity branch of
/// `10714`/`10715` as a Warning.
const L2_V4_PLUS: &[LevelVersion] = &[LevelVersion::L2V4, LevelVersion::L2V5];

/// The exceptions that apply to `id` at `level_version`, merged: the severity of the first
/// matching row that states one, the category of the first that states one.
///
/// Returns `None` when no row matches, which is the answer for every Level 3 document and for
/// every rule the table does not name.
/// The categories the table states for `id` at any level and version: the categories an issue of
/// the rule can carry beyond the one of its row. The work-skipping of
/// [`enabled_for`](crate::ValidationProfile::enabled_for) asks this, so that a profile that keeps
/// one of them runs the analysis that may report it.
pub(crate) fn exception_categories(id: &str) -> impl Iterator<Item = RuleCategory> + '_ {
    SEVERITY_EXCEPTIONS
        .iter()
        .filter(move |exception| exception.rule == id)
        .filter_map(|exception| exception.category)
}

pub(crate) fn exceptions_for(
    id: &str,
    level_version: LevelVersion,
) -> Option<(Option<SbmlIssueSeverity>, Option<RuleCategory>)> {
    let mut severity = None;
    let mut category = None;
    for exception in SEVERITY_EXCEPTIONS {
        if exception.rule != id || !exception.versions.contains(&level_version) {
            continue;
        }
        severity = severity.or(exception.severity);
        category = category.or(exception.category);
    }
    if severity.is_none() && category.is_none() {
        None
    } else {
        Some((severity, category))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation::RuleSet;

    /// The expected severity of a rule at a level-and-version, from the suite's expectation
    /// files: the majority of the `Severity` lines the documents of that rule and version state
    /// for the rule. `None` when the suite has no expectation file for the pair.
    fn suite_severity(rule: &str, level: u32, version: u32) -> Option<&'static str> {
        let corpus = std::path::Path::new("syntactic");
        let dir = corpus.join(rule);
        let suffix = format!("-l{level}v{version}.xml");
        let mut errors = 0usize;
        let mut warnings = 0usize;
        for entry in std::fs::read_dir(&dir).ok()? {
            let name = entry.unwrap().file_name().into_string().unwrap();
            if !name.ends_with(&suffix) {
                continue;
            }
            let expectation = std::fs::read_to_string(
                dir.join(name.strip_suffix(".xml").unwrap_or(&name).to_string() + ".txt"),
            )
            .ok()?;
            let mut last: Option<String> = None;
            for line in expectation.lines() {
                let Some((key, value)) = line.split_once(':') else {
                    continue;
                };
                let (key, value) = (key.trim(), value.trim());
                if key == "Validation id" {
                    last = Some(value.to_string());
                } else if key == "Severity" {
                    if last.as_deref() == Some(rule) {
                        match value {
                            "Error" => errors += 1,
                            "Warning" => warnings += 1,
                            _ => {}
                        }
                    }
                    last = None;
                }
            }
        }
        if errors == 0 && warnings == 0 {
            None
        } else if errors >= warnings {
            Some("Error")
        } else {
            Some("Warning")
        }
    }

    /// The severity string a `SbmlIssueSeverity` prints as in an expectation file.
    fn severity_name(severity: SbmlIssueSeverity) -> &'static str {
        match severity {
            SbmlIssueSeverity::Error => "Error",
            SbmlIssueSeverity::Warning => "Warning",
            SbmlIssueSeverity::Info => "Informational",
        }
    }

    /// Every rule the table names is a rule of [`RuleSet::CORE`], and every version set of every
    /// row is a Level 2 set: the table states no Level 3 exception, so the Level 3 report cannot
    /// move through it.
    #[test]
    fn every_row_names_a_core_rule_and_states_no_level_3_version() {
        assert!(!SEVERITY_EXCEPTIONS.is_empty());
        for exception in SEVERITY_EXCEPTIONS {
            assert!(
                RuleSet::CORE.get(exception.rule).is_some(),
                "the table names rule {} which the rule table does not describe",
                exception.rule
            );
            assert!(
                exception.severity.is_some() || exception.category.is_some(),
                "the row of rule {} states neither value",
                exception.rule
            );
            for level_version in exception.versions {
                assert_eq!(
                    level_version.level(),
                    2,
                    "the row of rule {} states a Level 3 exception",
                    exception.rule
                );
            }
        }
    }

    /// The severity values of the table are the values the suite's expectation files state: for
    /// every row and every version it names, the majority of the expectation files of that rule
    /// and version state the severity the row states (a majority, because the odd expectation -
    /// the two `80701` documents that list `10501` as a Warning under a message of the `10502`
    /// shape - is a known difference, not a drift of the table).
    ///
    /// The suite must be unpacked in `syntactic/`; a run without it skips the test, like the
    /// gates that read it.
    #[test]
    fn the_severity_values_agree_with_the_suite_expectation_files() {
        if !std::path::Path::new("syntactic").is_dir() {
            eprintln!("skipped: the syntactic suite is not unpacked in `syntactic/`");
            return;
        }
        let mut checked = 0usize;
        for exception in SEVERITY_EXCEPTIONS {
            let Some(exception_severity) = exception.severity else {
                continue;
            };
            for level_version in exception.versions {
                if let Some(expected) = suite_severity(
                    exception.rule,
                    level_version.level(),
                    level_version.version(),
                ) {
                    assert_eq!(
                        severity_name(exception_severity),
                        expected,
                        "rule {} at Level {} Version {}: the table states {}, the suite's \
                         expectation files state {}",
                        exception.rule,
                        level_version.level(),
                        level_version.version(),
                        severity_name(exception_severity),
                        expected
                    );
                    checked += 1;
                }
            }
        }
        assert!(
            checked > 30,
            "the table was pinned against only {checked} rule-version pairs"
        );
    }

    /// The sample the brief names: the unit and SBO rules are Errors of Level 2 Versions 2 and 3
    /// and Warnings from Version 4 on, the declared-unit rules are Errors at every Level 2
    /// version that states them, and the formula-type rules are Warnings of Level 2 Version 1.
    /// The test reads the expectation files themselves, so it fails when the suite moves under
    /// the table.
    #[test]
    fn the_named_family_shapes_hold_in_the_expectation_files() {
        if !std::path::Path::new("syntactic").is_dir() {
            eprintln!("skipped: the syntactic suite is not unpacked in `syntactic/`");
            return;
        }
        // (rule, level, version, expected severity in the suite)
        let pins: &[(&str, u32, u32, &str)] = &[
            ("10511", 2, 2, "Error"),
            ("10511", 2, 3, "Error"),
            ("10511", 2, 4, "Warning"),
            ("10511", 2, 5, "Warning"),
            ("10531", 2, 2, "Error"),
            ("10531", 2, 3, "Error"),
            ("10531", 2, 4, "Warning"),
            ("10561", 2, 3, "Error"),
            ("10561", 2, 4, "Warning"),
            ("10701", 2, 2, "Error"),
            ("10701", 2, 3, "Error"),
            ("10701", 2, 4, "Warning"),
            ("10701", 2, 5, "Warning"),
            ("10712", 2, 3, "Error"),
            ("10712", 2, 4, "Warning"),
            ("20507", 2, 2, "Error"),
            ("20508", 2, 4, "Error"),
            ("20608", 2, 5, "Error"),
            ("10209", 2, 1, "Warning"),
            ("10209", 2, 2, "Error"),
            ("10212", 2, 1, "Warning"),
            ("10601", 2, 1, "Warning"),
            ("21212", 2, 1, "Warning"),
        ];
        for (rule, level, version, expected) in pins {
            assert_eq!(
                suite_severity(rule, *level, *version),
                Some(*expected),
                "rule {rule} at Level {level} Version {version}: the expectation files moved"
            );
        }
        // And the table states the same values for them.
        for (rule, level, version, expected) in pins {
            let level_version = match (*level, *version) {
                (2, 1) => LevelVersion::L2V1,
                (2, 2) => LevelVersion::L2V2,
                (2, 3) => LevelVersion::L2V3,
                (2, 4) => LevelVersion::L2V4,
                (2, 5) => LevelVersion::L2V5,
                _ => unreachable!(),
            };
            if let Some((Some(severity), _)) = exceptions_for(rule, level_version) {
                assert_eq!(
                    severity_name(severity),
                    *expected,
                    "the table disagrees with the pins for {rule}"
                );
            }
        }
    }

    /// `exceptions_for` merges the rows that match and answers `None` for everything else: a
    /// Level 3 document, a rule the table does not name, and a Level 2 version no row states.
    #[test]
    fn exceptions_for_merges_the_matching_rows_and_none_for_the_rest() {
        // 10511 at Level 2 Version 2: Error (the row) and Validation (the category row).
        assert_eq!(
            exceptions_for("10511", LevelVersion::L2V2),
            Some((
                Some(SbmlIssueSeverity::Error),
                Some(RuleCategory::Validation)
            ))
        );
        // 10511 at Level 2 Version 4: no severity row states it (the row's Warning stands), the
        // category row does.
        assert_eq!(
            exceptions_for("10511", LevelVersion::L2V4),
            Some((None, Some(RuleCategory::Validation)))
        );
        // 10561 at Level 2 Version 2: no row states it - the rule has no Version 2 text.
        assert_eq!(exceptions_for("10561", LevelVersion::L2V2), None);
        // 10209 at Level 2 Version 1: Warning, and no category row.
        assert_eq!(
            exceptions_for("10209", LevelVersion::L2V1),
            Some((Some(SbmlIssueSeverity::Warning), None))
        );
        // Every Level 3 pair and every unlisted rule: nothing.
        for level_version in [LevelVersion::L3V1, LevelVersion::L3V2] {
            assert_eq!(exceptions_for("10511", level_version), None);
            assert_eq!(exceptions_for("10209", level_version), None);
            assert_eq!(exceptions_for("20507", level_version), None);
        }
        assert_eq!(exceptions_for("10202", LevelVersion::L2V1), None);
        assert_eq!(exceptions_for("myext-rule", LevelVersion::L2V2), None);
    }
}
