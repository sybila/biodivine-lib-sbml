//! The rule registry and the issue model of this crate.
//!
//! This module is not where the validation *logic* lives: the `validation` submodules of
//! `crate::core`, `crate::constraint`, `crate::qual` and `crate::layout` check the objects of the
//! core specification and of each supported package, and this module is what they report
//! through. It holds three things:
//!
//!  * [`RuleDescriptor`] — the metadata of one rule: its id, its kind, the package it belongs to,
//!    the severity of the issues
//!    it produces and a one-line summary. The descriptors of this crate are the table in the
//!    crate-private `rules` submodule behind [`RuleSet::CORE`], so a rule id is written down
//!    once instead of at every call site that can report it.
//!  * [`RuleSet`] — a lookup from a rule id to its descriptor, with [`RuleSet::CORE`] as the table
//!    of this crate. A rule set is a value rather than a global, so an SBML extension can
//!    contribute its own rules next to the built-in ones and pass the result to
//!    [`SbmlIssue::new_in`].
//!  * [`SbmlIssue`] — the report a failed check produces, with the rule id, the kind and the
//!    severity it inherits from its descriptor.
//!
//! It also holds the two questions a package's document pass asks about the document - whether the
//! document
//! [declares the package](crate::validation::declares_package_namespace) and whether an element
//! [belongs to it](crate::validation::is_package_element) - so that the rules a package states and
//! the set of elements they are applied to cannot disagree. And it holds the one check the layout,
//! qual and fbc packages share for their reference attributes (`check_reference`, in the
//! `references` submodule): it resolves the attribute's raw value, tests the found element's tag
//! against the targets the rule permits and reports the ones that fail, so that the question is
//! asked in one shape while every rule keeps its own id, targets and message.
//!
//! ## Specification rules and library lints
//!
//! Two kinds of issue exist and stay distinguishable ([`RuleKind`]):
//!
//!  * a **specification rule** is a rule of the SBML standard. Its id is the id the specification
//!    gives the rule: a five-digit number, optionally prefixed by the package that adds it (for
//!    example `10301` or `fbc-21207`). The SBML test suite compares against exactly these ids.
//!  * a **library lint** is a diagnostic this crate raises on its own initiative. No rule of the
//!    SBML standard requires it, so its id is not a specification rule id (a word, for example
//!    `unused-namespace`), and its severity is [`SbmlIssueSeverity::Info`] unless the diagnostic
//!    means that a typed read of the document is impossible.
//!
//! The distinction is data, not a convention: [`SbmlIssue::kind`] reports it, and the test-suite
//! harness uses it to keep a lint out of the comparison against the suite's expectation files,
//! which list specification rule ids only. Since a lint is not a rule of the standard, it cannot
//! make a document fail validation on its own either — it is an observation about the document,
//! not a verdict.
//!
//! ## The library lints of this crate
//!
//! There are five, and each answers a question a caller has to be able to ask separately from "does
//! this document conform":
//!
//!  * `SANITY_CHECK` ([`Error`](crate::SbmlIssueSeverity::Error), one per broken element): the
//!    element is not type-consistent, so its typed view cannot be used (an attribute value does not
//!    parse, a required attribute or child is missing, an attribute or child is not permitted). It
//!    is the one lint of `Error` severity, because the typed view of that element is unavailable.
//!  * `not-validated` (`Info`, one per skipped subtree): the element of this object was not
//!    type-consistent, so the walk did not descend into it. This is the only one that reports
//!    *part* of a document rather than the whole of it.
//!  * `unused-namespace` (`Info`, one per declaration): a declared SBML namespace that no element
//!    or attribute in its scope uses. The document is valid without it.
//!  * `unmodelled-level` (`Info`, one per document): the document declares a published level and
//!    version this crate does not model, so no object model resolves and only the rules about the
//!    document root are checked.
//!  * `unmodelled-package` (`Info`, one per document): the document uses an SBML package this crate
//!    does not type, so the content of that package was not validated. A document that uses several
//!    such packages gets one issue naming all of them.
//!  * `partially-checked-level` (`Info`, one per document): the document declares a Level 2
//!    version, which the crate models but checks against only part of its rules, so a report
//!    without errors says less than it does for Level 3.
//!
//! The last three exist for the same reason and are independent: a document of a modelled level can
//! carry an unmodelled package, a document of an unmodelled level carries nothing the crate can
//! check at all, and a Level 2 document is checked against a small part of its rules. Without them,
//! "no issues" would mean "not checked" for a whole class of documents. The rest of the report is a
//! verdict on what *was* checked.
//!
//! # Examples
//!
//! A report is a list of issues, and the two kinds are visible on a document that has one of
//! each: rule `20517` reports a `<compartment>` without its required `constant` attribute, and
//! the walk answers with its `not-validated` note, because the element's typed view is unusable
//! until the report is repaired.
//!
//! ```
//! use biodivine_lib_sbml::{RuleKind, Sbml, SbmlIssueSeverity};
//!
//! let document = Sbml::read_str(
//!     r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
//!            <model><listOfCompartments><compartment id="c"/></listOfCompartments></model>
//!        </sbml>"#,
//! )?;
//! let issues = document.validate()?;
//! assert_eq!(issues.len(), 2);
//!
//! let rule = issues.first().expect("the specification rule is reported first");
//! assert_eq!(rule.rule(), "20517");
//! assert_eq!(rule.kind(), RuleKind::SpecRule);
//! assert_eq!(rule.severity(), SbmlIssueSeverity::Error);
//!
//! let lint = issues.last().expect("the lint follows the rule it explains");
//! assert!(lint.is_not_validated());
//! assert_eq!(lint.kind(), RuleKind::LibraryLint);
//! assert_eq!(lint.severity(), SbmlIssueSeverity::Info);
//! # Ok::<(), biodivine_lib_sbml::SbmlError>(())
//! ```

use std::borrow::Cow;

use crate::constants::namespaces::is_package_namespace_of;
use crate::xml::XmlElement;

mod identifier_union;
mod issue;
mod model_index;
mod package_rules;
mod partially_checked_level;
mod references;
mod rules;
mod unmodelled_level;
mod unmodelled_package;
mod unused_namespace;

pub use issue::{SbmlIssue, SbmlIssueSeverity};

pub(crate) use identifier_union::{identifier_union_conflicts, IdentifierUnion};
pub(crate) use model_index::ModelIndex;
pub(crate) use package_rules::validate_package_rules;
pub(crate) use partially_checked_level::validate_partially_checked_level;
pub(crate) use references::{check_reference, check_reference_with_message};
pub(crate) use unmodelled_level::validate_unmodelled_level;
pub(crate) use unmodelled_package::validate_unmodelled_packages;
pub(crate) use unused_namespace::validate_unused_namespaces;

/// What an issue means: a rule of the SBML standard, or a diagnostic of this library.
#[derive(Debug, Copy, Clone, Hash, Eq, PartialEq)]
pub enum RuleKind {
    /// A rule of the SBML specification, identified by the specification's rule id.
    SpecRule,
    /// A diagnostic this library raises on its own initiative (a "library lint").
    LibraryLint,
}

/// The metadata of one rule: everything the crate knows about a rule id in one place.
///
/// The descriptor is the single source of truth for the id's [kind](RuleDescriptor::kind),
/// [package](RuleDescriptor::package) and [severity](RuleDescriptor::severity) of the issues it
/// produces, so a call site cannot choose any of them.
#[non_exhaustive]
#[derive(Debug, Copy, Clone, Hash, Eq, PartialEq)]
pub struct RuleDescriptor {
    /// The rule id: the specification's rule id for a [`RuleKind::SpecRule`], and a word for a
    /// [`RuleKind::LibraryLint`].
    pub id: &'static str,
    /// Whether the rule is part of the SBML specification or a library lint.
    pub kind: RuleKind,
    /// The SBML package the rule belongs to, as its conventional prefix: `Some("core")` for the
    /// rules of the core specification, `Some("fbc")` for the rules of a package, and `None` for a
    /// [`RuleKind::LibraryLint`], which belongs to no package - it is a diagnostic of this crate,
    /// not a rule of the standard, and [`kind`](RuleDescriptor::kind) says so.
    ///
    /// The field is the table's own statement of the fact, so a consumer that groups rules or
    /// issues by package reads it instead of deriving a package from the rule id's spelling. The
    /// descriptors of this crate agree with the id convention (a test holds the two together):
    /// every [`RuleKind::SpecRule`] carries a package - the core rules `"core"`, the rules of a
    /// package that prefix - and every lint carries `None`.
    pub package: Option<&'static str>,
    /// The severity of every issue this rule produces.
    pub severity: SbmlIssueSeverity,
    /// A one-line summary of what the rule requires, adapted from the SBML specification.
    ///
    /// A rule whose first sentence does not fit on one line is cut short; such a summary ends
    /// with `…`, so the trailing marker is the signal that the summary points at the rule
    /// rather than quoting it in full.
    pub summary: &'static str,
}

impl RuleDescriptor {
    /// Creates a descriptor from its parts.
    ///
    /// This constructor exists for rule sets that are not part of this crate (an SBML extension
    /// can describe its rules this way); the descriptors of this crate are the table in
    /// [`RuleSet::CORE`], which writes the same information out once per rule.
    ///
    /// The descriptor it builds states no [package](RuleDescriptor::package) (`None`): a rule an
    /// extension describes belongs to no published package, and a constructor that guessed a
    /// package from the id would be the spelling heuristic this field exists to replace. An
    /// extension whose rules belong to a package of their own states that in its documentation;
    /// a constructor that takes the package arrives with the first consumer that needs one.
    pub const fn new(
        id: &'static str,
        kind: RuleKind,
        severity: SbmlIssueSeverity,
        summary: &'static str,
    ) -> Self {
        RuleDescriptor {
            id,
            kind,
            package: None,
            severity,
            summary,
        }
    }
}

/// A set of [`RuleDescriptor`] objects, looked up by rule id.
///
/// The set keeps its rules in declaration order, which is what [`RuleSet::rules`] reports; there
/// is no other ordering, so two lookups of the same id always find the same descriptor. Build a
/// set with [`RuleSet::new`] to describe new rules, and combine it with an existing one through
/// [`RuleSet::with`].
#[derive(Debug, Clone)]
pub struct RuleSet {
    rules: Cow<'static, [RuleDescriptor]>,
}

impl RuleSet {
    /// Every rule id this crate can report.
    ///
    /// The table is the data in the `rules` submodule of this module; it is not built at runtime,
    /// so a lookup cannot fail for a rule id the crate emits.
    pub const CORE: &'static RuleSet = &RuleSet {
        rules: Cow::Borrowed(rules::CORE_TABLE),
    };

    /// Creates a rule set from an explicit list of descriptors.
    ///
    /// The descriptors keep the order they are given in.
    ///
    /// # Panics
    ///
    /// Panics if two descriptors share an id. Two descriptors for one id would make the severity
    /// of an issue depend on the lookup order, which is exactly what this module exists to
    /// prevent.
    pub fn new(rules: Vec<RuleDescriptor>) -> Self {
        let mut seen = Vec::with_capacity(rules.len());
        for rule in rules.iter() {
            if seen.contains(&rule.id) {
                panic!("Two rule descriptors share the id '{}'.", rule.id);
            }
            seen.push(rule.id);
        }
        RuleSet {
            rules: Cow::Owned(rules),
        }
    }

    /// The descriptor of `id`, or `None` if this set does not describe that id.
    pub fn get(&self, id: &str) -> Option<&RuleDescriptor> {
        self.rules.iter().find(|it| it.id == id)
    }

    /// Returns `true` if `id` denotes a specification rule rather than one of this set's library
    /// lints.
    ///
    /// This is the only classification of a rule id in the crate, so the answer cannot drift
    /// between its callers. An id the set does not know at all counts as a specification rule:
    /// the test-suite harness asks about the ids of the suite's own expectation files, which name
    /// specification rules this library may not implement (or even know) yet, and those
    /// expectations have to stay visible in the report. A *reported* issue can never be such an
    /// id, because [`SbmlIssue::new`] panics for an id that is not in [`RuleSet::CORE`].
    ///
    /// The harness asks this for both sides of the comparison — the issues the library reports
    /// and the issues the suite expects — because a `LibraryLint` must not be able to turn a
    /// document the suite expects to pass into a mismatch.
    pub fn is_spec_rule(&self, id: &str) -> bool {
        !matches!(self.get(id), Some(rule) if rule.kind == RuleKind::LibraryLint)
    }

    /// The descriptors of this set, in declaration order.
    pub fn rules(&self) -> &[RuleDescriptor] {
        &self.rules
    }

    /// Combines this set with `other`.
    ///
    /// The result holds the rules of this set, in their order, followed by the rules of `other`
    /// that this set does not already contain, in their order. A descriptor that both sets
    /// describe in the same way is not a conflict, so combining a set with itself is the set
    /// itself.
    ///
    /// # Examples
    ///
    /// The rules of an SBML extension are a rule set of their own; combining them with the core
    /// ones is what a validation call that also checks the extension's rules reports through:
    ///
    /// ```
    /// use biodivine_lib_sbml::{RuleDescriptor, RuleKind, RuleSet, SbmlIssueSeverity};
    ///
    /// let extension = RuleSet::new(vec![RuleDescriptor::new(
    ///     "myext-empty-list",
    ///     RuleKind::SpecRule,
    ///     SbmlIssueSeverity::Error,
    ///     "A <myext:list> element must not be empty.",
    /// )]);
    /// let combined = RuleSet::CORE.with(&extension);
    ///
    /// assert!(combined.is_spec_rule("myext-empty-list"));
    /// assert_eq!(combined.len(), RuleSet::CORE.len() + 1);
    /// assert!(RuleSet::CORE.get("myext-empty-list").is_none());
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if both sets describe the same id differently. A conflicting descriptor would make
    /// the meaning of a rule id depend on which set is looked up first.
    pub fn with(&self, other: &RuleSet) -> RuleSet {
        let mut rules = self.rules.to_vec();
        for rule in other.rules.iter() {
            match self.get(rule.id) {
                None => rules.push(*rule),
                Some(existing) if existing == rule => {}
                Some(existing) => panic!(
                    "Conflicting descriptors for rule id '{}': {existing:?} and {rule:?}.",
                    rule.id
                ),
            }
        }
        RuleSet::new(rules)
    }

    /// The number of rules in this set.
    pub fn len(&self) -> usize {
        self.rules.len()
    }

    /// Returns `true` if this set describes no rules.
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }
}

/// Whether the `<sbml>` root of a document declares a *published* namespace of the package
/// `package`, named by its conventional prefix (`"fbc"`, `"layout"`, ...).
///
/// This is the question a package's document pass opens with, and it is asked of the root's
/// namespace declarations rather than of
/// [`Sbml::declared_package_prefix`](crate::Sbml::declared_package_prefix): that method also needs
/// the package's `required` attribute, so a document that declares the package and omits the
/// attribute would answer "not declared" - and the rule about the missing attribute would never
/// fire. A document that declares no namespace of the package has no content this crate reads as
/// the package's, whatever its `<model>` contains, which is why every pass skips it.
pub(crate) fn declares_package_namespace(root: &XmlElement, package: &str) -> bool {
    root.element()
        .namespace_declarations()
        .into_values()
        .flatten()
        .any(|binding| is_package_namespace_of(binding.uri(), package))
}

/// Whether `element` is an element of the package `package`, named by its conventional prefix, in
/// whichever published version of the package the document binds.
///
/// A package's elements are recognized by their namespace and not by their name: which names the
/// package defines is its content model's business (the type check reads the tables), while "is
/// this an element of the package at all" is what a package's own walk has to decide before it
/// applies the package's rules.
pub(crate) fn is_package_element(element: &XmlElement, package: &str) -> bool {
    element
        .element()
        .namespace()
        .is_some_and(|it| is_package_namespace_of(it.uri(), package))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xml::XmlElement;

    /// An element to attach a test issue to; the issue model does not read it.
    fn element() -> XmlElement {
        let document = biodivine_lib_xml_dom::Document::parse_string("<sbml/>")
            .expect("The test document is well formed.");
        XmlElement::new(
            document
                .root()
                .expect("The test document has a root element."),
        )
    }

    /// A descriptor that this crate does not have, for the tests that need one.
    fn foreign_rule() -> RuleDescriptor {
        RuleDescriptor::new(
            "fbc-99999",
            RuleKind::SpecRule,
            SbmlIssueSeverity::Warning,
            "A test rule.",
        )
    }

    #[test]
    fn known_rule_id_takes_its_severity_and_kind_from_the_table() {
        let issue = SbmlIssue::new("10201", &element(), "Test message.");

        let descriptor = RuleSet::CORE
            .get("10201")
            .expect("The rule table contains rule 10201.");
        assert_eq!(issue.rule(), descriptor.id);
        assert_eq!(issue.severity(), descriptor.severity);
        assert_eq!(issue.kind(), descriptor.kind);

        let lint = SbmlIssue::new("unused-namespace", &element(), "Test message.");
        assert_eq!(lint.severity(), SbmlIssueSeverity::Info);
        assert_eq!(lint.kind(), RuleKind::LibraryLint);
    }

    /// The table's own statement of a rule's package agrees with the rule-id convention, for
    /// every rule of [`RuleSet::CORE`]: a specification rule carries `Some` package - `"core"`
    /// for a bare numeric id, the id's prefix for a prefixed one, and the prefix is a package of
    /// the crate - and a library lint carries `None`, because a lint belongs to no package. The
    /// field is what a consumer reads; this test is what keeps the two from drifting, so a row
    /// added with a package its id does not spell fails here rather than in a consumer's report.
    #[test]
    fn the_packages_of_the_table_agree_with_the_rule_id_convention() {
        // The packages of the crate, one per conventional prefix, from the version table: the
        // same source the package checks resolve through.
        let mut known: Vec<&str> = Vec::new();
        for row in crate::constants::packages::PACKAGE_VERSIONS {
            if !known.contains(&row.prefix) {
                known.push(row.prefix);
            }
        }
        assert!(!known.is_empty(), "the crate knows no package");

        let mut spec_rules = 0usize;
        let mut lints = 0usize;
        for rule in RuleSet::CORE.rules() {
            match rule.kind {
                RuleKind::SpecRule => {
                    spec_rules += 1;
                    let package = rule
                        .package
                        .unwrap_or_else(|| panic!("rule {} states no package", rule.id));
                    let spelled = match rule.id.split_once('-') {
                        None => "core",
                        Some((prefix, _)) => prefix,
                    };
                    assert_eq!(
                        package, spelled,
                        "rule {} spells the package {}, the table states {package}",
                        rule.id, spelled
                    );
                    assert!(
                        package == "core" || known.contains(&package),
                        "rule {} names the package {package}, which is not a package of the crate",
                        rule.id
                    );
                }
                RuleKind::LibraryLint => {
                    lints += 1;
                    assert_eq!(
                        rule.package, None,
                        "the lint {} belongs to no package, so it states none",
                        rule.id
                    );
                }
            }
        }
        assert!(spec_rules > 0 && lints > 0, "the table holds no rules");

        // The constructor's documented contract: a descriptor it builds states no package.
        let foreign = RuleDescriptor::new(
            "myext-rule",
            RuleKind::SpecRule,
            SbmlIssueSeverity::Error,
            "A test rule of an extension.",
        );
        assert_eq!(foreign.package, None);
    }

    #[test]
    #[should_panic(expected = "99999")]
    fn unknown_rule_id_panics() {
        SbmlIssue::new("99999", &element(), "Test message.");
    }

    /// The division of labour the type's documentation states, measured end to end: the message
    /// says *what* is wrong, the element says *which* object. A real rule issue on a named
    /// object locates it through its element, and its message names the object only by tag.
    #[test]
    fn an_issue_on_a_named_object_locates_it_through_its_element() {
        // A Level 3 species without `hasOnlySubstanceUnits`: the sanity check reports the missing
        // required attribute on the species element itself (rule `20623`).
        let document = crate::Sbml::read_str(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model>
    <listOfCompartments><compartment id="c1" size="1" constant="true"/></listOfCompartments>
    <listOfSpecies>
      <species id="s1" compartment="c1" boundaryCondition="false" constant="false"/>
    </listOfSpecies>
  </model>
</sbml>"#,
        )
        .expect("The test document is well formed.");
        let issues = document
            .validate()
            .expect("Validation of a well-formed document runs");
        let issue = issues
            .iter()
            .find(|it| it.message().contains("hasOnlySubstanceUnits"))
            .expect("The missing required attribute is reported");
        assert_eq!(issue.rule(), "20623", "the message is: {}", issue.message());
        // The element is the locator: it is the species element, and its `id` is the species'.
        assert_eq!(
            XmlElement::new(issue.element().clone()).tag_name(),
            "species"
        );
        let attributes = issue.element().attributes();
        let id = attributes
            .iter()
            .find(|(name, _)| name.local_name_str() == "id")
            .map(|(_, value)| value.as_str());
        assert_eq!(id, Some("s1"), "the issue's element is the species `s1`");
        // …and this message, like most, names the rule's subject by tag rather than by `id`,
        // which is why the documentation sends a reader to the element rather than the text.
        assert!(
            !issue.message().contains("s1"),
            "the message of rule 20623 now embeds the object's id: {}",
            issue.message()
        );
    }

    #[test]
    fn rule_ids_are_unique_and_shaped_like_their_kind() {
        let mut seen = Vec::new();
        for rule in RuleSet::CORE.rules() {
            assert!(
                !seen.contains(&rule.id),
                "The rule id '{}' appears twice in the table.",
                rule.id
            );
            seen.push(rule.id);
            assert_eq!(
                is_specification_rule_id(rule.id),
                rule.kind == RuleKind::SpecRule,
                "The id '{}' does not have the shape of its kind {:?}.",
                rule.id,
                rule.kind
            );
        }
    }

    /// The specification's rule id shape: five digits, optionally prefixed by a package name.
    fn is_specification_rule_id(id: &str) -> bool {
        let number = match id.split_once('-') {
            Some((package, number)) => {
                if package.is_empty() || !package.chars().all(|it| it.is_ascii_lowercase()) {
                    return false;
                }
                number
            }
            None => id,
        };
        number.len() == 5 && number.chars().all(|it| it.is_ascii_digit())
    }

    /// One rule id whose state is not the simple "described by the rule table \u21d4 compared" one.
    ///
    /// The generic test below reconciles the rule table with `validated-rules.txt` for every
    /// package. This table holds every id whose placement deviates from the simple state, with the
    /// reason: the ids the seven per-package rule lists used to carry as `*_ELSEWHERE`, `BORROWED`
    /// and `STRUCK` groups, the `#` lines of the comparison file, and the ids the rule table
    /// describes without comparing. A new deviation fails the test until it is either resolved or
    /// recorded here with its reason.
    struct RuleListException {
        /// The rule id.
        id: &'static str,
        /// Where the id sits, and what the test asserts about that placement.
        state: ExceptionState,
        /// Why the id is not in the simple state, for a reader of the test output.
        reason: &'static str,
    }

    /// The placement states of [`RuleListException`], each with the assertions it carries.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum ExceptionState {
        /// The crate checks the rule under the id of the core rule whose sentence it repeats or
        /// extends and never emits the package id: the package id is a `#` line, not a descriptor.
        CheckedElsewhere,
        /// The crate does not check the rule: the package id is a `#` line, not a descriptor, and
        /// the module documentation groups and justifies the gap.
        NotChecked,
        /// The rule table describes the id and the comparison file keeps it as a `#` line: the
        /// check exists but is not complete over the corpus (VALIDATION.md names the gap).
        Incomplete,
        /// The rule table describes the id and the comparison file does not carry it at all: the
        /// check emits it but its reports are not compared (the coverage matrix's `partial`).
        NotCompared,
        /// The released appendix of the package no longer states the id; neither the rule table nor
        /// the comparison file may carry it.
        Struck,
        /// The id is another package's rule, stated inside this package's appendix; its comparison
        /// line is its own package's, and the borrowing package's module page names it.
        Borrowed,
    }

    /// The exception table of [`the_rule_table_and_the_comparison_set_agree_for_every_package`].
    const RULE_LIST_EXCEPTIONS: &[RuleListException] = &[
        RuleListException {
            id: "arrays-10204",
            state: ExceptionState::CheckedElsewhere,
            reason: "core rule 10201 word for word; the crate reports the wrong-namespace `<math>` under 10201 and never emits the package id",
        },
        RuleListException {
            id: "distrib-10205",
            state: ExceptionState::CheckedElsewhere,
            reason: "widens the permitted `definitionURL` values of core rule 10205; the crate reports under 10205 and never emits the package id",
        },
        RuleListException {
            id: "arrays-10101",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "arrays-10102",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "arrays-10205",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "arrays-10210",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "arrays-20116",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "arrays-20308",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "distrib-10101",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "distrib-10102",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "distrib-10303",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "distrib-20309",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "distrib-20351",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-10101",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-10102",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-10301",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-10302",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-10303",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-10304",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-10305",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-10306",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-10307",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-10308",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-10309",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-10310",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-10311",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-10312",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-10313",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-10314",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-10315",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-10316",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-10317",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-10318",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-20102",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-20204",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-20502",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-20505",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "dyn-20507",
            state: ExceptionState::NotChecked,
            reason: "the crate does not check the rule; the module documentation groups and justifies the gap, and the comparison file keeps the id as a comment",
        },
        RuleListException {
            id: "fbc-20509",
            state: ExceptionState::Incomplete,
            reason: "the crate implements the rule but not completely over the corpus, so the comparison file keeps it as a comment with the reason in VALIDATION.md",
        },
        RuleListException {
            id: "fbc-20302",
            state: ExceptionState::NotCompared,
            reason: "the rule table describes the id and nothing emits it: the crate checks the Version 3 sentence (`fbc-20304`) where Versions 1 and 2 state this one (VALIDATION.md, rule applicability)",
        },
        RuleListException {
            id: "layout-20403",
            state: ExceptionState::NotCompared,
            reason: "the crate emits the id but its reports disagree with the suite's expectations on the corpus; the coverage matrix records it as `partial` and VALIDATION.md names the disagreement",
        },
        RuleListException {
            id: "layout-20407",
            state: ExceptionState::NotCompared,
            reason: "the crate emits the id but its reports disagree with the suite's expectations on the corpus; the coverage matrix records it as `partial` and VALIDATION.md names the disagreement",
        },
        RuleListException {
            id: "layout-20803",
            state: ExceptionState::NotCompared,
            reason: "the crate emits the id but its reports disagree with the suite's expectations on the corpus; the coverage matrix records it as `partial` and VALIDATION.md names the disagreement",
        },
        RuleListException {
            id: "layout-20911",
            state: ExceptionState::NotCompared,
            reason: "the crate emits the id but its reports disagree with the suite's expectations on the corpus; the coverage matrix records it as `partial` and VALIDATION.md names the disagreement",
        },
        RuleListException {
            id: "layout-21003",
            state: ExceptionState::NotCompared,
            reason: "the crate emits the id but its reports disagree with the suite's expectations on the corpus; the coverage matrix records it as `partial` and VALIDATION.md names the disagreement",
        },
        RuleListException {
            id: "layout-21011",
            state: ExceptionState::NotCompared,
            reason: "the crate emits the id but its reports disagree with the suite's expectations on the corpus; the coverage matrix records it as `partial` and VALIDATION.md names the disagreement",
        },
        RuleListException {
            id: "layout-21305",
            state: ExceptionState::NotCompared,
            reason: "the crate emits the id but its reports disagree with the suite's expectations on the corpus; the coverage matrix records it as `partial` and VALIDATION.md names the disagreement",
        },
        RuleListException {
            id: "layout-21503",
            state: ExceptionState::NotCompared,
            reason: "the crate emits the id but its reports disagree with the suite's expectations on the corpus; the coverage matrix records it as `partial` and VALIDATION.md names the disagreement",
        },
        RuleListException {
            id: "layout-21603",
            state: ExceptionState::NotCompared,
            reason: "the crate emits the id but its reports disagree with the suite's expectations on the corpus; the coverage matrix records it as `partial` and VALIDATION.md names the disagreement",
        },
        RuleListException {
            id: "qual-20310",
            state: ExceptionState::NotCompared,
            reason: "the crate emits the id but its reports disagree with the suite's expectations on the corpus; the coverage matrix records it as `partial` and VALIDATION.md names the disagreement",
        },
        RuleListException {
            id: "qual-20508",
            state: ExceptionState::NotCompared,
            reason: "the crate emits the id but its reports disagree with the suite's expectations on the corpus; the coverage matrix records it as `partial` and VALIDATION.md names the disagreement",
        },
        RuleListException {
            id: "qual-20607",
            state: ExceptionState::NotCompared,
            reason: "the crate emits the id but its reports disagree with the suite's expectations on the corpus; the coverage matrix records it as `partial` and VALIDATION.md names the disagreement",
        },
        RuleListException {
            id: "multi-20804",
            state: ExceptionState::Struck,
            reason: "the released appendix no longer states the id (struck out or commented out in its LaTeX source); neither the rule table nor the comparison file may carry it",
        },
        RuleListException {
            id: "multi-20905",
            state: ExceptionState::Struck,
            reason: "the released appendix no longer states the id (struck out or commented out in its LaTeX source); neither the rule table nor the comparison file may carry it",
        },
        RuleListException {
            id: "multi-20906",
            state: ExceptionState::Struck,
            reason: "the released appendix no longer states the id (struck out or commented out in its LaTeX source); neither the rule table nor the comparison file may carry it",
        },
        RuleListException {
            id: "multi-20908",
            state: ExceptionState::Struck,
            reason: "the released appendix no longer states the id (struck out or commented out in its LaTeX source); neither the rule table nor the comparison file may carry it",
        },
        RuleListException {
            id: "multi-20909",
            state: ExceptionState::Struck,
            reason: "the released appendix no longer states the id (struck out or commented out in its LaTeX source); neither the rule table nor the comparison file may carry it",
        },
        RuleListException {
            id: "multi-20910",
            state: ExceptionState::Struck,
            reason: "the released appendix no longer states the id (struck out or commented out in its LaTeX source); neither the rule table nor the comparison file may carry it",
        },
        RuleListException {
            id: "multi-20911",
            state: ExceptionState::Struck,
            reason: "the released appendix no longer states the id (struck out or commented out in its LaTeX source); neither the rule table nor the comparison file may carry it",
        },
        RuleListException {
            id: "multi-21001",
            state: ExceptionState::Struck,
            reason: "the released appendix no longer states the id (struck out or commented out in its LaTeX source); neither the rule table nor the comparison file may carry it",
        },
        RuleListException {
            id: "multi-21002",
            state: ExceptionState::Struck,
            reason: "the released appendix no longer states the id (struck out or commented out in its LaTeX source); neither the rule table nor the comparison file may carry it",
        },
        RuleListException {
            id: "multi-21003",
            state: ExceptionState::Struck,
            reason: "the released appendix no longer states the id (struck out or commented out in its LaTeX source); neither the rule table nor the comparison file may carry it",
        },
        RuleListException {
            id: "multi-21004",
            state: ExceptionState::Struck,
            reason: "the released appendix no longer states the id (struck out or commented out in its LaTeX source); neither the rule table nor the comparison file may carry it",
        },
        RuleListException {
            id: "comp-20101",
            state: ExceptionState::Borrowed,
            reason: "the dyn appendix states the extension of `SBase` with this comp rule, so a dyn document is never reported under it and the comparison line is comp's",
        },
    ];

    /// The rule table, the comparison set and the module pages agree, for every package.
    ///
    /// This is the one place the per-package rule lists are reconciled: it derives everything from
    /// the three artifacts that hold the facts - the rule table, `validated-rules.txt` and the
    /// module pages - and from [`RULE_LIST_EXCEPTIONS`], which records every id whose state
    /// deviates from the simple one. For every package prefix of
    /// [`PACKAGE_VERSIONS`](crate::constants::packages::PACKAGE_VERSIONS):
    ///
    ///  1. every id of the rule table is a bare (compared) id of the comparison file, a `#`
    ///     (adjudicated) id there, or an exception; and every bare or `#` id of the file is a rule
    ///     table id or an exception; and no id is both bare and `#`;
    ///  2. every exception sits where its state says it sits;
    ///  3. where the package has a module page that claims its rules by id, every rule table id is
    ///     named on the page, and every borrowed id is named on one of the pages. The page claim is
    ///     verified where a page exists: today exactly the three packages below print their full
    ///     inventory on their module page; a prefix without such a page is not checked for page
    ///     claims, and the absence of a page is not a failure.
    ///
    /// The core ids of the comparison file are not part of this test: a core id is compared as
    /// written, and some of them are reported by the corpus harness itself rather than by the crate
    /// (VALIDATION.md's measuring section points at the command that names them). Only the package
    /// ids are checked, and every package id of the file must carry a prefix of this crate.
    #[test]
    fn the_rule_table_and_the_comparison_set_agree_for_every_package() {
        use std::collections::{BTreeMap, BTreeSet};

        let file = std::fs::read_to_string("validated-rules.txt")
            .expect("the corpus gate reads this file from the crate root");

        // The package prefixes of the crate, one per package, in the order the table states them.
        let mut prefixes: Vec<&str> = Vec::new();
        for row in crate::constants::packages::PACKAGE_VERSIONS {
            if !prefixes.contains(&row.prefix) {
                prefixes.push(row.prefix);
            }
        }
        assert!(!prefixes.is_empty(), "the crate knows no package");

        // The ids of the rule table, by package prefix.
        let mut described: BTreeMap<&str, BTreeSet<&str>> = prefixes
            .iter()
            .map(|prefix| (*prefix, BTreeSet::new()))
            .collect();
        for rule in RuleSet::CORE.rules() {
            if let Some((prefix, _)) = rule.id.split_once('-') {
                if let Some(set) = described.get_mut(prefix) {
                    set.insert(rule.id);
                }
            }
        }

        // The two states of the comparison file, by package prefix.
        let mut compared: BTreeMap<&str, BTreeSet<&str>> = prefixes
            .iter()
            .map(|prefix| (*prefix, BTreeSet::new()))
            .collect();
        let mut adjudicated: BTreeMap<&str, BTreeSet<&str>> = prefixes
            .iter()
            .map(|prefix| (*prefix, BTreeSet::new()))
            .collect();
        for line in file.lines().map(|it| it.trim()).filter(|it| !it.is_empty()) {
            let (is_comment, id) = match line.strip_prefix('#') {
                Some(rest) => (true, rest.trim()),
                None => (false, line),
            };
            let Some((prefix, number)) = id.split_once('-') else {
                // A core id (five digits, no prefix): the harness's own comparison set, not the
                // crate's rule table; VALIDATION.md's measuring section points at the command that
                // names the special ones.
                continue;
            };
            assert!(
                prefixes.contains(&prefix),
                "the comparison file carries `{line}`, whose prefix is not a package of this crate"
            );
            assert!(
                number.len() == 5 && number.chars().all(|it| it.is_ascii_digit()),
                "the comparison file carries `{line}`, which is not a rule id of the \
                 specification shape"
            );
            if is_comment {
                adjudicated.get_mut(prefix).unwrap().insert(id);
            } else {
                compared.get_mut(prefix).unwrap().insert(id);
            }
        }

        // The exception table itself: unique ids, each of a package of this crate.
        let mut seen = BTreeSet::new();
        for exception in RULE_LIST_EXCEPTIONS {
            assert!(
                seen.insert(exception.id),
                "the exception table carries `{}` twice",
                exception.id
            );
            let (prefix, _) = exception
                .id
                .split_once('-')
                .expect("every exception id is a package rule id");
            assert!(
                prefixes.contains(&prefix),
                "the exception table carries `{}`, whose prefix is not a package of this crate",
                exception.id
            );
        }

        for prefix in &prefixes {
            let table = described
                .get(prefix)
                .expect("the prefixes come from the table");
            let bare = compared
                .get(prefix)
                .expect("the prefixes come from the file");
            let commented = adjudicated
                .get(prefix)
                .expect("the prefixes come from the file");
            let exceptions: BTreeSet<&str> = RULE_LIST_EXCEPTIONS
                .iter()
                .filter(|it| it.id.starts_with(&format!("{prefix}-")))
                .map(|it| it.id)
                .collect();

            // No id is both compared and adjudicated.
            assert!(
                bare.is_disjoint(commented),
                "the comparison file carries an id of the {prefix} package as both a compared \
                 and an adjudicated one: {:?}",
                bare.intersection(commented).collect::<Vec<_>>()
            );

            // (1) The rule table and the comparison file agree, up to the exception table.
            for id in table {
                assert!(
                    bare.contains(id) || commented.contains(id) || exceptions.contains(id),
                    "the rule table describes `{id}`, which the comparison file does not carry \
                     and RULE_LIST_EXCEPTIONS does not record"
                );
            }
            for id in bare.iter().chain(commented.iter()) {
                assert!(
                    table.contains(id) || exceptions.contains(id),
                    "the comparison file carries `{id}` of the {prefix} package, which the rule \
                     table does not describe and RULE_LIST_EXCEPTIONS does not record"
                );
            }

            // (2) Every exception of this package sits where its state says it sits.
            for exception in RULE_LIST_EXCEPTIONS
                .iter()
                .filter(|it| it.id.starts_with(&format!("{prefix}-")))
            {
                let (id, state) = (exception.id, exception.state);
                let why = exception.reason;
                match state {
                    ExceptionState::CheckedElsewhere | ExceptionState::NotChecked => assert!(
                        !table.contains(id) && commented.contains(id) && !bare.contains(id),
                        "the exception `{id}` ({why}) must be a `#` line of the comparison file \
                         and no rule of the rule table"
                    ),
                    ExceptionState::Incomplete => assert!(
                        table.contains(id) && commented.contains(id) && !bare.contains(id),
                        "the exception `{id}` ({why}) must be described by the rule table and a \
                         `#` line of the comparison file"
                    ),
                    ExceptionState::NotCompared => assert!(
                        table.contains(id) && !commented.contains(id) && !bare.contains(id),
                        "the exception `{id}` ({why}) must be described by the rule table and \
                         absent from the comparison file"
                    ),
                    ExceptionState::Struck => assert!(
                        !table.contains(id) && !commented.contains(id) && !bare.contains(id),
                        "the exception `{id}` ({why}) must be in neither the rule table nor the \
                         comparison file"
                    ),
                    ExceptionState::Borrowed => {}
                }
            }
        }

        // The borrowed id: another package's rule, stated inside this package's appendix. Its
        // comparison line is its own package's, and it is never commented out.
        for exception in RULE_LIST_EXCEPTIONS {
            if exception.state != ExceptionState::Borrowed {
                continue;
            }
            let (prefix, _) = exception
                .id
                .split_once('-')
                .expect("a borrowed id is a package id");
            assert!(
                described[prefix].contains(exception.id) && compared[prefix].contains(exception.id),
                "the borrowed id `{}` is not a described, compared id of its own package",
                exception.id
            );
            assert!(
                !adjudicated.values().any(|set| set.contains(exception.id)),
                "the borrowed id `{}` must not be commented out: its line belongs to its own \
                 package",
                exception.id
            );
        }

        // (3) The module pages. The page claim is verified where a page exists: these are the
        // three packages whose module page prints the full rule inventory, and the test that found
        // them (`the_module_page_names_every_rule_it_claims`, one per package) is what this check
        // replaces. A package without such a page states its gap in prose instead, and there is
        // nothing to reconcile a page against.
        const MODULE_PAGES: &[(&str, &str)] = &[
            ("arrays", include_str!("../arrays/mod.rs")),
            ("distrib", include_str!("../distrib/mod.rs")),
            ("dyn", include_str!("../dyn/mod.rs")),
        ];
        for (prefix, page) in MODULE_PAGES {
            for id in described
                .get(prefix)
                .expect("the prefixes come from the table")
            {
                assert!(
                    page.contains(id),
                    "the module page of the {prefix} package does not name `{id}`, which the \
                     rule table describes"
                );
            }
        }
        for exception in RULE_LIST_EXCEPTIONS {
            if exception.state == ExceptionState::Borrowed {
                assert!(
                    MODULE_PAGES
                        .iter()
                        .any(|(_, page)| page.contains(exception.id)),
                    "no module page names the borrowed id `{}`",
                    exception.id
                );
            }
        }
    }

    #[test]
    fn rule_set_iteration_order_is_the_declaration_order() {
        let core = RuleSet::CORE;
        // Building the same set again from its own rules reproduces the order exactly.
        let rebuilt = RuleSet::new(core.rules().to_vec());
        assert_eq!(core.rules(), rebuilt.rules());

        // The rules are grouped: core, then each package, then the lints; within a group the rule
        // numbers increase strictly.
        let mut last_group: Option<String> = None;
        let mut last_number = 0;
        for rule in core.rules() {
            if rule.kind == RuleKind::LibraryLint {
                continue;
            }
            let (group, number) = match rule.id.split_once('-') {
                Some((package, number)) => (
                    package.to_string(),
                    number.parse::<u32>().expect("A numeric rule id."),
                ),
                None => (String::new(), rule.id.parse().expect("A numeric rule id.")),
            };
            if last_group.as_deref() != Some(group.as_str()) {
                last_group = Some(group);
            } else {
                assert!(
                    number > last_number,
                    "The rule id '{}' is out of order in the table.",
                    rule.id
                );
            }
            last_number = number;
        }
        assert_eq!(
            core.rules().last().map(|it| it.kind),
            Some(RuleKind::LibraryLint),
            "The library lints are the last rules of the table."
        );
    }

    #[test]
    fn spec_rule_classification_covers_unknown_ids() {
        let core = RuleSet::CORE;
        assert!(core.is_spec_rule("10201"));
        assert!(!core.is_spec_rule("SANITY_CHECK"));
        assert!(!core.is_spec_rule("unused-namespace"));
        // An id of the SBML test suite that this library does not implement.
        assert!(core.is_spec_rule("80701"));
    }

    #[test]
    fn combining_rule_sets_is_deterministic_and_rejects_conflicts() {
        let core = RuleSet::CORE;
        let foreign = RuleSet::new(vec![foreign_rule()]);

        assert_eq!(core.with(core).rules(), core.rules());
        let combined = core.with(&foreign);
        assert_eq!(combined.len(), core.len() + 1);
        assert_eq!(&combined.rules()[..core.len()], core.rules());
        assert_eq!(combined.rules().last(), Some(&foreign_rule()));
        assert_eq!(foreign.with(core).rules().last(), core.rules().last());

        let conflict = RuleSet::new(vec![RuleDescriptor::new(
            "10201",
            RuleKind::LibraryLint,
            SbmlIssueSeverity::Info,
            "A conflict.",
        )]);
        assert!(std::panic::catch_unwind(|| core.with(&conflict)).is_err());
    }

    #[test]
    #[should_panic(expected = "share the id")]
    fn duplicate_rule_ids_are_rejected() {
        RuleSet::new(vec![foreign_rule(), foreign_rule()]);
    }
}
