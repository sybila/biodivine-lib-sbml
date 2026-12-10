# The element inventory of a package schema

`rng_inventory.py` counts the elements and attributes a RelaxNG schema of a package adds in the
package's own namespace, which is the first number a unit that types a package needs: it is the size
of the object model (the assessment's calibration is 31 to 45 lines of object model per element name)
and the list of names the element tables have to carry.

```sh
python3 scripts/rng_inventory.py /path/to/sbml-specifications/RelaxNG/sbml-groups/sbml-groups.rng
python3 scripts/rng_inventory.py .../sbml-*.rng --json > inventories.json
```

The output buckets each name by the namespace it resolves to (`package`, `core`, `mathml`, `other`)
and prints, per bucket, the raw occurrence count and the unique names. The `package` bucket is what a
typed module has to wrap; the `core` bucket is what the package adds to core elements, which this
crate discharges through `src/constants/element.rs` rather than through wrapper types.

Two cautions, both measured when this script was used for the package assessment:

* a schema can declare one element under two spellings (comp does: `sBaseRef` and the deprecated
  `sbaseRef`), so `raw` and `unique` differ and the *unique* count is the number of names;
* a schema can omit an attribute the package's prose defines (`distrib` omits nothing, but comp's
  schema omits `comp:md5`, which rules comp-20303 and comp-20309 state), so a name the specification
  discusses and this tool does not print is not automatically an error.

The script is stdlib only (it parses with `xml.etree`), takes the schema paths as arguments and
resolves each name the way the RelaxNG schemas use namespaces: an `ns` attribute on the element or
attribute, otherwise the grammar's `ns`, otherwise no namespace, plus the `xmlns:` bindings of the
file. It was written for the package assessment and is kept here so that the next specification
release can be re-measured without the assessment's scratch directory; only its argument and error
handling were adapted to the conventions of the other tools in `scripts/`.
