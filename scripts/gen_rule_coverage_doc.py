#!/usr/bin/env python3
"""Generate `docs/design/rule-coverage.md` from the specification coverage matrix.

The page is a *rendered* view of `spec-coverage/rules.csv` (which `scripts/spec_coverage.py` in turn
derives from the LaTeX sources of the specification repository), so the numbers in the crate's
documentation cannot drift from the matrix the repository is measured against. The only hand-written
part is the per-package note: what the gap *is* and why it is a gap, which no CSV column can express.

Run from the crate root:

    python3 scripts/gen_rule_coverage_doc.py            # write docs/design/rule-coverage.md
    python3 scripts/gen_rule_coverage_doc.py --check    # fail when the page is out of date

`--check` is what the gates run (`make docs`, `scripts/verify.sh`), together with `spec_coverage.py
--check`, so a rule that is implemented, enabled or disabled without regenerating the page is caught.

The script fails rather than rendering a smaller page when the matrix is missing, empty, or has fewer
rows than the matrix the page was written for: a rendered page that quietly describes nothing is
worse than no page.
"""

import argparse
import csv
import difflib
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MATRIX = ROOT / "spec-coverage" / "rules.csv"
TARGET = ROOT / "docs" / "design" / "rule-coverage.md"

#: The number of rows the matrix has to have. A matrix with fewer is not the matrix this page
#: renders, and rendering it anyway would produce a page that looks complete and is not.
MIN_ROWS = 2500

#: The statuses of the matrix, in the order the page explains them.
STATUSES = ["implemented", "partial", "disabled", "missing", "harness-only", "not-machine-readable"]

#: What each package's remaining gap *is*, and why it is a gap. Hand-written: it is a claim about the
#: library and about the budget of the work, not a number the matrix holds. The coverage numbers for
#: these sentences are in the tables above them.
GAPS = {
    ("1", "1", "core"): "Level 1 ships no machine-readable rule list (schema and released PDF only), so "
    "the matrix can only say that the rules exist. The crate reads Level 1 documents and reports that "
    "their level is not modelled (`unmodelled-level`); it does not validate them.",
    ("1", "2", "core"): "As Level 1 Version 1: no machine-readable rule list, so no per-rule coverage.",
    ("2", "1", "core"): "As Level 1: Level 2 Version 1 ships no machine-readable rule list.",
    ("3", "1", "arrays"): "The package has a typed module (`src/arrays`), and the 37 rules this crate "
    "reports under their own ids are the ones a reader of one element or one formula can answer: the "
    "declaration of the package, the two attributes and the required subsets of a `dimension` and an "
    "`index`, the numbering of the axes of a list, where the two containers may hang, the references "
    "a `dimension` and an `index` make into the model, and seven of the ten MathML rules about "
    "`vector` and `selector`. Six rules are not reported: the two about the namespace declaration "
    "itself, the permission `arrays-10205` (which the extension of core rule 10202 carries), the two "
    "out-of-bounds rules (which need a MathML evaluator), and `arrays-20116` (a `should` rule that "
    "does not say which object it is about). `arrays-10204` is core rule 10201 word for word and is "
    "reported under the core id. The package is a draft (\"Version 0.3 alpha XX September 2015\") "
    "whose appendix prints its ids from a counter, so the ids are positions; the one specification "
    "example does not satisfy rule `arrays-20115`, which the test that pins it states "
    "(`the_example_reports_the_three_references_without_an_index` in `src/arrays/tests.rs`). No "
    "document of the corpus binds the package.",
    ("3", "1", "comp"): "The package has a typed module (`src/comp`), and the rules this crate checks "
    "are the ones a reader of one element can answer: the set of attributes each class permits, the "
    "attributes each class requires, the data type of every attribute the package defines (reported "
    "under the package's own ids), the content model of every class (the child a class permits, the "
    "child it permits at most once and the container it must not leave empty), the single target "
    "each pointing class must name, and the resolution of a submodel's `comp:modelRef`. The rest are "
    "not checked: three data-type rules are about values no XML document can violate (`xs:string` "
    "and `xs:anyURI`), one rule is commented out in the released appendix, and the flattening rules "
    "need a composed model rather than a document.",
    ("3", "2", "comp"): "See the Level 3 Version 1 note: the crate's tables for the package describe "
    "Version 1, and this checkout ships no Version 2 schema to extend them from.",
    ("3", "1", "distrib"): "The package has a typed module (`src/distrib`), and the rules this crate "
    "reports under their own ids are the ones a reader of one element can answer: the attributes and "
    "children each class permits, the required `distrib:type`, the data types and value spaces of "
    "the attributes the package defines, the identifier space of the package, the arity of the "
    "twelve distribution symbols the package adds to the MathML subset, the references a statistic "
    "makes into the model, the attribute and child sets of each kind of statistic, and the "
    "uniqueness of the measures of one uncertainty. Five rules are not reported: the two about the "
    "namespace declaration itself, the two whose value is `xs:string`, and one whose appendix "
    "sentence duplicates another rule's. `distrib-10205` is checked as the core rule 10205 states "
    "it (the package widens its permitted `definitionURL` values) and is reported under `10205`. No "
    "document of the corpus binds the package. The crate implements the released specification "
    "(Version 1 Release 1, 2 April 2020) and, beside it, the two legacy classes of the RelaxNG schema "
    "draft in the same directory (Version 0.14, March 2015), which describe a different element set; "
    "`src/distrib` says which accessor belongs to which shape.",
    ("3", "1", "dyn"): "The package has a typed module (`src/dyn`) and 24 of its 50 rules are "
    "reported: the attribute sets, the content models, the value spaces of `dyn:spatialIndex` and "
    "`dyn:variable`, the two references of a `dynElement` and the parameter a spatial component "
    "names. The 26 that no id reports are the two namespace rules, the 19 consistency rules (the 18 "
    "CBO recommendations and the order of a compartment's `spatialIndex` values), the `xs:anyURI` "
    "rule about the term's syntax, two rules whose sentences grant a permission no document can "
    "violate, one rule that states a meaning rather than a constraint, and the borrowed "
    "`comp-20101`. That id is the one the two rows of this table count as `implemented` at both "
    "versions: the appendix reuses it for the rule about `dyn:cboTerm`, and the crate reports it for "
    "the comp rule, not for the dyn one, so the count is an artefact of a shared id in a draft text. "
    "The package itself is a draft (Version 1 Release 0.1 XX Oct 2014) and no document of the "
    "corpus binds it, so `src/dyn` says which documents its rules are checked against.",
    ("3", "2", "dyn"): "See the Level 3 Version 1 note: the appendix is the same 50 ids at both "
    "levels, and the checkout has no Version 2 schema and no Version 2 namespace.",
    ("3", "1", "fbc"): "The FBC package has a typed module and 32 of its rules are enabled. Of the "
    "ones that are not, the largest group is the Version 3 rules this crate does not model (the "
    "user-defined constraints), the second is the `..01` core-attribute halves of the classes, "
    "which the crate reports under each class's own attribute rule as the closest available id, "
    "and the rest are the value rules of the attribute sets and the identifier-union rule "
    "`fbc-10301`, which needs a document pass the per-element walk cannot offer.",
    ("3", "1", "groups"): "The package has a typed module (`src/groups`), and the rules this crate "
    "checks are the ones a reader of one element can answer (the attributes each class permits and "
    "requires, the content model of each class, the value of `groups:kind` and the syntax of the two "
    "references) plus the four that need a view of the document: the declaration of the package on "
    "the root, the identifier uniqueness the package extends, circular membership, and whether a "
    "member's reference names an object of the model. The six that are not checked are the two rules "
    "about the namespace declaration itself, the three whose value is `xs:string` (the crate's only "
    "string matcher is the known false positive of core rule 10312) and the one consistency rule. "
    "The corpus agrees rule by rule: the 43 events it expects on the enabled ids are reported, none "
    "of its documents gains a report, and the five `groups-20312` events of the consistency rule stay "
    "missed.",
    ("3", "1", "layout"): "The Layout package has a typed module (the glyphs, the curve segments, the "
    "bounding boxes) and its structural rules are checked, but many of its layout-geometry rules are "
    "not implemented.",
    ("3", "1", "multi"): "The package has a typed module (`src/multi`) and **147 of its rules are "
    "reported**: the element tables decide the attributes, children and containers each class "
    "permits or requires, and a document pass (`src/multi/validation`) decides the rules that need a "
    "second element (identifier uniqueness, reference resolution, the compartment type/instance "
    "split and the composite containers). Four are not reported, and `src/multi/mod.rs` names each "
    "with its reason: `multi-10101` and `multi-10102` (the declaration of the namespace itself), "
    "`multi-10303` (an `xs:string` value, which no XML text violates) and `multi-21215` (the "
    "appendix and the suite's document state different conditions; the crate follows the appendix). "
    "**The 156 rows counted here are not the appendix's 151**: the LaTeX reader counts the five "
    "rules the source comments out (`multi-20911`, `multi-21001` to `multi-21004`) and does not see "
    "the `\\st{...}` wrapper of six rules that are no rules of the release, so 156 = 147 + 4 + 5 and "
    "151 = 156 - 5. The corpus consequence is measured by `scripts/full_corpus_parity.sh` against "
    "`scripts/full-corpus-baseline/`.",
    ("3", "1", "qual"): "The Qual package has a typed module (`src/qual`) and its structure is "
    "checked: the element tables decide the attributes, children and containers each class permits "
    "or requires, and the per-element rules decide the references (a compartment, a qualitative "
    "species) and the level ranges. The rules that are not reported are the ones about the *values* "
    "of a qualitative model (the term semantics and the levels a transition may assign) and the "
    "identifier uniqueness the package extends (`qual-10301`), which needs a document-wide "
    "collection the per-element walk cannot offer.",
    ("3", "1", "render"): "The Rendering package is modelled as a raw-DOM pass-through only: its "
    "elements are readable and editable and the general structural rules apply, but it has no typed "
    "wrappers and no package-specific validation (238 specification rules, zero corpus events).",
    ("3", "1", "req"): "The package has a typed module (`src/req`) and no corpus document binds its "
    "namespace, so nothing here can move the measurable census: the crate's tests and the "
    "specification's own example are the whole of the evidence. Its document is a *draft* - the "
    "checkout holds `sbml-req-draft-2013-05-30.pdf`, \"Version 1 Release 0.5 (Draft)\", and the "
    "schema header says the same - so this row is what the crate implements of a package the SBML "
    "editors have not released. Twelve of the 17 rules are checked: the value of `req:required` on "
    "the container, the data type of `req:id` and `req:viableWithoutChange`, the URL space of "
    "`req:changedBy`, the attribute sets and required attributes of the two classes, their content "
    "models, the non-empty container, at most one container on any object, and the rule that a "
    "`changedBy` may not name a package the document declares optional. The five that are not "
    "checked are the two namespace-declaration rules, the two `xs:string` rules and one identifier "
    "rule; `src/req` names what a later batch would need for the last of them.",
    ("3", "1", "spatial"): "The Spatial Processes package is modelled as a raw-DOM pass-through only. "
    "The report sizes the alternative: 37% of its 461 in-scope corpus events are table-shaped (212 "
    "rules, ~1,600 lines of table) and 63% need one function per rule (123 rules), plus a review of "
    "the 451 affected documents.",
    ("3", "1", "core"): "The Level 3 Version 1 core is a *delta* over the Version 2 tables, and the "
    "audit enumerated the remainder: 98 core rules are still missing at Version 1, including the "
    "expression-typing family that needs the typed MathML tree.",
    ("3", "2", "core"): "The Level 3 Version 2 core is the crate's base and the best-covered part, but "
    "the audit enumerated 102 rules that are still missing, most of them the unit-consistency and "
    "circular-dependency families that need a whole-model view.",
}


def load_rows():
    if not MATRIX.is_file():
        sys.exit(f"FAIL: {MATRIX} does not exist; run `scripts/spec_coverage.py` first.")
    with MATRIX.open(newline="", encoding="utf-8") as handle:
        rows = list(csv.DictReader(handle))
    if len(rows) < MIN_ROWS:
        sys.exit(f"FAIL: {MATRIX} has {len(rows)} rows, fewer than the {MIN_ROWS} the page is written for.")
    return rows


def render(rows):
    levels = sorted({(row["level"], row["version"]) for row in rows}, key=lambda it: (int(it[0]), int(it[1])))
    packages = sorted({row["package"] for row in rows})

    out = []
    out.append("# Rule coverage")
    out.append("")
    out.append(
        "What this library implements of the SBML specifications, per level, version and package, with "
        "the gaps named."
    )
    out.append("")
    out.append(
        "The file is **generated** from `spec-coverage/rules.csv` by `scripts/gen_rule_coverage_doc.py` "
        "and the gate fails when it is stale (`make docs`, `scripts/verify.sh`). The matrix is itself "
        "derived from the LaTeX sources of the specification repository by `scripts/spec_coverage.py`, "
        "so every number on this page is a count over the specification's own rule list; the only "
        "hand-written text is the *What the gap is* column, which is a claim about the library rather "
        "than a number. The statuses are the matrix's:"
    )
    out.append("")
    out.append("| status | meaning |")
    out.append("| --- | --- |")
    out.append("| `implemented` | the rule is declared in `validated-rules.txt` and its id occurs in `src/` |")
    out.append("| `partial` | the id occurs in `src/` but the rule is not declared in `validated-rules.txt` |")
    out.append("| `disabled` | the rule is commented out in `validated-rules.txt`, with the reason recorded |")
    out.append("| `missing` | the specification states the rule and this library does not implement it |")
    out.append("| `harness-only` | declared in `validated-rules.txt` but no rule id occurs in `src/` |")
    out.append("| `not-machine-readable` | the level ships no machine-readable rule list, so no per-rule count exists |")
    out.append("")
    out.append(
        "A status is a pointer to where to look, not an estimate of effort: `partial` means \"the id "
        "occurs somewhere in the sources\", and one generic check can carry several ids."
    )
    out.append("")

    # Totals per status.
    totals = {status: 0 for status in STATUSES}
    for row in rows:
        totals[row["status"]] = totals.get(row["status"], 0) + 1
    out.append("## In total")
    out.append("")
    out.append("| status | rules |")
    out.append("| --- | --- |")
    for status in STATUSES:
        out.append(f"| `{status}` | {totals.get(status, 0)} |")
    out.append(f"| **all** | **{len(rows)}** |")
    out.append("")

    # Per level and version.
    out.append("## Per level and version")
    out.append("")
    header = "| level | version | " + " | ".join(f"`{status}`" for status in STATUSES) + " | rules |"
    out.append(header)
    out.append("| --- | --- | " + " | ".join("---" for _ in STATUSES) + " | --- |")
    for level, version in levels:
        subset = [row for row in rows if (row["level"], row["version"]) == (level, version)]
        counts = {status: sum(1 for row in subset if row["status"] == status) for status in STATUSES}
        cells = " | ".join(str(counts[status]) for status in STATUSES)
        out.append(f"| {level} | {version} | {cells} | {len(subset)} |")
    out.append("")

    # Per package, with the hand-written gap note.
    out.append("## Per package, with the gap named")
    out.append("")
    out.append("| package | rules | `implemented` | `partial` | `missing` | what the gap is |")
    out.append("| --- | --- | --- | --- | --- | --- |")
    for package in packages:
        subset = [row for row in rows if row["package"] == package]
        implemented = sum(1 for row in subset if row["status"] == "implemented")
        partial = sum(1 for row in subset if row["status"] == "partial")
        missing = sum(1 for row in subset if row["status"] == "missing")
        notes = []
        for (level, version, name), note in sorted(GAPS.items()):
            if name != package:
                continue
            if not any((row["level"], row["version"]) == (level, version) for row in subset):
                continue
            notes.append(f"Level {level} Version {version}: {note}")
        note = " ".join(notes) if notes else "No package-specific gap note: the numbers in this row are what the matrix holds."
        out.append(f"| `{package}` | {len(subset)} | {implemented} | {partial} | {missing} | {note} |")
    out.append("")

    out.append("## How to read the gap notes")
    out.append("")
    out.append(
        "A named gap is a *decision*, not an oversight, wherever the note says so: the Rendering and "
        "Spatial Processes packages are modelled as raw-DOM pass-through only (their elements are "
        "readable and editable through the generic XML layer, with namespace handling and the general "
        "structural rules applied) because the budget of this library goes to the packages that models "
        "actually exercise. The note records the size of the alternative so the decision can be "
        "revisited with numbers instead of impressions. The same applies to a package the corpus never "
        "binds: its rules are standard-completeness work that cannot move the syntactic test suite, and "
        "the note says so."
    )
    out.append("")
    out.append(
        "Everything else is a plain gap. The per-rule detail is in `spec-coverage/rules.csv` (one row "
        "per rule, with the status and the file it was derived from) and `spec-coverage/coverage.md` "
        "(the same table without the notes); the measured consequences for the syntactic test suite are "
        "in `VALIDATION.md`."
    )
    out.append("")
    return "\n".join(out)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail instead of writing when out of date")
    arguments = parser.parse_args()

    rendered = render(load_rows())
    if arguments.check:
        current = TARGET.read_text(encoding="utf-8") if TARGET.is_file() else ""
        if current != rendered:
            difference = difflib.unified_diff(
                current.splitlines(), rendered.splitlines(), "current", "generated", lineterm=""
            )
            print(f"FAIL: {TARGET} is out of date; run `python3 scripts/gen_rule_coverage_doc.py`.")
            print("\n".join(list(difference)[:40]))
            return 1
        print(f"{TARGET} is up to date")
        return 0

    TARGET.parent.mkdir(parents=True, exist_ok=True)
    TARGET.write_text(rendered, encoding="utf-8")
    print(f"wrote {TARGET}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
