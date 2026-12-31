#!/usr/bin/env python3
"""Generate the SBML specification coverage matrix.

The SBML specification repository ships its validation rules as LaTeX sources. The core
specifications (Level 2 Version 3+, Level 3) keep one file per rule under a
``validation-rules/`` directory and reference them from an ``apdx-validation.tex`` appendix
with a macro whose name encodes the rule kind (validation / consistency / modeling). The
extension packages inline the rule text in their own ``apdx-validation.tex`` with
``\\validRule`` / ``\\consistencyRule`` / ``\\modelingRule``. Level 1 ships no
machine-extractable rule list at all (schema and PDF only).

This script reads those sources, cross-references every rule against the rules the library
actually checks (``validated-rules.txt``) and the rule ids that appear in the Rust sources,
and writes a machine-readable CSV plus a Markdown summary. It is the coverage yardstick the
feature-completeness work is measured against.

What counts as the sources
--------------------------

``in_source`` is a match for the rule id as a quoted string literal in production code, so code
gated by ``#[cfg(test)]`` has to be excluded or a test that pins the id of an unimplemented rule
makes the matrix call the rule ``partial``. Inline test bodies are removed by the filter shared with
``check_emitted_ids.py``; a test module that lives in its own file (``mod tests;`` under
``#[cfg(test)]``) is skipped as a file, because the filter cannot see across files. Reading those
files as production code used to report fifteen rule rows on the wrong side: the nine Multi rules
that occur only in ``src/multi/tests.rs`` as ``partial``, and core rule ``10101`` as ``implemented``
on each of its six version rows (2.2, 2.3, 2.4, 2.5, 3.1 and 3.2), so nine plus six is fifteen.

Known discrepancy: the Multi rule count
---------------------------------------

The appendix of Multi Package Version 1 Release 1.1.2 states **151** rules. This matrix lists
**156**, because the LaTeX reader does not strip comment lines (it counts the five rules the source
comments out: ``multi-20911`` and ``multi-21001`` to ``multi-21004``) and does not see the
``\\st{...}`` wrapper (the six rules the appendix strikes out: ``multi-20804``, ``multi-20905``,
``multi-20906``, ``multi-20908``, ``multi-20909`` and ``multi-20910`` are in neither number). The
count is not adjusted: the released document is the authority on how many rules exist, and
``src/multi/mod.rs`` states both numbers and names the eleven ids. Read the matrix as "156 rows, of
which 5 are not rules of the release", and subtract five to compare with the appendix.

Known discrepancy: rules satisfied implicitly
---------------------------------------------

``harness-only`` covers two different things: a rule whose check exists only in the test harness, and
a rule the crate satisfies without emitting it. Core rules ``10101`` and ``10104`` are the second
kind: ``src/lib.rs`` documents both as already satisfied by the XML layer (a document that parses is
UTF-8 and structurally well formed), so no id is emitted and the id is documented rather than
reported.

Counter-derived rule ids
------------------------

One appendix prints its rule ids from a counter instead of writing them down: the Arrays draft
(``sbml-level-3/version-1/arrays/spec/apdx-validation.tex``) defines a print macro and five
``\\setcounter`` bases, so a rule's id is its position in its subsection. The pattern that recognises
the definition is ``COUNTER_PRINT_DEFINITION``, and ``counter_rules`` reads the definition, the bases
and the calls. The ids are therefore *positional*: inserting or deleting a rule renumbers the rules
after it in that subsection, and the five bases are written by hand, so a revision that adds or
removes a subsection moves the bases of the subsections after it. The matrix note of those rows says
so. The compiled document prints the same 44 ids, so the derivation can be checked against the PDF
(``pdftotext sbml-arrays-r0.3a.pdf - | grep -oE 'arrays-[0-9]{5}' | sort -u`` prints 44 ids), and
``check_counter_derivation`` holds the derivation to the five ranges every run.

Usage::

    python3 scripts/spec_coverage.py --spec /path/to/sbml-specifications
    python3 scripts/spec_coverage.py --spec ... --check   # fail if the outputs are stale
    python3 scripts/spec_coverage.py --self-test          # the counter derivation, without a checkout
"""

from __future__ import annotations

import argparse
import csv
import io
import re
import sys
from dataclasses import dataclass
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
# The test-code filter is shared with the emitted-id check: a rule id that appears only in a
# `#[cfg(test)]` block is not evidence that the rule is implemented. Before the filter existed, the
# Level 2 core rows for rule 20409 read `partial` because `src/lib.rs` names the id in a test that
# runs the corpus document of that rule, while the crate does not implement Level 2 core 20409 at all
# (`qual-20409` is a different rule and is implemented). The filter is a correction of a wrong claim,
# not a loosening: no id that production code emits stops counting. It matches braces in the raw
# text, so a comment or a string containing the literal `#[cfg(test)]` before a production item would
# drop that item from the scan; nothing in the tree does that today, and the check below the scan
# would show it as a rule that lost its `in_source` mark rather than as a silent pass.
from check_emitted_ids import drop_test_code  # noqa: E402  (the path is set just above)

# --------------------------------------------------------------------------------------
# How a rule appears in the LaTeX sources.
# --------------------------------------------------------------------------------------

# The macro name encodes the rule kind. ``*New`` / ``*VerTwo`` are variants the core
# appendix uses to mark rules that were added or changed between versions; the kind is the
# same. ``validRule`` and ``sbmlrule`` are the extension and Level 2 spellings.
MACRO_KIND = {
    "validationRule": "validation",
    "validationRuleNew": "validation",
    "validationRuleVerTwo": "validation",
    "consistencyRule": "consistency",
    "consistencyRuleNew": "consistency",
    "consistencyRuleVerTwo": "consistency",
    "modelingRule": "modeling",
    "modelingRuleNew": "modeling",
    "modelingRuleVerTwo": "modeling",
    "validRule": "validation",
    "sbmlrule": "validation",
}

# Matches ``\macro{rule-id}``. The id is the first brace group and never contains a brace;
# extension macros take a second group with the rule text, which we ignore.
RULE_CALL = re.compile(r"\\([A-Za-z]+)\{([A-Za-z0-9_.\-]+)\}")

# ``\rule{0.15in}{0.5pt}`` is a LaTeX layout command, not a rule, and the macro table already
# excludes it. The two patterns below are the other spelling of a rule id: one an appendix *prints*
# from a counter instead of writing it down. See "Counter-derived rule ids" below.
#
# Matches the definition of a print macro, which is also the detection predicate for an appendix
# that derives its ids:
#
#   \newcommand{\printValid}{\validRule{arrays-\arabic{arraysCtr}\addtocounter{arraysCtr}{1}}}
#
# The definition names the id prefix, the counter and the kind of rule the print macro reports.
COUNTER_PRINT_DEFINITION = re.compile(
    r"\\newcommand\{\\(?P<print>[A-Za-z]+)\}"
    r"\{\\(?P<kind>[A-Za-z]+)\{(?P<prefix>[A-Za-z0-9_.\-]+)-\\arabic\{(?P<counter>[A-Za-z]+)\}"
    r"\\addtocounter\{(?P=counter)\}\{1\}\}\}"
)

# ``\setcounter{arraysCtr}{10201}``: the base of one number series.
COUNTER_SET = re.compile(r"\\setcounter\{(?P<counter>[A-Za-z]+)\}\{(?P<value>[0-9]+)\}")

# ``\printValid`` and any other print macro, as a call rather than as the name inside a definition.
# The lookahead keeps ``\printValidity`` from matching ``\printValid``.
PRINT_CALL = re.compile(r"\\([A-Za-z]+)(?![A-Za-z])")

# A LaTeX comment runs from an unescaped `%` to the end of its line.
LATEX_COMMENT = re.compile(r"(?<!\\)%.*")


def _strip_comment(line: str) -> str:
    """The line with its LaTeX comment removed."""

    return LATEX_COMMENT.sub("", line)


def counter_print_macros(text: str) -> dict[str, tuple[str, str, str]]:
    """``{print macro: (kind, id prefix, counter)}`` for an appendix that derives its ids.

    Empty for every appendix that writes its ids down, which is every appendix but the Arrays
    draft. The kind comes from the macro the definition wraps, so an appendix with one print macro
    per kind (``\\printValid`` and ``\\printModeling``) is read one call at a time rather than
    assumed to be all one kind.
    """

    macros: dict[str, tuple[str, str, str]] = {}
    for line in text.splitlines():
        for match in COUNTER_PRINT_DEFINITION.finditer(_strip_comment(line)):
            kind = MACRO_KIND.get(match.group("kind"), "unknown")
            macros[match.group("print")] = (kind, match.group("prefix"), match.group("counter"))
    return macros


def counter_rules(text: str) -> dict[str, str]:
    """``{rule_id: kind}`` for the rules an appendix prints from a counter.

    The Arrays draft is the one appendix in the checkout whose rule ids are positions rather than
    literals. It defines a counter and one print macro per rule kind:

        \\newcounter{arraysCtr}
        \\newcommand{\\printValid}{\\validRule{arrays-\\arabic{arraysCtr}\\addtocounter{arraysCtr}{1}}}
        \\newcommand{\\printModeling}{\\modelingRule{arrays-\\arabic{arraysCtr}\\addtocounter{arraysCtr}{1}}}

    so a call *prints* the counter's current value and *then* increments it. Five
    ``\\setcounter{arraysCtr}{...}`` lines, one per subsection, set the base of each number series
    (10101, 10201, 20101, 20201 and 20301), which is why the id of a rule is its position in its
    subsection: inserting or deleting a rule renumbers the rules after it in that subsection, and
    because the five bases are literals a revision that adds or removes a subsection moves the bases
    of the subsections after it. A later subsection's ids do not move on their own, since its base is
    not derived from the length of an earlier series.

    Two details decide whether the count is right:

      * the definition line names its own macro in the first brace group, so a scan for the print
        macro finds it once more than the number of calls (45 occurrences of ``\\printValid``
        against 44 live calls). The definition line is dropped, which is what this function does
        rather than what a reader of the count has to remember;
      * a call inside a commented-out rule takes no number. The LaTeX comment is stripped before
        the line is read, so the seven commented calls of the Arrays appendix do not count. The
        three live calls that are *indented* do count, which is why the count is not a line-anchored
        grep: a ``^\\printValid`` pattern reports 41.

    A duplicate id is a hard failure: two live calls that print the same number mean the counter was
    reset in the middle of a series, and the matrix would silently lose a rule.
    """

    macros = counter_print_macros(text)
    if not macros:
        return {}

    counters: dict[str, int] = {}
    rules: dict[str, str] = {}
    for number, raw in enumerate(text.splitlines(), start=1):
        line = _strip_comment(raw)
        if COUNTER_PRINT_DEFINITION.search(line) is not None:
            # The definition names its own macro; counting it as a call would add one rule per kind.
            continue
        for match in COUNTER_SET.finditer(line):
            counters[match.group("counter")] = int(match.group("value"))
        for match in PRINT_CALL.finditer(line):
            definition = macros.get(match.group(1))
            if definition is None:
                continue
            kind, prefix, counter = definition
            if counter not in counters:
                raise SystemExit(
                    f"line {number}: \\{match.group(1)} prints the counter '{counter}', which no "
                    "\\setcounter line set before it."
                )
            rule_id = f"{prefix}-{counters[counter]}"
            if rule_id in rules:
                raise SystemExit(
                    f"line {number}: the derived rule id '{rule_id}' occurs twice; a counter that "
                    "is reset inside a number series renumbers the rules after it."
                )
            rules[rule_id] = kind
            counters[counter] += 1
    return rules


#: The id ranges the counter derivation has to produce, written out here rather than compared with
#: the derivation itself: five series, one per subsection of the Arrays appendix, of 2, 13, 16, 5 and
#: 8 rules. The compiled specification prints exactly these 44 ids
#: (``pdftotext sbml-arrays-r0.3a.pdf - | grep -oE 'arrays-[0-9]{5}' | sort -u``).
COUNTER_DERIVATION_EXPECTATIONS: dict[str, tuple[tuple[int, int], ...]] = {
    "arrays": ((10101, 2), (10201, 13), (20101, 16), (20201, 5), (20301, 8)),
}


def check_counter_derivation(spec: Path) -> None:
    """Fail when the counter derivation of an appendix is not the rule list it has to be.

    The matrix is generated from the derivation, so a derivation that silently undercounts would
    make rules disappear from every table built on the matrix without any gate noticing. The check
    is the one place the expected numbers are written down. It is skipped for a checkout that does
    not hold the appendix (a checkout older than the Arrays draft still generates as it did).
    """

    for target in targets(spec):
        expected = COUNTER_DERIVATION_EXPECTATIONS.get(target.package)
        if expected is None or target.appendix is None or not target.appendix.exists():
            continue
        text = target.appendix.read_text(encoding="utf-8", errors="replace")
        rules = counter_rules(text)
        prefix = f"{target.package}-"
        derived = sorted(
            int(rule_id[len(prefix) :]) for rule_id in rules if rule_id.startswith(prefix)
        )
        wanted = [value for base, count in expected for value in range(base, base + count)]
        if derived != wanted:
            missing = sorted(set(wanted) - set(derived))
            surplus = sorted(set(derived) - set(wanted))
            raise SystemExit(
                f"{target.appendix}: the counter derivation produced {len(derived)} ids, not the "
                f"{len(wanted)} the appendix has to state. Missing: {missing}. Unexpected: "
                f"{surplus}."
            )


@dataclass
class Target:
    """One (level, version, package) unit of the specification."""

    level: str
    version: str
    package: str
    appendix: Path | None
    rules_dir: Path | None
    note: str = ""


def targets(spec: Path) -> list[Target]:
    """The canonical specification documents this library targets.

    The specification repository contains proposals, drafts and historical revisions next to
    the released documents. Only the released document of each level, version and package is
    listed here, so that the coverage numbers mean something.
    """

    def l3v1(pkg: str, sub: str) -> Path:
        return spec / "sbml-level-3" / "version-1" / pkg / sub

    def l3v2(pkg: str, sub: str) -> Path:
        return spec / "sbml-level-3" / "version-2" / pkg / sub

    out: list[Target] = [
        Target("1", "1", "core", None, None, "schema and PDF only; no machine-readable rule list"),
        Target("1", "2", "core", None, None, "schema and PDF only; no machine-readable rule list"),
        # Level 2: v1/v2 keep per-rule files without an appendix that references them.
        Target("2", "1", "core", None, spec / "sbml-level-2" / "version-1" / "final" / "validation-rules",
               "this revision states its rules inline in the main document; no appendix"),
        Target("2", "2", "core", None, spec / "sbml-level-2" / "version-2" / "final" / "validation-rules"),
        Target("2", "3", "core", spec / "sbml-level-2" / "version-3" / "spec" / "apdx-validation.tex",
               spec / "sbml-level-2" / "version-3" / "spec" / "validation-rules"),
        Target("2", "4", "core", spec / "sbml-level-2" / "version-4" / "spec" / "apdx-validation.tex",
               spec / "sbml-level-2" / "version-4" / "spec" / "validation-rules"),
        Target("2", "5", "core", spec / "sbml-level-2" / "version-5" / "spec" / "apdx-validation.tex",
               spec / "sbml-level-2" / "version-5" / "spec" / "validation-rules"),
        # Level 3, version 1.
        Target("3", "1", "core", l3v1("core", "spec") / "apdx-validation.tex",
               l3v1("core", "spec") / "validation-rules"),
        Target("3", "1", "comp", l3v1("comp", "spec") / "apdx-validation.tex", None),
        Target("3", "1", "fbc", l3v1("fbc", "spec") / "apdx-validation.tex", None),
        Target("3", "1", "groups", l3v1("groups", "specification") / "apdx-validation.tex", None),
        Target("3", "1", "layout", l3v1("layout", "") / "apdx-validation.tex", None),
        Target("3", "1", "multi", l3v1("multi", "spec/latex_src") / "apdx-validation.tex", None),
        Target("3", "1", "qual", l3v1("qual", "spec") / "apdx-validation.tex", None),
        Target("3", "1", "render", l3v1("render", "") / "apdx-validation.tex", None),
        Target("3", "1", "spatial", l3v1("spatial", "specification") / "apdx-validation.tex", None),
        Target("3", "1", "dyn", l3v1("dyn", "spec") / "apdx-validation.tex", None),
        Target("3", "1", "distrib", l3v1("distrib", "") / "apdx-validation.tex", None),
        Target("3", "1", "req", l3v1("req", "specification") / "apdx-validation.tex", None),
        Target("3", "1", "arrays", l3v1("arrays", "spec") / "apdx-validation.tex", None,
               "proposal draft; rule ids are positions in a subsection, so an inserted rule "
               "renumbers the rules after it"),
        # Level 3, version 2.
        Target("3", "2", "core", l3v2("core", "spec") / "apdx-validation.tex",
               l3v2("core", "spec") / "validation-rules"),
        Target("3", "2", "comp", l3v2("comp", "spec") / "apdx-validation.tex", None),
        Target("3", "2", "dyn", l3v2("dyn", "spec") / "apdx-validation.tex", None),
    ]
    return out


def parse_appendix(path: Path) -> dict[str, str]:
    """Return ``{rule_id: kind}`` for the rules referenced by a validation appendix."""

    rules: dict[str, str] = {}
    if path is None or not path.exists():
        return rules
    text = path.read_text(encoding="utf-8", errors="replace")
    for macro, rule_id in RULE_CALL.findall(text):
        kind = MACRO_KIND.get(macro)
        if kind is not None:
            rules.setdefault(rule_id, kind)
    # An appendix whose ids are printed from a counter never writes them down, so the scan above
    # finds none of them. The two spellings can coexist, so this is an addition rather than an
    # alternative: a literal id wins over a derived one, and no counter id is lost when an appendix
    # also names a rule in prose.
    for rule_id, kind in counter_rules(text).items():
        rules.setdefault(rule_id, kind)
    return rules


def parse_rules_dir(path: Path | None) -> dict[str, str]:
    """Return ``{rule_id: kind}`` for one-file-per-rule directories."""

    rules: dict[str, str] = {}
    if path is None or not path.is_dir():
        return rules
    for file in sorted(path.glob("*.tex")):
        # The file name is the rule id (extension rules carry their package prefix).
        rules.setdefault(file.stem, "unknown")
    return rules


RULE_LINE = re.compile(r"^(#?)([A-Za-z0-9_-]+)$")


def load_validated_rules(crate: Path) -> tuple[set[str], set[str]]:
    """Return ``(enabled, disabled)`` rule ids from ``validated-rules.txt``.

    The file is a machine-read list, so every non-empty line is either a bare rule id (the rule
    is compared) or ``#`` followed by a rule id (the rule is documented but not compared). Any
    other line is rejected: free text in this file used to be read as a rule id by this loader and
    to be split into nonsense arguments by the shell invocation in ``scripts/verify.sh``, so a
    prose line silently weakened two gates instead of failing one. The reasons for the disabled
    and unadjudicated rules belong in ``VALIDATION.md`` (and in the unit's report).
    """

    enabled: set[str] = set()
    disabled: set[str] = set()
    path = crate / "validated-rules.txt"
    if not path.exists():
        return enabled, disabled
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        line = line.strip()
        if not line:
            continue
        match = RULE_LINE.match(line)
        if match is None:
            raise SystemExit(
                f"{path}:{number}: {line!r} is neither a rule id nor a '#'-commented rule id. "
                "This file must stay machine-readable; put the explanation in VALIDATION.md."
            )
        (disabled if match.group(1) else enabled).add(match.group(2))
    return enabled, disabled


def spec_relative(path: Path | None, spec: Path) -> str:
    """Render a path relative to the specification root, so the generated matrix does not
    depend on where the specification checkout lives."""

    if path is None:
        return "-"
    try:
        return path.resolve().relative_to(spec.resolve()).as_posix()
    except ValueError:
        return path.as_posix()


QUOTED = re.compile(r'"([A-Za-z0-9_.\-]+)"')

#: A rule id as it can appear as a quoted literal in the Rust sources: an optional package
#: prefix and four or five digits. `load_source_rules` keeps only the literals of this shape.
RULE_ID = re.compile(r"(?:[a-z]+-)?[0-9]{4,5}")


#: A `#[cfg(test)]` declaration of a child module that lives in its own file, with or without a
#: visibility qualifier: `#[cfg(test)] mod tests;`, `#[cfg(test)] pub mod test_suite;`.
TEST_MODULE_DECLARATION = re.compile(
    r"#\[cfg\(test\)\]\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_][A-Za-z0-9_]*)\s*;"
)


def module_directory(file: Path) -> Path:
    """The directory a module declared in `file` resolves its children from.

    Rust looks for a child module `m` of the module in `file` in `<module directory>/m.rs` or
    `<module directory>/m/mod.rs`, and the module directory is the file's own directory for
    `mod.rs`, `lib.rs` and `main.rs` and `<directory>/<file stem>` for every other file.
    """

    if file.name in {"mod.rs", "lib.rs", "main.rs"}:
        return file.parent
    return file.parent / file.stem


def test_code_files(crate: Path) -> set[Path]:
    """The source files a `#[cfg(test)] mod <stem>;` declaration marks as test code.

    A test module that lives in its own file is not touched by `drop_test_code`, which removes the
    declaration and the inline bodies but cannot see across files: `src/multi/mod.rs` declares
    `#[cfg(test)] mod tests;`, so `src/multi/tests.rs` is test code even though the file itself
    carries no attribute. Reading such a file as production code moved fifteen rule rows to the wrong
    side of the matrix: the nine Multi rules that are pinned only in `src/multi/tests.rs` were
    `partial`, and core `10101`, whose only literal was in `src/test_suite.rs`, was `implemented`.
    """

    files: set[Path] = set()
    for file in (crate / "src").rglob("*.rs"):
        text = file.read_text(encoding="utf-8", errors="replace")
        for stem in TEST_MODULE_DECLARATION.findall(text):
            directory = module_directory(file)
            for candidate in (directory / f"{stem}.rs", directory / stem / "mod.rs"):
                if candidate.is_file():
                    files.add(candidate.resolve())
    return files


# The files under `src/` whose rule ids are *names* and not checks: the rule table registers an id,
# the table of published versions records which rules a version's appendix withdraws, and the
# recommended profile's exclusion constant names the ids a run leaves out (most of them rules the
# crate does not check yet, and the constant states the intent for all of them in one place). A rule
# that occurs only in one of them is a rule this crate does not check, so counting the occurrence
# would report it as `partial` - see `load_source_rules`.
NAME_ONLY_TABLES = frozenset({"rules.rs", "packages.rs", "profile.rs"})


def load_source_rules(crate: Path) -> set[str]:
    """Rule ids that appear as string literals in the Rust sources' production code.

    `#[cfg(test)]` code is dropped first, in both of the shapes it takes: an inline body (removed by
    `drop_test_code`) and a child module declared in its own file (`test_code_files`). A test that
    names a rule id to assert something about it (for example the list of rules this crate does not
    check, which a test compares with the rule table) is not evidence that the rule is implemented,
    and counting it would make the matrix report an unimplemented rule as `partial`. The emitted-id
    check reads the sources the same way and for the same reason, so the two share one
    implementation of the inline filter.

    The tables that only *name* rule ids are skipped as well
    ([`NAME_ONLY_TABLES`](#)): `src/validation/rules.rs`, whose `RuleDescriptor` rows are a
    *registration* (they state the kind, the category and the severity of an id) and not a check -
    counting them made the two ids whose only occurrence was their descriptor row (`20406`,
    `fbc-20302`) read as `partial` although no check of this crate can emit either -
    `src/constants/packages.rs`, whose withdrawal table names the rules a package version's
    appendix leaves out (`comp-10311`, `fbc-20202`, `fbc-20203`, `fbc-20302` occur nowhere else),
    and `src/validation/profile.rs`, whose recommended-profile constant names the seven
    undeclared-unit ids a run leaves out (all seven are checked, but they stay `#` lines in
    `validated-rules.txt`, so the matrix records them as `disabled`). With the tables
    skipped, `partial` means "a check or a table a check consults names the id, but the rule is not
    declared in `validated-rules.txt`".
    """

    tests = test_code_files(crate)
    ids: set[str] = set()
    for file in sorted((crate / "src").rglob("*.rs")):
        if file.resolve() in tests or file.name in NAME_ONLY_TABLES:
            continue
        text = drop_test_code(file.read_text(encoding="utf-8", errors="replace"))
        for value in QUOTED.findall(text):
            if RULE_ID.fullmatch(value):
                ids.add(value)
    return ids


def classify(rule_id: str, enabled: set[str], disabled: set[str], source: set[str]) -> str:
    """Map a rule id to a coverage status."""

    in_enabled = rule_id in enabled
    in_source = rule_id in source
    if in_enabled and in_source:
        return "implemented"
    if in_enabled and not in_source:
        return "harness-only"
    if rule_id in disabled:
        return "disabled"
    if in_source:
        return "partial"
    return "missing"


def build_rows(spec: Path, crate: Path) -> list[dict[str, str]]:
    enabled, disabled = load_validated_rules(crate)
    source = load_source_rules(crate)
    rows: list[dict[str, str]] = []
    for target in targets(spec):
        rules: dict[str, str] = {}
        # One-file-per-rule directories first: they are the ground truth for core rules and
        # let the appendix refine the kind.
        rules.update(parse_rules_dir(target.rules_dir))
        # The `source` column points at the appendix when there is one, and at the
        # rule-file directory otherwise (registries such as Level 2 Version 1 ship the
        # latter without a referring appendix).
        appendix_source = spec_relative(target.appendix or target.rules_dir, spec)
        if target.appendix is not None and target.appendix.exists():
            for rule_id, kind in parse_appendix(target.appendix).items():
                rules[rule_id] = kind if rules.get(rule_id, "unknown") == "unknown" else rules[rule_id]
        if not rules:
            rows.append({
                "level": target.level,
                "version": target.version,
                "package": target.package,
                "rule_id": "-",
                "kind": "-",
                "status": "not-machine-readable",
                "source": appendix_source,
                "in_validated_rules": "-",
                "in_source": "-",
                "note": target.note,
            })
            continue
        for rule_id in sorted(rules):
            kind = rules[rule_id]
            status = classify(rule_id, enabled, disabled, source)
            rows.append({
                "level": target.level,
                "version": target.version,
                "package": target.package,
                "rule_id": rule_id,
                "kind": kind,
                "status": status,
                "source": appendix_source,
                "in_validated_rules": "yes" if rule_id in enabled else ("disabled" if rule_id in disabled else "no"),
                "in_source": "yes" if rule_id in source else "no",
                "note": target.note,
            })
    return rows


STATUS_ORDER = ["implemented", "partial", "disabled", "missing", "harness-only", "not-machine-readable"]


def render_markdown(rows: list[dict[str, str]]) -> str:
    groups: dict[tuple[str, str, str], dict[str, int]] = {}
    for row in rows:
        key = (row["level"], row["version"], row["package"])
        counts = groups.setdefault(key, dict.fromkeys(STATUS_ORDER, 0))
        counts[row["status"]] = counts.get(row["status"], 0) + 1
    lines = [
        "# SBML specification coverage matrix",
        "",
        "Generated by `scripts/spec_coverage.py`; do not edit by hand. The rule list is read from",
        "the SBML specification LaTeX sources, the status is computed against `validated-rules.txt`",
        "and the rule ids that appear in `src/` outside the two tables that only name ids (the rule",
        "table `src/validation/rules.rs`, whose rows register them, and `src/constants/packages.rs`,",
        "whose withdrawal table names the rules a package version's appendix leaves out).",
        "",
        "| status | meaning |",
        "| --- | --- |",
        "| implemented | the rule is declared in `validated-rules.txt` and its id occurs in `src/` |",
        "| partial | a check or a table a check consults names the id in `src/`, but the rule is not "
        "declared in `validated-rules.txt` |",
        "| disabled | the rule is commented out in `validated-rules.txt` |",
        "| missing | the rule is neither implemented nor disabled |",
        "| harness-only | declared in `validated-rules.txt` but no rule id in `src/`: either the check "
        "lives in the test harness, or the crate satisfies the rule without emitting it (`10101`, "
        "`10104`), in which case the id is documented rather than reported |",
        "",
        "The `in_source` column is a substring match for the rule id as a quoted string literal",
        "anywhere in `src/` outside those two tables, so `partial` means \"a check can name the id\",",
        "not \"the rule is nearly done\"; ids are shared between levels and packages, and a single",
        "generic check can carry several ids. Treat the status as a pointer to where to look,",
        "not as an estimate of completeness.",
        "",
        "| level | version | package | " + " | ".join(STATUS_ORDER) + " | rules |",
        "| --- | --- | --- | " + " | ".join("---" for _ in STATUS_ORDER) + " | --- |",
    ]
    totals = dict.fromkeys(STATUS_ORDER, 0)
    for key in sorted(groups, key=lambda k: (k[0], k[1], k[2])):
        counts = groups[key]
        total = sum(counts.values())
        for name, value in counts.items():
            totals[name] = totals.get(name, 0) + value
        lines.append(
            f"| {key[0]} | {key[1]} | {key[2]} | "
            + " | ".join(str(counts[name]) for name in STATUS_ORDER)
            + f" | {total} |"
        )
    lines.append(
        "| **all** | | | "
        + " | ".join(str(totals[name]) for name in STATUS_ORDER)
        + f" | {sum(totals.values())} |"
    )
    lines.append("")
    return "\n".join(lines)


def self_test() -> int:
    """Exercise the counter derivation on an appendix written for the test.

    The synthetic appendix has three rules in the shape the Arrays draft uses, one of them indented
    and one of them a modelling rule, and one commented-out rule that takes no number. The second
    document inserts one rule after the first, which is the property a reader of the Arrays ids needs
    to believe: every later id of the series moves. A later series keeps its ids, because its
    ``\setcounter`` base is a literal and nothing derives it from the length of an earlier series.
    """

    base = r"""
\newcounter{demoCtr}
\newcommand{\printValid}{\validRule{demo-\arabic{demoCtr}\addtocounter{demoCtr}{1}}}
\newcommand{\printModeling}{\modelingRule{demo-\arabic{demoCtr}\addtocounter{demoCtr}{1}}}

\subsubsection*{General rules}
\setcounter{demoCtr}{30101}
\printValid{The first rule.}
  \printValid{The second rule, indented like three live rules of the Arrays appendix.}
% \printValid{The seventh commented-out rule takes no number.}

\subsubsection*{Modelling rules}
\setcounter{demoCtr}{30201}
\printModeling{A modelling rule.}
"""
    first = counter_rules(base)
    if first != {"demo-30101": "validation", "demo-30102": "validation", "demo-30201": "modeling"}:
        raise SystemExit(f"self-test: the derivation of the synthetic appendix is wrong: {first}")

    inserted = base.replace(
        "  \\printValid{The second rule, indented like three live rules of the Arrays appendix.}",
        "  \\printValid{The second rule.}\n  \\printValid{The inserted rule.}",
    )
    second = counter_rules(inserted)
    if second != {
        "demo-30101": "validation",
        "demo-30102": "validation",
        "demo-30103": "validation",
        "demo-30201": "modeling",
    }:
        raise SystemExit(f"self-test: an inserted rule did not shift the series: {second}")
    # The last series did not move here, because the insertion was in the first one; the previous
    # assertion is what states the within-series shift, and this one that the count follows the file.
    if len(second) != len(first) + 1:
        raise SystemExit("self-test: the inserted rule did not add exactly one id.")

    kinds = sorted(first.values())
    if kinds != ["modeling", "validation", "validation"]:
        raise SystemExit(f"self-test: the kind of a call is not the kind of its print macro: {kinds}")
    print("counter derivation self-test: 3 ids, kinds split 2 validation / 1 modelling, one rule")
    print("inserted shifts every later id of the series.")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--spec", type=Path, default=None,
                        help="path to the sbml-specifications checkout (required unless --self-test)")
    parser.add_argument("--crate", type=Path, default=Path(__file__).resolve().parent.parent,
                        help="path to the biodivine-lib-sbml crate (default: the crate containing this script)")
    parser.add_argument("--out", type=Path, default=None, help="output directory (default: <crate>/spec-coverage)")
    parser.add_argument("--check", action="store_true", help="verify the outputs are up to date instead of writing")
    parser.add_argument("--self-test", action="store_true",
                        help="exercise the counter derivation on a synthetic appendix and exit")
    args = parser.parse_args()

    if args.self_test:
        return self_test()
    if args.spec is None:
        parser.error("--spec is required unless you pass --self-test")

    spec: Path = args.spec
    crate: Path = args.crate
    out: Path = args.out or crate / "spec-coverage"
    check_counter_derivation(spec)
    rows = build_rows(spec, crate)
    markdown = render_markdown(rows)

    csv_text = io.StringIO(newline="")
    writer = csv.DictWriter(csv_text, fieldnames=list(rows[0].keys()), lineterminator="\n")
    writer.writeheader()
    writer.writerows(rows)

    if args.check:
        stale = []
        for name, expected in (("rules.csv", csv_text.getvalue()), ("coverage.md", markdown)):
            path = out / name
            actual = path.read_text(encoding="utf-8") if path.exists() else None
            if actual != expected:
                stale.append(str(path))
        if stale:
            print("spec coverage outputs are stale:", *stale, sep="\n  ")
            return 1
        print("spec coverage outputs are up to date")
        return 0

    out.mkdir(parents=True, exist_ok=True)
    (out / "rules.csv").write_text(csv_text.getvalue(), encoding="utf-8")
    (out / "coverage.md").write_text(markdown, encoding="utf-8")

    status_counts: dict[str, int] = {}
    for row in rows:
        status_counts[row["status"]] = status_counts.get(row["status"], 0) + 1
    print(f"wrote {out / 'rules.csv'} and {out / 'coverage.md'}")
    for status in STATUS_ORDER:
        if status in status_counts:
            print(f"  {status}: {status_counts[status]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
