//! Object workspace over the characteristics model (PRS-000 Sections 3, 4, 26, 27):
//! object -> context -> layer -> isolate -> inspect.
//!
//! One object is the centre. Its context is the digital thread: the path down from the top
//! of the structure to it, and every object it references or that references it. Its layers
//! are the PRS-000 semantic layers; the active layer is isolated to the objects connected to
//! the centre further down the thread. History is the multi-layer timeline of those objects.
//! Every object is read through the Query Engine; links are found with Query Engine
//! predicates and traversals, never by filtering records in the application.

use super::*;
use crate::asset_model::{
    asset_calibration_accepted_event_type_ref, asset_calibration_performed_event_type_ref,
    asset_object_type_ref, ASSET_OBJECT_TYPE_NAME,
};
use crate::authorization::{demo_query_security_engine, demo_query_security_engine_for_records};
use crate::claims_model::{CLAIM_CAUSE_TYPE, CLAIM_MEMBER_TYPE, CLAIM_STEP_TYPE, CLAIM_TYPE};
use crate::eight_d_model::{ANALYSIS_ENTRY_TYPE, EIGHT_D_TYPE};
use crate::eight_d_model::{ANALYSIS_KINDS, STEPS};
use crate::event_query_adapter::EventEngineQuerySource;
use crate::evidence_model::{
    EVIDENCE_KINDS, EVIDENCE_RESULTS, EVIDENCE_TYPE, VALIDATION_RESULTS, VALIDATION_TYPE,
};
use crate::fmea_model::{action_priority, rpn, ACTION_TYPE, FAILURE_CAUSE_TYPE, FAILURE_MODE_TYPE};
use crate::fmea_model::{
    ACTION_STATUSES, ACTION_TYPES, CAUSE_STATUSES, CAUSE_TYPES, EFFECT_LEVELS,
};
use crate::instruction_model::{INSTRUCTION_TYPE, TRAINING_TYPE};
use crate::quality_model::{
    BASES, CONTROL_METHODS, DEPENDENCY_KINDS, DOMAINS, EFFECT_DIRECTIONS, EVIDENCE_STATUSES, KINDS,
    ROLES, SIGNIFICANCES, VALUE_SPACES,
};
use crate::quality_model::{CONTROL_TYPE, DEPENDENCY_TYPE, WRONG_VALUE_TYPE};
use crate::view_model::{
    ActionForm, Cell, DetailPanel, FieldArg, FieldKind, FormArg, FormField, Kpi, LayerTab,
    ObjectCard, ObjectWorkspace, Page, PageAction, RelationLine, Table, TableRow, ThreadStep,
    TimelineEvent, Tone,
};
use std::collections::{BTreeSet, VecDeque};

/// The reference properties that make up the digital thread in the demo content:
/// (object type, reference property, referenced type). The thread runs from the referenced
/// object (upstream) to the referencing one (downstream). `part-of` between subjects is a
/// structural relation and is followed by traversal instead.
const THREAD_LINKS: [(&str, &str, &str); 21] = [
    (WRONG_VALUE_TYPE, "assignment", ASSIGNMENT_TYPE),
    (CONTROL_TYPE, "gauge", ASSET_OBJECT_TYPE_NAME),
    (SUBJECT_TYPE, "level", LEVEL_TYPE),
    (ASSIGNMENT_TYPE, "subject", SUBJECT_TYPE),
    (ASSIGNMENT_TYPE, "characteristic", CHARACTERISTIC_TYPE),
    (DEPENDENCY_TYPE, "from", ASSIGNMENT_TYPE),
    (DEPENDENCY_TYPE, "to", ASSIGNMENT_TYPE),
    (CONTROL_TYPE, "assignment", ASSIGNMENT_TYPE),
    (FAILURE_MODE_TYPE, "assignment", ASSIGNMENT_TYPE),
    (FAILURE_CAUSE_TYPE, "failure_mode", FAILURE_MODE_TYPE),
    (FAILURE_CAUSE_TYPE, "detection_control", CONTROL_TYPE),
    (ACTION_TYPE, "cause", FAILURE_CAUSE_TYPE),
    (EIGHT_D_TYPE, "failure_mode", FAILURE_MODE_TYPE),
    (EIGHT_D_TYPE, "root_cause", FAILURE_CAUSE_TYPE),
    (ANALYSIS_ENTRY_TYPE, "eight_d", EIGHT_D_TYPE),
    (EVIDENCE_TYPE, "action", ACTION_TYPE),
    (EVIDENCE_TYPE, "control", CONTROL_TYPE),
    (VALIDATION_TYPE, "action", ACTION_TYPE),
    (VALIDATION_TYPE, "evidence", EVIDENCE_TYPE),
    (INSTRUCTION_TYPE, "subject", SUBJECT_TYPE),
    (TRAINING_TYPE, "instruction", INSTRUCTION_TYPE),
];

/// The property that leads one step up the thread, for the breadcrumb. Subjects go up
/// through `part-of`; levels and characteristics are the top of their own thread.
fn primary_parent_property(type_name: &str) -> Option<&'static str> {
    match type_name {
        ASSIGNMENT_TYPE => Some("subject"),
        DEPENDENCY_TYPE => Some("from"),
        CONTROL_TYPE | FAILURE_MODE_TYPE | WRONG_VALUE_TYPE => Some("assignment"),
        FAILURE_CAUSE_TYPE | EIGHT_D_TYPE => Some("failure_mode"),
        ACTION_TYPE => Some("cause"),
        ANALYSIS_ENTRY_TYPE => Some("eight_d"),
        INSTRUCTION_TYPE => Some("subject"),
        TRAINING_TYPE => Some("instruction"),
        // Evidence for a control has no action; its breadcrumb stops at the evidence.
        EVIDENCE_TYPE | VALIDATION_TYPE => Some("action"),
        _ => None,
    }
}

const HISTORY_LAYER: &str = "history";

/// The PRS-000 Section 26 semantic layers and the demo object types each one shows. A layer
/// with no types has no content in the demo yet and is listed as such.
const LAYERS: [(&str, &str, &[&str]); 11] = [
    ("structure", "Structure", &[LEVEL_TYPE, SUBJECT_TYPE]),
    ("functions", "Functions", &[]),
    (
        "characteristics",
        "Characteristics",
        &[CHARACTERISTIC_TYPE, ASSIGNMENT_TYPE, DEPENDENCY_TYPE],
    ),
    (
        "quality",
        "Quality",
        &[
            EIGHT_D_TYPE,
            ANALYSIS_ENTRY_TYPE,
            ACTION_TYPE,
            EVIDENCE_TYPE,
            VALIDATION_TYPE,
            CLAIM_TYPE,
            CLAIM_STEP_TYPE,
            CLAIM_MEMBER_TYPE,
            CLAIM_CAUSE_TYPE,
        ],
    ),
    ("fmea", "FMEA", &[FAILURE_MODE_TYPE, FAILURE_CAUSE_TYPE]),
    ("controls", "Controls", &[CONTROL_TYPE]),
    ("measurements", "Measurements", &[]),
    ("maintenance", "Maintenance", &[ASSET_OBJECT_TYPE_NAME]),
    ("live-data", "Live Data", &[]),
    ("documents", "Documents", &[INSTRUCTION_TYPE, TRAINING_TYPE]),
    (HISTORY_LAYER, "History", &[]),
];

fn layer_of(type_name: &str) -> &'static str {
    LAYERS
        .iter()
        .find(|(_, _, types)| types.contains(&type_name))
        .map(|(id, _, _)| *id)
        .unwrap_or(HISTORY_LAYER)
}

fn type_label(type_name: &str) -> String {
    type_name
        .rsplit('.')
        .next()
        .unwrap_or(type_name)
        .replace('_', " ")
}

/// One object connected to the centre, with the link that brought it in.
struct Member {
    id: String,
    type_name: String,
    row: Row,
    /// The object it was reached from and the property (or relation) of the link;
    /// `None` for the centre.
    via: Option<(String, String)>,
}

impl DemoApp {
    /// Builds the workspace of one object and draws it as text. Without an object it lists
    /// the objects a workspace can start from.
    pub fn show_workspace(
        &mut self,
        object_id: Option<&str>,
        layer: Option<&str>,
        select: Option<&str>,
        at: Option<&str>,
    ) -> Result<String, String> {
        let note = self.view_note(at)?;
        match object_id {
            None => {
                if layer.is_some() || select.is_some() {
                    return Err("--layer and --select need an object to centre on".to_owned());
                }
                let page = self.with_view(at, |app| app.workspace_start())?;
                Ok(format!("{note}{}", crate::view_model::render_text(&page)))
            }
            Some(id) => Ok(crate::view_model::render_workspace_text(
                &self.workspace_at(id, layer, select, at)?,
            )),
        }
    }

    /// The workspace of one object at a point in time (`None` for the current state). This is
    /// the entry point renderers use.
    pub fn workspace_at(
        &mut self,
        object_id: &str,
        layer: Option<&str>,
        select: Option<&str>,
        at: Option<&str>,
    ) -> Result<ObjectWorkspace, String> {
        let mut workspace =
            self.with_view(at, |app| app.object_workspace(object_id, layer, select))?;
        workspace.as_of = at.map(str::to_owned);
        Ok(workspace)
    }

    /// The starting points at a point in time, for renderers.
    pub fn workspace_start_at(&mut self, at: Option<&str>) -> Result<Page, String> {
        self.with_view(at, |app| app.workspace_start())
    }

    /// The last `limit` recorded changes of everything, oldest first, for a timeline that is
    /// not about one object.
    pub fn recent_changes(&self, limit: usize) -> Vec<TimelineEvent> {
        let entries = self.history.entries();
        entries[entries.len().saturating_sub(limit)..]
            .iter()
            .map(|entry| TimelineEvent {
                position: entry.position,
                layer: if entry.record.object_type.name.starts_with("operations.") {
                    "operations".to_owned()
                } else {
                    layer_of(&entry.record.object_type.name).to_owned()
                },
                object_id: entry.record.id.as_str().to_owned(),
                object_type: type_label(&entry.record.object_type.name),
                version: entry.record.version.value(),
                command: entry.cause.clone(),
            })
            .collect()
    }

    /// The newest history position, so a renderer can offer every point in time.
    pub fn history_last_position(&self) -> u64 {
        self.history.last_position()
    }

    /// Where a workspace can start: the top of each structure and every characteristic.
    pub fn workspace_start(&mut self) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut table_rows = Vec::new();
        for id in self.root_subjects()? {
            let row = self.fetch_quality(SUBJECT_TYPE, &id)?;
            table_rows.push(start_row(&row, SUBJECT_TYPE));
        }
        for row in rows(&self.query_quality(CHARACTERISTIC_TYPE, None, None)?) {
            table_rows.push(start_row(&row, CHARACTERISTIC_TYPE));
        }
        for row in rows(&self.query_assets_where(None)?) {
            table_rows.push(TableRow {
                id: row.id.clone(),
                cells: vec![
                    Cell::Link(row.id.clone()),
                    Cell::text(type_label(ASSET_OBJECT_TYPE_NAME)),
                    Cell::text(row.text("identity_label").unwrap_or_default()),
                ],
            });
        }
        Ok(Page {
charts: Vec::new(),
            id: "workspace".to_owned(),
            title: "Workspace".to_owned(),
            description:
                "Choose an object to centre on: the top of a structure or a characteristic"
                    .to_owned(),
            actions: vec![
                action("Centre on an object", "workspace <object-id>".to_owned()),
                action("Define a structure level", "define-level \"<name>\" <rank>".to_owned()),
                action(
                    "Add a top subject",
                    "add-subject \"<name>\" \"<level>\"".to_owned(),
                ),
                action(
                    "Define a characteristic",
                    "define-characteristic \"<name>\" --kind=<product|process|system|organizational|human|measurement_system> --value-space=<quantitative|ordinal|categorical|boolean> --unit=<unit>"
                        .to_owned(),
                ),
            ],
            kpis: Vec::new(),
            tables: vec![Table {
                title: "Starting points".to_owned(),
                columns: vec!["Object".to_owned(), "Type".to_owned(), "Name".to_owned()],
                rows: table_rows,
            }],
            detail: None,
            findings: Vec::new(),
        })
    }

    /// The workspace of one object: centre, thread, context, layers, the active layer
    /// isolated to what is connected to the centre, and the selected object inspected.
    pub fn object_workspace(
        &mut self,
        object_id: &str,
        layer: Option<&str>,
        select: Option<&str>,
    ) -> Result<ObjectWorkspace, String> {
        self.ensure_metadata_registered()?;
        let type_name = self.object_type_of(object_id).ok_or_else(|| {
            format!(
                "{object_id} is not an object of the characteristics model or a registered asset"
            )
        })?;
        let centre = self.fetch_object(&type_name, object_id)?;
        let active = match layer {
            None => layer_of(&type_name),
            Some(wanted) => LAYERS
                .iter()
                .find(|(id, _, _)| *id == wanted)
                .map(|(id, _, _)| *id)
                .ok_or_else(|| {
                    format!(
                        "{wanted} is not a layer; layers: {}",
                        LAYERS
                            .iter()
                            .map(|(id, _, _)| *id)
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                })?,
        };

        let members = self.isolate(object_id, &type_name, centre.clone())?;
        let member_ids = members
            .iter()
            .map(|member| member.id.clone())
            .collect::<BTreeSet<_>>();
        let timeline = self.timeline(&member_ids);
        let type_of = members
            .iter()
            .map(|member| (member.id.as_str(), member.type_name.as_str()))
            .collect::<BTreeMap<_, _>>();
        let timeline_events = timeline
            .iter()
            .map(|entry| TimelineEvent {
                position: entry.position,
                layer: type_of
                    .get(entry.record.id.as_str())
                    .map(|type_name| layer_of(type_name).to_owned())
                    .unwrap_or_default(),
                object_id: entry.record.id.as_str().to_owned(),
                object_type: type_label(&entry.record.object_type.name),
                version: entry.record.version.value(),
                command: entry.cause.clone(),
            })
            .collect::<Vec<_>>();

        let mut titles = BTreeMap::new();
        let title = self.title(&type_name, &centre, &mut titles)?;
        let layers = LAYERS
            .iter()
            .map(|(id, layer_title, types)| LayerTab {
                id,
                title: layer_title,
                count: if *id == HISTORY_LAYER {
                    timeline.len()
                } else {
                    members
                        .iter()
                        .filter(|member| types.contains(&member.type_name.as_str()))
                        .count()
                },
                available: *id == HISTORY_LAYER || !types.is_empty(),
            })
            .collect::<Vec<_>>();
        if !layers.iter().any(|tab| tab.id == active && tab.available) {
            return Err(format!("the {active} layer has no content in the demo yet"));
        }

        let thread = self.thread(object_id, &type_name, &centre, &mut titles)?;
        let context = self.context(object_id, &type_name, &centre, &members, &mut titles)?;
        let layer_page = if active == HISTORY_LAYER {
            if select.is_some() {
                return Err(
                    "the history layer has no selection; use show-history <object-id>".to_owned(),
                );
            }
            self.history_layer(&title, &timeline, &members)
        } else {
            self.content_layer(object_id, &title, active, &members, select, &mut titles)?
        };
        let mut actions = self.centre_forms(object_id, &type_name, &centre)?;
        for form in &mut actions {
            self.with_tolerance_table(form)?;
        }
        Ok(ObjectWorkspace {
            object_id: object_id.to_owned(),
            object_type: type_label(&type_name),
            title,
            as_of: None,
            thread,
            context,
            layers,
            active_layer: active,
            layer: layer_page,
            actions,
            timeline: timeline_events,
        })
    }

    /// The centre and every object below it in the digital thread, in the order they are
    /// reached (breadth first), each once.
    fn isolate(&self, centre_id: &str, type_name: &str, row: Row) -> Result<Vec<Member>, String> {
        let mut members = vec![Member {
            id: centre_id.to_owned(),
            type_name: type_name.to_owned(),
            row,
            via: None,
        }];
        let mut seen = BTreeSet::from([centre_id.to_owned()]);
        let mut queue = VecDeque::from([0usize]);
        while let Some(index) = queue.pop_front() {
            let (id, parent_type) = (members[index].id.clone(), members[index].type_name.clone());
            let mut found = Vec::new();
            if parent_type == SUBJECT_TYPE {
                for child in self.subject_parts(&id)? {
                    found.push((SUBJECT_TYPE, PART_OF, child));
                }
            }
            for (child_type, property, referenced) in THREAD_LINKS {
                if referenced != parent_type {
                    continue;
                }
                let linked = rows(&self.query_quality(
                    child_type,
                    None,
                    Some(equals(property, reference_value(&id))),
                )?);
                found.extend(linked.into_iter().map(|row| (child_type, property, row)));
            }
            for (child_type, property, child) in found {
                if seen.insert(child.id.clone()) {
                    queue.push_back(members.len());
                    members.push(Member {
                        id: child.id.clone(),
                        type_name: child_type.to_owned(),
                        row: child,
                        via: Some((id.clone(), property.to_owned())),
                    });
                } else if primary_parent_property(child_type) == Some(property) {
                    // Prefer the thread link (a cause under its failure mode) over a side
                    // link (the same cause under the control that detects it).
                    if let Some(known) = members.iter_mut().find(|member| member.id == child.id) {
                        known.via = Some((id.clone(), property.to_owned()));
                    }
                }
            }
        }
        Ok(members)
    }

    /// Direct parts of a subject, through the `part-of` relation.
    fn subject_parts(&self, id: &str) -> Result<Vec<Row>, String> {
        Ok(rows(&self.query_quality(
            SUBJECT_TYPE,
            Some(TraversalSpec::new(
                TraversalDirection::Inbound,
                1,
                BTreeSet::from([PART_OF.to_owned()]),
            )),
            Some(by_id(id)),
        )?)
        .into_iter()
        .filter(|row| row.traversal.as_ref().is_some_and(|t| t.depth == 1))
        .collect())
    }

    /// The subject a subject is part of, through the `part-of` relation.
    fn subject_parent(&self, id: &str) -> Result<Option<Row>, String> {
        Ok(rows(&self.query_quality(
            SUBJECT_TYPE,
            Some(TraversalSpec::new(
                TraversalDirection::Outbound,
                1,
                BTreeSet::from([PART_OF.to_owned()]),
            )),
            Some(by_id(id)),
        )?)
        .into_iter()
        .find(|row| row.traversal.as_ref().is_some_and(|t| t.depth == 1)))
    }

    /// The path from the top of the structure down to the centre.
    fn thread(
        &self,
        id: &str,
        type_name: &str,
        row: &Row,
        titles: &mut BTreeMap<String, String>,
    ) -> Result<Vec<ThreadStep>, String> {
        let mut steps = Vec::new();
        let (mut id, mut type_name, mut row) = (id.to_owned(), type_name.to_owned(), row.clone());
        let mut seen = BTreeSet::new();
        while seen.insert(id.clone()) {
            steps.push(ThreadStep {
                id: id.clone(),
                title: self.title(&type_name, &row, titles)?,
            });
            let parent = if type_name == SUBJECT_TYPE {
                self.subject_parent(&id)?
                    .map(|parent| (SUBJECT_TYPE.to_owned(), parent))
            } else {
                match primary_parent_property(&type_name).and_then(|property| {
                    let parent_id = row.text(property)?;
                    let parent_type = THREAD_LINKS
                        .iter()
                        .find(|(t, p, _)| *t == type_name && *p == property)
                        .map(|(_, _, referenced)| *referenced)?;
                    Some((parent_type, parent_id))
                }) {
                    Some((parent_type, parent_id)) => Some((
                        parent_type.to_owned(),
                        self.fetch_quality(parent_type, &parent_id)?,
                    )),
                    None => None,
                }
            };
            let Some((parent_type, parent_row)) = parent else {
                break;
            };
            id = parent_row.id.clone();
            type_name = parent_type;
            row = parent_row;
        }
        steps.reverse();
        Ok(steps)
    }

    /// Every object the centre references (up) and every object that references it (down).
    fn context(
        &self,
        id: &str,
        type_name: &str,
        row: &Row,
        members: &[Member],
        titles: &mut BTreeMap<String, String>,
    ) -> Result<Table, String> {
        let mut table_rows = Vec::new();
        let mut push =
            |direction: &str, relation: &str, other_type: &str, other: &Row, title: String| {
                table_rows.push(TableRow {
                    id: other.id.clone(),
                    cells: vec![
                        Cell::text(direction),
                        Cell::text(relation),
                        Cell::Link(other.id.clone()),
                        Cell::text(type_label(other_type)),
                        Cell::text(title),
                    ],
                });
            };
        if type_name == SUBJECT_TYPE {
            if let Some(parent) = self.subject_parent(id)? {
                let title = self.title(SUBJECT_TYPE, &parent, titles)?;
                push("up", PART_OF, SUBJECT_TYPE, &parent, title);
            }
        }
        for (owner, property, referenced) in THREAD_LINKS {
            if owner != type_name {
                continue;
            }
            if let Some(other_id) = row.text(property) {
                let other = self.fetch_object(referenced, &other_id)?;
                let title = self.title(referenced, &other, titles)?;
                push("up", property, referenced, &other, title);
            }
        }
        for member in members {
            if let Some((from, relation)) = &member.via {
                if from == id {
                    let title = self.title(&member.type_name, &member.row, titles)?;
                    push("down", relation, &member.type_name, &member.row, title);
                }
            }
        }
        Ok(Table {
            title: "Context".to_owned(),
            columns: ["Link", "Relation", "Object", "Type", "Title"]
                .map(str::to_owned)
                .to_vec(),
            rows: table_rows,
        })
    }

    /// History entries of the centre and every connected object, up to the point in time
    /// shown: (position, layer, entry).
    fn timeline(&self, ids: &BTreeSet<String>) -> Vec<crate::history::HistoryEntry> {
        let last = self.view_position.unwrap_or(u64::MAX);
        self.history
            .entries()
            .iter()
            .filter(|entry| entry.position <= last && ids.contains(entry.record.id.as_str()))
            .cloned()
            .collect()
    }

    fn history_layer(
        &self,
        title: &str,
        timeline: &[crate::history::HistoryEntry],
        members: &[Member],
    ) -> Page {
        let layer_of_id = members
            .iter()
            .map(|member| (member.id.as_str(), layer_of(&member.type_name)))
            .collect::<BTreeMap<_, _>>();
        let table_rows = timeline
            .iter()
            .map(|entry| TableRow {
                id: entry.record.id.as_str().to_owned(),
                cells: vec![
                    Cell::text(entry.position.to_string()),
                    Cell::text(
                        layer_of_id
                            .get(entry.record.id.as_str())
                            .copied()
                            .unwrap_or_default(),
                    ),
                    Cell::Link(entry.record.id.as_str().to_owned()),
                    Cell::text(type_label(&entry.record.object_type.name)),
                    Cell::text(format!("v{}", entry.record.version.value())),
                    Cell::text(entry.cause.clone()),
                    Cell::text(entry.transaction.clone().unwrap_or_default()),
                ],
            })
            .collect::<Vec<_>>();
        Page {
            charts: Vec::new(),
            id: HISTORY_LAYER.to_owned(),
            title: format!("History of {title}"),
            description:
                "Every recorded state of this object and of what is connected to it, in order"
                    .to_owned(),
            actions: vec![PageAction {
                label: "State at a point".to_owned(),
                command: "workspace <object-id> --as-of=<position>".to_owned(),
            }],
            kpis: Vec::new(),
            tables: vec![Table {
                title: "Timeline".to_owned(),
                columns: [
                    "Pos",
                    "Layer",
                    "Object",
                    "Type",
                    "Version",
                    "Command",
                    "Transaction",
                ]
                .map(str::to_owned)
                .to_vec(),
                rows: table_rows,
            }],
            detail: None,
            findings: Vec::new(),
        }
    }

    fn content_layer(
        &self,
        centre_id: &str,
        centre_title: &str,
        layer: &'static str,
        members: &[Member],
        select: Option<&str>,
        titles: &mut BTreeMap<String, String>,
    ) -> Result<Page, String> {
        let (_, layer_title, types) = LAYERS
            .iter()
            .find(|(id, _, _)| *id == layer)
            .expect("active layer is one of LAYERS");
        let in_layer = members
            .iter()
            .filter(|member| types.contains(&member.type_name.as_str()))
            .collect::<Vec<_>>();
        let mut table_rows = Vec::new();
        for member in &in_layer {
            let title = self.title(&member.type_name, &member.row, titles)?;
            let status = member.row.text("status").unwrap_or_default();
            table_rows.push(TableRow {
                id: member.id.clone(),
                cells: vec![
                    Cell::Link(member.id.clone()),
                    Cell::text(type_label(&member.type_name)),
                    Cell::text(title),
                    Cell::text(summary(
                        &member.type_name,
                        &member.row,
                        self.mode_severity(&member.type_name, &member.row),
                    )),
                    if status.is_empty() {
                        Cell::text("")
                    } else {
                        Cell::pill(status)
                    },
                    Cell::text(
                        member
                            .via
                            .as_ref()
                            .map(|(from, relation)| format!("{relation} {from}"))
                            .unwrap_or_else(|| "(centre)".to_owned()),
                    ),
                ],
            });
        }
        let kpis = types
            .iter()
            .map(|type_name| Kpi {
                label: type_label(type_name),
                value: in_layer
                    .iter()
                    .filter(|member| member.type_name == *type_name)
                    .count()
                    .to_string(),
                foot: "connected".to_owned(),
                tone: Tone::Blue,
            })
            .collect();

        let mut actions = Vec::new();
        let detail = match select {
            None => None,
            Some(selected) => {
                let member = in_layer
                    .iter()
                    .find(|member| member.id == selected)
                    .ok_or_else(|| {
                        format!("{selected} is not in the {layer} layer of {centre_id}")
                    })?;
                if member.id != centre_id {
                    actions.push(PageAction {
                        label: format!("Centre on {selected}"),
                        command: format!("workspace {selected}"),
                    });
                }
                actions.push(PageAction {
                    label: "History".to_owned(),
                    command: format!("show-history {selected}"),
                });
                let mut fields = vec![
                    ("Type".to_owned(), Cell::text(type_label(&member.type_name))),
                    (
                        "Version".to_owned(),
                        Cell::text(
                            member
                                .row
                                .version
                                .map(|version| format!("v{}", version.value()))
                                .unwrap_or_default(),
                        ),
                    ),
                ];
                for name in member.row.fields.keys() {
                    if name.starts_with("meta.") {
                        continue;
                    }
                    if let Some(value) = member.row.text(name) {
                        fields.push((name.clone(), Cell::text(value)));
                    }
                }
                Some(DetailPanel {
                    title: format!(
                        "Inspect {selected} {}",
                        self.title(&member.type_name, &member.row, titles)?
                    ),
                    fields,
                })
            }
        };
        let mut page = Page {
            charts: Vec::new(),
            id: layer.to_owned(),
            title: format!("{layer_title} layer of {centre_title}"),
            description: format!(
                "Objects in this layer connected to {centre_id} down the digital thread"
            ),
            actions,
            kpis,
            tables: vec![Table {
                title: "Objects".to_owned(),
                columns: ["Object", "Type", "Title", "Summary", "Status", "Via"]
                    .map(str::to_owned)
                    .to_vec(),
                rows: table_rows,
            }],
            detail,
            findings: Vec::new(),
        };
        if self.is_asset(centre_id) {
            page.tables.push(self.calibration_table(centre_id)?);
        }
        Ok(page)
    }

    /// The severity of a failure cause's failure mode, read through the Query Engine.
    fn mode_severity(&self, type_name: &str, row: &Row) -> Option<u8> {
        if type_name != FAILURE_CAUSE_TYPE {
            return None;
        }
        let mode = self
            .fetch_quality(FAILURE_MODE_TYPE, &row.text("failure_mode")?)
            .ok()?;
        Some(mode.number("severity").unwrap_or(0.0) as u8)
    }

    /// A short human name for an object, remembered per workspace build.
    pub(super) fn title(
        &self,
        type_name: &str,
        row: &Row,
        titles: &mut BTreeMap<String, String>,
    ) -> Result<String, String> {
        if let Some(known) = titles.get(&row.id) {
            return Ok(known.clone());
        }
        let text = |name: &str| row.text(name).unwrap_or_default();
        let title = match type_name {
            ASSIGNMENT_TYPE => {
                let characteristic =
                    self.fetch_quality(CHARACTERISTIC_TYPE, &text("characteristic"))?;
                let subject = self.fetch_quality(SUBJECT_TYPE, &text("subject"))?;
                format!(
                    "{} @ {}",
                    characteristic.text("name").unwrap_or_default(),
                    subject.text("name").unwrap_or_default()
                )
            }
            DEPENDENCY_TYPE => {
                let from = self.fetch_quality(ASSIGNMENT_TYPE, &text("from"))?;
                let to = self.fetch_quality(ASSIGNMENT_TYPE, &text("to"))?;
                format!(
                    "{} {} {}",
                    self.title(ASSIGNMENT_TYPE, &from, titles)?,
                    text("kind"),
                    self.title(ASSIGNMENT_TYPE, &to, titles)?
                )
            }
            CONTROL_TYPE => text("technique"),
            WRONG_VALUE_TYPE => format!("value {} is wrong: {}", text("value"), text("reason")),
            FAILURE_MODE_TYPE => text("mode"),
            FAILURE_CAUSE_TYPE => text("cause"),
            ACTION_TYPE | EIGHT_D_TYPE => text("title"),
            ANALYSIS_ENTRY_TYPE => format!("{} {}: {}", text("kind"), text("order"), text("text")),
            INSTRUCTION_TYPE => {
                let subject = self.fetch_quality(SUBJECT_TYPE, &text("subject"))?;
                format!(
                    "Work instruction {} rev {}",
                    subject.text("name").unwrap_or_default(),
                    text("revision")
                )
            }
            TRAINING_TYPE => text("person"),
            ASSET_OBJECT_TYPE_NAME => text("identity_label"),
            _ => match crate::registers_model::register_of_type(type_name) {
                Some(register) => text(register.primary),
                None => text("name"),
            },
        };
        titles.insert(row.id.clone(), title.clone());
        Ok(title)
    }
}

fn start_row(row: &Row, type_name: &str) -> TableRow {
    TableRow {
        id: row.id.clone(),
        cells: vec![
            Cell::Link(row.id.clone()),
            Cell::text(type_label(type_name)),
            Cell::text(row.text("name").unwrap_or_default()),
        ],
    }
}

/// The few values that say most about an object of each type.
fn summary(type_name: &str, row: &Row, mode_severity: Option<u8>) -> String {
    let text = |name: &str| row.text(name).unwrap_or_default();
    let rating = |row: &Row, name: &str| row.number(name).unwrap_or(0.0) as u8;
    let joined = |parts: Vec<String>| {
        parts
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(", ")
    };
    match type_name {
        LEVEL_TYPE => format!("rank {}", text("rank")),
        CHARACTERISTIC_TYPE => joined(vec![
            text("kind"),
            text("domain"),
            text("significance"),
            text("unit"),
        ]),
        ASSIGNMENT_TYPE => joined(vec![
            text("role"),
            row.text("requirement")
                .map(|value| format!("requirement {value}"))
                .unwrap_or_default(),
            row.text("value")
                .map(|value| format!("value {value}"))
                .unwrap_or_default(),
            if row.text("ended_at").is_some() {
                "ended".to_owned()
            } else {
                String::new()
            },
        ]),
        DEPENDENCY_TYPE => joined(vec![text("evidence_status"), text("effect_direction")]),
        WRONG_VALUE_TYPE => format!("value no. {}: {}", text("reading"), text("reason")),
        CONTROL_TYPE => joined(vec![
            text("method"),
            format!("n={} {}", text("sample_size"), text("frequency")),
        ]),
        FAILURE_MODE_TYPE => format!("S{} effect: {}", rating(row, "severity"), text("effect")),
        FAILURE_CAUSE_TYPE => {
            let severity = mode_severity;
            let (occurrence, detection) = (rating(row, "occurrence"), rating(row, "detection"));
            match severity {
                Some(severity) => format!(
                    "S{severity} O{occurrence} D{detection}, RPN {}, AP {}",
                    rpn(severity, occurrence, detection),
                    action_priority(severity, occurrence, detection).unwrap_or('?')
                ),
                None => format!("O{occurrence} D{detection}"),
            }
        }
        ACTION_TYPE => joined(vec![text("action_type"), text("responsible"), text("due")]),
        EVIDENCE_TYPE => joined(vec![
            text("kind").replace('_', " "),
            text("result"),
            text("date"),
        ]),
        VALIDATION_TYPE => joined(vec![text("result").replace('_', " "), text("date")]),
        INSTRUCTION_TYPE => format!("revision {}", text("revision")),
        TRAINING_TYPE => joined(vec![text("trained_on"), text("trainer")]),
        EIGHT_D_TYPE => joined(vec![
            format!("owner {}", text("owner")),
            row.text("root_cause")
                .map(|cause| format!("root cause {cause}"))
                .unwrap_or_default(),
        ]),
        ASSET_OBJECT_TYPE_NAME => joined(vec![
            text("asset_class").replace('_', " "),
            text("location"),
            row.text("next_calibration_due")
                .map(|due| format!("calibration due {due}"))
                .unwrap_or_default(),
        ]),
        _ => String::new(),
    }
}

fn action(label: &str, command: String) -> PageAction {
    PageAction {
        label: label.to_owned(),
        command,
    }
}

pub(super) fn choices(values: &[&str]) -> FieldKind {
    FieldKind::Choice(
        values
            .iter()
            .map(|value| ((*value).to_owned(), value.replace('_', " ")))
            .collect(),
    )
}

fn ratings() -> FieldKind {
    FieldKind::Choice((1..=10).map(|n| (n.to_string(), n.to_string())).collect())
}

pub(super) fn field(
    label: &str,
    arg: FieldArg,
    kind: FieldKind,
    default: &str,
    required: bool,
) -> FormArg {
    FormArg::Field(FormField {
        label: label.to_owned(),
        arg,
        kind,
        default: default.to_owned(),
        required,
    })
}

pub(super) fn text_arg(label: &str) -> FormArg {
    field(label, FieldArg::Positional, FieldKind::Text, "", true)
}

pub(super) fn text_opt(label: &str, name: &'static str, required: bool) -> FormArg {
    field(label, FieldArg::Option(name), FieldKind::Text, "", required)
}

pub(super) fn form(label: &str, verb: &str, args: Vec<FormArg>) -> ActionForm {
    ActionForm {
        label: label.to_owned(),
        verb: verb.to_owned(),
        args,
    }
}

pub(super) fn fixed(id: &str) -> FormArg {
    FormArg::Fixed(id.to_owned())
}

/// "Add evidence" for an action or a control.
fn evidence_form(id: &str) -> ActionForm {
    form(
        "Add evidence",
        "add-evidence",
        vec![
            fixed(id),
            text_arg("Title"),
            field(
                "Kind",
                FieldArg::Option("kind"),
                choices(&EVIDENCE_KINDS),
                "test",
                true,
            ),
            field(
                "Result",
                FieldArg::Option("result"),
                choices(&EVIDENCE_RESULTS),
                "pass",
                true,
            ),
            text_opt("Date (YYYY-MM-DD)", "date", true),
            text_opt("Reference", "reference", false),
        ],
    )
}

impl DemoApp {
    /// Objects of one type as (id, "id title") choices, read through the Query Engine.
    pub(super) fn object_choices(
        &self,
        type_name: &str,
        predicate: Option<Predicate>,
    ) -> Result<FieldKind, String> {
        let mut titles = BTreeMap::new();
        let mut pairs = Vec::new();
        for row in rows(&self.query_typed(type_name, predicate)?) {
            let title = self.title(type_name, &row, &mut titles)?;
            pairs.push((row.id.clone(), format!("{} {title}", row.id)));
        }
        Ok(FieldKind::Choice(pairs))
    }

    pub(super) fn level_choices(&self) -> Result<FieldKind, String> {
        let mut pairs = rows(&self.query_quality(LEVEL_TYPE, None, None)?)
            .into_iter()
            .map(|row| {
                let name = row.text("name").unwrap_or_default();
                (row.number("rank").unwrap_or(0.0), name)
            })
            .collect::<Vec<_>>();
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        Ok(FieldKind::Choice(
            pairs
                .into_iter()
                .map(|(_, name)| (name.clone(), name))
                .collect(),
        ))
    }

    /// Forms for what can be created from nothing: levels, top subjects, characteristics.
    pub fn workspace_start_forms(&mut self, at: Option<&str>) -> Result<Vec<ActionForm>, String> {
        self.with_view(at, |app| {
            app.ensure_metadata_registered()?;
            Ok(vec![
                form(
                    "Define a structure level",
                    "define-level",
                    vec![text_arg("Name"), text_arg("Rank")],
                ),
                form(
                    "Add a top subject",
                    "add-subject",
                    vec![
                        text_arg("Name"),
                        field(
                            "Level",
                            FieldArg::Positional,
                            app.level_choices()?,
                            "",
                            true,
                        ),
                    ],
                ),
                form(
                    "Register equipment",
                    "add-equipment",
                    vec![
                        text_arg("Name"),
                        field(
                            "Class",
                            FieldArg::Option("class"),
                            choices(&[
                                "measuring_equipment",
                                "machine",
                                "robot",
                                "tool",
                                "fixture",
                                "generic",
                            ]),
                            "measuring_equipment",
                            true,
                        ),
                        text_opt("Location", "location", true),
                        text_opt("Maker", "maker", true),
                        text_opt("Model", "model", true),
                        text_opt("Serial number", "serial", true),
                        text_opt("Organization", "organization", false),
                        text_opt("Responsible", "responsible", false),
                        text_opt(
                            "Registered at (2026-12-31T08:00:00Z)",
                            "registered-at",
                            true,
                        ),
                        text_opt("Calibrate every (days)", "calibration-every", false),
                        text_opt("Next calibration (YYYY-MM-DD)", "calibration-due", false),
                    ],
                ),
                form(
                    "Define a characteristic",
                    "define-characteristic",
                    vec![
                        text_arg("Name"),
                        field("Kind", FieldArg::Option("kind"), choices(&KINDS), "", true),
                        field(
                            "Value space",
                            FieldArg::Option("value-space"),
                            choices(&VALUE_SPACES),
                            "quantitative",
                            true,
                        ),
                        field(
                            "Domain",
                            FieldArg::Option("domain"),
                            choices(&DOMAINS),
                            "",
                            false,
                        ),
                        field(
                            "Significance",
                            FieldArg::Option("significance"),
                            choices(&SIGNIFICANCES),
                            "",
                            false,
                        ),
                        text_opt("Unit", "unit", false),
                    ],
                ),
            ])
        })
    }

    /// The forms that create or change something from one object, with that object filled
    /// in and every list read through the Query Engine.
    pub(super) fn centre_forms(
        &self,
        id: &str,
        type_name: &str,
        row: &Row,
    ) -> Result<Vec<ActionForm>, String> {
        let mut forms = match type_name {
            LEVEL_TYPE => vec![form(
                "Add a subject at this level",
                "add-subject",
                vec![
                    text_arg("Name"),
                    FormArg::Fixed(row.text("name").unwrap_or_default()),
                ],
            )],
            SUBJECT_TYPE => vec![
                form(
                    "Add a part",
                    "add-subject",
                    vec![
                        text_arg("Name"),
                        field(
                            "Level",
                            FieldArg::Positional,
                            self.level_choices()?,
                            "",
                            true,
                        ),
                        FormArg::Fixed(format!("--parent={id}")),
                    ],
                ),
                form(
                    "Assign a characteristic",
                    "assign-characteristic",
                    vec![
                        field(
                            "Characteristic",
                            FieldArg::Positional,
                            self.object_choices(CHARACTERISTIC_TYPE, None)?,
                            "",
                            true,
                        ),
                        fixed(id),
                        field(
                            "Role",
                            FieldArg::Option("role"),
                            choices(&ROLES),
                            "required",
                            true,
                        ),
                        text_opt("Requirement", "requirement", false),
                    ],
                ),
            ],
            CHARACTERISTIC_TYPE => vec![form(
                "Assign to a subject",
                "assign-characteristic",
                vec![
                    fixed(id),
                    field(
                        "Subject",
                        FieldArg::Positional,
                        self.object_choices(SUBJECT_TYPE, None)?,
                        "",
                        true,
                    ),
                    field(
                        "Role",
                        FieldArg::Option("role"),
                        choices(&ROLES),
                        "required",
                        true,
                    ),
                    text_opt("Requirement", "requirement", false),
                ],
            )],
            ASSIGNMENT_TYPE => vec![
                form(
                    "Record a value",
                    "record-value",
                    vec![
                        fixed(id),
                        text_arg("Value"),
                        field(
                            "Basis",
                            FieldArg::Option("basis"),
                            choices(&BASES),
                            "measured",
                            true,
                        ),
                        text_opt("Reference", "reference", true),
                        text_opt("Assessor", "assessor", false),
                        text_opt("Rationale", "rationale", false),
                        text_opt(
                            "Out of (sample size, when the value is a count)",
                            "of",
                            false,
                        ),
                    ],
                ),
                form(
                    "Add a control",
                    "add-control",
                    vec![
                        fixed(id),
                        field(
                            "Method",
                            FieldArg::Option("method"),
                            choices(&CONTROL_METHODS),
                            "spc_chart",
                            true,
                        ),
                        text_opt("Technique", "technique", true),
                        field(
                            "Sample size",
                            FieldArg::Option("sample"),
                            FieldKind::Text,
                            "1",
                            true,
                        ),
                        text_opt("Frequency", "frequency", true),
                        text_opt("Reaction plan", "reaction", true),
                        field(
                            "Gauge",
                            FieldArg::Option("gauge"),
                            self.object_choices(
                                ASSET_OBJECT_TYPE_NAME,
                                Some(equals(
                                    "asset_class",
                                    PropertyValue::EnumValue("measuring_equipment".to_owned()),
                                )),
                            )?,
                            "",
                            false,
                        ),
                    ],
                ),
                form(
                    "Add a failure mode",
                    "add-failure-mode",
                    vec![
                        fixed(id),
                        text_arg("Failure mode"),
                        text_opt("Effect", "effect", true),
                        field(
                            "Effect level",
                            FieldArg::Option("effect-level"),
                            choices(&EFFECT_LEVELS),
                            "end",
                            true,
                        ),
                        field(
                            "Severity",
                            FieldArg::Option("severity"),
                            ratings(),
                            "",
                            true,
                        ),
                    ],
                ),
                form(
                    "Add a dependency",
                    "add-dependency",
                    vec![
                        fixed(id),
                        field(
                            "Effect on",
                            FieldArg::Positional,
                            self.object_choices(ASSIGNMENT_TYPE, None)?,
                            "",
                            true,
                        ),
                        field(
                            "Kind",
                            FieldArg::Positional,
                            choices(&DEPENDENCY_KINDS),
                            "influences",
                            true,
                        ),
                        field(
                            "Evidence",
                            FieldArg::Option("evidence"),
                            choices(&EVIDENCE_STATUSES),
                            "",
                            false,
                        ),
                        field(
                            "Direction",
                            FieldArg::Option("direction"),
                            choices(&EFFECT_DIRECTIONS),
                            "",
                            false,
                        ),
                        text_opt("Note", "note", false),
                    ],
                ),
                form(
                    "End the assignment",
                    "end-assignment",
                    vec![fixed(id), text_opt("Reason", "reason", true)],
                ),
            ],
            FAILURE_MODE_TYPE => vec![
                form(
                    "Add a cause",
                    "add-failure-cause",
                    vec![
                        fixed(id),
                        text_arg("Cause"),
                        field(
                            "Type",
                            FieldArg::Option("type"),
                            choices(&CAUSE_TYPES),
                            "process",
                            true,
                        ),
                        field(
                            "Occurrence",
                            FieldArg::Option("occurrence"),
                            ratings(),
                            "",
                            true,
                        ),
                        field(
                            "Detection",
                            FieldArg::Option("detection"),
                            ratings(),
                            "",
                            true,
                        ),
                        text_opt("Prevention", "prevention", false),
                        field(
                            "Detection control",
                            FieldArg::Option("detection-control"),
                            self.object_choices(
                                CONTROL_TYPE,
                                row.text("assignment").map(|assignment| {
                                    equals("assignment", reference_value(&assignment))
                                }),
                            )?,
                            "",
                            false,
                        ),
                    ],
                ),
                form(
                    "Open an 8D",
                    "open-8d",
                    vec![
                        fixed(id),
                        text_arg("Title"),
                        text_opt("Owner", "owner", true),
                        text_opt("Team", "team", true),
                    ],
                ),
            ],
            FAILURE_CAUSE_TYPE => vec![
                form(
                    "Add an action",
                    "add-action",
                    vec![
                        fixed(id),
                        text_arg("Title"),
                        field(
                            "Type",
                            FieldArg::Option("type"),
                            choices(&ACTION_TYPES),
                            "process",
                            true,
                        ),
                        text_opt("Responsible", "responsible", true),
                        text_opt("Due (YYYY-MM-DD)", "due", true),
                    ],
                ),
                form(
                    "Re-rate",
                    "rate-failure-cause",
                    vec![
                        fixed(id),
                        field(
                            "Occurrence",
                            FieldArg::Option("occurrence"),
                            ratings(),
                            "",
                            false,
                        ),
                        field(
                            "Detection",
                            FieldArg::Option("detection"),
                            ratings(),
                            "",
                            false,
                        ),
                        field(
                            "Status",
                            FieldArg::Option("status"),
                            choices(&CAUSE_STATUSES),
                            "",
                            false,
                        ),
                    ],
                ),
            ],
            ACTION_TYPE => vec![
                form(
                    "Set status",
                    "set-action-status",
                    vec![
                        fixed(id),
                        field(
                            "Status",
                            FieldArg::Positional,
                            choices(&ACTION_STATUSES),
                            "",
                            true,
                        ),
                    ],
                ),
                evidence_form(id),
                form(
                    "Validate effectiveness",
                    "validate-action",
                    vec![
                        fixed(id),
                        field(
                            "Evidence",
                            FieldArg::Positional,
                            self.object_choices(
                                EVIDENCE_TYPE,
                                Some(equals("action", reference_value(id))),
                            )?,
                            "",
                            true,
                        ),
                        field(
                            "Result",
                            FieldArg::Option("result"),
                            choices(&VALIDATION_RESULTS),
                            "effective",
                            true,
                        ),
                        text_opt("Date (YYYY-MM-DD)", "date", true),
                        text_opt("Note", "note", false),
                    ],
                ),
            ],
            EIGHT_D_TYPE => vec![
                form(
                    "Write a step",
                    "set-8d-step",
                    vec![
                        fixed(id),
                        field("Step", FieldArg::Positional, choices(&STEPS), "", true),
                        text_arg("Text"),
                    ],
                ),
                form(
                    "Add an analysis entry",
                    "add-8d-analysis",
                    vec![
                        fixed(id),
                        field(
                            "Kind",
                            FieldArg::Positional,
                            choices(&ANALYSIS_KINDS),
                            "why",
                            true,
                        ),
                        text_arg("Text"),
                        field(
                            "Gemba check (a why only)",
                            FieldArg::Option("gemba"),
                            FieldKind::Choice(vec![
                                (String::new(), "not checked".to_owned()),
                                ("ok".to_owned(), "OK: not the cause".to_owned()),
                                ("nok".to_owned(), "NOK: the cause is there".to_owned()),
                            ]),
                            "",
                            false,
                        ),
                    ],
                ),
                form(
                    "Name the root cause",
                    "set-8d-root-cause",
                    vec![
                        fixed(id),
                        field(
                            "Root cause",
                            FieldArg::Positional,
                            self.object_choices(
                                FAILURE_CAUSE_TYPE,
                                row.text("failure_mode")
                                    .map(|mode| equals("failure_mode", reference_value(&mode))),
                            )?,
                            "",
                            true,
                        ),
                    ],
                ),
                form("Close the 8D", "close-8d", vec![fixed(id)]),
            ],
            CONTROL_TYPE => vec![
                form(
                    "Name the gauge",
                    "set-control-gauge",
                    vec![
                        fixed(id),
                        field(
                            "Gauge",
                            FieldArg::Positional,
                            self.object_choices(
                                ASSET_OBJECT_TYPE_NAME,
                                Some(equals(
                                    "asset_class",
                                    PropertyValue::EnumValue("measuring_equipment".to_owned()),
                                )),
                            )?,
                            "",
                            true,
                        ),
                    ],
                ),
                evidence_form(id),
            ],
            ASSET_OBJECT_TYPE_NAME => vec![
                form(
                    "Record a calibration",
                    "record-calibration",
                    vec![
                        FormArg::Fixed(format!("--asset-id={id}")),
                        field(
                            "Outcome",
                            FieldArg::Option("outcome"),
                            choices(&["accepted", "rejected"]),
                            "accepted",
                            true,
                        ),
                        text_opt("Performed at (RFC 3339)", "performed-at", true),
                        text_opt("Accepted at (RFC 3339)", "accepted-at", true),
                        text_opt(
                            "Next calibration due (RFC 3339)",
                            "next-calibration-due",
                            true,
                        ),
                        text_opt("Note", "note", false),
                    ],
                ),
                form(
                    "Move in the review process",
                    "transition-asset",
                    vec![
                        fixed(id),
                        field(
                            "To",
                            FieldArg::Positional,
                            choices(&["draft", "under_review", "approved", "rejected"]),
                            "",
                            true,
                        ),
                    ],
                ),
            ],
            _ => Vec::new(),
        };
        if type_name == ASSIGNMENT_TYPE {
            forms.extend(self.measure_form_of(id));
            forms.extend(self.wrong_value_form_of(id));
        }
        Ok(forms)
    }

    /// The context panel of one object at a point in time (`None` for the current state):
    /// properties, relations both ways, the forms it offers, and its recorded states.
    pub fn object_card_at(&mut self, id: &str, at: Option<&str>) -> Result<ObjectCard, String> {
        self.with_view(at, |app| {
            let workspace = app.object_workspace(id, Some(HISTORY_LAYER), None)?;
            let type_name = app.object_type_of(id).unwrap_or_default();
            let row = app.fetch_object(&type_name, id)?;
            let mut properties = row
                .fields
                .keys()
                .filter(|name| !name.starts_with("meta."))
                .filter_map(|name| Some((name.replace('_', " "), Cell::text(row.text(name)?))))
                .collect::<Vec<_>>();
            // What was measured with a gauge, so that the values in question are at hand when
            // the gauge is.
            if row.text("asset_class").as_deref() == Some("measuring_equipment") {
                let through = app
                    .view_position
                    .unwrap_or_else(|| app.history.last_position());
                properties.extend(
                    app.studies_of(id)
                        .into_iter()
                        .map(|(study, what)| (format!("study {study}"), Cell::text(what))),
                );
                let measured = app.measured_with(id, through);
                if !measured.is_empty() {
                    let view = app.load_quality_view()?;
                    properties.extend(measured.into_iter().map(|(assignment, span)| {
                        let of = view.assignment_label(&assignment).replace(['[', ']'], "");
                        (
                            format!("measured {assignment}"),
                            Cell::text(format!("{of}: {span}")),
                        )
                    }));
                }
            }
            let relations = workspace
                .context
                .rows
                .iter()
                .map(|line| {
                    let text = |index: usize| {
                        line.cells
                            .get(index)
                            .map(|cell| match cell {
                                Cell::Text(text) | Cell::Link(text) | Cell::Pill(text, _) => {
                                    text.clone()
                                }
                            })
                            .unwrap_or_default()
                    };
                    RelationLine {
                        direction: text(0),
                        relation: text(1),
                        id: line.id.clone(),
                        object_type: text(3),
                        title: text(4),
                    }
                })
                .collect();
            let history = workspace
                .timeline
                .iter()
                .filter(|event| event.object_id == id)
                .rev()
                .cloned()
                .collect();
            Ok(ObjectCard {
                id: id.to_owned(),
                object_type: workspace.object_type.clone(),
                title: workspace.title.clone(),
                status: row.text("status").map(Cell::pill),
                properties,
                relations,
                actions: workspace.actions,
                history,
            })
        })
    }

    /// Objects whose identity is `text`, or whose texts hold every word of it (upper and lower
    /// case taken as one), read through the Query Engine. A word may be in any of the text
    /// properties of the object.
    pub fn workspace_search(&mut self, text: &str, at: Option<&str>) -> Result<Page, String> {
        let text = text.trim().to_owned();
        if text.is_empty() {
            return Err("type an identity or words to search for".to_owned());
        }
        let words: Vec<String> = text.split_whitespace().map(str::to_owned).collect();
        self.with_view(at, |app| {
            app.ensure_metadata_registered()?;
            let mut titles = BTreeMap::new();
            let mut table_rows = Vec::new();
            let mut seen = BTreeSet::new();
            // The records of the registers are searched by their name too.
            let registers = crate::registers_model::all_registers()
                .map(|register| (register.type_name, register.primary))
                .filter(|(type_name, _)| SEARCH_FIELDS.iter().all(|(known, _)| known != type_name));
            let definitions = crate::scenario::all_quality_definitions()
                .into_iter()
                .chain([crate::asset_model::asset_object_type_definition()])
                .map(|definition| {
                    let texts: Vec<String> = definition
                        .properties
                        .values()
                        .filter(|property| {
                            property.kind == open_eqms_runtime_contracts::PropertyValueKind::Text
                        })
                        .map(|property| property.name.clone())
                        .collect();
                    (definition.type_ref.name.clone(), texts)
                })
                .collect::<BTreeMap<_, _>>();
            for (type_name, title_field) in SEARCH_FIELDS.into_iter().chain(registers) {
                let texts = definitions
                    .get(type_name)
                    .filter(|texts| !texts.is_empty())
                    .cloned()
                    .unwrap_or_else(|| vec![title_field.to_owned()]);
                let every_word = words
                    .iter()
                    .map(|word| {
                        Predicate::Or(
                            texts
                                .iter()
                                .map(|field| Predicate::Contains {
                                    field: field.clone(),
                                    text: word.clone(),
                                })
                                .collect(),
                        )
                    })
                    .collect();
                let predicate = Predicate::Or(vec![by_id(&text), Predicate::And(every_word)]);
                for row in rows(&app.query_typed(type_name, Some(predicate))?) {
                    if !seen.insert(row.id.clone()) {
                        continue;
                    }
                    let title = app.title(type_name, &row, &mut titles)?;
                    let found_in = texts
                        .iter()
                        .filter(|field| {
                            row.text(field).is_some_and(|value| {
                                let value = value.to_lowercase();
                                words
                                    .iter()
                                    .any(|word| value.contains(&word.to_lowercase()))
                            })
                        })
                        .map(|field| field.replace('_', " "))
                        .collect::<Vec<_>>()
                        .join(", ");
                    table_rows.push(TableRow {
                        id: row.id.clone(),
                        cells: vec![
                            Cell::Link(row.id.clone()),
                            Cell::text(type_label(type_name)),
                            Cell::text(title),
                            Cell::text(found_in),
                        ],
                    });
                }
            }
            Ok(Page {
                charts: Vec::new(),
                id: "search".to_owned(),
                title: format!("Search: {text}"),
                description:
                    "The object with this identity, and those whose texts hold every word typed"
                        .to_owned(),
                actions: Vec::new(),
                kpis: Vec::new(),
                tables: vec![Table {
                    title: "Found".to_owned(),
                    columns: ["Object", "Type", "Name", "Found in"]
                        .map(str::to_owned)
                        .to_vec(),
                    rows: table_rows,
                }],
                detail: None,
                findings: Vec::new(),
            })
        })
    }
}

/// The field each type is known by, for search.
const SEARCH_FIELDS: [(&str, &str); 12] = [
    (ASSET_OBJECT_TYPE_NAME, "identity_label"),
    (LEVEL_TYPE, "name"),
    (SUBJECT_TYPE, "name"),
    (CHARACTERISTIC_TYPE, "name"),
    (ASSIGNMENT_TYPE, "requirement"),
    (CONTROL_TYPE, "technique"),
    (FAILURE_MODE_TYPE, "mode"),
    (FAILURE_CAUSE_TYPE, "cause"),
    (ACTION_TYPE, "title"),
    (EIGHT_D_TYPE, "title"),
    (ANALYSIS_ENTRY_TYPE, "text"),
    (TRAINING_TYPE, "person"),
];

const ASSET_SOURCE: &str = "object-runtime.asset";
const ASSET_EVENT_SOURCE: &str = "event-engine.asset-events";

impl DemoApp {
    pub(super) fn is_asset(&self, id: &str) -> bool {
        self.registration_transactions_by_asset
            .contains_key(&ObjectId::new(id))
    }

    /// The type of an object the workspace can show: a quality object or a registered asset.
    pub(super) fn object_type_of(&self, id: &str) -> Option<String> {
        if self.is_asset(id) {
            return Some(ASSET_OBJECT_TYPE_NAME.to_owned());
        }
        self.quality_objects
            .get(&ObjectId::new(id))
            .map(|object| object.type_name.clone())
    }

    pub(super) fn fetch_object(&self, type_name: &str, id: &str) -> Result<Row, String> {
        if type_name == ASSET_OBJECT_TYPE_NAME {
            rows(&self.query_assets_where(Some(by_id(id)))?)
                .into_iter()
                .next()
                .ok_or_else(|| format!("{id} is not a registered asset at this point"))
        } else {
            self.fetch_quality(type_name, id)
        }
    }

    fn query_typed(
        &self,
        type_name: &str,
        predicate: Option<Predicate>,
    ) -> Result<QueryResult, String> {
        if type_name == ASSET_OBJECT_TYPE_NAME {
            self.query_assets_where(predicate)
        } else {
            self.query_quality(type_name, None, predicate)
        }
    }

    /// Registered assets through the Query Engine, authorized record by record by Security,
    /// at the point in time the app is looking at.
    pub(super) fn query_assets_where(
        &self,
        predicate: Option<Predicate>,
    ) -> Result<QueryResult, String> {
        let source = QuerySourceRef::new(ASSET_SOURCE);
        let object_type = asset_object_type_ref();
        let provider = self.in_view(ObjectRuntimeQuerySource::new(
            source.clone(),
            object_type.clone(),
            self.object_runtime.clone(),
        ));
        let authorization = demo_query_security_engine(
            source.as_str(),
            &object_type.name,
            self.registration_transactions_by_asset
                .keys()
                .map(|id| id.as_str().to_owned()),
        )?;
        let mut query = QueryDefinition::new(
            source,
            self.temporal_scope(),
            None,
            PartialResultPolicy::AllowIncomplete,
            PresentationType::RecordSet,
        );
        if let Some(predicate) = predicate {
            query = query.with_predicate(predicate);
        }
        QueryEngine::new()
            .execute_one_shot(
                &provider,
                &authorization,
                QueryExecutionRequest {
                    query,
                    caller_context: QueryCallerPermissionContext::new(DEMO_CALLER_CONTEXT),
                    result_id: QueryResultId::new("demo-query-workspace-assets"),
                    pagination: Pagination::unpaginated(),
                },
            )
            .map_err(|error| error.to_string())
    }

    /// The calibration Events of one asset, read through the Query Engine. Events are read
    /// for the current state only: the Event source has no point-in-time capability.
    fn calibration_table(&self, asset_id: &str) -> Result<Table, String> {
        let mut table = Table {
            title: "Calibrations".to_owned(),
            columns: [
                "Event",
                "Type",
                "Performed",
                "Outcome",
                "Accepted",
                "Next due",
                "Note",
            ]
            .map(str::to_owned)
            .to_vec(),
            rows: Vec::new(),
        };
        if self.view_position.is_some() {
            table.title =
                "Calibrations (shown for the current state only; switch off the past state)"
                    .to_owned();
            return Ok(table);
        }
        let source = QuerySourceRef::new(ASSET_EVENT_SOURCE);
        let provider = EventEngineQuerySource::new(
            source.clone(),
            vec![
                asset_calibration_performed_event_type_ref(),
                asset_calibration_accepted_event_type_ref(),
            ],
            self.event_engine.clone(),
        );
        let authorization = demo_query_security_engine_for_records(
            source.as_str(),
            self.appended_events.iter().cloned(),
        )?;
        let query = QueryDefinition::new(
            source,
            TemporalScope::Current,
            None,
            PartialResultPolicy::AllowIncomplete,
            PresentationType::Timeline,
        )
        .with_predicate(equals("asset_id", reference_value(asset_id)));
        let result = QueryEngine::new()
            .execute_one_shot(
                &provider,
                &authorization,
                QueryExecutionRequest {
                    query,
                    caller_context: QueryCallerPermissionContext::new(DEMO_CALLER_CONTEXT),
                    result_id: QueryResultId::new("demo-query-workspace-calibrations"),
                    pagination: Pagination::unpaginated(),
                },
            )
            .map_err(|error| error.to_string())?;
        for row in rows(&result) {
            let text = |name: &str| row.text(name).unwrap_or_default();
            let outcome = text("outcome");
            let outcome_cell = if outcome.is_empty() {
                Cell::text("")
            } else {
                let tone = if outcome == "accepted" {
                    Tone::Green
                } else {
                    Tone::Red
                };
                Cell::Pill(outcome.clone(), tone)
            };
            table.rows.push(TableRow {
                id: row.id.clone(),
                cells: vec![
                    Cell::text(row.id.clone()),
                    Cell::text(
                        text("meta.event_type")
                            .trim_start_matches("asset.")
                            .replace('_', " "),
                    ),
                    Cell::text(text("performed_at")),
                    outcome_cell,
                    Cell::text(text("accepted_at")),
                    Cell::text(text("next_calibration_due")),
                    Cell::text(text("note")),
                ],
            });
        }
        Ok(table)
    }
}
