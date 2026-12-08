//! The document pass behind the package's identifier rule.
//!
//! The rules a reader of one element answers are the checks of the other files of this module and
//! the element tables the type check applies; the one rule that needs the whole model is here, and
//! the walk itself is the pass the two packages with an identifier-union rule share
//! ([`identifier_union_conflicts`]). This file holds the package's half of the contract:
//! the rule text, and the data the walk needs.

use crate::cancellation::CancellationCheck;
use crate::constants::namespaces::NS_QUAL;
use crate::validation::{identifier_union_conflicts, IdentifierUnion};
use crate::xml::XmlElement;
use crate::{SbmlIssue, SbmlResult};

/// ### Rule qual-10301
/// "(Extends validation rule \#10301 in the SBML Level 3 Version 1 Core specification.) Within a
/// `Model` the values of the attributes `id` and `qual:id` on every instance of the following
/// classes of objects must be unique across the set of all `id` and `qual:id` attribute values of
/// all such objects in a model: the `Model` itself, plus all contained `FunctionDefinition`,
/// `Compartment`, `Species`, `Reaction`, `SpeciesReference`, `ModifierSpeciesReference`, `Event`,
/// and `Parameter` objects, plus the `QualitativeSpecies`, `Transition`, `Input` and `Output`
/// objects defined by the Qualitative Models package." (`apdx-validation.tex` of the package's
/// specification, rule `qual-10301`.)
///
/// The first half of that union is the core rule's, and the core walk reports it (`10301`, on the
/// nine classes its own version names - the class list is a property of the document's version,
/// which is why this pass resolves it the same way the core walk does). This pass is the second
/// half: it collects the `qual:id` of the four classes the rule names, reports the package's rule
/// on the later element of every colliding pair in which at least one side is a Qual object, and
/// reports nothing for a collision of two core identifiers, which the core walk already owns.
/// Neither rule can fire on the other's identifiers: the core walk's class lists name core
/// classes only, and this pass reads no `id` a Qual object carries outside `qual:id`.
///
/// Called once per document from [`crate::validation::validate_package_rules`], next to the other
/// packages' document passes.
pub(crate) fn validate_qual(
    root: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    // The walk finds the collisions; this module reports them, because the rule id - and the
    // severity the crate's rule table attaches to it - are the package's to register, next to
    // the rule text above.
    for conflict in identifier_union_conflicts(root, &QUAL_IDENTIFIERS, check)? {
        issues.push(SbmlIssue::new(
            QUAL_10301,
            &conflict.element,
            conflict.message,
        ));
    }
    Ok(())
}

/// The id of the rule this pass reports: the constructor of an issue resolves it against the
/// crate's rule table, so the id is written where the rule is.
const QUAL_10301: &str = "qual-10301";

/// The data of [`validate_qual`]: the four classes the rule names, in the namespace the package
/// resolves through [`NS_QUAL`].
const QUAL_IDENTIFIERS: IdentifierUnion = IdentifierUnion {
    prefix: NS_QUAL.0,
    classes: &["qualitativeSpecies", "transition", "input", "output"],
    package: "Qualitative Models",
};
