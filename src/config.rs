use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub merino: Endpoint,
    pub smb: SmbTarget,
}

impl Config {
    pub fn from_toml(source: &str) -> Result<Self, ConfigError> {
        let config: Self = toml::from_str(source)?;
        config.validate()?;
        Ok(config)
    }

    pub fn to_toml(&self) -> Result<String, ConfigError> {
        self.validate()?;
        Ok(toml::to_string_pretty(self)?)
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        self.merino.validate("merino")?;
        self.smb.validate()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Endpoint {
    pub host: String,
    pub port: u16,
}

impl Endpoint {
    fn validate(&self, field: &'static str) -> Result<(), ConfigError> {
        validate_host(field, &self.host)?;
        if self.port == 0 {
            return Err(ConfigError::InvalidField(
                field,
                "port must be between 1 and 65535",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SmbTarget {
    pub host: String,
    pub port: u16,
    pub share: String,
    pub credentials: Credentials,
}

impl SmbTarget {
    fn validate(&self) -> Result<(), ConfigError> {
        validate_host("smb.host", &self.host)?;
        if self.port == 0 {
            return Err(ConfigError::InvalidField(
                "smb.port",
                "port must be between 1 and 65535",
            ));
        }
        if self.share.trim().is_empty()
            || self.share.contains(['/', '\\'])
            || self.share.chars().any(char::is_control)
        {
            return Err(ConfigError::InvalidField(
                "smb.share",
                "share must be a non-empty name, not a path",
            ));
        }
        self.credentials.validate()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Credentials {
    pub username: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    pub password_env: String,
}

impl Credentials {
    fn validate(&self) -> Result<(), ConfigError> {
        if self.username.trim().is_empty() || self.username.chars().any(char::is_control) {
            return Err(ConfigError::InvalidField(
                "smb.credentials.username",
                "username must be non-empty and contain no control characters",
            ));
        }
        if self
            .domain
            .as_ref()
            .is_some_and(|domain| domain.trim().is_empty() || domain.chars().any(char::is_control))
        {
            return Err(ConfigError::InvalidField(
                "smb.credentials.domain",
                "domain must be non-empty and contain no control characters",
            ));
        }
        if !valid_env_name(&self.password_env) {
            return Err(ConfigError::InvalidField(
                "smb.credentials.password_env",
                "must be a valid environment variable name",
            ));
        }
        Ok(())
    }
}

fn validate_host(field: &'static str, host: &str) -> Result<(), ConfigError> {
    if host.trim().is_empty()
        || host.chars().any(char::is_whitespace)
        || host.chars().any(char::is_control)
        || host.contains(['/', '\\'])
    {
        return Err(ConfigError::InvalidField(
            field,
            "host must be a non-empty hostname or IP address",
        ));
    }
    Ok(())
}

fn valid_env_name(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("invalid configuration field `{0}`: {1}")]
    InvalidField(&'static str, &'static str),
    #[error("invalid TOML configuration: {0}")]
    Toml(#[from] toml::de::Error),
    #[error("failed to serialize TOML configuration: {0}")]
    Serialize(#[from] toml::ser::Error),
}
