//! The firing tests of the Distributions rules.
//!
//! Every rule this crate reports under its own id has a document that violates it here, and the
//! tests answer three questions about each one: the report carries the id the specification gives
//! the rule, it carries it once, and no other rule of the package reports on the same document. The
//! negative case is the last test of the file: documents that the package's own examples write, and
//! the shapes each rule permits, report nothing.
//!
//! The documents are built in the tests rather than read from `test-inputs/`, because a document
//! that violates exactly one rule is deliberately invalid and there is nothing to copy. The
//! documents that *are* valid are the ones in `test-inputs/distrib/`, and `crate::distrib::tests`
//! reads them.
use crate::{Sbml, SbmlIssue};

/// The core namespace of the documents the tests build.
const CORE: &str = "http://www.sbml.org/sbml/level3/version1/core";
/// The namespace of the package, as the documents declare it.
const DISTRIB: &str = "http://www.sbml.org/sbml/level3/version1/distrib/version1";
/// The prefix the documents use for the package's symbols.
const SYMBOL: &str = "http://www.sbml.org/sbml/symbols/distrib";

/// A document that declares the package with `required="true"` and holds `body` in its model.
fn document(body: &str) -> String {
    format!(
        r#"<sbml xmlns="{CORE}" level="3" version="1"
                xmlns:distrib="{DISTRIB}" distrib:required="true">
             <model id="m">
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <listOfSpecies>
                 <species id="sp" compartment="c" initialAmount="1" hasOnlySubstanceUnits="false"
                          boundaryCondition="false" constant="false"/>
               </listOfSpecies>
               {body}
             </model>
           </sbml>"#
    )
}

/// A document with `declarations` on the root instead of the package declaration.
fn document_with_root(declarations: &str, body: &str) -> String {
    format!(
        r#"<sbml xmlns="{CORE}" level="3" version="1" {declarations}>
             <model id="m">
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               {body}
             </model>
           </sbml>"#
    )
}

/// One uncertainty attached to the parameter `p`, holding `statistics` as its direct children.
fn uncertainty(statistics: &str) -> String {
    format!(
        r#"<listOfParameters><parameter id="p" value="1" constant="true">
             <distrib:listOfUncertainties>
               <distrib:uncertainty>{statistics}</distrib:uncertainty>
             </distrib:listOfUncertainties>
           </parameter></listOfParameters>"#
    )
}

/// The issues of a document.
fn issues_of(text: &str) -> Vec<SbmlIssue> {
    Sbml::read_str(text)
        .expect("The test document is well-formed XML.")
        .validate()
        .expect("Validation cannot be cancelled here.")
}

/// The ids of the package's rules that the document reports, in report order.
fn distrib_rules_of(text: &str) -> Vec<String> {
    issues_of(text)
        .into_iter()
        .filter(|it| it.rule().starts_with("distrib-"))
        .map(|it| it.rule().to_string())
        .collect()
}

/// Asserts that the document reports `rule`, once, and no other rule of the package.
fn assert_fires(rule: &str, text: &str) {
    let reported = distrib_rules_of(text);
    assert_eq!(
        reported,
        vec![rule.to_string()],
        "The document should report {rule} and nothing else of the package."
    );
}

/// A math body whose `apply` calls a distribution symbol with `arguments` arguments.
fn symbol_call(url: &str, arguments: &[&str]) -> String {
    let arguments = arguments
        .iter()
        .map(|it| format!("<ci>{it}</ci>"))
        .collect::<String>();
    format!(
        r#"<listOfInitialAssignments><initialAssignment symbol="p">
             <math xmlns="http://www.w3.org/1998/Math/MathML">
               <apply><csymbol encoding="text" definitionURL="{url}">d</csymbol>{arguments}</apply>
             </math>
           </initialAssignment></listOfInitialAssignments>"#
    )
}

// ------------------------------------------------------------------------------------------
// The MathML arity rules
// ------------------------------------------------------------------------------------------

#[test]
fn distrib_10250_reports_a_normal_distribution_with_one_argument() {
    let text = document(&symbol_call(&format!("{SYMBOL}/normal"), &["p"]));
    assert_fires("distrib-10250", &text);
}

#[test]
fn distrib_10251_reports_a_uniform_distribution_with_one_argument() {
    let text = document(&symbol_call(&format!("{SYMBOL}/uniform"), &["p"]));
    assert_fires("distrib-10251", &text);
}

#[test]
fn distrib_10252_reports_a_bernoulli_distribution_with_two_arguments() {
    let text = document(&symbol_call(&format!("{SYMBOL}/bernoulli"), &["p", "p"]));
    assert_fires("distrib-10252", &text);
}

#[test]
fn distrib_10253_reports_a_cauchy_distribution_with_three_arguments() {
    let text = document(&symbol_call(&format!("{SYMBOL}/cauchy"), &["p", "p", "p"]));
    assert_fires("distrib-10253", &text);
}

#[test]
fn distrib_10254_reports_a_poisson_distribution_with_two_arguments() {
    let text = document(&symbol_call(&format!("{SYMBOL}/poisson"), &["p", "p"]));
    assert_fires("distrib-10254", &text);
}

/// Every permitted arity of every symbol is accepted, and the one count each rule forbids is
/// reported: the rules partition the symbols into five groups, and the table of the pass is that
/// partition.
#[test]
fn every_permitted_arity_is_accepted_and_the_forbidden_ones_are_not() {
    let cases: &[(&str, &[usize], usize)] = &[
        ("normal", &[2, 4], 3),
        ("binomial", &[2, 4], 1),
        ("gamma", &[2, 4], 3),
        ("lognormal", &[2, 4], 3),
        ("uniform", &[2], 1),
        ("bernoulli", &[1], 2),
        ("cauchy", &[1, 2, 4], 3),
        ("laplace", &[1, 2, 4], 3),
        ("chisquare", &[1, 3], 2),
        ("exponential", &[1, 3], 2),
        ("poisson", &[1, 3], 2),
        ("rayleigh", &[1, 3], 4),
    ];
    for (symbol, permitted, forbidden) in cases {
        let url = format!("{SYMBOL}/{symbol}");
        for count in *permitted {
            let arguments = vec!["p"; *count];
            let text = document(&symbol_call(&url, &arguments));
            assert!(
                distrib_rules_of(&text).is_empty(),
                "<{symbol}> with {count} argument(s) is permitted"
            );
        }
        let arguments = vec!["p"; *forbidden];
        let text = document(&symbol_call(&url, &arguments));
        assert_eq!(
            distrib_rules_of(&text).len(),
            1,
            "<{symbol}> with {forbidden} argument(s) should be reported"
        );
    }
}

// ------------------------------------------------------------------------------------------
// The identifier rules
// ------------------------------------------------------------------------------------------

#[test]
fn distrib_10301_reports_a_distrib_id_that_a_core_object_already_uses() {
    // The species of the document has the identifier `sp`.
    let text = document(
        r#"<listOfParameters><parameter id="q" value="1" constant="true">
             <distrib:listOfUncertainties>
               <distrib:uncertainty distrib:id="sp"/>
             </distrib:listOfUncertainties>
           </parameter></listOfParameters>"#,
    );
    assert_fires("distrib-10301", &text);
}

#[test]
fn distrib_10301_reports_two_distrib_objects_with_the_same_identifier() {
    let text = document(
        r#"<listOfParameters><parameter id="q" value="1" constant="true">
             <distrib:listOfUncertainties>
               <distrib:uncertainty distrib:id="u">
                 <distrib:uncertParameter distrib:id="u" distrib:type="mean" distrib:value="1"/>
               </distrib:uncertainty>
             </distrib:listOfUncertainties>
           </parameter></listOfParameters>"#,
    );
    // The uncertainty's identifier is the first, so the parameter's is the one that collides, and a
    // value that collides once is reported once however many objects carry it.
    assert_fires("distrib-10301", &text);
}

#[test]
fn distrib_10302_reports_a_distrib_id_that_is_not_an_identifier() {
    let text = document(
        r#"<listOfParameters><parameter id="q" value="1" constant="true">
             <distrib:listOfUncertainties>
               <distrib:uncertainty distrib:id="1bad"/>
             </distrib:listOfUncertainties>
           </parameter></listOfParameters>"#,
    );
    assert_fires("distrib-10302", &text);
}

/// Rule `distrib-10302` is about the attribute, not about one class, so the `distrib:id` of the
/// list of uncertainties and of the draft's `distribInput` are checked as well - with
/// `distrib-10301` adding the list's identifier to the model's identifier space, the list is a
/// class the package types.
#[test]
fn distrib_10302_reports_a_distrib_id_of_the_list_of_uncertainties() {
    let text = document(
        r#"<listOfParameters><parameter id="q" value="1" constant="true">
             <distrib:listOfUncertainties distrib:id="1bad">
               <distrib:uncertainty>
                 <distrib:uncertParameter distrib:type="mean" distrib:value="1"/>
               </distrib:uncertainty>
             </distrib:listOfUncertainties>
           </parameter></listOfParameters>"#,
    );
    assert_fires("distrib-10302", &text);
}

/// The draft schema's `distribInput` carries the same attribute in the same identifier space, so its
/// syntax is checked under the same rule.
#[test]
fn distrib_10302_reports_a_distrib_id_of_a_distrib_input() {
    let text = document(
        r#"<listOfFunctionDefinitions><functionDefinition id="f">
             <math xmlns="http://www.w3.org/1998/Math/MathML"><ci> x </ci></math>
             <distrib:drawFromDistribution>
               <distrib:listOfDistribInputs>
                 <distrib:distribInput distrib:id="1bad" distrib:index="0"/>
               </distrib:listOfDistribInputs>
             </distrib:drawFromDistribution>
           </functionDefinition></listOfFunctionDefinitions>"#,
    );
    assert_fires("distrib-10302", &text);
}

// ------------------------------------------------------------------------------------------
// The declaration of the package on the root
// ------------------------------------------------------------------------------------------

#[test]
fn distrib_20101_reports_a_declaration_without_the_required_attribute() {
    let text = document_with_root(
        &format!(r#"xmlns:distrib="{DISTRIB}""#),
        r#"<listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>"#,
    );
    assert_fires("distrib-20101", &text);
}

#[test]
fn distrib_20102_reports_a_required_value_that_is_not_a_boolean() {
    let text = document_with_root(
        &format!(r#"xmlns:distrib="{DISTRIB}" distrib:required="bogus""#),
        "",
    );
    assert_fires("distrib-20102", &text);
}

#[test]
fn distrib_20103_reports_a_required_value_that_is_not_true() {
    // Both false spellings, and a well-formed value that is not `true` is not reported under the
    // data-type rule: the two rules partition the values the way the crate's other packages do.
    for value in ["false", "0"] {
        let text = document_with_root(
            &format!(r#"xmlns:distrib="{DISTRIB}" distrib:required="{value}""#),
            "",
        );
        assert_fires("distrib-20103", &text);
    }
}

// ------------------------------------------------------------------------------------------
// The extended SBase class
// ------------------------------------------------------------------------------------------

#[test]
fn distrib_20201_reports_two_uncertainty_lists_on_one_object() {
    let text = document(
        r#"<listOfParameters><parameter id="q" value="1" constant="true">
             <distrib:listOfUncertainties>
               <distrib:uncertainty>
                 <distrib:uncertParameter distrib:type="mean" distrib:value="1"/>
               </distrib:uncertainty>
             </distrib:listOfUncertainties>
             <distrib:listOfUncertainties>
               <distrib:uncertainty>
                 <distrib:uncertParameter distrib:type="median" distrib:value="2"/>
               </distrib:uncertainty>
             </distrib:listOfUncertainties>
           </parameter></listOfParameters>"#,
    );
    assert_fires("distrib-20201", &text);
}

#[test]
fn distrib_20202_reports_a_statistic_directly_in_the_list_of_uncertainties() {
    let text = document(
        r#"<listOfParameters><parameter id="q" value="1" constant="true">
             <distrib:listOfUncertainties>
               <distrib:uncertParameter distrib:type="mean" distrib:value="1"/>
             </distrib:listOfUncertainties>
           </parameter></listOfParameters>"#,
    );
    assert_fires("distrib-20202", &text);
}

#[test]
fn distrib_20203_reports_an_attribute_the_list_of_uncertainties_does_not_permit() {
    let text = document(
        r#"<listOfParameters><parameter id="q" value="1" constant="true">
             <distrib:listOfUncertainties distrib:type="mean">
               <distrib:uncertainty>
                 <distrib:uncertParameter distrib:type="mean" distrib:value="1"/>
               </distrib:uncertainty>
             </distrib:listOfUncertainties>
           </parameter></listOfParameters>"#,
    );
    assert_fires("distrib-20203", &text);
}

// ------------------------------------------------------------------------------------------
// The UncertParameter class
// ------------------------------------------------------------------------------------------

#[test]
fn distrib_20301_reports_a_core_attribute_the_parameter_does_not_permit() {
    let text = document(&uncertainty(
        r#"<distrib:uncertParameter id="q" distrib:type="mean" distrib:value="1"/>"#,
    ));
    assert_fires("distrib-20301", &text);
}

#[test]
fn distrib_20304_reports_a_distributions_child_the_parameter_does_not_permit() {
    // The other half of the class's content model: rule `distrib-20304` is the sentence that names the
    // Distributions namespace, so a stray element of the package is reported under it.
    let text = document(&uncertainty(
        r#"<distrib:uncertParameter distrib:type="distribution"><distrib:bogus/></distrib:uncertParameter>"#,
    ));
    assert_fires("distrib-20304", &text);
}

#[test]
fn distrib_20302_reports_a_core_child_the_parameter_does_not_permit() {
    let text = document(&uncertainty(
        r#"<distrib:uncertParameter distrib:type="mean" distrib:value="1">
             <listOfCompartments><compartment id="d" constant="true"/></listOfCompartments>
           </distrib:uncertParameter>"#,
    ));
    assert_fires("distrib-20302", &text);
}

#[test]
fn distrib_20303_reports_a_parameter_without_a_type() {
    let text = document(&uncertainty(
        r#"<distrib:uncertParameter distrib:value="1"/>"#,
    ));
    assert_fires("distrib-20303", &text);
}

#[test]
fn distrib_20303_reports_an_attribute_the_parameter_does_not_permit() {
    let text = document(&uncertainty(
        r#"<distrib:uncertParameter distrib:type="mean" distrib:valueLower="1"/>"#,
    ));
    assert_fires("distrib-20303", &text);
}

#[test]
fn distrib_20304_reports_a_second_nested_parameter_list() {
    let text = document(&uncertainty(
        r#"<distrib:uncertParameter distrib:type="distribution" distrib:definitionURL="http://example.org/z">
             <distrib:listOfUncertParameters>
               <distrib:uncertParameter distrib:type="externalParameter" distrib:value="1"/>
             </distrib:listOfUncertParameters>
             <distrib:listOfUncertParameters>
               <distrib:uncertParameter distrib:type="externalParameter" distrib:value="2"/>
             </distrib:listOfUncertParameters>
           </distrib:uncertParameter>"#,
    ));
    assert_fires("distrib-20304", &text);
}

#[test]
fn distrib_20304_reports_two_math_children_of_a_parameter() {
    let text = document(&uncertainty(
        r#"<distrib:uncertParameter distrib:type="distribution">
             <math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math>
             <math xmlns="http://www.w3.org/1998/Math/MathML"><cn>2</cn></math>
           </distrib:uncertParameter>"#,
    ));
    assert_fires("distrib-20304", &text);
}

#[test]
fn distrib_20305_reports_a_type_that_is_not_a_statistic() {
    let text = document(&uncertainty(
        r#"<distrib:uncertParameter distrib:type="median-ish" distrib:value="1"/>"#,
    ));
    assert_fires("distrib-20305", &text);
}

#[test]
fn distrib_20306_reports_a_value_that_is_not_a_number() {
    let text = document(&uncertainty(
        r#"<distrib:uncertParameter distrib:type="mean" distrib:value="one"/>"#,
    ));
    assert_fires("distrib-20306", &text);
}

#[test]
fn distrib_20307_reports_a_reference_that_names_no_object() {
    let text = document(&uncertainty(
        r#"<distrib:uncertParameter distrib:type="mean" distrib:var="missing"/>"#,
    ));
    assert_fires("distrib-20307", &text);
}

#[test]
fn distrib_20308_reports_a_unit_the_model_does_not_define() {
    let text = document(&uncertainty(
        r#"<distrib:uncertParameter distrib:type="mean" distrib:value="1" distrib:units="furlong"/>"#,
    ));
    assert_fires("distrib-20308", &text);
}

#[test]
fn distrib_20310_reports_a_core_child_of_the_nested_parameter_list() {
    let text = document(&uncertainty(
        r#"<distrib:uncertParameter distrib:type="distribution">
             <distrib:listOfUncertParameters>
               <listOfCompartments/>
             </distrib:listOfUncertParameters>
           </distrib:uncertParameter>"#,
    ));
    assert_fires("distrib-20310", &text);
}

#[test]
fn distrib_20311_reports_a_core_attribute_of_the_nested_parameter_list() {
    let text = document(&uncertainty(
        r#"<distrib:uncertParameter distrib:type="distribution">
             <distrib:listOfUncertParameters id="q">
               <distrib:uncertParameter distrib:type="externalParameter" distrib:value="1"/>
             </distrib:listOfUncertParameters>
           </distrib:uncertParameter>"#,
    ));
    assert_fires("distrib-20311", &text);
}

#[test]
fn distrib_20312_reports_an_attribute_the_nested_parameter_list_does_not_permit() {
    let text = document(&uncertainty(
        r#"<distrib:uncertParameter distrib:type="distribution">
             <distrib:listOfUncertParameters distrib:type="mean">
               <distrib:uncertParameter distrib:type="externalParameter" distrib:value="1"/>
             </distrib:listOfUncertParameters>
           </distrib:uncertParameter>"#,
    ));
    assert_fires("distrib-20312", &text);
}

#[test]
fn distrib_20350_reports_a_parameter_with_both_a_value_and_a_reference() {
    let text = document(&uncertainty(
        r#"<distrib:uncertParameter distrib:type="mean" distrib:value="1" distrib:var="p"/>"#,
    ));
    assert_fires("distrib-20350", &text);
}

#[test]
fn distrib_20352_reports_a_single_value_statistic_with_a_definition_url() {
    let text = document(&uncertainty(
        r#"<distrib:uncertParameter distrib:type="mean" distrib:value="1"
                                       distrib:definitionURL="http://example.org/mean"/>"#,
    ));
    assert_fires("distrib-20352", &text);
}

#[test]
fn distrib_20353_reports_a_single_value_statistic_with_a_math_child() {
    let text = document(&uncertainty(
        r#"<distrib:uncertParameter distrib:type="mean" distrib:value="1">
             <math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math>
           </distrib:uncertParameter>"#,
    ));
    assert_fires("distrib-20353", &text);
}

#[test]
fn distrib_20353_reports_a_single_value_statistic_with_a_nested_list() {
    let text = document(&uncertainty(
        r#"<distrib:uncertParameter distrib:type="variance" distrib:value="1">
             <distrib:listOfUncertParameters>
               <distrib:uncertParameter distrib:type="externalParameter" distrib:value="1"/>
             </distrib:listOfUncertParameters>
           </distrib:uncertParameter>"#,
    ));
    assert_fires("distrib-20353", &text);
}

#[test]
fn distrib_20354_reports_a_distribution_with_a_value() {
    let text = document(&uncertainty(
        r#"<distrib:uncertParameter distrib:type="distribution" distrib:value="1"/>"#,
    ));
    assert_fires("distrib-20354", &text);
}

// ------------------------------------------------------------------------------------------
// The Uncertainty class
// ------------------------------------------------------------------------------------------

#[test]
fn distrib_20401_reports_a_core_attribute_the_uncertainty_does_not_permit() {
    let text = document(
        r#"<listOfParameters><parameter id="q" value="1" constant="true">
             <distrib:listOfUncertainties>
               <distrib:uncertainty id="u">
                 <distrib:uncertParameter distrib:type="mean" distrib:value="1"/>
               </distrib:uncertainty>
             </distrib:listOfUncertainties>
           </parameter></listOfParameters>"#,
    );
    assert_fires("distrib-20401", &text);
}

#[test]
fn distrib_20402_reports_a_core_child_the_uncertainty_does_not_permit() {
    let text = document(
        r#"<listOfParameters><parameter id="q" value="1" constant="true">
             <distrib:listOfUncertainties>
               <distrib:uncertainty>
                 <listOfCompartments/>
               </distrib:uncertainty>
             </distrib:listOfUncertainties>
           </parameter></listOfParameters>"#,
    );
    assert_fires("distrib-20402", &text);
}

#[test]
fn distrib_20403_reports_two_nested_parameter_lists_of_an_uncertainty() {
    let text = document(
        r#"<listOfParameters><parameter id="q" value="1" constant="true">
             <distrib:listOfUncertainties>
               <distrib:uncertainty>
                 <distrib:listOfUncertParameters>
                   <distrib:uncertParameter distrib:type="mean" distrib:value="1"/>
                 </distrib:listOfUncertParameters>
                 <distrib:listOfUncertParameters>
                   <distrib:uncertParameter distrib:type="median" distrib:value="2"/>
                 </distrib:listOfUncertParameters>
               </distrib:uncertainty>
             </distrib:listOfUncertainties>
           </parameter></listOfParameters>"#,
    );
    assert_fires("distrib-20403", &text);
}

#[test]
fn distrib_20404_reports_an_attribute_the_uncertainty_does_not_permit() {
    let text = document(
        r#"<listOfParameters><parameter id="q" value="1" constant="true">
             <distrib:listOfUncertainties>
               <distrib:uncertainty distrib:type="mean"/>
             </distrib:listOfUncertainties>
           </parameter></listOfParameters>"#,
    );
    assert_fires("distrib-20404", &text);
}

#[test]
fn distrib_20450_reports_two_parameters_of_the_same_kind() {
    let text = document(
        r#"<listOfParameters><parameter id="q" value="1" constant="true">
             <distrib:listOfUncertainties>
               <distrib:uncertainty>
                 <distrib:uncertParameter distrib:type="mean" distrib:value="1"/>
                 <distrib:uncertParameter distrib:type="mean" distrib:value="2"/>
               </distrib:uncertainty>
             </distrib:listOfUncertainties>
           </parameter></listOfParameters>"#,
    );
    assert_fires("distrib-20450", &text);
}

#[test]
fn distrib_20451_reports_two_spans_of_the_same_kind() {
    let text = document(
        r#"<listOfParameters><parameter id="q" value="1" constant="true">
             <distrib:listOfUncertainties>
               <distrib:uncertainty>
                 <distrib:uncertSpan distrib:type="range" distrib:valueLower="1" distrib:valueUpper="2"/>
                 <distrib:uncertSpan distrib:type="range" distrib:valueLower="3" distrib:valueUpper="4"/>
               </distrib:uncertainty>
             </distrib:listOfUncertainties>
           </parameter></listOfParameters>"#,
    );
    assert_fires("distrib-20451", &text);
}

// ------------------------------------------------------------------------------------------
// The UncertSpan class
// ------------------------------------------------------------------------------------------

/// One span attached to the parameter `p`.
fn span(attributes: &str) -> String {
    document(&format!(
        r#"<listOfParameters><parameter id="q" value="1" constant="true">
             <distrib:listOfUncertainties>
               <distrib:uncertainty>
                 <distrib:uncertSpan {attributes}/>
               </distrib:uncertainty>
             </distrib:listOfUncertainties>
           </parameter></listOfParameters>"#
    ))
}

#[test]
fn distrib_20501_reports_a_core_attribute_the_span_does_not_permit() {
    assert_fires(
        "distrib-20501",
        &span(r#"id="s" distrib:type="range" distrib:valueLower="1" distrib:valueUpper="2""#),
    );
}

#[test]
fn distrib_20502_reports_a_core_child_the_span_does_not_permit() {
    let text = document(
        r#"<listOfParameters><parameter id="q" value="1" constant="true">
             <distrib:listOfUncertainties>
               <distrib:uncertainty>
                 <distrib:uncertSpan distrib:type="range" distrib:valueLower="1"
                                     distrib:valueUpper="2">
                   <listOfCompartments/>
                 </distrib:uncertSpan>
               </distrib:uncertainty>
             </distrib:listOfUncertainties>
           </parameter></listOfParameters>"#,
    );
    assert_fires("distrib-20502", &text);
}

#[test]
fn distrib_20403_reports_a_distributions_child_the_uncertainty_does_not_permit() {
    let text = document(
        r#"<listOfParameters><parameter id="q" value="1" constant="true">
             <distrib:listOfUncertainties>
               <distrib:uncertainty><distrib:bogus/></distrib:uncertainty>
             </distrib:listOfUncertainties>
           </parameter></listOfParameters>"#,
    );
    assert_fires("distrib-20403", &text);
}

#[test]
fn distrib_20503_reports_a_span_without_a_type() {
    assert_fires(
        "distrib-20503",
        &span(r#"distrib:valueLower="1" distrib:valueUpper="2""#),
    );
}

/// No rule of the package states which elements of the package an `UncertSpan` may contain, so a stray
/// one is reported under core rule 10102 rather than under a package rule whose text does not say it.
#[test]
fn a_distributions_child_of_a_span_is_reported_under_the_core_rule() {
    let text = document(
        r#"<listOfParameters><parameter id="q" value="1" constant="true">
             <distrib:listOfUncertainties>
               <distrib:uncertainty>
                 <distrib:uncertSpan distrib:type="externalParameter"><distrib:bogus/></distrib:uncertSpan>
               </distrib:uncertainty>
             </distrib:listOfUncertainties>
           </parameter></listOfParameters>"#,
    );
    let issues = issues_of(&text);
    let reported = issues
        .iter()
        .filter(|it| it.rule() == "10102")
        .filter(|it| it.element().local_name().as_str() == "uncertSpan")
        .count();
    assert_eq!(
        reported,
        1,
        "{:?}",
        issues.iter().map(|it| it.rule()).collect::<Vec<_>>()
    );
    assert!(
        distrib_rules_of(&text).is_empty(),
        "No rule of the package reports it: {:?}",
        distrib_rules_of(&text)
    );
}

/// Rule `distrib-20308` is stated for "an UncertParameter", and an `UncertSpan` carries the attribute
/// by inheritance: the crate checks the value on both classes, which is the one place where a rule of
/// the package is applied to a class its text does not name.
#[test]
fn distrib_20308_reports_a_unit_on_a_span_as_well_as_on_a_parameter() {
    let text =
        span(r#"distrib:type="externalParameter" distrib:valueLower="1" distrib:units="furlong""#);
    assert_fires("distrib-20308", &text);
    let text = document(&uncertainty(
        r#"<distrib:uncertParameter distrib:type="mean" distrib:value="1" distrib:units="furlong"/>"#,
    ));
    assert_fires("distrib-20308", &text);
}

/// The typed `units` of both statistic classes reads as an `SId`, so a value that is not an
/// identifier reads as absent - and rule `distrib-20308`, which reads the attribute itself, still
/// reports it: the typed reading cannot hide a malformed unit from validation.
#[test]
fn a_malformed_unit_reads_as_absent_and_is_still_reported() {
    use crate::core::SBase;
    use crate::distrib::{UncertParameter, UncertSpan, UncertStatistic};
    use crate::xml::{OptionalXmlChild, OptionalXmlProperty, XmlSupertype};

    fn statistic(text: &str) -> UncertStatistic {
        let document = Sbml::read_str(text).expect("The test document is well-formed XML.");
        let model = document.model().get().expect("the document has a model");
        model
            .parameters()
            .get()
            .expect("one parameter")
            .get(0)
            .uncertainties()
            .get()
            .expect("one uncertainty")
            .get(0)
            .uncert_statistics()
            .first()
            .cloned()
            .expect("one statistic")
    }

    let parameter = |units: &str| {
        document(&uncertainty(&format!(
            r#"<distrib:uncertParameter distrib:type="mean" distrib:value="1" distrib:units="{units}"/>"#
        )))
    };
    let well_formed = statistic(&parameter("second"))
        .try_downcast::<UncertParameter>()
        .expect("a parameter");
    assert_eq!(
        well_formed.units().get().map(|it| it.to_string()),
        Some("second".to_string())
    );
    let text = parameter("1 second");
    let malformed = statistic(&text)
        .try_downcast::<UncertParameter>()
        .expect("a parameter");
    assert_eq!(malformed.units().get(), None);
    assert_fires("distrib-20308", &text);

    let text =
        span(r#"distrib:type="externalParameter" distrib:valueLower="1" distrib:units="1 second""#);
    let malformed = statistic(&text)
        .try_downcast::<UncertSpan>()
        .expect("a span");
    assert_eq!(malformed.units().get(), None);
    assert_fires("distrib-20308", &text);
}

#[test]
fn distrib_20503_reports_an_attribute_the_span_does_not_permit() {
    assert_fires(
        "distrib-20503",
        &span(r#"distrib:type="range" distrib:valueLower="1" distrib:index="0""#),
    );
}

#[test]
fn distrib_20504_reports_a_lower_reference_that_names_no_object() {
    assert_fires(
        "distrib-20504",
        &span(r#"distrib:type="range" distrib:varLower="missing" distrib:valueUpper="2""#),
    );
}

#[test]
fn distrib_20505_reports_a_lower_end_that_is_not_a_number() {
    assert_fires(
        "distrib-20505",
        &span(r#"distrib:type="range" distrib:valueLower="one" distrib:valueUpper="2""#),
    );
}

#[test]
fn distrib_20506_reports_an_upper_reference_that_names_no_object() {
    assert_fires(
        "distrib-20506",
        &span(r#"distrib:type="range" distrib:valueLower="1" distrib:varUpper="missing""#),
    );
}

#[test]
fn distrib_20507_reports_an_upper_end_that_is_not_a_number() {
    assert_fires(
        "distrib-20507",
        &span(r#"distrib:type="range" distrib:valueLower="1" distrib:valueUpper="two""#),
    );
}

#[test]
fn distrib_20550_reports_a_span_with_both_lower_ends() {
    assert_fires(
        "distrib-20550",
        &span(r#"distrib:type="externalParameter" distrib:valueLower="1" distrib:varLower="q""#),
    );
}

#[test]
fn distrib_20551_reports_a_span_with_both_upper_ends() {
    assert_fires(
        "distrib-20551",
        &span(r#"distrib:type="externalParameter" distrib:valueUpper="1" distrib:varUpper="q""#),
    );
}

#[test]
fn distrib_20552_reports_a_span_type_that_is_not_a_span() {
    assert_fires(
        "distrib-20552",
        &span(r#"distrib:type="mean" distrib:valueLower="1" distrib:valueUpper="2""#),
    );
}

#[test]
fn distrib_20553_reports_a_span_kind_with_a_definition_url() {
    assert_fires(
        "distrib-20553",
        &span(
            r#"distrib:type="range" distrib:valueLower="1" distrib:valueUpper="2"
                                        distrib:definitionURL="http://example.org/r""#,
        ),
    );
}

#[test]
fn distrib_20554_reports_a_span_kind_with_a_nested_list() {
    let text = document(
        r#"<listOfParameters><parameter id="q" value="1" constant="true">
             <distrib:listOfUncertainties>
               <distrib:uncertainty>
                 <distrib:uncertSpan distrib:type="range" distrib:valueLower="1"
                                     distrib:valueUpper="2">
                   <distrib:listOfUncertParameters>
                     <distrib:uncertParameter distrib:type="externalParameter" distrib:value="1"/>
                   </distrib:listOfUncertParameters>
                 </distrib:uncertSpan>
               </distrib:uncertainty>
             </distrib:listOfUncertainties>
           </parameter></listOfParameters>"#,
    );
    assert_fires("distrib-20554", &text);
}

// ------------------------------------------------------------------------------------------
// The schema draft's classes, which no rule of the release names
// ------------------------------------------------------------------------------------------

/// One function definition whose mathematics is replaced by a draw from a distribution; `content`
/// is the child list of the `<distrib:drawFromDistribution>`.
fn draw(content: &str) -> String {
    format!(
        r#"<listOfFunctionDefinitions><functionDefinition id="f">
             <math xmlns="http://www.w3.org/1998/Math/MathML"><ci> x </ci></math>
             <distrib:drawFromDistribution>{content}</distrib:drawFromDistribution>
           </functionDefinition></listOfFunctionDefinitions>"#
    )
}

/// The schema draft's classes are checked against the schema's own constraints, which no rule of
/// the release's appendix states: the content model (an empty list of inputs, a second draw under
/// one function definition) is reported under core rule `10102`, the same fallback a span's
/// content model uses, and the schema-required `index` of a `distribInput` under the library's
/// `SANITY_CHECK` lint. The draft's `distrib:id` is checked for uniqueness under `distrib-10301`
/// although that rule names the release's classes.
#[test]
fn the_schema_generation_reports_its_constraints_under_the_fallbacks() {
    // A `distribInput` without the `index` the schema requires: the library's lint, no rule.
    let text = document(&draw(
        r#"<distrib:listOfDistribInputs><distrib:distribInput distrib:id="i"/></distrib:listOfDistribInputs>"#,
    ));
    let issues = issues_of(&text);
    assert_eq!(
        issues
            .iter()
            .filter(|it| it.rule() == "SANITY_CHECK")
            .count(),
        1,
        "the schema-required index is the library's lint: {:?}",
        issues.iter().map(|it| it.rule()).collect::<Vec<_>>()
    );
    assert!(
        distrib_rules_of(&text).is_empty(),
        "no rule of the package names the draft's classes"
    );

    // An empty list of inputs: the schema wants one input or more, and the content-model half is
    // core rule 10102, the crate's fallback where no rule states the constraint.
    let text = document(&draw(r#"<distrib:listOfDistribInputs/>"#));
    let issues = issues_of(&text);
    assert_eq!(
        issues.iter().filter(|it| it.rule() == "10102").count(),
        1,
        "the empty list violates the content model: {:?}",
        issues.iter().map(|it| it.rule()).collect::<Vec<_>>()
    );
    assert!(distrib_rules_of(&text).is_empty());

    // A second draw under the same function definition: the unique-child half, same fallback.
    let text = document(
        r#"<listOfFunctionDefinitions><functionDefinition id="f">
             <math xmlns="http://www.w3.org/1998/Math/MathML"><ci> x </ci></math>
             <distrib:drawFromDistribution/>
             <distrib:drawFromDistribution/>
           </functionDefinition></listOfFunctionDefinitions>"#,
    );
    let issues = issues_of(&text);
    assert_eq!(
        issues.iter().filter(|it| it.rule() == "10102").count(),
        1,
        "the second draw violates the content model: {:?}",
        issues.iter().map(|it| it.rule()).collect::<Vec<_>>()
    );
    assert!(distrib_rules_of(&text).is_empty());

    // The draft's `distrib:id` joins the identifier space: a collision with a core identifier is
    // reported under `distrib-10301`, the rule the pass applies to the draft's classes as well.
    let text = document(&draw(
        r#"<distrib:listOfDistribInputs>
             <distrib:distribInput distrib:id="sp" distrib:index="0"/>
           </distrib:listOfDistribInputs>"#,
    ));
    assert_fires("distrib-10301", &text);
}

// ------------------------------------------------------------------------------------------
// The shapes the rules permit
// ------------------------------------------------------------------------------------------

/// Every shape the package's rules allow reports nothing: the table of kinds, the two attribute
/// namespaces of each class, and the two spellings of the statistics of an uncertainty.
#[test]
fn the_permitted_shapes_report_nothing() {
    let permitted = [
        // The ten single-value kinds, each with a value or a reference.
        r#"<distrib:uncertParameter distrib:type="mean" distrib:value="1"/>"#,
        r#"<distrib:uncertParameter distrib:type="median" distrib:var="p"/>"#,
        r#"<distrib:uncertParameter distrib:type="mode" distrib:value="1" distrib:units="litre"/>"#,
        r#"<distrib:uncertParameter distrib:type="variance" distrib:value="1"/>"#,
        r#"<distrib:uncertParameter distrib:type="standardDeviation" distrib:value="1"/>"#,
        r#"<distrib:uncertParameter distrib:type="standardError" distrib:value="1"/>"#,
        r#"<distrib:uncertParameter distrib:type="coefficientOfVariation" distrib:value="1"/>"#,
        r#"<distrib:uncertParameter distrib:type="coeffientOfVariation" distrib:value="1"/>"#,
        r#"<distrib:uncertParameter distrib:type="kurtosis" distrib:value="1"/>"#,
        r#"<distrib:uncertParameter distrib:type="skewness" distrib:value="1"/>"#,
        r#"<distrib:uncertParameter distrib:type="sampleSize" distrib:value="11"/>"#,
        // A distribution with its formula, its URL, and a nested parameter list.
        r#"<distrib:uncertParameter distrib:type="distribution" distrib:definitionURL="http://example.org/z">
             <math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math>
             <distrib:listOfUncertParameters>
               <distrib:uncertParameter distrib:type="externalParameter" distrib:value="1"/>
               <distrib:uncertParameter distrib:type="externalParameter" distrib:value="2"/>
             </distrib:listOfUncertParameters>
           </distrib:uncertParameter>"#,
        // An external parameter span that defines its distribution by a formula and by its own
        // parameters: the two children a span inherits from the parameter class.
        r#"<distrib:uncertSpan distrib:type="externalParameter" distrib:definitionURL="http://example.org/z">
             <math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math>
             <distrib:listOfUncertParameters>
               <distrib:uncertParameter distrib:type="externalParameter" distrib:value="1"/>
             </distrib:listOfUncertParameters>
           </distrib:uncertSpan>"#,
        // An external parameter with both ends, and a span of each of the four kinds.
        r#"<distrib:uncertSpan distrib:type="externalParameter" distrib:valueLower="1" distrib:valueUpper="2"/>"#,
        r#"<distrib:uncertSpan distrib:type="confidenceInterval" distrib:valueLower="1" distrib:valueUpper="2"/>"#,
        r#"<distrib:uncertSpan distrib:type="credibleInterval" distrib:varLower="p" distrib:varUpper="p"/>"#,
        r#"<distrib:uncertSpan distrib:type="interquartileRange" distrib:valueLower="1"/>"#,
        r#"<distrib:uncertSpan distrib:type="range" distrib:valueUpper="2"/>"#,
    ];
    for statistics in permitted {
        let text = document(&uncertainty(statistics));
        assert!(
            distrib_rules_of(&text).is_empty(),
            "The shape should report nothing of the package: {statistics}\n{:?}",
            distrib_rules_of(&text)
        );
    }

    // A document that does not declare the package reports nothing of it, whatever it holds.
    let text = document_with_root("", "");
    assert!(distrib_rules_of(&text).is_empty());
}
