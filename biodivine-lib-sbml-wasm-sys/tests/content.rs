//! Setting formulas, notes and annotations through the bindings: `setMath` /
//! `setMathInfix` on a formula site, `Math.fromInfix`, and the `SBase` content
//! setters `setNotesFromXhtml` / `setAnnotationFromXml`.
//!
//! What pins here is the write contract: a formula written from infix reads back
//! through the same site, a notes fragment lands in the XHTML namespace with its
//! declaration on the content element, an annotation subtree keeps its namespaces,
//! and a malformed source throws without changing the document.

use biodivine_lib_sbml_wasm_sys::generated::math_elements::Math;
use biodivine_lib_sbml_wasm_sys::math::MathNode;
use biodivine_lib_sbml_wasm_sys::SbmlDocument;
use wasm_bindgen_test::wasm_bindgen_test;

const DOCUMENT: &str = r##"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"><model id="m"><listOfCompartments><compartment id="c" constant="true"/></listOfCompartments><listOfReactions><reaction id="r" reversible="false"><kineticLaw/></reaction></listOfReactions></model></sbml>"##;

fn kinetic_law(
    document: &SbmlDocument,
) -> biodivine_lib_sbml_wasm_sys::generated::core::KineticLaw {
    document
        .model()
        .unwrap()
        .expect("the document has a model")
        .get_reactions_list()
        .unwrap()
        .expect("the reactions list")
        .get(0)
        .unwrap()
        .get_kinetic_law()
        .unwrap()
        .expect("the reaction has a kinetic law")
}

#[wasm_bindgen_test]
fn set_math_infix_writes_a_formula_that_reads_back() {
    let document = SbmlDocument::read(DOCUMENT).expect("the document reads");
    let law = kinetic_law(&document);
    law.set_math_infix("k1 * S1").expect("a formula");
    let node = law.math_node().unwrap().expect("the formula was written");
    assert_eq!(node.kind().unwrap(), "math");
    // A bad infix text throws and keeps the previous formula.
    assert!(law.set_math_infix("k1 *").is_err());
    assert!(law.math_node().unwrap().is_some());
    // The MathNode form replaces it, from a parsed node.
    let parsed = MathNode::parse_infix(&document, "k2 + 1").expect("a formula");
    law.set_math(&parsed).expect("a node");
    assert!(law.math_node().unwrap().is_some());
}

#[wasm_bindgen_test]
fn math_from_infix_builds_a_declared_formula() {
    let document = SbmlDocument::read(DOCUMENT).expect("the document reads");
    let formula = Math::from_infix(&document, "2 * x").expect("a formula");
    assert_eq!(
        formula.node().unwrap().to_xml_string().unwrap(),
        "<math xmlns=\"http://www.w3.org/1998/Math/MathML\"><apply><times/><cn type=\"integer\">2</cn><ci>x</ci></apply></math>"
    );
    assert!(Math::from_infix(&document, "2 *").is_err());
}

#[wasm_bindgen_test]
fn set_notes_from_xhtml_writes_xhtml_content() {
    let document = SbmlDocument::read(DOCUMENT).expect("the document reads");
    let model = document.model().unwrap().expect("the document has a model");
    model
        .set_notes_from_xhtml("<p>hello</p>")
        .expect("well-formed XHTML content");
    let written = document.to_xml_string().unwrap();
    assert!(
        written.contains(r#"<p xmlns="http://www.w3.org/1999/xhtml">hello</p>"#),
        "{written}"
    );
    assert!(model.get_notes().unwrap().is_some());
    assert!(model.set_notes_from_xhtml("<p>unclosed").is_err());
    assert_eq!(
        document.to_xml_string().unwrap(),
        written,
        "a malformed source leaves the document unchanged"
    );
}

#[wasm_bindgen_test]
fn set_annotation_from_xml_writes_the_subtree_with_its_namespaces() {
    let document = SbmlDocument::read(DOCUMENT).expect("the document reads");
    let model = document.model().unwrap().expect("the document has a model");
    model
        .set_annotation_from_xml(
            r#"<annotation><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="urn:x"/></rdf:RDF></annotation>"#,
        )
        .expect("well-formed annotation source");
    let written = document.to_xml_string().unwrap();
    assert!(
        written.contains(r#"xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#""#),
        "{written}"
    );
    assert!(model.get_annotation().unwrap().is_some());
    assert!(model.set_annotation_from_xml("<foo/>").is_err());
    assert_eq!(
        document.to_xml_string().unwrap(),
        written,
        "a refused source leaves the document unchanged"
    );
}
