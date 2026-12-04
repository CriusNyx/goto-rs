use crate::error::AppError;

use derive_more::Constructor;
use serde_json::{Map, Value};
#[cfg(test)]
#[cfg(test)]
use std::rc::Rc;
#[cfg(test)]
use std::{cell::RefCell, collections::HashMap};
use std::{
    env::{self},
    fs,
    path::PathBuf,
};

const CONFIG_FILE_NAME: &str = ".gotoConfig.json";
const OUTPUT_FILE_PATH: &str = "/tmp/goto.output";

impl dyn Platform {
    /// Parse the config file on disk, or return an empty file if it's not valid.
    pub fn parse_config_file_or_create_empty(&self) -> Value {
        fn empty_config() -> Value {
            Value::Object(Map::new())
        }
        let mut value = self.parse_config_file().unwrap_or_else(|_| empty_config());
        if !value.is_object() {
            value = empty_config()
        }
        value
    }

    /// Parse the config file on disk, returning it's contents if successful.
    pub fn parse_config_file(&self) -> Result<Value, AppError> {
        let json = self.read_config_file()?;

        serde_json::from_str(&json).map_err(|_| AppError::FailedToParseConfig)
    }
}

/// Encapsulates platform logic so that it can be swapped out for testing.
pub trait Platform {
    /// Get a variable from the environment.
    fn var(&self, key: &str) -> Result<String, AppError>;
    /// Get the current directory from the environment.
    fn current_dir(&self) -> Result<String, AppError>;
    /// Read the config file from the disk.
    fn read_config_file(&self) -> Result<String, AppError>;
    /// Write new config file to the disk.
    fn write_config_file(&self, value: &str) -> Result<(), AppError>;
    /// Write output file for shell script to find.
    fn write_output_file(&self, value: &str) -> Result<(), AppError>;
}

/// Default platform for production.
#[derive(Constructor)]
pub struct AppPlatform {}

impl AppPlatform {
    /// Get the path for the config file.
    fn get_config_file_path(&self) -> Result<String, AppError> {
        join_paths(&[&self.get_config_folder()?, CONFIG_FILE_NAME])
    }

    /// Get path for config file.
    fn get_config_folder(&self) -> Result<String, AppError> {
        if let Ok(value) = self.var("XDG_CONFIG_HOME") {
            return Ok(value);
        }

        let home_dir = self.var("HOME").unwrap_or("".to_string());

        join_paths(&[&home_dir, ".config"])
    }
}

impl Platform for AppPlatform {
    fn var(&self, key: &str) -> Result<String, AppError> {
        env::var(key).map_err(|_| AppError::FailedToReadEnvironment)
    }

    fn current_dir(&self) -> Result<String, AppError> {
        env::current_dir()
            .map_err(|_| AppError::FailedToReadEnvironment)?
            .to_str()
            .ok_or(AppError::FailedToReadEnvironment)
            .map(str::to_owned)
    }

    fn read_config_file(&self) -> Result<String, AppError> {
        let path = self.get_config_file_path()?;
        fs::read_to_string(path).map_err(|_| AppError::FailedToReadConfigFile)
    }

    fn write_config_file(&self, value: &str) -> Result<(), AppError> {
        let path = self.get_config_file_path()?;
        fs::write(path, value).map_err(|_| AppError::FailedToWriteConfigFile)
    }

    fn write_output_file(&self, value: &str) -> Result<(), AppError> {
        fs::write(OUTPUT_FILE_PATH, value).map_err(|_| AppError::FailedToWriteOutputFile)
    }
}

/// Platform for testing the app.
#[cfg(test)]
pub struct TestPlatform {
    /// App environment variables.
    pub environment_variables: HashMap<String, String>,
    /// App config.
    pub config: RefCell<String>,
    /// App output.
    pub output: RefCell<String>,
}

#[cfg(test)]
impl TestPlatform {
    #[cfg(test)]
    pub fn new(map: HashMap<String, String>, config: RefCell<String>) -> Rc<TestPlatform> {
        TestPlatform {
            environment_variables: map,
            config,
            output: RefCell::new("".to_string()),
        }
        .into()
    }
}

#[cfg(test)]
impl Platform for Rc<TestPlatform> {
    fn var(&self, key: &str) -> Result<String, AppError> {
        self.environment_variables
            .get(key)
            .cloned()
            .ok_or_else(|| AppError::FailedToReadEnvironment)
    }

    fn current_dir(&self) -> Result<String, AppError> {
        Ok("/tests".to_owned())
    }

    fn read_config_file(&self) -> Result<String, AppError> {
        Ok(self.config.borrow().to_owned())
    }

    fn write_config_file(&self, value: &str) -> Result<(), AppError> {
        self.config.replace(value.to_owned());
        Ok(())
    }

    fn write_output_file(&self, value: &str) -> Result<(), AppError> {
        self.output.replace(value.to_owned());
        Ok(())
    }
}

/// Join two string paths.
pub fn join_paths(vals: &[&str]) -> Result<String, AppError> {
    vals.iter()
        .fold(PathBuf::new(), |acc, el| acc.join(el))
        .to_str()
        .map(str::to_owned)
        .ok_or_else(|| AppError::FailedToJoinPaths)
}
