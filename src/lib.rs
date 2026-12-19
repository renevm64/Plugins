wit_bindgen::generate!({
    world: "command-plugin",
    path: "wit",
});

use craft::plugin::commands;
use craft::plugin::types::{CommandFailure, FieldFailure, PluginError};
use exports::craft::plugin::entry::Guest;
use serde_json::{json, Value};
use std::f64::consts::PI;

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
            let inspection = run_json(
                "document.inspect",
                &json!({
                    "bodies": "names",
                    "timeline": false
                }),
            )?;
            let mut matching_edges = Vec::new();
            let mut nearest_plane = f64::INFINITY;
            if let Some(bodies) = inspection["bodies"].as_array() {
                for body in bodies.iter().filter_map(Value::as_str) {
                    let edges = run_json("model.edges", &json!({"body": body}))?;
                    if let Some(edges) = edges["edges"].as_array() {
                        for edge in edges {
                            if let Some(plane_distance) =
                                hole_rim_plane_distance(edge, center_x, center_y, diameter / 2.0)
                            {
                                if plane_distance < nearest_plane - 1e-6 {
                                    nearest_plane = plane_distance;
                                    matching_edges.clear();
                                }
                                if (plane_distance - nearest_plane).abs() <= 1e-6 {
                                    if let Some(index) = edge["index"].as_u64() {
                                        matching_edges.push(json!({"body": body, "index": index}));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if matching_edges.is_empty() {
                return Err(invalid(
                    "chamfer_mm",
                    "Keine passende kreisförmige Bohrungskante gefunden",
                ));
            }
            commands::run(
                "solid.chamfer",
                &json!({
                    "edges": matching_edges,
                    "distance": chamfer,
                    "name": "Einführfase"
                })
                .to_string(),
            )?;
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

fn run_json(command: &str, args: &Value) -> Result<Value, PluginError> {
    let response = commands::run(command, &args.to_string())?;
    serde_json::from_str(&response).map_err(|error| {
        PluginError::CommandFailed(CommandFailure {
            command: command.into(),
            reason: format!("SolidCraft gab ungültiges JSON zurück: {error}"),
        })
    })
}

fn hole_rim_plane_distance(
    edge: &Value,
    center_x: f64,
    center_y: f64,
    radius: f64,
) -> Option<f64> {
    let Some(mid) = edge["mid"].as_array() else {
        return None;
    };
    let Some(x) = mid.first().and_then(Value::as_f64) else {
        return None;
    };
    let Some(y) = mid.get(1).and_then(Value::as_f64) else {
        return None;
    };
    let Some(z) = mid.get(2).and_then(Value::as_f64) else {
        return None;
    };
    let Some(length) = edge["length"].as_f64() else {
        return None;
    };
    let radial_tolerance = 0.03_f64.max(radius * 0.005);
    let length_tolerance = 0.05_f64.max(2.0 * PI * radius * 0.005);
    let expected_length = 2.0 * PI * radius;
    let radial_distance = (x - center_x).hypot(y - center_y);

    ((radial_distance - radius).abs() <= radial_tolerance
        && (length - expected_length).abs() <= length_tolerance)
        .then_some(z.abs())
}

fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.into(),
        reason: reason.to_string(),
    })
}

export!(Plugin);

#[cfg(test)]
mod tests {
    use super::hole_rim_plane_distance;
    use serde_json::json;

    #[test]
    fn matches_the_requested_circle_and_returns_its_plane_distance() {
        let rim = json!({"mid": [2.1, 0.0, 5.0], "length": 2.0 * std::f64::consts::PI * 2.1});
        let other_radius = json!({"mid": [2.2, 0.0, 0.0], "length": 2.0 * std::f64::consts::PI * 2.2});

        assert_eq!(hole_rim_plane_distance(&rim, 0.0, 0.0, 2.1), Some(5.0));
        assert_eq!(hole_rim_plane_distance(&other_radius, 0.0, 0.0, 2.1), None);
    }
}
