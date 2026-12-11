//! The checks that keep the documentation pages honest.
//!
//! The pages are prose, so nothing in a build stops them from claiming a number the crate does not
//! have. This module is the exception: it reads the page that makes numeric claims about *coverage*
//! (the package coverage page) and re-derives every number from the three files that own it, so a
//! package that is typed, a rule that is reported, or a namespace that is registered without the page
//! moving fails `cargo test`. The sentence about core coverage that the crate root and `README.md`
//! state is held to the matrix the same way.
//!
//! The page's own shape is part of the check: the table has one row per package, and a row that does
//! not have the columns this module expects is a failure rather than a row the check skips.
use crate::RuleSet;

/// The page, as it is compiled into the documentation.
const PAGE: &str = include_str!("../../docs/design/package-coverage.md");

/// The packages whose module page states the ids it reports itself.
///
/// Those are the modules with a rule inventory: `src/{arrays,comp,distrib,dyn,groups,multi,req}`,
/// each of which lists its ids and pins them with a test that compares the list with the rule table
/// and with `validated-rules.txt`. A package that gains such an inventory joins this list, which is
/// what makes a row's `module page` token mean something.
const MODULE_PAGES: &[&str] = &["arrays", "comp", "distrib", "dyn", "groups", "multi", "req"];

/// The rules the crate checks under the id of a rule that belongs to another package, per package.
///
/// The page subtracts these from a package's rule count so that the "unchecked" column does not
/// claim a rule the crate does check. Two entries exist today: `distrib-10205` widens the permitted
/// `definitionURL` values of core rule 10205, and the crate reports a violation of it under `10205`
/// (`crate::distrib` states why); `arrays-10204` is core rule `10201` word for word, and the crate
/// reports a `<math>` in the wrong namespace under `10201` (`crate::arrays` states why). The list is
/// what a package that adds a third such rule must edit.
const CHECKED_UNDER_ANOTHER_ID: &[(&str, usize)] = &[("arrays", 1), ("distrib", 1)];

/// The rules a package's validation appendix prints inside a LaTeX comment, per package.
///
/// The coverage matrix counts every rule the appendix prints, so it records these as `missing` - the
/// same row shape as the four `multi` rules the crate deliberately does not report (`crate::multi`
/// names them) - which is why the two kinds cannot be told apart by reading
/// `spec-coverage/rules.csv`. The distinction is therefore written down here, where the one number
/// that needs it lives: the released `multi` appendix prints 151 rules, and the roadmap's ratio
/// counts those.
const APPENDIX_COMMENTED_OUT: &[(&str, &[&str])] = &[(
    "multi",
    &[
        "multi-20911",
        "multi-21001",
        "multi-21002",
        "multi-21003",
        "multi-21004",
    ],
)];

/// The packages whose per-package ratio the README's roadmap prints, as the roadmap's own name for
/// the package and the prefix the rule table and the coverage matrix key on.
///
/// The two differ once: the roadmap names the Flux Balance Constraints package after the module
/// that implements it (`constraint`), while the rule table, the matrix and the coverage page call
/// it `fbc`. The list is every ratio the roadmap prints, and the check below counts the ratios in
/// the README against its length, so a package added to the roadmap cannot ship a ratio no test
/// derives.
const ROADMAP_RATIOS: &[(&str, &str)] = &[
    ("arrays", "arrays"),
    ("comp", "comp"),
    ("distrib", "distrib"),
    ("dyn", "dyn"),
    ("constraint", "fbc"),
    ("groups", "groups"),
    ("layout", "layout"),
    ("multi", "multi"),
    ("qual", "qual"),
    ("req", "req"),
];

/// One row of the page's table, as the numbers this module checks.
struct Row {
    /// The package's conventional prefix, or a version-qualified name for a row outside the matrix,
    /// taken from the anchor of the row's own section (`#package-<name>`).
    package: String,
    /// Whether the crate types the package, as the page writes it.
    typed: String,
    /// The rules the specification states.
    rules: usize,
    /// The ids the crate can report for the package.
    reported: usize,
    /// The ids `validated-rules.txt` enables for the package.
    compared: usize,
    /// The rules the crate checks under another id.
    elsewhere: usize,
    /// The rules no report of this crate names.
    unchecked: usize,
    /// Where the page says the reported number comes from, as one of four tokens.
    source: Source,
}

/// The closed vocabulary of the table's `source` column.
///
/// The column says which file the reported number comes from, and it is a token rather than a sentence
/// so that the test can hold it to the row's numbers: a row that reports ids must name the file that
/// holds them, and a row that reports none must say why there are none.
#[derive(Debug, PartialEq)]
enum Source {
    /// The rule table holds the package's ids; the package has no module page that states a count.
    RuleTable,
    /// The package's module page states its ids itself, and the rule table agrees with it.
    ModulePage,
    /// The package has no rule id at all, and the `unmodelled-package` lint is what a document of it
    /// earns.
    Lint,
    /// There is nothing to count: the package version has no schema in the checkout.
    NothingToCount,
}

impl Source {
    /// The token of the table that this source is, or a failure naming the cell.
    fn parse(cell: &str, package: &str) -> Source {
        match cell {
            "rule table" => Source::RuleTable,
            "module page" => Source::ModulePage,
            "lint" => Source::Lint,
            "nothing to count" => Source::NothingToCount,
            other => panic!(
                "The source of `{package}` is `{other}`, which is not one of the four tokens the \
                 column accepts (rule table, module page, lint, nothing to count)."
            ),
        }
    }
}

/// The rows of the page's coverage table, in the order the page prints them.
///
/// The parser is deliberately strict: the table's header row is skipped, every other row must have
/// seven cells, and every number must parse. A page edit that changes the shape therefore fails here
/// instead of passing with fewer rows.
fn rows() -> Vec<Row> {
    let mut result = Vec::new();
    let mut in_table = false;
    for line in PAGE.lines() {
        let line = line.trim();
        if !line.starts_with("| [") && !line.starts_with("[[") {
            continue;
        }
        in_table = true;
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
        // The package cell is a link whose target is the anchor of the package's section, so the
        // anchor is the name this check keys on: a row without one would not be reachable from the
        // table.
        let target = cells[0]
            .split("](#")
            .nth(1)
            .unwrap_or_else(|| panic!("The package cell is not a link to a section: {}", cells[0]));
        let package = target
            .trim_end_matches(')')
            .strip_prefix("package-")
            .unwrap_or_else(|| panic!("The anchor `{target}` is not a package anchor"))
            .to_string();
        let package_clone = package.clone();
        let number = |cell: &str, what: &str| -> usize {
            match cell.parse::<usize>() {
                Ok(value) => value,
                Err(error) => panic!("The {what} of `{package}` is not a number ({cell}): {error}"),
            }
        };
        let numbers = (
            number(cells[2], "rule count"),
            number(cells[3], "reported count"),
            number(cells[4], "compared count"),
            number(cells[5], "elsewhere count"),
            number(cells[6], "unchecked count"),
        );
        result.push(Row {
            package,
            typed: cells[1].to_string(),
            rules: numbers.0,
            reported: numbers.1,
            compared: numbers.2,
            elsewhere: numbers.3,
            unchecked: numbers.4,
            source: Source::parse(cells[7], &package_clone),
        });
    }
    assert!(in_table, "The page has no coverage table.");
    result
}

/// The prefixes of the Level 3 packages the SBML specification publishes.
///
/// The list is the specification's, not the crate's: it is what makes this check able to notice a
/// package the crate does not model at all. `fbc` appears once, whatever versions its matrix rows
/// split into.
const PUBLISHED_PACKAGES: &[&str] = &[
    "arrays", "comp", "distrib", "dyn", "fbc", "groups", "layout", "multi", "qual", "render",
    "req", "spatial",
];

/// The rows of the coverage matrix for one package, as `(rule id, kind, status)`.
///
/// The matrix is the file every coverage number in this crate derives from
/// (`scripts/spec_coverage.py` writes it from the specification's LaTeX and the page
/// [`crate::documentation::rule_coverage`] renders it), so the rule counts of the package page are
/// read from it rather than restated here. The `kind` is the class the standard gives the rule —
/// `validation`, `consistency` or `modeling` — and the checks below that care about it say so.
/// An empty `version` means every version.
fn matrix_rows(level: &str, version: &str, package: &str) -> Vec<(String, String, String)> {
    let matrix = include_str!("../../spec-coverage/rules.csv");
    let mut lines = matrix.lines();
    let header = lines.next().expect("The matrix has a header row");
    let columns = header
        .split(',')
        .map(|it| it.trim().trim_matches('"'))
        .collect::<Vec<_>>();
    let index = |name: &str| {
        columns
            .iter()
            .position(|it| *it == name)
            .unwrap_or_else(|| panic!("The matrix has a `{name}` column"))
    };
    let (level_column, version_column, package_column, id_column, kind_column, status_column) = (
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
            (cells[level_column] == level
                && (version.is_empty() || cells[version_column] == version)
                && cells[package_column] == package)
                .then(|| {
                    (
                        cells[id_column].to_string(),
                        cells[kind_column].to_string(),
                        cells[status_column].to_string(),
                    )
                })
        })
        .collect()
}

/// The number of rules the coverage matrix holds for `package` at Level 3 Version 1.
fn matrix_rules(package: &str) -> usize {
    matrix_rows("3", "1", package).len()
}

/// The packages whose content model this crate describes, from the namespace table.
///
/// The same function the `unmodelled-package` lint reads, so the page's "typed" column and the lint's
/// answer cannot be two lists.
fn modelled_packages() -> Vec<&'static str> {
    crate::constants::namespaces::modelled_package_prefixes()
}

/// A text with its line breaks folded away, so a phrase can be searched for across them.
///
/// The files this module reads wrap at about a hundred columns, so a sentence that matters is
/// usually two lines of the file; the checks below compare sentences rather than lines.
fn folded(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The crate root with its `//!` markers stripped, so its crate doc reads as the prose it renders
/// to and [`folded`] can search it across the wrapped lines.
fn crate_doc(text: &str) -> String {
    text.lines()
        .map(|line| {
            let trimmed = line.trim_start();
            trimmed.strip_prefix("//!").unwrap_or(trimmed)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The page with its line breaks folded away; see [`folded`].
fn page_text() -> String {
    folded(PAGE)
}

/// A list of names as a sentence spells it: `a`, `a and b`, `a, b and c`.
fn join_with_and(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// The ids the crate's rule table has for `package`.
fn reported_rules(package: &str) -> usize {
    let prefix = format!("{package}-");
    RuleSet::CORE
        .rules()
        .iter()
        .filter(|it| it.id.starts_with(&prefix))
        .count()
}

/// The rules `package` releases, as the roadmap's ratio counts them: the matrix's rows for the
/// package, minus the ids its appendix prints inside a comment.
fn released_rules(package: &str) -> usize {
    let commented_out = APPENDIX_COMMENTED_OUT
        .iter()
        .find(|(name, _)| *name == package)
        .map(|(_, ids)| ids.len())
        .unwrap_or(0);
    matrix_rules(package) - commented_out
}

/// The ids `validated-rules.txt` enables for `package`.
fn compared_rules(package: &str) -> usize {
    let file = include_str!("../../validated-rules.txt");
    let prefix = format!("{package}-");
    file.lines()
        .map(|it| it.trim())
        .filter(|it| !it.is_empty() && !it.starts_with('#'))
        .filter(|it| it.starts_with(&prefix))
        .count()
}

/// The two counts of a roadmap ratio, `<reported> of its <rules> rules`, as `(reported, rules)`.
///
/// A ratio that is missing or phrased so that it cannot be read is a panic rather than a `None`,
/// because the ratio this check cannot read is exactly the one that could ship a stale number.
fn readme_ratio(readme: &str, name: &str) -> (usize, usize) {
    let marker = format!("`{name}`: ");
    let start = readme
        .find(&marker)
        .unwrap_or_else(|| panic!("The README roadmap prints no ratio for `{name}`."))
        + marker.len();
    let (reported, rest) = readme[start..].split_once(" of its ").unwrap_or_else(|| {
        panic!("The ratio of `{name}` is not phrased `<reported> of its <rules> rules`.")
    });
    let mut rest = rest.split_whitespace();
    let rules = rest.next().and_then(|it| it.parse::<usize>().ok());
    match (reported.trim().parse::<usize>(), rules, rest.next()) {
        (Ok(reported), Some(rules), Some(word)) if word.starts_with("rules") => (reported, rules),
        _ => panic!(
            "The ratio of `{name}` is not phrased `<reported> of its <rules> rules`: \
             `{reported} of its {rest:?}`."
        ),
    }
}

/// The page's numbers are the crate's numbers.
///
/// For every row whose package is a published package: the rule count is the matrix's, the reported
/// count is the rule table's, the elsewhere count is the crate's own statement, and the unchecked count
/// is the arithmetic the page's header defines. The page is therefore a view of three files rather than
/// a fourth copy of them.
#[test]
fn the_page_numbers_are_the_crate_numbers() {
    let rows = rows();
    assert_eq!(
        rows.len(),
        PUBLISHED_PACKAGES.len() + 1,
        "The page should have one row per published package plus the FBC Version 3 row."
    );

    for row in rows.iter() {
        if row.package == "fbc-version-3" {
            // The one row outside the matrix: no schema exists, so no rule count and no report.
            assert_eq!(
                (
                    row.rules,
                    row.reported,
                    row.compared,
                    row.elsewhere,
                    row.unchecked
                ),
                (0, 0, 0, 0, 0),
                "FBC Version 3 has no schema in the checkout, so its row counts nothing."
            );
            continue;
        }
        assert!(
            PUBLISHED_PACKAGES.contains(&row.package.as_str()),
            "The page has a row for `{}`, which is not a published Level 3 package.",
            row.package
        );
        assert_eq!(
            row.rules,
            matrix_rules(&row.package),
            "The page's rule count for `{}` is not the matrix's.",
            row.package
        );
        assert_eq!(
            row.reported,
            reported_rules(&row.package),
            "The page's reported count for `{}` is not the rule table's.",
            row.package
        );
        assert_eq!(
            row.elsewhere,
            CHECKED_UNDER_ANOTHER_ID
                .iter()
                .find(|(package, _)| *package == row.package)
                .map(|(_, count)| *count)
                .unwrap_or(0),
            "The page's elsewhere count for `{}` is not the crate's.",
            row.package
        );
        assert_eq!(
            row.unchecked,
            row.rules - row.reported - row.elsewhere,
            "The unchecked count of `{}` is not rules - reported - elsewhere.",
            row.package
        );
        assert_eq!(
            row.compared,
            compared_rules(&row.package),
            "The page's compared count for `{}` is not `validated-rules.txt`.",
            row.package
        );
        // The two columns that answer the same question differently must not contradict each other:
        // an id is compared only if it is reported.
        assert!(
            row.compared <= row.reported,
            "The page reports fewer ids for `{}` than `validated-rules.txt` enables.",
            row.package
        );

        // The source token has to be the one the numbers imply: a row that reports ids names the file
        // they are in, and a row that reports none names the reason there are none.
        match row.source {
            Source::Lint => {
                assert_eq!(
                    row.reported, 0,
                    "`{}` says its number comes from the lint but reports {} ids.",
                    row.package, row.reported
                );
                assert_eq!(
                    reported_rules(&row.package),
                    0,
                    "`{}` says it has no rule id, and the rule table has one for it.",
                    row.package
                );
            }
            Source::RuleTable | Source::ModulePage => {
                assert!(
                    row.reported > 0,
                    "`{}` says its number comes from {:?} but reports no id.",
                    row.package,
                    row.source
                );
            }
            Source::NothingToCount => {
                assert_eq!(
                    (row.rules, row.reported),
                    (0, 0),
                    "`{}` says there is nothing to count and counts something.",
                    row.package
                );
            }
        }
        if row.source == Source::ModulePage {
            assert!(
                MODULE_PAGES.contains(&row.package.as_str()),
                "`{}` says its module page states its ids, and this check does not know that page.",
                row.package
            );
        }
    }

    // The `dyn` rows the matrix calls implemented at each level are the ids the crate reports plus
    // the one the appendix borrows: 24 `dyn-` ids of the rule table, and `comp-20101`, which is
    // comp's rule and the only id of the 50 whose `validated-rules.txt` line belongs to another
    // package. The page states both halves of that, so this pins them.
    let mut dyn_expected = crate::RuleSet::CORE
        .rules()
        .iter()
        .map(|rule| rule.id)
        .filter(|id| id.starts_with("dyn-"))
        .collect::<Vec<_>>();
    dyn_expected.sort_unstable();
    dyn_expected.push("comp-20101");
    dyn_expected.sort_unstable();
    for level in ["1", "2"] {
        let mut dyn_implemented = matrix_rows("3", level, "dyn")
            .into_iter()
            .filter(|it| it.2 == "implemented")
            .map(|it| it.0)
            .collect::<Vec<_>>();
        dyn_implemented.sort_unstable();
        assert_eq!(
            dyn_implemented, dyn_expected,
            "The `dyn` rows the matrix calls implemented at Level 3 Version {level} are not the ids \
             the rule table has for the package plus the borrowed `comp-20101`."
        );
    }
    let comp_ids = matrix_rows("3", "1", "comp")
        .into_iter()
        .map(|it| it.0)
        .collect::<Vec<_>>();
    assert!(
        comp_ids.contains(&"comp-20101".to_string()),
        "`comp-20101` is the id `dyn` borrows, and it has to be a comp rule."
    );

    // The `dyn` row counts one level: the matrix holds the same ids again at Level 3 Version 2, which
    // the row's section says and this check keeps true.
    let dyn_v1 = matrix_rows("3", "1", "dyn")
        .into_iter()
        .map(|it| it.0)
        .collect::<Vec<_>>();
    let dyn_v2 = matrix_rows("3", "2", "dyn")
        .into_iter()
        .map(|it| it.0)
        .collect::<Vec<_>>();
    assert_eq!(
        dyn_v1, dyn_v2,
        "The two levels of the `dyn` appendix are no longer the same rule list, and the page's section \
         says they are."
    );
    assert!(
        page_text().contains("with the same 50 ids"),
        "The page no longer says that the `dyn` appendix appears twice in the matrix."
    );

    // The `fbc version 3` row counts nothing because the matrix has no rows for the version. A matrix
    // that gains them makes the row fail rather than leaving a stale zero.
    assert!(
        matrix_rows("3", "3", "fbc").is_empty(),
        "The matrix gained FBC Version 3 rows; the page's row for it has to stop counting nothing."
    );

    // Every published package has a row, and every row that says the crate types the package is a
    // package the crate's namespace table models.
    let modelled = modelled_packages();
    for package in PUBLISHED_PACKAGES {
        let row = rows
            .iter()
            .find(|it| it.package == *package)
            .unwrap_or_else(|| panic!("The page has no row for `{package}`."));
        assert_eq!(
            row.typed.starts_with("yes"),
            modelled.contains(package),
            "The page says `{package}` is typed = {} while the crate models it = {}.",
            row.typed,
            modelled.contains(package)
        );
        // The row's source was parsed and held to its numbers above; a row without one fails there.
    }
}

/// The core rule counts the crate root and `README.md` state are the matrix's counts.
///
/// Both surfaces open with the same sentence — how many of the Level 3 Version 2 core rules of
/// kind `validation` the matrix calls `implemented`, and how many it does not — and the sentence
/// has drifted before: a rule that changed status in `spec-coverage/rules.csv` without the
/// sentence moving is exactly the failure this test catches. Both numbers are re-derived here
/// (the `not` of the sentence is every status but `implemented`), and the two files have to state
/// them in the wording they share.
#[test]
fn the_root_rule_counts_are_the_matrix_counts() {
    let rows = matrix_rows("3", "2", "core");
    let validation = rows
        .iter()
        .filter(|it| it.1 == "validation")
        .collect::<Vec<_>>();
    assert!(
        !validation.is_empty(),
        "The matrix has no Level 3 Version 2 core rules of kind `validation`."
    );
    let implemented = validation.iter().filter(|it| it.2 == "implemented").count();
    let total = validation.len();
    let sentence = format!(
        "{implemented} of the {total} Level 3 Version 2 core rules of kind `validation` are \
         `implemented` in `spec-coverage/rules.csv` and {} are not",
        total - implemented,
    );
    for (file, text) in [
        ("src/lib.rs", crate_doc(include_str!("../lib.rs"))),
        ("README.md", include_str!("../../README.md").to_string()),
    ] {
        assert!(
            folded(&text).contains(&sentence),
            "{file} does not state the matrix's core rule counts: expected the sentence \
             `{sentence}`."
        );
    }
}

/// The README roadmap's per-package ratios are the crate's own numbers.
///
/// Every ratio the roadmap prints is derived here - the reported count from the rule table, the
/// rule count from the coverage matrix less the ids the package's appendix comments out - so a
/// package whose coverage moves cannot leave the roadmap claiming the old figure. A failure means
/// the README states a number the crate does not have; the message names the package and both
/// numbers. A ratio the check cannot read is a failure too, never a line it skips.
#[test]
fn the_readme_roadmap_ratios_are_the_crate_numbers() {
    let readme = folded(include_str!("../../README.md"));
    assert_eq!(
        readme.matches(" of its ").count(),
        ROADMAP_RATIOS.len(),
        "The README roadmap prints {} ratios and `ROADMAP_RATIOS` lists {}: a ratio the check does \
         not know is a number nothing derives.",
        readme.matches(" of its ").count(),
        ROADMAP_RATIOS.len(),
    );
    // The ids subtracted for `multi` are not rules this crate reports, so the adjustment cannot
    // take a reported rule away; an id of the rule table in that list would. They are rows of the
    // matrix (as `missing`), which is what the subtraction is defined against.
    for (package, ids) in APPENDIX_COMMENTED_OUT {
        let matrix = matrix_rows("3", "1", package);
        for id in *ids {
            assert!(
                !RuleSet::CORE.rules().iter().any(|rule| rule.id == *id),
                "`{id}` is a rule of the rule table and is listed as a commented-out rule of \
                 `{package}`."
            );
            assert!(
                matrix
                    .iter()
                    .any(|(rule, _kind, status)| rule == id && status == "missing"),
                "`{id}` is in `APPENDIX_COMMENTED_OUT` for `{package}`, but the coverage matrix \
                 has no `missing` row for it."
            );
        }
    }
    for (name, package) in ROADMAP_RATIOS {
        let (reported, rules) = readme_ratio(&readme, name);
        assert_eq!(
            reported,
            reported_rules(package),
            "The README says `{name}` reports {reported} of its {rules} rules, but the rule table \
             holds {} ids of the package.",
            reported_rules(package),
        );
        assert_eq!(
            rules,
            released_rules(package),
            "The README says `{name}` has {rules} rules, but the coverage matrix holds {} that the \
             package releases.",
            released_rules(package),
        );
    }
}

/// A row's `typed` column agrees with the namespace table in both directions.
///
/// The page's list of typed packages and the crate's namespace table are the same set: the check
/// above covers the direction from the published list, and this one covers a package the crate models
/// but the page forgot (which cannot happen for a published package without the check above failing,
/// and can happen for a row someone adds to the page as untyped while registering the namespace).
#[test]
fn the_page_and_the_namespace_table_model_the_same_packages() {
    let typed = rows()
        .into_iter()
        .filter(|it| it.typed.starts_with("yes"))
        .map(|it| it.package)
        .collect::<Vec<_>>();
    for package in modelled_packages() {
        assert!(
            typed.iter().any(|it| it == package),
            "The crate models `{package}` and the page does not say so."
        );
    }
    assert_eq!(
        typed.len(),
        modelled_packages().len(),
        "The page lists {} typed packages and the crate models {}.",
        typed.len(),
        modelled_packages().len()
    );
}

/// The `unmodelled-package` lint names exactly the packages the page calls out of scope.
///
/// The lint is the user-visible consequence of an untyped package (see
/// [`crate::validation`](crate::validation) and the page's own section on it), and its answer is
/// derived from the namespace table: a package the crate writes names with is typed, every other
/// package of the standard's shape is named. This test states the resulting set, so a package that is
/// typed without the page moving, or a namespace that is half-registered, fails here rather than in a
/// user's report.
#[test]
fn the_lint_names_exactly_the_untyped_packages() {
    let named = PUBLISHED_PACKAGES
        .iter()
        .copied()
        .filter(|package| crate::written_url_of(package).is_none())
        .collect::<Vec<_>>();
    assert_eq!(
        named,
        vec!["render", "spatial"],
        "The `unmodelled-package` lint names the packages this crate does not type."
    );
    // The page's `typed` column says the same of the three, and of no other package.
    for package in &named {
        let row = rows()
            .into_iter()
            .find(|it| it.package == *package)
            .unwrap_or_else(|| panic!("The page has no row for `{package}`."));
        assert!(
            row.typed.starts_with("no"),
            "The page says `{package}` is typed = {}, but the crate does not type it.",
            row.typed
        );
    }
    // The page's sentence has to name the set this test derived, not a remembered version of it: the
    // sentence is the one claim about the lint a reader acts on, and it is the claim this module can
    // hold to the derivation cheapest.
    let list = named.iter().map(|it| format!("`{it}`")).collect::<Vec<_>>();
    let sentence = format!("The lint names {} today", join_with_and(&list));
    assert!(
        page_text().contains(&sentence),
        "The page does not say which packages the lint names: expected the sentence `{sentence}`."
    );

    // The other direction, which is the property G3 and G4 cannot change: a package whose namespace is
    // in the table of published versions and whose tables the crate holds is never named, whatever
    // the page says. The lint decides by `written_url_of`, so this is the same question the lint asks.
    for package in modelled_packages() {
        assert!(
            crate::written_url_of(package).is_some(),
            "The crate models `{package}` and the lint would name it."
        );
    }
    // A package namespace of the standard's shape with no row in the table of published versions is
    // named too, which is what makes the lint's message honest about an invented package.
    for invented in ["appear", "extra"] {
        assert!(
            crate::written_url_of(invented).is_none(),
            "The page names `{invented}` as an invented package of the corpus, and the crate would \
             not report it."
        );
    }
    assert!(crate::written_url_of("render").is_none());
}

/// The page is reachable from the crate root and from `README.md`.
///
/// A page nobody links to is a page nobody reads, and the routing is the one claim of the page that no
/// number can express: the crate root lists it with the other documentation pages, and the README
/// points at it from the section that describes the specification.
#[test]
fn the_page_is_linked_from_the_crate_root_and_the_readme() {
    let root = include_str!("../lib.rs");
    assert!(
        root.contains("documentation::package_coverage"),
        "The crate root does not link the package coverage page."
    );
    let readme = include_str!("../../README.md");
    assert!(
        readme.contains("](docs/design/package-coverage.md)")
            || readme.contains("/documentation/package_coverage/index.html)"),
        "README.md does not link the package coverage page."
    );
    let specification = include_str!("../../docs/design/specification.md");
    assert!(
        specification.contains("package_coverage"),
        "docs/design/specification.md does not point at the package coverage page."
    );
}

/// The anchors the page promises are exactly the headings it has.
///
/// The page lists its anchors by hand because other documents link to them, so the list has to be
/// derived from the headings and compared with what the page prints: a new package section without a
/// line in the list would leave the book unable to find it, and a line without a heading would send a
/// reader to a section that does not exist.
#[test]
fn the_documented_anchors_are_the_sections() {
    let headings = PAGE
        .lines()
        .filter_map(|line| line.strip_prefix("## Package: "))
        .map(|it| format!("#package-{}", it.trim().replace(' ', "-")))
        .collect::<Vec<_>>();
    assert_eq!(
        headings.len(),
        PUBLISHED_PACKAGES.len() + 1,
        "The page has {} package sections; it should have one per published package and one for FBC \
         Version 3.",
        headings.len()
    );
    // The list is the paragraph that follows the sentence introducing it, up to the next blank line.
    let lines = PAGE.lines().collect::<Vec<_>>();
    let start = lines
        .iter()
        .position(|it| it.contains("so the anchors this page offers"))
        .expect("The page lists its anchors");
    let documented = lines[start..]
        .iter()
        .take_while(|it| !it.trim().is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("\n");
    for anchor in headings.iter() {
        assert!(
            documented.contains(anchor.as_str()),
            "The page has a section with the anchor `{anchor}` and its list of anchors does not \
             name it."
        );
    }
    // The list is a promise to other documents: the twelve published packages and the FBC row, and
    // nothing else.
    // The section order is the table's: the published packages in the order the table lists them,
    // with the FBC Version 3 section directly after the FBC one.
    let expected = PUBLISHED_PACKAGES
        .iter()
        .flat_map(|it| {
            let mut result = vec![format!("#package-{it}")];
            if *it == "fbc" {
                result.push("#package-fbc-version-3".to_string());
            }
            result
        })
        .collect::<Vec<_>>();
    assert_eq!(
        headings, expected,
        "The package sections of the page changed; other documents link to their anchors."
    );
}

/// The page compiles into the documentation as its own module, and the module's page table is the
/// module tree.
///
/// The bridge the two `contains()` calls this test replaces used to leave open: the `//!` table of
/// `documentation.rs` names five pages, and the module tree must declare exactly those five - one
/// `pub mod <name> {}` per row and one row per module - with each inlined page the `include_str!`
/// target of its own submodule and the fifth (`validation`) written here instead. A row without a
/// module, a module without a row, a link whose target is not the module's own path, and a swapped
/// `include_str!` target each fail here.
#[test]
fn the_page_is_a_documentation_module() {
    let documentation = include_str!("../documentation.rs");
    let lines = documentation.lines().collect::<Vec<_>>();

    // The table's rows, in the reading order the table prints: the first cell of every
    // `//! | [`name`](target) | ...` line, as (name, link target).
    let mut table: Vec<(&str, &str)> = Vec::new();
    for line in lines.iter() {
        let line = line.strip_prefix("//! ").unwrap_or(line);
        let Some(rest) = line.strip_prefix("| [`") else {
            continue;
        };
        let (name, rest) = rest
            .split_once("`]")
            .unwrap_or_else(|| panic!("The page table has a row whose link is not closed: {line}"));
        let target = rest
            .split_once('(')
            .and_then(|(_, target)| target.split_once(')'))
            .map(|(target, _)| target)
            .unwrap_or_else(|| panic!("The page table has a row without a link target: {line}"));
        table.push((name, target));
    }
    assert_eq!(
        table.len(),
        5,
        "The documentation module's page table holds {} rows; it lists five pages.",
        table.len()
    );

    // The module tree: every `pub mod <name> {}` declaration, with the `include_str!` target of the
    // attribute above it (there is none on the page that is written here).
    let mut modules: Vec<(&str, Option<&str>)> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let Some(rest) = line.strip_prefix("pub mod ") else {
            continue;
        };
        let name = rest
            .split_once(" {}")
            .map(|(name, _)| name)
            .unwrap_or_else(|| panic!("A module declaration is not `pub mod <name> {{}}`: {line}"));
        let attribute = lines.get(index.wrapping_sub(1)).copied().unwrap_or("");
        let included = attribute
            .strip_prefix("#[doc = include_str!(\"")
            .and_then(|rest| rest.split_once('"').map(|(target, _)| target));
        modules.push((name, included));
    }

    // One row per module and one module per row (the two lists print in different orders - the
    // table is the reading order, the declarations are the source order - so the comparison is a
    // set comparison).
    let table_names = table.iter().map(|(name, _)| *name).collect::<Vec<_>>();
    let module_names = modules.iter().map(|(name, _)| *name).collect::<Vec<_>>();
    for name in &table_names {
        assert!(
            module_names.contains(name),
            "The page table lists `{name}` and the module tree does not declare it."
        );
    }
    for name in &module_names {
        assert!(
            table_names.contains(name),
            "The module tree declares `{name}` and the page table does not list it."
        );
    }
    // Every row's link is the module's own path, and the four inlined pages are the design
    // documents each submodule includes (the order here is the table's).
    for (name, target) in &table {
        assert_eq!(
            *target,
            format!("crate::documentation::{name}"),
            "The page table's `{name}` row links to `{target}`."
        );
    }
    let included = modules
        .iter()
        .filter_map(|(name, included)| included.map(|target| (*name, target)))
        .collect::<Vec<_>>();
    assert_eq!(
        included.len(),
        4,
        "Four of the five pages are included documents; the module tree includes {}.",
        included.len()
    );
    for (name, target) in &included {
        assert_ne!(
            *name, "validation",
            "The validation page is written in the module, not included."
        );
        assert!(
            target.starts_with("../docs/design/") && target.ends_with(".md"),
            "The `{name}` submodule includes `{target}`, which is not a design document."
        );
    }

    // The module this file reads is the package coverage page the table links (the two constants
    // are the same text), and the page keeps the corpus claim it restates for a search.
    assert!(documentation.contains("docs/design/package-coverage.md"));
    assert!(PAGE.contains("# SBML package coverage"));
    assert!(PAGE.contains("no document of the compiled corpus binds"));
}
