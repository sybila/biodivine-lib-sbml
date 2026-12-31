//! The value type of a formula, and the rules that read it.
//!
//! # The one inference
//!
//! Seven rules ask the same question - "what kind of value does this formula evaluate to?" - and
//! [`Inference::infer`] answers it once, for one expression, in one recursion. The answer is the trichotomy
//! [`FormulaType`]: [`FormulaType::Boolean`], [`FormulaType::Numeric`] or
//! [`FormulaType::Unknown`]. The table below is the whole of the inference:
//!
//! | expression | type |
//! | --- | --- |
//! | `true`, `false` | Boolean |
//! | `cn`, `pi`, `infinity`, `exponentiale`, `notanumber` | Numeric |
//! | `ci` naming a bound variable | the bound type, else Unknown |
//! | `ci` otherwise (an identifier) | Numeric |
//! | `csymbol` of one of the four SBML symbols (time, delay, avogadro, rateOf) | Numeric |
//! | `csymbol` of any other `definitionURL` | Unknown |
//! | `semantics` | the type of its first content child |
//! | `lambda` | the type of its body, its `bvar`s unbound |
//! | `apply` of a logical operator (`and`, `or`, `xor`, `not`) or a relation (`eq`, `neq`, `gt`, `lt`, `geq`, `leq`, `implies`, `equivalent`, `approx`) | Boolean |
//! | `apply` of an arithmetic operator (the 10210 list, plus `minus`/`power`/... forms) | Numeric |
//! | `apply` of a `ci` naming a `functionDefinition` | the type of that definition's body, with the argument types bound to its `bvar`s |
//! | `apply` of anything else, including an empty `<apply/>` | Unknown |
//! | `piecewise` | the common type of its piece values when all are known and equal, else Unknown |
//!
//! An identifier is numeric: a formula may name a species, a compartment or a parameter, and those
//! are quantities; the rules that police which identifiers a formula may name (10214, 10215, 10216,
//! 20304) are separate. A `bvar`-bound name has no type of its own until a call gives it one, so a
//! function body checked on its own types its bound names as Unknown, and a call re-infers the body
//! with the argument types bound. A call chain may not re-enter a function definition it is already
//! inferring (the `visiting` set), and a chain deeper than [`MAX_CALL_CHAIN`] stops at Unknown: a
//! document cannot make the inference loop, and a chain of function definitions cannot exhaust the
//! stack.
//!
//! # Unknown is silent
//!
//! A rule that asks for a type stays silent when the answer is Unknown (task brief 3.4): a formula
//! with an undeclared package symbol, a call of a function that is not defined, an empty `<apply/>`
//! nested inside an operator, or a `bvar`-bound name no call has bound yet has no established type,
//! and a false report is worse than a missed one. The four argument rules apply their "all
//! arguments known" gate the same way: one Unknown argument among them silences the whole operator
//! (the calibration of this gate and of the counting shapes below is the oracle evidence recorded
//! in `/sandbox/notes/open-rules.md` §W5 and in the tests of this module).
//!
//! # The rules, and their versions
//!
//! Five rules read the types inside a formula - `10209` (the arguments of a logical operator are
//! Boolean), `10210` (the arguments of the 10210 constructs are numeric), `10211` (the arguments of
//! `eq` and `neq` are of one type), `10212` (the piecewise values are of one type) and `10213` (the
//! condition of a `piece` is Boolean) - and they run from [`check_formula_rules`], which
//! `Math::validate` calls for every formula of the document. Three more rules read the type of the
//! whole formula of one container: `10217` (a numeric container), `21001` (a Constraint) and
//! `21202` (a Trigger), and `qual-10201` (a FunctionTerm) asks the same question of a qualitative
//! formula; the container checks are [`apply_rule_10217`], [`apply_rule_21001`] and
//! [`apply_rule_21202`], called from the validation of each container.
//!
//! Every one of those eight rules is a **Level 3 Version 1** rule only: the Version 2 rule files
//! mark each of them "[V1 only, the rule does not apply in V2]" - in Version 2 Booleans and numbers
//! convert, so the types this module infers are no longer the property the rules demand. The
//! Version 2 text of `20305` states its rule without the marker, and `20305` (in
//! `function_definition.rs`) runs at every level and version the crate reads. `qual-10201` is stated
//! by the Qualitative Models Version 1 appendix alone. The Level 2 texts state the eight rules too;
//! the Level 2 versions are off until W9, and the gates here are the point where they turn on.
//!
//! # The counting shapes, and the oracle evidence
//!
//! The suite's documents and the reference implementation (run through `oracle.py`, never read)
//! agree on these shapes, and the tests pin them:
//!
//! * `10209` reports **once per argument** that is known and not Boolean
//!   (`10209-fail-02-14`: `and(1, cell)` lists two reports; `10209-fail-01-12`: `not(1)` lists
//!   one);
//! * `10210` reports **once per construct** that has a known non-numeric argument
//!   (`times(true, false, 2)` draws one report from the reference implementation, while
//!   `and(1, 2)` draws two of 10209 - the asymmetry is the reference implementation's, and 10210
//!   has no suite document of its own to weigh it against);
//! * `10211` reports **once per `eq`/`neq`** whose known argument types are not all one;
//! * `10212` reports **once per piece value** whose type differs from the first value's, when all
//!   value types are known (`10212-fail-02-14` lists two: the first value is numeric and the two
//!   later ones Boolean);
//! * `10213` reports **once per piece** whose condition is known and not Boolean.
//!
//! Two readings the reference implementation does not share, recorded because the text decides and
//! no suite document reaches them: a logical operator nested inside a logical operator is checked
//! here on its own arguments too (the reference implementation absorbs the inner operator's
//! arguments into the outer formula's one report), and `times(true, 2)` types as Numeric here - the
//! operator fixes the result type and the argument is 10210's fault - where the reference
//! implementation reports 10217 for it in a numeric container.
//!
//! # For the later stages
//!
//! [`type_of`] is the public shape of the inference: the type of a whole formula, reporting
//! nothing. W6's dependency rules and W7's unit rules read formulas through their own walks, but
//! anything that needs "what kind of value is this" asks this module.

use std::collections::HashMap;

use crate::constants::version::{document_level_version, is_level_3_version_1};
use crate::core::Model;
use crate::math::MathSymbol;
use crate::xml::{OptionalXmlChild, XmlElement, XmlWrapper};
use crate::SbmlIssue;

/// The value type an expression evaluates to.
///
/// The trichotomy the seven formula rules ask about. [`FormulaType::Unknown`] is not a third value
/// of the standard's two - it is the answer "this crate cannot establish the type", and every rule
/// of this module stays silent on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FormulaType {
    /// The expression evaluates to a Boolean (`true`, `false`, a logical operator, a relation).
    Boolean,
    /// The expression evaluates to a number (a `cn`, a constant, an arithmetic operator, an
    /// identifier, one of the four SBML symbols, a function returning a number).
    Numeric,
    /// The type cannot be established: a package symbol, a call of no defined function, an empty
    /// `<apply/>`, a bound name no call has bound. No rule reports on it.
    Unknown,
}

/// The logical operators of rule 10209: their arguments must evaluate to Boolean.
const LOGICAL_OPERATORS: &[&str] = &["and", "or", "xor", "not"];

/// The operators whose result is Boolean: the six relations (their `eq`/`neq` arguments rule 10211
/// reads) and the two connectives of the MathML subset.
const BOOLEAN_RESULT_OPERATORS: &[&str] = &[
    "eq",
    "neq",
    "gt",
    "lt",
    "geq",
    "leq",
    "implies",
    "equivalent",
    "approx",
];

/// The operators rule 10210 names: their arguments must evaluate to numeric values. The list is
/// the rule text's own (Level 3 Version 1, whose text the Level 2 texts shorten without changing
/// the set), written once.
const NUMERIC_ARGUMENT_OPERATORS: &[&str] = &[
    "abs",
    "arccosh",
    "arccos",
    "arccoth",
    "arccot",
    "arccsch",
    "arccsc",
    "arcsech",
    "arcsec",
    "arcsinh",
    "arcsin",
    "arctanh",
    "arctan",
    "ceiling",
    "cosh",
    "cos",
    "coth",
    "cot",
    "csch",
    "csc",
    "divide",
    "exp",
    "factorial",
    "floor",
    "ln",
    "log",
    "minus",
    "plus",
    "power",
    "root",
    "sech",
    "sec",
    "sinh",
    "sin",
    "tanh",
    "tan",
    "times",
];

/// The operators whose result is numeric and that 10210 does not name: the result type is still
/// numeric (the arithmetic of the subset), so a formula built from them types as a number.
const NUMERIC_RESULT_OPERATORS: &[&str] = &["quotient", "rem", "vectorproduct", "scalarproduct"];

/// The two `eq`-family operators of rule 10211.
const EQUALITY_OPERATORS: &[&str] = &["eq", "neq"];

/// How deep a chain of function-definition calls the inference follows before it answers Unknown.
///
/// The `visiting` set already makes a cycle impossible; the cap keeps a document with a very long
/// chain of calls from turning the recursion into a stack overflow. A legitimate model does not
/// chain hundreds of function definitions, and the cap answers Unknown - silence, not a report.
const MAX_CALL_CHAIN: usize = 512;

/// The type of a whole formula, reporting nothing: the entry point of the container rules.
///
/// `math` is the `<math>` element itself. The answer is Unknown for a formula the inference cannot
/// type, and no rule reports on it.
pub(crate) fn type_of(math: &XmlElement) -> FormulaType {
    let mut inference = Inference::new(math, None);
    let Some(root) = content_root(math) else {
        return FormulaType::Unknown;
    };
    inference.infer(&root, &Scope::default())
}

/// The type of one element of a formula - the root of a subexpression rather than the whole
/// `<math>` element. [`type_of`] unwraps the `<math>` (and `semantics`) wrapper first; a
/// consumer that holds a subelement (the condition of a `piece`, a `piecewise` branch) types
/// it here.
pub(crate) fn type_of_element(element: &XmlElement) -> FormulaType {
    let mut inference = Inference::new(element, None);
    inference.infer(element, &Scope::default())
}

/// Whether the formula-type rules apply to a formula: Level 3 Version 1 (the Version 2 text
/// withdraws all of them) or any Level 2 version (the suite states the rules there from Version 1
/// on, at a Warning severity Version 1 alone). A document that is not a modelled SBML root has no
/// version to gate on, and the rules do not apply (brief 3.4).
fn type_rules_apply(math: &XmlElement) -> bool {
    is_level_3_version_1(math)
        || document_level_version(math).is_some_and(|version| version.level() == 2)
}

/// ### Rules 10209, 10210, 10211, 10212, 10213
/// The five rules of the formula's own content, run once per formula by [`Math::validate`].
///
/// [`Math::validate`]: crate::math::Math::validate
///
/// The gate is [`type_rules_apply`]: the Level 3 Version 1 document and every Level 2 version
/// (the suite states the five there from Version 1 on - at a Warning severity Version 1 alone),
/// while the Level 3 Version 2 text marks all five "[V1 only, the rule does not apply in V2]". A
/// Version 2 document walks the same formulas and reports none of the five.
pub(crate) fn check_formula_rules(math: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if !type_rules_apply(math) {
        return;
    }
    let mut inference = Inference::new(math, Some(issues));
    let Some(root) = content_root(math) else {
        return;
    };
    inference.infer(&root, &Scope::default());
}

/// ### Rule 10217
/// The formula of a numeric container (the `math` of a KineticLaw, InitialAssignment,
/// AssignmentRule, RateRule, AlgebraicRule, Event Delay or EventAssignment) must yield a numeric
/// value. The report sits on the formula.
///
/// A formula of Unknown type is silent: the container rule states what the formula *yields*, and a
/// formula the inference cannot type (a package symbol, a call of no defined function) yields
/// nothing this crate has established. The Level 3 Version 2 text withdraws the rule; the
/// Level 2 texts state it, and the suite pins it from Version 1 on.
pub(crate) fn apply_rule_10217(math: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if !type_rules_apply(math) {
        return;
    }
    if type_of(math) == FormulaType::Boolean {
        let message = "The formula of this element must yield a numeric value, and it evaluates \
             to a Boolean: the containers of this rule (the kinetic law, the initial assignment, \
             the assignment, rate and algebraic rules, the event delay and the event assignments) \
             take numbers."
            .to_string();
        issues.push(SbmlIssue::new("10217", math, message));
    }
}

/// ### Rule 21001
/// The `math` of a Constraint must evaluate to a Boolean. The report sits on the formula.
///
/// Unknown is silent as in [`apply_rule_10217`]; the Level 3 Version 2 text withdraws the rule
/// and the Level 2 texts state it, as the suite's documents pin.
pub(crate) fn apply_rule_21001(math: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if !type_rules_apply(math) {
        return;
    }
    if type_of(math) == FormulaType::Numeric {
        let message = "The formula of this <constraint> must evaluate to a Boolean value, and \
             it evaluates to a number."
            .to_string();
        issues.push(SbmlIssue::new("21001", math, message));
    }
}

/// ### Rule 21202
/// The `math` of a Trigger must evaluate to a Boolean. The report sits on the formula.
///
/// Unknown is silent as in [`apply_rule_10217`]; the Level 3 Version 2 text withdraws the rule
/// and the Level 2 texts state it, as the suite's documents pin.
pub(crate) fn apply_rule_21202(math: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if !type_rules_apply(math) {
        return;
    }
    if type_of(math) == FormulaType::Numeric {
        let message = "The formula of this <trigger> must evaluate to a Boolean value, and it \
             evaluates to a number."
            .to_string();
        issues.push(SbmlIssue::new("21202", math, message));
    }
}

/// The first content child of `element`: an element that is not an `annotation` or an
/// `annotation-xml`, which carry payload and are not part of the formula (the boundary the
/// `qual-10202` walk keeps).
fn content_root(element: &XmlElement) -> Option<XmlElement> {
    element.child_elements().into_iter().find(|child| {
        let tag = child.tag_name();
        tag != "annotation" && tag != "annotation-xml"
    })
}

/// The `bvar` names `lambda` declares, as written (surrounding whitespace removed).
fn bvar_names(lambda: &XmlElement) -> Vec<String> {
    lambda
        .child_elements()
        .into_iter()
        .filter(|child| child.tag_name() == "bvar")
        .filter_map(|bvar| {
            bvar.child_elements()
                .into_iter()
                .find(|child| child.tag_name() == "ci")
        })
        .map(|ci| ci.interpreted_text())
        .collect()
}

/// The body of `lambda`: its first child that is not a `bvar`.
pub(crate) fn lambda_body(lambda: &XmlElement) -> Option<XmlElement> {
    lambda
        .child_elements()
        .into_iter()
        .find(|child| child.tag_name() != "bvar")
}

/// The `lambda` of a function definition's formula, through a `semantics` wrapper if one is there.
///
/// `function` is the `<functionDefinition>` element; a definition whose formula is not a lambda (or
/// holds none) has no body to infer, and rule 20301 reports that shape.
pub(crate) fn lambda_of_function(function: &XmlElement) -> Option<XmlElement> {
    let math = function
        .child_elements()
        .into_iter()
        .find(|child| child.tag_name() == "math")?;
    let root = content_root(&math)?;
    let root = if root.tag_name() == "semantics" {
        content_root(&root)?
    } else {
        root
    };
    (root.tag_name() == "lambda").then_some(root)
}

/// The names bound by `scope`, and the type each binding gives.
#[derive(Default)]
struct Scope {
    /// The `bvar` names of the `lambda` being inferred, unbound: a name they hold has no type
    /// until a call gives one.
    bvars: Vec<String>,
    /// The type a call binds to each `bvar` name.
    bindings: HashMap<String, FormulaType>,
}

impl Scope {
    /// The type of a `ci` of this scope.
    fn ci_type(&self, name: &str) -> FormulaType {
        if let Some(ty) = self.bindings.get(name) {
            return *ty;
        }
        if self.bvars.iter().any(|it| it == name) {
            // A bound name with no binding: the body is being inferred on its own, and the type
            // of an argument is not known here.
            return FormulaType::Unknown;
        }
        // An identifier of the model: a species, a compartment or a parameter, a quantity.
        FormulaType::Numeric
    }
}

/// One inference run over one formula: the shared state the recursion needs.
struct Inference<'a> {
    /// The `<math>` element of the formula being inferred, for the model lookup of the calls.
    math: &'a XmlElement,
    /// The issues of the reporting run; `None` is the pure run of the container rules, which
    /// reports nothing itself (its caller compares the returned type).
    issues: Option<&'a mut Vec<SbmlIssue>>,
    /// The function definitions of the model, by id; built on the first call the inference meets.
    functions: Option<HashMap<String, XmlElement>>,
    /// The function definitions the current call chain is already inferring, so a cycle answers
    /// Unknown instead of looping.
    visiting: Vec<String>,
}

impl<'a> Inference<'a> {
    fn new(math: &'a XmlElement, issues: Option<&'a mut Vec<SbmlIssue>>) -> Self {
        Self {
            math,
            issues,
            functions: None,
            visiting: Vec::new(),
        }
    }

    /// The type of `element` under `scope`, reporting the five formula rules as it walks.
    fn infer(&mut self, element: &XmlElement, scope: &Scope) -> FormulaType {
        match element.tag_name().as_str() {
            "true" | "false" => FormulaType::Boolean,
            "cn" | "pi" | "infinity" | "exponentiale" | "notanumber" => FormulaType::Numeric,
            "ci" => scope.ci_type(&element.interpreted_text()),
            "csymbol" => self.csymbol_type(element),
            "semantics" => match content_root(element) {
                Some(child) => self.infer(&child, scope),
                None => FormulaType::Unknown,
            },
            "lambda" => match lambda_body(element) {
                Some(body) => {
                    let body_scope = Scope {
                        bvars: bvar_names(element),
                        bindings: HashMap::new(),
                    };
                    self.infer(&body, &body_scope)
                }
                None => FormulaType::Unknown,
            },
            "apply" => self.infer_apply(element, scope),
            "piecewise" => self.infer_piecewise(element, scope),
            // `bvar`, `logbase`, a payload element, anything the subset does not give a value
            // to: no type, and nothing below it is formula content.
            _ => FormulaType::Unknown,
        }
    }

    /// The type of a `csymbol`: one of the four SBML symbols denotes a quantity of the model
    /// (time, a delay, the Avogadro constant, a rate of change) and is numeric - the rule texts
    /// say so where they list the numeric constructs; any other `definitionURL` is a symbol of a
    /// package this crate does not interpret, and stays Unknown (task brief 3.4).
    fn csymbol_type(&self, element: &XmlElement) -> FormulaType {
        let Some(url) = element.get_attribute("definitionURL") else {
            return FormulaType::Unknown;
        };
        if MathSymbol::from_url(url.trim()).is_some() {
            FormulaType::Numeric
        } else {
            FormulaType::Unknown
        }
    }

    /// The `apply` of `element`: the arguments are inferred first (which walks every subformula
    /// for the reporting run), then the operator decides the rule reports and the result type.
    fn infer_apply(&mut self, element: &XmlElement, scope: &Scope) -> FormulaType {
        let children = element.child_elements();
        let Some(operator) = children.first() else {
            // An empty `<apply/>` carries no operator and evaluates to no value: Unknown. (The
            // one place a body shaped like this is reported is 20305, whose suite documents pin
            // it; see `function_definition.rs`.)
            return FormulaType::Unknown;
        };
        let operator_name = operator.tag_name();
        // The `<logbase>` of a `<log>` is a qualifier that names the base, not an argument
        // (the reading of rule 10218, which this walk keeps).
        let args: Vec<XmlElement> = children[1..]
            .iter()
            .filter(|child| !(operator_name == "log" && child.tag_name() == "logbase"))
            .cloned()
            .collect();
        let arg_types: Vec<FormulaType> = args.iter().map(|arg| self.infer(arg, scope)).collect();

        if operator_name == "ci" {
            // The first `ci` of an `apply` names the function of a call, if one is defined; an
            // identifier that is not a function definition has no call to infer, and the rules
            // that police that `ci` (10214, 20304) own it.
            let name = operator.interpreted_text();
            return self.infer_call(&name, &arg_types);
        }

        let all_known = arg_types.iter().all(|ty| *ty != FormulaType::Unknown);
        if let Some(issues) = self.issues.as_deref_mut() {
            if LOGICAL_OPERATORS.contains(&operator_name.as_str()) && all_known {
                // 10209: once per argument that is known and not Boolean.
                for (arg, ty) in args.iter().zip(&arg_types) {
                    if *ty != FormulaType::Boolean {
                        let message = format!(
                            "The arguments of the logical operator <{operator_name}> must \
                             evaluate to Boolean values, and one of them evaluates to a number."
                        );
                        issues.push(SbmlIssue::new("10209", arg, message));
                    }
                }
            }
            if EQUALITY_OPERATORS.contains(&operator_name.as_str()) && all_known {
                // 10211: once per operator whose known argument types are not all one.
                let first = arg_types.first().copied();
                if first.is_some_and(|first| arg_types.iter().any(|ty| *ty != first)) {
                    let message = format!(
                        "The arguments of the <{operator_name}> operator must all evaluate to \
                         the same type, either all Boolean or all numeric."
                    );
                    issues.push(SbmlIssue::new("10211", element, message));
                }
            }
            if NUMERIC_ARGUMENT_OPERATORS.contains(&operator_name.as_str()) && all_known {
                // 10210: once per construct with a known non-numeric argument.
                if arg_types.iter().any(|ty| *ty != FormulaType::Numeric) {
                    let message = format!(
                        "The arguments of the <{operator_name}> operator must evaluate to \
                         numeric values, and one of them does not."
                    );
                    issues.push(SbmlIssue::new("10210", element, message));
                }
            }
        }

        if LOGICAL_OPERATORS.contains(&operator_name.as_str())
            || BOOLEAN_RESULT_OPERATORS.contains(&operator_name.as_str())
        {
            FormulaType::Boolean
        } else if NUMERIC_ARGUMENT_OPERATORS.contains(&operator_name.as_str())
            || NUMERIC_RESULT_OPERATORS.contains(&operator_name.as_str())
        {
            FormulaType::Numeric
        } else {
            FormulaType::Unknown
        }
    }

    /// The type of a call of the function definition `name`, with `arg_types` bound to its
    /// `bvar`s. A cycle, a chain at the depth cap, no definition, or a definition without a
    /// lambda answers Unknown.
    fn infer_call(&mut self, name: &str, arg_types: &[FormulaType]) -> FormulaType {
        if self.visiting.iter().any(|it| it == name) || self.visiting.len() >= MAX_CALL_CHAIN {
            return FormulaType::Unknown;
        }
        let Some(definition) = self.function_definition(name) else {
            return FormulaType::Unknown;
        };
        let Some(lambda) = lambda_of_function(&definition) else {
            return FormulaType::Unknown;
        };
        let bvars = bvar_names(&lambda);
        let bindings: HashMap<String, FormulaType> = bvars
            .iter()
            .enumerate()
            .map(|(index, bvar)| {
                (
                    bvar.clone(),
                    arg_types
                        .get(index)
                        .copied()
                        .unwrap_or(FormulaType::Unknown),
                )
            })
            .collect();
        let Some(body) = lambda_body(&lambda) else {
            return FormulaType::Unknown;
        };
        self.visiting.push(name.to_string());
        let result = self.infer(&body, &Scope { bvars, bindings });
        self.visiting.pop();
        result
    }

    /// The `<functionDefinition>` the inference has not met yet, looked up by id in the model of
    /// the formula. The map is built on the first call and kept for the rest of the run.
    fn function_definition(&mut self, name: &str) -> Option<XmlElement> {
        if self.functions.is_none() {
            self.functions = Some(self.build_function_map());
        }
        self.functions
            .as_ref()
            .and_then(|map| map.get(name))
            .cloned()
    }

    fn build_function_map(&self) -> HashMap<String, XmlElement> {
        let mut map = HashMap::new();
        // A formula of a document the walk reaches lies in a model (or a model definition); one
        // that does not has no function definitions to resolve, and the calls stay Unknown.
        let Some(model) = Model::for_child_element(self.math) else {
            return map;
        };
        let Some(list) = model.function_definitions().get() else {
            return map;
        };
        for definition in list.iter() {
            let element = definition.xml_element().clone();
            if let Some(id) = element
                .get_attribute("id")
                .map(|it| it.trim().to_string())
                .filter(|it| !it.is_empty())
            {
                // The first definition of a duplicate id is the one the identifier lists name
                // (the duplicate itself is a rule's report), so the map keeps it.
                map.entry(id).or_insert(element);
            }
        }
        map
    }

    /// The `<piecewise>` of `element`: the piece values and conditions are inferred, the two
    /// piece rules report, and the result type is the common type of the values when all are
    /// known and equal.
    fn infer_piecewise(&mut self, element: &XmlElement, scope: &Scope) -> FormulaType {
        let mut values: Vec<(XmlElement, FormulaType)> = Vec::new();
        for child in element.child_elements() {
            match child.tag_name().as_str() {
                "piece" => {
                    let children = child.child_elements();
                    // A `<piece>` supplies its value and its condition as exactly two arguments,
                    // and a piece that does not is the report of rule 10218 (the reading of the
                    // suite's `10218-fail-02-10`, which lists the malformed pieces and no 10212):
                    // the arguments of a malformed piece are not established, so this walk does
                    // not read a value or a condition out of one, and the piece stays invisible
                    // to both piece rules and to the type of the piecewise.
                    if children.len() != 2 {
                        continue;
                    }
                    let value = &children[0];
                    let condition = &children[1];
                    {
                        let ty = self.infer(value, scope);
                        values.push((value.clone(), ty));
                    }
                    {
                        let ty = self.infer(condition, scope);
                        if let Some(issues) = self.issues.as_deref_mut() {
                            // 10213: once per piece whose condition is known and not Boolean.
                            if ty != FormulaType::Unknown && ty != FormulaType::Boolean {
                                let message = "The second argument of a <piece> must evaluate \
                                     to a Boolean value, and it evaluates to a number."
                                    .to_string();
                                issues.push(SbmlIssue::new("10213", &child, message));
                            }
                        }
                    }
                }
                "otherwise" => {
                    // `<otherwise>` supplies its value as its one argument; an `<otherwise>`
                    // that does not has no established value, and this walk reads none out of
                    // it (as with a malformed piece, above).
                    let children = child.child_elements();
                    if children.len() == 1 {
                        let ty = self.infer(&children[0], scope);
                        values.push((children[0].clone(), ty));
                    }
                }
                _ => {}
            }
        }

        if let Some(issues) = self.issues.as_deref_mut() {
            // 10212: once per value whose type differs from the first value's, when every value
            // type is known. One Unknown value silences the whole piecewise (the calibration of
            // the gate is the reference implementation's behaviour and the suite's documents).
            let all_known = values.iter().all(|(_, ty)| *ty != FormulaType::Unknown);
            if all_known {
                if let Some((first_element, first)) = values.first() {
                    for (value, ty) in values.iter().skip(1) {
                        if *ty != *first {
                            let message = format!(
                                "The values of the <piecewise> must all be of one type: the \
                                 value here differs from the first value, which is <{}>.",
                                first_element.tag_name()
                            );
                            issues.push(SbmlIssue::new("10212", value, message));
                        }
                    }
                }
            }
        }

        match values.first() {
            Some((_, first))
                if *first != FormulaType::Unknown && values.iter().all(|(_, ty)| ty == first) =>
            {
                *first
            }
            _ => FormulaType::Unknown,
        }
    }
}
#[cfg(test)]
mod tests {
    use crate::test_support::rules_of;

    /// The id of a rule, as the suite's Level 3 documents state it.
    const MATHML: &str = "http://www.w3.org/1998/Math/MathML";

    /// A Level 3 document of the given version whose model carries `body`, with a compartment
    /// `c` and a species `s` every test may reference.
    fn document(version: &str, body: &str) -> String {
        // The namespace of the version, the way the suite's documents spell it: a Version 1
        // document in the Version 2 namespace draws the namespace-consistency rule 20103, and a
        // clean-document assertion would have to carry it.
        let namespace = if version == "1" {
            "http://www.sbml.org/sbml/level3/version1/core"
        } else {
            "http://www.sbml.org/sbml/level3/version2/core"
        };
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="{namespace}" level="3" version="{version}">
  <model id="m">
    <listOfCompartments>
      <compartment id="c" size="1" constant="true" units="dimensionless"/>
    </listOfCompartments>
    <listOfSpecies>
      <species id="s" compartment="c" boundaryCondition="false" hasOnlySubstanceUnits="false"
               constant="false" initialConcentration="0" substanceUnits="mole"/>
    </listOfSpecies>
    <listOfParameters>
      <parameter id="p" value="1" constant="true" units="dimensionless"/>
    </listOfParameters>
    {body}
  </model>
</sbml>"#
        )
    }

    /// The rules `body` reports in an L3V1 document, as a sorted set.
    fn l3v1(body: impl AsRef<str>) -> std::collections::BTreeSet<String> {
        rules_of(&document("1", body.as_ref()))
    }

    /// The rules `body` reports in an L3V2 document, as a sorted set.
    fn l3v2(body: impl AsRef<str>) -> std::collections::BTreeSet<String> {
        rules_of(&document("2", body.as_ref()))
    }

    /// The rules `body` reports in an L3V1 document, in report order and with their multiplicities:
    /// the counting shapes are the assertion of a few tests, and a set hides a count.
    fn l3v1_reported(body: impl AsRef<str>) -> Vec<String> {
        let document = crate::Sbml::read_str(&document("1", body.as_ref()))
            .expect("the test document is well-formed XML");
        document
            .validate()
            .expect("validation cannot be cancelled")
            .into_iter()
            .map(|issue| issue.rule().to_string())
            .collect()
    }

    // ---------------------------------------------------------------------
    // 10209: the arguments of a logical operator are Boolean
    // ---------------------------------------------------------------------

    /// ### Rule 10209
    /// A logical operator with a numeric argument reports, once per such argument; the same
    /// document is clean when the arguments are Boolean.
    #[test]
    fn a_logical_operator_takes_boolean_arguments() {
        let breaking = l3v1(
            r#"<listOfConstraints>
                 <constraint>
                   <math xmlns="MATHML">
                     <apply><and/><cn type="integer">1</cn><ci>c</ci></apply>
                   </math>
                 </constraint>
               </listOfConstraints>"#
                .replace("MATHML", MATHML),
        );
        assert!(breaking.contains("10209"), "{breaking:?}");
        // The suite's counting shape: `10209-fail-02-14` lists two reports, one per argument.
        let reported = l3v1_reported(
            r#"<listOfConstraints>
                 <constraint>
                   <math xmlns="MATHML">
                     <apply><and/><cn type="integer">1</cn><ci>c</ci></apply>
                   </math>
                 </constraint>
               </listOfConstraints>"#
                .replace("MATHML", MATHML),
        );
        assert_eq!(
            reported.iter().filter(|it| *it == "10209").count(),
            2,
            "one report per violating argument: {reported:?}"
        );

        let fine = l3v1(
            r#"<listOfConstraints>
                 <constraint>
                   <math xmlns="MATHML">
                     <apply><and/><true/><apply><gt/><ci>s</ci><cn>0</cn></apply></apply>
                   </math>
                 </constraint>
               </listOfConstraints>"#
                .replace("MATHML", MATHML),
        );
        assert!(!fine.contains("10209"), "{fine:?}");
    }

    /// ### Rule 10209, the version gate
    /// The Version 2 text withdraws the rule ("Booleans and numbers convert"), so the document
    /// that breaks it at Version 1 is silent at Version 2.
    #[test]
    fn the_logical_operator_rule_does_not_apply_in_version_2() {
        let body = r#"<listOfConstraints>
                 <constraint>
                   <math xmlns="MATHML">
                     <apply><and/><cn type="integer">1</cn><ci>c</ci></apply>
                   </math>
                 </constraint>
               </listOfConstraints>"#
            .replace("MATHML", MATHML);
        assert!(l3v1(&body).contains("10209"));
        assert!(!l3v2(&body).contains("10209"));
    }

    /// ### Rule 10209, a call gives its body's bound names their types
    /// The suite's `10209-fail-01-13` shape: the body `and(x, y)` reports nothing on its own (its
    /// bound names have no type yet), and the call `f(true, c)` reports the one argument of the
    /// body that is not Boolean.
    #[test]
    fn a_call_types_the_body_of_a_function_definition() {
        let with_call = r#"<listOfFunctionDefinitions>
                 <functionDefinition id="f">
                   <math xmlns="MATHML">
                     <lambda><bvar><ci>x</ci></bvar><bvar><ci>y</ci></bvar>
                       <apply><and/><ci>x</ci><ci>y</ci></apply>
                     </lambda>
                   </math>
                 </functionDefinition>
               </listOfFunctionDefinitions>
               <listOfConstraints>
                 <constraint>
                   <math xmlns="MATHML">
                     <apply><ci>f</ci><true/><ci>c</ci></apply>
                   </math>
                 </constraint>
               </listOfConstraints>"#
            .replace("MATHML", MATHML);
        let reported = l3v1_reported(&with_call);
        assert_eq!(
            reported.iter().filter(|it| *it == "10209").count(),
            1,
            "the one non-Boolean argument of the body, at the call: {reported:?}"
        );

        // The body on its own: both names unbound, the rule stays silent.
        let body_only = r#"<listOfFunctionDefinitions>
                 <functionDefinition id="f">
                   <math xmlns="MATHML">
                     <lambda><bvar><ci>x</ci></bvar><bvar><ci>y</ci></bvar>
                       <apply><and/><ci>x</ci><ci>y</ci></apply>
                     </lambda>
                   </math>
                 </functionDefinition>
               </listOfFunctionDefinitions>"#
            .replace("MATHML", MATHML);
        let rules = l3v1(&body_only);
        assert!(rules.is_empty(), "the body on its own is clean: {rules:?}");
    }

    /// ### The Unknown type never reports
    /// A logical operator with one argument whose type is not established (a bound name the
    /// inference has no call to bind) stays silent, even though the other argument is numeric.
    #[test]
    fn an_unknown_argument_type_is_silent() {
        let rules = l3v1(
            r#"<listOfFunctionDefinitions>
                 <functionDefinition id="f">
                   <math xmlns="MATHML">
                     <lambda><bvar><ci>x</ci></bvar>
                       <apply><and/><ci>x</ci><cn>1</cn></apply>
                     </lambda>
                   </math>
                 </functionDefinition>
               </listOfFunctionDefinitions>"#
                .replace("MATHML", MATHML),
        );
        assert!(
            rules.is_empty(),
            "the body is the whole document and reports nothing: {rules:?}"
        );
    }

    // ---------------------------------------------------------------------
    // 10210: the arguments of the numeric constructs are numeric
    // ---------------------------------------------------------------------

    /// ### Rule 10210
    /// A numeric construct with a Boolean argument reports once; the counting is the reference
    /// implementation's (one report per construct, not per argument), recorded in the module
    /// documentation. The rule has no suite document of its own.
    #[test]
    fn a_numeric_construct_takes_numeric_arguments() {
        let breaking = r#"<listOfRules>
                 <algebraicRule>
                   <math xmlns="MATHML">
                     <apply><times/><true/><false/><cn>2</cn></apply>
                   </math>
                 </algebraicRule>
               </listOfRules>"#
            .replace("MATHML", MATHML);
        let reported = l3v1_reported(&breaking);
        assert_eq!(
            reported.iter().filter(|it| *it == "10210").count(),
            1,
            "once per construct: {reported:?}"
        );

        let fine = l3v1(
            r#"<listOfRules>
                 <algebraicRule>
                   <math xmlns="MATHML">
                     <apply><times/><cn>1</cn><ci>s</ci></apply>
                   </math>
                 </algebraicRule>
               </listOfRules>"#
                .replace("MATHML", MATHML),
        );
        assert!(!fine.contains("10210"), "{fine:?}");
        assert!(
            !l3v2(&breaking).contains("10210"),
            "the Version 2 text withdraws the rule"
        );
    }

    // ---------------------------------------------------------------------
    // 10211: eq and neq take arguments of one type
    // ---------------------------------------------------------------------

    /// ### Rule 10211
    /// The suite's `10211-fail-01-06` shape: `neq(gt(3, 6), z)` mixes a Boolean and a numeric
    /// argument and reports once.
    #[test]
    fn eq_and_neq_take_arguments_of_one_type() {
        let breaking = r#"<listOfConstraints>
                 <constraint>
                   <math xmlns="MATHML">
                     <apply><neq/>
                       <apply><gt/><cn type="integer">3</cn><cn type="integer">6</cn></apply>
                       <ci>p</ci>
                     </apply>
                   </math>
                 </constraint>
               </listOfConstraints>"#
            .replace("MATHML", MATHML);
        let reported = l3v1_reported(&breaking);
        assert_eq!(
            reported.iter().filter(|it| *it == "10211").count(),
            1,
            "once per operator: {reported:?}"
        );

        let fine = l3v1(
            r#"<listOfConstraints>
                 <constraint>
                   <math xmlns="MATHML">
                     <apply><eq/><true/><false/></apply>
                   </math>
                 </constraint>
               </listOfConstraints>"#
                .replace("MATHML", MATHML),
        );
        assert!(!fine.contains("10211"), "{fine:?}");
        assert!(
            !l3v2(&breaking).contains("10211"),
            "the Version 2 text withdraws the rule"
        );
    }

    // ---------------------------------------------------------------------
    // 10212 and 10213: the piecewise rules
    // ---------------------------------------------------------------------

    /// ### Rule 10212
    /// The piecewise values are of one type: a Boolean `otherwise` against a numeric piece value
    /// reports once, and the suite's counting shape (`10212-fail-02-14`) is one report per value
    /// that differs from the first.
    #[test]
    fn the_piecewise_values_are_of_one_type() {
        let breaking = r#"<listOfRules>
                 <algebraicRule>
                   <math xmlns="MATHML">
                     <piecewise>
                       <piece><cn>1</cn><true/></piece>
                       <piece><true/><true/></piece>
                       <otherwise><true/></otherwise>
                     </piecewise>
                   </math>
                 </algebraicRule>
               </listOfRules>"#
            .replace("MATHML", MATHML);
        let reported = l3v1_reported(&breaking);
        assert_eq!(
            reported.iter().filter(|it| *it == "10212").count(),
            2,
            "the two Boolean values differ from the numeric first one: {reported:?}"
        );

        let fine = l3v1(
            r#"<listOfRules>
                 <algebraicRule>
                   <math xmlns="MATHML">
                     <piecewise>
                       <piece><cn>1</cn><true/></piece>
                       <otherwise><ci>s</ci></otherwise>
                     </piecewise>
                   </math>
                 </algebraicRule>
               </listOfRules>"#
                .replace("MATHML", MATHML),
        );
        assert!(!fine.contains("10212"), "{fine:?}");
        assert!(
            !l3v2(&breaking).contains("10212"),
            "the Version 2 text withdraws the rule"
        );
    }

    /// ### Rule 10213
    /// The suite's `10213-fail-01-11` shape: the condition `5 + 4` is numeric and reports; the
    /// same piecewise with a Boolean condition is clean.
    #[test]
    fn the_piece_condition_is_boolean() {
        let breaking = r#"<listOfRules>
                 <algebraicRule>
                   <math xmlns="MATHML">
                     <piecewise>
                       <piece><ci>p</ci>
                         <apply><plus/><cn type="integer">5</cn><cn type="integer">4</cn></apply>
                       </piece>
                       <otherwise><ci>p</ci></otherwise>
                     </piecewise>
                   </math>
                 </algebraicRule>
               </listOfRules>"#
            .replace("MATHML", MATHML);
        let reported = l3v1_reported(&breaking);
        assert_eq!(
            reported.iter().filter(|it| *it == "10213").count(),
            1,
            "once per offending piece: {reported:?}"
        );

        let fine = l3v1(
            r#"<listOfRules>
                 <algebraicRule>
                   <math xmlns="MATHML">
                     <piecewise>
                       <piece><ci>p</ci><apply><gt/><ci>s</ci><cn>4</cn></apply></piece>
                       <otherwise><ci>p</ci></otherwise>
                     </piecewise>
                   </math>
                 </algebraicRule>
               </listOfRules>"#
                .replace("MATHML", MATHML),
        );
        assert!(!fine.contains("10213"), "{fine:?}");
        assert!(
            !l3v2(&breaking).contains("10213"),
            "the Version 2 text withdraws the rule"
        );
    }

    // ---------------------------------------------------------------------
    // 10217, 21001, 21202: the container rules
    // ---------------------------------------------------------------------

    /// ### Rule 10217
    /// A Boolean formula in an assignment rule reports; a numeric one is clean. The Version 2 text
    /// withdraws the rule.
    #[test]
    fn a_numeric_container_takes_a_numeric_formula() {
        let breaking = r#"<listOfRules>
                 <assignmentRule variable="s">
                   <math xmlns="MATHML"><true/></math>
                 </assignmentRule>
               </listOfRules>"#
            .replace("MATHML", MATHML);
        assert!(l3v1(&breaking).contains("10217"));
        assert!(
            !l3v2(&breaking).contains("10217"),
            "the Version 2 text withdraws the rule"
        );

        let fine = r#"<listOfRules>
                 <assignmentRule variable="s">
                   <math xmlns="MATHML"><apply><plus/><cn>1</cn><ci>p</ci></apply></math>
                 </assignmentRule>
               </listOfRules>"#
            .replace("MATHML", MATHML);
        assert!(!l3v1(&fine).contains("10217"));
    }

    /// ### Rule 21001
    /// The suite's `21001-fail-01-04` shape: a Constraint whose formula is `1 / c`.
    #[test]
    fn a_constraint_takes_a_boolean_formula() {
        let breaking = r#"<listOfConstraints>
                 <constraint>
                   <math xmlns="MATHML">
                     <apply><divide/><cn type="integer">1</cn><ci>c</ci></apply>
                   </math>
                 </constraint>
               </listOfConstraints>"#
            .replace("MATHML", MATHML);
        assert!(l3v1(&breaking).contains("21001"));
        assert!(
            !l3v2(&breaking).contains("21001"),
            "the Version 2 text withdraws the rule"
        );

        let fine = r#"<listOfConstraints>
                 <constraint>
                   <math xmlns="MATHML">
                     <apply><gt/><ci>s</ci><cn>0</cn></apply>
                   </math>
                 </constraint>
               </listOfConstraints>"#
            .replace("MATHML", MATHML);
        assert!(!l3v1(&fine).contains("21001"));
    }

    /// ### Rule 21202
    /// The trigger of an event must be Boolean. The two shapes the suite's documents carry: a
    /// numeric formula, and a call of a function whose body is numeric
    /// (`21202-fail-01-14`).
    #[test]
    fn a_trigger_takes_a_boolean_formula() {
        let event_with = |formula: &str| {
            format!(
                r#"<listOfEvents>
                     <event id="e" useValuesFromTriggerTime="true">
                       <trigger initialValue="true" persistent="true">
                         <math xmlns="{MATHML}">{formula}</math>
                       </trigger>
                       <listOfEventAssignments>
                         <eventAssignment variable="s">
                           <math xmlns="{MATHML}"><cn>1</cn></math>
                         </eventAssignment>
                       </listOfEventAssignments>
                     </event>
                   </listOfEvents>"#
            )
        };
        let breaking = event_with(
            r#"<apply><plus/><cn type="integer">1</cn><cn type="integer">2</cn></apply>"#,
        );
        assert!(l3v1(&breaking).contains("21202"));
        assert!(
            !l3v2(&breaking).contains("21202"),
            "the Version 2 text withdraws the rule"
        );

        let with_function = r#"<listOfFunctionDefinitions>
                 <functionDefinition id="f">
                   <math xmlns="MATHML">
                     <lambda><bvar><ci>x</ci></bvar>
                       <apply><power/><ci>x</ci><cn type="integer">3</cn></apply>
                     </lambda>
                   </math>
                 </functionDefinition>
               </listOfFunctionDefinitions>"#
            .replace("MATHML", MATHML);
        let breaking_call = event_with(r#"<apply><ci>f</ci><ci>s</ci></apply>"#);
        let combined = format!("{with_function}{breaking_call}");
        assert!(
            l3v1(&combined).contains("21202"),
            "the call of a function returning a number is the trigger's type"
        );

        let fine = event_with(r#"<apply><gt/><ci>s</ci><cn>0</cn></apply>"#);
        assert!(!l3v1(&fine).contains("21202"));
    }

    // ---------------------------------------------------------------------
    // The inference itself
    // ---------------------------------------------------------------------

    /// The recursion guard: a function that calls itself does not loop. The inference answers
    /// Unknown for the re-entering call and the walk ends; the document is otherwise well-formed,
    /// so what it reports is whatever the other rules of the self-reference say, and the test is
    /// that validation completes at all.
    #[test]
    fn a_recursive_function_definition_does_not_loop() {
        let body = r#"<listOfFunctionDefinitions>
                 <functionDefinition id="f">
                   <math xmlns="MATHML">
                     <lambda><bvar><ci>x</ci></bvar>
                       <apply><ci>f</ci><apply><plus/><ci>x</ci><cn>1</cn></apply></apply>
                     </lambda>
                   </math>
                 </functionDefinition>
               </listOfFunctionDefinitions>
               <listOfRules>
                 <assignmentRule variable="s">
                   <math xmlns="MATHML"><apply><ci>f</ci><cn>1</cn></apply></math>
                 </assignmentRule>
               </listOfRules>"#
            .replace("MATHML", MATHML);
        // The call completes (the guard answers Unknown for the re-entering call), and the rule
        // that owns a self-referencing body says what it says; the test is the completion.
        let _ = l3v1(&body);
    }

    /// A cycle of two function definitions does not loop either.
    #[test]
    fn a_cycle_of_function_definitions_does_not_loop() {
        let body = r#"<listOfFunctionDefinitions>
                 <functionDefinition id="f">
                   <math xmlns="MATHML">
                     <lambda><bvar><ci>x</ci></bvar><apply><ci>g</ci><ci>x</ci></apply></lambda>
                   </math>
                 </functionDefinition>
                 <functionDefinition id="g">
                   <math xmlns="MATHML">
                     <lambda><bvar><ci>x</ci></bvar><apply><ci>f</ci><ci>x</ci></apply></lambda>
                   </math>
                 </functionDefinition>
               </listOfFunctionDefinitions>
               <listOfRules>
                 <assignmentRule variable="s">
                   <math xmlns="MATHML"><apply><ci>f</ci><cn>1</cn></apply></math>
                 </assignmentRule>
               </listOfRules>"#
            .replace("MATHML", MATHML);
        let _ = l3v1(&body);
    }

    /// The four SBML symbols type as numeric where the rule texts list them (`time` in an
    /// assignment rule draws no 10217), and a call of a function that is not defined is Unknown:
    /// the type rules stay silent on it (the rules that police the `ci` say what they say).
    #[test]
    fn the_symbols_and_undefined_calls_type() {
        // `time` alone types as numeric: an assignment rule with it is clean of 10217.
        let time = r#"<listOfRules>
                 <assignmentRule variable="s">
                   <math xmlns="MATHML">
                     <csymbol definitionURL="http://www.sbml.org/sbml/symbols/time">t</csymbol>
                   </math>
                 </assignmentRule>
               </listOfRules>"#
            .replace("MATHML", MATHML);
        let rules = l3v1(&time);
        assert!(!rules.contains("10217"), "time is numeric: {rules:?}");

        // A call of a function that is not defined is Unknown: no type rule reports on it.
        let undefined = r#"<listOfRules>
                 <assignmentRule variable="s">
                   <math xmlns="MATHML">
                     <apply><ci>nosuchfn</ci><cn>1</cn></apply>
                   </math>
                 </assignmentRule>
               </listOfRules>"#
            .replace("MATHML", MATHML);
        let rules = l3v1(&undefined);
        assert!(
            !rules.contains("10217"),
            "an undefined call is silent: {rules:?}"
        );
    }
}
