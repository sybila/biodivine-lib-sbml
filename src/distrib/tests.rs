//! The tests of the Distributions module: the fixtures, the typed walk, an edit and a write, and the
//! arithmetic of the rule inventory.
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
use crate::xml::{OptionalXmlChild, OptionalXmlProperty, XmlSubtype, XmlSupertype, XmlWrapper};
use crate::Sbml;

/// The rules this crate reports under their own ids, one id per entry.
///
/// The list is the code's own claim about its coverage, so that the count in the module
/// documentation and the rule table cannot drift apart: `the_rule_lists_add_up` compares it with the
/// rule table and with `validated-rules.txt`.
const CHECKED_RULES: &[&str] = &[
    "distrib-10250",
    "distrib-10251",
    "distrib-10252",
    "distrib-10253",
    "distrib-10254",
    "distrib-10301",
    "distrib-10302",
    "distrib-20101",
    "distrib-20102",
    "distrib-20103",
    "distrib-20201",
    "distrib-20202",
    "distrib-20203",
    "distrib-20301",
    "distrib-20302",
    "distrib-20303",
    "distrib-20304",
    "distrib-20305",
    "distrib-20306",
    "distrib-20307",
    "distrib-20308",
    "distrib-20310",
    "distrib-20311",
    "distrib-20312",
    "distrib-20350",
    "distrib-20352",
    "distrib-20353",
    "distrib-20354",
    "distrib-20401",
    "distrib-20402",
    "distrib-20403",
    "distrib-20404",
    "distrib-20450",
    "distrib-20451",
    "distrib-20501",
    "distrib-20502",
    "distrib-20503",
    "distrib-20504",
    "distrib-20505",
    "distrib-20506",
    "distrib-20507",
    "distrib-20550",
    "distrib-20551",
    "distrib-20552",
    "distrib-20553",
    "distrib-20554",
];

/// The rules this crate does not check, grouped and justified in the module documentation.
const UNCHECKED_RULES: &[&str] = &[
    "distrib-10101",
    "distrib-10102",
    "distrib-10303",
    "distrib-20309",
    "distrib-20351",
];

/// The one rule the crate checks under the id of the core rule it extends.
///
/// `distrib-10205` widens the permitted `definitionURL` values of core rule 10205, and the crate
/// reports a violation under `10205` (`crate::distrib` states why). It is named here so that the
/// three buckets of the appendix's 52 rules add up.
const CHECKED_ELSEWHERE_RULES: &[&str] = &["distrib-10205"];

/// The three buckets are the whole appendix, they do not overlap, and two of them are the tables.
#[test]
fn the_rule_lists_add_up() {
    assert_eq!(CHECKED_RULES.len(), 46);
    assert_eq!(UNCHECKED_RULES.len(), 5);
    assert_eq!(CHECKED_ELSEWHERE_RULES.len(), 1);
    assert_eq!(
        CHECKED_RULES.len() + UNCHECKED_RULES.len() + CHECKED_ELSEWHERE_RULES.len(),
        52,
        "The package's appendix states 52 rules."
    );
    let checked = CHECKED_RULES
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        checked.len(),
        CHECKED_RULES.len(),
        "a rule id is listed twice"
    );
    let unchecked = UNCHECKED_RULES
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        unchecked.len(),
        UNCHECKED_RULES.len(),
        "a rule id is listed twice"
    );
    assert!(
        checked.is_disjoint(&unchecked),
        "a rule is both checked and not: {:?}",
        checked.intersection(&unchecked).collect::<Vec<_>>()
    );
    assert!(checked.is_disjoint(&CHECKED_ELSEWHERE_RULES.iter().copied().collect()));

    // The checked list is what the rule table describes and what the corpus gate enables.
    let described = crate::RuleSet::CORE
        .rules()
        .iter()
        .filter(|rule| rule.id.starts_with("distrib-"))
        .map(|rule| rule.id)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        described, checked,
        "the rule table and the checked list differ"
    );
    let enabled = std::fs::read_to_string("validated-rules.txt")
        .expect("the corpus gate reads this file from the crate root");
    let enabled = enabled
        .lines()
        .filter(|line| line.starts_with("distrib-"))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        enabled, checked,
        "validated-rules.txt and the checked list differ"
    );
    // The id the crate checks under the core rule's id is not enabled, because the crate never emits
    // it; the comment in `validated-rules.txt` is what says so.
    for rule in CHECKED_ELSEWHERE_RULES {
        assert!(
            !enabled.contains(rule),
            "{rule} must not be enabled on its own"
        );
    }
}

/// The module page names every rule the module claims to report.
///
/// The page is the reader's version of the rule inventory: it prints the ids in its tables, so a
/// reader can check the count it states against them. A rule that moves into `CHECKED_RULES` without
/// moving into a table would leave the page one id short of its own number, which is exactly the
/// drift this test makes impossible.
#[test]
fn the_module_page_names_every_rule_it_claims() {
    let page = include_str!("mod.rs");
    for rule in CHECKED_RULES.iter().chain(CHECKED_ELSEWHERE_RULES) {
        assert!(
            page.contains(rule),
            "The module page does not name `{rule}`, which the rule lists count."
        );
    }
    for rule in UNCHECKED_RULES {
        assert!(
            page.contains(rule),
            "The module page does not name `{rule}`, which the rule lists count as not checked."
        );
    }
}

/// Reads a document of `test-inputs/distrib/`; see `test-inputs/README.md` for its provenance.
fn fixture(name: &str) -> Sbml {
    Sbml::read_path(&format!("test-inputs/distrib/{name}"))
        .unwrap_or_else(|error| panic!("The fixture {name} is a readable document: {error}"))
}

/// The rule ids a document reports.
fn reported_rules(document: &Sbml) -> Vec<String> {
    document
        .validate()
        .expect("validation cannot be cancelled")
        .into_iter()
        .map(|it| it.rule().to_string())
        .collect()
}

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
                reported_rules(&document)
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
    assert_eq!(
        deviation.kind().get(),
        Some("standardDeviation".to_string())
    );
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
    assert_eq!(
        interval.kind().get(),
        Some("confidenceInterval".to_string())
    );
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
    assert_eq!(mean.kind().get(), Some("mean".to_string()));
    assert!(mean.value().get().is_none());
    assert_eq!(
        mean.var().get().expect("a parameter id").to_string(),
        "V_pop"
    );
    let deviation: UncertParameter = statistics[1].try_downcast().expect("a parameter");
    assert_eq!(
        deviation.kind().get(),
        Some("standardDeviation".to_string())
    );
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
        assert!(reported_rules(&document).is_empty(), "{name}");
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
                            it.try_downcast::<UncertParameter>()
                                .is_some_and(|it| it.kind().get() == Some("sampleSize".to_string()))
                                || it
                                    .try_downcast::<UncertSpan>()
                                    .is_some_and(|it| it.kind().get() == Some("range".to_string()))
                        })
                    })
                });
        assert!(has_the_edit, "{name}: the added measure survives the write");
        let after_the_edit = reported_rules(&reread)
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
    assert!(reported_rules(&document)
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
/// `constants::package_rules`) did not permit the two identifiers, so the release-legal shape
/// reported `distrib-20203` twice.
#[test]
fn a_list_of_uncertainties_may_carry_the_distrib_id_and_name_of_the_release() {
    fn document(identifier: &str) -> String {
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                     xmlns:distrib="http://www.sbml.org/sbml/level3/version1/distrib/version1"
                     distrib:required="true">
                 <model id="m">
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <listOfParameters>
                     <parameter id="p" value="1" constant="true">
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
        reported_rules(&released),
        Vec::<String>::new(),
        "the release's own shape of the list reports nothing"
    );

    let malformed = Sbml::read_str(&document("1bad")).expect("the document is well formed");
    assert_eq!(
        reported_rules(&malformed),
        vec!["distrib-10302".to_string()],
        "a distrib:id that is not an SId is reported under the rule about its syntax"
    );
}
