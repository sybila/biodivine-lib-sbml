#!/usr/bin/env python3
"""Check that the packaged file set agrees with the sources that need it.

`cargo package --list` prints the files the `.crate` will carry. Nothing else in this repository
reads that list, so a stale `[package] exclude` in `Cargo.toml` - an entry that drops a file the
shipped sources name, or a missing entry that ships a file nobody needs - is invisible until
somebody downloads the crate. This check closes that gap, and it does so without a registry lookup
and without a build: `--list` resolves the file set alone, so it runs on a dirty checkout and in a
container with no network.

Three lists, and the reason each is a separate one:

* the **allow** list is what the package may carry at all: the eleven top-level entries of a released
  crate, each with the reason it is there. A path whose first component is not one of them fails the
  check, whatever it is and whether or not anything names it. Without this list "the package carries
  nothing else" would be a claim about the deny patterns rather than about the package - a new
  directory, or a stray file at the crate root, would ship unnoticed.
* the **deny** list is the repository's development material - the review ledger, the corpus and its
  result dumps, the fixtures, the scripts, the wrapper crate, the examples and the integration
  targets. Every entry is a pattern matched against the shipped path, and every entry carries the
  reason it is not published. A path that matches one is a failure even if nothing needs it: the
  `.crate` is what a reader downloads, and it must not carry the repository's working files.
* the **require** list is derived from the sources rather than written down, so that it cannot rot.
  Every Rust source under `src/` in the working tree must be in the set (a `src/` file that does not
  ship is a module the packaged crate cannot compile - that is defect #85); and every path a shipped
  source names with `include_str!` or `embed_doc_image` must be in the set (that is defect #180).
  `README.md`, `LICENSE` and the design pages are required by name, because rustdoc and the
  manifest's own `readme` key need them.

One rule is not a list: **no shipped `src/` source may name a `[dev-dependencies]` crate**. The
names are read from `cargo metadata --no-deps` rather than written down, and a mention by the Rust
identifier - the underscored form, `sbml_test_suite` - inside a file that ships fails the check. The
published manifest drops a versionless path dev-dependency, so such a file makes the packaged
crate's own tests fail to compile; that is defect #179, and moving the corpus walk to `tests/corpus.rs`
is what removed the crate's one instance (#179, `docs/design/decisions.md` D10). The check is
textual and therefore narrow, and the two shapes it would flag wrongly are named rather than hidden:
a `#[cfg(test)]`-only mention in a shipped source is reported although it never compiles outside this
repository (there is no such mention today - the check prints the count it found), and a *string*
that happens to equal a dependency's name is reported although it is not an import (a feature name,
for instance; the corpus feature is named `sbml_test_suite` and is gated only in `tests/corpus.rs`,
which does not ship). If a legitimate cfg-gated mention ever appears, the check should become
cfg-aware; the alternative - an allow-list of the lines to skip - would be the hand-written list this
script exists to avoid.

The check does not claim the unpacked crate's tests *pass*: 127 of the library's tests read a
document from `test-inputs/`, which is deliberately not shipped. What it claims is the mechanical
invariant that a release can be held to - the packaged sources are complete, the package carries
nothing besides the entries it is allowed to carry, and no file it carries wants a dependency the
published manifest does not declare. `docs/design/decisions.md` (D11) states the decision this gate
enforces.

One thing the check reads is not a file of the package: the **four-crate version ladder**. The root
manifest's `sbml-macros` dependency must name the package in `sbml-macros/Cargo.toml` and point to
its directory. The published root crate resolves it from the registry, so the requirement in
`Cargo.toml` must equal the version in `sbml-macros/Cargo.toml`. The two development crates,
`biodivine-lib-sbml-py-sys` and `sbml-test-suite`, must each keep `publish = false`, or a release
tries to publish a crate that has no registry entry. The numbers are parsed from the manifests
rather than written down here, so a version bump is a change to the manifests and nothing else
(`docs/design/decisions.md`, D19).

Usage::

    python3 scripts/check_package_set.py            # check the working tree
    python3 scripts/check_package_set.py --crate .  # check another checkout
    cargo package --list --allow-dirty              # the list this check reads, printed
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

CRATE_ROOT = Path(__file__).resolve().parent.parent

# The manifests of the four-crate version ladder: the root crate, the macros crate it depends on,
# and the two crates that are never published. `docs/design/decisions.md` (D19) states the ladder.
MACROS_MANIFEST = "sbml-macros/Cargo.toml"
UNPUBLISHED_MANIFESTS = (
    "biodivine-lib-sbml-py-sys/Cargo.toml",
    "sbml-test-suite/Cargo.toml",
)

# The paths the package may carry, as top-level entries, with the reason each one is published. A
# path whose first component is not named here is a failure: this is what makes "the package carries
# nothing else" a property of the whole file set rather than of the deny patterns. It is
# `cargo package --list`'s eleven first components, measured rather than guessed - `.cargo_vcs_info.json`
# and `Cargo.toml.orig` are cargo's own additions to the `.crate`, not files of the repository.
ALLOW: list[tuple[str, str]] = [
    (".cargo_vcs_info.json", "cargo writes it into the `.crate` to record the release revision"),
    ("Cargo.lock", "cargo resolves the release's dependency versions into it"),
    ("Cargo.toml", "the manifest cargo rewrites for the registry"),
    ("Cargo.toml.orig", "the manifest of the repository, beside the rewritten one"),
    ("LICENSE", "the manifest declares the MIT licence"),
    ("README.md", "the manifest's `readme` key, and the crate documentation links it"),
    ("docs", "the design pages, which rustdoc `include_str!`-s"),
    ("docs-images", "the class diagrams, which `embed_doc_image` embeds"),
    ("spec-coverage", "the coverage matrix `src/documentation/tests.rs` `include_str!`-s"),
    ("src", "the library itself"),
    ("validated-rules.txt", "the comparison set `src/documentation/tests.rs` `include_str!`-s"),
]

# The paths the `.crate` must not carry, with the reason each one is a failure. A pattern is a
# prefix match on the whole path or on a leading directory; `*` matches within one path component.
DENY: list[tuple[str, str]] = [
    ("review-notes.md", "the review ledger is local, uncommitted and never published"),
    ("test_suite_*.txt", "the corpus result dumps are regenerated by the corpus gate"),
    (".github", "continuous integration is not part of the crate"),
    (".gitignore", "the repository's ignore rules say nothing to a consumer"),
    (".pr_agent.toml", "the review bot's configuration is repository tooling"),
    (".releasenotes.yml", "the release-notes configuration is repository tooling"),
    ("AGENTS.md", "the maintainer instructions are repository documentation"),
    ("Makefile", "the make targets are repository tooling"),
    ("VALIDATION.md", "the validation report describes the corpus, which is not shipped"),
    ("biodivine-lib-sbml-py-sys", "the Python wrappers are a crate of their own"),
    ("examples", "the examples read the corpus and the fixtures"),
    ("sbml-test-suite", "the harness is `publish = false`"),
    ("scripts", "the checks and generators are repository tooling"),
    ("syntactic", "the corpus is a download, not a source file"),
    ("test-inputs", "the fixtures are somebody else's documents, and are not redistributed"),
    ("tests", "the integration targets need the harness, which is `publish = false`"),
    ("venv", "the local virtual environment is not a source file"),
]

# The paths the `.crate` must carry, by name, with the reason each one is required.
REQUIRE: list[tuple[str, str]] = [
    ("Cargo.toml", "the manifest itself"),
    ("LICENSE", "the manifest declares the MIT licence"),
    ("README.md", "the manifest's `readme` key and the crate documentation link it"),
]

# A raw string closes with a quote and the same number of hashes as its opening delimiter.
_PATH_LITERAL = (
    r'(?:"(?P<quoted>[^"\n]+)"|r(?P<hashes>#*)"(?P<raw>(?:(?!"(?P=hashes)).)+)"(?P=hashes))'
)
_INCLUDE = re.compile(r'\binclude_str!\s*\(\s*' + _PATH_LITERAL + r'\s*,?\s*\)')
_EMBED_IMAGE = re.compile(r'\bembed_doc_image\s*\(\s*"[^"]*"\s*,\s*' + _PATH_LITERAL + r'\s*,?\s*\)')


def identifier(name: str) -> re.Pattern[str]:
    """`name` as a whole Rust identifier: no adjacent alphanumeric or underscore character.

    The boundary matters in both directions. A plain substring search for the underscored form
    cannot match the hyphenated name of the dependency, which is what makes the URL in
    `src/math/tests.rs` (it points at the test suite's releases) a non-match rather than a false
    positive; and it must not match a longer identifier that merely ends in the same text.
    """
    return re.compile(rf"(?<![0-9A-Za-z_]){re.escape(name)}(?![0-9A-Za-z_])")


def packaged_files(crate: Path) -> list[str]:
    """The file set `cargo package --list` prints for `crate`."""
    result = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--quiet"],
        cwd=crate,
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        print(result.stdout, end="")
        print(result.stderr, end="", file=sys.stderr)
        raise SystemExit("cargo package --list failed; the file set is not readable.")
    return sorted(line.strip() for line in result.stdout.splitlines() if line.strip())


def matches(pattern: str, path: str) -> bool:
    """Whether a deny pattern matches `path` at the crate root or at a directory boundary."""
    if pattern.endswith(".txt") and "*" in pattern:
        # `test_suite_*.txt`: a component pattern at the crate root.
        prefix, suffix = pattern.split("*", 1)
        return "/" not in path and path.startswith(prefix) and path.endswith(suffix)
    return path == pattern or path.startswith(pattern + "/")


def named_paths(crate: Path, source: Path) -> list[tuple[str, str]]:
    """Every path `source` names by macro, as `(path relative to the crate root, why)`.

    The two macros resolve their argument differently. `include_str!` is a standard macro and its
    path is relative to the file that writes it; `#[embed_doc_image]` is a proc-macro of
    `embed-doc-image` and reads its path from the crate root, which is where the figures live.
    """
    origin = source.relative_to(crate).as_posix()
    text = source.read_text(encoding="utf-8", errors="replace")
    named: list[tuple[str, str]] = []
    for pattern, base in ((_INCLUDE, source.parent), (_EMBED_IMAGE, crate)):
        for match in pattern.finditer(text):
            literal = match.group("quoted") or match.group("raw")
            try:
                path = (base / literal).resolve().relative_to(crate).as_posix()
            except ValueError:
                # A target that resolves outside the crate root can never be in the file set, so it
                # is reported by its literal and fails the check.
                path = literal
            named.append((path, f"named by `{origin}`"))
    return named


def required_from_sources(crate: Path, shipped: set[str]) -> list[tuple[str, str]]:
    """Every `(path, why)` the crate's sources require, from `src/` itself and from its macros."""
    required: dict[str, str] = {}
    for source in sorted(crate.glob("src/**/*.rs")):
        relative = source.relative_to(crate).as_posix()
        required[relative] = (
            "a Rust source under `src/`, so the packaged crate does not build without it"
        )
        if relative in shipped:
            required.update(dict(named_paths(crate, source)))
    return sorted(required.items())


def dev_dependencies(crate: Path) -> list[str]:
    """The `[dev-dependencies]` of the package at `crate`, as Rust identifiers.

    Read from `cargo metadata --no-deps`, which parses the manifest without resolving the
    dependency graph. Its `dependencies` array carries every dependency with a `kind` (`dev` for a
    development dependency, `null` for a normal one), a renamed dependency contributes the name the
    sources use (`rename`) rather than the name of the crate it points at, and each hyphen in the
    result becomes an underscore.
    """
    result = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1", "--quiet"],
        cwd=crate,
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        print(result.stderr, end="", file=sys.stderr)
        raise SystemExit("cargo metadata failed; the development dependencies are not readable.")
    manifest = (crate / "Cargo.toml").resolve()
    for package in json.loads(result.stdout)["packages"]:
        if Path(package["manifest_path"]).resolve() == manifest:
            return sorted(
                {(dependency["rename"] or dependency["name"]).replace("-", "_")
                 for dependency in package["dependencies"]
                 if dependency["kind"] == "dev"}
            )
    raise SystemExit(f"cargo metadata reported no package for {manifest}.")


def dev_dependency_mentions(
    crate: Path, shipped: set[str], names: list[str]
) -> list[tuple[str, str, str]]:
    """Every `(path, line, dependency)` where a shipped `src/` source names a dev-dependency."""
    patterns = [(name, identifier(name)) for name in names]
    mentions: list[tuple[str, str, str]] = []
    for path in sorted(p for p in shipped if p.startswith("src/") and p.endswith(".rs")):
        text = (crate / path).read_text(encoding="utf-8", errors="replace")
        for number, line in enumerate(text.splitlines(), 1):
            for name, pattern in patterns:
                if pattern.search(line):
                    mentions.append((path, str(number), name))
    return mentions


def manifest(crate: Path, relative: str) -> dict:
    """The parsed TOML of `relative`, a manifest under `crate`."""
    path = crate / relative
    try:
        return tomllib.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        raise SystemExit(f"{relative} is missing; the version ladder is not readable.")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"{relative} is not valid TOML: {error}")


def version_ladder(crate: Path) -> list[str]:
    """Every problem with the four-crate version ladder, read from the manifests themselves.

    The root dependency must name the package in `sbml-macros/Cargo.toml` and point to its local
    directory. The path is dropped from the published manifest, so the registry requirement must
    match the version declared there. The wrapper crate and the test-suite harness must each say
    `publish = false` (`docs/design/decisions.md`, D19).
    """
    problems: list[str] = []
    root = manifest(crate, "Cargo.toml")
    macros = manifest(crate, MACROS_MANIFEST).get("package", {})
    dependency = root.get("dependencies", {}).get("sbml-macros", {})
    if isinstance(dependency, str):
        dependency = {"version": dependency}
    path = dependency.get("path")
    macros_dir = (crate / MACROS_MANIFEST).parent
    if not isinstance(path, str) or not path or (crate / path).resolve() != macros_dir.resolve():
        problems.append(
            "the version ladder requires a local path: Cargo.toml's `sbml-macros` dependency "
            f"must point to the directory containing {MACROS_MANIFEST}"
        )
    if dependency.get("package", "sbml-macros") != macros.get("name"):
        problems.append(
            "the version ladder requires the macros package: Cargo.toml's `sbml-macros` "
            f"dependency must name `{macros.get('name')}` as declared in {MACROS_MANIFEST}"
        )
    required = dependency.get("version")
    declared = macros.get("version")
    if required is None:
        problems.append(
            "the version ladder has no requirement: Cargo.toml's `[dependencies]` declares no "
            "`sbml-macros` entry with a `version`, which the published dependency requires "
            f"({MACROS_MANIFEST} declares {declared})"
        )
    elif required != declared:
        problems.append(
            f"the version ladder is broken: Cargo.toml requires sbml-macros {required}, but "
            f"{MACROS_MANIFEST} declares {declared}  (the published root crate resolves the "
            f"macros crate from the registry, so the two numbers are one)"
        )
    for relative in UNPUBLISHED_MANIFESTS:
        publish = manifest(crate, relative).get("package", {}).get("publish")
        if publish is not False:
            stated = "no `publish` key" if publish is None else f"`publish = {publish}`"
            problems.append(
                f"published, but must not be: {relative} declares {stated}, not "
                f"`publish = false`  (the crate is development tooling with no registry entry)"
            )
    return problems


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--crate",
        type=Path,
        default=CRATE_ROOT,
        help="the crate to check (default: the repository this script lives in)",
    )
    args = parser.parse_args()
    crate = args.crate.resolve()

    shipped_list = packaged_files(crate)
    shipped = set(shipped_list)

    required = dict(REQUIRE)
    required.update(dict(required_from_sources(crate, shipped)))
    development = dev_dependencies(crate)

    src_count = len(list(crate.glob("src/**/*.rs")))
    problems: list[str] = []
    for pattern, why in DENY:
        for path in shipped_list:
            if matches(pattern, path):
                problems.append(f"shipped, but must not be: {path}  ({why})")
    allowed = {entry for entry, _ in ALLOW}
    for entry in sorted({path.split("/", 1)[0] for path in shipped_list} - allowed):
        problems.append(
            f"shipped, but not an allowed entry: {entry}  (the package carries "
            f"{len(ALLOW)} top-level entries; `Cargo.toml`'s `[package] exclude` is what keeps a "
            f"path out)"
        )
    for path, why in sorted(required.items()):
        if path not in shipped:
            problems.append(f"missing from the package: {path}  ({why})")
    for path, line, name in dev_dependency_mentions(crate, shipped, development):
        problems.append(
            f"names a development dependency: {path}:{line}  (`{name}` is in `[dev-dependencies]`, "
            f"which the published manifest does not carry; the code that needs it belongs in "
            f"`tests/`)"
        )
    problems.extend(version_ladder(crate))

    for problem in problems:
        print(problem)
    if problems:
        print(
            f"the package does not agree with its sources: {len(problems)} problem(s) over "
            f"{len(shipped_list)} packaged files. The file set is `cargo package --list`; the "
            f"rules are `scripts/check_package_set.py`, and `docs/design/decisions.md` states why "
            f"(D11 for what ships, D19 for the version ladder)."
        )
        return 1

    print(
        f"The packaged file set agrees with the sources: {len(shipped_list)} files over the "
        f"{len(ALLOW)} top-level entries the package may carry; every one of the {src_count} `src/` "
        f"sources ships, every `include_str!` and `embed_doc_image` target of a shipped source is "
        f"present, none of the {len(DENY)} development paths is packaged, and no shipped source "
        f"names any of the {len(development)} `[dev-dependencies]` crates. The four-crate version "
        f"ladder holds: the root crate points to the package and version in `{MACROS_MANIFEST}`, "
        f"and the {len(UNPUBLISHED_MANIFESTS)} development crates say `publish = false`."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
