//! Tests for the declared object identities, and for the hand-written tables and texts that name
//! elements.
//!
//! The identity, equality and constructor checks run over every wrapper type of
//! `for_each_object_type!`. Nothing in the compiler ties that list, the element tables, the child
//! slots of the type-check walk or the documentation of an accessor to the declarations, so the
//! scans at the end of the file compare them.

use crate::arrays::{Dimension, Index};
use crate::comp::{
    Deletion, ExternalModelDefinition, ModelDefinition, Port, ReplacedBy, ReplacedElement,
    SBaseRef, Submodel,
};
use crate::constants::namespaces::{NS_FBC, NS_HTML, NS_LAYOUT, NS_SBML_CORE, URL_XSI};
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
    Document, Namespace, OptionalXmlChild, RequiredXmlChild, RequiredXmlProperty, SbmlObject,
    XmlChildDefault, XmlDefault, XmlElement, XmlProperty, XmlWrapper,
};
use crate::Sbml;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The names of all wrapper types of this crate, in one place, so that the checks below cannot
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

/// Whether `url` is the namespace of the core, of MathML or of a package the crate models.
fn is_modelled_namespace(url: &str) -> bool {
    use crate::constants::namespaces::{
        is_core_namespace, is_package_namespace_of, modelled_package_prefixes, URL_MATHML,
    };
    is_core_namespace(url)
        || url == URL_MATHML
        || modelled_package_prefixes()
            .iter()
            .any(|package| is_package_namespace_of(url, package))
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
                    is_modelled_namespace(namespace.1),
                    "{} declares the namespace '{}', which the crate does not model.",
                    type_name,
                    namespace.1
                );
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

/// Every wrapper type compares by its element: two wrappers of one element are equal, and two
/// elements of the same name are not, whatever they contain.
macro_rules! check_equality_row {
    ($($type:ty),* $(,)?) => {
        $(
            {
                fn is_eq<T: Eq>() {}
                is_eq::<$type>();
                let document = Sbml::default();
                let new = || {
                    XmlElement::new_qualified(
                        document.root().document(),
                        <$type as SbmlObject>::ELEMENT_NAME,
                        <$type as SbmlObject>::ELEMENT_NAMESPACE,
                    )
                };
                let element = new();
                let first = <$type>::from(element.clone());
                let second = <$type>::from(element);
                let other = <$type>::from(new());
                let type_name = stringify!($type);
                assert_eq!(first, second, "{type_name}: one element, two wrappers");
                assert_ne!(first, other, "{type_name}: two elements");
            }
        )*
    };
}

#[test]
fn every_wrapper_type_compares_by_its_element() {
    for_each_object_type!(check_equality_row);
}

/// The two wrappers outside the type table compare the same way: the container by its root, and a
/// list by its list element, whatever its item type.
#[test]
fn the_container_and_a_list_compare_by_their_element() {
    let document = Sbml::default();
    assert_eq!(document, document.clone());
    assert_ne!(document, Sbml::default());

    let model = document.model().get_or_create();
    let species = model.species().get_or_create();
    assert_eq!(
        species,
        model.species().get().expect("The list was just created.")
    );
    let other: crate::xml::XmlList<Species> = crate::xml::XmlList::from(XmlElement::new_qualified(
        document.root().document(),
        "listOfSpecies",
        NS_SBML_CORE,
    ));
    assert_ne!(species, other);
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

/// The types whose element has more than one name, with the evidence for each name.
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

/// Constructs every type that has a constructor and checks the element, and collects the names of the
/// types that have none.
macro_rules! check_constructor_row {
    ($($type:ty),* $(,)?) => {{
        let mut omitted: Vec<&'static str> = Vec::new();
        $(
            match <$type as SbmlObject>::CONSTRUCT {
                Some(construct) => {
                    let value = construct(document());
                    let element = value.xml_element();
                    let type_name = stringify!($type);
                    assert_eq!(
                        element.tag_name(),
                        <$type as SbmlObject>::ELEMENT_NAME,
                        "{type_name}"
                    );
                    assert_eq!(
                        element.namespace_url(),
                        <$type as SbmlObject>::ELEMENT_NAMESPACE.1,
                        "{type_name}"
                    );
                    assert!(value.is_element(), "{type_name}");
                }
                None => omitted.push(stringify!($type)),
            }
        )*
        omitted
    }};
}

/// A constructor builds the element its type declares. The types without one are the supertypes that
/// have no element of their own: their first name is the one of a subtype.
#[test]
fn every_constructor_builds_the_element_of_its_declared_identity() {
    let omitted = for_each_object_type!(check_constructor_row);
    assert_eq!(
        omitted,
        [
            "AbstractRule",
            "Association",
            "AbstractTerm",
            "SpeciesType",
            "AbstractSpeciesFeature",
            "UncertStatistic",
        ]
    );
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
/// changed without the other. None of the eleven types below is one of the creation-path
/// mismatches of the corpus, so the check is meaningful. The layout types are checked
/// separately, in an SBML document: their constructors write package attributes, which need
/// an `<sbml>` root to resolve against.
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
        Unit,
        Constraint,
        KineticLaw,
        Event,
        Trigger,
        Priority,
        Delay,
        AlgebraicRule,
        Math,
        Uncertainty,
    );
}

/// The new defaults carry the fixed values the trait's rule requires: a zero point, a zero
/// bounding box (zero position and zero dimensions) and an uncertainty with nothing to fill in.
/// The layout defaults are built in an SBML document, because their package attributes
/// resolve against the `<sbml>` root.
#[test]
fn the_layout_and_distrib_defaults_carry_their_fixed_values() {
    let sbml = Sbml::default();
    let document = sbml.xml_element().document();

    let point = <Point as XmlDefault>::default(document.clone());
    assert!(<Point as SbmlObject>::matches_element(point.xml_element()));
    assert_eq!(point.x().get(), 0.0);
    assert_eq!(point.y().get(), 0.0);

    let bounding_box = <BoundingBox as XmlDefault>::default(document);
    assert!(<BoundingBox as SbmlObject>::matches_element(
        bounding_box.xml_element()
    ));
    let position = bounding_box.position().get();
    assert_eq!(position.x().get(), 0.0);
    assert_eq!(position.y().get(), 0.0);
    let dimensions = bounding_box.dimensions().get();
    assert_eq!(dimensions.width().get(), 0.0);
    assert_eq!(dimensions.height().get(), 0.0);

    let uncertainty =
        <Uncertainty as XmlDefault>::default(Sbml::default().xml_element().document());
    assert!(uncertainty.uncert_statistics().is_empty());
    assert!(uncertainty.uncert_parameters().get().is_none());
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

// ---------------------------------------------------------------------------------------------
// The element-name scan
// ---------------------------------------------------------------------------------------------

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
/// The Distributions package's two statistic classes are the third case: an `uncertainty` holds one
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

/// The keys and the values of the three child tables are names the crate knows, and the tables agree
/// with each other.
///
///  * A key names an element of the object model or a list container.
///  * A value names an element of the object model, or a container that has a row in the same table.
///  * The row of a container lists only the items the container is named after.
///  * A child that an element other than a container permits is unique there, unless it is one of the
///    repeatable children above; otherwise a second copy of it would pass.
#[test]
fn the_element_name_tables_only_use_names_the_crate_knows() {
    use crate::constants::element::{ALLOWED_CHILDREN, REQUIRED_CHILDREN, UNIQUE_CHILDREN};

    let universe = element_name_universe();
    let mut findings = Vec::new();
    for (table_name, table) in [
        ("REQUIRED_CHILDREN", &REQUIRED_CHILDREN),
        ("ALLOWED_CHILDREN", &ALLOWED_CHILDREN),
        ("UNIQUE_CHILDREN", &UNIQUE_CHILDREN),
    ] {
        assert!(!table.is_empty());
        for (key, values) in table.entries() {
            let mut report = |name: &str, reason: &str| {
                findings.push(format!("{table_name}[{key:?}]: {name}: {reason}"));
            };
            let is_list = key.starts_with("listOf");
            let mut items = list_item_candidates(key);
            items.extend(multi_kind_list_members(key).iter().map(|it| it.to_string()));
            if is_list && !items.iter().any(|item| universe.contains(item.as_str())) {
                report(key, "no element the crate knows is an item of this list");
            }
            if !is_list && !universe.contains(key) {
                report(key, "names no element of the crate");
            }
            // The children of `SBase` are permitted beside the content model of an element.
            for value in values.iter().filter(|it| !SBASE_PAYLOAD_NAMES.contains(it)) {
                let is_container =
                    value.starts_with("listOf") && value != key && table.contains_key(value);
                if !universe.contains(value) && !is_container {
                    report(
                        value,
                        "names no element of the crate and no row of the table",
                    );
                }
                if is_list && !items.contains(*value) && !is_container {
                    report(value, "not an item of this list");
                }
            }
            if table_name != "ALLOWED_CHILDREN"
                || is_list
                || REPEATABLE_CHILD_KEYS.contains(key)
                || CHILD_CARDINALITY_BY_DEDICATED_RULE.contains(key)
            {
                continue;
            }
            for value in values.iter() {
                let is_unique = UNIQUE_CHILDREN
                    .get(key)
                    .is_some_and(|unique| unique.contains(value));
                if !is_unique
                    && !REPEATABLE_CHILD_KEYS.contains(value)
                    && !CHILD_NAMES_WITH_A_DEDICATED_CARDINALITY_RULE.contains(value)
                {
                    report(value, "allowed but not unique in this element");
                }
            }
        }
    }
    assert!(findings.is_empty(), "{}", findings.join("\n"));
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

/// The minimum number of accessor and wrapper sentences the scan has to see.
///
/// A floor, not the measured count: what the check guards is that the scan *sees* the sentences at
/// all - a pattern that stops matching has to fail rather than pass vacuously - while the exact
/// number is a process figure that moves with every accessor the crate adds.
const ACCESSOR_SENTENCES: usize = 10;
const WRAPPER_SENTENCES: usize = 5;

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

/// The recognizer of every wrapper type, by name.
macro_rules! matcher_lookup {
    ($($type:ty),* $(,)?) => {
        vec![
            $(
                (
                    stringify!($type),
                    <$type as SbmlObject>::matches_element as fn(&XmlElement) -> bool,
                ),
            )*
        ]
    };
}

/// Every SBML document of `test-inputs/`, recursively.
fn fixture_documents() -> Vec<PathBuf> {
    fn collect(directory: &Path, into: &mut Vec<PathBuf>) {
        let mut entries = std::fs::read_dir(directory)
            .expect("test-inputs is readable")
            .map(|entry| entry.expect("a directory entry").path())
            .collect::<Vec<_>>();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                collect(&path, into);
            } else if matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("xml" | "sbml")
            ) {
                into.push(path);
            }
        }
    }
    let mut documents = Vec::new();
    collect(Path::new("test-inputs"), &mut documents);
    documents
}

/// The object classes the type-check walk does not visit even below a visited parent, with the
/// reason. A class is here because its element is checked by another pass, not because a row of
/// the walk's child-slot tables is missing.
const CLASSES_OUTSIDE_THE_WALK: &[(&str, &str)] = &[
    (
        "Math",
        "MathML is checked by the math rules of the element that owns it",
    ),
    (
        "ReplacedBy",
        "the comp package's own pass checks the replacement elements",
    ),
    (
        "DrawFromDistribution",
        "the distrib package's own pass checks its elements",
    ),
    (
        "Uncertainty",
        "the distrib package's own pass checks its elements",
    ),
];

/// The list containers the type-check walk does not visit below a visited parent, by tag name,
/// with the reason: each belongs to a package whose own pass checks it.
const CONTAINERS_OUTSIDE_THE_WALK: &[(&str, &str)] = &[
    ("listOfPorts", "the comp package's own pass checks it"),
    (
        "listOfReplacedElements",
        "the comp package's own pass checks it",
    ),
    ("listOfSubmodels", "the comp package's own pass checks it"),
    ("listOfDynElements", "the dyn package's own pass checks it"),
    (
        "listOfSpatialComponents",
        "the dyn package's own pass checks it",
    ),
    ("listOfChangedMaths", "the req package's own pass checks it"),
    (
        "listOfUncertainties",
        "the distrib package's own pass checks it",
    ),
];

/// The child-slot tables of the type-check walk (`crate::core::validation::type_walk`) are written
/// by hand, so a class whose row is forgotten would silently go unchecked. This holds the tables
/// to the object model: in every fixture that validates without an error (a fixture that breaks a
/// content-model rule may put an element where the walk rightly does not look), every element
/// that a wrapper type recognizes, and every `listOf...` container, whose parent the walk reported
/// is reported too, unless its class is one of [`CLASSES_OUTSIDE_THE_WALK`] or its tag one of
/// [`CONTAINERS_OUTSIDE_THE_WALK`] - and every entry listed there occurs in a fixture and is never
/// reported, so the lists stay exact. A new class is guarded once a fixture contains it.
#[test]
fn the_type_check_walk_visits_every_object_below_a_visited_parent() {
    use crate::validation::SbmlIssueSeverity;
    use std::collections::HashSet;
    type Matcher = (&'static str, fn(&XmlElement) -> bool);
    let matchers: Vec<Matcher> = for_each_object_type!(matcher_lookup);
    let outside = CLASSES_OUTSIDE_THE_WALK
        .iter()
        .map(|(name, _)| *name)
        .collect::<BTreeSet<_>>();
    let containers_outside = CONTAINERS_OUTSIDE_THE_WALK
        .iter()
        .map(|(name, _)| *name)
        .collect::<BTreeSet<_>>();
    let mut missed = Vec::new();
    let mut reported_outside = BTreeSet::new();
    let mut seen_outside = BTreeSet::new();
    for path in fixture_documents() {
        let document = Sbml::read_path(path.to_str().unwrap()).unwrap();
        let has_error = document
            .validate()
            .unwrap()
            .iter()
            .any(|issue| issue.severity() == SbmlIssueSeverity::Error);
        if has_error {
            continue;
        }
        let reported = crate::core::validation::type_walk::visited_elements(&document);
        let visited = reported
            .iter()
            .map(|element| element.element().id())
            .collect::<HashSet<_>>();
        for parent in &reported {
            for child in parent.child_elements() {
                let tag = child.tag_name();
                if tag.starts_with("listOf") {
                    let is_visited = visited.contains(&child.element().id());
                    if let Some(listed) = containers_outside.get(tag.as_str()) {
                        seen_outside.insert(*listed);
                        if is_visited {
                            reported_outside.insert(*listed);
                        }
                    } else if !is_visited {
                        missed.push(format!("{tag} in {}", path.display()));
                    }
                }
                for (name, matches) in &matchers {
                    if !matches(&child) {
                        continue;
                    }
                    let is_visited = visited.contains(&child.element().id());
                    if outside.contains(name) {
                        seen_outside.insert(*name);
                        if is_visited {
                            reported_outside.insert(*name);
                        }
                    } else if !is_visited {
                        missed.push(format!("{name} in {}", path.display()));
                    }
                }
            }
        }
    }
    assert!(
        missed.is_empty(),
        "The type-check walk does not reach these objects although it reports their parent; add \
         the child slot to the tables of `type_walk.rs`: {missed:?}"
    );
    assert!(
        reported_outside.is_empty(),
        "These classes are listed as outside the walk but the walk reports them: {reported_outside:?}"
    );
    let listed = outside
        .union(&containers_outside)
        .copied()
        .collect::<BTreeSet<_>>();
    assert_eq!(
        seen_outside,
        listed,
        "Every class listed as outside the walk must occur in a fixture, or the entry proves nothing."
    );
}
