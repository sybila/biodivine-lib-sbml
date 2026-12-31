//! The references bridge of workbench spec section 6.2 (task A4): `referencesTo`,
//! `renameSid` and their metaid pair, exercised on the library's own fixtures through the
//! JavaScript shapes the boundary answers.
//!
//! The suites follow the workbench spec section 5.6 (the rename tests) and the library's
//! `references::tests`: the scan finds both site families on the cholesterol fixture, the rename
//! rewrites the declaration, the reference attributes and the `ci` texts, the `comp` chain
//! reference comes back listed with `rewritten: false`, and every refusal is the layer's
//! structured error with its marker fields.
//!
//! **The "no new reference issues" comparison** (the round-trip assertions below) is the one the
//! library's own round trips use, stated here so the method cannot drift: an element identifier
//! changes during a rename, so a comparison keyed on ids is meaningless. The comparison instead
//! takes the validation report as a multiset of `(rule id, structural element path)` pairs — the
//! path is the element's address from the root (`sbml/model[0]/…`), which a rename does not
//! move — before the rename and after it (and after a re-read of the serialisation), and asserts
//! the two multisets are **equal**. Equality is stronger than "no new reference issues": it says
//! no issue appeared, none disappeared and none moved to another element, which is exactly what
//! a rename must not change.

use biodivine_lib_sbml_wasm_sys::SbmlDocument;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_test::wasm_bindgen_test;

const CHOLESTEROL: &str =
    include_str!("../../test-inputs/cholesterol_metabolism_and_atherosclerosis.xml");
const COMP: &str = include_str!("../../test-inputs/comp/comp-21001-pass-00-01-sev1-l3v1.xml");

// ------------------------------------------------------------------------------------------------
// 1. The scan on the cholesterol fixture: both site families, on real reference attributes and on
//    the text of the MathML `ci` elements.
// ------------------------------------------------------------------------------------------------

#[wasm_bindgen_test]
fn references_to_finds_the_attribute_and_the_ci_sites_of_the_fixture() {
    let mut document = SbmlDocument::read(CHOLESTEROL).unwrap();
    let sites = document.references_to("species_7").unwrap();
    assert!(sites.length() > 0, "the fixture refers to species_7");

    let mut attribute_sites = 0usize;
    let mut ci_sites = 0usize;
    let mut species_reference_sites = 0usize;
    for index in 0..sites.length() {
        let site = sites.get(index);
        let kind = string_field(&site, "kind").expect("every site says what it is");
        let class = string_field(&site, "class").expect("every site names its class");
        let path = string_field(&site, "path").expect("every site carries its structural path");
        let node_id = string_field(&site, "nodeId").expect("every site carries its node id");
        assert!(!path.is_empty(), "the path of a site is not empty");
        assert!(!node_id.is_empty(), "the node id of a site is not empty");
        assert_eq!(
            string_field(&site, "value").as_deref(),
            Some("species_7"),
            "every site carries the value as the document writes it"
        );
        match kind.as_str() {
            "attribute" => {
                attribute_sites += 1;
                assert_eq!(
                    string_field(&site, "refKind").as_deref(),
                    Some("SId"),
                    "an attribute site says which identifier space it is"
                );
                let attribute = string_field(&site, "attribute").expect("an attribute site");
                if class == "speciesReference" || class == "modifierSpeciesReference" {
                    assert_eq!(
                        attribute, "species",
                        "the reaction's species reference site"
                    );
                    species_reference_sites += 1;
                }
            }
            "mathIdentifier" => {
                ci_sites += 1;
                assert_eq!(
                    class, "ci",
                    "the mathIdentifier site is the <ci> element whose text names the id"
                );
                assert!(
                    string_field(&site, "attribute").is_none(),
                    "a <ci> text site carries no attribute"
                );
                assert!(
                    string_field(&site, "refKind").is_none(),
                    "a <ci> text site carries no reference kind"
                );
            }
            other => panic!("unknown site kind `{other}`"),
        }
    }
    // The library's own enumeration of the fixture (its `references::tests` states the pair list
    // by hand, and its own `ci` scoping) counts 18 reaction references — 12 `speciesReference`
    // and 6 `modifierSpeciesReference` — and 6 `ci` texts in kinetic laws for `species_7`. The
    // fixture's function definitions also spell `species_7`, as the bound variable of a `lambda`
    // and its uses (16 `ci` elements); those name the bound variable, not the species, so they
    // are not sites. The bridge answers the same sites.
    assert_eq!(
        species_reference_sites, 18,
        "the reaction references are all found"
    );
    assert_eq!(ci_sites, 6, "the formula texts are all found");
    assert_eq!(
        sites.length(),
        24,
        "the scan answers exactly the sites the library's enumeration states"
    );
    assert!(attribute_sites > 0 && ci_sites > 0);
    log(&format!(
        "referencesTo(species_7): {} sites ({attribute_sites} attributes, {ci_sites} ci texts)",
        sites.length()
    ));
    document.free();
}

#[wasm_bindgen_test]
fn a_document_without_the_identifier_has_no_sites() {
    let mut document = SbmlDocument::read(CHOLESTEROL).unwrap();
    assert_eq!(
        document
            .references_to("no_such_identifier_qq")
            .unwrap()
            .length(),
        0,
        "an identifier the model never refers to has no sites"
    );
    document.free();
}

// ------------------------------------------------------------------------------------------------
// 2. The rename: the declaration, the reference attributes and the `ci` texts move together, and
//    the validation report does not change (the method is stated in the module page above).
// ------------------------------------------------------------------------------------------------

#[wasm_bindgen_test]
fn rename_sid_moves_the_declaration_the_references_and_the_formula_texts() {
    let mut document = SbmlDocument::read(CHOLESTEROL).unwrap();
    let baseline = issue_multiset(&document);

    let sites = document.rename_sid("species_7", "zzRenamed7").unwrap();
    assert!(sites.length() > 0, "the rename acted on sites");

    let mut declarations = 0usize;
    let mut rewritten = 0usize;
    for index in 0..sites.length() {
        let site = sites.get(index);
        assert_eq!(string_field(&site, "old").as_deref(), Some("species_7"));
        assert_eq!(string_field(&site, "new").as_deref(), Some("zzRenamed7"));
        assert!(
            bool_field(&site, "rewritten").expect("a rename site says whether it was written"),
            "the cholesterol fixture has no comp chain reference to list"
        );
        rewritten += 1;
        if string_field(&site, "kind").as_deref() == Some("declaration") {
            declarations += 1;
            assert_eq!(string_field(&site, "class").as_deref(), Some("species"));
            assert_eq!(string_field(&site, "attribute").as_deref(), Some("id"));
        }
        assert!(
            string_field(&site, "path").is_some() && string_field(&site, "nodeId").is_some(),
            "a rename site addresses its element"
        );
    }
    assert_eq!(declarations, 1, "the species is declared once");

    // The serialisation carries the new identifier everywhere and the old one nowhere: the
    // re-read agrees with the live document, and its report is the baseline report.
    let written = document.to_xml_string().unwrap();
    let mut reread = SbmlDocument::read(&written).unwrap();
    assert_eq!(
        reread.references_to("zzRenamed7").unwrap().length() as usize,
        rewritten - declarations,
        "every rewritten reference site is found under the new identifier, and the declaration \
         is not a reference site"
    );
    assert_eq!(
        reread.references_to("species_7").unwrap().length(),
        0,
        "the old identifier is gone from the re-read document"
    );
    assert_eq!(
        issue_multiset(&reread),
        baseline,
        "the rename changed no issue: the (rule, element path) multiset is identical"
    );
    assert_eq!(
        issue_multiset(&document),
        baseline,
        "the live document carries the same report"
    );
    log(&format!(
        "renameSid(species_7 -> zzRenamed7): {} sites ({rewritten} rewritten, {declarations} \
         declaration); the report is unchanged ({} issues)",
        sites.length(),
        baseline.len()
    ));
    document.free();
    reread.free();
}

// ------------------------------------------------------------------------------------------------
// 3. The refusals: one test per variant, each proving the thrown value carries the marker fields
//    (the C6 dialog reads them without parsing the message) and the document is untouched.
// ------------------------------------------------------------------------------------------------

/// The marker of a refused rename, as the boundary throws it — the per-variant tests below read
/// it field by field.
fn thrown_marker(failure: &biodivine_lib_sbml_wasm_sys::error::ValueFailure) -> JsValue {
    let thrown = failure.clone().into_error();
    object_field(&thrown, "rename").expect("the thrown error carries `rename`")
}

#[wasm_bindgen_test]
fn an_invalid_new_identifier_is_refused_with_the_syntax_message() {
    let mut document = SbmlDocument::read(CHOLESTEROL).unwrap();
    let before = document.to_xml_string().unwrap();
    let failure = document.rename_sid("species_7", "1bad").unwrap_err();
    let rename = failure
        .rename
        .clone()
        .expect("the refusal carries the marker");
    assert_eq!(rename.kind, "invalidNewId");
    assert_eq!(rename.value, "1bad");
    assert!(
        rename.message.is_some(),
        "the invalid-new-id refusal carries the identifier type's syntax message"
    );
    // The thrown value carries the same markers, so the dialog never parses the message.
    let thrown = failure.clone().into_error();
    assert_eq!(
        string_field(&thrown, "name").as_deref(),
        Some("SbmlValueError")
    );
    let marker = thrown_marker(&failure);
    assert_eq!(
        string_field(&marker, "kind").as_deref(),
        Some("invalidNewId")
    );
    assert_eq!(string_field(&marker, "value").as_deref(), Some("1bad"));
    assert!(string_field(&marker, "message").is_some());
    assert_eq!(
        document.to_xml_string().unwrap(),
        before,
        "a refused rename writes nothing"
    );
    document.free();
}

#[wasm_bindgen_test]
fn a_taken_new_identifier_is_refused() {
    let mut document = SbmlDocument::read(CHOLESTEROL).unwrap();
    let before = document.to_xml_string().unwrap();
    let failure = document.rename_sid("species_7", "species_8").unwrap_err();
    let rename = failure
        .rename
        .clone()
        .expect("the refusal carries the marker");
    assert_eq!(rename.kind, "alreadyTaken");
    assert_eq!(rename.value, "species_8");
    assert!(rename.message.is_none());
    let marker = thrown_marker(&failure);
    assert_eq!(
        string_field(&marker, "kind").as_deref(),
        Some("alreadyTaken"),
        "the dialog distinguishes the variant from the marker alone"
    );
    assert_eq!(
        document.to_xml_string().unwrap(),
        before,
        "a refused rename writes nothing"
    );
    document.free();
}

#[wasm_bindgen_test]
fn an_unknown_old_identifier_is_refused() {
    let mut document = SbmlDocument::read(CHOLESTEROL).unwrap();
    let before = document.to_xml_string().unwrap();
    let failure = document
        .rename_sid("no_such_identifier_qq", "zzNew1")
        .unwrap_err();
    let rename = failure
        .rename
        .clone()
        .expect("the refusal carries the marker");
    assert_eq!(rename.kind, "unknown");
    assert_eq!(rename.value, "no_such_identifier_qq");
    assert!(rename.message.is_none());
    let marker = thrown_marker(&failure);
    assert_eq!(string_field(&marker, "kind").as_deref(), Some("unknown"));
    assert_eq!(
        document.to_xml_string().unwrap(),
        before,
        "a refused rename writes nothing"
    );
    document.free();
}

#[wasm_bindgen_test]
fn a_rename_to_the_same_identifier_is_a_no_op() {
    let mut document = SbmlDocument::read(CHOLESTEROL).unwrap();
    let sites = document.rename_sid("species_7", "species_7").unwrap();
    assert_eq!(
        sites.length(),
        0,
        "renaming an identifier to itself changes nothing"
    );
    document.free();
}

// ------------------------------------------------------------------------------------------------
// 4. The `comp` chain scope: the reference the version 1 rename lists but does not rewrite comes
//    back with `rewritten: false`, on the library's own comp fixture (the chain `comp:idRef` of a
//    `comp:replacedElement` inside the model, pointing into a model definition).
// ------------------------------------------------------------------------------------------------

#[wasm_bindgen_test]
fn the_comp_chain_reference_is_listed_and_not_rewritten() {
    let mut document = SbmlDocument::read(COMP).unwrap();
    let baseline = issue_multiset(&document);

    // The scan lists the chain reference like any other site.
    let before = document.references_to("p80").unwrap();
    let mut chain_site = None;
    for index in 0..before.length() {
        let site = before.get(index);
        if string_field(&site, "class").as_deref() == Some("replacedElement")
            && string_field(&site, "attribute").as_deref() == Some("idRef")
        {
            chain_site = Some(site);
        }
    }
    assert!(
        chain_site.is_some(),
        "the comp:idRef chain reference is a site of the scan"
    );

    // `p80` is declared in the model definition, whose `SId` namespace is its own: the main
    // model's rename does not know it, and leaves the document alone.
    let untouched = document.to_xml_string().unwrap();
    assert!(
        document.rename_sid("p80", "zzP80").is_err(),
        "the main model declares no p80"
    );
    assert_eq!(document.to_xml_string().unwrap(), untouched);

    // A scope that is not a model is refused.
    let root = document.root().unwrap();
    assert!(document.rename_sid_in(&root, "p80", "zzP80").is_err());
    assert_eq!(document.to_xml_string().unwrap(), untouched);

    // In the model definition, the rename rewrites the declaration, the rule's `variable`, the
    // `ci` text — and lists the main model's chain reference without writing it.
    let definition = model_definition(&document, "moddef1");
    let scoped = document.references_to_in(&definition, "p80").unwrap();
    assert!(
        scoped.length() > before.length(),
        "the definition's own sites are found"
    );
    let sites = document.rename_sid_in(&definition, "p80", "zzP80").unwrap();
    let mut declaration = 0usize;
    let mut rule_variable = 0usize;
    let mut ci_text = 0usize;
    let mut unrewritten = 0usize;
    for index in 0..sites.length() {
        let site = sites.get(index);
        let class = string_field(&site, "class").unwrap();
        let attribute = string_field(&site, "attribute");
        let kind = string_field(&site, "kind").unwrap();
        let written = bool_field(&site, "rewritten").unwrap();
        match (kind.as_str(), class.as_str(), attribute.as_deref(), written) {
            ("declaration", "parameter", Some("id"), true) => declaration += 1,
            ("attribute", "rateRule", Some("variable"), true) => rule_variable += 1,
            ("mathIdentifier", "ci", None, true) => ci_text += 1,
            ("attribute", "replacedElement", Some("idRef"), false) => {
                unrewritten += 1;
                assert_eq!(
                    string_field(&site, "new").as_deref(),
                    Some("p80"),
                    "the listed site keeps its value"
                );
                assert!(
                    string_field(&site, "attributeNamespace")
                        .unwrap_or_default()
                        .contains("comp"),
                    "the listed site says the attribute is a `comp:idRef`"
                );
            }
            _ => panic!(
                "unexpected site: {} {} {:?} rewritten={}",
                kind, class, attribute, written
            ),
        }
    }
    assert_eq!(declaration, 1, "the model definition declares p80 once");
    assert_eq!(rule_variable, 1, "the rule's variable moved");
    assert!(ci_text >= 1, "the formula text moved");
    assert_eq!(
        unrewritten, 1,
        "the chain reference is listed, not rewritten"
    );

    // The chain reference keeps its value in the document, and the report changes by exactly one
    // finding: the rename leaves the chain reference dangling, which `comp-20702` reports on the
    // replaced element that spells the old identifier.
    let written = document.to_xml_string().unwrap();
    assert!(
        written.contains(r#"comp:idRef="p80""#),
        "the chain reference keeps its value (the v1 scope)"
    );
    let mut reread = SbmlDocument::read(&written).unwrap();
    let mut expected = baseline;
    expected.push((
        "comp-20702".to_string(),
        "sbml/model[0]/listOfParameters[0]/parameter[0]/listOfReplacedElements[0]/replacedElement[0]"
            .to_string(),
    ));
    expected.sort();
    assert_eq!(
        issue_multiset(&reread),
        expected,
        "the rename changed the report beyond the dangling chain reference"
    );
    log(&format!(
        "renameSid(p80 -> zzP80) on the comp fixture: {} sites, {} listed not rewritten",
        sites.length(),
        unrewritten
    ));
    document.free();
    reread.free();
}

/// A metaid declared and referenced inside a model definition, outside the main `<model>`.
const METAID_IN_A_DEFINITION: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"
      xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1" comp:required="true"
      xmlns:groups="http://www.sbml.org/sbml/level3/version1/groups/version1" groups:required="false">
  <model id="m"/>
  <comp:listOfModelDefinitions>
    <comp:modelDefinition id="d">
      <listOfParameters><parameter id="p" metaid="pm" value="1" constant="true"/></listOfParameters>
      <groups:listOfGroups>
        <groups:group groups:id="g" groups:kind="collection">
          <groups:listOfMembers><groups:member groups:metaIdRef="pm"/></groups:listOfMembers>
        </groups:group>
      </groups:listOfGroups>
    </comp:modelDefinition>
  </comp:listOfModelDefinitions>
</sbml>"#;

#[wasm_bindgen_test]
fn the_metaid_pair_covers_the_model_definitions() {
    let mut document = SbmlDocument::read(METAID_IN_A_DEFINITION).unwrap();
    let sites = document.references_to_metaid("pm").unwrap();
    assert_eq!(
        sites.length(),
        1,
        "the member inside the model definition is a site"
    );
    assert_eq!(
        string_field(&sites.get(0), "class").as_deref(),
        Some("member")
    );
    let renamed = document.rename_metaid("pm", "pm_two").unwrap();
    assert_eq!(renamed.length(), 2, "the declaration and the member");
    let written = document.to_xml_string().unwrap();
    assert!(
        written.contains(r#"groups:metaIdRef="pm_two""#),
        "{written}"
    );
    assert!(written.contains(r#"metaid="pm_two""#), "{written}");
    document.free();
}

// ------------------------------------------------------------------------------------------------
// 5. The metaid pair, on the same fixture (the deletion's `comp:metaIdRef` chain reference).
// ------------------------------------------------------------------------------------------------

#[wasm_bindgen_test]
fn the_metaid_scan_and_rename_follow_the_same_shape() {
    let mut document = SbmlDocument::read(COMP).unwrap();
    let sites = document.references_to_metaid("p80_raterule").unwrap();
    assert!(
        sites.length() >= 1,
        "the deletion refers to the rule's metaid"
    );
    let site = sites.get(0);
    assert_eq!(string_field(&site, "class").as_deref(), Some("deletion"));
    assert_eq!(
        string_field(&site, "attribute").as_deref(),
        Some("metaIdRef")
    );
    assert_eq!(string_field(&site, "refKind").as_deref(), Some("MetaId"));
    assert!(
        string_field(&site, "attributeNamespace")
            .unwrap_or_default()
            .contains("comp"),
        "the site says the attribute's namespace"
    );

    let renamed = document.rename_metaid("p80_raterule", "zzMeta1").unwrap();
    let mut declaration = 0usize;
    let mut listed = 0usize;
    for index in 0..renamed.length() {
        let site = renamed.get(index);
        let written = bool_field(&site, "rewritten").unwrap();
        if written {
            declaration += 1;
            assert_eq!(string_field(&site, "class").as_deref(), Some("rateRule"));
            assert_eq!(string_field(&site, "attribute").as_deref(), Some("metaid"));
            assert!(
                string_field(&site, "attributeNamespace").is_none(),
                "the core `metaid` declaration is in no namespace"
            );
        } else {
            listed += 1;
            assert_eq!(string_field(&site, "class").as_deref(), Some("deletion"));
            assert!(
                string_field(&site, "attributeNamespace")
                    .unwrap_or_default()
                    .contains("comp"),
                "the listed site says the attribute is a `comp:metaIdRef`"
            );
        }
    }
    assert_eq!(declaration, 1);
    assert_eq!(
        listed, 1,
        "the comp chain metaid reference is listed, not rewritten"
    );

    // A refused metaid rename carries the same markers.
    let failure = document
        .rename_metaid("p80_raterule", "zzMeta1")
        .unwrap_err();
    assert_eq!(
        failure.rename.as_ref().map(|it| it.kind),
        Some("unknown"),
        "the declaration moved in the previous rename; the old metaid is gone"
    );
    document.free();
}

// ------------------------------------------------------------------------------------------------
// 6. The failure model's edges: a freed document and a document without a model.
// ------------------------------------------------------------------------------------------------

#[wasm_bindgen_test]
fn a_freed_document_and_a_model_less_document_fail_cleanly() {
    let mut document = SbmlDocument::read(CHOLESTEROL).unwrap();
    document.free();
    let failure = document.references_to("species_7").unwrap_err();
    assert_eq!(failure.freed_class.as_deref(), Some("SbmlDocument"));
    let failure = document.rename_sid("species_7", "zzNew1").unwrap_err();
    assert_eq!(failure.freed_class.as_deref(), Some("SbmlDocument"));

    let mut blank = SbmlDocument::create_blank();
    assert_eq!(
        blank.references_to("anything").unwrap().length(),
        0,
        "a document without a model has no references"
    );
    let failure = blank.rename_sid("anything", "zzNew1").unwrap_err();
    assert!(
        failure.rename.is_none(),
        "the no-model refusal is not a RenameError"
    );
    assert!(failure.message.contains("<model>"));
    blank.free();
}

// ------------------------------------------------------------------------------------------------
// The helpers.
// ------------------------------------------------------------------------------------------------

/// The validation report as a sorted multiset of `(rule id, structural element path)` pairs: the
/// comparison the round-trip assertions use (the method is stated in the module page above).
fn issue_multiset(document: &SbmlDocument) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = document
        .validate()
        .expect("the fixture validates")
        .iter()
        .map(|issue| {
            (
                issue.rule().expect("the issue names its rule"),
                issue
                    .element()
                    .expect("the issue carries its element")
                    .path()
                    .expect("the element has a structural path"),
            )
        })
        .collect();
    rows.sort();
    rows
}

/// The `<comp:modelDefinition>` element with the identifier `id`.
fn model_definition(
    document: &SbmlDocument,
    id: &str,
) -> biodivine_lib_sbml_wasm_sys::element::XmlElement {
    let mut stack = vec![document.root().unwrap()];
    while let Some(element) = stack.pop() {
        if element.local_name().unwrap() == "modelDefinition"
            && element.attribute("id", None).unwrap().as_deref() == Some(id)
        {
            return element;
        }
        stack.extend(element.child_elements().unwrap());
    }
    panic!("the fixture declares the model definition {id}");
}

/// One string field.
fn string_field(value: &JsValue, key: &str) -> Option<String> {
    js_sys::Reflect::get(value, &key.into())
        .ok()
        .and_then(|it| it.as_string())
}

/// One object field.
fn object_field(value: &JsValue, key: &str) -> Option<JsValue> {
    js_sys::Reflect::get(value, &key.into())
        .ok()
        .filter(|it| it.dyn_ref::<js_sys::Object>().is_some())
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
    let _ = log.call1(&console, &JsValue::from_str(message));
}

// ------------------------------------------------------------------------------------------------
// 5. The identifier checks: the syntax predicates and the free checks and suggestions.
// ------------------------------------------------------------------------------------------------

#[wasm_bindgen_test]
fn the_syntax_predicates_answer_without_a_document() {
    use biodivine_lib_sbml_wasm_sys::references::{
        is_known_sbo_term, is_sbo_term, is_sid, is_unit_sid, is_xml_id,
    };
    assert!(is_sid("species_7"));
    assert!(!is_sid("7species"));
    assert!(is_unit_sid("per_second"));
    assert!(!is_unit_sid("per-second"));
    assert!(is_xml_id("meta-1"));
    assert!(!is_xml_id("1meta"));
    assert!(is_sbo_term("SBO:0000241"));
    assert!(!is_sbo_term("SBO:241"));
    assert!(is_known_sbo_term("SBO:0000241"));
    assert!(!is_known_sbo_term("SBO:9999999"));
}

#[wasm_bindgen_test]
fn the_free_checks_and_suggestions_keep_the_spaces_apart() {
    let mut document = SbmlDocument::read(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
            <model id="m">
                <listOfUnitDefinitions><unitDefinition id="per_second"/></listOfUnitDefinitions>
                <listOfCompartments>
                    <compartment id="c" constant="true"/>
                    <compartment id="c_2" constant="true"/>
                </listOfCompartments>
                <listOfParameters><parameter id="p" value="1" constant="true"/></listOfParameters>
            </model>
        </sbml>"#,
    )
    .unwrap();
    assert!(!document.is_sid_free("c").unwrap());
    assert!(
        document.is_sid_free("per_second").unwrap(),
        "a unit id is not an SId"
    );
    assert!(!document.is_unit_sid_free("per_second").unwrap());
    assert!(
        !document.is_unit_sid_free("second").unwrap(),
        "a predefined unit is reserved"
    );
    assert!(
        document.is_unit_sid_free("c").unwrap(),
        "an SId is not a unit id"
    );
    assert!(document.is_metaid_free("fresh-meta").unwrap());
    assert!(!document.is_metaid_free("1bad").unwrap());
    assert_eq!(document.suggest_free_sid("c").unwrap(), "c_3");
    assert_eq!(
        document.suggest_free_unit_sid("per_second").unwrap(),
        "per_second_2"
    );
    // The scoped forms answer for the same model element.
    let model = document.model().unwrap().expect("the model reads");
    let element = model.element().unwrap();
    assert!(!document.is_sid_free_in(&element, "c").unwrap());
    assert_eq!(document.suggest_free_sid_in(&element, "c").unwrap(), "c_3");
    // A scope that is not a model is refused.
    let root = document.root().unwrap();
    assert!(document.is_sid_free_in(&root, "c").is_err());
    document.free();
}

#[wasm_bindgen_test]
fn the_free_checks_scope_to_a_model_definition() {
    let mut document = SbmlDocument::read(COMP).unwrap();
    // `p80` is declared only in the model definition `moddef1`.
    assert!(
        document.is_sid_free("p80").unwrap(),
        "free in the main model"
    );
    let definition = model_definition(&document, "moddef1");
    assert!(!document.is_sid_free_in(&definition, "p80").unwrap());
    assert_eq!(
        document.suggest_free_sid_in(&definition, "p80").unwrap(),
        "p80_2"
    );
    document.free();
}
