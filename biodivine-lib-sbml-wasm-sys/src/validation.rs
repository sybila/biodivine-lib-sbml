//! The validation surface of the layer: [`SbmlIssue`], [`RuleInfo`] and the [`rules`] table.
//!
//! The workbench explains every issue it shows with the rule that raised it (workbench spec,
//! section 5.3): the issue carries the rule id, the rule table carries the one-line summary, and
//! [`SbmlIssue::rule_summary`] is the join of the two. The table itself leaves the layer as
//! [`RuleInfo`] rows, so the UI can show what the validator checks — and, through the absence of
//! any row, what it does not.

use biodivine_lib_sbml::{
    RuleCategory, RuleDescriptor, RuleKind, RuleSet, SbmlIssue as RustSbmlIssue,
    SbmlIssueSeverity, ValidationProfile as RustValidationProfile,
};
use wasm_bindgen::prelude::*;

use crate::element::XmlElement;
use crate::error::ValueFailure;

/// One finding of a validation pass.
///
/// The class wraps the library's `SbmlIssue` and adds the two joins the workbench needs: the rule
/// summary ([`rule_summary`](SbmlIssue::rule_summary)) and the package the rule belongs to
/// ([`rule_package`](SbmlIssue::rule_package), the rule table's own statement since the library
/// carries it; `"lint"` for a rule that belongs to no package).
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

impl SbmlIssue {
    /// Empties the handle, for a Rust caller: every later method fails with the
    /// `SbmlFreedError` instead of trapping. It is not exported: JavaScript's `free()` is the
    /// one `wasm-bindgen` generates, which releases the object.
    pub fn free(&mut self) {
        self.inner = None;
    }
}

#[wasm_bindgen]
impl SbmlIssue {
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

    /// What kind of requirement the rule that found the issue states: `"validation"`,
    /// `"consistency"`, `"modeling"` or `"diagnostic"` (the spelling the library's
    /// `RuleCategory` gives the kind).
    #[wasm_bindgen]
    pub fn category(&self) -> Result<String, ValueFailure> {
        Ok(self.this()?.category().to_string())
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

    /// The package the rule belongs to: the rule table's own statement
    /// ([`RuleDescriptor::package`]) — `"core"` for the core rules and a package prefix for the
    /// rules of a package. A library lint belongs to no package (the table states `None` for
    /// it), and the layer reports it as `"lint"`, the same word the issue's [`kind`](Self::kind)
    /// uses. An id the table does not describe — a rule an extension injected through
    /// `validate_with` — falls back to the rule id prefix ([`rule_package_of`]).
    #[wasm_bindgen(js_name = rulePackage)]
    pub fn rule_package(&self) -> Result<String, ValueFailure> {
        let issue = self.this()?;
        Ok(package_bucket(
            RuleSet::CORE.get(issue.rule()).copied(),
            issue.rule(),
        ))
    }
}

/// The JavaScript bucket of a rule's package: the table's own statement ([`RuleDescriptor::package`]),
/// with `"lint"` for a rule that belongs to no package and the prefix derivation
/// ([`rule_package_of`]) for an id the table does not describe.
fn package_bucket(descriptor: Option<RuleDescriptor>, rule: &str) -> String {
    match descriptor {
        Some(descriptor) => descriptor
            .package
            .map(str::to_string)
            .unwrap_or_else(|| "lint".to_string()),
        None => rule_package_of(rule),
    }
}

/// The package a rule id belongs to, from its prefix.
///
/// This is the fallback of [`SbmlIssue::rule_package`] and [`RuleInfo::rule_package`], for the id
/// of a rule the crate's table does not describe (an extension's injected rule): every id of the
/// table is answered by the table itself, whose package statement agrees with this derivation
/// (the library's table test holds the two together). A numeric id is a core rule (`"core"`),
/// `fbc-20608` belongs to `"fbc"`, and anything else reports `"core"`.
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

impl RuleInfo {
    /// Empties the handle, for a Rust caller: every later method fails with the
    /// `SbmlFreedError` instead of trapping. It is not exported: JavaScript's `free()` is the
    /// one `wasm-bindgen` generates, which releases the object.
    pub fn free(&mut self) {
        self.inner = None;
    }
}

#[wasm_bindgen]
impl RuleInfo {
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

    /// What kind of requirement the rule states: `"validation"`, `"consistency"`,
    /// `"modeling"` or `"diagnostic"` (see [`SbmlIssue::category`]).
    #[wasm_bindgen]
    pub fn category(&self) -> Result<String, ValueFailure> {
        Ok(self.this()?.category.to_string())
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

    /// The package the rule belongs to (see [`SbmlIssue::rule_package`]): the table's own
    /// statement, `"lint"` for a rule that belongs to no package.
    #[wasm_bindgen(js_name = rulePackage)]
    pub fn rule_package(&self) -> Result<String, ValueFailure> {
        let descriptor = self.this()?;
        Ok(package_bucket(Some(descriptor), descriptor.id))
    }
}

/// The complete rule table: every rule id this crate can report, with its kind, category,
/// severity, summary and package.
///
/// The workbench uses it to explain any rule and to show what the validator checks — and, through
/// the rules that are *not* in the table, what it does not (workbench spec, sections 8 F-OVERVIEW
/// and 1.2). The standard's consistency and modeling-practice rules join the table as the
/// coverage stages land; each row states its [`RuleCategory`](biodivine_lib_sbml::RuleCategory),
/// and a [`ValidationProfile`] selects which of them a validation report carries.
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

/// The rule selection a validation run reports: [`SbmlDocument::validateProfile`]
/// (`SbmlDocument` in `src/document.rs`) takes.
///
/// The three named profiles are the vocabulary - `ValidationProfile.complete()` reports every
/// rule, `ValidationProfile.recommended()` (what `SbmlDocument.validate()` runs with) leaves out
/// the undeclared-unit rules, and `ValidationProfile.validity()` reports the validity rules and
/// the diagnostics only - and the `withCategory`, `withoutCategory`, `withRule` and `withoutRule`
/// methods narrow or widen a profile, returning the next one. A category is one of the four
/// spellings the layer uses (`"validation"`, `"consistency"`, `"modeling"`, `"diagnostic"`); a
/// rule setting beats a category setting, the last call wins within one level, and an id the
/// library does not know is kept with no effect.
#[wasm_bindgen]
pub struct ValidationProfile {
    inner: Option<RustValidationProfile>,
}

impl ValidationProfile {
    fn this(&self) -> Result<RustValidationProfile, ValueFailure> {
        match &self.inner {
            Some(inner) => Ok(inner.clone()),
            None => Err(ValueFailure::freed("ValidationProfile")),
        }
    }
}

impl ValidationProfile {
    /// Empties the handle, for a Rust caller: every later method fails with the
    /// `SbmlFreedError` instead of trapping. It is not exported: JavaScript's `free()` is the
    /// one `wasm-bindgen` generates, which releases the object.
    pub fn free(&mut self) {
        self.inner = None;
    }

    /// The library profile behind the handle, for the document class of another module
    /// (`SbmlDocument::validate_profile`).
    pub(crate) fn inner_of(&self) -> Result<RustValidationProfile, ValueFailure> {
        self.this()
    }
}

/// The library category a JavaScript spelling names, or the refusal that names the four.
fn category_of_name(name: &str) -> Result<RuleCategory, ValueFailure> {
    match name {
        "validation" => Ok(RuleCategory::Validation),
        "consistency" => Ok(RuleCategory::Consistency),
        "modeling" => Ok(RuleCategory::Modeling),
        "diagnostic" => Ok(RuleCategory::Diagnostic),
        _ => Err(ValueFailure::refused(
            "ValidationProfile",
            format!(
                "`{name}` is not a rule category; the four are validation, consistency, modeling \
                 and diagnostic"
            ),
        )),
    }
}

#[wasm_bindgen]
impl ValidationProfile {
    /// The profile that reports every rule.
    #[wasm_bindgen]
    pub fn complete() -> ValidationProfile {
        ValidationProfile {
            inner: Some(RustValidationProfile::complete()),
        }
    }

    /// The recommended profile: every rule except the undeclared-unit rules; what
    /// `SbmlDocument.validate()` runs with.
    #[wasm_bindgen]
    pub fn recommended() -> ValidationProfile {
        ValidationProfile {
            inner: Some(RustValidationProfile::recommended()),
        }
    }

    /// The profile that answers "is this legal SBML?": the validity rules and the library's
    /// diagnostics, and none of the consistency or modeling rules.
    #[wasm_bindgen]
    pub fn validity() -> ValidationProfile {
        ValidationProfile {
            inner: Some(RustValidationProfile::validity()),
        }
    }

    /// The named profile - `"validity"`, `"recommended"` or `"complete"` - or `null` for a name
    /// that is not one of the three.
    #[wasm_bindgen]
    pub fn named(name: &str) -> Option<ValidationProfile> {
        RustValidationProfile::named(name).map(|inner| ValidationProfile {
            inner: Some(inner),
        })
    }

    /// This profile with every rule of `category` reported.
    #[wasm_bindgen(js_name = withCategory)]
    pub fn with_category(&self, category: &str) -> Result<ValidationProfile, ValueFailure> {
        Ok(ValidationProfile {
            inner: Some(
                self.this()?
                    .with_category(category_of_name(category)?),
            ),
        })
    }

    /// This profile with every rule of `category` left out. The two lints that say part of the
    /// document was not checked (`SANITY_CHECK`, `not-validated`) survive the removal; only
    /// `withoutRule` with their id removes them.
    #[wasm_bindgen(js_name = withoutCategory)]
    pub fn without_category(&self, category: &str) -> Result<ValidationProfile, ValueFailure> {
        Ok(ValidationProfile {
            inner: Some(
                self.this()?
                    .without_category(category_of_name(category)?),
            ),
        })
    }

    /// This profile with the rule `id` reported, whatever its category says. An id the library
    /// does not know is kept with no effect.
    #[wasm_bindgen(js_name = withRule)]
    pub fn with_rule(&self, id: &str) -> Result<ValidationProfile, ValueFailure> {
        Ok(ValidationProfile {
            inner: Some(self.this()?.with_rule(id)),
        })
    }

    /// This profile with the rule `id` left out, whatever its category says. An id the library
    /// does not know is kept with no effect.
    #[wasm_bindgen(js_name = withoutRule)]
    pub fn without_rule(&self, id: &str) -> Result<ValidationProfile, ValueFailure> {
        Ok(ValidationProfile {
            inner: Some(self.this()?.without_rule(id)),
        })
    }

    /// Whether the rule `rule` (a row of the [`rules`] table, which carries its category) takes
    /// part in a validation run with this profile.
    #[wasm_bindgen]
    pub fn includes(&self, rule: &RuleInfo) -> Result<bool, ValueFailure> {
        let descriptor = rule.this()?;
        Ok(self.this()?.includes(&descriptor))
    }
}
