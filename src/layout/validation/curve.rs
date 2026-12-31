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

/// How many Layout points named `name` `xml_element` carries.
fn layout_point_count(xml_element: &XmlElement, name: &str) -> usize {
    xml_element
        .child_elements()
        .into_iter()
        .filter(|child| is_layout_point(child, name))
        .count()
}

/// Report every point of `points` that `xml_element` does not carry, under `rule`.
///
/// A missing point is a finding of the rule of the shape the segment is: `layout-21503`
/// for a `LineSegment` and `layout-21603` for a `CubicBezier`, whose four points its own
/// rule names. The message and the element the report lands on are the ones the check
/// used for both variants before the ownership of the points was split.
fn report_missing_points(
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    points: &[&'static str],
    rule: &'static str,
) {
    let element = xml_element.tag_name();
    for name in points {
        if layout_point_count(xml_element, name) == 0 {
            let message = format!("Missing required child <{name}> of the element <{element}>.");
            issues.push(SbmlIssue::new(rule, xml_element, message));
        }
    }
}

/// Report every point of `points` that `xml_element` carries more than once, under `rule`.
///
/// A repeated point is a finding of the rule of the class that owns the point, not of
/// the shape the segment is: `start` and `end` are a `LineSegment`'s points, so a
/// duplicated one on a `CubicBezier` is `layout-21503`, and only the base points are a
/// `CubicBezier`'s own, repeated under `layout-21603`.
fn report_repeated_points(
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    points: &[&'static str],
    rule: &'static str,
) {
    let element = xml_element.tag_name();
    for name in points {
        if layout_point_count(xml_element, name) > 1 {
            let message =
                format!("Multiple instances of child <{name}> found in element <{element}>.");
            issues.push(SbmlIssue::new(rule, xml_element, message));
        }
    }
}

/// Report every Layout-namespace child whose name is not in `permitted`, under `rule`.
///
/// A child in another namespace (the `notes` and `annotation` subobjects of `SBase`) is not a
/// Layout element and is not a finding here: the core half of the content sentence is reported
/// by [`check_curve_segment_variant_rules`], and a foreign element is its own namespace's
/// business.
fn report_unpermitted_layout_children(
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    permitted: &[&'static str],
    rule: &'static str,
) {
    let element = xml_element.tag_name();
    for child in xml_element.child_elements() {
        let name = child.tag_name();
        if is_package_element(&child, NS_LAYOUT.0) && !permitted.contains(&name.as_str()) {
            let message = format!(
                "Unknown child <{name}> of the element <{element}>: no other element from the \
                 Layout namespace is permitted here."
            );
            issues.push(SbmlIssue::new(rule, &child, message));
        }
    }
}

/// ### Rules layout-21503 and layout-21603
/// The `Point` children of a curve segment, by the shape its `xsi:type` names.
///
/// The two rules divide the points two ways, and the division is not the same for a
/// point that is missing and a point that is repeated:
///
/// * **Missing** follows the shape: `layout-21503` ("A LineSegment must specify the two
///   Point elements `start` and `end`") for a `LineSegment`, and `layout-21603` ("A
///   CubicBezier must specify the four Point elements `start`, `basePoint1`, `basePoint2`
///   and `end`") for a `CubicBezier`, whose rule names all four.
/// * **Repeated** follows the class that owns the point: `start` and `end` are a
///   `LineSegment`'s points, so a duplicated one is `layout-21503` on a `CubicBezier`
///   too (`layout-21503-fail-01-05`/`-01-06`), and only a duplicated base point is
///   `layout-21603`.
///
/// A stray Layout child is reported under the rule of the shape it breaks:
/// `layout-21503` for a `LineSegment`, which permits no other Layout element - so a
/// `basePoint` on a line segment is a stray under `layout-21503` - and `layout-21603`
/// for a `CubicBezier`.
///
/// A segment whose discriminator is missing or names no shape gets no report from this
/// check: `layout-10401`/`layout-10402` already report the discriminator, and without a
/// shape the check cannot tell whether a `basePoint` is a required point of a `CubicBezier`
/// or a stray element of a `LineSegment`. The check stays silent, as
/// [`check_curve_segment_variant_rules`] does for the same reason.
pub(crate) fn check_curve_segment_children(xml_element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let Some(xsi_type) = read_xsi_type(xml_element) else {
        return;
    };
    match xsi_type {
        XsiType::LineSegment => {
            report_missing_points(xml_element, issues, &["start", "end"], "layout-21503");
            report_repeated_points(xml_element, issues, &["start", "end"], "layout-21503");
            report_unpermitted_layout_children(
                xml_element,
                issues,
                &["start", "end"],
                "layout-21503",
            );
        }
        XsiType::CubicBezier => {
            report_missing_points(
                xml_element,
                issues,
                &["start", "basePoint1", "basePoint2", "end"],
                "layout-21603",
            );
            report_repeated_points(xml_element, issues, &["start", "end"], "layout-21503");
            report_repeated_points(
                xml_element,
                issues,
                &["basePoint1", "basePoint2"],
                "layout-21603",
            );
            report_unpermitted_layout_children(
                xml_element,
                issues,
                &["start", "basePoint1", "basePoint2", "end"],
                "layout-21603",
            );
        }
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
        // through `check_curve_segment_children`), so the walk only descends into the ones it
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
