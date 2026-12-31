//! The manifest of workbench spec section 5.5 (tasks A2 and A4): the structural contract of
//! `sbmlManifest()`, validated the way the workbench consumes it — through the JavaScript values,
//! not through the Rust rows they are built from.
//!
//! The test asserts the schema of section 5.5 (class, package, element with name and namespaces,
//! attributes with js name, type, per-member package and namespace, children, lists), the reference schema
//! of task A4 (`refKind` on the table's rows, the `SIdRef` type and the `refTargets` of the
//! reference attributes — the A2 convention that carried no `refTargets` at all is deliberately
//! inverted here, and the plain-`SId` side of the convention is still asserted: a value attribute
//! carries no reference fields), and a few facts the generator reads from the library that a
//! reviewer can check against the specification: the package origin of an attribute, the values
//! an enumeration spells, the namespace family of the core identity.

use biodivine_lib_sbml_wasm_sys::generated::manifest::sbml_manifest;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_test::wasm_bindgen_test;

/// The scalar type names the manifest may carry (workbench spec section 5.5; `SIdRef` is the
/// reference `SId` of task A4).
const SCALAR_TYPES: &[&str] = &[
    "bool", "double", "u32", "i32", "String", "SId", "SIdRef", "MetaId", "SboTerm",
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
            .and_then(|element| js_sys::Reflect::get(&element, &"xsiType".into()).ok());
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
            // Every attribute states its namespace explicitly: the written prefix, or
            // `null` when written unprefixed. A name that already carries a prefix
            // (`qual:id`, `xsi:type`) states that same prefix in `namespace`.
            let namespace = js_sys::Reflect::get(&attribute, &"namespace".into())
                .unwrap_or_else(|_| panic!("{class}.{name}: namespace field is missing"));
            let namespace_is_valid = namespace.is_null()
                || namespace
                    .as_string()
                    .is_some_and(|prefix| !prefix.is_empty());
            assert!(
                namespace_is_valid,
                "{class}.{name}: the namespace is null or a non-empty prefix"
            );
            if let Some((prefix, _local)) = name.split_once(':') {
                assert_eq!(
                    namespace.as_string().as_deref(),
                    Some(prefix),
                    "{class}.{name}: a prefixed name states its prefix in `namespace`"
                );
            }
            let type_ = js_sys::Reflect::get(&attribute, &"type".into())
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
    // Task A4 inverted the A2 convention: the reference attributes now carry the table's
    // statement (`refKind`, the `SIdRef` type, `refTargets`). The schema walk below asserts the
    // shape; the positive targets are their own test.
    assert_reference_schema_is_consistent(&manifest);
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
    // ...and a reference attribute: task A4 types it `SIdRef` (the A2 convention typed every
    // SId-valued attribute `SId` until the reference table landed; this assertion is the
    // deliberate inversion the A2 task planned).
    assert_eq!(
        string_field(&compartment, "type").as_deref(),
        Some("SIdRef")
    );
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
    let type_ = js_sys::Reflect::get(&sign, &"type".into()).expect("the type");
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

/// The closed MathML sets ride on the manifest array as named properties, and they are the
/// same lists the standalone exports return (the library's tables, in the same order).
#[wasm_bindgen_test]
fn the_manifest_carries_the_math_operator_and_constant_sets() {
    let manifest = sbml_manifest();
    let value: JsValue = manifest.clone().into();
    let operators = array_field(&value, "mathOperators").expect("mathOperators is a property");
    let constants = array_field(&value, "mathConstants").expect("mathConstants is a property");
    let spelled = |array: &js_sys::Array| -> Vec<String> {
        (0..array.length())
            .map(|index| array.get(index).as_string().expect("a name is a string"))
            .collect()
    };
    assert_eq!(
        spelled(&operators),
        biodivine_lib_sbml_wasm_sys::math::math_operator_names()
    );
    assert_eq!(
        spelled(&constants),
        biodivine_lib_sbml_wasm_sys::math::math_constant_names()
    );
    assert!(spelled(&operators).contains(&"plus".to_string()));
    assert!(spelled(&constants).contains(&"pi".to_string()));
    // The named properties do not change the array shape: the class objects alone count.
    assert!(manifest.length() > 100, "the class objects still count");
}

/// Every attribute states the namespace prefix it is written with, instead of leaving a
/// consumer to infer it from the package: a package attribute carries its package prefix
/// (written `prefix:local` even when `name` is the bare local name), a core or MathML
/// attribute is `null` (written unprefixed), and the MathML `cn`'s `units` — package
/// `mathml`, written `sbml:units` in the SBML core namespace — is `"sbml"`. The namespace
/// is not the package: a core attribute of a package view (`FbcReaction.id`, package `fbc`
/// by its module) is `null`, and `xsi:type` is `"xsi"`, not the `layout` of its accessor's
/// element package.
#[wasm_bindgen_test]
fn the_manifest_states_each_attribute_s_namespace() {
    let manifest = sbml_manifest();
    // (class, attribute name, expected package, expected namespace)
    for (class, name, package, namespace) in [
        // The case the field exists for: `mathml` origin, `sbml` namespace.
        ("Cn", "units", "mathml", Some("sbml")),
        // A MathML attribute written unprefixed, on the same class.
        ("Cn", "type", "mathml", None),
        ("Ci", "definitionURL", "mathml", None),
        // A package attribute of a MathML class, written prefixed.
        ("Ci", "speciesReference", "multi", Some("multi")),
        // Core attributes are written unprefixed.
        ("Species", "compartment", "core", None),
        ("Species", "id", "core", None),
        // Package attributes carry their prefix even when `name` is bare.
        ("Species", "speciesType", "multi", Some("multi")),
        (
            "SpeciesReference",
            "compartmentReference",
            "multi",
            Some("multi"),
        ),
        ("FbcReaction", "lowerFluxBound", "fbc", Some("fbc")),
        // A core attribute of a package view: package by module, namespace none.
        ("FbcReaction", "id", "fbc", None),
        // The trait-provided `dyn` attribute on every `SBase`.
        ("Species", "cboTerm", "dyn", Some("dyn")),
        // Collision-prefixed names state their prefix twice, consistently.
        ("Transition", "qual:id", "qual", Some("qual")),
        ("Transition", "id", "core", None),
        // The already-prefixed name states its own prefix.
        ("LineSegment", "xsi:type", "layout", Some("xsi")),
    ] {
        let Some(entry) = class_entry(&manifest, class) else {
            panic!("{class} is a class")
        };
        let Some(attribute) = attribute_entry(&entry, name) else {
            panic!("{class} has {name}")
        };
        assert_eq!(
            string_field(&attribute, "package").as_deref(),
            Some(package),
            "{class}.{name}: package"
        );
        assert_eq!(
            namespace_field(&attribute).as_deref(),
            namespace,
            "{class}.{name}: namespace"
        );
    }
    log("the manifest states each attribute's namespace");
}

/// The `namespace` field of an attribute: the prefix, or `None` when the field is `null`.
fn namespace_field(attribute: &JsValue) -> Option<String> {
    js_sys::Reflect::get(attribute, &"namespace".into())
        .ok()
        .and_then(|it| it.as_string())
}

/// The positive side of task A4: the manifest carries the reference table's targets for the
/// attributes the table covers, and nothing for the plain value attributes. The assertions are
/// the acceptance criteria of the task (spec section 5.5): a core `SIdRef` pair, a package
/// reference, the two schema decisions the table forces (a `UnitSId` row is `SIdRef`-typed and
/// `refKind` keeps the space; a `None`-targets row omits `refTargets`), and the plain-`SId`
/// side of the convention the A2 task stated.
#[wasm_bindgen_test]
fn the_reference_attributes_carry_the_table_s_targets() {
    let manifest = sbml_manifest();

    // The acceptance criteria, verbatim: `Species.compartment` may name a `Compartment`.
    let species = class_entry(&manifest, "Species").expect("Species is a class");
    let compartment = attribute_entry(&species, "compartment").expect("Species has compartment");
    assert_eq!(
        string_field(&compartment, "type").as_deref(),
        Some("SIdRef")
    );
    assert_eq!(
        string_field(&compartment, "refKind").as_deref(),
        Some("SId")
    );
    assert_targets(&compartment, &["Compartment"]);
    assert_eq!(
        string_field(&compartment, "refTargetPackage").as_deref(),
        Some(""),
        "the target lives in the core namespace"
    );

    // `SpeciesReference.species` may name a `Species`.
    let species_reference =
        class_entry(&manifest, "SpeciesReference").expect("SpeciesReference is a class");
    let target = attribute_entry(&species_reference, "species").expect("the species reference");
    assert_eq!(string_field(&target, "type").as_deref(), Some("SIdRef"));
    assert_targets(&target, &["Species"]);

    // A package example (qual): the transition input names a qual `QualitativeSpecies`, and the
    // target's package says which namespace the class lives in.
    let qual_input = class_entry(&manifest, "QualInput").expect("QualInput is a class");
    let qualitative = attribute_entry(&qual_input, "qualitativeSpecies").expect("the input");
    assert_eq!(
        string_field(&qualitative, "refTargetPackage").as_deref(),
        Some("qual")
    );
    assert_targets(&qualitative, &["QualitativeSpecies"]);

    // And one (fbc): the flux bound names a `Parameter` of the core namespace.
    let fbc_reaction = class_entry(&manifest, "FbcReaction").expect("FbcReaction is a class");
    let bound = attribute_entry(&fbc_reaction, "lowerFluxBound").expect("the fbc bound");
    assert_targets(&bound, &["Parameter"]);
    assert_eq!(
        string_field(&bound, "refTargetPackage").as_deref(),
        Some("")
    );

    // The first schema decision: a `UnitSId` row whose accessor is `SId`-typed IS `SIdRef`-typed,
    // and `refKind` keeps the identifier space (the candidates are unit definitions and the
    // predefined units, not objects).
    let substance_units =
        attribute_entry(&species, "substanceUnits").expect("Species has substanceUnits");
    assert_eq!(
        string_field(&substance_units, "type").as_deref(),
        Some("SIdRef")
    );
    assert_eq!(
        string_field(&substance_units, "refKind").as_deref(),
        Some("UnitSId")
    );
    assert_targets(&substance_units, &["UnitDefinition"]);

    // The second schema decision: a row whose targets are `None` (the value may name any object)
    // omits `refTargets` — the wildcard is the absence of the field — and `refKind` alone marks
    // the reference. The layout glyph's `metaidRef` is such a row, and it keeps its `MetaId`
    // type (a `MetaId` reference is not an `SIdRef`).
    let glyph = class_entry(&manifest, "CompartmentGlyph").expect("CompartmentGlyph is a class");
    let metaid_ref = attribute_entry(&glyph, "metaidRef").expect("the glyph's metaidRef");
    assert_eq!(string_field(&metaid_ref, "type").as_deref(), Some("MetaId"));
    assert_eq!(
        string_field(&metaid_ref, "refKind").as_deref(),
        Some("MetaId")
    );
    assert!(
        !has_field(&metaid_ref, "refTargets"),
        "the wildcard omits `refTargets`"
    );

    // A `String`-typed row keeps its `String` (the type describes the accessor): the MathML
    // `sbml:units` of a `cn` is a unit reference like any other.
    let cn = class_entry(&manifest, "Cn").expect("Cn is a class");
    let units = attribute_entry(&cn, "units").expect("the cn units");
    assert_eq!(string_field(&units, "type").as_deref(), Some("String"));
    assert_eq!(string_field(&units, "refKind").as_deref(), Some("UnitSId"));
    assert_targets(&units, &["UnitDefinition"]);

    // The plain-`SId` side of the convention the A2 task stated: a value attribute (the
    // declaration's own `id`) carries no reference fields at all.
    let compartment_class = class_entry(&manifest, "Compartment").expect("Compartment is a class");
    let id = attribute_entry(&compartment_class, "id").expect("Compartment has id");
    assert_eq!(string_field(&id, "type").as_deref(), Some("SId"));
    assert!(
        !has_field(&id, "refKind"),
        "a plain `SId` carries no `refKind`"
    );
    assert!(
        !has_field(&id, "refTargets"),
        "a plain `SId` carries no `refTargets`"
    );
    log("the reference attributes carry the table's targets");
}

/// The attribute names of a class are unique, so a consumer can key the attributes by name: the
/// qual `Transition` spells its own `id` and `name` prefixed (`qual:id`, `qual:name`), next to
/// the core ones, and neither takes a reference row it does not have.
#[wasm_bindgen_test]
fn the_attribute_names_of_a_class_are_unique() {
    let manifest = sbml_manifest();
    for index in 0..manifest.length() {
        let entry = manifest.get(index);
        let class = string_field(&entry, "class").unwrap();
        let attributes = array_field(&entry, "attributes").unwrap();
        let mut names: Vec<String> = (0..attributes.length())
            .map(|it| string_field(&attributes.get(it), "name").unwrap())
            .collect();
        let count = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), count, "{class}: an attribute name repeats");
    }
    let transition = class_entry(&manifest, "Transition").expect("the qual transition");
    for (name, js, package) in [
        ("id", "id", "core"),
        ("name", "name", "core"),
        ("qual:id", "qualId", "qual"),
        ("qual:name", "qualName", "qual"),
    ] {
        let attribute = attribute_entry(&transition, name).expect(name);
        assert_eq!(
            string_field(&attribute, "js").as_deref(),
            Some(js),
            "{name}"
        );
        assert_eq!(
            string_field(&attribute, "package").as_deref(),
            Some(package),
            "{name}"
        );
        assert!(
            !has_field(&attribute, "refKind"),
            "{name} is not a reference"
        );
    }
}

/// An attribute the specification requires is reported required, on every class that carries it:
/// a core class whose `id` would otherwise be the optional `SBase` one, the package views of the
/// core species and reaction, the subclasses of the multi species type and the distrib statistics.
/// `OutwardBindingSite.bindingStatus` is the documented exception: corpus pass documents omit it.
#[wasm_bindgen_test]
fn the_attributes_the_specification_requires_are_reported_required() {
    let manifest = sbml_manifest();
    for (class, name, required) in [
        ("UnitDefinition", "id", true),
        ("FunctionDefinition", "id", true),
        ("FbcSpecies", "id", true),
        ("FbcReaction", "id", true),
        ("MultiSpeciesType", "id", true),
        ("BindingSiteSpeciesType", "id", true),
        ("UncertParameter", "type", true),
        ("UncertSpan", "type", true),
        ("OutwardBindingSite", "component", true),
        ("OutwardBindingSite", "bindingStatus", false),
    ] {
        let entry = class_entry(&manifest, class).expect(class);
        let attribute = attribute_entry(&entry, name).unwrap_or_else(|| panic!("{class}.{name}"));
        assert_eq!(
            bool_field(&attribute, "required"),
            Some(required),
            "{class}.{name}"
        );
    }
}

/// Whether the value carries the property at all.
fn has_field(value: &JsValue, key: &str) -> bool {
    js_sys::Reflect::has(value, &key.into()).unwrap_or(false)
}

/// The target list equals the expected class names, element for element.
fn assert_targets(attribute: &JsValue, expected: &[&str]) {
    let targets = array_field(attribute, "refTargets")
        .unwrap_or_else(|| panic!("the attribute carries `refTargets`"));
    assert_eq!(
        targets.length() as usize,
        expected.len(),
        "the target list is {expected:?}"
    );
    for (index, name) in expected.iter().enumerate() {
        assert_eq!(
            targets.get(index as u32).as_string().as_deref(),
            Some(*name),
            "target {index}"
        );
    }
}

/// Walks every attribute of the manifest and asserts the reference schema of task A4:
///
///   * `refKind` is present exactly on the attributes the library's reference table covers, and
///     its value is one of the three identifier spaces (`SId`, `UnitSId`, `MetaId`);
///   * an `SIdRef`-typed attribute carries a `refKind` of `SId` or `UnitSId` (the type upgrade
///     the table's statement produces; a `MetaId` row keeps its `MetaId` type, and a
///     `String`-typed row keeps its `String`);
///   * `refTargets` comes with `refTargetPackage` and a non-empty array of non-empty class names
///     — the table's concrete targets; a row whose targets are `None` adds neither field (the
///     wildcard is the absence of the field, `refKind` alone marking the reference).
fn assert_reference_schema_is_consistent(manifest: &js_sys::Array) {
    let mut reference_count = 0usize;
    let mut sidref_count = 0usize;
    let mut targets_count = 0usize;
    for index in 0..manifest.length() {
        let entry = manifest.get(index);
        let class = string_field(&entry, "class").expect("every class has a name");
        let attributes = array_field(&entry, "attributes").expect("every class has attributes");
        for attribute_index in 0..attributes.length() {
            let attribute = attributes.get(attribute_index);
            let name = string_field(&attribute, "name").unwrap_or_default();
            let where_ = format!("{class}.{name}");
            let ref_kind = string_field(&attribute, "refKind");
            // An absent property reads as `undefined`, which `Reflect::get` reports as `Ok` —
            // filter it so the absence is the absence.
            let ref_targets = js_sys::Reflect::get(&attribute, &"refTargets".into())
                .ok()
                .filter(|value| !value.is_undefined());
            let ref_package = string_field(&attribute, "refTargetPackage");
            let type_ = js_sys::Reflect::get(&attribute, &"type".into())
                .ok()
                .and_then(|it| it.as_string());
            match (&ref_kind, &ref_targets) {
                (None, None) => {
                    // Not a reference attribute: it carries no reference fields, and its type is
                    // never `SIdRef` (a plain `SId` value attribute stays `SId`).
                    assert_ne!(
                        type_.as_deref(),
                        Some("SIdRef"),
                        "{where_}: an `SIdRef` attribute must carry the table's `refKind`"
                    );
                    assert!(
                        ref_package.is_none(),
                        "{where_}: `refTargetPackage` without `refTargets`"
                    );
                }
                (None, Some(_)) => {
                    panic!("{where_}: `refTargets` without the table's `refKind`")
                }
                (Some(kind), targets) => {
                    assert!(
                        matches!(kind.as_str(), "SId" | "UnitSId" | "MetaId"),
                        "{where_}: `{kind}` is not an identifier space"
                    );
                    reference_count += 1;
                    match type_.as_deref() {
                        Some("SIdRef") => {
                            assert!(
                                matches!(kind.as_str(), "SId" | "UnitSId"),
                                "{where_}: an `SIdRef` attribute is not a `MetaId` reference"
                            );
                            sidref_count += 1;
                        }
                        Some("MetaId") | Some("String") => {}
                        other => panic!(
                            "{where_}: a reference attribute's type is `{other:?}`, not a scalar \
                             of the schema"
                        ),
                    }
                    match targets {
                        Some(targets) => {
                            let list = targets
                                .dyn_ref::<js_sys::Array>()
                                .unwrap_or_else(|| panic!("{where_}: `refTargets` is an array"));
                            assert!(
                                list.length() > 0,
                                "{where_}: `refTargets` is not empty (the wildcard omits it)"
                            );
                            for target_index in 0..list.length() {
                                let target = list.get(target_index);
                                let target = target.as_string().unwrap_or_else(|| {
                                    panic!("{where_}: every target is a class name")
                                });
                                assert!(!target.is_empty(), "{where_}: the target is not empty");
                            }
                            assert!(
                                ref_package.is_some(),
                                "{where_}: `refTargets` comes with `refTargetPackage`"
                            );
                            targets_count += 1;
                        }
                        None => assert!(
                            ref_package.is_none(),
                            "{where_}: `refTargetPackage` without `refTargets`"
                        ),
                    }
                }
            }
        }
    }
    assert!(
        reference_count > 85,
        "the table's reference attributes are marked (found {reference_count})"
    );
    assert!(sidref_count > 55, "the `SId` references are `SIdRef`-typed");
    assert!(targets_count > 55, "the concrete targets are stated");
    log(&format!(
        "reference schema: {reference_count} reference attributes ({sidref_count} `SIdRef`, \
         {targets_count} with concrete targets)"
    ));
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
