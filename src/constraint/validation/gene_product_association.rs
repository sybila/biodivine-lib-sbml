use crate::cancellation::CancellationCheck;
use crate::constraint::association::{And, Or};
use crate::constraint::gene_product_association::GeneProductAssociation;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::SbmlValidable;
use crate::core::{MetaId, SId};
use crate::xml::{OptionalXmlChild, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for GeneProductAssociation {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);

        if let Some(gene_product) = self.gene_product_ref().get() {
            gene_product.validate(issues, identifiers, meta_ids, check)?;
        }

        if let Some(and) = self.and().get() {
            And::from(and.xml_element().clone()).validate(issues, identifiers, meta_ids, check)?;
        }

        if let Some(or) = self.or().get() {
            Or::from(or.xml_element().clone()).validate(issues, identifiers, meta_ids, check)?;
        }
        Ok(())
    }
}
