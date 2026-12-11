//! Shared detection context: filesystem root, environment and small cache.
//!
//! `root` is `/` in production and a fixture directory in tests; every
//! detector reads through `ctx.path(...)`, never an absolute path directly.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug)]
pub struct Context {
    pub root: PathBuf,
    pub env: HashMap<OsString, OsString>,
    /// Effective colour enablement for this run (tty, NO_COLOR and --pipe).
    pub colors: bool,
    /// JSON output mode (affects e.g. the colors module).
    pub json_mode: bool,
    cache: Mutex<HashMap<String, String>>,
}

impl Clone for Context {
    fn clone(&self) -> Self {
        Context {
            root: self.root.clone(),
            env: self.env.clone(),
            colors: self.colors,
            json_mode: self.json_mode,
            cache: Mutex::new(HashMap::new()),
        }
    }
}

impl Context {
    pub fn new(root: PathBuf) -> Self {
        let env = std::env::vars_os().collect();
        Context {
            root,
            env,
            colors: true,
            json_mode: false,
            cache: Mutex::new(HashMap::new()),
        }
    }

    pub fn with_env(root: PathBuf, env: HashMap<OsString, OsString>, colors: bool) -> Self {
        Context {
            root,
            env,
            colors,
            json_mode: false,
            cache: Mutex::new(HashMap::new()),
        }
    }

    pub fn env_str(&self, key: &str) -> Option<String> {
        self.env
            .get(OsStr::new(key))
            .map(|v| v.to_string_lossy().into_owned())
    }

    /// Join a relative path (e.g. `proc/cpuinfo`) with the fixture root.
    pub fn path(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }

    /// Resolve a HOME-derived path. HOME is always used as given: in
    /// production it is absolute; fixture tests pass absolute paths too.
    /// (Anchoring relative HOME values at the fixture root would silently
    /// double-prefix, so we never do that.)
    pub fn resolve_home(&self, home: &str) -> PathBuf {
        PathBuf::from(home)
    }

    /// Read through the cache; `f` recomputes on miss. Poisoned locks are
    /// recovered so a panicking detector can never wedge the process.
    pub fn cached(&self, key: &str, f: impl FnOnce() -> Option<String>) -> Option<String> {
        let mut map = match self.cache.lock() {
            Ok(m) => m,
            Err(poisoned) => poisoned.into_inner(),
        };
        if let Some(v) = map.get(key) {
            return Some(v.clone());
        }
        let value = f()?;
        map.insert(key.to_string(), value.clone());
        Some(value)
    }
}
