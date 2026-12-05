use crate::xml::{SbmlObject, XmlWrapper};

/// Implemented by [XmlWrapper] instances that represent a variant of a more generic `Super` type.
///
/// In general, we expect the classic OOP substitution principle to hold. That is, every instance
/// of a sub-type can be used as a valid instance of the super type. However, casting a super type
/// into a sub-type involves a runtime check and can fail.
///
/// ## Example
///
/// The rule types of the core are one such hierarchy: an `<assignmentRule>` element is one of
/// the three kinds of rule, and the checked conversions say which kind an element is.
///
/// ```
/// use biodivine_lib_sbml::core::{AbstractRule, AssignmentRule};
/// use biodivine_lib_sbml::xml::{XmlSubtype, XmlSupertype, XmlWrapper};
/// use biodivine_lib_sbml::Sbml;
///
/// let document = Sbml::default();
///
/// // The cast to the super type always succeeds, and the checked cast back says which
/// // kind of rule the element is.
/// let assignment = AssignmentRule::new_empty(document.xml_element().document());
/// let rule: AbstractRule = assignment.upcast();
/// assert!(rule.try_downcast::<AssignmentRule>().is_some());
///
/// // The checked cast of the wrong kind answers `None`; the unchecked one panics.
/// let algebraic = AbstractRule::default(document.xml_element().document(), "algebraicRule");
/// assert!(algebraic.try_downcast::<AssignmentRule>().is_none());
/// ```
pub trait XmlSubtype<Super: XmlSupertype>: XmlWrapper {
    /// Try to cast the value of `Super` type as `Self`.
    ///
    /// Typically, this checks the name of the XML tag, but in some cases could also
    /// involve other properties of the XML tag.
    fn try_cast_from_super(value: &Super) -> Option<Self>;

    /// Create a value of `Self` from the provided `Super` type.
    ///
    /// # Panics
    ///
    /// Panics when the cast is not successful, i.e. when the XML tag of `value` is not
    /// one that `Self` recognizes.
    fn cast_from_super(value: &Super) -> Self {
        Self::try_cast_from_super(value).unwrap_or_else(|| {
            panic!(
                "Cannot cast element of type `{}` as type `{}`.",
                std::any::type_name::<Super>(),
                std::any::type_name::<Self>()
            );
        })
    }

    /// Cast the value of this subtype as the `Super` type.
    ///
    /// This cast is always valid, hence we can provide a default implementation.
    fn upcast(&self) -> Super {
        // Valid because implementations of `XmlSubtype` guarantee that `Self` is a valid
        // `Super`.
        Super::from(self.xml_element().clone())
    }
}

/// A counterpart for [XmlSubtype]. It provides default implementations for various utility
/// methods that are potentially more idiomatic than calling [XmlSubtype] directly.
///
/// Unfortunately, Rust does not allow us to provide a blanket implementation.
pub trait XmlSupertype: XmlWrapper {
    /// Try to cast the value of `Self` as the value of `Sub` type. The `Sub` type must
    /// implement the appropriate [XmlSubtype] trait.
    ///
    /// See also [XmlSubtype::try_cast_from_super].
    fn try_downcast<Sub: XmlSubtype<Self>>(&self) -> Option<Sub> {
        Sub::try_cast_from_super(self)
    }

    /// Cast the value of `Self` as the value of `Sub` type.
    ///
    /// # Panics
    ///
    /// Panics when the cast is unsuccessful; see [XmlSubtype::cast_from_super] for the
    /// condition.
    ///
    /// See also [XmlSubtype::cast_from_super].
    fn downcast<Sub: XmlSubtype<Self>>(&self) -> Sub {
        Sub::cast_from_super(self)
    }

    /// Cast the value of `Sub` as `Self`. This cast always succeeds.
    fn cast_from_sub<Sub: XmlSubtype<Self>>(value: &Sub) -> Self {
        value.upcast()
    }

    /// Returns `true` if `self` is of type `Sub`, i.e. it can be safely casted to `Sub`.
    fn is_instance<Sub: XmlSubtype<Self>>(&self) -> bool {
        self.try_downcast::<Sub>().is_some()
    }
}

/// A "helper" trait that provides a default implementation for [XmlSubtype] as long as the
/// type is only determined by the name of the XML tag and the name is known at compile time.
///
/// The name is not spelled out again here: it is the type's declared
/// [SbmlObject::ELEMENT_NAME], so a subtype and the element it recognizes cannot drift apart. The
/// trait therefore has no members of its own and its implementations are empty; it exists to mark
/// *which* element name a subtype is discriminated by (as opposed to [XmlSubtype], whose
/// implementations are hand-written when the discrimination needs more than a name).
pub trait XmlNamedSubtype<Super: XmlSupertype>: XmlSubtype<Super> + SbmlObject {
    /// The local name of the element this type recognizes.
    fn expected_tag_name() -> &'static str {
        <Self as SbmlObject>::ELEMENT_NAME
    }
}

impl<Super: XmlSupertype, Sub: XmlNamedSubtype<Super>> XmlSubtype<Super> for Sub {
    fn try_cast_from_super(value: &Super) -> Option<Self> {
        if value.xml_element().tag_name() == Self::expected_tag_name() {
            Some(Self::from(value.xml_element().clone()))
        } else {
            None
        }
    }
}
