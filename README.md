[![Crates.io](https://img.shields.io/crates/v/biodivine-lib-sbml?style=flat-square)](https://crates.io/crates/biodivine-lib-sbml)
[![Api Docs](https://img.shields.io/badge/docs-api-yellowgreen?style=flat-square)](https://docs.rs/biodivine-lib-sbml/)
[![Continuous integration](https://img.shields.io/github/actions/workflow/status/sybila/biodivine-lib-sbml/build.yml?branch=main&style=flat-square)](https://github.com/sybila/biodivine-lib-sbml/actions?query=workflow%3Abuild)
[![Codecov](https://img.shields.io/codecov/c/github/sybila/biodivine-lib-sbml?style=flat-square)](https://codecov.io/gh/sybila/biodivine-lib-sbml)
[![GitHub issues](https://img.shields.io/github/issues/sybila/biodivine-lib-sbml?style=flat-square)](https://github.com/sybila/biodivine-lib-sbml/issues)
[![GitHub last commit](https://img.shields.io/github/last-commit/sybila/biodivine-lib-sbml?style=flat-square)](https://github.com/sybila/biodivine-lib-sbml/commits/main)
[![Crates.io](https://img.shields.io/crates/l/biodivine-lib-sbml?style=flat-square)](https://github.com/sybila/biodivine-lib-sbml/blob/main/LICENSE)

# Biodivine/LibSBML

`biodivine-lib-sbml` reads, edits and validates Systems Biology Markup Language (SBML) documents: the
model (compartments, species, reactions, rules, events and the rest), the MathML formulas it is built
from, and the SBML Level 3 packages. A document that breaks a rule still reads and can be repaired:
validation reports what a document breaks instead of refusing to read it.

The crate is for a program that has to inspect, repair or check a document it did not write. It needs
Rust 1.95 or newer and is licensed under the MIT licence. What it deliberately does not do - simulate
a model, translate between levels, or type every package - is stated with the other gaps on the
[specification page](https://docs.rs/biodivine-lib-sbml/latest/biodivine_lib_sbml/documentation/specification/index.html).

> Notice: This project is being maintained with extensive use of large language models. However, all
> major features and releases have been audited by a human contributor.

## Features

 - [x] A typed object model of the SBML Level 3 Version 2 core specification, and of ten Level 3
   packages: `arrays`, `comp`, `distrib`, `dyn`, `fbc`, `groups`, `layout`, `multi`, `qual` and
   `req`. [Package coverage](https://docs.rs/biodivine-lib-sbml/latest/biodivine_lib_sbml/documentation/package_coverage/index.html)
   states what is typed, what is not, and why.
 - [x] Validation of the specification rules this crate implements, reported under the
   specification's own rule ids: 135 of the 189 Level 3 Version 2 core rules of kind `validation` are
   `implemented` in `spec-coverage/rules.csv` and 54 are not, and
   [rule coverage](https://docs.rs/biodivine-lib-sbml/latest/biodivine_lib_sbml/documentation/rule_coverage/index.html)
   lists every rule with the gap named. Only rules of that kind are checked: the `consistency` and
   `modeling` rules of the standard are not, and neither is a rule the page lists as missing.
 - [x] Ability to (safely) edit invalid or partially corrupted files (e.g. to fix errors).
 - [x] Full access to the underlying XML document through the [`biodivine-lib-xml-dom`](https://github.com/sybila/biodivine-lib-xml-dom) interface.
 - [x] `Annotation`, `Notes` and other custom XML/HTML elements are fully accessible as raw `XmlElement` objects.
 - [x] Unofficial or unsupported features can be accessed using `DynamicProperty` or `DynamicChild` wrappers.

Reading a document preserves its text: the tree is a verbatim view of the source, so a read, edit
and write cycle keeps the content of `notes`, `annotation` and MathML elements intact. Where SBML
*interprets* text as a value (an identifier, a number or an enumerated value, in an attribute or in
a MathML element such as `ci`), the incidental whitespace around that value is ignored, because the
relevant XML Schema datatypes collapse it.

## Usage

`biodivine-lib-sbml` is a normal dependency of a Rust program. Uncomment the second line to follow the
repository's unreleased changes instead of the released version:

```toml
[dependencies]
biodivine-lib-sbml = "0.1.0"
# biodivine-lib-sbml = { git = "https://github.com/sybila/biodivine-lib-sbml" }
```

Then, you can use `Sbml`, `Model` and other SBML wrapper objects that should directly map to the SBML specification:

```rust
use biodivine_lib_sbml::core::{SBase, SId, Species};
use biodivine_lib_sbml::xml::{
    OptionalDynamicChild, OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty,
    XmlChildDefault, XmlElement, XmlList, XmlWrapper,
};
use biodivine_lib_sbml::Sbml;

fn main() {
    let path = "./test-inputs/model.sbml";
    let doc = Sbml::read_path(path).expect("The example document is readable.");

    // First, we want to know if the document we
    // just read is valid SBML. Validating can be cancelled (see the
    // `cancel-this` crate), so it returns a `Result`; this example
    // registers no cancellation trigger.
    let issues = doc
        .validate()
        .expect("The validation cannot be cancelled here.");
    if !issues.is_empty() {
        // Note that these could be just warnings/notes.
        // You can check `SbmlIssue::severity` of each item
        // to detect fatal errors.
        eprintln!("This document has issues:");
        for issue in issues {
            eprintln!("{:?}", issue);
        }
    }

    let model = doc
        .model()
        .get()
        // This is strange but allowed by the specification.
        .expect("This document does not contain any model.");

    // Note that individual lists of model components
    // are also optional in the specification. Here,
    // an empty list is created if it does not exist.
    let species = model.species().get_or_create();
    let compartments = model.compartments().get_or_create();
    println!(
        "This model has {} compartments and {} species.",
        compartments.len(),
        species.len(),
    );

    // We can use `DynamicProperty` and `DynamicChild` to access
    // items that are not in the SBML core specification.

    // For example, here, we are reading the list of qualitative species defined
    // in the sbml-qual package as a "generic" list of `XmlElement` objects.
    let qual_species: OptionalDynamicChild<XmlList<XmlElement>> =
        OptionalDynamicChild::new(model.xml_element(), "listOfQualitativeSpecies");
    println!(
        "This model has {} qualitative species.",
        qual_species.get_or_create().len(),
    );

    // We can also modify the model.

    // First, create a new instance of a `Species` object.
    let species_id = SId::try_from("sp_1").unwrap();
    let compartment_id = compartments.get(0).id().get();
    let s = Species::new(model.xml_element().document(), &species_id, &compartment_id);
    let species_name = "MySpecies".to_string();
    s.name().set_some(&species_name);

    // Then, add it to the current list of species.
    species.push(s);
    assert_eq!(species.get(0).name().get(), Some(species_name));

    // Finally, we can print the model back as XML:
    let xml_string = doc.to_xml_string().expect("Encoding error.");

    println!("{} ... ", xml_string.chars().take(200).collect::<String>());
}
```

The code above is also available in this repository as `examples/basic_example.rs`; in a clone of the
repository, `cargo run --example basic_example` runs it.

You can learn more about the library API in [the official documentation](https://docs.rs/biodivine-lib-sbml).

## Limitations

Two limits come from the crate's file set rather than from the library, and a reader of the packaged
crate meets both.

**The packaged crate's own test run is not green.** 127 of the crate's 681 tests read a document from
`test-inputs/`, and that directory does not ship: the fixtures are other people's documents with no
licence grant attached, so redistributing them is not a decision this manifest can make. The figure
is the one recorded under decision D11 in
[the design page](https://docs.rs/biodivine-lib-sbml/latest/biodivine_lib_sbml/documentation/design/index.html)
and is not re-measured for this page; in a clone of the repository, all 681 pass.

**The examples are in the repository, not in the crate.** The programs above and the tools of this
project's measurements live in `examples/`, which is development material: `cargo run --example`
works in a clone of the repository. The crate ships the library, the design pages, the class diagrams
and the two data files its own tests read, and anything else this documentation names - an example,
`VALIDATION.md`, a script - is in the repository.

## The SBML specification and its authors

The object model this crate implements, the summaries of the specification rules, and the class
diagrams in this documentation are adapted from the SBML specification, in particular:

> **The Systems Biology Markup Language (SBML): Language Specification for Level 3 Version 2 Core**,
> Release 2, 29 March 2019.
>
> Michael Hucka (Chair), Frank T. Bergmann, Claudine Chaouiya, Andreas Dräger, Stefan Hoops,
> Sarah M. Keating, Matthias König, Nicolas Le Novère, Chris J. Myers, Brett G. Olivier, Sven Sahle,
> James C. Schaff, Rahuman Sheriff, Lucian P. Smith, Dagmar Waltemath, Darren J. Wilkinson and
> Fengkai Zhang.
>
> SBML is developed and maintained by the SBML Editors, <sbml-editors@sbml.org>, <https://sbml.org>.

Which packages that means, and what of each of them is typed and checked, is one page in the crate
documentation: [SBML package coverage](https://docs.rs/biodivine-lib-sbml/latest/biodivine_lib_sbml/documentation/package_coverage/index.html).

The specification text, the rule identifiers and the figures are reused here with the permission of
the SBML Editors: the class diagrams in `docs-images/` are reproduced from the specification's own SVG
sources (eight of the nine byte for byte; the SBML container figure is redrawn from the TikZ source
the specification draws it with, and `docs-images/README.md` says which is which, next to the source
of every figure). Where this documentation quotes a rule, the rule identifier is the specification's
and the wording is a summary rather than a copy.

## Roadmap

Future roadmap, including estimated development priorities:

 - [ ] **[high]** Python bindings using `pyo3` (the `sys` layer is under development).
 - [ ] **[medium]** WASM/JS bindings using `wasm-bindgen`.
 - [ ] **[medium]** Validation of the standard's `consistency` rules.
 - [ ] **[low]** Validation of the standard's `modeling` rules.
 - [ ] **[low]** Support for SBML Level 1 (documents are read and named by the `unmodelled-level` lint).
 - [ ] **[low]** Automated Level 1 => Level 2 => Level 3 migrations.
 - [x] **[high]** SBML Level 2 (Versions 1-5) and Level 3 Version 1, as deltas on the Level 3 Version 2
   model (see `documentation::design`).
 - [x] **[high]** Idiomatic MathML support for the subset SBML uses (`math::MathNode`).
 - [x] **[medium]** Hooks for incorporating packages into the validation flow (`documentation::design`
   and the `extension` module: the cast and the injected rule set).
 - [ ] Support for SBML packages. A checked item has typed objects for every element the package
   adds; the package's *validation* rules are a separate matter, and each checked item says how many
   of them are checked (`documentation::rule_coverage` has the per-rule detail, including which
   checks are partial).
   * [x] **[low]** Arrays (`arrays`: 37 of its 44 rules, plus `arrays-10204`, which is core rule 10201
     word for word and is reported under the core id. The package is a draft, "Version 0.3 alpha XX
     September 2015", and its appendix prints its rule ids from a counter, so the ids are positions;
     `src/arrays` says so)
   * [x] **[medium]** Hierarchical model composition (`comp`: 59 of its 101 rules)
   * [x] **[medium]** Distributions (`distrib`: 46 of its 52 rules, plus the extension of core rule
     10205 it states. The released specification is Version 1 Release 1 (2 April 2020), and the
     RelaxNG schema beside it is an older draft that describes a different element set: the crate types
     both, and `src/distrib` says which accessor belongs to which shape)
   * [x] **[low]** Dynamic structures (`dyn`: 24 of its 50 rules. The package is a draft, "Version 1
     Release 0.1 XX Oct 2014", and `src/dyn` says so)
   * [x] **[medium]** Flux balance constraints (`constraint`: 56 of its 109 rules)
   * [x] **[medium]** Groups (`groups`: 26 of its 32 rules)
   * [x] **[high]** Layout (`layout`: 125 of its 145 rules)
   * [ ] **[high]** Rendering
   * [x] **[medium]** Required Elements (`req`: 12 of its 17 rules; the package has no released
     specification document, so the crate implements the draft Release 0.5)
   * [ ] **[medium]** Extended MathML
   * [x] **[high]** Multistate, Multicomponent and Multicompartment Species (`multi`: 147 of its 151
     rules; the coverage page counts 156 because it does not strip the appendix's comment lines,
     156 = 147 + 4 not reported + 5 commented out)
   * [x] **[high]** Qualitative models (`qual`: 58 of its 72 rules)
   * [ ] **[low]** Spatial processes
