//! The published namespaces of the SBML packages, one row per package **version**.
//!
//! A package is identified by the namespace URL of the version a document uses, and one package has
//! one accepted URL per published version, so the unit of this table is the version rather than the
//! package. Each row answers the three questions the rest of the crate asks about a URL:
//!
//!  * which package it belongs to ([`prefix_of_namespace_url`]), which is what a read path needs to
//!    resolve the names a document writes;
//!  * whether the *content model* of this crate describes it ([`is_modelled_namespace`]), which is
//!    the question every content-model check asks before it applies a table to a document. It is a
//!    per-version answer on purpose: the tables are the tables of one version of each package, and a
//!    document that binds another published version keeps its content out of the checks (its own
//!    version's rules are not the ones the tables hold);
//!  * which URL this crate *writes*, i.e. the version whose tables it holds
//!    ([`modelled_url_of`]).
//!
//! A fourth question is about the rules rather than about the content model: which rules a version
//! leaves out ([`is_withdrawn`]). An appendix can state that a rule "does not apply" to its version,
//! and a rule the appendix leaves out must not be reported on a document of that version even
//! though the crate's tables hold it. That is the table below the version table, and it is what the
//! package checks consult instead of comparing a document's namespace URL with the one this crate
//! writes with.
//!
//! ## Why one table
//!
//! The same questions used to be answered by three hand-maintained lists: a `url == A || url == B`
//! test in the type check, a list of package namespaces in the unique-children check, and the arms
//! of the URL-set lookups. Adding a package meant editing all of them, and a missed entry dropped
//! checks silently - the failure this table exists to prevent.
//!
//! The public per-package URL sets ([`FBC_NAMESPACE_URLS`](crate::FBC_NAMESPACE_URLS) and the
//! nine beside it) stay, because they are part of the crate's API and the Python bindings re-export
//! them; they are the same URLs as the rows below, and the tests of this module fail when either
//! side gains or loses an entry without the other. The *logic* reads only this table.
//!
//! ## Where a row comes from
//!
//! Every URL was read from the released specification document of its version in the
//! [SBML specification repository](http://sbml.org/Documents/Specifications); the numeric detail
//! (occurrence counts and corpus counts) is in the documentation of the URL sets in
//! `crate::constants::namespaces`, which this table agrees with.

use crate::constants::version::LevelVersion;

/// The published namespace of one version of one SBML package.
pub(crate) struct PackageVersion {
    /// The prefix the crate writes this package's names with.
    ///
    /// One prefix per package, whatever version a document binds: the prefix a *document* uses is a
    /// property of the document (see [`prefix_of_namespace_url`]), and the crate never writes with
    /// the prefix of a version it does not model.
    pub(crate) prefix: &'static str,
    /// The namespace URL of this version.
    pub(crate) url: &'static str,
    /// The SBML core level and version the URL belongs to, as it is spelled in the URL.
    ///
    /// Usually Level 3 Version 1, because that is the level the package was defined against. The
    /// exception is comp Version 2, whose URL is a Level 3 Version 2 one; a test checks every row
    /// against the level and version its URL names, so a typo in either is caught.
    ///
    /// No production path filters on it today, and it is here because a maintainer who adds a
    /// version has to record which generation its URL belongs to: the four versions of a package
    /// are not interchangeable, and the generation is the fact that tells a later reader which
    /// tables a new row would need.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) generation: LevelVersion,
    /// Whether the tables of this crate describe *this* version of the package.
    ///
    /// True for exactly one row of each package: the version the crate's namespace constant and
    /// element tables name, and the one a new element or attribute is written with.
    pub(crate) modelled: bool,
}

/// Every published namespace of every package this crate knows, one row per version.
pub(crate) const PACKAGE_VERSIONS: &[PackageVersion] = &[
    // Flux Balance Constraints, whose three versions have three URLs and one set of tables
    // (Version 2).
    PackageVersion {
        prefix: "fbc",
        url: "http://www.sbml.org/sbml/level3/version1/fbc/version1",
        generation: LevelVersion::L3V1,
        modelled: false,
    },
    PackageVersion {
        prefix: "fbc",
        url: "http://www.sbml.org/sbml/level3/version1/fbc/version2",
        generation: LevelVersion::L3V1,
        modelled: true,
    },
    PackageVersion {
        prefix: "fbc",
        url: "http://www.sbml.org/sbml/level3/version1/fbc/version3",
        generation: LevelVersion::L3V1,
        modelled: false,
    },
    // Layout and Qualitative Models: one published version each.
    PackageVersion {
        prefix: "layout",
        url: "http://www.sbml.org/sbml/level3/version1/layout/version1",
        generation: LevelVersion::L3V1,
        modelled: true,
    },
    PackageVersion {
        prefix: "qual",
        url: "http://www.sbml.org/sbml/level3/version1/qual/version1",
        generation: LevelVersion::L3V1,
        modelled: true,
    },
    // Groups and Required Elements: one namespace each, both spelled against Level 3 Version 1.
    // Required Elements has no *released* specification document in this checkout - the only one is
    // the draft `sbml-req-draft-2013-05-30.pdf`, "Version 1 Release 0.5 (Draft)" - but its namespace
    // and its rules are what that draft and `RelaxNG/sbml-req/sbml-req.rng` state.
    PackageVersion {
        prefix: "groups",
        url: "http://www.sbml.org/sbml/level3/version1/groups/version1",
        generation: LevelVersion::L3V1,
        modelled: true,
    },
    PackageVersion {
        prefix: "req",
        url: "http://www.sbml.org/sbml/level3/version1/req/version1",
        generation: LevelVersion::L3V1,
        modelled: true,
    },
    // Hierarchical Model Composition: Version 1 is the one the tables describe. Version 2 is
    // published against Level 3 Version 2, and the naming convention misleads once here: the URL
    // ends in `comp/version2`, not `comp/version1`.
    PackageVersion {
        prefix: "comp",
        url: "http://www.sbml.org/sbml/level3/version1/comp/version1",
        generation: LevelVersion::L3V1,
        modelled: true,
    },
    PackageVersion {
        prefix: "comp",
        url: "http://www.sbml.org/sbml/level3/version2/comp/version2",
        generation: LevelVersion::L3V2,
        modelled: false,
    },
    // Distributions: one namespace. The released specification is Version 1 Release 1 (2 April 2020),
    // and the RelaxNG schema beside it is the older Version 0.14 draft of the same package; the two
    // describe different element sets and the crate types both, so the row is one and both shapes
    // answer to it. A later release that changes the namespace takes a row of its own.
    PackageVersion {
        prefix: "distrib",
        url: "http://www.sbml.org/sbml/level3/version1/distrib/version1",
        generation: LevelVersion::L3V1,
        modelled: true,
    },
    // Dynamic Structures: one namespace, the one the specification's RelaxNG schema declares
    // (`RelaxNG/sbml-dyn/sbml-dyn.rng:14`). The schema is a draft ("Dyn Specification Version 1
    // Release 0.1 XX Oct 2014"), the checkout holds the same 50 rules at Level 3 Version 2 with no
    // Version 2 schema and no Version 2 namespace, and the crate's tables are that one appendix, so
    // one row describes both levels.
    PackageVersion {
        prefix: "dyn",
        url: "http://www.sbml.org/sbml/level3/version1/dyn/version1",
        generation: LevelVersion::L3V1,
        modelled: true,
    },
    // Arrays: one namespace, the one the specification's RelaxNG schema declares
    // (`RelaxNG/sbml-arrays/sbml-arrays.rng:15`) and the URL rule `arrays-10101` states. The package is
    // a draft ("Arrays Specification Version 0.3 alpha XX September 2015") and no document of the
    // compiled corpus binds it; the crate's tables are the draft's one appendix, whose 44 rule ids are
    // positions in a counter (`scripts/spec_coverage.py`).
    PackageVersion {
        prefix: "arrays",
        url: "http://www.sbml.org/sbml/level3/version1/arrays/version1",
        generation: LevelVersion::L3V1,
        modelled: true,
    },
    // Multistate, Multicomponent and Multicompartment Species: one namespace, shared by the sixteen
    // released revisions of the specification (1.0.1 to 1.1.2), so one row.
    PackageVersion {
        prefix: "multi",
        url: "http://www.sbml.org/sbml/level3/version1/multi/version1",
        generation: LevelVersion::L3V1,
        modelled: true,
    },
];

/// One rule that the appendix of one published version of a package leaves out.
///
/// A later release of a package can drop a rule its predecessor stated, and its validation appendix
/// says so in as many words: comp Version 2 heads each such rule with "(Rule removed because it does
/// not apply to this version of the specification.)" and Flux Balance Constraints Version 3 with
/// "(This validation rule does not apply in Flux Balance Constraints Version 3.)". Both mean the
/// same thing for a document of that version: the rule is not one the document has to satisfy, so
/// reporting it would name a rule the document's own specification does not state.
pub(crate) struct WithdrawnRule {
    /// The rule id the version leaves out.
    pub(crate) rule: &'static str,
    /// The published namespace URL of the version whose appendix leaves it out.
    pub(crate) version: &'static str,
    /// The appendix's own sentence for the rule.
    ///
    /// Carried so the table can be audited without the specification checkout, and read by the test
    /// that pins which version states which of the two sentences. Nothing at run time needs the
    /// wording, exactly as nothing needs [`PackageVersion::generation`]: both are the facts a
    /// maintainer has to re-derive from the specification when a version is added.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) sentence: &'static str,
}

/// The comp Version 2 withdrawal sentence, which heads each of the six rules it removes.
const REMOVED_BY_COMP_V2: &str =
    "(Rule removed because it does not apply to this version of the specification.)";

/// The Flux Balance Constraints Version 3 retirement sentence, which heads each of the four rules
/// it retires.
const RETIRED_BY_FBC_V3: &str =
    "(This validation rule does not apply in Flux Balance Constraints Version 3.)";

/// Every (version, rule) pair whose version's appendix leaves the rule out.
///
/// The table is the crate's whole statement of *rule applicability across published versions*: a
/// package's value rules and its contained-item rules apply to every published version of the
/// package, except the rules the document's own version leaves out. A package with one published
/// version is vacuous here by construction - it has nothing to withdraw from - which is every
/// package of this crate but comp and Flux Balance Constraints.
///
/// Only ids whose appendix really says so are rows. The withdrawal of a rule the crate does not
/// check is still recorded, because the table states what a version's appendix says and not what
/// this crate happens to implement: rewriting a rule into a check without it would report a rule
/// that version does not have.
pub(crate) const WITHDRAWN_RULES: &[WithdrawnRule] = &[
    // Hierarchical Model Composition Version 2, whose appendix is
    // `sbml-level-3/version-2/comp/spec/apdx-validation.tex` in the specification repository (the
    // `version-1/comp` tree beside it is the Version 1 release, whose appendix states all six).
    WithdrawnRule {
        rule: "comp-10304",
        version: "http://www.sbml.org/sbml/level3/version2/comp/version2",
        sentence: REMOVED_BY_COMP_V2,
    },
    WithdrawnRule {
        rule: "comp-10311",
        version: "http://www.sbml.org/sbml/level3/version2/comp/version2",
        sentence: REMOVED_BY_COMP_V2,
    },
    WithdrawnRule {
        rule: "comp-20104",
        version: "http://www.sbml.org/sbml/level3/version2/comp/version2",
        sentence: REMOVED_BY_COMP_V2,
    },
    WithdrawnRule {
        rule: "comp-20206",
        version: "http://www.sbml.org/sbml/level3/version2/comp/version2",
        sentence: REMOVED_BY_COMP_V2,
    },
    WithdrawnRule {
        rule: "comp-20502",
        version: "http://www.sbml.org/sbml/level3/version2/comp/version2",
        sentence: REMOVED_BY_COMP_V2,
    },
    WithdrawnRule {
        rule: "comp-20604",
        version: "http://www.sbml.org/sbml/level3/version2/comp/version2",
        sentence: REMOVED_BY_COMP_V2,
    },
    // Flux Balance Constraints Version 3, whose appendix is
    // `sbml-level-3/version-1/fbc/spec/apdx-validation.tex` (the package's Version 3 sources keep
    // the `version-1` level-and-version path). Version 1 and Version 2 leave all four in place.
    WithdrawnRule {
        rule: "fbc-20202",
        version: "http://www.sbml.org/sbml/level3/version1/fbc/version3",
        sentence: RETIRED_BY_FBC_V3,
    },
    WithdrawnRule {
        rule: "fbc-20203",
        version: "http://www.sbml.org/sbml/level3/version1/fbc/version3",
        sentence: RETIRED_BY_FBC_V3,
    },
    WithdrawnRule {
        rule: "fbc-20205",
        version: "http://www.sbml.org/sbml/level3/version1/fbc/version3",
        sentence: RETIRED_BY_FBC_V3,
    },
    WithdrawnRule {
        rule: "fbc-20302",
        version: "http://www.sbml.org/sbml/level3/version1/fbc/version3",
        sentence: RETIRED_BY_FBC_V3,
    },
];

/// Whether the version of the package that `url` names leaves `rule` out of its appendix.
///
/// The question is asked about the version a document *binds*
/// (`document_package_namespace_for`), not about the version whose tables this crate holds: a
/// document is bound by its own version's appendix, and that is the whole point of the table. `url`
/// that names no published version of any package - a core namespace, a foreign one, or a URL no
/// specification defines - leaves every rule in place, so a caller that cannot resolve a version
/// keeps the behaviour of a single-version package.
pub(crate) fn is_withdrawn(url: &str, rule: &str) -> bool {
    WITHDRAWN_RULES
        .iter()
        .any(|it| it.version == url && it.rule == rule)
}

/// Whether the document that owns `element` binds a version of `package` whose appendix leaves
/// `rule` out.
///
/// The version is the one the document *binds*
/// ([`document_package_namespace_for`](crate::constants::namespaces::document_package_namespace_for)),
/// resolved the way every read resolves it, so a package declared under a non-conventional prefix
/// answers with the version it was declared in. A document that declares no version of the package
/// at all resolves to `package`'s own URL and therefore withdraws nothing, which is what a rule of a
/// package the document never mentions did before the withdrawal table existed.
pub(crate) fn is_withdrawn_for_element(
    element: &crate::xml::XmlElement,
    package: crate::constants::namespaces::Namespace,
    rule: &str,
) -> bool {
    let bound =
        crate::constants::namespaces::document_package_namespace_for(element.element(), package).1;
    is_withdrawn(bound, rule)
}

/// Whether `url` is the namespace of a package version whose content model the tables describe.
///
/// This is the test the content-model checks make before they apply a table to a document: the
/// tables are the tables of one version of each package, so applying them to another published
/// version would report that version's legal content as unknown (FBC Version 1's
/// `listOfFluxBounds` is the measured example).
pub(crate) fn is_modelled_namespace(url: &str) -> bool {
    PACKAGE_VERSIONS
        .iter()
        .any(|it| it.modelled && it.url == url)
}

/// Whether `url` is a published namespace of a package whose tables this crate holds.
///
/// [`is_modelled_namespace`] asks the narrower question "is `url` the namespace of the version the
/// tables describe"; this one accepts every published version of a package the crate has tables
/// for. It is the test a rule that is the *same sentence* in every published version of its package
/// asks, and the callers state which rules those are: the uniqueness half of the content model
/// ([`crate::core::validation::type_check`]) only counts children by local name, and a container a
/// package permits once is the same container in every version of it.
pub(crate) fn is_namespace_of_a_modelled_package(url: &str) -> bool {
    prefix_of_namespace_url(url).is_some_and(|prefix| modelled_url_of(prefix).is_some())
}

/// The package whose published namespaces contain `url`, as its conventional prefix.
///
/// The read-side counterpart of `namespace_of_prefix`: a document may bind any published version of
/// a package, and every one of them resolves to the package.
pub(crate) fn prefix_of_namespace_url(url: &str) -> Option<&'static str> {
    PACKAGE_VERSIONS
        .iter()
        .find(|it| it.url == url)
        .map(|it| it.prefix)
}

/// Whether `url` is a published namespace of the package `prefix`.
pub(crate) fn is_namespace_of_package(url: &str, prefix: &str) -> bool {
    PACKAGE_VERSIONS
        .iter()
        .any(|it| it.prefix == prefix && it.url == url)
}

/// The URL of the version of `prefix` whose tables this crate describes.
///
/// This is what a write needs: a new element or attribute of a package is written in the namespace
/// of the version the tables hold, whatever version the document binds.
pub(crate) fn modelled_url_of(prefix: &str) -> Option<&'static str> {
    PACKAGE_VERSIONS
        .iter()
        .find(|it| it.prefix == prefix && it.modelled)
        .map(|it| it.url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::namespaces::{
        level_version_of_namespace, ARRAYS_NAMESPACE_URLS, COMP_NAMESPACE_URLS,
        DISTRIB_NAMESPACE_URLS, DYN_NAMESPACE_URLS, FBC_NAMESPACE_URLS, GROUPS_NAMESPACE_URLS,
        KNOWN_NAMESPACES, LAYOUT_NAMESPACE_URLS, MULTI_NAMESPACE_URLS, QUAL_NAMESPACE_URLS,
        REQ_NAMESPACE_URLS,
    };
    use std::collections::BTreeSet;

    /// The public URL set of each package, by the prefix the table uses.
    fn public_url_sets() -> Vec<(&'static str, &'static [&'static str])> {
        vec![
            ("fbc", FBC_NAMESPACE_URLS),
            ("layout", LAYOUT_NAMESPACE_URLS),
            ("qual", QUAL_NAMESPACE_URLS),
            ("comp", COMP_NAMESPACE_URLS),
            ("groups", GROUPS_NAMESPACE_URLS),
            ("req", REQ_NAMESPACE_URLS),
            ("multi", MULTI_NAMESPACE_URLS),
            ("distrib", DISTRIB_NAMESPACE_URLS),
            ("dyn", DYN_NAMESPACE_URLS),
            ("arrays", ARRAYS_NAMESPACE_URLS),
        ]
    }

    /// The table and the public URL sets of the packages agree in both directions.
    #[test]
    fn the_table_and_the_public_url_sets_agree() {
        for (prefix, urls) in public_url_sets() {
            let rows = PACKAGE_VERSIONS
                .iter()
                .filter(|it| it.prefix == prefix)
                .map(|it| it.url)
                .collect::<Vec<_>>();
            assert_eq!(
                rows,
                urls.to_vec(),
                "the rows of `{prefix}` and its public URL set differ"
            );
        }
        // The other direction: no row belongs to a package without a public URL set.
        let prefixes = public_url_sets()
            .into_iter()
            .map(|(prefix, _)| prefix)
            .collect::<BTreeSet<_>>();
        for row in PACKAGE_VERSIONS {
            assert!(
                prefixes.contains(row.prefix),
                "the row for `{}` has no public URL set",
                row.url
            );
        }
    }

    /// Every modelled package is a namespace the crate writes with, and every namespace it writes
    /// with is a package the table models.
    #[test]
    fn the_table_and_the_known_namespaces_agree() {
        let mut modelled = PACKAGE_VERSIONS
            .iter()
            .filter(|it| it.modelled)
            .map(|it| (it.prefix, it.url))
            .collect::<Vec<_>>();
        let mut written = KNOWN_NAMESPACES
            .iter()
            .filter(|(prefix, _)| !prefix.is_empty())
            .copied()
            .collect::<Vec<_>>();
        // The two lists are compared as sets: their order is the table's and `KNOWN_NAMESPACES`'
        // own, and neither order is the other's subject.
        modelled.sort_unstable();
        written.sort_unstable();
        assert_eq!(
            modelled, written,
            "the modelled rows and `KNOWN_NAMESPACES` differ"
        );
        // And the core namespace, which is not a package: it has no row, and the crate writes with
        // `URL_SBML_CORE`.
        assert!(
            PACKAGE_VERSIONS.iter().all(|it| !it.prefix.is_empty()),
            "a row without a prefix would collide with the core namespace"
        );
    }

    /// Every row's declared generation is the level and version its URL names.
    ///
    /// A URL that does not name a version - Level 1's set-shaped namespace - cannot declare a
    /// generation either, so the test fails on such a URL rather than guessing one for it. No
    /// package URL is Level 1 shaped today; one that appears would have to state its generation
    /// some other way, which is a decision this test forces.
    #[test]
    fn every_row_declares_the_generation_its_url_names() {
        for row in PACKAGE_VERSIONS {
            let (level, version) = level_version_of_namespace(row.url);
            let expected = version.and_then(|version| LevelVersion::from_pair(level, version));
            assert_eq!(
                Some(row.generation),
                expected,
                "`{}` does not name its declared generation",
                row.url
            );
        }
    }

    /// The accessors answer for every row, and each package has exactly one modelled version.
    #[test]
    fn every_row_is_reachable_through_the_accessors() {
        for row in PACKAGE_VERSIONS {
            assert_eq!(prefix_of_namespace_url(row.url), Some(row.prefix));
            assert!(is_namespace_of_package(row.url, row.prefix));
            assert_eq!(
                is_modelled_namespace(row.url),
                row.modelled,
                "`{}` is modelled iff its row says so",
                row.url
            );
        }
        for (prefix, _) in public_url_sets() {
            let modelled = PACKAGE_VERSIONS
                .iter()
                .filter(|it| it.prefix == prefix && it.modelled)
                .count();
            assert_eq!(modelled, 1, "`{prefix}` needs exactly one modelled version");
            assert_eq!(
                modelled_url_of(prefix),
                PACKAGE_VERSIONS
                    .iter()
                    .find(|it| it.prefix == prefix && it.modelled)
                    .map(|it| it.url)
            );
        }
        // A URL no specification defines and a prefix the crate does not know answer `None`.
        assert_eq!(prefix_of_namespace_url("http://anything"), None);
        assert!(!is_namespace_of_package(
            "http://www.sbml.org/sbml/level3/version1/fbc/version2",
            "qual"
        ));
        assert_eq!(modelled_url_of("spatial"), None);
    }

    /// The withdrawal table holds the ten pairs the two specifications state, and no other.
    ///
    /// The expected set is written out, so a row that appears or disappears is a failing test
    /// rather than a change nobody notices: the table decides whether a rule is reported on a
    /// document that binds another version of its package, and both directions of that decision are
    /// user-visible.
    #[test]
    fn the_withdrawn_rules_are_the_ones_the_appendix_removes() {
        let comp_v2 = "http://www.sbml.org/sbml/level3/version2/comp/version2";
        let fbc_v3 = "http://www.sbml.org/sbml/level3/version1/fbc/version3";
        let expected: BTreeSet<(&str, &str)> = [
            (comp_v2, "comp-10304"),
            (comp_v2, "comp-10311"),
            (comp_v2, "comp-20104"),
            (comp_v2, "comp-20206"),
            (comp_v2, "comp-20502"),
            (comp_v2, "comp-20604"),
            (fbc_v3, "fbc-20202"),
            (fbc_v3, "fbc-20203"),
            (fbc_v3, "fbc-20205"),
            (fbc_v3, "fbc-20302"),
        ]
        .into_iter()
        .collect();
        let rows: BTreeSet<(&str, &str)> = WITHDRAWN_RULES
            .iter()
            .map(|it| (it.version, it.rule))
            .collect();
        assert_eq!(
            rows, expected,
            "the withdrawal table is not the one the appendixes state"
        );
    }

    /// Every withdrawal names a published version of a package and a rule of the rule table, and
    /// every package it names has more than one published version.
    ///
    /// The second half is the "vacuous for single-version packages" statement as a check: a package
    /// with one published version has no other version to withdraw a rule from, so a row for it
    /// would be a claim the specification cannot make.
    #[test]
    fn every_withdrawal_names_a_published_version_and_a_registered_rule() {
        let set = &crate::RuleSet::CORE;
        for row in WITHDRAWN_RULES {
            // The table records what a version's appendix says, not what this crate implements, so a
            // withdrawal of a rule the crate does not check is a row like any other. Three of the ten
            // are in that position, and the rule table is what says so below: `fbc-20202` and
            // `fbc-20203` are Version 3 rules no check of this crate states, and `comp-10311` ("a
            // `comp:name` is a `string`") is one no document can violate - `crate::comp` lists it
            // among the rules the crate does not check.
            let registered = set.get(row.rule).is_some();
            assert_eq!(
                registered,
                !matches!(row.rule, "comp-10311" | "fbc-20202" | "fbc-20203"),
                "the withdrawn rule `{}` is {} a descriptor of the rule table",
                row.rule,
                if registered {
                    "unexpectedly"
                } else {
                    "unexpectedly not"
                }
            );
            let prefix = prefix_of_namespace_url(row.version).unwrap_or_else(|| {
                panic!(
                    "the withdrawal names `{}`, which is no published namespace",
                    row.version
                )
            });
            let versions = PACKAGE_VERSIONS
                .iter()
                .filter(|it| it.prefix == prefix)
                .count();
            assert!(
                versions > 1,
                "`{prefix}` has {versions} published version(s), so it cannot withdraw a rule"
            );
            assert!(
                row.rule.starts_with(prefix),
                "the withdrawal of `{}` names a rule of the package `{prefix}`",
                row.rule
            );
            // The sentence is the appendix's, and the sentence says which package's appendix it is.
            let expected = if prefix == "comp" {
                REMOVED_BY_COMP_V2
            } else {
                RETIRED_BY_FBC_V3
            };
            assert_eq!(
                row.sentence, expected,
                "the withdrawal of `{}` carries the wrong appendix sentence",
                row.rule
            );
        }
    }

    /// The lookup answers by *version*: the withdrawing version says yes, every other published
    /// version of the same package says no, and a namespace that is no published package version
    /// withdraws nothing.
    #[test]
    fn the_withdrawal_lookup_answers_by_version() {
        let comp_v2 = "http://www.sbml.org/sbml/level3/version2/comp/version2";
        let comp_v1 = "http://www.sbml.org/sbml/level3/version1/comp/version1";
        let fbc_v3 = "http://www.sbml.org/sbml/level3/version1/fbc/version3";
        let fbc_v2 = "http://www.sbml.org/sbml/level3/version1/fbc/version2";
        let fbc_v1 = "http://www.sbml.org/sbml/level3/version1/fbc/version1";

        assert!(is_withdrawn(comp_v2, "comp-10304"));
        assert!(is_withdrawn(comp_v2, "comp-20604"));
        assert!(!is_withdrawn(comp_v1, "comp-10304"));
        assert!(!is_withdrawn(comp_v1, "comp-20604"));
        // A rule of the same package that the version keeps.
        assert!(!is_withdrawn(comp_v2, "comp-10308"));

        assert!(is_withdrawn(fbc_v3, "fbc-20205"));
        assert!(is_withdrawn(fbc_v3, "fbc-20302"));
        assert!(!is_withdrawn(fbc_v1, "fbc-20205"));
        assert!(!is_withdrawn(fbc_v2, "fbc-20205"));
        assert!(!is_withdrawn(fbc_v1, "fbc-20302"));
        // A rule of the same package that every version keeps.
        assert!(!is_withdrawn(fbc_v3, "fbc-20210"));

        // No published package version and no core namespace withdraws anything.
        assert!(!is_withdrawn(crate::URL_SBML_CORE, "comp-10304"));
        assert!(!is_withdrawn(
            "http://www.sbml.org/sbml/level3/version1/layout/version1",
            "layout-21204"
        ));
        assert!(!is_withdrawn("http://anything", "comp-10304"));
    }
}
