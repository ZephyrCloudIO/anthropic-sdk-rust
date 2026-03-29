use std::borrow::Cow;

use serde::Serialize;

use crate::error::{Error, Result};

pub fn encode_form_pairs<'a, I, K, V>(pairs: I) -> String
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

pub fn encode_form_value<T: Serialize>(value: &T) -> Result<String> {
    let json = serde_json::to_value(value)?;
    let object = json
        .as_object()
        .ok_or_else(|| Error::invalid_request("form encoding expects a JSON object"))?;

    let mut serializer = url::form_urlencoded::Serializer::new(String::new());
    for (key, value) in object {
        append_json_value(&mut serializer, key, value);
    }
    Ok(serializer.finish())
}

pub fn multipart_from_pairs<'a, I, K, V>(pairs: I) -> reqwest::multipart::Form
where
    I: IntoIterator<Item = (K, V)>,
    K: Into<Cow<'a, str>>,
    V: Into<Cow<'a, str>>,
{
    let mut form = reqwest::multipart::Form::new();
    for (key, value) in pairs {
        let key_string = key.into().into_owned();
        let value_string = value.into().into_owned();
        form = form.text(key_string, value_string);
    }
    form
}

fn append_json_value(
    serializer: &mut url::form_urlencoded::Serializer<String>,
    key: &str,
    value: &serde_json::Value,
) {
    match value {
        serde_json::Value::Null => {
            serializer.append_pair(key, "");
        }
        serde_json::Value::Bool(v) => {
            serializer.append_pair(key, if *v { "true" } else { "false" });
        }
        serde_json::Value::Number(v) => {
            serializer.append_pair(key, &v.to_string());
        }
        serde_json::Value::String(v) => {
            serializer.append_pair(key, v);
        }
        serde_json::Value::Array(items) => {
            for item in items {
                append_json_value(serializer, key, item);
            }
        }
        serde_json::Value::Object(_) => {
            serializer.append_pair(key, &value.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use serde::Serialize;

    use super::{encode_form_pairs, encode_form_value};

    #[derive(Serialize)]
    struct Payload {
        name: String,
        count: u8,
        flags: Vec<bool>,
        empty: Option<String>,
    }

    #[test]
    fn encodes_basic_pairs() {
        let encoded = encode_form_pairs([("a", "1"), ("b", "x y")]);
        assert_eq!(encoded, "a=1&b=x+y");
    }

    #[test]
    fn encodes_struct_values() {
        let payload = Payload {
            name: "sdk".to_string(),
            count: 2,
            flags: vec![true, false],
            empty: None,
        };

        let encoded = encode_form_value(&payload).expect("encode_form_value");
        assert_eq!(encoded, "count=2&empty=&flags=true&flags=false&name=sdk");
    }
}
