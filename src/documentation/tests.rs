//! The checks that keep the numbers of the documentation true.
//!
//! Three places state how much of the standard this crate checks: the table of the package coverage
//! page, the core sentence of `README.md` and its package table. Each expected text is built here
//! from the files that own the numbers - the coverage matrix, the rule table and
//! `validated-rules.txt` - and has to occur in the document.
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
/// 10201, and `distrib-10205` widens core rule 10205.
const CHECKED_UNDER_ANOTHER_ID: &[(&str, usize)] = &[("arrays", 1), ("distrib", 1)];

/// The rules a package's appendix prints only inside a comment. The matrix and the page count them,
/// and `README.md`, which counts released rules, does not.
const COMMENTED_OUT: &[(&str, usize)] = &[("multi", 5)];

fn count_of(table: &[(&str, usize)], package: &str) -> usize {
    table
        .iter()
        .find(|(name, _)| *name == package)
        .map_or(0, |(_, count)| *count)
}

/// The `(kind, status)` pairs of the matrix rows of one level, version and package.
fn matrix_rows(level: &str, version: &str, package: &str) -> Vec<(&'static str, &'static str)> {
    assert!(MATRIX.starts_with("level,version,package,rule_id,kind,status,"));
    MATRIX
        .lines()
        .map(|line| line.split(',').collect::<Vec<_>>())
        .filter(|cells| cells[..3] == [level, version, package])
        .map(|cells| (cells[4], cells[5]))
        .collect()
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
/// the one of FBC Version 3, which has no schema to count.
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
        let elsewhere = count_of(CHECKED_UNDER_ANOTHER_ID, package);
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
    let rows = PAGE.lines().filter(|it| it.starts_with("| [")).count();
    assert_eq!(rows, PUBLISHED_PACKAGES.len() + 1);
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
    let validation = core.iter().filter(|(kind, _)| *kind == "validation");
    let total = validation.clone().count();
    let implemented = validation.filter(|(_, it)| *it == "implemented").count();
    let sentence = format!(
        "{implemented} of the {total} Level 3 Version 2 core rules of kind `validation` are \
         `implemented` in `spec-coverage/rules.csv` and {} are not",
        total - implemented
    );
    assert!(readme.contains(&sentence), "README.md: `{sentence}`");

    for (package, module, _) in PUBLISHED_PACKAGES {
        let Some(module) = module else { continue };
        let reported = reported_rules(package);
        let rules = matrix_rows("3", "1", package).len() - count_of(COMMENTED_OUT, package);
        let ratio = format!("`{module}`: {reported} of its {rules} rules");
        assert!(readme.contains(&ratio), "README.md: `{ratio}`");
    }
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
