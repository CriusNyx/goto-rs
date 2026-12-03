use crate::error::AppError;

use derive_more::Constructor;
use std::env::{self};
#[cfg(test)]
use std::{collections::HashMap, rc::Rc};

pub trait Environment {
    fn var(&self, key: &str) -> Result<String, AppError>;
    fn current_dir(&self) -> Result<String, AppError>;
}

#[derive(Constructor)]
pub struct AppEnvironment {}

impl Environment for AppEnvironment {
    fn var(&self, key: &str) -> Result<String, AppError> {
        env::var(key).map_err(|_| AppError::FailedToReadEnvironment)
    }

    fn current_dir(&self) -> Result<String, AppError> {
        env::current_dir()
            .map_err(|_| AppError::FailedToReadEnvironment)
            .and_then(|x| {
                x.to_str()
                    .ok_or_else(|| AppError::FailedToReadEnvironment)
                    .map(str::to_owned)
            })
    }
}

#[cfg(test)]
pub struct TestEnvironment {
    pub map: HashMap<String, String>,
}

#[cfg(test)]
impl TestEnvironment {
    #[cfg(test)]
    pub fn new(map: HashMap<String, String>) -> Rc<TestEnvironment> {
        TestEnvironment { map }.into()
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
}
