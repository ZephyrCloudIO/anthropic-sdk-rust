use std::borrow::Cow;

use serde::Serialize;
use url::Url;

use crate::error::{Error, Result};

pub fn encode_query_pairs<'a, I, K, V>(pairs: I) -> String
where
    I: IntoIterator<Item = (K, V)>,
    K: Into<Cow<'a, str>>,
    V: Into<Cow<'a, str>>,
{
    let mut serializer = url::form_urlencoded::Serializer::new(String::new());
    for (key, value) in pairs {
        let key_cow: Cow<'a, str> = key.into();
        let value_cow: Cow<'a, str> = value.into();
        serializer.append_pair(key_cow.as_ref(), value_cow.as_ref());
    }
    serializer.finish()
}

pub fn append_query_pairs<'a, I, K, V>(mut url: Url, pairs: I) -> Url
where
    I: IntoIterator<Item = (K, V)>,
    K: Into<Cow<'a, str>>,
    V: Into<Cow<'a, str>>,
{
    let mut merged: Vec<(String, String)> = url
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();

    for (key, value) in pairs {
        merged.push((key.into().into_owned(), value.into().into_owned()));
    }

    if merged.is_empty() {
        url.set_query(None);
    } else {
        let encoded = encode_query_pairs(merged.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        url.set_query(Some(&encoded));
    }
    url
}

pub fn append_query_value<T: Serialize>(url: Url, value: &T) -> Result<Url> {
    let json = serde_json::to_value(value)?;
    let object = json
        .as_object()
        .ok_or_else(|| Error::invalid_request("query encoding expects a JSON object"))?;

    let mut pairs: Vec<(String, String)> = Vec::new();
    for (key, value) in object {
        append_json_value(&mut pairs, key, value);
    }

    Ok(append_query_pairs(
        url,
        pairs.iter().map(|(k, v)| (k.as_str(), v.as_str())),
    ))
}

fn append_json_value(output: &mut Vec<(String, String)>, key: &str, value: &serde_json::Value) {
    match value {
        serde_json::Value::Null => output.push((key.to_string(), String::new())),
        serde_json::Value::Bool(v) => output.push((
            key.to_string(),
            if *v { "true" } else { "false" }.to_string(),
        )),
        serde_json::Value::Number(v) => output.push((key.to_string(), v.to_string())),
        serde_json::Value::String(v) => output.push((key.to_string(), v.clone())),
        serde_json::Value::Array(items) => {
            for item in items {
                append_json_value(output, key, item);
            }
        }
        serde_json::Value::Object(_) => output.push((key.to_string(), value.to_string())),
    }
}

/// Controls how nested objects are encoded in query strings.
#[derive(Debug, Clone, Copy, Default)]
#[non_exhaustive]
pub enum NestedQueryFormat {
    /// key[nested]=value (default)
    #[default]
    Brackets,
    /// key.nested=value
    Dots,
}

/// Controls how arrays are encoded in query strings.
#[derive(Debug, Clone, Copy, Default)]
#[non_exhaustive]
pub enum ArrayQueryFormat {
    /// key=v1&key=v2 (default)
    #[default]
    Repeat,
    /// key=v1,v2
    Comma,
    /// key[0]=v1&key[1]=v2
    Indices,
    /// key[]=v1&key[]=v2
    Brackets,
}

/// Configuration for query string encoding.
#[derive(Debug, Clone, Default)]
pub struct QuerySettings {
    pub nested_format: NestedQueryFormat,
    pub array_format: ArrayQueryFormat,
}

/// Encode a JSON value into query string pairs respecting the given format settings.
pub fn encode_query_pairs_with_settings(
    value: &serde_json::Value,
    settings: &QuerySettings,
) -> Vec<(String, String)> {
    let mut output = Vec::new();
    if let serde_json::Value::Object(map) = value {
        for (key, val) in map {
            append_json_value_with_settings(&mut output, key, val, settings);
        }
    }
    output
}

fn append_json_value_with_settings(
    output: &mut Vec<(String, String)>,
    key: &str,
    value: &serde_json::Value,
    settings: &QuerySettings,
) {
    match value {
        serde_json::Value::Null => output.push((key.to_string(), String::new())),
        serde_json::Value::Bool(v) => output.push((
            key.to_string(),
            if *v { "true" } else { "false" }.to_string(),
        )),
        serde_json::Value::Number(v) => output.push((key.to_string(), v.to_string())),
        serde_json::Value::String(v) => output.push((key.to_string(), v.clone())),
        serde_json::Value::Array(items) => match settings.array_format {
            ArrayQueryFormat::Repeat => {
                for item in items {
                    append_json_value_with_settings(output, key, item, settings);
                }
            }
            ArrayQueryFormat::Comma => {
                let values: Vec<String> = items.iter().map(json_scalar_to_string).collect();
                output.push((key.to_string(), values.join(",")));
            }
            ArrayQueryFormat::Indices => {
                for (i, item) in items.iter().enumerate() {
                    let indexed_key = format!("{key}[{i}]");
                    append_json_value_with_settings(output, &indexed_key, item, settings);
                }
            }
            ArrayQueryFormat::Brackets => {
                let bracket_key = format!("{key}[]");
                for item in items {
                    append_json_value_with_settings(output, &bracket_key, item, settings);
                }
            }
        },
        serde_json::Value::Object(map) => {
            for (nested_key, nested_val) in map {
                let compound_key = match settings.nested_format {
                    NestedQueryFormat::Brackets => format!("{key}[{nested_key}]"),
                    NestedQueryFormat::Dots => format!("{key}.{nested_key}"),
                };
                append_json_value_with_settings(output, &compound_key, nested_val, settings);
            }
        }
    }
}

fn json_scalar_to_string(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::Null => String::new(),
        serde_json::Value::Bool(v) => {
            if *v {
                "true".to_string()
            } else {
                "false".to_string()
            }
        }
        serde_json::Value::Number(v) => v.to_string(),
        serde_json::Value::String(v) => v.clone(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use serde::Serialize;

    use super::{append_query_pairs, append_query_value, encode_query_pairs};

    #[derive(Serialize)]
    struct Payload {
        q: String,
        limit: u8,
        tags: Vec<String>,
        extra: Option<String>,
    }

    #[test]
    fn encodes_query_pairs() {
        let encoded = encode_query_pairs([("q", "hello world"), ("page", "1")]);
        assert_eq!(encoded, "q=hello+world&page=1");
    }

    #[test]
    fn appends_query_pairs_to_url() {
        let base = url::Url::parse("https://example.com/v1/messages").expect("parse");
        let url = append_query_pairs(base, [("q", "x"), ("limit", "2")]);
        assert_eq!(url.as_str(), "https://example.com/v1/messages?q=x&limit=2");
    }

    #[test]
    fn appends_struct_as_query() {
        let payload = Payload {
            q: "rust".to_string(),
            limit: 10,
            tags: vec!["sdk".to_string(), "stream".to_string()],
            extra: None,
        };

        let base = url::Url::parse("https://example.com/search").expect("parse");
        let url = append_query_value(base, &payload).expect("append_query_value");

        assert_eq!(
            url.as_str(),
            "https://example.com/search?extra=&limit=10&q=rust&tags=sdk&tags=stream"
        );
    }
}
