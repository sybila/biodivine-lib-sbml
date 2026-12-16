//! Declaration of SBML packages in an SBML document.
//!
//! An SBML package is identified by the URL of its namespace. A document declares the packages it
//! uses on the `<sbml>` element, by binding such a URL to a prefix and adding a `<prefix>:required`
//! attribute that says whether a reader has to understand the package to process the document.
//!
//! This crate writes package names with the *conventional* prefix of the package (the one the
//! package specification recommends: `fbc`, `qual`, `layout`), because the meaning of an element or
//! attribute name is fully determined by its local name and its namespace URL; the prefix that a
//! particular document happens to bind to that URL is irrelevant to every lookup, which compares
//! expanded names. The write path therefore follows a single rule:
//!
//! 1. [`Sbml::activate_package`](crate::Sbml::activate_package) makes sure the conventional prefix of the package is declared on
//!    the `<sbml>` element, which puts it in scope for the whole document, including attributes of
//!    core elements such as `<species fbc:charge="...">`.
//! 2. Every package name is built from the namespace constants of the package, through
//!    `crate::constants::namespaces::qualified_name`, never from a prefix found in the document.
//!
//! Keeping the declaration in one place is what makes the rule checkable: every writer of a package
//! name (the package-aware child and property abstractions, and a first-class view of a package
//! object) goes through it.
//!
//! Reading is namespace-aware rather than prefix-aware, so a document that binds the package URL
//! under a different prefix resolves to the same elements and attributes. Validation of the
//! package declarations themselves is a separate concern and lives in the validation layer.

use crate::constants::namespaces::{package_urls_of, qualified_name, to_xml_namespace, Namespace};
use crate::xml::XmlWrapper;
use crate::Sbml;

impl Sbml {
    /// The prefix under which the given SBML package is declared in this document.
    ///
    /// The declaration is looked up among the namespace declarations of the `<sbml>` element
    /// itself, not among the namespace bindings that are merely in scope: a document that declares
    /// a package on a nested element (for example on `<model>`) does not declare it for this
    /// function. The returned prefix is the one the document uses, which can differ from the
    /// conventional prefix of the package; it is reported as it is written, including the empty
    /// prefix of a default namespace declaration.
    ///
    /// The validation layer is this method's consumer: the package-aware checks of species and
    /// reactions compare the returned prefix with the conventional one, and the type check of an
    /// element only asks whether the package is declared at all.
    ///
    /// # Errors
    ///
    /// Returns an error when no declaration on the `<sbml>` element binds the URL of `package`, and
    /// when such a declaration exists but the document does not also carry a `required` attribute
    /// for that URL. The attribute is looked up by its expanded name, so the prefix it uses in the
    /// document does not matter.
    ///
    /// # Example
    ///
    /// ```
    /// use biodivine_lib_sbml::{Sbml, NS_FBC, NS_QUAL, URL_PACKAGE_FBC, URL_SBML_CORE};
    ///
    /// let document = Sbml::read_str(&format!(
    ///     r#"<?xml version="1.0" encoding="UTF-8"?>
    ///        <sbml xmlns="{URL_SBML_CORE}" xmlns:fbc="{URL_PACKAGE_FBC}" fbc:required="false"
    ///              level="3" version="2"/>"#
    /// ))
    /// .expect("The document is well formed.");
    ///
    /// // `fbc` is declared, and under the conventional prefix.
    /// assert_eq!(document.declared_package_prefix(NS_FBC), Ok("fbc".to_string()));
    /// // `qual` is not declared, so it has no prefix in this document.
    /// assert!(document.declared_package_prefix(NS_QUAL).is_err());
    ///
    /// // An FBC Version 3 document declares the FBC package too, even though the crate writes the
    /// // Version 2 URL: the accepted set of the package is what the lookup uses.
    /// use biodivine_lib_sbml::FBC_NAMESPACE_URLS;
    /// let fbc_v3 = FBC_NAMESPACE_URLS[2];
    /// let document = Sbml::read_str(&format!(
    ///     r#"<?xml version="1.0" encoding="UTF-8"?>
    ///        <sbml xmlns="{URL_SBML_CORE}" xmlns:flux="{fbc_v3}" flux:required="false"
    ///              level="3" version="2"/>"#
    /// ))
    /// .expect("The document is well formed.");
    /// // The prefix the document uses is reported as it is written.
    /// assert_eq!(document.declared_package_prefix(NS_FBC), Ok("flux".to_string()));
    /// ```
    pub fn declared_package_prefix(&self, package: Namespace) -> Result<String, String> {
        let element = self.xml_element().element();

        // A package has one accepted URL per published *version* (`FBC_NAMESPACE_URLS`), and a
        // document declares the version it uses: a Version 1 or Version 3 FBC document declares the
        // FBC package as much as a Version 2 one does. The declaration is therefore looked up among
        // the accepted URLs of the package, not against the one URL this crate writes with, and
        // everything below follows the URL that *matched* - an accepted Version 1 document carries
        // `fbc:required` in *its* namespace, so looking for the attribute in the Version 2 one
        // would reject a document that declares the package correctly.
        // The accepted URLs include the Level 3 Version 2 alias of each published one, which
        // libSBML writes; `is_package_namespace_of` answers for both.
        let known = package_urls_of(package.0).is_some();
        let declaration =
            element
                .namespace_declarations()
                .into_iter()
                .find(|(_prefix, binding)| {
                    let Some(binding) = binding.as_ref() else {
                        return false;
                    };
                    if known {
                        crate::constants::namespaces::is_package_namespace_of(
                            binding.uri(),
                            package.0,
                        )
                    } else {
                        binding.uri() == package.1
                    }
                });
        let Some((prefix, binding)) = declaration else {
            return Err(format!(
                "Namespace for SBML package {} does not exist.",
                package.1
            ));
        };

        let prefix = prefix.map(|it| it.as_str().to_string()).unwrap_or_default();
        let matched = binding
            .as_ref()
            .expect("The declaration was found through its binding.")
            .uri()
            .to_string();
        // The `required` attribute is looked up by its *expanded* name, i.e. by the local name
        // `required` in the namespace that matched, rather than through
        // `qualified_name(package, "required")`: the document may spell the name with any prefix it
        // likes (the example in the documentation uses `flux`), and it may bind a version of the
        // package whose URL is not the one this crate writes with.
        let has_required = element.attributes().keys().any(|name| {
            name.local_name_str() == "required"
                && name
                    .namespace()
                    .is_some_and(|namespace| namespace.uri() == matched)
        });
        if !has_required {
            return Err(format!(
                "Namespace of SBML package {matched} does not have a `required` attribute on the \
                 `<sbml>` element."
            ));
        }

        Ok(prefix)
    }

    /// Whether this document declares `package` under its conventional prefix and in the version
    /// whose typed tables this crate holds.
    ///
    /// [`declared_package_prefix`](Self::declared_package_prefix) answers the first half for *any*
    /// published version of the package, because a Version 1 or Version 3 FBC document declares the
    /// FBC package; this method answers the question the package *checks* need. Their tables, their
    /// requirements and their content models are those of one version, and a package versions its
    /// own attributes. FBC Versions 2 and 3 require `model@fbc:strict`, and Version 1's
    /// `listOfFluxBounds` is an unknown child of `<model>` in the Version 2 table. A document that
    /// declares another published version
    /// of the package is therefore not validated against this version's tables; its content is that
    /// version's business, and supporting a second version is a per-version delta in the tables.
    ///
    /// This gate and the requirement gate of the type check are a pair,
    /// and that is worth knowing before relaxing either: the required *read* of a package attribute
    /// (`Model::strict`, for example) panics when the attribute is absent, and what keeps it away from
    /// such a document is the `not-validated` short-circuit that the requirement report triggers.
    /// Relaxing this gate alone therefore turns a report into a panic on the documents whose typed
    /// view the requirement report currently removes from the walk, and relaxing the tables alone
    /// reports every requirement of this version on every other version of the package. Both
    /// directions are pinned by `strict_is_required_in_fbc_versions_two_and_three`
    /// in `src/constraint/validation/tests/package_version.rs`.
    ///
    /// The gate is about the *content model and the requirements*, and deliberately not about which
    /// rules a document is bound by: a package's value rules reach every published version of the
    /// package except the rules the document's own version's appendix leaves out, and that is
    /// `crate::constants::packages::is_withdrawn`, not this method. So a document that declares FBC
    /// Version 1 has `fbc:strict` neither required nor typed here - and is still reported under
    /// `fbc-20210` if the attribute it does carry is not a boolean.
    ///
    /// The one caller that does not use this method is the *object walk* of a package class: a rule
    /// that reads an attribute of one object and of another object of the document (FBC's `fbc:strict`
    /// rules, `fbc-20705` and its siblings) states a requirement of the document rather than a content
    /// model, so it follows the document like the value rules do and asks
    /// [`declares_package`](Self::declares_package) instead. The two questions are kept apart
    /// deliberately: applying the *tables* to another version's document would report that version's
    /// legal content as unknown, while keeping the cross-element rules away from it reports a document
    /// the suite expects to be reported as clean.
    ///
    /// # Example
    ///
    /// ```
    /// use biodivine_lib_sbml::{FBC_NAMESPACE_URLS, Sbml, NS_FBC, URL_SBML_CORE};
    ///
    /// let document = Sbml::read_str(&format!(
    ///     r#"<?xml version="1.0" encoding="UTF-8"?>
    ///        <sbml xmlns="{URL_SBML_CORE}" xmlns:fbc="{}" fbc:required="false"
    ///              level="3" version="1"/>"#,
    ///     FBC_NAMESPACE_URLS[2]
    /// ))
    /// .expect("The document is well formed.");
    /// // The FBC package is declared ...
    /// assert!(document.declared_package_prefix(NS_FBC).is_ok());
    /// // ... in a version whose content model and requirements this crate does not hold.
    /// assert!(!document.declares_modelled_package(NS_FBC));
    /// ```
    pub fn declares_modelled_package(&self, package: Namespace) -> bool {
        self.declared_package_prefix(package) == Ok(package.0.to_string())
            && crate::constants::namespaces::canonical_package_url(
                crate::constants::namespaces::document_package_namespace_for(
                    self.xml_element().element(),
                    package,
                )
                .1,
            ) == package.1
    }

    /// Whether this document declares `package`, in any published version and under any prefix.
    ///
    /// This is the question a check that reaches the documents of every version of the package asks:
    /// the package's value rules, and the object walk of the classes whose rules are statements about
    /// the document as a whole ([`declares_modelled_package`](Self::declares_modelled_package) states
    /// which those are, and why the two questions differ). The namespace and its `required`
    /// attribute identify the package even when the document uses a different prefix.
    ///
    /// # Example
    ///
    /// ```
    /// use biodivine_lib_sbml::{FBC_NAMESPACE_URLS, Sbml, NS_FBC, NS_QUAL, URL_SBML_CORE};
    ///
    /// let document = Sbml::read_str(&format!(
    ///     r#"<?xml version="1.0" encoding="UTF-8"?>
    ///        <sbml xmlns="{URL_SBML_CORE}" xmlns:flux="{}" flux:required="false"
    ///              level="3" version="1"/>"#,
    ///     FBC_NAMESPACE_URLS[2]
    /// ))
    /// .expect("The document is well formed.");
    ///
    /// // The FBC package is declared, in Version 3 ...
    /// assert!(document.declares_package(NS_FBC));
    /// // ... though not in the version whose tables this crate holds.
    /// assert!(!document.declares_modelled_package(NS_FBC));
    /// // A package the document does not declare is declared in no version.
    /// assert!(!document.declares_package(NS_QUAL));
    /// ```
    pub fn declares_package(&self, package: Namespace) -> bool {
        self.declared_package_prefix(package).is_ok()
    }

    /// Make sure that the given SBML package is declared on the `<sbml>` element of this document.
    ///
    /// The conventional prefix of the package is declared on the `<sbml>` element unless that exact
    /// prefix is already bound to the package URL there, and the `<prefix>:required` attribute is
    /// added with the value `"false"` unless it is already present with the value `"true"`. A
    /// declaration that the library introduces itself is never `required`: a document that requires
    /// a package must say so, but a document that merely carries some package content does not.
    ///
    /// A document that already binds the package version under a *different* prefix gains the
    /// conventional declaration as well, bound to the URL the document uses (the published URL, or
    /// its Level 3 Version 2 alias), which is harmless (two prefixes may bind the same URL) and
    /// keeps step 2 of the module rule true. The `required` attribute is keyed by its expanded name,
    /// so an existing `<other>:required` for the same URL is found, and a `"true"` value is never
    /// downgraded to `"false"`; when such an attribute has to be written, it is written with the
    /// conventional prefix, which *replaces* the existing attribute (an attribute map is keyed by
    /// expanded name, so the two spellings cannot coexist).
    ///
    /// No document of the SBML test corpus (and no document under `test-inputs/`) binds a package
    /// URL under a non-conventional prefix, so this last paragraph describes behavior that the
    /// corpus gate cannot exercise; it is the price of the single naming rule, and it can only make
    /// the document more explicit, never invalid: the declared prefix is exactly the one used by
    /// every name the library writes.
    ///
    /// The declaration is written with the document's own `declare_namespace`, which replaces the
    /// binding that the `<sbml>` element already carries for that prefix.
    ///
    /// The method has nothing to return: a caller builds the name of a written element or attribute
    /// from the namespace constants of the package (`qualified_name(package, local)`), which is
    /// exactly the prefix declared here.
    ///
    /// # Errors
    ///
    /// Returns an error if the namespace of `package` cannot be declared, which is the case for the
    /// empty namespace (every package this crate knows about has a namespace URL), and if the
    /// document rejects the `required` attribute value.
    ///
    /// # Example
    ///
    /// ```
    /// use biodivine_lib_sbml::{Sbml, NS_QUAL, URL_PACKAGE_QUAL, URL_SBML_CORE};
    ///
    /// // A fresh document declares no package at all.
    /// let document = Sbml::read_str(&format!(
    ///     r#"<?xml version="1.0" encoding="UTF-8"?>
    ///        <sbml xmlns="{URL_SBML_CORE}" level="3" version="2"/>"#
    /// ))
    /// .expect("The document is well formed.");
    /// assert!(document.declared_package_prefix(NS_QUAL).is_err());
    ///
    /// // Activating one declares its conventional prefix and a `required="false"` attribute.
    /// document
    ///     .activate_package(NS_QUAL)
    ///     .expect("The qual namespace can be declared.");
    /// assert_eq!(document.declared_package_prefix(NS_QUAL), Ok("qual".to_string()));
    ///
    /// // Activating it again changes nothing: the declaration is already there.
    /// document.activate_package(NS_QUAL).expect("Activating twice is fine.");
    /// assert_eq!(document.declared_package_prefix(NS_QUAL), Ok("qual".to_string()));
    /// ```
    pub fn activate_package(&self, package: Namespace) -> Result<(), String> {
        let element = self.xml_element().element();
        let namespace = to_xml_namespace(package).ok_or_else(|| {
            format!(
                "Namespace of SBML package {} cannot be declared.",
                package.1
            )
        })?;

        // The document may already bind this version of the package, under any prefix and in
        // either spelling: the published URL or its Level 3 Version 2 alias (the spelling libSBML
        // writes). The URL it binds is the one the declaration uses, because the write path writes
        // the package's names in that URL (`written_namespace_for`): declaring the published URL
        // beside an alias would give the document two bindings of one package version and a
        // second `required` attribute that can disagree with the first. A binding under the
        // conventional prefix wins, then the published spelling; a default namespace (no prefix)
        // cannot carry the `required` attribute, so it is not a declaration of the package.
        let conventional = namespace.prefix().cloned();
        let declared_url = element
            .namespace_declarations()
            .into_iter()
            .filter_map(|(prefix, binding)| Some((prefix.clone()?, binding?)))
            .filter_map(|(prefix, binding)| {
                crate::constants::packages::PACKAGE_VERSIONS
                    .iter()
                    .find(|it| it.url == binding.uri() && it.canonical == package.1)
                    .map(|it| (Some(prefix) != conventional, it.url != package.1, it.url))
            })
            .min()
            .map(|(_, _, url)| url)
            .unwrap_or(package.1);
        let declared = to_xml_namespace((package.0, declared_url))
            .expect("An accepted URL of a package is a valid XML namespace.");
        let declared_here = element
            .namespace_declarations()
            .get(&conventional)
            .and_then(|binding| binding.as_ref())
            .is_some_and(|binding| binding.has_same_uri(&declared));
        if !declared_here {
            element.declare_namespace(declared);
        }

        let required_name = qualified_name((package.0, declared_url), "required")?;
        if !element
            .attribute(&required_name)
            .is_some_and(|it| it.as_str() == "true")
        {
            element
                .set_attribute_checked(required_name, "false")
                .map_err(|it| it.to_string())?;
        }

        Ok(())
    }
}
