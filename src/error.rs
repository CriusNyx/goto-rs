use colored::Colorize;

#[derive(Debug)]
pub enum AppError {
    FailedToJoinPaths,
    FailedToSerializeConfig,
    FailedToReadConfigFile,
    FailedToWriteConfigFile,
    FailedToGetConfigDirectory,
    FailedToWriteOutputFile,
    FailedToParseConfig,
    FailedToDereferenceApp,
    FailedToReadEnvironment,
    UnknownShell { shell_name: String },
    NotYetImplemented,
    UndefinedPath,
    CouldNotFindPathInGotoTable { path: String },
}

impl AppError {
    pub fn format_error(&self) -> String {
        match self {
            AppError::FailedToJoinPaths => "Failed to join paths".to_string(),
            AppError::FailedToSerializeConfig => "Failed to serialize config".to_string(),
            AppError::FailedToReadConfigFile => "Failed to read config file".to_string(),
            AppError::FailedToWriteConfigFile => "Failed to write config file".to_string(),
            AppError::FailedToGetConfigDirectory => "Failed to get config directory".to_string(),
            AppError::FailedToWriteOutputFile => "Failed to write output file".to_string(),
            AppError::FailedToParseConfig => "Failed to parse config file".to_string(),
            AppError::FailedToDereferenceApp => "Failed to dereference app".to_string(),
            AppError::FailedToReadEnvironment => "Failed to read from environment".to_string(),
            AppError::UnknownShell { shell_name } => format!("Unknown shell {}", shell_name.bold()),
            AppError::NotYetImplemented => {
                "This is not yet implemented. Harass me for this feature. >:3".to_string()
            }
            AppError::UndefinedPath => "No path provided".to_string(),
            AppError::CouldNotFindPathInGotoTable { path } => {
                format!("Could not find path {} in the goto table", path.bold())
            }
        }
    }
}
