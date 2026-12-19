use crate::cancellation::CancellationCheck;
use crate::constants::namespaces::URL_MATHML;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::SbmlValidable;
use crate::core::{MetaId, SId};
use crate::math::{Math, MathSymbol};
use crate::qual::terms::{AbstractTerm, DefaultTerm, FunctionTerm};
use crate::xml::{RequiredXmlChild, XmlChild, XmlSubtype, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for AbstractTerm {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        if let Some(term) = DefaultTerm::try_cast_from_super(self) {
            term.validate(issues, identifiers, meta_ids, check)?;
        } else if let Some(term) = FunctionTerm::try_cast_from_super(self) {
            term.validate(issues, identifiers, meta_ids, check)?;
        }
        Ok(())
    }
}

impl SbmlValidable for DefaultTerm {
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

impl SbmlValidable for FunctionTerm {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        // The `SBase` checks a `DefaultTerm` runs, for the other kind of term: the specification
        // permits a `metaid` and an `sboTerm` on a function term (`qual-20801`), so their format
        // and uniqueness rules apply to it exactly as they do to every other object.
        validate_sbase(self, issues, identifiers, meta_ids);
        if self.math().get_raw().is_some() {
            let math = self.math().get();
            math.validate(issues, check)?;
            apply_rule_qual_10202(&math, issues);
        }
        Ok(())
    }
}

/// ### Rule qual-10202
/// "The MathML `math` element in a `FunctionTerm` object should not use the `csymbol` elements
/// `time` and `delay` as these explicitly introduce time into the model. As yet time is not
/// considered within the Qualitative Models package specification." (`apdx-validation.tex`, rule
/// `qual-10202`.)
///
/// The two symbols the rule names are the two of the four SBML symbols of rule 10205 whose meaning
/// is a moment of a simulation: a qualitative model describes levels of species without a clock,
/// so a term whose formula reads the time or a delay has stepped outside what the package models,
/// and the package recommends against it. The core rule 10205 permits both symbols everywhere in
/// a formula, so this is the package's prohibition on top of the core's permission, and the two
/// reports never meet: a formula that uses one of the two symbols earns this rule's report and
/// not the core's.
///
/// The walk is the formula's own content and nothing a `notes` or an `annotation` carries: a
/// `csymbol` written inside the payload of the formula is content of another kind, and the crate
/// does not read it as formula (the same boundary the identifier walks keep). A `csymbol` without
/// a `definitionURL` names no symbol and is not compared; a `csymbol` of another namespace that
/// spells the tag the same way is not a MathML symbol either, and the core rule owns what it is.
fn apply_rule_qual_10202(math: &Math, issues: &mut Vec<SbmlIssue>) {
    for child in math
        .xml_element()
        .recursive_child_elements_outside_payload()
    {
        if child.tag_name().as_str() != "csymbol" {
            continue;
        }
        if !child
            .element()
            .namespace()
            .is_some_and(|it| it.uri() == URL_MATHML)
        {
            continue;
        }
        let Some(url) = child.get_attribute("definitionURL") else {
            continue;
        };
        let is_time_or_delay = matches!(
            MathSymbol::from_url(&url),
            Some(MathSymbol::Time) | Some(MathSymbol::Delay)
        );
        if !is_time_or_delay {
            continue;
        }
        let message = format!(
            "The math of this <functionTerm> uses the csymbol '{url}', which introduces time \
             into a model the Qualitative Models package does not give a clock to: the package \
             recommends against the time and delay symbols in a function term. (Rule \
             qual-10202.)"
        );
        issues.push(SbmlIssue::new(QUAL_10202, &child, message));
    }
}

/// The id of the rule [`apply_rule_qual_10202`] reports, written where the rule is.
const QUAL_10202: &str = "qual-10202";
