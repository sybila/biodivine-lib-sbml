/// [XmlPropertyType] is implemented by types that can be converted to/from an XML attribute.
///
/// Ideally, this conversion should only depend on the value of the XML attribute. I.e. it should
/// not check consistency with other parts of the document. There should be other mechanisms that
/// implement such checks where necessary, but this should not be included in the "read
/// a value" portion of the process.
///
///  > Technically, this is almost the same as implementing the `TryFrom` and `Into` traits, but
/// > should give us a bit more flexibility and clarity regarding what conversions happen where
/// > and what error messages are produced. In particular, we can have custom error messages and
/// > conversion rules just for XML.
///
/// ### Missing and optional values
///
/// The raw value of the XML attribute obtained from the document can be always missing
/// (`Option<&str>`). The conversion process can also always produce a missing value
/// (`Option<Self>` when reading, `Option<String>` when writing). However, the implementations
/// are not required to use these optional values if the conversion is infallible:
///
/// **Reading:** If there is a suitable default value available, the conversion can return
/// this default value instead of `None` (in which case, `None` is never returned by
/// `try_read`). For simplicity, this is not reflected in the function signature (there is no
/// "property type with default value" trait). Instead, the implementations of `XmlPropertyType`
/// should clearly explain their treatment of default values in their documentation.
///
/// **Writing:** Similarly, when writing a value into a [String], the implementation can choose
/// to serialize any default value as `None` if appropriate (for example, if appropriate, an empty
/// string can be automatically converted to `None`, resulting in an erased attribute). Ideally,
/// prefer the less verbose output during conversion (i.e. missing attribute, not empty string).
///
/// Due to the rules outlined above, it is rarely required to implement [XmlPropertyType] for
/// optional types. Instead, the "optional-ness" is handled through a higher level abstraction,
/// such as the XML property and child traits. In particular, in this setting, a missing
/// attribute value is never read as an error.
///
/// ## Example
///
/// A custom attribute type is an implementation of this trait, and the property accessors
/// ([`OptionalProperty`](crate::xml::OptionalProperty) and friends) read and write it through
/// the two conversions:
///
/// ```
/// use biodivine_lib_sbml::xml::{
///     OptionalProperty, OptionalXmlProperty, XmlElement, XmlProperty, XmlPropertyType,
///     XmlWrapper,
/// };
/// use biodivine_lib_sbml::{NS_SBML_CORE, Sbml};
///
/// /// A custom attribute type: the values `on` and `off`, written by the specification
/// /// of a hypothetical package.
/// #[derive(Debug, PartialEq)]
/// enum Flag {
///     On,
///     Off,
/// }
///
/// impl XmlPropertyType for Flag {
///     fn try_get(value: Option<&str>) -> Result<Option<Self>, String> {
///         match value {
///             Some("on") => Ok(Some(Flag::On)),
///             Some("off") => Ok(Some(Flag::Off)),
///             Some(other) => Err(format!("`{other}` is neither `on` nor `off`.")),
///             None => Ok(None),
///         }
///     }
///
///     fn set(&self) -> Option<String> {
///         Some(match self {
///             Flag::On => "on".to_string(),
///             Flag::Off => "off".to_string(),
///         })
///     }
/// }
///
/// let document = Sbml::default();
/// let element = XmlElement::new_qualified(
///     document.xml_element().document(),
///     "flag",
///     NS_SBML_CORE,
/// );
/// let state = OptionalProperty::<Flag>::new(&element, "state");
///
/// assert!(!state.is_set());
/// state.set_some(&Flag::On);
/// assert_eq!(state.get(), Some(Flag::On));
/// assert_eq!(element.get_attribute("state").as_deref(), Some("on"));
/// ```
pub trait XmlPropertyType: Sized {
    /// Try to read a value of type `Self` from an optional XML attribute value, or give
    /// a [String] explaining the error.
    ///
    ///  > The error `String` should be a full sentence in English (or sentences). Ideally, it
    /// > should also contain the current value of the XML attribute and an explanation why the
    /// > conversion failed for this specific value. The message can use Markdown syntax for
    /// > formatting (e.g. code/highlights, even paragraphs/headers if really necessary).
    fn try_get(value: Option<&str>) -> Result<Option<Self>, String>;

    /// Convert the value of `Self` into a [String], or `None` when the value should be
    /// represented as a missing attribute.
    fn set(&self) -> Option<String>;

    /// Whether the surrounding whitespace of a value read from the document is insignificant.
    ///
    /// The XML data model preserves text verbatim, but only some of it is a *value*: the SBML
    /// attribute types that stand for numbers, booleans, identifiers and enumerated values use
    /// XML Schema datatypes whose whitespace facet is "collapse", so `<compartment id=" c1 "/>`
    /// and `level=" 3 "` are valid spellings of `c1` and `3`. Such an implementation reports
    /// `true` (the default) and receives the value with its whitespace removed.
    ///
    /// The SBML `string` type is the exception: it preserves whitespace, so the implementation
    /// for [String] reports `false` and a value such as `name="  a  "` keeps its padding.
    ///
    /// This is deliberately not a property of the *document*: the text of an element that is not
    /// a value (a `notes`, `annotation` or MathML payload) is never rewritten.
    ///
    /// The removal is the XML Schema `collapse` facet applied to the two ends of the value, which
    /// is what the single-valued SBML attribute types require. It does not cover values that are
    /// white-space separated token lists (for example the MathML `cn` payload, or an attribute
    /// whose type is a list): such a value is handed to the implementation with its internal
    /// whitespace intact.
    fn trims_whitespace() -> bool {
        true
    }
}
