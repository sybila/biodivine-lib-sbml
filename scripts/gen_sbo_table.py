#!/usr/bin/env python3
"""Generate `src/constants/sbo.rs`, the Systems Biology Ontology parent table.

The table holds every term of an SBO ontology file with its direct parents, which is what the
rules that compare two `sboTerm` values need: rule `groups-20312` asks whether the two terms a
document writes on two `listOfMembers` objects that reference the same object are *consistent*,
and consistency is a statement about the ontology's `is_a` hierarchy (two terms are consistent
when their ancestry, each with itself, meets outside the ontology's root term).

Usage:

    python3 scripts/gen_sbo_table.py --obo SBO_OBO.obo            # write the table
    python3 scripts/gen_sbo_table.py --obo SBO_OBO.obo --check    # compare with the committed file

The ontology file itself is not committed (it is a download, not a source of this repository),
so the generated file carries the attribution the licence of the ontology requires, the version
the file states, and a hash of its content in place of a source commit. `--check` regenerates
the table in memory and compares it with the committed file, which is what the verification
gate runs; the gate skips when the ontology file is absent, as the specification gates skip
when the specification checkout is absent.
"""

import argparse
import hashlib
import re
import sys

OUT_PATH = "src/constants/sbo.rs"

TERM_RE = re.compile(r"^id:\s+(SBO:\d+)\s*$")
PARENT_RE = re.compile(r"^is_a:\s+(SBO:\d+)")


def parse_obo(path):
    """Read an OBO file and return the (term, parents) pairs, in file order.

    A `[Term]` block starts a term; only the `id` and `is_a` lines matter. A term with no `is_a`
    line has no parents. Other block types (`[Typedef]` and the like) are ignored, and a term
    whose id is not an `SBO:` identifier is ignored with it.
    """
    terms = []
    current = None
    with open(path, encoding="utf-8") as handle:
        for line in handle:
            line = line.rstrip("\n")
            if line.startswith("["):
                if current is not None:
                    terms.append(current)
                current = None
                continue
            match = TERM_RE.match(line)
            if match:
                current = (match.group(1), [])
                continue
            if current is None:
                continue
            match = PARENT_RE.match(line)
            if match:
                current[1].append(match.group(1))
    if current is not None:
        terms.append(current)
    return terms


def ontology_version(terms_file_text):
    """The version the ontology file states, for the attribution of the generated file."""
    match = re.search(r'property_value:\s*owl:versionInfo\s*"([^"]+)"', terms_file_text)
    if match:
        return match.group(1)
    match = re.search(r"^data-version:\s*(\S+)", terms_file_text, re.M)
    return match.group(1) if match else "unknown"


def generate(obo_path):
    """Return the content of the generated Rust file for one ontology file."""
    with open(obo_path, encoding="utf-8") as handle:
        text = handle.read()
    terms = parse_obo(obo_path)
    if not terms:
        sys.exit(f"error: {obo_path} holds no SBO terms")
    ids = [term_id for term_id, _parents in terms]
    duplicates = {i for i in ids if ids.count(i) > 1}
    if duplicates:
        sys.exit(f"error: the ontology file repeats terms: {sorted(duplicates)}")
    unknown_parents = {
        parent
        for _term_id, parents in terms
        for parent in parents
        if parent not in ids
    }
    if unknown_parents:
        sys.exit(f"error: the ontology file names unknown parents: {sorted(unknown_parents)}")
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    version = ontology_version(text)

    ordered = sorted(terms)
    rows = []
    for term_id, parents in ordered:
        parents = ", ".join(f'"{parent}"' for parent in sorted(parents))
        rows.append(f'    SboTerm {{ id: "{term_id}", parents: &[{parents}] }},')
    rows_text = "\n".join(rows)

    return f"""\
//! The terms of the Systems Biology Ontology and their parents.
//!
//! GENERATED FILE - DO NOT EDIT. Regenerate it with
//! `python3 scripts/gen_sbo_table.py --obo <the ontology file>`, and never by hand: the
//! verification gate compares this file with what the script produces from the ontology file.
//!
//! # The source, and its licence
//!
//! The table is generated from the Systems Biology Ontology, <https://www.ebi.ac.uk/sbo/>,
//! version {version}. The ontology is licensed under the Artistic License 2.0; this file carries
//! the term identifiers and the `is_a` links the ontology states, which is the whole of what the
//! crate reads from it. The ontology file is a download and not a source of this repository, so
//! it is not committed; the content hash below stands in for a source commit and identifies the
//! exact file this table was generated from:
//!
//! ```text
//! sha256 {digest}
//! ```
//!
//! # What the table holds, and what it is for
//!
//! One row per term, in the order of the term identifiers: the identifier and the identifiers of
//! its direct `is_a` parents, sorted. A term may have several parents (the ontology allows it),
//! and a term with no `is_a` line has none.
//!
//! The rules that read the table compare two `sboTerm` values a document writes. Rule
//! `groups-20312` is the one today: two `listOfMembers` objects that reference the same object
//! should carry consistent `sboTerm` values, and two values are consistent when their ancestry -
//! each term with itself, following `is_a` in both directions - meets in a term other than the
//! ontology's root (`SBO:0000000`), so that two terms of different branches of the ontology are
//! not consistent while a term and its descendant are. A term the table does not hold is not
//! compared: the crate reports nothing about a value it cannot place in the ontology, which is
//! the crate's rule that an unknown fact is reported nowhere.

/// One term of the ontology: its identifier and its direct parents.
pub(crate) struct SboTerm {{
    /// The identifier of the term, as a document writes it (`SBO:0000003`).
    pub(crate) id: &'static str,
    /// The identifiers of the term's direct `is_a` parents, sorted, empty for a term with none.
    pub(crate) parents: &'static [&'static str],
}}

/// Every term of the ontology, ordered by identifier.
///
/// The order is what makes [`sbo_term`] a binary search.
pub(crate) static SBO_TERMS: &[SboTerm] = &[
{rows_text}
];

/// The row of the term `id`, if the ontology holds it.
///
/// The search is the binary search the ordered table allows; a document writes one `sboTerm` per
/// element, so a scan would be invisible, and the table is the one place the crate keeps data
/// whose size a tool can move.
pub(crate) fn sbo_term(id: &str) -> Option<&'static SboTerm> {{
    SBO_TERMS
        .binary_search_by(|term| term.id.cmp(id))
        .ok()
        .map(|index| &SBO_TERMS[index])
}}

#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn the_table_is_ordered_and_unique() {{
        let ids: Vec<&str> = SBO_TERMS.iter().map(|term| term.id).collect();
        let mut sorted = ids.clone();
        sorted.sort_unstable();
        assert_eq!(ids, sorted, "the rows must stay in the order of the identifiers");
        let unique: std::collections::BTreeSet<&str> = ids.iter().copied().collect();
        assert_eq!(unique.len(), ids.len(), "no term may appear twice");
    }}

    #[test]
    fn every_parent_is_a_term_of_the_table() {{
        for term in SBO_TERMS {{
            for parent in term.parents {{
                assert!(
                    sbo_term(parent).is_some(),
                    "{{}} names the parent {{}}, which the table does not hold",
                    term.id,
                    parent
                );
            }}
        }}
    }}

    #[test]
    fn the_root_is_present_and_childless() {{
        // The root of the ontology is a term like any other; the rules that read the table treat
        // it as the bottom of the hierarchy, which the table itself does not state.
        let root = sbo_term("SBO:0000000").expect("the ontology holds its root");
        assert!(root.parents.is_empty());
    }}

    #[test]
    fn a_known_term_finds_its_parents() {{
        // The two terms of the corpus's groups-20312 documents, which pin the shape of the data
        // the consistency rule reads.
        let participant = sbo_term("SBO:0000003").expect("SBO:0000003");
        assert_eq!(participant.parents, &["SBO:0000000"]);
        let parameter = sbo_term("SBO:0000002").expect("SBO:0000002");
        assert_eq!(parameter.parents, &["SBO:0000545"]);
    }}
}}
"""


def rustfmt(content):
    """Format the generated content with the toolchain's rustfmt.

    The crate's format gate reaches every file of the source tree, and a generated file that the
    gate reformats is a generated file whose `--check` comparison fails the moment the gate runs:
    the committed table is what the script produces *after* rustfmt, so the script runs rustfmt
    itself (the toolchain's, which the repository pins) and the comparison is between two
    rustfmt-stable texts.
    """
    import os
    import subprocess
    import tempfile

    with tempfile.NamedTemporaryFile(
        "w", suffix=".rs", delete=False, encoding="utf-8"
    ) as handle:
        handle.write(content)
        path = handle.name
    try:
        subprocess.run(
            ["rustfmt", "--edition", "2021", "--quiet", path], check=True
        )
        with open(path, encoding="utf-8") as handle:
            return handle.read()
    finally:
        os.unlink(path)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--obo", required=True, help="the ontology file to read")
    parser.add_argument(
        "--out",
        default=OUT_PATH,
        help=f"where to write the table (default: {OUT_PATH})",
    )
    parser.add_argument(
        "--check",
        action="store_true",
        help="compare the generated table with the committed file and exit nonzero when stale",
    )
    args = parser.parse_args()

    content = rustfmt(generate(args.obo))
    if args.check:
        try:
            with open(args.out, encoding="utf-8") as handle:
                committed = handle.read()
        except OSError:
            sys.exit(f"error: {args.out} is absent; run the script without --check")
        if committed != content:
            sys.exit(
                f"error: {args.out} is stale; regenerate it with\n"
                f"  python3 scripts/gen_sbo_table.py --obo <the ontology file>"
            )
        print(f"{args.out} is up to date")
        return
    with open(args.out, "w", encoding="utf-8") as handle:
        handle.write(content)
    print(f"wrote {args.out}")


if __name__ == "__main__":
    main()