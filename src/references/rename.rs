//! The rename: change a declaration and every reference to it in one call.
//!
//! [`rename_sid`] renames an `SId` (or, when the declaration is the `id` of a
//! [`UnitDefinition`](crate::core::UnitDefinition), a unit identifier) and
//! [`rename_metaid`] renames a `metaid`. Both take the model, collect every site first, check
//! everything that can be checked before anything is written, and only then write: a rename that
//! fails - an invalid new value, a new value that is already taken, an old value the model does
//! not declare - leaves the document byte-for-byte unchanged, because nothing was written yet.
//! The write itself cannot fail: every attribute name it writes is an attribute the document
//! already carries, and every value it writes has passed the identifier type's own syntax check.
//!
//! # What a rename touches
//!
//! For an `SId` rename, within the model it is given (the model's own elements, not the other
//! models of the document: a `<comp:modelDefinition>` has an `SId` namespace of its own, and a
//! rename *of* a model definition's object is a call on that definition):
//!
//!  * the **declaration**: every `id` attribute of the model's elements (any namespace, the
//!    model-wide `SId` space of rule `10301` and the package identifier rules that extend it)
//!    whose value is the old identifier. A well-formed model has one; a broken one that repeats
//!    the value renames every spelling, which is the only reading that leaves the document
//!    consistent. The objects with an identifier space of their own are not declarations of an
//!    `SId`: a local parameter (scoped to its kinetic law), a `comp` port, and a unit definition,
//!    whose identifier is in the unit space below;
//!  * the **reference attributes**: the rows of the [table](super::table) of kind `SId` whose
//!    value is the old identifier and whose `rewritten` flag is `true`;
//!  * the **formulas**: the text of every MathML `ci` element whose trimmed text is the old
//!    identifier, except where a nearer declaration shadows the model's object - a `ci` inside a
//!    `lambda` that binds the name, and a `ci` inside a kinetic law that declares a local
//!    parameter of that name, which name the bound variable and the local parameter. The `ci`
//!    elements of a formula the infix text layer flags as not losslessly editable are rewritten
//!    like any other: the flag is about the *text form* of a formula, not about the identity of
//!    what it names, and rewriting the text of a `ci` cannot lose MathML structure. The
//!    surrounding whitespace of the `ci` text is preserved;
//!  * the rows whose `rewritten` flag is `false` - the `comp` package's chain references, wherever
//!    in the document they sit - are **listed but not written**, and they come back in the result
//!    with `rewritten: false`: their values resolve in the namespace of a referenced *submodel*,
//!    and whether that submodel is the renamed model is the composition's to decide, so rewriting
//!    them would be a guess. This is the version 1 scope the module page of [`super`] states.
//!
//! The **unit space** is renamed when no object of the `SId` space has the old identifier and a
//! unit definition does: its declaration and the unit-identifier rows of the table (rules `10302`
//! and `10311` keep the two spaces apart, so a species and a unit definition may share a value,
//! and the `SId` object is the one a rename of the shared value renames).
//!
//! A rename to a **predefined unit** name is refused in the unit space (rule `20401`); a rename
//! is refused when the new value is already the identifier of another object in the same space
//! of the model, and - in the `SId` space - when a rewritten `ci` would be captured by a
//! `lambda` or a local parameter that already declares the new name.
//!
//! For a `metaid` rename, over the whole document (a `metaid` is unique in the document, rule
//! `10307`, the `<sbml>` root and every model definition included): the declaration (every
//! `metaid` attribute whose value is the old value) and the `metaidRef` attributes of the table
//! whose `rewritten` flag is `true` (the layout glyphs, the groups member, the dyn element); the
//! `comp` chain references are listed and not written, as above. The "already taken" check reads
//! every `metaid` of the document.
//!
//! # The result
//!
//! Both functions return the list of sites the rename acted on: the declarations first (kind
//! [`RenameSiteKind::Declaration`]), then the reference sites in document order - the rewritten
//! ones and the listed-but-not-rewritten `comp` chain references, each carrying its `rewritten`
//! flag. Renaming an identifier to itself is a no-op that returns an empty list.

use std::collections::BTreeSet;
use std::fmt;

use biodivine_lib_xml_dom::QualifiedName;

use crate::constants::namespaces::is_core_namespace;
use crate::core::reference::has_own_identifier_space;
use crate::core::{BaseUnit, MetaId, Model, SId};
use crate::references::scan::{
    collect, is_local_parameter, is_shadowed, walk_document, Scope, Walked,
};
use crate::references::table::ReferenceKind;
use crate::xml::XmlElement;

/// What one site of a rename is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenameSiteKind {
    /// The declaration: an `id` attribute (or a `metaid` attribute, for
    /// [`rename_metaid`]) whose value was the old identifier.
    Declaration,
    /// A reference attribute of the [table](super::table).
    Attribute,
    /// The text of a MathML `ci` element.
    MathIdentifier,
}

/// One site a rename acted on, or listed.
///
/// The sites come from [`rename_sid`] and [`rename_metaid`] in document order. A site with
/// `rewritten: true` was written; a site with `rewritten: false` is one the rename *listed*: a
/// `comp` chain reference whose value resolves in the namespace of a submodel, which the version
/// 1 rename does not rewrite (the module page of [`super`] states the limitation).
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct RenameSite {
    /// The element that carries the site.
    pub element: XmlElement,
    /// The local name of the attribute the site is, or `None` for a `ci` text site.
    pub attribute: Option<String>,
    /// The namespace URL the attribute is written in, or `None` when the site is a `ci` text site
    /// or the attribute is in no namespace (every core attribute). This is the same reading as
    /// [`ReferenceSite::namespace`](super::scan::ReferenceSite::namespace): a `comp:idRef` site
    /// says the `comp` namespace URL, not just `idRef`, so two same-named attributes in different
    /// namespaces stay apart.
    pub namespace: Option<String>,
    /// What the site is.
    pub kind: RenameSiteKind,
    /// The identifier the site held before the rename.
    pub old: String,
    /// The identifier the site holds after the rename (equal to `old` for a site the rename
    /// listed but did not rewrite).
    pub new: String,
    /// Whether the rename wrote the site.
    pub rewritten: bool,
}

/// Why a rename was refused.
///
/// Every variant leaves the document unchanged: the rename functions check before they write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenameError {
    /// The new value is not a valid identifier: the message is the syntax error of the
    /// identifier type (`SId` for [`rename_sid`], `MetaId` for [`rename_metaid`]).
    InvalidNewId {
        /// The value that was refused.
        value: String,
        /// The message of the identifier type's own syntax check.
        message: String,
    },
    /// The new value is already taken: it is the `id` of another object of the model (or, for a
    /// unit identifier, the `id` of another unit definition or the name of a predefined unit), or
    /// a `lambda` or a local parameter around one of the formulas the rename would rewrite
    /// already declares it, so the rewritten `ci` would name that declaration instead.
    AlreadyTaken {
        /// The value that was refused.
        value: String,
    },
    /// The model declares no object with the old identifier: there is nothing to rename. The
    /// reference sites that spell the value are left alone - renaming references without a
    /// declaration would paper over a broken document instead of repairing it.
    Unknown {
        /// The value that names no declaration.
        value: String,
    },
}

impl fmt::Display for RenameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RenameError::InvalidNewId { value, message } => {
                write!(f, "The new identifier '{value}' is not valid: {message}")
            }
            RenameError::AlreadyTaken { value } => write!(
                f,
                "The identifier '{value}' is already taken: it names another object of the model."
            ),
            RenameError::Unknown { value } => write!(
                f,
                "The model declares no object with the identifier '{value}'."
            ),
        }
    }
}

impl std::error::Error for RenameError {}

/// Renames the identifier `old` to `new` in `model`: the declaration and every reference to it,
/// in one call.
///
/// See the [module documentation](self) for what a rename touches, for the `comp` scope
/// limitation, and for the error cases. On success the result is the list of sites the rename
/// acted on, in document order; the document is rewritten only when every check passed, so a
/// failed call leaves it unchanged.
///
/// # Example
///
/// ```rust
/// use biodivine_lib_sbml::references::{rename_sid, RenameSiteKind};
/// use biodivine_lib_sbml::xml::{OptionalXmlChild, RequiredXmlProperty};
/// use biodivine_lib_sbml::Sbml;
///
/// let mut document = Sbml::read_str(r#"
/// <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
///   <model id="m">
///     <listOfCompartments>
///       <compartment id="c" constant="true"/>
///     </listOfCompartments>
///     <listOfSpecies>
///       <species id="s" compartment="c" initialAmount="1"
///                hasOnlySubstanceUnits="false" boundaryCondition="true" constant="true"/>
///     </listOfSpecies>
///   </model>
/// </sbml>"#)?;
/// let model = document.model().get().expect("a model");
/// let sites = rename_sid(&model, "c", "cytosol")?;
/// assert_eq!(sites.len(), 2);
/// assert!(sites.iter().all(|site| site.rewritten));
/// let xml = document.to_xml_string()?;
/// assert!(xml.contains(r#"id="cytosol""#));
/// assert!(xml.contains(r#"compartment="cytosol""#));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn rename_sid(model: &Model, old: &str, new: &str) -> Result<Vec<RenameSite>, RenameError> {
    SId::try_from(new).map_err(|message| RenameError::InvalidNewId {
        value: new.to_string(),
        message,
    })?;
    // 1. The declarations, by space: the `id` attributes of the model's own elements whose value
    //    is `old`. A unit definition's `id` is a unit identifier (rules 10302 and 10311), a local
    //    parameter or a port declares nothing in the model's space, and every other `id` is an
    //    `SId` (rule 10301). The `SId` space wins when both spaces declare the value.
    let walked = walk_document(model);
    let in_model: Vec<&XmlElement> = walked
        .iter()
        .filter(|it| it.in_model)
        .map(|it| &it.element)
        .collect();
    let declarations_in = |space: Space| -> Vec<(XmlElement, QualifiedName)> {
        in_model
            .iter()
            .filter(|element| identifier_space(element) == space)
            .filter_map(|element| declaration_named(element, "id", old))
            .collect()
    };
    let (space, declarations) = match declarations_in(Space::SId) {
        sid if !sid.is_empty() => (Space::SId, sid),
        _ => (Space::Unit, declarations_in(Space::Unit)),
    };
    if declarations.is_empty() {
        return Err(RenameError::Unknown {
            value: old.to_string(),
        });
    }
    if old == new {
        // The declaration exists; renaming it to itself changes nothing.
        return Ok(Vec::new());
    }
    let unit_space = space == Space::Unit;

    // 2. The "already taken" check, against the space of the rename in this model: every `id` of
    //    that space except the old value itself, and - in the unit space - the predefined unit
    //    names, whose space rule 20401 keeps apart from the unit definitions'.
    let taken: BTreeSet<String> = in_model
        .iter()
        .filter(|element| identifier_space(element) == space)
        .filter_map(|element| attribute_value(element, "id"))
        .filter(|value| value != old)
        .collect();
    if taken.contains(new) || (unit_space && BaseUnit::try_from(new).is_ok()) {
        return Err(RenameError::AlreadyTaken {
            value: new.to_string(),
        });
    }

    // 3. The sites: the reference attributes of the rename's kind, and - in the `SId` space -
    //    the text of the `ci` elements that spell the old identifier.
    let kinds = if unit_space {
        [ReferenceKind::UnitSId]
    } else {
        [ReferenceKind::SId]
    };
    let mut sites: Vec<RenameSite> = declarations
        .iter()
        .map(|(element, name)| RenameSite {
            element: element.clone(),
            attribute: Some(name.local_name_str().to_string()),
            namespace: namespace_of(name),
            kind: RenameSiteKind::Declaration,
            old: old.to_string(),
            new: new.to_string(),
            rewritten: true,
        })
        .collect();
    let references = collect(&walked, old, &kinds, Scope::Model);
    // 4. The capture check: a rewritten `ci` inside a `lambda` that binds `new`, or inside a
    //    kinetic law that declares a local parameter `new`, would name that declaration.
    let captured = references
        .iter()
        .any(|site| site.entry.is_none() && is_shadowed(&site.element, new));
    if captured {
        return Err(RenameError::AlreadyTaken {
            value: new.to_string(),
        });
    }
    for site in references {
        let rewritten = site
            .entry
            .map(|entry| entry.rewritten)
            // A `ci` text site is always rewritten: the text of a `ci` is the identifier
            // itself, and rewriting it cannot lose MathML structure, whatever the formula's
            // text-form verdict is.
            .unwrap_or(true);
        sites.push(RenameSite {
            element: site.element.clone(),
            attribute: site
                .name
                .as_ref()
                .map(|name| name.local_name_str().to_string()),
            namespace: site.name.as_ref().and_then(namespace_of),
            kind: if site.name.is_some() {
                RenameSiteKind::Attribute
            } else {
                RenameSiteKind::MathIdentifier
            },
            old: old.to_string(),
            // The value the site holds after the rename: the new one where the rename wrote,
            // the old one where it only listed (the comp scope of the version 1) — the field
            // contract of `RenameSite::new`.
            new: if rewritten {
                new.to_string()
            } else {
                old.to_string()
            },
            rewritten,
        });
    }

    // 5. The writes. Every attribute name written here is an attribute the document already
    //    carries, and every value has passed `SId::try_from`, so no write can fail; the
    //    document is unchanged up to this point.
    for site in &sites {
        if !site.rewritten {
            continue;
        }
        match site.kind {
            RenameSiteKind::Declaration | RenameSiteKind::Attribute => {
                let name = qualified_name_of(
                    &site.element,
                    site.attribute
                        .as_deref()
                        .expect("an attribute site has a name"),
                );
                site.element.element().set_attribute(name, new);
            }
            RenameSiteKind::MathIdentifier => {
                rewrite_ci_text(&site.element, new);
            }
        }
    }
    Ok(sites)
}

/// Renames the `metaid` value `old` to `new` in `model`: the declaration and every `metaidRef`
/// reference the [table](super::table) lists, in one call.
///
/// See the [module documentation](self) for what a rename touches, for the `comp` scope
/// limitation, and for the error cases.
pub fn rename_metaid(model: &Model, old: &str, new: &str) -> Result<Vec<RenameSite>, RenameError> {
    MetaId::try_from(new).map_err(|message| RenameError::InvalidNewId {
        value: new.to_string(),
        message,
    })?;

    // A metaid is document-wide (rule 10307): the declarations, the taken values and the
    // references are read from the whole document.
    let walked = walk_document(model);
    let declarations: Vec<(XmlElement, QualifiedName)> = walked
        .iter()
        .filter_map(|Walked { element, .. }| declaration_named(element, "metaid", old))
        .collect();
    if declarations.is_empty() {
        return Err(RenameError::Unknown {
            value: old.to_string(),
        });
    }
    if old == new {
        // The declaration exists; renaming it to itself changes nothing.
        return Ok(Vec::new());
    }

    // The "already taken" check: every `metaid` of the document is in the space.
    let taken: BTreeSet<String> = walked
        .iter()
        .filter_map(|Walked { element, .. }| attribute_value(element, "metaid"))
        .filter(|value| value != old)
        .collect();
    if taken.contains(new) {
        return Err(RenameError::AlreadyTaken {
            value: new.to_string(),
        });
    }

    let mut sites: Vec<RenameSite> = declarations
        .iter()
        .map(|(element, name)| RenameSite {
            element: element.clone(),
            attribute: Some(name.local_name_str().to_string()),
            namespace: namespace_of(name),
            kind: RenameSiteKind::Declaration,
            old: old.to_string(),
            new: new.to_string(),
            rewritten: true,
        })
        .collect();
    let references = collect(&walked, old, &[ReferenceKind::MetaId], Scope::Document);
    for site in references {
        let rewritten = site.entry.map(|entry| entry.rewritten).unwrap_or(true);
        sites.push(RenameSite {
            element: site.element.clone(),
            attribute: site
                .name
                .as_ref()
                .map(|name| name.local_name_str().to_string()),
            namespace: site.name.as_ref().and_then(namespace_of),
            kind: RenameSiteKind::Attribute,
            old: old.to_string(),
            // The value the site holds after the rename (the field contract of
            // `RenameSite::new`): the new one where the rename wrote, the old one where it only
            // listed — the comp scope of the version 1.
            new: if rewritten {
                new.to_string()
            } else {
                old.to_string()
            },
            rewritten,
        });
    }

    for site in &sites {
        if !site.rewritten {
            continue;
        }
        let name = qualified_name_of(
            &site.element,
            site.attribute
                .as_deref()
                .expect("an attribute site has a name"),
        );
        site.element.element().set_attribute(name, new);
    }
    Ok(sites)
}

/// The identifier space an element's `id` belongs to, for an `SId` rename.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Space {
    /// The model's `SId` namespace (rule `10301`).
    SId,
    /// The unit identifiers of the unit definitions (rules `10302`, `10311`).
    Unit,
    /// A space of its own: a local parameter's kinetic law, a `comp` port's port space.
    Own,
}

/// The space the `id` of `element` declares an identifier in.
fn identifier_space(element: &XmlElement) -> Space {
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

/// The namespace URL a qualified attribute name is written in, or `None` when it is in no
/// namespace. The scan's `Site::into_public` reads the same value the same way.
fn namespace_of(name: &QualifiedName) -> Option<String> {
    name.namespace()
        .map(|namespace| namespace.uri().to_string())
}

/// The value of the attribute with the local name `local` on `element`, whatever namespace it is
/// written in (the first such attribute, the way [`XmlElement::get_attribute`] reads it).
fn attribute_value(element: &XmlElement, local: &str) -> Option<String> {
    element
        .attributes()
        .into_iter()
        .find(|(name, _)| name.local_name_str() == local)
        .map(|(_, text)| text.as_str().to_string())
}

/// The declaration site of `element`: the attribute with the local name `local` whose value is
/// `value`, as the element and its qualified name.
fn declaration_named(
    element: &XmlElement,
    local: &str,
    value: &str,
) -> Option<(XmlElement, QualifiedName)> {
    element
        .attributes()
        .into_iter()
        .find(|(name, text)| name.local_name_str() == local && text.as_str() == value)
        .map(|(name, _)| (element.clone(), name))
}

/// The qualified name of the attribute with the local name `local` on `element`.
///
/// # Panics
///
/// Panics when the element does not carry an attribute of that local name. The rename functions
/// only ever ask for the name of an attribute they have just read off the element, so the panic
/// is unreachable on their path; it is a caller error to reach it from outside.
fn qualified_name_of(element: &XmlElement, local: &str) -> QualifiedName {
    element
        .attributes()
        .into_iter()
        .find(|(name, _)| name.local_name_str() == local)
        .map(|(name, _)| name)
        .unwrap_or_else(|| panic!("The element does not carry an attribute '{local}'."))
}

/// Rewrites the text of a `ci` element to `new`, preserving the whitespace around it.
fn rewrite_ci_text(element: &XmlElement, new: &str) {
    let text = element.text_content();
    let prefix = &text[..text.len() - text.trim_start().len()];
    let suffix = &text[text.trim_end().len()..];
    // A `ci` text is an identifier: SId and MetaId syntax is XML-safe, so the write cannot hit
    // the panic of `set_text_content`.
    element.set_text_content(&format!("{prefix}{new}{suffix}"));
}
