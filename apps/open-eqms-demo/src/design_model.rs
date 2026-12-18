//! Design records after the owner's wish for Development & Design and Operations: drawings, the
//! product BOM that a design has (the Design BOM, EBOM), and the Process BOM of operations (what
//! each operation of the process consumes, drawn from the product BOM). Like `catalog_model`,
//! the types are what a Content Package would supply; no drawing or item is built in.

use crate::evidence_model::{choice, definition, prop, text};
use open_eqms_object_runtime::types::ObjectTypeDefinition;
use open_eqms_runtime_contracts::PropertyValueKind;

pub const DRAWING_TYPE: &str = "design.drawing";
pub const DESIGN_BOM_TYPE: &str = "design.bom-item";
pub const PROCESS_BOM_TYPE: &str = "operations.process-bom-item";

pub const DRAWING_KINDS: [&str; 4] = ["part", "assembly", "installation", "other"];
pub const DRAWING_STATUSES: [&str; 3] = ["draft", "released", "obsolete"];

pub fn design_object_type_definitions() -> Vec<ObjectTypeDefinition> {
    vec![
        definition(
            DRAWING_TYPE,
            vec![
                text("number", true),
                text("title", true),
                // The product (or part) the drawing belongs to, as the BOM names it.
                text("product", true),
                text("revision", true),
                choice("kind", &DRAWING_KINDS),
                choice("status", &DRAWING_STATUSES),
                // The drawing file: a name or an address.
                text("file", false),
            ],
        ),
        definition(
            DESIGN_BOM_TYPE,
            vec![
                text("product", true),
                text("part", true),
                text("description", true),
                prop("quantity", PropertyValueKind::Number, true),
                text("unit", true),
                // The item this one is part of; none for the product itself.
                prop("parent", PropertyValueKind::Reference, false),
                prop("drawing", PropertyValueKind::Reference, false),
            ],
        ),
        definition(
            PROCESS_BOM_TYPE,
            vec![
                text("product", true),
                // The operation of the process that uses it.
                text("operation", true),
                text("item", true),
                text("description", false),
                prop("quantity", PropertyValueKind::Number, true),
                text("unit", true),
                // The Design BOM item it comes from, when it does.
                prop("source", PropertyValueKind::Reference, false),
            ],
        ),
    ]
}
