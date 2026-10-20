//! The walk of a `<groups:member>` element, and the one rule about it that is not a table row.
//!
//! The attributes of the element are read by the type check from `constants::element` (the core half
//! under rule `groups-20401`, the package half under `groups-20403`), its children under
//! `groups-20402`, and the syntax of its two references under `groups-20407` and `groups-20408`
//! through the value-rule table. What is left is the *pair*: the package says a member must name its
//! target through exactly one of `groups:idRef` and `groups:metaIdRef`, which no whitelist of
//! permitted attributes can state.

use crate::cancellation::CancellationCheck;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::type_check::CanTypeCheck;
use crate::core::validation::SbmlValidable;
use crate::core::{MetaId, SId};
use crate::groups::Member;
use crate::xml::{XmlProperty, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for Member {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        apply_rule_groups_20403(self, issues);
        Ok(())
    }
}

impl CanTypeCheck for Member {}

/// ### Rule groups-20403
/// "A `Member` object may have the optional attributes `groups:id` and `groups:name` and must have a
/// value for one (and exactly one) of the attributes `groups:idRef` and `groups:metaIdRef`. No other
/// attributes from the SBML Level 3 Groups namespaces are permitted on a `Member` object."
///
/// The permitted set is the package-rule row of this class; this function is the "one, and exactly
/// one" half. The two alternatives are exclusive because the package uses two names for two kinds of
/// identifier rather than one name with two meanings: an `SId` of the model and an XML `ID`.
///
/// A member that names both, and a member that names neither, break the same rule, so both get one
/// report under `groups-20403`; a member that carries a reference whose *value* is wrong is the
/// business of the syntax rules (`groups-20407`, `groups-20408`) and of the resolution rules
/// (`groups-20405`, `groups-20406`), which is why this check only asks whether the attributes are
/// present.
fn apply_rule_groups_20403(member: &Member, issues: &mut Vec<SbmlIssue>) {
    let has_id_ref = member.id_ref().get_raw().is_some();
    let has_meta_id_ref = member.meta_id_ref().get_raw().is_some();
    let message = match (has_id_ref, has_meta_id_ref) {
        (true, false) | (false, true) => return,
        (true, true) => {
            "This <member> names its target twice, through 'groups:idRef' and through \
                         'groups:metaIdRef'; the package permits exactly one of the two. (Rule \
                         groups-20403.)"
        }
        (false, false) => {
            "This <member> names no target: it has a value for neither \
                           'groups:idRef' nor 'groups:metaIdRef', and the package requires exactly \
                           one of the two. (Rule groups-20403.)"
        }
    };
    issues.push(SbmlIssue::new(
        "groups-20403",
        member.xml_element(),
        message.to_string(),
    ));
}
