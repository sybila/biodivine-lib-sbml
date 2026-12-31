use crate::constants::namespaces::{NS_DYN, NS_SBML_CORE};
use crate::core::sbase::SbmlUtils;
use crate::core::SId;
use crate::math::{Math, MathNode};
use crate::r#dyn::DynElement;
use crate::xml::{
    Document, OptionalChild, OptionalSbmlChild, OptionalSbmlProperty, OptionalXmlChild,
    RequiredSbmlProperty, RequiredXmlProperty, XmlDefault, XmlElement, XmlList,
};
use embed_doc_image::embed_doc_image;
use sbml_macros::{SBase, XmlWrapper};

/// The `<event>` element of the SBML core specification.
///
/// <!-- The specification's figure, sized as on every page that shows one: never wider than the page
///      and never upscaled. The selector matches the data URI `embed_doc_image` substitutes. -->
/// <style>
/// img[src^="data:image/svg+xml"] {
///     max-width: 100%;
///     height: auto;
///     display: block;
///     margin: 1rem auto;
/// }
/// </style>
///
/// ![UML class diagram from the SBML specification: `Event`, with its trigger, delay, priority and event assignments][sbml-event]
#[embed_doc_image("sbml-event", "docs-images/uml-event.svg")]
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "event", namespace = NS_SBML_CORE)]
pub struct Event(XmlElement);

impl XmlDefault for Event {
    fn default(document: Document) -> Self {
        Event::new(document, false)
    }
}

impl Event {
    /// Creates a new `<event>` element with the given `use_values_from_trigger_time`.
    pub fn new(document: Document, use_values_from_trigger_time: bool) -> Self {
        let obj = Event::new_empty(document);
        obj.use_values_from_trigger_time()
            .set(&use_values_from_trigger_time);
        obj
    }

    /// The `useValuesFromTriggerTime` attribute of this `<event>` element.
    pub fn use_values_from_trigger_time(&self) -> RequiredSbmlProperty<'_, bool> {
        self.required_sbml_property("useValuesFromTriggerTime")
    }

    /// The `trigger` child of this `<event>` element.
    pub fn trigger(&self) -> OptionalSbmlChild<'_, Trigger> {
        self.optional_sbml_child("trigger")
    }

    /// The `priority` child of this `<event>` element.
    pub fn priority(&self) -> OptionalSbmlChild<'_, Priority> {
        self.optional_sbml_child("priority")
    }

    /// The `delay` child of this `<event>` element.
    pub fn delay(&self) -> OptionalSbmlChild<'_, Delay> {
        self.optional_sbml_child("delay")
    }

    /// The `listOfEventAssignments` child of this `<event>` element, as a list of [`EventAssignment`].
    pub fn event_assignments(&self) -> OptionalSbmlChild<'_, XmlList<EventAssignment>> {
        self.optional_sbml_child("listOfEventAssignments")
    }

    /// The `dyn:applyToAll` attribute of this event, when the Dynamic Structures package applies:
    /// whether the event affects every object of the model or only the objects its
    /// [`dyn_elements`](Event::dyn_elements) list names.
    ///
    /// The attribute is a boolean (rule `dyn-20202`) and it is optional, and rule `dyn-20201` is the
    /// one that says it is the only attribute of the package an event may carry besides the
    /// `dyn:cboTerm` every object may have. Its meaning when it is absent is the package's business:
    /// a consumer that needs an answer decides what a missing attribute means, because no rule of
    /// the appendix states one.
    pub fn apply_to_all(&self) -> OptionalSbmlProperty<'_, bool> {
        self.optional_package_property("applyToAll", NS_DYN, NS_DYN)
    }

    /// The `<dyn:listOfDynElements>` child of this event, when the Dynamic Structures package
    /// applies: the objects the event applies to.
    ///
    /// The list is optional (rule `dyn-20204`), it may be empty, and rule `dyn-20203` permits at most
    /// one of it per event. Its items are [`DynElement`] references, each naming an object by `id`
    /// or by `metaid`; an event that says `dyn:applyToAll="true"` usually carries no list, and an
    /// event that carries one usually says `false`, but no rule of the appendix ties the two
    /// together, so the crate does not report a document that writes any combination.
    pub fn dyn_elements(&self) -> OptionalSbmlChild<'_, XmlList<DynElement>> {
        self.optional_package_child("listOfDynElements", NS_DYN, false)
    }
}

/// The `<trigger>` element of the SBML core specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "trigger", namespace = NS_SBML_CORE)]
pub struct Trigger(XmlElement);

impl XmlDefault for Trigger {
    fn default(document: Document) -> Self {
        Trigger::new(document, false, false)
    }
}

impl Trigger {
    /// Creates a new `<trigger>` element with the given `persistent`, `initial_value`.
    pub fn new(document: Document, persistent: bool, initial_value: bool) -> Self {
        let obj = Trigger::new_empty(document);
        obj.persistent().set(&persistent);
        obj.initial_value().set(&initial_value);
        obj
    }

    /// The `initialValue` attribute of this `<trigger>` element.
    pub fn initial_value(&self) -> RequiredSbmlProperty<'_, bool> {
        self.required_sbml_property("initialValue")
    }

    /// The `persistent` attribute of this `<trigger>` element.
    pub fn persistent(&self) -> RequiredSbmlProperty<'_, bool> {
        self.required_sbml_property("persistent")
    }

    /// The `math` child of this `<trigger>` element.
    pub fn math(&self) -> OptionalChild<'_, Math> {
        self.optional_math_child("math")
    }

    /// The MathML formula of this object as a typed node, or `None` when it has no `math` child.
    ///
    /// [`math`](Self::math) gives the raw element instead; attaching a new formula to a site is
    /// `self.math().set(Math::new(document, node))`.
    pub fn math_node(&self) -> Option<MathNode> {
        self.math().get().map(|it| it.node())
    }

    /// Replace the `math` child of this element with a new formula holding `expression`.
    ///
    /// The formula is built in this element's document, so the MathML namespace declaration
    /// lands on the new `<math>` element; a `math` child already present is replaced in
    /// place, and one that is absent is appended.
    pub fn set_math(&self, expression: MathNode) {
        crate::math::set_math_child(&self.math(), expression);
    }

    /// Replace the `math` child of this element with the formula `text` denotes, in the
    /// libSBML Level 3 infix syntax.
    ///
    /// On a parse error the element keeps the formula it had.
    ///
    /// # Errors
    ///
    /// Returns every error the parse found when `text` is not a formula of the subset.
    pub fn set_math_infix(&self, text: &str) -> Result<(), Vec<crate::math::infix::InfixError>> {
        crate::math::set_math_child_infix(&self.math(), text)
    }
}

/// The `<priority>` element of the SBML core specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "priority", namespace = NS_SBML_CORE)]
pub struct Priority(XmlElement);

impl XmlDefault for Priority {
    fn default(document: Document) -> Self {
        Priority::new_empty(document)
    }
}

impl Priority {
    /// The `math` child of this `<priority>` element.
    pub fn math(&self) -> OptionalChild<'_, Math> {
        self.optional_math_child("math")
    }

    /// The MathML formula of this object as a typed node, or `None` when it has no `math` child.
    ///
    /// [`math`](Self::math) gives the raw element instead; attaching a new formula to a site is
    /// `self.math().set(Math::new(document, node))`.
    pub fn math_node(&self) -> Option<MathNode> {
        self.math().get().map(|it| it.node())
    }

    /// Replace the `math` child of this element with a new formula holding `expression`.
    ///
    /// The formula is built in this element's document, so the MathML namespace declaration
    /// lands on the new `<math>` element; a `math` child already present is replaced in
    /// place, and one that is absent is appended.
    pub fn set_math(&self, expression: MathNode) {
        crate::math::set_math_child(&self.math(), expression);
    }

    /// Replace the `math` child of this element with the formula `text` denotes, in the
    /// libSBML Level 3 infix syntax.
    ///
    /// On a parse error the element keeps the formula it had.
    ///
    /// # Errors
    ///
    /// Returns every error the parse found when `text` is not a formula of the subset.
    pub fn set_math_infix(&self, text: &str) -> Result<(), Vec<crate::math::infix::InfixError>> {
        crate::math::set_math_child_infix(&self.math(), text)
    }
}

/// The `<delay>` element of the SBML core specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "delay", namespace = NS_SBML_CORE)]
pub struct Delay(XmlElement);

impl XmlDefault for Delay {
    fn default(document: Document) -> Self {
        Delay::new_empty(document)
    }
}

impl Delay {
    /// The `math` child of this `<delay>` element.
    pub fn math(&self) -> OptionalChild<'_, Math> {
        self.optional_math_child("math")
    }

    /// The MathML formula of this object as a typed node, or `None` when it has no `math` child.
    ///
    /// [`math`](Self::math) gives the raw element instead; attaching a new formula to a site is
    /// `self.math().set(Math::new(document, node))`.
    pub fn math_node(&self) -> Option<MathNode> {
        self.math().get().map(|it| it.node())
    }

    /// Replace the `math` child of this element with a new formula holding `expression`.
    ///
    /// The formula is built in this element's document, so the MathML namespace declaration
    /// lands on the new `<math>` element; a `math` child already present is replaced in
    /// place, and one that is absent is appended.
    pub fn set_math(&self, expression: MathNode) {
        crate::math::set_math_child(&self.math(), expression);
    }

    /// Replace the `math` child of this element with the formula `text` denotes, in the
    /// libSBML Level 3 infix syntax.
    ///
    /// On a parse error the element keeps the formula it had.
    ///
    /// # Errors
    ///
    /// Returns every error the parse found when `text` is not a formula of the subset.
    pub fn set_math_infix(&self, text: &str) -> Result<(), Vec<crate::math::infix::InfixError>> {
        crate::math::set_math_child_infix(&self.math(), text)
    }
}

/// The `<eventAssignment>` element of the SBML core specification.
#[derive(Clone, Debug, PartialEq, Eq, XmlWrapper, SBase)]
#[sbml_object(name = "eventAssignment", namespace = NS_SBML_CORE)]
pub struct EventAssignment(XmlElement);

impl EventAssignment {
    /// Creates a new `<eventAssignment>` element with the given `variable`.
    pub fn new(document: Document, variable: &SId) -> Self {
        let obj = EventAssignment::new_empty(document);
        obj.variable().set(variable);
        obj
    }

    /// The `variable` attribute of this `<eventAssignment>` element.
    pub fn variable(&self) -> RequiredSbmlProperty<'_, SId> {
        self.required_sbml_property("variable")
    }

    /// The `math` child of this `<eventAssignment>` element.
    pub fn math(&self) -> OptionalChild<'_, Math> {
        self.optional_math_child("math")
    }

    /// The MathML formula of this object as a typed node, or `None` when it has no `math` child.
    ///
    /// [`math`](Self::math) gives the raw element instead; attaching a new formula to a site is
    /// `self.math().set(Math::new(document, node))`.
    pub fn math_node(&self) -> Option<MathNode> {
        self.math().get().map(|it| it.node())
    }

    /// Replace the `math` child of this element with a new formula holding `expression`.
    ///
    /// The formula is built in this element's document, so the MathML namespace declaration
    /// lands on the new `<math>` element; a `math` child already present is replaced in
    /// place, and one that is absent is appended.
    pub fn set_math(&self, expression: MathNode) {
        crate::math::set_math_child(&self.math(), expression);
    }

    /// Replace the `math` child of this element with the formula `text` denotes, in the
    /// libSBML Level 3 infix syntax.
    ///
    /// On a parse error the element keeps the formula it had.
    ///
    /// # Errors
    ///
    /// Returns every error the parse found when `text` is not a formula of the subset.
    pub fn set_math_infix(&self, text: &str) -> Result<(), Vec<crate::math::infix::InfixError>> {
        crate::math::set_math_child_infix(&self.math(), text)
    }
}
