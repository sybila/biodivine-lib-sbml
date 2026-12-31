//! The namespace table: the URL of every SBML level, version and package this crate knows, the
//! `(prefix, url)` pairs it writes new names with, and the four questions the rest of the crate asks
//! of them.
//!
//! A namespace is identified by its **URL**; a prefix is only the conventional spelling this crate
//! writes a new name with, and a document that binds the same URL under another prefix is read the
//! same way. The table is data, and it is one oracle for every question a module would otherwise
//! answer with a list of its own: which prefixes are packages the crate models
//! ([`modelled_package_prefixes`]), whether a URL is a package's namespace
//! ([`is_package_namespace_of`]), which package a URL belongs to ([`package_of_namespace_url`]), and
//! which URL this crate writes for a prefix ([`written_url_of`]).
//!
//! The package rows of the table — one per published version of a package, and one per Level 3
//! Version 2 alias of a published URL — are written once, as the `sbml_package_versions` macro
//! table below. The public URL constants, the accepted-URL sets
//! and the `(prefix, url)` pairs of the packages are emitted from those rows, as are the
//! `PACKAGE_VERSIONS` rows the logic reads; the withdrawal table and the predicates the
//! content-model checks ask live in [`crate::constants::packages`], which reads the same rows.
//!
//!
//! Three invariants have a test beside the table: every registered namespace has rows of the element
//! and package-rule tables behind it, every published version of a package is in that package's URL
//! set, and no two namespaces share a prefix or a URL.

/// A namespace as this crate's tables name it: a `(prefix, url)` pair.
///
/// The prefix is the conventional prefix the crate *writes* a name of that namespace with, and it
/// is empty for the namespaces a document binds as its default (the SBML core namespace and
/// MathML). The URL is what a *read* compares, because a document may bind a namespace under any
/// prefix it likes. The pairs this module defines as constants are the namespaces this crate writes
/// with; the URLs a document may *use* are the URL sets, one per package.
pub type Namespace = (&'static str, &'static str);

/// The URL of the "core" SBML namespace.
pub const URL_SBML_CORE: &str = "http://www.sbml.org/sbml/level3/version2/core";

/// The root namespace URL of every **published** SBML level/version.
///
/// An SBML document is an `<sbml>` element in one of these namespaces; the *content* of the document
/// is then described by the namespace of its `<model>` and by the level the reader dispatches to.
/// The list is what [`Sbml`](crate::Sbml) uses to recognize a document root, and it is a plain data
/// constant: extending it with the URL of a level the crate learns to read is a data change, not a
/// code change.
///
/// The list is the set of root namespaces defined by a specification document of the
/// [SBML specification repository](http://sbml.org/Documents/Specifications):
///
/// | level/version | URL |
/// | --- | --- |
/// | Level 1 (version 1 and 2 share the namespace) | `http://www.sbml.org/sbml/level1` |
/// | Level 2 version 1 | `http://www.sbml.org/sbml/level2` |
/// | Level 2 version 2 | `http://www.sbml.org/sbml/level2/version2` |
/// | Level 2 version 3 | `http://www.sbml.org/sbml/level2/version3` |
/// | Level 2 version 4 | `http://www.sbml.org/sbml/level2/version4` |
/// | Level 2 version 5 | `http://www.sbml.org/sbml/level2/version5` |
/// | Level 3 version 1 | `http://www.sbml.org/sbml/level3/version1/core` |
/// | Level 3 version 2 (this crate's level) | `http://www.sbml.org/sbml/level3/version2/core` |
///
/// Two namespaces that appear as the root of documents of the SBML syntactic test suite are
/// deliberately *not* here, because no specification defines them: the empty namespace (7 documents
/// whose root declares no namespace at all) and `http://www.sbml.org/sbml/level2/version6`
/// (1 document). The reader stays tolerant — it dispatches on the local name so that it can report
/// issues for a document whose root namespace is wrong — while this constant describes what a
/// *valid* SBML document root looks like.
pub const SBML_ROOT_NAMESPACES: &[&str] = &[
    "http://www.sbml.org/sbml/level1",
    "http://www.sbml.org/sbml/level2",
    "http://www.sbml.org/sbml/level2/version2",
    "http://www.sbml.org/sbml/level2/version3",
    "http://www.sbml.org/sbml/level2/version4",
    "http://www.sbml.org/sbml/level2/version5",
    "http://www.sbml.org/sbml/level3/version1/core",
    URL_SBML_CORE,
];

/// Whether `url` is the core namespace of a **published** SBML level/version.
///
/// The core namespace of a level is the namespace the content of its `<model>` lives in. For
/// Levels 1 and 2 that is the same URL as the document root; for Level 3 it is the `/core` form.
/// Every published one of them is a member of [`SBML_ROOT_NAMESPACES`], so the two notions coincide
/// and the constant stays the single list: teaching the crate a new level's namespace is a data
/// change in one place.
///
/// This is the predicate the core lookups match on. They used to compare against
/// [`URL_SBML_CORE`] alone, which is why a document of any other published level resolved no
/// object model at all.
pub(crate) fn is_core_namespace(url: &str) -> bool {
    SBML_ROOT_NAMESPACES.contains(&url)
}

/// The `(prefix, url)` namespace of a core namespace URL, if the URL is one.
///
/// The result borrows the constant list, so it is `'static` and can be handed to the accessors
/// that take a [`Namespace`]. The prefix is empty: a core element is written in the document's
/// default namespace.
pub(crate) fn core_namespace_of(url: &str) -> Option<Namespace> {
    SBML_ROOT_NAMESPACES
        .iter()
        .find(|it| **it == url)
        .map(|it| ("", *it))
}

/// The core namespace a document uses, or [`NS_SBML_CORE`] when it has none.
///
/// This is what a write operation needs: creating a child of a resolved document creates it in
/// *that document's* core namespace, so editing a Level 3 Version 1 document does not mix two core
/// namespaces in one file. A document whose root declares no published SBML core namespace (one the
/// crate has just parsed, say) resolves to [`NS_SBML_CORE`], which is the namespace the crate
/// writes with.
pub(crate) fn document_core_namespace_for(document: &biodivine_lib_xml_dom::Document) -> Namespace {
    document
        .root()
        .and_then(|root| {
            core_namespace_of(
                &root
                    .namespace()
                    .map(|it| it.uri().to_string())
                    .unwrap_or_default(),
            )
        })
        .unwrap_or(NS_SBML_CORE)
}

/// The namespace of the *package* `namespace` names, as **this document** binds it.
///
/// A package has one accepted URL per published version ([`FBC_NAMESPACE_URLS`]), so a document
/// that uses FBC Version 1 has its FBC attributes and elements in the Version 1 URL while the
/// crate's accessors are written against the Version 2 one. A read has to follow the document - a
/// lookup by expanded name compares namespace *URLs*, so reading the attribute in the URL this
/// crate writes with would find nothing and report a present attribute as missing.
///
/// The resolution is the package analogue of [`document_core_namespace_for`]: it looks at the
/// namespace bindings that are in scope *at `element`* (a package may be declared on the root or,
/// less commonly, on a nested element), keeps the ones whose URL is an accepted URL of that
/// package, and prefers the binding under the package's conventional prefix. The returned namespace
/// carries the conventional prefix, which is what the crate writes with and what a read can ignore.
///
/// `namespace` that names no package the crate publishes a URL set for is returned unchanged, so a
/// caller cannot lose a core, MathML or foreign namespace by routing it through this function.
pub(crate) fn document_package_namespace_for(
    element: &biodivine_lib_xml_dom::Element,
    namespace: Namespace,
) -> Namespace {
    let Some(prefix) = package_of_namespace_url(namespace.1) else {
        return namespace;
    };
    let mut fallback = None;
    for (declared, binding) in element.namespaces_in_scope() {
        let Some(binding) = binding else {
            continue;
        };
        // An accepted URL of the package: a published version or the alias of one.
        let Some(url) = PACKAGE_VERSIONS
            .iter()
            .find(|it| it.prefix == prefix && it.url == binding.uri())
            .map(|it| it.url)
        else {
            continue;
        };
        if declared.as_ref().map(|it| it.as_str()) == Some(prefix) {
            return (prefix, url);
        }
        fallback.get_or_insert((prefix, url));
    }
    fallback.unwrap_or(namespace)
}

/// The namespace a name of `namespace` is *written* in at `element`.
///
/// The crate writes with the URL of the version its tables describe, unless the document already
/// binds that same version under its Level 3 Version 2 alias (the spelling libSBML writes): then a
/// new name uses the alias, so that an edit neither rebinds the document's prefix nor mixes two
/// spellings of one version in the output. Any other binding - another published version, or no
/// binding at all - leaves the crate's own URL, which is what the write path did before aliases
/// existed.
pub(crate) fn written_namespace_for(
    element: &biodivine_lib_xml_dom::Element,
    namespace: Namespace,
) -> Namespace {
    let bound = document_package_namespace_for(element, namespace);
    if bound.1 != namespace.1 && canonical_package_url(bound.1) == namespace.1 {
        (namespace.0, bound.1)
    } else {
        namespace
    }
}

/// The level and the (optional) version a published core namespace encodes.
///
/// The version is optional because two published namespaces cover more than one version: Level 1
/// Version 1 and Level 1 Version 2 share `http://www.sbml.org/sbml/level1`, and Level 2 Version 1
/// is `http://www.sbml.org/sbml/level2` (while `.../level2/version2` and up name their version).
/// A namespace that pins its version is a *set with one member*, which is what makes the map a set
/// rather than a function from URL to a single (level, version) pair.
///
/// # Panics
///
/// Panics for a URL that is not shaped like an SBML namespace URL. Callers test
/// [`is_core_namespace`] first. The package namespaces of Level 3
/// (`.../levelN/versionM/<package>/versionK`) share the shape and parse as well; the generation
/// check of the package table reads them through this function.
pub(crate) fn level_version_of_namespace(url: &str) -> (u32, Option<u32>) {
    if url == "http://www.sbml.org/sbml/level1" {
        return (1, None);
    }
    if url == "http://www.sbml.org/sbml/level2" {
        return (2, Some(1));
    }
    let rest = url
        .strip_prefix("http://www.sbml.org/sbml/level")
        .unwrap_or_else(|| panic!("Not a published SBML core namespace: {url}"));
    let mut segments = rest.split('/');
    let level = segments
        .next()
        .and_then(|it| it.parse().ok())
        .unwrap_or_else(|| panic!("Not a published SBML core namespace: {url}"));
    let version = segments
        .next()
        .and_then(|it| it.strip_prefix("version"))
        .and_then(|it| it.parse().ok())
        .unwrap_or_else(|| panic!("Not a published SBML core namespace: {url}"));
    (level, Some(version))
}

/// The package-version table of the crate, stated once.
///
/// One row per published version of a package carries every fact the crate states about it — the
/// conventional prefix, the namespace URL, the generation the URL names and whether the tables of
/// this crate describe the version — and the macro turns each row into every item that used to
/// restate the same facts: the public `URL_PACKAGE_*` constants, the public `*_NAMESPACE_URLS`
/// sets, the public `NS_*` pairs, and the [`PACKAGE_VERSIONS`] rows the logic reads. A package
/// version is added by adding a row here, and it cannot be added to one of those items and not to
/// another.
///
/// The invocation below lists the rows grouped by package, in the order the table holds them:
///
/// * a package block is `<URL set constant> = "<prefix>" { <rows> }`, and the doc comment in front
///   of the block is the doc comment of the URL set;
/// * a row of a published version the crate writes with names its public constant and its `NS_*`
///   pair: `<CONSTANT> = "<url>", <generation>, true`, then the doc comment of the pair and its
///   name;
/// * a row of a published version that also has a public constant but is not the one the crate
///   writes with (FBC Version 3) names the constant and ends the row with `false`;
/// * a row of a published version with no constant of its own (the versions no public item names)
///   is just `"<url>", <generation>, false`;
/// * an alias row, `alias "<url>", L3V2, of "<published url>",`, is a URL no specification
///   publishes but libSBML writes (the Level 3 Version 2 spelling of a Level 3 Version 1 package
///   URL). It becomes a `PACKAGE_VERSIONS` row whose `canonical` is the published URL, and no
///   public item: the public constants and URL sets name published versions only.
///
/// The doc comments of the emitted constants are the doc comments of the rows, copied verbatim:
/// `cargo doc` shows them on the constants, which are the public items of the table.
macro_rules! sbml_package_versions {
    // One package block at a time. `$rows_done` accumulates the `PACKAGE_VERSIONS` rows as
    // (prefix, url, generation, modelled) tuples and `$sets` the (prefix, URL set) pairs of
    // `PACKAGE_URL_SETS`; the last rule below emits both tables once no package block is left.
    // The rows of one block travel as bare tokens and the remaining blocks as one bracketed
    // group, group first: a bare repetition is unambiguous only at the end of a matcher.
    (@packages [$($rows_done:tt)*] [$($sets:tt)*]
        $(#[$set_attr:meta])*
        $set:ident = $prefix:literal {
            $($rows:tt)*
        }
        $($rest:tt)*
    ) => {
        sbml_package_versions!(
            @rows []
            [$($rows_done)*]
            $(#[$set_attr])* $set, $prefix,
            [$($sets)*]
            [$($rest)*]
            $($rows)*
        );
    };

    // An alias row: the Level 3 Version 2 spelling of a published URL (see
    // `PackageVersion::canonical`). It is accepted on the read path like a published URL, never
    // modelled and never written, and it carries the published URL it stands for. It is a row of
    // `PACKAGE_VERSIONS` but not a member of the public URL set, which lists the published versions.
    (@rows [$($slice:tt),*]
        [$($rows_done:tt)*]
        $(#[$set_attr:meta])* $set:ident, $prefix:literal,
        [$($sets:tt)*]
        [$($rest:tt)*]
        alias $url:literal, $gen:ident, of $canonical:literal
        ,
        $($rows:tt)*
    ) => {
        sbml_package_versions!(
            @rows
            [$($slice),*]
            [$($rows_done)* ( $prefix, $url, $gen, false, $canonical ),]
            $(#[$set_attr])* $set, $prefix,
            [$($sets)* ( $prefix, $set ),]
            [$($rest)*]
            $($rows)*
        );
    };

    // A row that carries a public `URL_PACKAGE_*` constant. The modelled row of the package
    // additionally carries the name of its `NS_*` pair after the flag, with the pair's own doc
    // comment; the optional group is what tells a modelled row from the others.
    (@rows [$($slice:tt),*]
        [$($rows_done:tt)*]
        $(#[$set_attr:meta])* $set:ident, $prefix:literal,
        [$($sets:tt)*]
        [$($rest:tt)*]
        $(#[$url_attr:meta])*
        $url_const:ident = $url:literal, $gen:ident, $modelled:tt
        $( $(#[$ns_attr:meta])* $ns_const:ident )?
        ,
        $($rows:tt)*
    ) => {
        $(#[$url_attr])*
        pub const $url_const: &str = $url;
        $(
            $(#[$ns_attr])*
            pub const $ns_const: Namespace = ($prefix, $url_const);
        )?
        sbml_package_versions!(
            @rows
            [$($slice,)* $url_const]
            [$($rows_done)* ( $prefix, $url, $gen, $modelled, $url ),]
            $(#[$set_attr])* $set, $prefix,
            [$($sets)* ( $prefix, $set ),]
            [$($rest)*]
            $($rows)*
        );
    };

    // A row without a public constant: a published version the crate never writes with and no
    // public item names. A doc comment on such a row would have nothing to attach to, so the rule
    // accepts and drops one rather than failing the build over it.
    (@rows [$($slice:tt),*]
        [$($rows_done:tt)*]
        $(#[$set_attr:meta])* $set:ident, $prefix:literal,
        [$($sets:tt)*]
        [$($rest:tt)*]
        $(#[$url_attr:meta])*
        $url:literal, $gen:ident, $modelled:tt
        ,
        $($rows:tt)*
    ) => {
        sbml_package_versions!(
            @rows
            [$($slice,)* $url]
            [$($rows_done)* ( $prefix, $url, $gen, $modelled, $url ),]
            $(#[$set_attr])* $set, $prefix,
            [$($sets)* ( $prefix, $set ),]
            [$($rest)*]
            $($rows)*
        );
    };

    // No row is left in this package block: emit its URL set and hand the remaining blocks to the
    // package muncher.
    (@rows [$($slice:tt),*]
        [$($rows_done:tt)*]
        $(#[$set_attr:meta])* $set:ident, $prefix:literal,
        [$($sets:tt)*]
        [$($rest:tt)*]
    ) => {
        $(#[$set_attr])*
        pub const $set: &[&str] = &[ $($slice),* ];
        sbml_package_versions!(@packages [$($rows_done)*] [$($sets)*] $($rest)*);
    };

    // The last package block is done and no package block follows it: emit the two tables.
    (@packages [$(( $rp:literal, $ru:literal, $rg:ident, $rm:tt, $rc:literal ),)*] [$(( $sp:literal, $s:ident ),)*]) => {
        /// Every namespace URL of every package this crate knows: one row per published version,
        /// and one row per alias of a published URL (the Level 3 Version 2 spelling libSBML
        /// writes), which no specification publishes. An alias row is `modelled: false` and names
        /// its published row in `canonical`; a published row is its own `canonical`. A reader that
        /// means only the published versions filters on `canonical == url`.
        pub(crate) const PACKAGE_VERSIONS: &[crate::constants::packages::PackageVersion] = &[
            $(
                crate::constants::packages::PackageVersion {
                    prefix: $rp,
                    url: $ru,
                    generation: crate::constants::version::LevelVersion::$rg,
                    modelled: $rm,
                    canonical: $rc,
                },
            )*
        ];

        /// The accepted URL set of each package, by its conventional prefix, in the order the
        /// table states the packages. [`package_urls_of`] reads this; the sets themselves are the
        /// public `*_NAMESPACE_URLS` constants of the same invocation.
        pub(crate) const PACKAGE_URL_SETS: &[(&str, &'static [&'static str])] = &[
            $(
                ($sp, $s),
            )*
        ];
    };

    // The entry point: hand the whole table to the package muncher. It is the last rule, so the
    // muncher's own invocations (which begin with `@packages` or `@rows`) match their rules first.
    ($($body:tt)*) => {
        sbml_package_versions!(@packages [] [] $($body)*);
    };
}
sbml_package_versions! {
    // Flux Balance Constraints, whose three versions have three URLs and one set of tables
    // (Version 2).
    /// The accepted namespace URL set of the **FBC** package, one entry per published version.
    ///
    /// A package is identified by the URL of its namespace, and a package *version* has its own URL: a
    /// document that uses FBC Version 1 or Version 3 content is as much an FBC document as one that
    /// uses Version 2, and the crate therefore has to accept all three URLs wherever it asks "is this
    /// the FBC package?".
    ///
    /// Every URL is taken from the released specification document of that version in the SBML
    /// specification repository. The parenthesis names the file the URL was read from and the number of
    /// occurrences it has there:
    ///
    /// | version | URL | source |
    /// | --- | --- | --- |
    /// | 1 | `…/level3/version1/fbc/version1` | `sbml-level-3/version-1/fbc/spec/sbml-fbc-version-1-release-1.pdf` (5) |
    /// | 2 | `…/level3/version1/fbc/version2` | `sbml-level-3/version-1/fbc/spec/sbml-fbc-version-2-release-1.pdf` (6) |
    /// | 3 | `…/level3/version1/fbc/version3` | `sbml-level-3/version-1/fbc/spec/sbml-fbc-version-3-release-1.pdf` (5) |
    ///
    /// The two older versions are also the `ns` of the RelaxNG schemas of the package
    /// (`RelaxNG/sbml-fbc/sbml-fbc.rng` and `RelaxNG/sbml-fbc-v2/sbml-fbc-v2.rng`, both on line 13).
    ///
    /// Of the SBML syntactic test corpus, 65 documents bind Version 1, 120 bind Version 2 and 78 bind
    /// Version 3 (measured over the two Level 3 halves the harness compares, a document counted once).
    /// [`URL_PACKAGE_FBC`] is the version this crate *writes* with, i.e. the entry of
    /// [`NS_FBC`].
    FBC_NAMESPACE_URLS = "fbc" {
        "http://www.sbml.org/sbml/level3/version1/fbc/version1", L3V1, false,
        /// The namespace URL of the **FBC** package (Version 2), which this crate writes with.
        URL_PACKAGE_FBC = "http://www.sbml.org/sbml/level3/version1/fbc/version2", L3V1, true
        /// The namespace of the **FBC** package, as the `(prefix, url)` pair this crate writes names
        /// with.
        NS_FBC,
        /// The namespace URL of the **FBC** package, Version 3.
        ///
        /// The version whose validation appendix states the package's Version 3 rules, `fbc-20304` among
        /// them; the version this crate writes with is [`URL_PACKAGE_FBC`], so a row of the value-rule
        /// table that quotes a Version 3 sentence names this URL rather than [`NS_FBC`] (see
        /// [`crate::constants::package_value_rules`]).
        URL_PACKAGE_FBC_V3 = "http://www.sbml.org/sbml/level3/version1/fbc/version3", L3V1, false,
        // The Level 3 Version 2 spelling of every URL above, which libSBML writes (see
        // `PackageVersion::canonical`).
        alias "http://www.sbml.org/sbml/level3/version2/fbc/version1", L3V2, of "http://www.sbml.org/sbml/level3/version1/fbc/version1",
        alias "http://www.sbml.org/sbml/level3/version2/fbc/version2", L3V2, of "http://www.sbml.org/sbml/level3/version1/fbc/version2",
        alias "http://www.sbml.org/sbml/level3/version2/fbc/version3", L3V2, of "http://www.sbml.org/sbml/level3/version1/fbc/version3",
    }
    // Layout and Qualitative Models: one published version each.
    /// The accepted namespace URL set of the **Layout** package.
    ///
    /// Layout Version 1 is the only published version; its URL is the `ns` of every rule of the
    /// package's validation appendix (`sbml-level-3/version-1/layout/apdx-validation.tex`) and of the
    /// released specification document
    /// (`sbml-level-3/version-1/layout/sbml-layout-version-1-release-1.pdf`, 16 occurrences). 247
    /// documents of the compared corpus halves bind it.
    LAYOUT_NAMESPACE_URLS = "layout" {
        /// The namespace URL of the **Layout** package (Version 1), which this crate writes with.
        URL_PACKAGE_LAYOUT = "http://www.sbml.org/sbml/level3/version1/layout/version1", L3V1, true
        /// The namespace of the **Layout** package, as the `(prefix, url)` pair this crate writes names
        /// with.
        NS_LAYOUT,
        // The Level 3 Version 2 spelling of every URL above, which libSBML writes (see
        // `PackageVersion::canonical`).
        alias "http://www.sbml.org/sbml/level3/version2/layout/version1", L3V2, of "http://www.sbml.org/sbml/level3/version1/layout/version1",
    }
    /// The accepted namespace URL set of the **Qualitative Models** package.
    ///
    /// Qual Version 1 is the only published version; its URL is the `ns` of every rule of the
    /// package's validation appendix (`sbml-level-3/version-1/qual/spec/apdx-validation.tex`) and of its
    /// released specification document (`sbml-level-3/version-1/qual/spec/qual-spec.pdf`, 7
    /// occurrences). 91 documents of the compared corpus halves bind it.
    QUAL_NAMESPACE_URLS = "qual" {
        /// The namespace URL of the **Qual** package (Version 1), which this crate writes with.
        URL_PACKAGE_QUAL = "http://www.sbml.org/sbml/level3/version1/qual/version1", L3V1, true
        /// The namespace of the **Qual** package, as the `(prefix, url)` pair this crate writes names
        /// with.
        NS_QUAL,
        // The Level 3 Version 2 spelling of every URL above, which libSBML writes (see
        // `PackageVersion::canonical`).
        alias "http://www.sbml.org/sbml/level3/version2/qual/version1", L3V2, of "http://www.sbml.org/sbml/level3/version1/qual/version1",
    }
    // Groups and Required Elements: one namespace each, both spelled against Level 3 Version 1.
    // Required Elements has no *released* specification document in this checkout - the only one is
    // the draft `sbml-req-draft-2013-05-30.pdf`, "Version 1 Release 0.5 (Draft)" - but its namespace
    // and its rules are what that draft and `RelaxNG/sbml-req/sbml-req.rng` state.
    /// The accepted namespace URL set of the **Groups** package.
    ///
    /// Groups Version 1 is the only published version; its URL is the `ns` of the package's RelaxNG
    /// schema (`RelaxNG/sbml-groups/sbml-groups.rng:20`) and of every rule of its validation appendix
    /// (`sbml-level-3/version-1/groups/specification/apdx-validation.tex`), and it is the URL of the
    /// released specification document
    /// (`sbml-level-3/version-1/groups/specification/sbml-groups-version-1-release-1.pdf`, 39
    /// occurrences across the package directory). 106 documents of the compared corpus halves bind it
    /// (`--include='*-l3v1.xml' --include='*-l3v2.xml'`); the corpus holds 108 in all, and the two
    /// others are Level 2 Version 5 documents outside the halves the harness compares.
    ///
    /// The package directory contains one document that binds a hypothetical
    /// `groups/version2` namespace (`figs/speciestype-example-v2.xml`); that version is not published,
    /// so it has no row in the table of published namespaces
    /// (`crate::constants::packages::PACKAGE_VERSIONS`) and no entry here, exactly as a hypothetical
    /// version of any other package would not.
    GROUPS_NAMESPACE_URLS = "groups" {
        /// The namespace URL of the **Groups** package (Version 1), the only published version.
        URL_PACKAGE_GROUPS = "http://www.sbml.org/sbml/level3/version1/groups/version1", L3V1, true
        /// The namespace of the **Groups** package, as the `(prefix, url)` pair this crate writes names
        /// with.
        NS_GROUPS,
        // The Level 3 Version 2 spelling of every URL above, which libSBML writes (see
        // `PackageVersion::canonical`).
        alias "http://www.sbml.org/sbml/level3/version2/groups/version1", L3V2, of "http://www.sbml.org/sbml/level3/version1/groups/version1",
    }
    /// The accepted namespace URL set of the **Required Elements** package.
    ///
    /// The package has one namespace, and no *released* specification document is available for it: the
    /// document of this checkout is `sbml-level-3/version-1/req/specification/sbml-req-draft-2013-05-30.pdf`,
    /// titled "Version 1 Release 0.5 (Draft)" and dated 30 May 2013, and the header of the RelaxNG schema
    /// says the same (`RelaxNG/sbml-req/sbml-req.rng`: "current schema reflects Req Specification Version
    /// 1 Release 0.5 XX May 2013"). The namespace URL is the `ns` of that schema and appears 12 times in
    /// the package's LaTeX sources. **No document of the compared corpus halves binds it**, and the
    /// specification ships one example (`RelaxNG/test-data/req/req_example1.xml`), so every rule of this
    /// package is checked against documents the crate's tests build rather than against the corpus.
    REQ_NAMESPACE_URLS = "req" {
        /// The namespace URL of the **Required Elements** package (`req`), Version 1.
        URL_PACKAGE_REQ = "http://www.sbml.org/sbml/level3/version1/req/version1", L3V1, true
        /// The namespace of the **Required Elements** package, as the `(prefix, url)` pair this crate
        /// writes names with.
        NS_REQ,
        // The Level 3 Version 2 spelling of every URL above, which libSBML writes (see
        // `PackageVersion::canonical`).
        alias "http://www.sbml.org/sbml/level3/version2/req/version1", L3V2, of "http://www.sbml.org/sbml/level3/version1/req/version1",
    }
    // Hierarchical Model Composition: Version 1 is the one the tables describe. Version 2 is
    // published against Level 3 Version 2, and the naming convention misleads once here: the URL
    // ends in `comp/version2`, not `comp/version1`.
    /// The accepted namespace URL set of **Hierarchical Model Composition** (`comp`), one entry per
    /// published version.
    ///
    /// | version | URL | source |
    /// | --- | --- | --- |
    /// | 1 | `…/level3/version1/comp/version1` | `sbml-level-3/version-1/comp/spec/sbml-l3v1-comp-v1r3.pdf` (9) |
    /// | 2 | `…/level3/version2/comp/version2` | `sbml-level-3/version-2/comp/spec/sbml-l3v2-comp-v2.pdf` (9) |
    ///
    /// The Version 2 URL is the one place where the naming convention misleads: the package version is
    /// `2` and the core level/version is `level3/version2`, so the URL ends in `comp/version2`, not in
    /// `comp/version1` (the released PDF states it, which is what settles it). 246 documents of the
    /// compared corpus halves bind Version 1; **no document binds Version 2**, so that entry is pinned
    /// by its own test rather than by the corpus.
    ///
    /// The content model this crate describes ([`crate::comp`]) is the Version 1 one: that is the
    /// version [`URL_PACKAGE_COMP`] names, the one the element tables are keyed on, and the one the
    /// crate writes. A document that binds the Version 2 URL is still a comp document on the read path
    /// (every child and property lookup follows the document's own URL), but its *checks* are the
    /// Version 1 ones, which the validation layer therefore keeps out of the content-model checks
    /// (see `crate::core::validation::type_check`).
    COMP_NAMESPACE_URLS = "comp" {
        /// The namespace URL of the **Hierarchical Model Composition** package (Version 1), which this
        /// crate writes with.
        URL_PACKAGE_COMP = "http://www.sbml.org/sbml/level3/version1/comp/version1", L3V1, true
        /// The namespace of the **Hierarchical Model Composition** package, as the `(prefix, url)` pair
        /// this crate writes names with.
        ///
        /// The package is identified by [`COMP_NAMESPACE_URLS`] on the read path; this constant is the
        /// Version 1 URL, which is what the element tables of [`crate::comp`] describe and what a new
        /// `comp:` element or attribute is written with.
        NS_COMP,
        "http://www.sbml.org/sbml/level3/version2/comp/version2", L3V2, false,
        // The Level 3 Version 2 spelling of every URL above, which libSBML writes (see
        // `PackageVersion::canonical`).
        alias "http://www.sbml.org/sbml/level3/version2/comp/version1", L3V2, of "http://www.sbml.org/sbml/level3/version1/comp/version1",
    }
    // Distributions: one namespace. The released specification is Version 1 Release 1 (2 April 2020),
    // and the RelaxNG schema beside it is the older Version 0.14 draft of the same package; the two
    // describe different element sets and the crate types both, so the row is one and both shapes
    // answer to it. A later release that changes the namespace takes a row of its own.
    /// The accepted namespace URL set of the **Distributions** package.
    ///
    /// The package has one namespace. It is the `ns` of the released specification (Version 1 Release 1,
    /// 2 April 2020, `sbml-level-3/version-1/distrib/sbml-level-3-distrib-package-proposal.pdf`, whose
    /// file name is older than its title page) and of the package's RelaxNG schema
    /// (`RelaxNG/sbml-distrib/sbml-distrib.rng:13`, whose header says the schema "reflects Distrib
    /// Specification Version 0.14 XX March 2015", so the schema is an older draft of the same package).
    /// The two documents do not describe the same element set, and the crate types both shapes;
    /// [`crate::distrib`] says which accessor belongs to which. **No document of the compiled corpus
    /// binds the package**, and the specification ships two example documents in
    /// `RelaxNG/test-data/distrib/` plus four in `sbml-level-3/version-1/distrib/examples/`, so every rule
    /// of the package is checked against documents the crate's tests read from `test-inputs/distrib/`.
    DISTRIB_NAMESPACE_URLS = "distrib" {
        /// The namespace URL of the **Distributions** package (Version 1), the only published version.
        URL_PACKAGE_DISTRIB = "http://www.sbml.org/sbml/level3/version1/distrib/version1", L3V1, true
        /// The namespace of the **Distributions** package, as a `(prefix, url)` pair this crate writes
        /// names with.
        NS_DISTRIB,
        // The Level 3 Version 2 spelling of every URL above, which libSBML writes (see
        // `PackageVersion::canonical`).
        alias "http://www.sbml.org/sbml/level3/version2/distrib/version1", L3V2, of "http://www.sbml.org/sbml/level3/version1/distrib/version1",
    }
    // Dynamic Structures: one namespace, the one the specification's RelaxNG schema declares
    // (`RelaxNG/sbml-dyn/sbml-dyn.rng:14`). The schema is a draft ("Dyn Specification Version 1
    // Release 0.1 XX Oct 2014"), the checkout holds the same 50 rules at Level 3 Version 2 with no
    // Version 2 schema and no Version 2 namespace, and the crate's tables are that one appendix, so
    // one row describes both levels.
    /// The accepted namespace URL set of the **Dynamic Structures** package.
    ///
    /// The package has one namespace. It is the `ns` of the specification's RelaxNG schema
    /// (`RelaxNG/sbml-dyn/sbml-dyn.rng:14`, whose header says the schema "reflects Dyn Specification
    /// Version 1 Release 0.1 XX Oct 2014"), and the specification sources beside it
    /// (`sbml-level-3/version-1/dyn/spec/`) state the same URL in rule `dyn-10101`. The checkout has
    /// the same 50 rules at Level 3 Version 2 (`sbml-level-3/version-2/dyn/spec/`) and no Version 2
    /// schema and no Version 2 namespace, so one row describes both levels.
    ///
    /// The package is a draft: its introduction still asks for the URL of its own proposal, and no
    /// document of the compiled corpus binds the namespace. The two documents the repository ships
    /// (`RelaxNG/test-data/dyn/dyn-example1.xml` and `dyn-example2.xml`) and the two examples of the
    /// specification are what the crate's tests read from `test-inputs/dyn/`; [`crate::dyn`] states
    /// which of them exercises what, and which one the specification itself leaves broken.
    DYN_NAMESPACE_URLS = "dyn" {
        /// The namespace URL of the **Dynamic Structures** package (Version 1).
        URL_PACKAGE_DYN = "http://www.sbml.org/sbml/level3/version1/dyn/version1", L3V1, true
        /// The namespace of the **Dynamic Structures** package, as a `(prefix, url)` pair this crate
        /// writes names with.
        NS_DYN,
        // The Level 3 Version 2 spelling of every URL above, which libSBML writes (see
        // `PackageVersion::canonical`).
        alias "http://www.sbml.org/sbml/level3/version2/dyn/version1", L3V2, of "http://www.sbml.org/sbml/level3/version1/dyn/version1",
    }
    // Arrays: one namespace, the one the specification's RelaxNG schema declares
    // (`RelaxNG/sbml-arrays/sbml-arrays.rng:15`) and the URL rule `arrays-10101` states. The package is
    // a draft ("Arrays Specification Version 0.3 alpha XX September 2015") and no document of the
    // compiled corpus binds it; the crate's tables are the draft's one appendix, whose 44 rule ids are
    // positions in a counter (`scripts/spec_coverage.py`).
    /// The accepted namespace URL set of the **Arrays** package.
    ///
    /// The package has one published version, so the set holds the one URL; the crate types the package,
    /// which is what makes a document that binds it a document whose package content is read rather than
    /// named by the `unmodelled-package` lint.
    ARRAYS_NAMESPACE_URLS = "arrays" {
        /// The namespace URL of the **Arrays** package (Version 1), the only published version.
        ///
        /// It is the `ns` attribute of the specification's RelaxNG schema
        /// (`RelaxNG/sbml-arrays/sbml-arrays.rng:15`, beside the `xmlns:arrays` binding on the line above;
        /// the schema's header says it "reflects Arrays Specification Version 0.3 alpha XX September 2015")
        /// and the URL rule `arrays-10101` states. No document of the compiled corpus binds it, and the
        /// repository ships one example (`RelaxNG/test-data/arrays/arrays-example1.xml`), which the crate's
        /// tests read from `test-inputs/arrays/`.
        ///
        /// The package is a draft: its appendix prints its rule ids from a counter rather than writing them
        /// down (see `scripts/spec_coverage.py`), and the crate's one check of a rule of the package outside
        /// the tables is the extension of core MathML rule 10202 with the two elements rule `arrays-10205`
        /// grants (`MATHML_PACKAGE_PERMITTED_ELEMENTS`).
        URL_PACKAGE_ARRAYS = "http://www.sbml.org/sbml/level3/version1/arrays/version1", L3V1, true
        /// The namespace of the **Arrays** package, as a `(prefix, url)` pair this crate writes names with.
        NS_ARRAYS,
        // The Level 3 Version 2 spelling of every URL above, which libSBML writes (see
        // `PackageVersion::canonical`).
        alias "http://www.sbml.org/sbml/level3/version2/arrays/version1", L3V2, of "http://www.sbml.org/sbml/level3/version1/arrays/version1",
    }
    // Multistate, Multicomponent and Multicompartment Species: one namespace, shared by the sixteen
    // released revisions of the specification (1.0.1 to 1.1.2), so one row.
    /// The accepted namespace URL set of the **Multistate, Multicomponent and Multicompartment
    /// Species** package.
    ///
    /// The package has one namespace, and the URL never changed while the specification went through
    /// the sixteen revisions of its own history: the drafts 1.0.1 to 1.0.7 (with the two minor document
    /// updates 1.0.5.1 and 1.0.6.1), the five candidates 1.1.rc1 to 1.1.rc5, and the releases 1.1.1 and
    /// 1.1.2 - the last of them, the document this crate cites as **Version 1 Release 2**. The released
    /// documents, the two RelaxNG schemas (`RelaxNG/sbml-multi/sbml-multi.rng:16` and its MathML
    /// companion `mml-multi.rng`) and every rule of the validation appendix state this one URL. 146
    /// documents of the compared corpus halves bind it, and every one of them is a Level 3 Version 1
    /// document.
    ///
    /// The content model this crate describes is the Version 1 Release 2 one, because the
    /// RelaxNG schema in this checkout reflects Version 1 Release 0.6 (April 2016) and is behind the
    /// released specification in two places the corpus follows: the schema has no
    /// `bindingSiteSpeciesType` element (the released Section 3.8.7 defines the class), and its
    /// `subListOfSpeciesFeatures` carries `relation` as an *optional* attribute
    /// (`RelaxNG/sbml-multi/sbml-multi.rng`) where rule `multi-21207` of the released specification
    /// makes it required (the change came in revision 1.1.rc5 of its history, which has no release
    /// label of its own).
    /// [`crate::multi`] states which document each element's shape was read from.
    MULTI_NAMESPACE_URLS = "multi" {
        /// The namespace URL of the **Multistate, Multicomponent and Multicompartment Species** package
        /// (`multi`), Version 1.
        URL_PACKAGE_MULTI = "http://www.sbml.org/sbml/level3/version1/multi/version1", L3V1, true
        /// The namespace of the **Multistate, Multicomponent and Multicompartment Species** package, as the
        /// `(prefix, url)` pair this crate writes names with.
        NS_MULTI,
        // The Level 3 Version 2 spelling of every URL above, which libSBML writes (see
        // `PackageVersion::canonical`).
        alias "http://www.sbml.org/sbml/level3/version2/multi/version1", L3V2, of "http://www.sbml.org/sbml/level3/version1/multi/version1",
    }
}

/// The published namespace URLs of the package whose conventional prefix is `prefix`, one per
/// published version.
///
/// The lookup is the *version-aware* one, and it is deliberately separate from the crate-internal
/// `namespace_of_prefix`: that function answers "which namespace does this prefix denote when the
/// crate writes a name", which has exactly one answer per prefix, while this one answers "which
/// URLs does this package publish", which has one answer per published version.
///
/// A document may also bind the **Level 3 Version 2 spelling** of a URL that a package publishes
/// against Level 3 Version 1 (`http://www.sbml.org/sbml/level3/version2/layout/version1` for
/// [`URL_PACKAGE_LAYOUT`]). No specification defines that URL - the packages are used unchanged,
/// under their Level 3 Version 1 URL, in a Level 3 Version 2 document - but libSBML builds a
/// package URL from the document's level and version, so documents written by libSBML-based tools
/// carry it. The crate reads such a URL as an *alias* of the published version it spells: the
/// content is read, typed and validated exactly as under the published URL, and a document the crate
/// writes to uses the published URL for the names it adds. The aliases are not listed here, because
/// this set is the published one; [`is_package_namespace_of`] and [`package_of_namespace_url`]
/// accept them.
///
/// Returns `None` for a prefix the crate does not publish a URL set for. The callers then treat the
/// single URL of the namespace they were given as the whole set, which is what they did before the
/// sets existed.
///
/// The URL sets are public API, so they are written out once here; the table that the *logic* reads
/// is `crate::constants::packages::PACKAGE_VERSIONS`, and the tests of that module fail when it and a
/// set differ in either direction. The namespace predicates of this module
/// ([`package_of_namespace_url`], [`is_package_namespace_of`], [`written_url_of`]) answer from the
/// table, so a missing entry costs a test failure rather than a dropped check.
pub fn package_urls_of(prefix: &str) -> Option<&'static [&'static str]> {
    PACKAGE_URL_SETS
        .iter()
        .find(|(it, _)| *it == prefix)
        .map(|(_, urls)| *urls)
}

/// The package whose accepted URL set contains `url`, as its conventional prefix.
///
/// This is the read-side counterpart of the crate-internal `namespace_of_prefix`: a document that
/// binds the namespace of *any* published version of a package, or the Level 3 Version 2 alias of
/// one (see [`package_urls_of`]), resolves to that package.
pub fn package_of_namespace_url(url: &str) -> Option<&'static str> {
    PACKAGE_VERSIONS
        .iter()
        .find(|it| it.url == url)
        .map(|it| it.prefix)
}

/// The published URL that `url` stands for: the URL itself for a published version and for any URL
/// that is not a package namespace, and the published version's URL for an alias (the Level 3
/// Version 2 spelling libSBML writes, see the alias rows of the table).
///
/// Every question about a *version* - whether the crate's tables describe it, whether its appendix
/// withdraws a rule, which fbc version a document binds - is asked about this URL, so a document
/// that binds an alias is validated exactly as one that binds the published URL. A read by expanded
/// name keeps the document's own URL ([`document_package_namespace_for`]), because that is the URL
/// the document's names are in.
pub(crate) fn canonical_package_url(url: &str) -> &str {
    PACKAGE_VERSIONS
        .iter()
        .find(|it| it.url == url)
        .map_or(url, |it| it.canonical)
}

/// Whether `url` is an accepted namespace URL of the package whose conventional prefix is `prefix`:
/// the URL of a published version, or the Level 3 Version 2 alias of one (see [`package_urls_of`]).
///
/// The answer comes from the table of published namespaces
/// (`crate::constants::packages::PACKAGE_VERSIONS`), so a package that grows a second version is a
/// row there and a code change nowhere. A prefix the crate knows no version of accepts nothing.
pub fn is_package_namespace_of(url: &str, prefix: &str) -> bool {
    PACKAGE_VERSIONS
        .iter()
        .any(|it| it.prefix == prefix && it.url == url)
}

/// The URL of the package `prefix` that the crate writes with, i.e. the URL of the *modelled*
/// version of the package in the table of published namespaces ([`NS_FBC`], [`NS_LAYOUT`],
/// [`NS_QUAL`], [`NS_COMP`]), and [`URL_SBML_CORE`] for the core namespace, which is not a package
/// and has no row of its own.
///
/// A write always uses this URL and the conventional prefix; the accepted sets above are for reading
/// a document somebody else wrote. The two questions are separate on purpose: an extension that
/// builds a new element of a package it does not model has to know which URL this crate writes for
/// that package, and it must not confuse it with the set of URLs a document may use.
pub fn written_url_of(prefix: &str) -> Option<&'static str> {
    if prefix.is_empty() {
        return Some(URL_SBML_CORE);
    }
    PACKAGE_VERSIONS
        .iter()
        .find(|it| it.prefix == prefix && it.modelled)
        .map(|it| it.url)
}

/// The URL of the HTML namespace.
pub const URL_HTML: &str = "http://www.w3.org/1999/xhtml";

/// The URL of the MathML namespace.
pub const URL_MATHML: &str = "http://www.w3.org/1998/Math/MathML";

/// The URL of the XML Schema instance namespace.
///
/// This is the namespace of the `xsi:type` attribute, which discriminates the variants of the
/// layout `curveSegment` element (`LineSegment` and `CubicBezier`) from one another. It is an XML
/// Schema namespace, not an SBML one, so it is written with the conventional `xsi` prefix and never
/// declares an SBML package.
pub const URL_XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// The URL of the "default" empty namespace.
pub const URL_EMPTY: &str = "";

/// The "core" SBML namespace. Default prefix for this namespace is empty.
pub const NS_SBML_CORE: Namespace = ("", URL_SBML_CORE);

/// Whether the document that owns `element` uses the package version whose *tables* this crate
/// holds, i.e. binds one of the namespace URLs of that package whose name the tables use.
///
/// A document that declares no version of the package at all counts as using the modelled one: the
/// callers have already established that the package is declared (through
/// [`declared_package_prefix`](crate::Sbml::declared_package_prefix), which accepts every published
/// version), and a package bound under a prefix other than the conventional one is still the
/// package.
///
/// The one caller is the typed-view gate of the type check (`type_check::namespace_is_live`), which
/// asks whether an attribute of the package may be required or typed as this crate's tables require
/// and type it. It is *not* the question "is the document bound by this rule": a package's value
/// rules reach every published version of the package except the rules the document's own version's
/// appendix leaves out, which is `crate::constants::packages::is_withdrawn`.
pub(crate) fn uses_modelled_package_version(
    xml_element: &crate::xml::XmlElement,
    namespace: crate::xml::Namespace,
) -> bool {
    let Some(prefix) = package_of_namespace_url(namespace.1) else {
        return true;
    };
    let Some(modelled) = written_url_of(prefix) else {
        return true;
    };
    canonical_package_url(
        document_package_namespace_for(xml_element.element(), (prefix, modelled)).1,
    ) == modelled
}

/// The HTML (XHTML) namespace, which an `annotation` or `notes` payload is written in. The crate
/// writes it in the default (empty) prefix.
pub const NS_HTML: Namespace = ("", URL_HTML);

/// The MathML namespace, which a formula is written in. The crate writes it in the default (empty)
/// prefix.
pub const NS_MATHML: Namespace = ("", URL_MATHML);

/// The XML Schema instance namespace, whose `xsi:type` attribute discriminates the variants of the
/// layout `curveSegment` element.
pub const NS_XSI: Namespace = ("xsi", URL_XSI);

/// The empty namespace: the namespace of a name in a document that declares none. Its prefix and
/// its URL are both empty.
pub const NS_EMPTY: Namespace = ("", URL_EMPTY);

/// The URL of the RDF namespace: the vocabulary of the `rdf:RDF` / `rdf:Description` /
/// `rdf:Bag` / `rdf:li` structure an MIRIAM annotation is written in
/// ([`crate::annotations`] reads and writes it).
pub const URL_RDF: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#";

/// The RDF namespace, as the `(prefix, url)` pair this crate writes new RDF names with.
pub const NS_RDF: Namespace = ("rdf", URL_RDF);

/// The URL of the BioModels biology qualifiers namespace: the `bqbiol:` qualifiers
/// (`is`, `isVersionOf`, `isDescribedBy`, ...) that relate an object to a biological entity.
pub const URL_BQBIOL: &str = "http://biomodels.net/biology-qualifiers/";

/// The BioModels biology qualifiers namespace, as the `(prefix, url)` pair this crate writes
/// new `bqbiol:` qualifier elements with.
pub const NS_BQBIOL: Namespace = ("bqbiol", URL_BQBIOL);

/// The URL of the BioModels model qualifiers namespace: the `bqmodel:` qualifiers
/// (`is`, `isDescribedBy`, `isDerivedFrom`, ...) that relate an object to a model.
pub const URL_BQMODEL: &str = "http://biomodels.net/model-qualifiers/";

/// The BioModels model qualifiers namespace, as the `(prefix, url)` pair this crate writes
/// new `bqmodel:` qualifier elements with.
pub const NS_BQMODEL: Namespace = ("bqmodel", URL_BQMODEL);

/// The URL of the Dublin Core elements namespace, whose `dc:` qualifiers (for example
/// `dc:source`, `dc:title`) occur in MIRIAM-style annotations alongside the BioModels ones.
pub const URL_DUBLIN_CORE: &str = "http://purl.org/dc/elements/1.1/";

/// The Dublin Core elements namespace, as the `(prefix, url)` pair this crate writes new
/// `dc:` qualifier elements with.
pub const NS_DUBLIN_CORE: Namespace = ("dc", URL_DUBLIN_CORE);

/// Convert a `(prefix, url)` namespace pair into the `xml_dom` representation used by the
/// underlying document.
///
/// The empty namespace (empty URL) has no `xml_dom` counterpart, because `xml_dom` represents
/// "no namespace" as `None`; this function returns `None` for it as well.
///
/// # Panics
///
/// Panics if a non-empty `url`/`prefix` pair is not a valid XML namespace. All constant
/// namespaces used by this crate are valid, so this cannot happen for the values defined here.
pub(crate) fn to_xml_namespace(namespace: Namespace) -> Option<biodivine_lib_xml_dom::Namespace> {
    if namespace.1.is_empty() {
        return None;
    }
    let result = if namespace.0.is_empty() {
        biodivine_lib_xml_dom::Namespace::without_prefix(namespace.1)
    } else {
        biodivine_lib_xml_dom::Namespace::prefixed(namespace.1, namespace.0)
    };
    Some(result.expect("Constant SBML namespaces are valid XML namespaces."))
}

/// Build the expanded name of an element or attribute from a `(prefix, url)` namespace pair
/// and a local `name`.
///
/// A namespace with an empty URL produces a name without a namespace.
pub(crate) fn qualified_name(
    namespace: Namespace,
    name: &str,
) -> Result<biodivine_lib_xml_dom::QualifiedName, String> {
    match to_xml_namespace(namespace) {
        None => biodivine_lib_xml_dom::QualifiedName::without_namespace(name),
        Some(namespace) => biodivine_lib_xml_dom::QualifiedName::with_namespace(name, &namespace),
    }
    .map_err(|it| it.to_string())
}

/// The `(prefix, local)` halves of a `prefix:local` name, with an empty prefix for a local name.
///
/// The rule tables name a package element or attribute as `prefix:local` (for example `fbc:strict`),
/// and this is how such a name is taken apart before its halves are looked up.
pub(crate) fn separate_prefix_name(name: &str) -> (&str, &str) {
    match name.split_once(':') {
        Some((prefix, local)) => (prefix, local),
        None => ("", name),
    }
}

/// Whether a namespace URL is a *well-formed* SBML namespace: the core namespace of a level and
/// version, a package namespace of a Level 3 package (`.../level3/versionN/<package>/versionM`), or
/// one of the published document roots.
///
/// The distinction matters for rule 10102, which is about an element or attribute "in an SBML
/// namespace" that no specification defines: a URL under the SBML tree that is *not* shaped like a
/// namespace of the standard (for example `http://www.sbml.org/sbml/version1`, which the corpus
/// uses) is exactly that case, while a package namespace whose content this crate holds no tables
/// for (spatial, or a published version of a package it does model that is not the modelled one,
/// such as FBC Version 3) is a namespace of the standard all the same, and what it may contain is
/// that package's business, not an error.
pub(crate) fn is_well_formed_sbml_namespace(url: &str) -> bool {
    if SBML_ROOT_NAMESPACES.contains(&url) || KNOWN_NAMESPACES.iter().any(|it| it.1 == url) {
        return true;
    }
    // `http://www.sbml.org/sbml/level<level>/version<version>/core` for the core namespace, and
    // `http://www.sbml.org/sbml/level<level>/version<version>/<package>/version<version>` for a
    // package namespace. The crate does not model every package, but a URL of this shape is a
    // namespace of the standard all the same, and what it may contain is that package's business.
    let Some(rest) = url.strip_prefix("http://www.sbml.org/sbml/level") else {
        return false;
    };
    let mut segments = rest.split('/');
    let (Some(level), Some(version)) = (segments.next(), segments.next()) else {
        return false;
    };
    if level.is_empty() || !version.starts_with("version") || version.len() == "version".len() {
        return false;
    }
    match segments.next() {
        Some("core") => segments.next().is_none(),
        Some(package) if !package.is_empty() => {
            let Some(package_version) = segments.next() else {
                return false;
            };
            package_version.starts_with("version")
                && package_version.len() > "version".len()
                && segments.next().is_none()
        }
        _ => false,
    }
}

/// The URL of the UncertML vocabulary, the payload of the Distributions package.
///
/// The RelaxNG schema of the package leaves the content of a `drawFromDistribution` and of the
/// `uncertainty` child of `SBase` open to this vocabulary
/// (`RelaxNG/sbml-distrib/sbml-distrib.rng`, the `distribution.datatype` definition): any element of
/// the namespace, at any depth, with any attributes. No SBML specification constrains that content,
/// so the crate preserves it as raw XML and does not type it ([`crate::distrib`] states why).
pub const URL_UNCERTML: &str = "http://www.uncertml.org/3.0";

/// Whether a namespace URL belongs to something that is not an SBML namespace at all, and whose
/// content is therefore outside the scope of rule 10102: the XML Schema instance namespace, the
/// XHTML namespace, MathML and RDF (the three namespaces an `annotation` or `notes` payload uses),
/// and the UncertML vocabulary the Distributions package leaves its payload to
/// ([`URL_UNCERTML`]).
///
/// The rule forbids "undefined elements or attributes **in the SBML Level 3 Core namespace or in a
/// SBML Level 3 package namespace**", so an element of a payload vocabulary is outside it wherever
/// it appears: what a package permits in a payload is that package's business, and a package that
/// states no payload leaves its content to nobody.
pub(crate) fn is_foreign_namespace(url: &str) -> bool {
    [URL_XSI, URL_HTML, URL_MATHML, URL_UNCERTML].contains(&url)
        || url.starts_with("http://www.w3.org/1999/02/22-rdf-syntax-ns")
}

/// The namespaces this crate knows about, i.e. the SBML core namespace and the namespaces of the
/// SBML packages with support in this crate.
///
/// The table is keyed by a namespace's *conventional prefix*, one namespace per prefix, and
/// [`namespace_of_prefix`] relies on that: it answers "what does this prefix denote when the crate
/// writes a name", which has exactly one answer. The URLs a package *accepts* on the read path are a
/// different question with one answer per published version, and they live in the URL sets above
/// ([`FBC_NAMESPACE_URLS`], ...), reached through [`package_urls_of`] and
/// [`package_of_namespace_url`]. A package version therefore does not take a second entry here; it
/// takes one in the URL set of its package.
pub(crate) const KNOWN_NAMESPACES: [Namespace; 11] = [
    NS_SBML_CORE,
    NS_LAYOUT,
    NS_QUAL,
    NS_FBC,
    NS_COMP,
    NS_GROUPS,
    NS_REQ,
    NS_MULTI,
    NS_DISTRIB,
    NS_DYN,
    NS_ARRAYS,
];

/// The conventional prefixes of the SBML *packages* this crate types, in alphabetical order.
///
/// This is [KNOWN_NAMESPACES] without the core namespace: exactly the packages for which the crate
/// has wrapper types and element tables. It is what a report that has to name "the packages this
/// library models" reads, so the list cannot disagree with the table the rest of the crate uses.
/// The order is sorted rather than the table's, so that a message which lists the packages reads
/// the same whoever adds the next package.
pub(crate) fn modelled_package_prefixes() -> Vec<&'static str> {
    let mut prefixes = KNOWN_NAMESPACES
        .iter()
        .map(|namespace| namespace.0)
        .filter(|prefix| !prefix.is_empty())
        .collect::<Vec<_>>();
    prefixes.sort_unstable();
    prefixes
}

/// The namespace whose conventional prefix is `prefix`.
///
/// The static rule tables name elements and attributes with a `prefix:local` string (for example
/// `fbc:strict`), and the validation code needs the namespace that such a prefix denotes. The
/// lookup is derived from [KNOWN_NAMESPACES], so a namespace and its conventional prefix cannot
/// drift apart.
///
/// The table is keyed by the conventional prefix of a namespace, one namespace per prefix, and
/// `NS_FBC` denotes the `version2` URL of the FBC package - the one this crate *writes*. A
/// document may bind another published version of the same package (see [`FBC_NAMESPACE_URLS`]); the
/// read path resolves that through [`package_urls_of`], not through this function, because one
/// prefix cannot denote two URLs here.
///
/// # Panics
///
/// Panics for a prefix that is not the conventional prefix of one of the namespaces in
/// [KNOWN_NAMESPACES]. The tables that reach this function use no other prefixes.
pub(crate) fn namespace_of_prefix(prefix: &str) -> Namespace {
    KNOWN_NAMESPACES
        .iter()
        .copied()
        .find(|it| it.0 == prefix)
        .unwrap_or_else(|| panic!("Unknown SBML namespace prefix `{prefix}`."))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every element name the crate's tables mention, including the names of the rows themselves.
    ///
    /// A name is either a local name (a core element or attribute) or `prefix:local` (one of a
    /// package), which is what [`belongs_to`] reads it for.
    ///
    /// The tables are keyed by the local name of an element and hold the *names* they permit, which
    /// is why a row that belongs to a package is recognisable by the `prefix:` its entries carry.
    /// This collects every name the six element tables hold, so the test can ask whether a
    /// namespace has anything behind it at all.
    fn mentioned_names() -> Vec<&'static str> {
        use crate::constants::element::{
            ALLOWED_ATTRIBUTES, ALLOWED_CHILDREN, ATTRIBUTE_TYPES, REQUIRED_ATTRIBUTES,
            REQUIRED_CHILDREN, UNIQUE_CHILDREN,
        };

        let mut names = Vec::new();
        for (_element, attributes) in ALLOWED_ATTRIBUTES.entries() {
            names.extend(attributes.iter().copied());
        }
        for (element, attributes) in ATTRIBUTE_TYPES.entries() {
            names.push(element);
            names.extend(attributes.iter().map(|(name, _type)| *name));
        }
        for (element, attributes) in REQUIRED_ATTRIBUTES.entries() {
            names.push(element);
            names.extend(attributes.iter().copied());
        }
        names.extend(ALLOWED_ATTRIBUTES.keys().copied());
        names.extend(REQUIRED_ATTRIBUTES.keys().copied());
        for table in [ALLOWED_CHILDREN, REQUIRED_CHILDREN, UNIQUE_CHILDREN] {
            for (element, children) in table.entries() {
                names.push(element);
                names.extend(children.iter().copied());
            }
        }
        names
    }

    /// Whether `name` belongs to `namespace`, i.e. whether it carries that namespace's prefix.
    ///
    /// A core name is written without a prefix, so the empty namespace owns exactly the unprefixed
    /// names; a package name is written `prefix:local`.
    fn belongs_to(namespace: Namespace, name: &str) -> bool {
        match name.split_once(':') {
            Some((prefix, _local)) => !namespace.0.is_empty() && prefix == namespace.0,
            None => namespace.0.is_empty(),
        }
    }

    /// Every namespace in [KNOWN_NAMESPACES] has rows behind it, and the rows of the crate's tables
    /// name no namespace that is not registered.
    ///
    /// Registering a namespace is the first half of adding a package and the half no other gate
    /// checks: nothing in `scripts/verify.sh` compares the namespace table against the element
    /// tables, so a namespace added to [KNOWN_NAMESPACES] with nothing behind it would pass every
    /// gate, and what it would break at run time is the typed view of a document, not a check. The
    /// test therefore states the invariant in the direction that fails loudly: a namespace the
    /// crate says it knows must have at least one element-table row or package-rule row that uses
    /// it.
    ///
    /// The other direction is here too, because it is the same invariant read backwards: a row of
    /// the tables that names a package prefix which is not a registered namespace describes an
    /// element the crate cannot resolve a namespace for, and `namespace_of_prefix` would panic on
    /// it. The tests of `constants::element` pin the rows of the tables it holds;
    /// this one pins the table of namespaces against them.
    #[test]
    fn every_registered_namespace_has_rows_behind_it() {
        use crate::constants::element::PACKAGE_ATTRIBUTE_RULES;

        let names = mentioned_names();
        // The namespaces and prefixes of the tables, as a set, so that a stale row is reported once.
        for namespace in KNOWN_NAMESPACES {
            let rows = names.iter().filter(|it| belongs_to(namespace, it)).count()
                + PACKAGE_ATTRIBUTE_RULES
                    .iter()
                    .filter(|it| it.package == namespace)
                    .count();
            assert!(
                rows > 0,
                "The namespace {namespace:?} is registered but no element-table row or \
                 package-rule row is behind it."
            );
        }

        // A package prefix in the tables is a registered namespace, and the namespace's URL is the
        // one the crate writes with.
        for name in names {
            let Some((prefix, _local)) = name.split_once(':') else {
                continue;
            };
            if prefix == "xsi" {
                // The `xsi:type` attribute is an XML Schema name, not an SBML namespace, and it is
                // deliberately not in the table.
                continue;
            }
            let Some(namespace) = KNOWN_NAMESPACES.iter().copied().find(|it| it.0 == prefix) else {
                panic!(
                    "The name {name} is written with the prefix {prefix}, which is not a \
                     registered namespace."
                );
            };
            assert_eq!(
                written_url_of(prefix),
                Some(namespace.1),
                "The name {name} is written with a prefix whose namespace has no written URL."
            );
        }
        for rule in PACKAGE_ATTRIBUTE_RULES {
            assert_eq!(
                namespace_of_prefix(rule.package.0),
                rule.package,
                "The row for {} names a namespace its prefix does not denote.",
                rule.id
            );
        }

        // No two entries may share a prefix or a URL: `namespace_of_prefix` and
        // `written_url_of` both key on the prefix, and `is_package_namespace_of` on the URL.
        for (index, namespace) in KNOWN_NAMESPACES.iter().enumerate() {
            for other in KNOWN_NAMESPACES.iter().skip(index + 1) {
                assert_ne!(namespace.0, other.0, "Two namespaces share a prefix.");
                assert_ne!(namespace.1, other.1, "Two namespaces share a URL.");
            }
        }
    }

    #[test]
    fn every_published_package_version_has_its_url_in_the_set_of_its_package() {
        // One assertion per published version, so a set cannot lose an entry silently. The version
        // numbers are part of the assertion: a URL that does not name the version it is filed under
        // is a typo, not a smaller set.
        assert!(
            FBC_NAMESPACE_URLS.contains(&"http://www.sbml.org/sbml/level3/version1/fbc/version1")
        );
        assert!(FBC_NAMESPACE_URLS.contains(&URL_PACKAGE_FBC));
        assert_eq!(
            FBC_NAMESPACE_URLS
                .iter()
                .filter(|url| url.ends_with("fbc/version3"))
                .count(),
            1
        );
        assert!(LAYOUT_NAMESPACE_URLS.contains(&URL_PACKAGE_LAYOUT));
        assert!(QUAL_NAMESPACE_URLS.contains(&URL_PACKAGE_QUAL));
        assert!(
            COMP_NAMESPACE_URLS.contains(&"http://www.sbml.org/sbml/level3/version1/comp/version1")
        );
        // The Version 2 URL of COMP ends in `comp/version2`: the package version is what the last
        // segment names, not the core version. This entry is the one the corpus cannot pin (no
        // document binds it), so its own assertion is the whole evidence.
        assert!(
            COMP_NAMESPACE_URLS.contains(&"http://www.sbml.org/sbml/level3/version2/comp/version2")
        );
        assert_eq!(COMP_NAMESPACE_URLS.len(), 2);
        // Groups and Required Elements publish one version each, so their sets are exactly the URL
        // the crate writes with. Neither has a second published version: the
        // `groups/version2` namespace that one figure of the Groups specification binds is a draft
        // of an unpublished version, and no corpus document binds it.
        assert_eq!(GROUPS_NAMESPACE_URLS, &[URL_PACKAGE_GROUPS]);
        assert_eq!(REQ_NAMESPACE_URLS, &[URL_PACKAGE_REQ]);
    }

    #[test]
    fn the_url_sets_are_the_documented_sets_and_nothing_else() {
        // Exact membership, both directions: a set that grew an entry nobody documented would fail
        // here, and so would one that lost an entry.
        assert_eq!(
            FBC_NAMESPACE_URLS,
            &[
                "http://www.sbml.org/sbml/level3/version1/fbc/version1",
                "http://www.sbml.org/sbml/level3/version1/fbc/version2",
                "http://www.sbml.org/sbml/level3/version1/fbc/version3",
            ]
        );
        assert_eq!(LAYOUT_NAMESPACE_URLS, &[URL_PACKAGE_LAYOUT]);
        assert_eq!(QUAL_NAMESPACE_URLS, &[URL_PACKAGE_QUAL]);
        assert_eq!(COMP_NAMESPACE_URLS.len(), 2);
        assert_eq!(GROUPS_NAMESPACE_URLS, &[URL_PACKAGE_GROUPS]);
        assert_eq!(REQ_NAMESPACE_URLS, &[URL_PACKAGE_REQ]);
        // Every URL of a set resolves back to the package that owns it, and no URL of another
        // package or of another namespace does.
        for (prefix, urls) in [
            ("fbc", FBC_NAMESPACE_URLS),
            ("layout", LAYOUT_NAMESPACE_URLS),
            ("qual", QUAL_NAMESPACE_URLS),
            ("comp", COMP_NAMESPACE_URLS),
            ("groups", GROUPS_NAMESPACE_URLS),
            ("req", REQ_NAMESPACE_URLS),
        ] {
            for url in urls {
                assert_eq!(package_of_namespace_url(url), Some(prefix), "{url}");
                assert!(is_package_namespace_of(url, prefix), "{url}");
            }
            assert_eq!(package_urls_of(prefix), Some(urls));
        }
        assert_eq!(package_of_namespace_url(URL_SBML_CORE), None);
        assert_eq!(package_of_namespace_url(URL_MATHML), None);
        // A package the crate models is not a package of *another* package's set.
        assert!(!is_package_namespace_of(URL_PACKAGE_FBC, "layout"));
        assert!(!is_package_namespace_of(URL_PACKAGE_LAYOUT, "fbc"));
    }

    #[test]
    fn the_package_version_a_document_binds_does_not_change_the_namespace_the_crate_writes() {
        // The two questions this module answers are separate: `NS_FBC` is the version the crate
        // writes with, and it is the second entry of the accepted set (a data change would move both
        // together); the read path accepts all three.
        assert_eq!(namespace_of_prefix("fbc"), NS_FBC);
        assert_eq!(written_url_of("fbc"), Some(URL_PACKAGE_FBC));
        assert_eq!(FBC_NAMESPACE_URLS[1], URL_PACKAGE_FBC);
        assert_eq!(written_url_of("layout"), Some(URL_PACKAGE_LAYOUT));
        assert_eq!(written_url_of("qual"), Some(URL_PACKAGE_QUAL));
        // comp writes its Version 1 URL, which is the first entry of its accepted set (the second
        // entry is the Version 2 URL, which no document of the corpus binds and the crate never
        // writes).
        assert_eq!(written_url_of("comp"), Some(URL_PACKAGE_COMP));
        assert_eq!(NS_COMP, ("comp", URL_PACKAGE_COMP));
        assert_eq!(COMP_NAMESPACE_URLS[0], URL_PACKAGE_COMP);
        // Groups and Required Elements have one namespace each, so the written URL is the only
        // entry of their sets.
        assert_eq!(written_url_of("groups"), Some(URL_PACKAGE_GROUPS));
        assert_eq!(NS_GROUPS, ("groups", URL_PACKAGE_GROUPS));
        assert_eq!(written_url_of("req"), Some(URL_PACKAGE_REQ));
        assert_eq!(NS_REQ, ("req", URL_PACKAGE_REQ));
        // A package the crate describes no content model for has no written representation.
        assert_eq!(written_url_of("spatial"), None);
        assert_eq!(package_urls_of("spatial"), None);
    }

    #[test]
    fn the_document_namespace_of_a_package_follows_the_document_and_keeps_other_ones() {
        // A document that binds FBC Version 1: the read path resolves the package to the URL the
        // document uses, so a lookup by expanded name finds the attribute where the document put it.
        let document = biodivine_lib_xml_dom::Document::parse_string(&format!(
            r#"<sbml xmlns="{URL_SBML_CORE}" xmlns:fbc="{}" fbc:required="false" level="3"
                    version="1"/>"#,
            FBC_NAMESPACE_URLS[0]
        ))
        .expect("The test document is well formed.");
        let root = document.root().expect("The document has a root element.");
        assert_eq!(
            document_package_namespace_for(&root, NS_FBC),
            ("fbc", FBC_NAMESPACE_URLS[0])
        );

        // A document that binds the package under a prefix of its own: the URL is what a read
        // compares, so the resolution still finds it.
        let document = biodivine_lib_xml_dom::Document::parse_string(&format!(
            r#"<sbml xmlns="{URL_SBML_CORE}" xmlns:flux="{}" flux:required="false" level="3"
                    version="1"/>"#,
            FBC_NAMESPACE_URLS[0]
        ))
        .expect("The test document is well formed.");
        let root = document.root().expect("The document has a root element.");
        assert_eq!(
            document_package_namespace_for(&root, NS_FBC),
            ("fbc", FBC_NAMESPACE_URLS[0])
        );

        // A namespace that names no package the crate publishes a URL set for is returned
        // unchanged: the function cannot lose a core, MathML or foreign namespace.
        for namespace in [NS_SBML_CORE, NS_MATHML, NS_XSI, NS_EMPTY] {
            assert_eq!(document_package_namespace_for(&root, namespace), namespace);
        }
    }

    /// A layout document in the shape the issue reported: the root binds the package under
    /// `root_url`, and the layout list binds it again under `list_url` (`None` keeps the root's).
    /// The general glyph names `reference`.
    fn layout_document(root_url: &str, list_url: Option<&str>, reference: &str) -> String {
        let list_binding = list_url
            .map(|url| format!(r#" xmlns:layout="{url}""#))
            .unwrap_or_default();
        format!(
            r#"<sbml xmlns="{URL_SBML_CORE}" level="3" version="2"
                     xmlns:layout="{root_url}" layout:required="false">
                 <model id="m">
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <layout:listOfLayouts{list_binding}>
                     <layout:layout layout:id="l">
                       <layout:dimensions layout:width="10" layout:height="10"/>
                       <layout:listOfAdditionalGraphicalObjects>
                         <layout:generalGlyph layout:id="g" layout:reference="{reference}">
                           <layout:boundingBox>
                             <layout:position layout:x="0" layout:y="0"/>
                             <layout:dimensions layout:width="1" layout:height="1"/>
                           </layout:boundingBox>
                         </layout:generalGlyph>
                       </layout:listOfAdditionalGraphicalObjects>
                     </layout:layout>
                   </layout:listOfLayouts>
                 </model>
               </sbml>"#
        )
    }

    /// A document that binds the Level 3 Version 2 alias of a package URL (the spelling libSBML
    /// writes) is read and validated exactly as one that binds the published URL, alone or mixed
    /// with the published URL on a nested element (the shape of the document behind the report).
    #[test]
    fn a_document_that_binds_an_alias_is_read_and_validated_like_the_published_url() {
        use crate::xml::OptionalXmlChild;
        let alias = "http://www.sbml.org/sbml/level3/version2/layout/version1";
        let shapes = [
            (URL_PACKAGE_LAYOUT, None),
            (alias, None),
            (alias, Some(URL_PACKAGE_LAYOUT)),
            (URL_PACKAGE_LAYOUT, Some(alias)),
        ];
        for (root, list) in shapes {
            let shape = format!("root {root}, list {list:?}");
            let rules_for = |reference: &str| {
                let document =
                    crate::Sbml::read_str(&layout_document(root, list, reference)).unwrap();
                let model = document.model().get().unwrap();
                assert_eq!(
                    model.layouts().get().map(|it| it.len()),
                    Some(1),
                    "{shape}: the layout is read"
                );
                document
                    .validate()
                    .unwrap()
                    .into_iter()
                    .map(|it| it.rule().to_string())
                    .collect::<Vec<_>>()
            };
            assert_eq!(rules_for("c"), Vec::<String>::new(), "{shape}");
            assert_eq!(rules_for("missing"), vec!["layout-20808"], "{shape}");
        }
    }

    /// Adding package content to a document that binds the alias keeps the document's binding: the
    /// prefix is not rebound, so the `required` attribute stays one attribute and the written
    /// document reads back with the new content in it.
    #[test]
    fn an_edit_of_a_document_that_binds_an_alias_keeps_its_binding() {
        use crate::layout::Layout;
        use crate::xml::{OptionalXmlChild, RequiredXmlProperty, XmlChildDefault, XmlWrapper};
        let alias = "http://www.sbml.org/sbml/level3/version2/layout/version1";
        let document = crate::Sbml::read_str(&format!(
            r#"<sbml xmlns="{URL_SBML_CORE}" level="3" version="2"
                     xmlns:layout="{alias}" layout:required="false"><model id="m"/></sbml>"#
        ))
        .unwrap();
        let model = document.model().get().unwrap();
        let layouts = model.layouts().get_or_create();
        layouts.push(Layout::new_empty(model.xml_element().document()));
        layouts
            .get(0)
            .id()
            .set(&crate::core::SId::try_from("l").unwrap());

        let written = document.to_xml_string().unwrap();
        assert_eq!(written.matches("layout:required").count(), 1, "{written}");
        let root = written.lines().next().unwrap();
        assert!(
            root.contains(&format!(r#"xmlns:layout="{alias}""#)),
            "{written}"
        );
        let read = crate::Sbml::read_str(&written).unwrap();
        let layouts = read.model().get().unwrap().layouts().get().unwrap();
        assert_eq!(layouts.get(0).id().get().as_str(), "l");
    }

    /// The same holds for a document that binds the package under another prefix, in either
    /// spelling: the conventional prefix is bound to the URL the document uses, so the output has
    /// one binding URL and one `required` attribute for the package, and its value survives.
    #[test]
    fn an_edit_of_a_document_that_binds_the_package_under_another_prefix_keeps_one_required() {
        use crate::layout::Layout;
        use crate::xml::{OptionalXmlChild, RequiredXmlProperty, XmlChildDefault, XmlWrapper};
        let alias = "http://www.sbml.org/sbml/level3/version2/layout/version1";
        for url in [alias, URL_PACKAGE_LAYOUT] {
            for required in ["false", "true"] {
                let document = crate::Sbml::read_str(&format!(
                    r#"<sbml xmlns="{URL_SBML_CORE}" level="3" version="2"
                             xmlns:l="{url}" l:required="{required}"><model id="m"/></sbml>"#
                ))
                .unwrap();
                let model = document.model().get().unwrap();
                let layouts = model.layouts().get_or_create();
                layouts.push(Layout::new_empty(model.xml_element().document()));
                layouts
                    .get(0)
                    .id()
                    .set(&crate::core::SId::try_from("l1").unwrap());

                let written = document.to_xml_string().unwrap();
                // The start tag of `<sbml>`: the document is written on one line.
                let root = written.split("<model").next().unwrap();
                assert_eq!(root.matches(":required=").count(), 1, "{written}");
                assert!(
                    root.contains(&format!(r#":required="{required}""#)),
                    "{written}"
                );
                // Every binding of the package on the root names the document's own URL. (A new
                // object is built detached, in the published URL, and keeps it below the root;
                // that is the mixed shape `the_mixed_fixture_reads_its_qual_lists` reads.)
                let other = if url == alias {
                    URL_PACKAGE_LAYOUT
                } else {
                    alias
                };
                assert!(!root.contains(other), "{written}");
                assert!(
                    root.contains(&format!(r#"xmlns:layout="{url}""#)),
                    "{written}"
                );

                let read = crate::Sbml::read_str(&written).unwrap();
                let layouts = read.model().get().unwrap().layouts().get().unwrap();
                assert_eq!(layouts.get(0).id().get().as_str(), "l1");
            }
        }
    }

    /// The fixture the crate reads most binds the qual alias on its root and the published URL on
    /// the two lists it contains; both lists are read.
    #[test]
    fn the_mixed_fixture_reads_its_qual_lists() {
        use crate::xml::OptionalXmlChild;
        let document = crate::Sbml::read_path("test-inputs/model.sbml").unwrap();
        let model = document.model().get().unwrap();
        assert!(model.qual_species().get().is_some_and(|it| !it.is_empty()));
        assert!(model.transitions().get().is_some_and(|it| !it.is_empty()));
    }

    /// A reference that spells the package URL one way resolves to an object that spells it the
    /// other way: the gene product is written under the FBC alias the root binds, and the reference
    /// to it rebinds the published URL. Neither reading is the dangling reference of `fbc-20908`.
    #[test]
    fn a_reference_across_an_alias_and_its_published_url_resolves() {
        let alias = "http://www.sbml.org/sbml/level3/version2/fbc/version2";
        for (root, reference) in [(alias, URL_PACKAGE_FBC), (URL_PACKAGE_FBC, alias)] {
            let document = format!(
                r#"<sbml xmlns="{URL_SBML_CORE}" level="3" version="2"
                         xmlns:fbc="{root}" fbc:required="false">
                     <model id="m" fbc:strict="false">
                       <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                       <listOfReactions>
                         <reaction id="r" reversible="false">
                           <fbc:geneProductAssociation>
                             <fbc:geneProductRef xmlns:fbc="{reference}" fbc:geneProduct="g"/>
                           </fbc:geneProductAssociation>
                         </reaction>
                       </listOfReactions>
                       <fbc:listOfGeneProducts>
                         <fbc:geneProduct fbc:id="g" fbc:label="g"/>
                       </fbc:listOfGeneProducts>
                     </model>
                   </sbml>"#
            );
            let document = crate::Sbml::read_str(&document).unwrap();
            let rules: Vec<String> = document
                .validate()
                .unwrap()
                .into_iter()
                .map(|issue| issue.rule().to_string())
                .collect();
            assert!(
                !rules.iter().any(|it| it == "fbc-20908"),
                "{root}: {rules:?}"
            );
        }
    }
}
