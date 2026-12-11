use crate::cancellation::CancellationCheck;
use crate::constraint::GeneProduct;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::type_check::CanTypeCheck;
use crate::core::validation::SbmlValidable;
use crate::core::{MetaId, SId};
use crate::validation::check_reference;
use crate::xml::OptionalXmlProperty;
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for GeneProduct {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);

        if let Some(associated_species) = self.associated_species().get() {
            apply_rule_fbc_21207(self, issues, associated_species)
        }
        Ok(())
    }
}

impl CanTypeCheck for GeneProduct {}

pub(crate) fn apply_rule_fbc_21207(
    element: &GeneProduct,
    issues: &mut Vec<SbmlIssue>,
    sid_ref: SId,
) {
    // The rule asks for the identifier "of an existing Species object", and an element of another
    // class that carries the same identifier is not one. The sibling resolution rules of the
    // package (fbc-20908, fbc-20705 and fbc-20706) resolve their references through the model's
    // typed lists instead and keep their own resolution.
    check_reference(
        element,
        sid_ref.as_str(),
        "id",
        &["species"],
        "fbc-21207",
        "Attribute [associatedSpecies] does not refer to an existing Species element!",
        issues,
    );
}
