#!/usr/bin/env python3
"""Inventory the elements and attributes a RelaxNG package schema defines.

Namespace resolution (the RelaxNG rules, restricted to what these schemas use):
  * a prefixed name ``p:local`` resolves through the ``xmlns:p`` binding in scope;
  * an ``ns`` attribute on the ``<element>``/``<attribute>`` overrides everything;
  * otherwise an unprefixed name takes the grammar-level ``ns`` attribute;
  * a grammar with no ``ns`` attribute leaves unprefixed names in no namespace.

Each name is then bucketed by the namespace it lands in:
  * package  - a URL of the shape ``.../level3/<ver>/<pkg>/<pkgver>`` for this schema's package;
  * core     - a URL ending in ``/core``, or no namespace at all;
  * mathml   - the MathML namespace;
  * other    - anything else (xsi, foreign).

Usage: rng_inventory.py <file.rng> [...] [--json]
"""

from __future__ import annotations

import json
import sys
import xml.etree.ElementTree as ET

MATHML = "http://www.w3.org/1998/Math/MathML"


def namespace_bindings(path: str) -> dict[str, str]:
    """Every ``xmlns:prefix`` binding in the file, first binding wins."""
    result: dict[str, str] = {}
    for event, payload in ET.iterparse(path, events=("start-ns",)):
        prefix, url = payload
        result.setdefault(prefix, url)
    return result


def package_marker(ns_map: dict[str, str], default_ns: str) -> str:
    """The ``/<pkg>/`` segment of the package's own namespace URL, or ''."""
    candidates = [default_ns] + list(ns_map.values())
    for url in candidates:
        if "/level3/" not in url or url.endswith("/core"):
            continue
        parts = url.rstrip("/").split("/")
        if len(parts) >= 2:
            return "/" + parts[-2] + "/"
    return ""


def classify(url: str, marker: str) -> str:
    if url == MATHML:
        return "mathml"
    if marker and "/level3/" in url and marker in url:
        return "package"
    if url == "" or url.endswith("/core"):
        return "core"
    return "other"


def inventory(path: str) -> dict:
    ns_map = namespace_bindings(path)
    root = ET.parse(path).getroot()
    default_ns = root.attrib.get("ns", "")
    marker = package_marker(ns_map, default_ns)

    elements: list[tuple[str, str]] = []
    attributes: list[tuple[str, str]] = []
    for node in root.iter():
        tag = node.tag.split("}", 1)[1] if "}" in node.tag else node.tag
        if tag not in ("element", "attribute"):
            continue
        name = node.attrib.get("name")
        if name is None:
            continue
        if ":" in name:
            prefix, local = name.split(":", 1)
            url = ns_map.get(prefix, "")
        else:
            local = name
            url = node.attrib.get("ns", default_ns)
        (elements if tag == "element" else attributes).append((local, url))

    def summarize(pairs: list[tuple[str, str]]) -> dict:
        by_bucket: dict[str, dict[str, int]] = {}
        for local, url in pairs:
            bucket = classify(url, marker)
            by_bucket.setdefault(bucket, {})
            by_bucket[bucket][local] = by_bucket[bucket].get(local, 0) + 1
        return {
            bucket: {"raw": sum(names.values()), "unique": sorted(names)}
            for bucket, names in sorted(by_bucket.items())
        }

    return {
        "file": path,
        "package_marker": marker,
        "grammar_ns": default_ns,
        "xmlns": ns_map,
        "elements": summarize(elements),
        "attributes": summarize(attributes),
    }


def main() -> None:
    as_json = "--json" in sys.argv
    files = [a for a in sys.argv[1:] if not a.startswith("--")]
    if not files:
        print("usage: rng_inventory.py <file.rng> [...] [--json]", file=sys.stderr)
        raise SystemExit(2)
    results = []
    for path in files:
        try:
            results.append(inventory(path))
        except (OSError, ET.ParseError) as error:
            print(f"FAIL: cannot read a RelaxNG schema from {path}: {error}", file=sys.stderr)
            raise SystemExit(1) from error
    if as_json:
        print(json.dumps(results, indent=2, sort_keys=True))
        return
    for r in results:
        print(f"== {r['file']}  (marker {r['package_marker'] or '?'})")
        for kind in ("elements", "attributes"):
            for bucket, info in r[kind].items():
                names = " ".join(info["unique"])
                print(
                    f"   {kind:10s} {bucket:8s} raw={info['raw']:3d} "
                    f"unique={len(info['unique']):3d}  {names}"
                )
        print()


if __name__ == "__main__":
    main()
