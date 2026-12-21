# Biodivine/LibSBML

[![Continuous integration](https://img.shields.io/github/actions/workflow/status/sybila/biodivine-lib-sbml/build.yml?branch=main&style=flat-square)](https://github.com/sybila/biodivine-lib-sbml/actions?query=workflow%3Abuild)
[![Codecov](https://img.shields.io/codecov/c/github/sybila/biodivine-lib-sbml?style=flat-square)](https://codecov.io/gh/sybila/biodivine-lib-sbml)
[![GitHub issues](https://img.shields.io/github/issues/sybila/biodivine-lib-sbml?style=flat-square)](https://github.com/sybila/biodivine-lib-sbml/issues)
[![GitHub last commit](https://img.shields.io/github/last-commit/sybila/biodivine-lib-sbml?style=flat-square)](https://github.com/sybila/biodivine-lib-sbml/commits/main)
[![MIT license](https://img.shields.io/badge/license-MIT-blue?style=flat-square)](LICENSE)

**Read, edit and validate Systems Biology Markup Language (SBML) documents in Rust.**
`biodivine-lib-sbml` exposes models, MathML formulas and Level 3 packages as Rust types
backed by a shared XML tree. Parsing and validation are separate, so you can open a well-formed
XML document that breaks an SBML rule, locate the problem and repair it in place.

[API reference](https://docs.rs/biodivine-lib-sbml/latest/biodivine_lib_sbml/) ·
[Usage](#usage) · [Examples](#examples) · [SBML support](#sbml-support) ·
[Level 3 packages](#level-3-packages) · [Roadmap](#roadmap)

## What is SBML?

SBML is an XML standard for exchanging mathematical models of biological systems between
tools. In a model of glucose consumption, the cell is a **compartment** and the glucose
inside it is a **species**. A **reaction** uses the species identifier to list glucose
as a reactant. A **kinetic law** can describe how fast that reaction proceeds using a
formula written in MathML.

Each document declares an SBML **level** and **version** that determine which rules apply.
Level 3 extends the Core language with **packages**. For example, a metabolic model can use
`fbc` to set bounds on reaction fluxes, while a regulatory network can use `qual` to describe
transitions between discrete states. The [specification guide](docs/design/specification.md)
maps these concepts to Rust types.

## Usage

`biodivine-lib-sbml` requires Rust 1.95 or newer.

```toml
[dependencies]
biodivine-lib-sbml = "0.3.1"
```

### Validate and repair a model

In Level 3, a compartment must declare whether its size can change. Here the cell has
a fixed size, but the document omits the required `constant` attribute.

```rust
use biodivine_lib_sbml::xml::{OptionalXmlChild, RequiredXmlProperty};
use biodivine_lib_sbml::{Sbml, SbmlResult};

fn main() -> SbmlResult<()> {
    let source = r#"<sbml xmlns="http://www.sbml.org/sbml/level3/version2/core"
                   level="3" version="2">
  <model id="example">
    <listOfCompartments>
      <compartment id="cell" size="1"/>
    </listOfCompartments>
  </model>
</sbml>"#;

    let document = Sbml::read_str(source)?;
    for issue in document.validate()? {
        println!("{issue}");
    }

    // The cell has a fixed size, so we can supply the missing attribute.
    let model = document.model().get().expect("a model");
    let compartments = model.compartments().get().expect("a compartment list");
    compartments.get(0).constant().set(&true);

    assert!(document.validate()?.is_empty());
    println!("{}", document.to_xml_string()?);
    Ok(())
}
```

The first pass reports **rule 20517** for the missing attribute. The `not-validated` note
means the validator skipped further checks on that compartment. After the edit, the
validator runs those checks and returns an empty report.

### Working with the object model

[`Sbml`](https://docs.rs/biodivine-lib-sbml/latest/biodivine_lib_sbml/struct.Sbml.html)
represents the document. For file I/O, use `Sbml::read_path` and `document.write_path`.
The [`Model`](https://docs.rs/biodivine-lib-sbml/latest/biodivine_lib_sbml/core/struct.Model.html)
and its children are views into the same document. Changes through any view appear in the
next serialization.

SBML stores model components in separate, optional lists. In the
[p53–Mdm2 example](examples/add_species.rs), `model.species().get()` returns `None`
because the model declares only qualitative species. Those appear in
`model.qual_species()`. Calling `model.species().get_or_create()` creates the list
for the first Core species.

## Examples

The [repair example](examples/basic_example.rs) and the sample models live in the repository.

```sh
git clone https://github.com/sybila/biodivine-lib-sbml.git
cd biodivine-lib-sbml
cargo run --example basic_example
```

| Task | Command from the repository root |
| --- | --- |
| [Count qualitative species and add a core species](examples/add_species.rs) | `cargo run --example add_species` |
| [Follow submodels, ports and replacements](examples/composition.rs) | `cargo run --example composition` |
| [Inspect and change a receptor's phosphorylation state](examples/multi_example.rs) | `cargo run --example multi_example` |
| [Define a custom package and its validation rules](examples/extension_example.rs) | `cargo run --example extension_example` |
| [Print issues for a file](examples/probe_issues.rs) | `cargo run --example probe_issues -- test-inputs/model.sbml` |

## SBML support

Simulation and conversion between SBML levels are outside the library's scope.

- **Core.** The [`core` module](https://docs.rs/biodivine-lib-sbml/latest/biodivine_lib_sbml/core/index.html)
  provides typed access to compartments, species, reactions, parameters, rules and events.
  It covers Level 3 Versions 1 and 2 and Level 2 Versions 1–5. Level 2 documents are checked
  against the rules of their appendices - every machine-readable rule the Level 2 appendices state
  is implemented, recorded with its reason, or excluded from the programme - and carry a
  `partially-checked-level` note saying what a report without errors still leaves open. Level 1
  documents open as XML and produce an `unmodelled-level` diagnostic.
- **Formulas.** Use [`math::MathNode`](https://docs.rs/biodivine-lib-sbml/latest/biodivine_lib_sbml/math/enum.MathNode.html)
  to traverse, build and edit the MathML expressions SBML uses in kinetic laws and other formulas.
- **Packages.** Ten Level 3 packages have typed APIs, including Flux Balance Constraints
  (`fbc`), Layout and Qualitative Models. Rendering and Spatial Processes are accessible as
  XML. The validator flags these packages with `unmodelled-package` and skips package-specific checks.
  Documents that bind a package under the Level 3 Version 2 URL libSBML writes
  (`.../level3/version2/layout/version1`) are read and validated as the published version.
- **XML.** Use [`XmlWrapper::xml_element()`](https://docs.rs/biodivine-lib-sbml/latest/biodivine_lib_sbml/xml/trait.XmlWrapper.html#tymethod.xml_element)
  to access the [XML tree](https://github.com/sybila/biodivine-lib-xml-dom) behind any object.
  You can edit an attribute while preserving the text of notes, annotations and MathML.
  Typed accessors normalize surrounding whitespace for values such as numbers and identifiers.
  The XML tree retains the original attribute text until you change it.

### Validation coverage

Each [`SbmlIssue`](https://docs.rs/biodivine-lib-sbml/latest/biodivine_lib_sbml/struct.SbmlIssue.html)
identifies the affected XML element, rule ID, severity and message. Its `kind()` distinguishes
specification rules from library diagnostics. If a required attribute is missing or malformed,
a typed `get()` can panic. Use `XmlProperty::get_checked()` or inspect the raw XML during repair.

An empty [validation report](https://docs.rs/biodivine-lib-sbml/latest/biodivine_lib_sbml/documentation/validation/index.html)
means the checks that ran found no issues. Coverage varies by level, version and package.
180 of the 189 Level 3 Version 2 core rules of kind `validation` are `implemented` in
`spec-coverage/rules.csv` and 9 are not. Every rule of the rule table also states its
*category* — the standard's `validation`, `consistency` or `modeling` kind, or `diagnostic` for
this library's own lints — and a validation run filters by a `ValidationProfile` over those
categories and rule ids. The standard's `consistency` and `modeling`
rules joined the report as the coverage stages landed - the SBO-branch, unit-consistency and
declared-unit families are reported - and the profile is what decides which of them a report carries. See [rule coverage](docs/design/rule-coverage.md) for
individual rule IDs, partial checks and gaps.

By default (`Sbml::validate` and `Sbml::validate_with`) a run reports the *recommended* profile:
every rule the crate checks except the undeclared-unit rules, whose reports would repeat "no unit
declared" for most documents. `ValidationProfile::validity()` answers "is this legal SBML?" with
the validity rules and the diagnostics only, and `ValidationProfile::complete()` - what the corpus
tools run - reports every rule through `Sbml::validate_profile`.

### Level 3 packages

Each row counts the rule IDs the validator can report for a typed package, including partial
checks. [Package coverage](docs/design/package-coverage.md) explains the differences between
specification versions and which rules the project compares against the SBML test suite.

| Package | What it adds | Rust module and rules reported |
| --- | --- | --- |
| Arrays (draft) | Array dimensions and indices | `arrays`: 37 of its 44 rules |
| Hierarchical Model Composition | Submodels, ports and replacements | `comp`: 90 of its 101 rules |
| Distributions | Uncertainty and probability distributions | `distrib`: 46 of its 52 rules |
| Dynamic Structures (draft) | Event targets and spatial components | `dyn`: 24 of its 50 rules |
| Flux Balance Constraints (FBC) | Flux bounds, objectives and gene associations | `constraint`: 73 of its 109 rules |
| Groups | Collections of related model components | `groups`: 27 of its 32 rules |
| Layout | Positions and shapes in a model diagram | `layout`: 140 of its 145 rules |
| Multistate, Multicomponent and Multicompartment Species | Molecular components and their possible states | `multi`: 147 of its 151 rules |
| Qualitative Models | Discrete species levels and transitions | `qual`: 64 of its 72 rules |
| Required Elements (draft) | Declarations of changes to an object's mathematical meaning | `req`: 13 of its 17 rules |

The FBC API models Version 2. Its rule count uses the Version 3 appendix, which shares IDs
with earlier versions. The Multi count excludes five commented-out rules. The validator also
checks Arrays rule `arrays-10204` under core ID `10201` and the Distributions extension of
core rule `10205`.

## Roadmap

- **High priority** — Python bindings with PyO3 (in progress) and Rendering support.
- **Medium priority** — WebAssembly and JavaScript bindings, Extended MathML.
- **Low priority** — Spatial Processes, Level 1 support and automated migration between SBML
  levels. (The `consistency` and `modeling` rule families have landed; the category and profile
  mechanism filters them.)

## Project documentation

The [design decisions](docs/design/decisions.md) explain the API, and
[validation methodology](VALIDATION.md) describes how the project uses the SBML test suite.
Run `cargo doc --no-deps --open` to browse the API locally. Run fixture-based tests from a
checkout because the published crate excludes the examples and test inputs.

The library is [MIT licensed](LICENSE). The project uses large language models extensively
for maintenance. A human contributor has audited all major features and releases.

## The SBML specification and its authors

The object model, rule summaries and class diagrams draw on the SBML specifications,
particularly the following publication.

> **The Systems Biology Markup Language (SBML): Language Specification for Level 3 Version 2 Core**,
> Release 2, 29 March 2019.
>
> Michael Hucka (Chair), Frank T. Bergmann, Claudine Chaouiya, Andreas Dräger, Stefan Hoops,
> Sarah M. Keating, Matthias König, Nicolas Le Novère, Chris J. Myers, Brett G. Olivier, Sven Sahle,
> James C. Schaff, Rahuman Sheriff, Lucian P. Smith, Dagmar Waltemath, Darren J. Wilkinson and
> Fengkai Zhang.
>
> SBML is developed and maintained by the SBML Editors, <sbml-editors@sbml.org>, <https://sbml.org>.

The SBML Editors granted permission to reuse the specification text, rule identifiers and
figures. The documentation summarizes the rules under their original IDs. Eight class diagrams
reproduce the original SVGs, and the SBML container diagram was redrawn from the TikZ source.
[Figure credits](docs-images/README.md) identify the source of each diagram.
