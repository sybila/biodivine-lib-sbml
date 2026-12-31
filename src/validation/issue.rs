//! The issue a failed check reports.

use std::fmt::Display;

use crate::validation::{RuleCategory, RuleKind, RuleSet};
use crate::xml::{XmlElement, XmlWrapper};
use crate::{constants::version::document_level_version, validation::severity_exceptions};

/// The severity a [rule](crate::RuleDescriptor) assigns to the issues it produces.
///
/// The severity is a property of the rule rather than of the report: an issue inherits it from its
/// [`RuleDescriptor`](crate::RuleDescriptor), so one rule cannot be an error in one place and a
/// note in another. One exception to the inheritance: the version table of
/// `src/validation/severity_exceptions.rs` states, for a few rules, the severity (and the
/// category) the specification states at another level and version than the one the rule row is
/// written for - the Level 2 appendices state the `105xx`/`107xx`/`205xx` rules with values of
/// their own - and an issue of such a rule takes its severity from that table when the document
/// it is reported on declares one of those versions.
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
/// wrapper of the element). For a person rather than a program, [`SbmlIssue::location`] spells the
/// element out as a path of identified objects, and an issue [prints](#impl-Display-for-SbmlIssue)
/// as one line that includes it.
///
/// The rule id, the kind and the severity are not construction parameters: an issue is built by
/// [`SbmlIssue::new`] (or [`SbmlIssue::new_in`] for a rule set of an extension), which reads them
/// from the [`RuleDescriptor`](crate::RuleDescriptor) of the rule. A rule id therefore cannot
/// acquire a severity that its descriptor does not give it, and it cannot be spelled differently
/// at two call sites.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SbmlIssue {
    element: XmlElement,
    rule: &'static str,
    kind: RuleKind,
    category: RuleCategory,
    severity: SbmlIssueSeverity,
    message: String,
}

impl SbmlIssue {
    /// Creates an issue that [`RuleSet::CORE`] attributes to `id`.
    ///
    /// The kind and the severity come from the descriptor of `id` in the core rule set, unless
    /// the version exceptions of `src/validation/severity_exceptions.rs` state other values for
    /// that rule at the level and version the document of `element` declares.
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
    /// extension) together with the id of the rule. The version exceptions apply by id as well,
    /// so an extension rule that reuses a core id of the exceptions table takes them too.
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
        // The version exceptions of `src/validation/severity_exceptions.rs` state the severity
        // and the category the specification gives a rule at another level and version than the
        // one the rule row is written for (the Level 2 appendices are the reason the table
        // exists). The document's level and version are read from the reported element; a
        // document that is not a well-formed SBML root has none, and the descriptor's own values
        // stand. The exceptions table names Level 2 rules only, so a Level 3 document - and an
        // extension's rule - always takes the descriptor's values.
        let xml_element = element.xml_element();
        let (mut severity, mut category) = (rule.severity, rule.category);
        if let Some(level_version) = document_level_version(xml_element) {
            if let Some((exception_severity, exception_category)) =
                severity_exceptions::exceptions_for(rule.id, level_version)
            {
                severity = exception_severity.unwrap_or(severity);
                category = exception_category.unwrap_or(category);
            }
        }
        SbmlIssue {
            element: xml_element.clone(),
            rule: rule.id,
            kind: rule.kind,
            category,
            severity,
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

    /// What kind of requirement the rule that found this issue states ([`RuleCategory`]): one of
    /// the three the specification gives its rules, or a diagnostic of this library. The issue
    /// inherits it from its [`RuleDescriptor`](crate::RuleDescriptor), like its kind and its
    /// severity, and it is what a [`ValidationProfile`](crate::ValidationProfile) filters on.
    pub fn category(&self) -> RuleCategory {
        self.category
    }

    /// The severity the rule assigns to this issue.
    pub fn severity(&self) -> SbmlIssueSeverity {
        self.severity
    }

    /// A human-readable description of the problem.
    ///
    /// The message says *what* is wrong; it is not a locator, because most messages name the
    /// object only by its tag. [`SbmlIssue::element`] is the locator, and
    /// [`SbmlIssue::location`] is the same locator written out for a reader.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// The XML element the problem was found on.
    ///
    /// This is the locator of the object an issue is about: the [message](SbmlIssue::message) is
    /// not one, because it does not reliably name the object. For an SBML object the `id` is
    /// readable from this element. The element is returned as an [`XmlElement`], the typed
    /// handle every other accessor of the object model returns, rather than the raw
    /// `biodivine_lib_xml_dom::Element` the wrapper holds.
    pub fn element(&self) -> &XmlElement {
        &self.element
    }

    /// Where in the document the issue was found, as a path a reader can follow by eye.
    ///
    /// The path runs from the outermost object below the `<sbml>` root to the
    /// [element](SbmlIssue::element) of the issue, with one step per element, separated by ` > `.
    /// A step is the element's name as the document writes it, package prefix included, followed
    /// by its identifier when it carries one:
    ///
    /// ```text
    /// model "m" > reaction "r1" > kineticLaw > math > ci
    /// ```
    ///
    /// A step that has no identifier is told apart from its siblings of the same name by its
    /// position among them, counted from 1 (`unitDefinition "u" > unit[2]`). Two kinds of step are
    /// left out because they add length but no information: a `listOf...` container that is
    /// followed by one of its items (the item names the kind), and the MathML elements between a
    /// `<math>` and the element of the issue (the message quotes the value the rule is about).
    /// The `<sbml>` root appears only when it is the element of the issue.
    ///
    /// The identifier of a step is its `id` attribute, in any namespace, so a package object that
    /// writes `qual:id` or `layout:id` is named as well. The path is computed from the document as
    /// it is now: an issue kept across an edit of its document describes the edited document.
    pub fn location(&self) -> String {
        let mut chain = Vec::new();
        let mut current = Some(self.element.clone());
        while let Some(element) = current {
            current = element.parent();
            chain.push(element);
        }
        chain.reverse();
        if chain.len() > 1 && chain[0].tag_name() == "sbml" {
            chain.remove(0);
        }

        let last = chain.len().saturating_sub(1);
        let math = chain.iter().position(|it| it.tag_name() == "math");
        let mut steps = Vec::new();
        for (index, element) in chain.iter().enumerate() {
            let inside_math = math.is_some_and(|math| index > math);
            if index != last {
                if inside_math {
                    continue;
                }
                let is_list = element.tag_name().starts_with("listOf");
                if is_list && chain.get(index + 1).is_some() {
                    continue;
                }
            }
            steps.push(step(element, !inside_math));
        }
        steps.join(" > ")
    }
}

/// One step of [`SbmlIssue::location`]: the element's name, and either its identifier or, when
/// `indexed` and a sibling shares its name, its 1-based position among those siblings.
fn step(element: &XmlElement, indexed: bool) -> String {
    let name = element.full_name();
    if let Some(id) = element.get_attribute("id") {
        return format!("{name} \"{id}\"");
    }
    if indexed {
        if let Some(parent) = element.parent() {
            let qualified = element.qualified_name();
            let namesakes = parent.child_elements_filtered(|it| it.qualified_name() == qualified);
            if namesakes.len() > 1 {
                if let Some(position) = namesakes.iter().position(|it| it == element) {
                    return format!("{name}[{}]", position + 1);
                }
            }
        }
    }
    name
}

/// An issue prints as one line: the severity, the rule, the [location](SbmlIssue::location) and
/// the [message](SbmlIssue::message).
///
/// ```text
/// error 10215 at model "m" > reaction "r1" > kineticLaw > math > ci: Invalid identifier value 'q' in <ci>. Identifier not found.
/// ```
///
/// The line is meant for a person reading a report; a program that sorts or filters issues reads
/// the fields themselves ([`SbmlIssue::rule`], [`SbmlIssue::severity`], [`SbmlIssue::element`]).
impl Display for SbmlIssue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let severity = match self.severity {
            SbmlIssueSeverity::Error => "error",
            SbmlIssueSeverity::Warning => "warning",
            SbmlIssueSeverity::Info => "info",
        };
        write!(
            f,
            "{severity} {} at {}: {}",
            self.rule,
            self.location(),
            self.message
        )
    }
}

#[cfg(test)]
mod tests {
    use super::SbmlIssue;
    use crate::constants::namespaces::URL_PACKAGE_QUAL;
    use crate::xml::XmlElement;
    use crate::Sbml;

    /// A valid document with an identified reaction, an unidentified unit among two, and a
    /// Qualitative Models object that writes its identifier as `qual:id`.
    fn document() -> Sbml {
        Sbml::read_str(&format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2"
                     xmlns:qual="{URL_PACKAGE_QUAL}" qual:required="true">
                 <model id="m">
                   <listOfUnitDefinitions>
                     <unitDefinition id="u">
                       <listOfUnits>
                         <unit kind="mole" exponent="1" scale="0" multiplier="1"/>
                         <unit kind="litre" exponent="-1" scale="0" multiplier="1"/>
                       </listOfUnits>
                     </unitDefinition>
                   </listOfUnitDefinitions>
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <listOfReactions>
                     <reaction id="r1" reversible="false">
                       <kineticLaw>
                         <math xmlns="http://www.w3.org/1998/Math/MathML">
                           <apply><times/><ci>c</ci><apply><plus/><ci>c</ci><ci>q</ci></apply></apply>
                         </math>
                       </kineticLaw>
                     </reaction>
                   </listOfReactions>
                   <qual:listOfQualitativeSpecies>
                     <qual:qualitativeSpecies qual:id="s" qual:compartment="c" qual:constant="false"/>
                   </qual:listOfQualitativeSpecies>
                 </model>
               </sbml>"#
        ))
        .expect("The test document is well-formed XML.")
    }

    /// The `index`-th element of `document` (in document order) whose name is `name`.
    fn nth(document: &Sbml, name: &str, index: usize) -> XmlElement {
        document
            .root()
            .recursive_child_elements()
            .into_iter()
            .filter(|it| it.tag_name() == name)
            .nth(index)
            .unwrap_or_else(|| panic!("the document has a <{name}> number {index}"))
    }

    /// The location of an issue reported on `element`.
    fn location_of(element: &XmlElement) -> String {
        SbmlIssue::new("10215", element, "test").location()
    }

    #[test]
    fn a_location_names_the_identified_ancestors_and_skips_the_containers() {
        let document = document();
        assert_eq!(
            location_of(&nth(&document, "reaction", 0)),
            r#"model "m" > reaction "r1""#
        );
        assert_eq!(
            location_of(&nth(&document, "kineticLaw", 0)),
            r#"model "m" > reaction "r1" > kineticLaw"#
        );
        // A container is kept when it is the element of the issue.
        assert_eq!(
            location_of(&nth(&document, "listOfReactions", 0)),
            r#"model "m" > listOfReactions"#
        );
        // The root appears only as the element of the issue itself.
        assert_eq!(location_of(document.root()), "sbml");
        assert_eq!(location_of(&nth(&document, "model", 0)), r#"model "m""#);
    }

    #[test]
    fn a_location_counts_unidentified_namesakes_and_reads_package_identifiers() {
        let document = document();
        assert_eq!(
            location_of(&nth(&document, "unit", 1)),
            r#"model "m" > unitDefinition "u" > unit[2]"#
        );
        // A `compartment` is alone in its list, so it needs no position, and it has an id anyway.
        assert_eq!(
            location_of(&nth(&document, "compartment", 0)),
            r#"model "m" > compartment "c""#
        );
        assert_eq!(
            location_of(&nth(&document, "qualitativeSpecies", 0)),
            r#"model "m" > qual:qualitativeSpecies "s""#
        );
    }

    #[test]
    fn a_location_inside_math_keeps_the_math_and_the_element() {
        let document = document();
        assert_eq!(
            location_of(&nth(&document, "ci", 2)),
            r#"model "m" > reaction "r1" > kineticLaw > math > ci"#
        );
        assert_eq!(
            location_of(&nth(&document, "math", 0)),
            r#"model "m" > reaction "r1" > kineticLaw > math"#
        );
    }

    /// The locator is an [`XmlElement`], so the typed handle of the object model answers
    /// for it: its tag and its attributes are read without going through the raw XML type.
    #[test]
    fn an_issue_element_is_an_xml_element() {
        let document = document();
        let issue = SbmlIssue::new("10215", &nth(&document, "reaction", 0), "test");
        let element: &XmlElement = issue.element();
        assert_eq!(element.tag_name(), "reaction");
        assert_eq!(element.get_attribute("id").as_deref(), Some("r1"));
    }

    /// The printed line of a real report: the undefined `q` of the kinetic law.
    #[test]
    fn an_issue_prints_as_one_line_with_its_location() {
        let issues = document()
            .validate()
            .expect("Validation cannot be cancelled here.");
        let lines = issues.iter().map(|it| it.to_string()).collect::<Vec<_>>();
        assert_eq!(
            lines,
            [
                r#"error 10215 at model "m" > reaction "r1" > kineticLaw > math > ci: Invalid identifier value 'q' in <ci>. Identifier not found."#
            ]
        );
    }
}
