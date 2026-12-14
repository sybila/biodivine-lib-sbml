use crate::constants::namespaces::{qualified_name, to_xml_namespace, Namespace, NS_SBML_CORE};
use crate::xml::xml_child::find_child_with_name;
use crate::xml::{OptionalXmlChild, RequiredXmlChild, XmlChild, XmlElement, XmlWrapper};
use crate::Sbml;
use biodivine_lib_xml_dom::QualifiedName;
use std::marker::PhantomData;

/// A variant of [crate::xml::Child] that supports SBML packages.
pub struct SbmlChild<'a, T: XmlWrapper> {
    parent: &'a XmlElement,
    name: &'static str,
    /// Further names a *read* accepts for the same child, in addition to [`SbmlChild::name`].
    ///
    /// The field exists for the one element of the standard whose spelling is not unique: the
    /// Hierarchical Model Composition package declares its recursive `sBaseRef` child under two
    /// names (`sBaseRef` and the deprecated `sbaseRef`, rule `comp-20711`), and a reader that has
    /// only one of them would not see the other. The first name is always the one that is written.
    alternate_names: &'static [&'static str],
    element_namespace: Namespace,
    /// Whether this child belongs to the *object model* of its document, which exists only when
    /// the document resolves a level and version this crate models.
    ///
    /// See [`SbmlChild::new_object_model`].
    object_model: bool,
    _marker: PhantomData<T>,
}

/// An [OptionalXmlChild] extension of a [SbmlChild].
pub struct OptionalSbmlChild<'a, T: XmlWrapper>(SbmlChild<'a, T>);
/// A [RequiredXmlChild] extension of a [SbmlChild].
pub struct RequiredSbmlChild<'a, T: XmlWrapper>(SbmlChild<'a, T>);

impl<'a, T: XmlWrapper> SbmlChild<'a, T> {
    /// Creates a package-aware accessor for the child `name` of `parent`.
    pub fn new(parent: &'a XmlElement, name: &'static str, namespace: Namespace) -> Self {
        Self::new_with_alternate_names(parent, name, &[], namespace)
    }

    /// A child whose element the specification declares under more than one spelling: `name` is the
    /// one that is written and the one a read looks for first, and `alternate_names` are further
    /// names a read accepts.
    ///
    /// This is deliberately a separate constructor rather than a parameter of [`SbmlChild::new`]:
    /// an accessor for an element with one name must not be able to acquire a second one, and no
    /// existing call site changes behaviour.
    pub fn new_with_alternate_names(
        parent: &'a XmlElement,
        name: &'static str,
        alternate_names: &'static [&'static str],
        namespace: Namespace,
    ) -> Self {
        Self {
            parent,
            name,
            alternate_names,
            element_namespace: namespace,
            object_model: false,
            _marker: PhantomData,
        }
    }

    /// A child of the *object model*: one that exists only when the document this element belongs
    /// to resolves a level and version this crate models.
    ///
    /// The typed wrappers of this crate describe the core of one level and version, so handing out
    /// a `<model>` of a document described by other tables would be a typed view that does not
    /// describe the document. The one child constructed this way is [`Sbml::model`], which is the
    /// entry point of the object model: everything else is reached through it, so the condition is
    /// stated once, at the door.
    ///
    /// [`Sbml::model`]: crate::Sbml::model
    pub fn new_object_model(
        parent: &'a XmlElement,
        name: &'static str,
        namespace: Namespace,
    ) -> Self {
        Self {
            parent,
            name,
            alternate_names: &[],
            element_namespace: namespace,
            object_model: true,
            _marker: PhantomData,
        }
    }
}

impl<'a, T: XmlWrapper> OptionalSbmlChild<'a, T> {
    /// Creates a package-aware accessor for a child that may be absent.
    pub fn new(parent: &'a XmlElement, name: &'static str, namespace: Namespace) -> Self {
        Self(SbmlChild::new(parent, name, namespace))
    }

    /// An optional child of the object model; see [`SbmlChild::new_object_model`].
    pub fn new_object_model(
        parent: &'a XmlElement,
        name: &'static str,
        namespace: Namespace,
    ) -> Self {
        Self(SbmlChild::new_object_model(parent, name, namespace))
    }

    /// An optional child whose element the specification declares under more than one spelling; see
    /// [`SbmlChild::new_with_alternate_names`].
    pub fn new_with_alternate_names(
        parent: &'a XmlElement,
        name: &'static str,
        alternate_names: &'static [&'static str],
        namespace: Namespace,
    ) -> Self {
        Self(SbmlChild::new_with_alternate_names(
            parent,
            name,
            alternate_names,
            namespace,
        ))
    }
}

impl<'a, T: XmlWrapper> OptionalXmlChild<T> for OptionalSbmlChild<'a, T> {}

impl<'a, T: XmlWrapper> XmlChild<T> for OptionalSbmlChild<'a, T> {
    fn parent(&self) -> &XmlElement {
        self.0.parent()
    }

    fn simple_name(&self) -> &str {
        self.0.simple_name()
    }

    fn namespace(&self) -> Option<Namespace> {
        self.0.namespace()
    }

    fn get_raw(&self) -> Option<XmlElement> {
        self.0.get_raw()
    }

    fn qualified_name(&self, write_doc: bool) -> Result<QualifiedName, String> {
        self.0.qualified_name(write_doc)
    }
}

impl<'a, T: XmlWrapper> RequiredSbmlChild<'a, T> {
    /// Creates a package-aware accessor for a child the specification requires.
    pub fn new(parent: &'a XmlElement, name: &'static str, namespace: Namespace) -> Self {
        Self(SbmlChild::new(parent, name, namespace))
    }
}

impl<'a, T: XmlWrapper> RequiredXmlChild<T> for RequiredSbmlChild<'a, T> {}

impl<'a, T: XmlWrapper> XmlChild<T> for RequiredSbmlChild<'a, T> {
    fn parent(&self) -> &XmlElement {
        self.0.parent()
    }

    fn simple_name(&self) -> &str {
        self.0.simple_name()
    }

    fn namespace(&self) -> Option<Namespace> {
        self.0.namespace()
    }

    fn get_raw(&self) -> Option<XmlElement> {
        self.0.get_raw()
    }

    fn qualified_name(&self, write_doc: bool) -> Result<QualifiedName, String> {
        self.0.qualified_name(write_doc)
    }
}

impl<'a, T: XmlWrapper> XmlChild<T> for SbmlChild<'a, T> {
    fn parent(&self) -> &XmlElement {
        self.parent
    }

    fn simple_name(&self) -> &str {
        self.name
    }

    fn namespace(&self) -> Option<Namespace> {
        Some(self.element_namespace)
    }

    fn get_raw(&self) -> Option<XmlElement> {
        if self.object_model
            && !crate::constants::version::element_is_in_modelled_document(self.parent)
        {
            // The document declares a level and version this crate does not model, so it has no
            // object model to hand out: `Sbml::validate` names the condition with the
            // `unmodelled-level` lint.
            return None;
        }
        // The declared name first, then the alternate spellings: a document that writes the
        // deprecated name reads through the same accessor, and a document that carries both (the
        // uniqueness rule of its package forbids it) reads the declared one.
        for name in std::iter::once(&self.name).chain(self.alternate_names.iter()) {
            let qualified = self.qualified_name_of(name, false).ok()?;
            if let Some(child) = find_child_with_name(self.parent, &qualified) {
                return Some(child);
            }
        }
        None
    }

    fn qualified_name(&self, write_doc: bool) -> Result<QualifiedName, String> {
        self.qualified_name_of(self.name, write_doc)
    }
}

/// The child element a typed child accessor of the name `name` in `namespace` reads, if it is
/// there.
///
/// This is the resolution [`SbmlChild::get_raw`] performs - the document's own core namespace for a
/// core child, the version of the package *this document* binds for a package child, and the first
/// child element with the qualified name - without the object-model flag, which only
/// [`Sbml::model`] carries and which the type-check walk starts below. The generic type-check walk
/// ([`crate::core::validation::type_walk`]) resolves its child slots through this instead of
/// through the typed accessors, so the two cannot resolve a child differently.
pub(crate) fn find_sbml_child(
    parent: &XmlElement,
    name: &str,
    namespace: Namespace,
) -> Option<XmlElement> {
    let qualified = if namespace == NS_SBML_CORE {
        // The core namespace of the document rather than the one this crate writes with: see
        // `SbmlChild::qualified_name_of` for why a lookup resolves the namespace of the document.
        let namespace =
            crate::constants::namespaces::document_core_namespace_for(&parent.document());
        let namespace =
            to_xml_namespace(namespace).expect("The SBML core namespace is a valid XML namespace.");
        QualifiedName::with_namespace(name, &namespace).ok()?
    } else {
        // A read follows the *document's* version of the package, exactly as the accessor does.
        let _sbml_root = Sbml::try_for_child_element(parent)?;
        let resolved = crate::constants::namespaces::document_package_namespace_for(
            parent.element(),
            namespace,
        );
        qualified_name(resolved, name).ok()?
    };
    find_child_with_name(parent, &qualified)
}

impl<T: XmlWrapper> SbmlChild<'_, T> {
    /// The expanded name of `name` in the namespace this child lives in; see
    /// [`XmlChild::qualified_name`] for what `write_doc` permits.
    fn qualified_name_of(
        &self,
        name: &'static str,
        write_doc: bool,
    ) -> Result<QualifiedName, String> {
        if self.element_namespace == NS_SBML_CORE {
            // A core element lives in the core namespace, which is resolved without an explicit
            // prefix (against the default SBML namespace declared on the <sbml> element). The core
            // namespace of a document is the namespace of *its* level and version, so the lookup
            // resolves the namespace of the document rather than the one this crate writes with:
            // without that, the children of a Level 3 Version 1 document would not be found (a
            // lookup by expanded name compares namespace URLs, and Version 1's is a different one).
            //
            // Reading needs no declaration, because the lookup compares namespaces, not prefixes.
            let namespace =
                crate::constants::namespaces::document_core_namespace_for(&self.parent.document());
            let namespace = to_xml_namespace(namespace)
                .expect("The SBML core namespace is a valid XML namespace.");
            return QualifiedName::with_namespace(name, &namespace).map_err(|it| it.to_string());
        }

        let Some(sbml_root) = Sbml::try_for_child_element(self.parent) else {
            return Err(format!(
                "SBML child `{}` used outside of an SBML document.",
                self.name
            ));
        };

        if write_doc {
            // A written name has to be usable: its prefix must be in scope for the whole document,
            // which is what declaring the package on the `<sbml>` element achieves. Reading needs
            // no declaration, because the lookup below compares namespaces, not prefixes.
            sbml_root.activate_package(self.element_namespace)?;
        }

        // A read follows the *document's* version of the package, exactly as the property layer
        // does and for the same reason (see `impl_sbml_property.rs`); a write uses the crate's own
        // URL (or the document's alias of it, see `written_namespace_for`).
        let resolved = if write_doc {
            crate::constants::namespaces::written_namespace_for(
                self.parent.element(),
                self.element_namespace,
            )
        } else {
            crate::constants::namespaces::document_package_namespace_for(
                self.parent.element(),
                self.element_namespace,
            )
        };
        qualified_name(resolved, name)
    }
}

/// Writes the tag of the element the child is looked up on and the child's name.
///
/// The element itself, the alternate spellings and the object-model flag are not printed: a child
/// is a handle on one element of a document, and the tag plus the name identify it. The
/// implementation is hand-written rather than derived: a derived one would require `T: Debug`, and
/// `T` is the *element* type of the view, which has nothing to do with whether the accessor can be
/// printed. The `..` that ends the output stands for the parts that were not printed.
impl<'a, T: XmlWrapper> std::fmt::Debug for SbmlChild<'a, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SbmlChild")
            .field("element", &self.parent.tag_name())
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

/// Writes the name of the wrapper and the child view it holds.
///
/// See [`SbmlChild`]'s implementation for why these are hand-written.
impl<'a, T: XmlWrapper> std::fmt::Debug for OptionalSbmlChild<'a, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("OptionalSbmlChild").field(&self.0).finish()
    }
}

/// Writes the name of the wrapper and the child view it holds.
///
/// See [`SbmlChild`]'s implementation for why these are hand-written.
impl<'a, T: XmlWrapper> std::fmt::Debug for RequiredSbmlChild<'a, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("RequiredSbmlChild").field(&self.0).finish()
    }
}
