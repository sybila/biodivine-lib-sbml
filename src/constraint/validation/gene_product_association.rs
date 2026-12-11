use crate::cancellation::CancellationCheck;
use crate::constraint::association::{And, Or};
use crate::constraint::gene_product_association::GeneProductAssociation;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::type_check::{type_check_problems, CanTypeCheck};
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

impl CanTypeCheck for GeneProductAssociation {
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        // Check the <geneProductAssociation> itself before checking its operand.
        issues.extend(type_check_problems(self.xml_element()));

        let gene_product = self.gene_product_ref().is_set();
        let and = self.and().is_set();
        let or = self.or().is_set();

        // Rule fbc-20805 states the whole content model as a matter of cardinality ("one and
        // only one of the concrete Association objects"), so the same id answers a document that
        // writes two of them and a document that writes none.
        if [gene_product, and, or].iter().filter(|it| **it).count() != 1 {
            let message =
                "A <geneProductAssociation> must have one and only one of a <geneProductRef>, \
                 an <and> or an <or> element."
                    .to_string();
            issues.push(SbmlIssue::new("fbc-20805", self.xml_element(), message));
            return Ok(());
        }

        if let Some(gene_product) = self.gene_product_ref().get() {
            gene_product.type_check(issues, check)?
        }

        if let Some(and) = self.and().get() {
            And::from(and.xml_element().clone()).type_check(issues, check)?;
        }

        if let Some(or) = self.or().get() {
            Or::from(or.xml_element().clone()).type_check(issues, check)?;
        }
        Ok(())
    }
}
