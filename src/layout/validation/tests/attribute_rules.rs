//! The package-attribute rules of the Layout package: the rows of
//! [`crate::constants::element::PACKAGE_ATTRIBUTE_RULES`] that state the Layout-namespace half of
//! a class's attribute set. One document that breaks only the rule, and the same document without
//! the stray attribute.
//!
//! The two rules here are the `boundingBox` (`layout-21304`: the optional `layout:id` and no other
//! Layout attribute) and the `curve` (`layout-21404`: no Layout attribute at all). The two curve
//! segments state the same kind of rule but depend on their `xsi:type`, so they are reported by the
//! curve-segment check, not by a row of that table.

use crate::Sbml;

/// The rule ids of a document's report.
fn reported(document: &str) -> std::collections::BTreeSet<&'static str> {
    let issues = Sbml::read_str(document)
        .expect("the document is well-formed XML")
        .validate()
        .expect("validation cannot be cancelled");
    issues.iter().map(|issue| issue.rule()).collect()
}

/// A small document with one bounding box (in a species glyph) and one curve (in a reaction glyph),
/// neither carrying a stray Layout attribute.
const CLEAN: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
      xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
      level="3" version="1" layout:required="false">
  <model id="m">
    <listOfCompartments><compartment id="c" constant="true" size="1"/></listOfCompartments>
    <listOfSpecies>
      <species id="s" compartment="c" constant="false" hasOnlySubstanceUnits="false"
               boundaryCondition="false"/>
    </listOfSpecies>
    <listOfReactions>
      <reaction id="r" reversible="false">
        <listOfReactants><speciesReference id="sr" species="s" constant="true"/></listOfReactants>
      </reaction>
    </listOfReactions>
    <layout:listOfLayouts>
      <layout:layout layout:id="l">
        <layout:dimensions layout:width="10" layout:height="10"/>
        <layout:listOfSpeciesGlyphs>
          <layout:speciesGlyph layout:id="sg" layout:species="s">
            <layout:boundingBox layout:id="bb">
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
          </layout:reactionGlyph>
        </layout:listOfReactionGlyphs>
      </layout:layout>
    </layout:listOfLayouts>
  </model>
</sbml>"#;

/// The clean document breaks no layout attribute-set rule.
#[test]
fn the_clean_document_reports_no_attribute_rule() {
    let rules = reported(CLEAN);
    for rule in ["layout-21304", "layout-21404"] {
        assert!(
            !rules.contains(rule),
            "the clean document must not report {rule}: {rules:?}"
        );
    }
}

/// ### Rule layout-21304
/// A bounding box may carry the optional `layout:id` and no other Layout attribute: a stray
/// `layout:compartment` is reported, and the optional `layout:id` alone is not.
#[test]
fn a_bounding_box_permits_only_its_identifier() {
    let stray = CLEAN.replace(
        r#"<layout:boundingBox layout:id="bb">"#,
        r#"<layout:boundingBox layout:id="bb" layout:compartment="c">"#,
    );
    assert_ne!(stray, CLEAN);
    assert!(
        reported(&stray).contains("layout-21304"),
        "a stray Layout attribute on a boundingBox must be reported: {:?}",
        reported(&stray)
    );
    // The optional `layout:id` the clean document already carries is permitted, so the clean
    // document does not report the rule (asserted above); a bounding box without it does not
    // either, because the attribute is optional.
    let no_id = CLEAN.replace(
        r#"<layout:boundingBox layout:id="bb">"#,
        "<layout:boundingBox>",
    );
    assert!(
        !reported(&no_id).contains("layout-21304"),
        "a bounding box without layout:id is permitted: {:?}",
        reported(&no_id)
    );
}

/// ### Rule layout-21404
/// A curve carries no Layout attribute at all: a `layout:id` on it is reported, and the clean
/// curve (with none) is not.
#[test]
fn a_curve_permits_no_layout_attribute() {
    let stray = CLEAN.replace("<layout:curve>", r#"<layout:curve layout:id="ww">"#);
    assert_ne!(stray, CLEAN);
    assert!(
        reported(&stray).contains("layout-21404"),
        "a Layout attribute on a curve must be reported: {:?}",
        reported(&stray)
    );
    assert!(
        !reported(CLEAN).contains("layout-21404"),
        "a curve with no Layout attribute must not be reported"
    );
}
