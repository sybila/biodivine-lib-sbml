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
    let doc = Sbml::read_path("test-inputs/test-fbc/test_fbc_21103.xml").unwrap();

    assert_eq!(violated_spec_rules(&doc), vec!["fbc-21103".to_string()]);
}

#[test]
fn check_fbc_20908() {
    let doc = Sbml::read_path("test-inputs/test-fbc/test_fbc_20908.xml").unwrap();

    assert_eq!(violated_spec_rules(&doc), vec!["fbc-20908".to_string()]);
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
    assert_eq!(reported, vec!["fbc-20805"], "{issues:#?}");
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
    assert_eq!(reported, vec!["fbc-20805"], "{issues:#?}");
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
        vec!["fbc-21202".to_string()],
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
        Vec::<String>::new(),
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
        vec!["10102".to_string()],
    );
}
