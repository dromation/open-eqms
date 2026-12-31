//! The shared container: everything the desktop application holds, written as the JSON of the
//! Open-EQMS container (`open_eqms.container`: `world.objects` with type, properties and
//! relations), so that Open FMEA and Open PPAP can read the same data. The export is
//! deterministic: no clock, objects in identity order, so the same state gives the same file.

use super::*;
use open_eqms_runtime_contracts::PropertyValueKind;

fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn json_number(value: f64) -> String {
    if value.is_finite() && value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{value:.0}")
    } else if value.is_finite() {
        format!("{value}")
    } else {
        "null".to_owned()
    }
}

/// The property of a value for the container: references are named separately as relations.
fn json_value(value: &PropertyValue) -> Option<String> {
    Some(match value {
        PropertyValue::Text { value, .. } => json_string(value),
        PropertyValue::LocalizedTextKey(key) => json_string(key),
        PropertyValue::Number(number) => json_number(*number),
        PropertyValue::Boolean(flag) => flag.to_string(),
        PropertyValue::DateTime(text)
        | PropertyValue::EnumValue(text)
        | PropertyValue::AttachmentReference(text) => json_string(text),
        PropertyValue::Reference(_) | PropertyValue::BinaryBlob(_) => return None,
    })
}

/// The first property that names the object, for the `name` of the container.
const NAME_PROPERTIES: [&str; 9] = [
    "name",
    "title",
    "part_number",
    "mode",
    "cause",
    "text",
    "label",
    "technique",
    "id",
];

impl DemoApp {
    /// The state as the JSON of the Open-EQMS container.
    /// The whole application as one HTML file (`html_export`): every page that can be shown,
    /// and the shared container inside it. Returns the file text and the number of objects.
    pub fn export_html(&mut self) -> Result<(String, usize), String> {
        let (container, objects) = self.export_container()?;
        let mut pages = Vec::new();
        let narrower = self.sent().is_some_and(|sent| sent.to != "owner");
        for id in crate::view_model::AVAILABLE_PAGES {
            // These list files on this computer, which no classification covers.
            if narrower && ["projectfolder", "software"].contains(&id) {
                continue;
            }
            if let Ok(mut page) = self.page(id, None) {
                self.with_whole_records(&mut page)?;
                pages.push((id.to_owned(), page));
            }
        }
        Ok((
            crate::html_export::render(
                &pages,
                &container,
                objects,
                &self.sent().map_or_else(String::new, |sent| sent.note()),
            ),
            objects,
        ))
    }

    pub fn export_container(&self) -> Result<(String, usize), String> {
        let mut types = self
            .quality_objects
            .values()
            .map(|object| object.type_name.clone())
            .collect::<Vec<_>>();
        types.sort();
        types.dedup();
        let mut objects = Vec::new();
        for type_name in &types {
            let mut found = rows(&self.query_quality(type_name, None, None)?);
            found.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
            for row in found {
                let mut properties = Vec::new();
                let mut relations = Vec::new();
                for (name, value) in &row.fields {
                    if name.starts_with("meta.") || name.starts_with('_') {
                        continue;
                    }
                    match value {
                        PropertyValue::Reference(target) => relations.push(format!(
                            "{{\"type\": {}, \"to\": {}}}",
                            json_string(name),
                            json_string(target.as_str())
                        )),
                        other => {
                            if let Some(json) = json_value(other) {
                                properties.push(format!("{}: {json}", json_string(name)));
                            }
                        }
                    }
                }
                let name = NAME_PROPERTIES
                    .iter()
                    .find_map(|key| row.text(key))
                    .unwrap_or_else(|| row.id.clone());
                objects.push(format!(
                    "    {{\"id\": {}, \"type\": {}, \"name\": {}, \"state\": \"active\", \"properties\": {{{}}}, \"relations\": [{}]}}",
                    json_string(&row.id),
                    json_string(type_name),
                    json_string(&name),
                    properties.join(", "),
                    relations.join(", ")
                ));
            }
        }
        let count = objects.len();
        // A container made for someone says so, and how much of the records it does not hold.
        let made_for = self.sent().map_or_else(String::new, |sent| {
            format!(
                ", \"madeFor\": {}, \"leftOut\": {}",
                json_string(sent.to),
                sent.left_out
            )
        });
        let json = format!(
            "{{\n  \"format\": \"open-eqms-container\",\n  \"formatVersion\": 1,\n  \"manifest\": {{\"name\": \"Open-EQMS desktop\", \"source\": \"open-eqms-desktop\", \"schemaVersion\": 1, \"objectCount\": {}{made_for}}},\n  \"world\": {{\n    \"objects\": [\n{}\n    ]\n  }}\n}}\n",
            count,
            objects.join(",\n")
        );
        Ok((json, count))
    }

    /// Takes one object of a shared container in: a new object of the same type with the same
    /// properties, under a new identity here. A reference to an object taken in earlier follows
    /// it; a reference to something not here is dropped, unless the type requires it. The same
    /// object is not taken in twice.
    pub fn import_object(
        &mut self,
        type_name: &str,
        old_id: &str,
        pairs: &[String],
    ) -> Result<String, String> {
        if let Some(existing) = self.imported_ids.get(old_id) {
            return Ok(format!("{old_id} was taken in before, as {existing}"));
        }
        let definition = crate::scenario::all_quality_definitions()
            .into_iter()
            .find(|definition| definition.type_ref.name == type_name)
            .ok_or_else(|| format!("{type_name} is not an object type this application knows"))?;
        let mut properties = BTreeMap::new();
        let mut dropped = Vec::new();
        for pair in pairs {
            let (name, raw) = pair
                .split_once('=')
                .ok_or_else(|| format!("{pair} is not name=value"))?;
            let Some(property) = definition.properties.get(name) else {
                dropped.push(name.to_owned());
                continue;
            };
            // A classification names its record by id: it goes with the record it was taken
            // in as, never with whatever happens to have that id here.
            if type_name == super::MARK_TYPE && name == "name" {
                let target = self
                    .imported_ids
                    .get(raw)
                    .ok_or_else(|| format!("{old_id} classifies {raw}, which is not here"))?;
                properties.insert(name.to_owned(), text_value(target.as_str()));
                continue;
            }
            let value = match property.kind {
                PropertyValueKind::Text => text_value(raw),
                PropertyValueKind::Number => PropertyValue::Number(
                    raw.parse()
                        .map_err(|_| format!("{name}: {raw} is not a number"))?,
                ),
                PropertyValueKind::Boolean => PropertyValue::Boolean(raw == "true"),
                PropertyValueKind::DateTime => PropertyValue::DateTime(raw.to_owned()),
                PropertyValueKind::EnumValue => PropertyValue::EnumValue(raw.to_owned()),
                PropertyValueKind::LocalizedTextKey => {
                    PropertyValue::LocalizedTextKey(raw.to_owned())
                }
                PropertyValueKind::AttachmentReference => {
                    PropertyValue::AttachmentReference(raw.to_owned())
                }
                PropertyValueKind::Reference => {
                    let target = self.imported_ids.get(raw).cloned().or_else(|| {
                        let own = ObjectId::new(raw);
                        self.quality_objects.contains_key(&own).then_some(own)
                    });
                    match target {
                        Some(target) => PropertyValue::Reference(target),
                        None if property.required => {
                            return Err(format!(
                                "{old_id}: {name} points to {raw}, which is not here"
                            ))
                        }
                        None => {
                            dropped.push(format!("{name} (to {raw})"));
                            continue;
                        }
                    }
                }
                _ => {
                    dropped.push(name.to_owned());
                    continue;
                }
            };
            properties.insert(name.to_owned(), value);
        }
        let id = self.create_quality_object(
            type_name,
            properties,
            BTreeSet::new(),
            format!("{type_name} {old_id} taken in from a shared container"),
        )?;
        self.imported_ids.insert(old_id.to_owned(), id.clone());
        let mut said = format!("took in {old_id} as {type_name} {id}");
        if !dropped.is_empty() {
            said.push_str(&format!(" (left out: {})", dropped.join(", ")));
        }
        Ok(said)
    }

    /// One property of an object as text (a reference as its identity), for the importers.
    pub fn quality_field(&self, type_name: &str, id: &str, field: &str) -> Option<String> {
        self.quality_text(type_name, id, field)
    }

    /// The identity of the first object of a type whose properties have these texts (references
    /// by their identity), when there is one; the importers use it so that a second import does
    /// not make everything twice.
    pub fn find_by_texts(&self, type_name: &str, pairs: &[(&str, &str)]) -> Option<String> {
        let mut found = rows(&self.query_quality(type_name, None, None).ok()?);
        found.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        found
            .into_iter()
            .find(|row| {
                pairs.iter().all(|(name, value)| {
                    row.text(name)
                        .is_some_and(|have| have.eq_ignore_ascii_case(value))
                })
            })
            .map(|row| row.id)
    }
}
