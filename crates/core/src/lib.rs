#![forbid(unsafe_code)]
pub mod compatibility;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    Light,
    Dark,
    #[default]
    System,
}
impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::System => "system",
        }
    }
    pub fn parse(value: &str) -> Result<Self, CoreError> {
        match value {
            "light" => Ok(Self::Light),
            "dark" => Ok(Self::Dark),
            "system" => Ok(Self::System),
            _ => Err(CoreError::InvalidSetting),
        }
    }
}
#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("Invalid setting")]
    InvalidSetting,
    #[error("Platform feature unavailable")]
    Unsupported,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlatformFacts {
    pub os: String,
    pub architecture: String,
    pub logical_processors: Option<u32>,
    pub total_memory_bytes: Option<u64>,
    pub native_adapter: bool,
}
pub trait PlatformAdapter: Send + Sync {
    fn facts(&self) -> PlatformFacts;
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Event {
    pub id: i64,
    pub created_at: String,
    pub kind: String,
    pub message: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dashboard {
    pub version: String,
    pub schema_version: u32,
    pub platform: PlatformFacts,
    pub theme: Theme,
    pub events: Vec<Event>,
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn themes_roundtrip() {
        for t in [Theme::Light, Theme::Dark, Theme::System] {
            assert_eq!(Theme::parse(t.as_str()).unwrap(), t);
        }
    }
    #[test]
    fn invalid_theme_rejected() {
        for value in ["", "Dark", "dark;command", "../x"] {
            assert!(Theme::parse(value).is_err());
        }
    }
    #[test]
    fn portable_contract_mock() {
        struct Fake;
        impl PlatformAdapter for Fake {
            fn facts(&self) -> PlatformFacts {
                PlatformFacts {
                    os: "test".into(),
                    architecture: "unknown".into(),
                    logical_processors: None,
                    total_memory_bytes: None,
                    native_adapter: false,
                }
            }
        }
        let p: Box<dyn PlatformAdapter> = Box::new(Fake);
        assert_eq!(p.facts().total_memory_bytes, None);
    }
}
