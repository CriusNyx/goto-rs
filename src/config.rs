use derive_more::Constructor;
use serde_json::{Map, Value};
use std::{
    env, fs,
    path::PathBuf,
    sync::{LazyLock, Mutex, MutexGuard},
};

use crate::error::AppError;

const CONFIG_FILE_NAME: &str = ".gotoConfig.json";

static GLOBAL_CONFIG: LazyLock<Mutex<Config>> = LazyLock::new(|| Config::new().unwrap().into());

#[derive(Constructor, Clone)]
pub struct ConfigValue {
    pub key: String,
    pub path: String,
}

#[derive(Debug)]
pub struct Config {
    pub value: Value,
}

pub fn join_paths(vals: &[&str]) -> Result<String, AppError> {
    vals.iter()
        .fold(PathBuf::new(), |acc, el| acc.join(el))
        .to_str()
        .map(str::to_owned)
        .ok_or_else(|| AppError::FailedToJoinPaths)
}

impl Config {
    pub fn borrow<'a>() -> Result<MutexGuard<'a, Config>, AppError> {
        GLOBAL_CONFIG
            .try_lock()
            .map_err(|_| AppError::FailedToReadConfigFile)
    }

    fn new() -> Result<Config, AppError> {
        Ok(Config {
            value: Config::open_config_file()?,
        })
    }

    fn get_config_folder() -> Result<String, AppError> {
        if let Ok(value) = env::var("XDG_CONFIG_HOME") {
            return Ok(value);
        }

        let home_dir = env::var("HOME").unwrap_or("".to_string());

        join_paths(&[&home_dir, ".config"])
    }

    fn get_config_file_path() -> Result<String, AppError> {
        join_paths(&[&Config::get_config_folder()?, CONFIG_FILE_NAME])
    }

    fn open_config_file() -> Result<Value, AppError> {
        let path = Config::get_config_file_path()?;
        let json = fs::read_to_string(path).map_err(|_| AppError::FailedToReadConfigFile)?;
        fn empty_config() -> Value {
            Value::Object(Map::new())
        }
        let mut value = serde_json::from_str(&json).unwrap_or_else(|_| empty_config());
        if !value.is_object() {
            value = empty_config()
        }
        Ok(value)
    }

    pub fn save(&self) -> Result<(), AppError> {
        let path = Config::get_config_file_path()?;
        let json =
            serde_json::to_string(&self.value).map_err(|_| AppError::FailedToSerializeConfig)?;
        fs::write(path, json).map_err(|_| AppError::FailedToWriteConfigFile)?;
        Ok(())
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
