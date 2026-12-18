//! The comp rules that the crate checks, as one pass over the document.
//!
//! The typed module is [`crate::comp`]: the objects of the package with their accessors. A typed
//! object does not check itself, and this module is the part of the crate that turns the package's
//! rules into reports. It is a pass over every element of the document, run by
//! [`crate::validation::validate_package_rules`] next to the attribute rules of the other packages,
//! rather than a step of the typed walk:
//!
//!  * the typed walk reaches an object through its parent's accessor, and comp's objects are not all
//!    reachable that way - the definitions live outside `<model>`, and the `SBase` extension lives
//!    on objects of the core and of every other package. Giving every one of them a `SbmlValidable`
//!    implementation is a change to the walk of every package, which this unit does not make.
//!  * the rules below are about one element and its own attributes, which a pass over the document
//!    sees once each. That also keeps a report from being duplicated: a type check of one element
//!    runs once per accessor that reaches it (measured for `species` and `qualitativeSpecies` in
//!    `crate::constants::package_value_rules`), which is invisible while the report is a library
//!    lint and a duplicate-report problem the moment it is a specification rule.
//!
//! ## The package version a document binds
//!
//! The checks of this module are the rules of **comp Version 1**, the version whose tables this
//! crate holds. A document that binds the Version 2 namespace is still a comp document on the read
//! path, and the checks below report for it too, because a version of a package states the same
//! rules as its predecessor except where its appendix says otherwise:
//!
//!  * **Version 2 removes six rules.** `comp-10304` ("the value of a `comp:id` attribute must always
//!    conform to the syntax of `SId`"), `comp-10311`, and the whole "must not be empty" family
//!    (`comp-20104`, `comp-20206`, `comp-20502`, `comp-20604`) are headed "(Rule removed because it
//!    does not apply to this version of the specification.)" in
//!    `sbml-level-3/version-2/comp/spec/apdx-validation.tex`. The crate records those six pairs in
//!    one table - `crate::constants::packages::is_withdrawn`, whose rows are the (version, rule)
//!    pairs an appendix leaves out - and both places that could report one of them ask it: the value
//!    rules (`crate::constants::package_value_rules`) and the required-children check below. A
//!    Version 2 document is therefore clean *because* the table withdraws those rules from it, which
//!    is a statement the corpus cannot make: no document of the corpus binds the Version 2 namespace,
//!    so the six pairs are pinned by
//!    `crate::constants::package_value_rules::tests::a_withdrawn_rule_does_not_reach_the_version_that_removed_it`
//!    and by the probe documents the module's history records.
//!  * **Everything else is stated identically in both versions**, so it is checked on both: the
//!    attribute sets, the required attributes, the pointing classes, the resolution of
//!    `comp:modelRef` and the single `SBaseRef` child.
//!
//! Which version's appendix binds a document is asked per rule and not per package: a rule the
//! document's own version keeps is checked exactly as it was, and a rule it leaves out is not
//! reported at all. That is the crate-wide policy
//! (`crate::constants::packages` states it once), and it is why the value rules need no namespace
//! comparison of their own: a package's value rules reach every published version of the package
//! except the withdrawn ones.
//!
//! ## What is checked here
//!
//! Every rule below is one row of data plus the same two questions:
//!
//!  * **the attributes the class permits** - the package-rule table, applied by the pass that calls
//!    this module, for the comp-namespaced half; and [`CORE_ATTRIBUTE_RULES`] below for the core half
//!    of the classes whose rule states it. A comp attribute the class does not permit is reported
//!    under the class's own rule, and so is an unprefixed one the class does not permit.
//!  * **the attributes the class requires** - [`REQUIRED_ATTRIBUTES`] for the comp-namespaced
//!    entries of the element, reported under the rule of the element's class. The table is the same
//!    one the core type check reads, so the two cannot disagree about what a class requires.
//!  * **the one target a reference must name** - every class that points at another object names it
//!    through one, and only one, of a fixed set of attributes ([`POINTING_RULES`]). The set differs
//!    per class (`a port` cannot point through `comp:portRef`, `a replacedElement` may point at a
//!    deletion), which is why it is data.
//!  * **`comp:modelRef` of a submodel** - rule `comp-20615`: the identifier must name a model, a
//!    model definition or an external model definition of the same document. That is the one rule
//!    here that needs more than the element, so it is checked in a second walk, after the first one
//!    has collected the identifiers.
//!  * **what a model scope holds** - the first walk also collects, per `<model>` and per
//!    `<comp:modelDefinition>`, the identifiers the reference rules resolve against: the parameters
//!    a conversion factor may name (`comp-20622`, `comp-20623`, `comp-21006`), the submodels and
//!    the deletions a replacement may point into (`comp-21004`, `comp-21005`, `comp-21104`), the
//!    ports of rule `comp-10303` and the identifier set of rule `comp-10301`. The reference graph
//!    over the document's models - the `comp:modelRef` of every submodel - is collected with them,
//!    and rules `comp-20616` and `comp-20617` (a model must not contain a submodel that references
//!    it, directly or through a chain) are reported from it once the whole graph is known.
//!
//! The data types of the attributes (`comp-20608`, `comp-20706` and the rest) are rows of the
//! value-rule table ([`crate::constants::package_value_rules`]), which the same document pass applies
//! once per element, so they are not repeated here and are not reported by the type check: the type
//! check never reaches a comp element, and the read of an `SId` answers `None` for a value that does
//! not parse. The rules that need the composed model (`comp-20701`-`comp-20705`, `comp-20714`,
//! `comp-20804`, `comp-21010`, `comp-21201`-`comp-21204` and the consistency rule `comp-10501`)
//! are checked by [`composition`], the pass that resolves every reference with the [`resolver`]
//! over the same collections; the rules about the *content* of a list (the allowed-children,
//! unique-children and non-empty-container families) are not checked, and [`crate::comp`] states
//! which of the package's 101 rules are covered.
//!
//! # Errors
//!
//! Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
//! current thread has fired; the pass accounts for one step per element.

use std::collections::{BTreeMap, BTreeSet};

use crate::cancellation::CancellationCheck;
use crate::constants::element::REQUIRED_ATTRIBUTES;
use crate::constants::namespaces::{
    is_core_namespace, is_package_namespace_of, separate_prefix_name, NS_COMP,
};
use crate::constants::package_identity::{core_spelling_package, has_prefixed};
use crate::constants::version::{document_level_version, is_level_3_version_1, LevelVersion};
use crate::core::validation::type_check::{
    required_children_are_withdrawn, validate_allowed_children, validate_required_children,
    validate_unique_children,
};
use crate::core::validation::{RULES_10301_CLASSES, RULES_10301_CLASSES_L3V1};
use crate::validation::{declares_package_namespace, is_package_element};
use crate::xml::XmlElement;
use crate::SbmlIssue;
use crate::SbmlResult;

mod composition;
mod resolver;

/// The attributes a class may point at another object with, and the two rules about the count.
///
/// `at_least_one` is the rule that says the class "must point to another object", `at_most_one` the
/// rule that says it "can only point to one". The set is the class's own: a `<port>` names its
/// target through `comp:idRef`, `comp:unitRef` or `comp:metaIdRef` and never through
/// `comp:portRef`, because a port of the *enclosing* model cannot be the thing a port of this model
/// points at.
struct PointingRule {
    /// The element the rule is about.
    element: &'static str,
    /// The attributes a value may be given through, by local name in the comp namespace.
    attributes: &'static [&'static str],
    /// The rule violated when none of them has a value.
    at_least_one: &'static str,
    /// The rule violated when more than one of them has a value.
    at_most_one: &'static str,
}

/// The pointing rules of the package, one row per class that points at another object.
const POINTING_RULES: &[PointingRule] = &[
    // comp, section 3.6: "An SBaseRef object must always have a value for one of the attributes
    // comp:portRef, comp:idRef, comp:unitRef, or comp:metaIdRef" (comp-20712) and "can only have a
    // value for one of" them (comp-20713).
    PointingRule {
        element: "sBaseRef",
        attributes: &["portRef", "idRef", "unitRef", "metaIdRef"],
        at_least_one: "comp-20712",
        at_most_one: "comp-20713",
    },
    // comp, section 3.2: comp-20801 / comp-20802, which name `comp:idRef`, `comp:unitRef` and
    // `comp:metaIdRef` and not `comp:portRef`.
    PointingRule {
        element: "port",
        attributes: &["idRef", "unitRef", "metaIdRef"],
        at_least_one: "comp-20801",
        at_most_one: "comp-20802",
    },
    // comp, section 3.4: comp-20901 / comp-20902, all four attributes.
    PointingRule {
        element: "deletion",
        attributes: &["portRef", "idRef", "unitRef", "metaIdRef"],
        at_least_one: "comp-20901",
        at_most_one: "comp-20902",
    },
    // comp, section 3.5: comp-21001 / comp-21002, which add `comp:deletion` to the four.
    PointingRule {
        element: "replacedElement",
        attributes: &["portRef", "idRef", "unitRef", "metaIdRef", "deletion"],
        at_least_one: "comp-21001",
        at_most_one: "comp-21002",
    },
    // comp, section 3.5: comp-21101 / comp-21102, the four attributes without `comp:deletion`.
    PointingRule {
        element: "replacedBy",
        attributes: &["portRef", "idRef", "unitRef", "metaIdRef"],
        at_least_one: "comp-21101",
        at_most_one: "comp-21102",
    },
];

/// The identifier a submodel's `comp:modelRef` may name, and the rule about it.
const MODEL_REF_RULE: &str = "comp-20615";

/// Reports the comp rules this crate checks.
///
/// The collection walk collects the identifiers the reference rules resolve against - the models
/// a `comp:modelRef` may name, and the objects of every model scope - and reports the identifier
/// uniqueness rules and the reference cycles, which are statements about a whole scope or the
/// whole document; the check walk then checks every comp element against the tables above, with
/// the scope of the model the element stands in; and the composition pass ([`composition`])
/// reports the rules that are statements about the composed model, resolving every reference with
/// the [`resolver`]. All three walks account for one step per element, so the pass is cancellable
/// like every other phase of [`crate::Sbml::validate`].
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
/// current thread has fired.
pub(crate) fn validate_comp(
    root: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check_package_declaration(root, issues);
    let collection = CompCollection::collect(root, issues, check)?;
    collection.report_reference_cycles(issues);
    check_rules(root, &collection, issues, None, check)?;
    composition::check_composition(root, &collection, issues, check)?;
    Ok(())
}

/// Reports a document that uses the package without saying, on the `<sbml>` container, whether the
/// package is required.
///
/// Rule `comp-20201`: "In all SBML documents using the Hierarchical Model Composition package, the
/// SBML object must include a value for the attribute `comp:required`", and the package's schema
/// makes the attribute mandatory rather than optional. The check cannot live in the walk over comp
/// elements, because the element it is about is the core `<sbml>` root; it is therefore the one
/// check of this module that reads the root.
///
/// "Using the package" is the declaration the rest of the crate reads: a binding of one of the
/// package's published namespaces on the root. The attribute itself is then read in that namespace,
/// so a document that spells comp with a prefix of its own is checked just the same.
fn check_package_declaration(root: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if !declares_package_namespace(root, NS_COMP.0) || comp_attribute(root, "required").is_some() {
        return;
    }
    let message = "The document uses the Hierarchical Model Composition package but the <sbml> \
                   object has no value for the attribute 'comp:required'. (Rule comp-20201.)"
        .to_string();
    issues.push(SbmlIssue::new("comp-20201", root, message));
}

/// The class lists of rule `comp-10301`, resolved once from the document's version.
///
/// The core half is the class list of the core rule `10301` of the same version, resolved the way
/// that rule resolves it, so the two rules cannot disagree about the core half of the union; the
/// comp half is the class list the package's own appendix names. The Version 1 text names `submodel`
/// and `deletion`; the Version 2 text names the nine classes below, and with them the deprecated
/// spelling `sbaseRef`, which is an instance of the `SBaseRef` class the rule names.
///
/// What the rule adds - "any objects defined by any other package with `id` attributes defined as
/// falling in the 'SId' namespace" - is left to the union pass of the package that states it
/// (`fbc-10301`, `qual-10301` and their siblings): this check collects the two namespaces it can
/// name from its own tables and stays silent about the rest (task brief 3.4).
struct IdentifierClasses {
    core: &'static [&'static str],
    comp: &'static [&'static str],
}

/// The comp classes of rule `comp-10301` in a Level 3 Version 1 document.
const COMP_CLASSES_L3V1: &[&str] = &["submodel", "deletion"];

/// The comp classes of rule `comp-10301` in a Level 3 Version 2 document.
const COMP_CLASSES_L3V2: &[&str] = &[
    "deletion",
    "listOfDeletions",
    "listOfPorts",
    "listOfReplacedElements",
    "listOfSubmodels",
    "replacedBy",
    "replacedElement",
    "sBaseRef",
    "sbaseRef",
    "submodel",
];

impl IdentifierClasses {
    fn of(element: &XmlElement) -> IdentifierClasses {
        if is_level_3_version_1(element) {
            IdentifierClasses {
                core: RULES_10301_CLASSES_L3V1,
                comp: COMP_CLASSES_L3V1,
            }
        } else {
            IdentifierClasses {
                core: RULES_10301_CLASSES,
                comp: COMP_CLASSES_L3V2,
            }
        }
    }
}

/// The two classes of element that open a scope of the collection walk.
#[derive(Copy, Clone, PartialEq, Eq)]
enum ScopeKind {
    Model,
    ModelDefinition,
}

/// The scope-shaped class of `element`, if it is one: a `<model>` of the core namespace, or a
/// `<comp:modelDefinition>`. Both are "a Model object" in the words of the package's rules. A
/// `<comp:externalModelDefinition>` is not: it names a model the crate never opens, so its
/// identifier joins the document-wide set of rules `comp-10302` and `comp-20615` without opening
/// a scope of its own.
fn scope_kind(element: &XmlElement) -> Option<ScopeKind> {
    let tag = element.tag_name();
    if tag.as_str() == "model"
        && element
            .element()
            .namespace()
            .is_some_and(|it| is_core_namespace(it.uri()))
    {
        Some(ScopeKind::Model)
    } else if tag.as_str() == "modelDefinition" && is_package_element(element, NS_COMP.0) {
        Some(ScopeKind::ModelDefinition)
    } else {
        None
    }
}

/// The identifier of an element that rule `comp-10302` holds unique, and the class name the report
/// uses: a `<model>`, a `<comp:modelDefinition>` and a `<comp:externalModelDefinition>`, read in
/// the spelling of the document's version (a Version 2 document writes the identifier of an
/// external model definition unprefixed, which is its `comp:id`).
fn document_model_identifier(element: &XmlElement) -> Option<(String, &'static str)> {
    let tag = element.tag_name();
    if tag.as_str() == "model"
        && element
            .element()
            .namespace()
            .is_some_and(|it| is_core_namespace(it.uri()))
    {
        element.get_attribute("id").map(|it| (it, "model"))
    } else if tag.as_str() == "modelDefinition" && is_package_element(element, NS_COMP.0) {
        element
            .get_attribute("id")
            .map(|it| (it, "modelDefinition"))
    } else if tag.as_str() == "externalModelDefinition" && is_package_element(element, NS_COMP.0) {
        comp_attribute(element, "id").map(|it| (it, "externalModelDefinition"))
    } else {
        None
    }
}

/// The value of the unprefixed attribute `local` of `element`, if it carries one. A core attribute
/// is in no namespace: an unprefixed attribute never inherits the document's default one.
fn unprefixed_attribute(element: &XmlElement, local: &str) -> Option<String> {
    element.attributes().into_iter().find_map(|(key, value)| {
        (key.local_name_str() == local && key.namespace().is_none())
            .then(|| value.as_str().to_string())
    })
}

/// One model-shaped scope of the document: a `<model>` or a `<comp:modelDefinition>`.
///
/// The rules that scope their statement to "the model containing" an object need to know which
/// objects that is: the parameters a conversion factor may name, the submodels and the deletions a
/// replacement may point into, the ports whose identifiers rule `comp-10303` holds unique, and the
/// identifier set rule `comp-10301` holds unique. The collection walk opens one scope per
/// model-shaped element, in document order, and fills it as it walks.
struct ModelScope {
    /// The element the scope is about, so the check walk can find the scope it stands in.
    element: XmlElement,
    /// The identifier of the scope itself, if it carries one.
    identifier: Option<String>,
    /// The identifiers of the model-level `<parameter>` objects of the scope. A `<localParameter>`
    /// is a class of its own and joins no set here: no rule of the package names one.
    parameters: BTreeSet<String>,
    /// The identifiers of the `<comp:submodel>` objects of the scope.
    submodels: BTreeSet<String>,
    /// The identifiers of the `<comp:deletion>` objects of the scope, wherever the scope holds
    /// them: a deletion lives in a submodel, and the rules that name a deletion of a model mean
    /// the deletions of its submodels.
    deletions: BTreeSet<String>,
    /// The identifiers of the `<comp:port>` objects of the scope (rule `comp-10303`).
    ports: BTreeSet<String>,
    /// The identifier set of rule `comp-10301`: every value held, and whether a comp object holds
    /// it.
    identifiers: BTreeMap<String, IdentifierRecord>,
    /// The `comp:modelRef` value of every submodel of the scope, with the submodel itself (rule
    /// `comp-20616`).
    submodel_refs: Vec<(Option<String>, XmlElement)>,
    /// Every identifier of the `SId` namespace the scope holds, to the elements that hold it: the
    /// core `id` of a core object, the `comp:id` of a comp object (a Version 1 document writes it
    /// prefixed; a Version 2 document writes it unprefixed, which the core spelling already holds),
    /// and the `package:id` of an object of another package, which rules `comp-20702` in both
    /// versions admit (see the resolver module for the calibration). A value two elements hold is
    /// kept twice: the resolver reports nothing an ambiguous identifier names (brief 3.4), and the
    /// duplicate is the uniqueness rules' report (brief 3.5). The `<port>` objects are not here -
    /// their identifiers are a namespace of their own ([`Self::ports`]).
    objects: BTreeMap<String, Vec<XmlElement>>,
    /// Every `metaid` the scope holds, to the elements that hold it, for the `metaIdRef` of rule
    /// `comp-20704`. As above, a value two elements hold is kept twice and resolves to nothing.
    metaids: BTreeMap<String, Vec<XmlElement>>,
    /// The `<port>` objects of the scope, by their own identifier (rule `comp-10303`), for the
    /// `portRef` of rule `comp-20701`.
    port_elements: BTreeMap<String, Vec<XmlElement>>,
    /// The `<submodel>` objects of the scope, by identifier: the target a `comp:submodelRef`
    /// names, which the resolver follows to the model the submodel instantiates. An identifier
    /// two submodels hold names no single submodel (rule `comp-10301` reports the duplicate), and
    /// the resolver resolves no reference through it.
    submodel_elements: BTreeMap<String, Vec<XmlElement>>,
    /// The `<deletion>` objects the scope holds, by identifier: the target the `comp:deletion`
    /// attribute of a replaced element names (rule `comp-21005`). As above, an identifier two
    /// deletions hold resolves to nothing.
    deletion_elements: BTreeMap<String, Vec<XmlElement>>,
}

/// One identifier of a scope, as rule `comp-10301` holds it.
struct IdentifierRecord {
    /// The tag of the first object that held the value, for the report.
    first_tag: String,
    /// Whether a comp object holds the value, earlier objects included: a collision is this
    /// rule's only when a comp object takes part in it, because a collision of two core
    /// identifiers is the report of the core rule `10301`.
    any_comp: bool,
}

/// What the collection walk of [`validate_comp`] learns about the document.
#[derive(Default)]
struct CompCollection {
    /// The identifiers a `comp:modelRef` may name (rule `comp-20615`): the `<model>` of the
    /// document, every `<comp:modelDefinition>` and every `<comp:externalModelDefinition>`.
    models: BTreeSet<String>,
    /// The identifier of every model-shaped object of the document, mapped to the tag of the
    /// first holder (rule `comp-10302`).
    model_ids: BTreeMap<String, String>,
    /// One scope per model-shaped element, in document order.
    scopes: Vec<ModelScope>,
    /// Whether the document declares a published comp namespace on its root. The uniqueness rules
    /// and the cycle rules are statements about a document that *uses* the package - they name
    /// core objects, which no rule of a document without the package asks anything of - so they
    /// report only under this gate; the per-element checks keep the namespace-based reach of the
    /// rest of the module.
    package_declared: bool,
}

impl CompCollection {
    /// Collects what the two walks of [`validate_comp`] need, in one walk of the document.
    ///
    /// # Errors
    ///
    /// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of
    /// the current thread has fired.
    fn collect(
        root: &XmlElement,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<CompCollection> {
        let mut collection = CompCollection {
            package_declared: declares_package_namespace(root, NS_COMP.0),
            ..CompCollection::default()
        };
        let classes = IdentifierClasses::of(root);
        collection.walk(root, issues, &classes, None, check)?;
        Ok(collection)
    }

    /// Visits one element and its descendants in document order.
    ///
    /// # Errors
    ///
    /// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of
    /// the current thread has fired.
    fn walk(
        &mut self,
        element: &XmlElement,
        issues: &mut Vec<SbmlIssue>,
        classes: &IdentifierClasses,
        scope: Option<usize>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        // The three classes of rule comp-10302, and the resolution set of comp-20615: registered
        // before the scope opens, because the identifier of a model joins the document-wide set
        // whatever scope it opens.
        if let Some((identifier, tag)) = document_model_identifier(element) {
            self.register_model_identifier(&identifier, tag, element, issues);
        }
        let scope = match scope_kind(element) {
            Some(kind) => Some(self.open_scope(element, kind)),
            None => scope,
        };
        if let Some(index) = scope {
            self.collect_into_scope(element, index, issues, classes);
        }
        for child in element.child_elements() {
            // The content of an `annotation` or a `notes` is not model content, so no identifier
            // written there joins a set and no rule speaks about the elements inside one.
            if child.is_free_form_payload() {
                continue;
            }
            self.walk(&child, issues, classes, scope, check)?;
        }
        Ok(())
    }

    /// Opens the scope of a model-shaped element and returns its index.
    fn open_scope(&mut self, element: &XmlElement, kind: ScopeKind) -> usize {
        let identifier = element.get_attribute("id");
        let mut identifiers: BTreeMap<String, IdentifierRecord> = BTreeMap::new();
        // The rule names the Model object itself among the classes whose identifiers are unique in
        // the model. A `<model>` registers its own identifier through the core class list like any
        // other core element; a `<comp:modelDefinition>` carries a tag the list does not name, so
        // it joins the set here, under the class name the rule uses for it.
        if self.package_declared && kind == ScopeKind::ModelDefinition {
            if let Some(identifier) = &identifier {
                identifiers.insert(
                    identifier.clone(),
                    IdentifierRecord {
                        first_tag: "model".to_string(),
                        any_comp: false,
                    },
                );
            }
        }
        let index = self.scopes.len();
        self.scopes.push(ModelScope {
            element: element.clone(),
            identifier,
            parameters: BTreeSet::new(),
            submodels: BTreeSet::new(),
            deletions: BTreeSet::new(),
            ports: BTreeSet::new(),
            identifiers,
            submodel_refs: Vec::new(),
            objects: BTreeMap::new(),
            metaids: BTreeMap::new(),
            port_elements: BTreeMap::new(),
            submodel_elements: BTreeMap::new(),
            deletion_elements: BTreeMap::new(),
        });
        index
    }

    /// Holds one identifier of rule `comp-10302`, reporting the second holder of a value.
    fn register_model_identifier(
        &mut self,
        identifier: &str,
        tag: &str,
        element: &XmlElement,
        issues: &mut Vec<SbmlIssue>,
    ) {
        self.models.insert(identifier.to_string());
        if !self.package_declared {
            return;
        }
        match self.model_ids.get(identifier) {
            None => {
                self.model_ids
                    .insert(identifier.to_string(), tag.to_string());
            }
            Some(first_tag) => {
                let message = format!(
                    "The identifier value '{identifier}' of this <{tag}> is already held by the \
                     <{first_tag}> of this document: the identifiers of the models, of the model \
                     definitions and of the external model definitions are one namespace. \
                     (Rule comp-10302.)"
                );
                issues.push(SbmlIssue::new("comp-10302", element, message));
            }
        }
    }

    /// Collects the facts one element contributes to the scope it stands in.
    fn collect_into_scope(
        &mut self,
        element: &XmlElement,
        index: usize,
        issues: &mut Vec<SbmlIssue>,
        classes: &IdentifierClasses,
    ) {
        let tag = element.tag_name();
        let namespace = element.element().namespace();
        let is_core = namespace
            .as_ref()
            .is_some_and(|it| is_core_namespace(it.uri()));
        let is_comp = namespace
            .as_ref()
            .is_some_and(|it| is_package_namespace_of(it.uri(), NS_COMP.0));
        let scope = &mut self.scopes[index];
        if is_core {
            // The attribute read is gated on what the element can contribute: a document without
            // the package needs nothing but the parameters of the scope, and a large model of a
            // document that does not use the package holds many elements the rules never name.
            let contributes = self.package_declared && classes.core.contains(&tag.as_str());
            if contributes || tag.as_str() == "parameter" {
                if let Some(id) = unprefixed_attribute(element, "id") {
                    if contributes {
                        Self::register_identifier(scope, &id, &tag, false, element, issues);
                    }
                    if tag.as_str() == "parameter" {
                        scope.parameters.insert(id);
                    }
                }
            }
        }
        if is_comp {
            if self.package_declared && classes.comp.contains(&tag.as_str()) {
                if let Some(id) = comp_attribute(element, "id") {
                    Self::register_identifier(scope, &id, &tag, true, element, issues);
                }
            }
            match tag.as_str() {
                "submodel" => {
                    if let Some(id) = comp_attribute(element, "id") {
                        scope.submodels.insert(id.clone());
                        scope
                            .submodel_elements
                            .entry(id)
                            .or_default()
                            .push(element.clone());
                    }
                    scope
                        .submodel_refs
                        .push((comp_attribute(element, "modelRef"), element.clone()));
                }
                "deletion" => {
                    if let Some(id) = comp_attribute(element, "id") {
                        scope.deletions.insert(id.clone());
                        scope
                            .deletion_elements
                            .entry(id)
                            .or_default()
                            .push(element.clone());
                    }
                }
                "port" => {
                    if let Some(id) = comp_attribute(element, "id") {
                        if self.package_declared && !scope.ports.insert(id.clone()) {
                            let message = format!(
                                "The 'comp:id' value '{id}' of this <port> is already the \
                                 identifier of another <port> of the model. (Rule comp-10303.)"
                            );
                            issues.push(SbmlIssue::new("comp-10303", element, message));
                        }
                        if self.package_declared {
                            scope
                                .port_elements
                                .entry(id)
                                .or_default()
                                .push(element.clone());
                        }
                    }
                }
                _ => {}
            }
        }
        // The resolution sets of the composition rules (the `resolver` module): every identifier
        // of the `SId` namespace the scope holds and every `metaid`, for rules `comp-20701` to
        // `comp-20704`. Gated on the package, as the cycle and uniqueness rules are: a document
        // that does not use the package reports none of them, and its walk collects nothing. The
        // scope-opening elements are not members of their own scope, and a `<port>` holds an
        // identifier of a namespace of its own (`comp-10303`), which no `idRef` may name.
        if self.package_declared && scope_kind(element).is_none() {
            for (name, value) in element.attributes() {
                let local = name.local_name_str();
                if local == "id" {
                    // A `<port>` holds an identifier of a namespace of its own (rule comp-10303),
                    // which no `idRef` may name; every other element's `id` joins the set.
                    if !(is_comp && tag.as_str() == "port") {
                        scope
                            .objects
                            .entry(value.as_str().to_string())
                            .or_default()
                            .push(element.clone());
                    }
                } else if local == "metaid" {
                    // A metaid is a document-wide identifier like any other: a port holds one,
                    // and a `metaIdRef` may name it.
                    scope
                        .metaids
                        .entry(value.as_str().to_string())
                        .or_default()
                        .push(element.clone());
                }
            }
        }
    }

    /// Holds one identifier in the set of rule `comp-10301`, reporting the later element of a
    /// collision in which a comp object takes part.
    fn register_identifier(
        scope: &mut ModelScope,
        id: &str,
        tag: &str,
        is_comp: bool,
        element: &XmlElement,
        issues: &mut Vec<SbmlIssue>,
    ) {
        if !scope.identifiers.contains_key(id) {
            scope.identifiers.insert(
                id.to_string(),
                IdentifierRecord {
                    first_tag: tag.to_string(),
                    any_comp: is_comp,
                },
            );
            return;
        }
        // The later element of the pair is this one, whichever side it is: a collision of two core
        // identifiers is the core rule's report and this rule adds none, but a collision a comp
        // object takes part in is this rule's. An element that repeats a value several earlier
        // objects already used is reported once, not once per earlier holder.
        let record = scope.identifiers.get_mut(id).expect("checked above");
        let report = is_comp || record.any_comp;
        let first_tag = record.first_tag.clone();
        record.any_comp |= is_comp;
        if report {
            let message = if is_comp {
                format!(
                    "The 'comp:id' value '{id}' of this <{tag}> is already the identifier of the \
                     <{first_tag}> of the model: the identifiers of the comp package are one \
                     namespace with the core identifiers of the model. (Rule comp-10301.)"
                )
            } else {
                format!(
                    "The 'id' value '{id}' of this <{tag}> is already the identifier of an object \
                     of the comp package: the identifiers of the comp package are one namespace \
                     with the core identifiers of the model. (Rule comp-10301.)"
                )
            };
            issues.push(SbmlIssue::new("comp-10301", element, message));
        }
    }

    /// The scope the element stands in, found by the identity of the model-shaped element the
    /// collection walk opened it for.
    fn scope_of(&self, element: &XmlElement) -> Option<usize> {
        self.scopes
            .iter()
            .position(|scope| scope.element == *element)
    }

    /// ### Rules comp-20616 and comp-20617
    ///
    /// `comp-20616`: "A Model object must not contain a Submodel which references that Model
    /// object itself." `comp-20617`: the same for a reference through a chain of Model/Submodel
    /// pairs. Both are statements about the graph the document's submodels draw over the document's
    /// models, so they are reported once the whole graph is collected.
    ///
    /// The count of `comp-20617` reports is the count the suite's documents state: one per pair of
    /// models that a cycle links - a two-model cycle reports once, a three-model cycle three times
    /// (its three pairs), and a cycle of `n` models `n(n-1)/2` times. A pair whose two models a
    /// cycle links is exactly a pair of models that reach each other, which is what the strongly
    /// connected components of the reference graph hold.
    ///
    /// A reference to an external model definition names a model the crate never opens, and a
    /// reference that names no model at all is rule `comp-20615`'s report; neither is an edge of
    /// the graph, so a cycle that runs through an external document is not this check's to report
    /// (task brief 3.4). An identifier held by two model-shaped objects - rule `comp-10302`'s
    /// report - names no single model either, and gets no edge: the check stays silent about which
    /// of the two a reference means.
    fn report_reference_cycles(&self, issues: &mut Vec<SbmlIssue>) {
        if !self.package_declared {
            return;
        }
        // comp-20616: a submodel whose modelRef is the identifier of the model that holds it.
        for scope in &self.scopes {
            let Some(identifier) = &scope.identifier else {
                continue;
            };
            for (model_ref, submodel) in &scope.submodel_refs {
                if model_ref.as_deref() == Some(identifier.as_str()) {
                    let message = "The 'comp:modelRef' attribute of this <submodel> names the \
                                   identifier of the model that contains it: a model must not \
                                   contain a submodel that references the model itself. \
                                   (Rule comp-20616.)"
                        .to_string();
                    issues.push(SbmlIssue::new("comp-20616", submodel, message));
                }
            }
        }
        // comp-20617: the pairs of models a cycle links.
        let edges = self.cycle_edges();
        let components = strongly_connected_components(self.scopes.len(), &edges);
        let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (index, &component) in components.iter().enumerate() {
            groups.entry(component).or_default().push(index);
        }
        for group in groups.values() {
            if group.len() < 2 {
                // A component of one model is a self-reference, which rule comp-20616 reports;
                // a cycle of the graph links at least two models.
                continue;
            }
            for (position, &first) in group.iter().enumerate() {
                for &second in &group[position + 1..] {
                    let name_of = |index: usize| {
                        self.scopes[index]
                            .identifier
                            .as_deref()
                            .unwrap_or("the anonymous model")
                    };
                    let message = format!(
                        "The models '{}' and '{}' are in a cycle of submodel references: a chain \
                         of submodels leads from each to the other, and a model must not contain a \
                         submodel that references it, directly or through such a chain. \
                         (Rule comp-20617.)",
                        name_of(first),
                        name_of(second)
                    );
                    issues.push(SbmlIssue::new(
                        "comp-20617",
                        &self.scopes[first].element,
                        message,
                    ));
                }
            }
        }
    }

    /// The edges of the cycle graph: one per submodel whose `comp:modelRef` names a model of the
    /// document, from the scope that holds the submodel to the scope it names. See
    /// [`CompCollection::report_reference_cycles`] for what is not an edge.
    fn cycle_edges(&self) -> Vec<Vec<usize>> {
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for scope in &self.scopes {
            if let Some(identifier) = &scope.identifier {
                *counts.entry(identifier.as_str()).or_default() += 1;
            }
        }
        let mut edges = vec![Vec::new(); self.scopes.len()];
        for (index, scope) in self.scopes.iter().enumerate() {
            let Some(source) = &scope.identifier else {
                continue;
            };
            for (model_ref, _) in &scope.submodel_refs {
                // A self-reference is rule comp-20616's report, not an edge of the cycle graph.
                let Some(target) = model_ref.as_deref() else {
                    continue;
                };
                if target == source || counts.get(target) != Some(&1) {
                    continue;
                }
                if let Some(destination) = self
                    .scopes
                    .iter()
                    .position(|it| it.identifier.as_deref() == Some(target))
                {
                    edges[index].push(destination);
                }
            }
        }
        edges
    }
}

/// The strongly connected components of a directed graph, with an iterative Tarjan algorithm: a
/// chain of thousands of models must not overflow the stack (task brief W6).
///
/// Returns, for every node, the index of its component; the components are numbered in the order
/// Tarjan finds them, which is the order of their "roots".
fn strongly_connected_components(node_count: usize, edges: &[Vec<usize>]) -> Vec<usize> {
    let mut index = vec![usize::MAX; node_count];
    let mut lowlink = vec![0usize; node_count];
    let mut on_stack = vec![false; node_count];
    let mut stack: Vec<usize> = Vec::new();
    let mut component = vec![usize::MAX; node_count];
    let mut next_index = 0usize;
    let mut component_count = 0usize;
    // One frame per open node: the node, and the position of its next edge to follow.
    let mut frames: Vec<(usize, usize)> = Vec::new();
    for start in 0..node_count {
        if index[start] != usize::MAX {
            continue;
        }
        index[start] = next_index;
        lowlink[start] = next_index;
        next_index += 1;
        stack.push(start);
        on_stack[start] = true;
        frames.push((start, 0));
        while !frames.is_empty() {
            let finished = {
                let Some((node, edge)) = frames.last_mut() else {
                    break;
                };
                if *edge < edges[*node].len() {
                    let next = edges[*node][*edge];
                    *edge += 1;
                    if index[next] == usize::MAX {
                        index[next] = next_index;
                        lowlink[next] = next_index;
                        next_index += 1;
                        stack.push(next);
                        on_stack[next] = true;
                        frames.push((next, 0));
                    } else if on_stack[next] {
                        lowlink[*node] = lowlink[*node].min(index[next]);
                    }
                    false
                } else {
                    true
                }
            };
            if finished {
                let (node, _) = frames.pop().expect("the frame was just read");
                if lowlink[node] == index[node] {
                    loop {
                        let member = stack.pop().expect("the component is not empty");
                        on_stack[member] = false;
                        component[member] = component_count;
                        if member == node {
                            break;
                        }
                    }
                    component_count += 1;
                }
                if let Some((parent, _)) = frames.last() {
                    let low = lowlink[node];
                    lowlink[*parent] = lowlink[*parent].min(low);
                }
            }
        }
    }
    component
}

/// Checks every comp element of `root` against the rules of this module.
///
/// `scope` is the index in [`CompCollection::scopes`] of the model-shaped element the walk stands
/// in, if any: the reference rules name an object of the model that contains the pointing element,
/// and the collection walk collected those objects per scope. The walk opens a scope exactly where
/// the collection walk opened one, so the two agree on every element.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
/// current thread has fired.
fn check_rules(
    element: &XmlElement,
    collection: &CompCollection,
    issues: &mut Vec<SbmlIssue>,
    scope: Option<usize>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    let scope = if scope_kind(element).is_some() {
        collection.scope_of(element)
    } else {
        scope
    };
    if is_package_element(element, NS_COMP.0) {
        // Each check reports at most one issue per element and rule, with a rule id of its own, so
        // an element that breaks one rule twice (a submodel missing both required attributes, a port
        // missing one and carrying another it does not permit) is one report. That is the crate's
        // convention and what the corpus's duplicate check enforces. The reference rules below are
        // the exception the collection walk justifies: each names one attribute and one class of
        // object, and an element that breaks two of them (a replaced element naming neither its
        // submodel nor its deletion) breaks two rules, which are two reports.
        check_core_attributes(element, issues);
        check_required_attributes(element, issues);
        check_pointing(element, issues);
        check_model_ref(element, &collection.models, issues);
        check_content_model(element, issues);
        check_single_reference(element, issues);
        check_deprecated_spelling(element, issues);
        check_source_uri(element, issues);
        check_submodel_conversion_factors(element, collection, scope, issues);
        check_replaced_references(element, collection, scope, issues);
    }
    for child in element.child_elements() {
        // The content of an `annotation` or a `notes` is not model content, so no comp rule speaks
        // about the elements inside one.
        if child.is_free_form_payload() {
            continue;
        }
        check_rules(&child, collection, issues, scope, check)?;
    }
    Ok(())
}

/// The allowed, unique and required children of a comp element.
///
/// Those three checks are called by the type check, and of the elements of this package the type
/// check reaches only a `modelDefinition`, which it walks as the model it is. It holds no view of
/// any other comp element, because the `SBase` extension lives on objects of the core and of every
/// other package. Without this call the rows of `ALLOWED_CHILDREN`, `UNIQUE_CHILDREN` and
/// `REQUIRED_CHILDREN` that describe the others would be inert data - the "wired on paper" state
/// this module exists to avoid.
///
/// The call is made once per element, by the document pass that calls this module, so a comp
/// element is checked exactly once. The elements of the packages the typed walk *does* reach (FBC,
/// Layout, Qual) and the model definitions are not checked here: the walk already checks them, and
/// a second call would report one mistake twice. The `<sbml>` container is not an element of this package either, so
/// the two rules about its comp lists (`comp-20205`, `comp-20211`) come from the walk, which
/// reaches the root.
fn check_content_model(element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if element.tag_name() == "modelDefinition" {
        return;
    }
    validate_allowed_children(element, issues);
    validate_unique_children(element, issues);
    // The three families differ in how they treat a document that binds another published version of
    // the package, and the difference is not arbitrary. The allowed-children and unique-children
    // checks look at each *child's* namespace and only count a child whose namespace is one of the
    // modelled ones, so a comp Version 2 document's children are already outside them. The
    // required-children check has no such filter - it looks for a child by name - so it is the one
    // place where a Version 1 table could be applied to a Version 2 document. It must not be:
    // comp Version 2 *removes* all four rules of that family (`comp-20104`, `comp-20206`,
    // `comp-20502` and `comp-20604` are "(Rule removed because it does not apply to this version of
    // the specification.)" in `sbml-level-3/version-2/comp/spec/apdx-validation.tex`), and the
    // withdrawal table (`crate::constants::packages::is_withdrawn`) is where that is recorded. The
    // check asks it, so the three families agree on the version whose content model is checked, and
    // the answer is per *rule* rather than per package version: a rule the document's own version
    // keeps is checked exactly as it was.
    if !required_children_are_withdrawn(element) {
        validate_required_children(element, issues);
    }
}

/// ### Rule comp-20710
/// "Apart from the general notes and annotation subobjects permitted on all SBML objects, an
/// `SBaseRef` object may only contain a single `SBaseRef` child."
///
/// This is the one content-model rule of the package that the child tables cannot express: the
/// element has two legal spellings of the child (`sBaseRef` and the deprecated `sbaseRef`), and
/// `UNIQUE_CHILDREN` counts each name separately, so a document with one child of each spelling
/// passes a per-name check. The count is therefore the sum over the two names, which is a property
/// of one element rather than of a row of a table, and it lives here.
///
/// The classes derived from `SBaseRef` (`port`, `deletion`, `replacedElement` and `replacedBy`) are
/// `SBaseRef` objects as well, so the rule applies to them too.
fn check_single_reference(element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let tag = element.tag_name();
    if !matches!(
        tag.as_str(),
        "sBaseRef" | "sbaseRef" | "port" | "deletion" | "replacedElement" | "replacedBy"
    ) {
        return;
    }
    let children = element
        .child_elements()
        .into_iter()
        .filter(|child| child.tag_name() == "sBaseRef" || child.tag_name() == "sbaseRef")
        .filter(|child| is_package_namespace_of(child.namespace_url().as_str(), NS_COMP.0))
        .map(|child| child.tag_name())
        .collect::<Vec<_>>();
    if children.len() <= 1 {
        return;
    }
    let message = format!(
        "The <{tag}> object contains {} SBaseRef children ({}); the rule permits a single one. \
         (Rule comp-20710.)",
        children.len(),
        children.join(", ")
    );
    issues.push(SbmlIssue::new("comp-20710", element, message));
}

/// The value of the comp-namespaced attribute `name` of `element`, if it has one.
fn comp_attribute(element: &XmlElement, name: &str) -> Option<String> {
    crate::constants::package_identity::package_attribute(element, NS_COMP.0, name)
}

/// A comp class whose rule states the *core* half of its attribute set, and the rule that says so.
///
/// A rule that reads "may have the optional attributes `metaid` and `sboTerm` defined by SBML Level 3
/// Core. No other attributes from the SBML Level 3 Core namespace **or** the Hierarchical Model
/// Composition namespace are permitted" covers both halves of the attribute set in one sentence, and
/// the six list containers are worded that way. The other classes have two rules: a `<submodel>`
/// states its comp attributes in `comp-20607` and its core ones in `comp-20601`. Both shapes are rows
/// here, because the check is the same; the difference is only which rule the report names.
///
/// The five rows at the end are the classes whose Level 3 **Version 2** appendix states the core
/// half of their attribute set (`comp-20715`, `comp-20805`, `comp-20904`, `comp-21011` and
/// `comp-21105`): the Version 1 appendix states none of them, so the rows are gated to a Version 2
/// document, and their permitted set names the two identity attributes a Version 2 document writes
/// unprefixed (`id` and `name`, which are the `comp:id` and `comp:name` of the class) beside the two
/// every class permits.
const CORE_ATTRIBUTE_RULES: &[CoreAttributeRule] = &[
    // The six list containers: one rule for both halves.
    CoreAttributeRule {
        element: "listOfReplacedElements",
        rule: "comp-20103",
        permitted: &["metaid", "sboTerm"],
        level3_version_2_only: false,
    },
    CoreAttributeRule {
        element: "listOfModelDefinitions",
        rule: "comp-20209",
        permitted: &["metaid", "sboTerm"],
        level3_version_2_only: false,
    },
    CoreAttributeRule {
        element: "listOfExternalModelDefinitions",
        rule: "comp-20210",
        permitted: &["metaid", "sboTerm"],
        level3_version_2_only: false,
    },
    CoreAttributeRule {
        element: "listOfSubmodels",
        rule: "comp-20505",
        permitted: &["metaid", "sboTerm"],
        level3_version_2_only: false,
    },
    CoreAttributeRule {
        element: "listOfPorts",
        rule: "comp-20506",
        permitted: &["metaid", "sboTerm"],
        level3_version_2_only: false,
    },
    CoreAttributeRule {
        element: "listOfDeletions",
        rule: "comp-20606",
        permitted: &["metaid", "sboTerm"],
        level3_version_2_only: false,
    },
    // The two classes whose core half is a rule of its own.
    CoreAttributeRule {
        element: "submodel",
        rule: "comp-20601",
        permitted: &["metaid", "sboTerm"],
        level3_version_2_only: false,
    },
    CoreAttributeRule {
        element: "externalModelDefinition",
        rule: "comp-20301",
        permitted: &["metaid", "sboTerm"],
        level3_version_2_only: false,
    },
    // The five classes the Level 3 Version 2 appendix adds.
    CoreAttributeRule {
        element: "sBaseRef",
        rule: "comp-20715",
        permitted: &["id", "name", "metaid", "sboTerm"],
        level3_version_2_only: true,
    },
    CoreAttributeRule {
        element: "port",
        rule: "comp-20805",
        permitted: &["id", "name", "metaid", "sboTerm"],
        level3_version_2_only: true,
    },
    CoreAttributeRule {
        element: "deletion",
        rule: "comp-20904",
        permitted: &["id", "name", "metaid", "sboTerm"],
        level3_version_2_only: true,
    },
    CoreAttributeRule {
        element: "replacedElement",
        rule: "comp-21011",
        permitted: &["id", "name", "metaid", "sboTerm"],
        level3_version_2_only: true,
    },
    CoreAttributeRule {
        element: "replacedBy",
        rule: "comp-21105",
        permitted: &["id", "name", "metaid", "sboTerm"],
        level3_version_2_only: true,
    },
];

/// One row of [`CORE_ATTRIBUTE_RULES`].
struct CoreAttributeRule {
    /// The element the rule is about.
    element: &'static str,
    /// The rule violated by an unprefixed attribute the class does not permit.
    rule: &'static str,
    /// The unprefixed attributes the class permits.
    permitted: &'static [&'static str],
    /// Whether the rule is stated by the Level 3 Version 2 appendix alone: a Version 1 document
    /// (and a document of any other level) is not reported under it.
    level3_version_2_only: bool,
}

/// Reports an unprefixed attribute of a comp element whose class permits only `metaid` and
/// `sboTerm`.
///
/// This is the *core* half of the attribute set, and it is here because two mechanisms own the two
/// halves of a result like "no other attributes from the SBML Level 3 Core namespace or the
/// Hierarchical Model Composition namespace are permitted":
///
///  * the comp-namespaced half is a row of the package-rule table, applied to every element of
///    the document by [`crate::validation::validate_package_rules`];
///  * the core half is the element's row of
///    [`ALLOWED_ATTRIBUTES`](crate::constants::element::ALLOWED_ATTRIBUTES), applied by the core type
///    check - which cannot see a comp element, because the walk does not reach one. The six classes
///    below are the ones whose rule covers both halves in one sentence, and the corpus pins the
///    shape they are violated by (`<comp:listOfReplacedElements constant="false">`,
///    `<comp:listOfModelDefinitions id="err">`).
///
/// The two classes below whose core half is a rule of its own are rows as well (`comp-20601` for a
/// `<submodel>`, `comp-20301` for an `<externalModelDefinition>`), as are the five classes the
/// Level 3 Version 2 appendix adds (`comp-20715`, `comp-20805`, `comp-20904`, `comp-21011`,
/// `comp-21105`), so this check is the whole of the package's core-half coverage: a comp class
/// *not* in the table is one whose core half no rule of this crate states, and an unprefixed
/// attribute of it is left alone.
fn check_core_attributes(element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let tag = element.tag_name();
    let attributes = element.attributes();
    let is_version_2 = document_level_version(element) == Some(LevelVersion::L3V2);
    for core_rule in CORE_ATTRIBUTE_RULES {
        if core_rule.element != tag.as_str() {
            continue;
        }
        if core_rule.level3_version_2_only && !is_version_2 {
            continue;
        }
        // One report per element and rule: an element with two unpermitted attributes breaks the
        // rule once in the terms the specification uses.
        // In a Level 3 Version 2 document the unprefixed `id` and `name` of a comp object are its
        // `comp:id` and `comp:name` (`crate::constants::package_identity`), unless the element
        // writes both spellings.
        let unpermitted = attributes.keys().find(|attribute| {
            let local = attribute.local_name_str();
            let core_spelling = core_spelling_package(element, local) == Some(NS_COMP.0)
                && !has_prefixed(element, NS_COMP.0, local);
            attribute.namespace().is_none()
                && !core_rule.permitted.contains(&local)
                && !core_spelling
        });
        let Some(unpermitted) = unpermitted else {
            return;
        };
        let message = format!(
            "The attribute [{}] of the element <{tag}> is not permitted here. (Rule {}.)",
            unpermitted.local_name_str(),
            core_rule.rule
        );
        issues.push(SbmlIssue::new(core_rule.rule, element, message));
        return;
    }
}

/// Reports a required comp attribute of `element` that has no value, under the rule of its class.
fn check_required_attributes(element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let tag = element.tag_name();
    let Some(required) = REQUIRED_ATTRIBUTES.get(tag.as_str()) else {
        return;
    };
    // Only the package's own requirements: the row of a model definition inherits the core
    // requirements of a model, and those belong to the core check and to the package that states
    // them (FBC's `fbc:strict` is the one example).
    let Some((prefix, local)) = required
        .iter()
        .map(|attribute| separate_prefix_name(attribute))
        .find(|(prefix, local)| *prefix == NS_COMP.0 && comp_attribute(element, local).is_none())
    else {
        return;
    };
    debug_assert_eq!(prefix, NS_COMP.0);
    // The rule of the class. A literal per class rather than a row of a table: the emitted-id check
    // of this crate reads the emitted ids statically, and a table of tuples is not a shape it
    // follows. In a Level 3 Version 2 document the required identifier of a Port is its core `id`
    // attribute, and the Version 2 appendix states that requirement under comp-20805 rather than
    // under the pointing rule comp-20803; the read above resolves either spelling of the port's
    // identifier, so a port without one is reported under its document version's rule.
    let version_2 = document_level_version(element) == Some(LevelVersion::L3V2);
    let rule = match tag.as_str() {
        "submodel" => "comp-20607",
        "externalModelDefinition" => "comp-20303",
        "port" => {
            if version_2 {
                "comp-20805"
            } else {
                "comp-20803"
            }
        }
        "replacedElement" => "comp-21003",
        "replacedBy" => "comp-21103",
        _ => return,
    };
    let message = if tag.as_str() == "port" && version_2 {
        format!(
            "The <{tag}> object must have a value for the required SBML core attribute \
             '{local}'. (Rule {rule}.)"
        )
    } else {
        format!(
            "The <{tag}> object must have a value for the required attribute 'comp:{local}'. \
             (Rule {rule}.)"
        )
    };
    issues.push(SbmlIssue::new(rule, element, message));
}

/// Reports a pointing class that names no target, or more than one, under the two rules of its row.
fn check_pointing(element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let tag = element.tag_name();
    for pointing in POINTING_RULES {
        if pointing.element != tag.as_str() {
            continue;
        }
        let named = pointing
            .attributes
            .iter()
            .filter(|attribute| comp_attribute(element, attribute).is_some())
            .copied()
            .collect::<Vec<_>>();
        if named.is_empty() {
            let message = format!(
                "The <{tag}> object must have a value for one of the attributes {}: it points at \
                 no object. (Rule {}.)",
                named_list(pointing.attributes),
                pointing.at_least_one
            );
            issues.push(SbmlIssue::new(pointing.at_least_one, element, message));
        } else if named.len() > 1 {
            let message = format!(
                "The <{tag}> object can have a value for only one of the attributes {}, and it \
                 has a value for {}. (Rule {}.)",
                named_list(pointing.attributes),
                named
                    .iter()
                    .map(|it| format!("'comp:{it}'"))
                    .collect::<Vec<_>>()
                    .join(", "),
                pointing.at_most_one
            );
            issues.push(SbmlIssue::new(pointing.at_most_one, element, message));
        }
        return;
    }
}

/// The attributes of a pointing rule, spelled for a message: `'comp:portRef', 'comp:idRef'`.
fn named_list(attributes: &[&str]) -> String {
    attributes
        .iter()
        .map(|it| format!("'comp:{it}'"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Reports a submodel whose `comp:modelRef` names no model of the document.
fn check_model_ref(element: &XmlElement, models: &BTreeSet<String>, issues: &mut Vec<SbmlIssue>) {
    if element.tag_name().as_str() != "submodel" {
        return;
    }
    let Some(model_ref) = comp_attribute(element, "modelRef") else {
        // A missing one is the required-attribute rule's business, and that rule is checked first.
        return;
    };
    if models.contains(&model_ref) {
        return;
    }
    let message = format!(
        "The 'comp:modelRef' attribute of this <submodel> names '{model_ref}', which is not the \
         identifier of a <model>, a <comp:modelDefinition> or a <comp:externalModelDefinition> of \
         this document. (Rule {MODEL_REF_RULE}.)"
    );
    issues.push(SbmlIssue::new("comp-20615", element, message));
}

/// ### Rule comp-20711
/// "The 'sbaseRef' spelling of an SBaseRef child of an SBaseRef object is considered deprecated,
/// and 'sBaseRef' should be used instead."
///
/// The rule is a consistency (`should`) rule: the deprecated spelling is legal and the crate reads
/// it, so the report is a Warning and the crate never writes the spelling. The check is about the
/// *child* of an SBaseRef object - the six classes of the package that derive from `SBaseRef` are
/// `SBaseRef` objects as well - and it reports once per deprecated child.
fn check_deprecated_spelling(element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let tag = element.tag_name();
    if !matches!(
        tag.as_str(),
        "sBaseRef" | "sbaseRef" | "port" | "deletion" | "replacedElement" | "replacedBy"
    ) {
        return;
    }
    for child in element.child_elements() {
        if child.tag_name().as_str() != "sbaseRef"
            || !is_package_namespace_of(child.namespace_url().as_str(), NS_COMP.0)
        {
            continue;
        }
        let message = format!(
            "The <sbaseRef> child of this <{tag}> is spelled with the deprecated 'sbaseRef': the \
             rule considers that spelling deprecated, and 'sBaseRef' should be used instead. \
             (Rule comp-20711.)"
        );
        issues.push(SbmlIssue::new("comp-20711", &child, message));
    }
}

/// ### Rule comp-20307
/// "The value of a comp:source attribute on an ExternalModelDefinition object must always conform
/// to the syntax of the XML Schema 1.0 data type anyURI."
///
/// The specification names the data type without defining its lexical space, so the check
/// implements the syntax the reference implementation enforces and the six documents of the suite
/// pin, and nothing stricter: the task brief ranks the suite's documents above the reference
/// implementation, and here the two agree, and the stricter reading of RFC 3986 (which rejects,
/// among other things, a space in a path) would report documents the suite accepts. The rules are:
///
///  * `[` and `]` are permitted only from the first `?` or `#` of the value on (the query and the
///    fragment are the part of a URI reference the reference implementation leaves them in);
///  * the value carries at most one `#`;
///  * a `:` that comes before any `/`, `?` or `#` introduces a scheme, which must be non-empty and
///    must start with an ASCII letter.
///
/// Everything else a document can write - a space, a quote, a percent sign that introduces nothing -
/// conforms, and the empty value conforms.
fn check_source_uri(element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    if element.tag_name().as_str() != "externalModelDefinition" {
        return;
    }
    let Some(source) = comp_attribute(element, "source") else {
        // A missing one is the required-attribute rule's business.
        return;
    };
    if is_valid_any_uri(&source) {
        return;
    }
    let message = format!(
        "The value '{source}' of the 'comp:source' attribute of this <externalModelDefinition> \
         does not conform to the syntax of the XML Schema data type anyURI. (Rule comp-20307.)"
    );
    issues.push(SbmlIssue::new("comp-20307", element, message));
}

/// Whether `value` conforms to the anyURI syntax [`check_source_uri`] states. See its doc comment
/// for the rules and for why they are not the full lexical space of RFC 3986.
fn is_valid_any_uri(value: &str) -> bool {
    // The brackets are permitted from the first query or fragment delimiter on.
    let tail = value.find(['?', '#']).unwrap_or(value.len());
    for (position, character) in value.char_indices() {
        if (character == '[' || character == ']') && position < tail {
            return false;
        }
    }
    // At most one fragment delimiter.
    if value.matches('#').count() > 1 {
        return false;
    }
    // A colon before any path, query or fragment delimiter introduces the scheme, which must
    // start with a letter. A colon later than that is part of a path segment and says nothing.
    if let Some(colon) = value.find(':') {
        let cut = value.find(['/', '?', '#']).unwrap_or(value.len());
        // The prefix before the colon is the scheme: it must be non-empty and start with a
        // letter. The first byte of a UTF-8 string is an ASCII letter only if the string starts
        // with one, so the test needs no decode.
        if colon < cut && (colon == 0 || !value.as_bytes()[0].is_ascii_alphabetic()) {
            return false;
        }
    }
    true
}

/// ### Rules comp-20622 and comp-20623
/// "The value of a comp:timeConversionFactor / comp:extentConversionFactor attribute on a given
/// Submodel object must be the identifier of a Parameter object defined in the same Model
/// containing the Submodel."
///
/// The parameters of the scope are the model-level `<parameter>` objects the collection walk
/// collected for the model that holds the submodel; a `<localParameter>` of a reaction is a class
/// of its own and does not satisfy either rule. A submodel that stands in no model reports nothing:
/// the check cannot establish the fact the rule needs (task brief 3.4). A value that does not
/// conform to the syntax of an `SId` is rule comp-20613/comp-20614's report; this check still asks
/// whether the value names a parameter of the model, because a value that is not an identifier of
/// anything cannot be the identifier of a parameter.
fn check_submodel_conversion_factors(
    element: &XmlElement,
    collection: &CompCollection,
    scope: Option<usize>,
    issues: &mut Vec<SbmlIssue>,
) {
    if element.tag_name().as_str() != "submodel" {
        return;
    }
    let Some(scope) = scope.and_then(|index| collection.scopes.get(index)) else {
        return;
    };
    if let Some(value) = comp_attribute(element, "timeConversionFactor") {
        if !scope.parameters.contains(&value) {
            let message = format!(
                "The 'comp:timeConversionFactor' attribute of this <submodel> names '{value}', \
                 which is not the identifier of a Parameter of the model containing the submodel. \
                 (Rule comp-20622.)"
            );
            issues.push(SbmlIssue::new("comp-20622", element, message));
        }
    }
    if let Some(value) = comp_attribute(element, "extentConversionFactor") {
        if !scope.parameters.contains(&value) {
            let message = format!(
                "The 'comp:extentConversionFactor' attribute of this <submodel> names '{value}', \
                 which is not the identifier of a Parameter of the model containing the submodel. \
                 (Rule comp-20623.)"
            );
            issues.push(SbmlIssue::new("comp-20623", element, message));
        }
    }
}

/// ### Rules comp-21004, comp-21005, comp-21006, comp-21104 and, in a Level 3 Version 1 document,
/// the Version 1 text of comp-21011.
///
/// `comp-21004`/`comp-21104`: the `comp:submodelRef` of a replaced element or of a replacedBy must
/// be the identifier of a Submodel present in the parent Model. `comp-21005`: the
/// `comp:deletion` of a replaced element must be the identifier of a Deletion present in the
/// parent Model - the deletions of a model are the ones its submodels hold. `comp-21006`: the
/// `comp:conversionFactor` of a replaced element must be the identifier of a Parameter present in
/// the parent Model.
///
/// The Version 1 text of `comp-21011` is a different rule: a ReplacedElement may not set both
/// `comp:deletion` and `comp:conversionFactor`, because a conversion factor is defined for a
/// target, and a deletion has no value to convert. The Version 2 appendix replaces the rule with
/// the attribute rule of [`CORE_ATTRIBUTE_RULES`], so the two texts are gated on the document's
/// version and the same id carries both.
///
/// An element that stands in no model reports nothing (task brief 3.4), and a value that does not
/// conform to the syntax of an `SId` is the value rule's report (comp-10308, comp-10309,
/// comp-10310); this check still asks about the target, because a value that is not an identifier
/// of anything cannot be the identifier of one.
fn check_replaced_references(
    element: &XmlElement,
    collection: &CompCollection,
    scope: Option<usize>,
    issues: &mut Vec<SbmlIssue>,
) {
    let tag = element.tag_name();
    if tag.as_str() != "replacedElement" && tag.as_str() != "replacedBy" {
        return;
    }
    if tag.as_str() == "replacedElement"
        && document_level_version(element) == Some(LevelVersion::L3V1)
        && comp_attribute(element, "deletion").is_some()
        && comp_attribute(element, "conversionFactor").is_some()
    {
        let message = "This <replacedElement> sets both 'comp:deletion' and \
                       'comp:conversionFactor': in Level 3 Version 1 a ReplacedElement may not \
                       define a conversion factor for a deletion. (Rule comp-21011.)"
            .to_string();
        issues.push(SbmlIssue::new("comp-21011", element, message));
    }
    let Some(scope) = scope.and_then(|index| collection.scopes.get(index)) else {
        return;
    };
    if tag.as_str() == "replacedElement" {
        if let Some(value) = comp_attribute(element, "submodelRef") {
            if !scope.submodels.contains(&value) {
                let message = format!(
                    "The 'comp:submodelRef' attribute of this <replacedElement> names '{value}', \
                     which is not the identifier of a Submodel of the model containing it. \
                     (Rule comp-21004.)"
                );
                issues.push(SbmlIssue::new("comp-21004", element, message));
            }
        }
    } else if let Some(value) = comp_attribute(element, "submodelRef") {
        if !scope.submodels.contains(&value) {
            let message = format!(
                "The 'comp:submodelRef' attribute of this <replacedBy> names '{value}', which is \
                 not the identifier of a Submodel of the model containing it. (Rule comp-21104.)"
            );
            issues.push(SbmlIssue::new("comp-21104", element, message));
        }
    }
    if tag.as_str() != "replacedElement" {
        return;
    }
    if let Some(value) = comp_attribute(element, "deletion") {
        if !scope.deletions.contains(&value) {
            let message = format!(
                "The 'comp:deletion' attribute of this <replacedElement> names '{value}', which \
                 is not the identifier of a Deletion of the model containing it. (Rule \
                 comp-21005.)"
            );
            issues.push(SbmlIssue::new("comp-21005", element, message));
        }
    }
    if let Some(value) = comp_attribute(element, "conversionFactor") {
        if !scope.parameters.contains(&value) {
            let message = format!(
                "The 'comp:conversionFactor' attribute of this <replacedElement> names '{value}', \
                 which is not the identifier of a Parameter of the model containing it. \
                 (Rule comp-21006.)"
            );
            issues.push(SbmlIssue::new("comp-21006", element, message));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{is_valid_any_uri, strongly_connected_components};
    use crate::{Sbml, SbmlIssue, SbmlIssueSeverity};

    const CORE: &str = "http://www.sbml.org/sbml/level3/version1/core";
    const COMP: &str = "http://www.sbml.org/sbml/level3/version1/comp/version1";
    const V2_CORE: &str = "http://www.sbml.org/sbml/level3/version2/core";
    const V2_COMP: &str = "http://www.sbml.org/sbml/level3/version2/comp/version2";

    /// The comp issue ids of a document, so that an assertion names the rule it is about.
    fn comp_issues(document: &str) -> Vec<String> {
        Sbml::read_str(document)
            .expect("the test document is well-formed XML")
            .validate()
            .expect("the tests register no cancellation trigger")
            .into_iter()
            .filter(|issue| issue.rule().starts_with("comp-"))
            .map(|issue| issue.rule().to_string())
            .collect()
    }

    fn issues(document: &str) -> Vec<SbmlIssue> {
        Sbml::read_str(document)
            .expect("the test document is well-formed XML")
            .validate()
            .expect("the tests register no cancellation trigger")
    }

    /// A document with a model and the given content, in the comp namespace.
    fn sbml_document(content: &str) -> String {
        format!(
            r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" comp:required="true" level="3" version="1">
                 <model id="m">{content}</model>
               </sbml>"#
        )
    }

    /// A document whose root carries the given content beside its model.
    fn definitions_document(content: &str, definitions: &str) -> String {
        format!(
            r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" comp:required="true" level="3" version="1">
                 <model id="m">{content}</model>
                 <comp:listOfModelDefinitions>{definitions}</comp:listOfModelDefinitions>
               </sbml>"#
        )
    }

    /// A Level 3 Version 2 document with the given content in its model, binding the comp
    /// Version 2 namespace.
    fn v2_document(content: &str) -> String {
        format!(
            r#"<sbml xmlns="{V2_CORE}" xmlns:comp="{V2_COMP}" comp:required="true" level="3"
                    version="2">
                 <model id="m">{content}</model>
               </sbml>"#
        )
    }

    #[test]
    fn a_document_that_uses_the_package_without_comp_required_is_reported() {
        // comp-20201: the attribute is mandatory for a document that uses the package, and the check
        // reads the root because that is the element the rule is about.
        let document = format!(
            r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" level="3" version="1">
                 <model id="m"/>
               </sbml>"#
        );
        assert_eq!(comp_issues(&document), vec!["comp-20201".to_string()]);

        // A document that does not use the package is not asked for it, and one that declares the
        // package with the attribute is complete.
        let without =
            format!(r#"<sbml xmlns="{CORE}" level="3" version="1"><model id="m"/></sbml>"#);
        assert!(comp_issues(&without).is_empty());
        let with = format!(
            r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" comp:required="true" level="3" version="1">
                 <model id="m"/>
               </sbml>"#
        );
        assert!(comp_issues(&with).is_empty());
    }

    #[test]
    fn the_core_half_of_a_class_that_states_it_separately_is_reported_under_its_own_rule() {
        // comp-20601: an unprefixed attribute of a `<submodel>` that is not `metaid`/`sboTerm`.
        let document = sbml_document(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="m" constant="true"/></comp:listOfSubmodels>"#,
        );
        let reported = comp_issues(&document);
        assert!(reported.contains(&"comp-20601".to_string()), "{reported:?}");

        // comp-20301: the same for an `<externalModelDefinition>`.
        let document = format!(
            r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" comp:required="true" level="3" version="1">
                 <comp:listOfExternalModelDefinitions>
                   <comp:externalModelDefinition comp:id="e" comp:source="x.xml" units="u"/>
                 </comp:listOfExternalModelDefinitions>
               </sbml>"#
        );
        let reported = comp_issues(&document);
        assert!(reported.contains(&"comp-20301".to_string()), "{reported:?}");
    }

    #[test]
    fn a_required_attribute_is_reported_under_the_rule_of_its_class() {
        let document = sbml_document(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="s"/></comp:listOfSubmodels>"#,
        );
        assert_eq!(comp_issues(&document), vec!["comp-20607".to_string()]);

        let document = definitions_document(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="md"/></comp:listOfSubmodels>"#,
            r#"<comp:modelDefinition id="md"/>"#,
        );
        assert!(
            comp_issues(&document).is_empty(),
            "{:?}",
            comp_issues(&document)
        );
    }

    #[test]
    fn a_pointing_class_that_points_at_nothing_is_reported() {
        // A port with its required identifier but no target (comp-20801).
        let document =
            sbml_document(r#"<comp:listOfPorts><comp:port comp:id="p"/></comp:listOfPorts>"#);
        assert_eq!(comp_issues(&document), vec!["comp-20801".to_string()]);

        // A deletion with no target (comp-20901).
        let document = definitions_document(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="md">
                 <comp:listOfDeletions><comp:deletion comp:id="d"/></comp:listOfDeletions>
               </comp:submodel></comp:listOfSubmodels>"#,
            r#"<comp:modelDefinition id="md"/>"#,
        );
        assert_eq!(comp_issues(&document), vec!["comp-20901".to_string()]);
    }

    #[test]
    fn a_pointing_class_that_points_at_two_objects_is_reported() {
        let document = sbml_document(
            r#"<comp:listOfPorts><comp:port comp:id="p" comp:idRef="x" comp:unitRef="y"/></comp:listOfPorts>"#,
        );
        assert_eq!(comp_issues(&document), vec!["comp-20802".to_string()]);

        // The attribute that is *not* in the class's set does not count: a port pointing through
        // both `comp:idRef` and `comp:portRef` has one target, and `comp:portRef` is reported by the
        // permitted-attribute rule instead.
        let document = sbml_document(
            r#"<comp:listOfPorts><comp:port comp:id="p" comp:idRef="x" comp:portRef="y"/></comp:listOfPorts>"#,
        );
        let issues = comp_issues(&document);
        assert!(issues.contains(&"comp-20803".to_string()), "{issues:?}");
        assert!(!issues.contains(&"comp-20802".to_string()), "{issues:?}");
    }

    #[test]
    fn a_submodel_whose_model_ref_names_nothing_is_reported() {
        let document = sbml_document(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="nobody"/></comp:listOfSubmodels>"#,
        );
        assert_eq!(comp_issues(&document), vec!["comp-20615".to_string()]);
    }

    #[test]
    fn a_submodel_may_name_the_model_the_definitions_or_an_external_definition() {
        // The model of the document itself, named from a model definition: a submodel may name
        // the model that contains the *document* - what rule comp-20616 forbids is a submodel
        // naming the model that contains *it*.
        let document = format!(
            r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" comp:required="true" level="3" version="1">
                 <model id="m"/>
                 <comp:listOfModelDefinitions>
                   <comp:modelDefinition id="md">
                     <comp:listOfSubmodels>
                       <comp:submodel comp:id="s" comp:modelRef="m"/>
                     </comp:listOfSubmodels>
                   </comp:modelDefinition>
                 </comp:listOfModelDefinitions>
               </sbml>"#
        );
        assert!(
            comp_issues(&document).is_empty(),
            "{:?}",
            comp_issues(&document)
        );

        // A model definition beside the model.
        let document = definitions_document(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="md"/></comp:listOfSubmodels>"#,
            r#"<comp:modelDefinition id="md"/>"#,
        );
        assert!(
            comp_issues(&document).is_empty(),
            "{:?}",
            comp_issues(&document)
        );

        // An external model definition, which names itself through `comp:id`.
        let document = format!(
            r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" comp:required="true" level="3" version="1">
                 <model id="m">
                   <comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="ext"/></comp:listOfSubmodels>
                 </model>
                 <comp:listOfExternalModelDefinitions>
                   <comp:externalModelDefinition comp:id="ext" comp:source="other.xml"/>
                 </comp:listOfExternalModelDefinitions>
               </sbml>"#
        );
        assert!(
            comp_issues(&document).is_empty(),
            "{:?}",
            comp_issues(&document)
        );
    }

    #[test]
    fn the_root_required_value_is_reported_under_its_two_rules() {
        // A value that is not a boolean belongs to the type rule, and a well-formed `false` to the
        // "must be true" rule: one mistake, one report.
        let not_a_boolean = format!(
            r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" comp:required="2" level="3" version="1"/>"#
        );
        assert_eq!(comp_issues(&not_a_boolean), vec!["comp-20202".to_string()]);

        let optional = format!(
            r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" comp:required="false" level="3" version="1"/>"#
        );
        assert_eq!(comp_issues(&optional), vec!["comp-20212".to_string()]);
    }

    #[test]
    fn a_document_without_the_package_reports_no_comp_rule() {
        let document = format!(
            r#"<sbml xmlns="{CORE}" level="3" version="1"><model id="m">
                 <listOfParameters><parameter id="p" constant="true"/></listOfParameters>
               </model></sbml>"#
        );
        assert!(comp_issues(&document).is_empty());
    }

    #[test]
    fn a_valid_comp_document_reports_none_of_the_wired_rules() {
        // The whole set at once: two definitions, a submodel that names one, a port with a target,
        // a replacement and a deletion, all written the way the package documents them.
        let document = format!(
            r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" comp:required="true" level="3" version="1">
                 <model id="m">
                   <comp:listOfSubmodels>
                     <comp:submodel comp:id="s" comp:modelRef="outer">
                       <comp:listOfDeletions>
                         <comp:deletion comp:id="d" comp:portRef="p"/>
                       </comp:listOfDeletions>
                     </comp:submodel>
                   </comp:listOfSubmodels>
                 </model>
                 <comp:listOfModelDefinitions>
                   <comp:modelDefinition id="outer">
                     <listOfCompartments>
                       <compartment id="C" spatialDimensions="3" size="1" constant="true"/>
                     </listOfCompartments>
                     <comp:listOfPorts>
                       <comp:port comp:id="p" comp:idRef="C"/>
                     </comp:listOfPorts>
                   </comp:modelDefinition>
                 </comp:listOfModelDefinitions>
               </sbml>"#
        );
        assert!(
            comp_issues(&document).is_empty(),
            "{:?}",
            comp_issues(&document)
        );

        // The fixture of the typed module is the second proof: a valid document of the package.
        let document = Sbml::read_path("test-inputs/comp/comp-example1.xml")
            .expect("the fixture is a readable document");
        let rules = document
            .validate()
            .expect("the tests register no cancellation trigger")
            .into_iter()
            .map(|issue| issue.rule().to_string())
            .collect::<Vec<_>>();
        assert!(
            !rules.iter().any(|it| it.starts_with("comp-")),
            "the specification's own example must report no comp rule: {rules:?}"
        );
    }

    #[test]
    fn the_lint_of_an_unmodelled_package_is_not_a_comp_rule() {
        // The two report kinds stay distinguishable: a comp rule is a specification rule, and the
        // document above reports no lint either because the package is typed now.
        let document = sbml_document(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="m"/></comp:listOfSubmodels>"#,
        );
        assert!(issues(&document)
            .iter()
            .all(|it| it.rule() != "unmodelled-package"));
    }

    /// The content-model rules of the package: the ones the three child tables express.
    ///
    /// `comp-20401` is not here: the released appendix comments it out ("the rule is not part of
    /// this version"), so there is nothing to check. Every other id of that family is in this list.
    const CONTENT_MODEL_RULES: &[&str] = &[
        "comp-20101",
        "comp-20102",
        "comp-20104",
        "comp-20105",
        "comp-20205",
        "comp-20206",
        "comp-20207",
        "comp-20208",
        "comp-20211",
        "comp-20302",
        "comp-20501",
        "comp-20502",
        "comp-20503",
        "comp-20504",
        "comp-20602",
        "comp-20603",
        "comp-20604",
        "comp-20605",
        "comp-20710",
    ];

    /// The wired comp rules that no document of the syntactic corpus exercises, measured on
    /// 2026-10-20 (`ls syntactic/comp-<id>`).
    ///
    /// Each one is pinned by a document of this module, so no enabled rule is "wired on paper
    /// only": the rule is reported because a check runs, not because its id is in a table. The one
    /// wired id the corpus does not exercise that is not here is `comp-20707` (`comp:idRef` must be
    /// an `SId`), which `crate::constants::package_value_rules::every_identifier_rule_fires` pins.
    const CORPUS_UNEXERCISED: &[&str] = &[
        "comp-20102",
        "comp-20104",
        "comp-20206",
        "comp-20207",
        "comp-20208",
        "comp-20302",
        "comp-20502",
        "comp-20503",
        "comp-20504",
        "comp-20602",
        "comp-20604",
        "comp-20605",
        "comp-20616",
        "comp-20712",
        "comp-20713",
        "comp-20715",
        "comp-20805",
        "comp-20903",
        "comp-20904",
        "comp-21001",
        "comp-21003",
        "comp-21004",
        "comp-21005",
        "comp-21101",
        "comp-21102",
        "comp-21103",
        "comp-21104",
        "comp-21105",
    ];

    /// Every content-model rule of the package fires on a document that breaks it, on the element
    /// the rule is about, exactly once.
    ///
    /// The three checks behind all but one of these are the ones the type check calls for a core,
    /// FBC, Layout or Qual element; a comp element is not reached by the type-check walk, so this
    /// module calls them for it (see `check_content_model`).
    #[test]
    fn every_content_model_rule_fires() {
        // The element each rule is reported on. The empty-container and wrong-member rules name the
        // container the rule is about; the duplicate-list rules name the element that carries the
        // lists, and the stray-child rules name the class itself.
        let element_of = |rule: &str| match rule {
            "comp-20101" | "comp-20105" => "compartment",
            "comp-20102" | "comp-20104" => "listOfReplacedElements",
            "comp-20205" | "comp-20211" => "sbml",
            "comp-20206" | "comp-20207" => "listOfModelDefinitions",
            "comp-20208" => "listOfExternalModelDefinitions",
            "comp-20302" => "externalModelDefinition",
            "comp-20501" => "model",
            "comp-20502" | "comp-20503" => "listOfSubmodels",
            "comp-20504" => "listOfPorts",
            "comp-20602" | "comp-20603" => "submodel",
            "comp-20604" | "comp-20605" => "listOfDeletions",
            other => panic!("the rule {other} names no element of its document"),
        };
        for rule in CONTENT_MODEL_RULES {
            if *rule == "comp-20710" {
                // Covered by `a_reference_with_two_children_of_both_spellings_is_reported`.
                continue;
            }
            let document = document_breaking(rule);
            let issues = issues(&document);
            let reported: Vec<&SbmlIssue> = issues.iter().filter(|it| it.rule() == *rule).collect();
            assert_eq!(reported.len(), 1, "`{rule}` on {document}: {issues:?}");
            let element = element_of(rule);
            assert_eq!(
                reported[0].element().local_name().as_str(),
                element,
                "`{rule}` is reported on the wrong element"
            );
        }
    }

    /// Every wired rule the corpus does not exercise is pinned by a document of this module.
    #[test]
    fn every_rule_the_corpus_does_not_exercise_is_pinned() {
        for rule in CORPUS_UNEXERCISED {
            let document = document_breaking(rule);
            let reported = comp_issues(&document);
            assert!(
                reported.contains(&rule.to_string()),
                "the document for {rule} must report it: {reported:?}\n{document}"
            );
        }
    }

    /// A document that breaks `rule` and, as far as this module's documents go, only `rule`.
    fn document_breaking(rule: &str) -> String {
        match rule {
            // Any SBase object may carry at most one listOfReplacedElements and at most one
            // replacedBy.
            "comp-20101" => sbml_document(
                r#"<listOfCompartments><compartment id="c" constant="true">
                     <comp:listOfReplacedElements/>
                     <comp:listOfReplacedElements/>
                   </compartment></listOfCompartments>"#,
            ),
            "comp-20105" => sbml_document(
                r#"<listOfCompartments><compartment id="c" constant="true">
                     <comp:replacedBy comp:submodelRef="s" comp:portRef="p"/>
                     <comp:replacedBy comp:submodelRef="s" comp:portRef="p"/>
                   </compartment></listOfCompartments>"#,
            ),
            // A listOfReplacedElements may only contain replacedElement objects.
            "comp-20102" => sbml_document(
                r#"<listOfCompartments><compartment id="c" constant="true">
                     <comp:listOfReplacedElements>
                       <comp:submodel comp:id="s" comp:modelRef="m"/>
                     </comp:listOfReplacedElements>
                   </compartment></listOfCompartments>"#,
            ),
            // A listOfReplacedElements must not be empty.
            "comp-20104" => sbml_document(
                r#"<listOfCompartments><compartment id="c" constant="true">
                     <comp:listOfReplacedElements/>
                   </compartment></listOfCompartments>"#,
            ),
            // comp-20712: an SBaseRef that points at nothing, inside a port that points correctly.
            "comp-20712" => sbml_document(
                r#"<comp:listOfPorts><comp:port comp:id="p" comp:idRef="x">
                     <comp:sBaseRef/>
                   </comp:port></comp:listOfPorts>"#,
            ),
            // comp-20713: an SBaseRef that points at two objects.
            "comp-20713" => sbml_document(
                r#"<comp:listOfPorts><comp:port comp:id="p" comp:idRef="x">
                     <comp:sBaseRef comp:idRef="a" comp:unitRef="b"/>
                   </comp:port></comp:listOfPorts>"#,
            ),
            // comp-20903: a deletion with an attribute the class does not permit.
            "comp-20903" => sbml_document(
                r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="m">
                     <comp:listOfDeletions>
                       <comp:deletion comp:portRef="p" comp:conversionFactor="f"/>
                     </comp:listOfDeletions>
                   </comp:submodel></comp:listOfSubmodels>"#,
            ),
            // comp-21001: a replacedElement that points at nothing.
            "comp-21001" => sbml_document(
                r#"<comp:listOfReplacedElements>
                     <comp:replacedElement comp:submodelRef="s"/>
                   </comp:listOfReplacedElements>"#,
            ),
            // comp-21003: a replacedElement that names no submodel.
            "comp-21003" => sbml_document(
                r#"<comp:listOfReplacedElements>
                     <comp:replacedElement comp:idRef="x"/>
                   </comp:listOfReplacedElements>"#,
            ),
            // comp-21101: a replacedBy that points at nothing.
            "comp-21101" => sbml_document(r#"<comp:replacedBy comp:submodelRef="s"/>"#),
            // comp-21102: a replacedBy that points at two objects.
            "comp-21102" => sbml_document(
                r#"<comp:replacedBy comp:submodelRef="s" comp:idRef="a" comp:unitRef="b"/>"#,
            ),
            // comp-21103: a replacedBy that names no submodel.
            "comp-21103" => sbml_document(r#"<comp:replacedBy comp:idRef="a"/>"#),
            // The SBML container's two lists, a model's two lists and a submodel's one list.
            "comp-20205" => format!(
                r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" comp:required="true" level="3"
                        version="1">
                     <model id="m"/>
                     <comp:listOfModelDefinitions/>
                     <comp:listOfModelDefinitions/>
                   </sbml>"#
            ),
            "comp-20206" => format!(
                r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" comp:required="true" level="3"
                        version="1">
                     <model id="m"/>
                     <comp:listOfModelDefinitions/>
                   </sbml>"#
            ),
            // comp-20207: a listOfModelDefinitions may only contain modelDefinition objects.
            "comp-20207" => format!(
                r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" comp:required="true" level="3"
                        version="1">
                     <model id="m"/>
                     <comp:listOfModelDefinitions>
                       <comp:submodel comp:id="s" comp:modelRef="m"/>
                     </comp:listOfModelDefinitions>
                   </sbml>"#
            ),
            // comp-20208: the external list may only contain externalModelDefinition objects.
            "comp-20208" => format!(
                r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" comp:required="true" level="3"
                        version="1">
                     <model id="m"/>
                     <comp:listOfExternalModelDefinitions>
                       <comp:modelDefinition id="d"/>
                     </comp:listOfExternalModelDefinitions>
                   </sbml>"#
            ),
            "comp-20211" => format!(
                r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" comp:required="true" level="3"
                        version="1">
                     <model id="m"/>
                     <comp:listOfExternalModelDefinitions/>
                     <comp:listOfExternalModelDefinitions/>
                   </sbml>"#
            ),
            // comp-20302: an externalModelDefinition permits the core payloads and nothing else.
            "comp-20302" => format!(
                r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" comp:required="true" level="3"
                        version="1">
                     <model id="m"/>
                     <comp:listOfExternalModelDefinitions>
                       <comp:externalModelDefinition comp:id="d" comp:source="a.xml">
                         <listOfCompartments/>
                       </comp:externalModelDefinition>
                     </comp:listOfExternalModelDefinitions>
                   </sbml>"#
            ),
            "comp-20501" => format!(
                r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" comp:required="true" level="3"
                        version="1">
                     <model id="m">
                       <comp:listOfSubmodels/>
                       <comp:listOfSubmodels/>
                     </model>
                   </sbml>"#
            ),
            "comp-20502" => sbml_document(r#"<comp:listOfSubmodels/>"#),
            "comp-20503" => sbml_document(
                r#"<comp:listOfSubmodels><comp:port comp:id="p" comp:idRef="m"/></comp:listOfSubmodels>"#,
            ),
            "comp-20504" => sbml_document(
                r#"<comp:listOfPorts><comp:submodel comp:id="s" comp:modelRef="m"/></comp:listOfPorts>"#,
            ),
            // comp-20602: a submodel permits the core payloads and nothing else.
            "comp-20602" => sbml_document(
                r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="m">
                     <listOfCompartments/>
                   </comp:submodel></comp:listOfSubmodels>"#,
            ),
            "comp-20603" => sbml_document(
                r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="m">
                     <comp:listOfDeletions/>
                     <comp:listOfDeletions/>
                   </comp:submodel></comp:listOfSubmodels>"#,
            ),
            "comp-20604" => sbml_document(
                r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="m">
                     <comp:listOfDeletions/>
                   </comp:submodel></comp:listOfSubmodels>"#,
            ),
            // comp-20605: a listOfDeletions may only contain deletion objects.
            "comp-20605" => sbml_document(
                r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="m">
                     <comp:listOfDeletions>
                       <comp:port comp:id="p" comp:idRef="m"/>
                     </comp:listOfDeletions>
                   </comp:submodel></comp:listOfSubmodels>"#,
            ),
            "comp-20710" => sbml_document(
                r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="m">
                     <comp:listOfDeletions><comp:deletion comp:idRef="x">
                       <comp:sBaseRef comp:idRef="y"/>
                       <comp:sbaseRef comp:idRef="z"/>
                     </comp:deletion></comp:listOfDeletions>
                   </comp:submodel></comp:listOfSubmodels>"#,
            ),
            // comp-20616: a submodel whose modelRef is the identifier of the model that holds it.
            "comp-20616" => sbml_document(
                r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="m"/></comp:listOfSubmodels>"#,
            ),
            // The four attribute rules of the Level 3 Version 2 appendix, and the Version 2 text
            // of comp-21011: an unprefixed attribute the class does not permit. The documents are
            // Version 2 documents because the rules are stated by Version 2 alone.
            "comp-20715" => v2_document(
                r#"<comp:listOfReplacedElements>
                     <comp:replacedElement comp:submodelRef="s" comp:portRef="p">
                       <comp:sBaseRef comp:idRef="c" constant="true"/>
                     </comp:replacedElement>
                   </comp:listOfReplacedElements>"#,
            ),
            "comp-20805" => v2_document(
                r#"<comp:listOfPorts><comp:port comp:id="p" comp:idRef="c" constant="true"/></comp:listOfPorts>"#,
            ),
            "comp-20904" => v2_document(
                r#"<comp:listOfSubmodels>
                     <comp:submodel comp:id="s" comp:modelRef="md">
                       <comp:listOfDeletions><comp:deletion comp:id="d" comp:idRef="c" constant="true"/></comp:listOfDeletions>
                     </comp:submodel>
                   </comp:listOfSubmodels>"#,
            ),
            "comp-21004" => definitions_document(
                r#"<listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="m"/></comp:listOfSubmodels>
                   <comp:listOfPorts><comp:port comp:id="p" comp:idRef="c"/></comp:listOfPorts>
                   <comp:listOfReplacedElements>
                     <comp:replacedElement comp:submodelRef="nowhere" comp:portRef="p"/>
                   </comp:listOfReplacedElements>"#,
                r#"<comp:modelDefinition id="md"/>"#,
            ),
            "comp-21005" => definitions_document(
                r#"<listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <comp:listOfSubmodels>
                     <comp:submodel comp:id="s" comp:modelRef="md">
                       <comp:listOfDeletions><comp:deletion comp:id="d1" comp:idRef="c"/></comp:listOfDeletions>
                     </comp:submodel>
                   </comp:listOfSubmodels>
                   <comp:listOfReplacedElements>
                     <comp:replacedElement comp:submodelRef="s" comp:deletion="nowhere"/>
                   </comp:listOfReplacedElements>"#,
                r#"<comp:modelDefinition id="md"/>"#,
            ),
            "comp-21104" => definitions_document(
                r#"<listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="m"/></comp:listOfSubmodels>
                   <comp:listOfPorts><comp:port comp:id="p" comp:idRef="c"/></comp:listOfPorts>
                   <comp:replacedBy comp:submodelRef="nowhere" comp:portRef="p"/>"#,
                r#"<comp:modelDefinition id="md"/>"#,
            ),
            "comp-21105" => v2_document(
                r#"<comp:replacedBy comp:submodelRef="s" comp:portRef="p" constant="true"/>"#,
            ),
            other => panic!("no document breaks `{other}`"),
        }
    }

    /// The four "must not be empty" rules are withdrawn in comp Version 2, so a document that binds
    /// the Version 2 namespace is not asked for those children.
    ///
    /// The measurement behind the test: a Version 2 document that binds
    /// `.../level3/version2/comp/version2` and leaves `listOfModelDefinitions`,
    /// `listOfExternalModelDefinitions`, `listOfSubmodels`, `listOfPorts` and `listOfDeletions`
    /// empty reported `comp-20206` twice, `comp-20502` and `comp-20604` before there was any gate at
    /// all - the measurement that introduced it, since replaced by the withdrawal table's per-rule
    /// answer (`crate::constants::packages::is_withdrawn`). The corpus cannot see this, because the
    /// syntactic suite holds no comp Version 2 document: the gate's only witness is this test, which
    /// is why it pins both directions.
    #[test]
    fn the_empty_container_rules_are_not_applied_to_comp_version_2() {
        let document = format!(
            r#"<sbml xmlns="{V2_CORE}" xmlns:comp="{V2_COMP}" comp:required="true" level="3"
                    version="2">
                 <comp:listOfModelDefinitions/>
                 <comp:listOfExternalModelDefinitions/>
                 <model id="m">
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <comp:listOfReplacedElements/>
                   <comp:listOfSubmodels>
                     <comp:submodel comp:id="s" comp:modelRef="m">
                       <comp:listOfDeletions/>
                     </comp:submodel>
                   </comp:listOfSubmodels>
                   <comp:listOfPorts/>
                 </model>
               </sbml>"#
        );
        let reported = comp_issues(&document);
        for withdrawn in ["comp-20104", "comp-20206", "comp-20502", "comp-20604"] {
            assert!(
                !reported.contains(&withdrawn.to_string()),
                "`{withdrawn}` is withdrawn in Version 2: {reported:?}"
            );
        }

        // The same document in Version 1 is reported for all four, so the silence above is the
        // withdrawal table and not a document the pass never reaches. The two documents differ in
        // nothing but the level, the version and the two namespace URLs.
        let version_1 = document.replace(V2_CORE, CORE).replace(V2_COMP, COMP);
        let reported = comp_issues(&version_1.replace(
            r#"level="3"
                    version="2""#,
            r#"level="3" version="1""#,
        ));
        for withdrawn in ["comp-20104", "comp-20206", "comp-20502", "comp-20604"] {
            assert!(
                reported.contains(&withdrawn.to_string()),
                "`{withdrawn}` is stated by Version 1, so the same document reports it there: \
                 {reported:?}"
            );
        }

        // And a rule the version keeps is reported on the Version 2 document, so the package's pass
        // runs for it: `comp-20615` is the resolution of a submodel's `comp:modelRef`.
        let dangling = format!(
            r#"<sbml xmlns="{V2_CORE}" xmlns:comp="{V2_COMP}" comp:required="true" level="3"
                    version="2">
                 <model id="m">
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <comp:listOfSubmodels>
                     <comp:submodel comp:id="s" comp:modelRef="nowhere"/>
                   </comp:listOfSubmodels>
                 </model>
               </sbml>"#
        );
        assert!(
            comp_issues(&dangling).contains(&"comp-20615".to_string()),
            "a rule Version 2 keeps must be reported on a Version 2 document: {:?}",
            comp_issues(&dangling)
        );

        // The other two families are inert on such a document for a structural reason rather than a
        // version test of their own: they count only a child whose namespace is one of the modelled
        // ones, and a Version 2 document's children are in the Version 2 namespace. The same
        // document in Version 1 is reported (`comp-20605` for the wrong member of a deletion list),
        // which is what `every_content_model_rule_fires` asserts.
        let broken = format!(
            r#"<sbml xmlns="{V2_CORE}" xmlns:comp="{V2_COMP}" comp:required="true" level="3"
                    version="2">
                 <model id="m">
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="md">
                     <comp:listOfDeletions>
                       <comp:port comp:id="p" comp:idRef="c"/>
                     </comp:listOfDeletions>
                   </comp:submodel></comp:listOfSubmodels>
                 </model>
                 <comp:listOfModelDefinitions><comp:modelDefinition id="md"/></comp:listOfModelDefinitions>
               </sbml>"#
        );
        assert!(
            comp_issues(&broken).is_empty(),
            "a Version 2 document is not checked against the Version 1 tables: {:?}",
            comp_issues(&broken)
        );
    }

    /// `comp-20710`: a single `SBaseRef` child, counted over the two legal spellings.
    #[test]
    fn a_reference_with_two_children_of_both_spellings_is_reported() {
        let document = sbml_document(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="m">
                 <comp:listOfDeletions><comp:deletion comp:idRef="x">
                   <comp:sBaseRef comp:idRef="y"/>
                   <comp:sbaseRef comp:idRef="z"/>
                 </comp:deletion></comp:listOfDeletions>
               </comp:submodel></comp:listOfSubmodels>"#,
        );
        let issues = issues(&document);
        let reported: Vec<&SbmlIssue> = issues
            .iter()
            .filter(|it| it.rule() == "comp-20710")
            .collect();
        assert_eq!(reported.len(), 1, "{issues:?}");
        assert_eq!(reported[0].element().local_name().as_str(), "deletion");
        // The message names the children the document has, so a reader knows which spellings to fix.
        assert!(
            reported[0].message().contains("sBaseRef, sbaseRef"),
            "{}",
            reported[0].message()
        );

        // One child, in either spelling, is what the rule permits.
        for spelling in ["sBaseRef", "sbaseRef"] {
            let ok = sbml_document(&format!(
                r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="m">
                     <comp:listOfDeletions><comp:deletion comp:idRef="x">
                       <comp:{spelling} comp:idRef="y"/>
                     </comp:deletion></comp:listOfDeletions>
                   </comp:submodel></comp:listOfSubmodels>"#
            ));
            assert!(
                !comp_issues(&ok).contains(&"comp-20710".to_string()),
                "one child is permitted"
            );
        }
    }

    // -----------------------------------------------------------------------
    // The rules of the collection walk and of the scope reference checks.
    // -----------------------------------------------------------------------

    /// A document with a model, a compartment and a parameter, and the given comp content; the
    /// base of the reference-rule documents below.
    fn reference_document(content: &str) -> String {
        sbml_document(&format!(
            r#"<listOfCompartments><compartment id="c" spatialDimensions="0" size="1" constant="true"/></listOfCompartments>
               <listOfParameters><parameter id="p" value="1" constant="true"/></listOfParameters>
               {content}"#
        ))
    }

    /// A submodel's `comp:modelRef` may not name the model that contains it (comp-20616), and the
    /// same submodel naming another model is fine.
    #[test]
    fn a_submodel_may_not_reference_the_model_that_contains_it() {
        let document = reference_document(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="m"/></comp:listOfSubmodels>"#,
        );
        assert_eq!(comp_issues(&document), vec!["comp-20616".to_string()]);

        let document = definitions_document(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="md"/></comp:listOfSubmodels>"#,
            r#"<comp:modelDefinition id="md"/>"#,
        );
        assert!(
            comp_issues(&document).is_empty(),
            "a submodel may name another model: {:?}",
            comp_issues(&document)
        );
    }

    /// A cycle of two models reports comp-20617 once: the pair of models the cycle links is one.
    #[test]
    fn a_cycle_of_two_models_reports_once() {
        let document = definitions_document(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="a" comp:modelRef="Mod1"/></comp:listOfSubmodels>"#,
            r#"<comp:modelDefinition id="Mod1">
                 <comp:listOfSubmodels><comp:submodel comp:id="a" comp:modelRef="m"/></comp:listOfSubmodels>
               </comp:modelDefinition>"#,
        );
        let reported = comp_issues(&document);
        assert_eq!(
            reported
                .iter()
                .filter(|it| it.as_str() == "comp-20617")
                .count(),
            1,
            "a two-model cycle is one pair of models: {reported:?}"
        );
        assert!(
            !reported.contains(&"comp-20616".to_string()),
            "a two-model cycle is not a self-reference: {reported:?}"
        );
    }

    /// A cycle of three models reports comp-20617 three times - once per pair of models the cycle
    /// links - which is the count the suite's fail-03-02 document states.
    #[test]
    fn a_cycle_of_three_models_reports_three_times() {
        let document = definitions_document(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="a" comp:modelRef="Mod1"/></comp:listOfSubmodels>"#,
            r#"<comp:modelDefinition id="Mod1">
                 <comp:listOfSubmodels><comp:submodel comp:id="a" comp:modelRef="Mod2"/></comp:listOfSubmodels>
               </comp:modelDefinition>
               <comp:modelDefinition id="Mod2">
                 <comp:listOfSubmodels><comp:submodel comp:id="a" comp:modelRef="m"/></comp:listOfSubmodels>
               </comp:modelDefinition>"#,
        );
        let reported = comp_issues(&document);
        assert_eq!(
            reported
                .iter()
                .filter(|it| it.as_str() == "comp-20617")
                .count(),
            3,
            "a three-model cycle links three pairs of models: {reported:?}"
        );
    }

    /// A chain that ends in another model is not a cycle and reports nothing.
    #[test]
    fn a_chain_that_is_not_a_cycle_reports_nothing() {
        let document = definitions_document(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="a" comp:modelRef="Mod1"/></comp:listOfSubmodels>"#,
            r#"<comp:modelDefinition id="Mod1">
                 <comp:listOfSubmodels><comp:submodel comp:id="a" comp:modelRef="Mod2"/></comp:listOfSubmodels>
               </comp:modelDefinition>
               <comp:modelDefinition id="Mod2"/>"#,
        );
        assert!(
            comp_issues(&document).is_empty(),
            "a chain is not a cycle: {:?}",
            comp_issues(&document)
        );
    }

    /// A tail that leads into a cycle does not join it: only the two models of the cycle are
    /// reported, once.
    #[test]
    fn a_tail_leading_into_a_cycle_does_not_join_it() {
        let document = definitions_document(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="a" comp:modelRef="Mod1"/></comp:listOfSubmodels>"#,
            r#"<comp:modelDefinition id="Mod1">
                 <comp:listOfSubmodels><comp:submodel comp:id="a" comp:modelRef="Mod2"/></comp:listOfSubmodels>
               </comp:modelDefinition>
               <comp:modelDefinition id="Mod2">
                 <comp:listOfSubmodels><comp:submodel comp:id="a" comp:modelRef="Mod1"/></comp:listOfSubmodels>
               </comp:modelDefinition>"#,
        );
        let reported = comp_issues(&document);
        assert_eq!(
            reported
                .iter()
                .filter(|it| it.as_str() == "comp-20617")
                .count(),
            1,
            "only the models of the cycle are linked in a cycle: {reported:?}"
        );
    }

    /// The cycle search is iterative: a chain of many thousands of models must neither overflow
    /// the stack nor cost more than its length. The check runs the graph algorithm directly, over
    /// a chain that no document of the corpus could hold.
    #[test]
    fn the_cycle_search_survives_a_deep_chain() {
        let length = 50_000;
        // A chain of `length` models, each referencing the next: no cycle, so every model is its
        // own component and the component numbering is a permutation of the nodes.
        let mut edges: Vec<Vec<usize>> = (0..length).map(|_| Vec::new()).collect();
        for (node, edges_of_node) in edges.iter_mut().enumerate().take(length - 1) {
            edges_of_node.push(node + 1);
        }
        let components = strongly_connected_components(length, &edges);
        let mut distinct = components.clone();
        distinct.sort_unstable();
        distinct.dedup();
        assert_eq!(
            distinct.len(),
            length,
            "a chain has no cycle: every model is its own component"
        );
        // The same chain closed into a cycle is one component of `length` models.
        let edges: Vec<Vec<usize>> = (0..length).map(|it| vec![(it + 1) % length]).collect();
        let components = strongly_connected_components(length, &edges);
        assert!(components.iter().all(|&comp| comp == components[0]));
        assert_eq!(components.len(), length);
    }

    /// A reference through an external model definition is not a cycle the crate can establish:
    /// the chain back to the original model is stated in the document `comp:source` names, and
    /// the crate does not open it (task brief 3.4).
    #[test]
    fn a_reference_through_an_external_model_is_not_a_reported_cycle() {
        let document = format!(
            r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" comp:required="true" level="3" version="1">
                 <model id="m">
                   <comp:listOfSubmodels><comp:submodel comp:id="a" comp:modelRef="EM1"/></comp:listOfSubmodels>
                 </model>
                 <comp:listOfExternalModelDefinitions>
                   <comp:externalModelDefinition comp:id="EM1" comp:source="elsewhere.xml" comp:modelRef="Child"/>
                 </comp:listOfExternalModelDefinitions>
               </sbml>"#
        );
        assert!(
            comp_issues(&document).is_empty(),
            "the cycle is in the document the crate never opens: {:?}",
            comp_issues(&document)
        );
    }

    /// Rule comp-10301: within a model, a `comp:id` may not collide with a core identifier, and
    /// the collision of two core identifiers is the core rule's report, not this one's.
    #[test]
    fn a_comp_identifier_may_not_collide_with_a_core_identifier_of_the_model() {
        let document = definitions_document(
            r#"<listOfSpecies>
                 <species id="S1" compartment="c" initialConcentration="1" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/>
               </listOfSpecies>
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <comp:listOfSubmodels><comp:submodel comp:id="S1" comp:modelRef="md"/></comp:listOfSubmodels>"#,
            r#"<comp:modelDefinition id="md"/>"#,
        );
        let reported = comp_issues(&document);
        assert!(reported.contains(&"comp-10301".to_string()), "{reported:?}");

        // The same document with a distinct submodel identifier is fine.
        let document = definitions_document(
            r#"<listOfSpecies>
                 <species id="S1" compartment="c" initialConcentration="1" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/>
               </listOfSpecies>
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <comp:listOfSubmodels><comp:submodel comp:id="sub" comp:modelRef="md"/></comp:listOfSubmodels>"#,
            r#"<comp:modelDefinition id="md"/>"#,
        );
        assert!(
            !comp_issues(&document).contains(&"comp-10301".to_string()),
            "a distinct identifier does not collide"
        );

        // A collision of two core identifiers is the core rule's report: the comp pass adds none.
        let document = definitions_document(
            r#"<listOfSpecies>
                 <species id="S1" compartment="c" initialConcentration="1" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/>
                 <species id="S1" compartment="c" initialConcentration="1" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/>
               </listOfSpecies>
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <comp:listOfSubmodels><comp:submodel comp:id="sub" comp:modelRef="md"/></comp:listOfSubmodels>"#,
            r#"<comp:modelDefinition id="md"/>"#,
        );
        assert!(
            !comp_issues(&document).contains(&"comp-10301".to_string()),
            "two core identifiers collide under the core rule 10301, not under this one: {:?}",
            comp_issues(&document)
        );
    }

    /// Rule comp-10302: the identifiers of the models, model definitions and external model
    /// definitions of a document are one namespace.
    #[test]
    fn the_models_of_a_document_have_unique_identifiers() {
        let document = definitions_document("", r#"<comp:modelDefinition id="m"/>"#);
        assert!(
            comp_issues(&document).contains(&"comp-10302".to_string()),
            "a model definition may not repeat the identifier of the model: {:?}",
            comp_issues(&document)
        );

        let document = format!(
            r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" comp:required="true" level="3" version="1">
                 <model id="m"/>
                 <comp:listOfExternalModelDefinitions>
                   <comp:externalModelDefinition comp:id="m" comp:source="elsewhere.xml"/>
                 </comp:listOfExternalModelDefinitions>
               </sbml>"#
        );
        assert!(
            comp_issues(&document).contains(&"comp-10302".to_string()),
            "{:?}",
            comp_issues(&document)
        );

        let document = definitions_document("", r#"<comp:modelDefinition id="md"/>"#);
        assert!(
            !comp_issues(&document).contains(&"comp-10302".to_string()),
            "distinct identifiers do not collide"
        );
    }

    /// Rule comp-10303: the ports of a model have unique `comp:id` values.
    #[test]
    fn the_ports_of_a_model_have_unique_identifiers() {
        let document = sbml_document(
            r#"<comp:listOfPorts>
                 <comp:port comp:id="p" comp:idRef="c"/>
                 <comp:port comp:id="p" comp:idRef="c"/>
               </comp:listOfPorts>
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>"#,
        );
        assert!(
            comp_issues(&document).contains(&"comp-10303".to_string()),
            "{:?}",
            comp_issues(&document)
        );

        let document = sbml_document(
            r#"<comp:listOfPorts>
                 <comp:port comp:id="p1" comp:idRef="c"/>
                 <comp:port comp:id="p2" comp:idRef="c"/>
               </comp:listOfPorts>
               <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>"#,
        );
        assert!(
            !comp_issues(&document).contains(&"comp-10303".to_string()),
            "distinct identifiers do not collide"
        );
    }

    /// Rule comp-20307: the `comp:source` of an external model definition conforms to the anyURI
    /// syntax the check states, and the value space the check implements is the one the oracle
    /// experiments pinned: brackets only after the first query or fragment delimiter, at most one
    /// fragment delimiter, and a scheme that starts with a letter.
    #[test]
    fn the_source_of_an_external_model_definition_may_not_break_the_any_uri_syntax() {
        let document = format!(
            r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" comp:required="true" level="3" version="1">
                 <model id="m"/>
                 <comp:listOfExternalModelDefinitions>
                   <comp:externalModelDefinition comp:id="EM1" comp:source="1:invalid"/>
                 </comp:listOfExternalModelDefinitions>
               </sbml>"#
        );
        assert!(
            comp_issues(&document).contains(&"comp-20307".to_string()),
            "{:?}",
            comp_issues(&document)
        );

        let document = format!(
            r#"<sbml xmlns="{CORE}" xmlns:comp="{COMP}" comp:required="true" level="3" version="1">
                 <model id="m"/>
                 <comp:listOfExternalModelDefinitions>
                   <comp:externalModelDefinition comp:id="EM1" comp:source="ext_models/rbc.xml#frag"/>
                 </comp:listOfExternalModelDefinitions>
               </sbml>"#
        );
        assert!(
            !comp_issues(&document).contains(&"comp-20307".to_string()),
            "a URI reference conforms"
        );

        // The value space, one row per case the oracle experiments pinned (2026-10-21).
        for (value, valid) in [
            ("external.xml", true),
            ("../rel/path.xml", true),
            ("file:///abs/path.xml", true),
            ("http://example.com/x.xml", true),
            ("urn:isbn:0451450523", true),
            ("mailto:a@b.com", true),
            ("a b.xml", true),
            ("", true),
            ("path?query=1", true),
            ("path#frag", true),
            ("%41.xml", true),
            ("%zz.xml", true),
            ("http://", true),
            ("/path", true),
            ("with space.xml", true),
            ("quote\"xml", true),
            ("pipe|x", true),
            ("brace{x", true),
            ("http://user:pass@host/p", true),
            ("foo+bar://baz", true),
            ("http://ex.com:80/p?q#f", true),
            ("//host/path", true),
            ("mel@ggh?kkl[k]?kll#hy", true),
            ("file://me@host/jjj/lllkl?qu]ery", true),
            ("a?b[c]d", true),
            ("?a#b", true),
            ("x:", true),
            ("http:", true),
            ("a:b:c", true),
            ("a/b:c", true),
            ("a?b:c", true),
            ("a#b:c", true),
            ("A:b", true),
            ("1abc", true),
            ("1:invalid", false),
            ("file:jjj/lll#kl#l", false),
            ("file:/jjj/lllk]l", false),
            ("file://[jjj/lllkl#frag", false),
            ("file://m]e@host/jjj/lllkl?query", false),
            ("me]l@ggh?kkl?kll#hy", false),
            ("##", false),
            ("a#b#c", false),
            (":", false),
            (":x", false),
            ("_a:b", false),
            ("0:y", false),
            ("+y:x", false),
            (".abc://x", false),
            ("1abc://x", false),
            ("-abc://x", false),
            ("a[b]c", false),
            ("a[b", false),
            ("b]a", false),
            ("http://[::1]", false),
            ("a@b[c]", false),
            ("1:2:3", false),
        ] {
            assert_eq!(
                is_valid_any_uri(value),
                valid,
                "the value {value:?} was measured on the reference implementation"
            );
        }
    }

    /// Rules comp-20622 and comp-20623: the two conversion factors of a submodel name parameters
    /// of the model that contains the submodel - a parameter of another model does not do.
    #[test]
    fn the_conversion_factors_of_a_submodel_name_parameters_of_its_model() {
        let document = definitions_document(
            r#"<comp:listOfSubmodels>
                 <comp:submodel comp:id="s" comp:modelRef="md" comp:timeConversionFactor="q" comp:extentConversionFactor="q"/>
               </comp:listOfSubmodels>"#,
            r#"<comp:modelDefinition id="md">
                 <listOfParameters><parameter id="q" value="1" constant="true"/></listOfParameters>
               </comp:modelDefinition>"#,
        );
        let reported = comp_issues(&document);
        assert!(
            reported.contains(&"comp-20622".to_string())
                && reported.contains(&"comp-20623".to_string()),
            "a parameter of the referenced model is not a parameter of the containing one: \
             {reported:?}"
        );

        let document = definitions_document(
            r#"<listOfParameters><parameter id="q" value="1" constant="true"/></listOfParameters>
               <comp:listOfSubmodels>
                 <comp:submodel comp:id="s" comp:modelRef="md" comp:timeConversionFactor="q" comp:extentConversionFactor="q"/>
               </comp:listOfSubmodels>"#,
            r#"<comp:modelDefinition id="md"/>"#,
        );
        assert!(
            !comp_issues(&document).contains(&"comp-20622".to_string())
                && !comp_issues(&document).contains(&"comp-20623".to_string()),
            "a parameter of the containing model satisfies both rules"
        );

        // No conversion factor at all: the attributes are optional.
        let document = definitions_document(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="md"/></comp:listOfSubmodels>"#,
            r#"<comp:modelDefinition id="md"/>"#,
        );
        assert!(comp_issues(&document).is_empty());
    }

    /// Rules comp-21004, comp-21005 and comp-21006: the three targets a replaced element names -
    /// the submodel, the deletion and the conversion factor - are objects of the model that
    /// contains the replaced element.
    #[test]
    fn the_targets_of_a_replaced_element_are_objects_of_its_model() {
        let document = definitions_document(
            r#"<listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <listOfParameters><parameter id="p" value="1" constant="true"/></listOfParameters>
               <comp:listOfSubmodels>
                 <comp:submodel comp:id="s" comp:modelRef="md">
                   <comp:listOfDeletions><comp:deletion comp:id="d" comp:idRef="c"/></comp:listOfDeletions>
                 </comp:submodel>
               </comp:listOfSubmodels>
               <comp:listOfPorts><comp:port comp:id="port" comp:idRef="c"/></comp:listOfPorts>
               <comp:listOfReplacedElements>
                 <comp:replacedElement comp:submodelRef="nowhere" comp:deletion="nowhere2" comp:conversionFactor="nowhere3"/>
               </comp:listOfReplacedElements>"#,
            r#"<comp:modelDefinition id="md"/>"#,
        );
        let reported = comp_issues(&document);
        for rule in ["comp-21004", "comp-21005", "comp-21006"] {
            assert!(reported.contains(&rule.to_string()), "{rule}: {reported:?}");
        }

        // The same replaced element naming the submodel, the deletion of its submodel and a
        // parameter of its model reports none of the three.
        let document = definitions_document(
            r#"<listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <listOfParameters><parameter id="p" value="1" constant="true"/></listOfParameters>
               <comp:listOfSubmodels>
                 <comp:submodel comp:id="s" comp:modelRef="md">
                   <comp:listOfDeletions><comp:deletion comp:id="d" comp:idRef="c"/></comp:listOfDeletions>
                 </comp:submodel>
               </comp:listOfSubmodels>
               <comp:listOfPorts><comp:port comp:id="port" comp:idRef="c"/></comp:listOfPorts>
               <comp:listOfReplacedElements>
                 <comp:replacedElement comp:submodelRef="s" comp:deletion="d" comp:conversionFactor="p"/>
               </comp:listOfReplacedElements>"#,
            r#"<comp:modelDefinition id="md"/>"#,
        );
        let reported = comp_issues(&document);
        for rule in ["comp-21004", "comp-21005", "comp-21006"] {
            assert!(
                !reported.contains(&rule.to_string()),
                "{rule}: {reported:?}"
            );
        }
    }

    /// Rule comp-21104: the submodel a replacedBy names is a submodel of the model that contains
    /// the replacedBy.
    #[test]
    fn the_target_of_a_replaced_by_is_a_submodel_of_its_model() {
        let document = definitions_document(
            r#"<listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <comp:replacedBy comp:submodelRef="nowhere" comp:portRef="port"/>"#,
            r#"<comp:modelDefinition id="md"/>"#,
        );
        assert!(
            comp_issues(&document).contains(&"comp-21104".to_string()),
            "{:?}",
            comp_issues(&document)
        );

        let document = definitions_document(
            r#"<listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="md"/></comp:listOfSubmodels>
               <comp:replacedBy comp:submodelRef="s" comp:portRef="port"/>"#,
            r#"<comp:modelDefinition id="md"/>"#,
        );
        assert!(
            !comp_issues(&document).contains(&"comp-21104".to_string()),
            "a submodel of the containing model satisfies the rule"
        );
    }

    /// Rule comp-20711: the `sbaseRef` spelling of an SBaseRef child is deprecated, and the
    /// canonical `sBaseRef` spelling is not.
    #[test]
    fn the_deprecated_spelling_of_an_s_base_ref_child_is_reported() {
        let document = sbml_document(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="m">
                 <comp:listOfDeletions><comp:deletion comp:idRef="x">
                   <comp:sbaseRef comp:idRef="y"/>
                 </comp:deletion></comp:listOfDeletions>
               </comp:submodel></comp:listOfSubmodels>"#,
        );
        let reported = issues(&document);
        let deprecated: Vec<&SbmlIssue> = reported
            .iter()
            .filter(|it| it.rule() == "comp-20711")
            .collect();
        assert_eq!(deprecated.len(), 1);
        assert_eq!(
            deprecated[0].severity(),
            SbmlIssueSeverity::Warning,
            "the rule is a consistency rule"
        );

        let document = sbml_document(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="m">
                 <comp:listOfDeletions><comp:deletion comp:idRef="x">
                   <comp:sBaseRef comp:idRef="y"/>
                 </comp:deletion></comp:listOfDeletions>
               </comp:submodel></comp:listOfSubmodels>"#,
        );
        assert!(
            !comp_issues(&document).contains(&"comp-20711".to_string()),
            "the canonical spelling is not deprecated"
        );
    }

    /// Rule comp-21011 carries two texts: in a Level 3 Version 1 document a replaced element may
    /// not set both `comp:deletion` and `comp:conversionFactor`; the Level 3 Version 2 appendix
    /// replaces the rule with the attribute rule, and the two-attribute shape is then permitted.
    #[test]
    fn the_version_1_replaced_element_may_not_set_both_attributes() {
        let document = sbml_document(
            r#"<listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <comp:listOfReplacedElements>
                 <comp:replacedElement comp:submodelRef="s" comp:deletion="d" comp:conversionFactor="p"/>
               </comp:listOfReplacedElements>"#,
        );
        assert!(
            comp_issues(&document).contains(&"comp-21011".to_string()),
            "{:?}",
            comp_issues(&document)
        );

        // One of the two attributes: permitted.
        let document = sbml_document(
            r#"<listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
               <comp:listOfReplacedElements>
                 <comp:replacedElement comp:submodelRef="s" comp:deletion="d"/>
               </comp:listOfReplacedElements>"#,
        );
        assert!(
            !comp_issues(&document).contains(&"comp-21011".to_string()),
            "one of the two attributes is permitted"
        );

        // The same document in Level 3 Version 2: the Version 1 text does not apply, and the
        // attribute shape is not an attribute rule's violation either.
        let document = format!(
            r#"<sbml xmlns="{V2_CORE}" xmlns:comp="{V2_COMP}" comp:required="true" level="3" version="2">
                 <model id="m">
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <comp:listOfReplacedElements>
                     <comp:replacedElement comp:submodelRef="s" comp:deletion="d" comp:conversionFactor="p"/>
                   </comp:listOfReplacedElements>
                 </model>
               </sbml>"#
        );
        assert!(
            !comp_issues(&document).contains(&"comp-21011".to_string()),
            "the Version 2 text of the rule is the attribute rule: {:?}",
            comp_issues(&document)
        );
    }

    /// The five attribute rules of the Level 3 Version 2 appendix (comp-20715, comp-20805,
    /// comp-20904, comp-21011 and comp-21105): an unprefixed attribute the class does not permit
    /// is reported under the rule of its class, in a Version 2 document alone; the identity
    /// attributes a Version 2 document writes unprefixed (`id` and `name`) are permitted.
    #[test]
    fn the_version_2_attribute_rules_fire_on_version_2_documents_alone() {
        // The five classes, each carrying an unprefixed attribute it does not permit.
        let document = format!(
            r#"<sbml xmlns="{V2_CORE}" xmlns:comp="{V2_COMP}" comp:required="true" level="3" version="2">
                 <model id="m">
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <comp:listOfSubmodels>
                     <comp:submodel comp:id="s" comp:modelRef="md">
                       <comp:listOfDeletions>
                         <comp:deletion comp:id="d" comp:idRef="c" constant="true"/>
                       </comp:listOfDeletions>
                     </comp:submodel>
                   </comp:listOfSubmodels>
                   <comp:listOfPorts><comp:port comp:id="p" comp:idRef="c" constant="true"/></comp:listOfPorts>
                   <comp:listOfReplacedElements>
                     <comp:replacedElement comp:submodelRef="s" comp:portRef="p" constant="true">
                       <comp:sBaseRef comp:idRef="c" constant="true"/>
                     </comp:replacedElement>
                   </comp:listOfReplacedElements>
                   <comp:replacedBy comp:submodelRef="s" comp:portRef="p" constant="true"/>
                 </model>
                 <comp:listOfModelDefinitions><comp:modelDefinition id="md"/></comp:listOfModelDefinitions>
               </sbml>"#
        );
        let reported = comp_issues(&document);
        for rule in [
            "comp-20715",
            "comp-20805",
            "comp-20904",
            "comp-21011",
            "comp-21105",
        ] {
            assert!(reported.contains(&rule.to_string()), "{rule}: {reported:?}");
        }

        // The same document in Version 1: none of the five is stated there.
        let document = document
            .replace(V2_CORE, CORE)
            .replace(V2_COMP, COMP)
            .replace(r#"version="2">"#, r#"version="1">"#);
        let reported = comp_issues(&document);
        for rule in [
            "comp-20715",
            "comp-20805",
            "comp-20904",
            "comp-21011",
            "comp-21105",
        ] {
            assert!(
                !reported.contains(&rule.to_string()),
                "{rule} is stated by Version 2 alone: {reported:?}"
            );
        }

        // The identity attributes of a Version 2 document are permitted on the five classes: a
        // port that writes its identifier unprefixed, and a name on a deletion, report nothing.
        let document = format!(
            r#"<sbml xmlns="{V2_CORE}" xmlns:comp="{V2_COMP}" comp:required="true" level="3" version="2">
                 <model id="m">
                   <listOfCompartments><compartment id="c" constant="true"/></listOfCompartments>
                   <comp:listOfSubmodels>
                     <comp:submodel comp:id="s" comp:modelRef="md">
                       <comp:listOfDeletions>
                         <comp:deletion comp:id="d" comp:idRef="c" name="the deletion"/>
                       </comp:listOfDeletions>
                     </comp:submodel>
                   </comp:listOfSubmodels>
                   <comp:listOfPorts><comp:port id="p" comp:idRef="c" name="the port"/></comp:listOfPorts>
                 </model>
                 <comp:listOfModelDefinitions><comp:modelDefinition id="md"/></comp:listOfModelDefinitions>
               </sbml>"#
        );
        let reported = comp_issues(&document);
        for rule in [
            "comp-20715",
            "comp-20805",
            "comp-20904",
            "comp-21011",
            "comp-21105",
        ] {
            assert!(
                !reported.contains(&rule.to_string()),
                "{rule}: {reported:?}"
            );
        }
    }

    /// The required identifier of a Port: in a Version 1 document the missing `comp:id` is
    /// comp-20803's report, and in a Version 2 document - where the identifier is the core `id`
    /// attribute and the Version 2 appendix states the requirement under comp-20805 - it is
    /// comp-20805's.
    #[test]
    fn the_missing_identifier_of_a_port_is_reported_under_its_versions_rule() {
        let document =
            sbml_document(r#"<comp:listOfPorts><comp:port comp:idRef="c"/></comp:listOfPorts>"#);
        assert!(
            comp_issues(&document).contains(&"comp-20803".to_string()),
            "{:?}",
            comp_issues(&document)
        );

        let document =
            v2_document(r#"<comp:listOfPorts><comp:port comp:idRef="c"/></comp:listOfPorts>"#);
        let reported = comp_issues(&document);
        assert!(reported.contains(&"comp-20805".to_string()), "{reported:?}");
        assert!(
            !reported.contains(&"comp-20803".to_string()),
            "the Version 2 text of comp-20803 does not state the identifier requirement: \
             {reported:?}"
        );
    }

    // ---------------------------------------------------------------------------
    // The composition rules: the resolver (the `resolver` module) and the pass that reports
    // (the `composition` module). One document that breaks each rule and one similar document
    // that is fine, per the test layout of docs/design/decisions.md (D10).
    // ---------------------------------------------------------------------------

    /// A document whose model instantiates one model definition: the base of the reference
    /// tests. The definition holds a compartment `C`, a species `S1`, a port `p1` pointing at
    /// `S1` and a unit definition `u1`, and the rules resolve against it.
    fn composed_document(model: &str, definition: &str) -> String {
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1" comp:required="true" level="3" version="1">
                 <model id="m"><listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments>{model}</model>
                 <comp:listOfModelDefinitions><comp:modelDefinition id="mod1"><listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments><listOfSpecies><species id="S1" compartment="C" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies><comp:listOfPorts><comp:port comp:id="p1" comp:idRef="S1"/></comp:listOfPorts><listOfUnitDefinitions><unitDefinition id="u1"><listOfUnits><unit kind="metre" scale="0" exponent="1" multiplier="1"/></listOfUnits></unitDefinition></listOfUnitDefinitions>{definition}</comp:modelDefinition></comp:listOfModelDefinitions>
               </sbml>"#
        )
    }

    /// A second document shape: the model and the definitions are written out, for the shapes
    /// that need more than one model definition or objects of their own.
    fn plain_document(model: &str, definitions: &str) -> String {
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1" comp:required="true" level="3" version="1">
                 <model id="m">{model}</model>
                 <comp:listOfModelDefinitions>{definitions}</comp:listOfModelDefinitions>
               </sbml>"#
        )
    }

    /// The submodel every reference test points through: it instantiates `mod1`.
    const SUB1: &str = "<comp:listOfSubmodels><comp:submodel comp:id=\"sub1\" comp:modelRef=\"mod1\"/></comp:listOfSubmodels>";

    /// The submodel with a deletion list: the submodel the deletion tests stand in.
    fn sub_with_deletions(deletions: &str) -> String {
        format!(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="sub1" comp:modelRef="mod1"><comp:listOfDeletions>{deletions}</comp:listOfDeletions></comp:submodel></comp:listOfSubmodels>"#
        )
    }

    /// `comp-20701`: the portRef must name a Port of the referenced model.
    #[test]
    fn a_port_ref_that_names_no_port_of_the_referenced_model_is_reported() {
        // The deletion resolves in the model its submodel instantiates: `port1` is no port of
        // `mod1`, which holds `p1`.
        let document = composed_document(
            &sub_with_deletions(r#"<comp:deletion comp:id="d" comp:portRef="port1"/>"#),
            "",
        );
        assert_eq!(comp_issues(&document), vec!["comp-20701".to_string()]);

        // The same deletion naming the port that exists: no report.
        let document = composed_document(
            &sub_with_deletions(r#"<comp:deletion comp:id="d" comp:portRef="p1"/>"#),
            "",
        );
        assert_eq!(comp_issues(&document), Vec::<String>::new());
    }

    /// `comp-20702`: the idRef must name an object of the referenced model's SId namespace.
    #[test]
    fn an_id_ref_that_names_nothing_is_reported() {
        let document = composed_document(
            &sub_with_deletions(r#"<comp:deletion comp:id="d" comp:idRef="nope"/>"#),
            "",
        );
        assert_eq!(comp_issues(&document), vec!["comp-20702".to_string()]);

        let document = composed_document(
            &sub_with_deletions(r#"<comp:deletion comp:id="d" comp:idRef="C"/>"#),
            "",
        );
        assert_eq!(comp_issues(&document), Vec::<String>::new());
    }

    /// `comp-20702` and the version texts: the resolution set of the idRef holds the core `id`,
    /// the comp identifier and the `package:id` of another package, in both versions. The
    /// Version 2 text adds "or package:id attributes" to the Version 1 text's "id attributes
    /// defined in packages other than" the core and the package; the two readings overlap on
    /// every object the crate can read, the reference implementation resolves a `package:id`
    /// target on a Version 1 document without reporting it (the calibration of 2026-10,
    /// experiment `e4`), and the reports-less reading lands the same way: the set is the same in
    /// both versions, and the test pins that, with the dangling shape reported in both.
    #[test]
    fn the_id_ref_resolves_a_package_identifier_in_both_versions() {
        let fbc = r#"xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2""#;
        let v1 = format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1" {fbc} level="3" version="1" comp:required="true">
                 <model id="m">
                   <comp:listOfSubmodels><comp:submodel comp:id="sub1" comp:modelRef="mod1"><comp:listOfDeletions><comp:deletion comp:id="d" comp:idRef="g1"/></comp:listOfDeletions></comp:submodel></comp:listOfSubmodels>
                 </model>
                 <comp:listOfModelDefinitions><comp:modelDefinition id="mod1"><fbc:listOfGeneProducts><fbc:geneProduct fbc:id="g1" fbc:label="G1"/></fbc:listOfGeneProducts></comp:modelDefinition></comp:listOfModelDefinitions>
               </sbml>"#
        );
        // The fbc gene product is identified by its `fbc:id` alone: the idRef names it.
        assert_eq!(comp_issues(&v1), Vec::<String>::new());

        let v2 = v1
            .replace(
                "http://www.sbml.org/sbml/level3/version1/core",
                "http://www.sbml.org/sbml/level3/version2/core",
            )
            .replace(
                "http://www.sbml.org/sbml/level3/version1/comp/version1",
                "http://www.sbml.org/sbml/level3/version2/comp/version2",
            )
            .replace(r#"level="3" version="1""#, r#"level="3" version="2""#);
        assert_eq!(comp_issues(&v2), Vec::<String>::new());

        // The dangling shape is reported in both versions.
        let dangling = v1.replace(r#"comp:idRef="g1""#, r#"comp:idRef="nope""#);
        assert_eq!(comp_issues(&dangling), vec!["comp-20702".to_string()]);
        let dangling = v2.replace(r#"comp:idRef="g1""#, r#"comp:idRef="nope""#);
        assert_eq!(comp_issues(&dangling), vec!["comp-20702".to_string()]);
    }

    /// `comp-20703`: the unitRef must name a UnitDefinition of the referenced model - an
    /// identifier that holds another class of object breaks it just the same.
    #[test]
    fn a_unit_ref_that_names_no_unit_definition_is_reported() {
        let document = composed_document(
            SUB1,
            r#"<comp:listOfPorts><comp:port comp:id="p2" comp:unitRef="nope"/></comp:listOfPorts>"#,
        );
        assert_eq!(comp_issues(&document), vec!["comp-20703".to_string()]);

        let document = composed_document(
            SUB1,
            r#"<comp:listOfPorts><comp:port comp:id="p2" comp:unitRef="S1"/></comp:listOfPorts>"#,
        );
        // `S1` is a species, not a UnitDefinition.
        assert_eq!(comp_issues(&document), vec!["comp-20703".to_string()]);

        let document = composed_document(
            SUB1,
            r#"<comp:listOfPorts><comp:port comp:id="p2" comp:unitRef="u1"/></comp:listOfPorts>"#,
        );
        assert_eq!(comp_issues(&document), Vec::<String>::new());
    }

    /// `comp-20704`: the metaIdRef must name a metaid of the referenced model.
    #[test]
    fn a_meta_id_ref_that_names_no_metaid_is_reported() {
        let document = composed_document(
            &sub_with_deletions(r#"<comp:deletion comp:id="d" comp:metaIdRef="nope"/>"#),
            r#"<listOfSpecies><species id="S2" compartment="C" metaid="mm" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies>"#,
        );
        assert_eq!(comp_issues(&document), vec!["comp-20704".to_string()]);

        let document = composed_document(
            &sub_with_deletions(r#"<comp:deletion comp:id="d" comp:metaIdRef="mm"/>"#),
            r#"<listOfSpecies><species id="S2" compartment="C" metaid="mm" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies>"#,
        );
        assert_eq!(comp_issues(&document), Vec::<String>::new());
    }

    /// `comp-20705`: the parent of an sBaseRef child must point to a submodel, or to a port that
    /// itself points to one.
    #[test]
    fn a_nested_reference_under_a_non_submodel_parent_is_reported() {
        // The deletion names a species; the child under it has no submodel to resolve in.
        let document = composed_document(
            &sub_with_deletions(
                r#"<comp:deletion comp:id="d" comp:idRef="S1"><comp:sBaseRef comp:idRef="C"/></comp:deletion>"#,
            ),
            "",
        );
        assert_eq!(comp_issues(&document), vec!["comp-20705".to_string()]);

        // A port that points to a species steps nowhere either.
        let document = composed_document(
            &sub_with_deletions(
                r#"<comp:deletion comp:id="d" comp:portRef="pS"><comp:sBaseRef comp:idRef="C"/></comp:deletion>"#,
            ),
            r#"<comp:listOfPorts><comp:port comp:id="pS" comp:idRef="C"/></comp:listOfPorts>"#,
        );
        assert_eq!(comp_issues(&document), vec!["comp-20705".to_string()]);

        // The parent points to a submodel: the child resolves inside it.
        let document = plain_document(
            &format!(
                r#"<listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments>{}"#,
                sub_with_deletions(
                    r#"<comp:deletion comp:id="d" comp:idRef="subIn"><comp:sBaseRef comp:idRef="C2"/></comp:deletion>"#
                )
            ),
            r#"<comp:modelDefinition id="mod1"><comp:listOfSubmodels><comp:submodel comp:id="subIn" comp:modelRef="mod2"/></comp:listOfSubmodels></comp:modelDefinition><comp:modelDefinition id="mod2"><listOfCompartments><compartment id="C2" spatialDimensions="3" size="1" constant="true"/></listOfCompartments></comp:modelDefinition>"#,
        );
        assert_eq!(comp_issues(&document), Vec::<String>::new());

        // The parent points to a port that points to a submodel: the child resolves inside it.
        let document = plain_document(
            &format!(
                r#"<listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments>{}"#,
                sub_with_deletions(
                    r#"<comp:deletion comp:id="d" comp:portRef="pIn"><comp:sBaseRef comp:idRef="C2"/></comp:deletion>"#
                )
            ),
            r#"<comp:modelDefinition id="mod1"><comp:listOfSubmodels><comp:submodel comp:id="subIn" comp:modelRef="mod2"/></comp:listOfSubmodels><comp:listOfPorts><comp:port comp:id="pIn" comp:idRef="subIn"/></comp:listOfPorts></comp:modelDefinition><comp:modelDefinition id="mod2"><listOfCompartments><compartment id="C2" spatialDimensions="3" size="1" constant="true"/></listOfCompartments></comp:modelDefinition>"#,
        );
        assert_eq!(comp_issues(&document), Vec::<String>::new());
    }

    /// `comp-20714`: an object may only be referenced in one way.
    #[test]
    fn an_object_referenced_in_two_ways_is_reported() {
        // The species `S1` of the definition is both the target of the port `p1` and the target
        // of the replaced element of `S2`: two ways, one report.
        let document = plain_document(
            &format!(
                r#"<listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments>
                   <listOfSpecies><species id="S2" compartment="C" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"><comp:listOfReplacedElements><comp:replacedElement comp:submodelRef="sub1" comp:idRef="S1"/></comp:listOfReplacedElements></species></listOfSpecies>
                   {SUB1}"#
            ),
            r#"<comp:modelDefinition id="mod1"><listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments><listOfSpecies><species id="S1" compartment="C" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies><comp:listOfPorts><comp:port comp:id="p1" comp:idRef="S1"/></comp:listOfPorts></comp:modelDefinition>"#,
        );
        assert_eq!(comp_issues(&document), vec!["comp-20714".to_string()]);

        // The same shape with the replacement naming another object: one way each, no report.
        let document = plain_document(
            &format!(
                r#"<listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments>
                   <listOfSpecies><species id="S2" compartment="C" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"><comp:listOfReplacedElements><comp:replacedElement comp:submodelRef="sub1" comp:idRef="S3"/></comp:listOfReplacedElements></species></listOfSpecies>
                   {SUB1}"#
            ),
            r#"<comp:modelDefinition id="mod1"><listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments><listOfSpecies><species id="S1" compartment="C" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/><species id="S3" compartment="C" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies><comp:listOfPorts><comp:port comp:id="p1" comp:idRef="S1"/></comp:listOfPorts></comp:modelDefinition>"#,
        );
        assert_eq!(comp_issues(&document), Vec::<String>::new());
    }

    /// `comp-20804`: no two ports of a model reference the same object.
    #[test]
    fn two_ports_on_one_object_are_reported() {
        let document = plain_document(
            r#"<listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments><comp:listOfPorts><comp:port comp:id="pC" comp:idRef="C"/><comp:port comp:id="p2" comp:idRef="C"/></comp:listOfPorts>"#,
            r#"<comp:modelDefinition id="mod1"><listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments></comp:modelDefinition>"#,
        );
        assert_eq!(comp_issues(&document), vec!["comp-20804".to_string()]);

        // Two ports naming different objects: no report.
        let document = plain_document(
            r#"<listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments><listOfSpecies><species id="S1" compartment="C" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies><comp:listOfPorts><comp:port comp:id="pC" comp:idRef="C"/><comp:port comp:id="pS" comp:idRef="S1"/></comp:listOfPorts>"#,
            r#"<comp:modelDefinition id="mod1"><listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments></comp:modelDefinition>"#,
        );
        assert_eq!(comp_issues(&document), Vec::<String>::new());
    }

    /// `comp-21010`: no two replaced elements of a model reference the same object, unless the
    /// object is a Deletion - and unless the two reach it through different submodels, which
    /// name different objects of the composition.
    #[test]
    fn two_replaced_elements_on_one_object_are_reported() {
        let document = plain_document(
            &format!(
                r#"<listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments>
                   <listOfSpecies>
                     <species id="S2" compartment="C" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"><comp:listOfReplacedElements><comp:replacedElement comp:submodelRef="sub1" comp:idRef="S1"/></comp:listOfReplacedElements></species>
                     <species id="S3" compartment="C" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"><comp:listOfReplacedElements><comp:replacedElement comp:submodelRef="sub1" comp:idRef="S1"/></comp:listOfReplacedElements></species>
                   </listOfSpecies>
                   {SUB1}"#
            ),
            r#"<comp:modelDefinition id="mod1"><listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments><listOfSpecies><species id="S1" compartment="C" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies></comp:modelDefinition>"#,
        );
        assert_eq!(comp_issues(&document), vec!["comp-21010".to_string()]);

        // Four submodels of one model, each instantiating the same definition, each replacing
        // their own instance's compartment: four references, four objects, no report (the `dyn`
        // fixture of this crate is that shape).
        let grid = (1..=4)
            .map(|i| format!(r#"<comp:submodel comp:id="grid{i}" comp:modelRef="cell"/>"#))
            .collect::<Vec<_>>()
            .join("");
        let holders = (1..=4)
            .map(|i| {
                format!(
                    r#"<compartment id="G{i}" spatialDimensions="3" size="1" constant="false"><comp:listOfReplacedElements><comp:replacedElement comp:submodelRef="grid{i}" comp:idRef="C"/></comp:listOfReplacedElements></compartment>"#
                )
            })
            .collect::<Vec<_>>()
            .join("");
        let document = format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1" comp:required="true" level="3" version="1">
                 <model id="m"><listOfCompartments>{holders}</listOfCompartments><comp:listOfSubmodels>{grid}</comp:listOfSubmodels></model>
                 <comp:listOfModelDefinitions><comp:modelDefinition id="cell"><listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="false"/></listOfCompartments></comp:modelDefinition></comp:listOfModelDefinitions>
               </sbml>"#
        );
        assert_eq!(comp_issues(&document), Vec::<String>::new());

        // Two replaced elements naming one Deletion through the deletion attribute: the exception
        // the rule states, and no class comparison for it (experiment e6).
        let document = composed_document(
            &format!(
                r#"<listOfSpecies><species id="S2" compartment="C" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"><comp:listOfReplacedElements><comp:replacedElement comp:submodelRef="sub1" comp:deletion="d"/></comp:listOfReplacedElements></species><species id="S3" compartment="C" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"><comp:listOfReplacedElements><comp:replacedElement comp:submodelRef="sub1" comp:deletion="d"/></comp:listOfReplacedElements></species></listOfSpecies>{}"#,
                r#"<comp:listOfSubmodels><comp:submodel comp:id="sub1" comp:modelRef="mod1"><comp:listOfDeletions><comp:deletion comp:id="d" comp:idRef="C"/></comp:listOfDeletions></comp:submodel></comp:listOfSubmodels>"#
            ),
            "",
        );
        assert_eq!(comp_issues(&document), Vec::<String>::new());
    }

    /// `comp-21201`: the class of the replacement must match the class of the replaced element,
    /// with the exceptions the rule and its two versions state.
    #[test]
    fn a_replacement_of_the_wrong_class_is_reported() {
        // The Parameter replaces a Compartment: the mathematical-meaning exception runs the
        // other way (a math class may replace a Parameter), so the classes conflict.
        let document = plain_document(
            &format!(
                r#"<listOfParameters><parameter id="param1" constant="true"><comp:listOfReplacedElements><comp:replacedElement comp:submodelRef="sub1" comp:idRef="subC"/></comp:listOfReplacedElements></parameter></listOfParameters>{SUB1}"#
            ),
            r#"<comp:modelDefinition id="mod1"><listOfCompartments><compartment id="subC" spatialDimensions="3" size="1" constant="true"/></listOfCompartments></comp:modelDefinition>"#,
        );
        assert_eq!(comp_issues(&document), vec!["comp-21201".to_string()]);

        // A species may replace a Parameter: the exception the Version 1 text states.
        let document = plain_document(
            &format!(
                r#"<listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments>
                   <listOfSpecies><species id="S2" compartment="C" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"><comp:listOfReplacedElements><comp:replacedElement comp:submodelRef="sub1" comp:idRef="param1"/></comp:listOfReplacedElements></species></listOfSpecies>
                   {SUB1}"#
            ),
            r#"<comp:modelDefinition id="mod1"><listOfParameters><parameter id="param1" constant="true"/></listOfParameters></comp:modelDefinition>"#,
        );
        assert_eq!(comp_issues(&document), Vec::<String>::new());
    }

    /// `comp-21201` and the LocalParameter exceptions of Version 2: a Parameter may replace a
    /// LocalParameter in Version 2, and may not in Version 1.
    #[test]
    fn the_local_parameter_exception_follows_the_version() {
        let v1 = plain_document(
            &format!(
                r#"<listOfParameters><parameter id="P1" constant="true"><comp:listOfReplacedElements><comp:replacedElement comp:submodelRef="sub1" comp:idRef="lp1"/></comp:listOfReplacedElements></parameter></listOfParameters>{SUB1}"#
            ),
            r#"<comp:modelDefinition id="mod1"><listOfReactions><reaction id="R1" reversible="true" fast="false"><kineticLaw><math xmlns="http://www.w3.org/1998/Math/MathML"><cn type="integer">1</cn></math><listOfLocalParameters><localParameter id="lp1" value="1" constant="true"/></listOfLocalParameters></kineticLaw></reaction></listOfReactions></comp:modelDefinition>"#,
        );
        assert_eq!(comp_issues(&v1), vec!["comp-21201".to_string()]);

        let v2 = v1
            .replace(
                "http://www.sbml.org/sbml/level3/version1/core",
                "http://www.sbml.org/sbml/level3/version2/core",
            )
            .replace(
                "http://www.sbml.org/sbml/level3/version1/comp/version1",
                "http://www.sbml.org/sbml/level3/version2/comp/version2",
            )
            .replace(r#"level="3" version="1""#, r#"level="3" version="2""#);
        assert_eq!(comp_issues(&v2), Vec::<String>::new());
    }

    /// `comp-21202`: the core `id` of the replaced element must survive into the replacement.
    #[test]
    fn a_replacement_without_the_id_of_the_replaced_element_is_reported() {
        let document = format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1" comp:required="true" level="3" version="1">
                 <model id="m">
                   <listOfParameters><parameter id="px" constant="true"/></listOfParameters>
                   <listOfInitialAssignments>
                     <initialAssignment symbol="px">
                       <math xmlns="http://www.w3.org/1998/Math/MathML"><cn type="integer">1</cn></math>
                       <comp:listOfReplacedElements>
                         <comp:replacedElement comp:submodelRef="sub1" comp:idRef="ia1"/>
                       </comp:listOfReplacedElements>
                     </initialAssignment>
                   </listOfInitialAssignments>
                   {}
                 </model>
                 <comp:listOfModelDefinitions>
                   <comp:modelDefinition id="mod1">
                     <listOfParameters><parameter id="py" constant="true"/></listOfParameters>
                     <listOfInitialAssignments>
                       <initialAssignment id="ia1" symbol="py">
                         <math xmlns="http://www.w3.org/1998/Math/MathML"><cn type="integer">1</cn></math>
                       </initialAssignment>
                     </listOfInitialAssignments>
                   </comp:modelDefinition>
                 </comp:listOfModelDefinitions>
               </sbml>"#,
            SUB1
        );
        assert_eq!(comp_issues(&document), vec!["comp-21202".to_string()]);

        // The replacement carries an id of its own: no report.
        let document = document.replace(
            r#"<initialAssignment symbol="px">"#,
            r#"<initialAssignment id="ia2" symbol="px">"#,
        );
        assert_eq!(comp_issues(&document), Vec::<String>::new());
    }

    /// `comp-21203`: the metaid of the replaced element must survive into the replacement.
    #[test]
    fn a_replacement_without_the_metaid_of_the_replaced_element_is_reported() {
        let model = r#"<listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments>
                         <listOfSpecies><species id="S2" compartment="C" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"><comp:listOfReplacedElements><comp:replacedElement comp:submodelRef="sub1" comp:idRef="S1"/></comp:listOfReplacedElements></species></listOfSpecies>"#;
        let document = plain_document(
            &format!("{model}{}", SUB1),
            r#"<comp:modelDefinition id="mod1"><listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments><listOfSpecies><species id="S1" compartment="C" metaid="mm" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies></comp:modelDefinition>"#,
        );
        assert_eq!(comp_issues(&document), vec!["comp-21203".to_string()]);

        // Neither element carries a metaid: no report.
        let document = plain_document(
            &format!("{model}{}", SUB1),
            r#"<comp:modelDefinition id="mod1"><listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments><listOfSpecies><species id="S1" compartment="C" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/></listOfSpecies></comp:modelDefinition>"#,
        );
        assert_eq!(comp_issues(&document), Vec::<String>::new());
    }

    /// `comp-21204`: a package identifier attribute of the replaced element must survive into
    /// the replacement. The comp package's own identifier is not one of them: the suite's one
    /// document of the shape expects no report for it (the calibration of 2026-10).
    #[test]
    fn a_replacement_without_the_package_identifier_of_the_replaced_element_is_reported() {
        let fbc = r#"xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2""#;
        let document = format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1" {fbc} level="3" version="1" comp:required="true">
                 <model id="m">
                   <fbc:listOfGeneProducts>
                     <fbc:geneProductAssociation>
                       <comp:listOfReplacedElements>
                         <comp:replacedElement comp:submodelRef="sub1" comp:idRef="assoc1"/>
                       </comp:listOfReplacedElements>
                     </fbc:geneProductAssociation>
                   </fbc:listOfGeneProducts>
                   {}
                 </model>
                 <comp:listOfModelDefinitions>
                   <comp:modelDefinition id="mod1">
                     <fbc:listOfGeneProducts>
                       <fbc:geneProductAssociation fbc:id="assoc1"/>
                     </fbc:listOfGeneProducts>
                   </comp:modelDefinition>
                 </comp:listOfModelDefinitions>
               </sbml>"#,
            SUB1
        );
        assert_eq!(comp_issues(&document), vec!["comp-21204".to_string()]);

        // The replacement carries its own fbc identifier: no report.
        let document = document.replace(
            "<fbc:geneProductAssociation>\n",
            "<fbc:geneProductAssociation fbc:id=\"assoc2\">\n",
        );
        assert_eq!(comp_issues(&document), Vec::<String>::new());
    }

    /// `comp-10501`: the units of the replaced element, times the units of any conversion
    /// factor, must equal the units of the replacement.
    #[test]
    fn a_replacement_whose_units_do_not_match_is_reported() {
        // param1 (metre) replaces param2 (mole): the units differ.
        let document = plain_document(
            &format!(
                r#"<listOfParameters><parameter id="param1" constant="true" units="metre"><comp:listOfReplacedElements><comp:replacedElement comp:submodelRef="sub1" comp:idRef="param2"/></comp:listOfReplacedElements></parameter></listOfParameters>{SUB1}"#
            ),
            r#"<comp:modelDefinition id="mod1"><listOfParameters><parameter id="param2" constant="true" units="mole"/></listOfParameters></comp:modelDefinition>"#,
        );
        assert_eq!(comp_issues(&document), vec!["comp-10501".to_string()]);

        // The same units: no report.
        let document = plain_document(
            &format!(
                r#"<listOfParameters><parameter id="param1" constant="true" units="metre"><comp:listOfReplacedElements><comp:replacedElement comp:submodelRef="sub1" comp:idRef="param2"/></comp:listOfReplacedElements></parameter></listOfParameters>{SUB1}"#
            ),
            r#"<comp:modelDefinition id="mod1"><listOfParameters><parameter id="param2" constant="true" units="metre"/></listOfParameters></comp:modelDefinition>"#,
        );
        assert_eq!(comp_issues(&document), Vec::<String>::new());

        // The conversion factor: param2 (metre * second^exponent) times cf (second) is param1
        // (metre) exactly when the exponent is -1.
        let factor = |exponent: &str| {
            plain_document(
                &format!(
                    r#"<listOfParameters><parameter id="param1" constant="true" units="metre"><comp:listOfReplacedElements><comp:replacedElement comp:submodelRef="sub1" comp:idRef="param2" comp:conversionFactor="cf"/></comp:listOfReplacedElements></parameter><parameter id="cf" constant="true" units="second"/></listOfParameters>{SUB1}"#
                ),
                &format!(
                    r#"<comp:modelDefinition id="mod1"><listOfUnitDefinitions><unitDefinition id="m_s"><listOfUnits><unit kind="metre" scale="0" exponent="1" multiplier="1"/><unit kind="second" scale="0" exponent="{exponent}" multiplier="1"/></listOfUnits></unitDefinition></listOfUnitDefinitions><listOfParameters><parameter id="param2" constant="true" units="m_s"/></listOfParameters></comp:modelDefinition>"#
                ),
            )
        };
        // metre * second^-1 * second = metre: the units match.
        assert_eq!(comp_issues(&factor("-1")), Vec::<String>::new());
        // metre * second^-2 * second is metre per second, not metre: they do not.
        assert_eq!(comp_issues(&factor("-2")), vec!["comp-10501".to_string()]);

        // The replacedBy direction carries no factor: param1 (metre) is replaced by param2 (mole).
        let document = plain_document(
            &format!(
                r#"<listOfParameters><parameter id="param1" constant="true" units="metre"><comp:replacedBy comp:submodelRef="sub1" comp:idRef="param2"/></parameter></listOfParameters>{SUB1}"#
            ),
            r#"<comp:modelDefinition id="mod1"><listOfParameters><parameter id="param2" constant="true" units="mole"/></listOfParameters></comp:modelDefinition>"#,
        );
        assert_eq!(comp_issues(&document), vec!["comp-10501".to_string()]);

        // Compartments with undeclared units on both sides: nothing is established, and the rule
        // stays silent (brief 3.4) - the suite's comp-10501-fail-01-03/07 documents are the
        // known difference of this shape.
        let document = plain_document(
            &format!(
                r#"<listOfCompartments><compartment id="CX" spatialDimensions="3" size="1" constant="false"><comp:listOfReplacedElements><comp:replacedElement comp:submodelRef="sub1" comp:idRef="CY"/></comp:listOfReplacedElements></compartment></listOfCompartments>{SUB1}"#
            ),
            r#"<comp:modelDefinition id="mod1"><listOfCompartments><compartment id="CY" spatialDimensions="3" size="1" constant="false"/></listOfCompartments></comp:modelDefinition>"#,
        );
        assert_eq!(comp_issues(&document), Vec::<String>::new());
    }

    /// The resolver terminates on a cyclic submodel graph: `comp-20616`/`comp-20617` own the
    /// cycle report (brief 3.5), and the resolver must neither recurse forever nor report a
    /// cycle of its own.
    #[test]
    fn a_cyclic_submodel_graph_terminates_and_reports_no_resolver_rule() {
        // Model `m` holds sub_B, which instantiates `B`; `B` holds sub_A, which instantiates `m`
        // again: the reference graph is a two-model cycle. A replaced element walks the cycle:
        // through sub_B into B, then into sub_A, then back into m - and the walk ends, because
        // the chain is the document's own finite tree of sBaseRef children.
        let document = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1" comp:required="true" level="3" version="1">
                 <model id="m">
                   <listOfSpecies><species id="S2" compartment="C" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false">
                     <comp:listOfReplacedElements>
                       <comp:replacedElement comp:submodelRef="sub_B" comp:idRef="sub_A">
                         <comp:sBaseRef comp:idRef="sub_B"/>
                       </comp:replacedElement>
                     </comp:listOfReplacedElements>
                   </species></listOfSpecies>
                   <listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments>
                   <comp:listOfSubmodels>
                     <comp:submodel comp:id="sub_B" comp:modelRef="B"/>
                   </comp:listOfSubmodels>
                 </model>
                 <comp:listOfModelDefinitions>
                   <comp:modelDefinition id="B">
                     <listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments>
                     <comp:listOfSubmodels>
                       <comp:submodel comp:id="sub_A" comp:modelRef="m"/>
                     </comp:listOfSubmodels>
                   </comp:modelDefinition>
                 </comp:listOfModelDefinitions>
               </sbml>"#;
        let reported = comp_issues(document);
        for rule in [
            "comp-20701",
            "comp-20702",
            "comp-20703",
            "comp-20704",
            "comp-20705",
            "comp-20714",
        ] {
            assert!(
                !reported.contains(&rule.to_string()),
                "the resolver reported {rule} on a cyclic graph: {reported:?}"
            );
        }

        // The port cycle: p1 names p2's metaid and p2 names p1's, so a deletion that steps
        // through p1 recurses - and the visited set ends it with an unknown result, silently.
        let document = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" xmlns:comp="http://www.sbml.org/sbml/level3/version1/comp/version1" comp:required="true" level="3" version="1">
                 <model id="m">
                   <listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments>
                   <comp:listOfSubmodels>
                     <comp:submodel comp:id="sub1" comp:modelRef="mod1">
                       <comp:listOfDeletions>
                         <comp:deletion comp:id="d" comp:portRef="p1">
                           <comp:sBaseRef comp:idRef="C"/>
                         </comp:deletion>
                       </comp:listOfDeletions>
                     </comp:submodel>
                   </comp:listOfSubmodels>
                 </model>
                 <comp:listOfModelDefinitions>
                   <comp:modelDefinition id="mod1">
                     <listOfCompartments><compartment id="C" spatialDimensions="3" size="1" constant="true"/></listOfCompartments>
                     <comp:listOfPorts>
                       <comp:port comp:id="p1" metaid="m1" comp:metaIdRef="m2"/>
                       <comp:port comp:id="p2" metaid="m2" comp:metaIdRef="m1"/>
                     </comp:listOfPorts>
                   </comp:modelDefinition>
                 </comp:listOfModelDefinitions>
               </sbml>"#;
        let reported = comp_issues(document);
        for rule in [
            "comp-20701",
            "comp-20702",
            "comp-20703",
            "comp-20704",
            "comp-20705",
            "comp-20714",
        ] {
            assert!(
                !reported.contains(&rule.to_string()),
                "the resolver reported {rule} on a cyclic port chain: {reported:?}"
            );
        }
    }
}
