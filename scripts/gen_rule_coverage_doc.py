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
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MATRIX = ROOT / "spec-coverage" / "rules.csv"
TARGET = ROOT / "docs" / "design" / "rule-coverage.md"

#: The number of rows the matrix has to have. A matrix with fewer is not the matrix this page
#: renders, and rendering it anyway would produce a page that looks complete and is not.
MIN_ROWS = 2500

#: The statuses of the matrix, in the order the page explains them.
STATUSES = ["implemented", "partial", "disabled", "missing", "harness-only", "not-machine-readable"]

#: The row counts a gap note may quote, by the name it writes them under, with the matrix column the
#: number is read from (`None` is the row's total).
#:
#: A note is prose - what the gap *is* and why it is a gap - and the numbers in it are the counts of
#: the row it belongs to. Writing them as placeholders is what keeps them from drifting: a
#: hand-written number in a generated page is regenerated only if a reader notices that it went
#: stale, while the placeholder is re-derived every time the page is.
#:
#: The vocabulary is the row's counts and nothing else, on purpose. A note also states counts the
#: matrix does not hold - how many rules one of its sentences enumerates, how many events the corpus
#: expects - and those stay hand-written, because a substitution that guessed at them would have to
#: parse the prose it is writing into.
PLACEHOLDERS = {
    "rules": None,
    "implemented": "implemented",
    "partial": "partial",
    "disabled": "disabled",
    "missing": "missing",
    "harness_only": "harness-only",
    "not_machine_readable": "not-machine-readable",
}

#: The phrases a note quotes when a count is the subject of its own clause and the verb has to agree
#: with it, by the name it writes them under: the matrix column the count is read from, and the
#: singular and plural forms with `{n}` standing for the count.
#:
#: A [`PLACEHOLDERS`] entry renders a bare number, which is enough where the sentence does not
#: inflect ("the {missing} that are not checked", "{rules} rules"). It is not enough where the count
#: is the subject, because the count comes from the matrix: "A further {partial} ids are emitted"
#: reads "A further 1 ids are emitted" for the one package whose partial count is one, and a page
#: that states its own grammar wrongly is the kind of defect a reader finds and the gate does not.
PHRASES = {
    "partial_ids_are": ("partial", "{n} id is", "{n} ids are"),
    "partial_are": ("partial", "{n} is", "{n} are"),
}

#: What each package's remaining gap *is*, and why it is a gap. Hand-written: it is a claim about the
#: library and about the budget of the work, not a number the matrix holds. The coverage numbers for
#: these sentences are in the tables above them, and the ones the note quotes are the placeholders of
#: [`PLACEHOLDERS`].
GAPS = {
    ("1", "1", "core"): "Level 1 ships no machine-readable rule list (schema and released PDF only), so "
    "the matrix can only say that the rules exist. The crate reads Level 1 documents and reports that "
    "their level is not modelled (`unmodelled-level`); it does not validate them.",
    ("1", "2", "core"): "As Level 1 Version 1: no machine-readable rule list, so no per-rule coverage.",
    ("2", "1", "core"): "As Level 1: Level 2 Version 1 ships no machine-readable rule list.",
    ("2", "2", "core"): "The Level 2 appendices state the rules the W9 stages of the rule-coverage "
    "programme landed: every machine-readable rule they state is implemented, recorded with its "
    "reason (the module documentation of `crate::validation` names the recorded ids and each of "
    "their reasons - the schema catch-all `10103`, the advisory exponent `10502`, the DOCTYPE "
    "rules `10803` and `21005`, the two duplicates `20905` and `21112`, the removed kinetic-law "
    "fields `21125` and `21126`, and `20615`, whose number the released texts never state), or "
    "excluded from the programme (`10802`, `20411`, `21004`, and the `20406-full` artefact of the "
    "Version 4 and 5 sources). The {missing} rules still `missing` at this version are those "
    "excluded one-offs.",
    ("2", "3", "core"): "As Level 2 Version 2: the {missing} `missing` rows are the excluded "
    "one-offs `10802`, `20411` and `21004`.",
    ("2", "4", "core"): "As Level 2 Version 2: the {missing} `missing` rows are the excluded "
    "one-offs `10802`, `20411`, `21004` and the `20406-full` artefact.",
    ("2", "5", "core"): "As Level 2 Version 2: the {missing} `missing` rows are the excluded "
    "one-offs `10802`, `20411`, `21004` and the `20406-full` artefact.",
    ("3", "1", "arrays"): "The package has a typed module (`src/arrays`), and the {implemented} rules this crate "
    "reports under their own ids are the ones a reader of one element or one formula can answer: the "
    "declaration of the package, the two attributes and the required subsets of a `dimension` and an "
    "`index`, the numbering of the axes of a list, where the two containers may hang, the references "
    "a `dimension` and an `index` make into the model, and seven of the ten MathML rules about "
    "`vector` and `selector`. {disabled} rules are not reported under their own ids: the two about the namespace declaration "
    "itself, the permission `arrays-10205` (which the extension of core rule 10202 carries), the two "
    "out-of-bounds rules (which need a MathML evaluator), `arrays-20116` (a `should` rule that "
    "does not say which object it is about) and `arrays-10204`, which is core rule 10201 word for "
    "word and is reported under the core id. The package is a draft (\"Version 0.3 alpha XX September 2015\") "
    "whose appendix prints its ids from a counter, so the ids are positions; the one specification "
    "example does not satisfy rule `arrays-20115`, which the test that pins it states "
    "(`the_example_reports_the_three_references_without_an_index` in `src/arrays/tests.rs`). No "
    "document of the corpus binds the package.",
    ("3", "1", "comp"): "The package has a typed module (`src/comp`), and the rules this crate checks "
    "are the ones a reader of one element can answer: the set of attributes each class permits, the "
    "attributes each class requires, the data type of every attribute the package defines (reported "
    "under the package's own ids), the content model of every class (the child a class permits, the "
    "child it permits at most once and the container it must not leave empty), the single target "
    "each pointing class must name, the resolution of a submodel's `comp:modelRef`, the identifier "
    "namespaces of the package and of the core, the cycles of submodel references, the objects a "
    "reference names in the model that contains it, the `anyURI` syntax of `comp:source` and the "
    "deprecated `sbaseRef` spelling - and, with the resolver of the composition pass, what every "
    "reference of the package names in the model it resolves in, what may reference an object and "
    "how often, what a replacement must match in the element it replaces, and the units its "
    "conversion factor has to connect. The rest are not checked: two data-type rules are about values "
    "no XML document can violate (`xs:string`), one rule is commented out in the released appendix, "
    "five rules are withdrawn or recorded as duplicates, two are about the declaration of the "
    "namespace itself, and four read a second document the crate never opens.",
    ("3", "2", "comp"): "See the Level 3 Version 1 note: the crate's tables for the package describe "
    "Version 1, and this checkout ships no Version 2 schema to extend them from.",
    ("3", "1", "distrib"): "The package has a typed module (`src/distrib`), and the rules this crate "
    "reports under their own ids are the ones a reader of one element can answer: the attributes and "
    "children each class permits, the required `distrib:type`, the data types and value spaces of "
    "the attributes the package defines, the identifier space of the package, the arity of the "
    "twelve distribution symbols the package adds to the MathML subset, the references a statistic "
    "makes into the model, the attribute and child sets of each kind of statistic, and the "
    "uniqueness of the measures of one uncertainty. {disabled} rules are not reported under their "
    "own ids: the two about the namespace declaration itself, the two whose value is `xs:string`, "
    "one whose appendix sentence duplicates another rule's, and `distrib-10205` itself, which is "
    "checked as the core rule 10205 states "
    "it (the package widens its permitted `definitionURL` values) and is reported under `10205`. No "
    "document of the corpus binds the package. The crate implements the released specification "
    "(Version 1 Release 1, 2 April 2020) and, beside it, the two legacy classes of the RelaxNG schema "
    "draft in the same directory (Version 0.14, March 2015), which describe a different element set; "
    "`src/distrib` says which accessor belongs to which shape.",
    ("3", "1", "dyn"): "The package has a typed module (`src/dyn`) and {implemented} of its {rules} "
    "rows are `implemented`, one of which is not this package's own rule (see below): the attribute sets, the content models, the value spaces of `dyn:spatialIndex` and "
    "`dyn:variable`, the two references of a `dynElement` and the parameter a spatial component "
    "names. The {disabled} that no id reports are the two namespace rules, the 19 consistency rules (the 18 "
    "CBO recommendations and the order of a compartment's `spatialIndex` values), the `xs:anyURI` "
    "rule about the term's syntax, two rules whose sentences grant a permission no document can "
    "violate, and one rule that states a meaning rather than a constraint. The count of reported "
    "rules above includes one row that is not this package's own: the borrowed `comp-20101`. The "
    "appendix reuses that id for the rule about `dyn:cboTerm`, the crate reports it for the comp "
    "rule and not for the dyn one, so the row is an artefact of a shared id in a draft text. "
    "The package itself is a draft (Version 1 Release 0.1 XX Oct 2014) and no document of the "
    "corpus binds it, so `src/dyn` says which documents its rules are checked against.",
    ("3", "2", "dyn"): "See the Level 3 Version 1 note: the appendix is the same 50 ids at both "
    "levels, and the checkout has no Version 2 schema and no Version 2 namespace.",
    ("3", "1", "fbc"): "The FBC package has a typed module and {implemented} of its rules are enabled: the "
    "attribute sets, the value and reference rules of the attributes the package defines, the "
    "content models of the gene-association classes, the identifier-union rule `fbc-10301`, "
    "which the document pass of `src/constraint/validation` reports on the later element of "
    "every collision an `fbc:id` takes part in (the pass's documentation names the two classes "
    "the released appendix and the suite's reference implementation read differently), the "
    "emptiness rule of the flux-objective list (`fbc-20507`), and the attribute set of the "
    "Version 1 flux-bounds container (`fbc-20205`), which the same pass reports because the "
    "container has no typed class for the type check to reach. The attribute set of a class the "
    "crate models is one row of the package-attribute table per class (`fbc-20206`, `-20209` for a "
    "`<model>`, `-20212`, `-20301`, `-20503`, `-20603`, `-20702`, `-20803`, `-20903`, `-21203`), "
    "which states the package's half of the class's attribute-set rule; the two halves of a class's "
    "set are reported under the two rules the appendix states for them, so a stray core attribute on "
    "an `<objective>` is `fbc-20501` and a stray Flux Balance Constraints one is `fbc-20503`, with "
    "the same pair for a `fluxObjective` (`fbc-20601`/`-20603`), a `geneProductRef` "
    "(`fbc-20901`/`-20903`) and a `geneProduct` (`fbc-21201`/`-21203`) - all four of which are "
    "reported on the documents of every published version, because the sentence is the same in every "
    "version and the package's element walk asks it of a document the typed walk does not reach. A "
    "`geneProductAssociation` is the one class whose core half (`fbc-20801`) is not reported, so its "
    "stray core attributes are answered with `fbc-20803`. The six elements of the "
    "Version 3 appendix this crate has no element table for (the four user-defined-constraint "
    "classes, `listOfKeyValuePairs` - whose attribute set is the two rules `fbc-201508` and "
    "`fbc-21509` - and `keyValuePair`) and the Version 1 and Version 2 `fbc:fluxBound` (`fbc-20403`) "
    "have no row, because a row would police half a sentence. The package's value rules reach "
    "the documents of every published version of the package, except the rules the document's "
    "own version leaves out - Flux Balance Constraints Version 3 retires `fbc-20202`, "
    "`fbc-20203`, `fbc-20205` and `fbc-20302` - so the one value rule the package states in "
    "Version 3 alone, `fbc-20304` (a species' `fbc:charge` is a `double` there and an integer in "
    "Version 1 and Version 2), is still checked on the documents that bind Version 3 only, the "
    "version whose appendix states it, and the same reach is what the package's cross-element "
    "rules (the `fbc:strict` family, `fbc-20705`, `fbc-20706` and `fbc-20908`) have: each of them "
    "is one sentence in every version, so each is reported on the documents of every version while "
    "the typed content model stays with the Version 2 tables. The `fbc-20209` requirement for "
    "`fbc:strict` applies to Version 2 and Version 3 models and is compared in the corpus. "
    "Of the unchecked rules, the largest group is "
    "the Version 3 rules this crate does not model (the user-defined constraints), and the second "
    "is the `..01` core-attribute half of the `geneProductAssociation` class and of the "
    "`listOfGeneProducts` container, which the crate reports under the element's own attribute rule "
    "as the closest available id.",
    ("3", "1", "groups"): "The package has a typed module (`src/groups`), and the rules this crate "
    "checks are the ones a reader of one element can answer (the attributes each class permits and "
    "requires, the content model of each class, the value of `groups:kind` and the syntax of the two "
    "references) plus the five that need a view of the document: the declaration of the package on "
    "the root, the identifier uniqueness the package extends, circular membership, whether a "
    "member's reference names an object of the model, and the `sboTerm` consistency of the lists of "
    "members that reference one object (`groups-20312`, the ontology comparison the corpus's own "
    "documents state). The {missing} that are not checked are the two rules "
    "about the namespace declaration itself and the three whose value is `xs:string` (no parsed "
    "document can violate one). "
    "The corpus agrees rule by rule: the 48 events it expects on the enabled ids are reported, none "
    "of its documents gains a report.",
    ("3", "1", "layout"): "The Layout package has a typed module (`src/layout`) and {implemented} of its rules "
    "are enabled: the attribute sets, the content models, the references every glyph makes into the "
    "model, and the `xsi:type` that decides whether a curve segment is a line or a curve. The "
    "attribute sets are the package's own statement, and the appendix states each class's set in two "
    "rules: its core half (`metaid` and `sboTerm` and no other attribute of the SBML Level 3 Core "
    "namespace, which no class of the package is exempt from) and its Layout half, which one row per "
    "class of the package-attribute table checks (`layout-20204` to `layout-21703`). A further "
    "{partial_ids_are} reported but not enabled: each is emitted by a check whose reports disagree "
    "with the suite's expectations on the corpus, and `VALIDATION.md` names the families. The "
    "{missing} that are not reported are the three rules whose value is `xs:string` (`layout-20306` "
    "for a Layout's `name`, `layout-20912` for a TextGlyph's `text` and `layout-21112` for a "
    "ReferenceGlyph's `role`), which no XML text violates, and the two namespace rules "
    "(`layout-10101`, `layout-10102`), the declaration of the package's own namespace.",
    ("3", "1", "multi"): "The package has a typed module (`src/multi`) and **{implemented} of its rules are "
    "reported**: the element tables decide the attributes, children and containers each class "
    "permits or requires, and a document pass (`src/multi/validation`) decides the rules that need a "
    "second element (identifier uniqueness, reference resolution, the compartment type/instance "
    "split and the composite containers). The rules that are not reported are these four, each "
    "named with its reason in `src/multi/mod.rs`: `multi-10101` and `multi-10102` (the declaration "
    "of the namespace itself), `multi-10303` (an `xs:string` value, which no XML text violates) and "
    "`multi-21215` (the appendix and the suite's document state different conditions; the crate "
    "follows the appendix). "
    "**The {rules} rows counted here are not the appendix's 151**: the LaTeX reader counts the five "
    "rules the source comments out (`multi-20911`, `multi-21001` to `multi-21004`) and does not see "
    "the `\\st` wrapper of six rules that are no rules of the release, so {rules} = {implemented} + 4 + 5 "
    "and 151 = {rules} - 5. The corpus consequence is measured by `scripts/corpus.py check` against "
    "`scripts/full-corpus-baseline/`.",
    ("3", "1", "qual"): "The Qual package has a typed module (`src/qual`) and its structure is "
    "checked: the element tables decide the attributes, children and containers each class permits "
    "or requires, and the per-element rules decide the references (a compartment, a qualitative "
    "species) and the level ranges. {implemented} of its rules are enabled: the 43 a reader of one element "
    "answers - the attribute sets included, one row of the package-attribute table per class - plus "
    "the seven that need a view of the document, of the whole model, or of a formula: the "
    "identifier-union rule `qual-10301`, which the document pass of "
    "`src/qual/validation` reports on the later element of every collision a `qual:id` takes part "
    "in; the `qual:required` trio on the `<sbml>` root (`qual-20101` the attribute must be there, "
    "`qual-20102` its value a boolean, `qual-20103` true when the model has a transition); the "
    "prohibition of the `time` and `delay` csymbols in a function term's formula (`qual-10202`); "
    "the type of a function term's formula (`qual-10201`, which the core formula-type inference "
    "(`src/core/validation/formula_type.rs`) answers); and "
    "the one-assignment rule of `qual-20311`, whose report names the second output that assigns a "
    "species. A class states its two halves in two rules as well, and both are reported for all six of "
    "them: a stray core attribute on a `qualitativeSpecies` is `qual-20301` and a stray Qualitative "
    "Models one is `qual-20303`, and the same pair exists for a `transition` "
    "(`qual-20401`/`-20403`), an `input` (`qual-20501`/`-20503`), an `output` "
    "(`qual-20601`/`-20603`), a `defaultTerm` (`qual-20701`/`-20703`) and a `functionTerm` "
    "(`qual-20801`/`-20803`). A further {partial_are} emitted by a "
    "check whose reports disagree with the suite's expectations on the corpus, and `VALIDATION.md` "
    "names them. The {missing} that are not reported are the two namespace-declaration rules, the "
    "four `xs:string` value rules of `qual:name` that no XML text can violate, and the two rules "
    "that need the logical model the transitions define "
    "(`qual-20413`, `qual-20414`, the level arithmetic of a function term).",
    ("3", "1", "render"): "The Rendering package is modelled as a raw-DOM pass-through only: its "
    "elements are readable and editable and the general structural rules apply, but it has no typed "
    "wrappers and no package-specific validation ({rules} specification rules, zero corpus events).",
    ("3", "1", "req"): "The package has a typed module (`src/req`) and no corpus document binds its "
    "namespace, so nothing here can move the measurable census: the crate's tests and the "
    "specification's own example are the whole of the evidence. Its document is a *draft* - the "
    "checkout holds `sbml-req-draft-2013-05-30.pdf`, \"Version 1 Release 0.5 (Draft)\", and the "
    "schema header says the same - so this row is what the crate implements of a package the SBML "
    "editors have not released. {implemented} of the {rules} rules are checked: the value of `req:required` on "
    "the container, the data type of `req:id` and `req:viableWithoutChange`, the URL space of "
    "`req:changedBy`, the attribute sets and required attributes of the two classes, their content "
    "models, the non-empty container, at most one container on any object, the rule that a "
    "`changedBy` may not name a package the document declares optional, and the identifier "
    "uniqueness the package extends to the `req:id` of the statements (`req-10201`, the shared "
    "identifier-union walk over the core classes and the `changedMath` elements). The {missing} "
    "that are not checked are the two namespace-declaration rules and the two `xs:string` rules "
    "(`req:name` and `req:changedBy`), which no parsed document can violate.",
    ("3", "1", "spatial"): "The Spatial Processes package is modelled as a raw-DOM pass-through only. "
    "The corpus sizes the alternative: 195 of its rule directories hold 777 documents, whose "
    "expectation files name 461 distinct (document, rule) pairs over 451 documents and 182 of the "
    "{rules} ids, so a typing would be element tables and per-rule checks for the ids the corpus "
    "exercises, plus a corpus audit of the 451 documents before the snapshots are re-recorded.",
    ("3", "1", "core"): "The Level 3 Version 1 core is a *delta* over the Version 2 tables, and the "
    "matrix holds the remainder: the {missing} core rules still missing at Version 1 are all one-offs "
    "(`10802`, `20411` - whose rule file states that the rule does not apply in this version - "
    "`20701` and `21004`). The formula-unit rules the Version 1 text states (`10501`, `10503`, "
    "`10511` to `10514`, `10521` to `10524`, `10531` to `10534`, `10541`, `10542`, `10551` and "
    "`10561` to `10565`) are reported by one unit walk per "
    "formula (`src/core/validation/formula_units.rs`), and the unit-reference rules (`20217` to "
    "`20221`, `20507` to `20509`, `20608`) by the declared-unit pass. The expression-typing family the "
    "Version 1 text states (`10209` to `10213`, `10217`, `20305`, `21001`, `21202`) is reported: one "
    "inference answers the value type of a formula (`src/core/validation/formula_type.rs`) and the "
    "rules read it. The whole-model rules of the dependency graphs - the recursive function rule "
    "`20303`, the circular-dependency rule `20906` and the overdetermined-model rule `10601` - are "
    "reported by one graph pass per model (`src/core/validation/dependency_graph.rs`).",
    ("3", "2", "core"): "The Level 3 Version 2 core is the crate's base and the best-covered part, but "
    "the matrix holds {missing} rules that are still missing, all of them one-offs (`10802`, `20701` "
    "and `21004`). The formula-unit rules (`10501`, `10503`, `10511` to `10514`, `10521` to `10524`, "
    "`10531` to `10534`, `10541`, `10542`, `10551` and `10561` to `10565`) are reported by one unit "
    "walk per formula (`src/core/validation/formula_units.rs`). "
    "The whole-model rules of the dependency graphs - the recursive function rule `20303`, the "
    "circular-dependency rules `20906` and `20912` and the overdetermined-model rule `10601` - are "
    "reported by one graph pass per model (`src/core/validation/dependency_graph.rs`).",
}


def load_rows():
    if not MATRIX.is_file():
        sys.exit(f"FAIL: {MATRIX} does not exist; run `scripts/spec_coverage.py` first.")
    with MATRIX.open(newline="", encoding="utf-8") as handle:
        rows = list(csv.DictReader(handle))
    if len(rows) < MIN_ROWS:
        sys.exit(f"FAIL: {MATRIX} has {len(rows)} rows, fewer than the {MIN_ROWS} the page is written for.")
    return rows


def fill_placeholders(note: str, counts: dict[str, int], key: tuple[str, str, str]) -> str:
    """Substitute the row counts of `key` into the placeholders of a gap note.

    A placeholder is a number or, for the counts whose sentence inflects, a phrase of [`PHRASES`].
    Fails rather than guesses: an unknown placeholder name, and a brace the substitution left behind,
    are both errors, so a typo cannot render as a number nobody checked.
    """

    def substitute(match: re.Match) -> str:
        name = match.group(1)
        if name in PHRASES:
            column, one, many = PHRASES[name]
            count = counts.get(column, 0)
            return (one if count == 1 else many).format(n=count)
        if name not in PLACEHOLDERS:
            raise SystemExit(
                f"FAIL: the gap note of {key} names the placeholder {{{name}}}, which is neither a "
                f"count of {sorted(PLACEHOLDERS)} nor a phrase of {sorted(PHRASES)}; a count the "
                f"matrix does not hold stays hand-written prose."
            )
        column = PLACEHOLDERS[name]
        return str(sum(counts.values()) if column is None else counts.get(column, 0))

    filled = re.sub(r"\{([a-z_]+)\}", substitute, note)
    if "{" in filled or "}" in filled:
        raise SystemExit(
            f"FAIL: the gap note of {key} has a brace the substitution did not fill: {filled!r}"
        )
    return filled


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
    out.append(
        "| `partial` | a check or a table a check consults names the id in `src/`, but the rule is "
        "not declared in `validated-rules.txt` |"
    )
    out.append("| `disabled` | the rule is commented out in `validated-rules.txt`, with the reason recorded |")
    out.append("| `missing` | the specification states the rule and this library does not implement it |")
    out.append("| `harness-only` | declared in `validated-rules.txt` but no rule id occurs in `src/` |")
    out.append("| `not-machine-readable` | the level ships no machine-readable rule list, so no per-rule count exists |")
    out.append("")
    out.append(
        "A status is a pointer to where to look, not an estimate of effort: `partial` means \"a "
        "check can name the id\", and one generic check can carry several ids. An id the matrix "
        "calls `partial` is one whose reports the corpus gate does not compare: the comparison is "
        "enabled only where it agrees, and the reason a partial id stays out is in `VALIDATION.md` "
        "or the module page of its package."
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
    out.append(
        "Every status the matrix can hold has a column, so a row's counts always sum to its `rules` "
        "cell; the statuses a package cannot hold print as zero, and `not-machine-readable` is "
        "nonzero only in the Level 1 and Level 2 Version 1 core rows, which the level table above "
        "already places."
    )
    out.append("")
    columns = ["implemented", "partial", "disabled", "missing", "harness-only", "not-machine-readable"]
    out.append("| package | rules | " + " | ".join(f"`{status}`" for status in columns) + " | what the gap is |")
    out.append("| --- | --- | " + " | ".join("---" for _ in columns) + " | --- |")
    for package in packages:
        subset = [row for row in rows if row["package"] == package]
        counts = {status: sum(1 for row in subset if row["status"] == status) for status in columns}
        notes = []
        for (level, version, name), note in sorted(GAPS.items()):
            if name != package:
                continue
            row_subset = [
                row for row in subset if (row["level"], row["version"]) == (level, version)
            ]
            if not row_subset:
                continue
            row_counts = {
                status: sum(1 for row in row_subset if row["status"] == status)
                for status in columns
            }
            notes.append(
                f"Level {level} Version {version}: "
                + fill_placeholders(note, row_counts, (level, version, name))
            )
        note = " ".join(notes) if notes else "No package-specific gap note: the numbers in this row are what the matrix holds."
        cells = " | ".join(str(counts[status]) for status in columns)
        out.append(f"| `{package}` | {len(subset)} | {cells} | {note} |")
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
        "The *counts* a note quotes are the counts of its own row, filled in by this script rather "
        "than written by hand, so a note cannot quote a number the matrix does not hold: the "
        "placeholders are the `implemented`, `partial`, `disabled`, `missing`, `harness-only` and "
        "`not-machine-readable` cells and the row's total. A number that is not a row count - how "
        "many rules one of the note's sentences enumerates, how many events the corpus expects, how "
        "many ids an appendix states - stays hand-written, because it counts something the matrix "
        "does not have a column for."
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
