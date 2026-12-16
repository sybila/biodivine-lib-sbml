//! The infix bridge of task A3 (workbench spec sections 5.3 and 6.1): `MathNode.toInfix` and
//! `MathNode.parseInfix` over the library's `math::infix` printer and parser.
//!
//! What pins here is the boundary contract, stated once in the crate's `BINDINGS.md`:
//!
//!   * the **census**: every `<math>` of every `test-inputs/` fixture prints, and the lossless
//!     ones parse back to a structurally equal tree. The counts are asserted against the
//!     library's pinned census (235 formulas: 226 lossless, 9 flagged) and fail loudly with a
//!     per-fixture diagnostic on any mismatch — never silently skip;
//!   * the **error spans**: the exposed `start`/`end` are the UTF-16 code-unit offsets a
//!     JavaScript editor underlines with (the library's parser reports UTF-8 byte spans; the
//!     bridge converts), proven by slicing a JS string with the exposed offsets;
//!   * the **lossless verdict**: a `semantics`-containing formula, a distribution `csymbol`
//!     formula and a `multi` `ci`-attribute formula all come back flagged, with the offender's
//!     raw XML attached (the UI needs no further parsing to offer the raw-XML view);
//!   * the **failure model**: a freed document or node fails with the layer's structured errors
//!     instead of trapping.

mod fixtures {
    include!(concat!(env!("OUT_DIR"), "/fixtures.rs"));
}

use biodivine_lib_sbml_wasm_sys::error::SyntaxSpanError;
use biodivine_lib_sbml_wasm_sys::generated::math_elements::Cn;
use biodivine_lib_sbml_wasm_sys::math::MathNode;
use biodivine_lib_sbml_wasm_sys::{SbmlDocument, XmlElement};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;

/// The MathML namespace: the census walk looks for `<math>` elements in it, exactly as the
/// library's own census test does (`NS_MATHML`).
const NS_MATHML: &str = "http://www.w3.org/1998/Math/MathML";

const CHOLESTEROL: &str =
    include_str!("../../test-inputs/cholesterol_metabolism_and_atherosclerosis.xml");

// ------------------------------------------------------------------------------------------------
// The census: every `<math>` of every fixture, through the bridge.
// ------------------------------------------------------------------------------------------------

/// The census of the library's pinned property test (2026-12, `test-inputs/` at that commit):
/// (total, lossless, flagged). The wasm sweep must land on the same numbers; a fixture that gains
/// or loses a formula, or a formula whose category changes, fails the sweep until both censuses
/// are revisited together.
const PINNED_CENSUS: (usize, usize, usize) = (235, 226, 9);

#[wasm_bindgen_test]
fn the_infix_census_round_trips_and_matches_the_library_census() {
    let mut totals = (0usize, 0usize, 0usize); // (total, lossless, flagged)
    let mut per_fixture: Vec<(String, usize, usize, usize)> = Vec::new();

    for fixture in fixtures::FIXTURES {
        // Every fixture of `test-inputs/` is well-formed XML (the A1 sweep proves it); a fixture
        // that stops reading is a loud failure, not a skip.
        let mut document = SbmlDocument::read(fixture.source).unwrap_or_else(|failure| {
            panic!("`{}`: the fixture must read: {failure}", fixture.name)
        });
        let math_elements = math_elements_of(&document);

        let (mut total, mut lossless, mut flagged) = (0, 0, 0);
        for element in &math_elements {
            total += 1;
            let math = MathNode::from_element(element)
                .unwrap_or_else(|failure| panic!("`{}`: {failure}", fixture.name))
                .unwrap_or_else(|| panic!("`{}`: a MathML `math` must be a node", fixture.name));
            let infix = to_infix_object(&math, &fixture.name);
            let text = string_field(&infix, "text");
            let losslessly_editable = bool_field(&infix, "losslesslyEditable");
            let offenders = offenders_of(&infix);
            if losslessly_editable {
                // Category (a): the text parses back, through the bridge, to an equal tree.
                let parsed_node =
                    MathNode::parse_infix(&mut document, &text).unwrap_or_else(|failure| {
                        panic!(
                            "`{}`: the lossless text must parse: {failure}",
                            fixture.name
                        )
                    });
                let expression = math
                    .children()
                    .unwrap()
                    .into_iter()
                    .next()
                    .expect("a lossless formula has an expression child");
                assert!(
                    structurally_equal(&expression, &parsed_node),
                    "`{}`: `{text}` must parse back to an equal tree\n  original: {}\n  parsed:   {}",
                    fixture.name,
                    expression.to_xml_string().unwrap(),
                    parsed_node.to_xml_string().unwrap(),
                );
                assert!(
                    offenders.is_empty(),
                    "`{}`: a lossless formula has no offenders",
                    fixture.name
                );
                lossless += 1;
            } else {
                // Category (b): flagged. The verdict drops, and the bridge names where the loss
                // lives: the marker in the text (the printer replaced the offending subtree) and
                // an offender carrying the subtree's raw XML. The flagged formulas are asserted
                // through the flag and the fallback data, never through tree equality.
                let marker = string_field(&infix, "marker");
                assert!(
                    text.contains(&marker) || !offenders.is_empty(),
                    "`{}`: a flagged formula must carry the marker or an offender: `{text}`",
                    fixture.name
                );
                assert!(
                    !offenders.is_empty(),
                    "`{}`: a flagged formula names its offending subtrees: `{text}`",
                    fixture.name
                );
                for offender in &offenders {
                    assert!(
                        offender.xml.starts_with('<') && offender.xml.contains('>'),
                        "`{}`: the offender's XML must be a subtree serialisation: {}",
                        fixture.name,
                        offender.xml
                    );
                }
                flagged += 1;
            }
        }
        per_fixture.push((fixture.name.to_string(), total, lossless, flagged));
        totals.0 += total;
        totals.1 += lossless;
        totals.2 += flagged;
        document.free();
    }

    log(&format!(
        "infix census (bridge): {} fixtures, {} formulas, {} lossless, {} flagged",
        fixtures::FIXTURES.len(),
        totals.0,
        totals.1,
        totals.2
    ));
    for (name, total, lossless, flagged) in &per_fixture {
        if *total > 0 {
            log(&format!(
                "  {name}: {total} formulas, {lossless} lossless, {flagged} flagged"
            ));
        }
    }
    assert_eq!(
        totals, PINNED_CENSUS,
        "the bridge census moved: {totals:?}, pinned {PINNED_CENSUS:?}; per-fixture counts: {per_fixture:?}",
    );
}

/// Every `<math>` element of the document (in the MathML namespace), in document order — the
/// same set the library's census walk collects.
fn collect_math_elements(root: &XmlElement, out: &mut Vec<XmlElement>) {
    for child in root.child_elements().expect("the children read") {
        let is_math = child.local_name().expect("the name reads") == "math"
            && child.namespace_uri().expect("the namespace reads") == NS_MATHML;
        if is_math {
            out.push(child.clone());
        }
        collect_math_elements(&child, out);
    }
}

fn math_elements_of(document: &SbmlDocument) -> Vec<XmlElement> {
    let mut elements = Vec::new();
    collect_math_elements(&document.root().expect("the root"), &mut elements);
    elements
}

// ------------------------------------------------------------------------------------------------
// The structural-equality criterion (BINDINGS.md): the JS-side reading of the library's
// documented normalisation, through the `MathNode` accessors.
// ------------------------------------------------------------------------------------------------

/// Two formula trees are structurally equal when, recursively:
///
///   * their element names (`kind`) agree;
///   * a `ci` agrees when its identifier text does (whitespace normalised) and its attribute set
///     does (a lossless `ci` carries none — the printer flags any attribute — but the comparison
///     does not rely on that);
///   * a `cn` agrees when its payload text does (whitespace normalised), its `<sep>` count does,
///     its `type` does for a two-token number (a one-token number's type normalises away), its
///     `sbml:units` does, and its child-element count does;
///   * a `csymbol` agrees when its `definitionURL` does (the name text and the `encoding`
///     attribute normalise away);
///   * every other kind agrees when it has the same number of typed children and they pairwise
///     agree (the lossless category contains no untyped child — the printer flags those — so
///     typed children are the whole story).
fn structurally_equal(a: &MathNode, b: &MathNode) -> bool {
    let kind = a.kind().expect("the kind reads");
    if kind != b.kind().expect("the kind reads") {
        return false;
    }
    match kind.as_str() {
        "ci" => {
            normalize(a.ci_name().expect("reads").as_deref().unwrap_or(""))
                == normalize(b.ci_name().expect("reads").as_deref().unwrap_or(""))
                && attributes_of(a) == attributes_of(b)
        }
        "cn" => cn_equal(a, b),
        "csymbol" => a.csymbol_url().expect("reads") == b.csymbol_url().expect("reads"),
        _ => {
            let children_a = a.children().expect("the children read");
            let children_b = b.children().expect("the children read");
            children_a.len() == children_b.len()
                && children_a
                    .iter()
                    .zip(children_b.iter())
                    .all(|(x, y)| structurally_equal(x, y))
        }
    }
}

fn cn_equal(a: &MathNode, b: &MathNode) -> bool {
    let element_a = a.element().expect("the element reads");
    let element_b = b.element().expect("the element reads");
    let seps_a = count_seps(&element_a);
    let seps_b = count_seps(&element_b);
    if seps_a != seps_b {
        return false;
    }
    if seps_a >= 1 {
        // A two-token number: the type decides how the tokens read, so it must agree (an absent
        // type reads as `real` on both sides, the library's default).
        let type_a = a
            .cn_type()
            .expect("reads")
            .unwrap_or_else(|| "real".to_string());
        let type_b = b
            .cn_type()
            .expect("reads")
            .unwrap_or_else(|| "real".to_string());
        if type_a != type_b {
            return false;
        }
    }
    normalize(a.cn_value().expect("reads").as_deref().unwrap_or(""))
        == normalize(b.cn_value().expect("reads").as_deref().unwrap_or(""))
        && normalize(a.cn_units().expect("reads").as_deref().unwrap_or(""))
            == normalize(b.cn_units().expect("reads").as_deref().unwrap_or(""))
        && element_a.child_elements().expect("reads").len()
            == element_b.child_elements().expect("reads").len()
}

/// The number of `<sep>` children of a `cn` (the split points of its payload tokens).
fn count_seps(element: &XmlElement) -> usize {
    element
        .child_elements()
        .expect("the children read")
        .iter()
        .filter(|child| child.local_name().expect("reads") == "sep")
        .count()
}

/// The attributes of a node's element as a sorted `name@namespaceUri=value` list.
fn attributes_of(node: &MathNode) -> Vec<String> {
    let mut entries: Vec<String> = node
        .element()
        .expect("the element reads")
        .attributes()
        .expect("the attributes read")
        .iter()
        .map(|entry| {
            format!(
                "{}@{}={}",
                string_field(&entry, "name"),
                string_field(&entry, "namespaceUri"),
                string_field(&entry, "value")
            )
        })
        .collect();
    entries.sort();
    entries
}

/// Whitespace normalisation, the library's one: surrounding whitespace removed, runs inside
/// collapsed.
fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

// ------------------------------------------------------------------------------------------------
// The error spans: exact offsets, in the units the UI can use.
// ------------------------------------------------------------------------------------------------

/// The error-span table of the library's parser, through the bridge: the exposed offsets are the
/// JavaScript string offsets (identical to the byte offsets for these ASCII inputs). The table is
/// the library's own (its `the_error_spans` test), so the two layers cannot drift.
#[wasm_bindgen_test]
fn the_error_spans_are_exact() {
    let table: &[(&str, usize, usize, &str)] = &[
        ("", 0, 0, "expected an expression"),
        ("+", 0, 1, "unexpected +"),
        ("a +", 3, 3, "expected an expression"),
        ("(a + b", 6, 6, "`)`"),
        ("a)", 1, 2, "unexpected )"),
        ("a $ b", 2, 3, "does not know the character"),
        ("a = b", 2, 3, "write `==`"),
        ("a <> b", 2, 4, "write `!=`"),
        ("a & b", 2, 3, "write `&&`"),
        ("a | b", 2, 3, "write `||`"),
        ("a == == b", 5, 7, "unexpected =="),
        ("a < b < c", 6, 7, "do not chain"),
        ("a == b != c", 7, 9, "do not chain"),
        ("a ^ b ^ c", 6, 7, "does not chain"),
        ("n!", 1, 2, "unexpected !"),
        ("sin()", 5, 5, "takes 1 arguments"),
        ("min()", 5, 5, "at least one argument"),
        ("delay(x)", 8, 8, "takes 2 arguments"),
        ("rateOf(S, t)", 12, 12, "takes 1 arguments"),
        ("implies(a)", 10, 10, "takes 2 arguments"),
        ("rational(1.5, 2)", 16, 16, "integer literals"),
        ("piecewise()", 11, 11, "at least one argument"),
        ("2 x +", 5, 5, "expected an expression"),
    ];
    let mut document = SbmlDocument::create_blank();
    for (input, start, end, fragment) in table {
        let spans = refused(document_ref(&document), input, "<span table>");
        assert_eq!(
            spans.len(),
            1,
            "`{input}`: the parse reports the first fatal error"
        );
        let error = &spans[0];
        assert_eq!(
            (error.start, error.end),
            (*start, *end),
            "`{input}`: the span of {:?} is {}..{}, expected {}..{}",
            error.message,
            error.start,
            error.end,
            start,
            end
        );
        assert!(
            error.message.contains(fragment),
            "`{input}`: {:?} should contain `{fragment}`",
            error.message
        );
    }
    document.free();
}

/// The byte-to-UTF-16 conversion the bridge performs: the exposed offsets slice out exactly the
/// offending characters of a non-ASCII formula, which is what the workbench's editor (CodeMirror,
/// JavaScript string offsets) underlines with. The library's parser reports UTF-8 byte spans; on
/// these inputs the two disagree, and the exposed ones are the JavaScript ones. (The grammar's
/// tokens are ASCII, so a non-ASCII character is always the unexpected character the tokenizer
/// refuses at it — the error sits on the character itself, before or after it.)
#[wasm_bindgen_test]
fn the_spans_are_the_offsets_a_javascript_editor_underlines_with() {
    let cases: &[(&str, usize, usize, &str)] = &[
        // `α` is two UTF-8 bytes and one UTF-16 unit.
        ("α + b", 0, 1, "α"),
        ("k1 + α * 2", 5, 6, "α"),
        // An astral character is four UTF-8 bytes and a surrogate pair (two UTF-16 units).
        ("😀 + 1", 0, 2, "😀"),
        ("k1 * S1 + 😀", 10, 12, "😀"),
        ("k1 + 😀", 5, 7, "😀"),
    ];
    let mut document = SbmlDocument::create_blank();
    for (input, start, end, sliced) in cases {
        let spans = refused(document_ref(&document), input, "<span test>");
        assert_eq!(spans.len(), 1, "`{input}`: one error");
        let error = &spans[0];
        assert!(
            error.message.contains("does not know the character"),
            "`{input}`: {:?} must refuse the character",
            error.message
        );
        assert_eq!(
            (error.start, error.end),
            (*start, *end),
            "`{input}`: the span is {}..{}, expected {}..{} (the byte span of the character is \
             different; the exposed one is the JavaScript offset)",
            error.start,
            error.end,
            start,
            end
        );
        // The proof the offsets are the UI's: slicing the JavaScript string with them yields
        // exactly the characters the error points at.
        let text: js_sys::JsString = (*input).into();
        let slice: String = text.slice(error.start as u32, error.end as u32).into();
        assert_eq!(
            slice, *sliced,
            "`{input}`: slice({},{}) must be `{sliced}`",
            error.start, error.end
        );
    }
    document.free();
}

// ------------------------------------------------------------------------------------------------
// The lossless verdict and the raw-XML fallback.
// ------------------------------------------------------------------------------------------------

/// A formula the text form cannot carry: a `<semantics>` wrapper. The verdict drops, the text is
/// the marker, and the offender carries the raw XML — the UI offers the raw-XML view without any
/// further parsing.
#[wasm_bindgen_test]
fn a_semantics_formula_is_flagged_and_offers_its_raw_xml() {
    let mut document = SbmlDocument::read(SEMANTICS_FIXTURE).expect("the semantics fixture reads");
    let math = only_math_element(&document);
    let math_node = MathNode::from_element(&math)
        .expect("the node reads")
        .expect("a MathML math is a node");
    let infix = to_infix_object(&math_node, "semantics fixture");
    let text = string_field(&infix, "text");
    let marker = string_field(&infix, "marker");
    assert!(!bool_field(&infix, "losslesslyEditable"));
    // The whole formula prints as the marker: the `<math>` root's only child is outside the
    // subset's text form.
    assert_eq!(text, marker, "the formula prints as the marker alone");
    let offenders = offenders_of(&infix);
    assert_eq!(offenders.len(), 1, "one offending subtree: {offenders:?}");
    assert!(
        offenders[0].opaque,
        "the printer replaced it with the marker"
    );
    assert!(
        offenders[0].xml.contains("<semantics"),
        "the offender's XML is the formula, raw: {}",
        offenders[0].xml
    );

    // The same verdict on the `<semantics>` node itself: the offender is the wrapper.
    let semantics_node = MathNode::from_element(&find_element(&math, "semantics"))
        .expect("the node reads")
        .expect("a `semantics` element is a node of the subset");
    let infix = to_infix_object(&semantics_node, "semantics fixture");
    assert!(!bool_field(&infix, "losslesslyEditable"));
    let offenders = offenders_of(&infix);
    assert_eq!(offenders.len(), 1);
    assert!(offenders[0].opaque);
    assert!(offenders[0].xml.contains("<semantics"));
    document.free();
}

/// The two fixture kinds the library's census flags: a distribution `csymbol` (the printer
/// replaces the whole call with the marker) and a `multi` `ci` carrying a `multi:speciesReference`
/// attribute (the identifier prints verbatim, the attribute drops).
#[wasm_bindgen_test]
fn the_distrib_and_multi_flagged_formulas_carry_their_fallback_data() {
    // The distribution fixture: one flagged formula, the offender is the opaque call.
    let mut document = SbmlDocument::read(include_str!(
        "../../test-inputs/distrib/example_mh_mech.xml"
    ))
    .expect("the distrib fixture reads");
    let flagged = flagged_formulas(&document, "distrib");
    assert_eq!(
        flagged.len(),
        1,
        "the census flags one formula of this fixture"
    );
    let text = string_field(&flagged[0], "text");
    assert!(text.contains(&string_field(&flagged[0], "marker")));
    let offenders = offenders_of(&flagged[0]);
    assert!(!offenders.is_empty());
    assert!(
        offenders.iter().all(|offender| offender.opaque),
        "the distribution call prints as the marker: {offenders:?}"
    );
    assert!(
        offenders[0].xml.contains("csymbol"),
        "the offender's XML names the distribution symbol: {}",
        offenders[0].xml
    );
    document.free();

    // The multi fixture: two flagged formulas, printed verbatim (no marker), the offenders are
    // the `ci` elements that carry the `multi:` attributes the text form drops.
    let mut document =
        SbmlDocument::read(include_str!("../../test-inputs/multi/multi_example4.xml"))
            .expect("the multi fixture reads");
    let flagged = flagged_formulas(&document, "multi");
    assert_eq!(
        flagged.len(),
        2,
        "the census flags two formulas of this fixture"
    );
    for infix in &flagged {
        let text = string_field(infix, "text");
        assert!(
            !text.contains(&string_field(infix, "marker")),
            "the identifier prints verbatim: `{text}`"
        );
        let offenders = offenders_of(infix);
        assert!(
            !offenders.is_empty(),
            "the `ci` elements that carry the attributes are the offenders: {offenders:?}"
        );
        for offender in &offenders {
            assert!(!offender.opaque, "a `ci` is not replaced by the marker");
            assert!(
                offender.xml.contains("<ci"),
                "the offender's XML is a `ci`: {}",
                offender.xml
            );
        }
    }
    document.free();
}

/// The flagged formulas of a document, as `toInfix` answers.
fn flagged_formulas(document: &SbmlDocument, who: &str) -> Vec<JsValue> {
    math_elements_of(document)
        .iter()
        .map(|element| {
            let node = MathNode::from_element(element)
                .expect("the node reads")
                .expect("a MathML math is a node");
            to_infix_object(&node, who)
        })
        .filter(|infix| !bool_field(infix, "losslesslyEditable"))
        .collect()
}

/// A formula built through the bridge round-trips: `parseInfix` gives a node whose `toInfix`
/// answers the same text, losslessly editable.
#[wasm_bindgen_test]
fn an_infix_formula_round_trips_through_the_bridge() {
    let mut document = SbmlDocument::create_blank();
    let node = MathNode::parse_infix(&mut document, "k1 * S1 + 2")
        .expect("the text is a formula of the subset");
    assert_eq!(node.kind().unwrap(), "apply");
    let infix = to_infix_object(&node, "round trip");
    assert!(bool_field(&infix, "losslesslyEditable"));
    assert_eq!(string_field(&infix, "text"), "k1 * S1 + 2");
    assert!(offenders_of(&infix).is_empty());
    document.free();
}

// ------------------------------------------------------------------------------------------------
// The units of a `cn`, both through the tree node and through the generated class (task A3
// landed the deferral).
// ------------------------------------------------------------------------------------------------

#[wasm_bindgen_test]
fn the_units_of_a_cn_cross_the_boundary() {
    let mut document =
        SbmlDocument::read(include_str!("../../test-inputs/test-fbc/example_fbc.xml"))
            .expect("the fbc fixture reads");
    // The tree node reads `sbml:units` by local name.
    let mut found = None;
    for element in math_elements_of(&document) {
        let math = MathNode::from_element(&element)
            .expect("reads")
            .expect("a MathML math is a node");
        let mut stack = vec![math];
        while let Some(node) = stack.pop() {
            if node.kind().unwrap() == "cn" {
                if let Some(units) = node.cn_units().unwrap() {
                    found = Some((node, units));
                    break;
                }
            }
            stack.extend(node.children().unwrap());
        }
        if found.is_some() {
            break;
        }
    }
    let (node, units) = found.expect("the fixture carries a `cn` with units");
    assert!(
        matches!(units.as_str(), "dimensionless" | "mM" | "second"),
        "the fixture's units: {units}"
    );
    // A node that is not a `cn` answers `null`: the `<math>` root of the same formula.
    let root = MathNode::from_element(&math_elements_of(&document)[0])
        .expect("reads")
        .expect("a MathML math is a node");
    assert!(root.cn_units().unwrap().is_none());

    // The generated class reads, writes (the prefixed `sbml:units` spelling) and clears.
    let cn = Cn::from_library(node.element().unwrap().rust().unwrap());
    assert_eq!(
        cn.get_units().unwrap().as_string(),
        Some(units.clone()),
        "the property reads the attribute"
    );
    cn.set_units(&JsValue::from_str("second")).unwrap();
    assert_eq!(
        cn.get_units().unwrap().as_string(),
        Some("second".to_string())
    );
    let written = node.to_xml_string().unwrap();
    assert!(
        written.contains("second"),
        "the write lands on the element: {written}"
    );
    cn.clear_units().unwrap();
    assert!(cn.get_units().unwrap().is_undefined());
    document.free();
}

// ------------------------------------------------------------------------------------------------
// The failure model of the bridge.
// ------------------------------------------------------------------------------------------------

#[wasm_bindgen_test]
fn a_freed_document_and_a_freed_node_fail_cleanly() {
    let mut document = SbmlDocument::read(CHOLESTEROL).unwrap();
    let mut node = first_formula(&document);
    let before = to_infix_object(&node, "cholesterol");
    assert!(bool_field(&before, "losslesslyEditable"));

    // The node keeps the document alive (the layer's handles own their library value): printing
    // it still works after the document handle is freed.
    document.free();
    let after = to_infix_object(&node, "cholesterol");
    assert_eq!(string_field(&after, "text"), string_field(&before, "text"));

    // Parsing into the freed document is the layer's structured failure, not a trap.
    let failure = match MathNode::parse_infix(&document, "k1") {
        Ok(_) => panic!("a freed document must refuse the parse"),
        Err(failure) => failure,
    };
    assert_eq!(failure.freed_class.as_deref(), Some("SbmlDocument"));

    // A freed node fails the same way.
    node.free();
    let failure = node.to_infix().unwrap_err();
    assert_eq!(failure.freed_class.as_deref(), Some("MathNode"));
}

// ------------------------------------------------------------------------------------------------
// The first formula of the cholesterol fixture (the tree tests of `tests/math.rs` use the same
// walk).
// ------------------------------------------------------------------------------------------------

fn first_formula(document: &SbmlDocument) -> MathNode {
    let model = document.model().unwrap().unwrap();
    let reactions = model
        .get_reactions_list()
        .unwrap()
        .expect("the reactions list");
    for index in 0..reactions.length().unwrap() {
        let reaction = reactions.get(index).unwrap();
        if let Some(kinetic_law) = reaction.get_kinetic_law().unwrap() {
            if let Some(math) = kinetic_law.get_math().unwrap() {
                let element = math.element().unwrap();
                return MathNode::from_element(&element)
                    .unwrap()
                    .expect("the kinetic law's math is in the subset");
            }
        }
    }
    panic!("the fixture has a formula");
}

// ------------------------------------------------------------------------------------------------
// A self-authored fixture: a formula wrapped in `<semantics>`, the construct the workbench's
// fallback tests (C3) already carry. Validation is not the point here; reading is.
// ------------------------------------------------------------------------------------------------

const SEMANTICS_FIXTURE: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="semantics_probe">
    <listOfCompartments>
      <compartment id="c" constant="true"/>
    </listOfCompartments>
    <listOfSpecies>
      <species id="x" compartment="c" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/>
    </listOfSpecies>
    <listOfRules>
      <assignmentRule metaid="rule_1" variable="x">
        <math xmlns="http://www.w3.org/1998/Math/MathML">
          <semantics>
            <apply>
              <plus/>
              <ci>x</ci>
              <cn>2</cn>
            </apply>
            <annotation>
              <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
                <rdf:Description rdf:about="#rule_1"/>
              </rdf:RDF>
            </annotation>
          </semantics>
        </math>
      </assignmentRule>
    </listOfRules>
  </model>
</sbml>
"##;

// ------------------------------------------------------------------------------------------------
// The boundary plumbing: reading the plain objects the bridge answers, and the small helpers.
// ------------------------------------------------------------------------------------------------

/// One offending subtree as the boundary exposes it: the raw XML and whether the printer replaced
/// it with the marker.
#[derive(Debug)]
struct Offender {
    xml: String,
    opaque: bool,
}

/// The syntax errors of a refused parse, as the boundary exposes them (the test fails on a parse
/// that was expected to refuse, and on a refusal that carries no spans).
fn refused(document: &SbmlDocument, text: &str, who: &str) -> Vec<SyntaxSpanError> {
    let failure = match MathNode::parse_infix(document, text) {
        Ok(_) => panic!("{who}: `{text}` must not parse"),
        Err(failure) => failure,
    };
    failure
        .syntax_errors
        .unwrap_or_else(|| panic!("{who}: the refusal must carry the syntax errors"))
}

/// The `&SbmlDocument` of a `&mut SbmlDocument` (the parse takes the shared handle).
fn document_ref(document: &SbmlDocument) -> &SbmlDocument {
    document
}

fn to_infix_object(node: &MathNode, who: &str) -> JsValue {
    node.to_infix()
        .unwrap_or_else(|failure| panic!("{who}: toInfix must not throw: {failure}"))
}

/// The offenders of a `toInfix` answer, in order.
fn offenders_of(infix: &JsValue) -> Vec<Offender> {
    let array = js_sys::Reflect::get(infix, &"offenders".into())
        .ok()
        .and_then(|value| value.dyn_into::<js_sys::Array>().ok())
        .expect("the `offenders` field is an array");
    (0..array.length())
        .map(|index| {
            let entry = array.get(index);
            Offender {
                xml: string_field(&entry, "xml"),
                opaque: bool_field(&entry, "opaque"),
            }
        })
        .collect()
}

/// The only `<math>` element of a document whose formula is the subject of a test.
fn only_math_element(document: &SbmlDocument) -> XmlElement {
    let mut elements = math_elements_of(document);
    assert_eq!(elements.len(), 1, "the fixture carries one formula");
    elements.pop().expect("the assertion above pinned it")
}

/// The first element of the subtree with the given local name (depth-first, document order).
fn find_element(element: &XmlElement, local_name: &str) -> XmlElement {
    for child in element.child_elements().expect("the children read") {
        if child.local_name().expect("reads") == local_name {
            return child;
        }
    }
    for child in element.child_elements().expect("the children read") {
        if let Some(found) = try_find_element(&child, local_name) {
            return found;
        }
    }
    panic!("no `<{local_name}>` in the subtree");
}

fn try_find_element(element: &XmlElement, local_name: &str) -> Option<XmlElement> {
    for child in element.child_elements().expect("the children read") {
        if child.local_name().expect("reads") == local_name {
            return Some(child);
        }
        if let Some(found) = try_find_element(&child, local_name) {
            return Some(found);
        }
    }
    None
}

/// One string field of a plain object at the boundary.
fn string_field(object: &JsValue, key: &str) -> String {
    js_sys::Reflect::get(object, &key.into())
        .ok()
        .and_then(|value| value.as_string())
        .unwrap_or_else(|| panic!("the field `{key}` must be a string"))
}

/// One boolean field of a plain object.
fn bool_field(object: &JsValue, key: &str) -> bool {
    js_sys::Reflect::get(object, &key.into())
        .ok()
        .and_then(|value| value.as_bool())
        .unwrap_or_else(|| panic!("the field `{key}` must be a boolean"))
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
