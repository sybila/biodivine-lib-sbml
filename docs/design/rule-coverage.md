# Rule coverage

What this library implements of the SBML specifications, per level, version and package, with the gaps named.

The file is **generated** from `spec-coverage/rules.csv` by `scripts/gen_rule_coverage_doc.py` and the gate fails when it is stale (`make docs`, `scripts/verify.sh`). The matrix is itself derived from the LaTeX sources of the specification repository by `scripts/spec_coverage.py`, so every number on this page is a count over the specification's own rule list; the only hand-written text is the *What the gap is* column, which is a claim about the library rather than a number. The statuses are the matrix's:

| status | meaning |
| --- | --- |
| `implemented` | the rule is declared in `validated-rules.txt` and its id occurs in `src/` |
| `partial` | the id occurs in `src/` but the rule is not declared in `validated-rules.txt` |
| `disabled` | the rule is commented out in `validated-rules.txt`, with the reason recorded |
| `missing` | the specification states the rule and this library does not implement it |
| `harness-only` | declared in `validated-rules.txt` but no rule id occurs in `src/` |
| `not-machine-readable` | the level ships no machine-readable rule list, so no per-rule count exists |

A status is a pointer to where to look, not an estimate of effort: `partial` means "the id occurs somewhere in the sources", and one generic check can carry several ids.

## In total

| status | rules |
| --- | --- |
| `implemented` | 747 |
| `partial` | 146 |
| `disabled` | 94 |
| `missing` | 1555 |
| `harness-only` | 15 |
| `not-machine-readable` | 4 |
| **all** | **2561** |

## Per level and version

| level | version | `implemented` | `partial` | `disabled` | `missing` | `harness-only` | `not-machine-readable` | rules |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 1 |
| 1 | 2 | 0 | 0 | 0 | 0 | 0 | 1 | 1 |
| 2 | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 1 |
| 2 | 2 | 28 | 4 | 5 | 88 | 2 | 0 | 127 |
| 2 | 3 | 30 | 4 | 6 | 119 | 2 | 0 | 161 |
| 2 | 4 | 31 | 4 | 6 | 120 | 2 | 0 | 163 |
| 2 | 5 | 32 | 4 | 6 | 121 | 3 | 0 | 166 |
| 3 | 1 | 439 | 124 | 38 | 942 | 3 | 1 | 1547 |
| 3 | 2 | 187 | 6 | 33 | 165 | 3 | 0 | 394 |

## Per package, with the gap named

| package | rules | `implemented` | `partial` | `missing` | what the gap is |
| --- | --- | --- | --- | --- | --- |
| `arrays` | 1 | 0 | 0 | 0 | Level 3 Version 1: While no document of the corpus binds the Arrays package, its rules stay unimplemented; the package's content is readable and editable through the raw XML layer. |
| `comp` | 199 | 118 | 0 | 81 | Level 3 Version 1: The package has a typed module (`src/comp`), and the rules this crate checks are the ones a reader of one element can answer: the set of attributes each class permits, the attributes each class requires, the data type of every attribute the package defines (reported under the package's own ids), the content model of every class (the child a class permits, the child it permits at most once and the container it must not leave empty), the single target each pointing class must name, and the resolution of a submodel's `comp:modelRef`. The rest are not checked: three data-type rules are about values no XML document can violate (`xs:string` and `xs:anyURI`), one rule is commented out in the released appendix, and the flattening rules need a composed model rather than a document. Level 3 Version 2: See the Level 3 Version 1 note: the crate's tables for the package describe Version 1, and this checkout ships no Version 2 schema to extend them from. |
| `core` | 1104 | 325 | 28 | 696 | Level 1 Version 1: Level 1 ships no machine-readable rule list (schema and released PDF only), so the matrix can only say that the rules exist. The crate reads Level 1 documents and reports that their level is not modelled (`unmodelled-level`); it does not validate them. Level 1 Version 2: As Level 1 Version 1: no machine-readable rule list, so no per-rule coverage. Level 2 Version 1: As Level 1: Level 2 Version 1 ships no machine-readable rule list. Level 3 Version 1: The Level 3 Version 1 core is a *delta* over the Version 2 tables, and the audit enumerated the remainder: 123 core rules are still missing at Version 1, including the expression-typing family that needs the typed MathML tree. Level 3 Version 2: The Level 3 Version 2 core is the crate's base and the best-covered part, but the audit enumerated 127 rules that are still missing, most of them the unit-consistency and circular-dependency families that need a whole-model view. |
| `distrib` | 52 | 46 | 0 | 0 | Level 3 Version 1: The package has a typed module (`src/distrib`), and the rules this crate reports under their own ids are the ones a reader of one element can answer: the attributes and children each class permits, the required `distrib:type`, the data types and value spaces of the attributes the package defines, the identifier space of the package, the arity of the twelve distribution symbols the package adds to the MathML subset, the references a statistic makes into the model, the attribute and child sets of each kind of statistic, and the uniqueness of the measures of one uncertainty. Five rules are not reported: the two about the namespace declaration itself, the two whose value is `xs:string`, and one whose appendix sentence duplicates another rule's. `distrib-10205` is checked as the core rule 10205 states it (the package widens its permitted `definitionURL` values) and is reported under `10205`. No document of the corpus binds the package. The crate implements the released specification (Version 1 Release 1, 2 April 2020) and, beside it, the two legacy classes of the RelaxNG schema draft in the same directory (Version 0.14, March 2015), which describe a different element set; `src/distrib` says which accessor belongs to which shape. |
| `dyn` | 100 | 50 | 0 | 0 | Level 3 Version 1: The package has a typed module (`src/dyn`) and 24 of its 50 rules are reported: the attribute sets, the content models, the value spaces of `dyn:spatialIndex` and `dyn:variable`, the two references of a `dynElement` and the parameter a spatial component names. The 26 that no id reports are the two namespace rules, the 19 consistency rules (the 18 CBO recommendations and the order of a compartment's `spatialIndex` values), the `xs:anyURI` rule about the term's syntax, two rules whose sentences grant a permission no document can violate, one rule that states a meaning rather than a constraint, and the borrowed `comp-20101`. That id is the one the two rows of this table count as `implemented` at both versions: the appendix reuses it for the rule about `dyn:cboTerm`, and the crate reports it for the comp rule, not for the dyn one, so the count is an artefact of a shared id in a draft text. The package itself is a draft (Version 1 Release 0.1 XX Oct 2014) and no document of the corpus binds it, so `src/dyn` says which documents its rules are checked against. Level 3 Version 2: See the Level 3 Version 1 note: the appendix is the same 50 ids at both levels, and the checkout has no Version 2 schema and no Version 2 namespace. |
| `fbc` | 109 | 4 | 32 | 72 | Level 3 Version 1: The FBC package has a typed module and 20 of its rules are enabled, but the remaining bar rules (the ones that unlock the most documents) are not implemented; the report names the cut point of that work. |
| `groups` | 32 | 26 | 0 | 6 | Level 3 Version 1: The package has a typed module (`src/groups`), and the rules this crate checks are the ones a reader of one element can answer (the attributes each class permits and requires, the content model of each class, the value of `groups:kind` and the syntax of the two references) plus the four that need a view of the document: the declaration of the package on the root, the identifier uniqueness the package extends, circular membership, and whether a member's reference names an object of the model. The six that are not checked are the two rules about the namespace declaration itself, the three whose value is `xs:string` (the crate's only string matcher is the known false positive of core rule 10312) and the one consistency rule. The corpus agrees rule by rule: the 43 events it expects on the enabled ids are reported, none of its documents gains a report, and the five `groups-20312` events of the consistency rule stay missed. |
| `layout` | 145 | 3 | 61 | 81 | Level 3 Version 1: The Layout package has a typed module (the glyphs, the curve segments, the bounding boxes) and its structural rules are checked, but many of its layout-geometry rules are not implemented. |
| `multi` | 156 | 147 | 0 | 9 | Level 3 Version 1: The package has a typed module (`src/multi`) and **147 of its rules are reported**: the element tables decide the attributes, children and containers each class permits or requires, and a document pass (`src/multi/validation`) decides the rules that need a second element (identifier uniqueness, reference resolution, the compartment type/instance split and the composite containers). Four are not reported, and `src/multi/mod.rs` names each with its reason: `multi-10101` and `multi-10102` (the declaration of the namespace itself), `multi-10303` (an `xs:string` value, which no XML text violates) and `multi-21215` (the appendix and the suite's document state different conditions; the crate follows the appendix). **The 156 rows counted here are not the appendix's 151**: the LaTeX reader counts the five rules the source comments out (`multi-20911`, `multi-21001` to `multi-21004`) and does not see the `\st{...}` wrapper of six rules that are no rules of the release, so 156 = 147 + 4 + 5 and 151 = 156 - 5. The corpus consequence is measured by `scripts/full_corpus_parity.sh` against `scripts/full-corpus-baseline/`. |
| `qual` | 72 | 16 | 25 | 31 | Level 3 Version 1: The Qual package has a typed module and its transition/term structure is checked; the rules about the *values* of a qualitative model (the level ranges and the term semantics) are partly implemented. |
| `render` | 238 | 0 | 0 | 238 | Level 3 Version 1: The Rendering package is modelled as a raw-DOM pass-through only: its elements are readable and editable and the general structural rules apply, but it has no typed wrappers and no package-specific validation (238 specification rules, zero corpus events). |
| `req` | 17 | 12 | 0 | 5 | Level 3 Version 1: The package has a typed module (`src/req`) and no corpus document binds its namespace, so nothing here can move the measurable census: the crate's tests and the specification's own example are the whole of the evidence. Its document is a *draft* - the checkout holds `sbml-req-draft-2013-05-30.pdf`, "Version 1 Release 0.5 (Draft)", and the schema header says the same - so this row is what the crate implements of a package the SBML editors have not released. Twelve of the 17 rules are checked: the value of `req:required` on the container, the data type of `req:id` and `req:viableWithoutChange`, the URL space of `req:changedBy`, the attribute sets and required attributes of the two classes, their content models, the non-empty container, at most one container on any object, and the rule that a `changedBy` may not name a package the document declares optional. The five that are not checked are the two namespace-declaration rules, the two `xs:string` rules and one identifier rule; `src/req` names what a later batch would need for the last of them. |
| `spatial` | 336 | 0 | 0 | 336 | Level 3 Version 1: The Spatial Processes package is modelled as a raw-DOM pass-through only. The report sizes the alternative: 37% of its 461 in-scope corpus events are table-shaped (212 rules, ~1,600 lines of table) and 63% need one function per rule (123 rules), plus a review of the 451 affected documents. |

## How to read the gap notes

A named gap is a *decision*, not an oversight, wherever the note says so: the Rendering and Spatial Processes packages are modelled as raw-DOM pass-through only (their elements are readable and editable through the generic XML layer, with namespace handling and the general structural rules applied) because the budget of this library goes to the packages that models actually exercise. The note records the size of the alternative so the decision can be revisited with numbers instead of impressions. The same applies to a package the corpus never binds: its rules are standard-completeness work that cannot move the syntactic test suite, and the note says so.

Everything else is a plain gap. The per-rule detail is in `spec-coverage/rules.csv` (one row per rule, with the status and the file it was derived from) and `spec-coverage/coverage.md` (the same table without the notes); the measured consequences for the syntactic test suite are in `VALIDATION.md`.
