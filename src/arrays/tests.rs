//! The tests of the Arrays module: the fixture, the typed walk, an edit and a write, and the three
//! buckets of the package's rules.
//!
//! The document is read from `test-inputs/arrays/`, whose provenance is stated in
//! `test-inputs/README.md`: one verbatim copy of the specification's schema test data. The documents
//! that violate a rule are built in `validation::tests`, because a document that breaks exactly one
//! rule is deliberately invalid.
use crate::arrays::{Dimension, Index};
use crate::core::{SBase, SId};
use crate::xml::{OptionalXmlChild, OptionalXmlProperty, XmlWrapper};
use crate::Sbml;

/// The rules this crate reports under their own ids, one id per entry.
///
/// The list is the code's own claim about its coverage, so that the count in the module documentation
/// and the rule table cannot drift apart: `the_rule_lists_add_up` compares it with the rule table and
/// with `validated-rules.txt`.
const CHECKED_RULES: &[&str] = &[
    "arrays-10201",
    "arrays-10202",
    "arrays-10203",
    "arrays-10206",
    "arrays-10207",
    "arrays-10208",
    "arrays-10209",
    "arrays-10211",
    "arrays-10212",
    "arrays-10213",
    "arrays-20101",
    "arrays-20102",
    "arrays-20103",
    "arrays-20104",
    "arrays-20105",
    "arrays-20106",
    "arrays-20107",
    "arrays-20108",
    "arrays-20109",
    "arrays-20110",
    "arrays-20111",
    "arrays-20112",
    "arrays-20113",
    "arrays-20114",
    "arrays-20115",
    "arrays-20201",
    "arrays-20202",
    "arrays-20203",
    "arrays-20204",
    "arrays-20205",
    "arrays-20301",
    "arrays-20302",
    "arrays-20303",
    "arrays-20304",
    "arrays-20305",
    "arrays-20306",
    "arrays-20307",
];

/// The rules this crate does not check, with the reason in the module documentation.
const UNCHECKED_RULES: &[&str] = &[
    "arrays-10101",
    "arrays-10102",
    "arrays-10205",
    "arrays-10210",
    "arrays-20116",
    "arrays-20308",
];

/// The one rule the crate checks under the id of the core rule whose sentence it repeats.
///
/// `arrays-10204` is core rule `10201` word for word, and the crate reports a `<math>` element in the
/// wrong namespace under `10201`. The report is not made under the package id, which is why
/// `validated-rules.txt` carries it as a comment and the coverage page counts it as `elsewhere`.
const CHECKED_ELSEWHERE_RULES: &[&str] = &["arrays-10204"];

/// The three buckets are the whole appendix, they do not overlap, and two of them are the tables.
#[test]
fn the_rule_lists_add_up() {
    assert_eq!(CHECKED_RULES.len(), 37);
    assert_eq!(UNCHECKED_RULES.len(), 6);
    assert_eq!(CHECKED_ELSEWHERE_RULES.len(), 1);
    assert_eq!(
        CHECKED_RULES.len() + UNCHECKED_RULES.len() + CHECKED_ELSEWHERE_RULES.len(),
        44,
        "The package's appendix states 44 rules."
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
    let elsewhere = CHECKED_ELSEWHERE_RULES
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>();
    assert!(
        checked.is_disjoint(&elsewhere),
        "a rule is both reported and checked elsewhere"
    );

    // The checked list is what the rule table describes and what the corpus gate enables.
    let described = crate::RuleSet::CORE
        .rules()
        .iter()
        .filter(|rule| rule.id.starts_with("arrays-"))
        .map(|rule| rule.id)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        described, checked,
        "the rule table and the checked list differ"
    );
    let file = std::fs::read_to_string("validated-rules.txt")
        .expect("the corpus gate reads this file from the crate root");
    let enabled = file
        .lines()
        .filter(|line| line.starts_with("arrays-"))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        enabled, checked,
        "validated-rules.txt and the checked list differ"
    );
    let disabled = file
        .lines()
        .filter_map(|line| line.strip_prefix('#'))
        .filter(|line| line.starts_with("arrays-"))
        .collect::<std::collections::BTreeSet<_>>();
    let expected_disabled = unchecked
        .union(&elsewhere)
        .copied()
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        disabled, expected_disabled,
        "the commented lines of validated-rules.txt are the unchecked rules and the one checked \
         elsewhere"
    );
}

/// Every id of the three buckets is printed on the module page.
///
/// The page states the counts and the ids, and a reader can check the count it states against them. A
/// rule that moves into `CHECKED_RULES` without moving into the page would leave the page one id short
/// of its own number, which is exactly the drift this test makes impossible.
#[test]
fn the_module_page_names_every_rule_it_claims() {
    let page = include_str!("mod.rs");
    for rule in CHECKED_RULES
        .iter()
        .chain(UNCHECKED_RULES)
        .chain(CHECKED_ELSEWHERE_RULES)
    {
        assert!(
            page.contains(rule),
            "The module page does not name `{rule}`, which the rule lists count."
        );
    }
}

/// Reads the fixture; see `test-inputs/README.md` for its provenance.
fn fixture() -> Sbml {
    Sbml::read_path("test-inputs/arrays/arrays-example1.xml")
        .expect("The specification's Arrays example is a readable document")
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

/// The specification's example does not satisfy one rule of its own appendix.
///
/// Its three species name the compartment `s`, which carries a `listOfDimensions`, and carry no
/// `listOfIndices` for their `compartment` attribute, so rule `arrays-20115` ("`SBase` objects containg
/// `SIdRef` must have a `ListOfIndices` if the referenced `SBase` is an array") reports each of them.
/// The copy stays verbatim, and the exact multiset is pinned so that a regression in any other rule
/// shows up here as well.
#[test]
fn the_example_reports_the_three_references_without_an_index() {
    assert_eq!(
        reported_rules(&fixture()),
        vec![
            "arrays-20115".to_string(),
            "arrays-20115".to_string(),
            "arrays-20115".to_string()
        ]
    );
}

/// The package is typed, so its documents are no longer named by the `unmodelled-package` lint.
#[test]
fn a_document_of_the_package_is_not_named_by_the_unmodelled_package_lint() {
    let reported = reported_rules(&fixture());
    assert!(
        !reported.contains(&"unmodelled-package".to_string()),
        "the package is typed: {reported:?}"
    );
}

/// The typed walk reads the two containers and the attributes of their items.
#[test]
fn the_typed_walk_reads_the_dimensions_and_the_indices() {
    let document = fixture();
    let model = document.model().get().expect("The example has a model");

    // The compartment, the three species and the reaction are arrayed over one axis each.
    let compartment = model
        .compartments()
        .get()
        .expect("The example has a compartment")
        .get(0);
    let axes = compartment
        .dimensions()
        .get()
        .expect("The compartment is an array");
    assert_eq!(axes.len(), 1);
    let axis: Dimension = axes.get(0);
    assert_eq!(axis.array_dimension().get(), Some(0));
    assert_eq!(
        axis.size()
            .get()
            .expect("The axis names a parameter")
            .to_string(),
        "n"
    );
    assert_eq!(
        axis.id().get().expect("The axis has an id").to_string(),
        "i"
    );
    assert!(axis.name().get().is_none());

    // A species carries its own axes and no indices.
    let species = model
        .species()
        .get()
        .expect("The example has species")
        .get(0);
    assert_eq!(
        species
            .dimensions()
            .get()
            .expect("The species is an array")
            .len(),
        1
    );
    assert!(species.indices().get().is_none());

    // The reactant names one element of the species array, with a selector over the array and its axis.
    let reaction = model
        .reactions()
        .get()
        .expect("The example has a reaction")
        .get(0);
    let reactant = reaction
        .reactants()
        .get()
        .expect("The reaction has reactants")
        .get(0);
    let indices = reactant.indices().get().expect("The reactant is indexed");
    assert_eq!(indices.len(), 1);
    let index: Index = indices.get(0);
    assert_eq!(index.array_dimension().get(), Some(0));
    assert_eq!(
        index
            .referenced_attribute()
            .get()
            .expect("The index names an attribute"),
        "species"
    );
    assert!(index.id().get().is_none());
    assert!(index
        .math_node()
        .expect("The index has a formula")
        .to_string()
        .contains("selector"));
}

/// The fixture survives a read, a typed edit and a write.
///
/// The edits are the ones the document invites: a name on the compartment's axis and a name on the
/// index of the reactant. The assertions are that the document still reads, that both edits are there,
/// and that the report is the one the document earns before the edit (the three species that name an
/// arrayed compartment without an index).
#[test]
fn the_fixture_survives_an_edit_and_a_write() {
    let document = fixture();
    let model = document.model().get().expect("The example has a model");
    let compartment = model
        .compartments()
        .get()
        .expect("The example has a compartment")
        .get(0);
    compartment
        .dimensions()
        .get()
        .expect("The compartment is an array")
        .get(0)
        .name()
        .set(Some(&"the only axis".to_string()));
    let reaction = model
        .reactions()
        .get()
        .expect("The example has a reaction")
        .get(0);
    reaction
        .reactants()
        .get()
        .expect("The reaction has reactants")
        .get(0)
        .indices()
        .get()
        .expect("The reactant is indexed")
        .get(0)
        .name()
        .set(Some(&"the reactant's position".to_string()));

    let written = document
        .to_xml_string()
        .unwrap_or_else(|error| panic!("the example serializes: {error}"));
    let reread =
        Sbml::read_str(&written).unwrap_or_else(|error| panic!("the example reads back: {error}"));
    assert_eq!(
        reported_rules(&reread),
        vec![
            "arrays-20115".to_string(),
            "arrays-20115".to_string(),
            "arrays-20115".to_string()
        ],
        "the edit does not change what the document reports"
    );
    let model = reread
        .model()
        .get()
        .expect("the written document has a model");
    assert_eq!(
        model
            .compartments()
            .get()
            .expect("compartments")
            .get(0)
            .dimensions()
            .get()
            .expect("the list survives")
            .get(0)
            .name()
            .get(),
        Some("the only axis".to_string())
    );
    assert_eq!(
        model
            .reactions()
            .get()
            .expect("reactions")
            .get(0)
            .reactants()
            .get()
            .expect("reactants")
            .get(0)
            .indices()
            .get()
            .expect("the list survives")
            .get(0)
            .name()
            .get(),
        Some("the reactant's position".to_string())
    );
}

/// The constructors write the attributes the rules require.
#[test]
fn the_constructors_write_what_the_rules_require() {
    let document = fixture();
    let size = SId::try_from("n").unwrap_or_else(|_| unreachable!());
    let axis = Dimension::new_axis(document.xml_element().document(), &size, 1);
    assert_eq!(
        axis.size().get().map(|it| it.to_string()),
        Some("n".to_string())
    );
    assert_eq!(axis.array_dimension().get(), Some(1));
    assert!(axis.id().get().is_none());

    let index = Index::new_for(document.xml_element().document(), "variable", 0);
    assert_eq!(
        index.referenced_attribute().get(),
        Some("variable".to_string())
    );
    assert_eq!(index.array_dimension().get(), Some(0));
    // The formula is still missing, which rule arrays-20306 requires.
    assert!(index.math().get().is_none());
}

/// The package's containers are handed out as lists, and a document that does not declare the
/// namespace has none of them.
#[test]
fn a_core_document_has_no_arrays_content() {
    let document = Sbml::read_path("test-inputs/model.sbml").expect("a readable document");
    let model = document.model().get().expect("the document has a model");
    for species in model
        .species()
        .get()
        .map(|it| it.as_vec())
        .unwrap_or_default()
    {
        assert!(species.dimensions().get().is_none());
        assert!(species.indices().get().is_none());
    }
}
