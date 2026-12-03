use derive_more::Constructor;
use serde_json::{Map, Value};
use std::rc::Weak;

use crate::{app::App, error::AppError};

#[derive(Constructor, Clone)]
pub struct ConfigValue {
    pub key: String,
    pub path: String,
}

#[derive(Debug)]
pub struct Config {
    pub app: Weak<App>,
    pub value: Value,
}

impl Config {
    pub fn new(app: Weak<App>, value: Value) -> Config {
        Config { app, value }
    }

    pub fn save(&self) -> Result<(), AppError> {
        let json =
            serde_json::to_string(&self.value).map_err(|_| AppError::FailedToSerializeConfig)?;
        self.app
            .upgrade()
            .ok_or_else(|| AppError::FailedToDereferenceApp)?
            .environment
            .write_config_file(&json)
    }

    fn get_directories_mut<'a>(&'a mut self) -> Result<&'a mut Value, AppError> {
        self.value
            .get_or_insert_with_mut("directories")
            .ok_or_else(|| AppError::FailedToGetConfigDirectory)
    }

    fn get_directories_map_mut<'a>(&'a mut self) -> Result<&'a mut Map<String, Value>, AppError> {
        self.get_directories_mut()?
            .as_object_mut()
            .ok_or_else(|| AppError::FailedToGetConfigDirectory)
    }

    pub fn get_directory_for_key(&mut self, key: &str) -> Result<Option<String>, AppError> {
        let obj = self.get_directories_map_mut()?;

        Ok(obj
            .get(key)
            .map(|val| val.as_str().unwrap_or_default().to_owned()))
    }

    pub fn set_directory_for_key(&mut self, key: &str, value: &str) -> Result<(), AppError> {
        let directories = self.get_directories_map_mut()?;
        directories.insert(key.to_owned(), value.to_owned().into());
        Ok(())
    }

    pub fn remove_directory_for_key(&mut self, key: &str) -> Result<(), AppError> {
        let directories = self.get_directories_map_mut()?;
        directories.remove(key);
        Ok(())
    }

    pub fn list(&mut self) -> Result<Vec<ConfigValue>, AppError> {
        let directories = self.get_directories_map_mut()?;
        Ok(directories
            .iter()
            .map(|(key, value)| {
                ConfigValue::new(key.clone(), value.as_str().unwrap_or_default().to_owned())
            })
            .collect::<Vec<_>>())
    }
}

trait GetOrInsertWith<Key> {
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
