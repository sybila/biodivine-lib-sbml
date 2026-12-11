#!/usr/bin/env python3
"""Exercise the packaged-file check against an isolated Cargo package."""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


CHECKER = Path(__file__).with_name("check_package_set.py").resolve()


class PackageSetTests(unittest.TestCase):
    def test_package_set_and_macros_dependency(self):
        with tempfile.TemporaryDirectory() as directory:
            crate = Path(directory)
            (crate / "src").mkdir()
            (crate / "docs").mkdir()
            (crate / "README.md").touch()
            (crate / "LICENSE").touch()
            paths = ["docs/plain.txt", "docs/raw.txt", "docs/raw-hashes.txt", "docs/diagram.svg"]
            for path in paths:
                (crate / path).touch()
            (crate / "src/lib.rs").write_text(
                'const PLAIN: &str = include_str!("../docs/plain.txt");\n'
                'const RAW: &str = include_str! (r"../docs/raw.txt",);\n'
                'const HASHED: &str = include_str!(r##"../docs/raw-hashes.txt"##);\n'
                '#[embed_doc_image("diagram", r#"docs/diagram.svg"#)]\n'
                'pub struct Diagram;\n',
                encoding="utf-8",
            )
            manifest = crate / "Cargo.toml"
            package = '[package]\nname = "package-set-test"\nversion = "0.1.0"\nedition = "2021"\n'
            macros_dependency = (
                '{ package = "biodivine-lib-sbml-macros", '
                'path = "sbml-macros", version = "0.1.0" }\n'
            )
            dependencies = f"\n[dependencies]\nsbml-macros = {macros_dependency}"
            subcrates = {
                "sbml-macros": "biodivine-lib-sbml-macros",
                "biodivine-lib-sbml-py-sys": "biodivine-lib-sbml-py-sys",
                "sbml-test-suite": "sbml-test-suite",
            }
            for directory_name, crate_name in subcrates.items():
                subcrate = crate / directory_name
                (subcrate / "src").mkdir(parents=True)
                (subcrate / "src/lib.rs").touch()
                (subcrate / "Cargo.toml").write_text(
                    f'[package]\nname = "{crate_name}"\nversion = "0.1.0"\npublish = false\n',
                    encoding="utf-8",
                )
            exclusions = ", ".join(f'"/{path}"' for path in [*subcrates, *paths])
            manifest.write_text(
                f"{package}exclude = [{exclusions}]\n{dependencies}", encoding="utf-8"
            )
            command = [sys.executable, str(CHECKER), "--crate", str(crate)]

            result = subprocess.run(command, capture_output=True, text=True)
            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            for path in paths:
                self.assertIn(f"missing from the package: {path}  ", result.stdout)

            exclusions = ", ".join(f'"/{path}"' for path in subcrates)
            manifest.write_text(
                f"{package}exclude = [{exclusions}]\n{dependencies}", encoding="utf-8"
            )
            result = subprocess.run(command, capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

            for entry, diagnostic in (
                ('"0.1.0"', "requires a local path"),
                (
                    macros_dependency.replace('path = "sbml-macros"', 'path = "sbml-test-suite"'),
                    "requires a local path",
                ),
                (
                    macros_dependency.replace(
                        'package = "biodivine-lib-sbml-macros"', 'package = "sbml-test-suite"'
                    ),
                    "requires the macros package",
                ),
            ):
                with self.subTest(entry=entry):
                    manifest.write_text(
                        f"{package}exclude = [{exclusions}]\n\n[dependencies]\n"
                        f"sbml-macros = {entry}\n",
                        encoding="utf-8",
                    )
                    result = subprocess.run(command, capture_output=True, text=True)
                    self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                    self.assertIn(diagnostic, result.stdout)


if __name__ == "__main__":
    unittest.main()
