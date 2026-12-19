//! The curve-segment rules of the Layout package: the six that depend on the `xsi:type`
//! discriminator and are therefore reported by `check_curve_segment_variant_rules` rather than by a
//! row of the element-keyed tables. One document that breaks only the rule, and the same document
//! with the fault removed.
//!
//! The three pairs are the two shapes of a `<curveSegment>`: a `LineSegment` (`-21501` core child,
//! `-21502` core attribute, `-21504` Layout attribute) and a `CubicBezier` (`-21601`, `-21602`,
//! `-21604`). Each test breaks one shape and asks for the difference of the two reports: it must be
//! exactly the rule of the variant the fault breaks.

use crate::Sbml;

/// The rule ids of a document's report, in report order and with repeats.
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

/// A document whose reaction glyph's curve holds one of each shape, both clean: the line segment
/// has its two points, the cubic bezier its four, and neither carries a stray attribute or child.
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
        <layout:listOfReactionGlyphs>
          <layout:reactionGlyph layout:id="rg" layout:reaction="r">
            <layout:curve>
              <layout:listOfCurveSegments>
                <layout:curveSegment xsi:type="LineSegment">
                  <layout:start layout:x="0" layout:y="0"/>
                  <layout:end layout:x="1" layout:y="1"/>
                </layout:curveSegment>
                <layout:curveSegment xsi:type="CubicBezier">
                  <layout:start layout:x="0" layout:y="0"/>
                  <layout:basePoint1 layout:x="1" layout:y="0"/>
                  <layout:basePoint2 layout:x="2" layout:y="1"/>
                  <layout:end layout:x="3" layout:y="1"/>
                </layout:curveSegment>
              </layout:listOfCurveSegments>
            </layout:curve>
          </layout:reactionGlyph>
        </layout:listOfReactionGlyphs>
      </layout:layout>
    </layout:listOfLayouts>
  </model>
</sbml>"#;

/// The clean document breaks none of the six.
#[test]
fn the_clean_document_reports_no_curve_segment_rule() {
    let rules = reported(CLEAN);
    for rule in [
        "layout-21501",
        "layout-21502",
        "layout-21504",
        "layout-21601",
        "layout-21602",
        "layout-21604",
    ] {
        assert!(
            count_of(&rules, rule) == 0,
            "the clean document must not report {rule}: {rules:?}"
        );
    }
}

/// A stray Core attribute on a line segment is `layout-21502`, on a cubic bezier `layout-21602`,
/// and the optional `metaid`/`sboTerm` are not a fault.
#[test]
fn the_core_attribute_half_is_variant_specific() {
    let line = CLEAN.replace(
        r#"<layout:curveSegment xsi:type="LineSegment">"#,
        r#"<layout:curveSegment xsi:type="LineSegment" value="2">"#,
    );
    assert_eq!(count_of(&reported(&line), "layout-21502"), 1);
    assert_eq!(count_of(&reported(&line), "layout-21602"), 0);

    let bezier = CLEAN.replace(
        r#"<layout:curveSegment xsi:type="CubicBezier">"#,
        r#"<layout:curveSegment xsi:type="CubicBezier" units="m">"#,
    );
    assert_eq!(count_of(&reported(&bezier), "layout-21602"), 1);
    assert_eq!(count_of(&reported(&bezier), "layout-21502"), 0);

    // The two optional Core attributes are permitted on both shapes.
    let permitted = CLEAN
        .replace(
            r#"<layout:curveSegment xsi:type="LineSegment">"#,
            r#"<layout:curveSegment xsi:type="LineSegment" metaid="mid" sboTerm="SBO:0000001">"#,
        )
        .replace(
            r#"<layout:curveSegment xsi:type="CubicBezier">"#,
            r#"<layout:curveSegment xsi:type="CubicBezier" metaid="mid2" sboTerm="SBO:0000001">"#,
        );
    let rules = reported(&permitted);
    assert_eq!(count_of(&rules, "layout-21502"), 0);
    assert_eq!(count_of(&rules, "layout-21602"), 0);
}

/// A segment whose `xsi:type` is missing or names no shape has no variant rule to break, so a
/// stray Core attribute on it keeps the generic unknown-attribute report (rule 10102) instead of
/// going unreported.
#[test]
fn a_segment_without_a_shape_keeps_the_generic_attribute_report() {
    for discriminator in ["", r#" xsi:type="Spline""#] {
        let without = CLEAN.replace(
            r#"<layout:curveSegment xsi:type="LineSegment">"#,
            &format!("<layout:curveSegment{discriminator}>"),
        );
        let with = CLEAN.replace(
            r#"<layout:curveSegment xsi:type="LineSegment">"#,
            &format!(r#"<layout:curveSegment{discriminator} value="2">"#),
        );
        let (without, with) = (reported(&without), reported(&with));
        assert_eq!(
            count_of(&with, "10102"),
            count_of(&without, "10102") + 1,
            "the stray attribute must be reported once: {with:?}"
        );
        assert_eq!(count_of(&with, "layout-21502"), 0);
        assert_eq!(count_of(&with, "layout-21602"), 0);
    }
}

/// A Layout attribute on a line segment is `layout-21504`, on a cubic bezier `layout-21604`.
#[test]
fn the_layout_attribute_half_is_variant_specific() {
    let line = CLEAN.replace(
        r#"<layout:curveSegment xsi:type="LineSegment">"#,
        r#"<layout:curveSegment xsi:type="LineSegment" layout:species="s">"#,
    );
    assert_eq!(count_of(&reported(&line), "layout-21504"), 1);
    assert_eq!(count_of(&reported(&line), "layout-21604"), 0);

    let bezier = CLEAN.replace(
        r#"<layout:curveSegment xsi:type="CubicBezier">"#,
        r#"<layout:curveSegment xsi:type="CubicBezier" layout:metaIdRef="ss">"#,
    );
    assert_eq!(count_of(&reported(&bezier), "layout-21604"), 1);
    assert_eq!(count_of(&reported(&bezier), "layout-21504"), 0);
}

/// A Core child other than `notes` and `annotation` is `layout-21501` on a line segment and
/// `layout-21601` on a cubic bezier; `notes` and `annotation` are permitted.
#[test]
fn the_core_content_half_is_variant_specific() {
    let line = CLEAN.replace(
        r#"<layout:end layout:x="1" layout:y="1"/>
                </layout:curveSegment>"#,
        r#"<layout:end layout:x="1" layout:y="1"/>
                  <parameter/>
                </layout:curveSegment>"#,
    );
    assert_ne!(line, CLEAN);
    assert_eq!(count_of(&reported(&line), "layout-21501"), 1);
    assert_eq!(count_of(&reported(&line), "layout-21601"), 0);

    let bezier = CLEAN.replace(
        r#"<layout:end layout:x="3" layout:y="1"/>
                </layout:curveSegment>"#,
        r#"<layout:end layout:x="3" layout:y="1"/>
                  <parameter/>
                </layout:curveSegment>"#,
    );
    assert_ne!(bezier, CLEAN);
    assert_eq!(count_of(&reported(&bezier), "layout-21601"), 1);
    assert_eq!(count_of(&reported(&bezier), "layout-21501"), 0);

    // The two permitted Core subobjects are not a fault.
    let permitted = CLEAN.replace(
        r#"<layout:end layout:x="1" layout:y="1"/>
                </layout:curveSegment>"#,
        r#"<layout:end layout:x="1" layout:y="1"/>
                  <annotation/>
                </layout:curveSegment>"#,
    );
    let rules = reported(&permitted);
    assert_eq!(count_of(&rules, "layout-21501"), 0);
    assert_eq!(count_of(&rules, "layout-21601"), 0);
}
