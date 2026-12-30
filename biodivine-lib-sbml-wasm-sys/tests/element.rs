//! The generic element wrapper's attribute reads: by expanded name (namespace URI required)
//! and by local name alone, the latter reaching package attributes without knowing their
//! namespace URI.

use biodivine_lib_sbml_wasm_sys::SbmlDocument;
use wasm_bindgen_test::wasm_bindgen_test;

#[wasm_bindgen_test]
fn attribute_by_local_name_reads_package_attributes_without_a_namespace_uri() {
    let mut document = SbmlDocument::read(
        r##"<?xml version="1.0" encoding="UTF-8"?>
        <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
              xmlns:qual="http://www.sbml.org/sbml/level3/version1/qual/version1"
              xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
              level="3" version="2">
          <model id="m">
            <listOfSpecies>
              <species id="s1" qual:id="q1" rdf:about="#s1"/>
            </listOfSpecies>
          </model>
        </sbml>"##,
    )
    .expect("the document reads");
    let root = document.root().unwrap();
    let model = root.child_elements().unwrap().into_iter().next().unwrap();
    let list = model.child_elements().unwrap().into_iter().next().unwrap();
    let species = list.child_elements().unwrap().into_iter().next().unwrap();
    assert_eq!(species.local_name().unwrap(), "species");

    // The local-name read reaches both namespaced attributes without a URI, and the
    // un-namespaced `id` wins over the namespaced one of the same local name.
    assert_eq!(
        species.attribute_by_local_name("id").unwrap().as_deref(),
        Some("s1")
    );
    assert_eq!(
        species.attribute_by_local_name("about").unwrap().as_deref(),
        Some("#s1")
    );
    assert_eq!(species.attribute_by_local_name("missing").unwrap(), None);

    // The expanded-name read still answers the same values when given the URI.
    assert_eq!(
        species
            .attribute(
                "about",
                Some("http://www.w3.org/1999/02/22-rdf-syntax-ns#".to_string()),
            )
            .unwrap()
            .as_deref(),
        Some("#s1")
    );
    assert_eq!(
        species
            .attribute(
                "id",
                Some("http://www.sbml.org/sbml/level3/version1/qual/version1".to_string()),
            )
            .unwrap()
            .as_deref(),
        Some("q1")
    );

    // A freed element fails instead of trapping.
    let mut species = species;
    species.free();
    let failure = species
        .attribute_by_local_name("id")
        .expect_err("a freed element fails");
    assert_eq!(failure.freed_class.as_deref(), Some("XmlElement"));
    document.free();
}
