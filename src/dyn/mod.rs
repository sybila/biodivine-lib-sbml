//! The **Dynamic Structures** package (`dyn`): which objects an event applies to, and where a
//! compartment's participants are.
//!
//! A core SBML model says what happens, but it has two gaps when a model describes a cell. An event
//! affects every object of the model that its trigger and assignments mention and nothing says which
//! *other* objects it concerns (a cell divides, so a group of species is involved); and a compartment
//! is a volume with a size, with no notion of a position inside it. The Dynamic Structures package
//! adds one answer to each gap, and a third extension that classifies any object with a Cell Behavior
//! Ontology term:
//!
//! | the package adds | to | read with |
//! | --- | --- | --- |
//! | a list of the objects an event applies to, and a boolean that says whether it applies to all | `<event>` | [`Event::dyn_elements`](crate::core::Event::dyn_elements), [`Event::apply_to_all`](crate::core::Event::apply_to_all) |
//! | a list of the participants a compartment places on coordinate axes | `<compartment>` | [`Compartment::spatial_components`](crate::core::Compartment::spatial_components) |
//! | a Cell Behavior Ontology term on any object | every object derived from `SBase` | [`SBase::cbo_term`] |
//!
//! ## The draft
//!
//! This package is a **draft**, and the one document that defines it says so: the schema header is
//! "current schema reflects Dyn Specification Version 1 Release 0.1 XX Oct 2014"
//! (`RelaxNG/sbml-dyn/sbml-dyn.rng`), and the specification's introduction still carries the note
//! "NEED THE URL TO UPLOADED PROPOSAL" (`sbml-level-3/version-1/dyn/spec/intro.tex`). Nothing in the
//! checkout revises it, there is no Level 3 Version 2 schema beside the Level 3 Version 2 appendix,
//! and no document of the compiled corpus binds the package at all, so every rule below is checked
//! against the documents the specification ships and against documents the crate's tests build. The
//! reason to revisit the module is a released specification, not a design decision.
//!
//! ## The object model
//!
//! | type | element | where it lives | what it is |
//! | --- | --- | --- | --- |
//! | [`DynElement`](crate::dyn::DynElement) | `<dyn:dynElement>` | `<dyn:listOfDynElements>` of an event | one object the event applies to, named by `dyn:idRef` or by `dyn:metaIdRef` |
//! | [`SpatialComponent`](crate::dyn::SpatialComponent) | `<dyn:spatialComponent>` | `<dyn:listOfSpatialComponents>` of a compartment | one parameter of the model, the axis it is a coordinate of, and the component's own identifier and name |
//!
//! The package's two containers are handed out as lists rather than as types of their own, which is
//! the crate's convention for every `listOf*` element:
//!
//! | container | accessor | holds |
//! | --- | --- | --- |
//! | `<dyn:listOfDynElements>` | [`Event::dyn_elements`](crate::core::Event::dyn_elements) | [`DynElement`](crate::dyn::DynElement) |
//! | `<dyn:listOfSpatialComponents>` | [`Compartment::spatial_components`](crate::core::Compartment::spatial_components) | [`SpatialComponent`](crate::dyn::SpatialComponent) |
//!
//! ## Reading a model that places its participants
//!
//! ```
//! use biodivine_lib_sbml::core::{Compartment, SBase};
//! use biodivine_lib_sbml::r#dyn::SpatialComponent;
//! use biodivine_lib_sbml::xml::{OptionalXmlChild, OptionalXmlProperty, XmlList};
//! use biodivine_lib_sbml::Sbml;
//!
//! // The smallest of the fixtures: one compartment and three axes. The specification's own
//! // lattice example is the larger one, `test-inputs/dyn/dyn-example-lattice.xml`.
//! let document = Sbml::read_path("test-inputs/dyn/spatial-components.xml")
//!     .expect("The example is a readable document.");
//! let model = document.model().get().expect("The example has a model");
//! let compartment = model.compartments().get().expect("The example has compartments").get(0);
//!
//! // One list of components, three of them, one per Cartesian axis.
//! let components = compartment
//!     .spatial_components()
//!     .get()
//!     .expect("The compartment places its participants");
//! assert_eq!(components.len(), 3);
//!
//! // Each component is a parameter of the model and an axis, and nothing else is required.
//! let component: SpatialComponent = components.get(1);
//! assert_eq!(component.spatial_index().get(), Some("cartesianY".to_string()));
//! assert_eq!(component.variable().get().expect("The axis names a parameter").to_string(), "posY");
//! assert!(component.id().get().is_none());
//!
//! // The same extension point on any object: the ontology term of the compartment.
//! assert!(compartment.cbo_term().get().is_some());
//! ```
//!
//! The example reads values with `OptionalXmlProperty::get`, which panics when the attribute is
//! absent; a document may omit any of them, and `get()` on the accessor itself answers `None`. The
//! first component carries `dyn:id` and `dyn:name` and the other two do not, which is the shape the
//! package's rules permit: `dyn:id` and `dyn:name` are optional on a `spatialComponent`, and only
//! `dyn:spatialIndex` and `dyn:variable` are required.
//!
//! A document that names the objects of an event instead of applying to all of them attaches a
//! `dynElement` per object; `test-inputs/dyn/dyn-example2-with-groups.xml` is the specification's own
//! example of that, and [`crate::core::Event::dyn_elements`] is what reads it.
//!
//! ## Which of the package's rules are checked
//!
//! The package's validation appendix (`sbml-level-3/version-1/dyn/spec/apdx-validation.tex`) states
//! **50** rules. This crate reports **24** of them under their own ids and does not check the other
//! 26. One of the 26 is the appendix's borrowed id `comp-20101`, which belongs to the Hierarchical
//! Model Composition package. The tables below are the maintained statement of the gap, and
//! `the_rule_lists_add_up` fails when a rule moves from one bucket to another without this page
//! moving with it.
//!
//! ### The 24 rules reported under their own ids
//!
//! | what the rules are about | rules | where the check lives |
//! | --- | --- | --- |
//! | the declaration of the package on the `<sbml>` container | `dyn-10201` (the attribute is present), `dyn-10202` (its value is a boolean), `dyn-10203` (its value is `true`) | the document pass (presence) and the value-rule table (both values) |
//! | the attributes an event permits | `dyn-20201`, `dyn-20202` (`dyn:applyToAll` is a boolean) | the package-attribute table (`dyn-20201`) and the value-rule table (`dyn-20202`) |
//! | the children an event permits, and the child it permits at most once | `dyn-20203` (at most one `listOfDynElements`), `dyn-20205` (the container holds only `dynElement`), `dyn-20206` (the container's attribute set) | `ALLOWED_CHILDREN`, `UNIQUE_CHILDREN` and `ALLOWED_ATTRIBUTES` with the rule id in the `tag_to_*_rule_id` maps, and the package-attribute table for the package half of `dyn-20206` |
//! | the attributes and children of a `dynElement` | `dyn-20301` (its core attributes), `dyn-20302` (one and exactly one reference, plus the permitted package set), `dyn-20303` (its core children) | the element tables (the core halves), the package-attribute table (the package half of `dyn-20302`) and the document pass (the sum) |
//! | the references of a `dynElement` | `dyn-20304` (`dyn:idRef` is an `SIdRef`), `dyn-20305` (`dyn:metaIdRef` is an `IDREF`), `dyn-20306` (`dyn:idRef` names an object of the model), `dyn-20307` (`dyn:metaIdRef` names an existing `metaid`) | the value-rule table (the two syntaxes) and the document pass (the two resolutions) |
//! | the spatial list of a compartment | `dyn-20401` (at most one list), `dyn-20402` (a present list is not empty), `dyn-20403` (it holds only `spatialComponent`), `dyn-20404` (its attribute set) | `UNIQUE_CHILDREN`, `REQUIRED_CHILDREN`, `ALLOWED_CHILDREN` and `ALLOWED_ATTRIBUTES` with the `tag_to_*_rule_id` maps, and the package-attribute table for the package half of `dyn-20404` |
//! | the attributes and children of a `spatialComponent` | `dyn-20501` (the two required attributes, plus the permitted package set), `dyn-20503` (its core children) | `REQUIRED_ATTRIBUTES` with the `tag_to_attribute_rule_id` map, the package-attribute table, and `ALLOWED_CHILDREN` |
//! | the values of the two required attributes | `dyn-20504` (`dyn:spatialIndex` is one of nine values), `dyn-20506` (`dyn:variable` is an `SIdRef`), `dyn-20508` (`dyn:variable` names a parameter that is not constant) | the value-rule table (the first two) and the document pass (the third) |
//!
//! ### The 26 rules this crate does not check, and why
//!
//! | reason | rules | what a check would need |
//! | --- | --- | --- |
//! | the rule is about the declaration of the namespace itself | `dyn-10101`, `dyn-10102` | nothing to add here: the crate reports core rule 10102 for an element in a namespace no specification defines, and resolves the declaration through [`Sbml::declared_package_prefix`](crate::Sbml::declared_package_prefix) |
//! | the rule is a consistency (`should`) rule | `dyn-10301`, `dyn-10302`, `dyn-10303`, `dyn-10304`, `dyn-10305`, `dyn-10306`, `dyn-10307`, `dyn-10308`, `dyn-10309`, `dyn-10310`, `dyn-10311`, `dyn-10312`, `dyn-10313`, `dyn-10314`, `dyn-10315`, `dyn-10316`, `dyn-10317`, `dyn-10318`, `dyn-20505` | the crate reports no consistency rule for any package: the first eighteen are the CBO ontology recommendations for each class of object that may carry a `dyn:cboTerm`, and `dyn-20505` is the order in which a compartment's `dyn:spatialIndex` values must stand |
//! | the value is an `xs:anyURI` (spelled `CBOTerm`), so no XML text violates it | `dyn-20102` | the specification's "Primitive data types" section defines `CBOTerm` as following "the syntax defined for the `anyURI` data type" (`syntax.tex`) and gives full URIs as its valid examples, which is what both of its example documents write. A check would need a URI parser that refuses no string the specification admits, and the crate has none; the same decision as `comp-10311`, `comp-20307` and `comp-20309` |
//! | the rule is permission-shaped: no document can violate it | `dyn-20204` (the container "is optional, and it may contain 0 or more" objects), `dyn-20502` (a `spatialComponent` "may have the optional ... attributes `metaid` and `sboTerm`") | nothing to check. For `dyn-20204` the crate follows the rule rather than the schema's narrower `oneOrMore`, so an event with an empty `listOfDynElements` is legal. `dyn-20502` is the one class whose core attribute set the appendix grants without the "no other attributes" clause its siblings carry, so a core attribute on a `spatialComponent` is reported under core rule 10102 (see the next table) |
//! | the rule states a meaning, not a constraint | `dyn-20507` ("the value of a `dyn:spatialIndex` attribute ... is bound in a Cartesian coordinate system") | a document cannot violate a coordinate-system statement: no attribute of the package names a system |
//! | the id is another package's rule | `comp-20101` | see the paragraph below |
//!
//! ### The rule this crate checks under the id of another package
//!
//! The appendix states the extension of `SBase` with `\validRule{comp-20101}`: "Any object derived
//! from the extended `SBase` class (defined in the Dynamic Structures package) may contain a
//! `dyn:cboTerm` attribute." That id is the Hierarchical Model Composition package's, and the crate's
//! descriptor for `comp-20101` is comp's rule about `comp:required`, so a dyn document is never
//! reported under it. The rule is permission-shaped as well: no document can violate "may contain".
//! It is the one id of the 50 whose `validated-rules.txt` line belongs to another package, which is
//! why the file has no `dyn` line for it and why the unchecked count below includes it.
//!
//! The permission it grants is real, and the crate honours it. `dyn:cboTerm` is accepted on every
//! object, and the check is row-driven: on the classes of this package the `cboTerm` entry of their
//! package-attribute row admits it, and on every other element it is admitted because no dyn
//! package-attribute row exists for that element. An invented `dyn:` attribute on an element that has
//! no dyn row is accepted for the same reason, which is a property of the crate's row-driven check
//! rather than of this package.
//!
//! ## Where a wrong-namespace attribute or child is reported
//!
//! The appendix states the content model of the two containers in one sentence that covers both
//! namespaces, and the content model of the two leaf classes in a sentence about the core namespace
//! only. The crate follows the text, so the four classes do not agree with each other:
//!
//! | element | attribute of the package | attribute of the core | child of the package | child of the core |
//! | --- | --- | --- | --- | --- |
//! | `<dyn:listOfDynElements>` | `dyn-20206` | `dyn-20206` | `dyn-20205` | `dyn-20205` |
//! | `<dyn:dynElement>` | `dyn-20302` | `dyn-20301` | core rule `10102` | `dyn-20303` |
//! | `<dyn:listOfSpatialComponents>` | `dyn-20404` | `dyn-20404` | `dyn-20403` | `dyn-20403` |
//! | `<dyn:spatialComponent>` | `dyn-20501` | core rule `10102` | core rule `10102` | `dyn-20503` |
//!
//! The two `10102` cells are the same choice the Distributions module makes for a stray child of an
//! `UncertSpan`: no rule of the appendix states which elements of the package a `dynElement` or a
//! `spatialComponent` may contain, and none states that a `spatialComponent` may carry no core
//! attribute besides the two it grants, so a report under a package id would name a requirement the
//! specification does not state. Core rule 10102 forbids an element or an attribute the document does
//! not permit, which is what the report says.
//!
//! ## The `SpatialKind` values
//!
//! Rule `dyn-20504` names the nine values of `dyn:spatialIndex`, and the crate compares the value
//! without regard to case, so the rule accepts `CARTESIANX` as well as `cartesianX`:
//!
//! | axis | values |
//! | --- | --- |
//! | position | `cartesianX`, `cartesianY`, `cartesianZ` |
//! | rotation | `alpha`, `beta`, `gamma` |
//! | force, when the participant moves | `F_x`, `F_y`, `F_z` |
//!
//! Rule `dyn-20505` (a consistency rule, so not reported) says a one-dimensional compartment uses
//! `cartesianX` alone, a two-dimensional one `cartesianX` and `cartesianY`, and a three-dimensional
//! one all three; the crate reads the values but does not compare them with the compartment's
//! `spatialDimensions`.
//!
//! ## The `<sbml>` declaration, clause by clause
//!
//!  * **the attribute must be present** (rule `dyn-10201`): checked by the document pass for a
//!    document that declares the namespace, so a document that declares Dynamic Structures and omits
//!    `dyn:required` earns a report rather than silence;
//!  * **the value must be a boolean** (rule `dyn-10202`) and **must be `true`** (rule `dyn-10203`):
//!    two rows of the value-rule table, applied by the same pass. The partition between them is the
//!    type: a value that is not a boolean is reported under `dyn-10202` and a well-formed boolean
//!    that is not `true` under `dyn-10203`, so one mistake is reported once. A document may not
//!    declare the package optional, which is what makes it one of the packages [`crate::req`] cannot
//!    vouch for: a `changedMath` that names Dynamic Structures and calls it optional violates both
//!    `req-20205` and `dyn-10203`.
//!
//! ## What the package does not type
//!
//! The Cell Behavior Ontology is a vocabulary of its own, and the crate reads a `dyn:cboTerm` as the
//! URI string the specification writes rather than resolving it: which term is appropriate for which
//! class is `dyn-10301` to `dyn-10318`, all consistency rules, and the ontology is not part of this
//! checkout.
//!
//! [`SpatialComponent::spatial_index`](crate::dyn::SpatialComponent::spatial_index) answers the
//! document's spelling of the value rather than a Rust enumeration, so a tenth axis is representable
//! and reported under `dyn-20504`. A consumer that switches on the axis compares the string.
//!
//! ## Where to read next
//!
//! The specification is *SBML Level 3 Package Specification for Dynamic Structures, Version 1*
//! (`sbml-level-3/version-1/dyn/spec/`, `sbml-dyn-v1-rel0.1.pdf`). Its "Proposed syntax and
//! semantics" section is the whole of the class model: "Primitive data types" defines `CBOTerm` and
//! `SpatialKind`, "The extended `SBase` abstract class" the ontology term, "The extended `Event`
//! object" the list of objects and `dyn:applyToAll`, "The `DynElement` class" the reference, and
//! "The extended `Compartment` object" with "The `SpatialComponent` class" the spatial half. "The
//! Cell Behavior Ontology and the `cboTerm` attribute" is where the ontology and its use are
//! described, and "Examples" holds the three documents: a single cell with dynamic events, a
//! lattice model that uses the spatial half together with the Hierarchical Model Composition
//! package, and a cell whose event names a `groups` group.
//!
//! The copies the tests read are in `test-inputs/dyn/`, with their source, their SHA-256 and what
//! each one exercises in `test-inputs/README.md`: the two schema test-data documents, the second and
//! the third example of `examples.tex`, and a small hand-written document that is the module page's
//! example.
//!
//! For the crate, [`crate::core::SBase`] is the type the package extends, [`crate::core::Event`] and
//! [`crate::core::Compartment`] are the two classes it extends, [`crate::groups`] is the package the
//! specification's third example pairs with this one (its `dyn:idRef` names a `groups:id`, which is
//! what the `SId` namespace of a model contains), and [`crate::comp`] is the package its second
//! example pairs it with.

mod dyn_element;
mod spatial_component;
pub(crate) mod validation;

pub use dyn_element::DynElement;
pub use spatial_component::SpatialComponent;

#[cfg(test)]
mod tests;
