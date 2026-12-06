use crate::cancellation::CancellationCheck;
use crate::constraint::flux_objective::FluxObjective;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::type_check::{type_check_problems, CanTypeCheck};
use crate::core::validation::SbmlValidable;
use crate::core::{MetaId, SBase, SId};
use crate::xml::{OptionalXmlChild, XmlProperty, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for FluxObjective {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        Ok(())
    }
}

impl CanTypeCheck for FluxObjective {
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        issues.extend(type_check_problems(self.xml_element()));

        // This runs in the type-check pass, which reaches every element, so the two required
        // attributes are read without the panic of `get`: a missing or malformed `fbc:strict` or
        // `fbc:coefficient` is reported by the type check of its own element, and the rule only
        // runs on readable values.
        let strict = self
            .sbml_root()
            .model()
            .get()
            .and_then(|model| XmlProperty::get_checked(&model.strict()).ok().flatten())
            .unwrap_or(false);
        let coefficient = XmlProperty::get_checked(&self.coefficient()).ok().flatten();
        if let (true, Some(coefficient)) = (strict, coefficient) {
            // Rule fbc-20608 names the three values the coefficient may not have ("NaN, -INF or
            // INF"), which is the NaN test and the infinity test and nothing more: the sign of an
            // infinity is already covered by the infinity test, on both bounds alike.
            if coefficient.is_nan() || coefficient.is_infinite() {
                let message = "When attribute [strict] on the element of <model> is set to true the [coefficient] can not be NaN, -INF or INF".to_string();
                issues.push(SbmlIssue::new("fbc-20608", self, message))
            }
        }
        Ok(())
    }
}
