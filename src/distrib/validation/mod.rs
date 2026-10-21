//! The rules of the Distributions package that a table cannot state.
//!
//! Most rules of the package are data: the element tables of `constants::element` state which
//! attributes and children a class permits, `constants::package_rules` states the package-attribute
//! sets, and `constants::package_value_rules` states the data types and value spaces. This module is
//! the rest, and it is a **document pass**: the package's elements are reachable from
//! [`SBase::uncertainties`](crate::core::SBase::uncertainties) and
//! [`SBase::uncertainty`](crate::core::SBase::uncertainty), which nothing in the typed walk visits
//! (there is no `CanTypeCheck` implementation under `src/distrib`), so the pass walks the document
//! once and reads the tables for each element it meets.
//!
//! Four kinds of check live here, and each exists for a reason the tables cannot supply:
//!
//!  * **the content model and attribute set of a package element.** The type check applies the
//!    element tables, and it never reaches an element of this package, so this pass runs the type
//!    check over each package element itself
//!    (`type_check_problems`). Without
//!    that call the rows that describe a `distrib:` element would be inert data.
//!  * **the arity of the package's MathML symbols** (`distrib-10250` to `distrib-10254`), which is a
//!    property of an `apply` element and its children, not of any one element.
//!  * **the identifier space of the package** (`distrib-10301`): a `distrib:id` is added to the
//!    identifiers of the model, so the check has to compare it with the identifiers of the whole
//!    model.
//!  * **the relations between attributes and children of one statistic** (`distrib-20350` to
//!    `distrib-20554`): which attributes a kind of statistic permits, which end of a span is defined,
//!    and which measures an uncertainty may hold once each. Each is a condition on two attributes or
//!    children of the same element, which no per-name table can express.
//!
//! The pass reports one issue per element and rule, and it never reports a rule the crate does not
//! check (`crate::distrib` has the three buckets of the package's 52 rules).
use std::collections::BTreeSet;

use crate::cancellation::CancellationCheck;
use crate::constants::namespaces::{is_package_namespace_of, NS_DISTRIB};
use crate::core::validation::type_check::type_check_problems;
use crate::core::BaseUnit;
use crate::xml::XmlElement;
use crate::{SbmlIssue, SbmlResult};
use std::str::FromStr;

/// Report every rule of the package that this pass checks.
pub(crate) fn validate_distrib(
    root: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    if !declares_package(root) {
        return Ok(());
    }
    check_package_declaration(root, issues);

    let identifiers = ModelIdentifiers::of(root);
    let mut distrib_identifiers: BTreeSet<String> = BTreeSet::new();
    let mut reported_identifiers: BTreeSet<String> = BTreeSet::new();
    walk(
        root,
        &identifiers,
        &mut distrib_identifiers,
        &mut reported_identifiers,
        issues,
        check,
    )?;

    check_symbol_arity(root, issues, check)?;
    Ok(())
}

/// Whether the document declares a published namespace of the package on its `<sbml>` element.
fn declares_package(root: &XmlElement) -> bool {
    root.element()
        .namespace_declarations()
        .into_values()
        .flatten()
        .any(|binding| is_package_namespace_of(binding.uri(), NS_DISTRIB.0))
}

/// Whether `element` is an element of the package.
fn is_distrib_element(element: &XmlElement) -> bool {
    element
        .element()
        .namespace()
        .is_some_and(|it| is_package_namespace_of(it.uri(), NS_DISTRIB.0))
}

/// The value of the package-namespaced attribute `name` of `element`, if it has one.
fn distrib_attribute(element: &XmlElement, name: &str) -> Option<String> {
    element
        .attributes()
        .into_iter()
        .find_map(|(attribute, value)| {
            (attribute.local_name_str() == name
                && attribute
                    .namespace()
                    .is_some_and(|it| is_package_namespace_of(it.uri(), NS_DISTRIB.0)))
            .then(|| value.as_str().to_string())
        })
}

/// ### Rule distrib-20101
/// "In all SBML documents using the Distributions package, the `SBML` object must have the
/// `distrib:required` attribute."
///
/// The presence half only. The two rules about the value are rows of the value-rule table, applied by
/// the same document pass ([`crate::validation::validate_package_rules`]), and they report a value
/// that is not a boolean (`distrib-20102`) and a boolean that is not `true` (`distrib-20103`). A
/// document that omits the attribute entirely is reported here and by no value rule, which is the
/// partition the crate uses for every package's `required` attribute.
fn check_package_declaration(root: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if distrib_attribute(root, "required").is_some() {
        return;
    }
    issues.push(SbmlIssue::new(
        "distrib-20101",
        root,
        "The document declares the Distributions namespace and does not write the required \
         attribute 'distrib:required' on its <sbml> element.",
    ));
}

/// The identifiers of the enclosing model, read once.
///
/// Rule `distrib-20307` asks whether a `distrib:var` names an object of the model, and rule
/// `distrib-10301` whether a `distrib:id` collides with one. Both questions are answered from this
/// index, which is built from the `<model>` subtree: the `id` of every object in the core namespace
/// is an identifier of the model, and the `id` of every `<unitDefinition>` is a unit identifier.
struct ModelIdentifiers {
    /// The values of the unprefixed `id` attributes of the model subtree.
    ids: BTreeSet<String>,
    /// The values of the unprefixed `id` attributes of `<unitDefinition>` elements.
    unit_definitions: BTreeSet<String>,
}

impl ModelIdentifiers {
    /// Read the identifiers of the model the document root holds, if it holds one.
    fn of(root: &XmlElement) -> ModelIdentifiers {
        let mut result = ModelIdentifiers {
            ids: BTreeSet::new(),
            unit_definitions: BTreeSet::new(),
        };
        let Some(model) = root
            .child_elements()
            .into_iter()
            .find(|it| it.tag_name() == "model")
        else {
            return result;
        };
        for element in model.recursive_child_elements() {
            // The *unprefixed* `id` only: `distrib:id` is an identifier of its own, and
            // `get_attribute` matches a local name in any namespace, so the namespace has to be part
            // of the question. Without this the package's own identifiers would count as core ones
            // and every one of them would collide with itself.
            let Some(id) = element.attributes().into_iter().find_map(|(key, value)| {
                (key.local_name_str() == "id" && key.namespace().is_none())
                    .then(|| value.as_str().to_string())
            }) else {
                continue;
            };
            if element.tag_name() == "unitDefinition" {
                result.unit_definitions.insert(id.clone());
            }
            result.ids.insert(id);
        }
        result
    }

    /// Whether `name` is the identifier of an object of the model.
    fn names_an_object(&self, name: &str) -> bool {
        self.ids.contains(name)
    }

    /// Whether `name` is a unit the model defines: a unit definition's identifier or a base unit.
    fn names_a_unit(&self, name: &str) -> bool {
        self.unit_definitions.contains(name) || BaseUnit::from_str(name).is_ok()
    }
}

/// The element-table checks of one package element, the four rules about the relations between its
/// attributes and children, and the two uniqueness rules of an uncertainty.
fn walk(
    element: &XmlElement,
    identifiers: &ModelIdentifiers,
    distrib_identifiers: &mut BTreeSet<String>,
    reported_identifiers: &mut BTreeSet<String>,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    if is_distrib_element(element) {
        // The attribute and content-model half of the element's rules. The type check is the pass
        // that applies those tables, and it never reaches an element of this package (there is no
        // `CanTypeCheck` implementation under `src/distrib`), so calling it here is what makes the
        // rows that describe a `distrib:` element live data. It reports the attributes the element
        // permits, the children it permits and requires, the child it permits at most once, the
        // attribute it requires, and the value of an attribute the element tables type
        // (`distrib:index`); the package's other attribute values are reported by the value-rule
        // table, which the same document pass applies to every element.
        issues.extend(type_check_problems(element));

        check_identifier(
            element,
            identifiers,
            distrib_identifiers,
            reported_identifiers,
            issues,
        );
        match element.tag_name().as_str() {
            "uncertParameter" => check_parameter(element, identifiers, issues),
            "uncertSpan" => check_span(element, identifiers, issues),
            "uncertainty" => check_uncertainty(element, issues),
            _ => {}
        }
    }
    for child in element.child_elements() {
        walk(
            &child,
            identifiers,
            distrib_identifiers,
            reported_identifiers,
            issues,
            check,
        )?;
    }
    Ok(())
}

/// ### Rule distrib-10301
/// "The `distrib:id` attribute of every ListOfUncertainties, Uncertainty, UncertParameter and
/// UncertSpan is added to the general `SId` namespace of the Model, and must be unique among all core
/// or other package `id` values also added to the same namespace."
///
/// One report per duplicated value, attached to the element whose identifier collides. The rule is
/// about four classes and the check is written once, because the condition is the same for all four
/// (the crate's value-rule table uses the same shape: one row, one list of elements).
///
/// A document that repeats one `distrib:id` twice reports once, on the second element that carries
/// it, and a `distrib:id` that equals a core identifier reports once as well. The element that holds
/// the *core* identifier is not reported: the core identifier is not a `distrib:id`, and the rule is
/// about the package's values joining the namespace rather than about the core's.
fn check_identifier(
    element: &XmlElement,
    identifiers: &ModelIdentifiers,
    distrib_identifiers: &mut BTreeSet<String>,
    reported: &mut BTreeSet<String>,
    issues: &mut Vec<SbmlIssue>,
) {
    let Some(id) = distrib_attribute(element, "id") else {
        return;
    };
    let duplicate_of_a_core_identifier = identifiers.names_an_object(&id);
    let duplicate_of_a_package_identifier = !distrib_identifiers.insert(id.clone());
    if !duplicate_of_a_core_identifier && !duplicate_of_a_package_identifier {
        return;
    }
    if !reported.insert(id.clone()) {
        return;
    }
    issues.push(SbmlIssue::new(
        "distrib-10301",
        element,
        format!(
            "The value '{id}' of the attribute 'distrib:id' is already an identifier of the model: \
             a 'distrib:id' is added to the identifier namespace of the model and must be unique \
             there."
        ),
    ));
}

/// The kinds of statistic (`UncertKind` values) that a single-value `UncertParameter` may carry.
///
/// The list is rule `distrib-20305`'s, with the two spellings of the coefficient of variation: the
/// appendix writes `coeffientOfVariation` and the normative list of `UncertKind` values writes
/// `coefficientOfVariation`. Both are accepted, because neither can be called wrong and a report on
/// either would name a value the package itself documents.
const SINGLE_VALUE_KINDS: &[&str] = &[
    "coefficientofvariation",
    "coeffientofvariation",
    "kurtosis",
    "mean",
    "median",
    "mode",
    "samplesize",
    "skewness",
    "standarddeviation",
    "standarderror",
    "variance",
];

/// The kinds of statistic a span may carry (rule `distrib-20552`).
const SPAN_KINDS: &[&str] = &[
    "confidenceinterval",
    "credibleinterval",
    "interquartilerange",
    "range",
];

/// The kinds of statistic that may carry a `math` child or a nested parameter list.
const STRUCTURED_KINDS: &[&str] = &["distribution", "externalparameter"];

/// The lower-cased value of the required `distrib:type` attribute, if the element has one.
fn kind_of(element: &XmlElement) -> Option<String> {
    distrib_attribute(element, "type").map(|it| it.to_lowercase())
}

/// Whether `element` has an immediate child with the local name `name`, in any namespace.
fn has_child(element: &XmlElement, name: &str) -> bool {
    element
        .child_elements()
        .into_iter()
        .any(|child| child.tag_name() == name)
}

/// ### Rules distrib-20350 to distrib-20354
/// The attributes and children a kind of `UncertParameter` permits.
///
/// The specification states the partition twice: as rules (`distrib-20350` to `distrib-20354`) and as
/// the table of `UncertKind` values with the attributes and children each of them allows. This
/// function is the table, and the rules are what it reports.
fn check_parameter(
    element: &XmlElement,
    identifiers: &ModelIdentifiers,
    issues: &mut Vec<SbmlIssue>,
) {
    check_reference(element, "var", "distrib-20307", identifiers, issues);
    check_units(element, "units", "distrib-20308", identifiers, issues);

    let value = distrib_attribute(element, "value");
    let var = distrib_attribute(element, "var");
    let definition_url = distrib_attribute(element, "definitionURL");
    let has_math = has_child(element, "math");
    let has_nested_list = has_child(element, "listOfUncertParameters");

    // Rule distrib-20350: "An UncertParameter object may define either the attribute value or the
    // attribute var, but not both."
    if value.is_some() && var.is_some() {
        issues.push(SbmlIssue::new(
            "distrib-20350",
            element,
            "The element defines both 'distrib:value' and 'distrib:var'; a statistic defines at \
             most one of the two.",
        ));
    }

    let Some(kind) = kind_of(element) else {
        return;
    };
    if SINGLE_VALUE_KINDS.contains(&kind.as_str()) {
        // Rule distrib-20352: a single-value kind may not define `definitionURL`.
        if definition_url.is_some() {
            issues.push(SbmlIssue::new(
                "distrib-20352",
                element,
                format!(
                    "The statistic is of type '{kind}', which defines its value numerically and \
                     may not carry a 'distrib:definitionURL'."
                ),
            ));
        }
        // Rule distrib-20353: a single-value kind may not have a `math` child or a nested list.
        if has_math || has_nested_list {
            issues.push(SbmlIssue::new(
                "distrib-20353",
                element,
                format!(
                    "The statistic is of type '{kind}', which is a single number, so it may not \
                     contain a <math> child or a <distrib:listOfUncertParameters>."
                ),
            ));
        }
    }
    if kind == "distribution" {
        // Rule distrib-20354: a distribution has no `value` and no `var`.
        if value.is_some() || var.is_some() {
            issues.push(SbmlIssue::new(
                "distrib-20354",
                element,
                "The statistic is of type 'distribution', which is defined by its own parameters \
                 or by its 'distrib:definitionURL', so it may not define 'distrib:value' or \
                 'distrib:var'.",
            ));
        }
    }
    if STRUCTURED_KINDS.contains(&kind.as_str()) {
        // The other direction of the same table: a `distribution` or `externalParameter` may carry
        // the child, and no rule forbids it, so nothing is reported here. The branch exists to make
        // the partition visible: a later rule that constrains these two kinds belongs in it.
    }
}

/// ### Rules distrib-20501 to distrib-20554, the attribute and child half
/// The attributes and children a kind of `UncertSpan` permits.
fn check_span(element: &XmlElement, identifiers: &ModelIdentifiers, issues: &mut Vec<SbmlIssue>) {
    check_units(element, "units", "distrib-20308", identifiers, issues);
    check_reference(element, "varLower", "distrib-20504", identifiers, issues);
    check_reference(element, "varUpper", "distrib-20506", identifiers, issues);

    let value_lower = distrib_attribute(element, "valueLower");
    let value_upper = distrib_attribute(element, "valueUpper");
    let var_lower = distrib_attribute(element, "varLower");
    let var_upper = distrib_attribute(element, "varUpper");

    // Rule distrib-20550: one lower end, either a value or a reference.
    if value_lower.is_some() && var_lower.is_some() {
        issues.push(SbmlIssue::new(
            "distrib-20550",
            element,
            "The element defines both 'distrib:valueLower' and 'distrib:varLower'; the lower end \
             of a span is a number or a reference, not both.",
        ));
    }
    // Rule distrib-20551: the same for the upper end.
    if value_upper.is_some() && var_upper.is_some() {
        issues.push(SbmlIssue::new(
            "distrib-20551",
            element,
            "The element defines both 'distrib:valueUpper' and 'distrib:varUpper'; the upper end \
             of a span is a number or a reference, not both.",
        ));
    }

    let Some(kind) = kind_of(element) else {
        return;
    };
    if SPAN_KINDS.contains(&kind.as_str()) {
        // Rule distrib-20553: a span kind has no single value and no definition URL.
        if distrib_attribute(element, "value").is_some()
            || distrib_attribute(element, "var").is_some()
            || distrib_attribute(element, "definitionURL").is_some()
        {
            issues.push(SbmlIssue::new(
                "distrib-20553",
                element,
                format!(
                    "The span is of type '{kind}', which is defined by its two ends, so it may not \
                     define 'distrib:value', 'distrib:var' or 'distrib:definitionURL'."
                ),
            ));
        }
        // Rule distrib-20554: a span kind has no `math` child and no nested parameter list.
        if has_child(element, "math") || has_child(element, "listOfUncertParameters") {
            issues.push(SbmlIssue::new(
                "distrib-20554",
                element,
                format!(
                    "The span is of type '{kind}', so it may not contain a <math> child or a \
                     <distrib:listOfUncertParameters>."
                ),
            ));
        }
    }
}

/// ### Rules distrib-20450 and distrib-20451
/// The measures of one `Uncertainty` are unique per kind.
///
/// The specification states it in the class description ("It may only contain one of each type of
/// measurement") and in two rules, one for the single-value kinds and one for the spans. The
/// `externalParameter` kind is exempt in both: several external parameters are exactly how a
/// distribution with several named parameters is written, and rule `distrib-20450`'s own list of
/// kinds leaves it out.
///
/// The check counts the measures written in both shapes, because a document may use either: the
/// direct children of the uncertainty and the items of its `listOfUncertParameters` container are one
/// set of measures.
fn check_uncertainty(element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let mut seen_parameters: BTreeSet<String> = BTreeSet::new();
    let mut seen_spans: BTreeSet<String> = BTreeSet::new();
    for statistic in uncertainties_measures(element) {
        let Some(kind) = kind_of(&statistic) else {
            continue;
        };
        if kind == "externalparameter" {
            continue;
        }
        let span = statistic.tag_name() == "uncertSpan";
        let seen = if span {
            &mut seen_spans
        } else {
            &mut seen_parameters
        };
        if !seen.insert(kind.clone()) {
            let rule = if span {
                "distrib-20451"
            } else {
                "distrib-20450"
            };
            issues.push(SbmlIssue::new(
                rule,
                element,
                format!(
                    "The uncertainty holds two measures of type '{kind}'; an uncertainty defines \
                     each kind of statistic at most once."
                ),
            ));
        }
    }
}

/// The measures of an uncertainty, in document order, across the two shapes a document may use.
///
/// The direct children of an `<distrib:uncertainty>` are the documented shape, and the items of its
/// `<distrib:listOfUncertParameters>` container are the other; a document normally writes one of the
/// two, and a rule that counts measures counts both.
fn uncertainties_measures(element: &XmlElement) -> Vec<XmlElement> {
    let mut result = Vec::new();
    for child in element.child_elements() {
        if is_distrib_element(&child) {
            match child.tag_name().as_str() {
                "uncertParameter" | "uncertSpan" => result.push(child),
                "listOfUncertParameters" => {
                    result.extend(
                        child
                            .child_elements()
                            .into_iter()
                            .filter(is_distrib_element),
                    );
                }
                _ => {}
            }
        }
    }
    result
}

/// ### Rules distrib-20307, distrib-20504 and distrib-20506
/// The value of a reference attribute names an object of the enclosing model.
fn check_reference(
    element: &XmlElement,
    attribute: &str,
    rule: &str,
    identifiers: &ModelIdentifiers,
    issues: &mut Vec<SbmlIssue>,
) {
    let Some(value) = distrib_attribute(element, attribute) else {
        return;
    };
    if identifiers.names_an_object(&value) {
        return;
    }
    issues.push(SbmlIssue::new(
        rule,
        element,
        format!(
            "The value '{value}' of the attribute 'distrib:{attribute}' is not the identifier of \
             an object of the enclosing model."
        ),
    ));
}

/// ### Rule distrib-20308
/// The value of a `units` attribute is a unit the model defines or a base unit.
///
/// The rule applies to both classes of statistic (`UncertParameter` and `UncertSpan`), which is why
/// the attribute name and the rule are parameters here.
fn check_units(
    element: &XmlElement,
    attribute: &str,
    rule: &str,
    identifiers: &ModelIdentifiers,
    issues: &mut Vec<SbmlIssue>,
) {
    let Some(value) = distrib_attribute(element, attribute) else {
        return;
    };
    if identifiers.names_a_unit(&value) {
        return;
    }
    issues.push(SbmlIssue::new(
        rule,
        element,
        format!(
            "The value '{value}' of the attribute 'distrib:{attribute}' is neither the identifier \
             of a <unitDefinition> of the model nor one of the SBML base units."
        ),
    ));
}

/// The number of arguments each distribution symbol takes, with the rule that states it.
///
/// The values are the ones rule `distrib-10205` adds to the permitted `definitionURL` set. The five
/// arity rules partition the twelve symbols into five groups, and the `Arity` value of each row is
/// the group the symbol belongs to.
///
/// The count is the number of arguments of the enclosing `apply`, which is how core rule 10223 reads
/// the same shape for `rateOf`, and it is the reading the package's examples need:
/// `<apply><csymbol definitionURL=".../normal"/><ci>V_pop</ci><ci>V_omega</ci></apply>` is a
/// two-argument normal distribution.
const SYMBOL_ARITIES: &[(&str, &str, Arity)] = &[
    (
        "http://www.sbml.org/sbml/symbols/distrib/normal",
        "distrib-10250",
        Arity::TwoOrFour,
    ),
    (
        "http://www.sbml.org/sbml/symbols/distrib/binomial",
        "distrib-10250",
        Arity::TwoOrFour,
    ),
    (
        "http://www.sbml.org/sbml/symbols/distrib/gamma",
        "distrib-10250",
        Arity::TwoOrFour,
    ),
    (
        "http://www.sbml.org/sbml/symbols/distrib/lognormal",
        "distrib-10250",
        Arity::TwoOrFour,
    ),
    (
        "http://www.sbml.org/sbml/symbols/distrib/uniform",
        "distrib-10251",
        Arity::ExactlyTwo,
    ),
    (
        "http://www.sbml.org/sbml/symbols/distrib/bernoulli",
        "distrib-10252",
        Arity::ExactlyOne,
    ),
    (
        "http://www.sbml.org/sbml/symbols/distrib/cauchy",
        "distrib-10253",
        Arity::OneTwoOrFour,
    ),
    (
        "http://www.sbml.org/sbml/symbols/distrib/laplace",
        "distrib-10253",
        Arity::OneTwoOrFour,
    ),
    (
        "http://www.sbml.org/sbml/symbols/distrib/chisquare",
        "distrib-10254",
        Arity::OneOrThree,
    ),
    (
        "http://www.sbml.org/sbml/symbols/distrib/exponential",
        "distrib-10254",
        Arity::OneOrThree,
    ),
    (
        "http://www.sbml.org/sbml/symbols/distrib/poisson",
        "distrib-10254",
        Arity::OneOrThree,
    ),
    (
        "http://www.sbml.org/sbml/symbols/distrib/rayleigh",
        "distrib-10254",
        Arity::OneOrThree,
    ),
];

/// ### Rules distrib-10250 to distrib-10254
/// The number of arguments a distribution symbol takes.
///
/// The five rules state, between them, four different arities: the twelve symbols are partitioned
/// into `2 or 4`, `2`, `1`, `1, 2 or 4` and `1 or 3` arguments. The table above is that partition,
/// with the first allowed count of each row, and the allowed sets are the `SYMBOL_ARITIES` rows:
/// `distribution.2` reads two arguments, `distribution.2-or-4` two or four, and so on.
fn check_symbol_arity(
    root: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    // The `apply` elements of the document, with the `csymbol` first child of each.
    let mut pending = vec![root.clone()];
    while let Some(element) = pending.pop() {
        check.tick()?;
        for child in element.child_elements() {
            pending.push(child);
        }
        if element.tag_name() != "apply" {
            continue;
        }
        let Some(head) = element.child_elements().first().cloned() else {
            continue;
        };
        if head.tag_name() != "csymbol" {
            continue;
        }
        let Some(url) = head.get_attribute("definitionURL") else {
            continue;
        };
        let Some((rule, arity)) = symbol_arity_of(&url) else {
            continue;
        };
        let arguments = element.child_elements().len() - 1;
        if arity.allows(arguments) {
            continue;
        }
        issues.push(SbmlIssue::new(
            rule,
            &element,
            format!(
                "The distribution symbol '{url}' takes {arguments} argument(s); the rule permits \
                 {}.",
                arity.describe()
            ),
        ));
    }
    Ok(())
}

/// The rule and the permitted arity of a distribution symbol, if `url` is one.
fn symbol_arity_of(url: &str) -> Option<(&'static str, Arity)> {
    SYMBOL_ARITIES
        .iter()
        .find(|(symbol, _, _)| *symbol == url)
        .map(|(_, rule, arity)| (*rule, *arity))
}

/// The number of arguments a distribution symbol permits.
///
/// The four variants are the four distinct groups the five rules state; two rules share a variant
/// because "exactly two" (rule `distrib-10251`) and "exactly one" (rule `distrib-10252`) are the same
/// condition with a different count.
#[derive(Copy, Clone, Eq, PartialEq)]
enum Arity {
    /// One argument (rule `distrib-10252`).
    ExactlyOne,
    /// Two arguments (rule `distrib-10251`).
    ExactlyTwo,
    /// Two or four arguments (rule `distrib-10250`).
    TwoOrFour,
    /// One, two or four arguments (rule `distrib-10253`).
    OneTwoOrFour,
    /// One or three arguments (rule `distrib-10254`).
    OneOrThree,
}

impl Arity {
    /// Whether this arity permits `count` arguments.
    fn allows(self, count: usize) -> bool {
        match self {
            Arity::ExactlyOne => count == 1,
            Arity::ExactlyTwo => count == 2,
            Arity::TwoOrFour => count == 2 || count == 4,
            Arity::OneTwoOrFour => count == 1 || count == 2 || count == 4,
            Arity::OneOrThree => count == 1 || count == 3,
        }
    }

    /// The permitted counts, as a report spells them.
    fn describe(self) -> &'static str {
        match self {
            Arity::ExactlyOne => "exactly one",
            Arity::ExactlyTwo => "exactly two",
            Arity::TwoOrFour => "exactly two or exactly four",
            Arity::OneTwoOrFour => "one, two or four",
            Arity::OneOrThree => "one or three",
        }
    }
}

#[cfg(test)]
mod tests;
