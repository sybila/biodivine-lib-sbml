//! The document pass of the Layout package: the two rules that need the whole document or the
//! whole model, which no check of one element can answer.
//!
//! Both rules are stated over more than one element, so they live here rather than in the typed
//! walk: the identifier union ([`layout-10301`]) is a statement about every identifier of the
//! model, and the root declaration ([`layout-20101`]) is about the `<sbml>` root, which the walk
//! over the package's own elements does not stand on.
//!
//! Called once per document from [`crate::validation::validate_package_rules`], next to the other
//! packages' document passes.

use crate::cancellation::CancellationCheck;
use crate::constants::namespaces::NS_LAYOUT;
use crate::constants::package_identity::package_attribute;
use crate::validation::{identifier_union_conflicts, IdentifierUnion};
use crate::xml::XmlElement;
use crate::{SbmlIssue, SbmlResult};

/// ### Rule layout-10301
/// "(Extends validation rule \#10301 in the SBML Level 3 Version 1 Core specification.) Within a
/// `Model` the values of the attributes `id` and `layout:id` on every instance of the following
/// classes of objects must be unique across the set of all `id` and `layout:id` attribute values of
/// all such objects in a model: the `Model` itself, plus all contained `FunctionDefinition`,
/// `Compartment`, `Species`, `Reaction`, `SpeciesReference`, `ModifierSpeciesReference`, `Event`,
/// and `Parameter` objects, plus the `BoundingBox`, `CompartmentGlyph`, `GeneralGlyph`,
/// `GraphicalObject`, `LayoutClass`, `SpeciesGlyph`, `SpeciesReferenceGlyph`, `ReactionGlyph`,
/// `ReferenceGlyph`, and `TextGlyph` objects defined by the Layout package."
/// (`apdx-validation.tex` of the package's specification, rule `layout-10301`.)
///
/// The first half of that union is the core rule's, and the core walk reports it (`10301`, on the
/// nine classes the Level 3 Version 1 rule names — the class list is a property of the document's
/// version, which is why the shared walk resolves it the same way the core walk does). This pass
/// is the second half: it collects the `layout:id` of the ten classes the rule names, reports the
/// package's rule on the later element of every colliding pair in which at least one side is a
/// Layout object, and reports nothing for a collision of two core identifiers, which the core walk
/// already owns. Neither rule can fire on the other's identifiers: the core walk's class lists name
/// core classes only, and this pass reads no `id` a Layout object carries outside `layout:id`.
///
/// The point class is not in the union: the rule names the ten classes above and not the points
/// (`start`, `end`, the two base points, `position`), which carry an optional `layout:id`
/// (`layout-21203`) but are not among them, so a point whose `layout:id` collides is not reported
/// here.
const LAYOUT_10301: &str = "layout-10301";

/// The data of [`validate_layout`]: the ten classes the rule names, in the namespace the package
/// resolves through [`NS_LAYOUT`].
const LAYOUT_IDENTIFIERS: IdentifierUnion = IdentifierUnion {
    prefix: NS_LAYOUT.0,
    classes: &[
        "boundingBox",
        "compartmentGlyph",
        "generalGlyph",
        "graphicalObject",
        "layout",
        "speciesGlyph",
        "speciesReferenceGlyph",
        "reactionGlyph",
        "referenceGlyph",
        "textGlyph",
    ],
    package: "Layout",
};

/// ### Rule layout-20101
/// "In all SBML documents using the Layout package, the `SBML` object must include a value for the
/// attribute `layout:required` attribute." (`apdx-validation.tex`, rule `layout-20101`.)
///
/// The check cannot live in the walk over Layout elements, because the element it is about is the
/// core `<sbml>` root, and it reads the attribute in the namespace the *document* binds, so a
/// document that spells the package with a prefix of its own is checked just the same. The two
/// rules about the value of the attribute (`layout-20102`, `layout-20103`) are rows of the
/// value-rule table; this one is about the attribute being there at all, which a row cannot answer.
///
/// The gate is the declaration of a published namespace of the package, the same one the package's
/// document pass opens with ([`crate::validation::declares_package_namespace`]): a document that
/// declares no version of the package has no content this crate reads as the package's, and a
/// document that declares one and omits the attribute is exactly the case the rule exists for.
const LAYOUT_20101: &str = "layout-20101";

/// Report every rule of the Layout package that needs the whole document or the whole model.
pub(crate) fn validate_layout(
    root: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    // The walk finds the collisions; this module reports them, because the rule id - and the
    // severity the crate's rule table attaches to it - are the package's to register, next to the
    // rule text above.
    for conflict in identifier_union_conflicts(root, &LAYOUT_IDENTIFIERS, check)? {
        issues.push(SbmlIssue::new(
            LAYOUT_10301,
            &conflict.element,
            conflict.message,
        ));
    }
    report_package_declaration(root, issues);
    Ok(())
}

/// Report the missing `layout:required` on the root (rule [`LAYOUT_20101`]).
fn report_package_declaration(root: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if !crate::validation::declares_package_namespace(root, NS_LAYOUT.0)
        || package_attribute(root, NS_LAYOUT.0, "required").is_some()
    {
        return;
    }
    issues.push(SbmlIssue::new(
        LAYOUT_20101,
        root,
        "The document uses the Layout package but the <sbml> object has no value for the \
         attribute 'layout:required'. (Rule layout-20101.)",
    ));
}
