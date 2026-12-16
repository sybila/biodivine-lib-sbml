# Bindings manifest

The classification contract of the PyO3 layer (`biodivine-lib-sbml-py-sys`): every public item of
`biodivine-lib-sbml` is classified by one of the rules below, or by one of the explicit exceptions,
and the classification marks the item **bound** - reachable from Python under the name in the
*Python surface* column - or **not bound**, with the reason it is not. The file is generated from
rustdoc's own output by `scripts/public_surface.py`; `make bindings` regenerates it, and `--check`
fails when it is stale, when an item matched no rule, or when a rule's item count moves.

The committed file keeps the decisions and not the per-item table: the row of every one of the
thousands of items, with the rule that classified it, is printed on demand with

    python3 biodivine-lib-sbml-py-sys/scripts/public_surface.py --report

A new public item still forces a visible edit: it changes the `items` count of the rule that
classifies it, so `--check` fails until the regenerated file is committed, and an item no rule
reaches fails the check outright.

Two decisions shape the whole mapping, and both are visible in the rules below:

1. **Accessors are flattened.** A typed accessor returns a *borrowed view* object
   (`OptionalSbmlProperty<'_, SId>`, `OptionalSbmlChild<'_, XmlList<Species>>`, ...) whose lifetime
   borrows the element. Such a value cannot outlive the call into Python, so the binding gives the
   owning class a getter and a setter (or a getter and a `create_*` method) that call the same Rust
   calls. The Rust item and the Python name therefore differ in *shape*, never in behaviour.
2. **Rule injection stays in Rust.** `Sbml::validate_with` takes a slice of `&dyn
   ExtensionValidation`, and a Python value cannot be one. The rule table (`RuleSet`,
   `RuleDescriptor`, `SbmlIssue`) is bound as data; adding rules to a document's validation is a
   Rust-side mechanism by design.

## Rules

The classification is the first rule that matches, so the table below is the derivation of every
row `--report` prints: each rule states what it matches, the outcome, and the reason recorded on
the row. The `items` column is the number of items the rule classified. Two kinds of item account
for the rest of the inventory: the explicit exceptions below each classify one item, and a member
of a type that is itself not bound (a view struct, a value newtype, the element newtype) inherits
its type's row instead of matching a rule of its own. The Inventory section prints the three
numbers and the script fails when they do not add up to the inventory.

| rule | matches | status | python surface | reason | items |
| --- | --- | --- | --- | --- | --- |
| `foreign` | an item re-exported from another crate | **bound** | {n/a: the other crate binds it} | The item is not this crate's type: `biodivine-lib-xml-dom` declares it, and its own `_sys` crate binds it. Python sees the one class of that crate (`biodivine_sys.xml_dom`), which is what makes the two libraries share document types instead of duplicating them. | 1 |
| `infix-formula` | the `math::infix` formula text surface | **not bound** | - | The printer and the parser of the libSBML Level 3 formula subset (workbench spec section 6.1, task B1). The WASM side owns this surface (task A3 has landed): `biodivine-lib-sbml-wasm-sys/src/math.rs` hand-writes the bridge `MathNode.toInfix` / `MathNode.parseInfix` — a hand-written special class, as spec sections 5.2 and 5.3 allow — calling `infix::print` / `infix::parse` directly; its contract is that crate's `BINDINGS.md`. The items stay not bound in Python: binding `parse` would need the `Document` handle plumbing of the constructor family and a shape for `Result<MathNode, Vec<InfixError>>` in `gen_wrappers.py`, and binding `print` one for `PrintedFormula`, and no Python consumer exists yet. No capability is lost for a Python caller today: the typed tree (`MathNode`) is bound, and the text form is an editor convenience the WASM layer owns. | 5 |
| `sid-references` | the identifier-reference surface (`references`) | **not bound** | - | The static reference table, the scan and the rename of identifier references (workbench spec section 6.2, task B2). The WASM side owns this surface (task A4 has landed): `biodivine-lib-sbml-wasm-sys/src/references.rs` hand-writes the bridge `SbmlDocument.referencesTo` / `referencesToMetaid` / `renameSid` / `renameMetaid` — a hand-written special class, as spec sections 5.2 and 5.3 allow — calling `references_to` / `references_to_metaid` / `rename_sid` / `rename_metaid` directly, and the WASM manifest reads the table through `references::find_entry` at run time for its `refTargets`; its contract is that crate's `BINDINGS.md`. The items stay not bound in Python: no Python consumer exists, and binding the table's row types and the rename's error enum would need `gen_wrappers.py` shapes this change set does not add. No capability is lost for a Python caller today: the typed model and the validation report are bound, and a Python caller can resolve a reference with the document's own lookup (`SbmlUtils::find_element_by_attribute` family) while the table stays the WASM layer's statement of what each reference attribute may name. | 14 |
| `document` | `Sbml` and its members | **bound** | `Sbml` / `Sbml.<member>` | The document handle: reading, writing, level/version, the model child and validation. | 19 |
| `wrapper-type` | a `#[sbml_object]` wrapper type | **bound** | `<Name>` | A thin wrapper over one XML element; Python gets one class per wrapper, holding the same element, with the accessors of the Rust type. | 108 |
| `property` | a typed attribute accessor (returns a property view) | **bound** | `<Owner>.<name>` (get/set) | A property view is a *borrowed* Rust handle (a lifetime into the element it reads), which cannot cross into Python. The binding therefore flattens the accessor into a getter and a setter that call the same `get_checked`/`set` (or `get`/`set_some`) pair, so the Rust signature and the Python name differ but the behaviour does not. | 267 |
| `child` | a typed child accessor (returns a child view) | **bound** | `<Owner>.<name>` (get) + `<Owner>.create_<name>` (get-or-create) | Like a property: a child view borrows the parent element, so the binding flattens it into a getter that returns the typed child class (or `None`) and a `create_<name>` method that is the `get_or_create` call of the Rust view. | 102 |
| `math-accessor` | a MathML accessor | **bound** | `<Owner>.<name>` | Returns `MathNode` (a typed formula node) or a unit conversion; both have Python classes. | 48 |
| `supertype-constructor` | the omitted constructor of a supertype | **not bound** | - (the concrete classes have constructors) | `AbstractRule`, `AbstractTerm`, `Association`, `SpeciesType` and `AbstractSpeciesFeature` are supertypes whose first declared name is that of a concrete sibling, so the crate deliberately omits their generated identity constructor: a bare element of such a type is not what a caller wants. The concrete classes (`AlgebraicRule`, `DefaultTerm`, `GeneProductRef`, `MultiSpeciesType`, `SpeciesFeature`, ...) have their constructors, and the declared form of the omitted one is still reachable through those. | 1 |
| `constructor` | a constructor | **bound** | `<Owner>.<name>` | Creates a wrapper for a document; the arguments are primitives, identifiers and other wrapper handles, all of which the binding accepts. | 184 |
| `lookup` | a lookup by element or by identifier | **bound** | `<Owner>.<name>` | Answers a question about an element or a document; the element argument is the xml-dom `Element` the binding already exposes. | 4 |
| `trait-accessor` | an accessor provided by one of the crate's object traits | **bound** | <Owner>.<name> | A trait of this crate that provides an accessor to every implementor (`SBase`, `SimpleSpeciesReference`, `Rule`): the binding generates the accessor for each class that implements the trait, exactly as Rust provides it for each implementor. | 1205 |
| `sbase` | a `SBase` accessor (provided to every SBML object) | **bound** | `<Owner>.<name>` | `SBase` is the trait every SBML object implements; the binding generates its `id`, `name`, `meta_id`, `sbo_term`, `notes`, `annotation` and `sbml_root` accessors for every class that implements it, exactly as Rust provides them for every implementor. | 92 |
| `list-item` | the list-item test of `XmlWrapper` and `SbmlObject` | **not bound** | - | `is_list_item` / `matches_list_item` decide which children an `XmlList` reads as its items. Python lists (`SbmlList`) read through the Rust `XmlList` of their item type, so the same filtering applies to them without a member of their own; the question "is this element a `Species`?" is `matches_element`, which is bound. | 218 |
| `xml-wrapper` | the `XmlWrapper` accessor | **bound** | `<Owner>.element` | The element handle: Python exposes the xml-dom `Element` of the object, which is the escape hatch to the raw XML (attributes, children, text). | 109 |
| `associated-fn-pointer` | `SbmlObject::CONSTRUCT` | **not bound** | - | An `Option<fn(Document) -> Self>`: a Rust function pointer has no Python value. The same capability is `new_empty(document)` / `try_from_element(element)` on the class, both of which are bound. | 109 |
| `xml-default` | the `XmlDefault` constructor | **bound** | <Owner>.default | The trait's `default(document)` is the same as the generated `new_empty(document)`; the binding exposes it under the name the Rust API gives it. | 13 |
| `sbml-object-identity` | the `SbmlObject` identity surface | **bound** | `<Owner>.element_names()` / `.matches_element()` / `.is_element()` / `.try_from_element()` / `.ELEMENT_NAME` / `.ELEMENT_NAMESPACE` / `.XSI_TYPE` | The declared identity of a wrapper type, which is what lets Python ask "is this element a `Species`?" the way `SbmlObject` does in Rust. The members are *generated* for every wrapper class (seven members per class: `element_names`, `matches_element`, `is_element`, `try_from_element`, `ELEMENT_NAME`, `ELEMENT_NAMESPACE`, `XSI_TYPE`), so the family is one expansion of `scripts/gen_wrappers.py` rather than 568 hand-written methods. `CONSTRUCT` is a Rust fn pointer and is the one associated constant left unbound. | 763 |
| `standard` | a standard-library or derive trait member | **not bound** | - | A Rust ergonomics trait (`Clone`, `Debug`, `From`, `Into`, `Send`, ...). Python has no equivalent: a wrapper class *is* its element handle (cloning is `copy.copy` of the handle), `Debug` is the `__repr__` of the class, and the `From<XmlElement>` conversion is `try_from_element`, which checks the identity instead of trusting the caller. | 2504 |
| `blanket-cast` | the blanket `ExtensionCast` implementation | **not bound** | - | `ExtensionCast::cast::<E>()` is generic over the extension type, and a Python value cannot supply a Rust type parameter. The concrete cast of a package becomes an inherent method when a package gets first-class support; the extension surface this crate publishes (`ExtensionError`, `activate_package`) is bound. | 217 |
| `value-newtype` | an SBML value type (`SId`, `MetaId`, `SboTerm`) | **not bound** | - (a `str` in Python) | A distinct Rust type for a value, not an element wrapper: it exists so that an identifier cannot be confused with a name inside Rust. Python passes the string, and the accessor validates it (`SId::try_from`), raising `ValueError` on a malformed identifier -- which is the same error the Rust conversion produces. | 3 |
| `value-conversion` | a `XmlPropertyType` conversion member | **not bound** | - (the accessor converts the string) | The read/write half of the attribute conversion (`try_get`, `set`, `trims_whitespace`). It is what the flattened accessors call; Python sees the value (a number, a bool, a string) and never the conversion, exactly as `XmlProperty` hides it in Rust. | 36 |
| `subtype-cast` | a non-generic subtype cast | **bound** | `<Sub>.try_cast_from_super()` / `<Sub>.cast_from_super()` / `<Sub>.upcast()` / `<Sub>.expected_tag_name()` | A cast between related object types where the target is the class itself, so Python can use it directly: it is the checked way to ask "is this `SBase` really a `Species`?" | 118 |
| `blanket-listing` | a member of the blanket `XmlSubtype` implementation on a supertype | **not bound** | - (the cast belongs to the subtypes) | Rustdoc lists the blanket `XmlSubtype` implementation on every wrapper type page, but it applies only to the *subtypes*: this type is a supertype (`impl XmlSupertype for it`), so the cast has no target. The same operations are bound on each subtype class (rule `subtype-cast`), which is where Python calls them. | 17 |
| `supertype-cast` | a generic subtype lookup | **not bound** | - (the subtype class carries the same cast) | `try_downcast::<Sub>()`, `downcast::<Sub>()` and `is_instance::<Sub>()` take the target type as a Rust type parameter, which a Python value cannot supply. The same operations are the non-generic `try_cast_from_super` / `cast_from_super` / `upcast` of the subtype class (rule `subtype-cast`), so no capability is lost. | 36 |
| `wrapper-accessor` | any other inherent member of a wrapper type | **bound** | <Owner>.<name> | An inherent method or associated function of an SBML object type that is not an attribute or child view (a MathML accessor, a count, a decoded value): the binding calls it and converts the result, so it appears under its own name. | 34 |
| `bound-type-member` | an inherent member of a bound non-wrapper type | **bound** | <Owner>.<name> | An inherent method of a type the binding exposes as a class (`MathNode`, `MathNodeKind`, `MathOperator`, `MathConstant`, `MathSymbol`, `SbmlUnits`, `RuleSet`, `RuleDescriptor`, `SbmlIssue`): it becomes a method or a classmethod of that class. | 43 |
| `foreign-member` | a member of an item re-exported from another crate | **not bound** | - (the other crate binds it) | The type belongs to `biodivine-lib-xml-dom`, and its operations are bound by that crate's `_sys` crate: Python calls them on the `xml_dom` class of the same object. | 57 |
| `trait` | a trait | **not bound** | - (its capabilities arrive as class members) | A Rust trait is not a Python object: a Python class cannot implement it, and its methods are reached through the classes that implement it (see the rule that binds them). | 20 |
| `view-struct` | a property/child view or list container | **not bound** | - (flattened into the owning class) | A borrowed view over one attribute, one child or a list of children. Its behaviour arrives in Python as the flattened accessor of the owning class (see the `property` and `child` rules) and as the `SbmlList` class for the list operations, so no view object is ever handed to Python. | 19 |
| `xml-element` | `xml::XmlElement` | **not bound** | `biodivine_sys.xml_dom.Element` | This crate's element newtype wraps xml-dom's `Element` (which owns the namespace-aware operations); Python works with the `Element` directly, so it is one class rather than a wrapper around a wrapper. | 1 |
| `type-alias` | a type alias | **not bound** | - | Python has no type aliases: `SbmlResult<T>` is expressed by exceptions, and `Namespace` (a pair of strings) appears as the namespace constants and as the `(prefix, url)` tuple of `ELEMENT_NAMESPACE`. | 2 |
| `namespace-const` | a namespace constant | **bound** | module constant | The namespace prefixes are data an extension needs; they are module-level constants of the Python module, as `(prefix, url)` pairs (the URL is the pair's second element). | 30 |
| `root-namespaces` | `SBML_ROOT_NAMESPACES` and the package namespace URL tables | **bound** | module constant | The published SBML root namespaces and the per-package URL tables, as frozen sets of strings (the identity matrix the model-resolution rules use). | 11 |
| `version-const` | `VERSION` | **bound** | `__version__` | The version of the library crate, so that a consumer reports the number the library declares instead of repeating it; the Python module exposes it as `__version__`. | 1 |
| `depth-limit` | `MAX_DOCUMENT_DEPTH` | **bound** | module constant | The deepest element nesting the validation accepts. A caller that has to report why a document was refused reads the number from here instead of repeating it; the error itself (`SbmlNestingDepthError`) carries both the depth it met and the limit. | 1 |
| `free-fn` | a free function | **bound** | module function | A plain function over values the binding exposes (namespace URLs, elements), so it maps to a module-level Python function of the same name. | 6 |
| `validation-issue` | `SbmlIssue` | **bound** | `SbmlIssue` | One finding of a validation pass: rule id, kind, severity, message and the element it was found on, with Python accessors and a readable `__repr__`. | 1 |
| `rule-set` | `RuleSet` / `RuleDescriptor` | **bound** | `RuleSet` / `RuleDescriptor` | The rule table as data: an extension (or a curious user) can read the id, kind, severity and summary of every rule this crate reports. `RuleSet::CORE` is a class attribute. | 2 |
| `value-enum` | a value enumeration | **bound** | Python class with the variants as attributes | The variants are values that appear in attributes (`BaseUnit::Metre`, `FbcType::Linear`), so Python gets the variant names as attributes and converts to and from the strings the document uses. | 19 |
| `error-enum` | the error type | **bound** | exception hierarchy | `SbmlError` is how a failed read or write is reported; each variant becomes an exception class (with the XML and I/O causes as their own exceptions), because Python reports failures by raising. | 7 |
| `error-variant` | a variant of the extension error | **not bound** | - (the class exposes the questions, not the variants) | The variants carry data and are built by the library when a cast fails; no Python value is one of them, and the cast error itself is not bound either (its failure reaches Python as the `ValueError` of `Sbml.activate_package`). | 3 |
| `enum-variant` | a variant of a bound enumeration | **bound** | class attribute of the enumeration | One value of an enumeration that Python exposes; see the enumeration's own rule. | 175 |
| `units-plumbing` | a property-view plumbing member of `SbmlUnits` | **not bound** | - (`SbmlUnits` performs the same call) | How the Rust view resolves its attribute (`qualified_name`, `simple_name`, `get_raw`, `set_raw`). The Python class offers `get`, `set`, `set_some`, `set_raw`, `get_raw`, `is_set`, `clear` and `element` instead, so nothing is lost and no namespace machinery leaks into Python. | 2 |
| `sbml-units` | `SbmlUnits` | **bound** | `SbmlUnits` | The `units` attribute of a MathML `cn` element, as a property view: it reads the attribute by local name and writes the prefixed `sbml:units` spelling, and the class holds the element it reads. Python gets the property surface (`get`, `set`, `set_some`, `set_raw`, `get_raw`, `is_set`, `clear`) and that element. | 10 |
| `extension-error` | the extension surface | **bound** | `activate_package` / `is_package_namespace_of` | The extension surface a Python caller can use: activating a package in a document and the namespace predicates. The cast error is not bound (it had no constructor and no producer, so a caller could never hold one) and the trait-based half (`ExtensionOf`, `ExtensionCast`, `ExtensionValidation`) is Rust-only by nature (rules `trait` and `blanket-cast`); `validate_with` is not bound at all (an explicit exception: the exception row of `Sbml::validate_with`). | 1 |
| `cancellation` | `CancellationCheck` | **not bound** | - | The periodic cancellation check a long operation consults. It has no public constructor (`Sbml::validate` creates its own), so there is nothing for Python to hold: a Python user interrupts a long call with a signal instead, which the bindings wire to this mechanism. | 1 |
| `math-node-type` | `MathNode` | **bound** | `MathNode` | The sum type over the node kinds of the subset: the typed formula layer the crate exists to provide. Its members are bound by the rules below; the class itself is the handle Python holds a formula node in. | 1 |
| `structural-enum` | a structural enumeration | **not bound** | - (named classes stand in for it) | The enumeration is a Rust dispatch detail (`RuleTypes` selects the rule variant, the `SbmlObject`/`XmlWrapper` derives generate its impls); the Python surface names the concrete classes instead. | 1 |
| `rule-package` | the package statement of a rule descriptor (`RuleDescriptor::package`) | **not bound** | - | The package a rule belongs to (workbench spec section 6.3, task B3): `Some("core")` for the core rules, the package prefix for the rules of a package, `None` for a library lint, which belongs to no package. The WASM side consumes it: `biodivine-lib-sbml-wasm-sys/src/validation.rs` reads the field for `SbmlIssue.rulePackage()` / `RuleInfo.rulePackage()` — the hand-written special classes of spec section 5.3 — so the workbench groups issues and the rule table by the table's own statement instead of deriving a package from the rule id's spelling. The item stays not bound in Python: no Python consumer exists, and the four sibling fields keep the `field` rule's row; binding this one later is the same attribute those already are. | 1 |
| `field` | a public field | **bound** | attribute of the class | A public field of a value type (`RuleDescriptor::id`, `::kind`, `::severity`, `::summary`); Python reads it as an attribute of the instance. | 4 |

38 items are classified by an explicit exception rather than by a rule, because the handling is a decision about the Python API rather than a property of the signature: see *Explicit exceptions* below.

## Explicit exceptions

A few items are decided by hand rather than by a rule, because the decision is about the shape of the Python API rather than a property of the signature:

<!-- exceptions:begin (the crate's `bindings_manifest` test reads this table) -->

| item | status | python | reason |
| --- | --- | --- | --- |
| `RuleSet::len` | **not bound** | - | The library item stays public; the binding exposed it twice: `len(rule_set)` is the same length. |
| `RuleSet::new` | **not bound** | - | The library item stays public; the binding exposed it twice: `RuleSet(descriptors)` is the same constructor. |
| `Sbml::level` | **bound** | `Sbml.level` | The declared SBML level (property). |
| `Sbml::model` | **bound** | Sbml.model; Sbml.create_model | The optional `model` child: a getter and the get-or-create method of the flattened child accessor. |
| `Sbml::read_path` | **bound** | `Sbml.read_path()` | Reads and parses a document from a file. |
| `Sbml::read_str` | **bound** | `Sbml.read_str()` | Parses a document from a string. |
| `Sbml::root` | **not bound** | - | The library item stays public; the binding exposed it twice: `Sbml.element` is the same element. |
| `Sbml::to_xml_string` | **bound** | `Sbml.to_xml_string()` | Serializes the document into a string. |
| `Sbml::try_for_child` | **not bound** | - | The library item stays public; the binding exposed it twice: `Sbml.try_for_child_element(child.element)` is the same lookup. |
| `Sbml::try_for_child_element` | **bound** | `Sbml.try_for_child_element()` | The document of a child element. |
| `Sbml::validate` | **bound** | `Sbml.validate()` | Returns the list of issues; the binding returns them as `SbmlIssue` objects. |
| `Sbml::validate_with` | **not bound** | - | A slice of `&dyn ExtensionValidation` cannot be built from Python: a trait object has no Python representation. The rule *data* (`RuleSet`, `RuleDescriptor`, `SbmlIssue`) is bound, and rule *injection* stays a Rust-side mechanism (`ExtensionValidation`), which is why the extension-authoring chapter of the book is Rust-only in its injection half. |
| `Sbml::version` | **bound** | `Sbml.version` | The declared SBML version (property). |
| `Sbml::write_path` | **bound** | `Sbml.write_path()` | Serializes the document into a file. |
| `URL_EMPTY` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_EMPTY[1]` is the same URL, so the `(prefix, url)` pair keeps it. |
| `URL_HTML` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_HTML[1]` is the same URL, so the `(prefix, url)` pair keeps it. |
| `URL_MATHML` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_MATHML[1]` is the same URL, so the `(prefix, url)` pair keeps it. |
| `URL_PACKAGE_ARRAYS` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_ARRAYS[1]` is the same URL, so the `(prefix, url)` pair keeps it. |
| `URL_PACKAGE_COMP` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_COMP[1]` is the same URL, so the `(prefix, url)` pair keeps it. |
| `URL_PACKAGE_DISTRIB` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_DISTRIB[1]` is the same URL, so the `(prefix, url)` pair keeps it. |
| `URL_PACKAGE_DYN` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_DYN[1]` is the same URL, so the `(prefix, url)` pair keeps it. |
| `URL_PACKAGE_FBC` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_FBC[1]` is the same URL, so the `(prefix, url)` pair keeps it. |
| `URL_PACKAGE_GROUPS` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_GROUPS[1]` is the same URL, so the `(prefix, url)` pair keeps it. |
| `URL_PACKAGE_LAYOUT` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_LAYOUT[1]` is the same URL, so the `(prefix, url)` pair keeps it. |
| `URL_PACKAGE_MULTI` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_MULTI[1]` is the same URL, so the `(prefix, url)` pair keeps it. |
| `URL_PACKAGE_QUAL` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_QUAL[1]` is the same URL, so the `(prefix, url)` pair keeps it. |
| `URL_PACKAGE_REQ` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_REQ[1]` is the same URL, so the `(prefix, url)` pair keeps it. |
| `URL_SBML_CORE` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_SBML_CORE[1]` is the same URL, so the `(prefix, url)` pair keeps it. |
| `URL_XSI` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_XSI[1]` is the same URL, so the `(prefix, url)` pair keeps it. |
| `extension::ExtensionError` | **not bound** | - | The library item stays public; the binding exposed it twice: the extension surface Python can use is `Sbml.activate_package` (which raises `ValueError` for the same failures) and `is_package_namespace_of`, and the class has neither a constructor nor a producer, so no Python value could ever be of it. |
| `extension::ExtensionError::is_not_declared` | **not bound** | - | The library item stays public; the binding exposed it twice: `ExtensionError` itself is not bound, and `Sbml.declares_package` / `Sbml.declares_modelled_package` answer the same question about a document. |
| `extension::ExtensionError::package` | **not bound** | - | The library item stays public; the binding exposed it twice: `ExtensionError` itself is not bound, and the failure it described is the `ValueError` message of `Sbml.activate_package`. |
| `math::Math::default` | **not bound** | - | The library item stays public; the binding exposed it twice: `Math.new_empty(document)` is the same constructor. |
| `math::MathNode::apply_with` | **not bound** | - | The library item stays public; the binding exposed it twice: `MathNode.apply(document, operator, arguments)` accepts a node as the operator. |
| `math::MathNode::into_element` | **not bound** | - | The library item stays public; the binding exposed it twice: `MathNode.element` is the same element. |
| `math::MathNode::xml_element` | **bound** | MathNode.element | The Rust accessor is `xml_element` (the `XmlWrapper` name), while every object class of the bindings exposes the element as `element`; the class keeps that one spelling. |
| `math::SbmlUnits::get_checked` | **not bound** | - | The library item stays public; the binding exposed it twice: `SbmlUnits.get()` performs the same call (the two bodies were identical). |
| `qual::get_outputs_from_transition` | **not bound** | - | The library item stays public; the binding exposed it twice: `Transition.outputs` is the same list (`transition.outputs or []` when the element is absent). |

<!-- exceptions:end -->

## Inventory

The inventory is the public surface as rustdoc (`rustdoc 1.99.0 (b940084d7 2026-09-28)`) describes it: **7435 items** in total, of which **3351 are bound** and **4084 are not bound**. Every item is classified by the rule that matched it first (or by an explicit exception); the row of each item, with its rule and Python name, is printed by `scripts/public_surface.py --report`, and the reason for a `not bound` item is the reason of its rule in the table above (and the item states it itself where it is an explicit exception).

The three parts add up to that total: **6646** items are counted in the `items` column of the rules table, **38** are the explicit exceptions and **789** are members of a type that is not bound, which inherit the row of their type. The three numbers count **38** of the exceptions twice, because the rule that classified an item before the exception took its row over still lists it: 6646 + 38 + 789 - 38 = 7435.

The second, independent measure is a scan of the crate sources, which finds 673 `pub fn`, 143 `pub struct`, 27 `pub enum`, 20 `pub trait`, 27 `pub const`, 2 `pub type`. The two measures describe different things (rustdoc counts the members of inherent *and* trait impls, the source scan counts items declared with `pub`), so they are reported side by side rather than forced equal; what matters is that a missing or renamed rustdoc artifact makes the script fail instead of emitting a shorter table.
