# Test inputs

The documents the crate's tests read. A test that reads a file from this directory reads somebody
else's document on purpose: the point of a fixture is that the crate reads a document it did not
write, so a fixture is copied rather than constructed in the test.

## Provenance

The specification checkout is not a git repository (it is a directory of released documents and
LaTeX sources), so a copied file is pinned by the name of the release it came from and by its
SHA-256, not by a revision. The table below states both, and the third column states whether the
copy differs from its source. A file that had to be edited for a test says what changed; a verbatim
copy says so.

Every file in `distrib/` comes from the Distributions package of the SBML specification repository.
The released specification is `sbml-level-3/version-1/distrib/sbml-level-3-distrib-package-proposal.pdf`,
titled *The Distributions Package for SBML Level 3*, Version 1 Release 1, dated 2 April 2020 (the file
name is older than the title page). The documents are Level 3 Version 1 core documents.

The package exists in **two incompatible shapes**, and the fixtures are of both, because the crate
types both (`src/distrib` states why):

  * the *release*, which the four files of `sbml-level-3/version-1/distrib/examples/` are:
    `<distrib:listOfUncertainties>` on `SBase`, holding `<distrib:uncertainty>` elements whose
    children are `<distrib:uncertParameter>` and `<distrib:uncertSpan>` elements. The validation
    appendix (`sbml-level-3/version-1/distrib/apdx-validation.tex`) is written against this one;
  * the *schema draft* of `RelaxNG/sbml-distrib/sbml-distrib.rng` ("Distrib Spec Version 0.14
    XX March 2015"), which the two `RelaxNG/test-data/distrib/` files are: one
    `<distrib:uncertainty>` child of an object or a `<distrib:drawFromDistribution>` child of a
    function definition, with an UncertML payload.

| file | source in the specification | generation | changed? |
| --- | --- | --- | --- |
| `distrib/confidence-intervals.xml` | `sbml-level-3/version-1/distrib/examples/confidence-intervals.xml` | release | no |
| `distrib/example_mh_mech.xml` | `sbml-level-3/version-1/distrib/examples/example_mh_mech.xml` | release | no |
| `distrib/pkpd.xml` | `sbml-level-3/version-1/distrib/examples/pkpd.xml` | release | no |
| `distrib/user-defined.xml` | `sbml-level-3/version-1/distrib/examples/user-defined.xml` | release | no |
| `distrib/distrib-example1.xml` | `RelaxNG/test-data/distrib/distrib-example1.xml` | schema draft | no |
| `distrib/distrib-example2.xml` | `RelaxNG/test-data/distrib/distrib-example2.xml` | schema draft | no |

| file | SHA-256 of the copy |
| --- | --- |
| `distrib/confidence-intervals.xml` | `3432a09637601c37bb92c77c16ab042be5a620978be776ebeb32aebd7e52d509` |
| `distrib/example_mh_mech.xml` | `1b23209179d01af53647b818926d9bf53ae62ab4fe353a2e97e632de982204a4` |
| `distrib/pkpd.xml` | `55ecdfcbe64429d7e6eaaa4722dbbdfb75b562c1f7f78173f07a00d2b7201c79` |
| `distrib/user-defined.xml` | `a477aea646cfa6733d70780c93534e544ad990016dc5ae8d363272e7538c2e71` |
| `distrib/distrib-example1.xml` | `7f77e090637facbfe1477f272f02b099f7ff7d272308c450f5c2c51cdabf4022` |
| `distrib/distrib-example2.xml` | `e788066fea7cc0cf689fb42e0979db9ee538cb8b84dd8e8d160baff00fe188fa` |

Two tests read them. `the_distrib_examples_validate_without_a_false_positive` in
`src/core/validation/math.rs` validates the four examples of the release and pins that the math rules
report none of them (the package is typed, so the `unmodelled-package` lint is not expected either).
The typed tests of `src/distrib` read all six: they walk the objects, edit one uncertainty and write
the document back. The negative case of the math rule (a `definitionURL` nobody permits, which has to
keep reporting) is a document built inside that test rather than a file here, because there is
nothing to copy: it is deliberately invalid.

## The Hierarchical Model Composition fixtures

Every file in `comp/` comes from one of two places, and the two are pinned differently because only
one of them is a released document.

The five specification files are copies of the sources of release 3 of the comp Version 1
specification (`sbml-level-3/version-1/comp/spec/`, whose latest released document is
`sbml-l3v1-comp-v1r3.pdf`), except `comp-example1.xml`, which ships with the RelaxNG schema
distribution of the specification repository (`RelaxNG/`, a tree whose `NEWS.txt` records changes up
to 2012-12 and which carries no release number of its own). The three `comp-*.xml` documents are
documents of the SBML syntactic test suite, whose every document comes with an expectation file
(`comp-*.txt`) that the corpus gate reads in place; they are copied here so that the typed tests can
read a document the crate did not write. The corpus those three come from is identified by its
fingerprint rather than by a date, because the checkout has no revision to pin:

```
scripts/full-corpus-baseline/fingerprint.txt:  rule_dirs=936 xml_files=7825 xml_bytes=12652556
```

The same three documents are also read by the corpus gate (`scripts/full_corpus_parity.sh`), which
walks `syntactic/` itself; the copies here are for the typed tests in `src/comp/mod.rs`.

| file | source in the specification | changed? |
| --- | --- | --- |
| `comp/comp-example1.xml` | `RelaxNG/test-data/comp/comp-example1.xml` | no |
| `comp/eg-ports.xml` | `sbml-level-3/version-1/comp/spec/figs/eg-ports.xml` | no |
| `comp/eg-replacement.xml` | `sbml-level-3/version-1/comp/spec/figs/eg-replacement.xml` | no |
| `comp/eg-import-external.xml` | `sbml-level-3/version-1/comp/spec/figs/eg-import-external.xml` | no |
| `comp/enzyme_model.xml` | `sbml-level-3/version-1/comp/spec/figs/enzyme_model.xml` | no |
| `comp/comp-21001-pass-00-01-sev1-l3v1.xml` | `syntactic/comp-21001/comp-21001-pass-00-01-sev1-l3v1.xml` (with its `.txt` expectation file) | no |
| `comp/comp-21101-pass-00-01-sev1-l3v1.xml` | `syntactic/comp-21101/comp-21101-pass-00-01-sev1-l3v1.xml` (with its `.txt` expectation file) | no |
| `comp/comp-20305-pass-00-01-sev1-l3v1.xml` | `syntactic/comp-20305/comp-20305-pass-00-01-sev1-l3v1.xml` (with its `.txt` expectation file) | no |

| file | SHA-256 of the copy |
| --- | --- |
| `comp/comp-example1.xml` | `45063a96a1b501083e3ee4d7907e61e43d55d8cf73f8b27c0e7c5905922b37a5` |
| `comp/eg-ports.xml` | `e582d12b01019eec5117c54e7c151044e189fc3460ec5b6677776576577e51b9` |
| `comp/eg-replacement.xml` | `760f7ec2c7e5ca608a77c800094c2f327fbc3b37dde19769bdd7ed6e2a008c82` |
| `comp/eg-import-external.xml` | `4720f04bd9053577f6b783563984aaf1f07a59c6c926827593d0f6f3448dca41` |
| `comp/enzyme_model.xml` | `68c0a55c3f5d60a852ce2db31593edc74db7757b7fbe7f63c660c5642892c1d1` |
| `comp/comp-21001-pass-00-01-sev1-l3v1.xml` | `2e52a772a9900f8a34091d99b73a866b37911d09f19dd226f8c95dae05425324` |
| `comp/comp-21101-pass-00-01-sev1-l3v1.xml` | `811014a0fa0d9d6c262e6c4cb1a0b43bda7bc6c7a4672a47e474dde3b2571724` |
| `comp/comp-20305-pass-00-01-sev1-l3v1.xml` | `99f98356355cb4278166bc0ea0f35efeee3c4caf2081b8299a5d978713b84b15` |

`eg-import-external.xml` refers to `enzyme_model.xml` by name in its `comp:source` attribute, so both
are needed for that fixture to be self-contained; the same is true of `eg-ports.xml`, whose external
model definition names the same file.

The tests that read them are in the `tests` module of `src/comp/mod.rs`: one per fixture that walks
the typed objects of the document, and one edit-and-serialize leg per document.

## The Dynamic Structures fixtures

Every file in `dyn/` comes from the Dynamic Structures package of the specification checkout. The
package is a **draft**: the schema header says "current schema reflects Dyn Specification Version 1
Release 0.1 XX Oct 2014" (`RelaxNG/sbml-dyn/sbml-dyn.rng`), the specification's introduction still
asks for the URL of its own proposal (`sbml-level-3/version-1/dyn/spec/intro.tex`), and the checkout
holds no released version of it. Every document is a Level 3 Version 1 core document. No document of
the compiled corpus binds the namespace, so these five are the whole of the evidence the typed tests
have.

| file | source in the specification | changed? |
| --- | --- | --- |
| `dyn/dyn-example1.xml` | `RelaxNG/test-data/dyn/dyn-example1.xml` | no |
| `dyn/dyn-example2.xml` | `RelaxNG/test-data/dyn/dyn-example2.xml` | no |
| `dyn/dyn-example2-with-groups.xml` | the `example` environment of `sbml-level-3/version-1/dyn/spec/examples.tex:199`-`:267`, "Example for using `dyn` with the SBML Groups package" | no |
| `dyn/dyn-example-lattice.xml` | the `example` environment of `sbml-level-3/version-1/dyn/spec/examples.tex:89`-`:191`, "Example for using `dyn` in a lattice-based model" | no |
| `dyn/spatial-components.xml` | written for `src/dyn` (one compartment, three Cartesian axes and the ontology term) | not a copy |

| file | SHA-256 of the copy |
| --- | --- |
| `dyn/dyn-example1.xml` | `51300f8db0d515a4540778b78b56e8b2d9f576051a61a59d5df5fe7c79ba44af` |
| `dyn/dyn-example2.xml` | `42fc7ae78201e216ff4d9fd277474fb13a10d355ccc5f043ad3a4bc941e8c14b` |
| `dyn/dyn-example2-with-groups.xml` | `7ed99639ad836b8356ebbeccde84947dc819400d7e10185087408385625c09fe` |
| `dyn/dyn-example-lattice.xml` | `1bcd6c92e3d346caa2c0db9f6344b222c3671f0b942841cd43a0a258137be1c9` |
| `dyn/spatial-components.xml` | `0385db8f348d56392384b4c66e30667a6c1e498fdf5e99bfff2e3d57995240f3` |

What each one exercises, and the one thing a reader would not guess from its name:

  * `dyn-example1.xml` declares the package and uses the two `event` extensions only
    (`dyn:applyToAll` and `dyn:cboTerm`), so it is the negative case of the reference rules.
  * `dyn-example2.xml` is the schema test data's copy of the third example of `examples.tex`, and the
    copy **drops the `groups` part** of that example, which is where the identifier its only
    `dynElement` names is defined. It is schema-valid (the schema has no `keyref`) and it violates
    rule `dyn-20306`; the tests assert exactly that one report, and the copy is kept rather than
    repaired because that is the document the specification repository ships.
  * `dyn-example2-with-groups.xml` is the same example as printed, with the `groups` part, so it is
    the only document in the checkout that exercises a `dyn:idRef` end to end (the reference names a
    `groups:id`, which `groups-10301` puts in the `SId` namespace of the model).
  * `dyn-example-lattice.xml` is the second example of `examples.tex`: four compartments, two axes
    each, and the Hierarchical Model Composition package's replacements in the same document. It is
    the only *specification* document that uses the spatial half, and it validates without a report.
    It is also the crate's only document that uses both packages at once (`comp:required="true"`, four
    `comp:modelDefinition` replacements beside the spatial components), so it is the regression test
    for the two document passes not interfering with each other.
  * `spatial-components.xml` is the module page's example: the smallest document that uses a spatial
    component, which the firing tests also build on.

The tests that read them are in `src/dyn/tests.rs` (the five fixture reports, the typed walk, one
read-edit-write leg per document) and `src/dyn/validation/tests.rs` (documents built per rule, because
a document that violates exactly one rule is deliberately invalid).

## The directories without a provenance note

`test-fbc/`, `test-layout/` and `test-qual/` predate this note and carry no recorded provenance:
nothing in the repository states which document, release or corpus directory each of their files
came from, and several of them are hand-written minimal documents rather than copies. A session that
needs to re-derive one of them has to match it against the specification or the syntactic test suite
by content. They are listed here so that the absence is visible rather than assumed.

Two facts about `test-qual/` are known and are recorded here because they are easy to trip over:

  * `test_qual_10215_identifiers.xml` and `test_qual_10215_function_term.xml` are hand-written
    documents of this repository, not copies. They exist for rule 10215: the first names a
    `qualitativeSpecies` id and the id of an `input` of its transition, the two classes the Qual
    package defines with mathematical meaning, and the second names an identifier its model does not
    declare.
  * The other eleven files are variants of the specification's own example,
    `sbml-level-3/version-1/qual/spec/Examples/phage_lambda.sbml`. That example declares the
    qualitative species `s_Cl` and `s_Cll` and then writes `s_CI` and `s_CII` in its formulas, so a
    reader that checks the identifiers of a formula reports five violations of core rule 10215 in
    the published example itself. The crate's copies use the declared spellings (`s_Cl`, `s_Cll`),
    because a fixture of this repository is a document the crate should read without a report that
    is not the point of the test. The published example is left as it is.

## The six documents at the top level

Six documents sit at the top of this directory rather than in a package's subdirectory, and they are
the six the lists above do not account for. They are copies of published models rather than of the
specification's example directories, so no table above names them; what the documents themselves
state, and what the commit that added each one records, is this:

| file | what it is | source |
| --- | --- | --- |
| `model.sbml` | a 19 kB Level 3 Version 2 `qual` model of the p53-mdm2 network, with a `layout` extension; the crate's most-read fixture | its own `notes` say it is "an adapted version of the logical model of the p53-mdm2 network described in Fig. 5a of Abou-Jaoudé et al.", with an RDF qualifier to `pubmed/19233211`. It entered the repository with `eb9a6f6` ("Add some example code re: reference counting and locks") and its level and version attributes were brought to Level 3 Version 2 in `29cdfa6` and `b3a68ba`. The repository records nothing further. |
| `apoptosis_stable.sbml` | a 77 kB Level 3 Version 2 model that uses `qual` and `layout`; the document the package-declaration helpers demonstrate on | the model carries no `name`, and the document's only `notes` is a one-line note inside `qual:transition` `tr_sa79` whose text is `Signor` (the SIGNOR signalling database). Its annotations identify their objects with 62 `urn:casq:` URNs - 31 of the `cdid` kind, a component (`urn:casq:cdid:s2`), and 31 of the `function` kind, a process built from them (`urn:casq:function:FAS/FASL_complex`); 59 distinct - and their sources with 48 `urn:miriam:` resources (23 PubMed, 14 KEGG pathway, 9 NCBI taxonomy, 1 NCBI protein, 1 MeSH), both counted with `grep -o 'urn:casq:[^"]*' \| wc -l` and `grep -o 'urn:miriam:[^:"]*:[^"]*' \| cut -d: -f3 \| sort \| uniq -c`; the 110 of them are every `rdf:li` resource of the document's annotations - 109 lists under `bqbiol:isDescribedBy` and one `bqbiol:isEncodedBy` (the NCBI protein, `:521-525`). It entered the repository with `0207a2f` ("Utility methods to read/ensure package declarations, plus a little demo"), which is the whole of the *repository's* record; the source evidence is the document's own annotations. |
| `cholesterol_metabolism_and_atherosclerosis.xml` | a 322 kB Level 3 Version 2 core model, the crate's largest: whole-body cholesterol metabolism merged with an atherosclerosis model | its own `notes` say it is the "Merged model of whole body cholesterol metabolism (BIOMD0000000434) and atherosclerosis (MODEL1002160000).", i.e. two BioModels entries; the file is a COPASI export carrying that tool's annotations and the citation `pubmed/23046614`. It entered the repository with `084d2bf` ("Add test file") and its level and version attributes were brought to Level 3 Version 2 in `29cdfa6`. |
| `COVID19_immunotherapy_Mathematical_Model.xml` | a 159 kB Level 2 Version 4 core model of a COVID-19 immunotherapy; the directory's only document of a level the crate reads but does not resolve to an object model | an XML comment above the root element says it was "Created by COPASI version 4.36 (Build 260) on 2022-06-13 with libSBML version 5.19.4", and the model's `name` is "COVID-19 immunotherapy A mathematical model". It entered the repository with `1bb851b` ("Add input test files"). |
| `Mukandavire2020.xml` | a 42 kB Level 3 Version 2 core model with `layout` and `render`; a package the crate types and one it does not, in one document | its annotation names `biomodels.db/BIOMD0000000978` and `MODEL2012010001`, and its model `name` is "Mukandavire2020 - SEIR model of early COVID-19 transmission in South Africa"; the file is a COPASI export. It entered the repository with `1bb851b` and its level and version attributes were brought to Level 3 Version 2 in `29cdfa6`. |
| `untitled.xml` | a 1.5 kB Level 3 Version 2 document with no content beyond the five default `unitDefinition`s (its root declares the `layout` and `render` namespaces, each with `required="false"`, and holds no element of either); the directory's smallest | the model's `id` is `New_Model` and its `metaid` is `COPASI0`, which is what COPASI writes for a document saved as "New Model"; the file entered the repository with `c054403` ("Adds tests") beside the `layout` fixtures. No further source is recorded. |

Three things about the group as a whole:

  * **"Copied" is a statement about the text, not about a recorded download.** For four of the six it
    is the commit that added the file which is the evidence, and for the other two (`apoptosis_stable.sbml`,
    `untitled.xml`) even that says only that the file was needed for a test. None of the six has a
    SHA-256 row above, because a digest pins a copy against a *source*, and these have no source in
    the specification checkout to pin against.
  * **They are read.** `model.sbml` is read by the front page's own program
    (`examples/basic_example.rs`), by the seven files of the XML layer's tests, by the `math` module's
    and by the tests of seven package modules (`arrays`, `comp`, `distrib`, `dyn`, `groups`, `qual`,
    `req`); `apoptosis_stable.sbml` and `cholesterol_metabolism_and_atherosclerosis.xml` by the crate
    root's test module, the latter also by the `core` module's example; `Mukandavire2020.xml` by the
    crate root's tests and the `math` module's; `COVID19_immunotherapy_Mathematical_Model.xml` by
    `examples/basic_example.rs` as the commented alternative fixture; and all six by the
    directory-wide math sweep of `src/math/tests.rs`, which walks every `.xml` and `.sbml` below
    `test-inputs`. That sweep is why `untitled.xml`, which no test names, is not dead.
  * **The licence position is the one below, and it is the reason none of the six ships.** The
    documents are other people's models and no licence grant accompanies any of them; a reader who
    needs the licence question answered for a specific file gets the same answer as for the rest of
    the directory.

## Why the directory is not shipped

`Cargo.toml` lists `test-inputs` in `exclude`, so the published crate does not contain it, while the
tests read it by a relative path. A `cargo test` on the unpacked published crate therefore compiles
(the packaged crate's own tests build: that is what `[package] exclude` has to guarantee, and
`docs/design/decisions.md` D11 states why) and then fails on the tests that read a fixture — 553 of
the library's 680 tests pass and the other 127 read a document from here. Shipping the directory
would make those 127 run, and it is not done because the documents are other people's: this file
records their source and their SHA-256 but no licence grant accompanies them, and redistributing them
is not a decision `Cargo.toml` can make. The failing tests are therefore a property of this
repository, not of one fixture; it is recorded here because a reader of this directory is the one who
will meet it.

## The Groups fixtures

The four documents in `groups/` are copies of the Groups package examples that ship with the RelaxNG
schema distribution of the specification repository (`RelaxNG/test-data/groups/`), whose `NEWS.txt`
records changes up to 2012-12 and which carries no release number of its own. They are Level 3
Version 1 documents. The typed tests of `src/groups/mod.rs` read them; the corpus gate reads the
corpus's own copies separately, because a document of the suite comes with an expectation file the
harness compares against.

| file | source in the specification | changed? |
| --- | --- | --- |
| `groups/groups_example1.xml` | `RelaxNG/test-data/groups/groups_example1.xml` | no |
| `groups/groups_rule_example.xml` | `RelaxNG/test-data/groups/groups_rule_example.xml` | no |
| `groups/groups_speciestype_example.xml` | `RelaxNG/test-data/groups/groups_speciestype_example.xml` | no |
| `groups/groups-nested-example.xml` | `RelaxNG/test-data/groups/groups-nested-example.xml` | no |

| file | SHA-256 of the copy |
| --- | --- |
| `groups/groups_example1.xml` | `001010f8528ee91a8be9d56c6f742a121bc37dac42166634e281aba7ba16f5cd` |
| `groups/groups_rule_example.xml` | `34f0f91617e723a5d089294486e634d40a33d79cfe6a17672763632d1f8b24a1` |
| `groups/groups_speciestype_example.xml` | `21284740b384ee3ca71ef19d632d0c368baddf1839056d960d231f647f6826c6` |
| `groups/groups-nested-example.xml` | `1406e3a40b0f96988d7b19d489ee8698411fa70d3f8a73446563dd1050698055` |

Two of them are worth a sentence beyond their provenance, because they are the shapes a hand-written
document would not have produced: `groups_speciestype_example.xml` and `groups-nested-example.xml`
put a *default* namespace declaration on the `listOfGroups` element, so their group and member
elements are in the package namespace without a prefix, and the crate reads them through the same
accessors. The edited-and-written test of the package therefore covers both spellings.

## The Required Elements fixtures

The Required Elements package has no released specification document in the checkout this crate was
written against: the only one is `sbml-level-3/version-1/req/specification/sbml-req-draft-2013-05-30.pdf`,
"Required Elements, Version 1 Release 0.5 (Draft)", dated 30 May 2013, and the header of its RelaxNG
schema says the same. One fixture is that package's example from the schema distribution, and the
other is written for the crate's typed tests, because the package's own example binds a second,
untyped package and the crate's corpus contains no document of the package at all.

| file | source | changed? |
| --- | --- | --- |
| `req/req_example1.xml` | `RelaxNG/test-data/req/req_example1.xml` | no |
| `req/changed-math.sbml` | written for `src/req` (a model with two species, one of which carries a `listOfChangedMaths`) | not a copy |

| file | SHA-256 of the copy |
| --- | --- |
| `req/req_example1.xml` | `a120e381e82516b394d96f65f9cec83be91a3d91477b7ce48766049b5f8a6889` |
| `req/changed-math.sbml` | `9389ef46c89af5b8f217bae8360fd7844776042f592f5b9557eaafa7aeac079a` |

The two are used for the two halves of the package's test: `req/changed-math.sbml` is the single-package
document the typed tests and the module documentation's example read, and `req/req_example1.xml` is the
preservation test, because it declares the Distributions package as well (`distrib:required="true"`,
a `drawFromDistribution` child of the function definition the statement is about) and shows that a read,
a typed edit and a write keep the content of the package this crate does not type.

## The Multi-state Species fixtures

The `multi` package ships one example per test-data directory and a set of examples inside its own
specification sources. Three of those documents are complete and self-contained, and they are copied
here verbatim; the package's other examples are fragments of the specification text (one of them
contains a literal `...`), so a fourth document is written for the crate's tests and its worked
example. The copies come from the RelaxNG schema distribution of the specification repository
(`RelaxNG/`, a tree whose `NEWS.txt` records changes up to 2012-12 and which carries no release
number of its own) and from the released specification, Version 1 Release 1.1.2 (17 April 2020).

| file | source | changed? |
| --- | --- | --- |
| `multi/multi_example1.xml` | `RelaxNG/test-data/multi/multi_example1.xml` | no |
| `multi/multi_example2.xml` | `RelaxNG/test-data/multi/multi_example2.xml` | no |
| `multi/multi_example4.xml` | `RelaxNG/test-data/multi/multi_example4.xml` | no |
| `multi/composed-species.sbml` | written for `src/multi` (a receptor with two binding sites of one species type, one of them phosphorylated) | not a copy |

| file | SHA-256 of the copy |
| --- | --- |
| `multi/composed-species.sbml` | `43a5ffaf0d36bf2350c8e826481bbc9a6c6151a3dd4d7541edc6c05420a7cd89` |
| `multi/multi_example1.xml` | `a42e574357e80034dc50a3edaf3ec27f19deedf93cedaecc69f8c0eb0ea4f91f` |
| `multi/multi_example2.xml` | `cd5e57de485ee6d5e4d776f7b72a781835a64e69818e1686bfdb35288c2c7213` |
| `multi/multi_example4.xml` | `572880ecd10bbff3c1f05ee970f11704a1f0d968aaba527613d510e873e9a9b6` |

What each of them is for: `composed-species.sbml` is the document the module documentation, the
example program and the rule tests read, because it is the only one whose references all resolve;
`multi_example1.xml` is the specification's compartment-reference example; `multi_example2.xml` is the
one example that groups states with a `subListOfSpeciesFeatures`, and it is also a *partial* model
(it names species types it does not declare), which makes it the negative case of the reference
checks; `multi_example4.xml` is the largest of the three and the one that exercises the component
indexes of a nested species type. The two large documents are lossless on a read and a write, which
the crate's corpus gate measures over the whole suite and `src/multi/tests.rs` measures per file.

One document of the specification's own examples is deliberately *not* copied: the package's
`SpeciesTypeComponentIndexExample.xml` uses the `occur` attribute of a component index and the
`denotedSpeciesTypeComponentIndex` class, both of which the specification removed in Version 1.0.5,
and `code_SpeciesTypeAndComponent.xml` is a fragment with ellipses where the content would be. A
fixture of a class the released specification no longer defines would test a language this crate
does not describe.

## The Arrays fixture

Every file in `arrays/` comes from the Arrays package of the specification checkout. The package is a
**draft**: the schema header says "current schema reflects Arrays Specification Version 0.3 alpha
XX September 2015" (`RelaxNG/sbml-arrays/sbml-arrays.rng`), and its validation appendix prints its
rule ids from a counter instead of writing them down, so the ids are positions
(`scripts/spec_coverage.py` derives them; `spec-coverage/rules.csv` holds the 44). The document is a
Level 3 Version 1 core document. No document of the compiled corpus binds the namespace.

| file | source in the specification | changed? |
| --- | --- | --- |
| `arrays/arrays-example1.xml` | `RelaxNG/test-data/arrays/arrays-example1.xml` | no |

| file | SHA-256 of the copy |
| --- | --- |
| `arrays/arrays-example1.xml` | `4d02d50e11d61a9f834fbf7918ec81f9ebc444548f859c0bd92be468e2d82bb8` |

The document is the one piece of evidence that the package's MathML extension works: it declares the
package with `arrays:required="true"` and writes a `<selector/>` twice, inside the `math` of the two
`listOfIndices` of its reaction, which core rule 10202 does not permit on its own. Before that rule
learned the package extension the specification's own example earned two `10202` Errors; the test
`the_arrays_example_has_no_mathml_report` in `src/core/validation/math.rs` is what keeps it clean.

It does not use `<vector>`, and no XML file of the checkout does. Two examples printed inside the
specification's prose use it, both of them fragments rather than documents: the initial assignment of
`sbml-level-3/version-1/arrays/spec/syntax.tex:438`-`:472` (a `selector` over a three-entry vector) and
the one of `sbml-level-3/version-1/arrays/spec/examples.tex:180`-`:226` (a `selector` over an
eleven-entry vector). The proposal directory has a third (`proposal/examples.tex:337`). The `vector`
side of the extension is therefore evidenced by documents the tests build, not by a fixture.
