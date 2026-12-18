use biodivine_lib_sbml::{Sbml, SbmlError, SbmlIssueSeverity, ValidationProfile};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// A disagreement between the library and the expectation files of the suite that is accepted and
/// documented, instead of being counted as a mismatch.
///
/// The suite's expectation files list the issues its own reference implementation reports, so a
/// check of this library that is *correct* but stricter than that implementation makes the filtered
/// gate red without anything being wrong: the document does violate the rule, the suite just does
/// not list it (typically because the reference implementation stops at the first problem of a
/// document, or because the rule is not one it implements). Such a disagreement is recorded here,
/// one entry per rule and document, with the reason and the specification citation, so that it is
/// visible in the harness instead of hidden in a disabled rule id: the rule stays implemented and
/// enabled, the *unfiltered* dump still shows the reported issue, and only the comparison against
/// the suite's list is relaxed for exactly that pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DifferenceDirection {
    /// The library reports the rule, the suite's expectation file does not list it.
    Reported,
    /// The suite's expectation file lists the rule, the library does not report it.
    ///
    /// This is the other half of the same idea, and it exists because a rule can be *right* and
    /// still not report: a package the library does not model (its content is not validated at
    /// all), a report the library expresses under a more specific rule id, or a rule the crate
    /// reports as a library diagnostic instead of a specification id. Without this direction those
    /// cases would have to be answered by disabling the rule, which would stop the check for every
    /// other document too.
    Missed,
}

#[derive(Debug, Clone, Copy)]
pub struct KnownDifference {
    /// The rule id the library reports.
    pub rule: &'static str,
    /// A substring of the `directory/file` name of the documents it applies to.
    pub document: &'static str,
    /// Which way round the disagreement is.
    pub direction: DifferenceDirection,
    /// Why the library is right and the suite's list does not mention it, with the citation.
    pub reason: &'static str,
}

impl KnownDifference {
    /// Whether this entry covers a reported issue of a document.
    ///
    /// The document is matched **exactly**, against the `directory/file` id the reports use: a
    /// substring match would let an entry silently cover a different document whose name happens to
    /// contain the pattern, which is the opposite of what this list is for.
    pub fn covers(&self, rule: &str, document: &str) -> bool {
        self.direction == DifferenceDirection::Reported
            && self.rule == rule
            && self.document == document
    }

    /// Whether this entry covers an expectation of the suite that the library does not report.
    pub fn covers_missed(&self, rule: &str, document: &str) -> bool {
        self.direction == DifferenceDirection::Missed
            && self.rule == rule
            && self.document == document
    }
}

/// Several accepted disagreements that share one rule, one direction and one reason, grouped so
/// that the reason is written once.
///
/// Many documents disagree with the suite's expectation files in exactly the same way - the same
/// rule, the same direction, and a reason that is the same word for word - so the harness records
/// them as one group with a list of documents instead of one record per document.
/// [`KnownDifferenceGroup::expand`] turns
/// a group back into one [`KnownDifference`] per document, which is what [`test_helper`] consumes;
/// the stale-entry check still reports the individual document that covered nothing.
#[derive(Debug, Clone, Copy)]
pub struct KnownDifferenceGroup {
    /// The rule id the library reports.
    pub rule: &'static str,
    /// Which way round the disagreement is.
    pub direction: DifferenceDirection,
    /// Why the library is right and the suite's list does not mention it, with the citation.
    pub reason: &'static str,
    /// The `directory/file` ids of the documents the group applies to, each matched **exactly**
    /// (the same rule [`KnownDifference::covers`] applies to a single document).
    pub documents: &'static [&'static str],
}

impl KnownDifferenceGroup {
    /// The per-document entries this group stands for, one per document, in list order.
    pub fn expand(&self) -> Vec<KnownDifference> {
        self.documents
            .iter()
            .map(|document| KnownDifference {
                rule: self.rule,
                document,
                direction: self.direction,
                reason: self.reason,
            })
            .collect()
    }
}

/// Expand groups into the per-document entries [`test_helper`] consumes.
///
/// The order of the result is the order of the groups, each group's documents in list order.
///
/// # Examples
///
/// ```
/// use sbml_test_suite::{
///     expand_known_difference_groups, DifferenceDirection, KnownDifferenceGroup,
/// };
///
/// let groups = [KnownDifferenceGroup {
///     rule: "10313",
///     direction: DifferenceDirection::Reported,
///     reason: "the example reason",
///     documents: &[
///         "20205/20205-fail-01-03-sev2-l3v1.xml",
///         "20205/20205-fail-01-04-sev2-l3v1.xml",
///     ],
/// }];
/// let expanded = expand_known_difference_groups(&groups);
/// assert_eq!(expanded.len(), 2);
/// assert_eq!(expanded[0].document, "20205/20205-fail-01-03-sev2-l3v1.xml");
/// assert_eq!(expanded[0].rule, "10313");
/// assert!(expanded[1].covers("10313", "20205/20205-fail-01-04-sev2-l3v1.xml"));
/// ```
pub fn expand_known_difference_groups(groups: &[KnownDifferenceGroup]) -> Vec<KnownDifference> {
    groups.iter().flat_map(|group| group.expand()).collect()
}

/// The result of a whole-corpus run of [`test_helper`].
pub struct TestResults {
    /// Mismatches where the library reported an issue the suite does not expect, by severity.
    pub error: Vec<String>,
    /// The mismatches of severity `Warning`.
    pub warning: Vec<String>,
    /// The mismatches of severity `Informational`.
    pub info: Vec<String>,
    /// The known differences that did **not** cover any reported issue in this run, by index.
    ///
    /// An entry of [`KnownDifference`] is a claim about a specific disagreement; if the library
    /// stops reporting that issue (because the check was weakened, or because the document is not
    /// in this corpus any more), the entry silently keeps the comparison relaxed for a case that no
    /// longer exists - which is exactly the property the list must not have. A run therefore
    /// reports its unused entries, and the caller is expected to treat a non-empty list as a
    /// failure (the example does, with the entry and its reason in the message).
    pub unused_known_differences: Vec<usize>,
    /// One `document|rule|severity` line for *every* issue the library reported, for every
    /// document that was read.
    ///
    /// This report is deliberately *not* filtered by the `is_spec_rule` predicate of
    /// [`test_helper`]: the mismatch reports cover the specification rules only (they compare
    /// against the suite's expectation files, which list specification rule ids), so a library
    /// lint appears here and nowhere else. The diagnostic of a lint has no other coverage.
    ///
    /// Every document the harness reads is both compared and dumped, so this list is a superset of
    /// what the mismatch reports can express: it is the only coverage of the reports the comparison
    /// cannot express (a report beyond the expectation, and the library's own diagnostics). The list
    /// is unsorted; callers that compare it should sort it.
    pub issues: Vec<String>,
}

/// The documents of one rule directory of the syntactic corpus.
pub struct CorpusRule {
    /// The name of the rule directory (which is also the rule id the suite associates with it).
    pub name: String,
    /// The documents in the directory that the harness reads.
    pub documents: Vec<CorpusDocument>,
}

/// A single document of the syntactic corpus.
pub struct CorpusDocument {
    /// The rule directory the document belongs to.
    pub rule: String,
    /// The file name of the document.
    pub file: String,
    /// The content of the document, exactly as the suite ships it.
    pub content: String,
}

impl CorpusDocument {
    /// The `rule/file` identifier under which every report refers to this document.
    pub fn id(&self) -> String {
        format!("{}/{}", self.rule, self.file)
    }

    /// The path of the file that lists the expected issues (the same file name with a `.txt`
    /// suffix).
    pub fn expectation_path(&self, dir_path: &str) -> String {
        let stem = self.file.strip_suffix(".xml").unwrap_or(self.file.as_str());
        format!("{dir_path}/{}/{}.txt", self.rule, stem)
    }
}

/// The SBML levels the harness does not read, each with the reason it is left out.
///
/// The suite names every document with the level and version it is for, and the harness reads
/// Level 3 Version 2 always, Level 3 Version 1 and Level 2 Version 5 with `all_versions` (the
/// Level 2 versions turn on one at a time, Version 5 first, as W9 lands them); every other level
/// appears here, with the reason. A run prints these entries, so a reader of its report cannot
/// mistake the corpus coverage for the whole syntactic suite.
pub fn unread_levels() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "Level 1 Version 1",
            "the library does not model that level yet, so a document of it resolves no object model \
             and its expectation file would be reported as missed",
        ),
        (
            "Level 1 Version 2",
            "the library does not model that level yet (see the row above)",
        ),
        (
            "Level 2 Version 1",
            "the library models that level, but the comparison of its half and the dispositions of \
             the classes it reports are the next step; reading it without them would turn the \
             filtered gate red",
        ),
        (
            "Level 2 Version 2",
            "the library models that level (see the row above)",
        ),
        (
            "Level 2 Version 3",
            "the library models that level (see the row above)",
        ),
        (
            "Level 2 Version 4",
            "the library models that level (see the row above)",
        ),
    ]
}

/// Whether the harness reads a document whose file name contains `test_name`.
fn is_read_level(test_name: &str, all_versions: bool) -> bool {
    if test_name.contains("l3v2") {
        return true;
    }
    all_versions && (test_name.contains("l3v1") || test_name.contains("l2v5"))
}

/// Enumerate the documents of the syntactic test suite that the harness reads.
///
/// The corpus is a directory per rule, each containing one XML document per test case. The `l3v2`
/// documents are read always, and the `l3v1` and `l2v5` documents with `all_versions`. The
/// documents are read **as they are** - the version a document declares is the version it is
/// validated as, and it is compared against its own expectation file, which is what makes the
/// suite's `l3v1` half part of the gate rather than a dump. The remaining documents (other SBML
/// levels and versions) are skipped; [`unread_levels`] names those levels, with the reason each
/// one is left out.
///
/// The enumeration is silent: it reports the non-directory entries of `dir_path` (which are not
/// documents) and otherwise returns the documents for the caller to process. It is the single
/// place where the selection rules of the corpus live, so every tool that walks the corpus sees
/// exactly the same documents.
///
/// # Panics
///
/// Panics if `dir_path` is not a directory or cannot be read, if one of its rule directories
/// cannot be read, or if the name or the content of a document is not valid UTF-8.
pub fn corpus_documents(dir_path: &str, all_versions: bool) -> Vec<CorpusRule> {
    if !Path::new(dir_path).is_dir() {
        panic!("The corpus directory `{dir_path}` is missing.")
    }

    let mut result = Vec::new();
    for rule_dir in std::fs::read_dir(dir_path).unwrap() {
        let rule_dir = rule_dir.unwrap();
        let name = rule_dir.file_name();
        let name = name.to_str().unwrap();
        if !rule_dir.path().is_dir() {
            println!("Skipping file {} (not a directory).", name);
            continue;
        }

        let mut documents = Vec::new();
        for test_file in std::fs::read_dir(rule_dir.path()).unwrap() {
            let test_file = test_file.unwrap();
            let test_name = test_file.file_name();
            let test_name = test_name.to_str().unwrap();
            if !test_name.ends_with(".xml") {
                continue;
            }
            if !is_read_level(test_name, all_versions) {
                continue;
            }
            documents.push(CorpusDocument {
                rule: name.to_string(),
                file: test_name.to_string(),
                content: std::fs::read_to_string(rule_dir.path().join(test_name)).unwrap(),
            });
        }

        result.push(CorpusRule {
            name: name.to_string(),
            documents,
        });
    }
    result
}

/// The message the harness prints when a document cannot be validated because a cancellation
/// trigger fired; see [`test_document`].
pub const NO_CANCELLATION_TRIGGER: &str =
    "the SBML test-suite harness registers no cancellation trigger";

/// A function that can be passed to [`test_helper`] to validate a document.
///
/// The harness is a gate, not an interactive operation: it compares the library's report against
/// the expectation files of the SBML test suite, which only makes sense if the report was actually
/// produced. A cancellation request that reaches the harness would therefore silently replace the
/// report of the affected documents — the read would be reported as the "document could not be
/// read" rule `10101`, and the validation would report nothing at all — and the gate would compare
/// something that is not a validation result. Both are turned into a hard failure instead, so that
/// a stray trigger can never hollow out the gate.
///
/// This is the callback of both corpus runs of the repository — the silent walk of the library's
/// `tests/corpus.rs` integration target and the gate of the `test_suite_syntactic` example — so the
/// two measure the same thing. It validates with
/// [`ValidationProfile::complete`](biodivine_lib_sbml::ValidationProfile::complete): a comparison
/// against the suite's expectation files needs every rule the crate can report, not the subset the
/// [`recommended`](biodivine_lib_sbml::ValidationProfile::recommended) profile leaves out. A
/// caller with rules of its own to inject (an SBML extension, for instance) passes a callback that
/// validates with them instead; the library's `tests/extension_example.rs` shows that variant.
///
/// # Panics
///
/// Panics if the read or the validation of a document is cancelled.
///
/// # Examples
///
/// A minimal Level 3 Version 2 document is valid, so the callback reports nothing for it:
///
/// ```
/// let issues = sbml_test_suite::test_document(
///     r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
///   <model/>
/// </sbml>"#,
/// );
/// assert!(issues.is_empty());
/// ```
pub fn test_document(document: &str) -> Vec<(String, String)> {
    let doc = match Sbml::read_str(document) {
        Ok(doc) => doc,
        Err(SbmlError::Cancelled(_)) => panic!("{NO_CANCELLATION_TRIGGER}"),
        Err(_e) => {
            // This process *can* fail if the document is not encoded correctly.
            // In that case, rule 10101 should appear in the expected results. If it does
            // not appear in this list, it is an error.
            return vec![("10101".to_string(), "Error".to_string())];
        }
    };
    doc.validate_profile(&ValidationProfile::complete(), &[])
        .expect(NO_CANCELLATION_TRIGGER)
        .into_iter()
        .map(|issue| {
            let severity = match issue.severity() {
                SbmlIssueSeverity::Error => "Error",
                SbmlIssueSeverity::Warning => "Warning",
                SbmlIssueSeverity::Info => "Informational",
            };
            (issue.rule().to_string(), severity.to_string())
        })
        .collect()
}

/// A helper function that actually runs the test.
///
/// You should give it:
///     - A path to the test inputs (typically `./syntactic`).
///     - An optional set of rules that should be reported in the output (all input files are
///       always executed, but only issues related to the given rules are reported; if `None`,
///       all issues are reported). A word that begins with `#` is a comment marker of the rule
///       list files of the repository and not a rule id, so it is dropped before the set is
///       used: that is what keeps the "requested but not found" warning at the end of a run
///       counting rules rather than the commented-out lines of `validated-rules.txt`.
///     - `all_versions` also reads the `l3v1` documents of the corpus, not just the `l3v2`
///       ones: both halves are compared against their own expectation files, which is what
///       makes the Version 1 half part of the gate rather than extra coverage.
///     - `is_spec_rule` classifies a reported rule id, because the mismatch reports compare
///       against the specification rule ids of the suite's expectation files, so they must not
///       contain an issue that no rule of the standard requires. Only issues the predicate
///       accepts take part in the comparison. The complete issue list of
///       [`TestResults::issues`] is *not* filtered, because it is the only coverage that
///       diagnostics outside the specification have.
///     - A report matches an expectation when the rule **and** the severity agree: the expectation
///       file states one severity per rule of a document, so a report of the rule under another
///       severity is a mismatch on both sides - the report is "unexpected" under its own
///       severity, and the expectation stays for the "missed" side under the severity the file
///       states. The two lines name both severities, which is what makes a severity disagreement
///       a finding rather than a silent match.
///     - `read_document` reads and validates one document, returning a vector of pairs
///       `(rule_id, severity)` indicating all issues that were found in it. [`test_document`]
///       is the default — the library's read-and-validate under the complete profile; a caller
///       with rules of its own to inject passes its own callback instead.
///
/// Besides the mismatch reports, the result carries a line for every reported issue of every
/// document (see [`TestResults::issues`]).
///
/// `known_differences` lists the disagreements that are accepted and documented (see
/// [`KnownDifference`]); an issue that one of them covers is reported in neither mismatch report.
pub fn test_helper<F: Fn(&str) -> Vec<(String, String)>>(
    dir_path: &str,
    filter: Option<HashSet<String>>,
    all_versions: bool,
    is_spec_rule: impl Fn(&str) -> bool,
    known_differences: &[KnownDifference],
    read_document: F,
) -> TestResults {
    // A request is a rule id. The rule lists of this repository carry `#`-prefixed lines as well,
    // which record an adjudicated *not compared* rule, so a caller that hands a list file's words
    // over verbatim hands over words that were never requests; the `#` prefix is the file's own
    // comment marker and no rule id starts with it. Dropping them here is what keeps the warning at
    // the end of the run counting rules instead of comment lines, and it cannot change the fate of
    // any real rule id.
    let filter = filter.map(|it| {
        it.into_iter()
            .filter(|id| !id.starts_with('#'))
            .collect::<HashSet<String>>()
    });

    if let Some(filter) = filter.as_ref() {
        println!(
            "Test suite restricted to {} rules: {:?}",
            filter.len(),
            filter
        );
    }

    let filter_rule = |id: &str| {
        if let Some(filter) = filter.as_ref() {
            filter.contains(id)
        } else {
            true
        }
    };

    // Remember the rule IDs that actually appeared in at least one test. That way we can tell
    // if some of the rules that are *supposed* to be tested actually just don't appear in the
    // test suite at all.
    let mut tested = HashSet::new();

    // Save issues based on severity.
    let mut error_problems = Vec::new();
    let mut warning_problems = Vec::new();
    let mut info_problems = Vec::new();

    // One line per issue the library reported, for every document that was read.
    let mut issues = Vec::new();

    // How many reported issues each known difference covered, so an entry that covers nothing can
    // be reported at the end of the run.
    let mut known_difference_matches = vec![0usize; known_differences.len()];

    let corpus = corpus_documents(dir_path, all_versions);
    for rule in &corpus {
        let name = rule.name.as_str();
        tested.insert(name.to_string());

        println!(
            "Found {} test cases for rule {}.",
            rule.documents.len(),
            name
        );

        for document in &rule.documents {
            let test_file: PathBuf = Path::new(dir_path).join(name).join(&document.file);

            {
                /*
                   Try to run the test and record all inconsistencies in output.
                */

                println!(" > Testing {:?}", test_file);
                let mut expected = read_expected_issues(&document.expectation_path(dir_path));

                for rule_id in expected.keys() {
                    tested.insert(rule_id.clone());
                }

                let reported = read_document(document.content.as_str());

                for (rule_id, severity) in reported.iter() {
                    if filter_rule(rule_id.as_str()) && is_spec_rule(rule_id.as_str()) {
                        // A report matches an expectation when the rule *and* the severity agree:
                        // the expectation file states one severity per rule of a document (the
                        // reader asserts it while it reads), so a report of the rule under another
                        // severity is a report the suite does not expect. It takes the
                        // "unexpected" side below, and the expectation stays un-decremented for
                        // the "missed" side, so the pair of lines names both severities.
                        let severity_agrees = expected
                            .get(rule_id)
                            .is_some_and(|(expected_severity, _)| expected_severity == severity);
                        if severity_agrees {
                            if let Some(entry) = expected.get_mut(rule_id) {
                                // A report *beyond* what the suite expects is not a mismatch this
                                // report can express (the expectation is satisfied), and subtracting
                                // would underflow - in a release build it wrapped to a huge number and
                                // turned into a fictitious "missed" line. The excess is printed so it
                                // is visible in the run, and the issue dump records it in full.
                                if entry.1 == 0 {
                                    println!(
                                        " >> Reported {} more often than the expectation file lists \
                                           it (the dump records the report).",
                                        rule_id
                                    );
                                } else {
                                    entry.1 -= 1;
                                }
                            }
                        } else if let Some(index) = known_differences
                            .iter()
                            .position(|known| known.covers(rule_id, &document.id()))
                        {
                            known_difference_matches[index] += 1;
                            let known = &known_differences[index];
                            println!(
                                " >> Known difference: {} on {} - {}",
                                rule_id,
                                document.id(),
                                known.reason
                            );
                        } else {
                            println!(
                                " >> Found issue {} that is not in the expected list.",
                                rule_id,
                            );
                            let report = format!(
                                "Test {}/{}: Found unexpected issue {} (severity {:?}).",
                                name, document.file, rule_id, severity
                            );
                            match severity.as_str() {
                                "Error" => error_problems.push(report),
                                "Warning" => warning_problems.push(report),
                                "Informational" => info_problems.push(report),
                                _ => panic!("Invalid severity {}", severity),
                            };
                        }
                    }
                }

                for (id, (sev, count)) in expected {
                    if count == 0 {
                        // All issues of this type have been discovered.
                        continue;
                    }
                    if filter_rule(id.as_str()) && is_spec_rule(id.as_str()) {
                        if let Some(index) = known_differences
                            .iter()
                            .position(|known| known.covers_missed(id.as_str(), &document.id()))
                        {
                            known_difference_matches[index] += 1;
                            let known = &known_differences[index];
                            println!(
                                " >> Known difference (missed): {} on {} - {}",
                                id,
                                document.id(),
                                known.reason
                            );
                            continue;
                        }
                        println!(" >> Missed expected issue {}.", id);
                        let report = format!(
                            "Test {}/{}: Missed issue {} (severity {:?}).",
                            name, document.file, id, sev,
                        );
                        match sev.as_str() {
                            "Error" => error_problems.push(report),
                            "Warning" => warning_problems.push(report),
                            "Informational" => info_problems.push(report),
                            _ => panic!("Invalid severity {}", sev),
                        };
                    }
                }

                let id = document.id();
                for (rule_id, severity) in reported {
                    issues.push(format!("{id}|{rule_id}|{severity}"));
                }
            }
        }
    }

    if let Some(filter) = filter.as_ref() {
        let missing = Vec::from_iter(filter.difference(&tested));
        println!(
            "WARNING: {} rules were requested but not found in the test suite: {:?}",
            missing.len(),
            missing
        );
    }

    // An entry whose rule the run does not compare cannot cover anything, and that is expected:
    // the harness supports comparing a subset of the rules (`-- 10201 10202`), and a documented
    // difference for a rule outside that subset is not stale, it is simply out of the run's scope.
    // The staleness check therefore only applies to the entries the run was actually able to
    // exercise, which for the whole-corpus run (no filter) is all of them.
    let unused_known_differences = known_difference_matches
        .iter()
        .enumerate()
        .filter(|(index, matches)| **matches == 0 && filter_rule(known_differences[*index].rule))
        .map(|(index, _)| index)
        .collect();

    TestResults {
        error: error_problems,
        warning: warning_problems,
        info: info_problems,
        unused_known_differences,
        issues,
    }
}

/// Read the expected issues of one test case from its `.txt` file.
///
/// The file lists the expected result as `Validation id: <id>` followed by `Severity: <severity>`
/// pairs; the returned map counts how many issues of each rule the suite expects.
fn read_expected_issues(result_file: &str) -> HashMap<String, (String, usize)> {
    let content = std::fs::read_to_string(result_file).unwrap();
    let mut last_rule = None;
    let mut result = HashMap::new();
    for line in content.lines() {
        let split = Vec::from_iter(line.split(':'));
        if split.len() != 2 {
            continue;
        }
        if split[0].trim() == "Validation id" {
            assert!(last_rule.is_none());
            last_rule = Some(split[1].trim().to_string());
        }
        if split[0].trim() == "Severity" {
            assert!(last_rule.is_some());
            let s = match split[1].trim() {
                "Error" => "Error".to_string(),
                "Warning" => "Warning".to_string(),
                "Informational" => "Informational".to_string(),
                _ => {
                    panic!("Unknown severity {}", split[1].trim());
                }
            };
            let key = last_rule.as_ref().unwrap().clone();
            let entry = result.entry(key);
            let value = entry.or_insert((s.clone(), 0));
            assert_eq!(value.0, s);
            value.1 += 1;
            last_rule = None;
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A corpus of one rule with one document, in a fresh directory.
    ///
    /// The harness compares a directory tree (`<rule>/<case>.xml` plus `<case>.txt`), so a test of
    /// the harness itself needs a corpus of its own rather than the downloaded one.
    fn corpus_with_one_document(case: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("sbml-test-suite-{case}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let rule_dir = dir.join("10101");
        std::fs::create_dir_all(&rule_dir).expect("the temporary directory is writable");
        std::fs::write(rule_dir.join(format!("{case}-l3v2.xml")), "<sbml/>").unwrap();
        std::fs::write(
            rule_dir.join(format!("{case}-l3v2.txt")),
            "----------------\n\nValidation id : 10101\nSeverity : Error\n\n----------------\n",
        )
        .unwrap();
        dir
    }

    /// An entry of the documented differences whose rule the run does not compare is out of the
    /// run's scope, not stale: the harness supports comparing a subset of the rules, and a subset
    /// run of an unrelated rule must not be turned into a failure by an entry it cannot exercise.
    ///
    /// The whole-corpus run (no filter) still reports every entry that covered nothing, which is
    /// what keeps an entry from silently relaxing a comparison that no longer needs it.
    #[test]
    fn a_documented_difference_outside_the_rule_filter_is_not_stale() {
        let dir = corpus_with_one_document("pass");
        let entry = KnownDifference {
            rule: "99999",
            document: "10101/pass-l3v2.xml",
            direction: DifferenceDirection::Reported,
            reason: "a test entry",
        };
        let read = |_document: &str| vec![("10101".to_string(), "Error".to_string())];

        // The filter compares `10101`, so the entry for `99999` cannot cover anything: expected.
        let filtered = test_helper(
            dir.to_str().unwrap(),
            Some(HashSet::from(["10101".to_string()])),
            true,
            |_id| true,
            std::slice::from_ref(&entry),
            read,
        );
        assert!(
            filtered.unused_known_differences.is_empty(),
            "an entry outside the filter is out of scope, not stale"
        );

        // Without a filter the entry is in scope and covers nothing: that is a failure.
        let whole_corpus = test_helper(
            dir.to_str().unwrap(),
            None,
            true,
            |_id| true,
            std::slice::from_ref(&entry),
            read,
        );
        assert_eq!(
            whole_corpus.unused_known_differences,
            vec![0],
            "an entry that covers nothing in a whole-corpus run is stale"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A report matches an expectation when the rule *and* the severity agree, so a report of a
    /// listed rule under another severity is a mismatch on both sides: the report is "unexpected"
    /// under its own severity, and the expectation stays for the "missed" side under the severity
    /// the file states. The two lines name both severities.
    #[test]
    fn a_report_under_another_severity_is_a_mismatch_on_both_sides() {
        let dir = corpus_with_one_document("sev");
        // The fixture's expectation file lists 10101 under Error.
        let read = |_document: &str| vec![("10101".to_string(), "Warning".to_string())];
        let result = test_helper(dir.to_str().unwrap(), None, true, |_id| true, &[], read);
        assert_eq!(
            result.warning,
            vec![
                "Test 10101/sev-l3v2.xml: Found unexpected issue 10101 (severity \"Warning\")."
                    .to_string()
            ],
            "the report takes the unexpected side under its own severity"
        );
        assert_eq!(
            result.error,
            vec!["Test 10101/sev-l3v2.xml: Missed issue 10101 (severity \"Error\").".to_string()],
            "the expectation stays for the missed side under the severity it states"
        );
        // The issue dump records the report in full, whatever the comparison made of it.
        assert_eq!(result.issues, vec!["10101/sev-l3v2.xml|10101|Warning"]);

        // A report under the severity the file states matches, and nothing is a mismatch.
        let read = |_document: &str| vec![("10101".to_string(), "Error".to_string())];
        let result = test_helper(dir.to_str().unwrap(), None, true, |_id| true, &[], read);
        assert!(result.error.is_empty() && result.warning.is_empty() && result.info.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
