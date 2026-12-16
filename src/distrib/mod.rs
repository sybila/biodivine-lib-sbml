//! The **Distributions** package (`distrib`): the [`Uncertainty`] of a value and the
//! [statistics](crate::distrib::UncertParameter) that describe it, including the
//! [spans](crate::distrib::UncertSpan) and the distribution symbols of the MathML layer.
//!
//! ## Overview
//!
//! A model states numbers: a parameter is `5.13`, a species starts at `1102`, a stoichiometry is `1`.
//! Those numbers were measured, estimated or fitted, and this package is where a document says how sure
//! it is. A value keeps its number, so a reader without the package still reads a complete model; the
//! package adds the statistics of that number (a mean, a standard deviation, a confidence interval, a
//! distribution), which an uncertainty-aware tool propagates and every other tool ignores. It also
//! widens the formula layer: twelve distribution symbols are permitted as the `definitionUrl` of a
//! MathML `csymbol`, and the number of inputs each of them takes is fixed.
//!
//! This page adapts the *SBML Level 3 Package Specification for Distributions, Version 1*, Version 1
//! Release 1 (2 April 2020), by Lucian P. Smith and Stuart L. Moodie; the text is reused with the
//! permission of the SBML Editors, whose full attribution is on the [crate root](crate).
//!
//! ## Example
//!
//! One parameter carries both a standard deviation and a confidence interval.
//! [Related SBML model](https://github.com/sybila/biodivine-lib-sbml/blob/main/test-inputs/distrib/confidence-intervals.xml)
//!
//! ```rust
//! use biodivine_lib_sbml::core::SBase;
//! use biodivine_lib_sbml::distrib::{UncertParameter, UncertSpan};
//! use biodivine_lib_sbml::xml::{
//!     OptionalXmlChild, OptionalXmlProperty, RequiredXmlProperty, XmlSupertype,
//! };
//! use biodivine_lib_sbml::Sbml;
//!
//! let document = Sbml::read_str(r#"
//! <sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="1"
//!       xmlns:distrib="http://www.sbml.org/sbml/level3/version1/distrib/version1" distrib:required="true">
//!   <model>
//!     <listOfParameters>
//!       <parameter id="rate" value="5.13" constant="true">
//!         <distrib:listOfUncertainties>
//!           <distrib:uncertainty>
//!             <distrib:uncertParameter distrib:type="standardDeviation" distrib:value="0.3"/>
//!             <distrib:uncertSpan distrib:type="confidenceInterval"
//!                                 distrib:valueLower="5" distrib:valueUpper="5.32"/>
//!           </distrib:uncertainty>
//!         </distrib:listOfUncertainties>
//!       </parameter>
//!     </listOfParameters>
//!   </model>
//! </sbml>"#).unwrap();
//! # assert!(document.validate().unwrap().is_empty());
//!
//! let model = document.model().get().unwrap();
//! let rate = model.parameters().get().unwrap().get(0);
//! let uncertainty = rate.uncertainties().get().unwrap().get(0);
//! let statistics = uncertainty.uncert_statistics();
//!
//! let deviation: UncertParameter = statistics[0].try_downcast().unwrap();
//! assert_eq!(deviation.kind().get(), "standardDeviation");
//! assert_eq!(deviation.value().get(), Some(0.3));
//!
//! let span: UncertSpan = statistics[1].try_downcast().unwrap();
//! assert_eq!(span.kind().get(), "confidenceInterval");
//! assert_eq!(span.value_lower().get(), Some(5.0));
//! assert_eq!(span.value_upper().get(), Some(5.32));
//! ```
//!
//! ## Rule coverage
//!
//! Which of the package's rules this crate reports, and which it does not, is [the package's row on
//! the coverage page](crate::documentation::package_coverage#package-distrib). One rule is reported
//! under the id of the core rule it extends: `distrib-10205` widens the `definitionUrl` values core
//! rule `10205` permits, so the crate reports a violation of it under `10205`.
//!
//! ## Gaps
//!
//!  * **Two element sets share the namespace.** The release states `uncertainty` and
//!    `listOfUncertainties`; the older schema beside it states `drawFromDistribution` and its inputs,
//!    and the package's own test data still uses that shape. Both are typed, and each accessor's
//!    documentation says which shape it reads.
//!  * **The UncertML payload is not interpreted.** The schema leaves it open (any element, any depth),
//!    so it is read and written as raw XML rather than implemented as a second specification.
//!  * **Two requirements of the package have no rule id**, and the crate reports neither: a
//!    `definitionUrl` is required on a statistic of kind `externalParameter`, and a span's lower end
//!    must not exceed its upper end at the initial conditions of the model. A consumer compares the
//!    two values itself.
//!
//! ## Where to read next
//!
//! Read [`Uncertainty`] first: it is one set of measures of one object.
//! Then [`UncertParameter`] and [`UncertSpan`],
//! the two kinds of statistic, which are read through [`UncertStatistic`].
//! [`crate::math`] is where the distribution symbols live, [`crate::core::SBase`] is the type the
//! package extends, and [`crate::req`] is how a document says whether a consumer can still use a value.
//!
//! ## Outside this crate
//!
//! The book chapter on the packages of SBML is `biodivine-book/src/sbml/levels-versions-and-packages.md`, and
//! the formula layer the package widens is `biodivine-book/src/sbml/formulas.md`.
//!
//! ## The rules this module reports
//!
//! ### The release, and the schema draft beside it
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
//! defines four elements: two classes of its own (`drawFromDistribution` and `distribInput`), the
//! list of the inputs (`listOfDistribInputs`), and an `uncertainty` whose content is an UncertML
//! document instead of statistics. A
//! document that uses that shape is still a document the repository ships
//! (`RelaxNG/test-data/distrib/distrib-example1.xml` and `distrib-example2.xml`), so the draft's
//! classes are typed as well (`DrawFromDistribution` and `DistribInput`, beside the shared
//! `Uncertainty`), and every accessor says which of the two shapes it reads. No rule of the
//! release's appendix names the draft's classes, so the schema's own constraints are what the crate
//! checks them against, and a violation is reported under the crate's fallbacks: the content model
//! (an empty `<distrib:listOfDistribInputs>`, a second `<distrib:drawFromDistribution>` under one
//! `<functionDefinition>`) under core rule `10102`, the same fallback a span's content model uses,
//! and a `distribInput` without the `index` the schema requires under the library's `SANITY_CHECK`
//! lint. The draft's `distribInput` also carries a `distrib:id`, which the document pass checks for
//! uniqueness under `distrib-10301` and the value-rule table for syntax under `distrib-10302`,
//! although those rules name the release's classes, because the schema types the attribute as the
//! same `SId` in the same identifier space. No document of the compiled corpus binds the
//! package at all, so every rule here is checked against documents copied from the specification and
//! against documents the tests build.
//!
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
//!  * the comparison of an enumerated value against its permitted set is case-insensitive: the
//!    value-rule table lower-cases both sides before it compares, and the document pass reads the
//!    kind lower-cased, so `distrib:type="MEAN"` is accepted although the appendix's list spells the
//!    kind `mean` (and `Mean` beside `mean` in one uncertainty is the one duplicated measure rule
//!    `distrib-20450` reports). The letter of the rule is the camelCase list; the lenient read is
//!    the shared engine's convention for every enumerated value, not a decision this package makes
//!    on its own;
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
//! One rule is checked on a class its text does not name, and it is the only such case among the
//! release's classes: rule `distrib-20308` is about the `units` attribute "on an UncertParameter",
//! and an `UncertSpan` carries the attribute by inheritance, so the crate checks the value on both
//! classes and reports it under that id. (The schema draft's `distribInput` extends the same
//! treatment to its `distrib:id`, as the draft paragraph records.) The alternative was a second id
//! nobody states. The unique-child half of `distrib-20304` is
//! not applied to a span for the opposite reason (the rule names the parameter class and no other rule
//! states the span's content model), which is the entry above.
//!
//!
//! ### The `<sbml>` declaration, clause by clause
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
//!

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
