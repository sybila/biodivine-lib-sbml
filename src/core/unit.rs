use crate::constants::namespaces::NS_SBML_CORE;
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::xml::{
    Document, RequiredSbmlProperty, RequiredXmlProperty, XmlDefault, XmlElement, XmlPropertyType,
};
use sbml_macros::{SBase, XmlWrapper};
use std::str::FromStr;
use strum_macros::{Display, EnumString};

/// The `<unit>` element of the SBML core specification: one base unit raised to an exponent
/// and scaled, the item of a [`UnitDefinition`](crate::core::UnitDefinition) list.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "unit", namespace = NS_SBML_CORE)]
pub struct Unit(XmlElement);

impl Unit {
    /// The `kind` attribute of this `<unit>` element.
    pub fn kind(&self) -> RequiredSbmlProperty<'_, BaseUnit> {
        self.required_sbml_property("kind")
    }

    /// The `exponent` attribute of this `<unit>` element.
    pub fn exponent(&self) -> RequiredSbmlProperty<'_, f64> {
        self.required_sbml_property("exponent")
    }

    /// The `scale` attribute of this `<unit>` element.
    pub fn scale(&self) -> RequiredSbmlProperty<'_, u32> {
        self.required_sbml_property("scale")
    }

    /// The `multiplier` attribute of this `<unit>` element.
    pub fn multiplier(&self) -> RequiredSbmlProperty<'_, f64> {
        self.required_sbml_property("multiplier")
    }
}

impl XmlDefault for Unit {
    fn default(document: Document) -> Self {
        let unit = Unit::new_empty(document);

        unit.kind().set(&BaseUnit::Dimensionless);
        unit.multiplier().set(&1.0);
        unit.scale().set(&0);
        unit.exponent().set(&1.0);
        unit
    }
}

/// The base units a `<unit>` element's `kind` attribute can name (Section 4.4.2): the units
/// SBML pre-declares, from which every other unit is built by a
/// [`UnitDefinition`](crate::core::UnitDefinition).
///
/// Every variant's name is its written form, so the type round-trips through `Display` and
/// `FromStr`, and each name is a valid [`SId`], which is what a property that takes a unit
/// (an `SId` naming a `UnitDefinition` or one of these names) is checked against.
///
/// The variants are the units of SBML Level 3, which is the version this crate writes. A published
/// version of Level 2 differs in two places, and the validation layer states both as a version delta
/// rather than as a second enumeration
/// (`crate::constants::deltas::ATTRIBUTE_VALUE_DELTAS`): `avogadro` is a base unit from Level 3 on,
/// and Level 2 Version 1 lists `Celsius`, which Version 2 removed. A reader that has to accept a
/// Level 2 document's `kind` reads it through that delta (the `base_unit` arm of the type check),
/// not through this type alone; the spellings `litre` and `metre` are the ones every level uses.
#[derive(Debug, Display, EnumString, PartialEq, Eq, Hash, Clone, Copy)]
pub enum BaseUnit {
    /// The `ampere` value.
    #[strum(serialize = "ampere")]
    Ampere,
    /// The `avogadro` value.
    #[strum(serialize = "avogadro")]
    Avogadro,
    /// The `becquerel` value.
    #[strum(serialize = "becquerel")]
    Becquerel,
    /// The `candela` value.
    #[strum(serialize = "candela")]
    Candela,
    /// The `coulomb` value.
    #[strum(serialize = "coulomb")]
    Coulomb,
    /// The `dimensionless` value.
    #[strum(serialize = "dimensionless")]
    Dimensionless,
    /// The `farad` value.
    #[strum(serialize = "farad")]
    Farad,
    /// The `gram` value.
    #[strum(serialize = "gram")]
    Gram,
    /// The `gray` value.
    #[strum(serialize = "gray")]
    Gray,
    /// The `hertz` value.
    #[strum(serialize = "hertz")]
    Hertz,
    /// The `henry` value.
    #[strum(serialize = "henry")]
    Henry,
    /// The `item` value.
    #[strum(serialize = "item")]
    Item,
    /// The `joule` value.
    #[strum(serialize = "joule")]
    Joule,
    /// The `katal` value.
    #[strum(serialize = "katal")]
    Katal,
    /// The `kelvin` value.
    #[strum(serialize = "kelvin")]
    Kelvin,
    /// The `kilogram` value.
    #[strum(serialize = "kilogram")]
    Kilogram,
    /// The `litre` value.
    #[strum(serialize = "litre")]
    Litre,
    /// The `lumen` value.
    #[strum(serialize = "lumen")]
    Lumen,
    /// The `lux` value.
    #[strum(serialize = "lux")]
    Lux,
    /// The `metre` value.
    #[strum(serialize = "metre")]
    Metre,
    /// The `mole` value.
    #[strum(serialize = "mole")]
    Mole,
    /// The `newton` value.
    #[strum(serialize = "newton")]
    Newton,
    /// The `ohm` value.
    #[strum(serialize = "ohm")]
    Ohm,
    /// The `pascal` value.
    #[strum(serialize = "pascal")]
    Pascal,
    /// The `radian` value.
    #[strum(serialize = "radian")]
    Radian,
    /// The `second` value.
    #[strum(serialize = "second")]
    Second,
    /// The `siemens` value.
    #[strum(serialize = "siemens")]
    Siemens,
    /// The `sievert` value.
    #[strum(serialize = "sievert")]
    Sievert,
    /// The `steradian` value.
    #[strum(serialize = "steradian")]
    Steradian,
    /// The `tesla` value.
    #[strum(serialize = "tesla")]
    Tesla,
    /// The `volt` value.
    #[strum(serialize = "volt")]
    Volt,
    /// The `watt` value.
    #[strum(serialize = "watt")]
    Watt,
    /// The `weber` value.
    #[strum(serialize = "weber")]
    Weber,
}

impl BaseUnit {
    /// Every value of this enumeration, in declaration order.
    pub const ALL: &'static [Self] = &[
        BaseUnit::Ampere,
        BaseUnit::Avogadro,
        BaseUnit::Becquerel,
        BaseUnit::Candela,
        BaseUnit::Coulomb,
        BaseUnit::Dimensionless,
        BaseUnit::Farad,
        BaseUnit::Gram,
        BaseUnit::Gray,
        BaseUnit::Hertz,
        BaseUnit::Henry,
        BaseUnit::Item,
        BaseUnit::Joule,
        BaseUnit::Katal,
        BaseUnit::Kelvin,
        BaseUnit::Kilogram,
        BaseUnit::Litre,
        BaseUnit::Lumen,
        BaseUnit::Lux,
        BaseUnit::Metre,
        BaseUnit::Mole,
        BaseUnit::Newton,
        BaseUnit::Ohm,
        BaseUnit::Pascal,
        BaseUnit::Radian,
        BaseUnit::Second,
        BaseUnit::Siemens,
        BaseUnit::Sievert,
        BaseUnit::Steradian,
        BaseUnit::Tesla,
        BaseUnit::Volt,
        BaseUnit::Watt,
        BaseUnit::Weber,
    ];
}

impl From<BaseUnit> for SId {
    /// Convert a base unit into the identifier that names it.
    ///
    /// # Panics
    ///
    /// The names of the [`BaseUnit`] variants are valid identifiers by construction (they are
    /// lower-case ASCII words), so this conversion cannot fail; it panics if that invariant
    /// is ever broken by a new variant.
    fn from(value: BaseUnit) -> Self {
        SId::try_from(value.to_string()).expect("The name of a BaseUnit variant is a valid SId.")
    }
}

/// A conversion between an XML attribute and a [BaseUnit] value.
///
/// ## Specification
///  - Section 4.4.2
impl XmlPropertyType for BaseUnit {
    fn try_get(value: Option<&str>) -> Result<Option<Self>, String> {
        match value {
            Some(value) => match BaseUnit::from_str(value) {
                Ok(unit) => Ok(Some(unit)),
                Err(e) => Err(format!(
                    "Value `{value}` does not represent a valid base unit ({})",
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
