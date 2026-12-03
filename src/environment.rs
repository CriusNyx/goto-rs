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

impl dyn Environment {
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

    pub fn parse_config_file(&self) -> Result<Value, AppError> {
        let json = self.read_config_file()?;

        serde_json::from_str(&json).map_err(|_| AppError::FailedToParseConfig)
    }
}

// #[derive(Constructor)]
// pub struct AppStorage {
//     environment: Box<dyn Environment>,
// }

// impl AppStorage {
//     fn get_config_folder(&self) -> Result<String, AppError> {
//         if let Ok(value) = self.environment.var("XDG_CONFIG_HOME") {
//             return Ok(value);
//         }

//         let home_dir = self.environment.var("HOME").unwrap_or("".to_string());

//         join_paths(&[&home_dir, ".config"])
//     }

//     fn get_config_file_path(&self) -> Result<String, AppError> {
//         join_paths(&[&self.get_config_folder()?, CONFIG_FILE_NAME])
//     }
// }

// pub struct TestStorage {
//     config: RefCell<String>,
//     output: RefCell<String>,
// }

// impl TestStorage {
//     #[cfg(test)]
//     pub fn new(config: &str) -> Rc<TestStorage> {
//         TestStorage {
//             config: config.to_owned().into(),
//             output: "".to_owned().into(),
//         }
//         .into()
//     }
// }

// impl Storage for Rc<TestStorage> {
//     fn read_config_file(&self) -> Result<String, AppError> {
//         Ok(self.config.borrow().to_owned())
//     }

//     fn write_config_file(&self, value: &str) -> Result<(), AppError> {
//         self.config.replace(value.to_owned());
//         Ok(())
//     }

//     fn write_output_file(&self, value: &str) -> Result<(), AppError> {
//         self.output.replace(value.to_owned());
//         Ok(())
//     }
// }

pub trait Environment {
    fn var(&self, key: &str) -> Result<String, AppError>;
    fn current_dir(&self) -> Result<String, AppError>;
    fn read_config_file(&self) -> Result<String, AppError>;
    fn write_config_file(&self, value: &str) -> Result<(), AppError>;
    fn write_output_file(&self, value: &str) -> Result<(), AppError>;
}

#[derive(Constructor)]
pub struct AppEnvironment {}

impl AppEnvironment {
    fn get_config_file_path(&self) -> Result<String, AppError> {
        join_paths(&[&self.get_config_folder()?, CONFIG_FILE_NAME])
    }

    fn get_config_folder(&self) -> Result<String, AppError> {
        if let Ok(value) = self.var("XDG_CONFIG_HOME") {
            return Ok(value);
        }

        let home_dir = self.var("HOME").unwrap_or("".to_string());

        join_paths(&[&home_dir, ".config"])
    }
}

impl Environment for AppEnvironment {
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

#[cfg(test)]
pub struct TestEnvironment {
    pub map: HashMap<String, String>,
    config: RefCell<String>,
    output: RefCell<String>,
}

#[cfg(test)]
impl TestEnvironment {
    #[cfg(test)]
    pub fn new(map: HashMap<String, String>, config: RefCell<String>) -> Rc<TestEnvironment> {
        TestEnvironment {
            map,
            config,
            output: RefCell::new("".to_string()),
        }
        .into()
    }
}

#[cfg(test)]
impl Environment for Rc<TestEnvironment> {
    fn var(&self, key: &str) -> Result<String, AppError> {
        self.map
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

pub fn join_paths(vals: &[&str]) -> Result<String, AppError> {
    vals.iter()
        .fold(PathBuf::new(), |acc, el| acc.join(el))
        .to_str()
        .map(str::to_owned)
        .ok_or_else(|| AppError::FailedToJoinPaths)
}
