//! The MathML half of the Arrays package: what a `selector`, a `vector` and a formula may contain.
//!
//! The package adds two element names to the MathML subset (rule `arrays-10205`, which is a
//! permission and is checked as core rule `10202`) and seven rules about how they are used. Those
//! seven are checked on the **raw element tree** and not on the typed MathML layer, because
//! [`MathNode`](crate::math::MathNode) describes the core subset and has no node for either element.
//! That is why this module reads `XmlElement`s and why every function here names the data it cannot
//! reach.
//!
//! The shape of a `selector` in a document is the one the specification prints: the operator is the
//! first child of an `apply`, and its arguments are the siblings after it.
//!
//! ```text
//! <apply>
//!   <selector/>
//!   <ci> X </ci>       the first argument: a vector, or the identifier of an arrayed object
//!   <ci> d0 </ci>      one argument per axis, each evaluated to a scalar (rules 10208, 10209)
//! </apply>
//! ```
//!
//! A `vector` is a list of elements (`<vector><cn>3</cn><cn>2</cn><cn>1</cn></vector>`), and a vector
//! of vectors is how the specification writes a two-dimensional array. Its *number of dimensions* is
//! therefore its nesting depth, which is what rule `arrays-10207` compares with the argument count.
use std::collections::BTreeSet;

use crate::arrays::validation::ModelIndex;
use crate::constants::namespaces::URL_MATHML;
use crate::xml::XmlElement;
use crate::SbmlIssue;

/// Whether `element` is an element of the MathML namespace.
fn is_mathml(element: &XmlElement) -> bool {
    element.namespace_url() == URL_MATHML
}

/// The MathML children of `element`.
fn mathml_children(element: &XmlElement) -> Vec<XmlElement> {
    element
        .child_elements()
        .into_iter()
        .filter(is_mathml)
        .collect()
}

/// Whether `element` is the MathML `vector` the package adds.
fn is_vector(element: &XmlElement) -> bool {
    is_mathml(element) && element.tag_name() == "vector"
}

/// Whether `element` is the MathML `selector` the package adds.
pub(crate) fn is_selector(element: &XmlElement) -> bool {
    is_mathml(element) && element.tag_name() == "selector"
}

/// Whether `element` is a `apply` whose operator is a `selector`.
fn is_selector_application(element: &XmlElement) -> bool {
    mathml_children(element).first().is_some_and(is_selector)
}

/// The parent element of `element`, when it has one.
///
/// The one helper both halves of the package's checks need: the MathML half reads the arguments of
/// an operator out of its parent, and the document pass reads the object an `index` hangs under.
pub(crate) fn parent_element(element: &XmlElement) -> Option<XmlElement> {
    element
        .element()
        .parent()
        .and_then(|it| it.as_element())
        .map(XmlElement::new)
}

/// The arguments of the MathML operator `operator`: the MathML siblings that follow it.
///
/// Both MathML 2.0 and the specification's example put the operator first in an `apply`, so the
/// arguments are the children after the first one. A `selector` written anywhere else has no argument
/// as far as this function is concerned, and rule `arrays-10206` reports that it has no first
/// argument.
fn operator_arguments(operator: &XmlElement) -> Vec<XmlElement> {
    let Some(parent) = parent_element(operator) else {
        return Vec::new();
    };
    let children = mathml_children(&parent);
    let mut arguments = Vec::new();
    let mut seen_operator = false;
    for child in children {
        if seen_operator {
            arguments.push(child);
        } else if child == *operator {
            seen_operator = true;
        }
    }
    arguments
}

/// The text of a `ci` element, or `None` for any other element.
fn identifier_of(element: &XmlElement) -> Option<String> {
    (is_mathml(element) && element.tag_name() == "ci")
        .then(|| element.text_content().trim().to_string())
}

/// The identifiers of the **value positions** of a formula: every `ci` of `element`, except the ones
/// inside the array operand of a `selector` application.
///
/// The first argument of a `selector` names the array the selector reads from, not a value of the
/// formula, which is why rule `arrays-10208` scopes itself to "the arguments ... other than the first
/// argument". Rule `arrays-20307` says "any identifier that appears in the math element" without that
/// scoping, and the specification's own example has an index whose formula is a selector over an
/// arrayed species, so the two readings agree only if the array operand is left out of the value
/// positions. That is what this function does, and the module page says so.
pub(crate) fn value_identifiers(element: &XmlElement) -> BTreeSet<String> {
    if let Some(identifier) = identifier_of(element) {
        return BTreeSet::from([identifier]);
    }
    let children = mathml_children(element);
    let application = is_mathml(element) && element.tag_name() == "apply";
    let skip_array_operand = application && is_selector_application(element);
    let mut identifiers = BTreeSet::new();
    for (position, child) in children.iter().enumerate() {
        // The first child of an `apply` is the operator, and the second of a selector application is
        // the array it reads from. Any other element's children are all values.
        if application && (position == 0 || (skip_array_operand && position == 1)) {
            continue;
        }
        identifiers.extend(value_identifiers(child));
    }
    identifiers
}

/// Every identifier that appears in the subtree of `element`, once each.
fn identifiers_in(element: &XmlElement) -> BTreeSet<String> {
    let mut identifiers = BTreeSet::new();
    if let Some(identifier) = identifier_of(element) {
        identifiers.insert(identifier);
    }
    for child in element.child_elements() {
        identifiers.extend(identifiers_in(&child));
    }
    identifiers
}

/// The number of dimensions of a `vector`: its nesting depth.
///
/// A flat vector has one dimension; a vector whose children are all vectors has one more than they
/// have. A vector that mixes scalars and vectors has the depth of its first level and no more, which
/// is a shape the specification does not write.
fn vector_dimensions(vector: &XmlElement) -> usize {
    let children = mathml_children(vector);
    if !children.is_empty() && children.iter().all(is_vector) {
        1 + vector_dimensions(&children[0])
    } else {
        1
    }
}

/// The sizes of a `vector`, level by level: the number of children of each nested vector.
fn vector_sizes(vector: &XmlElement) -> Vec<Option<i64>> {
    let children = mathml_children(vector);
    let mut sizes = vec![Some(children.len() as i64)];
    if !children.is_empty() && children.iter().all(is_vector) {
        sizes.extend(vector_sizes(&children[0]));
    }
    sizes
}

/// The number of dimensions of a `selector`'s first argument, when it is one the rule names.
///
/// A `vector` has its nesting depth, and an identifier has as many dimensions as its object has
/// `dimension` children. `None` means the argument is neither, which is what rule `arrays-10206`
/// reports; it also means that an argument computed by an expression has no known count, and rule
/// `arrays-10207` says nothing about it.
fn dimensions_of_argument(argument: &XmlElement, model: &ModelIndex) -> Option<usize> {
    if is_vector(argument) {
        return Some(vector_dimensions(argument));
    }
    let identifier = identifier_of(argument)?;
    model.dimensions_of(&identifier)
}

/// The shape of an operand of an operation: a vector literal or an arrayed object.
///
/// `None` is an operand that is a scalar as far as this layer can tell, which includes every
/// expression: the size of an expression's result needs the type system.
fn shape_of_operand(operand: &XmlElement, model: &ModelIndex) -> Option<Vec<Option<i64>>> {
    if is_vector(operand) {
        return Some(vector_sizes(operand));
    }
    let identifier = identifier_of(operand)?;
    model.sizes_of(&identifier)
}

/// ### Rules arrays-10206, arrays-10207, arrays-10208 and arrays-10209
/// The arguments of one `selector`.
///
///  * `arrays-10206`: "The first argument of a MathML `selector` must be a MathML `vector` object or a
///    valid identifier to an `SBase` object extended with a list of `Dimension` objects.";
///  * `arrays-10207`: "The first argument of a MathML `selector` must have a number of dimensions
///    equal to the number of arguments to the `selector` minus 1.";
///  * `arrays-10208`: "The arguments of a MathML `selector` other than the first argument must be
///    statically computable. In other words, any identifier that appears in an argument, other than a
///    `Dimension` `id` for the corresponding object, must be a constant.";
///  * `arrays-10209`: "The arguments of a MathML `selector` other than the first argument must be
///    evaluated to a scalar value."
///
/// The check accepts **any** `dimension` `id` of the document for `arrays-10208`, where the rule says
/// "for the corresponding object": the correspondence it means is not stated, and a narrower reading
/// would report a document whose selector indexes one object through another object's axis. The
/// module page names that looseness.
pub(crate) fn check_selector(
    selector: &XmlElement,
    model: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
) {
    let arguments = operator_arguments(selector);
    let Some(first) = arguments.first() else {
        issues.push(SbmlIssue::new(
            "arrays-10206",
            selector,
            "The selector has no argument: its first argument must be a vector or the identifier of \
             an arrayed object.",
        ));
        return;
    };

    let dimensions = dimensions_of_argument(first, model);
    if dimensions.is_none() {
        issues.push(SbmlIssue::new(
            "arrays-10206",
            selector,
            "The first argument of the selector is neither a vector nor the identifier of an object \
             of the model that carries a list of dimensions.",
        ));
    }
    if let Some(dimensions) = dimensions {
        let expected = arguments.len() - 1;
        if dimensions != expected {
            issues.push(SbmlIssue::new(
                "arrays-10207",
                selector,
                format!(
                    "The first argument of the selector has {dimensions} dimension(s) and the \
                     selector has {expected} position argument(s); the two counts must be equal."
                ),
            ));
        }
    }

    for argument in &arguments[1..] {
        if is_vector(argument)
            || identifier_of(argument).is_some_and(|it| model.dimensions_of(&it).is_some())
        {
            issues.push(SbmlIssue::new(
                "arrays-10209",
                argument,
                "The argument is a vector or an arrayed object; every argument of a selector after the \
                 first must evaluate to a scalar value.",
            ));
        }
        for identifier in identifiers_in(argument) {
            if model.is_dimension_id(&identifier) || model.is_constant(&identifier) {
                continue;
            }
            issues.push(SbmlIssue::new(
                "arrays-10208",
                argument,
                format!(
                    "The identifier '{identifier}' of a selector argument is neither a dimension id \
                     nor the identifier of a constant: the argument must be statically computable."
                ),
            ));
        }
    }
}

/// ### Rules arrays-10211 and arrays-10212
/// The operands of every operation in one `math` element that is not a `selector`'s own.
///
///  * `arrays-10211`: "All mathematical operations must be performed on scalar values rather than
///    vectors." An operand that is a `vector`, or an identifier of an arrayed object, is not a scalar.
///  * `arrays-10212`: "For MathML operations with two or more operands involving MathML `vectors` or
///    `SBase` objects with a list of `Dimension` objects, the number of dimensions and their size must
///    agree for all operands unless the operand is a scalar type".
///
/// The second rule can only report documents the first one reports as well, because an operation with
/// two vector operands breaks `arrays-10211` whichever sizes the operands have. Both ids are emitted,
/// because they state different requirements: the module page says so.
///
/// What the check cannot see: the shape of an operand that is an expression, and a size whose
/// `arrays:size` parameter has no literal `value`. A pair of operands with an unknown size is compared
/// on its known sizes only.
pub(crate) fn check_operations(math: &XmlElement, model: &ModelIndex, issues: &mut Vec<SbmlIssue>) {
    let applications =
        math.recursive_child_elements_filtered(|it| is_mathml(it) && it.tag_name() == "apply");
    for application in applications {
        if is_selector_application(&application) {
            // A selector is the one operation whose first argument is a vector; its arguments are
            // rules 10206 to 10209's business.
            continue;
        }
        let children = mathml_children(&application);
        let operands = children.iter().skip(1).collect::<Vec<_>>();
        for operand in &operands {
            let arrayed =
                identifier_of(operand).is_some_and(|it| model.dimensions_of(&it).is_some());
            if is_vector(operand) || arrayed {
                issues.push(SbmlIssue::new(
                    "arrays-10211",
                    *operand,
                    "An operand of a mathematical operation is a vector or an arrayed object; \
                     operations must be performed on scalar values.",
                ));
            }
        }
        let shapes = operands
            .iter()
            .filter_map(|it| shape_of_operand(it, model))
            .collect::<Vec<_>>();
        let Some((first, rest)) = shapes.split_first() else {
            continue;
        };
        for shape in rest {
            if shape.len() != first.len() {
                issues.push(SbmlIssue::new(
                    "arrays-10212",
                    &application,
                    format!(
                        "Two operands of the operation have {} and {} dimensions.",
                        first.len(),
                        shape.len()
                    ),
                ));
                continue;
            }
            let mismatch = first
                .iter()
                .zip(shape.iter())
                .any(|(left, right)| matches!((left, right), (Some(a), Some(b)) if a != b));
            if mismatch {
                issues.push(SbmlIssue::new(
                    "arrays-10212",
                    &application,
                    format!(
                        "Two operands of the operation have the dimensions {:?} and {:?}; the \
                         dimensions of every arrayed operand must agree in size.",
                        first, shape
                    ),
                ));
            }
        }
    }
}

/// ### Rule arrays-10213
/// "No `SBase` is allowed to have value of type `vector`."
///
/// The value of an object is the expression of its `math` child, so the check reports the two shapes a
/// document writes for a vector value: the expression *is* a `vector`, or it is a bare identifier of an
/// arrayed object. A formula that computes a vector has a scalar shape as far as this layer can tell,
/// and the rule would need the type system to report it; the module page says so.
pub(crate) fn check_math_value(math: &XmlElement, model: &ModelIndex, issues: &mut Vec<SbmlIssue>) {
    let Some(value) = mathml_children(math).into_iter().next() else {
        return;
    };
    if is_vector(&value) {
        issues.push(SbmlIssue::new(
            "arrays-10213",
            math,
            "The value of this object is a vector literal; no object may have a value of type \
             vector.",
        ));
    } else if identifier_of(&value).is_some_and(|it| model.dimensions_of(&it).is_some()) {
        issues.push(SbmlIssue::new(
            "arrays-10213",
            math,
            "The value of this object is an arrayed object; no object may have a value of type \
             vector.",
        ));
    }
}
