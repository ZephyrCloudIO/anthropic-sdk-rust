use anthropic_sdk::util::schema::{new_tool_schema, normalize_schema};
use serde_json::{json, Value};

#[test]
fn normalize_schema_matches_go_transform_edge_cases() {
    let cases = vec![
        (
            "basic integer with unsupported properties",
            json!({
                "type": "integer",
                "minimum": 1,
                "maximum": 10,
                "description": "A number"
            }),
            json!({
                "type": "integer",
                "description": "A number\n\n{maximum: 10, minimum: 1}"
            }),
        ),
        (
            "object with properties",
            json!({
                "type": "object",
                "properties": {
                    "name": {"type": "string"},
                    "age": {"type": "integer"}
                },
                "required": ["name"],
                "additionalProperties": true
            }),
            json!({
                "type": "object",
                "properties": {
                    "name": {"type": "string"},
                    "age": {"type": "integer"}
                },
                "required": ["name"],
                "additionalProperties": false
            }),
        ),
        (
            "string with supported format",
            json!({
                "type": "string",
                "format": "date-time"
            }),
            json!({
                "type": "string",
                "format": "date-time"
            }),
        ),
        (
            "string with unsupported format",
            json!({
                "type": "string",
                "format": "binary"
            }),
            json!({
                "type": "string",
                "description": "{format: binary}"
            }),
        ),
        (
            "array with minItems 1",
            json!({
                "type": "array",
                "items": {"type": "string"},
                "minItems": 1
            }),
            json!({
                "type": "array",
                "items": {"type": "string"},
                "minItems": 1
            }),
        ),
        (
            "array with minItems 5",
            json!({
                "type": "array",
                "items": {"type": "string"},
                "minItems": 5
            }),
            json!({
                "type": "array",
                "items": {"type": "string"},
                "description": "{minItems: 5}"
            }),
        ),
        (
            "schema with ref",
            json!({
                "$ref": "#/definitions/Person",
                "type": "object"
            }),
            json!({
                "$ref": "#/definitions/Person"
            }),
        ),
        (
            "schema with anyOf",
            json!({
                "anyOf": [
                    {"type": "string"},
                    {"type": "number"}
                ]
            }),
            json!({
                "anyOf": [
                    {"type": "string"},
                    {"type": "number"}
                ]
            }),
        ),
        (
            "schema with oneOf converted to anyOf",
            json!({
                "oneOf": [
                    {"type": "string"},
                    {"type": "number"}
                ]
            }),
            json!({
                "anyOf": [
                    {"type": "string"},
                    {"type": "number"}
                ]
            }),
        ),
        (
            "schema with defs",
            json!({
                "type": "object",
                "$defs": {
                    "Person": {
                        "type": "object",
                        "properties": {
                            "name": {"type": "string"}
                        }
                    }
                },
                "properties": {
                    "user": {"$ref": "#/$defs/Person"}
                }
            }),
            json!({
                "type": "object",
                "$defs": {
                    "Person": {
                        "type": "object",
                        "properties": {
                            "name": {"type": "string"}
                        },
                        "additionalProperties": false
                    }
                },
                "properties": {
                    "user": {"$ref": "#/$defs/Person"}
                },
                "additionalProperties": false
            }),
        ),
        ("null schema returns null", Value::Null, Value::Null),
        (
            "schema without type returns null",
            json!({
                "description": "A schema without type"
            }),
            Value::Null,
        ),
    ];

    for (name, input, expected) in cases {
        let result = normalize_schema(&input);
        assert_eq!(result, expected, "{name}");
    }
}

#[test]
fn new_tool_schema_runs_through_go_style_transform() {
    let schema = new_tool_schema(
        "Get weather input",
        json!({
            "location": {
                "type": "string",
                "format": "binary"
            }
        }),
        &["location"],
    );

    assert_eq!(
        schema,
        json!({
            "type": "object",
            "description": "Get weather input",
            "properties": {
                "location": {
                    "type": "string",
                    "description": "{format: binary}"
                }
            },
            "required": ["location"],
            "additionalProperties": false
        })
    );
}
