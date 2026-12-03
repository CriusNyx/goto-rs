use colored::Colorize;
use regex::regex;
use std::{cell::RefCell, path::Path, rc::Rc};

use crate::{
    cli::{CLI, CLISubcommand},
    config::Config,
    environment::Environment,
    error::AppError,
    storage::{Storage, join_paths},
};

pub struct App {
    pub storage: Box<dyn Storage>,
    pub environment: Box<dyn Environment>,
    pub config: RefCell<Config>,
}

impl App {
    pub fn new(
        storage: Box<dyn Storage>,
        environment: Box<dyn Environment>,
    ) -> Result<Rc<App>, AppError> {
        let config = storage.parse_config_file_or_create_empty();
        Ok(Rc::new_cyclic(|app| App {
            storage,
            environment,
            config: RefCell::new(Config::new(app.clone(), config)),
        }))
    }

    pub fn run(&self, cli: CLI) -> Result<(), AppError> {
        self.storage.write_output_file("")?;

        if let Some(vars) = cli.environment_variables {
            self.environment_variables(&vars)?;
            return Ok(());
        }
        if let Some(comp) = cli.completions {
            self.completions(&comp)?;
            return Ok(());
        }

        if let Some(subcommand) = cli.subcommand {
            match subcommand {
                CLISubcommand::List => self.list()?,
                CLISubcommand::Add { name, path } => self.add(&name, &path, cli.mock)?,
                CLISubcommand::Remove { name } => self.remove(&name)?,
            };
            return Ok(());
        } else if let Some(path) = cli.path {
            self.resolve(&path, cli.mock)?;
            return Ok(());
        } else {
            return Err(AppError::UndefinedPath);
        }
    }

    fn resolve(&self, path: &str, mock: bool) -> Result<(), AppError> {
        let mut start: String = path.to_string();
        let mut rest: String = "".to_string();

        let regex = regex!("([^\\/]*)\\/(.*)");
        if let Some(values) = regex.captures(path) {
            start = values[1].to_string();
            rest = values[2].to_string();
        }

        let mut config = self.config.borrow_mut();
        if let Some(result) = config.get_directory_for_key(&start)? {
            let result = join_paths(&[&result, &rest])?;
            println!("{result}");
            if !mock {
                self.storage.write_output_file(&result)?;
            }
        } else {
            return Err(AppError::CouldNotFindPathInGotoTable { path: start });
        }
        Ok(())
    }

    fn environment_variables(&self, shell: &str) -> Result<(), AppError> {
        match shell {
            "fish" => self.fish_environment_variables(),
            _ => Err(AppError::UnknownShell {
                shell_name: shell.to_owned(),
            }),
        }
    }

    fn fish_environment_variables(&self) -> Result<(), AppError> {
        let mut config = self.config.borrow_mut();
        let entires = config.list()?;
        entires.iter().for_each(|entry| {
            println!("set -gx {} \"{}\"", entry.key.to_uppercase(), entry.path);
        });
        Ok(())
    }

    fn completions(&self, shell: &str) -> Result<(), AppError> {
        match shell {
            "fish" => self.fish_completions()?,
            _ => panic!("Not a known shell {shell}"),
        }
        Ok(())
    }

    fn fish_completions(&self) -> Result<(), AppError> {
        let mut config = self.config.borrow_mut();
        let keys = config
            .list()?
            .iter()
            .map(|x| x.key.to_owned())
            .collect::<Vec<_>>();
        println!("add remove list {}", keys.join(" "));
        Ok(())
    }

    fn list(&self) -> Result<(), AppError> {
        let mut config = self.config.borrow_mut();
        let list = config.list()?;
        let width = list.iter().map(|x| x.key.len()).max().unwrap_or_default() + 1;
        list.iter().for_each(|item| {
            println!(
                "{:<width$} {}",
                item.key.green().bold(),
                item.path.green(),
                width = width
            );
        });
        Ok(())
    }

    fn add(
        &self,
        name: &Option<String>,
        value: &Option<String>,
        mock: bool,
    ) -> Result<(), AppError> {
        let value = value
            .to_owned()
            .map_or_else(|| self.environment.current_dir(), Ok)?;
        let name = name.to_owned().map_or_else(
            || {
                Path::new(&self.environment.current_dir()?)
                    .file_name()
                    .and_then(|x| x.to_str().to_owned())
                    .to_owned()
                    .ok_or_else(|| AppError::FailedToReadEnvironment)
                    .map(str::to_owned)
            },
            Ok,
        )?;

        if mock {
            println!("Add \"{name}\" \"{value}\" to the goto table.");
            return Ok(());
        } else {
            let mut config = self.config.borrow_mut();

            config.set_directory_for_key(&name, &value)?;
            config.save()?;
            return Ok(());
        }
    }

    fn remove(&self, name: &String) -> Result<(), AppError> {
        let mut config = self.config.borrow_mut();
        config.remove_directory_for_key(name)?;
        config.save()?;
        Ok(())
    }
}
