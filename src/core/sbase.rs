//! The object every SBML object is: [`SBase`], its three identifier types ([`SId`], [`MetaId`] and
//! [`SboTerm`]) and the utility trait the rest of the crate reaches a document through.
//!
//! Every wrapper type of this crate implements [`SBase`], and the type check, the object walk and the
//! typed accessors are written against it rather than against the classes: an `id`, a `name`, a
//! `metaid`, an `sboTerm`, the `notes` and `annotation` children and the package children every
//! object may carry are defined once, here. The low-level accessors are unsuitable for a caller (they
//! return the raw XML types), which is why [`SbmlUtils`] is crate-private: a user of the library reads
//! an object through its own class, and this module is what makes that class an SBML object.

use crate::arrays::{Dimension, Index};
use crate::comp::{ReplacedBy, ReplacedElement};
use crate::constants::namespaces::{
    Namespace, NS_ARRAYS, NS_COMP, NS_DISTRIB, NS_DYN, NS_MATHML, NS_REQ, NS_SBML_CORE,
};
use crate::core::validation::{
    matches_sboterm_pattern, matches_sid_pattern, matches_xml_id_pattern,
};
use crate::distrib::Uncertainty;
use crate::req::ChangedMath;
use crate::xml::{
    Document, OptionalChild, OptionalSbmlChild, OptionalSbmlProperty, RequiredSbmlChild,
    RequiredSbmlProperty, XmlChild, XmlElement, XmlList, XmlPropertyType, XmlWrapper,
};
use crate::Sbml;
use embed_doc_image::embed_doc_image;
use std::fmt::Display;

/// The value of an `id` attribute: the identifier of an SBML object inside its model
/// (Section 3.1.7).
///
/// The wrapper makes an identifier a distinct type from a `String`, and it is what the uniqueness
/// of identifiers in a model is checked on.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct SId(String);

impl SId {
    /// Utility method to access the underlying string slice.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl Display for SId {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<SId> for String {
    fn from(value: SId) -> Self {
        value.0
    }
}

impl TryFrom<String> for SId {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if matches_sid_pattern(Some(value.as_str())) {
            Ok(Self(value))
        } else {
            Err(format!(
                "ID '{value}' does not represent a valid SId: an SId must match \
                 `^[a-zA-Z_][a-zA-Z0-9_]*$`, that is, it must start with a letter or an \
                 underscore and continue with letters, digits or underscores."
            ))
        }
    }
}

impl TryFrom<&str> for SId {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let value = value.to_string();
        SId::try_from(value)
    }
}

impl XmlPropertyType for SId {
    /// An identifier type reads a value that is not a valid `SId` as absent (`Ok(None)`) rather
    /// than reporting an error: the attribute tables report the malformed attribute as their own
    /// issue, and the object model then simply does not see an identifier to use, which is what
    /// the identifier lists of [`Model`](crate::core::Model) and the reference checks of the
    /// packages rely on. Value types without a dedicated check (numbers, booleans, units)
    /// report the error instead, so a malformed value of one of those is never mistaken for a
    /// missing one.
    fn try_get(value: Option<&str>) -> Result<Option<Self>, String> {
        match value {
            Some(value) => match SId::try_from(value.to_string()) {
                Ok(id) => Ok(Some(id)),
                Err(_) => Ok(None),
            },
            None => Ok(None),
        }
    }

    fn set(&self) -> Option<String> {
        Some(self.0.clone())
    }
}

/// The value of a `metaid` attribute: the document-wide identifier of any element
/// (Section 3.1.7).
///
/// Unlike [`SId`], a `metaid` is unique across the whole document rather than inside a model, which
/// is what lets a package refer to an element of any kind.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct MetaId(String);

impl MetaId {
    /// Utility method to access the underlying string slice.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl Display for MetaId {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<MetaId> for String {
    fn from(value: MetaId) -> Self {
        value.0
    }
}
impl TryFrom<String> for MetaId {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if matches_xml_id_pattern(Some(value.as_str())) {
            Ok(Self(value))
        } else {
            Err(format!(
                "MetaId {value} does not represent a valid Meta ID (XML ID)."
            ))
        }
    }
}

impl TryFrom<&str> for MetaId {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let value = value.to_string();
        MetaId::try_from(value)
    }
}

impl XmlPropertyType for MetaId {
    /// A malformed value reads as absent rather than as an error, for the reason the
    /// [`XmlPropertyType`] implementation of [`SId`] gives: the attribute checks report the
    /// malformed attribute, and the object model does not see an identifier to use.
    fn try_get(value: Option<&str>) -> Result<Option<Self>, String> {
        match value {
            Some(value) => match MetaId::try_from(value.to_string()) {
                Ok(meta_id) => Ok(Some(meta_id)),
                Err(_) => Ok(None),
            },
            None => Ok(None),
        }
    }

    fn set(&self) -> Option<String> {
        Some(self.0.clone())
    }
}

/// The value of an `sboTerm` attribute: the Systems Biology Ontology term that classifies an
/// object (Section 3.1.7).
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct SboTerm(String);

impl SboTerm {
    /// Utility method to access the underlying string slice.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl Display for SboTerm {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<SboTerm> for String {
    fn from(value: SboTerm) -> Self {
        value.0
    }
}

impl TryFrom<String> for SboTerm {
    type Error = String;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        if matches_sboterm_pattern(Some(value.as_str())) {
            Ok(Self(value))
        } else {
            Err(format!(
                "SboTerm '{value}' does not represent a valid SboTerm."
            ))
        }
    }
}

impl TryFrom<&str> for SboTerm {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let value = value.to_string();

        SboTerm::try_from(value)
    }
}

impl XmlPropertyType for SboTerm {
    /// A malformed value reads as absent rather than as an error, for the reason the
    /// [`XmlPropertyType`] implementation of [`SId`] gives: the attribute checks report the
    /// malformed attribute, and the object model does not see a term to use.
    fn try_get(value: Option<&str>) -> Result<Option<Self>, String> {
        match value {
            Some(value) => match SboTerm::try_from(value.to_string()) {
                Ok(sbo_term) => Ok(Some(sbo_term)),
                Err(_) => Ok(None),
            },
            None => Ok(None),
        }
    }

    fn set(&self) -> Option<String> {
        Some(self.0.clone())
    }
}

/// Abstract class SBase that is the parent of most of the elements in SBML.
/// Thus, there is no need to implement concrete structure.
///
/// <!-- The specification's figure, sized as on every page that shows one: never wider than the page
///      and never upscaled. The selector matches the data URI `embed_doc_image` substitutes. -->
/// <style>
/// img[src^="data:image/svg+xml"] {
///     max-width: 100%;
///     height: auto;
///     display: block;
///     margin: 1rem auto;
/// }
/// </style>
///
/// ![UML class diagram from the SBML specification: `SBase` and the attributes and children every SBML object shares][sbml-sbase]
#[embed_doc_image("sbml-sbase", "docs-images/uml-sbase.svg")]
pub trait SBase: XmlWrapper {
    /// The `id` attribute of this object: its identifier inside the model.
    ///
    /// On an object of an SBML package this is the package's `id` (`qual:id` on a
    /// `qualitativeSpecies`), the attribute the package's own class reads, so code written against
    /// `SBase` sees the identifier of every object. A read accepts the attribute with or without the
    /// package prefix, and a write keeps the form the element already has; a new value is written
    /// the way libSBML writes it, unprefixed in a Level 3 Version 2 document (whose core gives every
    /// object an `id`) and prefixed in a Version 1 one. On a core object it is the unprefixed core
    /// `id`.
    fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_identity_property("id")
    }

    /// The `name` attribute of this object: a human-readable name that carries no semantics.
    ///
    /// Like [`SBase::id`], it is the package's `name` on an object of an SBML package.
    fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_identity_property("name")
    }

    /// The `metaid` attribute of this object: its identifier across the whole document.
    fn meta_id(&self) -> OptionalSbmlProperty<'_, MetaId> {
        self.optional_sbml_property("metaid")
    }

    /// The `sboTerm` attribute of this object: the ontology term that classifies it.
    fn sbo_term(&self) -> OptionalSbmlProperty<'_, SboTerm> {
        self.optional_sbml_property("sboTerm")
    }

    /// The `notes` child of this object: XHTML content meant to be read by a human.
    fn notes(&self) -> OptionalSbmlChild<'_, XmlElement> {
        self.optional_sbml_child("notes")
    }

    /// Replace the `notes` child of this object with XHTML parsed from `source`.
    ///
    /// `source` is the *content* of a `<notes>` element: zero or more top-level nodes (elements,
    /// text, comments), as an editor holds it, or a complete `<notes>` element in the SBML core
    /// namespace (or in no namespace), whose children are used. Unprefixed element names are
    /// read in the XHTML namespace, the one the specification requires of the content
    /// (rule `10801`); a prefixed name keeps the namespace its prefix declares, and an element
    /// that declares its own namespace keeps that declaration. The content is deep-cloned into
    /// this object's document and every namespace the cloned subtree uses is declared where it
    /// is first needed, so the written document round-trips: a `<p>` that the source left
    /// undeclared is written with `xmlns="http://www.w3.org/1999/xhtml"` on the `<p>` itself,
    /// never as a default declaration on the `<notes>` element, whose own namespace is SBML.
    ///
    /// A `<notes>` child already present is replaced in place. On failure (the source is not
    /// well-formed XML) the document is left unchanged.
    ///
    /// # Errors
    ///
    /// Returns the parse error, as a message, when `source` is not well-formed XML.
    fn set_notes_from_xhtml(&self, source: &str) -> Result<(), String> {
        let document = self.xml_element().document();
        let probe = notes_probe(source)?;
        let notes = XmlElement::new_qualified_undeclared(
            document.clone(),
            "notes",
            crate::constants::namespaces::document_core_namespace_for(&document),
        );
        clone_children_into(&probe, &notes)?;
        ensure_subtree_namespaces(&notes, self.xml_element());
        XmlChild::set_raw(&self.notes(), notes);
        Ok(())
    }

    /// The `annotation` child of this object: machine-readable content of a tool or a package.
    fn annotation(&self) -> OptionalSbmlChild<'_, XmlElement> {
        self.optional_sbml_child("annotation")
    }

    /// Replace the `annotation` child of this object with the `<annotation>` element parsed
    /// from `source`.
    ///
    /// `source` is a complete XML document whose root is an `<annotation>` element: in the
    /// SBML core namespace of any published level, or in no namespace (it is then written in
    /// the core namespace of this object's document). The root is deep-cloned into this
    /// object's document and every namespace the cloned subtree uses is declared where it is
    /// first needed, so a payload written with a prefix whose declaration lived only on the
    /// source root still serializes correctly after the clone. An `<annotation>` child
    /// already present is replaced in place. On failure the document is left unchanged.
    ///
    /// # Errors
    ///
    /// Returns a message when `source` is not well-formed XML, or when its root is not an
    /// `<annotation>` element in the SBML core namespace or in no namespace.
    fn set_annotation_from_xml(&self, source: &str) -> Result<(), String> {
        let probe = parse_xml_source(source, "annotation")?;
        let root = probe
            .root()
            .ok_or_else(|| "the annotation source has no root element".to_string())?;
        let namespace = root
            .namespace()
            .map(|namespace| namespace.uri().to_string());
        if root.local_name().as_str() != "annotation"
            || !namespace
                .as_deref()
                .map(|url| url.is_empty() || crate::constants::namespaces::is_core_namespace(url))
                .unwrap_or(true)
        {
            return Err(format!(
                "the annotation source root must be an `<annotation>` element in the SBML core \
                 namespace or in no namespace, not `{}`",
                root.qualified_name()
            ));
        }
        let document = self.xml_element().document();
        let cloned = root
            .deep_clone_into(&document)
            .map_err(|error| format!("the annotation source could not be cloned: {error}"))?;
        let cloned = XmlElement::new(cloned);
        // The annotation element belongs to the core namespace of *this* document, whatever
        // level the source spelled it in (or none at all).
        let name = crate::constants::namespaces::qualified_name(
            crate::constants::namespaces::document_core_namespace_for(&document),
            "annotation",
        )
        .map_err(|error| format!("the annotation element name is invalid: {error}"))?;
        cloned.element().set_qualified_name(name);
        ensure_subtree_namespaces(&cloned, self.xml_element());
        XmlChild::set_raw(&self.annotation(), cloned);
        Ok(())
    }

    /// The MIRIAM / RDF qualifier statements of this object's `<annotation>`, one
    /// [`QualifierStatement`](crate::annotations::QualifierStatement) per
    /// `(qualifier namespace, qualifier)` pair, in first-appearance order.
    ///
    /// A statement is read from every `rdf:Description` whose `rdf:about` names this
    /// object's `metaid` (see [`crate::annotations`] for the reading of an object
    /// without one). A qualifier element holding no resource is not reported.
    fn qualifier_statements(&self) -> Vec<crate::annotations::QualifierStatement> {
        crate::annotations::qualifier_statements_of(self.xml_element())
    }

    /// Adds one resource to one qualifier statement of this object.
    ///
    /// The qualifier element is reused when one with the same namespace URL and local
    /// name exists, and the `annotation` / `rdf:RDF` / `rdf:Description` chain is
    /// created when it is missing, with the `rdf:Description` linked to this object
    /// by `rdf:about="#metaid"`. An object without a `metaid` gets one: the
    /// `rdf:about` of an existing description is adopted when it names a valid
    /// `metaid` free in the document, and a fresh `metaid` is generated (and the
    /// description repointed to it) otherwise. Adding a resource the qualifier
    /// already holds is a no-op.
    ///
    /// # Errors
    ///
    /// Returns [`AnnotationError`](crate::annotations::AnnotationError) for an empty
    /// resource, for a namespace / qualifier that is not a usable XML name, or for
    /// the RDF namespace (the structure of an annotation, not a qualifier
    /// vocabulary), before writing anything.
    fn add_qualifier_statement(
        &self,
        namespace: Namespace,
        qualifier: &str,
        resource: &str,
    ) -> Result<(), crate::annotations::AnnotationError> {
        crate::annotations::add_qualifier_statement_to(
            self.xml_element(),
            namespace,
            qualifier,
            resource,
        )
    }

    /// Removes one resource from one qualifier statement of this object.
    ///
    /// The `rdf:Bag`, the qualifier element, the `rdf:Description`, the `rdf:RDF`
    /// and the `<annotation>` are pruned when the removal empties them. Returns
    /// whether a resource was removed. Matching is by namespace URL and qualifier
    /// local name only.
    fn remove_qualifier_statement(
        &self,
        namespace_url: &str,
        qualifier: &str,
        resource: &str,
    ) -> bool {
        crate::annotations::remove_qualifier_statement_from(
            self.xml_element(),
            namespace_url,
            qualifier,
            resource,
        )
    }

    /// Removes every resource of one qualifier statement of this object, pruning
    /// the emptied containers the same way
    /// [`SBase::remove_qualifier_statement`] does. Returns whether a qualifier
    /// element was removed.
    fn remove_qualifier(&self, namespace_url: &str, qualifier: &str) -> bool {
        crate::annotations::remove_qualifier_from(self.xml_element(), namespace_url, qualifier)
    }

    /// The `listOfReplacedElements` child of this object, when the Hierarchical Model Composition
    /// package applies: the submodel components that this object replaces.
    ///
    /// The package extends `SBase`, so the child is permitted on **every** SBML object, of the core
    /// and of every other package ([`crate::comp`] documents the extension). The accessor is
    /// therefore one default method of this trait rather than an accessor of each type: the object
    /// holding the list is the one *doing* the replacing, and each item names what it replaces
    /// ([`ReplacedElement`]).
    ///
    /// The read follows the comp namespace the *document* binds, and a document that does not
    /// declare the package simply has no such child.
    fn replaced_elements(&self) -> OptionalSbmlChild<'_, XmlList<ReplacedElement>> {
        self.optional_package_child("listOfReplacedElements", NS_COMP, false)
    }

    /// The `replacedBy` child of this object, when the Hierarchical Model Composition package
    /// applies: the submodel component that replaces this object.
    ///
    /// It is the converse of [`SBase::replaced_elements`], and like it a child the package adds to
    /// every SBML object ([`crate::comp`] documents the extension). A `replacedBy` adds one
    /// reference to a component of a submodel, and the object holding it is the one *being*
    /// replaced ([`ReplacedBy`]).
    fn replaced_by(&self) -> OptionalSbmlChild<'_, ReplacedBy> {
        self.optional_package_child("replacedBy", NS_COMP, false)
    }

    /// The `listOfChangedMaths` child of this object, when the Required Elements package applies: the
    /// statements that another package or a custom annotation changes this object's mathematics.
    ///
    /// The package extends `SBase`, so the child is permitted on **every** SBML object, of the core
    /// and of every other package ([`crate::req`] documents the extension). As with
    /// [`SBase::replaced_elements`] the extension is one default method of this trait rather than an
    /// accessor of each type, because the object that carries the statements is any object at all.
    ///
    /// The read follows the req namespace the *document* binds, and a document that does not declare
    /// the package simply has no such child. `None` and an empty list are different answers: the
    /// specification says a `listOfChangedMaths` that is present must hold at least one statement
    /// (rule `req-20104`), so an empty list is a document error rather than a state of the model.
    fn changed_maths(&self) -> OptionalSbmlChild<'_, XmlList<ChangedMath>> {
        self.optional_package_child("listOfChangedMaths", NS_REQ, false)
    }

    /// The `listOfUncertainties` child of this object, when the Distributions package applies: the
    /// sets of statistical measures of the value of this object.
    ///
    /// The package extends `SBase`, so the child is permitted on **every** SBML object
    /// ([`crate::distrib`] documents the extension), and the extension is one default method of this
    /// trait for the same reason as [`SBase::replaced_elements`]. The specification recommends it for
    /// the objects with mathematical meaning (a compartment, a parameter, a reaction, a species, a
    /// species reference) and for the objects with a `math` child.
    ///
    /// This accessor reads the *released* shape of the package (Version 1 Release 1, 2 April 2020).
    /// The draft schema of the same package has no `listOfUncertainties` at all and puts a single
    /// `uncertainty` child on `SBase`, which [`SBase::uncertainty`] reads; a document normally writes
    /// one of the two.
    fn uncertainties(&self) -> OptionalSbmlChild<'_, XmlList<Uncertainty>> {
        self.optional_package_child("listOfUncertainties", NS_DISTRIB, false)
    }

    /// The `uncertainty` child of this object, when the Distributions package applies: the
    /// statistical description of the value this object takes.
    ///
    /// This is the shape of the *draft schema* of the package
    /// (`RelaxNG/sbml-distrib/sbml-distrib.rng`, "Distrib Spec Version 0.14 XX March 2015"), where
    /// `SBase` gains one optional `uncertainty` child whose content is an UncertML distribution and
    /// nothing else. The same element name is the item of the release's
    /// [`SBase::uncertainties`] list, so the two accessors read the same element in the two shapes the
    /// package gives it; [`crate::distrib`] says which shape each specification document uses.
    ///
    /// The element is typed ([`Uncertainty`]), and the UncertML payload of the draft shape is not:
    /// it is preserved as raw XML and readable through [`XmlElement`].
    fn uncertainty(&self) -> OptionalSbmlChild<'_, Uncertainty> {
        self.optional_package_child("uncertainty", NS_DISTRIB, false)
    }

    /// The `listOfDimensions` child of this object, when the Arrays package applies: the axes this
    /// object is an array over.
    ///
    /// The package extends `SBase`, so the child is permitted on **every** SBML object
    /// ([`crate::arrays`] documents the extension), with the exceptions rules `arrays-20106` to
    /// `arrays-20108` state: a `listOf*` container, a `dimension` and an `index` may not carry one, and
    /// neither may the nine core classes rule `arrays-20107` names. The extension is one default method
    /// of this trait rather than an accessor of each type for the same reason as
    /// [`SBase::replaced_elements`]: the object that is an array is any object at all.
    ///
    /// The read follows the arrays namespace the *document* binds, and a document that does not declare
    /// the package simply has no such child. `None` and an empty list are different answers: a list of
    /// dimensions that is present holds at least one axis in every document the specification writes,
    /// and rule `arrays-20202` requires the two attributes of each axis.
    fn dimensions(&self) -> OptionalSbmlChild<'_, XmlList<Dimension>> {
        self.optional_package_child("listOfDimensions", NS_ARRAYS, false)
    }

    /// The `listOfIndices` child of this object, when the Arrays package applies: the elements of the
    /// arrays this object's references name.
    ///
    /// One index selects one element along one axis of **one attribute** of this object
    /// ([`Index::referenced_attribute`](crate::arrays::Index::referenced_attribute)), so an object that
    /// makes two indexed references carries two sets of indices in one container. Rules
    /// `arrays-20111` and `arrays-20112` are about the numbers a set uses.
    fn indices(&self) -> OptionalSbmlChild<'_, XmlList<Index>> {
        self.optional_package_child("listOfIndices", NS_ARRAYS, false)
    }

    /// The `dyn:cboTerm` attribute of this object, when the Dynamic Structures package applies: the
    /// Cell Behavior Ontology term that classifies the object.
    ///
    /// The package extends `SBase`, so the attribute is permitted on **every** SBML object
    /// ([`crate::dyn`] documents the extension), and the extension is one default method of this
    /// trait rather than an accessor of each type for the same reason as
    /// [`SBase::replaced_elements`]: the object the term classifies is any object at all.
    ///
    /// The value is a URI that names a term of the ontology, as the specification's own examples
    /// write it (`http://cbo.biocomplexity.indiana.edu/svn/cbo/trunk/CBO_1_0.owl#CellDeath`): the
    /// appendix types it as `CBOTerm`, which its "Primitive data types" section defines as following
    /// the syntax of `xs:anyURI`, so the crate reads it as a string and reports nothing about its
    /// content. Which term is *appropriate* for which class is a consistency rule (`dyn-10301` to
    /// `dyn-10318`), and the crate does not report them: the Cell Behavior Ontology is not carried
    /// ([`crate::dyn`] states the reason).
    fn cbo_term(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("cboTerm", NS_DYN, NS_DYN)
    }

    /// Returns the root [`Sbml`] object, assuming the root of the containing document is an
    /// `<sbml>` tag. For detached elements, this uses the internal [`Document`] reference
    /// to get the document root directly.
    ///
    /// # Panics
    ///
    /// Panics if the element is not a member of an SBML document, i.e. if the root of its
    /// document is not an `<sbml>` tag. [`Sbml::try_for_child`](crate::Sbml::try_for_child)
    /// is the checked form.
    fn sbml_root(&self) -> Sbml {
        Sbml::try_for_child(self).expect(
            "The element is not a member of an SBML document: its root is not an `<sbml>` tag.",
        )
    }
}

/// Parses `source` as a standalone XML document, naming `what` in the error.
fn parse_xml_source(source: &str, what: &str) -> Result<Document, String> {
    Document::parse_string(source)
        .map_err(|error| format!("the {what} source is not well-formed XML: {error}"))
}

/// The probe document a notes source is parsed in: its root element holds the notes content.
///
/// Every source is read through a `<notes>` probe that declares the XHTML default
/// namespace, so unprefixed element names resolve to XHTML, the namespace the
/// specification requires of notes content — in both forms the setter accepts. A
/// source that is itself a complete `<notes>` element in the SBML core namespace
/// (or in no namespace) contributes its *children*, re-serialized into that probe:
/// an unprefixed child that the source left undeclared (for example a `<p>` under
/// a `<notes xmlns="…core">`, which the source parse bound to the core namespace)
/// becomes XHTML here, while a child that carries its own namespace declaration or
/// prefix keeps it. A fragment source is wrapped as-is. The probe root itself is
/// never cloned into the target document; only its children are.
fn notes_probe(source: &str) -> Result<biodivine_lib_xml_dom::Element, String> {
    // The probe root's prefixed declarations, when a complete `<notes>` source
    // contributes its children: a prefix declared only on the source root
    // (`<notes xmlns:foo="urn:foo"><foo:bar/></notes>`) would be lost when
    // the children are re-serialized, so it is carried onto the probe root.
    // The source root's *default* declaration is deliberately not carried:
    // the probe's XHTML default is what reads unprefixed content as XHTML.
    let mut extra_declarations = String::new();
    let content: String = if let Ok(document) = Document::parse_string(source) {
        if let Some(root) = document.root() {
            let namespace = root
                .namespace()
                .map(|namespace| namespace.uri().to_string());
            if root.local_name().as_str() == "notes"
                && namespace
                    .as_deref()
                    .map(|url| {
                        url.is_empty() || crate::constants::namespaces::is_core_namespace(url)
                    })
                    .unwrap_or(true)
            {
                for (prefix, namespace) in root.namespace_declarations() {
                    if let (Some(prefix), Some(namespace)) = (prefix, namespace) {
                        extra_declarations.push_str(&format!(
                            " xmlns:{}=\"{}\"",
                            prefix.as_str(),
                            namespace.uri()
                        ));
                    }
                }
                root.children()
                    .iter()
                    .map(|child| child.to_string())
                    .collect()
            } else {
                source.to_string()
            }
        } else {
            source.to_string()
        }
    } else {
        source.to_string()
    };
    let wrapped = format!(
        "<notes xmlns=\"{}\"{}>{content}</notes>",
        crate::constants::namespaces::URL_HTML,
        extra_declarations
    );
    let document = parse_xml_source(&wrapped, "notes")?;
    document
        .root()
        .ok_or_else(|| "the notes source has no root element".to_string())
}

/// Deep-clones every child node of `probe` (elements, text, comments, …) into `target`.
fn clone_children_into(
    probe: &biodivine_lib_xml_dom::Element,
    target: &XmlElement,
) -> Result<(), String> {
    let document = target.document();
    for child in probe.children() {
        let cloned = child
            .deep_clone_into(&document)
            .map_err(|error| format!("the notes source could not be cloned: {error}"))?;
        target.element().append_child(cloned);
    }
    Ok(())
}

/// Declares, on the element where it is first needed, every namespace the subtree of `root`
/// uses, so a subtree cloned into a document serializes the way it was written.
///
/// The walk keeps the bindings in scope, seeded with the bindings in force at `parent`
/// (the element the new child is attached to) and extended with the declarations stored
/// on `root` and its ancestors within the subtree, innermost last — so a namespace the
/// parent already declares is not re-declared on the new child. For each element, the
/// walk first applies the declarations
/// the element already carries, then declares on the element itself any namespace its own
/// qualified name or one of its attributes uses that the scope does not bind under the same
/// prefix to the same URI. The `xml` prefix is implicitly bound and never declared. A
/// declaration the element already carries for the prefix it needs is left alone; a missing
/// one is added with the prefix the name was written with (the default namespace for an
/// unprefixed name), which is what keeps a `<p>` of a notes fragment in XHTML without ever
/// re-binding the `<notes>` element that contains it. An element in no namespace under a
/// default binding in scope gets an explicit `xmlns=""` undeclaration, so it does not
/// inherit the default on re-parsing.
fn ensure_subtree_namespaces(root: &XmlElement, parent: &XmlElement) {
    /// Declares `namespace` on `element` when the scope does not already bind its
    /// prefix to its URI, and records the binding in the scope.
    fn declare(
        element: &XmlElement,
        scope: &mut Vec<(Option<String>, Option<String>)>,
        namespace: &biodivine_lib_xml_dom::Namespace,
    ) {
        let prefix = namespace.prefix_str().map(|prefix| prefix.to_string());
        let bound = scope
            .iter()
            .rev()
            .find(|(bound, _)| *bound == prefix)
            .and_then(|(_, uri)| uri.clone());
        if bound.as_deref() != Some(namespace.uri()) {
            element.element().declare_namespace(namespace.clone());
            scope.retain(|(bound, _)| *bound != prefix);
            scope.push((prefix, Some(namespace.uri().to_string())));
        }
    }

    fn walk(element: &XmlElement, scope: &mut Vec<(Option<String>, Option<String>)>) {
        // The declarations this element already carries join the scope first: they are in
        // force for the element's own name and attributes as well as for its children.
        for (prefix, namespace) in element.element().namespace_declarations() {
            let prefix = prefix.map(|prefix| prefix.as_str().to_string());
            scope.retain(|(bound, _)| *bound != prefix);
            scope.push((
                prefix,
                namespace.map(|namespace| namespace.uri().to_string()),
            ));
        }
        if let Some(namespace) = element.element().qualified_name().namespace() {
            if namespace.uri() != "http://www.w3.org/XML/1998/namespace" {
                declare(element, scope, namespace);
            }
        } else {
            // An element in no namespace inherits the default namespace in scope on
            // re-parsing, so under a default binding it needs an explicit `xmlns=""`
            // undeclaration to stay in no namespace (for example a `<foo/>` cloned
            // under the `<annotation>` root, whose default the walk just declared).
            let default_bound = scope
                .iter()
                .rev()
                .find(|(bound, _)| bound.is_none())
                .and_then(|(_, uri)| uri.clone());
            if default_bound.is_some() {
                element.element().undeclare_default_namespace();
                scope.retain(|(bound, _)| bound.is_some());
                scope.push((None, None));
            }
        }
        for (name, _) in element.element().attributes() {
            if let Some(namespace) = name.namespace() {
                if namespace.uri() != "http://www.w3.org/XML/1998/namespace" {
                    declare(element, scope, namespace);
                }
            }
        }
        for child in element.child_elements() {
            let mut child_scope = scope.clone();
            walk(&child, &mut child_scope);
        }
    }
    // Seed the scope with the bindings in force at `parent`, outermost first
    // (`namespaces_in_scope` reports innermost first): a namespace the parent
    // already declares — the SBML core default on the `<sbml>` root, typically —
    // is in scope for the new child and needs no declaration of its own.
    let mut scope: Vec<(Option<String>, Option<String>)> = parent
        .element()
        .namespaces_in_scope()
        .into_iter()
        .rev()
        .map(|(prefix, namespace)| {
            (
                prefix.map(|prefix| prefix.as_str().to_string()),
                namespace.map(|namespace| namespace.uri().to_string()),
            )
        })
        .collect();
    walk(root, &mut scope);
}

/// Crate-internal helpers every [`SBase`] type inherits: the constructors and accessors the
/// object model is built from, and the identifier lookups its validation uses.
pub(crate) trait SbmlUtils: SBase {
    /// Create a new instance of `Self` by traversing the parents of the given
    /// XML element until the appropriate tag is discovered. If no such tag is found,
    /// returns `None`.
    ///
    /// The search matches the *core* namespace of the document rather than one fixed core URL:
    /// the ancestor it looks for is a core element of whatever level the document declares, and a
    /// Level 3 Version 1 `<model>` lives in a different namespace than a Version 2 one. This is the
    /// shorthand of [`SbmlUtils::search_in_parents_matching`] for the core namespace, which is what
    /// every core class needs; a class of a package calls that method with the predicate of its own
    /// namespace.
    fn search_in_parents(child: &XmlElement, tag_name: &str) -> Option<Self> {
        Self::search_in_parents_matching(child, tag_name, |url| {
            crate::constants::namespaces::is_core_namespace(url)
        })
    }

    /// Create a new instance of `Self` from the nearest ancestor of `child` (itself included) that
    /// has the given local name in a namespace the predicate accepts.
    ///
    /// The predicate takes the namespace URL, so a caller decides what "the right namespace" means
    /// for its element: the core set of published levels for a core class, or the accepted URLs of
    /// one package for a package class. Nothing about the search is duplicated between the two,
    /// which is the point of the split.
    fn search_in_parents_matching(
        child: &XmlElement,
        tag_name: &str,
        accept_namespace: impl Fn(&str) -> bool,
    ) -> Option<Self> {
        let found = child.ancestor_matching(tag_name, accept_namespace)?;
        Some(Self::from(found))
    }

    /// Create a new instance of `Self` which is just an empty tag with the given `tag_name`
    /// and using SBML namespace.
    ///
    /// This is the *named* form of the creation path: it is what a supertype uses when the element
    /// name is chosen by its caller (a rule is created as an `algebraicRule`, an `assignmentRule` or
    /// a `rateRule`), which is exactly the case in which the type cannot have an identity-derived
    /// constructor (see [`crate::xml::SbmlObject::CONSTRUCT`]). Every other type is created through
    /// its own inherent `new_empty(document)`, which takes the name and the namespace from the
    /// declaration instead of a literal.
    ///
    /// Warning: Depending on the specific contract of the underlying type, this can create
    /// an element that is not in a valid state (e.g., missing certain required attributes).
    #[inline(always)]
    fn new_empty_named(document: Document, tag_name: &str) -> Self {
        let element = XmlElement::new_qualified(document, tag_name, NS_SBML_CORE);
        Self::from(element)
    }

    /// Create an instance of [OptionalChild] with the given `name` and using the SBML namespace.
    #[inline(always)]
    fn optional_sbml_child<T: XmlWrapper>(&self, name: &'static str) -> OptionalSbmlChild<'_, T> {
        OptionalSbmlChild::new(self.xml_element(), name, NS_SBML_CORE)
    }

    #[inline(always)]
    fn optional_package_child<T: XmlWrapper>(
        &self,
        name: &'static str,
        extension: Namespace,
        _required: bool,
    ) -> OptionalSbmlChild<'_, T> {
        OptionalSbmlChild::new(self.xml_element(), name, extension)
    }

    /// An optional package child whose element the specification declares under more than one
    /// spelling: `name` is the one this crate writes and the one a read looks for first, and
    /// `alternate_names` are further names a read accepts.
    ///
    /// The one user is the recursive `sBaseRef` child of the Hierarchical Model Composition package,
    /// whose lower-case spelling `sbaseRef` is deprecated but legal (rule `comp-20711`). An element
    /// with one spelling uses [`SbmlUtils::optional_package_child`] instead.
    #[inline(always)]
    fn optional_package_child_spelled<T: XmlWrapper>(
        &self,
        name: &'static str,
        alternate_names: &'static [&'static str],
        extension: Namespace,
    ) -> OptionalSbmlChild<'_, T> {
        OptionalSbmlChild::new_with_alternate_names(
            self.xml_element(),
            name,
            alternate_names,
            extension,
        )
    }

    #[inline(always)]
    fn required_package_child<T: XmlWrapper>(
        &self,
        name: &'static str,
        extension: Namespace,
        _required: bool,
    ) -> RequiredSbmlChild<'_, T> {
        RequiredSbmlChild::new(self.xml_element(), name, extension)
    }

    /// Create an instance of [OptionalChild] with the given `name` and using the MathML namespace.
    #[inline(always)]
    fn optional_math_child<T: XmlWrapper>(&self, name: &'static str) -> OptionalChild<'_, T> {
        OptionalChild::new(self.xml_element(), name, NS_MATHML)
    }

    /// Create an instance of a [RequiredProperty](crate::xml::RequiredProperty) with the given `name` which adheres to
    /// the SBML namespace.
    #[inline(always)]
    fn required_sbml_property<T: XmlPropertyType>(
        &self,
        name: &'static str,
    ) -> RequiredSbmlProperty<'_, T> {
        RequiredSbmlProperty::new(self.xml_element(), name, NS_SBML_CORE, NS_SBML_CORE)
    }

    /// Create an instance of a [OptionalProperty](crate::xml::OptionalProperty) with the given `name` which adheres to
    /// the SBML namespace.
    #[inline(always)]
    fn optional_sbml_property<T: XmlPropertyType>(
        &self,
        name: &'static str,
    ) -> OptionalSbmlProperty<'_, T> {
        OptionalSbmlProperty::new(self.xml_element(), name, NS_SBML_CORE, NS_SBML_CORE)
    }

    /// The `id` or `name` attribute (`name`) of this object, in the namespace of the package its
    /// element belongs to, or the core attribute for a core element.
    ///
    /// The SBML packages declare `id` and `name` on their own classes in the package's namespace
    /// (Level 3 Version 1 core has no `id` on `SBase`), which is what every package class's own
    /// accessor reads; this is the same accessor for code that only knows the object is an
    /// [`SBase`]. An element of a namespace that is not a package this crate models, or of a package
    /// class that declares no such attribute, reads the core attribute.
    fn optional_identity_property<T: XmlPropertyType>(
        &self,
        name: &'static str,
    ) -> OptionalSbmlProperty<'_, T> {
        let namespace = identity_namespace(self.xml_element(), name);
        OptionalSbmlProperty::new(self.xml_element(), name, namespace, namespace)
    }

    fn optional_package_property<T: XmlPropertyType>(
        &self,
        name: &'static str,
        property_package: Namespace,
        element_package: Namespace,
    ) -> OptionalSbmlProperty<'_, T> {
        OptionalSbmlProperty::new(self.xml_element(), name, property_package, element_package)
    }

    fn required_package_property<T: XmlPropertyType>(
        &self,
        name: &'static str,
        property_package: Namespace,
        element_package: Namespace,
    ) -> RequiredSbmlProperty<'_, T> {
        RequiredSbmlProperty::new(self.xml_element(), name, property_package, element_package)
    }

    /// Find the element of the containing document whose `id` attribute holds the given
    /// identifier, or `None` if no element has it.
    fn find_element_by_sid(&self, id: &SId) -> Option<XmlElement> {
        self.find_element_by_attribute("id", id.as_str())
    }

    /// Find the element of the containing document whose `metaid` attribute holds the given
    /// identifier, or `None` if no element has it.
    fn find_element_by_meta_id(&self, id: &MetaId) -> Option<XmlElement> {
        self.find_element_by_attribute("metaid", id.as_str())
    }

    /// Find the first SBML descendant whose attribute `attribute` holds `value`.
    ///
    /// Free-form payload is outside the search. Package identifiers may be qualified, while
    /// core identifiers and `metaid` are unqualified.
    fn find_element_by_attribute(&self, attribute: &str, value: &str) -> Option<XmlElement> {
        self.find_elements_by_attribute(attribute, value)
            .into_iter()
            .next()
    }

    /// Find every SBML descendant whose attribute `attribute` holds `value`, in document order.
    ///
    /// The plural form of [`SbmlUtils::find_element_by_attribute`]: the acceptance of an
    /// attribute is the same, but every match is returned, because a value may be carried by
    /// objects of different classes and a caller that resolves by class has to see the whole
    /// list. The validation walk resolves through the per-call model index instead
    /// ([`crate::validation::ModelIndex::elements_by_attribute`]); this scan is the fallback
    /// for an element with no enclosing model.
    fn find_elements_by_attribute(&self, attribute: &str, value: &str) -> Vec<XmlElement> {
        use crate::constants::namespaces::is_well_formed_sbml_namespace;

        let Some(root) = self.xml_element().document().root() else {
            return Vec::new();
        };
        XmlElement::new(root)
            .recursive_child_elements_outside_payload()
            .into_iter()
            .filter(|child| {
                is_well_formed_sbml_namespace(&child.namespace_url())
                    && child
                        .element()
                        .attributes_with_local_name(attribute)
                        .iter()
                        .any(|(name, attr)| {
                            attr.as_str() == value
                                && match name.namespace() {
                                    None => true,
                                    Some(namespace) => {
                                        attribute != "metaid"
                                            && is_well_formed_sbml_namespace(namespace.uri())
                                    }
                                }
                        })
            })
            .collect()
    }
}

/// `SbmlUtils` (a crate-internal helper trait) is implemented for all types that implement
/// [SBase].
impl<T: SBase> SbmlUtils for T {}

/// The namespace the attribute `name` (`id` or `name`) of `element` is declared in: the package's,
/// when the element's package declares the attribute on its class, and the core namespace otherwise.
/// The core namespace covers a core element, an element of a package this crate does not model, and
/// a package class without that attribute (a `qual:functionTerm` has no `qual:id`), whose `SBase`
/// attribute is the core one.
fn identity_namespace(element: &XmlElement, name: &str) -> Namespace {
    crate::constants::package_identity::declaring_package(element, name)
        .map(crate::constants::namespaces::namespace_of_prefix)
        .unwrap_or(NS_SBML_CORE)
}

/// A [`SId`] built from a value a test assumes is a valid identifier.
///
/// The type check is what reports an unreadable identifier, so a test that needs one builds it
/// with `try_from` and a panic on failure. It lives in the module that defines the type, and it is
/// `pub(crate)` because a test module is not an ancestor of the modules whose tests it serves: the
/// root test module, the XML layer's property test and the layout module's test module all reach it
/// here, and the three share that one line rather than each repeating it.
#[cfg(test)]
pub(crate) fn sid(value: &str) -> SId {
    SId::try_from(value).unwrap()
}

#[cfg(test)]
mod tests {
    use super::SBase;
    use crate::arrays::{Dimension, Index};
    use crate::comp::{Deletion, ExternalModelDefinition, Port, Submodel};
    use crate::constants::namespaces::package_of_namespace_url;
    use crate::constraint::{FluxObjective, GeneProduct, GeneProductAssociation, Objective};
    use crate::core::{Compartment, SId};
    use crate::distrib::{DistribInput, UncertParameter, UncertSpan, Uncertainty};
    use crate::groups::{Group, Member};
    use crate::layout::{
        BoundingBox, CompartmentGlyph, Dimensions, GeneralGlyph, Layout, Point, ReactionGlyph,
        ReferenceGlyph, SpeciesGlyph, SpeciesReferenceGlyph, TextGlyph,
    };
    use crate::multi::{
        CompartmentReference, InSpeciesTypeBond, OutwardBindingSite, PossibleSpeciesFeatureValue,
        SpeciesFeature, SpeciesFeatureType, SpeciesType, SpeciesTypeComponentIndex,
        SpeciesTypeComponentMapInProduct, SpeciesTypeInstance, SubListOfSpeciesFeatures,
    };
    use crate::qual::{QualInput, QualOutput, QualitativeSpecies, Transition};
    use crate::r#dyn::{DynElement, SpatialComponent};
    use crate::req::ChangedMath;
    use crate::xml::{
        OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty, SbmlObject, XmlElement,
        XmlProperty, XmlWrapper,
    };
    use crate::Sbml;

    /// An empty Level 3 Version 1 document: a write of a package attribute declares the package
    /// on its root.
    fn document() -> Sbml {
        Sbml::read_str(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"><model id="m"/></sbml>"#,
        )
        .expect("The test document is well-formed XML.")
    }

    /// A new object of type `T`, built from its declared element identity and attached under the
    /// root of `sbml`, so that its package attributes resolve against the document.
    fn attached<T: SbmlObject + From<XmlElement>>(sbml: &Sbml) -> T {
        let element = XmlElement::new_qualified(
            sbml.root().document(),
            T::ELEMENT_NAME,
            T::ELEMENT_NAMESPACE,
        );
        sbml.root()
            .element()
            .node()
            .append_child(element.element().node());
        T::from(element)
    }

    /// The package, by its prefix, of the attribute `name` that `element` carries.
    fn package_of_attribute(element: &XmlElement, name: &str) -> Option<&'static str> {
        let names = element.attribute_names_with_local_name(name);
        assert_eq!(names.len(), 1, "one `{name}` attribute is written");
        names[0]
            .namespace()
            .and_then(|namespace| package_of_namespace_url(namespace.uri()))
    }

    /// Code written against `SBase` writes and reads the identifier a package class declares in its
    /// package's namespace: the attribute is the prefixed one, the class's own accessor reads the
    /// value back, and so does `SBase` itself.
    #[test]
    fn the_sbase_identifier_of_a_package_object_is_the_package_identifier() {
        let sbml = document();
        let id = SId::try_from("x").expect("A valid identifier.");

        macro_rules! check {
            ($prefix:literal, $($type:ty),+ $(,)?) => {$(
                let object = attached::<$type>(&sbml);
                SBase::id(&object).set(Some(&id));
                let class = stringify!($type);
                assert_eq!(package_of_attribute(object.xml_element(), "id"), Some($prefix), "{class}");
                assert_eq!(object.id().get_raw().as_deref(), Some("x"), "{class}");
                assert_eq!(SBase::id(&object).get(), Some(id.clone()), "{class}");
            )+};
        }
        check!("arrays", Dimension, Index);
        check!("comp", Deletion, ExternalModelDefinition, Port, Submodel);
        check!(
            "distrib",
            DistribInput,
            UncertParameter,
            UncertSpan,
            Uncertainty
        );
        check!("dyn", DynElement, SpatialComponent);
        check!(
            "fbc",
            FluxObjective,
            GeneProduct,
            GeneProductAssociation,
            Objective
        );
        check!("groups", Group, Member);
        check!(
            "layout",
            BoundingBox,
            CompartmentGlyph,
            Dimensions,
            GeneralGlyph,
            Layout,
            Point,
            ReactionGlyph,
            ReferenceGlyph,
            SpeciesGlyph,
            SpeciesReferenceGlyph,
            TextGlyph,
        );
        check!(
            "multi",
            CompartmentReference,
            InSpeciesTypeBond,
            OutwardBindingSite,
            PossibleSpeciesFeatureValue,
            SpeciesFeature,
            SpeciesFeatureType,
            SpeciesType,
            SpeciesTypeComponentIndex,
            SpeciesTypeComponentMapInProduct,
            SpeciesTypeInstance,
            SubListOfSpeciesFeatures,
        );
        check!(
            "qual",
            QualInput,
            QualOutput,
            QualitativeSpecies,
            Transition
        );
        check!("req", ChangedMath);
    }

    /// The `name` follows the `id`, on a sample of the packages, and a core object keeps the core
    /// attributes.
    #[test]
    fn the_sbase_name_follows_the_package_and_a_core_object_keeps_the_core_attributes() {
        let sbml = document();
        let species = attached::<QualitativeSpecies>(&sbml);
        SBase::name(&species).set(Some(&"S".to_string()));
        assert_eq!(
            package_of_attribute(species.xml_element(), "name"),
            Some("qual")
        );
        assert_eq!(species.name().get().as_deref(), Some("S"));
        let layout = attached::<Layout>(&sbml);
        SBase::name(&layout).set(Some(&"L".to_string()));
        assert_eq!(
            package_of_attribute(layout.xml_element(), "name"),
            Some("layout")
        );

        let compartment = attached::<Compartment>(&sbml);
        SBase::id(&compartment).set(Some(&SId::try_from("c").expect("A valid identifier.")));
        assert_eq!(package_of_attribute(compartment.xml_element(), "id"), None);
        assert_eq!(compartment.id().get().as_str(), "c");
    }

    /// A package class whose package declares no `id` or no `name` keeps the core attribute of
    /// `SBase` for it, rather than a package attribute its rules would reject: a `functionTerm` has
    /// neither `qual:id` nor `qual:name`, and a `speciesGlyph` has `layout:id` but no `layout:name`.
    #[test]
    fn a_package_class_without_an_identity_attribute_keeps_the_core_one() {
        let sbml = document();
        let term = attached::<crate::qual::FunctionTerm>(&sbml);
        SBase::id(&term).set(Some(&SId::try_from("f").expect("A valid identifier.")));
        SBase::name(&term).set(Some(&"F".to_string()));
        assert_eq!(package_of_attribute(term.xml_element(), "id"), None);
        assert_eq!(package_of_attribute(term.xml_element(), "name"), None);
        assert_eq!(
            SBase::id(&term).get().map(String::from),
            Some("f".to_string())
        );

        let glyph = attached::<SpeciesGlyph>(&sbml);
        SBase::id(&glyph).set(Some(&SId::try_from("g").expect("A valid identifier.")));
        SBase::name(&glyph).set(Some(&"G".to_string()));
        assert_eq!(
            package_of_attribute(glyph.xml_element(), "id"),
            Some("layout")
        );
        assert_eq!(package_of_attribute(glyph.xml_element(), "name"), None);
        assert_eq!(SBase::name(&glyph).get().as_deref(), Some("G"));
    }

    /// A read accepts the unprefixed attribute on a package element too, as the package class's own
    /// accessor does: a document that writes `id` rather than `qual:id` is still read.
    #[test]
    fn the_sbase_identifier_reads_an_unprefixed_package_identifier() {
        let sbml = Sbml::read_str(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
                     xmlns:qual="http://www.sbml.org/sbml/level3/version1/qual/version1" qual:required="true">
                 <model id="m">
                   <qual:listOfQualitativeSpecies>
                     <qual:qualitativeSpecies id="plain" qual:compartment="c" qual:constant="false"/>
                     <qual:qualitativeSpecies qual:id="prefixed" qual:compartment="c" qual:constant="false"/>
                   </qual:listOfQualitativeSpecies>
                 </model>
               </sbml>"#,
        )
        .expect("The test document is well-formed XML.");
        let ids = sbml
            .root()
            .recursive_child_elements()
            .into_iter()
            .filter(|it| it.tag_name() == "qualitativeSpecies")
            .map(|it| {
                SBase::id(&QualitativeSpecies::from(it))
                    .get()
                    .map(|id| id.to_string())
            })
            .collect::<Vec<_>>();
        assert_eq!(
            ids,
            [Some("plain".to_string()), Some("prefixed".to_string())]
        );
    }

    /// A rejected identifier states the pattern it fails, so a caller does not have to
    /// explain the syntax itself: the error names the value, the regular expression and
    /// the first-character rule.
    #[test]
    fn a_rejected_sid_error_states_the_pattern() {
        let error = SId::try_from("1bad").expect_err("`1bad` starts with a digit.");
        assert!(error.contains("1bad"), "the error names the value: {error}");
        assert!(
            error.contains("^[a-zA-Z_][a-zA-Z0-9_]*$"),
            "the error states the pattern: {error}"
        );
        assert!(
            error.contains("start with a letter or an underscore"),
            "the error explains the first character: {error}"
        );
        assert_eq!(
            SId::try_from("_ok1")
                .expect("an underscore start is valid")
                .as_str(),
            "_ok1"
        );
    }
    /// The model of the test document, for the content setters below.
    fn the_model(sbml: &Sbml) -> crate::core::Model {
        sbml.model().get().expect("the test document has a model")
    }

    /// An unprefixed XHTML fragment is written in the XHTML namespace, declared on the
    /// content element itself: the `<notes>` element keeps its SBML namespace, and the
    /// serialized document parses back with the `<p>` in XHTML.
    #[test]
    fn set_notes_from_xhtml_places_unprefixed_content_in_the_xhtml_namespace() {
        let sbml = document();
        let model = the_model(&sbml);
        model
            .set_notes_from_xhtml("<p>Hello <b>world</b>.</p>")
            .expect("well-formed XHTML content");

        let notes = SBase::notes(&model)
            .get()
            .expect("the notes child was written");
        assert_eq!(
            notes.namespace_url(),
            "http://www.sbml.org/sbml/level3/version1/core"
        );
        let paragraph = notes.child_elements().remove(0);
        assert_eq!(paragraph.namespace_url(), "http://www.w3.org/1999/xhtml");

        let written = sbml.to_xml_string().expect("the document writes");
        assert!(
            written.contains(r#"<p xmlns="http://www.w3.org/1999/xhtml">"#),
            "{written}"
        );
        let reparsed = Sbml::read_str(&written).expect("the written document parses back");
        let notes = SBase::notes(&the_model(&reparsed))
            .get()
            .expect("the reparsed notes");
        assert_eq!(
            notes.child_elements()[0].namespace_url(),
            "http://www.w3.org/1999/xhtml"
        );
    }

    /// A second write replaces the first notes child instead of adding a sibling, a
    /// complete `<notes>` element is accepted as the source, and prefixed content keeps
    /// its own declaration.
    #[test]
    fn set_notes_from_xhtml_replaces_and_accepts_a_complete_notes_element() {
        let sbml = document();
        let model = the_model(&sbml);
        model
            .set_notes_from_xhtml("<p>first</p>")
            .expect("well-formed XHTML content");
        model
            .set_notes_from_xhtml(
                r#"<notes><xhtml:p xmlns:xhtml="http://www.w3.org/1999/xhtml">second</xhtml:p></notes>"#,
            )
            .expect("a complete notes element is a valid source");

        let notes = model
            .xml_element()
            .child_elements_filtered(|it| it.tag_name() == "notes");
        assert_eq!(notes.len(), 1, "one notes child, replaced in place");
        assert_eq!(notes[0].text_content(), "second");
        assert!(sbml
            .to_xml_string()
            .expect("the document writes")
            .contains(r#"xmlns:xhtml="http://www.w3.org/1999/xhtml""#));
    }

    /// A malformed notes source is an error and leaves the document as it was.
    #[test]
    fn set_notes_from_xhtml_rejects_malformed_source_without_changing_the_document() {
        let sbml = document();
        let model = the_model(&sbml);
        model
            .set_notes_from_xhtml("<p>kept</p>")
            .expect("well-formed XHTML content");
        let before = sbml.to_xml_string().expect("the document writes");

        assert!(model.set_notes_from_xhtml("<p>unclosed").is_err());
        assert_eq!(sbml.to_xml_string().expect("the document writes"), before);
    }

    /// An annotation source is cloned into the document with its namespaces declared
    /// where they are first used, and a no-namespace `<annotation>` is written in the
    /// document's core namespace.
    #[test]
    fn set_annotation_from_xml_clones_the_subtree_with_its_namespaces() {
        let sbml = document();
        let model = the_model(&sbml);
        model
            .set_annotation_from_xml(
                r#"<annotation><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
                     <rdf:Description rdf:about="urn:x"/>
                   </rdf:RDF></annotation>"#,
            )
            .expect("well-formed annotation source");

        let annotation = SBase::annotation(&model)
            .get()
            .expect("the annotation child was written");
        assert_eq!(
            annotation.namespace_url(),
            "http://www.sbml.org/sbml/level3/version1/core"
        );
        let written = sbml.to_xml_string().expect("the document writes");
        assert!(
            written.contains(r#"xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#""#),
            "{written}"
        );
        assert!(
            !written.contains("<annotation xmlns="),
            "the ancestor declares the core namespace: {written}"
        );
        let reparsed = Sbml::read_str(&written).expect("the written document parses back");
        let annotation = SBase::annotation(&the_model(&reparsed))
            .get()
            .expect("the reparsed annotation");
        assert_eq!(annotation.child_elements()[0].tag_name(), "RDF");

        model
            .set_annotation_from_xml(
                r#"<annotation><foo xmlns="https://example.org/foo"><bar/></foo></annotation>"#,
            )
            .expect("a no-namespace annotation root is accepted");
        assert_eq!(
            SBase::annotation(&model)
                .get()
                .expect("the annotation child was replaced")
                .namespace_url(),
            "http://www.sbml.org/sbml/level3/version1/core"
        );
    }

    /// A no-namespace child of a cloned annotation or notes stays in no namespace:
    /// the default the walk declares on the root does not leak into it on re-parsing.
    #[test]
    fn a_no_namespace_child_stays_in_no_namespace() {
        let sbml = document();
        let model = the_model(&sbml);
        model
            .set_annotation_from_xml("<annotation><foo><bar/></foo></annotation>")
            .expect("a no-namespace annotation root is accepted");
        let written = sbml.to_xml_string().expect("the document writes");
        assert!(written.contains(r#"<foo xmlns="">"#), "{written}");
        let reparsed = Sbml::read_str(&written).expect("the written document parses back");
        let annotation = SBase::annotation(&the_model(&reparsed))
            .get()
            .expect("the reparsed annotation");
        assert_eq!(annotation.child_elements()[0].namespace_url(), "");
        assert_eq!(
            annotation.child_elements()[0].child_elements()[0].namespace_url(),
            ""
        );

        // A child that declares `xmlns=""` itself keeps its no-namespace reading
        // through the XHTML-default wrapping of a complete `<notes>` source.
        model
            .set_notes_from_xhtml(r#"<notes><foo xmlns=""/></notes>"#)
            .expect("a complete notes element is accepted");
        let written = sbml.to_xml_string().expect("the document writes");
        let reparsed = Sbml::read_str(&written).expect("the written document parses back");
        let notes = SBase::notes(&the_model(&reparsed))
            .get()
            .expect("the reparsed notes");
        assert_eq!(notes.child_elements()[0].namespace_url(), "");
    }

    /// A complete `<notes>` source reads unprefixed, undeclared content as XHTML,
    /// exactly like a fragment: the `<p>` is in the XHTML namespace after the
    /// document is written and reparsed (rule `10801`), and the written `<notes>`
    /// carries no namespace declaration of its own.
    #[test]
    fn a_complete_notes_source_reads_unprefixed_content_as_xhtml() {
        let sbml = document();
        let model = the_model(&sbml);
        model
            .set_notes_from_xhtml("<notes><p>content</p></notes>")
            .expect("a complete notes element is accepted");
        let written = sbml.to_xml_string().expect("the document writes");
        assert!(!written.contains("<notes xmlns="), "{written}");
        let reparsed = Sbml::read_str(&written).expect("the written document parses back");
        let notes = SBase::notes(&the_model(&reparsed))
            .get()
            .expect("the reparsed notes");
        assert_eq!(
            notes.child_elements()[0].namespace_url(),
            "http://www.w3.org/1999/xhtml"
        );

        model
            .set_notes_from_xhtml(
                r#"<notes xmlns="http://www.sbml.org/sbml/level3/version1/core"><p>core</p></notes>"#,
            )
            .expect("a core-namespaced notes element is accepted");
        let reparsed = Sbml::read_str(&sbml.to_xml_string().expect("the document writes"))
            .expect("the written document parses back");
        let notes = SBase::notes(&the_model(&reparsed))
            .get()
            .expect("the reparsed notes");
        assert_eq!(
            notes.child_elements()[0].namespace_url(),
            "http://www.w3.org/1999/xhtml"
        );

        // A prefix declared only on the source `<notes>` root survives the
        // re-wrapping of its children.
        model
            .set_notes_from_xhtml(r#"<notes xmlns:foo="urn:foo"><foo:bar/></notes>"#)
            .expect("a prefix declared on the source root is carried over");
        let reparsed = Sbml::read_str(&sbml.to_xml_string().expect("the document writes"))
            .expect("the written document parses back");
        let notes = SBase::notes(&the_model(&reparsed))
            .get()
            .expect("the reparsed notes");
        assert_eq!(notes.child_elements()[0].namespace_url(), "urn:foo");
    }

    /// A source whose root is not an `<annotation>` element in the core namespace or in
    /// no namespace is refused, and the document is left unchanged.
    #[test]
    fn set_annotation_from_xml_rejects_a_non_annotation_root() {
        let sbml = document();
        let model = the_model(&sbml);
        let before = sbml.to_xml_string().expect("the document writes");
        assert!(model.set_annotation_from_xml("<foo/>").is_err());
        assert!(model
            .set_annotation_from_xml(r#"<annotation xmlns="http://www.w3.org/1998/Math/MathML"/>"#)
            .is_err());
        assert!(model.set_annotation_from_xml("<annotation>").is_err());
        assert_eq!(sbml.to_xml_string().expect("the document writes"), before);
    }
}
