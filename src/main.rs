use crate::{app::App, cli::CLI, error::AppError, platform::AppPlatform};
use clap::Parser;
use colored::Colorize;
use std::process::exit;

mod app;
mod cli;
mod config;
mod error;
mod platform;
mod tests;

fn main() {
    if let Err(err) = run_with_error() {
        println!("{}", err.format_error().red());
        exit(1);
    }
}

fn run_with_error() -> Result<(), AppError> {
    let env = AppPlatform::new();
    let app = App::new(Box::new(env))?;
    let cli = CLI::parse();
    app.run(cli)
}
