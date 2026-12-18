//! Drawings, the Design BOM (product BOM) and the Process BOM (demo content, `design_model`).

use super::workspace::{field, fixed, form, text_arg, text_opt};
use super::*;
use crate::design_model::{
    DESIGN_BOM_TYPE, DRAWING_KINDS, DRAWING_STATUSES, DRAWING_TYPE, PROCESS_BOM_TYPE,
};
use crate::view_model::{ActionForm, FieldArg, FieldKind};

fn val(row: &Row, name: &str) -> String {
    row.text(name).unwrap_or_default()
}

fn choices(values: &[&str]) -> Vec<(String, String)> {
    values
        .iter()
        .map(|value| ((*value).to_owned(), (*value).to_owned()))
        .collect()
}

fn quantity_of(text: &str) -> Result<f64, String> {
    text.parse::<f64>()
        .ok()
        .filter(|quantity| *quantity > 0.0 && quantity.is_finite())
        .ok_or_else(|| format!("the quantity must be a number above 0, got {text}"))
}

impl DemoApp {
    /// The form of the buttons of the design and process BOM pages, or `None` for another button.
    pub fn design_form(
        &mut self,
        select: Option<&str>,
        button: &str,
    ) -> Result<Option<ActionForm>, String> {
        match button {
            "New drawing" => Ok(Some(form(
                "New drawing",
                "add-drawing",
                vec![
                    text_arg("Drawing number"),
                    text_opt("Title", "title", true),
                    text_opt("Product", "product", true),
                    text_opt("Revision", "revision", false),
                    field(
                        "Kind",
                        FieldArg::Option("kind"),
                        FieldKind::Choice(choices(&DRAWING_KINDS)),
                        "part",
                        true,
                    ),
                    text_opt("File or address", "file", false),
                    field(
                        "Also start the product BOM from it",
                        FieldArg::Option("bom"),
                        FieldKind::Choice(choices(&["no", "yes"])),
                        "no",
                        true,
                    ),
                ],
            ))),
            "Drawing status" => {
                let all = rows(&self.query_quality(DRAWING_TYPE, None, None)?);
                let id = select
                    .filter(|id| all.iter().any(|row| row.id == *id))
                    .or_else(|| all.first().map(|row| row.id.as_str()))
                    .ok_or("There is no drawing yet")?
                    .to_owned();
                Ok(Some(form(
                    &format!("Status of drawing {id}"),
                    "set-drawing-status",
                    vec![
                        fixed(&id),
                        field(
                            "Status",
                            FieldArg::Positional,
                            FieldKind::Choice(choices(&DRAWING_STATUSES)),
                            "released",
                            true,
                        ),
                    ],
                )))
            }
            "New BOM item" => {
                let items = rows(&self.query_quality(DESIGN_BOM_TYPE, None, None)?);
                let parents = items
                    .iter()
                    .map(|item| {
                        (
                            item.id.clone(),
                            format!(
                                "{} {} ({})",
                                item.id,
                                val(item, "part"),
                                val(item, "product")
                            ),
                        )
                    })
                    .collect::<Vec<_>>();
                let drawings = rows(&self.query_quality(DRAWING_TYPE, None, None)?)
                    .iter()
                    .map(|drawing| {
                        (
                            drawing.id.clone(),
                            format!("{} {}", val(drawing, "number"), val(drawing, "title")),
                        )
                    })
                    .collect::<Vec<_>>();
                let mut fields = vec![
                    text_arg("Product"),
                    text_opt("Part number", "part", true),
                    text_opt("Description", "description", true),
                    text_opt("Quantity", "quantity", true),
                    text_opt("Unit", "unit", false),
                ];
                if !parents.is_empty() {
                    fields.push(field(
                        "Part of (empty for the product itself)",
                        FieldArg::Option("parent"),
                        FieldKind::Choice(parents),
                        "",
                        false,
                    ));
                }
                if !drawings.is_empty() {
                    fields.push(field(
                        "Drawing",
                        FieldArg::Option("drawing"),
                        FieldKind::Choice(drawings),
                        "",
                        false,
                    ));
                }
                Ok(Some(form(
                    "New item of the product BOM",
                    "add-bom-item",
                    fields,
                )))
            }
            "New Process BOM item" => Ok(Some(form(
                "New item of the Process BOM",
                "add-process-bom-item",
                vec![
                    text_arg("Product"),
                    text_opt("Operation", "operation", true),
                    text_opt("Item (part or material)", "item", true),
                    text_opt("Quantity per product", "quantity", true),
                    text_opt("Unit", "unit", false),
                    text_opt("From product BOM item (id)", "from", false),
                ],
            ))),
            "Derive Process BOM" => Ok(Some(form(
                "Derive the Process BOM from the product BOM",
                "derive-process-bom",
                vec![
                    text_arg("Product"),
                    text_opt("Operation", "operation", true),
                ],
            ))),
            _ => Ok(None),
        }
    }

    pub(in crate::scenario) fn add_drawing_inner(
        &mut self,
        number: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let number = number.trim();
        if number.is_empty() {
            return Err("the drawing number must not be empty".to_owned());
        }
        let options = options(
            args,
            &["title", "product", "revision", "kind", "file", "bom"],
        )?;
        let required = |name: &str| {
            options
                .get(name)
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
                .ok_or(format!("--{name} is required"))
        };
        let title = required("title")?;
        let product = required("product")?;
        let revision = options.get("revision").map_or("A", |r| r.trim());
        let revision = if revision.is_empty() { "A" } else { revision };
        let kind = options.get("kind").map_or("part", String::as_str);
        if !DRAWING_KINDS.contains(&kind) {
            return Err(format!(
                "--kind must be one of {}, got {kind}",
                DRAWING_KINDS.join(", ")
            ));
        }
        let bom = options.get("bom").map_or("no", String::as_str);
        if !["yes", "no"].contains(&bom) {
            return Err(format!("--bom must be yes or no, got {bom}"));
        }
        let existing = rows(&self.query_quality(DRAWING_TYPE, None, None)?);
        if let Some(same) = existing.iter().find(|row| {
            val(row, "number").eq_ignore_ascii_case(number)
                && val(row, "revision").eq_ignore_ascii_case(revision)
        }) {
            return Err(format!(
                "drawing {number} revision {revision} already exists: {}",
                same.id
            ));
        }
        // The product BOM starts from the drawing: checked before anything is written.
        if bom == "yes" {
            let items = rows(&self.query_quality(DESIGN_BOM_TYPE, None, None)?);
            if items
                .iter()
                .any(|item| val(item, "product") == product && item.text("parent").is_none())
            {
                return Err(format!(
                    "{product} already has a product BOM: add items to it instead"
                ));
            }
        }
        let mut properties = BTreeMap::from([
            ("number".to_owned(), text_value(number)),
            ("title".to_owned(), text_value(&title)),
            ("product".to_owned(), text_value(&product)),
            ("revision".to_owned(), text_value(revision)),
            ("kind".to_owned(), PropertyValue::EnumValue(kind.to_owned())),
            (
                "status".to_owned(),
                PropertyValue::EnumValue("draft".to_owned()),
            ),
        ]);
        if let Some(file) = options.get("file").filter(|file| !file.trim().is_empty()) {
            properties.insert("file".to_owned(), text_value(file.trim()));
        }
        let id = self.create_quality_object(
            DRAWING_TYPE,
            properties,
            BTreeSet::new(),
            format!("drawing {number}"),
        )?;
        let mut said =
            format!("created {DRAWING_TYPE} {id}: {number} {title} (revision {revision})");
        if bom == "yes" {
            let item = self.create_quality_object(
                DESIGN_BOM_TYPE,
                BTreeMap::from([
                    ("product".to_owned(), text_value(&product)),
                    ("part".to_owned(), text_value(&product)),
                    ("description".to_owned(), text_value(&title)),
                    ("quantity".to_owned(), PropertyValue::Number(1.0)),
                    ("unit".to_owned(), text_value("pcs")),
                    ("drawing".to_owned(), reference_value(id.as_str())),
                ]),
                BTreeSet::new(),
                format!("product BOM of {product}"),
            )?;
            said.push_str(&format!(
                "; started the product BOM of {product} with {item}"
            ));
        }
        Ok(said)
    }

    pub(in crate::scenario) fn set_drawing_status_inner(
        &mut self,
        drawing_id: &str,
        status: &str,
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let row = self
            .fetch_quality(DRAWING_TYPE, drawing_id)
            .map_err(|_| format!("{drawing_id} is not a drawing"))?;
        if !DRAWING_STATUSES.contains(&status) {
            return Err(format!(
                "the status must be one of {}, got {status}",
                DRAWING_STATUSES.join(", ")
            ));
        }
        let old = val(&row, "status");
        if old == status {
            return Err(format!("{drawing_id} is already {status}"));
        }
        if status == "released" && old == "obsolete" {
            return Err(format!(
                "{drawing_id} is obsolete: add a new revision instead"
            ));
        }
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            "status".to_owned(),
            PropertyChange::Set(PropertyValue::EnumValue(status.to_owned())),
        );
        self.update_quality_object(
            &ObjectId::new(drawing_id),
            changes,
            "design.drawing.status",
            format!("status={old}"),
            format!("status={status}"),
        )?;
        Ok(format!("{drawing_id}: {old} > {status}"))
    }

    pub(in crate::scenario) fn add_bom_item_inner(
        &mut self,
        product: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let product = product.trim();
        if product.is_empty() {
            return Err("the product must not be empty".to_owned());
        }
        let options = options(
            args,
            &[
                "part",
                "description",
                "quantity",
                "unit",
                "parent",
                "drawing",
            ],
        )?;
        let required = |name: &str| {
            options
                .get(name)
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
                .ok_or(format!("--{name} is required"))
        };
        let part = required("part")?;
        let description = required("description")?;
        let quantity = quantity_of(&required("quantity")?)?;
        let unit = options.get("unit").map_or("pcs", |u| u.trim());
        let unit = if unit.is_empty() { "pcs" } else { unit };
        let items = rows(&self.query_quality(DESIGN_BOM_TYPE, None, None)?);
        let parent = options.get("parent").filter(|parent| !parent.is_empty());
        match parent {
            Some(parent) => {
                let found = items
                    .iter()
                    .find(|item| item.id == *parent)
                    .ok_or_else(|| format!("{parent} is not an item of a product BOM"))?;
                if val(found, "product") != product {
                    return Err(format!(
                        "{parent} belongs to {}, not to {product}",
                        val(found, "product")
                    ));
                }
            }
            None => {
                if items
                    .iter()
                    .any(|item| val(item, "product") == product && item.text("parent").is_none())
                {
                    return Err(format!(
                        "{product} already has its top item: say what this is part of with --parent=<item-id>"
                    ));
                }
            }
        }
        if items.iter().any(|item| {
            val(item, "product") == product
                && item.text("parent").as_deref() == parent.map(String::as_str)
                && val(item, "part").eq_ignore_ascii_case(&part)
        }) {
            return Err(format!(
                "{part} is already in that place of the BOM of {product}"
            ));
        }
        let mut properties = BTreeMap::from([
            ("product".to_owned(), text_value(product)),
            ("part".to_owned(), text_value(&part)),
            ("description".to_owned(), text_value(&description)),
            ("quantity".to_owned(), PropertyValue::Number(quantity)),
            ("unit".to_owned(), text_value(unit)),
        ]);
        if let Some(parent) = parent {
            properties.insert("parent".to_owned(), reference_value(parent));
        }
        if let Some(drawing) = options.get("drawing").filter(|drawing| !drawing.is_empty()) {
            self.fetch_quality(DRAWING_TYPE, drawing)
                .map_err(|_| format!("{drawing} is not a drawing"))?;
            properties.insert("drawing".to_owned(), reference_value(drawing));
        }
        let id = self.create_quality_object(
            DESIGN_BOM_TYPE,
            properties,
            BTreeSet::new(),
            format!("product BOM item {part} of {product}"),
        )?;
        Ok(format!(
            "created {DESIGN_BOM_TYPE} {id}: {part} x{quantity} {unit} in the product BOM of {product}"
        ))
    }

    pub(in crate::scenario) fn add_process_bom_item_inner(
        &mut self,
        product: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let product = product.trim();
        let options = options(args, &["operation", "item", "quantity", "unit", "from"])?;
        let operation = options
            .get("operation")
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
            .ok_or("--operation is required")?;
        let source = match options.get("from").filter(|from| !from.is_empty()) {
            Some(from) => {
                let found = self
                    .fetch_quality(DESIGN_BOM_TYPE, from)
                    .map_err(|_| format!("{from} is not an item of a product BOM"))?;
                if val(&found, "product") != product {
                    return Err(format!(
                        "{from} belongs to {}, not to {product}",
                        val(&found, "product")
                    ));
                }
                Some(found)
            }
            None => None,
        };
        let item = options
            .get("item")
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .or_else(|| source.as_ref().map(|found| val(found, "part")))
            .ok_or("--item is required (or --from=<product BOM item>)")?;
        let quantity = match (options.get("quantity"), &source) {
            (Some(quantity), _) => quantity_of(quantity)?,
            (None, Some(found)) => found.number("quantity").unwrap_or(1.0),
            (None, None) => return Err("--quantity is required".to_owned()),
        };
        let unit = options
            .get("unit")
            .map(|unit| unit.trim().to_owned())
            .filter(|unit| !unit.is_empty())
            .or_else(|| source.as_ref().map(|found| val(found, "unit")))
            .unwrap_or_else(|| "pcs".to_owned());
        let existing = rows(&self.query_quality(PROCESS_BOM_TYPE, None, None)?);
        if existing.iter().any(|row| {
            val(row, "product") == product
                && val(row, "operation").eq_ignore_ascii_case(operation)
                && val(row, "item").eq_ignore_ascii_case(&item)
        }) {
            return Err(format!(
                "{item} is already used at {operation} in the Process BOM of {product}"
            ));
        }
        let mut properties = BTreeMap::from([
            ("product".to_owned(), text_value(product)),
            ("operation".to_owned(), text_value(operation)),
            ("item".to_owned(), text_value(&item)),
            ("quantity".to_owned(), PropertyValue::Number(quantity)),
            ("unit".to_owned(), text_value(&unit)),
        ]);
        if let Some(found) = &source {
            properties.insert(
                "description".to_owned(),
                text_value(&val(found, "description")),
            );
            properties.insert("source".to_owned(), reference_value(&found.id));
        }
        let id = self.create_quality_object(
            PROCESS_BOM_TYPE,
            properties,
            BTreeSet::new(),
            format!("Process BOM item {item} at {operation}"),
        )?;
        Ok(format!(
            "created {PROCESS_BOM_TYPE} {id}: {item} x{quantity} {unit} at {operation} for {product}"
        ))
    }

    /// Takes the parts of the product BOM that are not assembled from other items into the
    /// Process BOM at one operation; what is already in the Process BOM stays as it is.
    pub(in crate::scenario) fn derive_process_bom_inner(
        &mut self,
        product: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["operation"])?;
        let operation = options
            .get("operation")
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .ok_or("--operation is required")?;
        let design = rows(&self.query_quality(DESIGN_BOM_TYPE, None, None)?);
        let of_product = design
            .iter()
            .filter(|item| val(item, "product") == product)
            .collect::<Vec<_>>();
        if of_product.is_empty() {
            return Err(format!("{product} has no product BOM yet"));
        }
        let taken = rows(&self.query_quality(PROCESS_BOM_TYPE, None, None)?)
            .into_iter()
            .filter(|row| val(row, "product") == product)
            .filter_map(|row| row.text("source"))
            .collect::<Vec<_>>();
        let existing = rows(&self.query_quality(PROCESS_BOM_TYPE, None, None)?);
        let leaves = of_product
            .iter()
            .filter(|item| {
                !existing.iter().any(|row| {
                    val(row, "product") == product
                        && val(row, "operation").eq_ignore_ascii_case(&operation)
                        && val(row, "item").eq_ignore_ascii_case(&val(item, "part"))
                })
            })
            .filter(|item| {
                !of_product
                    .iter()
                    .any(|other| other.text("parent").as_deref() == Some(item.id.as_str()))
                    && item.text("parent").is_some()
                    && !taken.contains(&item.id)
            })
            .map(|item| item.id.clone())
            .collect::<Vec<_>>();
        if leaves.is_empty() {
            return Err(format!(
                "every part of the product BOM of {product} is already in the Process BOM"
            ));
        }
        for id in &leaves {
            self.add_process_bom_item_inner(
                product,
                &[format!("--operation={operation}"), format!("--from={id}")],
            )?;
        }
        Ok(format!(
            "derived the Process BOM of {product} at {operation}: {} items from the product BOM",
            leaves.len()
        ))
    }
}
