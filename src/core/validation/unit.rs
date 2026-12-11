use crate::cancellation::CancellationCheck;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::type_check::CanTypeCheck;
use crate::core::validation::SbmlValidable;
use crate::core::{MetaId, SId, Unit};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

// Rule 20410, "the value of `kind` must be one of the base units", is not checked here: it is a
// typed-attribute read of the type check (`crate::core::validation::type_check`), because
// `Unit::kind` is a `RequiredSbmlProperty<BaseUnit>` whose read fails on any other value. The
// element table types the attribute (`base_unit`) and `crate::constants::attribute_type_rules`
// names the rule, and the read is the version-aware one: the set of base units is a version delta
// (`crate::constants::deltas::ATTRIBUTE_VALUE_DELTAS`).

impl SbmlValidable for Unit {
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

impl CanTypeCheck for Unit {}
