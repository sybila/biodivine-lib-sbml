//! The runtime checks of the bindings: the module this crate registers against the contract the
//! generator states.
//!
//! `BINDINGS.md` keeps the decisions about the Rust-to-Python mapping - the classification rules
//! and the explicit exceptions - and `scripts/public_surface.py --report` prints the per-item
//! table on demand. A generated contract can still be broken at *runtime*: the module can name a
//! member the contract does not describe, or the contract can name a member the module does not
//! have. These tests build the very module the aggregate extension builds and check exactly that,
//! in both directions:
//!
//!  * `every_bound_name_resolves`: every Python name an explicit-exception row of `BINDINGS.md`
//!    or [`HAND_WRITTEN`] names, and every name `__sbml_manifest__` declares (the classes and
//!    members the wrappers emit for them), exists in the module;
//!  * `every_module_name_is_in_the_manifest_or_a_declared_family`: every name of the module is
//!    accounted for - it is in `__sbml_manifest__`, or a derived `create_*` companion of a
//!    manifest child/list accessor, or hand-written ([`HAND_WRITTEN`], [`HAND_WRITTEN_CLASSES`],
//!    [`MODULE_NAMES`]), or a member of a declared Python-only family ([`MATH_NODE_KINDS`]).
//!
//! The hand-written surface is declared as classes rather than member by member: a member of a
//! declared class belongs to its declaration, so what the declaration catches is a class appearing
//! or vanishing and a module name nobody declared. The generated surface - where a generator can
//! get things wrong at runtime - is checked name by name, through `__sbml_manifest__` and the
//! companions derived from it.

use std::collections::{BTreeMap, BTreeSet};

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyModule, PyType};

/// Hand-written members of the wrapper layer that no library item corresponds to. The classes
/// they hang from are declared in [`HAND_WRITTEN_CLASSES`].
const HAND_WRITTEN: &[(&str, &str)] = &[
    ("SbmlList.append", "appends an item through the list view"),
    (
        "SbmlList.insert",
        "inserts at an index, with Python's negative-index semantics",
    ),
    (
        "SbmlList.pop",
        "removes and returns an item, with Python's negative-index semantics",
    ),
    ("SbmlList.clear", "removes every item"),
    (
        "SbmlList.item_type",
        "the class of the items the list holds",
    ),
    ("SbmlList.element", "the XML element the list wraps"),
    (
        "RuleKind.is_spec_rule",
        "whether the rule comes from the specification rather than from this library",
    ),
];

/// The hand-written classes of the wrapper layer: every class no generator emits, with the reason
/// the layer has it. The census accounts for the class and for every member the class defines;
/// what the declaration catches is a class appearing or vanishing.
const HAND_WRITTEN_CLASSES: &[(&str, &str)] = &[
    (
        "Sbml",
        "the document handle: reading, writing, level and version, the model child, the \
              package predicates and validation",
    ),
    (
        "SbmlIssue",
        "one validation report: the rule, its severity, the element it is about",
    ),
    (
        "RuleKind",
        "the kind of a validation rule: specification rule or library lint",
    ),
    ("SbmlIssueSeverity", "the severity of a validation report"),
    ("RuleDescriptor", "the data of one injected rule"),
    ("RuleSet", "the set of rules a document validates against"),
    (
        "RuleCategory",
        "the category of a validation rule: validity, consistency, modeling practice or diagnostic",
    ),
    (
        "ValidationProfile",
        "the rule selection a validation run reports: complete, recommended or validity, narrowed \
         by category and rule settings",
    ),
    (
        "SbmlList",
        "the list class every list-valued accessor returns",
    ),
    (
        "SbmlUnits",
        "the `unit` attribute of a parameter, as a value",
    ),
    ("Math", "a formula: the typed MathML tree of one element"),
    ("MathNode", "a node of a formula: a typed MathML element"),
    ("MathNodeKind", "the kind of a MathML element, as a value"),
    ("MathOperator", "the operators of MathML, as values"),
    ("MathConstant", "the constants of MathML, as values"),
    ("MathSymbol", "the symbols of MathML, as values"),
    ("MathArity", "the arity of an operator, as a value"),
    ("CnType", "the type of a MathML `cn`, as a value"),
    ("XsiType", "the geometry type of a layout glyph, as a value"),
    (
        "Role",
        "the role of a participant in a reaction, as a value",
    ),
    (
        "BaseUnit",
        "the SI base units of a unit definition, as values",
    ),
    (
        "BindingStatus",
        "the binding status of a multi-species, as a value",
    ),
    (
        "Relation",
        "the relation of a multi-species comparison, as a value",
    ),
    (
        "RepresentationType",
        "the representation type of a group, as a value",
    ),
    ("GroupKind", "the kind of a group, as a value"),
    (
        "FbcType",
        "the type of an FBC objective or parameter, as a value",
    ),
    ("Sign", "the sign of a qualitative change, as a value"),
    (
        "TransitionInputEffect",
        "the effect of a transition on its input species, as a value",
    ),
    (
        "TransitionOutputEffect",
        "the effect of a transition on its output species, as a value",
    ),
    (
        "ObjectTypeInfo",
        "one row of the public type registry: the declared identity of one wrapper type, as data",
    ),
    (
        "SbmlError",
        "the base class of the errors this crate raises",
    ),
    ("SbmlIoError", "a read or write of a document failed"),
    ("SbmlDocumentError", "a document is not valid SBML"),
    ("SbmlXmlError", "the XML of a document is malformed"),
    (
        "SbmlNestingDepthError",
        "a document nests deeper than the parser goes",
    ),
    (
        "SbmlUnsupportedLevelError",
        "a document declares a level this crate does not read",
    ),
    (
        "SbmlCancelledError",
        "the work was cancelled through the interrupt trigger",
    ),
];

/// The module-level names that are no class and no entry of `__sbml_manifest__`, each with the
/// reason it is there. The census accounts for every one of them, so a module-level name nobody
/// declared reddens the test.
const MODULE_NAMES: &[(&str, &str)] = &[
    ("OPAQUE_MARKER", "formula and reference editing API"),
    ("REFERENCE_TABLE", "formula and reference editing API"),
    ("parse_infix", "formula and reference editing API"),
    ("print_infix", "formula and reference editing API"),
    ("find_entry", "formula and reference editing API"),
    ("references_to", "formula and reference editing API"),
    ("references_to_metaid", "formula and reference editing API"),
    ("rename_sid", "formula and reference editing API"),
    ("rename_metaid", "formula and reference editing API"),
    ("is_sid", "formula and reference editing API"),
    ("is_unit_sid", "formula and reference editing API"),
    ("is_xml_id", "formula and reference editing API"),
    ("is_sbo_term", "formula and reference editing API"),
    ("is_known_sbo_term", "formula and reference editing API"),
    ("is_sid_free", "formula and reference editing API"),
    ("is_unit_sid_free", "formula and reference editing API"),
    ("is_metaid_free", "formula and reference editing API"),
    ("suggest_free_sid", "formula and reference editing API"),
    ("suggest_free_unit_sid", "formula and reference editing API"),
    ("identifiers_org_url", "annotation editing API"),
    ("qualifier_namespace", "annotation editing API"),
    ("__version__", "the version of the library this crate wraps"),
    (
        "MAX_DOCUMENT_DEPTH",
        "the nesting depth the parser accepts, so a caller can check a document before validating \
         it",
    ),
    (
        "SBML_ROOT_NAMESPACES",
        "the `(prefix, url)` pairs of an SBML root element",
    ),
    (
        "NS_SBML_CORE",
        "the `(prefix, url)` pair of the SBML core namespace",
    ),
    (
        "NS_MATHML",
        "the `(prefix, url)` pair of the MathML namespace",
    ),
    (
        "NS_XSI",
        "the `(prefix, url)` pair of the XML Schema instance namespace",
    ),
    ("NS_HTML", "the `(prefix, url)` pair of the HTML namespace"),
    (
        "NS_EMPTY",
        "the `(prefix, url)` pair of the empty namespace",
    ),
    ("NS_FBC", "the `(prefix, url)` pair of the FBC namespace"),
    (
        "NS_LAYOUT",
        "the `(prefix, url)` pair of the Layout namespace",
    ),
    ("NS_QUAL", "the `(prefix, url)` pair of the qual namespace"),
    ("NS_COMP", "the `(prefix, url)` pair of the comp namespace"),
    (
        "NS_GROUPS",
        "the `(prefix, url)` pair of the groups namespace",
    ),
    ("NS_REQ", "the `(prefix, url)` pair of the req namespace"),
    (
        "NS_MULTI",
        "the `(prefix, url)` pair of the multi namespace",
    ),
    (
        "NS_DISTRIB",
        "the `(prefix, url)` pair of the distrib namespace",
    ),
    ("NS_DYN", "the `(prefix, url)` pair of the dyn namespace"),
    (
        "NS_ARRAYS",
        "the `(prefix, url)` pair of the arrays namespace",
    ),
    ("NS_RDF", "the `(prefix, url)` pair of the RDF namespace"),
    (
        "NS_BQBIOL",
        "the `(prefix, url)` pair of the BioModels biology qualifiers namespace",
    ),
    (
        "NS_BQMODEL",
        "the `(prefix, url)` pair of the BioModels model qualifiers namespace",
    ),
    (
        "NS_DUBLIN_CORE",
        "the `(prefix, url)` pair of the Dublin Core namespace",
    ),
    (
        "FBC_NAMESPACE_URLS",
        "every namespace URL of one package, in order (one per package)",
    ),
    (
        "LAYOUT_NAMESPACE_URLS",
        "every namespace URL of one package, in order (one per package)",
    ),
    (
        "QUAL_NAMESPACE_URLS",
        "every namespace URL of one package, in order (one per package)",
    ),
    (
        "COMP_NAMESPACE_URLS",
        "every namespace URL of one package, in order (one per package)",
    ),
    (
        "GROUPS_NAMESPACE_URLS",
        "every namespace URL of one package, in order (one per package)",
    ),
    (
        "REQ_NAMESPACE_URLS",
        "every namespace URL of one package, in order (one per package)",
    ),
    (
        "MULTI_NAMESPACE_URLS",
        "every namespace URL of one package, in order (one per package)",
    ),
    (
        "DISTRIB_NAMESPACE_URLS",
        "every namespace URL of one package, in order (one per package)",
    ),
    (
        "DYN_NAMESPACE_URLS",
        "every namespace URL of one package, in order (one per package)",
    ),
    (
        "ARRAYS_NAMESPACE_URLS",
        "every namespace URL of one package, in order (one per package)",
    ),
    (
        "is_package_namespace_of",
        "whether a URL is an accepted namespace URL of a package",
    ),
    (
        "package_of_namespace_url",
        "the conventional prefix of the package that publishes a URL",
    ),
    ("package_urls_of", "every namespace URL of a package"),
    (
        "written_url_of",
        "the URL this library writes with a package's namespace",
    ),
    (
        "set_xsi_type",
        "the write half of the `xsi:type` support: declares the instance namespace when necessary",
    ),
    (
        "object_types",
        "every wrapper type of the crate, as registry rows",
    ),
    (
        "object_type",
        "the registry row of one wrapper type, by name",
    ),
    (
        "object_type_by_path",
        "the registry row of one wrapper type, by crate-qualified path",
    ),
    (
        "matching_types",
        "every type that accepts one element, most specific first",
    ),
    (
        "most_specific_type",
        "the most specific type of one element",
    ),
];

/// The `MathNodeKind` attributes that no rule of the manifest's generator covers by name.
///
/// `MathNodeKind` is the kind of a MathML element as a value, and `generated::math_names` gives it
/// one attribute per MathML enumeration variant, so that `node.kind == MathNodeKind.SIN` compares
/// by value instead of by a name string. The list is written out rather than derived from the
/// module, which is what makes a removed attribute fail the census.
const MATH_NODE_KINDS: &[&str] = &[
    "ABS",
    "AND",
    "ARCCOS",
    "ARCCOSH",
    "ARCCOT",
    "ARCCOTH",
    "ARCCSC",
    "ARCCSCH",
    "ARCSEC",
    "ARCSECH",
    "ARCSIN",
    "ARCSINH",
    "ARCTAN",
    "ARCTANH",
    "CEILING",
    "COS",
    "COSH",
    "COT",
    "COTH",
    "CSC",
    "CSCH",
    "DIVIDE",
    "EQ",
    "EXP",
    "EXPONENTIAL_E",
    "FACTORIAL",
    "FALSE",
    "FLOOR",
    "GEQ",
    "GT",
    "IMPLIES",
    "INFINITY",
    "LEQ",
    "LN",
    "LOG",
    "LT",
    "MAX",
    "MIN",
    "MINUS",
    "NEQ",
    "NOT",
    "NOT_A_NUMBER",
    "OR",
    "PI",
    "PLUS",
    "POWER",
    "QUOTIENT",
    "REM",
    "ROOT",
    "SEC",
    "SECH",
    "SIN",
    "SINH",
    "TAN",
    "TANH",
    "TIMES",
    "TRUE",
    "XOR",
];

/// One explicit-exception row of `BINDINGS.md`: the item it classifies, its status and the Python
/// surface it names.
struct ExceptionRow {
    item: String,
    status: String,
    python: String,
}

/// Reads the explicit-exception table of `BINDINGS.md`, between its markers.
fn exceptions() -> Vec<ExceptionRow> {
    let text = std::fs::read_to_string("BINDINGS.md").expect(
        "BINDINGS.md is next to the crate's manifest; run `make bindings` if it is missing",
    );
    let mut rows = Vec::new();
    let mut in_table = false;
    let mut seen_begin = false;
    for line in text.lines() {
        if line.contains("exceptions:begin") {
            in_table = true;
            seen_begin = true;
            continue;
        }
        if line.contains("exceptions:end") {
            in_table = false;
            continue;
        }
        if !in_table {
            continue;
        }
        let line = line.trim();
        if !line.starts_with("| `") {
            continue;
        }
        let cells: Vec<String> = line
            .trim_matches('|')
            .split('|')
            .map(|cell| cell.trim().trim_matches('`').to_string())
            .collect();
        // The table is `| item | status | python | reason |`; a reason may contain a `|`, so only
        // the first three cells are read.
        if cells.len() >= 3 {
            rows.push(ExceptionRow {
                item: cells[0].clone(),
                status: cells[1].trim_matches('*').to_string(),
                python: cells[2].clone(),
            });
        }
    }
    assert!(
        seen_begin && !rows.is_empty(),
        "BINDINGS.md carries no explicit-exception table for this test to read"
    );
    rows
}

/// The names `__sbml_manifest__` declares: the classes the generator emits and their members,
/// plus the child and list accessors the `create_*` companions derive from.
struct Declared {
    /// The classes the manifest declares.
    classes: BTreeSet<String>,
    /// Every name the manifest declares: the classes and their `Class.member` members.
    names: BTreeSet<String>,
    /// For each declared class, its child and list accessors.
    accessors: BTreeMap<String, BTreeSet<String>>,
}

/// Reads `__sbml_manifest__` from the module.
fn declared(module: &Bound<'_, PyModule>) -> Declared {
    let manifest = module
        .getattr("__sbml_manifest__")
        .expect("the module declares its manifest");
    let manifest = manifest.cast::<PyDict>().expect("the manifest is a dict");
    let mut classes = BTreeSet::new();
    let mut names = BTreeSet::new();
    let mut accessors: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (class, entry) in manifest.iter() {
        let class: String = class.extract().expect("a manifest key is a string");
        let entry = entry.cast::<PyDict>().expect("a manifest entry is a dict");
        classes.insert(class.clone());
        names.insert(class.clone());
        let mut class_accessors = BTreeSet::new();
        for (category, members) in entry.iter() {
            let category: String = category.extract().expect("a category is a string");
            let members = members.cast::<PyList>().expect("a category is a list");
            for member in members.try_iter().expect("the members are iterable") {
                let member: String = member
                    .expect("a member is readable")
                    .extract()
                    .expect("a member name is a string");
                if category == "children" || category == "lists" {
                    class_accessors.insert(member.clone());
                }
                names.insert(format!("{class}.{member}"));
            }
        }
        accessors.insert(class, class_accessors);
    }
    Declared {
        classes,
        names,
        accessors,
    }
}

/// Checks that one Python name exists in the module it belongs to.
///
/// A name prefixed with `xml_dom.` belongs to the XML DOM bindings, which the SBML module reuses
/// rather than duplicates; the test builds that module too and looks the name up there.
fn resolves(py: Python<'_>, module: &Bound<'_, PyModule>, name: &str) -> bool {
    let name = name.trim().trim_end_matches("()");
    if let Some(rest) = name.strip_prefix("xml_dom.") {
        let xml_dom =
            PyModule::new(py, "biodivine_sys.xml_dom").expect("the module can be created");
        biodivine_lib_xml_dom_sys::register(&xml_dom).expect("register fills the module");
        return xml_dom.hasattr(rest).unwrap_or(false);
    }
    let (head, member) = match name.rsplit_once('.') {
        Some((head, member)) => (head, Some(member)),
        None => (name, None),
    };
    let Ok(target) = module.getattr(head) else {
        return false;
    };
    match member {
        None => true,
        Some(member) => target.hasattr(member).unwrap_or(false),
    }
}

/// The names of the registered module's public surface: every attribute of the module, and the own
/// members of every class it exports.
///
/// The scope is the one `__all__` uses - the dunders are Python's protocol rather than the
/// module's surface, except `__version__`, which a user reads. A member *inherited* from a Python
/// base class is not part of this surface: the only such members are `BaseException`'s `args`,
/// `add_note` and `with_traceback` on the exception classes, which this crate does not declare.
fn module_names(module: &Bound<'_, PyModule>) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for (name, value) in module.dict().iter() {
        let name: String = name.extract().expect("a module key is a string");
        if crate::is_dunder(&name) && name != "__version__" {
            continue;
        }
        names.insert(name.clone());
        let Ok(class) = value.cast::<PyType>() else {
            continue;
        };
        let members = class
            .getattr("__dict__")
            .expect("a class has a __dict__")
            .call_method0("keys")
            .expect("a class __dict__ has keys");
        for member in members.try_iter().expect("the keys are iterable") {
            let member: String = member
                .expect("a key is readable")
                .extract()
                .expect("a class member name is a string");
            if crate::is_dunder(&member) {
                continue;
            }
            names.insert(format!("{name}.{member}"));
        }
    }
    names
}

#[test]
fn every_bound_name_resolves() {
    Python::attach(|py| {
        let module = PyModule::new(py, "biodivine_sys.sbml").expect("the module can be created");
        crate::register(&module).expect("register fills the module");
        let mut missing: Vec<String> = Vec::new();
        let mut checked = 0;
        // The exception rows that bind: every Python name they name must be in the module.
        let mut bound_rows = 0;
        for row in exceptions() {
            if row.status != "bound" {
                continue;
            }
            bound_rows += 1;
            for name in row.python.split(';') {
                let name = name.trim();
                if name.is_empty() || name == "-" {
                    missing.push(format!("{}: empty Python name", row.item));
                    continue;
                }
                checked += 1;
                if !resolves(py, &module, name) {
                    missing.push(format!("{}: `{name}` is not in the module", row.item));
                }
            }
        }
        assert!(
            bound_rows > 5,
            "only {bound_rows} exception rows bind; the table looks wrong"
        );
        // The hand-written members: each one is defined, whatever the contract calls it.
        for (name, _) in HAND_WRITTEN {
            checked += 1;
            if !resolves(py, &module, name) {
                missing.push(format!("HAND_WRITTEN: `{name}` is not in the module"));
            }
        }
        // Every name the generated manifest declares: the classes and the members the wrappers
        // emit for them.
        let declared = declared(&module);
        for name in &declared.names {
            checked += 1;
            if !resolves(py, &module, name) {
                missing.push(format!("__sbml_manifest__: `{name}` is not in the module"));
            }
        }
        // The floors say the module was really built and the really big surface was checked.
        assert!(
            declared.classes.len() > 100
                && declared.names.len() > 2000
                && checked >= declared.names.len(),
            "the check covered {checked} names over {} manifest classes and {} manifest names",
            declared.classes.len(),
            declared.names.len()
        );
        assert!(
            missing.is_empty(),
            "{} bound names do not resolve in the module:\n{}",
            missing.len(),
            missing.join("\n")
        );
    });
}

/// The reverse census: every name of the module is accounted for, in both directions.
///
/// The forward test (`every_bound_name_resolves`) asks whether the contract's claims are true.
/// This one asks the converse: whether every name a Python user can reach is a name the generator
/// declares (through `__sbml_manifest__` or a companion derived from it), or a name the wrapper
/// layer adds on purpose and justifies in the tables above. A name that is neither means a binding
/// exists that the contract does not describe, and a declared name that is gone means the
/// declaration (or the wrapper) is stale.
#[test]
fn every_module_name_is_in_the_manifest_or_a_declared_family() {
    Python::attach(|py| {
        let module = PyModule::new(py, "biodivine_sys.sbml").expect("the module can be created");
        crate::register(&module).expect("register fills the module");
        let names = module_names(&module);
        let declared = declared(&module);
        // The `create_*` companions of the generated classes, derived: the get-or-create half of
        // every child or list accessor the manifest declares.
        let mut companions: BTreeSet<String> = BTreeSet::new();
        for (class, accessors) in &declared.accessors {
            for accessor in accessors {
                companions.insert(format!("{class}.create_{accessor}"));
            }
        }
        // Every companion the module defines must be the one of an accessor: a generated class's
        // companion belongs to a child or list accessor the manifest declares; a hand-written
        // class's companion belongs to an accessor the module defines.
        for name in &names {
            let Some((owner, member)) = name.rsplit_once('.') else {
                continue;
            };
            let Some(accessor) = member.strip_prefix("create_") else {
                continue;
            };
            let accessor_path = format!("{owner}.{accessor}");
            if declared.classes.contains(owner) {
                let accessors = declared.accessors.get(owner).expect("a declared class");
                assert!(
                    accessors.contains(accessor),
                    "`{name}` has no child or list accessor `{accessor}` in the manifest"
                );
            } else {
                assert!(
                    HAND_WRITTEN_CLASSES
                        .iter()
                        .any(|(class, _)| *class == owner),
                    "`{name}` belongs to no declared class"
                );
                assert!(
                    names.contains(&accessor_path),
                    "`{name}` has no accessor `{accessor}` in the module"
                );
            }
        }
        // The accounted set: what the generator declares, what the companions derive from it, and
        // what the hand-written tables declare. The members of a declared class belong to its
        // declaration.
        let mut accounted: BTreeSet<String> = declared.names.clone();
        accounted.extend(companions.iter().cloned());
        for (name, _) in HAND_WRITTEN {
            accounted.insert(name.to_string());
        }
        for kind in MATH_NODE_KINDS {
            accounted.insert(format!("MathNodeKind.{kind}"));
        }
        for (name, _) in MODULE_NAMES {
            accounted.insert(name.to_string());
        }
        for (class, _) in HAND_WRITTEN_CLASSES {
            accounted.insert(class.to_string());
            let prefix = format!("{class}.");
            for name in names.iter().filter(|name| name.starts_with(&prefix)) {
                accounted.insert(name.clone());
            }
        }
        // The precise declarations are disjoint and none of them duplicates the manifest.
        let mut precise: BTreeSet<String> = BTreeSet::new();
        for name in HAND_WRITTEN
            .iter()
            .map(|(name, _)| name.to_string())
            .chain(MODULE_NAMES.iter().map(|(name, _)| name.to_string()))
            .chain(
                HAND_WRITTEN_CLASSES
                    .iter()
                    .map(|(class, _)| class.to_string()),
            )
            .chain(
                MATH_NODE_KINDS
                    .iter()
                    .map(|kind| format!("MathNodeKind.{kind}")),
            )
        {
            assert!(precise.insert(name.clone()), "`{name}` is declared twice");
        }
        assert!(
            precise.is_disjoint(&declared.names),
            "a declared name is in the manifest too: the declaration is redundant"
        );
        assert!(
            names.len() > 4000,
            "the census covered only {} names",
            names.len()
        );

        // The stale direction: a declared name must still be in the module. This is the half that
        // fails when a name is removed from the wrapper code.
        let stale: Vec<&String> = precise
            .iter()
            .chain(companions.iter())
            .filter(|name| !names.contains(*name))
            .collect();
        assert!(
            stale.is_empty(),
            "{} declared names are not in the module any more:\n{}",
            stale.len(),
            stale
                .iter()
                .map(|name| format!("  {name}"))
                .collect::<Vec<_>>()
                .join("\n")
        );

        // The census direction: a name the module defines must be accounted for.
        let unaccounted: Vec<&String> = names.difference(&accounted).collect();
        assert!(
            unaccounted.is_empty(),
            "{} module names are neither in the manifest nor declared:\n{}",
            unaccounted.len(),
            unaccounted
                .iter()
                .map(|name| format!("  {name}"))
                .collect::<Vec<_>>()
                .join("\n")
        );
    });
}
