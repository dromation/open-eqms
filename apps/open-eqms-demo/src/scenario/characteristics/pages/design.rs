//! Drawings, the Design BOM (product BOM) and the Process BOM of operations.

use super::super::*;
use super::operations::{action, count, kpi, table};
use super::{field, rows};
use crate::design_model::{DESIGN_BOM_TYPE, DRAWING_TYPE, PROCESS_BOM_TYPE};
use crate::view_model::TableRow;
use crate::view_model::{Cell, DetailPanel, Finding, Page, Tone};

fn quantity(row: &Row) -> String {
    format!(
        "{} {}",
        count(row.number("quantity").unwrap_or(0.0)),
        field(Some(row), "unit")
    )
}

fn drawing_label(drawings: &[Row], id: &str) -> String {
    drawings
        .iter()
        .find(|row| row.id == id)
        .map(|row| {
            format!(
                "{} rev {}",
                field(Some(row), "number"),
                field(Some(row), "revision")
            )
        })
        .unwrap_or_default()
}

/// The items of one product in the order of the tree, with the level of each written 1, 1.1, 1.2.
fn tree(items: &[&Row]) -> Vec<(String, Row)> {
    fn walk(items: &[&Row], parent: Option<&str>, prefix: &str, out: &mut Vec<(String, Row)>) {
        let mut children = items
            .iter()
            .filter(|item| item.text("parent").as_deref() == parent)
            .collect::<Vec<_>>();
        children.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        for (index, child) in children.into_iter().enumerate() {
            let level = if prefix.is_empty() {
                (index + 1).to_string()
            } else {
                format!("{prefix}.{}", index + 1)
            };
            out.push((level.clone(), (**child).clone()));
            walk(items, Some(child.id.as_str()), &level, out);
        }
    }
    let mut out = Vec::new();
    walk(items, None, "", &mut out);
    out
}

impl DemoApp {
    pub fn page_drawings(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut drawings = rows(&self.query_quality(DRAWING_TYPE, None, None)?);
        drawings.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let items = rows(&self.query_quality(DESIGN_BOM_TYPE, None, None)?);
        let count = |status: &str| {
            drawings
                .iter()
                .filter(|row| field(Some(row), "status") == status)
                .count()
        };
        let in_bom = |id: &str| {
            items
                .iter()
                .any(|item| item.text("drawing").as_deref() == Some(id))
        };
        let table_rows = drawings
            .iter()
            .map(|row| TableRow {
                id: row.id.clone(),
                cells: vec![
                    Cell::Link(row.id.clone()),
                    Cell::text(field(Some(row), "number")),
                    Cell::text(field(Some(row), "title")),
                    Cell::text(field(Some(row), "product")),
                    Cell::text(field(Some(row), "revision")),
                    Cell::text(field(Some(row), "kind")),
                    Cell::pill(field(Some(row), "status")),
                    Cell::text(if in_bom(&row.id) {
                        "in the product BOM"
                    } else {
                        ""
                    }),
                ],
            })
            .collect::<Vec<_>>();
        let detail = match select.or_else(|| drawings.first().map(|row| row.id.as_str())) {
            Some(id) => {
                let row = drawings
                    .iter()
                    .find(|row| row.id == id)
                    .ok_or_else(|| format!("{id} is not a drawing"))?;
                Some(DetailPanel {
                    title: format!("Drawing {id}"),
                    fields: vec![
                        ("Number".to_owned(), Cell::text(field(Some(row), "number"))),
                        ("Title".to_owned(), Cell::text(field(Some(row), "title"))),
                        (
                            "Product".to_owned(),
                            Cell::text(field(Some(row), "product")),
                        ),
                        (
                            "Revision".to_owned(),
                            Cell::text(field(Some(row), "revision")),
                        ),
                        ("Kind".to_owned(), Cell::text(field(Some(row), "kind"))),
                        ("Status".to_owned(), Cell::pill(field(Some(row), "status"))),
                        ("File".to_owned(), Cell::text(field(Some(row), "file"))),
                        (
                            "Product BOM items".to_owned(),
                            Cell::text(
                                items
                                    .iter()
                                    .filter(|item| item.text("drawing").as_deref() == Some(id))
                                    .map(|item| item.id.clone())
                                    .collect::<Vec<_>>()
                                    .join(", "),
                            ),
                        ),
                    ],
                })
            }
            None => None,
        };
        let mut page = Page {
            id: "drawings".to_owned(),
            title: "Drawings & design records".to_owned(),
            description: "The drawings of the products, their revision and release, and the product BOM they start.".to_owned(),
            actions: vec![
                action("New drawing", "add-drawing"),
                action("Drawing status", "set-drawing-status"),
                action("New BOM item", "add-bom-item"),
            ],
            kpis: vec![
                kpi("Drawings", drawings.len(), "all revisions", Tone::Blue),
                kpi("Released", count("released"), "in use", Tone::Green),
                kpi("Draft", count("draft"), "not released", Tone::Orange),
                kpi("Obsolete", count("obsolete"), "replaced", Tone::Blue),
            ],
            charts: Vec::new(),
            tables: vec![table(
                "Drawings",
                &["ID", "Number", "Title", "Product", "Rev", "Kind", "Status", "BOM"],
                table_rows,
            )],
            detail,
            findings: Vec::new(),
        };
        if drawings.is_empty() {
            page.findings.push(Finding {
                title: "no drawing yet: use New drawing (it can start the product BOM too)"
                    .to_owned(),
                items: Vec::new(),
            });
        }
        let without_bom = drawings
            .iter()
            .filter(|row| field(Some(row), "status") == "released")
            .filter(|row| {
                let product = field(Some(row), "product");
                !items
                    .iter()
                    .any(|item| field(Some(item), "product") == product)
            })
            .map(|row| {
                format!(
                    "{} {} ({})",
                    row.id,
                    field(Some(row), "number"),
                    field(Some(row), "product")
                )
            })
            .collect::<Vec<_>>();
        if !without_bom.is_empty() {
            page.findings.push(Finding {
                title: "released drawings of a product that has no product BOM".to_owned(),
                items: without_bom,
            });
        }
        Ok(page)
    }

    pub fn page_design_bom(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let items = rows(&self.query_quality(DESIGN_BOM_TYPE, None, None)?);
        let drawings = rows(&self.query_quality(DRAWING_TYPE, None, None)?);
        let mut products = items
            .iter()
            .map(|item| field(Some(item), "product"))
            .collect::<Vec<_>>();
        products.sort();
        products.dedup();
        let mut tables = Vec::new();
        for product in &products {
            let of_product = items
                .iter()
                .filter(|item| field(Some(item), "product") == *product)
                .collect::<Vec<_>>();
            tables.push(table(
                &format!("Product BOM of {product}"),
                &["ID", "Level", "Part", "Description", "Quantity", "Drawing"],
                tree(&of_product)
                    .into_iter()
                    .map(|(level, item)| TableRow {
                        id: item.id.clone(),
                        cells: vec![
                            Cell::Link(item.id.clone()),
                            Cell::text(level),
                            Cell::text(field(Some(&item), "part")),
                            Cell::text(field(Some(&item), "description")),
                            Cell::text(quantity(&item)),
                            Cell::text(drawing_label(&drawings, &field(Some(&item), "drawing"))),
                        ],
                    })
                    .collect(),
            ));
        }
        let detail = match select.or_else(|| items.first().map(|item| item.id.as_str())) {
            Some(id) => {
                let item = items
                    .iter()
                    .find(|item| item.id == id)
                    .ok_or_else(|| format!("{id} is not an item of a product BOM"))?;
                let parent = field(Some(item), "parent");
                Some(DetailPanel {
                    title: format!("BOM item {id}"),
                    fields: vec![
                        (
                            "Product".to_owned(),
                            Cell::text(field(Some(item), "product")),
                        ),
                        ("Part".to_owned(), Cell::text(field(Some(item), "part"))),
                        (
                            "Description".to_owned(),
                            Cell::text(field(Some(item), "description")),
                        ),
                        ("Quantity".to_owned(), Cell::text(quantity(item))),
                        (
                            "Part of".to_owned(),
                            Cell::text(if parent.is_empty() {
                                "the product itself".to_owned()
                            } else {
                                parent
                            }),
                        ),
                        (
                            "Drawing".to_owned(),
                            Cell::text(drawing_label(&drawings, &field(Some(item), "drawing"))),
                        ),
                    ],
                })
            }
            None => None,
        };
        let top = items
            .iter()
            .filter(|item| item.text("parent").is_none())
            .count();
        let mut page = Page {
            id: "designbom".to_owned(),
            title: "Design BOM / EBOM".to_owned(),
            description: "The product BOM of a design: what a product is made of, item by item, with the drawing of each. The Process BOM of operations is drawn from it.".to_owned(),
            actions: vec![
                action("New BOM item", "add-bom-item"),
                action("New drawing", "add-drawing"),
            ],
            kpis: vec![
                kpi("Products", top, "with a product BOM", Tone::Blue),
                kpi("Items", items.len(), "all products", Tone::Blue),
                kpi(
                    "With a drawing",
                    items.iter().filter(|item| item.text("drawing").is_some()).count(),
                    "items",
                    Tone::Green,
                ),
            ],
            charts: Vec::new(),
            tables,
            detail,
            findings: Vec::new(),
        };
        if items.is_empty() {
            page.findings.push(Finding {
                title: "no product BOM yet: use New drawing with the BOM option, or New BOM item"
                    .to_owned(),
                items: Vec::new(),
            });
        }
        let obsolete = items
            .iter()
            .filter(|item| {
                item.text("drawing").is_some_and(|id| {
                    drawings
                        .iter()
                        .any(|row| row.id == id && field(Some(row), "status") == "obsolete")
                })
            })
            .map(|item| {
                format!(
                    "{} {} (drawing {})",
                    item.id,
                    field(Some(item), "part"),
                    drawing_label(&drawings, &field(Some(item), "drawing"))
                )
            })
            .collect::<Vec<_>>();
        if !obsolete.is_empty() {
            page.findings.push(Finding {
                title: "items whose drawing is obsolete".to_owned(),
                items: obsolete,
            });
        }
        let undrawn = items
            .iter()
            .filter(|item| item.text("drawing").is_none())
            .map(|item| {
                format!(
                    "{} {} ({})",
                    item.id,
                    field(Some(item), "part"),
                    field(Some(item), "product")
                )
            })
            .collect::<Vec<_>>();
        if !undrawn.is_empty() {
            page.findings.push(Finding {
                title: "items with no drawing".to_owned(),
                items: undrawn,
            });
        }
        Ok(page)
    }

    pub fn page_process_bom(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut process = rows(&self.query_quality(PROCESS_BOM_TYPE, None, None)?);
        process.sort_by(|a, b| {
            (
                field(Some(a), "product"),
                field(Some(a), "operation"),
                a.id.clone(),
            )
                .cmp(&(
                    field(Some(b), "product"),
                    field(Some(b), "operation"),
                    b.id.clone(),
                ))
        });
        let design = rows(&self.query_quality(DESIGN_BOM_TYPE, None, None)?);
        let table_rows = process
            .iter()
            .map(|row| TableRow {
                id: row.id.clone(),
                cells: vec![
                    Cell::Link(row.id.clone()),
                    Cell::text(field(Some(row), "product")),
                    Cell::text(field(Some(row), "operation")),
                    Cell::text(field(Some(row), "item")),
                    Cell::text(field(Some(row), "description")),
                    Cell::text(quantity(row)),
                    row.text("source")
                        .map_or_else(|| Cell::text("not from the design"), Cell::Link),
                ],
            })
            .collect::<Vec<_>>();
        let detail = match select.or_else(|| process.first().map(|row| row.id.as_str())) {
            Some(id) => {
                let row = process
                    .iter()
                    .find(|row| row.id == id)
                    .ok_or_else(|| format!("{id} is not an item of a Process BOM"))?;
                let source = row
                    .text("source")
                    .and_then(|source| design.iter().find(|item| item.id == source));
                Some(DetailPanel {
                    title: format!("Process BOM item {id}"),
                    fields: vec![
                        (
                            "Product".to_owned(),
                            Cell::text(field(Some(row), "product")),
                        ),
                        (
                            "Operation".to_owned(),
                            Cell::text(field(Some(row), "operation")),
                        ),
                        ("Item".to_owned(), Cell::text(field(Some(row), "item"))),
                        ("Quantity".to_owned(), Cell::text(quantity(row))),
                        (
                            "Product BOM".to_owned(),
                            Cell::text(match source {
                                Some(item) => format!("{} x{}", item.id, quantity(item)),
                                None => "not from the product BOM".to_owned(),
                            }),
                        ),
                    ],
                })
            }
            None => None,
        };
        let from_design = process
            .iter()
            .filter(|row| row.text("source").is_some())
            .count();
        let mut page = Page {
            id: "productionbom".to_owned(),
            title: "Process BOM".to_owned(),
            description: "What each operation of the process consumes for a product, drawn from the product BOM of the design.".to_owned(),
            actions: vec![
                action("New Process BOM item", "add-process-bom-item"),
                action("Derive Process BOM", "derive-process-bom"),
            ],
            kpis: vec![
                kpi("Items", process.len(), "in the Process BOM", Tone::Blue),
                kpi("From the product BOM", from_design, "traced to the design", Tone::Green),
                kpi("Not from the design", process.len() - from_design, "added in operations", Tone::Orange),
            ],
            charts: Vec::new(),
            tables: vec![table(
                "Process BOM",
                &["ID", "Product", "Operation", "Item", "Description", "Quantity", "Product BOM"],
                table_rows,
            )],
            detail,
            findings: Vec::new(),
        };
        if process.is_empty() {
            page.findings.push(Finding {
                title: "no Process BOM yet: use Derive Process BOM from a product BOM, or New Process BOM item".to_owned(),
                items: Vec::new(),
            });
        }
        // The parts of a product BOM that no operation uses yet, and a quantity that was changed.
        let used = process
            .iter()
            .filter_map(|row| row.text("source"))
            .collect::<Vec<_>>();
        let missing = design
            .iter()
            .filter(|item| {
                item.text("parent").is_some()
                    && !design
                        .iter()
                        .any(|other| other.text("parent").as_deref() == Some(item.id.as_str()))
                    && !used.contains(&item.id)
            })
            .map(|item| {
                format!(
                    "{} {} ({})",
                    item.id,
                    field(Some(item), "part"),
                    field(Some(item), "product")
                )
            })
            .collect::<Vec<_>>();
        if !missing.is_empty() {
            page.findings.push(Finding {
                title: "parts of the product BOM that no operation uses yet".to_owned(),
                items: missing,
            });
        }
        let changed = process
            .iter()
            .filter_map(|row| {
                let item = design
                    .iter()
                    .find(|item| Some(item.id.clone()) == row.text("source"))?;
                (item.number("quantity") != row.number("quantity")).then(|| {
                    format!(
                        "{} at {}: {} against {} in the product BOM {}",
                        field(Some(row), "item"),
                        field(Some(row), "operation"),
                        quantity(row),
                        quantity(item),
                        item.id
                    )
                })
            })
            .collect::<Vec<_>>();
        if !changed.is_empty() {
            page.findings.push(Finding {
                title: "quantities that differ from the product BOM".to_owned(),
                items: changed,
            });
        }
        Ok(page)
    }
}
