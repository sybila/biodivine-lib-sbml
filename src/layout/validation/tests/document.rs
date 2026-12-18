//! The document pass of the package: one document that breaks only the rule, and the same document
//! with the fault removed.
//!
//! The two rules are the ones that need the whole document or the whole model: the identifier
//! union `layout-10301` (a `layout:id` that collides with a core `id`, or with another
//! `layout:id`) and the root declaration `layout-20101` (a document that uses the package must
//! carry `layout:required` on the `<sbml>` root).

use crate::Sbml;

/// The rule ids of a document's report, in report order and with repeats: the identifier-union
/// test counts how often a rule is reported, which a set would collapse.
fn reported(document: &str) -> Vec<&'static str> {
    let issues = Sbml::read_str(document)
        .expect("the document is well-formed XML")
        .validate()
        .expect("validation cannot be cancelled");
    issues.iter().map(|issue| issue.rule()).collect()
}

/// How many times `rule` is reported.
fn count_of(rules: &[&'static str], rule: &str) -> usize {
    rules.iter().filter(|it| **it == rule).count()
}

/// ### Rule layout-20101
/// A document that declares the package must carry `layout:required` on the root; the same document
/// with the attribute does not report it.
#[test]
fn the_root_must_carry_the_required_attribute() {
    let missing = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
      level="3" version="1">
  <model id="m">
    <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
  </model>
</sbml>"#;
    let present = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
      level="3" version="1" layout:required="false">
  <model id="m">
    <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
  </model>
</sbml>"#;
    assert!(
        count_of(&reported(missing), "layout-20101") == 1,
        "a document that uses the package without layout:required must be reported"
    );
    assert!(
        count_of(&reported(present), "layout-20101") == 0,
        "the same document with layout:required=\"false\" must not be reported"
    );
}

/// A document that does not declare the package is not bound by the rule, even though it has no
/// `layout:required` (it has none to write).
#[test]
fn a_document_that_does_not_use_the_package_is_not_reported() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1">
  <model id="m">
    <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
  </model>
</sbml>"#;
    assert!(
        count_of(&reported(document), "layout-20101") == 0,
        "a document with no Layout content must not be reported: {:?}",
        reported(document)
    );
}

/// ### Rule layout-10301
/// A `layout:id` that collides with a core `id`, or with another `layout:id`, is reported once, on
/// the later element of the pair; unique identifiers are not.
#[test]
fn a_colliding_identifier_is_reported_once() {
    // A core `compartment` id and a `speciesGlyph` layout:id that spell the same value.
    let core_vs_layout = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
      level="3" version="1" layout:required="false">
  <model id="m">
    <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
    <listOfSpecies>
      <species id="s" compartment="c" constant="false" hasOnlySubstanceUnits="false"
               boundaryCondition="false"/>
    </listOfSpecies>
    <layout:listOfLayouts>
      <layout:layout layout:id="l">
        <layout:dimensions layout:width="10" layout:height="10"/>
        <layout:listOfSpeciesGlyphs>
          <layout:speciesGlyph layout:id="c" layout:species="s">
            <layout:boundingBox>
              <layout:position layout:x="0" layout:y="0"/>
              <layout:dimensions layout:width="1" layout:height="1"/>
            </layout:boundingBox>
          </layout:speciesGlyph>
        </layout:listOfSpeciesGlyphs>
      </layout:layout>
    </layout:listOfLayouts>
  </model>
</sbml>"#;
    let rules = reported(core_vs_layout);
    assert!(
        count_of(&rules, "layout-10301") == 1,
        "a layout:id colliding with a core id must be reported: {rules:?}"
    );
    assert_eq!(
        count_of(&rules, "layout-10301"),
        1,
        "the collision is reported once, on the later element: {rules:?}"
    );

    // Two layout objects that spell the same `layout:id`.
    let layout_vs_layout = core_vs_layout.replace(
        r#"<layout:speciesGlyph layout:id="c" layout:species="s">"#,
        r#"<layout:speciesGlyph layout:id="dup" layout:species="s">"#,
    );
    let layout_vs_layout = layout_vs_layout.replace(
        r#"</layout:listOfSpeciesGlyphs>"#,
        r#"<layout:speciesGlyph layout:id="dup" layout:species="s">
              <layout:boundingBox>
                <layout:position layout:x="0" layout:y="0"/>
                <layout:dimensions layout:width="1" layout:height="1"/>
              </layout:boundingBox>
            </layout:speciesGlyph>
          </layout:listOfSpeciesGlyphs>"#,
    );
    assert_eq!(
        count_of(&reported(&layout_vs_layout), "layout-10301"),
        1,
        "two layout objects sharing a layout:id are reported once: {:?}",
        reported(&layout_vs_layout)
    );
}

/// Unique identifiers across the core and the package do not report the rule.
#[test]
fn unique_identifiers_are_not_reported() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
      level="3" version="1" layout:required="false">
  <model id="m">
    <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
    <listOfSpecies>
      <species id="s" compartment="c" constant="false" hasOnlySubstanceUnits="false"
               boundaryCondition="false"/>
    </listOfSpecies>
    <layout:listOfLayouts>
      <layout:layout layout:id="l">
        <layout:dimensions layout:width="10" layout:height="10"/>
        <layout:listOfSpeciesGlyphs>
          <layout:speciesGlyph layout:id="sg" layout:species="s">
            <layout:boundingBox>
              <layout:position layout:x="0" layout:y="0"/>
              <layout:dimensions layout:width="1" layout:height="1"/>
            </layout:boundingBox>
          </layout:speciesGlyph>
        </layout:listOfSpeciesGlyphs>
      </layout:layout>
    </layout:listOfLayouts>
  </model>
</sbml>"#;
    assert!(
        count_of(&reported(document), "layout-10301") == 0,
        "unique identifiers must not be reported: {:?}",
        reported(document)
    );
}
