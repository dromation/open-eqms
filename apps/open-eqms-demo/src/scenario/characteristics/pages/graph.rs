//! The relationship graph: one record, what names it or is named by it, and so on up to three
//! steps, as boxes in columns. Nothing is built in about which types connect: every property
//! that refers to another record is a line.

use super::super::*;
use super::field;
use crate::asset_model::ASSET_OBJECT_TYPE_NAME;
use crate::view_model::{
    Cell, Chart, Graph, GraphNode, Kpi, Page, PageAction, Table, TableRow, Tone,
};
use std::collections::BTreeSet;

/// How far from the centre, how many boxes and how many in one column are drawn.
const STEPS: usize = 3;
const BOXES: usize = 36;
const IN_COLUMN: usize = 12;

fn kind_of(type_name: &str) -> String {
    type_name
        .rsplit('.')
        .next()
        .unwrap_or(type_name)
        .replace('_', " ")
}

fn tone_of(type_name: &str) -> Tone {
    let has = |word: &str| type_name.contains(word);
    if has("failure") || has("claim") || has("downtime") || has("eight_d") {
        Tone::Red
    } else if has("control") || has("action") || has("evidence") {
        Tone::Green
    } else if has("dependency") || has("risk") {
        Tone::Orange
    } else {
        Tone::Blue
    }
}

impl DemoApp {
    pub(super) fn page_graph(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let types = self
            .quality_objects
            .values()
            .map(|object| object.type_name.clone())
            .collect::<BTreeSet<_>>();
        let mut records = BTreeMap::<String, (String, Row)>::new();
        for type_name in &types {
            for row in rows(&self.query_quality(type_name, None, None)?) {
                records.insert(row.id.clone(), (type_name.clone(), row));
            }
        }
        let mut links = BTreeSet::<(String, String)>::new();
        let mut equipment = BTreeSet::new();
        for (id, (_, row)) in &records {
            for (name, value) in &row.fields {
                let PropertyValue::Reference(target) = value else {
                    continue;
                };
                let target = target.as_str().to_owned();
                if name.starts_with("meta.") || target == *id {
                    continue;
                }
                if !records.contains_key(&target) {
                    if !self.is_asset(&target) {
                        continue;
                    }
                    equipment.insert(target.clone());
                }
                links.insert((id.clone(), target));
            }
        }
        for id in equipment {
            if let Ok(row) = self.fetch_object(ASSET_OBJECT_TYPE_NAME, &id) {
                records.insert(id, (ASSET_OBJECT_TYPE_NAME.to_owned(), row));
            }
        }
        links.retain(|(from, to)| records.contains_key(from) && records.contains_key(to));
        let mut near = BTreeMap::<&str, BTreeSet<&str>>::new();
        for (from, to) in &links {
            near.entry(from).or_default().insert(to);
            near.entry(to).or_default().insert(from);
        }

        let mut page = Page {
            id: "graph".to_owned(),
            title: "Relationship graph".to_owned(),
            description: "A record and what names it or is named by it, up to three steps. \
                          Click a box or a row to move the centre there."
                .to_owned(),
            actions: Vec::new(),
            kpis: Vec::new(),
            charts: Vec::new(),
            tables: Vec::new(),
            detail: None,
            findings: Vec::new(),
        };
        let first_of = |type_name: &str| {
            records
                .iter()
                .find(|(id, (found, _))| found == type_name && near.contains_key(id.as_str()))
                .map(|(id, _)| id.as_str())
        };
        let centre = match select {
            Some(id) if records.contains_key(id) => Some(id),
            Some(id) => return Err(format!("{id} is not a record")),
            None => first_of(ASSIGNMENT_TYPE)
                .or_else(|| first_of(SUBJECT_TYPE))
                .or_else(|| near.keys().next().copied()),
        };
        let Some(centre) = centre else {
            page.findings.push(crate::view_model::Finding {
                title: "nothing to draw yet".to_owned(),
                items: vec![
                    "the graph appears with the first records that refer to each other".to_owned(),
                ],
            });
            return Ok(page);
        };

        // Outwards from the centre, a column for each step.
        let mut columns = vec![vec![centre]];
        let mut placed = BTreeSet::from([centre]);
        let mut left_out = 0;
        for step in 0..STEPS {
            let mut next = Vec::new();
            for id in &columns[step] {
                for other in near.get(id).into_iter().flatten() {
                    if placed.contains(other) {
                        continue;
                    }
                    if next.len() == IN_COLUMN || placed.len() == BOXES {
                        left_out += 1;
                        continue;
                    }
                    placed.insert(*other);
                    next.push(*other);
                }
            }
            if next.is_empty() {
                break;
            }
            columns.push(next);
        }

        let mut titles = BTreeMap::new();
        let mut nodes = Vec::new();
        let mut table_rows = Vec::new();
        for (column, ids) in columns.iter().enumerate() {
            for (row_at, id) in ids.iter().enumerate() {
                let (type_name, row) = &records[*id];
                let mut title = self.title(type_name, row, &mut titles).unwrap_or_default();
                if title.is_empty() {
                    title = ["title", "name", "code", "label", "description", "date"]
                        .iter()
                        .map(|name| field(Some(row), name))
                        .find(|text| !text.is_empty())
                        .unwrap_or_else(|| kind_of(type_name));
                }
                nodes.push(GraphNode {
                    id: (*id).to_owned(),
                    title: title.clone(),
                    kind: kind_of(type_name),
                    column,
                    row: row_at,
                    tone: tone_of(type_name),
                });
                table_rows.push(TableRow {
                    id: (*id).to_owned(),
                    cells: vec![
                        Cell::Link((*id).to_owned()),
                        Cell::text(kind_of(type_name)),
                        Cell::text(title),
                        Cell::text(column.to_string()),
                    ],
                });
            }
        }
        let at = nodes
            .iter()
            .enumerate()
            .map(|(index, node)| (node.id.as_str(), index))
            .collect::<BTreeMap<_, _>>();
        let edges = links
            .iter()
            .filter_map(|(from, to)| Some((*at.get(from.as_str())?, *at.get(to.as_str())?)))
            .collect::<Vec<_>>();
        let kpi = |label: &str, value: usize, foot: &str| Kpi {
            label: label.to_owned(),
            value: value.to_string(),
            foot: foot.to_owned(),
            tone: Tone::Blue,
        };
        page.kpis = vec![
            kpi("Records", nodes.len(), "in the picture"),
            kpi("Links", edges.len(), "between them"),
        ];
        if left_out > 0 {
            page.kpis
                .push(kpi("Not drawn", left_out, "move the centre to see them"));
        }
        if records[centre].0 == ASSIGNMENT_TYPE {
            page.actions.push(PageAction {
                label: "Prediction".to_owned(),
                command: format!("page predictions --select={centre}"),
            });
        }
        page.charts = vec![Chart {
            title: format!("Around {} {}", centre, nodes[0].title),
            points: Vec::new(),
            lines: Vec::new(),
            flagged: Vec::new(),
            bars: Vec::new(),
            labels: Vec::new(),
            forecast: Vec::new(),
            graph: Some(Graph {
                nodes,
                edges,
                shape: crate::view_model::GraphShape::Columns,
            }),
            across: Vec::new(),
        }];
        page.tables = vec![Table {
            title: "Records in the graph".to_owned(),
            columns: ["ID", "Type", "Name", "Steps from the centre"]
                .map(str::to_owned)
                .to_vec(),
            rows: table_rows,
        }];
        Ok(page)
    }
}
