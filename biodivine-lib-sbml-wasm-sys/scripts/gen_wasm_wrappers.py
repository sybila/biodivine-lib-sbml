#!/usr/bin/env python3
"""Generate the `wasm-bindgen` wrapper classes of `biodivine-lib-sbml-wasm-sys`.

The generator consumes the *same* inventory as the Python wrappers: it imports
`biodivine-lib-sbml-py-sys/scripts/public_surface.py` (and reuses its signature readers from
`gen_wrappers.py`), so a public item that matches no classification rule fails this run exactly
the way it fails the Python gates, and the two layers can never disagree about what the public
surface is. The Python layer's behaviour is untouched: this script only imports its scripts.

What is generated (workbench spec, tasks A1 and A2):

  * one `#[wasm_bindgen]` class per `#[sbml_object]` wrapper type of the library, with the
    flattened accessors of section 5.1: a property becomes `getFoo()` / `setFoo(value)` /
    `clearFoo()`; a child becomes `getFoo()` / `createFoo()` / `clearFoo()`; a list becomes a
    `FooList` class (the `sbml_wasm_list!` macro of `src/list.rs`);
  * the shared member implementations live in the hand-written `src/class_macro.rs`; this script
    emits one small method per member that calls a helper, so the failure model is written once;
  * the members a class inherits from a library trait (`SBase`, `SbmlObject`, `XmlWrapper`,
    `Rule`, `SimpleSpeciesReference`) are written once, as the arms of the
    `sbml_wasm_inherited!` macro (`src/generated/inherited.rs`), and each class lists the arms it
    takes: `wasm-bindgen` has no inheritance, and a copy per class was more than half of the
    generated code. The JavaScript surface is the same as with the copies;
  * the dispatch table (`src/generated/dispatch.rs`): given a generic element, the typed class
    for its tag and namespace, most specific first, falling back to the generic `XmlElement`;
  * the manifest (`src/generated/manifest.rs`): `sbmlManifest()`, the section 5.5 schema with
    the per-member package of origin and — read from the library's reference table at run time —
    the `refKind`/`refTargets` of every reference attribute and the `SIdRef` type of the
    `SId`-typed ones (task A4);
  * `BINDINGS.md`: the contract of the layer — the rules, the deferral table of what is not
    expressed yet (and the task that will), and the inventory counts.

What is deliberately **not** generated yet, and why (the deferral table in the script): the
constructors and the document-handle plumbing arrive with the editing work (C4), and the infix
bridge with A3. A member the generator cannot express is *not* silently skipped: it either has a
shape here, or it belongs to a deferral family with a written reason, or the run fails — the same
contract as the Python generator.

Usage, from the repository root:

    python3 biodivine-lib-sbml-wasm-sys/scripts/gen_wasm_wrappers.py            # write
    python3 biodivine-lib-sbml-wasm-sys/scripts/gen_wasm_wrappers.py --check    # gate
    python3 biodivine-lib-sbml-wasm-sys/scripts/gen_wasm_wrappers.py --report   # the members and
                                                                                # deferrals

The generated files carry a header that says so; they are committed, and `--check` (wired into
`scripts/verify.sh`) fails when they are stale.
"""

from __future__ import annotations

import argparse
import os
import re
import sys
from dataclasses import dataclass, field

HERE = os.path.dirname(os.path.abspath(__file__))
CRATE_DIR = os.path.dirname(HERE)  # biodivine-lib-sbml-wasm-sys/
REPO_DIR = os.path.dirname(CRATE_DIR)  # biodivine-lib-sbml/
PY_SYS_SCRIPTS = os.path.join(REPO_DIR, "biodivine-lib-sbml-py-sys", "scripts")

# The inventory and its classification live next door in the Python wrapper scripts; this script
# imports them and does not modify them (the Python gates keep passing byte for byte).
sys.path.insert(0, PY_SYS_SCRIPTS)
import gen_wrappers as gw  # noqa: E402  (the signature readers of the Python generator)
import public_surface as ps  # noqa: E402  (the inventory and its classification)

OUT_DIR = os.path.join(CRATE_DIR, "src", "generated")
BINDINGS_OUT = os.path.join(CRATE_DIR, "BINDINGS.md")

#: The value types `src/values.rs` implements `WasmValue` for. An attribute whose value type is not
#: here stops the run: teach `values.rs` the type (it is one `impl` block) or classify it.
KNOWN_VALUE_TYPES = {
    "String",
    "bool",
    "f64",
    "u32",
    "SId",
    "MetaId",
    "SboTerm",
    "BaseUnit",
    "CnType",
    "FbcType",
    "GroupKind",
    "Role",
    "XsiType",
    "Relation",
    "RepresentationType",
    "BindingStatus",
    "Sign",
    "TransitionInputEffect",
    "TransitionOutputEffect",
}

#: The child element types the generated code can wrap: every generated class, plus the generic
#: `XmlElement` (the notes, the annotation, and the one dynamic child).
WRAPPED_ELEMENT_TYPES = {"XmlElement"}

#: The deferral families: a bound member of a wrapper class whose rule is listed here is *not*
#: expressed in task A1, with the reason and the task that picks it up. `--report` prints the
#: table; a bound member whose rule is in neither the expressed set nor this table fails the run.
#:
#: rule -> (reason, task that expresses it)
DEFERRALS = {
    "constructor": (
        "A constructor takes the `Document` handle and validates its identifier arguments; the "
        "document-handle plumbing and the create/delete dialogs arrive with the editing work "
        "(workbench spec, section 9.1 task C4). Lists, getters and the generic element wrapper "
        "cover the read-only viewer without it.",
        "C4",
    ),
    "xml-default": (
        "The `XmlDefault::default(document)` constructor is the constructor family above: it "
        "needs the same document-handle plumbing.",
        "C4",
    ),
    "lookup": (
        "The lookups (`find_by_sid` and friends) take or return handles the editing work wires; "
        "the viewer reaches every object through the lists and the children.",
        "C4",
    ),
    "sbml-object-identity": (
        "The identity surface (`ELEMENT_NAME`, `ELEMENT_NAMESPACE`, `matches_element`, "
        "`try_from_element`) is the input of the dispatch table of `XmlElement.typed()`; it "
        "arrives with the manifest and the dispatch (task A2).",
        "A2",
    ),
    "subtype-cast": (
        "The subtype casts are reachable once `XmlElement.typed()` dispatches (task A2); "
        "per-class cast methods are the A2 dispatch's companion.",
        "A2",
    ),
    "wrapper-accessor": (
        "An inherent method of a wrapper type that is neither an attribute nor a child view (a "
        "count, a decoded value): each shape is bound one at a time as the workbench needs it, "
        "starting with the manifest work (task A2).",
        "A2",
    ),
    "associated-fn-pointer": (
        "The `SbmlObject::CONSTRUCT` function pointer has no JavaScript value; the constructor "
        "family above replaces it when it lands.",
        "C4",
    ),
}

#: --------------------------------------------------------------------------------------------
#: The task A2 tables: the source facts the dispatch table and the manifest are generated from.
#:
#: The dispatch table and the manifest need facts the rustdoc inventory does not carry: the
#: *declared* element identity of every wrapper type (`ELEMENT_NAME`, `ELEMENT_NAMESPACE`,
#: `XSI_TYPE` live as Rust constants, and rustdoc renders a constant without its value), the
#: package a package-extended attribute or child belongs to (it is written as an `NS_*` constant
#: in the accessor body), and the values an enumeration spells (they live in a `Display`
#: implementation or in `strum` attributes). The Python layer reads the same kind of source fact
#: (`public_surface.py` marks the wrapper types and reads the inheritance declarations from the
#: source for exactly this reason), so this generator reads them the same way. Every fact that
#: cannot be read fails the run: nothing here is allowed to fall back to a guess.
#: --------------------------------------------------------------------------------------------

#: The library module of a generated class and the package the manifest names it by. Almost every
#: module is its package; the two exceptions are data with a reason: the library module
#: `constraint` *is* the `fbc` package (the module page says so), and `math` is the MathML element
#: layer, which is not an SBML package at all — the manifest names it `mathml`, and a consumer
#: gates only the SBML package names on package declarations (this crate's `BINDINGS.md`).
PACKAGE_BY_MODULE = {
    "core": "core",
    "layout": "layout",
    "qual": "qual",
    "constraint": "fbc",
    "comp": "comp",
    "groups": "groups",
    "multi": "multi",
    "req": "req",
    "distrib": "distrib",
    "arrays": "arrays",
    "dyn": "dyn",
    "math": "mathml",
}

#: The `NS_*` constant a declaration or an accessor body names, and the package it denotes. The
#: rule is the constant's own name (`NS_QUAL` is the `qual` package) with the two exceptions the
#: constant's name does not spell: the core namespace and MathML.
NS_PACKAGE = {
    "NS_SBML_CORE": "core",
    "NS_MATHML": "mathml",
    "NS_QUAL": "qual",
    "NS_FBC": "fbc",
    "NS_LAYOUT": "layout",
    "NS_COMP": "comp",
    "NS_GROUPS": "groups",
    "NS_REQ": "req",
    "NS_MULTI": "multi",
    "NS_DISTRIB": "distrib",
    "NS_DYN": "dyn",
    "NS_ARRAYS": "arrays",
}

#: The enumeration value types (the enum members of `KNOWN_VALUE_TYPES`): the Rust type name maps
#: to (library module, manifest type name). The manifest type name is the one
#: `src/values.rs` spells the type in its error messages, so the manifest and the boundary agree
#: on the name of every type. `XsiType` is spelled `LayoutXsiType` there because the bare name
#: collides with the XML Schema instance type in the documentation.
ENUM_VALUE_TYPES = {
    "BaseUnit": ("core", "BaseUnit"),
    "CnType": ("math", "CnType"),
    "FbcType": ("constraint", "FbcType"),
    "GroupKind": ("groups", "GroupKind"),
    "Role": ("layout", "Role"),
    "XsiType": ("layout", "LayoutXsiType"),
    "Relation": ("multi", "Relation"),
    "RepresentationType": ("multi", "RepresentationType"),
    "BindingStatus": ("multi", "BindingStatus"),
    "Sign": ("qual", "Sign"),
    "TransitionInputEffect": ("qual", "TransitionInputEffect"),
    "TransitionOutputEffect": ("qual", "TransitionOutputEffect"),
}

#: The `wrapper-accessor` members that stay deferred even in task A2, with the reason and the task
#: that would pick them up. `--report` lists them; they are *not* silently skipped.
ACCESSOR_DEFERRALS = {
    "math::Cn::number_type": (
        "The convenience getter panics on a malformed `type` attribute (its own documentation "
        "says so), and the no-panic rule of section 5.1 forbids exposing it. The safe form is "
        "the `type` property, which the generator already expresses with the checked semantics; "
        "a caller that wants the missing-means-real default applies it (`?? \"real\"`).",
        "none",
    ),
    "core::AbstractRule::cast": (
        "The cast returns the `RuleTypes` Rust enum (a sum of the three rule wrappers and an "
        "`Other` arm), which has no JavaScript value of its own yet. The workbench reaches the "
        "same answer through the dispatch: `typed()` on a `<rateRule>` element answers the "
        "`RateRule` class. Binding `RuleTypes` as a tagged value is only worth it when a "
        "consumer asks for it.",
        "none",
    ),
}

#: The members of a wrapper class whose rule is `sbase` but whose return is not a property or a
#: child view (`sbml_root`): deferred as one family.
SBML_ROOT_DEFERRAL = (
    "The container accessor: the document handle is `SbmlDocument`, and a per-class accessor "
    "adds nothing until the editing work (C4) needs it on every class.",
    "C4",
)

#: The rules whose members are expressed in A1 (the rest of the classification belongs to types
#: the hand-written special classes cover: `Sbml` -> `SbmlDocument`, `SbmlIssue` -> the class in
#: `src/validation.rs`, `MathNode` -> `src/math.rs`, the views -> flattened into the owners).
EXPRESSED_RULES = {
    "property",
    "child",
    "trait-accessor",
    "sbase",
    "xml-wrapper",
    "math-accessor",
}

#: The traits whose members every implementing class inherits: their members are written once, in
#: `inherited.rs`, and each class lists the ones it takes (see `WasmGenerator.render_class`).
INHERITED_TRAITS = {"SBase", "SbmlObject", "XmlWrapper", "Rule", "SimpleSpeciesReference"}

GENERATED_HEADER = """//! {what}
//!
//! **Generated by `scripts/gen_wasm_wrappers.py`; do not edit by hand.** The generator reads the
//! same inventory of the library's public surface that the Python wrappers are generated from
//! (it imports `biodivine-lib-sbml-py-sys/scripts/public_surface.py`), so the two layers cannot
//! disagree about what the public surface is. A member the generator cannot express is reported
//! by `--report`, and the run fails until it is either given a shape there, moved into the
//! deferral table of the generator with a reason, or classified in the Python manifest.
//!
//! Every class owns its library handle in an `Option`: the inherent (not exported) `free()`
//! empties it, and every method of an emptied object fails with an `SbmlFreedError` instead of
//! trapping. JavaScript's `free()` is the one `wasm-bindgen` generates (workbench spec, section
//! 5.1, rule 6). The failure model itself is written once, in `src/class_macro.rs` and `src/error.rs`.
"""


def camel(name: str) -> str:
    """`initial_amount` -> `initialAmount`: the JavaScript spelling of an accessor name."""
    head, *rest = name.split("_")
    return head + "".join(word[:1].upper() + word[1:] for word in rest)


def rust_str(value: str) -> str:
    """A Rust string literal: `repr` would use single quotes, which Rust 2021 rejects."""
    escaped = value.replace("\\", "\\\\").replace('"', '\\"')
    return f'"{escaped}"'


def rust_doc_lines(doc: str) -> list[str]:
    """The doc comment of an inventory item as `///` lines (empty when the item has none)."""
    lines = []
    for paragraph in (doc or "").split("\n\n"):
        for line in paragraph.splitlines():
            line = line.strip()
            if line:
                lines.append(f"/// {line}")
        if paragraph:
            lines.append("///")
    while lines and lines[-1] == "///":
        lines.pop()
    return lines


# ---------------------------------------------------------------------------------------------
# The source facts of task A2 (see the tables above): declared identity, member package, enum
# values. Every reader here fails loudly: a fact the generator cannot read stops the run.
# ---------------------------------------------------------------------------------------------


def read_text(path: str) -> str:
    cache = read_text.__dict__.setdefault("cache", {})
    if path not in cache:
        with open(path, encoding="utf-8") as handle:
            cache[path] = handle.read()
    return cache[path]


def rust_files(root: str) -> list[str]:
    """Every `.rs` file under `root`, in a deterministic order (the walk is cached)."""
    cache = rust_files.__dict__.setdefault("cache", {})
    if root not in cache:
        found = []
        for directory, dirs, files in os.walk(root):
            dirs.sort()
            for name in sorted(files):
                if name.endswith(".rs"):
                    found.append(os.path.join(directory, name))
        cache[root] = sorted(found)
    return cache[root]


@dataclass
class SbmlObjectDecl:
    """One `#[sbml_object(..)]` declaration: the identity a wrapper type writes with."""

    type_name: str
    #: The library module the type is declared in (the first path segment of its rustdoc path).
    module: str
    #: The primary element local name.
    name: str
    #: Every local name the type recognizes, primary first.
    names: list[str] = field(default_factory=list)
    #: The `NS_*` constant of the element's namespace.
    namespace: str = ""
    #: The written value of `xsi:type`, when the type is told apart that way.
    xsi_type: str | None = None


def scan_sbml_objects(src_root: str) -> dict[str, SbmlObjectDecl]:
    """The `#[sbml_object(..)]` declarations of the crate, keyed by the struct's name.

    The declaration may span several lines (a `names = [..]` list does) and is followed by further
    attributes before the `pub struct`, so the scan looks for the declaration, reads its balanced
    parentheses, and then finds the next `pub struct` — the same rule `public_surface.py` uses to
    mark the wrapper types.
    """
    declarations: dict[str, SbmlObjectDecl] = {}
    struct_after = re.compile(r"pub struct ([A-Za-z_0-9]+)")
    for path in rust_files(src_root):
        text = read_text(path)
        position = 0
        while True:
            start = text.find("#[sbml_object(", position)
            if start < 0:
                break
            position = start + 1
            # The balanced close of the declaration's argument list.
            depth = 0
            index = text.index("(", start)
            open_at = index
            while index < len(text):
                if text[index] == "(":
                    depth += 1
                elif text[index] == ")":
                    depth -= 1
                    if depth == 0:
                        break
                index += 1
            arguments = text[open_at + 1 : index]
            found = struct_after.search(text, index)
            if found is None or found.start() - index > 1200:
                # A documentation example or a macro expansion, not a declaration of a type of
                # this crate: the scan skips it (the same rule `public_surface.py` applies when
                # it marks the wrapper types). A generated class whose real declaration went
                # unread fails below, when its identity is looked up.
                continue
            type_name = found.group(1)
            name_match = re.search(r'\bname\s*=\s*"([^"]+)"', arguments)
            names_match = re.search(r"\bnames\s*=\s*\[(.*?)\]", arguments, re.S)
            namespace_match = re.search(r"\bnamespace\s*=\s*(NS_[A-Z_]+)", arguments)
            xsi_match = re.search(r'\bxsi_type\s*=\s*"([^"]+)"', arguments)
            names = re.findall(r'"([^"]+)"', names_match.group(1)) if names_match else []
            primary = name_match.group(1) if name_match else (names[0] if names else None)
            if (
                primary is None
                or namespace_match is None
                # A declaration that does not name a plain `NS_*` constant is a documentation
                # example (the trait's own docs build one with a path expression); the scan skips
                # it, and a generated class whose real declaration went unread fails when its
                # identity is looked up.
                or namespace_match.group(1) not in NS_PACKAGE
            ):
                continue
            if not names:
                names = [primary]
            elif primary not in names:
                names = [primary, *names]
            declarations[type_name] = SbmlObjectDecl(
                type_name=type_name,
                module="",
                name=primary,
                names=names,
                namespace=namespace_match.group(1),
                xsi_type=xsi_match.group(1) if xsi_match else None,
            )
    return declarations


def fn_bodies(text: str, fn_name: str) -> list[str]:
    """The bodies of every `fn <fn_name>(` in `text`, brace-matched (bodies are small accessors)."""
    bodies = []
    for match in re.finditer(rf"\b(?:pub )?fn {re.escape(fn_name)}\(", text):
        start = text.index("{", match.end())
        depth = 0
        index = start
        while index < len(text):
            if text[index] == "{":
                depth += 1
            elif text[index] == "}":
                depth -= 1
                if depth == 0:
                    break
            index += 1
        body = text[start + 1 : index]
        if len(body) > 4000:
            raise SystemExit(
                f"a `fn {fn_name}` body of {len(body)} characters is not an accessor; "
                "the brace matching lost the plot"
            )
        bodies.append(body)
    return bodies


def impl_blocks(text: str, type_name: str) -> list[str]:
    """The bodies of the inherent `impl <Type>` blocks of one type (not trait implementations)."""
    blocks = []
    for match in re.finditer(rf"\bimpl\s+{re.escape(type_name)}\s*\{{", text):
        start = text.index("{", match.start())
        depth = 0
        index = start
        while index < len(text):
            if text[index] == "{":
                depth += 1
            elif text[index] == "}":
                depth -= 1
                if depth == 0:
                    break
            index += 1
        blocks.append(text[start + 1 : index])
    return blocks


def trait_block(text: str, trait_name: str) -> str | None:
    """The body of `pub trait <Name> { .. }`, when the text declares it."""
    match = re.search(rf"\bpub trait {re.escape(trait_name)}\b[^{{]*\{{", text)
    if match is None:
        return None
    start = text.index("{", match.start())
    depth = 0
    index = start
    while index < len(text):
        if text[index] == "{":
            depth += 1
        elif text[index] == "}":
            depth -= 1
            if depth == 0:
                break
        index += 1
    return text[start + 1 : index]


#: The helper calls an accessor body can be built from, and what they say: the document name of
#: the attribute or child element, and the `NS_*` constant of the package it belongs to (when the
#: call names one). The order matters only for reporting; every pattern is tried on every body.
BODY_PATTERNS = (
    re.compile(
        r'\b(?:optional|required)_package_(?:child_spelled|child|property)\(\s*"([^"]+)"'
        r'(?:\s*,\s*&\[[^\]]*\])?\s*,\s*(?:[A-Za-z_0-9]+::)*(NS_[A-Z_]+)'
    ),
    re.compile(r'\b(?:optional|required)_sbml_(?:child|property)\(\s*"([^"]+)"'),
    # `SBase::id` and `SBase::name`: the identity helper reads the package's own attribute only on a
    # package class that declares one, and every such class has its own inherent accessor, which is
    # the member the generator binds for it. Where the trait body is the member bound (a core class,
    # or a package class that declares no identity attribute), the helper reads the core attribute,
    # so the call names no package constant.
    re.compile(r'\b(?:optional|required)_identity_property\(\s*"([^"]+)"'),
    re.compile(
        r'\b(?:optional|required)_(?:math|html|xml)_child(?:_spelled)?\(\s*"([^"]+)"'
    ),
    re.compile(
        r'\b(?:Optional|Required)(?:Sbml|Xml)?(?:Property|Child)::new\(\s*[^,]+,\s*"([^"]+)"'
        r'(?:\s*,\s*(?:[A-Za-z_0-9]+::)*(NS_[A-Z_]+))?'
    ),
)


def member_facts(
    src_root: str, type_name: str, module: str, accessor: str, impl_trait: str
) -> tuple[str, str | None, str | None]:
    """The (document name, `NS_*` constant, written prefix) one accessor writes with, read from its body.

    An inherent accessor is read from the `impl <Type>` blocks of its type in its module; a
    trait-provided one from the trait's own block (the three traits the layer binds — `SBase`,
    `SimpleSpeciesReference` and `Rule` — are declared once, and their bodies are the shared ones).
    The name is the document spelling of the attribute or element; the constant is `None` for a
    member no package extends (a core attribute, the `notes`/`annotation` children, a MathML
    property). The written prefix is the one the accessor writes when its body names no `NS_*`
    constant but writes a prefixed attribute anyway (the `SbmlUnits` view writes `sbml:units`);
    it is `None` for every other body, whose prefix `member_fact` derives from the constant.
    """
    if impl_trait:
        for path in rust_files(src_root):
            block = trait_block(read_text(path), impl_trait)
            if block is None:
                continue
            bodies = fn_bodies(block, accessor)
            if len(bodies) == 1:
                return fact_of(bodies[0], accessor, path)
            if len(bodies) > 1:
                raise SystemExit(
                    f"trait `{impl_trait}` declares `fn {accessor}` more than once in {path}"
                )
        raise SystemExit(f"trait `{impl_trait}` does not declare `fn {accessor}`")
    module_dir = os.path.join(src_root, module)
    if not os.path.isdir(module_dir):
        raise SystemExit(f"the library has no module directory `{module}`")
    # The inherent accessors live in the `impl <Type>` blocks of the type: in its own module in
    # almost every case, but a package that extends a core type writes an `impl` of its own (the
    # multi package adds `Ci::representation_type` in its own module), so the whole tree is the
    # fallback.
    for search_root in (module_dir, src_root):
        facts = []
        for path in rust_files(search_root):
            text = read_text(path)
            for block in impl_blocks(text, type_name):
                for body in fn_bodies(block, accessor):
                    facts.append((path, *fact_of(body, accessor, path)))
        if facts:
            break
    if not facts:
        raise SystemExit(
            f"`impl {type_name}` declares no `fn {accessor}` anywhere in the library"
        )
    unique = sorted(
        set((name, constant or "", prefix or "") for _path, name, constant, prefix in facts)
    )
    if len(unique) > 1:
        raise SystemExit(
            f"`fn {accessor}` of `{type_name}` writes more than one name or package: {unique}"
        )
    name, constant, prefix = unique[0]
    return name, constant or None, prefix or None


def fact_of(body: str, accessor: str, path: str) -> tuple[str, str | None, str | None]:
    """The (name, namespace constant, written prefix) one accessor body writes with."""
    if "SbmlUnits::new(" in body:
        # The `SbmlUnits` view (task A3): the accessor body names the view, and the attribute is
        # the view's own `units`, which belongs to the SBML core namespace written with the
        # conventional `sbml` prefix (the class's module carries it, `mathml`, in the manifest:
        # the origin and the namespace of this attribute are different facts).
        return "units", None, "sbml"
    for pattern in BODY_PATTERNS:
        match = pattern.search(body)
        if match is not None:
            constant = match.group(2) if match.re.groups >= 2 else None
            return match.group(1), constant, None
    raise SystemExit(
        f"the body of `fn {accessor}` in {path} names no attribute or element the generator "
        "recognises; teach `BODY_PATTERNS` the helper it uses"
    )


def enum_values(src_root: str, module: str, enum_name: str) -> list[str]:
    """The values an enumeration spells, as the document writes them.

    Two spellings exist in the library and both are read: the `strum` serialize attributes of the
    declaration (`BaseUnit`), and the `Enum::Variant => "spelling"` arms of the `Display`
    (or `name`) implementation (every other enumeration). A file that carries neither fails the
    run: the manifest must list the values the document spells, not a guess.
    """
    module_dir = os.path.join(src_root, module)
    for path in rust_files(module_dir):
        text = read_text(path)
        declaration = re.search(rf"\bpub enum {re.escape(enum_name)}\b", text)
        if declaration is None:
            continue
        # The `strum` spellings of the declaration itself.
        end = text.find("\n}", declaration.end())
        block = text[declaration.end() : end if end >= 0 else len(text)]
        values = re.findall(r'#\[strum\(serialize\s*=\s*"([^"]+)"\)\]', block)
        if values:
            return values
        # The written spellings: every `Enum::Variant => "spelling"` arm in the file, in order.
        values = []
        for match in re.finditer(
            rf'\b{re.escape(enum_name)}::([A-Za-z_0-9]+)\s*=>\s*"([^"]+)"', text
        ):
            if match.group(2) not in values:
                values.append(match.group(2))
        if not values:
            raise SystemExit(
                f"`pub enum {enum_name}` in {path} spells no values (no strum attributes, no "
                "`Display` arms the generator recognises)"
            )
        return values
    raise SystemExit(f"`pub enum {enum_name}` is not declared in the `{module}` module")



class MemberPlan:
    """One generated method group: what the generator will emit for one bound member."""

    def __init__(self, item: ps.Item, kind: str, detail: dict | None = None):
        self.item = item
        # property | child | list | math-node | math-nodes | element
        # identity-* | cast-*            (the `SbmlObject` identity surface and the subtype casts)
        # value-get | value-optional-get | value-set | node-param | class-param | class-list |
        # class-optional | xml-list | xml-node-list | void
        #   (the inherent members of the `wrapper-accessor` family, by return/parameter shape)
        # math-set | math-set-infix | math-from-infix | sbase-content-set
        #   (the formula and content writers: `set_math` / `set_math_infix` on a formula
        #   site, `Math::from_infix`, and the `SBase` `set_notes_from_xhtml` /
        #   `set_annotation_from_xml` setters)
        self.kind = kind
        self.detail = detail or {}


def plan_identity(item: ps.Item, name: str) -> MemberPlan | tuple[bool, str]:
    """The shape of one member of the `SbmlObject` identity surface (rule `sbml-object-identity`).

    The seven members py-sys generates for every class (`ELEMENT_NAME`, `ELEMENT_NAMESPACE`,
    `XSI_TYPE`, `element_names`, `matches_element`, `is_element`, `try_from_element`) become the
    JavaScript surface named in this crate's `BINDINGS.md`: static methods `elementName()`,
    `elementNamespace()`, `xsiType()`, `elementNames()`, `matchesElement(element)`,
    `tryFromElement(element)`, and the instance method `isElement()`.
    """
    shapes = {
        "ELEMENT_NAME": ("identity-name", {}),
        "ELEMENT_NAMESPACE": ("identity-namespace", {}),
        "XSI_TYPE": ("identity-xsi", {}),
        "element_names": ("identity-names", {}),
        "matches_element": ("identity-matches", {}),
        "is_element": ("identity-is", {}),
        "try_from_element": ("identity-try-from", {}),
    }
    if name not in shapes:
        raise UnknownMember(item.path, f"unknown identity member `{name}`")
    kind, detail = shapes[name]
    return MemberPlan(item, kind, detail)


def plan_subtype_cast(item: ps.Item, name: str, supers: dict[str, str]) -> MemberPlan:
    """The shape of one member of the subtype-cast family (rule `subtype-cast`).

    The concrete supertype is only in the source (`impl XmlSubtype<Super> for Sub`), which is the
    map `public_surface.read_inheritance` reads; the signatures rustdoc renders name the trait's
    own type parameters.
    """
    sub = item.path.rpartition("::")[0].rpartition("::")[2]
    if sub not in supers:
        raise UnknownMember(
            item.path, f"`{sub}` declares no supertype, so `{name}` has no target"
        )
    return MemberPlan(item, f"cast-{name}", {"super": supers[sub]})


def plan_accessor(item: ps.Item, class_names: set[str]) -> MemberPlan | tuple[bool, str]:
    """The shape of one inherent member of the `wrapper-accessor` family, by its signature.

    Task A2 expresses the shapes the workbench needs (the formula and package conveniences the
    manifest and the editors reach through); the two members that stay deferred are recorded in
    `ACCESSOR_DEFERRALS` with their reasons.
    """
    signature = item.signature
    name = item.path.rpartition("::")[2]
    if name == "set_math":
        return MemberPlan(item, "math-set")
    if name == "set_math_infix":
        return MemberPlan(item, "math-set-infix")
    if item.path == "math::Math::from_infix":
        return MemberPlan(item, "math-from-infix")
    if re.search(r"->\s*Vec<MathNode>", signature):
        return MemberPlan(item, "math-nodes")
    if re.search(r"->\s*Vec<XmlElement>", signature):
        return MemberPlan(item, "xml-node-list")
    if re.search(r"->\s*Vec<String>\s*$", signature):
        return MemberPlan(item, "string-list")
    match = re.search(r"->\s*XmlList<([A-Za-z_0-9]+)>", signature)
    if match is not None and match.group(1) in class_names:
        return MemberPlan(item, "class-list", {"inner": match.group(1), "source": "xml-list"})
    match = re.search(r"->\s*Vec<([A-Za-z_0-9]+)>", signature)
    if match is not None and match.group(1) in class_names:
        return MemberPlan(item, "class-list", {"inner": match.group(1), "source": "vec"})
    match = re.search(r"->\s*Option<([A-Za-z_0-9]+)>", signature)
    if match is not None and match.group(1) in class_names:
        return MemberPlan(item, "class-optional", {"inner": match.group(1)})
    value = gw.value_type(signature)
    if value is not None and value in KNOWN_VALUE_TYPES:
        return MemberPlan(item, "value-get", {"value": value})
    match = re.search(r"->\s*Option<([A-Za-z_0-9]+)>", signature)
    if match is not None and match.group(1) in {"String", "SId", "MetaId", "SboTerm"}:
        return MemberPlan(item, "value-optional-get", {"value": match.group(1)})
    if re.search(r"->\s*usize\b", signature):
        return MemberPlan(item, "value-count")
    match = re.search(r"->\s*([A-Za-z_0-9]+)\s*$", signature)
    if match is not None and match.group(1) in {"String", "SId", "MetaId", "SboTerm"}:
        # A plain value getter (a `ci` symbol, a `cn` payload): the value crosses through its
        # `WasmValue` implementation like every property value does.
        return MemberPlan(item, "value-get", {"value": match.group(1)})
    parameters = gw.parse_parameters(signature) or []
    if len(parameters) == 1:
        parameter = parameters[0]
        parameter_type = parameter.partition(":")[2].strip().lstrip("&").strip()
        if name.startswith("set_") and parameter_type == "[&str]":
            return MemberPlan(item, "string-list-set")
        if parameter_type == "str":
            return MemberPlan(item, "value-set", {"value": "String", "rust": "&str"})
        if parameter_type in KNOWN_VALUE_TYPES:
            return MemberPlan(item, "value-set", {"value": parameter_type, "rust": f"&{parameter_type}"})
        if parameter_type == "MathNode":
            return MemberPlan(item, "node-param")
        if parameter_type in class_names:
            return MemberPlan(item, "class-param", {"inner": parameter_type})
    if not parameters and "->" not in signature:
        return MemberPlan(item, "void")
    raise UnknownMember(item.path, f"cannot read the shape of `{signature}`")


def plan_member(
    item: ps.Item, class_names: set[str], supers: dict[str, str]
) -> MemberPlan | tuple[bool, str]:
    """The shape of one bound member of a wrapper class.

    Returns a [`MemberPlan`], or `(False, reason)` when the member is deferred, or raises
    `UnknownMember` when the generator has no shape for it and no deferral family claims it.
    """
    rule = item.rule
    signature = item.signature
    name = item.path.rpartition("::")[2]

    if rule == "xml-wrapper":
        return MemberPlan(item, "element")

    if rule == "math-accessor":
        if re.search(r"->\s*Vec<MathNode>", signature):
            return MemberPlan(item, "math-nodes")
        if re.search(r"->\s*(Option<)?MathNode", signature):
            return MemberPlan(item, "math-node")
        if "SbmlUnits" in signature:
            # The `units` view of a `cn` (task A3): an `XmlProperty<String>` view, so the
            # property shape of a `String` attribute expresses it unchanged.
            return MemberPlan(item, "property", {"value": "String", "required": False})
        raise UnknownMember(item.path, f"cannot read the math return of `{signature}`")

    if rule in {"property", "child", "trait-accessor", "sbase"}:
        # The formula writers and the content setters are the trait members that do not
        # return a view: they are bound by name, exactly as the inherent ones are.
        if name == "set_math":
            return MemberPlan(item, "math-set")
        if name == "set_math_infix":
            return MemberPlan(item, "math-set-infix")
        if name in {"set_notes_from_xhtml", "set_annotation_from_xml"}:
            return MemberPlan(item, "sbase-content-set")
        if name == "qualifier_statements":
            return MemberPlan(item, "sbase-qualifier-statements")
        if name == "add_qualifier_statement":
            return MemberPlan(item, "sbase-qualifier-add")
        if name == "remove_qualifier_statement":
            return MemberPlan(item, "sbase-qualifier-remove-one")
        if name == "remove_qualifier":
            return MemberPlan(item, "sbase-qualifier-remove")
        # A trait-provided math accessor (`Rule::math_node`) arrives under `trait-accessor`, not
        # under `math-accessor`; the return shapes are the same, so they are read here too.
        if re.search(r"->\s*Vec<MathNode>", signature):
            return MemberPlan(item, "math-nodes")
        if re.search(r"->\s*(Option<)?MathNode\b", signature):
            return MemberPlan(item, "math-node")
        if "SbmlUnits" in signature:
            # The `units` view of a `cn` (task A3): an `XmlProperty<String>` view, so the
            # property shape of a `String` attribute expresses it unchanged.
            return MemberPlan(item, "property", {"value": "String", "required": False})
        value = gw.value_type(signature)
        if value is not None and re.search(r"->\s*(Option<)?[A-Za-z]+Property<'_,", signature):
            if value not in KNOWN_VALUE_TYPES:
                raise UnknownMember(
                    item.path,
                    f"the value type `{value}` has no `WasmValue` impl in `src/values.rs`",
                )
            return MemberPlan(item, "property", {"value": value, "required": gw.property_required(signature)})
        child = gw.child_type(signature)
        if child is not None:
            inner, is_list = child
            if is_list:
                if inner not in class_names and inner != "XmlElement":
                    raise UnknownMember(
                        item.path, f"the list element `{inner}` is not a generated class"
                    )
                return MemberPlan(
                    item,
                    "list",
                    {
                        "item": inner,
                        "required": gw.child_required(signature),
                    },
                )
            if inner not in class_names and inner != "XmlElement":
                raise UnknownMember(item.path, f"the child type `{inner}` is not a generated class")
            return MemberPlan(
                item,
                "child",
                {"inner": inner, "required": gw.child_required(signature)},
            )
        # A member of the `sbase` family whose return is neither view (`sbml_root`).
        if rule == "sbase":
            return False, SBML_ROOT_DEFERRAL
        raise UnknownMember(item.path, f"cannot read the return of `{signature}`")

    if rule == "sbml-object-identity":
        return plan_identity(item, name)

    if rule == "subtype-cast":
        return plan_subtype_cast(item, name, supers)

    if rule == "wrapper-accessor":
        if item.path in ACCESSOR_DEFERRALS:
            return False, ACCESSOR_DEFERRALS[item.path]
        return plan_accessor(item, class_names)

    if rule in DEFERRALS:
        reason, task = DEFERRALS[rule]
        return False, (reason, task)

    raise UnknownMember(item.path, f"no shape for a bound member of rule `{rule}`")


class UnknownMember(Exception):
    """A bound member the generator has no shape for and no deferral family claims."""

    def __init__(self, path: str, reason: str):
        super().__init__(reason)
        self.path = path
        self.reason = reason


class ClassInfo:
    """The generated facts of one wrapper class: identity, module and package, dispatch order."""

    def __init__(self, js_name: str, path: str, decl: SbmlObjectDecl, depth: int):
        #: The JavaScript class name.
        self.js_name = js_name
        #: The rustdoc path of the library type.
        self.path = path
        #: The library module of the type (the first path segment).
        self.module = path.split("::")[0]
        #: The package the manifest names the class by (`PACKAGE_BY_MODULE`).
        self.package = PACKAGE_BY_MODULE[self.module]
        #: The declared identity.
        self.decl = decl
        #: How deep the type sits in its subtype chain (leaves are 0): the dispatch order.
        self.depth = depth

    @property
    def type_name(self) -> str:
        """The Rust type name (the last path segment)."""
        return self.path.rpartition("::")[2]

    @property
    def namespace_constant(self) -> str:
        """The `NS_*` constant of the element's namespace."""
        return self.decl.namespace

    @property
    def namespace_package(self) -> str:
        """The package the element namespace denotes (must be in `NS_PACKAGE`)."""
        if self.decl.namespace not in NS_PACKAGE:
            raise SystemExit(
                f"`{self.type_name}` is declared in the namespace `{self.decl.namespace}`, "
                "which the generator does not know; teach it `NS_PACKAGE`"
            )
        return NS_PACKAGE[self.decl.namespace]


class WasmGenerator:
    """Plans and renders the generated layer from the Python inventory and the library source."""

    def __init__(self, items: list[ps.Item]):
        self.items = items
        #: The wrapper types that become generated classes (every `#[sbml_object]` type).
        self.classes: dict[str, str] = {}  # rust path -> JS class name
        for item in items:
            if item.rule == "wrapper-type":
                name = item.path.rpartition("::")[2]
                if name in self.classes.values():
                    raise SystemExit(
                        f"two wrapper types share the class name `{name}`: the generated layer "
                        "cannot carry both"
                    )
                self.classes[item.path] = name
        self.class_names = set(self.classes.values())
        #: The subtype-to-supertype map of the crate, read from the same source declarations the
        #: Python layer reads (rustdoc renders the trait's type parameters, not the concrete
        #: supertypes).
        raw_supers = ps.read_inheritance(ps.DEFAULT_SRC)
        by_type_name = {path.rpartition("::")[2]: path for path in self.classes}
        self.supers: dict[str, str] = {}  # subtype JS name -> supertype JS name
        for sub, super_ in raw_supers.items():
            if sub not in by_type_name:
                continue  # a subtype of a type the layer does not generate: nothing to cast
            target = super_.rpartition("::")[2]
            if target not in by_type_name:
                raise SystemExit(
                    f"`{sub}` is a subtype of `{target}`, which the generator does not generate; "
                    "the cast has no target class"
                )
            self.supers[self.classes[by_type_name[sub]]] = self.classes[by_type_name[target]]
        #: The declared identity of every class, and the per-class facts built from it.
        declarations = scan_sbml_objects(ps.DEFAULT_SRC)
        self.info: dict[str, ClassInfo] = {}
        for path, js_name in self.classes.items():
            type_name = path.rpartition("::")[2]
            decl = declarations.get(type_name)
            if decl is None:
                raise SystemExit(
                    f"`{type_name}` is generated but carries no `#[sbml_object(..)]` declaration"
                )
            module = path.split("::")[0]
            decl.module = module
            if module not in PACKAGE_BY_MODULE:
                raise SystemExit(
                    f"the library module `{module}` is not in `PACKAGE_BY_MODULE`; teach the "
                    "generator which package the manifest names it by"
                )
            self.info[js_name] = ClassInfo(js_name, path, decl, 0)
        #: The subtype depth of every class (leaves 0), from the supertype map; a cycle is a bug
        #: in the declarations and stops the run.
        for js_name in self.info:
            self.info[js_name].depth = self._depth(js_name, set())
        #: The dispatch order: the most specific class first (a subtype always precedes its
        #: supertypes), alphabetical inside one depth.
        self.chain_order = sorted(self.info, key=lambda js: (-self.info[js].depth, js))
        #: The package views: a class whose supertype lives in another library module and which
        #: claims only its supertype's own tags, with no `xsi:type` of its own (`FbcSpecies` of
        #: the core `Species`, `FbcReaction` of `Reaction`). A view claims every element of its
        #: supertype — it adds the package's attributes to the core element and has no identity
        #: of its own — so it is reached through its cast (`castFromSuper`) and never answers the
        #: dispatch: `typed()` on a `<species>` must keep the core accessors. A package subclass
        #: with a tag of its own (`ModelDefinition` of `Model`) is not a view.
        self.package_views = {
            js_name
            for js_name, super_ in self.supers.items()
            if js_name in self.info
            and super_ in self.info
            and self.info[js_name].module != self.info[super_].module
            and self.info[js_name].decl.xsi_type is None
            and set(self.info[js_name].decl.names) <= set(self.info[super_].decl.names)
        }
        #: Which classes claim each element tag, in dispatch order (package views excluded).
        self.tag_claimants: dict[str, list[str]] = {}
        for js_name in self.chain_order:
            if js_name in self.package_views:
                continue
            for tag in self.info[js_name].decl.names:
                self.tag_claimants.setdefault(tag, []).append(js_name)
        self._check_tag_claims()
        #: The wrapper types whose derive generated an empty constructor (`new_empty`): the
        #: supertypes without one (a bare `<rule>` is not what a caller wants) are out. A child
        #: get-or-create uses it, which is wider than the library's `XmlDefault` blanket impl
        #: (only thirteen types implement that).
        self.has_new_empty = {
            item.path.rpartition("::")[0]
            for item in items
            if item.status == "bound"
            and item.kind == "method"
            and item.path.rpartition("::")[2] == "new_empty"
            and item.path.rpartition("::")[0] in self.classes
        }
        self.new_empty_names = {
            self.classes[path] for path in self.has_new_empty
        }
        #: Members per class, in emission order.
        self.plans: dict[str, list[MemberPlan]] = {path: [] for path in self.classes}
        #: The deferred members: (path, reason, task).
        self.deferred: list[tuple[str, str, str]] = []
        #: The list classes to emit: (file stem, list class name, item rust path, item JS name).
        self.lists: dict[str, list[tuple[str, str, str]]] = {}
        #: Every list class name already placed (a list exists once per list element type).
        self.list_names: set[str] = set()
        self.unknown: list[tuple[str, str]] = []
        self.expressed = 0
        #: The (document name, package, namespace prefix) of every manifest member, read from
        #: the accessor body.
        self._fact_cache: dict[tuple[str, str, str], tuple[str, str, str | None]] = {}
        #: The inherited members written once, in `inherited.rs`: key -> the member's lines, with
        #: the class's library path spelled `$t` and its JS name `$name` (see `render_class`).
        self.inherited: dict[str, list[str]] = {}
        #: The values every enumeration used in the manifest spells, by Rust type name.
        self._enum_cache: dict[str, list[str]] = {}
        self.generate()

    def _depth(self, js_name: str, seen: set[str]) -> int:
        """The subtype depth: one plus the deepest supertype's, or 0 for a leaf."""
        if js_name in seen:
            raise SystemExit(f"the subtype declarations have a cycle at `{js_name}`")
        super_ = self.supers.get(js_name)
        if super_ is None:
            return 0
        return 1 + self._depth(super_, seen | {js_name})

    def _check_tag_claims(self) -> None:
        """Every tag may be claimed by several classes only along one subtype chain.

        Two classes that claim the same tag without being related as subtype and supertype would
        make the dispatch order a coin toss; the run fails so the ambiguity becomes a decision.
        """
        ancestors = {}
        for js_name in self.info:
            chain = []
            current = self.supers.get(js_name)
            while current is not None:
                chain.append(current)
                current = self.supers.get(current)
            ancestors[js_name] = set(chain)
        for tag, claimants in self.tag_claimants.items():
            for index, first in enumerate(claimants):
                for second in claimants[index + 1 :]:
                    if second not in ancestors[first] and first not in ancestors[second]:
                        raise SystemExit(
                            f"the tag `{tag}` is claimed by `{first}` and `{second}`, which are "
                            "not related as subtype and supertype: the dispatch order would be a "
                            "guess"
                        )

    def owner(self, path: str) -> str | None:
        owner = path.rpartition("::")[0]
        return owner if owner in self.classes else None

    def generate(self) -> None:
        # A member rustdoc lists twice (the inherent accessor of a type and the trait-provided one
        # of the same name) is emitted once: the inherent accessor wins, because its semantics are
        # the type's own (a core `Species` `id` is required, the `SBase` one is optional).
        by_owner_name: dict[tuple[str, str], list[ps.Item]] = {}
        for item in self.items:
            if item.status != "bound":
                continue
            owner = self.owner(item.path)
            if owner is None:
                continue  # a member of a hand-written special class or of a non-class type
            name = item.path.rpartition("::")[2]
            by_owner_name.setdefault((owner, name), []).append(item)

        for (owner, name), candidates in by_owner_name.items():
            inherent = [it for it in candidates if not it.impl_trait]
            chosen = inherent[0] if inherent else candidates[0]
            try:
                plan = plan_member(chosen, self.class_names, self.supers)
            except UnknownMember as error:
                self.unknown.append((error.path, error.reason))
                continue
            if isinstance(plan, tuple):
                reason = plan[1]
                self.deferred.append((chosen.path, *reason))
                continue
            self.plans[owner].append(plan)
            self.expressed += 1
            if plan.kind == "list":
                # The item's rust path: the class whose JS name is the list element.
                item_path = next(
                    path for path, js in self.classes.items() if js == plan.detail["item"]
                )
                list_name = f"{plan.detail['item']}List"
                if list_name in self.list_names:
                    continue
                self.list_names.add(list_name)
                stem = self.file_stem(owner)
                self.lists.setdefault(stem, [])
                self.lists[stem].append(
                    (list_name, gw.rust_path(item_path), plan.detail["item"])
                )
        for plans in self.plans.values():
            plans.sort(key=lambda plan: plan.item.path)
        #: The JS class names that appear as list items (the list macro wraps and unwraps them).
        self.list_item_names = {item_js for entries in self.lists.values() for _n, _r, item_js in entries}
        #: The JS class names that appear as the inner type of a typed child accessor: only
        #: those classes need the element-wrapping helpers.
        self.child_inners = {
            plan.detail["inner"]
            for plans in self.plans.values()
            for plan in plans
            if plan.kind == "child" and plan.detail.get("inner") != "XmlElement"
        } | {
            # The hand-written `SbmlDocument.model()` wraps the model child, so the `Model` class
            # needs its element-wrapping helper even though no wrapper class lists `Model` as a
            # child (the container's own accessor belongs to the hand-written class).
            "Model"
        }

    def file_stem(self, class_path: str) -> str:
        """The generated file a wrapper type belongs to (mirroring the Python split)."""
        module = class_path.split("::")[0]
        return gw.MODULE_FILES.get(module, f"{module}.rs")[:-3]

    def rust_path_of(self, js_name: str) -> str:
        """The library path of a class, as the generated code spells it."""
        path = next(path for path, name in self.classes.items() if name == js_name)
        return gw.rust_path(path)

    def member_fact(self, plan: MemberPlan, owner: str) -> tuple[str, str, str | None]:
        """The (document name, manifest package, namespace prefix) of one manifest member.

        The name is the document spelling the accessor body writes (`"initialAmount"`, not
        `initial_amount`); the package is the one the body's `NS_*` constant denotes, or — when
        the body names none — the provenance the member has by declaration: a trait-provided
        member comes from the core trait (`SBase`, `SimpleSpeciesReference`, `Rule`), an inherent
        one from the module of its class. The namespace is the conventional prefix the written
        attribute carries, read from the same `NS_*` constant: a package attribute is written
        `prefix:local` (the package name is its prefix), while a core attribute — written
        unprefixed, in no namespace — and a MathML attribute carry none. It is *not* derived from
        the package: a core attribute of a package view (`FbcReaction.id`, package `fbc` by its
        module) is unprefixed, and the `SbmlUnits` view writes `sbml:units` in the SBML core
        namespace on a MathML element whose package is `mathml`. A name the accessor already
        writes prefixed (`xsi:type`, whose `NS_LAYOUT` argument is the element package, not the
        attribute's namespace) states its own prefix.
        """
        item = plan.item
        owner_js = self.classes[owner]
        info = self.info[owner_js]
        accessor = item.path.rpartition("::")[2]
        key = (owner, accessor, item.impl_trait)
        if key not in self._fact_cache:
            name, constant, written_prefix = member_facts(
                ps.DEFAULT_SRC, info.type_name, info.module, accessor, item.impl_trait
            )
            # The MathML namespace is not a package origin: a `math` child a package introduces
            # (the required one of a qual `functionTerm`) carries that package, and the MathML
            # attributes of the MathML element classes carry the package of their class (`mathml`
            # below), exactly as an unprefixed member does.
            if constant is not None and constant != "NS_MATHML":
                package = NS_PACKAGE[constant]
            elif item.impl_trait:
                package = "core"
            else:
                package = info.package
            if ":" in name:
                namespace = name.split(":", 1)[0]
            elif written_prefix is not None:
                namespace = written_prefix
            elif constant is not None and constant not in {"NS_SBML_CORE", "NS_MATHML"}:
                namespace = NS_PACKAGE[constant]
            else:
                namespace = None
            self._fact_cache[key] = (name, package, namespace)
        return self._fact_cache[key]

    def enum_spelling(self, value: str) -> list[str]:
        """The values an enumeration value type spells, read from the library source."""
        if value not in self._enum_cache:
            module, _manifest_name = ENUM_VALUE_TYPES[value]
            self._enum_cache[value] = enum_values(ps.DEFAULT_SRC, module, value)
        return self._enum_cache[value]

    # -- rendering -------------------------------------------------------------------------------

    def render_class(self, path: str) -> str:
        js_name = self.classes[path]
        doc = next(item.doc for item in self.items if item.path == path and item.kind == "struct")
        lines: list[str] = []
        lines.extend(rust_doc_lines(doc) or [f"The `<{js_name.lower()}>` element of the SBML specification."])
        lines.append("#[wasm_bindgen]")
        lines.append(f"pub struct {js_name} {{")
        lines.append(f"    inner: Option<{gw.rust_path(path)}>,")
        lines.append("}")
        lines.append("")
        lines.append(f"impl {js_name} {{")
        # The three handle helpers every class carries: the dispatch table wraps any element into
        # any class (`from_library`), the cast and push members read another object's handle
        # (`inner_typed`), and the lists wrap their items (`from_rust`). They are plain Rust API
        # (not `#[wasm_bindgen]` methods), so a consumer in Rust can convert without the JS
        # boundary.
        lines.append("    /// Wraps a library handle.")
        lines.append(f"    pub fn from_rust(inner: {gw.rust_path(path)}) -> Self {{")
        lines.append("        Self { inner: Some(inner) }")
        lines.append("    }")
        lines.append("")
        lines.append("    /// Wraps a library element handle.")
        lines.append(
            f"    pub fn from_library(element: biodivine_lib_sbml::xml::XmlElement) -> Self {{"
        )
        lines.append(
            f"        Self::from_rust(<{gw.rust_path(path)} as From<biodivine_lib_sbml::xml::XmlElement>>::from(element))"
        )
        lines.append("    }")
        lines.append("")
        lines.append("    /// The library handle, cloned, or the failure of a freed object.")
        lines.append(f"    pub fn inner_typed(&self) -> Result<{gw.rust_path(path)}, ValueFailure> {{")
        lines.append("        match &self.inner {")
        lines.append("            Some(inner) => Ok(inner.clone()),")
        lines.append(f"            None => Err(ValueFailure::freed(\"{js_name}\")),")
        lines.append("        }")
        lines.append("    }")
        lines.append("")
        lines.append("    /// The library handle, or the failure of a freed object.")
        lines.append(f"    fn this(&self) -> Result<&{gw.rust_path(path)}, ValueFailure> {{")
        lines.append("        match &self.inner {")
        lines.append("            Some(inner) => Ok(inner),")
        lines.append(f"            None => Err(ValueFailure::freed(\"{js_name}\")),")
        lines.append("        }")
        lines.append("    }")
        lines.append("")
        lines.append("    /// Empties the handle, for a Rust caller. Every later method fails with the")
        lines.append("    /// `SbmlFreedError` instead of trapping. Not exported: JavaScript's `free()`")
        lines.append("    /// is the one `wasm-bindgen` generates, which releases the object.")
        lines.append("    pub fn free(&mut self) {")
        lines.append("        self.inner = None;")
        lines.append("    }")
        lines.append("}")
        lines.append("")
        # A member a trait provides renders the same on every class that inherits it, up to the
        # class's own path and name: it is written once, as an arm of `sbml_wasm_inherited!`
        # (`inherited.rs`), and the class lists the arms it takes. `wasm-bindgen` has no
        # inheritance, so without this every class would carry its own copy of the `SBase`
        # surface. The JavaScript surface is the same either way.
        own: list[list[str]] = []
        keys: list[str] = []
        for plan in self.plans[path]:
            rendered = self.render_member(plan, js_name)
            if plan.item.impl_trait in INHERITED_TRAITS:
                keys.append(self.inherited_key(plan, rendered, path, js_name))
            else:
                own.append(rendered)
        if own:
            lines.append("#[wasm_bindgen]")
            lines.append(f"impl {js_name} {{")
            for index, rendered in enumerate(own):
                if index:
                    lines.append("")
                lines.extend(rendered)
            lines.append("}")
        if keys:
            if own:
                lines.append("")
            lines.append(
                f"crate::sbml_wasm_inherited!({js_name}, {gw.rust_path(path)}; {' '.join(keys)});"
            )
        return "\n".join(lines)

    def inherited_key(self, plan: MemberPlan, rendered: list[str], path: str, js_name: str) -> str:
        """The `sbml_wasm_inherited!` arm of one inherited member, registered on first use.

        The class's library path becomes `$t` where it is the receiver of the trait call
        (`<path as Trait>`), and its JS name becomes `$name` in the one member that answers the
        class itself (`tryFromElement`); a child or list whose type happens to be the class keeps
        its literal type. Two classes whose member renders differently after that get two arms,
        so the macro never changes what a class carries.
        """
        receiver = "<" + gw.rust_path(path) + " as "
        template = []
        for line in rendered:
            if not line.lstrip().startswith("///"):
                line = line.replace(receiver, "<$t as ")
                # An exported macro names this crate's items through `$crate`.
                line = re.sub(r"(?<![\w$])crate::", "$crate::", line)
                if plan.kind == "identity-try-from":
                    line = re.sub(r"\b" + re.escape(js_name) + r"\b", "$name", line)
            template.append(line)
        name = plan.item.path.rpartition("::")[2]
        base = f"{plan.item.impl_trait}_{name}".lower()
        key, suffix = base, 1
        while key in self.inherited and self.inherited[key] != template:
            suffix += 1
            key = f"{base}_{suffix}"
        self.inherited[key] = template
        return key

    def render_inherited(self) -> str:
        """`src/generated/inherited.rs`: the inherited members, one macro arm each."""
        lines = [
            GENERATED_HEADER.format(
                what="The members the wrapper classes inherit from a library trait, written once."
            )
        ]
        lines += [
            "",
            "/// Adds inherited members to a wrapper class: `sbml_wasm_inherited!(Class, library::Path;",
            "/// key ...)` expands every key into a `#[wasm_bindgen] impl Class` block of its own (a",
            "/// class may have several), with `$t` the library type the class wraps. The generated",
            "/// classes call it; the keys are the arms below.",
            "#[doc(hidden)]",
            "#[macro_export]",
            "macro_rules! sbml_wasm_inherited {",
            "    ($name:ident, $t:ty;) => {};",
        ]
        for key in sorted(self.inherited):
            lines.append(f"    ($name:ident, $t:ty; {key} $($rest:ident)*) => {{")
            lines.append("        #[wasm_bindgen::prelude::wasm_bindgen]")
            lines.append("        impl $name {")
            lines.extend(f"            {line}" if line else "" for line in self.inherited[key])
            lines.append("        }")
            lines.append("        $crate::sbml_wasm_inherited!($name, $t; $($rest)*);")
            lines.append("    };")
        lines.append("}")
        return "\n".join(lines)

    def call(self, item: ps.Item) -> str:
        """The Rust expression of the accessor, trait-qualified when the trait provides it."""
        name = item.path.rpartition("::")[2]
        owner = item.path.rpartition("::")[0]
        if item.impl_trait in {"SBase", "SimpleSpeciesReference", "Rule"}:
            return (
                f"<{gw.rust_path(owner)} as biodivine_lib_sbml::core::{item.impl_trait}>::{name}(self.this()?)"
            )
        return f"self.this()?.{name}()"

    def render_member(self, plan: MemberPlan, js_name: str) -> list[str]:
        item = plan.item
        name = item.path.rpartition("::")[2]
        js = camel(name)
        js_get = f"get{js[0].upper() + js[1:]}"
        js_set = f"set{js[0].upper() + js[1:]}"
        js_clear = f"clear{js[0].upper() + js[1:]}"
        rust_path = gw.rust_path(item.path.rpartition("::")[0])
        docs = rust_doc_lines(item.doc)
        if plan.kind == "element":
            return docs + [
                "/// The XML element of this object: the escape hatch to the raw document.",
                "#[wasm_bindgen]",
                "pub fn element(&self) -> Result<crate::element::XmlElement, ValueFailure> {",
                "    Ok(crate::element::XmlElement::from_rust(",
                "        biodivine_lib_sbml::xml::XmlWrapper::xml_element(self.this()?).clone(),",
                "    ))",
                "}",
            ]
        if plan.kind.startswith("identity-"):
            return self.render_identity(plan, js_name, rust_path, docs)
        if plan.kind.startswith("cast-"):
            return self.render_cast(plan, js_name, rust_path, docs)
        if plan.kind == "property":
            required = plan.detail["required"]
            setter = "prop_set_required" if required else "prop_set"
            lines = docs or [f"/// The `{name}` attribute."]
            lines += [
                f"#[wasm_bindgen(js_name = {js_get})]",
                f"pub fn get_{name}(&self) -> Result<wasm_bindgen::JsValue, ValueFailure> {{",
                f"    crate::class_macro::prop_get(&{self.call(item)})",
                "}",
                f"/// Sets the `{name}` attribute from a JavaScript value, validated on the way in (a value the",
                "/// type does not accept throws an `SbmlValueError`)."
                + (
                    " The attribute is required: `null` and `undefined` are refused."
                    if required
                    else " `null` and `undefined` remove the attribute."
                ),
                f"#[wasm_bindgen(js_name = {js_set})]",
                f"pub fn set_{name}(&self, value: &wasm_bindgen::JsValue) -> Result<(), ValueFailure> {{",
                f"    crate::class_macro::{setter}(&{self.call(item)}, value)",
                "}",
                f"/// Removes the `{name}` attribute."
                + (" The attribute is required, so the document is invalid until it is set again." if required else ""),
                f"#[wasm_bindgen(js_name = {js_clear})]",
                f"pub fn clear_{name}(&self) -> Result<(), ValueFailure> {{",
                f"    crate::class_macro::prop_clear(&{self.call(item)})",
                "}",
            ]
            return lines
        if plan.kind == "child":
            inner = plan.detail["inner"]
            required = plan.detail["required"]
            generic = inner == "XmlElement"
            js_inner = "crate::element::XmlElement" if generic else inner
            wrap = (
                "crate::element::XmlElement::from_rust" if generic else f"{inner}::from_library"
            )
            lines = docs or [f"/// The `{name}` child element."]
            lines += [
                f"#[wasm_bindgen(js_name = {js_get})]",
                f"pub fn get_{name}(&self) -> Result<Option<{js_inner}>, ValueFailure> {{",
                f"    let view = {self.call(item)};",
                f"    Ok(crate::class_macro::child_get(&view).map({wrap}))",
                "}",
            ]
            # A child get-or-create builds the element with the type's empty constructor and
            # attaches it (the library's `XmlDefault` covers only thirteen types, and its
            # `XmlElement` covers none). The supertypes without an empty constructor get no
            # create: a bare `<rule>` is not what a caller wants, and the concrete siblings carry
            # the constructors (the same decision the Python layer records).
            if not required and not generic and inner in self.new_empty_names:
                inner_path = gw.rust_path(
                    next(path for path, js in self.classes.items() if js == inner)
                )
                lines += [
                    f"/// The `{name}` child element, created empty (and attached) when the element has none.",
                    f"#[wasm_bindgen(js_name = create{js[0].upper() + js[1:]})]",
                    f"pub fn create_{name}(&self) -> Result<{inner}, ValueFailure> {{",
                    "    let this = self.this()?;",
                    f"    let view = this.{name}();" if not item.impl_trait else f"    let view = {self.call(item).replace('self.this()?', 'this')};",
                    "    if let Some(element) = biodivine_lib_sbml::xml::XmlChild::get_raw(&view) {",
                    f"        return Ok({inner}::from_library(element));",
                    "    }",
                    "    let document = biodivine_lib_sbml::xml::XmlWrapper::xml_element(this).document();",
                    f"    let created = {inner_path}::new_empty(document);",
                    "    biodivine_lib_sbml::xml::XmlChild::set_raw(",
                    "        &view,",
                    "        biodivine_lib_sbml::xml::XmlWrapper::xml_element(&created).clone(),",
                    "    );",
                    f"    Ok({inner}::from_rust(created))",
                    "}",
                ]
            if not required:
                lines += [
                    f"/// Removes the `{name}` child element, with its whole subtree.",
                    f"#[wasm_bindgen(js_name = {js_clear})]",
                    f"pub fn clear_{name}(&self) -> Result<(), ValueFailure> {{",
                    f"    crate::class_macro::child_clear(&{self.call(item)});",
                    "    Ok(())",
                    "}",
                ]
            return lines
        if plan.kind == "list":
            item_js = plan.detail["item"]
            list_js = f"{item_js}List"
            required = plan.detail["required"]
            lines = docs or [f"/// The `{name}` list, as a `{list_js}`."]
            lines += [
                f"#[wasm_bindgen(js_name = get{js[0].upper() + js[1:]}List)]",
                f"pub fn get_{name}_list(&self) -> Result<Option<{list_js}>, ValueFailure> {{",
                f"    let view = {self.call(item)};",
                "    Ok(crate::class_macro::child_get(&view).map(|element| {",
                f"        {list_js}::from_rust(biodivine_lib_sbml::xml::XmlList::from(element))",
                "    }))",
                "}",
            ]
            if not required:
                lines += [
                    f"/// The `{name}` list, created empty (and attached) when the element has none.",
                    f"#[wasm_bindgen(js_name = create{js[0].upper() + js[1:]}List)]",
                    f"pub fn create_{name}_list(&self) -> Result<{list_js}, ValueFailure> {{",
                    f"    Ok({list_js}::from_rust(crate::class_macro::child_create_list(&{self.call(item)})))",
                    "}",
                    f"/// Removes the `{name}` list element and every item in it.",
                    f"#[wasm_bindgen(js_name = {js_clear}List)]",
                    f"pub fn clear_{name}_list(&self) -> Result<(), ValueFailure> {{",
                    f"    crate::class_macro::child_clear(&{self.call(item)});",
                    "    Ok(())",
                    "}",
                ]
            return lines
        if plan.kind == "math-node":
            lines = docs or [f"/// The typed formula node of the `{name}` field."]
            optional = "Option<MathNode>" in item.signature
            lines += [
                f"#[wasm_bindgen(js_name = {js})]",
                f"pub fn {name}(&self) -> Result<{'Option<crate::math::MathNode>' if optional else 'crate::math::MathNode'}, ValueFailure> {{",
            ]
            if optional:
                lines.append(f"    Ok({self.call(item)}.map(crate::math::MathNode::from_rust))")
            else:
                lines.append(f"    Ok(crate::math::MathNode::from_rust({self.call(item)}))")
            lines.append("}")
            return lines
        if plan.kind == "math-nodes":
            lines = docs or [f"/// The typed formula nodes of the `{name}` field."]
            # An accessor that is already plural keeps its name; a singular one gets the `s`.
            plural = js if js.endswith("s") else f"{js}s"
            lines += [
                f"#[wasm_bindgen(js_name = {plural})]",
                f"pub fn {name}(&self) -> Result<Vec<crate::math::MathNode>, ValueFailure> {{",
                f"    Ok({self.call(item)}",
                "        .into_iter()",
                "        .map(crate::math::MathNode::from_rust)",
                "        .collect())",
                "}",
            ]
            return lines
        if plan.kind in {
            "sbase-qualifier-statements",
            "sbase-qualifier-add",
            "sbase-qualifier-remove-one",
            "sbase-qualifier-remove",
        }:
            call = self.call(item)
            if plan.kind == "sbase-qualifier-statements":
                return (docs or ["/// The MIRIAM / RDF qualifier statements of this object."]) + [
                    f"#[wasm_bindgen(js_name = {js})]",
                    f"pub fn {name}(&self) -> Result<js_sys::Array, ValueFailure> {{",
                    "    let array = js_sys::Array::new();",
                    f"    for statement in {call} {{",
                    "        let entry: JsValue = js_sys::Object::new().into();",
                    "        js_sys::Reflect::set(&entry, &\"namespace\".into(), &JsValue::from_str(&statement.namespace)).ok();",
                    "        js_sys::Reflect::set(&entry, &\"qualifier\".into(), &JsValue::from_str(&statement.qualifier)).ok();",
                    "        let resources = js_sys::Array::new();",
                    "        for resource in &statement.resources {",
                    "            resources.push(&JsValue::from_str(resource));",
                    "        }",
                    "        js_sys::Reflect::set(&entry, &\"resources\".into(), &resources.into()).ok();",
                    "        array.push(&entry);",
                    "    }",
                    "    Ok(array)",
                    "}",
                ]
            if plan.kind == "sbase-qualifier-add":
                return (docs or ["/// Adds one resource to one qualifier statement of this object."]) + [
                    f"#[wasm_bindgen(js_name = {js})]",
                    f"pub fn {name}(&self, namespace_url: &str, qualifier: &str, resource: &str) -> Result<(), ValueFailure> {{",
                    f"    {call[:-1]}, crate::annotations::known_qualifier_namespace(namespace_url)?, qualifier, resource)"
                    ".map_err(|error| ValueFailure::new(\"\", None, error.to_string()))?;",
                    "    Ok(())",
                    "}",
                ]
            if plan.kind == "sbase-qualifier-remove-one":
                return (docs or ["/// Removes one resource from one qualifier statement of this object."]) + [
                    f"#[wasm_bindgen(js_name = {js})]",
                    f"pub fn {name}(&self, namespace_url: &str, qualifier: &str, resource: &str) -> Result<bool, ValueFailure> {{",
                    f"    Ok({call[:-1]}, namespace_url, qualifier, resource))",
                    "}",
                ]
            return (docs or ["/// Removes every resource of one qualifier statement of this object."]) + [
                f"#[wasm_bindgen(js_name = {js})]",
                f"pub fn {name}(&self, namespace_url: &str, qualifier: &str) -> Result<bool, ValueFailure> {{",
                f"    Ok({call[:-1]}, namespace_url, qualifier))",
                "}",
            ]
        if plan.kind in {"math-set", "math-set-infix", "math-from-infix", "sbase-content-set"}:
            # The formula and content writers. `call` is the inherent form
            # (`self.this()?.set_math()`) or the trait-qualified form
            # (`<T as Rule>::set_math(self.this()?)`); the argument goes inside its
            # closing parenthesis, after the receiver the trait form already carries.
            call = self.call(item)
            separator = ", " if call.endswith("(self.this()?)") else ""
            if plan.kind == "math-set":
                return (docs or [f"/// Replace the `math` child with a new formula holding `expression`."]) + [
                    f"#[wasm_bindgen(js_name = {js})]",
                    f"pub fn {name}(&self, node: &crate::math::MathNode) -> Result<(), ValueFailure> {{",
                    "    let node = node.rust()?;",
                    "    crate::element::check_attachable(",
                    "        biodivine_lib_sbml::xml::XmlWrapper::xml_element(self.this()?),",
                    "        node.xml_element(),",
                    f'        "{js_name}",',
                    "    )?;",
                    f"    {call[:-1]}{separator}node);",
                    "    Ok(())",
                    "}",
                ]
            if plan.kind == "math-set-infix":
                return (docs or [f"/// Replace the `math` child with the formula `text` denotes."]) + [
                    f"#[wasm_bindgen(js_name = {js})]",
                    f"pub fn {name}(&self, text: &str) -> Result<(), ValueFailure> {{",
                    f"    {call[:-1]}{separator}text).map_err(|errors| crate::math::infix_failure(text, errors))?;",
                    "    Ok(())",
                    "}",
                ]
            if plan.kind == "sbase-content-set":
                fallback = (
                    "/// Replace the `notes` child with XHTML parsed from `source`."
                    if name == "set_notes_from_xhtml"
                    else "/// Replace the `annotation` child with the `<annotation>` element parsed from `source`."
                )
                return (docs or [fallback]) + [
                    f"#[wasm_bindgen(js_name = {js})]",
                    f"pub fn {name}(&self, source: &str) -> Result<(), ValueFailure> {{",
                    f"    {call[:-1]}{separator}source).map_err(|message| ValueFailure::new(\"\", None, message))?;",
                    "    Ok(())",
                    "}",
                ]
            return (docs or ["/// A new formula from infix text."]) + [
                f"#[wasm_bindgen(js_name = {js})]",
                f"pub fn {name}(document: &crate::document::SbmlDocument, text: &str) -> Result<Math, ValueFailure> {{",
                "    let xml_document = document.root()?.rust()?.document();",
                "    biodivine_lib_sbml::math::Math::from_infix(xml_document, text)",
                "        .map(Math::from_rust)",
                "        .map_err(|errors| crate::math::infix_failure(text, errors))",
                "}",
            ]
        if plan.kind in {"value-get", "value-optional-get", "value-count", "value-set"}:
            return self.render_value_member(plan, js_name, js, docs)
        if plan.kind in {"class-list", "class-optional", "class-param", "xml-node-list", "node-param", "void", "string-list", "string-list-set"}:
            return self.render_typed_member(plan, js_name, js, docs)
        raise UnknownMember(item.path, f"cannot render the plan kind `{plan.kind}`")

    def render_identity(self, plan: MemberPlan, js_name: str, rust_path: str, docs: list[str]) -> list[str]:
        """One member of the `SbmlObject` identity surface (see `plan_identity`)."""
        kind = plan.kind
        trait = "<{p} as biodivine_lib_sbml::xml::SbmlObject>".format(p=rust_path)
        if kind == "identity-name":
            return (docs or ["/// The primary local name of the element this type stands for."]) + [
                "#[wasm_bindgen(js_name = elementName)]",
                f"pub fn identity_element_name() -> String {{",
                f"    {trait}::ELEMENT_NAME.to_string()",
                "}",
            ]
        if kind == "identity-namespace":
            return (
                docs
                or ["/// The URL of the element namespace this type stands for (the one the crate writes)."]
            ) + [
                "#[wasm_bindgen(js_name = elementNamespace)]",
                f"pub fn identity_element_namespace() -> String {{",
                f"    {trait}::ELEMENT_NAMESPACE.1.to_string()",
                "}",
            ]
        if kind == "identity-xsi":
            return (
                docs
                or ["/// The written value of `xsi:type` this type is told apart by, when it is."]
            ) + [
                "#[wasm_bindgen(js_name = xsiType)]",
                f"pub fn identity_xsi_type() -> Option<String> {{",
                f"    {trait}::XSI_TYPE.map(|value| value.to_string())",
                "}",
            ]
        if kind == "identity-names":
            return (
                docs or ["/// Every local name this type recognizes, primary first."]
            ) + [
                "#[wasm_bindgen(js_name = elementNames)]",
                f"pub fn identity_element_names() -> Vec<String> {{",
                f"    {trait}::element_names().iter().map(|name| name.to_string()).collect()",
                "}",
            ]
        if kind == "identity-matches":
            return (
                docs
                or [
                    "/// Whether an element is an element of this type, by the library's own",
                    "/// identity check (namespace family, local name and `xsi:type`).",
                ]
            ) + [
                "#[wasm_bindgen(js_name = matchesElement)]",
                "pub fn matches_element(",
                "    element: &crate::element::XmlElement,",
                ") -> Result<bool, ValueFailure> {",
                f"    Ok({trait}::matches_element(&element.rust()?))",
                "}",
            ]
        if kind == "identity-is":
            return (
                docs or ["/// Whether this object really is an instance of its type."]
            ) + [
                "#[wasm_bindgen(js_name = isElement)]",
                "pub fn is_element(&self) -> Result<bool, ValueFailure> {",
                "    let value = self.inner_typed()?;",
                f"    Ok({trait}::is_element(&value))",
                "}",
            ]
        if kind == "identity-try-from":
            return (
                docs
                or [
                    "/// Views an element as this type, checking the identity instead of trusting",
                    "/// the caller; `None` when the element is of another type.",
                ]
            ) + [
                "#[wasm_bindgen(js_name = tryFromElement)]",
                "pub fn try_from_element(",
                "    element: &crate::element::XmlElement,",
                f") -> Result<Option<{js_name}>, ValueFailure> {{",
                f"    Ok({trait}::try_from_element(element.rust()?).map({js_name}::from_rust))",
                "}",
            ]
        raise UnknownMember(plan.item.path, f"cannot render the identity kind `{kind}`")

    def render_cast(self, plan: MemberPlan, js_name: str, rust_path: str, docs: list[str]) -> list[str]:
        """One member of the subtype-cast family (see `plan_subtype_cast`)."""
        super_js = plan.detail["super"]
        super_path = self.rust_path_of(super_js)
        trait = plan.item.impl_trait  # `XmlSubtype` or `XmlNamedSubtype`
        qualified = "<{p} as biodivine_lib_sbml::xml::{t}<{s}>>".format(
            p=rust_path, t=trait, s=super_path
        )
        if plan.kind == "cast-expected_tag_name":
            return (
                docs or ["/// The tag name the supertype element is written with."]
            ) + [
                "#[wasm_bindgen(js_name = expectedTagName)]",
                f"pub fn expected_tag_name() -> String {{",
                f"    {qualified}::expected_tag_name().to_string()",
                "}",
            ]
        if plan.kind == "cast-try_cast_from_super":
            return (
                docs
                or [
                    "/// Casts a supertype object to this type, or `None` when the element is of",
                    "/// another subtype (the checked way to ask \"is this really the subtype?\").",
                ]
            ) + [
                "#[wasm_bindgen(js_name = tryCastFromSuper)]",
                f"pub fn try_cast_from_super(value: &{super_js}) -> Result<Option<{js_name}>, ValueFailure> {{",
                f"    Ok({qualified}::try_cast_from_super(&value.inner_typed()?).map({js_name}::from_rust))",
                "}",
            ]
        if plan.kind == "cast-cast_from_super":
            return (
                docs
                or [
                    "/// Casts a supertype object to this type, throwing when the element is of",
                    "/// another subtype; use `tryCastFromSuper` to test first.",
                ]
            ) + [
                "#[wasm_bindgen(js_name = castFromSuper)]",
                f"pub fn cast_from_super(value: &{super_js}) -> Result<{js_name}, ValueFailure> {{",
                "    let handle = value.inner_typed()?;",
                f"    {qualified}::try_cast_from_super(&handle)",
                f"        .map({js_name}::from_rust)",
                "        .ok_or_else(|| ValueFailure::new(",
                "            \"\",",
                "            None,",
                f"            \"the element is not a `{js_name}`; test it with `tryCastFromSuper` first\",",
                "        ))",
                "}",
            ]
        if plan.kind == "cast-upcast":
            return (
                docs or ["/// This object as its supertype class."]
            ) + [
                "#[wasm_bindgen(js_name = upcast)]",
                f"pub fn upcast(&self) -> Result<{super_js}, ValueFailure> {{",
                f"    Ok({super_js}::from_rust({qualified}::upcast(&self.inner_typed()?)))",
                "}",
            ]
        raise UnknownMember(plan.item.path, f"cannot render the cast kind `{plan.kind}`")

    def render_value_member(self, plan: MemberPlan, js_name: str, js: str, docs: list[str]) -> list[str]:
        """The value-shaped `wrapper-accessor` members: plain getters, count and validated setters."""
        item = plan.item
        name = item.path.rpartition("::")[2]
        if plan.kind == "value-get":
            value = plan.detail["value"]
            return (docs or [f"/// The `{name}` value, as the type crosses the boundary."]) + [
                f"#[wasm_bindgen(js_name = {js})]",
                f"pub fn {name}(&self) -> Result<wasm_bindgen::JsValue, ValueFailure> {{",
                f"    Ok(<{value_type_path(value)} as crate::values::WasmValue>::to_js(&self.this()?.{name}()))",
                "}",
            ]
        if plan.kind == "value-optional-get":
            value = plan.detail["value"]
            return (docs or [f"/// The `{name}` value, or `undefined` when it is absent."]) + [
                f"#[wasm_bindgen(js_name = {js})]",
                f"pub fn {name}(&self) -> Result<wasm_bindgen::JsValue, ValueFailure> {{",
                f"    Ok(match self.this()?.{name}() {{",
                f"        Some(value) => <{value_type_path(value)} as crate::values::WasmValue>::to_js(&value),",
                "        None => wasm_bindgen::JsValue::UNDEFINED,",
                "    })",
                "}",
            ]
        if plan.kind == "value-count":
            return (docs or [f"/// The `{name}` count, as a number."]) + [
                f"#[wasm_bindgen(js_name = {js})]",
                f"pub fn {name}(&self) -> Result<wasm_bindgen::JsValue, ValueFailure> {{",
                f"    Ok(wasm_bindgen::JsValue::from_f64(self.this()?.{name}() as f64))",
                "}",
            ]
        # value-set: the parameter crosses as a JavaScript value and is validated by `WasmValue`,
        # so an identifier setter carries the syntax message of section 5.1 rule 5.
        value = plan.detail["value"]
        # Unlike a property setter (`class_macro::prop_set`), this one calls a typed library
        # setter, which takes a value: `null` and `undefined` cannot cross as one. The doc says so,
        # and names the removal when the library pairs the setter with a `clear_` method.
        owner = plan.item.path.rpartition("::")[0]
        clear = "clear_" + name[len("set_"):] if name.startswith("set_") else None
        has_clear = clear is not None and any(
            other.item.path == f"{owner}::{clear}" for other in self.plans.get(owner, [])
        )
        removal = (
            f" `{camel(clear)}()` removes the value." if has_clear else ""
        )
        note = [
            "///",
            "/// `null` and `undefined` are not values of the type: they throw an `SbmlValueError`",
            "/// like any other value the type does not accept." + removal,
        ]
        return (docs or [f"/// Sets the `{name}` value."]) + note + [
            f"#[wasm_bindgen(js_name = {js})]",
            f"pub fn {name}(&self, value: &wasm_bindgen::JsValue) -> Result<(), ValueFailure> {{",
            f"    let parsed = <{value_type_path(value)} as crate::values::WasmValue>::from_js(value)",
            f"        .map_err(|message| ValueFailure::new(\"{js}\", None, message))?;",
            f"    self.this()?.{name}(&parsed);",
            "    Ok(())",
            "}",
        ]

    def render_typed_member(self, plan: MemberPlan, js_name: str, js: str, docs: list[str]) -> list[str]:
        """The typed-shaped `wrapper-accessor` members: object lists, optional objects, pushes."""
        item = plan.item
        name = item.path.rpartition("::")[2]
        if plan.kind == "class-list":
            inner = plan.detail["inner"]
            source = plan.detail.get("source", "vec")
            read = (
                f"self.this()?.{name}()"
                if source == "vec"
                else f"self.this()?.{name}().as_vec()"
            )
            return (docs or [f"/// The `{name}` items, as objects of the `{inner}` class."]) + [
                f"#[wasm_bindgen(js_name = {js})]",
                f"pub fn {name}(&self) -> Result<Vec<{inner}>, ValueFailure> {{",
                f"    Ok({read}.into_iter()",
                f"        .map({inner}::from_rust)",
                "        .collect())",
                "}",
            ]
        if plan.kind == "class-optional":
            inner = plan.detail["inner"]
            return (docs or [f"/// The `{name}` object, or `null` when it is absent."]) + [
                f"#[wasm_bindgen(js_name = {js})]",
                f"pub fn {name}(&self) -> Result<Option<{inner}>, ValueFailure> {{",
                f"    Ok(self.this()?.{name}().map({inner}::from_rust))",
                "}",
            ]
        if plan.kind == "class-param":
            inner = plan.detail["inner"]
            return (docs or [f"/// Appends one `{inner}` object."]) + [
                f"#[wasm_bindgen(js_name = {js})]",
                f"pub fn {name}(&self, value: &{inner}) -> Result<(), ValueFailure> {{",
                "    let value = value.inner_typed()?;",
                "    crate::element::check_attachable(",
                "        biodivine_lib_sbml::xml::XmlWrapper::xml_element(self.this()?),",
                "        biodivine_lib_sbml::xml::XmlWrapper::xml_element(&value),",
                f'        "{js_name}",',
                "    )?;",
                f"    self.this()?.{name}(value);",
                "    Ok(())",
                "}",
            ]
        if plan.kind == "xml-node-list":
            return (docs or [f"/// The `{name}` elements, as generic element handles."]) + [
                f"#[wasm_bindgen(js_name = {js})]",
                f"pub fn {name}(&self) -> Result<Vec<crate::element::XmlElement>, ValueFailure> {{",
                f"    Ok(self.this()?.{name}()",
                "        .into_iter()",
                "        .map(crate::element::XmlElement::from_rust)",
                "        .collect())",
                "}",
            ]
        if plan.kind == "node-param":
            return (docs or [f"/// Sets or appends the formula node of the `{name}` field."]) + [
                f"#[wasm_bindgen(js_name = {js})]",
                f"pub fn {name}(&self, node: &crate::math::MathNode) -> Result<(), ValueFailure> {{",
                "    let node = node.rust()?;",
                "    crate::element::check_attachable(",
                "        biodivine_lib_sbml::xml::XmlWrapper::xml_element(self.this()?),",
                "        node.xml_element(),",
                f'        "{js_name}",',
                "    )?;",
                f"    self.this()?.{name}(node);",
                "    Ok(())",
                "}",
            ]
        if plan.kind == "void":
            return (docs or [f"/// The `{name}` operation."]) + [
                f"#[wasm_bindgen(js_name = {js})]",
                f"pub fn {name}(&self) -> Result<(), ValueFailure> {{",
                f"    self.this()?.{name}();",
                "    Ok(())",
                "}",
            ]
        if plan.kind == "string-list":
            return (docs or [f"/// The `{name}` values, as strings."]) + [
                f"#[wasm_bindgen(js_name = {js})]",
                f"pub fn {name}(&self) -> Result<Vec<String>, ValueFailure> {{",
                f"    Ok({self.call(item)})",
                "}",
            ]
        if plan.kind == "string-list-set":
            return (docs or [f"/// Sets the `{name}` values."]) + [
                f"#[wasm_bindgen(js_name = {js})]",
                f"pub fn {name}(&self, value: Vec<String>) -> Result<(), ValueFailure> {{",
                "    let value: Vec<&str> = value.iter().map(|it| it.as_str()).collect();",
                f"    self.this()?.{name}(&value);",
                "    Ok(())",
                "}",
            ]
        raise UnknownMember(item.path, f"cannot render the typed kind `{plan.kind}`")

    def stem_of_class(self, js_name: str) -> str:
        """The generated file a class lives in, by its JavaScript name."""
        path = next(path for path, name in self.classes.items() if name == js_name)
        return self.file_stem(path)

    def referenced_classes(self, plan: MemberPlan) -> set[str]:
        """The generated classes a member's signature names (for the import list of its file).

        A list plan names its *list* class, not its item class: the getter wraps the element in
        the list class, and the item class belongs to the file the list macro is emitted in.
        """
        referenced = set()
        if plan.kind == "child" and plan.detail.get("inner") not in (None, "XmlElement"):
            referenced.add(plan.detail["inner"])
        if plan.kind in {"class-list", "class-optional", "class-param"}:
            referenced.add(plan.detail["inner"])
        if plan.kind.startswith("cast-"):
            referenced.add(plan.detail["super"])
        return referenced

    def render_file(self, stem: str) -> str:
        paths = sorted(
            path
            for path, name in self.classes.items()
            if path.split("::")[0] and self.file_stem(path) == stem
        )
        lines = [GENERATED_HEADER.format(what=f"The `{stem}` wrapper classes of the library.")]
        lines.append("")
        lines.append("use crate::error::ValueFailure;")
        lines.append("use wasm_bindgen::prelude::*;")
        # A class (or a list class) that lives in another generated module is imported by name;
        # within one module the plain name resolves.
        uses: set[tuple[str, str]] = set()
        list_stem = {list_name: stem for stem, entries in self.lists.items() for list_name, _r, _i in entries}
        for path in paths:
            for plan in self.plans[path]:
                for inner in self.referenced_classes(plan):
                    if self.stem_of_class(inner) != stem:
                        uses.add((self.stem_of_class(inner), inner))
                if plan.kind == "list":
                    list_name = f"{plan.detail['item']}List"
                    if list_stem.get(list_name, stem) != stem:
                        uses.add((list_stem[list_name], list_name))
        for list_name, _item_rust, item_js in sorted(self.lists.get(stem, [])):
            if self.stem_of_class(item_js) != stem:
                uses.add((self.stem_of_class(item_js), item_js))
        for use_stem, use_name in sorted(uses):
            lines.append(f"use crate::generated::{gw.rust_module(use_stem)}::{use_name};")
        for path in paths:
            lines.append("")
            lines.append(self.render_class(path))
        for list_name, item_rust, item_js in sorted(self.lists.get(stem, [])):
            lines.append("")
            lines.append(f"crate::sbml_wasm_list!({list_name}, {item_rust}, {item_js});")
        return "\n".join(lines)

    # -- the dispatch table and the manifest (task A2) -------------------------------------------

    def render_dispatch(self) -> str:
        """`src/generated/dispatch.rs`: the element-to-class table and the test fixtures."""
        lines = [
            GENERATED_HEADER.format(
                what="the dispatch table of the layer (workbench spec, section 5.2)"
            ),
            "//!",
            "//! Given a generic element, [`dispatch_class`] answers the JavaScript class its element",
            "//! is an instance of, and [`dispatch`] wraps it. The table is the library's own identity",
            "//! check (`SbmlObject::matches_element`) applied in the generated order: for one element",
            "//! tag the most specific class first — a subtype always precedes its supertypes, and the",
            "//! `xsi:type` discrimination of the layout package falls out of the same order — so the",
            "//! first class that matches is the most specific one. An element no class matches (a",
            "//! render-package element, a `<listOf*>` container, a fabricated tag) resolves to the",
            "//! generic `XmlElement` wrapper: [`dispatch`] answers `None` and `XmlElement.typed()`",
            "//! answers `undefined`.",
            "//!",
            "//! A package view is not a candidate: `FbcSpecies` and `FbcReaction` add the FBC",
            "//! attributes to every core `<species>` and `<reaction>` and have no identity of their",
            "//! own, so answering them would hide the core accessors of every species. The dispatch",
            "//! answers the core class, and a caller that wants the package attributes casts",
            "//! (`FbcSpecies.castFromSuper`). A view is a class whose supertype lives in another",
            "//! library module and which claims only its supertype's tags.",
            "//!",
            "//! The order is derived, not hand-written: the subtype map comes from the crate's own",
            "//! `impl XmlSubtype<Super> for Sub` declarations (the same source the Python layer",
            "//! reads), and the tag-to-classes map from the `#[sbml_object(..)]` declarations. A tag",
            "//! two unrelated classes claim fails the generator run rather than guessing.",
            "//!",
            "//! The fixture table at the bottom is data for the test suite (workbench spec, section",
            "//! 5.6): one row per class and element tag, each with the element to build and the class",
            "//! dispatch must resolve it to. The dispatch test walks the rows, so a class added to",
            "//! the library joins the coverage without an edit to the test.",
        ]
        lines.append("")
        lines.append("use biodivine_lib_sbml::xml::SbmlObject;")
        lines.append("use wasm_bindgen::prelude::*;")
        for js in sorted(self.info):
            stem = self.file_stem(next(p for p, n in self.classes.items() if n == js))
            if stem != "dispatch":
                lines.append(f"use crate::generated::{gw.rust_module(stem)}::{js};")
        lines.append("")
        lines.append(
            "// The arm shape is uniform on purpose: every claimed tag runs the same identity"
        )
        lines.append("// checks in dispatch order, and a single-candidate tag is not special-cased.")
        lines.append("#[allow(clippy::collapsible_match)]")
        lines.append(
            "/// The class an element is an instance of, as the JavaScript class name, or `None`"
        )
        lines.append("/// when the element is not a typed object (the generic `XmlElement` case).")
        lines.append("pub fn dispatch_class(element: &biodivine_lib_sbml::xml::XmlElement) -> Option<&'static str> {")
        lines.append("    let tag = element.tag_name();")
        lines.append("    match tag.as_str() {")
        for tag in sorted(self.tag_claimants):
            claimants = self.tag_claimants[tag]
            lines.append(f"        {rust_str(tag)} => {{")
            for js in claimants:
                rust_path = gw.rust_path(self.info[js].path)
                lines.append(f"            if <{rust_path} as SbmlObject>::matches_element(element) {{")
                lines.append(f"                return Some({rust_str(js)});")
                lines.append("            }")
            lines.append("        }")
        lines.append("        _ => {}")
        lines.append("    }")
        lines.append("    None")
        lines.append("}")
        lines.append("")
        lines.append(
            "/// The element as an instance of its typed class, or `None` when the element is not"
        )
        lines.append("/// a typed object. The identity was checked by `dispatch_class`; the wrap is")
        lines.append("/// the library's own `From` conversion.")
        lines.append("pub fn dispatch(element: &biodivine_lib_sbml::xml::XmlElement) -> Option<JsValue> {")
        lines.append("    match dispatch_class(element)? {")
        for js in sorted(self.info):
            lines.append(f"        {rust_str(js)} => Some({js}::from_library(element.clone()).into()),")
        lines.append("        _ => None,")
        lines.append("    }")
        lines.append("}")
        lines.append("")
        lines.append("/// One dispatch test fixture: the element to build, and the class dispatch")
        lines.append("/// must resolve it to.")
        lines.append("pub struct DispatchFixture {")
        lines.append("    /// The manifest class the row stands for (the class it was generated from).")
        lines.append("    pub class: &'static str,")
        lines.append("    /// The element local name to build.")
        lines.append("    pub tag: &'static str,")
        lines.append("    /// The namespace to build it in, as the `(prefix, url)` pair the crate writes.")
        lines.append("    pub namespace: (&'static str, &'static str),")
        lines.append("    /// The `xsi:type` to write, when the class is told apart that way.")
        lines.append("    pub xsi_type: Option<&'static str>,")
        lines.append("    /// The class `dispatch_class` must answer: the fixture class itself for a")
        lines.append("    /// concrete class, the most specific subtype for a supertype row (the")
        lines.append("    /// dispatch answers the most specific class, by design), and the core class")
        lines.append("    /// for a package view (`FbcSpecies` answers `Species`: a view is reached by")
        lines.append("    /// its cast, never by the dispatch).")
        lines.append("    pub expected: Option<&'static str>,")
        lines.append("}")
        lines.append("")
        lines.append("/// Every class of the manifest, once per element tag it recognizes (generated).")
        lines.append("pub const DISPATCH_FIXTURES: &[DispatchFixture] = &[")
        for js in sorted(self.info):
            info = self.info[js]
            for tag in info.decl.names:
                expected = self.winner(tag, info.decl.xsi_type)
                xsi_literal = "None" if info.decl.xsi_type is None else f"Some({rust_str(info.decl.xsi_type)})"
                expected_literal = "None" if expected is None else f"Some({rust_str(expected)})"
                lines.append("    DispatchFixture {")
                lines.append(f"        class: {rust_str(js)},")
                lines.append(f"        tag: {rust_str(tag)},")
                lines.append(f"        namespace: biodivine_lib_sbml::{info.namespace_constant},")
                lines.append(f"        xsi_type: {xsi_literal},")
                lines.append(f"        expected: {expected_literal},")
                lines.append("    },")
        lines.append("];")
        return "\n".join(lines)

    def winner(self, tag: str, xsi_type: str | None) -> str | None:
        """The class dispatch answers for a fresh element of `tag` (and `xsi_type`), simulated.

        The simulation mirrors `SbmlObject::matches_element`: the local name must be recognized,
        and a class that declares an `xsi:type` matches only an element carrying that value. The
        chain order puts every subtype before its supertypes, so the first match is the most
        specific. `None` (no class claims the tag) cannot happen for a declared tag but is
        answered honestly if it ever does.
        """
        for js in self.chain_order:
            if js in self.package_views:
                continue
            info = self.info[js]
            if tag not in info.decl.names:
                continue
            if info.decl.xsi_type is None or info.decl.xsi_type == xsi_type:
                return js
        return None

    def render_manifest(self) -> str:
        """`src/generated/manifest.rs`: `sbmlManifest()` of the workbench spec section 5.5."""
        lines = [
            GENERATED_HEADER.format(what="the manifest of the layer (workbench spec, section 5.5)"),
            "//!",
            "//! `sbmlManifest()` describes every generated class as plain JSON data: the package of",
            "//! origin, the element identity (name, every recognized name, the namespaces of every",
            "//! level and version the library reads, the `xsi:type` when there is one), the",
            "//! attributes with their JavaScript name, type, required flag, the package each",
            "//! member comes from and the namespace prefix each attribute is written with, the",
            "//! children and the lists. The per-member package is what lets",
            "//! the workbench show package attributes **only when the document declares that",
            "//! package** — the py-sys manifest merges every package's attributes into one class,",
            "//! this one keeps the origin. The result also carries the closed MathML operator and",
            "//! constant sets as the named properties `mathOperators` and `mathConstants` (the",
            "//! same lists the standalone `mathOperatorNames()` / `mathConstantNames()` exports",
            "//! return), so a consumer reads them from the manifest alone.",
            "//!",
            "//! The facts are read, not hand-written: the identity from the `#[sbml_object(..)]",
            "//! declarations, the member package and namespace from the `NS_*` constant the",
            "//! accessor body writes,",
            "//! the enumeration values from the `Display` implementation or the `strum` attributes.",
            "//! A fact the generator cannot read fails the run.",
            "//!",
            "//! The reference attributes are marked at run time from the library's own reference",
            "//! table (the `references` module, workbench spec section 6.2, task A4): every",
            "//! attribute whose (element tag, attribute name) pair is a row of the table carries a",
            "//! `refKind` (the identifier space: `SId`, `UnitSId` or `MetaId`), and the `SId`-typed",
            "//! rows whose kind is not `MetaId` are typed `SIdRef`. A row whose targets are",
            "//! concrete adds `refTargets` — the manifest class names the value may name — with the",
            "//! `refTargetPackage` they live in; a row whose targets are `None` (the value may name",
            "//! any object) adds nothing more, so `refKind` alone marks the reference. The lookup is",
            "//! `biodivine_lib_sbml::references::find_entry` at run time: the table is the single",
            "//! source, and a table change moves the manifest without a regeneration. The schema is",
            "//! stated in this crate's `BINDINGS.md`.",
        ]
        lines.append("")
        lines.append("use biodivine_lib_sbml::math::{MathConstant, MathOperator};")
        lines.append("use wasm_bindgen::prelude::*;")
        lines.append("")
        lines.append("/// How an attribute value crosses the boundary, as the manifest spells it.")
        lines.append("pub enum ManifestType {")
        lines.append("    /// A scalar type: `bool`, `double`, `u32`, `String`, `SId`, `MetaId`,")
        lines.append("    /// `SboTerm`.")
        lines.append("    Plain(&'static str),")
        lines.append("    /// An enumeration: its name and the values the document spells, in the")
        lines.append("    /// order the library declares them.")
        lines.append("    Enum(&'static str, &'static [&'static str]),")
        lines.append("}")
        lines.append("")
        lines.append("/// The namespaces an element's identity spans, and how to resolve them.")
        lines.append("pub enum ManifestNamespaces {")
        lines.append("    /// The core namespace: every published SBML root namespace, the family")
        lines.append("    /// the library's core identity check accepts.")
        lines.append("    Core,")
        lines.append("    /// A package: every published version URL of the package.")
        lines.append("    Package(&'static str),")
        lines.append("    /// One fixed URL (MathML).")
        lines.append("    Fixed(&'static str),")
        lines.append("}")
        lines.append("")
        lines.append("/// One attribute of one class.")
        lines.append("pub struct ManifestAttribute {")
        lines.append("    /// The document spelling of the attribute (`initialAmount`): the local name, or")
        lines.append("    /// `prefix:local` (`qual:id`) for a package attribute whose local name a core")
        lines.append("    /// attribute of the same class also has, so the names of a class stay unique.")
        lines.append("    pub name: &'static str,")
        lines.append("    /// The JavaScript accessor base (`initialAmount`).")
        lines.append("    pub js: &'static str,")
        lines.append("    /// The value type.")
        lines.append("    pub type_: ManifestType,")
        lines.append("    /// Whether the specification requires the attribute.")
        lines.append("    pub required: bool,")
        lines.append("    /// The package the member comes from (the origin the UI gates on).")
        lines.append("    pub package: &'static str,")
        lines.append("    /// The namespace prefix the attribute is written with (`qual` for a qual")
        lines.append("    /// attribute, `sbml` for the MathML `cn`'s `units`), or `None` when the")
        lines.append("    /// attribute is written unprefixed, in no namespace (every core and MathML")
        lines.append("    /// attribute). It is stated, not derived from `package`: the `cn` `units`")
        lines.append("    /// has package `mathml` but namespace `sbml`, and a core attribute of a")
        lines.append("    /// package view has a package namespace's prefix in neither field. The")
        lines.append("    /// local name is the part of `name` after the `:` when `name` is already")
        lines.append("    /// prefixed (`qual:id`, `xsi:type`); the written name is")
        lines.append("    /// `namespace:local` when `namespace` is `Some`, else `local`.")
        lines.append("    pub namespace: Option<&'static str>,")
        lines.append("}")
        lines.append("")
        lines.append("/// One child element of one class.")
        lines.append("pub struct ManifestChild {")
        lines.append("    /// The document spelling of the child element (`kineticLaw`).")
        lines.append("    pub name: &'static str,")
        lines.append("    /// The class of the child (`KineticLaw`), or `XmlElement` for the")
        lines.append("    /// generic wrapper (notes, annotation).")
        lines.append("    pub class: &'static str,")
        lines.append("    /// The package the member comes from.")
        lines.append("    pub package: &'static str,")
        lines.append("    /// Whether the specification requires the child.")
        lines.append("    pub required: bool,")
        lines.append("}")
        lines.append("")
        lines.append("/// One list child of one class.")
        lines.append("pub struct ManifestList {")
        lines.append("    /// The document spelling of the list element (`listOfReactants`).")
        lines.append("    pub name: &'static str,")
        lines.append("    /// The accessor stem of the list (`reactants`): the binding methods are")
        lines.append("    /// `get{Camel(js)}List()` and friends, so `qualSpecies` gives")
        lines.append("    /// `getQualSpeciesList`. It is the stem of the list accessor, not a name")
        lines.append("    /// derived from the XML: `listOfQualitativeSpecies` has the stem")
        lines.append("    /// `qualSpecies`, not `qualitativeSpecies` (the `listOf` prefix drops,")
        lines.append("    /// and the accessor's own short name is what remains).")
        lines.append("    pub js: &'static str,")
        lines.append("    /// The class of the items (`SpeciesReference`).")
        lines.append("    pub item_class: &'static str,")
        lines.append("    /// The package the member comes from.")
        lines.append("    pub package: &'static str,")
        lines.append("    /// Whether the specification requires the list.")
        lines.append("    pub required: bool,")
        lines.append("}")
        lines.append("")
        lines.append("/// The element identity of one class.")
        lines.append("pub struct ManifestElement {")
        lines.append("    /// The primary local name (`species`).")
        lines.append("    pub name: &'static str,")
        lines.append("    /// Every local name the class recognizes, primary first.")
        lines.append("    pub names: &'static [&'static str],")
        lines.append("    /// The namespaces the identity spans.")
        lines.append("    pub namespaces: ManifestNamespaces,")
        lines.append("    /// The `xsi:type` the class is told apart by, when it is.")
        lines.append("    pub xsi_type: Option<&'static str>,")
        lines.append("}")
        lines.append("")
        lines.append("/// One class of the manifest.")
        lines.append("pub struct ManifestClass {")
        lines.append("    /// The JavaScript class name (`Species`).")
        lines.append("    pub class: &'static str,")
        lines.append("    /// The package of origin (`core`, `qual`, `fbc`, ..., `mathml`).")
        lines.append("    pub package: &'static str,")
        lines.append("    /// The element identity.")
        lines.append("    pub element: ManifestElement,")
        lines.append("    /// The attributes of the class, in emission order.")
        lines.append("    pub attributes: &'static [ManifestAttribute],")
        lines.append("    /// The child elements of the class.")
        lines.append("    pub children: &'static [ManifestChild],")
        lines.append("    /// The list children of the class.")
        lines.append("    pub lists: &'static [ManifestList],")
        lines.append("}")
        lines.append("")
        lines.append("/// The manifest: every generated class, sorted by class name (generated).")
        lines.append("pub static MANIFEST: &[ManifestClass] = &[")
        for js in sorted(self.info):
            lines.extend(self.render_manifest_class(js))
        lines.append("];")
        lines.append("")
        lines.append("/// The namespace URLs one identity spans, resolved from the library's own")
        lines.append("/// tables (the published roots, the per-package version URLs).")
        lines.append("fn namespace_urls(plan: &ManifestNamespaces) -> Vec<String> {")
        lines.append("    match plan {")
        lines.append("        ManifestNamespaces::Core => biodivine_lib_sbml::SBML_ROOT_NAMESPACES")
        lines.append("            .iter()")
        lines.append("            .map(|url| url.to_string())")
        lines.append("            .collect(),")
        lines.append("        ManifestNamespaces::Package(prefix) => biodivine_lib_sbml::package_urls_of(prefix)")
        lines.append("            .map(|urls| urls.iter().map(|url| url.to_string()).collect())")
        lines.append("            .unwrap_or_default(),")
        lines.append("        ManifestNamespaces::Fixed(url) => vec![url.to_string()],")
        lines.append("    }")
        lines.append("}")
        lines.append("")
        lines.append("/// One property of a plain JavaScript object (the calls cannot fail).")
        lines.append("fn set(object: &js_sys::Object, key: &str, value: &JsValue) {")
        lines.append("    js_sys::Reflect::set(&object.into(), &key.into(), value).ok();")
        lines.append("}")
        lines.append("")
        lines.append("/// The manifest class a reference target names (task A4).")
        lines.append("///")
        lines.append("/// The library's reference table states target tags and the package namespace")
        lines.append("/// they live in; the manifest names classes. The resolution prefers, among")
        lines.append("/// the classes whose identity recognizes the tag in the target's package,")
        lines.append("/// the one whose name is the tag capitalised — the convention every generated")
        lines.append("/// class follows, which tells `Species` from `FbcSpecies` when the target is")
        lines.append("/// the core class. An ambiguous or missing candidate answers the tag itself,")
        lines.append("/// which is what a consumer can always act on.")
        lines.append("fn ref_target_class(tag: &str, package: &str) -> String {")
        lines.append("    let wanted = if package.is_empty() { \"core\" } else { package };")
        lines.append("    let canonical: String = {")
        lines.append("        let mut characters = tag.chars();")
        lines.append("        match characters.next() {")
        lines.append("            Some(first) => first.to_uppercase().collect::<String>() + characters.as_str(),")
        lines.append("            None => String::new(),")
        lines.append("        }")
        lines.append("    };")
        lines.append("    let candidates: Vec<&str> = MANIFEST")
        lines.append("        .iter()")
        lines.append("        .filter(|row| row.package == wanted && row.element.names.contains(&tag))")
        lines.append("        .map(|row| row.class)")
        lines.append("        .collect();")
        lines.append("    if let Some(exact) = candidates.iter().find(|class| **class == canonical) {")
        lines.append("        return (*exact).to_string();")
        lines.append("    }")
        lines.append("    match candidates.as_slice() {")
        lines.append("        [only] => (*only).to_string(),")
        lines.append("        _ => tag.to_string(),")
        lines.append("    }")
        lines.append("}")
        lines.append("")
        lines.append("/// The manifest of the layer, as an array of class objects (generated).")
        lines.append("///")
        lines.append("/// The schema is workbench spec section 5.5. Every entry carries the package")
        lines.append("/// of origin, so a consumer shows package attributes only when the document")
        lines.append("/// declares that package, and every attribute carries its `namespace`")
        lines.append("/// (the written prefix, or `null` when written unprefixed), so a consumer")
        lines.append("/// writes the attribute as `namespace:local` without inferring it from")
        lines.append("/// the package. A reference attribute carries `refKind`, and the")
        lines.append("/// `SId`-typed reference attributes carry the `SIdRef` type and (when the")
        lines.append("/// table states concrete targets) `refTargets` with `refTargetPackage`; the")
        lines.append("/// lookup is the library's reference table at run time (task A4). The array")
        lines.append("/// also carries two named properties, `mathOperators` and `mathConstants`:")
        lines.append("/// the closed MathML operator and constant sets, as the document spells")
        lines.append("/// them (the same lists the standalone `mathOperatorNames()` /")
        lines.append("/// `mathConstantNames()` exports return). The array shape is unchanged —")
        lines.append("/// `length`, iteration and indexing see the class objects only — the")
        lines.append("/// named properties ride alongside them, so existing consumers need no")
        lines.append("/// change and new ones read the sets from the manifest alone.")
        lines.append("#[wasm_bindgen(js_name = sbmlManifest)]")
        lines.append("pub fn sbml_manifest() -> js_sys::Array {")
        lines.append("    let array = js_sys::Array::new();")
        lines.append("    for row in MANIFEST {")
        lines.append("        let class = js_sys::Object::new();")
        lines.append("        set(&class, \"class\", &JsValue::from_str(row.class));")
        lines.append("        set(&class, \"package\", &JsValue::from_str(row.package));")
        lines.append("        let element = js_sys::Object::new();")
        lines.append("        set(&element, \"name\", &JsValue::from_str(row.element.name));")
        lines.append("        let names = js_sys::Array::new();")
        lines.append("        for name in row.element.names {")
        lines.append("            names.push(&JsValue::from_str(name));")
        lines.append("        }")
        lines.append("        set(&element, \"names\", &names.into());")
        lines.append("        let namespaces = js_sys::Array::new();")
        lines.append("        for url in namespace_urls(&row.element.namespaces) {")
        lines.append("            namespaces.push(&JsValue::from_str(&url));")
        lines.append("        }")
        lines.append("        set(&element, \"namespaces\", &namespaces.into());")
        lines.append("        set(")
        lines.append("            &element,")
        lines.append("            \"xsiType\",")
        lines.append("            &match row.element.xsi_type {")
        lines.append("                Some(value) => JsValue::from_str(value),")
        lines.append("                None => JsValue::NULL,")
        lines.append("            },")
        lines.append("        );")
        lines.append("        set(&class, \"element\", &element.into());")
        lines.append("        let attributes = js_sys::Array::new();")
        lines.append("        for attribute in row.attributes {")
        lines.append("            // The row of the library's reference table this attribute is,")
        lines.append("            // when it is one (task A4): the key the table is indexed by is")
        lines.append("            // the (element tag, attribute local name) pair, so every name the")
        lines.append("            // class recognizes is a candidate. A prefixed name (`qual:id`, a")
        lines.append("            // package attribute a core one shadows) takes only a row written in")
        lines.append("            // that package, so it never borrows the core attribute's row.")
        lines.append("            let (prefix, local) = match attribute.name.split_once(':') {")
        lines.append("                Some((prefix, local)) => (Some(prefix), local),")
        lines.append("                None => (None, attribute.name),")
        lines.append("            };")
        lines.append("            let reference = row")
        lines.append("                .element")
        lines.append("                .names")
        lines.append("                .iter()")
        lines.append("                .find_map(|tag| biodivine_lib_sbml::references::find_entry(tag, local))")
        lines.append("                .filter(|entry| prefix.is_none_or(|it| entry.attribute_package == it));")
        lines.append("            let entry = js_sys::Object::new();")
        lines.append("            set(&entry, \"name\", &JsValue::from_str(attribute.name));")
        lines.append("            set(&entry, \"js\", &JsValue::from_str(attribute.js));")
        lines.append("            let type_ = match &attribute.type_ {")
        lines.append("                // A reference attribute is typed `SIdRef` (spec section 5.5):")
        lines.append("                // the accessor's own type (`SId`) upgraded by the table's")
        lines.append("                // statement that the value is a reference. A `MetaId` row")
        lines.append("                // keeps its `MetaId` type, and a `String`-typed row (the")
        lines.append("                // `distrib` units, the MathML `sbml:units`) keeps its")
        lines.append("                // `String`: the type describes the accessor, and `refKind`")
        lines.append("                // marks the reference either way.")
        lines.append("                ManifestType::Plain(name) => match (reference, *name) {")
        lines.append("                    (Some(row_entry), \"SId\")")
        lines.append("                        if !matches!(")
        lines.append("                            row_entry.kind,")
        lines.append("                            biodivine_lib_sbml::references::ReferenceKind::MetaId,")
        lines.append("                        ) =>")
        lines.append("                    {")
        lines.append("                        JsValue::from_str(\"SIdRef\")")
        lines.append("                    }")
        lines.append("                    (_, name) => JsValue::from_str(name),")
        lines.append("                },")
        lines.append("                ManifestType::Enum(name, values) => {")
        lines.append("                    let object = js_sys::Object::new();")
        lines.append("                    set(&object, \"type\", &JsValue::from_str(\"enum\"));")
        lines.append("                    let list = js_sys::Array::new();")
        lines.append("                    for value in *values {")
        lines.append("                        list.push(&JsValue::from_str(value));")
        lines.append("                    }")
        lines.append("                    set(&object, \"name\", &JsValue::from_str(name));")
        lines.append("                    set(&object, \"values\", &list.into());")
        lines.append("                    object.into()")
        lines.append("                }")
        lines.append("            };")
        lines.append("            set(&entry, \"type\", &type_);")
        lines.append("            set(&entry, \"required\", &JsValue::from_bool(attribute.required));")
        lines.append("            set(&entry, \"package\", &JsValue::from_str(attribute.package));")
        lines.append("            set(")
        lines.append("                &entry,")
        lines.append("                \"namespace\",")
        lines.append("                &match attribute.namespace {")
        lines.append("                    Some(prefix) => JsValue::from_str(prefix),")
        lines.append("                    None => JsValue::NULL,")
        lines.append("                },")
        lines.append("            );")
        lines.append("            if let Some(reference) = reference {")
        lines.append("                set(")
        lines.append("                    &entry,")
        lines.append("                    \"refKind\",")
        lines.append("                    &JsValue::from_str(match reference.kind {")
        lines.append("                        biodivine_lib_sbml::references::ReferenceKind::SId => \"SId\",")
        lines.append("                        biodivine_lib_sbml::references::ReferenceKind::UnitSId => {")
        lines.append("                            \"UnitSId\"")
        lines.append("                        }")
        lines.append("                        biodivine_lib_sbml::references::ReferenceKind::MetaId => {")
        lines.append("                            \"MetaId\"")
        lines.append("                        }")
        lines.append("                    }),")
        lines.append("                );")
        lines.append("                // The concrete targets, when the table states them: a row")
        lines.append("                // whose targets are `None` asks only that the value name")
        lines.append("                // some object, and `refKind` alone marks the reference.")
        lines.append("                if let Some(targets) = reference.targets {")
        lines.append("                    let list = js_sys::Array::new();")
        lines.append("                    for tag in targets {")
        lines.append("                        list.push(&JsValue::from_str(&ref_target_class(")
        lines.append("                            tag, reference.target_package")
        lines.append("                        )));")
        lines.append("                    }")
        lines.append("                    set(&entry, \"refTargets\", &list.into());")
        lines.append("                    set(")
        lines.append("                        &entry,")
        lines.append("                        \"refTargetPackage\",")
        lines.append("                        &JsValue::from_str(reference.target_package),")
        lines.append("                    );")
        lines.append("                }")
        lines.append("            }")
        lines.append("            attributes.push(&entry.into());")
        lines.append("        }")
        lines.append("        set(&class, \"attributes\", &attributes.into());")
        lines.append("        let children = js_sys::Array::new();")
        lines.append("        for child in row.children {")
        lines.append("            let entry = js_sys::Object::new();")
        lines.append("            set(&entry, \"name\", &JsValue::from_str(child.name));")
        lines.append("            set(&entry, \"class\", &JsValue::from_str(child.class));")
        lines.append("            set(&entry, \"package\", &JsValue::from_str(child.package));")
        lines.append("            set(&entry, \"required\", &JsValue::from_bool(child.required));")
        lines.append("            children.push(&entry.into());")
        lines.append("        }")
        lines.append("        set(&class, \"children\", &children.into());")
        lines.append("        let lists = js_sys::Array::new();")
        lines.append("        for list in row.lists {")
        lines.append("            let entry = js_sys::Object::new();")
        lines.append("            set(&entry, \"name\", &JsValue::from_str(list.name));")
        lines.append("            set(&entry, \"js\", &JsValue::from_str(list.js));")
        lines.append("            set(&entry, \"itemClass\", &JsValue::from_str(list.item_class));")
        lines.append("            set(&entry, \"package\", &JsValue::from_str(list.package));")
        lines.append("            set(&entry, \"required\", &JsValue::from_bool(list.required));")
        lines.append("            lists.push(&entry.into());")
        lines.append("        }")
        lines.append("        set(&class, \"lists\", &lists.into());")
        lines.append("        array.push(&class.into());")
        lines.append("    }")
        lines.append("    // The closed MathML sets, as named properties of the array (see the doc")
        lines.append("    // above): read from the library's own tables, like everything else here.")
        lines.append("    let array_value: JsValue = array.clone().into();")
        lines.append("    let operators = js_sys::Array::new();")
        lines.append("    for operator in MathOperator::ALL {")
        lines.append("        operators.push(&JsValue::from_str(operator.name()));")
        lines.append("    }")
        lines.append(
            "    js_sys::Reflect::set(&array_value, &\"mathOperators\".into(), &operators.into()).ok();"
        )
        lines.append("    let constants = js_sys::Array::new();")
        lines.append("    for constant in MathConstant::ALL {")
        lines.append("        constants.push(&JsValue::from_str(constant.name()));")
        lines.append("    }")
        lines.append(
            "    js_sys::Reflect::set(&array_value, &\"mathConstants\".into(), &constants.into()).ok();"
        )
        lines.append("    array")
        lines.append("}")
        return "\n".join(lines)

    def render_manifest_class(self, js: str) -> list[str]:
        """One `ManifestClass` row: the identity plus every manifest member of the class."""
        info = self.info[js]
        path = next(path for path, name in self.classes.items() if name == js)
        attributes = []
        children = []
        lists = []
        # A package attribute whose local name a core attribute of the class also has (the qual
        # `Transition`'s `qual:id` and `qual:name` next to the core `id` and `name`) is written
        # prefixed, so a consumer that keys the attributes by name keeps both. The prefix is the
        # attribute's namespace, the written prefix — not its package, which a core attribute of
        # a package view carries without being namespaced.
        property_facts = {
            id(plan): self.member_fact(plan, path)
            for plan in self.plans[path]
            if plan.kind == "property"
        }
        core_names = {
            name for name, package, _namespace in property_facts.values() if package == "core"
        }
        for plan in self.plans[path]:
            if plan.kind == "property":
                name, package, namespace = property_facts[id(plan)]
                if namespace is not None and name in core_names:
                    name = f"{namespace}:{name}"
                value = plan.detail["value"]
                if value in ENUM_VALUE_TYPES:
                    _module, manifest_name = ENUM_VALUE_TYPES[value]
                    values = self.enum_spelling(value)
                    type_ = f"ManifestType::Enum({rust_str(manifest_name)}, &[{', '.join(rust_str(v) for v in values)}])"
                else:
                    type_ = f"ManifestType::Plain({rust_str(manifest_type_of(value))})"
                namespace_literal = (
                    f"Some({rust_str(namespace)})" if namespace is not None else "None"
                )
                attributes.append(
                    "    ManifestAttribute { "
                    f"name: {rust_str(name)}, js: {rust_str(camel(plan.item.path.rpartition('::')[2]))}, "
                    f"type_: {type_}, required: {str(plan.detail['required']).lower()}, "
                    f"package: {rust_str(package)}, namespace: {namespace_literal} }},"
                )
            elif plan.kind == "child":
                name, package, _namespace = self.member_fact(plan, path)
                inner = plan.detail["inner"]
                children.append(
                    "    ManifestChild { "
                    f"name: {rust_str(name)}, class: {rust_str(inner)}, "
                    f"package: {rust_str(package)}, required: {str(plan.detail['required']).lower()} }},"
                )
            elif plan.kind == "list":
                name, package, _namespace = self.member_fact(plan, path)
                js_name = camel(plan.item.path.rpartition("::")[2])
                # The workbench addresses a list by its content name: `listOfReactants` is
                # `reactants` (workbench spec, section 5.5); an accessor without the `listOf`
                # prefix keeps its own name.
                short = js_name[len("listOf") :] if js_name.startswith("listOf") else js_name
                short = short[:1].lower() + short[1:] if short else short
                lists.append(
                    "    ManifestList { "
                    f"name: {rust_str(name)}, js: {rust_str(short)}, item_class: {rust_str(plan.detail['item'])}, "
                    f"package: {rust_str(package)}, required: {str(plan.detail['required']).lower()} }},"
                )
        names = [re.search(r'name: "([^"]*)"', row).group(1) for row in attributes]
        if len(names) != len(set(names)):
            raise UnknownMember(path, f"two manifest attributes of `{js}` share a name: {sorted(names)}")
        namespaces = namespace_plan_of(info)
        xsi_literal = (
            "None" if info.decl.xsi_type is None else f"Some({rust_str(info.decl.xsi_type)})"
        )
        lines = [
            "    ManifestClass {",
            f"        class: {rust_str(js)},",
            f"        package: {rust_str(info.package)},",
            "        element: ManifestElement {",
            f"            name: {rust_str(info.decl.name)},",
            f"            names: &[{', '.join(rust_str(name) for name in info.decl.names)}],",
            f"            namespaces: {namespaces},",
            f"            xsi_type: {xsi_literal},",
            "        },",
        ]
        for kind, rows in (
            ("attributes", attributes),
            ("children", children),
            ("lists", lists),
        ):
            if rows:
                lines.append(f"        {kind}: &[")
                lines.extend(rows)
                lines.append("        ],")
            else:
                lines.append(f"        {kind}: &[],")
        lines.append("    },")
        return lines

    def render_mod(self, stems: list[str]) -> str:
        lines = [GENERATED_HEADER.format(what="The generated wrapper modules of the layer.")]
        lines.append("")
        for stem in sorted(stems) + ["dispatch", "manifest"]:
            module = gw.rust_module(stem)
            lines.append(f"pub mod {module};")
        lines.append("mod inherited;")
        return "\n".join(lines)


#: The manifest type name of a scalar value type: the name the workbench spec section 5.5 uses
#: (`f64` crosses as a JS number, so the manifest calls it `double`).
MANIFEST_PLAIN_TYPES = {
    "String": "String",
    "bool": "bool",
    "f64": "double",
    "u32": "u32",
    "SId": "SId",
    "MetaId": "MetaId",
    "SboTerm": "SboTerm",
}


def manifest_type_of(value: str) -> str:
    """The manifest type name of a scalar value type."""
    if value not in MANIFEST_PLAIN_TYPES:
        raise SystemExit(
            f"the value type `{value}` has no manifest type name; teach `MANIFEST_PLAIN_TYPES` "
            "or `ENUM_VALUE_TYPES`"
        )
    return MANIFEST_PLAIN_TYPES[value]


def published_package_prefixes(src_root: str) -> set[str]:
    """The package prefixes `package_urls_of` answers for: the blocks of the URL table in
    `src/constants/namespaces.rs` (`FBC_NAMESPACE_URLS = "fbc" { .. }`)."""
    text = read_text(os.path.join(src_root, "constants", "namespaces.rs"))
    return set(re.findall(r'^\s+[A-Z_]+ = "([a-z]+)" \{', text, re.M))


def unpublished_manifest_packages(generator: "WasmGenerator", prefixes: set[str]) -> list[str]:
    """The packages a manifest class names whose URLs the library does not publish.

    The manifest resolves a package identity with `package_urls_of(prefix)` at run time, and a
    prefix the library does not know would answer an empty `namespaces` array: a class the
    workbench can never match to an element. The generator fails on it instead.
    """
    return sorted(
        {
            info.namespace_package
            for info in generator.info.values()
            if info.namespace_constant not in {"NS_SBML_CORE", "NS_MATHML"}
            and info.namespace_package not in prefixes
        }
    )


def namespace_plan_of(info: ClassInfo) -> str:
    """The `ManifestNamespaces` expression of one class's element namespace."""
    if info.namespace_constant == "NS_SBML_CORE":
        return "ManifestNamespaces::Core"
    if info.namespace_constant == "NS_MATHML":
        return "ManifestNamespaces::Fixed(biodivine_lib_sbml::URL_MATHML)"
    package = info.namespace_package
    return f"ManifestNamespaces::Package({rust_str(package)})"


#: The Rust paths of the value types that are not built-ins, as the generated code names them
#: (the same paths `src/values.rs` implements `WasmValue` for).
VALUE_TYPE_PATHS = {
    "SId": "biodivine_lib_sbml::core::SId",
    "MetaId": "biodivine_lib_sbml::core::MetaId",
    "SboTerm": "biodivine_lib_sbml::core::SboTerm",
    "BaseUnit": "biodivine_lib_sbml::core::BaseUnit",
    "CnType": "biodivine_lib_sbml::math::CnType",
    "FbcType": "biodivine_lib_sbml::constraint::FbcType",
    "GroupKind": "biodivine_lib_sbml::groups::GroupKind",
    "Role": "biodivine_lib_sbml::layout::Role",
    "XsiType": "biodivine_lib_sbml::layout::XsiType",
    "Relation": "biodivine_lib_sbml::multi::Relation",
    "RepresentationType": "biodivine_lib_sbml::multi::RepresentationType",
    "BindingStatus": "biodivine_lib_sbml::multi::BindingStatus",
    "Sign": "biodivine_lib_sbml::qual::Sign",
    "TransitionInputEffect": "biodivine_lib_sbml::qual::TransitionInputEffect",
    "TransitionOutputEffect": "biodivine_lib_sbml::qual::TransitionOutputEffect",
}


def value_type_path(value: str) -> str:
    """The Rust path the generated code writes a value type as."""
    return VALUE_TYPE_PATHS.get(value, value)


def collect_and_classify() -> list[ps.Item]:
    """The inventory, classified exactly the way the Python gates classify it."""
    gw.ensure_public_docs(ps.DEFAULT_DOC)
    items = ps.collect(ps.DEFAULT_DOC, ps.DEFAULT_SRC)
    ps.classify(items)
    for path, (status, python, reason) in ps.EXCEPTIONS.items():
        for item in items:
            if item.path == path:
                item.status, item.python, item.reason, item.rule = status, python, reason, "exception"
                break
    unmatched = [item.path for item in items if not item.status]
    if unmatched:
        print("items matched no rule:", file=sys.stderr)
        for path in unmatched:
            print(f"  {path}", file=sys.stderr)
        raise SystemExit(1)
    return items


def emit_bindings(generator: WasmGenerator, items: list[ps.Item]) -> str:
    """The `BINDINGS.md` of the layer: the contract, the deferral table, the counts."""
    wrappers = len(generator.classes)
    lists = sum(len(entries) for entries in generator.lists.values())
    deferred_by_task: dict[str, list[tuple[str, str]]] = {}
    for path, reason, task in generator.deferred:
        deferred_by_task.setdefault(task, []).append((path, reason))
    lines = [
        "# Bindings contract",
        "",
        "The contract of the `wasm-bindgen` layer (`biodivine-lib-sbml-wasm-sys`): what the layer",
        "exposes, how a value crosses the boundary, and what is deliberately deferred. The file",
        "is generated from rustdoc's own output by `scripts/gen_wasm_wrappers.py`, which imports",
        "the Python layer's `public_surface.py`: the classification of every public item is the",
        "Python layer's, and an item no rule matches fails the run there and here alike.",
        "",
        "The per-item table is printed on demand with",
        "",
        "    python3 biodivine-lib-sbml-py-sys/scripts/public_surface.py --report",
        "",
        "and the members this generator cannot express yet are listed by",
        "",
        "    python3 biodivine-lib-sbml-wasm-sys/scripts/gen_wasm_wrappers.py --report",
        "",
        "## The rules",
        "",
        "1. **Thin mirror.** One JS class per `#[sbml_object]` wrapper type of the library, from",
        "   the same inventory the Python wrappers are generated from. Names are `camelCase`",
        "   through `js_name`.",
        "2. **Flattened views.** A property becomes `getFoo()` / `setFoo(value)` / `clearFoo()`;",
        "   an absent property reads as `undefined`, and setting `undefined` or `null` clears it",
        "   (a required property refuses to be cleared). A child becomes `getFoo()` (the child",
        "   class or `null`), `createFoo()` (get-or-create, where the Rust view has it) and",
        "   `clearFoo()`. A list becomes a `FooList` class with `length()`, `get(i)`, `insert(i,",
        "   v)`, `remove(i)`, `push(v)`, `pop()` and `items()`. JS property syntax is not",
        "   expressible through `wasm-bindgen`, so getter and setter are method pairs.",
        "3. **No panics cross the boundary.** The `_checked` semantics are exposed under the plain",
        "   names. A malformed value makes the getter throw a `SbmlValueError` — a real `Error`",
        "   subclass defined by a static `inline_js` snippet and re-exported from the package, so",
        "   `instanceof SbmlValueError` works as well as the `name` marker — carrying `attribute`",
        "   (the attribute name) and `raw` (the unparsed text). `XmlElement.attribute(name)`",
        "   returns the unparsed string, so the UI can show and repair broken values; a use after",
        "   `free()` throws the sibling subclass `SbmlFreedError`.",
        "4. **Enumerations as strings**, exactly as the document spells them; the manifest lists",
        "   the allowed values of every enumeration, read from the library's own `Display`",
        "   implementations and `strum` attributes (task A2).",
        "5. **Value types.** `SId`, `MetaId` and `SboTerm` cross as strings and are validated on",
        "   the way in; an invalid value throws, with a message that explains the syntax. Numbers",
        "   cross as JS `number` (a numeric string is accepted too), booleans as `boolean`.",
        "6. **Memory.** Rely on `wasm-bindgen`'s weak-ref finalisation (`--weak-refs`); every class has",
        "   the `free()` that `wasm-bindgen` generates, which releases the object. A use after `free()`",
        "   does not trap: `wasm-bindgen` throws an `Error` (\"Attempt to use a moved value\"). The Rust",
        "   side keeps an inherent `free()` that empties the handle, after which every method fails with",
        "   an `SbmlFreedError` (the `Error` subclass of rule 3, carrying `class`); it is not exported,",
        "   because a second `free` would shadow the releasing one.",
        "",
        "## The hand-written special classes",
        "",
        "The classes of workbench spec section 5.3 and 5.4 are hand-written, not generated:",
        "`SbmlDocument` (`src/document.rs`), `SbmlIssue` / `RuleInfo` / `rules()`",
        "(`src/validation.rs`), the generic `XmlElement` (`src/element.rs`), the `MathNode`",
        "tree (`src/math.rs`) and the references bridge of `SbmlDocument`",
        "(`src/references.rs`, task A4). The list classes are generated from one macro",
        "(`src/list.rs`).",
        "",
        "`SbmlDocument.level()` / `version()` throw when the attribute is missing or malformed;",
        "`levelChecked()` / `versionChecked()` are their nullable forms (the Rust `get_checked()`",
        "reading: `null` when missing, a throw when present but not a number), and",
        "`activatePackage(name)` declares one of the typed packages by its identifier (`qual`,",
        "`fbc`, ...) through the library's `activate_package`. `XmlElement.attributeByLocalName`",
        "reads an attribute by local name alone (the Rust `get_attribute`), so `qual:id` and",
        "`rdf:about` need no namespace URI.",
        "",
        "## The infix bridge (task A3)",
        "",
        "`MathNode.toInfix()` and `MathNode.parseInfix(document, text)` are the text half of the",
        "formula contract (workbench spec sections 5.3 and 6.1). They call the library's",
        "`math::infix` printer and parser directly — the faithful path for the `sep` position of a",
        "two-token number and the `sbml:units` value — and add no behaviour of their own.",
        "",
        "`toInfix()` answers the plain object:",
        "",
        "```jsonc",
        "{",
        "  \"text\": \"k1 * S1 + 2\",   // the formula text; an offending subtree appears as `marker`",
        "  \"losslesslyEditable\": true, // the printer's verdict: parsing `text` back rebuilds an equal tree",
        "  \"marker\": \"«unsupported»\", // the constant the text uses at offending subtrees (repeated here",
        "                            //   so a consumer detects it without a second source)",
        "  \"offenders\": [           // the subtrees the loss lives in; empty exactly when the verdict holds",
        "    { \"xml\": \"<semantics>…</semantics>\", \"opaque\": true }",
        "    // `xml` is the subtree's raw XML — the UI needs no further parsing to offer the",
        "    // raw-XML view; `opaque` says whether the printer replaced it with the marker",
        "    // (`false` for a construct that prints verbatim but re-scans differently, such as",
        "    // a `ci` carrying attributes the text form drops).",
        "  ]",
        "}",
        "```",
        "",
        "The attribution follows the printer: a subtree whose own print is exactly the marker lost",
        "at its own shape and is reported with `opaque: true`; a loss below (a flagged `ci`, a",
        "distribution `csymbol` inside an otherwise printable call) is reported at the losing",
        "children, skipping the structural children (an `apply`'s operator element and friends),",
        "which have no text form of their own.",
        "",
        "`parseInfix(document, text)` answers the new `MathNode` (detached, like every node the",
        "construction helpers build; attaching it is the caller's step). A syntax error fails the",
        "call with the layer's structured error: an `Error` whose `name` is `SbmlValueError`, whose",
        "`raw` is the refused text, and whose `errors` field is the array of",
        "`{ start, end, message }` objects the formula editor underlines with (start inclusive,",
        "`end` exclusive). Unknown identifiers are **not** errors: the parser builds a `ci` for",
        "every identifier the grammar permits, and the validation layer reports the ones the model",
        "does not declare.",
        "",
        "**The spans are UTF-16 code-unit offsets into `text`** — the offsets a JavaScript editor",
        "(CodeMirror) underlines with. The library's parser reports UTF-8 byte spans; the bridge",
        "converts at the boundary, once, so no consumer ever sees a byte offset: a span is widened",
        "to whole characters (which the parser always produces) and each boundary is counted in",
        "UTF-16 code units. On ASCII input the two units coincide; on any non-ASCII input they",
        "diverge, and the exposed ones are the JavaScript ones (`tests/infix.rs` proves it by",
        "slicing a JS string with the exposed offsets).",
        "",
        "**Structural equality** — what the round-trip tests (`tests/infix.rs`, over every",
        "`<math>` of every `test-inputs/` fixture, against the library's pinned census of 235",
        "formulas: 226 lossless, 9 flagged) compare `parse(print(m))` against `m` is the JS-side",
        "reading of the library's documented normalisation, through the `MathNode` accessors:",
        "two trees are equal when, recursively, their element names agree; a `ci` when its",
        "identifier text (whitespace normalised) and attribute set do; a `cn` when its payload",
        "text (normalised), its `<sep>` count, its `type` (for a two-token number only — a",
        "one-token number's type normalises away), its `sbml:units` and its child-element count",
        "do; a `csymbol` when its `definitionURL` does (the name text and `encoding` normalise",
        "away); and every other kind when it has the same number of typed children and they",
        "pairwise agree. The lossless category contains no untyped child — the printer flags",
        "those — so typed children are the whole story. The 9 flagged formulas are asserted",
        "through the verdict and the offender data, never through equality.",
        "",
        "The `sbml:units` value of a `cn` reads at the node through `MathNode.cnUnits()` (matched",
        "by local name, as the validation rules read it; `null` for any other node), and the",
        "generated `Cn` class carries the read/write `units` member (`getUnits` / `setUnits` /",
        "`clearUnits`; the write produces the prefixed `sbml:units` spelling, which is what the",
        "specification requires).",
        "",
        "## Setting formulas, notes and annotations",
        "",
        "Every formula site writes its formula back: `setMath(node)` replaces the `math` child",
        "with a new formula holding the `MathNode`, and `setMathInfix(text)` replaces it with",
        "the formula the infix text denotes (the same structured failure as `parseInfix` on a",
        "syntax error, and the previous formula stays when the text does not parse).",
        "`Math.fromInfix(document, text)` builds the detached `<math>` element itself. Every",
        "`SBase` class writes its free-form children from source text:",
        "`setNotesFromXhtml(source)` (the content of a `<notes>` element; unprefixed element",
        "names are read in the XHTML namespace) and `setAnnotationFromXml(source)` (a complete",
        "`<annotation>` document). The namespace handling lives in the Rust crate, so the",
        "written document round-trips: a notes fragment's `<p>` is written with the XHTML",
        "declaration on the `<p>`, never as a default declaration on `<notes>`, and an",
        "annotation subtree's namespaces are declared where they are first used. A malformed",
        "source throws an `SbmlValueError` and leaves the document unchanged.",
        "",
        "## The references bridge (task A4)",
        "",
        "`SbmlDocument.referencesTo(sid)`, `referencesToMetaid(metaid)`, `renameSid(old, new)`",
        "and `renameMetaid(old, new)` are the workbench's window on the library's `references`",
        "module (spec section 6.2). They call `references_to` / `references_to_metaid` /",
        "`rename_sid` / `rename_metaid` directly and answer plain JavaScript objects — the layer",
        "ships no wasm objects to the UI (spec section 4.4), and an exported class does not",
        "implement `JsCast`, so a class instance could not ride inside a plain object anyway.",
        "",
        "The identifier checks of the library's `references::identifiers` module sit beside",
        "them: the module-level syntax predicates `isSid`, `isUnitSid`, `isXmlId`, `isSboTerm`",
        "and `isKnownSboTerm` (plain functions over strings, no document needed), and the",
        "`SbmlDocument` free checks `isSidFree`, `isUnitSidFree` and `isMetaidFree` with the",
        "suggestions `suggestFreeSid` and `suggestFreeUnitSid`. The `SId` and unit checks and",
        "suggestions each have an `*In` scoped variant for a model definition; `isMetaidFree`",
        "has none, because a `metaid` is document-wide (as with `renameMetaid`). The free",
        "checks keep the `SId`, unit and `metaid` spaces apart the way the rename does (a unit",
        "definition, a local parameter or a",
        "`comp` port does not make an `SId` taken; a predefined unit name is taken as a unit",
        "identifier without a declaration), and a syntactically invalid value is never free.",
        "",
        "The `SId` pair works in the document's `<model>`. A `<comp:modelDefinition>` is a model",
        "of its own, with its own `SId` namespace, so `referencesToIn(scope, sid)`,",
        "`renameSidIn(scope, old, new)`, `isSidFreeIn(scope, sid)` and",
        "`suggestFreeSidIn(scope, base)` take the model or model-definition element to work",
        "in; the `comp` chain references are listed wherever they sit, and a `metaid` is",
        "document-wide. A `ci` that a local parameter or a `lambda`'s bound variable shadows is",
        "not a site, and a rename one of them would capture is refused (`alreadyTaken`).",
        "",
        "A **reference site** (`referencesTo`, `referencesToMetaid`):",
        "",
        "```jsonc",
        "{",
        "  \"kind\": \"attribute\",        // or \"mathIdentifier\": the text of a MathML <ci> element",
        "  \"class\": \"speciesReference\",  // the local tag name of the carrying element",
        "  \"classNamespace\": \"…\",        // the namespace URL of the carrying element",
        "  \"attribute\": \"species\",      // the attribute's local name, or null for a <ci> text site",
        "  \"attributeNamespace\": null,   // the attribute's namespace URL, or null",
        "  \"refKind\": \"SId\",           // \"SId\" | \"UnitSId\" | \"MetaId\"; null for a <ci> text site",
        "  \"path\": \"sbml/model[0]/…\",  // the structural path (spec section 4.4)",
        "  \"nodeId\": \"…\",             // the live node id (the handle's fast half)",
        "  \"value\": \"species_7\"        // the value as the document writes it",
        "}",
        "```",
        "",
        "A **rename site** (`renameSid`, `renameMetaid`) carries what the rename did instead:",
        "",
        "```jsonc",
        "{",
        "  \"kind\": \"declaration\",      // or \"attribute\" | \"mathIdentifier\"",
        "  \"class\": \"parameter\", \"classNamespace\": \"…\", \"attribute\": \"id\",",
        "  \"attributeNamespace\": null,  // the attribute's namespace URL, or null",
        "  \"path\": \"…\", \"nodeId\": \"…\",",
        "  \"old\": \"p80\", \"new\": \"zzP80\",",
        "  \"rewritten\": true            // false: the comp chain reference the v1 rename lists",
        "                                   // but does not write (its value resolves in a",
        "                                   // submodel's namespace)",
        "}",
        "```",
        "",
        "The rename sites carry no `refKind` (the library's `RenameSite` reports the",
        "attribute's local name and namespace, but not the identifier space of the",
        "reference), and the reference sites no `old`/`new`/`rewritten`. A site",
        "with `rewritten: false` keeps `new` equal to `old`: it reports the value the site holds",
        "after the rename, which for a listed-but-not-rewritten site is the old one.",
        "",
        "A **refused rename** throws the layer's structured error: an `Error` whose `name` is",
        "`SbmlValueError` and whose `rename` field is `{ kind, value, message }`, `kind` one of",
        "\"invalidNewId\", \"alreadyTaken\" or \"unknown\" — the rename dialog distinguishes the",
        "three refusal states from the marker alone, without parsing the message (`message` is",
        "the identifier type's syntax message, present for \"invalidNewId\" only). A refusal",
        "writes nothing: the library checks before it writes.",
        "",
        "A document without a `<model>` element has no references: the scans answer an empty",
        "array and a rename refuses. Cost: both families walk the model's subtree (and the",
        "`comp` model-definitions subtree) once per call — under a millisecond on the 320 KB",
        "cholesterol fixture; the workbench calls them on user action, never per keystroke.",
        "",
        "## The manifest and the dispatch table (task A2)",
        "",
        "`sbmlManifest()` (generated `src/generated/manifest.rs`) returns an array with one",
        "object per generated class, in the schema of workbench spec section 5.5, carrying the",
        "closed MathML sets as named properties `mathOperators` and `mathConstants` (the same",
        "lists the standalone `mathOperatorNames()` / `mathConstantNames()` exports return):",
        "",
        "```jsonc",
        "{",
        "  \"class\": \"Species\",          // the JavaScript class name",
        "  \"package\": \"core\",          // the package of origin (see below)",
        "  \"element\": {",
        "    \"name\": \"species\",         // the primary local name",
        "    \"names\": [\"species\"],      // every local name the class recognizes",
        "    \"namespaces\": [\"…\"],       // every level/version namespace the library reads",
        "    \"xsiType\": null            // the `xsi:type` the class is told apart by, when there is one",
        "  },",
        "  \"attributes\": [",
        "    { \"name\": \"compartment\", \"js\": \"compartment\", \"type\": \"SIdRef\", \"required\": true,",
        "      \"package\": \"core\", \"namespace\": null, \"refKind\": \"SId\",",
        "      \"refTargets\": [\"Compartment\"], \"refTargetPackage\": \"\" }  // a reference attribute",
        "                                    // (task A4): the table row's targets, resolved to",
        "                                    // manifest class names; written unprefixed",
        "    { \"name\": \"speciesType\", \"js\": \"speciesType\", \"type\": \"SIdRef\", \"required\": false,",
        "      \"package\": \"multi\", \"namespace\": \"multi\", \"refKind\": \"SId\",",
        "      \"refTargets\": [\"SpeciesType\"], \"refTargetPackage\": \"multi\" }  // the origin: this",
        "                                    // attribute comes from the multi package, and is",
        "                                    // written `multi:speciesType`",
        "    { \"name\": \"initialAmount\", \"js\": \"initialAmount\", \"type\": \"double\", \"required\": false,",
        "      \"package\": \"core\", \"namespace\": null }  // a plain value: no refKind, no refTargets",
        "    // an enumeration: { \"type\": { \"type\": \"enum\", \"name\": \"Sign\", \"values\": [\"…\"] } }",
        "  ],",
        "  \"children\": [ { \"name\": \"kineticLaw\", \"class\": \"KineticLaw\", \"package\": \"core\",",
        "                   \"required\": false } ],",
        "  \"lists\":    [ { \"name\": \"listOfReactants\", \"js\": \"reactants\",",
        "                  \"itemClass\": \"SpeciesReference\", \"package\": \"core\", \"required\": false } ]",
        "}",
        "```",
        "",
        "The conventions the workbench manifest consumers must honour:",
        "",
        "* **An attribute's `name` is unique within its class**: it is the local name, except",
        "  for a package attribute whose local name a core attribute of the same class also",
        "  has, which is written `prefix:local` (the qual `Transition` lists `id` and `name`",
        "  from core and `qual:id` and `qual:name` from qual). The generator fails a run that",
        "  would emit two attributes of one name.",
        "* **Per-member `package` is the origin**, read from the `NS_*` constant the accessor body",
        "  writes; a member no package extends carries the package of its declaring context (a",
        "  core-trait member is `core`, an inherent member of a package class is that package). The",
        "  MathML namespace is not an origin of its own: a `math` child a package introduces (the",
        "  required one of a qual `functionTerm`) carries that package. The",
        "  py-sys manifest merges every package's attributes into one class; this one keeps the",
        "  origin, which is what lets the UI show package attributes only when the document",
        "  declares that package. The package names are the SBML package identifiers (`core`,",
        "  `qual`, `fbc`, `comp`, `groups`, `layout`, `multi`, `req`, `distrib`, `arrays`, `dyn`)",
        "  plus `mathml` for the MathML element layer — `mathml` is not an SBML package, so a",
        "  consumer gates only the SBML names on package declarations and shows `mathml` members",
        "  unconditionally.",
        "* **An attribute's `namespace` is the prefix it is written with**, read from the same",
        "  `NS_*` constant as its `package` — but stated, not derived from it. It is the package",
        "  prefix for a package attribute (`\"multi\"` for `speciesType`, written",
        "  `multi:speciesType` even when `name` is the bare local name), and `null` for an",
        "  attribute written unprefixed, in no namespace: every core attribute (including a core",
        "  attribute of a package view, whose `package` is the view's module) and every MathML",
        "  attribute. The one attribute whose namespace is neither its package nor `null` is the",
        "  MathML `cn`'s `units`: package `mathml`, namespace `\"sbml\"`, written `sbml:units` in",
        "  the SBML core namespace. `xsi:type` states `\"xsi\"` (its name already carries the",
        "  prefix). To write an attribute, take the local name (the part of `name` after the `:`",
        "  when `name` is prefixed) and prefix it with `namespace` when that is not `null`.",
        "* **Reference attributes are marked from the library's reference table** (task A4). An",
        "  attribute whose (element tag, attribute name) pair is a row of the library's",
        "  `references` table (spec section 6.2) carries a `refKind` — `\"SId\"`, `\"UnitSId\"` or",
        "  `\"MetaId\"`, the identifier space the value lives in — and the `SId`-typed rows whose",
        "  kind is not `MetaId` are typed `\"SIdRef\"` (spec section 5.5's distinction between a",
        "  reference `SId` and a value one). The two schema decisions the table forces:",
        "  **a `UnitSId` row whose accessor is `SId`-typed IS `SIdRef`-typed** — the table says",
        "  the value is a reference, and `refKind` keeps the identifier space, so a consumer",
        "  knows the candidates come from the unit definitions and the predefined units rather",
        "  than from the objects; and **a row whose `targets` are `None` (the value may name any",
        "  object) adds no `refTargets`** — the wildcard is the absence of the field, consistent",
        "  with the absent-not-null convention of this file; `refKind` alone marks such a",
        "  reference. A `MetaId` row keeps its `MetaId` type and a `String`-typed row (the",
        "  `distrib` units, the MathML `sbml:units`) keeps its `String`: the type describes the",
        "  accessor, and `refKind` marks the reference either way.",
        "* **`refTargets` are manifest class names**, resolved at run time from the table's target",
        "  tags: among the classes whose identity recognizes the tag in the row's `targetPackage",
        "  ` (reported as `refTargetPackage`, `\"\"` for the core namespace), the resolution prefers",
        "  the class whose name is the tag capitalised — which tells `Species` from `FbcSpecies`",
        "  when the target is the core class — and answers the tag itself when no class matches.",
        "  The lookup is `biodivine_lib_sbml::references::find_entry` **at run time**: the table",
        "  is the single source, so a table change moves the manifest without a regeneration.",
        "* **`element.namespaces`** is resolved from the library's own tables: the core identity",
        "  spans every published SBML root namespace (`SBML_ROOT_NAMESPACES`), a package identity",
        "  spans every published version URL of that package (`package_urls_of`), MathML is the",
        "  one MathML URL.",
        "* **Math fields are not manifest members.** The `math`/`math_node` accessors return the",
        "  `MathNode` tree, which the workbench fetches through its `math(handle, field)` protocol",
        "  request; the manifest describes the attributes, children and lists only.",
        "* **List `js` names** are the accessor stem, not a name derived from the XML: they drop",
        "  the `listOf` prefix (`listOfReactants` is `reactants`), and the binding methods of a",
        "  list member are `get{Camel(name)}List()` and friends from that stem —",
        "  `listOfQualitativeSpecies` has the stem `qualSpecies`, so the method is",
        "  `getQualSpeciesList()`, not `getQualitativeSpeciesList()`.",
        "* **The MathML sets ride on the array**: `mathOperators` and `mathConstants` are named",
        "  properties of the returned array (its `length` and iteration still see only the class",
        "  objects), read from the library's `MathOperator::ALL` / `MathConstant::ALL` at run",
        "  time, so a table change moves them without a regeneration.",
        "",
        "The dispatch table (generated `src/generated/dispatch.rs`) answers the typed class of a",
        "generic element: `XmlElement.typed()` returns the instance, or `undefined` when the",
        "element is not a typed object (a render-package element, a `<listOf*>` container, a",
        "fabricated tag) — those stay with the generic `XmlElement` wrapper. The order is the",
        "library's own `SbmlObject::matches_element` applied most-specific-first (a subtype always",
        "precedes its supertypes; `xsi:type` discrimination falls out of the same order), derived",
        "from the crate's `impl XmlSubtype<Super> for Sub` and `#[sbml_object(..)]` declarations.",
        "Every generated class also carries its identity surface as static and instance methods:",
        "`elementName()`, `elementNamespace()`, `xsiType()`, `elementNames()`,",
        "`matchesElement(element)`, `isElement()`, `tryFromElement(element)`, and the subtype",
        "casts `expectedTagName()`, `tryCastFromSuper(super)`, `castFromSuper(super)`,",
        "`upcast()`.",
        "",
        "## What is deferred",
        "",
        "A bound member of a wrapper class that this generator does not express yet belongs to one",
        "of these families, each with the task that picks it up. A member that belongs to no",
        "family and has no shape in the generator fails the run: the deferral list is a decision",
        "with a reason, not a silent gap.",
        "",
        "| task | members | what arrives |",
        "| --- | --- | --- |",
    ]
    task_notes = {
        "C4": "the editing work: constructors, create/delete, the document handle",
        "none": "no task planned; the member is recorded here so the gap is visible",
    }
    for task in sorted(deferred_by_task):
        members = deferred_by_task[task]
        # Every distinct reason of the family, sorted: the first member's reason alone would make
        # the row depend on the order of the inventory, so an unrelated new public item could
        # silently swap the reason the row prints.
        reasons = " ".join(sorted({reason for _, reason in members}))
        lines.append(
            f"| **{task}** | {len(members)} | {task_notes[task]}. {reasons} |"
        )
    lines += [
        "",
        "## Inventory",
        "",
        f"The inventory is the public surface as rustdoc describes it, classified by the Python",
        f"layer's rules: **{len(items)} items**, of which **{sum(1 for it in items if it.status == 'bound')} are bound**.",
        f"The generated layer covers the **{wrappers}** wrapper types with **{generator.expressed}**",
        f"member groups and **{lists}** list classes; **{len(generator.deferred)}** bound members of",
        "wrapper classes are deferred with the reasons above. Members of the hand-written special",
        "classes (`Sbml`, `SbmlIssue`, `RuleSet`, `MathNode`, ...) are bound by the Python rules",
        "and are covered by the hand-written classes named above, not by the generator.",
        "",
    ]
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument(
        "--check", action="store_true", help="fail when the generated files are stale"
    )
    parser.add_argument(
        "--report", action="store_true", help="print what would be generated and what is deferred"
    )
    args = parser.parse_args()

    items = collect_and_classify()
    generator = WasmGenerator(items)

    if generator.unknown:
        print(f"members with no shape and no deferral: {len(generator.unknown)}", file=sys.stderr)
        for path, reason in generator.unknown:
            print(f"  !! {path}: {reason}", file=sys.stderr)
        print(
            "teach `gen_wasm_wrappers.py` the shape, move the member into the deferral table "
            "with a reason, or classify it in the Python manifest (`--report` lists them without "
            "failing).",
            file=sys.stderr,
        )
        return 1

    prefixes = published_package_prefixes(ps.DEFAULT_SRC)
    unpublished = unpublished_manifest_packages(generator, prefixes)
    if not prefixes or unpublished:
        what = (
            ", ".join(unpublished)
            if unpublished
            else "none: the URL table of src/constants/namespaces.rs could not be read"
        )
        print(
            "the manifest names packages whose namespace URLs the library does not publish "
            f"(`package_urls_of` would answer nothing for them): {what}",
            file=sys.stderr,
        )
        return 1

    stems = sorted({generator.file_stem(path) for path in generator.classes})
    files = {f"{stem}.rs": generator.render_file(stem) for stem in stems}
    # After the class files: rendering them registers the inherited members.
    files["inherited.rs"] = generator.render_inherited()
    files["mod.rs"] = generator.render_mod(stems)
    files["dispatch.rs"] = generator.render_dispatch()
    files["manifest.rs"] = generator.render_manifest()
    bindings = emit_bindings(generator, items)

    if args.report:
        print(f"wrapper classes: {len(generator.classes)}")
        print(f"generated member groups: {generator.expressed}")
        print(f"list classes: {sum(len(entries) for entries in generator.lists.values())}")
        print(f"deferred members: {len(generator.deferred)}")
        by_task: dict[str, int] = {}
        for _path, _reason, task in generator.deferred:
            by_task[task] = by_task.get(task, 0) + 1
        for task, count in sorted(by_task.items()):
            print(f"  {task}: {count}")
        # The individual members, the way `--report` of the Python generator lists what it cannot
        # express: one row per deferred member, with the family reason and the task that picks it
        # up. A reviewer reads this list; a bound member missing from it *and* from the shapes
        # fails the run instead.
        print("\ndeferral table (member, task, reason):")
        for path, reason, task in sorted(generator.deferred):
            print(f"  {path} [{task}]: {reason}")
        return 0

    stale: list[str] = []
    for name, content in sorted(files.items()):
        content = gw.format_rust(name, content)
        target = os.path.join(OUT_DIR, name)
        current = None
        if os.path.isfile(target):
            with open(target, encoding="utf-8") as handle:
                current = handle.read()
        if current != content:
            stale.append(name)
            if not args.check:
                os.makedirs(OUT_DIR, exist_ok=True)
                with open(target, "w", encoding="utf-8") as handle:
                    handle.write(content)
    # `BINDINGS.md` is generated too, and `--check` keeps it in step with the generator.
    if os.path.isfile(BINDINGS_OUT):
        with open(BINDINGS_OUT, encoding="utf-8") as handle:
            current = handle.read()
        if current != bindings:
            stale.append("BINDINGS.md")
            if not args.check:
                with open(BINDINGS_OUT, "w", encoding="utf-8") as handle:
                    handle.write(bindings)
    else:
        stale.append("BINDINGS.md")
        if not args.check:
            with open(BINDINGS_OUT, "w", encoding="utf-8") as handle:
                handle.write(bindings)

    if args.check and stale:
        print(
            f"stale generated files: {', '.join(stale)}",
            file=sys.stderr,
        )
        return 1
    verb = "checked" if args.check else "wrote"
    print(f"{verb} {len(files) + 1} files: {len(generator.classes)} classes, "
          f"{generator.expressed} member groups, {len(generator.deferred)} deferred members")
    return 0


if __name__ == "__main__":
    sys.exit(main())