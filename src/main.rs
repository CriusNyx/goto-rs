use crate::config::Config;
use clap::{Parser, Subcommand};
use colored::Colorize;
use regex::regex;
use std::{env, fs};

mod config;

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

fn main() {
    write_output("");

    let cli = CLI::parse();

    if let Some(vars) = cli.environment_variables {
        environment_variables(&vars);
        return;
    }
    if let Some(comp) = cli.completions {
        completions(&comp);
        return;
    }

    if let Some(subcommand) = cli.subcommand {
        match subcommand {
            CLISubcommand::List => list(),
            CLISubcommand::Add { name, path } => add(&name, &path, cli.mock),
            CLISubcommand::Remove { name } => remove(&name),
        }
    } else if let Some(path) = cli.path {
        resolve(&path, cli.mock);
    } else {
        println!("{}", "Path must be defined".red().bold());
    }
}

fn resolve(path: &str, mock: bool) {
    let mut start: String = path.to_string();
    let mut rest: String = "".to_string();

    let regex = regex!("([^\\/]*)\\/(.*)");
    if let Some(values) = regex.captures(path) {
        start = values[1].to_string();
        rest = values[2].to_string();
    }

    let mut config = Config::force_borrow();
    if let Some(result) = config.get_directory_for_key(&start) {
        let result = config::join_paths(&[&result, &rest]).unwrap();
        println!("{result}");
        if !mock {
            write_output(&result);
        }
    } else {
        let error = format!("Could not find {} in the goto table", start.bold());
        println!("{}", error.red());
    }
}

fn environment_variables(shell: &str) {
    match shell {
        "fish" => fish_environment_variables(),
        _ => panic!("Not a known shell {shell}"),
    }
}

fn fish_environment_variables() {
    let mut config = Config::force_borrow();
    let entires = config.list();
    entires.iter().for_each(|entry| {
        println!("set -gx {} \"{}\"", entry.key.to_uppercase(), entry.path);
    });
}

fn completions(shell: &str) {
    match shell {
        "fish" => fish_completions(),
        _ => panic!("Not a known shell {shell}"),
    }
}

fn fish_completions() {
    let mut config = Config::force_borrow();
    let keys = config
        .list()
        .iter()
        .map(|x| x.key.to_owned())
        .collect::<Vec<_>>();
    println!("add remove list {}", keys.join(" "));
}

fn list() {
    let mut config = Config::force_borrow();
    let list = config.list();
    let width = list.iter().map(|x| x.key.len()).max().unwrap_or_default() + 1;
    list.iter().for_each(|item| {
        println!(
            "{:<width$} {}",
            item.key.green().bold(),
            item.path.green(),
            width = width
        );
    });
}

fn add(name: &Option<String>, value: &Option<String>, mock: bool) {
    let value = value.to_owned().unwrap_or_else(|| {
        env::current_dir()
            .expect("Could not get current directory")
            .into_string()
            .expect("Could not get pwd as string")
    });
    let name = name.to_owned().unwrap_or_else(|| {
        env::current_dir()
            .expect("Could not get current directory")
            .file_name()
            .expect("Could not get current directory name")
            .to_str()
            .map(str::to_owned)
            .expect("Could not get current directory as rust string")
    });

    if mock {
        println!("Add \"{name}\" \"{value}\" to the goto table.");
    } else {
        let mut config = Config::force_borrow();

        config.set_directory_for_key(&name, &value);
        config.save();
    }
}

fn remove(name: &String) {
    let mut config = Config::force_borrow();
    config.remove_directory_for_key(name);
    config.save();
}

fn write_output(value: &str) {
    fs::write(OUTPUT_FILE_PATH, value).expect("Could not write to the output file.");
}
