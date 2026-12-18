#!/usr/bin/env python3
"""The whole-corpus gate and its measurement tools, in one script.

The gate compares the library's report over the whole SBML syntactic test suite against the
recorded baseline in `scripts/full-corpus-baseline/`:

    python3 scripts/corpus.py check              # the gate: compare a fresh run with the baseline
    python3 scripts/corpus.py record             # (re)record the baseline from the current corpus
    python3 scripts/corpus.py census             # the mismatch census of a fresh run
    python3 scripts/corpus.py census --from-baseline   # the same census without a harness run
    python3 scripts/corpus.py diff OLD NEW       # attribute a moved snapshot line to a rule
    python3 scripts/corpus.py duplicates         # the duplicated-report diagnostic

`check` and `record` run the harness - the release example `test_suite_syntactic` with
`--dump-issues --check-roundtrip` and **no** rule filter - and compare three recorded files: the
issue dump (`test_suite_issues.txt.sorted`, one `document|rule|severity` line per reported issue
with its multiplicity), the round-trip report (`test_suite_roundtrip.txt.sorted`, empty once
reading is lossless) and the corpus fingerprint (`fingerprint.txt`). The three mismatch reports the
example also writes (`test_suite_{error,warning,info}.txt`) are no longer recorded: the mismatch census is a pure
function of the issue dump, the expectation files of `./syntactic`, the harness's
`KNOWN_DIFFERENCES` and the library-lint ids of the rule table, and `census --from-baseline`
recomputes them from exactly those inputs - byte-identically. Recording them as well would keep a
second copy of the same fact. The mismatch census of a run is printed by `check` for information
only.

Both formats are plain text. A *report file* holds one line per event; a *sorted snapshot* is the
`LC_ALL=C sort | uniq -c` form of it, with the count right-aligned in seven columns and then one
space - the format `scripts/full-corpus-baseline/` holds, and the one this script writes, so a
re-record of an unchanged corpus leaves every file byte-identical.

The gate needs the unpacked test suite in `./syntactic` (pinned by the recorded fingerprint);
without it, `check` and `record` report a skip and exit successfully, matching the convention of
`scripts/verify.sh`. A harness run overwrites the example's `test_suite_*.txt` files in the crate
root and restores their previous contents on exit.
"""

from __future__ import annotations

import argparse
import collections
import datetime
import difflib
import os
import re
import shutil
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from corpus_lib import (  # noqa: E402
    MISMATCH,
    corpus_documents,
    family_of,
    half_of,
    has_spec_provenance,
    parse_expectation,
    provenance_of,
    read_report,
    read_snapshot,
    scope_label,
)

#: The crate root, derived from this file.
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
#: The unpacked corpus and the recorded baseline.
CORPUS = os.path.join(ROOT, "syntactic")
BASELINE = os.path.join(ROOT, "scripts", "full-corpus-baseline")

#: The five report files of the example, and the two that are recorded (plus the fingerprint).
REPORTS = ("error", "warning", "info", "issues", "roundtrip")
RECORDED = ("issues", "roundtrip")
#: The severity of the three mismatch reports, in the order of the census tables.
SEVERITIES = ("error", "warning", "info")
SEVERITY_OF_REPORT = {"error": "Error", "warning": "Warning", "info": "Informational"}

# --- the byte formats -------------------------------------------------------------------------


def corpus_fingerprint() -> str:
    """The corpus fingerprint, in the format of `scripts/full-corpus-baseline/fingerprint.txt`.

    Order-independent (the file list is sorted before it is measured); the same three counts the
    old shell gate computed with `find | wc`, so a baseline recorded before this script keeps its
    meaning.
    """
    directories = [
        entry.path
        for entry in os.scandir(CORPUS)
        if entry.is_dir() and not entry.is_symlink()
    ]
    xml_files = []
    for directory, _subdirectories, names in os.walk(CORPUS):
        for name in names:
            if name.endswith(".xml"):
                path = os.path.join(directory, name)
                if not os.path.islink(path):
                    xml_files.append(path)
    xml_files.sort()
    total = sum(os.stat(path).st_size for path in xml_files)
    return f"rule_dirs={len(directories)} xml_files={len(xml_files)} xml_bytes={total}"


def count_lines(lines) -> str:
    """Render lines in the format of GNU `uniq -c`: the count right-aligned in seven columns.

    The order is the byte order of the C locale, so the same report gives the same snapshot on
    every system. This is the format of every recorded snapshot and the one `check` compares
    against, byte for byte.
    """
    out: list[str] = []
    previous = None
    count = 0
    for line in sorted(lines, key=lambda it: it.encode()):
        if previous is not None and line != previous:
            out.append(f"{count:7d} {previous}")
            count = 0
        previous = line
        count += 1
    if previous is not None:
        out.append(f"{count:7d} {previous}")
    return "\n".join(out) + ("\n" if out else "")


def render_snapshot(lines) -> str:
    """The sorted, count-prefixed snapshot text of a set of report lines."""
    return count_lines(lines)


# --- the two sources the census needs beyond the issue dump ------------------------------------
#
# The mismatch computation of the harness (`sbml-test-suite`'s `test_helper`) needs three inputs
# that live in the crate's own sources: the accepted disagreements (the harness's
# `KNOWN_DIFFERENCES`, grouped by rule, direction and reason, in the sibling data file), the
# library-lint ids of the rule table (`is_spec_rule`), and the expectation files of the corpus.
# The parsers below read the two source tables as text - they fail loudly (asserts on the group
# count, on every documents entry being parsed, and on the expanded document count) if the shape
# they parse changes, so a reformatting of either table is a failure of the tool, not a silent
# loss of a record.

#: One `KnownDifferenceGroup` of the harness's known-difference data. The reason is a single-line
#: string literal (the generator writes it on one line); the documents list holds one quoted
#: `directory/file` id per line.
KNOWN_DIFFERENCE_GROUP = re.compile(
    r'KnownDifferenceGroup \{\s*rule: "(?P<rule>[^"]+)",\s*'
    r"direction: DifferenceDirection::(?P<direction>Reported|Missed),\s*"
    r'reason: "(?P<reason>(?:[^"\\]|\\.)*)",\s*'
    r"documents: &\[(?P<documents>[^\]]*)\],",
)
#: One quoted string literal inside a `documents` list.
DOCUMENT_LITERAL = re.compile(r'"(?:[^"\\]|\\.)*"')
#: The number of per-document entries the expanded groups must hold (the shape pin).
KNOWN_DIFFERENCE_DOCUMENTS = 119
#: One `RuleDescriptor` of the rule table that is a library lint.
LIBRARY_LINT = re.compile(r'id: "(?P<id>[^"]+)", kind: RuleKind::LibraryLint')

_known_differences: list[tuple[str, str, str]] | None = None
_library_lints: set[str] | None = None


def _rust_string(literal: str) -> str:
    """The value of a Rust string literal without its quotes (the escapes the data uses)."""
    body = literal[1:-1]
    return body.replace('\\"', '"').replace("\\\\", "\\")


def known_differences() -> list[tuple[str, str, str]]:
    """The `(rule, document, direction)` of every `KNOWN_DIFFERENCES` entry of the harness.

    The data is grouped by `(rule, direction, reason)`; each group's documents list is expanded
    into one entry per document, so the callers see the same per-document triple set the flat
    records of the old harness gave them. The document is matched **exactly**, against the
    `directory/file` id the reports use - the same rule the harness's `covers` applies.
    """
    global _known_differences
    if _known_differences is None:
        path = os.path.join(
            ROOT, "examples", "test_suite_syntactic", "known_differences.rs"
        )
        with open(path, encoding="utf-8") as source:
            text = source.read()
        groups = list(KNOWN_DIFFERENCE_GROUP.finditer(text))
        # Shape check 1: a reformatting that the regex does not see would drop a group, and with
        # it every disagreement it records.
        assert len(groups) == text.count("KnownDifferenceGroup {"), (
            f"{path}: parsed {len(groups)} of "
            f"{text.count('KnownDifferenceGroup {')} known-difference groups"
        )
        records: list[tuple[str, str, str]] = []
        for group in groups:
            documents = group.group("documents")
            literals = DOCUMENT_LITERAL.findall(documents)
            # Shape check 2: every quoted string of the documents list was parsed as a document;
            # a list shape the regex does not model would otherwise lose documents silently.
            assert documents.count('"') == 2 * len(literals), (
                f"{path}: unparsed string in the documents list of the group "
                f"{group.group('rule')} ({group.group('direction')})"
            )
            records.extend(
                (group.group("rule"), _rust_string(literal), group.group("direction"))
                for literal in literals
            )
        # Shape check 3: the expanded record count is pinned, so a group whose documents list the
        # regex only partly sees fails here instead of turning a covered report into a mismatch.
        assert len(records) == KNOWN_DIFFERENCE_DOCUMENTS, (
            f"{path}: the {len(groups)} groups expand to {len(records)} documents, "
            f"expected {KNOWN_DIFFERENCE_DOCUMENTS}"
        )
        _known_differences = records
    return _known_differences


def library_lints() -> set[str]:
    """The rule ids the crate's rule table classifies as `RuleKind::LibraryLint`.

    `is_spec_rule` of the rule table is the only classification of a rule id in the crate: an id
    the table calls a lint takes no part in the mismatch comparison (the expectation files of the
    suite list specification rule ids), while every other id - including one the table does not
    know - does.
    """
    global _library_lints
    if _library_lints is None:
        path = os.path.join(ROOT, "src", "validation", "rules.rs")
        with open(path, encoding="utf-8") as source:
            text = source.read()
        lints = LIBRARY_LINT.findall(text)
        assert len(lints) == text.count("RuleKind::LibraryLint"), (
            f"{path}: parsed {len(lints)} of "
            f"{text.count('RuleKind::LibraryLint')} library lints"
        )
        _library_lints = set(lints)
    return _library_lints


def read_expectation(path: str) -> dict[str, tuple[str, int]]:
    """One expectation file as `rule -> (severity, count)`, the harness's own reading of it.

    The harness unwraps the file, so every document it reads has one; a missing file is an error
    here as well, not a silent empty expectation.
    """
    if not os.path.exists(path):
        raise SystemExit(f"FAIL: the document has no expectation file: {path}")
    result: dict[str, list] = {}
    last_rule = None
    with open(path, encoding="utf-8") as source:
        for line in source:
            parts = line.split(":")
            if len(parts) != 2:
                continue
            key = parts[0].strip()
            if key == "Validation id":
                last_rule = parts[1].strip()
            elif key == "Severity":
                if last_rule is None:
                    raise SystemExit(f"severity without a rule id in {path}")
                severity = parts[1].strip()
                if severity not in ("Error", "Warning", "Informational"):
                    raise SystemExit(f"unknown severity {severity} in {path}")
                entry = result.setdefault(last_rule, [severity, 0])
                if entry[0] != severity:
                    raise SystemExit(f"two severities for one rule in {path}")
                entry[1] += 1
                last_rule = None
    return {rule: (severity, count) for rule, (severity, count) in result.items()}


def read_dump(path: str) -> collections.Counter:
    """One issue dump (either form) as a `Counter` of `document|rule|severity` -> count."""
    counts: collections.Counter = collections.Counter()
    with open(path, encoding="utf-8", errors="replace") as source:
        for raw in source:
            raw = raw.rstrip("\n")
            if not raw.strip():
                continue
            sorted_form = re.match(r"^\s*(?P<count>\d+) (?P<line>[^|]+\|[^|]+\|[^|]+)$", raw)
            if sorted_form is not None:
                counts[sorted_form.group("line")] += int(sorted_form.group("count"))
            else:
                counts[raw] += 1
    return counts


def mismatches_from_dump(
    dump: collections.Counter, corpus: str
) -> dict[str, list[str]]:
    """The three mismatch reports the issue dump implies, by severity name.

    This is the comparison of the harness (`sbml-test-suite`'s `test_helper`, with no rule filter
    and both versions read) recomputed from the dump: for every document, a report matches an
    expectation when the rule *and* the severity agree (the expectation file states one severity
    per rule), so the reports beyond what the expectation lists are either covered by a
    `KNOWN_DIFFERENCES` entry or are a `Found unexpected` mismatch - including a report of a
    listed rule under another severity, which leaves the expectation un-decremented for the
    `Missed` side - and every expectation the reports do not exhaust and no entry covers is a
    `Missed` mismatch; library lints take part in neither side. The result is exact:
    `census --from-baseline` reproduces the recorded mismatch snapshots of the baseline byte for
    byte with it.
    """
    reported_cover = {
        (rule, document) for rule, document, direction in known_differences()
        if direction == "Reported"
    }
    missed_cover = {
        (rule, document) for rule, document, direction in known_differences()
        if direction == "Missed"
    }
    lints = library_lints()
    per_document: dict[str, list[tuple[str, str]]] = collections.defaultdict(list)
    for line, count in dump.items():
        document, rule, severity = line.split("|")
        per_document[document].extend([(rule, severity)] * count)

    buckets: dict[str, list[str]] = {name: [] for name in SEVERITIES}
    for document, _directory, expectation in corpus_documents(corpus):
        expected = read_expectation(expectation)
        remaining = {rule: count for rule, (_severity, count) in expected.items()}
        severities = {rule: severity for rule, (severity, _count) in expected.items()}
        for rule, severity in per_document.get(document, []):
            if rule in lints:
                continue
            # A report matches an expectation when the rule *and* the severity agree; a report of
            # a listed rule under another severity is a mismatch, and the expectation stays
            # un-decremented for the missed side below.
            if rule in severities and severities[rule] == severity:
                # A report *beyond* what the expectation lists is dropped once the expectation is
                # exhausted (the harness prints it and the dump records it); it is a mismatch only
                # when no expectation lists the rule at all.
                if remaining[rule] > 0:
                    remaining[rule] -= 1
                continue
            if (rule, document) in reported_cover:
                continue
            buckets[severity_name(severity)].append(
                f'Test {document}: Found unexpected issue {rule} (severity "{severity}").'
            )
        for rule, (severity, _count) in expected.items():
            if remaining.get(rule, 0) <= 0 or rule in lints:
                continue
            if (rule, document) in missed_cover:
                continue
            buckets[severity_name(severity)].append(
                f'Test {document}: Missed issue {rule} (severity "{severity}").'
            )
    return buckets


def severity_name(severity: str) -> str:
    """The report-file name (`error`/`warning`/`info`) of a dump severity word."""
    return {value: key for key, value in SEVERITY_OF_REPORT.items()}[severity]


# --- the harness run ---------------------------------------------------------------------------


def run_harness() -> dict[str, str]:
    """Run the corpus harness exactly as the whole-corpus gate does, and return its five reports.

    The example exits non-zero by design when it finds mismatches (and `cargo run` also exits 101
    when the build breaks), so the contract is the example's `Report written.` marker, printed
    once the report files are written and before its own asserts fire. The report files the run
    writes into the crate root are restored (or removed, when they did not exist) on exit.

    # Panics
    Exits the process when the corpus is absent, when the build or the run broke, or when the
    example did not write all five reports.
    """
    if not os.path.isdir(CORPUS):
        print(f"SKIP: the SBML syntactic test suite is not unpacked in {CORPUS}")
        print("      (download a release from https://github.com/sbmlteam/sbml-test-suite/releases")
        print("       and extract its syntactic subset there); nothing to check.")
        raise SystemExit(0)
    cargo = shutil.which("cargo")
    if cargo is None and os.path.exists(os.path.expanduser("~/.cargo/bin/cargo")):
        os.environ["PATH"] = os.path.expanduser("~/.cargo/bin") + os.pathsep + os.environ["PATH"]
        cargo = shutil.which("cargo")
    if cargo is None:
        raise SystemExit("FAIL: cargo is not on PATH")

    paths = {name: os.path.join(ROOT, f"test_suite_{name}.txt") for name in REPORTS}
    saved = {name: path for name, path in paths.items() if os.path.exists(path)}
    backups = {name: path + ".corpus.py.bak" for name, path in saved.items()}

    def restore() -> None:
        for name, path in paths.items():
            if os.path.exists(path):
                os.remove(path)
        for name, backup in backups.items():
            os.replace(backup, saved[name])

    for name, path in saved.items():
        os.replace(path, backups[name])
    try:
        print(
            "$ cargo run --release --example test_suite_syntactic -- "
            "--dump-issues --check-roundtrip   # no rule filter"
        )
        completed = subprocess.run(
            [cargo, "run", "--release", "--example", "test_suite_syntactic", "--",
             "--dump-issues", "--check-roundtrip"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        output = completed.stdout + completed.stderr
        lines = output.splitlines()
        # The `Found:` block of the example (the mismatch counts) is printed the way the old
        # shell gate printed it: the line itself and the four that follow it.
        for index, line in enumerate(lines):
            if line.startswith("Found:"):
                for block in lines[index : index + 5]:
                    print(block)
                break
        if "Report written." not in output:
            print()
            print(
                "FAIL: the test-suite example did not complete (no 'Report written.' in its "
                f"output; exit status {completed.returncode})."
            )
            print("      The report files were not compared. Last lines of the run:")
            for line in lines[-20:]:
                print(f"      {line}")
            raise SystemExit(1)
        if completed.returncode not in (0, 101):
            print(f"FAIL: the test-suite example exited with unexpected status {completed.returncode}")
            raise SystemExit(1)
        reports: dict[str, str] = {}
        for name, path in paths.items():
            if not os.path.exists(path):
                print(f"FAIL: the example reported completion but did not write {path}")
                raise SystemExit(1)
            with open(path, encoding="utf-8") as source:
                reports[name] = source.read()
        return reports
    finally:
        restore()


def report_lines(reports: dict[str, str], name: str) -> list[str]:
    """The non-empty lines of one report of a harness run."""
    return [line for line in reports[name].splitlines() if line.strip()]


def snapshot_of(reports: dict[str, str], name: str) -> str:
    """The sorted, count-prefixed snapshot of one report of a harness run."""
    return render_snapshot(report_lines(reports, name))


# --- the census -------------------------------------------------------------------------------


def census_events_from_reports(reports: dict[str, str]):
    """`(severity, document, kind, rule)` events of a harness run's three mismatch reports."""
    events = []
    for name in SEVERITIES:
        for document, kind, rule in read_report_lines(name, reports):
            events.append((name, document, kind, rule))
    return events


def read_report_lines(name: str, reports: dict[str, str]):
    """Parse one in-memory report with the shared mismatch grammar of `corpus_lib`."""
    events = []
    for raw in reports[name].splitlines():
        if not raw.strip():
            continue
        match = MISMATCH.match(raw)
        if match is None:
            raise SystemExit(f"unparsable report line in test_suite_{name}.txt: {raw}")
        events.append(
            (match.group("doc"), match.group("kind") or "Missed", match.group("rule"))
        )
    return events


def census_events_from_dump(dump: collections.Counter, corpus: str):
    """The same events, recomputed from an issue dump (what `census --from-baseline` does)."""
    buckets = mismatches_from_dump(dump, corpus)
    events = []
    for name in SEVERITIES:
        for raw in buckets[name]:
            match = MISMATCH.match(raw)
            assert match is not None, raw
            events.append(
                (name, match.group("doc"), match.group("kind") or "Missed", match.group("rule"))
            )
    return events


def print_census(events, by_rule: bool = False, by_provenance: bool = False) -> None:
    """The pinned metric of the corpus: mismatch documents and events, partitioned.

    An **event** is one reported mismatch line, counted with multiplicity; a **document** is one
    `directory/file` name, counted once however many events it contributes. The partition by rule
    family is the numeric heuristic of `syntactic/README.md`; the partition by specification
    provenance (`--by-provenance`) reads `spec-coverage/rules.csv` and is the scope claim.
    """
    documents_per_kind: dict[tuple[str, str], set[str]] = collections.defaultdict(set)
    events_per_kind: collections.Counter = collections.Counter()
    events_per_family: collections.Counter = collections.Counter()
    events_per_family_severity: dict[tuple[str, str], int] = collections.defaultdict(int)
    docs_per_family: dict[str, set[str]] = collections.defaultdict(set)
    events_per_rule: collections.Counter = collections.Counter()
    docs_per_rule: dict[str, set[str]] = collections.defaultdict(set)
    severity_per_rule: dict[str, collections.Counter] = collections.defaultdict(collections.Counter)
    events_per_rule_half: dict[str, collections.Counter] = collections.defaultdict(
        collections.Counter
    )
    for name, document, kind, rule in events:
        events_per_kind[(name, kind)] += 1
        events_per_rule[rule] += 1
        severity_per_rule[rule][name] += 1
        events_per_rule_half[rule][half_of(document)] += 1
        events_per_family[family_of(rule)] += 1
        events_per_family_severity[(family_of(rule), name)] += 1
        documents_per_kind[(name, kind)].add(document)
        docs_per_family[family_of(rule)].add(document)
        docs_per_rule[rule].add(document)

    print("## Documents with a mismatch, and events, per severity and direction")
    print(f"{'severity':<9} {'direction':<17} {'documents':>10} {'events':>8}")
    total_documents: set[str] = set()
    total_events = 0
    for name in SEVERITIES:
        for kind in ("Missed", "Found unexpected"):
            docs = documents_per_kind.get((name, kind), set())
            count = events_per_kind.get((name, kind), 0)
            total_documents |= docs
            total_events += count
            print(f"{name:<9} {kind:<17} {len(docs):>10} {count:>8}")
    print(f"{'total':<9} {'':<17} {len(total_documents):>10} {total_events:>8}")
    side = {
        name: documents_per_kind.get((name, "Missed"), set())
        | documents_per_kind.get((name, "Found unexpected"), set())
        for name in SEVERITIES
    }
    print()
    print(
        f"union of documents: {len(total_documents)} "
        f"(error side {len(side['error'])}, warning side {len(side['warning'])}, "
        f"both {len(side['error'] & side['warning'])})"
    )
    # The pinned numbers a report quotes exclude the `info` report (its events are the
    # library-adjacent diagnostics the suite marks `Informational`); printing both keeps the two
    # from looking like a disagreement.
    info_events = sum(count for (name, _kind), count in events_per_kind.items() if name == "info")
    print(
        f"convention: error + warning only = {total_events - info_events} events over "
        f"{len(total_documents - side['info'])} documents (this is the number the reports call "
        f"the census); including the {info_events} informational events over "
        f"{len(side['info'])} documents it is {total_events} over {len(total_documents)}."
    )

    print()
    print("## Partition by rule family (the *numeric* heuristic of `syntactic/README.md`)")
    print(
        f"{'family':<18} {'documents':>10} {'events':>8} {'error':>7} {'warning':>8}  "
        f"provenance of a sample rule"
    )
    for family, count in sorted(events_per_family.items(), key=lambda item: -item[1]):
        sample = next((rule for rule in events_per_rule if family_of(rule) == family), "?")
        print(
            f"{family:<18} {len(docs_per_family[family]):>10} {count:>8} "
            f"{events_per_family_severity[(family, 'error')]:>7} "
            f"{events_per_family_severity[(family, 'warning')]:>8}  {scope_label(sample)}"
        )

    if by_provenance:
        print_provenance(events, events_per_rule, severity_per_rule, events_per_rule_half,
                         docs_per_rule, events_per_family)

    if by_rule:
        print()
        print("## Per rule (events, documents, numeric family, provenance scope)")
        for rule, count in events_per_rule.most_common():
            print(
                f"{rule:<12} {count:>6} {len(docs_per_rule[rule]):>6}  {family_of(rule):<18} "
                f"{scope_label(rule)}"
            )


def print_provenance(events, events_per_rule, severity_per_rule, events_per_rule_half,
                     docs_per_rule, events_per_family) -> None:
    """The provenance partition of the census: which specification owns how much of the work."""
    kind_of = {rule: provenance_of(rule)[0] for rule in events_per_rule}
    if not any(kind == "spec" for kind in kind_of.values()):
        print()
        print("## Partition by specification provenance")
        print(
            "unavailable: spec-coverage/rules.csv is absent, so no rule id can be attributed to a "
            "specification and the provenance partition would be a guess."
        )
        return

    labels = {
        "spec": "spec-defined (in scope)",
        "no-owning-specification": "no owning specification (out of scope)",
        "lint": "library lint (this unit)",
    }
    print()
    print("## Partition by specification provenance (the scope claim)")
    print(f"{'class':<40} {'documents':>10} {'events':>8} {'error':>7} {'warning':>8} {'info':>6}")
    order = ["spec", "no-owning-specification", "lint"]
    totals: collections.Counter = collections.Counter()
    total_docs: set[str] = set()
    for kind in order:
        rules = [rule for rule in events_per_rule if kind_of[rule] == kind]
        count = sum(events_per_rule[rule] for rule in rules)
        documents = set().union(*(docs_per_rule[rule] for rule in rules)) if rules else set()
        severity: collections.Counter = collections.Counter()
        for rule in rules:
            severity.update(severity_per_rule[rule])
        totals.update({kind: count})
        total_docs |= documents
        print(
            f"{labels[kind]:<40} {len(documents):>10} {count:>8} {severity['error']:>7} "
            f"{severity['warning']:>8} {severity['info']:>6}"
        )
    print(
        f"{'total':<40} {len(total_docs):>10} "
        f"{sum(totals.values()):>8} {'':>7} {'':>8} {'':>6}"
    )
    informational = sum(severity_per_rule[rule]["info"] for rule in events_per_rule)
    print(
        f"convention: excluding the {informational} informational events, the spec-defined class "
        f"holds {totals['spec'] - informational} events and the out-of-scope class holds "
        f"{totals['no-owning-specification']} - the pair the reports quote as "
        f"{totals['spec'] - informational}/{totals['no-owning-specification']}."
    )

    print()
    print("## Per-package split of the spec-defined events (the in-scope part)")
    print(
        "# `events` is every event of the package, the informational ones included, so a row whose "
        "`error + warning + info` does not reach `events` is a defect of this table; the `l3v1` and "
        "`l3v2` columns are the same events split by corpus half and therefore sum to `events`."
    )
    print(
        f"{'specification':<16} {'ids seen':>9} {'documents':>10} {'events':>8} "
        f"{'error':>7} {'warning':>8} {'info':>6} {'l3v1':>6} {'l3v2':>6}"
    )
    packages: dict[str, list[str]] = collections.defaultdict(list)
    for rule in events_per_rule:
        if kind_of[rule] != "spec":
            continue
        packages["+".join(provenance_of(rule)[1])].append(rule)
    for package, rules in sorted(
        packages.items(), key=lambda item: -sum(events_per_rule[r] for r in item[1])
    ):
        count = sum(events_per_rule[r] for r in rules)
        documents = set().union(*(docs_per_rule[r] for r in rules))
        severity: collections.Counter = collections.Counter()
        halves: collections.Counter = collections.Counter()
        for rule in rules:
            severity.update(severity_per_rule[rule])
            halves.update(events_per_rule_half[rule])
        print(
            f"{package:<16} {len(rules):>10} {len(documents):>10} {count:>8} "
            f"{severity['error']:>7} {severity['warning']:>8} {severity['info']:>6} "
            f"{halves['l3v1']:>6} {halves['l3v2']:>6}"
        )

    print()
    print("## The disagreement between provenance and the numeric prefix")
    print("ids whose numeric family names an owner that no specification defines:")
    print(f"{'id':<14} {'numeric family':<18} {'events':>7} {'documents':>10}")
    disagreements = [
        rule for rule in events_per_rule if kind_of[rule] == "no-owning-specification"
    ]
    for rule in sorted(disagreements, key=lambda r: -events_per_rule[r]):
        print(f"{rule:<14} {family_of(rule):<18} {events_per_rule[rule]:>7} "
              f"{len(docs_per_rule[rule]):>10}")
    print(
        f"{'total':<14} {'':<18} {sum(events_per_rule[r] for r in disagreements):>7} "
        f"{len(set().union(*(docs_per_rule[r] for r in disagreements))):>10}"
    )

    converse = [
        rule
        for rule in events_per_rule
        if kind_of[rule] == "spec" and family_of(rule).startswith("libsbml-")
    ]
    print()
    print(
        f"converse check: {len(converse)} ids in the 8xxxx/9xxxx ranges are defined by a "
        f"specification (expected 0)."
    )
    print()
    print("## The same events, both ways (numeric family -> provenance class)")
    print(f"{'numeric family':<18} {'events':>8} {'spec':>8} {'no-owning':>10} {'lint':>6}")
    for family, count in sorted(events_per_family.items(), key=lambda item: -item[1]):
        by_class: collections.Counter = collections.Counter()
        for rule in events_per_rule:
            if family_of(rule) == family:
                by_class[kind_of[rule]] += events_per_rule[rule]
        print(
            f"{family:<18} {count:>8} {by_class['spec']:>8} "
            f"{by_class['no-owning-specification']:>10} {by_class['lint']:>6}"
        )


# --- the subcommands --------------------------------------------------------------------------


def cmd_check(_args) -> int:
    recorded_fingerprint_path = os.path.join(BASELINE, "fingerprint.txt")
    if not os.path.exists(recorded_fingerprint_path):
        print(f"FAIL: no recorded baseline in {BASELINE}.")
        print("      Record one with: python3 scripts/corpus.py record")
        return 1
    with open(recorded_fingerprint_path, encoding="utf-8") as source:
        recorded_fingerprint = source.read().strip()
    current_fingerprint = corpus_fingerprint()
    if recorded_fingerprint != current_fingerprint:
        print("FAIL: the corpus fingerprint differs from the recorded baseline.")
        print(f"      recorded: {recorded_fingerprint}")
        print(f"      current:  {current_fingerprint}")
        print("      The baseline is stale; re-record it with: python3 scripts/corpus.py record")
        return 1

    reports = run_harness()
    failed = False
    for name in RECORDED:
        baseline_path = os.path.join(BASELINE, f"test_suite_{name}.txt.sorted")
        if not os.path.exists(baseline_path):
            print(f"FAIL: the baseline does not record test_suite_{name}.txt.sorted")
            return 1
        with open(baseline_path, encoding="utf-8") as source:
            recorded = source.read()
        current = snapshot_of(reports, name)
        if recorded != current:
            print()
            print(f"FAIL: test_suite_{name}.txt differs from the recorded baseline:")
            for line in difflib.unified_diff(
                recorded.splitlines(), current.splitlines(),
                fromfile=f"baseline/test_suite_{name}.txt.sorted",
                tofile=f"run/test_suite_{name}.txt.sorted",
                lineterm="",
            ):
                print(line)
            failed = True

    # The mismatch census of the run, for information only: it is a function of the issue dump,
    # so it cannot differ from the baseline without the dump having differed above.
    print()
    print("# mismatch census of this run (information only; the recorded issue dump gates it)")
    print_census(census_events_from_reports(reports))

    print()
    if failed:
        print(f"A whole-corpus report changed. Corpus fingerprint: {current_fingerprint}")
        return 1
    print("Every whole-corpus report matches the recorded baseline.")
    print(f"  corpus: {current_fingerprint}")
    return 0


def cmd_record(_args) -> int:
    current_fingerprint = corpus_fingerprint()
    reports = run_harness()
    os.makedirs(BASELINE, exist_ok=True)
    for name in RECORDED:
        with open(os.path.join(BASELINE, f"test_suite_{name}.txt.sorted"), "w",
                  encoding="utf-8") as target:
            target.write(snapshot_of(reports, name))
    with open(os.path.join(BASELINE, "fingerprint.txt"), "w", encoding="utf-8") as target:
        target.write(current_fingerprint + "\n")
    print()
    print(f"Recorded a new baseline in {BASELINE}")
    print(f"  corpus:  {current_fingerprint}")
    print(f"  recorded on: {datetime.datetime.now(datetime.timezone.utc):%Y-%m-%dT%H:%M:%SZ}")
    return 0


def cmd_census(args) -> int:
    if args.from_baseline:
        dump_path = os.path.join(BASELINE, "test_suite_issues.txt.sorted")
        if not os.path.exists(dump_path):
            print(f"FAIL: no recorded issue dump in {BASELINE}")
            return 1
        if not os.path.isdir(args.corpus):
            print(f"FAIL: the corpus is not unpacked in {args.corpus}; --from-baseline needs its "
                  "expectation files")
            return 1
        print(f"# source: the recorded issue dump ({dump_path}), recomputed against {args.corpus}")
        events = census_events_from_dump(read_dump(dump_path), args.corpus)
    else:
        reports = run_harness()
        print("# source: a fresh run of the harness (no rule filter)")
        events = census_events_from_reports(reports)
    print("# an event is one mismatch line, counted with multiplicity; a document is counted once")
    print()
    print_census(events, by_rule=args.by_rule, by_provenance=args.by_provenance)
    return 0


def cmd_diff(args) -> int:
    """Attribute a change of the recorded snapshots to a rule and a kind of change.

    The two directories hold the recorded snapshots (`test_suite_{issues,roundtrip}.txt.sorted`) or
    the report files of two runs (`test_suite_{issues,roundtrip}.txt`); a pair of the two forms is
    accepted. Every moved line is labelled by its shape, and the mismatch census of each side is
    recomputed from its issue dump when the corpus is present - the census is no longer a recorded
    file, so the census movement of a diff is derived, exactly like `census --from-baseline`.
    """
    def load(directory: str, name: str) -> collections.Counter:
        sorted_path = os.path.join(directory, f"test_suite_{name}.txt.sorted")
        report_path = os.path.join(directory, f"test_suite_{name}.txt")
        path = sorted_path if os.path.exists(sorted_path) else report_path
        if not os.path.exists(path):
            return collections.Counter()
        if path.endswith(".sorted"):
            return read_snapshot(path)
        lines: collections.Counter = collections.Counter()
        with open(path, encoding="utf-8") as source:
            for raw in source:
                raw = raw.rstrip("\n")
                if raw.strip():
                    lines[raw] += 1
        return lines

    verdicts = dict(item.split("=", 1) for item in args.label)
    snapshots = {name: {side: load(directory, name) for side, directory in
                        (("before", args.before), ("after", args.after))}
                 for name in RECORDED}
    moved = 0
    shapes_per_rule: dict[str, collections.Counter] = collections.defaultdict(collections.Counter)
    lines_per_rule: dict[str, list[tuple[str, str, int, int]]] = collections.defaultdict(list)
    for name in RECORDED:
        before, after = snapshots[name]["before"], snapshots[name]["after"]
        lines = sorted(
            set(before) | set(after),
            key=lambda line: (before.get(line, 0) - after.get(line, 0), line),
        )
        moved_lines = [line for line in lines if before.get(line, 0) != after.get(line, 0)]
        if not moved_lines:
            continue
        print(f"== {name}: {len(moved_lines)} moved lines")
        for line in moved_lines:
            delta = after.get(line, 0) - before.get(line, 0)
            moved += 1
            if name == "issues":
                rule = line.split("|")[1] if "|" in line else line
                shape = "walk-only"
            else:
                rule = "roundtrip"
                shape = "roundtrip"
            direction = "added" if delta > 0 else "removed"
            label = f"{shape}-{direction}"
            shapes_per_rule[rule][label] += abs(delta)
            lines_per_rule[rule].append(
                (label, line, before.get(line, 0), after.get(line, 0))
            )
            if not args.quiet:
                print(f"   {label:<22} {before.get(line, 0):>3} -> {after.get(line, 0):>3}  {line}")

    # The expectation cross-check of the added dump lines: whether the document's own expectation
    # file lists the rule a newly reported issue carries.
    verdicts_per_line: list[tuple[str, str, str]] = []
    if not args.quiet and os.path.isdir(args.corpus):
        for rule, entries in lines_per_rule.items():
            for label, line, _before, _after in entries:
                if not label.startswith("walk-only-added"):
                    continue
                document, reported, _severity = line.split("|", 2)
                expectation = os.path.join(args.corpus, document.replace(".xml", ".txt"))
                expected = parse_expectation(expectation)
                if expected is None:
                    verdict = "no expectation file"
                else:
                    verdict = "lists the rule" if rule in expected else "does not list the rule"
                verdicts_per_line.append((document, reported, verdict))
    if verdicts_per_line:
        print()
        print("## Expectation cross-check of the added dump lines")
        for document, rule, verdict in sorted(verdicts_per_line):
            print(f"   {verdict:<24} {document}|{rule}")
        counts = collections.Counter(verdict for _d, _r, verdict in verdicts_per_line)
        print("   -- " + ", ".join(f"{count} {verdict}" for verdict, count in sorted(counts.items())))

    print()
    print("## Moved lines per rule")
    print(f"{'rule':<12} {'family':<12} {'shapes':<52}  verdict")
    for rule in sorted(shapes_per_rule):
        shapes = ", ".join(
            f"{label} x{count}" for label, count in sorted(shapes_per_rule[rule].items())
        )
        print(f"{rule:<12} {family_of(rule):<12} {shapes:<52}  {verdicts.get(rule, '-')}")

    if verdicts:
        print()
        print("## Recorded verdicts")
        for rule, verdict in sorted(verdicts.items()):
            print(f"   {rule}: {verdict}")

    # The census movement: recomputed from each side's issue dump, which is what makes the
    # census a derived number rather than a recorded one.
    if os.path.isdir(args.corpus):
        print()
        print("## Metric movement (census, recomputed from each side's issue dump)")
        print(
            "   convention: the three severities are printed separately; the pinned census a "
            "report quotes is error + warning (the `info` report carries the informational "
            "diagnostics)."
        )
        per_side = {}
        for side in ("before", "after"):
            dump = snapshots["issues"][side]
            buckets = mismatches_from_dump(dump, args.corpus)
            per_side[side] = (
                {name: len(buckets[name]) for name in SEVERITIES},
                len({MISMATCH.match(line).group("doc") for name in SEVERITIES
                     for line in buckets[name]}),
            )
        for name in SEVERITIES:
            print(f"   {name}: {per_side['before'][0][name]} -> {per_side['after'][0][name]} events")
        (before_events, before_total) = per_side["before"]
        (after_events, after_total) = per_side["after"]
        print(
            f"   census (error + warning): "
            f"{before_events['error'] + before_events['warning']} -> "
            f"{after_events['error'] + after_events['warning']} events, "
            f"{before_total} -> {after_total} documents"
        )
    else:
        print()
        print(f"## Metric movement: skipped (the corpus is not unpacked in {args.corpus})")

    if moved and args.check:
        raise SystemExit(f"FAIL: {moved} snapshot lines moved")
    return 0


def cmd_duplicates(args) -> int:
    """The duplicated-report diagnostic: `(document, rule)` pairs reported more often than expected.

    The census compares a document's reported rule ids against the ids its `.txt` file lists as a
    *set*, so a rule reported twice for one document moves no census number. This reads the
    multiplicity out of an issue dump and lists every pair whose reported count exceeds the
    expected count. It is a diagnostic, not a gate: a new duplicate changes the count-prefixed
    issue dump and therefore fails `corpus.py check` on its own.
    """
    issue = re.compile(r"^\s*(?:(?P<count>\d+)\s+)?(?P<document>[^|]+)\|(?P<rule>[^|]+)\|")
    dump_path = next(
        (
            os.path.join(args.dir, name)
            for name in ("test_suite_issues.txt.sorted", "test_suite_issues.txt")
            if os.path.exists(os.path.join(args.dir, name))
        ),
        None,
    )
    if dump_path is None:
        print(f"No issue dump in {args.dir}: nothing to check.")
        return 0
    if not os.path.isdir(args.corpus):
        print(f"No corpus at {args.corpus}: nothing to check.")
        return 0

    reported: collections.Counter = collections.Counter()
    with open(dump_path, encoding="utf-8", errors="replace") as source:
        for line in source:
            match = issue.match(line)
            if match is not None:
                reported[(match.group("document"), match.group("rule"))] += int(
                    match.group("count") or 1
                )
    expected: collections.Counter = collections.Counter()
    documents = set()
    for document, _directory, path in corpus_documents(args.corpus):
        documents.add(document)
        counts = parse_expectation(path)
        if counts is None:
            continue
        for rule, count in counts.items():
            expected[(document, rule)] += count

    # Only a specification rule can be *duplicated* in the sense this tool is about: the library's
    # own diagnostics are never expected by the corpus, so every one of them "exceeds" its
    # expectation by construction and they are counted rather than listed.
    duplicates = sorted(
        (
            (document, rule, count, expected[document, rule])
            for (document, rule), count in reported.items()
            if count > expected[document, rule]
            and expected[document, rule] > 0
            and has_spec_provenance(rule)
        ),
        key=lambda it: (-(it[2] - it[3]), it[0], it[1]),
    )
    lint_rules = sorted(
        {
            rule
            for (_document, rule), count in reported.items()
            if expected[_document, rule] == 0 and count > 0 and not has_spec_provenance(rule)
        }
    )
    lints = sum(
        1
        for (_document, rule), count in reported.items()
        if expected[_document, rule] == 0 and count > 0 and not has_spec_provenance(rule)
    )
    unknown = sorted({document for (document, _rule) in reported if document not in documents})
    print(f"# source: {dump_path}")
    print(
        f"## Duplicated reports: {len(duplicates)} (document, rule) pair(s) over "
        f"{len({document for document, _rule, _c, _e in duplicates})} document(s)"
    )
    print(
        "# A rule the document *does* expect and the library reports more than once. The corpus is"
        " compared per (document, rule) *set*, so this class moves no census number at all - which"
        " is why it needs this diagnostic rather than the metric."
    )
    for document, rule, count, expected_count in duplicates:
        print(f"{count:>4} reported, {expected_count:>3} expected  {rule:<14} {document}")
    named = ", ".join(f"`{rule}`" for rule in lint_rules)
    print(
        f"## Library lints: {lints} (document, rule) pair(s), which no expectation can cover"
        f" ({named})"
    )
    if unknown:
        print(
            f"## {len(unknown)} document(s) of the dump are not in the corpus: "
            f"{', '.join(unknown[:3])}{' ...' if len(unknown) > 3 else ''}"
        )
    return 0


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    subparsers = parser.add_subparsers(dest="command", required=True)

    check = subparsers.add_parser("check", help="compare a fresh run with the recorded baseline")
    check.set_defaults(func=cmd_check)

    record = subparsers.add_parser("record", help="(re)record the baseline from the current corpus")
    record.set_defaults(func=cmd_record)

    census = subparsers.add_parser("census", help="the mismatch census of a fresh run")
    census.add_argument(
        "--from-baseline",
        action="store_true",
        help="recompute the census from the recorded issue dump and the expectation files, "
        "without a harness run",
    )
    census.add_argument("--by-rule", action="store_true", help="also print the per-rule table")
    census.add_argument(
        "--by-provenance",
        action="store_true",
        help="also print the provenance partition, its per-package split and the disagreement "
        "with the numeric prefix heuristic",
    )
    census.add_argument(
        "--corpus", default=CORPUS, metavar="DIR",
        help="the unpacked syntactic test suite (default: ./syntactic)",
    )
    census.set_defaults(func=cmd_census)

    diff = subparsers.add_parser(
        "diff", help="attribute a moved snapshot line to a rule and a kind of change"
    )
    diff.add_argument("before")
    diff.add_argument("after")
    diff.add_argument(
        "--label", action="append", default=[], metavar="RULE=LABEL",
        help="record the verdict for a rule id (repeatable)",
    )
    diff.add_argument(
        "--check", action="store_true", help="exit with status 1 when any snapshot line moved"
    )
    diff.add_argument(
        "--quiet", action="store_true", help="print only the summary tables, not every moved line"
    )
    diff.add_argument(
        "--corpus", default=CORPUS, metavar="DIR",
        help="the unpacked syntactic test suite, for the expectation cross-check and the census "
        "recomputation (default: ./syntactic); both are skipped when the directory is absent",
    )
    diff.set_defaults(func=cmd_diff)

    duplicates = subparsers.add_parser(
        "duplicates", help="the duplicated-report diagnostic (not a gate)"
    )
    duplicates.add_argument(
        "--dir", default=".", metavar="DIR",
        help="directory holding the issue dump (default: the crate root)",
    )
    duplicates.add_argument(
        "--corpus", default=CORPUS, metavar="DIR",
        help="the corpus directory the dump's documents come from (default: ./syntactic)",
    )
    duplicates.set_defaults(func=cmd_duplicates)

    return parser.parse_args()


def main() -> int:
    args = parse_args()
    return args.func(args)


if __name__ == "__main__":
    raise SystemExit(main())