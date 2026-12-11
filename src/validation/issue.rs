//! The issue a failed check reports.

use std::fmt::Display;

use biodivine_lib_xml_dom::Element;

use crate::validation::{RuleKind, RuleSet};
use crate::xml::XmlWrapper;

/// The severity a [rule](crate::RuleDescriptor) assigns to the issues it produces.
///
/// The severity is a property of the rule rather than of the report: an issue inherits it from its
/// [`RuleDescriptor`](crate::RuleDescriptor), so one rule cannot be an error in one place and a
/// note in another.
#[derive(Debug, Copy, Clone, Hash, Eq, PartialEq)]
pub enum SbmlIssueSeverity {
    /// An issue that makes the document impossible to read correctly (e.g. a function is
    /// used but not declared).
    Error,
    /// An issue that suggests a possible error but does not necessarily make the document
    /// invalid (e.g. a variable is declared but never used).
    Warning,
    /// A suggestion that would improve the document but does not represent a significant
    /// issue (e.g. a property is included when it does not have to be, or unknown tags
    /// or attributes are present in the document, e.g. due to the use of unofficial extensions).
    Info,
}

/// A single problem found in a document, together with the rule that found it.
///
/// An issue names the rule it belongs to ([`SbmlIssue::rule`]), the [kind](SbmlIssue::kind) of
/// that rule, the [severity](SbmlIssue::severity) the rule assigns to it, the XML
/// [element](SbmlIssue::element) it was found on and a human-readable
/// [message](SbmlIssue::message) that explains the problem.
///
/// The message describes *what* is wrong; the element says *which* object. Most messages name the
/// object only by its tag, and the few that quote a value (a duplicated identifier, for instance)
/// quote the value the rule is about, which need not be the reported object's own `id` - so a
/// document that carries forty species of one kind is located through [`SbmlIssue::element`], not
/// through the text: the issue carries the very element the rule was reported on, and for an SBML
/// object the `id` is readable from it (through the element's attributes, or through the typed
/// wrapper of the element).
///
/// The rule id, the kind and the severity are not construction parameters: an issue is built by
/// [`SbmlIssue::new`] (or [`SbmlIssue::new_in`] for a rule set of an extension), which reads them
/// from the [`RuleDescriptor`](crate::RuleDescriptor) of the rule. A rule id therefore cannot
/// acquire a severity that its descriptor does not give it, and it cannot be spelled differently
/// at two call sites.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SbmlIssue {
    element: Element,
    rule: &'static str,
    kind: RuleKind,
    severity: SbmlIssueSeverity,
    message: String,
}

impl SbmlIssue {
    /// Creates an issue that [`RuleSet::CORE`] attributes to `id`.
    ///
    /// The kind and the severity come from the descriptor of `id` in the core rule set.
    ///
    /// # Panics
    ///
    /// Panics if the core rule set has no rule `id`. A rule id that the table does not describe is
    /// a programming error: it would report an issue whose severity and kind are undefined, and
    /// the panic names the id so that the missing entry is easy to add. The rule table is checked
    /// to contain every id the crate emits; see the module documentation of the crate's rule
    /// registry.
    pub fn new<E: XmlWrapper, S: Display>(id: &str, element: &E, message: S) -> SbmlIssue {
        Self::new_in(RuleSet::CORE, id, element, message)
    }

    /// Creates an issue that `rules` attributes to `id`.
    ///
    /// This is the constructor for rules that are not in [`RuleSet::CORE`]: pass the rule set that
    /// describes them (for example the combination of [`RuleSet::CORE`] with the rules of an SBML
    /// extension) together with the id of the rule.
    ///
    /// # Panics
    ///
    /// Panics if `rules` has no rule `id`, for the same reason as [`SbmlIssue::new`].
    pub fn new_in<E: XmlWrapper, S: Display>(
        rules: &RuleSet,
        id: &str,
        element: &E,
        message: S,
    ) -> SbmlIssue {
        let rule = rules.get(id).unwrap_or_else(|| {
            panic!("The rule id '{id}' is not registered in the rule set used to report it.")
        });
        SbmlIssue {
            element: element.xml_element().element().clone(),
            rule: rule.id,
            kind: rule.kind,
            severity: rule.severity,
            message: message.to_string(),
        }
    }

    /// The id of the rule that found this issue.
    pub fn rule(&self) -> &'static str {
        self.rule
    }

    /// Whether this issue is the walk's `not-validated` note, i.e. the report that the object this
    /// issue is attached to was *not* validated.
    ///
    /// This is the programmatic half of the contract of [`Sbml::validate`](crate::Sbml::validate):
    /// the issue is attached to the root of the subtree the walk skipped, its message names the
    /// first rule the type check reported for that element, and the typed accessors of the element
    /// (and of everything below it) are unusable - the type check is still the gate for typed
    /// access. The other half of the contract is the type check itself: an issue of a rule the type
    /// check reports (for example [`SANITY_CHECK`](crate::validation::RuleSet) or `10102`) on an
    /// element means the typed reads of that element may panic, whether or not a `not-validated`
    /// note is reported for it.
    pub fn is_not_validated(&self) -> bool {
        self.rule == "not-validated"
    }

    /// Whether the rule that found this issue is a specification rule or a library lint.
    pub fn kind(&self) -> RuleKind {
        self.kind
    }

    /// The severity the rule assigns to this issue.
    pub fn severity(&self) -> SbmlIssueSeverity {
        self.severity
    }

    /// A human-readable description of the problem.
    ///
    /// The message says *what* is wrong; it is not a locator, because most messages name the
    /// object only by its tag. [`SbmlIssue::element`] is the locator.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// The XML element the problem was found on.
    ///
    /// This is the locator of the object an issue is about: the [message](SbmlIssue::message) is
    /// not one, because it does not reliably name the object. For an SBML object the `id` is
    /// readable from this element.
    pub fn element(&self) -> &Element {
        &self.element
    }
}
