//! The category of a rule, and the profile a validation run filters by.
//!
//! Every rule of the table ([`RuleSet::CORE`](crate::RuleSet::CORE)) states what *kind* of
//! requirement it is in its [category](RuleDescriptor::category) field
//! ([`RuleCategory`]): the specification's own three - a validity rule, a consistency rule, a
//! modeling-practice rule - plus the library's own diagnostics. The field is data like the
//! severity: [`RuleDescriptor::new`] assigns it from the rule's kind (a specification rule starts
//! as [`RuleCategory::Validation`], a lint is [`RuleCategory::Diagnostic`]), and a test holds the
//! table's categories against the `kind` column of the coverage matrix
//! (`spec-coverage/rules.csv`), so a category cannot drift from the specification's statement.
//!
//! The category is what a [`ValidationProfile`] filters on: a caller that only wants to know
//! "is this legal SBML?" asks [`ValidationProfile::validity`], a caller that wants every rule asks
//! [`ValidationProfile::complete`], and the default - [`ValidationProfile::recommended`], which
//! [`Sbml::validate`](crate::Sbml::validate) runs with - leaves out the rules whose reports are
//! noise for most documents (today: the undeclared-unit rules). The profile is also what lets a
//! validation call *skip* work: an analysis whose rules the profile excludes entirely is not run.

use std::fmt::Display;

use crate::validation::{severity_exceptions, RuleDescriptor, RuleSet};

/// What kind of requirement a rule states: one of the three the SBML specification gives its
/// rules, plus the diagnostics this library raises on its own initiative.
///
/// The specification distinguishes three kinds of rule, and the coverage matrix
/// (`spec-coverage/rules.csv`) states the kind of every rule it lists in its `kind` column; the
/// rule table of this crate stores the same statement in the [category](RuleDescriptor::category)
/// of every descriptor, and a test compares the two, newest level and version of a rule first.
/// A library lint - a diagnostic no rule of the standard states - is
/// [`RuleCategory::Diagnostic`].
#[non_exhaustive]
#[derive(Debug, Copy, Clone, Hash, Eq, PartialEq)]
pub enum RuleCategory {
    /// A validity rule: a requirement a document must meet to be a correct instance of the
    /// specification (the specification prints these as *validity rules*).
    Validation,
    /// A consistency rule: a requirement the specification states with "should" rather than
    /// "must" (the specification prints these as *consistency rules*).
    Consistency,
    /// A modeling-practice rule: a requirement about how a model is built rather than whether it
    /// parses (the specification prints these as *modeling practices*).
    Modeling,
    /// A diagnostic of this library rather than a rule of the standard: a lint, reported with a
    /// [`RuleKind::LibraryLint`](crate::RuleKind::LibraryLint) kind.
    Diagnostic,
}

impl Display for RuleCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            RuleCategory::Validation => "validation",
            RuleCategory::Consistency => "consistency",
            RuleCategory::Modeling => "modeling",
            RuleCategory::Diagnostic => "diagnostic",
        };
        f.write_str(name)
    }
}

/// The category the `kind` column of the coverage matrix states, with the fallback for the rows
/// whose kind the matrix does not resolve (`unknown` for a level whose appendix does not print one,
/// and `-` for a row that is not a rule at all): a rule of the specification whose kind the matrix
/// does not state starts as a validity rule, exactly as [`RuleDescriptor::new`] assigns it.
#[cfg(test)]
pub(crate) fn category_of_kind(kind: &str) -> RuleCategory {
    match kind {
        "consistency" => RuleCategory::Consistency,
        "modeling" => RuleCategory::Modeling,
        _ => RuleCategory::Validation,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation::RuleKind;

    /// The category a specification rule gets when the coverage matrix does not state its kind.
    #[test]
    fn a_kind_the_matrix_does_not_resolve_starts_as_a_validity_rule() {
        assert_eq!(category_of_kind("validation"), RuleCategory::Validation);
        assert_eq!(category_of_kind("unknown"), RuleCategory::Validation);
        assert_eq!(category_of_kind("-"), RuleCategory::Validation);
        assert_eq!(category_of_kind("consistency"), RuleCategory::Consistency);
        assert_eq!(category_of_kind("modeling"), RuleCategory::Modeling);
    }

    /// The constructor's documented contract: a specification rule starts as a validity rule, a
    /// lint is a diagnostic, and [`RuleDescriptor::with_category`] states another.
    #[test]
    fn the_constructor_assigns_the_category_from_the_kind() {
        let rule = RuleDescriptor::new(
            "99999",
            RuleKind::SpecRule,
            crate::SbmlIssueSeverity::Error,
            "A test rule.",
        );
        assert_eq!(rule.category, RuleCategory::Validation);

        let lint = RuleDescriptor::new(
            "test-lint",
            RuleKind::LibraryLint,
            crate::SbmlIssueSeverity::Info,
            "A test lint.",
        );
        assert_eq!(lint.category, RuleCategory::Diagnostic);

        assert_eq!(
            rule.with_category(RuleCategory::Modeling).category,
            RuleCategory::Modeling
        );
        // Everything else about the descriptor survives the change of category.
        let changed = rule.with_category(RuleCategory::Modeling);
        assert_eq!(changed.id, rule.id);
        assert_eq!(changed.kind, rule.kind);
        assert_eq!(changed.severity, rule.severity);
        assert_eq!(changed.summary, rule.summary);
    }

    /// A descriptor of the category under test: the constructors of this module build the
    /// specification-rule categories the table does not hold yet (no consistency or modeling rule
    /// is in it today), and the profile is tested over those as much as over the real ones.
    fn descriptor_of(id: &'static str, kind: RuleKind, category: RuleCategory) -> RuleDescriptor {
        RuleDescriptor::new(id, kind, crate::SbmlIssueSeverity::Error, "A test rule.")
            .with_category(category)
    }

    /// `recommended()` leaves out exactly the seven ids of [`RECOMMENDED_EXCLUDED_RULES`], and
    /// every other rule of the table - every rule the crate checks today - is in.
    #[test]
    fn recommended_leaves_out_exactly_the_seven_undeclared_unit_rules() {
        let profile = ValidationProfile::recommended();
        for rule in RuleSet::CORE.rules() {
            let excluded = RECOMMENDED_EXCLUDED_RULES.contains(&rule.id);
            assert_eq!(
                profile.includes(rule),
                !excluded,
                "rule {} is {} in the recommended profile",
                rule.id,
                if excluded { "out" } else { "in" }
            );
        }
        // The seven are absent from the table today (the rule-coverage stages add them); a
        // descriptor that carries one of their ids is out all the same, which is what the
        // constant states for the day they land.
        for id in RECOMMENDED_EXCLUDED_RULES {
            let rule = descriptor_of(id, RuleKind::SpecRule, RuleCategory::Modeling);
            assert!(
                !profile.includes(&rule),
                "{id} is out of the recommended profile"
            );
        }
        // And the default is the recommended profile.
        assert!(!ValidationProfile::default().includes(&descriptor_of(
            "20511",
            RuleKind::SpecRule,
            RuleCategory::Modeling
        )));
    }

    /// `validity()` reports the validity rules and the library's diagnostics, and none of the
    /// consistency or modeling rules; `complete()` reports every rule.
    #[test]
    fn validity_reports_the_validity_and_diagnostic_rules_only() {
        let validity = ValidationProfile::validity();
        assert!(validity.includes(&descriptor_of(
            "10102",
            RuleKind::SpecRule,
            RuleCategory::Validation
        )));
        assert!(validity.includes(&descriptor_of(
            "SANITY_CHECK",
            RuleKind::LibraryLint,
            RuleCategory::Diagnostic
        )));
        assert!(!validity.includes(&descriptor_of(
            "10601",
            RuleKind::SpecRule,
            RuleCategory::Consistency
        )));
        assert!(!validity.includes(&descriptor_of(
            "20511",
            RuleKind::SpecRule,
            RuleCategory::Modeling
        )));
        let complete = ValidationProfile::complete();
        for category in [
            RuleCategory::Validation,
            RuleCategory::Consistency,
            RuleCategory::Modeling,
            RuleCategory::Diagnostic,
        ] {
            assert!(complete.includes(&descriptor_of("x", RuleKind::SpecRule, category)));
        }
    }

    /// `named()` reads the three profiles by name and nothing else.
    #[test]
    fn named_reads_the_three_profiles_by_name() {
        assert!(ValidationProfile::named("validity").is_some());
        assert!(ValidationProfile::named("recommended").is_some());
        assert!(ValidationProfile::named("complete").is_some());
        assert!(ValidationProfile::named("Validity").is_none());
        assert!(ValidationProfile::named("").is_none());
        let complete = ValidationProfile::named("complete").unwrap();
        assert!(complete.includes(&descriptor_of(
            "10601",
            RuleKind::SpecRule,
            RuleCategory::Consistency
        )));
    }

    /// A rule setting beats a category setting whatever the order of the calls, and within one
    /// level the last call wins.
    #[test]
    fn rule_settings_beat_category_settings_and_the_last_call_wins() {
        let modeling = descriptor_of("20511", RuleKind::SpecRule, RuleCategory::Modeling);
        // Category first, rule second: the rule wins.
        let profile = ValidationProfile::complete()
            .without_category(RuleCategory::Modeling)
            .with_rule("20511");
        assert!(profile.includes(&modeling));
        // Rule first, category second: the rule still wins.
        let profile = ValidationProfile::complete()
            .with_rule("20511")
            .without_category(RuleCategory::Modeling);
        assert!(profile.includes(&modeling));
        // Within the rule settings the last call wins, in both directions.
        let profile = ValidationProfile::recommended()
            .with_rule("20511")
            .without_rule("20511");
        assert!(!profile.includes(&modeling));
        let profile = ValidationProfile::validity().with_category(RuleCategory::Modeling);
        assert!(profile.includes(&modeling));
    }

    /// An id the crate does not know is kept and has no effect: it never matches a rule of the
    /// table, and a profile that names it still reports everything else.
    #[test]
    fn unknown_rule_ids_are_kept_with_no_effect() {
        let profile = ValidationProfile::complete()
            .with_rule("myext-empty-list")
            .without_rule("myext-other");
        // A rule of the table is untouched by the unknown settings.
        for rule in RuleSet::CORE.rules() {
            assert!(profile.includes(rule), "{} is still in", rule.id);
        }
        // An extension's descriptor of the named ids answers the setting.
        let known = descriptor_of(
            "myext-empty-list",
            RuleKind::SpecRule,
            RuleCategory::Validation,
        );
        assert!(profile.includes(&known));
        let excluded = descriptor_of("myext-other", RuleKind::SpecRule, RuleCategory::Validation);
        assert!(!profile.includes(&excluded));
    }

    /// The two lints that say a part of the document was not checked survive the removal of the
    /// [`RuleCategory::Diagnostic`] category; only `without_rule` with their id removes them, and
    /// the other lints go with the category.
    #[test]
    fn the_incomplete_lints_survive_the_removal_of_the_diagnostic_category() {
        let profile = ValidationProfile::complete().without_category(RuleCategory::Diagnostic);
        for id in REPORT_INCOMPLETE_LINTS {
            let lint = descriptor_of(id, RuleKind::LibraryLint, RuleCategory::Diagnostic);
            assert!(
                profile.includes(&lint),
                "{id} survives the category removal"
            );
        }
        let lint = descriptor_of(
            "unused-namespace",
            RuleKind::LibraryLint,
            RuleCategory::Diagnostic,
        );
        assert!(
            !profile.includes(&lint),
            "the other lints go with the category"
        );
        // …and `without_rule` with their id removes them, as the brief states.
        let profile = profile
            .without_rule("SANITY_CHECK")
            .without_rule("not-validated");
        for id in REPORT_INCOMPLETE_LINTS {
            let lint = descriptor_of(id, RuleKind::LibraryLint, RuleCategory::Diagnostic);
            assert!(!profile.includes(&lint), "without_rule removes {id}");
        }
    }

    /// `enabled_for` answers whether an analysis runs: an id the rule set does not describe
    /// counts as enabled (an extension's rule, or one the table has not acquired yet), and an
    /// analysis is enabled as soon as one of its ids is.
    #[test]
    fn enabled_for_skips_an_analysis_whose_rules_are_all_excluded() {
        let profile = ValidationProfile::complete().without_rule("unused-namespace");
        assert!(!profile.enabled_for(RuleSet::CORE, &["unused-namespace"]));
        assert!(profile.enabled_for(RuleSet::CORE, &["unused-namespace", "10102"]));
        // An id the table does not describe is enabled, not skipped.
        assert!(profile.enabled_for(RuleSet::CORE, &["myext-rule"]));
    }

    /// The fixed sample of suite documents the filtering tests run over, in the order the tests
    /// read them. The sample is deterministic so that a later stage that changes a check can tell
    /// whether the filtering changed with it; it spans the packages the suite carries (core, fbc,
    /// comp, layout, qual, multi, groups), a Level 1 document (`unmodelled-level`), a Level 2
    /// document (`partially-checked-level`) and a document whose walk stops at a `not-validated`
    /// note. The suite must be unpacked in `syntactic/` (the repository's `.gitignore` keeps it
    /// out of the checkout); a run without the suite skips the test, like the gates that read it.
    const FILTERING_SAMPLE: &[&str] = &[
        "syntactic/10102/10102-fail-01-02-sev2-l1v1.xml",
        "syntactic/10102/10102-fail-01-29-sev2-l3v2.xml",
        "syntactic/10214/10214-fail-01-01-sev2-l2v2.xml",
        "syntactic/20517/20517-fail-01-04-sev2-l3v2.xml",
        "syntactic/20517/20517-pass-00-03-sev1-l3v2.xml",
        "syntactic/fbc-20205/fbc-20205-fail-01-01-sev2-l3v1.xml",
        "syntactic/comp-20615/comp-20615-fail-01-01-sev2-l3v1.xml",
        "syntactic/layout-20402/layout-20402-fail-01-01-sev2-l3v1.xml",
        "syntactic/qual-20301/qual-20301-fail-01-01-sev2-l3v1.xml",
        "syntactic/multi-20101/multi-20101-fail-01-01-sev2-l3v1.xml",
        "syntactic/groups-20101/groups-20101-fail-01-01-sev2-l3v1.xml",
    ];

    /// The profiles the filtering test runs, with the name the failure message spells them by.
    fn filtering_profiles() -> Vec<(&'static str, ValidationProfile)> {
        vec![
            ("complete", ValidationProfile::complete()),
            ("recommended", ValidationProfile::recommended()),
            ("validity", ValidationProfile::validity()),
            ("default", ValidationProfile::default()),
            (
                "named complete",
                ValidationProfile::named("complete").unwrap(),
            ),
            (
                "named validity",
                ValidationProfile::named("validity").unwrap(),
            ),
            (
                "no Diagnostic category",
                ValidationProfile::complete().without_category(RuleCategory::Diagnostic),
            ),
            (
                "Diagnostic category only",
                ValidationProfile::complete()
                    .without_category(RuleCategory::Validation)
                    .without_category(RuleCategory::Consistency)
                    .without_category(RuleCategory::Modeling),
            ),
            (
                "recommended plus an unknown id",
                ValidationProfile::recommended().with_rule("20511"),
            ),
            (
                "complete without 20517",
                ValidationProfile::complete().without_rule("20517"),
            ),
            (
                "validity plus the Consistency category",
                ValidationProfile::validity().with_category(RuleCategory::Consistency),
            ),
        ]
    }

    /// A filtered report is the complete report with the excluded rules removed, in the same
    /// order: the test compares the ids and the messages of the two reports element by element,
    /// not their counts, over the fixed sample and every profile.
    #[test]
    fn a_filtered_report_is_the_complete_report_minus_the_excluded_rules_in_the_same_order() {
        if !std::path::Path::new("syntactic").is_dir() {
            eprintln!("skipped: the syntactic suite is not unpacked in `syntactic/`");
            return;
        }
        let profiles = filtering_profiles();
        let mut filtered_something = 0usize;
        for path in FILTERING_SAMPLE {
            let source = std::fs::read_to_string(path).unwrap_or_else(|error| {
                panic!("the sample document {path} is unreadable: {error}")
            });
            let document = crate::Sbml::read_str(&source).unwrap_or_else(|error| {
                panic!("the sample document {path} does not read: {error}")
            });
            let complete = document
                .validate_profile(&ValidationProfile::complete(), &[])
                .expect("the sample documents validate");
            let complete_lines: Vec<(String, String)> = complete
                .iter()
                .map(|issue| (issue.rule().to_string(), issue.message().to_string()))
                .collect();
            for (name, profile) in &profiles {
                let filtered = document
                    .validate_profile(profile, &[])
                    .expect("the sample documents validate");
                // The expectation is computed through the public `includes` and the rule table -
                // a different path from the `includes_id` the report filter itself asks.
                let expected: Vec<(String, String)> = complete
                    .iter()
                    .filter(|issue| {
                        let descriptor = crate::validation::RuleSet::CORE
                            .get(issue.rule())
                            .unwrap_or_else(|| panic!("{} is not in the rule table", issue.rule()));
                        profile.includes(descriptor)
                    })
                    .map(|issue| (issue.rule().to_string(), issue.message().to_string()))
                    .collect();
                let actual: Vec<(String, String)> = filtered
                    .iter()
                    .map(|issue| (issue.rule().to_string(), issue.message().to_string()))
                    .collect();
                assert_eq!(
                    actual, expected,
                    "{path} under the {name} profile: the filtered report is not the complete \
                     report minus the excluded rules, in order"
                );
                if actual.len() < complete_lines.len() {
                    filtered_something += 1;
                }
            }
        }
        // The sample is not vacuous: the profiles really do remove issues from it.
        assert!(
            filtered_something > 0,
            "no profile filtered anything over the sample"
        );
    }

    /// An analysis whose rules the profile excludes entirely is never invoked: the test-only
    /// record of the skips ([`skip_spy`]) shows it, where the report alone could not tell a
    /// skipped analysis from one that ran and found nothing.
    #[test]
    fn an_analysis_whose_rules_are_all_excluded_is_never_invoked() {
        // A document with one declared-but-unused package namespace: the `unused-namespace`
        // lint fires on it, and nothing else.
        let document = crate::Sbml::read_str(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                     xmlns:qual="http://www.sbml.org/sbml/level3/version1/qual/version1"
                     level="3" version="2">
                 <model id="m"/>
               </sbml>"#,
        )
        .expect("The test document is well-formed XML.");

        // Under the complete profile every analysis runs, and the lint is reported.
        skip_spy::reset();
        let report = document
            .validate_profile(&ValidationProfile::complete(), &[])
            .expect("Validation runs");
        assert!(
            report
                .iter()
                .any(|issue| issue.rule() == "unused-namespace"),
            "the lint fires on the document: {report:?}"
        );
        assert!(
            skip_spy::skipped().is_empty(),
            "no analysis is skipped under the complete profile: {:?}",
            skip_spy::skipped()
        );

        // Under a profile without the Diagnostic category, the four lint passes are all-excluded
        // and are not invoked; the type check and the walk still are, because `SANITY_CHECK` and
        // `not-validated` survive the removal of the category, and the package pass still is: its
        // rules are specification rules, and the profile leaves those in.
        skip_spy::reset();
        let report = document
            .validate_profile(
                &ValidationProfile::complete().without_category(RuleCategory::Diagnostic),
                &[],
            )
            .expect("Validation runs");
        // The only lints the category removal may leave in are the two that say part of the
        // document was not checked; this document triggers neither, but the assertion does not
        // depend on that.
        assert!(
            report.iter().all(|issue| {
                issue.category() != RuleCategory::Diagnostic
                    || REPORT_INCOMPLETE_LINTS.contains(&issue.rule())
            }),
            "the report carries no category-filtered lint: {report:?}"
        );
        let skipped = skip_spy::skipped();
        for name in [
            "unused-namespace",
            "unmodelled-level",
            "partially-checked-level",
            "unmodelled-package",
        ] {
            assert!(
                skipped.contains(&name.to_string()),
                "the {name} analysis is skipped under the profile: {skipped:?}"
            );
        }
        for name in ["type-check", "package-rules", "object-model"] {
            assert!(
                !skipped.contains(&name.to_string()),
                "the {name} analysis still runs: {skipped:?}"
            );
        }

        // Under a profile that leaves only the Diagnostic category, the package pass is
        // all-excluded too: it reports no lint, and every one of its rules is out.
        skip_spy::reset();
        document
            .validate_profile(
                &ValidationProfile::complete()
                    .without_category(RuleCategory::Validation)
                    .without_category(RuleCategory::Consistency)
                    .without_category(RuleCategory::Modeling),
                &[],
            )
            .expect("Validation runs");
        let skipped = skip_spy::skipped();
        assert!(
            skipped.contains(&"package-rules".to_string()),
            "the package-rules analysis is skipped when every specification rule is out: \
             {skipped:?}"
        );
        assert!(
            !skipped.contains(&"type-check".to_string())
                && !skipped.contains(&"object-model".to_string()),
            "the type check and the walk still run: {skipped:?}"
        );
        skip_spy::reset();
    }

    /// The math checks ask the index the object walk registers, and the walk is what builds it:
    /// a profile that excludes every rule the analyses can report never reaches the walk, so no
    /// index is built and the math checks do not run either. A call that runs the walk builds one
    /// index per model and leaves no registration open, because an index must not outlive the
    /// call that built it.
    #[test]
    fn a_skipped_walk_builds_no_index_and_a_run_leaves_none_open() {
        use crate::validation::model_index::{index_constructions, open_registrations};

        let document = crate::Sbml::read_str(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                     level="3" version="2">
                 <model id="m"/>
               </sbml>"#,
        )
        .expect("The test document is well-formed XML.");

        // The walk runs: one index for the one model, and nothing left open after the call.
        let before = index_constructions();
        document
            .validate_profile(&ValidationProfile::complete(), &[])
            .expect("Validation runs");
        assert_eq!(index_constructions(), before + 1);
        assert_eq!(open_registrations(), 0, "no registration outlives the call");

        // A profile that excludes every rule the analyses can report - the three categories and
        // the lints by name, the two incomplete lints by id - skips the walk, and with it the
        // index and the math checks that live inside it.
        let skipping = ValidationProfile::complete()
            .without_category(RuleCategory::Validation)
            .without_category(RuleCategory::Consistency)
            .without_category(RuleCategory::Modeling)
            .without_category(RuleCategory::Diagnostic)
            .without_rule("SANITY_CHECK")
            .without_rule("not-validated");
        let before = index_constructions();
        let report = document
            .validate_profile(&skipping, &[])
            .expect("Validation runs");
        assert!(report.is_empty(), "every rule is out: {report:?}");
        assert_eq!(
            index_constructions(),
            before,
            "the skipped walk builds no index"
        );
        assert_eq!(open_registrations(), 0);
    }

    /// The categories the table states are the categories the specification's coverage matrix
    /// states: for every specification rule of [`RuleSet::CORE`], the `kind` column of its newest
    /// level-and-version row of `spec-coverage/rules.csv` names the same category as the
    /// descriptor's `category` field, and every lint is a diagnostic.
    ///
    /// The matrix is generated from the specification sources (`make coverage`); this test reads
    /// it as data, so a rule whose category in the table drifts from the specification fails here
    /// rather than in a report. A matrix that is not present (a fresh checkout without
    /// `make coverage`) skips the test, like the gates that read it.
    #[test]
    fn the_categories_of_the_table_agree_with_the_kind_column_of_the_coverage_matrix() {
        let path = std::path::Path::new("spec-coverage/rules.csv");
        let Some(matrix) = std::fs::read_to_string(path).ok() else {
            eprintln!("skipped: the coverage matrix {path:?} is not present");
            return;
        };

        // The newest row that defines each rule id, as `(level, version, kind)`. A rule is defined
        // by every level-and-version whose appendix states it; the statement that classifies it
        // today is the newest one.
        let mut newest: std::collections::BTreeMap<&str, (u32, u32, &str)> =
            std::collections::BTreeMap::new();
        for (number, line) in matrix.lines().enumerate() {
            if number == 0 {
                continue; // the header
            }
            let fields: Vec<&str> = line.split(',').collect();
            if fields.len() < 5 {
                continue;
            }
            let (level, version, rule_id, kind) = (
                fields[0].parse::<u32>().unwrap_or(0),
                fields[1].parse::<u32>().unwrap_or(0),
                fields[3],
                fields[4],
            );
            if rule_id == "-" {
                continue;
            }
            match newest.get(rule_id) {
                Some((seen_level, seen_version, _))
                    if (*seen_level, *seen_version) >= (level, version) => {}
                _ => {
                    newest.insert(rule_id, (level, version, kind));
                }
            }
        }
        assert!(!newest.is_empty(), "the coverage matrix holds no rule");

        let mut checked = 0usize;
        for rule in RuleSet::CORE.rules() {
            match rule.kind {
                RuleKind::LibraryLint => assert_eq!(
                    rule.category,
                    RuleCategory::Diagnostic,
                    "the lint {} is a diagnostic of this library, not a rule of the standard",
                    rule.id
                ),
                RuleKind::SpecRule => {
                    let (_, _, kind) = newest.get(rule.id).unwrap_or_else(|| {
                        panic!(
                            "the coverage matrix does not define the rule {} the table states",
                            rule.id
                        )
                    });
                    assert_eq!(
                        rule.category,
                        category_of_kind(kind),
                        "the table states category {:?} for rule {}, whose newest definition \
                         (spec-coverage/rules.csv) states kind {kind:?}",
                        rule.category,
                        rule.id
                    );
                    checked += 1;
                }
            }
        }
        assert!(checked > 0, "the table holds no specification rule");
    }

    /// The version exceptions of `src/validation/severity_exceptions.rs` are consulted when an
    /// issue is created, and by the profile through the issue's own category.
    ///
    /// The `20608` rule row carries the Level 3 values - a Warning of the Modeling category - and
    /// the Level 2 exception states Error and Validation for it. Under `complete()` the same
    /// violation of the same rule therefore reads differently by level: the Level 2 issue carries
    /// Error and Validation, the Level 3 one Warning and Modeling. A profile that leaves the
    /// Validation category out filters the Level 2 issue (its category there is Validation) and
    /// keeps the Level 3 one - the report filter asks [`includes_id`](ValidationProfile::includes_id)
    /// of the issue's category, which is the one the table states at the document's version.
    ///
    /// The work-skipping of [`ValidationProfile::enabled_for`] runs the analysis when the profile
    /// keeps any category the rule can carry: `validity()` excludes the Modeling category of the
    /// row but keeps the Validation category of the Level 2 exception, so it reports the Level 2
    /// `20608` (an Error there) and drops the Level 3 one (a Modeling Warning).
    #[test]
    fn the_version_exceptions_change_what_the_profile_sees() {
        let species_with = |units: &str| {
            format!(
                r#"<listOfSpecies><species id="s" compartment="c" substanceUnits="{units}"/></listOfSpecies>"#
            )
        };
        let compartment = r#"<listOfCompartments><compartment id="c" spatialDimensions="3" units="volume"/></listOfCompartments>"#;
        let l2 = format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level2/version2" level="2" version="2"><model>{compartment}{body}</model></sbml>"#,
            body = species_with("litre")
        );
        let l3 = format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"><model>{compartment}{body}</model></sbml>"#,
            body = species_with("litre")
        );

        let issues_of = |document: &str, profile: &ValidationProfile| {
            let doc = crate::Sbml::read_str(document).expect("the fixture is well-formed XML");
            doc.validate_profile(profile, &[])
                .expect("validation runs")
                .into_iter()
                .filter(|issue| issue.rule() == "20608")
                .collect::<Vec<_>>()
        };

        // Level 2: the exception states Error and Validation at issue creation.
        let l2_complete = issues_of(&l2, &ValidationProfile::complete());
        assert_eq!(
            l2_complete.len(),
            1,
            "the fixture violates 20608 at Level 2"
        );
        assert_eq!(l2_complete[0].severity(), crate::SbmlIssueSeverity::Error);
        assert_eq!(l2_complete[0].category(), RuleCategory::Validation);
        // `recommended()` leaves the rule in (it excludes only the undeclared-unit ids), so the
        // analysis runs and the report keeps the issue.
        assert_eq!(issues_of(&l2, &ValidationProfile::recommended()).len(), 1);

        // Level 3: no exception applies, the row's Warning/Modeling values stand.
        let l3_complete = issues_of(&l3, &ValidationProfile::complete());
        assert_eq!(
            l3_complete.len(),
            1,
            "the fixture violates 20608 at Level 3"
        );
        assert_eq!(l3_complete[0].severity(), crate::SbmlIssueSeverity::Warning);
        assert_eq!(l3_complete[0].category(), RuleCategory::Modeling);

        // The profile consults the table through the issue's category: a profile without the
        // Validation category filters the Level 2 issue and keeps the Level 3 one.
        let without_validation =
            ValidationProfile::complete().without_category(RuleCategory::Validation);
        assert!(
            issues_of(&l2, &without_validation).is_empty(),
            "the Level 2 issue carries the Validation category the profile leaves out"
        );
        assert_eq!(
            issues_of(&l3, &without_validation).len(),
            1,
            "the Level 3 issue carries the Modeling category the profile keeps"
        );

        // The work-skipping: `validity()` keeps the Validation category the Level 2 exception
        // states, so the declared-units analysis runs; the Level 2 issue is an Error the profile
        // keeps, and the Level 3 one a Modeling Warning the report filter drops.
        let l2_validity = issues_of(&l2, &ValidationProfile::validity());
        assert_eq!(l2_validity.len(), 1, "validity keeps the Level 2 error");
        assert_eq!(l2_validity[0].severity(), crate::SbmlIssueSeverity::Error);
        assert!(issues_of(&l3, &ValidationProfile::validity()).is_empty());
        // A profile that keeps neither category still skips the analysis.
        let neither = ValidationProfile::complete()
            .without_category(RuleCategory::Validation)
            .without_category(RuleCategory::Modeling);
        assert!(issues_of(&l2, &neither).is_empty());
        assert!(issues_of(&l3, &neither).is_empty());
    }
}
/// The rule ids [`ValidationProfile::recommended`] leaves out, and the only ones it leaves out.
///
/// They are the undeclared-unit rules of the Level 3 core specification: a report that repeats
/// "no unit declared" for every element that leaves its units implicit - four rules alone account
/// for 1,432 expected events on the Level 3 test suite - buries the findings a caller acts on.
/// The rules stay in the table and in [`ValidationProfile::complete`]; a unit *mismatch* (the
/// `105xx` rules) stays in `recommended()` as well, because it signals a likely error rather than
/// a missing declaration.
///
/// Most of the seven are not implemented yet (they land with the rule-coverage stages); an id
/// this crate does not check simply never occurs in a report, and the list states the intent for
/// all of them in one place.
pub(crate) const RECOMMENDED_EXCLUDED_RULES: &[&str] = &[
    "20511", // Compartment units undeclared, spatialDimensions 1 (length)
    "20512", // Compartment units undeclared, spatialDimensions 2 (area)
    "20513", // Compartment units undeclared, spatialDimensions 3 (volume)
    "20518", // Compartment units undeclared and spatialDimensions absent
    "20616", // Species substanceUnits undeclared (and so is the Model's)
    "20702", // Parameter units undeclared
    "21174", // LocalParameter units undeclared
];

/// The two library lints that survive the removal of the [`RuleCategory::Diagnostic`] category.
///
/// They say that part of the document was *not* checked, so a report without them would claim
/// more than it knows: a category filter removes the other lints, and only
/// [`ValidationProfile::without_rule`] with their id removes these.
pub(crate) const REPORT_INCOMPLETE_LINTS: &[&str] = &["SANITY_CHECK", "not-validated"];

/// Which rules a validation run reports: the settings a caller states on top of one of the three
/// named profiles, applied to the rule table and to the rules of an extension.
///
/// A profile is a value: [`ValidationProfile::complete`] reports every rule,
/// [`ValidationProfile::recommended`] (the [default](ValidationProfile::default), and what
/// [`Sbml::validate`](crate::Sbml::validate) runs with) leaves out the rules the private constant
/// `RECOMMENDED_EXCLUDED_RULES` names, and [`ValidationProfile::validity`] answers "is this
/// legal SBML?" with the [`RuleCategory::Validation`] and [`RuleCategory::Diagnostic`] rules
/// only. [`named`](ValidationProfile::named) reads the three by name.
///
/// # Settings
///
/// Four methods narrow or widen a profile - [`with_category`](ValidationProfile::with_category),
/// [`without_category`](ValidationProfile::without_category),
/// [`with_rule`](ValidationProfile::with_rule) and
/// [`without_rule`](ValidationProfile::without_rule) - and every one of them consumes the
/// profile and returns the result, so the settings read in the order they are applied. Two
/// rules govern the result:
///
///  * a setting for one rule beats a setting for its category, whatever the order of the two
///    calls; and within one level the **last** call wins: `without_rule("10102").with_rule("10102")`
///    reports the rule, and `with_category(RuleCategory::Modeling).without_category(RuleCategory::Modeling)`
///    does not.
///  * an id this crate does not know is kept and has no effect: an extension may define it, and
///    a setting that names it must not be an error.
///
/// The two lints that say a part of the document was *not* checked (`SANITY_CHECK` and
/// `not-validated`) are [`Diagnostic`](RuleCategory::Diagnostic)
/// like every lint, but removing the category does not remove them - only `without_rule` with
/// their id does - because a report without them would claim that everything was checked.
///
/// # Work the profile skips
///
/// A profile does not only filter the report: an analysis whose rules it excludes entirely is not
/// run ([`Sbml::validate_profile`](crate::Sbml::validate_profile) asks the private
/// `enabled_for` before each phase), and a filtered report is
/// the complete report with the excluded rules removed, in the same order - filtering happens
/// where the report is assembled, never inside an analysis.
///
/// # Examples
///
/// ```
/// use biodivine_lib_sbml::{
///     RuleDescriptor, RuleKind, SbmlIssueSeverity, ValidationProfile,
/// };
///
/// // An extension's rule: no category setting and no rule setting touches it by accident.
/// let rule = RuleDescriptor::new(
///     "myext-empty-list",
///     RuleKind::SpecRule,
///     SbmlIssueSeverity::Warning,
///     "A <myext:list> element must not be empty.",
/// );
/// assert!(ValidationProfile::recommended().includes(&rule));
/// assert!(ValidationProfile::complete().includes(&rule));
/// assert!(
///     !ValidationProfile::complete().without_rule("myext-empty-list").includes(&rule)
/// );
/// ```
#[derive(Debug, Clone)]
pub struct ValidationProfile {
    /// The category settings, in the order the caller stated them; the last one for a category
    /// decides its verdict.
    categories: Vec<(RuleCategory, bool)>,
    /// The rule settings, in the order the caller stated them; the last one for an id decides.
    /// An id the crate does not know is kept and matches nothing.
    rules: Vec<(Box<str>, bool)>,
}

impl ValidationProfile {
    /// The profile that reports every rule: the complete report of a validation call.
    pub fn complete() -> Self {
        ValidationProfile {
            categories: Vec::new(),
            rules: Vec::new(),
        }
    }

    /// The profile the library recommends, and the [default](ValidationProfile::default): every
    /// rule except the undeclared-unit rules of the private constant
    /// `RECOMMENDED_EXCLUDED_RULES`.
    pub fn recommended() -> Self {
        ValidationProfile {
            categories: Vec::new(),
            rules: RECOMMENDED_EXCLUDED_RULES
                .iter()
                .map(|id| (Box::<str>::from(*id), false))
                .collect(),
        }
    }

    /// The profile that answers "is this legal SBML?": the [`RuleCategory::Validation`] rules
    /// and the [`RuleCategory::Diagnostic`] lints, and none of the consistency or modeling
    /// rules.
    pub fn validity() -> Self {
        ValidationProfile {
            categories: vec![
                (RuleCategory::Validation, true),
                (RuleCategory::Diagnostic, true),
                (RuleCategory::Consistency, false),
                (RuleCategory::Modeling, false),
            ],
            rules: Vec::new(),
        }
    }

    /// The named profile, or `None` for a name that is not one of the three: `"validity"`,
    /// `"recommended"`, `"complete"`.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "validity" => Some(ValidationProfile::validity()),
            "recommended" => Some(ValidationProfile::recommended()),
            "complete" => Some(ValidationProfile::complete()),
            _ => None,
        }
    }

    /// This profile with every rule of `category` reported.
    ///
    /// The setting applies to the rules whose [category](RuleDescriptor::category) is `category`;
    /// a setting for one rule beats it, and a later category setting wins over this one.
    pub fn with_category(mut self, category: RuleCategory) -> Self {
        self.categories.push((category, true));
        self
    }

    /// This profile with every rule of `category` left out.
    ///
    /// The exception are the two lints that say a part of the document was not checked
    /// (`SANITY_CHECK` and `not-validated`): removing the category does not remove them, and
    /// [`without_rule`](ValidationProfile::without_rule) with their id does.
    pub fn without_category(mut self, category: RuleCategory) -> Self {
        self.categories.push((category, false));
        self
    }

    /// This profile with the rule `id` reported, whatever its category says.
    ///
    /// An id this crate does not know is kept and has no effect today: an extension may define
    /// it, and a setting that names it must not be an error.
    pub fn with_rule(mut self, id: &str) -> Self {
        self.rules.push((Box::<str>::from(id), true));
        self
    }

    /// This profile with the rule `id` left out, whatever its category says.
    ///
    /// As [`with_rule`](ValidationProfile::with_rule), an unknown id is kept with no effect.
    pub fn without_rule(mut self, id: &str) -> Self {
        self.rules.push((Box::<str>::from(id), false));
        self
    }

    /// Whether `rule` takes part in a validation run with this profile.
    ///
    /// The [category](RuleDescriptor::category) settings decide first, in the order they were
    /// stated, and a [rule](ValidationProfile::without_rule) setting for `rule.id` decides over
    /// all of them; within one level the last call wins.
    pub fn includes(&self, rule: &RuleDescriptor) -> bool {
        self.includes_id(rule.id, rule.category)
    }

    /// [`includes`](ValidationProfile::includes) for an issue's own id and category.
    ///
    /// An issue carries the id and the category of the descriptor it was created from, so this
    /// is the same question [`includes`](ValidationProfile::includes) asks, without the
    /// descriptor: it is what the report filter asks of every issue of a run.
    pub(crate) fn includes_id(&self, id: &str, category: RuleCategory) -> bool {
        let incomplete = REPORT_INCOMPLETE_LINTS.contains(&id);
        let mut decision = true;
        for (setting, included) in &self.categories {
            if *setting == category && !(incomplete && !included) {
                decision = *included;
            }
        }
        for (setting, included) in &self.rules {
            if &**setting == id {
                decision = *included;
            }
        }
        decision
    }

    /// Whether an analysis that can report any of `ids` (as described by `rules`) takes part in
    /// a run with this profile.
    ///
    /// An id the rule set does not describe counts as enabled: the analysis may report a rule
    /// this crate does not know (an extension's, or one the table has not acquired yet), and
    /// skipping the analysis over it would be the false report the crate never gives.
    ///
    /// A rule whose version exceptions (`src/validation/severity_exceptions.rs`) state another
    /// category at some level and version counts as enabled when the profile keeps any of its
    /// categories: the decision is made before a document's version is read, and skipping the
    /// analysis would drop the issues that carry the kept category at that version. The report
    /// filter still judges every issue by its own category, so the extra run reports nothing the
    /// profile excludes.
    pub(crate) fn enabled_for(&self, rules: &RuleSet, ids: &[&str]) -> bool {
        ids.iter().any(|id| match rules.get(id) {
            Some(descriptor) => {
                self.includes(descriptor)
                    || severity_exceptions::exception_categories(descriptor.id)
                        .any(|category| self.includes_id(descriptor.id, category))
            }
            None => true,
        })
    }
}

impl Default for ValidationProfile {
    /// The recommended profile: every rule except the undeclared-unit rules of the private
    /// constant `RECOMMENDED_EXCLUDED_RULES`.
    fn default() -> Self {
        ValidationProfile::recommended()
    }
}

/// Runs one analysis of a validation call, if the profile leaves any of its rules in.
///
/// This is the one place a phase of [`Sbml::validate_profile`](crate::Sbml::validate_profile)
/// decides whether to run at all: `ids` names the rules the analysis can report, and an analysis
/// whose rules the profile excludes entirely is not run, so that a filtered report costs no more
/// than the rules it keeps. The phases that report the whole object model pass the table's ids;
/// the package pass passes the specification rules of the table; the lint passes name their one
/// lint. `name` labels the analysis in the test-only record of the skips (the private `skip_spy`
/// module), which is how the tests observe that a skipped analysis was never invoked.
pub(crate) fn run_analysis(
    profile: &ValidationProfile,
    #[cfg_attr(not(test), allow(unused_variables))] name: &'static str,
    rules: &RuleSet,
    ids: &[&str],
    analysis: impl FnOnce() -> crate::SbmlResult<()>,
) -> crate::SbmlResult<()> {
    if profile.enabled_for(rules, ids) {
        analysis()
    } else {
        #[cfg(test)]
        skip_spy::record(name);
        Ok(())
    }
}

/// The test-only record of the analyses a validation call skipped: the ids of a skipped
/// analysis are enough to tell it from a run phase whose analysis was invoked.
#[cfg(test)]
pub(crate) mod skip_spy {
    use std::cell::RefCell;

    thread_local! {
        static SKIPPED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    /// Records that the analysis named `name` was skipped.
    pub(crate) fn record(name: &str) {
        SKIPPED.with(|skipped| skipped.borrow_mut().push(name.to_string()));
    }

    /// The analyses skipped so far on this thread, in order.
    pub(crate) fn skipped() -> Vec<String> {
        SKIPPED.with(|skipped| skipped.borrow().clone())
    }

    /// Empties the record; the filtering tests start from a clean one.
    pub(crate) fn reset() {
        SKIPPED.with(|skipped| skipped.borrow_mut().clear());
    }
}
