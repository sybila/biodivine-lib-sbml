use crate::xml::XmlPropertyType;

/// A "trivial" conversion between an XML attribute and a `String`.
///
/// This is the SBML `string` type, which preserves whitespace, so a value is returned verbatim
/// (see [XmlPropertyType::trims_whitespace]).
///
/// ## Specification
///  - Section 3.1.1
impl XmlPropertyType for String {
    fn try_get(value: Option<&str>) -> Result<Option<Self>, String> {
        Ok(value.map(|it| it.to_string()))
    }

    fn set(&self) -> Option<String> {
        Some(self.clone())
    }

    fn trims_whitespace() -> bool {
        false
    }
}

/// A "trivial" conversion between an XML attribute and a `bool`.
///
/// Note that (per specification), both `0/1` and `true/false` are allowed here. However, when
/// writing, `true/false` notation is preferred. This ensures that the output is compatible with
/// both SBML and MathML.
///
/// ## Specification
///  - Section 3.1.2
impl XmlPropertyType for bool {
    fn try_get(value: Option<&str>) -> Result<Option<Self>, String> {
        match value {
            Some("1") | Some("true") => Ok(Some(true)),
            Some("0") | Some("false") => Ok(Some(false)),
            Some(value) => Err(format!(
                "Value '{value}' does not represent a valid 'bool'."
            )),
            None => Ok(None),
        }
    }

    fn set(&self) -> Option<String> {
        Some(if *self { "true" } else { "false" }.to_string())
    }
}

/// A "trivial" conversion between an XML attribute and a `i32` integer (`int` type in the SBML
/// specification).
///
/// The standard parsing and printing of Rust integers matches the decimal representation the
/// SBML specification expects.
///
/// ## Specification
///  - Section 3.1.3
impl XmlPropertyType for i32 {
    fn try_get(value: Option<&str>) -> Result<Option<Self>, String> {
        if let Some(value) = value {
            match value.parse::<i32>() {
                Ok(x) => Ok(Some(x)),
                Err(e) => Err(format!(
                    "Value '{value}' does not represent a valid signed integer ({}).",
                    e
                )),
            }
        } else {
            Ok(None)
        }
    }

    fn set(&self) -> Option<String> {
        Some(format!("{}", self))
    }
}

/// A "trivial" conversion between an XML attribute and a `u32` integer (`nonNegativeInteger`
/// type in the SBML specification).
///
/// ## Specification
///  - Section 3.1.4
impl XmlPropertyType for u32 {
    fn try_get(value: Option<&str>) -> Result<Option<Self>, String> {
        if let Some(value) = value {
            match value.parse::<u32>() {
                Ok(x) => Ok(Some(x)),
                Err(e) => Err(format!(
                    "Value '{value}' does not represent a valid unsigned integer ({}).",
                    e
                )),
            }
        } else {
            Ok(None)
        }
    }

    fn set(&self) -> Option<String> {
        Some(format!("{}", self))
    }
}

/// A "trivial" conversion between an XML attribute and a `f64` floating-point number (`double`
/// type in the SBML specification).
///
/// ## Specification
///  - Section 3.1.5
impl XmlPropertyType for f64 {
    fn try_get(value: Option<&str>) -> Result<Option<Self>, String> {
        match value {
            Some(value) => match value.parse::<f64>() {
                Ok(x) => Ok(Some(x)),
                Err(e) => Err(format!(
                    "Value '{value}' does not represent a valid floating point number ({}).",
                    e
                )),
            },
            None => Ok(None),
        }
    }

    fn set(&self) -> Option<String> {
        Some(format!("{}", self))
    }
}

#[cfg(test)]
mod tests {
    use crate::core::SBase;
    use crate::xml::{OptionalXmlChild, OptionalXmlProperty};
    use crate::Sbml;

    /// A `string` value keeps the characters XML has to escape (specification section 3.1.1):
    /// written through the property and read back from the serialized document, it is unchanged,
    /// and an escaped value in the source is read unescaped.
    #[test]
    fn a_string_value_survives_the_xml_escapes() {
        let source = format!(
            r#"<sbml xmlns="{core}" level="3" version="2">
                 <model id="m" name="a &amp; b &lt;c&gt; &quot;d&quot; &apos;e&apos;"/>
               </sbml>"#,
            core = crate::URL_SBML_CORE,
        );
        let document = Sbml::read_str(&source).unwrap();
        let model = document.model().get().unwrap();
        assert_eq!(model.name().get().as_deref(), Some(r#"a & b <c> "d" 'e'"#));

        let value = r#"<tag attr="x"> & 'y' "#.to_string();
        model.name().set_some(&value);
        let saved = Sbml::read_str(&document.to_xml_string().unwrap()).unwrap();
        let name = saved.model().get().unwrap().name().get();
        assert_eq!(name, Some(value));
    }
}
