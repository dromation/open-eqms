//! The line icons of the application, drawn for it as small SVG pictures on a 24 x 24 grid,
//! so every renderer can show them in any colour and size without image files.

/// The colour icons have on a light background.
pub const INK: &str = "#1f4e79";

/// The shapes of an icon, or `None` for a name there is no icon for.
fn shapes(name: &str) -> Option<&'static str> {
    Some(match name {
        // How something is detected.
        "eye" => {
            r#"<path d="M2 12C5 6 9 5 12 5s7 1 10 7c-3 6-7 7-10 7s-7-1-10-7z"/><circle cx="12" cy="12" r="3"/>"#
        }
        "gauge-pin" => r#"<path d="M3 10h6v4H3zM9 11h6v2H9zM15 8h6v8h-6z"/>"#,
        "caliper" => {
            r#"<path d="M2 7h20v4H2zM5 11v8l4-3v-5M13 11v5l4 3v-8M6 7V5M10 7V5M14 7V5M18 7V5"/>"#
        }
        "cmm" => {
            r#"<path d="M4 21V4h16v17M4 8h16M12 8v6"/><circle cx="12" cy="16" r="2"/><path d="M2 21h20"/>"#
        }
        "camera" => r#"<path d="M3 7h4l2-3h6l2 3h4v13H3z"/><circle cx="12" cy="13" r="4"/>"#,
        "sensor" => {
            r#"<circle cx="12" cy="12" r="2"/><path d="M8 8a6 6 0 0 0 0 8M16 8a6 6 0 0 1 0 8M5 5a10 10 0 0 0 0 14M19 5a10 10 0 0 1 0 14"/>"#
        }
        "power" => r#"<path d="M12 3v9M7 6a8 8 0 1 0 10 0"/>"#,
        "drop" => r#"<path d="M12 3c4 5 6 8 6 11a6 6 0 0 1-12 0c0-3 2-6 6-11z"/>"#,
        "flask" => {
            r#"<path d="M9 3h6M10 3v6l-5 10a1 1 0 0 0 1 2h12a1 1 0 0 0 1-2L14 9V3M8 15h8"/>"#
        }
        "weigh" => {
            r#"<path d="M12 3v18M7 21h10M4 7h16M4 7l-2 6a3 3 0 0 0 6 0zM20 7l-2 6a3 3 0 0 0 6 0z"/>"#
        }
        // A shark's fin: Open SHARK, the hunt for causes.
        "fin" => r#"<path d="M3 20h18M6 20C9 15 11 9 11 3c3 4 6 9 7 17M11 3c-1 4-3 7-5 10"/>"#,
        // How it is kept under control.
        "chart" => r#"<path d="M3 3v18h18M3 7h18M3 17h18M5 14l3-4 3 3 4-6 3 4"/>"#,
        "sheet" => r#"<path d="M6 4h12v17H6zM9 3h6v3H9zM8 11l2 2 3-4M8 17h8"/>"#,
        "every" => {
            r#"<path d="M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7zM5 6l1 2 2-3M16 6l1 2 2-3M5 17l1 2 2-3M16 17l1 2 2-3"/>"#
        }
        "first" => r#"<path d="M4 4h16v16H4zM10 9l3-2v10M10 17h6"/>"#,
        "shield" => r#"<path d="M12 3l8 3v6c0 5-4 8-8 9-4-1-8-4-8-9V6zM8 12l3 3 5-6"/>"#,
        "magnifier" => r#"<circle cx="10" cy="10" r="7"/><path d="M15 15l6 6"/>"#,
        "more" => {
            r#"<circle cx="5" cy="12" r="1.5"/><circle cx="12" cy="12" r="1.5"/><circle cx="19" cy="12" r="1.5"/>"#
        }
        // Where a cause lies.
        "gear" => {
            r#"<circle cx="12" cy="12" r="3"/><circle cx="12" cy="12" r="7"/><path d="M12 2v3M12 19v3M2 12h3M19 12h3M5 5l2 2M17 17l2 2M19 5l-2 2M7 17l-2 2"/>"#
        }
        "compass" => r#"<circle cx="12" cy="5" r="2"/><path d="M11 7L6 21M13 7l5 14M8 15h8"/>"#,
        "cube" => r#"<path d="M12 3l8 4v10l-8 4-8-4V7zM4 7l8 4 8-4M12 11v10"/>"#,
        "person" => r#"<circle cx="12" cy="7" r="4"/><path d="M4 21c0-5 4-7 8-7s8 2 8 7"/>"#,
        "cloud" => r#"<path d="M7 18a4 4 0 0 1 0-8 6 6 0 0 1 11 1 3.5 3.5 0 0 1 0 7z"/>"#,
        // What can go wrong.
        "crack" => r#"<path d="M4 4h16v16H4zM13 4l-3 6 4 3-3 7"/>"#,
        "porosity" => {
            r#"<path d="M4 4h16v16H4z"/><circle cx="9" cy="9" r="2"/><circle cx="15" cy="14" r="2.5"/><circle cx="15" cy="8" r="1"/><circle cx="8" cy="15" r="1"/>"#
        }
        "dimension" => r#"<path d="M3 5v14M21 5v14M3 12h18M7 9l-4 3 4 3M17 9l4 3-4 3"/>"#,
        "scratch" => r#"<path d="M4 4h16v16H4zM7 14l6-7M10 17l7-8"/>"#,
        "bent" => r#"<path d="M3 8c6 0 6 8 12 8h6M3 12c4 0 6 8 12 8h6"/>"#,
        "missing" => {
            r#"<path d="M4 4h4M10 4h4M16 4h4v4M20 10v4M20 16v4h-4M14 20h-4M8 20H4v-4M4 14v-4M4 8V4"/>"#
        }
        "wrong" => r#"<path d="M4 4h16v16H4zM8 8l8 8M16 8l-8 8"/>"#,
        "loose" => r#"<path d="M8 3h8l2 4H6zM10 7v8M14 7v8M10 10h4M7 18h10M9 21h6"/>"#,
        "specks" => {
            r#"<circle cx="12" cy="12" r="9"/><path d="M8 8l1 1M15 7l1 2M7 14l2 1M13 12l2 1M12 17l1-1M17 15l-1 1"/>"#
        }
        "no-power" => r#"<circle cx="12" cy="12" r="9"/><path d="M6 6l12 12M13 7l-3 5h4l-3 5"/>"#,
        "hot" => r#"<path d="M10 4a2 2 0 0 1 4 0v10a4 4 0 1 1-4 0zM12 9v8M17 6h4M17 10h3"/>"#,
        // What a characteristic is about.
        "hardness" => r#"<path d="M7 3h10l-5 9zM4 18h16M6 21h12M12 12v3"/>"#,
        "pressure" => r#"<circle cx="12" cy="12" r="9"/><path d="M12 12l4-4M7 16h10"/>"#,
        "torque" => r#"<path d="M20 12a8 8 0 1 1-3-6M17 2v5h-5"/>"#,
        "surface" => r#"<path d="M3 10c3-4 5 4 9 0s6 4 9 0M3 16c3-4 5 4 9 0s6 4 9 0"/>"#,
        "bolt" => r#"<path d="M13 3L5 14h6l-1 7 9-12h-6z"/>"#,
        "clock" => r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v5l4 2"/>"#,
        "recycle" => r#"<path d="M8 6h8l-2-2M16 6l-2 2M17 12l3 5h-6M8 18l-2-3 3-1M7 12L4 7h6"/>"#,
        // The tasks of the easy view.
        "new" => r#"<path d="M4 4h16v16H4zM12 8v8M8 12h8"/>"#,
        "warning" => r#"<path d="M12 3l10 18H2zM12 10v5M12 18v.5"/>"#,
        "branch" => {
            r#"<circle cx="6" cy="5" r="2"/><circle cx="6" cy="19" r="2"/><circle cx="18" cy="12" r="2"/><path d="M6 7v10M8 5c6 0 4 7 8 7"/>"#
        }
        "link" => {
            r#"<path d="M10 14a4 4 0 0 1 0-6l3-3a4 4 0 0 1 6 6l-2 2M14 10a4 4 0 0 1 0 6l-3 3a4 4 0 0 1-6-6l2-2"/>"#
        }
        "action" => r#"<path d="M4 6l2 2 3-4M4 13l2 2 3-4M4 20l2 2 3-4M12 6h9M12 13h9M12 20h9"/>"#,
        "progress" => r#"<circle cx="12" cy="12" r="9"/><path d="M12 3v9l7 5"/>"#,
        "document" => r#"<path d="M6 3h9l4 4v14H6zM15 3v4h4M9 12h7M9 16h7"/>"#,
        "folder" => r#"<path d="M3 6h6l2 2h10v11H3z"/>"#,
        "training" => r#"<path d="M2 8l10-4 10 4-10 4zM6 10v5c3 3 9 3 12 0v-5M22 8v6"/>"#,
        "pencil" => r#"<path d="M4 20l1-4L16 5l3 3L8 19zM14 7l3 3"/>"#,
        // More defects.
        "burr" => r#"<path d="M3 20h18M3 17h3l1-4 2 5 2-9 2 7 1-3h7"/>"#,
        "rust" => {
            r#"<path d="M12 3l7 4v8l-7 4-7-4V7z"/><circle cx="12" cy="11" r="2"/><path d="M9 21l1 1M15 21l1 1M12 17v1"/>"#
        }
        "palette" => {
            r#"<path d="M12 3a9 9 0 1 0 0 18c1.5 0 2-1 1.5-2s0-2 1.5-2h2a3 3 0 0 0 3-3c0-6-4-11-8-11z"/><circle cx="7.5" cy="11" r="1"/><circle cx="10" cy="7" r="1"/><circle cx="15" cy="7.5" r="1"/>"#
        }
        "tag" => r#"<path d="M3 12V4h8l10 10-8 8z"/><circle cx="7.5" cy="8.5" r="1.2"/>"#,
        "dent" => r#"<path d="M3 8h18v8H3zM9 8c1 6 5 6 6 0"/>"#,
        "incomplete" => r#"<path d="M4 12v8h16v-8M4 12V8M8 4h2M14 4h2M20 8v4"/>"#,
        "misaligned" => r#"<path d="M3 4h10v10H3zM11 10h10v10H11z"/>"#,
        "noise" => r#"<path d="M3 12h2l2-6 3 12 3-12 3 12 2-6h3"/>"#,
        "spark" => {
            r#"<path d="M12 2v5M12 17v5M2 12h5M17 12h5M5 5l3 3M16 16l3 3M19 5l-3 3M8 16l-3 3"/><circle cx="12" cy="12" r="2"/>"#
        }
        "swap" => r#"<path d="M4 8h14M14 4l4 4-4 4M20 16H6M10 12l-4 4 4 4"/>"#,
        "doc-x" => r#"<path d="M6 3h9l4 4v14H6zM15 3v4h4M9 12l5 5M14 12l-5 5"/>"#,
        // More ways to detect and more properties.
        "xray" => r#"<path d="M3 4h18v16H3zM12 7v10M8 9h8M8 12h8M8 15h8"/>"#,
        "scan" => r#"<path d="M3 7V4h4M17 4h4v3M21 17v3h-4M7 20H3v-3M6 12h12"/>"#,
        "count" => r#"<path d="M5 17V9M9 17V9M13 17V9M17 17V9M3 15l18-6"/>"#,
        "self" => r#"<circle cx="9" cy="7" r="3.5"/><path d="M2 20c0-4 3-6 7-6M14 17l3 3 5-6"/>"#,
        "level" => r#"<path d="M3 9h18v6H3zM8 9v2M16 9v2"/><circle cx="12" cy="12" r="1.5"/>"#,
        "diameter" => {
            r#"<circle cx="12" cy="12" r="9"/><path d="M5 19L19 5M5 19h3M5 19v-3M19 5h-3M19 5v3"/>"#
        }
        "thickness" => r#"<path d="M3 9h18v6H3zM12 3v5M12 16v5M9 6l3-3 3 3M9 18l3 3 3-3"/>"#,
        "load" => r#"<path d="M12 3v11M7 9l5 5 5-5M4 20h16M7 17h10"/>"#,
        "speed" => r#"<path d="M3 17a9 9 0 1 1 18 0M12 17l5-7M7 17h2M15 17h2"/>"#,
        "flow" => r#"<path d="M3 12h14M13 6l6 6-6 6M3 6h6M3 18h6"/>"#,
        // Picks with a fixed list.
        "number" => r#"<path d="M9 4L7 20M17 4l-2 16M4 9h17M3 15h17"/>"#,
        "ok" => r#"<circle cx="12" cy="12" r="9"/><path d="M8 12l3 3 5-6"/>"#,
        "rank" => r#"<path d="M4 20v-6M10 20V9M16 20V4M2 20h20"/>"#,
        "safety" => r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v10M7 12h10"/>"#,
        "star" => {
            r#"<path d="M12 3l2.7 5.8 6.3.7-4.7 4.3 1.3 6.2-5.6-3.2-5.6 3.2 1.3-6.2L3 9.5l6.3-.7z"/>"#
        }
        "critical" => r#"<path d="M8 3h8l5 5v8l-5 5H8l-5-5V8zM12 8v5M12 16v.5"/>"#,
        "truck" => {
            r#"<path d="M2 6h12v10H2zM14 10h4l3 3v3h-7"/><circle cx="6" cy="18" r="2"/><circle cx="17" cy="18" r="2"/>"#
        }
        "open" => r#"<circle cx="12" cy="12" r="8"/>"#,
        "check" => r#"<path d="M4 12l5 5 11-11"/>"#,
        "lock" => r#"<path d="M6 11h12v10H6zM8 11V7a4 4 0 0 1 8 0v4"/>"#,
        "cancel" => r#"<circle cx="12" cy="12" r="9"/><path d="M6 6l12 12"/>"#,
        // The menu.
        "home" => r#"<path d="M3 11l9-8 9 8M5 10v10h14V10M10 20v-6h4v6"/>"#,
        "factory" => r#"<path d="M3 21V9l6 4V9l6 4V5h6v16zM7 17h2M12 17h2M17 17h2"/>"#,
        "wrench" => r#"<path d="M14 6a4 4 0 0 0 5 5l-9 9a2 2 0 0 1-3-3l9-9a4 4 0 0 1-2-2z"/>"#,
        "quality" => {
            r#"<circle cx="12" cy="9" r="6"/><path d="M8 14l-2 7 6-3 6 3-2-7M9 9l2 2 4-4"/>"#
        }
        "board" => r#"<path d="M3 4h5v16H3zM10 4h5v10h-5zM17 4h4v6h-4z"/>"#,
        "grid" => r#"<path d="M3 3h18v18H3zM3 9h18M3 15h18M9 3v18M15 3v18"/>"#,
        "impact" => {
            r#"<circle cx="12" cy="12" r="2"/><circle cx="12" cy="12" r="6"/><circle cx="12" cy="12" r="10"/>"#
        }
        "fish" => r#"<path d="M3 12h15M18 12l3-4v8zM8 12L5 7M12 12L9 7M8 12l-3 5M12 12l-3 5"/>"#,
        "why" => {
            r#"<circle cx="12" cy="12" r="9"/><path d="M9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.7.4-1 1-1 1.7M12 17v.5"/>"#
        }
        "eight" => r#"<circle cx="12" cy="8" r="4"/><circle cx="12" cy="16" r="4.5"/>"#,
        "flowchart" => r#"<path d="M9 3h6v5H9zM3 16h6v5H3zM15 16h6v5h-6zM12 8v4M6 16v-4h12v4"/>"#,
        "burst" => r#"<path d="M12 2l2 6 6-2-3 6 5 3-6 1 1 6-5-4-5 4 1-6-6-1 5-3-3-6 6 2z"/>"#,
        // Money, time, places and groups: the areas of the enterprise menu.
        "coin" => {
            r#"<circle cx="12" cy="12" r="9"/><path d="M14.5 9a3 3 0 0 0-5 1.5c0 3 5 1.5 5 4.5a3 3 0 0 1-5 1.5M12 6v1.5M12 16.5V18"/>"#
        }
        "pie" => r#"<circle cx="12" cy="12" r="9"/><path d="M12 3v9h9"/>"#,
        "siren" => {
            r#"<path d="M6 19v-6a6 6 0 0 1 12 0v6zM4 19h16M12 3v2M4 7l1.5 1.5M20 7l-1.5 1.5"/>"#
        }
        "clipboard" => r#"<path d="M6 4h12v17H6zM9 3h6v3H9zM9 13l2 2 4-5"/>"#,
        "calendar" => {
            r#"<path d="M3 5h18v16H3zM3 10h18M8 3v4M16 3v4M8 14h2M12 14h2M16 14h2M8 17h2M12 17h2"/>"#
        }
        "book" => {
            r#"<path d="M4 4h6a2 2 0 0 1 2 2v14a2 2 0 0 0-2-2H4zM20 4h-6a2 2 0 0 0-2 2v14a2 2 0 0 1 2-2h6z"/>"#
        }
        "balance" => {
            r#"<path d="M12 3v18M7 21h10M5 7h14M5 7l-3 7a3 3 0 0 0 6 0zM19 7l-3 7a3 3 0 0 0 6 0z"/>"#
        }
        "database" => {
            r#"<ellipse cx="12" cy="6" rx="8" ry="3"/><path d="M4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3"/>"#
        }
        "network" => {
            r#"<circle cx="12" cy="5" r="2.5"/><circle cx="5" cy="19" r="2.5"/><circle cx="19" cy="19" r="2.5"/><path d="M12 7.5v4M12 11.5L6.5 17M12 11.5l5.5 5.5"/>"#
        }
        "team" => {
            r#"<circle cx="8" cy="8" r="3"/><circle cx="17" cy="9" r="2.5"/><path d="M2 20c0-4 3-6 6-6s6 2 6 6M15 14c4 0 7 2 7 6"/>"#
        }
        "cart" => {
            r#"<circle cx="9" cy="20" r="1.5"/><circle cx="18" cy="20" r="1.5"/><path d="M2 3h3l3 12h11l2-8H6"/>"#
        }
        "leaf" => r#"<path d="M5 19C5 9 11 4 20 4c0 9-5 15-15 15zM5 19l8-8"/>"#,
        "building" => {
            r#"<path d="M4 21V5l8-2v18M12 9h8v12M3 21h18M7 9h2M7 13h2M7 17h2M15 13h2M15 17h2"/>"#
        }
        "target" => {
            r#"<circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="5"/><circle cx="12" cy="12" r="1"/>"#
        }
        "bulb" => r#"<path d="M9 18h6M10 21h4M12 3a6 6 0 0 0-4 10.5V16h8v-2.5A6 6 0 0 0 12 3z"/>"#,
        "twin" => r#"<path d="M3 7h12v12H3zM9 3h12v12"/>"#,
        _ => return None,
    })
}

/// The icon of a page of the menu: every entry of the navigation has one, built or not.
pub fn page_icon(page: &str) -> &'static str {
    match page {
        "home" => "home",
        "guidelines" => "book",
        "projectdocs" | "partscope" => "document",
        "graph" => "flowchart",
        "predictions" | "charts" | "layouts" | "analyses" => "chart",
        "software" => "document",
        "projectfolder" => "folder",
        // Projects & tasks.
        "projects" => "board",
        "projectteam" => "team",
        "portfolio" => "grid",
        "projectplanning" => "calendar",
        "projectresources" => "coin",
        "projectrisks" => "warning",
        // Research and development.
        "research" => "flask",
        "hypotheses" | "concepts" => "bulb",
        "stagegates" => "check",
        "researchknowledge" | "courses" | "methods" => "book",
        "development" => "compass",
        "requirements" | "qms" | "enterprisestrategy" => "target",
        "dfmea" => "compass",
        "dfma" | "industrialization" | "equipmentbom" | "automation" => "gear",
        "dfa" | "designbom" | "bom" | "productionbom" | "servicebom" | "plantbom"
        | "logisticsbom" | "packaging" | "logistics" | "twinmodels" => "cube",
        "dfm" => "factory",
        "developmentcontrols"
        | "validation"
        | "qualification"
        | "dataquality"
        | "verificationplans" => "ok",
        "apqp" | "processflow" | "processes" | "qmssystem" => "flowchart",
        // Engineering.
        "systemchars" => "dimension",
        "engineeringchanges"
        | "knowledgetransfer"
        | "twincomparison"
        | "reverselogistics"
        | "contentapplicability" => "swap",
        // Risks.
        "riskmatrix" => "grid",
        "risktrajectory" => "chart",
        "changeimpact" => "impact",
        // Operations.
        "operations" => "gear",
        "processmapping" | "automationflows" => "flow",
        "standardwork" | "productcontrols" | "contracts" | "a3" => "sheet",
        "processimprovement" | "improvement" => "bulb",
        "production" => "factory",
        "pestel" => "network",
        "departmentdocs" => "document",
        "communications" | "communicationtimeline" => "document",
        "swot" => "balance",
        "meetings" => "team",
        "materialbom" => "flask",
        "productionresources" => "gear",
        "maintenance" | "service" | "toolingbom" => "wrench",
        "productlife" => "clock",
        "preventivemaintenance" | "plantplanning" | "coveragematrix" => "calendar",
        "productionmaintenance" => "gear",
        "activity" | "telemetry" => "noise",
        // Plants.
        "plants" | "enterprise" => "building",
        "plantstructure" => "grid",
        "facilities" => "bolt",
        "plantmaterial" | "transport" => "truck",
        // Quality.
        "processctrl" => "sheet",
        "spc" => "chart",
        "msa" => "gauge-pin",
        "calibration" => "caliper",
        "uncertainty" => "gauge-pin",
        "acceptancesampling" => "check",
        "kano" => "chart",
        "conceptselection" | "makebuy" => "balance",
        "linebalancing" => "grid",
        "markets" => "network",
        "classification" => "shield",
        "voc" => "team",
        "valueanalysis" => "balance",
        "dvpr" => "check",
        "standardprofiles" => "cube",
        "profilecutting" => "caliper",
        "kanban" => "board",
        "criticality" => "warning",
        "rcm" => "wrench",
        "guides" => "book",
        "ppap" | "qmsapprovals" | "delivery" => "check",
        "audits" => "magnifier",
        "nonconformities" => "doc-x",
        "capa" | "aiactions" | "actions" => "action",
        "pfmea" => "warning",
        "failuremodes" => "crack",
        "functions" => "gear",
        "pokayoke" => "shield",
        "drawings" => "compass",
        "designelements" | "softwarechars" => "cube",
        "interfaces" => "branch",
        "pdiagrams" => "chart",
        "requirementgaps" => "warning",
        "learningcases" => "book",
        "reviewschedules" => "calendar",
        "fmeateam" => "team",
        "fmeaprojects" => "board",
        "aar" => "book",
        "toolvalidation" => "gear",
        "tolerances" => "caliper",
        "effects" => "burst",
        "causes" => "branch",
        "prevention" => "shield",
        "detection" => "eye",
        "claims" => "truck",
        "claimtimeline" => "truck",
        "objecttimeline" => "truck",
        "oee" => "chart",
        "systemvalidation" => "shield",
        "processvalidation" => "chart",
        "processparameters" => "sheet",
        "qualificationbatches" => "flask",
        "systemassurance" => "sheet",
        "methodvalidation" => "check",
        "methodresults" => "sheet",
        "cleaningvalidation" => "drop",
        "cleaningsamples" => "sheet",
        "resilience" => "book",
        "duedates" => "clock",
        "problemsolving" | "problementries" | "problemhypotheses" | "problemevidence" => "eight",
        "lessons" => "book",
        "knowhow" | "knowhowreuse" => "book",
        "eightd" => "eight",
        "why" => "why",
        "ishikawa" => "fish",
        "evidence" => "flask",
        "instructions" => "document",
        // The failure catalogue, by area.
        "failurecatalog" => "book",
        "failurecatalogproduction" => "factory",
        "failurecatalogmaintenance" => "wrench",
        "failurecatalogquality" => "crack",
        "failurecatalogdesign" => "compass",
        "failurecatalogehs" => "shield",
        "failurecataloglogistics" => "truck",
        // Validations and tests.
        "validationtests" | "validationplans" => "clipboard",
        "testplans" | "doe" | "dmaic" => "flask",
        "testresults" => "chart",
        // Documents, compliance, people.
        "documents" | "qmsdocuments" | "sensorguidelines" | "aidocuments" | "quotations" => {
            "document"
        }
        "qmsrecords" => "lock",
        "compliance" | "materialbalance" | "costofquality" | "enterprisegovernance" => "balance",
        "managementreview" => "board",
        "people" => "team",
        "roles" | "practicaltraining" | "customers" => "person",
        "onboarding" | "contentrelease" => "new",
        "skillsmatrix" | "qualificationmatrix" => "grid",
        "trainingneeds" | "education" | "training" => "training",
        "certifications" => "star",
        // Environment, health and safety.
        "waste" => "recycle",
        "safety" => "safety",
        "safetyprevention" => "shield",
        "environment" => "leaf",
        "emergencies" | "emergencyplans" => "siren",
        // Data, automation, twins, AI.
        "datacatalog" | "masterdata" | "aidata" => "database",
        "dataintegration" | "supplychain" | "enterprisecapabilities" => "network",
        "sensors" => "sensor",
        "automationexceptions" | "supplyrisk" => "warning",
        "twins" => "twin",
        "twinscenarios" | "aiscenarios" => "branch",
        "kpi" | "enterpriseperformance" | "costreduction" => "rank",
        "aipilot" => "spark",
        "aiprediction" | "demandplanning" | "investments" => "chart",
        "investors" => "coin",
        "aioperations" => "eye",
        "aimonitoring" => "gauge-pin",
        // Sales and the value chain.
        "sales" | "procurement" | "prospects" => "cart",
        "salesoverview" => "rank",
        "suppliers" => "truck",
        "inventory" => "count",
        "coldchain" => "hot",
        "dashboard" => "chart",
        "transportvalidation" => "shield",
        "excursions" => "hot",
        // Finance and cost.
        "finance" | "costs" => "coin",
        "budgets" => "pie",
        "costmodels" => "grid",
        // Improvement and content.
        "pdca" => "progress",
        "enterprisecontent" => "book",
        "administration" => "gear",
        _ => "more",
    }
}

/// The icon of a menu entry (an area of the M1 design).
pub fn area_icon(area: &str) -> &'static str {
    match area {
        "Workspace" | "Home" => "home",
        "Guidelines" => "book",
        "Due and overdue" => "clock",
        "Project documents" | "Part scope" => "document",
        "Relationship graph" => "flowchart",
        "Predictions" | "Charts & diagrams" | "Layouts & views" | "Analyses" => "chart",
        "Project folder" => "folder",
        "Operations" | "Production" => "factory",
        "Maintenance" => "wrench",
        "Activity" => "noise",
        "Quality" => "quality",
        "Engineering" | "Development & Design" => "compass",
        "Research" => "flask",
        "Process Management" => "flow",
        "Plants & sites" => "factory",
        "HR & organization" | "Sales" => "person",
        "Competence & coverage" => "training",
        "Waste & circularity" => "impact",
        "Health & safety" => "shield",
        "Failure catalog" => "book",
        "Validations & Tests" => "clipboard",
        "Finance" => "coin",
        "Cost management" => "pie",
        "Compliance" => "quality",
        "Dashboard" => "chart",
        "Supply Chain" | "Logistics" | "Transport" => "truck",
        "Improvement methods" => "action",
        "Education & Training" => "training",
        "QMS Management" | "Enterprise Content" => "document",
        "Data Management" => "grid",
        "Sensors & telemetry" => "noise",
        "Automation" => "gear",
        "Digital Twins" => "compass",
        "Pilot workspace" => "eye",
        "Enterprise Management" => "board",
        "Risks" => "warning",
        "Documents" => "document",
        "Projects & tasks" => "board",
        "Work instruction guides" => "book",
        "Suppliers" => "truck",
        "Customers" => "person",
        "SHARK" => "fin",
        "Open FMEA" => "warning",
        "Open PPAP" => "clipboard",
        "Analytics" => "chart",
        "Administration" => "gear",
        _ => "more",
    }
}

/// An icon as an SVG document of `size` x `size`, drawn in `colour`.
pub fn svg(name: &str, size: u32, colour: &str) -> Option<String> {
    shapes(name).map(|shapes| {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 24 24" fill="none" stroke="{colour}" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">{shapes}</svg>"#
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_of_the_menu_has_an_icon_of_its_own_kind() {
        for section in crate::view_model::navigation() {
            for item in &section.items {
                let page = page_icon(item.id);
                assert_ne!(page, "more", "page {} has no icon", item.id);
                assert!(
                    svg(page, 16, INK).is_some(),
                    "no shape {page} for {}",
                    item.id
                );
                let area = area_icon(item.area);
                assert_ne!(area, "more", "area {} has no icon", item.area);
                assert!(
                    svg(area, 16, INK).is_some(),
                    "no shape {area} for {}",
                    item.area
                );
            }
        }
    }

    #[test]
    fn an_icon_is_a_complete_svg_document() {
        let eye = svg("eye", 32, INK).expect("there is an eye");
        assert!(eye.starts_with("<svg ") && eye.ends_with("</svg>"));
        assert!(eye.contains(r#"width="32""#) && eye.contains(INK));
        assert_eq!(svg("no such icon", 32, INK), None);
    }
}
