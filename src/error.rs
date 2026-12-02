use colored::Colorize;

#[derive(Debug)]
pub enum AppError {
    FailedToJoinPaths,
    FailedToSerializeConfig,
    FailedToReadConfigFile,
    FailedToWriteConfigFile,
    FailedToGetConfigDirectory,
    FailedToWriteOutputFile,
    UnknownShell { shell_name: String },
    UndefinedPath,
    CouldNotGetCurrentDirectory,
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
            AppError::UnknownShell { shell_name } => format!("Unknown shell {}", shell_name.bold()),
            AppError::UndefinedPath => "No path provided".to_string(),
            AppError::CouldNotGetCurrentDirectory => {
                "Could not get the current directory".to_string()
            }
            AppError::CouldNotFindPathInGotoTable { path } => {
                format!("Could not find path {} in the goto table", path.bold())
            }
        }
    }
}
