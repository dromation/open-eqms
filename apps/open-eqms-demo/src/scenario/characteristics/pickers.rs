//! Forms that ask for a key (a customer, a production order, an order of a customer, a PESTEL
//! factor, an item of a product BOM, a study of a gauge) offer the records to pick from, named in words, instead of a field in which an id
//! has to be typed. The tables behind keep their keys; the form shows what a person knows.

use super::*;
use crate::design_model::DESIGN_BOM_TYPE;
use crate::msa_model::{MSA_STUDY_TYPE, TYPE1_STUDY_TYPE};
use crate::operations_model::{CUSTOMER_TYPE, PRODUCTION_ORDER_TYPE, SALES_ORDER_TYPE};
use crate::strategy_model::ANALYSIS_ITEM_TYPE;
use crate::view_model::{ActionForm, FieldArg, FieldKind, FormArg};

impl DemoApp {
    /// The form with its key fields turned into pick lists, where there is anything to pick.
    pub(super) fn with_pickers(&mut self, mut form: ActionForm) -> Result<ActionForm, String> {
        let wants = |form: &ActionForm, option: &str| {
            form.args.iter().any(|arg| {
                matches!(arg, FormArg::Field(field)
                    if field.arg == FieldArg::Option(match option {
                        "customer" => "customer",
                        "order" => "order",
                        "study" => "study",
                        _ => "from",
                    }) && matches!(field.kind, FieldKind::Text))
            })
        };
        let bom = if wants(&form, "from") && form.verb == "add-process-bom-item" {
            self.product_bom_choices()?
        } else {
            Vec::new()
        };
        // Optional: "(none)" stays first, and emptying it in a correction takes it away.
        let studies = if wants(&form, "study") {
            self.study_choices()?
        } else {
            Vec::new()
        };
        let (customers, production, sales, pestel) = (
            if wants(&form, "customer") {
                self.customer_choices()?
            } else {
                Vec::new()
            },
            if wants(&form, "order") && form.verb != "add-delivery" {
                self.production_order_choices()?
            } else {
                Vec::new()
            },
            if wants(&form, "order") && form.verb == "add-delivery" {
                self.open_sales_order_choices()?
            } else {
                Vec::new()
            },
            if wants(&form, "from") && form.verb == "add-analysis-item" {
                self.pestel_choices()?
            } else {
                Vec::new()
            },
        );
        for arg in &mut form.args {
            let FormArg::Field(field) = arg else { continue };
            if !matches!(field.kind, FieldKind::Text) {
                continue;
            }
            let choices = match field.arg {
                FieldArg::Option("customer") => &customers,
                FieldArg::Option("order") if form.verb == "add-delivery" => &sales,
                FieldArg::Option("order") => &production,
                FieldArg::Option("from") if form.verb == "add-process-bom-item" => &bom,
                FieldArg::Option("from") => &pestel,
                FieldArg::Option("study") => &studies,
                _ => continue,
            };
            if choices.is_empty() {
                continue;
            }
            // What was typed or preset before stays when it is one of the offered values.
            field.kind = FieldKind::Choice(choices.clone());
            if !choices.iter().any(|(value, _)| *value == field.default) {
                field.default = String::new();
            }
            field.label = field
                .label
                .replace(" (id)", "")
                .replace("(name, or a code from the customers)", "");
            field.label = field.label.trim().to_owned();
            if field.arg == FieldArg::Option("customer") {
                field.label = format!("{} (from the list; a new one: New customer)", field.label);
            }
        }
        self.with_tolerance_table(&mut form)?;
        Ok(form)
    }

    /// Where a requirement is asked and the organization has tolerance tables, a table can
    /// be picked; the requirement is then just the size.
    pub(super) fn with_tolerance_table(&mut self, form: &mut ActionForm) -> Result<(), String> {
        if !matches!(form.verb.as_str(), "assign-characteristic" | "easy-item") {
            return Ok(());
        }
        let Some(at) = form.args.iter().position(|arg| {
            matches!(arg, FormArg::Field(field) if field.arg == FieldArg::Option("requirement"))
        }) else {
            return Ok(());
        };
        let tables = self.tolerance_table_names()?;
        if tables.is_empty() {
            return Ok(());
        }
        form.args.insert(
            at + 1,
            FormArg::Field(crate::view_model::FormField {
                label: "Tolerance table (the required value is then the size)".to_owned(),
                arg: FieldArg::Option("table"),
                kind: FieldKind::Choice(
                    tables
                        .into_iter()
                        .map(|name| (name.clone(), name))
                        .collect(),
                ),
                default: String::new(),
                required: false,
            }),
        );
        Ok(())
    }

    /// The customers of the list, by code: the code is what the commands take.
    fn customer_choices(&mut self) -> Result<Vec<(String, String)>, String> {
        let mut customers = rows(&self.query_quality(CUSTOMER_TYPE, None, None)?)
            .into_iter()
            .map(|customer| {
                let code = customer.text("code").unwrap_or_default();
                let label = format!("{} {}", code, customer.text("title").unwrap_or_default());
                (code, label)
            })
            .collect::<Vec<_>>();
        customers.sort();
        Ok(customers)
    }

    fn product_bom_choices(&mut self) -> Result<Vec<(String, String)>, String> {
        Ok(rows(&self.query_quality(DESIGN_BOM_TYPE, None, None)?)
            .into_iter()
            .map(|item| {
                let label = format!(
                    "{} {} of {}",
                    item.id,
                    item.text("part").unwrap_or_default(),
                    item.text("product").unwrap_or_default()
                );
                (item.id, label)
            })
            .collect())
    }

    fn production_order_choices(&mut self) -> Result<Vec<(String, String)>, String> {
        Ok(
            rows(&self.query_quality(PRODUCTION_ORDER_TYPE, None, None)?)
                .into_iter()
                .map(|order| {
                    let label = format!(
                        "{} {} ({})",
                        order.id,
                        order.text("title").unwrap_or_default(),
                        order.text("product").unwrap_or_default()
                    );
                    (order.id, label)
                })
                .collect(),
        )
    }

    /// The orders of customers that still wait for a delivery.
    fn open_sales_order_choices(&mut self) -> Result<Vec<(String, String)>, String> {
        let customers = rows(&self.query_quality(CUSTOMER_TYPE, None, None)?);
        Ok(rows(&self.query_quality(SALES_ORDER_TYPE, None, None)?)
            .into_iter()
            .filter(|order| {
                matches!(
                    order.text("status").as_deref(),
                    Some("open" | "in_production")
                )
            })
            .map(|order| {
                let customer = order.text("customer").unwrap_or_default();
                let name = customers
                    .iter()
                    .find(|known| known.id == customer)
                    .map(|known| known.text("title").unwrap_or_default())
                    .unwrap_or(customer);
                let label = format!(
                    "{} {} {} ({} pcs)",
                    order.id,
                    name,
                    order.text("title").unwrap_or_default(),
                    order.number("quantity").unwrap_or(0.0)
                );
                (order.id, label)
            })
            .collect())
    }

    fn study_choices(&mut self) -> Result<Vec<(String, String)>, String> {
        let mut choices = Vec::new();
        for (type_name, kind) in [(MSA_STUDY_TYPE, "Gage R&R"), (TYPE1_STUDY_TYPE, "type 1")] {
            for study in rows(&self.query_quality(type_name, None, None)?) {
                let title = study.text("title").unwrap_or_default();
                let label = format!("{} {kind}: {title}", study.id);
                choices.push((study.id, label));
            }
        }
        if !choices.is_empty() {
            choices.insert(0, (String::new(), "(none)".to_owned()));
        }
        Ok(choices)
    }

    fn pestel_choices(&mut self) -> Result<Vec<(String, String)>, String> {
        Ok(rows(&self.query_quality(ANALYSIS_ITEM_TYPE, None, None)?)
            .into_iter()
            .filter(|item| item.text("method").as_deref() == Some("pestel"))
            .map(|item| {
                let label = format!(
                    "{} {}: {}",
                    item.id,
                    item.text("category").unwrap_or_default(),
                    item.text("title").unwrap_or_default()
                );
                (item.id, label)
            })
            .collect())
    }
}
