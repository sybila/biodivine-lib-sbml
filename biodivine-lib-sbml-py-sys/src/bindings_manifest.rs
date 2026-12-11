//! The manifest test: `BINDINGS.md` against the module this crate registers.
//!
//! `BINDINGS.md` states, for every public item of the library, whether the bindings expose it and
//! under which Python name. A generated file can be *stale* (the `--check` gate of
//! `scripts/public_surface.py` catches that) but it can also be *wrong*: a row can claim a Python
//! name that the wrapper crate does not actually define. This test is what makes the claim
//! checkable, because it builds the very module the aggregate extension builds and looks every
//! bound name up in it.
//!
//! Three properties are asserted:
//!
//!  * every `bound` row whose rule is in [`IMPLEMENTED_RULES`] resolves in the module (a class, a
//!    class member, a module function or a module constant);
//!  * every `not bound` row carries a rule that the manifest's own rule table explains;
//!  * every name the module defines is either a `bound` row or an entry of the declared
//!    Python-only list, and every one of those names still exists in the module
//!    (`every_module_name_is_a_manifest_row_or_a_declared_python_only_name`, the reverse census
//!    of #199).
//!
//! [`IMPLEMENTED_RULES`] is the list of rule *classes* the wrappers implement. A rule that is not
//! in it is a remainder: the manifest may call its items bound, but this test does not claim they
//! resolve, and the report of the unit names what is left. Adding a rule to the manifest without
//! adding it here fails the test (`a_rule_the_manifest_binds_must_be_implemented`), so the list
//! cannot silently fall behind, and adding it here without generating the wrappers fails
//! `every_bound_name_resolves`.

use std::collections::{BTreeMap, BTreeSet};

use pyo3::prelude::*;
use pyo3::types::{PyModule, PyType};

/// The rule classes of `BINDINGS.md` whose bound names this crate implements.
///
/// Every rule the manifest uses with the status `bound` is listed here: the wrappers cover the
/// whole public surface of the library.
const IMPLEMENTED_RULES: &[&str] = &[
    "bound-type-member",
    "child",
    "constructor",
    "depth-limit",
    "document",
    "enum-variant",
    "error-enum",
    "exception",
    "extension-error",
    "field",
    "foreign",
    "free-fn",
    "lookup",
    "math-accessor",
    "math-node-type",
    "namespace-const",
    "property",
    "root-namespaces",
    "rule-set",
    "sbase",
    "sbml-object-identity",
    "sbml-units",
    "subtype-cast",
    "trait-accessor",
    "validation-issue",
    "value-enum",
    "version-const",
    "wrapper-accessor",
    "wrapper-type",
    "xml-default",
    "xml-wrapper",
];

/// One row of the manifest table.
#[derive(Debug)]
struct Row {
    item: String,
    status: String,
    python: String,
    rule: String,
}

/// The manifest table of `BINDINGS.md`, and the reasons its rule tables state.
struct Manifest {
    /// The rows of the manifest table.
    rows: Vec<Row>,
    /// The reason the rule table states for each rule id.
    rules: BTreeMap<String, String>,
    /// The reason of each explicit-exception row, by the item it classifies.
    exceptions: BTreeMap<String, String>,
}

/// Reads the manifest region of `BINDINGS.md` and the reasons its rule tables state.
fn manifest() -> Manifest {
    let text = std::fs::read_to_string("BINDINGS.md").expect(
        "BINDINGS.md is next to the crate's manifest; run `make bindings` if it is missing",
    );
    let mut rows = Vec::new();
    let mut rules = BTreeMap::new();
    let mut exceptions = BTreeMap::new();
    let mut in_manifest = false;
    for line in text.lines() {
        if line.contains("manifest:begin") {
            in_manifest = true;
            continue;
        }
        if line.contains("manifest:end") {
            in_manifest = false;
            continue;
        }
        if !in_manifest {
            // Two tables outside the manifest end with the number of items the row classified:
            // the rule table (`| rule-id | matches | status | python | reason | count |`) and the
            // explicit-exception table (`| R-exception | item | status | python | reason | count |`).
            if let Some(cells) = parse_row(line) {
                if cells.len() == 6 && cells[5].parse::<usize>().is_ok() {
                    if cells[0] == "R-exception" {
                        exceptions.insert(cells[1].clone(), cells[4].clone());
                    } else {
                        rules.insert(cells[0].clone(), cells[4].clone());
                    }
                }
            }
            continue;
        }
        if let Some(cells) = parse_row(line) {
            if cells.len() == 5 {
                rows.push(Row {
                    item: cells[0].clone(),
                    status: cells[2].clone(),
                    python: cells[3].clone(),
                    rule: cells[4].clone(),
                });
            }
        }
    }
    assert!(
        rows.len() > 1000,
        "the manifest table looks truncated: {} rows",
        rows.len()
    );
    assert!(
        !rules.is_empty(),
        "the manifest has no rule table to explain the reasons"
    );
    assert!(
        !exceptions.is_empty(),
        "the manifest has no explicit-exception table to explain the `exception` rows"
    );
    Manifest {
        rows,
        rules,
        exceptions,
    }
}

/// Splits a markdown table row into its cells, dropping the backticks the table uses for code.
fn parse_row(line: &str) -> Option<Vec<String>> {
    let line = line.trim();
    if !line.starts_with("| `") {
        return None;
    }
    let cells: Vec<String> = line
        .trim_matches('|')
        .split('|')
        .map(|cell| cell.trim().trim_matches('`').to_string())
        .collect();
    Some(cells)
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

#[test]
fn every_bound_name_resolves() {
    Python::attach(|py| {
        let module = PyModule::new(py, "biodivine_sys.sbml").expect("the module can be created");
        crate::register(&module).expect("register fills the module");
        let manifest = manifest();
        let mut missing: Vec<String> = Vec::new();
        let mut checked = 0;
        let mut bound_rows = 0;
        for row in &manifest.rows {
            if row.status != "bound" || !IMPLEMENTED_RULES.contains(&row.rule.as_str()) {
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
        // Every bound row of an implemented rule must contribute at least one name, so a coverage
        // floor tied to the row count cannot be lowered by deleting rows from the manifest without
        // also deleting them from the inventory the manifest is generated from.
        assert!(
            checked >= bound_rows && bound_rows > 1000,
            "the check covered {checked} names over {bound_rows} bound rows"
        );
        assert!(
            missing.is_empty(),
            "{} bound names do not resolve in the module:\n{}",
            missing.len(),
            missing.join("\n")
        );
    });
}

#[test]
fn every_unbound_row_states_a_reason() {
    let manifest = manifest();
    let mut unexplained: Vec<String> = Vec::new();
    for row in &manifest.rows {
        if row.status != "not bound" {
            continue;
        }
        // The reason of a rule-classified row is the rule table's; an explicit exception states
        // its own, row by row.
        let reason = if row.rule == "exception" {
            manifest.exceptions.get(&row.item)
        } else {
            manifest.rules.get(&row.rule)
        };
        match reason {
            None => unexplained.push(format!(
                "{}: rule `{}` is not explained",
                row.item, row.rule
            )),
            Some(reason) if reason.trim().is_empty() => unexplained.push(format!(
                "{}: rule `{}` states no reason",
                row.item, row.rule
            )),
            Some(_) => {}
        }
    }
    assert!(
        unexplained.is_empty(),
        "{} rows are not bound and name no known reason:\n{}",
        unexplained.len(),
        unexplained.join("\n")
    );
}

#[test]
fn a_rule_the_manifest_binds_must_be_implemented() {
    let manifest = manifest();
    let bound_rules: BTreeSet<&str> = manifest
        .rows
        .iter()
        .filter(|row| row.status == "bound")
        .map(|row| row.rule.as_str())
        .collect();
    let missing: Vec<&&str> = bound_rules
        .iter()
        .filter(|rule| !IMPLEMENTED_RULES.contains(rule))
        .collect();
    assert!(
        missing.is_empty(),
        "the manifest binds items of rules this test does not claim: {missing:?}. Either generate \
         the wrappers and add the rule to IMPLEMENTED_RULES, or move those rows to the manifest's \
         explicit-exception list with a reason."
    );
}

/// One entry of the declared Python-only list: a name the registered module defines that no row of
/// the manifest covers, and the reason the wrapper layer adds it.
#[derive(Debug)]
struct PythonOnly {
    name: String,
    reason: String,
}

impl Manifest {
    /// Every Python name the manifest marks `bound`, normalized the way the module is looked up:
    /// a row's trailing `()` is dropped, and a row that names several names separates them with
    /// `;`. A row with no name (`-`) contributes nothing - whether it should have one is the
    /// forward test's business, not the census's.
    fn bound_names(&self) -> BTreeSet<String> {
        let mut names = BTreeSet::new();
        for row in &self.rows {
            if row.status != "bound" {
                continue;
            }
            for name in row.python.split(';') {
                let name = name.trim().trim_end_matches("()");
                if name.is_empty() || name == "-" {
                    continue;
                }
                names.insert(name.to_string());
            }
        }
        names
    }

    /// Every Python name the manifest marks `bound` under `rule`.
    fn bound_names_of(&self, rule: &str) -> BTreeSet<String> {
        self.rows
            .iter()
            .filter(|row| row.status == "bound" && row.rule == rule)
            .flat_map(|row| row.python.split(';').map(|name| name.trim().to_string()))
            .filter(|name| !name.is_empty() && name != "-")
            .collect()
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

/// The helpers `gen_wrappers.py` gives every value enum, and what each one is.
const VALUE_ENUM_HELPERS: &[(&str, &str)] = &[
    ("ALL", "every variant of the enum, as a tuple"),
    ("from_name", "the variant with a given SBML name, or `None`"),
    ("name", "the SBML name of the variant"),
];

/// The number of `create_*` companions the module is expected to define, of which 830 are
/// declared here (the other 103 are named by a `child` row).
///
/// A pin rather than a derived count: the manifest's Python column names a companion only for the
/// `child` rule, while `gen_wrappers.py` emits one for every accessor whose Rust type is a child
/// view or a list, whatever rule bound it (`SBase::notes` is an `sbase` row). The companion set
/// therefore cannot be derived from the manifest, and a companion silently disappearing would not
/// otherwise be caught; a change to this number means a companion appeared or vanished and has to
/// be reviewed.
const CREATE_COMPANIONS: usize = 933;

/// The number of value-enum helpers (`ALL`, `from_name`, `name`) that no manifest row covers.
///
/// Pinned for the same reason as [`CREATE_COMPANIONS`]: which helper a value-enum class has is a
/// property of the generated code, not of the manifest, so the count is what makes a change
/// visible.
const VALUE_ENUM_HELPERS_DECLARED: usize = 35;

/// The `MathNodeKind` attributes that no manifest row covers.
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

/// Hand-written members of the wrapper layer that no library item corresponds to.
const HAND_WRITTEN: &[(&str, &str)] = &[
    (
        "SbmlList",
        "the list class every list-valued accessor returns; the manifest's `view-struct` \
         reason says the list operations arrive through it",
    ),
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

/// The declared Python-only list: every name the module defines that no manifest row covers, each
/// with the reason it exists.
///
/// A name is declared only if the manifest does not already bind it, so the list stays minimal and
/// the census's disjointness check keeps it that way. The families, with their counts (the test
/// asserts every count this table states, so a family that grows or shrinks reds there and the
/// table moves with it or the test is red):
///
/// | family | names | source of the names |
/// | --- | --- | --- |
/// | `create_*` companions | 830 | the module, pinned by [`CREATE_COMPANIONS`] |
/// | `MathNodeKind` element kinds | 58 | [`MATH_NODE_KINDS`] |
/// | value-enum helpers | 35 | the manifest's `value-enum` rows, pinned by [`VALUE_ENUM_HELPERS_DECLARED`] |
/// | hand-written members | 8 | [`HAND_WRITTEN`] |
/// | **total** | **931** | |
fn python_only(
    manifest: &Manifest,
    bound: &BTreeSet<String>,
    names: &BTreeSet<String>,
) -> Vec<PythonOnly> {
    let mut declared = Vec::new();
    let mut companions = 0;
    let mut declared_companions = 0;
    // The get-or-create half of a flattened child or list accessor. `gen_wrappers.py` emits it
    // beside the getter, so it is justified by the accessor it belongs to - and the census below
    // fails if a companion has no bound accessor.
    for name in names {
        let Some((owner, member)) = name.rsplit_once('.') else {
            continue;
        };
        let Some(accessor) = member.strip_prefix("create_") else {
            continue;
        };
        let accessor = format!("{owner}.{accessor}");
        assert!(
            bound.contains(&accessor),
            "`{name}` has no bound accessor `{accessor}`"
        );
        companions += 1;
        // The `child` rule's Python column already names the companion, so that one is bound and
        // needs no declaration.
        if bound.contains(name) {
            continue;
        }
        declared_companions += 1;
        declared.push(PythonOnly {
            name: name.clone(),
            reason: format!(
                "the get-or-create half of the flattened accessor `{accessor}`: `gen_wrappers` \
                 emits one beside every accessor whose Rust type is a child view or a list"
            ),
        });
    }
    assert_eq!(
        companions, CREATE_COMPANIONS,
        "the module has {companions} `create_*` companions, {CREATE_COMPANIONS} expected: a \
         companion appeared or vanished, which this pin exists to make visible"
    );
    // The helpers of the value enums: the generator emits them per `#[pyclass]` that mirrors a
    // Rust enum, and the manifest's `value-enum` rows are the list of those classes. Which helper
    // a class has is not uniform (`MathArity` has `ALL` but neither `from_name` nor `name`), so
    // the presence is read from the module and the count is pinned.
    let mut helpers = 0;
    for class in manifest.bound_names_of("value-enum") {
        for (helper, what) in VALUE_ENUM_HELPERS {
            let name = format!("{class}.{helper}");
            if bound.contains(&name) || !names.contains(&name) {
                continue;
            }
            helpers += 1;
            declared.push(PythonOnly {
                name,
                reason: format!(
                    "{what} - the helper `gen_wrappers` gives the value enums of the bindings"
                ),
            });
        }
    }
    assert_eq!(
        helpers, VALUE_ENUM_HELPERS_DECLARED,
        "the module has {helpers} unbound value-enum helpers, {VALUE_ENUM_HELPERS_DECLARED} \
         expected: one appeared or vanished, which this pin exists to make visible"
    );
    for kind in MATH_NODE_KINDS {
        declared.push(PythonOnly {
            name: format!("MathNodeKind.{kind}"),
            reason: format!(
                "the kind of a MathML element, so `node.kind == MathNodeKind.{kind}` compares by \
                 value instead of by a name string"
            ),
        });
    }
    for (name, reason) in HAND_WRITTEN {
        declared.push(PythonOnly {
            name: name.to_string(),
            reason: reason.to_string(),
        });
    }
    // The doc table's counts, re-derived rather than trusted: AGENTS.md's convention for a number
    // stated in documentation is that a test re-derives it where one can. The two families' sets
    // are already pinned bidirectionally by the census test (a listed name the module lost, and a
    // module name no row covers, both red); these assertions pin the COUNTS the table states, so
    // the table cannot drift from the literals it documents. The declared-companion count is the
    // one a `child` row could silently shrink: binding a companion needs no declaration, so the
    // census alone would not notice the table's 830 going stale.
    let bound_companions = companions - declared_companions;
    assert_eq!(
        declared_companions, 830,
        "the table states 830 declared `create_*` companions (of {companions} total, the other \
         {bound_companions} named by a `child` row), {declared_companions} are declared: a \
         companion appeared, vanished, or changed the row that binds it - the table and this \
         number move together or the test is red"
    );
    assert_eq!(
        MATH_NODE_KINDS.len(),
        58,
        "the table states 58 `MathNodeKind` element kinds, the list holds {}: a kind appeared or \
         vanished - the table and this number move together or the test is red",
        MATH_NODE_KINDS.len()
    );
    assert_eq!(
        HAND_WRITTEN.len(),
        8,
        "the table states 8 hand-written members, the list holds {}: a member appeared or \
         vanished - the table and this number move together or the test is red",
        HAND_WRITTEN.len()
    );
    assert_eq!(
        declared.len(),
        931,
        "the table states 931 declared Python-only names in total, the list holds {}: a family \
         grew or shrank - the table and this number move together or the test is red",
        declared.len()
    );
    declared
}

/// The reverse census of #199: every name of the module is accounted for, in both directions.
///
/// The forward test (`every_bound_name_resolves`) asks whether the manifest's claims are true. This
/// one asks the converse: whether every name a Python user can reach is a manifest row, or a name
/// the wrapper layer adds on purpose and justifies here. A name that is neither means the manifest
/// is incomplete - a binding exists that the contract does not describe - and a name that is
/// declared but gone means the declaration (or the row) is stale.
#[test]
fn every_module_name_is_a_manifest_row_or_a_declared_python_only_name() {
    Python::attach(|py| {
        let module = PyModule::new(py, "biodivine_sys.sbml").expect("the module can be created");
        crate::register(&module).expect("register fills the module");
        let manifest = manifest();
        // A `xml_dom.` name belongs to the XML DOM module, which the forward test builds and this
        // census does not read: it is out of scope here, not unaccounted for.
        let bound: BTreeSet<String> = manifest
            .bound_names()
            .into_iter()
            .filter(|name| !name.starts_with("xml_dom."))
            .collect();
        let names = module_names(&module);
        let declared = python_only(&manifest, &bound, &names);

        let mut declared_names = BTreeSet::new();
        for entry in &declared {
            assert!(
                declared_names.insert(entry.name.clone()),
                "`{}` is declared twice: {}",
                entry.name,
                entry.reason
            );
            assert!(
                !bound.contains(&entry.name),
                "`{}` is declared Python-only, but a manifest row binds it - the declaration is \
                 redundant ({})",
                entry.name,
                entry.reason
            );
        }
        assert!(
            names.len() > 4000,
            "the census covered only {} names, so the module was not registered",
            names.len()
        );

        // The stale direction: a name that is bound or declared must still be in the module. This
        // is the half that fails when a name is removed from the wrapper code.
        let stale: Vec<&String> = declared_names.difference(&names).collect();
        assert!(
            stale.is_empty(),
            "{} declared Python-only names are not in the module any more:\n{}",
            stale.len(),
            stale
                .iter()
                .map(|name| format!("  {name}"))
                .collect::<Vec<_>>()
                .join("\n")
        );
        let stale: Vec<&String> = bound.difference(&names).collect();
        assert!(
            stale.is_empty(),
            "{} bound names are not in the module:\n{}",
            stale.len(),
            stale
                .iter()
                .map(|name| format!("  {name}"))
                .collect::<Vec<_>>()
                .join("\n")
        );

        // The census direction: a name the module defines must be accounted for.
        let accounted: BTreeSet<String> = bound.union(&declared_names).cloned().collect();
        let unaccounted: Vec<&String> = names.difference(&accounted).collect();
        assert!(
            unaccounted.is_empty(),
            "{} module names are neither a manifest row nor declared Python-only:\n{}",
            unaccounted.len(),
            unaccounted
                .iter()
                .map(|name| format!("  {name}"))
                .collect::<Vec<_>>()
                .join("\n")
        );
    });
}
