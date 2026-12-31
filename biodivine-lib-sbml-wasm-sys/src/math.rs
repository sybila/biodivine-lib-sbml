//! The [`MathNode`] tree wrapper: the typed formula layer, as a tree.
//!
//! The workbench renders every formula from the typed tree (workbench spec, section 8, F-MATH):
//! the UI fetches the node as JSON-ish plain values and renders presentation MathML from them.
//! This class is the tree half of that contract — the kind of the node, its element name, its
//! children and parent, the payload of the leaf kinds (`ci`, `cn`, `csymbol`), and the
//! serialisation of the subtree.
//!
//! # The infix bridge
//!
//! [`MathNode::to_infix`] and [`MathNode::parse_infix`] (task A3) are the text half of the
//! formula contract (workbench spec, sections 5.3 and 6.1): they call the library's
//! [`math::infix`](biodivine_lib_sbml::math::infix) printer and parser directly — the faithful
//! path for the `sep` position of a two-token number and the `sbml:units` value (API findings
//! B1-2), not a re-derivation of their readings over the lossy public accessors.
//!
//! [`toInfix`](MathNode::to_infix) answers a plain JavaScript object (the layer ships no wasm
//! objects to the UI, workbench spec section 4.4); [`parseInfix`](MathNode::parse_infix) answers
//! the new node, or fails with the layer's structured error carrying the syntax errors as plain
//! `{ start, end, message }` objects. The crate's `BINDINGS.md` states the exact shape, the
//! UTF-16 offset conversion the parse errors go through, and the structural-equality criterion
//! the round-trip tests compare against.

use biodivine_lib_sbml::math::infix::{self, OPAQUE_MARKER};
use biodivine_lib_sbml::math::{MathConstant, MathNode as RustMathNode, MathOperator};
use biodivine_lib_sbml::xml::{XmlProperty, XmlWrapper};
use wasm_bindgen::prelude::*;

use crate::document::SbmlDocument;
use crate::element::XmlElement;
use crate::error::{SyntaxSpanError, ValueFailure};

/// One node of a formula: the typed tree over content MathML that the library models.
#[wasm_bindgen]
pub struct MathNode {
    inner: Option<RustMathNode>,
}

impl MathNode {
    /// Wraps a library node.
    pub(crate) fn from_rust(inner: RustMathNode) -> Self {
        Self { inner: Some(inner) }
    }

    fn this(&self) -> Result<&RustMathNode, ValueFailure> {
        match &self.inner {
            Some(inner) => Ok(inner),
            None => Err(ValueFailure::freed("MathNode")),
        }
    }

    /// The library node, cloned, or the failure of a freed node. The generated formula-editing
    /// members (`Math::push`, `Math::set_expression`) read it to write through the boundary.
    pub(crate) fn rust(&self) -> Result<RustMathNode, ValueFailure> {
        Ok(self.this()?.clone())
    }
}

impl MathNode {
    /// Empties the handle, for a Rust caller: every later method fails with the
    /// `SbmlFreedError` instead of trapping. It is not exported: JavaScript's `free()` is the
    /// one `wasm-bindgen` generates, which releases the object.
    pub fn free(&mut self) {
        self.inner = None;
    }
}

#[wasm_bindgen]
impl MathNode {
    /// Views an element as a formula node, or answers `null` when the element is outside the
    /// subset the library models (a `<math>` in another namespace, an element the subset does not
    /// declare).
    #[wasm_bindgen(js_name = fromElement)]
    pub fn from_element(element: &XmlElement) -> Result<Option<MathNode>, ValueFailure> {
        Ok(RustMathNode::try_from_element(element.rust()?).map(MathNode::from_rust))
    }

    /// The kind of the node, as the element name it describes (`math`, `apply`, `ci`, `cn`,
    /// `csymbol`, `plus`, `pi`, ...).
    #[wasm_bindgen]
    pub fn kind(&self) -> Result<String, ValueFailure> {
        Ok(self.this()?.kind().element_name().to_string())
    }

    /// The local name of the element the node describes.
    #[wasm_bindgen(js_name = elementName)]
    pub fn element_name(&self) -> Result<String, ValueFailure> {
        Ok(self.this()?.element_name().to_string())
    }

    /// `true` when the node is an operator element (`<plus/>`, `<divide/>`, ...).
    #[wasm_bindgen(js_name = isOperator)]
    pub fn is_operator(&self) -> Result<bool, ValueFailure> {
        Ok(matches!(self.this()?, RustMathNode::Operator { .. }))
    }

    /// `true` when the node is a constant element (`<pi/>`, `<true/>`, ...).
    #[wasm_bindgen(js_name = isConstant)]
    pub fn is_constant(&self) -> Result<bool, ValueFailure> {
        Ok(matches!(self.this()?, RustMathNode::Constant { .. }))
    }

    /// The operator of an operator node, as the name the document spells (`plus`, `divide`, ...);
    /// `null` for any other node.
    #[wasm_bindgen(js_name = operatorName)]
    pub fn operator_name(&self) -> Result<Option<String>, ValueFailure> {
        Ok(match self.this()? {
            RustMathNode::Operator { operator, .. } => Some(operator.name().to_string()),
            _ => None,
        })
    }

    /// The constant of a constant node, as the name the document spells (`pi`, `exponentiale`,
    /// `true`, ...); `null` for any other node.
    #[wasm_bindgen(js_name = constantName)]
    pub fn constant_name(&self) -> Result<Option<String>, ValueFailure> {
        Ok(match self.this()? {
            RustMathNode::Constant { constant, .. } => Some(constant.name().to_string()),
            _ => None,
        })
    }

    /// The child nodes, in document order.
    #[wasm_bindgen]
    pub fn children(&self) -> Result<Vec<MathNode>, ValueFailure> {
        Ok(self
            .this()?
            .children()
            .into_iter()
            .map(MathNode::from_rust)
            .collect())
    }

    /// The parent node, or `null` for the `<math>` root.
    #[wasm_bindgen]
    pub fn parent(&self) -> Result<Option<MathNode>, ValueFailure> {
        Ok(self.this()?.parent().map(MathNode::from_rust))
    }

    /// The symbol of a `ci` node (the identifier it names); `null` for any other node.
    #[wasm_bindgen(js_name = ciName)]
    pub fn ci_name(&self) -> Result<Option<String>, ValueFailure> {
        Ok(match self.this()? {
            RustMathNode::Ci(ci) => Some(ci.symbol()),
            _ => None,
        })
    }

    /// The text of a `cn` node (the number as the document spells it, with surrounding
    /// whitespace removed); `null` for any other node. The text of a two-token number is
    /// concatenated, so the position of its `sep` element is not kept here; use
    /// [`cnTokens`](MathNode::cn_tokens) for the two parts.
    #[wasm_bindgen(js_name = cnValue)]
    pub fn cn_value(&self) -> Result<Option<String>, ValueFailure> {
        Ok(match self.this()? {
            RustMathNode::Cn(cn) => Some(cn.payload()),
            _ => None,
        })
    }

    /// The parts of a `cn` node, split at its `sep` elements, each with surrounding whitespace
    /// removed: one part for a plain number, two for a `rational` or `e-notation` number;
    /// `null` for any other node.
    #[wasm_bindgen(js_name = cnTokens)]
    pub fn cn_tokens(&self) -> Result<Option<Vec<String>>, ValueFailure> {
        Ok(match self.this()? {
            RustMathNode::Cn(cn) => Some(cn.tokens()),
            _ => None,
        })
    }

    /// The `type` of a `cn` node (`e-notation`, `double`, `rational`, ...), or `null` when the
    /// attribute is absent or the node is not a `cn`.
    #[wasm_bindgen(js_name = cnType)]
    pub fn cn_type(&self) -> Result<Option<String>, ValueFailure> {
        Ok(match self.this()? {
            RustMathNode::Cn(cn) => cn
                .type_()
                .get_checked()
                .ok()
                .flatten()
                .map(|type_| type_.name().to_string()),
            _ => None,
        })
    }

    /// The symbol of a `csymbol` node; `null` for any other node.
    #[wasm_bindgen(js_name = csymbolName)]
    pub fn csymbol_name(&self) -> Result<Option<String>, ValueFailure> {
        Ok(match self.this()? {
            RustMathNode::Csymbol(csymbol) => Some(csymbol.symbol()),
            _ => None,
        })
    }

    /// The `definitionURL` of a `csymbol` node, or `null` when it is absent or the node is not a
    /// `csymbol`.
    #[wasm_bindgen(js_name = csymbolUrl)]
    pub fn csymbol_url(&self) -> Result<Option<String>, ValueFailure> {
        Ok(match self.this()? {
            RustMathNode::Csymbol(csymbol) => csymbol.definition_url().get_checked().ok().flatten(),
            _ => None,
        })
    }

    /// The `sbml:units` value of a `cn` node, whatever spelling the document uses (the
    /// validation rules read the attribute by local name, and so does this), or `null` for any
    /// other node or an absent attribute.
    ///
    /// The tree wrapper has no property view of its own; the generated [`Cn`](crate::generated::math_elements::Cn)
    /// class carries the read/write `units` member. This accessor is the read the formula editor
    /// needs at the node it already holds (API finding C3-1).
    #[wasm_bindgen(js_name = cnUnits)]
    pub fn cn_units(&self) -> Result<Option<String>, ValueFailure> {
        Ok(match self.this()? {
            RustMathNode::Cn(cn) => cn.xml_element().get_attribute("units"),
            _ => None,
        })
    }

    /// The element of the node, as the generic element handle.
    #[wasm_bindgen]
    pub fn element(&self) -> Result<XmlElement, ValueFailure> {
        Ok(XmlElement::from_rust(self.this()?.xml_element().clone()))
    }

    /// Serialises the subtree rooted at this node.
    #[wasm_bindgen(js_name = toXmlString)]
    pub fn to_xml_string(&self) -> Result<String, ValueFailure> {
        Ok(self.this()?.xml_element().element().to_string())
    }

    /// The formula as text in the libSBML Level 3 subset, with the lossless verdict of the
    /// library's printer (workbench spec, section 6.1).
    ///
    /// The answer is the plain object
    /// `{ text, losslesslyEditable, marker, offenders }`:
    ///
    ///   * `text` — the formula text; an offending subtree appears as `marker` (`«unsupported»`,
    ///     the library's [`OPAQUE_MARKER`], repeated here so a consumer detects it without a
    ///     second source);
    ///   * `losslesslyEditable` — whether parsing `text` back rebuilds a tree equal to this one
    ///     under the structural-equality criterion of `BINDINGS.md`;
    ///   * `offenders` — the subtrees the loss lives in (empty exactly when `losslesslyEditable`
    ///     is true), each `{ xml, opaque }`: `xml` is the raw XML of the subtree, usable by a UI
    ///     without further parsing, and `opaque` says whether the printer replaced it with the
    ///     marker (`false` for a construct that prints verbatim but re-scans differently, such as
    ///     a `ci` carrying attributes).
    #[wasm_bindgen(js_name = toInfix)]
    pub fn to_infix(&self) -> Result<JsValue, ValueFailure> {
        let node = self.rust()?;
        let printed = infix::print(&node);
        let result = js_sys::Object::new();
        set(&result, "text", &JsValue::from_str(printed.text()));
        set(
            &result,
            "losslesslyEditable",
            &JsValue::from_bool(printed.is_losslessly_editable()),
        );
        set(&result, "marker", &JsValue::from_str(OPAQUE_MARKER));
        let offenders = js_sys::Array::new();
        for (xml, opaque) in offending_subtrees(&node) {
            let entry = js_sys::Object::new();
            set(&entry, "xml", &JsValue::from_str(&xml));
            set(&entry, "opaque", &JsValue::from_bool(opaque));
            offenders.push(&entry.into());
        }
        set(&result, "offenders", &offenders.into());
        Ok(result.into())
    }

    /// Parses formula text in the libSBML Level 3 subset into a new node of `document`
    /// (workbench spec, section 6.1).
    ///
    /// The answer is the new [`MathNode`], detached like every node the construction helpers
    /// build (attaching it is the caller's step). On a syntax error the layer's error model
    /// applies: the call fails with the `SbmlValueError` whose `errors` field is the structured
    /// error list — `{ start, end, message }` objects, one per error the parse found — so the
    /// formula editor can underline them. The spans are **UTF-16 code-unit offsets into `text`**,
    /// the offsets a JavaScript editor underlines with, converted from the byte spans the
    /// library's parser reports (start inclusive, end exclusive); see `BINDINGS.md` for the
    /// conversion rule.
    ///
    /// Unknown identifiers are not errors: the parser builds a `ci` for every identifier the
    /// grammar permits, and the validation layer reports the ones the model does not declare.
    /// The only other thrown failure is the layer's own (a freed `document`).
    #[wasm_bindgen(js_name = parseInfix)]
    pub fn parse_infix(document: &SbmlDocument, text: &str) -> Result<MathNode, ValueFailure> {
        // The parse builds the tree in the document it is given (the library's contract): the
        // bridge reaches it through the document handle's root element, the same document the
        // rest of the layer works in.
        let xml_document = document.root()?.rust()?.document();
        match infix::parse(&xml_document, text) {
            Ok(node) => Ok(MathNode::from_rust(node)),
            Err(errors) => Err(infix_failure(text, errors)),
        }
    }
}

/// The structured failure of a refused infix parse: the `SbmlValueError` carrying the
/// parse errors as `{ start, end, message }` objects with UTF-16 spans into `text`
/// (see [`MathNode::parse_infix`]).
///
/// Shared by [`MathNode::parse_infix`] and the generated formula writers
/// (`setMathInfix`, `Math.fromInfix`), so every infix failure crosses the boundary
/// in the same shape.
pub(crate) fn infix_failure(
    text: &str,
    errors: Vec<biodivine_lib_sbml::math::infix::InfixError>,
) -> ValueFailure {
    let spans: Vec<SyntaxSpanError> = errors
        .iter()
        .map(|error| {
            let (start, end) = byte_span_to_js_offsets(text, error.start(), error.end());
            SyntaxSpanError {
                start,
                end,
                message: error.message().to_string(),
            }
        })
        .collect();
    // The parser reports at least one error with every failure; the empty arm keeps a
    // failure without one a structured error rather than an index panic.
    let message = match spans.len() {
        0 => "the formula does not parse".to_string(),
        1 => format!("the formula does not parse: {}", spans[0].message),
        count => format!(
            "the formula does not parse: {} (+{} more)",
            spans[0].message,
            count - 1
        ),
    };
    ValueFailure::new("", Some(text.to_string()), message).with_syntax_errors(spans)
}

/// The minimal subtrees of `node` that make the library's printer drop the lossless verdict,
/// each as (raw XML, whether the printer replaced the subtree with the opaque marker).
///
/// The scan attributes each loss the way the printer itself sees it:
///
///   * a subtree that is losslessly editable on its own carries no loss;
///   * a subtree whose own print is *exactly* the marker lost at its own shape (an `apply` of an
///     unprintable arity, a `semantics` wrapper, a `cn` whose payload is not a literal): the
///     printer emitted no child text there, so the subtree — not any of its children — is the
///     offender, and it is reported with `opaque: true`;
///   * otherwise the loss lives below (a flagged `ci` attribute, a distribution `csymbol` inside
///     an otherwise printable call): the scan recurses into the losing children, skipping the
///     structural children (an `apply`'s operator element and friends), which have no text form
///     of their own;
///   * a losing node with no losing child of its own lost to its context (the printer's depth
///     limit, the `<math>` root's content rules): the node itself is the offender, marked
///     `opaque` when its text carries the marker.
///
/// The formula is small; the per-subtree prints are the price of not duplicating the printer's
/// verdict logic in this crate (which would give the layer a second source of truth).
fn offending_subtrees(node: &RustMathNode) -> Vec<(String, bool)> {
    let mut found = Vec::new();
    collect_offenders(node, &mut found);
    found
}

fn collect_offenders(node: &RustMathNode, found: &mut Vec<(String, bool)>) {
    let printed = infix::print(node);
    if printed.is_losslessly_editable() {
        return;
    }
    if printed.text() == OPAQUE_MARKER {
        // The printer replaced the whole subtree with the marker: the loss is the node's own
        // shape, and none of its children's text reached the output.
        found.push((node.xml_element().element().to_string(), true));
        return;
    }
    let before = found.len();
    for child in node.children() {
        // The structural children (an `apply`'s operator element, a `lambda`'s `bvar`, a
        // `piecewise`'s `piece`, …) have no text form of their own: they print as the marker
        // outside their context and as part of it inside. The loss of a formula whose operator
        // is fine is never the operator's, so the scan skips them.
        if matches!(
            child,
            RustMathNode::Operator { .. }
                | RustMathNode::BVar(_)
                | RustMathNode::Degree(_)
                | RustMathNode::Logbase(_)
                | RustMathNode::Otherwise(_)
                | RustMathNode::Piece(_)
                | RustMathNode::Sep(_)
        ) {
            continue;
        }
        collect_offenders(&child, found);
    }
    if found.len() == before {
        // No losing child: the node lost to its context or to a construct it prints verbatim.
        found.push((
            node.xml_element().element().to_string(),
            printed.text().contains(OPAQUE_MARKER),
        ));
    }
}

/// Converts a UTF-8 byte span of `text` (start inclusive, end exclusive) into the UTF-16
/// code-unit offsets a JavaScript string index addresses.
///
/// The library's parser reports byte spans (its documentation says so); the workbench's formula
/// editor underlines with JavaScript string offsets, and the two diverge on any non-ASCII input.
/// The conversion happens at the boundary, once, so the consumer never sees a byte offset
/// (BINDINGS.md, task A3). Spans that do not sit on character boundaries — which the parser does
/// not produce — are widened to the containing character, so the exposed span always slices out a
/// whole number of characters.
fn byte_span_to_js_offsets(text: &str, start: usize, end: usize) -> (usize, usize) {
    let start = boundary_at_or_before(text, start);
    let end = boundary_at_or_after(text, end);
    (js_offset_of(text, start), js_offset_of(text, end))
}

/// The largest character-boundary offset at or before `byte` (clamped to the text length).
fn boundary_at_or_before(text: &str, byte: usize) -> usize {
    let mut byte = byte.min(text.len());
    while byte > 0 && !text.is_char_boundary(byte) {
        byte -= 1;
    }
    byte
}

/// The smallest character-boundary offset at or after `byte` (clamped to the text length).
fn boundary_at_or_after(text: &str, byte: usize) -> usize {
    let mut byte = byte.min(text.len());
    while byte < text.len() && !text.is_char_boundary(byte) {
        byte += 1;
    }
    byte
}

/// The number of UTF-16 code units before character-boundary offset `byte`.
fn js_offset_of(text: &str, byte: usize) -> usize {
    let mut units = 0;
    for (index, character) in text.char_indices() {
        if index >= byte {
            break;
        }
        units += character.len_utf16();
    }
    units
}

/// Sets one property on a fresh JavaScript object (the calls cannot fail).
fn set(object: &js_sys::Object, key: &str, value: &JsValue) {
    js_sys::Reflect::set(&object.into(), &key.into(), value).ok();
}

/// The constant names of the closed constant set, as the document spells them. Exposed so a
/// consumer can label a constant node without repeating the list; the same list is the
/// `mathConstants` property of [`sbmlManifest()`](crate::generated::manifest::sbml_manifest).
#[wasm_bindgen(js_name = mathConstantNames)]
pub fn math_constant_names() -> Vec<String> {
    MathConstant::ALL
        .iter()
        .map(|constant| constant.name().to_string())
        .collect()
}

/// The operator names of the closed operator set, as the document spells them; the same list
/// is the `mathOperators` property of
/// [`sbmlManifest()`](crate::generated::manifest::sbml_manifest).
#[wasm_bindgen(js_name = mathOperatorNames)]
pub fn math_operator_names() -> Vec<String> {
    MathOperator::ALL
        .iter()
        .map(|operator| operator.name().to_string())
        .collect()
}
