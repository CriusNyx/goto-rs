use crate::{
    app::App, cli::CLI, environment::AppEnvironment, error::AppError, storage::AppStorage,
};
use clap::Parser;
use colored::Colorize;
use std::process::exit;

mod app;
mod cli;
mod config;
mod environment;
mod error;
mod storage;
mod tests;
mod util;

fn main() {
    if let Err(err) = run_with_error() {
        println!("{}", err.format_error().red());
        exit(1);
    }
}

fn run_with_error() -> Result<(), AppError> {
    let storage = AppStorage::new(Box::new(AppEnvironment::new()));
    let env = AppEnvironment::new();
    let app = App::new(Box::new(storage), Box::new(env))?;
    let cli = CLI::parse();
    app.run(cli)
}
