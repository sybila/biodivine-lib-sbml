//! The dependency graphs of a model, and the four rules that read them.
//!
//! Four rules are statements about the whole model at once, so this module builds one graph per
//! model per validation call and reports from it (task brief 3.3: the graphs are internal to the
//! call and are never cached on the document). [`check_dependency_graphs`] is the one entry point;
//! [`Sbml::validate_profile`](crate::Sbml::validate_profile) runs it as the `dependency-graphs`
//! phase, so a profile that excludes all four rules does not run the analyses either.
//!
//! # 20906 — circular dependencies among the assigning constructs
//!
//! The nodes are the identifiers the three assigning constructs assign: the `symbol` of an
//! `InitialAssignment`, the `variable` of an `AssignmentRule`, and the `id` of a `Reaction`
//! that carries a `KineticLaw` (the rule text: the kinetic law's identifier is the enclosing
//! reaction's). An edge runs from a construct to every identifier its formula references, where a
//! kinetic law's local parameters shadow the global identifiers (the suite's
//! `20906-pass-00-22`: a reaction `J1` whose kinetic law names `J1` is not a cycle when a local
//! parameter `J1` shadows it). A construct that assigns one identifier twice contributes the union
//! of its two formulas' references; an identifier that no construct assigns has no node, and a
//! reference to it ends the chain (task brief 3.4). A function definition's body is a separate
//! element, not part of the calling formula's tree, so a cycle that runs through a function body
//! draws no report (no suite document reaches the case; the text's "formula" is the formula of the
//! construct, and this reading reports less).
//!
//! **The implicit compartment reference.** A species reference inside an assigning formula denotes
//! a concentration when the species does not carry `hasOnlySubstanceUnits="true"`, and a
//! concentration is an amount divided by the compartment's size, so the formula implicitly depends
//! on the compartment as well. The reference implementation draws this edge (the suite's ten
//! compartment documents - `20906-fail-01-41/42/63/64` and their L3V1 twins - exist only because of
//! it, and `20906-pass-00-14/15/20/21`, the same documents with `hasOnlySubstanceUnits="true"`, do
//! not), and this check draws it too, under three conditions the suite and the oracle pin
//! (`/sandbox/notes/evidence/w6-calibration.md`):
//!
//! * the species' `hasOnlySubstanceUnits` is written `false` or absent (the default);
//! * the formula is an `AssignmentRule`'s or an `InitialAssignment`'s - the reference
//!   implementation does not draw the edge inside a kinetic law (oracle experiment `n1`:
//!   `assignmentRule C = R` with the kinetic law of `R` referencing a species of `C` is not a
//!   cycle, while `n16`, where the kinetic law names `C` directly, is);
//! * the species' compartment carries a written `spatialDimensions` attribute - the reference
//!   implementation draws no implicit edge for a compartment defined by `size` alone (oracle
//!   experiments `n7` vs `n9`). The rule text never states the implicit-reference mechanism at
//!   all; it is the reference implementation's reading, which the suite adopts, and the
//!   `spatialDimensions` gate is a detail of that reading the suite's documents do not reach
//!   (every one of their compartments carries `spatialDimensions="3"`).
//!
//! The edge matters only when the compartment is itself an assigned symbol: a compartment that no
//! construct assigns ends the chain.
//!
//! # The counting of cycles, and why it is per pair
//!
//! The suite decides the counting, and it decides it per unordered pair: the 3-cycle documents
//! (`20906-fail-03-39/40/73/74`) each expect **three** reports - the reference implementation
//! names every pair of the cycle ("the reaction `r` creates a cycle with the initialAssignment
//! `z`", "the reaction `r` creates a cycle with the assignmentRule `y`", "the assignmentRule `y`
//! creates a cycle with the initialAssignment `z`") - while every 2-cycle and every self-reference
//! document expects exactly one. This check therefore reports **one report per unordered pair of
//! distinct nodes that lie on a common cycle, plus one per node that lies on a cycle through
//! itself**: in a strongly connected component every pair of distinct nodes lies on a common
//! cycle, so the reports are the component's pairs, plus one per self-edge. No suite document
//! reaches a component of four or more nodes or two cycles sharing a node; the per-component
//! reading is the extension the 3-cycle data supports, and it is the reading the comp package's
//! cycle rule (comp-20617) already uses. The order of the reports is deterministic: the pairs are
//! sorted by their two identifiers, a self-report by its one.
//!
//! The pair count grows with the square of a component's size, so a document whose identifiers
//! form one long cycle would draw millions of reports. A component of more than
//! [`MAX_PAIRED_COMPONENT`] nodes is therefore reported by its consecutive members only (sorted by
//! identifier, each with the next): every one of those pairs lies on a common cycle, so each report
//! is still true, every member is named, and the count stays linear. The suite's cycles are far
//! below the bound.
//!
//! # 20912 — circular dependencies in calculating a rate (Level 3 Version 2 only)
//!
//! The rate graph has one node per rate-controlled identifier: the `variable` of a `RateRule`,
//! and the species of every reactant or product reference of a reaction that carries a
//! `KineticLaw`. A rate construct's outgoing edges are the `rateOf` targets reachable from its
//! formula through value definitions - a `ci` naming an identifier that an `AssignmentRule` or
//! an `InitialAssignment` assigns continues the chain into that formula (the visiting set keeps
//! a value cycle from looping), and a `rateOf(Y)` whose `Y` the graph controls adds the node of
//! `Y`. The rule is broken when the rate graph has a cycle: the reference implementation reports
//! **one report per non-trivial strongly connected component** (pinned by `20912-fail-01-02`, one
//! 2-cycle with one report, and `20912-fail-02-09/10`, two components with two reports; the
//! calibration is in the evidence file). The rule exists in Level 3 Version 2 alone - the
//! `rateOf` symbol is a Version 2 addition - and the check gates on it.
//!
//! # 20303 — recursive function definitions
//!
//! The call graph has one node per `FunctionDefinition`; an edge runs from a definition to every
//! function whose identifier a `ci` of its lambda names, where a `ci` inside a `bvar` declares an
//! argument rather than naming one, and a `ci` naming one of the definition's own arguments names
//! the argument, not a function (oracle experiment `m2`: a definition `x` with argument `x` and a
//! body `ci x` is not recursive, in either Level 3 version). A definition that calls itself is
//! recursive at every level; the Level 3 Version 2 text - "SBML functions are not permitted to be
//! recursive or mutually recursive" - adds the cycles of the call graph, and only those are gated
//! to Version 2: the Version 1 text prohibits self-recursion alone, and although the reference
//! implementation reports mutual recursion in Version 1 too (oracle experiment `m1v1`), the text
//! decides and no suite document reaches the case. The counting is the pair counting of 20906:
//! one report per unordered pair of distinct definitions in a call-graph cycle, plus one per
//! definition that calls itself (oracle: `f` calls `g`, `g` calls `f` draws one report; the
//! 3-cycle draws three; a self-call draws one).
//!
//! # 10601 — the overdetermined model
//!
//! The method is the one the Level 3 Version 2 core specification's appendix
//! `apdx-overdetermined.tex` states, and its definitions are quoted at [`check_10601`]:
//!
//! *Equation vertices* - "Every Species object having boundaryCondition=false, constant=false,
//! and which is referenced as a reactant or product in one or more Reaction objects containing
//! KineticLaw objects"; "Every AssignmentRule object"; "Every RateRule object"; "Every AlgebraicRule
//! object"; "Every KineticLaw object".
//!
//! *Variable vertices* - "Every Species object having constant=false"; "Every Compartment object
//! having constant=false"; "Every global Parameter having constant=false"; "Every SpeciesReference
//! object having constant=false"; "Every Reaction object". The appendix's example excludes the
//! local parameters of a kinetic law on purpose: they "are local to a particular reaction and
//! cannot be affected by rules".
//!
//! *Edges* - from each variable vertex of step (a) to that species' equation vertex; from each
//! assignment-rule and rate-rule equation vertex to the variable vertex its `variable` attribute
//! names; from each kinetic-law equation vertex to its enclosing reaction's variable vertex; and
//! from the variable vertex each `ci` of an algebraic rule names to that algebraic rule's equation
//! vertex.
//!
//! "If the maximal matching of the bipartite graph leaves any equation vertex unconnected, then
//! the model is considered overdetermined." The matching is the **maximum** matching (the appendix
//! cites Hopcroft-Karp, and the sentence is only well defined for a maximum matching:
//! `10601-pass-00-16` passes while a greedy matching in an unlucky order would leave its algebraic
//! rule unmatched). One report per model, however many equations stay unmatched
//! (`10601-fail-01-08/11`).
//!
//! Three readings the suite's documents force on the appendix's prose, each pinned by documents
//! (`/sandbox/notes/evidence/w6-calibration.md`):
//!
//! * a vertex **represents its identifier** - a species, compartment, global parameter or reaction
//!   by its `id`, a species reference by its `id` attribute when one is written - and steps 3(b),
//!   3(c) and 3(e) resolve their identifiers against those keys. Pinned by `10601-pass-00-16` (the
//!   assignment rule `variable="generatedId_0"` matches the species-reference vertex whose `id` is
//!   `generatedId_0`) and by the oracle's `e2`/`g2` (an assignment rule whose variable is only a
//!   species-reference id is not a violation); an unkeyed species-reference vertex represents
//!   nothing (`g3`).
//! * an `AlgebraicRule` **without a `math` element gets no equation vertex** - in Level 3
//!   Version 2 the element is optional (`20907` says so; `10601-pass-00-19/20` pass) - while a
//!   rule with math but no `ci` keeps its vertex and stays unmatched (oracle `e4`).
//! * an `AssignmentRule` or `RateRule` whose `variable` resolves to no vertex gets **no
//!   equation vertex**: the reference implementation reports `20901`/`20902` for it and suppresses
//!   the rest (oracle `i1`/`i3`), and this check follows task brief 3.4/3.5 and stays silent about
//!   that equation.
//!
//! An attribute that is not a boolean at all reads as nothing and excludes the object from the
//! graph (the object's own type check owns the value, task brief 3.4); an attribute that is
//! absent reads as the specification's default, `false`, for `constant`, `boundaryCondition` and
//! `hasOnlySubstanceUnits` alike.
//!
//! # Stack safety
//!
//! Every traversal here is iterative: the strongly connected components (Tarjan), the maximum
//! matching (Kuhn's augmenting paths on an explicit stack), the value-chain walk of 20912 and the
//! formula walks all run on worklists, so a model of a long chain - ten thousand assignment rules
//! in a cycle, a matching graph of thousands of equations - cannot overflow the stack. The
//! long-chain tests pin this end to end.

use std::collections::{HashMap, HashSet};

use crate::cancellation::CancellationCheck;
use crate::constants::version::{document_level_version_or_base, LevelVersion};
use crate::core::{Model, Rule, RuleTypes, SimpleSpeciesReference};
use crate::xml::{OptionalXmlChild, RequiredSbmlProperty, XmlElement, XmlProperty, XmlWrapper};
use crate::{SbmlIssue, SbmlResult};

/// The `definitionURL` value of the `rateOf` csymbol, the one place this module recognises the
/// symbol, read the same way rules 10223 to 10225 read it (`src/core/validation/math.rs`).
const RATE_OF_DEFINITION_URL: &str = "http://www.sbml.org/sbml/symbols/rateOf";

/// ### Applies rules:
/// - **20303** - a function definition must not call itself (every level) nor, in Level 3 Version
///   2, take part in a cycle of calls.
/// - **20906** - the combined set of InitialAssignment, AssignmentRule and KineticLaw objects must
///   have no circular dependencies.
/// - **20912** - the calculation of the rate of change of any model variable must have no circular
///   dependencies (Level 3 Version 2 only).
/// - **10601** - the system of equations created from the model must not be overdetermined.
///
/// The reports of one model come out in this order, and each rule's reports are internally sorted
/// (the orderings are stated at the rules above), so the phase's output is deterministic.
pub(crate) fn check_dependency_graphs(
    model: &Model,
    issues: &mut Vec<SbmlIssue>,
    check: &mut CancellationCheck,
) -> SbmlResult<()> {
    check.tick()?;
    let element = model.xml_element();
    let level_version = document_level_version_or_base(element);
    let facts = Facts::collect(model, level_version);
    check_20303(&facts, level_version, issues);
    check_20906(&facts, element, issues);
    if level_version == LevelVersion::L3V2 {
        check_20912(&facts, element, issues);
    }
    check_10601(&facts, element, issues);
    Ok(())
}

/// The written value of a boolean attribute: the written value, the specification's default
/// `false` where the attribute is absent, and nothing where the value is not a boolean at all -
/// the object's own type check owns that, and the graph excludes the object (task brief 3.4). The
/// shape is `uniqueness.rs`'s `written_bool`.
fn written_bool(property: &RequiredSbmlProperty<bool>) -> Option<bool> {
    match property.get_checked() {
        Ok(Some(value)) => Some(value),
        Ok(None) => Some(false),
        Err(_) => None,
    }
}

/// The identifiers a formula references: the text of every `ci` element, in document order,
/// duplicates included.
fn ci_names(math: &XmlElement) -> Vec<String> {
    math.recursive_child_elements()
        .into_iter()
        .filter(|child| child.tag_name() == "ci")
        .map(|ci| ci.interpreted_text())
        .collect()
}

/// The identifiers a function body names: the `ci` texts of every `ci` that is not a `bvar`
/// declaration. A `bvar` names an argument, so its `ci` declares rather than references (oracle
/// experiment `m2`).
fn body_ci_names(math: &XmlElement) -> Vec<String> {
    math.recursive_child_elements()
        .into_iter()
        .filter(|child| child.tag_name() == "ci")
        .filter(|ci| !has_bvar_ancestor(ci, math))
        .map(|ci| ci.interpreted_text())
        .collect()
}

/// Whether `ci` sits inside a `bvar` within `math`. Element equality is pointer identity, so the
/// walk ends at the formula itself.
fn has_bvar_ancestor(ci: &XmlElement, math: &XmlElement) -> bool {
    let mut current = ci.parent();
    while let Some(element) = current {
        if element.tag_name() == "bvar" {
            return true;
        }
        if element == *math {
            return false;
        }
        current = element.parent();
    }
    false
}

/// The `ci` target of every well-formed `rateOf` call in the formula: an `apply` whose first child
/// is the csymbol of [`RATE_OF_DEFINITION_URL`] and whose second child is a `ci` - the shape rules
/// 10223 to 10225 accept, read the same way (an `apply` of another shape is 10223's to report).
fn rate_of_targets(math: &XmlElement) -> Vec<String> {
    math.recursive_child_elements_filtered(|child| {
        child.tag_name() == "apply" && {
            let children = child.child_elements();
            children.len() >= 2
                && children[0].tag_name() == "csymbol"
                && children[0]
                    .get_attribute("definitionURL")
                    .is_some_and(|url| url == RATE_OF_DEFINITION_URL)
                && children[1].tag_name() == "ci"
        }
    })
    .into_iter()
    .filter_map(|apply| apply.child_elements().into_iter().nth(1))
    .map(|ci| ci.interpreted_text())
    .collect()
}

/// The strongly connected components of a directed graph, as one component id per node: the
/// iterative Tarjan of the comp package's cycle rule, so a long chain cannot overflow the stack.
fn strongly_connected_components(node_count: usize, edges: &[Vec<usize>]) -> Vec<usize> {
    let mut index = vec![usize::MAX; node_count];
    let mut lowlink = vec![0usize; node_count];
    let mut on_stack = vec![false; node_count];
    let mut stack: Vec<usize> = Vec::new();
    let mut component = vec![usize::MAX; node_count];
    let mut next_index = 0usize;
    let mut component_count = 0usize;
    // One frame per open node: the node, and the position of its next edge to follow.
    let mut frames: Vec<(usize, usize)> = Vec::new();
    for start in 0..node_count {
        if index[start] != usize::MAX {
            continue;
        }
        index[start] = next_index;
        lowlink[start] = next_index;
        next_index += 1;
        stack.push(start);
        on_stack[start] = true;
        frames.push((start, 0));
        while !frames.is_empty() {
            let finished = {
                let Some((node, edge)) = frames.last_mut() else {
                    break;
                };
                if *edge < edges[*node].len() {
                    let next = edges[*node][*edge];
                    *edge += 1;
                    if index[next] == usize::MAX {
                        index[next] = next_index;
                        lowlink[next] = next_index;
                        next_index += 1;
                        stack.push(next);
                        on_stack[next] = true;
                        frames.push((next, 0));
                    } else if on_stack[next] {
                        lowlink[*node] = lowlink[*node].min(index[next]);
                    }
                    false
                } else {
                    true
                }
            };
            if finished {
                let (node, _) = frames.pop().expect("the frame was just read");
                if lowlink[node] == index[node] {
                    loop {
                        let member = stack.pop().expect("the component is not empty");
                        on_stack[member] = false;
                        component[member] = component_count;
                        if member == node {
                            break;
                        }
                    }
                    component_count += 1;
                }
                if let Some((parent, _)) = frames.last() {
                    let low = lowlink[node];
                    lowlink[*parent] = lowlink[*parent].min(low);
                }
            }
        }
    }
    component
}

/// The adjacency list of a node set from an edge set, with duplicates collapsed and every list
/// sorted, so the traversals below see the same order on every run.
fn adjacency_of(node_count: usize, edges: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut sets = vec![HashSet::new(); node_count];
    for &(from, to) in edges {
        sets[from].insert(to);
    }
    sets.into_iter()
        .map(|set| {
            let mut list: Vec<usize> = set.into_iter().collect();
            list.sort_unstable();
            list
        })
        .collect()
}

/// The largest strongly connected component whose every pair is reported; a larger one is reported
/// by its consecutive members (the module documentation states why).
const MAX_PAIRED_COMPONENT: usize = 32;

/// One report per unordered pair of distinct nodes of a cyclic component, plus one per node with a
/// self-edge - the counting the suite's 3-cycle documents pin for 20906 and the oracle pins for
/// 20303 (the module documentation states why). The reports come out sorted by their labels, so
/// the report order is deterministic.
///
/// A component of more than [`MAX_PAIRED_COMPONENT`] nodes is reported by its consecutive members
/// only, so the number of reports stays linear in the size of the graph.
fn cyclic_pair_reports(names: &[String], adjacency: &[Vec<usize>]) -> Vec<(String, String)> {
    let components = strongly_connected_components(names.len(), adjacency);
    let self_loops: HashSet<usize> = adjacency
        .iter()
        .enumerate()
        .filter(|&(node, targets)| targets.contains(&node))
        .map(|(node, _)| node)
        .collect();
    let mut members: HashMap<usize, Vec<usize>> = HashMap::new();
    for (node, &component) in components.iter().enumerate() {
        members.entry(component).or_default().push(node);
    }
    let mut reports: Vec<(String, String)> = Vec::new();
    for group in members.values() {
        if group.len() > MAX_PAIRED_COMPONENT {
            // Every pair of the component lies on a common cycle, so the consecutive pairs of the
            // members sorted by identifier are true reports that name every member.
            let mut sorted: Vec<&String> = group.iter().map(|&node| &names[node]).collect();
            sorted.sort();
            for pair in sorted.windows(2) {
                reports.push((pair[0].clone(), pair[1].clone()));
            }
        } else if group.len() >= 2 {
            // Every pair of distinct nodes of a strongly connected component lies on a common
            // cycle, and so is reported.
            for position in 0..group.len() {
                for &second in &group[position + 1..] {
                    reports.push((names[group[position]].clone(), names[second].clone()));
                }
            }
        }
    }
    for &node in &self_loops {
        reports.push((names[node].clone(), names[node].clone()));
    }
    reports.sort();
    reports.dedup();
    reports
}

/// Which equations of a bipartite graph the **maximum** matching leaves unmatched: Kuhn's
/// algorithm with the augmenting-path search on an explicit stack, so a graph of thousands of
/// equations cannot overflow the stack. Returns one flag per equation.
fn unmatched_equations(equations: usize, variables: usize, adjacency: &[Vec<usize>]) -> Vec<bool> {
    let mut match_of_variable = vec![usize::MAX; variables];
    // The variables the current search visited, stamped with the search's number, so one buffer
    // serves every search without being cleared.
    let mut visited_in = vec![usize::MAX; variables];
    for start in 0..equations {
        // One frame per open equation: the equation, and the position of its next edge. `entered`
        // records, per frame, the variable the search descended through, for the flip.
        let mut frames: Vec<(usize, usize)> = vec![(start, 0)];
        let mut entered: Vec<Option<usize>> = vec![None];
        while !frames.is_empty() {
            let position = frames.len() - 1;
            let (equation, edge) = frames[position];
            if edge >= adjacency[equation].len() {
                frames.pop();
                entered.pop();
                continue;
            }
            frames[position].1 = edge + 1;
            let variable = adjacency[equation][edge];
            if visited_in[variable] == start {
                continue;
            }
            visited_in[variable] = start;
            if match_of_variable[variable] == usize::MAX {
                // An augmenting path ends here: the top equation takes the free variable, and
                // every equation below takes the variable it entered through.
                match_of_variable[variable] = equation;
                for depth in 1..frames.len() {
                    let through = entered[depth].expect("a frame below the root entered somewhere");
                    let parent = frames[depth - 1].0;
                    match_of_variable[through] = parent;
                }
                break;
            }
            frames.push((match_of_variable[variable], 0));
            entered.push(Some(variable));
        }
    }
    let mut matched = vec![false; equations];
    for &equation in match_of_variable
        .iter()
        .filter(|&&equation| equation != usize::MAX)
    {
        matched[equation] = true;
    }
    matched
}

/// One fact per object class the four graphs read, collected once per validation call in
/// document order. An identifier that carries objects of more than one class keeps the first
/// object, as the model index does; a malformed attribute reads as nothing and excludes the object
/// from the graphs (task brief 3.4).
struct Facts {
    species: Vec<SpeciesFact>,
    species_by_id: HashMap<String, usize>,
    compartments: Vec<CompartmentFact>,
    compartment_by_id: HashMap<String, usize>,
    parameters: Vec<ParameterFact>,
    parameter_by_id: HashMap<String, usize>,
    reactions: Vec<ReactionFact>,
    initial_assignments: Vec<(String, Option<XmlElement>)>,
    assignment_rules: Vec<(String, Option<XmlElement>)>,
    rate_rules: Vec<(String, Option<XmlElement>)>,
    algebraic_rules: Vec<Option<XmlElement>>,
    function_definitions: Vec<FunctionFact>,
}

struct SpeciesFact {
    id: Option<String>,
    compartment: Option<String>,
    /// The species' value in a formula is a concentration: `hasOnlySubstanceUnits` written `false`
    /// or absent.
    concentration: bool,
    constant: Option<bool>,
    boundary_condition: Option<bool>,
}

struct CompartmentFact {
    id: Option<String>,
    constant: Option<bool>,
    /// The written `spatialDimensions` attribute, readable as a number: the gate of the implicit
    /// compartment reference of 20906 (the module documentation states why).
    spatial_dimensions: bool,
}

struct ParameterFact {
    id: Option<String>,
    constant: Option<bool>,
}

struct ReactionFact {
    id: Option<String>,
    /// The kinetic law's formula and its local parameters, when the reaction carries one.
    kinetic_law: Option<(Option<XmlElement>, Vec<String>)>,
    /// The reactant and product references: the species they name, the `constant` they carry, and
    /// the `id` attribute when one is written.
    references: Vec<ReferenceFact>,
}

struct ReferenceFact {
    species: Option<String>,
    constant: Option<bool>,
    identifier: Option<String>,
}

struct FunctionFact {
    id: Option<String>,
    math: Option<XmlElement>,
    /// The element itself, for the issue's position.
    element: XmlElement,
}

impl Facts {
    fn collect(model: &Model, level_version: LevelVersion) -> Facts {
        let level_2 = level_version.level() == 2;
        let mut facts = Facts {
            species: Vec::new(),
            species_by_id: HashMap::new(),
            compartments: Vec::new(),
            compartment_by_id: HashMap::new(),
            parameters: Vec::new(),
            parameter_by_id: HashMap::new(),
            reactions: Vec::new(),
            initial_assignments: Vec::new(),
            assignment_rules: Vec::new(),
            rate_rules: Vec::new(),
            algebraic_rules: Vec::new(),
            function_definitions: Vec::new(),
        };
        if let Some(list) = model.compartments().get() {
            for compartment in list.as_vec() {
                // Level 2 states a default for both attributes the graph reads (the component
                // section of the Level 2 specification: `constant` defaults to `true` and
                // `spatialDimensions` to 3), and an unwritten attribute reads as its default;
                // Level 3 keeps the written-only reading the corpus pins (an absent attribute
                // reads `false` and no written dimensions, as `written_bool` states).
                let constant = match compartment.constant().get_checked() {
                    Ok(Some(value)) => Some(value),
                    Ok(None) if level_2 => Some(true),
                    Ok(None) => Some(false),
                    Err(_) => None,
                };
                let spatial_dimensions = match compartment.spatial_dimensions().get_checked() {
                    Ok(Some(_)) => true,
                    Ok(None) if level_2 => true,
                    _ => false,
                };
                let fact = CompartmentFact {
                    id: XmlProperty::get_checked(&compartment.id())
                        .ok()
                        .flatten()
                        .map(String::from),
                    constant,
                    spatial_dimensions,
                };
                if let Some(id) = &fact.id {
                    facts
                        .compartment_by_id
                        .entry(id.clone())
                        .or_insert(facts.compartments.len());
                }
                facts.compartments.push(fact);
            }
        }
        if let Some(list) = model.species().get() {
            for species in list.as_vec() {
                let fact = SpeciesFact {
                    id: XmlProperty::get_checked(&species.id())
                        .ok()
                        .flatten()
                        .map(String::from),
                    compartment: XmlProperty::get_checked(&species.compartment())
                        .ok()
                        .flatten()
                        .map(String::from),
                    concentration: written_bool(&species.has_only_substance_units())
                        .is_some_and(|has_only| !has_only),
                    constant: written_bool(&species.constant()),
                    boundary_condition: written_bool(&species.boundary_condition()),
                };
                if let Some(id) = &fact.id {
                    facts
                        .species_by_id
                        .entry(id.clone())
                        .or_insert(facts.species.len());
                }
                facts.species.push(fact);
            }
        }
        if let Some(list) = model.parameters().get() {
            for parameter in list.as_vec() {
                // The Level 2 default of an unwritten `constant` (true - the component section);
                // Level 3 reads the written attribute only, as `written_bool` states.
                let constant = match parameter.constant().get_checked() {
                    Ok(Some(value)) => Some(value),
                    Ok(None) if level_2 => Some(true),
                    Ok(None) => Some(false),
                    Err(_) => None,
                };
                let fact = ParameterFact {
                    id: XmlProperty::get_checked(&parameter.id())
                        .ok()
                        .flatten()
                        .map(String::from),
                    constant,
                };
                if let Some(id) = &fact.id {
                    facts
                        .parameter_by_id
                        .entry(id.clone())
                        .or_insert(facts.parameters.len());
                }
                facts.parameters.push(fact);
            }
        }
        if let Some(list) = model.initial_assignments().get() {
            for assignment in list.as_vec() {
                if let Some(symbol) = XmlProperty::get_checked(&assignment.symbol())
                    .ok()
                    .flatten()
                    .map(String::from)
                {
                    let math = assignment
                        .math()
                        .get()
                        .map(|math| math.xml_element().clone());
                    facts.initial_assignments.push((symbol, math));
                }
            }
        }
        if let Some(list) = model.rules().get() {
            for rule in list.as_vec() {
                match rule.cast() {
                    RuleTypes::Assignment(rule) => {
                        if let Some(variable) = XmlProperty::get_checked(&rule.variable())
                            .ok()
                            .flatten()
                            .map(String::from)
                        {
                            let math = rule.math().get().map(|math| math.xml_element().clone());
                            facts.assignment_rules.push((variable, math));
                        }
                    }
                    RuleTypes::Rate(rule) => {
                        if let Some(variable) = XmlProperty::get_checked(&rule.variable())
                            .ok()
                            .flatten()
                            .map(String::from)
                        {
                            let math = rule.math().get().map(|math| math.xml_element().clone());
                            facts.rate_rules.push((variable, math));
                        }
                    }
                    RuleTypes::Algebraic(rule) => {
                        let math = rule.math().get().map(|math| math.xml_element().clone());
                        facts.algebraic_rules.push(math);
                    }
                    RuleTypes::Other(_) => {}
                }
            }
        }
        if let Some(list) = model.reactions().get() {
            for reaction in list.as_vec() {
                let kinetic_law = reaction.kinetic_law().get().map(|kinetic_law| {
                    let math = kinetic_law
                        .math()
                        .get()
                        .map(|math| math.xml_element().clone());
                    let locals = kinetic_law
                        .local_parameter_identifiers()
                        .into_iter()
                        .map(String::from)
                        .collect();
                    (math, locals)
                });
                let mut references = Vec::new();
                for reference in [reaction.reactants().get(), reaction.products().get()]
                    .into_iter()
                    .flatten()
                    .flat_map(|list| list.as_vec())
                {
                    references.push(ReferenceFact {
                        species: XmlProperty::get_checked(&reference.species())
                            .ok()
                            .flatten()
                            .map(String::from),
                        constant: written_bool(&reference.constant()),
                        identifier: reference
                            .xml_element()
                            .get_attribute("id")
                            .filter(|id| !id.is_empty()),
                    });
                }
                facts.reactions.push(ReactionFact {
                    id: XmlProperty::get_checked(&reaction.id())
                        .ok()
                        .flatten()
                        .map(String::from),
                    kinetic_law,
                    references,
                });
            }
        }
        if let Some(list) = model.function_definitions().get() {
            for definition in list.as_vec() {
                facts.function_definitions.push(FunctionFact {
                    id: XmlProperty::get_checked(&definition.id())
                        .ok()
                        .flatten()
                        .map(String::from),
                    math: definition
                        .math()
                        .get()
                        .map(|math| math.xml_element().clone()),
                    element: definition.xml_element().clone(),
                });
            }
        }
        facts
    }
}

/// 20906: the cycles of the combined InitialAssignment, AssignmentRule and KineticLaw graph.
fn check_20906(facts: &Facts, model: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    // The nodes, in a deterministic order: the initial assignments, then the assignment rules,
    // then the reactions with a kinetic law.
    let mut nodes: Vec<String> = Vec::new();
    let mut positions: HashMap<String, usize> = HashMap::new();
    let mut add_node = |id: &str| {
        if !positions.contains_key(id) {
            positions.insert(id.to_string(), nodes.len());
            nodes.push(id.to_string());
        }
    };
    for (symbol, _) in &facts.initial_assignments {
        add_node(symbol);
    }
    for (variable, _) in &facts.assignment_rules {
        add_node(variable);
    }
    for reaction in &facts.reactions {
        if reaction.kinetic_law.is_some() {
            if let Some(id) = &reaction.id {
                add_node(id);
            }
        }
    }
    let node_of = |id: &str| -> Option<usize> { positions.get(id).copied() };

    // One edge per (construct, referenced identifier); duplicates collapse.
    let mut edges: Vec<(usize, usize)> = Vec::new();
    // `adjacency_of` collapses duplicate edges, so an edge is pushed without a lookup.
    let mut add_edge = |from: usize, to: usize| edges.push((from, to));
    // The implicit compartment edge of a species reference, under the three conditions the module
    // documentation states.
    let implicit_compartment = |name: &str| -> Option<String> {
        let &index = facts.species_by_id.get(name)?;
        let species = &facts.species[index];
        if !species.concentration {
            return None;
        }
        let compartment = species.compartment.as_ref()?;
        let &compartment_index = facts.compartment_by_id.get(compartment)?;
        if facts.compartments[compartment_index].spatial_dimensions {
            Some(compartment.clone())
        } else {
            None
        }
    };
    for (symbol, math) in &facts.initial_assignments {
        let Some(target) = node_of(symbol) else {
            continue;
        };
        let Some(math) = math else { continue };
        for name in ci_names(math) {
            if let Some(node) = node_of(&name) {
                add_edge(target, node);
            }
            if let Some(compartment) = implicit_compartment(&name) {
                if let Some(node) = node_of(&compartment) {
                    add_edge(target, node);
                }
            }
        }
    }
    for (variable, math) in &facts.assignment_rules {
        let Some(target) = node_of(variable) else {
            continue;
        };
        let Some(math) = math else { continue };
        for name in ci_names(math) {
            if let Some(node) = node_of(&name) {
                add_edge(target, node);
            }
            if let Some(compartment) = implicit_compartment(&name) {
                if let Some(node) = node_of(&compartment) {
                    add_edge(target, node);
                }
            }
        }
    }
    for reaction in &facts.reactions {
        let Some(id) = &reaction.id else { continue };
        let Some(target) = node_of(id) else {
            continue;
        };
        let Some((Some(math), locals)) = reaction.kinetic_law.as_ref() else {
            continue;
        };
        for name in ci_names(math) {
            // A local parameter shadows the global identifiers (20906-pass-00-22).
            if locals.contains(&name) {
                continue;
            }
            if let Some(node) = node_of(&name) {
                add_edge(target, node);
            }
            // No implicit compartment edge inside a kinetic law (oracle experiments n1 and n16).
        }
    }

    let adjacency = adjacency_of(nodes.len(), &edges);
    for (first, second) in cyclic_pair_reports(&nodes, &adjacency) {
        let message = if first == second {
            format!(
                "The formula of '{first}' references '{first}' directly or through a chain of \
                 assignments: the combined set of InitialAssignment, AssignmentRule and KineticLaw \
                 objects has a circular dependency, and the formula of an identifier cannot \
                 reference an identifier whose own definition depends on it. (Rule 20906.)"
            )
        } else {
            format!(
                "The identifiers '{first}' and '{second}' are in a circular dependency of the \
                 combined set of InitialAssignment, AssignmentRule and KineticLaw objects: a chain \
                 of assignments leads from each to the other, and the formula of an identifier \
                 cannot reference an identifier whose own definition depends on it. (Rule 20906.)"
            )
        };
        issues.push(SbmlIssue::new("20906", model, message));
    }
}

/// 20912: the cycles of the rate graph (Level 3 Version 2 only; the caller gates).
fn check_20912(facts: &Facts, model: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    // The rate-controlled identifiers, in a deterministic order: the rate rules, then the species
    // references of the reactions with a kinetic law.
    let mut nodes: Vec<String> = Vec::new();
    let mut positions: HashMap<String, usize> = HashMap::new();
    let mut add_node = |id: &str| {
        if !positions.contains_key(id) {
            positions.insert(id.to_string(), nodes.len());
            nodes.push(id.to_string());
        }
    };
    for (variable, _) in &facts.rate_rules {
        add_node(variable);
    }
    for reaction in &facts.reactions {
        if reaction.kinetic_law.is_none() {
            continue;
        }
        for reference in &reaction.references {
            if let Some(species) = &reference.species {
                add_node(species);
            }
        }
    }
    let node_of = |name: &str| -> Option<usize> { positions.get(name).copied() };

    // The value definitions: the formula that assigns an identifier, first object wins.
    let mut value_definitions: HashMap<String, XmlElement> = HashMap::new();
    for (variable, math) in facts
        .assignment_rules
        .iter()
        .chain(facts.initial_assignments.iter())
    {
        if let Some(math) = math {
            value_definitions
                .entry(variable.clone())
                .or_insert_with(|| math.clone());
        }
    }

    // The rate nodes each rate construct's formula reaches, through the value definitions: the
    // worklist is iterative and the visiting set keeps a cycle of value definitions from looping.
    let reachable = |formula: &XmlElement, locals: &[String]| -> HashSet<usize> {
        let mut reached = HashSet::new();
        let mut work: Vec<XmlElement> = vec![formula.clone()];
        let mut scopes: Vec<Vec<String>> = vec![locals.to_vec()];
        let mut visited: HashSet<String> = locals.iter().cloned().collect();
        while let Some(element) = work.pop() {
            let scope = scopes
                .pop()
                .expect("the worklist and the scopes move together");
            let locals: HashSet<String> = scope.iter().cloned().collect();
            for target in rate_of_targets(&element) {
                if locals.contains(&target) {
                    continue;
                }
                if let Some(node) = node_of(&target) {
                    reached.insert(node);
                }
            }
            for name in ci_names(&element) {
                if locals.contains(&name) || !visited.insert(name.clone()) {
                    continue;
                }
                if let Some(definition) = value_definitions.get(&name) {
                    work.push(definition.clone());
                    scopes.push(Vec::new());
                }
            }
        }
        reached
    };

    // One edge per (rate construct, reachable rate node).
    let mut edges: Vec<(usize, usize)> = Vec::new();
    // `adjacency_of` collapses duplicate edges, so an edge is pushed without a lookup.
    let mut add_edge = |from: usize, to: usize| edges.push((from, to));
    for (variable, math) in &facts.rate_rules {
        let Some(target) = node_of(variable) else {
            continue;
        };
        if let Some(math) = math {
            for reached in reachable(math, &[]) {
                add_edge(target, reached);
            }
        }
    }
    for reaction in &facts.reactions {
        let Some((Some(math), locals)) = reaction.kinetic_law.as_ref() else {
            continue;
        };
        // The formula reaches the same rate nodes from every species reference of the reaction,
        // so it is walked once per reaction, and only when a reference is a node.
        let targets: Vec<usize> = reaction
            .references
            .iter()
            .filter_map(|reference| reference.species.as_deref().and_then(node_of))
            .collect();
        if targets.is_empty() {
            continue;
        }
        let reached = reachable(math, locals);
        for target in targets {
            for &node in &reached {
                add_edge(target, node);
            }
        }
    }

    let adjacency = adjacency_of(nodes.len(), &edges);
    let components = strongly_connected_components(nodes.len(), &adjacency);
    let self_loops: HashSet<usize> = adjacency
        .iter()
        .enumerate()
        .filter(|&(node, targets)| targets.contains(&node))
        .map(|(node, _)| node)
        .collect();
    let mut groups: HashMap<usize, Vec<usize>> = HashMap::new();
    for (node, &component) in components.iter().enumerate() {
        groups.entry(component).or_default().push(node);
    }
    // One report per non-trivial component, sorted by its members (the module documentation
    // states the calibration).
    let mut reports: Vec<Vec<String>> = Vec::new();
    for group in groups.values() {
        let cyclic = group.len() >= 2 || group.iter().any(|node| self_loops.contains(node));
        if !cyclic {
            continue;
        }
        let mut members: Vec<String> = group.iter().map(|&node| nodes[node].clone()).collect();
        members.sort();
        reports.push(members);
    }
    reports.sort();
    for members in reports {
        let message = if let [member] = members.as_slice() {
            format!(
                "The calculation of the rate of change of '{member}' is circular: it depends on \
                 its own rate, directly or through the values it references, and the formulas of \
                 the RateRule and KineticLaw objects may not reference a rateOf of a variable whose \
                 own rate depends on it. (Rule 20912.)"
            )
        } else {
            format!(
                "The calculation of the rate of change of {} is circular: they depend on each \
                 other's rate, directly or through the values they reference, and the formulas of \
                 the RateRule and KineticLaw objects may not reference a rateOf of a variable whose \
                 own rate depends on them. (Rule 20912.)",
                members
                    .iter()
                    .map(|member| format!("'{member}'"))
                    .collect::<Vec<_>>()
                    .join(" and "),
            )
        };
        issues.push(SbmlIssue::new("20912", model, message));
    }
}

/// 20303: the recursive function definitions, and - in Level 3 Version 2 - the mutually recursive
/// ones.
fn check_20303(facts: &Facts, level_version: LevelVersion, issues: &mut Vec<SbmlIssue>) {
    // Mutual recursion: the Level 3 Version 2 text states it (Version 1 does not), and so do the
    // Level 2 texts from Version 2 on (the rule file of `20303` states "not permitted to be
    // recursive or mutually recursive" with a reference chain that starts at Level 2 Version 2;
    // the Version 1 file says only that its lambda restrictions prevent such functions from being
    // expressed, and the suite has no Version 1 document of the shape).
    let mutual = level_version == LevelVersion::L3V2
        || (level_version.level() == 2 && level_version.version() >= 2);
    // The nodes: the function definitions with an identifier, in document order.
    let mut nodes: Vec<usize> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    for (index, definition) in facts.function_definitions.iter().enumerate() {
        if let Some(id) = &definition.id {
            nodes.push(index);
            names.push(id.clone());
        }
    }
    // The first definition of a duplicate identifier is the one a name resolves to.
    let mut positions: HashMap<&str, usize> = HashMap::new();
    for (position, name) in names.iter().enumerate() {
        positions.entry(name.as_str()).or_insert(position);
    }
    let node_of = |name: &str| -> Option<usize> { positions.get(name).copied() };

    // One edge per (definition, function its lambda names).
    let mut edges: Vec<(usize, usize)> = Vec::new();
    // `adjacency_of` collapses duplicate edges, so an edge is pushed without a lookup.
    let mut add_edge = |from: usize, to: usize| edges.push((from, to));
    for (position, &index) in nodes.iter().enumerate() {
        let definition = &facts.function_definitions[index];
        let Some(math) = &definition.math else {
            continue;
        };
        // The argument names: the `ci` of every `bvar`, inside the lambda and (Version 2) in the
        // definition's `listOfVariables`.
        let arguments: HashSet<String> = definition
            .element
            .recursive_child_elements()
            .into_iter()
            .filter(|child| child.tag_name() == "bvar")
            .flat_map(|bvar| {
                bvar.recursive_child_elements()
                    .into_iter()
                    .filter(|child| child.tag_name() == "ci")
                    .map(|ci| ci.interpreted_text())
            })
            .collect();
        for name in body_ci_names(math) {
            // A name the definition binds is the argument, not a call (oracle experiment m2).
            if arguments.contains(&name) {
                continue;
            }
            if name == names[position] {
                add_edge(position, position);
            } else if let Some(target) = node_of(&name) {
                add_edge(position, target);
            }
        }
    }

    let adjacency = adjacency_of(names.len(), &edges);
    let mut reports: Vec<(String, String, XmlElement)> = Vec::new();
    if mutual {
        // Level 3 Version 2: the cycles of the call graph, with the pair counting of 20906.
        for (first, second) in cyclic_pair_reports(&names, &adjacency) {
            let element = facts.function_definitions
                [nodes[node_of(&first).expect("a node of the graph")]]
            .element
            .clone();
            reports.push((first, second, element));
        }
    } else {
        // Level 3 Version 1: the text prohibits self-recursion alone.
        for (node, targets) in adjacency.iter().enumerate() {
            if targets.contains(&node) {
                reports.push((
                    names[node].clone(),
                    names[node].clone(),
                    facts.function_definitions[nodes[node]].element.clone(),
                ));
            }
        }
        reports.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
    }
    for (first, second, element) in reports {
        let message = if first == second {
            format!(
                "The FunctionDefinition '{first}' references itself within its own lambda: an SBML \
                 function may not be recursive. (Rule 20303.)"
            )
        } else {
            format!(
                "The FunctionDefinitions '{first}' and '{second}' call each other, directly or \
                 through a chain of calls: SBML functions are not permitted to be mutually \
                 recursive. (Rule 20303.)"
            )
        };
        issues.push(SbmlIssue::new("20303", &element, message));
    }
}

/// 10601: the overdetermined model, by the method the Level 3 Version 2 core specification's
/// appendix `apdx-overdetermined.tex` states. Its definitions, quoted:
///
/// *Equation vertices* - "Every Species object having boundaryCondition=false, constant=false, and
/// which is referenced as a reactant or product in one or more Reaction objects containing
/// KineticLaw objects"; "Every AssignmentRule object"; "Every RateRule object"; "Every AlgebraicRule
/// object"; "Every KineticLaw object".
///
/// *Variable vertices* - "Every Species object having constant=false"; "Every Compartment object
/// having constant=false"; "Every global Parameter having constant=false"; "Every SpeciesReference
/// object having constant=false"; "Every Reaction object". The local-vs-global scope: the appendix's
/// example excludes the local parameters of a kinetic law on purpose - they "are local to a
/// particular reaction and cannot be affected by rules" - so step 2(c) is the *global* parameters
/// alone, and no local parameter of any kinetic law is a vertex or an edge target.
///
/// *Edges* - from each variable vertex of step (a) to that species' equation vertex; from each
/// assignment-rule and rate-rule equation vertex to the variable vertex its `variable` attribute
/// names; from each kinetic-law equation vertex to its enclosing reaction's variable vertex; and
/// from the variable vertex each `ci` of an algebraic rule names to that algebraic rule's equation
/// vertex. "If the maximal matching of the bipartite graph leaves any equation vertex unconnected,
/// then the model is considered overdetermined" - the matching is the maximum one (the appendix
/// cites Hopcroft-Karp), computed below on an explicit stack. The three readings the suite's
/// documents force on the prose (identifier keying, the math-less algebraic rule, the unresolvable
/// rule variable) are stated in the module documentation and pinned there to documents.
fn check_10601(facts: &Facts, model: &XmlElement, issues: &mut Vec<SbmlIssue>) {
    // The variable vertices, in the appendix's order: species, compartments, global parameters,
    // species references, reactions. A vertex represents its identifier - the species, the
    // compartment, the global parameter or the reaction by its `id`, the species reference by its
    // `id` attribute when one is written - and `keyed` is the lookup steps 3(b), 3(c) and 3(e)
    // resolve against. The first object of an identifier keys it, as the model index does.
    let mut variables: usize = 0;
    let mut keyed: HashMap<String, usize> = HashMap::new();
    let mut species_vertex: HashMap<usize, usize> = HashMap::new();
    for (index, species) in facts.species.iter().enumerate() {
        if species.constant == Some(false) {
            species_vertex.insert(index, variables);
            if let Some(id) = &species.id {
                keyed.entry(id.clone()).or_insert(variables);
            }
            variables += 1;
        }
    }
    for compartment in &facts.compartments {
        if compartment.constant == Some(false) {
            if let Some(id) = &compartment.id {
                keyed.entry(id.clone()).or_insert(variables);
            }
            variables += 1;
        }
    }
    for parameter in &facts.parameters {
        if parameter.constant == Some(false) {
            if let Some(id) = &parameter.id {
                keyed.entry(id.clone()).or_insert(variables);
            }
            variables += 1;
        }
    }
    for reaction in &facts.reactions {
        for reference in &reaction.references {
            if reference.constant == Some(false) {
                if let Some(id) = &reference.identifier {
                    keyed.entry(id.clone()).or_insert(variables);
                }
                variables += 1;
            }
        }
    }
    for reaction in &facts.reactions {
        if let Some(id) = &reaction.id {
            keyed.entry(id.clone()).or_insert(variables);
            variables += 1;
        }
    }

    // The equation vertices and their edges, in the appendix's order.
    let mut equations: Vec<Vec<usize>> = Vec::new();
    // Step 1(a): the species of step (a), each to its own variable vertex (step 3(a)).
    // The species a reaction with a kinetic law references, collected once for the whole loop.
    let referenced_species: HashSet<&str> = facts
        .reactions
        .iter()
        .filter(|reaction| reaction.kinetic_law.is_some())
        .flat_map(|reaction| reaction.references.iter())
        .filter_map(|reference| reference.species.as_deref())
        .collect();
    for (index, species) in facts.species.iter().enumerate() {
        let Some(id) = &species.id else {
            continue;
        };
        if species.boundary_condition != Some(false) || species.constant != Some(false) {
            continue;
        }
        if !referenced_species.contains(id.as_str()) {
            continue;
        }
        let mut edges = Vec::new();
        if let Some(&vertex) = species_vertex.get(&index) {
            edges.push(vertex);
        }
        equations.push(edges);
    }
    // Steps 1(b) and 1(c): the assignment and rate rules whose variable resolves to a vertex
    // (steps 3(b) and 3(c)); a rule whose variable resolves to nothing gets no equation vertex
    // (the module documentation states the calibration).
    for rules in [&facts.assignment_rules, &facts.rate_rules] {
        for (variable, _) in rules {
            if let Some(&vertex) = keyed.get(variable) {
                equations.push(vec![vertex]);
            }
        }
    }
    // Step 1(d): the algebraic rules with a math element, each to the vertex every `ci` of its
    // formula names (step 3(e)). A rule without math gets no vertex.
    for math in facts.algebraic_rules.iter().flatten() {
        let mut edges = Vec::new();
        for name in ci_names(math) {
            if let Some(&vertex) = keyed.get(&name) {
                edges.push(vertex);
            }
        }
        equations.push(edges);
    }
    // Step 1(e): the kinetic laws, each to its enclosing reaction's vertex (step 3(d)).
    for reaction in &facts.reactions {
        if reaction.kinetic_law.is_none() {
            continue;
        }
        let Some(id) = &reaction.id else { continue };
        let Some(&vertex) = keyed.get(id) else {
            continue;
        };
        equations.push(vec![vertex]);
    }

    let matched = unmatched_equations(equations.len(), variables, &equations);
    if matched.iter().any(|&unmatched| !unmatched) {
        issues.push(SbmlIssue::new(
            "10601",
            model,
            "The system of equations created from this model is overdetermined: the bipartite \
             graph of its equations and variables has a maximum matching that leaves an equation \
             unmatched, so the model states more equations than it has unknowns. (Rule 10601.)",
        ));
    }
}
#[cfg(test)]
mod tests {
    use super::{
        adjacency_of, cyclic_pair_reports, strongly_connected_components, MAX_PAIRED_COMPONENT,
    };
    use crate::Sbml;
    use std::collections::HashSet;

    /// The messages of the reports of one rule, in report order.
    fn messages_of(document: &str, rule: &str) -> Vec<String> {
        Sbml::read_str(document)
            .expect("the test document is well-formed XML")
            .validate()
            .expect("validation cannot be cancelled")
            .into_iter()
            .filter(|issue| issue.rule() == rule)
            .map(|issue| issue.message().to_string())
            .collect()
    }

    fn count(document: &str, rule: &str) -> usize {
        messages_of(document, rule).len()
    }

    /// A document of the given level and version with the unit definitions the tests need and the
    /// given model content.
    fn document(level_version: (u32, u32), content: impl AsRef<str>) -> String {
        let (level, version) = level_version;
        format!(
            r#"<sbml xmlns="http://www.sbml.org/sbml/level{level}/version{version}/core" level="{level}" version="{version}">
  <model id="m">
    <listOfUnitDefinitions>
      <unitDefinition id="volume"><listOfUnits><unit kind="litre" exponent="1" scale="0" multiplier="1"/></listOfUnits></unitDefinition>
      <unitDefinition id="substance"><listOfUnits><unit kind="mole" exponent="1" scale="0" multiplier="1"/></listOfUnits></unitDefinition>
    </listOfUnitDefinitions>
    {content}
  </model>
</sbml>"#,
            content = content.as_ref(),
        )
    }

    const MATH: &str = r#"<math xmlns="http://www.w3.org/1998/Math/MathML">"#;

    fn ci(name: &str) -> String {
        format!("{MATH}<ci>{name}</ci></math>")
    }

    fn rate_of(name: &str) -> String {
        format!(
            r#"{MATH}<apply><csymbol definitionURL="http://www.sbml.org/sbml/symbols/rateOf">rateOf</csymbol><ci>{name}</ci></apply></math>"#
        )
    }

    // ---------------------------------------------------------------- 20906

    /// ### 20906, a cycle of two: one report, the pair the suite's 2-cycle documents pin.
    #[test]
    fn a_cycle_of_two_assignment_rules_is_reported_once() {
        let document = document(
            (3, 2),
            r#"<listOfParameters>
                 <parameter id="y" constant="false"/>
                 <parameter id="z" constant="false"/>
               </listOfParameters>
               <listOfRules>
                 <assignmentRule variable="y">"#
                .to_string()
                + &ci("z")
                + r#"</assignmentRule>
                 <assignmentRule variable="z">"#
                + &ci("y")
                + r#"</assignmentRule>
               </listOfRules>"#,
        );
        assert_eq!(count(&document, "20906"), 1);
    }

    /// ### 20906, a cycle of three: one report per unordered pair, in sorted order - the counting
    /// the suite's 3-cycle documents (`20906-fail-03-39/40/73/74`, three reports each) pin.
    #[test]
    fn a_cycle_of_three_is_reported_once_per_pair_in_sorted_order() {
        let document = document(
            (3, 1),
            r#"<listOfParameters>
                 <parameter id="c" constant="false"/>
                 <parameter id="y" constant="false"/>
                 <parameter id="z" constant="false"/>
               </listOfParameters>
               <listOfInitialAssignments>
                 <initialAssignment symbol="c">"#
                .to_string()
                + &ci("y")
                + r#"</initialAssignment>
                 <initialAssignment symbol="y">"#
                + &ci("z")
                + r#"</initialAssignment>
                 <initialAssignment symbol="z">"#
                + &ci("c")
                + r#"</initialAssignment>
               </listOfInitialAssignments>"#,
        );
        let messages = messages_of(&document, "20906");
        assert_eq!(messages.len(), 3);
        let pair_of = |message: &String| -> (String, String) {
            let first = message
                .trim_start_matches("The identifiers '")
                .split('\'')
                .next()
                .expect("a quoted identifier")
                .to_string();
            let second = message
                .split("' and '")
                .nth(1)
                .expect("two quoted identifiers")
                .split('\'')
                .next()
                .expect("a quoted identifier")
                .to_string();
            (first, second)
        };
        let pairs: Vec<(String, String)> = messages.iter().map(&pair_of).collect();
        assert_eq!(
            pairs,
            vec![
                ("c".to_string(), "y".to_string()),
                ("c".to_string(), "z".to_string()),
                ("y".to_string(), "z".to_string()),
            ]
        );
    }

    /// ### 20906, a self-reference: one report.
    #[test]
    fn a_self_reference_is_reported_once() {
        let document = document(
            (3, 2),
            r#"<listOfParameters><parameter id="p" constant="false"/></listOfParameters>
               <listOfRules><assignmentRule variable="p">"#
                .to_string()
                + &ci("p")
                + "</assignmentRule></listOfRules>",
        );
        assert_eq!(count(&document, "20906"), 1);
    }

    /// ### 20906, the implicit compartment reference: the `20906-fail-01-41` shape - an assignment
    /// to a compartment whose species (a concentration) the formula names closes the cycle.
    #[test]
    fn an_implicit_compartment_reference_closes_a_cycle() {
        let document = document(
            (3, 1),
            r#"<listOfCompartments>
                 <compartment id="C" spatialDimensions="3" units="volume" constant="false"/>
               </listOfCompartments>
               <listOfSpecies>
                 <species id="S1" compartment="C" substanceUnits="substance" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/>
               </listOfSpecies>
               <listOfParameters><parameter id="p1" constant="true"/></listOfParameters>
               <listOfRules><assignmentRule variable="C">"#
                .to_string()
                + &format!(
                    r#"{MATH}<apply><times/><ci>p1</ci><ci>S1</ci></apply></math>"#
                )
                + "</assignmentRule></listOfRules>",
        );
        assert_eq!(count(&document, "20906"), 1);
    }

    /// ### 20906, an amount species does not close the cycle: the `20906-pass-00-14` shape, the
    /// control of the test above (`hasOnlySubstanceUnits="true"`).
    #[test]
    fn an_amount_species_does_not_close_the_cycle() {
        let document = document(
            (3, 1),
            r#"<listOfCompartments>
                 <compartment id="C" spatialDimensions="3" units="volume" constant="false"/>
               </listOfCompartments>
               <listOfSpecies>
                 <species id="S1" compartment="C" substanceUnits="substance" hasOnlySubstanceUnits="true" boundaryCondition="false" constant="false"/>
               </listOfSpecies>
               <listOfParameters><parameter id="p1" constant="true"/></listOfParameters>
               <listOfRules><assignmentRule variable="C">"#
                .to_string()
                + &format!(
                    r#"{MATH}<apply><times/><ci>p1</ci><ci>S1</ci></apply></math>"#
                )
                + "</assignmentRule></listOfRules>",
        );
        assert_eq!(count(&document, "20906"), 0);
    }

    /// ### 20906, a compartment defined by `size` alone draws no implicit reference (oracle
    /// experiments `n7` vs `n9`): the control of the compartment test above.
    #[test]
    fn a_compartment_without_spatial_dimensions_does_not_close_the_cycle() {
        let document = document(
            (3, 1),
            r#"<listOfCompartments>
                 <compartment id="C" size="1" units="volume" constant="false"/>
               </listOfCompartments>
               <listOfSpecies>
                 <species id="S1" compartment="C" substanceUnits="substance" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false"/>
               </listOfSpecies>
               <listOfParameters><parameter id="p1" constant="true"/></listOfParameters>
               <listOfRules><assignmentRule variable="C">"#
                .to_string()
                + &format!(
                    r#"{MATH}<apply><times/><ci>p1</ci><ci>S1</ci></apply></math>"#
                )
                + "</assignmentRule></listOfRules>",
        );
        assert_eq!(count(&document, "20906"), 0);
    }

    /// ### 20906, a local parameter shadows the reaction identifier: the `20906-pass-00-22` shape.
    #[test]
    fn a_local_parameter_shadows_the_reaction_identifier() {
        let document = document(
            (3, 1),
            r#"<listOfCompartments>
                 <compartment id="C" spatialDimensions="3" units="volume" constant="true"/>
               </listOfCompartments>
               <listOfReactions>
                 <reaction id="J1" reversible="false" fast="false">
                   <listOfReactants/>
                   <kineticLaw>
                     <math xmlns="http://www.w3.org/1998/Math/MathML"><ci>J1</ci></math>
                     <listOfLocalParameters><localParameter id="J1"/></listOfLocalParameters>
                   </kineticLaw>
                 </reaction>
               </listOfReactions>"#,
        );
        assert_eq!(count(&document, "20906"), 0);
    }

    /// ### 20906, a reaction whose kinetic law names the reaction: the `20906-fail-01-43` shape.
    #[test]
    fn a_reaction_that_references_itself_is_reported() {
        let document = document(
            (3, 1),
            r#"<listOfReactions>
                 <reaction id="r" reversible="false" fast="false">
                   <listOfReactants/>
                   <kineticLaw>
                     <math xmlns="http://www.w3.org/1998/Math/MathML"><ci>r</ci></math>
                   </kineticLaw>
                 </reaction>
               </listOfReactions>"#,
        );
        assert_eq!(count(&document, "20906"), 1);
    }

    /// ### 20906, a cycle through a function body draws no report: the body is a separate element,
    /// not part of the calling formula's tree (the module documentation states the reading).
    #[test]
    fn a_cycle_through_a_function_body_draws_no_report() {
        let document = document(
            (3, 2),
            r#"<listOfFunctionDefinitions>
                 <functionDefinition id="f"><math xmlns="http://www.w3.org/1998/Math/MathML"><lambda><bvar><ci>x</ci></bvar><ci>C</ci></lambda></math></functionDefinition>
               </listOfFunctionDefinitions>
               <listOfCompartments>
                 <compartment id="C" spatialDimensions="3" units="volume" constant="false"/>
               </listOfCompartments>
               <listOfParameters>
                 <parameter id="p1" constant="true"/>
                 <parameter id="A" constant="false"/>
               </listOfParameters>
               <listOfRules>
                 <assignmentRule variable="A">"#
                .to_string()
                + &format!(
                    r#"{MATH}<apply><ci>f</ci><ci>p1</ci></apply></math>"#
                )
                + r#"</assignmentRule>
                 <assignmentRule variable="C">"#
                + &ci("A")
                + r#"</assignmentRule>
               </listOfRules>"#,
        );
        assert_eq!(count(&document, "20906"), 0);
    }

    /// ### 20906, stack safety, end to end: a chain of twenty thousand assignment rules - the
    /// component walk is iterative, so the chain neither overflows the stack nor reports (no
    /// cycle). Level 3 Version 1: the Version 2 formula rules collect the model's identifiers per
    /// formula (a quadratic the suite's document sizes never reach), and this test is about the
    /// walk, not about them.
    #[test]
    fn a_long_chain_of_assignment_rules_does_not_overflow_the_stack() {
        let length = 20_000;
        let mut content = String::from("<listOfParameters>");
        for index in 0..length {
            content.push_str(&format!("<parameter id=\"p{index}\" constant=\"false\"/>"));
        }
        content.push_str("</listOfParameters><listOfRules>");
        for index in 0..length - 1 {
            content.push_str(&format!(
                "<assignmentRule variable=\"p{index}\"><math xmlns=\"http://www.w3.org/1998/Math/MathML\"><ci>p{}</ci></math></assignmentRule>",
                index + 1
            ));
        }
        // The last rule references no identifier: the chain ends and no cycle closes.
        content.push_str(
            r#"<assignmentRule variable="p19999"><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></assignmentRule>"#,
        );
        content.push_str("</listOfRules>");
        let document = document((3, 1), &content);
        assert_eq!(count(&document, "20906"), 0);
    }

    /// ### Stack safety, at the utility: a chain of fifty thousand nodes - the same depth the comp
    /// package's cycle rule pins - walks without overflow: every node its own component without a
    /// cycle, all of them one when the chain closes.
    #[test]
    fn a_fifty_thousand_node_chain_does_not_overflow_the_components_walk() {
        let length = 50_000;
        let names: Vec<String> = (0..length).map(|index| format!("n{index}")).collect();
        let mut edges: Vec<(usize, usize)> = Vec::new();
        for index in 0..length - 1 {
            edges.push((index, index + 1));
        }
        let open = strongly_connected_components(length, &adjacency_of(length, &edges));
        let distinct: HashSet<usize> = open.iter().copied().collect();
        assert_eq!(
            distinct.len(),
            length,
            "an acyclic chain has no component of two"
        );
        assert!(cyclic_pair_reports(&names, &adjacency_of(length, &edges)).is_empty());
        edges.push((length - 1, 0));
        let closed = strongly_connected_components(length, &adjacency_of(length, &edges));
        let distinct: HashSet<usize> = closed.iter().copied().collect();
        assert_eq!(distinct.len(), 1, "a closed chain is one component");
        // A component above the bound is reported by its consecutive members: one report fewer
        // than its size, not one per pair.
        let reports = cyclic_pair_reports(&names, &adjacency_of(length, &edges));
        assert_eq!(reports.len(), length - 1);
    }

    /// A component at the bound is still reported per pair; one node more switches it to the
    /// consecutive members.
    #[test]
    fn a_component_above_the_bound_is_reported_by_consecutive_members() {
        for (length, expected) in [
            (
                MAX_PAIRED_COMPONENT,
                MAX_PAIRED_COMPONENT * (MAX_PAIRED_COMPONENT - 1) / 2,
            ),
            (MAX_PAIRED_COMPONENT + 1, MAX_PAIRED_COMPONENT),
        ] {
            let names: Vec<String> = (0..length).map(|index| format!("n{index:03}")).collect();
            let edges: Vec<(usize, usize)> = (0..length)
                .map(|index| (index, (index + 1) % length))
                .collect();
            let reports = cyclic_pair_reports(&names, &adjacency_of(length, &edges));
            assert_eq!(reports.len(), expected, "a cycle of {length}");
        }
    }

    // ---------------------------------------------------------------- 20912

    /// ### 20912, a rate rule that references its own rate: one report.
    #[test]
    fn a_rate_of_self_reference_is_reported() {
        let document = document(
            (3, 2),
            r#"<listOfParameters><parameter id="p1" constant="false"/></listOfParameters>
               <listOfRules><rateRule variable="p1">"#
                .to_string()
                + &rate_of("p1")
                + "</rateRule></listOfRules>",
        );
        let messages = messages_of(&document, "20912");
        assert_eq!(messages.len(), 1);
        assert!(
            messages[0].contains("'p1' is circular: it depends on its own rate"),
            "{messages:?}"
        );
    }

    /// ### 20912, a cycle of two rate rules: one report - the `20912-fail-01-02` shape.
    #[test]
    fn a_cycle_of_two_rate_rules_is_reported_once() {
        let document = document(
            (3, 2),
            r#"<listOfParameters>
                 <parameter id="p1" constant="false"/>
                 <parameter id="p2" constant="false"/>
               </listOfParameters>
               <listOfRules>
                 <rateRule variable="p1">"#
                .to_string()
                + &rate_of("p2")
                + r#"</rateRule>
                 <rateRule variable="p2">"#
                + &rate_of("p1")
                + r#"</rateRule>
               </listOfRules>"#,
        );
        assert_eq!(count(&document, "20912"), 1);
    }

    /// ### 20912, two independent cycles: two reports - the `20912-fail-02-09` shape.
    #[test]
    fn two_independent_cycles_draw_two_reports() {
        let mut content = String::from(
            r#"<listOfCompartments>
                 <compartment id="c" spatialDimensions="3" units="volume" constant="true"/>
               </listOfCompartments>
               <listOfSpecies>
                 <species id="s" compartment="c" hasOnlySubstanceUnits="true" boundaryCondition="false" constant="false" substanceUnits="substance"/>
               </listOfSpecies>
               <listOfParameters>
                 <parameter id="k2" constant="false"/>
                 <parameter id="k1" constant="false"/>
               </listOfParameters>
               <listOfRules>
                 <rateRule variable="k2">"#,
        );
        content.push_str(&rate_of("s"));
        content.push_str(
            r#"</rateRule>
                 <rateRule variable="k1">"#,
        );
        content.push_str(&rate_of("k1"));
        content.push_str(
            r#"</rateRule>
               </listOfRules>
               <listOfReactions>
                 <reaction id="r" reversible="false" fast="false">
                   <listOfReactants><speciesReference species="s" stoichiometry="1" constant="true"/></listOfReactants>
                   <kineticLaw>"#,
        );
        content.push_str(&rate_of("k2"));
        content.push_str(
            r#"</kineticLaw>
                 </reaction>
               </listOfReactions>"#,
        );
        let document = document((3, 2), &content);
        assert_eq!(count(&document, "20912"), 2);
    }

    /// ### 20912, the gate: the same self-cycle in a Level 3 Version 1 document is silent - the
    /// rule exists in Version 2 alone, the `rateOf` symbol being a Version 2 addition.
    #[test]
    fn the_same_cycle_is_silent_in_level_3_version_1() {
        let document = document(
            (3, 1),
            r#"<listOfParameters><parameter id="p1" constant="false"/></listOfParameters>
               <listOfRules><rateRule variable="p1">"#
                .to_string()
                + &rate_of("p1")
                + "</rateRule></listOfRules>",
        );
        assert_eq!(count(&document, "20912"), 0);
    }

    /// ### 20912, a value chain closes the cycle: the `20912-fail-01-08` shape - a rate rule that
    /// names an assigned identifier whose formula is the `rateOf` of the rate rule's variable.
    #[test]
    fn a_value_chain_closes_a_rate_cycle() {
        let document = document(
            (3, 2),
            r#"<listOfParameters>
                 <parameter id="k2" constant="false"/>
                 <parameter id="k1" constant="false"/>
               </listOfParameters>
               <listOfRules>
                 <rateRule variable="k2">"#
                .to_string()
                + &ci("k1")
                + r#"</rateRule>
                 <assignmentRule variable="k1">"#
                + &rate_of("k2")
                + r#"</assignmentRule>
               </listOfRules>"#,
        );
        assert_eq!(count(&document, "20912"), 1);
    }

    /// ### 20912, stack safety, end to end: a value chain of two thousand assignment rules closes
    /// into the rate rule - the walk is a worklist, so the chain neither overflows the stack nor
    /// draws more than the one report of the single component.
    #[test]
    fn a_long_value_chain_does_not_overflow_the_stack() {
        let length = 2_000;
        let mut content = String::from("<listOfParameters>");
        for index in 0..length {
            content.push_str(&format!("<parameter id=\"k{index}\" constant=\"false\"/>"));
        }
        content.push_str("</listOfParameters><listOfRules>");
        content.push_str(
            r#"<rateRule variable="k0"><math xmlns="http://www.w3.org/1998/Math/MathML"><ci>k1</ci></math></rateRule>"#,
        );
        for index in 1..length - 1 {
            content.push_str(&format!(
                "<assignmentRule variable=\"k{index}\"><math xmlns=\"http://www.w3.org/1998/Math/MathML\"><ci>k{}</ci></math></assignmentRule>",
                index + 1
            ));
        }
        // The chain's end names the rate rule's variable through rateOf: the component closes.
        content.push_str(&format!(
            "<assignmentRule variable=\"k{}\">{}</assignmentRule>",
            length - 1,
            rate_of("k0")
        ));
        content.push_str("</listOfRules>");
        let document = document((3, 2), &content);
        assert_eq!(count(&document, "20912"), 1);
    }

    // ---------------------------------------------------------------- 20303

    /// ### 20303, a recursive function: the suite's shape, one report in both Level 3 versions.
    #[test]
    fn a_recursive_function_definition_is_reported() {
        let content = r#"<listOfFunctionDefinitions>
                           <functionDefinition id="add"><math xmlns="http://www.w3.org/1998/Math/MathML"><lambda><bvar><ci>x</ci></bvar><apply><plus/><ci>x</ci><apply><ci>add</ci><ci>x</ci></apply></apply></lambda></math></functionDefinition>
                         </listOfFunctionDefinitions>"#
            .to_string();
        assert_eq!(
            count(&document((3, 1), &content), "20303"),
            1,
            "Level 3 Version 1"
        );
        assert_eq!(
            count(&document((3, 2), &content), "20303"),
            1,
            "Level 3 Version 2"
        );
    }

    /// ### 20303, a function that calls another: no report.
    #[test]
    fn a_function_that_calls_another_is_not_reported() {
        let content = r#"<listOfFunctionDefinitions>
                           <functionDefinition id="pow"><math xmlns="http://www.w3.org/1998/Math/MathML"><lambda><bvar><ci>x</ci></bvar><bvar><ci>y</ci></bvar><apply><power/><ci>x</ci><ci>y</ci></apply></lambda></math></functionDefinition>
                         </listOfFunctionDefinitions>"#
            .to_string();
        assert_eq!(count(&document((3, 2), &content), "20303"), 0);
    }

    /// ### 20303, mutual recursion: one report in Version 2 (the text that states it), none in
    /// Version 1 (the text that prohibits self-recursion alone; oracle experiment `m1v1`).
    #[test]
    fn mutual_recursion_is_reported_in_version_2_only() {
        let content = r#"<listOfFunctionDefinitions>
                           <functionDefinition id="f"><math xmlns="http://www.w3.org/1998/Math/MathML"><lambda><bvar><ci>x</ci></bvar><apply><ci>g</ci><ci>x</ci></apply></lambda></math></functionDefinition>
                           <functionDefinition id="g"><math xmlns="http://www.w3.org/1998/Math/MathML"><lambda><bvar><ci>y</ci></bvar><apply><ci>f</ci><ci>y</ci></apply></lambda></math></functionDefinition>
                         </listOfFunctionDefinitions>"#
            .to_string();
        assert_eq!(
            count(&document((3, 2), &content), "20303"),
            1,
            "Level 3 Version 2"
        );
        assert_eq!(
            count(&document((3, 1), &content), "20303"),
            0,
            "Level 3 Version 1"
        );
    }

    /// ### 20303, an argument that shadows the definition's identifier is the argument, not a call
    /// (oracle experiment `m2`).
    #[test]
    fn an_argument_that_shadows_the_definition_identifier_is_not_a_call() {
        let content = r#"<listOfFunctionDefinitions>
                           <functionDefinition id="x"><math xmlns="http://www.w3.org/1998/Math/MathML"><lambda><bvar><ci>x</ci></bvar><ci>x</ci></lambda></math></functionDefinition>
                         </listOfFunctionDefinitions>"#
            .to_string();
        assert_eq!(
            count(&document((3, 1), &content), "20303"),
            0,
            "Level 3 Version 1"
        );
        assert_eq!(
            count(&document((3, 2), &content), "20303"),
            0,
            "Level 3 Version 2"
        );
    }

    /// ### 20303, a cycle of three definitions in Version 2: one report per unordered pair, the
    /// counting the oracle pins (experiment `m3v2`).
    #[test]
    fn a_cycle_of_three_function_definitions_is_reported_once_per_pair() {
        let content = r#"<listOfFunctionDefinitions>
                           <functionDefinition id="f"><math xmlns="http://www.w3.org/1998/Math/MathML"><lambda><bvar><ci>x</ci></bvar><apply><ci>g</ci><ci>x</ci></apply></lambda></math></functionDefinition>
                           <functionDefinition id="g"><math xmlns="http://www.w3.org/1998/Math/MathML"><lambda><bvar><ci>y</ci></bvar><apply><ci>h</ci><ci>y</ci></apply></lambda></math></functionDefinition>
                           <functionDefinition id="h"><math xmlns="http://www.w3.org/1998/Math/MathML"><lambda><bvar><ci>z</ci></bvar><apply><ci>f</ci><ci>z</ci></apply></lambda></math></functionDefinition>
                         </listOfFunctionDefinitions>"#
            .to_string();
        assert_eq!(count(&document((3, 2), &content), "20303"), 3);
    }

    // ---------------------------------------------------------------- 10601

    /// The `10601-fail-01-07` shape: two species of one reaction, an algebraic rule on `x`, and a
    /// kinetic law - the algebraic rule stays unmatched.
    fn fail_07_content() -> String {
        let mut content = String::from(
            r#"<listOfCompartments>
             <compartment id="cell" spatialDimensions="3" units="volume" constant="true"/>
           </listOfCompartments>
           <listOfSpecies>
             <species id="x" compartment="cell" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false" substanceUnits="substance"/>
             <species id="y" compartment="cell" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false" substanceUnits="substance"/>
           </listOfSpecies>
           <listOfRules>
             <algebraicRule>"#,
        );
        content.push_str(&ci("x"));
        content.push_str(
            r#"</algebraicRule>
           </listOfRules>
           <listOfReactions>
             <reaction id="R1" reversible="false" fast="false">
               <listOfReactants><speciesReference species="x" stoichiometry="1" constant="false"/></listOfReactants>
               <listOfProducts><speciesReference species="y" stoichiometry="1" constant="false"/></listOfProducts>
               <kineticLaw>
                 <math xmlns="http://www.w3.org/1998/Math/MathML"><apply><times/><ci>K_1</ci><ci>x</ci></apply></math>
                 <listOfLocalParameters><localParameter id="K_1"/></listOfLocalParameters>
               </kineticLaw>
             </reaction>
           </listOfReactions>"#,
        );
        content
    }

    /// ### 10601, an overdetermined model: one report.
    #[test]
    fn an_overdetermined_model_is_reported_once() {
        let document = document((3, 1), fail_07_content());
        assert_eq!(count(&document, "10601"), 1);
    }

    /// ### 10601, the balanced control (`10601-pass-00-13`): the algebraic rule names the species
    /// `z`, which no reaction references, so the matching takes it.
    #[test]
    fn a_balanced_model_is_silent() {
        let content = fail_07_content()
            .replace(
                r#"<species id="y" compartment="cell" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false" substanceUnits="substance"/>"#,
                r#"<species id="y" compartment="cell" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false" substanceUnits="substance"/><species id="z" compartment="cell" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false" substanceUnits="substance"/>"#,
            )
            .replace(&ci("x"), &ci("z"));
        let document = document((3, 1), &content);
        assert_eq!(count(&document, "10601"), 0);
    }

    /// ### 10601, a species-reference identifier keys the rule's vertex: the `10601-pass-00-16`
    /// calibration - the assignment rule whose variable is the species reference's `id` matches
    /// that reference's vertex, and the algebraic rule then takes `S1`.
    #[test]
    fn a_species_reference_identifier_keys_the_rule_vertex() {
        let base = r#"<listOfCompartments>
                        <compartment id="C" spatialDimensions="3" units="volume" constant="true"/>
                      </listOfCompartments>
                      <listOfSpecies>
                        <species id="T" compartment="C" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false" substanceUnits="substance"/>
                        <species id="S1" compartment="C" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false" substanceUnits="substance"/>
                      </listOfSpecies>
                      <listOfRules>"#;
        let tail = r#"</listOfRules>
                      <listOfReactions>
                        <reaction id="R1" reversible="false" fast="false">
                          <listOfReactants><speciesReference id="g" species="T" stoichiometry="1" constant="false"/></listOfReactants>
                          <kineticLaw>
                            <math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math>
                          </kineticLaw>
                        </reaction>
                      </listOfReactions>"#;
        let assignment = r#"<assignmentRule variable="g"><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></assignmentRule>"#;
        // The algebraic rule names T and S1 in one formula: every equation matches, the model is
        // balanced (the `10601-pass-00-16` shape).
        let balanced_math = r#"<algebraicRule><math xmlns="http://www.w3.org/1998/Math/MathML"><apply><plus/><ci>T</ci><ci>S1</ci></apply></math></algebraicRule>"#;
        let balanced = format!("{base}{balanced_math}{assignment}{tail}");
        assert_eq!(count(&document((3, 1), &balanced), "10601"), 0);
        // The algebraic rule names only the species reference's id: it and the assignment rule
        // compete for the one vertex, and one equation stays unmatched.
        let competing_math = r#"<algebraicRule><math xmlns="http://www.w3.org/1998/Math/MathML"><ci>g</ci></math></algebraicRule>"#;
        let competing = format!("{base}{competing_math}{assignment}{tail}");
        assert_eq!(count(&document((3, 1), &competing), "10601"), 1);
    }

    /// ### 10601, an algebraic rule without math gets no equation vertex: the `10601-pass-00-19`
    /// calibration (Level 3 Version 2, where the element is optional).
    #[test]
    fn an_algebraic_rule_without_math_gets_no_equation_vertex() {
        let content = r#"<listOfParameters><parameter id="p" constant="false"/></listOfParameters>
                           <listOfRules><algebraicRule/></listOfRules>"#
            .to_string();
        let document = document((3, 2), &content);
        assert_eq!(count(&document, "10601"), 0);
    }

    /// ### 10601, an algebraic rule with math but no `ci` keeps its vertex and stays unmatched:
    /// the oracle's `e4`.
    #[test]
    fn an_algebraic_rule_with_math_but_no_ci_stays_unmatched() {
        let content = fail_07_content().replace(&ci("x"), &format!("{MATH}<cn>1</cn></math>"));
        let document = document((3, 1), &content);
        assert_eq!(count(&document, "10601"), 1);
    }

    /// ### 10601, an unresolvable rule variable gets no equation vertex: the reference
    /// implementation reports 20901 and suppresses the rest (oracle `i1`); this check stays silent
    /// about the equation (task brief 3.4/3.5).
    #[test]
    fn an_unresolvable_rule_variable_gets_no_equation_vertex() {
        let content = r#"<listOfCompartments>
                           <compartment id="C" spatialDimensions="3" units="volume" constant="true"/>
                         </listOfCompartments>
                         <listOfSpecies>
                           <species id="S" compartment="C" hasOnlySubstanceUnits="false" boundaryCondition="false" constant="false" substanceUnits="substance"/>
                         </listOfSpecies>
                         <listOfRules>
                           <assignmentRule variable="zz"><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></assignmentRule>
                         </listOfRules>
                         <listOfReactions>
                           <reaction id="R" reversible="false" fast="false">
                             <listOfReactants><speciesReference species="S" stoichiometry="1" constant="false"/></listOfReactants>
                             <kineticLaw><math xmlns="http://www.w3.org/1998/Math/MathML"><cn>1</cn></math></kineticLaw>
                           </reaction>
                         </listOfReactions>"#
            .to_string();
        let document = document((3, 1), &content);
        assert_eq!(count(&document, "10601"), 0);
    }

    /// ### 10601, stack safety: a matching graph of five thousand equations and five thousand
    /// variables - the augmenting-path search is iterative. The balanced variant matches every
    /// equation; the variant with one equation too many reports once.
    #[test]
    fn a_large_matching_graph_does_not_overflow_the_stack() {
        let length = 5_000;
        let build = |extra: usize| {
            let mut content = String::from("<listOfSpecies>");
            for index in 0..length {
                content.push_str(&format!(
                    "<species id=\"s{index}\" compartment=\"c\" hasOnlySubstanceUnits=\"false\" boundaryCondition=\"false\" constant=\"false\" substanceUnits=\"substance\"/>"
                ));
            }
            content.push_str("</listOfSpecies><listOfCompartments><compartment id=\"c\" spatialDimensions=\"3\" units=\"volume\" constant=\"true\"/></listOfCompartments><listOfRules>");
            for index in 0..length + extra {
                let first = index % length;
                let second = (index + 1) % length;
                content.push_str(&format!(
                    "<algebraicRule><math xmlns=\"http://www.w3.org/1998/Math/MathML\"><apply><plus/><ci>s{}</ci><ci>s{}</ci></apply></math></algebraicRule>",
                    first, second
                ));
            }
            content.push_str("</listOfRules>");
            document((3, 1), &content)
        };
        assert_eq!(count(&build(0), "10601"), 0, "a perfect matching exists");
        assert_eq!(count(&build(1), "10601"), 1, "one equation too many");
    }
}
