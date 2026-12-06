//! The namespace that defines each element name the allowed-children tables permit.
//!
//! [`crate::constants::element::ALLOWED_CHILDREN`] is keyed by a child's local name alone, so a
//! permission it grants is a statement about a name, not about an element: a core `<listOfGroups>`
//! satisfies the row that permits a `groups:listOfGroups`, although the core namespace of every
//! Level 3 version defines no such element. This table supplies the missing half: for each name a
//! container may carry, the namespaces that define an element of that name.
//!
//! # Provenance
//!
//! The rows are derived from the schemas in the specification checkout, not from the crate:
//!
//!  * the core rows come from `RelaxNG/sbml-core/*.rng`, which is the Level 3 Version 2 grammar
//!    (`sbml-core-v2.rng` includes it, and the L3V2 core namespace is the one the tables describe);
//!  * the package rows come from `RelaxNG/sbml-<package>/*.rng` for `arrays`, `comp`, `distrib`,
//!    `dyn`, `fbc`, `groups`, `layout`, `multi`, `qual`, `render`, `req` and `spatial`;
//!  * the two names that are both a Level 2 core element and a Level 3 package element
//!    (`listOfSpeciesTypes` and `speciesType`, both `multi`) carry `core_in_level_2`, because the
//!    Level 2 core grammar declares an element of that name and a Level 2 document may write it in
//!    the core namespace. That grammar is `sbml-level-2/version-5/schema/sbml.xsd`, the Level 2
//!    Version 5 XML Schema, because the specification checkout has no Level 2 RelaxNG file
//!    (`RelaxNG/sbml-core/sbml-core-v2.rng` includes the Level 3 Version 2 grammars).
//!
//! Six names the tables permit have no row, because no grammar in the checkout declares them:
//! `bindingSiteSpeciesType` (the `multi` grammar of the checkout is a draft that predates the
//! name the crate types), the four release-shape uncertainty names `listOfUncertParameters`,
//! `listOfUncertainties`, `uncertParameter` and `uncertSpan` (the `distrib` grammar of the
//! checkout predates them), and `math`, which is deliberately absent: a `math` element outside
//! the MathML namespace is reported by rule `10201` and the special case in
//! [`crate::core::validation::type_check::validate_allowed_children`], so a row for it would make
//! one child two reports.
//!
//! Two names are declared by two packages, `boundingBox` and `curve` (`layout` and `render`), and
//! carry both; the render package is not modelled, so its arm never matches today and is recorded
//! rather than dropped.
//!
//! # Maintenance
//!
//! A name a container permits but this table does not know is accepted, which is the behaviour of
//! the check before this table existed. The test `every_permitted_child_name_has_an_owner` fails
//! when a name is added to the permitted-children tables without a row here, so the only way to
//! reach that state is to add the row and the grammar together.

use crate::constants::namespaces::{is_core_namespace, package_of_namespace_url};
use crate::constants::version::LevelVersion;
use phf::{phf_map, Map};

/// The namespaces that define an element of a given name, and whether a Level 2 document may write
/// it in the core namespace.
pub(crate) struct ChildNamespace {
    /// The namespaces that define an element of this name: `""` for the core namespace, otherwise
    /// the prefix of a package.
    pub(crate) owners: &'static [&'static str],
    /// Whether a Level 2 or Level 1 document may write this name in the core namespace.
    pub(crate) core_in_level_2: bool,
}

/// Every element name the allowed-children tables permit, with the namespaces that define it.
pub(crate) static CHILD_NAMESPACES: Map<&str, ChildNamespace> = phf_map! {
    "algebraicRule" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "annotation" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "assignmentRule" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "compartment" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "constraint" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "delay" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "event" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "eventAssignment" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "functionDefinition" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "initialAssignment" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "kineticLaw" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "listOfCompartmentTypes" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "listOfCompartments" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "listOfConstraints" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "listOfEventAssignments" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "listOfEvents" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "listOfFunctionDefinitions" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "listOfInitialAssignments" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "listOfLocalParameters" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "listOfModifiers" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "listOfParameters" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "listOfProducts" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "listOfReactants" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "listOfReactions" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "listOfRules" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "listOfSpecies" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "listOfUnitDefinitions" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "listOfUnits" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "localParameter" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "message" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "model" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "modifierSpeciesReference" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "notes" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "parameter" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "priority" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "rateRule" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "reaction" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "species" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "speciesReference" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "stoichiometryMath" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "trigger" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "unit" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "unitDefinition" => ChildNamespace { owners: &[""], core_in_level_2: false },
    "dimension" => ChildNamespace { owners: &["arrays"], core_in_level_2: false },
    "index" => ChildNamespace { owners: &["arrays"], core_in_level_2: false },
    "listOfDimensions" => ChildNamespace { owners: &["arrays"], core_in_level_2: false },
    "listOfIndices" => ChildNamespace { owners: &["arrays"], core_in_level_2: false },
    "deletion" => ChildNamespace { owners: &["comp"], core_in_level_2: false },
    "externalModelDefinition" => ChildNamespace { owners: &["comp"], core_in_level_2: false },
    "listOfDeletions" => ChildNamespace { owners: &["comp"], core_in_level_2: false },
    "listOfExternalModelDefinitions" => ChildNamespace { owners: &["comp"], core_in_level_2: false },
    "listOfModelDefinitions" => ChildNamespace { owners: &["comp"], core_in_level_2: false },
    "listOfPorts" => ChildNamespace { owners: &["comp"], core_in_level_2: false },
    "listOfReplacedElements" => ChildNamespace { owners: &["comp"], core_in_level_2: false },
    "listOfSubmodels" => ChildNamespace { owners: &["comp"], core_in_level_2: false },
    "modelDefinition" => ChildNamespace { owners: &["comp"], core_in_level_2: false },
    "port" => ChildNamespace { owners: &["comp"], core_in_level_2: false },
    "replacedBy" => ChildNamespace { owners: &["comp"], core_in_level_2: false },
    "replacedElement" => ChildNamespace { owners: &["comp"], core_in_level_2: false },
    "sBaseRef" => ChildNamespace { owners: &["comp"], core_in_level_2: false },
    "sbaseRef" => ChildNamespace { owners: &["comp"], core_in_level_2: false },
    "submodel" => ChildNamespace { owners: &["comp"], core_in_level_2: false },
    "distribInput" => ChildNamespace { owners: &["distrib"], core_in_level_2: false },
    "drawFromDistribution" => ChildNamespace { owners: &["distrib"], core_in_level_2: false },
    "listOfDistribInputs" => ChildNamespace { owners: &["distrib"], core_in_level_2: false },
    "uncertainty" => ChildNamespace { owners: &["distrib"], core_in_level_2: false },
    "dynElement" => ChildNamespace { owners: &["dyn"], core_in_level_2: false },
    "listOfDynElements" => ChildNamespace { owners: &["dyn"], core_in_level_2: false },
    "listOfSpatialComponents" => ChildNamespace { owners: &["dyn"], core_in_level_2: false },
    "spatialComponent" => ChildNamespace { owners: &["dyn"], core_in_level_2: false },
    "and" => ChildNamespace { owners: &["fbc"], core_in_level_2: false },
    "fluxObjective" => ChildNamespace { owners: &["fbc"], core_in_level_2: false },
    "geneProduct" => ChildNamespace { owners: &["fbc"], core_in_level_2: false },
    "geneProductAssociation" => ChildNamespace { owners: &["fbc"], core_in_level_2: false },
    "geneProductRef" => ChildNamespace { owners: &["fbc"], core_in_level_2: false },
    "listOfFluxObjectives" => ChildNamespace { owners: &["fbc"], core_in_level_2: false },
    "listOfGeneProducts" => ChildNamespace { owners: &["fbc"], core_in_level_2: false },
    "listOfObjectives" => ChildNamespace { owners: &["fbc"], core_in_level_2: false },
    "objective" => ChildNamespace { owners: &["fbc"], core_in_level_2: false },
    "or" => ChildNamespace { owners: &["fbc"], core_in_level_2: false },
    "group" => ChildNamespace { owners: &["groups"], core_in_level_2: false },
    "listOfGroups" => ChildNamespace { owners: &["groups"], core_in_level_2: false },
    "listOfMembers" => ChildNamespace { owners: &["groups"], core_in_level_2: false },
    "member" => ChildNamespace { owners: &["groups"], core_in_level_2: false },
    "basePoint1" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "basePoint2" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "boundingBox" => ChildNamespace { owners: &["layout", "render"], core_in_level_2: false },
    "compartmentGlyph" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "curve" => ChildNamespace { owners: &["layout", "render"], core_in_level_2: false },
    "curveSegment" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "dimensions" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "end" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "generalGlyph" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "graphicalObject" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "layout" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "listOfAdditionalGraphicalObjects" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "listOfCompartmentGlyphs" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "listOfCurveSegments" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "listOfLayouts" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "listOfReactionGlyphs" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "listOfReferenceGlyphs" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "listOfSpeciesGlyphs" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "listOfSpeciesReferenceGlyphs" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "listOfSubGlyphs" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "listOfTextGlyphs" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "position" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "reactionGlyph" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "referenceGlyph" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "speciesGlyph" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "speciesReferenceGlyph" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "start" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "textGlyph" => ChildNamespace { owners: &["layout"], core_in_level_2: false },
    "compartmentReference" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "inSpeciesTypeBond" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "intraSpeciesReaction" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "listOfCompartmentReferences" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "listOfInSpeciesTypeBonds" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "listOfOutwardBindingSites" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "listOfPossibleSpeciesFeatureValues" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "listOfSpeciesFeatureTypes" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "listOfSpeciesFeatureValues" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "listOfSpeciesFeatures" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "listOfSpeciesTypeComponentIndexes" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "listOfSpeciesTypeComponentMapsInProduct" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "listOfSpeciesTypeInstances" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "listOfSpeciesTypes" => ChildNamespace { owners: &["multi"], core_in_level_2: true },
    "outwardBindingSite" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "possibleSpeciesFeatureValue" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "speciesFeature" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "speciesFeatureType" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "speciesFeatureValue" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "speciesType" => ChildNamespace { owners: &["multi"], core_in_level_2: true },
    "speciesTypeComponentIndex" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "speciesTypeComponentMapInProduct" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "speciesTypeInstance" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "subListOfSpeciesFeatures" => ChildNamespace { owners: &["multi"], core_in_level_2: false },
    "defaultTerm" => ChildNamespace { owners: &["qual"], core_in_level_2: false },
    "functionTerm" => ChildNamespace { owners: &["qual"], core_in_level_2: false },
    "input" => ChildNamespace { owners: &["qual"], core_in_level_2: false },
    "listOfFunctionTerms" => ChildNamespace { owners: &["qual"], core_in_level_2: false },
    "listOfInputs" => ChildNamespace { owners: &["qual"], core_in_level_2: false },
    "listOfOutputs" => ChildNamespace { owners: &["qual"], core_in_level_2: false },
    "listOfQualitativeSpecies" => ChildNamespace { owners: &["qual"], core_in_level_2: false },
    "listOfTransitions" => ChildNamespace { owners: &["qual"], core_in_level_2: false },
    "output" => ChildNamespace { owners: &["qual"], core_in_level_2: false },
    "qualitativeSpecies" => ChildNamespace { owners: &["qual"], core_in_level_2: false },
    "transition" => ChildNamespace { owners: &["qual"], core_in_level_2: false },
    "changedMath" => ChildNamespace { owners: &["req"], core_in_level_2: false },
    "listOfChangedMaths" => ChildNamespace { owners: &["req"], core_in_level_2: false },
};

/// Whether `name` may be written in `namespace_url` in a document of `version`.
///
/// A name the table does not know is accepted: the check this answers for is a check on names, and
/// a name no grammar in the specification checkout declares cannot be placed.
pub(crate) fn permits(name: &str, namespace_url: &str, version: LevelVersion) -> bool {
    let Some(row) = CHILD_NAMESPACES.get(name) else {
        return true;
    };
    if is_core_namespace(namespace_url) {
        row.owners.contains(&"") || (row.core_in_level_2 && version.level() == 2)
    } else {
        package_of_namespace_url(namespace_url)
            .is_some_and(|package| !package.is_empty() && row.owners.contains(&package))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crate::constants::deltas;
    use crate::constants::element::ALLOWED_CHILDREN;
    use crate::constants::version::LevelVersion;

    /// The six names the tables permit that no grammar in the specification checkout declares.
    const NAMES_WITHOUT_A_GRAMMAR: &[&str] = &[
        "bindingSiteSpeciesType",
        "listOfUncertParameters",
        "listOfUncertainties",
        "uncertParameter",
        "uncertSpan",
        "math",
    ];

    /// A name a container permits must have a row here, or the namespace dimension of the check
    /// silently does not apply to it. The set is taken from the tables as the code sees them, over
    /// every version the tables serve, so a name that only a Level 2 delta adds is included.
    #[test]
    fn every_permitted_child_name_has_an_owner() {
        let mut missing = BTreeSet::new();
        for version in [
            LevelVersion::L2V1,
            LevelVersion::L2V2,
            LevelVersion::L2V3,
            LevelVersion::L2V4,
            LevelVersion::L2V5,
            LevelVersion::L3V1,
            LevelVersion::L3V2,
        ] {
            for element in ALLOWED_CHILDREN.keys() {
                if let Some(children) = deltas::allowed_children(element, version) {
                    for child in children.iter() {
                        if super::CHILD_NAMESPACES.get(child).is_none()
                            && !NAMES_WITHOUT_A_GRAMMAR.contains(child)
                        {
                            missing.insert(*child);
                        }
                    }
                }
            }
        }
        assert!(
            missing.is_empty(),
            "these permitted child names have no namespace row: {missing:?}"
        );
    }

    /// The exception list is a measurement, not a dumping ground: every name in it is really absent
    /// from the table, and nothing else is.
    #[test]
    fn the_exception_list_is_exact() {
        let actual: BTreeSet<&str> = NAMES_WITHOUT_A_GRAMMAR.iter().copied().collect();
        assert_eq!(
            actual.len(),
            NAMES_WITHOUT_A_GRAMMAR.len(),
            "duplicate entry"
        );
        for name in &actual {
            assert!(
                super::CHILD_NAMESPACES.get(name).is_none(),
                "{name} has a row and does not belong in the exception list"
            );
        }
    }

    /// The names that are both a Level 2 core element and a Level 3 package element.
    #[test]
    fn the_level_two_names_are_the_measured_ones() {
        let shared: BTreeSet<&str> = super::CHILD_NAMESPACES
            .entries()
            .filter(|(_, row)| row.core_in_level_2)
            .map(|(name, _)| *name)
            .collect();
        assert_eq!(
            shared,
            BTreeSet::from(["listOfSpeciesTypes", "speciesType"]),
            "the Level 2 core names that a Level 3 package also declares"
        );
    }

    /// Every row of the table names a child some permitted-children row permits in some version.
    ///
    /// The test above is the forward direction (a permitted name has a row); this one is the
    /// reverse (a row names a permitted name). A row whose name no table permits is dead weight
    /// that misleads a reader into thinking the name appears somewhere, and one a package drops
    /// from its content model should go with it.
    #[test]
    fn every_row_names_a_permitted_child() {
        let mut permitted: BTreeSet<&str> = BTreeSet::new();
        for version in [
            LevelVersion::L2V1,
            LevelVersion::L2V2,
            LevelVersion::L2V3,
            LevelVersion::L2V4,
            LevelVersion::L2V5,
            LevelVersion::L3V1,
            LevelVersion::L3V2,
        ] {
            for element in ALLOWED_CHILDREN.keys() {
                if let Some(children) = deltas::allowed_children(element, version) {
                    permitted.extend(children.iter().copied());
                }
            }
        }
        for name in super::CHILD_NAMESPACES.keys() {
            assert!(
                permitted.contains(name),
                "`{name}` has a namespace row but no permitted-children row names it in any \
                 modelled version"
            );
        }
        // The size of the table, pinned for the same reason the element tables' sizes are: the
        // loops above iterate whatever the table contains, so a dropped row is invisible to them.
        assert_eq!(
            super::CHILD_NAMESPACES.len(),
            149,
            "the number of child-namespace rows"
        );
    }
}
