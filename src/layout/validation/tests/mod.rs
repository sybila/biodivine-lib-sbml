mod attribute_rules;
mod bounding_box;
mod curve;
mod curve_segment_rules;
mod document;
mod value_rules;

use crate::{Sbml, SbmlIssue};

/// The rule ids of a report, so a test asserts the rule it is about and not the exact size of a
/// report of a document that is minimal on purpose.
pub(crate) fn rules_of(issues: &[SbmlIssue]) -> std::collections::BTreeSet<&str> {
    issues.iter().map(|issue| issue.rule()).collect()
}

/// The rules each fixture reports, in the order of the report. A rule that is
/// reported several times in a row is listed once.
#[test]
fn every_fixture_reports_exactly_its_rules() {
    for (name, expected) in [
        ("reference_glyph_test", &[][..]),
        (
            "compartment_glyph_test",
            // This document gives two compartment glyphs the same `layout:id` (`cg0`), which the
            // identifier union `layout-10301` reports on the document pass (before the walk). Its
            // species also sit in a compartment named `default`, which the model does not define,
            // so rule 20601 reports every one of them before the layout rules of the package walk
            // (libSBML reports the same eight). The fixture stays verbatim.
            &["layout-10301", "20601", "layout-20509", "layout-20508"][..],
        ),
        ("empty_list", &["layout-20202"][..]),
        ("test_20310", &["layout-20310"][..]),
        ("test_20803", &["layout-20803", "layout-21008"][..]),
        ("test_21204", &["layout-21204", "not-validated"][..]),
        ("test_21305", &["layout-21305"][..]),
        // This fixture carries an incidental `layout:id="10"` on a `<position>`, which is not an
        // `SId`: the identifier-syntax rule `layout-10302` (added in this stage) reports it, next
        // to the `layout-21703` the fixture is about. The fixture stays verbatim.
        (
            "test_21703",
            &["layout-21703", "layout-10302", "not-validated"][..],
        ),
    ] {
        let path = format!("test-inputs/test-layout/{name}.xml");
        let issues = Sbml::read_path(&path).unwrap().validate().unwrap();
        let mut rules: Vec<&str> = issues.iter().map(|issue| issue.rule()).collect();
        rules.dedup();
        assert_eq!(rules, expected, "{name}: {issues:#?}");
    }
}

/// A glyph's references are reported under the rules of the glyph's own class, not the class the
/// shared checks were first written for.
///
/// The appendix numbers the same three questions about a glyph's references per class: a
/// ReferenceGlyph's `glyph` is `layout-21111` (a dangling or wrongly-typed value), its
/// `reference` is `layout-21108`, and a TextGlyph's `originOfText` is `layout-20908`. Before the
/// per-class ids, all three were reported under a CompartmentGlyph's or GeneralGlyph's id.
#[test]
fn reference_rules_are_reported_under_the_class_own_ids() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
      level="3" version="1" layout:required="false">
  <model id="m">
    <listOfCompartments><compartment id="c" size="1" constant="true"/></listOfCompartments>
    <layout:listOfLayouts>
      <layout:layout layout:id="l">
        <layout:dimensions layout:width="1" layout:height="1"/>
        <layout:listOfAdditionalGraphicalObjects>
          <layout:generalGlyph layout:id="gg">
            <layout:listOfReferenceGlyphs>
              <layout:referenceGlyph layout:id="rg" layout:glyph="ghost" layout:reference="ghost">
                <layout:boundingBox>
                  <layout:position layout:x="0" layout:y="0"/>
                  <layout:dimensions layout:width="1" layout:height="1"/>
                </layout:boundingBox>
              </layout:referenceGlyph>
            </layout:listOfReferenceGlyphs>
            <layout:boundingBox>
              <layout:position layout:x="0" layout:y="0"/>
              <layout:dimensions layout:width="1" layout:height="1"/>
            </layout:boundingBox>
          </layout:generalGlyph>
        </layout:listOfAdditionalGraphicalObjects>
        <layout:listOfTextGlyphs>
          <layout:textGlyph layout:id="tg" layout:originOfText="ghost">
            <layout:boundingBox>
              <layout:position layout:x="0" layout:y="0"/>
              <layout:dimensions layout:width="1" layout:height="1"/>
            </layout:boundingBox>
          </layout:textGlyph>
        </layout:listOfTextGlyphs>
      </layout:layout>
    </layout:listOfLayouts>
  </model>
</sbml>"#;
    let issues = Sbml::read_str(document)
        .expect("the document is well-formed XML")
        .validate()
        .expect("validation cannot be cancelled");
    let rules = rules_of(&issues);
    assert!(
        rules.contains("layout-21111"),
        "the dangling glyph is reported under the ReferenceGlyph's own rule: {rules:?}"
    );
    assert!(
        rules.contains("layout-21108"),
        "the dangling reference is reported under the ReferenceGlyph's own rule: {rules:?}"
    );
    assert!(
        rules.contains("layout-20908"),
        "the dangling originOfText is reported under the TextGlyph's own rule: {rules:?}"
    );
    assert!(
        !rules.contains("layout-20508") && !rules.contains("layout-20808"),
        "no CompartmentGlyph or GeneralGlyph id appears in the report: {rules:?}"
    );
}

/// An unreadable `metaidRef` is reported under the class's syntax and existence rules instead of
/// panicking the walk.
///
/// The typed read of the attribute maps a value that does not convert to "no value", and the
/// same-element rule used to unwrap that read on the strength of the *raw* attribute being there -
/// a document with `layout:metaidRef="!!!bad"` panicked `Sbml::validate` before both halves of
/// the reference pair learned to read the raw value.
#[test]
fn an_unreadable_metaid_ref_is_reported_not_panicked() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
      level="3" version="1" layout:required="false">
  <model id="m">
    <listOfCompartments>
      <compartment id="c" size="1" constant="true" metaid="mc"/>
    </listOfCompartments>
    <layout:listOfLayouts>
      <layout:layout layout:id="l">
        <layout:dimensions layout:width="1" layout:height="1"/>
        <layout:listOfCompartmentGlyphs>
          <layout:compartmentGlyph layout:id="cg" layout:compartment="c" layout:metaidRef="!!!bad">
            <layout:boundingBox>
              <layout:position layout:x="0" layout:y="0"/>
              <layout:dimensions layout:width="1" layout:height="1"/>
            </layout:boundingBox>
          </layout:compartmentGlyph>
        </layout:listOfCompartmentGlyphs>
      </layout:layout>
    </layout:listOfLayouts>
  </model>
</sbml>"#;
    let issues = Sbml::read_str(document)
        .expect("the document is well-formed XML")
        .validate()
        .expect("validation cannot be cancelled");
    let rules = rules_of(&issues);
    assert!(
        rules.contains("layout-20505") && rules.contains("layout-20506"),
        "the IDREF syntax rule and the existence rule both answer the unreadable value: {rules:?}"
    );
}

#[test]
fn a_compartment_reference_requires_a_core_compartment_outside_payload() {
    let source = std::fs::read_to_string("test-inputs/test-layout/layout_example.xml").unwrap();
    let source = source.replace(
        "layout:compartment=\"default\"",
        "layout:compartment=\"missing_c\"",
    );
    for lookalike in [
        r#"<annotation><other:compartment xmlns:other="urn:example" id="missing_c"/></annotation>"#,
        r#"<layout:compartment layout:id="missing_c"/>"#,
    ] {
        let document = source.replace(
            "<listOfCompartments>",
            &format!("{lookalike}<listOfCompartments>"),
        );
        let issues = Sbml::read_str(&document).unwrap().validate().unwrap();
        assert!(rules_of(&issues).contains("layout-20508"), "{lookalike}");
    }
}

/// A species glyph whose `species` names an element of another type is a violation of the same
/// rule as one that names nothing: `layout-20608` demands "the id of an existing Species", and the
/// reference resolves to whichever element carries the id.
#[test]
fn a_species_glyph_may_not_name_an_element_of_another_type() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
      level="3" version="1" layout:required="false">
  <model id="m">
    <listOfCompartments><compartment id="c" size="1" constant="true"/></listOfCompartments>
    <listOfReactions><reaction id="r" reversible="false"/></listOfReactions>
    <layout:listOfLayouts>
      <layout:layout layout:id="l">
        <layout:dimensions layout:width="1" layout:height="1"/>
        <layout:listOfSpeciesGlyphs>
          <layout:speciesGlyph layout:id="sg" layout:species="r">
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
    let issues = Sbml::read_str(document)
        .expect("the document is well-formed XML")
        .validate()
        .expect("validation cannot be cancelled");
    assert!(
        rules_of(&issues).contains("layout-20608"),
        "a species reference that names a reaction is reported: {:?}",
        rules_of(&issues)
    );
}

/// A species reference glyph inside a sub-glyph list is validated as one.
///
/// `listOfSubGlyphs` may contain every glyph class (rule `layout-20812`), and the dispatch that
/// hands a `GraphicalObject` wrapper to its variant used to know six of the seven names - a
/// species reference glyph inside a sub-glyph list was walked as a bare graphical object, and its
/// `speciesGlyph` reference (rule `layout-21011`) was never checked.
#[test]
fn a_species_reference_glyph_in_a_sub_glyph_list_is_validated() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
      level="3" version="1" layout:required="false">
  <model id="m">
    <listOfCompartments><compartment id="c" size="1" constant="true"/></listOfCompartments>
    <layout:listOfLayouts>
      <layout:layout layout:id="l">
        <layout:dimensions layout:width="1" layout:height="1"/>
        <layout:listOfAdditionalGraphicalObjects>
          <layout:generalGlyph layout:id="gg">
            <layout:listOfSubGlyphs>
              <layout:speciesReferenceGlyph layout:id="srg" layout:speciesGlyph="ghost">
                <layout:boundingBox>
                  <layout:position layout:x="0" layout:y="0"/>
                  <layout:dimensions layout:width="1" layout:height="1"/>
                </layout:boundingBox>
              </layout:speciesReferenceGlyph>
            </layout:listOfSubGlyphs>
            <layout:boundingBox>
              <layout:position layout:x="0" layout:y="0"/>
              <layout:dimensions layout:width="1" layout:height="1"/>
            </layout:boundingBox>
          </layout:generalGlyph>
        </layout:listOfAdditionalGraphicalObjects>
      </layout:layout>
    </layout:listOfLayouts>
  </model>
</sbml>"#;
    let issues = Sbml::read_str(document)
        .expect("the document is well-formed XML")
        .validate()
        .expect("validation cannot be cancelled");
    assert!(
        rules_of(&issues).contains("layout-21011"),
        "the sub-glyph's speciesGlyph reference is checked: {:?}",
        rules_of(&issues)
    );
}

/// A `graphicalObject` must contain *exactly one* `boundingBox`, so two of them are
/// `layout-20407` - the same rule a missing one breaks - not `layout-20403`, which is
/// the package half of the content model and answers a stray Layout child.
/// (`layout-20407-fail-01-01`: two `boundingBox` children.)
#[test]
fn a_graphical_object_with_two_bounding_boxes_reports_layout_20407() {
    let document = |bounding_boxes: &str| {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
      level="3" version="1" layout:required="false">
  <model id="m">
    <listOfCompartments><compartment id="c" size="1" constant="true"/></listOfCompartments>
    <layout:listOfLayouts>
      <layout:layout layout:id="l">
        <layout:dimensions layout:width="1" layout:height="1"/>
        <layout:listOfAdditionalGraphicalObjects>
          <layout:graphicalObject layout:id="g">
{bounding_boxes}
          </layout:graphicalObject>
        </layout:listOfAdditionalGraphicalObjects>
      </layout:layout>
    </layout:listOfLayouts>
  </model>
</sbml>"#
        )
    };
    let box_ = |id: &str| {
        format!(
            r#"            <layout:boundingBox layout:id="{id}">
              <layout:position layout:x="0" layout:y="0"/>
              <layout:dimensions layout:width="1" layout:height="1"/>
            </layout:boundingBox>"#
        )
    };
    let two = document(&format!("{}\n{}", box_("bb1"), box_("bb2")));
    let issues = Sbml::read_str(&two)
        .expect("the document is well-formed XML")
        .validate()
        .expect("validation cannot be cancelled");
    let rules = rules_of(&issues);
    assert!(
        rules.contains("layout-20407"),
        "two boundingBox children break the exactly-one rule: {rules:?}"
    );
    assert!(
        !rules.contains("layout-20403"),
        "no at-most-one report for the duplicate: {rules:?}"
    );

    // The missing case already reported `layout-20407`; it stays that way.
    let none = document("");
    let issues = Sbml::read_str(&none)
        .expect("the document is well-formed XML")
        .validate()
        .expect("validation cannot be cancelled");
    assert!(
        rules_of(&issues).contains("layout-20407"),
        "no boundingBox at all also breaks the exactly-one rule: {:?}",
        rules_of(&issues)
    );
}
