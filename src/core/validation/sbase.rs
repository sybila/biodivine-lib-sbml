use crate::core::sbase::SbmlUtils;
use crate::core::validation::{
    check_identifier_uniqueness, is_level_3_version_1, matches_sboterm_pattern,
    matches_sid_pattern, matches_xml_id_pattern,
};
use crate::core::{MetaId, SBase, SId};
use crate::xml::{OptionalXmlChild, OptionalXmlProperty, XmlElement, XmlProperty, XmlWrapper};
use crate::SbmlIssue;
use std::collections::HashSet;

/// Validation of rules that are relevant to *all* objects that implement [SBase].
pub(crate) fn validate_sbase<T: SBase>(
    object: &T,
    issues: &mut Vec<SbmlIssue>,
    identifiers: &mut HashSet<SId>,
    meta_ids: &mut HashSet<MetaId>,
) {
    let xml_element = object.xml_element();
    // The core `id`, not `SBase::id`: on a package object the latter is the package's identifier,
    // whose syntax and uniqueness the package's own rules and the identifier union check, so reading
    // it here would report those identifiers a second time under the core ids.
    let id = object.optional_sbml_property::<SId>("id");
    let meta_id = object.meta_id();
    let sbo_term = object.sbo_term();

    // These rules have to be checked first, because they validate the format of each attribute.
    apply_rule_10310(id.get_raw(), xml_element, issues);
    apply_rule_10309(meta_id.get_raw(), xml_element, issues);
    apply_rule_10308(sbo_term.get_raw(), xml_element, issues);

    apply_rule_10307(meta_id.get(), xml_element, issues, meta_ids);
    if let Ok(id) = id.get_checked() {
        apply_rule_10301(id, xml_element, issues, identifiers);
    }

    if let Some(annotation) = object.annotation().get() {
        apply_rule_10401(&annotation, issues);
        apply_rule_10402(&annotation, issues);
        apply_rule_10403(&annotation, issues);
    }
    // Rule 10801: the content of a Notes object is explicitly placed in the XHTML namespace. It
    // runs beside the annotation content rules, on every object that carries notes. Rule 10804
    // runs beside it: the general form the XHTML content of a Notes object may take.
    if let Some(notes) = object.notes().get() {
        apply_rule_10801(&notes, issues);
        apply_rule_10804(&notes, issues);
    }
}

/// ### Rule 10301
/// The value of the attribute id on every instance of the following classes of objects must be unique
/// across the set of all id attribute values of all such objects in a model:
/// [AlgebraicRule](crate::core::rule::AlgebraicRule), [AssignmentRule](crate::core::rule::AssignmentRule),
/// [Compartment](crate::core::Compartment), [Constraint](crate::core::Constraint), [Delay](crate::core::Delay),
/// [Event](crate::core::Event), [EventAssignment](crate::core::EventAssignment),
/// [FunctionDefinition](crate::core::FunctionDefinition),
/// [InitialAssignment](crate::core::InitialAssignment), [KineticLaw](crate::core::KineticLaw),
/// [ListOfCompartments](crate::core::Model::compartments), [ListOfConstraints](crate::core::Model::constraints),
/// [ListOfEventAssignments](crate::core::Event::event_assignments), [ListOfEvents](crate::core::Model::events),
/// [ListOfFunctionDefinitions](crate::core::Model::function_definitions),
/// [ListOfInitialAssignments](crate::core::Model::initial_assignments),
/// [ListOfLocalParameters](crate::core::KineticLaw::local_parameters),
/// [ListOfModifierSpeciesReferences](crate::core::Reaction::modifiers), [ListOfParameters](crate::core::Model::parameters),
/// [ListOfReactions](crate::core::Model::reactions), [ListOfRules](crate::core::Model::rules),
/// [ListOfSpecies](crate::core::Model::species), [ListOfSpeciesReferences](crate::core::Reaction::reactants),
/// [ListOfUnitDefinitions](crate::core::Model::unit_definitions), [ListOfUnits](crate::core::UnitDefinition::units),
/// [Model](crate::core::Model), [ModifierSpeciesReference](crate::core::ModifierSpeciesReference),
/// [Parameter](crate::core::Parameter), [Priority](crate::core::Priority), [RateRule](crate::core::RateRule),
/// [Reaction](crate::core::Reaction), [Species](crate::core::Species), [SpeciesReference](crate::core::SpeciesReference),
/// [Trigger](crate::core::Trigger), and [Unit](crate::core::Unit), plus the *id* attribute values of any SBML Level 3 package
/// element defined to be in the *SId* namespace of the [Model](crate::core::Model).
///
/// The package half of the rule ("plus the id attribute values of any SBML Level 3 package
/// element") is not this check's: each package states the identifier namespace of its own
/// classes in a rule of its own (for example `multi-10301`, which extends the uniqueness of the
/// core identifiers to the identifiers of the multi classes), and the package's document pass is
/// the check that reports it.
pub(crate) fn apply_rule_10301(
    id: Option<SId>,
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    identifiers: &mut HashSet<SId>,
) {
    // The rule names its classes explicitly, and it is not a rule about "every object with an id":
    // a `UnitDefinition` has its own rule (10302), a `LocalParameter` has its own (10303), and an
    // object of a class the list does not name is not covered by this rule at all. Reporting an id
    // conflict on such an object is a false positive - the corpus has 30 of them, all of the shape
    // "two unit definitions or two local parameters share an id" - so the class is checked first.
    // The class list is a property of the document's version: the Level 3 Version 1 text names nine
    // classes, the Version 2 text names the longer list below, and the Level 2 texts name their own
    // list (the Level 3 Version 1 list plus the two type classes), so a document is checked against
    // the list of its own version (a conflict on a class only another version names is not a 10301
    // there).
    let classes = if is_level_3_version_1(xml_element) {
        RULES_10301_CLASSES_L3V1
    } else if crate::constants::version::document_level_version(xml_element)
        .is_some_and(|version| version.level() == 2)
    {
        RULES_10301_CLASSES_L2
    } else {
        RULES_10301_CLASSES
    };
    if !classes.contains(&xml_element.tag_name().as_str()) {
        return;
    }
    // The Level 2 kinetic law states its local parameters as `<parameter>` elements, and the rule
    // text names them as the exception ("parameters defined inside a reaction are treated
    // separately" - rule 10303 owns them); at Level 3 the `localParameter` tag is out of the list
    // already. A local parameter sharing an identifier with a model object is the legal shadowing
    // rules 10216 and 81121's shape, not a uniqueness conflict.
    if xml_element.tag_name() == "parameter" && is_parameter_of_a_kinetic_law(xml_element) {
        return;
    }
    check_identifier_uniqueness("10301", "id", id, xml_element, issues, identifiers);
}

/// Whether `element` is a parameter defined inside a reaction: a `<parameter>` child of the
/// `<listOfParameters>` container of a `<kineticLaw>` (the Level 2 shape of a local parameter).
fn is_parameter_of_a_kinetic_law(element: &XmlElement) -> bool {
    let Some(list) = element.parent() else {
        return false;
    };
    list.tag_name() == "listOfParameters"
        && list
            .parent()
            .is_some_and(|parent| parent.tag_name() == "kineticLaw")
}

/// The classes whose `id` has to be unique across a model, as the Level 3 Version 1 rule 10301
/// names them: nine of them, `Model`, `FunctionDefinition`, `Compartment`, `Species`,
/// `Reaction`, `SpeciesReference`, `ModifierSpeciesReference`, `Event` and `Parameter`.
///
/// A class the Version 2 list adds (a rule, a constraint, a delay, the container classes, ...) is
/// not part of the Version 1 rule, so a Version 1 document is not reported for a conflict on one
/// of them.
pub(crate) const RULES_10301_CLASSES_L3V1: &[&str] = &[
    "model",
    "functionDefinition",
    "compartment",
    "species",
    "reaction",
    "speciesReference",
    "modifierSpeciesReference",
    "event",
    "parameter",
];

/// The classes whose `id` has to be unique across a model, as the Level 2 rule `10301` names them
/// (the rule text of Version 2 through Version 5, which the specification states in the prose of
/// the component section at every one of them).
///
/// The list is the Level 3 Version 1 list plus the two type classes (`compartmentType`,
/// `speciesType`), and it deliberately does not contain `UnitDefinition` or the parameters defined
/// inside a reaction: the rule text names both as exceptions ("the identifiers of instances of
/// UnitDefinition, and parameters defined inside a reaction, are treated separately"), and the
/// parameters of a kinetic law reach this check under the `parameter` tag at Level 2 - the
/// ancestor guard of [`apply_rule_10301`] keeps them out.
pub(crate) const RULES_10301_CLASSES_L2: &[&str] = &[
    "model",
    "functionDefinition",
    "compartmentType",
    "speciesType",
    "compartment",
    "species",
    "reaction",
    "speciesReference",
    "modifierSpeciesReference",
    "event",
    "parameter",
];

/// The classes whose `id` has to be unique across a model, as L3V2 rule 10301 names them.
///
/// The list is the rule text of the specification: the Level 3 Version 2 class list, which
/// contains the container classes as well as the object classes, because the rule names both.
/// It deliberately does not contain `UnitDefinition`, `LocalParameter` or
/// `LocalSpeciesReference`: they have rules of their own (10302 and 10303) and are therefore
/// not part of this one.
pub(crate) const RULES_10301_CLASSES: &[&str] = &[
    "algebraicRule",
    "assignmentRule",
    "compartment",
    "constraint",
    "delay",
    "event",
    "eventAssignment",
    "functionDefinition",
    "initialAssignment",
    "kineticLaw",
    "listOfCompartments",
    "listOfConstraints",
    "listOfEventAssignments",
    "listOfEvents",
    "listOfFunctionDefinitions",
    "listOfInitialAssignments",
    "listOfLocalParameters",
    "listOfModifierSpeciesReferences",
    "listOfParameters",
    "listOfReactions",
    "listOfRules",
    "listOfSpecies",
    "listOfSpeciesReferences",
    "listOfUnitDefinitions",
    "listOfUnits",
    "model",
    "modifierSpeciesReference",
    "parameter",
    "priority",
    "rateRule",
    "reaction",
    "species",
    "speciesReference",
    "trigger",
    "unit",
];

/// ### Rule 10307
/// Every *metaid* attribute value must be unique across the set of all *metaid* values in a model.
pub(crate) fn apply_rule_10307(
    meta_id: Option<MetaId>,
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
    meta_ids: &mut HashSet<MetaId>,
) {
    check_identifier_uniqueness("10307", "meta_id", meta_id, xml_element, issues, meta_ids);
}

/// ### Rule 10308
/// The value of the attribute *sboTerm* must always conform to the syntax of the SBML data type
/// **SBOTerm**, which is a string consisting of the characters `S', `B', `O', ':', followed by
/// exactly seven digits.
pub(crate) fn apply_rule_10308(
    sbo_term: Option<String>,
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
) {
    if !matches_sboterm_pattern(sbo_term.as_deref()) {
        let message = format!(
            "The [sboTerm] attribute value ('{0}') does not conform to the syntax of SBOTerm data type.",
            sbo_term.unwrap()
        );
        issues.push(SbmlIssue::new("10308", xml_element, message))
    }
}

/// ### Rule 10309
/// The value of a *metaid* attribute must always conform to the syntax of the *XML* data type **ID**.
pub(crate) fn apply_rule_10309(
    meta_id: Option<String>,
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
) {
    if !matches_xml_id_pattern(meta_id.as_deref()) {
        let message = format!(
            "The [metaId] attribute value ('{0}') does not conform to the syntax of XML 1.0 ID data type.",
            meta_id.unwrap()
        );
        issues.push(SbmlIssue::new("10309", xml_element, message))
    }
}

/// ### Rule 10310
/// The value of an *id* attribute must always conform to the syntax of the SBML data type **SId**.
pub(crate) fn apply_rule_10310(
    id: Option<String>,
    xml_element: &XmlElement,
    issues: &mut Vec<SbmlIssue>,
) {
    if !matches_sid_pattern(id.as_deref()) {
        let message = format!(
            "The [id] attribute value ('{0}') does not conform to the syntax of SId data type.",
            id.unwrap()
        );
        issues.push(SbmlIssue::new("10310", xml_element, message))
    }
}

//  Rule 10312 ("the value of a `name` attribute must always conform to the syntax of type
//  `string`") has no check, and it is listed as a disabled rule in `validated-rules.txt`.
//
//  `xs:string` is the value space of every character sequence XML admits, so a document the parser
//  accepted cannot violate it: the only values that are not `string` values, the control characters
//  and the two non-characters `U+FFFE` and `U+FFFF`, cannot appear in a parsed document at all. The
//  check that used to be here tested the *escaped* spelling of the value against a pattern that
//  forbade `&`, `'` and `"`, but `biodivine-lib-xml-dom` unescapes an attribute value before the
//  library reads it, so a model named `A & B` (written `name="A &amp; B"`) was reported as a
//  violation. Removing the check is therefore the whole repair, and the rule stays out of the
//  comparison set: enabling it would ask the corpus harness for a rule no input can trigger.

/// ### Rule 10401
/// Every top-level XML element within an **Annotation** object must have an XML namespace declared.
pub(crate) fn apply_rule_10401(annotation: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let top_level_elements = annotation.child_elements();
    // The namespace the document's root declares as its default. At Level 2 an element written
    // without a prefix carries that namespace by inheritance, and an inherited namespace is not a
    // namespace declared for the element: the suite's Level 2 documents of this rule read it so -
    // the `<cytoplasm/>` and `<top>` top-level elements of their annotations inherit the document's
    // core namespace and are reported under 10401 (together with 10403, which names the SBML
    // namespace explicitly), while a prefixed element with a locally declared namespace - the
    // `<rdf:RDF>` of the same documents - is not. The Level 3 half reads it the other way: the
    // suite's `10402-pass-00-05-sev1-l3v1` carries the same unprefixed `<top>` element under the
    // document's default namespace and lists nothing (the comment in the document says "valid:
    // default namespace"), so at Level 3 only an element in *no* namespace violates the rule, and
    // `namespace_url` answers "" exactly for that element.
    let root_default = annotation.document_root().map(|root| root.namespace_url());
    let inherited_is_not_declared = crate::constants::version::document_level_version(annotation)
        .is_some_and(|version| version.level() == 2);

    for element in top_level_elements {
        let namespace = element.namespace_url();
        let inherited_from_the_root_default = inherited_is_not_declared
            && element.full_name() == element.tag_name()
            && root_default.as_deref() == Some(namespace.as_str());
        if namespace.is_empty() || inherited_from_the_root_default {
            let message = format!(
                "XML namespace not declared for '{0}' in annotation.",
                element.full_name()
            );
            issues.push(SbmlIssue::new("10401", element.xml_element(), message))
        }
    }
}

/// ### Rule 10402
/// A given XML namespace cannot be the namespace of more than *one* top-level element within a
/// given **Annotation** object.
pub(crate) fn apply_rule_10402(annotation: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let top_level_elements =
        annotation.child_elements_filtered(|el| !el.namespace_url().is_empty());
    let mut unique_namespaces: HashSet<String> = HashSet::new();

    for element in top_level_elements {
        let namespace = element.namespace_url();

        if unique_namespaces.contains(&namespace) {
            let message = format!(
                "XML namespace '{namespace}' found in multiple top-level elements of <annotation>."
            );
            issues.push(SbmlIssue::new("10402", &element, message));
        } else {
            unique_namespaces.insert(namespace);
        }
    }
}

/// The element names of XHTML 1.0 (the union of the three DTDs: Strict, Transitional and
/// Frameset), the content a `<notes>` is meant to carry. Rule 10801 reads it: the rule reports a
/// top-level element of `<notes>` whose resolved namespace is not the XHTML one **and whose name
/// is an XHTML element name** - the content that should have been placed in the namespace but was
/// not. The gate is the suite's and the reference implementation's, not a reading of the text
/// alone: its `10804-pass-00-13-sev1-l3v1` and `10804-pass-00-24-sev1-l3v2` documents carry an
/// `<invalidTag>` outside the namespace inside `<notes>` and list no 10801, and the reference
/// implementation draws a report for every XHTML element name tested outside the namespace
/// (`h2`, `p`, `span`, `center`, `font`, `isindex`, `basefont`, `tt`, `dir`, `menu`, `acronym`,
/// `applet`, `noframes`, `strike`, `big`, `textarea`) and none for a name that is not one
/// (`invalidTag`, `foo`, `xyzzy`, `listing`, `plaintext`, `blink`, `marquee`, `article`, `embed`).
/// The one disagreement is `optgroup`: an XHTML 1.0 element (all three DTDs define it) that the
/// reference implementation does not report. The table keeps it, so an `<optgroup>` outside the
/// namespace is reported here and not by the reference implementation; the suite has no document
/// for it. A name the table does not hold is content this crate cannot establish as XHTML content,
/// and it stays silent.
const XHTML_ELEMENT_NAMES: &[&str] = &[
    "a",
    "abbr",
    "acronym",
    "address",
    "applet",
    "area",
    "b",
    "base",
    "basefont",
    "bdo",
    "big",
    "blockquote",
    "body",
    "br",
    "button",
    "caption",
    "center",
    "cite",
    "code",
    "col",
    "colgroup",
    "dd",
    "del",
    "dfn",
    "dir",
    "div",
    "dl",
    "dt",
    "em",
    "fieldset",
    "font",
    "form",
    "frame",
    "frameset",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "head",
    "hr",
    "html",
    "i",
    "iframe",
    "img",
    "input",
    "ins",
    "isindex",
    "kbd",
    "label",
    "legend",
    "li",
    "link",
    "map",
    "menu",
    "meta",
    "noframes",
    "noscript",
    "object",
    "ol",
    "optgroup",
    "option",
    "p",
    "param",
    "pre",
    "q",
    "s",
    "samp",
    "script",
    "select",
    "small",
    "span",
    "strike",
    "strong",
    "style",
    "sub",
    "sup",
    "table",
    "tbody",
    "td",
    "textarea",
    "tfoot",
    "th",
    "thead",
    "title",
    "tr",
    "tt",
    "u",
    "ul",
    "var",
];

/// The top-level child elements of `container` whose resolved namespace is not the XHTML one
/// while their name is one the XHTML vocabulary holds - the candidates rule `10801` reports for
/// `<notes>` and rule `21003` reports for the `<message>` of a Constraint. The version gate and
/// the report belong to the caller: the two rules are stated by different specifications, and
/// the check of each keeps its own (the documentation of `10801` below names the evidence).
pub(crate) fn xhtml_namespace_offenders(container: &XmlElement) -> Vec<XmlElement> {
    container
        .child_elements()
        .into_iter()
        .filter(|element| {
            element.namespace_url() != crate::constants::namespaces::URL_HTML
                && XHTML_ELEMENT_NAMES.contains(&element.tag_name().as_str())
        })
        .collect()
}

/// ### Rule 10801
/// The contents of a Notes object must be explicitly placed in the XHTML XML namespace. The rule
/// is stated by the Level 2 prose from Version 2 on (the Version 2 specification's component
/// section requires the XHTML content and the suite's documents of the shape pin it; the Version 3
/// rule file states it as a numbered rule) and by both Level 3 versions; a Level 2 Version 1
/// document states nothing the suite pins (its two documents of the rule are pass documents with
/// compliant content), and a document whose level and version the crate cannot resolve gets the
/// conservative answer (no report), as the version predicates of `src/constants/version.rs` keep.
///
/// The check reads the **top-level child elements** of `<notes>`, the same boundary rule 10401
/// keeps for `<annotation>`: an element that inherits the XHTML namespace from an ancestor is in
/// it, and only an element whose own resolved namespace is not
/// `http://www.w3.org/1999/xhtml` is a candidate. The name gate of [`XHTML_ELEMENT_NAMES`] decides
/// which candidates the rule reports (its comment carries the evidence), one report per offending
/// element - the shape the reference implementation draws (two offending elements draw two
/// reports; a notes whose content is text only or empty draws none, for text carries no namespace).
/// The report sits on the offending element.
///
/// ### The two recorded content rules: `10803` and `21005`
///
/// `validated-rules.txt` carries `10803` (the content of a Notes object must not contain an XML
/// DOCTYPE declaration) and `21005` (the same for the message of a Constraint) as `#` lines, and
/// the crate emits neither: the rules cannot be checked, and the investigation that established it
/// is a test of this module (`a_doctype_inside_notes_leaves_no_trace_in_the_tree`) and the note in
/// `/sandbox/notes/open-rules.md` §W5.
///
/// The reader of this crate (`biodivine-lib-xml-dom`, a quick-xml reader) reads a DOCTYPE
/// declaration and drops it - the parser's `Event::DocType` branch discards it without recording
/// anything - and the DOM has no node kind for a declaration at all (its `NodeKind` is element,
/// text, comment, CDATA and processing instruction). A document that parses therefore never shows
/// a DOCTYPE in its tree: the test parses a document with a DOCTYPE inside `<notes>` (and a second
/// one at the top of the document), and the notes hold exactly one element child, the content.
/// The library holds the tree and not the source text, so there is no other place a check could
/// read the declaration from, and a check cannot be written (task brief section 5: a rule that
/// turns out to be impossible is recorded, not emitted). An escaped spelling (`&lt;!DOCTYPE`) is
/// text content, not a declaration, and reporting it would be a false report on a well-formed
/// document; the reference implementation's own check reads its DOM for declaration nodes, which
/// an XML well-formedness rule keeps out of element content in the first place.
pub(crate) fn apply_rule_10801(notes: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    let Some(version) = crate::constants::version::document_level_version(notes) else {
        return;
    };
    if !matches!(
        version,
        crate::constants::version::LevelVersion::L2V2
            | crate::constants::version::LevelVersion::L2V3
            | crate::constants::version::LevelVersion::L2V4
            | crate::constants::version::LevelVersion::L2V5
            | crate::constants::version::LevelVersion::L3V1
            | crate::constants::version::LevelVersion::L3V2
    ) {
        return;
    }
    for element in xhtml_namespace_offenders(notes) {
        let message = format!(
            "The element '{}' of the <notes> is not in the XHTML XML namespace: the contents \
             of a Notes object must be explicitly placed in it.",
            element.full_name()
        );
        issues.push(SbmlIssue::new("10801", &element, message));
    }
}

/// The element names that no version of the XHTML 1.0 specification permits within a `<body>`:
/// the document-structure and metadata elements. Rule 10804 reads it beside the name table of
/// rule 10801: a top-level element of `<notes>` whose name is one of them is content that belongs
/// to the document structure, not to the body content the rule's third form permits.
///
/// The set is the one the reference implementation's behaviour pins (the oracle experiments of
/// W9.2, recorded in `/sandbox/notes/open-rules.md`): `head`, `title`, `meta`, `link`, `base`,
/// `frameset` and `frame` in the top-level position report, while `style`, `script`, `object`,
/// `iframe` and `noframes` do not - the reference implementation admits them as body content -
/// and `html`/`body` without the XHTML namespace fall to the third form, where rule 10801 owns
/// their namespace.
const NOTES_BODY_FORBIDDEN: &[&str] =
    &["base", "frame", "frameset", "head", "link", "meta", "title"];

/// ### Rule 10804
/// The XHTML content inside a Notes object can only take one of three general forms: a complete
/// XHTML document beginning with the `html` element, the `body` portion of a document, or XHTML
/// content that is permitted within a `body` element. The rule is stated by Level 2 Versions 3 to
/// 5; the Version 2 specification states no numbered rule of it, but its prose states the three
/// forms ("the content of notes in SBML can consist only of the following possibilities") and the
/// suite's Version 2 documents expect the reports, so the check runs at Version 2 too (the W9.1
/// reading of the Version 2 prose). Level 3 states no rule of this number, and its suite documents
/// carry the violating shapes without expecting a report: the check is silent there.
///
/// The check reads the **top-level child elements** of `<notes>`, the boundary rule 10801 and the
/// annotation rules read as well:
///
///  * a top-level `html` element in the XHTML namespace states the first form: the content is a
///    complete XHTML document, so no other top-level element may sit beside it, and the document
///    carries its `head` and `body` parts in that order and nothing else among its own children,
///    the `head` carrying its `title` (the suite's documents pin the missing parts and the
///    missing title; the reference implementation pins the order and the strays among the
///    children of `html`, the oracle experiments of W9.2). The names *below* the `head` and
///    `body` parts are not validated: a name the XHTML vocabulary does not hold is tolerated
///    there when the structure holds (the suite's pass documents carry one inside the `head`,
///    and the reference implementation stays silent on one inside the `body`);
///  * a top-level `body` element in the XHTML namespace states the second form: no other top-level
///    element may sit beside it;
///  * anything else states the third form: every top-level element must be XHTML content permitted
///    within a body - a name the XHTML vocabulary does not hold at all violates it whatever its
///    namespace is, and a name of the document-structure set above violates it as well. An element
///    whose name the vocabulary holds but whose namespace is not the XHTML one is rule 10801's
///    document and stays silent here (the two rules report different faults: the wrong namespace
///    of a known name, and a name or structure the form does not permit).
///
/// A `<notes>` element without top-level elements states no content, and the check is silent on
/// it: the third form permits an empty body (the reference implementation reports the empty
/// `<notes>`, and the prose's own analogy - an empty `body` inside a complete document is legal -
/// supports the silence; no suite document carries the shape either way). The report sits on the
/// `<notes>` element, one per notes element whose content takes none of the three forms.
pub(crate) fn apply_rule_10804(notes: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    use crate::constants::version::{document_level_version, LevelVersion};
    let Some(version) = document_level_version(notes) else {
        return;
    };
    if version.level() != 2 || version == LevelVersion::L2V1 {
        return;
    }
    let children = notes.child_elements();
    if children.is_empty() {
        return;
    }
    if xhtml_form_violation(&children) {
        let message = "The XHTML content of the <notes> takes none of the three general forms the \
             rule states: a complete XHTML document beginning with the html element, the body \
             portion of a document, or XHTML content that is permitted within a body element."
            .to_string();
        issues.push(SbmlIssue::new("10804", notes, message));
    }
}

/// Whether `children` - the top-level child elements of a `<notes>` or of a `<message>`
/// container - take none of the three general forms the rule text states. This is the body of
/// rule `10804`, shared with rule `21006`, which states the same three forms for the message of
/// a Constraint; the documentation of rule `10804` above carries the evidence for each form.
pub(crate) fn xhtml_form_violation(children: &[XmlElement]) -> bool {
    use crate::constants::namespaces::URL_HTML;
    let in_xhtml = |element: &XmlElement, name: &str| {
        element.tag_name() == name && element.namespace_url() == URL_HTML
    };
    if let Some(position) = children.iter().position(|it| in_xhtml(it, "html")) {
        // The first form: a complete XHTML document, alone in the notes. Its structure is the
        // one the XHTML vocabulary gives a complete document: a `head` part followed by a `body`
        // part, no element beside them, and the `head` carrying its `title` (the suite's
        // documents pin the missing parts and the missing title; the reference implementation
        // pins the order and the strays, the oracle experiments of W9.2). The content below the
        // `body` part is not validated: a name the vocabulary does not hold inside it is content
        // of the document the modeler wrote (the oracle experiments of W9.2 stay silent there).
        let html = &children[position];
        let mut seen_head = false;
        let mut seen_body = false;
        let mut structure = true;
        let mut titled = false;
        for part in html.child_elements() {
            match part.tag_name().as_str() {
                "head" => {
                    if seen_head || seen_body {
                        structure = false;
                    }
                    seen_head = true;
                    titled = part
                        .child_elements()
                        .iter()
                        .any(|it| it.tag_name() == "title");
                }
                "body" => {
                    if seen_body || !seen_head {
                        structure = false;
                    }
                    seen_body = true;
                }
                _ => structure = false,
            }
        }
        children.len() != 1 || !structure || !seen_head || !seen_body || !titled
    } else if children.iter().any(|it| in_xhtml(it, "body")) {
        // The second form: the body portion, alone in the notes.
        children.len() != 1
    } else {
        // The third form: content permitted within a body.
        // A document-structure name outside the XHTML namespace is rule 10801's report (the
        // namespace of a known name) and stays silent here, as the documentation above states.
        children.iter().any(|element| {
            let name = element.tag_name();
            (NOTES_BODY_FORBIDDEN.contains(&name.as_str()) && element.namespace_url() == URL_HTML)
                || !XHTML_ELEMENT_NAMES.contains(&name.as_str())
        })
    }
}

/// ### Rule 10403
/// Top-level elements within an Annotation object cannot use any SBML namespace, whether
/// explicitly (by declaring one of the SBML namespace URIs) or implicitly (by failing to declare
/// any namespace and inheriting the document's). The rule is stated by Level 2 Versions 2 to 5;
/// Level 3 states no rule of this number - its suite documents carry the shape without expecting
/// a report - and the check is silent there.
///
/// "Using" a namespace has the two shapes the text names: the element's own resolved namespace is
/// an SBML one (the implicit shape - an unprefixed element inheriting the document's core
/// namespace, which is how the suite's `10401-*-10403` documents read it), or one of the
/// declarations written on the element binds an SBML URI (the explicit shape - the suite's
/// `10403-fail-*` documents declare `xmlns:sbml` to an SBML URI on their top-level `rdf:RDF`
/// element without using the prefix). The package namespaces are not SBML core namespaces and
/// stay out of the set (the reference implementation admits them, the oracle experiments of W9.2);
/// the set is [`SBML_ROOT_NAMESPACES`](crate::constants::namespaces::SBML_ROOT_NAMESPACES), the
/// published core namespaces of every level and version.
///
/// A namespace declared on an element *below* the top level is nobody's business here (the rule
/// names the top-level elements), and the report sits on the offending element, one per element.
pub(crate) fn apply_rule_10403(annotation: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    use crate::constants::namespaces::SBML_ROOT_NAMESPACES;
    use crate::constants::version::{document_level_version, LevelVersion};
    let Some(version) = document_level_version(annotation) else {
        return;
    };
    if version.level() != 2 || version == LevelVersion::L2V1 {
        return;
    }
    for element in annotation.child_elements() {
        let resolved = element.namespace_url();
        let declared = element
            .element()
            .namespace_declarations()
            .into_values()
            .flatten()
            .find(|ns| SBML_ROOT_NAMESPACES.contains(&ns.uri()));
        let offending = if SBML_ROOT_NAMESPACES.contains(&resolved.as_str()) {
            Some(resolved)
        } else {
            declared.map(|ns| ns.uri().to_string())
        };
        if let Some(uri) = offending {
            let message = format!(
                "The top-level element '{}' of the <annotation> uses the SBML namespace '{}': \
                 annotation content must not use any SBML namespace, explicitly or implicitly.",
                element.full_name(),
                uri
            );
            issues.push(SbmlIssue::new("10403", &element, message));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::rules_of;
    use crate::xml::{OptionalXmlChild, XmlWrapper};

    /// ### Rule 10301
    /// All the identifiers of the model must be unique across the model, for the object classes the
    /// rule names.
    ///
    /// ### Rule 10302
    /// The identifier of a `UnitDefinition` must be unique within the model, and a `UnitDefinition`
    /// is *not* in the class list of 10301 (it has its own rule), so two unit definitions that share
    /// an identifier are a 10302 and never a 10301.
    #[test]
    fn two_unit_definitions_with_one_identifier_are_10302_and_not_10301() {
        let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model>
    <listOfUnitDefinitions>
      <unitDefinition id="u"><listOfUnits><unit kind="second"/></listOfUnits></unitDefinition>
      <unitDefinition id="u"><listOfUnits><unit kind="second"/></listOfUnits></unitDefinition>
    </listOfUnitDefinitions>
  </model>
</sbml>"#;
        let rules = rules_of(document);
        assert!(rules.contains("10302"), "expected 10302 in {rules:?}");
        assert!(
            !rules.contains("10301"),
            "10301 must not cover a UnitDefinition (rule 10302 owns it): {rules:?}"
        );
    }

    /// ### Rule 10301, the version difference
    /// The Level 3 Version 1 text of the rule names nine classes and the Version 2 text a longer
    /// list, so a conflict on a class only Version 2 names (here an `AssignmentRule`) is a 10301 in
    /// a Version 2 document and *not* a 10301 in a Version 1 one. Both documents are otherwise
    /// identical, so the version is the only difference.
    #[test]
    fn the_class_list_of_10301_follows_the_document_version() {
        let rules_of_version = |version: &str| {
            let document = format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version{version}/core" level="3" version="{version}">
  <model>
    <listOfParameters><parameter id="p" constant="true"/></listOfParameters>
    <listOfRules>
      <assignmentRule id="r" variable="p"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci>p</ci></math></assignmentRule>
      <assignmentRule id="r" variable="p"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci>p</ci></math></assignmentRule>
    </listOfRules>
  </model>
</sbml>"#
            );
            rules_of(&document)
        };
        assert!(
            rules_of_version("2").contains("10301"),
            "L3V2 10301 names AssignmentRule"
        );
        assert!(
            !rules_of_version("1").contains("10301"),
            "L3V1 10301 does not name AssignmentRule"
        );
    }

    /// Two compartments that share an identifier are a 10301: `Compartment` is one of the classes
    /// the rule names, so the report has to be there.
    #[test]
    fn two_compartments_with_one_identifier_are_10301() {
        let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model>
    <listOfCompartments>
      <compartment id="c" constant="true"/>
      <compartment id="c" constant="true"/>
    </listOfCompartments>
  </model>
</sbml>"#;
        let rules = rules_of(document);
        assert!(rules.contains("10301"), "expected 10301 in {rules:?}");
    }
    /// A `name` attribute may hold any character XML admits, and the library reports nothing for it.
    ///
    /// The regression this pins: rule `10312` tested the *escaped* spelling of the value against a
    /// pattern that forbade `&`, `'` and `"`, but the XML layer unescapes an attribute value before
    /// the library reads it, so a model named `A & B` (written `name="A &amp; B"`) was reported as a
    /// violation of a rule it cannot violate (`xs:string` admits every character sequence). The rule
    /// is disabled and has no check; these are the three shapes a real model name takes.
    #[test]
    fn a_name_that_xml_admits_is_not_reported() {
        for value in ["A &amp; B", "O&apos;Brien", "&quot;quoted&quot;", "plain"] {
            let document = format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m" name="{value}">
    <listOfCompartments>
      <compartment id="c" size="1" constant="true" units="dimensionless"/>
    </listOfCompartments>
  </model>
</sbml>"#
            );
            let rules = rules_of(&document);
            assert!(
                rules.is_empty(),
                "`name=\"{value}\"` is a legal name and must report nothing, got {rules:?}"
            );
        }
    }

    /// The three lexical checks that remain still report what they always reported.
    ///
    /// Removing the `string` check must not take the others with it: an `SId`, a `metaid` and a
    /// `UnitSId` are real syntaxes with real violations.
    #[test]
    fn the_remaining_lexical_checks_still_report() {
        let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model id="m">
    <listOfUnitDefinitions>
      <unitDefinition id="1bad">
        <listOfUnits><unit kind="litre" exponent="1" scale="0" multiplier="1"/></listOfUnits>
      </unitDefinition>
    </listOfUnitDefinitions>
    <listOfCompartments>
      <compartment id="c" size="1" constant="true" metaid="1bad" units="1bad"/>
    </listOfCompartments>
  </model>
</sbml>"#;
        let rules = rules_of(document);
        // The `id` of the unit definition and of the compartment: rule 10310.
        assert!(
            rules.contains("10310"),
            "a bad `id` reports 10310: {rules:?}"
        );
        // The `metaid` of the compartment: rule 10309.
        assert!(
            rules.contains("10309"),
            "a bad `metaid` reports 10309: {rules:?}"
        );
        // The `units` of the compartment: rule 10311 (a `UnitSId`).
        assert!(
            rules.contains("10311"),
            "bad `units` reports 10311: {rules:?}"
        );
        // And no `10312` can appear for any of them.
        assert!(!rules.contains("10312"), "10312 has no check: {rules:?}");
    }

    /// ### Rule 10801
    /// The content of a Notes object is explicitly placed in the XHTML namespace: an element whose
    /// resolved namespace is not the XHTML one reports, one report per offending element, and a
    /// notes whose content is text only, empty, or all XHTML is clean.
    #[test]
    fn the_notes_content_is_in_the_xhtml_namespace() {
        let document = |notes: &str| {
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model>
    {notes}
    <listOfCompartments><compartment id="c" size="1" constant="true" units="dimensionless"/></listOfCompartments>
    <listOfSpecies><species id="s" compartment="c" boundaryCondition="false" hasOnlySubstanceUnits="false" constant="false" initialConcentration="0"/></listOfSpecies>
  </model>
</sbml>"#
            )
        };
        // The offending element: `<p>` inherits the document's default namespace, which is not
        // the XHTML one.
        let breaking = rules_of(&document(r#"<notes><p>text</p></notes>"#));
        assert!(breaking.contains("10801"), "{breaking:?}");

        // Two offending elements draw two reports (the reference implementation's shape, one per
        // element); a prefix bound to the XHTML namespace is in it.
        let reported = crate::Sbml::read_str(&document(
            r#"<notes><p>one</p><xhtml:p xmlns:xhtml="http://www.w3.org/1999/xhtml">two</xhtml:p></notes>"#,
        ))
        .expect("the test document is well-formed XML")
        .validate()
        .expect("validation cannot be cancelled");
        assert_eq!(
            reported
                .iter()
                .filter(|issue| issue.rule() == "10801")
                .count(),
            1,
            "only the non-XHTML element reports"
        );

        // The clean counterparts: an XHTML top-level element (its descendants inherit it), text
        // only, and empty.
        for notes in [
            r#"<notes><body xmlns="http://www.w3.org/1999/xhtml"><p>hi</p></body></notes>"#,
            "<notes>just text</notes>",
            "<notes></notes>",
            // The name gate: a tag that is not an XHTML element name is not the rule's content
            // (the suite's 10804-pass documents carry exactly this shape and list no 10801).
            "<notes><invalidTag>text</invalidTag></notes>",
        ] {
            let rules = rules_of(&document(notes));
            assert!(!rules.contains("10801"), "{notes}: {rules:?}");
        }
    }

    /// The DOCTYPE investigation behind the two recorded rules `10803` and `21005`: the parser
    /// reads a DOCTYPE declaration and drops it, and the DOM has no node kind for one, so a
    /// document that parses never shows a DOCTYPE in its tree and neither rule can be checked.
    /// This test pins that finding; the rules stay recorded (`#10803`, `#21005` in
    /// `validated-rules.txt`, the reason in the module documentation of `crate::core::validation`).
    #[test]
    fn a_doctype_inside_notes_leaves_no_trace_in_the_tree() {
        let source = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE sbml SYSTEM "something.dtd">
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model>
    <notes>
      <!DOCTYPE html PUBLIC "-//W3C//DTD XHTML 1.0 Strict//EN" "x.dtd">
      <body xmlns="http://www.w3.org/1999/xhtml"><p>hi</p></body>
    </notes>
    <listOfCompartments><compartment id="c" size="1" constant="true" units="dimensionless"/></listOfCompartments>
    <listOfSpecies><species id="s" compartment="c" boundaryCondition="false" hasOnlySubstanceUnits="false" constant="false" initialConcentration="0"/></listOfSpecies>
  </model>
</sbml>"#;
        let document = crate::Sbml::read_str(source)
            .expect("a DOCTYPE inside notes parses: the reader drops it");
        // The notes hold exactly one element child, the XHTML body: the DOCTYPE left no node.
        let notes = document
            .model()
            .get()
            .expect("the model is there")
            .xml_element()
            .core_child("notes")
            .expect("the notes element is there");
        let children = notes.child_elements();
        assert_eq!(children.len(), 1, "the DOCTYPE left no element behind");
        assert_eq!(children[0].tag_name(), "body");
    }
}

/// The Level 2 documents of the annotation-namespace rule (10403) and the notes-form rule
/// (10804): both are stated by Level 2 only, from Version 2 on (the Version 2 prose states the
/// three notes forms; the Version 1 prose states no form requirement, and no suite document of
/// either rule carries Version 1).
#[cfg(test)]
mod annotation_and_notes_tests {
    use crate::Sbml;

    /// The specification rules `document` reports, without the library's own diagnostics (the
    /// Level 2 documents carry the `partially-checked-level` lint).
    fn spec_rules(document: &str) -> Vec<String> {
        let sbml = Sbml::read_str(document).expect("the test document is well-formed XML");
        sbml.validate()
            .expect("validation runs")
            .iter()
            .map(|issue| issue.rule().to_string())
            .filter(|id| {
                crate::validation::RuleSet::CORE
                    .get(id)
                    .map(|rule| rule.kind != crate::validation::RuleKind::LibraryLint)
                    .unwrap_or(true)
            })
            .collect()
    }

    /// A Level 2 document of the given version whose model body is `body`.
    fn l2(version: &str, body: &str) -> String {
        let namespace = if version == "1" {
            "http://www.sbml.org/sbml/level2".to_string()
        } else {
            format!("http://www.sbml.org/sbml/level2/version{version}")
        };
        format!(
            r#"<sbml xmlns="{namespace}" level="2" version="{version}"><model>{body}</model></sbml>"#
        )
    }

    const RDF: &str = r#"xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#""#;

    /// Rule 10403: a top-level element of the annotation must not use an SBML namespace, whether
    /// by declaring one or by inheriting the document's.
    #[test]
    fn the_annotation_must_not_use_an_sbml_namespace() {
        for version in ["2", "3", "4", "5"] {
            // The explicit shape (the suite's `10403-fail-*` documents): the prefix is declared
            // to an SBML URI on the top-level element, used or not.
            let explicit = l2(
                version,
                &format!(
                    "<annotation><rdf:RDF {RDF} xmlns:sbml=\"http://www.sbml.org/sbml/level2\">\
                       <rdf:Description rdf:about=\"#x\"/></rdf:RDF></annotation>"
                ),
            );
            assert_eq!(
                spec_rules(&explicit),
                vec!["10403".to_string()],
                "L2V{version}: the explicit declaration reports only 10403"
            );
            // The implicit shape (the suite's `10401-*-10403` documents): an unprefixed element
            // inherits the document's core namespace - and rule 10401 reports the undeclared
            // namespace beside it, as the suite's documents state.
            let implicit = l2(version, "<annotation><cytoplasm/></annotation>");
            let rules = spec_rules(&implicit);
            assert!(
                rules.contains(&"10403".to_string()) && rules.contains(&"10401".to_string()),
                "L2V{version}: the inherited namespace reports 10403 beside 10401: {rules:?}"
            );
            // A package namespace is not an SBML core namespace: silent.
            let package = l2(
                version,
                &format!(
                    "<annotation><rdf:RDF {RDF} xmlns:sbml=\"http://www.sbml.org/sbml/level3/version1/fbc/version2\"/></annotation>"
                ),
            );
            let rules = spec_rules(&package);
            assert!(
                !rules.contains(&"10403".to_string()),
                "L2V{version}: a package namespace is not the rule's: {rules:?}"
            );
            // A non-SBML annotation is silent.
            let passing = l2(
                version,
                &format!(
                    "<annotation><rdf:RDF {RDF}><rdf:Description rdf:about=\"#x\"/></rdf:RDF></annotation>"
                ),
            );
            assert_eq!(
                spec_rules(&passing),
                Vec::<String>::new(),
                "L2V{version}: a non-SBML annotation is silent"
            );
        }
        // Version 1 and Level 3: silent (the rule is stated from Version 2 on, and Level 3 states
        // no rule of this number).
        let version_1 = l2(
            "1",
            &format!(
                "<annotation><rdf:RDF {RDF} xmlns:sbml=\"http://www.sbml.org/sbml/level2\"/></annotation>"
            ),
        );
        let rules = spec_rules(&version_1);
        assert!(
            !rules.contains(&"10403".to_string()),
            "L2V1: the rule is stated from Version 2 on: {rules:?}"
        );
        let level_3 = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1">
  <model>
    <annotation><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#" xmlns:sbml="http://www.sbml.org/sbml/level2/version3"><rdf:Description/></rdf:RDF></annotation>
  </model>
</sbml>"#;
        let rules = spec_rules(level_3);
        assert!(
            !rules.contains(&"10403".to_string()),
            "Level 3 states no 10403 (the suite's pass document carries the shape): {rules:?}"
        );
    }

    /// Rule 10804: the general form of the XHTML content of a notes element.
    #[test]
    fn the_notes_content_must_take_one_of_the_three_forms() {
        let xhtml = "http://www.w3.org/1999/xhtml";
        for version in ["2", "3", "4", "5"] {
            // Form 1, broken: a complete document needs its head and body in that order, the
            // head its title, no element beside the two parts among the children of html, and
            // no element beside the html element in the notes.
            for body in [
                format!(
                    r#"<html xmlns="{xhtml}"><center xmlns="{xhtml}"/><p xmlns="{xhtml}"/></html>"#
                ),
                format!(r#"<html xmlns="{xhtml}"><head/><body xmlns="{xhtml}"/></html>"#),
                format!(
                    r#"<html xmlns="{xhtml}"><head><title/></head><body xmlns="{xhtml}"/><p xmlns="{xhtml}"/></html>"#
                ),
                format!(r#"<html xmlns="{xhtml}"><head><title/></head><body/><p>x</p></html>"#),
                format!(
                    r#"<html xmlns="{xhtml}"><body><p>x</p></body><head><title/></head></html>"#
                ),
                format!(
                    r#"<html xmlns="{xhtml}"><head><title/></head><head><title/></head><body/></html>"#
                ),
            ] {
                let breaking = l2(version, &format!("<notes>{body}</notes>"));
                assert_eq!(
                    spec_rules(&breaking),
                    vec!["10804".to_string()],
                    "L2V{version}: the broken form 1 reports only 10804: {body}"
                );
            }
            // The suite's first failing shape: an XHTML element beside a name the vocabulary does
            // not hold.
            let suite_shape = l2(
                version,
                &format!(r#"<notes><center xmlns="{xhtml}"/><invalidTag>x</invalidTag></notes>"#),
            );
            assert_eq!(
                spec_rules(&suite_shape),
                vec!["10804".to_string()],
                "L2V{version}: the suite's shape reports only 10804"
            );
            // A name the vocabulary does not hold, in the XHTML namespace: the same report.
            let unknown_xhtml = l2(version, &format!(r#"<notes><zz xmlns="{xhtml}"/></notes>"#));
            assert_eq!(
                spec_rules(&unknown_xhtml),
                vec!["10804".to_string()],
                "L2V{version}: an unknown XHTML-namespace name reports only 10804"
            );
            // A document-structure element in the top-level position.
            let structure = l2(
                version,
                &format!(r#"<notes><title xmlns="{xhtml}">t</title></notes>"#),
            );
            assert_eq!(
                spec_rules(&structure),
                vec!["10804".to_string()],
                "L2V{version}: a top-level title reports only 10804"
            );
            // The same name outside the XHTML namespace: the namespace is rule 10801's report,
            // and this rule stays silent on it.
            let bare_structure = l2(version, "<notes><title>t</title></notes>");
            let rules = spec_rules(&bare_structure);
            assert!(
                rules.contains(&"10801".to_string()) && !rules.contains(&"10804".to_string()),
                "L2V{version}: a bare title is 10801's alone: {rules:?}"
            );
            // The three forms, whole: silent.
            for content in [
                format!(
                    r#"<html xmlns="{xhtml}"><head><title/></head><body><center><h2>t</h2></center><p>x</p></body></html>"#
                ),
                format!(r#"<p xmlns="{xhtml}"/><h2 xmlns="{xhtml}">t</h2>"#),
                format!(
                    r#"<html xmlns="{xhtml}"><head><other xmlns="{xhtml}"/><title/></head><body><h2>t</h2></body></html>"#
                ),
                format!(r#"<body xmlns="{xhtml}"><p>x</p></body>"#),
                format!(r#"<html xmlns="{xhtml}"><head><title/></head><body/></html>"#),
                format!(
                    r#"<html xmlns="{xhtml}"><head><meta/><title/></head><body><p>x</p></body></html>"#
                ),
                format!(
                    r#"<html xmlns="{xhtml}"><head><title/></head><body><p>x</p><invalidTag/></body></html>"#
                ),
            ] {
                let passing = l2(version, &format!("<notes>{content}</notes>"));
                assert_eq!(
                    spec_rules(&passing),
                    Vec::<String>::new(),
                    "L2V{version}: a form the rule permits is silent: {content}"
                );
            }
            // A name the vocabulary holds but the namespace does not: rule 10801's document, not
            // this rule's.
            let wrong_namespace = l2(version, r#"<notes><p>x</p></notes>"#);
            let rules = spec_rules(&wrong_namespace);
            assert!(
                !rules.contains(&"10804".to_string()),
                "L2V{version}: the wrong namespace is 10801's: {rules:?}"
            );
            // Content below the top level is not this rule's: silent.
            let nested = l2(
                version,
                &format!(r#"<notes><div xmlns="{xhtml}"><invalidTag>x</invalidTag></div></notes>"#),
            );
            assert_eq!(
                spec_rules(&nested),
                Vec::<String>::new(),
                "L2V{version}: nested content is not the rule's"
            );
            // An empty notes element states no content: silent (the module documentation records
            // the reading).
            let empty = l2(version, "<notes></notes>");
            assert_eq!(
                spec_rules(&empty),
                Vec::<String>::new(),
                "L2V{version}: an empty notes element is silent"
            );
        }
        // Version 1: silent (its prose states no form requirement, and no document of it exists).
        let version_1 = l2("1", r#"<notes><invalidTag>x</invalidTag></notes>"#);
        let rules = spec_rules(&version_1);
        assert!(
            !rules.contains(&"10804".to_string()),
            "L2V1: the rule is stated from Version 2 on: {rules:?}"
        );
        // Level 3: silent (no rule of this number; the suite's pass documents carry the shapes).
        let level_3 = r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1">
  <model>
    <notes><center xmlns="http://www.w3.org/1999/xhtml"/><invalidTag>x</invalidTag></notes>
  </model>
</sbml>"#;
        let rules = spec_rules(level_3);
        assert!(
            !rules.contains(&"10804".to_string()),
            "Level 3 states no 10804: {rules:?}"
        );
    }
}
