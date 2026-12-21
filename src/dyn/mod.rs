//! The **Dynamic Structures** package (`dyn`): the [`DynElement`] references with which an event
//! names the objects it applies to, and the [spatial components](crate::dyn::SpatialComponent) that
//! place a compartment's participants on a coordinate axis, plus the
//! [`cboTerm`](crate::core::SBase::cbo_term) every object may carry.
//!
//! ## Overview
//!
//! An SBML event applies to the whole model unless the document says otherwise; this package says
//! otherwise. An event names the objects it changes, one [`DynElement`] per
//! object, and a compartment places its participants on a grid with one
//! [`SpatialComponent`] per axis, whose value is a parameter of the
//! model. The package also gives every object a Cell Behavior Ontology term, which is the one part of
//! it that any SBML object may carry.
//!
//! This page adapts the draft *SBML Level 3 Package Specification for Dynamic Structures, Version 1*,
//! Version 1 Release 0.1 (the specification sources in the checkout name no authors); the text is
//! reused with the permission of the SBML Editors, whose full attribution is on the [crate root](crate).
//!
//! ## Example
//!
//! Read the coordinates of a moving cell.
//! [Related SBML model](https://github.com/sybila/biodivine-lib-sbml/blob/main/test-inputs/dyn/spatial-components.xml)
//!
//! ```rust
//! use biodivine_lib_sbml::core::SBase;
//! use biodivine_lib_sbml::r#dyn::SpatialComponent;
//! use biodivine_lib_sbml::xml::{OptionalXmlChild, OptionalXmlProperty};
//! use biodivine_lib_sbml::Sbml;
//!
//! let document = Sbml::read_str(r#"
//! <sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
//!       xmlns:dyn="http://www.sbml.org/sbml/level3/version1/dyn/version1" dyn:required="true">
//!   <model>
//!     <listOfCompartments>
//!       <compartment id="cell" constant="true" dyn:cboTerm="http://example.org/cell">
//!         <dyn:listOfSpatialComponents>
//!           <dyn:spatialComponent dyn:spatialIndex="cartesianX" dyn:variable="posX"/>
//!           <dyn:spatialComponent dyn:spatialIndex="cartesianY" dyn:variable="posY"/>
//!           <dyn:spatialComponent dyn:spatialIndex="cartesianZ" dyn:variable="posZ"/>
//!         </dyn:listOfSpatialComponents>
//!       </compartment>
//!     </listOfCompartments>
//!     <listOfParameters>
//!       <parameter id="posX" constant="false" value="0"/>
//!       <parameter id="posY" constant="false" value="1"/>
//!       <parameter id="posZ" constant="false" value="2"/>
//!     </listOfParameters>
//!   </model>
//! </sbml>"#).unwrap();
//! # assert!(document.validate().unwrap().is_empty());
//! let model = document.model().get().expect("The example has a model");
//! let compartment = model.compartments().get().expect("compartments").get(0);
//! let components = compartment.spatial_components().get().expect("spatial components");
//! assert_eq!(components.len(), 3);
//!
//! // Each component names an axis and the parameter that is its coordinate.
//! let component: SpatialComponent = components.get(1);
//! assert_eq!(component.spatial_index().get(), Some("cartesianY".to_string()));
//! assert_eq!(component.variable().get().expect("an axis").to_string(), "posY");
//! assert!(component.id().get().is_none());
//!
//! // The ontology term is the part of the package any object may carry.
//! assert!(compartment.cbo_term().get().is_some());
//! ```
//!
//! ## Rule coverage
//!
//! Which of the package's rules this crate reports, and which it does not, is [the package's row on
//! the coverage page](crate::documentation::package_coverage#package-dyn). One rule of the appendix
//! is another package's: the extension of `SBase` with `dyn:cboTerm` is stated as `comp-20101`, whose
//! crate descriptor is comp's rule that an object derived from `SBase` carries at most one
//! `listOfReplacedElements`, so a document is never reported under it, and the permission it grants
//! is honoured by the attribute tables instead.
//!
//! ## Gaps
//!
//!  * **The ontology is not resolved.** A `dyn:cboTerm` is read as the URI string the specification
//!    writes, and which term suits which class is a family of consistency rules the crate does not
//!    report.
//!  * **An axis is a spelling, not an enumeration.** `SpatialComponent::spatial_index` answers the
//!    document's value, so an axis the specification does not name is representable and is reported
//!    under the package's own rule; a consumer that switches on the axis compares the string.
//!  * **The package is a draft, and the rules are checked against the documents the specification
//!    ships.** No document of the compiled corpus binds the package, so a released specification,
//!    not a design decision, is what would change this module.
//!
//! ## Where to read next
//!
//! Read [`DynElement`] first, then
//! [`SpatialComponent`]: they are the two halves of the package, and
//! [`SBase::cbo_term`] is the part any object may carry.
//! [`Event::dyn_elements`](crate::core::Event::dyn_elements) and [`Compartment`](crate::core::Compartment)
//! are the two core classes the package extends, and [`crate::groups`] and [`crate::comp`] are the packages
//! the specification's own examples pair it with.
//!
//! ## Outside this crate
//!
//! The book chapter on the packages of SBML is `biodivine-book/src/sbml/levels-versions-and-packages.md`, and
//! what a package may add to `SBase` is `biodivine-book/src/sbml/the-object-model.md`.
//!
//! ## The rules this module reports
//!
//! ### The draft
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
//! | the rule is a consistency (`should`) rule | `dyn-10301`, `dyn-10302`, `dyn-10303`, `dyn-10304`, `dyn-10305`, `dyn-10306`, `dyn-10307`, `dyn-10308`, `dyn-10309`, `dyn-10310`, `dyn-10311`, `dyn-10312`, `dyn-10313`, `dyn-10314`, `dyn-10315`, `dyn-10316`, `dyn-10317`, `dyn-10318` | the Cell Behavior Ontology, which the crate does not carry and which no document of the corpus binds: these eighteen are the CBO ontology recommendations for each class of object that may carry a `dyn:cboTerm`. The crate reports the consistency rules of the other packages (the SBO-branch family, the unit-consistency family, `groups-20312`, ...), so what is missing here is the ontology, not the mechanism |
//! | the dimension of the rule cannot be established from the document | `dyn-20505` | the rule states the order in which the `dyn:spatialIndex` values of a compartment's `listOfSpatialComponents` must stand "for 1-dimensional cases ... for 2-dimensional cases ... for 3-dimensional cases", but it does not say where the dimension comes from: the package's prose (its `spatialIndex` attribute section) defines the system's dimension by the number of position components the list holds, while the compartment's core `spatialDimensions` attribute states a dimension independently of them, and the two can disagree. The suite has no document for the rule, and libSBML 5.22 does not interpret the dyn package at all (it reports that the package's information "will be saved but cannot be interpreted"), so neither the suite nor the reference implementation adjudicates between the readings; the crate reports the reading that reports less, which is nothing, and records the rule here |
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
//! descriptor for `comp-20101` is comp's rule that an object derived from `SBase` carries at most
//! one `listOfReplacedElements`, so a dyn document is never reported under it. The rule is
//! permission-shaped as well: no document can violate "may contain".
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
//!
//! ### Where a wrong-namespace attribute or child is reported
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
//!
//! ### The `SpatialKind` values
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
//! Rule `dyn-20505` (a consistency rule, recorded as not checked) says a one-dimensional
//! compartment uses `cartesianX` alone, a two-dimensional one `cartesianX` and `cartesianY`, and a
//! three-dimensional one all three. The crate reads the values but does not compare them with
//! anything: the rule does not say whether the compartment's dimension is the number of position
//! components the list holds or the compartment's `spatialDimensions` attribute, the two can
//! disagree, no suite document states the report, and libSBML does not interpret the dyn package
//! at all - so the reading the crate could implement would be one nothing adjudicates, and the
//! crate reports nothing rather than a report it cannot ground (see the table above).
//!
//!
//! ### The `<sbml>` declaration, clause by clause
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
//!

// The names the documentation above links to without a path, imported for the documentation build
// alone (see the comment on the `#[cfg(doc)]` imports of `src/lib.rs`).
#[cfg(doc)]
use crate::core::SBase;

mod dyn_element;
mod spatial_component;
pub(crate) mod validation;

pub use dyn_element::DynElement;
pub use spatial_component::SpatialComponent;

#[cfg(test)]
mod tests;
