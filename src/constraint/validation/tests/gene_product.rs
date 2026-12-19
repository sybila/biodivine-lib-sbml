use crate::Sbml;

/// A `fbc:associatedSpecies` attribute that does not name a species of the enclosing model is
/// reported as `fbc-21207`.
///
/// The document is inline because the rule is about a dangling reference, which is easier to read
/// here than in a fixture file: `fbc:associatedSpecies` names `S5`, and the model declares only
/// `s1`. The document is otherwise valid, so the rule under test is the only issue it can produce.
#[test]
fn check_fbc_21207() {
    let document = r#"<?xml version="1.0"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
      xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
      level="3" version="2" fbc:required="false">
  <model id="m" fbc:strict="false">
    <listOfCompartments>
      <compartment id="c" size="1" constant="true"/>
    </listOfCompartments>
    <listOfSpecies>
      <species id="s1" compartment="c" initialAmount="1" hasOnlySubstanceUnits="false"
               boundaryCondition="false" constant="false"/>
    </listOfSpecies>
    <fbc:listOfGeneProducts>
      <fbc:geneProduct fbc:id="g1" fbc:label="b1" fbc:associatedSpecies="S5"/>
    </fbc:listOfGeneProducts>
  </model>
</sbml>"#;

    let doc = Sbml::read_str(document).expect("The test document is well formed.");
    let issues = doc.validate().unwrap();

    assert_eq!(issues.len(), 1);
    assert_eq!(issues.first().unwrap().rule(), "fbc-21207");
}

/// A `fbc:label` that an earlier gene product of the model already wrote is reported as
/// `fbc-21205`, on the later element of the colliding pair, in every published version of the
/// package.
///
/// The rule is about the whole model, so the document carries the two gene products of one label
/// and the check reports the second; a label the document does not write cannot collide, and its
/// absence is `fbc-21203`'s.
#[test]
fn check_fbc_21205() {
    let document = |version: &str, labels: &str| {
        format!(
            r#"<?xml version="1.0"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
      xmlns:fbc="{version}"
      level="3" version="2" fbc:required="false">
  <model id="m" fbc:strict="false">
    <listOfCompartments>
      <compartment id="c" size="1" constant="true"/>
    </listOfCompartments>
    <fbc:listOfGeneProducts>
      {labels}
    </fbc:listOfGeneProducts>
  </model>
</sbml>"#
        )
    };

    for version in crate::constants::namespaces::FBC_NAMESPACE_URLS {
        // Two gene products of one label: one report, on the later element.
        let doc = Sbml::read_str(&document(
            version,
            r#"<fbc:geneProduct fbc:id="g1" fbc:label="b1"/>
               <fbc:geneProduct fbc:id="g2" fbc:label="b1"/>"#,
        ))
        .expect("well-formed XML");
        let issues = doc.validate().unwrap();
        let reported: Vec<_> = issues
            .iter()
            .filter(|issue| issue.rule() == "fbc-21205")
            .collect();
        assert_eq!(reported.len(), 1, "{version}: {issues:?}");
        let element = reported[0].element();
        assert_eq!(element.local_name().as_str(), "geneProduct");
        let fbc_id = element.attributes().into_iter().find_map(|(name, value)| {
            (name.local_name_str() == "id"
                && name.namespace().is_some_and(|namespace| {
                    crate::constants::namespaces::is_package_namespace_of(namespace.uri(), "fbc")
                }))
            .then(|| value.as_str().to_string())
        });
        assert_eq!(
            fbc_id.as_deref(),
            Some("g2"),
            "the report sits on the later element of the pair ({version})"
        );

        // Distinct labels report nothing.
        let doc = Sbml::read_str(&document(
            version,
            r#"<fbc:geneProduct fbc:id="g1" fbc:label="b1"/>
               <fbc:geneProduct fbc:id="g2" fbc:label="b2"/>"#,
        ))
        .expect("well-formed XML");
        let issues = doc.validate().unwrap();
        assert!(
            issues.iter().all(|issue| issue.rule() != "fbc-21205"),
            "{version}: {issues:?}"
        );

        // A label the document does not write cannot collide: the absence is `fbc-21203`'s and
        // this rule stays silent.
        let doc = Sbml::read_str(&document(
            version,
            r#"<fbc:geneProduct fbc:id="g1"/>
               <fbc:geneProduct fbc:id="g2"/>"#,
        ))
        .expect("well-formed XML");
        let issues = doc.validate().unwrap();
        assert!(
            issues.iter().all(|issue| issue.rule() != "fbc-21205"),
            "{version}: {issues:?}"
        );
    }
}
