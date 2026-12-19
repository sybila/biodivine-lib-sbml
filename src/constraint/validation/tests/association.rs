use crate::validation::RuleKind;
use crate::Sbml;

/// The ids of the *specification* rules a document violates, in report order.
///
/// The fixtures of this module are compiled examples that also bind the Hierarchical Model
/// Composition package, which this crate does not type, so each of them carries the
/// `unmodelled-package` library lint. The assertions below are about the rules of the FBC package,
/// and a lint is not one of them, so the filter states what the test is about instead of making the
/// test count issues (a count would encode the absence of a lint that has nothing to do with FBC).
fn violated_spec_rules(document: &Sbml) -> Vec<String> {
    document
        .validate()
        .expect("the tests register no cancellation trigger")
        .into_iter()
        .filter(|issue| issue.kind() == RuleKind::SpecRule)
        .map(|issue| issue.rule().to_string())
        .collect()
}

#[test]
fn check_fbc_21103() {
    let source = super::example_fbc_with(&[
        (
            r#"fbc:coefficient="1" fbc:reaction="ATPPROD""#,
            r#"fbc:coefficient="INF" fbc:reaction="ATPPROD""#,
        ),
        (
            r#"<fbc:geneProductRef fbc:geneProduct="g2"/>
                        <fbc:geneProductRef fbc:geneProduct="g3"/>"#,
            r#"<fbc:geneProductRef fbc:geneProduct="g2"/>"#,
        ),
    ]);
    let doc = Sbml::read_str(&source).unwrap();

    assert_eq!(violated_spec_rules(&doc), vec!["fbc-21103".to_string()]);
}

#[test]
fn check_fbc_20908() {
    let source = super::example_fbc_with(&[
        (
            r#"fbc:coefficient="1" fbc:reaction="ATPPROD""#,
            r#"fbc:coefficient="INF" fbc:reaction="ATPPROD""#,
        ),
        (
            r#"<fbc:and>
                        <fbc:geneProductRef fbc:geneProduct="g1"/>
                        <fbc:geneProductRef fbc:geneProduct="g4"/>"#,
            r#"<fbc:and>
                        <fbc:geneProductRef fbc:geneProduct="mM"/>
                        <fbc:geneProductRef fbc:geneProduct="g4"/>"#,
        ),
    ]);
    let doc = Sbml::read_str(&source).unwrap();

    assert_eq!(violated_spec_rules(&doc), vec!["fbc-20908".to_string()]);
}

/// A hand-written association tree of more than two levels, the shape the corpus does not hold
/// (every corpus association is an operator over `geneProductRef` leaves): an `<or>` whose first
/// operand is an `<and>`, whose second operand is another `<or>`.
const DEEP_ASSOCIATION: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
      level="3" version="1" fbc:required="false">
  <model id="m" fbc:strict="false">
    <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
    <listOfReactions>
      <reaction id="r" reversible="false" fast="false">
        <fbc:geneProductAssociation>
          <fbc:or>
            <fbc:and>
              <fbc:geneProductRef fbc:geneProduct="g1"/>
              <fbc:or>
                <fbc:geneProductRef fbc:geneProduct="g2"/>
                <fbc:geneProductRef fbc:geneProduct="g3"/>
              </fbc:or>
            </fbc:and>
            <fbc:geneProductRef fbc:geneProduct="g4"/>
          </fbc:or>
        </fbc:geneProductAssociation>
      </reaction>
    </listOfReactions>
    <fbc:listOfGeneProducts>
      <fbc:geneProduct fbc:id="g1" fbc:label="b1"/>
      <fbc:geneProduct fbc:id="g2" fbc:label="b2"/>
      <fbc:geneProduct fbc:id="g3" fbc:label="b3"/>
      <fbc:geneProduct fbc:id="g4" fbc:label="b4"/>
    </fbc:listOfGeneProducts>
  </model>
</sbml>"#;

/// The operands of an `<and>` or an `<or>` are the element's own children, whatever their kind, so
/// a tree of any depth is readable through the typed accessors: each level hands out its operand
/// list, and a cast says which kind an operand is. The corpus holds no tree deeper than two levels,
/// which is why this shape needs a fixture of its own.
#[test]
fn a_nested_association_tree_is_readable_through_the_operands() {
    use crate::constraint::association::{And, GeneProductRef, Or};
    use crate::constraint::FbcReaction;
    use crate::xml::{OptionalXmlChild, RequiredXmlProperty, XmlSubtype, XmlSupertype};

    let document = Sbml::read_str(DEEP_ASSOCIATION).expect("the document is well formed");
    let model = document.model().get().expect("the document has a model");
    let reaction: FbcReaction = model
        .reactions()
        .get()
        .expect("reactions")
        .get(0)
        .try_downcast()
        .expect("a reaction of a document that declares FBC");
    let association = reaction
        .gene_product_association()
        .get()
        .expect("the reaction has an association");

    // The top-level operand is an `<or>` of two operands.
    let top = association.or().get().expect("the association is an or");
    assert_eq!(top.len(), 2, "the top-level or has two operands");

    // Its first operand is an `<and>` whose operands are of *two different kinds* - the case a
    // same-named child accessor cannot read.
    let nested_and = And::try_cast_from_super(&top.get(0)).expect("the first operand is an and");
    let operands = nested_and.associations();
    assert_eq!(operands.len(), 2, "the nested and has two operands");
    assert!(GeneProductRef::try_cast_from_super(&operands.get(0)).is_some());
    let nested_or = Or::try_cast_from_super(&operands.get(1)).expect("the second operand is an or");

    // The deepest level is reached the same way.
    let deepest = nested_or.associations();
    assert_eq!(deepest.len(), 2);
    for (operand, expected) in deepest.iter().zip(["g2", "g3"]) {
        let reference = GeneProductRef::try_cast_from_super(&operand)
            .expect("the operands of the deepest or are gene product references");
        assert_eq!(reference.gene_product().get().as_str(), expected);
    }

    // The second operand of the top-level `or` is a reference, and the supertype cast tells the
    // three kinds apart on one element.
    assert!(GeneProductRef::try_cast_from_super(&top.get(1)).is_some());
    assert!(And::try_cast_from_super(&top.get(1)).is_none());
}

#[test]
fn an_operator_needs_two_concrete_operands_even_when_nested() {
    let source = DEEP_ASSOCIATION.replace(
        r#"<fbc:geneProductRef fbc:geneProduct="g3"/>"#,
        "<notes><p/></notes>",
    );
    let document = Sbml::read_str(&source).unwrap();
    // The fixture's reaction carries no reactants or products, which the core rule 21101 reports
    // as well (libSBML reports it too; the fixture is verbatim, the expectation is what it
    // reports). The `<p/>` the replacement writes into the notes is not in the XHTML namespace,
    // which rule 10801 reports.
    assert_eq!(
        violated_spec_rules(&document),
        ["fbc-21103", "21101", "10801"]
    );
}

/// An association with no operand at all is reported under its own content rule (`fbc-20805`,
/// "must have one and only one of the concrete Association objects"), which is the same rule that
/// answers a document that writes two of them.
#[test]
fn an_association_without_an_operand_is_reported() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
      level="3" version="1" fbc:required="false">
  <model id="m" fbc:strict="false">
    <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
    <listOfReactions>
      <reaction id="r" reversible="false" fast="false">
        <fbc:geneProductAssociation fbc:id="empty"/>
      </reaction>
    </listOfReactions>
  </model>
</sbml>"#;
    let issues = Sbml::read_str(document).unwrap().validate().unwrap();
    let reported: Vec<&str> = issues.iter().map(|it| it.rule()).collect();
    // The fixture's reaction carries no reactants or products, which the core rule 21101 reports
    // as well (libSBML reports it too; the fixture is verbatim, the expectation is what it reports).
    assert_eq!(reported, vec!["fbc-20805", "21101"], "{issues:#?}");
}

/// Two operands of the same kind are a repeated child of the association, which the type check
/// reports under the association's content rule as well.
#[test]
fn an_association_with_two_operands_of_the_same_kind_is_reported() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
      level="3" version="1" fbc:required="false">
  <model id="m" fbc:strict="false">
    <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
    <listOfReactions>
      <reaction id="r" reversible="false" fast="false">
        <fbc:geneProductAssociation>
          <fbc:or>
            <fbc:geneProductRef fbc:geneProduct="g1"/>
            <fbc:geneProductRef fbc:geneProduct="g2"/>
          </fbc:or>
          <fbc:or>
            <fbc:geneProductRef fbc:geneProduct="g1"/>
            <fbc:geneProductRef fbc:geneProduct="g2"/>
          </fbc:or>
        </fbc:geneProductAssociation>
      </reaction>
    </listOfReactions>
    <fbc:listOfGeneProducts>
      <fbc:geneProduct fbc:id="g1" fbc:label="b1"/>
      <fbc:geneProduct fbc:id="g2" fbc:label="b2"/>
    </fbc:listOfGeneProducts>
  </model>
</sbml>"#;
    let issues = Sbml::read_str(document).unwrap().validate().unwrap();
    let reported: Vec<&str> = issues.iter().map(|it| it.rule()).collect();
    // The fixture's reaction carries no reactants or products, which the core rule 21101 reports
    // as well (libSBML reports it too; the fixture is verbatim, the expectation is what it reports).
    assert_eq!(reported, vec!["fbc-20805", "21101"], "{issues:#?}");
}

/// A stray child of an FBC class is reported under the rule of the namespace it is written in: a
/// core child under the class's core-subobject rule (`fbc-21202` for a geneProduct,
/// `fbc-21002` for an and), and a child of the package under the rule that states the package half
/// of the class's content model (`fbc-20506` for an objective, `fbc-21103` for an or). The three
/// classes that state no package half of their own - a fluxObjective, a geneProductRef and a
/// geneProduct - keep the generic report for a stray child of the package, which the last case
/// pins.
#[test]
fn a_stray_child_is_reported_under_the_rule_of_its_namespace() {
    // The local variant stays: the assertions below compare the exact report, not a set of ids.
    fn rules_of(list_of_gene_products: &str, reaction_body: &str) -> Vec<String> {
        let document = format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
      level="3" version="1" fbc:required="false">
  <model id="m" fbc:strict="false">
    <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
    <fbc:listOfGeneProducts>
      <fbc:geneProduct fbc:id="g1" fbc:label="b1"/>
      <fbc:geneProduct fbc:id="g2" fbc:label="b2"/>
      {list_of_gene_products}
    </fbc:listOfGeneProducts>
    <listOfReactions>
      <reaction id="r" reversible="false" fast="false">{reaction_body}</reaction>
    </listOfReactions>
  </model>
</sbml>"#
        );
        Sbml::read_str(&document)
            .unwrap()
            .validate()
            .unwrap()
            .into_iter()
            .map(|it| it.rule().to_string())
            .collect()
    }

    // A core child of a `<geneProduct>`.
    assert_eq!(
        rules_of(
            r#"<fbc:geneProduct fbc:id="g3" fbc:label="b3">
                 <species id="stray"/>
               </fbc:geneProduct>"#,
            ""
        ),
        // The fixture's reaction carries no reactants or products, which the core rule 21101
        // reports as well (libSBML reports it too; the fixture is verbatim, the expectation is
        // what it reports).
        vec!["fbc-21202".to_string(), "21101".to_string()],
    );

    // The SBase payloads are permitted children of every class, so a `<notes>` child of an `<and>`
    // is not a stray one.
    assert_eq!(
        rules_of(
            "",
            r#"<fbc:geneProductAssociation>
                 <fbc:and>
                   <fbc:geneProductRef fbc:geneProduct="g1"/>
                   <fbc:geneProductRef fbc:geneProduct="g2"/>
                   <notes><p/></notes>
                 </fbc:and>
               </fbc:geneProductAssociation>"#
        ),
        // The association itself is clean; the fixture's reaction still carries no reactants or
        // products, which the core rule 21101 reports (libSBML reports it too). The `<p/>` of the
        // notes is not in the XHTML namespace, which rule 10801 reports.
        vec!["21101".to_string(), "10801".to_string()],
    );

    // A child of the package that no rule of the class names keeps the generic report:
    // `<fbc:strayThing/>` below is in the FBC namespace and no rule of the package says which
    // elements a geneProduct may contain.
    assert_eq!(
        rules_of(
            r#"<fbc:geneProduct fbc:id="g3" fbc:label="b3">
                 <fbc:strayThing/>
               </fbc:geneProduct>"#,
            ""
        ),
        // The stray child is the type check's report, and the fixture's reaction carries no
        // reactants or products, which the core rule 21101 reports as well.
        vec!["10102".to_string(), "21101".to_string()],
    );
}
