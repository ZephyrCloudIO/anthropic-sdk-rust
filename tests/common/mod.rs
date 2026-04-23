#![allow(dead_code)]

use std::env;
use std::fs;
use std::path::PathBuf;

use serde::Deserialize;
use serde_json::Value;

const DEFAULT_MOCK_SERVER_URL: &str = "http://127.0.0.1:4010";

pub fn mock_server_url() -> String {
    env::var("TEST_API_BASE_URL").unwrap_or_else(|_| DEFAULT_MOCK_SERVER_URL.to_string())
}

pub fn test_api_base_url() -> String {
    mock_server_url()
}

pub fn should_skip_mock() -> bool {
    env::var_os("SKIP_MOCK_TESTS").is_some()
}

pub fn compare_golden(name: &str, actual: &str) {
    let path = fixture_file_path("golden", name, "golden");

    if env::var_os("UPDATE_GOLDEN").is_some() {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap_or_else(|err| {
                panic!(
                    "failed to create golden fixture directory {}: {err}",
                    parent.display()
                )
            });
        }
        fs::write(&path, actual).unwrap_or_else(|err| {
            panic!("failed to write golden fixture {}: {err}", path.display())
        });
        return;
    }

    let expected = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("failed to read golden fixture {}: {err}", path.display()));

    assert_eq!(expected, actual, "golden mismatch for {}", path.display());
}

pub fn cassette_path(name: &str) -> PathBuf {
    fixture_file_path("cassettes", name, "yaml")
}

#[derive(Debug, Clone, Deserialize)]
pub struct VcrCassette {
    pub version: u32,
    pub interactions: Vec<VcrInteraction>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VcrInteraction {
    pub request: VcrRequestOrResponse,
    pub response: VcrRequestOrResponse,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VcrRequestOrResponse {
    pub body: String,
}

pub fn load_cassette(name: &str) -> VcrCassette {
    let path = cassette_path(name);
    let raw = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("failed to read cassette {}: {err}", path.display()));
    serde_yaml::from_str::<VcrCassette>(&raw)
        .unwrap_or_else(|err| panic!("failed to parse cassette {}: {err}", path.display()))
}

pub fn parse_recorded_json(raw_body: &str) -> Value {
    serde_json::from_str::<Value>(raw_body)
        .unwrap_or_else(|err| panic!("failed to parse recorded json body: {err}"))
}

pub fn cassette_stop_reasons(cassette: &VcrCassette) -> Vec<String> {
    cassette
        .interactions
        .iter()
        .filter_map(|interaction| {
            parse_recorded_json(&interaction.response.body)
                .get("stop_reason")
                .and_then(Value::as_str)
                .map(ToString::to_string)
        })
        .collect()
}

pub fn cassette_tool_use_count(cassette: &VcrCassette) -> usize {
    cassette
        .interactions
        .iter()
        .map(|interaction| {
            parse_recorded_json(&interaction.response.body)
                .get("content")
                .and_then(Value::as_array)
                .map(|blocks| {
                    blocks
                        .iter()
                        .filter(|block| {
                            block.get("type").and_then(Value::as_str) == Some("tool_use")
                        })
                        .count()
                })
                .unwrap_or(0)
        })
        .sum()
}

pub fn cassette_has_error_tool_result(cassette: &VcrCassette) -> bool {
    cassette.interactions.iter().any(|interaction| {
        parse_recorded_json(&interaction.request.body)
            .get("messages")
            .and_then(Value::as_array)
            .map(|messages| {
                messages.iter().any(|message| {
                    message
                        .get("content")
                        .and_then(Value::as_array)
                        .map(|content| {
                            content.iter().any(|block| {
                                block.get("type").and_then(Value::as_str) == Some("tool_result")
                                    && block.get("is_error").and_then(Value::as_bool) == Some(true)
                            })
                        })
                        .unwrap_or(false)
                })
            })
            .unwrap_or(false)
    })
}

pub fn compare_golden_json(name: &str, actual: &Value) {
    let serialized = serde_json::to_string_pretty(actual)
        .unwrap_or_else(|err| panic!("failed to serialize json golden {name}: {err}"));
    compare_golden(name, &format!("{serialized}\n"));
}

pub fn deterministic_lines(lines: &[&str]) -> Vec<Result<String, String>> {
    lines.iter().map(|line| Ok((*line).to_string())).collect()
}

fn fixture_file_path(dir: &str, name: &str, extension: &str) -> PathBuf {
    let filename = normalize_fixture_name(name);
    let extension_suffix = format!(".{extension}");
    let filename = if filename.ends_with(&extension_suffix) {
        filename
    } else {
        format!("{filename}{extension_suffix}")
    };

    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("testdata")
        .join(dir)
        .join(filename)
}

fn normalize_fixture_name(name: &str) -> String {
    let normalized: String = name
        .chars()
        .map(|ch| match ch {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '.' | '-' | '_' => ch,
            _ => '_',
        })
        .collect();

    let trimmed = normalized.trim_matches(|ch| ch == '_' || ch == '.');
    if trimmed.is_empty() {
        "fixture".to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::{Mutex, OnceLock};

    fn env_lock() -> &'static Mutex<()> {
        static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        LOCK.get_or_init(|| Mutex::new(()))
    }

    struct EnvVarGuard {
        key: &'static str,
        old: Option<std::ffi::OsString>,
    }

    impl EnvVarGuard {
        fn set(key: &'static str, value: Option<&str>) -> Self {
            let old = env::var_os(key);
            match value {
                Some(val) => env::set_var(key, val),
                None => env::remove_var(key),
            }
            Self { key, old }
        }
    }

    impl Drop for EnvVarGuard {
        fn drop(&mut self) {
            if let Some(value) = self.old.as_ref() {
                env::set_var(self.key, value);
            } else {
                env::remove_var(self.key);
            }
        }
    }

    #[test]
    fn mock_server_url_uses_default_when_unset() {
        let _lock = env_lock().lock().unwrap();
        let _base_url_guard = EnvVarGuard::set("TEST_API_BASE_URL", None);

        assert_eq!(mock_server_url(), "http://127.0.0.1:4010");
    }

    #[test]
    fn mock_server_url_prefers_environment_override() {
        let _lock = env_lock().lock().unwrap();
        let _base_url_guard = EnvVarGuard::set("TEST_API_BASE_URL", Some("http://127.0.0.1:4999"));

        assert_eq!(mock_server_url(), "http://127.0.0.1:4999");
    }

    #[test]
    fn should_skip_mock_checks_env_presence() {
        let _lock = env_lock().lock().unwrap();
        let _skip_guard = EnvVarGuard::set("SKIP_MOCK_TESTS", None);
        assert!(!should_skip_mock());

        let _skip_guard = EnvVarGuard::set("SKIP_MOCK_TESTS", Some("0"));
        assert!(should_skip_mock());
    }

    #[test]
    fn cassette_path_is_deterministic_and_sanitized() {
        let expected = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("testdata")
            .join("cassettes")
            .join("tool_runner_step_1.yaml");

        assert_eq!(cassette_path("tool/runner step 1"), expected);
    }

    #[test]
    fn compare_golden_matches_baseline_fixture() {
        let _lock = env_lock().lock().unwrap();
        let _update_guard = EnvVarGuard::set("UPDATE_GOLDEN", None);

        compare_golden("common_baseline", "baseline fixture\n");
    }

    #[test]
    fn compare_golden_panics_on_mismatch() {
        let _lock = env_lock().lock().unwrap();
        let _update_guard = EnvVarGuard::set("UPDATE_GOLDEN", None);

        let result = std::panic::catch_unwind(|| {
            compare_golden("common_baseline", "different value\n");
        });

        assert!(result.is_err());
    }

    #[test]
    fn compare_golden_writes_fixture_when_update_mode_is_enabled() {
        let _lock = env_lock().lock().unwrap();
        let temp_name = "common_update_mode_temp";
        let temp_path = fixture_file_path("golden", temp_name, "golden");

        if temp_path.exists() {
            fs::remove_file(&temp_path).unwrap();
        }

        let _update_guard = EnvVarGuard::set("UPDATE_GOLDEN", Some("1"));
        compare_golden(temp_name, "temp fixture\n");
        drop(_update_guard);

        compare_golden(temp_name, "temp fixture\n");

        fs::remove_file(temp_path).unwrap();
    }

    #[test]
    fn deterministic_lines_wraps_strings_in_ok_results() {
        let lines = deterministic_lines(&["one", "two"]);

        assert_eq!(lines, vec![Ok("one".to_string()), Ok("two".to_string())]);
    }

    #[test]
    fn load_cassette_reads_vcr_fixture() {
        let cassette = load_cassette("tool_runner_basic");
        assert_eq!(cassette.version, 1);
        assert_eq!(cassette.interactions.len(), 2);
    }

    #[test]
    fn cassette_helpers_extract_expected_signals() {
        let cassette = load_cassette("tool_runner_tool_call_error");
        assert!(cassette_has_error_tool_result(&cassette));
        assert!(cassette_tool_use_count(&cassette) >= 2);
        assert!(cassette_stop_reasons(&cassette).contains(&"end_turn".to_string()));
    }
}
