use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CommandContext {
    pub program: String,
    pub args: Vec<String>,
}

#[derive(Debug, Error, Serialize)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum AppError {
    #[error("{message}")]
    AdbNotFound {
        message: String,
        searched_paths: Vec<String>,
    },
    #[error("{message}")]
    InvalidAdbPath {
        message: String,
        path: String,
        reason: String,
    },
    #[error("{message}")]
    AdbCommandFailed {
        message: String,
        context: CommandContext,
        status_code: Option<i32>,
        stdout: String,
        stderr: String,
    },
    #[error("{message}")]
    AdbCommandTimedOut {
        message: String,
        context: CommandContext,
        timeout_ms: u64,
    },
    #[error("{message}")]
    Io {
        message: String,
        operation: String,
        path: Option<String>,
        source_message: String,
    },
    #[error("{message}")]
    Parse {
        message: String,
        command_output: String,
    },
}

impl AppError {
    pub fn io(operation: &str, path: Option<String>, error: std::io::Error) -> Self {
        Self::Io {
            message: "The application could not access a required local file.".to_string(),
            operation: operation.to_string(),
            path,
            source_message: error.to_string(),
        }
    }
}
