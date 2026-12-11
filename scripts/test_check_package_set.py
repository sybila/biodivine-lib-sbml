#!/usr/bin/env python3
"""Exercise the packaged-file check against an isolated Cargo package."""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


CHECKER = Path(__file__).with_name("check_package_set.py").resolve()


class PackageSetTests(unittest.TestCase):
    def test_literal_targets_must_ship(self):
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
            exclusions = ", ".join(f'"/{path}"' for path in paths)
            manifest.write_text(f"{package}exclude = [{exclusions}]\n", encoding="utf-8")
            command = [sys.executable, str(CHECKER), "--crate", str(crate)]

            result = subprocess.run(command, capture_output=True, text=True)
            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            for path in paths:
                self.assertIn(f"missing from the package: {path}  ", result.stdout)

            manifest.write_text(package, encoding="utf-8")
            result = subprocess.run(command, capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)


if __name__ == "__main__":
    unittest.main()
