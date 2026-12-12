Whole-corpus syntactic-suite parity baseline
============================================

This directory holds the expected output of `scripts/corpus.py`, which runs the SBML syntactic
test-suite example with NO rule filter and records, sorted and with duplicate counts:

  * every issue the library reports for every document of the corpus, including the reports the
    mismatch report cannot express (a report beyond what an expectation file lists, and the
    library's own diagnostics), and
  * every document whose text does not survive a read -> write -> read cycle unchanged.

The mismatch census (which rules disagree with the suite's expectations) is *not* recorded: it is
a pure function of the issue dump below, the expectation files of the corpus, the harness's
`KNOWN_DIFFERENCES` and the library-lint ids of the rule table, and `corpus.py census
--from-baseline` recomputes it from exactly those inputs - byte-identically. `corpus.py check`
prints the mismatch census of its run for information only; the issue dump is what gates it.

It complements `validated-rules.txt`, which lists only the rules this crate declares as checked:
the snapshot here also covers every other rule that appears in the corpus, every level the harness
reads (Level 3 Version 1 and Version 2 alike), and the effect of reading and writing on document
text.

Provenance
----------
The snapshot is derived from the unpacked SBML syntactic test suite in `./syntactic`, which is
git-ignored (download a release from https://github.com/sbmlteam/sbml-test-suite/releases and
extract the `syntactic` subset). `fingerprint.txt` records the corpus the snapshot was recorded
from (rule-directory, XML-file and XML-byte counts); the check refuses to compare against a
different corpus and asks for a re-record instead. First recorded on 2026-10-16. The corpus is
identified by that fingerprint rather than by a date, so re-recording from an unchanged corpus
leaves every file in this directory byte-identical.

Files
-----
  fingerprint.txt               the corpus fingerprint the snapshot was recorded from
  test_suite_issues.txt.sorted  sorted, count-prefixed `document|rule|severity` lines for every
                                reported issue (an issue that a document is *expected* to have is
                                in this file even though the mismatch report cannot see it)
  test_suite_roundtrip.txt.sorted  sorted, count-prefixed lines for the documents whose text
                                changes on a read -> write -> read cycle (empty once reading is
                                lossless)

Subcommands of `scripts/corpus.py`
----------------------------------
  check                  run the harness (no rule filter) and compare the issue dump, the
                         round-trip report and the fingerprint with this directory; print the
                         run's mismatch census for information only; exit non-zero on any
                         difference
  record                 the same run, writing the three files above
  census [--from-baseline]
                         the mismatch census, from a fresh run or recomputed from the recorded
                         issue dump and the expectation files of `./syntactic` (no harness run)
  diff OLD NEW           attribute a moved snapshot line of two directories to a rule and a kind
                         of change (the two directories hold this directory's form or the report
                         files of a run)
  duplicates             the duplicated-report diagnostic: `(document, rule)` pairs the library
                         reports more often than the corpus expects. A diagnostic, not a gate: a
                         new duplicate changes the count-prefixed issue dump and fails `check` on
                         its own

Re-record with `python3 scripts/corpus.py record` after a deliberate change to the reported
issues (or after upgrading the corpus), and review the resulting diff (`corpus.py diff`) rule by
rule.