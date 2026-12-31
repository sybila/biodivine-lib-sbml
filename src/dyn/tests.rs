//! The tests of the Dynamic Structures module: the fixtures, the typed walk, an edit and a write,
//! and the reports the specification's own documents earn. The package's rule inventory is
//! reconciled by the generic rule-list test of `crate::validation`.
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
use std::collections::BTreeSet;

/// Reads a document of `test-inputs/dyn/`; see `test-inputs/README.md` for its provenance.
fn fixture(name: &str) -> Sbml {
    Sbml::read_path(&format!("test-inputs/dyn/{name}"))
        .unwrap_or_else(|error| panic!("The fixture {name} is a readable document: {error}"))
}

use crate::test_support::rules_of_sbml;

/// The rules of `document` apart from the undeclared-unit family (`20511`, `20512`, `20513`,
/// `20518`, `20616`, `20702`, `21174`): the fixtures are verbatim copies of the specification's
/// examples, which leave units implicit, so the `complete()` profile reports those modelling
/// warnings on them. These tests pin the `dyn` reports, and the family is pinned by its own
/// tests in `crate::core::validation::undeclared_units`.
fn dyn_rules(document: &Sbml) -> BTreeSet<String> {
    rules_of_sbml(document)
        .into_iter()
        .filter(|rule| {
            ![
                "20511", "20512", "20513", "20518", "20616", "20702", "21174",
            ]
            .contains(&rule.as_str())
        })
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
    assert_eq!(dyn_rules(&fixture("dyn-example1.xml")), BTreeSet::new());
    assert_eq!(
        dyn_rules(&fixture("dyn-example2.xml")),
        BTreeSet::from(["dyn-20306".to_string()])
    );
    assert_eq!(
        dyn_rules(&fixture("dyn-example2-with-groups.xml")),
        BTreeSet::new()
    );
    assert_eq!(
        dyn_rules(&fixture("dyn-example-lattice.xml")),
        BTreeSet::new()
    );
    assert_eq!(
        dyn_rules(&fixture("spatial-components.xml")),
        BTreeSet::new()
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
        let reported = rules_of_sbml(&fixture(name));
        assert!(
            !reported.contains("unmodelled-package"),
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
        let expected: BTreeSet<String> = if name == "dyn-example2.xml" {
            BTreeSet::from(["dyn-20306".to_string()])
        } else {
            BTreeSet::new()
        };
        let reported = dyn_rules(&reread);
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
    let reported = rules_of_sbml(&Sbml::read_str(text).expect("the test document is well formed"));
    assert!(
        reported.contains("dyn-20302"),
        "the element names no object: {reported:?}"
    );
    assert!(
        !reported.contains("comp-20101"),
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
