//! The SBML document container: [`Sbml`], the error its fallible operations return, and the
//! [`SbmlResult`] alias they are written with.
//!
//! The crate root declares the modules and re-exports the items a caller is expected to name from
//! the crate itself, so [`Sbml`] has one public path, `biodivine_lib_sbml::Sbml`, and no path into
//! the module tree; this module is private and the re-export in the root is the only way to it.
//! The container's own implementation - the readers, the writers, the type check and the two
//! validation entry points - is the one subject of the crate that is neither a package, nor the
//! object model, nor the XML layer, so it has a module of its own and the index stays an index.
//!
//! Two constants a caller meets beside the container stay in the crate root rather than moving here:
//! [`VERSION`] and [`MAX_DOCUMENT_DEPTH`] are values about the crate, not about the document, and
//! the limit's page is the one place that states what a document of a given depth costs.

use std::collections::HashSet;

use biodivine_lib_xml_dom::Document;
use embed_doc_image::embed_doc_image;

use crate::cancellation::CancellationCheck;
use crate::comp;
use crate::constants;
use crate::constants::namespaces::{Namespace, NS_COMP, NS_SBML_CORE, SBML_ROOT_NAMESPACES};
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::type_check::type_check_problems;
use crate::core::validation::SbmlValidable;
use crate::core::{MetaId, Model, SBase, SId};
use crate::extension::ExtensionValidation;
use crate::validation::{self, SbmlIssue};
use crate::xml::{
    OptionalSbmlChild, OptionalXmlChild, RequiredProperty, SbmlObject, XmlElement, XmlList,
    XmlSubtype, XmlWrapper,
};
use crate::MAX_DOCUMENT_DEPTH;

/// The error type produced by the fallible operations of this crate.
///
/// Parsing, reading and writing an SBML document can fail for several reasons, and this type
/// keeps them apart. Most variants wrap an underlying error; [`SbmlError::Xml`] covers
/// well-formedness, namespace and serialization problems detected by the XML layer, and
/// [`SbmlError::Cancelled`] is returned when a [`cancel_this`] trigger fires during a
/// long-running operation.
#[non_exhaustive]
#[derive(Debug, thiserror::Error)]
pub enum SbmlError {
    /// The document could not be parsed or serialized as XML.
    #[error("XML error: {0}")]
    Xml(#[from] biodivine_lib_xml_dom::XmlError),
    /// A cancellation trigger fired while an SBML operation was running.
    #[error("The operation was cancelled.")]
    Cancelled(#[from] cancel_this::Cancelled),
    /// The parsed document has no root element.
    ///
    /// This is a defensive variant: the XML parser already rejects a document without a root
    /// element. A document whose root element is not `<sbml>` parses successfully and is reported
    /// by [`Sbml::validate`] as rule 10102 instead of failing the read.
    #[error("The document does not contain a root element.")]
    NotSbmlDocument,
    /// The document declares an SBML level/version outside the range this crate can process.
    ///
    /// This variant is **not returned today**: a document that declares a level and version the
    /// crate does not model is read like any other, resolves no object model, and is reported by the
    /// `unmodelled-level` lint (see [`RuleKind::LibraryLint`](crate::RuleKind::LibraryLint)), so a caller can still repair it. The variant
    /// exists for a future operation that cannot proceed at all (a typed read that has no tables to
    /// work with) and is kept in the error type so that adding such an operation is not a breaking
    /// change. The Python bindings expose it as `SbmlUnsupportedLevelError` for the same reason.
    #[error("Unsupported SBML level {level} version {version}.")]
    UnsupportedLevel {
        /// The level the document declares.
        level: u32,
        /// The version the document declares.
        version: u32,
    },
    /// The document nests deeper than [`Sbml::validate`] accepts.
    ///
    /// The validation passes of this crate walk a document recursively - the object walk, the
    /// document-wide passes of the packages and the type check all descend one stack frame per
    /// nesting level - so a document nested deeper than the thread's stack allows would overflow it,
    /// and a Rust stack overflow **aborts the process** instead of returning. Rather than abort on
    /// input a caller did not write, the crate measures the nesting depth iteratively before the
    /// first pass runs ([`XmlElement`]) and refuses a document
    /// that is deeper than the limit [`MAX_DOCUMENT_DEPTH`] states.
    ///
    /// The document itself is not broken: it reads, it serializes, and its typed accessors work. A
    /// caller that has to process such a document can read it and walk the parts it needs instead of
    /// validating the whole of it. The variant carries both numbers, so a caller can report the
    /// limit it met without repeating the constant.
    #[error(
        "The document nests {depth} elements deep, which exceeds the {limit} element depth this \
         library validates."
    )]
    NestingTooDeep {
        /// The nesting depth of the document, in elements (its `<sbml>` root included).
        depth: usize,
        /// The deepest nesting the crate validates, in elements.
        limit: usize,
    },
    /// An I/O error occurred while reading a document from a file or writing one to a file.
    ///
    /// The failure is of the file itself (it does not exist, it cannot be opened, the disk is
    /// full), not of the document's XML: a document that reads but is not valid SBML is a
    /// report, not an error. Reading reports the failure before the parser runs; writing
    /// reports it through the XML layer's error, mapped onto this variant, so that both
    /// directions of a file failure agree on one variant.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// A [`Result`] whose error is an [`SbmlError`].
pub type SbmlResult<T> = Result<T, SbmlError>;

/// Convert an error from the underlying XML layer into an [`SbmlError`].
///
/// Cancellation and file access are pulled out into their own variants so that a caller can
/// distinguish "the operation was aborted on request" from "the document is not valid XML"
/// from "the file could not be written": the reader reports the file failure before the XML
/// layer runs, and the writer reports it through this mapping.
fn sbml_error(error: biodivine_lib_xml_dom::XmlError) -> SbmlError {
    match error {
        biodivine_lib_xml_dom::XmlError::Cancelled(inner) => SbmlError::Cancelled(inner),
        biodivine_lib_xml_dom::XmlError::Io(error) => SbmlError::Io(error),
        other => SbmlError::Xml(other),
    }
}

/// The SBML container object
/// (Section 4.1; [specification](https://raw.githubusercontent.com/combine-org/combine-specifications/main/specifications/files/sbml.level-3.version-2.core.release-2.pdf)).
///
/// ## 4.1 The SBML Container
///
/// <!-- The specification's figure, sized as on every page that shows one: never wider than the page
///      and never upscaled. The selector matches the data URI `embed_doc_image` substitutes. -->
/// <style>
/// img[src^="data:image/svg+xml"] {
///     max-width: 100%;
///     height: auto;
///     display: block;
///     margin: 1rem auto;
/// }
/// </style>
///
/// ![UML class diagram from the SBML specification: the document element `Sbml`, which holds one `Model`][sbml-container]
///
/// Following the XML declaration, the outermost portion of a model expressed in Level 3 consists
/// of an object of class [`Sbml`]. This class contains three required attributes
/// (*level*, *version* and *xmlns*), and an optional *model* element.
///
/// The [`Sbml`] class defines the structure and content of the `sbml` outermost element in an SBML
/// file. The following is an abbreviated example of [`Sbml`] class object translated into XML
/// form for an SBML Level 3 Version 2 Core document. Here, ellipses (“...”) are used to indicate
/// content elided from this example:
///
/// ```xml
/// <?xml version="1.0" encoding="UTF-8"?>
///     <sbml xmlns="http://www.sbml.org/sbml/level3/version2/core" level="3" version="2">
///      ...
///         <model ...> ... </model>
///     </sbml>
/// ```
///
/// The attribute `xmlns` declares the XML namespace used within the `sbml` element. The URI for
/// SBML Level 3 Version 2 Core is `http://www.sbml.org/sbml/level3/version2/core`. All SBML Level
/// 3 Version 2 Core elements and attributes must be placed in this namespace either by assigning
/// the default namespace as shown in the example above, or using a tag prefix on every element.
/// The `sbml` element may contain additional attributes, in particular, attributes to support the
/// inclusion of SBML Level 3 packages; see Section 4.1.3. For purposes of checking conformance
/// to the SBML Level 3 Core specification, only the elements and attributes in the SBML Level
/// 3 Core XML namespace are considered.
///
/// ### 4.1.1 The `id` and `name` attributes
/// Because SBML inherits from [`SBase`], it has optional `id`, `name`, `sboTerm` and `metaid`
/// attributes. SBML Level 3 Version 2 Core does not define a purpose for these attributes;
/// moreover, being outside the [`Model`] namespace, the `id` attribute is not subject to the
/// uniqueness constraints of `SId` values inside [`Model`] objects.
///
/// ### 4.1.2 The `model` element
/// The actual model contained within an SBML document is defined by an instance of the [`Model`]
/// class element. The structure of this object and its use are described in Section 4.2.
/// An SBML document may contain at most one model definition.
///
#[embed_doc_image("sbml-container", "docs-images/uml-sbml-container.svg")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sbml {
    /// The root element, which keeps the document it belongs to alive ([`XmlElement::document`]
    /// reaches it), so the container needs no second field.
    sbml_root: XmlElement,
}

/// The SBML-defined components of the [`Sbml`] container class.
impl Sbml {
    /// The `<sbml>` element this container describes.
    ///
    /// The container is the root element and nothing else: the element keeps the document it
    /// belongs to alive, and [`XmlElement::document`] is the way to that document, so this
    /// accessor is the escape hatch for a caller that needs the XML view of the container (its
    /// children, its attributes, its text) or of the document it belongs to.
    pub fn root(&self) -> &XmlElement {
        &self.sbml_root
    }

    /// The `model` child of the `<sbml>` container, if the document has one.
    pub fn model(&self) -> OptionalSbmlChild<'_, Model> {
        OptionalSbmlChild::new_object_model(&self.sbml_root, "model", NS_SBML_CORE)
    }

    /// The `listOfModelDefinitions` child of the `<sbml>` container, as a list of
    /// [`ModelDefinition`](comp::ModelDefinition), if the document has one.
    ///
    /// The list belongs to the Hierarchical Model Composition package, which is the one package
    /// whose objects live *outside* the model: a composed document holds its model definitions
    /// beside its `<model>`, and its submodels instantiate them. The definition a
    /// [`Submodel`](comp::Submodel) names in its `model_ref` is looked up here.
    pub fn model_definitions(&self) -> OptionalSbmlChild<'_, XmlList<comp::ModelDefinition>> {
        OptionalSbmlChild::new_object_model(&self.sbml_root, "listOfModelDefinitions", NS_COMP)
    }

    /// The `listOfExternalModelDefinitions` child of the `<sbml>` container, as a list of
    /// [`ExternalModelDefinition`](comp::ExternalModelDefinition), if the document has one.
    ///
    /// The items are definitions that live in another document: each carries the location of that
    /// document (`source`) and the identifier of the model inside it (`model_ref`). Neither is
    /// resolved by this crate; the list is the declaration, not the content.
    pub fn external_model_definitions(
        &self,
    ) -> OptionalSbmlChild<'_, XmlList<comp::ExternalModelDefinition>> {
        OptionalSbmlChild::new_object_model(
            &self.sbml_root,
            "listOfExternalModelDefinitions",
            NS_COMP,
        )
    }

    /// The `level` attribute of the `<sbml>` container.
    pub fn level(&self) -> RequiredProperty<'_, u32> {
        RequiredProperty::new(&self.sbml_root, "level")
    }

    /// The `version` attribute of the `<sbml>` container.
    pub fn version(&self) -> RequiredProperty<'_, u32> {
        RequiredProperty::new(&self.sbml_root, "version")
    }
}

/// Reading, writing and validating a document: the constructors that take XML or an element of a
/// document, the writers, and the validation that reports what the document breaks.
impl Sbml {
    /// Try to create a new instance of [`Sbml`] for the given instance of an [`XmlWrapper`]
    /// (transitive) child element.
    ///
    /// Returns `None` when the element is not a member of a valid SBML document, that is when the
    /// root of the document it belongs to is not an `<sbml>` element.
    pub fn try_for_child<T: XmlWrapper>(child: &T) -> Option<Sbml> {
        Self::try_for_child_element(child.xml_element())
    }

    /// Same as [`Self::try_for_child`], but takes the raw [`XmlElement`], which also covers a
    /// wrapper type this crate does not know.
    ///
    /// The document is recognized by the **local name** of its root alone: a document whose root
    /// carries the namespace of another level (or a foreign one, or none) is still recognized, and
    /// what the root rules have to say about that namespace is a report of
    /// [`validate`](Self::validate), not a refusal to read.
    ///
    /// [`SbmlObject::try_from_element`] is the stricter sibling: it additionally requires the
    /// root to carry a published SBML namespace, so an `<sbml>` root in a foreign or missing
    /// namespace is reached by this constructor and rejected by that one. The difference is
    /// deliberate — this constructor answers "is there a container to read and validate",
    /// which a broken document still has, while the identity check answers "does the object
    /// model recognize this root".
    pub fn try_for_child_element(child: &XmlElement) -> Option<Sbml> {
        let root = child.document_root()?;
        if root.tag_name().as_str() == "sbml" {
            Some(Sbml { sbml_root: root })
        } else {
            None
        }
    }

    /// Parse a document from a string.
    ///
    /// # Errors
    ///
    /// Returns [`SbmlError::Xml`] if `file_contents` is not a well-formed XML 1.0 document
    /// with a single root element, or if it declares an encoding other than UTF-8. Returns
    /// [`SbmlError::Cancelled`] if a cancellation trigger fires while the document is being
    /// parsed.
    pub fn read_str(file_contents: &str) -> SbmlResult<Sbml> {
        let doc = Document::parse_string(file_contents).map_err(sbml_error)?;
        let root = doc.root().ok_or(SbmlError::NotSbmlDocument)?;
        Ok(Sbml {
            sbml_root: XmlElement::new(root),
        })
    }

    /// Read and parse a document from a file.
    ///
    /// # Errors
    ///
    /// As [`Sbml::read_str`], plus [`SbmlError::Io`] if the file cannot be read.
    pub fn read_path(path: &str) -> SbmlResult<Sbml> {
        let file_contents = std::fs::read_to_string(path)?;
        Self::read_str(file_contents.as_str())
    }

    /// Serialize this document into a file.
    ///
    /// # Errors
    ///
    /// Returns [`SbmlError::Xml`] if the document cannot be serialized, [`SbmlError::Io`] if
    /// the file cannot be written, and [`SbmlError::Cancelled`] if a cancellation trigger fires
    /// while the document is being written. The write goes through the XML layer, which owns
    /// the file access; its I/O failure is mapped onto [`SbmlError::Io`] so that the reader's
    /// and the writer's file failures are the same variant.
    pub fn write_path(&self, path: &str) -> SbmlResult<()> {
        self.sbml_root
            .document()
            .write_file(path)
            .map_err(sbml_error)?;
        Ok(())
    }

    /// Serialize this document into a string.
    ///
    /// # Errors
    ///
    /// Returns [`SbmlError::Xml`] if the document cannot be serialized, and
    /// [`SbmlError::Cancelled`] if a cancellation trigger fires while the document is being
    /// written.
    pub fn to_xml_string(&self) -> SbmlResult<String> {
        self.sbml_root.document().write_string().map_err(sbml_error)
    }

    /// Perform a basic type checking procedure, one check per element of the document.
    ///
    /// The type check is the oracle of the typed API: it decides whether the *typed reads* of an
    /// element are usable. A type-check issue on an element means that reading one of its properties
    /// or children through the typed accessors can panic (an attribute value that does not parse,
    /// a required child that is not there), which is why [`Sbml::validate`] consults the same checks
    /// before it walks an object (see that method for the contract, and
    /// [`SbmlValidable`](crate::validation) for the guard itself).
    ///
    /// The pass accounts for every element it visits, so a cancellation request that arrives
    /// while it is running stops it.
    ///
    /// # Errors
    ///
    /// Returns [`SbmlError::Cancelled`] if a cancellation trigger of the current thread has fired.
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        // Note: a document that contains more than one root element, or no root element at all,
        // is rejected while parsing, so the previous explicit multi-root check is unnecessary.
        // Only a root element that is not `<sbml>` can still reach this point.

        let root_element = self.sbml_root.xml_element();
        if root_element.tag_name() != "sbml" {
            let message = format!("Invalid root element <{}> found.", root_element.tag_name());
            issues.push(SbmlIssue::new("10102", &self.sbml_root, message));
        }

        issues.extend(type_check_problems(&self.sbml_root));

        // Rule 20101: the `<sbml>` container must declare the XML namespace of SBML, and the
        // declaration must be consistent with the `level` and `version` attributes. The condition
        // checked here is the first half - the *root element's own* namespace has to be a published
        // SBML namespace - which is the half that is a property of the root alone. It is
        // deliberately about the element's namespace URL and not about the presence of an `xmlns`
        // declaration: a document that binds the SBML namespace under a prefix and writes
        // `<a:sbml>` is valid, while one whose `<sbml>` element is in no namespace (or in a foreign
        // one, or in an unpublished variant such as `.../level2/version6`) is not.
        //
        // This is the same condition that decides whether the object model resolves at all (see
        // `constants::version`), so the rule and the model agree by construction rather than by two
        // implementations that can drift apart.
        if crate::constants::version::root_is_sbml_element(&self.sbml_root)
            && !crate::constants::version::root_is_published_sbml_root(&self.sbml_root)
        {
            let namespace = self.sbml_root.xml_element().namespace_url();
            let message = format!(
                "The <sbml> container element must declare the XML namespace for SBML, and this \
                 declaration must be consistent with the values of the 'level' and 'version' \
                 attributes on the <sbml> element. The namespace of the root element is \
                 '{namespace}', which no SBML specification defines."
            );
            issues.push(SbmlIssue::new("20101", &self.sbml_root, message));
        }

        // Rule 20201, the Level 2 half: an SBML document must contain a Model definition - every
        // Level 2 version states it (the rule file of `20201` references L2V1 through L2V5). The
        // root is the one element the object walk does not reach, so the requirement the version
        // deltas of the required children state for the root stays data there, and the check sits
        // here. Level 3 keeps the delta data as it was: the Version 2 text states the model as
        // optional (the suite's `20201-pass-00-10-l3v2` has none and lists nothing), and the
        // Version 1 documents of the shape are known differences rather than reports.
        if crate::constants::version::root_is_published_sbml_root(&self.sbml_root)
            && crate::constants::version::document_level_version(self.sbml_root.xml_element())
                .is_some_and(|version| version.level() == 2)
        {
            let has_model = self
                .sbml_root
                .xml_element()
                .child_elements()
                .into_iter()
                .any(|child| {
                    child.tag_name() == "model"
                        && crate::constants::namespaces::is_core_namespace(&child.namespace_url())
                });
            if !has_model {
                let message = "An SBML document must contain a <model> element: the Level 2 texts \
                    of rule 20201 state the Model definition as required."
                    .to_string();
                issues.push(SbmlIssue::new("20201", &self.sbml_root, message));
            }
        }

        // Rules 20102 and 20103: the declared `level` and `version` must be consistent with the
        // namespace the root declares. The two rules are the attribute halves of 20101, and the
        // corpus's own documents pin both directions of each: a document that declares a Level 1
        // level under a Level 2 namespace reports 20102 and not 20103 (`20102-fail-01-01-sev2-l1v1`),
        // while one that declares a Level 2 version under the Level 2 Version 1 namespace reports
        // 20103 and not 20102 (`20103-fail-01-01-sev2-l2v2`).
        //
        // A *missing* or unparsable attribute is reported by the type check of the root itself (the
        // required-attribute guard maps `level` to 20102 and `version` to 20103), so these two checks
        // only speak when the attribute has a value. They are also only meaningful when the namespace
        // is a published SBML namespace: an unpublished one is 20101's case, and asking it what
        // level it encodes would be reading a version out of a URL no specification defines.
        if crate::constants::version::root_is_published_sbml_root(&self.sbml_root) {
            let namespace = self.sbml_root.xml_element().namespace_url();
            let (namespace_level, namespace_version) =
                crate::constants::namespaces::level_version_of_namespace(&namespace);

            let declared_level = self
                .sbml_root
                .xml_element()
                .get_attribute("level")
                .and_then(|it| it.parse::<u32>().ok());
            if let Some(level) = declared_level {
                if level != namespace_level {
                    let message = format!(
                        "The value of the 'level' attribute of the <sbml> element must be \
                         consistent with the XML namespace of the document. The document declares \
                         Level {level}, while the namespace '{namespace}' is that of Level \
                         {namespace_level}."
                    );
                    issues.push(SbmlIssue::new("20102", &self.sbml_root, message));
                }
            }

            let declared_version = self
                .sbml_root
                .xml_element()
                .get_attribute("version")
                .and_then(|it| it.parse::<u32>().ok());
            if let Some(version) = declared_version {
                let consistent = match namespace_version {
                    // The namespace names one version, so that is the version the document is.
                    Some(expected) => version == expected,
                    // The namespace does not name a version (Level 1), so the question is whether the
                    // level has published the version at all.
                    None => crate::constants::version::published_versions(namespace_level)
                        .contains(&version),
                };
                if !consistent {
                    let message = format!(
                        "The value of the 'version' attribute of the <sbml> element must be \
                         consistent with the XML namespace of the document. The document declares \
                         Version {version}, while the namespace '{namespace}' is that of \
                         Level {namespace_level}{}.",
                        match namespace_version {
                            Some(expected) => format!(" Version {expected}"),
                            None => " (which does not name a version)".to_string(),
                        }
                    );
                    issues.push(SbmlIssue::new("20103", &self.sbml_root, message));
                }
            }
        }

        if let Some(model) = self.model().get() {
            crate::core::validation::type_walk::type_check_walk(
                model.xml_element(),
                self,
                issues,
                check,
            )?;
        }
        for definition in self.model_definition_items() {
            crate::core::validation::type_walk::type_check_walk(
                definition.xml_element(),
                self,
                issues,
                check,
            )?;
        }

        Ok(())
    }

    /// The `<comp:modelDefinition>` items of the document, or nothing if it has no list of them.
    fn model_definition_items(&self) -> Vec<comp::ModelDefinition> {
        self.model_definitions()
            .get()
            .map(|definitions| definitions.iter().collect())
            .unwrap_or_default()
    }

    /// Validates the document against the rules of the SBML specification that this crate
    /// implements, and returns the report as a list.
    ///
    /// An empty list means that nothing among the checks this crate runs was broken, which is not
    /// the same as "the document is valid in every respect": what a report contains, which rules and
    /// which packages are *not* checked, and what to do about each finding are on
    /// [the validation page](crate::documentation::validation). The phases of the call, the guard
    /// that decides which objects are walked, and the lints are on
    /// [the design page](crate::documentation::design).
    ///
    /// Each issue names the rule that found it ([`SbmlIssue::rule`]), the [kind](crate::RuleKind) of that
    /// rule, the [severity](SbmlIssue::severity) the rule assigns to it, the element it was found on
    /// and a message that explains it. An issue of a [`RuleKind::SpecRule`](crate::RuleKind::SpecRule) is a violation of a rule
    /// of the standard under the id the standard gives that rule; an issue of a
    /// [`RuleKind::LibraryLint`](crate::RuleKind::LibraryLint) is a diagnostic of this crate, and the document is valid SBML
    /// without it. The [rule table](crate::RuleSet::CORE) is where an id acquires its kind and severity.
    ///
    /// A document that violates a rule is not an error: it still reads, and can be repaired and
    /// validated again. The rules of an SBML *package* are the package's own, and they take part in
    /// the validation through [`Sbml::validate_with`], which runs the checks of every
    /// [`ExtensionValidation`] it is given after the checks above.
    ///
    /// The report is the one the [recommended](crate::ValidationProfile::recommended) profile holds:
    /// every rule this crate checks except the undeclared-unit rules, whose reports repeat "no
    /// unit declared" for most documents and bury the findings a caller acts on. A caller that
    /// wants another selection - only the validity rules, or every rule - passes it to
    /// [`Sbml::validate_profile`]; the SBML test-suite harness and the corpus tools run the
    /// complete profile, because a comparison against the suite's expectation files needs every
    /// rule the crate can report.
    ///
    /// ## Cancellation
    ///
    /// The whole call is cancellable through the same mechanism as reading and writing: a
    /// [`cancel_this`] trigger registered on the current thread aborts it, and the caller sees
    /// [`SbmlError::Cancelled`] instead of a report. There is no separate parameter, because a
    /// trigger registered for a long-running operation is expected to cover every step of it; every
    /// phase of the call shares one countdown (see [the design page](crate::documentation::design)).
    ///
    /// ## Depth
    ///
    /// The passes of this call walk the document recursively, so a document nested deeper than the
    /// stack allows cannot be validated: the walks would overflow it, and a Rust stack overflow
    /// aborts the process. A document deeper than [`MAX_DOCUMENT_DEPTH`] elements is therefore
    /// refused with [`SbmlError::NestingTooDeep`] before the first pass runs, which is reported
    /// instead of the process dying. See [`MAX_DOCUMENT_DEPTH`] for the measurements behind the
    /// number.
    ///
    /// # Errors
    ///
    /// Returns [`SbmlError::Cancelled`] if a cancellation trigger registered on the current thread
    /// has fired, and [`SbmlError::NestingTooDeep`] if the document nests deeper than
    /// [`MAX_DOCUMENT_DEPTH`]. A document that violates rules of the specification is *not* an
    /// error: it is reported through the returned issues.
    pub fn validate(&self) -> SbmlResult<Vec<SbmlIssue>> {
        self.validate_profile(&validation::ValidationProfile::recommended(), &[])
    }

    /// Validates the document under `profile`, then runs the checks of the SBML packages in
    /// `extensions`, in order, adding their issues to the same report.
    ///
    /// This is the validation call with the rule selection as a parameter: [`Sbml::validate`] and
    /// [`Sbml::validate_with`] run it with the [recommended](crate::ValidationProfile::recommended)
    /// profile, and a caller that wants another selection - every rule, or only the validity
    /// rules - passes it here. The report holds exactly the issues of the rules
    /// [`ValidationProfile::includes`](crate::ValidationProfile::includes) admits, and a filtered report is the complete report with
    /// the excluded rules removed, in the same order. The profile also decides which *analyses*
    /// run at all: a phase whose rules the profile excludes entirely is not run.
    ///
    /// The result is the report of the whole document: the issues of this crate's rules followed
    /// by the issues the package checks pushed. Each issue names its own rule, and the id, the
    /// kind, the [category](SbmlIssue::category) and the severity of a rule of a package are the
    /// ones its [`RuleDescriptor`](crate::RuleDescriptor) gives it - a package rule is reported
    /// through [`SbmlIssue::new_in`] with the package's [rule set](crate::ExtensionValidation::rules),
    /// which is what makes an injected rule indistinguishable from a built-in one at the report.
    ///
    /// The packages are described by [`ExtensionValidation`], which is
    /// also where the contract of a check (the order of the phases, the shared cancellation
    /// countdown, the documents a check can be called on) is written down. A package's checks are
    /// called for **every** document, including the ones that do not declare the package, because
    /// whether the package's content is relevant is a question only the package can answer; a
    /// check whose rules the profile excludes entirely is not called.
    ///
    /// ## Cancellation
    ///
    /// The whole call is cancellable through the same mechanism as reading and writing: a
    /// [`cancel_this`] trigger registered on the current thread aborts it, and the caller sees
    /// [`SbmlError::Cancelled`] instead of a report. The extension checks receive the countdown of
    /// the call, so a request to stop reaches a package's walk as well.
    ///
    /// ## The rules of a validation run
    ///
    /// The rules a call compares against are the union of this crate's rules ([`RuleSet::CORE`](crate::RuleSet::CORE))
    /// and the rules of the extensions, which [`RuleSet::with`](crate::RuleSet::with) builds. A caller that has to
    /// classify an id - the SBML test-suite harness asks whether a reported id is a specification
    /// rule, so that a library lint cannot turn a document the suite expects to pass into a
    /// mismatch - builds that union itself and asks it, in the same way the built-in run does.
    ///
    /// ## Depth
    ///
    /// The passes of this call walk the document recursively, so a document nested deeper than the
    /// stack allows cannot be validated: the walks would overflow it, and a Rust stack overflow
    /// aborts the process. A document deeper than [`MAX_DOCUMENT_DEPTH`] elements is therefore
    /// refused with [`SbmlError::NestingTooDeep`] before the first pass runs, which is reported
    /// instead of the process dying. See [`MAX_DOCUMENT_DEPTH`] for the measurements behind the
    /// number.
    ///
    /// # Errors
    ///
    /// Returns [`SbmlError::Cancelled`] if a cancellation trigger registered on the current thread
    /// has fired, including one that fires inside a package's check, and
    /// [`SbmlError::NestingTooDeep`] if the document nests deeper than [`MAX_DOCUMENT_DEPTH`]. A
    /// document that violates rules of the specification is *not* an error: it is reported through
    /// the returned issues.
    pub fn validate_profile(
        &self,
        profile: &validation::ValidationProfile,
        extensions: &[&dyn ExtensionValidation],
    ) -> SbmlResult<Vec<SbmlIssue>> {
        let mut check = CancellationCheck::new();
        let mut issues: Vec<SbmlIssue> = vec![];

        // The ids of the analyses that report the whole object model: every rule of the table,
        // the lints included (the type check reports `SANITY_CHECK` and the walk guard reports
        // `not-validated`). An analysis is skipped only when the profile excludes all of them,
        // which no named profile does; the question is asked once per phase and answers whether
        // the phase runs at all.
        let model_rules: Vec<&str> = validation::RuleSet::CORE
            .rules()
            .iter()
            .map(|rule| rule.id)
            .collect();
        // The ids of the package pass, which reports no lint: its rules are the specification
        // rules of the table.
        let spec_rules: Vec<&str> = validation::RuleSet::CORE
            .rules()
            .iter()
            .filter(|rule| rule.kind == crate::RuleKind::SpecRule)
            .map(|rule| rule.id)
            .collect();

        // The first step of the call consults the triggers, before any phase does any work: a
        // trigger that has already fired aborts the call instead of producing a report.
        check.tick()?;

        // The passes below are recursive (one stack frame per nesting level), so the nesting depth
        // is measured first - iteratively, so that the measurement itself cannot overflow - and a
        // document that is too deep for them is refused instead of aborting the process
        // (`MAX_DOCUMENT_DEPTH` carries the measurements and the reasoning).
        let depth = self.sbml_root.nesting_depth(&mut check)?;
        if depth > MAX_DOCUMENT_DEPTH {
            return Err(SbmlError::NestingTooDeep {
                depth,
                limit: MAX_DOCUMENT_DEPTH,
            });
        }

        validation::run_analysis(
            profile,
            "type-check",
            validation::RuleSet::CORE,
            &model_rules,
            || self.type_check(&mut issues, &mut check),
        )?;

        // The library lints are reported for every document: a document whose typed view is
        // unusable still has a dead namespace declaration to report, and a lint must not depend on
        // the type check's outcome. They are appended after the type check so that a fatal problem
        // stays the first issue of the report. Each pass runs only if the profile leaves its lint
        // in; the two lints that say part of the document was not checked survive the removal of
        // the `Diagnostic` category, so they keep the type check and the walk running even under a
        // profile without lints.
        validation::run_analysis(
            profile,
            "unused-namespace",
            validation::RuleSet::CORE,
            &["unused-namespace"],
            || validation::validate_unused_namespaces(&self.sbml_root, &mut issues, &mut check),
        )?;

        // Rule 20104: the container element declares the namespace of every package the document
        // uses. It is a statement about the root's declarations, so it runs on the root, once per
        // document, and a profile that leaves the rule out does not run it.
        validation::run_analysis(
            profile,
            "package-namespace-declarations",
            validation::RuleSet::CORE,
            &["20104"],
            || {
                validation::validate_package_namespace_declarations(
                    &self.sbml_root,
                    &mut issues,
                    &mut check,
                )
            },
        )?;

        // Rule 10719: the sboTerm of the container element itself, a statement about the root
        // rather than about an object of the model, so it runs on the root, once per document,
        // and a profile that leaves the rule out does not run it.
        validation::run_analysis(
            profile,
            "sbo-root",
            validation::RuleSet::CORE,
            &["10719"],
            || {
                crate::core::validation::sbo::apply_rule_10719_to_root(
                    &self.sbml_root,
                    &mut issues,
                    &mut check,
                )
            },
        )?;
        validation::run_analysis(
            profile,
            "package-rules",
            validation::RuleSet::CORE,
            &spec_rules,
            || validation::validate_package_rules(&self.sbml_root, &mut issues, &mut check),
        )?;
        validation::run_analysis(
            profile,
            "unmodelled-level",
            validation::RuleSet::CORE,
            &["unmodelled-level"],
            || validation::validate_unmodelled_level(&self.sbml_root, &mut issues, &mut check),
        )?;
        validation::run_analysis(
            profile,
            "partially-checked-level",
            validation::RuleSet::CORE,
            &["partially-checked-level"],
            || {
                validation::validate_partially_checked_level(
                    &self.sbml_root,
                    &mut issues,
                    &mut check,
                )
            },
        )?;
        validation::run_analysis(
            profile,
            "unmodelled-package",
            validation::RuleSet::CORE,
            &["unmodelled-package"],
            || validation::validate_unmodelled_packages(&self.sbml_root, &mut issues, &mut check),
        )?;

        // The walk runs for every document. What a type-check problem means for it is decided per
        // object by the guard of `SbmlValidable::validate`: the object whose element is not
        // type-consistent is skipped and reported as `not-validated`, instead of a type-check
        // problem anywhere in the document suppressing the walk of the whole document.
        validation::run_analysis(
            profile,
            "object-model",
            validation::RuleSet::CORE,
            &model_rules,
            || {
                let mut identifiers: HashSet<SId> = HashSet::new();
                let mut meta_ids: HashSet<MetaId> = HashSet::new();

                validate_sbase(self, &mut issues, &mut identifiers, &mut meta_ids);

                if let Some(model) = self.model().get() {
                    model.validate(&mut issues, &mut identifiers, &mut meta_ids, &mut check)?;
                }
                // Every model definition is a model with identifiers of its own, so each one starts
                // with an empty set. A `metaid` is unique in the whole document, so that set is
                // shared.
                for definition in self.model_definition_items() {
                    definition.upcast().validate(
                        &mut issues,
                        &mut HashSet::new(),
                        &mut meta_ids,
                        &mut check,
                    )?;
                }
                Ok(())
            },
        )?;

        // The dependency graphs of every model, after the walk: 20303, 20906, 20912 and 10601
        // are statements about a whole model at once, so the graphs are built once per model
        // here and never cached on the document (task brief 3.3). A model definition is a model
        // with identifiers of its own, as the walk treats it, and gets its own graphs.
        validation::run_analysis(
            profile,
            "dependency-graphs",
            validation::RuleSet::CORE,
            &["20303", "20906", "20912", "10601"],
            || {
                if let Some(model) = self.model().get() {
                    crate::core::validation::dependency_graph::check_dependency_graphs(
                        &model,
                        &mut issues,
                        &mut check,
                    )?;
                }
                for definition in self.model_definition_items() {
                    let model: crate::core::Model = definition.upcast();
                    crate::core::validation::dependency_graph::check_dependency_graphs(
                        &model,
                        &mut issues,
                        &mut check,
                    )?;
                }
                Ok(())
            },
        )?;

        // The declared-unit rules of every model, after the dependency graphs: what the unit
        // attributes of a model, its compartments and its species may name (rules 20217 to 20221,
        // 20233, 20507 to 20509 and 20608). One resolver per model, built inside the check
        // (task brief 3.3); a model definition is a model with unit definitions of its own, as the
        // graph pass treats it, and gets its own resolver.
        validation::run_analysis(
            profile,
            "declared-units",
            validation::RuleSet::CORE,
            &[
                "20217", "20218", "20219", "20220", "20221", "20233", "20507", "20508", "20509",
                "20608",
            ],
            || {
                if let Some(model) = self.model().get() {
                    crate::core::validation::declared_units::check_declared_units(
                        &model,
                        &mut issues,
                        &mut check,
                    )?;
                }
                for definition in self.model_definition_items() {
                    let model: crate::core::Model = definition.upcast();
                    crate::core::validation::declared_units::check_declared_units(
                        &model,
                        &mut issues,
                        &mut check,
                    )?;
                }
                Ok(())
            },
        )?;

        // The removed predefined unit Celsius (rule 20412, Level 2 Version 2 alone): the three
        // unit-bearing attributes of the Level 2 object model that can reference it. Its own
        // analysis, because the declared-units phase above carries only Modeling-category rules
        // and its work-skipping contract (a `validity()` profile never runs it) must not change
        // for a Validation-category rule.
        validation::run_analysis(
            profile,
            "removed-units",
            validation::RuleSet::CORE,
            &["20412"],
            || {
                if let Some(model) = self.model().get() {
                    crate::core::validation::declared_units::check_celsius_references(
                        &model,
                        &mut issues,
                    );
                }
                for definition in self.model_definition_items() {
                    let model: crate::core::Model = definition.upcast();
                    crate::core::validation::declared_units::check_celsius_references(
                        &model,
                        &mut issues,
                    );
                }
                Ok(())
            },
        )?;

        // The units of the formulas of every model, after the declared-unit rules: the rules
        // that compare the unit a formula computes to the unit an object or the model expects
        // (10501, 10503, 10511 to 10514, 10521 to 10524, 10531 to 10534, 10541, 10542, 10551 and
        // 10561 to 10565). One
        // resolver and one set of facts per model, built inside the check (task brief 3.3); a
        // model definition is a model with unit definitions of its own, as the passes above
        // treat it, and gets its own facts.
        validation::run_analysis(
            profile,
            "formula-units",
            validation::RuleSet::CORE,
            &[
                "10501", "10503", "10511", "10512", "10513", "10514", "10521", "10522", "10523",
                "10524", "10531", "10532", "10533", "10534", "10541", "10542", "10551", "10561",
                "10562", "10563", "10564", "10565",
            ],
            || {
                if let Some(model) = self.model().get() {
                    crate::core::validation::formula_units::check_formula_units(
                        &model,
                        &mut issues,
                        &mut check,
                    )?;
                }
                for definition in self.model_definition_items() {
                    let model: crate::core::Model = definition.upcast();
                    crate::core::validation::formula_units::check_formula_units(
                        &model,
                        &mut issues,
                        &mut check,
                    )?;
                }
                Ok(())
            },
        )?;

        // The SBML packages take part after the walk of the object model: a package's check is
        // written against what this crate has already established about the document (the issues
        // above), and the countdown is shared, so a request to stop reaches the package's own walk
        // as well. A trigger that has already fired aborts before the next check starts.
        for extension in extensions {
            check.tick()?;
            // A check whose rules the profile excludes entirely is not run; an extension that
            // describes no rules at all runs, because it may report a rule of the core table.
            let rules = extension.rules();
            if rules.is_empty() || rules.rules().iter().any(|it| profile.includes(it)) {
                extension.validate(self, &mut issues, &mut check)?;
            }
        }

        // The filter the profile states, applied where the report is assembled: the phases
        // produced their issues in their own order, and removing the excluded rules keeps that
        // order, so a filtered report is the complete report minus the excluded rules.
        issues.retain(|issue| profile.includes_id(issue.rule(), issue.category()));

        Ok(issues)
    }

    /// Validates the document as [`Sbml::validate`] and then runs the checks of the SBML packages
    /// in `extensions`, in order, adding their issues to the same report.
    ///
    /// This is [`Sbml::validate_profile`] with the [recommended](crate::ValidationProfile)
    /// profile; the full contract - the phases, the walk guard, the cancellation countdown, the
    /// depth refusal and the extension checks - is written there. The report holds exactly the
    /// issues of the rules the recommended profile includes: every rule this crate checks except
    /// the undeclared-unit rules it leaves out because their reports are noise for most documents.
    ///
    /// # Errors
    ///
    /// As [`Sbml::validate_profile`].
    pub fn validate_with(
        &self,
        extensions: &[&dyn ExtensionValidation],
    ) -> SbmlResult<Vec<SbmlIssue>> {
        self.validate_profile(&validation::ValidationProfile::recommended(), extensions)
    }
}

impl Default for Sbml {
    /// Creates a new blank SBML document: an XML header and an empty `<sbml>` root element that
    /// declares the core namespace and the level and version this crate writes, Level 3 Version 2.
    fn default() -> Self {
        let doc = Document::parse_string(constants::document::SBML_DEFAULT_DOCUMENT)
            .expect("The default SBML document is a valid XML document.");
        let root = doc
            .root()
            .expect("The default SBML document contains a root element.");
        Sbml {
            sbml_root: XmlElement::new(root),
        }
    }
}

impl XmlWrapper for Sbml {
    fn xml_element(&self) -> &XmlElement {
        &self.sbml_root
    }
}

impl From<Sbml> for XmlElement {
    fn from(value: Sbml) -> Self {
        value.sbml_root
    }
}

/// Wraps an element as the `<sbml>` root of the document it belongs to.
///
/// This is the unchecked half of [`SbmlObject::try_from_element`], which is why it takes any
/// element rather than only an `<sbml>` root: the identity check happens in the caller. Reading a
/// document ([`Sbml::read_str`]) or taking the default skeleton ([`Sbml::default`]) are the ways
/// to get a container whose element really is the root of an SBML document.
impl From<XmlElement> for Sbml {
    fn from(value: XmlElement) -> Self {
        Sbml { sbml_root: value }
    }
}

impl SBase for Sbml {}

/// The `<sbml>` root element is an SBML object like any other, and this is its identity.
///
/// The declaration differs from the one every other type gets from `#[sbml_object(..)]` in exactly
/// one way: **the namespace is a set**, not a single URL. An SBML document root legitimately carries
/// the namespace of its level and version (Level 1 through Level 3, see
/// [`SBML_ROOT_NAMESPACES`]), and this crate recognizes all of them, so
/// a type test that accepted only the Level 3 Version 2 namespace would reject documents the crate
/// reads and validates happily. The set lives in a public data constant, so a level module that
/// teaches the crate a new root namespace extends data rather than this code.
///
/// [`ELEMENT_NAMESPACE`](SbmlObject::ELEMENT_NAMESPACE) is therefore **the namespace this crate
/// writes with** ([`NS_SBML_CORE`]) — the namespace of the documents the crate
/// *creates* — and [`matches_element`](SbmlObject::matches_element) is what decides recognition,
/// accepting any URL of the constant.
///
/// Like [`Sbml::default`], whose element is a fresh, valid skeleton of the Level 3 Version 2
/// namespace, this hand-written identity declares **no constructor**: its `CONSTRUCT` is `None`,
/// because the root is built either by reading a document or by [`Sbml::default`], and a
/// `new_empty(document)` would have to invent a level and a version.
impl SbmlObject for Sbml {
    const ELEMENT_NAME: &'static str = "sbml";
    const ELEMENT_NAMESPACE: Namespace = NS_SBML_CORE;

    fn matches_element(element: &XmlElement) -> bool {
        element.tag_name() == Self::ELEMENT_NAME
            && SBML_ROOT_NAMESPACES.contains(&element.namespace_url().as_str())
    }
}
