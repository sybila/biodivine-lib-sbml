//! The walk of the `multi` objects, and the rules that need more than one element.
//!
//! Most rules of the package are table rows: the type check reads the attributes of an element from
//! `constants::element` (the core half under one rule and the package half under another), its
//! children under the container rule of its class, its required attributes under the rule that
//! states them, and the values of its typed attributes from `constants::package_value_rules`. What is
//! left is *the walk*: an object of the package is validated as an `SBase`, and the containers it
//! owns are handed to the same walk, so the objects below it are reached.
//!
//! The cross-object rules of the package (whether a component identifier resolves, whether a
//! feature's type belongs to the species type of its species, whether a compartment reference agrees
//! with the compartment that holds it) are not in this module: each of them needs an index of the
//! whole model, which no single element can build.
//!
//! ## How the walk reaches an [`IntraSpeciesReaction`]
//!
//! An [`IntraSpeciesReaction`] is a child of the model's `listOfReactions`, whose typed list hands
//! out every item as a core [`Reaction`](crate::core::Reaction). The generic list walk skips the
//! multi item (its two filters match core `reaction` elements only), but the model's own walk does
//! not leave the element unvalidated: it casts each item of the list to the class and runs the two
//! walks this module generates for it, so the element is validated as an `SBase` and type-checked
//! under the row of its own name (its content-model rules are `multi-21601` and `multi-21602`)
//! rather than under the `reaction` row. The rules of the document pass that read a reaction's
//! species references (`multi-10202`, `multi-21702`, `multi-21904` to `multi-21906`) reach it
//! through the same list, which the pass reads without the filter. A caller reads it by
//! downcasting an item of `Model::reactions`: `try_downcast::<IntraSpeciesReaction>`.
use crate::cancellation::CancellationCheck;
use crate::core::validation::sbase::validate_sbase;
mod pass;

pub(crate) use pass::validate_multi;

use crate::core::validation::{validate_list_of_objects, SbmlValidable};
use crate::core::{MetaId, SId};
use crate::multi::{
    AbstractSpeciesFeature, BindingSiteSpeciesType, CompartmentReference, InSpeciesTypeBond,
    IntraSpeciesReaction, MultiSpeciesType, OutwardBindingSite, PossibleSpeciesFeatureValue,
    SpeciesFeature, SpeciesFeatureType, SpeciesFeatureValue, SpeciesType,
    SpeciesTypeComponentIndex, SpeciesTypeComponentMapInProduct, SpeciesTypeInstance,
    SubListOfSpeciesFeatures,
};
use crate::xml::{OptionalXmlChild, XmlSubtype, XmlSupertype};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

/// Validates the containers a package object owns, and the objects inside them.
///
/// The macros exist because the walks of this module differ only in their accessors: an object is
/// validated as an `SBase` and each container it owns is handed to the same walk, so writing the
/// `if let Some(list) = ... .get()` block by hand for every class would be the duplication this
/// crate's table mechanisms exist to avoid. The three macros below generate the walks of the
/// fourteen classes whose shape is one of theirs; the group of states and the supertype its items
/// are read as, whose walks are written out by hand below, are the other two.
macro_rules! validate_containers {
    ($object:expr, $issues:ident, $identifiers:ident, $meta_ids:ident, $check:ident, [$($child:ident),* $(,)?]) => {
        $(
            if let Some(list) = $object.$child().get() {
                validate_list_of_objects(&list, $issues, $identifiers, $meta_ids, $check)?;
            }
        )*
    };
}

/// Generates the object walk of a class that owns containers.
macro_rules! walk_with_containers {
    ($type:ty, [$($child:ident),* $(,)?]) => {
        impl SbmlValidable for $type {
            fn validate_object(
                &self,
                issues: &mut Vec<SbmlIssue>,
                identifiers: &mut HashSet<SId>,
                meta_ids: &mut HashSet<MetaId>,
                check: &mut CancellationCheck,
            ) -> SbmlResult<()> {
                check.tick()?;
                validate_sbase(self, issues, identifiers, meta_ids);
                validate_containers!(self, issues, identifiers, meta_ids, check, [$($child),*]);
                Ok(())
            }
        }

    };
}

/// Generates the object walk of a class that owns no container.
macro_rules! walk_without_containers {
    ($($type:ty),* $(,)?) => {
        $(
            impl SbmlValidable for $type {
                fn validate_object(
                    &self,
                    issues: &mut Vec<SbmlIssue>,
                    identifiers: &mut HashSet<SId>,
                    meta_ids: &mut HashSet<MetaId>,
                    check: &mut CancellationCheck,
                ) -> SbmlResult<()> {
                    check.tick()?;
                    validate_sbase(self, issues, identifiers, meta_ids);
                    Ok(())
                }
            }

        )*
    };
}

walk_with_containers!(
    SpeciesType,
    [
        species_feature_types,
        species_type_instances,
        species_type_component_indexes,
        in_species_type_bonds,
    ]
);
walk_with_containers!(SpeciesFeatureType, [possible_species_feature_values]);
walk_with_containers!(SpeciesFeature, [values]);
walk_without_containers!(
    PossibleSpeciesFeatureValue,
    SpeciesTypeInstance,
    SpeciesTypeComponentIndex,
    InSpeciesTypeBond,
    OutwardBindingSite,
    SpeciesFeatureValue,
    CompartmentReference,
    SpeciesTypeComponentMapInProduct,
    IntraSpeciesReaction,
);

/// The two concrete classes of the species type hierarchy walk as their supertype.
///
/// They own the same containers and state nothing of their own beyond the element name, so one
/// implementation of the walk is enough; it is the supertype's.
macro_rules! walk_as_the_supertype {
    ($($type:ty),* $(,)?) => {
        $(
            impl SbmlValidable for $type {
                fn validate_object(
                    &self,
                    issues: &mut Vec<SbmlIssue>,
                    identifiers: &mut HashSet<SId>,
                    meta_ids: &mut HashSet<MetaId>,
                    check: &mut CancellationCheck,
                ) -> SbmlResult<()> {
                    self.upcast().validate(issues, identifiers, meta_ids, check)
                }
            }

        )*
    };
}

walk_as_the_supertype!(MultiSpeciesType, BindingSiteSpeciesType);

impl SbmlValidable for SubListOfSpeciesFeatures {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        // The group holds its features directly, without a container, so the walk is a loop over the
        // children rather than a list accessor.
        for feature in self.species_features() {
            feature.validate(issues, identifiers, meta_ids, check)?;
        }
        Ok(())
    }
}

impl SbmlValidable for AbstractSpeciesFeature {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        // A container of the package hands out its items as this supertype, so the walk of an item
        // goes through the concrete class it is: a `speciesFeature` and a `subListOfSpeciesFeatures`
        // carry different children, and only one of the two casts succeeds.
        if let Some(feature) = self.try_downcast::<SpeciesFeature>() {
            feature.validate(issues, identifiers, meta_ids, check)
        } else if let Some(group) = self.try_downcast::<SubListOfSpeciesFeatures>() {
            group.validate(issues, identifiers, meta_ids, check)
        } else {
            Ok(())
        }
    }
}
