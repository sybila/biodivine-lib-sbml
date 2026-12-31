//! The MathML extension: two attributes the package adds to a `ci` element.
//!
//! A kinetic law of this package refers to species references that the mathematics needs to tell
//! apart: two reactants of the same species in the same reaction differ only by *which* reference
//! the rate law means. The package therefore adds two attributes to the MathML `ci` element
//! (`RelaxNG/sbml-multi/mml-multi.rng`, the package's MathML companion schema):
//!
//!  * `multi:speciesReference` names the species reference of the enclosing reaction the symbol
//!    refers to (rule `multi-10202`);
//!  * `multi:representationType` says whether the symbol stands for the sum of the species or for
//!    its numeric value (rule `multi-10203`).
//!
//! The specification's example `simmune_Ecad.xml` writes the first of the two as
//! `<ci multi:speciesReference="Intra_Complex_Cis_Association_r1"> sp_Ecad_6 </ci>`, which is what
//! [`Ci::species_reference`](crate::math::Ci::species_reference) reads.
//!
//! The class the crate models is the MathML `ci` of [`crate::math`]: an extension of the MathML
//! subset, not a new element, so the accessors are added to the existing type rather than wrapped in
//! one of this package's own.
use crate::constants::namespaces::NS_MULTI;
use crate::core::SId;
use crate::math::Ci;
use crate::xml::{OptionalSbmlProperty, XmlPropertyType, XmlWrapper};
use std::fmt::Display;

/// The `representationType` attribute of a `ci` element: what a species symbol stands for.
///
/// The two values are the whole of the type (rule `multi-10203` states it): `sum` means the sum over
/// all values of the species, `numericValue` means the numeric value of one species. A value outside
/// the set does not parse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RepresentationType {
    /// The symbol stands for the sum of the species over the compartment.
    Sum,
    /// The symbol stands for the numeric value of one species.
    NumericValue,
}

impl RepresentationType {
    /// Every value of this enumeration, in declaration order.
    pub const ALL: &'static [Self] = &[RepresentationType::Sum, RepresentationType::NumericValue];
}

impl Display for RepresentationType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let value = match self {
            RepresentationType::Sum => "sum",
            RepresentationType::NumericValue => "numericValue",
        };
        write!(f, "{value}")
    }
}

impl From<RepresentationType> for String {
    fn from(value: RepresentationType) -> Self {
        value.to_string()
    }
}

impl TryFrom<String> for RepresentationType {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "sum" => Ok(RepresentationType::Sum),
            "numericValue" => Ok(RepresentationType::NumericValue),
            _ => Err(format!(
                "RepresentationType '{value}' is not a value of the type."
            )),
        }
    }
}

impl XmlPropertyType for RepresentationType {
    fn try_get(value: Option<&str>) -> Result<Option<Self>, String> {
        match value {
            Some(value) => RepresentationType::try_from(value.to_string()).map(Some),
            None => Ok(None),
        }
    }

    fn set(&self) -> Option<String> {
        Some(self.to_string())
    }
}

impl Ci {
    /// The value of the `multi:speciesReference` attribute, when the document writes one: the
    /// identifier of the species reference of the enclosing reaction that the symbol refers to.
    ///
    /// The sentence is phrased as the value of the attribute rather than as the `x` attribute of
    /// this `<ci>` element because the crate's documentation scan expects the latter form above an
    /// accessor that names the attribute in a `self.…(..)` call, and this accessor builds the
    /// property directly (`ci` is not an `SBase`).
    ///
    /// Rule `multi-10202` requires the identifier to name a species reference of the same reaction;
    /// this accessor reads the value and does not resolve it, because the reaction is the caller's
    /// to find (`Ci` is a child of the mathematics, not of the reaction).
    pub fn species_reference(&self) -> OptionalSbmlProperty<'_, SId> {
        // The `ci` element is a MathML element, not an `SBase`, so the accessor is built here
        // rather than through the `SBase` helper `optional_package_property`. The two namespace
        // arguments say the same thing they say for a package element: the attribute and the element
        // are both read in the `multi` namespace.
        OptionalSbmlProperty::new(self.xml_element(), "speciesReference", NS_MULTI, NS_MULTI)
    }

    /// The value of the `multi:representationType` attribute, when the document writes one:
    /// whether the symbol stands for the sum or for the numeric value of the species.
    pub fn representation_type(&self) -> OptionalSbmlProperty<'_, RepresentationType> {
        OptionalSbmlProperty::new(self.xml_element(), "representationType", NS_MULTI, NS_MULTI)
    }
}
