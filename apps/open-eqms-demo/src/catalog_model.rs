//! The failure catalog: a library of failure patterns, kept by area, that FMEA lines, 8D reports
//! and claims can draw from, so a failure is described once and in the same words everywhere.
//! A failure does not belong to production alone: a machine breaks down, a product is out of
//! tolerance, a hazard is released, a delivery is late. Like `operations_model`, the types are
//! what a Content Package would supply; no pattern is built in.

use crate::evidence_model::{choice, definition, text};
use crate::fmea_model::rating;
use open_eqms_object_runtime::types::ObjectTypeDefinition;

pub const FAILURE_PATTERN_TYPE: &str = "catalog.failure-pattern";

/// The areas of the catalog: the value stored, the menu page of the area, and its name.
pub const CATALOG_AREAS: [(&str, &str, &str); 6] = [
    ("production", "failurecatalogproduction", "Production"),
    ("maintenance", "failurecatalogmaintenance", "Maintenance"),
    ("quality", "failurecatalogquality", "Product & quality"),
    ("design", "failurecatalogdesign", "Design & engineering"),
    ("ehs", "failurecatalogehs", "Safety & environment"),
    ("logistics", "failurecataloglogistics", "Logistics & supply"),
];

/// The values of the area, for a choice.
pub fn area_values() -> Vec<&'static str> {
    CATALOG_AREAS.iter().map(|(value, _, _)| *value).collect()
}

/// Whether a menu page is the failure catalog, of all areas or of one.
pub fn is_catalog_page(page: &str) -> bool {
    page == "failurecatalog" || area_of_page(page).is_some()
}

/// The area a catalog page shows, or `None` for the page of all areas.
pub fn area_of_page(page: &str) -> Option<&'static str> {
    CATALOG_AREAS
        .iter()
        .find(|(_, id, _)| *id == page)
        .map(|(value, _, _)| *value)
}

/// The name of an area, by its value.
pub fn area_name(value: &str) -> &str {
    CATALOG_AREAS
        .iter()
        .find(|(known, _, _)| *known == value)
        .map_or(value, |(_, _, name)| *name)
}

pub fn catalog_object_type_definitions() -> Vec<ObjectTypeDefinition> {
    vec![definition(
        FAILURE_PATTERN_TYPE,
        vec![
            choice("area", &area_values()),
            text("mode", true),
            text("effect", true),
            text("cause", false),
            // The usual severity, 1 to 10: where a line starts, not what it ends as.
            rating("severity", true),
        ],
    )]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_area_has_a_page_and_a_name() {
        assert_eq!(area_values().len(), 6);
        assert_eq!(area_of_page("failurecatalogehs"), Some("ehs"));
        assert_eq!(area_of_page("failurecatalog"), None);
        assert_eq!(area_name("ehs"), "Safety & environment");
        assert_eq!(area_name("unknown"), "unknown");
    }
}
