//! The manifest of workbench spec section 5.5 (task A2): the structural contract of
//! `sbmlManifest()`, validated the way the workbench consumes it — through the JavaScript values,
//! not through the Rust rows they are built from.
//!
//! The test asserts the schema of section 5.5 (class, package, element with name and namespaces,
//! attributes with js name, type and per-member package, children, lists), the absence of
//! `refTargets` anywhere in the document (the reference table is task A4 and the field must not
//! appear until then), and a few facts the generator reads from the library that a reviewer can
//! check against the specification: the package origin of an attribute, the values an enumeration
//! spells, the namespace family of the core identity.

use biodivine_lib_sbml_wasm_sys::generated::manifest::sbml_manifest;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_test::wasm_bindgen_test;

/// The scalar type names the manifest may carry (workbench spec section 5.5).
const SCALAR_TYPES: &[&str] = &[
    "bool", "double", "u32", "i32", "String", "SId", "MetaId", "SboTerm",
];

#[wasm_bindgen_test]
fn the_manifest_follows_the_schema_of_the_specification() {
    let manifest = sbml_manifest();
    assert!(
        manifest.length() > 100,
        "the manifest describes the layer's classes"
    );
    let mut class_names: Vec<String> = Vec::new();
    let mut attribute_count = 0usize;
    let mut child_count = 0usize;
    let mut list_count = 0usize;
    let mut enum_count = 0usize;
    for index in 0..manifest.length() {
        let entry = manifest.get(index);
        let class = string_field(&entry, "class").expect("every class has a name");
        class_names.push(class.clone());
        let package = string_field(&entry, "package").expect("every class has a package");
        assert!(!package.is_empty(), "{class}: the package is not empty");
        // The element identity.
        let element = object_field(&entry, "element").expect("every class has an element");
        assert!(
            !string_field(&element, "name")
                .unwrap_or_default()
                .is_empty(),
            "{class}: the element has a name"
        );
        let names = array_field(&element, "names").expect("the element lists its names");
        assert!(
            names.length() > 0,
            "{class}: the element names are not empty"
        );
        for name_index in 0..names.length() {
            assert!(
                names.get(name_index).as_string().is_some(),
                "{class}: every element name is a string"
            );
        }
        let namespaces = array_field(&element, "namespaces")
            .expect("the element lists the namespaces the library reads");
        assert!(
            namespaces.length() > 0,
            "{class}: the namespaces are not empty"
        );
        for namespace_index in 0..namespaces.length() {
            let url = namespaces.get(namespace_index).as_string();
            assert!(
                url.filter(|url| !url.is_empty()).is_some(),
                "{class}: every namespace is a non-empty URL"
            );
        }
        let xsi = object_field(&entry, "element")
            .and_then(|element| js_sys::Reflect::get(&element.into(), &"xsiType".into()).ok());
        match xsi {
            Some(value) => assert!(
                value.is_null() || value.as_string().is_some(),
                "{class}: xsiType is null or a string"
            ),
            None => panic!("{class}: the element carries an xsiType field"),
        }
        // The attributes.
        let attributes = array_field(&entry, "attributes").expect("every class has attributes");
        for attribute_index in 0..attributes.length() {
            let attribute = attributes.get(attribute_index);
            let name = string_field(&attribute, "name")
                .unwrap_or_else(|| panic!("{class}: every attribute has a document name"));
            assert!(
                string_field(&attribute, "js").is_some(),
                "{class}.{name}: the attribute has a JavaScript name"
            );
            assert!(
                js_sys::Reflect::get(&attribute, &"required".into())
                    .ok()
                    .and_then(|it| it.as_bool())
                    .is_some(),
                "{class}.{name}: the attribute carries its required flag"
            );
            assert!(
                !string_field(&attribute, "package")
                    .unwrap_or_default()
                    .is_empty(),
                "{class}.{name}: the attribute carries the package of its origin"
            );
            let type_ = js_sys::Reflect::get(&attribute, &"type".into())
                .ok()
                .expect("every attribute has a type");
            if let Some(scalar) = type_.as_string() {
                assert!(
                    SCALAR_TYPES.contains(&scalar.as_str()),
                    "{class}.{name}: `{scalar}` is not a type of section 5.5"
                );
            } else {
                let object = type_
                    .dyn_ref::<js_sys::Object>()
                    .expect("the type is a value or an object");
                assert_eq!(
                    string_field(object, "type").as_deref(),
                    Some("enum"),
                    "{class}.{name}: the object type is an enumeration"
                );
                let name = string_field(object, "name").expect("the enumeration has a name");
                let values =
                    array_field(object, "values").expect("the enumeration lists its values");
                assert!(values.length() > 0, "{class}.{name}: {name} spells values");
                for value_index in 0..values.length() {
                    assert!(
                        values.get(value_index).as_string().is_some(),
                        "{class}.{name}: every value of {name} is a string"
                    );
                }
                enum_count += 1;
            }
            attribute_count += 1;
        }
        // The children and the lists.
        let children = array_field(&entry, "children").expect("every class has children");
        for child_index in 0..children.length() {
            let child = children.get(child_index);
            assert!(
                string_field(&child, "name").is_some(),
                "{class}: every child has a document name"
            );
            assert!(
                string_field(&child, "class").is_some(),
                "{class}: every child names its class"
            );
            assert!(
                !string_field(&child, "package")
                    .unwrap_or_default()
                    .is_empty(),
                "{class}: every child carries the package of its origin"
            );
            child_count += 1;
        }
        let lists = array_field(&entry, "lists").expect("every class has lists");
        for list_index in 0..lists.length() {
            let list = lists.get(list_index);
            assert!(
                string_field(&list, "name").is_some(),
                "{class}: every list has a document name"
            );
            assert!(
                string_field(&list, "js").is_some(),
                "{class}: every list has a JavaScript name"
            );
            assert!(
                string_field(&list, "itemClass").is_some(),
                "{class}: every list names its item class"
            );
            assert!(
                !string_field(&list, "package")
                    .unwrap_or_default()
                    .is_empty(),
                "{class}: every list carries the package of its origin"
            );
            list_count += 1;
        }
    }
    class_names.sort();
    class_names.dedup();
    assert_eq!(
        class_names.len() as u32,
        manifest.length(),
        "the class names are unique"
    );
    // `refTargets` belongs to task A4; until then the field must not appear anywhere.
    assert_no_ref_targets(&manifest);
    log(&format!(
        "manifest: {} classes, {attribute_count} attributes ({enum_count} enumerations), \
         {child_count} children, {list_count} lists",
        manifest.length()
    ));
}

#[wasm_bindgen_test]
fn the_manifest_keeps_the_package_origins_the_workbench_gates_on() {
    let manifest = sbml_manifest();
    let species = class_entry(&manifest, "Species").expect("Species is a class");
    // `compartment` is a core attribute of a core class...
    let compartment = attribute_entry(&species, "compartment").expect("Species has compartment");
    assert_eq!(
        string_field(&compartment, "package").as_deref(),
        Some("core")
    );
    assert_eq!(string_field(&compartment, "type").as_deref(), Some("SId"));
    assert_eq!(bool_field(&compartment, "required"), Some(true));
    // ...and `speciesType` comes from the multi package: the origin is what lets the UI hide it
    // when the document does not declare multi (workbench spec section 5.5).
    let species_type = attribute_entry(&species, "speciesType").expect("Species has speciesType");
    assert_eq!(
        string_field(&species_type, "package").as_deref(),
        Some("multi")
    );
    // The fbc package extends the core reaction: the bound attributes carry `fbc` as their
    // origin. (`<reaction>` itself dispatches to `FbcReaction`, the most specific class of the
    // tag — the reaction view that carries the fbc attributes.)
    let fbc_reaction = class_entry(&manifest, "FbcReaction").expect("FbcReaction is a class");
    let lower = attribute_entry(&fbc_reaction, "lowerFluxBound").expect("the fbc bound");
    assert_eq!(string_field(&lower, "package").as_deref(), Some("fbc"));
    // The model's transition list is a qual member with the content name as its `js` name.
    let model = class_entry(&manifest, "Model").expect("Model is a class");
    let transitions = list_entry(&model, "listOfTransitions").expect("Model has the transitions");
    assert_eq!(
        string_field(&transitions, "js").as_deref(),
        Some("transitions")
    );
    assert_eq!(
        string_field(&transitions, "package").as_deref(),
        Some("qual")
    );
    assert_eq!(
        string_field(&transitions, "itemClass").as_deref(),
        Some("Transition")
    );
    // The core identity spans the published root namespaces; a package identity spans the
    // published version URLs of that package.
    let core_namespaces = array_field(
        &object_field(&species, "element").expect("the element"),
        "namespaces",
    )
    .expect("the namespaces");
    assert!(
        core_namespaces.length() > 3,
        "the core identity spans the published roots, not one URL"
    );
    // The enumeration values are the ones the document spells (read from the library's own
    // `Display` implementations by the generator).
    let qual_input = class_entry(&manifest, "QualInput").expect("QualInput is a class");
    let sign = attribute_entry(&qual_input, "sign").expect("QualInput has sign");
    let type_ = js_sys::Reflect::get(&sign, &"type".into())
        .ok()
        .expect("the type");
    let values = array_field(&type_, "values").expect("the enumeration lists its values");
    let spelled: Vec<Option<String>> = (0..values.length())
        .map(|index| values.get(index).as_string())
        .collect();
    assert_eq!(
        spelled,
        vec![
            Some("positive".to_string()),
            Some("negative".to_string()),
            Some("dual".to_string()),
            Some("unknown".to_string())
        ],
        "the values are the ones the document spells"
    );
}

/// Walks every value of the manifest and fails when a `refTargets` key appears anywhere: the
/// field belongs to task A4, and its early appearance would silently break the convention
/// `BINDINGS.md` states (every SId-valued attribute is `SId` until the reference table lands).
fn assert_no_ref_targets(value: &JsValue) {
    let mut pending = vec![value.clone()];
    let mut seen = 0usize;
    while let Some(current) = pending.pop() {
        seen += 1;
        assert!(seen < 100_000, "the manifest is not a finite tree");
        if let Ok(keys) = js_sys::Reflect::own_keys(&current) {
            for index in 0..keys.length() {
                let key = keys.get(index).as_string().expect("a property key");
                assert_ne!(
                    key, "refTargets",
                    "`refTargets` is task A4; the field must not appear before it"
                );
                if let Ok(child) = js_sys::Reflect::get(&current, &key.into()) {
                    pending.push(child);
                }
            }
        }
    }
}

/// One class entry of the manifest, by class name.
fn class_entry(manifest: &js_sys::Array, class: &str) -> Option<JsValue> {
    for index in 0..manifest.length() {
        let entry = manifest.get(index);
        if string_field(&entry, "class").as_deref() == Some(class) {
            return Some(entry);
        }
    }
    None
}

/// One attribute entry of one class, by document name.
fn attribute_entry(class: &JsValue, name: &str) -> Option<JsValue> {
    let attributes = array_field(class, "attributes")?;
    for index in 0..attributes.length() {
        let attribute = attributes.get(index);
        if string_field(&attribute, "name").as_deref() == Some(name) {
            return Some(attribute);
        }
    }
    None
}

/// One list entry of one class, by document name.
fn list_entry(class: &JsValue, name: &str) -> Option<JsValue> {
    let lists = array_field(class, "lists")?;
    for index in 0..lists.length() {
        let list = lists.get(index);
        if string_field(&list, "name").as_deref() == Some(name) {
            return Some(list);
        }
    }
    None
}

/// One object field.
fn object_field(value: &JsValue, key: &str) -> Option<JsValue> {
    js_sys::Reflect::get(value, &key.into())
        .ok()
        .filter(|it| it.dyn_ref::<js_sys::Object>().is_some())
}

/// One array field.
fn array_field(value: &JsValue, key: &str) -> Option<js_sys::Array> {
    js_sys::Reflect::get(value, &key.into())
        .ok()
        .and_then(|it| it.dyn_ref::<js_sys::Array>().cloned())
}

/// One string field.
fn string_field(value: &JsValue, key: &str) -> Option<String> {
    js_sys::Reflect::get(value, &key.into())
        .ok()
        .and_then(|it| it.as_string())
}

/// One boolean field.
fn bool_field(value: &JsValue, key: &str) -> Option<bool> {
    js_sys::Reflect::get(value, &key.into())
        .ok()
        .and_then(|it| it.as_bool())
}

/// Prints one line to the console (`js-sys` 0.3 has no `console` module of its own).
fn log(message: &str) {
    let global = js_sys::global();
    let Some(console) = js_sys::Reflect::get(&global, &"console".into()).ok() else {
        return;
    };
    let Some(log) = js_sys::Reflect::get(&console, &"log".into()).ok() else {
        return;
    };
    let Some(log) = log.dyn_ref::<js_sys::Function>() else {
        return;
    };
    let _ = log.call1(&console, &wasm_bindgen::JsValue::from_str(message));
}
