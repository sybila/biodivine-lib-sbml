//! Project documentation: the specification this crate implements, the decisions behind it, and the
//! coverage of its rules.
//!
//! This module is documentation rather than API. It exists so that the reasoning behind the library and
//! the state of its specification coverage are reachable from the same place as the API reference,
//! instead of living only in files that a reader of the documentation would never find. The pages are
//! the repository's design documents, included verbatim with [`include_str!`], so a change to a document
//! cannot leave the API documentation behind, and the documents stay readable in a plain editor or on a
//! code host.
//!
//! This module has no doctest that reads module data, and the exception is deliberate: it publishes
//! prose pages, not data. The reading order below is what its example would otherwise be.
//!
//! ## The pages
//!
//! The table is the source of truth for what each page contains; the one-line doc comment of each
//! submodule below only says what the page is for.
//!
//! | page | contents |
//! | --- | --- |
//! | [`specification`](crate::documentation::specification) | what SBML consists of (levels, versions, packages, the shape of a document), which module of this crate implements which part of it, and what the crate deliberately does not do |
//! | [`package_coverage`](crate::documentation::package_coverage) | every Level 3 package in one row: whether it is typed, how many rules its specification states, how many the crate reports, and the technical reason for anything out of scope |
//! | [`design`](crate::documentation::design) | why the library is built the way it is: the handle model, the validation abstraction, levels as deltas, the typed MathML layer, the extension cast, the declarations, namespaces, cancellation, the walk guard, and the policy that keeps the lint gate closed |
//! | [`rule_coverage`](crate::documentation::rule_coverage) | which specification rules this crate implements, per level, version and package, with the gaps named - generated from `spec-coverage/rules.csv`, so it cannot drift from the matrix |
//!
//! ## Where to start
//!
//! Read [`specification`](crate::documentation::specification) first: it is the map from the standard to
//! this crate. Then [`package_coverage`](crate::documentation::package_coverage), which is the answer to
//! "is the part of SBML I need supported", and [`rule_coverage`](crate::documentation::rule_coverage) for
//! the per-rule detail behind that answer. [`design`](crate::documentation::design) is for a reader who
//! wants to know why the library is built this way, or who is about to change it.
//!
//! Every number in these pages is anchored to something the crate ships: the recorded baseline under
//! `scripts/full-corpus-baseline/`, the scripts under `scripts/`, the coverage matrix under
//! `spec-coverage/`, or the crate's own tests, and the page names the anchor next to the number. The few
//! numbers that were established once while the design was being worked out are marked as such and name
//! the gate that keeps them at their value today.
//!
//! ## Outside this crate
//!
//! "How do I write an SBML extension" is not a page here: the reference is `examples/extension-example.rs`,
//! which the [`extension`] module documents, and it is compiled and run by
//! `tests/extension-example.rs`. The book's overview of the library is
//! `biodivine-book/src/sbml/index.md`, and its maintainer-facing notes are
//! `biodivine-book/src/sbml/design-notes.md`. The attribution of the specification text these pages adapt
//! is on the crate's main page and in `README.md`.
//!
/// What SBML consists of, and where this crate implements it.
#[doc = include_str!("../docs/design/specification.md")]
pub mod specification {}

/// Why the library is built the way it is.
#[doc = include_str!("../docs/design/decisions.md")]
pub mod design {}

/// Every Level 3 package in one row, with the decision behind it.
///
/// The page is the overview the other two route to: [`specification`] says what SBML consists of,
/// [`rule_coverage`] says which rules are implemented, and this page says which packages are typed at
/// all and why the ones that are not were left out. Its numbers are checked against the rule table,
/// `validated-rules.txt` and the coverage matrix by `tests::the_page_numbers_are_the_crate_numbers`, so
/// a package commit that forgets the page fails the test run.
#[doc = include_str!("../docs/design/package-coverage.md")]
pub mod package_coverage {}

/// Which specification rules this crate implements, per level and package, with the gaps named.
///
/// The page is generated: `scripts/gen_rule_coverage_doc.py` renders it from
/// `spec-coverage/rules.csv`, and `scripts/verify.sh` fails when the file is out of date.
#[doc = include_str!("../docs/design/rule-coverage.md")]
pub mod rule_coverage {}

#[cfg(test)]
mod tests;
