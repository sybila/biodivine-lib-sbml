//! The [`MathNode`] tree wrapper: the typed formula layer, as a tree.
//!
//! The workbench renders every formula from the typed tree (workbench spec, section 8, F-MATH):
//! the UI fetches the node as JSON-ish plain values and renders presentation MathML from them.
//! This class is the tree half of that contract — the kind of the node, its element name, its
//! children and parent, the payload of the leaf kinds (`ci`, `cn`, `csymbol`), and the
//! serialisation of the subtree.
//!
//! The infix bridge (`toInfix` / `MathNode.parseInfix`) is task A3 and needs the library's
//! `math::infix` module (workbench task B1); it is not part of this class yet.

use biodivine_lib_sbml::math::{MathConstant, MathNode as RustMathNode, MathOperator};
use biodivine_lib_sbml::xml::XmlProperty;
use wasm_bindgen::prelude::*;

use crate::element::XmlElement;
use crate::error::ValueFailure;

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

#[wasm_bindgen]
impl MathNode {
    /// Empties the handle; every method of a freed node throws instead of trapping.
    pub fn free(&mut self) {
        self.inner = None;
    }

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

    /// The text of a `cn` node (the number as the document spells it); `null` for any other node.
    #[wasm_bindgen(js_name = cnValue)]
    pub fn cn_value(&self) -> Result<Option<String>, ValueFailure> {
        Ok(match self.this()? {
            RustMathNode::Cn(cn) => Some(cn.payload()),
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
}

/// The constant names of the closed constant set, as the document spells them. Exposed so a
/// consumer can label a constant node without repeating the list.
#[wasm_bindgen(js_name = mathConstantNames)]
pub fn math_constant_names() -> Vec<String> {
    MathConstant::ALL
        .iter()
        .map(|constant| constant.name().to_string())
        .collect()
}

/// The operator names of the closed operator set, as the document spells them.
#[wasm_bindgen(js_name = mathOperatorNames)]
pub fn math_operator_names() -> Vec<String> {
    MathOperator::ALL
        .iter()
        .map(|operator| operator.name().to_string())
        .collect()
}
