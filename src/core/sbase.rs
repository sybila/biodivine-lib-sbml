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
    Namespace, NS_ARRAYS, NS_COMP, NS_DISTRIB, NS_DYN, NS_HTML, NS_MATHML, NS_REQ, NS_SBML_CORE,
};
use crate::core::validation::{
    matches_sboterm_pattern, matches_sid_pattern, matches_xml_id_pattern,
};
use crate::distrib::Uncertainty;
use crate::req::ChangedMath;
use crate::xml::{
    Document, OptionalChild, OptionalSbmlChild, OptionalSbmlProperty, RequiredSbmlChild,
    RequiredSbmlProperty, XmlElement, XmlList, XmlPropertyType, XmlWrapper,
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
            Err(format!("ID '{value}' does not represent a valid SId."))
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
    fn id(&self) -> OptionalSbmlProperty<'_, SId> {
        self.optional_sbml_property("id")
    }

    /// The `name` attribute of this object: a human-readable name that carries no semantics.
    fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_sbml_property("name")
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

    /// The `annotation` child of this object: machine-readable content of a tool or a package.
    fn annotation(&self) -> OptionalSbmlChild<'_, XmlElement> {
        self.optional_sbml_child("annotation")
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
    /// `dyn-10318`), and the crate does not report consistency rules.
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

    /// Create an instance of [OptionalChild] with the given `name` and using the HTML namespace.
    #[inline(always)]
    fn optional_html_child<T: XmlWrapper>(&self, name: &'static str) -> OptionalChild<'_, T> {
        OptionalChild::new(self.xml_element(), name, NS_HTML)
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
    /// identifier, as a wrapper of the type `E`.
    ///
    /// The search matches the attribute on elements of every kind, and the wrapper type is not
    /// verified to fit the element found: an identifier that (against the specification, which
    /// makes the `id`s of a model unique across its objects) names an element of another kind
    /// yields a wrapper of *that* element. The validation reference checks resolve their
    /// references through the shared `check_reference` helper of `crate::validation` instead, so
    /// this typed convenience serves the object model's tests.
    #[cfg_attr(not(test), allow(dead_code))]
    fn find_by_sid<E: SBase>(&self, id: &SId) -> Option<E> {
        let element = self.find_element_by_sid(id)?;
        Some(E::from(element))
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

    /// Find the first element of the containing document whose attribute `attribute` holds
    /// `value`, or `None` if no element has it.
    ///
    /// The attribute is matched by local name only, so it matches in every namespace: whether
    /// an extension's attribute of the same local name should count is not a question the two
    /// lookups above need answered, because the core `id` and `metaid` are unqualified.
    fn find_element_by_attribute(&self, attribute: &str, value: &str) -> Option<XmlElement> {
        let root = self.xml_element().document().root()?;

        root.descendant_elements()
            .into_iter()
            .find(|child| {
                child
                    .attributes_with_local_name(attribute)
                    .iter()
                    .any(|(_name, attr)| attr.as_str() == value)
            })
            .map(XmlElement::new)
    }
}

/// `SbmlUtils` (a crate-internal helper trait) is implemented for all types that implement
/// [SBase].
impl<T: SBase> SbmlUtils for T {}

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
