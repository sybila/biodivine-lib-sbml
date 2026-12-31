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
    <listOfCompartments><compartment id="c" size="1" constant="true" units="dimensionless"/></listOfCompartments>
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
    <listOfCompartments><compartment id="c" size="1" constant="true" units="dimensionless"/></listOfCompartments>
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
    <listOfCompartments><compartment id="c" size="1" constant="true" units="dimensionless"/></listOfCompartments>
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

/// The curve segments of one document, in the glyph of a minimal model.
///
/// The model carries what a layout document needs to be valid on its own: one compartment (a
/// glyph may not reference a species, but the model must exist) and one layout with the two
/// required subobjects. Only the segments differ between the rows below.
fn document_with_segments(segments: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core"
      xmlns:layout="http://www.sbml.org/sbml/level3/version1/layout/version1"
      xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
      xmlns:foo="https://example.org/foo"
      level="3" version="1" layout:required="false">
  <model id="m">
    <listOfCompartments><compartment id="c" size="1" constant="true" units="dimensionless"/></listOfCompartments>
    <layout:listOfLayouts>
      <layout:layout layout:id="l">
        <layout:dimensions layout:width="1" layout:height="1"/>
        <layout:listOfAdditionalGraphicalObjects>
          <layout:generalGlyph layout:id="g">
            <layout:curve>
              <layout:listOfCurveSegments>
{segments}
              </layout:listOfCurveSegments>
            </layout:curve>
          </layout:generalGlyph>
        </layout:listOfAdditionalGraphicalObjects>
      </layout:layout>
    </layout:listOfLayouts>
  </model>
</sbml>"#
    )
}

/// The rules the document that carries `segments` is reported for.
///
/// The local variant stays because the table rows below assert a `Vec` of expected ids, not a
/// set; the shared helper returns the same ids sorted, so the comparison is unchanged.
fn rules_of_segments(segments: &str) -> Vec<String> {
    crate::test_support::rules_of(&document_with_segments(segments))
        .into_iter()
        .collect()
}

/// A child of a curve segment is reported **once**, under the rule of its variant.
///
/// A `<curveSegment>` is a `LineSegment` or a `CubicBezier`, and only the `xsi:type` discriminator
/// says which. The variant's rule (`layout-21503` / `layout-21603`) both names the points the
/// variant requires and forbids every other element of the Layout namespace, and the check in this
/// module reads the discriminator and reports it. The generic content-model check
/// (`validate_allowed_children`) is keyed on the tag name alone, so it answered the same stray
/// Layout child a second time under the general rule `10102` - one defect reported twice, and the
/// second report under a rule that names neither the variant nor the Layout namespace.
///
/// The rows pin the three directions: a stray Layout child keeps exactly its variant's point rule
/// (`layout-21503` / `layout-21603`, and no `10102`); a stray *Core* child keeps the variant's
/// core-content rule (`layout-21501` / `layout-21601`, "No other elements from the SBML Level 3
/// Core namespace are permitted"), which the curve-segment check reports from the discriminator
/// because the generic check is keyed on the tag name alone and cannot see the variant; and a stray
/// child in a *foreign* namespace - which no Layout rule speaks about - still gets `10102`. A
/// well-formed segment of either variant gets nothing.
#[test]
fn a_segment_child_is_reported_once_under_the_rule_of_its_variant() {
    struct Row {
        name: &'static str,
        segments: &'static str,
        expected: &'static [&'static str],
    }

    let rows = [
        Row {
            name: "a LineSegment with a stray Layout child",
            segments: r#"                <layout:curveSegment xsi:type="LineSegment">
                  <layout:start layout:x="0" layout:y="0"/>
                  <layout:end layout:x="1" layout:y="1"/>
                  <layout:position layout:x="2" layout:y="2"/>
                </layout:curveSegment>"#,
            expected: &["layout-21503"],
        },
        Row {
            name: "a CubicBezier with a stray Layout child",
            segments: r#"                <layout:curveSegment xsi:type="CubicBezier">
                  <layout:start layout:x="0" layout:y="0"/>
                  <layout:basePoint1 layout:x="1" layout:y="1"/>
                  <layout:basePoint2 layout:x="2" layout:y="2"/>
                  <layout:end layout:x="3" layout:y="3"/>
                  <layout:position layout:x="4" layout:y="4"/>
                </layout:curveSegment>"#,
            expected: &["layout-21603"],
        },
        Row {
            name: "a LineSegment with a stray core child",
            segments: r#"                <layout:curveSegment xsi:type="LineSegment">
                  <layout:start layout:x="0" layout:y="0"/>
                  <layout:end layout:x="1" layout:y="1"/>
                  <compartment id="c2" size="1" constant="true"/>
                </layout:curveSegment>"#,
            expected: &["layout-21501"],
        },
        Row {
            name: "a LineSegment with a stray foreign child",
            segments: r#"                <layout:curveSegment xsi:type="LineSegment">
                  <layout:start layout:x="0" layout:y="0"/>
                  <layout:end layout:x="1" layout:y="1"/>
                  <foo:position/>
                </layout:curveSegment>"#,
            expected: &["10102"],
        },
        Row {
            name: "a well-formed LineSegment",
            segments: r#"                <layout:curveSegment xsi:type="LineSegment">
                  <layout:start layout:x="0" layout:y="0"/>
                  <layout:end layout:x="1" layout:y="1"/>
                </layout:curveSegment>"#,
            expected: &[],
        },
        Row {
            name: "a well-formed CubicBezier",
            segments: r#"                <layout:curveSegment xsi:type="CubicBezier">
                  <layout:start layout:x="0" layout:y="0"/>
                  <layout:basePoint1 layout:x="1" layout:y="1"/>
                  <layout:basePoint2 layout:x="2" layout:y="2"/>
                  <layout:end layout:x="3" layout:y="3"/>
                </layout:curveSegment>"#,
            expected: &[],
        },
    ];

    for row in rows {
        let rules = rules_of_segments(row.segments);
        assert_eq!(
            rules, row.expected,
            "{}: the segment is reported for these rules",
            row.name
        );
    }
}

/// A point of a curve segment is an element of the **Layout** namespace.
///
/// `layout-21503` requires the two `Point` elements `start` and `end` of a `LineSegment`, and the
/// two are elements of the Layout package. The check used to match a child by its tag name alone,
/// so a foreign `<foo:start/>` satisfied the requirement: the segment carried no Layout point at
/// all, yet `layout-21503` was silent about the missing one, and the foreign element was reported
/// as an undefined element of its own namespace by the generic child check. The rows pin that the
/// requirement is now about the package's own element, that the foreign element keeps its own
/// report, and that a real Layout point still satisfies the rule (the fix did not make the check
/// blind to the points it requires).
#[test]
fn a_segment_point_is_a_layout_element() {
    struct Row {
        name: &'static str,
        segments: &'static str,
        expected: &'static [&'static str],
    }

    let rows = [
        Row {
            name: "a foreign `start` is no point, and is still an undefined element itself",
            segments: r#"                <layout:curveSegment xsi:type="LineSegment">
                  <foo:start/>
                  <layout:end layout:x="1" layout:y="1"/>
                </layout:curveSegment>"#,
            expected: &["10102", "layout-21503"],
        },
        Row {
            name: "a foreign `start` next to a real one is not a second point",
            segments: r#"                <layout:curveSegment xsi:type="LineSegment">
                  <foo:start/>
                  <layout:start layout:x="0" layout:y="0"/>
                  <layout:end layout:x="1" layout:y="1"/>
                </layout:curveSegment>"#,
            expected: &["10102"],
        },
        Row {
            name: "a real Layout `start` satisfies the rule",
            segments: r#"                <layout:curveSegment xsi:type="LineSegment">
                  <layout:start layout:x="0" layout:y="0"/>
                  <layout:end layout:x="1" layout:y="1"/>
                </layout:curveSegment>"#,
            expected: &[],
        },
        Row {
            name: "a repeated real Layout `end` is still reported",
            segments: r#"                <layout:curveSegment xsi:type="LineSegment">
                  <layout:start layout:x="0" layout:y="0"/>
                  <layout:end layout:x="1" layout:y="1"/>
                  <layout:end layout:x="2" layout:y="2"/>
                </layout:curveSegment>"#,
            expected: &["layout-21503"],
        },
    ];

    for row in rows {
        let rules = rules_of_segments(row.segments);
        assert_eq!(
            rules, row.expected,
            "{}: the segment is reported for these rules",
            row.name
        );
    }
}

/// A `CubicBezier`'s points are reported by the rule of the class that owns them, and a
/// missing point by the rule of the shape.
///
/// `start` and `end` are a `LineSegment`'s points, so a duplicated one on a `CubicBezier`
/// is `layout-21503` (`layout-21503-fail-01-05`/`-01-06`), while a duplicated base point
/// is `layout-21603`. A point that is *missing*, on the other hand, is reported under the
/// shape's own rule: a `CubicBezier` without a `start` is `layout-21603`
/// (`layout-21603-fail-01-02`/`-01-03`), not `layout-21503`.
#[test]
fn a_cubic_bezier_point_is_reported_by_the_rule_that_owns_it() {
    struct Row {
        name: &'static str,
        segments: &'static str,
        expected: &'static [&'static str],
    }

    let rows = [
        Row {
            name: "a duplicated `start` on a CubicBezier",
            segments: r#"                <layout:curveSegment xsi:type="CubicBezier">
                  <layout:start layout:x="0" layout:y="0"/>
                  <layout:start layout:x="0" layout:y="0"/>
                  <layout:basePoint1 layout:x="1" layout:y="1"/>
                  <layout:basePoint2 layout:x="2" layout:y="2"/>
                  <layout:end layout:x="3" layout:y="3"/>
                </layout:curveSegment>"#,
            expected: &["layout-21503"],
        },
        Row {
            name: "a duplicated `end` on a CubicBezier",
            segments: r#"                <layout:curveSegment xsi:type="CubicBezier">
                  <layout:start layout:x="0" layout:y="0"/>
                  <layout:basePoint1 layout:x="1" layout:y="1"/>
                  <layout:basePoint2 layout:x="2" layout:y="2"/>
                  <layout:end layout:x="3" layout:y="3"/>
                  <layout:end layout:x="3" layout:y="3"/>
                </layout:curveSegment>"#,
            expected: &["layout-21503"],
        },
        Row {
            name: "a duplicated `basePoint1` on a CubicBezier",
            segments: r#"                <layout:curveSegment xsi:type="CubicBezier">
                  <layout:start layout:x="0" layout:y="0"/>
                  <layout:basePoint1 layout:x="1" layout:y="1"/>
                  <layout:basePoint1 layout:x="1" layout:y="1"/>
                  <layout:basePoint2 layout:x="2" layout:y="2"/>
                  <layout:end layout:x="3" layout:y="3"/>
                </layout:curveSegment>"#,
            expected: &["layout-21603"],
        },
        Row {
            name: "a missing `start` on a CubicBezier",
            segments: r#"                <layout:curveSegment xsi:type="CubicBezier">
                  <layout:basePoint1 layout:x="1" layout:y="1"/>
                  <layout:basePoint2 layout:x="2" layout:y="2"/>
                  <layout:end layout:x="3" layout:y="3"/>
                </layout:curveSegment>"#,
            expected: &["layout-21603"],
        },
        Row {
            name: "a missing `end` on a CubicBezier",
            segments: r#"                <layout:curveSegment xsi:type="CubicBezier">
                  <layout:start layout:x="0" layout:y="0"/>
                  <layout:basePoint1 layout:x="1" layout:y="1"/>
                  <layout:basePoint2 layout:x="2" layout:y="2"/>
                </layout:curveSegment>"#,
            expected: &["layout-21603"],
        },
    ];

    for row in rows {
        let rules = rules_of_segments(row.segments);
        assert_eq!(
            rules, row.expected,
            "{}: the segment is reported for these rules",
            row.name
        );
    }
}

/// A segment whose `xsi:type` is missing or names no shape gets no `layout-21503` /
/// `layout-21603` report at all.
///
/// Without a shape the check cannot tell whether a `basePoint` is a required point of a
/// `CubicBezier` or a stray element of a `LineSegment`, so it stays silent and the
/// discriminator is the only curve-segment fault reported (`layout-10401` for a missing
/// `xsi:type`, `layout-10402` for an invalid one) - the `10102-fail-02-*` documents, whose
/// segments carry all four points under an `xsi:type` of `"3"`.
#[test]
fn a_segment_without_a_shape_gets_no_point_report() {
    for (discriminator, expected) in [
        ("", "layout-10401"),
        (r#" xsi:type="3""#, "layout-10402"),
        (r#" xsi:type="Line""#, "layout-10402"),
    ] {
        let segments = format!(
            r#"                <layout:curveSegment{discriminator}>
                  <layout:start layout:x="0" layout:y="0"/>
                  <layout:basePoint1 layout:x="1" layout:y="1"/>
                  <layout:basePoint2 layout:x="2" layout:y="2"/>
                  <layout:end layout:x="3" layout:y="3"/>
                </layout:curveSegment>"#
        );
        let rules = rules_of_segments(&segments);
        assert!(
            rules.contains(&expected.to_string()),
            "the discriminator is reported as {expected} for `{discriminator}`: {rules:?}"
        );
        assert!(
            !rules.contains(&"layout-21503".to_string())
                && !rules.contains(&"layout-21603".to_string()),
            "no point report without a shape for `{discriminator}`: {rules:?}"
        );
    }
}
