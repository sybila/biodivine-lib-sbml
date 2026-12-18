use crate::cancellation::CancellationCheck;
use crate::constants::version::is_level_3_version_1;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::sbo::{self, SboSubject};
use crate::core::validation::SbmlValidable;
use crate::core::{FunctionDefinition, MetaId, SId};
use crate::xml::{OptionalXmlChild, XmlElement, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

/// The `csymbol`s rule 20304 extends its restriction to in a Level 3 Version 1 document: the
/// rule's text names *time* and *avogadro*.
const SYMBOLS_NOT_PERMITTED_L3V1: [&str; 2] = [
    "http://www.sbml.org/sbml/symbols/time",
    "http://www.sbml.org/sbml/symbols/avogadro",
];

/// The `csymbol`s rule 20304 extends its restriction to in a Level 3 Version 2 document: the
/// Version 1 pair, plus *delay* and *rateOf*.
const SYMBOLS_NOT_PERMITTED_L3V2: [&str; 4] = [
    "http://www.sbml.org/sbml/symbols/time",
    "http://www.sbml.org/sbml/symbols/avogadro",
    "http://www.sbml.org/sbml/symbols/delay",
    "http://www.sbml.org/sbml/symbols/rateOf",
];

impl SbmlValidable for FunctionDefinition {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        // Rule 10702: the sboTerm of a function definition is a term
        // derived from the mathematical-expression branch.
        sbo::check_sbo_branch(self, SboSubject::FunctionDefinition, "10702", issues);
        if let Some(math) = self.math().get() {
            math.validate(issues, check)?;
            apply_rule_20304(self, math.xml_element(), issues);
            apply_rule_20302(self, math.xml_element(), issues);
            apply_rule_20301(self, math.xml_element(), issues);
            apply_rule_20308(math.xml_element(), issues);
            apply_rule_20305(self, issues);
        }
        Ok(())
    }
}

/// ### Rule 20301
/// The top-level element within the MathML `math` element of a [FunctionDefinition]
/// must be either exactly one MathML `lambda` element, or exactly one MathML `semantics` element
/// containing exactly one `lambda` element. The rule is stated by Level 2 Versions 2 to 5 and by
/// both Level 3 versions; a Level 2 Version 1 document states none of it.
///
/// The readings the text leaves open, stated here because the suite pins none of them:
///
///  * only the children in the MathML namespace are the top-level elements of the formula: a
///    child in another namespace is not MathML content, and the type check reports it;
///  * the count is strict: `math` carrying `lambda` and `annotation` beside each other carries two
///    top-level elements, and a `semantics` carrying two `lambda`s does not contain "exactly one
///    `lambda` element". The reference implementation reports neither shape under 20301 (it stops
///    at its own MathML subset rule); the text states the shape, and the text decides (task brief
///    3.6 - no suite document pins either shape);
///  * the Version 2 text adds "if present": a Version 2 `math` without a top-level element states
///    no formula and gets no report (the Version 1 text states the rule of the element without the
///    clause, so an empty `math` is the fault there, as the reference implementation reports it);
///  * a `math` element that is not there at all is the required-child rule's report
///    (`20306` in the Version 1 delta) and stays silent here.
///
/// The Level 2 Version 1 and Version 2 texts are the strictest of all - the Version 1 text: the
/// content of the field "can only be a MathML lambda element", the Version 2 text: "must be
/// lambda" - and the check holds them to their word: a `semantics` wrapper is the fault in a
/// Version 1 or Version 2 document (the suite's `20301-fail-01-04-sev2-l2v1` states the Version 1
/// shape), though the Version 3 text and both Level 3 texts permit it.
///
/// The report sits on the function definition, as the suite's documents state it.
fn apply_rule_20301(function: &FunctionDefinition, math: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let Some(version) = crate::constants::version::document_level_version(math) else {
        return;
    };
    let top_level: Vec<XmlElement> = math
        .child_elements()
        .into_iter()
        .filter(|child| child.namespace_url() == crate::constants::namespaces::URL_MATHML)
        .collect();
    // The Version 2 text adds "if present": no top-level element, no report.
    let version_2_clause = version == crate::constants::version::LevelVersion::L3V2;
    if top_level.is_empty() && version_2_clause {
        return;
    }
    let ok = match top_level.as_slice() {
        // The Level 2 Version 1 and Version 2 texts state "lambda" alone.
        [only]
            if version == crate::constants::version::LevelVersion::L2V1
                || version == crate::constants::version::LevelVersion::L2V2 =>
        {
            only.tag_name() == "lambda"
        }
        [only] => only.tag_name() == "lambda" || semantics_holds_one_lambda(only),
        _ => false,
    };
    if ok {
        return;
    }
    let message = "The top-level element within the <math> element of the function definition is \
         not one and only one <lambda>, or a <semantics> element containing one and only one \
         <lambda>."
        .to_string();
    issues.push(SbmlIssue::new("20301", function.xml_element(), message));
}

/// Whether `element` is a `semantics` whose MathML children hold exactly one `lambda`.
fn semantics_holds_one_lambda(element: &XmlElement) -> bool {
    if element.tag_name() != "semantics" {
        return false;
    }
    element
        .child_elements()
        .into_iter()
        .filter(|child| child.namespace_url() == crate::constants::namespaces::URL_MATHML)
        .filter(|child| child.tag_name() == "lambda")
        .count()
        == 1
}

/// ### Rule 20308
/// Inside the `lambda` of a [FunctionDefinition], a `bvar`
/// element must contain exactly one `ci` element, and no other elements are permitted within a
/// `bvar`. A Level 3 Version 2 rule; the other versions state nothing of it.
///
/// The reference implementation is silent about the rule - it reports neither an empty `bvar` nor
/// a `bvar` with two `ci`s nor a `bvar` with a `cn` beside its `ci` - and the suite has no
/// document of it; the text states the shape, and the text decides (task brief 3.6). The suite's
/// documents and the crate's own tests never write a `bvar` the rule forbids, so the report is
/// the unit tests' and this paragraph.
///
/// The report sits on the `bvar` element, one per offending `bvar`.
fn apply_rule_20308(math: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if crate::constants::version::document_level_version(math)
        != Some(crate::constants::version::LevelVersion::L3V2)
    {
        return;
    }
    for element in math.recursive_child_elements_outside_payload() {
        if element.tag_name() != "bvar" {
            continue;
        }
        let children = element.child_elements();
        let exactly_one_ci =
            children.len() == 1 && children.first().is_some_and(|it| it.tag_name() == "ci");
        if !exactly_one_ci {
            let message = "A <bvar> of the function definition must contain exactly one <ci> \
                 element, and no other elements are permitted within a <bvar>."
                .to_string();
            issues.push(SbmlIssue::new("20308", &element, message));
        }
    }
}

/// ### Rule 20305
/// The type of value returned by a [FunctionDefinition]'s formula must be either Boolean or
/// numeric. The rule is stated by every level and version the crate reads - the Level 2 texts and
/// both Level 3 texts state it without a version marker - so no version gates it.
///
/// The shape the rule catches, and the only one this crate reports, is a body that is an empty
/// `<apply/>`: an `<apply>` with no operator carries no operator and evaluates to no value at all,
/// so the definition returns neither a Boolean nor a number. This is the shape all seven of the
/// suite's fail documents carry (the Level 2 Version 1 document included), and the reference
/// implementation reports it at every level and version; the crate's own reading of rule 10218
/// leaves an empty `<apply/>` unreported there (an operator-less apply has no argument count to
/// violate), so 20305 is the rule that reports it, as the suite's documents state.
///
/// A body the type inference cannot type for any other reason - a package symbol, a call of a
/// function that is not defined, an empty `<apply/>` nested inside an operator, whose operator
/// still fixes the result type - stays silent (task brief 3.4): the rule demands a Boolean or a
/// numeric value, and a formula this crate cannot type has not been shown to return anything else.
/// The reference implementation agrees on every one of those shapes (oracle experiments recorded
/// in `/sandbox/notes/open-rules.md` §W5), and it reports the empty body once per definition
/// whose body *is* empty - a definition that calls a function with an empty body is not reported,
/// because the empty body is the callee's.
///
/// A definition whose formula is not a lambda at all states no function body; rule 20301 reports
/// that shape, and this check stays silent on it. The report sits on the body element.
fn apply_rule_20305(function: &FunctionDefinition, issues: &mut Vec<SbmlIssue>) {
    let Some(lambda) =
        crate::core::validation::formula_type::lambda_of_function(function.xml_element())
    else {
        return;
    };
    let Some(body) = crate::core::validation::formula_type::lambda_body(&lambda) else {
        return;
    };
    if body.tag_name() == "apply" && body.child_elements().is_empty() {
        let message = "The formula of this <functionDefinition> is an <apply> with no operator: \
             it evaluates to no value, so the function returns neither a Boolean nor a numeric \
             value."
            .to_string();
        issues.push(SbmlIssue::new("20305", &body, message));
    }
}

/// ### Rule 20304
/// Inside the `lambda` of a [FunctionDefinition], a `ci` that is not the first element within a
/// MathML `apply` may only name a `bvar` declared in that `lambda`. The restriction also applies to
/// the `csymbol`s for *time* and *avogadro*, and in Level 3 Version 2 to those for *delay* and
/// *rateOf* as well: "all model quantities and variables referenced inside a function definition
/// must be passed as arguments to that function".
///
/// A `ci` is checked against the `bvar`s of the nearest `lambda` that contains it, so a formula
/// outside any `lambda` (rule 20301's concern) is not checked here, and a content that is not an
/// identifier is reported like any other name no `bvar` declares. A restricted `csymbol` is
/// reported wherever it occurs, as an argument (*time*, *avogadro*) or as the operator of a call
/// (*delay*, *rateOf*): the test suite's expectations report both.
fn apply_rule_20304(function: &FunctionDefinition, math: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let function_id = function
        .xml_element()
        .get_attribute("id")
        .unwrap_or_default();
    let restricted_symbols: &[&str] = if is_level_3_version_1(math) {
        &SYMBOLS_NOT_PERMITTED_L3V1
    } else {
        &SYMBOLS_NOT_PERMITTED_L3V2
    };

    for element in math.recursive_child_elements() {
        let tag = element.tag_name();
        if tag != "ci" && tag != "csymbol" {
            continue;
        }
        let Some(lambda) = nearest_lambda(&element, math) else {
            continue;
        };
        let parent = element.parent();
        let name = element.interpreted_text();
        if tag == "ci" {
            let in_bvar = parent.as_ref().is_some_and(|it| it.tag_name() == "bvar");
            let is_operator = parent.as_ref().is_some_and(|it| {
                it.tag_name() == "apply" && it.get_child_at(0).as_ref() == Some(&element)
            });
            if in_bvar || is_operator || bvar_names(&lambda).contains(&name) {
                continue;
            }
        } else {
            let restricted = element
                .get_attribute("definitionURL")
                .is_some_and(|url| restricted_symbols.contains(&url.trim()));
            if !restricted {
                continue;
            }
        }
        let message = format!(
            "The variable '{name}' is not listed as a <bvar> of the function definition \
             '{function_id}': everything a function definition refers to must be passed to it \
             as an argument."
        );
        issues.push(SbmlIssue::new("20304", &element, message));
    }
}

/// The nearest `lambda` that contains `element`, without leaving `math`.
fn nearest_lambda(element: &XmlElement, math: &XmlElement) -> Option<XmlElement> {
    let mut current = element.parent();
    while let Some(ancestor) = current {
        if &ancestor == math {
            return None;
        }
        if ancestor.tag_name() == "lambda" {
            return Some(ancestor);
        }
        current = ancestor.parent();
    }
    None
}

/// ### Rule 20302
/// Inside the `lambda` of a [FunctionDefinition], a `ci` that is the first element within a
/// MathML `apply` may only name a function definition defined prior to that point in the model:
/// forward references to user-defined functions are not permitted. The rule is stated by Level 2
/// Versions 2 and 3, and the Version 1 prose states the same requirement ("the function is only
/// available for use in other MathML elements that follow the FunctionDefinition structure ...
/// these restrictions prevent recursive and mutually-recursive functions"), which the suite's
/// Version 1 documents pin; the Version 4 and 5 texts state "Rule does not apply", and the check
/// is silent there. Level 3 states no rule of this number.
///
/// A `ci` whose value is one of the `bvar`s of the `lambda` stays silent in the operator
/// position: the suite's `20302-fail-01-05-sev2-l2v1` carries exactly that shape (the operator
/// of the outer `apply` is the bound variable `x`, and the single report names the inner
/// operator `add`), and the text does not state the rule for names the `lambda` itself binds -
/// with two readings open, the one the suite's document supports is the one taken (task brief
/// 3.6). A `ci` naming the function's own identifier stays silent too: rule 20303 owns that
/// shape, and the suite's documents of it list 20303 alone (task brief 3.5).
///
/// The report sits on the `ci`, one per offending `apply`, as rule 20304 reports its `ci`s.
fn apply_rule_20302(function: &FunctionDefinition, math: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    use crate::constants::version::{document_level_version, LevelVersion};
    let Some(version) = document_level_version(math) else {
        return;
    };
    if version.level() != 2 || version == LevelVersion::L2V4 || version == LevelVersion::L2V5 {
        return;
    }
    // The lambda is the rule's scope; a formula that is not a lambda at all is rule 20301's
    // document and states no body whose references this rule could read.
    let Some(lambda) =
        crate::core::validation::formula_type::lambda_of_function(function.xml_element())
    else {
        return;
    };
    // The identifiers of the function definitions the model lists before this one. The list is
    // read in document order and stopped at this definition (element identity is pointer
    // identity), so "prior to that point" is the position in `listOfFunctionDefinitions`.
    let Some(model) = crate::core::Model::for_child_element(function.xml_element()) else {
        return;
    };
    let Some(list) = model.function_definitions().get() else {
        return;
    };
    let mut prior: HashSet<String> = HashSet::new();
    let mut self_listed = false;
    for definition in list.as_vec() {
        if definition.xml_element() == function.xml_element() {
            self_listed = true;
            break;
        }
        if let Some(id) = definition.xml_element().get_attribute("id") {
            prior.insert(id);
        }
    }
    // A definition the model's own list does not hold states no position: nothing is prior to it
    // in any readable order, and the check stays silent (task brief 3.4).
    if !self_listed {
        return;
    }
    let bound = bvar_names(&lambda);
    // The function's own identifier inside its own lambda is rule 20303's document: the suite's
    // `20303-fail-01-*` documents carry exactly that shape (a function whose nested apply
    // operators name it) and list 20303 alone, so this check stays silent on it (task brief 3.5).
    let own_id = function
        .xml_element()
        .get_attribute("id")
        .unwrap_or_default();
    for element in lambda.recursive_child_elements() {
        if element.tag_name() != "apply" {
            continue;
        }
        let Some(first) = element.get_child_at(0) else {
            continue;
        };
        if first.tag_name() != "ci" {
            continue;
        }
        let name = first.interpreted_text();
        if bound.contains(&name) || prior.contains(&name) || name == own_id {
            continue;
        }
        let message = format!(
            "The <ci> ('{name}') is the operator of an <apply> inside the lambda of this \
             <functionDefinition> but is not the identifier of a <functionDefinition> defined \
             prior to it: forward references to user-defined functions are not permitted."
        );
        issues.push(SbmlIssue::new("20302", &first, &message));
    }
}

/// The names the `bvar`s of `lambda` declare, as written (surrounding whitespace removed).
fn bvar_names(lambda: &XmlElement) -> Vec<String> {
    lambda
        .child_elements()
        .into_iter()
        .filter(|child| child.tag_name() == "bvar")
        .filter_map(|bvar| {
            bvar.child_elements()
                .into_iter()
                .find(|it| it.tag_name() == "ci")
        })
        .map(|ci| ci.interpreted_text())
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::Sbml;

    /// A document of the given Level 3 version whose model defines `f` with `lambda` as its
    /// formula, plus a second function `g` and a parameter `p` a body may (wrongly) name.
    ///
    /// Both versions use the Version 2 namespace, which is how a Version 1 document reaches the
    /// library through the test-suite harness (see the version tests of `crate::core::validation`).
    fn document(version: &str, lambda: &str) -> String {
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="{version}">
                 <model id="m">
                   <listOfFunctionDefinitions>
                     <functionDefinition id="g">
                       <math xmlns="http://www.w3.org/1998/Math/MathML">
                         <lambda><bvar><ci>x</ci></bvar><ci>x</ci></lambda>
                       </math>
                     </functionDefinition>
                     <functionDefinition id="f">
                       <math xmlns="http://www.w3.org/1998/Math/MathML">{lambda}</math>
                     </functionDefinition>
                   </listOfFunctionDefinitions>
                   <listOfParameters>
                     <parameter id="p" value="1" constant="true"/>
                   </listOfParameters>
                 </model>
               </sbml>"#
        )
    }

    const MATHML: &str = "http://www.w3.org/1998/Math/MathML";

    /// The ids of the rules a document reports, in report order, without `20103`: the namespace
    /// of a Version 1 document here is the Version 2 one, which that rule reports.
    fn rules_of(document: &str) -> Vec<String> {
        Sbml::read_str(document)
            .expect("The test document is well-formed XML.")
            .validate()
            .expect("Validation cannot be cancelled here.")
            .into_iter()
            .map(|issue| issue.rule().to_string())
            .filter(|rule| rule != "20103")
            .collect()
    }

    /// ### Rule 20304
    /// A body names only its own `bvar`s, once per offending `ci`; the operator of a call (another
    /// function definition) is not a variable, and the content of the `bvar`s themselves is not
    /// checked against itself.
    #[test]
    fn a_function_body_names_only_its_own_arguments() {
        let only_arguments = "<lambda><bvar><ci>x</ci></bvar><bvar><ci> y </ci></bvar>\
                              <apply><plus/><ci>x</ci><apply><ci>g</ci><ci>y</ci></apply></apply>\
                              </lambda>";
        assert_eq!(
            rules_of(&document("2", only_arguments)),
            Vec::<String>::new()
        );

        let model_parameter = "<lambda><bvar><ci>x</ci></bvar>\
                               <apply><times/><ci>x</ci><ci>p</ci></apply></lambda>";
        assert_eq!(rules_of(&document("2", model_parameter)), ["20304"]);
        assert_eq!(rules_of(&document("1", model_parameter)), ["20304"]);

        let no_arguments = "<lambda><apply><times/><ci>x</ci><ci>y</ci></apply></lambda>";
        assert_eq!(rules_of(&document("2", no_arguments)), ["20304", "20304"]);

        let piecewise = "<lambda><bvar><ci>x</ci></bvar><piecewise><piece><ci>x</ci>\
                         <apply><gt/><ci>x</ci><ci>p</ci></apply></piece>\
                         <otherwise><ci>q</ci></otherwise></piecewise></lambda>";
        assert_eq!(rules_of(&document("2", piecewise)), ["20304", "20304"]);
    }

    /// ### Rule 20304, the restricted `csymbol`s
    /// *time* and *avogadro* are restricted in both versions; *delay* and *rateOf* only in
    /// Version 2, whose rule text adds them (the `rateOf` symbol itself is a Version 2 addition).
    #[test]
    fn the_restricted_symbols_follow_the_version() {
        let symbol = |name: &str| {
            format!(
                r#"<csymbol encoding="text" definitionURL="http://www.sbml.org/sbml/symbols/{name}">{name}</csymbol>"#
            )
        };
        let time = format!(
            "<lambda><bvar><ci>x</ci></bvar><apply><times/><ci>x</ci>{}</apply></lambda>",
            symbol("time")
        );
        assert_eq!(rules_of(&document("1", &time)), ["20304"]);
        assert_eq!(rules_of(&document("2", &time)), ["20304"]);
        let avogadro = format!(
            "<lambda><bvar><ci>x</ci></bvar><apply><times/><ci>x</ci>{}</apply></lambda>",
            symbol("avogadro")
        );
        assert_eq!(rules_of(&document("1", &avogadro)), ["20304"]);

        let delay = format!(
            "<lambda><bvar><ci>x</ci></bvar><apply>{}<ci>x</ci><cn>1</cn></apply></lambda>",
            symbol("delay")
        );
        assert_eq!(rules_of(&document("1", &delay)), Vec::<String>::new());
        assert_eq!(rules_of(&document("2", &delay)), ["20304"]);
        let rate_of = format!(
            "<lambda><bvar><ci>x</ci></bvar><apply>{}<ci>x</ci></apply></lambda>",
            symbol("rateOf")
        );
        assert_eq!(rules_of(&document("2", &rate_of)), ["20304"]);
    }

    /// Rules 20301: the top-level element of a function definition's `math` is one `lambda`, or
    /// a `semantics` holding exactly one `lambda`; anything else - an `apply`, nothing at all, a
    /// `semantics` with two `lambda`s, a `lambda` with an `annotation` beside it - is the fault.
    /// The Version 2 text adds "if present": an empty `math` is then not the fault. The Level 2
    /// Version 2 text is stricter still: "must be lambda", and a `semantics` wrapper is the fault.
    #[test]
    fn a_function_definition_formula_is_a_lambda() {
        let lambda = "<lambda><bvar><ci>x</ci></bvar><ci>x</ci></lambda>";
        let semantics = format!("<semantics>{lambda}</semantics>");
        let two_lambdas = format!(
            "<semantics>{lambda}<lambda><bvar><ci>y</ci></bvar><ci>y</ci></lambda></semantics>"
        );
        let annotation = "<annotation><xml>note</xml></annotation>".to_string();

        for version in ["1", "2"] {
            let breaking = rules_of(&document(
                version,
                "<apply><power/><ci>x</ci><cn>3</cn></apply>",
            ));
            assert!(
                breaking.iter().any(|it| it == "20301"),
                "version {version}: {breaking:?}"
            );

            let fine = rules_of(&document(version, lambda));
            assert!(
                !fine.iter().any(|it| it == "20301"),
                "version {version}: {fine:?}"
            );

            // The Version 2 text adds "if present": an empty math states no formula.
            let empty = rules_of(&document(version, ""));
            assert_eq!(
                empty.iter().any(|it| it == "20301"),
                version == "1",
                "version {version}: {empty:?}"
            );

            // The strict readings the doc comment states: a semantics of two lambdas, and a
            // lambda with an annotation beside it, are two and not one top-level formula.
            let two = rules_of(&document(version, &two_lambdas));
            assert!(
                two.iter().any(|it| it == "20301"),
                "version {version}: {two:?}"
            );
            let beside = rules_of(&document(version, &format!("{lambda}{annotation}")));
            assert!(
                beside.iter().any(|it| it == "20301"),
                "version {version}: {beside:?}"
            );
        }

        // The semantics wrapper is permitted from Version 3 on, and the Level 2 Version 2 text
        // states "must be lambda" alone.
        let l2v2 = |inner: &str| {
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level2/version2" level="2" version="2">
  <model>
    <listOfFunctionDefinitions>
      <functionDefinition id="f">
        <math xmlns="{MATHML}">{inner}</math>
      </functionDefinition>
    </listOfFunctionDefinitions>
  </model>
</sbml>"#
            )
        };
        let fine = rules_of(&l2v2(lambda));
        assert!(
            !fine.iter().any(|it| it == "20301"),
            "the bare lambda is fine: {fine:?}"
        );
        let breaking = rules_of(&l2v2(&semantics));
        assert!(
            breaking.iter().any(|it| it == "20301"),
            "Version 2 states lambda alone: {breaking:?}"
        );
    }

    /// Rule 20308 (Level 3 Version 2 only): a `bvar` must hold exactly one `ci` and nothing
    /// else; the other versions state no such rule.
    #[test]
    fn a_bvar_holds_exactly_one_ci() {
        let body = |bvar: &str| format!("<lambda>{bvar}<ci>x</ci></lambda>");
        let fine = rules_of(&document("2", &body("<bvar><ci>x</ci></bvar>")));
        assert!(
            !fine.iter().any(|it| it == "20308"),
            "the well-formed bvar is fine: {fine:?}"
        );

        for bad in [
            "<bvar/>",
            "<bvar></bvar>",
            "<bvar><ci>x</ci><ci>x</ci></bvar>",
            "<bvar><ci>x</ci><cn>2</cn></bvar>",
            "<bvar><apply><ci>x</ci></apply></bvar>",
        ] {
            let breaking = rules_of(&document("2", &body(bad)));
            assert!(
                breaking.iter().any(|it| it == "20308"),
                "{bad}: {breaking:?}"
            );
        }

        // Level 3 Version 1 states no such rule.
        let v1 = rules_of(&document("1", &body("<bvar/>")));
        assert!(
            !v1.iter().any(|it| it == "20308"),
            "Version 1 states no such rule: {v1:?}"
        );
    }

    /// ### Rule 20305
    /// A function body that is an empty `<apply/>` returns no value, and the rule reports it - at
    /// every level and version the crate reads, the suite's seven fail documents included. A body
    /// with an operator is typed by that operator (an empty `<apply/>` nested inside one draws no
    /// report, because the operator still fixes the result), and a definition that calls a function
    /// with an empty body is not the one reported: the empty body is the callee's.
    #[test]
    fn a_function_body_returns_a_value() {
        /// A document of the two given versions whose model defines the functions of `definitions`.
        fn doc_with(definitions: &str) -> String {
            format!(
                r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
                     <model id="m">
                       <listOfFunctionDefinitions>{definitions}</listOfFunctionDefinitions>
                       <listOfParameters>
                         <parameter id="p" value="1" constant="true"/>
                       </listOfParameters>
                     </model>
                   </sbml>"#
            )
        }
        let definition = |id: &str, body: &str| {
            format!(
                r#"<functionDefinition id="{id}">
                     <math xmlns="http://www.w3.org/1998/Math/MathML">
                       <lambda><bvar><ci>x</ci></bvar>{body}</lambda>
                     </math>
                   </functionDefinition>"#
            )
        };
        let rules = |doc: &str| {
            Sbml::read_str(doc)
                .expect("The test document is well-formed XML.")
                .validate()
                .expect("Validation cannot be cancelled here.")
                .into_iter()
                .map(|issue| issue.rule().to_string())
                .collect::<Vec<String>>()
        };

        // The empty body: reported, once.
        let empty = doc_with(&definition("f", "<apply/>"));
        let reported = rules(&empty);
        assert_eq!(
            reported.iter().filter(|it| *it == "20305").count(),
            1,
            "the empty body is the report: {reported:?}"
        );

        // A body with an operator is typed by it: `plus(x)` is numeric, and an empty `<apply/>`
        // nested inside it draws no report (the operator fixes the result type).
        let nested = doc_with(&definition("f", "<apply><plus/><ci>x</ci><apply/></apply>"));
        let reported = rules(&nested);
        assert!(
            !reported.iter().any(|it| it == "20305"),
            "the operator types the body: {reported:?}"
        );

        // A well-formed body is clean.
        let fine = doc_with(&definition(
            "f",
            "<apply><power/><ci>x</ci><cn>3</cn></apply>",
        ));
        let reported = rules(&fine);
        assert!(
            !reported.iter().any(|it| it == "20305"),
            "the power body is numeric: {reported:?}"
        );

        // A definition that calls a function with an empty body is not the one reported.
        let chain = doc_with(&format!(
            "{}{}",
            definition("inner", "<apply/>"),
            definition("outer", "<apply><ci>inner</ci><ci>x</ci></apply>")
        ));
        let reported = rules(&chain);
        assert_eq!(
            reported.iter().filter(|it| *it == "20305").count(),
            1,
            "only the empty body is reported: {reported:?}"
        );
    }
}

/// The Level 2 documents of the forward-reference rule (20302): stated by Versions 2 and 3, by
/// the Version 1 prose ("the function is only available for use in other MathML elements that
/// follow the FunctionDefinition structure"), and withdrawn by the Version 4 and 5 texts.
#[cfg(test)]
mod forward_reference_tests {
    use crate::Sbml;

    /// The specification rules `document` reports, without the library's own diagnostics (the
    /// Level 2 documents carry the `partially-checked-level` lint).
    fn spec_rules(document: &str) -> Vec<String> {
        let sbml = Sbml::read_str(document).expect("the test document is well-formed XML");
        sbml.validate()
            .expect("validation runs")
            .iter()
            .map(|issue| issue.rule().to_string())
            .filter(|id| {
                crate::validation::RuleSet::CORE
                    .get(id)
                    .map(|rule| rule.kind != crate::validation::RuleKind::LibraryLint)
                    .unwrap_or(true)
            })
            .collect()
    }

    /// A Level 2 document of the given version whose model body is `body`.
    fn l2(version: &str, body: &str) -> String {
        let namespace = if version == "1" {
            "http://www.sbml.org/sbml/level2".to_string()
        } else {
            format!("http://www.sbml.org/sbml/level2/version{version}")
        };
        format!(
            r#"<sbml xmlns="{namespace}" level="2" version="{version}"><model>{body}</model></sbml>"#
        )
    }

    const MATH: &str = r#"http://www.w3.org/1998/Math/MathML"#;

    /// One function definition whose lambda binds `x` and applies `operator` to `x`.
    fn function_with(operator: &str) -> String {
        format!(
            r#"<listOfFunctionDefinitions>
                 <functionDefinition id="pow">
                   <math xmlns="{MATH}">
                     <lambda><bvar><ci>x</ci></bvar>
                       <apply><ci>{operator}</ci><ci>x</ci></apply>
                     </lambda>
                   </math>
                 </functionDefinition>
               </listOfFunctionDefinitions>"#
        )
    }

    /// Rule 20302: a forward or dangling reference in the operator position.
    #[test]
    fn the_forward_reference_is_reported() {
        for version in ["1", "2", "3"] {
            // The suite's shape: the operator names a function the model does not define.
            let dangling = l2(version, &function_with("add"));
            assert_eq!(
                spec_rules(&dangling),
                vec!["20302".to_string()],
                "L2V{version}: the dangling operator reports only 20302"
            );
            // A forward reference: `add` is defined, but after `pow`.
            let forward = l2(
                version,
                &format!(
                    "<listOfFunctionDefinitions>\
                       <functionDefinition id=\"pow\"><math xmlns=\"{MATH}\"><lambda>\
                         <bvar><ci>x</ci></bvar><apply><ci>add</ci><ci>x</ci></apply>\
                       </lambda></math></functionDefinition>\
                       <functionDefinition id=\"add\"><math xmlns=\"{MATH}\"><lambda>\
                         <bvar><ci>x</ci></bvar><ci>x</ci>\
                       </lambda></math></functionDefinition>\
                     </listOfFunctionDefinitions>"
                ),
            );
            assert_eq!(
                spec_rules(&forward),
                vec!["20302".to_string()],
                "L2V{version}: the forward reference reports only 20302"
            );
            // A self-reference: the function's own identifier inside its own lambda is rule
            // 20303's document (the suite's `20303-fail-01-*` documents state it so), and this
            // check stays silent on it.
            let self_reference = l2(version, &function_with("pow"));
            let rules = spec_rules(&self_reference);
            assert!(
                rules.contains(&"20303".to_string()) && !rules.contains(&"20302".to_string()),
                "L2V{version}: the self-reference is 20303's document: {rules:?}"
            );
        }
        // A backward reference is legal: `add` before `pow`.
        for version in ["1", "2", "3", "4", "5"] {
            let backward = l2(
                version,
                &format!(
                    "<listOfFunctionDefinitions>\
                       <functionDefinition id=\"add\"><math xmlns=\"{MATH}\"><lambda>\
                         <bvar><ci>x</ci></bvar><ci>x</ci>\
                       </lambda></math></functionDefinition>\
                       <functionDefinition id=\"pow\"><math xmlns=\"{MATH}\"><lambda>\
                         <bvar><ci>x</ci></bvar><apply><ci>add</ci><ci>x</ci></apply>\
                       </lambda></math></functionDefinition>\
                     </listOfFunctionDefinitions>"
                ),
            );
            assert_eq!(
                spec_rules(&backward),
                Vec::<String>::new(),
                "L2V{version}: the backward reference is silent"
            );
        }
        // The suite's `fail-01-05` shape: the bound variable in the operator position stays
        // silent, the dangling operator of the nested apply reports - one report in total.
        for version in ["1", "2", "3"] {
            let nested = l2(
                version,
                &format!(
                    r#"<listOfFunctionDefinitions>
                         <functionDefinition id="pow">
                           <math xmlns="{MATH}">
                             <lambda><bvar><ci>x</ci></bvar>
                               <apply><ci>x</ci><apply><ci>add</ci><ci>x</ci></apply></apply>
                             </lambda>
                           </math>
                         </functionDefinition>
                       </listOfFunctionDefinitions>"#
                ),
            );
            assert_eq!(
                spec_rules(&nested),
                vec!["20302".to_string()],
                "L2V{version}: only the dangling operator reports"
            );
            // The bound variable alone in the operator position: silent.
            let bound_only = l2(
                version,
                &format!(
                    r#"<listOfFunctionDefinitions>
                         <functionDefinition id="pow">
                           <math xmlns="{MATH}">
                             <lambda><bvar><ci>x</ci></bvar><apply><ci>x</ci><ci>x</ci></apply></lambda>
                           </math>
                         </functionDefinition>
                       </listOfFunctionDefinitions>"#
                ),
            );
            assert_eq!(
                spec_rules(&bound_only),
                Vec::<String>::new(),
                "L2V{version}: the bound variable in the operator position is silent"
            );
        }
        // Versions 4 and 5 state "Rule does not apply": silent.
        for version in ["4", "5"] {
            let withdrawn = l2(version, &function_with("add"));
            let rules = spec_rules(&withdrawn);
            assert!(
                !rules.contains(&"20302".to_string()),
                "L2V{version}: the rule does not apply: {rules:?}"
            );
        }
        // Level 3 states no rule of this number: silent.
        let level_3 = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1">
  <model>
    <listOfFunctionDefinitions>
      <functionDefinition id="pow">
        <math xmlns="http://www.w3.org/1998/Math/MathML">
          <lambda><bvar><ci>x</ci></bvar><apply><ci>add</ci><ci>x</ci></apply></lambda>
        </math>
      </functionDefinition>
    </listOfFunctionDefinitions>
  </model>
</sbml>"#;
        let rules = spec_rules(level_3);
        assert!(
            !rules.contains(&"20302".to_string()),
            "Level 3 states no 20302: {rules:?}"
        );
    }
}
