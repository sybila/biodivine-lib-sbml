//! The rules of the Arrays package that a table cannot state.
//!
//! Most rules of the package are data: the element tables of `constants::element` state which
//! attributes and children a class permits, `constants::package_rules` states the package-attribute
//! sets, and `constants::package_value_rules` states the data types and value spaces. This module is
//! the rest, and it is a **document pass**: the package's elements are reachable from
//! [`SBase::dimensions`](crate::core::SBase::dimensions) and
//! [`SBase::indices`](crate::core::SBase::indices), which nothing in the typed walk visits (there is
//! no `CanTypeCheck` implementation under `src/arrays`), so the pass walks the document once and reads
//! the tables for each element it meets.
//!
//! Four kinds of check live here, and each exists for a reason the tables cannot supply:
//!
//!  * **the content model and attribute set of a package element.** The type check applies the
//!    element tables and never reaches an element of this package, so this pass runs it over each
//!    package element itself (`type_check_problems`).
//!  * **a condition on the set of values of one container** (`arrays-20103`, `arrays-20104`,
//!    `arrays-20111`, `arrays-20112`): the numbered axes of a list must be `0` to `n-1`, with no
//!    repeats. No table expresses a condition on a set.
//!  * **a condition on where a container may hang** (`arrays-20106`, `arrays-20107`, `arrays-20108`,
//!    `arrays-20114`): the two containers are permitted on every object, so the table cannot state the
//!    exceptions.
//!  * **a reference into the model** (`arrays-20115`, `arrays-20204`, `arrays-20205`, `arrays-20303`,
//!    `arrays-20305`, `arrays-20307`), which needs the identifiers, the dimensions and the parameters of
//!    the model, so the pass reads them once ([`ModelIndex`]).
//!
//! The pass reports one issue per element and rule, and it never reports a rule the crate does not
//! check ([`crate::arrays`] has the three buckets of the package's 44 rules).
use std::collections::{BTreeMap, BTreeSet};

use crate::arrays::mathml;
use crate::cancellation::CancellationCheck;
use crate::constants::namespaces::{
    is_core_namespace, is_package_namespace_of, NS_ARRAYS, URL_MATHML,
};
use crate::core::validation::type_check::type_check_problems;
use crate::xml::XmlElement;
use crate::{SbmlIssue, SbmlResult};

/// Report every rule of the package that this pass checks.
pub(crate) fn validate_arrays(
    root: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    if !declares_arrays(root) {
        return Ok(());
    }
    check_arrays_declaration(root, issues);

    let model = ModelIndex::of(root);
    walk_arrays(root, &model, issues, check)?;
    Ok(())
}

/// Whether the document declares a published namespace of the package on its `<sbml>` element.
///
/// The question is asked of the root's namespace declarations rather than of
/// [`Sbml::declared_package_prefix`](crate::Sbml::declared_package_prefix): that method also needs the
/// `arrays:required` attribute, so a document that declares the package and omits the attribute would
/// answer "not declared" and rule `arrays-10201`, which is about the omission, would never fire.
fn declares_arrays(root: &XmlElement) -> bool {
    root.element()
        .namespace_declarations()
        .into_values()
        .flatten()
        .any(|binding| is_package_namespace_of(binding.uri(), NS_ARRAYS.0))
}

/// Whether `element` is an element of the package.
fn is_arrays_element(element: &XmlElement) -> bool {
    element
        .element()
        .namespace()
        .is_some_and(|it| is_package_namespace_of(it.uri(), NS_ARRAYS.0))
}

/// The value of the package-namespaced attribute `name` of `element`, if it has one.
fn arrays_attribute(element: &XmlElement, name: &str) -> Option<String> {
    element
        .attributes()
        .into_iter()
        .find_map(|(attribute, value)| {
            (attribute.local_name_str() == name
                && attribute
                    .namespace()
                    .is_some_and(|it| is_package_namespace_of(it.uri(), NS_ARRAYS.0)))
            .then(|| value.as_str().to_string())
        })
}

/// The package-namespaced child `name` of `element`, if it has one.
fn arrays_child(element: &XmlElement, name: &str) -> Option<XmlElement> {
    element
        .child_elements()
        .into_iter()
        .find(|it| it.tag_name() == name && is_arrays_element(it))
}

/// The `SIdRef` attributes of the core classes, as rule `arrays-20114` lists them.
///
/// The rule names the classes rather than a table: "For SBML Level 3 Core, this includes `Model` to
/// reference a `conversionFactor` element, `Species` to reference a `compartment` or a
/// `conversionFactor` element, `Reactions` to reference a `compartment`, `Initial assignments` to
/// reference a `symbol`, `Rules` to reference a `variable`, `Species references` to reference a
/// `species`, and `Events assignments` to reference a `variable`." The pass uses the same list for
/// rules `arrays-20114`, `arrays-20115` and `arrays-20303`, so the three cannot disagree about which
/// attributes the package is talking about.
///
/// A package class with an `SIdRef` attribute of its own is outside the list, which the module page
/// states: the rule permits such a class to carry indices, and no rule of the package says which of its
/// attributes may be indexed.
const SIDREF_ATTRIBUTES: &[(&str, &[&str])] = &[
    ("model", &["conversionFactor"]),
    ("species", &["compartment", "conversionFactor"]),
    ("reaction", &["compartment"]),
    ("initialAssignment", &["symbol"]),
    ("assignmentRule", &["variable"]),
    ("rateRule", &["variable"]),
    ("speciesReference", &["species"]),
    ("eventAssignment", &["variable"]),
];

/// The `SIdRef` attributes of the class `tag`, or `None` when the class has none.
fn sidref_attributes(tag: &str) -> Option<&'static [&'static str]> {
    SIDREF_ATTRIBUTES
        .iter()
        .find(|(name, _)| *name == tag)
        .map(|(_, attributes)| *attributes)
}

/// The core classes the package's rule `arrays-20107` forbids a list of dimensions on.
const CLASSES_WITHOUT_DIMENSIONS: &[&str] = &[
    "model",
    "functionDefinition",
    "unit",
    "unitDefinition",
    "kineticLaw",
    "localParameter",
    "trigger",
    "priority",
    "delay",
];

/// ### Rule arrays-10201
/// "In all SBML documents using the Arrays package, the `SBML` object must include a value for the
/// attribute `arrays:required` attribute."
///
/// The presence half only. The two rules about the value are rows of the value-rule table, applied by
/// the same document pass ([`crate::validation::validate_package_rules`]), and they report a value
/// that is not a boolean (`arrays-10202`) and a boolean that is not `true` (`arrays-10203`).
fn check_arrays_declaration(root: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if arrays_attribute(root, "required").is_some() {
        return;
    }
    issues.push(SbmlIssue::new(
        "arrays-10201",
        root,
        "The document declares the Arrays namespace and does not write the required attribute \
         'arrays:required' on its <sbml> element.",
    ));
}

/// What the package's rules ask about the enclosing model, read once.
///
/// Rule `arrays-20115` asks whether the object a reference names is an array, rule `arrays-20204`
/// whether a dimension's `arrays:size` names a parameter, rule `arrays-20205` whether that parameter is
/// a non-negative scalar constant integer, rules `arrays-20303` and `arrays-20305` whether an index
/// names an existing `SIdRef` attribute of its object and whether the object it reaches has the axis
/// the index does, and rules `arrays-10206` to `arrays-10213` ask how many dimensions a named object
/// has and how large they are. All of it is answered from the `<model>` subtree.
pub(crate) struct ModelIndex {
    /// One entry per object of the model that has an identifier.
    objects: BTreeMap<String, ObjectShape>,
    /// The `arrays:id` of every `dimension` of the document, so that a formula's identifier can be
    /// recognised as an axis name.
    dimension_ids: BTreeSet<String>,
    /// The identifiers of the parameters declared `constant="true"`.
    constants: BTreeSet<String>,
}

/// What the index remembers about one object of the model.
struct ObjectShape {
    /// The tag name of the element, so that a rule can ask whether an identifier names a parameter.
    element: String,
    /// The number of each axis and the value of the parameter its `arrays:size` names, when the
    /// parameter has a literal value.
    dimensions: BTreeMap<u32, Option<i64>>,
    /// The `arrays:id` of this object's own dimensions.
    dimension_ids: BTreeSet<String>,
    /// The value of the `SIdRef` attributes rule `arrays-20114` lists, by attribute name.
    references: BTreeMap<&'static str, String>,
    /// The `constant` attribute of a parameter, when the object is one.
    constant: Option<bool>,
    /// The `value` attribute of a parameter, verbatim.
    value: Option<String>,
}

impl ModelIndex {
    /// Read the identifiers, the dimensions and the parameters of the document's model.
    fn of(root: &XmlElement) -> ModelIndex {
        let mut result = ModelIndex {
            objects: BTreeMap::new(),
            dimension_ids: BTreeSet::new(),
            constants: BTreeSet::new(),
        };
        // The model is matched by namespace as well as by tag name. A stray child that spells its
        // tag `model` in a namespace no specification defines is the type check's report (core
        // rule 10102), and matching it here would index a document that has no objects, which
        // turns every `arrays:size` of the real model into a false `arrays-20204`. The groups
        // pass reads its model the same way, for the same reason.
        let Some(model) = root.child_elements().into_iter().find(|it| {
            it.tag_name() == "model"
                && it
                    .element()
                    .namespace()
                    .is_some_and(|namespace| is_core_namespace(namespace.uri()))
        }) else {
            return result;
        };

        // The parameters first: a dimension's size is the value of the parameter it names, so the
        // sizes cannot be resolved in the same pass that reads them.
        let mut parameters: BTreeMap<String, (Option<bool>, Option<String>)> = BTreeMap::new();
        for element in model.recursive_child_elements() {
            if element.tag_name() != "parameter" || !is_core_namespace(&element.namespace_url()) {
                continue;
            }
            let Some(id) = element.get_attribute("id") else {
                continue;
            };
            let constant = element
                .get_attribute("constant")
                .map(|it| matches!(it.as_str(), "true" | "1"));
            parameters.insert(id, (constant, element.get_attribute("value")));
        }

        for element in model.recursive_child_elements() {
            // The *local* name only, and any namespace: the `SId` namespace of a model holds the
            // values of the `id` attributes of every package the document uses (the convention the
            // Dynamic Structures and Groups packages state for their own `id` attributes).
            let Some(id) = element.get_attribute("id") else {
                continue;
            };
            let element_name = element.tag_name();
            let mut shape = ObjectShape {
                element: element_name.clone(),
                dimensions: BTreeMap::new(),
                dimension_ids: BTreeSet::new(),
                references: BTreeMap::new(),
                constant: None,
                value: None,
            };
            if let Some(list) = arrays_child(&element, "listOfDimensions") {
                for dimension in list.child_elements() {
                    if dimension.tag_name() != "dimension" || !is_arrays_element(&dimension) {
                        continue;
                    }
                    if let Some(name) = arrays_attribute(&dimension, "id") {
                        shape.dimension_ids.insert(name.clone());
                        result.dimension_ids.insert(name);
                    }
                    let Some(number) = arrays_attribute(&dimension, "arrayDimension")
                        .and_then(|it| it.parse::<u32>().ok())
                    else {
                        continue;
                    };
                    let size = arrays_attribute(&dimension, "size")
                        .and_then(|name| parameters.get(&name).cloned())
                        .and_then(|(_, value)| value)
                        .and_then(|value| value.parse::<i64>().ok());
                    shape.dimensions.insert(number, size);
                }
            }
            if let Some(attributes) = sidref_attributes(&element_name) {
                if is_core_namespace(&element.namespace_url()) {
                    for attribute in attributes {
                        if let Some(value) = element.get_attribute(attribute) {
                            shape.references.insert(attribute, value);
                        }
                    }
                }
            }
            if let Some((constant, value)) = parameters.get(&id) {
                shape.constant = *constant;
                shape.value = value.clone();
                if *constant == Some(true) {
                    result.constants.insert(id.clone());
                }
            }
            result.objects.insert(id, shape);
        }
        result
    }

    /// What the index knows about the object `id`, if it is one of the model's objects.
    fn object(&self, id: &str) -> Option<&ObjectShape> {
        self.objects.get(id)
    }

    /// The number of dimensions of the object `id`, when it is an array.
    pub(crate) fn dimensions_of(&self, id: &str) -> Option<usize> {
        let shape = self.objects.get(id)?;
        (!shape.dimensions.is_empty()).then_some(shape.dimensions.len())
    }

    /// The size of each dimension of the object `id`, by axis number, when it is an array.
    pub(crate) fn sizes_of(&self, id: &str) -> Option<Vec<Option<i64>>> {
        let shape = self.objects.get(id)?;
        (!shape.dimensions.is_empty()).then(|| shape.dimensions.values().copied().collect())
    }

    /// Whether `id` is the `arrays:id` of a dimension of the document.
    pub(crate) fn is_dimension_id(&self, id: &str) -> bool {
        self.dimension_ids.contains(id)
    }

    /// Whether `id` is the identifier of a parameter declared `constant="true"`.
    pub(crate) fn is_constant(&self, id: &str) -> bool {
        self.constants.contains(id)
    }
}

/// The element-table checks of one package element, the placement checks of the two containers, and
/// the MathML checks of every formula.
fn walk_arrays(
    element: &XmlElement,
    model: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    if is_arrays_element(element) {
        // The attribute and content-model half of the element's rules. The type check is the pass
        // that applies those tables, and it never reaches an element of this package (there is no
        // `CanTypeCheck` implementation under `src/arrays`), so calling it here is what makes the
        // rows that describe an `arrays:` element live data. It reports the attributes the element
        // permits and the child it requires (`arrays-20306`'s `math`), and the package's attribute
        // *values* are reported by the value-rule table, which the same document pass applies.
        issues.extend(type_check_problems(element));

        match element.tag_name().as_str() {
            "listOfDimensions" => check_dimension_list(element, issues),
            "listOfIndices" => check_index_list(element, issues),
            "dimension" => check_arrays_dimension(element, model, issues),
            "index" => check_arrays_index(element, model, issues),
            _ => {}
        }
    } else {
        check_index_owner(element, issues);
        check_arrayed_references(element, model, issues);
    }
    // The placement rules speak about every element, of the package and of the core: the two
    // containers are in `extended_sbase_children!`, so the element table permits them everywhere and
    // the exceptions are this function's.
    check_dimension_placement(element, issues);

    // The MathML half: a `selector`'s arguments, the operations of a formula, and the value an
    // object's formula gives that object.
    if mathml::is_selector(element) {
        mathml::check_selector(element, model, issues);
    } else if element.namespace_url() == URL_MATHML && element.tag_name() == "math" {
        mathml::check_operations(element, model, issues);
        if !is_index_math(element) {
            mathml::check_math_value(element, model, issues);
        }
    }

    for child in element.child_elements() {
        walk_arrays(&child, model, issues, check)?;
    }
    Ok(())
}

/// Whether `math` is the formula of an `index` element, which is a value of its own and not an object's
/// value (rule `arrays-10213` is about the value of an object).
fn is_index_math(math: &XmlElement) -> bool {
    mathml::parent_element(math)
        .is_some_and(|parent| parent.tag_name() == "index" && is_arrays_element(&parent))
}

/// ### Rules arrays-20106, arrays-20107 and arrays-20108
/// Where a `listOfDimensions` may not hang.
///
///  * `arrays-20106`: "`ListOf` objects are not permitted to have a `ListOfDimensions`.";
///  * `arrays-20107`: "In SBML Level 3 Core, `Models`, `FunctionDefinitions`, `Units`, `UnitDefinitions`,
///    `KineticLaws`, `LocalParameters`, `Triggers`, `Priorities`, and `Delays` are not permitted to have
///    a `ListOfDimensions`.";
///  * `arrays-20108`: "The `Dimension` and `Index` objects are not permitted to have a
///    `ListOfDimensions`."
///
/// The two containers are in `extended_sbase_children!`, which is what makes them permitted on every
/// object; these three rules are the exceptions the table cannot state, and this function is where they
/// are enforced.
///
/// The two containers of the package are skipped: a `listOfDimensions` written inside a
/// `listOfDimensions` is reported by rule `arrays-20102` ("a `ListOfDimensions` container object may
/// only contain `Dimension` objects"), and a `listOfIndices` inside one by rule `arrays-20110`, so
/// reporting `arrays-20106` as well would say one thing twice.
fn check_dimension_placement(element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if arrays_child(element, "listOfDimensions").is_none() {
        return;
    }
    let tag = element.tag_name();
    let tag = tag.as_str();
    if tag == "listOfDimensions" || tag == "listOfIndices" {
        return;
    }
    if tag.starts_with("listOf") {
        issues.push(SbmlIssue::new(
            "arrays-20106",
            element,
            format!(
                "The <{tag}> object carries a <arrays:listOfDimensions>; a ListOf object may not."
            ),
        ));
        return;
    }
    if CLASSES_WITHOUT_DIMENSIONS.contains(&tag) {
        issues.push(SbmlIssue::new(
            "arrays-20107",
            element,
            format!(
                "The <{tag}> object carries a <arrays:listOfDimensions>; SBML Level 3 Core does not \
                 permit this class to have one."
            ),
        ));
        return;
    }
    if tag == "dimension" || tag == "index" {
        issues.push(SbmlIssue::new(
            "arrays-20108",
            element,
            format!("The <arrays:{tag}> object carries a <arrays:listOfDimensions>; it may not have one."),
        ));
    }
}

/// ### Rule arrays-20114
/// "Only SBML objects that include defined attributes of type `SIdRef` are permitted to have a
/// `ListOfIndices`. ... In addition to these, any SBML object in a package with a defined attribute of
/// type `SIdRef` may also have a `ListOfIndices`."
///
/// The check reports a core class that is not in [`SIDREF_ATTRIBUTES`] and carries the container. A
/// class of another package is not reported: the rule grants it the container *if* it has such an
/// attribute, and this crate's tables do not name the `SIdRef` attributes of the packages it does not
/// type.
fn check_index_owner(element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if arrays_child(element, "listOfIndices").is_none()
        || !is_core_namespace(&element.namespace_url())
    {
        return;
    }
    if sidref_attributes(&element.tag_name()).is_some() {
        return;
    }
    let tag = element.tag_name();
    issues.push(SbmlIssue::new(
        "arrays-20114",
        element,
        format!(
            "The <{tag}> object carries a <arrays:listOfIndices>; only an object with a defined \
             attribute of type SIdRef may have one."
        ),
    ));
}

/// ### Rule arrays-20115
/// "`SBase` objects containg `SIdRef` must have a `ListOfIndices` if the referenced `SBase` is an
/// array."
///
/// The check follows each `SIdRef` attribute [`SIDREF_ATTRIBUTES`] names. When the value names an object
/// of the model that carries a `listOfDimensions`, the referring object must carry an index for that
/// attribute, or the rule is reported.
fn check_arrayed_references(element: &XmlElement, model: &ModelIndex, issues: &mut Vec<SbmlIssue>) {
    if !is_core_namespace(&element.namespace_url()) {
        return;
    }
    let Some(attributes) = sidref_attributes(&element.tag_name()) else {
        return;
    };
    for attribute in attributes {
        let Some(value) = element.get_attribute(attribute) else {
            continue;
        };
        let Some(target) = model.object(&value) else {
            continue;
        };
        if target.dimensions.is_empty() || has_index_for(element, attribute) {
            continue;
        }
        issues.push(SbmlIssue::new(
            "arrays-20115",
            element,
            format!(
                "The object's '{attribute}' names '{value}', which is an array, and the object carries \
                 no index for it."
            ),
        ));
    }
}

/// Whether `element` carries an index for the attribute `attribute`.
fn has_index_for(element: &XmlElement, attribute: &str) -> bool {
    let Some(list) = arrays_child(element, "listOfIndices") else {
        return false;
    };
    list.child_elements().into_iter().any(|index| {
        index.tag_name() == "index"
            && is_arrays_element(&index)
            && arrays_attribute(&index, "referencedAttribute").as_deref() == Some(attribute)
    })
}

/// The `(arrays:arrayDimension, arrays:referencedAttribute)` pairs of the indices of one list.
fn index_pairs(list: &XmlElement) -> Vec<(String, u32)> {
    list.child_elements()
        .into_iter()
        .filter(|it| it.tag_name() == "index" && is_arrays_element(it))
        .filter_map(|index| {
            let attribute = arrays_attribute(&index, "referencedAttribute")?;
            let number = arrays_attribute(&index, "arrayDimension")?
                .parse::<u32>()
                .ok()?;
            Some((attribute, number))
        })
        .collect()
}

/// ### Rules arrays-20103 and arrays-20104
/// The axis numbers of one `listOfDimensions`.
///
///  * `arrays-20103`: "The `ListOfDimensions` associated with an `SBase` object must have a `Dimension`
///    object with `arrays:arrayDimension` attribute set to 0,1,...,n-1 before adding a `Dimension`
///    object with ... set to n." The set of numbers is therefore `0` to `n-1`, with no gap.
///  * `arrays-20104`: the same list "must not have multiple `Dimension` objects with the same
///    `arrays:arrayDimension` attribute".
fn check_dimension_list(list: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let mut numbers = Vec::new();
    for dimension in list.child_elements() {
        if dimension.tag_name() != "dimension" || !is_arrays_element(&dimension) {
            continue;
        }
        if let Some(number) =
            arrays_attribute(&dimension, "arrayDimension").and_then(|it| it.parse::<u32>().ok())
        {
            numbers.push(number);
        }
    }
    let mut seen = BTreeSet::new();
    let mut duplicated = BTreeSet::new();
    for number in &numbers {
        if !seen.insert(*number) {
            duplicated.insert(*number);
        }
    }
    if !duplicated.is_empty() {
        issues.push(SbmlIssue::new(
            "arrays-20104",
            list,
            format!("The list numbers an axis twice: {duplicated:?}."),
        ));
    }
    let expected = (0..numbers.len() as u32).collect::<BTreeSet<_>>();
    if seen != expected {
        issues.push(SbmlIssue::new(
            "arrays-20103",
            list,
            format!(
                "The list numbers its axes {seen:?}; the axes of an object must be numbered 0 to {}.",
                numbers.len().saturating_sub(1)
            ),
        ));
    }
}

/// ### Rules arrays-20111 and arrays-20112
/// The axis numbers of one `listOfIndices`, per referenced attribute.
///
///  * `arrays-20111`: "The `ListOfIndices` associated with an `SBase` object must have an `Index` object
///    with `arrays:arrayDimension` attribute set to 0,1,...,n-1 before adding an `Index` object ...
///    set to n for every `arrays:referencedAttribute` that are being indexed."
///  * `arrays-20112`: the same list "must not have multiple `Index` objects with the same pair of values
///    `arrays:arrayDimension` and `arrays:referencedAttribute` attributes".
fn check_index_list(list: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let pairs = index_pairs(list);
    let mut seen = BTreeSet::new();
    let mut duplicated = BTreeSet::new();
    for pair in &pairs {
        if !seen.insert(pair.clone()) {
            duplicated.insert(pair.clone());
        }
    }
    if !duplicated.is_empty() {
        let mut names = duplicated.into_iter().collect::<Vec<_>>();
        names.sort();
        issues.push(SbmlIssue::new(
            "arrays-20112",
            list,
            format!(
                "The list indexes the same attribute along the same axis twice: {names:?}, in \
                 (arrays:referencedAttribute, arrays:arrayDimension) pairs."
            ),
        ));
    }
    let mut by_attribute: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
    for (attribute, number) in &pairs {
        by_attribute.entry(attribute).or_default().push(*number);
    }
    for (attribute, numbers) in by_attribute {
        // The list holds `numbers.len()` indices for this attribute, so their numbers must be `0` to
        // `numbers.len() - 1`: a repeated number therefore leaves a gap, which is the same arithmetic
        // rule `arrays-20103` states for a list of dimensions.
        let actual = numbers.iter().copied().collect::<BTreeSet<_>>();
        let expected = (0..numbers.len() as u32).collect::<BTreeSet<_>>();
        if actual != expected {
            issues.push(SbmlIssue::new(
                "arrays-20111",
                list,
                format!(
                    "The indices for '{attribute}' number their axes {actual:?}; the axes must be \
                     numbered 0 to {}.",
                    numbers.len().saturating_sub(1)
                ),
            ));
        }
    }
}

/// ### Rules arrays-20204 and arrays-20205
/// The `arrays:size` of one `dimension`.
///
/// Rule `arrays-20204` states the syntax ("must be a valid `SIdRef` to an object of type `Parameter`"),
/// which is a row of the value-rule table, and the resolution, which is this function: the identifier
/// must name a parameter of the model. Rule `arrays-20205` is the three conditions on that parameter:
/// "must be a non-negative scalar constant integer", and the message says which one failed.
fn check_arrays_dimension(dimension: &XmlElement, model: &ModelIndex, issues: &mut Vec<SbmlIssue>) {
    let Some(size) = arrays_attribute(dimension, "size") else {
        return;
    };
    let Some(shape) = model.object(&size) else {
        issues.push(SbmlIssue::new(
            "arrays-20204",
            dimension,
            format!(
                "The value '{size}' of the attribute 'arrays:size' is not the identifier of an \
                 object of the enclosing model."
            ),
        ));
        return;
    };
    if shape.element != "parameter" {
        issues.push(SbmlIssue::new(
            "arrays-20204",
            dimension,
            format!(
                "The value '{size}' of the attribute 'arrays:size' names a <{}>; it must name a \
                 parameter.",
                shape.element
            ),
        ));
        return;
    }
    if shape.constant != Some(true) {
        issues.push(SbmlIssue::new(
            "arrays-20205",
            dimension,
            format!(
                "The parameter '{size}' named by 'arrays:size' is not declared constant; the length \
                 of an axis must be a constant."
            ),
        ));
        return;
    }
    if !shape.dimensions.is_empty() {
        issues.push(SbmlIssue::new(
            "arrays-20205",
            dimension,
            format!(
                "The parameter '{size}' named by 'arrays:size' is itself an array; the length of an \
                 axis must be a scalar."
            ),
        ));
        return;
    }
    // A parameter without a `value` attribute has the SBML default value `0`, which is a
    // non-negative integer; a literal that does not parse or that is negative is not.
    if let Some(value) = &shape.value {
        if value.parse::<i64>().map(|it| it < 0).unwrap_or(true) {
            issues.push(SbmlIssue::new(
                "arrays-20205",
                dimension,
                format!(
                    "The parameter '{size}' named by 'arrays:size' has the value '{value}'; the \
                     length of an axis must be a non-negative integer."
                ),
            ));
        }
    }
}

/// ### Rules arrays-20303, arrays-20305 and arrays-20307
/// The index of one `arrays:index` element.
///
///  * `arrays-20303`: "The value of the `arrays:referencedAttribute` attribute on a given `Index`
///    object, must be an existing attribute of type `SIdRef` with a value that references a valid
///    `SId`." The three failure modes are reported apart: the carrying class has no such attribute, the
///    attribute is not an `SIdRef`, and the value names no object of the model.
///  * `arrays-20305`: "The object referenced by the `SIdRef` indicated by the `arrays:referencedAttribute`
///    attribute must include an `arrays:arrayDimension` matching the `arrays:arrayDimension` for the
///    `Index`."
///  * `arrays-20307`: "The MathML math element in an `Index` object must be statically computable. In
///    other words, any identifier that appears in the math element, other than a `Dimension` `id` for the
///    object with this `Index`, must be a constant."
fn check_arrays_index(index: &XmlElement, model: &ModelIndex, issues: &mut Vec<SbmlIssue>) {
    // An index lives inside a `listOfIndices` of the object it selects for, so the object is two
    // parents up; the pass reads it from the element rather than from the model, because the object
    // need not have an identifier.
    let Some(owner) = mathml::parent_element(index)
        .and_then(|list| mathml::parent_element(&list))
        .filter(|it| !is_arrays_element(it))
        .or_else(|| mathml::parent_element(index).filter(|it| !is_arrays_element(it)))
    else {
        return;
    };
    // A class of another package carries attributes this crate's tables do not describe, so the two
    // resolution rules say nothing about it (the module page states the limit).
    if is_core_namespace(&owner.namespace_url()) {
        check_index_reference(index, &owner, model, issues);
    }
    check_index_formula(index, &owner, model, issues);
}

/// Rules `arrays-20303` and `arrays-20305` for an index whose carrying object is a core class.
fn check_index_reference(
    index: &XmlElement,
    owner: &XmlElement,
    model: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
) {
    let Some(attribute) = arrays_attribute(index, "referencedAttribute") else {
        return;
    };
    let owner_tag = owner.tag_name();
    let Some(attributes) = sidref_attributes(&owner_tag) else {
        issues.push(SbmlIssue::new(
            "arrays-20303",
            index,
            format!(
                "The value '{attribute}' of 'arrays:referencedAttribute' is not an attribute of the \
                 <{owner_tag}> that carries the index: the class has no attribute of type SIdRef."
            ),
        ));
        return;
    };
    if !attributes.contains(&attribute.as_str()) {
        issues.push(SbmlIssue::new(
            "arrays-20303",
            index,
            format!(
                "The value '{attribute}' of 'arrays:referencedAttribute' is not an attribute of type \
                 SIdRef of the <{owner_tag}> that carries the index."
            ),
        ));
        return;
    }
    let Some(value) = owner.get_attribute(&attribute) else {
        issues.push(SbmlIssue::new(
            "arrays-20303",
            index,
            format!(
                "The <{owner_tag}> carries an index for '{attribute}' and does not write that \
                 attribute."
            ),
        ));
        return;
    };
    let Some(target) = model.object(&value) else {
        issues.push(SbmlIssue::new(
            "arrays-20303",
            index,
            format!(
                "The <{owner_tag}> writes '{attribute}' as '{value}', which is not the identifier of \
                 an object of the enclosing model."
            ),
        ));
        return;
    };
    let Some(number) =
        arrays_attribute(index, "arrayDimension").and_then(|it| it.parse::<u32>().ok())
    else {
        return;
    };
    if !target.dimensions.contains_key(&number) {
        issues.push(SbmlIssue::new(
            "arrays-20305",
            index,
            format!(
                "The object '{value}' that the index references has no axis numbered {number}."
            ),
        ));
    }
}

/// Rule `arrays-20307` for one index: every identifier of its formula is an axis of the object that
/// carries the index, or a constant.
fn check_index_formula(
    index: &XmlElement,
    owner: &XmlElement,
    model: &ModelIndex,
    issues: &mut Vec<SbmlIssue>,
) {
    let Some(math) = index
        .child_elements()
        .into_iter()
        .find(|it| it.tag_name() == "math" && it.namespace_url() == URL_MATHML)
    else {
        // A missing `math` is rule `arrays-20306`'s report, from the required-child table.
        return;
    };
    let axes = dimension_ids_of(owner);
    for identifier in mathml::value_identifiers(&math) {
        if axes.contains(&identifier)
            || model.is_dimension_id(&identifier)
            || model.is_constant(&identifier)
        {
            continue;
        }
        issues.push(SbmlIssue::new(
            "arrays-20307",
            &math,
            format!(
                "The identifier '{identifier}' of the index formula is neither a dimension id nor a \
                 constant: the formula must be statically computable."
            ),
        ));
    }
}

/// The `arrays:id` of the dimensions `element` carries.
fn dimension_ids_of(element: &XmlElement) -> BTreeSet<String> {
    let Some(list) = arrays_child(element, "listOfDimensions") else {
        return BTreeSet::new();
    };
    list.child_elements()
        .into_iter()
        .filter(|it| it.tag_name() == "dimension" && is_arrays_element(it))
        .filter_map(|it| arrays_attribute(&it, "id"))
        .collect()
}

#[cfg(test)]
mod tests;
