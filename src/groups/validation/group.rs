//! The walk of a `<groups:group>` element.
//!
//! The rules about the element itself are table rows: the type check reads its attributes from
//! `constants::element` (the core half under rule `groups-20301`, the package half under
//! `groups-20303`), its children under `groups-20302` and `groups-20304`, and its `kind` under
//! `groups-20305` through the value-rule table. What is left here is the walk: the object is
//! validated as an `SBase` and its members are handed to the same walk, and the type check descends
//! into the members of the list.

use crate::cancellation::CancellationCheck;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::type_check::{type_check_of_list, type_check_problems, CanTypeCheck};
use crate::core::validation::{validate_list_of_objects, SbmlValidable};
use crate::core::{MetaId, SId};
use crate::groups::Group;
use crate::xml::{OptionalXmlChild, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for Group {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        if let Some(list_of_members) = self.members().get() {
            validate_list_of_objects(&list_of_members, issues, identifiers, meta_ids, check)?;
        }
        Ok(())
    }
}

impl CanTypeCheck for Group {
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        issues.extend(type_check_problems(self.xml_element()));
        if let Some(list_of_members) = self.members().get() {
            type_check_of_list(&list_of_members, issues, check)?;
        }
        Ok(())
    }
}
