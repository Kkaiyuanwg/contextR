use thiserror::Error;

#[derive(Debug, Error)]
pub enum RustextError {
    #[error("failed to read configuration: {0}")]
    ReadConfig(#[from] std::io::Error),
    #[error("invalid TOML configuration: {0}")]
    ParseConfig(#[from] toml::de::Error),
    #[error("invalid configuration: {0}")]
    InvalidConfig(String),
}
