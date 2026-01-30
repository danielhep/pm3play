//! Configuration module for the PM3Play departures display.
//!
//! Loads configuration from a TOML file (config.toml) in the current directory.

use serde::Deserialize;
use std::fs;
use std::path::Path;

/// Application configuration
#[derive(Debug, Deserialize)]
pub struct Config {
    /// OpenTripPlanner GraphQL API URL
    pub api_url: String,

    /// Stop ID in format "FeedId:StopId" (e.g., "1:12345")
    pub stop_id: String,

    /// How often to refresh departures (in seconds)
    #[serde(default = "default_refresh_interval")]
    pub refresh_interval: u64,

    /// Number of departures to display
    #[serde(default = "default_num_departures")]
    pub num_departures: i32,

    /// Timezone offset from UTC (hours)
    #[serde(default = "default_timezone_offset")]
    pub timezone_offset: i32,
}

fn default_refresh_interval() -> u64 {
    30
}

fn default_num_departures() -> i32 {
    6
}

fn default_timezone_offset() -> i32 {
    -8 // Pacific Time
}

impl Config {
    /// Load configuration from the config.toml file
    pub fn load() -> Result<Self, ConfigError> {
        Self::load_from_path("config.toml")
    }

    /// Load configuration from a specific path
    pub fn load_from_path<P: AsRef<Path>>(path: P) -> Result<Self, ConfigError> {
        let content = fs::read_to_string(path.as_ref()).map_err(|e| ConfigError::Io {
            path: path.as_ref().display().to_string(),
            error: e,
        })?;

        toml::from_str(&content).map_err(ConfigError::Parse)
    }
}

/// Configuration loading errors
#[derive(Debug)]
pub enum ConfigError {
    /// File I/O error
    Io { path: String, error: std::io::Error },
    /// TOML parsing error
    Parse(toml::de::Error),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::Io { path, error } => {
                write!(f, "Failed to read config file '{}': {}", path, error)
            }
            ConfigError::Parse(e) => write!(f, "Failed to parse config: {}", e),
        }
    }
}

impl std::error::Error for ConfigError {}
