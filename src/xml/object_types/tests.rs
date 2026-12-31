//! Tests for the public type registry: completeness against the source, and dispatch.

use crate::constants::namespaces::{NS_LAYOUT, NS_SBML_CORE};
use crate::xml::{
    matching_types, most_specific_type, object_type, object_type_by_path, object_types, Document,
    SbmlObject, XmlElement,
};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn document() -> Document {
    Document::parse_string(r#"<?xml version="1.0" encoding="UTF-8"?><probe/>"#)
        .expect("The probe document is well formed.")
}

fn element(name: &str, namespace: crate::xml::Namespace) -> XmlElement {
    XmlElement::new_qualified(document(), name, namespace)
}

fn element_with_xsi(name: &str, namespace: crate::xml::Namespace, xsi_type: &str) -> XmlElement {
    let element = element(name, namespace);
    crate::xml::set_xsi_type(&element, xsi_type);
    element
}

/// The Rust sources of this crate, in a deterministic order (the same walk the identity
/// tests of `xml_object` use).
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

/// The names of the types declared with `#[sbml_object(..)]` in the source tree.
///
/// The scan is line-based: a declaration on a `///` documentation line is an example, not a
/// type of this crate, and a real declaration is followed by its `pub struct` on a later line.
fn declared_types(root: &Path) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for path in rust_sources(root) {
        let source = std::fs::read_to_string(&path).expect("A readable Rust source.");
        let lines: Vec<&str> = source.lines().collect();
        for (index, line) in lines.iter().enumerate() {
            if line.trim_start().starts_with("///")
                || !line.trim_start().starts_with("#[sbml_object(")
            {
                continue;
            }
            // A multi-name declaration spans several lines (`names = [...]`), and further
            // attributes may follow it, so the struct is a few lines down, not the next one.
            for next in lines[index + 1..].iter().take(20) {
                if let Some(rest) = next.trim_start().strip_prefix("pub struct ") {
                    let name: String = rest
                        .chars()
                        .take_while(|it| it.is_alphanumeric() || *it == '_')
                        .collect();
                    if !name.is_empty() {
                        names.insert(name);
                    }
                    break;
                }
                // Attribute continuation lines are indented; a top-level line that is
                // neither the struct nor another attribute ends the declaration.
                if !next.is_empty()
                    && !next.starts_with(char::is_whitespace)
                    && !next.starts_with('#')
                    && !next.starts_with(')')
                    && !next.starts_with(']')
                {
                    break;
                }
            }
        }
    }
    names
}

#[test]
fn the_registry_covers_every_declared_type_and_only_those() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let declared = declared_types(&root);
    let rows: BTreeSet<&str> = object_types().iter().map(|it| it.type_name()).collect();
    let missing: Vec<_> = declared
        .iter()
        .filter(|name| !rows.contains(name.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "Declared types with no registry row: {missing:?}"
    );
    // The hand-written root is the one row with no `#[sbml_object(..)]` declaration.
    let extra: Vec<_> = rows
        .iter()
        .filter(|name| **name != "Sbml" && !declared.contains(**name))
        .collect();
    assert!(
        extra.is_empty(),
        "Registry rows with no declaration: {extra:?}"
    );
    assert_eq!(
        object_types().len(),
        declared.len() + 1,
        "One row per declared type, plus the `Sbml` root."
    );
}

#[test]
fn registry_type_names_and_paths_are_unique_and_agree() {
    let mut names = BTreeSet::new();
    let mut paths = BTreeSet::new();
    for row in object_types() {
        assert!(
            names.insert(row.type_name()),
            "Duplicate type name {}",
            row.type_name()
        );
        assert!(paths.insert(row.path()), "Duplicate path {}", row.path());
        assert!(
            row.path().ends_with(row.type_name()),
            "{} does not end with its type name",
            row.path()
        );
        assert!(
            !row.element_names().is_empty(),
            "{} declares no element name",
            row.type_name()
        );
        assert_eq!(row.element_name(), row.element_names()[0]);
        assert!(
            row.supertype()
                .is_none_or(|supertype| object_type(supertype).is_some()),
            "The supertype {} of {} is not in the registry",
            row.supertype().unwrap_or("?"),
            row.type_name()
        );
    }
}

#[test]
fn the_registry_supertypes_are_the_xml_subtype_implementations() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut declared: Vec<(String, String)> = Vec::new();
    for path in rust_sources(&root) {
        let source = std::fs::read_to_string(&path).expect("A readable Rust source.");
        for line in source.lines() {
            let line = line.trim_start();
            if let Some(rest) = line.strip_prefix("impl XmlNamedSubtype<") {
                if let Some((supertype, sub)) = rest.split_once("> for ") {
                    let sub = sub.trim_end_matches(" {}").trim();
                    declared.push((sub.to_string(), supertype.to_string()));
                }
            } else if let Some(rest) = line.strip_prefix("impl XmlSubtype<") {
                if let Some((supertype, sub)) = rest.split_once("> for ") {
                    let sub = sub.split_whitespace().next().unwrap_or("").to_string();
                    declared.push((sub, supertype.to_string()));
                }
            }
        }
    }
    declared.sort();
    let mut rows: Vec<(String, String)> = object_types()
        .iter()
        .filter_map(|it| {
            it.supertype()
                .map(|super_| (it.type_name().to_string(), super_.to_string()))
        })
        .collect();
    rows.sort();
    assert_eq!(
        rows, declared,
        "The registry's subtype relation must be exactly the `XmlSubtype` implementations."
    );
}

#[test]
fn registry_rows_read_their_identity_from_the_declaration() {
    use crate::core::Species;
    let species = object_type("Species").expect("Species is in the registry");
    assert_eq!(
        species.element_names(),
        <Species as SbmlObject>::element_names()
    );
    assert_eq!(
        species.namespace(),
        <Species as SbmlObject>::ELEMENT_NAMESPACE
    );
    assert_eq!(species.package(), "core");
    assert_eq!(species.module(), "core");
    assert_eq!(species.path(), "biodivine_lib_sbml::core::Species");
    assert_eq!(species.supertype(), None);
    assert_eq!(species.depth(), 0);

    let bezier = object_type("CubicBezier").expect("CubicBezier is in the registry");
    assert_eq!(bezier.xsi_type(), Some("CubicBezier"));
    assert_eq!(bezier.supertype(), Some("LineSegment"));
    assert_eq!(bezier.depth(), 1);
    assert_eq!(bezier.package(), "layout");

    let fbc = object_type("FbcSpecies").expect("FbcSpecies is in the registry");
    assert_eq!(fbc.package(), "fbc", "the package is the module's package");
    assert_eq!(
        fbc.namespace(),
        NS_SBML_CORE,
        "the element namespace is the core supertype's"
    );
    assert!(fbc.is_package_view());
    assert!(!species.is_package_view());
    assert!(!bezier.is_package_view());

    assert_eq!(
        object_type_by_path("biodivine_lib_sbml::core::Species").map(|it| it.type_name()),
        Some("Species")
    );
    assert!(object_type("NoSuchType").is_none());
    assert!(object_type_by_path("biodivine_lib_sbml::core::NoSuchType").is_none());
}

#[test]
fn dispatch_answers_with_the_most_specific_type() {
    // A plain species is a Species, not the FbcSpecies view over it.
    let species = element("species", NS_SBML_CORE);
    assert_eq!(
        most_specific_type(&species).map(|it| it.type_name()),
        Some("Species")
    );
    let all = matching_types(&species);
    assert_eq!(
        all.iter().map(|it| it.type_name()).collect::<Vec<_>>(),
        ["FbcSpecies", "Species"],
        "matching_types lists the view first (deeper), most_specific_type keeps the supertype"
    );

    // A curve segment is told apart by xsi:type.
    let bezier = element_with_xsi("curveSegment", NS_LAYOUT, "CubicBezier");
    assert_eq!(
        most_specific_type(&bezier).map(|it| it.type_name()),
        Some("CubicBezier")
    );
    let line = element_with_xsi("curveSegment", NS_LAYOUT, "LineSegment");
    assert_eq!(
        most_specific_type(&line).map(|it| it.type_name()),
        Some("LineSegment")
    );
    let untyped = element("curveSegment", NS_LAYOUT);
    assert_eq!(
        most_specific_type(&untyped).map(|it| it.type_name()),
        Some("LineSegment")
    );

    // A glyph is its own class, not GraphicalObject.
    let glyph = element("compartmentGlyph", NS_LAYOUT);
    assert_eq!(
        most_specific_type(&glyph).map(|it| it.type_name()),
        Some("CompartmentGlyph")
    );
    let abstract_glyph = element("graphicalObject", NS_LAYOUT);
    assert_eq!(
        most_specific_type(&abstract_glyph).map(|it| it.type_name()),
        Some("GraphicalObject")
    );

    // Rules: the concrete rule, not AbstractRule.
    let rule = element("assignmentRule", NS_SBML_CORE);
    assert_eq!(
        most_specific_type(&rule).map(|it| it.type_name()),
        Some("AssignmentRule")
    );

    // The document root, in a published root namespace.
    let root = element("sbml", NS_SBML_CORE);
    assert_eq!(
        most_specific_type(&root).map(|it| it.type_name()),
        Some("Sbml")
    );

    // Nothing of the crate accepts an unknown element.
    assert!(most_specific_type(&element("notAnElement", NS_SBML_CORE)).is_none());
    assert!(matching_types(&element("notAnElement", NS_SBML_CORE)).is_empty());
}

#[test]
fn a_row_reports_list_items_through_its_list_item_test() {
    // `matches_list_item` is the list-item half of the identity: a species element is a
    // list item of `Species` (and of the `FbcSpecies` view over it), in any published
    // version of the core namespace, while a foreign element is not.
    let species = object_type("Species").expect("Species is in the registry");
    assert!(species.matches_list_item(&element("species", NS_SBML_CORE)));
    assert!(!species.matches_list_item(&element("compartment", NS_SBML_CORE)));
    let fbc = object_type("FbcSpecies").expect("FbcSpecies is in the registry");
    assert!(fbc.matches_list_item(&element("species", NS_SBML_CORE)));
}

#[test]
fn every_row_depth_is_the_length_of_its_supertype_chain() {
    for row in object_types() {
        let mut expected = 0;
        let mut current = row.supertype();
        while let Some(name) = current {
            expected += 1;
            current = object_type(name).and_then(|it| it.supertype());
        }
        assert_eq!(row.depth(), expected, "the depth of {}", row.type_name());
    }
}

#[test]
fn dispatch_reaches_a_type_through_a_package_view_by_cast_not_by_name() {
    // ModelDefinition has its own element name, so it wins over Model; a plain model
    // is a Model, not a ModelDefinition.
    let definition = element("modelDefinition", crate::constants::namespaces::NS_COMP);
    assert_eq!(
        most_specific_type(&definition).map(|it| it.type_name()),
        Some("ModelDefinition")
    );
    assert_eq!(
        most_specific_type(&element("model", NS_SBML_CORE)).map(|it| it.type_name()),
        Some("Model")
    );
}

#[test]
fn every_constructor_builds_an_element_its_row_accepts() {
    for row in object_types() {
        if !row.has_constructor() {
            continue;
        }
        let built = row
            .new_element(document())
            .unwrap_or_else(|| panic!("{} has a constructor but builds nothing", row.type_name()));
        assert!(
            row.matches(&built),
            "{} built an element its own row rejects: <{}>",
            row.type_name(),
            built.tag_name()
        );
        assert_eq!(built.tag_name(), row.element_name());
    }
    // The supertypes without an element of their own, and the root, have none.
    for name in [
        "AbstractRule",
        "Association",
        "AbstractTerm",
        "SpeciesType",
        "AbstractSpeciesFeature",
        "UncertStatistic",
        "Sbml",
    ] {
        let row = object_type(name).unwrap_or_else(|| panic!("{name} is in the registry"));
        assert!(!row.has_constructor(), "{name} must have no constructor");
        assert!(row.new_element(document()).is_none());
    }
}

#[test]
fn the_registry_is_complete_for_the_dispatch_order() {
    // Every pair of rows that can both match one element is related as subtype and
    // supertype: dispatch never has to choose between unrelated types. The check is
    // over the declared names and namespaces, not over documents.
    fn ancestors(row: &crate::xml::ObjectTypeInfo) -> BTreeSet<&'static str> {
        let mut result = BTreeSet::new();
        let mut current = row.supertype();
        while let Some(name) = current {
            if !result.insert(name) {
                break;
            }
            current = object_type(name).and_then(|it| it.supertype());
        }
        result
    }
    for first in object_types() {
        for second in object_types() {
            if first.type_name() == second.type_name() {
                continue;
            }
            let share = first.element_names().iter().any(|name| {
                second.element_names().contains(name)
                    && (first.namespace().1 == second.namespace().1
                        || first.namespace().1 == crate::URL_SBML_CORE
                            && second.namespace().1 == crate::URL_SBML_CORE)
            });
            if share {
                assert!(
                    ancestors(first).contains(second.type_name())
                        || ancestors(second).contains(first.type_name()),
                    "{} and {} share an element but are not subtype and supertype",
                    first.type_name(),
                    second.type_name()
                );
            }
        }
    }
}

/// Every value of an enumeration's `ALL` spells and parses back.
///
/// This checks the spelling of the values `ALL` lists; it does not check that `ALL` lists
/// every variant. Completeness is pinned independently, against the declarations, by
/// [`every_enumerations_all_lists_every_declared_variant_in_order`].
fn check_all<T>(name: &str, all: &[T])
where
    T: Clone + std::fmt::Debug + std::fmt::Display + PartialEq + crate::xml::XmlPropertyType,
{
    assert!(!all.is_empty(), "{name} has no values");
    let mut seen = BTreeSet::new();
    for value in all {
        let spelling = value.to_string();
        assert!(
            seen.insert(spelling.clone()),
            "{name} spells two values as `{spelling}`"
        );
        let parsed = T::try_get(Some(spelling.as_str())).unwrap_or_else(|error| {
            panic!("{name} does not parse its own spelling `{spelling}`: {error}")
        });
        assert_eq!(
            parsed,
            Some(value.clone()),
            "{name}: `{spelling}` parses back differently"
        );
    }
}

#[test]
fn every_value_of_an_enumerations_all_spells_and_parses_back() {
    use crate::constraint::FbcType;
    use crate::core::BaseUnit;
    use crate::groups::GroupKind;
    use crate::layout::{Role, XsiType};
    use crate::math::CnType;
    use crate::multi::{BindingStatus, Relation, RepresentationType};
    use crate::qual::{Sign, TransitionInputEffect, TransitionOutputEffect};
    check_all("BaseUnit", BaseUnit::ALL);
    check_all("CnType", CnType::ALL);
    check_all("FbcType", FbcType::ALL);
    check_all("GroupKind", GroupKind::ALL);
    check_all("Role", Role::ALL);
    check_all("XsiType", XsiType::ALL);
    check_all("Relation", Relation::ALL);
    check_all("RepresentationType", RepresentationType::ALL);
    check_all("BindingStatus", BindingStatus::ALL);
    check_all("Sign", Sign::ALL);
    check_all("TransitionInputEffect", TransitionInputEffect::ALL);
    check_all("TransitionOutputEffect", TransitionOutputEffect::ALL);
}

/// The variants of `pub enum <name>` in the source tree, in declaration order.
///
/// The scan is line-based, like the declaration scan above: a variant is a line of the
/// form `Variant,` inside the enum body (doc comments and `#[strum(..)]` attributes sit
/// above it), and the body ends at the first `}` in column 0. Exactly one declaration
/// of each enumeration is expected; a second one fails the test rather than merging.
fn declared_variants(root: &Path, name: &str) -> Vec<String> {
    let mut found: Option<Vec<String>> = None;
    for path in rust_sources(root) {
        let source = std::fs::read_to_string(&path).expect("A readable Rust source.");
        let lines: Vec<&str> = source.lines().collect();
        for (index, line) in lines.iter().enumerate() {
            if line.trim() != format!("pub enum {name} {{") {
                continue;
            }
            assert!(found.is_none(), "a second `pub enum {name}` declaration");
            let mut variants = Vec::new();
            for next in &lines[index + 1..] {
                if *next == "}" {
                    break;
                }
                let trimmed = next.trim();
                if trimmed.ends_with(',')
                    && trimmed.len() > 1
                    && trimmed[..trimmed.len() - 1]
                        .chars()
                        .all(|it| it.is_alphanumeric() || it == '_')
                    && trimmed.starts_with(|it: char| it.is_ascii_uppercase())
                {
                    variants.push(trimmed[..trimmed.len() - 1].to_string());
                }
            }
            found = Some(variants);
        }
    }
    found.unwrap_or_else(|| panic!("`pub enum {name}` is not declared in the source tree"))
}

/// The `ALL` of one enumeration, in declaration order, read through `Debug`.
///
/// `Debug` prints the variant name for every one of these enumerations (they all derive
/// it), so the names of `ALL` can be compared with the declaration scan without the
/// test repeating the variant list a third time.
fn check_all_complete<T: std::fmt::Debug>(name: &str, all: &[T], declared: &[String]) {
    let listed: Vec<String> = all.iter().map(|value| format!("{value:?}")).collect();
    assert_eq!(
        listed, declared,
        "The `ALL` of `{name}` must list every declared variant, in declaration order: \
         a variant added without an `ALL` entry would silently vanish from the metadata \
         the binding generators read."
    );
}

#[test]
fn every_enumerations_all_lists_every_declared_variant_in_order() {
    use crate::constraint::FbcType;
    use crate::core::BaseUnit;
    use crate::groups::GroupKind;
    use crate::layout::{Role, XsiType};
    use crate::math::CnType;
    use crate::multi::{BindingStatus, Relation, RepresentationType};
    use crate::qual::{Sign, TransitionInputEffect, TransitionOutputEffect};
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    check_all_complete(
        "BaseUnit",
        BaseUnit::ALL,
        &declared_variants(&root, "BaseUnit"),
    );
    check_all_complete("CnType", CnType::ALL, &declared_variants(&root, "CnType"));
    check_all_complete(
        "FbcType",
        FbcType::ALL,
        &declared_variants(&root, "FbcType"),
    );
    check_all_complete(
        "GroupKind",
        GroupKind::ALL,
        &declared_variants(&root, "GroupKind"),
    );
    check_all_complete("Role", Role::ALL, &declared_variants(&root, "Role"));
    check_all_complete(
        "XsiType",
        XsiType::ALL,
        &declared_variants(&root, "XsiType"),
    );
    check_all_complete(
        "Relation",
        Relation::ALL,
        &declared_variants(&root, "Relation"),
    );
    check_all_complete(
        "RepresentationType",
        RepresentationType::ALL,
        &declared_variants(&root, "RepresentationType"),
    );
    check_all_complete(
        "BindingStatus",
        BindingStatus::ALL,
        &declared_variants(&root, "BindingStatus"),
    );
    check_all_complete("Sign", Sign::ALL, &declared_variants(&root, "Sign"));
    check_all_complete(
        "TransitionInputEffect",
        TransitionInputEffect::ALL,
        &declared_variants(&root, "TransitionInputEffect"),
    );
    check_all_complete(
        "TransitionOutputEffect",
        TransitionOutputEffect::ALL,
        &declared_variants(&root, "TransitionOutputEffect"),
    );
}
