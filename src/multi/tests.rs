//! The tests of the `multi` module: the typed walk, the fixtures, and the negative case.
//!
//! The fixtures live in `test-inputs/multi/`; `test-inputs/README.md` says where each of them comes
//! from. The rule-by-rule tests are the firing tables further down in this file: one document per
//! checked rule, with the table rules in one batch and the rules of the document pass
//! (`crate::multi::validation`) in the other.
use crate::core::{SId, Species};
use crate::multi::{
    AbstractSpeciesFeature, BindingSiteSpeciesType, MultiSpeciesType, Relation, SpeciesFeature,
    SpeciesFeatureType, SpeciesType, SubListOfSpeciesFeatures,
};
use crate::xml::{
    OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty, SbmlObject, XmlChildDefault,
    XmlElement, XmlSubtype, XmlSupertype, XmlWrapper,
};
use crate::Sbml;
use std::collections::BTreeSet;

/// Reads a document of `test-inputs/multi/`.
fn fixture(name: &str) -> Sbml {
    Sbml::read_path(&format!("test-inputs/multi/{name}"))
        .unwrap_or_else(|error| panic!("The fixture {name} is a readable document: {error}"))
}

/// The species types of a document's model, in document order.
fn species_types(document: &Sbml) -> Vec<SpeciesType> {
    document
        .model()
        .get()
        .expect("The document has a model")
        .species_types()
        .get()
        .expect("The document declares species types")
        .as_vec()
}

/// The species of a document with the given identifier.
fn species(document: &Sbml, id: &str) -> Species {
    document
        .model()
        .get()
        .expect("The document has a model")
        .species()
        .get()
        .expect("The document has species")
        .as_vec()
        .into_iter()
        .find(|it| it.id().get().as_str() == id)
        .unwrap_or_else(|| panic!("The document declares the species {id}"))
}

/// The states a species is in, as `(feature type, component, value)` triples, sorted.
///
/// A state is a `speciesFeature`, or a feature inside a `subListOfSpeciesFeatures`; both are items
/// of the same list, which is why the walk casts each item and descends into the groups.
fn states_of(species: &Species) -> Vec<(String, Option<String>, String)> {
    let mut result = Vec::new();
    let mut pending = species
        .species_features()
        .get()
        .expect("The species states its states")
        .as_vec();
    while let Some(item) = pending.pop() {
        if let Some(group) = item.try_downcast::<SubListOfSpeciesFeatures>() {
            pending.extend(group.species_features().into_iter().map(|it| it.upcast()));
            continue;
        }
        let feature = item
            .try_downcast::<SpeciesFeature>()
            .expect("A child of a feature list is a feature or a group of them");
        let feature_type = feature.species_feature_type().get().as_str().to_string();
        let component = feature.component().get().map(|it| it.as_str().to_string());
        for value in feature
            .values()
            .get()
            .expect("The feature states a value")
            .as_vec()
        {
            result.push((
                feature_type.clone(),
                component.clone(),
                value.value().get().as_str().to_string(),
            ));
        }
    }
    result.sort();
    result
}

/// The specification's own example of a composed species, walked from the species to its states.
///
/// This is the operation the package exists for, so it is the test that has to keep working: the
/// species names its type, the type names its components, and each component's type declares the
/// feature types whose values the states name.
#[test]
fn the_document_walks_a_species_into_its_features_and_states() {
    let document = fixture("composed-species.sbml");
    let receptor = species(&document, "receptor_U_P");
    let type_id = receptor
        .species_type()
        .get()
        .expect("The species declares its type");
    assert_eq!(type_id.as_str(), "receptor");

    let types = species_types(&document);
    assert_eq!(types.len(), 2, "A binding site and a composed type.");
    let receptor_type = types
        .iter()
        .find(|it| it.id().get() == type_id)
        .expect("The species names a type of the document");
    assert!(
        receptor_type.is_instance::<MultiSpeciesType>(),
        "The receptor is composed, so its type is the `speciesType` element."
    );
    assert!(
        types[0].is_instance::<BindingSiteSpeciesType>(),
        "The other type of the document is the `bindingSiteSpeciesType` element."
    );

    // The components of the composed type: two instances of the binding site type.
    let components = receptor_type
        .species_type_instances()
        .get()
        .expect("The receptor type is composed")
        .as_vec();
    let component_names = components
        .iter()
        .map(|it| it.id().get().as_str().to_string())
        .collect::<Vec<_>>();
    assert_eq!(component_names, vec!["site1", "site2"]);
    for component in components.iter() {
        assert_eq!(component.species_type().get().as_str(), "site_type");
        assert!(
            component.compartment_reference().get().is_none(),
            "The example puts every component in the compartment of the species."
        );
    }

    // The states of the species, and the values they name.
    assert_eq!(
        states_of(&receptor),
        vec![
            (
                "phospho".to_string(),
                Some("site1".to_string()),
                "U".to_string()
            ),
            (
                "phospho".to_string(),
                Some("site2".to_string()),
                "P".to_string()
            ),
        ]
    );

    // The states are values of the feature type the binding site declares, which is the second
    // step of the walk: the component's type, then the feature type of that type.
    let binding_site = types[0].clone();
    let feature_types = binding_site
        .species_feature_types()
        .get()
        .expect("The binding site declares its states")
        .as_vec();
    assert_eq!(feature_types.len(), 1);
    let phospho: SpeciesFeatureType = feature_types[0].clone();
    assert_eq!(phospho.id().get().as_str(), "phospho");
    assert_eq!(phospho.occur().get(), 1);
    let permitted = phospho
        .possible_species_feature_values()
        .get()
        .expect("The feature type declares its values")
        .as_vec()
        .into_iter()
        .map(|it| it.id().get().as_str().to_string())
        .collect::<Vec<_>>();
    assert_eq!(permitted, vec!["U", "P"]);

    // The outward binding site, which is the third thing a species states about its structure.
    let sites = receptor
        .outward_binding_sites()
        .get()
        .expect("The example declares one outward binding site")
        .as_vec();
    assert_eq!(sites.len(), 1);
    assert_eq!(sites[0].component().get().as_str(), "site1");
    assert_eq!(
        sites[0].binding_status().get().map(|it| it.to_string()),
        Some("unbound".to_string())
    );
}

/// The formula of a species that groups its states: a `subListOfSpeciesFeatures` holds two or more
/// features and a relation, and the container hands both kinds of child out as one list.
#[test]
fn a_group_of_states_is_read_from_the_feature_list() {
    let document = fixture("multi_example2.xml");
    let species = species(&document, "sp_A2");
    let items = species
        .species_features()
        .get()
        .expect("The species states its states")
        .as_vec();
    let groups = items
        .iter()
        .filter_map(|it| it.try_downcast::<SubListOfSpeciesFeatures>())
        .collect::<Vec<_>>();
    assert_eq!(groups.len(), 2, "The example groups its states twice.");
    for group in groups.iter() {
        assert_eq!(group.relation().get(), Relation::And);
        assert!(
            group.species_features().len() >= 2,
            "A group holds at least two features (rule multi-21216)."
        );
        assert!(
            group.component().get().is_none(),
            "The example's groups do not name the component they describe."
        );
    }
    // The two groups state three values each, and every value is a `speciesFeatureValue`.
    let states = states_of(&species);
    assert_eq!(states.len(), 6, "{states:?}");
}

/// The two classes of the hierarchy are told apart by their element name, and an element whose name
/// is neither is not read as the base class.
///
/// This is the negative case of the typed layer: a document that writes an element of the package
/// namespace with a name no class of the package has must not be shown to a caller as a species
/// type, because a caller would then read a structure that is not there.
#[test]
fn an_unknown_species_type_name_is_not_read_as_a_species_type() {
    let document = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                            xmlns:multi="http://www.sbml.org/sbml/level3/version1/multi/version1"
                            level="3" version="1" multi:required="true">
                       <model id="m">
                         <listOfCompartments>
                           <compartment id="c" constant="true" multi:isType="false"/>
                         </listOfCompartments>
                         <multi:listOfSpeciesTypes>
                           <multi:speciesTypeTypo multi:id="st"/>
                         </multi:listOfSpeciesTypes>
                       </model>
                     </sbml>"#;
    let document = Sbml::read_str(document).expect("The document is well-formed XML.");
    let model = document.model().get().expect("The document has a model");
    let items = model
        .species_types()
        .get()
        .expect("The container is present")
        .as_vec();
    assert_eq!(items.len(), 1);
    assert!(
        !items[0].is_element(),
        "An element of an unknown name is no species type."
    );
    assert!(
        SpeciesType::try_from_element(items[0].xml_element().clone()).is_none(),
        "The checked conversion refuses the element as well."
    );

    // The document reports it under the rule that states what the container may hold: rule
    // `multi-20204` ("a ListOfSpeciesTypes container object may only contain SpeciesType objects"),
    // and the report is made on the container, because that is the element the rule is about.
    let issues = document
        .validate()
        .expect("This validation is not cancelled.");
    let reported = issues
        .iter()
        .filter(|issue| issue.message().contains("speciesTypeTypo"))
        .collect::<Vec<_>>();
    assert_eq!(
        reported.len(),
        1,
        "The unknown element is reported once: {issues:?}"
    );
    assert_eq!(
        reported[0].rule(),
        "multi-20204",
        "The rule of the container is the one that reports it."
    );
}

/// Every fixture survives a read and a write with every element of the package kept.
///
/// The comparison is between two writes rather than between a write and the file: a write
/// normalizes what the reader does not keep as content (the indentation of the source, the order of
/// the attributes of an element, and a comment between the declaration and the root), and what the
/// package must not lose is the content. The crate's corpus gate measures the same property over the
/// whole test suite; this test is the one that fails first for a document of this package, and it
/// names the file.
#[test]
fn every_fixture_survives_a_read_and_a_write() {
    for name in [
        "composed-species.sbml",
        "multi_example1.xml",
        "multi_example2.xml",
        "multi_example4.xml",
    ] {
        let first = fixture(name)
            .to_xml_string()
            .unwrap_or_else(|error| panic!("{name} serializes: {error}"));
        let second = Sbml::read_str(&first)
            .unwrap_or_else(|error| panic!("{name} reads back: {error}"))
            .to_xml_string()
            .expect("The reread document encodes");
        assert_eq!(first, second, "{name}: reading and writing is stable.");

        // The content of the package is still there: every multi element of the source text
        // survives the cycle.
        let source = std::fs::read_to_string(format!("test-inputs/multi/{name}"))
            .expect("The fixture is a readable file");
        for element in multi_element_names(&source) {
            assert!(
                second.contains(&format!("<multi:{element}")),
                "{name}: the element <{element}> did not survive the write."
            );
        }
    }
}

/// The local names of the elements of the package that a document text uses.
fn multi_element_names(text: &str) -> BTreeSet<String> {
    text.match_indices("<multi:")
        .filter_map(|(index, _)| {
            let rest = &text[index + "<multi:".len()..];
            let name = rest
                .split(|it: char| !it.is_ascii_alphanumeric())
                .next()
                .unwrap_or("");
            (!name.is_empty()).then(|| name.to_string())
        })
        .collect()
}

/// An edit through the typed accessors reaches the serialized document.
///
/// The assertion is made on the text, not on the object that was written: a write that does nothing
/// would still leave the object holding the new value.
#[test]
fn an_edit_of_a_state_reaches_the_written_document() {
    let document = fixture("composed-species.sbml");
    let receptor = species(&document, "receptor_U_P");
    let feature = receptor
        .species_features()
        .get()
        .expect("The species states its states")
        .as_vec()
        .into_iter()
        .filter_map(|it| it.try_downcast::<SpeciesFeature>())
        .find(|it| {
            it.component()
                .get()
                .is_some_and(|component| component.as_str() == "site1")
        })
        .expect("The species has a state for site 1");
    let value = feature
        .values()
        .get()
        .expect("The feature states a value")
        .get(0);
    assert_eq!(value.value().get().as_str(), "U");
    value
        .value()
        .set(&crate::core::SId::try_from("P".to_string()).expect("`P` is a valid SId"));

    let written = document.to_xml_string().expect("The document encodes");
    assert_eq!(
        written.matches(r#"multi:value="P""#).count(),
        2,
        "Both states are `P` after the edit: {written}"
    );
    assert_eq!(
        written.matches(r#"multi:value="U""#).count(),
        0,
        "No state is `U` after the edit: {written}"
    );
    // The edit did not reorganize the document: the two features are where they were.
    assert_eq!(
        written.matches("<multi:speciesFeature ").count(),
        2,
        "The edit changed no element: {written}"
    );
}

/// The types of the package can be created, and an object created this way is an element the crate
/// recognizes.
#[test]
fn the_package_types_can_be_created() {
    let document = fixture("composed-species.sbml");
    let root = document
        .model()
        .get()
        .expect("The document has a model")
        .xml_element()
        .document();

    let id = |value: &str| SId::try_from(value.to_string()).expect("a valid identifier");

    let species_type = MultiSpeciesType::new(root.clone(), &id("st"));
    assert!(species_type.is_element());
    assert!(
        species_type.upcast().is_instance::<MultiSpeciesType>(),
        "A created species type is the `speciesType` element."
    );

    let binding_site = BindingSiteSpeciesType::new(root.clone(), &id("site"));
    assert!(binding_site.is_element());
    assert!(binding_site
        .upcast()
        .is_instance::<BindingSiteSpeciesType>());

    let feature_type = SpeciesFeatureType::new(root.clone(), &id("sft"), 2);
    assert_eq!(feature_type.occur().get(), 2);

    // A feature with one value, built from its parts and added to the text of a document that is
    // already attached: this is the edit a caller makes, and the value it appends is what the write
    // has to show.
    let species = species(&document, "receptor_U_P");
    let feature = species
        .species_features()
        .get()
        .expect("The species states its states")
        .as_vec()
        .into_iter()
        .filter_map(|it| it.try_downcast::<SpeciesFeature>())
        .find(|it| {
            it.component()
                .get()
                .is_some_and(|component| component.as_str() == "site1")
        })
        .expect("The species has a state for site 1");
    feature
        .values()
        .get_or_create()
        .push(crate::multi::SpeciesFeatureValue::new(
            root.clone(),
            &id("P"),
        ));
    let values = feature.values().get().expect("the values survive the push");
    assert_eq!(values.len(), 2);
    assert_eq!(values.get(1).value().get().as_str(), "P");
    let written = document.to_xml_string().expect("The document encodes");
    assert_eq!(
        written.matches(r#"multi:value="P""#).count(),
        2,
        "The state of site 2 was `P`, and the appended value is the second: {written}"
    );

    // A feature group, whose children are its features and not a list element.
    let group = SubListOfSpeciesFeatures::new(root.clone(), Relation::Or);
    assert_eq!(group.relation().get(), Relation::Or);
    assert!(group.species_features().is_empty());
    group.push_species_feature(SpeciesFeature::new(root.clone(), &id("sft"), 1));
    group.push_species_feature(feature);
    assert_eq!(group.species_features().len(), 2);
    assert_eq!(
        group
            .xml_element()
            .child_elements()
            .iter()
            .filter(|it| it.tag_name().as_str() == "speciesFeature")
            .count(),
        2,
        "The features are children of the group, with no container between them."
    );
}

/// The supertype of the two feature names is a reading type: it accepts both, and the concrete
/// class of an item is what says which one it is.
#[test]
fn the_feature_list_hands_out_the_two_item_names_as_one_type() {
    let document = fixture("multi_example2.xml");
    let species = species(&document, "sp_A2");
    let items: Vec<AbstractSpeciesFeature> = species
        .species_features()
        .get()
        .expect("The species states its states")
        .as_vec();
    assert_eq!(items.len(), 2, "Two groups, and no feature of its own.");
    assert!(items
        .iter()
        .all(|it| it.is_instance::<SubListOfSpeciesFeatures>()));
    assert!(items.iter().all(|it| !it.is_instance::<SpeciesFeature>()));
}

/// A complete document reports nothing, and the package is no longer named by the
/// `unmodelled-package` lint: the test pins both halves, so a change that makes the crate report a
/// valid document has to be made deliberately.
///
/// The three examples copied from the specification's test data are not in the loop: each of them is
/// truncated and names objects its own document does not define, so the reference rules of the
/// package report them (`multi_example1.xml`: `multi-20404` and `multi-20806`; `multi_example4.xml`:
/// `multi-20805`, `multi-20904`, `multi-20907`, `multi-21104`, `multi-21105` and `multi-21305`). The
/// authored fixture is complete and reports nothing.
#[test]
fn a_valid_document_is_not_reported_and_the_package_is_typed() {
    for name in ["composed-species.sbml"] {
        let document = fixture(name);
        let issues = document
            .validate()
            .expect("This validation is not cancelled.");
        assert!(
            issues.is_empty(),
            "{name}: the specification's own example reports no issue: {issues:?}"
        );
        for issue in issues.iter() {
            assert_ne!(
                issue.rule(),
                "unmodelled-package",
                "{name}: the package is typed, so the lint no longer names it: {issue:?}"
            );
        }
    }
    // The third copied example is a partial model too: it names species types, compartments and
    // states it does not declare, so the reference rules of the package report exactly those
    // (`multi-20805`, `multi-20904`, `multi-21104`, `multi-21105`, `multi-21202`, `multi-21305`), and
    // the core rule about unit identifiers reports the two unit identifiers it uses. The assertion
    // pins that nothing *else* is reported, which is what would catch a table or a walk that
    // over-reaches.
    let document = fixture("multi_example2.xml");
    let rules = document
        .validate()
        .expect("This validation is not cancelled.")
        .into_iter()
        .map(|issue| issue.rule().to_string())
        .collect::<BTreeSet<_>>();
    let expected: BTreeSet<String> = [
        "10313",
        "multi-20805",
        "multi-21104",
        "multi-21105",
        "multi-21202",
        "multi-21305",
    ]
    .iter()
    .map(|it| it.to_string())
    .collect();
    assert_eq!(
        rules, expected,
        "the partial example reports its references"
    );
}

/// The worked example of the module documentation and the example program read the same document,
/// and state the same two values.
///
/// Both are prose that a change can leave behind, and neither is executed against the other: the
/// doctest proves the walk, and this test proves that the program beside it still describes the same
/// document. A change to the fixture that is not carried to the program fails here.
#[test]
fn the_worked_example_and_the_program_read_the_same_document() {
    let program = std::fs::read_to_string("examples/multi_example.rs")
        .expect("The example program is part of the repository");
    assert!(
        program.contains("test-inputs/multi/composed-species.sbml"),
        "The program reads the document the module documentation walks."
    );
    for state in [r#"multi:value="U""#, r#"multi:value="P""#] {
        assert!(
            program.contains(state),
            "The program states the two values the fixture declares: {state} is missing."
        );
    }
    // And the document is the one the module documentation names.
    let module =
        std::fs::read_to_string("src/multi/mod.rs").expect("The module is part of the tree");
    assert!(module.contains("test-inputs/multi/composed-species.sbml"));
}

/// An element of the package that is asked for by name is found by the typed list accessors, and
/// the element the accessor hands out is a view of the document rather than a copy.
#[test]
fn the_accessors_are_views_of_one_document() {
    let document = fixture("composed-species.sbml");
    let first = species_types(&document);
    let second = species_types(&document);
    assert_eq!(first.len(), second.len());
    let element: XmlElement = first[0].clone().into();
    assert_eq!(element, second[0].xml_element().clone());
}

/// The rules of the package this crate reports, one id per entry.
///
/// The list is the code's own claim about its coverage, so that the count in the module
/// documentation and the rule table cannot drift apart: `the_rule_lists_add_up` compares it with the
/// rule table and with `validated-rules.txt`.
const CHECKED_RULES: &[&str] = &[
    "multi-10201",
    "multi-10202",
    "multi-10203",
    "multi-10301",
    "multi-10302",
    "multi-10304",
    "multi-10305",
    "multi-10306",
    "multi-10307",
    "multi-10308",
    "multi-10309",
    "multi-10310",
    "multi-10311",
    "multi-10312",
    "multi-10313",
    "multi-10314",
    "multi-10315",
    "multi-10316",
    "multi-10317",
    "multi-10318",
    "multi-10319",
    "multi-10320",
    "multi-10321",
    "multi-10322",
    "multi-10323",
    "multi-10324",
    "multi-10325",
    "multi-10326",
    "multi-10327",
    "multi-10328",
    "multi-10329",
    "multi-20101",
    "multi-20102",
    "multi-20103",
    "multi-20201",
    "multi-20202",
    "multi-20203",
    "multi-20204",
    "multi-20301",
    "multi-20302",
    "multi-20303",
    "multi-20304",
    "multi-20305",
    "multi-20306",
    "multi-20307",
    "multi-20308",
    "multi-20309",
    "multi-20401",
    "multi-20402",
    "multi-20403",
    "multi-20404",
    "multi-20405",
    "multi-20406",
    "multi-20407",
    "multi-20408",
    "multi-20409",
    "multi-20410",
    "multi-20411",
    "multi-20412",
    "multi-20413",
    "multi-20414",
    "multi-20415",
    "multi-20416",
    "multi-20417",
    "multi-20501",
    "multi-20601",
    "multi-20602",
    "multi-20603",
    "multi-20604",
    "multi-20605",
    "multi-20606",
    "multi-20607",
    "multi-20608",
    "multi-20701",
    "multi-20702",
    "multi-20703",
    "multi-20704",
    "multi-20801",
    "multi-20802",
    "multi-20803",
    "multi-20805",
    "multi-20806",
    "multi-20901",
    "multi-20902",
    "multi-20903",
    "multi-20904",
    "multi-20907",
    "multi-21101",
    "multi-21102",
    "multi-21103",
    "multi-21104",
    "multi-21105",
    "multi-21106",
    "multi-21201",
    "multi-21202",
    "multi-21203",
    "multi-21204",
    "multi-21205",
    "multi-21206",
    "multi-21207",
    "multi-21208",
    "multi-21209",
    "multi-21210",
    "multi-21211",
    "multi-21212",
    "multi-21213",
    "multi-21214",
    "multi-21216",
    "multi-21301",
    "multi-21302",
    "multi-21303",
    "multi-21304",
    "multi-21305",
    "multi-21306",
    "multi-21401",
    "multi-21402",
    "multi-21403",
    "multi-21404",
    "multi-21405",
    "multi-21406",
    "multi-21407",
    "multi-21408",
    "multi-21409",
    "multi-21410",
    "multi-21501",
    "multi-21502",
    "multi-21503",
    "multi-21504",
    "multi-21601",
    "multi-21602",
    "multi-21701",
    "multi-21702",
    "multi-21801",
    "multi-21802",
    "multi-21803",
    "multi-21901",
    "multi-21902",
    "multi-21903",
    "multi-21904",
    "multi-21905",
    "multi-21906",
    "multi-22001",
    "multi-22002",
    "multi-22003",
    "multi-22004",
    "multi-22005",
    "multi-22006",
];

/// The rules of the package this crate does not report, grouped and justified in the module
/// documentation.
const UNCHECKED_RULES: &[&str] = &["multi-10101", "multi-10102", "multi-10303", "multi-21215"];

/// The ids the appendix of the released specification no longer states: struck out or commented out
/// in its LaTeX source, and therefore no rule of the package this crate describes.
const STRUCK_RULES: &[&str] = &[
    "multi-20804",
    "multi-20905",
    "multi-20906",
    "multi-20908",
    "multi-20909",
    "multi-20910",
    "multi-20911",
    "multi-21001",
    "multi-21002",
    "multi-21003",
    "multi-21004",
];

/// The three lists are the whole appendix, they do not overlap, and the checked list is the rule
/// table.
#[test]
fn the_rule_lists_add_up() {
    assert_eq!(CHECKED_RULES.len(), 147);
    assert_eq!(UNCHECKED_RULES.len(), 4);
    assert_eq!(STRUCK_RULES.len(), 11);
    assert_eq!(
        CHECKED_RULES.len() + UNCHECKED_RULES.len(),
        151,
        "the appendix states 151 rules"
    );
    let checked = CHECKED_RULES.iter().copied().collect::<BTreeSet<_>>();
    assert_eq!(
        checked.len(),
        CHECKED_RULES.len(),
        "a rule id is listed twice"
    );
    let unchecked = UNCHECKED_RULES.iter().copied().collect::<BTreeSet<_>>();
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
    let struck = STRUCK_RULES.iter().copied().collect::<BTreeSet<_>>();
    assert!(
        checked.is_disjoint(&struck) && unchecked.is_disjoint(&struck),
        "a struck id is also listed as a rule of the package"
    );

    // The checked list is what the rule table describes and what the corpus gate enables.
    let described = crate::RuleSet::CORE
        .rules()
        .iter()
        .filter(|rule| rule.id.starts_with("multi-"))
        .map(|rule| rule.id)
        .collect::<BTreeSet<_>>();
    assert_eq!(
        described, checked,
        "the rule table and the checked list differ"
    );
    let enabled_rules = std::fs::read_to_string("validated-rules.txt")
        .expect("the corpus gate reads this file from the crate root");
    let enabled = enabled_rules
        .lines()
        .filter(|line| line.starts_with("multi-"))
        .collect::<BTreeSet<_>>();
    assert_eq!(
        enabled, checked,
        "validated-rules.txt and the checked list differ"
    );
    // A rule the crate does not check is not in the comparison set either: an id in
    // `validated-rules.txt` is one the corpus gate compares, and comparing a rule nothing reports
    // would be an empty check.
    for rule in UNCHECKED_RULES {
        assert!(
            !enabled_rules.contains(&format!("#{rule}")),
            "the unchecked rule {rule} is marked as documented-but-not-compared"
        );
    }
    // No struck id is described by the rule table: a descriptor for one would be accepted by
    // `check_rule_ids.py` for the five ids rules.csv happens to list, and would claim a rule the
    // released specification does not state.
    for rule in STRUCK_RULES {
        assert!(
            !described.contains(rule),
            "the struck id {rule} has a descriptor"
        );
    }
}

// -------------------------------------------------------------------------------------------
// One firing document per checked rule.
// -------------------------------------------------------------------------------------------

/// A document whose model holds the standard compartment and `body`.
///
/// The boilerplate is what makes a document readable at all: a model needs a compartment for its
/// species, and the package needs the declaration on the root. Every row of the firing table below
/// differs from a valid document in one place.
fn doc(body: &str) -> String {
    format!(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                xmlns:multi="http://www.sbml.org/sbml/level3/version1/multi/version1"
                level="3" version="1" multi:required="true">
             <model id="m">
               <listOfCompartments>
                 <compartment id="c" constant="true" multi:isType="false"/>
               </listOfCompartments>
               {body}
             </model>
           </sbml>"#
    )
}

/// A document with no compartment list, for the rows whose content is the compartment itself.
fn doc_without_compartments(body: &str) -> String {
    format!(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                xmlns:multi="http://www.sbml.org/sbml/level3/version1/multi/version1"
                level="3" version="1" multi:required="true">
             <model id="m">{body}</model>
           </sbml>"#
    )
}

/// A document whose root carries `attributes` instead of the declaration the package requires.
fn doc_with_root(attributes: &str) -> String {
    format!(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                xmlns:multi="http://www.sbml.org/sbml/level3/version1/multi/version1"
                level="3" version="1" {attributes}>
             <model id="m"/>
           </sbml>"#
    )
}

/// The species types a document needs so that a species may state its structure.
const SPECIES_TYPES: &str = r#"<multi:listOfSpeciesTypes>
                 <multi:bindingSiteSpeciesType multi:id="st">
                   <multi:listOfSpeciesFeatureTypes>
                     <multi:speciesFeatureType multi:id="f" multi:occur="1">
                       <multi:listOfPossibleSpeciesFeatureValues>
                         <multi:possibleSpeciesFeatureValue multi:id="v"/>
                       </multi:listOfPossibleSpeciesFeatureValues>
                     </multi:speciesFeatureType>
                   </multi:listOfSpeciesFeatureTypes>
                 </multi:bindingSiteSpeciesType>
               </multi:listOfSpeciesTypes>"#;

/// A species of the species type `st` with the given children, beside the species types it needs.
fn species_with(children: &str) -> String {
    format!(
        r#"<listOfSpecies>
             <species id="s" compartment="c" hasOnlySubstanceUnits="false"
                      boundaryCondition="false" constant="false" multi:speciesType="st">
               {children}
             </species>
           </listOfSpecies>
           {SPECIES_TYPES}"#
    )
}

/// The feature type `f` of the binding site species type `st`, with `attributes` on the feature type
/// and `values` as the content of its list of permitted values.
fn feature_type(attributes: &str, values: &str) -> String {
    format!(
        r#"<multi:listOfSpeciesTypes>
             <multi:bindingSiteSpeciesType multi:id="st">
               <multi:listOfSpeciesFeatureTypes>
                 <multi:speciesFeatureType multi:id="f" multi:occur="1" {attributes}>
                   <multi:listOfPossibleSpeciesFeatureValues>{values}</multi:listOfPossibleSpeciesFeatureValues>
                 </multi:speciesFeatureType>
               </multi:listOfSpeciesFeatureTypes>
             </multi:bindingSiteSpeciesType>
           </multi:listOfSpeciesTypes>"#
    )
}

/// A feature of the feature type `f` with the given attributes and children.
fn feature(attributes: &str, children: &str) -> String {
    format!(
        r#"<multi:speciesFeature multi:speciesFeatureType="f" multi:occur="1" {attributes}>{children}</multi:speciesFeature>"#
    )
}

/// The value list a feature needs to be valid.
const VALUES: &str = r#"<multi:listOfSpeciesFeatureValues>
                 <multi:speciesFeatureValue multi:value="v"/>
               </multi:listOfSpeciesFeatureValues>"#;

/// A `listOfSpeciesFeatures` that holds `content`.
fn features(content: &str) -> String {
    format!("<multi:listOfSpeciesFeatures>{content}</multi:listOfSpeciesFeatures>")
}

/// An outward binding site with the given attributes.
fn site(attributes: &str) -> String {
    format!(
        "<multi:listOfOutwardBindingSites><multi:outwardBindingSite {attributes}/></multi:listOfOutwardBindingSites>"
    )
}

/// A species type that holds `content` and the feature type a state needs.
fn species_type_with(content: &str) -> String {
    format!(
        r#"<multi:listOfSpeciesTypes>
             <multi:speciesType multi:id="st">
               <multi:listOfSpeciesFeatureTypes>
                 <multi:speciesFeatureType multi:id="f" multi:occur="1">
                   <multi:listOfPossibleSpeciesFeatureValues>
                     {content}
                   </multi:listOfPossibleSpeciesFeatureValues>
                 </multi:speciesFeatureType>
               </multi:listOfSpeciesFeatureTypes>
             </multi:speciesType>
           </multi:listOfSpeciesTypes>"#
    )
}

/// A species type with one component instance that carries `attributes`.
fn species_type_with_instance(attributes: &str) -> String {
    format!(
        r#"<multi:listOfSpeciesTypes>
             <multi:speciesType multi:id="st">
               <multi:listOfSpeciesTypeInstances>
                 <multi:speciesTypeInstance {attributes}></multi:speciesTypeInstance>
               </multi:listOfSpeciesTypeInstances>
             </multi:speciesType>
           </multi:listOfSpeciesTypes>"#
    )
}

/// A species type with one component index that carries `attributes`.
fn species_type_with_index(attributes: &str) -> String {
    format!(
        r#"<multi:listOfSpeciesTypes>
             <multi:speciesType multi:id="st">
               <multi:listOfSpeciesTypeComponentIndexes>
                 <multi:speciesTypeComponentIndex {attributes}></multi:speciesTypeComponentIndex>
               </multi:listOfSpeciesTypeComponentIndexes>
             </multi:speciesType>
           </multi:listOfSpeciesTypes>"#
    )
}

/// A species type with one bond that carries `attributes`.
fn species_type_with_bond(attributes: &str) -> String {
    format!(
        r#"<multi:listOfSpeciesTypes>
             <multi:speciesType multi:id="st">
               <multi:listOfInSpeciesTypeBonds>
                 <multi:inSpeciesTypeBond {attributes}></multi:inSpeciesTypeBond>
               </multi:listOfInSpeciesTypeBonds>
             </multi:speciesType>
           </multi:listOfSpeciesTypes>"#
    )
}

/// A reaction whose product species reference holds `content` as its component maps.
fn product_map(content: &str) -> String {
    format!(
        r#"<listOfSpecies>
             <species id="s" compartment="c" hasOnlySubstanceUnits="false"
                      boundaryCondition="false" constant="false" multi:speciesType="st"/>
           </listOfSpecies>
           <listOfReactions>
             <reaction id="r" reversible="false" fast="false">
               <listOfReactants>
                 <speciesReference id="sr1" species="s" constant="true"/>
               </listOfReactants>
               <listOfProducts>
                 <speciesReference id="sr2" species="s" constant="true">{content}</speciesReference>
               </listOfProducts>
             </reaction>
           </listOfReactions>"#
    )
}

/// A component map with the given attributes.
fn map(attributes: &str) -> String {
    format!(
        r#"<multi:listOfSpeciesTypeComponentMapsInProduct>
             <multi:speciesTypeComponentMapInProduct multi:reactant="r" multi:reactantComponent="st" multi:productComponent="st" {attributes}/>
           </multi:listOfSpeciesTypeComponentMapsInProduct>"#
    )
}

/// A reaction whose kinetic law mathematics carries a `ci` element with `attributes`.
fn kinetic_law(attributes: &str, symbol: &str) -> String {
    format!(
        r#"<listOfSpecies>
             <species id="s" compartment="c" hasOnlySubstanceUnits="false"
                      boundaryCondition="false" constant="false"/>
           </listOfSpecies>
           <listOfParameters>
             <parameter id="kon" constant="true"/>
           </listOfParameters>
           <listOfReactions>
             <reaction id="r" reversible="false" fast="false">
               <kineticLaw>
                 <math xmlns="http://www.w3.org/1998/Math/MathML">
                   <apply><times/><ci {attributes}>{symbol}</ci></apply>
                 </math>
               </kineticLaw>
             </reaction>
           </listOfReactions>"#
    )
}

/// The nineteen rows of the `SIdRef` syntax rules: each names the element the rule is about, and
/// gives the document that breaks it.
///
/// The value `1bad` is not an `SId`, which is what all nineteen rules require of their attribute.
fn sidref_rows() -> Vec<Firing> {
    vec![
        (
            "multi-10311",
            doc(
                r#"<multi:listOfSpeciesTypes><multi:speciesType multi:id="st" multi:compartment="1bad"/></multi:listOfSpeciesTypes>"#,
            ),
        ),
        (
            "multi-10312",
            doc(&species_type_with(
                r#"<multi:possibleSpeciesFeatureValue multi:id="v" multi:numericValue="1bad"/>"#,
            )),
        ),
        (
            "multi-10313",
            doc(&species_type_with_instance(
                r#"multi:id="i" multi:speciesType="1bad""#,
            )),
        ),
        (
            "multi-10314",
            doc(&species_type_with_instance(
                r#"multi:id="i" multi:speciesType="st" multi:compartmentReference="1bad""#,
            )),
        ),
        (
            "multi-10315",
            doc(&species_type_with_index(
                r#"multi:id="a" multi:component="1bad""#,
            )),
        ),
        (
            "multi-10316",
            doc(&species_type_with_index(
                r#"multi:id="a" multi:component="st" multi:identifyingParent="1bad""#,
            )),
        ),
        (
            "multi-10317",
            doc(&species_type_with_bond(
                r#"multi:bindingSite1="1bad" multi:bindingSite2="st""#,
            )),
        ),
        (
            "multi-10318",
            doc(&species_type_with_bond(
                r#"multi:bindingSite1="st" multi:bindingSite2="1bad""#,
            )),
        ),
        (
            "multi-10319",
            doc(&species_with("")
                .replace(r#"multi:speciesType="st""#, r#"multi:speciesType="1bad""#)),
        ),
        (
            "multi-10320",
            doc(&species_with(&site(
                r#"multi:component="1bad" multi:bindingStatus="unbound""#,
            ))),
        ),
        (
            "multi-10321",
            doc(&species_with(&features(&feature("", VALUES))).replace(
                r#"multi:speciesFeatureType="f""#,
                r#"multi:speciesFeatureType="1bad""#,
            )),
        ),
        (
            "multi-10322",
            doc(&species_with(&features(&feature(
                r#"multi:component="1bad""#,
                VALUES,
            )))),
        ),
        (
            "multi-10323",
            doc(&species_with(&features(&feature("", VALUES)))
                .replace(r#"multi:value="v""#, r#"multi:value="1bad""#)),
        ),
        (
            "multi-10324",
            doc(r#"<listOfSpecies>
                    <species id="s" compartment="c" hasOnlySubstanceUnits="false"
                             boundaryCondition="false" constant="false"/>
                  </listOfSpecies>
                  <listOfReactions>
                    <reaction id="r" reversible="false" fast="false">
                      <listOfReactants>
                        <speciesReference species="s" constant="true" multi:compartmentReference="1bad"/>
                      </listOfReactants>
                    </reaction>
                  </listOfReactions>"#),
        ),
        (
            "multi-10325",
            doc(&product_map(&map(r#"multi:foo="bar""#))
                .replace(r#"multi:reactant="r""#, r#"multi:reactant="1bad""#)),
        ),
        (
            "multi-10326",
            doc(&product_map(&map("")).replace(
                r#"multi:reactantComponent="st""#,
                r#"multi:reactantComponent="1bad""#,
            )),
        ),
        (
            "multi-10327",
            doc(&product_map(&map("")).replace(
                r#"multi:productComponent="st""#,
                r#"multi:productComponent="1bad""#,
            )),
        ),
        (
            "multi-10328",
            doc_without_compartments(
                r#"<listOfCompartments>
                     <compartment id="c" constant="true" multi:isType="false" multi:compartmentType="1bad"/>
                   </listOfCompartments>"#,
            ),
        ),
        (
            "multi-10329",
            doc_without_compartments(
                r#"<listOfCompartments>
                     <compartment id="c" constant="true" multi:isType="false">
                       <multi:listOfCompartmentReferences>
                         <multi:compartmentReference multi:compartment="1bad"/>
                       </multi:listOfCompartmentReferences>
                     </compartment>
                   </listOfCompartments>"#,
            ),
        ),
    ]
}

/// One row of the firing table: the rule, and the document that breaks it.
type Firing = (&'static str, String);

/// A document per checked rule.
///
/// The table has one row per id, and the test below asserts that its length is the number of checked
/// rules, so a row that is silently dropped fails. Each document breaks its rule in the smallest way
/// the specification's sentence allows; the assertion is `contains` for the rule, and the base
/// document is checked to report nothing, so a row whose document breaks a second rule is a defect
/// the next reader will see in the list of ids the row reports.
fn firing_table() -> Vec<Firing> {
    let mut rows: Vec<Firing> = vec![
        (
            "multi-20102",
            doc_with_root(r#"multi:required="someString""#),
        ),
        ("multi-20103", doc_with_root(r#"multi:required="false""#)),
        // The model and its list of species types.
        (
            "multi-20201",
            doc(&format!("{SPECIES_TYPES}{SPECIES_TYPES}")),
        ),
        (
            "multi-20203",
            doc(r#"<multi:listOfSpeciesTypes multi:foo="bar"/>"#),
        ),
        (
            "multi-20204",
            doc(
                r#"<multi:listOfSpeciesTypes><parameter id="p" constant="true"/></multi:listOfSpeciesTypes>"#,
            ),
        ),
        // The compartment.
        (
            "multi-20301",
            doc_without_compartments(
                r#"<listOfCompartments>
                     <compartment id="c" constant="true" multi:isType="false" multi:foo="bar"/>
                   </listOfCompartments>"#,
            ),
        ),
        (
            "multi-20302",
            doc_without_compartments(
                r#"<listOfCompartments>
                     <compartment id="c" constant="true" multi:isType="someString"/>
                   </listOfCompartments>"#,
            ),
        ),
        (
            "multi-20303",
            doc_without_compartments(
                r#"<listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>"#,
            ),
        ),
        (
            "multi-20306",
            doc_without_compartments(
                r#"<listOfCompartments>
                     <compartment id="c" constant="true" multi:isType="false">
                       <multi:listOfCompartmentReferences>
                         <multi:compartmentReference multi:compartment="c"/>
                       </multi:listOfCompartmentReferences>
                       <multi:listOfCompartmentReferences>
                         <multi:compartmentReference multi:compartment="c"/>
                       </multi:listOfCompartmentReferences>
                     </compartment>
                   </listOfCompartments>"#,
            ),
        ),
        (
            "multi-20307",
            doc_without_compartments(
                r#"<listOfCompartments>
                     <compartment id="c" constant="true" multi:isType="false">
                       <multi:listOfCompartmentReferences/>
                     </compartment>
                   </listOfCompartments>"#,
            ),
        ),
        (
            "multi-20308",
            doc_without_compartments(
                r#"<listOfCompartments>
                     <compartment id="c" constant="true" multi:isType="false">
                       <multi:listOfCompartmentReferences multi:foo="bar"/>
                     </compartment>
                   </listOfCompartments>"#,
            ),
        ),
        (
            "multi-20309",
            doc_without_compartments(
                r#"<listOfCompartments>
                     <compartment id="c" constant="true" multi:isType="false">
                       <multi:listOfCompartmentReferences>
                         <parameter id="p" constant="true"/>
                       </multi:listOfCompartmentReferences>
                     </compartment>
                   </listOfCompartments>"#,
            ),
        ),
        // The species type.
        (
            "multi-20401",
            doc(
                r#"<multi:listOfSpeciesTypes><multi:speciesType multi:id="st" id="core"/></multi:listOfSpeciesTypes>"#,
            ),
        ),
        (
            "multi-20402",
            doc(r#"<multi:listOfSpeciesTypes>
                    <multi:speciesType multi:id="st"><parameter id="p" constant="true"/></multi:speciesType>
                  </multi:listOfSpeciesTypes>"#),
        ),
        (
            "multi-20403",
            doc(
                r#"<multi:listOfSpeciesTypes><multi:speciesType multi:foo="bar"/></multi:listOfSpeciesTypes>"#,
            ),
        ),
        (
            "multi-20405",
            doc(r#"<multi:listOfSpeciesTypes>
                    <multi:speciesType multi:id="st"><multi:listOfSpeciesFeatureTypes/></multi:speciesType>
                  </multi:listOfSpeciesTypes>"#),
        ),
        (
            "multi-20406",
            doc(r#"<multi:listOfSpeciesTypes>
                    <multi:speciesType multi:id="st">
                      <multi:listOfSpeciesFeatureTypes>
                        <multi:speciesFeatureType multi:id="f" multi:occur="1">
                          <multi:listOfPossibleSpeciesFeatureValues>
                            <multi:possibleSpeciesFeatureValue multi:id="v"/>
                          </multi:listOfPossibleSpeciesFeatureValues>
                        </multi:speciesFeatureType>
                      </multi:listOfSpeciesFeatureTypes>
                      <multi:listOfSpeciesFeatureTypes>
                        <multi:speciesFeatureType multi:id="g" multi:occur="1">
                          <multi:listOfPossibleSpeciesFeatureValues>
                            <multi:possibleSpeciesFeatureValue multi:id="w"/>
                          </multi:listOfPossibleSpeciesFeatureValues>
                        </multi:speciesFeatureType>
                      </multi:listOfSpeciesFeatureTypes>
                    </multi:speciesType>
                  </multi:listOfSpeciesTypes>"#),
        ),
        (
            "multi-20407",
            doc(r#"<multi:listOfSpeciesTypes>
                    <multi:speciesType multi:id="st">
                      <multi:listOfSpeciesFeatureTypes>
                        <multi:speciesTypeInstance multi:id="i" multi:speciesType="st"/>
                      </multi:listOfSpeciesFeatureTypes>
                    </multi:speciesType>
                  </multi:listOfSpeciesTypes>"#),
        ),
        (
            "multi-20408",
            doc(r#"<multi:listOfSpeciesTypes>
                    <multi:speciesType multi:id="st"><multi:listOfSpeciesFeatureTypes multi:foo="bar"/></multi:speciesType>
                  </multi:listOfSpeciesTypes>"#),
        ),
        (
            "multi-20409",
            doc(r#"<multi:listOfSpeciesTypes>
                    <multi:speciesType multi:id="st">
                      <multi:listOfSpeciesTypeInstances>
                        <multi:speciesTypeInstance multi:id="i" multi:speciesType="st"/>
                      </multi:listOfSpeciesTypeInstances>
                      <multi:listOfSpeciesTypeInstances>
                        <multi:speciesTypeInstance multi:id="j" multi:speciesType="st"/>
                      </multi:listOfSpeciesTypeInstances>
                    </multi:speciesType>
                  </multi:listOfSpeciesTypes>"#),
        ),
        (
            "multi-20410",
            doc(r#"<multi:listOfSpeciesTypes>
                    <multi:speciesType multi:id="st">
                      <multi:listOfSpeciesTypeInstances><parameter id="p" constant="true"/></multi:listOfSpeciesTypeInstances>
                    </multi:speciesType>
                  </multi:listOfSpeciesTypes>"#),
        ),
        (
            "multi-20411",
            doc(r#"<multi:listOfSpeciesTypes>
                    <multi:speciesType multi:id="st"><multi:listOfSpeciesTypeInstances multi:foo="bar"/></multi:speciesType>
                  </multi:listOfSpeciesTypes>"#),
        ),
        (
            "multi-20412",
            doc(r#"<multi:listOfSpeciesTypes>
                    <multi:speciesType multi:id="st">
                      <multi:listOfSpeciesTypeComponentIndexes>
                        <multi:speciesTypeComponentIndex multi:id="a" multi:component="st"/>
                      </multi:listOfSpeciesTypeComponentIndexes>
                      <multi:listOfSpeciesTypeComponentIndexes>
                        <multi:speciesTypeComponentIndex multi:id="b" multi:component="st"/>
                      </multi:listOfSpeciesTypeComponentIndexes>
                    </multi:speciesType>
                  </multi:listOfSpeciesTypes>"#),
        ),
        (
            "multi-20413",
            doc(r#"<multi:listOfSpeciesTypes>
                    <multi:speciesType multi:id="st">
                      <multi:listOfSpeciesTypeComponentIndexes><parameter id="p" constant="true"/></multi:listOfSpeciesTypeComponentIndexes>
                    </multi:speciesType>
                  </multi:listOfSpeciesTypes>"#),
        ),
        (
            "multi-20414",
            doc(r#"<multi:listOfSpeciesTypes>
                    <multi:speciesType multi:id="st"><multi:listOfSpeciesTypeComponentIndexes multi:foo="bar"/></multi:speciesType>
                  </multi:listOfSpeciesTypes>"#),
        ),
        (
            "multi-20415",
            doc(r#"<multi:listOfSpeciesTypes>
                    <multi:speciesType multi:id="st">
                      <multi:listOfInSpeciesTypeBonds>
                        <multi:inSpeciesTypeBond multi:bindingSite1="st" multi:bindingSite2="st"/>
                      </multi:listOfInSpeciesTypeBonds>
                      <multi:listOfInSpeciesTypeBonds>
                        <multi:inSpeciesTypeBond multi:bindingSite1="st" multi:bindingSite2="st"/>
                      </multi:listOfInSpeciesTypeBonds>
                    </multi:speciesType>
                  </multi:listOfSpeciesTypes>"#),
        ),
        (
            "multi-20416",
            doc(r#"<multi:listOfSpeciesTypes>
                    <multi:speciesType multi:id="st">
                      <multi:listOfInSpeciesTypeBonds><parameter id="p" constant="true"/></multi:listOfInSpeciesTypeBonds>
                    </multi:speciesType>
                  </multi:listOfSpeciesTypes>"#),
        ),
        (
            "multi-20417",
            doc(r#"<multi:listOfSpeciesTypes>
                    <multi:speciesType multi:id="st"><multi:listOfInSpeciesTypeBonds multi:foo="bar"/></multi:speciesType>
                  </multi:listOfSpeciesTypes>"#),
        ),
        // The feature type, and the values it permits.
        ("multi-20601", doc(&feature_type(r#"id="core""#, ""))),
        (
            "multi-20602",
            doc(r#"<multi:listOfSpeciesTypes>
                    <multi:bindingSiteSpeciesType multi:id="st">
                      <multi:listOfSpeciesFeatureTypes>
                        <multi:speciesFeatureType multi:id="f" multi:occur="1">
                          <parameter id="p" constant="true"/>
                          <multi:listOfPossibleSpeciesFeatureValues>
                            <multi:possibleSpeciesFeatureValue multi:id="v"/>
                          </multi:listOfPossibleSpeciesFeatureValues>
                        </multi:speciesFeatureType>
                      </multi:listOfSpeciesFeatureTypes>
                    </multi:bindingSiteSpeciesType>
                  </multi:listOfSpeciesTypes>"#),
        ),
        ("multi-20603", doc(&feature_type(r#"multi:foo="bar""#, ""))),
        (
            "multi-20604",
            doc(r#"<multi:listOfSpeciesTypes>
                    <multi:bindingSiteSpeciesType multi:id="st">
                      <multi:listOfSpeciesFeatureTypes>
                        <multi:speciesFeatureType multi:id="f" multi:occur="one">
                          <multi:listOfPossibleSpeciesFeatureValues>
                            <multi:possibleSpeciesFeatureValue multi:id="v"/>
                          </multi:listOfPossibleSpeciesFeatureValues>
                        </multi:speciesFeatureType>
                      </multi:listOfSpeciesFeatureTypes>
                    </multi:bindingSiteSpeciesType>
                  </multi:listOfSpeciesTypes>"#),
        ),
        //  The rule states `positiveInteger`, and `0` is what the package's own pass documents
        //  write, so the bound that is checked is the sign: a negative occurrence count is reported
        //  under the rule that states the type, on both classes that hold the attribute.
        (
            "multi-20604",
            doc(r#"<multi:listOfSpeciesTypes>
                    <multi:bindingSiteSpeciesType multi:id="st">
                      <multi:listOfSpeciesFeatureTypes>
                        <multi:speciesFeatureType multi:id="f" multi:occur="-1"/>
                      </multi:listOfSpeciesFeatureTypes>
                    </multi:bindingSiteSpeciesType>
                  </multi:listOfSpeciesTypes>"#),
        ),
        (
            "multi-21405",
            doc(&format!(
                "{}{}",
                species_with(
                    r#"<multi:listOfSpeciesFeatures><multi:speciesFeature multi:speciesFeatureType="f" multi:occur="-1"/></multi:listOfSpeciesFeatures>"#
                ),
                species_type_with_instance(r#"multi:id="i" multi:speciesType="st""#)
            )),
        ),
        (
            "multi-20605",
            doc(r#"<multi:listOfSpeciesTypes>
                    <multi:bindingSiteSpeciesType multi:id="st">
                      <multi:listOfSpeciesFeatureTypes>
                        <multi:speciesFeatureType multi:id="f" multi:occur="1">
                          <multi:listOfPossibleSpeciesFeatureValues>
                            <multi:possibleSpeciesFeatureValue multi:id="v"/>
                          </multi:listOfPossibleSpeciesFeatureValues>
                          <multi:listOfPossibleSpeciesFeatureValues>
                            <multi:possibleSpeciesFeatureValue multi:id="w"/>
                          </multi:listOfPossibleSpeciesFeatureValues>
                        </multi:speciesFeatureType>
                      </multi:listOfSpeciesFeatureTypes>
                    </multi:bindingSiteSpeciesType>
                  </multi:listOfSpeciesTypes>"#),
        ),
        (
            "multi-20606",
            doc(&feature_type("", "").replace(
                "<multi:listOfPossibleSpeciesFeatureValues>",
                r#"<multi:listOfPossibleSpeciesFeatureValues multi:foo="bar">"#,
            )),
        ),
        (
            "multi-20607",
            doc(&feature_type("", r#"<parameter id="p" constant="true"/>"#)),
        ),
        ("multi-20608", doc(&feature_type("", ""))),
        // The permitted value.
        (
            "multi-20701",
            doc(&species_type_with(
                r#"<multi:possibleSpeciesFeatureValue multi:id="v" id="core"/>"#,
            )),
        ),
        (
            "multi-20702",
            doc(&species_type_with(
                r#"<multi:possibleSpeciesFeatureValue multi:id="v"><parameter id="p" constant="true"/></multi:possibleSpeciesFeatureValue>"#,
            )),
        ),
        (
            "multi-20703",
            doc(&species_type_with(
                r#"<multi:possibleSpeciesFeatureValue/>"#,
            )),
        ),
        // The component instance.
        (
            "multi-20801",
            doc(&species_type_with_instance(
                r#"multi:id="i" multi:speciesType="st" id="core""#,
            )),
        ),
        (
            "multi-20802",
            doc(
                &species_type_with_instance(r#"multi:id="i" multi:speciesType="st""#).replace(
                    "</multi:speciesTypeInstance>",
                    "<parameter id=\"p\" constant=\"true\"/></multi:speciesTypeInstance>",
                ),
            ),
        ),
        (
            "multi-20803",
            doc(&species_type_with_instance(r#"multi:id="i""#)),
        ),
        // The component index.
        (
            "multi-20901",
            doc(&species_type_with_index(
                r#"multi:id="a" multi:component="st" id="core""#,
            )),
        ),
        (
            "multi-20902",
            doc(
                &species_type_with_index(r#"multi:id="a" multi:component="st""#).replace(
                    "</multi:speciesTypeComponentIndex>",
                    "<parameter id=\"p\" constant=\"true\"/></multi:speciesTypeComponentIndex>",
                ),
            ),
        ),
        (
            "multi-20903",
            doc(&species_type_with_index(r#"multi:id="a""#)),
        ),
        // The bond.
        (
            "multi-21101",
            doc(&species_type_with_bond(
                r#"multi:bindingSite1="st" multi:bindingSite2="st" id="core""#,
            )),
        ),
        (
            "multi-21102",
            doc(
                &species_type_with_bond(r#"multi:bindingSite1="st" multi:bindingSite2="st""#)
                    .replace(
                        "</multi:inSpeciesTypeBond>",
                        "<parameter id=\"p\" constant=\"true\"/></multi:inSpeciesTypeBond>",
                    ),
            ),
        ),
        (
            "multi-21103",
            doc(&species_type_with_bond(r#"multi:bindingSite1="st""#)),
        ),
        // The species and its lists.
        (
            "multi-21201",
            doc(&species_with("").replace(r#"multi:speciesType="st""#, r#"multi:foo="bar""#)),
        ),
        (
            "multi-21203",
            doc(&species_with(r#"<multi:listOfOutwardBindingSites/>"#)),
        ),
        (
            "multi-21204",
            doc(&species_with(
                r#"<multi:listOfOutwardBindingSites multi:foo="bar"/>"#,
            )),
        ),
        (
            "multi-21205",
            doc(&species_with(
                r#"<multi:listOfOutwardBindingSites><parameter id="p" constant="true"/></multi:listOfOutwardBindingSites>"#,
            )),
        ),
        (
            "multi-21206",
            doc(&species_with(
                r#"<multi:listOfSpeciesFeatures multi:foo="bar"/>"#,
            )),
        ),
        (
            "multi-21207",
            doc(&species_with(
                r#"<multi:listOfSpeciesFeatures>
                     <multi:subListOfSpeciesFeatures multi:relation="and" multi:foo="bar"/>
                   </multi:listOfSpeciesFeatures>"#,
            )),
        ),
        (
            "multi-21208",
            doc(&species_with(
                r#"<multi:listOfSpeciesFeatures>
                     <multi:subListOfSpeciesFeatures multi:relation="xor"/>
                   </multi:listOfSpeciesFeatures>"#,
            )),
        ),
        (
            "multi-21209",
            doc(&species_with(
                r#"<multi:listOfSpeciesFeatures><parameter id="p" constant="true"/></multi:listOfSpeciesFeatures>"#,
            )),
        ),
        (
            "multi-21210",
            doc(&species_with(
                r#"<multi:listOfSpeciesFeatures>
                     <multi:subListOfSpeciesFeatures multi:relation="and" id="core"/>
                   </multi:listOfSpeciesFeatures>"#,
            )),
        ),
        (
            "multi-21211",
            doc(&species_with(
                r#"<multi:listOfSpeciesFeatures>
                     <multi:subListOfSpeciesFeatures multi:relation="and">
                       <parameter id="p" constant="true"/>
                     </multi:subListOfSpeciesFeatures>
                   </multi:listOfSpeciesFeatures>"#,
            )),
        ),
        // The outward binding site.
        (
            "multi-21301",
            doc(&species_with(&site(
                r#"multi:component="st" multi:bindingStatus="unbound" id="core""#,
            ))),
        ),
        (
            "multi-21302",
            doc(&species_with(
                r#"<multi:listOfOutwardBindingSites>
                     <multi:outwardBindingSite multi:component="st" multi:bindingStatus="unbound">
                       <parameter id="p" constant="true"/>
                     </multi:outwardBindingSite>
                   </multi:listOfOutwardBindingSites>"#,
            )),
        ),
        (
            "multi-21303",
            doc(&species_with(&site(
                r#"multi:component="st" multi:bindingStatus="unbound" multi:foo="bar""#,
            ))),
        ),
        (
            "multi-21304",
            doc(&species_with(&site(
                r#"multi:component="st" multi:bindingStatus="nonsense""#,
            ))),
        ),
        // The feature and its values.
        (
            "multi-21401",
            doc(&species_with(&features(&feature(
                r#"multi:component="st" id="core""#,
                VALUES,
            )))),
        ),
        (
            "multi-21402",
            doc(&species_with(&features(&feature(
                "",
                &format!("{VALUES}<parameter id=\"p\" constant=\"true\"/>"),
            )))),
        ),
        (
            "multi-21403",
            doc(&species_with(&features(&feature(
                r#"multi:foo="bar""#,
                VALUES,
            )))),
        ),
        (
            "multi-21405",
            doc(&species_with(&features(
                &feature("", VALUES).replace(r#"multi:occur="1""#, r#"multi:occur="one""#),
            ))),
        ),
        (
            "multi-21407",
            doc(&species_with(&features(&feature(
                "",
                &format!("{VALUES}{VALUES}"),
            )))),
        ),
        (
            "multi-21408",
            doc(&species_with(&features(&feature(
                "",
                r#"<multi:listOfSpeciesFeatureValues/>"#,
            )))),
        ),
        (
            "multi-21409",
            doc(&species_with(&features(&feature(
                "",
                r#"<multi:listOfSpeciesFeatureValues multi:foo="bar"/>"#,
            )))),
        ),
        (
            "multi-21410",
            doc(&species_with(&features(&feature(
                "",
                r#"<multi:listOfSpeciesFeatureValues><parameter id="p" constant="true"/></multi:listOfSpeciesFeatureValues>"#,
            )))),
        ),
        // The feature value.
        (
            "multi-21501",
            doc(&species_with(&features(&feature(
                "",
                r#"<multi:listOfSpeciesFeatureValues><multi:speciesFeatureValue multi:value="v" id="core"/></multi:listOfSpeciesFeatureValues>"#,
            )))),
        ),
        (
            "multi-21502",
            doc(&species_with(&features(&feature(
                "",
                r#"<multi:listOfSpeciesFeatureValues>
                     <multi:speciesFeatureValue multi:value="v"><parameter id="p" constant="true"/></multi:speciesFeatureValue>
                   </multi:listOfSpeciesFeatureValues>"#,
            )))),
        ),
        (
            "multi-21503",
            doc(&species_with(&features(&feature(
                "",
                r#"<multi:listOfSpeciesFeatureValues><multi:speciesFeatureValue/></multi:listOfSpeciesFeatureValues>"#,
            )))),
        ),
        // The reaction inside a species.
        (
            "multi-21601",
            doc(r#"<listOfReactions>
                    <multi:intraSpeciesReaction id="r" reversible="false" fast="false" multi:foo="bar"/>
                  </listOfReactions>"#),
        ),
        // The species reference.
        (
            "multi-21701",
            doc(r#"<listOfSpecies>
                    <species id="s" compartment="c" hasOnlySubstanceUnits="false"
                             boundaryCondition="false" constant="false"/>
                  </listOfSpecies>
                  <listOfReactions>
                    <reaction id="r" reversible="false" fast="false">
                      <listOfReactants>
                        <speciesReference species="s" constant="true" multi:foo="bar"/>
                      </listOfReactants>
                    </reaction>
                  </listOfReactions>"#),
        ),
        // The component map of a product.
        (
            "multi-21801",
            doc(&product_map(
                r#"<multi:listOfSpeciesTypeComponentMapsInProduct/>"#,
            )),
        ),
        (
            "multi-21802",
            doc(&product_map(
                r#"<multi:listOfSpeciesTypeComponentMapsInProduct multi:foo="bar"/>"#,
            )),
        ),
        (
            "multi-21803",
            doc(&product_map(
                r#"<multi:listOfSpeciesTypeComponentMapsInProduct><parameter id="p" constant="true"/></multi:listOfSpeciesTypeComponentMapsInProduct>"#,
            )),
        ),
        ("multi-21901", doc(&product_map(&map(r#"id="core""#)))),
        (
            "multi-21902",
            doc(&product_map(
                r#"<multi:listOfSpeciesTypeComponentMapsInProduct>
                     <multi:speciesTypeComponentMapInProduct multi:reactant="r" multi:reactantComponent="st" multi:productComponent="st">
                       <parameter id="p" constant="true"/>
                     </multi:speciesTypeComponentMapInProduct>
                   </multi:listOfSpeciesTypeComponentMapsInProduct>"#,
            )),
        ),
        ("multi-21903", doc(&product_map(&map(r#"multi:foo="bar""#)))),
        // The compartment reference.
        (
            "multi-22001",
            doc_without_compartments(
                r#"<listOfCompartments>
                     <compartment id="c" constant="true" multi:isType="false">
                       <multi:listOfCompartmentReferences>
                         <multi:compartmentReference multi:compartment="c" id="core"/>
                       </multi:listOfCompartmentReferences>
                     </compartment>
                   </listOfCompartments>"#,
            ),
        ),
        (
            "multi-22002",
            doc_without_compartments(
                r#"<listOfCompartments>
                     <compartment id="c" constant="true" multi:isType="false">
                       <multi:listOfCompartmentReferences>
                         <multi:compartmentReference multi:compartment="c">
                           <parameter id="p" constant="true"/>
                         </multi:compartmentReference>
                       </multi:listOfCompartmentReferences>
                     </compartment>
                   </listOfCompartments>"#,
            ),
        ),
        (
            "multi-22003",
            doc_without_compartments(
                r#"<listOfCompartments>
                     <compartment id="c" constant="true" multi:isType="false">
                       <multi:listOfCompartmentReferences><multi:compartmentReference/></multi:listOfCompartmentReferences>
                     </compartment>
                   </listOfCompartments>"#,
            ),
        ),
        // The MathML extension, and the identifier syntax of the package.
        (
            "multi-10201",
            doc(&kinetic_law(r#"multi:foo="bar""#, "kon")),
        ),
        (
            "multi-10203",
            doc(&kinetic_law(
                r#"multi:representationType="nonsense""#,
                "kon",
            )),
        ),
        (
            "multi-10302",
            doc(
                r#"<multi:listOfSpeciesTypes><multi:speciesType multi:id="1bad"/></multi:listOfSpeciesTypes>"#,
            ),
        ),
    ];
    rows.extend(sidref_rows());
    rows
}

/// The base document of the table reports nothing: the negative case of every row.
#[test]
fn the_base_document_of_the_firing_table_is_valid() {
    let children = format!(
        "{}{}",
        features(&feature(r#"multi:component="st""#, VALUES)),
        site(r#"multi:component="st" multi:bindingStatus="unbound""#)
    );
    let document = doc(&species_with(&children));
    let issues = Sbml::read_str(&document)
        .expect("The base document is well formed.")
        .validate()
        .expect("This validation is not cancelled.");
    assert!(issues.is_empty(), "The base document reports {issues:?}");
}

/// Every checked rule fires on its own document, and the table has one row per checked rule.
#[test]
fn every_checked_rule_fires() {
    let mut table = firing_table();
    table.extend(pass_firing_table());
    //  Every checked rule has at least one document, and the table holds no rule that is not
    //  checked. The row count is larger than the checked count on purpose: the two `occur` rules have
    //  a second document for the negative count, which is the case that tells the sign check from the
    //  syntax check.
    assert!(
        table.len() >= CHECKED_RULES.len(),
        "the firing table has {} rows for {} checked rules",
        table.len(),
        CHECKED_RULES.len()
    );
    let mut reported = BTreeSet::new();
    let mut missing = Vec::new();
    for (rule, document) in table {
        let issues = Sbml::read_str(&document)
            .unwrap_or_else(|error| panic!("{rule}: the document is well formed: {error}"))
            .validate()
            .expect("This validation is not cancelled.");
        let rules = issues
            .into_iter()
            .map(|issue| issue.rule().to_string())
            .collect::<BTreeSet<_>>();
        if !rules.contains(rule) {
            missing.push((rule, rules));
        }
        reported.insert(rule);
    }
    assert!(
        missing.is_empty(),
        "These rules did not fire on their own document: {missing:?}"
    );
    // The other direction: the table covers the checked list, so no checked rule is untested.
    assert_eq!(
        reported,
        CHECKED_RULES.iter().copied().collect::<BTreeSet<_>>(),
        "the firing table does not cover the checked list"
    );
}

// -------------------------------------------------------------------------------------------

/// A species type with two binding sites and one bond between them, with the bond written as given.
fn bond_document(bond: &str) -> String {
    format!(
        r#"<multi:listOfSpeciesTypes>
             <multi:bindingSiteSpeciesType multi:id="bst1"/>
             <multi:bindingSiteSpeciesType multi:id="bst2"/>
             <multi:speciesType multi:id="st">
               <multi:listOfSpeciesTypeInstances>
                 <multi:speciesTypeInstance multi:id="s1" multi:speciesType="bst1"/>
                 <multi:speciesTypeInstance multi:id="s2" multi:speciesType="bst2"/>
               </multi:listOfSpeciesTypeInstances>
               <multi:listOfInSpeciesTypeBonds>
                 <multi:inSpeciesTypeBond {bond}/>
               </multi:listOfInSpeciesTypeBonds>
             </multi:speciesType>
           </multi:listOfSpeciesTypes>"#
    )
}

/// A document whose root declares the package and does not write `multi:required`.
fn root_without_required() -> String {
    r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
              xmlns:multi="http://www.sbml.org/sbml/level3/version1/multi/version1"
              level="3" version="1">
         <model id="m">
           <listOfCompartments>
             <compartment id="c" constant="true" multi:isType="false"/>
           </listOfCompartments>
         </model>
       </sbml>"#
        .to_string()
}

/// The species type `st` with one binding site component `bst` and one feature type `ft`.
fn species_type_st() -> String {
    r#"<multi:listOfSpeciesTypes>
         <multi:bindingSiteSpeciesType multi:id="bst"/>
         <multi:speciesType multi:id="st">
           <multi:listOfSpeciesFeatureTypes>
             <multi:speciesFeatureType multi:id="ft" multi:occur="1">
               <multi:listOfPossibleSpeciesFeatureValues>
                 <multi:possibleSpeciesFeatureValue multi:id="v1"/>
               </multi:listOfPossibleSpeciesFeatureValues>
             </multi:speciesFeatureType>
           </multi:listOfSpeciesFeatureTypes>
           <multi:listOfSpeciesTypeInstances>
             <multi:speciesTypeInstance multi:id="bst" multi:speciesType="bst"/>
           </multi:listOfSpeciesTypeInstances>
         </multi:speciesType>
       </multi:listOfSpeciesTypes>"#
        .to_string()
}

// One firing document per rule of the package's document pass.
// -------------------------------------------------------------------------------------------

/// The firing documents of the rules that need a second element (`crate::multi::validation`).
///
/// Each row is a whole document: the pass reads the references between the objects of one model, so
/// the document has to hold both sides of the reference that is broken.
fn pass_firing_table() -> Vec<(&'static str, String)> {
    let species = |content: &str| species_with(content);
    vec![
        //  multi-10202: a `ci` names a species reference of its own reaction.
        (
            "multi-10202",
            doc(r#"<listOfSpecies>
                     <species id="s" compartment="c" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/>
                   </listOfSpecies>
                   <listOfReactions>
                     <reaction id="r" reversible="false" fast="false">
                       <listOfReactants><speciesReference id="sr1" species="s" constant="true"/></listOfReactants>
                       <kineticLaw>
                         <math xmlns="http://www.w3.org/1998/Math/MathML">
                           <apply><times/><ci multi:speciesReference="nope"/><cn>1</cn></apply>
                         </math>
                       </kineticLaw>
                     </reaction>
                   </listOfReactions>"#),
        ),
        //  multi-10301: two species types with one identifier.
        (
            "multi-10301",
            doc(r#"<multi:listOfSpeciesTypes>
                     <multi:bindingSiteSpeciesType multi:id="st"/>
                     <multi:bindingSiteSpeciesType multi:id="st"/>
                   </multi:listOfSpeciesTypes>"#),
        ),
        //  multi-10304: one identifier twice inside one species type.
        (
            "multi-10304",
            doc(&species_type_with_instance(r#"multi:id="i" multi:speciesType="st""#).replace(
                "</multi:listOfSpeciesTypeInstances>",
                r#"<multi:speciesTypeInstance multi:id="i" multi:speciesType="st"/></multi:listOfSpeciesTypeInstances>"#,
            )),
        ),
        //  multi-10305: one identifier twice inside one species type (component indexes).
        (
            "multi-10305",
            doc(&species_type_with_index(r#"multi:id="i" multi:component="st""#).replace(
                "</multi:listOfSpeciesTypeComponentIndexes>",
                r#"<multi:speciesTypeComponentIndex multi:id="i" multi:component="st"/></multi:listOfSpeciesTypeComponentIndexes>"#,
            )),
        ),
        //  multi-10306: one identifier twice inside one species type.
        (
            "multi-10306",
            doc(&species_type_with_bond(
                r#"multi:id="b" multi:bindingSite1="bst1" multi:bindingSite2="bst2""#,
            )
            .replace(
                "</multi:listOfInSpeciesTypeBonds>",
                r#"<multi:inSpeciesTypeBond multi:id="b" multi:bindingSite1="s1" multi:bindingSite2="s2"/></multi:listOfInSpeciesTypeBonds>"#,
            )),
        ),
        //  multi-10307: one identifier twice inside one list of feature types.
        (
            "multi-10307",
            doc(r#"<multi:listOfSpeciesTypes>
                     <multi:bindingSiteSpeciesType multi:id="st">
                       <multi:listOfSpeciesFeatureTypes>
                         <multi:speciesFeatureType multi:id="f" multi:occur="1">
                           <multi:listOfPossibleSpeciesFeatureValues>
                             <multi:possibleSpeciesFeatureValue multi:id="v"/>
                           </multi:listOfPossibleSpeciesFeatureValues>
                         </multi:speciesFeatureType>
                         <multi:speciesFeatureType multi:id="f" multi:occur="1">
                           <multi:listOfPossibleSpeciesFeatureValues>
                             <multi:possibleSpeciesFeatureValue multi:id="w"/>
                           </multi:listOfPossibleSpeciesFeatureValues>
                         </multi:speciesFeatureType>
                       </multi:listOfSpeciesFeatureTypes>
                     </multi:bindingSiteSpeciesType>
                   </multi:listOfSpeciesTypes>"#),
        ),
        //  multi-10308: one identifier twice among the sub-lists of one species (the document is a
        //  sub-list of features, not a list of component indexes).
        (
            "multi-10308",
            doc(&species(&features(
                r#"<multi:subListOfSpeciesFeatures multi:id="g" multi:relation="not">
                     <multi:speciesFeature multi:speciesFeatureType="f" multi:occur="1">
                       <multi:listOfSpeciesFeatureValues><multi:speciesFeatureValue multi:value="v"/></multi:listOfSpeciesFeatureValues>
                     </multi:speciesFeature>
                     <multi:speciesFeature multi:speciesFeatureType="f" multi:occur="1">
                       <multi:listOfSpeciesFeatureValues><multi:speciesFeatureValue multi:value="v"/></multi:listOfSpeciesFeatureValues>
                     </multi:speciesFeature>
                   </multi:subListOfSpeciesFeatures>
                   <multi:subListOfSpeciesFeatures multi:id="g" multi:relation="not">
                     <multi:speciesFeature multi:speciesFeatureType="f" multi:occur="1">
                       <multi:listOfSpeciesFeatureValues><multi:speciesFeatureValue multi:value="v"/></multi:listOfSpeciesFeatureValues>
                     </multi:speciesFeature>
                     <multi:speciesFeature multi:speciesFeatureType="f" multi:occur="1">
                       <multi:listOfSpeciesFeatureValues><multi:speciesFeatureValue multi:value="v"/></multi:listOfSpeciesFeatureValues>
                     </multi:speciesFeature>
                   </multi:subListOfSpeciesFeatures>"#,
            ))),
        ),
        //  multi-10309: one identifier twice inside the states of one species.
        (
            "multi-10309",
            doc(&species(&features(
                r#"<multi:speciesFeature multi:id="f" multi:speciesFeatureType="f" multi:occur="1">
                     <multi:listOfSpeciesFeatureValues><multi:speciesFeatureValue multi:value="v"/></multi:listOfSpeciesFeatureValues>
                   </multi:speciesFeature>
                   <multi:speciesFeature multi:id="f" multi:speciesFeatureType="f" multi:occur="1">
                     <multi:listOfSpeciesFeatureValues><multi:speciesFeatureValue multi:value="v"/></multi:listOfSpeciesFeatureValues>
                   </multi:speciesFeature>"#,
            ))),
        ),
        //  multi-10310: one identifier twice inside one compartment.
        (
            "multi-10310",
            doc_without_compartments(r#"<listOfCompartments>
                     <compartment id="c" constant="true" multi:isType="true">
                       <multi:listOfCompartmentReferences>
                         <multi:compartmentReference multi:id="x" multi:compartment="c"/>
                         <multi:compartmentReference multi:id="x" multi:compartment="c"/>
                       </multi:listOfCompartmentReferences>
                     </compartment>
                   </listOfCompartments>"#),
        ),
        //  multi-20101: the namespace is declared and the attribute is not written.
        ("multi-20101", root_without_required()),
        //  multi-20202: an empty list of species types.
        ("multi-20202", doc(r#"<multi:listOfSpeciesTypes/>"#)),
        //  multi-20304: a reference whose `isType` disagrees with its parent.
        (
            "multi-20304",
            doc_without_compartments(r#"<listOfCompartments>
                     <compartment id="c" constant="true" multi:isType="false">
                       <multi:listOfCompartmentReferences>
                         <multi:compartmentReference multi:compartment="ct"/>
                       </multi:listOfCompartmentReferences>
                     </compartment>
                     <compartment id="ct" constant="true" multi:isType="true"/>
                   </listOfCompartments>"#),
        ),
        //  multi-20305: a compartment type that names a type of its own.
        (
            "multi-20305",
            doc_without_compartments(r#"<listOfCompartments>
                     <compartment id="c" constant="true" multi:isType="true" multi:compartmentType="ct"/>
                   </listOfCompartments>"#),
        ),
        //  multi-20404: a species type names a compartment that does not exist.
        (
            "multi-20404",
            doc(r#"<multi:listOfSpeciesTypes>
                     <multi:bindingSiteSpeciesType multi:id="st" multi:compartment="nope"/>
                   </multi:listOfSpeciesTypes>"#),
        ),
        //  multi-20501: a binding site with instances of its own.
        (
            "multi-20501",
            doc(r#"<multi:listOfSpeciesTypes>
                     <multi:bindingSiteSpeciesType multi:id="st">
                       <multi:listOfSpeciesTypeInstances>
                         <multi:speciesTypeInstance multi:id="i" multi:speciesType="st"/>
                       </multi:listOfSpeciesTypeInstances>
                     </multi:bindingSiteSpeciesType>
                   </multi:listOfSpeciesTypes>"#),
        ),
        //  multi-20704: a value names a parameter that does not exist.
        (
            "multi-20704",
            doc(r#"<multi:listOfSpeciesTypes>
                     <multi:bindingSiteSpeciesType multi:id="st">
                       <multi:listOfSpeciesFeatureTypes>
                         <multi:speciesFeatureType multi:id="f" multi:occur="1">
                           <multi:listOfPossibleSpeciesFeatureValues>
                             <multi:possibleSpeciesFeatureValue multi:id="v" multi:numericValue="nope"/>
                           </multi:listOfPossibleSpeciesFeatureValues>
                         </multi:speciesFeatureType>
                       </multi:listOfSpeciesFeatureTypes>
                     </multi:bindingSiteSpeciesType>
                   </multi:listOfSpeciesTypes>"#),
        ),
        //  multi-20805 and multi-20806: the references of an instance.
        (
            "multi-20805",
            doc(&species_type_with_instance(r#"multi:id="i" multi:speciesType="nope""#)),
        ),
        (
            "multi-20806",
            doc(&species_type_with_instance(
                r#"multi:id="i" multi:speciesType="st" multi:compartmentReference="nope""#,
            )),
        ),
        //  multi-20904 and multi-20907: the component of an index, and its parent.
        (
            "multi-20904",
            doc(&species_type_with_index(r#"multi:id="i" multi:component="nope""#)),
        ),
        (
            "multi-20907",
            doc(&species_type_with_index(
                r#"multi:id="i" multi:component="st" multi:identifyingParent="nope""#,
            )),
        ),
        //  multi-21104 to multi-21106: the two sides of a bond.
        (
            "multi-21104",
            doc(&bond_document(
                r#"multi:bindingSite1="nope" multi:bindingSite2="s2""#,
            )),
        ),
        (
            "multi-21105",
            doc(&bond_document(
                r#"multi:bindingSite1="s1" multi:bindingSite2="nope""#,
            )),
        ),
        (
            "multi-21106",
            doc(&bond_document(
                r#"multi:bindingSite1="s1" multi:bindingSite2="s1""#,
            )),
        ),
        //  multi-21202: a species names a species type that does not exist.
        (
            "multi-21202",
            doc(&species_with("").replace(r#"multi:speciesType="st""#, r#"multi:speciesType="nope""#)),
        ),
        //  multi-21212 to multi-21216: the content of a group of states.
        (
            "multi-21212",
            doc(&species(&features(
                r#"<multi:subListOfSpeciesFeatures multi:component="nope" multi:relation="not">
                     <multi:speciesFeature multi:speciesFeatureType="f" multi:occur="1">
                       <multi:listOfSpeciesFeatureValues><multi:speciesFeatureValue multi:value="v"/></multi:listOfSpeciesFeatureValues>
                     </multi:speciesFeature>
                     <multi:speciesFeature multi:speciesFeatureType="f" multi:occur="1">
                       <multi:listOfSpeciesFeatureValues><multi:speciesFeatureValue multi:value="v"/></multi:listOfSpeciesFeatureValues>
                     </multi:speciesFeature>
                   </multi:subListOfSpeciesFeatures>"#,
            ))),
        ),
        (
            "multi-21213",
            doc(&species_with(
                r#"<multi:listOfOutwardBindingSites>
                     <multi:outwardBindingSite multi:component="bst" multi:bindingStatus="unbound"/>
                   </multi:listOfOutwardBindingSites>"#,
            )
            .replace(r#"multi:speciesType="st""#, "")),
        ),
        (
            "multi-21214",
            doc(&species_with("<multi:listOfSpeciesFeatures/>")
                .replace(r#"multi:speciesType="st""#, "")),
        ),
        (
            "multi-21216",
            doc(&species(&features(
                r#"<multi:subListOfSpeciesFeatures multi:relation="not">
                     <multi:speciesFeature multi:speciesFeatureType="f" multi:occur="1">
                       <multi:listOfSpeciesFeatureValues><multi:speciesFeatureValue multi:value="v"/></multi:listOfSpeciesFeatureValues>
                     </multi:speciesFeature>
                   </multi:subListOfSpeciesFeatures>"#,
            ))),
        ),
        //  multi-21305 and multi-21306: the two rules of an outward binding site.
        (
            "multi-21305",
            doc(&species_with(
                r#"<multi:listOfOutwardBindingSites>
                     <multi:outwardBindingSite multi:component="nope" multi:bindingStatus="unbound"/>
                   </multi:listOfOutwardBindingSites>"#,
            )),
        ),
        (
            "multi-21306",
            doc(&species_with(
                r#"<multi:listOfOutwardBindingSites>
                     <multi:outwardBindingSite multi:component="bst" multi:bindingStatus="unbound"/>
                   </multi:listOfOutwardBindingSites>"#,
            )
            .replace(SPECIES_TYPES, &bond_document(r#"multi:bindingSite1="bst" multi:bindingSite2="bst""#))),
        ),
        //  multi-21404: the feature names a feature type its species type does not declare.
        (
            "multi-21404",
            doc(&species(&features(
                r#"<multi:speciesFeature multi:speciesFeatureType="nope" multi:occur="1">
                     <multi:listOfSpeciesFeatureValues><multi:speciesFeatureValue multi:value="v"/></multi:listOfSpeciesFeatureValues>
                   </multi:speciesFeature>"#,
            ))),
        ),
        //  multi-21405 and multi-21406: the occurrence and the component of a feature.
        (
            "multi-21405",
            doc(&species(&features(
                r#"<multi:speciesFeature multi:speciesFeatureType="f" multi:occur="3">
                     <multi:listOfSpeciesFeatureValues><multi:speciesFeatureValue multi:value="v"/></multi:listOfSpeciesFeatureValues>
                   </multi:speciesFeature>"#,
            ))),
        ),
        (
            "multi-21406",
            doc(&species(&features(
                r#"<multi:speciesFeature multi:speciesFeatureType="f" multi:occur="1" multi:component="nope">
                     <multi:listOfSpeciesFeatureValues><multi:speciesFeatureValue multi:value="v"/></multi:listOfSpeciesFeatureValues>
                   </multi:speciesFeature>"#,
            ))),
        ),
        (
            "multi-21504",
            doc(&species(&features(
                r#"<multi:speciesFeature multi:speciesFeatureType="f" multi:occur="1">
                     <multi:listOfSpeciesFeatureValues><multi:speciesFeatureValue multi:value="nope"/></multi:listOfSpeciesFeatureValues>
                   </multi:speciesFeature>"#,
            ))),
        ),
        //  multi-21602: an intra-species reaction holds the children of a reaction and nothing else.
        (
            "multi-21602",
            doc(r#"<listOfSpecies>
                     <species id="s" compartment="c" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/>
                   </listOfSpecies>
                   <listOfReactions>
                     <multi:intraSpeciesReaction id="r" reversible="false" compartment="c">
                       <parameter id="p" constant="true"/>
                     </multi:intraSpeciesReaction>
                   </listOfReactions>"#),
        ),
        //  multi-21702: a reactant names a compartment reference the model does not define.
        (
            "multi-21702",
            doc(r#"<listOfSpecies>
                     <species id="s" compartment="c" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/>
                   </listOfSpecies>
                   <listOfReactions>
                     <reaction id="r" reversible="false" fast="false">
                       <listOfReactants>
                         <speciesReference species="s" constant="true" multi:compartmentReference="nope"/>
                       </listOfReactants>
                     </reaction>
                   </listOfReactions>"#),
        ),
        //  multi-21702: the compartment reference of a product species reference.
        (
            "multi-21702",
            doc(r#"<listOfSpecies>
                     <species id="s" compartment="c" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/>
                   </listOfSpecies>
                   <listOfReactions>
                     <reaction id="r" reversible="false" fast="false">
                       <listOfProducts>
                         <speciesReference species="s" constant="true" multi:compartmentReference="nope"/>
                       </listOfProducts>
                     </reaction>
                   </listOfReactions>"#),
        ),
        //  multi-21904 to multi-21906: the component map of a product.
        (
            "multi-21904",
            doc(&format!("{}{}", product_map(r#"<multi:listOfSpeciesTypeComponentMapsInProduct><multi:speciesTypeComponentMapInProduct multi:reactant="nope" multi:reactantComponent="bst" multi:productComponent="bst"/></multi:listOfSpeciesTypeComponentMapsInProduct>"#), species_type_st())),
        ),
        (
            "multi-21905",
            doc(&format!("{}{}", product_map(r#"<multi:listOfSpeciesTypeComponentMapsInProduct><multi:speciesTypeComponentMapInProduct multi:id="m1" multi:reactant="sr1" multi:reactantComponent="nope" multi:productComponent="bst"/></multi:listOfSpeciesTypeComponentMapsInProduct>"#), species_type_st())),
        ),
        (
            "multi-21906",
            doc(&format!("{}{}", product_map(r#"<multi:listOfSpeciesTypeComponentMapsInProduct><multi:speciesTypeComponentMapInProduct multi:id="m1" multi:reactant="sr1" multi:reactantComponent="bst" multi:productComponent="nope"/></multi:listOfSpeciesTypeComponentMapsInProduct>"#), species_type_st())),
        ),
        //  multi-22004 to multi-22006: the references between compartments.
        (
            "multi-22004",
            doc_without_compartments(r#"<listOfCompartments>
                     <compartment id="c" constant="true" multi:isType="true">
                       <multi:listOfCompartmentReferences>
                         <multi:compartmentReference multi:compartment="nope"/>
                       </multi:listOfCompartmentReferences>
                     </compartment>
                   </listOfCompartments>"#),
        ),
        (
            "multi-22005",
            doc_without_compartments(r#"<listOfCompartments>
                     <compartment id="c" constant="true" multi:isType="true">
                       <multi:listOfCompartmentReferences>
                         <multi:compartmentReference multi:compartment="ct"/>
                         <multi:compartmentReference multi:compartment="ct"/>
                       </multi:listOfCompartmentReferences>
                     </compartment>
                     <compartment id="ct" constant="true" multi:isType="true"/>
                   </listOfCompartments>"#),
        ),
        (
            "multi-22006",
            doc_without_compartments(r#"<listOfCompartments>
                     <compartment id="c" constant="true" multi:isType="true">
                       <multi:listOfCompartmentReferences>
                         <multi:compartmentReference multi:compartment="ct"/>
                       </multi:listOfCompartmentReferences>
                     </compartment>
                     <compartment id="ct" constant="true" multi:isType="true">
                       <multi:listOfCompartmentReferences>
                         <multi:compartmentReference multi:compartment="c"/>
                       </multi:listOfCompartmentReferences>
                     </compartment>
                   </listOfCompartments>"#),
        ),
    ]
}

/// The document-wide pass of the package grows with the model, so it takes part in the
/// cancellation countdown of the validation that runs it: a trigger that fires while the pass is
/// running stops it, instead of being noticed only by a later phase.
#[test]
fn a_trigger_that_fires_during_the_document_pass_stops_it() {
    use crate::cancellation::{CancellationCheck, CHECK_INTERVAL};
    use crate::SbmlError;

    // More species types than one countdown interval, so the pass has to consult the triggers on
    // its own to see the trigger at all.
    let count = usize::try_from(CHECK_INTERVAL).expect("the interval fits in usize") + 100;
    let species_types: String = (0..count)
        .map(|i| format!(r#"<multi:speciesType multi:id="st{i}"/>"#))
        .collect();
    let source = format!(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                 xmlns:multi="http://www.sbml.org/sbml/level3/version1/multi/version1"
                 level="3" version="1" multi:required="true">
             <model id="m">
               <multi:listOfSpeciesTypes>{species_types}</multi:listOfSpeciesTypes>
             </model>
           </sbml>"#
    );
    let document = Sbml::read_str(&source).expect("the document is well formed");

    // The first step of a new countdown consults the triggers immediately; it is taken before the
    // trigger fires, so only a step of the pass itself can observe it.
    let mut check = CancellationCheck::new();
    check.tick().expect("no trigger has fired yet");

    let trigger = cancel_this::CancelAtomic::new();
    trigger.cancel();
    let mut issues = Vec::new();
    let result = cancel_this::on_atomic(trigger, || {
        crate::multi::validation::validate_multi(&document.sbml_root, &mut issues, &mut check)
    });
    assert!(matches!(result, Err(SbmlError::Cancelled(_))), "{result:?}");
}

/// The document pass of the package runs for every document that declares it, including one whose
/// type check failed. A missing required attribute or a malformed value is the type check's to
/// report; the pass reads around it, so the validation still returns a report instead of
/// panicking. Without the package namespace, the same documents always validated.
#[test]
fn a_missing_or_malformed_attribute_does_not_stop_the_document_pass() {
    let cases = [
        (
            "a compartment without an id",
            r#"<listOfCompartments><compartment constant="true"/></listOfCompartments>"#,
        ),
        (
            "a parameter without an id",
            r#"<listOfParameters><parameter constant="true"/></listOfParameters>"#,
        ),
        (
            "a species without an id",
            r#"<listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <listOfSpecies><species compartment="c" hasOnlySubstanceUnits="false"
                 boundaryCondition="false" constant="false"/></listOfSpecies>"#,
        ),
        (
            "a reaction without an id",
            r#"<listOfReactions><reaction reversible="false"/></listOfReactions>"#,
        ),
        (
            "a malformed multi:speciesType",
            r#"<listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <listOfSpecies><species id="s" compartment="c" hasOnlySubstanceUnits="false"
                 boundaryCondition="false" constant="false" multi:speciesType="1 bad"/>
               </listOfSpecies>"#,
        ),
    ];
    for (case, body) in cases {
        let source = format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                     xmlns:multi="http://www.sbml.org/sbml/level3/version1/multi/version1"
                     level="3" version="1" multi:required="true">
                 <model id="m">{body}</model>
               </sbml>"#
        );
        let document = Sbml::read_str(&source).expect("the document is well formed");
        let issues = document
            .validate()
            .unwrap_or_else(|error| panic!("{case}: validation cannot be cancelled here: {error}"));
        assert!(!issues.is_empty(), "{case}: the problem is reported");
    }
}

/// The document pass of the package reads the model by namespace, not by tag alone.
///
/// A stray child that spells its tag `model` in a namespace no specification defines is the type
/// check's report (core rule 10102), and it must not replace the real model: the species names the
/// species type `nope`, which the real model does not define, and a pass that found the stray child
/// instead would silently skip that report. The groups and arrays passes read their model the same
/// way, for the same reason.
#[test]
fn a_stray_model_tag_does_not_replace_the_real_model() {
    let source = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
                xmlns:multi="http://www.sbml.org/sbml/level3/version1/multi/version1"
                xmlns:foo="http://example.com/foo"
                level="3" version="1" multi:required="true">
             <foo:model/>
             <model id="m">
               <listOfCompartments>
                 <compartment id="c" constant="true" multi:isType="false"/>
               </listOfCompartments>
               <listOfSpecies>
                 <species id="s" compartment="c" hasOnlySubstanceUnits="false"
                          boundaryCondition="false" constant="false" multi:speciesType="nope"/>
               </listOfSpecies>
             </model>
           </sbml>"#;
    let document = Sbml::read_str(source).expect("the document is well formed");
    let issues = document
        .validate()
        .expect("This validation is not cancelled.");
    let mut rules: Vec<&str> = issues.iter().map(|it| it.rule()).collect();
    rules.sort_unstable();
    // The stray child is the type check's report, and the species type of the real model's species
    // is the pass's: both are visible, neither silences the other.
    assert_eq!(
        rules,
        vec!["10102", "multi-21202"],
        "the pass must read the real model, not the stray child"
    );
}
