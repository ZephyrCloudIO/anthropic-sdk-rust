use serde_json::{json, Map, Value};

const SUPPORTED_STRING_FORMATS: &[&str] = &[
    "date-time",
    "time",
    "date",
    "duration",
    "email",
    "hostname",
    "uri",
    "ipv4",
    "ipv6",
    "uuid",
];

const SUPPORTED_SCHEMA_KEYS: &[&str] = &[
    "$ref",
    "$defs",
    "type",
    "anyOf",
    "oneOf",
    "description",
    "title",
    "properties",
    "additionalProperties",
    "required",
    "items",
    "minItems",
    "format",
];

pub fn normalize_schema(schema: &Value) -> Value {
    match schema {
        Value::Object(map) => transform_schema_map(map)
            .map(Value::Object)
            .unwrap_or(Value::Null),
        Value::Null => Value::Null,
        _ => Value::Null,
    }
}

pub fn new_tool_schema(description: &str, properties: Value, required: &[&str]) -> Value {
    let required_values = required
        .iter()
        .map(|name| Value::String((*name).to_owned()))
        .collect::<Vec<_>>();

    normalize_schema(&json!({
        "type": "object",
        "description": description,
        "properties": properties,
        "required": required_values,
    }))
}

fn transform_schema_map(json_schema: &Map<String, Value>) -> Option<Map<String, Value>> {
    let mut strict_schema = Map::new();
    let mut schema_copy = json_schema.clone();

    if let Some(reference) = schema_copy.get("$ref").cloned() {
        strict_schema.insert("$ref".to_owned(), reference);
        return Some(strict_schema);
    }

    for key in SUPPORTED_SCHEMA_KEYS {
        if let Some(value) = schema_copy.remove(*key) {
            strict_schema.insert((*key).to_owned(), value);
        }
    }

    if let Some(Value::Object(defs_map)) = strict_schema.get("$defs").cloned() {
        let mut strict_defs = Map::new();
        for (name, schema) in defs_map {
            if let Value::Object(schema_map) = schema {
                let transformed = transform_schema_map(&schema_map)
                    .map(Value::Object)
                    .unwrap_or(Value::Null);
                strict_defs.insert(name, transformed);
            }
        }
        strict_schema.insert("$defs".to_owned(), Value::Object(strict_defs));
    }

    let type_value = strict_schema.get("type").cloned();
    let any_of = strict_schema.get("anyOf").cloned();
    let one_of = strict_schema.get("oneOf").cloned();

    if let Some(Value::Array(any_of_slice)) = any_of {
        let transformed_variants = any_of_slice
            .into_iter()
            .filter_map(|variant| match variant {
                Value::Object(variant_map) => transform_schema_map(&variant_map).map(Value::Object),
                _ => None,
            })
            .collect::<Vec<_>>();
        strict_schema.insert("anyOf".to_owned(), Value::Array(transformed_variants));
    } else if let Some(Value::Array(one_of_slice)) = one_of {
        let transformed_variants = one_of_slice
            .into_iter()
            .filter_map(|variant| match variant {
                Value::Object(variant_map) => transform_schema_map(&variant_map).map(Value::Object),
                _ => None,
            })
            .collect::<Vec<_>>();
        strict_schema.remove("oneOf");
        strict_schema.insert("anyOf".to_owned(), Value::Array(transformed_variants));
    } else {
        let type_value = type_value.clone()?;
        strict_schema.insert("type".to_owned(), type_value);
    }

    match type_value.as_ref().and_then(Value::as_str) {
        Some("object") => {
            if let Some(Value::Object(properties)) = strict_schema.get("properties").cloned() {
                let transformed_properties = properties
                    .into_iter()
                    .filter_map(|(key, property_schema)| {
                        if let Value::Object(property_map) = property_schema {
                            let transformed = transform_schema_map(&property_map)
                                .map(Value::Object)
                                .unwrap_or(Value::Null);
                            Some((key, transformed))
                        } else {
                            None
                        }
                    })
                    .collect::<Map<_, _>>();
                strict_schema.insert(
                    "properties".to_owned(),
                    Value::Object(transformed_properties),
                );
            } else {
                strict_schema.insert("properties".to_owned(), Value::Object(Map::new()));
            }

            strict_schema.insert("additionalProperties".to_owned(), Value::Bool(false));
        }
        Some("string") => {
            if let Some(format) = strict_schema.get("format").cloned() {
                if let Some(format_str) = format.as_str() {
                    if !SUPPORTED_STRING_FORMATS.contains(&format_str) {
                        schema_copy.insert("format".to_owned(), format);
                        strict_schema.remove("format");
                    }
                }
            }
        }
        Some("array") => {
            if let Some(Value::Object(items_map)) = strict_schema.get("items").cloned() {
                let transformed_items = transform_schema_map(&items_map)
                    .map(Value::Object)
                    .unwrap_or(Value::Null);
                strict_schema.insert("items".to_owned(), transformed_items);
            }

            if let Some(min_items) = strict_schema.get("minItems").cloned() {
                if !min_items_is_supported(&min_items) {
                    schema_copy.insert("minItems".to_owned(), min_items);
                    strict_schema.remove("minItems");
                }
            }
        }
        Some("boolean" | "integer" | "number" | "null") | None | Some(_) => {}
    }

    if !schema_copy.is_empty() {
        let description = strict_schema
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or_default();

        let mut keys = schema_copy.keys().cloned().collect::<Vec<_>>();
        keys.sort();

        let extra_properties = keys
            .iter()
            .filter_map(|key| {
                schema_copy
                    .get(key)
                    .map(|value| format!("{key}: {}", display_schema_value(value)))
            })
            .collect::<Vec<_>>();

        let unsupported_description = format!("{{{}}}", extra_properties.join(", "));
        let merged_description = if description.is_empty() {
            unsupported_description
        } else {
            format!("{description}\n\n{unsupported_description}")
        };
        strict_schema.insert("description".to_owned(), Value::String(merged_description));
    }

    Some(strict_schema)
}

fn min_items_is_supported(min_items: &Value) -> bool {
    if let Some(value) = min_items.as_u64() {
        return value == 0 || value == 1;
    }
    if let Some(value) = min_items.as_i64() {
        return value == 0 || value == 1;
    }
    if let Some(value) = min_items.as_f64() {
        return value == 0.0 || value == 1.0;
    }
    false
}

fn display_schema_value(value: &Value) -> String {
    match value {
        Value::Null => "null".to_owned(),
        Value::Bool(bool_value) => bool_value.to_string(),
        Value::Number(number) => number.to_string(),
        Value::String(string) => string.clone(),
        Value::Array(items) => {
            let display_items = items
                .iter()
                .map(display_schema_value)
                .collect::<Vec<_>>()
                .join(" ");
            format!("[{display_items}]")
        }
        Value::Object(map) => {
            let mut keys = map.keys().cloned().collect::<Vec<_>>();
            keys.sort();
            let pairs = keys
                .iter()
                .filter_map(|key| {
                    map.get(key)
                        .map(|nested| format!("{key}:{}", display_schema_value(nested)))
                })
                .collect::<Vec<_>>()
                .join(" ");
            format!("map[{pairs}]")
        }
    }
}
