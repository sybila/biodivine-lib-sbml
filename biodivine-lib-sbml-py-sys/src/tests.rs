//! Tests of the wrapper layer, run inside an embedded interpreter.
//!
//! The crate's Python-facing behaviour is testable from Rust because `pyo3`'s `auto-initialize`
//! feature starts an interpreter for the test binary: the tests below build the module the
//! aggregate extension would build, call it from Python code, and check what came back. Behaviour
//! that only exists in the pure-Python layer (`biodivine.sbml`) is tested in the `biodivine-py`
//! repository instead.

use cancel_this::CancelAtomic;
use pyo3::prelude::*;
use pyo3::types::{PyList, PyModule, PySlice, PyType};
use std::collections::BTreeSet;

/// Builds the `biodivine_sys.sbml` submodule in a fresh interpreter state.
fn module(py: Python<'_>) -> Bound<'_, PyModule> {
    let module = PyModule::new(py, "biodivine_sys.sbml").expect("the module can be created");
    crate::register(&module).expect("register fills the module");
    module
}

#[test]
fn the_all_list_is_the_module_dict_without_dunders() {
    Python::attach(|py| {
        let module = module(py);
        let exported: BTreeSet<String> = module
            .getattr("__all__")
            .unwrap()
            .try_iter()
            .expect("__all__ is iterable")
            .map(|name| name.unwrap().extract().expect("a name is a string"))
            .collect();
        // The expected set is derived, not counted: every module name that is not a dunder, plus
        // the one dunder a user wants (`__version__`).
        let expected: BTreeSet<String> = module
            .dict()
            .iter()
            .filter_map(|(name, _)| name.extract::<String>().ok())
            .filter(|name| {
                let dunder = name.len() > 4 && name.starts_with("__") && name.ends_with("__");
                !dunder || name == "__version__"
            })
            .collect();
        assert_eq!(exported, expected);
        assert!(exported.contains("__version__"));
        assert!(exported.contains("SbmlXmlError"));
        for name in &exported {
            assert!(
                module.hasattr(name.as_str()).unwrap(),
                "the module is missing `{name}`"
            );
        }
        // The version is the library's, not this crate's: a consumer reports one number for the
        // library it wraps, and `__version__` is read from the library's own manifest.
        let version: String = module
            .getattr("__version__")
            .unwrap()
            .extract()
            .expect("__version__ is a string");
        assert_eq!(version, biodivine_lib_sbml::VERSION);
    });
}

#[test]
fn a_star_import_yields_exactly_the_all_list() {
    Python::attach(|py| {
        let module = module(py);
        // `from biodivine_sys.sbml import *` needs the module in `sys.modules`; the aggregate
        // extension puts it there in production, the test does it by hand.
        let sys = py.import("sys").unwrap();
        let modules = sys.getattr("modules").unwrap();
        let parent = PyModule::new(py, "biodivine_sys").unwrap();
        modules.set_item("biodivine_sys", parent).unwrap();
        modules.set_item("biodivine_sys.sbml", &module).unwrap();
        let namespace = pyo3::types::PyDict::new(py);
        py.run(c"from biodivine_sys.sbml import *", None, Some(&namespace))
            .expect("the star import runs");
        let imported: BTreeSet<String> = namespace
            .keys()
            .iter()
            .map(|name| name.extract().expect("a name is a string"))
            .collect();
        let all: BTreeSet<String> = module
            .getattr("__all__")
            .unwrap()
            .try_iter()
            .unwrap()
            .map(|name| name.unwrap().extract().unwrap())
            .collect();
        assert_eq!(imported, all);
    });
}

#[test]
fn the_exported_exception_classes_are_exactly_the_raisable_ones() {
    Python::attach(|py| {
        let module = module(py);
        // The exported side is read from the module: every name whose value is a class deriving
        // from the base exception.
        let base = module.getattr("SbmlError").unwrap();
        let base = base.cast::<PyType>().unwrap();
        let exported: BTreeSet<String> = module
            .dict()
            .iter()
            .filter_map(|(name, value)| {
                let class = value.cast::<PyType>().ok()?;
                if !class.is_subclass(base).unwrap_or(false) {
                    return None;
                }
                Some(name.extract().expect("a module key is a string"))
            })
            .collect();
        // The raisable side is read from the mapping's own table: construct each class and ask
        // the resulting exception for its class name, so no name is written down twice.
        let raisable: BTreeSet<String> = crate::error::RAISED
            .iter()
            .map(|make| {
                let error = make("the exported-vs-raisable test".to_string());
                error
                    .get_type(py)
                    .getattr("__name__")
                    .unwrap()
                    .extract()
                    .expect("a class name is a string")
            })
            .collect();
        assert_eq!(exported, raisable);
    });
}

#[test]
fn a_document_round_trips_through_the_bindings() {
    Python::attach(|py| {
        let module = module(py);
        let source = r#"<?xml version="1.0" encoding="UTF-8"?>
            <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
                <model><listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments></model>
            </sbml>"#;
        let document = module
            .getattr("Sbml")
            .unwrap()
            .call_method1("read_str", (source,))
            .expect("the document parses");
        let level: Option<u32> = document
            .getattr("level")
            .unwrap()
            .extract()
            .expect("level is an int");
        assert_eq!(level, Some(3));
        let issues = document.call_method0("validate").expect("validation runs");
        let contents: Vec<String> = issues
            .try_iter()
            .expect("the report is iterable")
            .map(|issue| issue.expect("an issue").repr().expect("repr").to_string())
            .collect();
        assert!(
            contents.is_empty(),
            "a clean document reports no issues, found {contents:?}"
        );
        let written: String = document
            .call_method0("to_xml_string")
            .unwrap()
            .extract()
            .unwrap();
        assert!(written.contains(r#"level="3""#));
        assert!(written.contains("<compartment"), "written: {written}");
    });
}

#[test]
fn a_malformed_document_raises_the_xml_error() {
    Python::attach(|py| {
        let module = module(py);
        let result = module
            .getattr("Sbml")
            .unwrap()
            .call_method1("read_str", ("<sbml><unclosed></sbml>",));
        let error = result.expect_err("the document does not parse");
        let error_class = module.getattr("SbmlXmlError").unwrap();
        assert!(
            error.is_instance(py, &error_class),
            "the error is a SbmlXmlError, not a plain exception: {error}"
        );
    });
}

#[test]
fn read_str_accepts_its_source_by_keyword() {
    Python::attach(|py| {
        let module = module(py);
        let kwargs = pyo3::types::PyDict::new(py);
        kwargs.set_item("source", COMPARTMENTS).unwrap();
        let document = module
            .getattr("Sbml")
            .unwrap()
            .getattr("read_str")
            .unwrap()
            .call((), Some(&kwargs))
            .expect("read_str takes its source by keyword");
        assert_eq!(
            document
                .getattr("level")
                .unwrap()
                .extract::<Option<u32>>()
                .unwrap(),
            Some(3)
        );
    });
}

#[test]
fn every_error_variant_maps_to_its_documented_exception() {
    Python::attach(|py| {
        let module = module(py);
        let base = module.getattr("SbmlError").unwrap();
        // One row per variant a caller can build, with the class Python sees and the message it
        // reads. The messages are written out rather than taken from the error, so a change to
        // either side of the mapping fails here.
        let rows: Vec<(biodivine_lib_sbml::SbmlError, &str, &str)> = vec![
            (
                biodivine_lib_sbml::SbmlError::Cancelled(cancel_this::Cancelled::new("a test")),
                "SbmlCancelledError",
                "The operation was cancelled.",
            ),
            (
                biodivine_lib_sbml::SbmlError::NotSbmlDocument,
                "SbmlDocumentError",
                "The document does not contain a root element.",
            ),
            (
                biodivine_lib_sbml::SbmlError::UnsupportedLevel {
                    level: 9,
                    version: 4,
                },
                "SbmlUnsupportedLevelError",
                "Unsupported SBML level 9 version 4.",
            ),
            (
                biodivine_lib_sbml::SbmlError::NestingTooDeep {
                    depth: 300,
                    limit: 256,
                },
                "SbmlNestingDepthError",
                "The document nests 300 elements deep, which exceeds the 256 element depth this \
                 library validates.",
            ),
            (
                biodivine_lib_sbml::SbmlError::Io(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    "the file is missing",
                )),
                "SbmlIoError",
                "I/O error: the file is missing",
            ),
        ];
        for (error, class, message) in rows {
            let mapped = crate::error::to_py_err(error);
            let expected = module.getattr(class).unwrap();
            assert!(
                mapped.is_instance(py, &expected),
                "{class} expected, got: {mapped}"
            );
            assert!(
                mapped.is_instance(py, &base),
                "every class derives from SbmlError: {mapped}"
            );
            assert_eq!(
                mapped.value(py).str().unwrap().to_string(),
                message,
                "the message of {class}"
            );
        }
        // The XML row's message is the XML layer's own, so only its class and prefix are fixed.
        let xml = biodivine_lib_sbml::Sbml::read_str("<sbml><unclosed></sbml>")
            .expect_err("the document does not parse");
        let mapped = crate::error::to_py_err(xml);
        assert!(mapped.is_instance(py, &module.getattr("SbmlXmlError").unwrap()));
        assert!(
            mapped
                .value(py)
                .str()
                .unwrap()
                .to_string()
                .starts_with("XML error: "),
            "message: {mapped}"
        );
    });
}

#[test]
fn a_document_can_be_edited_through_the_object_model() {
    Python::attach(|py| {
        let module = module(py);
        let source = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
            <model><listOfCompartments><compartment id="c" constant="true"/></listOfCompartments></model>
        </sbml>"#;
        let document = module
            .getattr("Sbml")
            .unwrap()
            .call_method1("read_str", (source,))
            .unwrap();
        let model = document.getattr("model").unwrap();
        let document_element = document.getattr("element").unwrap();
        let xml_document = document_element.call_method0("document").unwrap();

        // A list child is created on demand, and an item is appended to it.
        let species_list = model.call_method0("create_species").unwrap();
        let species = module
            .getattr("Species")
            .unwrap()
            .call_method1("new_empty", (&xml_document,))
            .unwrap();
        species.setattr("id", "s").unwrap();
        species.setattr("compartment", "c").unwrap();
        species.setattr("has_only_substance_units", false).unwrap();
        species.setattr("constant", false).unwrap();
        species.setattr("boundary_condition", false).unwrap();
        species_list.call_method1("append", (&species,)).unwrap();
        assert_eq!(species_list.len().unwrap(), 1);

        // Reading it back goes through the typed classes, not through raw XML.
        let read_back = species_list.get_item(0).unwrap();
        assert_eq!(
            read_back
                .getattr("id")
                .unwrap()
                .extract::<String>()
                .unwrap(),
            "s"
        );
        assert_eq!(
            read_back
                .getattr("compartment")
                .unwrap()
                .extract::<String>()
                .unwrap(),
            "c"
        );

        let issues = document.call_method0("validate").unwrap();
        let contents: Vec<String> = issues
            .try_iter()
            .unwrap()
            .map(|issue| issue.unwrap().repr().unwrap().to_string())
            .collect();
        assert!(
            contents.is_empty(),
            "the edited document is valid: {contents:?}"
        );
        let written: String = document
            .call_method0("to_xml_string")
            .unwrap()
            .extract()
            .unwrap();
        assert!(written.contains("listOfSpecies"), "written: {written}");
        assert!(written.contains(r#"id="s""#), "written: {written}");
    });
}

#[test]
fn a_mathml_formula_is_built_and_read_back() {
    Python::attach(|py| {
        let module = module(py);
        let source = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
            <model><listOfCompartments><compartment id="c" constant="true"/></listOfCompartments></model>
        </sbml>"#;
        let document = module
            .getattr("Sbml")
            .unwrap()
            .call_method1("read_str", (source,))
            .unwrap();
        let xml_document = document
            .getattr("element")
            .unwrap()
            .call_method0("document")
            .unwrap();
        let math_node = module.getattr("MathNode").unwrap();
        let times = module
            .getattr("MathOperator")
            .unwrap()
            .getattr("TIMES")
            .unwrap();

        // `k * 2`, built from the typed helpers: a `<ci>` and an integer `<cn>` under an `<apply>`.
        let symbol = math_node.call_method1("ci", (&xml_document, "k")).unwrap();
        let number = math_node
            .call_method1("integer", (&xml_document, 2))
            .unwrap();
        let apply = math_node
            .call_method1(
                "apply",
                (
                    &xml_document,
                    &times,
                    pyo3::types::PyList::new(py, [&symbol, &number]).unwrap(),
                ),
            )
            .unwrap();

        // Attach it to the kinetic law of a new reaction.
        let model = document.getattr("model").unwrap();
        let reactions = model.call_method0("create_reactions").unwrap();
        let reaction = module
            .getattr("Reaction")
            .unwrap()
            .call_method1("new_empty", (&xml_document,))
            .unwrap();
        reaction.setattr("id", "r").unwrap();
        reaction.setattr("reversible", false).unwrap();
        reactions.call_method1("append", (&reaction,)).unwrap();
        let law = reaction.call_method0("create_kinetic_law").unwrap();
        let math = law.call_method0("create_math").unwrap();
        math.call_method1("set_expression", (&apply,)).unwrap();

        // Reading it back gives the same typed tree.
        let expression = math.getattr("expression").unwrap();
        assert_eq!(
            expression
                .getattr("kind")
                .unwrap()
                .str()
                .unwrap()
                .to_string(),
            "apply"
        );
        let children = expression.getattr("children").unwrap();
        assert_eq!(children.len().unwrap(), 3, "operator and two arguments");
        assert_eq!(
            children
                .get_item(1)
                .unwrap()
                .getattr("kind")
                .unwrap()
                .str()
                .unwrap()
                .to_string(),
            "ci"
        );
        let written: String = document
            .call_method0("to_xml_string")
            .unwrap()
            .extract()
            .unwrap();
        assert!(written.contains("<times/>"), "written: {written}");
        assert!(written.contains("<ci>k</ci>"), "written: {written}");
    });
}

#[test]
fn a_cn_reads_its_parts_split_at_the_sep() {
    Python::attach(|py| {
        let module = module(py);
        let source = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
            <model><listOfCompartments><compartment id="c" constant="true"/></listOfCompartments></model>
        </sbml>"#;
        let document = module
            .getattr("Sbml")
            .unwrap()
            .call_method1("read_str", (source,))
            .unwrap();
        let xml_document = document
            .getattr("element")
            .unwrap()
            .call_method0("document")
            .unwrap();
        let math_node = module.getattr("MathNode").unwrap();
        let cn_class = module.getattr("Cn").unwrap();
        let tokens_of = |cn: &Bound<'_, PyAny>| -> Vec<String> {
            cn.getattr("tokens")
                .unwrap()
                .extract::<Vec<String>>()
                .unwrap()
        };
        let payload_of = |cn: &Bound<'_, PyAny>| -> String {
            cn.getattr("payload").unwrap().extract::<String>().unwrap()
        };

        // A two-token number: the split `tokens` keeps is what `payload` concatenates away.
        let rational = math_node
            .call_method1("rational", (&xml_document, 1, 2))
            .unwrap();
        let cn = cn_class
            .call_method1("try_from_element", (rational.getattr("element").unwrap(),))
            .unwrap();
        assert_eq!(tokens_of(&cn), ["1", "2"]);
        assert_eq!(payload_of(&cn), "12");

        let e_notation = math_node
            .call_method1("e_notation", (&xml_document, 1.5, -3))
            .unwrap();
        let cn = cn_class
            .call_method1(
                "try_from_element",
                (e_notation.getattr("element").unwrap(),),
            )
            .unwrap();
        assert_eq!(tokens_of(&cn), ["1.5", "-3"]);
        assert_eq!(payload_of(&cn), "1.5-3");

        // A plain number reads trimmed, like `Ci.symbol`.
        let padded = math_node
            .call_method1("cn", (&xml_document, " 4 "))
            .unwrap();
        let cn = cn_class
            .call_method1("try_from_element", (padded.getattr("element").unwrap(),))
            .unwrap();
        assert_eq!(payload_of(&cn), "4");
        assert_eq!(tokens_of(&cn), ["4"]);

        // Writing two parts puts a `sep` between them; writing one removes it.
        cn.call_method1(
            "set_tokens",
            (pyo3::types::PyList::new(py, ["12", "3"]).unwrap(),),
        )
        .unwrap();
        assert_eq!(tokens_of(&cn), ["12", "3"]);
        cn.call_method1(
            "set_tokens",
            (pyo3::types::PyList::new(py, ["42"]).unwrap(),),
        )
        .unwrap();
        assert_eq!(tokens_of(&cn), ["42"]);
    });
}

#[test]
fn a_malformed_value_raises_instead_of_panicking() {
    Python::attach(|py| {
        let module = module(py);
        // `level` is an integer attribute: the document is well-formed XML but the value does not
        // convert, and the accessor must report that rather than abort the interpreter.
        let source = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="three" version="2"/>"#;
        let document = module
            .getattr("Sbml")
            .unwrap()
            .call_method1("read_str", (source,))
            .unwrap();
        let error = document
            .getattr("level")
            .expect_err("a value that does not parse is an error");
        assert!(
            error.is_instance(py, &py.get_type::<pyo3::exceptions::PyValueError>()),
            "error: {error}"
        );
    });
}

#[test]
fn a_bad_identifier_raises_a_value_error() {
    Python::attach(|py| {
        let module = module(py);
        let document = read(&module, COMPARTMENTS);
        let species = module
            .getattr("Species")
            .unwrap()
            .call_method1("new_empty", (&xml_document(&document),))
            .unwrap();
        // `value_err`: an identifier that does not parse is a Python error, not a panic.
        let error = species
            .setattr("id", "1bad")
            .expect_err("an identifier cannot start with a digit");
        assert!(
            error.is_instance_of::<pyo3::exceptions::PyValueError>(py),
            "{error}"
        );
        species
            .setattr("id", "valid_id")
            .expect("a valid identifier is accepted");
        assert_eq!(
            species.getattr("id").unwrap().extract::<String>().unwrap(),
            "valid_id"
        );
    });
}

#[test]
fn a_cancelled_operation_maps_to_the_cancelled_exception() {
    Python::attach(|py| {
        let module = module(py);
        let source = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"><model/></sbml>"#;
        // A trigger registered on this thread aborts the next long operation. The bindings do not
        // expose the trigger (a Python caller interrupts with a signal), so this test exercises the
        // Rust-side mechanism the Python path uses.
        let trigger = CancelAtomic::new();
        trigger.cancel();
        // The parse consults the triggers registered on the calling thread, so a cancelled trigger
        // turns it into the library's cancellation error ...
        let outcome = cancel_this::on_atomic(trigger.clone(), || {
            biodivine_lib_sbml::Sbml::read_str(source)
        });
        let cancelled = outcome.expect_err("a cancelled operation must not succeed");
        assert!(matches!(
            cancelled,
            biodivine_lib_sbml::SbmlError::Cancelled(_)
        ));
        // ... which the wrapper maps onto the Python exception hierarchy: this is what a Python
        // caller sees when a signal interrupts the call.
        let error = crate::error::to_py_err(cancelled);
        let error_class = module.getattr("SbmlCancelledError").unwrap();
        assert!(error.is_instance(py, &error_class), "error: {error}");
    });
}

#[test]
fn an_unmodelled_level_is_reported_with_a_lint() {
    Python::attach(|py| {
        let module = module(py);
        // Level 1 is published (so the namespace is known) but its object model is not modelled,
        // which must be *said* rather than silently reported as a clean document.
        let source = r#"<sbml xmlns="http://www.sbml.org/sbml/level1" level="1" version="2"><model/></sbml>"#;
        let document = module
            .getattr("Sbml")
            .unwrap()
            .call_method1("read_str", (source,))
            .unwrap();
        let issues = document.call_method0("validate").unwrap();
        let first = issues.get_item(0).unwrap();
        let rule: String = first.getattr("rule").unwrap().extract().unwrap();
        assert_eq!(rule, "unmodelled-level");
    });
}

#[test]
fn the_document_depth_limit_is_the_library_constant() {
    Python::attach(|py| {
        let module = module(py);
        // A caller checks a document against the same limit the validation refuses it at.
        let depth: usize = module
            .getattr("MAX_DOCUMENT_DEPTH")
            .unwrap()
            .extract()
            .unwrap();
        assert_eq!(depth, biodivine_lib_sbml::MAX_DOCUMENT_DEPTH);
    });
}

#[test]
fn every_package_can_be_declared_through_its_namespace_constant() {
    // Every package `package_urls_of` knows, i.e. every package the library models. A Python
    // caller can only pass a namespace the bindings recognize, so a package missing from that
    // table could neither be declared nor asked about.
    let packages = [
        "arrays", "comp", "distrib", "dyn", "fbc", "groups", "layout", "multi", "qual", "req",
    ];
    Python::attach(|py| {
        let module = module(py);
        let source = r#"<?xml version="1.0" encoding="UTF-8"?>
            <sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1">
                <model/>
            </sbml>"#;
        let document = module
            .getattr("Sbml")
            .unwrap()
            .call_method1("read_str", (source,))
            .expect("the document parses");
        for package in packages {
            assert!(biodivine_lib_sbml::package_urls_of(package).is_some());
            let constant = format!("NS_{}", package.to_uppercase());
            let (prefix, url): (String, String) = module
                .getattr(constant.as_str())
                .unwrap_or_else(|_| panic!("the module publishes `{constant}`"))
                .extract()
                .expect("a namespace constant is a (prefix, url) pair");
            assert_eq!(prefix, package);
            document
                .call_method1("activate_package", ((&prefix, &url),))
                .unwrap_or_else(|error| panic!("`{package}` can be declared: {error}"));
            let declared: String = document
                .call_method1("declared_package_prefix", ((&prefix, &url),))
                .unwrap()
                .extract()
                .unwrap();
            assert_eq!(declared, package);
            let declares: bool = document
                .call_method1("declares_package", ((&prefix, &url),))
                .unwrap()
                .extract()
                .unwrap();
            assert!(declares, "`{package}` is reported as declared");
            let modelled: bool = document
                .call_method1("declares_modelled_package", ((&prefix, &url),))
                .unwrap()
                .extract()
                .unwrap();
            assert!(
                modelled,
                "`{package}` is reported as a modelled package once declared"
            );
        }

        // The conventional tuple identifies FBC even when the document binds V3 under an alias.
        let version_three = biodivine_lib_sbml::FBC_NAMESPACE_URLS[2];
        let source = format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                xmlns:flux="{version_three}" flux:required="false" level="3" version="2"/>"#
        );
        let document = read(&module, &source);
        let namespace = (biodivine_lib_sbml::NS_FBC,);
        let declares: bool = document
            .call_method1("declares_package", namespace)
            .unwrap()
            .extract()
            .unwrap();
        let modelled: bool = document
            .call_method1("declares_modelled_package", namespace)
            .unwrap()
            .extract()
            .unwrap();
        assert!(declares);
        assert!(!modelled);
    });
}

#[test]
fn the_namespace_constants_are_the_library_values() {
    Python::attach(|py| {
        let module = module(py);
        let mut namespaces = 0;
        let mut packages = 0;
        for (name, value) in module.dict().iter() {
            let name: String = name.extract().expect("a module key is a string");
            if !name.starts_with("NS_") {
                continue;
            }
            namespaces += 1;
            let (prefix, url): (String, String) = value
                .extract()
                .expect("a namespace constant is a (prefix, url) pair");
            // The URL is the library's own value for that namespace: a package's is the URL the
            // library writes with, and the remaining namespaces are its URL constants.
            if url == biodivine_lib_sbml::URL_SBML_CORE {
                assert_eq!(prefix, "", "{name} is the core namespace");
            } else if url.is_empty() {
                assert_eq!(name, "NS_EMPTY", "{name} is the empty namespace");
            } else if [
                biodivine_lib_sbml::URL_HTML,
                biodivine_lib_sbml::URL_MATHML,
                biodivine_lib_sbml::URL_XSI,
                biodivine_lib_sbml::URL_RDF,
                biodivine_lib_sbml::URL_BQBIOL,
                biodivine_lib_sbml::URL_BQMODEL,
                biodivine_lib_sbml::URL_DUBLIN_CORE,
            ]
            .contains(&url.as_str())
            {
                let expected = if url == biodivine_lib_sbml::URL_XSI {
                    "xsi"
                } else if url == biodivine_lib_sbml::URL_RDF {
                    "rdf"
                } else if url == biodivine_lib_sbml::URL_BQBIOL {
                    "bqbiol"
                } else if url == biodivine_lib_sbml::URL_BQMODEL {
                    "bqmodel"
                } else if url == biodivine_lib_sbml::URL_DUBLIN_CORE {
                    "dc"
                } else {
                    ""
                };
                assert_eq!(prefix, expected, "{name} is an XML namespace");
            } else {
                assert_eq!(
                    biodivine_lib_sbml::written_url_of(&prefix),
                    Some(url.as_str()),
                    "{name} is not the URL the library writes with `{prefix}`"
                );
            }
            // The four module functions answer about the pair.
            let urls: Option<Vec<String>> = module
                .getattr("package_urls_of")
                .unwrap()
                .call1((&prefix,))
                .unwrap()
                .extract()
                .unwrap();
            if let Some(urls) = urls {
                packages += 1;
                assert!(
                    urls.contains(&url),
                    "{name}: `{url}` is not one of the package's URLs {urls:?}"
                );
                let is_of: bool = module
                    .getattr("is_package_namespace_of")
                    .unwrap()
                    .call1((&url, &prefix))
                    .unwrap()
                    .extract()
                    .unwrap();
                assert!(is_of, "{name} is a namespace of `{prefix}`");
                let of_url: Option<String> = module
                    .getattr("package_of_namespace_url")
                    .unwrap()
                    .call1((&url,))
                    .unwrap()
                    .extract()
                    .unwrap();
                assert_eq!(of_url.as_deref(), Some(prefix.as_str()), "{name}");
                let written: Option<String> = module
                    .getattr("written_url_of")
                    .unwrap()
                    .call1((&prefix,))
                    .unwrap()
                    .extract()
                    .unwrap();
                assert_eq!(written.as_deref(), Some(url.as_str()), "{name}");
            }
        }
        assert_eq!(
            namespaces, 19,
            "the module publishes the fifteen namespaces a document accepts plus the four \
             qualifier namespaces (RDF, bqbiol, bqmodel, Dublin Core)"
        );
        assert_eq!(packages, 10, "ten of them are SBML packages");

        // The `None` side of the same four functions: a prefix the library publishes no URL set
        // for is not a package namespace, and neither the URL nor the prefix resolves to one.
        let (_, html_url): (String, String) = module.getattr("NS_HTML").unwrap().extract().unwrap();
        let urls: Option<Vec<String>> = module
            .getattr("package_urls_of")
            .unwrap()
            .call1(("html",))
            .unwrap()
            .extract()
            .unwrap();
        assert_eq!(urls, None, "`html` is not a package prefix");
        let is_of: bool = module
            .getattr("is_package_namespace_of")
            .unwrap()
            .call1((&html_url, "html"))
            .unwrap()
            .extract()
            .unwrap();
        assert!(!is_of, "the HTML namespace is not a package namespace");
        let of_url: Option<String> = module
            .getattr("package_of_namespace_url")
            .unwrap()
            .call1((&html_url,))
            .unwrap()
            .extract()
            .unwrap();
        assert_eq!(of_url, None, "the HTML namespace belongs to no package");
        let written: Option<String> = module
            .getattr("written_url_of")
            .unwrap()
            .call1(("html",))
            .unwrap()
            .extract()
            .unwrap();
        assert_eq!(written, None, "`html` has no written URL");

        // The published URL sets are the library's own lists.
        let root: Vec<String> = module
            .getattr("SBML_ROOT_NAMESPACES")
            .unwrap()
            .extract()
            .unwrap();
        let root: Vec<&str> = root.iter().map(String::as_str).collect();
        assert_eq!(root, biodivine_lib_sbml::SBML_ROOT_NAMESPACES);
        for (name, value) in module.dict().iter() {
            let name: String = name.extract().expect("a module key is a string");
            let Some(stem) = name.strip_suffix("_NAMESPACE_URLS") else {
                continue;
            };
            let python: Vec<String> = value.extract().expect("a URL set is a list of strings");
            let prefix = stem.to_lowercase();
            let library = biodivine_lib_sbml::package_urls_of(&prefix)
                .unwrap_or_else(|| panic!("the library publishes the URL set of `{prefix}`"));
            assert_eq!(python, library, "{name} is the URL set of `{prefix}`");
        }
    });
}

/// The public type registry reaches Python as data: every row, looked up by name and by
/// path, and dispatch to the most specific type of one element.
#[test]
fn the_type_registry_is_readable_as_data() {
    Python::attach(|py| {
        let module = module(py);
        let rows = module.getattr("object_types").unwrap().call0().unwrap();
        let count: usize = rows.len().unwrap();
        assert_eq!(
            count,
            biodivine_lib_sbml::xml::object_types().len(),
            "one Python row per Rust registry row"
        );
        let species = module
            .getattr("object_type")
            .unwrap()
            .call1(("Species",))
            .unwrap();
        assert_eq!(
            species
                .getattr("type_name")
                .unwrap()
                .extract::<String>()
                .unwrap(),
            "Species"
        );
        assert_eq!(
            species
                .getattr("element_names")
                .unwrap()
                .extract::<Vec<String>>()
                .unwrap(),
            ["species"]
        );
        assert_eq!(
            species
                .getattr("package")
                .unwrap()
                .extract::<String>()
                .unwrap(),
            "core"
        );
        assert_eq!(
            species
                .getattr("supertype")
                .unwrap()
                .extract::<Option<String>>()
                .unwrap(),
            None
        );
        let by_path = module
            .getattr("object_type_by_path")
            .unwrap()
            .call1(("biodivine_lib_sbml::layout::CubicBezier",))
            .unwrap();
        assert_eq!(
            by_path
                .getattr("xsi_type")
                .unwrap()
                .extract::<Option<String>>()
                .unwrap(),
            Some("CubicBezier".to_string())
        );
        assert_eq!(
            by_path
                .getattr("supertype")
                .unwrap()
                .extract::<Option<String>>()
                .unwrap(),
            Some("LineSegment".to_string())
        );
        assert!(
            module
                .getattr("object_type")
                .unwrap()
                .call1(("NoSuchType",))
                .unwrap()
                .is_none(),
            "an unknown type name answers None"
        );

        // Dispatch on a real element: a species element is a Species, not the FbcSpecies
        // view over it, and the matching list says both.
        let document = read(&module, COMPARTMENTS);
        let compartment = document
            .getattr("model")
            .unwrap()
            .getattr("compartments")
            .unwrap()
            .get_item(0)
            .unwrap();
        let element = compartment.getattr("element").unwrap();
        let most = module
            .getattr("most_specific_type")
            .unwrap()
            .call1((&element,))
            .unwrap();
        assert_eq!(
            most.getattr("type_name")
                .unwrap()
                .extract::<String>()
                .unwrap(),
            "Compartment"
        );
        let matching = module
            .getattr("matching_types")
            .unwrap()
            .call1((&element,))
            .unwrap();
        assert_eq!(matching.len().unwrap(), 1, "only Compartment accepts it");
    });
}

/// A document with a model and three compartments, `c1`, `c2`, `c3`.
const COMPARTMENTS: &str = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"><model><listOfCompartments><compartment id="c1" constant="true"/><compartment id="c2" constant="true"/><compartment id="c3" constant="true"/></listOfCompartments></model></sbml>"#;

/// Reads `source` through the module's `Sbml.read_str`.
fn read<'py>(module: &Bound<'py, PyModule>, source: &str) -> Bound<'py, PyAny> {
    module
        .getattr("Sbml")
        .unwrap()
        .call_method1("read_str", (source,))
        .expect("the test document parses")
}

/// The XML DOM document behind an SBML wrapper.
fn xml_document<'py>(document: &Bound<'py, PyAny>) -> Bound<'py, PyAny> {
    document
        .getattr("element")
        .unwrap()
        .call_method0("document")
        .unwrap()
}

/// The `id` of a wrapper.
fn id_of(item: &Bound<'_, PyAny>) -> String {
    item.getattr("id").unwrap().extract().unwrap()
}

/// The `id`s of every item of a list, in order.
fn ids(list: &Bound<'_, PyAny>) -> Vec<String> {
    list.try_iter()
        .unwrap()
        .map(|item| id_of(&item.unwrap()))
        .collect()
}

#[test]
fn the_list_is_a_python_sequence() {
    Python::attach(|py| {
        let module = module(py);
        let document = read(&module, COMPARTMENTS);
        let list = document
            .getattr("model")
            .unwrap()
            .getattr("compartments")
            .unwrap();
        assert_eq!(list.len().unwrap(), 3);

        // F-09: an item read from the list is `in` it, although two reads are different wrappers.
        let first = list.get_item(0).unwrap();
        assert!(!first.is(list.get_item(0).unwrap()), "a read wraps afresh");
        assert!(list.contains(&first).unwrap(), "x[0] in x");
        // A value of another class is simply not a member.
        assert!(!list
            .contains(module.getattr("MAX_DOCUMENT_DEPTH").unwrap())
            .unwrap());

        // F-10: every index-taking method agrees on negative indices.
        assert_eq!(id_of(&list.get_item(-1).unwrap()), "c3");
        // An element is in the tree once, so an item that is assigned moves instead of being
        // duplicated: c1 leaves position 0 and takes the assigned position.
        list.set_item(-1, &first).unwrap();
        assert_eq!(ids(&list), ["c2", "c1"]);
        list.del_item(-1).unwrap();
        assert_eq!(ids(&list), ["c2"]);
        list.call_method1("insert", (-100, &first)).unwrap();
        assert_eq!(ids(&list), ["c1", "c2"]);
        list.call_method1("insert", (100, &first)).unwrap();
        assert_eq!(ids(&list), ["c2", "c1"]);
        assert!(list.get_item(-3).is_err(), "an out-of-range index raises");
        // An item of another document is refused with a ValueError, not a PanicException.
        let foreign = read(&module, COMPARTMENTS)
            .getattr("model")
            .unwrap()
            .getattr("compartments")
            .unwrap()
            .get_item(0)
            .unwrap();
        let error = list
            .call_method1("insert", (0, &foreign))
            .expect_err("another document's item cannot be inserted");
        assert!(error.is_instance_of::<pyo3::exceptions::PyValueError>(py));

        // `append` goes through the same checks: an existing item moves, a foreign one is refused.
        list.call_method1("append", (&list.get_item(0).unwrap(),))
            .unwrap();
        assert_eq!(ids(&list), ["c1", "c2"]);
        let error = list
            .call_method1("append", (&foreign,))
            .expect_err("another document's item cannot be appended");
        assert!(error.is_instance_of::<pyo3::exceptions::PyValueError>(py));
        assert_eq!(ids(&list), ["c1", "c2"]);

        // A failed assignment leaves the list unchanged: the old item is not detached.
        let error = list
            .set_item(0, 1)
            .expect_err("an int is not an item of the list");
        assert!(error.is_instance_of::<pyo3::exceptions::PyTypeError>(py));
        assert_eq!(ids(&list), ["c1", "c2"]);
        let error = list
            .set_item(0, &foreign)
            .expect_err("another document's item cannot be assigned");
        assert!(error.is_instance_of::<pyo3::exceptions::PyValueError>(py));
        assert_eq!(ids(&list), ["c1", "c2"]);

        // A fresh list for the read-only semantics below.
        let document = read(&module, COMPARTMENTS);
        let list = document
            .getattr("model")
            .unwrap()
            .getattr("compartments")
            .unwrap();

        // F-11: slicing, including a step and a negative step, returns a plain snapshot list.
        let sliced = list.get_item(PySlice::new(py, 0, 2, 1)).unwrap();
        assert!(sliced.cast::<PyList>().is_ok(), "a slice is a list");
        assert_eq!(sliced.len().unwrap(), 2);
        let reversed = list
            .get_item(py.eval(c"slice(None, None, -1)", None, None).unwrap())
            .unwrap();
        assert_eq!(ids(&reversed), ["c3", "c2", "c1"]);
        let large_step = list.get_item(PySlice::new(py, 1, 3, isize::MAX)).unwrap();
        assert_eq!(ids(&large_step), ["c2"]);
        let negative_step = list.get_item(PySlice::new(py, 2, 0, isize::MIN)).unwrap();
        assert_eq!(ids(&negative_step), ["c3"]);
        assert_eq!(
            list.get_item(PySlice::new(py, 0, 0, 1))
                .unwrap()
                .len()
                .unwrap(),
            0
        );
        assert!(list.get_item("x").is_err(), "a non-index raises TypeError");

        // F-12: iteration is a snapshot - appending during the loop does not extend it.
        let new = module
            .getattr("Compartment")
            .unwrap()
            .call_method1("new_empty", (&xml_document(&document),))
            .unwrap();
        new.setattr("id", "c4").unwrap();
        new.setattr("constant", true).unwrap();
        let iterator = list.call_method0("__iter__").unwrap();
        list.call_method1("append", (&new,)).unwrap();
        assert_eq!(
            iterator.try_iter().unwrap().count(),
            3,
            "the iterator is the snapshot"
        );
        assert_eq!(list.len().unwrap(), 4);
    });
}

#[test]
fn a_cyclic_list_edit_preserves_the_document() {
    Python::attach(|py| {
        let module = module(py);
        let document = read(&module, COMPARTMENTS);
        let xml = xml_document(&document);
        let association = module.getattr("Association").unwrap();
        let operand = |class| {
            let node = module
                .getattr(class)
                .unwrap()
                .call_method1("new_empty", (&xml,))
                .unwrap();
            let wrapped = association
                .call_method1("try_from_element", (node.getattr("element").unwrap(),))
                .unwrap();
            (node, wrapped)
        };
        let (outer, ancestor) = operand("Or");
        let (inner, inner_operand) = operand("And");
        let (_, leaf) = operand("GeneProductRef");
        let outer_list = outer.getattr("associations").unwrap();
        let inner_list = inner.getattr("associations").unwrap();
        outer_list.call_method1("append", (inner_operand,)).unwrap();
        inner_list.call_method1("append", (&leaf,)).unwrap();

        for result in [
            inner_list.set_item(0, &ancestor),
            inner_list.call_method1("append", (&ancestor,)).map(drop),
            inner_list.call_method1("insert", (0, &ancestor)).map(drop),
        ] {
            let error = result.expect_err("an ancestor cannot become an operand");
            assert!(error.is_instance_of::<pyo3::exceptions::PyValueError>(py));
        }
        assert_eq!(outer_list.len().unwrap(), 1);
        assert_eq!(inner_list.len().unwrap(), 1);
        assert!(inner_list.contains(&leaf).unwrap());
    });
}

/// A document whose compartment list exists but is empty.
const NO_COMPARTMENTS: &str = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"><model><listOfCompartments/></model></sbml>"#;

#[test]
fn an_empty_list_keeps_the_sequence_semantics() {
    Python::attach(|py| {
        let module = module(py);
        let document = read(&module, NO_COMPARTMENTS);
        let list = document
            .getattr("model")
            .unwrap()
            .getattr("compartments")
            .unwrap();
        assert_eq!(list.len().unwrap(), 0);
        // `in` answers False instead of raising, for a value of another class as well.
        assert!(!list
            .contains(module.getattr("MAX_DOCUMENT_DEPTH").unwrap())
            .unwrap());
        // Every index form is out of range, and each raises IndexError instead of panicking.
        for index in [0, -1] {
            let error = list.get_item(index).expect_err("an empty list has no item");
            assert!(
                error.is_instance_of::<pyo3::exceptions::PyIndexError>(py),
                "index {index}: {error}"
            );
        }
        // Slicing answers an empty plain list, in both directions ...
        for slice in [
            PySlice::new(py, 0, 1, 1).into_any(),
            py.eval(c"slice(None, None, -1)", None, None).unwrap(),
        ] {
            let sliced = list.get_item(slice).unwrap();
            assert!(sliced.cast::<PyList>().is_ok(), "a slice is a list");
            assert_eq!(sliced.len().unwrap(), 0);
        }
        // ... iteration is empty ...
        assert_eq!(list.try_iter().unwrap().count(), 0);
        // ... `pop` raises IndexError ...
        let error = list.call_method0("pop").expect_err("nothing to pop");
        assert!(error.is_instance_of::<pyo3::exceptions::PyIndexError>(py));
        // ... and `repr` and `clear` still answer.
        assert!(!list.repr().unwrap().to_string().is_empty());
        list.call_method0("clear").unwrap();
        assert_eq!(list.len().unwrap(), 0);
    });
}

/// `pop` takes the last item, and an index (negative counting from the end) takes that
/// item; `clear` empties a non-empty list, and a deletion past the end raises.
#[test]
fn a_list_pops_and_clears_its_items() {
    Python::attach(|py| {
        let module = module(py);
        let document = read(&module, COMPARTMENTS);
        let list = document
            .getattr("model")
            .unwrap()
            .getattr("compartments")
            .unwrap();
        assert_eq!(ids(&list), ["c1", "c2", "c3"]);

        let popped = list.call_method0("pop").unwrap();
        assert_eq!(id_of(&popped), "c3");
        assert_eq!(ids(&list), ["c1", "c2"]);

        let popped = list.call_method1("pop", (0,)).unwrap();
        assert_eq!(id_of(&popped), "c1");
        assert_eq!(ids(&list), ["c2"]);

        let popped = list.call_method1("pop", (-1,)).unwrap();
        assert_eq!(id_of(&popped), "c2");
        assert_eq!(list.len().unwrap(), 0);

        let document = read(&module, COMPARTMENTS);
        let list = document
            .getattr("model")
            .unwrap()
            .getattr("compartments")
            .unwrap();
        let error = list.del_item(5).expect_err("past the end");
        assert!(error.is_instance_of::<pyo3::exceptions::PyIndexError>(py));
        assert_eq!(ids(&list), ["c1", "c2", "c3"]);
        list.call_method0("clear").unwrap();
        assert_eq!(list.len().unwrap(), 0);
        assert_eq!(ids(&list), Vec::<String>::new());
    });
}

#[test]
fn the_math_expression_is_a_writable_property() {
    Python::attach(|py| {
        let module = module(py);
        let document = read(&module, COMPARTMENTS);
        let xml_document = xml_document(&document);
        let math = module
            .getattr("Math")
            .unwrap()
            .call_method1("new_empty", (&xml_document,))
            .unwrap();
        let node = module
            .getattr("MathNode")
            .unwrap()
            .call_method1("ci", (&xml_document, "x"))
            .unwrap();
        // F-16: the property is writable, like every generated property.
        math.setattr("expression", &node).unwrap();
        assert_eq!(
            math.getattr("expression")
                .unwrap()
                .getattr("element_name")
                .unwrap()
                .extract::<String>()
                .unwrap(),
            "ci"
        );
        // The method spelling stays as an alias while `BINDINGS.md` names it.
        math.call_method1("set_expression", (&node,)).unwrap();
    });
}

/// The content setters write formulas, notes and annotations from source text:
/// `set_math_infix` on a formula site, and the `SBase` `set_notes_from_xhtml` /
/// `set_annotation_from_xml` on any object, with malformed source refused.
#[test]
fn the_content_setters_write_math_notes_and_annotations_from_text() {
    Python::attach(|py| {
        let module = module(py);
        let document = read(
            &module,
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"><model id="m"><listOfCompartments><compartment id="c" constant="true"/></listOfCompartments><listOfReactions><reaction id="r" reversible="false"><kineticLaw/></reaction></listOfReactions></model></sbml>"#,
        );
        let model = document.getattr("model").unwrap();
        let kinetic_law = model
            .getattr("reactions")
            .unwrap()
            .get_item(0)
            .unwrap()
            .getattr("kinetic_law")
            .unwrap();
        kinetic_law
            .call_method1("set_math_infix", ("k * S",))
            .unwrap();
        assert!(!kinetic_law.getattr("math").unwrap().is_none());
        assert!(kinetic_law
            .call_method1("set_math_infix", ("k *",))
            .is_err());
        assert!(model
            .call_method1("set_notes_from_xhtml", ("<p>hello</p>",))
            .is_ok());
        assert!(!model.getattr("notes").unwrap().is_none());
        assert!(model
            .call_method1("set_notes_from_xhtml", ("<p>unclosed",))
            .is_err());
        assert!(model
            .call_method1(
                "set_annotation_from_xml",
                (r#"<annotation><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="urn:x"/></rdf:RDF></annotation>"#,),
            )
            .is_ok());
        assert!(!model.getattr("annotation").unwrap().is_none());
        assert!(model
            .call_method1("set_annotation_from_xml", ("<foo/>",))
            .is_err());
        // Math.from_infix builds a detached formula from text.
        let xml_document = xml_document(&document);
        let formula = module
            .getattr("Math")
            .unwrap()
            .call_method1("from_infix", (&xml_document, "2 * x"))
            .unwrap();
        assert_eq!(
            formula
                .getattr("expression")
                .unwrap()
                .getattr("element_name")
                .unwrap()
                .extract::<String>()
                .unwrap(),
            "apply"
        );
    });
}

#[test]
fn issues_and_descriptors_are_constructed_by_calling_the_class() {
    Python::attach(|py| {
        let module = module(py);
        let document = read(&module, COMPARTMENTS);
        let element = document.getattr("element").unwrap();
        let core = module.getattr("RuleSet").unwrap().getattr("CORE").unwrap();
        let rule: String = core
            .call_method0("rules")
            .unwrap()
            .get_item(0)
            .unwrap()
            .getattr("id")
            .unwrap()
            .extract()
            .unwrap();

        // F-17: `SbmlIssue(...)` is the constructor, and `SbmlIssue.new(...)` stays as an alias.
        let issue = module
            .getattr("SbmlIssue")
            .unwrap()
            .call1((rule.as_str(), &element, "a message"))
            .unwrap();
        assert_eq!(
            issue.getattr("rule").unwrap().extract::<String>().unwrap(),
            rule
        );
        module
            .getattr("SbmlIssue")
            .unwrap()
            .getattr("new")
            .unwrap()
            .call1((rule.as_str(), &element, "a message"))
            .unwrap();

        // F-17 and F-29: the descriptor is constructed the same way, and its docstring says that
        // the two strings are interned.
        let kind = module
            .getattr("RuleKind")
            .unwrap()
            .getattr("SPEC_RULE")
            .unwrap();
        let severity = module
            .getattr("SbmlIssueSeverity")
            .unwrap()
            .getattr("ERROR")
            .unwrap();
        let descriptor = module
            .getattr("RuleDescriptor")
            .unwrap()
            .call1(("x-rule", &kind, &severity, "a summary"))
            .unwrap();
        assert_eq!(
            descriptor
                .getattr("id")
                .unwrap()
                .extract::<String>()
                .unwrap(),
            "x-rule"
        );
        module
            .getattr("RuleDescriptor")
            .unwrap()
            .getattr("new")
            .unwrap()
            .call1(("x-rule", &kind, &severity, "a summary"))
            .unwrap();
        let doc: String = module
            .getattr("RuleDescriptor")
            .unwrap()
            .getattr("__doc__")
            .unwrap()
            .extract()
            .unwrap();
        assert!(doc.contains("leaks"), "docstring: {doc}");
    });
}

/// A Level 3 Version 2 document with one validity error (the compartment lacks the required
/// `constant`, rule `20517`) and one library lint (the `qual` namespace is declared and never used,
/// `unused-namespace`).
const PROFILE_DOCUMENT: &str = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" xmlns:qual="http://www.sbml.org/sbml/level3/version1/qual/version1" level="3" version="2"><model><listOfCompartments><compartment id="c" units="dimensionless"/></listOfCompartments></model></sbml>"#;

#[test]
fn rule_categories_and_validation_profiles_filter_the_report() {
    Python::attach(|py| {
        let module = module(py);
        let namespace = pyo3::types::PyDict::new(py);
        namespace.set_item("sbml", &module).unwrap();
        namespace.set_item("SOURCE", PROFILE_DOCUMENT).unwrap();
        py.run(
            c"
Category = sbml.RuleCategory
Profile = sbml.ValidationProfile

# The four categories are hashable values with an upper-case name.
categories = [Category.VALIDATION, Category.CONSISTENCY, Category.MODELING, Category.DIAGNOSTIC]
assert [c.name for c in categories] == ['VALIDATION', 'CONSISTENCY', 'MODELING', 'DIAGNOSTIC']
assert repr(Category.MODELING) == 'RuleCategory.MODELING'
assert len(set(categories)) == 4 and Category.MODELING == Category.MODELING

# Every descriptor of the table states a category; a lint is a diagnostic.
for rule in sbml.RuleSet.CORE.rules():
    assert rule.category in categories, rule.id
    if rule.kind == sbml.RuleKind.LIBRARY_LINT:
        assert rule.category == Category.DIAGNOSTIC, rule.id
assert sbml.RuleSet.CORE.get('20517').category == Category.VALIDATION

# The named profiles, and the refusal of any other name.
for name in ['validity', 'recommended', 'complete']:
    assert isinstance(Profile.named(name), Profile), name
try:
    Profile.named('everything')
    raise AssertionError('an unknown profile name is refused')
except ValueError:
    pass

# The default constructor and validate() are the recommended profile: it leaves out the
# undeclared-unit rules and nothing else.
unit_rule = sbml.RuleDescriptor('20702', sbml.RuleKind.SPEC_RULE,
                                sbml.SbmlIssueSeverity.WARNING, 'x').with_category(Category.MODELING)
assert unit_rule.category == Category.MODELING
assert not Profile().includes(unit_rule)
assert not Profile.recommended().includes(unit_rule)
assert Profile.complete().includes(unit_rule)
assert not Profile.validity().includes(unit_rule)
assert Profile.validity().with_category(Category.MODELING).includes(unit_rule)
# A rule setting beats a category setting.
assert Profile.complete().without_category(Category.MODELING).with_rule('20702').includes(unit_rule)

document = sbml.Sbml.read_str(SOURCE)
rules = lambda issues: [issue.rule for issue in issues]
complete = document.validate_profile(Profile.complete())
assert '20517' in rules(complete) and 'unused-namespace' in rules(complete), rules(complete)
assert rules(document.validate()) == rules(complete)
assert rules(document.validate_profile(Profile())) == rules(complete)
lint = [issue for issue in complete if issue.rule == 'unused-namespace'][0]
assert lint.category == Category.DIAGNOSTIC
assert [i for i in complete if i.rule == '20517'][0].category == Category.VALIDATION

# A filtered report is the complete report minus the excluded rules, in the same order.
without_lints = document.validate_profile(Profile.complete().without_category(Category.DIAGNOSTIC))
assert rules(without_lints) == [r for r in rules(complete) if r != 'unused-namespace']
without_rule = document.validate_profile(Profile.validity().without_rule('20517'))
assert rules(without_rule) == [r for r in rules(complete) if r != '20517']
",
            None,
            Some(&namespace),
        )
        .expect("the categories and the profiles behave as the Rust API states");
    });
}

#[test]
fn the_operator_arity_is_a_math_arity_value() {
    Python::attach(|py| {
        let module = module(py);
        let operator = module.getattr("MathOperator").unwrap();
        let arity_class = module.getattr("MathArity").unwrap();
        let plus = operator.getattr("PLUS").unwrap();
        let arity = plus.getattr("arity").unwrap();
        // F-18: this equality is the test that would have caught the old `str` return.
        assert!(arity
            .is_instance(&arity_class)
            .expect("MathArity is a class"));
        assert!(arity
            .eq(arity_class.getattr("NARY").unwrap())
            .expect("equality works"));
        assert_eq!(arity.str().unwrap().to_string(), "nary");
        for operator in operator.getattr("ALL").unwrap().try_iter().unwrap() {
            let arity = operator.unwrap().getattr("arity").unwrap();
            assert!(arity.is_instance(&arity_class).unwrap());
        }
    });
}

#[test]
fn the_value_classes_are_hashable_and_math_node_is_not() {
    Python::attach(|py| {
        let module = module(py);
        let namespace = pyo3::types::PyDict::new(py);
        namespace.set_item("sbml", &module).unwrap();
        py.run(
            c"
values = [sbml.MathOperator.PLUS, sbml.MathConstant.PI, sbml.MathSymbol.TIME,
          sbml.MathArity.NARY, sbml.MathNodeKind.CI, sbml.RuleKind.SPEC_RULE,
          sbml.SbmlIssueSeverity.ERROR]
for value in values:
    assert isinstance(hash(value), int), value
    assert {value: 1}[value] == 1, value
    assert value in {value}, value
assert hash(sbml.MathOperator.from_name('plus')) == hash(sbml.MathOperator.PLUS)
assert len({sbml.MathOperator.PLUS, sbml.MathOperator.from_name('plus')}) == 1
assert hash(sbml.MathArity.UNARY) == hash(sbml.MathArity.UNARY)
",
            None,
            Some(&namespace),
        )
        .expect("the seven value classes hash consistently with equality");

        // F-19's decision: MathNode stays unhashable, because it is a mutable view.
        let document = read(&module, COMPARTMENTS);
        let node = module
            .getattr("MathNode")
            .unwrap()
            .call_method1("ci", (&xml_document(&document), "x"))
            .unwrap();
        let error = node.hash().expect_err("a MathNode is not hashable");
        assert!(error.is_instance_of::<pyo3::exceptions::PyTypeError>(py));
    });
}

#[test]
fn a_declared_package_prefix_raises_for_an_undeclared_package() {
    Python::attach(|py| {
        let module = module(py);
        let document = read(&module, COMPARTMENTS);
        let namespace = module.getattr("NS_FBC").unwrap();
        // F-22: the docstring promised `None`, but an undeclared package raises.
        let error = document
            .call_method1("declared_package_prefix", (&namespace,))
            .expect_err("the package is not declared");
        assert!(error.is_instance_of::<pyo3::exceptions::PyValueError>(py));
        // An unknown namespace is refused by name.
        let error = document
            .call_method1("activate_package", (("no-such-prefix", "no-such-url"),))
            .expect_err("the namespace is unknown");
        assert!(error.is_instance_of::<pyo3::exceptions::PyValueError>(py));
    });
}

#[test]
fn the_all_attributes_are_tuples() {
    Python::attach(|py| {
        let module = module(py);
        for class in ["MathOperator", "MathConstant", "MathSymbol"] {
            let all = module.getattr(class).unwrap().getattr("ALL").unwrap();
            assert!(
                all.is_instance_of::<pyo3::types::PyTuple>(),
                "{class}.ALL is a tuple"
            );
            assert!(all.len().unwrap() > 0);
            // F-33: a tuple has no `append`/`pop`, so a reader cannot corrupt the class attribute.
            assert!(all.getattr("append").is_err());
        }
    });
}

#[test]
fn the_repr_of_an_unparseable_document_does_not_raise() {
    Python::attach(|py| {
        let module = module(py);
        // `level="three"` is well-formed XML with a value that does not parse; the document is
        // readable, and `level` raises when it is read.
        let source = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="three" version="2"/>"#;
        let document = read(&module, source);
        assert!(document.getattr("level").is_err());
        // F-34: `repr` must still answer.
        let repr = document.repr().expect("repr never raises");
        assert!(repr.to_string().contains("<invalid>"), "repr: {repr}");
    });
}

#[test]
fn the_reprs_of_the_hand_written_classes_name_them() {
    Python::attach(|py| {
        let module = module(py);
        let document = read(&module, COMPARTMENTS);
        assert_eq!(
            document.repr().unwrap().to_string(),
            "Sbml(level=3, version=2, model)"
        );
        assert_eq!(
            document
                .getattr("model")
                .unwrap()
                .getattr("compartments")
                .unwrap()
                .repr()
                .unwrap()
                .to_string(),
            "SbmlList[Compartment](3 items)"
        );
        assert_eq!(
            module
                .getattr("RuleSet")
                .unwrap()
                .getattr("CORE")
                .unwrap()
                .repr()
                .unwrap()
                .to_string(),
            format!(
                "RuleSet({} rules)",
                module
                    .getattr("RuleSet")
                    .unwrap()
                    .getattr("CORE")
                    .unwrap()
                    .call_method0("rules")
                    .unwrap()
                    .len()
                    .unwrap()
            )
        );
        // The value classes name themselves and their variant.
        assert_eq!(
            module
                .getattr("RuleKind")
                .unwrap()
                .getattr("SPEC_RULE")
                .unwrap()
                .repr()
                .unwrap()
                .to_string(),
            "RuleKind.SPEC_RULE"
        );
        assert_eq!(
            module
                .getattr("SbmlIssueSeverity")
                .unwrap()
                .getattr("ERROR")
                .unwrap()
                .repr()
                .unwrap()
                .to_string(),
            "SbmlIssueSeverity.ERROR"
        );
    });
}

#[test]
fn a_document_reads_and_writes_a_pathlib_path() {
    Python::attach(|py| {
        let module = module(py);
        let document = read(&module, COMPARTMENTS);
        let path =
            std::env::temp_dir().join(format!("biodivine-cs28-{}-path.sbml", std::process::id()));
        let pathlib = py.import("pathlib").unwrap();
        let py_path = pathlib
            .getattr("Path")
            .unwrap()
            .call1((path.to_str().unwrap(),))
            .unwrap();
        // F-36: a `pathlib.Path` is a path-like object.
        document.call_method1("write_path", (&py_path,)).unwrap();
        let read_back = module
            .getattr("Sbml")
            .unwrap()
            .call_method1("read_path", (&py_path,))
            .unwrap();
        assert_eq!(
            read_back
                .call_method0("to_xml_string")
                .unwrap()
                .extract::<String>()
                .unwrap(),
            document
                .call_method0("to_xml_string")
                .unwrap()
                .extract::<String>()
                .unwrap()
        );
        std::fs::remove_file(&path).ok();
    });
}

#[test]
fn the_value_enum_names_are_attributes() {
    Python::attach(|py| {
        let module = module(py);
        // F-40: `enum.Enum` carries `name` as an attribute; these classes now agree.
        assert_eq!(
            module
                .getattr("RuleKind")
                .unwrap()
                .getattr("SPEC_RULE")
                .unwrap()
                .getattr("name")
                .unwrap()
                .extract::<String>()
                .unwrap(),
            "SPEC_RULE"
        );
        assert_eq!(
            module
                .getattr("SbmlIssueSeverity")
                .unwrap()
                .getattr("ERROR")
                .unwrap()
                .getattr("name")
                .unwrap()
                .extract::<String>()
                .unwrap(),
            "ERROR"
        );
    });
}

#[test]
fn a_signal_error_wins_over_the_cancelled_result() {
    Python::attach(|py| {
        let signal = pyo3::exceptions::PyKeyboardInterrupt::new_err("interrupted");
        let outcome: std::thread::Result<biodivine_lib_sbml::SbmlResult<()>> = Ok(Ok(()));
        let error = crate::interrupt::signal_outcome(signal, outcome)
            .expect_err("the signal exception wins");
        assert!(error.is_instance_of::<pyo3::exceptions::PyKeyboardInterrupt>(py));
    });
}

#[test]
#[should_panic(expected = "worker panic")]
fn a_worker_panic_wins_over_the_signal_error() {
    Python::attach(|_py| {
        let signal = pyo3::exceptions::PyKeyboardInterrupt::new_err("interrupted");
        let outcome: std::thread::Result<biodivine_lib_sbml::SbmlResult<()>> =
            Err(Box::new("worker panic"));
        let _ = crate::interrupt::signal_outcome::<()>(signal, outcome);
    });
}

#[test]
fn the_main_thread_test_agrees_with_python_on_every_thread() {
    // F-43: `is_main_thread` caches the interpreter's objects, not the answer, which depends on
    // the thread that asks. The expectation is Python's own comparison, so the test holds whether
    // or not the test thread happens to be the main thread.
    fn agrees(py: Python<'_>) {
        let threading = py.import("threading").unwrap();
        let expected = threading
            .call_method0("current_thread")
            .unwrap()
            .is(threading.call_method0("main_thread").unwrap());
        assert_eq!(crate::interrupt::is_main_thread(py).unwrap(), expected);
    }
    Python::attach(|py| {
        agrees(py);
        // The worker needs the GIL, so the calling thread must release it while it waits.
        let worker = std::thread::spawn(|| Python::attach(agrees));
        py.detach(move || worker.join()).unwrap();
        agrees(py);
    });
}

#[test]
fn every_hand_written_public_member_has_a_docstring() {
    Python::attach(|py| {
        let module = module(py);
        // The generated classes are the generator's: their docstrings are copied from the
        // library's rustdoc, and `__sbml_manifest__` names exactly them. Everything else the
        // module exports is hand-written, and its documentation is written by hand.
        let generated: BTreeSet<String> = module
            .getattr("__sbml_manifest__")
            .unwrap()
            .try_iter()
            .unwrap()
            .map(|name| name.unwrap().extract().unwrap())
            .collect();
        let exported: Vec<String> = module
            .getattr("__all__")
            .unwrap()
            .try_iter()
            .unwrap()
            .map(|name| name.unwrap().extract().unwrap())
            .collect();
        let mut checked = 0;
        for name in exported {
            let value = module.getattr(&name).unwrap();
            let doc = |value: &Bound<'_, PyAny>| -> String {
                value
                    .getattr("__doc__")
                    .ok()
                    .and_then(|doc| doc.extract::<String>().ok())
                    .unwrap_or_default()
            };
            let Ok(class) = value.cast::<PyType>() else {
                // A free function or a constant: a function documents itself, a constant has
                // nowhere to carry a docstring.
                if value.is_callable() {
                    assert!(!doc(&value).trim().is_empty(), "`{name}` has no docstring");
                }
                continue;
            };
            assert!(
                !doc(class.as_any()).trim().is_empty(),
                "the class `{name}` has no docstring"
            );
            if generated.contains(&name) {
                continue;
            }
            let members = class.getattr("__dict__").unwrap();
            for (member, attribute) in members
                .call_method0("items")
                .unwrap()
                .try_iter()
                .unwrap()
                .map(|pair| {
                    let pair = pair.unwrap();
                    (pair.get_item(0).unwrap(), pair.get_item(1).unwrap())
                })
            {
                let member: String = member.extract().unwrap();
                if member.starts_with("__") && member.ends_with("__") {
                    // A dunder's `///` never reaches Python (it shows Python's own slot text),
                    // so the class docstring carries its semantics instead.
                    continue;
                }
                if !attribute.hasattr("__get__").unwrap() {
                    // A plain class attribute: a value, not a documented member.
                    continue;
                }
                let doc = doc(&attribute);
                assert!(!doc.trim().is_empty(), "`{name}.{member}` has no docstring");
                assert_ne!(
                    doc.trim(),
                    member,
                    "`{name}.{member}` only repeats its name"
                );
                checked += 1;
            }
        }
        assert!(checked > 100, "the test covered only {checked} members");
    });
}

#[test]
fn create_methods_are_idempotent_and_agree_with_the_getters() {
    Python::attach(|py| {
        let module = module(py);
        let document = read(&module, COMPARTMENTS);
        let model = document.getattr("model").unwrap();

        // A child that already exists is returned, not created twice.
        let before: String = document
            .call_method0("to_xml_string")
            .unwrap()
            .extract()
            .unwrap();
        document.call_method0("create_model").unwrap();
        document.call_method0("create_model").unwrap();
        let after: String = document
            .call_method0("to_xml_string")
            .unwrap()
            .extract()
            .unwrap();
        assert_eq!(before, after, "create_model does not add a second model");

        // A list that does not exist is created once, and every later read is that list.
        let first = model.call_method0("create_species").unwrap();
        let second = model.call_method0("create_species").unwrap();
        assert_eq!(first.len().unwrap(), 0);
        assert_eq!(second.len().unwrap(), 0);
        let getter = model.getattr("species").unwrap();
        assert_eq!(getter.len().unwrap(), 0);
        let species = module
            .getattr("Species")
            .unwrap()
            .call_method1("new_empty", (&xml_document(&document),))
            .unwrap();
        species.setattr("id", "s1").unwrap();
        species.setattr("compartment", "c1").unwrap();
        first.call_method1("append", (&species,)).unwrap();
        assert_eq!(ids(&second), ["s1"], "the second create is the same list");
        assert_eq!(ids(&getter), ["s1"], "the getter sees the created list");
        let written: String = document
            .call_method0("to_xml_string")
            .unwrap()
            .extract()
            .unwrap();
        assert_eq!(
            written.matches("<listOfSpecies").count(),
            1,
            "written: {written}"
        );

        // The same for a single child: create_kinetic_law twice leaves one <kineticLaw>, and the
        // two handles describe it.
        let reactions = model.call_method0("create_reactions").unwrap();
        let reaction = module
            .getattr("Reaction")
            .unwrap()
            .call_method1("new_empty", (&xml_document(&document),))
            .unwrap();
        reaction.setattr("id", "r").unwrap();
        reactions.call_method1("append", (&reaction,)).unwrap();
        let law = reaction.call_method0("create_kinetic_law").unwrap();
        let again = reaction.call_method0("create_kinetic_law").unwrap();
        let math = law.call_method0("create_math").unwrap();
        let node = module
            .getattr("MathNode")
            .unwrap()
            .call_method1("ci", (&xml_document(&document), "x"))
            .unwrap();
        math.setattr("expression", &node).unwrap();
        assert_eq!(
            again
                .call_method0("create_math")
                .unwrap()
                .getattr("expression")
                .unwrap()
                .getattr("element_name")
                .unwrap()
                .extract::<String>()
                .unwrap(),
            "ci",
            "a write through the first handle is read through the second"
        );
        let written: String = document
            .call_method0("to_xml_string")
            .unwrap()
            .extract()
            .unwrap();
        assert_eq!(
            written.matches("<kineticLaw").count(),
            1,
            "written: {written}"
        );
    });
}

#[test]
fn flattened_accessors_return_the_rust_values() {
    use biodivine_lib_sbml::xml::{OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty};
    Python::attach(|py| {
        let module = module(py);
        let source = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
            <model>
                <listOfCompartments><compartment id="c" constant="true" size="2.5"/></listOfCompartments>
                <listOfSpecies><species id="s" compartment="c" initialConcentration="3.5" constant="false" hasOnlySubstanceUnits="false" boundaryCondition="false"/></listOfSpecies>
            </model>
        </sbml>"#;
        let document = read(&module, source);
        // The same document through the Rust API: each flattened accessor must return what the
        // Rust call it stands for returns, not a second rendering of it.
        let rust = biodivine_lib_sbml::Sbml::read_str(source).unwrap();
        let rust_model = rust.model().get().unwrap();
        let py_model = document.getattr("model").unwrap();

        // A list accessor: the same items, in the same order.
        let rust_species: Vec<String> = rust_model
            .species()
            .get()
            .unwrap()
            .iter()
            .map(|species| species.id().get().to_string())
            .collect();
        assert_eq!(ids(&py_model.getattr("species").unwrap()), rust_species);

        // Property accessors: the Python value is the Rust value, including `None`.
        let py_species = py_model.getattr("species").unwrap().get_item(0).unwrap();
        let rust_species = rust_model.species().get().unwrap().get(0);
        assert_eq!(
            py_species
                .getattr("id")
                .unwrap()
                .extract::<Option<String>>()
                .unwrap(),
            Some(rust_species.id().get().to_string())
        );
        assert_eq!(
            py_species
                .getattr("initial_concentration")
                .unwrap()
                .extract::<Option<f64>>()
                .unwrap(),
            rust_species.initial_concentration().get()
        );
        assert_eq!(
            py_species
                .getattr("constant")
                .unwrap()
                .extract::<Option<bool>>()
                .unwrap(),
            Some(rust_species.constant().get())
        );
        assert_eq!(
            py_species
                .getattr("compartment")
                .unwrap()
                .extract::<Option<String>>()
                .unwrap(),
            Some(rust_species.compartment().get().to_string())
        );
        let py_compartment = py_model
            .getattr("compartments")
            .unwrap()
            .get_item(0)
            .unwrap();
        let rust_compartment = rust_model.compartments().get().unwrap().get(0);
        assert_eq!(
            py_compartment
                .getattr("size")
                .unwrap()
                .extract::<Option<f64>>()
                .unwrap(),
            rust_compartment.size().get()
        );
        // A child accessor: the wrapper or `None`, like the optional child in Rust, in both
        // directions.
        assert!(document
            .getattr("model")
            .unwrap()
            .is_instance_of::<crate::generated::core::PyModel>());
        assert!(rust.model().get().is_some());
        let source_without_model = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"/>"#;
        let without_model = read(&module, source_without_model);
        assert!(without_model.getattr("model").unwrap().is_none());
        assert!(biodivine_lib_sbml::Sbml::read_str(source_without_model)
            .unwrap()
            .model()
            .get()
            .is_none());
    });
}

#[test]
fn the_manifest_lists_exactly_the_members_of_the_classes_it_describes() {
    Python::attach(|py| {
        let module = module(py);
        let manifest = module.getattr("__sbml_manifest__").unwrap();
        let manifest = manifest
            .cast::<pyo3::types::PyDict>()
            .expect("the manifest is a dictionary");
        let categories = [
            "attributes",
            "children",
            "lists",
            "methods",
            "static_methods",
            "constants",
        ];
        let mut classes = 0;
        for (name, entry) in manifest.iter() {
            let name: String = name.extract().unwrap();
            let class = module.getattr(name.as_str()).unwrap_or_else(|_| {
                panic!("the manifest names `{name}`, which the module does not define")
            });
            let entry = entry
                .cast::<pyo3::types::PyDict>()
                .expect("an entry is a dictionary");
            let mut listed: BTreeSet<String> = BTreeSet::new();
            for (category, members) in entry.iter() {
                let category: String = category.extract().unwrap();
                assert!(
                    categories.contains(&category.as_str()),
                    "{name}: unknown category `{category}`"
                );
                for member in members.try_iter().unwrap() {
                    let member: String = member.unwrap().extract().unwrap();
                    assert!(
                        listed.insert(member.clone()),
                        "{name}: `{member}` is listed twice"
                    );
                    assert!(
                        class.hasattr(member.as_str()).unwrap(),
                        "{name}.{member} is listed but missing"
                    );
                }
            }
            // The reverse direction: every member the class defines itself is listed. Inherited
            // members belong to the base class the XML layer contributes.
            for (member, _) in class
                .getattr("__dict__")
                .unwrap()
                .call_method0("items")
                .unwrap()
                .try_iter()
                .unwrap()
                .map(|pair| {
                    let pair = pair.unwrap();
                    (pair.get_item(0).unwrap(), ())
                })
            {
                let member: String = member.extract().unwrap();
                if member.starts_with("__") && member.ends_with("__") {
                    continue;
                }
                // The get-or-create half of a flattened child or list accessor is a companion of
                // the accessor, not a category of its own: `create_math` goes with `math`.
                if let Some(accessor) = member.strip_prefix("create_") {
                    if listed.contains(accessor) {
                        continue;
                    }
                }
                assert!(
                    listed.contains(&member),
                    "{name}.{member} is defined but not in the manifest"
                );
            }
            classes += 1;
        }
        assert!(classes > 100, "the manifest covered only {classes} classes");
    });
}

/// The XML error message carries no position in the document (no line or column — the XML
/// layer surfaces none), and the docstrings that a caller reads say so: the `SbmlXmlError` class
/// docstring and the `Raises:` blocks of `Sbml.read_str`/`Sbml.read_path`.
#[test]
fn the_xml_error_docstrings_state_that_no_position_is_reported() {
    Python::attach(|py| {
        let module = module(py);
        let doc = |value: &Bound<'_, PyAny>| -> String {
            value
                .getattr("__doc__")
                .expect("the item has a docstring")
                .extract()
                .expect("the docstring is text")
        };
        let xml = doc(&module.getattr("SbmlXmlError").unwrap());
        assert!(
            xml.contains("no position"),
            "the SbmlXmlError docstring must name the limitation: {xml}"
        );
        let sbml = module.getattr("Sbml").unwrap();
        for method in ["read_str", "read_path"] {
            let text = doc(&sbml.getattr(method).unwrap());
            assert!(
                text.contains("not where"),
                "the Sbml.{method} docstring must name the limitation: {text}"
            );
        }
    });
}

/// A validation issue is located through its element, not its message; the docstring says
/// `element` is the locator, and the locator is measured end to end: the issue of an object with
/// an `id` carries that object's element, and the element's `id` attribute is the object's id.
#[test]
fn the_issue_element_is_the_locator_and_the_docstring_says_so() {
    Python::attach(|py| {
        let module = module(py);
        let doc: String = module
            .getattr("SbmlIssue")
            .unwrap()
            .getattr("__doc__")
            .unwrap()
            .extract()
            .unwrap();
        assert!(
            doc.contains("locator"),
            "the SbmlIssue docstring must name the locator: {doc}"
        );
        // A Level 3 species without `hasOnlySubstanceUnits`: the sanity check reports the missing
        // required attribute on the species element itself (rule `20623`).
        let source = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model>
    <listOfCompartments><compartment id="c1" size="1" constant="true"/></listOfCompartments>
    <listOfSpecies>
      <species id="s1" compartment="c1" boundaryCondition="false" constant="false"/>
    </listOfSpecies>
  </model>
</sbml>"#;
        let document = module
            .getattr("Sbml")
            .unwrap()
            .call_method1("read_str", (source,))
            .expect("the document parses");
        let issues = document.call_method0("validate").expect("validation runs");
        let mut located = false;
        for issue in issues.try_iter().expect("the report is iterable") {
            let issue = issue.expect("an issue");
            let message: String = issue.getattr("message").unwrap().extract().unwrap();
            if !message.contains("hasOnlySubstanceUnits") {
                continue;
            }
            located = true;
            let element = issue
                .getattr("element")
                .expect("the issue carries its element");
            let id: Option<String> = element
                .call_method1("attribute_without_namespace", ("id",))
                .unwrap()
                .extract()
                .unwrap();
            assert_eq!(
                id.as_deref(),
                Some("s1"),
                "the issue's element is the species `s1`: {message}"
            );
            assert!(
                !message.contains("s1"),
                "the message of rule 20623 now embeds the object's id: {message}"
            );
        }
        assert!(
            located,
            "the missing required attribute is reported; the document is not clean"
        );
    });
}

#[test]
fn the_identifier_predicates_and_free_checks_run_through_the_bindings() {
    Python::attach(|py| {
        let module = module(py);
        // The syntax predicates are module functions over plain strings.
        let call = |name: &str, value: &str| -> bool {
            module
                .getattr(name)
                .unwrap()
                .call1((value,))
                .unwrap()
                .extract()
                .unwrap()
        };
        assert!(call("is_sid", "species_7"));
        assert!(!call("is_sid", "7species"));
        assert!(call("is_unit_sid", "per_second"));
        assert!(!call("is_unit_sid", "per-second"));
        assert!(call("is_xml_id", "meta-1"));
        assert!(!call("is_xml_id", "1meta"));
        assert!(call("is_sbo_term", "SBO:0000241"));
        assert!(!call("is_sbo_term", "SBO:241"));
        assert!(call("is_known_sbo_term", "SBO:0000241"));
        assert!(!call("is_known_sbo_term", "SBO:9999999"));

        let source = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
            <model id="m">
                <listOfUnitDefinitions><unitDefinition id="per_second"/></listOfUnitDefinitions>
                <listOfCompartments>
                    <compartment id="c" constant="true"/>
                    <compartment id="c_2" constant="true"/>
                </listOfCompartments>
            </model>
        </sbml>"#;
        let document = module
            .getattr("Sbml")
            .unwrap()
            .call_method1("read_str", (source,))
            .unwrap();
        let model_element = document
            .getattr("model")
            .unwrap()
            .getattr("element")
            .unwrap();
        let call_scoped = |name: &str, value: &str| -> bool {
            module
                .getattr(name)
                .unwrap()
                .call1((&model_element, value))
                .unwrap()
                .extract()
                .unwrap()
        };
        assert!(!call_scoped("is_sid_free", "c"));
        assert!(
            call_scoped("is_sid_free", "per_second"),
            "a unit id is not an SId"
        );
        assert!(!call_scoped("is_unit_sid_free", "per_second"));
        assert!(
            !call_scoped("is_unit_sid_free", "second"),
            "a predefined unit is reserved"
        );
        assert!(
            call_scoped("is_unit_sid_free", "c"),
            "an SId is not a unit id"
        );
        assert!(call_scoped("is_metaid_free", "fresh-meta"));
        assert!(!call_scoped("is_metaid_free", "1bad"));
        let suggested: String = module
            .getattr("suggest_free_sid")
            .unwrap()
            .call1((&model_element, "c"))
            .unwrap()
            .extract()
            .unwrap();
        assert_eq!(suggested, "c_3");
        let suggested_unit: String = module
            .getattr("suggest_free_unit_sid")
            .unwrap()
            .call1((&model_element, "per_second"))
            .unwrap()
            .extract()
            .unwrap();
        assert_eq!(suggested_unit, "per_second_2");
        // A non-model element is refused, as the other scoped editing functions refuse it.
        let compartment_element = model_element
            .call_method1("child_elements", ())
            .unwrap()
            .get_item(0)
            .unwrap();
        assert!(module
            .getattr("is_sid_free")
            .unwrap()
            .call1((&compartment_element, "x"))
            .is_err());
    });
}

/// The MIRIAM / RDF qualifier statements of an object: add, read and remove through the
/// `SBase` methods, on the document's model.
#[test]
fn qualifier_statements_round_trip_through_the_sbase_methods() {
    Python::attach(|py| {
        let module = module(py);
        let source = r#"<?xml version="1.0" encoding="UTF-8"?>
            <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
                <model id="m"><listOfCompartments>
                    <compartment id="c" constant="true"/>
                </listOfCompartments></model>
            </sbml>"#;
        let document = module
            .getattr("Sbml")
            .unwrap()
            .call_method1("read_str", (source,))
            .expect("the document parses");
        let model = document.getattr("model").unwrap();

        let statements: Vec<(String, String, Vec<String>)> = model
            .call_method0("qualifier_statements")
            .unwrap()
            .extract()
            .unwrap();
        assert!(statements.is_empty());

        let namespace = module.getattr("NS_BQBIOL").unwrap();
        model
            .call_method1(
                "add_qualifier_statement",
                (&namespace, "is", "urn:miriam:chebi:CHEBI:15393"),
            )
            .expect("the add is accepted");
        let statements: Vec<(String, String, Vec<String>)> = model
            .call_method0("qualifier_statements")
            .unwrap()
            .extract()
            .unwrap();
        assert_eq!(
            statements,
            vec![(
                biodivine_lib_sbml::URL_BQBIOL.to_string(),
                "is".to_string(),
                vec!["urn:miriam:chebi:CHEBI:15393".to_string()]
            )]
        );

        let mapped: Option<String> = module
            .getattr("identifiers_org_url")
            .unwrap()
            .call1(("urn:miriam:pubmed:19233211",))
            .unwrap()
            .extract()
            .unwrap();
        assert_eq!(
            mapped.as_deref(),
            Some("https://identifiers.org/pubmed:19233211")
        );

        let removed: bool = model
            .call_method1(
                "remove_qualifier_statement",
                (
                    biodivine_lib_sbml::URL_BQBIOL,
                    "is",
                    "urn:miriam:chebi:CHEBI:15393",
                ),
            )
            .unwrap()
            .extract()
            .unwrap();
        assert!(removed);
        let statements: Vec<(String, String, Vec<String>)> = model
            .call_method0("qualifier_statements")
            .unwrap()
            .extract()
            .unwrap();
        assert!(statements.is_empty());

        // An empty resource is refused with a ValueError, not written.
        let error = model.call_method1("add_qualifier_statement", (&namespace, "is", ""));
        assert!(error.is_err(), "an empty resource is refused");
    });
}
