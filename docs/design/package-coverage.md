# SBML package coverage, package by package

This page answers three questions about every Level 3 package, in one row each: whether this crate
types the package's elements, how many rules the specification states for it, and how many of them the
crate reports (and how many of those the corpus gate compares). Anything that is not typed or not reported says why, and every number is one a reader
can re-derive from a file in this repository.

The mechanical statements of the same coverage are the generated
[rule coverage page](crate::documentation::rule_coverage), which lists every rule with its status, and
the module page of each package that states its ids, which lists the ids the crate reports and the
ids it does not (the `source` column below says which rows have one). This
page is the overview: it routes to those two, and it is the place where the decision not to type a
package is written down.

[What SBML consists of](crate::documentation::specification) is the other half of the picture and it is
deliberately a different page: that one is the map (which level, version and package is what, and which
module of this crate implements it), and this one is the verdict (what is typed, what is checked, what
is not and why). Where the two overlap, the map sends a reader here for the numbers.

## The numbers, and where they come from

| column | what it counts | where it comes from |
| --- | --- | --- |
| rules | the rules the package's specification states, as the matrix holds them for Level 3 Version 1: every id the appendix prints, including the ones it prints inside a comment | `spec-coverage/rules.csv`, rendered with its per-rule status by [rule coverage](crate::documentation::rule_coverage) |
| reported | the rule ids the crate can report for the package, i.e. the ids with a descriptor in the rule table of `src/validation/rules.rs` | the rule table, generated into `docs/design/rule-coverage.md` and pinned by `tests::the_page_numbers_are_the_crate_numbers` |
| compared | the ids of those that `validated-rules.txt` enables, i.e. the ones the corpus gate compares against the SBML test suite | `validated-rules.txt` |
| elsewhere | rules the crate checks under the id of another rule, so that the package's own count does not include them | the module page of the package |
| unchecked | rules − reported − elsewhere: no report of this crate names the rule | computed from the three numbers beside it |
| source | which of three files the reported number comes from: the `rule table`, the package's `module page` (when the module states its ids itself), or the `lint` (when the package has no id at all). The FBC Version 3 row says `nothing to count`, because the version has no schema to count rules in | one of those four tokens |

A "reported" id is not the same as a "compared" one. An id the crate can report is one a check of this
crate emits; an id `validated-rules.txt` enables is one whose reports are compared with the test
suite's expectation files. The packages whose two numbers differ (FBC, Layout and Qual) report ids they
do not compare: which of an id's reports are compared is a separate unit of work, and
[rule coverage](crate::documentation::rule_coverage) is the page that says per id whether it is.

Two caveats apply to the whole table. First, the package documents of this checkout are not all
released specifications: the Arrays schema says "Version 0.3 alpha XX September 2015", the Dynamic
Structures schema says "Version 1 Release 0.1 XX Oct 2014", and the Distributions schema is an older
draft of that package beside its release. Where a package is typed from a draft, its module page says
which draft and what would change with a release. Second, no document of the compiled corpus binds
`arrays`, `distrib`, `dyn` or `req`, so their rules are checked against the documents the
specification ships and against documents the crate's tests build, and their rows cannot move the
corpus census.

## The table

Each package name links to its own section below, where the reasons live. Every section heading has the
form `Package: <name>`, so the anchors this page offers to other documents are one per package and
stable: `#package-arrays`, `#package-comp`, `#package-distrib`, `#package-dyn`, `#package-fbc`,
`#package-fbc-version-3`, `#package-groups`, `#package-layout`, `#package-multi`, `#package-qual`,
`#package-render`, `#package-req`, `#package-spatial`.

| package | typed | rules | reported | compared | elsewhere | unchecked | source |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [arrays](#package-arrays) | yes | 44 | 37 | 37 | 1 | 6 | module page |
| [comp](#package-comp) | yes | 101 | 90 | 90 | 0 | 11 | module page |
| [distrib](#package-distrib) | yes | 52 | 46 | 46 | 1 | 5 | module page |
| [dyn](#package-dyn) | yes | 50 | 24 | 24 | 0 | 26 | module page |
| [fbc](#package-fbc) | yes | 109 | 73 | 72 | 0 | 36 | rule table |
| [fbc version 3](#package-fbc-version-3) | no, out of scope | 0 | 0 | 0 | 0 | 0 | nothing to count |
| [groups](#package-groups) | yes | 32 | 27 | 27 | 0 | 5 | module page |
| [layout](#package-layout) | yes | 145 | 140 | 132 | 0 | 5 | rule table |
| [multi](#package-multi) | yes | 156 | 147 | 147 | 0 | 9 | module page |
| [qual](#package-qual) | yes | 72 | 64 | 61 | 0 | 8 | rule table |
| [render](#package-render) | no, out of scope | 238 | 0 | 0 | 0 | 238 | lint |
| [req](#package-req) | yes | 17 | 13 | 13 | 0 | 4 | module page |
| [spatial](#package-spatial) | no, out of scope | 336 | 0 | 0 | 0 | 336 | lint |

Two things the `rules` cell does not say, and in each case another page prints the other figure.
First, the five ids `multi`'s appendix prints inside a comment are rows of the matrix, so they are in
its `156` here and in its `unchecked` column, while the released rules of the package - the count the
README's package table prints - are the appendix's `151`; the generated [rule
coverage](crate::documentation::rule_coverage) page prints `156` as well, because it counts the same
matrix rows. Second, that page's `rules` column sums a package over every level the matrix holds it
at, where this table counts one level in a row: `comp` reads `199` there (`101` rules at Level 3
Version 1 plus `98` at Version 2) and `dyn` `100` (`50` at each level). Every other package is in the
matrix at one level only, which is why its two figures agree.

The `fbc` row counts the one appendix the checkout holds, which is the Version 3 sources in
`sbml-level-3/version-1/fbc/spec/` (`\packageVersion{Version 3, Release 1}`); the crate's tables are
Version 2, so its reported ids are the ones the two versions share, which is why its source is the
rule table rather than a module page that states a per-version count. The `fbc version 3` row is the one
row outside the matrix, and it counts nothing because the version has no schema here: see
[its section](#package-fbc-version-3).

## What a document of an untyped package gets

The user-visible consequence of the rows that say "no" is one library lint, `unmodelled-package`: a
document that declares a package this crate does not type is reported once, with the package named, so
that "no issues" never means "checked" for content the crate did not read. The lint names `render` and
`spatial` today, and a package namespace the table of published namespaces has no modelled version of,
which includes the invented packages the corpus uses to test a consumer (`appear`, `extra`). Typing a
package removes it from the lint by registering its namespace, with no second list to keep in step;
`tests::the_lint_names_exactly_the_untyped_packages` pins the set, and the lint's own test
`a_typed_package_is_reported_only_under_a_url_it_does_not_accept` pins that no package the crate types
is ever named under one of its accepted URLs.

The lint decides by the namespace **URL**, so it also names a package the crate types when the document
binds it under a URL that is not one the crate accepts: a package version no specification publishes
(`.../layout/version2`) or a core level and version the crate does not know
(`.../level3/version3/layout/version1`). The crate's readers look for that package's names in its accepted
URLs, so such content is as unread as an untyped package's, and the message says which of the two cases
it is.

The accepted URLs of a package are its published ones and, for every URL published against Level 3
Version 1, its **Level 3 Version 2 spelling** (`.../level3/version2/layout/version1`). No specification
defines that spelling - a package is used unchanged, under its Level 3 Version 1 URL, in a Level 3
Version 2 document - but libSBML builds a package URL from the document's level and version, so documents
written by libSBML-based tools carry it (`test-inputs/model.sbml` and `test-inputs/Mukandavire2020.xml`
are two). The crate reads such a URL as an alias of the published version it spells: the content is
typed and validated exactly as under the published URL (the whole test corpus validates to the same
reports with every package URL rewritten to its alias), the public `*_NAMESPACE_URLS` sets keep listing
the published versions only, and a name the crate adds to such a document follows the document's binding
rather than rebinding its prefix. [The design decisions](crate::documentation::design) record why,
as D20.


## Package: arrays

Typed: `src/arrays`, the four elements and five attributes of the package and the two `SBase`
extensions (`listOfDimensions` with `dimension`, `listOfIndices` with `index`, both permitted on every
object, which rules `arrays-20106` to `arrays-20108` restrict), registered under
`http://www.sbml.org/sbml/level3/version1/arrays/version1`. The table above counts its rules; every
reported rule is compared, and one more, `arrays-10204`, is checked as the core rule 10201 whose
sentence it repeats, so its report carries the core id and the count above does not include it. The
6 that no id reports are the two namespace-declaration rules, the permission rule `arrays-10205`
(which the core rule 10202 extension carries), the two out-of-bounds rules (which need a MathML
evaluator), and `arrays-20116` (a `should` rule that does not say which object it is about). The
module page lists every id with its reason, and this page counts the appendix once.

The package is a **draft**: the schema header says "Version 0.3 alpha XX September 2015", and its
appendix prints each rule id from a counter rather than writing it down. The coverage matrix holds the
44 ids the derivation in `scripts/spec_coverage.py` produces from that counter, and because an id is a
position in its subsection, a revised appendix renumbers the rules after an insertion. The one
specification example (`test-inputs/arrays/arrays-example1.xml`, copied verbatim) is also the package's
one known defect: its three species name an arrayed compartment and carry no index for it, so rule
`arrays-20115` reports each of them, and [`crate::arrays`] states that finding. The
MathML side is typed only as far as the rules go: `vector` and `selector` are accepted, and
`MathNode` has no node for either. Read [`crate::arrays`] next.

## Package: comp

Typed: `src/comp`, the 15 elements and 14 attributes of Version 1 (the 13 the release schema holds,
plus `comp:md5`, which the schema omits and the rules state). The table above counts its rules; the
reported ones are the attribute sets, the data types, the content models, the single target of each
pointing class, the resolution of a submodel's `comp:modelRef`, the identifier namespaces of the
package and of the core, the `anyURI` syntax of an external model's `comp:source`, the cycles of
submodel references, the objects a reference names in the model that contains it, the deprecated
`sbaseRef` spelling, and - with the resolver of the composition pass - what every reference of the
package names in the model it resolves in (`comp-20701` to `comp-20705`), what may reference an
object and how often (`comp-20714`, `comp-20804`, `comp-21010`), what a replacement must match in
the element it replaces (`comp-21201` to `comp-21204`), and the units a replacement's conversion
factor has to connect (`comp-10501`). Three of the reported ids (`comp-20715`, `comp-20805`,
`comp-20904`) are rules the Version 2 appendix adds. The rules that are not need either a rule text
no XML document can violate (two are `xs:string`), a rule the appendix withdraws or comments out, a
second document the crate never opens, or the `comp-10101`/`comp-10102` pair about the declaration
of the namespace itself (which the crate answers with the half of core rule 10102 it can). Version 2
(98 rules of its own in the matrix, three of them new) has no schema in this checkout. Read
[`crate::comp`](crate::comp) next.

## Package: distrib

Typed: `src/distrib`, both shapes of the package. The release (Version 1 Release 1, 2 April 2020)
defines `Uncertainty`, `UncertParameter` and `UncertSpan` under a `listOfUncertainties` list; the
RelaxNG schema beside it is an older draft (Version 0.14, March 2015) with `drawFromDistribution`,
`distribInput` and an `SBase`-level `uncertainty`, and its two classes are typed as well because the
schema test-data of the repository uses them. The table above counts its rules; one more,
`distrib-10205`, is checked as the core rule 10205 it extends, so its report carries the core id and
the count above does not include it. The five that no id reports are the namespace-declaration pair, the
two `xs:string` rules, and one rule the appendix duplicates. The package adds no attribute to a core
element and states no rule about the attributes a core element may carry, so an invented `distrib:`
attribute on a core element is not reported; what the package's rule set constrains is the attributes
of its own classes. Read [`crate::distrib`](crate::distrib) next.

## Package: dyn

Typed: `src/dyn`, the four elements and six attributes of the package and the three extensions of core
classes (`dyn:cboTerm` on every `SBase`, `dyn:applyToAll` and a list of references on `event`, a list of
spatial components on `compartment`), registered under
`http://www.sbml.org/sbml/level3/version1/dyn/version1`. The table above counts its rules; every
reported rule is compared, and nothing is checked under another package's id. The 26 that no id
reports are the two namespace rules, the 19 consistency rules (the 18 CBO recommendations for
`dyn:cboTerm` and the order of a compartment's `spatialIndex` values), the `xs:anyURI` rule about the
term's syntax, two rules whose sentences grant a permission no document can violate, one rule that
states a meaning rather than a constraint, and the borrowed `comp-20101`. The module page lists
every id with its reason, and this page counts the appendix once.

The checkout holds a draft of the package (the schema header says "Version 1 Release 0.1 XX Oct 2014", and
the specification's introduction still asks for the URL of its own proposal), and no document of the
compiled corpus binds it, so the 24 reports are checked against five documents: the two copies of the
schema test data (one of which is the specification's third example with its `groups` part dropped, so it
violates `dyn-20306`), the specification's second example (the lattice model, which is the only
specification document that uses the spatial half and the only one that uses this package together with
Hierarchical Model Composition), the complete form of its third example, and a hand-written document that
the module page links to alongside its inline example. `test-inputs/README.md` states each one's source and checksum. Read
`crate::dyn` next.

The row's 50 is the rule count of Level 3 Version 1, which is the version the row of the table counts.
The matrix also holds the package at Level 3 Version 2, with the same 50 ids, because the draft that
defines it is the same appendix at both levels and the checkout has no Version 2 schema and no Version 2
namespace, so the package appears twice in `spec-coverage/rules.csv` and this page's table counts it
once. The matrix's `implemented` rows for the package at each level are the 24 ids the rule table has
for it plus the one borrowed id, `comp-20101` (the draft reuses it for a rule about `dyn:cboTerm`): the
crate reports `comp-20101` for the comp rule of that id and no `dyn` id under it, which is why this
row's `reported` is 24 and not 25. The reason to visit the module again is a released specification,
not a design decision.

## Package: fbc

Typed, with a ruled boundary: `src/constraint` types the Version 2 element set (gene products,
objectives, flux bounds) and reports a subset of the ids the appendix in this checkout uses, of
which `validated-rules.txt` enables the compared ones; the table above states both counts. The
appendix belongs to the Version 3 sources, and the ids are shared across the three versions, so the
counts mix versions in a way the module can only describe: the identifier-union rule `fbc-10301` is
reported by a document pass
(`src/constraint/validation`), on the later element of every collision an `fbc:id` takes part in,
and the attribute set of the Version 1 flux-bounds container (`fbc-20205`) by the same pass, because
the container has no typed class for the type check to reach.

The attribute set of a class the crate models is one row of the package-attribute table per class
(`fbc-20206`, `-20209` for a `<model>`, `-20212`, `-20301`, `-20503`, `-20603`, `-20702`, `-20803`,
`-20903`, `-21203`), which states the package's half of the class's attribute-set rule next to the
element table's core half; the two halves are reported under the *two* rules the appendix states for
them, so a stray core attribute on an `<objective>` is `fbc-20501` and a stray Flux Balance
Constraints one is `fbc-20503`, and the same pair exists for a `fluxObjective`
(`fbc-20601`/`-20603`), a `geneProductRef` (`fbc-20901`/`-20903`) and a `geneProduct`
(`fbc-21201`/`-21203`). A `geneProductAssociation` states its core half (`fbc-20801`) beside the
package half (`fbc-20803`) like the four; the two gene-product operators `GeneAnd` and `GeneOr`
state theirs alone (`fbc-21001`, `fbc-21101`), they carrying no attribute of the package's own
namespace in any version.

The six elements of the Version 3 appendix this crate has no element table for have no row — the
four user-defined-constraint classes, `listOfKeyValuePairs` (whose attribute set is two rules,
`fbc-201508` requiring `fbc:xmlns` and `fbc-21509` stating the core half) and `keyValuePair` —
because a row would police half a sentence while the other half stayed invisible, and the Version 1
and Version 2 `fbc:fluxBound` (`fbc-20403`) is in the same position.

Which versions a rule reaches is a decision of its own: the package's value rules apply to the
documents of every published version of the package, except the four the Version 3 appendix retires
(`fbc-20202`, `fbc-20203`, `fbc-20205`, `fbc-20302`) and except the one value rule only Version 3
states (`fbc-20304`), and the `crate::constants::packages` withdrawal table is where that is
recorded. The same reach is what the package's *cross-element* rules have: a bound that names a
parameter, a strict model's bound parameters and species references, and a gene-product reference
that names a gene product are the same sentences in every version, so they are reported on the
documents of every version. The typed content model stays with the Version 2 tables. Rule
`fbc-20209` also checks the required `fbc:strict` attribute on both Version 2 and Version 3 models.
The attribute-set rules of the four classes above are that family too, and the sentence they
state is the same in every version, so the package's element walk asks their two questions of a
document that binds another version - the typed walk hands out no typed view of such a class, which
is why it reported nothing there. What it does *not* ask of them is a requirement a version changes:
Flux Balance Constraints Version 3 requires `fbc:variableType` of a flux objective, and the crate's
required row is the Version 1 and Version 2 one, so a Version 3 document that omits it is not
reported. Rule `fbc-20608` (a strict model's `fbc:coefficient`) is the one rule of that family that
the package's document pass reports rather than the element's own check, because the corpus has
documents whose `<objective>` spells the Version 1 container (`<fbc:listOfFluxes>`), which the
element's check reports as an objective content rule and which keeps the flux objectives out of the
typed walk.

The 36 that are not reported are, in decreasing size, the Version 3 rules this crate does not model
(the user-defined constraints, the key-value pairs and the containers and class rules of those two
constructs), the rules the Version 3 appendix itself retired or moved to a later version's rule
(`fbc-20202`, `-20203`, and the integer `fbc:charge` rule `fbc-20302` of Version 1 and Version 2),
the five `xs:string` value rules that no XML text violates, and the two namespace rules
`fbc-10101`/`fbc-10102`. The two containers that state their attribute set in one sentence each
(`fbc-20212` for a `listOfGeneProducts`, `fbc-20509` for a `listOfFluxObjectives`) are reported in
both halves on every published version: the package half by the package-attribute table, the Core
half by the element tables, which the package's element walk asks of a `listOfFluxObjectives` of a
Version 1 or Version 3 document, the typed walk reaching it only through a Version 2
`<objective>`. [Rule coverage](crate::documentation::rule_coverage)
lists every id. Version 1 is partly typed (`listOfFluxBounds` has no type).
Read [`crate::constraint`](crate::constraint) next.

## Package: fbc version 3

Deliberately out of scope, and it is the one row of this table with no rule count of its own: **there is
no RelaxNG schema for FBC Version 3 in this checkout**, only four classes stated in prose
(`UserDefinedConstraint`, `UserDefinedConstraintComponent`, `ListOfKeyValuePairs`, `KeyValuePair`, in
`sbml-level-3/version-1/fbc/spec/syntax_user_constraints.tex`). The namespace is published and the crate
knows it (`PACKAGE_VERSIONS` has a row for it), so a document that binds Version 3 is not reported by
the lint; what it does not get is typed objects for the four classes of its version. When a schema
exists, this is a small addition to `src/constraint` rather than a new module.

## Package: groups

Typed: `src/groups`, all four elements (the two classes, their two list containers). The table above
counts its rules; the five that are not reported are the
namespace-declaration pair and three whose value is `xs:string`. The package's one consistency rule,
`groups-20312`, is reported. Read [`crate::groups`](crate::groups) next.

## Package: layout

Typed: `src/layout`, all 28 elements. The table above counts its rules and the compared subset: every
reported id whose reports agree with the suite's expectations on the whole corpus is enabled, which is the crate's
comparison policy stated once. The remaining reported ids that are not compared: each is emitted by a
check whose reports disagree with the suite's expectations on the corpus (each stays out until its
check's report shape is fixed; the families are in [rule
coverage](crate::documentation::rule_coverage) and `VALIDATION.md`). The module's checks cover the
reference attributes of
every glyph (the `metaidRef` pair, the class's SId reference and the element it has to name, the
same-element rule that pairs them), the content models, and the `xsi:type` discrimination of the curve
segments. The 5 that are not reported are the three rules whose value is `xs:string` and the
namespace-declaration pair. An attribute of the Layout namespace is checked by one row of the
package-attribute table per class, from `layout-20204` (the `listOfLayouts` container, which permits
none) to `layout-21703` (a `dimensions`); the row states the Layout half of the class's
attribute-set rule, and the other half is the element table's row, which grants the package's classes
the core `metaid` and `sboTerm` and nothing else — the appendix states that sentence for every class,
and the identifiers of the package are `layout:id` and `layout:name` — so the attribute whitelist
reports a stray core `id` or `name` on a `listOfLayouts`, a `curve` or any other class of the package
under the class's own attribute rule. Read [`crate::layout`](crate::layout) next.

## Package: multi

Typed: `src/multi`, 16 types over the 25 element names the released specification states. The table
above counts its rules; the matrix counts more of them than the released specification states because
it does not strip the appendix's comment lines - the table section above explains the difference -
and the module page lists the struck and comment-out ids together. Read
[`crate::multi`](crate::multi) next.

## Package: qual

Typed: `src/qual`, all 11 elements. The table above counts its rules and the compared subset: the module
checks the attribute sets, the content models, the value spaces of the enumerated attributes and the
reference resolution, and the identifier-union rule `qual-10301` is reported by a document pass
(`src/qual/validation`), on the later element of every collision a `qual:id` takes part in. An
attribute set has two halves, and both are reported: the appendix gives every container of the
package the Core `metaid` and `sboTerm` and forbids the rest of both the Core and the Qualitative
Models namespaces, so the containers' element rows permit those two core attributes alone and a stray
core `id` or `name` on a `<listOfOutputs>` is reported under the container's own rule
(`qual-20411`), while an attribute of the package's own namespace is checked by one row of the
package-attribute table per container and per class (`qual-20205`, `qual-20206`, `qual-20303`,
`qual-20403`, `qual-20410`, `qual-20411`, `qual-20412`, `qual-20503`, `qual-20603`, `qual-20703`,
`qual-20803`). A class states its two halves in two rules as well, and both are reported for all six
of them: a stray core attribute on a `qualitativeSpecies` is `qual-20301` and a stray Qualitative
Models one is `qual-20303`, and the same pair exists for a `transition` (`qual-20401`/`-20403`), an
`input` (`qual-20501`/`-20503`), an `output` (`qual-20601`/`-20603`), a `defaultTerm`
(`qual-20701`/`-20703`) and a `functionTerm` (`qual-20801`/`-20803`). The 8
that are not reported are, in decreasing size, the four `xs:string` value rules of `qual:name` that no
XML text can violate, the two
rules that need the logical model the transitions define (`qual-20413`, `qual-20414`, the level
arithmetic of a function term), and the `qual-10101`/`qual-10102` namespace rules. The six that
this page did not count before are now reported: `qual-10201` (a consistency rule: the formula of a
function term should evaluate to a boolean, which the core formula-type inference
(`src/core/validation/formula_type.rs`) answers), `qual-10202` (a function term's formula must not
use the `time` or `delay` csymbol), the `qual-20101`/`qual-20102`/`qual-20103` trio about
`qual:required` on the `<sbml>` root, and `qual-20311` (one species, one assignment-level output,
throughout the model); [rule
coverage](crate::documentation::rule_coverage) lists every id. Read
[`crate::qual`](crate::qual) next.

## Package: render

Deliberately out of scope. The package is the instruction set of a renderer: 22 elements and 58
attributes, more attributes than any other package, and it extends Layout classes whose rules this crate
checks only in part (the table above counts how many of Layout's rules are compared). No document of the compiled corpus exercises it and
the specification ships seven XML files of which six are usable, so a module would be checked against
six hand-written examples and would tie this library's release cycle to a drawing standard. That is a
product decision rather than a budget one, and it belongs to whoever wants rendering here.

## Package: req

Typed: `src/req`, both elements; the table above counts its rules. The package has no *released*
specification document in this checkout: its only PDF is the draft "Version 1 Release 0.5" of 30 May
2013, which is what the crate implements, and the module page says so. Read [`crate::req`](crate::req)
next.

## Package: spatial

Deliberately out of scope. The package is a geometry payload for spatial simulators: 46 elements and 54
attributes, four separate geometry representations (analytic, CSG, sampled field, parametric) that each
need their own typings, and 777 documents of the compiled corpus that exercise it, the most of any
package. Nothing inside this library consumes a geometry: the crate reads, edits and writes those
documents without loss — the corpus round-trip gate reports no document whose text changed on
`Sbml::read_str` -> serialization -> parse, and it walks the 777 spatial documents with the rest of
the corpus (`scripts/full-corpus-baseline/test_suite_roundtrip.txt.sorted` is empty) — and a consumer
that needs the geometry reads it through the raw XML layer. A typed
module would be four typings with no user in this crate, which is why it is out of scope rather than
next in a queue.
