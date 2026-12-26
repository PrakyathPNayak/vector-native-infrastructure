//! Server configuration types and loading helpers.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::VecInfraError;

/// Default path for the server configuration file.
pub const DEFAULT_CONFIG_PATH: &str = "config/default.toml";

/// Configuration for the VecInfra HTTP server.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ServerConfig {
    /// Bind address (e.g., "0.0.0.0").
    pub host: String,
    /// Listen port.
    pub port: u16,
    /// Data directory for persistence (reserved for future use).
    pub data_dir: String,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "0.0.0.0".to_string(),
            port: 8080,
            data_dir: "./data".to_string(),
        }
    }
}

impl ServerConfig {
    /// Return the socket bind address as `host:port`.
    pub fn bind_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }

    /// Load configuration from `VECINFRA_CONFIG` (or `config/default.toml` if present)
    /// and apply environment variable overrides (`VECINFRA_HOST`, `VECINFRA_PORT`,
    /// `VECINFRA_DATA_DIR`).
    pub fn load() -> Result<Self, VecInfraError> {
        let explicit_path = std::env::var("VECINFRA_CONFIG")
            .ok()
            .filter(|v| !v.is_empty());

        let toml_content = match explicit_path {
            Some(path) => {
                let content = std::fs::read_to_string(&path).map_err(|e| {
                    VecInfraError::InvalidRequest(format!(
                        "failed to read config file '{path}': {e}"
                    ))
                })?;
                Some(content)
            }
            None => match std::fs::read_to_string(Path::new(DEFAULT_CONFIG_PATH)) {
                Ok(content) => Some(content),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                Err(e) => {
                    return Err(VecInfraError::InvalidRequest(format!(
                        "failed to read default config file '{DEFAULT_CONFIG_PATH}': {e}"
                    )));
                }
            },
        };

        Self::from_toml_and_env(toml_content.as_deref(), |key| std::env::var(key).ok())
    }

    /// Build a [`ServerConfig`] from optional TOML text and an environment lookup function.
    pub fn from_toml_and_env(
        toml_content: Option<&str>,
        get_env: impl Fn(&str) -> Option<String>,
    ) -> Result<Self, VecInfraError> {
        let mut config = Self::default();

        if let Some(content) = toml_content {
            config.apply_toml(content)?;
        }

        if let Some(host) = get_env("VECINFRA_HOST").filter(|v| !v.is_empty()) {
            config.host = host;
        }
        if let Some(port_str) = get_env("VECINFRA_PORT").filter(|v| !v.is_empty()) {
            config.port = parse_port(&port_str, "VECINFRA_PORT")?;
        }
        if let Some(data_dir) = get_env("VECINFRA_DATA_DIR").filter(|v| !v.is_empty()) {
            config.data_dir = data_dir;
        }

        Ok(config)
    }

    fn apply_toml(&mut self, content: &str) -> Result<(), VecInfraError> {
        let mut in_server_section = false;

        for (idx, raw_line) in content.lines().enumerate() {
            let line = strip_toml_comment(raw_line).trim();
            if line.is_empty() {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                let section = line[1..line.len() - 1].trim();
                in_server_section = section == "server";
                continue;
            }
            if !in_server_section {
                continue;
            }

            let Some((key, raw_value)) = line.split_once('=') else {
                return Err(VecInfraError::InvalidRequest(format!(
                    "invalid config entry on line {}: expected key = value",
                    idx + 1
                )));
            };
            let key = key.trim();
            let raw_value = raw_value.trim();

            match key {
                "host" => {
                    self.host = parse_toml_string(raw_value, idx + 1)?;
                }
                "port" => {
                    self.port = parse_port(raw_value, &format!("config line {}", idx + 1))?;
                }
                "data_dir" => {
                    self.data_dir = parse_toml_string(raw_value, idx + 1)?;
                }
                _ => {}
            }
        }

        Ok(())
    }
}

fn strip_toml_comment(line: &str) -> &str {
    let mut in_double_quotes = false;
    let mut in_single_quotes = false;
    let mut escaped = false;

    for (idx, ch) in line.char_indices() {
        if in_double_quotes {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_double_quotes = false;
            }
        } else if in_single_quotes {
            if ch == '\'' {
                in_single_quotes = false;
            }
        } else {
            match ch {
                '"' => in_double_quotes = true,
                '\'' => in_single_quotes = true,
                '#' => return &line[..idx],
                _ => {}
            }
        }
    }

    line
}

fn parse_toml_string(raw: &str, line_num: usize) -> Result<String, VecInfraError> {
    let double_quoted = raw.len() >= 2 && raw.starts_with('"') && raw.ends_with('"');
    let single_quoted = raw.len() >= 2 && raw.starts_with('\'') && raw.ends_with('\'');
    if double_quoted || single_quoted {
        Ok(raw[1..raw.len() - 1].to_string())
    } else {
        Err(VecInfraError::InvalidRequest(format!(
            "invalid string value on line {line_num}: expected quoted string"
        )))
    }
}

fn parse_port(raw: &str, source: &str) -> Result<u16, VecInfraError> {
    raw.parse::<u16>()
        .map_err(|e| VecInfraError::InvalidRequest(format!("invalid port in {source}: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let cfg = ServerConfig::from_toml_and_env(None, |_| None).unwrap();
        assert_eq!(cfg, ServerConfig::default());
        assert_eq!(cfg.bind_addr(), "0.0.0.0:8080");
    }

    #[test]
    fn test_parse_toml_config() {
        let toml = r#"
# Server configuration
[server]
host = "127.0.0.1" # loopback
port = 9090
data_dir = '/var/lib/vecinfra'

[other]
host = "ignored"
"#;
        let cfg = ServerConfig::from_toml_and_env(Some(toml), |_| None).unwrap();
        assert_eq!(cfg.host, "127.0.0.1");
        assert_eq!(cfg.port, 9090);
        assert_eq!(cfg.data_dir, "/var/lib/vecinfra");
        assert_eq!(cfg.bind_addr(), "127.0.0.1:9090");
    }

    #[test]
    fn test_env_overrides_toml() {
        let toml = r#"
[server]
host = "127.0.0.1"
port = 9090
data_dir = "./old"
"#;
        let cfg = ServerConfig::from_toml_and_env(Some(toml), |key| match key {
            "VECINFRA_HOST" => Some("0.0.0.0".to_string()),
            "VECINFRA_PORT" => Some("7070".to_string()),
            "VECINFRA_DATA_DIR" => Some("/tmp/vec".to_string()),
            _ => None,
        })
        .unwrap();
        assert_eq!(cfg.host, "0.0.0.0");
        assert_eq!(cfg.port, 7070);
        assert_eq!(cfg.data_dir, "/tmp/vec");
    }

    #[test]
    fn test_invalid_port_rejected() {
        let err = ServerConfig::from_toml_and_env(Some("[server]\nport = 99999\n"), |_| None);
        assert!(matches!(err, Err(VecInfraError::InvalidRequest(_))));

        let err = ServerConfig::from_toml_and_env(None, |key| {
            if key == "VECINFRA_PORT" {
                Some("abc".to_string())
            } else {
                None
            }
        });
        assert!(matches!(err, Err(VecInfraError::InvalidRequest(_))));
    }
}
