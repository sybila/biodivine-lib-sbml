//! The checks that keep the numbers of the documentation true.
//!
//! Three places state how much of the standard this crate checks: the table of the package coverage
//! page, the core sentence of `README.md` and its package table. Each expected text is built here
//! from the files that own the numbers - the coverage matrix, the rule table and
//! `validated-rules.txt` - and has to occur in the document.
use crate::validation::tests::struck_rules;
use crate::RuleSet;

const PAGE: &str = include_str!("../../docs/design/package-coverage.md");
const README: &str = include_str!("../../README.md");
const MATRIX: &str = include_str!("../../spec-coverage/rules.csv");
const COMPARED: &str = include_str!("../../validated-rules.txt");

/// The Level 3 packages the SBML specification publishes: the prefix, the name `README.md` gives the
/// module (none for a package without one), and the token of the page's `source` column.
///
/// The list is the specification's and not the crate's, which is what makes a package that the crate
/// does not model visible.
const PUBLISHED_PACKAGES: &[(&str, Option<&str>, &str)] = &[
    ("arrays", Some("arrays"), "module page"),
    ("comp", Some("comp"), "module page"),
    ("distrib", Some("distrib"), "module page"),
    ("dyn", Some("dyn"), "module page"),
    ("fbc", Some("constraint"), "rule table"),
    ("groups", Some("groups"), "module page"),
    ("layout", Some("layout"), "rule table"),
    ("multi", Some("multi"), "module page"),
    ("qual", Some("qual"), "rule table"),
    ("render", None, "lint"),
    ("req", Some("req"), "module page"),
    ("spatial", None, "lint"),
];

/// The rules the crate checks under the id of another rule, per package: `arrays-10204` is core rule
/// 10201, `distrib-10205` widens core rule 10205, and `qual-20310` is checked as `qual-20608`.
const CHECKED_UNDER_ANOTHER_ID: &[(&str, usize)] = &[("arrays", 1), ("distrib", 1), ("qual", 1)];

/// The row of FBC Version 3, which has no schema to count and is therefore not in the matrix.
const FBC_VERSION_3: &str = "| [fbc version 3](#package-fbc-version-3) | no, out of scope | 0 | 0 \
                             | 0 | 0 | 0 | nothing to count |";

/// One row of the matrix, with the cells the checks read.
struct MatrixRow {
    rule: &'static str,
    kind: &'static str,
    status: &'static str,
}

/// The matrix rows of one level, version and package.
fn matrix_rows(level: &str, version: &str, package: &str) -> Vec<MatrixRow> {
    assert!(MATRIX.starts_with("level,version,package,rule_id,kind,status,"));
    let mut rows = Vec::new();
    for (index, line) in MATRIX.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let cells = line.split(',').collect::<Vec<_>>();
        let [in_level, in_version, in_package, rule, kind, status, ..] = cells[..] else {
            panic!(
                "spec-coverage/rules.csv:{}: too few cells: `{line}`",
                index + 1
            );
        };
        if [in_level, in_version, in_package] == [level, version, package] {
            rows.push(MatrixRow { rule, kind, status });
        }
    }
    rows
}

/// The number of `ids` that belong to `package`.
fn ids_of<'a>(package: &str, ids: impl Iterator<Item = &'a str>) -> usize {
    ids.filter(|id| id.split_once('-').is_some_and(|(it, _)| it == package))
        .count()
}

fn reported_rules(package: &str) -> usize {
    ids_of(package, RuleSet::CORE.rules().iter().map(|rule| rule.id))
}

/// The page has the expected row and a section for every published package, and no other row except
/// [`FBC_VERSION_3`].
#[test]
fn the_page_numbers_are_the_crate_numbers() {
    let modelled = crate::constants::namespaces::modelled_package_prefixes();
    for (package, _, source) in PUBLISHED_PACKAGES {
        let typed = match modelled.contains(package) {
            true => "yes",
            false => "no, out of scope",
        };
        let rules = matrix_rows("3", "1", package).len();
        let reported = reported_rules(package);
        let compared = ids_of(package, COMPARED.lines());
        let elsewhere = CHECKED_UNDER_ANOTHER_ID
            .iter()
            .find(|(name, _)| name == package)
            .map_or(0, |(_, count)| *count);
        let unchecked = rules - reported - elsewhere;
        let row = format!(
            "| [{package}](#package-{package}) | {typed} | {rules} | {reported} | {compared} | \
             {elsewhere} | {unchecked} | {source} |"
        );
        assert!(
            PAGE.lines().any(|line| line == row),
            "the package coverage page has no row `{row}`"
        );
        let heading = format!("## Package: {package}");
        assert!(
            PAGE.lines().any(|line| line == heading),
            "the package coverage page has no section `{heading}`"
        );
    }
    assert!(
        PAGE.lines().any(|line| line == FBC_VERSION_3),
        "the package coverage page has no row `{FBC_VERSION_3}`"
    );
    // Every expected row is there, so the number of rows tells whether there is another one.
    let rows = PAGE.lines().filter(|it| it.starts_with("| [")).count();
    assert_eq!(
        rows,
        PUBLISHED_PACKAGES.len() + 1,
        "the package coverage page has a row that is not checked"
    );
    for package in modelled {
        assert!(
            PUBLISHED_PACKAGES.iter().any(|(it, ..)| *it == package),
            "the crate models `{package}`, which is not in the list of published packages"
        );
    }
}

#[test]
fn the_readme_numbers_are_the_crate_numbers() {
    let readme = README.split_whitespace().collect::<Vec<_>>().join(" ");
    let core = matrix_rows("3", "2", "core");
    let validation = core.iter().filter(|row| row.kind == "validation");
    let total = validation.clone().count();
    let implemented = validation.filter(|row| row.status == "implemented").count();
    let sentence = format!(
        "{implemented} of the {total} Level 3 Version 2 core rules of kind `validation` are \
         `implemented` in `spec-coverage/rules.csv` and {} are not",
        total - implemented
    );
    assert!(readme.contains(&sentence), "README.md: `{sentence}`");

    for (package, module, _) in PUBLISHED_PACKAGES {
        let Some(module) = module else { continue };
        let reported = reported_rules(package);
        // The matrix also counts the rules that the appendix only prints inside a comment, and the
        // README does not.
        let rows = matrix_rows("3", "1", package);
        let commented_out = struck_rules()
            .filter(|id| rows.iter().any(|row| row.rule == *id))
            .collect::<Vec<_>>();
        let rules = rows.len() - commented_out.len();
        let ratio = format!("`{module}`: {reported} of its {rules} rules");
        assert!(
            readme.contains(&ratio),
            "README.md: `{ratio}` (not counting the commented-out rules {commented_out:?})"
        );
    }
    // Every expected ratio is there, so their number tells whether there is another one.
    let typed = PUBLISHED_PACKAGES.iter().filter(|it| it.1.is_some());
    assert_eq!(
        readme.matches(" of its ").count(),
        typed.count(),
        "README.md prints a ratio that is not checked"
    );
}

/// The `unmodelled-package` lint names the published packages that the crate does not type.
#[test]
fn the_lint_names_exactly_the_untyped_packages() {
    let named: Vec<&str> = PUBLISHED_PACKAGES
        .iter()
        .map(|(package, ..)| *package)
        .filter(|package| crate::written_url_of(package).is_none())
        .collect();
    assert_eq!(named, ["render", "spatial"]);
}

/// The validation page states how many library lints exist, as a word, in its index row and in its
/// list, and names each of them; the count comes from the rule table, so a lint added without the
/// page fails here rather than leaving the page a number behind.
#[test]
fn the_validation_page_counts_and_names_the_lints() {
    const SOURCE: &str = include_str!("../documentation.rs");
    const WORDS: &[&str] = &[
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve",
    ];
    let lints: Vec<&str> = RuleSet::CORE
        .rules()
        .iter()
        .filter(|rule| rule.kind == crate::RuleKind::LibraryLint)
        .map(|rule| rule.id)
        .collect();
    let word = WORDS
        .get(lints.len())
        .expect("the page spells the lint count as a word; extend WORDS");
    let capitalized = format!("{}{}", word[..1].to_uppercase(), &word[1..]);
    // The page's own text, with the `///` and `//!` prefixes and the line breaks removed.
    let text = SOURCE
        .lines()
        .map(|line| {
            line.trim_start()
                .trim_start_matches("//!")
                .trim_start_matches("///")
                .trim()
        })
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        text.contains(&format!("the {word} lints")),
        "the index row counts {} lints",
        lints.len()
    );
    assert!(
        text.contains(&format!("{capitalized} exist:")),
        "the validation page counts {} lints",
        lints.len()
    );
    for id in lints {
        assert!(
            text.contains(&format!("`{id}`")),
            "the validation page names `{id}`"
        );
    }
}
