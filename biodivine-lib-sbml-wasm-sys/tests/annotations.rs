//! The MIRIAM / RDF qualifier statements of an element, through the `XmlElement` bridge:
//! add, read and remove, plus the `identifiersOrgUrl` helper.

use biodivine_lib_sbml_wasm_sys::annotations::identifiers_org_url;
use biodivine_lib_sbml_wasm_sys::SbmlDocument;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_test::wasm_bindgen_test;

const BQBIOL: &str = "http://biomodels.net/biology-qualifiers/";

fn field(value: &JsValue, key: &str) -> Option<String> {
    js_sys::Reflect::get(value, &key.into())
        .ok()
        .and_then(|it| it.as_string())
}

fn resources_of(value: &JsValue) -> Vec<String> {
    let array = js_sys::Reflect::get(value, &"resources".into())
        .expect("a statement carries its resources")
        .dyn_into::<js_sys::Array>()
        .expect("resources is an array");
    (0..array.length())
        .filter_map(|index| array.get(index).as_string())
        .collect()
}

#[wasm_bindgen_test]
fn qualifier_statements_round_trip_through_the_element_bridge() {
    let mut document = SbmlDocument::read(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
          <model id="m">
            <listOfCompartments>
              <compartment id="c" constant="true"/>
            </listOfCompartments>
          </model>
        </sbml>"#,
    )
    .expect("the document reads");
    let model = document
        .root()
        .unwrap()
        .child_elements()
        .unwrap()
        .into_iter()
        .next()
        .unwrap();
    assert_eq!(model.qualifier_statements().unwrap().length(), 0);

    model
        .add_qualifier_statement(BQBIOL, "is", "urn:miriam:chebi:CHEBI:15393")
        .expect("the add is accepted");
    let statements = model.qualifier_statements().unwrap();
    assert_eq!(statements.length(), 1);
    let statement = statements.get(0);
    assert_eq!(field(&statement, "namespace").as_deref(), Some(BQBIOL));
    assert_eq!(field(&statement, "qualifier").as_deref(), Some("is"));
    assert_eq!(resources_of(&statement), ["urn:miriam:chebi:CHEBI:15393"]);

    assert_eq!(
        identifiers_org_url("urn:miriam:pubmed:19233211").as_deref(),
        Some("https://identifiers.org/pubmed:19233211")
    );
    assert_eq!(identifiers_org_url("urn:casq:function:FAS"), None);

    assert!(model
        .remove_qualifier_statement(BQBIOL, "is", "urn:miriam:chebi:CHEBI:15393")
        .unwrap());
    assert_eq!(model.qualifier_statements().unwrap().length(), 0);
    assert!(!model
        .remove_qualifier_statement(BQBIOL, "is", "urn:miriam:chebi:CHEBI:15393")
        .unwrap());

    // An unknown qualifier namespace URL is refused, not written.
    assert!(model
        .add_qualifier_statement("http://example.org/qualifiers/", "is", "urn:miriam:x:1")
        .is_err());
    document.free();
}
