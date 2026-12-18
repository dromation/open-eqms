//! The picture icons of the application: the owner's own set of app icons (small rounded
//! squares, 64 x 64, corners transparent), cut from the sheets he supplied. They are shown where
//! an entry has a picture that says what it is (home, settings, folders, automation, ISO ...);
//! every other entry keeps the drawn line icon of [`crate::icons`], so nothing is ever left
//! without a picture. Every renderer asks here, so the browser and the desktop show the same one.

use crate::picture_files::PICTURES;

/// The PNG of a picture, by its name.
pub fn picture(name: &str) -> Option<&'static [u8]> {
    PICTURES
        .iter()
        .find(|(known, _)| *known == name)
        .map(|(_, bytes)| *bytes)
}

/// Every name there is a picture for.
pub fn names() -> impl Iterator<Item = &'static str> {
    PICTURES.iter().map(|(name, _)| *name)
}

/// A picture as an `src` a page can hold in itself.
pub fn data_uri(name: &str) -> Option<String> {
    picture(name).map(|bytes| format!("data:image/png;base64,{}", crate::brand::base64(bytes)))
}

/// The colour families: one for each area of work, so a page is known from afar by the colour
/// of its picture. Each has a main colour (shade 0) and two derived ones, a lighter (1) and a
/// darker (2), used for the pages of an area in turn, so neighbours stay apart.
pub const FAMILIES: [(&str, &str); 12] = [
    ("slate", "#4b5563"),
    ("blue", "#1f6fd6"),
    ("green", "#1c9a55"),
    ("orange", "#e57a0c"),
    ("red", "#d4352c"),
    ("purple", "#7a4ad0"),
    ("teal", "#0c97a6"),
    ("gold", "#c79600"),
    ("pink", "#d4458a"),
    ("brown", "#8c5a34"),
    ("indigo", "#4256b0"),
    ("lime", "#6fa31a"),
];

/// The colour family of an area of the menu.
pub fn family_of(area: &str) -> &'static str {
    match area {
        "Operations" | "Production" | "Process Management" => "blue",
        "Quality" | "Improvement methods" | "Control" => "green",
        "Maintenance" => "orange",
        "Risks" | "Health & safety" | "Failure catalog" => "red",
        "Engineering" | "Development & Design" | "Research" | "Digital Twins" => "purple",
        "Data Management" | "Automation" | "Sensors & telemetry" | "Analytics" => "teal",
        "Finance" | "Cost management" => "gold",
        "HR & organization" | "Competence & coverage" | "Education & Training" => "pink",
        "Supply Chain" | "Logistics" | "Transport" | "Suppliers" | "Customers" | "Sales" => "brown",
        "Compliance"
        | "QMS Management"
        | "Documents"
        | "Enterprise Content"
        | "Validations & Tests" => "indigo",
        "Waste & circularity" => "lime",
        _ => "slate",
    }
}

/// The colour of a family in one of its shades: `#rrggbb`.
pub fn shade_hex(family: &str, shade: u8) -> String {
    let main = FAMILIES
        .iter()
        .find(|(name, _)| *name == family)
        .map_or("#4b5563", |(_, hex)| *hex);
    let part = |index: usize| {
        u8::from_str_radix(&main[1 + 2 * index..3 + 2 * index], 16).unwrap_or(0) as f32
    };
    let (red, green, blue) = (part(0), part(1), part(2));
    let (red, green, blue) = match shade {
        0 => (red, green, blue),
        1 => (
            red + (255.0 - red) * 0.20,
            green + (255.0 - green) * 0.20,
            blue + (255.0 - blue) * 0.20,
        ),
        _ => (red * 0.72, green * 0.72, blue * 0.72),
    };
    format!("#{:02x}{:02x}{:02x}", red as u8, green as u8, blue as u8)
}

/// The family and shade of a page: the family of its area, and the shade by its place in it.
fn tint_of_page(page: &str) -> Option<(&'static str, u8)> {
    static TINTS: std::sync::OnceLock<std::collections::HashMap<&'static str, (&'static str, u8)>> =
        std::sync::OnceLock::new();
    TINTS
        .get_or_init(|| {
            let mut places: std::collections::HashMap<&'static str, u8> = Default::default();
            let mut tints = std::collections::HashMap::new();
            for section in crate::view_model::navigation() {
                for item in &section.items {
                    let place = places.entry(item.area).or_insert(0);
                    tints.insert(item.id, (family_of(item.area), *place % 3));
                    *place += 1;
                }
            }
            tints
        })
        .get(page)
        .copied()
}

/// The name of a picture in a colour.
fn coloured(icon: &str, family: &str, shade: u8) -> String {
    format!("{icon}-{family}-{shade}")
}

/// The colour (`#rrggbb`) of a page of the menu, for its drawn icon.
pub fn page_colour(page: &str) -> String {
    let (family, shade) = tint_of_page(page).unwrap_or(("slate", 0));
    shade_hex(family, shade)
}

/// The colour (`#rrggbb`) of an area of the menu.
pub fn area_colour(area: &str) -> String {
    shade_hex(family_of(area), 0)
}

/// The icon of a page of the menu, when the set has one that says what it is.
fn icon_of_page(page: &str) -> Option<&'static str> {
    Some(match page {
        "home" => "home",
        "calibration" => "calibration",
        "audits" | "detection" => "inspect",
        "documents" | "qmsdocuments" | "instructions" | "aidocuments" | "sensorguidelines" => {
            "manual"
        }
        "administration" => "settings",
        "automation" | "automationflows" => "automation",
        "productionresources" | "equipmentbom" => "robot",
        "plantstructure" | "processflow" => "hierarchy",
        "datacatalog" | "masterdata" | "aidata" => "database",
        "dataintegration" => "connections",
        "supplychain" | "enterprisecapabilities" => "network",
        "people" => "idcard",
        "nonconformities" => "flag",
        "qms" | "qmssystem" | "compliance" => "iso",
        "pdca" | "improvement" | "processimprovement" => "pdca",
        "maintenance"
        | "service"
        | "toolingbom"
        | "preventivemaintenance"
        | "productionmaintenance" => "tools",
        "dfm" | "dfma" => "printing3d",
        "finance" | "costs" => "pricetag",
        "costreduction" => "pricetags",
        "kpi" => "kpibars",
        "onboarding" | "contentrelease" | "departmentdocs" => "newfile",
        _ => return None,
    })
}

/// The icon of an area of the menu, when the set has one.
fn icon_of_area(area: &str) -> Option<&'static str> {
    Some(match area {
        "Workspace" | "Home" => "home",
        "Maintenance" => "tools",
        "Automation" => "automation",
        "Data Management" => "database",
        "Compliance" | "QMS Management" => "iso",
        "Documents" => "manual",
        "Administration" => "settings",
        "Analytics" => "kpibars",
        "Finance" => "pricetag",
        "Cost management" => "pricetags",
        "Process Management" => "hierarchy",
        "Improvement methods" => "pdca",
        "Supply Chain" => "network",
        "HR & organization" => "idcard",
        _ => return None,
    })
}

/// The picture of a page of the menu, in the colour of its area.
pub fn page_picture(page: &str) -> Option<String> {
    let (family, shade) = tint_of_page(page)?;
    icon_of_page(page).map(|icon| coloured(icon, family, shade))
}

/// The picture of an area of the menu, in the main colour of the area.
pub fn area_picture(area: &str) -> Option<String> {
    icon_of_area(area).map(|icon| coloured(icon, family_of(area), 0))
}

/// The colours of the areas of the easy view, by id.
fn easy_tint(area: &str) -> (&'static str, u8) {
    match area {
        "operations" => ("blue", 0),
        "production" => ("blue", 2),
        "maintenance" => ("orange", 0),
        "kpi" => ("teal", 0),
        "claims" => ("green", 0),
        "risks" => ("red", 0),
        "spc" => ("green", 0),
        "msa" => ("green", 2),
        _ => ("slate", 0),
    }
}

/// The picture of an area of the easy view, by its id.
pub fn easy_picture(area: &str) -> Option<String> {
    let icon = match area {
        "home" => "home",
        "operations" => "automation",
        "production" => "robot",
        "maintenance" => "tools",
        "kpi" => "kpibars",
        "claims" => "flag",
        _ => return None,
    };
    let (family, shade) = easy_tint(area);
    Some(coloured(icon, family, shade))
}

/// The colour (`#rrggbb`) of an area of the easy view, for its drawn icon.
pub fn easy_colour(area: &str) -> String {
    let (family, shade) = easy_tint(area);
    shade_hex(family, shade)
}

/// The picture of a task button of the easy view, by its label.
pub fn task_picture(button: &str) -> Option<&'static str> {
    Some(match button {
        "New item" | "New machine" | "New gauge" | "Measure study" | "Type 1 study"
        | "Attribute study" | "New order" | "New maintenance" | "New study" | "New claim"
        | "New activity" => "newfile",
        _ => return None,
    })
}

/// Every coloured picture the maps can ask for, which the files must hold.
pub fn coloured_names() -> Vec<String> {
    let mut names = Vec::new();
    for section in crate::view_model::navigation() {
        for item in &section.items {
            names.extend(page_picture(item.id));
            names.extend(area_picture(item.area));
        }
    }
    for (id, _) in crate::view_model::EASY_AREAS {
        names.extend(easy_picture(id));
    }
    names.sort();
    names.dedup();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_is_a_png() {
        assert!(names().count() >= 30);
        for name in names() {
            let png = picture(name).expect("a picture");
            assert_eq!(&png[1..4], b"PNG", "{name}");
        }
        assert_eq!(picture("no such picture"), None);
        assert!(data_uri("home")
            .expect("a picture")
            .starts_with("data:image/png;base64,iVBORw0KGgo"));
    }

    #[test]
    fn every_name_given_for_an_entry_has_a_picture() {
        for name in coloured_names() {
            assert!(picture(&name).is_some(), "no file for {name}");
        }
        assert!(picture(task_picture("New item").expect("a task")).is_some());
    }

    #[test]
    fn the_buttons_of_the_window_have_their_pictures() {
        for name in [
            "previous",
            "next",
            "sync",
            "home",
            "search",
            "folder",
            "save-file",
            "settings",
            "front",
            "play",
            "commands",
        ] {
            assert!(picture(name).is_some(), "{name}");
        }
        assert_eq!(page_picture("somewhere unknown"), None);
    }

    #[test]
    fn each_area_has_its_colour_and_its_derived_shades() {
        assert_eq!(family_of("Maintenance"), "orange");
        assert_eq!(family_of("Quality"), "green");
        assert_ne!(shade_hex("blue", 0), shade_hex("blue", 1));
        assert_ne!(shade_hex("blue", 0), shade_hex("blue", 2));
        // Neighbouring pages of an area differ in shade, and keep the family.
        assert_eq!(
            page_picture("maintenance").as_deref(),
            Some("tools-orange-0")
        );
        assert_ne!(
            page_picture("preventivemaintenance"),
            page_picture("productionmaintenance")
        );
        for (family, _) in FAMILIES {
            assert!(shade_hex(family, 1).starts_with('#'), "{family}");
        }
    }

    /// Lists the pictures the files must hold, for the one-off script that colours them:
    /// `OPEN_EQMS_NEEDED_PICTURES=<file> cargo test -p open-eqms-demo needed_pictures -- --ignored`.
    #[test]
    #[ignore = "writes the list of pictures to make; set OPEN_EQMS_NEEDED_PICTURES"]
    fn needed_pictures() {
        let path = std::env::var("OPEN_EQMS_NEEDED_PICTURES").expect("OPEN_EQMS_NEEDED_PICTURES");
        let mut lines = coloured_names();
        lines.extend(
            FAMILIES
                .iter()
                .map(|(family, hex)| format!("# {family} {hex}")),
        );
        std::fs::write(path, lines.join("\n")).expect("written");
    }
}
