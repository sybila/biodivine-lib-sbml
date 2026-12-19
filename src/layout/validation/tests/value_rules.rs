//! The value rules of the package: one document that breaks only the rule, and the same document
//! with the value the rule permits.
//!
//! The five rules are the ones whose report is a row of the value-rule table
//! ([`crate::constants::package_value_rules`]): the identifier syntax half of the package
//! (`layout-10302`), the data type of `layout:order` (`layout-20510`), the enumeration of
//! `layout:role` (`layout-21012`) and the two halves of the `layout:required` partition on the
//! root (`layout-20102`, `layout-20103`). Each test reads the clean document, breaks one value,
//! and asks for the difference of the two reports: it must be exactly the rule the test is about.

use crate::Sbml;

/// A small Level 3 Version 1 document that uses the package and breaks none of its rules: one
/// compartment glyph, one species glyph and one reaction glyph with a species reference glyph,
/// every reference resolving and every required attribute present.
const CLEAN: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
      xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
      level="3" version="1" layout:required="false">
  <model id="m">
    <listOfCompartments>
      <compartment id="c" constant="true" size="1"/>
    </listOfCompartments>
    <listOfSpecies>
      <species id="s" compartment="c" constant="false" hasOnlySubstanceUnits="false"
               boundaryCondition="false"/>
    </listOfSpecies>
    <listOfReactions>
      <reaction id="r" reversible="false">
        <listOfReactants>
          <speciesReference id="sr" species="s" constant="true"/>
        </listOfReactants>
      </reaction>
    </listOfReactions>
    <layout:listOfLayouts>
      <layout:layout layout:id="l">
        <layout:dimensions layout:width="10" layout:height="10"/>
        <layout:listOfCompartmentGlyphs>
          <layout:compartmentGlyph layout:id="cg" layout:compartment="c">
            <layout:boundingBox>
              <layout:position layout:x="0" layout:y="0"/>
              <layout:dimensions layout:width="1" layout:height="1"/>
            </layout:boundingBox>
          </layout:compartmentGlyph>
        </layout:listOfCompartmentGlyphs>
        <layout:listOfSpeciesGlyphs>
          <layout:speciesGlyph layout:id="sg" layout:species="s">
            <layout:boundingBox>
              <layout:position layout:x="0" layout:y="0"/>
              <layout:dimensions layout:width="1" layout:height="1"/>
            </layout:boundingBox>
          </layout:speciesGlyph>
        </layout:listOfSpeciesGlyphs>
        <layout:listOfReactionGlyphs>
          <layout:reactionGlyph layout:id="rg" layout:reaction="r">
            <layout:curve>
              <layout:listOfCurveSegments>
                <layout:curveSegment xsi:type="LineSegment">
                  <layout:start layout:x="0" layout:y="0"/>
                  <layout:end layout:x="1" layout:y="1"/>
                </layout:curveSegment>
              </layout:listOfCurveSegments>
            </layout:curve>
            <layout:listOfSpeciesReferenceGlyphs>
              <layout:speciesReferenceGlyph layout:id="srg" layout:speciesReference="sr"
                                            layout:speciesGlyph="sg" layout:role="substrate"/>
            </layout:listOfSpeciesReferenceGlyphs>
          </layout:reactionGlyph>
        </layout:listOfReactionGlyphs>
      </layout:layout>
    </layout:listOfLayouts>
  </model>
</sbml>"#;

/// The rule ids of a document's report. `SbmlIssue::rule` is `&'static str`, so the set outlives
/// the report it is read from.
fn reported(document: &str) -> std::collections::BTreeSet<&'static str> {
    let issues = Sbml::read_str(document)
        .expect("the document is well-formed XML")
        .validate()
        .expect("validation cannot be cancelled");
    issues.iter().map(|issue| issue.rule()).collect()
}

/// The clean document breaks nothing of the package, which is what every test below measures its
/// broken copy against.
#[test]
fn the_clean_document_reports_no_layout_rule() {
    let rules = reported(CLEAN);
    let layout: Vec<&&str> = rules
        .iter()
        .filter(|it| it.starts_with("layout-"))
        .collect();
    assert!(
        layout.is_empty(),
        "the clean document must break no layout rule, but reports {layout:?}"
    );
}

/// A broken value adds exactly one report, the rule of the test: the identifier of the layout is
/// an `SId`, and `1l` does not start with a letter.
#[test]
fn the_layout_identifier_is_an_sid() {
    let broken = CLEAN.replace(r#"layout:id="l""#, r#"layout:id="1l""#);
    assert_ne!(broken, CLEAN);
    let rules = reported(&broken);
    assert!(
        rules.contains("layout-10302"),
        "`layout:id=\"1l\"` must be reported: {rules:?}"
    );
    let added: Vec<_> = rules.difference(&reported(CLEAN)).copied().collect();
    assert_eq!(
        added,
        vec!["layout-10302"],
        "breaking the identifier must add only layout-10302"
    );
}

/// The order of a compartment glyph is a `double`: `true` is not one, `2.5` is.
#[test]
fn the_order_of_a_compartment_glyph_is_a_double() {
    let broken = CLEAN.replace(
        r#"<layout:compartmentGlyph layout:id="cg""#,
        r#"<layout:compartmentGlyph layout:id="cg" layout:order="true""#,
    );
    assert_ne!(broken, CLEAN);
    let rules = reported(&broken);
    assert!(
        rules.contains("layout-20510"),
        "`layout:order=\"true\"` must be reported: {rules:?}"
    );
    let fine = CLEAN.replace(
        r#"<layout:compartmentGlyph layout:id="cg""#,
        r#"<layout:compartmentGlyph layout:id="cg" layout:order="2.5""#,
    );
    assert!(
        !reported(&fine).contains("layout-20510"),
        "`layout:order=\"2.5\"` is a double and must not be reported"
    );
    let added: Vec<_> = rules.difference(&reported(CLEAN)).copied().collect();
    assert_eq!(
        added,
        vec!["layout-20510"],
        "breaking the order must add only layout-20510"
    );
}

/// The role of a species reference glyph is one of the eight literals of `SpeciesReferenceRole`:
/// `normalsubstrate` is not one, `substrate` is.
#[test]
fn the_role_of_a_species_reference_glyph_is_an_enumeration() {
    let broken = CLEAN.replace(
        r#"layout:role="substrate""#,
        r#"layout:role="normalsubstrate""#,
    );
    assert_ne!(broken, CLEAN);
    let rules = reported(&broken);
    assert!(
        rules.contains("layout-21012"),
        "`layout:role=\"normalsubstrate\"` must be reported: {rules:?}"
    );
    let added: Vec<_> = rules.difference(&reported(CLEAN)).copied().collect();
    assert_eq!(
        added,
        vec!["layout-21012"],
        "breaking the role must add only layout-21012"
    );
}

/// The root's `layout:required` is a boolean: `string` is not one.
#[test]
fn the_required_attribute_is_a_boolean() {
    let broken = CLEAN.replace(r#"layout:required="false""#, r#"layout:required="string""#);
    assert_ne!(broken, CLEAN);
    let rules = reported(&broken);
    assert!(
        rules.contains("layout-20102"),
        "`layout:required=\"string\"` must be reported: {rules:?}"
    );
    let added: Vec<_> = rules.difference(&reported(CLEAN)).copied().collect();
    assert_eq!(
        added,
        vec!["layout-20102"],
        "breaking the value must add only layout-20102"
    );
}

/// The root's `layout:required` must be `false`: the well-formed boolean `true` is what the rule
/// forbids, and a value that is not a boolean at all belongs to `layout-20102` (the partition the
/// value-rule table documents).
#[test]
fn the_required_attribute_is_false() {
    let broken = CLEAN.replace(r#"layout:required="false""#, r#"layout:required="true""#);
    assert_ne!(broken, CLEAN);
    let rules = reported(&broken);
    assert!(
        rules.contains("layout-20103"),
        "`layout:required=\"true\"` must be reported: {rules:?}"
    );
    assert!(
        !rules.contains("layout-20102"),
        "`true` is a boolean, so layout-20102 must stay silent: {rules:?}"
    );
    let added: Vec<_> = rules.difference(&reported(CLEAN)).copied().collect();
    assert_eq!(
        added,
        vec!["layout-20103"],
        "breaking the value must add only layout-20103"
    );
}
