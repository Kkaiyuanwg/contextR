use std::collections::HashSet;

use crate::{MenuItem, RustextError};

pub trait Plugin: Send + Sync {
    fn register(&self, menus: &mut MenuRegistry) -> Result<(), RustextError>;
}

#[derive(Default)]
pub struct MenuRegistry {
    menus: Vec<MenuItem>,
    ids: HashSet<String>,
}

impl MenuRegistry {
    pub fn add(&mut self, menu: MenuItem) -> Result<(), RustextError> {
        if self.ids.contains(&menu.id) {
            return Err(RustextError::InvalidConfig(format!(
                "duplicate plugin menu id '{}'",
                menu.id
            )));
        }
        let config = crate::Config {
            version: 1,
            menus: vec![menu.clone()],
        };
        config.validate()?;
        self.ids.insert(menu.id.clone());
        self.menus.push(menu);
        Ok(())
    }

    pub(crate) fn into_menus(self) -> Vec<MenuItem> {
        self.menus
    }
}
