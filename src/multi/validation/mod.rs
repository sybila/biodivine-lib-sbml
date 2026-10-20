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
//! ## What the walk does not reach
//!
//! An [`IntraSpeciesReaction`] is a child of the model's `listOfReactions`, whose typed list is a
//! list of core [`Reaction`](crate::core::Reaction) objects: the core walk skips an item that is not a core `reaction`
//! (the element name and the namespace both differ), so the element is never type-checked as a
//! reaction and never validated as an `SBase`. Its content model and its rules are checked by the
//! package's document pass, which reaches it by name. A caller reads it by downcasting an item of
//! `Model::reactions`: `try_downcast::<IntraSpeciesReaction>`.
use crate::cancellation::CancellationCheck;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::type_check::{type_check_of_list, type_check_problems, CanTypeCheck};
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
use crate::xml::{OptionalXmlChild, XmlSubtype, XmlSupertype, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

/// Validates the containers a package object owns, and the objects inside them.
///
/// The macros exist because sixteen classes of the package share the shape "an `SBase` and its
/// lists": writing the same `if let Some(list) = ... .get()` block sixteen times would be the
/// duplication this crate's table mechanisms exist to avoid, and the accessors are the one thing
/// that differs between the classes.
macro_rules! validate_containers {
    ($object:expr, $issues:ident, $identifiers:ident, $meta_ids:ident, $check:ident, [$($child:ident),* $(,)?]) => {
        $(
            if let Some(list) = $object.$child().get() {
                validate_list_of_objects(&list, $issues, $identifiers, $meta_ids, $check)?;
            }
        )*
    };
}

/// Type-checks the containers a package object owns, once per element.
///
/// The counterpart of [`validate_containers`] for the type check, which is the pass that reports the
/// attributes and the content model of each element.
macro_rules! type_check_containers {
    ($object:expr, $issues:ident, $check:ident, [$($child:ident),* $(,)?]) => {
        $(
            if let Some(list) = $object.$child().get() {
                type_check_of_list(&list, $issues, $check)?;
            }
        )*
    };
}

/// Generates the two walks of a class that owns containers.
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

        impl CanTypeCheck for $type {
            fn type_check(
                &self,
                issues: &mut Vec<SbmlIssue>,
                check: &mut CancellationCheck,
            ) -> SbmlResult<()> {
                check.tick()?;
                issues.extend(type_check_problems(self.xml_element()));
                type_check_containers!(self, issues, check, [$($child),*]);
                Ok(())
            }
        }
    };
}

/// Generates the two walks of a class that owns no container.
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

            impl CanTypeCheck for $type {}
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

            impl CanTypeCheck for $type {
                fn type_check(
                    &self,
                    issues: &mut Vec<SbmlIssue>,
                    check: &mut CancellationCheck,
                ) -> SbmlResult<()> {
                    self.upcast().type_check(issues, check)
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

impl CanTypeCheck for SubListOfSpeciesFeatures {
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        issues.extend(type_check_problems(self.xml_element()));
        for feature in self.species_features() {
            feature.type_check(issues, check)?;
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

impl CanTypeCheck for AbstractSpeciesFeature {
    fn type_check(
        &self,
        issues: &mut Vec<SbmlIssue>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        // The element-local checks are the same for both names (the tables are keyed by the tag
        // name), and the children are the ones of the concrete class: a `speciesFeature` owns a list
        // of values and a `subListOfSpeciesFeatures` owns its features, so the walk casts and
        // descends the way the validation walk does.
        if let Some(feature) = self.try_downcast::<SpeciesFeature>() {
            feature.type_check(issues, check)
        } else if let Some(group) = self.try_downcast::<SubListOfSpeciesFeatures>() {
            group.type_check(issues, check)
        } else {
            check.tick()?;
            issues.extend(type_check_problems(self.xml_element()));
            Ok(())
        }
    }
}
