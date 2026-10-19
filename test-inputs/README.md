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

Every file in `distrib/` comes from the Distributions package of the SBML specification repository
(`sbml-level-3/version-1/distrib/`). That package ships no released specification document: the only
PDF in its directory is `sbml-level-3-distrib-package-proposal.pdf`, a proposal, which is why the
source column names the examples directory rather than a release. The documents are Level 3
Version 1 core documents.

| file | source in the specification | changed? |
| --- | --- | --- |
| `distrib/confidence-intervals.xml` | `sbml-level-3/version-1/distrib/examples/confidence-intervals.xml` | no |
| `distrib/example_mh_mech.xml` | `sbml-level-3/version-1/distrib/examples/example_mh_mech.xml` | no |
| `distrib/pkpd.xml` | `sbml-level-3/version-1/distrib/examples/pkpd.xml` | no |
| `distrib/user-defined.xml` | `sbml-level-3/version-1/distrib/examples/user-defined.xml` | no |

| file | SHA-256 of the copy |
| --- | --- |
| `distrib/confidence-intervals.xml` | `3432a09637601c37bb92c77c16ab042be5a620978be776ebeb32aebd7e52d509` |
| `distrib/example_mh_mech.xml` | `1b23209179d01af53647b818926d9bf53ae62ab4fe353a2e97e632de982204a4` |
| `distrib/pkpd.xml` | `55ecdfcbe64429d7e6eaaa4722dbbdfb75b562c1f7f78173f07a00d2b7201c79` |
| `distrib/user-defined.xml` | `a477aea646cfa6733d70780c93534e544ad990016dc5ae8d363272e7538c2e71` |

The test that reads them is `the_distrib_examples_validate_without_a_false_positive` in
`src/core/validation/math.rs`; it validates each document and pins the result per rule. The negative
case of the same rule (a `definitionURL` nobody permits, which has to keep reporting) is a document
built inside that test rather than a file here, because there is nothing to copy: it is deliberately
invalid.

## The directories without a provenance note

`test-fbc/`, `test-layout/` and `test-qual/` predate this note and carry no recorded provenance:
nothing in the repository states which document, release or corpus directory each of their files
came from, and several of them are hand-written minimal documents rather than copies. A session that
needs to re-derive one of them has to match it against the specification or the syntactic test suite
by content. They are listed here so that the absence is visible rather than assumed.

## Why the directory is not shipped

`Cargo.toml` lists `test-inputs` in `exclude`, so the published crate does not contain it, while the
tests read it by a relative path. A `cargo test` on the unpacked published crate therefore fails on
the tests that read a fixture. That is a repository-wide packaging question, not a property of one
fixture; it is recorded here because a reader of this directory is the one who will meet it.
