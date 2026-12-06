use super::rules_of;
use crate::Sbml;

/// ### Rule layout-21503
/// A `LineSegment` must specify the two `Point` elements `start` and `end`. No other elements from
/// the Layout namespace are permitted on a `LineSegment`.
///
/// The document carries a curve segment whose `xsi:type` says `LineSegment` and which also has the
/// two base points of a cubic bezier, so each of them is an element the Layout namespace does not
/// permit there: one issue per element. (The document reports other rules as well, because the
/// fixture is a minimal model: its species reference glyph points at a species reference the model
/// does not define.)
#[test]
fn check_layout_21503() {
    let doc = Sbml::read_path("test-inputs/test-layout/test_21503.xml");
    let issues = doc.unwrap().validate().unwrap();

    let segment_issues = issues
        .iter()
        .filter(|issue| issue.rule() == "layout-21503")
        .count();
    assert_eq!(
        segment_issues,
        2,
        "One issue per element the Layout namespace does not permit: {:?}",
        issues.iter().map(|issue| issue.rule()).collect::<Vec<_>>()
    );
}

/// A curve segment is validated once, so its one `metaid` is not reported as a duplicate.
///
/// The two wrappers of a `<layout:curveSegment>` (`LineSegment` and, through `xsi:type`, its
/// subtype `CubicBezier`) used to validate the element's `sBase` part each: the identifier and
/// metaid rules ran twice on one element, and the second insertion of the same `metaid` into the
/// uniqueness set was reported as `10307`. The corpus document `layout-21602-fail-01-01` carries
/// exactly one `metaid` and was reported for it, which the walk guard used to hide.
#[test]
fn a_cubic_bezier_is_validated_once() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
      xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
      level="3" version="1" layout:required="false">
  <model id="m">
    <listOfCompartments><compartment id="c" size="1" constant="true"/></listOfCompartments>
    <layout:listOfLayouts>
      <layout:layout layout:id="l">
        <layout:dimensions layout:width="1" layout:height="1"/>
        <layout:listOfAdditionalGraphicalObjects>
        <layout:generalGlyph layout:id="g">
        <layout:curve>
          <layout:listOfCurveSegments>
          <layout:curveSegment xsi:type="CubicBezier" metaid="_vv">
            <layout:start layout:x="0" layout:y="0"/>
            <layout:basePoint1 layout:x="1" layout:y="1"/>
            <layout:basePoint2 layout:x="2" layout:y="2"/>
            <layout:end layout:x="3" layout:y="3"/>
          </layout:curveSegment>
          </layout:listOfCurveSegments>
        </layout:curve>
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
    let ids: Vec<&str> = issues.iter().map(|issue| issue.rule()).collect();
    // The document is valid, so the segment is not skipped either: a skipped element would report
    // `not-validated` and this test would pass for the wrong reason.
    assert!(
        ids.is_empty(),
        "a valid document with one `metaid` reports nothing: {ids:?}"
    );
}

/// Two elements that share a `metaid` are still reported, so the single-visit fix did not disable
/// the rule: the check runs once per element, not never.
#[test]
fn two_elements_with_one_metaid_are_still_reported() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
      xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
      level="3" version="1" layout:required="false">
  <model id="m">
    <listOfCompartments><compartment id="c" size="1" constant="true"/></listOfCompartments>
    <layout:listOfLayouts>
      <layout:layout layout:id="l">
        <layout:dimensions layout:width="1" layout:height="1"/>
        <layout:listOfAdditionalGraphicalObjects>
        <layout:generalGlyph layout:id="g">
        <layout:curve>
          <layout:listOfCurveSegments>
          <layout:curveSegment xsi:type="CubicBezier" metaid="_vv">
            <layout:start layout:x="0" layout:y="0"/>
            <layout:basePoint1 layout:x="1" layout:y="1"/>
            <layout:basePoint2 layout:x="2" layout:y="2"/>
            <layout:end layout:x="3" layout:y="3"/>
          </layout:curveSegment>
          <layout:curveSegment xsi:type="LineSegment" metaid="_vv2">
            <layout:start layout:x="0" layout:y="0" metaid="_vv"/>
            <layout:end layout:x="1" layout:y="1"/>
          </layout:curveSegment>
          </layout:listOfCurveSegments>
        </layout:curve>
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
    let ids: Vec<&str> = issues.iter().map(|issue| issue.rule()).collect();
    assert!(
        ids.contains(&"10307"),
        "two elements that share a `metaid` are reported: {ids:?}"
    );
}

/// A cubic bezier with a missing base point is reported once, under the variant's own rule.
///
/// The element check reports the missing point as `layout-21603` ("A CubicBezier must specify the
/// four Point elements start, basePoint1, basePoint2 and end"), and the object walk used to report
/// it a second time as a `layout-10402` "sanity check" - an id whose rule text says nothing about
/// children. The walk now descends only into the points the document has.
#[test]
fn a_bezier_with_a_missing_base_point_is_reported_once() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
      xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
      level="3" version="1" layout:required="false">
  <model id="m">
    <listOfCompartments><compartment id="c" size="1" constant="true"/></listOfCompartments>
    <layout:listOfLayouts>
      <layout:layout layout:id="l">
        <layout:dimensions layout:width="1" layout:height="1"/>
        <layout:listOfAdditionalGraphicalObjects>
          <layout:generalGlyph layout:id="g">
            <layout:curve>
              <layout:listOfCurveSegments>
                <layout:curveSegment xsi:type="CubicBezier">
                  <layout:start layout:x="0" layout:y="0"/>
                  <layout:basePoint2 layout:x="2" layout:y="2"/>
                  <layout:end layout:x="3" layout:y="3"/>
                </layout:curveSegment>
              </layout:listOfCurveSegments>
            </layout:curve>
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
    let rules = rules_of(&issues);
    assert!(
        rules.contains("layout-21603"),
        "the missing base point is reported under the variant's rule: {rules:?}"
    );
    assert!(
        !rules.contains("layout-10402"),
        "no second report under the xsi:type rule: {rules:?}"
    );
}
