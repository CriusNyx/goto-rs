use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
#[command(
    about = "Utility program to register predefined paths and jump around your operating system."
)]
pub struct CLI {
    /// Path to goto, starting with an entry in the goto table.
    pub path: Option<String>,

    #[command(subcommand)]
    pub subcommand: Option<CLISubcommand>,

    #[arg(long, global = true)]
    /// Describe an action rather then performing it.
    pub mock: bool,

    #[arg(long, global = true)]
    /// Print shell command to register environment variables.
    pub environment_variables: Option<String>,

    #[arg(long, global = true)]
    /// Print completions to register with shell.
    pub completions: Option<String>,
}

impl CLI {
    /// Parse CLI arguments from string.
    #[cfg(test)]
    pub fn from_str(str: &str) -> CLI {
        let input = str.split(" ");
        CLI::parse_from(input)
    }
}

#[derive(Subcommand, Debug)]
pub enum CLISubcommand {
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
