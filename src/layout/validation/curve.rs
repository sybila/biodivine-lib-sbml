use crate::cancellation::CancellationCheck;
use crate::constants::namespaces::{
    is_core_namespace, is_package_namespace_of, NS_LAYOUT, URL_PACKAGE_LAYOUT,
};
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::{validate_list_of_objects, SbmlValidable};
use crate::core::{MetaId, SId};
use crate::layout::curve::CubicBezier;
use crate::layout::curve::XsiType;
use crate::layout::curve::{Curve, LineSegment};
use crate::validation::is_package_element;
use crate::xml::{
    OptionalXmlChild, RequiredXmlChild, RequiredXmlProperty, SbmlProperty, XmlChild, XmlElement,
    XmlProperty, XmlSubtype,
};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for Curve {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        validate_list_of_objects(
            &self.curve_segments().get(),
            issues,
            identifiers,
            meta_ids,
            check,
        )?;
        Ok(())
    }
}

impl SbmlValidable for LineSegment {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;

        // The two wrappers describe the same XML element seen through a narrower one, and each of
        // them validates its own element (its `sBase` part included), so the walk is handed to the
        // variant and the line-segment body below runs only for the element that *is* a line
        // segment. Validating both would run the identifier and metaid rules twice on one element,
        // and the second `metaid` of an element is reported as a duplicate: the corpus document
        // `layout-21602-fail-01-01` carries one `metaid` and reported `10307` for it. The same
        // dispatch is what `GraphicalObject::validate_object` does for the glyph variants.
        if let Some(segment) = CubicBezier::try_cast_from_super(self) {
            return segment.validate(issues, identifiers, meta_ids, check);
        }

        validate_sbase(self, issues, identifiers, meta_ids);

        // The two points are required (rule `layout-21503`), and a segment without one is reported
        // by the element check of this very element, so the walk only descends into the points it
        // has instead of reading a required child that is not there.
        if self.start().get_raw().is_some() {
            self.start()
                .get()
                .validate(issues, identifiers, meta_ids, check)?;
        }
        if self.end().get_raw().is_some() {
            self.end()
                .get()
                .validate(issues, identifiers, meta_ids, check)?;
        }

        if self.xsi_type().get() != XsiType::LineSegment {
            let message = "Attribute [xsi:type] has to be of value LineSegment";
            issues.push(SbmlIssue::new("layout-10402", self, message));
        }
        Ok(())
    }
}

/// The element-local checks of a curve segment, for the type-check pass of the document *and* for
/// the guard of the object walk: they are the same two rules, and the walk reads the very
/// discriminator they describe, so a use of one without the other would be a hole.
pub(crate) fn check_curve_segment_element(xml_element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if xml_element.has_name("curveSegment", URL_PACKAGE_LAYOUT) {
        check_curve_segment_discriminator(xml_element, issues);
    }
}

/// The two rules that describe the `xsi:type` attribute of an abstract curve segment, in one
/// place, because a segment can break at most one of them.
///
/// ### Rule layout-10401
/// The attribute `xsi:type` must be present on all `lineSegment` and `cubicBezier` objects. It is
/// not permitted on any other elements from the SBML Level 3 Layout namespace.
///
/// ### Rule layout-10402
/// The value of the `xsi:type` attribute must be either `LineSegment` or `CubicBezier` appropriate
/// to the object where it is located. No other values are permitted.
///
/// The two halves of `layout-10401` are reported together with `layout-10402` because a caller
/// needs exactly one of three answers: the discriminator, "it is missing" or "its value is not
/// permitted". The "not permitted on any other Layout element" half is decided by the attribute
/// tables of those elements.
pub(crate) fn check_curve_segment_discriminator(
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
) -> Option<XsiType> {
    let property = SbmlProperty::<XsiType>::new(xml_element, "xsi:type", NS_LAYOUT, NS_LAYOUT);
    match XmlProperty::get_checked(&property) {
        Ok(Some(xsi_type)) => Some(xsi_type),
        Ok(None) => {
            let message = "The attribute [xsi:type] must be present on a <curveSegment> object.";
            issues.push(SbmlIssue::new("layout-10401", xml_element, message));
            None
        }
        Err(error) => {
            let message = format!(
                "The value of the [xsi:type] attribute is not permitted on a <curveSegment> \
                 object: {error}"
            );
            issues.push(SbmlIssue::new("layout-10402", xml_element, message));
            None
        }
    }
}

/// One way the children of a curve segment can violate the rule of its variant.
///
/// The analysis is shared by the two variants because their rules say the same two things ("must
/// specify these point elements" and "no other elements from the Layout namespace are permitted"),
/// while the rule id, and therefore the report, belongs to the variant: the caller decides which
/// rule id a problem is reported under.
enum CurveSegmentProblem {
    /// A point the variant requires is absent.
    Missing(&'static str),
    /// A point the variant requires appears more than once.
    Repeated(&'static str),
    /// An element from the Layout namespace that the variant does not permit.
    NotPermitted(XmlElement, String),
}

impl CurveSegmentProblem {
    /// The element the problem is reported on and the message that explains it.
    fn describe<'a>(&'a self, segment: &'a XmlElement) -> (&'a XmlElement, String) {
        let element = segment.tag_name();
        match self {
            CurveSegmentProblem::Missing(name) => (
                segment,
                format!("Missing required child <{name}> of the element <{element}>."),
            ),
            CurveSegmentProblem::Repeated(name) => (
                segment,
                format!("Multiple instances of child <{name}> found in element <{element}>."),
            ),
            CurveSegmentProblem::NotPermitted(child, name) => (
                child,
                format!(
                    "Unknown child <{name}> of the element <{element}>: no other element from the \
                     Layout namespace is permitted here."
                ),
            ),
        }
    }
}

/// The children of a curve segment that violate the rule of a variant with the given points.
///
/// The rule names the points the segment must specify ("must specify the two Point elements
/// `start` and `end`", the four of a cubic bezier respectively) and forbids every other element
/// from the Layout namespace, so a missing point, a repeated point and a foreign Layout element are
/// all findings of the same rule. A child in another namespace (the `notes` and `annotation`
/// subobjects of `SBase`) is not a Layout element and is not a finding.
fn curve_segment_problems(
    xml_element: &XmlElement,
    points: &[&'static str],
) -> Vec<CurveSegmentProblem> {
    let children = xml_element.child_elements();
    let mut problems = Vec::new();
    for name in points {
        let mut matching = children.iter().filter(|child| is_layout_point(child, name));
        if matching.next().is_none() {
            problems.push(CurveSegmentProblem::Missing(name));
        } else if matching.next().is_some() {
            problems.push(CurveSegmentProblem::Repeated(name));
        }
    }

    for child in children {
        let name = child.tag_name();
        if is_package_element(&child, NS_LAYOUT.0) && !points.contains(&name.as_str()) {
            problems.push(CurveSegmentProblem::NotPermitted(
                child,
                name.as_str().to_string(),
            ));
        }
    }
    problems
}

/// Whether `element` is the Layout point named `name`.
///
/// A point is an element of the Layout namespace, so a foreign `<foo:start/>` is not one. Matching
/// by tag name alone let such an element satisfy the requirement: the segment then carried no
/// Layout `start` at all and `layout-21503` was not reported, while the foreign element was
/// reported as an undefined element of its own namespace by the generic child check. The
/// requirement is about the point the package defines, so only the package's own element can
/// satisfy it.
fn is_layout_point(element: &XmlElement, name: &str) -> bool {
    element.tag_name().as_str() == name && is_package_element(element, NS_LAYOUT.0)
}

/// ### Rule layout-21503
/// A `LineSegment` must specify the two `Point` elements `start` and `end`. No other elements from
/// the Layout namespace are permitted on a `LineSegment`.
pub(crate) fn check_line_segment_children(xml_element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    for problem in curve_segment_problems(xml_element, &["start", "end"]) {
        let (target, message) = problem.describe(xml_element);
        issues.push(SbmlIssue::new("layout-21503", target, message));
    }
}

/// ### Rule layout-21603
/// A `CubicBezier` must specify the four `Point` elements `start`, `basePoint1`, `basePoint2` and
/// `end`. No other elements from the Layout namespace are permitted on a `CubicBezier`.
pub(crate) fn check_cubic_bezier_children(xml_element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    for problem in
        curve_segment_problems(xml_element, &["start", "basePoint1", "basePoint2", "end"])
    {
        let (target, message) = problem.describe(xml_element);
        issues.push(SbmlIssue::new("layout-21603", target, message));
    }
}

/// Whether `xml_element` is a `<curveSegment>` of the Layout package.
///
/// The attribute-set and core-content rules of a curve segment depend on its `xsi:type`
/// discriminator, so they are neither rows of the element-keyed tables nor reports of the generic
/// attribute and child checks: [`check_curve_segment_variant_rules`] is their only source, and the
/// generic checks defer to it (the two guards in `crate::core::validation::type_check`).
pub(crate) fn is_curve_segment(xml_element: &XmlElement) -> bool {
    xml_element.has_name("curveSegment", URL_PACKAGE_LAYOUT)
}

/// Whether the `xsi:type` discriminator of a curve segment names one of the two shapes: only then
/// does [`check_curve_segment_variant_rules`] report the segment's attributes, so only then may the
/// generic attribute check defer to it.
pub(crate) fn has_established_shape(xml_element: &XmlElement) -> bool {
    read_xsi_type(xml_element).is_some()
}

/// The `xsi:type` of a curve segment, read without reporting: a segment whose discriminator is
/// missing or unusable is the report of `layout-10401`/`layout-10402` (which
/// [`check_curve_segment_discriminator`] makes), and the variant rules have nothing to say about an
/// element whose shape is not established.
fn read_xsi_type(xml_element: &XmlElement) -> Option<XsiType> {
    let property = SbmlProperty::<XsiType>::new(xml_element, "xsi:type", NS_LAYOUT, NS_LAYOUT);
    XmlProperty::get_checked(&property).ok().flatten()
}

/// ### Rules layout-21501, layout-21502, layout-21504, layout-21601, layout-21602, layout-21604
/// The attribute-set and core-content rules of a curve segment, by the shape its `xsi:type` names:
///
/// * the core half of the attribute sentence - a segment "may have the optional SBML Level 3 Core
///   attributes `metaid` and `sboTerm`. No other attributes from the SBML Level 3 Core namespace
///   are permitted" - `layout-21502` for a `LineSegment` and `layout-21602` for a `CubicBezier`;
/// * the Layout half - "No attributes from the SBML Level 3 Layout namespace are permitted" -
///   `layout-21504` and `layout-21604`;
/// * the core-content half - "may have the optional SBML Level 3 Core subobjects for notes and
///   annotations. No other elements from the SBML Level 3 Core namespace are permitted" -
///   `layout-21501` and `layout-21601`.
///
/// The six are one mechanism because they share the one fact - the shape the discriminator names -
/// and a row of the element-keyed attribute table cannot state them: a `<curveSegment>` is a single
/// element name with two shapes, so a row keyed on the name would report one rule for both. The
/// generic attribute and child checks defer to this check for a curve segment, so each fault is
/// reported once, under the rule of the variant it breaks.
pub(crate) fn check_curve_segment_variant_rules(
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
) {
    if !is_curve_segment(xml_element) {
        return;
    }
    let Some(xsi_type) = read_xsi_type(xml_element) else {
        // 10401/10402 report a missing or unusable discriminator; the variant rules are silent
        // about an element whose shape is not established (brief 3.4).
        return;
    };
    match xsi_type {
        XsiType::LineSegment => report_curve_segment_violations(
            xml_element,
            issues,
            "LineSegment",
            "layout-21502",
            "layout-21504",
            "layout-21501",
        ),
        XsiType::CubicBezier => report_curve_segment_violations(
            xml_element,
            issues,
            "CubicBezier",
            "layout-21602",
            "layout-21604",
            "layout-21601",
        ),
    }
}

/// Report the three halves of the curve-segment rules under the ids the shape names. The ids are
/// parameters so that the literals sit at the call sites, which is where the emitted-id check reads
/// them from.
fn report_curve_segment_violations(
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    shape: &str,
    core_attribute: &'static str,
    layout_attribute: &'static str,
    core_child: &'static str,
) {
    for (name, _value) in xml_element.element().attributes() {
        match name.namespace() {
            // An unprefixed attribute is a Core one: `metaid` and `sboTerm` are the two the
            // sentence permits, and every other is a violation of the core half. The `xsi:type`
            // discriminator carries the XML Schema instance prefix, so it is not unprefixed and is
            // not reached here.
            None => {
                let local = name.local_name_str();
                if local != "metaid" && local != "sboTerm" {
                    let message = format!(
                        "The attribute [{local}] of the element <curveSegment> is not one of the \
                         SBML Level 3 Core attributes 'metaid' and 'sboTerm' that a <curveSegment> of type {shape} \
                         permits."
                    );
                    issues.push(SbmlIssue::new(core_attribute, xml_element, message));
                }
            }
            Some(namespace) => {
                // A Layout attribute: the sentence permits none.
                if is_package_namespace_of(namespace.uri(), NS_LAYOUT.0) {
                    let local = name.local_name_str();
                    let message = format!(
                        "The attribute [{local}] of the element <curveSegment> is not permitted: no \
                         attribute of the Layout namespace is permitted on a <curveSegment> of type {shape}."
                    );
                    issues.push(SbmlIssue::new(layout_attribute, xml_element, message));
                }
            }
        }
    }
    for child in xml_element.child_elements() {
        // The Layout children (the points) are the report of layout-21503/21603, and a child in
        // another namespace is not a Core one; the core half of the content sentence is about the
        // Core namespace only.
        if is_core_namespace(child.namespace_url().as_str()) {
            let name = child.tag_name();
            if name != "notes" && name != "annotation" {
                let message = format!(
                    "The element <{name}> of the element <curveSegment> is not one of the SBML \
                     Level 3 Core subobjects 'notes' and 'annotation' that a <curveSegment> of type \
                     {shape} permits."
                );
                issues.push(SbmlIssue::new(core_child, &child, message));
            }
        }
    }
}

impl SbmlValidable for CubicBezier {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);

        // The points of the segment: a point the document does not have is reported by the
        // element check of the segment (rule `layout-21603`, which the type-check pass runs
        // through `check_cubic_bezier_children`), so the walk only descends into the ones it has
        // instead of reading a required child that is not there.
        if self.start().get_raw().is_some() {
            self.start()
                .get()
                .validate(issues, identifiers, meta_ids, check)?;
        }
        if self.end().get_raw().is_some() {
            self.end()
                .get()
                .validate(issues, identifiers, meta_ids, check)?;
        }
        if self.base_point1().is_set() {
            self.base_point1()
                .get()
                .unwrap()
                .validate(issues, identifiers, meta_ids, check)?;
        }
        if self.base_point2().is_set() {
            self.base_point2()
                .get()
                .unwrap()
                .validate(issues, identifiers, meta_ids, check)?;
        }

        if self.xsi_type().get() != XsiType::CubicBezier {
            let message = "Attribute [xsi:type] has to be of value CubicBezier";
            issues.push(SbmlIssue::new("layout-10402", self, message));
        }
        Ok(())
    }
}
