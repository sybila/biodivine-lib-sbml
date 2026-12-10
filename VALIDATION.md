# Biodivine SBML (validation)

This page is for a maintainer or a reviewer of a change to this crate, not for a user of it: it says
how the implementation is checked, what each number of the checks means, and how to reproduce it. A
user of the crate reads the crate's own documentation instead.

The correctness of the implementation rests on two mechanisms:

 - Unit tests.
 - SBML syntactic test suite.

The **gates** are a second, separate layer, and the two are easy to confuse. The mechanisms above are
what makes the library *correct*; the gates of `make verify` (`scripts/verify.sh`: formatting, clippy,
the doc build, the generated artifacts, the examples, the tools and the corpus comparison) are what
keeps a *change* consistent with the tree it lands in. A green gate run says the tree agrees with
itself; it does not say the library is right, and this page is about the other question: what the
library's correctness rests on.

## Unit tests

These are "straightforward" in the sense that they use standard `cargo`
functionality, and should be thus familiar to anyone testing in the
[Rust ecosystem](https://doc.rust-lang.org/book/ch11-01-writing-tests.html).

## SBML test suite

For further validation, we compare our results to the 
[SBML test suite](https://github.com/sbmlteam/sbml-test-suite/releases).
Specifically, we only use the `syntactic` subset of the test cases,
because the rest is concerned with simulation, which we do not support.

This test suite is not part of the standard `cargo test` process. In fact,
it is present twice in the codebase.

 > Both cases expect that the latest version of the syntactic test suite 
 > is downloaded and extracted in the `./syntactic` folder (you can get 
 > the zip file in the release section of the repository linked above).

First, it is present as a "silent" test in the crate's `tests/corpus.rs` integration target,
enabled by the `sbml_test_suite` feature. To run it, execute
`cargo test --all-features`. Here, we execute all the test cases in the suite, but we
don't check if the result is correct: the report of every document is compared against
its expectation file and the outcome is discarded — the per-site lines are printed, the
verdict is not asserted — so a disagreement cannot fail the test. What the walk is for is
the one failure a comparison cannot report: a document the library cannot get through at
all, because a panic in the read or in the validation fails the test. It is not a
coverage instrument; CI runs this crate with `--no-default-features`, so the walk does not
run there and is not part of the run whose coverage is measured.

Second, a dedicated "example" binary (executed as 
`cargo run --example test-suite-syntactic`) provides additional options to
tune the testing process. First, it prints additional info about the results
and actually checks that the results conform to the expected outputs. However,
you can request to only test a specific subset of rules by specifying their IDs
as the command line arguments (e.g. `cargo run --example test-suite-syntactic -- 10201 10202`). 
This still runs all tests cases, but only shows 
an error for the cases where an inconsistency is detected  for one of the 
requested rules. 

For the purposes of automated testing, we apply the list of rules in the
`validated-rules.txt` file. As such, if you extend the list of actually validated
rules, you have to also extend this file. The file also carries `#`-prefixed lines,
which record a rule that is deliberately *not* compared: they are comments and not
requests, so the ids are extracted before they reach the harness (`scripts/verify.sh`
does the same, and the harness drops a `#`-prefixed word itself):

    cargo run --release --example test-suite-syntactic -- $(sed -nE '/^[A-Za-z0-9_-]+$/p' validated-rules.txt)

The comparison set is part of every measurement, so the numbers that go with it are worth stating,
and each of them is a command a reader can run (from the crate directory, with the syntactic test
suite present):

| number | value | command |
| --- | --- | --- |
| enabled rules in the comparison set | **714** | `grep -vE '^#' validated-rules.txt \| grep -cE '^[A-Za-z0-9_-]+$'` |
| documented-disabled rules (ids) | **48** (`10209`, `10211`, `10212`, `10213`, `10217`, `10218`, `10223`, `10312`, `20107`, `fbc-20509`, `distrib-10101`, `distrib-10102`, `distrib-10205`, `distrib-10303`, `distrib-20309`, `distrib-20351`, `dyn-10101`, `dyn-10102`, `dyn-10301`, `dyn-10302`, `dyn-10303`, `dyn-10304`, `dyn-10305`, `dyn-10306`, `dyn-10307`, `dyn-10308`, `dyn-10309`, `dyn-10310`, `dyn-10311`, `dyn-10312`, `dyn-10313`, `dyn-10314`, `dyn-10315`, `dyn-10316`, `dyn-10317`, `dyn-10318`, `dyn-20102`, `dyn-20204`, `dyn-20502`, `dyn-20505`, `dyn-20507`, `arrays-10101`, `arrays-10102`, `arrays-10204`, `arrays-10205`, `arrays-10210`, `arrays-20116`, `arrays-20308`) | `grep -E '^#\s*[A-Za-z0-9_-]+$' validated-rules.txt` |
| `KnownDifference` entries | **110** (84 `Reported`, 26 `Missed`) | `grep -c 'KnownDifference {' examples/test-suite-syntactic.rs` (the split: `grep -c 'direction: DifferenceDirection::Reported'` / `…::Missed` on the same file) |
| unfiltered census | **2613 documents over 7183 events** (error side 847 documents / 894 events; warning side 2006 / 6285; info 4 / 4; the union of documents is 2613, because 244 documents appear on both sides) | `python3 scripts/corpus_census.py --baseline` |
| duplicated reports | **1** `(document, rule)` pair, over 1 document (`layout-21603`) | `python3 scripts/corpus_duplicates.py --dir scripts/full-corpus-baseline` |
| library lints no expectation can cover | **990** pairs (`not-validated`, `unmodelled-package`, `unused-namespace`) | `python3 scripts/corpus_duplicates.py --dir scripts/full-corpus-baseline` (the line that begins with `## Library lints`) |
| `unmodelled-package` documents | **813** | `awk -F'\|' '$2=="unmodelled-package"' scripts/full-corpus-baseline/test_suite_issues.txt.sorted \| cut -d'\|' -f1 \| sort -u \| wc -l` |
| `unused-namespace` documents | **6** | `awk -F'\|' '$2=="unused-namespace"' scripts/full-corpus-baseline/test_suite_issues.txt.sorted \| cut -d'\|' -f1 \| sort -u \| wc -l` |
| `not-validated` notes / documents | **170 / 170** | `awk -F'\|' '$2=="not-validated"{s+=$1} END{print s}' scripts/full-corpus-baseline/test_suite_issues.txt.sorted` (the count-prefixed line's first field is the multiplicity; `wc -l` on the same filter gives the documents half of the cell) |
| `xsi:type` values in the compared halves | **1132** | `grep -rho 'xsi:type="[^"]*"' syntactic --include="*-l3v1.xml" --include="*-l3v2.xml" \| wc -l` |

A cell that counts rules counts **ids** in the two `validated-rules.txt` rows and **rows** in the
matrix the other pages quote, and the two units are not interchangeable: a rule id that exists at
several levels and versions is several matrix rows. The 48 documented-disabled ids above are
therefore the `disabled` rows of `spec-coverage/rules.csv` - the `disabled` cell of
[rule coverage](docs/design/rule-coverage.md), which is generated from the matrix and gate-checked -
with 33 of those ids occurring in more than one row, and the same pairing holds for every other
status. It is also why the canonical four statuses (1068 + 13 + 104 + 1401) sum to 2586 rows while
the matrix holds 2604: the other 18 rows are the `harness-only` and `not-machine-readable` ones.

The census counts an *event* per mismatch line and a *document* once, so the two columns differ. The
four informational events are the `spatial-23254` documents; the pinned census includes them, and
every tool prints which of the two it is reporting. The warning side of the census counts events no
published specification defines as rules: the 244 `comp-90106` "Line numbers unreliable" events of
libSBML's flattening diagnostics (suite numbering 109xxxx) and the fourteen **FBC Version 1**
fluxBound rows (`fbc-20401` and its siblings, a numbering no appendix in the specification
repository prints). Both classes are outside the coverage matrix by design, and the filtered gate
never sees them. `scripts/full_corpus_parity.sh` fails when the
first three rows of the snapshot change, so the census, the duplicate count and the lint count are
*gated*; the `xsi:type` count is documentation only. The *filtered* CI gate reports 0 mismatches over
those 714 rules. A stage that adjudicates a rule moves the denominator of the
filtered gate, which is why the filtered metric is always reported together with the size of the
list that produced it. A rule that moves to *disabled* leaves both: it is no longer requested from
the harness and no longer appears in the hollow list, so the two numbers that move in that commit are
the enabled count above and the worklist's hollow total.

Two properties of that list are worth stating because they are easy to mistake for progress. An
**enabled rule the corpus never exercises** moves no event at all, so its row cannot be counted into
a pass-rate claim. Twenty-eight *core* ids of the file are in that position, and
`python3 scripts/corpus_worklist.py` counts **305** across every package. The reason is different per
group:

  * `10104` has no rule directory at all: the suite ships no document for it. The harness names it,
    with 272 other ids, in its own warning ("rules were requested but not found in the test suite"),
    which finds **273** of the 714 enabled ids - the number the invocation above prints - because it
    looks at the rule directory names and at the expectation files: an id it finds appears in
    neither. The groups below whose ids *do* have a directory or an expectation are therefore
    invisible to it, which is why the worklist's hollow list is the wider set;
  * `10222` and `10401` have a rule directory, but every document in it is a Level 2 document
    (`l2v5` for `10222`, `l2v2`-`l2v5` for `10401`) and the comparison reads the two Level 3 halves;
  * `10208` and `10210` have documents in the compared halves, and none of them *expects* the rule:
    `10208`'s are pass documents whose expectation files list nothing, and `10210`'s list other
    rule ids (the `995xx`/`805xx`/`807xx` families no specification defines, which is also why those
    documents can never be clean). The documents that do expect `10208`/`10210` are Level 2 ones;
  * the 23 data-type rules of the core attributes (`20105`, `20106`, `20416` to `20418`, `20514` to
    `20516`, `20618` to `20622`, `20703`, `20704`, `21108`, `21109`, `21114`, `21115`, `21171`,
    `21208`, `21228`, `21229`) are checked and enabled, and no expectation file of the suite lists a
    data-type rule for a core attribute: the corpus states that violation under libSBML's own code
    (`01016`) and under the element's permitted-attribute rule (`21226`). Two of the 23 are reported
    for a document of the compared half (`21228` and `21229`, on the two `01016` documents), and the
    difference in ids is a `KnownDifference` entry; the other 21 are reported for no document at all
    (checked one id at a time with `awk -F'|' '$2=="<id>"{s+=$1} END{print s+0}'` over the dump).
    The worklist's own definition calls an id in this position one "which the library reports for no
    document", which is not what the script tests: it reads the expectation files, so it cannot see a
    report the comparison suppresses. The 305 is therefore an upper bound on the unexercised set, and
    the two `01016` ids are the measured difference.

The criterion `scripts/corpus_worklist.py` applies is the one that matters and it is data, not
prose: an enabled id with **no expectation and no mismatch in either compared half**
(`## Hollow enables`; the section's printed definition says "which the library reports for no
document", which is wider than what the code tests, see above). `10104` and `10210` are additionally
marked `harness-only` in the coverage matrix, because the crate reaches them only through the
harness's own levels.


## Whole-corpus gates

The rule list above filters the report down to the rules the library declares as
checked, which means a mismatch in any *other* rule that appears in the corpus is
invisible. The example therefore has two further modes, and
`scripts/full_corpus_parity.sh` runs both of them (in a single pass over the corpus)
and compares the result against snapshots in `scripts/full-corpus-baseline/`:

```
scripts/full_corpus_parity.sh            # compare against the recorded snapshots
scripts/full_corpus_parity.sh --record   # re-record the snapshots
make full-corpus                         # same as the check; RECORD=1 to re-record
```

The three snapshots that the script compares look at three different things:

  * `test_suite_{error,warning,info}.txt` - the *mismatch census*: which rules disagree
    with the suite's expectations. This is what the unfiltered example prints, and it is
    the weakest of the three, because it cannot see an issue that is added or removed
    where the suite already expects that rule.
  * `test_suite_issues.txt` (`--dump-issues`) - every issue the library reports for every
    document of the corpus, as one `document|rule|severity` line. Every document the
    harness reads is both compared and dumped, so this file is a superset of what the
    mismatch reports can express: it is the only coverage of the reports the comparison
    cannot express (a report beyond what an expectation file lists, and the library's own
    diagnostics), and it reports a document that cannot be read at all as `10101`.
  * `test_suite_roundtrip.txt` (`--check-roundtrip`) - every document whose text does not
    survive `Sbml::read_str` -> serialization -> parse unchanged. The mismatch report
    never serializes a document, so this is the only gate that can see a change to how
    reading and writing treat document text. Both sides of the comparison are parsed by
    the same XML layer, so XML-level normalization (character references, line endings)
    cancels out and only changes made by the library are reported.

The two flags are removed from the rule filter, so `--dump-issues` on its own still walks
the whole corpus; a run without either flag writes neither extra file, and the three
mismatch reports are byte-identical in both modes.

### Specification rules and library lints

The list of compared rules is `validated-rules.txt`, and its **format is machine-read**: every
non-empty line is either a bare rule id (the rule is compared) or `#` followed by a rule id (the
rule is documented but not compared), and nothing else. A prose line is rejected by both
`scripts/spec_coverage.py` and `scripts/corpus_worklist.py` rather than ignored, because it used to
be read as a rule id by the loader and split into nonsense arguments by the filtered run in
`scripts/verify.sh` — a silent weakening of two gates.

**Which rules the file compares is a policy, stated once for every package.** A rule id is enabled
when a check of this crate emits it *and* its reports agree with the suite's expectations on the
whole corpus: the agreement is measured per id by the unfiltered census (no `Missed issue` and no
`Found unexpected issue` event anywhere in the recorded snapshots, counted at issue-id position),
and the filtered gate re-verifies it and must stay at 0/0/0. An emitted id whose reports disagree
stays out of the comparison set until the check's report shape is fixed; the matrix calls such an id
`partial`, and it moves into the file in the same change set as the fix that makes it clean — or,
when the disagreement is adjudicated as correct, it is enabled and a `KnownDifference` entry covers
the specific documents. The gated ids, per package, are:

  * `qual`, 3 ids: the three the crate reports where no expectation lists them (`qual-20310`,
    `qual-20508`, `qual-20607`). A class's attribute set is no longer a reason to gate an id. The
    appendix states each class's set in two rules, the Core half (`qual-20301` for a
    `qualitativeSpecies`) and the Qualitative Models half (`qual-20303`), and both are compared for
    all six classes (`qual-20301`/`-20401`/`-20501`/`-20601`/`-20701`/`-20801` with
    `qual-20303`/`-20403`/`-20503`/`-20603`/`-20703`/`-20803`): the `tag_to_attribute_rule_id` map
    now answers per (element, attribute) the way the Layout and Multi rows do, so a stray Core
    attribute is reported under the class's own Core-half id, and the `ALLOWED_ATTRIBUTES` row of a
    `<functionTerm>` stops permitting the Core `id` and `name` the rule refuses. The five `Found
    unexpected` and five `Missed` events of the previous state are gone with them (pass-up #143).
  * `fbc`, 1 id: `fbc-20209`, whose attribute-set half is the row of a `<model>` and whose
    *required* `fbc:strict` half is the two corpus documents that omit the attribute, which the
    crate reports as core rule 20222. The rest of the package's container, attribute-set and
    data-type rows are compared since the family's own change set: the ten `fbc:strict`
    cross-element rules (`fbc-20608`, `fbc-20707` to `fbc-20715`) and the three identifier-reference
    rules (`fbc-20705`, `fbc-20706`, `fbc-20908`) because the object walk asks whether the document
    declares the *package* rather than the version whose tables this crate holds
    (`Sbml::declares_package`), `fbc-20608` moved to the package's document pass (the corpus's
    `<objective>` elements that spell Version 1's `<fbc:listOfFluxes>` keep the flux objectives out
    of the typed walk), and the three reference rules read the attribute's *raw* value, so a bound or
    a `fbc:geneProduct` that is not an identifier at all is reported instead of being read as an
    absent attribute. The attribute sets are compared in both of their halves and on all three
    published versions: `fbc-20501`/`-20601`/`-20901`/`-21201` are the Core halves of an
    `objective`, a `fluxObjective`, a `geneProductRef` and a `geneProduct`, `fbc-20503`/`-20603`/
    `-20903`/`-21203` the Flux Balance Constraints halves of the same four classes, and
    `fbc-20201`, `fbc-20206`, `fbc-20701` and `fbc-20703` the container, attribute-set and data-type
    rules of `listOfObjectives`, `listOfFluxBounds` and a reaction's gene-product association. What
    that needed: the two-armed map (the Core half of a class was answered under the package-half id
    before), a row of `ALLOWED_ATTRIBUTES` for a `<listOfObjectives>` that does not permit the Core
    `id` and `name` (`fbc-20206`), a `PACKAGE_VALUE_RULES` row for `fbc:lowerFluxBound`
    (`fbc-20703`, whose value no typed read can report), `listOfFluxBounds` in the `model` rows of
    the child tables (`fbc-20201`, which also stops a legal `<fbc:listOfFluxBounds>` being reported
    as an unknown child of a model), the uniqueness half of the content model counting the children
    of *every* published version of a package rather than only the modelled one (`fbc-20201` and
    `fbc-20701`), and the package's element walk asking the attribute-set questions of the four
    classes on the documents whose version the typed walk does not reach (`fbc-20501`, `-20503`,
    `-20601`, `-20603`, `-20901`). A `geneProductAssociation` is the one class whose Core half
    (`fbc-20801`) this crate does not report, and `fbc-20801/fbc-20801-fail-01-01` is the corpus
    document adjudicated for it. The package's value rules are no longer gated: their reports reach
    the documents of every published version of the package except the rules the document's own
    version leaves out (the withdrawal table, `crate::constants::packages::is_withdrawn`), which is
    what `fbc-20210`, `fbc-20505` and `fbc-20607` needed, and `fbc-20205` with them now that the
    flux-bounds container's attribute set is checked by the package's document pass.
  * `layout`, 9 ids: the three id-attribution and content-shape differences (`layout-20407`,
    `layout-20803`, `layout-21003`), and the six the crate reports where no expectation lists them
    (`layout-20403`, `layout-20911`, `layout-21011`, `layout-21305`, `layout-21503`,
    `layout-21603`). A class's attribute set is no longer a reason to gate an id: one row of the
    package-attribute table per class states the *Layout* half of each class's attribute-set rule
    (`layout-20204` to `layout-21703`), and the *core* half was already the element table's row, so
    the ten classes and the eight glyph-list containers are compared.

The reason a rule is disabled, or is not compared for good, belongs here:

  * `10218` (operator arity) and `10223` (`rateOf` arguments): the checks are incomplete or
    stricter than the suite reads them; each is annotated where it is implemented, with the wording
    of the rule it adjudicates against (`src/core/validation/math.rs`).
  * `10209`-`10213` and `10217` (the Version 1 expression-typing rules): they need the typed MathML
    tree and are a Level 3 Version 1 family, so comparing them against the Version 1 half would
    report every document of the family as missed while nothing is lost for the Version 2 half.
  * `distrib-10101` and `distrib-10102` (the namespace declaration of the Distributions package):
    the crate reports core rule 10102 for an element in an undefined SBML namespace and resolves
    the declaration through `Sbml::declared_package_prefix`, which is the half it can answer.
  * the thirty-three ids whose rule states that a value "must have a value of data type `string`" —
    or "must conform to the syntax of type `anyURI`", the same sentence for a URI, which no parsed
    document can violate either: `10312` and `20107` (core), `comp-10311`, `comp-20307`,
    `comp-20309`, `distrib-10303`, `distrib-20309`, `dyn-20102`, the eleven `fbc` ids of the
    attribute names and the `KeyValuePair` keys (`fbc-20504`, `fbc-20604`, `fbc-20806`, `fbc-21204`,
    `fbc-21206`, `fbc-21307`, `fbc-21407`, `fbc-21504` to `fbc-21507`), the
    four `qual` ids of `qual:name` (`qual-20305`, `qual-20404`, `qual-20504`, `qual-20604`),
    `layout-20306`, `layout-20912`, `layout-21112`, `groups-20306`, `groups-20311`, `groups-20404`,
    `multi-10303`, `req-10203` and `req-10204`. `xs:string` is the
    value space of every character sequence XML admits, so a document the parser accepted cannot
    violate one: `10312` used to report a model named `A & B` because it tested the *escaped* spelling
    against a pattern that forbade `&`, and the check is removed. `20107` is unreadable as well: the
    root's namespace declaration is not an attribute the crate reads. A check that cannot fail would
    claim coverage it does not have, which is why none of these ids is compared. One member of the
    family is the exception: `fbc-20303` states the same sentence for `fbc:chemicalFormula`, and the
    crate implements the *stricter* check the suite's own documents for the id test (the chemical
    formula's grammar), so it is emitted and enabled. **The crate states the vacuous-family
    adjudication in two deliberate ways, and which one a family uses is pinned, not
    accidental:** a `#` line is used where the file itself must carry the adjudication — `10312`
    (the check existed and was removed, so a reader of the file must be told not to re-add it),
    `20107` (the root's declaration is not an attribute the crate reads), and the draft packages
    `distrib`, `dyn` and `arrays`, which carry their whole unchecked sets as `#` lines — while the
    ids whose module page enumerates them with the reason are absent from
    the file (`groups-20306`, `groups-20311`, `groups-20404`, `multi-10303`, `req-10203`,
    `req-10204`: the module tests of `groups`, `multi` and `req` pin the absence). A `#` line and an
    absence mean the same thing here — not compared, because no parsed document can violate the
    rule — and the rest of the family are plain `missing` rows the matrix records.
  * `distrib-20351`: the package's appendix gives `distrib-20350` and `distrib-20351` the same
    sentence, so a check cannot tell the two apart; the crate reports `distrib-20350` for the pair.
  * `distrib-10205`: the package widens the permitted `definitionURL` values of core rule 10205, and
    the crate implements exactly that and reports a violation under `10205`, because a value outside
    the widened set is not a Distributions value either. The id is never emitted, which is why it is
    documented rather than compared.
  * the seven `arrays-` ids: `arrays-10101` and `arrays-10102` are the namespace declaration of the
    Arrays package, which the crate answers the way it answers the other packages' pair; `arrays-10204`
    is core rule 10201 word for word and is reported under the core id; `arrays-10205` grants the two
    MathML elements the package adds, is carried by the extension of core rule 10202, and is never
    emitted; `arrays-10210` and `arrays-20308` are the two out-of-bounds rules, which need a MathML
    evaluator the crate does not have; and `arrays-20116` says "should" and does not say which object
    carries the list it is about. The module page states each of them with what a later change would
    need ([`crate::arrays`](crate::arrays)).

The library reports two kinds of issue, and the snapshots above treat them differently:

  * a **specification rule** is a rule of the SBML standard, identified by the
    specification's own rule id (`10301`, `fbc-21207`, ...). These are the ids the suite's
    expectation files list, and they are the only ids the mismatch census compares.
  * a **library lint** is a diagnostic the library raises on its own initiative: no rule of
    the standard requires it, its id is not a specification rule id, and its severity is
    `Info` unless the diagnostic means that a typed read of the document is impossible.
    There are five, and each answers a question the verdict on conformance cannot:
    `SANITY_CHECK` (the document cannot be read as typed SBML, for example because an
    attribute value does not parse; severity `Error`, because the typed view of the document
    is unavailable), `not-validated` (one per subtree the walk skipped for that reason;
    `Info`), `unused-namespace` (an SBML namespace is declared on an element that does not use
    it, so the declaration is dead; `Info`), `unmodelled-level` (the document declares a
    published level and version this crate does not model; `Info`) and `unmodelled-package`
    (the document uses an SBML package this crate does not type, so the content of that
    package was not validated; `Info`).

The classification is data: every issue carries the kind of the rule that produced it
(`SbmlIssue::kind`), and every rule id is described once in the crate's rule table
(`src/validation/rules.rs`), which is where its kind and severity live.

Because a lint is not a rule of the standard, it can never produce a mismatch in the
census: the comparison is against the suite's expectation files, which list specification
rule ids only, and a lint would turn a document the suite expects to pass into a
fictitious failure. The census is therefore filtered to specification rules, while
`test_suite_issues.txt` is deliberately *not* filtered and keeps every reported issue.
That makes the dump the only gate with coverage of a lint's behaviour, and the only place
where a change to the `SANITY_CHECK` diagnostics or to `unused-namespace` is visible as a
snapshot diff. If a lint ever needs its own census-like snapshot, the cheap extension is a
separate report file next to `test_suite_issues.txt` rather than a second filtering rule.

A check that is correct but stricter than the suite's reference implementation makes the filtered
run red without anything being wrong: the document does violate the rule, the suite's expectation
file simply does not list it. Such a case is recorded as a `KnownDifference` (the harness type of
`sbml-test-suite`, listed by the example) - one entry per rule *and* document, with the reason and
the specification citation - and an issue an entry covers is not counted in the mismatch reports.
The rule stays implemented and enabled, and the unfiltered issue dump still contains the reported
issue, so the disagreement stays visible in the recorded data; the alternative would be to weaken a
correct check or to disable its rule id, and neither is acceptable. The entries are listed in
the example's `KNOWN_DIFFERENCES` array, one row per rule and document; the `10215` family
(`20212-fail-01-02`, `20229-fail-01-02`, `21172-fail-01-03`) is the oldest of them.

The `not-validated` lint is how a caller detects that a part of a document was not validated.
`Sbml::validate` runs the type check, then the document-level lints (`unused-namespace`, the
package attribute rules, `unmodelled-level`, `unmodelled-package`), then the walk of the object
model; the walk visits every object whose own
element is type-consistent and, for the objects whose element is not, reports one `not-validated`
issue (severity `Info`) that names the element and the rule the type check rejected it with, and
does not descend into it. A report without such an issue therefore means that every object of the
document was walked, and the element an issue is attached to is the root of the subtree that was
skipped. The typed accessors stay unsafe on an element with a type-check issue - the type check is
still the gate for typed access, it is only no longer a gate for the walk - so a caller that wants
to read a document through the typed API has to see no type-check issue at all (`SANITY_CHECK` and
the specification rules the type check maps to, for example `10102` or `20517`). The issue dump
records one line per `not-validated` note, which is what makes a change to the set of skipped
subtrees visible in a snapshot.

The `unused-namespace` lint fires on six documents of the corpus, and each of them is a
declaration that binds an SBML namespace nothing in scope uses: `10403/10403-pass-00-04-l3v1.xml`
and `10403/10403-pass-00-06-l3v2.xml` (a Level 2 core namespace inside the RDF of an annotation),
`10501/10501-pass-00-77-l3v1.xml` (the SBML core namespace inside a MathML element),
`20101/20101-fail-01-06-sev2-l3v1.xml` and `20101/20101-fail-01-09-sev2-l3v2.xml` (a second
binding of the core namespace on a root that is itself in another namespace) and
`spatial-20101/spatial-20101-fail-01-01-sev2-l3v1.xml` (the Spatial namespace on a document
without spatial content). The lint runs for every document that is validated, independently of the
rest of the validation: the two `20101` documents report rule `20101` as well, and their lint line
exists because the lint is not skipped when a specification rule fails. The number is recorded
in the snapshot, so a change to it is either a change of the corpus or a change of the lint, and
should be reviewed as one of the two.

This lint covers the *declared-but-unused* half of namespace handling. The other half — a name
whose namespace is not declared in scope, and a declaration that binds a used prefix to the wrong
namespace — is decided by the XML layer and reported as a specification rule.

The `unmodelled-package` lint is the other thing a report of "no issues" cannot say by itself. The
crate types ten packages (FBC, Layout, Qual, comp, groups, req, multi, distrib, dyn and arrays) and
accepts the namespace of every published version of them; a document that declares any other package
of the standard is read, edited and written correctly, and the content of that package is not
validated, because there are no types and no tables for it. The lint reports that in one issue per
document, naming every untyped package the document declares with its namespace URI, and it does not
depend on the package's `required` attribute: an optional package is unvalidated content just as a
required one is. It fires on **813** documents of the corpus. By package, the documents that bind one
of the untyped packages are `spatial` 777, and the rest declare an invented package to test what a
consumer does with a package nobody publishes (`extra` 24, `appear` 12, `appear2` 2, `appear1` 2).
Every document that binds a typed package left the lint when the package was typed, which is what the
drop from the earlier numbers records, and `arrays`, `distrib` and `dyn` have no corpus document at
all. The per-package numbers come from the namespaces each of the reported documents declares:

    python3 - <<'EOF'
    import re, pathlib, collections
    docs = set()
    for line in pathlib.Path('scripts/full-corpus-baseline/test_suite_issues.txt.sorted').read_text().splitlines():
        n, _, rest = line.strip().partition(' ')
        doc, rule, _severity = rest.split('|')
        if rule == 'unmodelled-package':
            docs.add(doc)
    pattern = re.compile(r'http://www\.sbml\.org/sbml/level\d/version\d+/([A-Za-z0-9_]+)/version\d+')
    counts = collections.Counter()
    for doc in docs:
        text = pathlib.Path('syntactic', doc).read_text(errors='replace')
        packages = {m.group(1) for m in pattern.finditer(text)} - {
            'fbc', 'layout', 'qual', 'comp', 'groups', 'req', 'multi', 'distrib', 'dyn', 'arrays'}
        for package in packages:
            counts[package] += 1
    print(len(docs), dict(counts))
    EOF

The state it has to be told apart from is
"the crate types the package but the package's rules are not implemented": that state reports
nothing, and the module documentation of the package says which of its rules are checked. `comp` is
in that state for most of its rules (59 of its 101 are checked, so a comp document reports no lint
and only the 59 can fire; `src/comp` has the per-rule table), and so are `groups` (26 of its 32;
`src/groups`), `req` (12 of its 17; `src/req`), `multi` (147 of its 151; `src/multi`), `distrib` (46
of its 52; `src/distrib`), `dyn` (24 of its 50; `src/dyn`) and `arrays` (37 of its 44; `src/arrays`),
and each module states the ids it does not report. The
recorded number moves in one direction only, because typing a package removes its documents from the
lint, which is why the lint reports one line per document rather than one per package.

### The package-attribute rules and the formula rule

Two mechanisms report a package rule that the element tables cannot express, and every new rule
belongs to one of them:

  * `src/constants/package_rules.rs` holds `PACKAGE_ATTRIBUTE_RULES`, one row per rule: the element,
    the package the element belongs to, the attributes the rule permits in *that package's*
    namespace, and the specification sentence the message comes from. One evaluator walks the rows,
    so a rule is one row and no other file changes. The row mechanism is for the rules whose
    violation is an attribute of the package's own namespace (a `layout:compartment` on a
    `listOfSubGlyphs`, an `fbc:spatialDimensions` on a `species`), including the case where an
    element of the *core* carries an attribute of a package.
  * The same module holds the value checks a row cannot express, one function per rule, and
    `fbc-20303` (the syntax of `fbc:chemicalFormula`) is the first: the specification's grammar is a
    sequence of symbols with optional counts where a parenthesised group may only be followed by the
    subscript `n`, which accepts `C2H4O2(CH2)n` and rejects `(N2)4`.

**Where a package rule lives is part of the rule.** The type check of one element runs once per
accessor that reaches it (twice for a `species` of the corpus, six times for a `qualitativeSpecies`),
and a type-check problem makes the element `not-validated`, which stops the walk from descending into
it. A specification rule reported from the type check therefore risks two things the corpus cannot
see: the same report twice for one element (the comparison of a `(document, rule)` pair is a set) and
an inner violation hidden behind the outer element's `not-validated`. `scripts/corpus_duplicates.py`
finds the first class (one pair today: `layout-21603`, reported 4 times against 1 expectation; the
check is run by `scripts/verify.sh`, `make rules` and `make verify`), and the
package rules of the crate are applied by the document-wide pass
(`src/validation/package_rules.rs`) for both reasons. The type check keeps its own reports (`10102`
and its derivatives), whose multiplicity the suite does share.

A rule that is implemented but *not* complete over the corpus stays out of `validated-rules.txt` and
says why: `#fbc-20509` is the current example — the crate reports it for three of its five corpus
documents, and the two it misses (one binding FBC Version 1, the other Version 3) both write the
stray attribute without the package prefix, where the version-agnostic package-attribute pass
(which only reads prefixed attributes) and the typed walk (which reaches only the modelled
Version 2 namespace) each miss one half.

### What counts as a use: the QName-valued attribute

The lint counts a declaration as used when an element or attribute name in its scope resolves to the
declared URI - and also when a **prefix inside an attribute value** resolves to it. The second case
is the QName-valued attribute: XML Schema gives the value of `xsi:type` (and of a few other
attributes a package may define) a *qualified name*, so a value such as `xsi:type="layout:CubicBezier"`
mentions the Layout namespace, and the declaration that binds `layout` is used even though no
attribute or element name carries the prefix.

The scan is deliberately conservative in the direction this module documents as the acceptable
error. Any whitespace-separated token of any attribute value that is shaped like `prefix:local` and
whose prefix resolves through the bindings in scope counts as a use, whatever the attribute is. A
value that merely *looks* like a qualified name can therefore only ever **hide** a dead declaration,
never invent one, and a prefix that nothing declares resolves to nothing (so it silences no report
either). The alternative - a fixed list of the known QName-valued attributes - would miss every
QName-valued attribute a package defines, which is exactly the case the rule exists for.

The corpus cannot exercise this case, and the measurement says why rather than leaving it to a
comment: all 1132 `xsi:type` values of the compared corpus are written **unprefixed**
(`xsi:type="CubicBezier"`, `xsi:type="LineSegment"`), and no attribute value of any document
contains a prefixed name whose prefix a declaration binds to an SBML namespace
(`grep -rhoE 'xsi:type="[^"]*"' syntactic --include=*.xml | sort | uniq -c`). The dump snapshot is
therefore unmoved by this change, and the case is pinned by tests instead:
`declaration_used_only_by_a_qualified_name_in_an_attribute_value_is_not_reported`,
`a_qualified_name_on_a_descendant_uses_the_declaration_of_its_ancestor` (the QName is resolved at the
element that carries the attribute, while the report is still made once on the element that declares
it) and `a_value_that_merely_looks_like_a_qualified_name_hides_a_dead_declaration` (which pins the
direction of the acceptable error). Each of the three fails when the resolution is removed.

### Package namespaces: the accepted URL set of a package version

A package is identified by the namespace URL of one of its *versions*, and a document declares the
version it uses, so "is this the FBC package?" has one answer per published version. The sets live
in the crate's public API next to the namespace constants:

| constant | URLs | corpus documents binding each |
| --- | --- | --- |
| `FBC_NAMESPACE_URLS` | `fbc/version1`, `fbc/version2`, `fbc/version3` | 65 / 120 / 78 |
| `LAYOUT_NAMESPACE_URLS` | `layout/version1` | 247 |
| `QUAL_NAMESPACE_URLS` | `qual/version1` | 91 |
| `COMP_NAMESPACE_URLS` | `comp/version1`, `.../level3/version2/comp/version2` | 246 / **0** |
| `GROUPS_NAMESPACE_URLS` | `groups/version1` | 106 |
| `REQ_NAMESPACE_URLS` | `req/version1` | **0**, and the package has no released specification document: its appendices are the draft Release 0.5 |

Every URL is cited to the released specification document it was read from, and each is pinned by a
test (see the constants' documentation; the corpus document counts above are measured over the two
Level 3 halves the harness compares, a document counted once). `written_url_of` answers the other
question, "which URL does this crate write for this package", which is `NS_FBC`'s URL for `fbc`.

Two consequences are worth stating explicitly, because they are the boundary of what the sets buy.

  * **Reading follows the document.** A property or child read resolves the package through the
    bindings that are in scope at the element, so the FBC attributes of a Version 1 document are
    found even though the accessors are written against the Version 2 URL. `NS_FBC` keeps its
    meaning: it is the namespace this crate *writes* with.
  * **The content model and the requirements follow the model.** The crate's element tables and
    required attributes are the tables and requirements of one version of each package, so a document
    that declares another published version of the same package is not checked against them
    (`Sbml::declares_modelled_package`). Relaxing that gate without per-version deltas in the tables
    is a measured regression, and the relaxations are not interchangeable: the two below are cited
    separately for that reason, and each is repeatable by applying it in `src/validation/package_rules.rs`
    and running `./scripts/full_corpus_parity.sh`. Relaxing the
    *content-model* guards alone - the child predicate accepting every published version of the
    modelled packages, and the requirement gate removed - makes the corpus report **147 events the
    suite does not expect, against 0 gained** (`10102` x82 for `listOfFluxBounds`, an unknown child of
    `<model>` in the Version 2 table but legal in Version 1, and `20222` x65 for `model@fbc:strict`,
    which Version 1 does not have and Version 3 removed), on 65 Version 1 and 20 Version 3 documents.
    Both ids are enabled, so it also turns the *filtered* gate from 0 into 147 mismatches.
    Relaxing the *recognition* gate alone makes **65 documents panic** on the required read of
    `fbc:strict` (`--report-panics` counts them; without that flag the run stops at the first), with
    no report of its own. Relaxing both completes with **no panic** and gains **10** detections
    (`fbc-20705`-`fbc-20714` on Version 3 documents) - and that is the reading of the evidence a
    reader should take away: the two guards have to move together, because the requirement gate is
    what produces the `20222` report and the `not-validated` short-circuit that report triggers is
    what keeps the required read away from a document that does not carry the attribute. (A third,
    incorrect relaxation that removed the gate's declaration test altogether - "validate every
    document as if it carried FBC" - is the one that panics on 587 documents; it is not a candidate,
    because a document that declares no FBC namespace has no FBC attribute to require. Panic counts
    of this kind are measured with the corpus harness's `--report-panics` flag
    (`cargo run --release --example test-suite-syntactic -- --report-panics`), which reports the
    document a panic stops at instead of ending the run; `examples/test-suite-syntactic.rs`
    documents the flag and the rest of the harness.) Supporting a second version of a package is therefore the same work as
    supporting a second version of the core: a per-version delta for the tables, its requirements and
    its content model.
  * **Rule applicability follows the document.** The content model and the requirements are not the
    whole of a package's rules, and the rules of two versions of one package are the same rules with a
    stated exception: an appendix can say that a rule does not apply to its version, and comp
    Version 2 removes six (`comp-10304`, `comp-10311`, `comp-20104`, `comp-20206`, `comp-20502`,
    `comp-20604`) while Flux Balance Constraints Version 3 retires four (`fbc-20202`, `fbc-20203`,
    `fbc-20205`, `fbc-20302`). The crate therefore states a package's value rules **once** and lets
    the document's own version decide whether they apply, with one table of the (version, rule) pairs
    that version's appendix leaves out (`crate::constants::packages::is_withdrawn`; its rows are
    pinned by `the_withdrawn_rules_are_the_ones_the_appendix_removes`). A row whose sentence comes
    from a version this crate does not model reaches that version alone, because the earlier versions
    state the same constraint in a rule of their own (`fbc-20304` is Version 3's `double` charge rule
    where Version 1 and Version 2 state `fbc-20302`, the integer one). This is the policy that closed
    the six value-rule misses the corpus expected on Version 1 and Version 3 FBC documents, and it is
    why a comp Version 2 document stays clean *because* the table withdraws `comp-10304` from it
    rather than because the value rows happen to be written in one URL. A package with one published
    version is vacuous in the table: it has no other version to withdraw anything from, which is
    every package here but comp and FBC. The same table answers the one content-model question whose
    answer depends on the version - the four "container must not be empty" rules comp Version 2
    removes - so a required child of a comp container is reported unless the document's own version
    leaves that rule out.

The rule table is checked against the specification by `python3 scripts/check_rule_ids.py`
(`make rules`): every rule the table calls a specification rule must be a rule the
specification defines, so a rule id cannot be invented (a typo in the table would be
invisible otherwise, because a rule that never fires looks exactly like a rule that does
not exist). Library lints are exempt by kind. The check reads the rule table only, skips
successfully when `spec-coverage/rules.csv` is absent, and is part of `scripts/verify.sh`.

The other direction is `python3 scripts/check_emitted_ids.py`: it collects every rule id the
sources can pass to the issue constructor (resolving a rule id that a helper computes, and
refusing to pass when it cannot follow one) and fails when an id is missing from the rule
table, because the constructor panics for an unregistered id. That panic is the intended
behaviour — an id without a descriptor has no defined severity — so the check exists to make
it a failure of this gate rather than of the one document that reaches the path. Both
checks are part of `scripts/verify.sh` and of `make rules`.

The gate is part of `make verify` and of `scripts/verify.sh` whenever `./syntactic` is
present, and it skips successfully when the test suite is not unpacked. It overwrites the
example's `test_suite_*.txt` files and restores their previous contents on exit.

The snapshots are tied to a specific corpus release through the fingerprint in
`scripts/full-corpus-baseline/fingerprint.txt` (counts of rule directories, `*.xml` files
and XML bytes). Upgrading the test suite therefore makes the baseline stale, and the script
fails with an explicit message instead of printing a misleading diff; re-record it with
`--record` and review the resulting diff rule by rule. A failure caused by a code change
(the reported mismatches moved) is printed line by line, so the reviewer can see exactly
which rule changed without re-running the suite.

### Measuring the result

The comparison is per `(document, rule)` **set**: a rule reported twice for one document moves no
number at all, so `scripts/corpus_duplicates.py` (in `make rules`) is the only place that class is
checked. Its sibling, a rule reported with no report of its own subtree, is the `not-validated`
short-circuit described under the rule mechanisms.

The three report files the example compares are the input of the small tools in `scripts/`
that turn them into the numbers a change is reviewed against. They are plain `python3` with no
dependencies and they never write to the repository, so they can be run against the report files
of a run in progress or against the recorded snapshots.

  * `scripts/corpus_census.py` (`--baseline` for the snapshots, `--by-rule` for the detail,
    `--by-provenance` for the partition that decides scope) is the pinned metric: how many
    *documents* carry at least one mismatch and how many mismatch *events* there are, each
    partitioned by rule family and by direction (`Missed` versus `Found unexpected`). An event is
    one line counted with multiplicity; a document is counted once. Running the example with the
    enabled rules of `validated-rules.txt` as arguments gives the filtered metric of the CI gate,
    running it without them gives the unfiltered census. `--by-provenance` adds the partition the
    scope decisions use (an id is in scope because a *specification* defines it, read from
    `spec-coverage/rules.csv`, never because of its digits), the per-package split of the in-scope
    events, the ids no specification defines, the cross-table between the two taxonomies and the
    converse check that no `8xxxx`/`9xxxx` id is a specification rule.
  * `scripts/corpus_worklist.py` ranks every rule the corpus or the census mentions, twice: by
    mismatch events and by *documents unlocked* (a rule that is a document's only remaining
    mismatch is worth more than one that appears in a document with five others). It ranks by
    provenance, splits the strict unlock by corpus half (`l3v1`/`l3v2`), prints one ranking per
    package of the extension box, and prints its own sections for the ids no specification defines,
    for the marginal count restricted to documents that in-scope work can actually clean, and for
    the *hollow enables* (an enabled rule the corpus never exercises, which can move no event). It
    reads `validated-rules.txt` and the crate's rule table to show, per rule, whether the id is
    enabled, disabled or unknown, so "implemented but not compared" is distinguishable from "not
    implemented".
  * `scripts/corpus_duplicates.py` finds a `(document, rule)` pair the library reports more often
    than the corpus expects — the class the census cannot see, because the comparison is
    per-set — and counts the library lints separately.
  * `scripts/spec_ids_audit.py` re-derives the rule ids of the released specification documents by
    a second route and diffs them against `spec-coverage/rules.csv`, because a generator that drops
    an id silently turns real in-scope work into "no owning specification" in every table. It fails
    (`--check`) when a specification defines an id the matrix does not hold.
  * `scripts/snapshot_diff.py` attributes a moved snapshot line to a rule and to a *shape*
    (a missing expectation that is now reported, a spurious one that disappeared, a line that
    only the issue dump can see, ...) and reports, per rule, how many documents moved from
    "has a mismatch" to "clean". The shapes are what a reviewer checks; a comment or a commit
    message supplies the reason, and the two are different kinds of evidence.
  * `scripts/corpus_lib.py` holds the shared parsing and the rule taxonomy that the tools above
    use: rule ids of a core specification, of an extension package, of libSBML (the
    `8xxxx`/`9xxxx` ranges, which no SBML specification defines), and the library's own lints.
  * `scripts/corpus_panic_inventory.py` counts the documents whose validation *panics*, from the
    output of a harness run in its `--report-panics` mode (which turns a panic inside the
    validation of one document into one `PANICKED|<message>` line and keeps the run going, so the
    whole corpus can be measured instead of stopping at the first broken document). The walk guard
    exists so that this list is empty, so the tool is the evidence for that claim: run it against
    a corpus and expect zero documents, and use the messages it prints when it is not zero.

### What the object model resolves, and what it does not

The object model is keyed on the **core namespace of the document's own level and version**, and
the tables it is checked against are the tables of that level and version. The rules that decide
which document resolves what are the following, and they are pinned by the tests named with each of
them (a change to the behaviour fails a gate, which is what the earlier prose version of this
section could not do).

  1. **The root namespace decides whether the document is an SBML document.** A root whose own
     namespace URL is not in
     [`SBML_ROOT_NAMESPACES`](crate::SBML_ROOT_NAMESPACES) — an absent namespace, a foreign one, or
     an unpublished variant such as `.../level2/version6` — resolves **no** model and is reported by
     rule **`20101`**, which is the only rule that describes it (nothing in such a document can be
     interpreted). `tests::a_root_outside_the_published_namespaces_is_reported_as_20101`.
  2. **The declared `level`/`version` attributes decide the tables.** When both are present and
     parseable they select the tables; when one of them is missing, the namespace is the fallback.
     The attributes win because the specification makes the namespace a redundant encoding of the
     same fact — rules `20101`, `20102` and `20103` require the two to be *consistent* — and because
     the SBML test suite reads a document whose namespace and attributes disagree as the level the
     attribute names (`syntactic/20102/20102-fail-01-01-sev2-l1v1.xml` has Level 1 content in the
     Level 2 namespace and expects *only* rule `20102`).
     `tests::the_declared_level_and_version_decide_the_tables`.
  3. **The pair has to be one this crate models.** The tables are the Level 3 Version 2 core and
     package tables, and every other version is a *delta* on them
     (`src/constants/deltas.rs`); a document whose declared pair has no tables resolves no model,
     and the **`unmodelled-level`** lint names the pair, so a caller is never told "no issues" about
     a document that nothing checked. The lint is a `RuleKind::LibraryLint` of `Info` severity and
     never takes part in the comparison against the test suite.
     `tests::every_published_root_is_read_and_the_unmodelled_ones_are_named`.

The three rules above are executable twice over: once as the tests named with each of them, and
once as a doctest in the documentation of `Sbml::validate` (see "Which documents resolve an object
model"), which `cargo test --doc` runs on every checkout. The doctest uses inline documents rather
than corpus files, because the corpus is downloaded rather than committed.

The same is true of the `l1v1` case of the corpus: it is read, its `level` and `version` are
readable, and the `unmodelled-level` lint names the pair instead of reporting an empty result.
**Level 2 is enabled** (Versions 1 to 5): `l2v4` and its siblings resolve their model and are walked,
against the tables of *their* version, which live as a delta in `src/constants/deltas.rs`. Each row
of that table carries the three-case classification (optional-with-default, required,
absent-from-that-version) and cites the schema line that decides it; `cargo test` checks the rows
against each other, and the corpus documents of each version are the measurement (they are compared
per version, so a wrong row shows up as a mismatch rather than as a silent pass). A further level is
the work of its level module: a delta for its tables, not a new entry in the constant that lists the
accepted roots.

Two consequences are worth stating plainly.

  * The **harness reads every document as it is shipped**, and compares it against its own
    expectation file: the Level 3 Version 2 half and the Level 3 Version 1 half alike. It used to
    rewrite the core namespace of the `l3v1` documents for its own convenience, which meant their
    lines described *translated* documents and their expectation files were never compared at all.
    The library no longer needs that translation to read a Version 1 document, so the harness does
    not do it: the version a document declares is the version it is validated as. The levels the
    crate does not model yet (Level 1) are read, and resolve no object model - the `unmodelled-level`
    lint names the pair, as the section above states - and the run says so, separately from
    the levels it *does* model but does not compare yet (Level 2), whose comparison and whose class
    dispositions are the next step, because reading a level without its dispositions would turn the
    filtered gate red.
  * Reading an older level, and validating it, is the work of the level modules: a delta for the
    tables of that level, plus the rules whose text differs between the versions.

One case sits between the two lists above and is worth naming so a report of it is not mistaken for
a bug: **a Level 2 document that declares a Level 3 package** (a package is a Level 3 mechanism, so
no Level 2 specification defines one). The read path takes the document as it is - the package's
namespace is accepted, its elements are readable - and the package requirement tables are
level-agnostic, so the document's `<model>` is reported for the package's own required attribute
(an fbc declaration on a Level 2 Version 4 root, for example, is reported as the missing
`fbc:strict` of rule `20222`, with a `not-validated` note for the model) rather than through a
level/package-mismatch report. The document is rejected rather than accepted silently, which is the
property that matters; there is no lint for the level/package mismatch itself, because no corpus
document exercises the case and no released rule id names it.

#### A required property whose attribute the version makes optional

The typed accessors of this crate are level-agnostic: `Species::constant()` is a
`RequiredSbmlProperty<'_, bool>` (`src/core/species.rs`), and on a Level 3 document it panics when
the attribute is absent,
which is what the required-attribute guard of the type check prevents. Level 2 does not require that
attribute - it is *optional with a default* - so a valid Level 2 document would make such a read
panic.

`RequiredSbmlProperty::get` therefore answers with the **specification's default** when the
document's version makes the attribute optional, and keeps the documented panic when the version
requires it. The defaults are data (`src/constants/deltas.rs`, `ATTRIBUTE_DEFAULTS`), each cited to
the schema line that declares it:

```rust
use biodivine_lib_sbml::core::Species;
use biodivine_lib_sbml::xml::{OptionalXmlChild, RequiredXmlProperty};
use biodivine_lib_sbml::Sbml;

// A Level 2 document that leaves `constant` out is valid, and the read answers `false`
// (Level 2 Version 4, `sbml-level-2/version-4/schema/sbml.xsd`: `<xsd:attribute name="constant"
// type="xsd:boolean" use="optional" default="false"/>`).
let document = Sbml::read_str(
    r#"
    <sbml xmlns="http://www.sbml.org/sbml/level2/version4" level="2" version="4">
      <model>
        <listOfCompartments><compartment id="c" size="1"/></listOfCompartments>
        <listOfSpecies><species id="s" compartment="c" initialAmount="1"/></listOfSpecies>
      </model>
    </sbml>
"#,
)
.unwrap();
let model = document.model().get().unwrap();
let species: Species = model.species().get().unwrap().get(0);
assert!(!species.constant().get());
```

(The block is the read-and-assert core of `examples/verify-doc-example.rs` without its `fn main`
wrapper and its two output lines; the program is compiled and run with the crate rather than being
a doctest, because `VALIDATION.md` is not Rust documentation.)

The same applies to `compartment@constant` and `parameter@constant` (default `true`),
`reaction@reversible` (`true`) and `unit@exponent`/`@scale`/`@multiplier` (`1`/`0`/`1`), which are the
six attributes this paragraph names; `ATTRIBUTE_DEFAULTS` (`src/constants/deltas.rs`) holds those six
and five more (`species@hasOnlySubstanceUnits`, `species@boundaryCondition`, `species@constant`,
`speciesReference@stoichiometry` and `event@useValuesFromTriggerTime`), eleven rows in all
(`grep -c '=> L2_DEFAULT\|=> &\[AttributeDefault' src/constants/deltas.rs`). A caller that follows
the documented read therefore cannot panic on a valid document of any level this crate models, and the
panic inventory over the whole corpus is empty.

#### `SANITY_CHECK` is a regression signal

The recorded issue dump holds no `SANITY_CHECK` line at all
(`grep -c SANITY_CHECK scripts/full-corpus-baseline/test_suite_issues.txt.sorted` prints `0`), and
that zero is the value the section guards: the diagnostic is the type check's fallback for a problem
that no specification rule states, so a count above zero means the crate has started reporting
something it cannot attribute, and `scripts/snapshot_diff.py` over two recordings names the document
that gained it.

#### `not-validated` is a regression signal

`Sbml::validate` reports one `not-validated` issue (a library lint of `Info` severity) for every
object whose typed view is unusable, and skips that object and the subtree below it; the rest of the
document is still walked. What makes the view unusable is narrow and is decided where the finding is
produced: an attribute value that does not convert, a missing required attribute, a missing required
child, and a curve segment whose variant requires geometry it does not have. A *content-model*
finding does not qualify, because an unknown child, an unknown attribute and a repeated child all
leave every typed read working: such an element is walked and its remaining rules are reported (the
eight corpus reports of `10313` and `10215` that the suite does not expect are of that kind, and
each is a `KnownDifference` entry). The count is a useful signal: a jump in it means a new check made
elements unreadable, not that the documents got worse. At the recorded baseline the whole corpus
carries **170** of them over **170** documents
(`awk -F'|' '$2=="not-validated"{s+=$1} END{print s}' scripts/full-corpus-baseline/test_suite_issues.txt.sorted`),
and the guard exists so that the panic inventory
(`scripts/corpus_panic_inventory.py`) is empty.

## Where the duplicate check reads from

`scripts/corpus_duplicates.py` is run by `make rules` against `scripts/full-corpus-baseline`: the
*committed snapshot* of an issue dump. The gate therefore checks the snapshot the repository carries,
not the current report of the library, and it stays meaningful only while that snapshot is current.
The live check is the dump comparison inside `scripts/full_corpus_parity.sh`, which runs the harness
on the corpus and compares its dump against the same baseline.

## The examples of the crate

`examples/` holds the entry points a reader starts from, and the diagnostic tools this document's
measurements are made with. `make examples` runs the first group, and `scripts/verify.sh` runs the
same list; the tools take an input and are run by hand, so the gate reports them as skipped, and
`test-suite-syntactic` is run by the gate separately, in release mode, with the enabled rule list.

| example | what it is |
| --- | --- |
| `basic_example.rs` | the tour: read a document, validate it, edit the model, write it back |
| `composition.rs` | a composed model walked as objects: the definitions beside the model, a submodel resolved to its definition, the ports of a definition, and the objects a replacement names |
| `extension-example.rs` | a complete SBML package (see the extension chapter of the Biodivine Book) |
| `multi_example.rs` | the `multi` package's worked example: a species declared as a structure (a type, its components, their states) and read back as one |
| `verify-doc-example.rs` | the program behind the "reading a value" block above: it reads one Level 2 Version 4 document and checks that the block's own read - `Species::constant()`, an attribute Level 2 makes optional - answers the specification's default |
| `test-suite-syntactic.rs` | the corpus harness: it compares the library's report against the expectations of the SBML test suite for the rules of `validated-rules.txt` (`scripts/verify.sh` runs it that way) |
| `probe-issues.rs` | prints every issue of one document, or of a corpus directory, one line per issue |
