//! The project's own documentation rather than the API's: five pages about the standard, about what
//! this crate covers of it, and about the decisions behind the library.
//!
// One lint allowance, and it is a consequence of the crate root re-exporting four of the five
// documentation pages ([`design`], [`package_coverage`], [`rule_coverage`] and [`specification`]):
// a bare page label in this module's own documentation then resolves to the same page as the
// explicit `crate::documentation::<page>` target, which is what `rustdoc::redundant_explicit_links`
// calls redundant. The redundancy is deliberate here, and a label that stops resolving fails the doc
// build's broken-link deny.
#![allow(rustdoc::redundant_explicit_links)]
//! ## Overview
//!
//! This module is documentation rather than API. It exists so that the reasoning behind the library
//! and the state of its specification coverage are reachable from the same place as the API
//! reference, instead of living only in files that a reader of the documentation would never find.
//! Four of the pages are the repository's design documents, included verbatim with [`include_str!`],
//! so a change to a document cannot leave the API documentation behind, and the documents stay
//! readable in a plain editor or on a code host. The fifth,
//! [validation](crate::documentation::validation), is written here rather than included: it is the
//! reading guide of a report rather than a design decision of the repository, so it has no document
//! of its own to stay in step with.
//!
//! ## The pages
//!
//! The table is the source of truth for what each page contains. Each submodule below carries its
//! own summary, which is what a module list prints, and the four included pages say nothing more
//! than that summary above their own title; [`validation`](crate::documentation::validation) is the
//! page itself.
//!
//! | page | contents |
//! | --- | --- |
//! | [`specification`](crate::documentation::specification) | what SBML consists of (levels, versions, packages, the shape of a document), which module of this crate implements which part of it, and what the crate deliberately does not do |
//! | [`package_coverage`](crate::documentation::package_coverage) | every Level 3 package in one row: whether it is typed, how many rules its specification states, how many the crate reports, and the technical reason for anything out of scope |
//! | [`validation`](crate::documentation::validation) | how to read a report: what an issue names, the two kinds and the severities, the six lints, what this crate does not check, and what to do about each finding |
//! | [`design`](crate::documentation::design) | why the library is built the way it is: the handle model, the validation abstraction, levels as deltas, the typed MathML layer, the extension cast, the declarations, namespaces, cancellation, the walk guard, and the policy that keeps the lint gate closed |
//! | [`rule_coverage`](crate::documentation::rule_coverage) | which specification rules this crate implements, per level, version and package, with the gaps named - generated from `spec-coverage/rules.csv`, so it cannot drift from the matrix |
//!
//! ## Where to start
//!
//! Read [`specification`] first: it is the map from the
//! standard to this crate. Then [`package_coverage`], which
//! is the answer to "is the part of SBML I need supported", and
//! [`rule_coverage`] for the per-rule detail behind that
//! answer. [`validation`](crate::documentation::validation) is the page a reader needs once a report
//! is in front of them, and [`design`] is for a reader who wants to
//! know why the library is built this way, or who is about to change it.
//!
//! Every number in these pages is anchored to something a reader can re-derive. The coverage matrix
//! (`spec-coverage/rules.csv`), `validated-rules.txt` and the rule table ship with the crate, and
//! `src/documentation/tests.rs` re-derives from them every count in the table of the package coverage
//! page and in `README.md`, so a change of a package that forgets one fails the test run.
//! The rest name their measuring command; a corpus figure names
//! the tooling that produced it, with the command - that tooling, the scripts under `scripts/` and
//! the recorded baseline beside them, is repository tooling rather than part of the package, so such
//! a figure is reproducible in a clone of the repository rather than in a `.crate`. The few numbers
//! that were established once while the design was being worked out are marked as such and name the
//! gate that keeps them at their value today.
//!
//! This module carries two doctests, and each is a page's own example: the report example of
//! [`validation`](crate::documentation::validation), and the document-resolution example of
//! [`design`], which is the `rust` block of `docs/design/decisions.md`
//! and runs from the included page. Neither reads module data: the numbers of a page are held to the
//! crate by `tests.rs` rather than by a doctest.
//!
//! ## Outside this crate
//!
//! "How do I write an SBML extension" is not a page here: the reference is
//! `examples/extension_example.rs`, which the [`extension`] module documents, and it is compiled and
//! run by `tests/extension_example.rs`. Both are part of the repository rather than of the package.
//! The Biodivine book, a repository of its own, teaches the library and the standard together in
//! Rust and in Python. The attribution of the specification text these pages adapt is on the crate's
//! main page and in `README.md`.
//!

// The names the documentation above links to without a path, imported for the documentation build
// alone (see the comment on the `#[cfg(doc)]` imports of `src/lib.rs`).
#[cfg(doc)]
use crate::extension;

/// What SBML consists of, and where this crate implements it.
#[doc = include_str!("../docs/design/specification.md")]
pub mod specification {}

/// Why the library is built the way it is.
#[doc = include_str!("../docs/design/decisions.md")]
pub mod design {}

/// Every Level 3 package in one row, with the decision behind it.
#[doc = include_str!("../docs/design/package-coverage.md")]
pub mod package_coverage {}

/// How to read a validation report, and what this crate does not check.
///
/// [`Sbml::validate`](crate::Sbml::validate) returns a list. Each entry names the rule that found the
/// problem, the kind of rule it is, the [category](crate::RuleCategory) it states (validity,
/// consistency, modeling practice, or a diagnostic of this library), the severity the rule assigns,
/// the element it was found on, and a message that explains it. An empty list means this crate
/// found nothing among the checks it runs, which is not the same as "the document is valid in every
/// respect": the section on what is not checked below says what a clean report can still hide. A
/// document that breaks a rule still reads, so the usual next step is to fix it and call
/// [`Sbml::validate`](crate::Sbml::validate) again, with [`Sbml::validate_with`](crate::Sbml::validate_with)
/// if the rules of a package should run too.
///
/// The report [`Sbml::validate`](crate::Sbml::validate) returns is the one the
/// [recommended](crate::ValidationProfile::recommended) profile holds: every rule the crate checks
/// except the undeclared-unit rules, whose reports would repeat "no unit declared" for most
/// documents. [`ValidationProfile::validity`](crate::ValidationProfile::validity) answers "is this
/// legal SBML?" with the validity rules and the diagnostics only, and
/// [`Sbml::validate_profile`](crate::Sbml::validate_profile) runs any profile - the SBML
/// test-suite harness and the corpus tools run the [complete](crate::ValidationProfile::complete)
/// one, because a comparison against the suite's expectation files needs every rule the crate can
/// report.
///
/// ## The two kinds of report
///
///  * A **specification rule** ([`RuleKind::SpecRule`](crate::RuleKind::SpecRule)): the id is the id
///    the standard gives that rule (`10301`, `qual-20804`, ...), and the severity is `Error` for a
///    rule the standard requires and `Warning` for one it recommends.
///  * A **library lint** ([`RuleKind::LibraryLint`](crate::RuleKind::LibraryLint)): a diagnostic of
///    this crate rather than a rule of the standard, so the document is valid SBML without it. Six
///    exist: `SANITY_CHECK` (the one with severity `Error`: an element is not type-consistent, so its
///    typed view cannot be used), `not-validated`, `unused-namespace`, `unmodelled-level`,
///    `unmodelled-package` and `partially-checked-level` (one per Level 2 document, naming what a
///    report without errors still leaves open).
///
/// The [rule table](crate::RuleSet::CORE) is where an id acquires its kind and its severity, so a
/// report cannot carry a severity its rule does not have. Only specification rules are comparable
/// with the expectation files of the SBML test suite, which is why a lint can never turn a document
/// the suite expects to pass into a mismatch.
///
/// ## What this crate does not check
///
///  * **Not every rule of the standard.** Of the `validation` rules, the ones
///    [the rule coverage page](crate::documentation::rule_coverage) lists as implemented are
///    checked, and that page names every gap by rule id; the `consistency` and `modeling` families
///    joined the report as the stages of the rule-coverage programme landed - the SBO-branch,
///    unit-consistency and declared-unit families are reported - and the recorded ids name their
///    reasons on the [rule coverage](crate::documentation::rule_coverage) page. Every rule of the table states its
///    [category](crate::RuleCategory), and a [`ValidationProfile`](crate::ValidationProfile)
///    filters a run by the categories and the rule ids; the decision is `D24` of the design page.
///  * **The content of a package this crate does not type.** The typed packages are `arrays`, `comp`,
///    `distrib`, `dyn`, `fbc`, `groups`, `layout`, `multi`, `qual` and `req`; a document that declares
///    `render` or `spatial` is reported once with the `unmodelled-package` lint, and its content stays
///    readable and editable but is not validated
///    ([the package coverage page](crate::documentation::package_coverage) states why each of them is
///    not typed).
///  * **A document of a published level this crate does not model.** It resolves no object model and
///    is reported with the `unmodelled-level` lint; Level 1 is the case today.
///  * **The subtree below an element whose typed view is unusable.** The walk reports one
///    `not-validated` note on that element and does not descend into it.
///  * **Two rules the XML layer satisfies for it**: 10101 (the document is UTF-8) and 10104 (it
///    parses), because [biodivine_lib_xml_dom] rejects anything else while reading.
///  * **A document nested deeper than [`MAX_DOCUMENT_DEPTH`](crate::MAX_DOCUMENT_DEPTH) elements.**
///    The passes of a validation are recursive, so such a document is refused with
///    [`SbmlError::NestingTooDeep`](crate::SbmlError::NestingTooDeep) instead of being walked - a
///    stack overflow would abort the process rather than report. It still reads and still serializes,
///    so a caller that only has to inspect it can do so.
///
/// ## How to act on a report
///
///  1. Read the `Error`s first. A specification `Error` is a defect of the document, and the message
///     quotes the rule that states it.
///  2. A `not-validated` note means the subtree below that element was not walked. Its message names
///     the first rule that made the typed view unusable; fixing that rule is what gets the subtree
///     checked.
///  3. The typed accessors remain unsafe on an element with a type-check problem, so read such an
///     element through [`XmlElement`](crate::xml::XmlElement) until the problem is fixed.
///  4. A `Warning` is a recommendation of the standard and an `Info` issue is a diagnostic of this
///     crate; neither makes a document invalid.
///  5. A `SANITY_CHECK` error is the crate saying it cannot interpret an element at all, so it is
///     neither a specification defect nor a skipped subtree: the element's typed view is unusable,
///     the attribute or child it names is what to fix, and until then read that element through
///     [`XmlElement`](crate::xml::XmlElement). A nonzero count of these is a regression signal
///     (`VALIDATION.md`) rather than a property of the document.
///
/// The example below is the whole of the interaction: a document with one defect, the report it
/// earns, and the fields a program reads out of one issue.
///
/// ```
/// use biodivine_lib_sbml::Sbml;
///
/// let source = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
///   <model id="m"><listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
///   <listOfSpecies>
///     <species id="s" compartment="c" initialAmount="5" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/>
///     <species id="s" compartment="c" initialAmount="1" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/>
///   </listOfSpecies></model></sbml>"#;
/// let document = Sbml::read_str(source)?;
/// let report = document.validate()?;
///
/// // One rule is broken, and the report names it: two species share one identifier.
/// assert_eq!(report.len(), 1, "{report:?}");
/// let issue = &report[0];
/// assert_eq!(issue.rule(), "10301");
/// assert_eq!(issue.severity(), biodivine_lib_sbml::SbmlIssueSeverity::Error);
/// assert!(issue.message().contains("already present"), "{}", issue.message());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// ## Where the mechanism is written down
///
/// The phases of a call, the walk guard, the lints and rule injection are
/// [the design page](crate::documentation::design)'s business rather than this page's.
pub mod validation {}

/// Which specification rules this crate implements, per level and package, with the gaps named.
#[doc = include_str!("../docs/design/rule-coverage.md")]
pub mod rule_coverage {}

#[cfg(test)]
mod tests;
