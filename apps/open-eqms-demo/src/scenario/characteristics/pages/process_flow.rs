//! Process Flow page. The Open FMEA HTML application only has a placeholder for it, so it
//! follows the usual process flow: every subject of the structure in order (parent before its
//! children), with the product and process characteristics at each one, and how far the
//! Control Plan and the PFMEA cover them. The order comes from the same Query Engine
//! traversal as the System Characteristics Diagram.

use super::elements::{highest_priority, priority_cell};
use super::*;

impl DemoApp {
    /// Subjects depth first from every root, with their depth.
    fn subjects_in_flow_order(&mut self) -> Result<Vec<(String, usize)>, String> {
        let mut order = Vec::new();
        for root in self.root_subjects()? {
            let children = self.subject_children(&root)?;
            let mut stack = vec![(root, 0)];
            while let Some((id, depth)) = stack.pop() {
                if let Some(list) = children.get(&id) {
                    stack.extend(list.iter().rev().map(|child| (child.clone(), depth + 1)));
                }
                order.push((id, depth));
            }
        }
        Ok(order)
    }

    /// The process flow: subjects in order with their characteristics, controls and PFMEA
    /// coverage. `select` is a subject.
    pub fn page_process_flow(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let order = self.subjects_in_flow_order()?;
        let subjects = by_id(rows(&self.query_quality(SUBJECT_TYPE, None, None)?));
        let levels = by_id(rows(&self.query_quality(LEVEL_TYPE, None, None)?));
        let characteristics = by_id(rows(&self.query_quality(
            CHARACTERISTIC_TYPE,
            None,
            None,
        )?));
        let active = Predicate::Not(Box::new(Predicate::Exists {
            field: "ended_at".to_owned(),
        }));
        let assignments = grouped(
            rows(&self.query_quality(ASSIGNMENT_TYPE, None, Some(active))?),
            "subject",
        );
        let controls = grouped(
            rows(&self.query_quality(CONTROL_TYPE, None, None)?),
            "assignment",
        );
        let modes = grouped(
            rows(&self.query_quality(FAILURE_MODE_TYPE, None, None)?),
            "assignment",
        );
        let dependencies = rows(&self.query_quality(DEPENDENCY_TYPE, None, None)?);
        let lines = self.risk_lines()?;
        let places = self.places()?;
        let parents = flow_parents(&order);
        let has_children = parents.values().cloned().collect::<BTreeSet<_>>();

        let characteristic =
            |assignment: &Row| characteristics.get(&field(Some(assignment), "characteristic"));
        let significant = |assignment: &Row| {
            NEEDS_CONTROL.contains(&field(characteristic(assignment), "significance").as_str())
        };
        let names = |list: &[&Row]| {
            list.iter()
                .map(|assignment| field(characteristic(assignment), "name"))
                .collect::<Vec<_>>()
                .join(", ")
        };

        let mut empty_leaves = Vec::new();
        let mut uncovered = Vec::new();
        let (mut with_characteristics, mut assignment_total, mut controlled_total) = (0, 0, 0);
        let mut table_rows = Vec::new();
        for (sequence, (id, depth)) in order.iter().enumerate() {
            let subject = subjects.get(id);
            let here = assignments.get(id).map(Vec::as_slice).unwrap_or(&[]);
            let of_kind = |kind: &str| {
                here.iter()
                    .filter(|assignment| field(characteristic(assignment), "kind") == kind)
                    .collect::<Vec<_>>()
            };
            let (product, process) = (of_kind("product"), of_kind("process"));
            let other = here.len() - product.len() - process.len();
            let controlled = here
                .iter()
                .filter(|assignment| controls.contains_key(&assignment.id))
                .count();
            let mode_count = here
                .iter()
                .map(|assignment| modes.get(&assignment.id).map_or(0, Vec::len))
                .sum::<usize>();
            let here_lines = lines
                .iter()
                .filter(|line| {
                    let assignment = field(line.mode.as_ref(), "assignment");
                    here.iter().any(|row| row.id == assignment)
                })
                .collect::<Vec<_>>();
            let gaps = here
                .iter()
                .filter(|assignment| significant(assignment))
                .filter_map(|assignment| {
                    let missing = [
                        (!controls.contains_key(&assignment.id)).then_some("no control"),
                        (!modes.contains_key(&assignment.id)).then_some("no PFMEA"),
                    ]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>();
                    (!missing.is_empty()).then(|| {
                        format!(
                            "{} {} [{}] ({})",
                            assignment.id,
                            field(characteristic(assignment), "name"),
                            field(characteristic(assignment), "significance"),
                            missing.join(", ")
                        )
                    })
                })
                .collect::<Vec<_>>();
            let name = field(subject, "name");
            if !here.is_empty() {
                with_characteristics += 1;
            }
            if here.is_empty() && !has_children.contains(id) {
                empty_leaves.push(format!("{id} {name}"));
            }
            for gap in &gaps {
                uncovered.push(format!("{id} {name}: {gap}"));
            }
            assignment_total += here.len();
            controlled_total += controlled;
            table_rows.push(TableRow {
                id: id.clone(),
                cells: vec![
                    Cell::text((sequence + 1).to_string()),
                    Cell::Link(id.clone()),
                    Cell::text(format!("{}{name}", "  ".repeat(*depth))),
                    Cell::text(field(levels.get(&field(subject, "level")), "name")),
                    Cell::text(names(&product)),
                    Cell::text(names(&process)),
                    Cell::text(if other == 0 {
                        String::new()
                    } else {
                        other.to_string()
                    }),
                    Cell::text(if here.is_empty() {
                        String::new()
                    } else {
                        format!("{controlled}/{}", here.len())
                    }),
                    Cell::text(if here.is_empty() {
                        String::new()
                    } else {
                        mode_count.to_string()
                    }),
                    priority_cell(highest_priority(here_lines.iter().copied())),
                    if here.is_empty() {
                        Cell::text("")
                    } else if gaps.is_empty() {
                        Cell::Pill("covered".to_owned(), Tone::Green)
                    } else {
                        Cell::Pill(format!("{} gap(s)", gaps.len()), Tone::Red)
                    },
                ],
            });
        }

        let selected = match select {
            Some(id) => Some(
                order
                    .iter()
                    .map(|(id, _)| id)
                    .find(|subject| *subject == id)
                    .ok_or_else(|| format!("{id} is not a subject"))?,
            ),
            None => order.first().map(|(id, _)| id),
        };
        let detail = selected.map(|id| {
            let mut path = vec![field(subjects.get(id), "name")];
            let mut current = id;
            while let Some(parent) = parents.get(current) {
                path.push(field(subjects.get(parent), "name"));
                current = parent;
            }
            path.reverse();
            let subject = subjects.get(id);
            let mut fields = vec![
                ("Path".to_owned(), Cell::text(path.join(" > "))),
                (
                    "Level".to_owned(),
                    Cell::text(field(levels.get(&field(subject, "level")), "name")),
                ),
            ];
            let here = assignments.get(id).map(Vec::as_slice).unwrap_or(&[]);
            if here.is_empty() {
                fields.push(("Characteristics".to_owned(), Cell::text("none")));
            }
            for assignment in here {
                let list = |rows: Option<&Vec<Row>>, name: &str| {
                    rows.map(|rows| {
                        rows.iter()
                            .map(|row| format!("{} {}", row.id, field(Some(row), name)))
                            .collect::<Vec<_>>()
                            .join("; ")
                    })
                    .unwrap_or_else(|| "none".to_owned())
                };
                let class = field(characteristic(assignment), "significance");
                fields.push((
                    format!("Assignment {}", assignment.id),
                    Cell::text(format!(
                        "{} [{}{}] {}; controls: {}; failure modes: {}",
                        field(characteristic(assignment), "name"),
                        field(characteristic(assignment), "kind"),
                        if class.is_empty() || class == "none" {
                            String::new()
                        } else {
                            format!(", {class}")
                        },
                        assignment
                            .text("requirement")
                            .map(|requirement| format!("requirement {requirement}"))
                            .unwrap_or_else(|| "no requirement".to_owned()),
                        list(controls.get(&assignment.id), "technique"),
                        list(modes.get(&assignment.id), "mode"),
                    )),
                ));
            }
            for dependency in &dependencies {
                let from = field(Some(dependency), "from");
                let to = field(Some(dependency), "to");
                let touches = |end: &str| here.iter().any(|assignment| assignment.id == end);
                if touches(&from) || touches(&to) {
                    fields.push((
                        format!("Dependency {}", dependency.id),
                        Cell::text(format!(
                            "{} --{}--> {}",
                            places.of(&from),
                            field(Some(dependency), "kind"),
                            places.of(&to)
                        )),
                    ));
                }
            }
            DetailPanel {
                title: format!("Selected subject {id} {}", field(subject, "name")),
                fields,
            }
        });

        Ok(Page {
charts: Vec::new(),
            id: "processflow".to_owned(),
            title: "Process Flow".to_owned(),
            description: "Every subject in order, the product and process characteristics at each one, and how far the Control Plan and the PFMEA cover them.".to_owned(),
            actions: vec![
                PageAction {
                    label: "New subject".to_owned(),
                    command: "add-subject".to_owned(),
                },
                PageAction {
                    label: "Assign characteristic".to_owned(),
                    command: "assign-characteristic".to_owned(),
                },
                PageAction {
                    label: "Control Plan".to_owned(),
                    command: "page processctrl".to_owned(),
                },
                PageAction {
                    label: "PFMEA".to_owned(),
                    command: "page pfmea".to_owned(),
                },
            ],
            kpis: vec![
                kpi("Subjects", order.len(), "in the flow", Tone::Blue),
                kpi(
                    "With characteristics",
                    with_characteristics,
                    "at least one active assignment",
                    Tone::Green,
                ),
                kpi(
                    "Controlled",
                    controlled_total,
                    &format!("of {assignment_total} assignments"),
                    Tone::Blue,
                ),
                kpi("Gaps", uncovered.len(), "significant, no control or PFMEA", Tone::Red),
                kpi(
                    "Empty",
                    empty_leaves.len(),
                    "lowest subjects without characteristics",
                    Tone::Orange,
                ),
            ],
            tables: vec![Table {
                title: "Process flow (parent before its children)".to_owned(),
                columns: [
                    "#",
                    "ID",
                    "Subject",
                    "Level",
                    "Product characteristics",
                    "Process characteristics",
                    "Other",
                    "Controlled",
                    "Failure modes",
                    "AP",
                    "Coverage",
                ]
                .map(str::to_owned)
                .to_vec(),
                rows: table_rows,
            }],
            detail,
            findings: [
                (
                    "significant characteristics in the flow without a control or a PFMEA",
                    uncovered,
                ),
                (
                    "lowest-level subjects without characteristics",
                    empty_leaves,
                ),
            ]
            .into_iter()
            .filter(|(_, items)| !items.is_empty())
            .map(|(title, items)| Finding {
                title: title.to_owned(),
                items,
            })
            .collect(),
        })
    }
}

/// Each subject's parent: in depth-first order it is the nearest earlier subject one level up.
fn flow_parents(order: &[(String, usize)]) -> BTreeMap<String, String> {
    order
        .iter()
        .enumerate()
        .filter(|(_, (_, depth))| *depth > 0)
        .filter_map(|(index, (id, depth))| {
            order[..index]
                .iter()
                .rev()
                .find(|(_, candidate)| *candidate + 1 == *depth)
                .map(|(parent, _)| (id.clone(), parent.clone()))
        })
        .collect()
}
