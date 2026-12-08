use crate::cancellation::CancellationCheck;
use crate::constraint::fbc_reaction::FbcReaction;
use crate::core::sbase::SbmlUtils;
use crate::core::validation::type_check::{type_check_problems, CanTypeCheck};
use crate::core::validation::SbmlValidable;
use crate::core::{MetaId, Parameter, SBase, SId, SpeciesReference};
use crate::xml::{OptionalXmlChild, RequiredXmlProperty, XmlProperty, XmlSubtype, XmlWrapper};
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
        // The raw value, not the typed one: a bound whose value is not an identifier names no
        // parameter either, and the typed read answers `None` for it, which would make the rule
        // silent (`syntactic/fbc-20703/fbc-20703-fail-01-01-fbc-20705-...` writes a bound of `64`).
        if let Some(lower_bound) = self.lower_flux_bound().get_raw() {
            apply_rule_fbc_flux_bound(
                self,
                issues,
                &lower_bound,
                "fbc-20705",
                "fbc:lowerFluxBound",
            );
        }

        if let Some(upper_bound) = self.upper_flux_bound().get_raw() {
            apply_rule_fbc_flux_bound(
                self,
                issues,
                &upper_bound,
                "fbc-20706",
                "fbc:upperFluxBound",
            );
        }

        // The read is the safe one the flux objective's own check uses (there in
        // `crate::constraint::validation::flux_objective`): the walk reaches a reaction only
        // inside a model, but this is a value pass that reads the model of the document, and a
        // read that panics would turn a missing model into a crash of the whole report.
        let strict = self
            .sbml_root()
            .model()
            .get()
            .and_then(|model| XmlProperty::get_checked(&model.strict()).ok().flatten())
            .unwrap_or(false);
        if strict {
            let mut initial_assignments_sid: HashSet<SId> = HashSet::new();
            // The symbols of every initial assignment of the model, collected once and before any
            // question is asked about them: rule fbc-20710 asks whether one of them names a bound
            // parameter, rule fbc-20716 whether one of them names a species reference, and a scan
            // that collected them while it was answering one of the two questions would lose the
            // symbols that follow its first answer. The read is the checked one because a reaction
            // collects the symbols of *other* objects: an initial assignment without its `symbol`
            // attribute is reported and skipped by its own guard, and that must not turn this
            // reaction's report into a crash.
            if let Some(model) = self.sbml_root().model().get() {
                if let Some(initial_assignments) = model.initial_assignments().get() {
                    initial_assignments_sid = initial_assignments
                        .iter()
                        .filter_map(|it| XmlProperty::get_checked(&it.symbol()).ok().flatten())
                        .collect();
                }
            }

            if !self.lower_flux_bound().is_set() || !self.upper_flux_bound().is_set() {
                let message = "When attribute [strict] is set to true the attributes [lowerFluxBound] and [upperFluxBound] have to be set".to_string();
                issues.push(SbmlIssue::new("fbc-20707", self, message))
            } else {
                // The two bound values are read with the checked read as well: a bound this crate
                // does not read as an identifier names no parameter, which is the same situation
                // as a bound that names nothing, and `apply_rule_fbc_flux_bound` has reported it
                // above.
                let lower_bound_parameter = XmlProperty::get_checked(&self.lower_flux_bound())
                    .ok()
                    .flatten()
                    .and_then(|it| self.find_by_sid::<Parameter>(&it));
                let Some(lower_bound_parameter) = lower_bound_parameter else {
                    // An unresolved bound is rule fbc-20705's or fbc-20706's report, which
                    // `apply_rule_fbc_flux_bound` has already made above; the rules about the
                    // *parameter* a bound names have no parameter to speak about.
                    return validate_strict_references(self, &initial_assignments_sid, issues);
                };
                let upper_bound_parameter = XmlProperty::get_checked(&self.upper_flux_bound())
                    .ok()
                    .flatten()
                    .and_then(|it| self.find_by_sid::<Parameter>(&it));
                let Some(upper_bound_parameter) = upper_bound_parameter else {
                    return validate_strict_references(self, &initial_assignments_sid, issues);
                };

                // Every read of the two bound parameters is the *checked* one, for the reason the
                // `strict` read above states: this is a value pass that reads objects of other
                // elements, and the element-local guard of `SbmlValidable::validate` has run for the
                // parameter itself, not for the reaction that reads it. A `constant` or a `value`
                // the element's own type check reports is therefore reported there and not here,
                // and a rule that cannot read what it needs stays silent instead of aborting the
                // report. (`fbc-20709` is the one exception in the other direction: an *unset*
                // `value` is legal for the core and is exactly what that rule is about.)
                let lower_constant = XmlProperty::get_checked(&lower_bound_parameter.constant())
                    .ok()
                    .flatten();
                let upper_constant = XmlProperty::get_checked(&upper_bound_parameter.constant())
                    .ok()
                    .flatten();
                if lower_constant == Some(false) || upper_constant == Some(false) {
                    let message = "When attribute [strict] is set to true the bounds parameters have to be constant".to_string();
                    issues.push(SbmlIssue::new("fbc-20708", self, message))
                }

                let lower_value = XmlProperty::get_checked(&lower_bound_parameter.value())
                    .ok()
                    .flatten();
                let upper_value = XmlProperty::get_checked(&upper_bound_parameter.value())
                    .ok()
                    .flatten();
                let is_nan = |it: Option<f64>| it.is_some_and(f64::is_nan);
                if !lower_bound_parameter.value().is_set()
                    || !upper_bound_parameter.value().is_set()
                    || is_nan(lower_value)
                    || is_nan(upper_value)
                {
                    let message = "When attribute [strict] is set to true the <parameter> elements referenced by the bounds have to have a value, which can not be NaN".to_string();
                    issues.push(SbmlIssue::new("fbc-20709", self, message))
                } else if let (Some(lower_value), Some(upper_value)) = (lower_value, upper_value) {
                    if lower_value.is_infinite() && !lower_value.is_sign_negative() {
                        // Rule fbc-20711 is about the value `INF`, not about either infinity: a lower
                        // bound of `-INF` is the most permissive bound there is, and the SBML test suite
                        // has a pass document that sets it (`fbc-20711-pass-00-01-sev1-l3v1.xml`). The
                        // sibling rule fbc-20712 is about `-INF` on the upper bound, and the sign test
                        // below is the same one this rule needs.
                        let message = "When attribute [strict] is set to true the [lowerFluxBound] value can not be INF".to_string();
                        issues.push(SbmlIssue::new("fbc-20711", self, message))
                    } else if upper_value.is_infinite() && upper_value.is_sign_negative() {
                        let message = "When attribute [strict] is set to true the [upperFluxBound] value can not be -INF".to_string();
                        issues.push(SbmlIssue::new("fbc-20712", self, message))
                    } else if lower_value > upper_value {
                        let message = "When attribute [strict] is set to true the [lowerFluxBound] parameter value must be less than or equal to the [upperFluxBound] parameter value".to_string();
                        issues.push(SbmlIssue::new("fbc-20713", self, message))
                    } else if initial_assignments_sid.contains(&lower_bound_parameter.id().get())
                        || initial_assignments_sid.contains(&upper_bound_parameter.id().get())
                    {
                        let message = "When attribute [strict] is set to true the <parameter> elements referenced by the flux bounds can not be referenced by an <initialAssignment>".to_string();
                        issues.push(SbmlIssue::new("fbc-20710", self, message))
                    }
                }
            }

            validate_strict_references(self, &initial_assignments_sid, issues)?;
        }
        Ok(())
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
        for reference in references.iter() {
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
            // An unset `stoichiometry` has no value at all, which is the case the suite's documents
            // for this rule include (`fbc-20715-fail-01-04` and `-01-05` write a `<speciesReference>`
            // with no attribute): the released sentence names `NaN`, `-INF` and `INF`, libSBML
            // reads an unset value as `NaN`, and the rule's own short message is "Stoichiometry of
            // SpeciesReferences must be real valued when strict". A value that *is* set but does not
            // parse is the syntax rule's report, so it is not counted here.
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
/// The identifier is resolved through `find_by_sid`, which reports the reference as unresolved when
/// the element it finds is not a `Parameter` at all (the suite has documents where the bound names a
/// species, which is a `Parameter`-shaped reference to the wrong class). A value that is not an
/// identifier at all names no parameter either, so it is reported here too: the syntax of the value
/// is rule `fbc-20703`, a rule of its own, and the suite's documents for it expect both reports.
pub(crate) fn apply_rule_fbc_flux_bound(
    element: &FbcReaction,
    issues: &mut Vec<SbmlIssue>,
    sid_ref: &str,
    rule: &'static str,
    attribute: &str,
) {
    let resolves = SId::try_from(sid_ref)
        .ok()
        .and_then(|sid| element.find_by_sid::<Parameter>(&sid))
        .is_some_and(|found| found.xml_element().tag_name() == "parameter");

    if !resolves {
        let message = format!(
            "The value of the attribute [{attribute}] of a <reaction> object must be the \
             identifier of an existing <parameter> object defined in the enclosing <model>."
        );
        issues.push(SbmlIssue::new(rule, element.xml_element(), message))
    }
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
