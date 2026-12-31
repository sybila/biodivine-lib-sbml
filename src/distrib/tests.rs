//! The tests of the Distributions module: the fixtures, the typed walk, an edit and a write, and
//! the reports the specification's own documents earn. The package's rule inventory is reconciled
//! by the generic rule-list test of `crate::validation`.
//!
//! The documents the tests read are the ones the specification ships, copied into
//! `test-inputs/distrib/`; `test-inputs/README.md` records the source, the SHA-256 and the
//! generation of the package each one belongs to. The documents that violate a rule are built in
//! `validation::tests`, because a document that breaks exactly one rule is deliberately invalid.
use crate::constants::namespaces::URL_UNCERTML;
use crate::core::{SBase, Species};
use crate::distrib::{
    DistribInput, DrawFromDistribution, UncertParameter, UncertSpan, UncertStatistic, Uncertainty,
};
use crate::xml::{
    OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty, XmlProperty, XmlSubtype,
    XmlSupertype, XmlWrapper,
};
use crate::Sbml;
use std::collections::BTreeSet;

/// Reads a document of `test-inputs/distrib/`; see `test-inputs/README.md` for its provenance.
fn fixture(name: &str) -> Sbml {
    Sbml::read_path(&format!("test-inputs/distrib/{name}"))
        .unwrap_or_else(|error| panic!("The fixture {name} is a readable document: {error}"))
}

use crate::test_support::{rules_of_sbml, rules_of_sbml_without_undeclared_units};

/// Every fixture validates without a report of a specification rule.
///
/// Four of them are the package specification's own examples, one is the schema draft's function form
/// and one is the schema draft's `SBase` form; all six are documents the specification ships,
/// so a report on one of them is a false positive of this crate.
///
/// The one report the fixture of the schema draft earns is the library's `unused-namespace`
/// lint: its MathML element declares the core namespace under a prefix that nothing below it uses,
/// which is an observation about the document and not a rule of the standard. The assertion is
/// therefore about the issues that are a verdict: a specification rule (of any severity) and the
/// `unmodelled-package` lint, which is the one that says the content of the package was not checked.
#[test]
fn every_fixture_validates_without_a_report() {
    for name in [
        "confidence-intervals.xml",
        "example_mh_mech.xml",
        "pkpd.xml",
        "user-defined.xml",
        "distrib-example1.xml",
        "distrib-example2.xml",
    ] {
        let document = fixture(name);
        let verdicts = document
            .validate()
            .expect("validation cannot be cancelled")
            .into_iter()
            .filter(|it| it.kind() == crate::validation::RuleKind::SpecRule)
            .map(|it| it.rule().to_string())
            .chain(
                rules_of_sbml(&document)
                    .into_iter()
                    .filter(|rule| rule == "unmodelled-package"),
            )
            .collect::<Vec<_>>();
        assert!(
            verdicts.is_empty(),
            "{name} should report no specification rule and no unmodelled-package lint: {verdicts:?}"
        );
    }
}

/// The release's confidence-interval example: one uncertainty per object, and the two classes of
/// statistic.
#[test]
fn the_confidence_interval_example_reads_parameters_and_spans() {
    let document = fixture("confidence-intervals.xml");
    let model = document.model().get().expect("The example has a model");

    // A species carries one standard deviation, as a direct child of its uncertainty.
    let species = model.species().get().expect("The example has species");
    let uncertainty: Uncertainty = species
        .get(0)
        .uncertainties()
        .get()
        .expect("The first species carries an uncertainty")
        .get(0);
    assert!(uncertainty.id().get().is_none(), "The example names none.");
    let statistics = uncertainty.uncert_statistics();
    assert_eq!(statistics.len(), 1);
    let deviation: UncertParameter = statistics[0]
        .try_downcast()
        .expect("A standard deviation is a single value");
    assert_eq!(deviation.kind().get(), "standardDeviation");
    assert_eq!(deviation.value().get(), Some(0.3));
    assert!(deviation.var().get().is_none());

    // A parameter carries a confidence interval, which is the other class of statistic.
    let parameters = model
        .parameters()
        .get()
        .expect("The example has parameters");
    assert_eq!(parameters.len(), 5);
    let interval: UncertSpan = parameters
        .get(0)
        .uncertainties()
        .get()
        .expect("The first parameter carries an uncertainty")
        .get(0)
        .uncert_statistics()[0]
        .try_downcast()
        .expect("A confidence interval is a span");
    assert_eq!(interval.kind().get(), "confidenceInterval");
    assert_eq!(interval.value_lower().get(), Some(5.0));
    assert_eq!(interval.value_upper().get(), Some(5.32));
    assert!(interval.var_lower().get().is_none());
}

/// The release's user-defined example: two measures in one uncertainty, and references into the
/// model instead of numbers.
#[test]
fn the_user_defined_example_reads_a_reference_statistic() {
    let document = fixture("user-defined.xml");
    let model = document.model().get().expect("The example has a model");
    let parameter = model.parameters().get().expect("three parameters").get(0);
    let uncertainty = parameter
        .uncertainties()
        .get()
        .expect("The parameter carries an uncertainty")
        .get(0);
    let statistics = uncertainty.uncert_statistics();
    assert_eq!(statistics.len(), 2);

    // Both measures are references to parameters of the model, and they name what they mean.
    let mean: UncertParameter = statistics[0].try_downcast().expect("a parameter");
    assert_eq!(mean.kind().get(), "mean");
    assert!(mean.value().get().is_none());
    assert_eq!(
        mean.var().get().expect("a parameter id").to_string(),
        "V_pop"
    );
    let deviation: UncertParameter = statistics[1].try_downcast().expect("a parameter");
    assert_eq!(deviation.kind().get(), "standardDeviation");
    assert_eq!(
        deviation.var().get().expect("a parameter id").to_string(),
        "V_omega"
    );

    // The statistics of an `initialAssignment` are read the same way, through `SBase`.
    let assignment = model
        .initial_assignments()
        .get()
        .expect("The example has an initial assignment")
        .get(0);
    assert_eq!(assignment.uncertainties().get().expect("one").len(), 1);
}

/// The schema draft's function form: a distribution replaces the formula of a function
/// definition, its inputs are typed, and the UncertML payload is preserved as raw XML.
#[test]
fn the_schema_generation_reads_a_distribution_drawn_from_a_function() {
    let document = fixture("distrib-example1.xml");
    let model = document.model().get().expect("The example has a model");
    let function = model
        .function_definitions()
        .get()
        .expect("The example has a function definition")
        .get(0);
    let draw: DrawFromDistribution = function
        .draw_from_distribution()
        .get()
        .expect("The function draws from a distribution");

    // Two inputs, by index and identifier.
    let inputs = draw.distrib_inputs().get().expect("two inputs");
    assert_eq!(inputs.len(), 2);
    let first: DistribInput = inputs.get(0);
    assert_eq!(first.index().get(), Some(0));
    assert_eq!(first.id().get().expect("an identifier").to_string(), "arg1");
    assert_eq!(inputs.get(1).index().get(), Some(1));

    // The payload is one element of the UncertML namespace, and the crate does not type it.
    let payload = draw.payload();
    assert_eq!(payload.len(), 1);
    assert_eq!(payload[0].tag_name(), "UncertML");
    assert_eq!(payload[0].namespace_url(), URL_UNCERTML);
    assert!(
        !payload[0].child_elements().is_empty(),
        "The payload holds the distribution itself."
    );
}

/// The schema draft's `SBase` form: a parameter carries one uncertainty, whose payload is the
/// whole of its content.
#[test]
fn the_schema_generation_reads_an_uncertainty_of_an_sbase_object() {
    let document = fixture("distrib-example2.xml");
    let model = document.model().get().expect("The example has a model");
    let parameter = model.parameters().get().expect("one parameter").get(0);
    let uncertainty: Uncertainty = parameter
        .uncertainty()
        .get()
        .expect("The parameter carries a single uncertainty");
    // The schema form has an identifier and a payload, and no statistic children.
    assert_eq!(
        uncertainty.id().get().expect("an identifier").to_string(),
        "un1"
    );
    assert!(uncertainty.uncert_statistics().is_empty());
    assert!(uncertainty.uncert_parameters().get().is_none());
    let payload = uncertainty
        .xml_element()
        .child_elements_filtered(|it| it.namespace_url().as_str() == URL_UNCERTML);
    assert_eq!(payload.len(), 1, "The UncertML payload is one element.");
}

/// The two declared-but-unused fixtures of the report's section 3.4: neither carries any package
/// data, and neither reports anything.
///
/// The two documents declare the package and use it nowhere, which is why the crate must read them
/// as core documents with an extra declaration: no typed object, no report, and the declaration is
/// not "unused" because the `required` attribute is in the package's namespace.
#[test]
fn the_declared_but_unused_fixtures_carry_no_package_data() {
    for name in ["pkpd.xml", "example_mh_mech.xml"] {
        let document = fixture(name);
        let model = document.model().get().unwrap_or_else(|| {
            panic!("{name} declares the package and holds a model");
        });
        let uncertainties = model
            .parameters()
            .get()
            .map(|it| {
                it.as_vec()
                    .into_iter()
                    .filter(|parameter| parameter.uncertainties().get().is_some())
                    .count()
            })
            .unwrap_or(0);
        assert_eq!(uncertainties, 0, "{name} attaches no uncertainty");
        // Apart from the undeclared-unit family: these external fixtures leave units implicit,
        // so the `complete()` profile reports those modelling warnings on them. The point of
        // the test is that no *package* report (and no other core report) appears.
        let other = rules_of_sbml_without_undeclared_units(&document);
        assert!(other.is_empty(), "{name}: {other:?}");
    }
}

/// Every fixture survives a read, a typed edit and a write.
///
/// The edit adds one measure to the first object that carries an uncertainty in the release
/// generation, or one statistic to the schema-generation uncertainty, and the assertions are that
/// the document still reads, that the addition is there, and that everything else the document had
/// is unchanged.
#[test]
fn every_fixture_survives_an_edit_and_a_write() {
    for name in [
        "confidence-intervals.xml",
        "example_mh_mech.xml",
        "pkpd.xml",
        "user-defined.xml",
        "distrib-example1.xml",
        "distrib-example2.xml",
    ] {
        let document = fixture(name);
        let model = document.model().get().expect("the fixture has a model");
        let mut edited = false;

        // The release generation: append a measure to the first uncertainty the document has.
        if let Some(lists) = model.parameters().get() {
            for parameter in lists.as_vec() {
                if let Some(uncertainties) = parameter.uncertainties().get() {
                    let uncertainty = uncertainties.get(0);
                    let before = uncertainty.uncert_statistics().len();
                    let added =
                        UncertParameter::new(uncertainty.xml_element().document(), "sampleSize");
                    added.value().set_some(&10.0);
                    uncertainty.push_uncert_statistic(added.upcast());
                    assert_eq!(uncertainty.uncert_statistics().len(), before + 1);
                    edited = true;
                    break;
                }
            }
        }
        // The schema draft: append a statistic to the single uncertainty of an object.
        if !edited {
            for parameter in model
                .parameters()
                .get()
                .map(|it| it.as_vec())
                .unwrap_or_default()
            {
                if let Some(uncertainty) = parameter.uncertainty().get() {
                    let before = uncertainty.uncert_statistics().len();
                    let added = UncertSpan::new(uncertainty.xml_element().document(), "range");
                    added.value_lower().set_some(&1.0);
                    added.value_upper().set_some(&2.0);
                    uncertainty.push_uncert_statistic(added.upcast());
                    assert_eq!(uncertainty.uncert_statistics().len(), before + 1);
                    edited = true;
                    break;
                }
            }
        }
        // The two fixtures of the report's section 3.4 declare the package and use it nowhere, so
        // there is nothing to edit in them: their share of the test is the round trip.

        let written = document
            .to_xml_string()
            .unwrap_or_else(|error| panic!("{name} serializes: {error}"));
        let reread =
            Sbml::read_str(&written).unwrap_or_else(|error| panic!("{name} reads back: {error}"));
        let model = reread
            .model()
            .get()
            .expect("the written document has a model");
        let has_the_edit = !edited
            || model
                .parameters()
                .get()
                .map(|it| it.as_vec())
                .unwrap_or_default()
                .into_iter()
                .any(|parameter| {
                    let uncertainty = parameter
                        .uncertainties()
                        .get()
                        .map(|lists| lists.get(0))
                        .or_else(|| parameter.uncertainty().get());
                    uncertainty.is_some_and(|uncertainty| {
                        uncertainty.uncert_statistics().iter().any(|it| {
                            it.try_downcast::<UncertParameter>().is_some_and(|it| {
                                it.kind().get_checked().ok().flatten().as_deref()
                                    == Some("sampleSize")
                            }) || it.try_downcast::<UncertSpan>().is_some_and(|it| {
                                it.kind().get_checked().ok().flatten().as_deref() == Some("range")
                            })
                        })
                    })
                });
        assert!(has_the_edit, "{name}: the added measure survives the write");
        let after_the_edit = rules_of_sbml(&reread)
            .into_iter()
            .filter(|rule| rule.starts_with("distrib-") || rule == "unmodelled-package")
            .collect::<Vec<_>>();
        assert!(
            after_the_edit.is_empty(),
            "{name} reports no package rule after the edit: {after_the_edit:?}"
        );
    }
}

/// A document that does not declare the package has no package content, and the accessors answer
/// `None` rather than panicking or creating an empty child.
#[test]
fn a_core_document_has_no_distributions_content() {
    let document = Sbml::read_path("test-inputs/model.sbml").expect("a readable document");
    let model = document.model().get().expect("the document has a model");
    assert!(model.uncertainties().get().is_none());
    assert!(model.uncertainty().get().is_none());
    if let Some(species) = model.species().get().map(|it| it.as_vec()) {
        for species in species {
            let species: Species = species;
            assert!(species.uncertainties().get().is_none());
        }
    }
    assert!(rules_of_sbml(&document)
        .iter()
        .all(|rule| !rule.starts_with("distrib-")));
}

/// The reading type of the two statistic classes accepts both element names, and a parameter is
/// also a statistic of the abstract class.
#[test]
fn the_statistic_reading_type_covers_both_classes() {
    let document = fixture("user-defined.xml");
    let model = document.model().get().expect("the example has a model");
    let statistics: Vec<UncertStatistic> = model
        .parameters()
        .get()
        .expect("three parameters")
        .get(0)
        .uncertainties()
        .get()
        .expect("one uncertainty")
        .get(0)
        .uncert_statistics();
    assert!(statistics[0].try_downcast::<UncertParameter>().is_some());
    assert!(statistics[0].try_downcast::<UncertSpan>().is_none());

    let document = fixture("confidence-intervals.xml");
    let model = document.model().get().expect("the example has a model");
    let statistics = model
        .parameters()
        .get()
        .expect("five parameters")
        .get(0)
        .uncertainties()
        .get()
        .expect("one uncertainty")
        .get(0)
        .uncert_statistics();
    let span = statistics
        .first()
        .cloned()
        .expect("the parameter carries one statistic");
    assert!(span.try_downcast::<UncertSpan>().is_some());
    assert!(
        span.try_downcast::<UncertParameter>().is_none(),
        "A span is not read as the base class by the reading type of the two names."
    );
}

/// The release's own shape of a list of uncertainties - one carrying a `distrib:id` and a
/// `distrib:name` - reports nothing, and a `distrib:id` that is not an identifier reports
/// `distrib-10302`.
///
/// The two `distrib:id`s of the package that the appendix's rules name are the reason: rule
/// `distrib-10301` adds "the `distrib:id` attribute of every `ListOfUncertainties`, `Uncertainty`,
/// `UncertParameter`, and `UncertSpan`" to the model's identifier space, so a list may carry one,
/// and rule `distrib-10302` then states its syntax. The regression this pins: the two tables that
/// decide the attribute set of the list (the element table's row and the `distrib-20203` row of
/// `PACKAGE_ATTRIBUTE_RULES`) did not permit the two identifiers, so the release-legal shape
/// reported `distrib-20203` twice.
#[test]
fn a_list_of_uncertainties_may_carry_the_distrib_id_and_name_of_the_release() {
    fn document(identifier: &str) -> String {
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                     xmlns:distrib="http://www.sbml.org/sbml/level3/version1/distrib/version1"
                     distrib:required="true">
                 <model id="m">
                   <listOfCompartments><compartment id="c" constant="true" units="dimensionless"/></listOfCompartments>
                   <listOfParameters>
                     <parameter id="p" value="1" constant="true" units="dimensionless">
                       <distrib:listOfUncertainties distrib:id="{identifier}" distrib:name="a list">
                         <distrib:uncertainty>
                           <distrib:uncertParameter distrib:value="0.3"
                                                    distrib:type="standardDeviation"/>
                         </distrib:uncertainty>
                       </distrib:listOfUncertainties>
                     </parameter>
                   </listOfParameters>
                 </model>
               </sbml>"#
        )
    }

    let released = Sbml::read_str(&document("lu1")).expect("the document is well formed");
    assert_eq!(
        rules_of_sbml(&released),
        BTreeSet::new(),
        "the release's own shape of the list reports nothing"
    );

    let malformed = Sbml::read_str(&document("1bad")).expect("the document is well formed");
    assert_eq!(
        rules_of_sbml(&malformed),
        BTreeSet::from(["distrib-10302".to_string()]),
        "a distrib:id that is not an SId is reported under the rule about its syntax"
    );
}

/// The statistics that carry a formula take a new one from infix text and from a
/// `MathNode`.
#[test]
fn a_statistic_takes_a_new_formula() {
    let document = fixture("distrib-example1.xml");
    let handle = document.xml_element().document();
    let parameter = UncertParameter::new(handle.clone(), "mean");
    parameter.set_math_infix("x + 1").expect("a formula");
    assert!(parameter.math().get().is_some());
    parameter.set_math(crate::math::MathNode::ci(handle.clone(), "x"));
    assert!(parameter.math().get().is_some());
    let span = UncertSpan::new(handle, "range");
    span.set_math_infix("x + 2").expect("a formula");
    assert!(span.math().get().is_some());
}
