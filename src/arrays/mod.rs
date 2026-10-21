//! The **Arrays** package (`arrays`): parameters and objects that stand for a whole array, and the
//! indices that select one element of one.
//!
//! A core SBML model states one number per parameter and one species per compartment. A model of a
//! tissue, a lattice or a discretized gradient needs the same object many times over, with one formula
//! that applies to all of it. The Arrays package gives a model n-dimensional arrays: an object carries
//! a list of **dimensions** (its axes, each with a length taken from a parameter), and a reference to
//! that object says which element it means with a list of **indices** (one formula per axis).
//!
//! | the package adds | to | read with |
//! | --- | --- | --- |
//! | a list of axes, each with a length and a number | every object derived from `SBase` | [`SBase::dimensions`] |
//! | a list of the axes of a reference this object makes | every object derived from `SBase` | [`SBase::indices`] |
//! | an `arrays:required` declaration | the `<sbml>` element | [`Sbml::declared_package_prefix`] |
//! | the MathML elements `vector` and `selector` | the MathML subset | the permitted set of the core rule `10202`, which the crate extends per package |
//!
//! ## The draft, and the ids that are positions
//!
//! This package is a **draft**: the schema header is "current schema reflects Arrays Specification
//! Version 0.3 alpha XX September 2015" (`RelaxNG/sbml-arrays/sbml-arrays.rng`). Its validation
//! appendix (`sbml-level-3/version-1/arrays/spec/apdx-validation.tex`) does not write its rule ids
//! down: it defines a counter and a print macro, and every call prints the counter's current value
//! (`\printValid` is
//! `\validRule{arrays-\arabic{arraysCtr}\addtocounter{arraysCtr}{1}}`). Five `\setcounter` lines, one
//! per subsection, open five number series, and the 44 rules of the appendix are the ids those series
//! produce: `arrays-10101` to `arrays-10102`, `arrays-10201` to `arrays-10213`, `arrays-20101` to
//! `arrays-20116`, `arrays-20201` to `arrays-20205` and `arrays-20301` to `arrays-20308`.
//!
//! **An id is a position, not a label.** Inserting or deleting a rule renumbers the rules after it in
//! its subsection, and because the five bases are literals a revision that adds or removes a subsection
//! moves the bases of the subsections after it. The ids of this module, of the rule table, of
//! `spec-coverage/rules.csv` and of `validated-rules.txt` are therefore tied to one revision of the
//! draft; the compiled document (`sbml-arrays-r0.3a.pdf`) prints the same 44, and
//! `scripts/spec_coverage.py` derives them and fails when the five ranges change shape.
//!
//! ## The object model
//!
//! | type | element | where it lives | what it is |
//! | --- | --- | --- | --- |
//! | [`Dimension`](crate::arrays::Dimension) | `<arrays:dimension>` | `<arrays:listOfDimensions>` of any object | one axis: its number and the parameter that is its length |
//! | [`Index`](crate::arrays::Index) | `<arrays:index>` | `<arrays:listOfIndices>` of any object | one axis of one reference the object makes, and the formula that computes the position |
//!
//! The package's two containers are handed out as lists rather than as types of their own, which is the
//! crate's convention for every `listOf*` element:
//!
//! | container | accessor | holds |
//! | --- | --- | --- |
//! | `<arrays:listOfDimensions>` | [`SBase::dimensions`] | [`Dimension`](crate::arrays::Dimension) |
//! | `<arrays:listOfIndices>` | [`SBase::indices`] | [`Index`](crate::arrays::Index) |
//!
//! Both containers hang off **every** object, which is the widest extension of the package: a species,
//! a parameter, a reaction, a compartment, a rule and a species reference can each be an array, and a
//! reference from one object to another can each be indexed. The package states which objects may not
//! carry them, and rules `arrays-20106` to `arrays-20108` say so.
//!
//! One object the crate accepts and the schema does not is the document root: `<sbml>` is an `SBase`
//! in this crate, so [`SBase::dimensions`] and
//! [`SBase::indices`] read a container on it, while
//! `RelaxNG/sbml-arrays/sbml-arrays.rng` extends `SBase.datatype` and not `sbml.datatype`. Rule
//! `arrays-20107` names nine classes and not the root, so the crate reports nothing there; treat a
//! container on `<sbml>` as a document no interpreter has to read.
//!
//! ## Reading and indexing an array
//!
//! ```
//! use biodivine_lib_sbml::arrays::{Dimension, Index};
//! use biodivine_lib_sbml::core::{SBase, SId};
//! use biodivine_lib_sbml::xml::{OptionalXmlChild, OptionalXmlProperty, XmlList};
//! use biodivine_lib_sbml::Sbml;
//!
//! // The specification's own example: a compartment, three species and a reaction, all arrayed over
//! // one axis whose length is the parameter `n` (100).
//! let document = Sbml::read_path("test-inputs/arrays/arrays-example1.xml")
//!     .expect("The example is a readable document.");
//! let model = document.model().get().expect("The example has a model");
//! let compartment = model.compartments().get().expect("The example has a compartment").get(0);
//!
//! // One axis, numbered 0, whose length is the parameter `n`.
//! let axes = compartment
//!     .dimensions()
//!     .get()
//!     .expect("The compartment is an array");
//! assert_eq!(axes.len(), 1);
//! let axis: Dimension = axes.get(0);
//! assert_eq!(axis.array_dimension().get(), Some(0));
//! assert_eq!(axis.size().get().expect("The axis names its length").to_string(), "n");
//!
//! // The reaction refers to one element of the species array, and the index says which one.
//! let reaction = model.reactions().get().expect("The example has a reaction").get(0);
//! let reactant = reaction.reactants().get().expect("The reaction has reactants").get(0);
//! let index: Index = reactant
//!     .indices()
//!     .get()
//!     .expect("The reactant names one element of the array")
//!     .get(0);
//! assert_eq!(index.array_dimension().get(), Some(0));
//! assert_eq!(
//!     index.referenced_attribute().get().expect("The index names its attribute"),
//!     "species"
//! );
//! // The formula is a `selector` over the arrayed species and the axis identifier `i`.
//! let formula = index.math_node().expect("The index has a formula");
//! assert!(formula.to_string().contains("selector"));
//! ```
//!
//! The example reads values with `OptionalXmlProperty::get`, which panics when the attribute is absent;
//! a document may omit any of them, and `get()` on the accessor itself answers `None`. The formula of an
//! index is read as a typed [`MathNode`](crate::math::MathNode) like every other formula, but the two
//! elements the package adds to MathML are not nodes of that layer: a `selector` or a `vector` appears
//! in a document and validates, and a reader that wants its arguments reads the raw
//! [`XmlElement`] tree.
//!
//! ## Which of the package's rules are checked
//!
//! The appendix states **44** rules. This crate reports **37** of them under their own ids, checks one
//! more under the id of the core rule whose sentence it repeats, and does not check the other 6. The
//! lists in `crate::arrays::tests` and the table below are the maintained statement of the gap, and
//! `the_rule_lists_add_up` fails when a rule moves from one bucket to another without this page moving
//! with it.
//!
//! ### The 44 rules, one by one
//!
//! The second column is the line of `apdx-validation.tex` the rule is printed at. The fourth quotes
//! the rule's own first sentence, so that a reader can check the decision against the requirement
//! rather than against a summary of it.
//!
//! | id | line | family | the rule, in its own words | decision |
//! | --- | --- | --- | --- | --- |
//! | `arrays-10101` | 65 | namespace | "To conform to Version 1 of the Arrays package specification for SBML Level 3, an SBML document must declare the use of the following XML Namespace" | not checked: the declaration policy every package follows |
//! | `arrays-10102` | 70 | namespace | "Wherever they appear in an SBML document, elements and attributes from the Arrays package must be declared either implicitly or explicitly to be in the XML namespace" | not checked: the same policy |
//! | `arrays-10201` | 81 | `<sbml>` | "In all SBML documents using the Arrays package, the SBML object must include a value for the attribute `arrays:required`" | reported by the document pass |
//! | `arrays-10202` | 84 | `<sbml>` | "The value of attribute `arrays:required` on the SBML object must be of the data type `boolean`" | reported by the value-rule table |
//! | `arrays-10203` | 88 | `<sbml>` | "The value of attribute `arrays:required` on the SBML object must be set to `true`" | reported by the value-rule table |
//! | `arrays-10204` | 93 | MathML | "Wherever MathML content appears in an SBML document, the MathML content must be placed within a math element" | checked as core rule `10201`, whose sentence it repeats word for word |
//! | `arrays-10205` | 99 | MathML | "The following is a list of the additional MathML 2.0 elements permitted in the Arrays package: `vector` and `selector`" | not checked: a permission, carried by core rule `10202` |
//! | `arrays-10206` | 112 | MathML | "The first argument of a MathML `selector` must be a MathML `vector` object or a valid identifier to an `SBase` object extended with a list of `Dimension` objects" | reported by the selector checks |
//! | `arrays-10207` | 115 | MathML | "The first argument of a MathML `selector` must have a number of dimensions equal to the number of arguments to the `selector` minus 1" | reported by the selector checks |
//! | `arrays-10208` | 117 | MathML | "The arguments of a MathML `selector` other than the first argument must be statically computable" | reported by the selector checks |
//! | `arrays-10209` | 124 | MathML | "The arguments of a MathML `selector` other than the first argument must be evaluated to a scalar value" | reported by the selector checks |
//! | `arrays-10210` | 127 | MathML | "For each possible value of each `Dimension` `id` ... there should be no array out-of-bounds problems" | not checked: needs an evaluator |
//! | `arrays-10211` | 129 | MathML | "All mathematical operations must be performed on scalar values rather than vectors" | reported by the selector checks |
//! | `arrays-10212` | 137 | MathML | "For MathML operations with two or more operands involving MathML `vectors` or `SBase` objects with a list of `Dimension` objects, the number of dimensions and their size must agree for all operands unless the operand is a scalar type" | reported by the operation checks |
//! | `arrays-10213` | 140 | MathML | "No `SBase` is allowed to have value of type `vector`" | reported for the two shapes a document writes |
//! | `arrays-20101` | 145 | `SBase` | "Any object derived from the extended `SBase` class (defined in the Arrays package) may contain at most one instance of a `ListOfDimensions`" | reported by the uniqueness table |
//! | `arrays-20102` | 150 | `SBase` | "Apart from the general notes and annotation permitted on all SBML objects, a `ListOfDimensions` container object may only contain `Dimension` objects" | reported by the allowed-child table |
//! | `arrays-20103` | 165 | `SBase` | "The `ListOfDimensions` associated with an `SBase` object must have a `Dimension` object with `arrays:arrayDimension` attribute set to 0,1,...,n-1 before adding a `Dimension` object ... set to n" | reported by the document pass |
//! | `arrays-20104` | 171 | `SBase` | "The `ListOfDimensions` associated with an `SBase` object must not have multiple `Dimension` objects with the same `arrays:arrayDimension` attribute" | reported by the document pass |
//! | `arrays-20105` | 175 | `SBase` | "A `ListOfDimensions` object may have the optional SBML core attributes `metaid` and `sboTerm`. No other attributes ... are permitted on a `ListOfDimensions` object" | reported by the element and package-attribute tables |
//! | `arrays-20106` | 177 | `SBase` | "`ListOf` objects are not permitted to have a `ListOfDimensions`" | reported by the document pass |
//! | `arrays-20107` | 179 | `SBase` | "In SBML Level 3 Core, `Models`, `FunctionDefinitions`, `Units`, `UnitDefinitions`, `KineticLaws`, `LocalParameters`, `Triggers`, `Priorities`, and `Delays` are not permitted to have a `ListOfDimensions`" | reported by the document pass |
//! | `arrays-20108` | 192 | `SBase` | "The `Dimension` and `Index` objects are not permitted to have a `ListOfDimensions`" | reported by the document pass |
//! | `arrays-20109` | 195 | `SBase` | "Any object derived from the extended `SBase` class ... may contain at most one instance of a `ListOfIndices`" | reported by the uniqueness table |
//! | `arrays-20110` | 200 | `SBase` | "Apart from the general notes and annotation subobjects permitted on all SBML objects, a `ListOfIndices` container object may only contain `Index` objects" | reported by the allowed-child table |
//! | `arrays-20111` | 214 | `SBase` | "The `ListOfIndices` associated with an `SBase` object must have an `Index` object with `arrays:arrayDimension` attribute set to 0,1,...,n-1 before adding an `Index` object ... set to n for every `arrays:referencedAttribute` that are being indexed" | reported by the document pass |
//! | `arrays-20112` | 221 | `SBase` | "The `ListOfIndices` in an `SBase` object must not have multiple `Index` objects with the same pair of values `arrays:arrayDimension` and `arrays:referencedAttribute` attributes" | reported by the document pass |
//! | `arrays-20113` | 226 | `SBase` | "A `ListOfIndices` object may have the optional SBML core attributes `metaid` and `sboTerm`. No other attributes ... are permitted" | reported by the element and package-attribute tables |
//! | `arrays-20114` | 228 | `SBase` | "Only SBML objects that include defined attributes of type `SIdRef` are permitted to have a `ListOfIndices`" | reported by the document pass |
//! | `arrays-20115` | 238 | `SBase` | "`SBase` objects containg `SIdRef` must have a `ListOfIndices` if the referenced `SBase` is an array" | reported by the document pass |
//! | `arrays-20116` | 241 | `SBase` | "`SBase` objects containg `SIdRef` with a `ListOfDimensions` should have a `ListOfIndices` containing as many `Index` objects for this particular `arrays:referencedAttribute` as the number of `Dimension` objects the referenced object contains" | not checked: says "should", and the object it is about is ambiguous |
//! | `arrays-20201` | 247 | `dimension` | "A `Dimension` object may have the optional SBML Level 3 Core attributes `metaid` and `sboTerm`. No other attributes from the SBML Level 3 Core namespace are permitted on a `Dimension` object" | reported by the element table |
//! | `arrays-20202` | 253 | `dimension` | "A `Dimension` object must have a value for the attributes `arrays:arrayDimension` and `arrays:size`, and may additionally have the attributes `arrays:id` and `arrays:name`" | reported by the required-attribute and package-attribute tables |
//! | `arrays-20203` | 265 | `dimension` | "The value of the `arrays:arrayDimension` attribute on a given `Dimension` object, must be a non-negative integer value" | reported by the value-rule table |
//! | `arrays-20204` | 270 | `dimension` | "The value of the `arrays:size` attribute on a given `Dimension` object, must be a valid `SIdRef` to an object of type `Parameter`" | reported by the value-rule table (the syntax) and the document pass (the target) |
//! | `arrays-20205` | 274 | `dimension` | "The value of the `Parameter` referenced by the `arrays:size` attribute must be a non-negative scalar constant integer" | reported by the document pass |
//! | `arrays-20301` | 281 | `index` | "An `Index` object may have the optional SBML Level 3 Core attributes `metaid` and `sboTerm`. No other attributes from the SBML Level 3 Core namespace are permitted on a `Index` object" | reported by the element table |
//! | `arrays-20302` | 287 | `index` | "An `Index` object must have a value for the attributes `arrays:arrayDimension`, and `arrays:referencedAttribute`" | reported by the required-attribute and package-attribute tables |
//! | `arrays-20303` | 293 | `index` | "The value of the `arrays:referencedAttribute` attribute on a given `Index` object, must be an existing attribute of type `SIdRef` with a value that references a valid `SId`" | reported by the document pass |
//! | `arrays-20304` | 303 | `index` | "The value of the `arrays:arrayDimension` attribute on a given `Index` object, must be a non-negative integer value" | reported by the value-rule table |
//! | `arrays-20305` | 308 | `index` | "The object referenced by the `SIdRef` indicated by the `arrays:referencedAttribute` attribute must include an `arrays:arrayDimension` matching the `arrays:arrayDimension` for the `Index`" | reported by the document pass |
//! | `arrays-20306` | 311 | `index` | "An `Index` object must have exactly one MathML math element" | reported by the required-child and unique-child tables |
//! | `arrays-20307` | 314 | `index` | "The MathML math element in an `Index` object must be statically computable" | reported by the document pass |
//! | `arrays-20308` | 316 | `index` | "For each possible value of each `Dimension` `id` ... there should be no array out-of-bounds problems" | not checked: needs an evaluator |
//!
//! The four families above the two classes are the appendix's own subsections: the general rules about
//! the package (2), the rules for the extended `<sbml>` class (3), the general rules about MathML content
//! (10), the rules for the extended `SBase` class (16), the rules for `dimension` (5) and the rules for
//! `index` (8).
//!
//! ### The 6 rules this crate does not check, and why
//!
//! | reason | rules | what a check would need |
//! | --- | --- | --- |
//! | the rule is about the declaration of the namespace itself | `arrays-10101`, `arrays-10102` | nothing to add here: the crate reports core rule `10102` for an element in a namespace no specification defines, and resolves the declaration through [`Sbml::declared_package_prefix`]. Every package of this crate documents the pair the same way |
//! | the rule grants a permission | `arrays-10205` | nothing: the sentence lists the two elements the package *adds*, and no XML document violates a list of additions. The permission is real and the crate honours it under core rule `10202` ([`crate::arrays#the-mathml-elements-the-package-adds`](#the-mathml-elements-the-package-adds)) |
//! | the rule needs an evaluator | `arrays-10210`, `arrays-20308` | a MathML interpreter that binds each `Dimension` `id` to the values `0` to `size-1` and computes the formula, so that "no array out-of-bounds problems" can be answered. The crate has no interpreter: its MathML layer builds typed nodes and evaluates nothing |
//! | the rule is a `should` rule whose subject is ambiguous | `arrays-20116` | the sentence says "should", so it is a consistency recommendation, and it does not say which object carries the `ListOfDimensions` ("`SBase` objects containg `SIdRef` with a `ListOfDimensions`"). Read as "the referenced object has dimensions", its countable half is `arrays-20115`, which the crate reports |
//!
//! ### The one rule this crate checks under the id of another
//!
//! `arrays-10204` is core rule `10201` word for word: "Wherever MathML content appears in an SBML
//! document, the MathML content must be placed within a math element, and that math element must be
//! either explicitly or implicitly declared to be in the XML namespace
//! <http://www.w3.org/1998/Math/MathML>". The crate reports a `<math>` element written in the wrong
//! namespace under `10201` (`src/core/validation/type_check.rs`), so a second report under
//! `arrays-10204` would say the same thing twice. The coverage page counts the rule as `elsewhere`.
//!
//! The other half of the sentence is **not** checked by this crate at all: MathML content that appears
//! outside a `math` element (an `<apply>` as a direct child of an `<initialAssignment>`, for example) is
//! reported only as a child the element does not permit, never as misplaced MathML. That is a gap of
//! the core check rather than of this package, and the crate's own MathML layer is what a later change
//! would have to extend.
//!
//! ## The MathML elements the package adds
//!
//! Core rule `10202` lists the MathML elements a `math` element may contain, and the package adds two:
//! a `vector` (a list of elements) and a `selector` (an operator whose first argument is a vector or an
//! arrayed object and whose other arguments are the positions along each axis). The crate carries them
//! in the table `MATHML_PACKAGE_PERMITTED_ELEMENTS` of `src/constants/element.rs`, and report a
//! document's disallowed MathML element under core `10202`, which is the rule that states the
//! prohibition. Two consequences matter to a reader:
//!
//!  * the permitted set is **flat**, so `vector` and `selector` are accepted anywhere inside a `math`
//!    element of a document that declares the package. The positions the package requires are rules
//!    `arrays-10206` to `arrays-10212`, and this module reports six of them;
//!  * the typed MathML layer has no node for either element: [`MathNode`](crate::math::MathNode)
//!    describes the core subset, so a formula that uses a `vector` or a `selector` is readable as raw
//!    XML and not as a typed tree. That is the boundary of "typed" for this package: the four elements
//!    of the package and its two containers are typed, the two MathML elements are not.
//!
//! ## What the checks cannot see
//!
//! Every reported rule of the MathML family is checked on the raw element tree, and each has a limit
//! that a reader should know before trusting a clean report:
//!
//! | rule | the check reports | what it cannot see |
//! | --- | --- | --- |
//! | `arrays-10206` | a `selector` whose first argument is neither a `vector` nor a `ci` naming an object of the model with a `listOfDimensions` | whether an identifier names an arrayed object of a *package* the crate does not type, and a first argument computed by an expression |
//! | `arrays-10207` | a first argument whose dimension count (the nesting depth of a `vector`, or the `dimension` count of the arrayed object it names) is not the argument count minus one | the dimension count of a first argument that is an expression |
//! | `arrays-10208` | a `ci` in the second or later arguments that is neither a `dimension` `id` nor the identifier of a constant parameter | an identifier that is a dimension id of *another* object (the rule says "for the corresponding object", and the check accepts any `dimension` `id` of the document), and a constant the crate cannot see as one |
//! | `arrays-10209` | an argument that is a `vector` element or a `ci` naming an arrayed object | an expression that evaluates to a vector |
//! | `arrays-10211` | an operand of an `apply` that is a `vector` or an arrayed identifier, in any `apply` that is not a `selector`'s own | an expression that evaluates to a vector |
//! | `arrays-10212` | two or more direct operands of one `apply` whose dimension counts, or whose known sizes, differ | a size whose parameter has no literal `value`, and the shape of an operand that is an expression |
//! | `arrays-10213` | an object whose `math` is a `vector` element or a bare `ci` naming an arrayed object | an expression whose result is a vector, which needs the type system |
//! | `arrays-20307` | a `ci` of an index formula that is neither a `dimension` `id` nor a constant | the array operand of a selector, which is not a value of the formula; a `Dimension` `id` of *another* object (the check accepts any id of the document); and any identifier that reaches the model through a `referencedAttribute` outside the seven core `SIdRef` attributes the appendix lists |
//!
//! ## The registers the document pass keeps
//!
//! The pass reads the model once and answers five questions from that snapshot: the identifier of each
//! object; the axes of each object with their numbers, their identifiers and the value of the parameter
//! each `arrays:size` names; the value of the `SIdRef` attributes the appendix lists; and the `constant`
//! and `value` attributes of every parameter. Nothing else about the document is read.
//!
//! The `SIdRef` attributes are the ones the appendix itself names (rule `arrays-20114`): `Model`'s
//! `conversionFactor`, `Species`'s `compartment` and `conversionFactor`, `Reaction`'s `compartment`,
//! `InitialAssignment`'s `symbol`, `Rule`'s `variable`, `SpeciesReference`'s `species` and
//! `EventAssignment`'s `variable`. The rule says "any SBML object in a package with a defined attribute
//! of type `SIdRef` may also have a `ListOfIndices`", and the pass does **not** follow a package
//! attribute of that type: the tables do not name them, so rules `arrays-20114` and `arrays-20115` speak
//! about the seven core cases and nothing else. A package class that carries a `listOfIndices` through
//! its own `SIdRef` attribute is reported by neither.
//!
//! ## The specification's example, and the three reports it earns
//!
//! `test-inputs/arrays/arrays-example1.xml` is the specification's own example, copied verbatim. Its
//! compartment, its three species and its reaction are all arrayed over one axis, its two
//! `speciesReference`s index the arrayed species they name, and the document does **not** satisfy one
//! rule of its own appendix: the three species name the compartment `s`, which carries a
//! `listOfDimensions`, and carry no `listOfIndices` for their `compartment` attribute, so rule
//! `arrays-20115` ("`SBase` objects containg `SIdRef` must have a `ListOfIndices` if the referenced
//! `SBase` is an array") reports each of them. The copy stays verbatim: a fixture is somebody else's
//! document, and the report is what the rule says about it. `test-inputs/README.md` states the same.
//!
//! ## What the package does not type
//!
//! The two attributes the package adds to MathML are the only part of it with no typed object: a
//! `selector` and a `vector` are raw XML (see above). Everything else the schema defines is typed:
//! `Dimension`, `Index` and the two containers, with an accessor per attribute.
//!
//! [`Dimension::array_dimension`](crate::arrays::Dimension::array_dimension) answers the document's
//! number rather than an enumeration, because rules `arrays-20103`, `arrays-20104`, `arrays-20111` and
//! `arrays-20112` are about the *set* of numbers an object uses and not about one number; the
//! specification once restricted the value to `0`, `1` or `2` and the restriction is commented out in
//! the appendix, so a document may write any non-negative integer (`arrays-20203`, `arrays-20304`).
//!
//! ## Where to read next
//!
//! The specification is *SBML Level 3 Package Specification: Arrays, Version 0.3 alpha*
//! (`sbml-level-3/version-1/arrays/spec/`). Its "Introduction" and "Background" say what the package is
//! for, "Syntax" is the class model: "The `dimension` element", "The `index` element" and "Mathematical
//! formulas" (which is where the two MathML elements and the six argument rules come from), and
//! "Examples" holds six worked models (an array of initial assignments, of rate rules, of reactions, of
//! events, and two on array referencing). The validation appendix is the list this page counts, and
//! "Example algorithm for producing a flattened model" is the semantics: how an arrayed document
//! becomes a core document, which is what an interpreter does with the package.
//!
//! For the crate, [`crate::core::SBase`] is the class the package extends, [`crate::math`] is the MathML
//! layer whose subset the package widens, and [`crate::distrib`] is the other package of this crate that
//! widens a core MathML rule: its twelve distribution symbols are checked under core rule `10205` the
//! way this package's two elements are checked under core rule `10202`.

mod dimension;
mod index;
pub(crate) mod mathml;
pub(crate) mod validation;

pub use dimension::Dimension;
pub use index::Index;

#[cfg(test)]
mod tests;
