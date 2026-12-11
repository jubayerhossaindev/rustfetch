//! Core data types shared by every layer of rustfetch.

use std::fmt;
use std::path::{Path, PathBuf};

/// A single detected value. `Null` means "field is absent".
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    List(Vec<String>),
    /// Nested JSON object (e.g. `cores: {physical, logical, online}`).
    Obj(Vec<(&'static str, Value)>),
    Null,
}

impl Value {
    /// Human readable form used by the format engine. `None` = absent.
    pub fn as_text(&self) -> Option<String> {
        match self {
            Value::Null => None,
            Value::Str(s) => Some(s.clone()),
            Value::Int(i) => Some(i.to_string()),
            Value::Float(f) => Some(format!("{f:.2}")),
            Value::Bool(b) => Some(b.to_string()),
            Value::List(v) => Some(v.join(", ")),
            Value::Obj(_) => None,
        }
    }

    /// True when a conditional `{?name}` block should be emitted.
    pub fn is_present(&self) -> bool {
        match self {
            Value::Null => false,
            Value::List(v) => !v.is_empty(),
            _ => true,
        }
    }
}

/// One output row of a module. A module may return several entries
/// (GPUs, disks, batteries, ...).
#[derive(Clone, Debug)]
pub struct Entry {
    /// Extra render hints; well known names: `key`, `keyColor`.
    pub key_args: Vec<(&'static str, Value)>,
    /// Machine readable fields, also used by the format engine.
    pub fields: Vec<(&'static str, Value)>,
    /// Default text rendered when no format string is configured.
    pub default_text: String,
}

impl Entry {
    pub fn new(text: impl Into<String>) -> Self {
        Entry {
            key_args: Vec::new(),
            fields: Vec::new(),
            default_text: text.into(),
        }
    }

    pub fn field(mut self, name: &'static str, value: Value) -> Self {
        self.fields.push((name, value));
        self
    }

    pub fn key_arg(mut self, name: &'static str, value: Value) -> Self {
        self.key_args.push((name, value));
        self
    }

    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.default_text = text.into();
        self
    }

    pub fn with_fields(mut self, fields: Vec<(&'static str, Value)>) -> Self {
        self.fields = fields;
        self
    }

    pub fn key_override(&self) -> Option<&str> {
        self.key_args
            .iter()
            .find(|(n, _)| *n == "key")
            .and_then(|(_, v)| match v {
                Value::Str(s) => Some(s.as_str()),
                _ => None,
            })
    }
}

/// Errors a detector may return. Never panics across module boundaries.
#[derive(Debug)]
pub enum ModuleError {
    NotAvailable(String),
    PermissionDenied(PathBuf),
    Parse { source: String, detail: String },
    Io(std::io::Error),
    Timeout,
    Unsupported(String),
}

impl ModuleError {
    /// Map an io error, keeping permission errors distinct.
    pub fn from_io(path: &Path, e: std::io::Error) -> Self {
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            ModuleError::PermissionDenied(path.to_path_buf())
        } else {
            ModuleError::Io(e)
        }
    }
}

impl fmt::Display for ModuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ModuleError::NotAvailable(m) => write!(f, "{m}"),
            ModuleError::PermissionDenied(p) => write!(f, "permission denied: {}", p.display()),
            ModuleError::Parse { source, detail } => {
                write!(f, "failed to parse {source}: {detail}")
            }
            ModuleError::Io(e) => write!(f, "io error: {e}"),
            ModuleError::Timeout => write!(f, "timed out"),
            ModuleError::Unsupported(m) => write!(f, "unsupported: {m}"),
        }
    }
}

impl From<std::io::Error> for ModuleError {
    fn from(e: std::io::Error) -> Self {
        ModuleError::Io(e)
    }
}
