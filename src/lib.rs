wit_bindgen::generate!({
    world: "command-plugin",
    path: "wit",
});

use craft::plugin::commands;
use craft::plugin::types::{FieldFailure, PluginError};
use exports::craft::plugin::entry::Guest;
use serde_json::{json, Value};

struct Plugin;

impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        if entry != "create-insert-hole" {
            return Err(invalid("entry", format!("Unbekannter Befehl `{entry}`")));
        }

        let params: Value =
            serde_json::from_str(&params).map_err(|error| invalid("params", error))?;

        let insert_id = params["insert_id"].as_str().unwrap_or("m3-standard");
        let hole_mode = params["hole_mode"].as_str().unwrap_or("blind");
        let center_x = params["center_x"].as_f64().unwrap_or(0.0);
        let center_y = params["center_y"].as_f64().unwrap_or(0.0);
        let manual_offset = params["manual_offset_mm"].as_f64().unwrap_or(0.0);
        let chamfer = params["chamfer_mm"].as_f64().unwrap_or(0.4);

        let preset = match insert_id {
            "m3-short" => (4.2, 5.0),
            "m3-standard" => (4.2, 6.7),
            "m4-short" => (5.8, 5.0),
            "m4-standard" => (5.8, 9.1),
            "m5-short" => (6.6, 6.8),
            "m5-standard" => (6.6, 10.5),
            _ => return Err(invalid("insert_id", "Unbekannte Einpresshülse")),
        };

        let diameter = preset.0 + manual_offset;
        let depth = preset.1;
        let sketch_name = format!("MeltFit {}", insert_id);

        commands::run(
            "sketch.create",
            &json!({
                "plane": "XY",
                "name": sketch_name
            })
            .to_string(),
        )?;
        commands::run(
            "sketch.circle.center",
            &json!({
                "center": [center_x, center_y],
                "diameter": diameter
            })
            .to_string(),
        )?;
        commands::run("sketch.finish", &json!({}).to_string())?;

        let extrude_args = if hole_mode == "through" {
            json!({
                "sketch": sketch_name,
                "operation": "cut",
                "through_all": true,
                "name": "Einpresshülsen-Bohrung"
            })
        } else {
            json!({
                "sketch": sketch_name,
                "operation": "cut",
                "distance": depth,
                "name": "Einpresshülsen-Bohrung"
            })
        };
        commands::run("solid.extrude", &extrude_args.to_string())?;

        if chamfer > 0.0 {
            let _ = commands::run(
                "solid.chamfer",
                &json!({
                    "edges": [[center_x, center_y, depth]],
                    "distance": chamfer,
                    "body": "Einpresshülsen-Bohrung"
                })
                .to_string(),
            );
        }

        Ok(json!({
            "insert_id": insert_id,
            "diameter_mm": diameter,
            "depth_mm": if hole_mode == "through" { Value::Null } else { json!(depth) },
            "hole_mode": hole_mode,
            "chamfer_mm": chamfer
        })
        .to_string())
    }
}

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.into(),
        reason: reason.to_string(),
    })
}

export!(Plugin);
