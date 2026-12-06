use crate::cancellation::CancellationCheck;
use crate::constraint::gene_product_association::GeneProductAssociation;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::type_check::{type_check_of_list, type_check_problems, CanTypeCheck};
use crate::core::validation::{validate_list_of_objects, SbmlValidable};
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
            validate_list_of_objects(&and, issues, identifiers, meta_ids, check)?;
        }

        if let Some(or) = self.or().get() {
            validate_list_of_objects(&or, issues, identifiers, meta_ids, check)?;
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
        // The element's own problems first, whatever its operand is: the element-local checks
        // (an attribute the class does not permit, a repeated operand) are about the
        // `<geneProductAssociation>` itself and not about the operand it holds. The list
        // container reports the element through `type_check_of_list` as well, but that is the
        // *operand's* element, not this one.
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
            if and.len() < 2 {
                let message = "An <and> object must have two or more concrete Association objects."
                    .to_string();
                issues.push(SbmlIssue::new("fbc-21003", self, message))
            } else {
                type_check_of_list(&and, issues, check)?
            }
        }

        if let Some(or) = self.or().get() {
            if or.len() < 2 {
                let message = "An <or> object must have two or more concrete Association objects."
                    .to_string();
                issues.push(SbmlIssue::new("fbc-21103", self, message))
            } else {
                type_check_of_list(&or, issues, check)?
            }
        }
        Ok(())
    }
}
