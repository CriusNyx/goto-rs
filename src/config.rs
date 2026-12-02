use derive_more::Constructor;
use serde_json::{Map, Value};
use std::{
    env, fs,
    path::PathBuf,
    sync::{LazyLock, Mutex, MutexGuard},
};

const CONFIG_FILE_NAME: &str = ".gotoConfig.json";

static GLOBAL_CONFIG: LazyLock<Mutex<Config>> = LazyLock::new(|| Config::new().into());

#[derive(Constructor, Clone)]
pub struct ConfigValue {
    pub key: String,
    pub path: String,
}

#[derive(Debug)]
pub struct Config {
    pub value: Value,
}

pub fn join_paths(vals: &[&str]) -> Option<String> {
    vals.iter()
        .fold(PathBuf::new(), |acc, el| acc.join(el))
        .to_str()
        .map(str::to_owned)
}

impl Config {
    pub fn try_borrow<'a>() -> Option<MutexGuard<'a, Config>> {
        GLOBAL_CONFIG.try_lock().ok()
    }

    pub fn force_borrow<'a>() -> MutexGuard<'a, Config> {
        Config::try_borrow().expect("Could not open config")
    }

    fn new() -> Config {
        Config {
            value: Config::open_config_file(),
        }
    }

    fn get_config_folder() -> String {
        if let Ok(value) = env::var("XDG_CONFIG_HOME") {
            return value;
        }

        let home_dir = env::var("HOME").unwrap_or("".to_string());

        join_paths(&[&home_dir, ".config"]).expect("Could not find config directory.")
    }

    fn get_config_file_path() -> String {
        join_paths(&[&Config::get_config_folder(), CONFIG_FILE_NAME])
            .expect("Could not find config file.")
    }

    fn open_config_file() -> Value {
        let path = Config::get_config_file_path();
        let json = fs::read_to_string(path).expect("Could not read config file.");
        fn empty_config() -> Value {
            Value::Object(Map::new())
        }
        let mut value = serde_json::from_str(&json).unwrap_or_else(|_| empty_config());
        if !value.is_object() {
            value = empty_config()
        }
        value
    }

    pub fn save(&self) {
        let path = Config::get_config_file_path();
        let json = serde_json::to_string(&self.value).expect("Could not serialize config.");
        fs::write(path, json).expect("Could not write to config file.");
    }

    fn get_directories_mut<'a>(&'a mut self) -> &'a mut Value {
        self.value
            .get_or_insert_with_mut("directories")
            .expect("Could not get directories")
    }

    fn get_directories_map_mut<'a>(&'a mut self) -> &'a mut Map<String, Value> {
        self.get_directories_mut()
            .as_object_mut()
            .expect("Could not get directories")
    }

    pub fn get_directory_for_key(&mut self, key: &str) -> Option<String> {
        let obj = self.get_directories_map_mut();
        let val = obj.get(key)?;
        val.as_str().map(str::to_owned)
    }

    pub fn set_directory_for_key(&mut self, key: &str, value: &str) {
        let directories = self.get_directories_map_mut();
        directories.insert(key.to_owned(), value.to_owned().into());
    }

    pub fn remove_directory_for_key(&mut self, key: &str) {
        let directories = self.get_directories_map_mut();
        directories.remove(key);
    }

    pub fn list(&mut self) -> Vec<ConfigValue> {
        let directories = self.get_directories_map_mut();
        directories
            .iter()
            .map(|(key, value)| {
                ConfigValue::new(key.clone(), value.as_str().unwrap_or_default().to_owned())
            })
            .collect::<Vec<_>>()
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
