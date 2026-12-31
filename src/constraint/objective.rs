use crate::constants::namespaces::NS_FBC;
use crate::constraint::flux_objective::FluxObjective;
use crate::core::sbase::SbmlUtils;
use crate::core::{Model, SId};
use crate::xml::{
    Document, OptionalSbmlProperty, OptionalXmlProperty, RequiredSbmlChild, RequiredSbmlProperty,
    RequiredXmlProperty, XmlChild, XmlChildDefault, XmlElement, XmlList, XmlProperty,
    XmlPropertyType, XmlWrapper,
};
use sbml_macros::{SBase, XmlWrapper};
use std::fmt::Display;
/// The `fbc:type` of an objective: the direction in which the objective is optimized, one of the
/// two values of the package's `FbcType` primitive (FBC Package, Section 3.2.1, "Type FbcType";
/// the attribute itself is the Objective class's required `type` attribute, Section 3.6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FbcType {
    /// The objective is maximized.
    Maximize,
    /// The objective is minimized.
    Minimize,
}

impl FbcType {
    /// Every value of this enumeration, in declaration order.
    pub const ALL: &'static [Self] = &[FbcType::Maximize, FbcType::Minimize];
}

impl Display for FbcType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let xsi = match self {
            FbcType::Maximize => "maximize",
            FbcType::Minimize => "minimize",
        };

        write!(f, "{}", xsi)
    }
}

impl From<FbcType> for String {
    fn from(value: FbcType) -> Self {
        value.to_string()
    }
}

impl TryFrom<String> for FbcType {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "maximize" => Ok(FbcType::Maximize),
            "minimize" => Ok(FbcType::Minimize),
            _ => Err(format!("FbcType '{value}' is not valid value.")),
        }
    }
}

impl XmlPropertyType for FbcType {
    fn try_get(value: Option<&str>) -> Result<Option<Self>, String> {
        match value {
            Some(value) => match FbcType::try_from(value.to_string()) {
                Ok(fbc) => Ok(Some(fbc)),
                Err(message) => Err(message),
            },
            None => Ok(None),
        }
    }

    fn set(&self) -> Option<String> {
        Some(self.to_string())
    }
}
/// The `<objective>` element of the FBC (Flux Balance Constraints) package specification.
#[derive(Clone, Debug, PartialEq, Eq, SBase, XmlWrapper)]
#[sbml_object(name = "objective", namespace = NS_FBC)]
pub struct Objective(XmlElement);

impl Objective {
    /// Creates a new `<objective>` element with the given `id`, `bound_type`.
    pub fn new(document: Document, id: SId, bound_type: FbcType) -> Objective {
        let obj = Objective::new_empty(document);
        obj.id().set(&id);
        obj.bound_type().set(&bound_type);
        obj
    }
    /// The `id` attribute of this `<objective>` element.
    pub fn id(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_package_property("id", NS_FBC, NS_FBC)
    }
    /// The `name` attribute of this `<objective>` element.
    pub fn name(&self) -> OptionalSbmlProperty<'_, String> {
        self.optional_package_property("name", NS_FBC, NS_FBC)
    }
    /// The `type` attribute of this `<objective>` element.
    pub fn bound_type(&self) -> RequiredSbmlProperty<'_, FbcType> {
        self.required_package_property("type", NS_FBC, NS_FBC)
    }

    /// The `listOfFluxObjectives` child of this `<objective>` element, as a list of [`FluxObjective`].
    pub fn flux_objectives(&self) -> RequiredSbmlChild<'_, XmlList<FluxObjective>> {
        self.required_package_child("listOfFluxObjectives", NS_FBC, false)
    }
}

impl Model {
    /// The value of the `fbc:activeObjective` attribute of this model's `listOfObjectives` child.
    ///
    /// The attribute belongs to the `listOfObjectives` *container*, not to the `<model>` element, and
    /// the container has no type of its own: [`Model::objectives`] hands out the `XmlList<Objective>` it
    /// reads. A property handle cannot therefore be built from a `Model`, because the handle borrows the
    /// element it reads, and the two ways of getting one are both worse than this pair: giving the
    /// container a wrapper type would change the return type of `Model::objectives` for the sake of one
    /// attribute, and a second accessor to the same element would break the crate's rule that an item
    /// has one canonical way to be reached.
    ///
    /// The read is a *value* accessor in the shape of
    /// [`math_node`](crate::core::InitialAssignment::math_node): it answers "what is the value" with
    /// `None` when the model has no `listOfObjectives` child or the attribute is not set. It reads
    /// through the package-aware property, so a document that binds the FBC Version 1 URL, or binds FBC
    /// under a prefix of its own, reads correctly: the name is resolved in the namespace the *document*
    /// uses.
    ///
    /// A value that is not a valid `SId` reads as `None` as well, and the accessor does not panic on it.
    /// The two states are not distinguishable here, which is the behaviour of every identifier-valued
    /// accessor of this crate: the conversion of [`SId`] treats an unparsable value as an absent one, so
    /// validation does not report it either (`src/core/sbase.rs`, the `XmlPropertyType` implementation
    /// of `SId`). Reading through [`get_checked`](crate::xml::XmlProperty::get_checked) instead of the
    /// panicking `get` is what keeps a malformed attribute from turning a read into a crash.
    ///
    /// # Example
    ///
    /// ```rust
    /// use biodivine_lib_sbml::constraint::{FbcType, Objective};
    /// use biodivine_lib_sbml::core::SId;
    /// use biodivine_lib_sbml::xml::{XmlChildDefault, XmlWrapper};
    /// use biodivine_lib_sbml::Sbml;
    ///
    /// let document = Sbml::default();
    /// let model = document.model().get_or_create();
    /// assert_eq!(model.active_objective(), None);
    ///
    /// let id = SId::try_from("growth").unwrap();
    /// let objective = Objective::new(document.xml_element().document(), id.clone(), FbcType::Maximize);
    /// model.objectives().get_or_create().push(objective);
    /// model.set_active_objective(&id);
    /// assert_eq!(model.active_objective(), Some(id));
    /// ```
    pub fn active_objective(&self) -> Option<SId> {
        let list_of_objectives = self.objectives().get_raw()?;
        // The same namespace pair the accessors of an FBC element use: the attribute lives in the
        // FBC namespace and so does the element that carries it.
        let property = OptionalSbmlProperty::<SId>::new(
            &list_of_objectives,
            "activeObjective",
            NS_FBC,
            NS_FBC,
        );
        property.get_checked().ok().flatten()
    }

    /// Sets the `fbc:activeObjective` attribute of this model's `listOfObjectives` child, creating
    /// the container when the model has none.
    ///
    /// The container is created the way [`XmlChildDefault::get_or_create`] creates any list child,
    /// and the attribute is written through the package-aware property, so the document ends up with
    /// the FBC namespace declared and with the attribute under the FBC namespace rather than under a
    /// prefix it does not declare.
    ///
    /// [`clear_active_objective`](Self::clear_active_objective) removes the attribute again.
    ///
    /// [`XmlChildDefault::get_or_create`]: crate::xml::XmlChildDefault::get_or_create
    pub fn set_active_objective(&self, objective: &SId) {
        let list_of_objectives = self.objectives().get_or_create();
        let property = OptionalSbmlProperty::<SId>::new(
            list_of_objectives.xml_element(),
            "activeObjective",
            NS_FBC,
            NS_FBC,
        );
        property.set(Some(objective));
    }

    /// Removes the `fbc:activeObjective` attribute of this model's `listOfObjectives` child, in
    /// whichever namespace spelling the document uses; the list itself and its objectives stay.
    /// A model without the list, or a list without the attribute, is left unchanged.
    ///
    /// The attribute is required on a `listOfObjectives` (FBC rule `fbc-20206`), so a document
    /// whose list still holds objectives is invalid until it is set again: the removal is the
    /// step an editor takes before it picks another objective or removes the list.
    ///
    /// # Example
    ///
    /// ```rust
    /// use biodivine_lib_sbml::core::SId;
    /// use biodivine_lib_sbml::xml::XmlChildDefault;
    /// use biodivine_lib_sbml::Sbml;
    ///
    /// let document = Sbml::default();
    /// let model = document.model().get_or_create();
    /// model.set_active_objective(&SId::try_from("growth").unwrap());
    /// model.clear_active_objective();
    /// assert_eq!(model.active_objective(), None);
    /// ```
    pub fn clear_active_objective(&self) {
        let Some(list_of_objectives) = self.objectives().get_raw() else {
            return;
        };
        let property = OptionalSbmlProperty::<SId>::new(
            &list_of_objectives,
            "activeObjective",
            NS_FBC,
            NS_FBC,
        );
        // The name a *read* resolves, so the removal finds the attribute in the namespace the
        // document binds (an FBC Version 1 document keeps it under that URL). `XmlProperty::clear`
        // resolves the written name instead, which declares the crate's FBC version on `<sbml>`
        // and looks for the attribute under that URL. A name that does not resolve names an
        // attribute the element cannot carry, so there is nothing to remove.
        if let Ok(name) = property.qualified_name(false) {
            list_of_objectives.element().remove_attribute(&name);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::core::SId;
    use crate::xml::{OptionalXmlChild, XmlChild, XmlChildDefault};
    use crate::Sbml;

    /// The FBC Version 1 namespace URL: not the version this crate writes with.
    const FBC_V1: &str = "http://www.sbml.org/sbml/level3/version1/fbc/version1";
    const CORE_L3V1: &str = "http://www.sbml.org/sbml/level3/version1/core";

    /// A Level 3 Version 1 document with one objective, whose FBC content is written in the
    /// namespace `version_url` under the prefix `prefix`.
    fn document(version_url: &str, prefix: &str, active: &str) -> String {
        format!(
            r#"<sbml xmlns="{CORE_L3V1}" xmlns:{prefix}="{version_url}" {prefix}:required="false"
                    level="3" version="1">
                 <model id="m" {prefix}:strict="false">
                   <listOfParameters><parameter id="R1" constant="true"/></listOfParameters>
                   <{prefix}:listOfObjectives {prefix}:activeObjective="{active}">
                     <{prefix}:objective {prefix}:id="obj" {prefix}:type="maximize">
                       <{prefix}:listOfFluxObjectives>
                         <{prefix}:fluxObjective {prefix}:reaction="R1" {prefix}:coefficient="1"/>
                       </{prefix}:listOfFluxObjectives>
                     </{prefix}:objective>
                   </{prefix}:listOfObjectives>
                 </model>
               </sbml>"#
        )
    }

    #[test]
    fn the_active_objective_is_read_from_the_example_document() {
        let document =
            Sbml::read_path("test-inputs/test-fbc/example_fbc.xml").expect("readable document");
        let model = document.model().get().expect("the example has a model");
        assert_eq!(
            model.active_objective().map(|it| it.to_string()),
            Some("atp_consume_max".to_string())
        );
    }

    /// The read resolves the attribute in the namespace the *document* binds, not in the one this
    /// crate writes with: a Version 1 document, or one that spells FBC with a prefix of its own,
    /// carries the attribute in that namespace, and a lookup in the written URL would read it as
    /// absent.
    #[test]
    fn the_active_objective_is_read_through_the_package_resolution() {
        for (version_url, prefix) in [(FBC_V1, "fbc"), (FBC_V1, "flux")] {
            let document = Sbml::read_str(&document(version_url, prefix, "obj"))
                .expect("well-formed document");
            let model = document.model().get().expect("the document has a model");
            assert_eq!(
                model.active_objective().map(|it| it.to_string()),
                Some("obj".to_string()),
                "The attribute is in the namespace {version_url} under the prefix {prefix}."
            );
        }
    }

    /// The removal finds the attribute the way the read does, in the namespace the document binds,
    /// and keeps the list and its objective; on a model without the list it changes nothing.
    #[test]
    fn the_active_objective_is_cleared_through_the_package_resolution() {
        for (version_url, prefix) in [(FBC_V1, "fbc"), (FBC_V1, "flux")] {
            let document = Sbml::read_str(&document(version_url, prefix, "obj"))
                .expect("well-formed document");
            let model = document.model().get().expect("the document has a model");
            model.clear_active_objective();
            assert_eq!(
                model.active_objective(),
                None,
                "{version_url} under {prefix}"
            );
            let xml = document.to_xml_string().expect("serialises");
            assert!(!xml.contains("activeObjective"), "{xml}");
            assert!(xml.contains(&format!("{prefix}:objective ")), "{xml}");
        }
        let document = Sbml::default();
        let model = document.model().get_or_create();
        let before = document.to_xml_string().expect("serialises");
        model.clear_active_objective();
        assert_eq!(document.to_xml_string().expect("serialises"), before);
    }

    #[test]
    fn a_model_without_the_container_has_no_active_objective() {
        let document = format!(
            r#"<sbml xmlns="{CORE_L3V1}" xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
                    fbc:required="false" level="3" version="1">
                 <model id="m" fbc:strict="false"/>
               </sbml>"#
        );
        let document = Sbml::read_str(&document).expect("well-formed document");
        let model = document.model().get().expect("the document has a model");
        assert_eq!(model.active_objective(), None);
    }

    /// A value that is not a valid `SId` reads as `None` rather than panicking, and it does not
    /// read as some other value: the accessor cannot distinguish "absent" from "malformed", which
    /// is what its documentation states.
    ///
    /// The crate does not report the malformed value either, because the `SId` conversion treats an
    /// unparsable string as an absent attribute. That is a property of every identifier-valued
    /// accessor here and not of this one, and the test pins the accessor's half of it so that a
    /// future decision to report malformed identifiers is a decision rather than an accident.
    #[test]
    fn a_malformed_active_objective_reads_as_none() {
        let document = document(
            "http://www.sbml.org/sbml/level3/version1/fbc/version2",
            "fbc",
            "1 not an id",
        );
        let document = Sbml::read_str(&document).expect("well-formed document");
        let model = document.model().get().expect("the document has a model");
        assert_eq!(model.active_objective(), None);
        // The attribute *is* there, so the `None` is the conversion's answer and not a missing
        // child.
        assert_eq!(
            model
                .objectives()
                .get_raw()
                .unwrap()
                .get_attribute("activeObjective"),
            Some("1 not an id".to_string())
        );
    }

    /// Writing creates the container when the model has none, and the result re-reads as the value
    /// that was written; the document gains the FBC declaration the write needs.
    #[test]
    fn the_active_objective_can_be_written() {
        let document = format!(
            r#"<sbml xmlns="{CORE_L3V1}" xmlns:fbc="http://www.sbml.org/sbml/level3/version1/fbc/version2"
                    fbc:required="false" level="3" version="1">
                 <model id="m" fbc:strict="false"/>
               </sbml>"#
        );
        let document = Sbml::read_str(&document).expect("well-formed document");
        let model = document.model().get().expect("the document has a model");
        model.set_active_objective(&SId::try_from("obj".to_string()).expect("a valid identifier"));

        let written = document.to_xml_string().expect("the document serializes");
        assert!(
            written.contains(r#"fbc:activeObjective="obj""#),
            "The attribute is written in the FBC namespace: {written}"
        );
        let reread = Sbml::read_str(&written).expect("the written document is well-formed");
        let model = reread
            .model()
            .get()
            .expect("the written document has a model");
        assert_eq!(
            model.active_objective().map(|it| it.to_string()),
            Some("obj".to_string())
        );
        assert_eq!(model.objectives().get_or_create().len(), 0);
    }

    /// Overwriting an existing value replaces it, and the container is reused rather than duplicated.
    #[test]
    fn the_active_objective_can_be_overwritten() {
        let document = document(
            "http://www.sbml.org/sbml/level3/version1/fbc/version2",
            "fbc",
            "obj",
        );
        let document = Sbml::read_str(&document).expect("well-formed document");
        let model = document.model().get().expect("the document has a model");
        model
            .set_active_objective(&SId::try_from("other".to_string()).expect("a valid identifier"));
        assert_eq!(
            model.active_objective().map(|it| it.to_string()),
            Some("other".to_string())
        );
        assert_eq!(model.objectives().get_or_create().len(), 1);
    }
}
