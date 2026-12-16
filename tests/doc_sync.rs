//! The documentation gates: the pages and the front page, held to the files that own their claims.
//!
//! Three claims here have no compiler between them and their sources: the program and install
//! recipe `README.md` shows, which must stay the example and the manifest they say they are; the
//! core rule counts the specification page states, which `spec-coverage/rules.csv` owns; and the
//! crate root's `#[cfg(doc)]` import block, held to the links the documentation makes of it, since
//! rustdoc leaves an import a `cfg(doc)` build does not use unlinted. A change to an artifact
//! without the page, or a change to the README block without the example, fails `cargo test` here
//! instead of shipping a stale claim.
//!
//! The target is an integration target and not a module of `src/documentation/tests.rs` because it
//! needs nothing private and reads material that does not ship (the examples); the rule that puts
//! a test here is `docs/design/decisions.md` (D10), and keeping the gates out of the shipped
//! library tests is what holds the unpacked crate's recorded test tallies (D11) at their values.
//! Figures about the development process - the share of `src/lib.rs` that is the test module, the
//! size of the recorded corpus baseline, the size of the rule table - are not pinned here: the
//! pages state them with the command that measures them, as `VALIDATION.md` does.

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

/// The rows of the coverage matrix for one package and level, as `(rule id, kind, status)`. The
/// parse is the plain comma split of `src/documentation/tests.rs`'s own `matrix_rows`: the note
/// column is the last one and the only one that quotes, and the six columns read here precede it.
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

/// The text between `prefix` and the first `suffix`. A page that does not state the claim fails
/// here rather than skipping: the claim a check cannot read is the one that could ship stale.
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

/// The README's program matches the example after its module documentation: a reader who copies
/// the block and a reader who runs the example must see the same program.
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
    let body = example
        .lines()
        .skip_while(|line| line.starts_with("//!"))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        body.trim(),
        block.trim(),
        "the README's program and `examples/basic_example.rs` differ; the README says the block \
         is also available as the example, so one of the two has to change"
    );
}

/// The README's registry dependency and checkout instructions match the manifest: the clone command
/// takes its URL from `repository`, and the example changes into the default checkout directory.
#[test]
fn the_readme_install_block_matches_the_manifest() {
    let readme = read("README.md");
    let manifest = read("Cargo.toml");
    let package_field = |field| {
        let prefix = format!("{field} = \"");
        manifest
            .lines()
            .find_map(|line| line.strip_prefix(prefix.as_str())?.strip_suffix('"'))
            .unwrap_or_else(|| panic!("Cargo.toml states no `{field}`"))
    };
    let name = package_field("name");
    let version = package_field("version");
    let repository = package_field("repository").trim_end_matches('/');
    let repository = repository.strip_suffix(".git").unwrap_or(repository);
    let checkout = repository.rsplit('/').next().unwrap();

    let blocks = fenced_blocks(&readme, "toml");
    assert_eq!(
        blocks.len(),
        1,
        "the README shows {} toml blocks; the gate parses one install block",
        blocks.len()
    );
    assert_eq!(
        blocks[0].trim(),
        format!("[dependencies]\n{name} = \"{version}\""),
        "the install block should name the published package and version"
    );
    let commands = format!("\ncd {checkout}\ncargo run --example basic_example");
    assert!(
        fenced_blocks(&readme, "sh")
            .iter()
            .filter_map(|block| block.trim().strip_prefix("git clone "))
            .filter_map(|block| block.strip_suffix(commands.as_str()))
            .any(|url| url.strip_suffix(".git").unwrap_or(url) == repository),
        "the README should clone `{repository}` into `{checkout}` and run the basic example"
    );
}

/// The specification page's core rule counts are the matrix's counts.
///
/// The page tells a reader how much of the Level 3 Version 2 core the crate reports, as
/// `<implemented> of the <total> core rules of Level 3 Version 2`; both numbers are re-derived
/// here from `spec-coverage/rules.csv` (every validation rule the matrix does not call
/// `implemented` is part of the total).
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

/// Every `#[cfg(doc)]` import of the crate is linked in the documentation of the file that imports it.
///
/// A module imports, for the documentation build alone, the names its documentation links to
/// without a path (the comment above the imports of `src/lib.rs` says why). rustdoc does not lint an
/// import a `cfg(doc)` build leaves unused, so a dead name stays silently; this test pins the
/// imports' minimality, every imported name being the target of an intra-doc link in the doc
/// comments of the same file. The other direction - a name needed but no longer imported - is a
/// broken link, which `#![deny(rustdoc::broken_intra_doc_links)]` fails the doc build on. The scan
/// reads a fully qualified link as a mention of its last segment's name, the permissive direction.
#[test]
fn the_cfg_doc_imports_are_linked_somewhere() {
    // Every Rust source under `src/`.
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

    let mut imports = 0;
    let mut missing = Vec::new();
    for path in &sources {
        let text = std::fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("cannot read `{}`: {error}", path.display()));
        let docs: Vec<&str> = text
            .lines()
            .filter(|line| {
                line.trim_start().starts_with("///") || line.trim_start().starts_with("//!")
            })
            .collect();
        let mut lines = text.lines();
        while let Some(line) = lines.next() {
            if line.trim_end() != "#[cfg(doc)]" {
                continue;
            }
            let use_line = lines
                .next()
                .unwrap_or_else(|| panic!("a `#[cfg(doc)]` attribute with no item under it"));
            let Some(path_text) = use_line.trim().strip_prefix("use ") else {
                continue;
            };
            // `crate::a::B;`, `crate::{a::B, C};` or `crate::a::{B, C};`: every imported name is
            // the last segment of one comma-separated path.
            for name in path_text
                .trim_end_matches(';')
                .replace(['{', '}'], ",")
                .split(',')
                .map(|it| {
                    it.trim()
                        .rsplit("::")
                        .next()
                        .unwrap_or_default()
                        .to_string()
                })
                .filter(|it| !it.is_empty() && it != "crate")
            {
                imports += 1;
                if !docs.iter().any(|line| line_mentions(line, &name)) {
                    missing.push(format!("{} in `{}`", name, path.display()));
                }
            }
        }
    }
    assert!(
        imports > 0,
        "no `#[cfg(doc)]` import was found; the scan no longer reads the crate's imports"
    );
    assert!(
        missing.is_empty(),
        "a `#[cfg(doc)]` import that no documentation link of its file names: {}",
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
