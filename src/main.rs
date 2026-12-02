use crate::{config::Config, error::AppError};
use clap::{Parser, Subcommand};
use colored::Colorize;
use regex::regex;
use std::{env, fs};

mod config;
mod error;

const OUTPUT_FILE_PATH: &str = "/tmp/goto.output";

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
#[command(
    about = "Utility program to register predefined paths and jump around your operating system."
)]
struct CLI {
    /// Path to goto, starting with an entry in the goto table.
    path: Option<String>,

    #[command(subcommand)]
    subcommand: Option<CLISubcommand>,

    #[arg(long, global = true)]
    /// Describe an action rather then performing it.
    mock: bool,

    #[arg(long, global = true)]
    /// Print shell command to register environment variables.
    environment_variables: Option<String>,

    #[arg(long, global = true)]
    /// Print completions to register with shell.
    completions: Option<String>,
}

#[derive(Subcommand, Debug)]
enum CLISubcommand {
    /// Add or replace a path with goto. If no arguments are provided then add the current path.
    Add {
        name: Option<String>,
        path: Option<String>,
    },
    /// Remove a path from goto.
    Remove { name: String },
    /// List all paths registered with goto.
    List,
}

fn main() -> Result<(), ()> {
    let result = main_with_error();
    if let Err(err) = result {
        println!("{}", err.format_error().red());
        return Err(());
    }
    Ok(())
}

fn main_with_error() -> Result<(), AppError> {
    write_output("")?;

    let cli = CLI::parse();

    if let Some(vars) = cli.environment_variables {
        environment_variables(&vars)?;
        return Ok(());
    }
    if let Some(comp) = cli.completions {
        completions(&comp)?;
        return Ok(());
    }

    if let Some(subcommand) = cli.subcommand {
        match subcommand {
            CLISubcommand::List => list()?,
            CLISubcommand::Add { name, path } => add(&name, &path, cli.mock)?,
            CLISubcommand::Remove { name } => remove(&name)?,
        };
        return Ok(());
    } else if let Some(path) = cli.path {
        resolve(&path, cli.mock)?;
        return Ok(());
    } else {
        return Err(AppError::UndefinedPath);
    }
}

fn resolve(path: &str, mock: bool) -> Result<(), AppError> {
    let mut start: String = path.to_string();
    let mut rest: String = "".to_string();

    let regex = regex!("([^\\/]*)\\/(.*)");
    if let Some(values) = regex.captures(path) {
        start = values[1].to_string();
        rest = values[2].to_string();
    }

    let mut config = Config::borrow()?;
    if let Some(result) = config.get_directory_for_key(&start)? {
        let result = config::join_paths(&[&result, &rest])?;
        println!("{result}");
        if !mock {
            write_output(&result)?;
        }
    } else {
        return Err(AppError::CouldNotFindPathInGotoTable { path: start });
    }
    Ok(())
}

fn environment_variables(shell: &str) -> Result<(), AppError> {
    match shell {
        "fish" => fish_environment_variables(),
        _ => Err(AppError::UnknownShell {
            shell_name: shell.to_owned(),
        }),
    }
}

fn fish_environment_variables() -> Result<(), AppError> {
    let mut config = Config::borrow()?;
    let entires = config.list()?;
    entires.iter().for_each(|entry| {
        println!("set -gx {} \"{}\"", entry.key.to_uppercase(), entry.path);
    });
    Ok(())
}

fn completions(shell: &str) -> Result<(), AppError> {
    match shell {
        "fish" => fish_completions()?,
        _ => panic!("Not a known shell {shell}"),
    }
    Ok(())
}

fn fish_completions() -> Result<(), AppError> {
    let mut config = Config::borrow()?;
    let keys = config
        .list()?
        .iter()
        .map(|x| x.key.to_owned())
        .collect::<Vec<_>>();
    println!("add remove list {}", keys.join(" "));
    Ok(())
}

fn list() -> Result<(), AppError> {
    let mut config = Config::borrow()?;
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

fn add(name: &Option<String>, value: &Option<String>, mock: bool) -> Result<(), AppError> {
    let value = value.to_owned().map_or_else(
        || {
            Ok(env::current_dir()
                .map_err(|_| AppError::CouldNotGetCurrentDirectory)?
                .into_string()
                .map_err(|_| AppError::CouldNotGetCurrentDirectory)?)
        },
        Ok,
    )?;
    let name = name.to_owned().map_or_else(
        || {
            Ok(env::current_dir()
                .map_err(|_| AppError::CouldNotGetCurrentDirectory)?
                .file_name()
                .ok_or_else(|| AppError::CouldNotGetCurrentDirectory)?
                .to_str()
                .ok_or_else(|| AppError::CouldNotGetCurrentDirectory)?
                .to_owned())
        },
        Ok,
    )?;

    if mock {
        println!("Add \"{name}\" \"{value}\" to the goto table.");
        return Ok(());
    } else {
        let mut config = Config::borrow()?;

        config.set_directory_for_key(&name, &value)?;
        config.save()?;
        return Ok(());
    }
}

fn remove(name: &String) -> Result<(), AppError> {
    let mut config = Config::borrow()?;
    config.remove_directory_for_key(name)?;
    config.save()?;
    Ok(())
}

fn write_output(value: &str) -> Result<(), AppError> {
    fs::write(OUTPUT_FILE_PATH, value).map_err(|_| AppError::FailedToWriteOutputFile)
}
