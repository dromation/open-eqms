//! PESTEL and SWOT: the items of both analyses, weighed from 1 to 5.

use super::fmea::is_calendar_date;
use super::workspace::{field, form, text_arg, text_opt};
use super::*;
use crate::strategy_model::{categories, ANALYSIS_ITEM_TYPE, DIRECTIONS, METHODS};
use crate::view_model::{ActionForm, FieldArg, FieldKind};

impl DemoApp {
    pub(in crate::scenario) fn add_analysis_item_inner(
        &mut self,
        title: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(
            args,
            &[
                "method",
                "category",
                "importance",
                "direction",
                "owner",
                "note",
                "review",
                "from",
            ],
        )?;
        let method = required_choice(&options, "method", &METHODS)?;
        let category = required_choice(&options, "category", categories(&method))?;
        let importance = match options.get("importance") {
            None => 3,
            Some(text) => text
                .parse::<u8>()
                .ok()
                .filter(|value| (1..=5).contains(value))
                .ok_or_else(|| format!("--importance must be 1 to 5, got {text}"))?,
        };
        let mut properties = BTreeMap::from([
            ("title".to_owned(), text_value(title)),
            (
                "method".to_owned(),
                PropertyValue::EnumValue(method.clone()),
            ),
            ("category".to_owned(), text_value(&category)),
            (
                "importance".to_owned(),
                PropertyValue::Number(f64::from(importance)),
            ),
        ]);
        if let Some(direction) = options.get("direction") {
            if !DIRECTIONS.contains(&direction.as_str()) {
                return Err(format!(
                    "--direction must be one of {}",
                    DIRECTIONS.join(", ")
                ));
            }
            properties.insert("direction".to_owned(), text_value(direction));
        }
        if let Some(review) = options.get("review") {
            if !is_calendar_date(review) {
                return Err(format!("--review must be a date YYYY-MM-DD, got {review}"));
            }
            properties.insert("review".to_owned(), text_value(review));
        }
        for name in ["owner", "note"] {
            if let Some(value) = options.get(name) {
                properties.insert(name.to_owned(), text_value(value));
            }
        }
        if let Some(source) = options.get("from") {
            let item = self
                .fetch_quality(ANALYSIS_ITEM_TYPE, source)
                .map_err(|_| format!("{source} is not an item of an analysis"))?;
            if method != "swot" || item.text("method").as_deref() != Some("pestel") {
                return Err("--from names a PESTEL factor and is for a SWOT item".to_owned());
            }
            properties.insert("source".to_owned(), reference_value(source));
        }
        let id = self.create_quality_object(
            ANALYSIS_ITEM_TYPE,
            properties,
            BTreeSet::new(),
            format!("{method} item {title}"),
        )?;
        Ok(format!(
            "created {ANALYSIS_ITEM_TYPE} {id}: {title} ({method}, {category}, importance {importance})"
        ))
    }

    pub(super) fn strategy_forms(
        &mut self,
        select: Option<&str>,
        button: &str,
    ) -> Result<Option<ActionForm>, String> {
        let (method, label) = match button {
            "New PESTEL factor" => ("pestel", "New factor of the environment"),
            "New SWOT item" => ("swot", "New SWOT item"),
            _ => return Ok(None),
        };
        let choices = categories(method)
            .iter()
            .map(|category| ((*category).to_owned(), (*category).to_owned()))
            .collect::<Vec<_>>();
        let importance = (1..=5)
            .map(|value| (value.to_string(), value.to_string()))
            .collect::<Vec<_>>();
        let mut fields = vec![
            text_arg("What it is"),
            field(
                "Method",
                FieldArg::Option("method"),
                FieldKind::Choice(vec![(method.to_owned(), method.to_uppercase())]),
                method,
                true,
            ),
            field(
                "Category",
                FieldArg::Option("category"),
                FieldKind::Choice(choices),
                "",
                true,
            ),
            field(
                "Importance (5 = most)",
                FieldArg::Option("importance"),
                FieldKind::Choice(importance),
                "3",
                true,
            ),
        ];
        if method == "pestel" {
            let directions = DIRECTIONS
                .iter()
                .map(|direction| ((*direction).to_owned(), (*direction).to_owned()))
                .collect::<Vec<_>>();
            fields.push(field(
                "Effect on us",
                FieldArg::Option("direction"),
                FieldKind::Choice(directions),
                "",
                false,
            ));
        } else {
            let preset = select
                .filter(|id| {
                    self.fetch_quality(ANALYSIS_ITEM_TYPE, id)
                        .is_ok_and(|item| item.text("method").as_deref() == Some("pestel"))
                })
                .unwrap_or_default();
            fields.push(field(
                "From the PESTEL factor (id)",
                FieldArg::Option("from"),
                FieldKind::Text,
                preset,
                false,
            ));
        }
        fields.extend([
            text_opt("Owner", "owner", false),
            text_opt("Review on (YYYY-MM-DD)", "review", false),
            text_opt("Note", "note", false),
        ]);
        Ok(Some(form(label, "add-analysis-item", fields)))
    }
}
