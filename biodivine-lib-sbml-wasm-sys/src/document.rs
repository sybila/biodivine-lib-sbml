//! The document handle of the layer: [`SbmlDocument`].
//!
//! The workbench's worker owns exactly one live document (workbench spec, section 4.1), and this
//! class is it: read, create blank, write, validate, the model child, the level and the version
//! (throwing, and the nullable `levelChecked`/`versionChecked` forms), declaring a package
//! (`activatePackage`), the declared packages and the root element (workbench spec, section
//! 5.3). Every method throws instead of trapping, and `free()` empties the handle so a use
//! after free is a clean throw.

use biodivine_lib_sbml::xml::XmlProperty;
use biodivine_lib_sbml::{
    Sbml, NS_ARRAYS, NS_COMP, NS_DISTRIB, NS_DYN, NS_FBC, NS_GROUPS, NS_LAYOUT, NS_MULTI, NS_QUAL,
    NS_REQ,
};
use wasm_bindgen::prelude::*;

use crate::class_macro;
use crate::element::XmlElement;
use crate::error::ValueFailure;
use crate::generated::core::Model;
use crate::validation::{SbmlIssue, ValidationProfile};

/// The packages the layer reports in [`SbmlDocument::packages`], as (name, namespace pair).
///
/// The list is the one the library types: the packages whose objects have a typed class. The
/// packages the library does not type (render, spatial) are not in it — the workbench shows their
/// content as raw XML with the library's `unmodelled-package` explanation (workbench spec,
/// section 1.2), and the rule table says what was checked.
const PACKAGES: &[(&str, (&str, &str))] = &[
    ("arrays", NS_ARRAYS),
    ("comp", NS_COMP),
    ("distrib", NS_DISTRIB),
    ("dyn", NS_DYN),
    ("fbc", NS_FBC),
    ("groups", NS_GROUPS),
    ("layout", NS_LAYOUT),
    ("multi", NS_MULTI),
    ("qual", NS_QUAL),
    ("req", NS_REQ),
];

/// One open SBML document: the only live document of the workbench's worker.
#[wasm_bindgen]
pub struct SbmlDocument {
    inner: Option<Sbml>,
}

impl SbmlDocument {
    fn this(&self) -> Result<&Sbml, ValueFailure> {
        match &self.inner {
            Some(inner) => Ok(inner),
            None => Err(ValueFailure::freed("SbmlDocument")),
        }
    }

    /// The library handle, or the failure of a freed document. The references bridge
    /// (`src/references.rs`, task A4) reads it to reach the model the scan and the rename walk.
    pub(crate) fn handle(&self) -> Result<&Sbml, ValueFailure> {
        self.this()
    }
}

impl SbmlDocument {
    /// Empties the handle, for a Rust caller: every later method fails with the
    /// `SbmlFreedError` instead of trapping. It is not exported: JavaScript's `free()` is the
    /// one `wasm-bindgen` generates, which releases the object.
    pub fn free(&mut self) {
        self.inner = None;
    }
}

#[wasm_bindgen]
impl SbmlDocument {
    /// Reads a document from XML text.
    ///
    /// Fails when the text is not a well-formed XML 1.0 document (the message is the parser's);
    /// a document that *is* well-formed XML but is not valid SBML reads like any other — its
    /// problems are the report of [`validate`](SbmlDocument::validate), not a refusal (workbench
    /// spec, section 8, F-OPEN).
    #[wasm_bindgen]
    pub fn read(text: &str) -> Result<SbmlDocument, ValueFailure> {
        match Sbml::read_str(text) {
            Ok(document) => Ok(SbmlDocument {
                inner: Some(document),
            }),
            Err(error) => Err(ValueFailure::new("", None, error.to_string())),
        }
    }

    /// A blank Level 3 Version 2 document: one `<sbml>` root with a `level` and a `version`, no
    /// model yet (workbench spec, section 8, F-EDIT "New model").
    #[wasm_bindgen(js_name = createBlank)]
    pub fn create_blank() -> SbmlDocument {
        SbmlDocument {
            inner: Some(Sbml::default()),
        }
    }

    /// Serialises the document.
    ///
    /// The formatting *inside* tags is normalised (attribute order changes, attributes split over
    /// lines are joined) while the content is preserved; the workbench tells the user this when
    /// saving (workbench spec, section 8, F-SAVE).
    #[wasm_bindgen(js_name = toXmlString)]
    pub fn to_xml_string(&self) -> Result<String, ValueFailure> {
        self.this()?
            .to_xml_string()
            .map_err(|error| ValueFailure::new("", None, error.to_string()))
    }

    /// The validation report: every issue the library's checks found, each carrying a handle to
    /// the element it concerns.
    ///
    /// An empty report means *no issues found by the checks this library implements* — the UI copy
    /// says exactly that and links the coverage box (workbench spec, section 10.3).
    #[wasm_bindgen]
    pub fn validate(&self) -> Result<Vec<SbmlIssue>, ValueFailure> {
        self.this()?
            .validate()
            .map(|issues| issues.into_iter().map(SbmlIssue::from_rust).collect())
            .map_err(|error| ValueFailure::new("", None, error.to_string()))
    }

    /// The validation report under `profile`: every issue the library's checks found among the
    /// rules the profile holds, each carrying a handle to the element it concerns.
    ///
    /// This is [`validate`](Self::validate) with the rule selection as a parameter; the profile
    /// also decides which analyses run at all (one whose rules the profile excludes entirely is
    /// not run), and a filtered report is the complete report minus the excluded rules, in the
    /// same order. The extensions a Rust run can inject are not part of this class's surface.
    #[wasm_bindgen(js_name = validateProfile)]
    pub fn validate_profile(
        &self,
        profile: &ValidationProfile,
    ) -> Result<Vec<SbmlIssue>, ValueFailure> {
        self.this()?
            .validate_profile(&profile.inner_of()?, &[])
            .map(|issues| issues.into_iter().map(SbmlIssue::from_rust).collect())
            .map_err(|error| ValueFailure::new("", None, error.to_string()))
    }

    /// The `<model>` child of the document, or `null` when the document has none.
    #[wasm_bindgen]
    pub fn model(&self) -> Result<Option<Model>, ValueFailure> {
        Ok(class_macro::child_get(&self.this()?.model()).map(Model::from_library))
    }

    /// The declared SBML level.
    ///
    /// Fails when the attribute is missing or malformed (see [`levelChecked`](Self::level_checked)
    /// for the form that answers `null` for a missing attribute instead of throwing).
    #[wasm_bindgen]
    pub fn level(&self) -> Result<u32, ValueFailure> {
        self.level_or_version("level")
    }

    /// The declared SBML version.
    ///
    /// Fails when the attribute is missing or malformed (see [`versionChecked`](Self::version_checked)
    /// for the form that answers `null` for a missing attribute instead of throwing).
    #[wasm_bindgen]
    pub fn version(&self) -> Result<u32, ValueFailure> {
        self.level_or_version("version")
    }

    /// The declared SBML level, or `null` when the attribute is missing.
    ///
    /// The nullable form of [`level`](Self::level): it follows the Rust
    /// `Sbml::level().get_checked()` reading, so a document that does not declare a level
    /// answers `null` rather than throwing, while a value that is present but not a number
    /// still throws (with the attribute name and the raw text), as does a use after `free()`.
    #[wasm_bindgen(js_name = levelChecked)]
    pub fn level_checked(&self) -> Result<Option<u32>, ValueFailure> {
        self.level_or_version_checked("level")
    }

    /// The declared SBML version, or `null` when the attribute is missing.
    ///
    /// The nullable form of [`version`](Self::version): it follows the Rust
    /// `Sbml::version().get_checked()` reading, so a document that does not declare a version
    /// answers `null` rather than throwing, while a value that is present but not a number
    /// still throws (with the attribute name and the raw text), as does a use after `free()`.
    #[wasm_bindgen(js_name = versionChecked)]
    pub fn version_checked(&self) -> Result<Option<u32>, ValueFailure> {
        self.level_or_version_checked("version")
    }

    /// Declares the SBML package `name` in this document, so its elements and attributes can be
    /// used.
    ///
    /// `name` is one of the package identifiers [`packages`](Self::packages) reports: `arrays`,
    /// `comp`, `distrib`, `dyn`, `fbc`, `groups`, `layout`, `multi`, `qual` or `req`. The
    /// declaration is the library's `Sbml::activate_package` one: the package's conventional
    /// prefix is bound to its namespace URL on the `<sbml>` element and its `required`
    /// attribute is set to `"false"` unless it is already `"true"`. Activating a package the
    /// document already declares changes nothing. The packages the library does not type
    /// (render, spatial) have no name here, and an unknown name throws.
    #[wasm_bindgen(js_name = activatePackage)]
    pub fn activate_package(&self, name: &str) -> Result<(), ValueFailure> {
        let document = self.this()?;
        let Some((_, package)) = PACKAGES.iter().find(|(candidate, _)| *candidate == name) else {
            return Err(ValueFailure::new(
                "",
                None,
                format!(
                    "unknown SBML package `{name}`: expected one of {}",
                    PACKAGES
                        .iter()
                        .map(|(candidate, _)| *candidate)
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ));
        };
        document
            .activate_package(*package)
            .map_err(|message| ValueFailure::new("", None, message))
    }

    /// The declared packages: the typed ones the document declares, each with the prefix the
    /// document binds it to, its namespace URL, the version the URL names (when it does) and the
    /// `required` flag (workbench spec, section 5.3).
    ///
    /// The entries are `{ name, prefix, url, version, required }` objects. A package the document
    /// does not declare is absent; the packages the library does not type are not in the list at
    /// all (see [`PACKAGES`]).
    #[wasm_bindgen]
    pub fn packages(&self) -> Result<js_sys::Array, ValueFailure> {
        let array = js_sys::Array::new();
        let document = self.this()?;
        for (name, package) in PACKAGES {
            let Ok(prefix) = document.declared_package_prefix(*package) else {
                continue;
            };
            let entry = js_sys::Object::new();
            set(&entry, "name", &JsValue::from_str(name));
            set(&entry, "prefix", &JsValue::from_str(&prefix));
            // The URL that matched is the one the declaration carries; `declared_package_prefix`
            // reports the prefix, and the URL is the package's accepted one the document bound.
            let url = declared_url(document, *package).unwrap_or_default();
            set(&entry, "url", &JsValue::from_str(&url));
            set(
                &entry,
                "version",
                &match version_of_url(&url) {
                    Some(version) => JsValue::from_str(&version),
                    None => JsValue::NULL,
                },
            );
            set(
                &entry,
                "required",
                &JsValue::from_bool(required_flag(document, &url)),
            );
            array.push(&entry.into());
        }
        Ok(array)
    }

    /// The `<sbml>` root element, as the generic element handle.
    #[wasm_bindgen]
    pub fn root(&self) -> Result<XmlElement, ValueFailure> {
        Ok(XmlElement::from_rust(self.this()?.root().clone()))
    }

    fn level_or_version(&self, which: &str) -> Result<u32, ValueFailure> {
        match self.level_or_version_checked(which)? {
            Some(number) => Ok(number),
            None => Err(ValueFailure::new(
                which,
                None,
                "the document does not declare the attribute",
            )),
        }
    }

    /// The checked reading of `level`/`version`: `Ok(None)` for a missing attribute, and a
    /// [`ValueFailure`] carrying the attribute name and the raw text for a present one that is
    /// not a number (the Rust `get_checked()` reading, not a hand-rolled parse).
    fn level_or_version_checked(&self, which: &str) -> Result<Option<u32>, ValueFailure> {
        let document = self.this()?;
        let view = if which == "level" {
            document.level()
        } else {
            document.version()
        };
        match view.get_checked() {
            Ok(number) => Ok(number),
            Err(message) => Err(ValueFailure::new(
                view.simple_name(),
                view.get_raw(),
                message,
            )),
        }
    }
}

/// The namespace URL the document binds `package` to (the accepted URL of the declaration).
fn declared_url(document: &Sbml, package: (&'static str, &'static str)) -> Option<String> {
    let root = document.root().element();
    let accepted = biodivine_lib_sbml::package_urls_of(package.0);
    for binding in root.namespace_declarations().into_values().flatten() {
        let uri = binding.uri();
        let matches = match accepted {
            Some(urls) => urls.contains(&uri),
            None => uri == package.1,
        };
        if matches {
            return Some(uri.to_string());
        }
    }
    None
}

/// The version a package URL names, when it ends in `version<N>` (the package URLs do; a URL
/// without one reports `None`).
fn version_of_url(url: &str) -> Option<String> {
    let (_, rest) = url.rsplit_once("version")?;
    if !rest.is_empty() && rest.chars().all(|character| character.is_ascii_digit()) {
        Some(rest.to_string())
    } else {
        None
    }
}

/// The `<prefix>:required` attribute of the root, in the package's namespace.
fn required_flag(document: &Sbml, url: &str) -> bool {
    let root = document.root().element();
    let Ok(namespace) = biodivine_lib_xml_dom::Namespace::without_prefix(url) else {
        return false;
    };
    let Ok(name) = biodivine_lib_xml_dom::QualifiedName::with_namespace("required", &namespace)
    else {
        return false;
    };
    match root
        .attribute(&name)
        .map(|value| value.as_str().to_string())
    {
        Some(text) => text.trim() == "true",
        // A declaration without the `required` attribute declares the package as not required
        // (the specification's default); the attribute tables of the packages report a malformed
        // one as their own issue.
        None => false,
    }
}

/// Sets one property on a fresh JavaScript object (the calls cannot fail).
fn set(object: &js_sys::Object, key: &str, value: &JsValue) {
    js_sys::Reflect::set(&object.into(), &key.into(), value).ok();
}
