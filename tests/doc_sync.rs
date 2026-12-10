//! The documentation gates: the pages and the front page, held to the files that own their claims.
//!
//! Three families of claims in this repository have no compiler between them and their sources.
//! The design pages (`docs/design/specification.md`, `docs/design/decisions.md`) state numbers
//! that are derivable from artifacts the repository ships or records - the coverage matrix, the
//! rule table, the recorded corpus baseline, the shape of `src/lib.rs` - and `README.md` shows a
//! program and an install recipe that must stay the example and the manifest they say they are. A
//! change to an artifact without the page, or a change to the README block without the example,
//! fails `cargo test` here instead of shipping a stale claim (ledger #185 and #189). The third
//! family is the prose that quotes an artifact in a second unit or a second scope: the coverage
//! matrix's ids versus its rows (`VALIDATION.md`, ledger #191), the crate root's `#[cfg(doc)]`
//! import block against the links the documentation makes of it (ledger #193), and the package
//! coverage page's section prose against its own table (ledger #185's routed check).
//!
//! The target is an integration target and not a module of `src/documentation/tests.rs` because it
//! needs nothing private - `RuleSet::CORE` is the public rule table - and reads material that does
//! not ship (the examples, the recorded corpus baseline). `docs/design/decisions.md` (D10) states
//! the rule that puts a test here. Keeping the gates here rather than in the shipped library tests
//! is also what holds the unpacked crate's recorded test tallies (`docs/design/decisions.md` D11)
//! at their values: a new documentation gate moves this file's count, not the 680.
//!
//! The claims that no command re-derives - the specification's rule-id total, the unpacked
//! crate's test tallies, the compressed size of the shipped data files - are deliberately not
//! pinned here: the pages state them with the measurement that produced them, which is the same
//! stance `VALIDATION.md` takes. `AGENTS.md` names the split.

use biodivine_lib_sbml::RuleSet;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// The crate root: every path this file reads is relative to it.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn read(relative: &str) -> String {
    std::fs::read_to_string(root().join(relative))
        .unwrap_or_else(|error| panic!("cannot read `{relative}`: {error}"))
}

/// A text with its line breaks folded away, so a sentence can be searched for across the wraps of
/// the file (the device `src/documentation/tests.rs` uses for the same pages).
fn folded(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Every fenced block of `lang` in a markdown document, as the text between the fence lines.
fn fenced_blocks(text: &str, lang: &str) -> Vec<String> {
    let open = format!("```{lang}");
    let mut blocks = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if line.trim_end() == open {
            let mut block = String::new();
            for line in lines.by_ref() {
                if line.trim_end() == "```" {
                    break;
                }
                block.push_str(line);
                block.push('\n');
            }
            blocks.push(block);
        }
    }
    blocks
}

/// The rows of the coverage matrix for one package and level, as `(rule id, kind, status)`.
///
/// The parse is the plain comma split of `src/documentation/tests.rs`'s own `matrix_rows`: the
/// note column is the last one and the only one that quotes, and the six columns this file reads
/// all precede it, so a comma inside a note cannot misalign them.
fn matrix_rows(package: &str, level: &str, version: &str) -> Vec<(String, String, String)> {
    let text = read("spec-coverage/rules.csv");
    let mut lines = text.lines();
    let header = lines.next().expect("the matrix has a header row");
    let columns = header
        .split(',')
        .map(|it| it.trim().trim_matches('"'))
        .collect::<Vec<_>>();
    let index = |name: &str| {
        columns
            .iter()
            .position(|it| *it == name)
            .unwrap_or_else(|| panic!("the matrix has a `{name}` column"))
    };
    let (level_col, version_col, package_col, id_col, kind_col, status_col) = (
        index("level"),
        index("version"),
        index("package"),
        index("rule_id"),
        index("kind"),
        index("status"),
    );
    lines
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| {
            let cells = line
                .split(',')
                .map(|it| it.trim().trim_matches('"'))
                .collect::<Vec<_>>();
            (cells[level_col] == level
                && cells[version_col] == version
                && cells[package_col] == package)
                .then(|| {
                    (
                        cells[id_col].to_string(),
                        cells[kind_col].to_string(),
                        cells[status_col].to_string(),
                    )
                })
        })
        .collect()
}

/// The text between `prefix` and the first `suffix`.
///
/// A page that does not state the claim fails here rather than skipping: the claim a check cannot
/// read is the one that could ship stale. The result is a span, not a number - the tests below
/// split it where a claim states two numbers in one phrase.
fn between<'a>(text: &'a str, prefix: &str, suffix: &str, claim: &str) -> &'a str {
    let start = text
        .find(prefix)
        .unwrap_or_else(|| panic!("{claim}: the page does not contain `{prefix}`"))
        + prefix.len();
    let rest = &text[start..];
    let end = rest
        .find(suffix)
        .unwrap_or_else(|| panic!("{claim}: no `{suffix}` after `{prefix}`"));
    rest[..end].trim()
}

/// A span that is a single integer, spaces included (`2 501` is 2501).
fn stated_number(span: &str, claim: &str) -> usize {
    span.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .parse()
        .unwrap_or_else(|_| panic!("{claim}: `{span}` is not a number"))
}

/// The README's program is the example, modulo the two documented exemptions.
///
/// The front page shows `examples/basic_example.rs` and says so, so a reader who copies the block
/// and a reader who runs the example must see the same program. The exemptions are counted, so a
/// third difference fails: the example's `//!` header (the front page does not repeat module
/// documentation) and the three comment lines naming the alternative fixtures (annotations about
/// the repository's `test-inputs/`, not part of the program). The count is the exemption list's
/// documentation: an example that grows a line of its own fails here, because the list is no
/// longer the whole difference.
#[test]
fn the_readme_program_is_the_example() {
    let blocks = fenced_blocks(&read("README.md"), "rust");
    assert_eq!(
        blocks.len(),
        1,
        "the README shows {} rust blocks; the gate compares one program",
        blocks.len()
    );
    let block = blocks.into_iter().next().unwrap();

    let example = read("examples/basic_example.rs");
    let mut lines = example.lines().peekable();
    // Exemption 1: the leading `//!` header.
    let mut header = 0;
    while lines.peek().is_some_and(|line| line.starts_with("//!")) {
        header += 1;
        lines.next();
    }
    assert!(header > 0, "the example holds no `//!` header");
    let mut body = String::new();
    // Exemption 2: the comment lines naming the alternative fixtures.
    let mut exempted = 0;
    for line in lines {
        let trimmed = line.trim_start();
        if trimmed.starts_with("// Two other fixtures")
            || trimmed.starts_with("// let doc = Sbml::read_path(\"test-inputs/")
        {
            exempted += 1;
            continue;
        }
        body.push_str(line);
        body.push('\n');
    }
    assert_eq!(
        exempted, 3,
        "the example carries {} lines the README block does not show; the gate documents exactly \
         three (the lead-in comment and the two commented-out fixtures)",
        exempted
    );
    assert_eq!(
        body.trim_end(),
        block.trim_end(),
        "the README's program and `examples/basic_example.rs` differ; the README says the block \
         is also available as the example, so one of the two has to change"
    );
}

/// The README's install block is the manifest's own installation claim.
///
/// The block shows the release requirement and the commented repository fallback; both are claims
/// about `Cargo.toml`. The block is parsed structurally rather than with a general TOML parser:
/// the block is three lines whose shape the README's own text fixes ("Uncomment the second line"),
/// and a parser for a format the block only borrows the syntax of would be machinery the claim
/// does not need. What the parse holds: the table header, the requirement's name and version
/// against the manifest's `version`, the fallback's URL against the manifest's `repository`, and
/// no lines beyond the two the README describes.
#[test]
fn the_readme_install_block_matches_the_manifest() {
    let blocks = fenced_blocks(&read("README.md"), "toml");
    assert_eq!(
        blocks.len(),
        1,
        "the README shows {} toml blocks; the gate parses one install block",
        blocks.len()
    );
    let block = blocks.into_iter().next().unwrap();
    let mut lines = block.lines().map(str::trim).filter(|line| !line.is_empty());

    assert_eq!(
        lines.next(),
        Some("[dependencies]"),
        "the install block does not open with `[dependencies]`"
    );
    let requirement = lines
        .next()
        .unwrap_or_else(|| panic!("the install block holds no dependency line"));
    let (name, version) = requirement.split_once(" = ").unwrap_or_else(|| {
        panic!("the dependency line is not `name = \"version\"`: `{requirement}`")
    });
    assert_eq!(
        name.trim(),
        "biodivine-lib-sbml",
        "the install block's dependency line names `{}`, not the crate",
        name.trim()
    );
    let version = version.trim().trim_matches('"');
    let alternate = lines
        .next()
        .unwrap_or_else(|| panic!("the install block holds no commented repository line"));
    assert!(
        alternate.starts_with('#'),
        "the install block's second line must be the commented repository fallback: `{alternate}`"
    );
    let url = alternate
        .split_once("git = \"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(url, _)| url)
        .unwrap_or_else(|| {
            panic!("the commented line does not name a `git = \"...\"` URL: `{alternate}`")
        });
    assert_eq!(
        lines.next(),
        None,
        "the install block carries lines beyond the two the README's text describes"
    );

    // The manifest's side of the same claim.
    let manifest = read("Cargo.toml");
    let stated_version = manifest
        .lines()
        .find_map(|line| {
            line.strip_prefix("version = \"")
                .and_then(|rest| rest.split_once('"').map(|(v, _)| v))
        })
        .unwrap_or_else(|| panic!("Cargo.toml states no `version`"));
    let repository = manifest
        .lines()
        .find_map(|line| {
            line.strip_prefix("repository = \"")
                .and_then(|rest| rest.split_once('"').map(|(v, _)| v))
        })
        .unwrap_or_else(|| panic!("Cargo.toml states no `repository`"));
    assert_eq!(
        version, stated_version,
        "the README installs `{version}` but the manifest declares `{stated_version}`"
    );
    assert_eq!(
        url, repository,
        "the README's commented fallback points at `{url}` but the manifest's repository is \
         `{repository}`"
    );
}

/// The specification page's core rule counts are the matrix's counts.
///
/// The page tells a reader how much of the Level 3 Version 2 core the crate reports, as
/// `<implemented> of the <total> core rules of Level 3 Version 2`; both numbers are re-derived
/// here from `spec-coverage/rules.csv` (every validation rule the matrix does not call
/// `implemented` is part of the total). This is the claim ledger #185 was filed for: the sentence
/// had drifted once (125 for 135) before the guard existed.
#[test]
fn the_specification_page_core_counts_are_the_matrix_counts() {
    let rows = matrix_rows("core", "3", "2");
    let validation = rows
        .iter()
        .filter(|it| it.1 == "validation")
        .collect::<Vec<_>>();
    assert!(
        !validation.is_empty(),
        "the matrix holds no Level 3 Version 2 core rules of kind `validation`"
    );
    let implemented = validation.iter().filter(|it| it.2 == "implemented").count();
    let total = validation.len();

    let page = folded(&read("docs/design/specification.md"));
    let span = between(
        &page,
        "lists as `implemented`: ",
        " core rules of Level 3 Version 2",
        "the specification page's core rule counts",
    );
    let (stated_implemented, stated_total) = span.split_once(" of the ").unwrap_or_else(|| {
        panic!("the page's core rule counts are not `<n> of the <m>`: `{span}`")
    });
    let stated_implemented = stated_number(stated_implemented, "the page's implemented count");
    let stated_total = stated_number(stated_total, "the page's total count");
    assert_eq!(
        stated_implemented, implemented,
        "the specification page states {} implemented core rules; the matrix holds {}",
        stated_implemented, implemented
    );
    assert_eq!(
        stated_total, total,
        "the specification page states {} core rules of Level 3 Version 2; the matrix holds {}",
        stated_total, total
    );
}

/// The specification page's package ratio is the crate's numbers.
///
/// The page's example - `comp` "reports 59 of its 101 rules" and "groups the other 42" - is the
/// shape a reader takes from the page for every package, so both sides are re-derived: the
/// reported count from the rule table (`RuleSet::CORE`, the public form of the ids a check can
/// emit) and the rule count from the matrix's Level 3 Version 1 rows for the package.
#[test]
fn the_specification_page_comp_ratio_is_the_crate_numbers() {
    let reported = RuleSet::CORE
        .rules()
        .iter()
        .filter(|it| it.id.starts_with("comp-"))
        .count();
    let rules = matrix_rows("comp", "3", "1").len();
    assert!(
        reported <= rules,
        "the rule table holds {reported} `comp-` ids but the matrix holds {rules} comp rules"
    );

    let page = folded(&read("docs/design/specification.md"));
    let span = between(
        &page,
        "`comp`, for example, reports ",
        " rules",
        "the specification page's comp ratio",
    );
    let (stated_reported, stated_rules) = span
        .split_once(" of its ")
        .unwrap_or_else(|| panic!("the page's comp ratio is not `<n> of its <m>`: `{span}`"));
    let stated_reported = stated_number(stated_reported, "the page's reported comp count");
    let stated_rules = stated_number(stated_rules, "the page's total comp count");
    let stated_other = stated_number(
        between(
            &page,
            "groups the other ",
            " by",
            "the specification page's unchecked comp count",
        ),
        "the page's unchecked comp count",
    );
    assert_eq!(
        (stated_reported, stated_rules, stated_other),
        (reported, rules, rules - reported),
        "the specification page says comp reports {} of its {} rules and groups the other {}, \
         while the rule table holds {reported} ids and the matrix {rules} rules",
        stated_reported,
        stated_rules,
        stated_other
    );
}

/// The decisions page's rule-id count is the rule table's.
///
/// D2 states the size of the rule table as a number next to the command that counts it; the number
/// is re-derived here from `RuleSet::CORE`, the public form of the table. The companion number in
/// the same sentence (the specification's rule-id total) needs the specification checkout and is
/// not pinned; the sentence attributes it to `scripts/check_rule_ids.py`, which is the page's own
/// stance that a number names its measurement.
#[test]
fn the_decisions_page_rule_id_count_is_the_rule_table() {
    let page = folded(&read("docs/design/decisions.md"));
    let stated = stated_number(
        between(
            &page,
            "`RuleDescriptor`, ",
            " rule ids",
            "the decisions page's rule-table size",
        ),
        "the decisions page's rule-table size",
    );
    assert_eq!(
        stated,
        RuleSet::CORE.len(),
        "the decisions page states {} rule ids; the rule table holds {}",
        stated,
        RuleSet::CORE.len()
    );
}

/// The decisions page's baseline counts are the recorded corpus file's.
///
/// M3 states that the recorded corpus baseline carries 170 `not-validated` notes over 170
/// documents and prints the command that sums the first figure; the test recomputes both - the
/// sum of the count column and the number of distinct documents - from
/// `scripts/full-corpus-baseline/test_suite_issues.txt.sorted`, the file the command reads.
#[test]
fn the_decisions_page_baseline_counts_are_the_recorded_file() {
    let text = read("scripts/full-corpus-baseline/test_suite_issues.txt.sorted");
    let mut issues = 0usize;
    let mut documents = HashSet::new();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let mut fields = line.split('|');
        let count_and_document = fields
            .next()
            .unwrap_or_else(|| panic!("a baseline line has no count-and-document field: `{line}`"));
        let rule = fields
            .next()
            .unwrap_or_else(|| panic!("a baseline line has no rule field: `{line}`"));
        assert!(
            fields.next().is_some(),
            "a baseline line has no severity field: `{line}`"
        );
        if rule == "not-validated" {
            let mut words = count_and_document.split_whitespace();
            let count = words
                .next()
                .unwrap_or_else(|| panic!("a baseline line has no count: `{line}`"))
                .parse::<usize>()
                .unwrap_or_else(|_| panic!("a baseline count is not a number: `{line}`"));
            let document = words
                .next()
                .unwrap_or_else(|| panic!("a baseline line has no document: `{line}`"));
            issues += count;
            documents.insert(document);
        }
    }
    assert!(
        !documents.is_empty(),
        "the recorded baseline holds no `not-validated` line at all"
    );

    let page = folded(&read("docs/design/decisions.md"));
    let stated_issues = stated_number(
        between(
            &page,
            "the whole corpus carries **",
            "** of them over **",
            "the decisions page's baseline note count",
        ),
        "the decisions page's baseline note count",
    );
    let stated_documents = stated_number(
        between(
            &page,
            "** of them over **",
            "** documents",
            "the decisions page's baseline document count",
        ),
        "the decisions page's baseline document count",
    );
    assert_eq!(
        (stated_issues, stated_documents),
        (issues, documents.len()),
        "the decisions page states {} notes over {} documents; the recorded baseline holds {} \
         notes over {} documents",
        stated_issues,
        stated_documents,
        issues,
        documents.len()
    );
}

/// The decisions page's crate-root shape is the file's.
///
/// D13 states how much of `src/lib.rs` the root test module holds, and prints the two commands
/// that measure it; the test runs the measurements - the file's line count and the line `mod
/// tests {` sits on - and holds the page's three figures to them, the percentage rounded to one
/// decimal as the page states it.
#[test]
fn the_decisions_page_crate_root_shape_is_the_file() {
    let lib = read("src/lib.rs");
    let total = lib.lines().count();
    let start = lib
        .lines()
        .position(|line| line.trim_end() == "mod tests {")
        .map(|index| index + 1)
        .unwrap_or_else(|| panic!("src/lib.rs holds no top-level `mod tests {{`"));
    let block = total - start + 1;
    let percent = (block as f64 / total as f64 * 100.0 * 10.0).round() / 10.0;

    let page = folded(&read("docs/design/decisions.md"));
    let span = between(
        &page,
        "which holds ",
        " % of it",
        "the decisions page's crate-root shape",
    );
    let (stated_block, span) = span.split_once(" of the file's ").unwrap_or_else(|| {
        panic!("the page's crate-root shape is not `<a> of the file's <b>`: `{span}`")
    });
    let (stated_total, stated_percent) = span
        .split_once(" lines - ")
        .unwrap_or_else(|| panic!("the page's crate-root shape has no ` lines - `: `{span}`"));
    let stated_block = stated_number(stated_block, "the page's test-module line count");
    let stated_total = stated_number(stated_total, "the page's crate-root line count");
    let stated_percent = stated_percent.trim().parse::<f64>().unwrap_or_else(|_| {
        panic!("the page's test-module share is not a number: `{stated_percent}`")
    });
    assert_eq!(
        (stated_block, stated_total, stated_percent),
        (block, total, percent),
        "the decisions page says the root test module holds {} of the file's {} lines - {} % of \
         it; the file holds {} of {} lines",
        stated_block,
        stated_total,
        stated_percent,
        block,
        total
    );
}

/// The validation page's id-versus-row pairing is the matrix's.
///
/// `VALIDATION.md`'s comparison-set table states the documented-disabled rules as **ids** (the
/// `#` lines of `validated-rules.txt`), while the generated rule coverage page states the same
/// rules as matrix **rows** - two units, and the paragraph after the table says so and gives the
/// pairing (ledger #191, NEW-3). The test re-derives both units from `spec-coverage/rules.csv` and
/// holds the page to them: the id count and the id list itself (against both the matrix's distinct
/// disabled ids and `validated-rules.txt`'s `#` lines), the number of ids that occupy more than one
/// row, and the four-status sum against the matrix's total.
#[test]
fn the_validation_page_id_row_pairing_is_the_matrix() {
    // The matrix side: the rows of every status, as ids. The plain comma split is safe here for
    // the same reason `matrix_rows` documents it: the note column is last and the only quoted one,
    // and both columns this test reads precede it.
    let text = read("spec-coverage/rules.csv");
    let mut lines = text.lines();
    let header = lines.next().expect("the matrix has a header row");
    let columns = header
        .split(',')
        .map(|it| it.trim().trim_matches('"'))
        .collect::<Vec<_>>();
    let index = |name: &str| {
        columns
            .iter()
            .position(|it| *it == name)
            .unwrap_or_else(|| panic!("the matrix has a `{name}` column"))
    };
    let (id_col, status_col) = (index("rule_id"), index("status"));
    let mut rows_by_status: std::collections::BTreeMap<&str, Vec<String>> = Default::default();
    let mut total_rows = 0usize;
    for line in lines.filter(|line| !line.trim().is_empty()) {
        let cells = line
            .split(',')
            .map(|it| it.trim().trim_matches('"'))
            .collect::<Vec<_>>();
        rows_by_status
            .entry(cells[status_col])
            .or_default()
            .push(cells[id_col].to_string());
        total_rows += 1;
    }
    let rows_of = |status: &str| rows_by_status.get(status).map_or(0, Vec::len);
    let id_set_of = |status: &str| {
        rows_by_status
            .get(status)
            .map(|ids| ids.iter().map(String::as_str).collect::<HashSet<_>>())
            .unwrap_or_default()
    };
    let mut disabled_counts: std::collections::HashMap<&str, usize> = Default::default();
    for id in rows_by_status
        .get("disabled")
        .expect("the matrix holds no `disabled` row")
    {
        *disabled_counts.entry(id.as_str()).or_default() += 1;
    }
    let disabled_multi = disabled_counts.values().filter(|count| **count > 1).count();

    // `validated-rules.txt`'s `#` lines are the other artifact the pair lives in: the page's id
    // list is their count, and the two id sets are the same set.
    let txt = read("validated-rules.txt");
    let hash_ids = txt
        .lines()
        .filter_map(|line| line.strip_prefix('#'))
        .map(|rest| rest.trim())
        .filter(|id| {
            !id.is_empty()
                && id
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        })
        .collect::<HashSet<_>>();
    assert_eq!(
        hash_ids,
        id_set_of("disabled"),
        "the `#` ids of `validated-rules.txt` and the matrix's distinct disabled ids are not the \
         same set"
    );

    // The page's side: the table's row, then the paragraph after it.
    let page = read("VALIDATION.md");
    let row = page
        .lines()
        .find(|line| line.contains("documented-disabled rules (ids)"))
        .unwrap_or_else(|| panic!("VALIDATION.md states no `documented-disabled rules (ids)` row"));
    let stated_count = stated_number(
        between(
            row,
            "| **",
            "**",
            "the validation page's documented-disabled count",
        ),
        "the validation page's documented-disabled count",
    );
    let stated_ids = row
        .split('`')
        .skip(1)
        .step_by(2)
        .map(str::trim)
        .filter(|id| {
            !id.is_empty()
                && id
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        })
        .collect::<HashSet<_>>();
    assert_eq!(
        stated_count,
        hash_ids.len(),
        "the validation page's table states {} documented-disabled ids; `validated-rules.txt` \
         records {}",
        stated_count,
        hash_ids.len()
    );
    assert_eq!(
        stated_ids, hash_ids,
        "the id list of the validation page's table and the `#` ids of `validated-rules.txt` are \
         not the same set"
    );
    assert_eq!(
        stated_ids.len(),
        id_set_of("disabled").len(),
        "the page's id list and the matrix's distinct disabled ids differ in size"
    );

    // The paragraph after the table: the pairing sentence and the four-status sum.
    let page = folded(&page);
    let stated_pair = number_before(
        &page,
        " documented-disabled ids above",
        "the validation page's documented-disabled id count",
    );
    assert_eq!(
        stated_pair,
        hash_ids.len(),
        "the validation page says the {} documented-disabled ids occupy the matrix's `disabled` \
         rows; its table lists {}",
        stated_pair,
        hash_ids.len()
    );
    let stated_multi = number_before(
        &page,
        " of those ids occurring in more than one row",
        "the validation page's multi-row id count",
    );
    assert_eq!(
        stated_multi, disabled_multi,
        "the validation page says {} of the documented-disabled ids occur in more than one matrix \
         row; the matrix holds {} such ids",
        stated_multi, disabled_multi
    );
    let sum_span = between(
        &page,
        "the canonical four statuses (",
        ") sum to",
        "the validation page's four-status sum",
    );
    let stated_parts = sum_span
        .split('+')
        .map(|part| stated_number(part, "a status count of the validation page's sum"))
        .collect::<Vec<_>>();
    assert_eq!(
        stated_parts.len(),
        4,
        "the validation page's four-status sum is not four numbers: `{sum_span}`"
    );
    for (status, stated) in ["implemented", "partial", "disabled", "missing"]
        .iter()
        .zip(&stated_parts)
    {
        assert_eq!(
            *stated,
            rows_of(status),
            "the validation page's sum quotes {} rows for `{status}`; the matrix holds {}",
            stated,
            rows_of(status)
        );
    }
    let stated_sum = stated_number(
        between(
            &page,
            ") sum to ",
            " rows while",
            "the validation page's status sum",
        ),
        "the validation page's status sum",
    );
    assert_eq!(
        stated_sum,
        stated_parts.iter().sum::<usize>(),
        "the validation page's four statuses do not sum to the number it states"
    );
    let stated_total = stated_number(
        between(
            &page,
            "rows while the matrix holds ",
            ":",
            "the validation page's matrix total",
        ),
        "the validation page's matrix total",
    );
    assert_eq!(
        stated_total, total_rows,
        "the validation page says the matrix holds {} rows; it holds {}",
        stated_total, total_rows
    );
    let stated_other = number_before(
        &page,
        " rows are the `harness-only`",
        "the validation page's remainder count",
    );
    assert_eq!(
        stated_other,
        total_rows - stated_sum,
        "the validation page's remainder and its total disagree"
    );
    assert_eq!(
        stated_other,
        rows_of("harness-only") + rows_of("not-machine-readable"),
        "the validation page's remainder is not the matrix's `harness-only` plus \
         `not-machine-readable` rows"
    );
}

/// The crate root's `#[cfg(doc)]` imports are all linked somewhere in the crate's docs.
///
/// The two `#[cfg(doc)] use` blocks of `src/lib.rs` exist so the intra-doc links of the module
/// pages resolve (the block's own comment says why), and rustdoc does not lint an import a
/// `cfg(doc)` build leaves unused - ledger #193 measured it: a dead name stays silently. This test
/// pins the set's minimality, the ledger's first remedy: every imported name is the target of an
/// intra-doc link in some `///` or `//!` comment under `src/`. The other direction - a name that
/// is needed but no longer imported - is a broken link, which the crate's own
/// `#![deny(rustdoc::broken_intra_doc_links)]` fails the doc build on. The scan reads a fully
/// qualified link as a mention of its last segment's name, which is the permissive direction: a
/// name linked only by its full path keeps its import (harmless), while a name no link mentions at
/// all fails.
#[test]
fn the_cfg_doc_imports_are_linked_somewhere() {
    let lib = read("src/lib.rs");
    let mut names = Vec::new();
    let mut lines = lib.lines().peekable();
    while let Some(line) = lines.next() {
        if line.trim_end() != "#[cfg(doc)]" {
            continue;
        }
        let use_line = lines
            .next()
            .unwrap_or_else(|| panic!("a `#[cfg(doc)]` attribute with no use under it"));
        let (_, rest) = use_line
            .split_once('{')
            .unwrap_or_else(|| panic!("the cfg(doc) import is not a braced use: `{use_line}`"));
        for name in rest.trim_end_matches([';', '}']).split(',') {
            names.push(name.trim().to_string());
        }
    }
    assert_eq!(
        names.len(),
        7,
        "the crate root's cfg(doc) block imports {} names; the ledger records seven (two object \
         model names and five XML layer names). A change to the set must walk every link the \
         module pages make.",
        names.len()
    );

    // Every Rust source under `src/`, as the doc-comment lines it carries.
    let mut sources = Vec::new();
    fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
        let mut entries = std::fs::read_dir(dir)
            .unwrap_or_else(|error| panic!("cannot read `{}`: {error}", dir.display()))
            .collect::<Result<Vec<_>, _>>()
            .unwrap_or_else(|error| panic!("cannot list `{}`: {error}", dir.display()));
        entries.sort_by_key(std::fs::DirEntry::path);
        for entry in entries {
            let path = entry.path();
            if path.is_dir() {
                rust_files(&path, out);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                out.push(path);
            }
        }
    }
    rust_files(&root().join("src"), &mut sources);
    assert!(
        sources.len() > 100,
        "only {} Rust files found under src/",
        sources.len()
    );

    let mut missing = Vec::new();
    for name in &names {
        let linked = sources.iter().any(|path| {
            std::fs::read_to_string(path)
                .unwrap_or_else(|error| panic!("cannot read `{}`: {error}", path.display()))
                .lines()
                .filter(|line| {
                    line.trim_start().starts_with("///") || line.trim_start().starts_with("//!")
                })
                .any(|line| line_mentions(line, name))
        });
        if !linked {
            missing.push(name.clone());
        }
    }
    assert!(
        missing.is_empty(),
        "the cfg(doc) block imports {} but no documentation link names {}",
        if missing.len() > 1 {
            "these names"
        } else {
            "one name"
        },
        missing.join(", ")
    );
}

/// Whether a doc-comment line carries an intra-doc link to `name`.
///
/// The two shapes the crate uses: the backticked link text, in which the name must be a whole
/// `::`-separated segment (`[`Model`]`, [`core::SBase`]`, [`SBase::dimensions`]`), and the plain
/// inline link `[name](target)`.
fn line_mentions(line: &str, name: &str) -> bool {
    if line.contains(&format!("[{name}](")) {
        return true;
    }
    let mut rest = line;
    while let Some(at) = rest.find("[`") {
        let after = &rest[at + 2..];
        let Some(end) = after.find("`]") else {
            break;
        };
        let inner = &after[..end];
        if inner.split("::").any(|segment| segment.trim() == name) {
            return true;
        }
        rest = &after[end + 2..];
    }
    false
}

/// The ratio sentence each package section of the coverage page states is the row of its table.
///
/// The table's numbers are re-derived from the three files that own them by
/// `src/documentation/tests.rs`'s `the_page_numbers_are_the_crate_numbers`; this is the
/// page-internal consistency claim ledger #185 routed here, in the file that reads the page from
/// the repository rather than in the shipped library tests (the unpacked crate's recorded test
/// tallies stay at their values). Each typed section's first "`<n>` of its/the `<m>` rules"
/// sentence quotes the row's reported and rule counts; `fbc`, the one section whose sentence
/// counts ids, quotes its compared count beside them; the untyped sections state no ratio at all;
/// and the table section's own caveat names the FBC reported count. Two documented exemptions:
/// `multi`'s prose denominator is the released rule count - the table's `156` includes the five
/// ids the appendix prints inside a comment, and the section says so beside the sentence - and
/// the caveat's wording is the page's own.
#[test]
fn the_package_sections_prose_matches_the_page_table() {
    let page = read("docs/design/package-coverage.md");

    // The table's rows, as (package, typed, rules, reported, compared).
    let mut table: Vec<(String, String, usize, usize, usize)> = Vec::new();
    for line in page.lines() {
        let line = line.trim();
        if !line.starts_with("| [") {
            continue;
        }
        let cells = line
            .trim_matches('|')
            .split('|')
            .map(|it| it.trim())
            .collect::<Vec<_>>();
        assert_eq!(
            cells.len(),
            8,
            "The coverage table row has {} columns instead of 8: {line}",
            cells.len()
        );
        let target = cells[0]
            .split("](#")
            .nth(1)
            .and_then(|rest| rest.split(')').next())
            .unwrap_or_else(|| panic!("The package cell is not a link to a section: {}", cells[0]));
        let package = target
            .strip_prefix("package-")
            .unwrap_or_else(|| panic!("The anchor `{target}` is not a package anchor"))
            .to_string();
        let number = |cell: &str, what: &str| -> usize {
            cell.parse().unwrap_or_else(|error| {
                panic!("The {what} of `{package}` is not a number ({cell}): {error}")
            })
        };
        let rules = number(cells[2], "rule count");
        let reported = number(cells[3], "reported count");
        let compared = number(cells[4], "compared count");
        table.push((package, cells[1].to_string(), rules, reported, compared));
    }
    assert_eq!(
        table.len(),
        13,
        "The coverage table holds {} rows; it has thirteen.",
        table.len()
    );

    // The sections, as (name, body), from the first `## Package:` heading to the end of the file.
    let mut sections: Vec<(String, String)> = Vec::new();
    let mut current: Option<(String, String)> = None;
    for line in page.lines() {
        if let Some(name) = line.strip_prefix("## Package: ") {
            if let Some(done) = current.replace((name.trim().to_string(), String::new())) {
                sections.push(done);
            }
        } else if let Some((_, body)) = current.as_mut() {
            if !line.starts_with("## ") {
                body.push_str(line);
                body.push('\n');
            }
        }
    }
    if let Some(done) = current {
        sections.push(done);
    }
    assert_eq!(
        sections.len(),
        13,
        "The page holds {} package sections; it has thirteen.",
        sections.len()
    );

    for (package, typed, rules, reported, compared) in &table {
        // The section heading spells the anchor's hyphens as spaces (`## Package: fbc version 3`
        // for the row whose anchor is `#package-fbc-version-3`).
        let heading = package.replace('-', " ");
        let section = sections
            .iter()
            .find(|(name, _)| *name == heading)
            .unwrap_or_else(|| panic!("The table has a `{package}` row and the page has no `## Package: {heading}` section."));
        let words = section.1.split_whitespace().collect::<Vec<_>>();
        if typed == "yes" {
            let unit = if package == "fbc" { "ids" } else { "rules" };
            let (stated_reported, stated_rules) = stated_ratio(&words, unit).unwrap_or_else(|| {
                panic!(
                    "The `{package}` section states no `<n> of its/the <m> {unit}` sentence; the \
                     table row reports {reported} of {rules}."
                )
            });
            assert_eq!(
                stated_reported, *reported,
                "The `{package}` section's reported count and the table's row disagree."
            );
            let expected_rules = if package == "multi" {
                // The released-rule exemption: the section's own parenthetical carries the
                // breakdown, and the check below holds it to the table's count.
                assert!(
                    folded(&section.1).contains(&format!("the matrix counts {rules}")),
                    "The `multi` section's denominator exemption is no longer explained beside \
                     the sentence."
                );
                rules - 5
            } else {
                *rules
            };
            assert_eq!(
                stated_rules,
                expected_rules,
                "The `{package}` section's rule count and the table's row disagree{}.",
                if package == "multi" {
                    " (the section states the released count; the table's includes the five \
                     appendix comment-out ids)"
                } else {
                    ""
                }
            );
            if package == "fbc" {
                let at = words
                    .iter()
                    .position(|word| *word == "compares")
                    .unwrap_or_else(|| {
                        panic!("The `fbc` section does not state its compared count.")
                    });
                let stated_compared = words[at + 1]
                    .trim_end_matches('.')
                    .parse::<usize>()
                    .unwrap_or_else(|error| {
                        panic!("The `fbc` section's compared count is not a number: {error}")
                    });
                assert_eq!(
                    stated_compared, *compared,
                    "The `fbc` section's compared count and the table's row disagree."
                );
            }
        } else {
            assert!(
                stated_ratio(&words, "rules").is_none() && stated_ratio(&words, "ids").is_none(),
                "The untyped `{package}` section states a ratio; the table row says the package \
                 is not typed."
            );
        }
    }

    // The table section's caveat names the FBC reported count in the same words.
    let lines = page.lines().collect::<Vec<_>>();
    let start = lines
        .iter()
        .position(|line| *line == "## The table")
        .expect("The page has a `## The table` section");
    let end = lines[start + 1..]
        .iter()
        .position(|line| line.starts_with("## "))
        .map(|offset| start + 1 + offset)
        .unwrap_or(lines.len());
    let caveat = lines[start..end].join("\n");
    let fbc_reported = table
        .iter()
        .find(|(package, ..)| package == "fbc")
        .map(|(_, _, _, reported, _)| *reported)
        .expect("The table has an `fbc` row");
    assert!(
        folded(&caveat).contains(&format!("its {fbc_reported} reported ids")),
        "The table section's caveat does not name the FBC reported count ({fbc_reported})."
    );
}

/// The first "`<n>` of its/the `<m>` <unit>" pair in a word list, as two numbers.
///
/// The pattern the coverage page's section prose uses ("37 of its 44 rules are reported", "56 of
/// the 109 ids"); the search takes the first match, which is the section's ratio sentence.
fn stated_ratio(words: &[&str], unit: &str) -> Option<(usize, usize)> {
    if words.len() < 5 {
        return None;
    }
    for index in 0..=words.len() - 5 {
        if words[index + 1] == "of"
            && (words[index + 2] == "its" || words[index + 2] == "the")
            && words[index + 4] == unit
        {
            if let (Ok(reported), Ok(rules)) = (words[index].parse(), words[index + 3].parse()) {
                return Some((reported, rules));
            }
        }
    }
    None
}

/// The number the text states immediately before `marker`, as the rightmost digit-only token of
/// the words preceding it.
fn number_before(text: &str, marker: &str, claim: &str) -> usize {
    let at = text
        .find(marker)
        .unwrap_or_else(|| panic!("{claim}: the page does not contain `{marker}`"));
    let head = text[..at].trim_end();
    head.split_whitespace()
        .rev()
        .find(|token| {
            token
                .chars()
                .next()
                .is_some_and(|c: char| c.is_ascii_digit())
        })
        .and_then(|token| token.parse::<usize>().ok())
        .unwrap_or_else(|| panic!("{claim}: no number before `{marker}`"))
}
