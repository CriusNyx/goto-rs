use derive_more::Constructor;
use serde_json::{Map, Value};
use std::rc::Weak;

use crate::{app::App, error::AppError};

/// A path registered in the config file.
#[derive(Constructor, Clone)]
pub struct ConfigPath {
    /// Key for registered path.
    pub key: String,
    /// Path for registered path.
    pub path: String,
}

/// Encapsulates logic for loading the config.
#[derive(Debug)]
pub struct Config {
    /// Weak reference to the app for referencing other services.
    pub app: Weak<App>,
    /// The current config JSON value.
    pub value: Value,
}

impl Config {
    /// Create a new config.
    pub fn new(app: Weak<App>, value: Value) -> Config {
        Config { app, value }
    }

    /// Save config file.
    pub fn save(&self) -> Result<(), AppError> {
        // Load JSON from disk.
        let json =
            serde_json::to_string(&self.value).map_err(|_| AppError::FailedToSerializeConfig)?;

        // Save the config file to the disk.
        self.app
            .upgrade()
            .ok_or_else(|| AppError::FailedToDereferenceApp)?
            .platform
            .write_config_file(&json)
    }

    /// Get the directories object, or create a new one.
    fn get_directories_mut<'a>(&'a mut self) -> Result<&'a mut Value, AppError> {
        self.value
            .get_or_insert_with_mut("directories")
            .ok_or_else(|| AppError::FailedToGetConfigDirectory)
    }

    /// Get the directories map, or create a new one.
    fn get_directories_map_mut<'a>(&'a mut self) -> Result<&'a mut Map<String, Value>, AppError> {
        self.get_directories_mut()?
            .as_object_mut()
            .ok_or_else(|| AppError::FailedToGetConfigDirectory)
    }

    /// Get the path for the key.
    pub fn resolve_path_for_key(&mut self, key: &str) -> Result<Option<String>, AppError> {
        let obj = self.get_directories_map_mut()?;

        Ok(obj
            .get(key)
            .map(|val| val.as_str().unwrap_or_default().to_owned()))
    }

    /// set path for the key.
    pub fn set_path_for_key(&mut self, key: &str, value: &str) -> Result<(), AppError> {
        let directories = self.get_directories_map_mut()?;
        directories.insert(key.to_owned(), value.to_owned().into());
        Ok(())
    }

    /// Remove path for the key.
    pub fn remove_path_for_key(&mut self, key: &str) -> Result<(), AppError> {
        let directories = self.get_directories_map_mut()?;
        let removed = directories.remove(key);
        if removed.is_none() {
            return Err(AppError::CouldNotFindPathInGotoTable {
                path: key.to_owned(),
            });
        }
        Ok(())
    }

    /// List all key/path pairs.
    pub fn list(&mut self) -> Result<Vec<ConfigPath>, AppError> {
        let directories = self.get_directories_map_mut()?;

        Ok(directories
            .iter()
            .map(|(key, value)| {
                ConfigPath::new(key.clone(), value.as_str().unwrap_or_default().to_owned())
            })
            .collect::<Vec<_>>())
    }
}

/// Helper trait for working with json files.
trait GetOrInsertWith<Key> {
    /// Get a dictionary from the value, or generate a new value.
    fn get_or_insert_with_mut<'a>(&'a mut self, key: Key) -> Option<&'a mut Self>;
}

impl<T: Into<String>> GetOrInsertWith<T> for Value {
    fn get_or_insert_with_mut<'a>(&'a mut self, key: T) -> Option<&'a mut Self> {
        if let Some(map) = self.as_object_mut() {
            return Some(map.entry(key).or_insert_with(|| Value::Object(Map::new())));
        };
        None
    }
}
