//! The **Distributions** package (`distrib`): the uncertainty of the values a model is built from.
//!
//! A model states numbers: a parameter is `5.13`, a species starts at `1102`, a stoichiometry is
//! `1`. Those numbers were measured, estimated or fitted, and the Distributions package is where a
//! document says how sure it is. The value keeps its number, so an interpreter without this package
//! still reads a complete model; the package adds the statistics of that number (a mean, a standard
//! deviation, a confidence interval, a distribution), which an uncertainty-aware simulation can
//! propagate and which every other tool can ignore.
//!
//! The package is metadata in the strict sense: it changes nothing about the mathematics of a model,
//! and no rule of it constrains what the model computes. What it does change is the *math* layer, in
//! two ways: it permits twelve distribution symbols as the `definitionURL` of a MathML `csymbol`
//! (`distrib-10205`), and it fixes how many inputs each of those symbols takes (`distrib-10250` to
//! `distrib-10254`).
//!
//! ## The release, and the schema draft beside it
//!
//! The specification documents of this package do **not** describe the same element set, and a reader
//! who compares them will not recognize one in the other. Two shapes exist, and this crate types both:
//!
//! | shape | where it is | added to an object | what the payload is |
//! | --- | --- | --- | --- |
//! | the release, **Version 1 Release 1, 2 April 2020** (`sbml-level-3-distrib-package-proposal.pdf`, whose file name is older than its title page; sources beside it) | `sbml-level-3/version-1/distrib/` | a `<distrib:listOfUncertainties>` list of `SBase`, whose items hold `uncertParameter` and `uncertSpan` children | nothing: the statistics are the payload |
//! | the draft schema, "Distrib Spec Version 0.14 XX March 2015" | `RelaxNG/sbml-distrib/sbml-distrib.rng` | one `<distrib:uncertainty>` child of `SBase`, or one `<distrib:drawFromDistribution>` child of `<functionDefinition>` | an UncertML document, and a list of `<distrib:distribInput>` for the function form |
//!
//! The release is what this module is written against: its validation appendix states the 52 rules
//! below, and every example document it ships uses its element set. Its version and date are on the
//! title page of the PDF, and its URL is
//! `https://co.mbine.org/specifications/sbml.level-3.version-1.distrib.version-1.release-1`.
//!
//! The schema beside it is older than the release and was never withdrawn from the repository: it
//! defines four elements: two classes of its own (`drawFromDistribution` and `distribInput`) and two
//! containers, beside an `uncertainty` whose content is an UncertML document instead of statistics. A
//! document that uses that shape is still a document the repository ships
//! (`RelaxNG/test-data/distrib/distrib-example1.xml` and `distrib-example2.xml`), so the draft's
//! classes are typed as well (`DrawFromDistribution` and `DistribInput`, beside the shared
//! `Uncertainty`), and every accessor says which of the two shapes it reads. No document of the compiled corpus binds the
//! package at all, so every rule here is checked against documents copied from the specification and
//! against documents the tests build.
//!
//! ## The object model
//!
//! | type | element | where it lives | what it is |
//! | --- | --- | --- | --- |
//! | [`Uncertainty`](crate::distrib::Uncertainty) | `<distrib:uncertainty>` | `<distrib:listOfUncertainties>` of any object, or as a direct child of any object | one set of statistical measures of that object |
//! | [`UncertParameter`](crate::distrib::UncertParameter) | `<distrib:uncertParameter>` | `<distrib:uncertainty>`, or `<distrib:listOfUncertParameters>` of a parameter | one statistic: a mean, a variance, a distribution |
//! | [`UncertSpan`](crate::distrib::UncertSpan) | `<distrib:uncertSpan>` | the same two places | one statistic that is a range: a confidence interval |
//! | [`UncertStatistic`](crate::distrib::UncertStatistic) | either of the two above | the same two places | the reading type of the class the two share |
//! | (inherited by [`UncertSpan`](crate::distrib::UncertSpan)) | `<math>`, `<distrib:listOfUncertParameters>` | the span | the formula and the nested list an `externalParameter` span may carry |
//! | [`DrawFromDistribution`](crate::distrib::DrawFromDistribution) | `<distrib:drawFromDistribution>` | `<functionDefinition>` | the draft schema's replacement of a formula by a distribution |
//! | [`DistribInput`](crate::distrib::DistribInput) | `<distrib:distribInput>` | `<distrib:listOfDistribInputs>` of a draw | one function parameter the distribution supplies |
//!
//! The three containers of the package are handed out as lists rather than as types of their own,
//! which is the crate's convention for every `listOf*` element:
//!
//! | container | accessor | holds |
//! | --- | --- | --- |
//! | `<distrib:listOfUncertainties>` | `SBase::uncertainties` | `Uncertainty` |
//! | `<distrib:listOfUncertParameters>` | `Uncertainty::uncert_parameters` and `UncertParameter::uncert_parameters` | `UncertStatistic` |
//! | `<distrib:listOfDistribInputs>` | `DrawFromDistribution::distrib_inputs` | `DistribInput` |
//!
//! One shape has no container: the statistics written as direct children of an uncertainty, which is
//! the shape every example of the release uses. `Uncertainty::uncert_statistics` reads them, and
//! `Uncertainty::push_uncert_statistic` appends one.
//!
//! ## Reading the uncertainty of a value
//!
//! ```
//! use biodivine_lib_sbml::core::{SBase, Species};
//! use biodivine_lib_sbml::distrib::{UncertParameter, UncertSpan, UncertStatistic};
//! use biodivine_lib_sbml::xml::{OptionalXmlChild, OptionalXmlProperty, XmlSupertype, XmlWrapper};
//! use biodivine_lib_sbml::Sbml;
//!
//! let document = Sbml::read_path("test-inputs/distrib/confidence-intervals.xml")
//!     .expect("The example is a readable document.");
//! let model = document.model().get().expect("The example has a model");
//! let species = model.species().get().expect("The example has species").get(0);
//!
//! // One set of measures, written as a `listOfUncertainties` child of the species.
//! let uncertainty = species
//!     .uncertainties()
//!     .get()
//!     .expect("The first species carries an uncertainty")
//!     .get(0);
//! let statistics = uncertainty.uncert_statistics();
//! assert_eq!(statistics.len(), 1);
//!
//! // The statistic is a parameter with a value and a kind, and the kind is what it means.
//! let deviation: UncertParameter = statistics[0]
//!     .try_downcast()
//!     .expect("The first measure is a single value, not a span");
//! assert_eq!(deviation.kind().get(), Some("standardDeviation".to_string()));
//! assert_eq!(deviation.value().get(), Some(0.3));
//!
//! // A span is the other class of measure, and it has two ends instead of one value.
//! let parameter = model.parameters().get().expect("The example has parameters").get(0);
//! let span: UncertSpan = parameter
//!     .uncertainties()
//!     .get()
//!     .expect("The first parameter carries an uncertainty")
//!     .get(0)
//!     .uncert_statistics()[0]
//!     .try_downcast()
//!     .expect("A confidence interval is a span");
//! assert_eq!(span.kind().get(), Some("confidenceInterval".to_string()));
//! assert_eq!(span.value_lower().get(), Some(5.0));
//! assert_eq!(span.value_upper().get(), Some(5.32));
//! // A span is also a parameter: the two classes are not disjoint.
//! let as_parameter: &UncertStatistic = &statistics[0];
//! assert!(as_parameter.try_downcast::<UncertParameter>().is_some());
//! ```
//!
//! The example reads values with `OptionalXmlProperty::get`, which panics when the attribute is
//! absent; a document may omit any of them, and `get()` on the accessor itself answers `None`.
//!
//! ## Which of the package's rules are checked
//!
//! The package's validation appendix
//! (`sbml-level-3/version-1/distrib/apdx-validation.tex`) states **52** rules. This crate reports
//! **46** of them under their own ids, checks one more under the id of the core rule it extends, and
//! does not check the remaining five. The three buckets are the maintained statement of the gap, and
//! `the_rule_lists_add_up` fails when a rule moves from one to another without the module
//! documentation moving with it.
//!
//! ### The 46 rules reported under their own ids
//!
//! | what the rules are about | rules | where the check lives |
//! | --- | --- | --- |
//! | the number of arguments of a distribution symbol | `distrib-10250`, `distrib-10251`, `distrib-10252`, `distrib-10253`, `distrib-10254` | the package's document pass, which walks the `apply` elements whose first child is one of the package's `csymbol` values |
//! | the identifier space of the package | `distrib-10301` (a `distrib:id` is unique in the model), `distrib-10302` (its syntax is an `SId`) | the document pass (uniqueness, against the model's core identifiers and the package's) and the value-rule table of `constants::package_value_rules` (the syntax) |
//! | the declaration of the package on the `<sbml>` container | `distrib-20101` (the attribute is present), `distrib-20102` (its value is a boolean), `distrib-20103` (its value is `true`) | the document pass (presence) and the value-rule table (both values) |
//! | the attributes each class permits | `distrib-20203`, `distrib-20301`, `distrib-20303`, `distrib-20311`, `distrib-20312`, `distrib-20401`, `distrib-20404`, `distrib-20501`, `distrib-20503` | the element tables (the core half, under the element's rule id) and the package-attribute table (the package half) |
//! | the only children a class permits, and the child an object permits at most once | `distrib-20201` (at most one `listOfUncertainties` on any object), `distrib-20202`, `distrib-20302`, `distrib-20304`, `distrib-20310`, `distrib-20402`, `distrib-20403`, `distrib-20502` | `ALLOWED_CHILDREN`, `UNIQUE_CHILDREN` and `REQUIRED_ATTRIBUTES`, with the rule id in the `tag_to_*_rule_id` map the type check reads |
//! | the data type of an attribute | `distrib-20305` (`type` of a parameter), `distrib-20306` (`value`), `distrib-20505` (`valueLower`), `distrib-20507` (`valueUpper`), `distrib-20552` (`type` of a span) | the value-rule table |
//! | a reference into the model | `distrib-20307` (`var`), `distrib-20308` (`units`), `distrib-20504` (`varLower`), `distrib-20506` (`varUpper`) | the document pass, which reads the identifiers of the model once |
//! | the attributes a kind of statistic permits | `distrib-20350` (`value` or `var`, not both), `distrib-20352` (no `definitionURL`), `distrib-20354` (a distribution has no `value` or `var`), `distrib-20550` (`valueLower` or `varLower`), `distrib-20551` (`valueUpper` or `varUpper`), `distrib-20553` (a span has no `value`, `var` or `definitionURL`) | the document pass, one check per family |
//! | the children a kind of statistic permits | `distrib-20353`, `distrib-20554` | the document pass |
//! | the measures of one uncertainty are unique per kind | `distrib-20450` (parameters), `distrib-20451` (spans) | the document pass |
//!
//! ### The rule the crate checks under the id of the core rule it extends
//!
//! `distrib-10205` extends the permitted `definitionURL` values of core rule 10205 with the twelve
//! distribution symbols, and the crate implements exactly that: the set lives in
//! `constants::element::MATHML_PACKAGE_DEFINITION_URLS`, the
//! math validation consults it, and a value nobody permits is reported. The report carries the id
//! `10205`, not `distrib-10205`, because the rule that an issue applies is the core rule with a wider
//! set: a value that is not in the extended set is not a Distributions value either, so reporting the
//! package's id would name a rule that does not state the requirement. The id is therefore not
//! enabled in `validated-rules.txt`, and the count above does not include it: the extension is
//! checked, and it is checked as the core rule states it.
//!
//! ### The five rules this crate does not check, and why
//!
//! | reason | rules | what a check would need |
//! | --- | --- | --- |
//! | the rule is about the declaration of the namespace itself | `distrib-10101`, `distrib-10102` | nothing to add here: the crate reports core rule 10102 for an element in a namespace no specification defines, and resolves the declaration through `Sbml::declared_package_prefix` |
//! | the value is `xs:string`, so no XML text violates it | `distrib-10303` (`name`), `distrib-20309` (`definitionURL`) | nothing: each states that the value "must have a value of data type `string`", and `xs:string` admits every character sequence a parsed document can hold, so no check of it can fail; both ids are documented as disabled in `validated-rules.txt` for that reason |
//! | the appendix gives two ids the same sentence | `distrib-20351` | a distinction between `distrib-20350` and `distrib-20351`: both read "An UncertParameter object may define either the attribute `value` or the attribute `var`, but not both", so a check cannot tell which of the two a document violates. The crate reports `distrib-20350` for the pair |
//!
//! ### The rule text and the package's own examples disagree in one place
//!
//! Rule `distrib-20403` says an `Uncertainty` may contain "one and only one instance of the
//! ListOfUncertParameters element", but the release's own examples write the statistics as direct
//! children of `<distrib:uncertainty>` in the simple cases and use the container in the nested ones,
//! and its figure does not show a container on the class either. The crate therefore checks the half
//! both shapes agree on (at most one container, rule `distrib-20403`'s uniqueness clause) and reads
//! the direct children as the class's other shape. The presence clause is not checked, because
//! requiring it would report the examples the release ships that use the direct-child shape.
//!
//! Two smaller disagreements are worth knowing because they change what a valid document looks like:
//!
//!  * the appendix spells one kind of statistic `coeffientOfVariation` and the normative list of
//!    `UncertKind` values spells it `coefficientOfVariation`; the crate accepts both, because neither
//!    spelling can be called wrong and the type table is the one that defines the values;
//!  * the appendix's rules for the `UncertParameter` and `UncertSpan` attributes are written as two
//!    rules per class (a core half and a package half), which is the shape the crate's element tables
//!    and package-attribute table split between them; the ids they carry are the ones in the table
//!    above.
//!
//! ### Which rules report a child of the wrong namespace
//!
//! Four of the package's classes state their content model in one sentence, and the class that owns
//! the sentence decides which rule a stray child is reported under. The rule ids name the class in
//! their text, so the report does not cross classes even where the two classes are related by
//! inheritance:
//!
//!  * a child of a `<distrib:listOfUncertainties>` that is not an `uncertainty` is reported under
//!    `distrib-20202`, whichever SBML namespace it is in;
//!  * a child of an `uncertainty` is reported under `distrib-20402` when it is in a core namespace and
//!    under `distrib-20403` when it is in the Distributions namespace, because those are the two rules
//!    that state the two halves;
//!  * a child of an `uncertParameter` is reported under `distrib-20302` (core) or `distrib-20304`
//!    (Distributions), for the same reason;
//!  * a child of an `uncertSpan` is reported under `distrib-20502` when it is in a core namespace, and
//!    under **core rule 10102** when it is in the Distributions namespace: no rule of the appendix
//!    states which elements of the package a span may contain, and a report under a rule whose text
//!    does not say it would name a requirement the specification does not state. The same holds for a
//!    duplicate of a child a span may carry at most once (a second `listOfUncertParameters`);
//!  * a child of a `<distrib:listOfUncertParameters>` is reported under `distrib-20310`, one sentence
//!    for both namespaces.
//!
//! One rule is checked on a class its text does not name, and it is the only such case: rule
//! `distrib-20308` is about the `units` attribute "on an UncertParameter", and an `UncertSpan` carries
//! the attribute by inheritance, so the crate checks the value on both classes and reports it under
//! that id. The alternative was a second id nobody states. The unique-child half of `distrib-20304` is
//! not applied to a span for the opposite reason (the rule names the parameter class and no other rule
//! states the span's content model), which is the entry above.
//!
//! ## The `<sbml>` declaration, clause by clause
//!
//! The package changes nothing about the one attribute every Level 3 document carries except its own
//! namespace's `required`, and its three rules about it are worth stating in one place:
//!
//!  * **the attribute must be present** (rule `distrib-20101`): checked, by the package's document
//!    pass. This is the one package whose presence rule the crate reports for a document that declares
//!    the namespace, and it is why a document that declares Distributions and omits `distrib:required`
//!    earns a report rather than silence. The declaration is also what
//!    [`Sbml::declared_package_prefix`](crate::Sbml::declared_package_prefix) resolves through, and that
//!    method needs the attribute too, so the typed package accessors of such a document answer `None`:
//!    a document that does not say `required` does not say it uses the package;
//!  * **the value must be a boolean** (rule `distrib-20102`): a row of the value-rule table, applied by
//!    the same document pass. A value that is not a boolean is reported under that id and not under the
//!    value rule below it, because the partition between the two is the type;
//!  * **the value must be `true`** (rule `distrib-20103`): the second value row. A document may not
//!    declare Distributions as optional, which is what makes the package the one whose statements
//!    [`crate::req`] cannot vouch for: a `changedBy` that names Distributions and declares it optional
//!    violates both `req-20205` and `distrib-20103`.
//!
//! ## What the package does not type
//!
//! The UncertML payload of the schema draft is a foreign vocabulary (`http://www.uncertml.org/3.0`)
//! that the schema leaves open: any element, any attribute and any depth. The crate reads it as raw
//! XML (`DrawFromDistribution::payload` hands it out), writes it back unchanged, and does not interpret
//! it, because interpreting it means implementing a second specification that no rule of this package
//! constrains. The vocabulary counts as a *foreign* namespace for rule 10102 wherever it appears, not
//! only under the two elements the schema permits it in: that rule forbids undefined elements "in the
//! SBML Level 3 Core namespace or in a SBML Level 3 package namespace", and a payload vocabulary is
//! neither, so the narrowing is not package-specific.
//!
//! Two requirements of the specification have no rule id, and the crate therefore does not report
//! them. A consumer that needs either decides it itself:
//!
//!  * a `definitionURL` is *required* on a statistic of kind `externalParameter` (the specification's
//!    section on the attribute: it "must be used when the `type` of the `UncertParameter` is
//!    `externalParameter`"), and no rule of the appendix states the requirement, so
//!    `<distrib:uncertParameter distrib:type="externalParameter" distrib:value="3"/>` is accepted;
//!  * the value of a span's lower end "must be lesser or equal to the value of the upper end, at the
//!    initial conditions of the model", which depends on the values the model computes and has no rule
//!    id either. A caller compares [`UncertSpan::value_lower`](crate::distrib::UncertSpan::value_lower)
//!    with [`UncertSpan::value_upper`](crate::distrib::UncertSpan::value_upper), and the crate does not
//!    compare across references.
//!
//! ## Where to read next
//!
//! The package specification is *The Distributions Package for SBML Level 3*, Version 1 Release 1
//! (2 April 2020), in `sbml-level-3/version-1/distrib/`. "The extended `SBase` class" introduces the
//! uncertainty, "The `Uncertainty` class" the set of measures, "The `UncertParameter` class" and "The
//! `UncertSpan` class" the two statistics, and "Extended `Math`" the distribution symbols. The example
//! documents of the release are in `sbml-level-3/version-1/distrib/examples/`, and four of them are
//! copied into `test-inputs/distrib/` for the tests here, together with the two schema-test-data
//! documents of the draft shape.
//!
//! For the crate, [`crate::core::SBase`] is the type the package extends, [`crate::math`] is where the
//! distribution symbols live, and [`crate::req`] is the package a document uses to say that a
//! consumer without Distributions cannot use a value.

mod distrib_input;
mod draw_from_distribution;
mod uncert_parameter;
mod uncert_span;
mod uncert_statistic;
mod uncertainty;
pub(crate) mod validation;

pub use distrib_input::DistribInput;
pub use draw_from_distribution::DrawFromDistribution;
pub use uncert_parameter::UncertParameter;
pub use uncert_span::UncertSpan;
pub use uncert_statistic::UncertStatistic;
pub use uncertainty::Uncertainty;

#[cfg(test)]
mod tests;
