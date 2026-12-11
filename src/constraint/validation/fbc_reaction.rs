use crate::cancellation::CancellationCheck;
use crate::constraint::fbc_reaction::FbcReaction;
use crate::core::validation::type_check::{type_check_problems, CanTypeCheck};
use crate::core::validation::SbmlValidable;
use crate::core::{InitialAssignment, MetaId, Model, Parameter, SBase, SId, SpeciesReference};
use crate::xml::{OptionalXmlChild, SbmlObject, XmlProperty, XmlSubtype, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for FbcReaction {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        if let Some(gene_product_association) = self.gene_product_association().get() {
            gene_product_association.validate(issues, identifiers, meta_ids, check)?;
        }
        let Some(model) = self.sbml_root().model().get() else {
            return Ok(());
        };
        let lower_bound = self.lower_flux_bound().get_raw();
        let upper_bound = self.upper_flux_bound().get_raw();
        let lower = lower_bound.as_deref().and_then(|value| {
            resolve_flux_bound(
                self,
                &model,
                issues,
                value,
                "fbc-20705",
                "fbc:lowerFluxBound",
            )
        });
        let upper = upper_bound.as_deref().and_then(|value| {
            resolve_flux_bound(
                self,
                &model,
                issues,
                value,
                "fbc-20706",
                "fbc:upperFluxBound",
            )
        });

        if model.strict().get_checked().ok().flatten() == Some(true) {
            let initial_assignments_sid: HashSet<SId> = model
                .initial_assignments()
                .get()
                .into_iter()
                .flat_map(|assignments| assignments.as_vec())
                .filter(|assignment| InitialAssignment::matches_element(assignment.xml_element()))
                .filter_map(|assignment| assignment.symbol().get_checked().ok().flatten())
                .collect();

            if lower_bound.is_none() || upper_bound.is_none() {
                let message = "When attribute [strict] is set to true the attributes [lowerFluxBound] and [upperFluxBound] have to be set";
                issues.push(SbmlIssue::new("fbc-20707", self, message));
            }
            validate_strict_bounds(
                self,
                [lower.as_ref(), upper.as_ref()],
                &initial_assignments_sid,
                issues,
            );
            validate_strict_references(self, &initial_assignments_sid, issues)?;
        }
        Ok(())
    }
}

/// Checks the properties of each resolved bound and compares the values when both can be read.
fn validate_strict_bounds(
    reaction: &FbcReaction,
    bounds: [Option<&Parameter>; 2],
    initial_assignments_sid: &HashSet<SId>,
    issues: &mut Vec<SbmlIssue>,
) {
    // Core type checks report malformed parameter attributes. Keep checking the other bound
    // even if one of the parameters or its attributes could not be read.
    if bounds
        .into_iter()
        .flatten()
        .any(|bound| bound.constant().get_checked().ok().flatten() == Some(false))
    {
        let message =
            "When attribute [strict] is set to true the bounds parameters have to be constant";
        issues.push(SbmlIssue::new("fbc-20708", reaction, message));
    }

    let values =
        bounds.map(|bound| bound.and_then(|bound| bound.value().get_checked().ok().flatten()));
    if bounds.into_iter().zip(values).any(|(bound, value)| {
        bound.is_some_and(|bound| !bound.value().is_set()) || value.is_some_and(f64::is_nan)
    }) {
        let message = "When attribute [strict] is set to true the <parameter> elements referenced by the bounds have to have a value, which can not be NaN";
        issues.push(SbmlIssue::new("fbc-20709", reaction, message));
    }

    let [lower, upper] = values;
    if lower == Some(f64::INFINITY) {
        let message =
            "When attribute [strict] is set to true the [lowerFluxBound] value can not be INF";
        issues.push(SbmlIssue::new("fbc-20711", reaction, message));
    }
    if upper == Some(f64::NEG_INFINITY) {
        let message =
            "When attribute [strict] is set to true the [upperFluxBound] value can not be -INF";
        issues.push(SbmlIssue::new("fbc-20712", reaction, message));
    }
    // A prohibited infinity is already reported above. Compare values that can serve as bounds.
    if lower
        .zip(upper)
        .is_some_and(|(lo, hi)| lo != f64::INFINITY && hi != f64::NEG_INFINITY && lo > hi)
    {
        let message = "When attribute [strict] is set to true the [lowerFluxBound] parameter value must be less than or equal to the [upperFluxBound] parameter value";
        issues.push(SbmlIssue::new("fbc-20713", reaction, message));
    }
    if bounds.into_iter().flatten().any(|bound| {
        bound
            .id()
            .get_checked()
            .ok()
            .flatten()
            .is_some_and(|id| initial_assignments_sid.contains(&id))
    }) {
        let message = "When attribute [strict] is set to true the <parameter> elements referenced by the flux bounds can not be referenced by an <initialAssignment>";
        issues.push(SbmlIssue::new("fbc-20710", reaction, message));
    }
}

/// The three rules about the species references of a strict reaction: the `constant` attribute
/// (fbc-20714), the finiteness of the `stoichiometry` (fbc-20715) and the initial-assignment
/// target (fbc-20716).
///
/// They are a separate step of the strict block because each is a rule of its own in the
/// specification: they are about the references of the reaction rather than about its flux
/// bounds, so they are reported whatever the state of the bounds is (the bound rules above
/// report their own findings, and an unresolved or non-constant bound does not silence them).
///
/// They used to share one report (under fbc-20714) and one short-circuiting iteration, which
/// reported the *first* rule and hid the others: the corpus has a document per rule
/// (`fbc-20714-fail-01-01` has a non-constant reference, `fbc-20715-fail-01-0*` have a
/// non-finite stoichiometry) and each expects its own id. The references are walked once and
/// the two list-level conditions are reported at most once per list, which is the granularity
/// the suite's expectation files use.
fn validate_strict_references(
    reaction: &FbcReaction,
    initial_assignments_sid: &HashSet<SId>,
    issues: &mut Vec<SbmlIssue>,
) -> SbmlResult<()> {
    let reaction = reaction.upcast();
    for references in [reaction.reactants().get(), reaction.products().get()]
        .into_iter()
        .flatten()
    {
        let mut has_non_constant = false;
        let mut has_non_finite_stoichiometry = false;
        for reference in references
            .iter()
            .filter(|reference| SpeciesReference::matches_element(reference.xml_element()))
        {
            apply_rule_fbc_20716(&reference, initial_assignments_sid, issues);
            // Both reads are the checked ones: this walk reaches a species reference through its
            // list rather than through the reference's own `SbmlValidable::validate`, so the guard
            // that skips an element whose type check failed has not run for it, and a missing or
            // malformed `constant` is reported by that element's own check (core rule 21116 for the
            // requirement, the value rule for the syntax). A reference this rule cannot read is
            // therefore not reported here rather than an abort of the whole validation.
            let constant = XmlProperty::get_checked(&reference.constant())
                .ok()
                .flatten();
            has_non_constant |= constant == Some(false);
            // FBC Versions 2 and 3, section 3.3, require an explicit finite stoichiometry on
            // species references in strict models. Core Level 3 supplies no default. The core
            // syntax rule covers a present attribute that does not parse.
            let stoichiometry = XmlProperty::get_checked(&reference.stoichiometry())
                .ok()
                .flatten();
            has_non_finite_stoichiometry |= if reference.stoichiometry().is_set() {
                stoichiometry.is_some_and(|it| !it.is_finite())
            } else {
                true
            };
        }

        if has_non_constant {
            let message = "When attribute [strict] is set to true the [constant] attribute \
                           of <speciesReference> elements have to be set to true."
                .to_string();
            issues.push(SbmlIssue::new("fbc-20714", &reaction, message))
        }

        if has_non_finite_stoichiometry {
            let message = "When attribute [strict] is set to true the [stoichiometry] of \
                           <speciesReference> elements can not be non-finite."
                .to_string();
            issues.push(SbmlIssue::new("fbc-20715", &reaction, message))
        }
    }
    Ok(())
}

impl CanTypeCheck for FbcReaction {
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        // The element itself, once: `Reaction::type_check` delegates the element to this
        // implementation when the reaction is an FBC one, so this is the only place it is reported.
        issues.extend(type_check_problems(self.xml_element()));
        if let Some(gene_product_association) = self.gene_product_association().get() {
            gene_product_association.type_check(issues, check)?;
        }
        Ok(())
    }
}

/// ### Rules fbc-20705 and fbc-20706
///
/// "The value of the attribute `fbc:lowerFluxBound` (`fbc-20705`) / `fbc:upperFluxBound`
/// (`fbc-20706`) of a `Reaction` object must be the identifier of an existing `Parameter` object
/// defined in the enclosing `Model` object."
///
/// The two rules are the same requirement about two attributes, so they share one check and differ
/// only in the rule id and the attribute the message names - which is what makes the report
/// actionable, and what the SBML test suite compares: `fbc-20705-fail-01-01` has a `lowerFluxBound`
/// that names no parameter and `fbc-20706-fail-01-01` an `upperFluxBound` that does, and each
/// document expects the rule of the attribute it breaks.
///
/// Resolve the reference against the core parameters declared directly in the enclosing model's
/// `listOfParameters`. A malformed identifier also fails to resolve.
fn resolve_flux_bound(
    reaction: &FbcReaction,
    model: &Model,
    issues: &mut Vec<SbmlIssue>,
    value: &str,
    rule: &'static str,
    attribute: &str,
) -> Option<Parameter> {
    let parameter = SId::try_from(value).ok().and_then(|id| {
        let parameters = model.parameters().get()?;
        let mut entries = parameters.iter();
        entries.find(|parameter| {
            Parameter::matches_element(parameter.xml_element())
                && parameter.id().get_checked().ok().flatten().as_ref() == Some(&id)
        })
    });
    if parameter.is_none() {
        let message = format!(
            "The value of the attribute [{attribute}] of a <reaction> object must be the \
             identifier of an existing <parameter> object defined in the enclosing <model>."
        );
        issues.push(SbmlIssue::new(rule, reaction, message));
    }
    parameter
}

/// ### Rule fbc-20716
///
/// "When the value of the Model's `fbc:strict` attribute is `true`, the SpeciesReference elements
/// of a Reaction may not be targeted by an InitialAssignment."
///
/// An initial assignment targets an object by its identifier: the rule fires when the `symbol` of
/// one of the model's initial assignments is the `id` of the reference, which is what the
/// specification's own fail documents pin (`fbc-20716-fail-01-01` and `-01-02` both write an
/// `<initialAssignment symbol="a1">` against `<speciesReference id="a1">`). The reference's
/// `species` attribute - the object the reference points *at* - is not the question: an initial
/// assignment that targets a species is legal under the core, and a rule about it would fire on
/// documents the suite expects to pass.
fn apply_rule_fbc_20716(
    element: &SpeciesReference,
    initial_sid: &HashSet<SId>,
    issues: &mut Vec<SbmlIssue>,
) {
    // The checked read, for the same reason as the bounds' values: a reference whose `id` is not
    // an identifier is reported by the type check of its own element, and this rule has nothing to
    // compare it with.
    if XmlProperty::get_checked(&element.id())
        .ok()
        .flatten()
        .is_some_and(|id| initial_sid.contains(&id))
    {
        let message = "When attribute [strict] is set to true the <speciesReference> can not be targeted by an <initialAssignment>.".to_string();
        issues.push(SbmlIssue::new("fbc-20716", element.xml_element(), message))
    }
}
