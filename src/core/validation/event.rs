use crate::cancellation::CancellationCheck;
use crate::core::validation::sbase::validate_sbase;
use crate::core::validation::{reference_rules, validate_list_of_objects, SbmlValidable};
use crate::core::{Delay, Event, EventAssignment, MetaId, Model, Priority, SId, Trigger};
use crate::xml::{OptionalXmlChild, XmlList, XmlProperty, XmlWrapper};
use crate::SbmlIssue;
use crate::SbmlResult;
use std::collections::HashSet;

impl SbmlValidable for Event {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        apply_rule_21203(self, issues);

        if let Some(trigger) = self.trigger().get() {
            trigger.validate(issues, identifiers, meta_ids, check)?;
        }
        if let Some(priority) = self.priority().get() {
            priority.validate(issues, identifiers, meta_ids, check)?;
        }
        if let Some(delay) = self.delay().get() {
            delay.validate(issues, identifiers, meta_ids, check)?;
        }
        if let Some(list_of_event_assignments) = self.event_assignments().get() {
            validate_list_of_objects(
                &list_of_event_assignments,
                issues,
                identifiers,
                meta_ids,
                check,
            )?;
            Event::apply_rule_10305(&list_of_event_assignments, issues);
            Event::apply_rule_10306(&list_of_event_assignments, issues);
        }
        Ok(())
    }
}

/// ### Rule 21203
/// The event assignments of an [Event](crate::core::Event). The Level 3 Version 1 text states the
/// container as optional but not empty: a `listOfEventAssignments` that is present must carry at
/// least one child, and the report sits on the event element, as the suite's document states it.
/// The Level 2 texts state the stronger rule - an event must have at least one event assignment -
/// so at Level 2 a missing container reports as well. The Level 3 Version 2 text withdrew the
/// rule, and a Level 2 Version 1 document states none of it.
///
/// A container is *empty* when the element carries no child element at all: children the content
/// model does not permit are the type check's report, and reading them as filling the container
/// would report the empty container a second time (task brief 3.5).
fn apply_rule_21203(event: &Event, issues: &mut Vec<SbmlIssue>) {
    let level_2 = matches!(
        crate::constants::version::document_level_version(event.xml_element()),
        Some(crate::constants::version::LevelVersion::L2V2)
            | Some(crate::constants::version::LevelVersion::L2V3)
            | Some(crate::constants::version::LevelVersion::L2V4)
            | Some(crate::constants::version::LevelVersion::L2V5)
    );
    let l3v1 = crate::constants::version::document_level_version(event.xml_element())
        == Some(crate::constants::version::LevelVersion::L3V1);
    if !level_2 && !l3v1 {
        return;
    }
    let empty = match event.event_assignments().get() {
        // At Level 2 the container is required, so its absence is the violation too.
        None => level_2,
        Some(list) => list.xml_element().child_elements().is_empty(),
    };
    if empty {
        let message = "The event carries no event assignment: an event must have at least one \
             <eventAssignment>, and the container is optional but must not be empty when \
             present."
            .to_string();
        issues.push(SbmlIssue::new("21203", event.xml_element(), message));
    }
}

impl Event {
    /// ### Rule 10305
    /// In every [Event] object, the value of the attribute *variable* within each [EventAssignment]
    /// subobject must be unique across the set of all such [EventAssignment] subobjects within
    /// that particular [Event] object. In other words, a single [Event] cannot make more than one
    /// assignment to the same model component.
    pub(crate) fn apply_rule_10305(
        list_of_event_assignments: &XmlList<EventAssignment>,
        issues: &mut Vec<SbmlIssue>,
    ) {
        let mut variables: HashSet<SId> = HashSet::new();

        for event_assignment in list_of_event_assignments.iter() {
            // A missing or unparsable `variable` is reported by the type check of the element.
            let Some(variable) = XmlProperty::get_checked(&event_assignment.variable())
                .ok()
                .flatten()
            else {
                continue;
            };
            if variables.contains(&variable) {
                let message = format!(
                    "The variable ('{variable}') of <eventAssignment> is \
                already present in the <listOfEventAssignments>."
                );
                issues.push(SbmlIssue::new("10305", &event_assignment, message));
            } else {
                variables.insert(variable);
            }
        }
    }

    /// ### Rule 10306
    /// An identifier used as the value of the attribute variable of an [EventAssignment] object
    /// cannot also appear as the value of the variable attribute in an
    /// [AssignmentRule](crate::core::rule::AssignmentRule) object. In other words, a given model
    /// component cannot be the subject of both an assignment rule and an assignment by an event.
    pub(crate) fn apply_rule_10306(
        list_of_event_assignments: &XmlList<EventAssignment>,
        issues: &mut Vec<SbmlIssue>,
    ) {
        // The walk reaches an event assignment list only inside a model, so the lookup cannot
        // fail.
        let model = Model::for_child_element(list_of_event_assignments.xml_element()).unwrap();
        let assignment_rule_variables = model.assignment_rule_variables();

        for event_assignment in list_of_event_assignments.iter() {
            let Some(value) = XmlProperty::get_checked(&event_assignment.variable())
                .ok()
                .flatten()
            else {
                continue;
            };
            if assignment_rule_variables.contains(&value) {
                let message = format!(
                    "The variable ('{value}') of <eventAssignment> found \
                as a variable of <assignmentRule>."
                );
                issues.push(SbmlIssue::new("10306", &event_assignment, message));
            }
        }
    }
}

impl SbmlValidable for Trigger {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        if let Some(math) = self.math().get() {
            math.validate(issues, check)?;
        }
        Ok(())
    }
}

impl SbmlValidable for Priority {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        if let Some(math) = self.math().get() {
            math.validate(issues, check)?;
        }
        Ok(())
    }
}

impl SbmlValidable for Delay {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        if let Some(math) = self.math().get() {
            math.validate(issues, check)?;
        }
        Ok(())
    }
}

impl SbmlValidable for EventAssignment {
    fn validate_object(
        &self,
        issues: &mut Vec<SbmlIssue>,
        identifiers: &mut HashSet<SId>,
        meta_ids: &mut HashSet<MetaId>,
        check: &mut CancellationCheck,
    ) -> SbmlResult<()> {
        check.tick()?;
        validate_sbase(self, issues, identifiers, meta_ids);
        // Rules 21211 and 21212: the variable must name a variable-target object of the model,
        // and that object must not be constant.
        crate::validation::with_model_index_of(self.xml_element(), |index| {
            reference_rules::apply_rule_21211_and_21212(self, index, issues);
        });
        if let Some(math) = self.math().get() {
            math.validate(issues, check)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::rules_of;

    const MATH: &str = "http://www.w3.org/1998/Math/MathML";

    /// A Level 3 document of the given version whose `<model>` carries `body`.
    fn document(version: &str, body: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sbml xmlns="http://www.sbml.org/sbml/level3/version1/core" level="3" version="{version}">
  <model>{body}</model>
</sbml>"#
        )
    }

    /// An event with the trigger the Level 3 walk requires and `assignments` where its event
    /// assignment list goes.
    fn event(assignments: &str) -> String {
        format!(
            r#"<listOfCompartments><compartment id="c" constant="false"/></listOfCompartments>
    <listOfEvents>
      <event id="e" useValuesFromTriggerTime="true">
        <trigger persistent="true" initialValue="true"><math xmlns="{MATH}"><cn>1</cn></math></trigger>
        {assignments}
      </event>
    </listOfEvents>"#
        )
    }

    /// Rule 21203: an empty `listOfEventAssignments` of the event is the fault at Level 3
    /// Version 1; a filled list or no list at all is not, and the Version 2 text withdrew the
    /// rule (an empty list is then not a fault).
    #[test]
    fn an_event_has_event_assignments_when_its_list_is_present() {
        let breaking = document(
            "1",
            &event("<listOfEventAssignments></listOfEventAssignments>"),
        );
        let rules = rules_of(&breaking);
        assert!(
            rules.contains("21203"),
            "the document breaks 21203: {rules:?}"
        );

        let fine = document(
            "1",
            &event(
                r#"<listOfEventAssignments>
          <eventAssignment variable="c"><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></eventAssignment>
        </listOfEventAssignments>"#,
            ),
        );
        let rules = rules_of(&fine);
        assert!(!rules.contains("21203"), "the list is filled: {rules:?}");

        let no_list = document("1", &event(""));
        let rules = rules_of(&no_list);
        assert!(
            !rules.contains("21203"),
            "no list is not the fault at Level 3: {rules:?}"
        );

        let version_2 = document(
            "2",
            &event("<listOfEventAssignments></listOfEventAssignments>"),
        );
        let rules = rules_of(&version_2);
        assert!(
            !rules.contains("21203"),
            "Version 2 withdrew the rule: {rules:?}"
        );
    }
}
