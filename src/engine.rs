use std::path::{Path, PathBuf};

use crate::{Config, MenuItem, RustextError, SelectionKind};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SelectionItem {
    pub path: PathBuf,
    pub kind: SelectionKind,
}

impl SelectionItem {
    pub fn file(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            kind: SelectionKind::File,
        }
    }

    pub fn directory(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            kind: SelectionKind::Directory,
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Context {
    pub selection: Vec<SelectionItem>,
}

pub struct Engine {
    config: Config,
    extensions: Vec<Box<dyn crate::Plugin>>,
}

impl Engine {
    pub fn new(config: Config) -> Result<Self, RustextError> {
        config.validate()?;
        Ok(Self {
            config,
            extensions: Vec::new(),
        })
    }

    pub fn register_plugin(&mut self, plugin: Box<dyn crate::Plugin>) {
        self.extensions.push(plugin);
    }

    pub fn menus_for(&self, context: &Context) -> Vec<&MenuItem> {
        self.config
            .menus
            .iter()
            .filter(|menu| menu.matches(context))
            .collect()
    }

    pub fn plugin_menus_for(&self, context: &Context) -> Result<Vec<MenuItem>, RustextError> {
        let mut registry = crate::MenuRegistry::default();
        for plugin in &self.extensions {
            plugin.register(&mut registry)?;
        }
        Ok(registry
            .into_menus()
            .into_iter()
            .filter(|menu| menu.matches(context))
            .collect())
    }
}

impl MenuItem {
    fn matches(&self, context: &Context) -> bool {
        let selection = &context.selection;
        if selection.len() < self.min_selection
            || self.max_selection.is_some_and(|max| selection.len() > max)
        {
            return false;
        }

        selection.iter().all(|item| {
            self.contexts.contains(&item.kind)
                && (self.extensions.is_empty()
                    || (item.kind == SelectionKind::File
                        && path_has_extension(&item.path, &self.extensions)))
        })
    }
}

fn path_has_extension(path: &Path, extensions: &[String]) -> bool {
    let Some(extension) = path.extension().and_then(|value| value.to_str()) else {
        return false;
    };
    extensions.iter().any(|candidate| {
        candidate
            .trim_start_matches('.')
            .eq_ignore_ascii_case(extension)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> Config {
        Config::from_toml(
            r#"
                version = 1

                [[menus]]
                id = "open-image"
                label = "Open image"
                contexts = ["file"]
                extensions = [".png", "jpg"]
                min_selection = 1
                max_selection = 2
                action = { type = "command", program = "viewer.exe", args = ["{{selected}}"] }
            "#,
        )
        .unwrap()
    }

    #[test]
    fn matches_extension_case_insensitively() {
        let engine = Engine::new(config()).unwrap();
        let context = Context {
            selection: vec![SelectionItem::file("C:\\Images\\PHOTO.PNG")],
        };
        assert_eq!(engine.menus_for(&context).len(), 1);
    }

    #[test]
    fn rejects_mixed_or_out_of_range_selections() {
        let engine = Engine::new(config()).unwrap();
        let mixed = Context {
            selection: vec![
                SelectionItem::file("C:\\Images\\photo.png"),
                SelectionItem::directory("C:\\Images\\folder"),
            ],
        };
        let too_many = Context {
            selection: vec![
                SelectionItem::file("a.png"),
                SelectionItem::file("b.jpg"),
                SelectionItem::file("c.png"),
            ],
        };
        assert!(engine.menus_for(&mixed).is_empty());
        assert!(engine.menus_for(&too_many).is_empty());
    }
}
