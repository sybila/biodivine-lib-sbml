//! The `unmodelled-package` lint: the document uses an SBML package this crate does not type.
//!
//! SBML Level 3 is a small core plus optional packages, and any one library types only some of
//! them. A document that declares a package this crate does not model is a valid SBML document,
//! and everything the crate does with it is correct as far as it goes: the document is read, its
//! package content survives a read and a write unchanged, and every rule of the core is checked.
//! What is *not* checked is the package's own content, and a report of "no issues" would say the
//! opposite of what it means. This lint is how the crate says what it did: the document was read,
//! and one part of it was not validated because the crate has no types or tables for its package.
//!
//! The lint is the package-level counterpart of [`unmodelled-level`](crate::validation) (which
//! covers a level and version the crate does not model) and it is deliberately independent of it:
//! a document declares one level and version but any number of packages, and a document whose
//! level is modelled can still carry a package the crate does not type. A document whose root is
//! not a published SBML root at all is neither lint's business: rule 20101 reports it, and nothing
//! in such a document can be interpreted.
//!
//! ## What "declares a package" means here
//!
//! A namespace declaration anywhere in the document whose URI is a *package* namespace of the
//! standard (`http://www.sbml.org/sbml/level<level>/version<version>/<package>/version<version>`)
//! and whose package is not one this crate types. The specification asks for the declaration to be
//! made on the `<sbml>` element, and that is where it is in practice; the walk deliberately looks
//! at every element, because a package bound on a nested element still describes content the crate
//! does not check, and missing that declaration would be the one error this lint cannot afford.
//!
//! A URL of that shape is treated as a package namespace even when no specification publishes a
//! package by that name: the corpus declares invented packages (`appear`, `extra`) to test what a
//! consumer does with one, and their content is exactly as unchecked as a published package's, so
//! reporting them is the honest answer. Rule 10102 makes the same allowance, and for the same
//! reason.
//!
//! The declaration's `<prefix>:required` attribute does **not** change the report. That attribute
//! tells a *consumer* whether understanding the package is necessary to interpret the model; it
//! says nothing about whether this crate checked the package's content, and the content is
//! unvalidated either way. A document that binds the package without any `required` attribute is
//! not a package declaration the specification recognizes (rule 20104 asks for it) and is reported
//! by that rule instead; this lint still names the package, because the crate still did not check
//! it.
//!
//! Whether a package is *typed* is decided by one fact: whether the crate writes names in the
//! package's namespace, i.e. whether [`written_url_of`] has an entry for the package's prefix.
//! Typing a package therefore removes it from this lint by registering it, with no second list to
//! keep in step.
//!
//! ## One issue per document, listing every untyped package
//!
//! A document may declare several untyped packages, and each of them could be its own issue. The
//! lint reports one issue per document instead, listing every package it found, for two reasons.
//! The report of a document is the answer to "was this document checked", and one line per
//! document answers it without a reader having to aggregate. And the recorded whole-corpus snapshot
//! (`scripts/full-corpus-baseline/test_suite_issues.txt.sorted`, one `document|rule|severity` line
//! per report) then shows the effect of typing a package as a per-document change instead of a
//! per-document-per-package one, which is what makes the delta of a package unit reviewable.
//!
//! Like the other library lints of this crate, it is a
//! [`LibraryLint`](crate::validation::RuleKind::LibraryLint) of
//! [`Info`](crate::SbmlIssueSeverity::Info) severity: no rule of the SBML standard requires the
//! check, and the document is not invalid because of it. See [`crate::validation`] for the two
//! kinds of issue.

use std::collections::BTreeMap;

use crate::cancellation::CancellationCheck;
use crate::constants::namespaces::{
    is_core_namespace, is_well_formed_sbml_namespace, modelled_package_prefixes, written_url_of,
};
use crate::constants::version::root_is_published_sbml_root;
use crate::validation::SbmlIssue;
use crate::xml::XmlElement;
use crate::SbmlResult;

/// The prefix of every namespace of the standard, core or package.
const SBML_NAMESPACE_PREFIX: &str = "http://www.sbml.org/sbml/";

/// The rule id of this lint, as registered in [`crate::RuleSet::CORE`].
const UNMODELLED_PACKAGE: &str = "unmodelled-package";

/// Reports the `unmodelled-package` lint for a document that uses a package this crate does not
/// type.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
/// current thread has fired, including one that fires while the document is being walked.
pub(crate) fn validate_unmodelled_packages(
    root: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    if !root_is_published_sbml_root(root) {
        return Ok(());
    }

    let mut packages: BTreeMap<String, String> = BTreeMap::new();
    collect_unmodelled_packages(root, &mut packages, check)?;
    if packages.is_empty() {
        return Ok(());
    }

    let found = packages
        .values()
        .map(|package| format!("'{package}'"))
        .collect::<Vec<_>>()
        .join(", ");
    let namespaces = packages
        .keys()
        .map(|url| format!("[{url}]"))
        .collect::<Vec<_>>()
        .join(", ");
    // The message has to read well for one package and for several, because a document that binds
    // two of them is as common as one that binds a single one.
    let (noun, namespace, content) = if packages.len() == 1 {
        ("package", "namespace", "that package")
    } else {
        ("packages", "namespaces", "those packages")
    };
    let modelled = modelled_package_prefixes()
        .into_iter()
        .map(|package| format!("'{package}'"))
        .collect::<Vec<_>>()
        .join(", ");
    let message = format!(
        "The document uses the SBML {noun} {found} ({namespace} {namespaces}), which this library \
         does not model, so the content of {content} is not validated. The packages this library \
         models are {modelled}."
    );
    issues.push(SbmlIssue::new(UNMODELLED_PACKAGE, root, message));
    Ok(())
}

/// Collects the untyped package namespaces that `element` and its descendants declare, as a map
/// from the namespace URI to the package's conventional name.
///
/// One step of the walk per element, so that the lint pass over a large document is cancellable
/// like every other phase of [`crate::Sbml::validate`].
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
/// current thread has fired.
fn collect_unmodelled_packages(
    element: &XmlElement,
    packages: &mut BTreeMap<String, String>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;

    let raw = element.element();
    for declaration in raw.namespace_declarations().into_values().flatten() {
        let url = declaration.uri();
        if let Some(package) = unmodelled_package_of(url) {
            packages
                .entry(url.to_string())
                .or_insert_with(|| package.to_string());
        }
    }
    for child in element.child_elements() {
        collect_unmodelled_packages(&child, packages, check)?;
    }

    Ok(())
}

/// The package a namespace URL names, if it is a package namespace of the standard that this crate
/// does not type.
///
/// Three cases are excluded, and each of them is a shape the naive question ("does the URL look
/// like a package namespace?") answers wrongly:
///
///  * a URL that is not a namespace of the standard at all;
///  * a namespace of the core of some level and version, including one the crate does not model:
///    `.../level3/version3/core` is well formed and is not a published root, so it must not be
///    reported as a package called `core`;
///  * a package the crate types, i.e. one whose prefix it can write with
///    ([`written_url_of`]). The lookup is by *prefix*, not by URL, because a package publishes one
///    URL per version and every one of them is the same package: a document that binds FBC
///    Version 1 uses the FBC package, which this crate types.
fn unmodelled_package_of(url: &str) -> Option<&str> {
    if is_core_namespace(url) || !is_well_formed_sbml_namespace(url) {
        return None;
    }
    let rest = url.strip_prefix(SBML_NAMESPACE_PREFIX)?;
    let mut segments = rest.split('/');
    let (_level, _version, package, package_version) = (
        segments.next()?,
        segments.next()?,
        segments.next()?,
        segments.next()?,
    );
    // A core namespace ends at its `core` segment; a package namespace has exactly one more, the
    // version of the package.
    if package == "core"
        || segments.next().is_some()
        || !package_version.starts_with("version")
        || package_version.len() == "version".len()
    {
        return None;
    }
    if written_url_of(package).is_some() {
        return None;
    }
    Some(package)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation::{RuleKind, RuleSet};
    use crate::{Sbml, SbmlIssue, SbmlIssueSeverity};

    /// The `unmodelled-package` issues of a document, in the order the document reports them.
    ///
    /// The tests are about this lint, so they filter by rule id: a synthetic document may violate
    /// specification rules as well (its elements are minimal on purpose), and that must not decide
    /// whether the lint is reported.
    fn lint_issues(document: &str) -> Vec<SbmlIssue> {
        Sbml::read_str(document)
            .expect("The test document is well formed.")
            .validate()
            .expect("The tests register no cancellation trigger.")
            .into_iter()
            .filter(|issue| issue.rule() == UNMODELLED_PACKAGE)
            .collect()
    }

    const CORE: &str = "http://www.sbml.org/sbml/level3/version2/core";
    const FBC_V1: &str = "http://www.sbml.org/sbml/level3/version1/fbc/version1";
    const FBC_V2: &str = "http://www.sbml.org/sbml/level3/version1/fbc/version2";
    const RENDER: &str = "http://www.sbml.org/sbml/level3/version1/render/version1";
    const SPATIAL: &str = "http://www.sbml.org/sbml/level3/version1/spatial/version1";
    const COMP: &str = "http://www.sbml.org/sbml/level3/version1/comp/version1";

    /// A Level 3 Version 2 document whose root declares `declarations` and which contains `content`.
    fn sbml_document(declarations: &str, content: &str) -> String {
        format!(
            r#"<sbml xmlns="{CORE}" {declarations} level="3" version="2">
                 <model id="m">{content}</model>
               </sbml>"#
        )
    }

    #[test]
    fn a_document_that_uses_only_an_untyped_package_reports_one_issue() {
        let document = sbml_document(
            &format!(r#"xmlns:spatial="{SPATIAL}" spatial:required="false""#),
            "",
        );

        let issues = lint_issues(&document);
        assert_eq!(issues.len(), 1);
        let issue = issues.first().unwrap();
        assert_eq!(issue.rule(), UNMODELLED_PACKAGE);
        assert_eq!(issue.severity(), SbmlIssueSeverity::Info);
        assert_eq!(issue.kind(), RuleKind::LibraryLint);
        assert!(issue.message().contains("'spatial'"), "{}", issue.message());
        assert!(issue.message().contains(SPATIAL), "{}", issue.message());
        // The issue is attached to the document root, which is what makes it one report per
        // document rather than one per declaration site.
        assert_eq!(issue.element().local_name().as_str(), "sbml");
    }

    #[test]
    fn a_document_that_uses_only_typed_packages_is_silent() {
        // Both published versions of FBC resolve to the same package, and the crate types it: the
        // lookup is by package, not by the version URL a document happens to bind.
        for url in [FBC_V1, FBC_V2] {
            let document = sbml_document(&format!(r#"xmlns:fbc="{url}" fbc:required="false""#), "");
            assert!(
                lint_issues(&document).is_empty(),
                "Namespace {url} is the FBC package, which this crate types."
            );
        }
        // Layout and Qual are typed too, and a document that declares several typed packages is
        // as silent as one that declares a single one.
        let document = sbml_document(
            r#"xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2" fbc:required="false"
               xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1" layout:required="false"
               xmlns:qual="http://www.sbml.org/sbml/level3/version1/qual/version1" qual:required="false""#,
            "",
        );
        assert!(lint_issues(&document).is_empty());
    }

    #[test]
    fn a_typed_and_an_untyped_package_together_report_only_the_untyped_one() {
        // The state the lint has to keep distinguishable from both of its neighbours: the document
        // *is* partly checked (FBC is typed) and partly not (render is not), and the report names
        // only the part that was not checked. The same document with `comp` in place of `render`
        // reports nothing, because comp is typed as well; that case is the next assertion.
        let document = sbml_document(
            &format!(
                r#"xmlns:fbc="{FBC_V2}" fbc:required="false" xmlns:render="{RENDER}" render:required="false""#
            ),
            "",
        );

        let issues = lint_issues(&document);
        assert_eq!(issues.len(), 1);
        // The message names the packages it found and then, in its second half, the packages this
        // library models. Only the first half is the report of *this document*, so the assertions
        // about what the document does not claim are made on it.
        let message = issues.first().unwrap().message();
        let found = message
            .split("The packages this library models")
            .next()
            .expect("The message states what was found before it states what is modelled.");
        assert!(found.contains("'render'"), "{message}");
        assert!(!found.contains("'fbc'"), "{message}");
        assert!(!found.contains(FBC_V2), "{message}");

        // comp is typed, so it is silent: two typed packages and one untyped one report the untyped
        // one, and nothing else.
        let document = sbml_document(
            &format!(
                r#"xmlns:fbc="{FBC_V2}" fbc:required="false" xmlns:comp="{COMP}" comp:required="true"
                   xmlns:render="{RENDER}" render:required="false""#
            ),
            "",
        );
        let issues = lint_issues(&document);
        assert_eq!(issues.len(), 1);
        let message = issues.first().unwrap().message();
        let found = message
            .split("The packages this library models")
            .next()
            .expect("The message states what was found before it states what is modelled.");
        assert!(found.contains("'render'"), "{message}");
        assert!(!found.contains("'comp'"), "{message}");
        assert!(!found.contains(COMP), "{message}");
    }

    #[test]
    fn every_untyped_package_of_a_document_is_named_in_one_issue() {
        let document = sbml_document(
            &format!(
                r#"xmlns:render="{RENDER}" render:required="false"
                   xmlns:spatial="{SPATIAL}" spatial:required="false""#
            ),
            "",
        );

        let issues = lint_issues(&document);
        assert_eq!(issues.len(), 1, "One issue per document, not per package.");
        let message = issues.first().unwrap().message();
        assert!(message.contains("'render'"), "{message}");
        assert!(message.contains("'spatial'"), "{message}");
        assert!(message.contains(RENDER), "{message}");
        assert!(message.contains(SPATIAL), "{message}");
    }

    #[test]
    fn a_package_that_is_declared_optional_is_still_reported() {
        // `required="false"` says that a consumer may ignore the package, not that this crate
        // checked it. The content is unvalidated either way, which is what the lint reports.
        let document = sbml_document(
            &format!(r#"xmlns:render="{RENDER}" render:required="false""#),
            "",
        );
        assert_eq!(lint_issues(&document).len(), 1);

        // The declared-required variant is the same report: the attribute does not decide it.
        let document = sbml_document(
            &format!(r#"xmlns:render="{RENDER}" render:required="true""#),
            "",
        );
        assert_eq!(lint_issues(&document).len(), 1);
    }

    #[test]
    fn a_package_declared_without_the_required_attribute_is_reported() {
        // A declaration without `<prefix>:required` is incomplete (rule 20104 asks for it), but the
        // content is still untyped, so this lint still names the package. The two reports are
        // independent: the document gets both rule 20104 and this lint.
        let document = sbml_document(&format!(r#"xmlns:render="{RENDER}""#), "");

        assert_eq!(lint_issues(&document).len(), 1);
    }

    #[test]
    fn a_package_bound_on_a_nested_element_is_reported() {
        // The specification asks for the declaration on `<sbml>`, and this is where it is in
        // practice; a declaration further down still describes content the crate does not check.
        let document = sbml_document(
            "",
            &format!(
                r#"<listOfParameters xmlns:render="{RENDER}"><parameter id="p" constant="true"/></listOfParameters>"#
            ),
        );

        let issues = lint_issues(&document);
        assert_eq!(issues.len(), 1);
        assert!(
            issues.first().unwrap().message().contains("'render'"),
            "{}",
            issues.first().unwrap().message()
        );
    }

    #[test]
    fn one_package_bound_under_two_prefixes_is_named_once() {
        // Two prefixes may bind the same URI; the package was not checked once, not twice.
        // Both prefixes name the same URI, and the document carries one `required` attribute for
        // it: two would be the same expanded name, which XML forbids.
        let document = sbml_document(
            &format!(r#"xmlns:render="{RENDER}" xmlns:render2="{RENDER}" render:required="false""#),
            "",
        );

        let issues = lint_issues(&document);
        assert_eq!(issues.len(), 1);
        let message = issues.first().unwrap().message();
        assert_eq!(
            message.matches(RENDER).count(),
            1,
            "The URI is named once: {message}"
        );
    }

    #[test]
    fn a_core_namespace_is_never_reported_as_a_package() {
        // `.../level3/version3/core` is a well-formed core namespace of a version this crate does
        // not model. Its content is not checked, but the reason is the level, not a package, and
        // reporting a package called `core` would be a false positive of the wrong kind.
        let document = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version3/core" level="3" version="3">
                 <model id="m"/>
               </sbml>"#;
        assert!(lint_issues(document).is_empty());

        // A published root namespace of a level this crate does not model is the same case: the
        // model does not resolve for it, and `unmodelled-level` is the lint that says so.
        let document = r#"<sbml xmlns="http://www.sbml.org/sbml/level1" level="1" version="2"/>"#;
        assert!(lint_issues(document).is_empty());
    }

    #[test]
    fn a_root_that_is_not_an_sbml_root_is_not_reported() {
        // Rule 20101 reports a document whose root no specification defines, and nothing in such a
        // document can be interpreted: this lint stays silent so that the two conditions remain
        // distinguishable in a report.
        let document = format!(
            r#"<sbml xmlns="http://example.org/not-sbml" xmlns:render="{RENDER}"
                    level="3" version="2"/>"#
        );
        assert!(lint_issues(&document).is_empty());
    }

    #[test]
    fn a_namespace_that_is_not_a_namespace_of_the_standard_is_not_reported() {
        // The routine declarations of a document that uses annotations or MathML, and a URL under
        // the SBML tree that no specification defines: none of them is a package of the standard,
        // so none of them is this lint's business (rule 10102 covers the misspelled one).
        for url in [
            "http://www.w3.org/2001/XMLSchema-instance",
            "http://www.w3.org/1998/Math/MathML",
            "http://www.sbml.org/sbml/version1",
            "http://www.sbml.org/sbml/level3/version1",
        ] {
            let document = sbml_document(&format!(r#"xmlns:other="{url}""#), "");
            assert!(
                lint_issues(&document).is_empty(),
                "The namespace {url} must never be reported."
            );
        }
    }

    #[test]
    fn the_package_predicate_names_packages_and_rejects_core_namespaces() {
        assert_eq!(unmodelled_package_of(RENDER), Some("render"));
        // dyn became a typed package, so a document that binds it is silent too.
        assert_eq!(
            unmodelled_package_of("http://www.sbml.org/sbml/level3/version1/dyn/version1"),
            None
        );
        // comp and multi are packages this crate types, so they are not unmodelled any more.
        assert_eq!(unmodelled_package_of(COMP), None);
        // multi became a typed package in the same batch as this test's example changed: it is
        // reported by no lint, and a document that binds its namespace is silent.
        assert_eq!(
            unmodelled_package_of("http://www.sbml.org/sbml/level3/version1/multi/version1"),
            None
        );
        assert_eq!(unmodelled_package_of(FBC_V1), None);
        assert_eq!(unmodelled_package_of(CORE), None);
        assert_eq!(
            unmodelled_package_of("http://www.sbml.org/sbml/level3/version3/core"),
            None
        );
        assert_eq!(
            unmodelled_package_of("http://www.sbml.org/sbml/level2"),
            None
        );
        assert_eq!(
            unmodelled_package_of("http://example.org/render/version1"),
            None
        );
        // A truncated package namespace (no version of its own) is not one of the standard.
        assert_eq!(
            unmodelled_package_of("http://www.sbml.org/sbml/level3/version1/render"),
            None
        );
    }

    /// The walk of the lint consults the cancellation triggers, so a package pass over a large
    /// document is cancellable like every other phase of [`crate::Sbml::validate`].
    ///
    /// The test calls the lint directly with an already-fired trigger, which is the one way to
    /// observe *this* phase's own tick: inside a validation run the countdown is shared by all
    /// phases, so an abort there names no phase.
    #[test]
    fn the_lint_walk_is_cancellable() {
        use crate::cancellation::CancellationCheck;
        use crate::xml::XmlWrapper;

        let document = sbml_document(
            &format!(r#"xmlns:render="{RENDER}" render:required="false""#),
            "",
        );
        let document = Sbml::read_str(&document).expect("The test document is well formed.");
        let root = document.xml_element().clone();

        let trigger = cancel_this::CancelAtomic::new();
        trigger.cancel();
        let result = cancel_this::on_atomic(trigger, || {
            let mut issues = Vec::new();
            let mut check = CancellationCheck::new();
            validate_unmodelled_packages(&root, &mut issues, &mut check)
        });
        assert!(matches!(result, Err(crate::SbmlError::Cancelled(_))));
    }

    /// The lint is a library lint of `Info` severity, so it cannot take part in the comparison
    /// against the SBML test suite: the suite's expectation files list specification rule ids, and
    /// a lint that classified as one would turn a document the suite expects to pass into a
    /// fictitious mismatch.
    #[test]
    fn the_lint_is_a_library_lint_of_info_severity() {
        let descriptor = RuleSet::CORE
            .get(UNMODELLED_PACKAGE)
            .expect("the lint is registered in the rule table");
        assert_eq!(descriptor.kind, RuleKind::LibraryLint);
        assert_eq!(descriptor.severity, SbmlIssueSeverity::Info);
        assert!(
            !RuleSet::CORE.is_spec_rule(UNMODELLED_PACKAGE),
            "a lint is not a rule of the SBML standard"
        );
    }
}
