//! The validation report: issues, rule descriptors and rule sets.
//!
//! The Rust API reports validation through values ([`SbmlIssue`], [`RuleSet`], [`RuleDescriptor`]),
//! and those values are what this module binds. The three enumerations they use
//! ([`RuleKind`](biodivine_lib_sbml::RuleKind), [`SbmlIssueSeverity`], and the `RuleKind` tags of
//! the classes below) become Python classes with the variants as attributes, so a Python caller
//! compares `issue.severity == SbmlIssueSeverity.ERROR` rather than a magic string.

use biodivine_lib_sbml::xml::XmlElement;
use biodivine_lib_sbml::{
    RuleCategory, RuleDescriptor, RuleKind, RuleSet, SbmlIssue, SbmlIssueSeverity,
    ValidationProfile,
};
use pyo3::prelude::*;

use crate::element::PyElement;
use crate::error::value_err;

/// What an issue means: a rule of the SBML standard, or a diagnostic of this library.
#[pyclass(
    name = "RuleKind",
    module = "biodivine_sys.sbml",
    eq,
    frozen,
    from_py_object
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PyRuleKind {
    pub(crate) inner: RuleKind,
}

#[pymethods]
impl PyRuleKind {
    /// A rule of the SBML specification, identified by the specification's rule id.
    #[classattr]
    #[pyo3(name = "SPEC_RULE")]
    fn spec_rule(py: Python<'_>) -> PyResult<Py<PyRuleKind>> {
        Py::new(
            py,
            PyRuleKind {
                inner: RuleKind::SpecRule,
            },
        )
    }

    /// A diagnostic this library raises on its own initiative (a "library lint").
    #[classattr]
    #[pyo3(name = "LIBRARY_LINT")]
    fn library_lint(py: Python<'_>) -> PyResult<Py<PyRuleKind>> {
        Py::new(
            py,
            PyRuleKind {
                inner: RuleKind::LibraryLint,
            },
        )
    }

    /// `True` for a rule of the SBML specification, `False` for a library lint.
    #[getter]
    fn is_spec_rule(&self) -> bool {
        self.inner == RuleKind::SpecRule
    }

    fn __repr__(&self) -> String {
        format!("RuleKind.{}", self.name())
    }

    fn __hash__(&self) -> isize {
        crate::py_hash(&self.inner)
    }

    /// The name of this kind, as it appears in `repr`.
    #[getter]
    fn name(&self) -> &'static str {
        match self.inner {
            RuleKind::SpecRule => "SPEC_RULE",
            RuleKind::LibraryLint => "LIBRARY_LINT",
        }
    }
}

/// What kind of requirement a rule states: one of the three the SBML specification gives its
/// rules, plus the diagnostics this library raises on its own initiative.
#[pyclass(
    name = "RuleCategory",
    module = "biodivine_sys.sbml",
    eq,
    frozen,
    from_py_object
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PyRuleCategory {
    pub(crate) inner: RuleCategory,
}

#[pymethods]
impl PyRuleCategory {
    /// A validity rule: a requirement a document must meet to be a correct instance of the
    /// specification.
    #[classattr]
    #[pyo3(name = "VALIDATION")]
    fn validation(py: Python<'_>) -> PyResult<Py<PyRuleCategory>> {
        Py::new(
            py,
            PyRuleCategory {
                inner: RuleCategory::Validation,
            },
        )
    }

    /// A consistency rule: a requirement the specification states with "should" rather than
    /// "must".
    #[classattr]
    #[pyo3(name = "CONSISTENCY")]
    fn consistency(py: Python<'_>) -> PyResult<Py<PyRuleCategory>> {
        Py::new(
            py,
            PyRuleCategory {
                inner: RuleCategory::Consistency,
            },
        )
    }

    /// A modeling-practice rule: a requirement about how a model is built rather than whether it
    /// parses.
    #[classattr]
    #[pyo3(name = "MODELING")]
    fn modeling(py: Python<'_>) -> PyResult<Py<PyRuleCategory>> {
        Py::new(
            py,
            PyRuleCategory {
                inner: RuleCategory::Modeling,
            },
        )
    }

    /// A diagnostic of this library rather than a rule of the standard: a lint.
    #[classattr]
    #[pyo3(name = "DIAGNOSTIC")]
    fn diagnostic(py: Python<'_>) -> PyResult<Py<PyRuleCategory>> {
        Py::new(
            py,
            PyRuleCategory {
                inner: RuleCategory::Diagnostic,
            },
        )
    }

    /// The name of this category, as it appears in `repr`, in the upper-case spelling the other
    /// enumerations of this module use (the library's `Display` and the coverage matrix spell the
    /// same kind in lower case).
    #[getter]
    fn name(&self) -> String {
        // `RuleCategory` is `#[non_exhaustive]`: a category this wrapper does not know yet takes
        // the name the library gives it through `Display`, upper-cased like the known ones.
        match self.inner {
            RuleCategory::Validation => "VALIDATION".to_string(),
            RuleCategory::Consistency => "CONSISTENCY".to_string(),
            RuleCategory::Modeling => "MODELING".to_string(),
            RuleCategory::Diagnostic => "DIAGNOSTIC".to_string(),
            other => other.to_string().to_uppercase(),
        }
    }

    fn __repr__(&self) -> String {
        format!("RuleCategory.{}", self.name())
    }

    fn __hash__(&self) -> isize {
        crate::py_hash(&self.inner)
    }
}

/// How serious an issue is.
#[pyclass(
    name = "SbmlIssueSeverity",
    module = "biodivine_sys.sbml",
    eq,
    frozen,
    from_py_object
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PyIssueSeverity {
    pub(crate) inner: SbmlIssueSeverity,
}

#[pymethods]
impl PyIssueSeverity {
    /// An issue that makes the document impossible to read correctly.
    #[classattr]
    #[pyo3(name = "ERROR")]
    fn error(py: Python<'_>) -> PyResult<Py<PyIssueSeverity>> {
        Py::new(
            py,
            PyIssueSeverity {
                inner: SbmlIssueSeverity::Error,
            },
        )
    }

    /// A possible error that does not necessarily make the document invalid.
    #[classattr]
    #[pyo3(name = "WARNING")]
    fn warning(py: Python<'_>) -> PyResult<Py<PyIssueSeverity>> {
        Py::new(
            py,
            PyIssueSeverity {
                inner: SbmlIssueSeverity::Warning,
            },
        )
    }

    /// A suggestion that does not represent a significant issue.
    #[classattr]
    #[pyo3(name = "INFO")]
    fn info(py: Python<'_>) -> PyResult<Py<PyIssueSeverity>> {
        Py::new(
            py,
            PyIssueSeverity {
                inner: SbmlIssueSeverity::Info,
            },
        )
    }

    fn __repr__(&self) -> String {
        format!("SbmlIssueSeverity.{}", self.name())
    }

    fn __hash__(&self) -> isize {
        crate::py_hash(&self.inner)
    }

    /// The name of this severity, as it appears in `repr`.
    #[getter]
    fn name(&self) -> &'static str {
        match self.inner {
            SbmlIssueSeverity::Error => "ERROR",
            SbmlIssueSeverity::Warning => "WARNING",
            SbmlIssueSeverity::Info => "INFO",
        }
    }
}

/// One finding of a validation pass.
///
/// The message says *what* is wrong; `element` says *which* object. Most messages name the object
/// only by its tag, and the few that quote a value (a duplicated identifier, for instance) quote
/// the value the rule is about, so `element` is the locator, not the message — for an SBML object,
/// its `id` is readable from the element.
#[pyclass(
    name = "SbmlIssue",
    module = "biodivine_sys.sbml",
    frozen,
    from_py_object
)]
#[derive(Debug, Clone)]
pub struct PySbmlIssue {
    pub(crate) inner: SbmlIssue,
}

#[pymethods]
impl PySbmlIssue {
    /// Creates an issue of a rule of the core rule set.
    ///
    /// The kind and the severity come from the rule's descriptor, so an issue cannot be reported
    /// with a severity its rule does not have.
    ///
    /// Raises:
    ///     ValueError: if the rule id is not in `RuleSet.CORE`.
    #[new]
    fn create(rule: &str, element: &PyElement, message: &str) -> PyResult<Self> {
        let rules = RuleSet::CORE;
        if rules.get(rule).is_none() {
            return Err(value_err(format!(
                "the core rule set has no rule `{rule}`; pass a rule set that describes it"
            )));
        }
        // `XmlElement` is itself a wrapper, so the raw element can carry the issue.
        let element = XmlElement::new(element.rust_element().clone());
        Ok(PySbmlIssue {
            inner: SbmlIssue::new_in(rules, rule, &element, message),
        })
    }

    /// Creates an issue of a rule of the core rule set (the method spelling of the constructor).
    #[staticmethod]
    #[pyo3(name = "new")]
    fn new_method(rule: &str, element: &PyElement, message: &str) -> PyResult<PySbmlIssue> {
        Self::create(rule, element, message)
    }

    /// Creates an issue that `rules` attributes to `rule`.
    ///
    /// This is the constructor for rules that are not in the core rule set: an SBML extension
    /// describes its rules with a `RuleSet` and reports through this method.
    ///
    /// Raises:
    ///     ValueError: if `rules` does not describe `rule`.
    #[staticmethod]
    fn new_in(
        rules: &PyRuleSet,
        rule: &str,
        element: &PyElement,
        message: &str,
    ) -> PyResult<PySbmlIssue> {
        if rules.inner.get(rule).is_none() {
            return Err(value_err(format!(
                "the rule set does not describe the rule `{rule}`"
            )));
        }
        let element = XmlElement::new(element.rust_element().clone());
        Ok(PySbmlIssue {
            inner: SbmlIssue::new_in(&rules.inner, rule, &element, message),
        })
    }

    /// The id of the rule that found the issue.
    ///
    /// It is a rule id of the SBML specification for a specification rule, and a word such as
    /// `not-validated`, `unused-namespace`, `unmodelled-level`, `unmodelled-package` or
    /// `partially-checked-level` for a library lint.
    #[getter]
    fn rule(&self) -> &'static str {
        self.inner.rule()
    }

    /// Whether the issue is a specification rule or a library lint.
    #[getter]
    fn kind(&self) -> PyRuleKind {
        PyRuleKind {
            inner: self.inner.kind(),
        }
    }

    /// What kind of requirement the rule that found the issue states: one of the three the
    /// specification gives its rules, or a diagnostic of this library.
    #[getter]
    fn category(&self) -> PyRuleCategory {
        PyRuleCategory {
            inner: self.inner.category(),
        }
    }

    /// The severity the rule assigns to the issue.
    #[getter]
    fn severity(&self) -> PyIssueSeverity {
        PyIssueSeverity {
            inner: self.inner.severity(),
        }
    }

    /// A human-readable description of the problem.
    #[getter]
    fn message(&self) -> &str {
        self.inner.message()
    }

    /// The XML element the problem was found on.
    #[getter]
    fn element(&self) -> PyElement {
        PyElement::from(self.inner.element().element().clone())
    }

    /// Where in the document the issue was found, as a path from the model to the element, such
    /// as `model "m" > reaction "r1" > kineticLaw > math > ci`.
    ///
    /// A step carries the element's identifier when it has one and its position among same-named
    /// siblings otherwise; list containers and the MathML elements between a `math` and the
    /// element are left out.
    #[getter]
    fn location(&self) -> String {
        self.inner.location()
    }

    /// The issue as one line: severity, rule, location and message.
    fn __str__(&self) -> String {
        self.inner.to_string()
    }

    /// `True` when the issue says that a part of the document was **not** validated, because its
    /// type check failed and the walk could not descend into it.
    ///
    /// A report without such an issue means that every object of the document was walked.
    fn is_not_validated(&self) -> bool {
        self.inner.is_not_validated()
    }

    fn __repr__(&self) -> String {
        format!(
            "SbmlIssue(rule={:?}, severity={}, message={:?})",
            self.inner.rule(),
            PyIssueSeverity {
                inner: self.inner.severity()
            }
            .name(),
            self.inner.message()
        )
    }
}

/// The metadata of one rule: its id, kind, severity and a one-line summary.
///
/// The constructor interns `id` and `summary` for the lifetime of the process: the Rust descriptor
/// stores `&'static str`, so each construction leaks the two strings. That is bounded for the
/// intended use (a rule set is described once, at start-up), but a caller that builds descriptors
/// in a loop leaks two strings per iteration.
#[pyclass(
    name = "RuleDescriptor",
    module = "biodivine_sys.sbml",
    frozen,
    from_py_object
)]
#[derive(Debug, Clone, Copy)]
pub struct PyRuleDescriptor {
    pub(crate) inner: RuleDescriptor,
}

#[pymethods]
impl PyRuleDescriptor {
    /// Creates a descriptor from its parts (the Rust constructor).
    ///
    /// `id` and `summary` are interned for the lifetime of the process: the Rust descriptor stores
    /// `&'static str`, so each call leaks the two strings. That is bounded for the intended use -
    /// a rule set is described once, at start-up - but a caller that builds descriptors in a loop
    /// leaks two strings per iteration.
    #[new]
    fn create(
        id: String,
        kind: &PyRuleKind,
        severity: &PyIssueSeverity,
        summary: String,
    ) -> PyResult<Self> {
        // The Rust constructor takes `&'static str`s, and a Python string is not one.
        let id: &'static str = Box::leak(id.into_boxed_str());
        let summary: &'static str = Box::leak(summary.into_boxed_str());
        let _ = &kind.inner;
        Ok(PyRuleDescriptor {
            inner: RuleDescriptor::new(id, kind.inner, severity.inner, summary),
        })
    }

    /// Creates a descriptor from its parts (the method spelling of the constructor).
    #[staticmethod]
    #[pyo3(name = "new")]
    fn new_method(
        id: String,
        kind: &PyRuleKind,
        severity: &PyIssueSeverity,
        summary: String,
    ) -> PyResult<PyRuleDescriptor> {
        Self::create(id, kind, severity, summary)
    }

    /// The rule id.
    #[getter]
    fn id(&self) -> &'static str {
        self.inner.id
    }

    /// Whether the rule is a specification rule or a library lint.
    #[getter]
    fn kind(&self) -> PyRuleKind {
        PyRuleKind {
            inner: self.inner.kind,
        }
    }

    /// What kind of requirement the rule states: one of the three the specification gives its
    /// rules, or a diagnostic of this library for a lint.
    #[getter]
    fn category(&self) -> PyRuleCategory {
        PyRuleCategory {
            inner: self.inner.category,
        }
    }

    /// This descriptor with another category; everything else survives.
    fn with_category(&self, category: &PyRuleCategory) -> PyRuleDescriptor {
        PyRuleDescriptor {
            inner: self.inner.with_category(category.inner),
        }
    }

    /// The severity of every issue this rule produces.
    #[getter]
    fn severity(&self) -> PyIssueSeverity {
        PyIssueSeverity {
            inner: self.inner.severity,
        }
    }

    /// The SBML package prefix, or None for a rule without a package.
    #[getter]
    fn package(&self) -> Option<&'static str> {
        self.inner.package
    }

    /// A one-line summary of what the rule requires.
    #[getter]
    fn summary(&self) -> &'static str {
        self.inner.summary
    }

    fn __repr__(&self) -> String {
        format!(
            "RuleDescriptor(id={:?}, kind={}, severity={})",
            self.inner.id,
            PyRuleKind {
                inner: self.inner.kind
            }
            .name(),
            PyIssueSeverity {
                inner: self.inner.severity
            }
            .name()
        )
    }
}

/// A set of rule descriptors, looked up by rule id.
#[pyclass(
    name = "RuleSet",
    module = "biodivine_sys.sbml",
    frozen,
    from_py_object
)]
#[derive(Debug, Clone)]
pub struct PyRuleSet {
    pub(crate) inner: RuleSet,
}

#[pymethods]
impl PyRuleSet {
    /// The rule table of this library: every rule id it can report.
    #[classattr]
    #[pyo3(name = "CORE")]
    fn core(py: Python<'_>) -> PyResult<Py<PyRuleSet>> {
        Py::new(
            py,
            PyRuleSet {
                inner: RuleSet::CORE.clone(),
            },
        )
    }

    /// Builds a rule set from a list of descriptors.
    #[new]
    fn create(rules: Vec<PyRuleDescriptor>) -> Self {
        PyRuleSet {
            inner: RuleSet::new(rules.into_iter().map(|it| it.inner).collect()),
        }
    }

    /// Whether this set describes no rules.
    fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// The descriptor of `rule_id`, or `None` when this set does not describe it.
    fn get(&self, rule_id: &str) -> Option<PyRuleDescriptor> {
        self.inner
            .get(rule_id)
            .map(|inner| PyRuleDescriptor { inner: *inner })
    }

    /// Whether `rule_id` is a rule of the SBML specification.
    fn is_spec_rule(&self, rule_id: &str) -> bool {
        self.inner.is_spec_rule(rule_id)
    }

    /// Every descriptor of this set, in declaration order.
    fn rules(&self) -> Vec<PyRuleDescriptor> {
        self.inner
            .rules()
            .iter()
            .map(|inner| PyRuleDescriptor { inner: *inner })
            .collect()
    }

    /// This set followed by the rules of `other` that it does not already contain.
    fn with(&self, other: &PyRuleSet) -> PyRuleSet {
        PyRuleSet {
            inner: self.inner.with(&other.inner),
        }
    }

    fn __len__(&self) -> usize {
        self.inner.len()
    }

    fn __repr__(&self) -> String {
        format!("RuleSet({} rules)", self.inner.len())
    }
}

/// The rules a validation run reports: the rule selection that `Sbml.validate_profile` takes.
///
/// The three named profiles are the vocabulary: `ValidationProfile.complete()` reports every
/// rule, `ValidationProfile.recommended()` (the constructor's default, and what
/// `Sbml.validate()` runs with) leaves out the undeclared-unit rules, and
/// `ValidationProfile.validity()` reports the validity rules and the diagnostics only. The
/// `with_category`, `without_category`, `with_rule` and `without_rule` methods narrow or widen a
/// profile and return the result, so the settings read in the order they are applied; a rule
/// setting beats a category setting, the last call wins within one level, and an id the library
/// does not know is kept with no effect.
///
/// The extensions a run can inject are a Rust-side mechanism (as for
/// `Sbml.validate_with`): the Python `validate_profile` takes the profile alone.
#[pyclass(
    name = "ValidationProfile",
    module = "biodivine_sys.sbml",
    from_py_object
)]
#[derive(Debug, Clone)]
pub struct PyValidationProfile {
    pub(crate) inner: ValidationProfile,
}

#[pymethods]
impl PyValidationProfile {
    /// The recommended profile: every rule the library checks except the undeclared-unit rules,
    /// which is also what `Sbml.validate()` runs with.
    #[new]
    fn new() -> Self {
        PyValidationProfile {
            inner: ValidationProfile::recommended(),
        }
    }

    /// The profile that reports every rule.
    #[staticmethod]
    fn complete() -> PyValidationProfile {
        PyValidationProfile {
            inner: ValidationProfile::complete(),
        }
    }

    /// The recommended profile: every rule except the undeclared-unit rules.
    #[staticmethod]
    fn recommended() -> PyValidationProfile {
        PyValidationProfile {
            inner: ValidationProfile::recommended(),
        }
    }

    /// The profile that answers "is this legal SBML?": the validity rules and the library's
    /// diagnostics, and none of the consistency or modeling rules.
    #[staticmethod]
    fn validity() -> PyValidationProfile {
        PyValidationProfile {
            inner: ValidationProfile::validity(),
        }
    }

    /// The named profile: `"validity"`, `"recommended"` or `"complete"`.
    ///
    /// Raises:
    ///     ValueError: for a name that is not one of the three.
    #[staticmethod]
    fn named(name: &str) -> PyResult<PyValidationProfile> {
        ValidationProfile::named(name)
            .map(|inner| PyValidationProfile { inner })
            .ok_or_else(|| value_err(format!("`{name}` is not a validation profile")))
    }

    /// This profile with every rule of `category` reported.
    fn with_category(&self, category: &PyRuleCategory) -> PyValidationProfile {
        PyValidationProfile {
            inner: self.inner.clone().with_category(category.inner),
        }
    }

    /// This profile with every rule of `category` left out. The two lints that say part of the
    /// document was not checked (`SANITY_CHECK`, `not-validated`) survive the removal; only
    /// `without_rule` with their id removes them.
    fn without_category(&self, category: &PyRuleCategory) -> PyValidationProfile {
        PyValidationProfile {
            inner: self.inner.clone().without_category(category.inner),
        }
    }

    /// This profile with the rule `id` reported, whatever its category says. An id the library
    /// does not know is kept with no effect.
    fn with_rule(&self, id: &str) -> PyValidationProfile {
        PyValidationProfile {
            inner: self.inner.clone().with_rule(id),
        }
    }

    /// This profile with the rule `id` left out, whatever its category says. An id the library
    /// does not know is kept with no effect.
    fn without_rule(&self, id: &str) -> PyValidationProfile {
        PyValidationProfile {
            inner: self.inner.clone().without_rule(id),
        }
    }

    /// Whether `rule` takes part in a validation run with this profile.
    fn includes(&self, rule: &PyRuleDescriptor) -> bool {
        self.inner.includes(&rule.inner)
    }

    fn __repr__(&self) -> String {
        format!("ValidationProfile({:?})", self.inner)
    }
}
