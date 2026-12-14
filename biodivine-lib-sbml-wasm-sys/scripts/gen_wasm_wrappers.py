#!/usr/bin/env python3
"""Generate the `wasm-bindgen` wrapper classes of `biodivine-lib-sbml-wasm-sys`.

The generator consumes the *same* inventory as the Python wrappers: it imports
`biodivine-lib-sbml-py-sys/scripts/public_surface.py` (and reuses its signature readers from
`gen_wrappers.py`), so a public item that matches no classification rule fails this run exactly
the way it fails the Python gates, and the two layers can never disagree about what the public
surface is. The Python layer's behaviour is untouched: this script only imports its scripts.

What is generated (workbench spec, task A1):

  * one `#[wasm_bindgen]` class per `#[sbml_object]` wrapper type of the library, with the
    flattened accessors of section 5.1: a property becomes `getFoo()` / `setFoo(value)` /
    `clearFoo()`; a child becomes `getFoo()` / `createFoo()` / `clearFoo()`; a list becomes a
    `FooList` class (the `sbml_wasm_list!` macro of `src/list.rs`);
  * the shared member implementations live in the hand-written `src/class_macro.rs`; this script
    emits one small method per member that calls a helper, so the failure model is written once;
  * `BINDINGS.md`: the contract of the layer — the rules, the deferral table of what task A1 does
    not express yet (and the task that will), and the inventory counts.

What is deliberately **not** generated yet, and why (the deferral table in the script): the
constructors and the identity surface arrive with the dispatch table (A2) and the editing work
(C4), the casts arrive with the dispatch table (A2), and the infix bridge with A3. A member the
generator cannot express is *not* silently skipped: it either has a shape here, or it belongs to a
deferral family with a written reason, or the run fails — the same contract as the Python
generator.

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

#: The members of a wrapper class whose rule is `sbase` but whose return is not a property or a
#: child view (`sbml_root`): deferred as one family.
SBML_ROOT_DEFERRAL = (
    "The container accessor: the document handle is `SbmlDocument`, and a per-class accessor "
    "adds nothing until the editing work (C4) needs it on every class.",
    "C4",
)

#: The math-returning members that are not the `MathNode` tree: the `SbmlUnits` property view
#: belongs to the formula work (task A3).
UNITS_DEFERRAL = (
    "The `units` property view of a `cn` element belongs to the formula editing work (task A3); "
    "the tree wrapper of task A1 exposes the node, not its unit attribute.",
    "A3",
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

GENERATED_HEADER = """//! {what}
//!
//! **Generated by `scripts/gen_wasm_wrappers.py`; do not edit by hand.** The generator reads the
//! same inventory of the library's public surface that the Python wrappers are generated from
//! (it imports `biodivine-lib-sbml-py-sys/scripts/public_surface.py`), so the two layers cannot
//! disagree about what the public surface is. A member the generator cannot express is reported
//! by `--report`, and the run fails until it is either given a shape there, moved into the
//! deferral table of the generator with a reason, or classified in the Python manifest.
//!
//! Every class owns its library handle in an `Option`: `free()` empties it, and every method of a
//! freed object throws an `SbmlFreedError` instead of trapping (workbench spec, section 5.1,
//! rule 6). The failure model itself is written once, in `src/class_macro.rs` and `src/error.rs`.
"""


def camel(name: str) -> str:
    """`initial_amount` -> `initialAmount`: the JavaScript spelling of an accessor name."""
    head, *rest = name.split("_")
    return head + "".join(word[:1].upper() + word[1:] for word in rest)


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


class MemberPlan:
    """One generated method group: what the generator will emit for one bound member."""

    def __init__(self, item: ps.Item, kind: str, detail: dict | None = None):
        self.item = item
        self.kind = kind  # property | child | list | math-node | math-nodes | element
        self.detail = detail or {}


def plan_member(item: ps.Item, class_names: set[str]) -> MemberPlan | tuple[bool, str]:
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
            return False, UNITS_DEFERRAL
        raise UnknownMember(item.path, f"cannot read the math return of `{signature}`")

    if rule in {"property", "child", "trait-accessor", "sbase"}:
        # A trait-provided math accessor (`Rule::math_node`) arrives under `trait-accessor`, not
        # under `math-accessor`; the return shapes are the same, so they are read here too.
        if re.search(r"->\s*Vec<MathNode>", signature):
            return MemberPlan(item, "math-nodes")
        if re.search(r"->\s*(Option<)?MathNode\b", signature):
            return MemberPlan(item, "math-node")
        if "SbmlUnits" in signature:
            return False, UNITS_DEFERRAL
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


class WasmGenerator:
    """Plans and renders the generated layer from the Python inventory."""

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
        self.generate()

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
                plan = plan_member(chosen, self.class_names)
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
        plans = self.plans[path]
        is_child_inner = js_name in self.child_inners
        is_list_item = js_name in self.list_item_names
        # The wrapping helpers are emitted only for the classes that need them: a typed child
        # getter wraps an element (`from_library`), a list class wraps its items (`from_rust`),
        # and a list `push`/`insert` reads an item's library handle (`inner_typed`). An unused
        # helper is a warning, and this repository is warning-free.
        if is_child_inner or is_list_item:
            lines.append("    /// Wraps a library handle.")
            lines.append(f"    pub(crate) fn from_rust(inner: {gw.rust_path(path)}) -> Self {{")
            lines.append("        Self { inner: Some(inner) }")
            lines.append("    }")
            lines.append("")
        if is_child_inner:
            lines.append("    /// Wraps a library element handle.")
            lines.append(
                f"    pub(crate) fn from_library(element: biodivine_lib_sbml::xml::XmlElement) -> Self {{"
            )
            lines.append(
                f"        Self::from_rust(<{gw.rust_path(path)} as From<biodivine_lib_sbml::xml::XmlElement>>::from(element))"
            )
            lines.append("    }")
            lines.append("")
        if is_list_item:
            lines.append("    /// The library handle, cloned, or the failure of a freed object.")
            lines.append(f"    pub(crate) fn inner_typed(&self) -> Result<{gw.rust_path(path)}, ValueFailure> {{")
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
        lines.append("}")
        lines.append("")
        lines.append("#[wasm_bindgen]")
        lines.append(f"impl {js_name} {{")
        lines.append("    /// Empties the handle. Every method of a freed object fails with the")
        lines.append("    /// `SbmlFreedError` instead of trapping (workbench spec, section 5.1, rule 6).")
        lines.append("    pub fn free(&mut self) {")
        lines.append("        self.inner = None;")
        lines.append("    }")
        for plan in self.plans[path]:
            lines.append("")
            lines.extend(self.render_member(plan, js_name))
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
        if plan.kind == "property":
            required = plan.detail["required"]
            setter = "prop_set_required" if required else "prop_set"
            lines = docs or [f"/// The `{name}` attribute."]
            lines += [
                f"#[wasm_bindgen(js_name = {js_get})]",
                f"pub fn get_{name}(&self) -> Result<wasm_bindgen::JsValue, ValueFailure> {{",
                f"    crate::class_macro::prop_get(&{self.call(item)})",
                "}",
                f"#[wasm_bindgen(js_name = {js_set})]",
                f"pub fn set_{name}(&self, value: &wasm_bindgen::JsValue) -> Result<(), ValueFailure> {{",
                f"    crate::class_macro::{setter}(&{self.call(item)}, value)",
                "}",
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
                    f"#[wasm_bindgen(js_name = create{js[0].upper() + js[1:]}List)]",
                    f"pub fn create_{name}_list(&self) -> Result<{list_js}, ValueFailure> {{",
                    f"    Ok({list_js}::from_rust(crate::class_macro::child_create_list(&{self.call(item)})))",
                    "}",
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
            lines += [
                f"#[wasm_bindgen(js_name = {js}s)]",
                f"pub fn {name}s(&self) -> Result<Vec<crate::math::MathNode>, ValueFailure> {{",
                f"    Ok({self.call(item)}",
                "        .into_iter()",
                "        .map(crate::math::MathNode::from_rust)",
                "        .collect())",
                "}",
            ]
            return lines
        raise UnknownMember(item.path, f"cannot render the plan kind `{plan.kind}`")

    def stem_of_class(self, js_name: str) -> str:
        """The generated file a class lives in, by its JavaScript name."""
        path = next(path for path, name in self.classes.items() if name == js_name)
        return self.file_stem(path)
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
                if plan.kind == "child":
                    inner = plan.detail["inner"]
                    if inner != "XmlElement" and self.stem_of_class(inner) != stem:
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

    def render_mod(self, stems: list[str]) -> str:
        lines = [GENERATED_HEADER.format(what="The generated wrapper modules of the layer.")]
        lines.append("")
        for stem in sorted(stems):
            module = gw.rust_module(stem)
            lines.append(f"pub mod {module};")
        return "\n".join(lines)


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
        "exposes, how a value crosses the boundary, and what task A1 deliberately defers. The file",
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
        "   names. A malformed value makes the getter throw an `Error` whose `name` is",
        "   `SbmlValueError`, carrying `attribute` (the attribute name) and `raw` (the unparsed",
        "   text). `XmlElement.attribute(name)` returns the unparsed string, so the UI can show",
        "   and repair broken values.",
        "4. **Enumerations as strings**, exactly as the document spells them; the manifest (task",
        "   A2) will list the allowed values.",
        "5. **Value types.** `SId`, `MetaId` and `SboTerm` cross as strings and are validated on",
        "   the way in; an invalid value throws, with a message that explains the syntax. Numbers",
        "   cross as JS `number` (a numeric string is accepted too), booleans as `boolean`.",
        "6. **Memory.** Rely on `wasm-bindgen`'s weak-ref finalisation (`--weak-refs`), and give",
        "   every class an explicit `free()`. A freed object does not trap: every method of a",
        "   freed object throws an `SbmlFreedError`.",
        "",
        "## The hand-written special classes",
        "",
        "The classes of workbench spec section 5.3 and 5.4 are hand-written, not generated:",
        "`SbmlDocument` (`src/document.rs`), `SbmlIssue` / `RuleInfo` / `rules()`",
        "(`src/validation.rs`), the generic `XmlElement` (`src/element.rs`) and the `MathNode`",
        "tree (`src/math.rs`). The list classes are generated from one macro (`src/list.rs`).",
        "",
        "## What task A1 defers",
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
        "A2": "the manifest and the dispatch table (`XmlElement.typed()`, `refTargets`)",
        "A3": "the infix formula bridge (`math::infix`, task B1)",
        "C4": "the editing work: constructors, create/delete, the document handle",
    }
    for task in sorted(deferred_by_task):
        members = deferred_by_task[task]
        reason = members[0][1]
        lines.append(
            f"| **{task}** | {len(members)} | {task_notes[task]}. {reason} |"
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

    stems = sorted({generator.file_stem(path) for path in generator.classes})
    files = {f"{stem}.rs": generator.render_file(stem) for stem in stems}
    files["mod.rs"] = generator.render_mod(stems)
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