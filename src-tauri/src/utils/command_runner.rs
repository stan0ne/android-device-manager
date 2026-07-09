use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;
use tokio::time::timeout;

use crate::errors::{AppError, CommandContext};

#[derive(Debug, Clone)]
pub struct CommandOutput {
    pub stdout: String,
    pub stderr: String,
    pub status_code: Option<i32>,
}

#[derive(Debug, Clone)]
pub struct CommandRunner {
    timeout: Duration,
}

impl CommandRunner {
    pub fn new(timeout: Duration) -> Self {
        Self { timeout }
    }

    pub async fn run(&self, program: &str, args: &[String]) -> Result<CommandOutput, AppError> {
        let output: CommandOutput = self.run_allow_failure(program, args).await?;
        let context: CommandContext = CommandContext {
            program: program.to_string(),
            args: args.to_vec(),
        };

        if output.status_code != Some(0) {
            return Err(AppError::AdbCommandFailed {
                message: "ADB returned an error while running the requested operation.".to_string(),
                context,
                status_code: output.status_code,
                stdout: output.stdout,
                stderr: output.stderr,
            });
        }

        Ok(output)
    }

    pub async fn run_allow_failure(
        &self,
        program: &str,
        args: &[String],
    ) -> Result<CommandOutput, AppError> {
        let context: CommandContext = CommandContext {
            program: program.to_string(),
            args: args.to_vec(),
        };
        let mut command: Command = Command::new(program);

        command.args(args);
        command.stdin(Stdio::null());
        command.stdout(Stdio::piped());
        command.stderr(Stdio::piped());

        let child_output = timeout(self.timeout, command.output()).await.map_err(|_| {
            AppError::AdbCommandTimedOut {
                message: "ADB did not respond before the operation timed out.".to_string(),
                context: context.clone(),
                timeout_ms: self.timeout.as_millis() as u64,
            }
        })?;

        let output = child_output
            .map_err(|error| AppError::io("run_command", Some(context.program.clone()), error))?;

        let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
        let status_code: Option<i32> = output.status.code();

        Ok(CommandOutput {
            stdout,
            stderr,
            status_code,
        })
    }
}
