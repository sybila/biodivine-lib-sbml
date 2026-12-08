use crate::cancellation::CancellationCheck;
use crate::constraint::association::{And, Association, GeneProductRef, Or};
use crate::constraint::GeneProduct;
use crate::core::sbase::SbmlUtils;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::type_check::CanTypeCheck;
use crate::core::validation::SbmlValidable;
use crate::core::{MetaId, SId};
use crate::xml::{XmlProperty, XmlSubtype, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for Association {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        if let Some(association) = GeneProductRef::try_cast_from_super(self) {
            association.validate(issues, identifiers, meta_ids, check)?;
        }

        if let Some(association) = And::try_cast_from_super(self) {
            association.validate(issues, identifiers, meta_ids, check)?;
        }

        if let Some(association) = Or::try_cast_from_super(self) {
            association.validate(issues, identifiers, meta_ids, check)?;
        }
        Ok(())
    }
}

impl CanTypeCheck for Association {
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        if let Some(association) = GeneProductRef::try_cast_from_super(self) {
            association.type_check(issues, check)?;
        }

        if let Some(association) = And::try_cast_from_super(self) {
            association.type_check(issues, check)?;
        }

        if let Some(association) = Or::try_cast_from_super(self) {
            association.type_check(issues, check)?;
        }
        Ok(())
    }
}

impl SbmlValidable for GeneProductRef {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);

        // Rule fbc-20908 resolves the reference, so it needs the attribute's value rather than a
        // converted one: the typed read reports an unconvertible value as "no value" (the property
        // types of this crate do), which would make the rule silent for exactly the documents that
        // break it (`syntactic/fbc-20904/fbc-20904-fail-01-01-fbc-20908-...` writes
        // `fbc:geneProduct="64"`). A value that is not an identifier names no gene product either,
        // so the raw value is what the rule resolves. The *absence* of the attribute is rule
        // fbc-20903, which the type check reports, and the syntax of the value is rule fbc-20904,
        // which this crate does not implement; the suite's document for that rule expects both.
        if let Some(gene_product) = self.gene_product().get_raw() {
            apply_rule_fbc_20908(self, issues, &gene_product);
        }
        Ok(())
    }
}

impl CanTypeCheck for GeneProductRef {}

impl SbmlValidable for And {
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

impl CanTypeCheck for And {}

impl SbmlValidable for Or {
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

impl CanTypeCheck for Or {}

pub(crate) fn apply_rule_fbc_20908(
    element: &GeneProductRef,
    issues: &mut Vec<SbmlIssue>,
    sid_ref: &str,
) {
    let resolves = SId::try_from(sid_ref)
        .ok()
        .and_then(|sid| element.find_by_sid::<GeneProduct>(&sid))
        .is_some_and(|found| found.xml_element().tag_name() == "geneProduct");

    if !resolves {
        let message = "Attribute [geneProduct] does not refer to an existing GeneProduct element!"
            .to_string();
        issues.push(SbmlIssue::new("fbc-20908", element, message))
    }
}
