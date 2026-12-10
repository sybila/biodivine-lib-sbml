# Bindings manifest

Every public item of `biodivine-lib-sbml` and what the PyO3 layer
(`biodivine-lib-sbml-py-sys`) does with it: **bound** items are reachable from Python under the
name in the *Python surface* column, **not bound** items carry the reason they are not. The table is
generated from rustdoc's own output by `scripts/public_surface.py`; `make bindings` regenerates it,
and `--check` fails when it is stale.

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
row: each rule states what it matches, the outcome, and the reason recorded on the row. The `items`
column is the number of items the rule classified. Two kinds of row account for the rest of the
inventory: the `R-exception` rows at the end each count one item, and a member of a type that is
itself not bound (a view struct, a value newtype, the element newtype) inherits its type's row
instead of matching a rule of its own. The Inventory section prints the three numbers and the script
fails when they do not add up to the inventory.

| rule | matches | status | python surface | reason | items |
| --- | --- | --- | --- | --- | --- |
| `foreign` | an item re-exported from another crate | **bound** | {n/a: the other crate binds it} | The item is not this crate's type: `biodivine-lib-xml-dom` declares it, and its own `_sys` crate binds it. Python sees the one class of that crate (`biodivine_sys.xml_dom`), which is what makes the two libraries share document types instead of duplicating them. | 1 |
| `document` | `Sbml` and its members | **bound** | `Sbml` / `Sbml.<member>` | The document handle: reading, writing, level/version, the model child and validation. | 19 |
| `wrapper-type` | a `#[sbml_object]` wrapper type | **bound** | `<Name>` | A thin wrapper over one XML element; Python gets one class per wrapper, holding the same element, with the accessors of the Rust type. | 108 |
| `property` | a typed attribute accessor (returns a property view) | **bound** | `<Owner>.<name>` (get/set) | A property view is a *borrowed* Rust handle (a lifetime into the element it reads), which cannot cross into Python. The binding therefore flattens the accessor into a getter and a setter that call the same `get_checked`/`set` (or `get`/`set_some`) pair, so the Rust signature and the Python name differ but the behaviour does not. | 261 |
| `child` | a typed child accessor (returns a child view) | **bound** | `<Owner>.<name>` (get) + `<Owner>.create_<name>` (get-or-create) | Like a property: a child view borrows the parent element, so the binding flattens it into a getter that returns the typed child class (or `None`) and a `create_<name>` method that is the `get_or_create` call of the Rust view. | 102 |
| `math-accessor` | a MathML accessor | **bound** | `<Owner>.<name>` | Returns `MathNode` (a typed formula node) or a unit conversion; both have Python classes. | 48 |
| `supertype-constructor` | the omitted constructor of a supertype | **not bound** | - (the concrete classes have constructors) | `AbstractRule`, `AbstractTerm`, `Association`, `SpeciesType` and `AbstractSpeciesFeature` are supertypes whose first declared name is that of a concrete sibling, so the crate deliberately omits their generated identity constructor: a bare element of such a type is not what a caller wants. The concrete classes (`AlgebraicRule`, `DefaultTerm`, `GeneProductRef`, `MultiSpeciesType`, `SpeciesFeature`, ...) have their constructors, and the declared form of the omitted one is still reachable through those. | 1 |
| `constructor` | a constructor | **bound** | `<Owner>.<name>` | Creates a wrapper for a document; the arguments are primitives, identifiers and other wrapper handles, all of which the binding accepts. | 184 |
| `lookup` | a lookup by element or by identifier | **bound** | `<Owner>.<name>` | Answers a question about an element or a document; the element argument is the xml-dom `Element` the binding already exposes. | 4 |
| `trait-accessor` | an accessor provided by one of the crate's object traits | **bound** | <Owner>.<name> | A trait of this crate that provides an accessor to every implementor (`SBase`, `SimpleSpeciesReference`, `Rule`): the binding generates the accessor for each class that implements the trait, exactly as Rust provides it for each implementor. | 1211 |
| `sbase` | a `SBase` accessor (provided to every SBML object) | **bound** | `<Owner>.<name>` | `SBase` is the trait every SBML object implements; the binding generates its `id`, `name`, `meta_id`, `sbo_term`, `notes`, `annotation` and `sbml_root` accessors for every class that implements it, exactly as Rust provides them for every implementor. | 92 |
| `xml-wrapper` | the `XmlWrapper` accessor | **bound** | `<Owner>.element` | The element handle: Python exposes the xml-dom `Element` of the object, which is the escape hatch to the raw XML (attributes, children, text). | 109 |
| `associated-fn-pointer` | `SbmlObject::CONSTRUCT` | **not bound** | - | An `Option<fn(Document) -> Self>`: a Rust function pointer has no Python value. The same capability is `new_empty(document)` / `try_from_element(element)` on the class, both of which are bound. | 109 |
| `xml-default` | the `XmlDefault` constructor | **bound** | <Owner>.default | The trait's `default(document)` is the same as the generated `new_empty(document)`; the binding exposes it under the name the Rust API gives it. | 13 |
| `sbml-object-identity` | the `SbmlObject` identity surface | **bound** | `<Owner>.element_names()` / `.matches_element()` / `.is_element()` / `.try_from_element()` / `.ELEMENT_NAME` / `.ELEMENT_NAMESPACE` / `.XSI_TYPE` | The declared identity of a wrapper type, which is what lets Python ask "is this element a `Species`?" the way `SbmlObject` does in Rust. The members are *generated* for every wrapper class (seven members per class: `element_names`, `matches_element`, `is_element`, `try_from_element`, `ELEMENT_NAME`, `ELEMENT_NAMESPACE`, `XSI_TYPE`), so the family is one expansion of `scripts/gen_wrappers.py` rather than 568 hand-written methods. `CONSTRUCT` is a Rust fn pointer and is the one associated constant left unbound. | 763 |
| `standard` | a standard-library or derive trait member | **not bound** | - | A Rust ergonomics trait (`Clone`, `Debug`, `From`, `Into`, `Send`, ...). Python has no equivalent: a wrapper class *is* its element handle (cloning is `copy.copy` of the handle), `Debug` is the `__repr__` of the class, and the `From<XmlElement>` conversion is `try_from_element`, which checks the identity instead of trusting the caller. | 2285 |
| `blanket-cast` | the blanket `ExtensionCast` implementation | **not bound** | - | `ExtensionCast::cast::<E>()` is generic over the extension type, and a Python value cannot supply a Rust type parameter. The concrete cast of a package becomes an inherent method when a package gets first-class support; the extension surface this crate publishes (`ExtensionError`, `activate_package`) is bound. | 217 |
| `value-newtype` | an SBML value type (`SId`, `MetaId`, `SboTerm`) | **not bound** | - (a `str` in Python) | A distinct Rust type for a value, not an element wrapper: it exists so that an identifier cannot be confused with a name inside Rust. Python passes the string, and the accessor validates it (`SId::try_from`), raising `ValueError` on a malformed identifier -- which is the same error the Rust conversion produces. | 3 |
| `value-conversion` | a `XmlPropertyType` conversion member | **not bound** | - (the accessor converts the string) | The read/write half of the attribute conversion (`try_get`, `set`, `trims_whitespace`). It is what the flattened accessors call; Python sees the value (a number, a bool, a string) and never the conversion, exactly as `XmlProperty` hides it in Rust. | 36 |
| `subtype-cast` | a non-generic subtype cast | **bound** | `<Sub>.try_cast_from_super()` / `<Sub>.cast_from_super()` / `<Sub>.upcast()` / `<Sub>.expected_tag_name()` | A cast between related object types where the target is the class itself, so Python can use it directly: it is the checked way to ask "is this `SBase` really a `Species`?" | 118 |
| `blanket-listing` | a member of the blanket `XmlSubtype` implementation on a supertype | **not bound** | - (the cast belongs to the subtypes) | Rustdoc lists the blanket `XmlSubtype` implementation on every wrapper type page, but it applies only to the *subtypes*: this type is a supertype (`impl XmlSupertype for it`), so the cast has no target. The same operations are bound on each subtype class (rule `subtype-cast`), which is where Python calls them. | 17 |
| `supertype-cast` | a generic subtype lookup | **not bound** | - (the subtype class carries the same cast) | `try_downcast::<Sub>()`, `downcast::<Sub>()` and `is_instance::<Sub>()` take the target type as a Rust type parameter, which a Python value cannot supply. The same operations are the non-generic `try_cast_from_super` / `cast_from_super` / `upcast` of the subtype class (rule `subtype-cast`), so no capability is lost. | 36 |
| `wrapper-accessor` | any other inherent member of a wrapper type | **bound** | <Owner>.<name> | An inherent method or associated function of an SBML object type that is not an attribute or child view (a MathML accessor, a count, a decoded value): the binding calls it and converts the result, so it appears under its own name. | 33 |
| `bound-type-member` | an inherent member of a bound non-wrapper type | **bound** | <Owner>.<name> | An inherent method of a type the binding exposes as a class (`MathNode`, `MathNodeKind`, `MathOperator`, `MathConstant`, `MathSymbol`, `SbmlUnits`, `RuleSet`, `RuleDescriptor`, `SbmlIssue`): it becomes a method or a classmethod of that class. | 42 |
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
| `extension-error` | the extension surface | **bound** | `activate_package` / `is_package_namespace_of` | The extension surface a Python caller can use: activating a package in a document and the namespace predicates. The cast error is not bound (it had no constructor and no producer, so a caller could never hold one) and the trait-based half (`ExtensionOf`, `ExtensionCast`, `ExtensionValidation`) is Rust-only by nature (rules `trait` and `blanket-cast`); `validate_with` is not bound at all (an explicit exception: the `R-exception` row of `Sbml::validate_with`). | 1 |
| `cancellation` | `CancellationCheck` | **not bound** | - | The periodic cancellation check a long operation consults. It has no public constructor (`Sbml::validate` creates its own), so there is nothing for Python to hold: a Python user interrupts a long call with a signal instead, which the bindings wire to this mechanism. | 1 |
| `math-node-type` | `MathNode` | **bound** | `MathNode` | The sum type over the node kinds of the subset: the typed formula layer the crate exists to provide. Its members are bound by the rules below; the class itself is the handle Python holds a formula node in. | 1 |
| `structural-enum` | a structural enumeration | **not bound** | - (named classes stand in for it) | The enumeration is a Rust dispatch detail (`RuleTypes` selects the rule variant, the `SbmlObject`/`XmlWrapper` derives generate its impls); the Python surface names the concrete classes instead. | 1 |
| `field` | a public field | **bound** | attribute of the class | A public field of a value type (`RuleDescriptor::id`, `::kind`, `::severity`, `::summary`); Python reads it as an attribute of the instance. | 4 |

38 items are classified by an explicit exception rather than by a rule, because the handling is a decision about the Python API rather than a property of the signature: `R-exception` below.

| rule | matches | status | python surface | reason | items |
| --- | --- | --- | --- | --- | --- |
| `R-exception` | `RuleSet::len` | **not bound** | - | The library item stays public; the binding exposed it twice: `len(rule_set)` is the same length. | 1 |
| `R-exception` | `RuleSet::new` | **not bound** | - | The library item stays public; the binding exposed it twice: `RuleSet(descriptors)` is the same constructor. | 1 |
| `R-exception` | `Sbml::level` | **bound** | `Sbml.level` | The declared SBML level (property). | 1 |
| `R-exception` | `Sbml::model` | **bound** | Sbml.model; Sbml.create_model | The optional `model` child: a getter and the get-or-create method of the flattened child accessor. | 1 |
| `R-exception` | `Sbml::read_path` | **bound** | `Sbml.read_path()` | Reads and parses a document from a file. | 1 |
| `R-exception` | `Sbml::read_str` | **bound** | `Sbml.read_str()` | Parses a document from a string. | 1 |
| `R-exception` | `Sbml::root` | **not bound** | - | The library item stays public; the binding exposed it twice: `Sbml.element` is the same element. | 1 |
| `R-exception` | `Sbml::to_xml_string` | **bound** | `Sbml.to_xml_string()` | Serializes the document into a string. | 1 |
| `R-exception` | `Sbml::try_for_child` | **not bound** | - | The library item stays public; the binding exposed it twice: `Sbml.try_for_child_element(child.element)` is the same lookup. | 1 |
| `R-exception` | `Sbml::try_for_child_element` | **bound** | `Sbml.try_for_child_element()` | The document of a child element. | 1 |
| `R-exception` | `Sbml::validate` | **bound** | `Sbml.validate()` | Returns the list of issues; the binding returns them as `SbmlIssue` objects. | 1 |
| `R-exception` | `Sbml::validate_with` | **not bound** | - | A slice of `&dyn ExtensionValidation` cannot be built from Python: a trait object has no Python representation. The rule *data* (`RuleSet`, `RuleDescriptor`, `SbmlIssue`) is bound, and rule *injection* stays a Rust-side mechanism (`ExtensionValidation`), which is why the extension-authoring chapter of the book is Rust-only in its injection half. | 1 |
| `R-exception` | `Sbml::version` | **bound** | `Sbml.version` | The declared SBML version (property). | 1 |
| `R-exception` | `Sbml::write_path` | **bound** | `Sbml.write_path()` | Serializes the document into a file. | 1 |
| `R-exception` | `URL_EMPTY` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_EMPTY[1]` is the same URL, so the `(prefix, url)` pair keeps it. | 1 |
| `R-exception` | `URL_HTML` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_HTML[1]` is the same URL, so the `(prefix, url)` pair keeps it. | 1 |
| `R-exception` | `URL_MATHML` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_MATHML[1]` is the same URL, so the `(prefix, url)` pair keeps it. | 1 |
| `R-exception` | `URL_PACKAGE_ARRAYS` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_ARRAYS[1]` is the same URL, so the `(prefix, url)` pair keeps it. | 1 |
| `R-exception` | `URL_PACKAGE_COMP` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_COMP[1]` is the same URL, so the `(prefix, url)` pair keeps it. | 1 |
| `R-exception` | `URL_PACKAGE_DISTRIB` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_DISTRIB[1]` is the same URL, so the `(prefix, url)` pair keeps it. | 1 |
| `R-exception` | `URL_PACKAGE_DYN` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_DYN[1]` is the same URL, so the `(prefix, url)` pair keeps it. | 1 |
| `R-exception` | `URL_PACKAGE_FBC` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_FBC[1]` is the same URL, so the `(prefix, url)` pair keeps it. | 1 |
| `R-exception` | `URL_PACKAGE_GROUPS` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_GROUPS[1]` is the same URL, so the `(prefix, url)` pair keeps it. | 1 |
| `R-exception` | `URL_PACKAGE_LAYOUT` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_LAYOUT[1]` is the same URL, so the `(prefix, url)` pair keeps it. | 1 |
| `R-exception` | `URL_PACKAGE_MULTI` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_MULTI[1]` is the same URL, so the `(prefix, url)` pair keeps it. | 1 |
| `R-exception` | `URL_PACKAGE_QUAL` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_QUAL[1]` is the same URL, so the `(prefix, url)` pair keeps it. | 1 |
| `R-exception` | `URL_PACKAGE_REQ` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_REQ[1]` is the same URL, so the `(prefix, url)` pair keeps it. | 1 |
| `R-exception` | `URL_SBML_CORE` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_SBML_CORE[1]` is the same URL, so the `(prefix, url)` pair keeps it. | 1 |
| `R-exception` | `URL_XSI` | **not bound** | - | The library item stays public; the binding exposed it twice: `NS_XSI[1]` is the same URL, so the `(prefix, url)` pair keeps it. | 1 |
| `R-exception` | `extension::ExtensionError` | **not bound** | - | The library item stays public; the binding exposed it twice: the extension surface Python can use is `Sbml.activate_package` (which raises `ValueError` for the same failures) and `is_package_namespace_of`, and the class has neither a constructor nor a producer, so no Python value could ever be of it. | 1 |
| `R-exception` | `extension::ExtensionError::is_not_declared` | **not bound** | - | The library item stays public; the binding exposed it twice: `ExtensionError` itself is not bound, and `Sbml.declares_package` / `Sbml.declares_modelled_package` answer the same question about a document. | 1 |
| `R-exception` | `extension::ExtensionError::package` | **not bound** | - | The library item stays public; the binding exposed it twice: `ExtensionError` itself is not bound, and the failure it described is the `ValueError` message of `Sbml.activate_package`. | 1 |
| `R-exception` | `math::Math::default` | **not bound** | - | The library item stays public; the binding exposed it twice: `Math.new_empty(document)` is the same constructor. | 1 |
| `R-exception` | `math::MathNode::apply_with` | **not bound** | - | The library item stays public; the binding exposed it twice: `MathNode.apply(document, operator, arguments)` accepts a node as the operator. | 1 |
| `R-exception` | `math::MathNode::into_element` | **not bound** | - | The library item stays public; the binding exposed it twice: `MathNode.element` is the same element. | 1 |
| `R-exception` | `math::MathNode::xml_element` | **bound** | MathNode.element | The Rust accessor is `xml_element` (the `XmlWrapper` name), while every object class of the bindings exposes the element as `element`; the class keeps that one spelling. | 1 |
| `R-exception` | `math::SbmlUnits::get_checked` | **not bound** | - | The library item stays public; the binding exposed it twice: `SbmlUnits.get()` performs the same call (the two bodies were identical). | 1 |
| `R-exception` | `qual::get_outputs_from_transition` | **not bound** | - | The library item stays public; the binding exposed it twice: `Transition.outputs` is the same list (`transition.outputs or []` when the element is absent). | 1 |

## Inventory

The inventory is the public surface as rustdoc (`rustdoc 1.99.0 (b940084d7 2026-09-28)`) describes it: **6735 items** in total, of which **3349 are bound** and **3386 are not bound**. Every row names the rule that classified it, so the reason for a `not bound` row is the reason of its rule in the table above (and the row itself states it where the item is an explicit exception).

The three parts add up to that total: **6187** items are counted in the `items` column of the table above, **38** are the explicit exceptions and **548** are members of a type that is not bound, which inherit the row of their type. The three numbers count **38** of the exceptions twice, because the rule that classified an item before the exception took its row over still lists it: 6187 + 38 + 548 - 38 = 6735.

The second, independent measure is a scan of the crate sources, which finds 649 `pub fn`, 138 `pub struct`, 22 `pub enum`, 20 `pub trait`, 53 `pub const`, 2 `pub type`. The two measures describe different things (rustdoc counts the members of inherent *and* trait impls, the source scan counts items declared with `pub`), so they are reported side by side rather than forced equal; what matters is that a missing or renamed rustdoc artifact makes the script fail instead of emitting a shorter table.

### Items

<!-- manifest:begin (the crate's `bindings_manifest` test reads this table) -->

| item | kind | status | python | rule |
| --- | --- | --- | --- | --- |
| `ARRAYS_NAMESPACE_URLS` | constant | bound | ARRAYS_NAMESPACE_URLS | `root-namespaces` |
| `COMP_NAMESPACE_URLS` | constant | bound | COMP_NAMESPACE_URLS | `root-namespaces` |
| `CancellationCheck` | struct | not bound | - | `cancellation` |
| `CancellationCheck::Error` | associatedtype (TryFrom) | not bound | - | `cancellation` |
| `CancellationCheck::borrow` | method (Borrow) | not bound | - | `cancellation` |
| `CancellationCheck::borrow_mut` | method (BorrowMut) | not bound | - | `cancellation` |
| `CancellationCheck::from` | method (From) | not bound | - | `cancellation` |
| `CancellationCheck::into` | method (Into) | not bound | - | `cancellation` |
| `CancellationCheck::tick` | method | not bound | - | `cancellation` |
| `CancellationCheck::try_from` | method (TryFrom) | not bound | - | `cancellation` |
| `CancellationCheck::try_into` | method (TryInto) | not bound | - | `cancellation` |
| `CancellationCheck::type_id` | method (Any) | not bound | - | `cancellation` |
| `DISTRIB_NAMESPACE_URLS` | constant | bound | DISTRIB_NAMESPACE_URLS | `root-namespaces` |
| `DYN_NAMESPACE_URLS` | constant | bound | DYN_NAMESPACE_URLS | `root-namespaces` |
| `FBC_NAMESPACE_URLS` | constant | bound | FBC_NAMESPACE_URLS | `root-namespaces` |
| `GROUPS_NAMESPACE_URLS` | constant | bound | GROUPS_NAMESPACE_URLS | `root-namespaces` |
| `LAYOUT_NAMESPACE_URLS` | constant | bound | LAYOUT_NAMESPACE_URLS | `root-namespaces` |
| `MAX_DOCUMENT_DEPTH` | constant | bound | MAX_DOCUMENT_DEPTH | `depth-limit` |
| `MULTI_NAMESPACE_URLS` | constant | bound | MULTI_NAMESPACE_URLS | `root-namespaces` |
| `NS_ARRAYS` | constant | bound | NS_ARRAYS | `namespace-const` |
| `NS_COMP` | constant | bound | NS_COMP | `namespace-const` |
| `NS_DISTRIB` | constant | bound | NS_DISTRIB | `namespace-const` |
| `NS_DYN` | constant | bound | NS_DYN | `namespace-const` |
| `NS_EMPTY` | constant | bound | NS_EMPTY | `namespace-const` |
| `NS_FBC` | constant | bound | NS_FBC | `namespace-const` |
| `NS_GROUPS` | constant | bound | NS_GROUPS | `namespace-const` |
| `NS_HTML` | constant | bound | NS_HTML | `namespace-const` |
| `NS_LAYOUT` | constant | bound | NS_LAYOUT | `namespace-const` |
| `NS_MATHML` | constant | bound | NS_MATHML | `namespace-const` |
| `NS_MULTI` | constant | bound | NS_MULTI | `namespace-const` |
| `NS_QUAL` | constant | bound | NS_QUAL | `namespace-const` |
| `NS_REQ` | constant | bound | NS_REQ | `namespace-const` |
| `NS_SBML_CORE` | constant | bound | NS_SBML_CORE | `namespace-const` |
| `NS_XSI` | constant | bound | NS_XSI | `namespace-const` |
| `QUAL_NAMESPACE_URLS` | constant | bound | QUAL_NAMESPACE_URLS | `root-namespaces` |
| `REQ_NAMESPACE_URLS` | constant | bound | REQ_NAMESPACE_URLS | `root-namespaces` |
| `RuleDescriptor` | struct | bound | RuleDescriptor | `rule-set` |
| `RuleDescriptor::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `RuleDescriptor::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `RuleDescriptor::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `RuleDescriptor::borrow` | method (Borrow) | not bound | - | `standard` |
| `RuleDescriptor::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `RuleDescriptor::clone` | method (Clone) | not bound | - | `standard` |
| `RuleDescriptor::clone_from` | method (Clone) | not bound | - | `standard` |
| `RuleDescriptor::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `RuleDescriptor::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `RuleDescriptor::eq` | method (PartialEq) | not bound | - | `standard` |
| `RuleDescriptor::fmt` | method (Debug) | not bound | - | `standard` |
| `RuleDescriptor::from` | method (From) | not bound | - | `standard` |
| `RuleDescriptor::hash` | method (Hash) | not bound | - | `standard` |
| `RuleDescriptor::hash_slice` | method (Hash) | not bound | - | `standard` |
| `RuleDescriptor::id` | structfield | bound | RuleDescriptor.id | `field` |
| `RuleDescriptor::into` | method (Into) | not bound | - | `standard` |
| `RuleDescriptor::kind` | structfield | bound | RuleDescriptor.kind | `field` |
| `RuleDescriptor::ne` | method (PartialEq) | not bound | - | `standard` |
| `RuleDescriptor::new` | method | bound | RuleDescriptor.new | `constructor` |
| `RuleDescriptor::severity` | structfield | bound | RuleDescriptor.severity | `field` |
| `RuleDescriptor::summary` | structfield | bound | RuleDescriptor.summary | `field` |
| `RuleDescriptor::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `RuleDescriptor::try_from` | method (TryFrom) | not bound | - | `standard` |
| `RuleDescriptor::try_into` | method (TryInto) | not bound | - | `standard` |
| `RuleDescriptor::type_id` | method (Any) | not bound | - | `standard` |
| `RuleKind` | enum | bound | RuleKind | `value-enum` |
| `RuleKind::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `RuleKind::LibraryLint` | variant | bound | RuleKind.LIBRARY_LINT | `enum-variant` |
| `RuleKind::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `RuleKind::SpecRule` | variant | bound | RuleKind.SPEC_RULE | `enum-variant` |
| `RuleKind::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `RuleKind::borrow` | method (Borrow) | not bound | - | `standard` |
| `RuleKind::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `RuleKind::clone` | method (Clone) | not bound | - | `standard` |
| `RuleKind::clone_from` | method (Clone) | not bound | - | `standard` |
| `RuleKind::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `RuleKind::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `RuleKind::eq` | method (PartialEq) | not bound | - | `standard` |
| `RuleKind::fmt` | method (Debug) | not bound | - | `standard` |
| `RuleKind::from` | method (From) | not bound | - | `standard` |
| `RuleKind::hash` | method (Hash) | not bound | - | `standard` |
| `RuleKind::hash_slice` | method (Hash) | not bound | - | `standard` |
| `RuleKind::into` | method (Into) | not bound | - | `standard` |
| `RuleKind::ne` | method (PartialEq) | not bound | - | `standard` |
| `RuleKind::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `RuleKind::try_from` | method (TryFrom) | not bound | - | `standard` |
| `RuleKind::try_into` | method (TryInto) | not bound | - | `standard` |
| `RuleKind::type_id` | method (Any) | not bound | - | `standard` |
| `RuleSet` | struct | bound | RuleSet | `rule-set` |
| `RuleSet::CORE` | associatedconstant | bound | RuleSet.CORE | `bound-type-member` |
| `RuleSet::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `RuleSet::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `RuleSet::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `RuleSet::borrow` | method (Borrow) | not bound | - | `standard` |
| `RuleSet::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `RuleSet::clone` | method (Clone) | not bound | - | `standard` |
| `RuleSet::clone_from` | method (Clone) | not bound | - | `standard` |
| `RuleSet::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `RuleSet::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `RuleSet::fmt` | method (Debug) | not bound | - | `standard` |
| `RuleSet::from` | method (From) | not bound | - | `standard` |
| `RuleSet::get` | method | bound | RuleSet.get | `bound-type-member` |
| `RuleSet::into` | method (Into) | not bound | - | `standard` |
| `RuleSet::is_empty` | method | bound | RuleSet.is_empty | `bound-type-member` |
| `RuleSet::is_spec_rule` | method | bound | RuleSet.is_spec_rule | `bound-type-member` |
| `RuleSet::len` | method | not bound | - | `exception` |
| `RuleSet::new` | method | not bound | - | `exception` |
| `RuleSet::rules` | method | bound | RuleSet.rules | `bound-type-member` |
| `RuleSet::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `RuleSet::try_from` | method (TryFrom) | not bound | - | `standard` |
| `RuleSet::try_into` | method (TryInto) | not bound | - | `standard` |
| `RuleSet::type_id` | method (Any) | not bound | - | `standard` |
| `RuleSet::with` | method | bound | RuleSet.with | `bound-type-member` |
| `SBML_ROOT_NAMESPACES` | constant | bound | SBML_ROOT_NAMESPACES | `root-namespaces` |
| `Sbml` | struct | bound | Sbml | `document` |
| `Sbml::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `Sbml::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Sbml.ELEMENT_NAME | `sbml-object-identity` |
| `Sbml::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Sbml.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `Sbml::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `Sbml::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `Sbml::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Sbml.XSI_TYPE | `sbml-object-identity` |
| `Sbml::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `Sbml::activate_package` | method | bound | Sbml.activate_package | `document` |
| `Sbml::annotation` | method (SBase) | bound | Sbml.annotation | `trait-accessor` |
| `Sbml::borrow` | method (Borrow) | not bound | - | `standard` |
| `Sbml::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `Sbml::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `Sbml::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `Sbml::cbo_term` | method (SBase) | bound | Sbml.cbo_term | `trait-accessor` |
| `Sbml::changed_maths` | method (SBase) | bound | Sbml.changed_maths | `trait-accessor` |
| `Sbml::clone` | method (Clone) | not bound | - | `standard` |
| `Sbml::clone_from` | method (Clone) | not bound | - | `standard` |
| `Sbml::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `Sbml::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `Sbml::declared_package_prefix` | method | bound | Sbml.declared_package_prefix | `document` |
| `Sbml::declares_modelled_package` | method | bound | Sbml.declares_modelled_package | `document` |
| `Sbml::declares_package` | method | bound | Sbml.declares_package | `document` |
| `Sbml::default` | method (Default) | not bound | - | `standard` |
| `Sbml::dimensions` | method (SBase) | bound | Sbml.dimensions | `trait-accessor` |
| `Sbml::element_names` | method (SbmlObject) | bound | Sbml.element_names | `sbml-object-identity` |
| `Sbml::external_model_definitions` | method | bound | Sbml.external_model_definitions | `document` |
| `Sbml::fmt` | method (Debug) | not bound | - | `standard` |
| `Sbml::from` | method (From) | not bound | - | `standard` |
| `Sbml::id` | method (SBase) | bound | Sbml.id | `trait-accessor` |
| `Sbml::indices` | method (SBase) | bound | Sbml.indices | `trait-accessor` |
| `Sbml::into` | method (Into) | not bound | - | `standard` |
| `Sbml::is_element` | method (SbmlObject) | bound | Sbml.is_element | `sbml-object-identity` |
| `Sbml::level` | method | bound | Sbml.level | `exception` |
| `Sbml::matches_element` | method (SbmlObject) | bound | Sbml.matches_element | `sbml-object-identity` |
| `Sbml::meta_id` | method (SBase) | bound | Sbml.meta_id | `trait-accessor` |
| `Sbml::model` | method | bound | Sbml.model; Sbml.create_model | `exception` |
| `Sbml::model_definitions` | method | bound | Sbml.model_definitions | `document` |
| `Sbml::name` | method (SBase) | bound | Sbml.name | `trait-accessor` |
| `Sbml::notes` | method (SBase) | bound | Sbml.notes | `trait-accessor` |
| `Sbml::read_path` | method | bound | Sbml.read_path | `exception` |
| `Sbml::read_str` | method | bound | Sbml.read_str | `exception` |
| `Sbml::replaced_by` | method (SBase) | bound | Sbml.replaced_by | `trait-accessor` |
| `Sbml::replaced_elements` | method (SBase) | bound | Sbml.replaced_elements | `trait-accessor` |
| `Sbml::root` | method | not bound | - | `exception` |
| `Sbml::sbml_root` | method (SBase) | bound | Sbml.sbml_root | `sbase` |
| `Sbml::sbo_term` | method (SBase) | bound | Sbml.sbo_term | `trait-accessor` |
| `Sbml::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `Sbml::to_xml_string` | method | bound | Sbml.to_xml_string | `exception` |
| `Sbml::try_for_child` | method | not bound | - | `exception` |
| `Sbml::try_for_child_element` | method | bound | Sbml.try_for_child_element | `exception` |
| `Sbml::try_from` | method (TryFrom) | not bound | - | `standard` |
| `Sbml::try_from_element` | method (SbmlObject) | bound | Sbml.try_from_element | `sbml-object-identity` |
| `Sbml::try_into` | method (TryInto) | not bound | - | `standard` |
| `Sbml::type_id` | method (Any) | not bound | - | `standard` |
| `Sbml::uncertainties` | method (SBase) | bound | Sbml.uncertainties | `trait-accessor` |
| `Sbml::uncertainty` | method (SBase) | bound | Sbml.uncertainty | `trait-accessor` |
| `Sbml::validate` | method | bound | Sbml.validate | `exception` |
| `Sbml::validate_with` | method | not bound | - | `exception` |
| `Sbml::version` | method | bound | Sbml.version | `exception` |
| `Sbml::write_path` | method | bound | Sbml.write_path | `exception` |
| `Sbml::xml_element` | method (XmlWrapper) | bound | Sbml.element | `xml-wrapper` |
| `SbmlError` | enum | bound | SbmlError | `error-enum` |
| `SbmlError::Cancelled` | variant | bound | SbmlCancelledError | `error-enum` |
| `SbmlError::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `SbmlError::Io` | variant | bound | SbmlIoError | `error-enum` |
| `SbmlError::NestingTooDeep` | variant | bound | SbmlNestingDepthError | `error-enum` |
| `SbmlError::NotSbmlDocument` | variant | bound | SbmlDocumentError | `error-enum` |
| `SbmlError::UnsupportedLevel` | variant | bound | SbmlUnsupportedLevelError | `error-enum` |
| `SbmlError::Xml` | variant | bound | SbmlXmlError | `error-enum` |
| `SbmlError::borrow` | method (Borrow) | not bound | - | `standard` |
| `SbmlError::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `SbmlError::cause` | method (Error) | not bound | - | `standard` |
| `SbmlError::description` | method (Error) | not bound | - | `standard` |
| `SbmlError::fmt` | method (Debug) | not bound | - | `standard` |
| `SbmlError::from` | method (From) | not bound | - | `standard` |
| `SbmlError::into` | method (Into) | not bound | - | `standard` |
| `SbmlError::provide` | method (Error) | not bound | - | `standard` |
| `SbmlError::source` | method (Error) | not bound | - | `standard` |
| `SbmlError::to_string` | method (ToString) | not bound | - | `standard` |
| `SbmlError::try_from` | method (TryFrom) | not bound | - | `standard` |
| `SbmlError::try_into` | method (TryInto) | not bound | - | `standard` |
| `SbmlError::type_id` | method (Any) | not bound | - | `standard` |
| `SbmlIssue` | struct | bound | SbmlIssue | `validation-issue` |
| `SbmlIssue::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `SbmlIssue::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `SbmlIssue::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `SbmlIssue::borrow` | method (Borrow) | not bound | - | `standard` |
| `SbmlIssue::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `SbmlIssue::clone` | method (Clone) | not bound | - | `standard` |
| `SbmlIssue::clone_from` | method (Clone) | not bound | - | `standard` |
| `SbmlIssue::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `SbmlIssue::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `SbmlIssue::element` | method | bound | SbmlIssue.element | `bound-type-member` |
| `SbmlIssue::eq` | method (PartialEq) | not bound | - | `standard` |
| `SbmlIssue::fmt` | method (Debug) | not bound | - | `standard` |
| `SbmlIssue::from` | method (From) | not bound | - | `standard` |
| `SbmlIssue::into` | method (Into) | not bound | - | `standard` |
| `SbmlIssue::is_not_validated` | method | bound | SbmlIssue.is_not_validated | `bound-type-member` |
| `SbmlIssue::kind` | method | bound | SbmlIssue.kind | `bound-type-member` |
| `SbmlIssue::message` | method | bound | SbmlIssue.message | `bound-type-member` |
| `SbmlIssue::ne` | method (PartialEq) | not bound | - | `standard` |
| `SbmlIssue::new` | method | bound | SbmlIssue.new | `constructor` |
| `SbmlIssue::new_in` | method | bound | SbmlIssue.new_in | `bound-type-member` |
| `SbmlIssue::rule` | method | bound | SbmlIssue.rule | `bound-type-member` |
| `SbmlIssue::severity` | method | bound | SbmlIssue.severity | `bound-type-member` |
| `SbmlIssue::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `SbmlIssue::try_from` | method (TryFrom) | not bound | - | `standard` |
| `SbmlIssue::try_into` | method (TryInto) | not bound | - | `standard` |
| `SbmlIssue::type_id` | method (Any) | not bound | - | `standard` |
| `SbmlIssueSeverity` | enum | bound | SbmlIssueSeverity | `value-enum` |
| `SbmlIssueSeverity::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `SbmlIssueSeverity::Error` | variant | bound | SbmlIssueSeverity.ERROR | `enum-variant` |
| `SbmlIssueSeverity::Info` | variant | bound | SbmlIssueSeverity.INFO | `enum-variant` |
| `SbmlIssueSeverity::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `SbmlIssueSeverity::Warning` | variant | bound | SbmlIssueSeverity.WARNING | `enum-variant` |
| `SbmlIssueSeverity::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `SbmlIssueSeverity::borrow` | method (Borrow) | not bound | - | `standard` |
| `SbmlIssueSeverity::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `SbmlIssueSeverity::clone` | method (Clone) | not bound | - | `standard` |
| `SbmlIssueSeverity::clone_from` | method (Clone) | not bound | - | `standard` |
| `SbmlIssueSeverity::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `SbmlIssueSeverity::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `SbmlIssueSeverity::eq` | method (PartialEq) | not bound | - | `standard` |
| `SbmlIssueSeverity::fmt` | method (Debug) | not bound | - | `standard` |
| `SbmlIssueSeverity::from` | method (From) | not bound | - | `standard` |
| `SbmlIssueSeverity::hash` | method (Hash) | not bound | - | `standard` |
| `SbmlIssueSeverity::hash_slice` | method (Hash) | not bound | - | `standard` |
| `SbmlIssueSeverity::into` | method (Into) | not bound | - | `standard` |
| `SbmlIssueSeverity::ne` | method (PartialEq) | not bound | - | `standard` |
| `SbmlIssueSeverity::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `SbmlIssueSeverity::try_from` | method (TryFrom) | not bound | - | `standard` |
| `SbmlIssueSeverity::try_into` | method (TryInto) | not bound | - | `standard` |
| `SbmlIssueSeverity::type_id` | method (Any) | not bound | - | `standard` |
| `SbmlResult` | type | not bound | - | `type-alias` |
| `URL_EMPTY` | constant | not bound | - | `exception` |
| `URL_HTML` | constant | not bound | - | `exception` |
| `URL_MATHML` | constant | not bound | - | `exception` |
| `URL_PACKAGE_ARRAYS` | constant | not bound | - | `exception` |
| `URL_PACKAGE_COMP` | constant | not bound | - | `exception` |
| `URL_PACKAGE_DISTRIB` | constant | not bound | - | `exception` |
| `URL_PACKAGE_DYN` | constant | not bound | - | `exception` |
| `URL_PACKAGE_FBC` | constant | not bound | - | `exception` |
| `URL_PACKAGE_GROUPS` | constant | not bound | - | `exception` |
| `URL_PACKAGE_LAYOUT` | constant | not bound | - | `exception` |
| `URL_PACKAGE_MULTI` | constant | not bound | - | `exception` |
| `URL_PACKAGE_QUAL` | constant | not bound | - | `exception` |
| `URL_PACKAGE_REQ` | constant | not bound | - | `exception` |
| `URL_SBML_CORE` | constant | not bound | - | `exception` |
| `URL_XSI` | constant | not bound | - | `exception` |
| `VERSION` | constant | bound | __version__ | `version-const` |
| `arrays::Dimension` | struct | bound | Dimension | `wrapper-type` |
| `arrays::Dimension::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `arrays::Dimension::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Dimension.ELEMENT_NAME | `sbml-object-identity` |
| `arrays::Dimension::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Dimension.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `arrays::Dimension::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `arrays::Dimension::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `arrays::Dimension::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Dimension.XSI_TYPE | `sbml-object-identity` |
| `arrays::Dimension::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `arrays::Dimension::annotation` | method (SBase) | bound | Dimension.annotation | `trait-accessor` |
| `arrays::Dimension::array_dimension` | method | bound | Dimension.array_dimension | `property` |
| `arrays::Dimension::borrow` | method (Borrow) | not bound | - | `standard` |
| `arrays::Dimension::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `arrays::Dimension::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `arrays::Dimension::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `arrays::Dimension::cbo_term` | method (SBase) | bound | Dimension.cbo_term | `trait-accessor` |
| `arrays::Dimension::changed_maths` | method (SBase) | bound | Dimension.changed_maths | `trait-accessor` |
| `arrays::Dimension::clone` | method (Clone) | not bound | - | `standard` |
| `arrays::Dimension::clone_from` | method (Clone) | not bound | - | `standard` |
| `arrays::Dimension::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `arrays::Dimension::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `arrays::Dimension::dimensions` | method (SBase) | bound | Dimension.dimensions | `trait-accessor` |
| `arrays::Dimension::element_names` | method (SbmlObject) | bound | Dimension.element_names | `sbml-object-identity` |
| `arrays::Dimension::fmt` | method (Debug) | not bound | - | `standard` |
| `arrays::Dimension::from` | method (From) | not bound | - | `standard` |
| `arrays::Dimension::id` | method | bound | Dimension.id | `property` |
| `arrays::Dimension::indices` | method (SBase) | bound | Dimension.indices | `trait-accessor` |
| `arrays::Dimension::into` | method (Into) | not bound | - | `standard` |
| `arrays::Dimension::is_element` | method (SbmlObject) | bound | Dimension.is_element | `sbml-object-identity` |
| `arrays::Dimension::matches_element` | method (SbmlObject) | bound | Dimension.matches_element | `sbml-object-identity` |
| `arrays::Dimension::meta_id` | method (SBase) | bound | Dimension.meta_id | `trait-accessor` |
| `arrays::Dimension::name` | method | bound | Dimension.name | `property` |
| `arrays::Dimension::new` | method | bound | Dimension.new | `constructor` |
| `arrays::Dimension::new_axis` | method | bound | Dimension.new_axis | `constructor` |
| `arrays::Dimension::new_empty` | method | bound | Dimension.new_empty | `constructor` |
| `arrays::Dimension::notes` | method (SBase) | bound | Dimension.notes | `trait-accessor` |
| `arrays::Dimension::replaced_by` | method (SBase) | bound | Dimension.replaced_by | `trait-accessor` |
| `arrays::Dimension::replaced_elements` | method (SBase) | bound | Dimension.replaced_elements | `trait-accessor` |
| `arrays::Dimension::sbml_root` | method (SBase) | bound | Dimension.sbml_root | `sbase` |
| `arrays::Dimension::sbo_term` | method (SBase) | bound | Dimension.sbo_term | `trait-accessor` |
| `arrays::Dimension::size` | method | bound | Dimension.size | `property` |
| `arrays::Dimension::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `arrays::Dimension::try_from` | method (TryFrom) | not bound | - | `standard` |
| `arrays::Dimension::try_from_element` | method (SbmlObject) | bound | Dimension.try_from_element | `sbml-object-identity` |
| `arrays::Dimension::try_into` | method (TryInto) | not bound | - | `standard` |
| `arrays::Dimension::type_id` | method (Any) | not bound | - | `standard` |
| `arrays::Dimension::uncertainties` | method (SBase) | bound | Dimension.uncertainties | `trait-accessor` |
| `arrays::Dimension::uncertainty` | method (SBase) | bound | Dimension.uncertainty | `trait-accessor` |
| `arrays::Dimension::xml_element` | method (XmlWrapper) | bound | Dimension.element | `xml-wrapper` |
| `arrays::Index` | struct | bound | Index | `wrapper-type` |
| `arrays::Index::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `arrays::Index::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Index.ELEMENT_NAME | `sbml-object-identity` |
| `arrays::Index::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Index.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `arrays::Index::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `arrays::Index::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `arrays::Index::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Index.XSI_TYPE | `sbml-object-identity` |
| `arrays::Index::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `arrays::Index::annotation` | method (SBase) | bound | Index.annotation | `trait-accessor` |
| `arrays::Index::array_dimension` | method | bound | Index.array_dimension | `property` |
| `arrays::Index::borrow` | method (Borrow) | not bound | - | `standard` |
| `arrays::Index::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `arrays::Index::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `arrays::Index::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `arrays::Index::cbo_term` | method (SBase) | bound | Index.cbo_term | `trait-accessor` |
| `arrays::Index::changed_maths` | method (SBase) | bound | Index.changed_maths | `trait-accessor` |
| `arrays::Index::clone` | method (Clone) | not bound | - | `standard` |
| `arrays::Index::clone_from` | method (Clone) | not bound | - | `standard` |
| `arrays::Index::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `arrays::Index::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `arrays::Index::dimensions` | method (SBase) | bound | Index.dimensions | `trait-accessor` |
| `arrays::Index::element_names` | method (SbmlObject) | bound | Index.element_names | `sbml-object-identity` |
| `arrays::Index::fmt` | method (Debug) | not bound | - | `standard` |
| `arrays::Index::from` | method (From) | not bound | - | `standard` |
| `arrays::Index::id` | method | bound | Index.id | `property` |
| `arrays::Index::indices` | method (SBase) | bound | Index.indices | `trait-accessor` |
| `arrays::Index::into` | method (Into) | not bound | - | `standard` |
| `arrays::Index::is_element` | method (SbmlObject) | bound | Index.is_element | `sbml-object-identity` |
| `arrays::Index::matches_element` | method (SbmlObject) | bound | Index.matches_element | `sbml-object-identity` |
| `arrays::Index::math` | method | bound | Index.math; Index.create_math | `child` |
| `arrays::Index::math_node` | method | bound | Index.math_node | `math-accessor` |
| `arrays::Index::meta_id` | method (SBase) | bound | Index.meta_id | `trait-accessor` |
| `arrays::Index::name` | method | bound | Index.name | `property` |
| `arrays::Index::new` | method | bound | Index.new | `constructor` |
| `arrays::Index::new_empty` | method | bound | Index.new_empty | `constructor` |
| `arrays::Index::new_for` | method | bound | Index.new_for | `constructor` |
| `arrays::Index::notes` | method (SBase) | bound | Index.notes | `trait-accessor` |
| `arrays::Index::referenced_attribute` | method | bound | Index.referenced_attribute | `property` |
| `arrays::Index::replaced_by` | method (SBase) | bound | Index.replaced_by | `trait-accessor` |
| `arrays::Index::replaced_elements` | method (SBase) | bound | Index.replaced_elements | `trait-accessor` |
| `arrays::Index::sbml_root` | method (SBase) | bound | Index.sbml_root | `sbase` |
| `arrays::Index::sbo_term` | method (SBase) | bound | Index.sbo_term | `trait-accessor` |
| `arrays::Index::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `arrays::Index::try_from` | method (TryFrom) | not bound | - | `standard` |
| `arrays::Index::try_from_element` | method (SbmlObject) | bound | Index.try_from_element | `sbml-object-identity` |
| `arrays::Index::try_into` | method (TryInto) | not bound | - | `standard` |
| `arrays::Index::type_id` | method (Any) | not bound | - | `standard` |
| `arrays::Index::uncertainties` | method (SBase) | bound | Index.uncertainties | `trait-accessor` |
| `arrays::Index::uncertainty` | method (SBase) | bound | Index.uncertainty | `trait-accessor` |
| `arrays::Index::xml_element` | method (XmlWrapper) | bound | Index.element | `xml-wrapper` |
| `comp::Deletion` | struct | bound | Deletion | `wrapper-type` |
| `comp::Deletion::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `comp::Deletion::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Deletion.ELEMENT_NAME | `sbml-object-identity` |
| `comp::Deletion::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Deletion.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `comp::Deletion::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `comp::Deletion::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `comp::Deletion::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Deletion.XSI_TYPE | `sbml-object-identity` |
| `comp::Deletion::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `comp::Deletion::annotation` | method (SBase) | bound | Deletion.annotation | `trait-accessor` |
| `comp::Deletion::borrow` | method (Borrow) | not bound | - | `standard` |
| `comp::Deletion::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `comp::Deletion::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `comp::Deletion::cast_from_super` | method (XmlSubtype) | bound | Deletion.cast_from_super | `subtype-cast` |
| `comp::Deletion::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `comp::Deletion::cbo_term` | method (SBase) | bound | Deletion.cbo_term | `trait-accessor` |
| `comp::Deletion::changed_maths` | method (SBase) | bound | Deletion.changed_maths | `trait-accessor` |
| `comp::Deletion::clone` | method (Clone) | not bound | - | `standard` |
| `comp::Deletion::clone_from` | method (Clone) | not bound | - | `standard` |
| `comp::Deletion::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `comp::Deletion::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `comp::Deletion::dimensions` | method (SBase) | bound | Deletion.dimensions | `trait-accessor` |
| `comp::Deletion::element_names` | method (SbmlObject) | bound | Deletion.element_names | `sbml-object-identity` |
| `comp::Deletion::expected_tag_name` | method (XmlNamedSubtype) | bound | Deletion.expected_tag_name | `subtype-cast` |
| `comp::Deletion::fmt` | method (Debug) | not bound | - | `standard` |
| `comp::Deletion::from` | method (From) | not bound | - | `standard` |
| `comp::Deletion::id` | method | bound | Deletion.id | `property` |
| `comp::Deletion::indices` | method (SBase) | bound | Deletion.indices | `trait-accessor` |
| `comp::Deletion::into` | method (Into) | not bound | - | `standard` |
| `comp::Deletion::is_element` | method (SbmlObject) | bound | Deletion.is_element | `sbml-object-identity` |
| `comp::Deletion::matches_element` | method (SbmlObject) | bound | Deletion.matches_element | `sbml-object-identity` |
| `comp::Deletion::meta_id` | method (SBase) | bound | Deletion.meta_id | `trait-accessor` |
| `comp::Deletion::name` | method | bound | Deletion.name | `property` |
| `comp::Deletion::new` | method | bound | Deletion.new | `constructor` |
| `comp::Deletion::new_empty` | method | bound | Deletion.new_empty | `constructor` |
| `comp::Deletion::notes` | method (SBase) | bound | Deletion.notes | `trait-accessor` |
| `comp::Deletion::replaced_by` | method (SBase) | bound | Deletion.replaced_by | `trait-accessor` |
| `comp::Deletion::replaced_elements` | method (SBase) | bound | Deletion.replaced_elements | `trait-accessor` |
| `comp::Deletion::sbml_root` | method (SBase) | bound | Deletion.sbml_root | `sbase` |
| `comp::Deletion::sbo_term` | method (SBase) | bound | Deletion.sbo_term | `trait-accessor` |
| `comp::Deletion::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `comp::Deletion::try_cast_from_super` | method (XmlSubtype) | bound | Deletion.try_cast_from_super | `subtype-cast` |
| `comp::Deletion::try_from` | method (TryFrom) | not bound | - | `standard` |
| `comp::Deletion::try_from_element` | method (SbmlObject) | bound | Deletion.try_from_element | `sbml-object-identity` |
| `comp::Deletion::try_into` | method (TryInto) | not bound | - | `standard` |
| `comp::Deletion::type_id` | method (Any) | not bound | - | `standard` |
| `comp::Deletion::uncertainties` | method (SBase) | bound | Deletion.uncertainties | `trait-accessor` |
| `comp::Deletion::uncertainty` | method (SBase) | bound | Deletion.uncertainty | `trait-accessor` |
| `comp::Deletion::upcast` | method (XmlSubtype) | bound | Deletion.upcast | `subtype-cast` |
| `comp::Deletion::xml_element` | method (XmlWrapper) | bound | Deletion.element | `xml-wrapper` |
| `comp::ExternalModelDefinition` | struct | bound | ExternalModelDefinition | `wrapper-type` |
| `comp::ExternalModelDefinition::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `comp::ExternalModelDefinition::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | ExternalModelDefinition.ELEMENT_NAME | `sbml-object-identity` |
| `comp::ExternalModelDefinition::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | ExternalModelDefinition.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `comp::ExternalModelDefinition::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `comp::ExternalModelDefinition::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `comp::ExternalModelDefinition::XSI_TYPE` | associatedconstant (SbmlObject) | bound | ExternalModelDefinition.XSI_TYPE | `sbml-object-identity` |
| `comp::ExternalModelDefinition::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `comp::ExternalModelDefinition::annotation` | method (SBase) | bound | ExternalModelDefinition.annotation | `trait-accessor` |
| `comp::ExternalModelDefinition::borrow` | method (Borrow) | not bound | - | `standard` |
| `comp::ExternalModelDefinition::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `comp::ExternalModelDefinition::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `comp::ExternalModelDefinition::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `comp::ExternalModelDefinition::cbo_term` | method (SBase) | bound | ExternalModelDefinition.cbo_term | `trait-accessor` |
| `comp::ExternalModelDefinition::changed_maths` | method (SBase) | bound | ExternalModelDefinition.changed_maths | `trait-accessor` |
| `comp::ExternalModelDefinition::clone` | method (Clone) | not bound | - | `standard` |
| `comp::ExternalModelDefinition::clone_from` | method (Clone) | not bound | - | `standard` |
| `comp::ExternalModelDefinition::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `comp::ExternalModelDefinition::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `comp::ExternalModelDefinition::dimensions` | method (SBase) | bound | ExternalModelDefinition.dimensions | `trait-accessor` |
| `comp::ExternalModelDefinition::element_names` | method (SbmlObject) | bound | ExternalModelDefinition.element_names | `sbml-object-identity` |
| `comp::ExternalModelDefinition::fmt` | method (Debug) | not bound | - | `standard` |
| `comp::ExternalModelDefinition::from` | method (From) | not bound | - | `standard` |
| `comp::ExternalModelDefinition::id` | method | bound | ExternalModelDefinition.id | `property` |
| `comp::ExternalModelDefinition::indices` | method (SBase) | bound | ExternalModelDefinition.indices | `trait-accessor` |
| `comp::ExternalModelDefinition::into` | method (Into) | not bound | - | `standard` |
| `comp::ExternalModelDefinition::is_element` | method (SbmlObject) | bound | ExternalModelDefinition.is_element | `sbml-object-identity` |
| `comp::ExternalModelDefinition::matches_element` | method (SbmlObject) | bound | ExternalModelDefinition.matches_element | `sbml-object-identity` |
| `comp::ExternalModelDefinition::md5` | method | bound | ExternalModelDefinition.md5 | `property` |
| `comp::ExternalModelDefinition::meta_id` | method (SBase) | bound | ExternalModelDefinition.meta_id | `trait-accessor` |
| `comp::ExternalModelDefinition::model_ref` | method | bound | ExternalModelDefinition.model_ref | `property` |
| `comp::ExternalModelDefinition::name` | method | bound | ExternalModelDefinition.name | `property` |
| `comp::ExternalModelDefinition::new` | method | bound | ExternalModelDefinition.new | `constructor` |
| `comp::ExternalModelDefinition::new_empty` | method | bound | ExternalModelDefinition.new_empty | `constructor` |
| `comp::ExternalModelDefinition::notes` | method (SBase) | bound | ExternalModelDefinition.notes | `trait-accessor` |
| `comp::ExternalModelDefinition::replaced_by` | method (SBase) | bound | ExternalModelDefinition.replaced_by | `trait-accessor` |
| `comp::ExternalModelDefinition::replaced_elements` | method (SBase) | bound | ExternalModelDefinition.replaced_elements | `trait-accessor` |
| `comp::ExternalModelDefinition::sbml_root` | method (SBase) | bound | ExternalModelDefinition.sbml_root | `sbase` |
| `comp::ExternalModelDefinition::sbo_term` | method (SBase) | bound | ExternalModelDefinition.sbo_term | `trait-accessor` |
| `comp::ExternalModelDefinition::source` | method | bound | ExternalModelDefinition.source | `property` |
| `comp::ExternalModelDefinition::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `comp::ExternalModelDefinition::try_from` | method (TryFrom) | not bound | - | `standard` |
| `comp::ExternalModelDefinition::try_from_element` | method (SbmlObject) | bound | ExternalModelDefinition.try_from_element | `sbml-object-identity` |
| `comp::ExternalModelDefinition::try_into` | method (TryInto) | not bound | - | `standard` |
| `comp::ExternalModelDefinition::type_id` | method (Any) | not bound | - | `standard` |
| `comp::ExternalModelDefinition::uncertainties` | method (SBase) | bound | ExternalModelDefinition.uncertainties | `trait-accessor` |
| `comp::ExternalModelDefinition::uncertainty` | method (SBase) | bound | ExternalModelDefinition.uncertainty | `trait-accessor` |
| `comp::ExternalModelDefinition::xml_element` | method (XmlWrapper) | bound | ExternalModelDefinition.element | `xml-wrapper` |
| `comp::ModelDefinition` | struct | bound | ModelDefinition | `wrapper-type` |
| `comp::ModelDefinition::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `comp::ModelDefinition::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | ModelDefinition.ELEMENT_NAME | `sbml-object-identity` |
| `comp::ModelDefinition::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | ModelDefinition.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `comp::ModelDefinition::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `comp::ModelDefinition::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `comp::ModelDefinition::XSI_TYPE` | associatedconstant (SbmlObject) | bound | ModelDefinition.XSI_TYPE | `sbml-object-identity` |
| `comp::ModelDefinition::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `comp::ModelDefinition::annotation` | method (SBase) | bound | ModelDefinition.annotation | `trait-accessor` |
| `comp::ModelDefinition::borrow` | method (Borrow) | not bound | - | `standard` |
| `comp::ModelDefinition::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `comp::ModelDefinition::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `comp::ModelDefinition::cast_from_super` | method (XmlSubtype) | bound | ModelDefinition.cast_from_super | `subtype-cast` |
| `comp::ModelDefinition::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `comp::ModelDefinition::cbo_term` | method (SBase) | bound | ModelDefinition.cbo_term | `trait-accessor` |
| `comp::ModelDefinition::changed_maths` | method (SBase) | bound | ModelDefinition.changed_maths | `trait-accessor` |
| `comp::ModelDefinition::clone` | method (Clone) | not bound | - | `standard` |
| `comp::ModelDefinition::clone_from` | method (Clone) | not bound | - | `standard` |
| `comp::ModelDefinition::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `comp::ModelDefinition::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `comp::ModelDefinition::dimensions` | method (SBase) | bound | ModelDefinition.dimensions | `trait-accessor` |
| `comp::ModelDefinition::element_names` | method (SbmlObject) | bound | ModelDefinition.element_names | `sbml-object-identity` |
| `comp::ModelDefinition::expected_tag_name` | method (XmlNamedSubtype) | bound | ModelDefinition.expected_tag_name | `subtype-cast` |
| `comp::ModelDefinition::fmt` | method (Debug) | not bound | - | `standard` |
| `comp::ModelDefinition::from` | method (From) | not bound | - | `standard` |
| `comp::ModelDefinition::id` | method (SBase) | bound | ModelDefinition.id | `trait-accessor` |
| `comp::ModelDefinition::indices` | method (SBase) | bound | ModelDefinition.indices | `trait-accessor` |
| `comp::ModelDefinition::into` | method (Into) | not bound | - | `standard` |
| `comp::ModelDefinition::is_element` | method (SbmlObject) | bound | ModelDefinition.is_element | `sbml-object-identity` |
| `comp::ModelDefinition::matches_element` | method (SbmlObject) | bound | ModelDefinition.matches_element | `sbml-object-identity` |
| `comp::ModelDefinition::meta_id` | method (SBase) | bound | ModelDefinition.meta_id | `trait-accessor` |
| `comp::ModelDefinition::name` | method (SBase) | bound | ModelDefinition.name | `trait-accessor` |
| `comp::ModelDefinition::new` | method | bound | ModelDefinition.new | `constructor` |
| `comp::ModelDefinition::new_empty` | method | bound | ModelDefinition.new_empty | `constructor` |
| `comp::ModelDefinition::notes` | method (SBase) | bound | ModelDefinition.notes | `trait-accessor` |
| `comp::ModelDefinition::replaced_by` | method (SBase) | bound | ModelDefinition.replaced_by | `trait-accessor` |
| `comp::ModelDefinition::replaced_elements` | method (SBase) | bound | ModelDefinition.replaced_elements | `trait-accessor` |
| `comp::ModelDefinition::sbml_root` | method (SBase) | bound | ModelDefinition.sbml_root | `sbase` |
| `comp::ModelDefinition::sbo_term` | method (SBase) | bound | ModelDefinition.sbo_term | `trait-accessor` |
| `comp::ModelDefinition::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `comp::ModelDefinition::try_cast_from_super` | method (XmlSubtype) | bound | ModelDefinition.try_cast_from_super | `subtype-cast` |
| `comp::ModelDefinition::try_from` | method (TryFrom) | not bound | - | `standard` |
| `comp::ModelDefinition::try_from_element` | method (SbmlObject) | bound | ModelDefinition.try_from_element | `sbml-object-identity` |
| `comp::ModelDefinition::try_into` | method (TryInto) | not bound | - | `standard` |
| `comp::ModelDefinition::type_id` | method (Any) | not bound | - | `standard` |
| `comp::ModelDefinition::uncertainties` | method (SBase) | bound | ModelDefinition.uncertainties | `trait-accessor` |
| `comp::ModelDefinition::uncertainty` | method (SBase) | bound | ModelDefinition.uncertainty | `trait-accessor` |
| `comp::ModelDefinition::upcast` | method (XmlSubtype) | bound | ModelDefinition.upcast | `subtype-cast` |
| `comp::ModelDefinition::xml_element` | method (XmlWrapper) | bound | ModelDefinition.element | `xml-wrapper` |
| `comp::Port` | struct | bound | Port | `wrapper-type` |
| `comp::Port::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `comp::Port::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Port.ELEMENT_NAME | `sbml-object-identity` |
| `comp::Port::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Port.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `comp::Port::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `comp::Port::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `comp::Port::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Port.XSI_TYPE | `sbml-object-identity` |
| `comp::Port::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `comp::Port::annotation` | method (SBase) | bound | Port.annotation | `trait-accessor` |
| `comp::Port::borrow` | method (Borrow) | not bound | - | `standard` |
| `comp::Port::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `comp::Port::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `comp::Port::cast_from_super` | method (XmlSubtype) | bound | Port.cast_from_super | `subtype-cast` |
| `comp::Port::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `comp::Port::cbo_term` | method (SBase) | bound | Port.cbo_term | `trait-accessor` |
| `comp::Port::changed_maths` | method (SBase) | bound | Port.changed_maths | `trait-accessor` |
| `comp::Port::clone` | method (Clone) | not bound | - | `standard` |
| `comp::Port::clone_from` | method (Clone) | not bound | - | `standard` |
| `comp::Port::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `comp::Port::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `comp::Port::dimensions` | method (SBase) | bound | Port.dimensions | `trait-accessor` |
| `comp::Port::element_names` | method (SbmlObject) | bound | Port.element_names | `sbml-object-identity` |
| `comp::Port::expected_tag_name` | method (XmlNamedSubtype) | bound | Port.expected_tag_name | `subtype-cast` |
| `comp::Port::fmt` | method (Debug) | not bound | - | `standard` |
| `comp::Port::from` | method (From) | not bound | - | `standard` |
| `comp::Port::id` | method | bound | Port.id | `property` |
| `comp::Port::indices` | method (SBase) | bound | Port.indices | `trait-accessor` |
| `comp::Port::into` | method (Into) | not bound | - | `standard` |
| `comp::Port::is_element` | method (SbmlObject) | bound | Port.is_element | `sbml-object-identity` |
| `comp::Port::matches_element` | method (SbmlObject) | bound | Port.matches_element | `sbml-object-identity` |
| `comp::Port::meta_id` | method (SBase) | bound | Port.meta_id | `trait-accessor` |
| `comp::Port::name` | method | bound | Port.name | `property` |
| `comp::Port::new` | method | bound | Port.new | `constructor` |
| `comp::Port::new_empty` | method | bound | Port.new_empty | `constructor` |
| `comp::Port::notes` | method (SBase) | bound | Port.notes | `trait-accessor` |
| `comp::Port::replaced_by` | method (SBase) | bound | Port.replaced_by | `trait-accessor` |
| `comp::Port::replaced_elements` | method (SBase) | bound | Port.replaced_elements | `trait-accessor` |
| `comp::Port::sbml_root` | method (SBase) | bound | Port.sbml_root | `sbase` |
| `comp::Port::sbo_term` | method (SBase) | bound | Port.sbo_term | `trait-accessor` |
| `comp::Port::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `comp::Port::try_cast_from_super` | method (XmlSubtype) | bound | Port.try_cast_from_super | `subtype-cast` |
| `comp::Port::try_from` | method (TryFrom) | not bound | - | `standard` |
| `comp::Port::try_from_element` | method (SbmlObject) | bound | Port.try_from_element | `sbml-object-identity` |
| `comp::Port::try_into` | method (TryInto) | not bound | - | `standard` |
| `comp::Port::type_id` | method (Any) | not bound | - | `standard` |
| `comp::Port::uncertainties` | method (SBase) | bound | Port.uncertainties | `trait-accessor` |
| `comp::Port::uncertainty` | method (SBase) | bound | Port.uncertainty | `trait-accessor` |
| `comp::Port::upcast` | method (XmlSubtype) | bound | Port.upcast | `subtype-cast` |
| `comp::Port::xml_element` | method (XmlWrapper) | bound | Port.element | `xml-wrapper` |
| `comp::ReplacedBy` | struct | bound | ReplacedBy | `wrapper-type` |
| `comp::ReplacedBy::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `comp::ReplacedBy::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | ReplacedBy.ELEMENT_NAME | `sbml-object-identity` |
| `comp::ReplacedBy::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | ReplacedBy.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `comp::ReplacedBy::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `comp::ReplacedBy::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `comp::ReplacedBy::XSI_TYPE` | associatedconstant (SbmlObject) | bound | ReplacedBy.XSI_TYPE | `sbml-object-identity` |
| `comp::ReplacedBy::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `comp::ReplacedBy::annotation` | method (SBase) | bound | ReplacedBy.annotation | `trait-accessor` |
| `comp::ReplacedBy::borrow` | method (Borrow) | not bound | - | `standard` |
| `comp::ReplacedBy::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `comp::ReplacedBy::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `comp::ReplacedBy::cast_from_super` | method (XmlSubtype) | bound | ReplacedBy.cast_from_super | `subtype-cast` |
| `comp::ReplacedBy::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `comp::ReplacedBy::cbo_term` | method (SBase) | bound | ReplacedBy.cbo_term | `trait-accessor` |
| `comp::ReplacedBy::changed_maths` | method (SBase) | bound | ReplacedBy.changed_maths | `trait-accessor` |
| `comp::ReplacedBy::clone` | method (Clone) | not bound | - | `standard` |
| `comp::ReplacedBy::clone_from` | method (Clone) | not bound | - | `standard` |
| `comp::ReplacedBy::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `comp::ReplacedBy::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `comp::ReplacedBy::dimensions` | method (SBase) | bound | ReplacedBy.dimensions | `trait-accessor` |
| `comp::ReplacedBy::element_names` | method (SbmlObject) | bound | ReplacedBy.element_names | `sbml-object-identity` |
| `comp::ReplacedBy::expected_tag_name` | method (XmlNamedSubtype) | bound | ReplacedBy.expected_tag_name | `subtype-cast` |
| `comp::ReplacedBy::fmt` | method (Debug) | not bound | - | `standard` |
| `comp::ReplacedBy::from` | method (From) | not bound | - | `standard` |
| `comp::ReplacedBy::id` | method (SBase) | bound | ReplacedBy.id | `trait-accessor` |
| `comp::ReplacedBy::indices` | method (SBase) | bound | ReplacedBy.indices | `trait-accessor` |
| `comp::ReplacedBy::into` | method (Into) | not bound | - | `standard` |
| `comp::ReplacedBy::is_element` | method (SbmlObject) | bound | ReplacedBy.is_element | `sbml-object-identity` |
| `comp::ReplacedBy::matches_element` | method (SbmlObject) | bound | ReplacedBy.matches_element | `sbml-object-identity` |
| `comp::ReplacedBy::meta_id` | method (SBase) | bound | ReplacedBy.meta_id | `trait-accessor` |
| `comp::ReplacedBy::name` | method (SBase) | bound | ReplacedBy.name | `trait-accessor` |
| `comp::ReplacedBy::new` | method | bound | ReplacedBy.new | `constructor` |
| `comp::ReplacedBy::new_empty` | method | bound | ReplacedBy.new_empty | `constructor` |
| `comp::ReplacedBy::notes` | method (SBase) | bound | ReplacedBy.notes | `trait-accessor` |
| `comp::ReplacedBy::replaced_by` | method (SBase) | bound | ReplacedBy.replaced_by | `trait-accessor` |
| `comp::ReplacedBy::replaced_elements` | method (SBase) | bound | ReplacedBy.replaced_elements | `trait-accessor` |
| `comp::ReplacedBy::sbml_root` | method (SBase) | bound | ReplacedBy.sbml_root | `sbase` |
| `comp::ReplacedBy::sbo_term` | method (SBase) | bound | ReplacedBy.sbo_term | `trait-accessor` |
| `comp::ReplacedBy::submodel_ref` | method | bound | ReplacedBy.submodel_ref | `property` |
| `comp::ReplacedBy::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `comp::ReplacedBy::try_cast_from_super` | method (XmlSubtype) | bound | ReplacedBy.try_cast_from_super | `subtype-cast` |
| `comp::ReplacedBy::try_from` | method (TryFrom) | not bound | - | `standard` |
| `comp::ReplacedBy::try_from_element` | method (SbmlObject) | bound | ReplacedBy.try_from_element | `sbml-object-identity` |
| `comp::ReplacedBy::try_into` | method (TryInto) | not bound | - | `standard` |
| `comp::ReplacedBy::type_id` | method (Any) | not bound | - | `standard` |
| `comp::ReplacedBy::uncertainties` | method (SBase) | bound | ReplacedBy.uncertainties | `trait-accessor` |
| `comp::ReplacedBy::uncertainty` | method (SBase) | bound | ReplacedBy.uncertainty | `trait-accessor` |
| `comp::ReplacedBy::upcast` | method (XmlSubtype) | bound | ReplacedBy.upcast | `subtype-cast` |
| `comp::ReplacedBy::xml_element` | method (XmlWrapper) | bound | ReplacedBy.element | `xml-wrapper` |
| `comp::ReplacedElement` | struct | bound | ReplacedElement | `wrapper-type` |
| `comp::ReplacedElement::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `comp::ReplacedElement::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | ReplacedElement.ELEMENT_NAME | `sbml-object-identity` |
| `comp::ReplacedElement::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | ReplacedElement.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `comp::ReplacedElement::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `comp::ReplacedElement::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `comp::ReplacedElement::XSI_TYPE` | associatedconstant (SbmlObject) | bound | ReplacedElement.XSI_TYPE | `sbml-object-identity` |
| `comp::ReplacedElement::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `comp::ReplacedElement::annotation` | method (SBase) | bound | ReplacedElement.annotation | `trait-accessor` |
| `comp::ReplacedElement::borrow` | method (Borrow) | not bound | - | `standard` |
| `comp::ReplacedElement::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `comp::ReplacedElement::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `comp::ReplacedElement::cast_from_super` | method (XmlSubtype) | bound | ReplacedElement.cast_from_super | `subtype-cast` |
| `comp::ReplacedElement::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `comp::ReplacedElement::cbo_term` | method (SBase) | bound | ReplacedElement.cbo_term | `trait-accessor` |
| `comp::ReplacedElement::changed_maths` | method (SBase) | bound | ReplacedElement.changed_maths | `trait-accessor` |
| `comp::ReplacedElement::clone` | method (Clone) | not bound | - | `standard` |
| `comp::ReplacedElement::clone_from` | method (Clone) | not bound | - | `standard` |
| `comp::ReplacedElement::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `comp::ReplacedElement::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `comp::ReplacedElement::conversion_factor` | method | bound | ReplacedElement.conversion_factor | `property` |
| `comp::ReplacedElement::deletion` | method | bound | ReplacedElement.deletion | `property` |
| `comp::ReplacedElement::dimensions` | method (SBase) | bound | ReplacedElement.dimensions | `trait-accessor` |
| `comp::ReplacedElement::element_names` | method (SbmlObject) | bound | ReplacedElement.element_names | `sbml-object-identity` |
| `comp::ReplacedElement::expected_tag_name` | method (XmlNamedSubtype) | bound | ReplacedElement.expected_tag_name | `subtype-cast` |
| `comp::ReplacedElement::fmt` | method (Debug) | not bound | - | `standard` |
| `comp::ReplacedElement::from` | method (From) | not bound | - | `standard` |
| `comp::ReplacedElement::id` | method (SBase) | bound | ReplacedElement.id | `trait-accessor` |
| `comp::ReplacedElement::indices` | method (SBase) | bound | ReplacedElement.indices | `trait-accessor` |
| `comp::ReplacedElement::into` | method (Into) | not bound | - | `standard` |
| `comp::ReplacedElement::is_element` | method (SbmlObject) | bound | ReplacedElement.is_element | `sbml-object-identity` |
| `comp::ReplacedElement::matches_element` | method (SbmlObject) | bound | ReplacedElement.matches_element | `sbml-object-identity` |
| `comp::ReplacedElement::meta_id` | method (SBase) | bound | ReplacedElement.meta_id | `trait-accessor` |
| `comp::ReplacedElement::name` | method (SBase) | bound | ReplacedElement.name | `trait-accessor` |
| `comp::ReplacedElement::new` | method | bound | ReplacedElement.new | `constructor` |
| `comp::ReplacedElement::new_empty` | method | bound | ReplacedElement.new_empty | `constructor` |
| `comp::ReplacedElement::notes` | method (SBase) | bound | ReplacedElement.notes | `trait-accessor` |
| `comp::ReplacedElement::replaced_by` | method (SBase) | bound | ReplacedElement.replaced_by | `trait-accessor` |
| `comp::ReplacedElement::replaced_elements` | method (SBase) | bound | ReplacedElement.replaced_elements | `trait-accessor` |
| `comp::ReplacedElement::sbml_root` | method (SBase) | bound | ReplacedElement.sbml_root | `sbase` |
| `comp::ReplacedElement::sbo_term` | method (SBase) | bound | ReplacedElement.sbo_term | `trait-accessor` |
| `comp::ReplacedElement::submodel_ref` | method | bound | ReplacedElement.submodel_ref | `property` |
| `comp::ReplacedElement::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `comp::ReplacedElement::try_cast_from_super` | method (XmlSubtype) | bound | ReplacedElement.try_cast_from_super | `subtype-cast` |
| `comp::ReplacedElement::try_from` | method (TryFrom) | not bound | - | `standard` |
| `comp::ReplacedElement::try_from_element` | method (SbmlObject) | bound | ReplacedElement.try_from_element | `sbml-object-identity` |
| `comp::ReplacedElement::try_into` | method (TryInto) | not bound | - | `standard` |
| `comp::ReplacedElement::type_id` | method (Any) | not bound | - | `standard` |
| `comp::ReplacedElement::uncertainties` | method (SBase) | bound | ReplacedElement.uncertainties | `trait-accessor` |
| `comp::ReplacedElement::uncertainty` | method (SBase) | bound | ReplacedElement.uncertainty | `trait-accessor` |
| `comp::ReplacedElement::upcast` | method (XmlSubtype) | bound | ReplacedElement.upcast | `subtype-cast` |
| `comp::ReplacedElement::xml_element` | method (XmlWrapper) | bound | ReplacedElement.element | `xml-wrapper` |
| `comp::SBaseRef` | struct | bound | SBaseRef | `wrapper-type` |
| `comp::SBaseRef::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `comp::SBaseRef::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | SBaseRef.ELEMENT_NAME | `sbml-object-identity` |
| `comp::SBaseRef::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | SBaseRef.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `comp::SBaseRef::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `comp::SBaseRef::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `comp::SBaseRef::XSI_TYPE` | associatedconstant (SbmlObject) | bound | SBaseRef.XSI_TYPE | `sbml-object-identity` |
| `comp::SBaseRef::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `comp::SBaseRef::annotation` | method (SBase) | bound | SBaseRef.annotation | `trait-accessor` |
| `comp::SBaseRef::borrow` | method (Borrow) | not bound | - | `standard` |
| `comp::SBaseRef::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `comp::SBaseRef::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `comp::SBaseRef::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `comp::SBaseRef::cbo_term` | method (SBase) | bound | SBaseRef.cbo_term | `trait-accessor` |
| `comp::SBaseRef::changed_maths` | method (SBase) | bound | SBaseRef.changed_maths | `trait-accessor` |
| `comp::SBaseRef::clone` | method (Clone) | not bound | - | `standard` |
| `comp::SBaseRef::clone_from` | method (Clone) | not bound | - | `standard` |
| `comp::SBaseRef::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `comp::SBaseRef::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `comp::SBaseRef::dimensions` | method (SBase) | bound | SBaseRef.dimensions | `trait-accessor` |
| `comp::SBaseRef::downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `comp::SBaseRef::element_names` | method (SbmlObject) | bound | SBaseRef.element_names | `sbml-object-identity` |
| `comp::SBaseRef::expected_tag_name` | method (XmlNamedSubtype) | not bound | - | `blanket-listing` |
| `comp::SBaseRef::fmt` | method (Debug) | not bound | - | `standard` |
| `comp::SBaseRef::from` | method (From) | not bound | - | `standard` |
| `comp::SBaseRef::id` | method (SBase) | bound | SBaseRef.id | `trait-accessor` |
| `comp::SBaseRef::id_ref` | method | bound | SBaseRef.id_ref | `property` |
| `comp::SBaseRef::indices` | method (SBase) | bound | SBaseRef.indices | `trait-accessor` |
| `comp::SBaseRef::into` | method (Into) | not bound | - | `standard` |
| `comp::SBaseRef::is_element` | method (SbmlObject) | bound | SBaseRef.is_element | `sbml-object-identity` |
| `comp::SBaseRef::is_instance` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `comp::SBaseRef::matches_element` | method (SbmlObject) | bound | SBaseRef.matches_element | `sbml-object-identity` |
| `comp::SBaseRef::meta_id` | method (SBase) | bound | SBaseRef.meta_id | `trait-accessor` |
| `comp::SBaseRef::meta_id_ref` | method | bound | SBaseRef.meta_id_ref | `property` |
| `comp::SBaseRef::name` | method (SBase) | bound | SBaseRef.name | `trait-accessor` |
| `comp::SBaseRef::new` | method | bound | SBaseRef.new | `constructor` |
| `comp::SBaseRef::new_empty` | method | bound | SBaseRef.new_empty | `constructor` |
| `comp::SBaseRef::notes` | method (SBase) | bound | SBaseRef.notes | `trait-accessor` |
| `comp::SBaseRef::port_ref` | method | bound | SBaseRef.port_ref | `property` |
| `comp::SBaseRef::replaced_by` | method (SBase) | bound | SBaseRef.replaced_by | `trait-accessor` |
| `comp::SBaseRef::replaced_elements` | method (SBase) | bound | SBaseRef.replaced_elements | `trait-accessor` |
| `comp::SBaseRef::s_base_ref` | method | bound | SBaseRef.s_base_ref; SBaseRef.create_s_base_ref | `child` |
| `comp::SBaseRef::sbml_root` | method (SBase) | bound | SBaseRef.sbml_root | `sbase` |
| `comp::SBaseRef::sbo_term` | method (SBase) | bound | SBaseRef.sbo_term | `trait-accessor` |
| `comp::SBaseRef::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `comp::SBaseRef::try_downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `comp::SBaseRef::try_from` | method (TryFrom) | not bound | - | `standard` |
| `comp::SBaseRef::try_from_element` | method (SbmlObject) | bound | SBaseRef.try_from_element | `sbml-object-identity` |
| `comp::SBaseRef::try_into` | method (TryInto) | not bound | - | `standard` |
| `comp::SBaseRef::type_id` | method (Any) | not bound | - | `standard` |
| `comp::SBaseRef::uncertainties` | method (SBase) | bound | SBaseRef.uncertainties | `trait-accessor` |
| `comp::SBaseRef::uncertainty` | method (SBase) | bound | SBaseRef.uncertainty | `trait-accessor` |
| `comp::SBaseRef::unit_ref` | method | bound | SBaseRef.unit_ref | `property` |
| `comp::SBaseRef::xml_element` | method (XmlWrapper) | bound | SBaseRef.element | `xml-wrapper` |
| `comp::Submodel` | struct | bound | Submodel | `wrapper-type` |
| `comp::Submodel::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `comp::Submodel::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Submodel.ELEMENT_NAME | `sbml-object-identity` |
| `comp::Submodel::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Submodel.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `comp::Submodel::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `comp::Submodel::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `comp::Submodel::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Submodel.XSI_TYPE | `sbml-object-identity` |
| `comp::Submodel::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `comp::Submodel::annotation` | method (SBase) | bound | Submodel.annotation | `trait-accessor` |
| `comp::Submodel::borrow` | method (Borrow) | not bound | - | `standard` |
| `comp::Submodel::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `comp::Submodel::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `comp::Submodel::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `comp::Submodel::cbo_term` | method (SBase) | bound | Submodel.cbo_term | `trait-accessor` |
| `comp::Submodel::changed_maths` | method (SBase) | bound | Submodel.changed_maths | `trait-accessor` |
| `comp::Submodel::clone` | method (Clone) | not bound | - | `standard` |
| `comp::Submodel::clone_from` | method (Clone) | not bound | - | `standard` |
| `comp::Submodel::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `comp::Submodel::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `comp::Submodel::deletions` | method | bound | Submodel.deletions; Submodel.create_deletions | `child` |
| `comp::Submodel::dimensions` | method (SBase) | bound | Submodel.dimensions | `trait-accessor` |
| `comp::Submodel::element_names` | method (SbmlObject) | bound | Submodel.element_names | `sbml-object-identity` |
| `comp::Submodel::extent_conversion_factor` | method | bound | Submodel.extent_conversion_factor | `property` |
| `comp::Submodel::fmt` | method (Debug) | not bound | - | `standard` |
| `comp::Submodel::from` | method (From) | not bound | - | `standard` |
| `comp::Submodel::id` | method | bound | Submodel.id | `property` |
| `comp::Submodel::indices` | method (SBase) | bound | Submodel.indices | `trait-accessor` |
| `comp::Submodel::into` | method (Into) | not bound | - | `standard` |
| `comp::Submodel::is_element` | method (SbmlObject) | bound | Submodel.is_element | `sbml-object-identity` |
| `comp::Submodel::matches_element` | method (SbmlObject) | bound | Submodel.matches_element | `sbml-object-identity` |
| `comp::Submodel::meta_id` | method (SBase) | bound | Submodel.meta_id | `trait-accessor` |
| `comp::Submodel::model_ref` | method | bound | Submodel.model_ref | `property` |
| `comp::Submodel::name` | method | bound | Submodel.name | `property` |
| `comp::Submodel::new` | method | bound | Submodel.new | `constructor` |
| `comp::Submodel::new_empty` | method | bound | Submodel.new_empty | `constructor` |
| `comp::Submodel::notes` | method (SBase) | bound | Submodel.notes | `trait-accessor` |
| `comp::Submodel::replaced_by` | method (SBase) | bound | Submodel.replaced_by | `trait-accessor` |
| `comp::Submodel::replaced_elements` | method (SBase) | bound | Submodel.replaced_elements | `trait-accessor` |
| `comp::Submodel::sbml_root` | method (SBase) | bound | Submodel.sbml_root | `sbase` |
| `comp::Submodel::sbo_term` | method (SBase) | bound | Submodel.sbo_term | `trait-accessor` |
| `comp::Submodel::time_conversion_factor` | method | bound | Submodel.time_conversion_factor | `property` |
| `comp::Submodel::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `comp::Submodel::try_from` | method (TryFrom) | not bound | - | `standard` |
| `comp::Submodel::try_from_element` | method (SbmlObject) | bound | Submodel.try_from_element | `sbml-object-identity` |
| `comp::Submodel::try_into` | method (TryInto) | not bound | - | `standard` |
| `comp::Submodel::type_id` | method (Any) | not bound | - | `standard` |
| `comp::Submodel::uncertainties` | method (SBase) | bound | Submodel.uncertainties | `trait-accessor` |
| `comp::Submodel::uncertainty` | method (SBase) | bound | Submodel.uncertainty | `trait-accessor` |
| `comp::Submodel::xml_element` | method (XmlWrapper) | bound | Submodel.element | `xml-wrapper` |
| `constraint::And` | struct | bound | And | `wrapper-type` |
| `constraint::And::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `constraint::And::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | And.ELEMENT_NAME | `sbml-object-identity` |
| `constraint::And::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | And.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `constraint::And::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `constraint::And::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `constraint::And::XSI_TYPE` | associatedconstant (SbmlObject) | bound | And.XSI_TYPE | `sbml-object-identity` |
| `constraint::And::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `constraint::And::annotation` | method (SBase) | bound | And.annotation | `trait-accessor` |
| `constraint::And::associations` | method | bound | And.associations | `wrapper-accessor` |
| `constraint::And::borrow` | method (Borrow) | not bound | - | `standard` |
| `constraint::And::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `constraint::And::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `constraint::And::cast_from_super` | method (XmlSubtype) | bound | And.cast_from_super | `subtype-cast` |
| `constraint::And::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `constraint::And::cbo_term` | method (SBase) | bound | And.cbo_term | `trait-accessor` |
| `constraint::And::changed_maths` | method (SBase) | bound | And.changed_maths | `trait-accessor` |
| `constraint::And::clone` | method (Clone) | not bound | - | `standard` |
| `constraint::And::clone_from` | method (Clone) | not bound | - | `standard` |
| `constraint::And::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `constraint::And::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `constraint::And::dimensions` | method (SBase) | bound | And.dimensions | `trait-accessor` |
| `constraint::And::element_names` | method (SbmlObject) | bound | And.element_names | `sbml-object-identity` |
| `constraint::And::expected_tag_name` | method (XmlNamedSubtype) | bound | And.expected_tag_name | `subtype-cast` |
| `constraint::And::fmt` | method (Debug) | not bound | - | `standard` |
| `constraint::And::from` | method (From) | not bound | - | `standard` |
| `constraint::And::id` | method (SBase) | bound | And.id | `trait-accessor` |
| `constraint::And::indices` | method (SBase) | bound | And.indices | `trait-accessor` |
| `constraint::And::into` | method (Into) | not bound | - | `standard` |
| `constraint::And::is_element` | method (SbmlObject) | bound | And.is_element | `sbml-object-identity` |
| `constraint::And::matches_element` | method (SbmlObject) | bound | And.matches_element | `sbml-object-identity` |
| `constraint::And::meta_id` | method (SBase) | bound | And.meta_id | `trait-accessor` |
| `constraint::And::name` | method (SBase) | bound | And.name | `trait-accessor` |
| `constraint::And::new_empty` | method | bound | And.new_empty | `constructor` |
| `constraint::And::notes` | method (SBase) | bound | And.notes | `trait-accessor` |
| `constraint::And::replaced_by` | method (SBase) | bound | And.replaced_by | `trait-accessor` |
| `constraint::And::replaced_elements` | method (SBase) | bound | And.replaced_elements | `trait-accessor` |
| `constraint::And::sbml_root` | method (SBase) | bound | And.sbml_root | `sbase` |
| `constraint::And::sbo_term` | method (SBase) | bound | And.sbo_term | `trait-accessor` |
| `constraint::And::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `constraint::And::try_cast_from_super` | method (XmlSubtype) | bound | And.try_cast_from_super | `subtype-cast` |
| `constraint::And::try_from` | method (TryFrom) | not bound | - | `standard` |
| `constraint::And::try_from_element` | method (SbmlObject) | bound | And.try_from_element | `sbml-object-identity` |
| `constraint::And::try_into` | method (TryInto) | not bound | - | `standard` |
| `constraint::And::type_id` | method (Any) | not bound | - | `standard` |
| `constraint::And::uncertainties` | method (SBase) | bound | And.uncertainties | `trait-accessor` |
| `constraint::And::uncertainty` | method (SBase) | bound | And.uncertainty | `trait-accessor` |
| `constraint::And::upcast` | method (XmlSubtype) | bound | And.upcast | `subtype-cast` |
| `constraint::And::xml_element` | method (XmlWrapper) | bound | And.element | `xml-wrapper` |
| `constraint::Association` | struct | bound | Association | `wrapper-type` |
| `constraint::Association::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `constraint::Association::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Association.ELEMENT_NAME | `sbml-object-identity` |
| `constraint::Association::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Association.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `constraint::Association::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `constraint::Association::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `constraint::Association::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Association.XSI_TYPE | `sbml-object-identity` |
| `constraint::Association::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `constraint::Association::annotation` | method (SBase) | bound | Association.annotation | `trait-accessor` |
| `constraint::Association::borrow` | method (Borrow) | not bound | - | `standard` |
| `constraint::Association::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `constraint::Association::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `constraint::Association::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `constraint::Association::cbo_term` | method (SBase) | bound | Association.cbo_term | `trait-accessor` |
| `constraint::Association::changed_maths` | method (SBase) | bound | Association.changed_maths | `trait-accessor` |
| `constraint::Association::clone` | method (Clone) | not bound | - | `standard` |
| `constraint::Association::clone_from` | method (Clone) | not bound | - | `standard` |
| `constraint::Association::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `constraint::Association::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `constraint::Association::dimensions` | method (SBase) | bound | Association.dimensions | `trait-accessor` |
| `constraint::Association::downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `constraint::Association::element_names` | method (SbmlObject) | bound | Association.element_names | `sbml-object-identity` |
| `constraint::Association::expected_tag_name` | method (XmlNamedSubtype) | not bound | - | `blanket-listing` |
| `constraint::Association::fmt` | method (Debug) | not bound | - | `standard` |
| `constraint::Association::from` | method (From) | not bound | - | `standard` |
| `constraint::Association::id` | method (SBase) | bound | Association.id | `trait-accessor` |
| `constraint::Association::indices` | method (SBase) | bound | Association.indices | `trait-accessor` |
| `constraint::Association::into` | method (Into) | not bound | - | `standard` |
| `constraint::Association::is_element` | method (SbmlObject) | bound | Association.is_element | `sbml-object-identity` |
| `constraint::Association::is_instance` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `constraint::Association::matches_element` | method (SbmlObject) | bound | Association.matches_element | `sbml-object-identity` |
| `constraint::Association::meta_id` | method (SBase) | bound | Association.meta_id | `trait-accessor` |
| `constraint::Association::name` | method (SBase) | bound | Association.name | `trait-accessor` |
| `constraint::Association::notes` | method (SBase) | bound | Association.notes | `trait-accessor` |
| `constraint::Association::replaced_by` | method (SBase) | bound | Association.replaced_by | `trait-accessor` |
| `constraint::Association::replaced_elements` | method (SBase) | bound | Association.replaced_elements | `trait-accessor` |
| `constraint::Association::sbml_root` | method (SBase) | bound | Association.sbml_root | `sbase` |
| `constraint::Association::sbo_term` | method (SBase) | bound | Association.sbo_term | `trait-accessor` |
| `constraint::Association::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `constraint::Association::try_downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `constraint::Association::try_from` | method (TryFrom) | not bound | - | `standard` |
| `constraint::Association::try_from_element` | method (SbmlObject) | bound | Association.try_from_element | `sbml-object-identity` |
| `constraint::Association::try_into` | method (TryInto) | not bound | - | `standard` |
| `constraint::Association::type_id` | method (Any) | not bound | - | `standard` |
| `constraint::Association::uncertainties` | method (SBase) | bound | Association.uncertainties | `trait-accessor` |
| `constraint::Association::uncertainty` | method (SBase) | bound | Association.uncertainty | `trait-accessor` |
| `constraint::Association::xml_element` | method (XmlWrapper) | bound | Association.element | `xml-wrapper` |
| `constraint::FbcReaction` | struct | bound | FbcReaction | `wrapper-type` |
| `constraint::FbcReaction::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `constraint::FbcReaction::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | FbcReaction.ELEMENT_NAME | `sbml-object-identity` |
| `constraint::FbcReaction::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | FbcReaction.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `constraint::FbcReaction::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `constraint::FbcReaction::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `constraint::FbcReaction::XSI_TYPE` | associatedconstant (SbmlObject) | bound | FbcReaction.XSI_TYPE | `sbml-object-identity` |
| `constraint::FbcReaction::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `constraint::FbcReaction::annotation` | method (SBase) | bound | FbcReaction.annotation | `trait-accessor` |
| `constraint::FbcReaction::borrow` | method (Borrow) | not bound | - | `standard` |
| `constraint::FbcReaction::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `constraint::FbcReaction::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `constraint::FbcReaction::cast_from_super` | method (XmlSubtype) | bound | FbcReaction.cast_from_super | `subtype-cast` |
| `constraint::FbcReaction::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `constraint::FbcReaction::cbo_term` | method (SBase) | bound | FbcReaction.cbo_term | `trait-accessor` |
| `constraint::FbcReaction::changed_maths` | method (SBase) | bound | FbcReaction.changed_maths | `trait-accessor` |
| `constraint::FbcReaction::clone` | method (Clone) | not bound | - | `standard` |
| `constraint::FbcReaction::clone_from` | method (Clone) | not bound | - | `standard` |
| `constraint::FbcReaction::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `constraint::FbcReaction::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `constraint::FbcReaction::dimensions` | method (SBase) | bound | FbcReaction.dimensions | `trait-accessor` |
| `constraint::FbcReaction::element_names` | method (SbmlObject) | bound | FbcReaction.element_names | `sbml-object-identity` |
| `constraint::FbcReaction::expected_tag_name` | method (XmlNamedSubtype) | bound | FbcReaction.expected_tag_name | `subtype-cast` |
| `constraint::FbcReaction::fmt` | method (Debug) | not bound | - | `standard` |
| `constraint::FbcReaction::from` | method (From) | not bound | - | `standard` |
| `constraint::FbcReaction::gene_product_association` | method | bound | FbcReaction.gene_product_association; FbcReaction.create_gene_product_association | `child` |
| `constraint::FbcReaction::id` | method (SBase) | bound | FbcReaction.id | `trait-accessor` |
| `constraint::FbcReaction::indices` | method (SBase) | bound | FbcReaction.indices | `trait-accessor` |
| `constraint::FbcReaction::into` | method (Into) | not bound | - | `standard` |
| `constraint::FbcReaction::is_element` | method (SbmlObject) | bound | FbcReaction.is_element | `sbml-object-identity` |
| `constraint::FbcReaction::lower_flux_bound` | method | bound | FbcReaction.lower_flux_bound | `property` |
| `constraint::FbcReaction::matches_element` | method (SbmlObject) | bound | FbcReaction.matches_element | `sbml-object-identity` |
| `constraint::FbcReaction::meta_id` | method (SBase) | bound | FbcReaction.meta_id | `trait-accessor` |
| `constraint::FbcReaction::name` | method (SBase) | bound | FbcReaction.name | `trait-accessor` |
| `constraint::FbcReaction::new_empty` | method | bound | FbcReaction.new_empty | `constructor` |
| `constraint::FbcReaction::notes` | method (SBase) | bound | FbcReaction.notes | `trait-accessor` |
| `constraint::FbcReaction::replaced_by` | method (SBase) | bound | FbcReaction.replaced_by | `trait-accessor` |
| `constraint::FbcReaction::replaced_elements` | method (SBase) | bound | FbcReaction.replaced_elements | `trait-accessor` |
| `constraint::FbcReaction::sbml_root` | method (SBase) | bound | FbcReaction.sbml_root | `sbase` |
| `constraint::FbcReaction::sbo_term` | method (SBase) | bound | FbcReaction.sbo_term | `trait-accessor` |
| `constraint::FbcReaction::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `constraint::FbcReaction::try_cast_from_super` | method (XmlSubtype) | bound | FbcReaction.try_cast_from_super | `subtype-cast` |
| `constraint::FbcReaction::try_from` | method (TryFrom) | not bound | - | `standard` |
| `constraint::FbcReaction::try_from_element` | method (SbmlObject) | bound | FbcReaction.try_from_element | `sbml-object-identity` |
| `constraint::FbcReaction::try_into` | method (TryInto) | not bound | - | `standard` |
| `constraint::FbcReaction::type_id` | method (Any) | not bound | - | `standard` |
| `constraint::FbcReaction::uncertainties` | method (SBase) | bound | FbcReaction.uncertainties | `trait-accessor` |
| `constraint::FbcReaction::uncertainty` | method (SBase) | bound | FbcReaction.uncertainty | `trait-accessor` |
| `constraint::FbcReaction::upcast` | method (XmlSubtype) | bound | FbcReaction.upcast | `subtype-cast` |
| `constraint::FbcReaction::upper_flux_bound` | method | bound | FbcReaction.upper_flux_bound | `property` |
| `constraint::FbcReaction::xml_element` | method (XmlWrapper) | bound | FbcReaction.element | `xml-wrapper` |
| `constraint::FbcSpecies` | struct | bound | FbcSpecies | `wrapper-type` |
| `constraint::FbcSpecies::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `constraint::FbcSpecies::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | FbcSpecies.ELEMENT_NAME | `sbml-object-identity` |
| `constraint::FbcSpecies::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | FbcSpecies.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `constraint::FbcSpecies::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `constraint::FbcSpecies::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `constraint::FbcSpecies::XSI_TYPE` | associatedconstant (SbmlObject) | bound | FbcSpecies.XSI_TYPE | `sbml-object-identity` |
| `constraint::FbcSpecies::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `constraint::FbcSpecies::annotation` | method (SBase) | bound | FbcSpecies.annotation | `trait-accessor` |
| `constraint::FbcSpecies::borrow` | method (Borrow) | not bound | - | `standard` |
| `constraint::FbcSpecies::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `constraint::FbcSpecies::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `constraint::FbcSpecies::cast_from_super` | method (XmlSubtype) | bound | FbcSpecies.cast_from_super | `subtype-cast` |
| `constraint::FbcSpecies::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `constraint::FbcSpecies::cbo_term` | method (SBase) | bound | FbcSpecies.cbo_term | `trait-accessor` |
| `constraint::FbcSpecies::changed_maths` | method (SBase) | bound | FbcSpecies.changed_maths | `trait-accessor` |
| `constraint::FbcSpecies::charge` | method | bound | FbcSpecies.charge | `property` |
| `constraint::FbcSpecies::clone` | method (Clone) | not bound | - | `standard` |
| `constraint::FbcSpecies::clone_from` | method (Clone) | not bound | - | `standard` |
| `constraint::FbcSpecies::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `constraint::FbcSpecies::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `constraint::FbcSpecies::dimensions` | method (SBase) | bound | FbcSpecies.dimensions | `trait-accessor` |
| `constraint::FbcSpecies::element_names` | method (SbmlObject) | bound | FbcSpecies.element_names | `sbml-object-identity` |
| `constraint::FbcSpecies::expected_tag_name` | method (XmlNamedSubtype) | bound | FbcSpecies.expected_tag_name | `subtype-cast` |
| `constraint::FbcSpecies::fmt` | method (Debug) | not bound | - | `standard` |
| `constraint::FbcSpecies::formula` | method | bound | FbcSpecies.formula | `property` |
| `constraint::FbcSpecies::from` | method (From) | not bound | - | `standard` |
| `constraint::FbcSpecies::id` | method (SBase) | bound | FbcSpecies.id | `trait-accessor` |
| `constraint::FbcSpecies::indices` | method (SBase) | bound | FbcSpecies.indices | `trait-accessor` |
| `constraint::FbcSpecies::into` | method (Into) | not bound | - | `standard` |
| `constraint::FbcSpecies::is_element` | method (SbmlObject) | bound | FbcSpecies.is_element | `sbml-object-identity` |
| `constraint::FbcSpecies::matches_element` | method (SbmlObject) | bound | FbcSpecies.matches_element | `sbml-object-identity` |
| `constraint::FbcSpecies::meta_id` | method (SBase) | bound | FbcSpecies.meta_id | `trait-accessor` |
| `constraint::FbcSpecies::name` | method (SBase) | bound | FbcSpecies.name | `trait-accessor` |
| `constraint::FbcSpecies::new_empty` | method | bound | FbcSpecies.new_empty | `constructor` |
| `constraint::FbcSpecies::notes` | method (SBase) | bound | FbcSpecies.notes | `trait-accessor` |
| `constraint::FbcSpecies::replaced_by` | method (SBase) | bound | FbcSpecies.replaced_by | `trait-accessor` |
| `constraint::FbcSpecies::replaced_elements` | method (SBase) | bound | FbcSpecies.replaced_elements | `trait-accessor` |
| `constraint::FbcSpecies::sbml_root` | method (SBase) | bound | FbcSpecies.sbml_root | `sbase` |
| `constraint::FbcSpecies::sbo_term` | method (SBase) | bound | FbcSpecies.sbo_term | `trait-accessor` |
| `constraint::FbcSpecies::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `constraint::FbcSpecies::try_cast_from_super` | method (XmlSubtype) | bound | FbcSpecies.try_cast_from_super | `subtype-cast` |
| `constraint::FbcSpecies::try_from` | method (TryFrom) | not bound | - | `standard` |
| `constraint::FbcSpecies::try_from_element` | method (SbmlObject) | bound | FbcSpecies.try_from_element | `sbml-object-identity` |
| `constraint::FbcSpecies::try_into` | method (TryInto) | not bound | - | `standard` |
| `constraint::FbcSpecies::type_id` | method (Any) | not bound | - | `standard` |
| `constraint::FbcSpecies::uncertainties` | method (SBase) | bound | FbcSpecies.uncertainties | `trait-accessor` |
| `constraint::FbcSpecies::uncertainty` | method (SBase) | bound | FbcSpecies.uncertainty | `trait-accessor` |
| `constraint::FbcSpecies::upcast` | method (XmlSubtype) | bound | FbcSpecies.upcast | `subtype-cast` |
| `constraint::FbcSpecies::xml_element` | method (XmlWrapper) | bound | FbcSpecies.element | `xml-wrapper` |
| `constraint::FbcType` | enum | bound | FbcType | `value-enum` |
| `constraint::FbcType::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `constraint::FbcType::Maximize` | variant | bound | FbcType.MAXIMIZE | `enum-variant` |
| `constraint::FbcType::Minimize` | variant | bound | FbcType.MINIMIZE | `enum-variant` |
| `constraint::FbcType::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `constraint::FbcType::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `constraint::FbcType::borrow` | method (Borrow) | not bound | - | `standard` |
| `constraint::FbcType::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `constraint::FbcType::clone` | method (Clone) | not bound | - | `standard` |
| `constraint::FbcType::clone_from` | method (Clone) | not bound | - | `standard` |
| `constraint::FbcType::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `constraint::FbcType::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `constraint::FbcType::eq` | method (PartialEq) | not bound | - | `standard` |
| `constraint::FbcType::fmt` | method (Debug) | not bound | - | `standard` |
| `constraint::FbcType::from` | method (From) | not bound | - | `standard` |
| `constraint::FbcType::into` | method (Into) | not bound | - | `standard` |
| `constraint::FbcType::ne` | method (PartialEq) | not bound | - | `standard` |
| `constraint::FbcType::set` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `constraint::FbcType::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `constraint::FbcType::to_string` | method (ToString) | not bound | - | `standard` |
| `constraint::FbcType::trims_whitespace` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `constraint::FbcType::try_from` | method (TryFrom) | not bound | - | `standard` |
| `constraint::FbcType::try_get` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `constraint::FbcType::try_into` | method (TryInto) | not bound | - | `standard` |
| `constraint::FbcType::type_id` | method (Any) | not bound | - | `standard` |
| `constraint::FluxObjective` | struct | bound | FluxObjective | `wrapper-type` |
| `constraint::FluxObjective::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `constraint::FluxObjective::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | FluxObjective.ELEMENT_NAME | `sbml-object-identity` |
| `constraint::FluxObjective::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | FluxObjective.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `constraint::FluxObjective::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `constraint::FluxObjective::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `constraint::FluxObjective::XSI_TYPE` | associatedconstant (SbmlObject) | bound | FluxObjective.XSI_TYPE | `sbml-object-identity` |
| `constraint::FluxObjective::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `constraint::FluxObjective::annotation` | method (SBase) | bound | FluxObjective.annotation | `trait-accessor` |
| `constraint::FluxObjective::borrow` | method (Borrow) | not bound | - | `standard` |
| `constraint::FluxObjective::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `constraint::FluxObjective::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `constraint::FluxObjective::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `constraint::FluxObjective::cbo_term` | method (SBase) | bound | FluxObjective.cbo_term | `trait-accessor` |
| `constraint::FluxObjective::changed_maths` | method (SBase) | bound | FluxObjective.changed_maths | `trait-accessor` |
| `constraint::FluxObjective::clone` | method (Clone) | not bound | - | `standard` |
| `constraint::FluxObjective::clone_from` | method (Clone) | not bound | - | `standard` |
| `constraint::FluxObjective::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `constraint::FluxObjective::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `constraint::FluxObjective::coefficient` | method | bound | FluxObjective.coefficient | `property` |
| `constraint::FluxObjective::dimensions` | method (SBase) | bound | FluxObjective.dimensions | `trait-accessor` |
| `constraint::FluxObjective::element_names` | method (SbmlObject) | bound | FluxObjective.element_names | `sbml-object-identity` |
| `constraint::FluxObjective::fmt` | method (Debug) | not bound | - | `standard` |
| `constraint::FluxObjective::from` | method (From) | not bound | - | `standard` |
| `constraint::FluxObjective::id` | method | bound | FluxObjective.id | `property` |
| `constraint::FluxObjective::indices` | method (SBase) | bound | FluxObjective.indices | `trait-accessor` |
| `constraint::FluxObjective::into` | method (Into) | not bound | - | `standard` |
| `constraint::FluxObjective::is_element` | method (SbmlObject) | bound | FluxObjective.is_element | `sbml-object-identity` |
| `constraint::FluxObjective::matches_element` | method (SbmlObject) | bound | FluxObjective.matches_element | `sbml-object-identity` |
| `constraint::FluxObjective::meta_id` | method (SBase) | bound | FluxObjective.meta_id | `trait-accessor` |
| `constraint::FluxObjective::name` | method | bound | FluxObjective.name | `property` |
| `constraint::FluxObjective::new` | method | bound | FluxObjective.new | `constructor` |
| `constraint::FluxObjective::new_empty` | method | bound | FluxObjective.new_empty | `constructor` |
| `constraint::FluxObjective::notes` | method (SBase) | bound | FluxObjective.notes | `trait-accessor` |
| `constraint::FluxObjective::reaction` | method | bound | FluxObjective.reaction | `property` |
| `constraint::FluxObjective::replaced_by` | method (SBase) | bound | FluxObjective.replaced_by | `trait-accessor` |
| `constraint::FluxObjective::replaced_elements` | method (SBase) | bound | FluxObjective.replaced_elements | `trait-accessor` |
| `constraint::FluxObjective::sbml_root` | method (SBase) | bound | FluxObjective.sbml_root | `sbase` |
| `constraint::FluxObjective::sbo_term` | method (SBase) | bound | FluxObjective.sbo_term | `trait-accessor` |
| `constraint::FluxObjective::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `constraint::FluxObjective::try_from` | method (TryFrom) | not bound | - | `standard` |
| `constraint::FluxObjective::try_from_element` | method (SbmlObject) | bound | FluxObjective.try_from_element | `sbml-object-identity` |
| `constraint::FluxObjective::try_into` | method (TryInto) | not bound | - | `standard` |
| `constraint::FluxObjective::type_id` | method (Any) | not bound | - | `standard` |
| `constraint::FluxObjective::uncertainties` | method (SBase) | bound | FluxObjective.uncertainties | `trait-accessor` |
| `constraint::FluxObjective::uncertainty` | method (SBase) | bound | FluxObjective.uncertainty | `trait-accessor` |
| `constraint::FluxObjective::xml_element` | method (XmlWrapper) | bound | FluxObjective.element | `xml-wrapper` |
| `constraint::GeneProduct` | struct | bound | GeneProduct | `wrapper-type` |
| `constraint::GeneProduct::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `constraint::GeneProduct::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | GeneProduct.ELEMENT_NAME | `sbml-object-identity` |
| `constraint::GeneProduct::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | GeneProduct.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `constraint::GeneProduct::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `constraint::GeneProduct::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `constraint::GeneProduct::XSI_TYPE` | associatedconstant (SbmlObject) | bound | GeneProduct.XSI_TYPE | `sbml-object-identity` |
| `constraint::GeneProduct::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `constraint::GeneProduct::annotation` | method (SBase) | bound | GeneProduct.annotation | `trait-accessor` |
| `constraint::GeneProduct::associated_species` | method | bound | GeneProduct.associated_species | `property` |
| `constraint::GeneProduct::borrow` | method (Borrow) | not bound | - | `standard` |
| `constraint::GeneProduct::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `constraint::GeneProduct::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `constraint::GeneProduct::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `constraint::GeneProduct::cbo_term` | method (SBase) | bound | GeneProduct.cbo_term | `trait-accessor` |
| `constraint::GeneProduct::changed_maths` | method (SBase) | bound | GeneProduct.changed_maths | `trait-accessor` |
| `constraint::GeneProduct::clone` | method (Clone) | not bound | - | `standard` |
| `constraint::GeneProduct::clone_from` | method (Clone) | not bound | - | `standard` |
| `constraint::GeneProduct::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `constraint::GeneProduct::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `constraint::GeneProduct::dimensions` | method (SBase) | bound | GeneProduct.dimensions | `trait-accessor` |
| `constraint::GeneProduct::element_names` | method (SbmlObject) | bound | GeneProduct.element_names | `sbml-object-identity` |
| `constraint::GeneProduct::fmt` | method (Debug) | not bound | - | `standard` |
| `constraint::GeneProduct::from` | method (From) | not bound | - | `standard` |
| `constraint::GeneProduct::id` | method | bound | GeneProduct.id | `property` |
| `constraint::GeneProduct::indices` | method (SBase) | bound | GeneProduct.indices | `trait-accessor` |
| `constraint::GeneProduct::into` | method (Into) | not bound | - | `standard` |
| `constraint::GeneProduct::is_element` | method (SbmlObject) | bound | GeneProduct.is_element | `sbml-object-identity` |
| `constraint::GeneProduct::label` | method | bound | GeneProduct.label | `property` |
| `constraint::GeneProduct::matches_element` | method (SbmlObject) | bound | GeneProduct.matches_element | `sbml-object-identity` |
| `constraint::GeneProduct::meta_id` | method (SBase) | bound | GeneProduct.meta_id | `trait-accessor` |
| `constraint::GeneProduct::name` | method | bound | GeneProduct.name | `property` |
| `constraint::GeneProduct::new` | method | bound | GeneProduct.new | `constructor` |
| `constraint::GeneProduct::new_empty` | method | bound | GeneProduct.new_empty | `constructor` |
| `constraint::GeneProduct::notes` | method (SBase) | bound | GeneProduct.notes | `trait-accessor` |
| `constraint::GeneProduct::replaced_by` | method (SBase) | bound | GeneProduct.replaced_by | `trait-accessor` |
| `constraint::GeneProduct::replaced_elements` | method (SBase) | bound | GeneProduct.replaced_elements | `trait-accessor` |
| `constraint::GeneProduct::sbml_root` | method (SBase) | bound | GeneProduct.sbml_root | `sbase` |
| `constraint::GeneProduct::sbo_term` | method (SBase) | bound | GeneProduct.sbo_term | `trait-accessor` |
| `constraint::GeneProduct::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `constraint::GeneProduct::try_from` | method (TryFrom) | not bound | - | `standard` |
| `constraint::GeneProduct::try_from_element` | method (SbmlObject) | bound | GeneProduct.try_from_element | `sbml-object-identity` |
| `constraint::GeneProduct::try_into` | method (TryInto) | not bound | - | `standard` |
| `constraint::GeneProduct::type_id` | method (Any) | not bound | - | `standard` |
| `constraint::GeneProduct::uncertainties` | method (SBase) | bound | GeneProduct.uncertainties | `trait-accessor` |
| `constraint::GeneProduct::uncertainty` | method (SBase) | bound | GeneProduct.uncertainty | `trait-accessor` |
| `constraint::GeneProduct::xml_element` | method (XmlWrapper) | bound | GeneProduct.element | `xml-wrapper` |
| `constraint::GeneProductAssociation` | struct | bound | GeneProductAssociation | `wrapper-type` |
| `constraint::GeneProductAssociation::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `constraint::GeneProductAssociation::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | GeneProductAssociation.ELEMENT_NAME | `sbml-object-identity` |
| `constraint::GeneProductAssociation::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | GeneProductAssociation.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `constraint::GeneProductAssociation::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `constraint::GeneProductAssociation::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `constraint::GeneProductAssociation::XSI_TYPE` | associatedconstant (SbmlObject) | bound | GeneProductAssociation.XSI_TYPE | `sbml-object-identity` |
| `constraint::GeneProductAssociation::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `constraint::GeneProductAssociation::and` | method | bound | GeneProductAssociation.and; GeneProductAssociation.create_and | `child` |
| `constraint::GeneProductAssociation::annotation` | method (SBase) | bound | GeneProductAssociation.annotation | `trait-accessor` |
| `constraint::GeneProductAssociation::borrow` | method (Borrow) | not bound | - | `standard` |
| `constraint::GeneProductAssociation::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `constraint::GeneProductAssociation::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `constraint::GeneProductAssociation::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `constraint::GeneProductAssociation::cbo_term` | method (SBase) | bound | GeneProductAssociation.cbo_term | `trait-accessor` |
| `constraint::GeneProductAssociation::changed_maths` | method (SBase) | bound | GeneProductAssociation.changed_maths | `trait-accessor` |
| `constraint::GeneProductAssociation::clone` | method (Clone) | not bound | - | `standard` |
| `constraint::GeneProductAssociation::clone_from` | method (Clone) | not bound | - | `standard` |
| `constraint::GeneProductAssociation::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `constraint::GeneProductAssociation::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `constraint::GeneProductAssociation::dimensions` | method (SBase) | bound | GeneProductAssociation.dimensions | `trait-accessor` |
| `constraint::GeneProductAssociation::element_names` | method (SbmlObject) | bound | GeneProductAssociation.element_names | `sbml-object-identity` |
| `constraint::GeneProductAssociation::fmt` | method (Debug) | not bound | - | `standard` |
| `constraint::GeneProductAssociation::from` | method (From) | not bound | - | `standard` |
| `constraint::GeneProductAssociation::gene_product_ref` | method | bound | GeneProductAssociation.gene_product_ref; GeneProductAssociation.create_gene_product_ref | `child` |
| `constraint::GeneProductAssociation::id` | method | bound | GeneProductAssociation.id | `property` |
| `constraint::GeneProductAssociation::indices` | method (SBase) | bound | GeneProductAssociation.indices | `trait-accessor` |
| `constraint::GeneProductAssociation::into` | method (Into) | not bound | - | `standard` |
| `constraint::GeneProductAssociation::is_element` | method (SbmlObject) | bound | GeneProductAssociation.is_element | `sbml-object-identity` |
| `constraint::GeneProductAssociation::matches_element` | method (SbmlObject) | bound | GeneProductAssociation.matches_element | `sbml-object-identity` |
| `constraint::GeneProductAssociation::meta_id` | method (SBase) | bound | GeneProductAssociation.meta_id | `trait-accessor` |
| `constraint::GeneProductAssociation::name` | method | bound | GeneProductAssociation.name | `property` |
| `constraint::GeneProductAssociation::new_empty` | method | bound | GeneProductAssociation.new_empty | `constructor` |
| `constraint::GeneProductAssociation::notes` | method (SBase) | bound | GeneProductAssociation.notes | `trait-accessor` |
| `constraint::GeneProductAssociation::or` | method | bound | GeneProductAssociation.or; GeneProductAssociation.create_or | `child` |
| `constraint::GeneProductAssociation::replaced_by` | method (SBase) | bound | GeneProductAssociation.replaced_by | `trait-accessor` |
| `constraint::GeneProductAssociation::replaced_elements` | method (SBase) | bound | GeneProductAssociation.replaced_elements | `trait-accessor` |
| `constraint::GeneProductAssociation::sbml_root` | method (SBase) | bound | GeneProductAssociation.sbml_root | `sbase` |
| `constraint::GeneProductAssociation::sbo_term` | method (SBase) | bound | GeneProductAssociation.sbo_term | `trait-accessor` |
| `constraint::GeneProductAssociation::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `constraint::GeneProductAssociation::try_from` | method (TryFrom) | not bound | - | `standard` |
| `constraint::GeneProductAssociation::try_from_element` | method (SbmlObject) | bound | GeneProductAssociation.try_from_element | `sbml-object-identity` |
| `constraint::GeneProductAssociation::try_into` | method (TryInto) | not bound | - | `standard` |
| `constraint::GeneProductAssociation::type_id` | method (Any) | not bound | - | `standard` |
| `constraint::GeneProductAssociation::uncertainties` | method (SBase) | bound | GeneProductAssociation.uncertainties | `trait-accessor` |
| `constraint::GeneProductAssociation::uncertainty` | method (SBase) | bound | GeneProductAssociation.uncertainty | `trait-accessor` |
| `constraint::GeneProductAssociation::xml_element` | method (XmlWrapper) | bound | GeneProductAssociation.element | `xml-wrapper` |
| `constraint::GeneProductRef` | struct | bound | GeneProductRef | `wrapper-type` |
| `constraint::GeneProductRef::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `constraint::GeneProductRef::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | GeneProductRef.ELEMENT_NAME | `sbml-object-identity` |
| `constraint::GeneProductRef::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | GeneProductRef.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `constraint::GeneProductRef::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `constraint::GeneProductRef::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `constraint::GeneProductRef::XSI_TYPE` | associatedconstant (SbmlObject) | bound | GeneProductRef.XSI_TYPE | `sbml-object-identity` |
| `constraint::GeneProductRef::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `constraint::GeneProductRef::annotation` | method (SBase) | bound | GeneProductRef.annotation | `trait-accessor` |
| `constraint::GeneProductRef::borrow` | method (Borrow) | not bound | - | `standard` |
| `constraint::GeneProductRef::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `constraint::GeneProductRef::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `constraint::GeneProductRef::cast_from_super` | method (XmlSubtype) | bound | GeneProductRef.cast_from_super | `subtype-cast` |
| `constraint::GeneProductRef::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `constraint::GeneProductRef::cbo_term` | method (SBase) | bound | GeneProductRef.cbo_term | `trait-accessor` |
| `constraint::GeneProductRef::changed_maths` | method (SBase) | bound | GeneProductRef.changed_maths | `trait-accessor` |
| `constraint::GeneProductRef::clone` | method (Clone) | not bound | - | `standard` |
| `constraint::GeneProductRef::clone_from` | method (Clone) | not bound | - | `standard` |
| `constraint::GeneProductRef::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `constraint::GeneProductRef::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `constraint::GeneProductRef::dimensions` | method (SBase) | bound | GeneProductRef.dimensions | `trait-accessor` |
| `constraint::GeneProductRef::element_names` | method (SbmlObject) | bound | GeneProductRef.element_names | `sbml-object-identity` |
| `constraint::GeneProductRef::expected_tag_name` | method (XmlNamedSubtype) | bound | GeneProductRef.expected_tag_name | `subtype-cast` |
| `constraint::GeneProductRef::fmt` | method (Debug) | not bound | - | `standard` |
| `constraint::GeneProductRef::from` | method (From) | not bound | - | `standard` |
| `constraint::GeneProductRef::gene_product` | method | bound | GeneProductRef.gene_product | `property` |
| `constraint::GeneProductRef::id` | method | bound | GeneProductRef.id | `property` |
| `constraint::GeneProductRef::indices` | method (SBase) | bound | GeneProductRef.indices | `trait-accessor` |
| `constraint::GeneProductRef::into` | method (Into) | not bound | - | `standard` |
| `constraint::GeneProductRef::is_element` | method (SbmlObject) | bound | GeneProductRef.is_element | `sbml-object-identity` |
| `constraint::GeneProductRef::matches_element` | method (SbmlObject) | bound | GeneProductRef.matches_element | `sbml-object-identity` |
| `constraint::GeneProductRef::meta_id` | method (SBase) | bound | GeneProductRef.meta_id | `trait-accessor` |
| `constraint::GeneProductRef::name` | method | bound | GeneProductRef.name | `property` |
| `constraint::GeneProductRef::new` | method | bound | GeneProductRef.new | `constructor` |
| `constraint::GeneProductRef::new_empty` | method | bound | GeneProductRef.new_empty | `constructor` |
| `constraint::GeneProductRef::notes` | method (SBase) | bound | GeneProductRef.notes | `trait-accessor` |
| `constraint::GeneProductRef::replaced_by` | method (SBase) | bound | GeneProductRef.replaced_by | `trait-accessor` |
| `constraint::GeneProductRef::replaced_elements` | method (SBase) | bound | GeneProductRef.replaced_elements | `trait-accessor` |
| `constraint::GeneProductRef::sbml_root` | method (SBase) | bound | GeneProductRef.sbml_root | `sbase` |
| `constraint::GeneProductRef::sbo_term` | method (SBase) | bound | GeneProductRef.sbo_term | `trait-accessor` |
| `constraint::GeneProductRef::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `constraint::GeneProductRef::try_cast_from_super` | method (XmlSubtype) | bound | GeneProductRef.try_cast_from_super | `subtype-cast` |
| `constraint::GeneProductRef::try_from` | method (TryFrom) | not bound | - | `standard` |
| `constraint::GeneProductRef::try_from_element` | method (SbmlObject) | bound | GeneProductRef.try_from_element | `sbml-object-identity` |
| `constraint::GeneProductRef::try_into` | method (TryInto) | not bound | - | `standard` |
| `constraint::GeneProductRef::type_id` | method (Any) | not bound | - | `standard` |
| `constraint::GeneProductRef::uncertainties` | method (SBase) | bound | GeneProductRef.uncertainties | `trait-accessor` |
| `constraint::GeneProductRef::uncertainty` | method (SBase) | bound | GeneProductRef.uncertainty | `trait-accessor` |
| `constraint::GeneProductRef::upcast` | method (XmlSubtype) | bound | GeneProductRef.upcast | `subtype-cast` |
| `constraint::GeneProductRef::xml_element` | method (XmlWrapper) | bound | GeneProductRef.element | `xml-wrapper` |
| `constraint::Objective` | struct | bound | Objective | `wrapper-type` |
| `constraint::Objective::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `constraint::Objective::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Objective.ELEMENT_NAME | `sbml-object-identity` |
| `constraint::Objective::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Objective.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `constraint::Objective::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `constraint::Objective::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `constraint::Objective::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Objective.XSI_TYPE | `sbml-object-identity` |
| `constraint::Objective::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `constraint::Objective::annotation` | method (SBase) | bound | Objective.annotation | `trait-accessor` |
| `constraint::Objective::borrow` | method (Borrow) | not bound | - | `standard` |
| `constraint::Objective::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `constraint::Objective::bound_type` | method | bound | Objective.bound_type | `property` |
| `constraint::Objective::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `constraint::Objective::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `constraint::Objective::cbo_term` | method (SBase) | bound | Objective.cbo_term | `trait-accessor` |
| `constraint::Objective::changed_maths` | method (SBase) | bound | Objective.changed_maths | `trait-accessor` |
| `constraint::Objective::clone` | method (Clone) | not bound | - | `standard` |
| `constraint::Objective::clone_from` | method (Clone) | not bound | - | `standard` |
| `constraint::Objective::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `constraint::Objective::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `constraint::Objective::dimensions` | method (SBase) | bound | Objective.dimensions | `trait-accessor` |
| `constraint::Objective::element_names` | method (SbmlObject) | bound | Objective.element_names | `sbml-object-identity` |
| `constraint::Objective::flux_objectives` | method | bound | Objective.flux_objectives; Objective.create_flux_objectives | `child` |
| `constraint::Objective::fmt` | method (Debug) | not bound | - | `standard` |
| `constraint::Objective::from` | method (From) | not bound | - | `standard` |
| `constraint::Objective::id` | method | bound | Objective.id | `property` |
| `constraint::Objective::indices` | method (SBase) | bound | Objective.indices | `trait-accessor` |
| `constraint::Objective::into` | method (Into) | not bound | - | `standard` |
| `constraint::Objective::is_element` | method (SbmlObject) | bound | Objective.is_element | `sbml-object-identity` |
| `constraint::Objective::matches_element` | method (SbmlObject) | bound | Objective.matches_element | `sbml-object-identity` |
| `constraint::Objective::meta_id` | method (SBase) | bound | Objective.meta_id | `trait-accessor` |
| `constraint::Objective::name` | method | bound | Objective.name | `property` |
| `constraint::Objective::new` | method | bound | Objective.new | `constructor` |
| `constraint::Objective::new_empty` | method | bound | Objective.new_empty | `constructor` |
| `constraint::Objective::notes` | method (SBase) | bound | Objective.notes | `trait-accessor` |
| `constraint::Objective::replaced_by` | method (SBase) | bound | Objective.replaced_by | `trait-accessor` |
| `constraint::Objective::replaced_elements` | method (SBase) | bound | Objective.replaced_elements | `trait-accessor` |
| `constraint::Objective::sbml_root` | method (SBase) | bound | Objective.sbml_root | `sbase` |
| `constraint::Objective::sbo_term` | method (SBase) | bound | Objective.sbo_term | `trait-accessor` |
| `constraint::Objective::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `constraint::Objective::try_from` | method (TryFrom) | not bound | - | `standard` |
| `constraint::Objective::try_from_element` | method (SbmlObject) | bound | Objective.try_from_element | `sbml-object-identity` |
| `constraint::Objective::try_into` | method (TryInto) | not bound | - | `standard` |
| `constraint::Objective::type_id` | method (Any) | not bound | - | `standard` |
| `constraint::Objective::uncertainties` | method (SBase) | bound | Objective.uncertainties | `trait-accessor` |
| `constraint::Objective::uncertainty` | method (SBase) | bound | Objective.uncertainty | `trait-accessor` |
| `constraint::Objective::xml_element` | method (XmlWrapper) | bound | Objective.element | `xml-wrapper` |
| `constraint::Or` | struct | bound | Or | `wrapper-type` |
| `constraint::Or::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `constraint::Or::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Or.ELEMENT_NAME | `sbml-object-identity` |
| `constraint::Or::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Or.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `constraint::Or::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `constraint::Or::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `constraint::Or::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Or.XSI_TYPE | `sbml-object-identity` |
| `constraint::Or::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `constraint::Or::annotation` | method (SBase) | bound | Or.annotation | `trait-accessor` |
| `constraint::Or::associations` | method | bound | Or.associations | `wrapper-accessor` |
| `constraint::Or::borrow` | method (Borrow) | not bound | - | `standard` |
| `constraint::Or::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `constraint::Or::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `constraint::Or::cast_from_super` | method (XmlSubtype) | bound | Or.cast_from_super | `subtype-cast` |
| `constraint::Or::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `constraint::Or::cbo_term` | method (SBase) | bound | Or.cbo_term | `trait-accessor` |
| `constraint::Or::changed_maths` | method (SBase) | bound | Or.changed_maths | `trait-accessor` |
| `constraint::Or::clone` | method (Clone) | not bound | - | `standard` |
| `constraint::Or::clone_from` | method (Clone) | not bound | - | `standard` |
| `constraint::Or::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `constraint::Or::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `constraint::Or::dimensions` | method (SBase) | bound | Or.dimensions | `trait-accessor` |
| `constraint::Or::element_names` | method (SbmlObject) | bound | Or.element_names | `sbml-object-identity` |
| `constraint::Or::expected_tag_name` | method (XmlNamedSubtype) | bound | Or.expected_tag_name | `subtype-cast` |
| `constraint::Or::fmt` | method (Debug) | not bound | - | `standard` |
| `constraint::Or::from` | method (From) | not bound | - | `standard` |
| `constraint::Or::id` | method (SBase) | bound | Or.id | `trait-accessor` |
| `constraint::Or::indices` | method (SBase) | bound | Or.indices | `trait-accessor` |
| `constraint::Or::into` | method (Into) | not bound | - | `standard` |
| `constraint::Or::is_element` | method (SbmlObject) | bound | Or.is_element | `sbml-object-identity` |
| `constraint::Or::matches_element` | method (SbmlObject) | bound | Or.matches_element | `sbml-object-identity` |
| `constraint::Or::meta_id` | method (SBase) | bound | Or.meta_id | `trait-accessor` |
| `constraint::Or::name` | method (SBase) | bound | Or.name | `trait-accessor` |
| `constraint::Or::new_empty` | method | bound | Or.new_empty | `constructor` |
| `constraint::Or::notes` | method (SBase) | bound | Or.notes | `trait-accessor` |
| `constraint::Or::replaced_by` | method (SBase) | bound | Or.replaced_by | `trait-accessor` |
| `constraint::Or::replaced_elements` | method (SBase) | bound | Or.replaced_elements | `trait-accessor` |
| `constraint::Or::sbml_root` | method (SBase) | bound | Or.sbml_root | `sbase` |
| `constraint::Or::sbo_term` | method (SBase) | bound | Or.sbo_term | `trait-accessor` |
| `constraint::Or::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `constraint::Or::try_cast_from_super` | method (XmlSubtype) | bound | Or.try_cast_from_super | `subtype-cast` |
| `constraint::Or::try_from` | method (TryFrom) | not bound | - | `standard` |
| `constraint::Or::try_from_element` | method (SbmlObject) | bound | Or.try_from_element | `sbml-object-identity` |
| `constraint::Or::try_into` | method (TryInto) | not bound | - | `standard` |
| `constraint::Or::type_id` | method (Any) | not bound | - | `standard` |
| `constraint::Or::uncertainties` | method (SBase) | bound | Or.uncertainties | `trait-accessor` |
| `constraint::Or::uncertainty` | method (SBase) | bound | Or.uncertainty | `trait-accessor` |
| `constraint::Or::upcast` | method (XmlSubtype) | bound | Or.upcast | `subtype-cast` |
| `constraint::Or::xml_element` | method (XmlWrapper) | bound | Or.element | `xml-wrapper` |
| `core::AbstractRule` | struct | bound | AbstractRule | `wrapper-type` |
| `core::AbstractRule::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::AbstractRule::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | AbstractRule.ELEMENT_NAME | `sbml-object-identity` |
| `core::AbstractRule::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | AbstractRule.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::AbstractRule::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::AbstractRule::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::AbstractRule::XSI_TYPE` | associatedconstant (SbmlObject) | bound | AbstractRule.XSI_TYPE | `sbml-object-identity` |
| `core::AbstractRule::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::AbstractRule::annotation` | method (SBase) | bound | AbstractRule.annotation | `trait-accessor` |
| `core::AbstractRule::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::AbstractRule::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::AbstractRule::cast` | method | bound | AbstractRule.cast | `wrapper-accessor` |
| `core::AbstractRule::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::AbstractRule::cbo_term` | method (SBase) | bound | AbstractRule.cbo_term | `trait-accessor` |
| `core::AbstractRule::changed_maths` | method (SBase) | bound | AbstractRule.changed_maths | `trait-accessor` |
| `core::AbstractRule::clone` | method (Clone) | not bound | - | `standard` |
| `core::AbstractRule::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::AbstractRule::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::AbstractRule::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::AbstractRule::default` | method | not bound | - | `supertype-constructor` |
| `core::AbstractRule::dimensions` | method (SBase) | bound | AbstractRule.dimensions | `trait-accessor` |
| `core::AbstractRule::downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `core::AbstractRule::element_names` | method (SbmlObject) | bound | AbstractRule.element_names | `sbml-object-identity` |
| `core::AbstractRule::expected_tag_name` | method (XmlNamedSubtype) | not bound | - | `blanket-listing` |
| `core::AbstractRule::fmt` | method (Debug) | not bound | - | `standard` |
| `core::AbstractRule::from` | method (From) | not bound | - | `standard` |
| `core::AbstractRule::id` | method (SBase) | bound | AbstractRule.id | `trait-accessor` |
| `core::AbstractRule::indices` | method (SBase) | bound | AbstractRule.indices | `trait-accessor` |
| `core::AbstractRule::into` | method (Into) | not bound | - | `standard` |
| `core::AbstractRule::is_element` | method (SbmlObject) | bound | AbstractRule.is_element | `sbml-object-identity` |
| `core::AbstractRule::is_instance` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `core::AbstractRule::matches_element` | method (SbmlObject) | bound | AbstractRule.matches_element | `sbml-object-identity` |
| `core::AbstractRule::math` | method (Rule) | bound | AbstractRule.math | `trait-accessor` |
| `core::AbstractRule::math_node` | method (Rule) | bound | AbstractRule.math_node | `trait-accessor` |
| `core::AbstractRule::meta_id` | method (SBase) | bound | AbstractRule.meta_id | `trait-accessor` |
| `core::AbstractRule::name` | method (SBase) | bound | AbstractRule.name | `trait-accessor` |
| `core::AbstractRule::notes` | method (SBase) | bound | AbstractRule.notes | `trait-accessor` |
| `core::AbstractRule::replaced_by` | method (SBase) | bound | AbstractRule.replaced_by | `trait-accessor` |
| `core::AbstractRule::replaced_elements` | method (SBase) | bound | AbstractRule.replaced_elements | `trait-accessor` |
| `core::AbstractRule::sbml_root` | method (SBase) | bound | AbstractRule.sbml_root | `sbase` |
| `core::AbstractRule::sbo_term` | method (SBase) | bound | AbstractRule.sbo_term | `trait-accessor` |
| `core::AbstractRule::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::AbstractRule::try_downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `core::AbstractRule::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::AbstractRule::try_from_element` | method (SbmlObject) | bound | AbstractRule.try_from_element | `sbml-object-identity` |
| `core::AbstractRule::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::AbstractRule::type_id` | method (Any) | not bound | - | `standard` |
| `core::AbstractRule::uncertainties` | method (SBase) | bound | AbstractRule.uncertainties | `trait-accessor` |
| `core::AbstractRule::uncertainty` | method (SBase) | bound | AbstractRule.uncertainty | `trait-accessor` |
| `core::AbstractRule::xml_element` | method (XmlWrapper) | bound | AbstractRule.element | `xml-wrapper` |
| `core::AlgebraicRule` | struct | bound | AlgebraicRule | `wrapper-type` |
| `core::AlgebraicRule::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::AlgebraicRule::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | AlgebraicRule.ELEMENT_NAME | `sbml-object-identity` |
| `core::AlgebraicRule::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | AlgebraicRule.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::AlgebraicRule::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::AlgebraicRule::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::AlgebraicRule::XSI_TYPE` | associatedconstant (SbmlObject) | bound | AlgebraicRule.XSI_TYPE | `sbml-object-identity` |
| `core::AlgebraicRule::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::AlgebraicRule::annotation` | method (SBase) | bound | AlgebraicRule.annotation | `trait-accessor` |
| `core::AlgebraicRule::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::AlgebraicRule::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::AlgebraicRule::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::AlgebraicRule::cast_from_super` | method (XmlSubtype) | bound | AlgebraicRule.cast_from_super | `subtype-cast` |
| `core::AlgebraicRule::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::AlgebraicRule::cbo_term` | method (SBase) | bound | AlgebraicRule.cbo_term | `trait-accessor` |
| `core::AlgebraicRule::changed_maths` | method (SBase) | bound | AlgebraicRule.changed_maths | `trait-accessor` |
| `core::AlgebraicRule::clone` | method (Clone) | not bound | - | `standard` |
| `core::AlgebraicRule::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::AlgebraicRule::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::AlgebraicRule::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::AlgebraicRule::default` | method (XmlDefault) | bound | AlgebraicRule.default | `xml-default` |
| `core::AlgebraicRule::dimensions` | method (SBase) | bound | AlgebraicRule.dimensions | `trait-accessor` |
| `core::AlgebraicRule::element_names` | method (SbmlObject) | bound | AlgebraicRule.element_names | `sbml-object-identity` |
| `core::AlgebraicRule::expected_tag_name` | method (XmlNamedSubtype) | bound | AlgebraicRule.expected_tag_name | `subtype-cast` |
| `core::AlgebraicRule::fmt` | method (Debug) | not bound | - | `standard` |
| `core::AlgebraicRule::from` | method (From) | not bound | - | `standard` |
| `core::AlgebraicRule::id` | method (SBase) | bound | AlgebraicRule.id | `trait-accessor` |
| `core::AlgebraicRule::indices` | method (SBase) | bound | AlgebraicRule.indices | `trait-accessor` |
| `core::AlgebraicRule::into` | method (Into) | not bound | - | `standard` |
| `core::AlgebraicRule::is_element` | method (SbmlObject) | bound | AlgebraicRule.is_element | `sbml-object-identity` |
| `core::AlgebraicRule::matches_element` | method (SbmlObject) | bound | AlgebraicRule.matches_element | `sbml-object-identity` |
| `core::AlgebraicRule::math` | method (Rule) | bound | AlgebraicRule.math | `trait-accessor` |
| `core::AlgebraicRule::math_node` | method (Rule) | bound | AlgebraicRule.math_node | `trait-accessor` |
| `core::AlgebraicRule::meta_id` | method (SBase) | bound | AlgebraicRule.meta_id | `trait-accessor` |
| `core::AlgebraicRule::name` | method (SBase) | bound | AlgebraicRule.name | `trait-accessor` |
| `core::AlgebraicRule::new_empty` | method | bound | AlgebraicRule.new_empty | `constructor` |
| `core::AlgebraicRule::notes` | method (SBase) | bound | AlgebraicRule.notes | `trait-accessor` |
| `core::AlgebraicRule::replaced_by` | method (SBase) | bound | AlgebraicRule.replaced_by | `trait-accessor` |
| `core::AlgebraicRule::replaced_elements` | method (SBase) | bound | AlgebraicRule.replaced_elements | `trait-accessor` |
| `core::AlgebraicRule::sbml_root` | method (SBase) | bound | AlgebraicRule.sbml_root | `sbase` |
| `core::AlgebraicRule::sbo_term` | method (SBase) | bound | AlgebraicRule.sbo_term | `trait-accessor` |
| `core::AlgebraicRule::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::AlgebraicRule::try_cast_from_super` | method (XmlSubtype) | bound | AlgebraicRule.try_cast_from_super | `subtype-cast` |
| `core::AlgebraicRule::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::AlgebraicRule::try_from_element` | method (SbmlObject) | bound | AlgebraicRule.try_from_element | `sbml-object-identity` |
| `core::AlgebraicRule::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::AlgebraicRule::type_id` | method (Any) | not bound | - | `standard` |
| `core::AlgebraicRule::uncertainties` | method (SBase) | bound | AlgebraicRule.uncertainties | `trait-accessor` |
| `core::AlgebraicRule::uncertainty` | method (SBase) | bound | AlgebraicRule.uncertainty | `trait-accessor` |
| `core::AlgebraicRule::upcast` | method (XmlSubtype) | bound | AlgebraicRule.upcast | `subtype-cast` |
| `core::AlgebraicRule::xml_element` | method (XmlWrapper) | bound | AlgebraicRule.element | `xml-wrapper` |
| `core::AssignmentRule` | struct | bound | AssignmentRule | `wrapper-type` |
| `core::AssignmentRule::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::AssignmentRule::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | AssignmentRule.ELEMENT_NAME | `sbml-object-identity` |
| `core::AssignmentRule::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | AssignmentRule.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::AssignmentRule::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::AssignmentRule::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::AssignmentRule::XSI_TYPE` | associatedconstant (SbmlObject) | bound | AssignmentRule.XSI_TYPE | `sbml-object-identity` |
| `core::AssignmentRule::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::AssignmentRule::annotation` | method (SBase) | bound | AssignmentRule.annotation | `trait-accessor` |
| `core::AssignmentRule::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::AssignmentRule::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::AssignmentRule::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::AssignmentRule::cast_from_super` | method (XmlSubtype) | bound | AssignmentRule.cast_from_super | `subtype-cast` |
| `core::AssignmentRule::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::AssignmentRule::cbo_term` | method (SBase) | bound | AssignmentRule.cbo_term | `trait-accessor` |
| `core::AssignmentRule::changed_maths` | method (SBase) | bound | AssignmentRule.changed_maths | `trait-accessor` |
| `core::AssignmentRule::clone` | method (Clone) | not bound | - | `standard` |
| `core::AssignmentRule::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::AssignmentRule::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::AssignmentRule::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::AssignmentRule::dimensions` | method (SBase) | bound | AssignmentRule.dimensions | `trait-accessor` |
| `core::AssignmentRule::element_names` | method (SbmlObject) | bound | AssignmentRule.element_names | `sbml-object-identity` |
| `core::AssignmentRule::expected_tag_name` | method (XmlNamedSubtype) | bound | AssignmentRule.expected_tag_name | `subtype-cast` |
| `core::AssignmentRule::fmt` | method (Debug) | not bound | - | `standard` |
| `core::AssignmentRule::from` | method (From) | not bound | - | `standard` |
| `core::AssignmentRule::id` | method (SBase) | bound | AssignmentRule.id | `trait-accessor` |
| `core::AssignmentRule::indices` | method (SBase) | bound | AssignmentRule.indices | `trait-accessor` |
| `core::AssignmentRule::into` | method (Into) | not bound | - | `standard` |
| `core::AssignmentRule::is_element` | method (SbmlObject) | bound | AssignmentRule.is_element | `sbml-object-identity` |
| `core::AssignmentRule::matches_element` | method (SbmlObject) | bound | AssignmentRule.matches_element | `sbml-object-identity` |
| `core::AssignmentRule::math` | method (Rule) | bound | AssignmentRule.math | `trait-accessor` |
| `core::AssignmentRule::math_node` | method (Rule) | bound | AssignmentRule.math_node | `trait-accessor` |
| `core::AssignmentRule::meta_id` | method (SBase) | bound | AssignmentRule.meta_id | `trait-accessor` |
| `core::AssignmentRule::name` | method (SBase) | bound | AssignmentRule.name | `trait-accessor` |
| `core::AssignmentRule::new` | method | bound | AssignmentRule.new | `constructor` |
| `core::AssignmentRule::new_empty` | method | bound | AssignmentRule.new_empty | `constructor` |
| `core::AssignmentRule::notes` | method (SBase) | bound | AssignmentRule.notes | `trait-accessor` |
| `core::AssignmentRule::replaced_by` | method (SBase) | bound | AssignmentRule.replaced_by | `trait-accessor` |
| `core::AssignmentRule::replaced_elements` | method (SBase) | bound | AssignmentRule.replaced_elements | `trait-accessor` |
| `core::AssignmentRule::sbml_root` | method (SBase) | bound | AssignmentRule.sbml_root | `sbase` |
| `core::AssignmentRule::sbo_term` | method (SBase) | bound | AssignmentRule.sbo_term | `trait-accessor` |
| `core::AssignmentRule::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::AssignmentRule::try_cast_from_super` | method (XmlSubtype) | bound | AssignmentRule.try_cast_from_super | `subtype-cast` |
| `core::AssignmentRule::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::AssignmentRule::try_from_element` | method (SbmlObject) | bound | AssignmentRule.try_from_element | `sbml-object-identity` |
| `core::AssignmentRule::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::AssignmentRule::type_id` | method (Any) | not bound | - | `standard` |
| `core::AssignmentRule::uncertainties` | method (SBase) | bound | AssignmentRule.uncertainties | `trait-accessor` |
| `core::AssignmentRule::uncertainty` | method (SBase) | bound | AssignmentRule.uncertainty | `trait-accessor` |
| `core::AssignmentRule::upcast` | method (XmlSubtype) | bound | AssignmentRule.upcast | `subtype-cast` |
| `core::AssignmentRule::variable` | method | bound | AssignmentRule.variable | `property` |
| `core::AssignmentRule::xml_element` | method (XmlWrapper) | bound | AssignmentRule.element | `xml-wrapper` |
| `core::BaseUnit` | enum | bound | BaseUnit | `value-enum` |
| `core::BaseUnit::Ampere` | variant | bound | BaseUnit.AMPERE | `enum-variant` |
| `core::BaseUnit::Avogadro` | variant | bound | BaseUnit.AVOGADRO | `enum-variant` |
| `core::BaseUnit::Becquerel` | variant | bound | BaseUnit.BECQUEREL | `enum-variant` |
| `core::BaseUnit::Candela` | variant | bound | BaseUnit.CANDELA | `enum-variant` |
| `core::BaseUnit::Coulomb` | variant | bound | BaseUnit.COULOMB | `enum-variant` |
| `core::BaseUnit::Dimensionless` | variant | bound | BaseUnit.DIMENSIONLESS | `enum-variant` |
| `core::BaseUnit::Err` | associatedtype (FromStr) | not bound | - | `standard` |
| `core::BaseUnit::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::BaseUnit::Farad` | variant | bound | BaseUnit.FARAD | `enum-variant` |
| `core::BaseUnit::Gram` | variant | bound | BaseUnit.GRAM | `enum-variant` |
| `core::BaseUnit::Gray` | variant | bound | BaseUnit.GRAY | `enum-variant` |
| `core::BaseUnit::Henry` | variant | bound | BaseUnit.HENRY | `enum-variant` |
| `core::BaseUnit::Hertz` | variant | bound | BaseUnit.HERTZ | `enum-variant` |
| `core::BaseUnit::Item` | variant | bound | BaseUnit.ITEM | `enum-variant` |
| `core::BaseUnit::Joule` | variant | bound | BaseUnit.JOULE | `enum-variant` |
| `core::BaseUnit::Katal` | variant | bound | BaseUnit.KATAL | `enum-variant` |
| `core::BaseUnit::Kelvin` | variant | bound | BaseUnit.KELVIN | `enum-variant` |
| `core::BaseUnit::Kilogram` | variant | bound | BaseUnit.KILOGRAM | `enum-variant` |
| `core::BaseUnit::Litre` | variant | bound | BaseUnit.LITRE | `enum-variant` |
| `core::BaseUnit::Lumen` | variant | bound | BaseUnit.LUMEN | `enum-variant` |
| `core::BaseUnit::Lux` | variant | bound | BaseUnit.LUX | `enum-variant` |
| `core::BaseUnit::Metre` | variant | bound | BaseUnit.METRE | `enum-variant` |
| `core::BaseUnit::Mole` | variant | bound | BaseUnit.MOLE | `enum-variant` |
| `core::BaseUnit::Newton` | variant | bound | BaseUnit.NEWTON | `enum-variant` |
| `core::BaseUnit::Ohm` | variant | bound | BaseUnit.OHM | `enum-variant` |
| `core::BaseUnit::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::BaseUnit::Pascal` | variant | bound | BaseUnit.PASCAL | `enum-variant` |
| `core::BaseUnit::Radian` | variant | bound | BaseUnit.RADIAN | `enum-variant` |
| `core::BaseUnit::Second` | variant | bound | BaseUnit.SECOND | `enum-variant` |
| `core::BaseUnit::Siemens` | variant | bound | BaseUnit.SIEMENS | `enum-variant` |
| `core::BaseUnit::Sievert` | variant | bound | BaseUnit.SIEVERT | `enum-variant` |
| `core::BaseUnit::Steradian` | variant | bound | BaseUnit.STERADIAN | `enum-variant` |
| `core::BaseUnit::Tesla` | variant | bound | BaseUnit.TESLA | `enum-variant` |
| `core::BaseUnit::Volt` | variant | bound | BaseUnit.VOLT | `enum-variant` |
| `core::BaseUnit::Watt` | variant | bound | BaseUnit.WATT | `enum-variant` |
| `core::BaseUnit::Weber` | variant | bound | BaseUnit.WEBER | `enum-variant` |
| `core::BaseUnit::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::BaseUnit::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::BaseUnit::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::BaseUnit::clone` | method (Clone) | not bound | - | `standard` |
| `core::BaseUnit::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::BaseUnit::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::BaseUnit::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::BaseUnit::eq` | method (PartialEq) | not bound | - | `standard` |
| `core::BaseUnit::fmt` | method (Debug) | not bound | - | `standard` |
| `core::BaseUnit::from` | method (From) | not bound | - | `standard` |
| `core::BaseUnit::from_str` | method (FromStr) | not bound | - | `standard` |
| `core::BaseUnit::hash` | method (Hash) | not bound | - | `standard` |
| `core::BaseUnit::hash_slice` | method (Hash) | not bound | - | `standard` |
| `core::BaseUnit::into` | method (Into) | not bound | - | `standard` |
| `core::BaseUnit::ne` | method (PartialEq) | not bound | - | `standard` |
| `core::BaseUnit::set` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `core::BaseUnit::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::BaseUnit::to_string` | method (ToString) | not bound | - | `standard` |
| `core::BaseUnit::trims_whitespace` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `core::BaseUnit::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::BaseUnit::try_get` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `core::BaseUnit::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::BaseUnit::type_id` | method (Any) | not bound | - | `standard` |
| `core::Compartment` | struct | bound | Compartment | `wrapper-type` |
| `core::Compartment::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::Compartment::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Compartment.ELEMENT_NAME | `sbml-object-identity` |
| `core::Compartment::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Compartment.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::Compartment::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::Compartment::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::Compartment::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Compartment.XSI_TYPE | `sbml-object-identity` |
| `core::Compartment::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::Compartment::annotation` | method (SBase) | bound | Compartment.annotation | `trait-accessor` |
| `core::Compartment::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::Compartment::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::Compartment::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Compartment::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Compartment::cbo_term` | method (SBase) | bound | Compartment.cbo_term | `trait-accessor` |
| `core::Compartment::changed_maths` | method (SBase) | bound | Compartment.changed_maths | `trait-accessor` |
| `core::Compartment::clone` | method (Clone) | not bound | - | `standard` |
| `core::Compartment::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::Compartment::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::Compartment::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::Compartment::compartment_references` | method | bound | Compartment.compartment_references; Compartment.create_compartment_references | `child` |
| `core::Compartment::compartment_type` | method | bound | Compartment.compartment_type | `property` |
| `core::Compartment::constant` | method | bound | Compartment.constant | `property` |
| `core::Compartment::default` | method (XmlDefault) | bound | Compartment.default | `xml-default` |
| `core::Compartment::dimensions` | method (SBase) | bound | Compartment.dimensions | `trait-accessor` |
| `core::Compartment::element_names` | method (SbmlObject) | bound | Compartment.element_names | `sbml-object-identity` |
| `core::Compartment::fmt` | method (Debug) | not bound | - | `standard` |
| `core::Compartment::from` | method (From) | not bound | - | `standard` |
| `core::Compartment::id` | method | bound | Compartment.id | `property` |
| `core::Compartment::indices` | method (SBase) | bound | Compartment.indices | `trait-accessor` |
| `core::Compartment::into` | method (Into) | not bound | - | `standard` |
| `core::Compartment::is_element` | method (SbmlObject) | bound | Compartment.is_element | `sbml-object-identity` |
| `core::Compartment::is_type` | method | bound | Compartment.is_type | `property` |
| `core::Compartment::matches_element` | method (SbmlObject) | bound | Compartment.matches_element | `sbml-object-identity` |
| `core::Compartment::meta_id` | method (SBase) | bound | Compartment.meta_id | `trait-accessor` |
| `core::Compartment::name` | method (SBase) | bound | Compartment.name | `trait-accessor` |
| `core::Compartment::new` | method | bound | Compartment.new | `constructor` |
| `core::Compartment::new_empty` | method | bound | Compartment.new_empty | `constructor` |
| `core::Compartment::notes` | method (SBase) | bound | Compartment.notes | `trait-accessor` |
| `core::Compartment::replaced_by` | method (SBase) | bound | Compartment.replaced_by | `trait-accessor` |
| `core::Compartment::replaced_elements` | method (SBase) | bound | Compartment.replaced_elements | `trait-accessor` |
| `core::Compartment::sbml_root` | method (SBase) | bound | Compartment.sbml_root | `sbase` |
| `core::Compartment::sbo_term` | method (SBase) | bound | Compartment.sbo_term | `trait-accessor` |
| `core::Compartment::size` | method | bound | Compartment.size | `property` |
| `core::Compartment::spatial_components` | method | bound | Compartment.spatial_components; Compartment.create_spatial_components | `child` |
| `core::Compartment::spatial_dimensions` | method | bound | Compartment.spatial_dimensions | `property` |
| `core::Compartment::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::Compartment::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::Compartment::try_from_element` | method (SbmlObject) | bound | Compartment.try_from_element | `sbml-object-identity` |
| `core::Compartment::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::Compartment::type_id` | method (Any) | not bound | - | `standard` |
| `core::Compartment::uncertainties` | method (SBase) | bound | Compartment.uncertainties | `trait-accessor` |
| `core::Compartment::uncertainty` | method (SBase) | bound | Compartment.uncertainty | `trait-accessor` |
| `core::Compartment::units` | method | bound | Compartment.units | `property` |
| `core::Compartment::xml_element` | method (XmlWrapper) | bound | Compartment.element | `xml-wrapper` |
| `core::Constraint` | struct | bound | Constraint | `wrapper-type` |
| `core::Constraint::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::Constraint::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Constraint.ELEMENT_NAME | `sbml-object-identity` |
| `core::Constraint::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Constraint.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::Constraint::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::Constraint::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::Constraint::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Constraint.XSI_TYPE | `sbml-object-identity` |
| `core::Constraint::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::Constraint::annotation` | method (SBase) | bound | Constraint.annotation | `trait-accessor` |
| `core::Constraint::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::Constraint::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::Constraint::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Constraint::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Constraint::cbo_term` | method (SBase) | bound | Constraint.cbo_term | `trait-accessor` |
| `core::Constraint::changed_maths` | method (SBase) | bound | Constraint.changed_maths | `trait-accessor` |
| `core::Constraint::clone` | method (Clone) | not bound | - | `standard` |
| `core::Constraint::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::Constraint::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::Constraint::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::Constraint::default` | method (XmlDefault) | bound | Constraint.default | `xml-default` |
| `core::Constraint::dimensions` | method (SBase) | bound | Constraint.dimensions | `trait-accessor` |
| `core::Constraint::element_names` | method (SbmlObject) | bound | Constraint.element_names | `sbml-object-identity` |
| `core::Constraint::fmt` | method (Debug) | not bound | - | `standard` |
| `core::Constraint::from` | method (From) | not bound | - | `standard` |
| `core::Constraint::id` | method (SBase) | bound | Constraint.id | `trait-accessor` |
| `core::Constraint::indices` | method (SBase) | bound | Constraint.indices | `trait-accessor` |
| `core::Constraint::into` | method (Into) | not bound | - | `standard` |
| `core::Constraint::is_element` | method (SbmlObject) | bound | Constraint.is_element | `sbml-object-identity` |
| `core::Constraint::matches_element` | method (SbmlObject) | bound | Constraint.matches_element | `sbml-object-identity` |
| `core::Constraint::math` | method | bound | Constraint.math; Constraint.create_math | `child` |
| `core::Constraint::math_node` | method | bound | Constraint.math_node | `math-accessor` |
| `core::Constraint::message` | method | bound | Constraint.message; Constraint.create_message | `child` |
| `core::Constraint::meta_id` | method (SBase) | bound | Constraint.meta_id | `trait-accessor` |
| `core::Constraint::name` | method (SBase) | bound | Constraint.name | `trait-accessor` |
| `core::Constraint::new_empty` | method | bound | Constraint.new_empty | `constructor` |
| `core::Constraint::notes` | method (SBase) | bound | Constraint.notes | `trait-accessor` |
| `core::Constraint::replaced_by` | method (SBase) | bound | Constraint.replaced_by | `trait-accessor` |
| `core::Constraint::replaced_elements` | method (SBase) | bound | Constraint.replaced_elements | `trait-accessor` |
| `core::Constraint::sbml_root` | method (SBase) | bound | Constraint.sbml_root | `sbase` |
| `core::Constraint::sbo_term` | method (SBase) | bound | Constraint.sbo_term | `trait-accessor` |
| `core::Constraint::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::Constraint::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::Constraint::try_from_element` | method (SbmlObject) | bound | Constraint.try_from_element | `sbml-object-identity` |
| `core::Constraint::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::Constraint::type_id` | method (Any) | not bound | - | `standard` |
| `core::Constraint::uncertainties` | method (SBase) | bound | Constraint.uncertainties | `trait-accessor` |
| `core::Constraint::uncertainty` | method (SBase) | bound | Constraint.uncertainty | `trait-accessor` |
| `core::Constraint::xml_element` | method (XmlWrapper) | bound | Constraint.element | `xml-wrapper` |
| `core::Delay` | struct | bound | Delay | `wrapper-type` |
| `core::Delay::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::Delay::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Delay.ELEMENT_NAME | `sbml-object-identity` |
| `core::Delay::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Delay.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::Delay::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::Delay::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::Delay::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Delay.XSI_TYPE | `sbml-object-identity` |
| `core::Delay::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::Delay::annotation` | method (SBase) | bound | Delay.annotation | `trait-accessor` |
| `core::Delay::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::Delay::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::Delay::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Delay::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Delay::cbo_term` | method (SBase) | bound | Delay.cbo_term | `trait-accessor` |
| `core::Delay::changed_maths` | method (SBase) | bound | Delay.changed_maths | `trait-accessor` |
| `core::Delay::clone` | method (Clone) | not bound | - | `standard` |
| `core::Delay::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::Delay::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::Delay::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::Delay::default` | method (XmlDefault) | bound | Delay.default | `xml-default` |
| `core::Delay::dimensions` | method (SBase) | bound | Delay.dimensions | `trait-accessor` |
| `core::Delay::element_names` | method (SbmlObject) | bound | Delay.element_names | `sbml-object-identity` |
| `core::Delay::fmt` | method (Debug) | not bound | - | `standard` |
| `core::Delay::from` | method (From) | not bound | - | `standard` |
| `core::Delay::id` | method (SBase) | bound | Delay.id | `trait-accessor` |
| `core::Delay::indices` | method (SBase) | bound | Delay.indices | `trait-accessor` |
| `core::Delay::into` | method (Into) | not bound | - | `standard` |
| `core::Delay::is_element` | method (SbmlObject) | bound | Delay.is_element | `sbml-object-identity` |
| `core::Delay::matches_element` | method (SbmlObject) | bound | Delay.matches_element | `sbml-object-identity` |
| `core::Delay::math` | method | bound | Delay.math; Delay.create_math | `child` |
| `core::Delay::math_node` | method | bound | Delay.math_node | `math-accessor` |
| `core::Delay::meta_id` | method (SBase) | bound | Delay.meta_id | `trait-accessor` |
| `core::Delay::name` | method (SBase) | bound | Delay.name | `trait-accessor` |
| `core::Delay::new_empty` | method | bound | Delay.new_empty | `constructor` |
| `core::Delay::notes` | method (SBase) | bound | Delay.notes | `trait-accessor` |
| `core::Delay::replaced_by` | method (SBase) | bound | Delay.replaced_by | `trait-accessor` |
| `core::Delay::replaced_elements` | method (SBase) | bound | Delay.replaced_elements | `trait-accessor` |
| `core::Delay::sbml_root` | method (SBase) | bound | Delay.sbml_root | `sbase` |
| `core::Delay::sbo_term` | method (SBase) | bound | Delay.sbo_term | `trait-accessor` |
| `core::Delay::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::Delay::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::Delay::try_from_element` | method (SbmlObject) | bound | Delay.try_from_element | `sbml-object-identity` |
| `core::Delay::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::Delay::type_id` | method (Any) | not bound | - | `standard` |
| `core::Delay::uncertainties` | method (SBase) | bound | Delay.uncertainties | `trait-accessor` |
| `core::Delay::uncertainty` | method (SBase) | bound | Delay.uncertainty | `trait-accessor` |
| `core::Delay::xml_element` | method (XmlWrapper) | bound | Delay.element | `xml-wrapper` |
| `core::Event` | struct | bound | Event | `wrapper-type` |
| `core::Event::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::Event::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Event.ELEMENT_NAME | `sbml-object-identity` |
| `core::Event::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Event.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::Event::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::Event::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::Event::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Event.XSI_TYPE | `sbml-object-identity` |
| `core::Event::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::Event::annotation` | method (SBase) | bound | Event.annotation | `trait-accessor` |
| `core::Event::apply_to_all` | method | bound | Event.apply_to_all | `property` |
| `core::Event::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::Event::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::Event::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Event::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Event::cbo_term` | method (SBase) | bound | Event.cbo_term | `trait-accessor` |
| `core::Event::changed_maths` | method (SBase) | bound | Event.changed_maths | `trait-accessor` |
| `core::Event::clone` | method (Clone) | not bound | - | `standard` |
| `core::Event::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::Event::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::Event::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::Event::default` | method (XmlDefault) | bound | Event.default | `xml-default` |
| `core::Event::delay` | method | bound | Event.delay; Event.create_delay | `child` |
| `core::Event::dimensions` | method (SBase) | bound | Event.dimensions | `trait-accessor` |
| `core::Event::dyn_elements` | method | bound | Event.dyn_elements; Event.create_dyn_elements | `child` |
| `core::Event::element_names` | method (SbmlObject) | bound | Event.element_names | `sbml-object-identity` |
| `core::Event::event_assignments` | method | bound | Event.event_assignments; Event.create_event_assignments | `child` |
| `core::Event::fmt` | method (Debug) | not bound | - | `standard` |
| `core::Event::from` | method (From) | not bound | - | `standard` |
| `core::Event::id` | method (SBase) | bound | Event.id | `trait-accessor` |
| `core::Event::indices` | method (SBase) | bound | Event.indices | `trait-accessor` |
| `core::Event::into` | method (Into) | not bound | - | `standard` |
| `core::Event::is_element` | method (SbmlObject) | bound | Event.is_element | `sbml-object-identity` |
| `core::Event::matches_element` | method (SbmlObject) | bound | Event.matches_element | `sbml-object-identity` |
| `core::Event::meta_id` | method (SBase) | bound | Event.meta_id | `trait-accessor` |
| `core::Event::name` | method (SBase) | bound | Event.name | `trait-accessor` |
| `core::Event::new` | method | bound | Event.new | `constructor` |
| `core::Event::new_empty` | method | bound | Event.new_empty | `constructor` |
| `core::Event::notes` | method (SBase) | bound | Event.notes | `trait-accessor` |
| `core::Event::priority` | method | bound | Event.priority; Event.create_priority | `child` |
| `core::Event::replaced_by` | method (SBase) | bound | Event.replaced_by | `trait-accessor` |
| `core::Event::replaced_elements` | method (SBase) | bound | Event.replaced_elements | `trait-accessor` |
| `core::Event::sbml_root` | method (SBase) | bound | Event.sbml_root | `sbase` |
| `core::Event::sbo_term` | method (SBase) | bound | Event.sbo_term | `trait-accessor` |
| `core::Event::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::Event::trigger` | method | bound | Event.trigger; Event.create_trigger | `child` |
| `core::Event::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::Event::try_from_element` | method (SbmlObject) | bound | Event.try_from_element | `sbml-object-identity` |
| `core::Event::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::Event::type_id` | method (Any) | not bound | - | `standard` |
| `core::Event::uncertainties` | method (SBase) | bound | Event.uncertainties | `trait-accessor` |
| `core::Event::uncertainty` | method (SBase) | bound | Event.uncertainty | `trait-accessor` |
| `core::Event::use_values_from_trigger_time` | method | bound | Event.use_values_from_trigger_time | `property` |
| `core::Event::xml_element` | method (XmlWrapper) | bound | Event.element | `xml-wrapper` |
| `core::EventAssignment` | struct | bound | EventAssignment | `wrapper-type` |
| `core::EventAssignment::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::EventAssignment::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | EventAssignment.ELEMENT_NAME | `sbml-object-identity` |
| `core::EventAssignment::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | EventAssignment.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::EventAssignment::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::EventAssignment::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::EventAssignment::XSI_TYPE` | associatedconstant (SbmlObject) | bound | EventAssignment.XSI_TYPE | `sbml-object-identity` |
| `core::EventAssignment::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::EventAssignment::annotation` | method (SBase) | bound | EventAssignment.annotation | `trait-accessor` |
| `core::EventAssignment::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::EventAssignment::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::EventAssignment::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::EventAssignment::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::EventAssignment::cbo_term` | method (SBase) | bound | EventAssignment.cbo_term | `trait-accessor` |
| `core::EventAssignment::changed_maths` | method (SBase) | bound | EventAssignment.changed_maths | `trait-accessor` |
| `core::EventAssignment::clone` | method (Clone) | not bound | - | `standard` |
| `core::EventAssignment::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::EventAssignment::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::EventAssignment::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::EventAssignment::dimensions` | method (SBase) | bound | EventAssignment.dimensions | `trait-accessor` |
| `core::EventAssignment::element_names` | method (SbmlObject) | bound | EventAssignment.element_names | `sbml-object-identity` |
| `core::EventAssignment::fmt` | method (Debug) | not bound | - | `standard` |
| `core::EventAssignment::from` | method (From) | not bound | - | `standard` |
| `core::EventAssignment::id` | method (SBase) | bound | EventAssignment.id | `trait-accessor` |
| `core::EventAssignment::indices` | method (SBase) | bound | EventAssignment.indices | `trait-accessor` |
| `core::EventAssignment::into` | method (Into) | not bound | - | `standard` |
| `core::EventAssignment::is_element` | method (SbmlObject) | bound | EventAssignment.is_element | `sbml-object-identity` |
| `core::EventAssignment::matches_element` | method (SbmlObject) | bound | EventAssignment.matches_element | `sbml-object-identity` |
| `core::EventAssignment::math` | method | bound | EventAssignment.math; EventAssignment.create_math | `child` |
| `core::EventAssignment::math_node` | method | bound | EventAssignment.math_node | `math-accessor` |
| `core::EventAssignment::meta_id` | method (SBase) | bound | EventAssignment.meta_id | `trait-accessor` |
| `core::EventAssignment::name` | method (SBase) | bound | EventAssignment.name | `trait-accessor` |
| `core::EventAssignment::new` | method | bound | EventAssignment.new | `constructor` |
| `core::EventAssignment::new_empty` | method | bound | EventAssignment.new_empty | `constructor` |
| `core::EventAssignment::notes` | method (SBase) | bound | EventAssignment.notes | `trait-accessor` |
| `core::EventAssignment::replaced_by` | method (SBase) | bound | EventAssignment.replaced_by | `trait-accessor` |
| `core::EventAssignment::replaced_elements` | method (SBase) | bound | EventAssignment.replaced_elements | `trait-accessor` |
| `core::EventAssignment::sbml_root` | method (SBase) | bound | EventAssignment.sbml_root | `sbase` |
| `core::EventAssignment::sbo_term` | method (SBase) | bound | EventAssignment.sbo_term | `trait-accessor` |
| `core::EventAssignment::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::EventAssignment::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::EventAssignment::try_from_element` | method (SbmlObject) | bound | EventAssignment.try_from_element | `sbml-object-identity` |
| `core::EventAssignment::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::EventAssignment::type_id` | method (Any) | not bound | - | `standard` |
| `core::EventAssignment::uncertainties` | method (SBase) | bound | EventAssignment.uncertainties | `trait-accessor` |
| `core::EventAssignment::uncertainty` | method (SBase) | bound | EventAssignment.uncertainty | `trait-accessor` |
| `core::EventAssignment::variable` | method | bound | EventAssignment.variable | `property` |
| `core::EventAssignment::xml_element` | method (XmlWrapper) | bound | EventAssignment.element | `xml-wrapper` |
| `core::FunctionDefinition` | struct | bound | FunctionDefinition | `wrapper-type` |
| `core::FunctionDefinition::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::FunctionDefinition::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | FunctionDefinition.ELEMENT_NAME | `sbml-object-identity` |
| `core::FunctionDefinition::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | FunctionDefinition.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::FunctionDefinition::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::FunctionDefinition::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::FunctionDefinition::XSI_TYPE` | associatedconstant (SbmlObject) | bound | FunctionDefinition.XSI_TYPE | `sbml-object-identity` |
| `core::FunctionDefinition::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::FunctionDefinition::annotation` | method (SBase) | bound | FunctionDefinition.annotation | `trait-accessor` |
| `core::FunctionDefinition::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::FunctionDefinition::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::FunctionDefinition::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::FunctionDefinition::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::FunctionDefinition::cbo_term` | method (SBase) | bound | FunctionDefinition.cbo_term | `trait-accessor` |
| `core::FunctionDefinition::changed_maths` | method (SBase) | bound | FunctionDefinition.changed_maths | `trait-accessor` |
| `core::FunctionDefinition::clone` | method (Clone) | not bound | - | `standard` |
| `core::FunctionDefinition::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::FunctionDefinition::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::FunctionDefinition::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::FunctionDefinition::default` | method (XmlDefault) | bound | FunctionDefinition.default | `xml-default` |
| `core::FunctionDefinition::dimensions` | method (SBase) | bound | FunctionDefinition.dimensions | `trait-accessor` |
| `core::FunctionDefinition::draw_from_distribution` | method | bound | FunctionDefinition.draw_from_distribution; FunctionDefinition.create_draw_from_distribution | `child` |
| `core::FunctionDefinition::element_names` | method (SbmlObject) | bound | FunctionDefinition.element_names | `sbml-object-identity` |
| `core::FunctionDefinition::fmt` | method (Debug) | not bound | - | `standard` |
| `core::FunctionDefinition::for_child_element` | method | bound | FunctionDefinition.for_child_element | `lookup` |
| `core::FunctionDefinition::from` | method (From) | not bound | - | `standard` |
| `core::FunctionDefinition::id` | method (SBase) | bound | FunctionDefinition.id | `trait-accessor` |
| `core::FunctionDefinition::indices` | method (SBase) | bound | FunctionDefinition.indices | `trait-accessor` |
| `core::FunctionDefinition::into` | method (Into) | not bound | - | `standard` |
| `core::FunctionDefinition::is_element` | method (SbmlObject) | bound | FunctionDefinition.is_element | `sbml-object-identity` |
| `core::FunctionDefinition::matches_element` | method (SbmlObject) | bound | FunctionDefinition.matches_element | `sbml-object-identity` |
| `core::FunctionDefinition::math` | method | bound | FunctionDefinition.math; FunctionDefinition.create_math | `child` |
| `core::FunctionDefinition::math_node` | method | bound | FunctionDefinition.math_node | `math-accessor` |
| `core::FunctionDefinition::meta_id` | method (SBase) | bound | FunctionDefinition.meta_id | `trait-accessor` |
| `core::FunctionDefinition::name` | method (SBase) | bound | FunctionDefinition.name | `trait-accessor` |
| `core::FunctionDefinition::new_empty` | method | bound | FunctionDefinition.new_empty | `constructor` |
| `core::FunctionDefinition::notes` | method (SBase) | bound | FunctionDefinition.notes | `trait-accessor` |
| `core::FunctionDefinition::replaced_by` | method (SBase) | bound | FunctionDefinition.replaced_by | `trait-accessor` |
| `core::FunctionDefinition::replaced_elements` | method (SBase) | bound | FunctionDefinition.replaced_elements | `trait-accessor` |
| `core::FunctionDefinition::sbml_root` | method (SBase) | bound | FunctionDefinition.sbml_root | `sbase` |
| `core::FunctionDefinition::sbo_term` | method (SBase) | bound | FunctionDefinition.sbo_term | `trait-accessor` |
| `core::FunctionDefinition::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::FunctionDefinition::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::FunctionDefinition::try_from_element` | method (SbmlObject) | bound | FunctionDefinition.try_from_element | `sbml-object-identity` |
| `core::FunctionDefinition::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::FunctionDefinition::type_id` | method (Any) | not bound | - | `standard` |
| `core::FunctionDefinition::uncertainties` | method (SBase) | bound | FunctionDefinition.uncertainties | `trait-accessor` |
| `core::FunctionDefinition::uncertainty` | method (SBase) | bound | FunctionDefinition.uncertainty | `trait-accessor` |
| `core::FunctionDefinition::xml_element` | method (XmlWrapper) | bound | FunctionDefinition.element | `xml-wrapper` |
| `core::InitialAssignment` | struct | bound | InitialAssignment | `wrapper-type` |
| `core::InitialAssignment::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::InitialAssignment::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | InitialAssignment.ELEMENT_NAME | `sbml-object-identity` |
| `core::InitialAssignment::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | InitialAssignment.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::InitialAssignment::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::InitialAssignment::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::InitialAssignment::XSI_TYPE` | associatedconstant (SbmlObject) | bound | InitialAssignment.XSI_TYPE | `sbml-object-identity` |
| `core::InitialAssignment::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::InitialAssignment::annotation` | method (SBase) | bound | InitialAssignment.annotation | `trait-accessor` |
| `core::InitialAssignment::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::InitialAssignment::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::InitialAssignment::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::InitialAssignment::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::InitialAssignment::cbo_term` | method (SBase) | bound | InitialAssignment.cbo_term | `trait-accessor` |
| `core::InitialAssignment::changed_maths` | method (SBase) | bound | InitialAssignment.changed_maths | `trait-accessor` |
| `core::InitialAssignment::clone` | method (Clone) | not bound | - | `standard` |
| `core::InitialAssignment::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::InitialAssignment::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::InitialAssignment::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::InitialAssignment::dimensions` | method (SBase) | bound | InitialAssignment.dimensions | `trait-accessor` |
| `core::InitialAssignment::element_names` | method (SbmlObject) | bound | InitialAssignment.element_names | `sbml-object-identity` |
| `core::InitialAssignment::fmt` | method (Debug) | not bound | - | `standard` |
| `core::InitialAssignment::from` | method (From) | not bound | - | `standard` |
| `core::InitialAssignment::id` | method (SBase) | bound | InitialAssignment.id | `trait-accessor` |
| `core::InitialAssignment::indices` | method (SBase) | bound | InitialAssignment.indices | `trait-accessor` |
| `core::InitialAssignment::into` | method (Into) | not bound | - | `standard` |
| `core::InitialAssignment::is_element` | method (SbmlObject) | bound | InitialAssignment.is_element | `sbml-object-identity` |
| `core::InitialAssignment::matches_element` | method (SbmlObject) | bound | InitialAssignment.matches_element | `sbml-object-identity` |
| `core::InitialAssignment::math` | method | bound | InitialAssignment.math; InitialAssignment.create_math | `child` |
| `core::InitialAssignment::math_node` | method | bound | InitialAssignment.math_node | `math-accessor` |
| `core::InitialAssignment::meta_id` | method (SBase) | bound | InitialAssignment.meta_id | `trait-accessor` |
| `core::InitialAssignment::name` | method (SBase) | bound | InitialAssignment.name | `trait-accessor` |
| `core::InitialAssignment::new` | method | bound | InitialAssignment.new | `constructor` |
| `core::InitialAssignment::new_empty` | method | bound | InitialAssignment.new_empty | `constructor` |
| `core::InitialAssignment::notes` | method (SBase) | bound | InitialAssignment.notes | `trait-accessor` |
| `core::InitialAssignment::replaced_by` | method (SBase) | bound | InitialAssignment.replaced_by | `trait-accessor` |
| `core::InitialAssignment::replaced_elements` | method (SBase) | bound | InitialAssignment.replaced_elements | `trait-accessor` |
| `core::InitialAssignment::sbml_root` | method (SBase) | bound | InitialAssignment.sbml_root | `sbase` |
| `core::InitialAssignment::sbo_term` | method (SBase) | bound | InitialAssignment.sbo_term | `trait-accessor` |
| `core::InitialAssignment::symbol` | method | bound | InitialAssignment.symbol | `property` |
| `core::InitialAssignment::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::InitialAssignment::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::InitialAssignment::try_from_element` | method (SbmlObject) | bound | InitialAssignment.try_from_element | `sbml-object-identity` |
| `core::InitialAssignment::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::InitialAssignment::type_id` | method (Any) | not bound | - | `standard` |
| `core::InitialAssignment::uncertainties` | method (SBase) | bound | InitialAssignment.uncertainties | `trait-accessor` |
| `core::InitialAssignment::uncertainty` | method (SBase) | bound | InitialAssignment.uncertainty | `trait-accessor` |
| `core::InitialAssignment::xml_element` | method (XmlWrapper) | bound | InitialAssignment.element | `xml-wrapper` |
| `core::KineticLaw` | struct | bound | KineticLaw | `wrapper-type` |
| `core::KineticLaw::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::KineticLaw::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | KineticLaw.ELEMENT_NAME | `sbml-object-identity` |
| `core::KineticLaw::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | KineticLaw.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::KineticLaw::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::KineticLaw::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::KineticLaw::XSI_TYPE` | associatedconstant (SbmlObject) | bound | KineticLaw.XSI_TYPE | `sbml-object-identity` |
| `core::KineticLaw::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::KineticLaw::annotation` | method (SBase) | bound | KineticLaw.annotation | `trait-accessor` |
| `core::KineticLaw::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::KineticLaw::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::KineticLaw::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::KineticLaw::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::KineticLaw::cbo_term` | method (SBase) | bound | KineticLaw.cbo_term | `trait-accessor` |
| `core::KineticLaw::changed_maths` | method (SBase) | bound | KineticLaw.changed_maths | `trait-accessor` |
| `core::KineticLaw::clone` | method (Clone) | not bound | - | `standard` |
| `core::KineticLaw::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::KineticLaw::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::KineticLaw::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::KineticLaw::default` | method (XmlDefault) | bound | KineticLaw.default | `xml-default` |
| `core::KineticLaw::dimensions` | method (SBase) | bound | KineticLaw.dimensions | `trait-accessor` |
| `core::KineticLaw::element_names` | method (SbmlObject) | bound | KineticLaw.element_names | `sbml-object-identity` |
| `core::KineticLaw::fmt` | method (Debug) | not bound | - | `standard` |
| `core::KineticLaw::for_child_element` | method | bound | KineticLaw.for_child_element | `lookup` |
| `core::KineticLaw::from` | method (From) | not bound | - | `standard` |
| `core::KineticLaw::id` | method (SBase) | bound | KineticLaw.id | `trait-accessor` |
| `core::KineticLaw::indices` | method (SBase) | bound | KineticLaw.indices | `trait-accessor` |
| `core::KineticLaw::into` | method (Into) | not bound | - | `standard` |
| `core::KineticLaw::is_element` | method (SbmlObject) | bound | KineticLaw.is_element | `sbml-object-identity` |
| `core::KineticLaw::local_parameters` | method | bound | KineticLaw.local_parameters; KineticLaw.create_local_parameters | `child` |
| `core::KineticLaw::matches_element` | method (SbmlObject) | bound | KineticLaw.matches_element | `sbml-object-identity` |
| `core::KineticLaw::math` | method | bound | KineticLaw.math; KineticLaw.create_math | `child` |
| `core::KineticLaw::math_node` | method | bound | KineticLaw.math_node | `math-accessor` |
| `core::KineticLaw::meta_id` | method (SBase) | bound | KineticLaw.meta_id | `trait-accessor` |
| `core::KineticLaw::name` | method (SBase) | bound | KineticLaw.name | `trait-accessor` |
| `core::KineticLaw::new_empty` | method | bound | KineticLaw.new_empty | `constructor` |
| `core::KineticLaw::notes` | method (SBase) | bound | KineticLaw.notes | `trait-accessor` |
| `core::KineticLaw::replaced_by` | method (SBase) | bound | KineticLaw.replaced_by | `trait-accessor` |
| `core::KineticLaw::replaced_elements` | method (SBase) | bound | KineticLaw.replaced_elements | `trait-accessor` |
| `core::KineticLaw::sbml_root` | method (SBase) | bound | KineticLaw.sbml_root | `sbase` |
| `core::KineticLaw::sbo_term` | method (SBase) | bound | KineticLaw.sbo_term | `trait-accessor` |
| `core::KineticLaw::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::KineticLaw::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::KineticLaw::try_from_element` | method (SbmlObject) | bound | KineticLaw.try_from_element | `sbml-object-identity` |
| `core::KineticLaw::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::KineticLaw::type_id` | method (Any) | not bound | - | `standard` |
| `core::KineticLaw::uncertainties` | method (SBase) | bound | KineticLaw.uncertainties | `trait-accessor` |
| `core::KineticLaw::uncertainty` | method (SBase) | bound | KineticLaw.uncertainty | `trait-accessor` |
| `core::KineticLaw::xml_element` | method (XmlWrapper) | bound | KineticLaw.element | `xml-wrapper` |
| `core::LocalParameter` | struct | bound | LocalParameter | `wrapper-type` |
| `core::LocalParameter::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::LocalParameter::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | LocalParameter.ELEMENT_NAME | `sbml-object-identity` |
| `core::LocalParameter::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | LocalParameter.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::LocalParameter::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::LocalParameter::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::LocalParameter::XSI_TYPE` | associatedconstant (SbmlObject) | bound | LocalParameter.XSI_TYPE | `sbml-object-identity` |
| `core::LocalParameter::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::LocalParameter::annotation` | method (SBase) | bound | LocalParameter.annotation | `trait-accessor` |
| `core::LocalParameter::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::LocalParameter::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::LocalParameter::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::LocalParameter::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::LocalParameter::cbo_term` | method (SBase) | bound | LocalParameter.cbo_term | `trait-accessor` |
| `core::LocalParameter::changed_maths` | method (SBase) | bound | LocalParameter.changed_maths | `trait-accessor` |
| `core::LocalParameter::clone` | method (Clone) | not bound | - | `standard` |
| `core::LocalParameter::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::LocalParameter::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::LocalParameter::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::LocalParameter::dimensions` | method (SBase) | bound | LocalParameter.dimensions | `trait-accessor` |
| `core::LocalParameter::element_names` | method (SbmlObject) | bound | LocalParameter.element_names | `sbml-object-identity` |
| `core::LocalParameter::fmt` | method (Debug) | not bound | - | `standard` |
| `core::LocalParameter::from` | method (From) | not bound | - | `standard` |
| `core::LocalParameter::id` | method | bound | LocalParameter.id | `property` |
| `core::LocalParameter::indices` | method (SBase) | bound | LocalParameter.indices | `trait-accessor` |
| `core::LocalParameter::into` | method (Into) | not bound | - | `standard` |
| `core::LocalParameter::is_element` | method (SbmlObject) | bound | LocalParameter.is_element | `sbml-object-identity` |
| `core::LocalParameter::matches_element` | method (SbmlObject) | bound | LocalParameter.matches_element | `sbml-object-identity` |
| `core::LocalParameter::meta_id` | method (SBase) | bound | LocalParameter.meta_id | `trait-accessor` |
| `core::LocalParameter::name` | method (SBase) | bound | LocalParameter.name | `trait-accessor` |
| `core::LocalParameter::new` | method | bound | LocalParameter.new | `constructor` |
| `core::LocalParameter::new_empty` | method | bound | LocalParameter.new_empty | `constructor` |
| `core::LocalParameter::notes` | method (SBase) | bound | LocalParameter.notes | `trait-accessor` |
| `core::LocalParameter::replaced_by` | method (SBase) | bound | LocalParameter.replaced_by | `trait-accessor` |
| `core::LocalParameter::replaced_elements` | method (SBase) | bound | LocalParameter.replaced_elements | `trait-accessor` |
| `core::LocalParameter::sbml_root` | method (SBase) | bound | LocalParameter.sbml_root | `sbase` |
| `core::LocalParameter::sbo_term` | method (SBase) | bound | LocalParameter.sbo_term | `trait-accessor` |
| `core::LocalParameter::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::LocalParameter::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::LocalParameter::try_from_element` | method (SbmlObject) | bound | LocalParameter.try_from_element | `sbml-object-identity` |
| `core::LocalParameter::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::LocalParameter::type_id` | method (Any) | not bound | - | `standard` |
| `core::LocalParameter::uncertainties` | method (SBase) | bound | LocalParameter.uncertainties | `trait-accessor` |
| `core::LocalParameter::uncertainty` | method (SBase) | bound | LocalParameter.uncertainty | `trait-accessor` |
| `core::LocalParameter::units` | method | bound | LocalParameter.units | `property` |
| `core::LocalParameter::value` | method | bound | LocalParameter.value | `property` |
| `core::LocalParameter::xml_element` | method (XmlWrapper) | bound | LocalParameter.element | `xml-wrapper` |
| `core::MetaId` | struct | not bound | - | `value-newtype` |
| `core::MetaId::Error` | associatedtype (TryFrom) | not bound | - | `value-newtype` |
| `core::MetaId::Owned` | associatedtype (ToOwned) | not bound | - | `value-newtype` |
| `core::MetaId::__clone_box` | method (DynClone) | not bound | - | `value-newtype` |
| `core::MetaId::as_str` | method | not bound | - | `value-newtype` |
| `core::MetaId::borrow` | method (Borrow) | not bound | - | `value-newtype` |
| `core::MetaId::borrow_mut` | method (BorrowMut) | not bound | - | `value-newtype` |
| `core::MetaId::clone` | method (Clone) | not bound | - | `value-newtype` |
| `core::MetaId::clone_from` | method (Clone) | not bound | - | `value-newtype` |
| `core::MetaId::clone_into` | method (ToOwned) | not bound | - | `value-newtype` |
| `core::MetaId::clone_to_uninit` | method (CloneToUninit) | not bound | - | `value-newtype` |
| `core::MetaId::eq` | method (PartialEq) | not bound | - | `value-newtype` |
| `core::MetaId::fmt` | method (Debug) | not bound | - | `value-newtype` |
| `core::MetaId::from` | method (From) | not bound | - | `value-newtype` |
| `core::MetaId::hash` | method (Hash) | not bound | - | `value-newtype` |
| `core::MetaId::hash_slice` | method (Hash) | not bound | - | `value-newtype` |
| `core::MetaId::into` | method (Into) | not bound | - | `value-newtype` |
| `core::MetaId::ne` | method (PartialEq) | not bound | - | `value-newtype` |
| `core::MetaId::set` | method (XmlPropertyType) | not bound | - | `value-newtype` |
| `core::MetaId::to_owned` | method (ToOwned) | not bound | - | `value-newtype` |
| `core::MetaId::to_string` | method (ToString) | not bound | - | `value-newtype` |
| `core::MetaId::trims_whitespace` | method (XmlPropertyType) | not bound | - | `value-newtype` |
| `core::MetaId::try_from` | method (TryFrom) | not bound | - | `value-newtype` |
| `core::MetaId::try_get` | method (XmlPropertyType) | not bound | - | `value-newtype` |
| `core::MetaId::try_into` | method (TryInto) | not bound | - | `value-newtype` |
| `core::MetaId::type_id` | method (Any) | not bound | - | `value-newtype` |
| `core::Model` | struct | bound | Model | `wrapper-type` |
| `core::Model::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::Model::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Model.ELEMENT_NAME | `sbml-object-identity` |
| `core::Model::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Model.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::Model::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::Model::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::Model::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Model.XSI_TYPE | `sbml-object-identity` |
| `core::Model::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::Model::active_objective` | method | bound | Model.active_objective | `wrapper-accessor` |
| `core::Model::annotation` | method (SBase) | bound | Model.annotation | `trait-accessor` |
| `core::Model::area_units` | method | bound | Model.area_units | `property` |
| `core::Model::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::Model::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::Model::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Model::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Model::cbo_term` | method (SBase) | bound | Model.cbo_term | `trait-accessor` |
| `core::Model::changed_maths` | method (SBase) | bound | Model.changed_maths | `trait-accessor` |
| `core::Model::clone` | method (Clone) | not bound | - | `standard` |
| `core::Model::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::Model::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::Model::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::Model::compartments` | method | bound | Model.compartments; Model.create_compartments | `child` |
| `core::Model::constraints` | method | bound | Model.constraints; Model.create_constraints | `child` |
| `core::Model::conversion_factor` | method | bound | Model.conversion_factor | `property` |
| `core::Model::default` | method (XmlDefault) | bound | Model.default | `xml-default` |
| `core::Model::dimensions` | method (SBase) | bound | Model.dimensions | `trait-accessor` |
| `core::Model::downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `core::Model::element_names` | method (SbmlObject) | bound | Model.element_names | `sbml-object-identity` |
| `core::Model::events` | method | bound | Model.events; Model.create_events | `child` |
| `core::Model::expected_tag_name` | method (XmlNamedSubtype) | not bound | - | `blanket-listing` |
| `core::Model::extent_units` | method | bound | Model.extent_units | `property` |
| `core::Model::fmt` | method (Debug) | not bound | - | `standard` |
| `core::Model::for_child_element` | method | bound | Model.for_child_element | `lookup` |
| `core::Model::from` | method (From) | not bound | - | `standard` |
| `core::Model::function_definitions` | method | bound | Model.function_definitions; Model.create_function_definitions | `child` |
| `core::Model::gene_products` | method | bound | Model.gene_products; Model.create_gene_products | `child` |
| `core::Model::groups` | method | bound | Model.groups; Model.create_groups | `child` |
| `core::Model::id` | method (SBase) | bound | Model.id | `trait-accessor` |
| `core::Model::indices` | method (SBase) | bound | Model.indices | `trait-accessor` |
| `core::Model::initial_assignments` | method | bound | Model.initial_assignments; Model.create_initial_assignments | `child` |
| `core::Model::into` | method (Into) | not bound | - | `standard` |
| `core::Model::is_element` | method (SbmlObject) | bound | Model.is_element | `sbml-object-identity` |
| `core::Model::is_instance` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `core::Model::layouts` | method | bound | Model.layouts; Model.create_layouts | `child` |
| `core::Model::length_units` | method | bound | Model.length_units | `property` |
| `core::Model::matches_element` | method (SbmlObject) | bound | Model.matches_element | `sbml-object-identity` |
| `core::Model::meta_id` | method (SBase) | bound | Model.meta_id | `trait-accessor` |
| `core::Model::name` | method (SBase) | bound | Model.name | `trait-accessor` |
| `core::Model::new_empty` | method | bound | Model.new_empty | `constructor` |
| `core::Model::notes` | method (SBase) | bound | Model.notes | `trait-accessor` |
| `core::Model::objectives` | method | bound | Model.objectives; Model.create_objectives | `child` |
| `core::Model::parameters` | method | bound | Model.parameters; Model.create_parameters | `child` |
| `core::Model::ports` | method | bound | Model.ports; Model.create_ports | `child` |
| `core::Model::qual_species` | method | bound | Model.qual_species; Model.create_qual_species | `child` |
| `core::Model::reactions` | method | bound | Model.reactions; Model.create_reactions | `child` |
| `core::Model::replaced_by` | method (SBase) | bound | Model.replaced_by | `trait-accessor` |
| `core::Model::replaced_elements` | method (SBase) | bound | Model.replaced_elements | `trait-accessor` |
| `core::Model::rules` | method | bound | Model.rules; Model.create_rules | `child` |
| `core::Model::sbml_root` | method (SBase) | bound | Model.sbml_root | `sbase` |
| `core::Model::sbo_term` | method (SBase) | bound | Model.sbo_term | `trait-accessor` |
| `core::Model::set_active_objective` | method | bound | Model.set_active_objective | `wrapper-accessor` |
| `core::Model::species` | method | bound | Model.species; Model.create_species | `child` |
| `core::Model::species_types` | method | bound | Model.species_types; Model.create_species_types | `child` |
| `core::Model::strict` | method | bound | Model.strict | `property` |
| `core::Model::submodels` | method | bound | Model.submodels; Model.create_submodels | `child` |
| `core::Model::substance_units` | method | bound | Model.substance_units | `property` |
| `core::Model::time_units` | method | bound | Model.time_units | `property` |
| `core::Model::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::Model::transitions` | method | bound | Model.transitions; Model.create_transitions | `child` |
| `core::Model::try_downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `core::Model::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::Model::try_from_element` | method (SbmlObject) | bound | Model.try_from_element | `sbml-object-identity` |
| `core::Model::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::Model::type_id` | method (Any) | not bound | - | `standard` |
| `core::Model::uncertainties` | method (SBase) | bound | Model.uncertainties | `trait-accessor` |
| `core::Model::uncertainty` | method (SBase) | bound | Model.uncertainty | `trait-accessor` |
| `core::Model::unit_definitions` | method | bound | Model.unit_definitions; Model.create_unit_definitions | `child` |
| `core::Model::volume_units` | method | bound | Model.volume_units | `property` |
| `core::Model::xml_element` | method (XmlWrapper) | bound | Model.element | `xml-wrapper` |
| `core::ModifierSpeciesReference` | struct | bound | ModifierSpeciesReference | `wrapper-type` |
| `core::ModifierSpeciesReference::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::ModifierSpeciesReference::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | ModifierSpeciesReference.ELEMENT_NAME | `sbml-object-identity` |
| `core::ModifierSpeciesReference::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | ModifierSpeciesReference.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::ModifierSpeciesReference::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::ModifierSpeciesReference::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::ModifierSpeciesReference::XSI_TYPE` | associatedconstant (SbmlObject) | bound | ModifierSpeciesReference.XSI_TYPE | `sbml-object-identity` |
| `core::ModifierSpeciesReference::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::ModifierSpeciesReference::annotation` | method (SBase) | bound | ModifierSpeciesReference.annotation | `trait-accessor` |
| `core::ModifierSpeciesReference::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::ModifierSpeciesReference::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::ModifierSpeciesReference::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::ModifierSpeciesReference::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::ModifierSpeciesReference::cbo_term` | method (SBase) | bound | ModifierSpeciesReference.cbo_term | `trait-accessor` |
| `core::ModifierSpeciesReference::changed_maths` | method (SBase) | bound | ModifierSpeciesReference.changed_maths | `trait-accessor` |
| `core::ModifierSpeciesReference::clone` | method (Clone) | not bound | - | `standard` |
| `core::ModifierSpeciesReference::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::ModifierSpeciesReference::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::ModifierSpeciesReference::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::ModifierSpeciesReference::compartment_reference` | method (SimpleSpeciesReference) | bound | ModifierSpeciesReference.compartment_reference | `trait-accessor` |
| `core::ModifierSpeciesReference::dimensions` | method (SBase) | bound | ModifierSpeciesReference.dimensions | `trait-accessor` |
| `core::ModifierSpeciesReference::element_names` | method (SbmlObject) | bound | ModifierSpeciesReference.element_names | `sbml-object-identity` |
| `core::ModifierSpeciesReference::fmt` | method (Debug) | not bound | - | `standard` |
| `core::ModifierSpeciesReference::from` | method (From) | not bound | - | `standard` |
| `core::ModifierSpeciesReference::id` | method (SBase) | bound | ModifierSpeciesReference.id | `trait-accessor` |
| `core::ModifierSpeciesReference::indices` | method (SBase) | bound | ModifierSpeciesReference.indices | `trait-accessor` |
| `core::ModifierSpeciesReference::into` | method (Into) | not bound | - | `standard` |
| `core::ModifierSpeciesReference::is_element` | method (SbmlObject) | bound | ModifierSpeciesReference.is_element | `sbml-object-identity` |
| `core::ModifierSpeciesReference::matches_element` | method (SbmlObject) | bound | ModifierSpeciesReference.matches_element | `sbml-object-identity` |
| `core::ModifierSpeciesReference::meta_id` | method (SBase) | bound | ModifierSpeciesReference.meta_id | `trait-accessor` |
| `core::ModifierSpeciesReference::name` | method (SBase) | bound | ModifierSpeciesReference.name | `trait-accessor` |
| `core::ModifierSpeciesReference::new` | method | bound | ModifierSpeciesReference.new | `constructor` |
| `core::ModifierSpeciesReference::new_empty` | method | bound | ModifierSpeciesReference.new_empty | `constructor` |
| `core::ModifierSpeciesReference::notes` | method (SBase) | bound | ModifierSpeciesReference.notes | `trait-accessor` |
| `core::ModifierSpeciesReference::replaced_by` | method (SBase) | bound | ModifierSpeciesReference.replaced_by | `trait-accessor` |
| `core::ModifierSpeciesReference::replaced_elements` | method (SBase) | bound | ModifierSpeciesReference.replaced_elements | `trait-accessor` |
| `core::ModifierSpeciesReference::sbml_root` | method (SBase) | bound | ModifierSpeciesReference.sbml_root | `sbase` |
| `core::ModifierSpeciesReference::sbo_term` | method (SBase) | bound | ModifierSpeciesReference.sbo_term | `trait-accessor` |
| `core::ModifierSpeciesReference::species` | method (SimpleSpeciesReference) | bound | ModifierSpeciesReference.species | `trait-accessor` |
| `core::ModifierSpeciesReference::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::ModifierSpeciesReference::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::ModifierSpeciesReference::try_from_element` | method (SbmlObject) | bound | ModifierSpeciesReference.try_from_element | `sbml-object-identity` |
| `core::ModifierSpeciesReference::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::ModifierSpeciesReference::type_id` | method (Any) | not bound | - | `standard` |
| `core::ModifierSpeciesReference::uncertainties` | method (SBase) | bound | ModifierSpeciesReference.uncertainties | `trait-accessor` |
| `core::ModifierSpeciesReference::uncertainty` | method (SBase) | bound | ModifierSpeciesReference.uncertainty | `trait-accessor` |
| `core::ModifierSpeciesReference::xml_element` | method (XmlWrapper) | bound | ModifierSpeciesReference.element | `xml-wrapper` |
| `core::Parameter` | struct | bound | Parameter | `wrapper-type` |
| `core::Parameter::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::Parameter::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Parameter.ELEMENT_NAME | `sbml-object-identity` |
| `core::Parameter::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Parameter.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::Parameter::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::Parameter::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::Parameter::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Parameter.XSI_TYPE | `sbml-object-identity` |
| `core::Parameter::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::Parameter::annotation` | method (SBase) | bound | Parameter.annotation | `trait-accessor` |
| `core::Parameter::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::Parameter::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::Parameter::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Parameter::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Parameter::cbo_term` | method (SBase) | bound | Parameter.cbo_term | `trait-accessor` |
| `core::Parameter::changed_maths` | method (SBase) | bound | Parameter.changed_maths | `trait-accessor` |
| `core::Parameter::clone` | method (Clone) | not bound | - | `standard` |
| `core::Parameter::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::Parameter::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::Parameter::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::Parameter::constant` | method | bound | Parameter.constant | `property` |
| `core::Parameter::dimensions` | method (SBase) | bound | Parameter.dimensions | `trait-accessor` |
| `core::Parameter::element_names` | method (SbmlObject) | bound | Parameter.element_names | `sbml-object-identity` |
| `core::Parameter::fmt` | method (Debug) | not bound | - | `standard` |
| `core::Parameter::from` | method (From) | not bound | - | `standard` |
| `core::Parameter::id` | method | bound | Parameter.id | `property` |
| `core::Parameter::indices` | method (SBase) | bound | Parameter.indices | `trait-accessor` |
| `core::Parameter::into` | method (Into) | not bound | - | `standard` |
| `core::Parameter::is_element` | method (SbmlObject) | bound | Parameter.is_element | `sbml-object-identity` |
| `core::Parameter::matches_element` | method (SbmlObject) | bound | Parameter.matches_element | `sbml-object-identity` |
| `core::Parameter::meta_id` | method (SBase) | bound | Parameter.meta_id | `trait-accessor` |
| `core::Parameter::name` | method (SBase) | bound | Parameter.name | `trait-accessor` |
| `core::Parameter::new` | method | bound | Parameter.new | `constructor` |
| `core::Parameter::new_empty` | method | bound | Parameter.new_empty | `constructor` |
| `core::Parameter::notes` | method (SBase) | bound | Parameter.notes | `trait-accessor` |
| `core::Parameter::replaced_by` | method (SBase) | bound | Parameter.replaced_by | `trait-accessor` |
| `core::Parameter::replaced_elements` | method (SBase) | bound | Parameter.replaced_elements | `trait-accessor` |
| `core::Parameter::sbml_root` | method (SBase) | bound | Parameter.sbml_root | `sbase` |
| `core::Parameter::sbo_term` | method (SBase) | bound | Parameter.sbo_term | `trait-accessor` |
| `core::Parameter::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::Parameter::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::Parameter::try_from_element` | method (SbmlObject) | bound | Parameter.try_from_element | `sbml-object-identity` |
| `core::Parameter::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::Parameter::type_id` | method (Any) | not bound | - | `standard` |
| `core::Parameter::uncertainties` | method (SBase) | bound | Parameter.uncertainties | `trait-accessor` |
| `core::Parameter::uncertainty` | method (SBase) | bound | Parameter.uncertainty | `trait-accessor` |
| `core::Parameter::units` | method | bound | Parameter.units | `property` |
| `core::Parameter::value` | method | bound | Parameter.value | `property` |
| `core::Parameter::xml_element` | method (XmlWrapper) | bound | Parameter.element | `xml-wrapper` |
| `core::Priority` | struct | bound | Priority | `wrapper-type` |
| `core::Priority::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::Priority::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Priority.ELEMENT_NAME | `sbml-object-identity` |
| `core::Priority::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Priority.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::Priority::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::Priority::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::Priority::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Priority.XSI_TYPE | `sbml-object-identity` |
| `core::Priority::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::Priority::annotation` | method (SBase) | bound | Priority.annotation | `trait-accessor` |
| `core::Priority::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::Priority::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::Priority::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Priority::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Priority::cbo_term` | method (SBase) | bound | Priority.cbo_term | `trait-accessor` |
| `core::Priority::changed_maths` | method (SBase) | bound | Priority.changed_maths | `trait-accessor` |
| `core::Priority::clone` | method (Clone) | not bound | - | `standard` |
| `core::Priority::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::Priority::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::Priority::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::Priority::default` | method (XmlDefault) | bound | Priority.default | `xml-default` |
| `core::Priority::dimensions` | method (SBase) | bound | Priority.dimensions | `trait-accessor` |
| `core::Priority::element_names` | method (SbmlObject) | bound | Priority.element_names | `sbml-object-identity` |
| `core::Priority::fmt` | method (Debug) | not bound | - | `standard` |
| `core::Priority::from` | method (From) | not bound | - | `standard` |
| `core::Priority::id` | method (SBase) | bound | Priority.id | `trait-accessor` |
| `core::Priority::indices` | method (SBase) | bound | Priority.indices | `trait-accessor` |
| `core::Priority::into` | method (Into) | not bound | - | `standard` |
| `core::Priority::is_element` | method (SbmlObject) | bound | Priority.is_element | `sbml-object-identity` |
| `core::Priority::matches_element` | method (SbmlObject) | bound | Priority.matches_element | `sbml-object-identity` |
| `core::Priority::math` | method | bound | Priority.math; Priority.create_math | `child` |
| `core::Priority::math_node` | method | bound | Priority.math_node | `math-accessor` |
| `core::Priority::meta_id` | method (SBase) | bound | Priority.meta_id | `trait-accessor` |
| `core::Priority::name` | method (SBase) | bound | Priority.name | `trait-accessor` |
| `core::Priority::new_empty` | method | bound | Priority.new_empty | `constructor` |
| `core::Priority::notes` | method (SBase) | bound | Priority.notes | `trait-accessor` |
| `core::Priority::replaced_by` | method (SBase) | bound | Priority.replaced_by | `trait-accessor` |
| `core::Priority::replaced_elements` | method (SBase) | bound | Priority.replaced_elements | `trait-accessor` |
| `core::Priority::sbml_root` | method (SBase) | bound | Priority.sbml_root | `sbase` |
| `core::Priority::sbo_term` | method (SBase) | bound | Priority.sbo_term | `trait-accessor` |
| `core::Priority::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::Priority::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::Priority::try_from_element` | method (SbmlObject) | bound | Priority.try_from_element | `sbml-object-identity` |
| `core::Priority::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::Priority::type_id` | method (Any) | not bound | - | `standard` |
| `core::Priority::uncertainties` | method (SBase) | bound | Priority.uncertainties | `trait-accessor` |
| `core::Priority::uncertainty` | method (SBase) | bound | Priority.uncertainty | `trait-accessor` |
| `core::Priority::xml_element` | method (XmlWrapper) | bound | Priority.element | `xml-wrapper` |
| `core::RateRule` | struct | bound | RateRule | `wrapper-type` |
| `core::RateRule::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::RateRule::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | RateRule.ELEMENT_NAME | `sbml-object-identity` |
| `core::RateRule::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | RateRule.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::RateRule::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::RateRule::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::RateRule::XSI_TYPE` | associatedconstant (SbmlObject) | bound | RateRule.XSI_TYPE | `sbml-object-identity` |
| `core::RateRule::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::RateRule::annotation` | method (SBase) | bound | RateRule.annotation | `trait-accessor` |
| `core::RateRule::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::RateRule::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::RateRule::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::RateRule::cast_from_super` | method (XmlSubtype) | bound | RateRule.cast_from_super | `subtype-cast` |
| `core::RateRule::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::RateRule::cbo_term` | method (SBase) | bound | RateRule.cbo_term | `trait-accessor` |
| `core::RateRule::changed_maths` | method (SBase) | bound | RateRule.changed_maths | `trait-accessor` |
| `core::RateRule::clone` | method (Clone) | not bound | - | `standard` |
| `core::RateRule::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::RateRule::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::RateRule::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::RateRule::dimensions` | method (SBase) | bound | RateRule.dimensions | `trait-accessor` |
| `core::RateRule::element_names` | method (SbmlObject) | bound | RateRule.element_names | `sbml-object-identity` |
| `core::RateRule::expected_tag_name` | method (XmlNamedSubtype) | bound | RateRule.expected_tag_name | `subtype-cast` |
| `core::RateRule::fmt` | method (Debug) | not bound | - | `standard` |
| `core::RateRule::from` | method (From) | not bound | - | `standard` |
| `core::RateRule::id` | method (SBase) | bound | RateRule.id | `trait-accessor` |
| `core::RateRule::indices` | method (SBase) | bound | RateRule.indices | `trait-accessor` |
| `core::RateRule::into` | method (Into) | not bound | - | `standard` |
| `core::RateRule::is_element` | method (SbmlObject) | bound | RateRule.is_element | `sbml-object-identity` |
| `core::RateRule::matches_element` | method (SbmlObject) | bound | RateRule.matches_element | `sbml-object-identity` |
| `core::RateRule::math` | method (Rule) | bound | RateRule.math | `trait-accessor` |
| `core::RateRule::math_node` | method (Rule) | bound | RateRule.math_node | `trait-accessor` |
| `core::RateRule::meta_id` | method (SBase) | bound | RateRule.meta_id | `trait-accessor` |
| `core::RateRule::name` | method (SBase) | bound | RateRule.name | `trait-accessor` |
| `core::RateRule::new` | method | bound | RateRule.new | `constructor` |
| `core::RateRule::new_empty` | method | bound | RateRule.new_empty | `constructor` |
| `core::RateRule::notes` | method (SBase) | bound | RateRule.notes | `trait-accessor` |
| `core::RateRule::replaced_by` | method (SBase) | bound | RateRule.replaced_by | `trait-accessor` |
| `core::RateRule::replaced_elements` | method (SBase) | bound | RateRule.replaced_elements | `trait-accessor` |
| `core::RateRule::sbml_root` | method (SBase) | bound | RateRule.sbml_root | `sbase` |
| `core::RateRule::sbo_term` | method (SBase) | bound | RateRule.sbo_term | `trait-accessor` |
| `core::RateRule::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::RateRule::try_cast_from_super` | method (XmlSubtype) | bound | RateRule.try_cast_from_super | `subtype-cast` |
| `core::RateRule::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::RateRule::try_from_element` | method (SbmlObject) | bound | RateRule.try_from_element | `sbml-object-identity` |
| `core::RateRule::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::RateRule::type_id` | method (Any) | not bound | - | `standard` |
| `core::RateRule::uncertainties` | method (SBase) | bound | RateRule.uncertainties | `trait-accessor` |
| `core::RateRule::uncertainty` | method (SBase) | bound | RateRule.uncertainty | `trait-accessor` |
| `core::RateRule::upcast` | method (XmlSubtype) | bound | RateRule.upcast | `subtype-cast` |
| `core::RateRule::variable` | method | bound | RateRule.variable | `property` |
| `core::RateRule::xml_element` | method (XmlWrapper) | bound | RateRule.element | `xml-wrapper` |
| `core::Reaction` | struct | bound | Reaction | `wrapper-type` |
| `core::Reaction::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::Reaction::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Reaction.ELEMENT_NAME | `sbml-object-identity` |
| `core::Reaction::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Reaction.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::Reaction::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::Reaction::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::Reaction::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Reaction.XSI_TYPE | `sbml-object-identity` |
| `core::Reaction::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::Reaction::annotation` | method (SBase) | bound | Reaction.annotation | `trait-accessor` |
| `core::Reaction::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::Reaction::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::Reaction::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Reaction::cast_from_super` | method (XmlSubtype) | not bound | - | `blanket-listing` |
| `core::Reaction::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Reaction::cbo_term` | method (SBase) | bound | Reaction.cbo_term | `trait-accessor` |
| `core::Reaction::changed_maths` | method (SBase) | bound | Reaction.changed_maths | `trait-accessor` |
| `core::Reaction::clone` | method (Clone) | not bound | - | `standard` |
| `core::Reaction::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::Reaction::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::Reaction::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::Reaction::compartment` | method | bound | Reaction.compartment | `property` |
| `core::Reaction::dimensions` | method (SBase) | bound | Reaction.dimensions | `trait-accessor` |
| `core::Reaction::downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `core::Reaction::element_names` | method (SbmlObject) | bound | Reaction.element_names | `sbml-object-identity` |
| `core::Reaction::expected_tag_name` | method (XmlNamedSubtype) | not bound | - | `blanket-listing` |
| `core::Reaction::fmt` | method (Debug) | not bound | - | `standard` |
| `core::Reaction::from` | method (From) | not bound | - | `standard` |
| `core::Reaction::id` | method | bound | Reaction.id | `property` |
| `core::Reaction::indices` | method (SBase) | bound | Reaction.indices | `trait-accessor` |
| `core::Reaction::into` | method (Into) | not bound | - | `standard` |
| `core::Reaction::is_element` | method (SbmlObject) | bound | Reaction.is_element | `sbml-object-identity` |
| `core::Reaction::is_instance` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `core::Reaction::is_intra_species_reaction` | method | bound | Reaction.is_intra_species_reaction | `property` |
| `core::Reaction::kinetic_law` | method | bound | Reaction.kinetic_law; Reaction.create_kinetic_law | `child` |
| `core::Reaction::matches_element` | method (SbmlObject) | bound | Reaction.matches_element | `sbml-object-identity` |
| `core::Reaction::meta_id` | method (SBase) | bound | Reaction.meta_id | `trait-accessor` |
| `core::Reaction::modifiers` | method | bound | Reaction.modifiers; Reaction.create_modifiers | `child` |
| `core::Reaction::name` | method (SBase) | bound | Reaction.name | `trait-accessor` |
| `core::Reaction::new` | method | bound | Reaction.new | `constructor` |
| `core::Reaction::new_empty` | method | bound | Reaction.new_empty | `constructor` |
| `core::Reaction::notes` | method (SBase) | bound | Reaction.notes | `trait-accessor` |
| `core::Reaction::products` | method | bound | Reaction.products; Reaction.create_products | `child` |
| `core::Reaction::reactants` | method | bound | Reaction.reactants; Reaction.create_reactants | `child` |
| `core::Reaction::replaced_by` | method (SBase) | bound | Reaction.replaced_by | `trait-accessor` |
| `core::Reaction::replaced_elements` | method (SBase) | bound | Reaction.replaced_elements | `trait-accessor` |
| `core::Reaction::reversible` | method | bound | Reaction.reversible | `property` |
| `core::Reaction::sbml_root` | method (SBase) | bound | Reaction.sbml_root | `sbase` |
| `core::Reaction::sbo_term` | method (SBase) | bound | Reaction.sbo_term | `trait-accessor` |
| `core::Reaction::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::Reaction::try_cast_from_super` | method (XmlSubtype) | not bound | - | `blanket-listing` |
| `core::Reaction::try_downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `core::Reaction::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::Reaction::try_from_element` | method (SbmlObject) | bound | Reaction.try_from_element | `sbml-object-identity` |
| `core::Reaction::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::Reaction::type_id` | method (Any) | not bound | - | `standard` |
| `core::Reaction::uncertainties` | method (SBase) | bound | Reaction.uncertainties | `trait-accessor` |
| `core::Reaction::uncertainty` | method (SBase) | bound | Reaction.uncertainty | `trait-accessor` |
| `core::Reaction::upcast` | method (XmlSubtype) | not bound | - | `blanket-listing` |
| `core::Reaction::xml_element` | method (XmlWrapper) | bound | Reaction.element | `xml-wrapper` |
| `core::Rule` | trait | not bound | - | `trait` |
| `core::RuleTypes` | enum | not bound | - | `structural-enum` |
| `core::RuleTypes::Algebraic` | variant | not bound | - | `structural-enum` |
| `core::RuleTypes::Assignment` | variant | not bound | - | `structural-enum` |
| `core::RuleTypes::Error` | associatedtype (TryFrom) | not bound | - | `structural-enum` |
| `core::RuleTypes::Other` | variant | not bound | - | `structural-enum` |
| `core::RuleTypes::Rate` | variant | not bound | - | `structural-enum` |
| `core::RuleTypes::borrow` | method (Borrow) | not bound | - | `structural-enum` |
| `core::RuleTypes::borrow_mut` | method (BorrowMut) | not bound | - | `structural-enum` |
| `core::RuleTypes::fmt` | method (Debug) | not bound | - | `structural-enum` |
| `core::RuleTypes::from` | method (From) | not bound | - | `structural-enum` |
| `core::RuleTypes::into` | method (Into) | not bound | - | `structural-enum` |
| `core::RuleTypes::try_from` | method (TryFrom) | not bound | - | `structural-enum` |
| `core::RuleTypes::try_into` | method (TryInto) | not bound | - | `structural-enum` |
| `core::RuleTypes::type_id` | method (Any) | not bound | - | `structural-enum` |
| `core::SBase` | trait | not bound | - | `trait` |
| `core::SId` | struct | not bound | - | `value-newtype` |
| `core::SId::Error` | associatedtype (TryFrom) | not bound | - | `value-newtype` |
| `core::SId::Owned` | associatedtype (ToOwned) | not bound | - | `value-newtype` |
| `core::SId::__clone_box` | method (DynClone) | not bound | - | `value-newtype` |
| `core::SId::as_str` | method | not bound | - | `value-newtype` |
| `core::SId::borrow` | method (Borrow) | not bound | - | `value-newtype` |
| `core::SId::borrow_mut` | method (BorrowMut) | not bound | - | `value-newtype` |
| `core::SId::clone` | method (Clone) | not bound | - | `value-newtype` |
| `core::SId::clone_from` | method (Clone) | not bound | - | `value-newtype` |
| `core::SId::clone_into` | method (ToOwned) | not bound | - | `value-newtype` |
| `core::SId::clone_to_uninit` | method (CloneToUninit) | not bound | - | `value-newtype` |
| `core::SId::eq` | method (PartialEq) | not bound | - | `value-newtype` |
| `core::SId::fmt` | method (Debug) | not bound | - | `value-newtype` |
| `core::SId::from` | method (From) | not bound | - | `value-newtype` |
| `core::SId::hash` | method (Hash) | not bound | - | `value-newtype` |
| `core::SId::hash_slice` | method (Hash) | not bound | - | `value-newtype` |
| `core::SId::into` | method (Into) | not bound | - | `value-newtype` |
| `core::SId::ne` | method (PartialEq) | not bound | - | `value-newtype` |
| `core::SId::set` | method (XmlPropertyType) | not bound | - | `value-newtype` |
| `core::SId::to_owned` | method (ToOwned) | not bound | - | `value-newtype` |
| `core::SId::to_string` | method (ToString) | not bound | - | `value-newtype` |
| `core::SId::trims_whitespace` | method (XmlPropertyType) | not bound | - | `value-newtype` |
| `core::SId::try_from` | method (TryFrom) | not bound | - | `value-newtype` |
| `core::SId::try_get` | method (XmlPropertyType) | not bound | - | `value-newtype` |
| `core::SId::try_into` | method (TryInto) | not bound | - | `value-newtype` |
| `core::SId::type_id` | method (Any) | not bound | - | `value-newtype` |
| `core::SboTerm` | struct | not bound | - | `value-newtype` |
| `core::SboTerm::Error` | associatedtype (TryFrom) | not bound | - | `value-newtype` |
| `core::SboTerm::Owned` | associatedtype (ToOwned) | not bound | - | `value-newtype` |
| `core::SboTerm::__clone_box` | method (DynClone) | not bound | - | `value-newtype` |
| `core::SboTerm::as_str` | method | not bound | - | `value-newtype` |
| `core::SboTerm::borrow` | method (Borrow) | not bound | - | `value-newtype` |
| `core::SboTerm::borrow_mut` | method (BorrowMut) | not bound | - | `value-newtype` |
| `core::SboTerm::clone` | method (Clone) | not bound | - | `value-newtype` |
| `core::SboTerm::clone_from` | method (Clone) | not bound | - | `value-newtype` |
| `core::SboTerm::clone_into` | method (ToOwned) | not bound | - | `value-newtype` |
| `core::SboTerm::clone_to_uninit` | method (CloneToUninit) | not bound | - | `value-newtype` |
| `core::SboTerm::eq` | method (PartialEq) | not bound | - | `value-newtype` |
| `core::SboTerm::fmt` | method (Debug) | not bound | - | `value-newtype` |
| `core::SboTerm::from` | method (From) | not bound | - | `value-newtype` |
| `core::SboTerm::hash` | method (Hash) | not bound | - | `value-newtype` |
| `core::SboTerm::hash_slice` | method (Hash) | not bound | - | `value-newtype` |
| `core::SboTerm::into` | method (Into) | not bound | - | `value-newtype` |
| `core::SboTerm::ne` | method (PartialEq) | not bound | - | `value-newtype` |
| `core::SboTerm::set` | method (XmlPropertyType) | not bound | - | `value-newtype` |
| `core::SboTerm::to_owned` | method (ToOwned) | not bound | - | `value-newtype` |
| `core::SboTerm::to_string` | method (ToString) | not bound | - | `value-newtype` |
| `core::SboTerm::trims_whitespace` | method (XmlPropertyType) | not bound | - | `value-newtype` |
| `core::SboTerm::try_from` | method (TryFrom) | not bound | - | `value-newtype` |
| `core::SboTerm::try_get` | method (XmlPropertyType) | not bound | - | `value-newtype` |
| `core::SboTerm::try_into` | method (TryInto) | not bound | - | `value-newtype` |
| `core::SboTerm::type_id` | method (Any) | not bound | - | `value-newtype` |
| `core::SimpleSpeciesReference` | trait | not bound | - | `trait` |
| `core::Species` | struct | bound | Species | `wrapper-type` |
| `core::Species::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::Species::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Species.ELEMENT_NAME | `sbml-object-identity` |
| `core::Species::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Species.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::Species::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::Species::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::Species::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Species.XSI_TYPE | `sbml-object-identity` |
| `core::Species::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::Species::annotation` | method (SBase) | bound | Species.annotation | `trait-accessor` |
| `core::Species::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::Species::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::Species::boundary_condition` | method | bound | Species.boundary_condition | `property` |
| `core::Species::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Species::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Species::cbo_term` | method (SBase) | bound | Species.cbo_term | `trait-accessor` |
| `core::Species::changed_maths` | method (SBase) | bound | Species.changed_maths | `trait-accessor` |
| `core::Species::clone` | method (Clone) | not bound | - | `standard` |
| `core::Species::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::Species::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::Species::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::Species::compartment` | method | bound | Species.compartment | `property` |
| `core::Species::constant` | method | bound | Species.constant | `property` |
| `core::Species::conversion_factor` | method | bound | Species.conversion_factor | `property` |
| `core::Species::dimensions` | method (SBase) | bound | Species.dimensions | `trait-accessor` |
| `core::Species::downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `core::Species::element_names` | method (SbmlObject) | bound | Species.element_names | `sbml-object-identity` |
| `core::Species::expected_tag_name` | method (XmlNamedSubtype) | not bound | - | `blanket-listing` |
| `core::Species::fmt` | method (Debug) | not bound | - | `standard` |
| `core::Species::from` | method (From) | not bound | - | `standard` |
| `core::Species::has_only_substance_units` | method | bound | Species.has_only_substance_units | `property` |
| `core::Species::id` | method | bound | Species.id | `property` |
| `core::Species::indices` | method (SBase) | bound | Species.indices | `trait-accessor` |
| `core::Species::initial_amount` | method | bound | Species.initial_amount | `property` |
| `core::Species::initial_concentration` | method | bound | Species.initial_concentration | `property` |
| `core::Species::into` | method (Into) | not bound | - | `standard` |
| `core::Species::is_element` | method (SbmlObject) | bound | Species.is_element | `sbml-object-identity` |
| `core::Species::is_instance` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `core::Species::matches_element` | method (SbmlObject) | bound | Species.matches_element | `sbml-object-identity` |
| `core::Species::meta_id` | method (SBase) | bound | Species.meta_id | `trait-accessor` |
| `core::Species::name` | method (SBase) | bound | Species.name | `trait-accessor` |
| `core::Species::new` | method | bound | Species.new | `constructor` |
| `core::Species::new_empty` | method | bound | Species.new_empty | `constructor` |
| `core::Species::notes` | method (SBase) | bound | Species.notes | `trait-accessor` |
| `core::Species::outward_binding_sites` | method | bound | Species.outward_binding_sites; Species.create_outward_binding_sites | `child` |
| `core::Species::replaced_by` | method (SBase) | bound | Species.replaced_by | `trait-accessor` |
| `core::Species::replaced_elements` | method (SBase) | bound | Species.replaced_elements | `trait-accessor` |
| `core::Species::sbml_root` | method (SBase) | bound | Species.sbml_root | `sbase` |
| `core::Species::sbo_term` | method (SBase) | bound | Species.sbo_term | `trait-accessor` |
| `core::Species::species_features` | method | bound | Species.species_features; Species.create_species_features | `child` |
| `core::Species::species_type` | method | bound | Species.species_type | `property` |
| `core::Species::substance_units` | method | bound | Species.substance_units | `property` |
| `core::Species::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::Species::try_downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `core::Species::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::Species::try_from_element` | method (SbmlObject) | bound | Species.try_from_element | `sbml-object-identity` |
| `core::Species::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::Species::type_id` | method (Any) | not bound | - | `standard` |
| `core::Species::uncertainties` | method (SBase) | bound | Species.uncertainties | `trait-accessor` |
| `core::Species::uncertainty` | method (SBase) | bound | Species.uncertainty | `trait-accessor` |
| `core::Species::xml_element` | method (XmlWrapper) | bound | Species.element | `xml-wrapper` |
| `core::SpeciesReference` | struct | bound | SpeciesReference | `wrapper-type` |
| `core::SpeciesReference::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::SpeciesReference::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | SpeciesReference.ELEMENT_NAME | `sbml-object-identity` |
| `core::SpeciesReference::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | SpeciesReference.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::SpeciesReference::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::SpeciesReference::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::SpeciesReference::XSI_TYPE` | associatedconstant (SbmlObject) | bound | SpeciesReference.XSI_TYPE | `sbml-object-identity` |
| `core::SpeciesReference::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::SpeciesReference::annotation` | method (SBase) | bound | SpeciesReference.annotation | `trait-accessor` |
| `core::SpeciesReference::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::SpeciesReference::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::SpeciesReference::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::SpeciesReference::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::SpeciesReference::cbo_term` | method (SBase) | bound | SpeciesReference.cbo_term | `trait-accessor` |
| `core::SpeciesReference::changed_maths` | method (SBase) | bound | SpeciesReference.changed_maths | `trait-accessor` |
| `core::SpeciesReference::clone` | method (Clone) | not bound | - | `standard` |
| `core::SpeciesReference::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::SpeciesReference::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::SpeciesReference::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::SpeciesReference::compartment_reference` | method (SimpleSpeciesReference) | bound | SpeciesReference.compartment_reference | `trait-accessor` |
| `core::SpeciesReference::constant` | method | bound | SpeciesReference.constant | `property` |
| `core::SpeciesReference::dimensions` | method (SBase) | bound | SpeciesReference.dimensions | `trait-accessor` |
| `core::SpeciesReference::element_names` | method (SbmlObject) | bound | SpeciesReference.element_names | `sbml-object-identity` |
| `core::SpeciesReference::fmt` | method (Debug) | not bound | - | `standard` |
| `core::SpeciesReference::from` | method (From) | not bound | - | `standard` |
| `core::SpeciesReference::id` | method (SBase) | bound | SpeciesReference.id | `trait-accessor` |
| `core::SpeciesReference::indices` | method (SBase) | bound | SpeciesReference.indices | `trait-accessor` |
| `core::SpeciesReference::into` | method (Into) | not bound | - | `standard` |
| `core::SpeciesReference::is_element` | method (SbmlObject) | bound | SpeciesReference.is_element | `sbml-object-identity` |
| `core::SpeciesReference::matches_element` | method (SbmlObject) | bound | SpeciesReference.matches_element | `sbml-object-identity` |
| `core::SpeciesReference::meta_id` | method (SBase) | bound | SpeciesReference.meta_id | `trait-accessor` |
| `core::SpeciesReference::name` | method (SBase) | bound | SpeciesReference.name | `trait-accessor` |
| `core::SpeciesReference::new` | method | bound | SpeciesReference.new | `constructor` |
| `core::SpeciesReference::new_empty` | method | bound | SpeciesReference.new_empty | `constructor` |
| `core::SpeciesReference::notes` | method (SBase) | bound | SpeciesReference.notes | `trait-accessor` |
| `core::SpeciesReference::replaced_by` | method (SBase) | bound | SpeciesReference.replaced_by | `trait-accessor` |
| `core::SpeciesReference::replaced_elements` | method (SBase) | bound | SpeciesReference.replaced_elements | `trait-accessor` |
| `core::SpeciesReference::sbml_root` | method (SBase) | bound | SpeciesReference.sbml_root | `sbase` |
| `core::SpeciesReference::sbo_term` | method (SBase) | bound | SpeciesReference.sbo_term | `trait-accessor` |
| `core::SpeciesReference::species` | method (SimpleSpeciesReference) | bound | SpeciesReference.species | `trait-accessor` |
| `core::SpeciesReference::species_type_component_maps` | method | bound | SpeciesReference.species_type_component_maps; SpeciesReference.create_species_type_component_maps | `child` |
| `core::SpeciesReference::stoichiometry` | method | bound | SpeciesReference.stoichiometry | `property` |
| `core::SpeciesReference::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::SpeciesReference::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::SpeciesReference::try_from_element` | method (SbmlObject) | bound | SpeciesReference.try_from_element | `sbml-object-identity` |
| `core::SpeciesReference::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::SpeciesReference::type_id` | method (Any) | not bound | - | `standard` |
| `core::SpeciesReference::uncertainties` | method (SBase) | bound | SpeciesReference.uncertainties | `trait-accessor` |
| `core::SpeciesReference::uncertainty` | method (SBase) | bound | SpeciesReference.uncertainty | `trait-accessor` |
| `core::SpeciesReference::xml_element` | method (XmlWrapper) | bound | SpeciesReference.element | `xml-wrapper` |
| `core::Trigger` | struct | bound | Trigger | `wrapper-type` |
| `core::Trigger::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::Trigger::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Trigger.ELEMENT_NAME | `sbml-object-identity` |
| `core::Trigger::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Trigger.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::Trigger::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::Trigger::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::Trigger::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Trigger.XSI_TYPE | `sbml-object-identity` |
| `core::Trigger::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::Trigger::annotation` | method (SBase) | bound | Trigger.annotation | `trait-accessor` |
| `core::Trigger::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::Trigger::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::Trigger::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Trigger::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Trigger::cbo_term` | method (SBase) | bound | Trigger.cbo_term | `trait-accessor` |
| `core::Trigger::changed_maths` | method (SBase) | bound | Trigger.changed_maths | `trait-accessor` |
| `core::Trigger::clone` | method (Clone) | not bound | - | `standard` |
| `core::Trigger::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::Trigger::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::Trigger::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::Trigger::default` | method (XmlDefault) | bound | Trigger.default | `xml-default` |
| `core::Trigger::dimensions` | method (SBase) | bound | Trigger.dimensions | `trait-accessor` |
| `core::Trigger::element_names` | method (SbmlObject) | bound | Trigger.element_names | `sbml-object-identity` |
| `core::Trigger::fmt` | method (Debug) | not bound | - | `standard` |
| `core::Trigger::from` | method (From) | not bound | - | `standard` |
| `core::Trigger::id` | method (SBase) | bound | Trigger.id | `trait-accessor` |
| `core::Trigger::indices` | method (SBase) | bound | Trigger.indices | `trait-accessor` |
| `core::Trigger::initial_value` | method | bound | Trigger.initial_value | `property` |
| `core::Trigger::into` | method (Into) | not bound | - | `standard` |
| `core::Trigger::is_element` | method (SbmlObject) | bound | Trigger.is_element | `sbml-object-identity` |
| `core::Trigger::matches_element` | method (SbmlObject) | bound | Trigger.matches_element | `sbml-object-identity` |
| `core::Trigger::math` | method | bound | Trigger.math; Trigger.create_math | `child` |
| `core::Trigger::math_node` | method | bound | Trigger.math_node | `math-accessor` |
| `core::Trigger::meta_id` | method (SBase) | bound | Trigger.meta_id | `trait-accessor` |
| `core::Trigger::name` | method (SBase) | bound | Trigger.name | `trait-accessor` |
| `core::Trigger::new` | method | bound | Trigger.new | `constructor` |
| `core::Trigger::new_empty` | method | bound | Trigger.new_empty | `constructor` |
| `core::Trigger::notes` | method (SBase) | bound | Trigger.notes | `trait-accessor` |
| `core::Trigger::persistent` | method | bound | Trigger.persistent | `property` |
| `core::Trigger::replaced_by` | method (SBase) | bound | Trigger.replaced_by | `trait-accessor` |
| `core::Trigger::replaced_elements` | method (SBase) | bound | Trigger.replaced_elements | `trait-accessor` |
| `core::Trigger::sbml_root` | method (SBase) | bound | Trigger.sbml_root | `sbase` |
| `core::Trigger::sbo_term` | method (SBase) | bound | Trigger.sbo_term | `trait-accessor` |
| `core::Trigger::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::Trigger::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::Trigger::try_from_element` | method (SbmlObject) | bound | Trigger.try_from_element | `sbml-object-identity` |
| `core::Trigger::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::Trigger::type_id` | method (Any) | not bound | - | `standard` |
| `core::Trigger::uncertainties` | method (SBase) | bound | Trigger.uncertainties | `trait-accessor` |
| `core::Trigger::uncertainty` | method (SBase) | bound | Trigger.uncertainty | `trait-accessor` |
| `core::Trigger::xml_element` | method (XmlWrapper) | bound | Trigger.element | `xml-wrapper` |
| `core::Unit` | struct | bound | Unit | `wrapper-type` |
| `core::Unit::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::Unit::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Unit.ELEMENT_NAME | `sbml-object-identity` |
| `core::Unit::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Unit.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::Unit::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::Unit::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::Unit::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Unit.XSI_TYPE | `sbml-object-identity` |
| `core::Unit::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::Unit::annotation` | method (SBase) | bound | Unit.annotation | `trait-accessor` |
| `core::Unit::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::Unit::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::Unit::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Unit::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::Unit::cbo_term` | method (SBase) | bound | Unit.cbo_term | `trait-accessor` |
| `core::Unit::changed_maths` | method (SBase) | bound | Unit.changed_maths | `trait-accessor` |
| `core::Unit::clone` | method (Clone) | not bound | - | `standard` |
| `core::Unit::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::Unit::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::Unit::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::Unit::default` | method (XmlDefault) | bound | Unit.default | `xml-default` |
| `core::Unit::dimensions` | method (SBase) | bound | Unit.dimensions | `trait-accessor` |
| `core::Unit::element_names` | method (SbmlObject) | bound | Unit.element_names | `sbml-object-identity` |
| `core::Unit::exponent` | method | bound | Unit.exponent | `property` |
| `core::Unit::fmt` | method (Debug) | not bound | - | `standard` |
| `core::Unit::from` | method (From) | not bound | - | `standard` |
| `core::Unit::id` | method (SBase) | bound | Unit.id | `trait-accessor` |
| `core::Unit::indices` | method (SBase) | bound | Unit.indices | `trait-accessor` |
| `core::Unit::into` | method (Into) | not bound | - | `standard` |
| `core::Unit::is_element` | method (SbmlObject) | bound | Unit.is_element | `sbml-object-identity` |
| `core::Unit::kind` | method | bound | Unit.kind | `property` |
| `core::Unit::matches_element` | method (SbmlObject) | bound | Unit.matches_element | `sbml-object-identity` |
| `core::Unit::meta_id` | method (SBase) | bound | Unit.meta_id | `trait-accessor` |
| `core::Unit::multiplier` | method | bound | Unit.multiplier | `property` |
| `core::Unit::name` | method (SBase) | bound | Unit.name | `trait-accessor` |
| `core::Unit::new_empty` | method | bound | Unit.new_empty | `constructor` |
| `core::Unit::notes` | method (SBase) | bound | Unit.notes | `trait-accessor` |
| `core::Unit::replaced_by` | method (SBase) | bound | Unit.replaced_by | `trait-accessor` |
| `core::Unit::replaced_elements` | method (SBase) | bound | Unit.replaced_elements | `trait-accessor` |
| `core::Unit::sbml_root` | method (SBase) | bound | Unit.sbml_root | `sbase` |
| `core::Unit::sbo_term` | method (SBase) | bound | Unit.sbo_term | `trait-accessor` |
| `core::Unit::scale` | method | bound | Unit.scale | `property` |
| `core::Unit::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::Unit::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::Unit::try_from_element` | method (SbmlObject) | bound | Unit.try_from_element | `sbml-object-identity` |
| `core::Unit::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::Unit::type_id` | method (Any) | not bound | - | `standard` |
| `core::Unit::uncertainties` | method (SBase) | bound | Unit.uncertainties | `trait-accessor` |
| `core::Unit::uncertainty` | method (SBase) | bound | Unit.uncertainty | `trait-accessor` |
| `core::Unit::xml_element` | method (XmlWrapper) | bound | Unit.element | `xml-wrapper` |
| `core::UnitDefinition` | struct | bound | UnitDefinition | `wrapper-type` |
| `core::UnitDefinition::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `core::UnitDefinition::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | UnitDefinition.ELEMENT_NAME | `sbml-object-identity` |
| `core::UnitDefinition::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | UnitDefinition.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `core::UnitDefinition::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `core::UnitDefinition::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `core::UnitDefinition::XSI_TYPE` | associatedconstant (SbmlObject) | bound | UnitDefinition.XSI_TYPE | `sbml-object-identity` |
| `core::UnitDefinition::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `core::UnitDefinition::annotation` | method (SBase) | bound | UnitDefinition.annotation | `trait-accessor` |
| `core::UnitDefinition::borrow` | method (Borrow) | not bound | - | `standard` |
| `core::UnitDefinition::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `core::UnitDefinition::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::UnitDefinition::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `core::UnitDefinition::cbo_term` | method (SBase) | bound | UnitDefinition.cbo_term | `trait-accessor` |
| `core::UnitDefinition::changed_maths` | method (SBase) | bound | UnitDefinition.changed_maths | `trait-accessor` |
| `core::UnitDefinition::clone` | method (Clone) | not bound | - | `standard` |
| `core::UnitDefinition::clone_from` | method (Clone) | not bound | - | `standard` |
| `core::UnitDefinition::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `core::UnitDefinition::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `core::UnitDefinition::default` | method (XmlDefault) | bound | UnitDefinition.default | `xml-default` |
| `core::UnitDefinition::dimensions` | method (SBase) | bound | UnitDefinition.dimensions | `trait-accessor` |
| `core::UnitDefinition::element_names` | method (SbmlObject) | bound | UnitDefinition.element_names | `sbml-object-identity` |
| `core::UnitDefinition::fmt` | method (Debug) | not bound | - | `standard` |
| `core::UnitDefinition::from` | method (From) | not bound | - | `standard` |
| `core::UnitDefinition::id` | method (SBase) | bound | UnitDefinition.id | `trait-accessor` |
| `core::UnitDefinition::indices` | method (SBase) | bound | UnitDefinition.indices | `trait-accessor` |
| `core::UnitDefinition::into` | method (Into) | not bound | - | `standard` |
| `core::UnitDefinition::is_element` | method (SbmlObject) | bound | UnitDefinition.is_element | `sbml-object-identity` |
| `core::UnitDefinition::matches_element` | method (SbmlObject) | bound | UnitDefinition.matches_element | `sbml-object-identity` |
| `core::UnitDefinition::meta_id` | method (SBase) | bound | UnitDefinition.meta_id | `trait-accessor` |
| `core::UnitDefinition::name` | method (SBase) | bound | UnitDefinition.name | `trait-accessor` |
| `core::UnitDefinition::new_empty` | method | bound | UnitDefinition.new_empty | `constructor` |
| `core::UnitDefinition::notes` | method (SBase) | bound | UnitDefinition.notes | `trait-accessor` |
| `core::UnitDefinition::replaced_by` | method (SBase) | bound | UnitDefinition.replaced_by | `trait-accessor` |
| `core::UnitDefinition::replaced_elements` | method (SBase) | bound | UnitDefinition.replaced_elements | `trait-accessor` |
| `core::UnitDefinition::sbml_root` | method (SBase) | bound | UnitDefinition.sbml_root | `sbase` |
| `core::UnitDefinition::sbo_term` | method (SBase) | bound | UnitDefinition.sbo_term | `trait-accessor` |
| `core::UnitDefinition::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `core::UnitDefinition::try_from` | method (TryFrom) | not bound | - | `standard` |
| `core::UnitDefinition::try_from_element` | method (SbmlObject) | bound | UnitDefinition.try_from_element | `sbml-object-identity` |
| `core::UnitDefinition::try_into` | method (TryInto) | not bound | - | `standard` |
| `core::UnitDefinition::type_id` | method (Any) | not bound | - | `standard` |
| `core::UnitDefinition::uncertainties` | method (SBase) | bound | UnitDefinition.uncertainties | `trait-accessor` |
| `core::UnitDefinition::uncertainty` | method (SBase) | bound | UnitDefinition.uncertainty | `trait-accessor` |
| `core::UnitDefinition::units` | method | bound | UnitDefinition.units; UnitDefinition.create_units | `child` |
| `core::UnitDefinition::xml_element` | method (XmlWrapper) | bound | UnitDefinition.element | `xml-wrapper` |
| `distrib::DistribInput` | struct | bound | DistribInput | `wrapper-type` |
| `distrib::DistribInput::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `distrib::DistribInput::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | DistribInput.ELEMENT_NAME | `sbml-object-identity` |
| `distrib::DistribInput::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | DistribInput.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `distrib::DistribInput::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `distrib::DistribInput::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `distrib::DistribInput::XSI_TYPE` | associatedconstant (SbmlObject) | bound | DistribInput.XSI_TYPE | `sbml-object-identity` |
| `distrib::DistribInput::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `distrib::DistribInput::annotation` | method (SBase) | bound | DistribInput.annotation | `trait-accessor` |
| `distrib::DistribInput::borrow` | method (Borrow) | not bound | - | `standard` |
| `distrib::DistribInput::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `distrib::DistribInput::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `distrib::DistribInput::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `distrib::DistribInput::cbo_term` | method (SBase) | bound | DistribInput.cbo_term | `trait-accessor` |
| `distrib::DistribInput::changed_maths` | method (SBase) | bound | DistribInput.changed_maths | `trait-accessor` |
| `distrib::DistribInput::clone` | method (Clone) | not bound | - | `standard` |
| `distrib::DistribInput::clone_from` | method (Clone) | not bound | - | `standard` |
| `distrib::DistribInput::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `distrib::DistribInput::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `distrib::DistribInput::dimensions` | method (SBase) | bound | DistribInput.dimensions | `trait-accessor` |
| `distrib::DistribInput::element_names` | method (SbmlObject) | bound | DistribInput.element_names | `sbml-object-identity` |
| `distrib::DistribInput::fmt` | method (Debug) | not bound | - | `standard` |
| `distrib::DistribInput::from` | method (From) | not bound | - | `standard` |
| `distrib::DistribInput::id` | method | bound | DistribInput.id | `property` |
| `distrib::DistribInput::index` | method | bound | DistribInput.index | `property` |
| `distrib::DistribInput::indices` | method (SBase) | bound | DistribInput.indices | `trait-accessor` |
| `distrib::DistribInput::into` | method (Into) | not bound | - | `standard` |
| `distrib::DistribInput::is_element` | method (SbmlObject) | bound | DistribInput.is_element | `sbml-object-identity` |
| `distrib::DistribInput::matches_element` | method (SbmlObject) | bound | DistribInput.matches_element | `sbml-object-identity` |
| `distrib::DistribInput::meta_id` | method (SBase) | bound | DistribInput.meta_id | `trait-accessor` |
| `distrib::DistribInput::name` | method | bound | DistribInput.name | `property` |
| `distrib::DistribInput::new` | method | bound | DistribInput.new | `constructor` |
| `distrib::DistribInput::new_empty` | method | bound | DistribInput.new_empty | `constructor` |
| `distrib::DistribInput::notes` | method (SBase) | bound | DistribInput.notes | `trait-accessor` |
| `distrib::DistribInput::replaced_by` | method (SBase) | bound | DistribInput.replaced_by | `trait-accessor` |
| `distrib::DistribInput::replaced_elements` | method (SBase) | bound | DistribInput.replaced_elements | `trait-accessor` |
| `distrib::DistribInput::sbml_root` | method (SBase) | bound | DistribInput.sbml_root | `sbase` |
| `distrib::DistribInput::sbo_term` | method (SBase) | bound | DistribInput.sbo_term | `trait-accessor` |
| `distrib::DistribInput::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `distrib::DistribInput::try_from` | method (TryFrom) | not bound | - | `standard` |
| `distrib::DistribInput::try_from_element` | method (SbmlObject) | bound | DistribInput.try_from_element | `sbml-object-identity` |
| `distrib::DistribInput::try_into` | method (TryInto) | not bound | - | `standard` |
| `distrib::DistribInput::type_id` | method (Any) | not bound | - | `standard` |
| `distrib::DistribInput::uncertainties` | method (SBase) | bound | DistribInput.uncertainties | `trait-accessor` |
| `distrib::DistribInput::uncertainty` | method (SBase) | bound | DistribInput.uncertainty | `trait-accessor` |
| `distrib::DistribInput::xml_element` | method (XmlWrapper) | bound | DistribInput.element | `xml-wrapper` |
| `distrib::DrawFromDistribution` | struct | bound | DrawFromDistribution | `wrapper-type` |
| `distrib::DrawFromDistribution::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `distrib::DrawFromDistribution::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | DrawFromDistribution.ELEMENT_NAME | `sbml-object-identity` |
| `distrib::DrawFromDistribution::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | DrawFromDistribution.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `distrib::DrawFromDistribution::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `distrib::DrawFromDistribution::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `distrib::DrawFromDistribution::XSI_TYPE` | associatedconstant (SbmlObject) | bound | DrawFromDistribution.XSI_TYPE | `sbml-object-identity` |
| `distrib::DrawFromDistribution::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `distrib::DrawFromDistribution::annotation` | method (SBase) | bound | DrawFromDistribution.annotation | `trait-accessor` |
| `distrib::DrawFromDistribution::borrow` | method (Borrow) | not bound | - | `standard` |
| `distrib::DrawFromDistribution::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `distrib::DrawFromDistribution::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `distrib::DrawFromDistribution::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `distrib::DrawFromDistribution::cbo_term` | method (SBase) | bound | DrawFromDistribution.cbo_term | `trait-accessor` |
| `distrib::DrawFromDistribution::changed_maths` | method (SBase) | bound | DrawFromDistribution.changed_maths | `trait-accessor` |
| `distrib::DrawFromDistribution::clone` | method (Clone) | not bound | - | `standard` |
| `distrib::DrawFromDistribution::clone_from` | method (Clone) | not bound | - | `standard` |
| `distrib::DrawFromDistribution::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `distrib::DrawFromDistribution::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `distrib::DrawFromDistribution::dimensions` | method (SBase) | bound | DrawFromDistribution.dimensions | `trait-accessor` |
| `distrib::DrawFromDistribution::distrib_inputs` | method | bound | DrawFromDistribution.distrib_inputs; DrawFromDistribution.create_distrib_inputs | `child` |
| `distrib::DrawFromDistribution::element_names` | method (SbmlObject) | bound | DrawFromDistribution.element_names | `sbml-object-identity` |
| `distrib::DrawFromDistribution::fmt` | method (Debug) | not bound | - | `standard` |
| `distrib::DrawFromDistribution::from` | method (From) | not bound | - | `standard` |
| `distrib::DrawFromDistribution::id` | method (SBase) | bound | DrawFromDistribution.id | `trait-accessor` |
| `distrib::DrawFromDistribution::indices` | method (SBase) | bound | DrawFromDistribution.indices | `trait-accessor` |
| `distrib::DrawFromDistribution::into` | method (Into) | not bound | - | `standard` |
| `distrib::DrawFromDistribution::is_element` | method (SbmlObject) | bound | DrawFromDistribution.is_element | `sbml-object-identity` |
| `distrib::DrawFromDistribution::matches_element` | method (SbmlObject) | bound | DrawFromDistribution.matches_element | `sbml-object-identity` |
| `distrib::DrawFromDistribution::meta_id` | method (SBase) | bound | DrawFromDistribution.meta_id | `trait-accessor` |
| `distrib::DrawFromDistribution::name` | method (SBase) | bound | DrawFromDistribution.name | `trait-accessor` |
| `distrib::DrawFromDistribution::new` | method | bound | DrawFromDistribution.new | `constructor` |
| `distrib::DrawFromDistribution::new_empty` | method | bound | DrawFromDistribution.new_empty | `constructor` |
| `distrib::DrawFromDistribution::notes` | method (SBase) | bound | DrawFromDistribution.notes | `trait-accessor` |
| `distrib::DrawFromDistribution::payload` | method | bound | DrawFromDistribution.payload | `wrapper-accessor` |
| `distrib::DrawFromDistribution::replaced_by` | method (SBase) | bound | DrawFromDistribution.replaced_by | `trait-accessor` |
| `distrib::DrawFromDistribution::replaced_elements` | method (SBase) | bound | DrawFromDistribution.replaced_elements | `trait-accessor` |
| `distrib::DrawFromDistribution::sbml_root` | method (SBase) | bound | DrawFromDistribution.sbml_root | `sbase` |
| `distrib::DrawFromDistribution::sbo_term` | method (SBase) | bound | DrawFromDistribution.sbo_term | `trait-accessor` |
| `distrib::DrawFromDistribution::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `distrib::DrawFromDistribution::try_from` | method (TryFrom) | not bound | - | `standard` |
| `distrib::DrawFromDistribution::try_from_element` | method (SbmlObject) | bound | DrawFromDistribution.try_from_element | `sbml-object-identity` |
| `distrib::DrawFromDistribution::try_into` | method (TryInto) | not bound | - | `standard` |
| `distrib::DrawFromDistribution::type_id` | method (Any) | not bound | - | `standard` |
| `distrib::DrawFromDistribution::uncertainties` | method (SBase) | bound | DrawFromDistribution.uncertainties | `trait-accessor` |
| `distrib::DrawFromDistribution::uncertainty` | method (SBase) | bound | DrawFromDistribution.uncertainty | `trait-accessor` |
| `distrib::DrawFromDistribution::xml_element` | method (XmlWrapper) | bound | DrawFromDistribution.element | `xml-wrapper` |
| `distrib::UncertParameter` | struct | bound | UncertParameter | `wrapper-type` |
| `distrib::UncertParameter::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `distrib::UncertParameter::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | UncertParameter.ELEMENT_NAME | `sbml-object-identity` |
| `distrib::UncertParameter::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | UncertParameter.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `distrib::UncertParameter::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `distrib::UncertParameter::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `distrib::UncertParameter::XSI_TYPE` | associatedconstant (SbmlObject) | bound | UncertParameter.XSI_TYPE | `sbml-object-identity` |
| `distrib::UncertParameter::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `distrib::UncertParameter::annotation` | method (SBase) | bound | UncertParameter.annotation | `trait-accessor` |
| `distrib::UncertParameter::borrow` | method (Borrow) | not bound | - | `standard` |
| `distrib::UncertParameter::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `distrib::UncertParameter::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `distrib::UncertParameter::cast_from_super` | method (XmlSubtype) | bound | UncertParameter.cast_from_super | `subtype-cast` |
| `distrib::UncertParameter::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `distrib::UncertParameter::cbo_term` | method (SBase) | bound | UncertParameter.cbo_term | `trait-accessor` |
| `distrib::UncertParameter::changed_maths` | method (SBase) | bound | UncertParameter.changed_maths | `trait-accessor` |
| `distrib::UncertParameter::clone` | method (Clone) | not bound | - | `standard` |
| `distrib::UncertParameter::clone_from` | method (Clone) | not bound | - | `standard` |
| `distrib::UncertParameter::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `distrib::UncertParameter::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `distrib::UncertParameter::definition_url` | method | bound | UncertParameter.definition_url | `property` |
| `distrib::UncertParameter::dimensions` | method (SBase) | bound | UncertParameter.dimensions | `trait-accessor` |
| `distrib::UncertParameter::element_names` | method (SbmlObject) | bound | UncertParameter.element_names | `sbml-object-identity` |
| `distrib::UncertParameter::expected_tag_name` | method (XmlNamedSubtype) | bound | UncertParameter.expected_tag_name | `subtype-cast` |
| `distrib::UncertParameter::fmt` | method (Debug) | not bound | - | `standard` |
| `distrib::UncertParameter::from` | method (From) | not bound | - | `standard` |
| `distrib::UncertParameter::id` | method | bound | UncertParameter.id | `property` |
| `distrib::UncertParameter::indices` | method (SBase) | bound | UncertParameter.indices | `trait-accessor` |
| `distrib::UncertParameter::into` | method (Into) | not bound | - | `standard` |
| `distrib::UncertParameter::is_element` | method (SbmlObject) | bound | UncertParameter.is_element | `sbml-object-identity` |
| `distrib::UncertParameter::kind` | method | bound | UncertParameter.kind | `property` |
| `distrib::UncertParameter::matches_element` | method (SbmlObject) | bound | UncertParameter.matches_element | `sbml-object-identity` |
| `distrib::UncertParameter::math` | method | bound | UncertParameter.math; UncertParameter.create_math | `child` |
| `distrib::UncertParameter::meta_id` | method (SBase) | bound | UncertParameter.meta_id | `trait-accessor` |
| `distrib::UncertParameter::name` | method | bound | UncertParameter.name | `property` |
| `distrib::UncertParameter::new` | method | bound | UncertParameter.new | `constructor` |
| `distrib::UncertParameter::new_empty` | method | bound | UncertParameter.new_empty | `constructor` |
| `distrib::UncertParameter::notes` | method (SBase) | bound | UncertParameter.notes | `trait-accessor` |
| `distrib::UncertParameter::replaced_by` | method (SBase) | bound | UncertParameter.replaced_by | `trait-accessor` |
| `distrib::UncertParameter::replaced_elements` | method (SBase) | bound | UncertParameter.replaced_elements | `trait-accessor` |
| `distrib::UncertParameter::sbml_root` | method (SBase) | bound | UncertParameter.sbml_root | `sbase` |
| `distrib::UncertParameter::sbo_term` | method (SBase) | bound | UncertParameter.sbo_term | `trait-accessor` |
| `distrib::UncertParameter::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `distrib::UncertParameter::try_cast_from_super` | method (XmlSubtype) | bound | UncertParameter.try_cast_from_super | `subtype-cast` |
| `distrib::UncertParameter::try_from` | method (TryFrom) | not bound | - | `standard` |
| `distrib::UncertParameter::try_from_element` | method (SbmlObject) | bound | UncertParameter.try_from_element | `sbml-object-identity` |
| `distrib::UncertParameter::try_into` | method (TryInto) | not bound | - | `standard` |
| `distrib::UncertParameter::type_id` | method (Any) | not bound | - | `standard` |
| `distrib::UncertParameter::uncert_parameters` | method | bound | UncertParameter.uncert_parameters; UncertParameter.create_uncert_parameters | `child` |
| `distrib::UncertParameter::uncertainties` | method (SBase) | bound | UncertParameter.uncertainties | `trait-accessor` |
| `distrib::UncertParameter::uncertainty` | method (SBase) | bound | UncertParameter.uncertainty | `trait-accessor` |
| `distrib::UncertParameter::units` | method | bound | UncertParameter.units | `property` |
| `distrib::UncertParameter::upcast` | method (XmlSubtype) | bound | UncertParameter.upcast | `subtype-cast` |
| `distrib::UncertParameter::value` | method | bound | UncertParameter.value | `property` |
| `distrib::UncertParameter::var` | method | bound | UncertParameter.var | `property` |
| `distrib::UncertParameter::xml_element` | method (XmlWrapper) | bound | UncertParameter.element | `xml-wrapper` |
| `distrib::UncertSpan` | struct | bound | UncertSpan | `wrapper-type` |
| `distrib::UncertSpan::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `distrib::UncertSpan::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | UncertSpan.ELEMENT_NAME | `sbml-object-identity` |
| `distrib::UncertSpan::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | UncertSpan.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `distrib::UncertSpan::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `distrib::UncertSpan::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `distrib::UncertSpan::XSI_TYPE` | associatedconstant (SbmlObject) | bound | UncertSpan.XSI_TYPE | `sbml-object-identity` |
| `distrib::UncertSpan::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `distrib::UncertSpan::annotation` | method (SBase) | bound | UncertSpan.annotation | `trait-accessor` |
| `distrib::UncertSpan::borrow` | method (Borrow) | not bound | - | `standard` |
| `distrib::UncertSpan::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `distrib::UncertSpan::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `distrib::UncertSpan::cast_from_super` | method (XmlSubtype) | bound | UncertSpan.cast_from_super | `subtype-cast` |
| `distrib::UncertSpan::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `distrib::UncertSpan::cbo_term` | method (SBase) | bound | UncertSpan.cbo_term | `trait-accessor` |
| `distrib::UncertSpan::changed_maths` | method (SBase) | bound | UncertSpan.changed_maths | `trait-accessor` |
| `distrib::UncertSpan::clone` | method (Clone) | not bound | - | `standard` |
| `distrib::UncertSpan::clone_from` | method (Clone) | not bound | - | `standard` |
| `distrib::UncertSpan::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `distrib::UncertSpan::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `distrib::UncertSpan::definition_url` | method | bound | UncertSpan.definition_url | `property` |
| `distrib::UncertSpan::dimensions` | method (SBase) | bound | UncertSpan.dimensions | `trait-accessor` |
| `distrib::UncertSpan::element_names` | method (SbmlObject) | bound | UncertSpan.element_names | `sbml-object-identity` |
| `distrib::UncertSpan::expected_tag_name` | method (XmlNamedSubtype) | bound | UncertSpan.expected_tag_name | `subtype-cast` |
| `distrib::UncertSpan::fmt` | method (Debug) | not bound | - | `standard` |
| `distrib::UncertSpan::from` | method (From) | not bound | - | `standard` |
| `distrib::UncertSpan::id` | method | bound | UncertSpan.id | `property` |
| `distrib::UncertSpan::indices` | method (SBase) | bound | UncertSpan.indices | `trait-accessor` |
| `distrib::UncertSpan::into` | method (Into) | not bound | - | `standard` |
| `distrib::UncertSpan::is_element` | method (SbmlObject) | bound | UncertSpan.is_element | `sbml-object-identity` |
| `distrib::UncertSpan::kind` | method | bound | UncertSpan.kind | `property` |
| `distrib::UncertSpan::matches_element` | method (SbmlObject) | bound | UncertSpan.matches_element | `sbml-object-identity` |
| `distrib::UncertSpan::math` | method | bound | UncertSpan.math; UncertSpan.create_math | `child` |
| `distrib::UncertSpan::meta_id` | method (SBase) | bound | UncertSpan.meta_id | `trait-accessor` |
| `distrib::UncertSpan::name` | method | bound | UncertSpan.name | `property` |
| `distrib::UncertSpan::new` | method | bound | UncertSpan.new | `constructor` |
| `distrib::UncertSpan::new_empty` | method | bound | UncertSpan.new_empty | `constructor` |
| `distrib::UncertSpan::notes` | method (SBase) | bound | UncertSpan.notes | `trait-accessor` |
| `distrib::UncertSpan::replaced_by` | method (SBase) | bound | UncertSpan.replaced_by | `trait-accessor` |
| `distrib::UncertSpan::replaced_elements` | method (SBase) | bound | UncertSpan.replaced_elements | `trait-accessor` |
| `distrib::UncertSpan::sbml_root` | method (SBase) | bound | UncertSpan.sbml_root | `sbase` |
| `distrib::UncertSpan::sbo_term` | method (SBase) | bound | UncertSpan.sbo_term | `trait-accessor` |
| `distrib::UncertSpan::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `distrib::UncertSpan::try_cast_from_super` | method (XmlSubtype) | bound | UncertSpan.try_cast_from_super | `subtype-cast` |
| `distrib::UncertSpan::try_from` | method (TryFrom) | not bound | - | `standard` |
| `distrib::UncertSpan::try_from_element` | method (SbmlObject) | bound | UncertSpan.try_from_element | `sbml-object-identity` |
| `distrib::UncertSpan::try_into` | method (TryInto) | not bound | - | `standard` |
| `distrib::UncertSpan::type_id` | method (Any) | not bound | - | `standard` |
| `distrib::UncertSpan::uncert_parameters` | method | bound | UncertSpan.uncert_parameters; UncertSpan.create_uncert_parameters | `child` |
| `distrib::UncertSpan::uncertainties` | method (SBase) | bound | UncertSpan.uncertainties | `trait-accessor` |
| `distrib::UncertSpan::uncertainty` | method (SBase) | bound | UncertSpan.uncertainty | `trait-accessor` |
| `distrib::UncertSpan::units` | method | bound | UncertSpan.units | `property` |
| `distrib::UncertSpan::upcast` | method (XmlSubtype) | bound | UncertSpan.upcast | `subtype-cast` |
| `distrib::UncertSpan::value` | method | bound | UncertSpan.value | `property` |
| `distrib::UncertSpan::value_lower` | method | bound | UncertSpan.value_lower | `property` |
| `distrib::UncertSpan::value_upper` | method | bound | UncertSpan.value_upper | `property` |
| `distrib::UncertSpan::var` | method | bound | UncertSpan.var | `property` |
| `distrib::UncertSpan::var_lower` | method | bound | UncertSpan.var_lower | `property` |
| `distrib::UncertSpan::var_upper` | method | bound | UncertSpan.var_upper | `property` |
| `distrib::UncertSpan::xml_element` | method (XmlWrapper) | bound | UncertSpan.element | `xml-wrapper` |
| `distrib::UncertStatistic` | struct | bound | UncertStatistic | `wrapper-type` |
| `distrib::UncertStatistic::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `distrib::UncertStatistic::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | UncertStatistic.ELEMENT_NAME | `sbml-object-identity` |
| `distrib::UncertStatistic::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | UncertStatistic.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `distrib::UncertStatistic::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `distrib::UncertStatistic::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `distrib::UncertStatistic::XSI_TYPE` | associatedconstant (SbmlObject) | bound | UncertStatistic.XSI_TYPE | `sbml-object-identity` |
| `distrib::UncertStatistic::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `distrib::UncertStatistic::borrow` | method (Borrow) | not bound | - | `standard` |
| `distrib::UncertStatistic::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `distrib::UncertStatistic::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `distrib::UncertStatistic::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `distrib::UncertStatistic::clone` | method (Clone) | not bound | - | `standard` |
| `distrib::UncertStatistic::clone_from` | method (Clone) | not bound | - | `standard` |
| `distrib::UncertStatistic::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `distrib::UncertStatistic::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `distrib::UncertStatistic::downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `distrib::UncertStatistic::element_names` | method (SbmlObject) | bound | UncertStatistic.element_names | `sbml-object-identity` |
| `distrib::UncertStatistic::expected_tag_name` | method (XmlNamedSubtype) | not bound | - | `blanket-listing` |
| `distrib::UncertStatistic::fmt` | method (Debug) | not bound | - | `standard` |
| `distrib::UncertStatistic::from` | method (From) | not bound | - | `standard` |
| `distrib::UncertStatistic::into` | method (Into) | not bound | - | `standard` |
| `distrib::UncertStatistic::is_element` | method (SbmlObject) | bound | UncertStatistic.is_element | `sbml-object-identity` |
| `distrib::UncertStatistic::is_instance` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `distrib::UncertStatistic::matches_element` | method (SbmlObject) | bound | UncertStatistic.matches_element | `sbml-object-identity` |
| `distrib::UncertStatistic::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `distrib::UncertStatistic::try_downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `distrib::UncertStatistic::try_from` | method (TryFrom) | not bound | - | `standard` |
| `distrib::UncertStatistic::try_from_element` | method (SbmlObject) | bound | UncertStatistic.try_from_element | `sbml-object-identity` |
| `distrib::UncertStatistic::try_into` | method (TryInto) | not bound | - | `standard` |
| `distrib::UncertStatistic::type_id` | method (Any) | not bound | - | `standard` |
| `distrib::UncertStatistic::xml_element` | method (XmlWrapper) | bound | UncertStatistic.element | `xml-wrapper` |
| `distrib::Uncertainty` | struct | bound | Uncertainty | `wrapper-type` |
| `distrib::Uncertainty::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `distrib::Uncertainty::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Uncertainty.ELEMENT_NAME | `sbml-object-identity` |
| `distrib::Uncertainty::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Uncertainty.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `distrib::Uncertainty::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `distrib::Uncertainty::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `distrib::Uncertainty::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Uncertainty.XSI_TYPE | `sbml-object-identity` |
| `distrib::Uncertainty::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `distrib::Uncertainty::annotation` | method (SBase) | bound | Uncertainty.annotation | `trait-accessor` |
| `distrib::Uncertainty::borrow` | method (Borrow) | not bound | - | `standard` |
| `distrib::Uncertainty::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `distrib::Uncertainty::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `distrib::Uncertainty::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `distrib::Uncertainty::cbo_term` | method (SBase) | bound | Uncertainty.cbo_term | `trait-accessor` |
| `distrib::Uncertainty::changed_maths` | method (SBase) | bound | Uncertainty.changed_maths | `trait-accessor` |
| `distrib::Uncertainty::clone` | method (Clone) | not bound | - | `standard` |
| `distrib::Uncertainty::clone_from` | method (Clone) | not bound | - | `standard` |
| `distrib::Uncertainty::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `distrib::Uncertainty::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `distrib::Uncertainty::dimensions` | method (SBase) | bound | Uncertainty.dimensions | `trait-accessor` |
| `distrib::Uncertainty::element_names` | method (SbmlObject) | bound | Uncertainty.element_names | `sbml-object-identity` |
| `distrib::Uncertainty::fmt` | method (Debug) | not bound | - | `standard` |
| `distrib::Uncertainty::from` | method (From) | not bound | - | `standard` |
| `distrib::Uncertainty::id` | method | bound | Uncertainty.id | `property` |
| `distrib::Uncertainty::indices` | method (SBase) | bound | Uncertainty.indices | `trait-accessor` |
| `distrib::Uncertainty::into` | method (Into) | not bound | - | `standard` |
| `distrib::Uncertainty::is_element` | method (SbmlObject) | bound | Uncertainty.is_element | `sbml-object-identity` |
| `distrib::Uncertainty::matches_element` | method (SbmlObject) | bound | Uncertainty.matches_element | `sbml-object-identity` |
| `distrib::Uncertainty::meta_id` | method (SBase) | bound | Uncertainty.meta_id | `trait-accessor` |
| `distrib::Uncertainty::name` | method | bound | Uncertainty.name | `property` |
| `distrib::Uncertainty::new` | method | bound | Uncertainty.new | `constructor` |
| `distrib::Uncertainty::new_empty` | method | bound | Uncertainty.new_empty | `constructor` |
| `distrib::Uncertainty::notes` | method (SBase) | bound | Uncertainty.notes | `trait-accessor` |
| `distrib::Uncertainty::push_uncert_statistic` | method | bound | Uncertainty.push_uncert_statistic | `wrapper-accessor` |
| `distrib::Uncertainty::replaced_by` | method (SBase) | bound | Uncertainty.replaced_by | `trait-accessor` |
| `distrib::Uncertainty::replaced_elements` | method (SBase) | bound | Uncertainty.replaced_elements | `trait-accessor` |
| `distrib::Uncertainty::sbml_root` | method (SBase) | bound | Uncertainty.sbml_root | `sbase` |
| `distrib::Uncertainty::sbo_term` | method (SBase) | bound | Uncertainty.sbo_term | `trait-accessor` |
| `distrib::Uncertainty::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `distrib::Uncertainty::try_from` | method (TryFrom) | not bound | - | `standard` |
| `distrib::Uncertainty::try_from_element` | method (SbmlObject) | bound | Uncertainty.try_from_element | `sbml-object-identity` |
| `distrib::Uncertainty::try_into` | method (TryInto) | not bound | - | `standard` |
| `distrib::Uncertainty::type_id` | method (Any) | not bound | - | `standard` |
| `distrib::Uncertainty::uncert_parameters` | method | bound | Uncertainty.uncert_parameters; Uncertainty.create_uncert_parameters | `child` |
| `distrib::Uncertainty::uncert_statistics` | method | bound | Uncertainty.uncert_statistics | `wrapper-accessor` |
| `distrib::Uncertainty::uncertainties` | method (SBase) | bound | Uncertainty.uncertainties | `trait-accessor` |
| `distrib::Uncertainty::uncertainty` | method (SBase) | bound | Uncertainty.uncertainty | `trait-accessor` |
| `distrib::Uncertainty::xml_element` | method (XmlWrapper) | bound | Uncertainty.element | `xml-wrapper` |
| `dyn::DynElement` | struct | bound | DynElement | `wrapper-type` |
| `dyn::DynElement::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `dyn::DynElement::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | DynElement.ELEMENT_NAME | `sbml-object-identity` |
| `dyn::DynElement::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | DynElement.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `dyn::DynElement::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `dyn::DynElement::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `dyn::DynElement::XSI_TYPE` | associatedconstant (SbmlObject) | bound | DynElement.XSI_TYPE | `sbml-object-identity` |
| `dyn::DynElement::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `dyn::DynElement::annotation` | method (SBase) | bound | DynElement.annotation | `trait-accessor` |
| `dyn::DynElement::borrow` | method (Borrow) | not bound | - | `standard` |
| `dyn::DynElement::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `dyn::DynElement::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `dyn::DynElement::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `dyn::DynElement::cbo_term` | method (SBase) | bound | DynElement.cbo_term | `trait-accessor` |
| `dyn::DynElement::changed_maths` | method (SBase) | bound | DynElement.changed_maths | `trait-accessor` |
| `dyn::DynElement::clone` | method (Clone) | not bound | - | `standard` |
| `dyn::DynElement::clone_from` | method (Clone) | not bound | - | `standard` |
| `dyn::DynElement::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `dyn::DynElement::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `dyn::DynElement::dimensions` | method (SBase) | bound | DynElement.dimensions | `trait-accessor` |
| `dyn::DynElement::element_names` | method (SbmlObject) | bound | DynElement.element_names | `sbml-object-identity` |
| `dyn::DynElement::fmt` | method (Debug) | not bound | - | `standard` |
| `dyn::DynElement::from` | method (From) | not bound | - | `standard` |
| `dyn::DynElement::id` | method | bound | DynElement.id | `property` |
| `dyn::DynElement::id_ref` | method | bound | DynElement.id_ref | `property` |
| `dyn::DynElement::indices` | method (SBase) | bound | DynElement.indices | `trait-accessor` |
| `dyn::DynElement::into` | method (Into) | not bound | - | `standard` |
| `dyn::DynElement::is_element` | method (SbmlObject) | bound | DynElement.is_element | `sbml-object-identity` |
| `dyn::DynElement::matches_element` | method (SbmlObject) | bound | DynElement.matches_element | `sbml-object-identity` |
| `dyn::DynElement::meta_id` | method (SBase) | bound | DynElement.meta_id | `trait-accessor` |
| `dyn::DynElement::meta_id_ref` | method | bound | DynElement.meta_id_ref | `property` |
| `dyn::DynElement::name` | method | bound | DynElement.name | `property` |
| `dyn::DynElement::new` | method | bound | DynElement.new | `constructor` |
| `dyn::DynElement::new_empty` | method | bound | DynElement.new_empty | `constructor` |
| `dyn::DynElement::new_for_id` | method | bound | DynElement.new_for_id | `constructor` |
| `dyn::DynElement::new_for_meta_id` | method | bound | DynElement.new_for_meta_id | `constructor` |
| `dyn::DynElement::notes` | method (SBase) | bound | DynElement.notes | `trait-accessor` |
| `dyn::DynElement::replaced_by` | method (SBase) | bound | DynElement.replaced_by | `trait-accessor` |
| `dyn::DynElement::replaced_elements` | method (SBase) | bound | DynElement.replaced_elements | `trait-accessor` |
| `dyn::DynElement::sbml_root` | method (SBase) | bound | DynElement.sbml_root | `sbase` |
| `dyn::DynElement::sbo_term` | method (SBase) | bound | DynElement.sbo_term | `trait-accessor` |
| `dyn::DynElement::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `dyn::DynElement::try_from` | method (TryFrom) | not bound | - | `standard` |
| `dyn::DynElement::try_from_element` | method (SbmlObject) | bound | DynElement.try_from_element | `sbml-object-identity` |
| `dyn::DynElement::try_into` | method (TryInto) | not bound | - | `standard` |
| `dyn::DynElement::type_id` | method (Any) | not bound | - | `standard` |
| `dyn::DynElement::uncertainties` | method (SBase) | bound | DynElement.uncertainties | `trait-accessor` |
| `dyn::DynElement::uncertainty` | method (SBase) | bound | DynElement.uncertainty | `trait-accessor` |
| `dyn::DynElement::xml_element` | method (XmlWrapper) | bound | DynElement.element | `xml-wrapper` |
| `dyn::SpatialComponent` | struct | bound | SpatialComponent | `wrapper-type` |
| `dyn::SpatialComponent::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `dyn::SpatialComponent::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | SpatialComponent.ELEMENT_NAME | `sbml-object-identity` |
| `dyn::SpatialComponent::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | SpatialComponent.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `dyn::SpatialComponent::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `dyn::SpatialComponent::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `dyn::SpatialComponent::XSI_TYPE` | associatedconstant (SbmlObject) | bound | SpatialComponent.XSI_TYPE | `sbml-object-identity` |
| `dyn::SpatialComponent::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `dyn::SpatialComponent::annotation` | method (SBase) | bound | SpatialComponent.annotation | `trait-accessor` |
| `dyn::SpatialComponent::borrow` | method (Borrow) | not bound | - | `standard` |
| `dyn::SpatialComponent::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `dyn::SpatialComponent::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `dyn::SpatialComponent::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `dyn::SpatialComponent::cbo_term` | method (SBase) | bound | SpatialComponent.cbo_term | `trait-accessor` |
| `dyn::SpatialComponent::changed_maths` | method (SBase) | bound | SpatialComponent.changed_maths | `trait-accessor` |
| `dyn::SpatialComponent::clone` | method (Clone) | not bound | - | `standard` |
| `dyn::SpatialComponent::clone_from` | method (Clone) | not bound | - | `standard` |
| `dyn::SpatialComponent::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `dyn::SpatialComponent::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `dyn::SpatialComponent::dimensions` | method (SBase) | bound | SpatialComponent.dimensions | `trait-accessor` |
| `dyn::SpatialComponent::element_names` | method (SbmlObject) | bound | SpatialComponent.element_names | `sbml-object-identity` |
| `dyn::SpatialComponent::fmt` | method (Debug) | not bound | - | `standard` |
| `dyn::SpatialComponent::from` | method (From) | not bound | - | `standard` |
| `dyn::SpatialComponent::id` | method | bound | SpatialComponent.id | `property` |
| `dyn::SpatialComponent::indices` | method (SBase) | bound | SpatialComponent.indices | `trait-accessor` |
| `dyn::SpatialComponent::into` | method (Into) | not bound | - | `standard` |
| `dyn::SpatialComponent::is_element` | method (SbmlObject) | bound | SpatialComponent.is_element | `sbml-object-identity` |
| `dyn::SpatialComponent::matches_element` | method (SbmlObject) | bound | SpatialComponent.matches_element | `sbml-object-identity` |
| `dyn::SpatialComponent::meta_id` | method (SBase) | bound | SpatialComponent.meta_id | `trait-accessor` |
| `dyn::SpatialComponent::name` | method | bound | SpatialComponent.name | `property` |
| `dyn::SpatialComponent::new` | method | bound | SpatialComponent.new | `constructor` |
| `dyn::SpatialComponent::new_at` | method | bound | SpatialComponent.new_at | `constructor` |
| `dyn::SpatialComponent::new_empty` | method | bound | SpatialComponent.new_empty | `constructor` |
| `dyn::SpatialComponent::notes` | method (SBase) | bound | SpatialComponent.notes | `trait-accessor` |
| `dyn::SpatialComponent::replaced_by` | method (SBase) | bound | SpatialComponent.replaced_by | `trait-accessor` |
| `dyn::SpatialComponent::replaced_elements` | method (SBase) | bound | SpatialComponent.replaced_elements | `trait-accessor` |
| `dyn::SpatialComponent::sbml_root` | method (SBase) | bound | SpatialComponent.sbml_root | `sbase` |
| `dyn::SpatialComponent::sbo_term` | method (SBase) | bound | SpatialComponent.sbo_term | `trait-accessor` |
| `dyn::SpatialComponent::spatial_index` | method | bound | SpatialComponent.spatial_index | `property` |
| `dyn::SpatialComponent::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `dyn::SpatialComponent::try_from` | method (TryFrom) | not bound | - | `standard` |
| `dyn::SpatialComponent::try_from_element` | method (SbmlObject) | bound | SpatialComponent.try_from_element | `sbml-object-identity` |
| `dyn::SpatialComponent::try_into` | method (TryInto) | not bound | - | `standard` |
| `dyn::SpatialComponent::type_id` | method (Any) | not bound | - | `standard` |
| `dyn::SpatialComponent::uncertainties` | method (SBase) | bound | SpatialComponent.uncertainties | `trait-accessor` |
| `dyn::SpatialComponent::uncertainty` | method (SBase) | bound | SpatialComponent.uncertainty | `trait-accessor` |
| `dyn::SpatialComponent::variable` | method | bound | SpatialComponent.variable | `property` |
| `dyn::SpatialComponent::xml_element` | method (XmlWrapper) | bound | SpatialComponent.element | `xml-wrapper` |
| `extension::ExtensionCast` | trait | not bound | - | `trait` |
| `extension::ExtensionError` | enum | not bound | - | `exception` |
| `extension::ExtensionError::ActivationFailed` | variant | not bound | - | `error-variant` |
| `extension::ExtensionError::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `extension::ExtensionError::NotDeclared` | variant | not bound | - | `error-variant` |
| `extension::ExtensionError::NotInDocument` | variant | not bound | - | `error-variant` |
| `extension::ExtensionError::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `extension::ExtensionError::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `extension::ExtensionError::borrow` | method (Borrow) | not bound | - | `standard` |
| `extension::ExtensionError::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `extension::ExtensionError::cause` | method (Error) | not bound | - | `standard` |
| `extension::ExtensionError::clone` | method (Clone) | not bound | - | `standard` |
| `extension::ExtensionError::clone_from` | method (Clone) | not bound | - | `standard` |
| `extension::ExtensionError::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `extension::ExtensionError::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `extension::ExtensionError::description` | method (Error) | not bound | - | `standard` |
| `extension::ExtensionError::eq` | method (PartialEq) | not bound | - | `standard` |
| `extension::ExtensionError::fmt` | method (Debug) | not bound | - | `standard` |
| `extension::ExtensionError::from` | method (From) | not bound | - | `standard` |
| `extension::ExtensionError::into` | method (Into) | not bound | - | `standard` |
| `extension::ExtensionError::is_not_declared` | method | not bound | - | `exception` |
| `extension::ExtensionError::ne` | method (PartialEq) | not bound | - | `standard` |
| `extension::ExtensionError::package` | method | not bound | - | `exception` |
| `extension::ExtensionError::provide` | method (Error) | not bound | - | `standard` |
| `extension::ExtensionError::source` | method (Error) | not bound | - | `standard` |
| `extension::ExtensionError::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `extension::ExtensionError::to_string` | method (ToString) | not bound | - | `standard` |
| `extension::ExtensionError::try_from` | method (TryFrom) | not bound | - | `standard` |
| `extension::ExtensionError::try_into` | method (TryInto) | not bound | - | `standard` |
| `extension::ExtensionError::type_id` | method (Any) | not bound | - | `standard` |
| `extension::ExtensionOf` | trait | not bound | - | `trait` |
| `extension::ExtensionValidation` | trait | not bound | - | `trait` |
| `groups::Group` | struct | bound | Group | `wrapper-type` |
| `groups::Group::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `groups::Group::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Group.ELEMENT_NAME | `sbml-object-identity` |
| `groups::Group::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Group.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `groups::Group::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `groups::Group::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `groups::Group::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Group.XSI_TYPE | `sbml-object-identity` |
| `groups::Group::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `groups::Group::annotation` | method (SBase) | bound | Group.annotation | `trait-accessor` |
| `groups::Group::borrow` | method (Borrow) | not bound | - | `standard` |
| `groups::Group::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `groups::Group::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `groups::Group::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `groups::Group::cbo_term` | method (SBase) | bound | Group.cbo_term | `trait-accessor` |
| `groups::Group::changed_maths` | method (SBase) | bound | Group.changed_maths | `trait-accessor` |
| `groups::Group::clone` | method (Clone) | not bound | - | `standard` |
| `groups::Group::clone_from` | method (Clone) | not bound | - | `standard` |
| `groups::Group::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `groups::Group::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `groups::Group::dimensions` | method (SBase) | bound | Group.dimensions | `trait-accessor` |
| `groups::Group::element_names` | method (SbmlObject) | bound | Group.element_names | `sbml-object-identity` |
| `groups::Group::fmt` | method (Debug) | not bound | - | `standard` |
| `groups::Group::from` | method (From) | not bound | - | `standard` |
| `groups::Group::id` | method | bound | Group.id | `property` |
| `groups::Group::indices` | method (SBase) | bound | Group.indices | `trait-accessor` |
| `groups::Group::into` | method (Into) | not bound | - | `standard` |
| `groups::Group::is_element` | method (SbmlObject) | bound | Group.is_element | `sbml-object-identity` |
| `groups::Group::kind` | method | bound | Group.kind | `property` |
| `groups::Group::matches_element` | method (SbmlObject) | bound | Group.matches_element | `sbml-object-identity` |
| `groups::Group::member_list_id` | method | bound | Group.member_list_id | `wrapper-accessor` |
| `groups::Group::member_list_name` | method | bound | Group.member_list_name | `wrapper-accessor` |
| `groups::Group::members` | method | bound | Group.members; Group.create_members | `child` |
| `groups::Group::meta_id` | method (SBase) | bound | Group.meta_id | `trait-accessor` |
| `groups::Group::name` | method | bound | Group.name | `property` |
| `groups::Group::new` | method | bound | Group.new | `constructor` |
| `groups::Group::new_empty` | method | bound | Group.new_empty | `constructor` |
| `groups::Group::notes` | method (SBase) | bound | Group.notes | `trait-accessor` |
| `groups::Group::replaced_by` | method (SBase) | bound | Group.replaced_by | `trait-accessor` |
| `groups::Group::replaced_elements` | method (SBase) | bound | Group.replaced_elements | `trait-accessor` |
| `groups::Group::sbml_root` | method (SBase) | bound | Group.sbml_root | `sbase` |
| `groups::Group::sbo_term` | method (SBase) | bound | Group.sbo_term | `trait-accessor` |
| `groups::Group::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `groups::Group::try_from` | method (TryFrom) | not bound | - | `standard` |
| `groups::Group::try_from_element` | method (SbmlObject) | bound | Group.try_from_element | `sbml-object-identity` |
| `groups::Group::try_into` | method (TryInto) | not bound | - | `standard` |
| `groups::Group::type_id` | method (Any) | not bound | - | `standard` |
| `groups::Group::uncertainties` | method (SBase) | bound | Group.uncertainties | `trait-accessor` |
| `groups::Group::uncertainty` | method (SBase) | bound | Group.uncertainty | `trait-accessor` |
| `groups::Group::xml_element` | method (XmlWrapper) | bound | Group.element | `xml-wrapper` |
| `groups::GroupKind` | enum | bound | GroupKind | `value-enum` |
| `groups::GroupKind::Classification` | variant | bound | GroupKind.CLASSIFICATION | `enum-variant` |
| `groups::GroupKind::Collection` | variant | bound | GroupKind.COLLECTION | `enum-variant` |
| `groups::GroupKind::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `groups::GroupKind::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `groups::GroupKind::Partonomy` | variant | bound | GroupKind.PARTONOMY | `enum-variant` |
| `groups::GroupKind::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `groups::GroupKind::borrow` | method (Borrow) | not bound | - | `standard` |
| `groups::GroupKind::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `groups::GroupKind::clamp` | method (Ord) | not bound | - | `standard` |
| `groups::GroupKind::clone` | method (Clone) | not bound | - | `standard` |
| `groups::GroupKind::clone_from` | method (Clone) | not bound | - | `standard` |
| `groups::GroupKind::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `groups::GroupKind::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `groups::GroupKind::cmp` | method (Ord) | not bound | - | `standard` |
| `groups::GroupKind::eq` | method (PartialEq) | not bound | - | `standard` |
| `groups::GroupKind::fmt` | method (Debug) | not bound | - | `standard` |
| `groups::GroupKind::from` | method (From) | not bound | - | `standard` |
| `groups::GroupKind::ge` | method (PartialOrd) | not bound | - | `standard` |
| `groups::GroupKind::gt` | method (PartialOrd) | not bound | - | `standard` |
| `groups::GroupKind::hash` | method (Hash) | not bound | - | `standard` |
| `groups::GroupKind::hash_slice` | method (Hash) | not bound | - | `standard` |
| `groups::GroupKind::into` | method (Into) | not bound | - | `standard` |
| `groups::GroupKind::le` | method (PartialOrd) | not bound | - | `standard` |
| `groups::GroupKind::lt` | method (PartialOrd) | not bound | - | `standard` |
| `groups::GroupKind::max` | method (Ord) | not bound | - | `standard` |
| `groups::GroupKind::min` | method (Ord) | not bound | - | `standard` |
| `groups::GroupKind::ne` | method (PartialEq) | not bound | - | `standard` |
| `groups::GroupKind::partial_cmp` | method (PartialOrd) | not bound | - | `standard` |
| `groups::GroupKind::set` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `groups::GroupKind::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `groups::GroupKind::to_string` | method (ToString) | not bound | - | `standard` |
| `groups::GroupKind::trims_whitespace` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `groups::GroupKind::try_from` | method (TryFrom) | not bound | - | `standard` |
| `groups::GroupKind::try_get` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `groups::GroupKind::try_into` | method (TryInto) | not bound | - | `standard` |
| `groups::GroupKind::type_id` | method (Any) | not bound | - | `standard` |
| `groups::Member` | struct | bound | Member | `wrapper-type` |
| `groups::Member::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `groups::Member::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Member.ELEMENT_NAME | `sbml-object-identity` |
| `groups::Member::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Member.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `groups::Member::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `groups::Member::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `groups::Member::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Member.XSI_TYPE | `sbml-object-identity` |
| `groups::Member::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `groups::Member::annotation` | method (SBase) | bound | Member.annotation | `trait-accessor` |
| `groups::Member::borrow` | method (Borrow) | not bound | - | `standard` |
| `groups::Member::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `groups::Member::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `groups::Member::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `groups::Member::cbo_term` | method (SBase) | bound | Member.cbo_term | `trait-accessor` |
| `groups::Member::changed_maths` | method (SBase) | bound | Member.changed_maths | `trait-accessor` |
| `groups::Member::clone` | method (Clone) | not bound | - | `standard` |
| `groups::Member::clone_from` | method (Clone) | not bound | - | `standard` |
| `groups::Member::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `groups::Member::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `groups::Member::dimensions` | method (SBase) | bound | Member.dimensions | `trait-accessor` |
| `groups::Member::element_names` | method (SbmlObject) | bound | Member.element_names | `sbml-object-identity` |
| `groups::Member::fmt` | method (Debug) | not bound | - | `standard` |
| `groups::Member::from` | method (From) | not bound | - | `standard` |
| `groups::Member::id` | method | bound | Member.id | `property` |
| `groups::Member::id_ref` | method | bound | Member.id_ref | `property` |
| `groups::Member::indices` | method (SBase) | bound | Member.indices | `trait-accessor` |
| `groups::Member::into` | method (Into) | not bound | - | `standard` |
| `groups::Member::is_element` | method (SbmlObject) | bound | Member.is_element | `sbml-object-identity` |
| `groups::Member::matches_element` | method (SbmlObject) | bound | Member.matches_element | `sbml-object-identity` |
| `groups::Member::meta_id` | method (SBase) | bound | Member.meta_id | `trait-accessor` |
| `groups::Member::meta_id_ref` | method | bound | Member.meta_id_ref | `property` |
| `groups::Member::name` | method | bound | Member.name | `property` |
| `groups::Member::new` | method | bound | Member.new | `constructor` |
| `groups::Member::new_empty` | method | bound | Member.new_empty | `constructor` |
| `groups::Member::notes` | method (SBase) | bound | Member.notes | `trait-accessor` |
| `groups::Member::replaced_by` | method (SBase) | bound | Member.replaced_by | `trait-accessor` |
| `groups::Member::replaced_elements` | method (SBase) | bound | Member.replaced_elements | `trait-accessor` |
| `groups::Member::sbml_root` | method (SBase) | bound | Member.sbml_root | `sbase` |
| `groups::Member::sbo_term` | method (SBase) | bound | Member.sbo_term | `trait-accessor` |
| `groups::Member::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `groups::Member::try_from` | method (TryFrom) | not bound | - | `standard` |
| `groups::Member::try_from_element` | method (SbmlObject) | bound | Member.try_from_element | `sbml-object-identity` |
| `groups::Member::try_into` | method (TryInto) | not bound | - | `standard` |
| `groups::Member::type_id` | method (Any) | not bound | - | `standard` |
| `groups::Member::uncertainties` | method (SBase) | bound | Member.uncertainties | `trait-accessor` |
| `groups::Member::uncertainty` | method (SBase) | bound | Member.uncertainty | `trait-accessor` |
| `groups::Member::xml_element` | method (XmlWrapper) | bound | Member.element | `xml-wrapper` |
| `is_package_namespace_of` | fn | bound | is_package_namespace_of | `free-fn` |
| `layout::BoundingBox` | struct | bound | BoundingBox | `wrapper-type` |
| `layout::BoundingBox::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `layout::BoundingBox::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | BoundingBox.ELEMENT_NAME | `sbml-object-identity` |
| `layout::BoundingBox::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | BoundingBox.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `layout::BoundingBox::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `layout::BoundingBox::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `layout::BoundingBox::XSI_TYPE` | associatedconstant (SbmlObject) | bound | BoundingBox.XSI_TYPE | `sbml-object-identity` |
| `layout::BoundingBox::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `layout::BoundingBox::annotation` | method (SBase) | bound | BoundingBox.annotation | `trait-accessor` |
| `layout::BoundingBox::borrow` | method (Borrow) | not bound | - | `standard` |
| `layout::BoundingBox::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `layout::BoundingBox::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::BoundingBox::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::BoundingBox::cbo_term` | method (SBase) | bound | BoundingBox.cbo_term | `trait-accessor` |
| `layout::BoundingBox::changed_maths` | method (SBase) | bound | BoundingBox.changed_maths | `trait-accessor` |
| `layout::BoundingBox::clone` | method (Clone) | not bound | - | `standard` |
| `layout::BoundingBox::clone_from` | method (Clone) | not bound | - | `standard` |
| `layout::BoundingBox::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `layout::BoundingBox::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `layout::BoundingBox::dimensions` | method | bound | BoundingBox.dimensions; BoundingBox.create_dimensions | `child` |
| `layout::BoundingBox::element_names` | method (SbmlObject) | bound | BoundingBox.element_names | `sbml-object-identity` |
| `layout::BoundingBox::fmt` | method (Debug) | not bound | - | `standard` |
| `layout::BoundingBox::from` | method (From) | not bound | - | `standard` |
| `layout::BoundingBox::id` | method | bound | BoundingBox.id | `property` |
| `layout::BoundingBox::indices` | method (SBase) | bound | BoundingBox.indices | `trait-accessor` |
| `layout::BoundingBox::into` | method (Into) | not bound | - | `standard` |
| `layout::BoundingBox::is_element` | method (SbmlObject) | bound | BoundingBox.is_element | `sbml-object-identity` |
| `layout::BoundingBox::matches_element` | method (SbmlObject) | bound | BoundingBox.matches_element | `sbml-object-identity` |
| `layout::BoundingBox::meta_id` | method (SBase) | bound | BoundingBox.meta_id | `trait-accessor` |
| `layout::BoundingBox::name` | method (SBase) | bound | BoundingBox.name | `trait-accessor` |
| `layout::BoundingBox::new` | method | bound | BoundingBox.new | `constructor` |
| `layout::BoundingBox::new_empty` | method | bound | BoundingBox.new_empty | `constructor` |
| `layout::BoundingBox::notes` | method (SBase) | bound | BoundingBox.notes | `trait-accessor` |
| `layout::BoundingBox::position` | method | bound | BoundingBox.position; BoundingBox.create_position | `child` |
| `layout::BoundingBox::replaced_by` | method (SBase) | bound | BoundingBox.replaced_by | `trait-accessor` |
| `layout::BoundingBox::replaced_elements` | method (SBase) | bound | BoundingBox.replaced_elements | `trait-accessor` |
| `layout::BoundingBox::sbml_root` | method (SBase) | bound | BoundingBox.sbml_root | `sbase` |
| `layout::BoundingBox::sbo_term` | method (SBase) | bound | BoundingBox.sbo_term | `trait-accessor` |
| `layout::BoundingBox::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `layout::BoundingBox::try_from` | method (TryFrom) | not bound | - | `standard` |
| `layout::BoundingBox::try_from_element` | method (SbmlObject) | bound | BoundingBox.try_from_element | `sbml-object-identity` |
| `layout::BoundingBox::try_into` | method (TryInto) | not bound | - | `standard` |
| `layout::BoundingBox::type_id` | method (Any) | not bound | - | `standard` |
| `layout::BoundingBox::uncertainties` | method (SBase) | bound | BoundingBox.uncertainties | `trait-accessor` |
| `layout::BoundingBox::uncertainty` | method (SBase) | bound | BoundingBox.uncertainty | `trait-accessor` |
| `layout::BoundingBox::xml_element` | method (XmlWrapper) | bound | BoundingBox.element | `xml-wrapper` |
| `layout::CompartmentGlyph` | struct | bound | CompartmentGlyph | `wrapper-type` |
| `layout::CompartmentGlyph::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `layout::CompartmentGlyph::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | CompartmentGlyph.ELEMENT_NAME | `sbml-object-identity` |
| `layout::CompartmentGlyph::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | CompartmentGlyph.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `layout::CompartmentGlyph::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `layout::CompartmentGlyph::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `layout::CompartmentGlyph::XSI_TYPE` | associatedconstant (SbmlObject) | bound | CompartmentGlyph.XSI_TYPE | `sbml-object-identity` |
| `layout::CompartmentGlyph::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `layout::CompartmentGlyph::annotation` | method (SBase) | bound | CompartmentGlyph.annotation | `trait-accessor` |
| `layout::CompartmentGlyph::borrow` | method (Borrow) | not bound | - | `standard` |
| `layout::CompartmentGlyph::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `layout::CompartmentGlyph::bounding_box` | method | bound | CompartmentGlyph.bounding_box; CompartmentGlyph.create_bounding_box | `child` |
| `layout::CompartmentGlyph::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::CompartmentGlyph::cast_from_super` | method (XmlSubtype) | bound | CompartmentGlyph.cast_from_super | `subtype-cast` |
| `layout::CompartmentGlyph::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::CompartmentGlyph::cbo_term` | method (SBase) | bound | CompartmentGlyph.cbo_term | `trait-accessor` |
| `layout::CompartmentGlyph::changed_maths` | method (SBase) | bound | CompartmentGlyph.changed_maths | `trait-accessor` |
| `layout::CompartmentGlyph::clone` | method (Clone) | not bound | - | `standard` |
| `layout::CompartmentGlyph::clone_from` | method (Clone) | not bound | - | `standard` |
| `layout::CompartmentGlyph::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `layout::CompartmentGlyph::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `layout::CompartmentGlyph::compartment` | method | bound | CompartmentGlyph.compartment | `property` |
| `layout::CompartmentGlyph::dimensions` | method (SBase) | bound | CompartmentGlyph.dimensions | `trait-accessor` |
| `layout::CompartmentGlyph::element_names` | method (SbmlObject) | bound | CompartmentGlyph.element_names | `sbml-object-identity` |
| `layout::CompartmentGlyph::expected_tag_name` | method (XmlNamedSubtype) | bound | CompartmentGlyph.expected_tag_name | `subtype-cast` |
| `layout::CompartmentGlyph::fmt` | method (Debug) | not bound | - | `standard` |
| `layout::CompartmentGlyph::from` | method (From) | not bound | - | `standard` |
| `layout::CompartmentGlyph::id` | method | bound | CompartmentGlyph.id | `property` |
| `layout::CompartmentGlyph::indices` | method (SBase) | bound | CompartmentGlyph.indices | `trait-accessor` |
| `layout::CompartmentGlyph::into` | method (Into) | not bound | - | `standard` |
| `layout::CompartmentGlyph::is_element` | method (SbmlObject) | bound | CompartmentGlyph.is_element | `sbml-object-identity` |
| `layout::CompartmentGlyph::matches_element` | method (SbmlObject) | bound | CompartmentGlyph.matches_element | `sbml-object-identity` |
| `layout::CompartmentGlyph::meta_id` | method (SBase) | bound | CompartmentGlyph.meta_id | `trait-accessor` |
| `layout::CompartmentGlyph::meta_id_ref` | method | bound | CompartmentGlyph.meta_id_ref | `property` |
| `layout::CompartmentGlyph::name` | method (SBase) | bound | CompartmentGlyph.name | `trait-accessor` |
| `layout::CompartmentGlyph::new` | method | bound | CompartmentGlyph.new | `constructor` |
| `layout::CompartmentGlyph::new_empty` | method | bound | CompartmentGlyph.new_empty | `constructor` |
| `layout::CompartmentGlyph::notes` | method (SBase) | bound | CompartmentGlyph.notes | `trait-accessor` |
| `layout::CompartmentGlyph::order` | method | bound | CompartmentGlyph.order | `property` |
| `layout::CompartmentGlyph::replaced_by` | method (SBase) | bound | CompartmentGlyph.replaced_by | `trait-accessor` |
| `layout::CompartmentGlyph::replaced_elements` | method (SBase) | bound | CompartmentGlyph.replaced_elements | `trait-accessor` |
| `layout::CompartmentGlyph::sbml_root` | method (SBase) | bound | CompartmentGlyph.sbml_root | `sbase` |
| `layout::CompartmentGlyph::sbo_term` | method (SBase) | bound | CompartmentGlyph.sbo_term | `trait-accessor` |
| `layout::CompartmentGlyph::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `layout::CompartmentGlyph::try_cast_from_super` | method (XmlSubtype) | bound | CompartmentGlyph.try_cast_from_super | `subtype-cast` |
| `layout::CompartmentGlyph::try_from` | method (TryFrom) | not bound | - | `standard` |
| `layout::CompartmentGlyph::try_from_element` | method (SbmlObject) | bound | CompartmentGlyph.try_from_element | `sbml-object-identity` |
| `layout::CompartmentGlyph::try_into` | method (TryInto) | not bound | - | `standard` |
| `layout::CompartmentGlyph::type_id` | method (Any) | not bound | - | `standard` |
| `layout::CompartmentGlyph::uncertainties` | method (SBase) | bound | CompartmentGlyph.uncertainties | `trait-accessor` |
| `layout::CompartmentGlyph::uncertainty` | method (SBase) | bound | CompartmentGlyph.uncertainty | `trait-accessor` |
| `layout::CompartmentGlyph::upcast` | method (XmlSubtype) | bound | CompartmentGlyph.upcast | `subtype-cast` |
| `layout::CompartmentGlyph::xml_element` | method (XmlWrapper) | bound | CompartmentGlyph.element | `xml-wrapper` |
| `layout::CubicBezier` | struct | bound | CubicBezier | `wrapper-type` |
| `layout::CubicBezier::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `layout::CubicBezier::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | CubicBezier.ELEMENT_NAME | `sbml-object-identity` |
| `layout::CubicBezier::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | CubicBezier.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `layout::CubicBezier::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `layout::CubicBezier::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `layout::CubicBezier::XSI_TYPE` | associatedconstant (SbmlObject) | bound | CubicBezier.XSI_TYPE | `sbml-object-identity` |
| `layout::CubicBezier::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `layout::CubicBezier::annotation` | method (SBase) | bound | CubicBezier.annotation | `trait-accessor` |
| `layout::CubicBezier::base_point1` | method | bound | CubicBezier.base_point1; CubicBezier.create_base_point1 | `child` |
| `layout::CubicBezier::base_point2` | method | bound | CubicBezier.base_point2; CubicBezier.create_base_point2 | `child` |
| `layout::CubicBezier::borrow` | method (Borrow) | not bound | - | `standard` |
| `layout::CubicBezier::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `layout::CubicBezier::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::CubicBezier::cast_from_super` | method (XmlSubtype) | bound | CubicBezier.cast_from_super | `subtype-cast` |
| `layout::CubicBezier::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::CubicBezier::cbo_term` | method (SBase) | bound | CubicBezier.cbo_term | `trait-accessor` |
| `layout::CubicBezier::changed_maths` | method (SBase) | bound | CubicBezier.changed_maths | `trait-accessor` |
| `layout::CubicBezier::clone` | method (Clone) | not bound | - | `standard` |
| `layout::CubicBezier::clone_from` | method (Clone) | not bound | - | `standard` |
| `layout::CubicBezier::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `layout::CubicBezier::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `layout::CubicBezier::dimensions` | method (SBase) | bound | CubicBezier.dimensions | `trait-accessor` |
| `layout::CubicBezier::element_names` | method (SbmlObject) | bound | CubicBezier.element_names | `sbml-object-identity` |
| `layout::CubicBezier::end` | method | bound | CubicBezier.end; CubicBezier.create_end | `child` |
| `layout::CubicBezier::fmt` | method (Debug) | not bound | - | `standard` |
| `layout::CubicBezier::from` | method (From) | not bound | - | `standard` |
| `layout::CubicBezier::id` | method (SBase) | bound | CubicBezier.id | `trait-accessor` |
| `layout::CubicBezier::indices` | method (SBase) | bound | CubicBezier.indices | `trait-accessor` |
| `layout::CubicBezier::into` | method (Into) | not bound | - | `standard` |
| `layout::CubicBezier::is_element` | method (SbmlObject) | bound | CubicBezier.is_element | `sbml-object-identity` |
| `layout::CubicBezier::matches_element` | method (SbmlObject) | bound | CubicBezier.matches_element | `sbml-object-identity` |
| `layout::CubicBezier::meta_id` | method (SBase) | bound | CubicBezier.meta_id | `trait-accessor` |
| `layout::CubicBezier::name` | method (SBase) | bound | CubicBezier.name | `trait-accessor` |
| `layout::CubicBezier::new` | method | bound | CubicBezier.new | `constructor` |
| `layout::CubicBezier::new_empty` | method | bound | CubicBezier.new_empty | `constructor` |
| `layout::CubicBezier::notes` | method (SBase) | bound | CubicBezier.notes | `trait-accessor` |
| `layout::CubicBezier::replaced_by` | method (SBase) | bound | CubicBezier.replaced_by | `trait-accessor` |
| `layout::CubicBezier::replaced_elements` | method (SBase) | bound | CubicBezier.replaced_elements | `trait-accessor` |
| `layout::CubicBezier::sbml_root` | method (SBase) | bound | CubicBezier.sbml_root | `sbase` |
| `layout::CubicBezier::sbo_term` | method (SBase) | bound | CubicBezier.sbo_term | `trait-accessor` |
| `layout::CubicBezier::start` | method | bound | CubicBezier.start; CubicBezier.create_start | `child` |
| `layout::CubicBezier::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `layout::CubicBezier::try_cast_from_super` | method (XmlSubtype) | bound | CubicBezier.try_cast_from_super | `subtype-cast` |
| `layout::CubicBezier::try_from` | method (TryFrom) | not bound | - | `standard` |
| `layout::CubicBezier::try_from_element` | method (SbmlObject) | bound | CubicBezier.try_from_element | `sbml-object-identity` |
| `layout::CubicBezier::try_into` | method (TryInto) | not bound | - | `standard` |
| `layout::CubicBezier::type_id` | method (Any) | not bound | - | `standard` |
| `layout::CubicBezier::uncertainties` | method (SBase) | bound | CubicBezier.uncertainties | `trait-accessor` |
| `layout::CubicBezier::uncertainty` | method (SBase) | bound | CubicBezier.uncertainty | `trait-accessor` |
| `layout::CubicBezier::upcast` | method (XmlSubtype) | bound | CubicBezier.upcast | `subtype-cast` |
| `layout::CubicBezier::xml_element` | method (XmlWrapper) | bound | CubicBezier.element | `xml-wrapper` |
| `layout::CubicBezier::xsi_type` | method | bound | CubicBezier.xsi_type | `property` |
| `layout::Curve` | struct | bound | Curve | `wrapper-type` |
| `layout::Curve::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `layout::Curve::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Curve.ELEMENT_NAME | `sbml-object-identity` |
| `layout::Curve::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Curve.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `layout::Curve::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `layout::Curve::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `layout::Curve::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Curve.XSI_TYPE | `sbml-object-identity` |
| `layout::Curve::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `layout::Curve::annotation` | method (SBase) | bound | Curve.annotation | `trait-accessor` |
| `layout::Curve::borrow` | method (Borrow) | not bound | - | `standard` |
| `layout::Curve::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `layout::Curve::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::Curve::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::Curve::cbo_term` | method (SBase) | bound | Curve.cbo_term | `trait-accessor` |
| `layout::Curve::changed_maths` | method (SBase) | bound | Curve.changed_maths | `trait-accessor` |
| `layout::Curve::clone` | method (Clone) | not bound | - | `standard` |
| `layout::Curve::clone_from` | method (Clone) | not bound | - | `standard` |
| `layout::Curve::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `layout::Curve::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `layout::Curve::curve_segments` | method | bound | Curve.curve_segments; Curve.create_curve_segments | `child` |
| `layout::Curve::dimensions` | method (SBase) | bound | Curve.dimensions | `trait-accessor` |
| `layout::Curve::element_names` | method (SbmlObject) | bound | Curve.element_names | `sbml-object-identity` |
| `layout::Curve::fmt` | method (Debug) | not bound | - | `standard` |
| `layout::Curve::from` | method (From) | not bound | - | `standard` |
| `layout::Curve::id` | method (SBase) | bound | Curve.id | `trait-accessor` |
| `layout::Curve::indices` | method (SBase) | bound | Curve.indices | `trait-accessor` |
| `layout::Curve::into` | method (Into) | not bound | - | `standard` |
| `layout::Curve::is_element` | method (SbmlObject) | bound | Curve.is_element | `sbml-object-identity` |
| `layout::Curve::matches_element` | method (SbmlObject) | bound | Curve.matches_element | `sbml-object-identity` |
| `layout::Curve::meta_id` | method (SBase) | bound | Curve.meta_id | `trait-accessor` |
| `layout::Curve::name` | method (SBase) | bound | Curve.name | `trait-accessor` |
| `layout::Curve::new` | method | bound | Curve.new | `constructor` |
| `layout::Curve::new_empty` | method | bound | Curve.new_empty | `constructor` |
| `layout::Curve::notes` | method (SBase) | bound | Curve.notes | `trait-accessor` |
| `layout::Curve::replaced_by` | method (SBase) | bound | Curve.replaced_by | `trait-accessor` |
| `layout::Curve::replaced_elements` | method (SBase) | bound | Curve.replaced_elements | `trait-accessor` |
| `layout::Curve::sbml_root` | method (SBase) | bound | Curve.sbml_root | `sbase` |
| `layout::Curve::sbo_term` | method (SBase) | bound | Curve.sbo_term | `trait-accessor` |
| `layout::Curve::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `layout::Curve::try_from` | method (TryFrom) | not bound | - | `standard` |
| `layout::Curve::try_from_element` | method (SbmlObject) | bound | Curve.try_from_element | `sbml-object-identity` |
| `layout::Curve::try_into` | method (TryInto) | not bound | - | `standard` |
| `layout::Curve::type_id` | method (Any) | not bound | - | `standard` |
| `layout::Curve::uncertainties` | method (SBase) | bound | Curve.uncertainties | `trait-accessor` |
| `layout::Curve::uncertainty` | method (SBase) | bound | Curve.uncertainty | `trait-accessor` |
| `layout::Curve::xml_element` | method (XmlWrapper) | bound | Curve.element | `xml-wrapper` |
| `layout::Dimensions` | struct | bound | Dimensions | `wrapper-type` |
| `layout::Dimensions::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `layout::Dimensions::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Dimensions.ELEMENT_NAME | `sbml-object-identity` |
| `layout::Dimensions::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Dimensions.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `layout::Dimensions::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `layout::Dimensions::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `layout::Dimensions::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Dimensions.XSI_TYPE | `sbml-object-identity` |
| `layout::Dimensions::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `layout::Dimensions::annotation` | method (SBase) | bound | Dimensions.annotation | `trait-accessor` |
| `layout::Dimensions::borrow` | method (Borrow) | not bound | - | `standard` |
| `layout::Dimensions::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `layout::Dimensions::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::Dimensions::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::Dimensions::cbo_term` | method (SBase) | bound | Dimensions.cbo_term | `trait-accessor` |
| `layout::Dimensions::changed_maths` | method (SBase) | bound | Dimensions.changed_maths | `trait-accessor` |
| `layout::Dimensions::clone` | method (Clone) | not bound | - | `standard` |
| `layout::Dimensions::clone_from` | method (Clone) | not bound | - | `standard` |
| `layout::Dimensions::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `layout::Dimensions::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `layout::Dimensions::depth` | method | bound | Dimensions.depth | `property` |
| `layout::Dimensions::dimensions` | method (SBase) | bound | Dimensions.dimensions | `trait-accessor` |
| `layout::Dimensions::element_names` | method (SbmlObject) | bound | Dimensions.element_names | `sbml-object-identity` |
| `layout::Dimensions::fmt` | method (Debug) | not bound | - | `standard` |
| `layout::Dimensions::from` | method (From) | not bound | - | `standard` |
| `layout::Dimensions::height` | method | bound | Dimensions.height | `property` |
| `layout::Dimensions::id` | method | bound | Dimensions.id | `property` |
| `layout::Dimensions::indices` | method (SBase) | bound | Dimensions.indices | `trait-accessor` |
| `layout::Dimensions::into` | method (Into) | not bound | - | `standard` |
| `layout::Dimensions::is_element` | method (SbmlObject) | bound | Dimensions.is_element | `sbml-object-identity` |
| `layout::Dimensions::matches_element` | method (SbmlObject) | bound | Dimensions.matches_element | `sbml-object-identity` |
| `layout::Dimensions::meta_id` | method (SBase) | bound | Dimensions.meta_id | `trait-accessor` |
| `layout::Dimensions::name` | method (SBase) | bound | Dimensions.name | `trait-accessor` |
| `layout::Dimensions::new` | method | bound | Dimensions.new | `constructor` |
| `layout::Dimensions::new_empty` | method | bound | Dimensions.new_empty | `constructor` |
| `layout::Dimensions::notes` | method (SBase) | bound | Dimensions.notes | `trait-accessor` |
| `layout::Dimensions::replaced_by` | method (SBase) | bound | Dimensions.replaced_by | `trait-accessor` |
| `layout::Dimensions::replaced_elements` | method (SBase) | bound | Dimensions.replaced_elements | `trait-accessor` |
| `layout::Dimensions::sbml_root` | method (SBase) | bound | Dimensions.sbml_root | `sbase` |
| `layout::Dimensions::sbo_term` | method (SBase) | bound | Dimensions.sbo_term | `trait-accessor` |
| `layout::Dimensions::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `layout::Dimensions::try_from` | method (TryFrom) | not bound | - | `standard` |
| `layout::Dimensions::try_from_element` | method (SbmlObject) | bound | Dimensions.try_from_element | `sbml-object-identity` |
| `layout::Dimensions::try_into` | method (TryInto) | not bound | - | `standard` |
| `layout::Dimensions::type_id` | method (Any) | not bound | - | `standard` |
| `layout::Dimensions::uncertainties` | method (SBase) | bound | Dimensions.uncertainties | `trait-accessor` |
| `layout::Dimensions::uncertainty` | method (SBase) | bound | Dimensions.uncertainty | `trait-accessor` |
| `layout::Dimensions::width` | method | bound | Dimensions.width | `property` |
| `layout::Dimensions::xml_element` | method (XmlWrapper) | bound | Dimensions.element | `xml-wrapper` |
| `layout::GeneralGlyph` | struct | bound | GeneralGlyph | `wrapper-type` |
| `layout::GeneralGlyph::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `layout::GeneralGlyph::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | GeneralGlyph.ELEMENT_NAME | `sbml-object-identity` |
| `layout::GeneralGlyph::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | GeneralGlyph.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `layout::GeneralGlyph::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `layout::GeneralGlyph::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `layout::GeneralGlyph::XSI_TYPE` | associatedconstant (SbmlObject) | bound | GeneralGlyph.XSI_TYPE | `sbml-object-identity` |
| `layout::GeneralGlyph::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `layout::GeneralGlyph::annotation` | method (SBase) | bound | GeneralGlyph.annotation | `trait-accessor` |
| `layout::GeneralGlyph::borrow` | method (Borrow) | not bound | - | `standard` |
| `layout::GeneralGlyph::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `layout::GeneralGlyph::bounding_box` | method | bound | GeneralGlyph.bounding_box; GeneralGlyph.create_bounding_box | `child` |
| `layout::GeneralGlyph::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::GeneralGlyph::cast_from_super` | method (XmlSubtype) | bound | GeneralGlyph.cast_from_super | `subtype-cast` |
| `layout::GeneralGlyph::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::GeneralGlyph::cbo_term` | method (SBase) | bound | GeneralGlyph.cbo_term | `trait-accessor` |
| `layout::GeneralGlyph::changed_maths` | method (SBase) | bound | GeneralGlyph.changed_maths | `trait-accessor` |
| `layout::GeneralGlyph::clone` | method (Clone) | not bound | - | `standard` |
| `layout::GeneralGlyph::clone_from` | method (Clone) | not bound | - | `standard` |
| `layout::GeneralGlyph::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `layout::GeneralGlyph::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `layout::GeneralGlyph::curve` | method | bound | GeneralGlyph.curve; GeneralGlyph.create_curve | `child` |
| `layout::GeneralGlyph::dimensions` | method (SBase) | bound | GeneralGlyph.dimensions | `trait-accessor` |
| `layout::GeneralGlyph::element_names` | method (SbmlObject) | bound | GeneralGlyph.element_names | `sbml-object-identity` |
| `layout::GeneralGlyph::expected_tag_name` | method (XmlNamedSubtype) | bound | GeneralGlyph.expected_tag_name | `subtype-cast` |
| `layout::GeneralGlyph::fmt` | method (Debug) | not bound | - | `standard` |
| `layout::GeneralGlyph::from` | method (From) | not bound | - | `standard` |
| `layout::GeneralGlyph::id` | method | bound | GeneralGlyph.id | `property` |
| `layout::GeneralGlyph::indices` | method (SBase) | bound | GeneralGlyph.indices | `trait-accessor` |
| `layout::GeneralGlyph::into` | method (Into) | not bound | - | `standard` |
| `layout::GeneralGlyph::is_element` | method (SbmlObject) | bound | GeneralGlyph.is_element | `sbml-object-identity` |
| `layout::GeneralGlyph::matches_element` | method (SbmlObject) | bound | GeneralGlyph.matches_element | `sbml-object-identity` |
| `layout::GeneralGlyph::meta_id` | method (SBase) | bound | GeneralGlyph.meta_id | `trait-accessor` |
| `layout::GeneralGlyph::meta_id_ref` | method | bound | GeneralGlyph.meta_id_ref | `property` |
| `layout::GeneralGlyph::name` | method (SBase) | bound | GeneralGlyph.name | `trait-accessor` |
| `layout::GeneralGlyph::new` | method | bound | GeneralGlyph.new | `constructor` |
| `layout::GeneralGlyph::new_empty` | method | bound | GeneralGlyph.new_empty | `constructor` |
| `layout::GeneralGlyph::notes` | method (SBase) | bound | GeneralGlyph.notes | `trait-accessor` |
| `layout::GeneralGlyph::reference` | method | bound | GeneralGlyph.reference | `property` |
| `layout::GeneralGlyph::reference_glyphs` | method | bound | GeneralGlyph.reference_glyphs; GeneralGlyph.create_reference_glyphs | `child` |
| `layout::GeneralGlyph::replaced_by` | method (SBase) | bound | GeneralGlyph.replaced_by | `trait-accessor` |
| `layout::GeneralGlyph::replaced_elements` | method (SBase) | bound | GeneralGlyph.replaced_elements | `trait-accessor` |
| `layout::GeneralGlyph::sbml_root` | method (SBase) | bound | GeneralGlyph.sbml_root | `sbase` |
| `layout::GeneralGlyph::sbo_term` | method (SBase) | bound | GeneralGlyph.sbo_term | `trait-accessor` |
| `layout::GeneralGlyph::sub_glyphs` | method | bound | GeneralGlyph.sub_glyphs; GeneralGlyph.create_sub_glyphs | `child` |
| `layout::GeneralGlyph::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `layout::GeneralGlyph::try_cast_from_super` | method (XmlSubtype) | bound | GeneralGlyph.try_cast_from_super | `subtype-cast` |
| `layout::GeneralGlyph::try_from` | method (TryFrom) | not bound | - | `standard` |
| `layout::GeneralGlyph::try_from_element` | method (SbmlObject) | bound | GeneralGlyph.try_from_element | `sbml-object-identity` |
| `layout::GeneralGlyph::try_into` | method (TryInto) | not bound | - | `standard` |
| `layout::GeneralGlyph::type_id` | method (Any) | not bound | - | `standard` |
| `layout::GeneralGlyph::uncertainties` | method (SBase) | bound | GeneralGlyph.uncertainties | `trait-accessor` |
| `layout::GeneralGlyph::uncertainty` | method (SBase) | bound | GeneralGlyph.uncertainty | `trait-accessor` |
| `layout::GeneralGlyph::upcast` | method (XmlSubtype) | bound | GeneralGlyph.upcast | `subtype-cast` |
| `layout::GeneralGlyph::xml_element` | method (XmlWrapper) | bound | GeneralGlyph.element | `xml-wrapper` |
| `layout::GraphicalObject` | struct | bound | GraphicalObject | `wrapper-type` |
| `layout::GraphicalObject::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `layout::GraphicalObject::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | GraphicalObject.ELEMENT_NAME | `sbml-object-identity` |
| `layout::GraphicalObject::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | GraphicalObject.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `layout::GraphicalObject::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `layout::GraphicalObject::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `layout::GraphicalObject::XSI_TYPE` | associatedconstant (SbmlObject) | bound | GraphicalObject.XSI_TYPE | `sbml-object-identity` |
| `layout::GraphicalObject::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `layout::GraphicalObject::annotation` | method (SBase) | bound | GraphicalObject.annotation | `trait-accessor` |
| `layout::GraphicalObject::borrow` | method (Borrow) | not bound | - | `standard` |
| `layout::GraphicalObject::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `layout::GraphicalObject::bounding_box` | method | bound | GraphicalObject.bounding_box; GraphicalObject.create_bounding_box | `child` |
| `layout::GraphicalObject::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::GraphicalObject::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::GraphicalObject::cbo_term` | method (SBase) | bound | GraphicalObject.cbo_term | `trait-accessor` |
| `layout::GraphicalObject::changed_maths` | method (SBase) | bound | GraphicalObject.changed_maths | `trait-accessor` |
| `layout::GraphicalObject::clone` | method (Clone) | not bound | - | `standard` |
| `layout::GraphicalObject::clone_from` | method (Clone) | not bound | - | `standard` |
| `layout::GraphicalObject::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `layout::GraphicalObject::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `layout::GraphicalObject::dimensions` | method (SBase) | bound | GraphicalObject.dimensions | `trait-accessor` |
| `layout::GraphicalObject::downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `layout::GraphicalObject::element_names` | method (SbmlObject) | bound | GraphicalObject.element_names | `sbml-object-identity` |
| `layout::GraphicalObject::expected_tag_name` | method (XmlNamedSubtype) | not bound | - | `blanket-listing` |
| `layout::GraphicalObject::fmt` | method (Debug) | not bound | - | `standard` |
| `layout::GraphicalObject::from` | method (From) | not bound | - | `standard` |
| `layout::GraphicalObject::id` | method | bound | GraphicalObject.id | `property` |
| `layout::GraphicalObject::indices` | method (SBase) | bound | GraphicalObject.indices | `trait-accessor` |
| `layout::GraphicalObject::into` | method (Into) | not bound | - | `standard` |
| `layout::GraphicalObject::is_element` | method (SbmlObject) | bound | GraphicalObject.is_element | `sbml-object-identity` |
| `layout::GraphicalObject::is_instance` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `layout::GraphicalObject::matches_element` | method (SbmlObject) | bound | GraphicalObject.matches_element | `sbml-object-identity` |
| `layout::GraphicalObject::meta_id` | method (SBase) | bound | GraphicalObject.meta_id | `trait-accessor` |
| `layout::GraphicalObject::meta_id_ref` | method | bound | GraphicalObject.meta_id_ref | `property` |
| `layout::GraphicalObject::name` | method (SBase) | bound | GraphicalObject.name | `trait-accessor` |
| `layout::GraphicalObject::new` | method | bound | GraphicalObject.new | `constructor` |
| `layout::GraphicalObject::new_empty` | method | bound | GraphicalObject.new_empty | `constructor` |
| `layout::GraphicalObject::notes` | method (SBase) | bound | GraphicalObject.notes | `trait-accessor` |
| `layout::GraphicalObject::replaced_by` | method (SBase) | bound | GraphicalObject.replaced_by | `trait-accessor` |
| `layout::GraphicalObject::replaced_elements` | method (SBase) | bound | GraphicalObject.replaced_elements | `trait-accessor` |
| `layout::GraphicalObject::sbml_root` | method (SBase) | bound | GraphicalObject.sbml_root | `sbase` |
| `layout::GraphicalObject::sbo_term` | method (SBase) | bound | GraphicalObject.sbo_term | `trait-accessor` |
| `layout::GraphicalObject::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `layout::GraphicalObject::try_downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `layout::GraphicalObject::try_from` | method (TryFrom) | not bound | - | `standard` |
| `layout::GraphicalObject::try_from_element` | method (SbmlObject) | bound | GraphicalObject.try_from_element | `sbml-object-identity` |
| `layout::GraphicalObject::try_into` | method (TryInto) | not bound | - | `standard` |
| `layout::GraphicalObject::type_id` | method (Any) | not bound | - | `standard` |
| `layout::GraphicalObject::uncertainties` | method (SBase) | bound | GraphicalObject.uncertainties | `trait-accessor` |
| `layout::GraphicalObject::uncertainty` | method (SBase) | bound | GraphicalObject.uncertainty | `trait-accessor` |
| `layout::GraphicalObject::xml_element` | method (XmlWrapper) | bound | GraphicalObject.element | `xml-wrapper` |
| `layout::Layout` | struct | bound | Layout | `wrapper-type` |
| `layout::Layout::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `layout::Layout::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Layout.ELEMENT_NAME | `sbml-object-identity` |
| `layout::Layout::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Layout.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `layout::Layout::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `layout::Layout::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `layout::Layout::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Layout.XSI_TYPE | `sbml-object-identity` |
| `layout::Layout::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `layout::Layout::additional_graph_obj` | method | bound | Layout.additional_graph_obj; Layout.create_additional_graph_obj | `child` |
| `layout::Layout::annotation` | method (SBase) | bound | Layout.annotation | `trait-accessor` |
| `layout::Layout::borrow` | method (Borrow) | not bound | - | `standard` |
| `layout::Layout::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `layout::Layout::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::Layout::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::Layout::cbo_term` | method (SBase) | bound | Layout.cbo_term | `trait-accessor` |
| `layout::Layout::changed_maths` | method (SBase) | bound | Layout.changed_maths | `trait-accessor` |
| `layout::Layout::clone` | method (Clone) | not bound | - | `standard` |
| `layout::Layout::clone_from` | method (Clone) | not bound | - | `standard` |
| `layout::Layout::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `layout::Layout::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `layout::Layout::compartment_glyphs` | method | bound | Layout.compartment_glyphs; Layout.create_compartment_glyphs | `child` |
| `layout::Layout::dimensions` | method | bound | Layout.dimensions; Layout.create_dimensions | `child` |
| `layout::Layout::element_names` | method (SbmlObject) | bound | Layout.element_names | `sbml-object-identity` |
| `layout::Layout::fmt` | method (Debug) | not bound | - | `standard` |
| `layout::Layout::from` | method (From) | not bound | - | `standard` |
| `layout::Layout::id` | method | bound | Layout.id | `property` |
| `layout::Layout::indices` | method (SBase) | bound | Layout.indices | `trait-accessor` |
| `layout::Layout::into` | method (Into) | not bound | - | `standard` |
| `layout::Layout::is_element` | method (SbmlObject) | bound | Layout.is_element | `sbml-object-identity` |
| `layout::Layout::matches_element` | method (SbmlObject) | bound | Layout.matches_element | `sbml-object-identity` |
| `layout::Layout::meta_id` | method (SBase) | bound | Layout.meta_id | `trait-accessor` |
| `layout::Layout::name` | method | bound | Layout.name | `property` |
| `layout::Layout::new` | method | bound | Layout.new | `constructor` |
| `layout::Layout::new_empty` | method | bound | Layout.new_empty | `constructor` |
| `layout::Layout::notes` | method (SBase) | bound | Layout.notes | `trait-accessor` |
| `layout::Layout::reaction_glyphs` | method | bound | Layout.reaction_glyphs; Layout.create_reaction_glyphs | `child` |
| `layout::Layout::replaced_by` | method (SBase) | bound | Layout.replaced_by | `trait-accessor` |
| `layout::Layout::replaced_elements` | method (SBase) | bound | Layout.replaced_elements | `trait-accessor` |
| `layout::Layout::sbml_root` | method (SBase) | bound | Layout.sbml_root | `sbase` |
| `layout::Layout::sbo_term` | method (SBase) | bound | Layout.sbo_term | `trait-accessor` |
| `layout::Layout::species_glyphs` | method | bound | Layout.species_glyphs; Layout.create_species_glyphs | `child` |
| `layout::Layout::text_glyphs` | method | bound | Layout.text_glyphs; Layout.create_text_glyphs | `child` |
| `layout::Layout::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `layout::Layout::try_from` | method (TryFrom) | not bound | - | `standard` |
| `layout::Layout::try_from_element` | method (SbmlObject) | bound | Layout.try_from_element | `sbml-object-identity` |
| `layout::Layout::try_into` | method (TryInto) | not bound | - | `standard` |
| `layout::Layout::type_id` | method (Any) | not bound | - | `standard` |
| `layout::Layout::uncertainties` | method (SBase) | bound | Layout.uncertainties | `trait-accessor` |
| `layout::Layout::uncertainty` | method (SBase) | bound | Layout.uncertainty | `trait-accessor` |
| `layout::Layout::xml_element` | method (XmlWrapper) | bound | Layout.element | `xml-wrapper` |
| `layout::LineSegment` | struct | bound | LineSegment | `wrapper-type` |
| `layout::LineSegment::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `layout::LineSegment::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | LineSegment.ELEMENT_NAME | `sbml-object-identity` |
| `layout::LineSegment::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | LineSegment.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `layout::LineSegment::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `layout::LineSegment::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `layout::LineSegment::XSI_TYPE` | associatedconstant (SbmlObject) | bound | LineSegment.XSI_TYPE | `sbml-object-identity` |
| `layout::LineSegment::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `layout::LineSegment::annotation` | method (SBase) | bound | LineSegment.annotation | `trait-accessor` |
| `layout::LineSegment::base_point1` | method | bound | LineSegment.base_point1; LineSegment.create_base_point1 | `child` |
| `layout::LineSegment::base_point2` | method | bound | LineSegment.base_point2; LineSegment.create_base_point2 | `child` |
| `layout::LineSegment::borrow` | method (Borrow) | not bound | - | `standard` |
| `layout::LineSegment::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `layout::LineSegment::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::LineSegment::cast_from_super` | method (XmlSubtype) | not bound | - | `blanket-listing` |
| `layout::LineSegment::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::LineSegment::cbo_term` | method (SBase) | bound | LineSegment.cbo_term | `trait-accessor` |
| `layout::LineSegment::changed_maths` | method (SBase) | bound | LineSegment.changed_maths | `trait-accessor` |
| `layout::LineSegment::clone` | method (Clone) | not bound | - | `standard` |
| `layout::LineSegment::clone_from` | method (Clone) | not bound | - | `standard` |
| `layout::LineSegment::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `layout::LineSegment::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `layout::LineSegment::dimensions` | method (SBase) | bound | LineSegment.dimensions | `trait-accessor` |
| `layout::LineSegment::downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `layout::LineSegment::element_names` | method (SbmlObject) | bound | LineSegment.element_names | `sbml-object-identity` |
| `layout::LineSegment::end` | method | bound | LineSegment.end; LineSegment.create_end | `child` |
| `layout::LineSegment::fmt` | method (Debug) | not bound | - | `standard` |
| `layout::LineSegment::from` | method (From) | not bound | - | `standard` |
| `layout::LineSegment::id` | method (SBase) | bound | LineSegment.id | `trait-accessor` |
| `layout::LineSegment::indices` | method (SBase) | bound | LineSegment.indices | `trait-accessor` |
| `layout::LineSegment::into` | method (Into) | not bound | - | `standard` |
| `layout::LineSegment::is_element` | method (SbmlObject) | bound | LineSegment.is_element | `sbml-object-identity` |
| `layout::LineSegment::is_instance` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `layout::LineSegment::matches_element` | method (SbmlObject) | bound | LineSegment.matches_element | `sbml-object-identity` |
| `layout::LineSegment::meta_id` | method (SBase) | bound | LineSegment.meta_id | `trait-accessor` |
| `layout::LineSegment::name` | method (SBase) | bound | LineSegment.name | `trait-accessor` |
| `layout::LineSegment::new` | method | bound | LineSegment.new | `constructor` |
| `layout::LineSegment::new_empty` | method | bound | LineSegment.new_empty | `constructor` |
| `layout::LineSegment::notes` | method (SBase) | bound | LineSegment.notes | `trait-accessor` |
| `layout::LineSegment::replaced_by` | method (SBase) | bound | LineSegment.replaced_by | `trait-accessor` |
| `layout::LineSegment::replaced_elements` | method (SBase) | bound | LineSegment.replaced_elements | `trait-accessor` |
| `layout::LineSegment::sbml_root` | method (SBase) | bound | LineSegment.sbml_root | `sbase` |
| `layout::LineSegment::sbo_term` | method (SBase) | bound | LineSegment.sbo_term | `trait-accessor` |
| `layout::LineSegment::start` | method | bound | LineSegment.start; LineSegment.create_start | `child` |
| `layout::LineSegment::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `layout::LineSegment::try_cast_from_super` | method (XmlSubtype) | not bound | - | `blanket-listing` |
| `layout::LineSegment::try_downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `layout::LineSegment::try_from` | method (TryFrom) | not bound | - | `standard` |
| `layout::LineSegment::try_from_element` | method (SbmlObject) | bound | LineSegment.try_from_element | `sbml-object-identity` |
| `layout::LineSegment::try_into` | method (TryInto) | not bound | - | `standard` |
| `layout::LineSegment::type_id` | method (Any) | not bound | - | `standard` |
| `layout::LineSegment::uncertainties` | method (SBase) | bound | LineSegment.uncertainties | `trait-accessor` |
| `layout::LineSegment::uncertainty` | method (SBase) | bound | LineSegment.uncertainty | `trait-accessor` |
| `layout::LineSegment::upcast` | method (XmlSubtype) | not bound | - | `blanket-listing` |
| `layout::LineSegment::xml_element` | method (XmlWrapper) | bound | LineSegment.element | `xml-wrapper` |
| `layout::LineSegment::xsi_type` | method | bound | LineSegment.xsi_type | `property` |
| `layout::Point` | struct | bound | Point | `wrapper-type` |
| `layout::Point::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `layout::Point::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Point.ELEMENT_NAME | `sbml-object-identity` |
| `layout::Point::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Point.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `layout::Point::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `layout::Point::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `layout::Point::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Point.XSI_TYPE | `sbml-object-identity` |
| `layout::Point::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `layout::Point::annotation` | method (SBase) | bound | Point.annotation | `trait-accessor` |
| `layout::Point::borrow` | method (Borrow) | not bound | - | `standard` |
| `layout::Point::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `layout::Point::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::Point::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::Point::cbo_term` | method (SBase) | bound | Point.cbo_term | `trait-accessor` |
| `layout::Point::changed_maths` | method (SBase) | bound | Point.changed_maths | `trait-accessor` |
| `layout::Point::clone` | method (Clone) | not bound | - | `standard` |
| `layout::Point::clone_from` | method (Clone) | not bound | - | `standard` |
| `layout::Point::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `layout::Point::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `layout::Point::dimensions` | method (SBase) | bound | Point.dimensions | `trait-accessor` |
| `layout::Point::element_names` | method (SbmlObject) | bound | Point.element_names | `sbml-object-identity` |
| `layout::Point::fmt` | method (Debug) | not bound | - | `standard` |
| `layout::Point::from` | method (From) | not bound | - | `standard` |
| `layout::Point::id` | method | bound | Point.id | `property` |
| `layout::Point::indices` | method (SBase) | bound | Point.indices | `trait-accessor` |
| `layout::Point::into` | method (Into) | not bound | - | `standard` |
| `layout::Point::is_element` | method (SbmlObject) | bound | Point.is_element | `sbml-object-identity` |
| `layout::Point::matches_element` | method (SbmlObject) | bound | Point.matches_element | `sbml-object-identity` |
| `layout::Point::meta_id` | method (SBase) | bound | Point.meta_id | `trait-accessor` |
| `layout::Point::name` | method (SBase) | bound | Point.name | `trait-accessor` |
| `layout::Point::new` | method | bound | Point.new | `constructor` |
| `layout::Point::new_empty` | method | bound | Point.new_empty | `constructor` |
| `layout::Point::notes` | method (SBase) | bound | Point.notes | `trait-accessor` |
| `layout::Point::replaced_by` | method (SBase) | bound | Point.replaced_by | `trait-accessor` |
| `layout::Point::replaced_elements` | method (SBase) | bound | Point.replaced_elements | `trait-accessor` |
| `layout::Point::sbml_root` | method (SBase) | bound | Point.sbml_root | `sbase` |
| `layout::Point::sbo_term` | method (SBase) | bound | Point.sbo_term | `trait-accessor` |
| `layout::Point::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `layout::Point::try_from` | method (TryFrom) | not bound | - | `standard` |
| `layout::Point::try_from_element` | method (SbmlObject) | bound | Point.try_from_element | `sbml-object-identity` |
| `layout::Point::try_into` | method (TryInto) | not bound | - | `standard` |
| `layout::Point::type_id` | method (Any) | not bound | - | `standard` |
| `layout::Point::uncertainties` | method (SBase) | bound | Point.uncertainties | `trait-accessor` |
| `layout::Point::uncertainty` | method (SBase) | bound | Point.uncertainty | `trait-accessor` |
| `layout::Point::x` | method | bound | Point.x | `property` |
| `layout::Point::xml_element` | method (XmlWrapper) | bound | Point.element | `xml-wrapper` |
| `layout::Point::y` | method | bound | Point.y | `property` |
| `layout::Point::z` | method | bound | Point.z | `property` |
| `layout::ReactionGlyph` | struct | bound | ReactionGlyph | `wrapper-type` |
| `layout::ReactionGlyph::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `layout::ReactionGlyph::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | ReactionGlyph.ELEMENT_NAME | `sbml-object-identity` |
| `layout::ReactionGlyph::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | ReactionGlyph.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `layout::ReactionGlyph::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `layout::ReactionGlyph::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `layout::ReactionGlyph::XSI_TYPE` | associatedconstant (SbmlObject) | bound | ReactionGlyph.XSI_TYPE | `sbml-object-identity` |
| `layout::ReactionGlyph::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `layout::ReactionGlyph::annotation` | method (SBase) | bound | ReactionGlyph.annotation | `trait-accessor` |
| `layout::ReactionGlyph::borrow` | method (Borrow) | not bound | - | `standard` |
| `layout::ReactionGlyph::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `layout::ReactionGlyph::bounding_box` | method | bound | ReactionGlyph.bounding_box; ReactionGlyph.create_bounding_box | `child` |
| `layout::ReactionGlyph::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::ReactionGlyph::cast_from_super` | method (XmlSubtype) | bound | ReactionGlyph.cast_from_super | `subtype-cast` |
| `layout::ReactionGlyph::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::ReactionGlyph::cbo_term` | method (SBase) | bound | ReactionGlyph.cbo_term | `trait-accessor` |
| `layout::ReactionGlyph::changed_maths` | method (SBase) | bound | ReactionGlyph.changed_maths | `trait-accessor` |
| `layout::ReactionGlyph::clone` | method (Clone) | not bound | - | `standard` |
| `layout::ReactionGlyph::clone_from` | method (Clone) | not bound | - | `standard` |
| `layout::ReactionGlyph::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `layout::ReactionGlyph::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `layout::ReactionGlyph::curve` | method | bound | ReactionGlyph.curve; ReactionGlyph.create_curve | `child` |
| `layout::ReactionGlyph::dimensions` | method (SBase) | bound | ReactionGlyph.dimensions | `trait-accessor` |
| `layout::ReactionGlyph::element_names` | method (SbmlObject) | bound | ReactionGlyph.element_names | `sbml-object-identity` |
| `layout::ReactionGlyph::expected_tag_name` | method (XmlNamedSubtype) | bound | ReactionGlyph.expected_tag_name | `subtype-cast` |
| `layout::ReactionGlyph::fmt` | method (Debug) | not bound | - | `standard` |
| `layout::ReactionGlyph::from` | method (From) | not bound | - | `standard` |
| `layout::ReactionGlyph::id` | method | bound | ReactionGlyph.id | `property` |
| `layout::ReactionGlyph::indices` | method (SBase) | bound | ReactionGlyph.indices | `trait-accessor` |
| `layout::ReactionGlyph::into` | method (Into) | not bound | - | `standard` |
| `layout::ReactionGlyph::is_element` | method (SbmlObject) | bound | ReactionGlyph.is_element | `sbml-object-identity` |
| `layout::ReactionGlyph::matches_element` | method (SbmlObject) | bound | ReactionGlyph.matches_element | `sbml-object-identity` |
| `layout::ReactionGlyph::meta_id` | method (SBase) | bound | ReactionGlyph.meta_id | `trait-accessor` |
| `layout::ReactionGlyph::meta_id_ref` | method | bound | ReactionGlyph.meta_id_ref | `property` |
| `layout::ReactionGlyph::name` | method (SBase) | bound | ReactionGlyph.name | `trait-accessor` |
| `layout::ReactionGlyph::new` | method | bound | ReactionGlyph.new | `constructor` |
| `layout::ReactionGlyph::new_empty` | method | bound | ReactionGlyph.new_empty | `constructor` |
| `layout::ReactionGlyph::notes` | method (SBase) | bound | ReactionGlyph.notes | `trait-accessor` |
| `layout::ReactionGlyph::reaction` | method | bound | ReactionGlyph.reaction | `property` |
| `layout::ReactionGlyph::replaced_by` | method (SBase) | bound | ReactionGlyph.replaced_by | `trait-accessor` |
| `layout::ReactionGlyph::replaced_elements` | method (SBase) | bound | ReactionGlyph.replaced_elements | `trait-accessor` |
| `layout::ReactionGlyph::sbml_root` | method (SBase) | bound | ReactionGlyph.sbml_root | `sbase` |
| `layout::ReactionGlyph::sbo_term` | method (SBase) | bound | ReactionGlyph.sbo_term | `trait-accessor` |
| `layout::ReactionGlyph::species_reference_glyphs` | method | bound | ReactionGlyph.species_reference_glyphs; ReactionGlyph.create_species_reference_glyphs | `child` |
| `layout::ReactionGlyph::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `layout::ReactionGlyph::try_cast_from_super` | method (XmlSubtype) | bound | ReactionGlyph.try_cast_from_super | `subtype-cast` |
| `layout::ReactionGlyph::try_from` | method (TryFrom) | not bound | - | `standard` |
| `layout::ReactionGlyph::try_from_element` | method (SbmlObject) | bound | ReactionGlyph.try_from_element | `sbml-object-identity` |
| `layout::ReactionGlyph::try_into` | method (TryInto) | not bound | - | `standard` |
| `layout::ReactionGlyph::type_id` | method (Any) | not bound | - | `standard` |
| `layout::ReactionGlyph::uncertainties` | method (SBase) | bound | ReactionGlyph.uncertainties | `trait-accessor` |
| `layout::ReactionGlyph::uncertainty` | method (SBase) | bound | ReactionGlyph.uncertainty | `trait-accessor` |
| `layout::ReactionGlyph::upcast` | method (XmlSubtype) | bound | ReactionGlyph.upcast | `subtype-cast` |
| `layout::ReactionGlyph::xml_element` | method (XmlWrapper) | bound | ReactionGlyph.element | `xml-wrapper` |
| `layout::ReferenceGlyph` | struct | bound | ReferenceGlyph | `wrapper-type` |
| `layout::ReferenceGlyph::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `layout::ReferenceGlyph::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | ReferenceGlyph.ELEMENT_NAME | `sbml-object-identity` |
| `layout::ReferenceGlyph::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | ReferenceGlyph.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `layout::ReferenceGlyph::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `layout::ReferenceGlyph::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `layout::ReferenceGlyph::XSI_TYPE` | associatedconstant (SbmlObject) | bound | ReferenceGlyph.XSI_TYPE | `sbml-object-identity` |
| `layout::ReferenceGlyph::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `layout::ReferenceGlyph::annotation` | method (SBase) | bound | ReferenceGlyph.annotation | `trait-accessor` |
| `layout::ReferenceGlyph::borrow` | method (Borrow) | not bound | - | `standard` |
| `layout::ReferenceGlyph::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `layout::ReferenceGlyph::bounding_box` | method | bound | ReferenceGlyph.bounding_box; ReferenceGlyph.create_bounding_box | `child` |
| `layout::ReferenceGlyph::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::ReferenceGlyph::cast_from_super` | method (XmlSubtype) | bound | ReferenceGlyph.cast_from_super | `subtype-cast` |
| `layout::ReferenceGlyph::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::ReferenceGlyph::cbo_term` | method (SBase) | bound | ReferenceGlyph.cbo_term | `trait-accessor` |
| `layout::ReferenceGlyph::changed_maths` | method (SBase) | bound | ReferenceGlyph.changed_maths | `trait-accessor` |
| `layout::ReferenceGlyph::clone` | method (Clone) | not bound | - | `standard` |
| `layout::ReferenceGlyph::clone_from` | method (Clone) | not bound | - | `standard` |
| `layout::ReferenceGlyph::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `layout::ReferenceGlyph::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `layout::ReferenceGlyph::curve` | method | bound | ReferenceGlyph.curve; ReferenceGlyph.create_curve | `child` |
| `layout::ReferenceGlyph::dimensions` | method (SBase) | bound | ReferenceGlyph.dimensions | `trait-accessor` |
| `layout::ReferenceGlyph::element_names` | method (SbmlObject) | bound | ReferenceGlyph.element_names | `sbml-object-identity` |
| `layout::ReferenceGlyph::expected_tag_name` | method (XmlNamedSubtype) | bound | ReferenceGlyph.expected_tag_name | `subtype-cast` |
| `layout::ReferenceGlyph::fmt` | method (Debug) | not bound | - | `standard` |
| `layout::ReferenceGlyph::from` | method (From) | not bound | - | `standard` |
| `layout::ReferenceGlyph::glyph` | method | bound | ReferenceGlyph.glyph | `property` |
| `layout::ReferenceGlyph::id` | method | bound | ReferenceGlyph.id | `property` |
| `layout::ReferenceGlyph::indices` | method (SBase) | bound | ReferenceGlyph.indices | `trait-accessor` |
| `layout::ReferenceGlyph::into` | method (Into) | not bound | - | `standard` |
| `layout::ReferenceGlyph::is_element` | method (SbmlObject) | bound | ReferenceGlyph.is_element | `sbml-object-identity` |
| `layout::ReferenceGlyph::matches_element` | method (SbmlObject) | bound | ReferenceGlyph.matches_element | `sbml-object-identity` |
| `layout::ReferenceGlyph::meta_id` | method (SBase) | bound | ReferenceGlyph.meta_id | `trait-accessor` |
| `layout::ReferenceGlyph::meta_id_ref` | method | bound | ReferenceGlyph.meta_id_ref | `property` |
| `layout::ReferenceGlyph::name` | method (SBase) | bound | ReferenceGlyph.name | `trait-accessor` |
| `layout::ReferenceGlyph::new` | method | bound | ReferenceGlyph.new | `constructor` |
| `layout::ReferenceGlyph::new_empty` | method | bound | ReferenceGlyph.new_empty | `constructor` |
| `layout::ReferenceGlyph::notes` | method (SBase) | bound | ReferenceGlyph.notes | `trait-accessor` |
| `layout::ReferenceGlyph::reference` | method | bound | ReferenceGlyph.reference | `property` |
| `layout::ReferenceGlyph::replaced_by` | method (SBase) | bound | ReferenceGlyph.replaced_by | `trait-accessor` |
| `layout::ReferenceGlyph::replaced_elements` | method (SBase) | bound | ReferenceGlyph.replaced_elements | `trait-accessor` |
| `layout::ReferenceGlyph::role` | method | bound | ReferenceGlyph.role | `property` |
| `layout::ReferenceGlyph::sbml_root` | method (SBase) | bound | ReferenceGlyph.sbml_root | `sbase` |
| `layout::ReferenceGlyph::sbo_term` | method (SBase) | bound | ReferenceGlyph.sbo_term | `trait-accessor` |
| `layout::ReferenceGlyph::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `layout::ReferenceGlyph::try_cast_from_super` | method (XmlSubtype) | bound | ReferenceGlyph.try_cast_from_super | `subtype-cast` |
| `layout::ReferenceGlyph::try_from` | method (TryFrom) | not bound | - | `standard` |
| `layout::ReferenceGlyph::try_from_element` | method (SbmlObject) | bound | ReferenceGlyph.try_from_element | `sbml-object-identity` |
| `layout::ReferenceGlyph::try_into` | method (TryInto) | not bound | - | `standard` |
| `layout::ReferenceGlyph::type_id` | method (Any) | not bound | - | `standard` |
| `layout::ReferenceGlyph::uncertainties` | method (SBase) | bound | ReferenceGlyph.uncertainties | `trait-accessor` |
| `layout::ReferenceGlyph::uncertainty` | method (SBase) | bound | ReferenceGlyph.uncertainty | `trait-accessor` |
| `layout::ReferenceGlyph::upcast` | method (XmlSubtype) | bound | ReferenceGlyph.upcast | `subtype-cast` |
| `layout::ReferenceGlyph::xml_element` | method (XmlWrapper) | bound | ReferenceGlyph.element | `xml-wrapper` |
| `layout::Role` | enum | bound | Role | `value-enum` |
| `layout::Role::Activator` | variant | bound | Role.ACTIVATOR | `enum-variant` |
| `layout::Role::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `layout::Role::Inhibitor` | variant | bound | Role.INHIBITOR | `enum-variant` |
| `layout::Role::Modifier` | variant | bound | Role.MODIFIER | `enum-variant` |
| `layout::Role::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `layout::Role::Product` | variant | bound | Role.PRODUCT | `enum-variant` |
| `layout::Role::Sideproduct` | variant | bound | Role.SIDEPRODUCT | `enum-variant` |
| `layout::Role::Sidesubstrate` | variant | bound | Role.SIDESUBSTRATE | `enum-variant` |
| `layout::Role::Substrate` | variant | bound | Role.SUBSTRATE | `enum-variant` |
| `layout::Role::Undefined` | variant | bound | Role.UNDEFINED | `enum-variant` |
| `layout::Role::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `layout::Role::borrow` | method (Borrow) | not bound | - | `standard` |
| `layout::Role::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `layout::Role::clone` | method (Clone) | not bound | - | `standard` |
| `layout::Role::clone_from` | method (Clone) | not bound | - | `standard` |
| `layout::Role::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `layout::Role::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `layout::Role::eq` | method (PartialEq) | not bound | - | `standard` |
| `layout::Role::fmt` | method (Debug) | not bound | - | `standard` |
| `layout::Role::from` | method (From) | not bound | - | `standard` |
| `layout::Role::into` | method (Into) | not bound | - | `standard` |
| `layout::Role::ne` | method (PartialEq) | not bound | - | `standard` |
| `layout::Role::set` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `layout::Role::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `layout::Role::to_string` | method (ToString) | not bound | - | `standard` |
| `layout::Role::trims_whitespace` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `layout::Role::try_from` | method (TryFrom) | not bound | - | `standard` |
| `layout::Role::try_get` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `layout::Role::try_into` | method (TryInto) | not bound | - | `standard` |
| `layout::Role::type_id` | method (Any) | not bound | - | `standard` |
| `layout::SpeciesGlyph` | struct | bound | SpeciesGlyph | `wrapper-type` |
| `layout::SpeciesGlyph::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `layout::SpeciesGlyph::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | SpeciesGlyph.ELEMENT_NAME | `sbml-object-identity` |
| `layout::SpeciesGlyph::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | SpeciesGlyph.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `layout::SpeciesGlyph::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `layout::SpeciesGlyph::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `layout::SpeciesGlyph::XSI_TYPE` | associatedconstant (SbmlObject) | bound | SpeciesGlyph.XSI_TYPE | `sbml-object-identity` |
| `layout::SpeciesGlyph::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `layout::SpeciesGlyph::annotation` | method (SBase) | bound | SpeciesGlyph.annotation | `trait-accessor` |
| `layout::SpeciesGlyph::borrow` | method (Borrow) | not bound | - | `standard` |
| `layout::SpeciesGlyph::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `layout::SpeciesGlyph::bounding_box` | method | bound | SpeciesGlyph.bounding_box; SpeciesGlyph.create_bounding_box | `child` |
| `layout::SpeciesGlyph::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::SpeciesGlyph::cast_from_super` | method (XmlSubtype) | bound | SpeciesGlyph.cast_from_super | `subtype-cast` |
| `layout::SpeciesGlyph::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::SpeciesGlyph::cbo_term` | method (SBase) | bound | SpeciesGlyph.cbo_term | `trait-accessor` |
| `layout::SpeciesGlyph::changed_maths` | method (SBase) | bound | SpeciesGlyph.changed_maths | `trait-accessor` |
| `layout::SpeciesGlyph::clone` | method (Clone) | not bound | - | `standard` |
| `layout::SpeciesGlyph::clone_from` | method (Clone) | not bound | - | `standard` |
| `layout::SpeciesGlyph::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `layout::SpeciesGlyph::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `layout::SpeciesGlyph::dimensions` | method (SBase) | bound | SpeciesGlyph.dimensions | `trait-accessor` |
| `layout::SpeciesGlyph::element_names` | method (SbmlObject) | bound | SpeciesGlyph.element_names | `sbml-object-identity` |
| `layout::SpeciesGlyph::expected_tag_name` | method (XmlNamedSubtype) | bound | SpeciesGlyph.expected_tag_name | `subtype-cast` |
| `layout::SpeciesGlyph::fmt` | method (Debug) | not bound | - | `standard` |
| `layout::SpeciesGlyph::from` | method (From) | not bound | - | `standard` |
| `layout::SpeciesGlyph::id` | method | bound | SpeciesGlyph.id | `property` |
| `layout::SpeciesGlyph::indices` | method (SBase) | bound | SpeciesGlyph.indices | `trait-accessor` |
| `layout::SpeciesGlyph::into` | method (Into) | not bound | - | `standard` |
| `layout::SpeciesGlyph::is_element` | method (SbmlObject) | bound | SpeciesGlyph.is_element | `sbml-object-identity` |
| `layout::SpeciesGlyph::matches_element` | method (SbmlObject) | bound | SpeciesGlyph.matches_element | `sbml-object-identity` |
| `layout::SpeciesGlyph::meta_id` | method (SBase) | bound | SpeciesGlyph.meta_id | `trait-accessor` |
| `layout::SpeciesGlyph::meta_id_ref` | method | bound | SpeciesGlyph.meta_id_ref | `property` |
| `layout::SpeciesGlyph::name` | method (SBase) | bound | SpeciesGlyph.name | `trait-accessor` |
| `layout::SpeciesGlyph::new` | method | bound | SpeciesGlyph.new | `constructor` |
| `layout::SpeciesGlyph::new_empty` | method | bound | SpeciesGlyph.new_empty | `constructor` |
| `layout::SpeciesGlyph::notes` | method (SBase) | bound | SpeciesGlyph.notes | `trait-accessor` |
| `layout::SpeciesGlyph::replaced_by` | method (SBase) | bound | SpeciesGlyph.replaced_by | `trait-accessor` |
| `layout::SpeciesGlyph::replaced_elements` | method (SBase) | bound | SpeciesGlyph.replaced_elements | `trait-accessor` |
| `layout::SpeciesGlyph::sbml_root` | method (SBase) | bound | SpeciesGlyph.sbml_root | `sbase` |
| `layout::SpeciesGlyph::sbo_term` | method (SBase) | bound | SpeciesGlyph.sbo_term | `trait-accessor` |
| `layout::SpeciesGlyph::species` | method | bound | SpeciesGlyph.species | `property` |
| `layout::SpeciesGlyph::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `layout::SpeciesGlyph::try_cast_from_super` | method (XmlSubtype) | bound | SpeciesGlyph.try_cast_from_super | `subtype-cast` |
| `layout::SpeciesGlyph::try_from` | method (TryFrom) | not bound | - | `standard` |
| `layout::SpeciesGlyph::try_from_element` | method (SbmlObject) | bound | SpeciesGlyph.try_from_element | `sbml-object-identity` |
| `layout::SpeciesGlyph::try_into` | method (TryInto) | not bound | - | `standard` |
| `layout::SpeciesGlyph::type_id` | method (Any) | not bound | - | `standard` |
| `layout::SpeciesGlyph::uncertainties` | method (SBase) | bound | SpeciesGlyph.uncertainties | `trait-accessor` |
| `layout::SpeciesGlyph::uncertainty` | method (SBase) | bound | SpeciesGlyph.uncertainty | `trait-accessor` |
| `layout::SpeciesGlyph::upcast` | method (XmlSubtype) | bound | SpeciesGlyph.upcast | `subtype-cast` |
| `layout::SpeciesGlyph::xml_element` | method (XmlWrapper) | bound | SpeciesGlyph.element | `xml-wrapper` |
| `layout::SpeciesReferenceGlyph` | struct | bound | SpeciesReferenceGlyph | `wrapper-type` |
| `layout::SpeciesReferenceGlyph::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `layout::SpeciesReferenceGlyph::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | SpeciesReferenceGlyph.ELEMENT_NAME | `sbml-object-identity` |
| `layout::SpeciesReferenceGlyph::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | SpeciesReferenceGlyph.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `layout::SpeciesReferenceGlyph::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `layout::SpeciesReferenceGlyph::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `layout::SpeciesReferenceGlyph::XSI_TYPE` | associatedconstant (SbmlObject) | bound | SpeciesReferenceGlyph.XSI_TYPE | `sbml-object-identity` |
| `layout::SpeciesReferenceGlyph::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `layout::SpeciesReferenceGlyph::annotation` | method (SBase) | bound | SpeciesReferenceGlyph.annotation | `trait-accessor` |
| `layout::SpeciesReferenceGlyph::borrow` | method (Borrow) | not bound | - | `standard` |
| `layout::SpeciesReferenceGlyph::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `layout::SpeciesReferenceGlyph::bounding_box` | method | bound | SpeciesReferenceGlyph.bounding_box; SpeciesReferenceGlyph.create_bounding_box | `child` |
| `layout::SpeciesReferenceGlyph::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::SpeciesReferenceGlyph::cast_from_super` | method (XmlSubtype) | bound | SpeciesReferenceGlyph.cast_from_super | `subtype-cast` |
| `layout::SpeciesReferenceGlyph::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::SpeciesReferenceGlyph::cbo_term` | method (SBase) | bound | SpeciesReferenceGlyph.cbo_term | `trait-accessor` |
| `layout::SpeciesReferenceGlyph::changed_maths` | method (SBase) | bound | SpeciesReferenceGlyph.changed_maths | `trait-accessor` |
| `layout::SpeciesReferenceGlyph::clone` | method (Clone) | not bound | - | `standard` |
| `layout::SpeciesReferenceGlyph::clone_from` | method (Clone) | not bound | - | `standard` |
| `layout::SpeciesReferenceGlyph::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `layout::SpeciesReferenceGlyph::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `layout::SpeciesReferenceGlyph::curve` | method | bound | SpeciesReferenceGlyph.curve; SpeciesReferenceGlyph.create_curve | `child` |
| `layout::SpeciesReferenceGlyph::dimensions` | method (SBase) | bound | SpeciesReferenceGlyph.dimensions | `trait-accessor` |
| `layout::SpeciesReferenceGlyph::element_names` | method (SbmlObject) | bound | SpeciesReferenceGlyph.element_names | `sbml-object-identity` |
| `layout::SpeciesReferenceGlyph::expected_tag_name` | method (XmlNamedSubtype) | bound | SpeciesReferenceGlyph.expected_tag_name | `subtype-cast` |
| `layout::SpeciesReferenceGlyph::fmt` | method (Debug) | not bound | - | `standard` |
| `layout::SpeciesReferenceGlyph::from` | method (From) | not bound | - | `standard` |
| `layout::SpeciesReferenceGlyph::id` | method | bound | SpeciesReferenceGlyph.id | `property` |
| `layout::SpeciesReferenceGlyph::indices` | method (SBase) | bound | SpeciesReferenceGlyph.indices | `trait-accessor` |
| `layout::SpeciesReferenceGlyph::into` | method (Into) | not bound | - | `standard` |
| `layout::SpeciesReferenceGlyph::is_element` | method (SbmlObject) | bound | SpeciesReferenceGlyph.is_element | `sbml-object-identity` |
| `layout::SpeciesReferenceGlyph::matches_element` | method (SbmlObject) | bound | SpeciesReferenceGlyph.matches_element | `sbml-object-identity` |
| `layout::SpeciesReferenceGlyph::meta_id` | method (SBase) | bound | SpeciesReferenceGlyph.meta_id | `trait-accessor` |
| `layout::SpeciesReferenceGlyph::meta_id_ref` | method | bound | SpeciesReferenceGlyph.meta_id_ref | `property` |
| `layout::SpeciesReferenceGlyph::name` | method (SBase) | bound | SpeciesReferenceGlyph.name | `trait-accessor` |
| `layout::SpeciesReferenceGlyph::new` | method | bound | SpeciesReferenceGlyph.new | `constructor` |
| `layout::SpeciesReferenceGlyph::new_empty` | method | bound | SpeciesReferenceGlyph.new_empty | `constructor` |
| `layout::SpeciesReferenceGlyph::notes` | method (SBase) | bound | SpeciesReferenceGlyph.notes | `trait-accessor` |
| `layout::SpeciesReferenceGlyph::replaced_by` | method (SBase) | bound | SpeciesReferenceGlyph.replaced_by | `trait-accessor` |
| `layout::SpeciesReferenceGlyph::replaced_elements` | method (SBase) | bound | SpeciesReferenceGlyph.replaced_elements | `trait-accessor` |
| `layout::SpeciesReferenceGlyph::role` | method | bound | SpeciesReferenceGlyph.role | `property` |
| `layout::SpeciesReferenceGlyph::sbml_root` | method (SBase) | bound | SpeciesReferenceGlyph.sbml_root | `sbase` |
| `layout::SpeciesReferenceGlyph::sbo_term` | method (SBase) | bound | SpeciesReferenceGlyph.sbo_term | `trait-accessor` |
| `layout::SpeciesReferenceGlyph::species_glyph` | method | bound | SpeciesReferenceGlyph.species_glyph | `property` |
| `layout::SpeciesReferenceGlyph::species_reference` | method | bound | SpeciesReferenceGlyph.species_reference | `property` |
| `layout::SpeciesReferenceGlyph::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `layout::SpeciesReferenceGlyph::try_cast_from_super` | method (XmlSubtype) | bound | SpeciesReferenceGlyph.try_cast_from_super | `subtype-cast` |
| `layout::SpeciesReferenceGlyph::try_from` | method (TryFrom) | not bound | - | `standard` |
| `layout::SpeciesReferenceGlyph::try_from_element` | method (SbmlObject) | bound | SpeciesReferenceGlyph.try_from_element | `sbml-object-identity` |
| `layout::SpeciesReferenceGlyph::try_into` | method (TryInto) | not bound | - | `standard` |
| `layout::SpeciesReferenceGlyph::type_id` | method (Any) | not bound | - | `standard` |
| `layout::SpeciesReferenceGlyph::uncertainties` | method (SBase) | bound | SpeciesReferenceGlyph.uncertainties | `trait-accessor` |
| `layout::SpeciesReferenceGlyph::uncertainty` | method (SBase) | bound | SpeciesReferenceGlyph.uncertainty | `trait-accessor` |
| `layout::SpeciesReferenceGlyph::upcast` | method (XmlSubtype) | bound | SpeciesReferenceGlyph.upcast | `subtype-cast` |
| `layout::SpeciesReferenceGlyph::xml_element` | method (XmlWrapper) | bound | SpeciesReferenceGlyph.element | `xml-wrapper` |
| `layout::TextGlyph` | struct | bound | TextGlyph | `wrapper-type` |
| `layout::TextGlyph::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `layout::TextGlyph::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | TextGlyph.ELEMENT_NAME | `sbml-object-identity` |
| `layout::TextGlyph::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | TextGlyph.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `layout::TextGlyph::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `layout::TextGlyph::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `layout::TextGlyph::XSI_TYPE` | associatedconstant (SbmlObject) | bound | TextGlyph.XSI_TYPE | `sbml-object-identity` |
| `layout::TextGlyph::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `layout::TextGlyph::annotation` | method (SBase) | bound | TextGlyph.annotation | `trait-accessor` |
| `layout::TextGlyph::borrow` | method (Borrow) | not bound | - | `standard` |
| `layout::TextGlyph::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `layout::TextGlyph::bounding_box` | method | bound | TextGlyph.bounding_box; TextGlyph.create_bounding_box | `child` |
| `layout::TextGlyph::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::TextGlyph::cast_from_super` | method (XmlSubtype) | bound | TextGlyph.cast_from_super | `subtype-cast` |
| `layout::TextGlyph::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `layout::TextGlyph::cbo_term` | method (SBase) | bound | TextGlyph.cbo_term | `trait-accessor` |
| `layout::TextGlyph::changed_maths` | method (SBase) | bound | TextGlyph.changed_maths | `trait-accessor` |
| `layout::TextGlyph::clone` | method (Clone) | not bound | - | `standard` |
| `layout::TextGlyph::clone_from` | method (Clone) | not bound | - | `standard` |
| `layout::TextGlyph::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `layout::TextGlyph::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `layout::TextGlyph::dimensions` | method (SBase) | bound | TextGlyph.dimensions | `trait-accessor` |
| `layout::TextGlyph::element_names` | method (SbmlObject) | bound | TextGlyph.element_names | `sbml-object-identity` |
| `layout::TextGlyph::expected_tag_name` | method (XmlNamedSubtype) | bound | TextGlyph.expected_tag_name | `subtype-cast` |
| `layout::TextGlyph::fmt` | method (Debug) | not bound | - | `standard` |
| `layout::TextGlyph::from` | method (From) | not bound | - | `standard` |
| `layout::TextGlyph::graphical_object` | method | bound | TextGlyph.graphical_object | `property` |
| `layout::TextGlyph::id` | method | bound | TextGlyph.id | `property` |
| `layout::TextGlyph::indices` | method (SBase) | bound | TextGlyph.indices | `trait-accessor` |
| `layout::TextGlyph::into` | method (Into) | not bound | - | `standard` |
| `layout::TextGlyph::is_element` | method (SbmlObject) | bound | TextGlyph.is_element | `sbml-object-identity` |
| `layout::TextGlyph::matches_element` | method (SbmlObject) | bound | TextGlyph.matches_element | `sbml-object-identity` |
| `layout::TextGlyph::meta_id` | method (SBase) | bound | TextGlyph.meta_id | `trait-accessor` |
| `layout::TextGlyph::meta_id_ref` | method | bound | TextGlyph.meta_id_ref | `property` |
| `layout::TextGlyph::name` | method (SBase) | bound | TextGlyph.name | `trait-accessor` |
| `layout::TextGlyph::new` | method | bound | TextGlyph.new | `constructor` |
| `layout::TextGlyph::new_empty` | method | bound | TextGlyph.new_empty | `constructor` |
| `layout::TextGlyph::notes` | method (SBase) | bound | TextGlyph.notes | `trait-accessor` |
| `layout::TextGlyph::origin_of_text` | method | bound | TextGlyph.origin_of_text | `property` |
| `layout::TextGlyph::replaced_by` | method (SBase) | bound | TextGlyph.replaced_by | `trait-accessor` |
| `layout::TextGlyph::replaced_elements` | method (SBase) | bound | TextGlyph.replaced_elements | `trait-accessor` |
| `layout::TextGlyph::sbml_root` | method (SBase) | bound | TextGlyph.sbml_root | `sbase` |
| `layout::TextGlyph::sbo_term` | method (SBase) | bound | TextGlyph.sbo_term | `trait-accessor` |
| `layout::TextGlyph::text` | method | bound | TextGlyph.text | `property` |
| `layout::TextGlyph::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `layout::TextGlyph::try_cast_from_super` | method (XmlSubtype) | bound | TextGlyph.try_cast_from_super | `subtype-cast` |
| `layout::TextGlyph::try_from` | method (TryFrom) | not bound | - | `standard` |
| `layout::TextGlyph::try_from_element` | method (SbmlObject) | bound | TextGlyph.try_from_element | `sbml-object-identity` |
| `layout::TextGlyph::try_into` | method (TryInto) | not bound | - | `standard` |
| `layout::TextGlyph::type_id` | method (Any) | not bound | - | `standard` |
| `layout::TextGlyph::uncertainties` | method (SBase) | bound | TextGlyph.uncertainties | `trait-accessor` |
| `layout::TextGlyph::uncertainty` | method (SBase) | bound | TextGlyph.uncertainty | `trait-accessor` |
| `layout::TextGlyph::upcast` | method (XmlSubtype) | bound | TextGlyph.upcast | `subtype-cast` |
| `layout::TextGlyph::xml_element` | method (XmlWrapper) | bound | TextGlyph.element | `xml-wrapper` |
| `layout::XsiType` | enum | bound | XsiType | `value-enum` |
| `layout::XsiType::CubicBezier` | variant | bound | XsiType.CUBIC_BEZIER | `enum-variant` |
| `layout::XsiType::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `layout::XsiType::LineSegment` | variant | bound | XsiType.LINE_SEGMENT | `enum-variant` |
| `layout::XsiType::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `layout::XsiType::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `layout::XsiType::borrow` | method (Borrow) | not bound | - | `standard` |
| `layout::XsiType::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `layout::XsiType::clone` | method (Clone) | not bound | - | `standard` |
| `layout::XsiType::clone_from` | method (Clone) | not bound | - | `standard` |
| `layout::XsiType::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `layout::XsiType::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `layout::XsiType::eq` | method (PartialEq) | not bound | - | `standard` |
| `layout::XsiType::fmt` | method (Debug) | not bound | - | `standard` |
| `layout::XsiType::from` | method (From) | not bound | - | `standard` |
| `layout::XsiType::into` | method (Into) | not bound | - | `standard` |
| `layout::XsiType::ne` | method (PartialEq) | not bound | - | `standard` |
| `layout::XsiType::set` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `layout::XsiType::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `layout::XsiType::to_string` | method (ToString) | not bound | - | `standard` |
| `layout::XsiType::trims_whitespace` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `layout::XsiType::try_from` | method (TryFrom) | not bound | - | `standard` |
| `layout::XsiType::try_get` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `layout::XsiType::try_into` | method (TryInto) | not bound | - | `standard` |
| `layout::XsiType::type_id` | method (Any) | not bound | - | `standard` |
| `math::Annotation` | struct | bound | Annotation | `wrapper-type` |
| `math::Annotation::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `math::Annotation::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Annotation.ELEMENT_NAME | `sbml-object-identity` |
| `math::Annotation::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Annotation.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `math::Annotation::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::Annotation::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::Annotation::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Annotation.XSI_TYPE | `sbml-object-identity` |
| `math::Annotation::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::Annotation::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::Annotation::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::Annotation::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Annotation::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Annotation::clone` | method (Clone) | not bound | - | `standard` |
| `math::Annotation::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::Annotation::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::Annotation::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::Annotation::element_names` | method (SbmlObject) | bound | Annotation.element_names | `sbml-object-identity` |
| `math::Annotation::encoding` | method | bound | Annotation.encoding | `property` |
| `math::Annotation::fmt` | method (Debug) | not bound | - | `standard` |
| `math::Annotation::from` | method (From) | not bound | - | `standard` |
| `math::Annotation::into` | method (Into) | not bound | - | `standard` |
| `math::Annotation::is_element` | method (SbmlObject) | bound | Annotation.is_element | `sbml-object-identity` |
| `math::Annotation::matches_element` | method (SbmlObject) | bound | Annotation.matches_element | `sbml-object-identity` |
| `math::Annotation::new_empty` | method | bound | Annotation.new_empty | `constructor` |
| `math::Annotation::payload` | method | bound | Annotation.payload | `wrapper-accessor` |
| `math::Annotation::set_payload` | method | bound | Annotation.set_payload | `wrapper-accessor` |
| `math::Annotation::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::Annotation::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::Annotation::try_from_element` | method (SbmlObject) | bound | Annotation.try_from_element | `sbml-object-identity` |
| `math::Annotation::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::Annotation::type_id` | method (Any) | not bound | - | `standard` |
| `math::Annotation::xml_element` | method (XmlWrapper) | bound | Annotation.element | `xml-wrapper` |
| `math::AnnotationXml` | struct | bound | AnnotationXml | `wrapper-type` |
| `math::AnnotationXml::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `math::AnnotationXml::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | AnnotationXml.ELEMENT_NAME | `sbml-object-identity` |
| `math::AnnotationXml::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | AnnotationXml.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `math::AnnotationXml::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::AnnotationXml::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::AnnotationXml::XSI_TYPE` | associatedconstant (SbmlObject) | bound | AnnotationXml.XSI_TYPE | `sbml-object-identity` |
| `math::AnnotationXml::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::AnnotationXml::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::AnnotationXml::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::AnnotationXml::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::AnnotationXml::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::AnnotationXml::clone` | method (Clone) | not bound | - | `standard` |
| `math::AnnotationXml::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::AnnotationXml::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::AnnotationXml::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::AnnotationXml::element_names` | method (SbmlObject) | bound | AnnotationXml.element_names | `sbml-object-identity` |
| `math::AnnotationXml::encoding` | method | bound | AnnotationXml.encoding | `property` |
| `math::AnnotationXml::fmt` | method (Debug) | not bound | - | `standard` |
| `math::AnnotationXml::from` | method (From) | not bound | - | `standard` |
| `math::AnnotationXml::into` | method (Into) | not bound | - | `standard` |
| `math::AnnotationXml::is_element` | method (SbmlObject) | bound | AnnotationXml.is_element | `sbml-object-identity` |
| `math::AnnotationXml::matches_element` | method (SbmlObject) | bound | AnnotationXml.matches_element | `sbml-object-identity` |
| `math::AnnotationXml::new_empty` | method | bound | AnnotationXml.new_empty | `constructor` |
| `math::AnnotationXml::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::AnnotationXml::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::AnnotationXml::try_from_element` | method (SbmlObject) | bound | AnnotationXml.try_from_element | `sbml-object-identity` |
| `math::AnnotationXml::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::AnnotationXml::type_id` | method (Any) | not bound | - | `standard` |
| `math::AnnotationXml::xml_element` | method (XmlWrapper) | bound | AnnotationXml.element | `xml-wrapper` |
| `math::Apply` | struct | bound | Apply | `wrapper-type` |
| `math::Apply::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `math::Apply::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Apply.ELEMENT_NAME | `sbml-object-identity` |
| `math::Apply::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Apply.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `math::Apply::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::Apply::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::Apply::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Apply.XSI_TYPE | `sbml-object-identity` |
| `math::Apply::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::Apply::argument_count` | method | bound | Apply.argument_count | `wrapper-accessor` |
| `math::Apply::arguments` | method | bound | Apply.arguments | `wrapper-accessor` |
| `math::Apply::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::Apply::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::Apply::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Apply::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Apply::clone` | method (Clone) | not bound | - | `standard` |
| `math::Apply::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::Apply::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::Apply::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::Apply::element_names` | method (SbmlObject) | bound | Apply.element_names | `sbml-object-identity` |
| `math::Apply::fmt` | method (Debug) | not bound | - | `standard` |
| `math::Apply::from` | method (From) | not bound | - | `standard` |
| `math::Apply::into` | method (Into) | not bound | - | `standard` |
| `math::Apply::is_element` | method (SbmlObject) | bound | Apply.is_element | `sbml-object-identity` |
| `math::Apply::matches_element` | method (SbmlObject) | bound | Apply.matches_element | `sbml-object-identity` |
| `math::Apply::new_empty` | method | bound | Apply.new_empty | `constructor` |
| `math::Apply::operator` | method | bound | Apply.operator | `math-accessor` |
| `math::Apply::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::Apply::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::Apply::try_from_element` | method (SbmlObject) | bound | Apply.try_from_element | `sbml-object-identity` |
| `math::Apply::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::Apply::type_id` | method (Any) | not bound | - | `standard` |
| `math::Apply::xml_element` | method (XmlWrapper) | bound | Apply.element | `xml-wrapper` |
| `math::BVar` | struct | bound | BVar | `wrapper-type` |
| `math::BVar::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `math::BVar::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | BVar.ELEMENT_NAME | `sbml-object-identity` |
| `math::BVar::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | BVar.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `math::BVar::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::BVar::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::BVar::XSI_TYPE` | associatedconstant (SbmlObject) | bound | BVar.XSI_TYPE | `sbml-object-identity` |
| `math::BVar::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::BVar::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::BVar::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::BVar::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::BVar::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::BVar::clone` | method (Clone) | not bound | - | `standard` |
| `math::BVar::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::BVar::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::BVar::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::BVar::element_names` | method (SbmlObject) | bound | BVar.element_names | `sbml-object-identity` |
| `math::BVar::fmt` | method (Debug) | not bound | - | `standard` |
| `math::BVar::from` | method (From) | not bound | - | `standard` |
| `math::BVar::into` | method (Into) | not bound | - | `standard` |
| `math::BVar::is_element` | method (SbmlObject) | bound | BVar.is_element | `sbml-object-identity` |
| `math::BVar::matches_element` | method (SbmlObject) | bound | BVar.matches_element | `sbml-object-identity` |
| `math::BVar::new_empty` | method | bound | BVar.new_empty | `constructor` |
| `math::BVar::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::BVar::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::BVar::try_from_element` | method (SbmlObject) | bound | BVar.try_from_element | `sbml-object-identity` |
| `math::BVar::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::BVar::type_id` | method (Any) | not bound | - | `standard` |
| `math::BVar::variable` | method | bound | BVar.variable | `wrapper-accessor` |
| `math::BVar::xml_element` | method (XmlWrapper) | bound | BVar.element | `xml-wrapper` |
| `math::Ci` | struct | bound | Ci | `wrapper-type` |
| `math::Ci::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `math::Ci::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Ci.ELEMENT_NAME | `sbml-object-identity` |
| `math::Ci::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Ci.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `math::Ci::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::Ci::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::Ci::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Ci.XSI_TYPE | `sbml-object-identity` |
| `math::Ci::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::Ci::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::Ci::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::Ci::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Ci::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Ci::clone` | method (Clone) | not bound | - | `standard` |
| `math::Ci::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::Ci::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::Ci::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::Ci::definition_url` | method | bound | Ci.definition_url | `property` |
| `math::Ci::element_names` | method (SbmlObject) | bound | Ci.element_names | `sbml-object-identity` |
| `math::Ci::fmt` | method (Debug) | not bound | - | `standard` |
| `math::Ci::from` | method (From) | not bound | - | `standard` |
| `math::Ci::into` | method (Into) | not bound | - | `standard` |
| `math::Ci::is_element` | method (SbmlObject) | bound | Ci.is_element | `sbml-object-identity` |
| `math::Ci::matches_element` | method (SbmlObject) | bound | Ci.matches_element | `sbml-object-identity` |
| `math::Ci::new_empty` | method | bound | Ci.new_empty | `constructor` |
| `math::Ci::representation_type` | method | bound | Ci.representation_type | `property` |
| `math::Ci::set_symbol` | method | bound | Ci.set_symbol | `wrapper-accessor` |
| `math::Ci::species_reference` | method | bound | Ci.species_reference | `property` |
| `math::Ci::symbol` | method | bound | Ci.symbol | `wrapper-accessor` |
| `math::Ci::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::Ci::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::Ci::try_from_element` | method (SbmlObject) | bound | Ci.try_from_element | `sbml-object-identity` |
| `math::Ci::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::Ci::type_id` | method (Any) | not bound | - | `standard` |
| `math::Ci::units` | method | bound | Ci.units | `wrapper-accessor` |
| `math::Ci::xml_element` | method (XmlWrapper) | bound | Ci.element | `xml-wrapper` |
| `math::Cn` | struct | bound | Cn | `wrapper-type` |
| `math::Cn::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `math::Cn::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Cn.ELEMENT_NAME | `sbml-object-identity` |
| `math::Cn::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Cn.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `math::Cn::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::Cn::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::Cn::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Cn.XSI_TYPE | `sbml-object-identity` |
| `math::Cn::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::Cn::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::Cn::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::Cn::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Cn::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Cn::clone` | method (Clone) | not bound | - | `standard` |
| `math::Cn::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::Cn::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::Cn::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::Cn::element_names` | method (SbmlObject) | bound | Cn.element_names | `sbml-object-identity` |
| `math::Cn::fmt` | method (Debug) | not bound | - | `standard` |
| `math::Cn::from` | method (From) | not bound | - | `standard` |
| `math::Cn::into` | method (Into) | not bound | - | `standard` |
| `math::Cn::is_element` | method (SbmlObject) | bound | Cn.is_element | `sbml-object-identity` |
| `math::Cn::matches_element` | method (SbmlObject) | bound | Cn.matches_element | `sbml-object-identity` |
| `math::Cn::new_empty` | method | bound | Cn.new_empty | `constructor` |
| `math::Cn::number_type` | method | bound | Cn.number_type | `wrapper-accessor` |
| `math::Cn::payload` | method | bound | Cn.payload | `wrapper-accessor` |
| `math::Cn::set_payload` | method | bound | Cn.set_payload | `wrapper-accessor` |
| `math::Cn::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::Cn::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::Cn::try_from_element` | method (SbmlObject) | bound | Cn.try_from_element | `sbml-object-identity` |
| `math::Cn::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::Cn::type_` | method | bound | Cn.type_ | `property` |
| `math::Cn::type_id` | method (Any) | not bound | - | `standard` |
| `math::Cn::units` | method | bound | Cn.units | `math-accessor` |
| `math::Cn::xml_element` | method (XmlWrapper) | bound | Cn.element | `xml-wrapper` |
| `math::CnType` | enum | bound | CnType | `value-enum` |
| `math::CnType::ALL` | associatedconstant | bound | CnType.ALL | `bound-type-member` |
| `math::CnType::ENotation` | variant | bound | CnType.E_NOTATION | `enum-variant` |
| `math::CnType::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::CnType::Integer` | variant | bound | CnType.INTEGER | `enum-variant` |
| `math::CnType::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::CnType::Rational` | variant | bound | CnType.RATIONAL | `enum-variant` |
| `math::CnType::Real` | variant | bound | CnType.REAL | `enum-variant` |
| `math::CnType::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::CnType::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::CnType::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::CnType::clone` | method (Clone) | not bound | - | `standard` |
| `math::CnType::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::CnType::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::CnType::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::CnType::default` | method (Default) | not bound | - | `standard` |
| `math::CnType::eq` | method (PartialEq) | not bound | - | `standard` |
| `math::CnType::fmt` | method (Debug) | not bound | - | `standard` |
| `math::CnType::from` | method (From) | not bound | - | `standard` |
| `math::CnType::from_name` | method | bound | CnType.from_name | `bound-type-member` |
| `math::CnType::hash` | method (Hash) | not bound | - | `standard` |
| `math::CnType::hash_slice` | method (Hash) | not bound | - | `standard` |
| `math::CnType::into` | method (Into) | not bound | - | `standard` |
| `math::CnType::name` | method | bound | CnType.name | `bound-type-member` |
| `math::CnType::ne` | method (PartialEq) | not bound | - | `standard` |
| `math::CnType::set` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `math::CnType::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::CnType::to_string` | method (ToString) | not bound | - | `standard` |
| `math::CnType::trims_whitespace` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `math::CnType::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::CnType::try_get` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `math::CnType::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::CnType::type_id` | method (Any) | not bound | - | `standard` |
| `math::Csymbol` | struct | bound | Csymbol | `wrapper-type` |
| `math::Csymbol::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `math::Csymbol::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Csymbol.ELEMENT_NAME | `sbml-object-identity` |
| `math::Csymbol::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Csymbol.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `math::Csymbol::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::Csymbol::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::Csymbol::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Csymbol.XSI_TYPE | `sbml-object-identity` |
| `math::Csymbol::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::Csymbol::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::Csymbol::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::Csymbol::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Csymbol::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Csymbol::clone` | method (Clone) | not bound | - | `standard` |
| `math::Csymbol::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::Csymbol::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::Csymbol::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::Csymbol::definition_url` | method | bound | Csymbol.definition_url | `property` |
| `math::Csymbol::element_names` | method (SbmlObject) | bound | Csymbol.element_names | `sbml-object-identity` |
| `math::Csymbol::encoding` | method | bound | Csymbol.encoding | `property` |
| `math::Csymbol::fmt` | method (Debug) | not bound | - | `standard` |
| `math::Csymbol::from` | method (From) | not bound | - | `standard` |
| `math::Csymbol::into` | method (Into) | not bound | - | `standard` |
| `math::Csymbol::is_element` | method (SbmlObject) | bound | Csymbol.is_element | `sbml-object-identity` |
| `math::Csymbol::matches_element` | method (SbmlObject) | bound | Csymbol.matches_element | `sbml-object-identity` |
| `math::Csymbol::new_empty` | method | bound | Csymbol.new_empty | `constructor` |
| `math::Csymbol::set_symbol` | method | bound | Csymbol.set_symbol | `wrapper-accessor` |
| `math::Csymbol::symbol` | method | bound | Csymbol.symbol | `wrapper-accessor` |
| `math::Csymbol::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::Csymbol::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::Csymbol::try_from_element` | method (SbmlObject) | bound | Csymbol.try_from_element | `sbml-object-identity` |
| `math::Csymbol::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::Csymbol::type_id` | method (Any) | not bound | - | `standard` |
| `math::Csymbol::xml_element` | method (XmlWrapper) | bound | Csymbol.element | `xml-wrapper` |
| `math::Degree` | struct | bound | Degree | `wrapper-type` |
| `math::Degree::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `math::Degree::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Degree.ELEMENT_NAME | `sbml-object-identity` |
| `math::Degree::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Degree.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `math::Degree::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::Degree::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::Degree::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Degree.XSI_TYPE | `sbml-object-identity` |
| `math::Degree::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::Degree::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::Degree::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::Degree::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Degree::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Degree::clone` | method (Clone) | not bound | - | `standard` |
| `math::Degree::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::Degree::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::Degree::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::Degree::element_names` | method (SbmlObject) | bound | Degree.element_names | `sbml-object-identity` |
| `math::Degree::fmt` | method (Debug) | not bound | - | `standard` |
| `math::Degree::from` | method (From) | not bound | - | `standard` |
| `math::Degree::into` | method (Into) | not bound | - | `standard` |
| `math::Degree::is_element` | method (SbmlObject) | bound | Degree.is_element | `sbml-object-identity` |
| `math::Degree::matches_element` | method (SbmlObject) | bound | Degree.matches_element | `sbml-object-identity` |
| `math::Degree::new_empty` | method | bound | Degree.new_empty | `constructor` |
| `math::Degree::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::Degree::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::Degree::try_from_element` | method (SbmlObject) | bound | Degree.try_from_element | `sbml-object-identity` |
| `math::Degree::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::Degree::type_id` | method (Any) | not bound | - | `standard` |
| `math::Degree::value` | method | bound | Degree.value | `math-accessor` |
| `math::Degree::xml_element` | method (XmlWrapper) | bound | Degree.element | `xml-wrapper` |
| `math::Lambda` | struct | bound | Lambda | `wrapper-type` |
| `math::Lambda::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `math::Lambda::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Lambda.ELEMENT_NAME | `sbml-object-identity` |
| `math::Lambda::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Lambda.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `math::Lambda::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::Lambda::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::Lambda::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Lambda.XSI_TYPE | `sbml-object-identity` |
| `math::Lambda::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::Lambda::body` | method | bound | Lambda.body | `math-accessor` |
| `math::Lambda::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::Lambda::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::Lambda::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Lambda::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Lambda::clone` | method (Clone) | not bound | - | `standard` |
| `math::Lambda::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::Lambda::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::Lambda::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::Lambda::element_names` | method (SbmlObject) | bound | Lambda.element_names | `sbml-object-identity` |
| `math::Lambda::fmt` | method (Debug) | not bound | - | `standard` |
| `math::Lambda::from` | method (From) | not bound | - | `standard` |
| `math::Lambda::into` | method (Into) | not bound | - | `standard` |
| `math::Lambda::is_element` | method (SbmlObject) | bound | Lambda.is_element | `sbml-object-identity` |
| `math::Lambda::matches_element` | method (SbmlObject) | bound | Lambda.matches_element | `sbml-object-identity` |
| `math::Lambda::new_empty` | method | bound | Lambda.new_empty | `constructor` |
| `math::Lambda::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::Lambda::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::Lambda::try_from_element` | method (SbmlObject) | bound | Lambda.try_from_element | `sbml-object-identity` |
| `math::Lambda::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::Lambda::type_id` | method (Any) | not bound | - | `standard` |
| `math::Lambda::variables` | method | bound | Lambda.variables | `wrapper-accessor` |
| `math::Lambda::xml_element` | method (XmlWrapper) | bound | Lambda.element | `xml-wrapper` |
| `math::Logbase` | struct | bound | Logbase | `wrapper-type` |
| `math::Logbase::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `math::Logbase::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Logbase.ELEMENT_NAME | `sbml-object-identity` |
| `math::Logbase::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Logbase.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `math::Logbase::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::Logbase::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::Logbase::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Logbase.XSI_TYPE | `sbml-object-identity` |
| `math::Logbase::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::Logbase::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::Logbase::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::Logbase::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Logbase::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Logbase::clone` | method (Clone) | not bound | - | `standard` |
| `math::Logbase::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::Logbase::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::Logbase::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::Logbase::element_names` | method (SbmlObject) | bound | Logbase.element_names | `sbml-object-identity` |
| `math::Logbase::fmt` | method (Debug) | not bound | - | `standard` |
| `math::Logbase::from` | method (From) | not bound | - | `standard` |
| `math::Logbase::into` | method (Into) | not bound | - | `standard` |
| `math::Logbase::is_element` | method (SbmlObject) | bound | Logbase.is_element | `sbml-object-identity` |
| `math::Logbase::matches_element` | method (SbmlObject) | bound | Logbase.matches_element | `sbml-object-identity` |
| `math::Logbase::new_empty` | method | bound | Logbase.new_empty | `constructor` |
| `math::Logbase::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::Logbase::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::Logbase::try_from_element` | method (SbmlObject) | bound | Logbase.try_from_element | `sbml-object-identity` |
| `math::Logbase::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::Logbase::type_id` | method (Any) | not bound | - | `standard` |
| `math::Logbase::value` | method | bound | Logbase.value | `math-accessor` |
| `math::Logbase::xml_element` | method (XmlWrapper) | bound | Logbase.element | `xml-wrapper` |
| `math::Math` | struct | bound | Math | `wrapper-type` |
| `math::Math::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `math::Math::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Math.ELEMENT_NAME | `sbml-object-identity` |
| `math::Math::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Math.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `math::Math::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::Math::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::Math::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Math.XSI_TYPE | `sbml-object-identity` |
| `math::Math::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::Math::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::Math::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::Math::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Math::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Math::clear` | method | bound | Math.clear | `wrapper-accessor` |
| `math::Math::clone` | method (Clone) | not bound | - | `standard` |
| `math::Math::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::Math::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::Math::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::Math::default` | method (XmlDefault) | not bound | - | `exception` |
| `math::Math::element_names` | method (SbmlObject) | bound | Math.element_names | `sbml-object-identity` |
| `math::Math::expression` | method | bound | Math.expression | `math-accessor` |
| `math::Math::fmt` | method (Debug) | not bound | - | `standard` |
| `math::Math::from` | method (From) | not bound | - | `standard` |
| `math::Math::into` | method (Into) | not bound | - | `standard` |
| `math::Math::is_element` | method (SbmlObject) | bound | Math.is_element | `sbml-object-identity` |
| `math::Math::matches_element` | method (SbmlObject) | bound | Math.matches_element | `sbml-object-identity` |
| `math::Math::new` | method | bound | Math.new | `constructor` |
| `math::Math::new_empty` | method | bound | Math.new_empty | `constructor` |
| `math::Math::node` | method | bound | Math.node | `math-accessor` |
| `math::Math::nodes` | method | bound | Math.nodes | `wrapper-accessor` |
| `math::Math::push` | method | bound | Math.push | `wrapper-accessor` |
| `math::Math::set_expression` | method | bound | Math.set_expression | `wrapper-accessor` |
| `math::Math::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::Math::to_string` | method (ToString) | not bound | - | `standard` |
| `math::Math::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::Math::try_from_element` | method (SbmlObject) | bound | Math.try_from_element | `sbml-object-identity` |
| `math::Math::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::Math::type_id` | method (Any) | not bound | - | `standard` |
| `math::Math::xml_element` | method (XmlWrapper) | bound | Math.element | `xml-wrapper` |
| `math::MathArity` | enum | bound | MathArity | `value-enum` |
| `math::MathArity::Binary` | variant | bound | MathArity.BINARY | `enum-variant` |
| `math::MathArity::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::MathArity::Nary` | variant | bound | MathArity.NARY | `enum-variant` |
| `math::MathArity::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::MathArity::Unary` | variant | bound | MathArity.UNARY | `enum-variant` |
| `math::MathArity::UnaryOrBinary` | variant | bound | MathArity.UNARY_OR_BINARY | `enum-variant` |
| `math::MathArity::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::MathArity::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::MathArity::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::MathArity::clone` | method (Clone) | not bound | - | `standard` |
| `math::MathArity::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::MathArity::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::MathArity::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::MathArity::eq` | method (PartialEq) | not bound | - | `standard` |
| `math::MathArity::fmt` | method (Debug) | not bound | - | `standard` |
| `math::MathArity::from` | method (From) | not bound | - | `standard` |
| `math::MathArity::hash` | method (Hash) | not bound | - | `standard` |
| `math::MathArity::hash_slice` | method (Hash) | not bound | - | `standard` |
| `math::MathArity::into` | method (Into) | not bound | - | `standard` |
| `math::MathArity::ne` | method (PartialEq) | not bound | - | `standard` |
| `math::MathArity::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::MathArity::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::MathArity::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::MathArity::type_id` | method (Any) | not bound | - | `standard` |
| `math::MathConstant` | enum | bound | MathConstant | `value-enum` |
| `math::MathConstant::ALL` | associatedconstant | bound | MathConstant.ALL | `bound-type-member` |
| `math::MathConstant::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::MathConstant::ExponentialE` | variant | bound | MathConstant.EXPONENTIAL_E | `enum-variant` |
| `math::MathConstant::False` | variant | bound | MathConstant.FALSE | `enum-variant` |
| `math::MathConstant::Infinity` | variant | bound | MathConstant.INFINITY | `enum-variant` |
| `math::MathConstant::NotANumber` | variant | bound | MathConstant.NOT_A_NUMBER | `enum-variant` |
| `math::MathConstant::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::MathConstant::Pi` | variant | bound | MathConstant.PI | `enum-variant` |
| `math::MathConstant::True` | variant | bound | MathConstant.TRUE | `enum-variant` |
| `math::MathConstant::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::MathConstant::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::MathConstant::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::MathConstant::clone` | method (Clone) | not bound | - | `standard` |
| `math::MathConstant::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::MathConstant::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::MathConstant::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::MathConstant::eq` | method (PartialEq) | not bound | - | `standard` |
| `math::MathConstant::fmt` | method (Debug) | not bound | - | `standard` |
| `math::MathConstant::from` | method (From) | not bound | - | `standard` |
| `math::MathConstant::from_name` | method | bound | MathConstant.from_name | `bound-type-member` |
| `math::MathConstant::hash` | method (Hash) | not bound | - | `standard` |
| `math::MathConstant::hash_slice` | method (Hash) | not bound | - | `standard` |
| `math::MathConstant::into` | method (Into) | not bound | - | `standard` |
| `math::MathConstant::name` | method | bound | MathConstant.name | `bound-type-member` |
| `math::MathConstant::ne` | method (PartialEq) | not bound | - | `standard` |
| `math::MathConstant::node` | method | bound | MathConstant.node | `math-accessor` |
| `math::MathConstant::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::MathConstant::to_string` | method (ToString) | not bound | - | `standard` |
| `math::MathConstant::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::MathConstant::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::MathConstant::type_id` | method (Any) | not bound | - | `standard` |
| `math::MathNode` | enum | bound | MathNode | `math-node-type` |
| `math::MathNode::Annotation` | variant | bound | MathNode.ANNOTATION | `enum-variant` |
| `math::MathNode::AnnotationXml` | variant | bound | MathNode.ANNOTATION_XML | `enum-variant` |
| `math::MathNode::Apply` | variant | bound | MathNode.APPLY | `enum-variant` |
| `math::MathNode::BVar` | variant | bound | MathNode.B_VAR | `enum-variant` |
| `math::MathNode::Ci` | variant | bound | MathNode.CI | `enum-variant` |
| `math::MathNode::Cn` | variant | bound | MathNode.CN | `enum-variant` |
| `math::MathNode::Constant` | variant | bound | MathNode.CONSTANT | `enum-variant` |
| `math::MathNode::Csymbol` | variant | bound | MathNode.CSYMBOL | `enum-variant` |
| `math::MathNode::Degree` | variant | bound | MathNode.DEGREE | `enum-variant` |
| `math::MathNode::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::MathNode::Lambda` | variant | bound | MathNode.LAMBDA | `enum-variant` |
| `math::MathNode::Logbase` | variant | bound | MathNode.LOGBASE | `enum-variant` |
| `math::MathNode::Math` | variant | bound | MathNode.MATH | `enum-variant` |
| `math::MathNode::Operator` | variant | bound | MathNode.OPERATOR | `enum-variant` |
| `math::MathNode::Otherwise` | variant | bound | MathNode.OTHERWISE | `enum-variant` |
| `math::MathNode::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::MathNode::Piece` | variant | bound | MathNode.PIECE | `enum-variant` |
| `math::MathNode::Piecewise` | variant | bound | MathNode.PIECEWISE | `enum-variant` |
| `math::MathNode::Semantics` | variant | bound | MathNode.SEMANTICS | `enum-variant` |
| `math::MathNode::Sep` | variant | bound | MathNode.SEP | `enum-variant` |
| `math::MathNode::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::MathNode::annotation` | method | bound | MathNode.annotation | `math-accessor` |
| `math::MathNode::annotation_xml` | method | bound | MathNode.annotation_xml | `math-accessor` |
| `math::MathNode::apply` | method | bound | MathNode.apply | `math-accessor` |
| `math::MathNode::apply_with` | method | not bound | - | `exception` |
| `math::MathNode::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::MathNode::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::MathNode::bvar` | method | bound | MathNode.bvar | `math-accessor` |
| `math::MathNode::children` | method | bound | MathNode.children | `bound-type-member` |
| `math::MathNode::ci` | method | bound | MathNode.ci | `math-accessor` |
| `math::MathNode::clear_children` | method | bound | MathNode.clear_children | `bound-type-member` |
| `math::MathNode::clone` | method (Clone) | not bound | - | `standard` |
| `math::MathNode::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::MathNode::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::MathNode::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::MathNode::cn` | method | bound | MathNode.cn | `math-accessor` |
| `math::MathNode::csymbol` | method | bound | MathNode.csymbol | `math-accessor` |
| `math::MathNode::csymbol_with_url` | method | bound | MathNode.csymbol_with_url | `math-accessor` |
| `math::MathNode::degree` | method | bound | MathNode.degree | `math-accessor` |
| `math::MathNode::e_notation` | method | bound | MathNode.e_notation | `math-accessor` |
| `math::MathNode::element_name` | method | bound | MathNode.element_name | `bound-type-member` |
| `math::MathNode::ensure_namespace` | method | bound | MathNode.ensure_namespace | `bound-type-member` |
| `math::MathNode::fmt` | method (Debug) | not bound | - | `standard` |
| `math::MathNode::from` | method (From) | not bound | - | `standard` |
| `math::MathNode::integer` | method | bound | MathNode.integer | `math-accessor` |
| `math::MathNode::into` | method (Into) | not bound | - | `standard` |
| `math::MathNode::into_element` | method | not bound | - | `exception` |
| `math::MathNode::is_element` | method | bound | MathNode.is_element | `bound-type-member` |
| `math::MathNode::kind` | method | bound | MathNode.kind | `bound-type-member` |
| `math::MathNode::lambda` | method | bound | MathNode.lambda | `math-accessor` |
| `math::MathNode::log` | method | bound | MathNode.log | `math-accessor` |
| `math::MathNode::logbase` | method | bound | MathNode.logbase | `math-accessor` |
| `math::MathNode::otherwise` | method | bound | MathNode.otherwise | `math-accessor` |
| `math::MathNode::parent` | method | bound | MathNode.parent | `math-accessor` |
| `math::MathNode::piece` | method | bound | MathNode.piece | `math-accessor` |
| `math::MathNode::piecewise` | method | bound | MathNode.piecewise | `math-accessor` |
| `math::MathNode::push` | method | bound | MathNode.push | `bound-type-member` |
| `math::MathNode::rational` | method | bound | MathNode.rational | `math-accessor` |
| `math::MathNode::raw_children` | method | bound | MathNode.raw_children | `bound-type-member` |
| `math::MathNode::real` | method | bound | MathNode.real | `math-accessor` |
| `math::MathNode::root` | method | bound | MathNode.root | `math-accessor` |
| `math::MathNode::semantics` | method | bound | MathNode.semantics | `math-accessor` |
| `math::MathNode::sep` | method | bound | MathNode.sep | `math-accessor` |
| `math::MathNode::set_children` | method | bound | MathNode.set_children | `bound-type-member` |
| `math::MathNode::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::MathNode::to_string` | method (ToString) | not bound | - | `standard` |
| `math::MathNode::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::MathNode::try_from_element` | method | bound | MathNode.try_from_element | `math-accessor` |
| `math::MathNode::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::MathNode::type_id` | method (Any) | not bound | - | `standard` |
| `math::MathNode::xml_element` | method | bound | MathNode.element | `exception` |
| `math::MathNodeKind` | enum | bound | MathNodeKind | `value-enum` |
| `math::MathNodeKind::Annotation` | variant | bound | MathNodeKind.ANNOTATION | `enum-variant` |
| `math::MathNodeKind::AnnotationXml` | variant | bound | MathNodeKind.ANNOTATION_XML | `enum-variant` |
| `math::MathNodeKind::Apply` | variant | bound | MathNodeKind.APPLY | `enum-variant` |
| `math::MathNodeKind::BVar` | variant | bound | MathNodeKind.B_VAR | `enum-variant` |
| `math::MathNodeKind::Ci` | variant | bound | MathNodeKind.CI | `enum-variant` |
| `math::MathNodeKind::Cn` | variant | bound | MathNodeKind.CN | `enum-variant` |
| `math::MathNodeKind::Constant` | variant | bound | MathNodeKind.CONSTANT | `enum-variant` |
| `math::MathNodeKind::Csymbol` | variant | bound | MathNodeKind.CSYMBOL | `enum-variant` |
| `math::MathNodeKind::Degree` | variant | bound | MathNodeKind.DEGREE | `enum-variant` |
| `math::MathNodeKind::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::MathNodeKind::Lambda` | variant | bound | MathNodeKind.LAMBDA | `enum-variant` |
| `math::MathNodeKind::Logbase` | variant | bound | MathNodeKind.LOGBASE | `enum-variant` |
| `math::MathNodeKind::Math` | variant | bound | MathNodeKind.MATH | `enum-variant` |
| `math::MathNodeKind::Operator` | variant | bound | MathNodeKind.OPERATOR | `enum-variant` |
| `math::MathNodeKind::Otherwise` | variant | bound | MathNodeKind.OTHERWISE | `enum-variant` |
| `math::MathNodeKind::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::MathNodeKind::Piece` | variant | bound | MathNodeKind.PIECE | `enum-variant` |
| `math::MathNodeKind::Piecewise` | variant | bound | MathNodeKind.PIECEWISE | `enum-variant` |
| `math::MathNodeKind::Semantics` | variant | bound | MathNodeKind.SEMANTICS | `enum-variant` |
| `math::MathNodeKind::Sep` | variant | bound | MathNodeKind.SEP | `enum-variant` |
| `math::MathNodeKind::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::MathNodeKind::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::MathNodeKind::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::MathNodeKind::clone` | method (Clone) | not bound | - | `standard` |
| `math::MathNodeKind::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::MathNodeKind::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::MathNodeKind::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::MathNodeKind::element_name` | method | bound | MathNodeKind.element_name | `bound-type-member` |
| `math::MathNodeKind::eq` | method (PartialEq) | not bound | - | `standard` |
| `math::MathNodeKind::fmt` | method (Debug) | not bound | - | `standard` |
| `math::MathNodeKind::from` | method (From) | not bound | - | `standard` |
| `math::MathNodeKind::hash` | method (Hash) | not bound | - | `standard` |
| `math::MathNodeKind::hash_slice` | method (Hash) | not bound | - | `standard` |
| `math::MathNodeKind::into` | method (Into) | not bound | - | `standard` |
| `math::MathNodeKind::is_declared_element` | method | bound | MathNodeKind.is_declared_element | `bound-type-member` |
| `math::MathNodeKind::ne` | method (PartialEq) | not bound | - | `standard` |
| `math::MathNodeKind::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::MathNodeKind::to_string` | method (ToString) | not bound | - | `standard` |
| `math::MathNodeKind::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::MathNodeKind::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::MathNodeKind::type_id` | method (Any) | not bound | - | `standard` |
| `math::MathOperator` | enum | bound | MathOperator | `value-enum` |
| `math::MathOperator::ALL` | associatedconstant | bound | MathOperator.ALL | `bound-type-member` |
| `math::MathOperator::Abs` | variant | bound | MathOperator.ABS | `enum-variant` |
| `math::MathOperator::And` | variant | bound | MathOperator.AND | `enum-variant` |
| `math::MathOperator::Arccos` | variant | bound | MathOperator.ARCCOS | `enum-variant` |
| `math::MathOperator::Arccosh` | variant | bound | MathOperator.ARCCOSH | `enum-variant` |
| `math::MathOperator::Arccot` | variant | bound | MathOperator.ARCCOT | `enum-variant` |
| `math::MathOperator::Arccoth` | variant | bound | MathOperator.ARCCOTH | `enum-variant` |
| `math::MathOperator::Arccsc` | variant | bound | MathOperator.ARCCSC | `enum-variant` |
| `math::MathOperator::Arccsch` | variant | bound | MathOperator.ARCCSCH | `enum-variant` |
| `math::MathOperator::Arcsec` | variant | bound | MathOperator.ARCSEC | `enum-variant` |
| `math::MathOperator::Arcsech` | variant | bound | MathOperator.ARCSECH | `enum-variant` |
| `math::MathOperator::Arcsin` | variant | bound | MathOperator.ARCSIN | `enum-variant` |
| `math::MathOperator::Arcsinh` | variant | bound | MathOperator.ARCSINH | `enum-variant` |
| `math::MathOperator::Arctan` | variant | bound | MathOperator.ARCTAN | `enum-variant` |
| `math::MathOperator::Arctanh` | variant | bound | MathOperator.ARCTANH | `enum-variant` |
| `math::MathOperator::Ceiling` | variant | bound | MathOperator.CEILING | `enum-variant` |
| `math::MathOperator::Cos` | variant | bound | MathOperator.COS | `enum-variant` |
| `math::MathOperator::Cosh` | variant | bound | MathOperator.COSH | `enum-variant` |
| `math::MathOperator::Cot` | variant | bound | MathOperator.COT | `enum-variant` |
| `math::MathOperator::Coth` | variant | bound | MathOperator.COTH | `enum-variant` |
| `math::MathOperator::Csc` | variant | bound | MathOperator.CSC | `enum-variant` |
| `math::MathOperator::Csch` | variant | bound | MathOperator.CSCH | `enum-variant` |
| `math::MathOperator::Divide` | variant | bound | MathOperator.DIVIDE | `enum-variant` |
| `math::MathOperator::Eq` | variant | bound | MathOperator.EQ | `enum-variant` |
| `math::MathOperator::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::MathOperator::Exp` | variant | bound | MathOperator.EXP | `enum-variant` |
| `math::MathOperator::Factorial` | variant | bound | MathOperator.FACTORIAL | `enum-variant` |
| `math::MathOperator::Floor` | variant | bound | MathOperator.FLOOR | `enum-variant` |
| `math::MathOperator::Geq` | variant | bound | MathOperator.GEQ | `enum-variant` |
| `math::MathOperator::Gt` | variant | bound | MathOperator.GT | `enum-variant` |
| `math::MathOperator::Implies` | variant | bound | MathOperator.IMPLIES | `enum-variant` |
| `math::MathOperator::Leq` | variant | bound | MathOperator.LEQ | `enum-variant` |
| `math::MathOperator::Ln` | variant | bound | MathOperator.LN | `enum-variant` |
| `math::MathOperator::Log` | variant | bound | MathOperator.LOG | `enum-variant` |
| `math::MathOperator::Lt` | variant | bound | MathOperator.LT | `enum-variant` |
| `math::MathOperator::Max` | variant | bound | MathOperator.MAX | `enum-variant` |
| `math::MathOperator::Min` | variant | bound | MathOperator.MIN | `enum-variant` |
| `math::MathOperator::Minus` | variant | bound | MathOperator.MINUS | `enum-variant` |
| `math::MathOperator::Neq` | variant | bound | MathOperator.NEQ | `enum-variant` |
| `math::MathOperator::Not` | variant | bound | MathOperator.NOT | `enum-variant` |
| `math::MathOperator::Or` | variant | bound | MathOperator.OR | `enum-variant` |
| `math::MathOperator::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::MathOperator::Plus` | variant | bound | MathOperator.PLUS | `enum-variant` |
| `math::MathOperator::Power` | variant | bound | MathOperator.POWER | `enum-variant` |
| `math::MathOperator::Quotient` | variant | bound | MathOperator.QUOTIENT | `enum-variant` |
| `math::MathOperator::Rem` | variant | bound | MathOperator.REM | `enum-variant` |
| `math::MathOperator::Root` | variant | bound | MathOperator.ROOT | `enum-variant` |
| `math::MathOperator::Sec` | variant | bound | MathOperator.SEC | `enum-variant` |
| `math::MathOperator::Sech` | variant | bound | MathOperator.SECH | `enum-variant` |
| `math::MathOperator::Sin` | variant | bound | MathOperator.SIN | `enum-variant` |
| `math::MathOperator::Sinh` | variant | bound | MathOperator.SINH | `enum-variant` |
| `math::MathOperator::Tan` | variant | bound | MathOperator.TAN | `enum-variant` |
| `math::MathOperator::Tanh` | variant | bound | MathOperator.TANH | `enum-variant` |
| `math::MathOperator::Times` | variant | bound | MathOperator.TIMES | `enum-variant` |
| `math::MathOperator::Xor` | variant | bound | MathOperator.XOR | `enum-variant` |
| `math::MathOperator::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::MathOperator::arity` | method | bound | MathOperator.arity | `bound-type-member` |
| `math::MathOperator::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::MathOperator::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::MathOperator::clone` | method (Clone) | not bound | - | `standard` |
| `math::MathOperator::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::MathOperator::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::MathOperator::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::MathOperator::eq` | method (PartialEq) | not bound | - | `standard` |
| `math::MathOperator::fmt` | method (Debug) | not bound | - | `standard` |
| `math::MathOperator::from` | method (From) | not bound | - | `standard` |
| `math::MathOperator::from_name` | method | bound | MathOperator.from_name | `bound-type-member` |
| `math::MathOperator::hash` | method (Hash) | not bound | - | `standard` |
| `math::MathOperator::hash_slice` | method (Hash) | not bound | - | `standard` |
| `math::MathOperator::into` | method (Into) | not bound | - | `standard` |
| `math::MathOperator::name` | method | bound | MathOperator.name | `bound-type-member` |
| `math::MathOperator::ne` | method (PartialEq) | not bound | - | `standard` |
| `math::MathOperator::node` | method | bound | MathOperator.node | `math-accessor` |
| `math::MathOperator::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::MathOperator::to_string` | method (ToString) | not bound | - | `standard` |
| `math::MathOperator::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::MathOperator::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::MathOperator::type_id` | method (Any) | not bound | - | `standard` |
| `math::MathSymbol` | enum | bound | MathSymbol | `value-enum` |
| `math::MathSymbol::ALL` | associatedconstant | bound | MathSymbol.ALL | `bound-type-member` |
| `math::MathSymbol::Avogadro` | variant | bound | MathSymbol.AVOGADRO | `enum-variant` |
| `math::MathSymbol::Delay` | variant | bound | MathSymbol.DELAY | `enum-variant` |
| `math::MathSymbol::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::MathSymbol::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::MathSymbol::RateOf` | variant | bound | MathSymbol.RATE_OF | `enum-variant` |
| `math::MathSymbol::Time` | variant | bound | MathSymbol.TIME | `enum-variant` |
| `math::MathSymbol::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::MathSymbol::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::MathSymbol::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::MathSymbol::clone` | method (Clone) | not bound | - | `standard` |
| `math::MathSymbol::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::MathSymbol::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::MathSymbol::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::MathSymbol::definition_url` | method | bound | MathSymbol.definition_url | `bound-type-member` |
| `math::MathSymbol::eq` | method (PartialEq) | not bound | - | `standard` |
| `math::MathSymbol::fmt` | method (Debug) | not bound | - | `standard` |
| `math::MathSymbol::from` | method (From) | not bound | - | `standard` |
| `math::MathSymbol::from_url` | method | bound | MathSymbol.from_url | `bound-type-member` |
| `math::MathSymbol::hash` | method (Hash) | not bound | - | `standard` |
| `math::MathSymbol::hash_slice` | method (Hash) | not bound | - | `standard` |
| `math::MathSymbol::into` | method (Into) | not bound | - | `standard` |
| `math::MathSymbol::ne` | method (PartialEq) | not bound | - | `standard` |
| `math::MathSymbol::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::MathSymbol::to_string` | method (ToString) | not bound | - | `standard` |
| `math::MathSymbol::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::MathSymbol::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::MathSymbol::type_id` | method (Any) | not bound | - | `standard` |
| `math::Otherwise` | struct | bound | Otherwise | `wrapper-type` |
| `math::Otherwise::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `math::Otherwise::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Otherwise.ELEMENT_NAME | `sbml-object-identity` |
| `math::Otherwise::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Otherwise.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `math::Otherwise::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::Otherwise::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::Otherwise::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Otherwise.XSI_TYPE | `sbml-object-identity` |
| `math::Otherwise::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::Otherwise::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::Otherwise::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::Otherwise::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Otherwise::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Otherwise::clone` | method (Clone) | not bound | - | `standard` |
| `math::Otherwise::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::Otherwise::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::Otherwise::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::Otherwise::element_names` | method (SbmlObject) | bound | Otherwise.element_names | `sbml-object-identity` |
| `math::Otherwise::fmt` | method (Debug) | not bound | - | `standard` |
| `math::Otherwise::from` | method (From) | not bound | - | `standard` |
| `math::Otherwise::into` | method (Into) | not bound | - | `standard` |
| `math::Otherwise::is_element` | method (SbmlObject) | bound | Otherwise.is_element | `sbml-object-identity` |
| `math::Otherwise::matches_element` | method (SbmlObject) | bound | Otherwise.matches_element | `sbml-object-identity` |
| `math::Otherwise::new_empty` | method | bound | Otherwise.new_empty | `constructor` |
| `math::Otherwise::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::Otherwise::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::Otherwise::try_from_element` | method (SbmlObject) | bound | Otherwise.try_from_element | `sbml-object-identity` |
| `math::Otherwise::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::Otherwise::type_id` | method (Any) | not bound | - | `standard` |
| `math::Otherwise::value` | method | bound | Otherwise.value | `math-accessor` |
| `math::Otherwise::xml_element` | method (XmlWrapper) | bound | Otherwise.element | `xml-wrapper` |
| `math::Piece` | struct | bound | Piece | `wrapper-type` |
| `math::Piece::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `math::Piece::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Piece.ELEMENT_NAME | `sbml-object-identity` |
| `math::Piece::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Piece.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `math::Piece::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::Piece::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::Piece::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Piece.XSI_TYPE | `sbml-object-identity` |
| `math::Piece::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::Piece::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::Piece::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::Piece::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Piece::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Piece::clone` | method (Clone) | not bound | - | `standard` |
| `math::Piece::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::Piece::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::Piece::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::Piece::condition` | method | bound | Piece.condition | `math-accessor` |
| `math::Piece::element_names` | method (SbmlObject) | bound | Piece.element_names | `sbml-object-identity` |
| `math::Piece::fmt` | method (Debug) | not bound | - | `standard` |
| `math::Piece::from` | method (From) | not bound | - | `standard` |
| `math::Piece::into` | method (Into) | not bound | - | `standard` |
| `math::Piece::is_element` | method (SbmlObject) | bound | Piece.is_element | `sbml-object-identity` |
| `math::Piece::matches_element` | method (SbmlObject) | bound | Piece.matches_element | `sbml-object-identity` |
| `math::Piece::new_empty` | method | bound | Piece.new_empty | `constructor` |
| `math::Piece::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::Piece::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::Piece::try_from_element` | method (SbmlObject) | bound | Piece.try_from_element | `sbml-object-identity` |
| `math::Piece::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::Piece::type_id` | method (Any) | not bound | - | `standard` |
| `math::Piece::value` | method | bound | Piece.value | `math-accessor` |
| `math::Piece::xml_element` | method (XmlWrapper) | bound | Piece.element | `xml-wrapper` |
| `math::Piecewise` | struct | bound | Piecewise | `wrapper-type` |
| `math::Piecewise::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `math::Piecewise::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Piecewise.ELEMENT_NAME | `sbml-object-identity` |
| `math::Piecewise::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Piecewise.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `math::Piecewise::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::Piecewise::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::Piecewise::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Piecewise.XSI_TYPE | `sbml-object-identity` |
| `math::Piecewise::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::Piecewise::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::Piecewise::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::Piecewise::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Piecewise::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Piecewise::clone` | method (Clone) | not bound | - | `standard` |
| `math::Piecewise::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::Piecewise::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::Piecewise::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::Piecewise::element_names` | method (SbmlObject) | bound | Piecewise.element_names | `sbml-object-identity` |
| `math::Piecewise::fmt` | method (Debug) | not bound | - | `standard` |
| `math::Piecewise::from` | method (From) | not bound | - | `standard` |
| `math::Piecewise::into` | method (Into) | not bound | - | `standard` |
| `math::Piecewise::is_element` | method (SbmlObject) | bound | Piecewise.is_element | `sbml-object-identity` |
| `math::Piecewise::matches_element` | method (SbmlObject) | bound | Piecewise.matches_element | `sbml-object-identity` |
| `math::Piecewise::new_empty` | method | bound | Piecewise.new_empty | `constructor` |
| `math::Piecewise::otherwise` | method | bound | Piecewise.otherwise | `wrapper-accessor` |
| `math::Piecewise::pieces` | method | bound | Piecewise.pieces | `wrapper-accessor` |
| `math::Piecewise::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::Piecewise::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::Piecewise::try_from_element` | method (SbmlObject) | bound | Piecewise.try_from_element | `sbml-object-identity` |
| `math::Piecewise::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::Piecewise::type_id` | method (Any) | not bound | - | `standard` |
| `math::Piecewise::xml_element` | method (XmlWrapper) | bound | Piecewise.element | `xml-wrapper` |
| `math::SbmlUnits` | struct | bound | SbmlUnits | `sbml-units` |
| `math::SbmlUnits::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::SbmlUnits::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::SbmlUnits::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::SbmlUnits::clear` | method (XmlProperty) | bound | SbmlUnits.clear | `sbml-units` |
| `math::SbmlUnits::element` | method (XmlProperty) | bound | SbmlUnits.element | `sbml-units` |
| `math::SbmlUnits::from` | method (From) | not bound | - | `standard` |
| `math::SbmlUnits::get` | method (OptionalXmlProperty) | bound | SbmlUnits.get | `sbml-units` |
| `math::SbmlUnits::get_checked` | method (XmlProperty) | not bound | - | `exception` |
| `math::SbmlUnits::get_raw` | method (XmlProperty) | bound | SbmlUnits.get_raw | `sbml-units` |
| `math::SbmlUnits::into` | method (Into) | not bound | - | `standard` |
| `math::SbmlUnits::is_set` | method (XmlProperty) | bound | SbmlUnits.is_set | `sbml-units` |
| `math::SbmlUnits::new` | method | bound | SbmlUnits.new | `constructor` |
| `math::SbmlUnits::qualified_name` | method (XmlProperty) | not bound | - | `units-plumbing` |
| `math::SbmlUnits::set` | method (OptionalXmlProperty) | bound | SbmlUnits.set | `sbml-units` |
| `math::SbmlUnits::set_raw` | method (XmlProperty) | bound | SbmlUnits.set_raw | `sbml-units` |
| `math::SbmlUnits::set_some` | method (OptionalXmlProperty) | bound | SbmlUnits.set_some | `sbml-units` |
| `math::SbmlUnits::simple_name` | method (XmlProperty) | not bound | - | `units-plumbing` |
| `math::SbmlUnits::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::SbmlUnits::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::SbmlUnits::type_id` | method (Any) | not bound | - | `standard` |
| `math::Semantics` | struct | bound | Semantics | `wrapper-type` |
| `math::Semantics::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `math::Semantics::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Semantics.ELEMENT_NAME | `sbml-object-identity` |
| `math::Semantics::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Semantics.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `math::Semantics::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::Semantics::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::Semantics::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Semantics.XSI_TYPE | `sbml-object-identity` |
| `math::Semantics::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::Semantics::annotations` | method | bound | Semantics.annotations | `wrapper-accessor` |
| `math::Semantics::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::Semantics::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::Semantics::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Semantics::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Semantics::clone` | method (Clone) | not bound | - | `standard` |
| `math::Semantics::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::Semantics::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::Semantics::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::Semantics::definition_url` | method | bound | Semantics.definition_url | `property` |
| `math::Semantics::element_names` | method (SbmlObject) | bound | Semantics.element_names | `sbml-object-identity` |
| `math::Semantics::expression` | method | bound | Semantics.expression | `math-accessor` |
| `math::Semantics::fmt` | method (Debug) | not bound | - | `standard` |
| `math::Semantics::from` | method (From) | not bound | - | `standard` |
| `math::Semantics::into` | method (Into) | not bound | - | `standard` |
| `math::Semantics::is_element` | method (SbmlObject) | bound | Semantics.is_element | `sbml-object-identity` |
| `math::Semantics::matches_element` | method (SbmlObject) | bound | Semantics.matches_element | `sbml-object-identity` |
| `math::Semantics::new_empty` | method | bound | Semantics.new_empty | `constructor` |
| `math::Semantics::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::Semantics::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::Semantics::try_from_element` | method (SbmlObject) | bound | Semantics.try_from_element | `sbml-object-identity` |
| `math::Semantics::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::Semantics::type_id` | method (Any) | not bound | - | `standard` |
| `math::Semantics::xml_element` | method (XmlWrapper) | bound | Semantics.element | `xml-wrapper` |
| `math::Sep` | struct | bound | Sep | `wrapper-type` |
| `math::Sep::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `math::Sep::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Sep.ELEMENT_NAME | `sbml-object-identity` |
| `math::Sep::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Sep.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `math::Sep::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `math::Sep::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `math::Sep::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Sep.XSI_TYPE | `sbml-object-identity` |
| `math::Sep::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `math::Sep::borrow` | method (Borrow) | not bound | - | `standard` |
| `math::Sep::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `math::Sep::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Sep::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `math::Sep::clone` | method (Clone) | not bound | - | `standard` |
| `math::Sep::clone_from` | method (Clone) | not bound | - | `standard` |
| `math::Sep::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `math::Sep::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `math::Sep::element_names` | method (SbmlObject) | bound | Sep.element_names | `sbml-object-identity` |
| `math::Sep::fmt` | method (Debug) | not bound | - | `standard` |
| `math::Sep::from` | method (From) | not bound | - | `standard` |
| `math::Sep::into` | method (Into) | not bound | - | `standard` |
| `math::Sep::is_element` | method (SbmlObject) | bound | Sep.is_element | `sbml-object-identity` |
| `math::Sep::matches_element` | method (SbmlObject) | bound | Sep.matches_element | `sbml-object-identity` |
| `math::Sep::new_empty` | method | bound | Sep.new_empty | `constructor` |
| `math::Sep::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `math::Sep::try_from` | method (TryFrom) | not bound | - | `standard` |
| `math::Sep::try_from_element` | method (SbmlObject) | bound | Sep.try_from_element | `sbml-object-identity` |
| `math::Sep::try_into` | method (TryInto) | not bound | - | `standard` |
| `math::Sep::type_id` | method (Any) | not bound | - | `standard` |
| `math::Sep::xml_element` | method (XmlWrapper) | bound | Sep.element | `xml-wrapper` |
| `multi::AbstractSpeciesFeature` | struct | bound | AbstractSpeciesFeature | `wrapper-type` |
| `multi::AbstractSpeciesFeature::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `multi::AbstractSpeciesFeature::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | AbstractSpeciesFeature.ELEMENT_NAME | `sbml-object-identity` |
| `multi::AbstractSpeciesFeature::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | AbstractSpeciesFeature.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `multi::AbstractSpeciesFeature::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `multi::AbstractSpeciesFeature::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `multi::AbstractSpeciesFeature::XSI_TYPE` | associatedconstant (SbmlObject) | bound | AbstractSpeciesFeature.XSI_TYPE | `sbml-object-identity` |
| `multi::AbstractSpeciesFeature::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `multi::AbstractSpeciesFeature::annotation` | method (SBase) | bound | AbstractSpeciesFeature.annotation | `trait-accessor` |
| `multi::AbstractSpeciesFeature::borrow` | method (Borrow) | not bound | - | `standard` |
| `multi::AbstractSpeciesFeature::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `multi::AbstractSpeciesFeature::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::AbstractSpeciesFeature::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::AbstractSpeciesFeature::cbo_term` | method (SBase) | bound | AbstractSpeciesFeature.cbo_term | `trait-accessor` |
| `multi::AbstractSpeciesFeature::changed_maths` | method (SBase) | bound | AbstractSpeciesFeature.changed_maths | `trait-accessor` |
| `multi::AbstractSpeciesFeature::clone` | method (Clone) | not bound | - | `standard` |
| `multi::AbstractSpeciesFeature::clone_from` | method (Clone) | not bound | - | `standard` |
| `multi::AbstractSpeciesFeature::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `multi::AbstractSpeciesFeature::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `multi::AbstractSpeciesFeature::dimensions` | method (SBase) | bound | AbstractSpeciesFeature.dimensions | `trait-accessor` |
| `multi::AbstractSpeciesFeature::downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `multi::AbstractSpeciesFeature::element_names` | method (SbmlObject) | bound | AbstractSpeciesFeature.element_names | `sbml-object-identity` |
| `multi::AbstractSpeciesFeature::expected_tag_name` | method (XmlNamedSubtype) | not bound | - | `blanket-listing` |
| `multi::AbstractSpeciesFeature::fmt` | method (Debug) | not bound | - | `standard` |
| `multi::AbstractSpeciesFeature::from` | method (From) | not bound | - | `standard` |
| `multi::AbstractSpeciesFeature::id` | method (SBase) | bound | AbstractSpeciesFeature.id | `trait-accessor` |
| `multi::AbstractSpeciesFeature::indices` | method (SBase) | bound | AbstractSpeciesFeature.indices | `trait-accessor` |
| `multi::AbstractSpeciesFeature::into` | method (Into) | not bound | - | `standard` |
| `multi::AbstractSpeciesFeature::is_element` | method (SbmlObject) | bound | AbstractSpeciesFeature.is_element | `sbml-object-identity` |
| `multi::AbstractSpeciesFeature::is_instance` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `multi::AbstractSpeciesFeature::matches_element` | method (SbmlObject) | bound | AbstractSpeciesFeature.matches_element | `sbml-object-identity` |
| `multi::AbstractSpeciesFeature::meta_id` | method (SBase) | bound | AbstractSpeciesFeature.meta_id | `trait-accessor` |
| `multi::AbstractSpeciesFeature::name` | method (SBase) | bound | AbstractSpeciesFeature.name | `trait-accessor` |
| `multi::AbstractSpeciesFeature::notes` | method (SBase) | bound | AbstractSpeciesFeature.notes | `trait-accessor` |
| `multi::AbstractSpeciesFeature::replaced_by` | method (SBase) | bound | AbstractSpeciesFeature.replaced_by | `trait-accessor` |
| `multi::AbstractSpeciesFeature::replaced_elements` | method (SBase) | bound | AbstractSpeciesFeature.replaced_elements | `trait-accessor` |
| `multi::AbstractSpeciesFeature::sbml_root` | method (SBase) | bound | AbstractSpeciesFeature.sbml_root | `sbase` |
| `multi::AbstractSpeciesFeature::sbo_term` | method (SBase) | bound | AbstractSpeciesFeature.sbo_term | `trait-accessor` |
| `multi::AbstractSpeciesFeature::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `multi::AbstractSpeciesFeature::try_downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `multi::AbstractSpeciesFeature::try_from` | method (TryFrom) | not bound | - | `standard` |
| `multi::AbstractSpeciesFeature::try_from_element` | method (SbmlObject) | bound | AbstractSpeciesFeature.try_from_element | `sbml-object-identity` |
| `multi::AbstractSpeciesFeature::try_into` | method (TryInto) | not bound | - | `standard` |
| `multi::AbstractSpeciesFeature::type_id` | method (Any) | not bound | - | `standard` |
| `multi::AbstractSpeciesFeature::uncertainties` | method (SBase) | bound | AbstractSpeciesFeature.uncertainties | `trait-accessor` |
| `multi::AbstractSpeciesFeature::uncertainty` | method (SBase) | bound | AbstractSpeciesFeature.uncertainty | `trait-accessor` |
| `multi::AbstractSpeciesFeature::xml_element` | method (XmlWrapper) | bound | AbstractSpeciesFeature.element | `xml-wrapper` |
| `multi::BindingSiteSpeciesType` | struct | bound | BindingSiteSpeciesType | `wrapper-type` |
| `multi::BindingSiteSpeciesType::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `multi::BindingSiteSpeciesType::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | BindingSiteSpeciesType.ELEMENT_NAME | `sbml-object-identity` |
| `multi::BindingSiteSpeciesType::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | BindingSiteSpeciesType.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `multi::BindingSiteSpeciesType::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `multi::BindingSiteSpeciesType::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `multi::BindingSiteSpeciesType::XSI_TYPE` | associatedconstant (SbmlObject) | bound | BindingSiteSpeciesType.XSI_TYPE | `sbml-object-identity` |
| `multi::BindingSiteSpeciesType::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `multi::BindingSiteSpeciesType::annotation` | method (SBase) | bound | BindingSiteSpeciesType.annotation | `trait-accessor` |
| `multi::BindingSiteSpeciesType::borrow` | method (Borrow) | not bound | - | `standard` |
| `multi::BindingSiteSpeciesType::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `multi::BindingSiteSpeciesType::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::BindingSiteSpeciesType::cast_from_super` | method (XmlSubtype) | bound | BindingSiteSpeciesType.cast_from_super | `subtype-cast` |
| `multi::BindingSiteSpeciesType::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::BindingSiteSpeciesType::cbo_term` | method (SBase) | bound | BindingSiteSpeciesType.cbo_term | `trait-accessor` |
| `multi::BindingSiteSpeciesType::changed_maths` | method (SBase) | bound | BindingSiteSpeciesType.changed_maths | `trait-accessor` |
| `multi::BindingSiteSpeciesType::clone` | method (Clone) | not bound | - | `standard` |
| `multi::BindingSiteSpeciesType::clone_from` | method (Clone) | not bound | - | `standard` |
| `multi::BindingSiteSpeciesType::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `multi::BindingSiteSpeciesType::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `multi::BindingSiteSpeciesType::dimensions` | method (SBase) | bound | BindingSiteSpeciesType.dimensions | `trait-accessor` |
| `multi::BindingSiteSpeciesType::element_names` | method (SbmlObject) | bound | BindingSiteSpeciesType.element_names | `sbml-object-identity` |
| `multi::BindingSiteSpeciesType::expected_tag_name` | method (XmlNamedSubtype) | bound | BindingSiteSpeciesType.expected_tag_name | `subtype-cast` |
| `multi::BindingSiteSpeciesType::fmt` | method (Debug) | not bound | - | `standard` |
| `multi::BindingSiteSpeciesType::from` | method (From) | not bound | - | `standard` |
| `multi::BindingSiteSpeciesType::id` | method (SBase) | bound | BindingSiteSpeciesType.id | `trait-accessor` |
| `multi::BindingSiteSpeciesType::indices` | method (SBase) | bound | BindingSiteSpeciesType.indices | `trait-accessor` |
| `multi::BindingSiteSpeciesType::into` | method (Into) | not bound | - | `standard` |
| `multi::BindingSiteSpeciesType::is_element` | method (SbmlObject) | bound | BindingSiteSpeciesType.is_element | `sbml-object-identity` |
| `multi::BindingSiteSpeciesType::matches_element` | method (SbmlObject) | bound | BindingSiteSpeciesType.matches_element | `sbml-object-identity` |
| `multi::BindingSiteSpeciesType::meta_id` | method (SBase) | bound | BindingSiteSpeciesType.meta_id | `trait-accessor` |
| `multi::BindingSiteSpeciesType::name` | method (SBase) | bound | BindingSiteSpeciesType.name | `trait-accessor` |
| `multi::BindingSiteSpeciesType::new` | method | bound | BindingSiteSpeciesType.new | `constructor` |
| `multi::BindingSiteSpeciesType::new_empty` | method | bound | BindingSiteSpeciesType.new_empty | `constructor` |
| `multi::BindingSiteSpeciesType::notes` | method (SBase) | bound | BindingSiteSpeciesType.notes | `trait-accessor` |
| `multi::BindingSiteSpeciesType::replaced_by` | method (SBase) | bound | BindingSiteSpeciesType.replaced_by | `trait-accessor` |
| `multi::BindingSiteSpeciesType::replaced_elements` | method (SBase) | bound | BindingSiteSpeciesType.replaced_elements | `trait-accessor` |
| `multi::BindingSiteSpeciesType::sbml_root` | method (SBase) | bound | BindingSiteSpeciesType.sbml_root | `sbase` |
| `multi::BindingSiteSpeciesType::sbo_term` | method (SBase) | bound | BindingSiteSpeciesType.sbo_term | `trait-accessor` |
| `multi::BindingSiteSpeciesType::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `multi::BindingSiteSpeciesType::try_cast_from_super` | method (XmlSubtype) | bound | BindingSiteSpeciesType.try_cast_from_super | `subtype-cast` |
| `multi::BindingSiteSpeciesType::try_from` | method (TryFrom) | not bound | - | `standard` |
| `multi::BindingSiteSpeciesType::try_from_element` | method (SbmlObject) | bound | BindingSiteSpeciesType.try_from_element | `sbml-object-identity` |
| `multi::BindingSiteSpeciesType::try_into` | method (TryInto) | not bound | - | `standard` |
| `multi::BindingSiteSpeciesType::type_id` | method (Any) | not bound | - | `standard` |
| `multi::BindingSiteSpeciesType::uncertainties` | method (SBase) | bound | BindingSiteSpeciesType.uncertainties | `trait-accessor` |
| `multi::BindingSiteSpeciesType::uncertainty` | method (SBase) | bound | BindingSiteSpeciesType.uncertainty | `trait-accessor` |
| `multi::BindingSiteSpeciesType::upcast` | method (XmlSubtype) | bound | BindingSiteSpeciesType.upcast | `subtype-cast` |
| `multi::BindingSiteSpeciesType::xml_element` | method (XmlWrapper) | bound | BindingSiteSpeciesType.element | `xml-wrapper` |
| `multi::BindingStatus` | enum | bound | BindingStatus | `value-enum` |
| `multi::BindingStatus::Bound` | variant | bound | BindingStatus.BOUND | `enum-variant` |
| `multi::BindingStatus::Either` | variant | bound | BindingStatus.EITHER | `enum-variant` |
| `multi::BindingStatus::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `multi::BindingStatus::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `multi::BindingStatus::Unbound` | variant | bound | BindingStatus.UNBOUND | `enum-variant` |
| `multi::BindingStatus::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `multi::BindingStatus::borrow` | method (Borrow) | not bound | - | `standard` |
| `multi::BindingStatus::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `multi::BindingStatus::clamp` | method (Ord) | not bound | - | `standard` |
| `multi::BindingStatus::clone` | method (Clone) | not bound | - | `standard` |
| `multi::BindingStatus::clone_from` | method (Clone) | not bound | - | `standard` |
| `multi::BindingStatus::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `multi::BindingStatus::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `multi::BindingStatus::cmp` | method (Ord) | not bound | - | `standard` |
| `multi::BindingStatus::eq` | method (PartialEq) | not bound | - | `standard` |
| `multi::BindingStatus::fmt` | method (Debug) | not bound | - | `standard` |
| `multi::BindingStatus::from` | method (From) | not bound | - | `standard` |
| `multi::BindingStatus::ge` | method (PartialOrd) | not bound | - | `standard` |
| `multi::BindingStatus::gt` | method (PartialOrd) | not bound | - | `standard` |
| `multi::BindingStatus::hash` | method (Hash) | not bound | - | `standard` |
| `multi::BindingStatus::hash_slice` | method (Hash) | not bound | - | `standard` |
| `multi::BindingStatus::into` | method (Into) | not bound | - | `standard` |
| `multi::BindingStatus::le` | method (PartialOrd) | not bound | - | `standard` |
| `multi::BindingStatus::lt` | method (PartialOrd) | not bound | - | `standard` |
| `multi::BindingStatus::max` | method (Ord) | not bound | - | `standard` |
| `multi::BindingStatus::min` | method (Ord) | not bound | - | `standard` |
| `multi::BindingStatus::ne` | method (PartialEq) | not bound | - | `standard` |
| `multi::BindingStatus::partial_cmp` | method (PartialOrd) | not bound | - | `standard` |
| `multi::BindingStatus::set` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `multi::BindingStatus::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `multi::BindingStatus::to_string` | method (ToString) | not bound | - | `standard` |
| `multi::BindingStatus::trims_whitespace` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `multi::BindingStatus::try_from` | method (TryFrom) | not bound | - | `standard` |
| `multi::BindingStatus::try_get` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `multi::BindingStatus::try_into` | method (TryInto) | not bound | - | `standard` |
| `multi::BindingStatus::type_id` | method (Any) | not bound | - | `standard` |
| `multi::CompartmentReference` | struct | bound | CompartmentReference | `wrapper-type` |
| `multi::CompartmentReference::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `multi::CompartmentReference::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | CompartmentReference.ELEMENT_NAME | `sbml-object-identity` |
| `multi::CompartmentReference::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | CompartmentReference.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `multi::CompartmentReference::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `multi::CompartmentReference::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `multi::CompartmentReference::XSI_TYPE` | associatedconstant (SbmlObject) | bound | CompartmentReference.XSI_TYPE | `sbml-object-identity` |
| `multi::CompartmentReference::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `multi::CompartmentReference::annotation` | method (SBase) | bound | CompartmentReference.annotation | `trait-accessor` |
| `multi::CompartmentReference::borrow` | method (Borrow) | not bound | - | `standard` |
| `multi::CompartmentReference::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `multi::CompartmentReference::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::CompartmentReference::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::CompartmentReference::cbo_term` | method (SBase) | bound | CompartmentReference.cbo_term | `trait-accessor` |
| `multi::CompartmentReference::changed_maths` | method (SBase) | bound | CompartmentReference.changed_maths | `trait-accessor` |
| `multi::CompartmentReference::clone` | method (Clone) | not bound | - | `standard` |
| `multi::CompartmentReference::clone_from` | method (Clone) | not bound | - | `standard` |
| `multi::CompartmentReference::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `multi::CompartmentReference::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `multi::CompartmentReference::compartment` | method | bound | CompartmentReference.compartment | `property` |
| `multi::CompartmentReference::dimensions` | method (SBase) | bound | CompartmentReference.dimensions | `trait-accessor` |
| `multi::CompartmentReference::element_names` | method (SbmlObject) | bound | CompartmentReference.element_names | `sbml-object-identity` |
| `multi::CompartmentReference::fmt` | method (Debug) | not bound | - | `standard` |
| `multi::CompartmentReference::from` | method (From) | not bound | - | `standard` |
| `multi::CompartmentReference::id` | method | bound | CompartmentReference.id | `property` |
| `multi::CompartmentReference::indices` | method (SBase) | bound | CompartmentReference.indices | `trait-accessor` |
| `multi::CompartmentReference::into` | method (Into) | not bound | - | `standard` |
| `multi::CompartmentReference::is_element` | method (SbmlObject) | bound | CompartmentReference.is_element | `sbml-object-identity` |
| `multi::CompartmentReference::matches_element` | method (SbmlObject) | bound | CompartmentReference.matches_element | `sbml-object-identity` |
| `multi::CompartmentReference::meta_id` | method (SBase) | bound | CompartmentReference.meta_id | `trait-accessor` |
| `multi::CompartmentReference::name` | method | bound | CompartmentReference.name | `property` |
| `multi::CompartmentReference::new` | method | bound | CompartmentReference.new | `constructor` |
| `multi::CompartmentReference::new_empty` | method | bound | CompartmentReference.new_empty | `constructor` |
| `multi::CompartmentReference::notes` | method (SBase) | bound | CompartmentReference.notes | `trait-accessor` |
| `multi::CompartmentReference::replaced_by` | method (SBase) | bound | CompartmentReference.replaced_by | `trait-accessor` |
| `multi::CompartmentReference::replaced_elements` | method (SBase) | bound | CompartmentReference.replaced_elements | `trait-accessor` |
| `multi::CompartmentReference::sbml_root` | method (SBase) | bound | CompartmentReference.sbml_root | `sbase` |
| `multi::CompartmentReference::sbo_term` | method (SBase) | bound | CompartmentReference.sbo_term | `trait-accessor` |
| `multi::CompartmentReference::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `multi::CompartmentReference::try_from` | method (TryFrom) | not bound | - | `standard` |
| `multi::CompartmentReference::try_from_element` | method (SbmlObject) | bound | CompartmentReference.try_from_element | `sbml-object-identity` |
| `multi::CompartmentReference::try_into` | method (TryInto) | not bound | - | `standard` |
| `multi::CompartmentReference::type_id` | method (Any) | not bound | - | `standard` |
| `multi::CompartmentReference::uncertainties` | method (SBase) | bound | CompartmentReference.uncertainties | `trait-accessor` |
| `multi::CompartmentReference::uncertainty` | method (SBase) | bound | CompartmentReference.uncertainty | `trait-accessor` |
| `multi::CompartmentReference::xml_element` | method (XmlWrapper) | bound | CompartmentReference.element | `xml-wrapper` |
| `multi::InSpeciesTypeBond` | struct | bound | InSpeciesTypeBond | `wrapper-type` |
| `multi::InSpeciesTypeBond::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `multi::InSpeciesTypeBond::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | InSpeciesTypeBond.ELEMENT_NAME | `sbml-object-identity` |
| `multi::InSpeciesTypeBond::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | InSpeciesTypeBond.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `multi::InSpeciesTypeBond::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `multi::InSpeciesTypeBond::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `multi::InSpeciesTypeBond::XSI_TYPE` | associatedconstant (SbmlObject) | bound | InSpeciesTypeBond.XSI_TYPE | `sbml-object-identity` |
| `multi::InSpeciesTypeBond::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `multi::InSpeciesTypeBond::annotation` | method (SBase) | bound | InSpeciesTypeBond.annotation | `trait-accessor` |
| `multi::InSpeciesTypeBond::binding_site1` | method | bound | InSpeciesTypeBond.binding_site1 | `property` |
| `multi::InSpeciesTypeBond::binding_site2` | method | bound | InSpeciesTypeBond.binding_site2 | `property` |
| `multi::InSpeciesTypeBond::borrow` | method (Borrow) | not bound | - | `standard` |
| `multi::InSpeciesTypeBond::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `multi::InSpeciesTypeBond::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::InSpeciesTypeBond::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::InSpeciesTypeBond::cbo_term` | method (SBase) | bound | InSpeciesTypeBond.cbo_term | `trait-accessor` |
| `multi::InSpeciesTypeBond::changed_maths` | method (SBase) | bound | InSpeciesTypeBond.changed_maths | `trait-accessor` |
| `multi::InSpeciesTypeBond::clone` | method (Clone) | not bound | - | `standard` |
| `multi::InSpeciesTypeBond::clone_from` | method (Clone) | not bound | - | `standard` |
| `multi::InSpeciesTypeBond::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `multi::InSpeciesTypeBond::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `multi::InSpeciesTypeBond::dimensions` | method (SBase) | bound | InSpeciesTypeBond.dimensions | `trait-accessor` |
| `multi::InSpeciesTypeBond::element_names` | method (SbmlObject) | bound | InSpeciesTypeBond.element_names | `sbml-object-identity` |
| `multi::InSpeciesTypeBond::fmt` | method (Debug) | not bound | - | `standard` |
| `multi::InSpeciesTypeBond::from` | method (From) | not bound | - | `standard` |
| `multi::InSpeciesTypeBond::id` | method | bound | InSpeciesTypeBond.id | `property` |
| `multi::InSpeciesTypeBond::indices` | method (SBase) | bound | InSpeciesTypeBond.indices | `trait-accessor` |
| `multi::InSpeciesTypeBond::into` | method (Into) | not bound | - | `standard` |
| `multi::InSpeciesTypeBond::is_element` | method (SbmlObject) | bound | InSpeciesTypeBond.is_element | `sbml-object-identity` |
| `multi::InSpeciesTypeBond::matches_element` | method (SbmlObject) | bound | InSpeciesTypeBond.matches_element | `sbml-object-identity` |
| `multi::InSpeciesTypeBond::meta_id` | method (SBase) | bound | InSpeciesTypeBond.meta_id | `trait-accessor` |
| `multi::InSpeciesTypeBond::name` | method | bound | InSpeciesTypeBond.name | `property` |
| `multi::InSpeciesTypeBond::new` | method | bound | InSpeciesTypeBond.new | `constructor` |
| `multi::InSpeciesTypeBond::new_empty` | method | bound | InSpeciesTypeBond.new_empty | `constructor` |
| `multi::InSpeciesTypeBond::notes` | method (SBase) | bound | InSpeciesTypeBond.notes | `trait-accessor` |
| `multi::InSpeciesTypeBond::replaced_by` | method (SBase) | bound | InSpeciesTypeBond.replaced_by | `trait-accessor` |
| `multi::InSpeciesTypeBond::replaced_elements` | method (SBase) | bound | InSpeciesTypeBond.replaced_elements | `trait-accessor` |
| `multi::InSpeciesTypeBond::sbml_root` | method (SBase) | bound | InSpeciesTypeBond.sbml_root | `sbase` |
| `multi::InSpeciesTypeBond::sbo_term` | method (SBase) | bound | InSpeciesTypeBond.sbo_term | `trait-accessor` |
| `multi::InSpeciesTypeBond::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `multi::InSpeciesTypeBond::try_from` | method (TryFrom) | not bound | - | `standard` |
| `multi::InSpeciesTypeBond::try_from_element` | method (SbmlObject) | bound | InSpeciesTypeBond.try_from_element | `sbml-object-identity` |
| `multi::InSpeciesTypeBond::try_into` | method (TryInto) | not bound | - | `standard` |
| `multi::InSpeciesTypeBond::type_id` | method (Any) | not bound | - | `standard` |
| `multi::InSpeciesTypeBond::uncertainties` | method (SBase) | bound | InSpeciesTypeBond.uncertainties | `trait-accessor` |
| `multi::InSpeciesTypeBond::uncertainty` | method (SBase) | bound | InSpeciesTypeBond.uncertainty | `trait-accessor` |
| `multi::InSpeciesTypeBond::xml_element` | method (XmlWrapper) | bound | InSpeciesTypeBond.element | `xml-wrapper` |
| `multi::IntraSpeciesReaction` | struct | bound | IntraSpeciesReaction | `wrapper-type` |
| `multi::IntraSpeciesReaction::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `multi::IntraSpeciesReaction::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | IntraSpeciesReaction.ELEMENT_NAME | `sbml-object-identity` |
| `multi::IntraSpeciesReaction::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | IntraSpeciesReaction.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `multi::IntraSpeciesReaction::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `multi::IntraSpeciesReaction::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `multi::IntraSpeciesReaction::XSI_TYPE` | associatedconstant (SbmlObject) | bound | IntraSpeciesReaction.XSI_TYPE | `sbml-object-identity` |
| `multi::IntraSpeciesReaction::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `multi::IntraSpeciesReaction::annotation` | method (SBase) | bound | IntraSpeciesReaction.annotation | `trait-accessor` |
| `multi::IntraSpeciesReaction::borrow` | method (Borrow) | not bound | - | `standard` |
| `multi::IntraSpeciesReaction::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `multi::IntraSpeciesReaction::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::IntraSpeciesReaction::cast_from_super` | method (XmlSubtype) | bound | IntraSpeciesReaction.cast_from_super | `subtype-cast` |
| `multi::IntraSpeciesReaction::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::IntraSpeciesReaction::cbo_term` | method (SBase) | bound | IntraSpeciesReaction.cbo_term | `trait-accessor` |
| `multi::IntraSpeciesReaction::changed_maths` | method (SBase) | bound | IntraSpeciesReaction.changed_maths | `trait-accessor` |
| `multi::IntraSpeciesReaction::clone` | method (Clone) | not bound | - | `standard` |
| `multi::IntraSpeciesReaction::clone_from` | method (Clone) | not bound | - | `standard` |
| `multi::IntraSpeciesReaction::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `multi::IntraSpeciesReaction::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `multi::IntraSpeciesReaction::compartment` | method | bound | IntraSpeciesReaction.compartment | `property` |
| `multi::IntraSpeciesReaction::dimensions` | method (SBase) | bound | IntraSpeciesReaction.dimensions | `trait-accessor` |
| `multi::IntraSpeciesReaction::element_names` | method (SbmlObject) | bound | IntraSpeciesReaction.element_names | `sbml-object-identity` |
| `multi::IntraSpeciesReaction::fmt` | method (Debug) | not bound | - | `standard` |
| `multi::IntraSpeciesReaction::from` | method (From) | not bound | - | `standard` |
| `multi::IntraSpeciesReaction::id` | method | bound | IntraSpeciesReaction.id | `property` |
| `multi::IntraSpeciesReaction::indices` | method (SBase) | bound | IntraSpeciesReaction.indices | `trait-accessor` |
| `multi::IntraSpeciesReaction::into` | method (Into) | not bound | - | `standard` |
| `multi::IntraSpeciesReaction::is_element` | method (SbmlObject) | bound | IntraSpeciesReaction.is_element | `sbml-object-identity` |
| `multi::IntraSpeciesReaction::matches_element` | method (SbmlObject) | bound | IntraSpeciesReaction.matches_element | `sbml-object-identity` |
| `multi::IntraSpeciesReaction::meta_id` | method (SBase) | bound | IntraSpeciesReaction.meta_id | `trait-accessor` |
| `multi::IntraSpeciesReaction::name` | method (SBase) | bound | IntraSpeciesReaction.name | `trait-accessor` |
| `multi::IntraSpeciesReaction::new` | method | bound | IntraSpeciesReaction.new | `constructor` |
| `multi::IntraSpeciesReaction::new_empty` | method | bound | IntraSpeciesReaction.new_empty | `constructor` |
| `multi::IntraSpeciesReaction::notes` | method (SBase) | bound | IntraSpeciesReaction.notes | `trait-accessor` |
| `multi::IntraSpeciesReaction::replaced_by` | method (SBase) | bound | IntraSpeciesReaction.replaced_by | `trait-accessor` |
| `multi::IntraSpeciesReaction::replaced_elements` | method (SBase) | bound | IntraSpeciesReaction.replaced_elements | `trait-accessor` |
| `multi::IntraSpeciesReaction::reversible` | method | bound | IntraSpeciesReaction.reversible | `property` |
| `multi::IntraSpeciesReaction::sbml_root` | method (SBase) | bound | IntraSpeciesReaction.sbml_root | `sbase` |
| `multi::IntraSpeciesReaction::sbo_term` | method (SBase) | bound | IntraSpeciesReaction.sbo_term | `trait-accessor` |
| `multi::IntraSpeciesReaction::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `multi::IntraSpeciesReaction::try_cast_from_super` | method (XmlSubtype) | bound | IntraSpeciesReaction.try_cast_from_super | `subtype-cast` |
| `multi::IntraSpeciesReaction::try_from` | method (TryFrom) | not bound | - | `standard` |
| `multi::IntraSpeciesReaction::try_from_element` | method (SbmlObject) | bound | IntraSpeciesReaction.try_from_element | `sbml-object-identity` |
| `multi::IntraSpeciesReaction::try_into` | method (TryInto) | not bound | - | `standard` |
| `multi::IntraSpeciesReaction::type_id` | method (Any) | not bound | - | `standard` |
| `multi::IntraSpeciesReaction::uncertainties` | method (SBase) | bound | IntraSpeciesReaction.uncertainties | `trait-accessor` |
| `multi::IntraSpeciesReaction::uncertainty` | method (SBase) | bound | IntraSpeciesReaction.uncertainty | `trait-accessor` |
| `multi::IntraSpeciesReaction::upcast` | method (XmlSubtype) | bound | IntraSpeciesReaction.upcast | `subtype-cast` |
| `multi::IntraSpeciesReaction::xml_element` | method (XmlWrapper) | bound | IntraSpeciesReaction.element | `xml-wrapper` |
| `multi::MultiSpeciesType` | struct | bound | MultiSpeciesType | `wrapper-type` |
| `multi::MultiSpeciesType::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `multi::MultiSpeciesType::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | MultiSpeciesType.ELEMENT_NAME | `sbml-object-identity` |
| `multi::MultiSpeciesType::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | MultiSpeciesType.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `multi::MultiSpeciesType::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `multi::MultiSpeciesType::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `multi::MultiSpeciesType::XSI_TYPE` | associatedconstant (SbmlObject) | bound | MultiSpeciesType.XSI_TYPE | `sbml-object-identity` |
| `multi::MultiSpeciesType::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `multi::MultiSpeciesType::annotation` | method (SBase) | bound | MultiSpeciesType.annotation | `trait-accessor` |
| `multi::MultiSpeciesType::borrow` | method (Borrow) | not bound | - | `standard` |
| `multi::MultiSpeciesType::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `multi::MultiSpeciesType::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::MultiSpeciesType::cast_from_super` | method (XmlSubtype) | bound | MultiSpeciesType.cast_from_super | `subtype-cast` |
| `multi::MultiSpeciesType::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::MultiSpeciesType::cbo_term` | method (SBase) | bound | MultiSpeciesType.cbo_term | `trait-accessor` |
| `multi::MultiSpeciesType::changed_maths` | method (SBase) | bound | MultiSpeciesType.changed_maths | `trait-accessor` |
| `multi::MultiSpeciesType::clone` | method (Clone) | not bound | - | `standard` |
| `multi::MultiSpeciesType::clone_from` | method (Clone) | not bound | - | `standard` |
| `multi::MultiSpeciesType::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `multi::MultiSpeciesType::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `multi::MultiSpeciesType::dimensions` | method (SBase) | bound | MultiSpeciesType.dimensions | `trait-accessor` |
| `multi::MultiSpeciesType::element_names` | method (SbmlObject) | bound | MultiSpeciesType.element_names | `sbml-object-identity` |
| `multi::MultiSpeciesType::expected_tag_name` | method (XmlNamedSubtype) | bound | MultiSpeciesType.expected_tag_name | `subtype-cast` |
| `multi::MultiSpeciesType::fmt` | method (Debug) | not bound | - | `standard` |
| `multi::MultiSpeciesType::from` | method (From) | not bound | - | `standard` |
| `multi::MultiSpeciesType::id` | method (SBase) | bound | MultiSpeciesType.id | `trait-accessor` |
| `multi::MultiSpeciesType::indices` | method (SBase) | bound | MultiSpeciesType.indices | `trait-accessor` |
| `multi::MultiSpeciesType::into` | method (Into) | not bound | - | `standard` |
| `multi::MultiSpeciesType::is_element` | method (SbmlObject) | bound | MultiSpeciesType.is_element | `sbml-object-identity` |
| `multi::MultiSpeciesType::matches_element` | method (SbmlObject) | bound | MultiSpeciesType.matches_element | `sbml-object-identity` |
| `multi::MultiSpeciesType::meta_id` | method (SBase) | bound | MultiSpeciesType.meta_id | `trait-accessor` |
| `multi::MultiSpeciesType::name` | method (SBase) | bound | MultiSpeciesType.name | `trait-accessor` |
| `multi::MultiSpeciesType::new` | method | bound | MultiSpeciesType.new | `constructor` |
| `multi::MultiSpeciesType::new_empty` | method | bound | MultiSpeciesType.new_empty | `constructor` |
| `multi::MultiSpeciesType::notes` | method (SBase) | bound | MultiSpeciesType.notes | `trait-accessor` |
| `multi::MultiSpeciesType::replaced_by` | method (SBase) | bound | MultiSpeciesType.replaced_by | `trait-accessor` |
| `multi::MultiSpeciesType::replaced_elements` | method (SBase) | bound | MultiSpeciesType.replaced_elements | `trait-accessor` |
| `multi::MultiSpeciesType::sbml_root` | method (SBase) | bound | MultiSpeciesType.sbml_root | `sbase` |
| `multi::MultiSpeciesType::sbo_term` | method (SBase) | bound | MultiSpeciesType.sbo_term | `trait-accessor` |
| `multi::MultiSpeciesType::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `multi::MultiSpeciesType::try_cast_from_super` | method (XmlSubtype) | bound | MultiSpeciesType.try_cast_from_super | `subtype-cast` |
| `multi::MultiSpeciesType::try_from` | method (TryFrom) | not bound | - | `standard` |
| `multi::MultiSpeciesType::try_from_element` | method (SbmlObject) | bound | MultiSpeciesType.try_from_element | `sbml-object-identity` |
| `multi::MultiSpeciesType::try_into` | method (TryInto) | not bound | - | `standard` |
| `multi::MultiSpeciesType::type_id` | method (Any) | not bound | - | `standard` |
| `multi::MultiSpeciesType::uncertainties` | method (SBase) | bound | MultiSpeciesType.uncertainties | `trait-accessor` |
| `multi::MultiSpeciesType::uncertainty` | method (SBase) | bound | MultiSpeciesType.uncertainty | `trait-accessor` |
| `multi::MultiSpeciesType::upcast` | method (XmlSubtype) | bound | MultiSpeciesType.upcast | `subtype-cast` |
| `multi::MultiSpeciesType::xml_element` | method (XmlWrapper) | bound | MultiSpeciesType.element | `xml-wrapper` |
| `multi::OutwardBindingSite` | struct | bound | OutwardBindingSite | `wrapper-type` |
| `multi::OutwardBindingSite::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `multi::OutwardBindingSite::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | OutwardBindingSite.ELEMENT_NAME | `sbml-object-identity` |
| `multi::OutwardBindingSite::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | OutwardBindingSite.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `multi::OutwardBindingSite::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `multi::OutwardBindingSite::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `multi::OutwardBindingSite::XSI_TYPE` | associatedconstant (SbmlObject) | bound | OutwardBindingSite.XSI_TYPE | `sbml-object-identity` |
| `multi::OutwardBindingSite::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `multi::OutwardBindingSite::annotation` | method (SBase) | bound | OutwardBindingSite.annotation | `trait-accessor` |
| `multi::OutwardBindingSite::binding_status` | method | bound | OutwardBindingSite.binding_status | `property` |
| `multi::OutwardBindingSite::borrow` | method (Borrow) | not bound | - | `standard` |
| `multi::OutwardBindingSite::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `multi::OutwardBindingSite::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::OutwardBindingSite::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::OutwardBindingSite::cbo_term` | method (SBase) | bound | OutwardBindingSite.cbo_term | `trait-accessor` |
| `multi::OutwardBindingSite::changed_maths` | method (SBase) | bound | OutwardBindingSite.changed_maths | `trait-accessor` |
| `multi::OutwardBindingSite::clone` | method (Clone) | not bound | - | `standard` |
| `multi::OutwardBindingSite::clone_from` | method (Clone) | not bound | - | `standard` |
| `multi::OutwardBindingSite::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `multi::OutwardBindingSite::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `multi::OutwardBindingSite::component` | method | bound | OutwardBindingSite.component | `property` |
| `multi::OutwardBindingSite::dimensions` | method (SBase) | bound | OutwardBindingSite.dimensions | `trait-accessor` |
| `multi::OutwardBindingSite::element_names` | method (SbmlObject) | bound | OutwardBindingSite.element_names | `sbml-object-identity` |
| `multi::OutwardBindingSite::fmt` | method (Debug) | not bound | - | `standard` |
| `multi::OutwardBindingSite::from` | method (From) | not bound | - | `standard` |
| `multi::OutwardBindingSite::id` | method | bound | OutwardBindingSite.id | `property` |
| `multi::OutwardBindingSite::indices` | method (SBase) | bound | OutwardBindingSite.indices | `trait-accessor` |
| `multi::OutwardBindingSite::into` | method (Into) | not bound | - | `standard` |
| `multi::OutwardBindingSite::is_element` | method (SbmlObject) | bound | OutwardBindingSite.is_element | `sbml-object-identity` |
| `multi::OutwardBindingSite::matches_element` | method (SbmlObject) | bound | OutwardBindingSite.matches_element | `sbml-object-identity` |
| `multi::OutwardBindingSite::meta_id` | method (SBase) | bound | OutwardBindingSite.meta_id | `trait-accessor` |
| `multi::OutwardBindingSite::name` | method | bound | OutwardBindingSite.name | `property` |
| `multi::OutwardBindingSite::new` | method | bound | OutwardBindingSite.new | `constructor` |
| `multi::OutwardBindingSite::new_empty` | method | bound | OutwardBindingSite.new_empty | `constructor` |
| `multi::OutwardBindingSite::notes` | method (SBase) | bound | OutwardBindingSite.notes | `trait-accessor` |
| `multi::OutwardBindingSite::replaced_by` | method (SBase) | bound | OutwardBindingSite.replaced_by | `trait-accessor` |
| `multi::OutwardBindingSite::replaced_elements` | method (SBase) | bound | OutwardBindingSite.replaced_elements | `trait-accessor` |
| `multi::OutwardBindingSite::sbml_root` | method (SBase) | bound | OutwardBindingSite.sbml_root | `sbase` |
| `multi::OutwardBindingSite::sbo_term` | method (SBase) | bound | OutwardBindingSite.sbo_term | `trait-accessor` |
| `multi::OutwardBindingSite::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `multi::OutwardBindingSite::try_from` | method (TryFrom) | not bound | - | `standard` |
| `multi::OutwardBindingSite::try_from_element` | method (SbmlObject) | bound | OutwardBindingSite.try_from_element | `sbml-object-identity` |
| `multi::OutwardBindingSite::try_into` | method (TryInto) | not bound | - | `standard` |
| `multi::OutwardBindingSite::type_id` | method (Any) | not bound | - | `standard` |
| `multi::OutwardBindingSite::uncertainties` | method (SBase) | bound | OutwardBindingSite.uncertainties | `trait-accessor` |
| `multi::OutwardBindingSite::uncertainty` | method (SBase) | bound | OutwardBindingSite.uncertainty | `trait-accessor` |
| `multi::OutwardBindingSite::xml_element` | method (XmlWrapper) | bound | OutwardBindingSite.element | `xml-wrapper` |
| `multi::PossibleSpeciesFeatureValue` | struct | bound | PossibleSpeciesFeatureValue | `wrapper-type` |
| `multi::PossibleSpeciesFeatureValue::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `multi::PossibleSpeciesFeatureValue::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | PossibleSpeciesFeatureValue.ELEMENT_NAME | `sbml-object-identity` |
| `multi::PossibleSpeciesFeatureValue::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | PossibleSpeciesFeatureValue.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `multi::PossibleSpeciesFeatureValue::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `multi::PossibleSpeciesFeatureValue::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `multi::PossibleSpeciesFeatureValue::XSI_TYPE` | associatedconstant (SbmlObject) | bound | PossibleSpeciesFeatureValue.XSI_TYPE | `sbml-object-identity` |
| `multi::PossibleSpeciesFeatureValue::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `multi::PossibleSpeciesFeatureValue::annotation` | method (SBase) | bound | PossibleSpeciesFeatureValue.annotation | `trait-accessor` |
| `multi::PossibleSpeciesFeatureValue::borrow` | method (Borrow) | not bound | - | `standard` |
| `multi::PossibleSpeciesFeatureValue::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `multi::PossibleSpeciesFeatureValue::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::PossibleSpeciesFeatureValue::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::PossibleSpeciesFeatureValue::cbo_term` | method (SBase) | bound | PossibleSpeciesFeatureValue.cbo_term | `trait-accessor` |
| `multi::PossibleSpeciesFeatureValue::changed_maths` | method (SBase) | bound | PossibleSpeciesFeatureValue.changed_maths | `trait-accessor` |
| `multi::PossibleSpeciesFeatureValue::clone` | method (Clone) | not bound | - | `standard` |
| `multi::PossibleSpeciesFeatureValue::clone_from` | method (Clone) | not bound | - | `standard` |
| `multi::PossibleSpeciesFeatureValue::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `multi::PossibleSpeciesFeatureValue::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `multi::PossibleSpeciesFeatureValue::dimensions` | method (SBase) | bound | PossibleSpeciesFeatureValue.dimensions | `trait-accessor` |
| `multi::PossibleSpeciesFeatureValue::element_names` | method (SbmlObject) | bound | PossibleSpeciesFeatureValue.element_names | `sbml-object-identity` |
| `multi::PossibleSpeciesFeatureValue::fmt` | method (Debug) | not bound | - | `standard` |
| `multi::PossibleSpeciesFeatureValue::from` | method (From) | not bound | - | `standard` |
| `multi::PossibleSpeciesFeatureValue::id` | method | bound | PossibleSpeciesFeatureValue.id | `property` |
| `multi::PossibleSpeciesFeatureValue::indices` | method (SBase) | bound | PossibleSpeciesFeatureValue.indices | `trait-accessor` |
| `multi::PossibleSpeciesFeatureValue::into` | method (Into) | not bound | - | `standard` |
| `multi::PossibleSpeciesFeatureValue::is_element` | method (SbmlObject) | bound | PossibleSpeciesFeatureValue.is_element | `sbml-object-identity` |
| `multi::PossibleSpeciesFeatureValue::matches_element` | method (SbmlObject) | bound | PossibleSpeciesFeatureValue.matches_element | `sbml-object-identity` |
| `multi::PossibleSpeciesFeatureValue::meta_id` | method (SBase) | bound | PossibleSpeciesFeatureValue.meta_id | `trait-accessor` |
| `multi::PossibleSpeciesFeatureValue::name` | method | bound | PossibleSpeciesFeatureValue.name | `property` |
| `multi::PossibleSpeciesFeatureValue::new` | method | bound | PossibleSpeciesFeatureValue.new | `constructor` |
| `multi::PossibleSpeciesFeatureValue::new_empty` | method | bound | PossibleSpeciesFeatureValue.new_empty | `constructor` |
| `multi::PossibleSpeciesFeatureValue::notes` | method (SBase) | bound | PossibleSpeciesFeatureValue.notes | `trait-accessor` |
| `multi::PossibleSpeciesFeatureValue::numeric_value` | method | bound | PossibleSpeciesFeatureValue.numeric_value | `property` |
| `multi::PossibleSpeciesFeatureValue::replaced_by` | method (SBase) | bound | PossibleSpeciesFeatureValue.replaced_by | `trait-accessor` |
| `multi::PossibleSpeciesFeatureValue::replaced_elements` | method (SBase) | bound | PossibleSpeciesFeatureValue.replaced_elements | `trait-accessor` |
| `multi::PossibleSpeciesFeatureValue::sbml_root` | method (SBase) | bound | PossibleSpeciesFeatureValue.sbml_root | `sbase` |
| `multi::PossibleSpeciesFeatureValue::sbo_term` | method (SBase) | bound | PossibleSpeciesFeatureValue.sbo_term | `trait-accessor` |
| `multi::PossibleSpeciesFeatureValue::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `multi::PossibleSpeciesFeatureValue::try_from` | method (TryFrom) | not bound | - | `standard` |
| `multi::PossibleSpeciesFeatureValue::try_from_element` | method (SbmlObject) | bound | PossibleSpeciesFeatureValue.try_from_element | `sbml-object-identity` |
| `multi::PossibleSpeciesFeatureValue::try_into` | method (TryInto) | not bound | - | `standard` |
| `multi::PossibleSpeciesFeatureValue::type_id` | method (Any) | not bound | - | `standard` |
| `multi::PossibleSpeciesFeatureValue::uncertainties` | method (SBase) | bound | PossibleSpeciesFeatureValue.uncertainties | `trait-accessor` |
| `multi::PossibleSpeciesFeatureValue::uncertainty` | method (SBase) | bound | PossibleSpeciesFeatureValue.uncertainty | `trait-accessor` |
| `multi::PossibleSpeciesFeatureValue::xml_element` | method (XmlWrapper) | bound | PossibleSpeciesFeatureValue.element | `xml-wrapper` |
| `multi::Relation` | enum | bound | Relation | `value-enum` |
| `multi::Relation::And` | variant | bound | Relation.AND | `enum-variant` |
| `multi::Relation::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `multi::Relation::Not` | variant | bound | Relation.NOT | `enum-variant` |
| `multi::Relation::Or` | variant | bound | Relation.OR | `enum-variant` |
| `multi::Relation::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `multi::Relation::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `multi::Relation::borrow` | method (Borrow) | not bound | - | `standard` |
| `multi::Relation::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `multi::Relation::clamp` | method (Ord) | not bound | - | `standard` |
| `multi::Relation::clone` | method (Clone) | not bound | - | `standard` |
| `multi::Relation::clone_from` | method (Clone) | not bound | - | `standard` |
| `multi::Relation::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `multi::Relation::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `multi::Relation::cmp` | method (Ord) | not bound | - | `standard` |
| `multi::Relation::eq` | method (PartialEq) | not bound | - | `standard` |
| `multi::Relation::fmt` | method (Debug) | not bound | - | `standard` |
| `multi::Relation::from` | method (From) | not bound | - | `standard` |
| `multi::Relation::ge` | method (PartialOrd) | not bound | - | `standard` |
| `multi::Relation::gt` | method (PartialOrd) | not bound | - | `standard` |
| `multi::Relation::hash` | method (Hash) | not bound | - | `standard` |
| `multi::Relation::hash_slice` | method (Hash) | not bound | - | `standard` |
| `multi::Relation::into` | method (Into) | not bound | - | `standard` |
| `multi::Relation::le` | method (PartialOrd) | not bound | - | `standard` |
| `multi::Relation::lt` | method (PartialOrd) | not bound | - | `standard` |
| `multi::Relation::max` | method (Ord) | not bound | - | `standard` |
| `multi::Relation::min` | method (Ord) | not bound | - | `standard` |
| `multi::Relation::ne` | method (PartialEq) | not bound | - | `standard` |
| `multi::Relation::partial_cmp` | method (PartialOrd) | not bound | - | `standard` |
| `multi::Relation::set` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `multi::Relation::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `multi::Relation::to_string` | method (ToString) | not bound | - | `standard` |
| `multi::Relation::trims_whitespace` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `multi::Relation::try_from` | method (TryFrom) | not bound | - | `standard` |
| `multi::Relation::try_get` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `multi::Relation::try_into` | method (TryInto) | not bound | - | `standard` |
| `multi::Relation::type_id` | method (Any) | not bound | - | `standard` |
| `multi::RepresentationType` | enum | bound | RepresentationType | `value-enum` |
| `multi::RepresentationType::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `multi::RepresentationType::NumericValue` | variant | bound | RepresentationType.NUMERIC_VALUE | `enum-variant` |
| `multi::RepresentationType::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `multi::RepresentationType::Sum` | variant | bound | RepresentationType.SUM | `enum-variant` |
| `multi::RepresentationType::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `multi::RepresentationType::borrow` | method (Borrow) | not bound | - | `standard` |
| `multi::RepresentationType::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `multi::RepresentationType::clamp` | method (Ord) | not bound | - | `standard` |
| `multi::RepresentationType::clone` | method (Clone) | not bound | - | `standard` |
| `multi::RepresentationType::clone_from` | method (Clone) | not bound | - | `standard` |
| `multi::RepresentationType::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `multi::RepresentationType::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `multi::RepresentationType::cmp` | method (Ord) | not bound | - | `standard` |
| `multi::RepresentationType::eq` | method (PartialEq) | not bound | - | `standard` |
| `multi::RepresentationType::fmt` | method (Debug) | not bound | - | `standard` |
| `multi::RepresentationType::from` | method (From) | not bound | - | `standard` |
| `multi::RepresentationType::ge` | method (PartialOrd) | not bound | - | `standard` |
| `multi::RepresentationType::gt` | method (PartialOrd) | not bound | - | `standard` |
| `multi::RepresentationType::hash` | method (Hash) | not bound | - | `standard` |
| `multi::RepresentationType::hash_slice` | method (Hash) | not bound | - | `standard` |
| `multi::RepresentationType::into` | method (Into) | not bound | - | `standard` |
| `multi::RepresentationType::le` | method (PartialOrd) | not bound | - | `standard` |
| `multi::RepresentationType::lt` | method (PartialOrd) | not bound | - | `standard` |
| `multi::RepresentationType::max` | method (Ord) | not bound | - | `standard` |
| `multi::RepresentationType::min` | method (Ord) | not bound | - | `standard` |
| `multi::RepresentationType::ne` | method (PartialEq) | not bound | - | `standard` |
| `multi::RepresentationType::partial_cmp` | method (PartialOrd) | not bound | - | `standard` |
| `multi::RepresentationType::set` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `multi::RepresentationType::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `multi::RepresentationType::to_string` | method (ToString) | not bound | - | `standard` |
| `multi::RepresentationType::trims_whitespace` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `multi::RepresentationType::try_from` | method (TryFrom) | not bound | - | `standard` |
| `multi::RepresentationType::try_get` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `multi::RepresentationType::try_into` | method (TryInto) | not bound | - | `standard` |
| `multi::RepresentationType::type_id` | method (Any) | not bound | - | `standard` |
| `multi::SpeciesFeature` | struct | bound | SpeciesFeature | `wrapper-type` |
| `multi::SpeciesFeature::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `multi::SpeciesFeature::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | SpeciesFeature.ELEMENT_NAME | `sbml-object-identity` |
| `multi::SpeciesFeature::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | SpeciesFeature.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `multi::SpeciesFeature::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `multi::SpeciesFeature::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesFeature::XSI_TYPE` | associatedconstant (SbmlObject) | bound | SpeciesFeature.XSI_TYPE | `sbml-object-identity` |
| `multi::SpeciesFeature::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `multi::SpeciesFeature::annotation` | method (SBase) | bound | SpeciesFeature.annotation | `trait-accessor` |
| `multi::SpeciesFeature::borrow` | method (Borrow) | not bound | - | `standard` |
| `multi::SpeciesFeature::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `multi::SpeciesFeature::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::SpeciesFeature::cast_from_super` | method (XmlSubtype) | bound | SpeciesFeature.cast_from_super | `subtype-cast` |
| `multi::SpeciesFeature::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::SpeciesFeature::cbo_term` | method (SBase) | bound | SpeciesFeature.cbo_term | `trait-accessor` |
| `multi::SpeciesFeature::changed_maths` | method (SBase) | bound | SpeciesFeature.changed_maths | `trait-accessor` |
| `multi::SpeciesFeature::clone` | method (Clone) | not bound | - | `standard` |
| `multi::SpeciesFeature::clone_from` | method (Clone) | not bound | - | `standard` |
| `multi::SpeciesFeature::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesFeature::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `multi::SpeciesFeature::component` | method | bound | SpeciesFeature.component | `property` |
| `multi::SpeciesFeature::dimensions` | method (SBase) | bound | SpeciesFeature.dimensions | `trait-accessor` |
| `multi::SpeciesFeature::element_names` | method (SbmlObject) | bound | SpeciesFeature.element_names | `sbml-object-identity` |
| `multi::SpeciesFeature::expected_tag_name` | method (XmlNamedSubtype) | bound | SpeciesFeature.expected_tag_name | `subtype-cast` |
| `multi::SpeciesFeature::fmt` | method (Debug) | not bound | - | `standard` |
| `multi::SpeciesFeature::from` | method (From) | not bound | - | `standard` |
| `multi::SpeciesFeature::id` | method | bound | SpeciesFeature.id | `property` |
| `multi::SpeciesFeature::indices` | method (SBase) | bound | SpeciesFeature.indices | `trait-accessor` |
| `multi::SpeciesFeature::into` | method (Into) | not bound | - | `standard` |
| `multi::SpeciesFeature::is_element` | method (SbmlObject) | bound | SpeciesFeature.is_element | `sbml-object-identity` |
| `multi::SpeciesFeature::matches_element` | method (SbmlObject) | bound | SpeciesFeature.matches_element | `sbml-object-identity` |
| `multi::SpeciesFeature::meta_id` | method (SBase) | bound | SpeciesFeature.meta_id | `trait-accessor` |
| `multi::SpeciesFeature::name` | method | bound | SpeciesFeature.name | `property` |
| `multi::SpeciesFeature::new` | method | bound | SpeciesFeature.new | `constructor` |
| `multi::SpeciesFeature::new_empty` | method | bound | SpeciesFeature.new_empty | `constructor` |
| `multi::SpeciesFeature::notes` | method (SBase) | bound | SpeciesFeature.notes | `trait-accessor` |
| `multi::SpeciesFeature::occur` | method | bound | SpeciesFeature.occur | `property` |
| `multi::SpeciesFeature::replaced_by` | method (SBase) | bound | SpeciesFeature.replaced_by | `trait-accessor` |
| `multi::SpeciesFeature::replaced_elements` | method (SBase) | bound | SpeciesFeature.replaced_elements | `trait-accessor` |
| `multi::SpeciesFeature::sbml_root` | method (SBase) | bound | SpeciesFeature.sbml_root | `sbase` |
| `multi::SpeciesFeature::sbo_term` | method (SBase) | bound | SpeciesFeature.sbo_term | `trait-accessor` |
| `multi::SpeciesFeature::species_feature_type` | method | bound | SpeciesFeature.species_feature_type | `property` |
| `multi::SpeciesFeature::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesFeature::try_cast_from_super` | method (XmlSubtype) | bound | SpeciesFeature.try_cast_from_super | `subtype-cast` |
| `multi::SpeciesFeature::try_from` | method (TryFrom) | not bound | - | `standard` |
| `multi::SpeciesFeature::try_from_element` | method (SbmlObject) | bound | SpeciesFeature.try_from_element | `sbml-object-identity` |
| `multi::SpeciesFeature::try_into` | method (TryInto) | not bound | - | `standard` |
| `multi::SpeciesFeature::type_id` | method (Any) | not bound | - | `standard` |
| `multi::SpeciesFeature::uncertainties` | method (SBase) | bound | SpeciesFeature.uncertainties | `trait-accessor` |
| `multi::SpeciesFeature::uncertainty` | method (SBase) | bound | SpeciesFeature.uncertainty | `trait-accessor` |
| `multi::SpeciesFeature::upcast` | method (XmlSubtype) | bound | SpeciesFeature.upcast | `subtype-cast` |
| `multi::SpeciesFeature::values` | method | bound | SpeciesFeature.values; SpeciesFeature.create_values | `child` |
| `multi::SpeciesFeature::xml_element` | method (XmlWrapper) | bound | SpeciesFeature.element | `xml-wrapper` |
| `multi::SpeciesFeatureType` | struct | bound | SpeciesFeatureType | `wrapper-type` |
| `multi::SpeciesFeatureType::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `multi::SpeciesFeatureType::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | SpeciesFeatureType.ELEMENT_NAME | `sbml-object-identity` |
| `multi::SpeciesFeatureType::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | SpeciesFeatureType.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `multi::SpeciesFeatureType::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `multi::SpeciesFeatureType::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesFeatureType::XSI_TYPE` | associatedconstant (SbmlObject) | bound | SpeciesFeatureType.XSI_TYPE | `sbml-object-identity` |
| `multi::SpeciesFeatureType::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `multi::SpeciesFeatureType::annotation` | method (SBase) | bound | SpeciesFeatureType.annotation | `trait-accessor` |
| `multi::SpeciesFeatureType::borrow` | method (Borrow) | not bound | - | `standard` |
| `multi::SpeciesFeatureType::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `multi::SpeciesFeatureType::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::SpeciesFeatureType::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::SpeciesFeatureType::cbo_term` | method (SBase) | bound | SpeciesFeatureType.cbo_term | `trait-accessor` |
| `multi::SpeciesFeatureType::changed_maths` | method (SBase) | bound | SpeciesFeatureType.changed_maths | `trait-accessor` |
| `multi::SpeciesFeatureType::clone` | method (Clone) | not bound | - | `standard` |
| `multi::SpeciesFeatureType::clone_from` | method (Clone) | not bound | - | `standard` |
| `multi::SpeciesFeatureType::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesFeatureType::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `multi::SpeciesFeatureType::dimensions` | method (SBase) | bound | SpeciesFeatureType.dimensions | `trait-accessor` |
| `multi::SpeciesFeatureType::element_names` | method (SbmlObject) | bound | SpeciesFeatureType.element_names | `sbml-object-identity` |
| `multi::SpeciesFeatureType::fmt` | method (Debug) | not bound | - | `standard` |
| `multi::SpeciesFeatureType::from` | method (From) | not bound | - | `standard` |
| `multi::SpeciesFeatureType::id` | method | bound | SpeciesFeatureType.id | `property` |
| `multi::SpeciesFeatureType::indices` | method (SBase) | bound | SpeciesFeatureType.indices | `trait-accessor` |
| `multi::SpeciesFeatureType::into` | method (Into) | not bound | - | `standard` |
| `multi::SpeciesFeatureType::is_element` | method (SbmlObject) | bound | SpeciesFeatureType.is_element | `sbml-object-identity` |
| `multi::SpeciesFeatureType::matches_element` | method (SbmlObject) | bound | SpeciesFeatureType.matches_element | `sbml-object-identity` |
| `multi::SpeciesFeatureType::meta_id` | method (SBase) | bound | SpeciesFeatureType.meta_id | `trait-accessor` |
| `multi::SpeciesFeatureType::name` | method | bound | SpeciesFeatureType.name | `property` |
| `multi::SpeciesFeatureType::new` | method | bound | SpeciesFeatureType.new | `constructor` |
| `multi::SpeciesFeatureType::new_empty` | method | bound | SpeciesFeatureType.new_empty | `constructor` |
| `multi::SpeciesFeatureType::notes` | method (SBase) | bound | SpeciesFeatureType.notes | `trait-accessor` |
| `multi::SpeciesFeatureType::occur` | method | bound | SpeciesFeatureType.occur | `property` |
| `multi::SpeciesFeatureType::possible_species_feature_values` | method | bound | SpeciesFeatureType.possible_species_feature_values; SpeciesFeatureType.create_possible_species_feature_values | `child` |
| `multi::SpeciesFeatureType::replaced_by` | method (SBase) | bound | SpeciesFeatureType.replaced_by | `trait-accessor` |
| `multi::SpeciesFeatureType::replaced_elements` | method (SBase) | bound | SpeciesFeatureType.replaced_elements | `trait-accessor` |
| `multi::SpeciesFeatureType::sbml_root` | method (SBase) | bound | SpeciesFeatureType.sbml_root | `sbase` |
| `multi::SpeciesFeatureType::sbo_term` | method (SBase) | bound | SpeciesFeatureType.sbo_term | `trait-accessor` |
| `multi::SpeciesFeatureType::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesFeatureType::try_from` | method (TryFrom) | not bound | - | `standard` |
| `multi::SpeciesFeatureType::try_from_element` | method (SbmlObject) | bound | SpeciesFeatureType.try_from_element | `sbml-object-identity` |
| `multi::SpeciesFeatureType::try_into` | method (TryInto) | not bound | - | `standard` |
| `multi::SpeciesFeatureType::type_id` | method (Any) | not bound | - | `standard` |
| `multi::SpeciesFeatureType::uncertainties` | method (SBase) | bound | SpeciesFeatureType.uncertainties | `trait-accessor` |
| `multi::SpeciesFeatureType::uncertainty` | method (SBase) | bound | SpeciesFeatureType.uncertainty | `trait-accessor` |
| `multi::SpeciesFeatureType::xml_element` | method (XmlWrapper) | bound | SpeciesFeatureType.element | `xml-wrapper` |
| `multi::SpeciesFeatureValue` | struct | bound | SpeciesFeatureValue | `wrapper-type` |
| `multi::SpeciesFeatureValue::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `multi::SpeciesFeatureValue::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | SpeciesFeatureValue.ELEMENT_NAME | `sbml-object-identity` |
| `multi::SpeciesFeatureValue::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | SpeciesFeatureValue.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `multi::SpeciesFeatureValue::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `multi::SpeciesFeatureValue::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesFeatureValue::XSI_TYPE` | associatedconstant (SbmlObject) | bound | SpeciesFeatureValue.XSI_TYPE | `sbml-object-identity` |
| `multi::SpeciesFeatureValue::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `multi::SpeciesFeatureValue::annotation` | method (SBase) | bound | SpeciesFeatureValue.annotation | `trait-accessor` |
| `multi::SpeciesFeatureValue::borrow` | method (Borrow) | not bound | - | `standard` |
| `multi::SpeciesFeatureValue::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `multi::SpeciesFeatureValue::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::SpeciesFeatureValue::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::SpeciesFeatureValue::cbo_term` | method (SBase) | bound | SpeciesFeatureValue.cbo_term | `trait-accessor` |
| `multi::SpeciesFeatureValue::changed_maths` | method (SBase) | bound | SpeciesFeatureValue.changed_maths | `trait-accessor` |
| `multi::SpeciesFeatureValue::clone` | method (Clone) | not bound | - | `standard` |
| `multi::SpeciesFeatureValue::clone_from` | method (Clone) | not bound | - | `standard` |
| `multi::SpeciesFeatureValue::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesFeatureValue::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `multi::SpeciesFeatureValue::dimensions` | method (SBase) | bound | SpeciesFeatureValue.dimensions | `trait-accessor` |
| `multi::SpeciesFeatureValue::element_names` | method (SbmlObject) | bound | SpeciesFeatureValue.element_names | `sbml-object-identity` |
| `multi::SpeciesFeatureValue::fmt` | method (Debug) | not bound | - | `standard` |
| `multi::SpeciesFeatureValue::from` | method (From) | not bound | - | `standard` |
| `multi::SpeciesFeatureValue::id` | method (SBase) | bound | SpeciesFeatureValue.id | `trait-accessor` |
| `multi::SpeciesFeatureValue::indices` | method (SBase) | bound | SpeciesFeatureValue.indices | `trait-accessor` |
| `multi::SpeciesFeatureValue::into` | method (Into) | not bound | - | `standard` |
| `multi::SpeciesFeatureValue::is_element` | method (SbmlObject) | bound | SpeciesFeatureValue.is_element | `sbml-object-identity` |
| `multi::SpeciesFeatureValue::matches_element` | method (SbmlObject) | bound | SpeciesFeatureValue.matches_element | `sbml-object-identity` |
| `multi::SpeciesFeatureValue::meta_id` | method (SBase) | bound | SpeciesFeatureValue.meta_id | `trait-accessor` |
| `multi::SpeciesFeatureValue::name` | method (SBase) | bound | SpeciesFeatureValue.name | `trait-accessor` |
| `multi::SpeciesFeatureValue::new` | method | bound | SpeciesFeatureValue.new | `constructor` |
| `multi::SpeciesFeatureValue::new_empty` | method | bound | SpeciesFeatureValue.new_empty | `constructor` |
| `multi::SpeciesFeatureValue::notes` | method (SBase) | bound | SpeciesFeatureValue.notes | `trait-accessor` |
| `multi::SpeciesFeatureValue::replaced_by` | method (SBase) | bound | SpeciesFeatureValue.replaced_by | `trait-accessor` |
| `multi::SpeciesFeatureValue::replaced_elements` | method (SBase) | bound | SpeciesFeatureValue.replaced_elements | `trait-accessor` |
| `multi::SpeciesFeatureValue::sbml_root` | method (SBase) | bound | SpeciesFeatureValue.sbml_root | `sbase` |
| `multi::SpeciesFeatureValue::sbo_term` | method (SBase) | bound | SpeciesFeatureValue.sbo_term | `trait-accessor` |
| `multi::SpeciesFeatureValue::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesFeatureValue::try_from` | method (TryFrom) | not bound | - | `standard` |
| `multi::SpeciesFeatureValue::try_from_element` | method (SbmlObject) | bound | SpeciesFeatureValue.try_from_element | `sbml-object-identity` |
| `multi::SpeciesFeatureValue::try_into` | method (TryInto) | not bound | - | `standard` |
| `multi::SpeciesFeatureValue::type_id` | method (Any) | not bound | - | `standard` |
| `multi::SpeciesFeatureValue::uncertainties` | method (SBase) | bound | SpeciesFeatureValue.uncertainties | `trait-accessor` |
| `multi::SpeciesFeatureValue::uncertainty` | method (SBase) | bound | SpeciesFeatureValue.uncertainty | `trait-accessor` |
| `multi::SpeciesFeatureValue::value` | method | bound | SpeciesFeatureValue.value | `property` |
| `multi::SpeciesFeatureValue::xml_element` | method (XmlWrapper) | bound | SpeciesFeatureValue.element | `xml-wrapper` |
| `multi::SpeciesType` | struct | bound | SpeciesType | `wrapper-type` |
| `multi::SpeciesType::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `multi::SpeciesType::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | SpeciesType.ELEMENT_NAME | `sbml-object-identity` |
| `multi::SpeciesType::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | SpeciesType.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `multi::SpeciesType::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `multi::SpeciesType::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesType::XSI_TYPE` | associatedconstant (SbmlObject) | bound | SpeciesType.XSI_TYPE | `sbml-object-identity` |
| `multi::SpeciesType::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `multi::SpeciesType::annotation` | method (SBase) | bound | SpeciesType.annotation | `trait-accessor` |
| `multi::SpeciesType::borrow` | method (Borrow) | not bound | - | `standard` |
| `multi::SpeciesType::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `multi::SpeciesType::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::SpeciesType::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::SpeciesType::cbo_term` | method (SBase) | bound | SpeciesType.cbo_term | `trait-accessor` |
| `multi::SpeciesType::changed_maths` | method (SBase) | bound | SpeciesType.changed_maths | `trait-accessor` |
| `multi::SpeciesType::clone` | method (Clone) | not bound | - | `standard` |
| `multi::SpeciesType::clone_from` | method (Clone) | not bound | - | `standard` |
| `multi::SpeciesType::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesType::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `multi::SpeciesType::compartment` | method | bound | SpeciesType.compartment | `property` |
| `multi::SpeciesType::dimensions` | method (SBase) | bound | SpeciesType.dimensions | `trait-accessor` |
| `multi::SpeciesType::downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `multi::SpeciesType::element_names` | method (SbmlObject) | bound | SpeciesType.element_names | `sbml-object-identity` |
| `multi::SpeciesType::expected_tag_name` | method (XmlNamedSubtype) | not bound | - | `blanket-listing` |
| `multi::SpeciesType::fmt` | method (Debug) | not bound | - | `standard` |
| `multi::SpeciesType::from` | method (From) | not bound | - | `standard` |
| `multi::SpeciesType::id` | method | bound | SpeciesType.id | `property` |
| `multi::SpeciesType::in_species_type_bonds` | method | bound | SpeciesType.in_species_type_bonds; SpeciesType.create_in_species_type_bonds | `child` |
| `multi::SpeciesType::indices` | method (SBase) | bound | SpeciesType.indices | `trait-accessor` |
| `multi::SpeciesType::into` | method (Into) | not bound | - | `standard` |
| `multi::SpeciesType::is_element` | method (SbmlObject) | bound | SpeciesType.is_element | `sbml-object-identity` |
| `multi::SpeciesType::is_instance` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `multi::SpeciesType::matches_element` | method (SbmlObject) | bound | SpeciesType.matches_element | `sbml-object-identity` |
| `multi::SpeciesType::meta_id` | method (SBase) | bound | SpeciesType.meta_id | `trait-accessor` |
| `multi::SpeciesType::name` | method | bound | SpeciesType.name | `property` |
| `multi::SpeciesType::notes` | method (SBase) | bound | SpeciesType.notes | `trait-accessor` |
| `multi::SpeciesType::replaced_by` | method (SBase) | bound | SpeciesType.replaced_by | `trait-accessor` |
| `multi::SpeciesType::replaced_elements` | method (SBase) | bound | SpeciesType.replaced_elements | `trait-accessor` |
| `multi::SpeciesType::sbml_root` | method (SBase) | bound | SpeciesType.sbml_root | `sbase` |
| `multi::SpeciesType::sbo_term` | method (SBase) | bound | SpeciesType.sbo_term | `trait-accessor` |
| `multi::SpeciesType::species_feature_types` | method | bound | SpeciesType.species_feature_types; SpeciesType.create_species_feature_types | `child` |
| `multi::SpeciesType::species_type_component_indexes` | method | bound | SpeciesType.species_type_component_indexes; SpeciesType.create_species_type_component_indexes | `child` |
| `multi::SpeciesType::species_type_instances` | method | bound | SpeciesType.species_type_instances; SpeciesType.create_species_type_instances | `child` |
| `multi::SpeciesType::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesType::try_downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `multi::SpeciesType::try_from` | method (TryFrom) | not bound | - | `standard` |
| `multi::SpeciesType::try_from_element` | method (SbmlObject) | bound | SpeciesType.try_from_element | `sbml-object-identity` |
| `multi::SpeciesType::try_into` | method (TryInto) | not bound | - | `standard` |
| `multi::SpeciesType::type_id` | method (Any) | not bound | - | `standard` |
| `multi::SpeciesType::uncertainties` | method (SBase) | bound | SpeciesType.uncertainties | `trait-accessor` |
| `multi::SpeciesType::uncertainty` | method (SBase) | bound | SpeciesType.uncertainty | `trait-accessor` |
| `multi::SpeciesType::xml_element` | method (XmlWrapper) | bound | SpeciesType.element | `xml-wrapper` |
| `multi::SpeciesTypeComponentIndex` | struct | bound | SpeciesTypeComponentIndex | `wrapper-type` |
| `multi::SpeciesTypeComponentIndex::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `multi::SpeciesTypeComponentIndex::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | SpeciesTypeComponentIndex.ELEMENT_NAME | `sbml-object-identity` |
| `multi::SpeciesTypeComponentIndex::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | SpeciesTypeComponentIndex.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `multi::SpeciesTypeComponentIndex::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentIndex::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentIndex::XSI_TYPE` | associatedconstant (SbmlObject) | bound | SpeciesTypeComponentIndex.XSI_TYPE | `sbml-object-identity` |
| `multi::SpeciesTypeComponentIndex::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentIndex::annotation` | method (SBase) | bound | SpeciesTypeComponentIndex.annotation | `trait-accessor` |
| `multi::SpeciesTypeComponentIndex::borrow` | method (Borrow) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentIndex::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentIndex::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::SpeciesTypeComponentIndex::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::SpeciesTypeComponentIndex::cbo_term` | method (SBase) | bound | SpeciesTypeComponentIndex.cbo_term | `trait-accessor` |
| `multi::SpeciesTypeComponentIndex::changed_maths` | method (SBase) | bound | SpeciesTypeComponentIndex.changed_maths | `trait-accessor` |
| `multi::SpeciesTypeComponentIndex::clone` | method (Clone) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentIndex::clone_from` | method (Clone) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentIndex::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentIndex::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentIndex::component` | method | bound | SpeciesTypeComponentIndex.component | `property` |
| `multi::SpeciesTypeComponentIndex::dimensions` | method (SBase) | bound | SpeciesTypeComponentIndex.dimensions | `trait-accessor` |
| `multi::SpeciesTypeComponentIndex::element_names` | method (SbmlObject) | bound | SpeciesTypeComponentIndex.element_names | `sbml-object-identity` |
| `multi::SpeciesTypeComponentIndex::fmt` | method (Debug) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentIndex::from` | method (From) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentIndex::id` | method | bound | SpeciesTypeComponentIndex.id | `property` |
| `multi::SpeciesTypeComponentIndex::identifying_parent` | method | bound | SpeciesTypeComponentIndex.identifying_parent | `property` |
| `multi::SpeciesTypeComponentIndex::indices` | method (SBase) | bound | SpeciesTypeComponentIndex.indices | `trait-accessor` |
| `multi::SpeciesTypeComponentIndex::into` | method (Into) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentIndex::is_element` | method (SbmlObject) | bound | SpeciesTypeComponentIndex.is_element | `sbml-object-identity` |
| `multi::SpeciesTypeComponentIndex::matches_element` | method (SbmlObject) | bound | SpeciesTypeComponentIndex.matches_element | `sbml-object-identity` |
| `multi::SpeciesTypeComponentIndex::meta_id` | method (SBase) | bound | SpeciesTypeComponentIndex.meta_id | `trait-accessor` |
| `multi::SpeciesTypeComponentIndex::name` | method | bound | SpeciesTypeComponentIndex.name | `property` |
| `multi::SpeciesTypeComponentIndex::new` | method | bound | SpeciesTypeComponentIndex.new | `constructor` |
| `multi::SpeciesTypeComponentIndex::new_empty` | method | bound | SpeciesTypeComponentIndex.new_empty | `constructor` |
| `multi::SpeciesTypeComponentIndex::notes` | method (SBase) | bound | SpeciesTypeComponentIndex.notes | `trait-accessor` |
| `multi::SpeciesTypeComponentIndex::replaced_by` | method (SBase) | bound | SpeciesTypeComponentIndex.replaced_by | `trait-accessor` |
| `multi::SpeciesTypeComponentIndex::replaced_elements` | method (SBase) | bound | SpeciesTypeComponentIndex.replaced_elements | `trait-accessor` |
| `multi::SpeciesTypeComponentIndex::sbml_root` | method (SBase) | bound | SpeciesTypeComponentIndex.sbml_root | `sbase` |
| `multi::SpeciesTypeComponentIndex::sbo_term` | method (SBase) | bound | SpeciesTypeComponentIndex.sbo_term | `trait-accessor` |
| `multi::SpeciesTypeComponentIndex::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentIndex::try_from` | method (TryFrom) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentIndex::try_from_element` | method (SbmlObject) | bound | SpeciesTypeComponentIndex.try_from_element | `sbml-object-identity` |
| `multi::SpeciesTypeComponentIndex::try_into` | method (TryInto) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentIndex::type_id` | method (Any) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentIndex::uncertainties` | method (SBase) | bound | SpeciesTypeComponentIndex.uncertainties | `trait-accessor` |
| `multi::SpeciesTypeComponentIndex::uncertainty` | method (SBase) | bound | SpeciesTypeComponentIndex.uncertainty | `trait-accessor` |
| `multi::SpeciesTypeComponentIndex::xml_element` | method (XmlWrapper) | bound | SpeciesTypeComponentIndex.element | `xml-wrapper` |
| `multi::SpeciesTypeComponentMapInProduct` | struct | bound | SpeciesTypeComponentMapInProduct | `wrapper-type` |
| `multi::SpeciesTypeComponentMapInProduct::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `multi::SpeciesTypeComponentMapInProduct::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | SpeciesTypeComponentMapInProduct.ELEMENT_NAME | `sbml-object-identity` |
| `multi::SpeciesTypeComponentMapInProduct::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | SpeciesTypeComponentMapInProduct.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `multi::SpeciesTypeComponentMapInProduct::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentMapInProduct::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentMapInProduct::XSI_TYPE` | associatedconstant (SbmlObject) | bound | SpeciesTypeComponentMapInProduct.XSI_TYPE | `sbml-object-identity` |
| `multi::SpeciesTypeComponentMapInProduct::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentMapInProduct::annotation` | method (SBase) | bound | SpeciesTypeComponentMapInProduct.annotation | `trait-accessor` |
| `multi::SpeciesTypeComponentMapInProduct::borrow` | method (Borrow) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentMapInProduct::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentMapInProduct::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::SpeciesTypeComponentMapInProduct::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::SpeciesTypeComponentMapInProduct::cbo_term` | method (SBase) | bound | SpeciesTypeComponentMapInProduct.cbo_term | `trait-accessor` |
| `multi::SpeciesTypeComponentMapInProduct::changed_maths` | method (SBase) | bound | SpeciesTypeComponentMapInProduct.changed_maths | `trait-accessor` |
| `multi::SpeciesTypeComponentMapInProduct::clone` | method (Clone) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentMapInProduct::clone_from` | method (Clone) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentMapInProduct::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentMapInProduct::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentMapInProduct::dimensions` | method (SBase) | bound | SpeciesTypeComponentMapInProduct.dimensions | `trait-accessor` |
| `multi::SpeciesTypeComponentMapInProduct::element_names` | method (SbmlObject) | bound | SpeciesTypeComponentMapInProduct.element_names | `sbml-object-identity` |
| `multi::SpeciesTypeComponentMapInProduct::fmt` | method (Debug) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentMapInProduct::from` | method (From) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentMapInProduct::id` | method | bound | SpeciesTypeComponentMapInProduct.id | `property` |
| `multi::SpeciesTypeComponentMapInProduct::indices` | method (SBase) | bound | SpeciesTypeComponentMapInProduct.indices | `trait-accessor` |
| `multi::SpeciesTypeComponentMapInProduct::into` | method (Into) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentMapInProduct::is_element` | method (SbmlObject) | bound | SpeciesTypeComponentMapInProduct.is_element | `sbml-object-identity` |
| `multi::SpeciesTypeComponentMapInProduct::matches_element` | method (SbmlObject) | bound | SpeciesTypeComponentMapInProduct.matches_element | `sbml-object-identity` |
| `multi::SpeciesTypeComponentMapInProduct::meta_id` | method (SBase) | bound | SpeciesTypeComponentMapInProduct.meta_id | `trait-accessor` |
| `multi::SpeciesTypeComponentMapInProduct::name` | method | bound | SpeciesTypeComponentMapInProduct.name | `property` |
| `multi::SpeciesTypeComponentMapInProduct::new` | method | bound | SpeciesTypeComponentMapInProduct.new | `constructor` |
| `multi::SpeciesTypeComponentMapInProduct::new_empty` | method | bound | SpeciesTypeComponentMapInProduct.new_empty | `constructor` |
| `multi::SpeciesTypeComponentMapInProduct::notes` | method (SBase) | bound | SpeciesTypeComponentMapInProduct.notes | `trait-accessor` |
| `multi::SpeciesTypeComponentMapInProduct::product_component` | method | bound | SpeciesTypeComponentMapInProduct.product_component | `property` |
| `multi::SpeciesTypeComponentMapInProduct::reactant` | method | bound | SpeciesTypeComponentMapInProduct.reactant | `property` |
| `multi::SpeciesTypeComponentMapInProduct::reactant_component` | method | bound | SpeciesTypeComponentMapInProduct.reactant_component | `property` |
| `multi::SpeciesTypeComponentMapInProduct::replaced_by` | method (SBase) | bound | SpeciesTypeComponentMapInProduct.replaced_by | `trait-accessor` |
| `multi::SpeciesTypeComponentMapInProduct::replaced_elements` | method (SBase) | bound | SpeciesTypeComponentMapInProduct.replaced_elements | `trait-accessor` |
| `multi::SpeciesTypeComponentMapInProduct::sbml_root` | method (SBase) | bound | SpeciesTypeComponentMapInProduct.sbml_root | `sbase` |
| `multi::SpeciesTypeComponentMapInProduct::sbo_term` | method (SBase) | bound | SpeciesTypeComponentMapInProduct.sbo_term | `trait-accessor` |
| `multi::SpeciesTypeComponentMapInProduct::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentMapInProduct::try_from` | method (TryFrom) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentMapInProduct::try_from_element` | method (SbmlObject) | bound | SpeciesTypeComponentMapInProduct.try_from_element | `sbml-object-identity` |
| `multi::SpeciesTypeComponentMapInProduct::try_into` | method (TryInto) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentMapInProduct::type_id` | method (Any) | not bound | - | `standard` |
| `multi::SpeciesTypeComponentMapInProduct::uncertainties` | method (SBase) | bound | SpeciesTypeComponentMapInProduct.uncertainties | `trait-accessor` |
| `multi::SpeciesTypeComponentMapInProduct::uncertainty` | method (SBase) | bound | SpeciesTypeComponentMapInProduct.uncertainty | `trait-accessor` |
| `multi::SpeciesTypeComponentMapInProduct::xml_element` | method (XmlWrapper) | bound | SpeciesTypeComponentMapInProduct.element | `xml-wrapper` |
| `multi::SpeciesTypeInstance` | struct | bound | SpeciesTypeInstance | `wrapper-type` |
| `multi::SpeciesTypeInstance::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `multi::SpeciesTypeInstance::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | SpeciesTypeInstance.ELEMENT_NAME | `sbml-object-identity` |
| `multi::SpeciesTypeInstance::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | SpeciesTypeInstance.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `multi::SpeciesTypeInstance::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `multi::SpeciesTypeInstance::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesTypeInstance::XSI_TYPE` | associatedconstant (SbmlObject) | bound | SpeciesTypeInstance.XSI_TYPE | `sbml-object-identity` |
| `multi::SpeciesTypeInstance::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `multi::SpeciesTypeInstance::annotation` | method (SBase) | bound | SpeciesTypeInstance.annotation | `trait-accessor` |
| `multi::SpeciesTypeInstance::borrow` | method (Borrow) | not bound | - | `standard` |
| `multi::SpeciesTypeInstance::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `multi::SpeciesTypeInstance::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::SpeciesTypeInstance::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::SpeciesTypeInstance::cbo_term` | method (SBase) | bound | SpeciesTypeInstance.cbo_term | `trait-accessor` |
| `multi::SpeciesTypeInstance::changed_maths` | method (SBase) | bound | SpeciesTypeInstance.changed_maths | `trait-accessor` |
| `multi::SpeciesTypeInstance::clone` | method (Clone) | not bound | - | `standard` |
| `multi::SpeciesTypeInstance::clone_from` | method (Clone) | not bound | - | `standard` |
| `multi::SpeciesTypeInstance::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesTypeInstance::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `multi::SpeciesTypeInstance::compartment_reference` | method | bound | SpeciesTypeInstance.compartment_reference | `property` |
| `multi::SpeciesTypeInstance::dimensions` | method (SBase) | bound | SpeciesTypeInstance.dimensions | `trait-accessor` |
| `multi::SpeciesTypeInstance::element_names` | method (SbmlObject) | bound | SpeciesTypeInstance.element_names | `sbml-object-identity` |
| `multi::SpeciesTypeInstance::fmt` | method (Debug) | not bound | - | `standard` |
| `multi::SpeciesTypeInstance::from` | method (From) | not bound | - | `standard` |
| `multi::SpeciesTypeInstance::id` | method | bound | SpeciesTypeInstance.id | `property` |
| `multi::SpeciesTypeInstance::indices` | method (SBase) | bound | SpeciesTypeInstance.indices | `trait-accessor` |
| `multi::SpeciesTypeInstance::into` | method (Into) | not bound | - | `standard` |
| `multi::SpeciesTypeInstance::is_element` | method (SbmlObject) | bound | SpeciesTypeInstance.is_element | `sbml-object-identity` |
| `multi::SpeciesTypeInstance::matches_element` | method (SbmlObject) | bound | SpeciesTypeInstance.matches_element | `sbml-object-identity` |
| `multi::SpeciesTypeInstance::meta_id` | method (SBase) | bound | SpeciesTypeInstance.meta_id | `trait-accessor` |
| `multi::SpeciesTypeInstance::name` | method | bound | SpeciesTypeInstance.name | `property` |
| `multi::SpeciesTypeInstance::new` | method | bound | SpeciesTypeInstance.new | `constructor` |
| `multi::SpeciesTypeInstance::new_empty` | method | bound | SpeciesTypeInstance.new_empty | `constructor` |
| `multi::SpeciesTypeInstance::notes` | method (SBase) | bound | SpeciesTypeInstance.notes | `trait-accessor` |
| `multi::SpeciesTypeInstance::replaced_by` | method (SBase) | bound | SpeciesTypeInstance.replaced_by | `trait-accessor` |
| `multi::SpeciesTypeInstance::replaced_elements` | method (SBase) | bound | SpeciesTypeInstance.replaced_elements | `trait-accessor` |
| `multi::SpeciesTypeInstance::sbml_root` | method (SBase) | bound | SpeciesTypeInstance.sbml_root | `sbase` |
| `multi::SpeciesTypeInstance::sbo_term` | method (SBase) | bound | SpeciesTypeInstance.sbo_term | `trait-accessor` |
| `multi::SpeciesTypeInstance::species_type` | method | bound | SpeciesTypeInstance.species_type | `property` |
| `multi::SpeciesTypeInstance::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `multi::SpeciesTypeInstance::try_from` | method (TryFrom) | not bound | - | `standard` |
| `multi::SpeciesTypeInstance::try_from_element` | method (SbmlObject) | bound | SpeciesTypeInstance.try_from_element | `sbml-object-identity` |
| `multi::SpeciesTypeInstance::try_into` | method (TryInto) | not bound | - | `standard` |
| `multi::SpeciesTypeInstance::type_id` | method (Any) | not bound | - | `standard` |
| `multi::SpeciesTypeInstance::uncertainties` | method (SBase) | bound | SpeciesTypeInstance.uncertainties | `trait-accessor` |
| `multi::SpeciesTypeInstance::uncertainty` | method (SBase) | bound | SpeciesTypeInstance.uncertainty | `trait-accessor` |
| `multi::SpeciesTypeInstance::xml_element` | method (XmlWrapper) | bound | SpeciesTypeInstance.element | `xml-wrapper` |
| `multi::SubListOfSpeciesFeatures` | struct | bound | SubListOfSpeciesFeatures | `wrapper-type` |
| `multi::SubListOfSpeciesFeatures::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `multi::SubListOfSpeciesFeatures::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | SubListOfSpeciesFeatures.ELEMENT_NAME | `sbml-object-identity` |
| `multi::SubListOfSpeciesFeatures::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | SubListOfSpeciesFeatures.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `multi::SubListOfSpeciesFeatures::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `multi::SubListOfSpeciesFeatures::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `multi::SubListOfSpeciesFeatures::XSI_TYPE` | associatedconstant (SbmlObject) | bound | SubListOfSpeciesFeatures.XSI_TYPE | `sbml-object-identity` |
| `multi::SubListOfSpeciesFeatures::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `multi::SubListOfSpeciesFeatures::annotation` | method (SBase) | bound | SubListOfSpeciesFeatures.annotation | `trait-accessor` |
| `multi::SubListOfSpeciesFeatures::borrow` | method (Borrow) | not bound | - | `standard` |
| `multi::SubListOfSpeciesFeatures::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `multi::SubListOfSpeciesFeatures::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::SubListOfSpeciesFeatures::cast_from_super` | method (XmlSubtype) | bound | SubListOfSpeciesFeatures.cast_from_super | `subtype-cast` |
| `multi::SubListOfSpeciesFeatures::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `multi::SubListOfSpeciesFeatures::cbo_term` | method (SBase) | bound | SubListOfSpeciesFeatures.cbo_term | `trait-accessor` |
| `multi::SubListOfSpeciesFeatures::changed_maths` | method (SBase) | bound | SubListOfSpeciesFeatures.changed_maths | `trait-accessor` |
| `multi::SubListOfSpeciesFeatures::clone` | method (Clone) | not bound | - | `standard` |
| `multi::SubListOfSpeciesFeatures::clone_from` | method (Clone) | not bound | - | `standard` |
| `multi::SubListOfSpeciesFeatures::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `multi::SubListOfSpeciesFeatures::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `multi::SubListOfSpeciesFeatures::component` | method | bound | SubListOfSpeciesFeatures.component | `property` |
| `multi::SubListOfSpeciesFeatures::dimensions` | method (SBase) | bound | SubListOfSpeciesFeatures.dimensions | `trait-accessor` |
| `multi::SubListOfSpeciesFeatures::element_names` | method (SbmlObject) | bound | SubListOfSpeciesFeatures.element_names | `sbml-object-identity` |
| `multi::SubListOfSpeciesFeatures::expected_tag_name` | method (XmlNamedSubtype) | bound | SubListOfSpeciesFeatures.expected_tag_name | `subtype-cast` |
| `multi::SubListOfSpeciesFeatures::fmt` | method (Debug) | not bound | - | `standard` |
| `multi::SubListOfSpeciesFeatures::from` | method (From) | not bound | - | `standard` |
| `multi::SubListOfSpeciesFeatures::id` | method | bound | SubListOfSpeciesFeatures.id | `property` |
| `multi::SubListOfSpeciesFeatures::indices` | method (SBase) | bound | SubListOfSpeciesFeatures.indices | `trait-accessor` |
| `multi::SubListOfSpeciesFeatures::into` | method (Into) | not bound | - | `standard` |
| `multi::SubListOfSpeciesFeatures::is_element` | method (SbmlObject) | bound | SubListOfSpeciesFeatures.is_element | `sbml-object-identity` |
| `multi::SubListOfSpeciesFeatures::matches_element` | method (SbmlObject) | bound | SubListOfSpeciesFeatures.matches_element | `sbml-object-identity` |
| `multi::SubListOfSpeciesFeatures::meta_id` | method (SBase) | bound | SubListOfSpeciesFeatures.meta_id | `trait-accessor` |
| `multi::SubListOfSpeciesFeatures::name` | method | bound | SubListOfSpeciesFeatures.name | `property` |
| `multi::SubListOfSpeciesFeatures::new` | method | bound | SubListOfSpeciesFeatures.new | `constructor` |
| `multi::SubListOfSpeciesFeatures::new_empty` | method | bound | SubListOfSpeciesFeatures.new_empty | `constructor` |
| `multi::SubListOfSpeciesFeatures::notes` | method (SBase) | bound | SubListOfSpeciesFeatures.notes | `trait-accessor` |
| `multi::SubListOfSpeciesFeatures::push_species_feature` | method | bound | SubListOfSpeciesFeatures.push_species_feature | `wrapper-accessor` |
| `multi::SubListOfSpeciesFeatures::relation` | method | bound | SubListOfSpeciesFeatures.relation | `property` |
| `multi::SubListOfSpeciesFeatures::replaced_by` | method (SBase) | bound | SubListOfSpeciesFeatures.replaced_by | `trait-accessor` |
| `multi::SubListOfSpeciesFeatures::replaced_elements` | method (SBase) | bound | SubListOfSpeciesFeatures.replaced_elements | `trait-accessor` |
| `multi::SubListOfSpeciesFeatures::sbml_root` | method (SBase) | bound | SubListOfSpeciesFeatures.sbml_root | `sbase` |
| `multi::SubListOfSpeciesFeatures::sbo_term` | method (SBase) | bound | SubListOfSpeciesFeatures.sbo_term | `trait-accessor` |
| `multi::SubListOfSpeciesFeatures::species_features` | method | bound | SubListOfSpeciesFeatures.species_features | `wrapper-accessor` |
| `multi::SubListOfSpeciesFeatures::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `multi::SubListOfSpeciesFeatures::try_cast_from_super` | method (XmlSubtype) | bound | SubListOfSpeciesFeatures.try_cast_from_super | `subtype-cast` |
| `multi::SubListOfSpeciesFeatures::try_from` | method (TryFrom) | not bound | - | `standard` |
| `multi::SubListOfSpeciesFeatures::try_from_element` | method (SbmlObject) | bound | SubListOfSpeciesFeatures.try_from_element | `sbml-object-identity` |
| `multi::SubListOfSpeciesFeatures::try_into` | method (TryInto) | not bound | - | `standard` |
| `multi::SubListOfSpeciesFeatures::type_id` | method (Any) | not bound | - | `standard` |
| `multi::SubListOfSpeciesFeatures::uncertainties` | method (SBase) | bound | SubListOfSpeciesFeatures.uncertainties | `trait-accessor` |
| `multi::SubListOfSpeciesFeatures::uncertainty` | method (SBase) | bound | SubListOfSpeciesFeatures.uncertainty | `trait-accessor` |
| `multi::SubListOfSpeciesFeatures::upcast` | method (XmlSubtype) | bound | SubListOfSpeciesFeatures.upcast | `subtype-cast` |
| `multi::SubListOfSpeciesFeatures::xml_element` | method (XmlWrapper) | bound | SubListOfSpeciesFeatures.element | `xml-wrapper` |
| `package_of_namespace_url` | fn | bound | package_of_namespace_url | `free-fn` |
| `package_urls_of` | fn | bound | package_urls_of | `free-fn` |
| `qual::AbstractTerm` | struct | bound | AbstractTerm | `wrapper-type` |
| `qual::AbstractTerm::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `qual::AbstractTerm::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | AbstractTerm.ELEMENT_NAME | `sbml-object-identity` |
| `qual::AbstractTerm::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | AbstractTerm.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `qual::AbstractTerm::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `qual::AbstractTerm::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `qual::AbstractTerm::XSI_TYPE` | associatedconstant (SbmlObject) | bound | AbstractTerm.XSI_TYPE | `sbml-object-identity` |
| `qual::AbstractTerm::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `qual::AbstractTerm::annotation` | method (SBase) | bound | AbstractTerm.annotation | `trait-accessor` |
| `qual::AbstractTerm::borrow` | method (Borrow) | not bound | - | `standard` |
| `qual::AbstractTerm::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `qual::AbstractTerm::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `qual::AbstractTerm::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `qual::AbstractTerm::cbo_term` | method (SBase) | bound | AbstractTerm.cbo_term | `trait-accessor` |
| `qual::AbstractTerm::changed_maths` | method (SBase) | bound | AbstractTerm.changed_maths | `trait-accessor` |
| `qual::AbstractTerm::clone` | method (Clone) | not bound | - | `standard` |
| `qual::AbstractTerm::clone_from` | method (Clone) | not bound | - | `standard` |
| `qual::AbstractTerm::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `qual::AbstractTerm::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `qual::AbstractTerm::dimensions` | method (SBase) | bound | AbstractTerm.dimensions | `trait-accessor` |
| `qual::AbstractTerm::downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `qual::AbstractTerm::element_names` | method (SbmlObject) | bound | AbstractTerm.element_names | `sbml-object-identity` |
| `qual::AbstractTerm::expected_tag_name` | method (XmlNamedSubtype) | not bound | - | `blanket-listing` |
| `qual::AbstractTerm::fmt` | method (Debug) | not bound | - | `standard` |
| `qual::AbstractTerm::from` | method (From) | not bound | - | `standard` |
| `qual::AbstractTerm::id` | method (SBase) | bound | AbstractTerm.id | `trait-accessor` |
| `qual::AbstractTerm::indices` | method (SBase) | bound | AbstractTerm.indices | `trait-accessor` |
| `qual::AbstractTerm::into` | method (Into) | not bound | - | `standard` |
| `qual::AbstractTerm::is_element` | method (SbmlObject) | bound | AbstractTerm.is_element | `sbml-object-identity` |
| `qual::AbstractTerm::is_instance` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `qual::AbstractTerm::matches_element` | method (SbmlObject) | bound | AbstractTerm.matches_element | `sbml-object-identity` |
| `qual::AbstractTerm::meta_id` | method (SBase) | bound | AbstractTerm.meta_id | `trait-accessor` |
| `qual::AbstractTerm::name` | method (SBase) | bound | AbstractTerm.name | `trait-accessor` |
| `qual::AbstractTerm::notes` | method (SBase) | bound | AbstractTerm.notes | `trait-accessor` |
| `qual::AbstractTerm::replaced_by` | method (SBase) | bound | AbstractTerm.replaced_by | `trait-accessor` |
| `qual::AbstractTerm::replaced_elements` | method (SBase) | bound | AbstractTerm.replaced_elements | `trait-accessor` |
| `qual::AbstractTerm::sbml_root` | method (SBase) | bound | AbstractTerm.sbml_root | `sbase` |
| `qual::AbstractTerm::sbo_term` | method (SBase) | bound | AbstractTerm.sbo_term | `trait-accessor` |
| `qual::AbstractTerm::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `qual::AbstractTerm::try_downcast` | method (XmlSupertype) | not bound | - | `supertype-cast` |
| `qual::AbstractTerm::try_from` | method (TryFrom) | not bound | - | `standard` |
| `qual::AbstractTerm::try_from_element` | method (SbmlObject) | bound | AbstractTerm.try_from_element | `sbml-object-identity` |
| `qual::AbstractTerm::try_into` | method (TryInto) | not bound | - | `standard` |
| `qual::AbstractTerm::type_id` | method (Any) | not bound | - | `standard` |
| `qual::AbstractTerm::uncertainties` | method (SBase) | bound | AbstractTerm.uncertainties | `trait-accessor` |
| `qual::AbstractTerm::uncertainty` | method (SBase) | bound | AbstractTerm.uncertainty | `trait-accessor` |
| `qual::AbstractTerm::xml_element` | method (XmlWrapper) | bound | AbstractTerm.element | `xml-wrapper` |
| `qual::DefaultTerm` | struct | bound | DefaultTerm | `wrapper-type` |
| `qual::DefaultTerm::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `qual::DefaultTerm::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | DefaultTerm.ELEMENT_NAME | `sbml-object-identity` |
| `qual::DefaultTerm::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | DefaultTerm.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `qual::DefaultTerm::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `qual::DefaultTerm::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `qual::DefaultTerm::XSI_TYPE` | associatedconstant (SbmlObject) | bound | DefaultTerm.XSI_TYPE | `sbml-object-identity` |
| `qual::DefaultTerm::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `qual::DefaultTerm::annotation` | method (SBase) | bound | DefaultTerm.annotation | `trait-accessor` |
| `qual::DefaultTerm::borrow` | method (Borrow) | not bound | - | `standard` |
| `qual::DefaultTerm::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `qual::DefaultTerm::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `qual::DefaultTerm::cast_from_super` | method (XmlSubtype) | bound | DefaultTerm.cast_from_super | `subtype-cast` |
| `qual::DefaultTerm::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `qual::DefaultTerm::cbo_term` | method (SBase) | bound | DefaultTerm.cbo_term | `trait-accessor` |
| `qual::DefaultTerm::changed_maths` | method (SBase) | bound | DefaultTerm.changed_maths | `trait-accessor` |
| `qual::DefaultTerm::clone` | method (Clone) | not bound | - | `standard` |
| `qual::DefaultTerm::clone_from` | method (Clone) | not bound | - | `standard` |
| `qual::DefaultTerm::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `qual::DefaultTerm::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `qual::DefaultTerm::dimensions` | method (SBase) | bound | DefaultTerm.dimensions | `trait-accessor` |
| `qual::DefaultTerm::element_names` | method (SbmlObject) | bound | DefaultTerm.element_names | `sbml-object-identity` |
| `qual::DefaultTerm::expected_tag_name` | method (XmlNamedSubtype) | bound | DefaultTerm.expected_tag_name | `subtype-cast` |
| `qual::DefaultTerm::fmt` | method (Debug) | not bound | - | `standard` |
| `qual::DefaultTerm::from` | method (From) | not bound | - | `standard` |
| `qual::DefaultTerm::id` | method (SBase) | bound | DefaultTerm.id | `trait-accessor` |
| `qual::DefaultTerm::indices` | method (SBase) | bound | DefaultTerm.indices | `trait-accessor` |
| `qual::DefaultTerm::into` | method (Into) | not bound | - | `standard` |
| `qual::DefaultTerm::is_element` | method (SbmlObject) | bound | DefaultTerm.is_element | `sbml-object-identity` |
| `qual::DefaultTerm::matches_element` | method (SbmlObject) | bound | DefaultTerm.matches_element | `sbml-object-identity` |
| `qual::DefaultTerm::meta_id` | method (SBase) | bound | DefaultTerm.meta_id | `trait-accessor` |
| `qual::DefaultTerm::name` | method (SBase) | bound | DefaultTerm.name | `trait-accessor` |
| `qual::DefaultTerm::new` | method | bound | DefaultTerm.new | `constructor` |
| `qual::DefaultTerm::new_empty` | method | bound | DefaultTerm.new_empty | `constructor` |
| `qual::DefaultTerm::notes` | method (SBase) | bound | DefaultTerm.notes | `trait-accessor` |
| `qual::DefaultTerm::replaced_by` | method (SBase) | bound | DefaultTerm.replaced_by | `trait-accessor` |
| `qual::DefaultTerm::replaced_elements` | method (SBase) | bound | DefaultTerm.replaced_elements | `trait-accessor` |
| `qual::DefaultTerm::result_level` | method | bound | DefaultTerm.result_level | `property` |
| `qual::DefaultTerm::sbml_root` | method (SBase) | bound | DefaultTerm.sbml_root | `sbase` |
| `qual::DefaultTerm::sbo_term` | method (SBase) | bound | DefaultTerm.sbo_term | `trait-accessor` |
| `qual::DefaultTerm::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `qual::DefaultTerm::try_cast_from_super` | method (XmlSubtype) | bound | DefaultTerm.try_cast_from_super | `subtype-cast` |
| `qual::DefaultTerm::try_from` | method (TryFrom) | not bound | - | `standard` |
| `qual::DefaultTerm::try_from_element` | method (SbmlObject) | bound | DefaultTerm.try_from_element | `sbml-object-identity` |
| `qual::DefaultTerm::try_into` | method (TryInto) | not bound | - | `standard` |
| `qual::DefaultTerm::type_id` | method (Any) | not bound | - | `standard` |
| `qual::DefaultTerm::uncertainties` | method (SBase) | bound | DefaultTerm.uncertainties | `trait-accessor` |
| `qual::DefaultTerm::uncertainty` | method (SBase) | bound | DefaultTerm.uncertainty | `trait-accessor` |
| `qual::DefaultTerm::upcast` | method (XmlSubtype) | bound | DefaultTerm.upcast | `subtype-cast` |
| `qual::DefaultTerm::xml_element` | method (XmlWrapper) | bound | DefaultTerm.element | `xml-wrapper` |
| `qual::FunctionTerm` | struct | bound | FunctionTerm | `wrapper-type` |
| `qual::FunctionTerm::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `qual::FunctionTerm::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | FunctionTerm.ELEMENT_NAME | `sbml-object-identity` |
| `qual::FunctionTerm::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | FunctionTerm.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `qual::FunctionTerm::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `qual::FunctionTerm::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `qual::FunctionTerm::XSI_TYPE` | associatedconstant (SbmlObject) | bound | FunctionTerm.XSI_TYPE | `sbml-object-identity` |
| `qual::FunctionTerm::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `qual::FunctionTerm::annotation` | method (SBase) | bound | FunctionTerm.annotation | `trait-accessor` |
| `qual::FunctionTerm::borrow` | method (Borrow) | not bound | - | `standard` |
| `qual::FunctionTerm::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `qual::FunctionTerm::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `qual::FunctionTerm::cast_from_super` | method (XmlSubtype) | bound | FunctionTerm.cast_from_super | `subtype-cast` |
| `qual::FunctionTerm::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `qual::FunctionTerm::cbo_term` | method (SBase) | bound | FunctionTerm.cbo_term | `trait-accessor` |
| `qual::FunctionTerm::changed_maths` | method (SBase) | bound | FunctionTerm.changed_maths | `trait-accessor` |
| `qual::FunctionTerm::clone` | method (Clone) | not bound | - | `standard` |
| `qual::FunctionTerm::clone_from` | method (Clone) | not bound | - | `standard` |
| `qual::FunctionTerm::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `qual::FunctionTerm::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `qual::FunctionTerm::dimensions` | method (SBase) | bound | FunctionTerm.dimensions | `trait-accessor` |
| `qual::FunctionTerm::element_names` | method (SbmlObject) | bound | FunctionTerm.element_names | `sbml-object-identity` |
| `qual::FunctionTerm::expected_tag_name` | method (XmlNamedSubtype) | bound | FunctionTerm.expected_tag_name | `subtype-cast` |
| `qual::FunctionTerm::fmt` | method (Debug) | not bound | - | `standard` |
| `qual::FunctionTerm::from` | method (From) | not bound | - | `standard` |
| `qual::FunctionTerm::id` | method (SBase) | bound | FunctionTerm.id | `trait-accessor` |
| `qual::FunctionTerm::indices` | method (SBase) | bound | FunctionTerm.indices | `trait-accessor` |
| `qual::FunctionTerm::into` | method (Into) | not bound | - | `standard` |
| `qual::FunctionTerm::is_element` | method (SbmlObject) | bound | FunctionTerm.is_element | `sbml-object-identity` |
| `qual::FunctionTerm::matches_element` | method (SbmlObject) | bound | FunctionTerm.matches_element | `sbml-object-identity` |
| `qual::FunctionTerm::math` | method | bound | FunctionTerm.math; FunctionTerm.create_math | `child` |
| `qual::FunctionTerm::math_node` | method | bound | FunctionTerm.math_node | `math-accessor` |
| `qual::FunctionTerm::meta_id` | method (SBase) | bound | FunctionTerm.meta_id | `trait-accessor` |
| `qual::FunctionTerm::name` | method (SBase) | bound | FunctionTerm.name | `trait-accessor` |
| `qual::FunctionTerm::new` | method | bound | FunctionTerm.new | `constructor` |
| `qual::FunctionTerm::new_empty` | method | bound | FunctionTerm.new_empty | `constructor` |
| `qual::FunctionTerm::notes` | method (SBase) | bound | FunctionTerm.notes | `trait-accessor` |
| `qual::FunctionTerm::replaced_by` | method (SBase) | bound | FunctionTerm.replaced_by | `trait-accessor` |
| `qual::FunctionTerm::replaced_elements` | method (SBase) | bound | FunctionTerm.replaced_elements | `trait-accessor` |
| `qual::FunctionTerm::result_level` | method | bound | FunctionTerm.result_level | `property` |
| `qual::FunctionTerm::sbml_root` | method (SBase) | bound | FunctionTerm.sbml_root | `sbase` |
| `qual::FunctionTerm::sbo_term` | method (SBase) | bound | FunctionTerm.sbo_term | `trait-accessor` |
| `qual::FunctionTerm::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `qual::FunctionTerm::try_cast_from_super` | method (XmlSubtype) | bound | FunctionTerm.try_cast_from_super | `subtype-cast` |
| `qual::FunctionTerm::try_from` | method (TryFrom) | not bound | - | `standard` |
| `qual::FunctionTerm::try_from_element` | method (SbmlObject) | bound | FunctionTerm.try_from_element | `sbml-object-identity` |
| `qual::FunctionTerm::try_into` | method (TryInto) | not bound | - | `standard` |
| `qual::FunctionTerm::type_id` | method (Any) | not bound | - | `standard` |
| `qual::FunctionTerm::uncertainties` | method (SBase) | bound | FunctionTerm.uncertainties | `trait-accessor` |
| `qual::FunctionTerm::uncertainty` | method (SBase) | bound | FunctionTerm.uncertainty | `trait-accessor` |
| `qual::FunctionTerm::upcast` | method (XmlSubtype) | bound | FunctionTerm.upcast | `subtype-cast` |
| `qual::FunctionTerm::xml_element` | method (XmlWrapper) | bound | FunctionTerm.element | `xml-wrapper` |
| `qual::QualInput` | struct | bound | QualInput | `wrapper-type` |
| `qual::QualInput::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `qual::QualInput::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | QualInput.ELEMENT_NAME | `sbml-object-identity` |
| `qual::QualInput::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | QualInput.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `qual::QualInput::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `qual::QualInput::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `qual::QualInput::XSI_TYPE` | associatedconstant (SbmlObject) | bound | QualInput.XSI_TYPE | `sbml-object-identity` |
| `qual::QualInput::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `qual::QualInput::annotation` | method (SBase) | bound | QualInput.annotation | `trait-accessor` |
| `qual::QualInput::borrow` | method (Borrow) | not bound | - | `standard` |
| `qual::QualInput::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `qual::QualInput::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `qual::QualInput::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `qual::QualInput::cbo_term` | method (SBase) | bound | QualInput.cbo_term | `trait-accessor` |
| `qual::QualInput::changed_maths` | method (SBase) | bound | QualInput.changed_maths | `trait-accessor` |
| `qual::QualInput::clone` | method (Clone) | not bound | - | `standard` |
| `qual::QualInput::clone_from` | method (Clone) | not bound | - | `standard` |
| `qual::QualInput::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `qual::QualInput::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `qual::QualInput::dimensions` | method (SBase) | bound | QualInput.dimensions | `trait-accessor` |
| `qual::QualInput::element_names` | method (SbmlObject) | bound | QualInput.element_names | `sbml-object-identity` |
| `qual::QualInput::fmt` | method (Debug) | not bound | - | `standard` |
| `qual::QualInput::from` | method (From) | not bound | - | `standard` |
| `qual::QualInput::id` | method | bound | QualInput.id | `property` |
| `qual::QualInput::indices` | method (SBase) | bound | QualInput.indices | `trait-accessor` |
| `qual::QualInput::into` | method (Into) | not bound | - | `standard` |
| `qual::QualInput::is_element` | method (SbmlObject) | bound | QualInput.is_element | `sbml-object-identity` |
| `qual::QualInput::matches_element` | method (SbmlObject) | bound | QualInput.matches_element | `sbml-object-identity` |
| `qual::QualInput::meta_id` | method (SBase) | bound | QualInput.meta_id | `trait-accessor` |
| `qual::QualInput::name` | method | bound | QualInput.name | `property` |
| `qual::QualInput::new` | method | bound | QualInput.new | `constructor` |
| `qual::QualInput::new_empty` | method | bound | QualInput.new_empty | `constructor` |
| `qual::QualInput::notes` | method (SBase) | bound | QualInput.notes | `trait-accessor` |
| `qual::QualInput::qualitative_species` | method | bound | QualInput.qualitative_species | `property` |
| `qual::QualInput::replaced_by` | method (SBase) | bound | QualInput.replaced_by | `trait-accessor` |
| `qual::QualInput::replaced_elements` | method (SBase) | bound | QualInput.replaced_elements | `trait-accessor` |
| `qual::QualInput::sbml_root` | method (SBase) | bound | QualInput.sbml_root | `sbase` |
| `qual::QualInput::sbo_term` | method (SBase) | bound | QualInput.sbo_term | `trait-accessor` |
| `qual::QualInput::sign` | method | bound | QualInput.sign | `property` |
| `qual::QualInput::threshold_level` | method | bound | QualInput.threshold_level | `property` |
| `qual::QualInput::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `qual::QualInput::transition_effect` | method | bound | QualInput.transition_effect | `property` |
| `qual::QualInput::try_from` | method (TryFrom) | not bound | - | `standard` |
| `qual::QualInput::try_from_element` | method (SbmlObject) | bound | QualInput.try_from_element | `sbml-object-identity` |
| `qual::QualInput::try_into` | method (TryInto) | not bound | - | `standard` |
| `qual::QualInput::type_id` | method (Any) | not bound | - | `standard` |
| `qual::QualInput::uncertainties` | method (SBase) | bound | QualInput.uncertainties | `trait-accessor` |
| `qual::QualInput::uncertainty` | method (SBase) | bound | QualInput.uncertainty | `trait-accessor` |
| `qual::QualInput::xml_element` | method (XmlWrapper) | bound | QualInput.element | `xml-wrapper` |
| `qual::QualOutput` | struct | bound | QualOutput | `wrapper-type` |
| `qual::QualOutput::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `qual::QualOutput::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | QualOutput.ELEMENT_NAME | `sbml-object-identity` |
| `qual::QualOutput::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | QualOutput.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `qual::QualOutput::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `qual::QualOutput::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `qual::QualOutput::XSI_TYPE` | associatedconstant (SbmlObject) | bound | QualOutput.XSI_TYPE | `sbml-object-identity` |
| `qual::QualOutput::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `qual::QualOutput::annotation` | method (SBase) | bound | QualOutput.annotation | `trait-accessor` |
| `qual::QualOutput::borrow` | method (Borrow) | not bound | - | `standard` |
| `qual::QualOutput::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `qual::QualOutput::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `qual::QualOutput::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `qual::QualOutput::cbo_term` | method (SBase) | bound | QualOutput.cbo_term | `trait-accessor` |
| `qual::QualOutput::changed_maths` | method (SBase) | bound | QualOutput.changed_maths | `trait-accessor` |
| `qual::QualOutput::clone` | method (Clone) | not bound | - | `standard` |
| `qual::QualOutput::clone_from` | method (Clone) | not bound | - | `standard` |
| `qual::QualOutput::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `qual::QualOutput::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `qual::QualOutput::dimensions` | method (SBase) | bound | QualOutput.dimensions | `trait-accessor` |
| `qual::QualOutput::element_names` | method (SbmlObject) | bound | QualOutput.element_names | `sbml-object-identity` |
| `qual::QualOutput::fmt` | method (Debug) | not bound | - | `standard` |
| `qual::QualOutput::from` | method (From) | not bound | - | `standard` |
| `qual::QualOutput::id` | method | bound | QualOutput.id | `property` |
| `qual::QualOutput::indices` | method (SBase) | bound | QualOutput.indices | `trait-accessor` |
| `qual::QualOutput::into` | method (Into) | not bound | - | `standard` |
| `qual::QualOutput::is_element` | method (SbmlObject) | bound | QualOutput.is_element | `sbml-object-identity` |
| `qual::QualOutput::matches_element` | method (SbmlObject) | bound | QualOutput.matches_element | `sbml-object-identity` |
| `qual::QualOutput::meta_id` | method (SBase) | bound | QualOutput.meta_id | `trait-accessor` |
| `qual::QualOutput::name` | method | bound | QualOutput.name | `property` |
| `qual::QualOutput::new` | method | bound | QualOutput.new | `constructor` |
| `qual::QualOutput::new_empty` | method | bound | QualOutput.new_empty | `constructor` |
| `qual::QualOutput::notes` | method (SBase) | bound | QualOutput.notes | `trait-accessor` |
| `qual::QualOutput::output_level` | method | bound | QualOutput.output_level | `property` |
| `qual::QualOutput::qualitative_species` | method | bound | QualOutput.qualitative_species | `property` |
| `qual::QualOutput::replaced_by` | method (SBase) | bound | QualOutput.replaced_by | `trait-accessor` |
| `qual::QualOutput::replaced_elements` | method (SBase) | bound | QualOutput.replaced_elements | `trait-accessor` |
| `qual::QualOutput::sbml_root` | method (SBase) | bound | QualOutput.sbml_root | `sbase` |
| `qual::QualOutput::sbo_term` | method (SBase) | bound | QualOutput.sbo_term | `trait-accessor` |
| `qual::QualOutput::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `qual::QualOutput::transition_effect` | method | bound | QualOutput.transition_effect | `property` |
| `qual::QualOutput::try_from` | method (TryFrom) | not bound | - | `standard` |
| `qual::QualOutput::try_from_element` | method (SbmlObject) | bound | QualOutput.try_from_element | `sbml-object-identity` |
| `qual::QualOutput::try_into` | method (TryInto) | not bound | - | `standard` |
| `qual::QualOutput::type_id` | method (Any) | not bound | - | `standard` |
| `qual::QualOutput::uncertainties` | method (SBase) | bound | QualOutput.uncertainties | `trait-accessor` |
| `qual::QualOutput::uncertainty` | method (SBase) | bound | QualOutput.uncertainty | `trait-accessor` |
| `qual::QualOutput::xml_element` | method (XmlWrapper) | bound | QualOutput.element | `xml-wrapper` |
| `qual::QualitativeSpecies` | struct | bound | QualitativeSpecies | `wrapper-type` |
| `qual::QualitativeSpecies::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `qual::QualitativeSpecies::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | QualitativeSpecies.ELEMENT_NAME | `sbml-object-identity` |
| `qual::QualitativeSpecies::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | QualitativeSpecies.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `qual::QualitativeSpecies::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `qual::QualitativeSpecies::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `qual::QualitativeSpecies::XSI_TYPE` | associatedconstant (SbmlObject) | bound | QualitativeSpecies.XSI_TYPE | `sbml-object-identity` |
| `qual::QualitativeSpecies::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `qual::QualitativeSpecies::annotation` | method (SBase) | bound | QualitativeSpecies.annotation | `trait-accessor` |
| `qual::QualitativeSpecies::borrow` | method (Borrow) | not bound | - | `standard` |
| `qual::QualitativeSpecies::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `qual::QualitativeSpecies::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `qual::QualitativeSpecies::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `qual::QualitativeSpecies::cbo_term` | method (SBase) | bound | QualitativeSpecies.cbo_term | `trait-accessor` |
| `qual::QualitativeSpecies::changed_maths` | method (SBase) | bound | QualitativeSpecies.changed_maths | `trait-accessor` |
| `qual::QualitativeSpecies::clone` | method (Clone) | not bound | - | `standard` |
| `qual::QualitativeSpecies::clone_from` | method (Clone) | not bound | - | `standard` |
| `qual::QualitativeSpecies::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `qual::QualitativeSpecies::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `qual::QualitativeSpecies::compartment` | method | bound | QualitativeSpecies.compartment | `property` |
| `qual::QualitativeSpecies::constant` | method | bound | QualitativeSpecies.constant | `property` |
| `qual::QualitativeSpecies::dimensions` | method (SBase) | bound | QualitativeSpecies.dimensions | `trait-accessor` |
| `qual::QualitativeSpecies::element_names` | method (SbmlObject) | bound | QualitativeSpecies.element_names | `sbml-object-identity` |
| `qual::QualitativeSpecies::fmt` | method (Debug) | not bound | - | `standard` |
| `qual::QualitativeSpecies::from` | method (From) | not bound | - | `standard` |
| `qual::QualitativeSpecies::id` | method | bound | QualitativeSpecies.id | `property` |
| `qual::QualitativeSpecies::indices` | method (SBase) | bound | QualitativeSpecies.indices | `trait-accessor` |
| `qual::QualitativeSpecies::initial_level` | method | bound | QualitativeSpecies.initial_level | `property` |
| `qual::QualitativeSpecies::into` | method (Into) | not bound | - | `standard` |
| `qual::QualitativeSpecies::is_element` | method (SbmlObject) | bound | QualitativeSpecies.is_element | `sbml-object-identity` |
| `qual::QualitativeSpecies::matches_element` | method (SbmlObject) | bound | QualitativeSpecies.matches_element | `sbml-object-identity` |
| `qual::QualitativeSpecies::max_level` | method | bound | QualitativeSpecies.max_level | `property` |
| `qual::QualitativeSpecies::meta_id` | method (SBase) | bound | QualitativeSpecies.meta_id | `trait-accessor` |
| `qual::QualitativeSpecies::name` | method | bound | QualitativeSpecies.name | `property` |
| `qual::QualitativeSpecies::new` | method | bound | QualitativeSpecies.new | `constructor` |
| `qual::QualitativeSpecies::new_empty` | method | bound | QualitativeSpecies.new_empty | `constructor` |
| `qual::QualitativeSpecies::notes` | method (SBase) | bound | QualitativeSpecies.notes | `trait-accessor` |
| `qual::QualitativeSpecies::replaced_by` | method (SBase) | bound | QualitativeSpecies.replaced_by | `trait-accessor` |
| `qual::QualitativeSpecies::replaced_elements` | method (SBase) | bound | QualitativeSpecies.replaced_elements | `trait-accessor` |
| `qual::QualitativeSpecies::sbml_root` | method (SBase) | bound | QualitativeSpecies.sbml_root | `sbase` |
| `qual::QualitativeSpecies::sbo_term` | method (SBase) | bound | QualitativeSpecies.sbo_term | `trait-accessor` |
| `qual::QualitativeSpecies::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `qual::QualitativeSpecies::try_from` | method (TryFrom) | not bound | - | `standard` |
| `qual::QualitativeSpecies::try_from_element` | method (SbmlObject) | bound | QualitativeSpecies.try_from_element | `sbml-object-identity` |
| `qual::QualitativeSpecies::try_into` | method (TryInto) | not bound | - | `standard` |
| `qual::QualitativeSpecies::type_id` | method (Any) | not bound | - | `standard` |
| `qual::QualitativeSpecies::uncertainties` | method (SBase) | bound | QualitativeSpecies.uncertainties | `trait-accessor` |
| `qual::QualitativeSpecies::uncertainty` | method (SBase) | bound | QualitativeSpecies.uncertainty | `trait-accessor` |
| `qual::QualitativeSpecies::xml_element` | method (XmlWrapper) | bound | QualitativeSpecies.element | `xml-wrapper` |
| `qual::Sign` | enum | bound | Sign | `value-enum` |
| `qual::Sign::Dual` | variant | bound | Sign.DUAL | `enum-variant` |
| `qual::Sign::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `qual::Sign::Negative` | variant | bound | Sign.NEGATIVE | `enum-variant` |
| `qual::Sign::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `qual::Sign::Positive` | variant | bound | Sign.POSITIVE | `enum-variant` |
| `qual::Sign::Unknown` | variant | bound | Sign.UNKNOWN | `enum-variant` |
| `qual::Sign::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `qual::Sign::borrow` | method (Borrow) | not bound | - | `standard` |
| `qual::Sign::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `qual::Sign::clone` | method (Clone) | not bound | - | `standard` |
| `qual::Sign::clone_from` | method (Clone) | not bound | - | `standard` |
| `qual::Sign::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `qual::Sign::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `qual::Sign::eq` | method (PartialEq) | not bound | - | `standard` |
| `qual::Sign::fmt` | method (Debug) | not bound | - | `standard` |
| `qual::Sign::from` | method (From) | not bound | - | `standard` |
| `qual::Sign::into` | method (Into) | not bound | - | `standard` |
| `qual::Sign::ne` | method (PartialEq) | not bound | - | `standard` |
| `qual::Sign::set` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `qual::Sign::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `qual::Sign::to_string` | method (ToString) | not bound | - | `standard` |
| `qual::Sign::trims_whitespace` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `qual::Sign::try_from` | method (TryFrom) | not bound | - | `standard` |
| `qual::Sign::try_get` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `qual::Sign::try_into` | method (TryInto) | not bound | - | `standard` |
| `qual::Sign::type_id` | method (Any) | not bound | - | `standard` |
| `qual::Transition` | struct | bound | Transition | `wrapper-type` |
| `qual::Transition::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `qual::Transition::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | Transition.ELEMENT_NAME | `sbml-object-identity` |
| `qual::Transition::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | Transition.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `qual::Transition::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `qual::Transition::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `qual::Transition::XSI_TYPE` | associatedconstant (SbmlObject) | bound | Transition.XSI_TYPE | `sbml-object-identity` |
| `qual::Transition::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `qual::Transition::annotation` | method (SBase) | bound | Transition.annotation | `trait-accessor` |
| `qual::Transition::borrow` | method (Borrow) | not bound | - | `standard` |
| `qual::Transition::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `qual::Transition::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `qual::Transition::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `qual::Transition::cbo_term` | method (SBase) | bound | Transition.cbo_term | `trait-accessor` |
| `qual::Transition::changed_maths` | method (SBase) | bound | Transition.changed_maths | `trait-accessor` |
| `qual::Transition::clone` | method (Clone) | not bound | - | `standard` |
| `qual::Transition::clone_from` | method (Clone) | not bound | - | `standard` |
| `qual::Transition::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `qual::Transition::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `qual::Transition::dimensions` | method (SBase) | bound | Transition.dimensions | `trait-accessor` |
| `qual::Transition::element_names` | method (SbmlObject) | bound | Transition.element_names | `sbml-object-identity` |
| `qual::Transition::fmt` | method (Debug) | not bound | - | `standard` |
| `qual::Transition::for_child_element` | method | bound | Transition.for_child_element | `lookup` |
| `qual::Transition::from` | method (From) | not bound | - | `standard` |
| `qual::Transition::function_terms` | method | bound | Transition.function_terms; Transition.create_function_terms | `child` |
| `qual::Transition::id` | method (SBase) | bound | Transition.id | `trait-accessor` |
| `qual::Transition::indices` | method (SBase) | bound | Transition.indices | `trait-accessor` |
| `qual::Transition::inputs` | method | bound | Transition.inputs; Transition.create_inputs | `child` |
| `qual::Transition::into` | method (Into) | not bound | - | `standard` |
| `qual::Transition::is_element` | method (SbmlObject) | bound | Transition.is_element | `sbml-object-identity` |
| `qual::Transition::matches_element` | method (SbmlObject) | bound | Transition.matches_element | `sbml-object-identity` |
| `qual::Transition::meta_id` | method (SBase) | bound | Transition.meta_id | `trait-accessor` |
| `qual::Transition::name` | method (SBase) | bound | Transition.name | `trait-accessor` |
| `qual::Transition::new` | method | bound | Transition.new | `constructor` |
| `qual::Transition::new_empty` | method | bound | Transition.new_empty | `constructor` |
| `qual::Transition::notes` | method (SBase) | bound | Transition.notes | `trait-accessor` |
| `qual::Transition::outputs` | method | bound | Transition.outputs; Transition.create_outputs | `child` |
| `qual::Transition::qual_id` | method | bound | Transition.qual_id | `property` |
| `qual::Transition::qual_name` | method | bound | Transition.qual_name | `property` |
| `qual::Transition::replaced_by` | method (SBase) | bound | Transition.replaced_by | `trait-accessor` |
| `qual::Transition::replaced_elements` | method (SBase) | bound | Transition.replaced_elements | `trait-accessor` |
| `qual::Transition::sbml_root` | method (SBase) | bound | Transition.sbml_root | `sbase` |
| `qual::Transition::sbo_term` | method (SBase) | bound | Transition.sbo_term | `trait-accessor` |
| `qual::Transition::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `qual::Transition::try_from` | method (TryFrom) | not bound | - | `standard` |
| `qual::Transition::try_from_element` | method (SbmlObject) | bound | Transition.try_from_element | `sbml-object-identity` |
| `qual::Transition::try_into` | method (TryInto) | not bound | - | `standard` |
| `qual::Transition::type_id` | method (Any) | not bound | - | `standard` |
| `qual::Transition::uncertainties` | method (SBase) | bound | Transition.uncertainties | `trait-accessor` |
| `qual::Transition::uncertainty` | method (SBase) | bound | Transition.uncertainty | `trait-accessor` |
| `qual::Transition::xml_element` | method (XmlWrapper) | bound | Transition.element | `xml-wrapper` |
| `qual::TransitionInputEffect` | enum | bound | TransitionInputEffect | `value-enum` |
| `qual::TransitionInputEffect::Consumption` | variant | bound | TransitionInputEffect.CONSUMPTION | `enum-variant` |
| `qual::TransitionInputEffect::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `qual::TransitionInputEffect::None` | variant | bound | TransitionInputEffect.NONE | `enum-variant` |
| `qual::TransitionInputEffect::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `qual::TransitionInputEffect::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `qual::TransitionInputEffect::borrow` | method (Borrow) | not bound | - | `standard` |
| `qual::TransitionInputEffect::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `qual::TransitionInputEffect::clone` | method (Clone) | not bound | - | `standard` |
| `qual::TransitionInputEffect::clone_from` | method (Clone) | not bound | - | `standard` |
| `qual::TransitionInputEffect::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `qual::TransitionInputEffect::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `qual::TransitionInputEffect::eq` | method (PartialEq) | not bound | - | `standard` |
| `qual::TransitionInputEffect::fmt` | method (Debug) | not bound | - | `standard` |
| `qual::TransitionInputEffect::from` | method (From) | not bound | - | `standard` |
| `qual::TransitionInputEffect::into` | method (Into) | not bound | - | `standard` |
| `qual::TransitionInputEffect::ne` | method (PartialEq) | not bound | - | `standard` |
| `qual::TransitionInputEffect::set` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `qual::TransitionInputEffect::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `qual::TransitionInputEffect::to_string` | method (ToString) | not bound | - | `standard` |
| `qual::TransitionInputEffect::trims_whitespace` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `qual::TransitionInputEffect::try_from` | method (TryFrom) | not bound | - | `standard` |
| `qual::TransitionInputEffect::try_get` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `qual::TransitionInputEffect::try_into` | method (TryInto) | not bound | - | `standard` |
| `qual::TransitionInputEffect::type_id` | method (Any) | not bound | - | `standard` |
| `qual::TransitionOutputEffect` | enum | bound | TransitionOutputEffect | `value-enum` |
| `qual::TransitionOutputEffect::AssignmentLevel` | variant | bound | TransitionOutputEffect.ASSIGNMENT_LEVEL | `enum-variant` |
| `qual::TransitionOutputEffect::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `qual::TransitionOutputEffect::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `qual::TransitionOutputEffect::Production` | variant | bound | TransitionOutputEffect.PRODUCTION | `enum-variant` |
| `qual::TransitionOutputEffect::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `qual::TransitionOutputEffect::borrow` | method (Borrow) | not bound | - | `standard` |
| `qual::TransitionOutputEffect::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `qual::TransitionOutputEffect::clone` | method (Clone) | not bound | - | `standard` |
| `qual::TransitionOutputEffect::clone_from` | method (Clone) | not bound | - | `standard` |
| `qual::TransitionOutputEffect::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `qual::TransitionOutputEffect::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `qual::TransitionOutputEffect::eq` | method (PartialEq) | not bound | - | `standard` |
| `qual::TransitionOutputEffect::fmt` | method (Debug) | not bound | - | `standard` |
| `qual::TransitionOutputEffect::from` | method (From) | not bound | - | `standard` |
| `qual::TransitionOutputEffect::into` | method (Into) | not bound | - | `standard` |
| `qual::TransitionOutputEffect::ne` | method (PartialEq) | not bound | - | `standard` |
| `qual::TransitionOutputEffect::set` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `qual::TransitionOutputEffect::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `qual::TransitionOutputEffect::to_string` | method (ToString) | not bound | - | `standard` |
| `qual::TransitionOutputEffect::trims_whitespace` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `qual::TransitionOutputEffect::try_from` | method (TryFrom) | not bound | - | `standard` |
| `qual::TransitionOutputEffect::try_get` | method (XmlPropertyType) | not bound | - | `value-conversion` |
| `qual::TransitionOutputEffect::try_into` | method (TryInto) | not bound | - | `standard` |
| `qual::TransitionOutputEffect::type_id` | method (Any) | not bound | - | `standard` |
| `qual::get_outputs_from_transition` | fn | not bound | - | `exception` |
| `req::ChangedMath` | struct | bound | ChangedMath | `wrapper-type` |
| `req::ChangedMath::CONSTRUCT` | associatedconstant (SbmlObject) | not bound | - | `associated-fn-pointer` |
| `req::ChangedMath::ELEMENT_NAME` | associatedconstant (SbmlObject) | bound | ChangedMath.ELEMENT_NAME | `sbml-object-identity` |
| `req::ChangedMath::ELEMENT_NAMESPACE` | associatedconstant (SbmlObject) | bound | ChangedMath.ELEMENT_NAMESPACE | `sbml-object-identity` |
| `req::ChangedMath::Error` | associatedtype (TryFrom) | not bound | - | `standard` |
| `req::ChangedMath::Owned` | associatedtype (ToOwned) | not bound | - | `standard` |
| `req::ChangedMath::XSI_TYPE` | associatedconstant (SbmlObject) | bound | ChangedMath.XSI_TYPE | `sbml-object-identity` |
| `req::ChangedMath::__clone_box` | method (DynClone) | not bound | - | `standard` |
| `req::ChangedMath::annotation` | method (SBase) | bound | ChangedMath.annotation | `trait-accessor` |
| `req::ChangedMath::borrow` | method (Borrow) | not bound | - | `standard` |
| `req::ChangedMath::borrow_mut` | method (BorrowMut) | not bound | - | `standard` |
| `req::ChangedMath::cast` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `req::ChangedMath::cast_or_activate` | method (ExtensionCast) | not bound | - | `blanket-cast` |
| `req::ChangedMath::cbo_term` | method (SBase) | bound | ChangedMath.cbo_term | `trait-accessor` |
| `req::ChangedMath::changed_by` | method | bound | ChangedMath.changed_by | `property` |
| `req::ChangedMath::changed_maths` | method (SBase) | bound | ChangedMath.changed_maths | `trait-accessor` |
| `req::ChangedMath::clone` | method (Clone) | not bound | - | `standard` |
| `req::ChangedMath::clone_from` | method (Clone) | not bound | - | `standard` |
| `req::ChangedMath::clone_into` | method (ToOwned) | not bound | - | `standard` |
| `req::ChangedMath::clone_to_uninit` | method (CloneToUninit) | not bound | - | `standard` |
| `req::ChangedMath::dimensions` | method (SBase) | bound | ChangedMath.dimensions | `trait-accessor` |
| `req::ChangedMath::element_names` | method (SbmlObject) | bound | ChangedMath.element_names | `sbml-object-identity` |
| `req::ChangedMath::fmt` | method (Debug) | not bound | - | `standard` |
| `req::ChangedMath::from` | method (From) | not bound | - | `standard` |
| `req::ChangedMath::id` | method | bound | ChangedMath.id | `property` |
| `req::ChangedMath::indices` | method (SBase) | bound | ChangedMath.indices | `trait-accessor` |
| `req::ChangedMath::into` | method (Into) | not bound | - | `standard` |
| `req::ChangedMath::is_element` | method (SbmlObject) | bound | ChangedMath.is_element | `sbml-object-identity` |
| `req::ChangedMath::matches_element` | method (SbmlObject) | bound | ChangedMath.matches_element | `sbml-object-identity` |
| `req::ChangedMath::meta_id` | method (SBase) | bound | ChangedMath.meta_id | `trait-accessor` |
| `req::ChangedMath::name` | method | bound | ChangedMath.name | `property` |
| `req::ChangedMath::new` | method | bound | ChangedMath.new | `constructor` |
| `req::ChangedMath::new_empty` | method | bound | ChangedMath.new_empty | `constructor` |
| `req::ChangedMath::notes` | method (SBase) | bound | ChangedMath.notes | `trait-accessor` |
| `req::ChangedMath::replaced_by` | method (SBase) | bound | ChangedMath.replaced_by | `trait-accessor` |
| `req::ChangedMath::replaced_elements` | method (SBase) | bound | ChangedMath.replaced_elements | `trait-accessor` |
| `req::ChangedMath::sbml_root` | method (SBase) | bound | ChangedMath.sbml_root | `sbase` |
| `req::ChangedMath::sbo_term` | method (SBase) | bound | ChangedMath.sbo_term | `trait-accessor` |
| `req::ChangedMath::to_owned` | method (ToOwned) | not bound | - | `standard` |
| `req::ChangedMath::try_from` | method (TryFrom) | not bound | - | `standard` |
| `req::ChangedMath::try_from_element` | method (SbmlObject) | bound | ChangedMath.try_from_element | `sbml-object-identity` |
| `req::ChangedMath::try_into` | method (TryInto) | not bound | - | `standard` |
| `req::ChangedMath::type_id` | method (Any) | not bound | - | `standard` |
| `req::ChangedMath::uncertainties` | method (SBase) | bound | ChangedMath.uncertainties | `trait-accessor` |
| `req::ChangedMath::uncertainty` | method (SBase) | bound | ChangedMath.uncertainty | `trait-accessor` |
| `req::ChangedMath::viable_without_change` | method | bound | ChangedMath.viable_without_change | `property` |
| `req::ChangedMath::xml_element` | method (XmlWrapper) | bound | ChangedMath.element | `xml-wrapper` |
| `written_url_of` | fn | bound | written_url_of | `free-fn` |
| `xml::Child` | struct | not bound | - | `view-struct` |
| `xml::Child::Error` | associatedtype (TryFrom) | not bound | - | `view-struct` |
| `xml::Child::borrow` | method (Borrow) | not bound | - | `view-struct` |
| `xml::Child::borrow_mut` | method (BorrowMut) | not bound | - | `view-struct` |
| `xml::Child::clear_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::Child::fmt` | method (Debug) | not bound | - | `view-struct` |
| `xml::Child::from` | method (From) | not bound | - | `view-struct` |
| `xml::Child::get_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::Child::into` | method (Into) | not bound | - | `view-struct` |
| `xml::Child::namespace` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::Child::new` | method | not bound | - | `view-struct` |
| `xml::Child::parent` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::Child::qualified_name` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::Child::set_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::Child::simple_name` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::Child::try_from` | method (TryFrom) | not bound | - | `view-struct` |
| `xml::Child::try_into` | method (TryInto) | not bound | - | `view-struct` |
| `xml::Child::type_id` | method (Any) | not bound | - | `view-struct` |
| `xml::Document` | struct | bound | xml_dom.Document | `foreign` |
| `xml::Document::Err` | associatedtype (FromStr) | not bound | - | `foreign-member` |
| `xml::Document::Error` | associatedtype (TryFrom) | not bound | - | `foreign-member` |
| `xml::Document::Owned` | associatedtype (ToOwned) | not bound | - | `foreign-member` |
| `xml::Document::__clone_box` | method (DynClone) | not bound | - | `foreign-member` |
| `xml::Document::borrow` | method (Borrow) | not bound | - | `foreign-member` |
| `xml::Document::borrow_mut` | method (BorrowMut) | not bound | - | `foreign-member` |
| `xml::Document::capacity` | method | not bound | - | `foreign-member` |
| `xml::Document::clear_root` | method | not bound | - | `foreign-member` |
| `xml::Document::clone` | method (Clone) | not bound | - | `foreign-member` |
| `xml::Document::clone_from` | method (Clone) | not bound | - | `foreign-member` |
| `xml::Document::clone_into` | method (ToOwned) | not bound | - | `foreign-member` |
| `xml::Document::clone_to_uninit` | method (CloneToUninit) | not bound | - | `foreign-member` |
| `xml::Document::collect_garbage` | method | not bound | - | `foreign-member` |
| `xml::Document::create_cdata` | method | not bound | - | `foreign-member` |
| `xml::Document::create_comment` | method | not bound | - | `foreign-member` |
| `xml::Document::create_element` | method | not bound | - | `foreign-member` |
| `xml::Document::create_processing_instruction` | method | not bound | - | `foreign-member` |
| `xml::Document::create_text` | method | not bound | - | `foreign-member` |
| `xml::Document::default` | method (Default) | not bound | - | `foreign-member` |
| `xml::Document::eq` | method (PartialEq) | not bound | - | `foreign-member` |
| `xml::Document::fmt` | method (Debug) | not bound | - | `foreign-member` |
| `xml::Document::from` | method (From) | not bound | - | `foreign-member` |
| `xml::Document::from_str` | method (FromStr) | not bound | - | `foreign-member` |
| `xml::Document::gc_config` | method | not bound | - | `foreign-member` |
| `xml::Document::hash` | method (Hash) | not bound | - | `foreign-member` |
| `xml::Document::hash_slice` | method (Hash) | not bound | - | `foreign-member` |
| `xml::Document::into` | method (Into) | not bound | - | `foreign-member` |
| `xml::Document::is_valid` | method | not bound | - | `foreign-member` |
| `xml::Document::ne` | method (PartialEq) | not bound | - | `foreign-member` |
| `xml::Document::new` | method | not bound | - | `foreign-member` |
| `xml::Document::node` | method | not bound | - | `foreign-member` |
| `xml::Document::node_count` | method | not bound | - | `foreign-member` |
| `xml::Document::nodes` | method | not bound | - | `foreign-member` |
| `xml::Document::parse_bytes` | method | not bound | - | `foreign-member` |
| `xml::Document::parse_file` | method | not bound | - | `foreign-member` |
| `xml::Document::parse_reader` | method | not bound | - | `foreign-member` |
| `xml::Document::parse_string` | method | not bound | - | `foreign-member` |
| `xml::Document::ptr_eq` | method | not bound | - | `foreign-member` |
| `xml::Document::root` | method | not bound | - | `foreign-member` |
| `xml::Document::set_gc_config` | method | not bound | - | `foreign-member` |
| `xml::Document::set_root` | method | not bound | - | `foreign-member` |
| `xml::Document::set_root_checked` | method | not bound | - | `foreign-member` |
| `xml::Document::set_xml_declaration` | method | not bound | - | `foreign-member` |
| `xml::Document::to_owned` | method (ToOwned) | not bound | - | `foreign-member` |
| `xml::Document::try_from` | method (TryFrom) | not bound | - | `foreign-member` |
| `xml::Document::try_into` | method (TryInto) | not bound | - | `foreign-member` |
| `xml::Document::type_id` | method (Any) | not bound | - | `foreign-member` |
| `xml::Document::validate` | method | not bound | - | `foreign-member` |
| `xml::Document::validation_errors` | method | not bound | - | `foreign-member` |
| `xml::Document::with_gc_config` | method | not bound | - | `foreign-member` |
| `xml::Document::write_file` | method | not bound | - | `foreign-member` |
| `xml::Document::write_file_with` | method | not bound | - | `foreign-member` |
| `xml::Document::write_string` | method | not bound | - | `foreign-member` |
| `xml::Document::write_string_with` | method | not bound | - | `foreign-member` |
| `xml::Document::write_to` | method | not bound | - | `foreign-member` |
| `xml::Document::write_to_with` | method | not bound | - | `foreign-member` |
| `xml::Document::xml_declaration` | method | not bound | - | `foreign-member` |
| `xml::DynamicChild` | struct | not bound | - | `view-struct` |
| `xml::DynamicChild::Error` | associatedtype (TryFrom) | not bound | - | `view-struct` |
| `xml::DynamicChild::borrow` | method (Borrow) | not bound | - | `view-struct` |
| `xml::DynamicChild::borrow_mut` | method (BorrowMut) | not bound | - | `view-struct` |
| `xml::DynamicChild::clear_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::DynamicChild::fmt` | method (Debug) | not bound | - | `view-struct` |
| `xml::DynamicChild::from` | method (From) | not bound | - | `view-struct` |
| `xml::DynamicChild::get_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::DynamicChild::into` | method (Into) | not bound | - | `view-struct` |
| `xml::DynamicChild::namespace` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::DynamicChild::new` | method | not bound | - | `view-struct` |
| `xml::DynamicChild::parent` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::DynamicChild::qualified_name` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::DynamicChild::set_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::DynamicChild::simple_name` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::DynamicChild::try_from` | method (TryFrom) | not bound | - | `view-struct` |
| `xml::DynamicChild::try_into` | method (TryInto) | not bound | - | `view-struct` |
| `xml::DynamicChild::type_id` | method (Any) | not bound | - | `view-struct` |
| `xml::DynamicProperty` | struct | not bound | - | `view-struct` |
| `xml::DynamicProperty::Error` | associatedtype (TryFrom) | not bound | - | `view-struct` |
| `xml::DynamicProperty::borrow` | method (Borrow) | not bound | - | `view-struct` |
| `xml::DynamicProperty::borrow_mut` | method (BorrowMut) | not bound | - | `view-struct` |
| `xml::DynamicProperty::clear` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::DynamicProperty::element` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::DynamicProperty::fmt` | method (Debug) | not bound | - | `view-struct` |
| `xml::DynamicProperty::from` | method (From) | not bound | - | `view-struct` |
| `xml::DynamicProperty::get_checked` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::DynamicProperty::get_raw` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::DynamicProperty::into` | method (Into) | not bound | - | `view-struct` |
| `xml::DynamicProperty::is_set` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::DynamicProperty::new` | method | not bound | - | `view-struct` |
| `xml::DynamicProperty::qualified_name` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::DynamicProperty::set_raw` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::DynamicProperty::simple_name` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::DynamicProperty::try_from` | method (TryFrom) | not bound | - | `view-struct` |
| `xml::DynamicProperty::try_into` | method (TryInto) | not bound | - | `view-struct` |
| `xml::DynamicProperty::type_id` | method (Any) | not bound | - | `view-struct` |
| `xml::Namespace` | type | not bound | - | `type-alias` |
| `xml::OptionalChild` | struct | not bound | - | `view-struct` |
| `xml::OptionalChild::Error` | associatedtype (TryFrom) | not bound | - | `view-struct` |
| `xml::OptionalChild::borrow` | method (Borrow) | not bound | - | `view-struct` |
| `xml::OptionalChild::borrow_mut` | method (BorrowMut) | not bound | - | `view-struct` |
| `xml::OptionalChild::clear` | method (OptionalXmlChild) | not bound | - | `view-struct` |
| `xml::OptionalChild::clear_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalChild::ensure` | method (XmlChildDefault) | not bound | - | `view-struct` |
| `xml::OptionalChild::fmt` | method (Debug) | not bound | - | `view-struct` |
| `xml::OptionalChild::from` | method (From) | not bound | - | `view-struct` |
| `xml::OptionalChild::get` | method (OptionalXmlChild) | not bound | - | `view-struct` |
| `xml::OptionalChild::get_or_create` | method (XmlChildDefault) | not bound | - | `view-struct` |
| `xml::OptionalChild::get_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalChild::into` | method (Into) | not bound | - | `view-struct` |
| `xml::OptionalChild::is_set` | method (OptionalXmlChild) | not bound | - | `view-struct` |
| `xml::OptionalChild::namespace` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalChild::new` | method | not bound | - | `view-struct` |
| `xml::OptionalChild::parent` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalChild::qualified_name` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalChild::set` | method (OptionalXmlChild) | not bound | - | `view-struct` |
| `xml::OptionalChild::set_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalChild::simple_name` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalChild::try_from` | method (TryFrom) | not bound | - | `view-struct` |
| `xml::OptionalChild::try_into` | method (TryInto) | not bound | - | `view-struct` |
| `xml::OptionalChild::type_id` | method (Any) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild` | struct | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::Error` | associatedtype (TryFrom) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::borrow` | method (Borrow) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::borrow_mut` | method (BorrowMut) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::clear` | method (OptionalXmlChild) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::clear_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::ensure` | method (XmlChildDefault) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::fmt` | method (Debug) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::from` | method (From) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::get` | method (OptionalXmlChild) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::get_or_create` | method (XmlChildDefault) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::get_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::into` | method (Into) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::is_set` | method (OptionalXmlChild) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::namespace` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::new` | method | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::parent` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::qualified_name` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::set` | method (OptionalXmlChild) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::set_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::simple_name` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::try_from` | method (TryFrom) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::try_into` | method (TryInto) | not bound | - | `view-struct` |
| `xml::OptionalDynamicChild::type_id` | method (Any) | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty` | struct | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::Error` | associatedtype (TryFrom) | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::borrow` | method (Borrow) | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::borrow_mut` | method (BorrowMut) | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::clear` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::element` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::fmt` | method (Debug) | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::from` | method (From) | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::get` | method (OptionalXmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::get_checked` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::get_raw` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::into` | method (Into) | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::is_set` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::new` | method | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::qualified_name` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::set` | method (OptionalXmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::set_raw` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::set_some` | method (OptionalXmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::simple_name` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::try_from` | method (TryFrom) | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::try_into` | method (TryInto) | not bound | - | `view-struct` |
| `xml::OptionalDynamicProperty::type_id` | method (Any) | not bound | - | `view-struct` |
| `xml::OptionalProperty` | struct | not bound | - | `view-struct` |
| `xml::OptionalProperty::Error` | associatedtype (TryFrom) | not bound | - | `view-struct` |
| `xml::OptionalProperty::borrow` | method (Borrow) | not bound | - | `view-struct` |
| `xml::OptionalProperty::borrow_mut` | method (BorrowMut) | not bound | - | `view-struct` |
| `xml::OptionalProperty::clear` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalProperty::element` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalProperty::fmt` | method (Debug) | not bound | - | `view-struct` |
| `xml::OptionalProperty::from` | method (From) | not bound | - | `view-struct` |
| `xml::OptionalProperty::get` | method (OptionalXmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalProperty::get_checked` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalProperty::get_raw` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalProperty::into` | method (Into) | not bound | - | `view-struct` |
| `xml::OptionalProperty::is_set` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalProperty::new` | method | not bound | - | `view-struct` |
| `xml::OptionalProperty::qualified_name` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalProperty::set` | method (OptionalXmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalProperty::set_raw` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalProperty::set_some` | method (OptionalXmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalProperty::simple_name` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalProperty::try_from` | method (TryFrom) | not bound | - | `view-struct` |
| `xml::OptionalProperty::try_into` | method (TryInto) | not bound | - | `view-struct` |
| `xml::OptionalProperty::type_id` | method (Any) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild` | struct | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::Error` | associatedtype (TryFrom) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::borrow` | method (Borrow) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::borrow_mut` | method (BorrowMut) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::clear` | method (OptionalXmlChild) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::clear_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::ensure` | method (XmlChildDefault) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::fmt` | method (Debug) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::from` | method (From) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::get` | method (OptionalXmlChild) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::get_or_create` | method (XmlChildDefault) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::get_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::into` | method (Into) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::is_set` | method (OptionalXmlChild) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::namespace` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::new` | method | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::new_object_model` | method | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::new_with_alternate_names` | method | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::parent` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::qualified_name` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::set` | method (OptionalXmlChild) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::set_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::simple_name` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::try_from` | method (TryFrom) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::try_into` | method (TryInto) | not bound | - | `view-struct` |
| `xml::OptionalSbmlChild::type_id` | method (Any) | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty` | struct | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::Error` | associatedtype (TryFrom) | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::borrow` | method (Borrow) | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::borrow_mut` | method (BorrowMut) | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::clear` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::element` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::fmt` | method (Debug) | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::from` | method (From) | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::get` | method (OptionalXmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::get_checked` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::get_raw` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::into` | method (Into) | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::is_set` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::new` | method | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::qualified_name` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::set` | method (OptionalXmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::set_raw` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::set_some` | method (OptionalXmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::simple_name` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::try_from` | method (TryFrom) | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::try_into` | method (TryInto) | not bound | - | `view-struct` |
| `xml::OptionalSbmlProperty::type_id` | method (Any) | not bound | - | `view-struct` |
| `xml::OptionalXmlChild` | trait | not bound | - | `trait` |
| `xml::OptionalXmlProperty` | trait | not bound | - | `trait` |
| `xml::Property` | struct | not bound | - | `view-struct` |
| `xml::Property::Error` | associatedtype (TryFrom) | not bound | - | `view-struct` |
| `xml::Property::borrow` | method (Borrow) | not bound | - | `view-struct` |
| `xml::Property::borrow_mut` | method (BorrowMut) | not bound | - | `view-struct` |
| `xml::Property::clear` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::Property::element` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::Property::fmt` | method (Debug) | not bound | - | `view-struct` |
| `xml::Property::from` | method (From) | not bound | - | `view-struct` |
| `xml::Property::get_checked` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::Property::get_raw` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::Property::into` | method (Into) | not bound | - | `view-struct` |
| `xml::Property::is_set` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::Property::new` | method | not bound | - | `view-struct` |
| `xml::Property::qualified_name` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::Property::set_raw` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::Property::simple_name` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::Property::try_from` | method (TryFrom) | not bound | - | `view-struct` |
| `xml::Property::try_into` | method (TryInto) | not bound | - | `view-struct` |
| `xml::Property::type_id` | method (Any) | not bound | - | `view-struct` |
| `xml::RequiredChild` | struct | not bound | - | `view-struct` |
| `xml::RequiredChild::Error` | associatedtype (TryFrom) | not bound | - | `view-struct` |
| `xml::RequiredChild::borrow` | method (Borrow) | not bound | - | `view-struct` |
| `xml::RequiredChild::borrow_mut` | method (BorrowMut) | not bound | - | `view-struct` |
| `xml::RequiredChild::clear_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredChild::fmt` | method (Debug) | not bound | - | `view-struct` |
| `xml::RequiredChild::from` | method (From) | not bound | - | `view-struct` |
| `xml::RequiredChild::get` | method (RequiredXmlChild) | not bound | - | `view-struct` |
| `xml::RequiredChild::get_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredChild::into` | method (Into) | not bound | - | `view-struct` |
| `xml::RequiredChild::namespace` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredChild::new` | method | not bound | - | `view-struct` |
| `xml::RequiredChild::parent` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredChild::qualified_name` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredChild::set` | method (RequiredXmlChild) | not bound | - | `view-struct` |
| `xml::RequiredChild::set_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredChild::simple_name` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredChild::try_from` | method (TryFrom) | not bound | - | `view-struct` |
| `xml::RequiredChild::try_into` | method (TryInto) | not bound | - | `view-struct` |
| `xml::RequiredChild::type_id` | method (Any) | not bound | - | `view-struct` |
| `xml::RequiredDynamicChild` | struct | not bound | - | `view-struct` |
| `xml::RequiredDynamicChild::Error` | associatedtype (TryFrom) | not bound | - | `view-struct` |
| `xml::RequiredDynamicChild::borrow` | method (Borrow) | not bound | - | `view-struct` |
| `xml::RequiredDynamicChild::borrow_mut` | method (BorrowMut) | not bound | - | `view-struct` |
| `xml::RequiredDynamicChild::clear_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredDynamicChild::fmt` | method (Debug) | not bound | - | `view-struct` |
| `xml::RequiredDynamicChild::from` | method (From) | not bound | - | `view-struct` |
| `xml::RequiredDynamicChild::get` | method (RequiredXmlChild) | not bound | - | `view-struct` |
| `xml::RequiredDynamicChild::get_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredDynamicChild::into` | method (Into) | not bound | - | `view-struct` |
| `xml::RequiredDynamicChild::namespace` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredDynamicChild::new` | method | not bound | - | `view-struct` |
| `xml::RequiredDynamicChild::parent` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredDynamicChild::qualified_name` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredDynamicChild::set` | method (RequiredXmlChild) | not bound | - | `view-struct` |
| `xml::RequiredDynamicChild::set_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredDynamicChild::simple_name` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredDynamicChild::try_from` | method (TryFrom) | not bound | - | `view-struct` |
| `xml::RequiredDynamicChild::try_into` | method (TryInto) | not bound | - | `view-struct` |
| `xml::RequiredDynamicChild::type_id` | method (Any) | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty` | struct | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty::Error` | associatedtype (TryFrom) | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty::borrow` | method (Borrow) | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty::borrow_mut` | method (BorrowMut) | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty::clear` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty::element` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty::fmt` | method (Debug) | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty::from` | method (From) | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty::get` | method (RequiredXmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty::get_checked` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty::get_raw` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty::into` | method (Into) | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty::is_set` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty::new` | method | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty::qualified_name` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty::set` | method (RequiredXmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty::set_raw` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty::simple_name` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty::try_from` | method (TryFrom) | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty::try_into` | method (TryInto) | not bound | - | `view-struct` |
| `xml::RequiredDynamicProperty::type_id` | method (Any) | not bound | - | `view-struct` |
| `xml::RequiredProperty` | struct | not bound | - | `view-struct` |
| `xml::RequiredProperty::Error` | associatedtype (TryFrom) | not bound | - | `view-struct` |
| `xml::RequiredProperty::borrow` | method (Borrow) | not bound | - | `view-struct` |
| `xml::RequiredProperty::borrow_mut` | method (BorrowMut) | not bound | - | `view-struct` |
| `xml::RequiredProperty::clear` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredProperty::element` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredProperty::fmt` | method (Debug) | not bound | - | `view-struct` |
| `xml::RequiredProperty::from` | method (From) | not bound | - | `view-struct` |
| `xml::RequiredProperty::get` | method (RequiredXmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredProperty::get_checked` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredProperty::get_raw` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredProperty::into` | method (Into) | not bound | - | `view-struct` |
| `xml::RequiredProperty::is_set` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredProperty::new` | method | not bound | - | `view-struct` |
| `xml::RequiredProperty::qualified_name` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredProperty::set` | method (RequiredXmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredProperty::set_raw` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredProperty::simple_name` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredProperty::try_from` | method (TryFrom) | not bound | - | `view-struct` |
| `xml::RequiredProperty::try_into` | method (TryInto) | not bound | - | `view-struct` |
| `xml::RequiredProperty::type_id` | method (Any) | not bound | - | `view-struct` |
| `xml::RequiredSbmlChild` | struct | not bound | - | `view-struct` |
| `xml::RequiredSbmlChild::Error` | associatedtype (TryFrom) | not bound | - | `view-struct` |
| `xml::RequiredSbmlChild::borrow` | method (Borrow) | not bound | - | `view-struct` |
| `xml::RequiredSbmlChild::borrow_mut` | method (BorrowMut) | not bound | - | `view-struct` |
| `xml::RequiredSbmlChild::clear_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredSbmlChild::fmt` | method (Debug) | not bound | - | `view-struct` |
| `xml::RequiredSbmlChild::from` | method (From) | not bound | - | `view-struct` |
| `xml::RequiredSbmlChild::get` | method (RequiredXmlChild) | not bound | - | `view-struct` |
| `xml::RequiredSbmlChild::get_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredSbmlChild::into` | method (Into) | not bound | - | `view-struct` |
| `xml::RequiredSbmlChild::namespace` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredSbmlChild::new` | method | not bound | - | `view-struct` |
| `xml::RequiredSbmlChild::parent` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredSbmlChild::qualified_name` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredSbmlChild::set` | method (RequiredXmlChild) | not bound | - | `view-struct` |
| `xml::RequiredSbmlChild::set_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredSbmlChild::simple_name` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::RequiredSbmlChild::try_from` | method (TryFrom) | not bound | - | `view-struct` |
| `xml::RequiredSbmlChild::try_into` | method (TryInto) | not bound | - | `view-struct` |
| `xml::RequiredSbmlChild::type_id` | method (Any) | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty` | struct | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty::Error` | associatedtype (TryFrom) | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty::borrow` | method (Borrow) | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty::borrow_mut` | method (BorrowMut) | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty::clear` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty::element` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty::fmt` | method (Debug) | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty::from` | method (From) | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty::get` | method (RequiredXmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty::get_checked` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty::get_raw` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty::into` | method (Into) | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty::is_set` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty::new` | method | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty::qualified_name` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty::set` | method (RequiredXmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty::set_raw` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty::simple_name` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty::try_from` | method (TryFrom) | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty::try_into` | method (TryInto) | not bound | - | `view-struct` |
| `xml::RequiredSbmlProperty::type_id` | method (Any) | not bound | - | `view-struct` |
| `xml::RequiredXmlChild` | trait | not bound | - | `trait` |
| `xml::RequiredXmlProperty` | trait | not bound | - | `trait` |
| `xml::SbmlChild` | struct | not bound | - | `view-struct` |
| `xml::SbmlChild::Error` | associatedtype (TryFrom) | not bound | - | `view-struct` |
| `xml::SbmlChild::borrow` | method (Borrow) | not bound | - | `view-struct` |
| `xml::SbmlChild::borrow_mut` | method (BorrowMut) | not bound | - | `view-struct` |
| `xml::SbmlChild::clear_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::SbmlChild::fmt` | method (Debug) | not bound | - | `view-struct` |
| `xml::SbmlChild::from` | method (From) | not bound | - | `view-struct` |
| `xml::SbmlChild::get_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::SbmlChild::into` | method (Into) | not bound | - | `view-struct` |
| `xml::SbmlChild::namespace` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::SbmlChild::new` | method | not bound | - | `view-struct` |
| `xml::SbmlChild::new_object_model` | method | not bound | - | `view-struct` |
| `xml::SbmlChild::new_with_alternate_names` | method | not bound | - | `view-struct` |
| `xml::SbmlChild::parent` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::SbmlChild::qualified_name` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::SbmlChild::set_raw` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::SbmlChild::simple_name` | method (XmlChild) | not bound | - | `view-struct` |
| `xml::SbmlChild::try_from` | method (TryFrom) | not bound | - | `view-struct` |
| `xml::SbmlChild::try_into` | method (TryInto) | not bound | - | `view-struct` |
| `xml::SbmlChild::type_id` | method (Any) | not bound | - | `view-struct` |
| `xml::SbmlObject` | trait | not bound | - | `trait` |
| `xml::SbmlProperty` | struct | not bound | - | `view-struct` |
| `xml::SbmlProperty::Error` | associatedtype (TryFrom) | not bound | - | `view-struct` |
| `xml::SbmlProperty::borrow` | method (Borrow) | not bound | - | `view-struct` |
| `xml::SbmlProperty::borrow_mut` | method (BorrowMut) | not bound | - | `view-struct` |
| `xml::SbmlProperty::clear` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::SbmlProperty::element` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::SbmlProperty::fmt` | method (Debug) | not bound | - | `view-struct` |
| `xml::SbmlProperty::from` | method (From) | not bound | - | `view-struct` |
| `xml::SbmlProperty::get_checked` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::SbmlProperty::get_raw` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::SbmlProperty::into` | method (Into) | not bound | - | `view-struct` |
| `xml::SbmlProperty::is_sbml_core` | method | not bound | - | `view-struct` |
| `xml::SbmlProperty::is_set` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::SbmlProperty::is_the_same_package_as_element` | method | not bound | - | `view-struct` |
| `xml::SbmlProperty::new` | method | not bound | - | `view-struct` |
| `xml::SbmlProperty::qualified_name` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::SbmlProperty::set_raw` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::SbmlProperty::simple_name` | method (XmlProperty) | not bound | - | `view-struct` |
| `xml::SbmlProperty::try_from` | method (TryFrom) | not bound | - | `view-struct` |
| `xml::SbmlProperty::try_into` | method (TryInto) | not bound | - | `view-struct` |
| `xml::SbmlProperty::type_id` | method (Any) | not bound | - | `view-struct` |
| `xml::XmlChild` | trait | not bound | - | `trait` |
| `xml::XmlChildDefault` | trait | not bound | - | `trait` |
| `xml::XmlDefault` | trait | not bound | - | `trait` |
| `xml::XmlElement` | struct | not bound | - | `xml-element` |
| `xml::XmlElement::Error` | associatedtype (TryFrom) | not bound | - | `xml-element` |
| `xml::XmlElement::Owned` | associatedtype (ToOwned) | not bound | - | `xml-element` |
| `xml::XmlElement::__clone_box` | method (DynClone) | not bound | - | `xml-element` |
| `xml::XmlElement::attributes` | method | not bound | - | `xml-element` |
| `xml::XmlElement::borrow` | method (Borrow) | not bound | - | `xml-element` |
| `xml::XmlElement::borrow_mut` | method (BorrowMut) | not bound | - | `xml-element` |
| `xml::XmlElement::child_elements` | method | not bound | - | `xml-element` |
| `xml::XmlElement::child_elements_filtered` | method | not bound | - | `xml-element` |
| `xml::XmlElement::clone` | method (Clone) | not bound | - | `xml-element` |
| `xml::XmlElement::clone_from` | method (Clone) | not bound | - | `xml-element` |
| `xml::XmlElement::clone_into` | method (ToOwned) | not bound | - | `xml-element` |
| `xml::XmlElement::clone_to_uninit` | method (CloneToUninit) | not bound | - | `xml-element` |
| `xml::XmlElement::document` | method | not bound | - | `xml-element` |
| `xml::XmlElement::document_root` | method | not bound | - | `xml-element` |
| `xml::XmlElement::element` | method | not bound | - | `xml-element` |
| `xml::XmlElement::ensure_namespace` | method | not bound | - | `xml-element` |
| `xml::XmlElement::eq` | method (PartialEq) | not bound | - | `xml-element` |
| `xml::XmlElement::fmt` | method (Debug) | not bound | - | `xml-element` |
| `xml::XmlElement::from` | method (From) | not bound | - | `xml-element` |
| `xml::XmlElement::full_name` | method | not bound | - | `xml-element` |
| `xml::XmlElement::get_attribute` | method | not bound | - | `xml-element` |
| `xml::XmlElement::get_child_at` | method | not bound | - | `xml-element` |
| `xml::XmlElement::has_attribute` | method | not bound | - | `xml-element` |
| `xml::XmlElement::into` | method (Into) | not bound | - | `xml-element` |
| `xml::XmlElement::into_element` | method | not bound | - | `xml-element` |
| `xml::XmlElement::namespace_url` | method | not bound | - | `xml-element` |
| `xml::XmlElement::ne` | method (PartialEq) | not bound | - | `xml-element` |
| `xml::XmlElement::new` | method | not bound | - | `xml-element` |
| `xml::XmlElement::new_qualified` | method | not bound | - | `xml-element` |
| `xml::XmlElement::parent` | method | not bound | - | `xml-element` |
| `xml::XmlElement::qualified_name` | method | not bound | - | `xml-element` |
| `xml::XmlElement::recursive_child_elements` | method | not bound | - | `xml-element` |
| `xml::XmlElement::recursive_child_elements_filtered` | method | not bound | - | `xml-element` |
| `xml::XmlElement::set_text_content` | method | not bound | - | `xml-element` |
| `xml::XmlElement::tag_name` | method | not bound | - | `xml-element` |
| `xml::XmlElement::text_content` | method | not bound | - | `xml-element` |
| `xml::XmlElement::to_owned` | method (ToOwned) | not bound | - | `xml-element` |
| `xml::XmlElement::try_from` | method (TryFrom) | not bound | - | `xml-element` |
| `xml::XmlElement::try_into` | method (TryInto) | not bound | - | `xml-element` |
| `xml::XmlElement::type_id` | method (Any) | not bound | - | `xml-element` |
| `xml::XmlElement::xml_element` | method (XmlWrapper) | not bound | - | `xml-element` |
| `xml::XmlList` | struct | not bound | - | `view-struct` |
| `xml::XmlList::Error` | associatedtype (TryFrom) | not bound | - | `view-struct` |
| `xml::XmlList::IntoIter` | associatedtype (IntoIterator) | not bound | - | `view-struct` |
| `xml::XmlList::Item` | associatedtype (IntoIterator) | not bound | - | `view-struct` |
| `xml::XmlList::Owned` | associatedtype (ToOwned) | not bound | - | `view-struct` |
| `xml::XmlList::__clone_box` | method (DynClone) | not bound | - | `view-struct` |
| `xml::XmlList::annotation` | method (SBase) | not bound | - | `view-struct` |
| `xml::XmlList::as_vec` | method | not bound | - | `view-struct` |
| `xml::XmlList::borrow` | method (Borrow) | not bound | - | `view-struct` |
| `xml::XmlList::borrow_mut` | method (BorrowMut) | not bound | - | `view-struct` |
| `xml::XmlList::cbo_term` | method (SBase) | not bound | - | `view-struct` |
| `xml::XmlList::changed_maths` | method (SBase) | not bound | - | `view-struct` |
| `xml::XmlList::clone` | method (Clone) | not bound | - | `view-struct` |
| `xml::XmlList::clone_from` | method (Clone) | not bound | - | `view-struct` |
| `xml::XmlList::clone_into` | method (ToOwned) | not bound | - | `view-struct` |
| `xml::XmlList::clone_to_uninit` | method (CloneToUninit) | not bound | - | `view-struct` |
| `xml::XmlList::dimensions` | method (SBase) | not bound | - | `view-struct` |
| `xml::XmlList::ensure` | method (XmlChildDefault) | not bound | - | `view-struct` |
| `xml::XmlList::fmt` | method (Debug) | not bound | - | `view-struct` |
| `xml::XmlList::from` | method (From) | not bound | - | `view-struct` |
| `xml::XmlList::get` | method | not bound | - | `view-struct` |
| `xml::XmlList::get_checked` | method | not bound | - | `view-struct` |
| `xml::XmlList::get_or_create` | method (XmlChildDefault) | not bound | - | `view-struct` |
| `xml::XmlList::id` | method (SBase) | not bound | - | `view-struct` |
| `xml::XmlList::indices` | method (SBase) | not bound | - | `view-struct` |
| `xml::XmlList::insert` | method | not bound | - | `view-struct` |
| `xml::XmlList::into` | method (Into) | not bound | - | `view-struct` |
| `xml::XmlList::into_iter` | method (IntoIterator) | not bound | - | `view-struct` |
| `xml::XmlList::is_empty` | method | not bound | - | `view-struct` |
| `xml::XmlList::iter` | method | not bound | - | `view-struct` |
| `xml::XmlList::len` | method | not bound | - | `view-struct` |
| `xml::XmlList::meta_id` | method (SBase) | not bound | - | `view-struct` |
| `xml::XmlList::name` | method (SBase) | not bound | - | `view-struct` |
| `xml::XmlList::notes` | method (SBase) | not bound | - | `view-struct` |
| `xml::XmlList::pop` | method | not bound | - | `view-struct` |
| `xml::XmlList::push` | method | not bound | - | `view-struct` |
| `xml::XmlList::remove` | method | not bound | - | `view-struct` |
| `xml::XmlList::replaced_by` | method (SBase) | not bound | - | `view-struct` |
| `xml::XmlList::replaced_elements` | method (SBase) | not bound | - | `view-struct` |
| `xml::XmlList::sbml_root` | method (SBase) | not bound | - | `view-struct` |
| `xml::XmlList::sbo_term` | method (SBase) | not bound | - | `view-struct` |
| `xml::XmlList::to_owned` | method (ToOwned) | not bound | - | `view-struct` |
| `xml::XmlList::top` | method | not bound | - | `view-struct` |
| `xml::XmlList::try_from` | method (TryFrom) | not bound | - | `view-struct` |
| `xml::XmlList::try_into` | method (TryInto) | not bound | - | `view-struct` |
| `xml::XmlList::type_id` | method (Any) | not bound | - | `view-struct` |
| `xml::XmlList::uncertainties` | method (SBase) | not bound | - | `view-struct` |
| `xml::XmlList::uncertainty` | method (SBase) | not bound | - | `view-struct` |
| `xml::XmlList::xml_element` | method (XmlWrapper) | not bound | - | `view-struct` |
| `xml::XmlNamedSubtype` | trait | not bound | - | `trait` |
| `xml::XmlProperty` | trait | not bound | - | `trait` |
| `xml::XmlPropertyType` | trait | not bound | - | `trait` |
| `xml::XmlPropertyType::set` | method (XmlPropertyType) | not bound | - | `trait` |
| `xml::XmlPropertyType::try_get` | method (XmlPropertyType) | not bound | - | `trait` |
| `xml::XmlSubtype` | trait | not bound | - | `trait` |
| `xml::XmlSupertype` | trait | not bound | - | `trait` |
| `xml::XmlWrapper` | trait | not bound | - | `trait` |
| `xml::set_xsi_type` | fn | bound | set_xsi_type | `free-fn` |

<!-- manifest:end -->

### Explicit exceptions

A few items are decided by hand rather than by a rule, because the decision is about the shape of the Python API rather than a property of the signature:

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

