//! Tests for the declared object identities.
//!
//! Five kinds of check live here, and they are complementary:
//!
//!  * the **108-row identity table** is exercised row by row — every type must accept its own
//!    element name(s) in its own namespace, and must reject a foreign local name and a foreign
//!    namespace, and a namespace that is the same URI under another prefix must still be accepted;
//!  * the **constructor table** constructs every type that has an identity-derived constructor and
//!    checks the result with the same function the negative probes use: the constructor must write
//!    the element the declaration describes, in the declared namespace, and a planted wrong name or
//!    wrong namespace must be rejected. The row arithmetic (constructed + omitted = 108, and the
//!    omitted rows are exactly the declared, derived set) is asserted, so the table cannot cover
//!    fewer types by accident;
//!  * the **special cases** get their own tests: the `xsi:type` discrimination of the curve segment
//!    variants (through the crate's own typed property, not through the identity), the thirteen
//!    types with a `default(document)` constructor, the package types whose element is a core
//!    element (`FbcSpecies`, `FbcReaction`), and the two rules a whole *document* adds to a core
//!    identity (the Level 2 namespace family and the unmodelled Level 1);
//!  * the **source cross-check** reads this crate's own `src/` and fails when the crate *reads* a
//!    type from an element name its declaration does not recognize, when a non-test source creates
//!    an element through a name/namespace pair of its own instead of the declared identity, or when
//!    an explicit-name creation site appears that is not listed with a justification. This is what
//!    keeps the table honest: no document-level gate would notice a wrong alias, because the only
//!    evidence of which element a wrapper describes is the source itself;
//!  * the **declaration/element-name consistency** of the crate's own tables is checked by the
//!    element-name scan at the end of this module.

use crate::arrays::{Dimension, Index};
use crate::comp::{
    Deletion, ExternalModelDefinition, ModelDefinition, Port, ReplacedBy, ReplacedElement,
    SBaseRef, Submodel,
};
use crate::constants::namespaces::NS_MULTI;
use crate::constants::namespaces::{
    NS_ARRAYS, NS_COMP, NS_DISTRIB, NS_DYN, NS_FBC, NS_GROUPS, NS_HTML, NS_LAYOUT, NS_MATHML,
    NS_QUAL, NS_REQ, NS_SBML_CORE, URL_MATHML, URL_SBML_CORE, URL_XSI,
};
use crate::constraint::{
    And, Association, FbcReaction, FbcSpecies, FluxObjective, GeneProduct, GeneProductAssociation,
    GeneProductRef, Objective, Or,
};
use crate::core::{
    AbstractRule, AlgebraicRule, AssignmentRule, Compartment, Constraint, Delay, Event,
    EventAssignment, FunctionDefinition, InitialAssignment, KineticLaw, LocalParameter, Model,
    ModifierSpeciesReference, Parameter, Priority, RateRule, Reaction, Species, SpeciesReference,
    Trigger, Unit, UnitDefinition,
};
use crate::distrib::{
    DistribInput, DrawFromDistribution, UncertParameter, UncertSpan, UncertStatistic, Uncertainty,
};
use crate::groups::{Group, Member};
use crate::layout::{
    BoundingBox, CompartmentGlyph, CubicBezier, Curve, Dimensions, GeneralGlyph, GraphicalObject,
    Layout, LineSegment, Point, ReactionGlyph, ReferenceGlyph, SpeciesGlyph, SpeciesReferenceGlyph,
    TextGlyph, XsiType,
};
use crate::math::{
    Annotation, AnnotationXml, Apply, BVar, Ci, Cn, Csymbol, Degree, Lambda, Logbase, Math,
    Otherwise, Piece, Piecewise, Semantics, Sep,
};
use crate::multi::{
    AbstractSpeciesFeature, BindingSiteSpeciesType, CompartmentReference, InSpeciesTypeBond,
    IntraSpeciesReaction, MultiSpeciesType, OutwardBindingSite, PossibleSpeciesFeatureValue,
    SpeciesFeature, SpeciesFeatureType, SpeciesFeatureValue, SpeciesType,
    SpeciesTypeComponentIndex, SpeciesTypeComponentMapInProduct, SpeciesTypeInstance,
    SubListOfSpeciesFeatures,
};
use crate::qual::{
    AbstractTerm, DefaultTerm, FunctionTerm, QualInput, QualOutput, QualitativeSpecies, Transition,
};
use crate::r#dyn::{DynElement, SpatialComponent};
use crate::req::ChangedMath;
use crate::xml::{
    Document, Namespace, SbmlObject, XmlDefault, XmlElement, XmlProperty, XmlWrapper,
};
use crate::Sbml;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The names of all 108 wrapper types of this crate, in one place, so that the checks below cannot
/// cover only some of them by accident. Every macro that is applied to this list fails to compile
/// when a type is added to it without an implementation of the trait it exercises.
macro_rules! for_each_object_type {
    ($action:ident) => {
        $action!(
            // core
            Model,
            Compartment,
            Species,
            Parameter,
            UnitDefinition,
            Unit,
            FunctionDefinition,
            InitialAssignment,
            Constraint,
            Reaction,
            SpeciesReference,
            ModifierSpeciesReference,
            KineticLaw,
            LocalParameter,
            Event,
            Trigger,
            Priority,
            Delay,
            EventAssignment,
            AbstractRule,
            AlgebraicRule,
            AssignmentRule,
            RateRule,
            // mathml
            Math,
            Apply,
            BVar,
            Ci,
            Cn,
            Csymbol,
            Degree,
            Lambda,
            Logbase,
            Otherwise,
            Piece,
            Piecewise,
            Semantics,
            Sep,
            Annotation,
            AnnotationXml,
            // fbc
            FbcSpecies,
            FbcReaction,
            GeneProduct,
            FluxObjective,
            Objective,
            GeneProductAssociation,
            Association,
            GeneProductRef,
            And,
            Or,
            // qual
            QualitativeSpecies,
            Transition,
            QualInput,
            QualOutput,
            AbstractTerm,
            DefaultTerm,
            FunctionTerm,
            // layout
            Layout,
            GraphicalObject,
            CompartmentGlyph,
            SpeciesGlyph,
            ReactionGlyph,
            SpeciesReferenceGlyph,
            GeneralGlyph,
            ReferenceGlyph,
            TextGlyph,
            Curve,
            LineSegment,
            CubicBezier,
            Point,
            Dimensions,
            BoundingBox,
            // comp
            ModelDefinition,
            ExternalModelDefinition,
            Submodel,
            Port,
            Deletion,
            ReplacedElement,
            ReplacedBy,
            SBaseRef,
            // groups
            Group,
            Member,
            // req
            ChangedMath,
            // multi
            SpeciesType,
            MultiSpeciesType,
            BindingSiteSpeciesType,
            SpeciesFeatureType,
            PossibleSpeciesFeatureValue,
            SpeciesTypeInstance,
            SpeciesTypeComponentIndex,
            InSpeciesTypeBond,
            OutwardBindingSite,
            AbstractSpeciesFeature,
            SpeciesFeature,
            SpeciesFeatureValue,
            SubListOfSpeciesFeatures,
            CompartmentReference,
            SpeciesTypeComponentMapInProduct,
            IntraSpeciesReaction,
            // distrib
            DistribInput,
            DrawFromDistribution,
            UncertParameter,
            UncertSpan,
            UncertStatistic,
            Uncertainty,
            // dyn
            DynElement,
            SpatialComponent,
            // arrays
            Dimension,
            Index
        )
    };
}

/// An empty document to attach the test elements to.
fn document() -> Document {
    Document::parse_string(r#"<?xml version="1.0" encoding="UTF-8"?><probe/>"#)
        .expect("The probe document is well formed.")
}

/// A detached element with the given local name, namespace and (optional) `xsi:type`.
///
/// The `xsi:type` half goes through the crate's own writer, so the helper cannot disagree with what
/// an identity-derived constructor does with the same value.
fn element(name: &str, namespace: Namespace, xsi_type: Option<&str>) -> XmlElement {
    let element = XmlElement::new_qualified(document(), name, namespace);
    if let Some(xsi_type) = xsi_type {
        crate::xml::set_xsi_type(&element, xsi_type);
    }
    element
}

/// One row of the identity table: the declared identity of `$type` is checked against elements
/// that do and do not belong to it.
macro_rules! check_identity_row {
    ($($type:ty),* $(,)?) => {
        $(
            {
                let type_name = stringify!($type);
                let namespace = <$type as SbmlObject>::ELEMENT_NAMESPACE;
                let names = <$type as SbmlObject>::element_names();
                let xsi_type = <$type as SbmlObject>::XSI_TYPE;
                assert!(
                    !names.is_empty(),
                    "{} declares no element name.",
                    type_name
                );
                assert_eq!(
                    <$type as SbmlObject>::ELEMENT_NAME,
                    names[0],
                    "The primary element name of {} must be the first of its recognized names.",
                    type_name
                );
                // The same namespace URL bound under a different conventional prefix.
                let alternative = ("someOtherPrefix", namespace.1);

                for name in names {
                    // The element the type stands for.
                    let own = element(name, namespace, xsi_type);
                    assert!(
                        <$type as SbmlObject>::matches_element(&own),
                        "{} must accept <{}> in its own namespace.",
                        type_name,
                        name
                    );
                    let wrapper = <$type as SbmlObject>::try_from_element(own.clone())
                        .unwrap_or_else(|| panic!("{} must be castable from <{}>.", type_name, name));
                    assert!(wrapper.is_element(), "{} is not an instance of itself.", type_name);
                    assert_eq!(wrapper.xml_element(), &own);

                    // The same element, but in a namespace that is the same URL under a prefix
                    // the crate does not use: prefix-agnostic matching must accept it.
                    let renamed = element(name, alternative, xsi_type);
                    assert!(
                        <$type as SbmlObject>::matches_element(&renamed),
                        "{} must accept <{}> when its namespace URL is bound under another prefix.",
                        type_name,
                        name
                    );

                    // A foreign local name in the right namespace.
                    let foreign_name = element("thisIsNotAnSbmlElementName", namespace, xsi_type);
                    assert!(
                        !<$type as SbmlObject>::matches_element(&foreign_name),
                        "{} must reject a foreign local name.",
                        type_name
                    );

                    // The right local name in a foreign namespace.
                    let foreign_namespace = element(name, NS_HTML, xsi_type);
                    assert!(
                        !<$type as SbmlObject>::matches_element(&foreign_namespace),
                        "{} must reject <{}> in a foreign namespace.",
                        type_name,
                        name
                    );
                    assert!(
                        <$type as SbmlObject>::try_from_element(foreign_namespace.clone()).is_none(),
                        "{} must not be castable from an element of a foreign namespace.",
                        type_name
                    );

                    // A type that is discriminated by `xsi:type` accepts nothing else.
                    if xsi_type.is_some() {
                        let wrong = element(name, namespace, Some("notTheDeclaredType"));
                        assert!(
                            !<$type as SbmlObject>::matches_element(&wrong),
                            "{} must reject an element whose `xsi:type` is another value.",
                            type_name
                        );
                        let missing = element(name, namespace, None);
                        assert!(
                            !<$type as SbmlObject>::matches_element(&missing),
                            "{} must reject an element without `xsi:type`.",
                            type_name
                        );
                    }
                }
            }
        )*
    };
}

#[test]
fn every_declared_identity_accepts_its_own_element_and_rejects_the_others() {
    for_each_object_type!(check_identity_row);
}

/// The identity table itself: a name and a namespace URL per type, for the tests that need to look
/// a type up by name (the source cross-check does).
macro_rules! identity_lookup {
    ($($type:ty),* $(,)?) => {
        vec![
            $(
                (
                    stringify!($type),
                    <$type as SbmlObject>::ELEMENT_NAME,
                    <$type as SbmlObject>::element_names(),
                    <$type as SbmlObject>::ELEMENT_NAMESPACE.1,
                ),
            )*
        ]
    };
}

/// The declared identity of every wrapper type: its name, its primary element name, the element
/// names it recognizes and the URL of its namespace.
fn identities() -> Vec<(
    &'static str,
    &'static str,
    &'static [&'static str],
    &'static str,
)> {
    for_each_object_type!(identity_lookup)
}

#[test]
fn the_identity_table_covers_every_wrapper_type_exactly_once() {
    let identities = identities();
    assert_eq!(
        identities.len(),
        108,
        "The table must cover all 108 wrapper types."
    );
    let names = identities
        .iter()
        .map(|(type_name, ..)| *type_name)
        .collect::<BTreeSet<_>>();
    assert_eq!(names.len(), 108, "Two rows share a type name.");

    // Every element name is recognized by at least one type of its namespace, and every
    // namespace that appears is one of the namespaces this crate supports.
    let supported = BTreeSet::from([
        NS_SBML_CORE.1,
        NS_LAYOUT.1,
        NS_QUAL.1,
        NS_FBC.1,
        NS_COMP.1,
        NS_GROUPS.1,
        NS_REQ.1,
        NS_MULTI.1,
        NS_DISTRIB.1,
        NS_DYN.1,
        NS_ARRAYS.1,
        crate::constants::namespaces::URL_MATHML,
    ]);
    for (type_name, _, _, namespace) in identities.iter() {
        assert!(
            supported.contains(namespace),
            "{} declares the namespace '{}', which the crate does not know.",
            type_name,
            namespace
        );
    }
}

/// The six types whose element has more than one name, with the evidence for each name.
///
/// The names are the de-capitalized class names the qual and layout specifications prescribe for
/// the children of their lists (`sbml-level-3/version-1/layout/syntax.tex` for the glyphs); the test
/// below pins that each declaration matches this list, so a name cannot be dropped or added
/// silently. `Point` is the least obvious member: the layout package writes it as `<position>`,
/// `<start>`, `<end>`, `<basePoint1>` or `<basePoint2>`, never as `<point>`.
///
/// The curve segment classes are the counter-example and are pinned separately by the test below:
/// `LineSegment` and `CubicBezier` share one element name and are told apart by `xsi:type`.
#[test]
fn the_multi_name_types_recognize_exactly_the_names_of_the_specification() {
    let expected: &[(&str, &[&str])] = &[
        (
            "AbstractRule",
            &["algebraicRule", "assignmentRule", "rateRule"],
        ),
        ("AbstractTerm", &["defaultTerm", "functionTerm"]),
        (
            "GraphicalObject",
            &[
                "graphicalObject",
                "compartmentGlyph",
                "generalGlyph",
                "reactionGlyph",
                "referenceGlyph",
                "speciesGlyph",
                "speciesReferenceGlyph",
                "textGlyph",
            ],
        ),
        ("Association", &["geneProductRef", "and", "or"]),
        (
            "Point",
            &["position", "start", "end", "basePoint1", "basePoint2"],
        ),
        // The comp package declares its recursive reference element under two names and deprecates
        // the lower-case one (rule `comp-20711`); both are legal, and this crate writes the first.
        ("SBaseRef", &["sBaseRef", "sbaseRef"]),
        // The multi package writes its species type hierarchy as two element names and expresses
        // the children of a `listOfSpeciesFeatures` as one of two names; neither class has a common
        // superclass in the schema, so the crate declares the reading types here.
        ("SpeciesType", &["speciesType", "bindingSiteSpeciesType"]),
        (
            "AbstractSpeciesFeature",
            &["speciesFeature", "subListOfSpeciesFeatures"],
        ),
        // Distributions: one element name per class of statistic, and the reading type of the class
        // they share (`UncertSpan` inherits from `UncertParameter` in the package's specification).
        ("UncertStatistic", &["uncertParameter", "uncertSpan"]),
    ];
    let identities = identities();
    for (type_name, names) in expected {
        let (_, primary, declared, _) = identities
            .iter()
            .find(|(it, ..)| it == type_name)
            .unwrap_or_else(|| panic!("{} is missing from the identity table.", type_name));
        assert_eq!(
            *declared, *names,
            "The recognized element names of {} changed.",
            type_name
        );
        assert_eq!(*primary, names[0]);
    }
    // Every other type recognizes exactly one name, including the two curve segment classes: the
    // layout specification writes both of them as `<layout:curveSegment>` and discriminates them by
    // `xsi:type`, which the dedicated test below pins.
    let multi = expected.iter().map(|(it, _)| *it).collect::<BTreeSet<_>>();
    for (type_name, _, declared, _) in identities.iter() {
        if multi.contains(type_name) {
            continue;
        }
        assert_eq!(
            declared.len(),
            1,
            "{} is not a multi-name type but declares several names.",
            type_name
        );
    }
    for type_name in ["LineSegment", "CubicBezier"] {
        let (_, _, declared, _) = identities
            .iter()
            .find(|(it, ..)| *it == type_name)
            .expect("The curve segment classes are part of the table.");
        assert_eq!(*declared, ["curveSegment"]);
    }
}

// ---------------------------------------------------------------------------------------------
// The constructor table
// ---------------------------------------------------------------------------------------------

/// The check that every row of the constructor table and every negative probe is held to.
///
/// It takes the *constructor* rather than a value, so the identity-derived constructor of a type and
/// a probe that deliberately builds something else go through exactly the same code: the table and
/// its probes cannot drift apart.
fn check_constructed_element<T: SbmlObject>(
    construct: fn(Document) -> T,
) -> Result<String, String> {
    let value = construct(document());
    let element = value.xml_element();
    let produced_name = element.tag_name();
    let produced_namespace = element.namespace_url();
    if produced_namespace != T::ELEMENT_NAMESPACE.1 {
        return Err(format!(
            "constructed <{produced_name}> in '{produced_namespace}', but the declaration of '{}' \
             places it in '{}'",
            T::ELEMENT_NAME,
            T::ELEMENT_NAMESPACE.1
        ));
    }
    if !T::matches_element(element) {
        return Err(format!(
            "constructed <{produced_name}> in '{produced_namespace}', which is not recognized by \
             its own identity ('{}' in '{}')",
            T::ELEMENT_NAME,
            T::ELEMENT_NAMESPACE.1
        ));
    }
    if !value.is_element() {
        return Err(format!(
            "the constructed <{produced_name}> is not an instance of its own type"
        ));
    }
    Ok(produced_name)
}

/// One row per wrapper type: construct it, check the result, and probe the check with a planted
/// wrong local name and a planted foreign namespace.
///
/// The macro collects the names of the types it constructed, the names of the types that have no
/// constructor and the namespaces the constructions produced, and it fails immediately if any row
/// or probe misbehaves. The returned data is what makes the table non-vacuous: the test below
/// asserts its arithmetic against the identity table.
macro_rules! check_constructor_row {
    ($($type:ty),* $(,)?) => {{
        let mut constructed: Vec<(&'static str, String)> = Vec::new();
        let mut omitted: Vec<&'static str> = Vec::new();
        let mut namespaces: BTreeMap<&'static str, usize> = BTreeMap::new();
        $(
            {
                let type_name = stringify!($type);
                match <$type as SbmlObject>::CONSTRUCT {
                    Some(construct) => {
                        let produced = check_constructed_element::<$type>(construct)
                            .unwrap_or_else(|error| {
                                panic!(
                                    "The constructor of {type_name} builds the wrong element: \
                                     {error}"
                                )
                            });
                        constructed.push((type_name, produced));
                        *namespaces
                            .entry(<$type as SbmlObject>::ELEMENT_NAMESPACE.1)
                            .or_insert(0) += 1;

                        // A planted wrong local name: the same check has to reject it.
                        let wrong_name: fn(Document) -> $type = |document| {
                            <$type>::from(XmlElement::new_qualified(
                                document,
                                "thisIsNotTheElementOfTheType",
                                <$type as SbmlObject>::ELEMENT_NAMESPACE,
                            ))
                        };
                        let error = check_constructed_element::<$type>(wrong_name)
                            .err()
                            .unwrap_or_else(|| {
                                panic!(
                                    "The constructor check accepted a wrong local name for \
                                     {type_name}."
                                )
                            });
                        assert!(
                            error.contains("not recognized"),
                            "The check rejected a wrong local name of {type_name} for the wrong \
                             reason: {error}"
                        );

                        // A planted foreign namespace: likewise.
                        let wrong_namespace: fn(Document) -> $type = |document| {
                            <$type>::from(XmlElement::new_qualified(
                                document,
                                <$type as SbmlObject>::ELEMENT_NAME,
                                NS_HTML,
                            ))
                        };
                        let error = check_constructed_element::<$type>(wrong_namespace)
                            .err()
                            .unwrap_or_else(|| {
                                panic!(
                                    "The constructor check accepted a foreign namespace for \
                                     {type_name}."
                                )
                            });
                        assert!(
                            error.contains("declaration"),
                            "The check rejected a foreign namespace of {type_name} for the wrong \
                             reason: {error}"
                        );
                    }
                    None => omitted.push(type_name),
                }
            }
        )*
        (constructed, omitted, namespaces)
    }};
}

/// The types that omit the constructor, derived from the identity table instead of from a list.
///
/// A type whose declaration recognizes several element names is a supertype, and its names are the
/// names of its subtypes. When the *first* of them is the [`SbmlObject::ELEMENT_NAME`] of a
/// different wrapper type in the same namespace, the type has no element of its own: an
/// identity-derived constructor would silently build the sibling's element.
fn derived_omissions() -> BTreeSet<&'static str> {
    let identities = identities();
    let mut result = BTreeSet::new();
    for (type_name, _primary, names, namespace) in identities.iter() {
        if names.len() < 2 {
            continue;
        }
        let named_by_a_sibling =
            identities
                .iter()
                .any(|(other, other_primary, _other_names, other_namespace)| {
                    other != type_name && other_namespace == namespace && other_primary == &names[0]
                });
        if named_by_a_sibling {
            result.insert(*type_name);
        }
    }
    result
}

#[test]
fn every_constructor_builds_the_element_of_its_declared_identity() {
    let (constructed, omitted, namespaces) = for_each_object_type!(check_constructor_row);

    // The arithmetic: every row of the identity table is either constructed here or is an omitted
    // type, so a type added to `for_each_object_type!` cannot escape the table by not being
    // constructed, and the table cannot shrink silently.
    let rows = identities().len();
    assert_eq!(
        rows, 108,
        "The identity table must cover all 108 wrapper types."
    );
    assert_eq!(
        constructed.len() + omitted.len(),
        rows,
        "The constructor table covered {} of {rows} types.",
        constructed.len() + omitted.len()
    );
    assert_eq!(
        constructed.len(),
        102,
        "Exactly the 102 types that declare an element of their own have a constructor."
    );
    assert_eq!(
        omitted.iter().copied().collect::<BTreeSet<_>>(),
        derived_omissions(),
        "The types without a constructor must be exactly the supertypes whose first name belongs \
         to a concrete sibling."
    );
    assert_eq!(
        omitted.iter().copied().collect::<BTreeSet<_>>(),
        BTreeSet::from([
            "AbstractRule",
            "AbstractSpeciesFeature",
            "AbstractTerm",
            "Association",
            "SpeciesType",
            "UncertStatistic",
        ]),
        "The derived omission set changed."
    );

    // The local names the constructors produced, pinned against the two things this unit fixed:
    // the five names the hand-written creation path used to write (none of which is an element of
    // the layout package) and the five names the declarations prescribe instead.
    let produced = constructed
        .iter()
        .map(|(_type_name, element_name)| element_name.as_str())
        .collect::<Vec<_>>();
    for wrong in [
        "bounding_box",
        "cubicBezier",
        "graphObject",
        "point",
        "speciesRefGlyph",
    ] {
        assert!(
            !produced.contains(&wrong),
            "Some constructor still writes the element <{wrong}>."
        );
    }
    for (type_name, element_name) in [
        ("BoundingBox", "boundingBox"),
        ("CubicBezier", "curveSegment"),
        ("GraphicalObject", "graphicalObject"),
        ("Point", "position"),
        ("SpeciesReferenceGlyph", "speciesReferenceGlyph"),
    ] {
        assert!(
            constructed
                .iter()
                .any(|(it, name)| *it == type_name && name == element_name),
            "The constructor of {type_name} must produce <{element_name}>, produced: {:?}",
            constructed
                .iter()
                .filter(|(it, _)| *it == type_name)
                .collect::<Vec<_>>()
        );
    }

    // The namespace split. These counts follow from the modules the types live in, not from the
    // declarations, so a declaration that is *self-consistently* wrong about its namespace (a
    // layout type that declares and writes the core namespace) fails here: the constructor would
    // agree with the declaration, but the count would be wrong.
    assert_eq!(
        namespaces,
        BTreeMap::from([
            (URL_SBML_CORE, 24), // core: 25 declarations, `AbstractRule` omitted
            (NS_LAYOUT.1, 15),   // layout: all 15 declarations have a constructor
            (NS_QUAL.1, 6),      // qual: 7 declarations, `AbstractTerm` omitted
            (NS_FBC.1, 7),       // fbc: 8 declarations, `Association` omitted
            (URL_MATHML, 16),    // the MathML formula element and the 15 structural constructs
            (NS_COMP.1, 8),      // comp: all 8 declarations have a constructor
            (NS_GROUPS.1, 2),    // groups: both declarations have a constructor
            (NS_REQ.1, 1),       // req: the one element class of the package
            (NS_MULTI.1, 14), // multi: 16 declarations, `SpeciesType` and `AbstractSpeciesFeature` omitted
            (NS_DISTRIB.1, 5), // distrib: 6 declarations, `UncertStatistic` omitted
            (NS_DYN.1, 2),    // dyn: both declarations have a constructor
            (NS_ARRAYS.1, 2), // arrays: both declarations have a constructor
        ]),
        "The namespaces the constructors produced changed."
    );

    // The rows that are not "one name, one element" are named explicitly, so a later change that
    // silently drops one of them is visible in the failure message.
    for type_name in [
        "AlgebraicRule",
        "DefaultTerm",
        "GeneProductRef",
        "Point",
        "GraphicalObject",
    ] {
        assert!(
            constructed.iter().any(|(it, _)| *it == type_name),
            "{type_name} must be covered by the constructor table."
        );
    }
    for type_name in ["AbstractRule", "AbstractTerm", "Association"] {
        assert!(
            omitted.contains(&type_name),
            "{type_name} must declare no constructor."
        );
    }
}

/// The `xsi:type` half of a constructor, in both of its parts: the value that is written and the
/// declaration that makes the written name resolvable.
///
/// A cubic bezier is written as `<layout:curveSegment xsi:type="CubicBezier">`: the element name is
/// shared with a plain line segment, so the attribute is what distinguishes them. The value is the
/// unprefixed class name, which is what the SBML documents in the wild write and what
/// [`SbmlObject::XSI_TYPE`] contains.
#[test]
fn the_constructor_of_a_discriminated_type_writes_xsi_type() {
    assert_eq!(CubicBezier::XSI_TYPE, Some("CubicBezier"));
    assert_eq!(LineSegment::XSI_TYPE, None);

    let document = document();
    let bezier = CubicBezier::new_empty(document.clone());
    let probe = bezier.xml_element();

    // Part one: the value.
    assert_eq!(probe.get_attribute("type").as_deref(), Some("CubicBezier"));
    assert_eq!(
        element("curveSegment", NS_LAYOUT, Some("LineSegment"))
            .get_attribute("type")
            .as_deref(),
        Some("LineSegment")
    );

    // Part two: the `xsi` prefix is declared on the element itself, so the attribute name resolves
    // (an attribute never inherits the default namespace, so nothing else could declare it).
    let name = probe
        .element()
        .resolve_attribute_name("xsi:type")
        .expect("The `xsi` prefix is in scope for the newly created element.");
    assert_eq!(
        name.namespace().expect("`xsi:type` has a namespace.").uri(),
        URL_XSI
    );
    assert_eq!(probe.namespace_url(), NS_LAYOUT.1);

    // The identity agrees with both halves.
    assert!(CubicBezier::matches_element(probe));
    assert!(bezier.is_element());
    // A cubic bezier is also a line segment (the subtype relation), while a segment without the
    // attribute is only a line segment.
    assert!(LineSegment::matches_element(probe));
    assert!(!CubicBezier::matches_element(&element(
        "curveSegment",
        NS_LAYOUT,
        None
    )));

    // ... and the written form survives a serialization round trip: the reader resolves the
    // attribute through the same `xsi:type` path.
    document
        .root()
        .expect("The probe document has a root.")
        .append_child(probe.element().clone());
    let written = document
        .write_string()
        .expect("The probe document serializes.");
    let reparsed = Document::parse_string(&written).expect("What this crate writes parses back.");
    let reparsed = reparsed
        .root()
        .expect("The re-parsed document has a root.")
        .child_elements()
        .into_iter()
        .next()
        .map(XmlElement::new)
        .expect("The appended element is the only child of the probe root.");
    assert!(
        CubicBezier::matches_element(&reparsed),
        "The serialized cubic bezier is no longer recognized: {written}"
    );
    assert_eq!(
        reparsed.get_attribute("type").as_deref(),
        Some("CubicBezier")
    );
}

/// Every type that has a `default(document)` constructor builds an element its own identity
/// recognizes.
///
/// This is not a tautology: the constructor and the identity are written in different places (the
/// constructor in the type's module, the identity in its attribute), and one of them can be
/// changed without the other. None of the thirteen types below is one of the creation-path
/// mismatches of the worklist, so the check is meaningful.
macro_rules! check_default_identity {
    ($($type:ty),* $(,)?) => {
        $(
            {
                let value = <$type as XmlDefault>::default(document());
                assert!(
                    <$type as SbmlObject>::matches_element(value.xml_element()),
                    "the default {} is not recognized by its own identity: <{}> in '{}'",
                    stringify!($type),
                    value.xml_element().tag_name(),
                    value.xml_element().namespace_url()
                );
                assert!(value.is_element());
            }
        )*
    };
}

#[test]
fn every_default_object_is_recognized_by_its_own_type() {
    check_default_identity!(
        Model,
        Compartment,
        UnitDefinition,
        Unit,
        FunctionDefinition,
        Constraint,
        KineticLaw,
        Event,
        Trigger,
        Priority,
        Delay,
        AlgebraicRule,
        Math,
    );
}

/// The curve segment variants are told apart by `xsi:type`, and the identity agrees with the
/// typed property the crate already reads when it casts a segment.
#[test]
fn the_curve_segment_variants_are_told_apart_by_xsi_type() {
    let document = Sbml::read_path("test-inputs/test-layout/layout_example.xml")
        .expect("The layout example is a readable document.");
    let segments = document
        .xml_element()
        .recursive_child_elements_filtered(|it| it.tag_name().as_str() == "curveSegment");
    assert!(
        segments.len() >= 2,
        "The layout example must contain curve segments, found {}.",
        segments.len()
    );

    // Classify the real segments through the crate's own typed property, and check that the
    // identity of each variant agrees with it.
    let mut bezier = None;
    let mut line = None;
    for segment in segments {
        let typed = LineSegment::from(segment.clone());
        match typed.xsi_type().get_checked() {
            Ok(Some(XsiType::CubicBezier)) => {
                assert!(CubicBezier::matches_element(&segment));
                assert!(CubicBezier::try_from_element(segment.clone()).is_some());
                // A cubic bezier *is* a line segment: the subtype relation has to hold.
                assert!(LineSegment::matches_element(&segment));
                bezier.get_or_insert(segment);
            }
            Ok(Some(XsiType::LineSegment)) => {
                assert!(LineSegment::matches_element(&segment));
                assert!(LineSegment::try_from_element(segment.clone()).is_some());
                assert!(!CubicBezier::matches_element(&segment));
                assert!(CubicBezier::try_from_element(segment.clone()).is_none());
                line.get_or_insert(segment);
            }
            other => panic!("A curve segment must declare its `xsi:type`, found {other:?}."),
        }
    }
    assert!(
        bezier.is_some(),
        "The example must contain a cubic bezier segment."
    );
    assert!(line.is_some(), "The example must contain a line segment.");
}

/// A package type that describes a core element takes the namespace of the element, not the
/// namespace of the package that adds the data to it.
#[test]
fn a_package_type_whose_element_is_a_core_element_takes_the_core_namespace() {
    assert_eq!(FbcSpecies::ELEMENT_NAMESPACE, NS_SBML_CORE);
    assert_eq!(FbcReaction::ELEMENT_NAMESPACE, NS_SBML_CORE);

    let species = element("species", NS_SBML_CORE, None);
    assert!(FbcSpecies::matches_element(&species));
    assert!(Species::matches_element(&species));
    assert!(!FbcSpecies::matches_element(&element(
        "species", NS_FBC, None
    )));
    // ... and the reverse case: a type whose own element belongs to its package.
    let gene_product = element("geneProduct", NS_FBC, None);
    assert!(GeneProduct::matches_element(&gene_product));
    assert_eq!(GeneProduct::ELEMENT_NAMESPACE, NS_FBC);
    assert!(!GeneProduct::matches_element(&element(
        "geneProduct",
        NS_SBML_CORE,
        None
    )));
}

/// MathML is a namespace of its own, so `Math` must not be confused with a core element.
#[test]
fn math_is_in_the_mathml_namespace() {
    let math = element("math", crate::constants::namespaces::NS_MATHML, None);
    assert!(Math::matches_element(&math));
    assert!(!Math::matches_element(&element("math", NS_SBML_CORE, None)));
}

/// A core element matches the core namespace of the document's own level, and only a level this
/// crate models.
///
/// The identity rows above are exercised on detached elements of the Level 3 core URL, which is
/// what the declarations name. A whole *document* adds two rules on top of that: the content of a
/// Level 1 or Level 2 document lives in the namespace of its root, which is a published core
/// namespace the family rule has to accept, and a document of a level the crate does not model
/// resolves no typed view at all. `every_published_root_is_read_and_the_unmodelled_ones_are_named`
/// in the crate-root tests covers the same contract through the whole reader; this is its unit
/// pin on the type test itself.
#[test]
fn a_core_element_matches_only_the_levels_the_crate_models() {
    // Level 2: the `<species>` element inherits the root's namespace, the crate models the pair,
    // and the family rule accepts the URL even though the declaration names the Level 3 one.
    let level_two = Document::parse_string(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level2" level="2" version="1">
           <model><species id="s"/></model></sbml>"#,
    )
    .expect("The Level 2 document is well formed.");
    let species = XmlElement::new(level_two.root().expect("The document has a root."))
        .recursive_child_elements_filtered(|it| it.tag_name().as_str() == "species")
        .pop()
        .expect("The document contains a species.");
    assert_eq!(species.namespace_url(), "http://www.sbml.org/sbml/level2");
    assert!(Species::matches_element(&species));
    assert!(Species::try_from_element(species).is_some());

    // Level 1: a published core namespace, but a level this crate does not model, so no core type
    // accepts an element of such a document.
    let level_one = Document::parse_string(
        r#"<sbml xmlns="http://www.sbml.org/sbml/level1" level="1" version="1">
           <model><species id="s"/></model></sbml>"#,
    )
    .expect("The Level 1 document is well formed.");
    let species = XmlElement::new(level_one.root().expect("The document has a root."))
        .recursive_child_elements_filtered(|it| it.tag_name().as_str() == "species")
        .pop()
        .expect("The document contains a species.");
    assert_eq!(species.namespace_url(), "http://www.sbml.org/sbml/level1");
    assert!(!Species::matches_element(&species));
    assert!(Species::try_from_element(species).is_none());
}

// ---------------------------------------------------------------------------------------------
// The source cross-check
// ---------------------------------------------------------------------------------------------

/// The types that a child accessor can return without the type having a declared identity.
///
/// `XmlElement` is the raw wrapper of an element that is not interpreted as an SBML object (the
/// notes and annotation payloads), so it stands for no single element name and cannot be part of
/// the identity table.
const TYPES_WITHOUT_IDENTITY: &[&str] = &["XmlElement"];

/// The explicit-name creation sites of the crate, each with the reason it cannot be expressed as the
/// identity-derived `new_empty` of its type.
///
/// A creation site that names its element itself is the only remaining way for a constructor to
/// disagree with the declaration of its type, so every such site is enumerated here and the test
/// below asserts **set equality** between this list and the sites found under `src/`: a new site
/// fails the test until it is either migrated or listed with a justification, and a removed site
/// fails it until it is deleted from the list.
const EXPLICIT_NAME_CREATION_ALLOW_LIST: &[(&str, &str)] = &[(
    "AbstractRule",
    "the element name of a rule is chosen by the caller (`algebraicRule`, `assignmentRule` or \
     `rateRule`), so the type has no identity-derived constructor; `AbstractRule::default` forwards \
     the name to the named form",
)];

/// The places in the non-test sources that build an element from a name/namespace pair of their own
/// instead of through a constructor, as `(file, receiver, function, justification)`.
///
/// The two primitives (`new_qualified` and `new_qualified_undeclared`) are what every
/// identity-derived constructor is built on, so a site outside the creation path is exactly the kind
/// of bypass that made the original defect invisible: the site would write whatever name and
/// namespace it likes. The test asserts set equality against the sites found under `src/`, so a new
/// bypass has to be justified here.
const NEW_QUALIFIED_ALLOW_LIST: &[(&str, &str, &str, &str)] = &[
    (
        "core/sbase.rs",
        "XmlElement",
        "new_qualified",
        "the body of `SbmlUtils::new_empty_named`, which is the named form the allow-list above \
         calls; its `tag_name` is the caller's choice and its namespace is the core namespace the \
         trait is restricted to",
    ),
    (
        "math/node.rs",
        "XmlElement",
        "new_qualified_undeclared",
        "the body of `new_math_element`, which is how the typed MathML layer creates a node: the name \
         and the namespace come from the declared identity of the type, and the declaration is the \
         one thing it leaves out, because a formula built at once declares the MathML namespace once, \
         on its root (`Math::new_empty`), instead of once per node",
    ),
];

/// The Rust sources of this crate, in a deterministic order.
fn rust_sources(root: &Path) -> Vec<PathBuf> {
    let mut result = Vec::new();
    let mut entries = std::fs::read_dir(root)
        .unwrap_or_else(|error| panic!("Cannot read {}: {error}", root.display()))
        .map(|it| it.expect("A readable directory entry.").path())
        .collect::<Vec<_>>();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            result.append(&mut rust_sources(&path));
        } else if path.extension().is_some_and(|it| it == "rs") {
            result.push(path);
        }
    }
    result
}

/// The *non-test* part of a source file: everything before its `mod tests` block, if it has one.
///
/// The scan is about what the **crate** does, and test code is allowed to build whatever element it
/// likes to exercise a failure; the sources of this crate put their test module last, so cutting the
/// file at the first `mod tests` line is the whole rule.
fn strip_test_modules(source: &str) -> String {
    source
        .lines()
        .take_while(|line| {
            let trimmed = line.trim();
            !trimmed.starts_with("mod tests {") && trimmed != "mod tests;"
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Whether a source file of the crate is a test source.
///
/// The scans here are about what the **crate** does, and test code is allowed to build whatever
/// element it likes to exercise a failure. A test module that lives outside the file it serves
/// takes one of the two whole-file shapes `docs/design/decisions.md` D10 allows: it is a sibling
/// named `tests.rs` (`xml/xml_object/tests.rs`, `extension/tests.rs`, ...), or it is a directory
/// named `tests` whose declaration is a `#[cfg(test)] mod tests;` (`layout/validation/tests/`,
/// `constraint/validation/tests/`, `qual/validation/tests/`). Both shapes are excluded here, and an
/// inline `mod tests { ... }` of a production file is cut by [`strip_test_modules`] instead. The
/// scans read `src/` only, so the integration targets in `tests/` are outside them by construction.
fn is_test_source(path: &Path) -> bool {
    path.file_name().is_some_and(|name| name == "tests.rs")
        || path
            .ancestors()
            .skip(1)
            .any(|parent| parent.file_name().is_some_and(|name| name == "tests"))
}

#[test]
fn the_creation_scan_recognizes_both_test_source_paths() {
    let sibling: PathBuf = ["xml", "xml_object", "tests.rs"].iter().collect();
    let nested: PathBuf = ["layout", "validation", "tests", "reactions.rs"]
        .iter()
        .collect();
    assert!(is_test_source(&sibling));
    assert!(is_test_source(&nested));
    assert!(!is_test_source(Path::new("contests.rs")));
}

/// The `T::new_empty(<document>)` sites of a source, as the names of the types they construct.
///
/// The argument is matched as an identifier rather than as the literal `document`, because a caller
/// that clones a document handle into a local name would otherwise slip past this scan unseen.
fn identity_creation_sites(source: &str) -> Vec<String> {
    let pattern = regex::Regex::new(r#"(\w+)::new_empty\(\s*[A-Za-z_][A-Za-z0-9_]*\s*\)"#)
        .expect("The identity-creation pattern is a valid regular expression.");
    pattern
        .captures_iter(source)
        .map(|it| it.get(1).expect("Group 1.").as_str().to_string())
        .collect()
}

/// The `T::new_empty_named(document, …)` sites of a source, as `(type, literal or `None`)` pairs.
///
/// The second argument is a literal for a site that fixes the element name and an expression for a
/// site that takes it from its caller; both shapes are reported, so neither can hide.
fn named_creation_sites(source: &str) -> Vec<(String, Option<String>)> {
    let pattern = regex::Regex::new(
        r#"(\w+)::new_empty_named\(\s*[A-Za-z_][A-Za-z0-9_]*\s*,\s*(?:"([^"]+)"|([^)\s,]+))\s*\)"#,
    )
    .expect("The named-creation pattern is a valid regular expression.");
    pattern
        .captures_iter(source)
        .map(|it| {
            let type_name = it.get(1).expect("Group 1.").as_str().to_string();
            let literal = it.get(2).map(|it| it.as_str().to_string());
            (type_name, literal)
        })
        .collect()
}

/// The raw name/namespace creation sites of a source, as `(receiver, function)` pairs.
///
/// Two primitives build an element from a name/namespace pair: [`XmlElement::new_qualified`], which
/// declares the namespace on the new element, and `XmlElement::new_qualified_undeclared`, which
/// deliberately does not (the caller declares it once, on the root of the subtree the element is
/// part of). Both are functions of the XML layer that bypass the declared identity of a type, so
/// both are enumerated by this scan, and the function name is part of the site so that a new use of
/// either primitive cannot hide behind an entry made for the other.
fn qualified_creation_sites(source: &str) -> Vec<(String, String)> {
    let pattern = regex::Regex::new(r#"(\w+)::(new_qualified(?:_undeclared)?)\("#)
        .expect("The qualified-creation pattern is a valid regular expression.");
    pattern
        .captures_iter(source)
        .map(|it| {
            (
                it.get(1).expect("Group 1.").as_str().to_string(),
                it.get(2).expect("Group 2.").as_str().to_string(),
            )
        })
        .collect()
}

/// The reason an identity-derived creation site is a defect, or `None` if it is fine.
fn identity_creation_defect(type_name: &str) -> Option<String> {
    if !identities().iter().any(|(it, ..)| *it == type_name) {
        return Some(format!(
            "{type_name} is created through an identity constructor but declares no identity"
        ));
    }
    if !has_constructor(type_name) {
        return Some(format!(
            "{type_name} is created through an identity constructor but declares none"
        ));
    }
    None
}

/// The reason an explicit-name creation site is a defect, or `None` if it is fine.
fn named_creation_defect(type_name: &str, literal: Option<&str>) -> Option<String> {
    if !EXPLICIT_NAME_CREATION_ALLOW_LIST
        .iter()
        .any(|(it, _)| *it == type_name)
    {
        return Some(format!(
            "{type_name} creates its element with an explicit name and is not in \
             EXPLICIT_NAME_CREATION_ALLOW_LIST"
        ));
    }
    match literal {
        Some(literal) if !declares(type_name, literal) => Some(format!(
            "{type_name} is created as <{literal}>, which its declaration does not recognize"
        )),
        _ => None,
    }
}

/// Every wrapper type in the tree declares an identity, and the table knows exactly those types.
///
/// The identity of a type is a declaration next to the type, so nothing in the compiler ties the
/// two together: a wrapper added without an `#[sbml_object(..)]` attribute would simply have no
/// identity, and the row-driven tests above would not notice because they iterate the table. This
/// check reads the source instead, so the table and the tree have to agree.
#[test]
fn every_wrapper_type_declares_an_identity() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut derives = 0usize;
    let mut missing = Vec::new();
    for path in rust_sources(&root) {
        let source = std::fs::read_to_string(&path).expect("A readable Rust source.");
        let lines = source.lines().collect::<Vec<_>>();
        for (index, line) in lines.iter().enumerate() {
            if !line.starts_with("#[derive(") || !line.contains("XmlWrapper") {
                continue;
            }
            derives += 1;
            let next = lines[index + 1..].iter().find(|it| !it.trim().is_empty());
            match next {
                Some(next) if next.starts_with("#[sbml_object(") => {}
                _ => missing.push(format!("{}:{}", path.display(), index + 1)),
            }
        }
    }
    assert!(
        missing.is_empty(),
        "A `#[derive(XmlWrapper)]` type does not declare its identity:\n{}",
        missing.join("\n")
    );
    assert_eq!(
        derives,
        identities().len(),
        "The tree declares {derives} wrapper types but the identity table has {} rows.",
        identities().len()
    );
}

#[test]
fn the_creation_paths_of_the_crate_are_enumerated() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");

    let mut read_pairs = 0usize;
    let mut identity_sites = 0usize;
    let mut named_sites = BTreeSet::new();
    let mut qualified_sites = BTreeSet::new();
    let mut undocumented = Vec::new();

    for path in rust_sources(&root) {
        let relative = path
            .strip_prefix(&root)
            .expect("The path is inside the source tree.");
        if is_test_source(relative) {
            // Test sources: they build elements to exercise failures, so they are not part of the
            // surface this check pins.
            continue;
        }
        // The allowlist uses repository paths with forward slashes on every platform.
        let short = relative
            .iter()
            .map(|part| part.to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        let source = strip_test_modules(&strip_line_comments(
            &std::fs::read_to_string(&path).expect("A readable Rust source."),
        ));

        // (a) The element name of a single child accessor: `-> ...SbmlChild<T> { ...("name") }`.
        for (type_name, literal) in child_accessors(&source) {
            if TYPES_WITHOUT_IDENTITY.contains(&type_name.as_str()) {
                continue;
            }
            read_pairs += 1;
            if !identities().iter().any(|(it, ..)| *it == type_name) {
                undocumented.push(format!(
                    "{short}: <{literal}> is read into {type_name}, which declares no identity"
                ));
            } else if !declares(&type_name, &literal) {
                undocumented.push(format!("{short}: {type_name} is read from <{literal}>"));
            }
        }

        // (b) The identity-derived creation sites: the type must have an identity and a constructor.
        for type_name in identity_creation_sites(&source) {
            identity_sites += 1;
            if let Some(defect) = identity_creation_defect(&type_name) {
                undocumented.push(format!("{short}: {defect}"));
            }
        }

        // (c) The explicit-name creation sites: set equality against the allow-list below.
        for (type_name, literal) in named_creation_sites(&source) {
            if let Some(defect) = named_creation_defect(&type_name, literal.as_deref()) {
                undocumented.push(format!("{short}: {defect}"));
            }
            named_sites.insert(type_name);
        }

        // (d) The raw name/namespace pairs: set equality against the allow-list below.
        for (receiver, function) in qualified_creation_sites(&source) {
            qualified_sites.insert((short.clone(), receiver, function));
        }
    }

    assert!(
        undocumented.is_empty(),
        "The crate creates or reads an element in a way its declaration does not describe:\n{}",
        undocumented.join("\n")
    );
    assert_eq!(
        named_sites,
        EXPLICIT_NAME_CREATION_ALLOW_LIST
            .iter()
            .map(|(it, _)| it.to_string())
            .collect::<BTreeSet<_>>(),
        "The set of explicit-name creation sites changed: migrate the site to the identity-derived \
         constructor, or add it to EXPLICIT_NAME_CREATION_ALLOW_LIST with a justification."
    );
    assert_eq!(
        qualified_sites,
        NEW_QUALIFIED_ALLOW_LIST
            .iter()
            .map(|(file, receiver, function, _reason)| (
                file.to_string(),
                receiver.to_string(),
                function.to_string()
            ))
            .collect::<BTreeSet<_>>(),
        "An element is built from a name/namespace pair of its own outside the allowed site: use a \
         constructor, or add the site to NEW_QUALIFIED_ALLOW_LIST with a justification."
    );
    // The scans must actually have found the sites they are supposed to check, otherwise they would
    // pass vacuously.
    // The counts are pinned rather than floored: the scan has to see every site it is supposed to
    // check, and a floor of 8 (or 45) would stay green if a refactor dropped most of them.
    assert_eq!(
        read_pairs, 33,
        "The child-accessor scan found {read_pairs} sites instead of 33: a changed count is either          a new accessor (add it to the pins and to the identity table) or a lost one. The two          sites the comp package added are `SBase::replaced_by` (a default method of the trait, so          every SBML object reads it) and `SBaseRef::s_base_ref` (the recursive reference); its          list-typed sibling `SBase::replaced_elements` is not a single-child accessor and is          covered by the creation scan instead. The Distributions package adds one:          `SBase::uncertainty`, the single child of the draft schema of the package, whose          release writes the same element in a list (`SBase::uncertainties`), which the          scan does not count."
    );
    assert_eq!(
        identity_sites, 83,
        "The creation scan found {identity_sites} identity-derived creation sites instead of 83: a          changed count is either a new constructor or a site that stopped deriving its element from          its identity. The count was 50 while only `xml/xml_object/tests.rs` was skipped by name; the          scan now skips every test source - a `tests.rs` sibling or a `tests/` directory - so the one site          of `math/tests.rs` no longer takes part in it. The comp package added eight sites, one per          typed constructor, the groups package two (`Group` and `Member`), the req package one          (`ChangedMath`), the Distributions package five and the Dynamic Structures package two, one          per typed constructor; the Arrays package adds two more (`Dimension` and `Index`)."
    );
}

/// The scanners and the two verdicts above have to be able to *see* a wrong site, otherwise the pin
/// they implement is vacuous. This test feeds them a planted fragment and checks every verdict.
#[test]
fn the_creation_scanners_reject_planted_sites() {
    // The planted fragment names the namespaces through the constants, so the scan is exercised on
    // the same shapes the crate itself writes.
    let planted = &format!(
        r#"
        let a = Species::new_empty(document);
        let b = NotAType::new_empty(document);
        let c = FluxObjective::new_empty_named(document, "wrongName");
        let d = AbstractRule::new_empty_named(document, tag_name);
        let e = XmlElement::new_qualified(document, "species", {NS_SBML_CORE:?});
        let f = XmlElement::new_qualified_undeclared(document, "apply", {NS_MATHML:?});
    "#
    );

    // A document handle under another name must be seen as well, or a caller could step around the
    // scan by renaming the argument.
    let renamed = r#"
        let other = document.clone();
        let f = GraphicalObject::new_empty(other);
        let g = GraphicalObject::new_empty_named(other, "graphObject");
    "#;
    assert_eq!(identity_creation_sites(renamed), ["GraphicalObject"]);
    assert_eq!(
        named_creation_sites(renamed),
        vec![(
            "GraphicalObject".to_string(),
            Some("graphObject".to_string())
        )]
    );
    assert!(named_creation_defect("GraphicalObject", Some("graphObject")).is_some());

    assert_eq!(identity_creation_sites(planted), ["Species", "NotAType"]);
    assert_eq!(
        named_creation_sites(planted),
        vec![
            ("FluxObjective".to_string(), Some("wrongName".to_string())),
            ("AbstractRule".to_string(), None),
        ]
    );
    assert_eq!(
        qualified_creation_sites(planted),
        vec![
            ("XmlElement".to_string(), "new_qualified".to_string()),
            (
                "XmlElement".to_string(),
                "new_qualified_undeclared".to_string()
            ),
        ]
    );

    // A type with an identity is fine; one without is a defect.
    assert_eq!(identity_creation_defect("Species"), None);
    assert!(identity_creation_defect("NotAType").is_some());
    assert!(identity_creation_defect("Association").is_some());

    // An unexplained explicit-name site is a defect, and so is a literal the declaration does not
    // recognize; the allow-listed one is only fine when its literal is a declared name.
    assert!(named_creation_defect("FluxObjective", Some("wrongName")).is_some());
    assert_eq!(named_creation_defect("AbstractRule", None), None);
    assert_eq!(
        named_creation_defect("AbstractRule", Some("rateRule")),
        None
    );
    assert!(named_creation_defect("AbstractRule", Some("curveSegment")).is_some());

    // The same holds for the raw name/namespace pair, and the function is part of the site: an
    // entry made for `new_qualified` does not cover a `new_qualified_undeclared` site.
    assert!(NEW_QUALIFIED_ALLOW_LIST
        .iter()
        .any(|(file, receiver, function, _reason)| {
            *file == "core/sbase.rs" && *receiver == "XmlElement" && *function == "new_qualified"
        }));
    assert!(!NEW_QUALIFIED_ALLOW_LIST
        .iter()
        .any(|(file, _receiver, _function, _reason)| *file == "core/math.rs"));
}

/// Returns `true` if `type_name` declares `literal` as one of its element names.
fn declares(type_name: &str, literal: &str) -> bool {
    identities()
        .iter()
        .find(|(it, ..)| *it == type_name)
        .is_some_and(|(_, _, names, _)| names.contains(&literal))
}

/// The `(type name, has a constructor)` table, so the source scan can ask about a type by name.
macro_rules! constructor_lookup {
    ($($type:ty),* $(,)?) => {
        vec![
            $(
                (stringify!($type), <$type as SbmlObject>::CONSTRUCT.is_some()),
            )*
        ]
    };
}

/// Returns `true` if `type_name` has an identity-derived constructor.
fn has_constructor(type_name: &str) -> bool {
    for_each_object_type!(constructor_lookup)
        .iter()
        .find(|(it, _)| *it == type_name)
        .is_some_and(|(_, has_constructor)| *has_constructor)
}

#[test]
fn the_lookup_only_knows_the_wrapper_types() {
    // A guard for the scan above: an element name that belongs to no wrapper type (a list
    // container, a MathML element) must not be reported as recognized, otherwise the scan would
    // accept anything.
    assert!(!declares("Species", "listOfSpecies"));
    assert!(!declares("NotAType", "species"));
    assert!(declares("Species", "species"));
    assert!(has_constructor("Species"));
    assert!(!has_constructor("AbstractRule"));
    assert!(!has_constructor("NotAType"));
}

/// Removes the line comments of a Rust source, including the documentation comments.
///
/// The scan below looks for name literals in the *code*, and the documentation of this crate
/// quotes such literals (and URLs, which a naive scan would also cut in half); cutting every line
/// at its `//` is enough for that and keeps the scan from matching its own examples.
fn strip_line_comments(source: &str) -> String {
    source
        .lines()
        .map(|line| match line.find("//") {
            Some(index) => &line[..index],
            None => line,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The `(type, name)` pairs of the single-child accessors of a Rust source.
///
/// Only the accessors whose child is a single object are considered: for an accessor that returns a
/// list (`...SbmlChild<XmlList<T>>`) the literal names the *list container*, which is not the
/// element name of any wrapper type, and the children of the list are covered by the creation scan
/// and by the specification-cited rows of the table instead.
fn child_accessors(source: &str) -> Vec<(String, String)> {
    let mut result = Vec::new();
    // `pub fn x(&self) -> OptionalSbmlChild<'_, T> { ...("name" ...) }`. The lifetime argument is
    // optional in the pattern: it is the same type either way, and both spellings appear in the
    // crate (a signature that names the lifetime and one that elides it).
    let pattern = regex::Regex::new(
        r#"->\s*(?:Optional|Required)SbmlChild<(?:'_\s*,\s*)?(\w+)>\s*\{(?:[^{}]|\{[^{}]*\})*?[\w:]+\(\s*(?:[^,()]*,\s*)?"([^"]+)""#,
    )
    .expect("The accessor pattern is a valid regular expression.");
    for captures in pattern.captures_iter(source) {
        result.push((
            captures.get(1).expect("Group 1.").as_str().to_string(),
            captures.get(2).expect("Group 2.").as_str().to_string(),
        ));
    }
    result
}

// ---------------------------------------------------------------------------------------------
// The element-name scan
// ---------------------------------------------------------------------------------------------

/// The element names that the object model deliberately has no wrapper for: the SBase payloads are
/// carried as a raw [`XmlElement`], and `message` is the body of a constraint's message.
///
/// Every table entry is written with `extended_sbase_children!(..)`, which prepends `notes` and
/// `annotation`, so these names appear in nearly every row and have to be part of the universe.
const ELEMENT_NAMES_WITHOUT_A_WRAPPER: &[&str] = &["notes", "annotation", "message"];

/// The names that every `SBase`-derived element permits *beside* its own content model.
///
/// `notes` and `annotation` are the payloads of the two `SBase` children of the core; the other five
/// are the extensions of `SBase` itself: the Hierarchical Model Composition package adds a
/// `listOfReplacedElements` and a `replacedBy` (comp, Section 3.1), the Required Elements package a
/// `listOfChangedMaths` (req, Section 3.3) and the Distributions package a `listOfUncertainties` and,
/// in the draft schema of the same package, a single `uncertainty`, so every SBML object may
/// carry them whichever package defines it, and that includes a `listOf*` container. They are
/// permitted beside a container's members rather than inside it, so the list-item rule does not apply
/// to them.
const SBASE_PAYLOAD_NAMES: &[&str] = &[
    "notes",
    "annotation",
    "message",
    "listOfReplacedElements",
    "replacedBy",
    "listOfChangedMaths",
    "listOfUncertainties",
    "uncertainty",
];

/// The lists whose members are legitimately several element kinds, so the item name derived from the
/// list's key does not describe them.
///
/// Each entry cites where the member set comes from. These are not exceptions to the scan: they are
/// the input of its list-item rule, and a member that is *not* in the cited set is still reported.
fn multi_kind_list_members(list: &str) -> &'static [&'static str] {
    match list {
        // sbml-layout.rng, `listOfSubGlyphs.datatype`: graphicalObject | speciesGlyph |
        // compartmentGlyph | textGlyph | generalGlyph | reactionGlyph | referenceGlyph |
        // speciesReferenceGlyph.
        "listOfSubGlyphs" => &[
            "graphicalObject",
            "speciesGlyph",
            "compartmentGlyph",
            "textGlyph",
            "generalGlyph",
            "reactionGlyph",
            "referenceGlyph",
            "speciesReferenceGlyph",
        ],
        // sbml-layout.rng, `listOfAdditionalGraphicalObjects.datatype`: graphicalObject |
        // generalGlyph.
        "listOfAdditionalGraphicalObjects" => &["graphicalObject", "generalGlyph"],
        // SBML L3V2 core, `listOfRules`: one of algebraicRule | assignmentRule | rateRule.
        "listOfRules" => &["algebraicRule", "assignmentRule", "rateRule"],
        // SBML L3V2 core, `listOfReactants` / `listOfProducts`: speciesReference.
        "listOfReactants" | "listOfProducts" => &["speciesReference"],
        // Distributions, the release of the package: a `listOfUncertainties` holds
        // `uncertainty` objects, which is an English plural the singular rules of the candidate
        // derivation cannot produce (`-ies` becomes `-y`). The draft schema of the same package puts
        // the element directly on `SBase` instead; see `crate::distrib`.
        "listOfUncertainties" => &["uncertainty"],
        // Distributions, `listOfUncertParameters`: the container holds the two classes of statistic,
        // and a span is a parameter by inheritance (Distributions Version 1 Release 1, "The
        // `UncertSpan` class").
        "listOfUncertParameters" => &["uncertParameter", "uncertSpan"],
        // SBML L3V2 core, `listOfReactions`: reaction, plus the multi package's
        // `intraSpeciesReaction`, which is a reaction that happens inside one species (multi
        // specification, Section 3.21, `listOfReactions.datatype` of `sbml-multi.rng`).
        "listOfReactions" => &["reaction", "intraSpeciesReaction"],
        // SBML L3V2 core, `listOfModifiers`: modifierSpeciesReference.
        "listOfModifiers" => &["modifierSpeciesReference"],
        // qual specification, `listOfFunctionTerms`: functionTerm* plus exactly one defaultTerm.
        "listOfFunctionTerms" => &["functionTerm", "defaultTerm"],
        // multi specification, `listOfSpeciesTypes`: speciesType | bindingSiteSpeciesType. The key
        // singularizes to `speciesType` as well, so this entry is a pin rather than a repair: it
        // records that the second name is a member the singular does not derive.
        "listOfSpeciesTypes" => &["speciesType", "bindingSiteSpeciesType"],
        // multi specification, `listOfSpeciesFeatures`: speciesFeature | subListOfSpeciesFeatures.
        "listOfSpeciesFeatures" => &["speciesFeature", "subListOfSpeciesFeatures"],
        // multi specification, `listOfSpeciesTypeComponentMapsInProduct`: the key's plural is on
        // `Maps`, so no singular of the whole key is an element name (`speciesTypeComponentMapInProduct`
        // is), and the item name has to be stated.
        "listOfSpeciesTypeComponentMapsInProduct" => &["speciesTypeComponentMapInProduct"],
        // multi specification, `listOfInSpeciesTypeBonds`: the singular of the key is
        // `inSpeciesTypeBond`, which the derivation already produces; this entry is the pin that
        // says so next to the others of the package.
        "listOfInSpeciesTypeBonds" => &["inSpeciesTypeBond"],
        // multi specification, `listOfSpeciesTypeComponentIndexes`: the plural of `Index` is
        // `Indexes`, so the item name (`speciesTypeComponentIndex`) is not a singular of the key.
        "listOfSpeciesTypeComponentIndexes" => &["speciesTypeComponentIndex"],
        // Arrays specification, `listOfIndices`: the plural of `Index` is `Indices`, so the singular
        // the key suggests is `indice`, and the item name is `index`.
        "listOfIndices" => &["index"],
        _ => &[],
    }
}

/// The element names a `listOfX` key is expected to contain: the singular item the specification
/// derives from the key (`listOfTextGlyphs` -> `textGlyph`, `listOfSpecies` -> `species`).
fn list_item_candidates(list: &str) -> BTreeSet<String> {
    let Some(base) = list.strip_prefix("listOf") else {
        return BTreeSet::new();
    };
    let mut candidates = BTreeSet::new();
    for candidate in [base, base.strip_suffix("s").unwrap_or(base)] {
        if let Some((first, rest)) = candidate.split_at_checked(1) {
            let mut lowered = first.to_lowercase();
            lowered.push_str(rest);
            candidates.insert(lowered);
        }
    }
    candidates
}

/// The keys whose children may repeat *without* a list container, so the allowed/unique completeness
/// rule below does not apply to them.
///
/// The fbc specification writes a nested gene product association as `<and>`/`<or>` elements directly
/// inside their parent, so an `<and>` element legitimately holds several `<and>` children and must
/// not be listed as unique.
///
/// The multi package writes a group of features the same way: a `<multi:subListOfSpeciesFeatures>`
/// holds two or more `<multi:speciesFeature>` children directly, with no `listOf` container between
/// them (rule `multi-21216` requires at least two), so its row must permit the repeated child.
///
/// These are the only members of that class, and it is why the recon's disposition table carries a
/// "rule limitation" entry for `and`/`or`: those two keys are handled here rather than by an entry of
/// [`ELEMENT_NAME_EXCEPTIONS`], because their children *are* names the object model knows — what the
/// completeness rule must not require is that they be unique.
/// The Distributions package's two statistic classes are the fourth: an `uncertainty` holds one
/// child per measure, of either class, and the uniqueness the package states is per *kind* of
/// measure (`distrib-20450`, `distrib-20451`), which a per-name row cannot express, so
/// `distrib::validation` counts the kinds.
const REPEATABLE_CHILD_KEYS: &[&str] = &[
    "and",
    "or",
    "subListOfSpeciesFeatures",
    "uncertParameter",
    "uncertSpan",
];

/// The elements whose child *cardinality* is decided by a dedicated check instead of by
/// `UNIQUE_CHILDREN`, with the check that owns it.
///
/// A curve segment is the one entry, and the reason is structural: which of its points it must
/// have exactly once depends on its `xsi:type` (a line segment has `start` and `end`, a cubic
/// bezier also has the two base points), so a single `UNIQUE_CHILDREN` row cannot express it.
/// `layout::validation::curve` reads the discriminator and reports the rule of the variant
/// (`layout-21503` or `layout-21603`), which is why the completeness rule must not demand the row
/// here. Keeping the list explicit keeps the rule strict everywhere else.
const CHILD_CARDINALITY_BY_DEDICATED_RULE: &[&str] = &["curveSegment"];

/// The child *names* whose cardinality a dedicated check owns rather than a `UNIQUE_CHILDREN` row.
///
/// A recursive `SBaseRef` is the entry: the element has two legal spellings of it (`sBaseRef` and
/// the deprecated `sbaseRef`), and `comp-20710` permits a single child across both spellings, which
/// a per-name row cannot express. `comp::validation::check_single_reference` counts the two and
/// reports the rule, which is why the completeness rule must not demand a row here - and why the
/// rows of the five classes derived from `SBaseRef` name neither spelling.
const CHILD_NAMES_WITH_A_DEDICATED_CARDINALITY_RULE: &[&str] = &["sBaseRef", "sbaseRef"];

/// A name in one of the element tables that the scan cannot resolve, with its evidence and the goal
/// that owns the fix.
///
/// The set is asserted for **equality** against what the scan finds: fixing an entry here without
/// removing it fails, and a new unresolved name fails until it is either fixed or listed with
/// evidence. Every entry names G4 as its owner unless the surviving name is not a defect of the
/// table at all.
#[derive(Debug)]
struct NameFinding {
    /// The table the name was found in.
    table: &'static str,
    /// The key of the table row.
    key: &'static str,
    /// The name (`<key>` for the key itself).
    name: &'static str,
    /// Why it is not in the universe.
    reason: &'static str,
    /// Who owns the fix.
    owner: &'static str,
}

/// The element names of the three tables that the universe does not accept, enumerated.
///
/// Four names that were on this list when the scan was written are *fixed* in this unit, and are
/// therefore gone from the tables rather than listed here: `dimension` -> `dimensions` in the
/// `layout` row (the required child is `<layout:dimensions>`), `point` -> `position` in both
/// `boundingBox` rows (a point of a bounding box is `<position>`), the `curveSegments` entry of
/// `listOfCurveSegments` (a container does not constrain its items) and the `listOfObjectives`
/// self-entry of `listOfObjectives`. Each of those fixes was applied only after
/// `scripts/full_corpus_parity.sh` reported the whole corpus byte-identical with it in place.
///
/// The set is **empty** and that is the state to keep it in. Its last member was
/// `REQUIRED_CHILDREN`/`objective`/`listOfFluxObjectives`: the value was a real list container, but
/// not a key of *that* table, so the scan could not accept it. The row that states the container's
/// own requirement (`fbc-20507`, the list must not be empty) made the name a key of the table as
/// well, which is what the scan asks for; the exception went with it.
const ELEMENT_NAME_EXCEPTIONS: &[NameFinding] = &[];

/// The names a wrapper type of this crate recognizes, plus the name of the document root.
fn element_name_universe() -> BTreeSet<&'static str> {
    let mut result = BTreeSet::new();
    for (_type_name, _primary, names, _namespace) in identities() {
        result.extend(names.iter().copied());
    }
    // The root is a hand-written identity, so it is not a row of the table above.
    result.insert(<Sbml as SbmlObject>::ELEMENT_NAME);
    result
}

/// The three element-name tables of `src/constants/element.rs`, as `(table, key, values)` rows.
fn element_name_tables() -> Vec<(&'static str, &'static str, Vec<&'static str>)> {
    use crate::constants::element::{ALLOWED_CHILDREN, REQUIRED_CHILDREN, UNIQUE_CHILDREN};
    let mut result = Vec::new();
    for (table, entries) in [
        (
            "REQUIRED_CHILDREN",
            REQUIRED_CHILDREN
                .entries()
                .map(|(key, values)| (*key, values.to_vec()))
                .collect::<Vec<_>>(),
        ),
        (
            "ALLOWED_CHILDREN",
            ALLOWED_CHILDREN
                .entries()
                .map(|(key, values)| (*key, values.to_vec()))
                .collect::<Vec<_>>(),
        ),
        (
            "UNIQUE_CHILDREN",
            UNIQUE_CHILDREN
                .entries()
                .map(|(key, values)| (*key, values.to_vec()))
                .collect::<Vec<_>>(),
        ),
    ] {
        for (key, values) in entries {
            result.push((table, key, values));
        }
    }
    result
}

/// One finding of the element-name scan: the table, the row key, the name and the reason.
type NameScanFinding = (&'static str, &'static str, &'static str, &'static str);

/// The numbers of a scan over one table: how many keys and how many values it looked at.
type NameScanCounts = BTreeMap<&'static str, (usize, usize)>;

/// The scan itself: every key and every value of the three tables against the universe, plus the
/// list-item rule and the allowed/unique completeness rule.
///
/// Returns the findings, the number of checks it made and the per-table counts, so the test can
/// assert all three.
fn scan_element_names() -> (Vec<NameScanFinding>, usize, NameScanCounts) {
    let universe = element_name_universe();
    let tables = element_name_tables();
    let unique: BTreeMap<&str, Vec<&str>> = tables
        .iter()
        .filter(|(table, ..)| *table == "UNIQUE_CHILDREN")
        .map(|(_, key, values)| (*key, values.clone()))
        .collect();

    let mut findings = Vec::new();
    let mut checked = 0usize;
    let mut counts: BTreeMap<&'static str, (usize, usize)> = BTreeMap::new();
    for (table, key, values) in &tables {
        let (table, key, values) = (*table, *key, values.clone());
        let keys_of_table = tables
            .iter()
            .filter(|(other, ..)| *other == table)
            .map(|(_, key, _)| *key)
            .collect::<BTreeSet<_>>();
        let entry = counts.entry(table).or_default();
        entry.0 += 1;
        checked += 1;

        // The key rule.
        if !universe.contains(key)
            && !ELEMENT_NAMES_WITHOUT_A_WRAPPER.contains(&key)
            && !key.starts_with("listOf")
        {
            findings.push((table, key, "<key>", "names no element of the crate"));
        }

        for value in values.iter().copied() {
            entry.1 += 1;
            checked += 1;
            if SBASE_PAYLOAD_NAMES.contains(&value) {
                // Permitted beside the element's own content model rather than inside it, so
                // neither the universe rule nor the list-item rule has anything to say about it in
                // this row.
                continue;
            }
            let container_of_same_table =
                value.starts_with("listOf") && keys_of_table.contains(value) && value != key;
            if universe.contains(value) || ELEMENT_NAMES_WITHOUT_A_WRAPPER.contains(&value) {
                // A name of the object model, or an SBase payload.
            } else if value.starts_with("listOf") {
                if value == key {
                    findings.push((
                        table,
                        key,
                        value,
                        "self-containment: a list cannot contain itself",
                    ));
                } else if !keys_of_table.contains(value) {
                    findings.push((
                        table,
                        key,
                        value,
                        "list container that is no key of this table",
                    ));
                }
            } else {
                findings.push((
                    table,
                    key,
                    value,
                    "not a wrapper name, not an SBase payload name",
                ));
            }

            // The list-item rule: the members of a list container have to be the list's own item
            // (or one of its cited kinds).
            if key.starts_with("listOf") {
                let mut expected = list_item_candidates(key);
                expected.extend(multi_kind_list_members(key).iter().map(|it| it.to_string()));
                if !expected.contains(value) && !container_of_same_table {
                    findings.push((
                        table,
                        key,
                        value,
                        "not a member of the list whose key names it",
                    ));
                }
            }
        }

        // The completeness rule: a child that is allowed in a non-list element must be unique
        // there, or the table is missing an entry (which would let a second copy of the child pass
        // silently). It is evaluated once per key, from the ALLOWED table, and its findings are
        // attributed to that table.
        if table == "ALLOWED_CHILDREN"
            && !key.starts_with("listOf")
            && !REPEATABLE_CHILD_KEYS.contains(&key)
            && !CHILD_CARDINALITY_BY_DEDICATED_RULE.contains(&key)
        {
            let unique_here = unique.get(key);
            for child in values.iter() {
                if REPEATABLE_CHILD_KEYS.contains(child)
                    || CHILD_NAMES_WITH_A_DEDICATED_CARDINALITY_RULE.contains(child)
                {
                    continue;
                }
                if !unique_here.is_some_and(|it| it.contains(child)) {
                    findings.push((
                        "ALLOWED_CHILDREN",
                        key,
                        child,
                        "allowed but not unique in this element",
                    ));
                }
            }
        }
    }

    // The findings are deduplicated: a name can fail two rules (the value rule and the item rule),
    // and the disposition table is per name.
    let findings = findings
        .into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    (findings, checked, counts)
}

#[test]
fn the_element_name_tables_only_use_names_the_crate_knows() {
    let (findings, checked, counts) = scan_element_names();

    // The scan has to have looked at every key and value, otherwise it would be vacuous. The
    // numbers are pinned: 24 keys and 25 values in `REQUIRED_CHILDREN`, 88 keys and 302 values in
    // `ALLOWED_CHILDREN`, 87 keys and 246 values in `UNIQUE_CHILDREN`, and the exception set below
    // is empty (every exception is enumerated and asserted against what the scan finds).
    //
    // Re-measured when the Layout rows of two rules were corrected (`layout-20812`: a
    // `ListOfSubGlyphs` may contain eight kinds of glyph, not one, and it does not *require* a
    // `GraphicalObject`; `layout-21103`: a `ReferenceGlyph` may contain a `Curve` as well as a
    // `BoundingBox`): the eight names that joined `ALLOWED_CHILDREN` (seven in the `ListOfSubGlyphs`
    // row and one in the `ReferenceGlyph` row) and the one row that left `REQUIRED_CHILDREN` are all
    // names the crate already knows, which is what the scan is for, so only the pinned totals move.
    //
    // Re-measured when the Hierarchical Model Composition package's two `SBase` children
    // (`listOfReplacedElements`, `replacedBy`) joined `extended_sbase_children!`: every row built
    // from that macro gains them, so the value counts of `ALLOWED_CHILDREN` and `UNIQUE_CHILDREN`
    // grow by two per row (202 and 200 names), while the key counts do not move. The two names were
    // already in the universe (the package's own rows mention them), so the scan's findings are
    // unchanged. The ten names that left `UNIQUE_CHILDREN` afterwards are the two spellings of the
    // recursive reference on the five classes derived from `SBaseRef`: `comp-20710` permits a
    // single child across both spellings, which a per-name row cannot express, so the comp
    // validation pass counts them and the rows no longer name them.
    //
    // Re-measured when the multi package joined the identity table: its twelve containers add 24
    // keys (two of them in three tables), its classes add their rows, and one requirement left the
    // table in the other direction: the presence half of `multi-21407` (a species feature has a
    // `listOfSpeciesFeatureValues`) is not a `REQUIRED_CHILDREN` row, because the corpus's own pass
    // documents state a feature without the list (`multi-10309-pass-00-01`). The row's two names,
    // its key and its value, are the two the count lost.
    //
    // Re-measured when the typed MathML layer joined the identity table: the 15 declared MathML
    // types grow the *universe* (asserted by the guard below the scan) but none of their names occurs
    // in these three tables — every occurrence of them in `src/constants/element.rs` is in the
    // `MATHML_*` tables, which this scan deliberately does not read, because their universe is the
    // MathML content dictionary rather than the object model. So the counts and the findings are
    // unchanged, and a delta here would mean a MathML name leaked into an SBML table.
    //
    // Re-measured when the Arrays package joined the identity table: its four element names add four
    // keys to each of the three tables, and the two containers the `SBase` macro carries grow every
    // row of all three (that is where the 210 and 313 new values come from); the required-child row of
    // an `index` and its unique `math` add the two small deltas.
    //
    // Re-measured when the Distributions package joined the identity table: its eight element names
    // add eight keys and their values (the two `SBase` children the macro carries grow every row of
    // three tables, which is where most of the 667 new names come from), and `drawFromDistribution`
    // joined the `functionDefinition` row of two tables.
    //
    // Re-measured when the emptiness rule of a flux-objective list (`fbc-20507`) gained its
    // `REQUIRED_CHILDREN` row: the key `listOfFluxObjectives` and the item name `fluxObjective` are
    // the two names the scan checks, and the row is the 47th of the table.
    //
    // Re-measured when the Required Elements rows regained the distrib and arrays children of
    // `SBase` that the child tables' header promises every hand-written row: the eight new
    // allowed-child values and ten new unique-child values are the `listOfChangedMaths`/`changedMath`
    // rows' four regained names and the `listOfUncertainties` row's arrays pair; no key count moved.
    assert_eq!(
        checked, 3392,
        "The element-name scan checked {checked} names instead of 3392."
    );
    assert_eq!(
        counts,
        BTreeMap::from([
            ("REQUIRED_CHILDREN", (47, 48)),
            ("ALLOWED_CHILDREN", (149, 1554)),
            ("UNIQUE_CHILDREN", (148, 1446)),
        ]),
        "The per-table key/value counts changed."
    );

    // The container rule: a list key describes its members, so at least one member name the list
    // rule derives from the key has to be a name the universe knows. A container row with an empty
    // value list, or with values that describe another list, would otherwise pass the scan by
    // describing nothing.
    let universe = element_name_universe();
    let mut containers = 0usize;
    for (table, key, _values) in element_name_tables() {
        if !key.starts_with("listOf") {
            continue;
        }
        containers += 1;
        let mut candidates = list_item_candidates(key);
        candidates.extend(multi_kind_list_members(key).iter().map(|it| it.to_string()));
        assert!(
            candidates
                .iter()
                .any(|candidate| universe.contains(candidate.as_str())),
            "The container [{table}][\"{key}\"] yields no item candidate the universe knows: \
             {candidates:?}"
        );
    }
    // A container key is counted once per table it is a key of, so 141 is 83 plus the comp package's
    // six containers in three tables, the groups package's two (`listOfGroups` in three tables,
    // `listOfMembers` in four), the req package's one (`listOfChangedMaths` in three) and the multi
    // package's twelve (two of them in three tables, the other ten in two).
    //
    // 83 rather than 84 since the `ListOfSubGlyphs` row left `REQUIRED_CHILDREN`: layout-20812 says
    // a `ListOfSubGlyphs` *may* contain eight kinds of glyph, so it has no required child at all and
    // only its `ALLOWED_CHILDREN` row describes it.
    //
    // 148 since the Distributions package joined: its three containers in two or three tables
    // (`listOfUncertainties` in three, `listOfUncertParameters` in four, `listOfDistribInputs` in
    // three) and the `listOfUncertainties` child the `SBase` macro carries in all three tables.
    //
    // 158 since the emptiness rule of a flux-objective list joined `REQUIRED_CHILDREN`: the
    // `listOfFluxObjectives` row of that table is one more key, and its item name is the one the
    // universe knows.
    assert_eq!(
        containers, 158,
        "The container rule saw {containers} `listOf*` keys instead of 158."
    );

    let found = findings
        .iter()
        .map(|(table, key, name, _reason)| (*table, *key, *name))
        .collect::<BTreeSet<_>>();
    let expected = ELEMENT_NAME_EXCEPTIONS
        .iter()
        .map(|it| (it.table, it.key, it.name))
        .collect::<BTreeSet<_>>();
    assert_eq!(
        found,
        expected,
        "The set of element names the universe does not accept changed:\n{}",
        findings
            .iter()
            .map(|(table, key, name, reason)| format!("- [{table}][\"{key}\"] => {name}: {reason}"))
            .collect::<Vec<_>>()
            .join("\n")
    );

    // The keys whose cardinality a dedicated check owns have to be keys of the table the
    // completeness rule reads, and the list is pinned so that a second one cannot be added without
    // saying which check owns it.
    let allowed_keys = element_name_tables()
        .into_iter()
        .filter(|(table, _, _)| *table == "ALLOWED_CHILDREN")
        .map(|(_, key, _)| key)
        .collect::<BTreeSet<_>>();
    assert_eq!(CHILD_CARDINALITY_BY_DEDICATED_RULE, &["curveSegment"]);
    for key in CHILD_CARDINALITY_BY_DEDICATED_RULE {
        assert!(
            allowed_keys.contains(key),
            "The key {key} is not a key of ALLOWED_CHILDREN."
        );
    }

    // Every exception has to say who owns it, so a later reader knows where to look.
    for exception in ELEMENT_NAME_EXCEPTIONS {
        assert!(
            exception.owner.contains("G4") || exception.owner.contains("scan rule"),
            "The exception {exception:?} does not name its owner."
        );
        assert!(
            !exception.reason.is_empty(),
            "The exception {exception:?} carries no evidence."
        );
    }
}

/// A guard for the scan: a name that no wrapper recognizes must not be reported as known, and the
/// universe must contain the names of the crate and the root.
#[test]
fn the_element_name_universe_is_not_empty_and_not_permissive() {
    let universe = element_name_universe();
    assert!(universe.contains("species"));
    assert!(universe.contains("curveSegment"));
    assert!(!universe.contains("notAnElementName"));
    assert!(
        !universe.contains("graphicalObjects"),
        "A plural that no declaration recognizes must not be in the universe."
    );
    // The MathML element names enter the universe through the identity rows of `crate::math`, so the
    // growth is pinned here: a wrapper that is dropped from the table shrinks the universe, which is
    // what makes the element-name scan above able to report it.
    for name in ["apply", "piecewise", "annotation-xml", "csymbol"] {
        assert!(
            universe.contains(name),
            "The declared MathML element <{name}> is missing from the universe."
        );
    }
    // The list-item candidates are what the item rule accepts for a key.
    assert!(list_item_candidates("listOfTextGlyphs").contains("textGlyph"));
    assert!(list_item_candidates("listOfSpecies").contains("species"));
    assert!(list_item_candidates("listOfObjectives").contains("objective"));
    assert!(!list_item_candidates("listOfTextGlyphs").contains("boundingBox"));
    assert!(
        !universe.contains("listOfAdditionalGraphicalObjects"),
        "A list container is not a wrapper element name."
    );
    assert!(multi_kind_list_members("listOfSubGlyphs").contains(&"graphicalObject"));
}

// ---------------------------------------------------------------------------------------------
// The doc-sentence scan
// ---------------------------------------------------------------------------------------------

/// The doc sentence of a typed accessor, as the crate writes it: the XML name of the attribute or
/// child, and the element it is read from.
///
/// The sentence is not cosmetic: the Rust name is a snake_case rendering of the XML name, so the
/// sentence is where a reader learns *which* attribute an accessor exposes - and it is the only place
/// that says so. That is why it has to agree with the code, and this scan is what keeps the two from
/// drifting apart.
const ACCESSOR_DOC: &str =
    r"/// The `([A-Za-z0-9_:]+)` (attribute|child) of this `<([A-Za-z0-9_]+)>` element";

/// The doc sentence of a wrapper type whose element the declaration names on its own.
const WRAPPER_DOC: &str = r"/// The `<([A-Za-z0-9_]+)>` element of the ";

/// The element name a `#[sbml_object(..)]` declaration gives a type: its `name`, or the first of its
/// `names`.
const OBJECT_NAME: &str = r#"#\[sbml_object\(\s*(?:name = "([^"]+)"|names = \["([^"]+)"[^\]]*\])"#;

/// The number of accessor and wrapper sentences the scan has to see.
///
/// A count rather than a floor of one, for the reason the creation scans state: a scan that finds
/// nothing has to fail rather than pass vacuously.
const ACCESSOR_SENTENCES: usize = 190;
const WRAPPER_SENTENCES: usize = 40;

/// Every accessor sentence names the attribute or child its body reads and the element its type
/// declares; every wrapper sentence names the element its declaration declares.
#[test]
fn a_doc_sentence_names_the_xml_name_the_code_actually_uses() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let object_name = regex::Regex::new(OBJECT_NAME).expect("A valid pattern.");
    let accessor_doc = regex::Regex::new(ACCESSOR_DOC).expect("A valid pattern.");
    let wrapper_doc = regex::Regex::new(WRAPPER_DOC).expect("A valid pattern.");
    let accessor_call =
        regex::Regex::new(r#"self\.(\w+)\(\s*(?:[A-Za-z_]+\s*,\s*)?"([A-Za-z0-9_:]+)""#)
            .expect("A valid pattern.");
    let impl_declaration =
        regex::Regex::new(r"^impl(?:<[^>]*>)?\s+(\w+)").expect("A valid pattern.");

    let files = rust_sources(&root)
        .into_iter()
        .map(|path| {
            let source = std::fs::read_to_string(&path).expect("A readable source.");
            (path, source)
        })
        .collect::<Vec<_>>();

    // The element each wrapper type declares, from its own `#[sbml_object(..)]` attribute.
    let mut elements = BTreeMap::new();
    for (_path, source) in files.iter() {
        let lines = source.lines().collect::<Vec<_>>();
        for (index, line) in lines.iter().enumerate() {
            let Some(position) = line.find("pub struct ") else {
                continue;
            };
            let name = line[position + "pub struct ".len()..]
                .chars()
                .take_while(|it| it.is_alphanumeric() || *it == '_')
                .collect::<String>();
            let window = lines[index.saturating_sub(6)..=index].join(" ");
            if let Some(captures) = object_name.captures(&window) {
                let declared = captures
                    .get(1)
                    .or_else(|| captures.get(2))
                    .map(|it| it.as_str().to_string());
                if let Some(declared) = declared {
                    elements.insert(name, declared);
                }
            }
        }
    }
    elements.insert("Sbml".to_string(), "sbml".to_string());

    let mut accessors = 0usize;
    let mut wrappers = 0usize;
    let mut problems = Vec::new();
    for (path, source) in files.iter() {
        let lines = source.lines().collect::<Vec<_>>();
        for (index, line) in lines.iter().enumerate() {
            if let Some(captures) = accessor_doc.captures(line) {
                let documented = captures[1].to_string();
                let element = captures[3].to_string();
                // The accessor is the next line that is neither a doc comment nor an attribute.
                let mut next = index + 1;
                while next < lines.len()
                    && (lines[next].trim_start().starts_with("///")
                        || lines[next].trim_start().starts_with("#[")
                        || lines[next].trim().is_empty())
                {
                    next += 1;
                }
                let body = lines[next..std::cmp::min(next + 6, lines.len())].join("\n");
                let Some(used) = accessor_call.captures(&body) else {
                    problems.push(format!(
                        "{}:{}: the sentence has no accessor call below it",
                        path.display(),
                        index + 1
                    ));
                    continue;
                };
                let owner = (0..=index)
                    .rev()
                    .find_map(|back| impl_declaration.captures(lines[back]))
                    .map(|it| it[1].to_string());
                let declared = owner.as_ref().and_then(|it| elements.get(it)).cloned();
                if used[2] != documented {
                    problems.push(format!(
                        "{}:{}: the sentence says `{documented}`, the body passes `{}`",
                        path.display(),
                        index + 1,
                        &used[2]
                    ));
                } else if declared.as_deref() != Some(element.as_str()) {
                    problems.push(format!(
                        "{}:{}: the sentence says `<{element}>`, `{}` declares `<{}>`",
                        path.display(),
                        index + 1,
                        owner.as_deref().unwrap_or("?"),
                        declared.as_deref().unwrap_or("?")
                    ));
                } else {
                    accessors += 1;
                }
            }
            if let Some(captures) = wrapper_doc.captures(line) {
                let documented = captures[1].to_string();
                let mut next = index;
                while next < lines.len() && !lines[next].contains("pub struct ") {
                    next += 1;
                }
                if next == lines.len() {
                    continue;
                }
                let window = lines[index..=next].join(" ");
                let declared = object_name.captures(&window).and_then(|it| {
                    it.get(1)
                        .or_else(|| it.get(2))
                        .map(|it| it.as_str().to_string())
                });
                if declared.as_deref() == Some(documented.as_str()) {
                    wrappers += 1;
                } else {
                    problems.push(format!(
                        "{}:{}: the sentence says `<{documented}>`, the declaration says `<{}>`",
                        path.display(),
                        index + 1,
                        declared.as_deref().unwrap_or("?")
                    ));
                }
            }
        }
    }

    assert!(
        problems.is_empty(),
        "A doc sentence and the code it documents disagree:\n{}",
        problems.join("\n")
    );
    assert!(
        accessors >= ACCESSOR_SENTENCES,
        "The scan found {accessors} accessor sentence(s), fewer than the {ACCESSOR_SENTENCES} it has \
         to see: a scan that finds nothing has to fail rather than pass vacuously."
    );
    assert!(
        wrappers >= WRAPPER_SENTENCES,
        "The scan found {wrappers} wrapper sentence(s), fewer than the {WRAPPER_SENTENCES} it has to \
         see."
    );
}

/// The element names of the `multi` package: the 26 unique names of `RelaxNG/sbml-multi/sbml-multi.rng`
/// (28 raw, two of them a second spelling of a container) and the reviewed specification's
/// `bindingSiteSpeciesType`, which the schema in this checkout predates.
///
/// The list is written out rather than derived, because the RelaxNG file is not part of the crate:
/// it is the statement of what a package the crate types has to answer for, and the test below fails
/// when a name of it has neither a wrapper type nor a row of the element tables.
const MULTI_ELEMENT_NAMES: &[&str] = &[
    "compartmentReference",
    "inSpeciesTypeBond",
    "intraSpeciesReaction",
    "listOfCompartmentReferences",
    "listOfInSpeciesTypeBonds",
    "listOfOutwardBindingSites",
    "listOfPossibleSpeciesFeatureValues",
    "listOfSpeciesFeatureChanges",
    "listOfSpeciesFeatureTypes",
    "listOfSpeciesFeatureValues",
    "listOfSpeciesFeatures",
    "listOfSpeciesTypeComponentIndexes",
    "listOfSpeciesTypeComponentMapsInProduct",
    "listOfSpeciesTypeInstances",
    "listOfSpeciesTypes",
    "outwardBindingSite",
    "possibleSpeciesFeatureValue",
    "speciesFeature",
    "speciesFeatureChange",
    "speciesFeatureType",
    "speciesFeatureValue",
    "speciesType",
    "speciesTypeComponentIndex",
    "speciesTypeComponentMapInProduct",
    "speciesTypeInstance",
    "subListOfSpeciesFeatures",
    // The reviewed specification's binding site class (Version 1 Release 2, Section 3.8.7).
    "bindingSiteSpeciesType",
];

/// The two names of the schema that the released specification removed and this crate therefore does
/// not type.
///
/// `SpeciesFeatureChange` and its container left the package in Version 1.0.7 (August 2016): the
/// revision history of the released specification says the relations they expressed "can be inferred
/// from the species type component map and the species of the mapped reactant and product"
/// (`sbml-level-3/version-1/multi/spec/latex_src/background.tex`). No document of the corpus writes
/// them. They are named here so that the test's silence about them is a decision rather than an
/// omission.
const MULTI_ELEMENT_NAMES_REMOVED: &[&str] =
    &["speciesFeatureChange", "listOfSpeciesFeatureChanges"];

/// Every element of the `multi` package has a wrapper type or a row of the element tables, and the
/// names it does not have are exactly the two the released specification removed.
///
/// The completeness of a package is a claim of the module documentation, and until this test it was
/// a claim no check repeated: a container whose row was dropped from one of the tables stayed
/// documented, and a type that was renamed left its name in the Open list. This is the per-package
/// counterpart of the element-name scan (which checks the opposite direction: that a row names
/// something the crate knows).
#[test]
fn every_element_name_of_the_multi_package_is_typed_or_tabulated() {
    use crate::constants::element::{
        ALLOWED_ATTRIBUTES, ALLOWED_CHILDREN, ATTRIBUTE_TYPES, REQUIRED_ATTRIBUTES,
        REQUIRED_CHILDREN, UNIQUE_CHILDREN,
    };

    // The element names the wrapper types declare.
    let mut declared = identities()
        .iter()
        .flat_map(|(_, _, names, _)| names.iter().copied())
        .collect::<BTreeSet<&str>>();
    // The element names of the child tables: the items of a container, the children of a class, and
    // the rows' own keys. Only *element* names take part: the values of the three attribute tables
    // are attribute names, and three of the package's element names are also attribute names
    // (`speciesType`, `speciesFeatureType`, `compartmentReference`), so admitting them would let the
    // test pass with the element's type and every one of its rows removed.
    for table in [ALLOWED_CHILDREN, UNIQUE_CHILDREN, REQUIRED_CHILDREN] {
        for (key, values) in table.entries() {
            declared.insert(key);
            declared.extend(values.iter().copied());
        }
    }
    // The rows of the three attribute tables describe an element, so their keys are element names
    // too. `ATTRIBUTE_TYPES` has a different value type from the other two, so it is walked on its
    // own.
    for (key, _values) in ALLOWED_ATTRIBUTES.entries() {
        declared.insert(key);
    }
    for (key, _values) in REQUIRED_ATTRIBUTES.entries() {
        declared.insert(key);
    }
    for (key, _values) in ATTRIBUTE_TYPES.entries() {
        declared.insert(key);
    }

    let absent = MULTI_ELEMENT_NAMES
        .iter()
        .copied()
        .filter(|name| !declared.contains(name))
        .collect::<BTreeSet<_>>();
    assert_eq!(
        absent,
        MULTI_ELEMENT_NAMES_REMOVED
            .iter()
            .copied()
            .collect::<BTreeSet<_>>(),
        "The names of the multi package that have no type and no table row changed."
    );
    // The two lists are disjoint, so the test above cannot pass by listing a name in both.
    for name in MULTI_ELEMENT_NAMES_REMOVED {
        assert!(
            MULTI_ELEMENT_NAMES.contains(name),
            "`{name}` is not a name of the schema this test reads."
        );
    }
}
