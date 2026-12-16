//! The program and the install block of `README.md`, held to the example and the manifest they come
//! from: a change to one without the other fails here instead of shipping a stale front page.
//!
//! This is an integration target because it reads files that do not ship (the examples), see
//! `docs/design/decisions.md` (D10). The numbers of the documentation are checked in
//! `src/documentation/tests.rs`.

use std::path::Path;

/// The text of a file, by its path from the crate root.
fn read(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read `{relative}`: {error}"))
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
