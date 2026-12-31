//! The public metadata of the object model: every wrapper type, as data.
//!
//! [`SbmlObject`] states the identity of *one* type — the element names it recognizes, the
//! namespace they live in and the `xsi:type` value that tells it apart from a sibling — but it is
//! a per-type trait, so a caller that has an element and does not know which type describes it
//! cannot enumerate the types. The registry of this module is that enumeration: one
//! [`ObjectTypeInfo`] per wrapper type of the crate, built from the type's own
//! [`SbmlObject`] declaration, plus the subtype relation the `XmlSubtype` implementations state.
//!
//! The identity of a row is not written down a second time. The registry reads
//! [`SbmlObject::element_names`], [`SbmlObject::ELEMENT_NAMESPACE`],
//! [`SbmlObject::XSI_TYPE`] and [`SbmlObject::CONSTRUCT`] of the type itself, so a change to a
//! `#[sbml_object(..)]` declaration moves the row with it. Only two facts have no
//! [`SbmlObject`] home and are listed beside the type path: the type itself, and its
//! supertype (the `Super` of its `XmlSubtype` implementation, when it has one). A test in this
//! module pins both against the source: every `#[derive(XmlWrapper)]` type of the crate has a
//! row, and every `impl XmlSubtype` / `impl XmlNamedSubtype` in the tree is the supertype a row
//! names.
//!
//! ## Dispatch
//!
//! [`most_specific_type`] answers the question [`SbmlObject::matches_element`] alone cannot:
//! several types accept the same element (a `<layout:compartmentGlyph>` is a
//! [`CompartmentGlyph`](crate::layout::CompartmentGlyph) and a
//! [`GraphicalObject`](crate::layout::GraphicalObject)), and the caller wants the most specific
//! one. The answer is the matching row of greatest subtype depth, with one exception that the
//! data itself states: a *package view* — a subtype in another package that claims only its
//! supertype's element names, in the supertype's namespace, with no `xsi:type` of its own, such
//! as `FbcSpecies` over `Species` — adds package attributes to an element it does not own, so
//! dispatch keeps the supertype and reaches the view through a cast. [`matching_types`] lists
//! every match, views included, most specific first.
//!
//! ## What the registry is for
//!
//! Consumers outside this crate — the binding generators, which used to recover these facts by
//! regex-scanning the Rust source, and any tool that has to name a type from an element — read
//! the table instead of parsing declarations. The table is data: it is computed once, from the
//! declarations, and a consumer that only needs the names, the namespaces and the subtype order
//! never has to name a wrapper type in its own code.

use crate::xml::{Document, SbmlObject, XmlElement};
use std::sync::LazyLock;

/// The metadata of one wrapper type of the crate: its declared identity, as data.
///
/// A row is built from the type's [`SbmlObject`] declaration (see the module documentation), so
/// the values here are the values the type itself matches on. The row holds no wrapper value;
/// [`ObjectTypeInfo::matches`] and [`ObjectTypeInfo::new_element`] are the bridges back to the
/// type, and [`ObjectTypeInfo::path`] names the type for a caller that works with paths.
#[derive(Clone, Debug)]
pub struct ObjectTypeInfo {
    type_name: &'static str,
    path: &'static str,
    module: &'static str,
    package: &'static str,
    element_names: &'static [&'static str],
    namespace: crate::xml::Namespace,
    xsi_type: Option<&'static str>,
    supertype: Option<&'static str>,
    matches: fn(&XmlElement) -> bool,
    matches_list_item: fn(&XmlElement) -> bool,
    construct: Option<fn(Document) -> XmlElement>,
}

impl ObjectTypeInfo {
    /// The simple name of the wrapper type, for example `"Species"`.
    pub fn type_name(&self) -> &'static str {
        self.type_name
    }

    /// The crate-qualified path of the wrapper type, for example
    /// `"biodivine_lib_sbml::core::Species"`.
    pub fn path(&self) -> &'static str {
        self.path
    }

    /// The library module the type is declared in, for example `"core"` or `"layout"`.
    ///
    /// The crate-root type [`Sbml`](crate::Sbml) has no module: this returns `""` for it.
    pub fn module(&self) -> &'static str {
        self.module
    }

    /// The SBML package the type belongs to, for example `"core"`, `"layout"` or `"fbc"`.
    ///
    /// The package is the module's package: the `constraint` module is the `fbc` package and
    /// the `math` module is MathML, and every other module is its own package. This is the
    /// package a manifest names a class by, as opposed to the namespace of the element the
    /// type stands for ([`ObjectTypeInfo::namespace`]), which a package view such as
    /// `FbcSpecies` takes from its core supertype.
    pub fn package(&self) -> &'static str {
        self.package
    }

    /// The primary local name of the element this type stands for: the first of
    /// [`ObjectTypeInfo::element_names`].
    pub fn element_name(&self) -> &'static str {
        self.element_names[0]
    }

    /// Every local name this type recognizes, primary first.
    ///
    /// This is [`SbmlObject::element_names`] of the type, verbatim.
    pub fn element_names(&self) -> &'static [&'static str] {
        self.element_names
    }

    /// The namespace the element of this type lives in, as the `(prefix, url)` pair the crate
    /// writes with: [`SbmlObject::ELEMENT_NAMESPACE`] of the type, verbatim.
    pub fn namespace(&self) -> crate::xml::Namespace {
        self.namespace
    }

    /// The value of `xsi:type` that this type is told apart from its siblings by, if it is
    /// discriminated that way: [`SbmlObject::XSI_TYPE`] of the type, verbatim.
    pub fn xsi_type(&self) -> Option<&'static str> {
        self.xsi_type
    }

    /// The simple name of the supertype this type is a subtype of, or `None` for a root type.
    ///
    /// This is the `Super` of the type's `XmlSubtype` implementation, when it has one.
    pub fn supertype(&self) -> Option<&'static str> {
        self.supertype
    }

    /// The subtype depth of this type: `0` for a root type, one plus the depth of its supertype
    /// otherwise.
    ///
    /// Depth is what [`most_specific_type`] maximizes: a subtype is always deeper than its
    /// supertype, so the deepest matching row is the most specific type of an element. A
    /// supertype cycle (which the registry's tests reject) stops the walk instead of looping.
    pub fn depth(&self) -> usize {
        let mut depth = 0;
        let mut current = self.supertype;
        let mut seen = vec![self.type_name];
        while let Some(name) = current {
            if seen.contains(&name) {
                break;
            }
            seen.push(name);
            depth += 1;
            current = object_type(name).and_then(|it| it.supertype);
        }
        depth
    }

    /// Whether this type is a *package view*: a subtype in another package that claims only its
    /// supertype's element names, in the supertype's namespace, with no `xsi:type` of its own.
    ///
    /// A view adds the package's attributes to an element of the supertype, so it is reached
    /// through a cast from the supertype rather than through dispatch: [`most_specific_type`]
    /// never answers with a view. The two views of this crate are `FbcSpecies` and
    /// `FbcReaction`, over the core `Species` and `Reaction`.
    pub fn is_package_view(&self) -> bool {
        let Some(supertype) = self.supertype.and_then(object_type) else {
            return false;
        };
        self.package != supertype.package
            && self.xsi_type.is_none()
            && self.namespace == supertype.namespace
            && self
                .element_names
                .iter()
                .all(|name| supertype.element_names.contains(name))
    }

    /// Whether `element` is an element of this type: [`SbmlObject::matches_element`] of the
    /// type, verbatim.
    pub fn matches(&self, element: &XmlElement) -> bool {
        (self.matches)(element)
    }

    /// Whether `element` is an item of an `XmlList` of this type:
    /// [`SbmlObject::matches_list_item`] of the type, verbatim.
    pub fn matches_list_item(&self, element: &XmlElement) -> bool {
        (self.matches_list_item)(element)
    }

    /// Whether this type has a constructor: [`SbmlObject::CONSTRUCT`] of the type is `Some`.
    pub fn has_constructor(&self) -> bool {
        self.construct.is_some()
    }

    /// A new, empty element of this type in `document`, if the type has a constructor.
    ///
    /// The element is built by [`SbmlObject::CONSTRUCT`] of the type — the same constructor as
    /// its `new_empty(document)` — and is detached and not guaranteed to be valid: required
    /// attributes and children are not filled in. A supertype whose first recognized name is
    /// a concrete sibling's, and the [`Sbml`](crate::Sbml) root, have no constructor.
    pub fn new_element(&self, document: Document) -> Option<XmlElement> {
        self.construct.map(|construct| construct(document))
    }
}

/// Builds one element of a type's declared identity, for [`ObjectTypeInfo::new_element`].
fn construct_element<T: SbmlObject>(document: Document) -> XmlElement {
    let value =
        <T as SbmlObject>::CONSTRUCT
            .expect("The descriptor only stores a constructor the type declares.")(document);
    value.xml_element().clone()
}

/// The package a library module belongs to: the module's own name, with the two modules whose
/// package has another name.
fn package_of_module(module: &'static str) -> &'static str {
    match module {
        "" => "core",
        "constraint" => "fbc",
        "math" => "mathml",
        other => other,
    }
}

/// The descriptor of one type, from its path and (optionally) its supertype path.
///
/// The identity fields come from the type's own [`SbmlObject`] implementation; the path is
/// normalized from the `stringify!` spelling (which spaces the `::` separators) into the
/// crate-qualified path a consumer names.
fn describe<T: SbmlObject>(path: &'static str, supertype: Option<&'static str>) -> ObjectTypeInfo {
    // The normalized path is built once, when the registry is first read; the descriptor keeps
    // it in a leaked allocation so that `path()` stays a `&'static str`. The registry is built
    // once per process, so the allocation is bounded by the number of types.
    let normalized = path.replace(' ', "").replace("r#", "");
    let normalized = normalized
        .strip_prefix("crate::")
        .map(|rest| format!("biodivine_lib_sbml::{rest}"))
        .unwrap_or(normalized);
    let path: &'static str = Box::leak(normalized.into_boxed_str());
    let segments: Vec<&str> = path.split("::").collect();
    let type_name = *segments.last().expect("A type path names a type.");
    let module = if segments.len() > 2 { segments[1] } else { "" };
    let supertype = supertype.map(|it| {
        it.replace(' ', "")
            .replace("r#", "")
            .rsplit("::")
            .next()
            .expect("A supertype path names a type.")
            .to_string()
    });
    ObjectTypeInfo {
        type_name,
        path,
        module,
        package: package_of_module(module),
        element_names: T::element_names(),
        namespace: T::ELEMENT_NAMESPACE,
        xsi_type: T::XSI_TYPE,
        supertype: supertype
            .as_deref()
            .map(|name| &*Box::leak(name.to_string().into_boxed_str())),
        matches: <T as SbmlObject>::matches_element,
        matches_list_item: <T as SbmlObject>::matches_list_item,
        construct: if T::CONSTRUCT.is_some() {
            Some(construct_element::<T>)
        } else {
            None
        },
    }
}

/// One registry row: the type, and its supertype when it is a subtype.
macro_rules! row {
    ($type:ty) => {
        describe::<$type>(stringify!($type), None)
    };
    ($type:ty, $supertype:ty) => {
        describe::<$type>(stringify!($type), Some(stringify!($supertype)))
    };
}

static REGISTRY: LazyLock<Vec<ObjectTypeInfo>> = LazyLock::new(|| {
    vec![
        // The document root.
        row!(crate::Sbml),
        // core
        row!(crate::core::Model),
        row!(crate::core::Compartment),
        row!(crate::core::Species),
        row!(crate::core::Parameter),
        row!(crate::core::UnitDefinition),
        row!(crate::core::Unit),
        row!(crate::core::FunctionDefinition),
        row!(crate::core::InitialAssignment),
        row!(crate::core::Constraint),
        row!(crate::core::Reaction),
        row!(crate::core::SpeciesReference),
        row!(crate::core::ModifierSpeciesReference),
        row!(crate::core::KineticLaw),
        row!(crate::core::LocalParameter),
        row!(crate::core::Event),
        row!(crate::core::Trigger),
        row!(crate::core::Priority),
        row!(crate::core::Delay),
        row!(crate::core::EventAssignment),
        row!(crate::core::AbstractRule),
        row!(crate::core::AlgebraicRule, crate::core::AbstractRule),
        row!(crate::core::AssignmentRule, crate::core::AbstractRule),
        row!(crate::core::RateRule, crate::core::AbstractRule),
        // mathml
        row!(crate::math::Math),
        row!(crate::math::Apply),
        row!(crate::math::BVar),
        row!(crate::math::Ci),
        row!(crate::math::Cn),
        row!(crate::math::Csymbol),
        row!(crate::math::Degree),
        row!(crate::math::Lambda),
        row!(crate::math::Logbase),
        row!(crate::math::Otherwise),
        row!(crate::math::Piece),
        row!(crate::math::Piecewise),
        row!(crate::math::Semantics),
        row!(crate::math::Sep),
        row!(crate::math::Annotation),
        row!(crate::math::AnnotationXml),
        // fbc
        row!(crate::constraint::FbcSpecies, crate::core::Species),
        row!(crate::constraint::FbcReaction, crate::core::Reaction),
        row!(crate::constraint::GeneProduct),
        row!(crate::constraint::FluxObjective),
        row!(crate::constraint::Objective),
        row!(crate::constraint::GeneProductAssociation),
        row!(crate::constraint::Association),
        row!(
            crate::constraint::GeneProductRef,
            crate::constraint::Association
        ),
        row!(crate::constraint::And, crate::constraint::Association),
        row!(crate::constraint::Or, crate::constraint::Association),
        // qual
        row!(crate::qual::QualitativeSpecies),
        row!(crate::qual::Transition),
        row!(crate::qual::QualInput),
        row!(crate::qual::QualOutput),
        row!(crate::qual::AbstractTerm),
        row!(crate::qual::DefaultTerm, crate::qual::AbstractTerm),
        row!(crate::qual::FunctionTerm, crate::qual::AbstractTerm),
        // layout
        row!(crate::layout::Layout),
        row!(crate::layout::GraphicalObject),
        row!(
            crate::layout::CompartmentGlyph,
            crate::layout::GraphicalObject
        ),
        row!(crate::layout::SpeciesGlyph, crate::layout::GraphicalObject),
        row!(crate::layout::ReactionGlyph, crate::layout::GraphicalObject),
        row!(
            crate::layout::SpeciesReferenceGlyph,
            crate::layout::GraphicalObject
        ),
        row!(crate::layout::GeneralGlyph, crate::layout::GraphicalObject),
        row!(
            crate::layout::ReferenceGlyph,
            crate::layout::GraphicalObject
        ),
        row!(crate::layout::TextGlyph, crate::layout::GraphicalObject),
        row!(crate::layout::Curve),
        row!(crate::layout::LineSegment),
        row!(crate::layout::CubicBezier, crate::layout::LineSegment),
        row!(crate::layout::Point),
        row!(crate::layout::Dimensions),
        row!(crate::layout::BoundingBox),
        // comp
        row!(crate::comp::ModelDefinition, crate::core::Model),
        row!(crate::comp::ExternalModelDefinition),
        row!(crate::comp::Submodel),
        row!(crate::comp::Port, crate::comp::SBaseRef),
        row!(crate::comp::Deletion, crate::comp::SBaseRef),
        row!(crate::comp::ReplacedElement, crate::comp::SBaseRef),
        row!(crate::comp::ReplacedBy, crate::comp::SBaseRef),
        row!(crate::comp::SBaseRef),
        // groups
        row!(crate::groups::Group),
        row!(crate::groups::Member),
        // req
        row!(crate::req::ChangedMath),
        // multi
        row!(crate::multi::SpeciesType),
        row!(crate::multi::MultiSpeciesType, crate::multi::SpeciesType),
        row!(
            crate::multi::BindingSiteSpeciesType,
            crate::multi::SpeciesType
        ),
        row!(crate::multi::SpeciesFeatureType),
        row!(crate::multi::PossibleSpeciesFeatureValue),
        row!(crate::multi::SpeciesTypeInstance),
        row!(crate::multi::SpeciesTypeComponentIndex),
        row!(crate::multi::InSpeciesTypeBond),
        row!(crate::multi::OutwardBindingSite),
        row!(crate::multi::AbstractSpeciesFeature),
        row!(
            crate::multi::SpeciesFeature,
            crate::multi::AbstractSpeciesFeature
        ),
        row!(crate::multi::SpeciesFeatureValue),
        row!(
            crate::multi::SubListOfSpeciesFeatures,
            crate::multi::AbstractSpeciesFeature
        ),
        row!(crate::multi::CompartmentReference),
        row!(crate::multi::SpeciesTypeComponentMapInProduct),
        row!(crate::multi::IntraSpeciesReaction, crate::core::Reaction),
        // distrib
        row!(crate::distrib::DistribInput),
        row!(crate::distrib::DrawFromDistribution),
        row!(
            crate::distrib::UncertParameter,
            crate::distrib::UncertStatistic
        ),
        row!(crate::distrib::UncertSpan, crate::distrib::UncertStatistic),
        row!(crate::distrib::UncertStatistic),
        row!(crate::distrib::Uncertainty),
        // dyn
        row!(crate::r#dyn::DynElement),
        row!(crate::r#dyn::SpatialComponent),
        // arrays
        row!(crate::arrays::Dimension),
        row!(crate::arrays::Index),
    ]
});

/// Every wrapper type of the crate, in registry order: the document root first, then the core,
/// the MathML layer and the packages in the order their modules are declared.
///
/// The identity of each row comes from the type's [`SbmlObject`] declaration, so the table
/// cannot drift from the declarations; a type added to the crate without a row here is caught
/// by the registry's source cross-check test. The slice is computed once and shared.
pub fn object_types() -> &'static [ObjectTypeInfo] {
    &REGISTRY
}

/// The row of the wrapper type named `type_name`, for example `object_type("Species")`.
///
/// The name is the simple type name; type names are unique in the crate, which the registry's
/// tests pin.
pub fn object_type(type_name: &str) -> Option<&'static ObjectTypeInfo> {
    REGISTRY.iter().find(|it| it.type_name() == type_name)
}

/// The row of the wrapper type at crate-qualified `path`, for example
/// `object_type_by_path("biodivine_lib_sbml::core::Species")`.
pub fn object_type_by_path(path: &str) -> Option<&'static ObjectTypeInfo> {
    REGISTRY.iter().find(|it| it.path() == path)
}

/// Every type that accepts `element`, most specific first.
///
/// This is [`SbmlObject::matches_element`] over the whole registry, ordered by subtype depth
/// (deepest first) and by registry order inside one depth. Package views are included: a
/// `<species>` element matches both `Species` and the `FbcSpecies` view over it, and this
/// function says so, where [`most_specific_type`] answers with the type dispatch uses.
pub fn matching_types(element: &XmlElement) -> Vec<&'static ObjectTypeInfo> {
    let mut matches: Vec<&'static ObjectTypeInfo> =
        REGISTRY.iter().filter(|it| it.matches(element)).collect();
    matches.sort_by_key(|it| std::cmp::Reverse(it.depth()));
    matches
}

/// The most specific type of `element`, or `None` when no type of the crate accepts it.
///
/// This is the dispatch [`SbmlObject::matches_element`] alone cannot give: among the types
/// that accept the element, the answer is the one of greatest subtype depth — a
/// `<layout:curveSegment xsi:type="CubicBezier">` is a [`CubicBezier`](crate::layout::CubicBezier),
/// not its supertype `LineSegment` — except that package views (see
/// [`ObjectTypeInfo::is_package_view`]) never win, so a `<species>` element answers `Species`
/// and not the `FbcSpecies` view over it. Ties between unrelated types keep registry order,
/// which the registry's tests keep free of ambiguities: two rows that both claim an element
/// are related as subtype and supertype.
pub fn most_specific_type(element: &XmlElement) -> Option<&'static ObjectTypeInfo> {
    matching_types(element)
        .into_iter()
        .find(|it| !it.is_package_view())
}

#[cfg(test)]
mod tests;
