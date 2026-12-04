use colored::Colorize;
use regex::regex;
use std::{cell::RefCell, path::Path, rc::Rc};

use crate::{
    cli::{CLI, CLISubcommand},
    config::Config,
    error::AppError,
    platform::{Platform, join_paths},
};

/// Encapsulates app logic.
pub struct App {
    /// Platform the app runs on.
    pub platform: Box<dyn Platform>,
    /// The current app config. Loaded at initialization.
    pub config: RefCell<Config>,
}

impl App {
    /// Create a new app, and load the config from the platform.
    pub fn new(platform: Box<dyn Platform>) -> Result<Rc<App>, AppError> {
        let config = platform.parse_config_file_or_create_empty();
        Ok(Rc::new_cyclic(|app| App {
            platform,
            config: RefCell::new(Config::new(app.clone(), config)),
        }))
    }

    /// Run a command using the app.
    pub fn run(&self, cli: &CLI) -> Result<String, AppError> {
        // Clear the output file to be sure that shell script doesn't
        // pick it up if app short circuits.
        self.platform.write_output_file("")?;

        // Check for flags that should short circuit app evaluation.
        // Print environment variable shell command.
        if let Some(vars) = &cli.environment_variables {
            return self.environment_variables(&vars);
        }

        // Print completions shell command.
        if let Some(comp) = &cli.completions {
            return self.completions(&comp);
        }

        // Interpret the sub command.
        if let Some(subcommand) = &cli.subcommand {
            return match subcommand {
                // List all registered paths.
                CLISubcommand::List => self.list(),
                // Add new path to config file.
                CLISubcommand::Add { name, path } => self.add(&name, &path, cli.mock),
                // Remove path from config file.
                CLISubcommand::Remove { name } => self.remove(&name, cli.mock),
            };
        }
        // Resolve path from config, and write the output for shells script.
        else if let Some(path) = &cli.path {
            return self.resolve(&path, cli.mock);
        }
        // The user passed an invalid command.
        else {
            return Err(AppError::UndefinedPath);
        }
    }

    /// Resolve the path from the config, and provide it for the shell script.
    fn resolve(&self, path: &str, mock: bool) -> Result<String, AppError> {
        // Split the input path into parts to be interpreted.
        let mut base: String = path.to_string();
        let mut rest: String = "".to_string();
        let mut output: String = "".to_string();

        // Check if there is a / in the parts, and if there is split them after the first slash.
        let regex = regex!("([^\\/]*)\\/(.*)");

        if let Some(values) = regex.captures(path) {
            base = values[1].to_string();
            rest = values[2].to_string();
        }

        let mut config = self.config.borrow_mut();

        // Get the path from the config.
        if let Some(result) = config.resolve_path_for_key(&base)? {
            // Generate the result.
            let result = join_paths(&[&result, &rest])?;

            // If mock mode, print the output to the console instead of jumping.
            if mock {
                output = result.to_owned();
            }

            // If not mock write the result to the output file for the shell script to find.
            if !mock {
                self.platform.write_output_file(&result)?;
            }
        } else {
            // Report an error.
            return Err(AppError::CouldNotFindPathInGotoTable { path: base });
        }
        Ok(output)
    }

    /// Print shell command to register environment variables.
    fn environment_variables(&self, shell: &str) -> Result<String, AppError> {
        match shell {
            "fish" => self.fish_environment_variables(),
            "bash" | "sh" => Err(AppError::NotYetImplemented),
            _ => Err(AppError::UnknownShell {
                shell_name: shell.to_owned(),
            }),
        }
    }

    /// Print environment variables for fish shell.
    fn fish_environment_variables(&self) -> Result<String, AppError> {
        let mut config = self.config.borrow_mut();

        let entires = config.list()?;

        let mut output = vec![];

        entires.iter().for_each(|entry| {
            output.push(
                format!("set -gx {} \"{}\"", entry.key.to_uppercase(), entry.path).to_owned(),
            );
        });
        Ok(output.join("\n"))
    }

    /// Print shell command to register shell completions.
    fn completions(&self, shell: &str) -> Result<String, AppError> {
        match shell {
            "fish" => self.fish_completions(),
            "bash" | "sh" => Err(AppError::NotYetImplemented),
            _ => Err(AppError::UnknownShell {
                shell_name: shell.to_owned(),
            }),
        }
    }

    /// Print shell completions for fish shell.
    fn fish_completions(&self) -> Result<String, AppError> {
        let mut config = self.config.borrow_mut();

        let keys = config
            .list()?
            .iter()
            .map(|x| x.key.to_owned())
            .collect::<Vec<_>>();

        Ok(format!("add remove list {}", keys.join(" ")).to_owned())
    }

    /// List all registered paths in config.
    fn list(&self) -> Result<String, AppError> {
        let mut config = self.config.borrow_mut();

        let list = config.list()?;

        let width = list.iter().map(|x| x.key.len()).max().unwrap_or_default() + 1;

        let mut output = vec![];

        list.iter().for_each(|item| {
            output.push(format!(
                "{:<width$} {}",
                item.key.green().bold(),
                item.path.green(),
                width = width
            ));
        });

        Ok(output.join("\n"))
    }

    /// Add new path to config.
    fn add(
        &self,
        name: &Option<String>,
        value: &Option<String>,
        mock: bool,
    ) -> Result<String, AppError> {
        // Load the value from from CLI args, or resolve it from the environment.
        let value = value
            .to_owned()
            .map_or_else(|| self.platform.current_dir(), Ok)?;

        // Load the name from the CLI args, or resolve it from the environment.
        let name = name.to_owned().map_or_else(
            || {
                Path::new(&self.platform.current_dir()?)
                    .file_name()
                    .and_then(|x| x.to_str().to_owned())
                    .map(str::to_owned)
                    .ok_or(AppError::FailedToReadEnvironment)
            },
            Ok,
        )?;

        // If mock print and exit.
        if mock {
            return Ok(format!(
                "{} \"{name}\" \"{value}\" to the goto table.",
                "Add".green().bold()
            ));
        } else {
            // Modify the config file.
            let mut config = self.config.borrow_mut();

            config.set_path_for_key(&name, &value)?;
            config.save()?;

            return Ok("".to_owned());
        }
    }

    /// Remove a path from the shell config.
    fn remove(&self, name: &String, mock: bool) -> Result<String, AppError> {
        // Modify the config file.
        let mut config = self.config.borrow_mut();

        if mock {
            if let Some(path) = config.resolve_path_for_key(name)? {
                return Ok(format!(
                    "{} \"{}\" \"{}\"",
                    "Remove".bold().red(),
                    name,
                    path
                ));
            } else {
                return Err(AppError::CouldNotFindPathInGotoTable {
                    path: name.to_owned(),
                });
            }
        } else {
            config.remove_path_for_key(name)?;
            config.save()?;
        }
        Ok("".to_owned())
    }
}
