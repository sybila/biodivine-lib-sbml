# The SBML specification, and where this crate implements it

SBML (the Systems Biology Markup Language) is an XML format for describing biochemical networks -
compartments, species, reactions, parameters, rules and events - together with the mathematical
formulas that govern them. A *document* is a single `<sbml>` element that carries a level, a version
and (optionally) one `<model>`; the model is a set of typed lists of objects, and almost every object
can carry a mathematical formula, human-readable notes and machine-readable annotations.

This page is the map: what the specification consists of, and which module of this crate implements
which part of it. It is written for a reader who knows some systems biology and is opening this
library for the first time. The API reference itself is the `cargo doc` output; the design decisions
behind the API are in [`documentation::design`](crate::documentation::design); what is implemented of
the specification's rules, per level and package, is in
[`documentation::rule_coverage`](crate::documentation::rule_coverage).

## Levels, versions and packages

SBML has three **levels**, and each level has **versions**:

| level | versions | what it is |
| --- | --- | --- |
| Level 1 | 1, 2 | the original format: a flat model with no packages |
| Level 2 | 1-5 | adds rules, events, function definitions and MathML formulas |
| Level 3 | 1, 2 | modular: a small *core* plus optional *packages* |

A Level 3 document's `<sbml>` element also declares the **packages** it uses. A package is
identified by a namespace URI, declared on the root together with a `<prefix>:required` attribute
that says whether understanding the package is necessary to interpret the model. The packages this
crate models with typed objects are:

| package | what it adds | module |
| --- | --- | --- |
| FBC (Flux Balance Constraints) | gene products, objectives, flux bounds - constraint-based models | [`constraint`](crate::constraint) |
| Layout | the diagram of a model: glyphs, curve segments, bounding boxes | [`layout`](crate::layout) |
| Qual (Qualitative Models) | qualitative species, transitions and their terms | [`qual`](crate::qual) |
| comp (Hierarchical Model Composition) | one model built from other models: definitions, submodels, ports, replacements | [`comp`](crate::comp) |
| groups (Groups) | sets of components that belong together, with the kind of relationship the set states | [`groups`](crate::groups) |
| multi (Multi-state Species) | a species as a structure: species types declare the components, the components declare their states, and a species states which state it is in | [`multi`](crate::multi) |
| req (Required Elements) | statements that another package or a custom annotation changes an object's mathematics, and whether the object is usable without it | [`req`](crate::req) |
| distrib (Distributions) | the uncertainty of a value: its statistics, the spans they form, and the distribution symbols of the MathML subset | [`distrib`](crate::distrib) |
| dyn (Dynamic Structures) | the objects an event applies to, the participants a compartment places on coordinate axes, and an ontology term on any object | [`dyn`](crate::dyn) |
| arrays (Arrays) | an object as an n-dimensional array: its axes with a length taken from a parameter, and the indices with which a reference names one element | [`arrays`](crate::arrays) |
| MathML | not a package, but the formula language the core embeds | [`math`](crate::math) |

The other Level 3 packages (Rendering and Spatial Processes) are readable and editable through the raw
XML layer but have no typed module; [the package coverage
page](crate::documentation::package_coverage) says which of their rules are implemented, and why each
of them is not typed, and [the rule coverage page](crate::documentation::rule_coverage) lists every
rule with its status.

Typing a package does not mean validating it. The object model of a package is the set of its
elements with typed accessors, and it is what makes a document's package content readable as
objects; the package's *rules* are a separate body of work, and each package module says how many of
them are checked. For comp that is 59 of the package's 101 rules (the attributes each class permits
and requires, the data type of the attributes the package defines, the content model of each class,
the single target each pointing class names, and the resolution of a submodel's `modelRef`), and the
module documentation lists what the other 42 need. For multi it is 147 of 151 (the
four that are not reported are listed in [`crate::multi`] with their reasons), for groups it is 26
of 32, and the six that are
not checked are the two rules about the namespace declaration itself, the three whose value is
`xs:string`, and the one consistency rule; the crate's page for the package lists them by id. For
req it is 12 of 17, and the five that are not checked are the two namespace-declaration rules, the
two `xs:string` rules and one identifier rule; the page for that package lists them with what a later
batch would need. For distrib it is 46 of 52, reported under the package's own ids, plus
`distrib-10205`, which is the extension of core rule 10205 and is reported under the core id; the
five that are not checked are the two namespace-declaration rules, the two `xs:string` rules and one
rule the appendix duplicates. For arrays it is 37 of 44, and one more, `arrays-10204`, is core rule
10201 word for word and is reported under the core id; the six that are not checked are the two
namespace-declaration rules, the permission rule `arrays-10205` (which the extension of core rule 10202
carries), the two out-of-bounds rules that need a MathML evaluator, and `arrays-20116`; the module page
lists them with what a later change would need.

One package the crate types has no released specification document in this checkout, and a reader of
its module page needs to know it: the Required Elements package's appendices are the draft "Version 1
Release 0.5". The Distributions package *is* released, as Version 1 Release 1 (2 April 2020), but the
RelaxNG schema beside it is an older draft of the same package and describes a different element set;
the crate types the release and the two legacy classes of the schema, and [`crate::distrib`] says
which accessor belongs to which shape.

## The shape of a document

```xml
<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
  <model>
    <listOfCompartments>
      <compartment id="cell" size="1" constant="true"/>
    </listOfCompartments>
    <listOfSpecies>
      <species id="glucose" compartment="cell" initialAmount="5"
               hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/>
    </listOfSpecies>
    <listOfReactions>
      <reaction id="uptake" reversible="false">
        <listOfReactants><speciesReference species="glucose" stoichiometry="1"/></listOfReactants>
      </reaction>
    </listOfReactions>
  </model>
</sbml>
```

Every object that can appear in a `<listOf…>` derives from **`SBase`**: it has an optional `id`, an
optional `name`, a `metaid`, an `sboTerm`, and the `notes` and `annotation` children. Identifiers
(`SId`) are unique inside a model and are what `SIdRef` attributes point at; a `metaid` is unique
across the whole document, which is what a package uses to refer to any element of any kind. The
crate's API mirrors this: every wrapper type has the accessors of
[`SBase`](crate::core::SBase), and [`SId`](crate::core::SId),
[`MetaId`](crate::core::MetaId) and [`SboTerm`](crate::core::SboTerm) are distinct types, so an
identifier cannot be confused with a free-form string.

## How this crate maps onto it

| part of the specification | where it lives here |
| --- | --- |
| the container, the model and the core objects | [`Sbml`](crate::Sbml), [`core`](crate::core) |
| the MathML formulas | [`math`](crate::math): a typed tree over the subset SBML uses |
| the extension packages with typed support | `arrays`, `comp`, `distrib`, `dyn`, `fbc`, `groups`, `layout`, `multi`, `qual`, `req`: [`arrays`](crate::arrays), [`comp`](crate::comp), [`distrib`](crate::distrib), [`dyn`](crate::dyn), [`constraint`](crate::constraint) (FBC), [`groups`](crate::groups), [`layout`](crate::layout), [`multi`](crate::multi), [`qual`](crate::qual), [`req`](crate::req) |
| a package written outside this crate | [`extension`](crate::extension): the cast to a package's view and the injection of its rules |
| the XML document itself | [`xml`](crate::xml), a thin layer over [`biodivine_lib_xml_dom`] |
| the conformance rules | [`Sbml::validate`](crate::Sbml::validate), [`RuleSet`](crate::RuleSet), [`SbmlIssue`](crate::SbmlIssue); how to read the report: [`validation`](crate::documentation::validation) |
| which rules are implemented | [`documentation::rule_coverage`](crate::documentation::rule_coverage) |

A document is read as it is written: the XML tree is a verbatim view of the source, so a read, edit
and write cycle preserves the text of `notes`, `annotation` and MathML elements. Where SBML
*interprets* text as a value (an identifier, a number, an enumerated value), the incidental
whitespace around it is ignored, because the XML Schema datatypes collapse it.

Reading a document is not the same as validating it: a document that violates the specification still
reads, so that a caller can repair it. Validation reports a list of [`SbmlIssue`](crate::SbmlIssue)
objects, each naming the rule, its kind (a rule of the standard or a diagnostic of this library), its
severity and the element it was found on. [The validation page](crate::documentation::validation) is
the reader's view of that report, and the phases of a call, the walk guard and the cancellation of a
long validation are written down on [the design page](crate::documentation::design).

## What this crate does not do

* **It does not simulate.** Reading, editing and validating a model is the whole of it; nothing here
  computes a steady state or a trajectory.
* **It does not implement every rule of the standard, and none of the `consistency` or `modeling`
  rules.** Of the `validation` rules it can report the ones
  [`rule_coverage`](crate::documentation::rule_coverage) lists as `implemented`: 125 of the 189 core
  rules of Level 3 Version 2, and part or all of ten packages, with the gap named per rule. The lints
  this library raises on its own initiative are reported with a different
  [`RuleKind`](crate::RuleKind) and never take part in a comparison against the standard.
* **It does not model the Rendering and Spatial Processes packages with typed objects.** Their
  elements are readable and editable through the raw XML layer and the general structural rules apply
  to them, but there are no wrappers and no package-specific checks; the coverage page records the
  size of that decision.
* **It does not translate between levels.** A Level 1 or Level 2 document is read and validated as the
  level it declares; nothing converts it to Level 3.

## Sources

The text of this page and of the API documentation is adapted from the SBML specifications, which are
published by the SBML Editors. The figures that accompany the object documentation come from the same
sources. See the crate's `README.md` and its main page for the attribution and the provenance of each
figure, and `VALIDATION.md` for how this library is checked against the SBML test suite.
