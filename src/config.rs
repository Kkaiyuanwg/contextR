use serde::Deserialize;
use std::collections::HashSet;

use crate::RustextError;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SelectionKind {
    File,
    Directory,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Command { program: String, args: Vec<String> },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MenuItem {
    pub id: String,
    pub label: String,
    pub contexts: Vec<SelectionKind>,
    #[serde(default)]
    pub extensions: Vec<String>,
    #[serde(default = "default_min_selection")]
    pub min_selection: usize,
    pub max_selection: Option<usize>,
    pub action: Action,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub version: u32,
    pub menus: Vec<MenuItem>,
}

fn default_min_selection() -> usize {
    1
}

impl Config {
    pub fn from_toml(source: &str) -> Result<Self, RustextError> {
        let config: Self = toml::from_str(source)?;
        config.validate()?;
        Ok(config)
    }

    pub fn load(path: impl AsRef<std::path::Path>) -> Result<Self, RustextError> {
        let source = std::fs::read_to_string(path)?;
        Self::from_toml(&source)
    }

    pub fn validate(&self) -> Result<(), RustextError> {
        if self.version != 1 {
            return Err(RustextError::InvalidConfig(format!(
                "unsupported configuration version {}; expected 1",
                self.version
            )));
        }

        let mut ids = HashSet::new();
        for menu in &self.menus {
            if menu.id.trim().is_empty() {
                return Err(RustextError::InvalidConfig(
                    "menu ids must not be empty".into(),
                ));
            }
            if !ids.insert(&menu.id) {
                return Err(RustextError::InvalidConfig(format!(
                    "duplicate menu id '{}'",
                    menu.id
                )));
            }
            if menu.label.trim().is_empty() {
                return Err(RustextError::InvalidConfig(format!(
                    "menu '{}' has an empty label",
                    menu.id
                )));
            }
            if menu.contexts.is_empty() {
                return Err(RustextError::InvalidConfig(format!(
                    "menu '{}' must declare at least one context",
                    menu.id
                )));
            }
            if menu.min_selection == 0
                || menu
                    .max_selection
                    .is_some_and(|max| max < menu.min_selection)
            {
                return Err(RustextError::InvalidConfig(format!(
                    "menu '{}' has an invalid selection range",
                    menu.id
                )));
            }
            let Action::Command { program, .. } = &menu.action;
            if program.trim().is_empty() {
                return Err(RustextError::InvalidConfig(format!(
                    "menu '{}' has an empty command program",
                    menu.id
                )));
            }
        }

        Ok(())
    }
}
