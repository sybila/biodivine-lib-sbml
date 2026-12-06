//! The tests of the Dynamic Structures module: the fixtures, the typed walk, an edit and a write,
//! and the three buckets of the package's rules.
//!
//! The documents are read from `test-inputs/dyn/`, whose provenance is stated in
//! `test-inputs/README.md`: two are verbatim copies of the specification's schema test data, two are
//! examples of the specification's own `examples.tex` (the spatial one and the one the `groups`
//! package completes), and one is written for these tests as the smallest document that uses the
//! spatial half.
use crate::core::{Compartment, Event, SBase};
use crate::r#dyn::{DynElement, SpatialComponent};
use crate::xml::{OptionalXmlChild, OptionalXmlProperty, XmlWrapper};
use crate::Sbml;

/// The three buckets of the package's 50 rules.
///
/// The appendix (`sbml-level-3/version-1/dyn/spec/apdx-validation.tex`) states 50 ids; this crate
/// reports the first list under their own ids, does not check the second, and the third is the one
/// id the appendix borrows from another package. The three lists are the maintained statement of the
/// gap and the module documentation prints them, so `the_rule_lists_add_up` compares them with the
/// rule table and with `validated-rules.txt`, and
/// `the_module_page_names_every_rule_it_claims` compares them with the page.
const CHECKED_RULES: &[&str] = &[
    "dyn-10201",
    "dyn-10202",
    "dyn-10203",
    "dyn-20201",
    "dyn-20202",
    "dyn-20203",
    "dyn-20205",
    "dyn-20206",
    "dyn-20301",
    "dyn-20302",
    "dyn-20303",
    "dyn-20304",
    "dyn-20305",
    "dyn-20306",
    "dyn-20307",
    "dyn-20401",
    "dyn-20402",
    "dyn-20403",
    "dyn-20404",
    "dyn-20501",
    "dyn-20503",
    "dyn-20504",
    "dyn-20506",
    "dyn-20508",
];

/// The rules this crate documents and does not check. `validated-rules.txt` carries each of them as
/// a comment, with the reason in the module documentation.
const UNCHECKED_RULES: &[&str] = &[
    "dyn-10101",
    "dyn-10102",
    "dyn-10301",
    "dyn-10302",
    "dyn-10303",
    "dyn-10304",
    "dyn-10305",
    "dyn-10306",
    "dyn-10307",
    "dyn-10308",
    "dyn-10309",
    "dyn-10310",
    "dyn-10311",
    "dyn-10312",
    "dyn-10313",
    "dyn-10314",
    "dyn-10315",
    "dyn-10316",
    "dyn-10317",
    "dyn-10318",
    "dyn-20102",
    "dyn-20204",
    "dyn-20502",
    "dyn-20505",
    "dyn-20507",
];

/// The one id of the appendix that is another package's rule.
///
/// The appendix states the extension of `SBase` with `\validRule{comp-20101}` ("Any object derived
/// from the extended `SBase` class ... may contain a `dyn:cboTerm` attribute"), and the crate's
/// descriptor for that id is the Hierarchical Model Composition package's rule that an object
/// derived from `SBase` carries at most one `listOfReplacedElements`. A dyn document is therefore
/// never reported under it, and its `validated-rules.txt`
/// line is comp's enabled line, not this package's: the file has no `dyn` line for it.
const BORROWED_RULES: &[&str] = &["comp-20101"];

/// The three buckets are the whole appendix, they do not overlap, and two of them are the tables.
#[test]
fn the_rule_lists_add_up() {
    assert_eq!(CHECKED_RULES.len(), 24);
    assert_eq!(UNCHECKED_RULES.len(), 25);
    assert_eq!(BORROWED_RULES.len(), 1);
    assert_eq!(
        CHECKED_RULES.len() + UNCHECKED_RULES.len() + BORROWED_RULES.len(),
        50,
        "The package's appendix states 50 rules."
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
    for borrowed in BORROWED_RULES {
        assert!(
            !checked.contains(borrowed) && !unchecked.contains(borrowed),
            "{borrowed} is in one of the two lists of this package's own ids"
        );
    }

    // The checked list is what the rule table describes and what the corpus gate enables.
    let described = crate::RuleSet::CORE
        .rules()
        .iter()
        .filter(|rule| rule.id.starts_with("dyn-"))
        .map(|rule| rule.id)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        described, checked,
        "the rule table and the checked list differ"
    );
    let enabled = std::fs::read_to_string("validated-rules.txt")
        .expect("the corpus gate reads this file from the crate root");
    let enabled_dyn = enabled
        .lines()
        .filter(|line| line.starts_with("dyn-"))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        enabled_dyn, checked,
        "validated-rules.txt and the checked list differ"
    );
    let disabled_dyn = enabled
        .lines()
        .filter_map(|line| line.strip_prefix('#'))
        .filter(|line| line.starts_with("dyn-"))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        disabled_dyn, unchecked,
        "the commented lines of validated-rules.txt and the unchecked list differ"
    );
    // The borrowed id is comp's line, and this package must not disable it.
    let all_enabled = enabled
        .lines()
        .filter(|line| !line.starts_with('#'))
        .collect::<std::collections::BTreeSet<_>>();
    assert!(
        all_enabled.contains("comp-20101"),
        "comp-20101 is an enabled line of the comp package"
    );
    for borrowed in BORROWED_RULES {
        assert!(
            !enabled.lines().any(|line| line == format!("#{borrowed}")),
            "{borrowed} must not be commented out: the line belongs to another package"
        );
    }
}

/// Every id of the three buckets is printed on the module page.
///
/// The page states the counts and the ids, and a reader can check the count it states against them.
/// A rule that moves into `CHECKED_RULES` without moving into a table would leave the page one id
/// short of its own number, which is exactly the drift this test makes impossible.
#[test]
fn the_module_page_names_every_rule_it_claims() {
    let page = include_str!("mod.rs");
    for rule in CHECKED_RULES
        .iter()
        .chain(UNCHECKED_RULES)
        .chain(BORROWED_RULES)
    {
        assert!(
            page.contains(rule),
            "The module page does not name `{rule}`, which the rule lists count."
        );
    }
}

/// Reads a document of `test-inputs/dyn/`; see `test-inputs/README.md` for its provenance.
fn fixture(name: &str) -> Sbml {
    Sbml::read_path(&format!("test-inputs/dyn/{name}"))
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

/// The four documents, and the one report the specification's own copy of the second one deserves.
///
/// The second fixture is the RelaxNG test data's copy of the specification's second example, and that
/// copy drops the `groups` part of the example, which is where the identifier its only `dynElement`
/// names is defined; the appendix's rule `dyn-20306` is what refuses it, and the schema cannot (it
/// has no `keyref`). The complete example is the third fixture, and it is clean.
#[test]
fn the_fixtures_report_what_the_specification_writes() {
    assert_eq!(
        reported_rules(&fixture("dyn-example1.xml")),
        Vec::<String>::new()
    );
    assert_eq!(
        reported_rules(&fixture("dyn-example2.xml")),
        vec!["dyn-20306".to_string()]
    );
    assert_eq!(
        reported_rules(&fixture("dyn-example2-with-groups.xml")),
        Vec::<String>::new()
    );
    assert_eq!(
        reported_rules(&fixture("dyn-example-lattice.xml")),
        Vec::<String>::new()
    );
    assert_eq!(
        reported_rules(&fixture("spatial-components.xml")),
        Vec::<String>::new()
    );
}

/// The package is typed, so its documents are no longer named by the `unmodelled-package` lint.
///
/// The lint is the crate's statement that content it did not read was not checked; a typed package
/// leaves it, and this test is what fails if the namespace stops being registered while the module
/// stays.
#[test]
fn a_document_of_the_package_is_not_named_by_the_unmodelled_package_lint() {
    for name in [
        "dyn-example1.xml",
        "dyn-example2.xml",
        "dyn-example2-with-groups.xml",
        "dyn-example-lattice.xml",
        "spatial-components.xml",
    ] {
        let reported = reported_rules(&fixture(name));
        assert!(
            !reported.contains(&"unmodelled-package".to_string()),
            "{name} is a document of a typed package: {reported:?}"
        );
    }
}

/// The typed walk reads the extensions of the three core classes.
#[test]
fn the_typed_walk_reads_the_extensions_of_the_core_classes() {
    // The event of the first fixture says it applies to all of its objects, and carries a term.
    let document = fixture("dyn-example1.xml");
    let model = document.model().get().expect("the fixture has a model");
    let events = model.events().get().expect("the fixture has events");
    let first: Event = events.get(0);
    assert_eq!(first.apply_to_all().get(), Some(true));
    assert!(first
        .cbo_term()
        .get()
        .expect("the event carries a term")
        .ends_with("#CellDeath"));
    assert!(first.dyn_elements().get().is_none());

    // The second one names its objects instead: one reference, by `dyn:idRef`.
    let document = fixture("dyn-example2-with-groups.xml");
    let model = document.model().get().expect("the fixture has a model");
    let event = model.events().get().expect("the fixture has events").get(0);
    assert_eq!(event.apply_to_all().get(), Some(false));
    let elements = event
        .dyn_elements()
        .get()
        .expect("the event names its objects");
    assert_eq!(elements.len(), 1);
    let element: DynElement = elements.get(0);
    assert_eq!(
        element
            .id_ref()
            .get()
            .expect("a reference by id")
            .to_string(),
        "cellGroup"
    );
    assert!(element.meta_id_ref().get().is_none());

    // The specification's own lattice example places two parameters on two axes of each of its four
    // compartments, together with the Hierarchical Model Composition package's replacements.
    let document = fixture("dyn-example-lattice.xml");
    let model = document.model().get().expect("the fixture has a model");
    let lattice = model
        .compartments()
        .get()
        .expect("the fixture has compartments")
        .get(0);
    let axes = lattice
        .spatial_components()
        .get()
        .expect("the lattice places its participants");
    assert_eq!(axes.len(), 2);
    assert_eq!(
        axes.get(0).spatial_index().get(),
        Some("cartesianX".to_string())
    );
    assert_eq!(
        axes.get(0)
            .variable()
            .get()
            .expect("an axis names a parameter")
            .to_string(),
        "q1_X"
    );
    assert_eq!(
        axes.get(1).spatial_index().get(),
        Some("cartesianY".to_string())
    );

    // The compartment of the spatial fixture places three parameters.
    let document = fixture("spatial-components.xml");
    let model = document.model().get().expect("the fixture has a model");
    let compartment: Compartment = model
        .compartments()
        .get()
        .expect("the fixture has compartments")
        .get(0);
    let components = compartment
        .spatial_components()
        .get()
        .expect("the compartment places its participants");
    assert_eq!(components.len(), 3);
    let first: SpatialComponent = components.get(0);
    assert_eq!(first.spatial_index().get(), Some("cartesianX".to_string()));
    assert_eq!(
        first
            .variable()
            .get()
            .expect("an axis names a parameter")
            .to_string(),
        "posX"
    );
    assert_eq!(
        first.id().get().expect("an identifier").to_string(),
        "x_position"
    );
    assert!(components.get(1).id().get().is_none());
    assert_eq!(
        components.get(2).spatial_index().get(),
        Some("cartesianZ".to_string())
    );
}

/// Every fixture survives a read, a typed edit and a write.
///
/// The edit is the one the document invites: a reference appended to an event that names its
/// objects, an axis renamed on a spatial component, or a term set on the model when the document has
/// neither. The assertions are that the document still reads, that the edit is there, and that no
/// rule of the package is reported afterwards.
#[test]
fn every_fixture_survives_an_edit_and_a_write() {
    for name in [
        "dyn-example1.xml",
        "dyn-example2.xml",
        "dyn-example2-with-groups.xml",
        "dyn-example-lattice.xml",
        "spatial-components.xml",
    ] {
        let document = fixture(name);
        let model = document.model().get().expect("the fixture has a model");
        let mut edited = false;

        // A reference appended to the first event that carries a list.
        for event in model
            .events()
            .get()
            .map(|it| it.as_vec())
            .unwrap_or_default()
        {
            if let Some(elements) = event.dyn_elements().get() {
                let before = elements.len();
                let added = DynElement::new_for_id(
                    document.xml_element().document(),
                    &crate::core::SId::try_from("C").unwrap_or_else(|_| unreachable!()),
                );
                elements.push(added);
                assert_eq!(elements.len(), before + 1);
                edited = true;
                break;
            }
        }
        // Otherwise the name of the first spatial component.
        if !edited {
            if let Some(compartments) = model.compartments().get() {
                if let Some(components) = compartments.get(0).spatial_components().get() {
                    components
                        .get(0)
                        .name()
                        .set(Some(&"the x axis".to_string()));
                    edited = true;
                }
            }
        }
        // Otherwise the term of the model.
        if !edited {
            model
                .cbo_term()
                .set(Some(&"http://example.org/cbo#Model".to_string()));
        }

        let written = document
            .to_xml_string()
            .unwrap_or_else(|error| panic!("{name} serializes: {error}"));
        let reread =
            Sbml::read_str(&written).unwrap_or_else(|error| panic!("{name} reads back: {error}"));
        // The second fixture of the schema test data is the one document that reports a rule before
        // the edit, and the edit does not touch its broken reference.
        let expected: Vec<String> = if name == "dyn-example2.xml" {
            vec!["dyn-20306".to_string()]
        } else {
            Vec::new()
        };
        let reported = reported_rules(&reread);
        assert_eq!(
            reported, expected,
            "{name} reports what it did before the edit"
        );
        let model = reread
            .model()
            .get()
            .expect("the written document has a model");
        match name {
            "dyn-example2.xml" | "dyn-example2-with-groups.xml" => {
                let event = model.events().get().expect("events").get(0);
                let elements = event.dyn_elements().get().expect("the list survives");
                assert!(elements
                    .as_vec()
                    .iter()
                    .any(|it| it.id_ref().get().is_some_and(|id| id.to_string() == "C")));
            }
            "dyn-example-lattice.xml" | "spatial-components.xml" => {
                let component = model
                    .compartments()
                    .get()
                    .expect("compartments")
                    .get(0)
                    .spatial_components()
                    .get()
                    .expect("the list survives")
                    .get(0);
                assert_eq!(component.name().get(), Some("the x axis".to_string()));
            }
            _ => assert!(model.cbo_term().get().is_some()),
        }
    }
}

/// The constructors write the two required attributes of a component and one of the two references
/// of an element.
#[test]
fn the_constructors_write_what_the_rules_require() {
    let document = fixture("spatial-components.xml");
    let model = document.model().get().expect("the fixture has a model");

    let element = DynElement::new_for_id(
        document.xml_element().document(),
        &crate::core::SId::try_from("cell").unwrap_or_else(|_| unreachable!()),
    );
    assert_eq!(
        element.id_ref().get().map(|it| it.to_string()),
        Some("cell".to_string())
    );
    assert!(element.meta_id_ref().get().is_none());

    let component = SpatialComponent::new_at(
        document.xml_element().document(),
        "F_x",
        &crate::core::SId::try_from("posX").unwrap_or_else(|_| unreachable!()),
    );
    assert_eq!(component.spatial_index().get(), Some("F_x".to_string()));
    assert_eq!(
        component.variable().get().map(|it| it.to_string()),
        Some("posX".to_string())
    );
    assert!(model.compartments().get().is_some());
}

/// No document of this package is reported under `comp-20101`, whatever it does.
///
/// The appendix writes the one rule about the extended `SBase` class with the id `comp-20101`, and
/// that id is the Hierarchical Model Composition package's in this crate's rule table. The document
/// here violates a dyn rule and carries a `dyn:cboTerm` on two objects at once; neither is comp's
/// business.
#[test]
fn a_dyn_document_is_never_reported_under_the_borrowed_id() {
    let text = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                       xmlns:dyn="http://www.sbml.org/sbml/level3/version1/dyn/version1"
                       dyn:required="true">
                     <model id="m">
                       <listOfCompartments>
                         <compartment id="c" constant="true"
                                      dyn:cboTerm="http://example.org/cbo#Cell"/>
                       </listOfCompartments>
                       <listOfEvents>
                         <event useValuesFromTriggerTime="true">
                           <trigger initialValue="false" persistent="true">
                             <math xmlns="http://www.w3.org/1998/Math/MathML">
                               <true/>
                             </math>
                           </trigger>
                           <dyn:listOfDynElements>
                             <dyn:dynElement/>
                           </dyn:listOfDynElements>
                         </event>
                       </listOfEvents>
                     </model>
                   </sbml>"#;
    let reported = reported_rules(&Sbml::read_str(text).expect("the test document is well formed"));
    assert!(
        reported.contains(&"dyn-20302".to_string()),
        "the element names no object: {reported:?}"
    );
    assert!(
        !reported.contains(&"comp-20101".to_string()),
        "comp-20101 belongs to another package's rule: {reported:?}"
    );
    assert!(
        !reported.iter().any(|it| it.starts_with("comp-")),
        "no comp rule is about a dyn document: {reported:?}"
    );
}

/// The package's containers are handed out as lists, and a document that does not declare the
/// namespace has none of them.
#[test]
fn a_core_document_has_no_dynamic_structures_content() {
    let document = Sbml::read_path("test-inputs/model.sbml").expect("a readable document");
    let model = document.model().get().expect("the document has a model");
    for compartment in model
        .compartments()
        .get()
        .map(|it| it.as_vec())
        .unwrap_or_default()
    {
        assert!(compartment.spatial_components().get().is_none());
        assert!(compartment.cbo_term().get().is_none());
    }
    for event in model
        .events()
        .get()
        .map(|it| it.as_vec())
        .unwrap_or_default()
    {
        assert!(event.dyn_elements().get().is_none());
        assert!(event.apply_to_all().get().is_none());
    }
}
