//! Identifier syntax and use: is a value a well-formed identifier of its type, and is an
//! identifier already taken in a model?
//!
//! An editor asks both questions before it writes a value. The syntax questions are answered
//! here from the same patterns the validator checks `id`, `units`, `metaid` and `sboTerm`
//! attributes against, and the taken questions from the same walk and the same identifier-space
//! classification [`rename_sid`](super::rename_sid) uses to refuse a taken name, so a value this
//! module calls free is a value a rename to it would accept (subject to the rename's own
//! formula-capture check, which is about the formulas, not about the identifier set).
//!
//! # The identifier spaces
//!
//! The `id` attributes of a model do not all live in one namespace, and the taken checks keep
//! them apart exactly as the rename does:
//!
//!  * the **`SId` space** (rule `10301`): every `id` of the model's own elements, in any
//!    namespace, except the two kinds below. That includes the package identifiers written
//!    in a package namespace — `fbc:id`, `layout:id`, `groups:id`, `qual:id`, `comp:id` and
//!    any other package's `package:id` declaring an object of the model — because it is the
//!    attribute's local name `id` that puts a value in the `SId` namespace, whatever prefix
//!    writes it;
//!  * the **unit space** (rules `10302` and `10311`): the `id` of a `<unitDefinition>`. A
//!    species and a unit definition may share a value, so a unit identifier does not make an
//!    `SId` taken and an `SId` does not make a unit identifier taken. A predefined unit name
//!    (a [`BaseUnit`]) is taken in the unit space without any unit
//!    definition declaring it (rule `20401`);
//!  * a space of its own: a local parameter (scoped to its kinetic law) and a `comp` port
//!    declare nothing in either model-wide space, so their identifiers are taken in neither.
//!
//! The scope is the model the caller passes: a `<comp:modelDefinition>` reached through its
//! [`Model`] view has an `SId` namespace of its own, and an identifier
//! taken there is free in the document's `<model>` and vice versa. The content of `notes` and
//! `annotation` is never read: it is XML of another vocabulary, not model objects.
//!
//! A `metaid` is the exception to the model scope: it is unique in the whole document (rule
//! `10307`), so [`is_metaid_free`] reads every `metaid` of the document the model belongs to,
//! model definitions included, the way [`rename_metaid`](super::rename_metaid) does.
//!
//! The taken sets themselves are built once by the shared helpers `taken_in` and
//! `taken_metaids`, which the free checks, the suggestions and both renames all read: a
//! suggestion computes its set before the candidate loop instead of walking the document
//! per candidate, and "free" and "a rename would accept it" agree by construction, because
//! both ask the same set.
//!
//! # Syntax is checked first
//!
//! A value that is not syntactically valid for its type is never free: there is no sense in
//! reporting a malformed name as available, and an editor that gates on the free check alone
//! then cannot write a value the validator would reject. The syntax predicates below are the
//! same checks, so a caller that wants the two answers separately calls both.

use std::collections::BTreeSet;

use crate::constants::namespaces::is_core_namespace;
use crate::core::reference::has_own_identifier_space;
use crate::core::validation::{
    matches_sboterm_pattern, matches_sid_pattern, matches_unit_sid_pattern, matches_xml_id_pattern,
};
use crate::core::{BaseUnit, Model, SId};
use crate::references::scan::{is_local_parameter, walk_document};
use crate::xml::XmlElement;

/// Whether `value` conforms to the **SId** syntax (Section 3.1.7): a letter or an underscore,
/// followed by letters, digits and underscores.
///
/// This is the syntax of the `id` attribute of an SBML object and of every `SIdRef` reference.
/// It is the check [`SId::try_from`](crate::core::SId::try_from) applies, and the one rule
/// `10301` reports; an empty value is not an `SId`.
///
/// # Example
///
/// ```rust
/// use biodivine_lib_sbml::references::is_sid;
///
/// assert!(is_sid("species_7"));
/// assert!(is_sid("_private"));
/// assert!(!is_sid("7species"));
/// assert!(!is_sid("has space"));
/// assert!(!is_sid(""));
/// ```
pub fn is_sid(value: &str) -> bool {
    matches_sid_pattern(Some(value))
}

/// Whether `value` conforms to the **UnitSId** syntax: the same syntax as [`is_sid`], for the
/// identifier space of unit definitions.
///
/// The syntax is identical; the *namespace* is not. A value that is a valid `UnitSId` may still
/// be taken as an `SId`, and a valid `SId` may be taken as a `UnitSId` — see
/// [`is_unit_sid_free`] for the space the taken check reads.
///
/// # Example
///
/// ```rust
/// use biodivine_lib_sbml::references::is_unit_sid;
///
/// assert!(is_unit_sid("per_second"));
/// assert!(!is_unit_sid("1per_second"));
/// ```
pub fn is_unit_sid(value: &str) -> bool {
    matches_unit_sid_pattern(Some(value))
}

/// Whether `value` conforms to the **ID** syntax of XML 1.0: the type of a `metaid` attribute.
///
/// An `ID` starts with a letter, `_` or `:`, and continues with letters, digits, `.`, `-`, `_`,
/// `:`, combining characters and extenders. It is a wider syntax than [`is_sid`]: a hyphen or
/// a colon is a valid `metaid` and never a valid `SId`. This is the check
/// [`MetaId::try_from`](crate::core::MetaId::try_from) applies, and the one rule `10307`
/// reports.
///
/// # Example
///
/// ```rust
/// use biodivine_lib_sbml::references::is_xml_id;
///
/// assert!(is_xml_id("meta-1"));
/// assert!(is_xml_id("_meta"));
/// assert!(!is_xml_id("1meta"));
/// assert!(!is_xml_id("has space"));
/// ```
pub fn is_xml_id(value: &str) -> bool {
    matches_xml_id_pattern(Some(value))
}

/// Whether `value` conforms to the **SBO term** syntax: `SBO:` followed by exactly seven
/// digits.
///
/// Syntax only: a value can be well-formed and name no term of the ontology. Use
/// [`is_known_sbo_term`] for the stronger question of whether the bundled ontology holds it.
///
/// # Example
///
/// ```rust
/// use biodivine_lib_sbml::references::is_sbo_term;
///
/// assert!(is_sbo_term("SBO:0000241"));
/// assert!(!is_sbo_term("SBO:241"));
/// assert!(!is_sbo_term("sbo:0000241"));
/// ```
pub fn is_sbo_term(value: &str) -> bool {
    matches_sboterm_pattern(Some(value))
}

/// Whether `value` is a syntactically valid SBO term that the bundled Systems Biology Ontology
/// table holds.
///
/// The table is the one the crate's consistency checks read, generated from the ontology of
/// 28 August 2021 (`src/constants/sbo.rs` states its source and hash). A term added to the
/// ontology after that snapshot is syntactically valid and not known here, so this predicate
/// answers `false` for it while [`is_sbo_term`] answers `true`: an editor that must accept
/// newer terms gates on syntax, and one that offers ontology completion gates on this.
///
/// # Example
///
/// ```rust
/// use biodivine_lib_sbml::references::{is_known_sbo_term, is_sbo_term};
///
/// assert!(is_known_sbo_term("SBO:0000241"));
/// // Well-formed, but no term of that number exists in the bundled table.
/// assert!(is_sbo_term("SBO:9999999"));
/// assert!(!is_known_sbo_term("SBO:9999999"));
/// assert!(!is_known_sbo_term("not-a-term"));
/// ```
pub fn is_known_sbo_term(value: &str) -> bool {
    is_sbo_term(value) && crate::constants::sbo::sbo_term(value).is_some()
}

/// Whether `sid` is free in `model`: syntactically valid, and not the `id` of any object of
/// the `SId` space of the model the caller passes.
///
/// The scope is the model itself — a `<comp:modelDefinition>` passed through its `Model` view
/// has a namespace of its own — and the space is the rename's `SId` space: unit definitions,
/// local parameters and `comp` ports do not make a value taken here. The model's own `id`
/// counts, since a rename of the model itself would find it. A syntactically invalid value is
/// never free.
///
/// # Example
///
/// ```rust
/// use biodivine_lib_sbml::references::is_sid_free;
/// use biodivine_lib_sbml::xml::OptionalXmlChild;
/// use biodivine_lib_sbml::Sbml;
///
/// let document = Sbml::read_str(r#"
/// <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
///   <model id="m">
///     <listOfCompartments>
///       <compartment id="c" constant="true"/>
///     </listOfCompartments>
///   </model>
/// </sbml>"#)?;
/// let model = document.model().get().expect("a model");
/// assert!(!is_sid_free(&model, "c"));
/// assert!(is_sid_free(&model, "cytosol"));
/// assert!(!is_sid_free(&model, "1bad"));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn is_sid_free(model: &Model, sid: &str) -> bool {
    is_sid(sid) && !taken_in(model, Space::SId).contains(sid)
}

/// Whether `unit_sid` is free in `model`: syntactically valid, not a predefined unit name,
/// and not the `id` of any `<unitDefinition>` of the model.
///
/// A value taken in the `SId` space is free here and vice versa: the two spaces are separate.
/// A predefined unit name (`second`, `litre`, ...) is taken without a declaration, as
/// [`rename_sid`](super::rename_sid) refuses a rename of a unit definition to one.
///
/// # Example
///
/// ```rust
/// use biodivine_lib_sbml::references::is_unit_sid_free;
/// use biodivine_lib_sbml::xml::OptionalXmlChild;
/// use biodivine_lib_sbml::Sbml;
///
/// let document = Sbml::read_str(r#"
/// <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
///   <model id="m">
///     <listOfUnitDefinitions>
///       <unitDefinition id="per_second"/>
///     </listOfUnitDefinitions>
///   </model>
/// </sbml>"#)?;
/// let model = document.model().get().expect("a model");
/// assert!(!is_unit_sid_free(&model, "per_second"));
/// assert!(!is_unit_sid_free(&model, "second"), "a predefined unit is reserved");
/// assert!(is_unit_sid_free(&model, "per_minute"));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn is_unit_sid_free(model: &Model, unit_sid: &str) -> bool {
    is_unit_sid(unit_sid)
        && BaseUnit::try_from(unit_sid).is_err()
        && !taken_in(model, Space::Unit).contains(unit_sid)
}

/// Whether `metaid` is free in the document `model` belongs to: syntactically valid, and not
/// the `metaid` of any element of the document.
///
/// A `metaid` is unique document-wide, so the check reads every model definition as well as
/// the `<model>`, unlike the `SId` checks. The model argument is only the anchor that reaches
/// the document, as in [`rename_metaid`](super::rename_metaid).
///
/// # Example
///
/// ```rust
/// use biodivine_lib_sbml::references::is_metaid_free;
/// use biodivine_lib_sbml::xml::OptionalXmlChild;
/// use biodivine_lib_sbml::Sbml;
///
/// let document = Sbml::read_str(r#"
/// <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2" metaid="root">
///   <model id="m"/>
/// </sbml>"#)?;
/// let model = document.model().get().expect("a model");
/// assert!(!is_metaid_free(&model, "root"));
/// assert!(is_metaid_free(&model, "fresh-meta"));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn is_metaid_free(model: &Model, metaid: &str) -> bool {
    is_xml_id(metaid) && !taken_metaids(model).contains(metaid)
}

/// Proposes a free `SId` derived from `base`, for duplicating an object: the base itself when
/// it is already a valid and free `SId`, otherwise the first free name of the sequence
/// `base_2`, `base_3`, ...
///
/// A base that is not a valid `SId` is sanitised first: every character that is not a letter,
/// a digit or an underscore becomes an underscore, a leading digit gains a leading underscore,
/// and an empty base becomes `id`. The result is always syntactically valid and free in
/// `model` at the time of the call, so it can be written as an `id` without a further check.
///
/// # Example
///
/// ```rust
/// use biodivine_lib_sbml::references::{is_sid_free, suggest_free_sid};
/// use biodivine_lib_sbml::xml::OptionalXmlChild;
/// use biodivine_lib_sbml::Sbml;
///
/// let document = Sbml::read_str(r#"
/// <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
///   <model id="m">
///     <listOfCompartments>
///       <compartment id="c" constant="true"/>
///       <compartment id="c_2" constant="true"/>
///     </listOfCompartments>
///   </model>
/// </sbml>"#)?;
/// let model = document.model().get().expect("a model");
/// assert_eq!(suggest_free_sid(&model, "c").as_str(), "c_3");
/// assert_eq!(suggest_free_sid(&model, "new compartment").as_str(), "new_compartment");
/// assert!(is_sid_free(&model, suggest_free_sid(&model, "c").as_str()));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn suggest_free_sid(model: &Model, base: &str) -> SId {
    suggest_free(model, base, Space::SId)
}

/// Proposes a free unit identifier derived from `base`, in the unit space of `model`: the
/// same sequence as [`suggest_free_sid`], checked against the `<unitDefinition>` identifiers
/// and the predefined unit names instead of the `SId` space.
///
/// # Example
///
/// ```rust
/// use biodivine_lib_sbml::references::suggest_free_unit_sid;
/// use biodivine_lib_sbml::xml::OptionalXmlChild;
/// use biodivine_lib_sbml::Sbml;
///
/// let document = Sbml::read_str(r#"
/// <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
///   <model id="m">
///     <listOfUnitDefinitions>
///       <unitDefinition id="per_second"/>
///     </listOfUnitDefinitions>
///   </model>
/// </sbml>"#)?;
/// let model = document.model().get().expect("a model");
/// assert_eq!(suggest_free_unit_sid(&model, "per_second").as_str(), "per_second_2");
/// assert_eq!(suggest_free_unit_sid(&model, "second").as_str(), "second_2");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn suggest_free_unit_sid(model: &Model, base: &str) -> SId {
    suggest_free(model, base, Space::Unit)
}

/// The first free name of the sequence `base`, `base_2`, `base_3`, ... in `space`, with `base`
/// sanitised to the `SId` syntax first. The taken set of a model is finite, so the sequence
/// always reaches a free name.
fn suggest_free(model: &Model, base: &str, space: Space) -> SId {
    let base = sanitise_sid(base);
    // The taken set is built once, before the candidate loop: a suggestion for a name taken
    // a thousand times over would otherwise walk the document a thousand times.
    let taken = taken_in(model, space);
    let is_free = |candidate: &str| {
        let syntax = match space {
            Space::SId => is_sid(candidate),
            Space::Unit => is_unit_sid(candidate) && BaseUnit::try_from(candidate).is_err(),
            // A suggestion is only ever made in a model-wide space.
            Space::Own => unreachable!("no suggestion is made in a space of its own"),
        };
        syntax && !taken.contains(candidate)
    };
    if is_free(&base) {
        return SId::try_from(base.as_str())
            .expect("the sanitised base passed the syntax check of the free predicate");
    }
    let mut suffix = 2;
    loop {
        let candidate = format!("{base}_{suffix}");
        if is_free(&candidate) {
            return SId::try_from(candidate.as_str())
                .expect("the suffixed candidate passed the syntax check of the free predicate");
        }
        suffix += 1;
    }
}

/// The values of every attribute with the local name `local` on `element`, whatever
/// namespace the attribute is written in (every such attribute, not just the first: an
/// element carrying both a core `id` and a package `id` declares both values).
fn attribute_values(element: &XmlElement, local: &str) -> Vec<String> {
    element
        .attributes()
        .into_iter()
        .filter(|(name, _)| name.local_name_str() == local)
        .map(|(_, text)| text.as_str().to_string())
        .collect()
}

/// The identifiers taken in `space` of `model`: the values of the `id` attributes of the
/// model's own elements whose identifier space is `space`.
///
/// The one taken-set builder the free checks, the suggestions and
/// [`rename_sid`](super::rename_sid) share, so "free" and "a rename would accept it" agree
/// by construction. The walk is the rename's, so a nested model definition's identifiers
/// never count for the enclosing model. (A predefined unit name is not in the unit set: it
/// is reserved without a declaration, and the unit checks and the rename state that
/// separately.)
pub(crate) fn taken_in(model: &Model, space: Space) -> BTreeSet<String> {
    walk_document(model)
        .iter()
        .filter(|walked| walked.in_model && identifier_space(&walked.element) == space)
        .flat_map(|walked| attribute_values(&walked.element, "id"))
        .collect()
}

/// The `metaid` values taken in the document `model` belongs to: every `metaid` of every
/// element of the document, model definitions included.
///
/// The one taken-set builder [`is_metaid_free`] and
/// [`rename_metaid`](super::rename_metaid) share, for the same reason [`taken_in`] is
/// shared: a `metaid` is unique document-wide, so the set is document-wide too.
pub(crate) fn taken_metaids(model: &Model) -> BTreeSet<String> {
    walk_document(model)
        .iter()
        .flat_map(|walked| attribute_values(&walked.element, "metaid"))
        .collect()
}

/// The identifier space an element's `id` belongs to, for the taken checks and the rename.
///
/// Shared by [`is_sid_free`] and [`rename_sid`](super::rename_sid): the classification is one
/// decision, and the two answers have to agree on it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Space {
    /// The model's `SId` namespace (rule `10301`).
    SId,
    /// The unit identifiers of the unit definitions (rules `10302`, `10311`).
    Unit,
    /// A space of its own: a local parameter's kinetic law, a `comp` port's port space.
    Own,
}

/// The space the `id` of `element` declares an identifier in.
pub(crate) fn identifier_space(element: &XmlElement) -> Space {
    let is_unit_definition =
        element.tag_name() == "unitDefinition" && is_core_namespace(&element.namespace_url());
    if is_unit_definition {
        Space::Unit
    } else if is_local_parameter(element) || has_own_identifier_space(element) {
        Space::Own
    } else {
        Space::SId
    }
}

/// The `SId` syntax form of `base`: non `SId` characters become underscores, a leading digit
/// gains a leading underscore, and an empty base becomes `id`.
fn sanitise_sid(base: &str) -> String {
    let mut sanitised: String = base
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '_' {
                character
            } else {
                '_'
            }
        })
        .collect();
    if sanitised.is_empty() {
        sanitised = "id".to_string();
    } else if sanitised
        .chars()
        .next()
        .is_some_and(|character| character.is_ascii_digit())
    {
        sanitised.insert(0, '_');
    }
    sanitised
}
