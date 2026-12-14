//! The validation surface of the layer: [`SbmlIssue`], [`RuleInfo`] and the [`rules`] table.
//!
//! The workbench explains every issue it shows with the rule that raised it (workbench spec,
//! section 5.3): the issue carries the rule id, the rule table carries the one-line summary, and
//! [`SbmlIssue::rule_summary`] is the join of the two. The table itself leaves the layer as
//! [`RuleInfo`] rows, so the UI can show what the validator checks — and, through the absence of
//! any row, what it does not.

use biodivine_lib_sbml::{
    RuleDescriptor, RuleKind, RuleSet, SbmlIssue as RustSbmlIssue, SbmlIssueSeverity,
};
use wasm_bindgen::prelude::*;

use crate::element::XmlElement;
use crate::error::ValueFailure;

/// One finding of a validation pass.
///
/// The class wraps the library's `SbmlIssue` and adds the two joins the workbench needs: the rule
/// summary ([`rule_summary`](SbmlIssue::rule_summary)) and the package the rule belongs to
/// ([`rule_package`](SbmlIssue::rule_package), derived from the rule id prefix, the derivation
/// workbench spec section 6.3 describes).
#[wasm_bindgen]
pub struct SbmlIssue {
    inner: Option<RustSbmlIssue>,
}

impl SbmlIssue {
    /// Wraps a library issue.
    pub(crate) fn from_rust(inner: RustSbmlIssue) -> Self {
        Self { inner: Some(inner) }
    }

    fn this(&self) -> Result<&RustSbmlIssue, ValueFailure> {
        match &self.inner {
            Some(inner) => Ok(inner),
            None => Err(ValueFailure::freed("SbmlIssue")),
        }
    }
}

#[wasm_bindgen]
impl SbmlIssue {
    /// Empties the handle; every method of a freed issue throws instead of trapping.
    pub fn free(&mut self) {
        self.inner = None;
    }

    /// The rule id: the specification's rule id for a specification rule, and a word for a
    /// library lint.
    #[wasm_bindgen]
    pub fn rule(&self) -> Result<String, ValueFailure> {
        Ok(self.this()?.rule().to_string())
    }

    /// `"spec"` for a rule of the SBML specification, `"lint"` for a diagnostic the library raises
    /// on its own initiative.
    #[wasm_bindgen]
    pub fn kind(&self) -> Result<String, ValueFailure> {
        Ok(match self.this()?.kind() {
            RuleKind::SpecRule => "spec",
            RuleKind::LibraryLint => "lint",
        }
        .to_string())
    }

    /// `"error"`, `"warning"` or `"info"`.
    #[wasm_bindgen]
    pub fn severity(&self) -> Result<String, ValueFailure> {
        Ok(match self.this()?.severity() {
            SbmlIssueSeverity::Error => "error",
            SbmlIssueSeverity::Warning => "warning",
            SbmlIssueSeverity::Info => "info",
        }
        .to_string())
    }

    /// The human-readable message of the issue.
    #[wasm_bindgen]
    pub fn message(&self) -> Result<String, ValueFailure> {
        Ok(self.this()?.message().to_string())
    }

    /// `true` when further checks on this element were skipped because of an earlier problem
    /// (workbench spec, section 8, F-VALIDATE).
    #[wasm_bindgen(js_name = notValidated)]
    pub fn is_not_validated(&self) -> Result<bool, ValueFailure> {
        Ok(self.this()?.is_not_validated())
    }

    /// The element the issue was found on.
    #[wasm_bindgen]
    pub fn element(&self) -> Result<XmlElement, ValueFailure> {
        Ok(XmlElement::from_rust(
            biodivine_lib_sbml::xml::XmlElement::new(self.this()?.element().clone()),
        ))
    }

    /// The one-line summary of the rule from the rule table, or `null` when the table does not
    /// describe the id (which no issue the library emits can be: the issue constructor refuses an
    /// unregistered id).
    #[wasm_bindgen(js_name = ruleSummary)]
    pub fn rule_summary(&self) -> Result<Option<String>, ValueFailure> {
        Ok(RuleSet::CORE
            .get(self.this()?.rule())
            .map(|descriptor| descriptor.summary.to_string()))
    }

    /// The package the rule belongs to, derived from the rule id prefix: a numeric id is a core
    /// rule (`"core"`), and `fbc-20608` belongs to `"fbc"`. A library lint whose word is not a
    /// package name reports `"core"` too — the derivation is the one workbench spec section 6.3
    /// allows the sys layer to make until `RuleDescriptor` carries the package itself.
    #[wasm_bindgen(js_name = rulePackage)]
    pub fn rule_package(&self) -> Result<String, ValueFailure> {
        Ok(rule_package_of(self.this()?.rule()))
    }
}

/// The package a rule id belongs to, from its prefix (see [`SbmlIssue::rule_package`]).
pub fn rule_package_of(rule: &str) -> String {
    if rule.starts_with(|character: char| character.is_ascii_digit()) {
        return "core".to_string();
    }
    match rule.split_once('-') {
        Some((prefix, _)) => prefix.to_string(),
        None => "core".to_string(),
    }
}

/// One row of the rule table: everything the crate knows about one rule id.
#[wasm_bindgen]
pub struct RuleInfo {
    inner: Option<RuleDescriptor>,
}

impl RuleInfo {
    fn this(&self) -> Result<RuleDescriptor, ValueFailure> {
        match self.inner {
            Some(descriptor) => Ok(descriptor),
            None => Err(ValueFailure::freed("RuleInfo")),
        }
    }
}

#[wasm_bindgen]
impl RuleInfo {
    /// Empties the handle; every method of a freed row throws instead of trapping.
    pub fn free(&mut self) {
        self.inner = None;
    }

    /// The rule id.
    #[wasm_bindgen]
    pub fn id(&self) -> Result<String, ValueFailure> {
        Ok(self.this()?.id.to_string())
    }

    /// `"spec"` or `"lint"`.
    #[wasm_bindgen]
    pub fn kind(&self) -> Result<String, ValueFailure> {
        Ok(match self.this()?.kind {
            RuleKind::SpecRule => "spec",
            RuleKind::LibraryLint => "lint",
        }
        .to_string())
    }

    /// `"error"`, `"warning"` or `"info"`.
    #[wasm_bindgen]
    pub fn severity(&self) -> Result<String, ValueFailure> {
        Ok(match self.this()?.severity {
            SbmlIssueSeverity::Error => "error",
            SbmlIssueSeverity::Warning => "warning",
            SbmlIssueSeverity::Info => "info",
        }
        .to_string())
    }

    /// The one-line summary of the rule, adapted from the SBML specification.
    #[wasm_bindgen]
    pub fn summary(&self) -> Result<String, ValueFailure> {
        Ok(self.this()?.summary.to_string())
    }

    /// The package the rule belongs to (see [`SbmlIssue::rule_package`]).
    #[wasm_bindgen(js_name = rulePackage)]
    pub fn rule_package(&self) -> Result<String, ValueFailure> {
        Ok(rule_package_of(self.this()?.id))
    }
}

/// The complete rule table: every rule id this crate can report, with its kind, severity, summary
/// and package.
///
/// The workbench uses it to explain any rule and to show what the validator checks — and, through
/// the rules that are *not* in the table (unit consistency, modelling practice), what it does not
/// (workbench spec, sections 8 F-OVERVIEW and 1.2).
#[wasm_bindgen(js_name = rules)]
pub fn rules() -> Vec<RuleInfo> {
    RuleSet::CORE
        .rules()
        .iter()
        .copied()
        .map(|descriptor| RuleInfo {
            inner: Some(descriptor),
        })
        .collect()
}
