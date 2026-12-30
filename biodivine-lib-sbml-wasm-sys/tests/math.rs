//! The [`MathNode`] tree wrapper (workbench spec section 5.3): the typed formula layer as a tree,
//! over a fixture whose kinetic laws are real MathML.
//!
//! The infix bridge is task A3; what pins here is the tree: the kind of every node on a path, the
//! children and the parent, the payload of the leaf kinds, and the serialisation of a subtree.

use biodivine_lib_sbml_wasm_sys::generated::math_elements::Cn;
use biodivine_lib_sbml_wasm_sys::{math::MathNode, SbmlDocument};
use wasm_bindgen_test::wasm_bindgen_test;

const CHOLESTEROL: &str =
    include_str!("../../test-inputs/cholesterol_metabolism_and_atherosclerosis.xml");

/// Every `<math>` element of the fixture's reactions and function definitions, as trees.
fn formulas(document: &SbmlDocument) -> Vec<MathNode> {
    let model = document.model().unwrap().unwrap();
    let mut found = Vec::new();
    let reactions = model
        .get_reactions_list()
        .unwrap()
        .expect("the reactions list");
    for index in 0..reactions.length().unwrap() {
        let reaction = reactions.get(index).unwrap();
        if let Some(kinetic_law) = reaction.get_kinetic_law().unwrap() {
            if let Some(math) = kinetic_law.get_math().unwrap() {
                let element = math.element().unwrap();
                found.push(
                    MathNode::from_element(&element)
                        .unwrap()
                        .expect("the kinetic law's math is in the subset"),
                );
            }
        }
    }
    if let Some(functions) = model.get_function_definitions_list().unwrap() {
        for index in 0..functions.length().unwrap() {
            let function = functions.get(index).unwrap();
            if let Some(math) = function.get_math().unwrap() {
                let element = math.element().unwrap();
                found.push(
                    MathNode::from_element(&element)
                        .unwrap()
                        .expect("the function definition's math is in the subset"),
                );
            }
        }
    }
    assert!(!found.is_empty(), "the fixture has formulas");
    found
}

/// The first formula of the fixture.
fn first_formula(document: &SbmlDocument) -> MathNode {
    formulas(document).into_iter().next().unwrap()
}

#[wasm_bindgen_test]
fn the_formula_tree_walks_from_the_root_to_a_leaf() {
    let mut document = SbmlDocument::read(CHOLESTEROL).unwrap();
    let root = first_formula(&document);
    assert_eq!(root.kind().unwrap(), "math");
    assert_eq!(root.element_name().unwrap(), "math");
    assert!(!root.is_operator().unwrap());
    assert!(!root.is_constant().unwrap());
    // The `<math>` root wraps the formula: an `apply`, a bare `ci`/`cn`, or a `lambda`.
    let children = root.children().unwrap();
    assert!(!children.is_empty(), "the formula has children");
    let mut node = children.into_iter().next().unwrap();
    let mut depth = 0;
    while depth < 40 {
        let grandchildren = node.children().unwrap();
        if grandchildren.is_empty() {
            break;
        }
        node = grandchildren.into_iter().next().unwrap();
        depth += 1;
    }
    // A node on the way down names its parent.
    assert!(
        node.parent().unwrap().is_some(),
        "a non-root node has a parent"
    );
    // The walk ends at a node with no children: a `ci`, a `cn`, a `csymbol`, or an operator
    // element (the operands of an `apply` are its children; the operator itself is a leaf).
    let kind = node.kind().unwrap();
    assert!(
        matches!(
            kind.as_str(),
            "ci" | "cn" | "csymbol" | "times" | "plus" | "minus" | "divide" | "power"
        ),
        "the walk ends at a leaf, met `{kind}`"
    );
    if kind == "ci" {
        assert!(node.ci_name().unwrap().is_some());
    }
    if kind == "cn" {
        assert!(node.cn_value().unwrap().is_some());
    }
    document.free();
}

#[wasm_bindgen_test]
fn a_constant_leaf_reports_its_name() {
    // The fixture's formulas contain numeric constants; find one `cn` and read its payload.
    let mut document = SbmlDocument::read(CHOLESTEROL).unwrap();
    let mut stack: Vec<MathNode> = formulas(&document);
    let mut found = None;
    while let Some(node) = stack.pop() {
        if node.kind().unwrap() == "cn" {
            found = Some(node);
            break;
        }
        stack.extend(node.children().unwrap());
    }
    let cn = found.expect("a formula contains a numeric constant");
    let value = cn.cn_value().unwrap().expect("a `cn` carries its text");
    assert!(!value.is_empty());
    // The serialisation of the subtree is MathML again.
    let xml = cn.to_xml_string().unwrap();
    assert!(xml.contains("<cn"), "the `cn` serialises: {xml}");
    document.free();
}

#[wasm_bindgen_test]
fn cn_tokens_split_a_two_token_number_at_the_sep() {
    let mut document = SbmlDocument::read(CHOLESTEROL).unwrap();
    let rational = MathNode::parse_infix(&document, "rational(1, 2)").unwrap();
    assert_eq!(
        rational.cn_tokens().unwrap(),
        Some(vec!["1".to_string(), "2".to_string()])
    );
    assert_eq!(rational.cn_value().unwrap(), Some("12".to_string()));

    let e_notation = MathNode::parse_infix(&document, "12e3").unwrap();
    assert_eq!(
        e_notation.cn_tokens().unwrap(),
        Some(vec!["12".to_string(), "3".to_string()])
    );
    assert_eq!(e_notation.cn_value().unwrap(), Some("123".to_string()));

    let plain = MathNode::parse_infix(&document, "42").unwrap();
    assert_eq!(plain.cn_tokens().unwrap(), Some(vec!["42".to_string()]));
    assert_eq!(plain.cn_value().unwrap(), Some("42".to_string()));

    // A node that is not a `cn` answers `null` for both.
    let identifier = MathNode::parse_infix(&document, "x").unwrap();
    assert!(identifier.cn_tokens().unwrap().is_none());
    assert!(identifier.cn_value().unwrap().is_none());

    // The generated `Cn` class reads the same split, and `setTokens` writes the `sep` back.
    let cn = Cn::from_library(rational.element().unwrap().rust().unwrap());
    assert_eq!(cn.tokens().unwrap(), ["1", "2"]);
    cn.set_tokens(vec!["3".to_string(), "4".to_string()])
        .unwrap();
    assert_eq!(cn.tokens().unwrap(), ["3", "4"]);
    assert_eq!(
        rational.cn_tokens().unwrap(),
        Some(vec!["3".to_string(), "4".to_string()])
    );
    document.free();
}

#[wasm_bindgen_test]
fn the_operator_and_constant_name_tables_are_the_library_ones() {
    let operators = biodivine_lib_sbml_wasm_sys::math::math_operator_names();
    assert!(operators.contains(&"plus".to_string()));
    assert!(operators.contains(&"divide".to_string()));
    let constants = biodivine_lib_sbml_wasm_sys::math::math_constant_names();
    assert!(constants.contains(&"pi".to_string()));
    assert!(constants.contains(&"exponentiale".to_string()));
}

#[wasm_bindgen_test]
fn a_node_of_another_document_is_refused_not_trapped() {
    // `Math.setExpression` and `Math.push` attach through the DOM, which panics on a node of
    // another document; the generated members check first and fail instead.
    let mut document = SbmlDocument::read(CHOLESTEROL).unwrap();
    let mut other = SbmlDocument::read(CHOLESTEROL).unwrap();
    let reaction = document
        .model()
        .unwrap()
        .unwrap()
        .get_reactions_list()
        .unwrap()
        .unwrap()
        .get(0)
        .unwrap();
    let math = reaction
        .get_kinetic_law()
        .unwrap()
        .expect("the first reaction has a kinetic law")
        .get_math()
        .unwrap()
        .expect("the kinetic law has a formula");
    let before = document.to_xml_string().unwrap();
    let foreign = MathNode::parse_infix(&other, "x + 1").unwrap();
    for failure in [
        math.set_expression(&foreign)
            .expect_err("a foreign expression fails"),
        math.push(&foreign).expect_err("a foreign push fails"),
    ] {
        assert!(
            failure.message.contains("another document"),
            "{}",
            failure.message
        );
    }
    assert_eq!(document.to_xml_string().unwrap(), before);
    // A node of the same document is accepted.
    let own = MathNode::parse_infix(&document, "x + 1").unwrap();
    math.set_expression(&own).unwrap();
    assert_ne!(document.to_xml_string().unwrap(), before);
    document.free();
    other.free();
}
