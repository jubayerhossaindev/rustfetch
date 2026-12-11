//! Top level error type with exit code mapping.

use std::fmt;
use std::path::PathBuf;

#[derive(Debug)]
pub enum AppError {
    /// Bad command line usage -> exit code 2.
    Cli(String),
    /// Config parse/validate/load failure -> exit code 1.
    Config {
        message: String,
        path: Option<PathBuf>,
        line: Option<usize>,
        column: Option<usize>,
    },
    /// Runtime failure -> exit code 1.
    Runtime(String),
    Io(std::io::Error),
}

impl AppError {
    pub fn exit_code(&self) -> i32 {
        match self {
            AppError::Cli(_) => 2,
            _ => 1,
        }
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Cli(m) => write!(f, "{m}"),
            AppError::Config {
                message,
                path,
                line,
                column,
            } => {
                write!(f, "{message}")?;
                if let (Some(l), Some(c)) = (line, column) {
                    write!(f, " (line {l}, column {c})")?;
                }
                if let Some(p) = path {
                    write!(f, " in {}", p.display())?;
                }
                Ok(())
            }
            AppError::Runtime(m) => write!(f, "{m}"),
            AppError::Io(e) => write!(f, "io error: {e}"),
        }
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        AppError::Io(e)
    }
}
