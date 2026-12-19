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
        let args = hole_command_args(&params)?;
        let result = commands::run("solid.hole", &args.to_string())?;
        Ok(result)
    }
}

fn hole_command_args(params: &Value) -> Result<Value, PluginError> {
    let picks = params["picks"].as_array().ok_or_else(|| {
        invalid(
            "picks",
            "Bitte zuerst den Körper und dann den Bohrpunkt anklicken",
        )
    })?;
    let body = picks
        .first()
        .filter(|pick| pick["type"] == "body")
        .and_then(|pick| pick["name"].as_str())
        .ok_or_else(|| invalid("picks", "Der erste Klick muss den Zielkörper auswählen"))?;
    let face = picks
        .get(1)
        .filter(|pick| pick["type"] == "face")
        .ok_or_else(|| {
            invalid(
                "picks",
                "Der zweite Klick muss den Bohrpunkt auf einer Fläche auswählen",
            )
        })?;
    let face_body = face["body"]
        .as_str()
        .ok_or_else(|| invalid("picks", "Die Flächenauswahl enthält keinen Körper"))?;
    if face_body != body {
        return Err(invalid(
            "picks",
            "Die ausgewählte Fläche muss zum ausgewählten Körper gehören",
        ));
    }
    let point = face["point"]
        .as_array()
        .filter(|point| point.len() == 3 && point.iter().all(Value::is_number))
        .ok_or_else(|| {
            invalid(
                "picks",
                "Der Flächenklick enthält keinen gültigen Bohrpunkt",
            )
        })?;
    let position = Value::Array(point.clone());

    let insert_id = params["insert_id"].as_str().unwrap_or("m3-standard");
    let hole_mode = params["hole_mode"].as_str().unwrap_or("blind");
    let manual_offset = params["manual_offset_mm"].as_f64().unwrap_or(0.0);
    let melt_pocket = params["melt_pocket_mm"].as_f64().unwrap_or(1.0);
    let chamfer = params["chamfer_mm"].as_f64().unwrap_or(0.4);

    let (nominal_diameter, insert_length) = match insert_id {
        "m3-short" => (4.2, 4.0),
        "m3-standard" => (4.2, 5.7),
        "m4-short" => (5.8, 4.0),
        "m4-standard" => (5.8, 8.1),
        "m5-short" => (6.6, 5.8),
        "m5-standard" => (6.6, 9.5),
        _ => return Err(invalid("insert_id", "Unbekannte Einpresshülse")),
    };
    if !matches!(hole_mode, "blind" | "through") {
        return Err(invalid(
            "hole_mode",
            "Bohrungsart muss blind oder through sein",
        ));
    }

    let diameter = nominal_diameter + manual_offset;
    let mut args = json!({
        "position": position,
        "body": body,
        "targets": [body],
        "diameter": diameter,
        "type": if chamfer > 0.0 { "countersink" } else { "simple" },
        "name": format!("MeltFit {insert_id}")
    });
    if hole_mode == "blind" {
        args["depth"] = json!(insert_length + melt_pocket);
    }
    if chamfer > 0.0 {
        args["cs_diameter"] = json!(diameter + 2.0 * chamfer);
        args["cs_angle"] = json!(90);
    }
    Ok(args)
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
    use super::hole_command_args;
    use serde_json::json;

    #[test]
    fn builds_a_blind_countersunk_hole_on_the_selected_body() {
        let args = hole_command_args(&json!({
            "picks": [
                {"type":"body","name":"Plate"},
                {"type":"face","body":"Plate","index":2,"point":[10,20,5]}
            ],
            "insert_id":"m3-standard",
            "hole_mode":"blind",
            "melt_pocket_mm":1.0,
            "chamfer_mm":0.4
        }))
        .unwrap();

        assert_eq!(args["position"], json!([10, 20, 5]));
        assert_eq!(args["body"], "Plate");
        assert_eq!(args["targets"], json!(["Plate"]));
        assert_eq!(args["diameter"], 4.2);
        assert_eq!(args["depth"], 6.7);
        assert_eq!(args["cs_diameter"], 5.0);
        assert_eq!(args["cs_angle"], 90);
    }

    #[test]
    fn rejects_a_face_from_another_body() {
        let error = hole_command_args(&json!({
            "picks": [
                {"type":"body","name":"Plate"},
                {"type":"face","body":"Other","point":[10,20,5]}
            ],
            "insert_id":"m3-standard",
            "hole_mode":"through"
        }))
        .unwrap_err();

        assert!(format!("{error:?}").contains("ausgewählten Körper"));
    }

    #[test]
    fn builds_a_through_hole_without_depth_or_countersink() {
        let args = hole_command_args(&json!({
            "picks": [
                {"type":"body","name":"Plate"},
                {"type":"face","body":"Plate","point":[10,20,5]}
            ],
            "insert_id":"m4-short",
            "hole_mode":"through",
            "chamfer_mm":0
        }))
        .unwrap();

        assert_eq!(args["diameter"], 5.8);
        assert!(args.get("depth").is_none());
        assert_eq!(args["type"], "simple");
        assert!(args.get("cs_diameter").is_none());
    }

    #[test]
    fn requires_body_then_face_picks() {
        let error = hole_command_args(&json!({
            "picks": [
                {"type":"face","body":"Plate","point":[10,20,5]},
                {"type":"body","name":"Plate"}
            ],
            "insert_id":"m3-standard",
            "hole_mode":"through"
        }))
        .unwrap_err();

        assert!(format!("{error:?}").contains("erste Klick"));
    }
}
