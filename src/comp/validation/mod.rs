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
//!
//! The data types of the attributes (`comp-20608`, `comp-20706` and the rest) are rows of the
//! value-rule table ([`crate::constants::package_value_rules`]), which the same document pass applies
//! once per element, so they are not repeated here and are not reported by the type check: the type
//! check never reaches a comp element, and the read of an `SId` answers `None` for a value that does
//! not parse. The rules that need a flattened model (`comp-20616`, `comp-20617`,
//! `comp-21201`-`comp-21204`) and the rules about the *content* of a list (the allowed-children,
//! unique-children and non-empty-container families) are not checked, and [`crate::comp`] states
//! which of the package's 101 rules are covered.
//!
//! # Errors
//!
//! Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
//! current thread has fired; the pass accounts for one step per element.

use std::collections::BTreeSet;

use crate::cancellation::CancellationCheck;
use crate::constants::element::REQUIRED_ATTRIBUTES;
use crate::constants::namespaces::{
    is_core_namespace, is_package_namespace_of, separate_prefix_name, NS_COMP,
};
use crate::core::validation::type_check::{
    required_children_are_withdrawn, validate_allowed_children, validate_required_children,
    validate_unique_children,
};
use crate::xml::XmlElement;
use crate::SbmlIssue;
use crate::SbmlResult;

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
/// Two walks: the first collects the identifiers a `comp:modelRef` may name, the second checks every
/// comp element against the tables above. Both account for one step per element, so the pass is
/// cancellable like every other phase of [`crate::Sbml::validate`].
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
    let mut models: BTreeSet<String> = BTreeSet::new();
    collect_model_identifiers(root, &mut models, check)?;
    check_rules(root, &models, issues, check)?;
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
    let declared = root
        .element()
        .namespace_declarations()
        .into_values()
        .flatten()
        .any(|binding| is_package_namespace_of(binding.uri(), NS_COMP.0));
    if !declared || comp_attribute(root, "required").is_some() {
        return;
    }
    let message = "The document uses the Hierarchical Model Composition package but the <sbml> \
                   object has no value for the attribute 'comp:required'. (Rule comp-20201.)"
        .to_string();
    issues.push(SbmlIssue::new("comp-20201", root, message));
}

/// Collects the identifiers of the models a submodel may instantiate: the `<model>` of the document,
/// every `<comp:modelDefinition>` and every `<comp:externalModelDefinition>`.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
/// current thread has fired.
fn collect_model_identifiers(
    element: &XmlElement,
    models: &mut BTreeSet<String>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    let tag = element.tag_name();
    // A `modelDefinition` is a model in the comp namespace, so its identifier is the core `id`; an
    // `externalModelDefinition` is not a model and carries the package's own `comp:id`. Both rules
    // about `modelRef` name the two classes explicitly, which is why the two spellings are here.
    //
    // All three are matched on the *expanded* name: a `<foo:model>`, `<foo:modelDefinition>` or
    // `<foo:externalModelDefinition>` of another namespace is not one of the three (the type check
    // reports it, and it is a look-alike a document may carry for any reason), so registering its
    // `id` would let a `comp:modelRef` name a model the document does not have - the same false
    // pass of `comp-20615` that an annotation-embedded definition used to produce.
    let is_a_core_model = tag.as_str() == "model"
        && element
            .element()
            .namespace()
            .is_some_and(|it| is_core_namespace(it.uri()));
    let is_a_definition = tag.as_str() == "modelDefinition" && is_comp_element(element);
    let is_an_external_definition =
        tag.as_str() == "externalModelDefinition" && is_comp_element(element);
    let identifier = if is_a_core_model || is_a_definition {
        element.get_attribute("id")
    } else if is_an_external_definition {
        comp_attribute(element, "id")
    } else {
        None
    };
    if let Some(identifier) = identifier {
        models.insert(identifier);
    }
    for child in element.child_elements() {
        // The content of an `annotation` or a `notes` is not model content, so a `modelDefinition`
        // written there does not define a model: registering its id would let a `comp:modelRef`
        // name a model the document does not have (rule `comp-20615`).
        if child.is_free_form_payload() {
            continue;
        }
        collect_model_identifiers(&child, models, check)?;
    }
    Ok(())
}

/// Checks every comp element of `root` against the rules of this module.
///
/// # Errors
///
/// Returns [`SbmlError::Cancelled`](crate::SbmlError::Cancelled) if a cancellation trigger of the
/// current thread has fired.
fn check_rules(
    element: &XmlElement,
    models: &BTreeSet<String>,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    if is_comp_element(element) {
        // Each check reports at most one issue per element and rule, with a rule id of its own, so
        // an element that breaks one rule twice (a submodel missing both required attributes, a port
        // missing one and carrying another it does not permit) is one report. That is the crate's
        // convention and what the corpus's duplicate check enforces.
        check_core_attributes(element, issues);
        check_required_attributes(element, issues);
        check_pointing(element, issues);
        check_model_ref(element, models, issues);
        check_content_model(element, issues);
        check_single_reference(element, issues);
    }
    for child in element.child_elements() {
        // The content of an `annotation` or a `notes` is not model content, so no comp rule speaks
        // about the elements inside one.
        if child.is_free_form_payload() {
            continue;
        }
        check_rules(&child, models, issues, check)?;
    }
    Ok(())
}

/// The allowed, unique and required children of a comp element.
///
/// Those three checks are called by the type check, and the type check never reaches an element of
/// this package: there is no `CanTypeCheck` implementation under `src/comp`, because comp's objects
/// are not all reachable from the typed walk (the definitions live outside `<model>`, and the
/// `SBase` extension lives on objects of the core and of every other package). Without this call
/// the rows of `ALLOWED_CHILDREN`, `UNIQUE_CHILDREN` and `REQUIRED_CHILDREN` that describe a comp
/// element would be inert data - the "wired on paper" state this module exists to avoid.
///
/// The call is made once per element, by the document pass that calls this module, so a comp
/// element is checked exactly once. The elements of the packages the typed walk *does* reach (FBC,
/// Layout, Qual) are not checked here: the walk already checks them, and a second call would
/// report one mistake twice. The `<sbml>` container is not an element of this package either, so
/// the two rules about its comp lists (`comp-20205`, `comp-20211`) come from the walk, which
/// reaches the root.
fn check_content_model(element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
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

/// Whether `element` is an element of the comp package.
///
/// Any published version of the package counts, which is what
/// [`is_package_namespace_of`] answers; the two spellings of the
/// recursive reference are the caller's business, and the tables of this module name the written one
/// because a `sbaseRef` element carries the same attributes.
fn is_comp_element(element: &XmlElement) -> bool {
    element
        .element()
        .namespace()
        .is_some_and(|it| is_package_namespace_of(it.uri(), NS_COMP.0))
}

/// The value of the comp-namespaced attribute `name` of `element`, if it has one.
fn comp_attribute(element: &XmlElement, name: &str) -> Option<String> {
    element
        .attributes()
        .into_iter()
        .find_map(|(attribute, value)| {
            (attribute.local_name_str() == name
                && attribute
                    .namespace()
                    .is_some_and(|it| is_package_namespace_of(it.uri(), NS_COMP.0)))
            .then(|| value.as_str().to_string())
        })
}

/// A comp class whose rule states the *core* half of its attribute set, and the rule that says so.
///
/// A rule that reads "may have the optional attributes `metaid` and `sboTerm` defined by SBML Level 3
/// Core. No other attributes from the SBML Level 3 Core namespace **or** the Hierarchical Model
/// Composition namespace are permitted" covers both halves of the attribute set in one sentence, and
/// the six list containers are worded that way. The other classes have two rules: a `<submodel>`
/// states its comp attributes in `comp-20607` and its core ones in `comp-20601`. Both shapes are rows
/// here, because the check is the same; the difference is only which rule the report names.
const CORE_ATTRIBUTE_RULES: &[CoreAttributeRule] = &[
    // The six list containers: one rule for both halves.
    CoreAttributeRule {
        element: "listOfReplacedElements",
        rule: "comp-20103",
        permitted: &["metaid", "sboTerm"],
    },
    CoreAttributeRule {
        element: "listOfModelDefinitions",
        rule: "comp-20209",
        permitted: &["metaid", "sboTerm"],
    },
    CoreAttributeRule {
        element: "listOfExternalModelDefinitions",
        rule: "comp-20210",
        permitted: &["metaid", "sboTerm"],
    },
    CoreAttributeRule {
        element: "listOfSubmodels",
        rule: "comp-20505",
        permitted: &["metaid", "sboTerm"],
    },
    CoreAttributeRule {
        element: "listOfPorts",
        rule: "comp-20506",
        permitted: &["metaid", "sboTerm"],
    },
    CoreAttributeRule {
        element: "listOfDeletions",
        rule: "comp-20606",
        permitted: &["metaid", "sboTerm"],
    },
    // The two classes whose core half is a rule of its own.
    CoreAttributeRule {
        element: "submodel",
        rule: "comp-20601",
        permitted: &["metaid", "sboTerm"],
    },
    CoreAttributeRule {
        element: "externalModelDefinition",
        rule: "comp-20301",
        permitted: &["metaid", "sboTerm"],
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
/// `<submodel>`, `comp-20301` for an `<externalModelDefinition>`), so this check is the whole of the
/// package's core-half coverage: a comp class *not* in the table is one whose core half no rule of
/// this crate states, and an unprefixed attribute of it is left alone.
fn check_core_attributes(element: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let tag = element.tag_name();
    let attributes = element.attributes();
    for core_rule in CORE_ATTRIBUTE_RULES {
        if core_rule.element != tag.as_str() {
            continue;
        }
        // One report per element and rule: an element with two unpermitted attributes breaks the
        // rule once in the terms the specification uses.
        let unpermitted = attributes.keys().find(|attribute| {
            attribute.namespace().is_none()
                && !core_rule.permitted.contains(&attribute.local_name_str())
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
    // follows.
    let rule = match tag.as_str() {
        "submodel" => "comp-20607",
        "externalModelDefinition" => "comp-20303",
        "port" => "comp-20803",
        "replacedElement" => "comp-21003",
        "replacedBy" => "comp-21103",
        _ => return,
    };
    let message = format!(
        "The <{tag}> object must have a value for the required attribute 'comp:{local}'. (Rule \
         {rule}.)"
    );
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

#[cfg(test)]
mod tests {
    use crate::{Sbml, SbmlIssue};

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

        let document = sbml_document(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="m"/></comp:listOfSubmodels>"#,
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
        let document = sbml_document(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="m">
                 <comp:listOfDeletions><comp:deletion comp:id="d"/></comp:listOfDeletions>
               </comp:submodel></comp:listOfSubmodels>"#,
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
        // The model of the document itself.
        let document = sbml_document(
            r#"<comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="m"/></comp:listOfSubmodels>"#,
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
                   <comp:listOfPorts>
                     <comp:port comp:id="p" comp:idRef="s"/>
                   </comp:listOfPorts>
                 </model>
                 <comp:listOfModelDefinitions>
                   <comp:modelDefinition id="outer"/>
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
        "comp-20712",
        "comp-20713",
        "comp-20903",
        "comp-21001",
        "comp-21003",
        "comp-21101",
        "comp-21102",
        "comp-21103",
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
                   <comp:listOfSubmodels><comp:submodel comp:id="s" comp:modelRef="m">
                     <comp:listOfDeletions>
                       <comp:port comp:id="p" comp:idRef="m"/>
                     </comp:listOfDeletions>
                   </comp:submodel></comp:listOfSubmodels>
                 </model>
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
}
