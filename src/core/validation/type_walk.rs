//! The one reporting walk of the type check.
//!
//! The type check is table-driven - [`type_check_problems`]
//! decides from the element alone - so the walk that runs it over a document does not need a
//! per-class validator: it needs the shape of the tree the walk visits, which is the
//! (element -> child slots) table below, derived from the element classes the object model knows.
//!
//! The rules the walk follows, in the words the object model states them:
//!
//!  * an element is visited only when an element class of this crate recognizes it - the identity
//!    is the wrapper type's `matches_element` (namespace family, element names, `xsi:type`), the
//!    same question the object model asks everywhere;
//!  * a visit reports the element with `type_check_problems` and then descends into the child
//!    slots of the element's view, in the order the table states them;
//!  * a *single* child slot is the first child element with the child's qualified name - the
//!    resolution [`find_sbml_child`] performs, the very resolution the
//!    typed accessor performs;
//!  * a *list* slot is a list container element: the container is reported like any other element
//!    and its items are the child elements the container's allowed-children table permits and the
//!    item class recognizes - an element the container does not permit, or one of another class, is
//!    not an item of the list;
//!  * the views that are not a plain report-and-descend - the FBC views of `<species>` and
//!    `<reaction>`, the glyph variants of `<layout:graphicalObject>`, the two curve-segment
//!    variants, the FBC association operators and the multi-package species features - carry their
//!    dispatch here, once each, because the dispatch is a fact about the element and its document,
//!    not about a class.
//!
//! The child-slot tables are written by hand, so a test of the object model
//! (`the_type_check_walk_visits_every_object_below_a_visited_parent`) holds them to it: below an
//! element the walk reports, every object a wrapper type recognizes and every list container is
//! reported too, except the classes and containers that test lists with the pass that checks them.
//!
//! The walk is cancellable exactly where the typed walk it replaces was: every object accounts for
//! itself with one [`CancellationCheck::tick`] before its checks, the list containers tick for
//! themselves, and a dispatch hands the tick to the view it dispatches to (or to its own fallback,
//! for the two dispatchers that did not tick before either).

use crate::cancellation::CancellationCheck;
use crate::constants::deltas;
use crate::constants::namespaces::{
    uses_modelled_package_version, Namespace, NS_FBC, NS_GROUPS, NS_LAYOUT, NS_MULTI, NS_QUAL,
    NS_SBML_CORE,
};
use crate::constants::version::document_level_version_or_base;
use crate::constraint::{
    And, Association, FluxObjective, GeneProduct, GeneProductRef, Objective, Or,
};
use crate::core::validation::type_check::type_check_problems;
use crate::core::{
    AbstractRule, Compartment, Constraint, Event, EventAssignment, FunctionDefinition,
    InitialAssignment, LocalParameter, ModifierSpeciesReference, Parameter, Reaction, Species,
    SpeciesReference, Unit, UnitDefinition,
};
use crate::groups::{Group, Member};
use crate::layout::validation::curve::check_curve_segment_children;
use crate::layout::{
    CompartmentGlyph, GeneralGlyph, GraphicalObject, Layout, LineSegment, ReactionGlyph,
    ReferenceGlyph, SpeciesGlyph, SpeciesReferenceGlyph, TextGlyph, XsiType,
};
use crate::multi::{
    AbstractSpeciesFeature, CompartmentReference, InSpeciesTypeBond, IntraSpeciesReaction,
    OutwardBindingSite, PossibleSpeciesFeatureValue, SpeciesFeature, SpeciesFeatureType,
    SpeciesFeatureValue, SpeciesType, SpeciesTypeComponentIndex, SpeciesTypeComponentMapInProduct,
    SpeciesTypeInstance, SubListOfSpeciesFeatures,
};
use crate::qual::{
    AbstractTerm, DefaultTerm, FunctionTerm, QualInput, QualOutput, QualitativeSpecies, Transition,
};
use crate::xml::{find_sbml_child, SbmlObject, SbmlProperty, XmlElement, XmlProperty};
use crate::Sbml;
use crate::{SbmlIssue, SbmlResult};

/// One node of the walk: what to do with one element, and which children to descend into.
///
/// A variant is one behaviour of the old per-class `type_check` methods, named after the class or
/// the fact that discriminates the element. [`View::Leaf`] is the behaviour every class with no
/// children of its own shares: one tick, one report of the element, no descent.
#[derive(Copy, Clone, Eq, PartialEq)]
pub(crate) enum View {
    /// The element is reported and nothing below it is walked.
    Leaf,
    Model,
    Compartment,
    Species,
    Event,
    Reaction,
    KineticLaw,
    SpeciesReference,
    UnitDefinition,
    Group,
    Objective,
    Layout,
    BoundingBox,
    Curve,
    Transition,
    SpeciesType,
    SpeciesFeatureType,
    SpeciesFeature,
    SubListOfSpeciesFeatures,
    FbcReaction,
    GeneProductAssociation,
    And,
    Or,
    LineSegment,
    CubicBezier,
    GraphicalObject,
    Association,
    AbstractTerm,
    AbstractSpeciesFeature,
    CompartmentGlyph,
    SpeciesGlyph,
    ReactionGlyph,
    SpeciesReferenceGlyph,
    GeneralGlyph,
    ReferenceGlyph,
    TextGlyph,
}

/// One item of a list slot: the view its items walk with, and the identity that makes a child
/// element one of them.
#[derive(Copy, Clone)]
struct Item {
    view: View,
    matches: fn(&XmlElement) -> bool,
}

impl Item {
    const fn new(view: View, matches: fn(&XmlElement) -> bool) -> Self {
        Self { view, matches }
    }
}

/// One child of an element the walk descends into.
enum ChildSlot {
    /// A single child element: the first child with the qualified name, walked with `view`.
    Single {
        name: &'static str,
        ns: Namespace,
        view: View,
    },
    /// A list container: the container element itself, reported like any element, with every item
    /// of the list walked with the item's view.
    List {
        name: &'static str,
        ns: Namespace,
        item: Item,
    },
}

const fn single(name: &'static str, ns: Namespace, view: View) -> ChildSlot {
    ChildSlot::Single { name, ns, view }
}

const fn list(
    name: &'static str,
    ns: Namespace,
    view: View,
    matches: fn(&XmlElement) -> bool,
) -> ChildSlot {
    ChildSlot::List {
        name,
        ns,
        item: Item::new(view, matches),
    }
}

/// The child slots of the `<model>` element, in the order the model's own walk read them.
const MODEL_CHILDREN: &[ChildSlot] = &[
    list(
        "listOfFunctionDefinitions",
        NS_SBML_CORE,
        View::Leaf,
        <FunctionDefinition as SbmlObject>::matches_element,
    ),
    list(
        "listOfUnitDefinitions",
        NS_SBML_CORE,
        View::UnitDefinition,
        <UnitDefinition as SbmlObject>::matches_element,
    ),
    list(
        "listOfCompartments",
        NS_SBML_CORE,
        View::Compartment,
        <Compartment as SbmlObject>::matches_element,
    ),
    list(
        "listOfSpecies",
        NS_SBML_CORE,
        View::Species,
        <Species as SbmlObject>::matches_element,
    ),
    list(
        "listOfParameters",
        NS_SBML_CORE,
        View::Leaf,
        <Parameter as SbmlObject>::matches_element,
    ),
    list(
        "listOfInitialAssignments",
        NS_SBML_CORE,
        View::Leaf,
        <InitialAssignment as SbmlObject>::matches_element,
    ),
    list(
        "listOfRules",
        NS_SBML_CORE,
        View::Leaf,
        <AbstractRule as SbmlObject>::matches_element,
    ),
    list(
        "listOfConstraints",
        NS_SBML_CORE,
        View::Leaf,
        <Constraint as SbmlObject>::matches_element,
    ),
    list(
        "listOfReactions",
        NS_SBML_CORE,
        View::Reaction,
        <Reaction as SbmlObject>::matches_element,
    ),
    list(
        "listOfEvents",
        NS_SBML_CORE,
        View::Event,
        <Event as SbmlObject>::matches_element,
    ),
    list(
        "listOfObjectives",
        NS_FBC,
        View::Objective,
        <Objective as SbmlObject>::matches_element,
    ),
    list(
        "listOfGeneProducts",
        NS_FBC,
        View::Leaf,
        <GeneProduct as SbmlObject>::matches_element,
    ),
    list(
        "listOfTransitions",
        NS_QUAL,
        View::Transition,
        <Transition as SbmlObject>::matches_element,
    ),
    list(
        "listOfQualitativeSpecies",
        NS_QUAL,
        View::Leaf,
        <QualitativeSpecies as SbmlObject>::matches_element,
    ),
    list(
        "listOfLayouts",
        NS_LAYOUT,
        View::Layout,
        <Layout as SbmlObject>::matches_element,
    ),
    list(
        "listOfGroups",
        NS_GROUPS,
        View::Group,
        <Group as SbmlObject>::matches_element,
    ),
    list(
        "listOfSpeciesTypes",
        NS_MULTI,
        View::SpeciesType,
        <SpeciesType as SbmlObject>::matches_element,
    ),
];

/// The multi-package reaction the model's walk casts the items of `listOfReactions` to after the
/// seventeen lists: an `intraSpeciesReaction` is a reaction of the model in every respect but its
/// element name, and the typed list of reactions does not hand it out.
const MODEL_INTRA_REACTIONS: &str = "listOfReactions";

const REACTION_CHILDREN: &[ChildSlot] = &[
    list(
        "listOfReactants",
        NS_SBML_CORE,
        View::SpeciesReference,
        <SpeciesReference as SbmlObject>::matches_element,
    ),
    list(
        "listOfProducts",
        NS_SBML_CORE,
        View::SpeciesReference,
        <SpeciesReference as SbmlObject>::matches_element,
    ),
    list(
        "listOfModifiers",
        NS_SBML_CORE,
        View::Leaf,
        <ModifierSpeciesReference as SbmlObject>::matches_element,
    ),
    single("kineticLaw", NS_SBML_CORE, View::KineticLaw),
];

const SPECIES_CHILDREN: &[ChildSlot] = &[
    list(
        "listOfOutwardBindingSites",
        NS_MULTI,
        View::Leaf,
        <OutwardBindingSite as SbmlObject>::matches_element,
    ),
    list(
        "listOfSpeciesFeatures",
        NS_MULTI,
        View::AbstractSpeciesFeature,
        <AbstractSpeciesFeature as SbmlObject>::matches_element,
    ),
];

const EVENT_CHILDREN: &[ChildSlot] = &[
    single("trigger", NS_SBML_CORE, View::Leaf),
    single("priority", NS_SBML_CORE, View::Leaf),
    single("delay", NS_SBML_CORE, View::Leaf),
    list(
        "listOfEventAssignments",
        NS_SBML_CORE,
        View::Leaf,
        <EventAssignment as SbmlObject>::matches_element,
    ),
];

const KINETIC_LAW_CHILDREN: &[ChildSlot] = &[list(
    "listOfLocalParameters",
    NS_SBML_CORE,
    View::Leaf,
    <LocalParameter as SbmlObject>::matches_element,
)];

const SPECIES_REFERENCE_CHILDREN: &[ChildSlot] = &[list(
    "listOfSpeciesTypeComponentMapsInProduct",
    NS_MULTI,
    View::Leaf,
    <SpeciesTypeComponentMapInProduct as SbmlObject>::matches_element,
)];

const UNIT_DEFINITION_CHILDREN: &[ChildSlot] = &[list(
    "listOfUnits",
    NS_SBML_CORE,
    View::Leaf,
    <Unit as SbmlObject>::matches_element,
)];

const COMPARTMENT_CHILDREN: &[ChildSlot] = &[list(
    "listOfCompartmentReferences",
    NS_MULTI,
    View::Leaf,
    <CompartmentReference as SbmlObject>::matches_element,
)];

const GROUP_CHILDREN: &[ChildSlot] = &[list(
    "listOfMembers",
    NS_GROUPS,
    View::Leaf,
    <Member as SbmlObject>::matches_element,
)];

const OBJECTIVE_CHILDREN: &[ChildSlot] = &[list(
    "listOfFluxObjectives",
    NS_FBC,
    View::Leaf,
    <FluxObjective as SbmlObject>::matches_element,
)];

const LAYOUT_CHILDREN: &[ChildSlot] = &[
    single("dimensions", NS_LAYOUT, View::Leaf),
    list(
        "listOfCompartmentGlyphs",
        NS_LAYOUT,
        View::CompartmentGlyph,
        <CompartmentGlyph as SbmlObject>::matches_element,
    ),
    list(
        "listOfAdditionalGraphicalObjects",
        NS_LAYOUT,
        View::GraphicalObject,
        <GraphicalObject as SbmlObject>::matches_element,
    ),
    list(
        "listOfSpeciesGlyphs",
        NS_LAYOUT,
        View::SpeciesGlyph,
        <SpeciesGlyph as SbmlObject>::matches_element,
    ),
    list(
        "listOfReactionGlyphs",
        NS_LAYOUT,
        View::ReactionGlyph,
        <ReactionGlyph as SbmlObject>::matches_element,
    ),
    list(
        "listOfTextGlyphs",
        NS_LAYOUT,
        View::TextGlyph,
        <TextGlyph as SbmlObject>::matches_element,
    ),
];

const BOUNDING_BOX_CHILDREN: &[ChildSlot] = &[
    single("position", NS_LAYOUT, View::Leaf),
    single("dimensions", NS_LAYOUT, View::Leaf),
];

const CURVE_CHILDREN: &[ChildSlot] = &[list(
    "listOfCurveSegments",
    NS_LAYOUT,
    View::LineSegment,
    <LineSegment as SbmlObject>::matches_element,
)];

const GLYPH_CHILDREN: &[ChildSlot] = &[single("boundingBox", NS_LAYOUT, View::BoundingBox)];

const GLYPH_WITH_CURVE_CHILDREN: &[ChildSlot] = &[
    single("boundingBox", NS_LAYOUT, View::BoundingBox),
    single("curve", NS_LAYOUT, View::Curve),
];

const REACTION_GLYPH_CHILDREN: &[ChildSlot] = &[
    single("boundingBox", NS_LAYOUT, View::BoundingBox),
    single("curve", NS_LAYOUT, View::Curve),
    list(
        "listOfSpeciesReferenceGlyphs",
        NS_LAYOUT,
        View::SpeciesReferenceGlyph,
        <SpeciesReferenceGlyph as SbmlObject>::matches_element,
    ),
];

const GENERAL_GLYPH_CHILDREN: &[ChildSlot] = &[
    single("boundingBox", NS_LAYOUT, View::BoundingBox),
    single("curve", NS_LAYOUT, View::Curve),
    list(
        "listOfSubGlyphs",
        NS_LAYOUT,
        View::GraphicalObject,
        <GraphicalObject as SbmlObject>::matches_element,
    ),
    list(
        "listOfReferenceGlyphs",
        NS_LAYOUT,
        View::ReferenceGlyph,
        <ReferenceGlyph as SbmlObject>::matches_element,
    ),
];

const TRANSITION_CHILDREN: &[ChildSlot] = &[
    list(
        "listOfFunctionTerms",
        NS_QUAL,
        View::AbstractTerm,
        <AbstractTerm as SbmlObject>::matches_element,
    ),
    list(
        "listOfInputs",
        NS_QUAL,
        View::Leaf,
        <QualInput as SbmlObject>::matches_element,
    ),
    list(
        "listOfOutputs",
        NS_QUAL,
        View::Leaf,
        <QualOutput as SbmlObject>::matches_element,
    ),
];

const SPECIES_TYPE_CHILDREN: &[ChildSlot] = &[
    list(
        "listOfSpeciesFeatureTypes",
        NS_MULTI,
        View::SpeciesFeatureType,
        <SpeciesFeatureType as SbmlObject>::matches_element,
    ),
    list(
        "listOfSpeciesTypeInstances",
        NS_MULTI,
        View::Leaf,
        <SpeciesTypeInstance as SbmlObject>::matches_element,
    ),
    list(
        "listOfSpeciesTypeComponentIndexes",
        NS_MULTI,
        View::Leaf,
        <SpeciesTypeComponentIndex as SbmlObject>::matches_element,
    ),
    list(
        "listOfInSpeciesTypeBonds",
        NS_MULTI,
        View::Leaf,
        <InSpeciesTypeBond as SbmlObject>::matches_element,
    ),
];

const SPECIES_FEATURE_TYPE_CHILDREN: &[ChildSlot] = &[list(
    "listOfPossibleSpeciesFeatureValues",
    NS_MULTI,
    View::Leaf,
    <PossibleSpeciesFeatureValue as SbmlObject>::matches_element,
)];

const SPECIES_FEATURE_CHILDREN: &[ChildSlot] = &[list(
    "listOfSpeciesFeatureValues",
    NS_MULTI,
    View::Leaf,
    <SpeciesFeatureValue as SbmlObject>::matches_element,
)];

/// Type-check a model of a document and everything the object model knows below it.
///
/// This is the entry of the reporting walk: [`Sbml::type_check`] runs the root's own checks and
/// hands the `<model>` element here, and then every `<comp:modelDefinition>`, which is a model too.
/// See the module documentation for what the walk visits and in what order.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
/// current thread has fired.
pub(crate) fn type_check_walk(
    model: &XmlElement,
    root: &Sbml,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    walk(View::Model, model, root, issues, check)
}

/// Report one element of the walk: every visit of the walk goes through here.
fn report(element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    #[cfg(test)]
    VISITED.with(|visited| {
        if let Some(visited) = visited.borrow_mut().as_mut() {
            visited.push(element.clone());
        }
    });
    issues.extend(type_check_problems(element));
}

#[cfg(test)]
thread_local! {
    /// The elements the walk reported, in order, while [`visited_elements`] records them (and
    /// `None` otherwise, so the other tests of the crate record nothing).
    static VISITED: std::cell::RefCell<Option<Vec<XmlElement>>> =
        const { std::cell::RefCell::new(None) };
}

/// Run the walk over the model of `document` and return the elements it reported, in order.
#[cfg(test)]
pub(crate) fn visited_elements(document: &Sbml) -> Vec<XmlElement> {
    use crate::xml::{OptionalXmlChild, XmlWrapper};
    VISITED.with(|visited| *visited.borrow_mut() = Some(Vec::new()));
    if let Some(model) = document.model().get() {
        let mut check = CancellationCheck::new();
        let _ = type_check_walk(model.xml_element(), document, &mut Vec::new(), &mut check);
    }
    VISITED
        .with(|visited| visited.borrow_mut().take())
        .unwrap_or_default()
}

/// The walk itself: one function, one element, one view.
fn walk(
    view: View,
    element: &XmlElement,
    root: &Sbml,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    match view {
        View::Leaf => {
            check.tick()?;
            report(element, issues);
        }
        View::Model => {
            check.tick()?;
            report(element, issues);
            descend(element, MODEL_CHILDREN, root, issues, check)?;
            // The multi-package reaction the typed list of reactions does not hand out: the
            // container is read once more and every child that *is* an `intraSpeciesReaction`
            // walks here, after the seventeen lists, in the order the model's own walk did it.
            if let Some(reactions) = find_sbml_child(element, MODEL_INTRA_REACTIONS, NS_SBML_CORE) {
                for child in reactions.child_elements() {
                    if IntraSpeciesReaction::matches_element(&child) {
                        walk(View::Leaf, &child, root, issues, check)?;
                    }
                }
            }
        }
        View::Compartment => {
            check.tick()?;
            report(element, issues);
            descend(element, COMPARTMENT_CHILDREN, root, issues, check)?;
        }
        View::Species => {
            check.tick()?;
            // An FBC species is this element seen through a narrower wrapper whose walk reports
            // the element and nothing else, and the cast is the element's own name, so every
            // species of a document that declares the modelled FBC package takes that view.
            if root.declares_modelled_package(NS_FBC) {
                return walk(View::Leaf, element, root, issues, check);
            }
            report(element, issues);
            descend(element, SPECIES_CHILDREN, root, issues, check)?;
        }
        View::Event => {
            check.tick()?;
            report(element, issues);
            descend(element, EVENT_CHILDREN, root, issues, check)?;
        }
        View::Reaction => {
            check.tick()?;
            // An FBC reaction is this element seen through a narrower wrapper; it reports the
            // element itself, after the core children rather than before them, so the two views
            // divide the report between them and neither reports the element twice.
            let fbc_reaction =
                root.declares_package(NS_FBC) && uses_modelled_package_version(element, NS_FBC);
            if !fbc_reaction {
                report(element, issues);
            }
            descend(element, REACTION_CHILDREN, root, issues, check)?;
            if fbc_reaction {
                walk(View::FbcReaction, element, root, issues, check)?;
            }
        }
        View::FbcReaction => {
            check.tick()?;
            report(element, issues);
            if let Some(association) = find_sbml_child(element, "geneProductAssociation", NS_FBC) {
                walk(
                    View::GeneProductAssociation,
                    &association,
                    root,
                    issues,
                    check,
                )?;
            }
        }
        View::KineticLaw => {
            check.tick()?;
            report(element, issues);
            descend(element, KINETIC_LAW_CHILDREN, root, issues, check)?;
        }
        View::SpeciesReference => {
            check.tick()?;
            report(element, issues);
            descend(element, SPECIES_REFERENCE_CHILDREN, root, issues, check)?;
        }
        View::UnitDefinition => {
            check.tick()?;
            report(element, issues);
            descend(element, UNIT_DEFINITION_CHILDREN, root, issues, check)?;
        }
        View::Group => {
            check.tick()?;
            report(element, issues);
            descend(element, GROUP_CHILDREN, root, issues, check)?;
        }
        View::Objective => {
            check.tick()?;
            report(element, issues);
            descend(element, OBJECTIVE_CHILDREN, root, issues, check)?;
        }
        View::Layout => {
            check.tick()?;
            report(element, issues);
            descend(element, LAYOUT_CHILDREN, root, issues, check)?;
        }
        View::BoundingBox => {
            check.tick()?;
            report(element, issues);
            descend(element, BOUNDING_BOX_CHILDREN, root, issues, check)?;
        }
        View::Curve => {
            check.tick()?;
            report(element, issues);
            descend(element, CURVE_CHILDREN, root, issues, check)?;
        }
        View::CompartmentGlyph | View::SpeciesGlyph | View::TextGlyph => {
            check.tick()?;
            report(element, issues);
            descend(element, GLYPH_CHILDREN, root, issues, check)?;
        }
        View::SpeciesReferenceGlyph | View::ReferenceGlyph => {
            check.tick()?;
            report(element, issues);
            descend(element, GLYPH_WITH_CURVE_CHILDREN, root, issues, check)?;
        }
        View::ReactionGlyph => {
            check.tick()?;
            report(element, issues);
            descend(element, REACTION_GLYPH_CHILDREN, root, issues, check)?;
        }
        View::GeneralGlyph => {
            check.tick()?;
            report(element, issues);
            descend(element, GENERAL_GLYPH_CHILDREN, root, issues, check)?;
        }
        View::GraphicalObject => {
            check.tick()?;
            if let Some(bounding_box) = find_sbml_child(element, "boundingBox", NS_LAYOUT) {
                walk(View::BoundingBox, &bounding_box, root, issues, check)?;
            }
            // Every typed variant of this element runs the element check itself, so running it
            // here as well would report the same element twice; the case that has no typed
            // variant is a bare `<layout:graphicalObject>`, whose own rows of the element tables
            // are inert without the call in the fallback. The variant is the element's name: the
            // casts that used to pick it were tag equality against the variant's declared name.
            let tag = element.tag_name();
            if tag == GeneralGlyph::ELEMENT_NAME {
                walk(View::GeneralGlyph, element, root, issues, check)?
            } else if tag == TextGlyph::ELEMENT_NAME {
                walk(View::TextGlyph, element, root, issues, check)?
            } else if tag == CompartmentGlyph::ELEMENT_NAME {
                walk(View::CompartmentGlyph, element, root, issues, check)?
            } else if tag == SpeciesGlyph::ELEMENT_NAME {
                walk(View::SpeciesGlyph, element, root, issues, check)?
            } else if tag == ReactionGlyph::ELEMENT_NAME {
                walk(View::ReactionGlyph, element, root, issues, check)?
            } else if tag == SpeciesReferenceGlyph::ELEMENT_NAME {
                walk(View::SpeciesReferenceGlyph, element, root, issues, check)?
            } else if tag == ReferenceGlyph::ELEMENT_NAME {
                walk(View::ReferenceGlyph, element, root, issues, check)?
            } else {
                report(element, issues);
            }
        }
        View::LineSegment => {
            check.tick()?;
            // The discriminator decides which variant this element is, and the two variants have
            // different requirements, so it is read first. An element whose discriminator is
            // unusable is not checked as either variant: `check_curve_segment_children` stays
            // silent about its children, and `report` below reports the discriminator itself
            // (`layout-10401`/`layout-10402`).
            let property = SbmlProperty::<XsiType>::new(element, "xsi:type", NS_LAYOUT, NS_LAYOUT);
            let xsi_type = XmlProperty::get_checked(&property).ok().flatten();
            if xsi_type == Some(XsiType::CubicBezier) {
                return walk(View::CubicBezier, element, root, issues, check);
            }
            check_curve_segment_children(element, issues);
            report(element, issues);
            if let Some(start) = find_sbml_child(element, "start", NS_LAYOUT) {
                walk(View::Leaf, &start, root, issues, check)?;
            }
            if let Some(end) = find_sbml_child(element, "end", NS_LAYOUT) {
                walk(View::Leaf, &end, root, issues, check)?;
            }
        }
        View::CubicBezier => {
            check.tick()?;
            report(element, issues);
            check_curve_segment_children(element, issues);
            for name in ["basePoint1", "basePoint2", "start", "end"] {
                if let Some(point) = find_sbml_child(element, name, NS_LAYOUT) {
                    walk(View::Leaf, &point, root, issues, check)?;
                }
            }
        }
        View::GeneProductAssociation => {
            check.tick()?;
            // Check the <geneProductAssociation> itself before checking its operand.
            report(element, issues);
            // Rule fbc-20805 states the whole content model as a matter of cardinality ("one and
            // only one of the concrete Association objects"), so the same id answers a document
            // that writes two of them and a document that writes none.
            let present = [
                find_sbml_child(element, "geneProductRef", NS_FBC).is_some(),
                find_sbml_child(element, "and", NS_FBC).is_some(),
                find_sbml_child(element, "or", NS_FBC).is_some(),
            ];
            if present.iter().filter(|it| **it).count() != 1 {
                let message =
                    "A <geneProductAssociation> must have one and only one of a <geneProductRef>, \
                     an <and> or an <or> element."
                        .to_string();
                issues.push(SbmlIssue::new("fbc-20805", element, message));
                return Ok(());
            }
            if let Some(gene_product) = find_sbml_child(element, "geneProductRef", NS_FBC) {
                walk(View::Leaf, &gene_product, root, issues, check)?;
            }
            if let Some(and) = find_sbml_child(element, "and", NS_FBC) {
                walk(View::And, &and, root, issues, check)?;
            }
            if let Some(or) = find_sbml_child(element, "or", NS_FBC) {
                walk(View::Or, &or, root, issues, check)?;
            }
        }
        View::And | View::Or => {
            // The operator is a list of its operands as much as it is an element: the cardinality
            // rule speaks first, and the list's own behaviour (tick, report, items) runs only when
            // the operator has operands to check.
            let rule = if view == View::And {
                "fbc-21003"
            } else {
                "fbc-21103"
            };
            // The operator's operands use its namespace, including when that URL belongs to an
            // FBC version whose typed table is unavailable. Leave notes and annotation out.
            let namespace = element.namespace_url();
            let operands = element.child_elements().into_iter().filter(|operand| {
                operand.namespace_url() == namespace
                    && Association::element_names().contains(&operand.tag_name().as_str())
            });
            if operands.take(2).count() < 2 {
                let tag = element.tag_name();
                let message = format!(
                    "An <{tag}> object must have two or more concrete Association objects."
                );
                issues.push(SbmlIssue::new(rule, element, message));
                return Ok(());
            }
            walk_list(
                element,
                Item::new(
                    View::Association,
                    <Association as SbmlObject>::matches_element,
                ),
                root,
                issues,
                check,
            )?;
        }
        View::Association => {
            check.tick()?;
            // The three operands of an association are mutually exclusive element names, so the
            // casts that used to pick the variant are the name comparison below.
            let tag = element.tag_name();
            if tag == GeneProductRef::ELEMENT_NAME {
                walk(View::Leaf, element, root, issues, check)?
            } else if tag == And::ELEMENT_NAME {
                walk(View::And, element, root, issues, check)?
            } else if tag == Or::ELEMENT_NAME {
                walk(View::Or, element, root, issues, check)?
            }
        }
        View::Transition => {
            check.tick()?;
            report(element, issues);
            descend(element, TRANSITION_CHILDREN, root, issues, check)?;
        }
        View::AbstractTerm => {
            check.tick()?;
            // The abstract term reports nothing of its own: the variant's own check is the
            // element's check, and the two variants - mutually exclusive element names - both
            // walk as leaves.
            let tag = element.tag_name();
            if tag == DefaultTerm::ELEMENT_NAME || tag == FunctionTerm::ELEMENT_NAME {
                walk(View::Leaf, element, root, issues, check)?
            }
        }
        View::AbstractSpeciesFeature => {
            // A container of the package hands out its items as this supertype, so the walk of an
            // item goes through the concrete class it is: the two classes own different children,
            // and only one of the two names is the element's. The dispatcher does not tick before
            // the cast, and neither did the walk it replaces.
            let tag = element.tag_name();
            if tag == SpeciesFeature::ELEMENT_NAME {
                return walk(View::SpeciesFeature, element, root, issues, check);
            }
            if tag == SubListOfSpeciesFeatures::ELEMENT_NAME {
                return walk(View::SubListOfSpeciesFeatures, element, root, issues, check);
            }
            check.tick()?;
            report(element, issues);
        }
        View::SpeciesFeature => {
            check.tick()?;
            report(element, issues);
            descend(element, SPECIES_FEATURE_CHILDREN, root, issues, check)?;
        }
        View::SpeciesType => {
            check.tick()?;
            report(element, issues);
            descend(element, SPECIES_TYPE_CHILDREN, root, issues, check)?;
        }
        View::SpeciesFeatureType => {
            check.tick()?;
            report(element, issues);
            descend(element, SPECIES_FEATURE_TYPE_CHILDREN, root, issues, check)?;
        }
        View::SubListOfSpeciesFeatures => {
            check.tick()?;
            report(element, issues);
            // The package puts no list container here: the group holds its features as the
            // element's own children, and only the features are ones (a nested group is not).
            for child in element.child_elements() {
                if SpeciesFeature::matches_element(&child) {
                    walk(View::SpeciesFeature, &child, root, issues, check)?;
                }
            }
        }
    }
    Ok(())
}

/// Walk the child slots of one element, in the order the table states them.
fn descend(
    element: &XmlElement,
    slots: &'static [ChildSlot],
    root: &Sbml,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    for slot in slots {
        match slot {
            ChildSlot::Single { name, ns, view } => {
                if let Some(child) = find_sbml_child(element, name, *ns) {
                    walk(*view, &child, root, issues, check)?;
                }
            }
            ChildSlot::List { name, ns, item } => {
                if let Some(container) = find_sbml_child(element, name, *ns) {
                    walk_list(&container, *item, root, issues, check)?;
                }
            }
        }
    }
    Ok(())
}

/// The behaviour a list container gets when the walk reaches it: the container is an object of the
/// walk like any other, so it accounts for itself and reports itself, and then every item the
/// container permits is walked with the item's view.
fn walk_list(
    container: &XmlElement,
    item: Item,
    root: &Sbml,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    report(container, issues);
    // Only sanity-check the allowed children. The rest is going to be reported as an error and is
    // probably malformed anyway; a container the element tables do not know is sanity-checked in
    // full, every child and all.
    let allowed = deltas::allowed_children(
        container.tag_name().as_str(),
        document_level_version_or_base(container),
    );
    for child in container.child_elements() {
        if let Some(allowed) = &allowed {
            // This is a linear-time check, which is not great, but the list of allowed children
            // is typically very short anyway.
            if !allowed.contains(&child.tag_name().as_str()) {
                continue;
            }
            // An SBase payload the container permits, or a stray element: it is not an item of
            // this list, so the item's own checks do not describe it (the container reports the
            // element it does not permit, and the payloads are checked by `SBase` itself).
            if !(item.matches)(&child) {
                continue;
            }
        }
        walk(item.view, &child, root, issues, check)?;
    }
    Ok(())
}
