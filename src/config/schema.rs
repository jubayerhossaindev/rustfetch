//! Config schema validation: JSONC tree -> typed `Config`.
//!
//! Every invalid key reports its full path plus line/column; nothing is
//! silently ignored.

use crate::config::jsonc::Node;
use crate::render::color::Color;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum LogoKind {
    Auto,
    Builtin(String),
    File(PathBuf),
    None,
}

#[derive(Debug, Clone)]
pub struct LogoCfg {
    pub kind: LogoKind,
    /// Per-slot colour overrides keyed 1..=9.
    pub colors: Vec<(u8, Color)>,
}

#[derive(Debug, Clone)]
pub struct DisplayCfg {
    pub separator: String,
    pub key_color: Option<Color>,
    pub title_color: Option<Color>,
}

#[derive(Debug, Clone)]
pub struct ModuleCfg {
    pub kind: String,
    pub key: Option<String>,
    pub key_color: Option<Color>,
    pub format: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub logo: LogoCfg,
    pub display: DisplayCfg,
    pub modules: Vec<ModuleCfg>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            logo: LogoCfg {
                kind: LogoKind::Auto,
                colors: Vec::new(),
            },
            display: DisplayCfg {
                separator: ": ".to_string(),
                key_color: Some(crate::render::color::DEFAULT_KEY_COLOR),
                title_color: Some(crate::render::color::DEFAULT_TITLE_COLOR),
            },
            modules: Vec::new(),
        }
    }
}

#[derive(Debug)]
pub struct SchemaError {
    pub message: String,
    pub path: String,
    pub line: usize,
    pub column: usize,
}

fn err(node: &Node, path: &str, message: impl Into<String>) -> SchemaError {
    SchemaError {
        message: message.into(),
        path: path.to_string(),
        line: node.line,
        column: node.column,
    }
}

pub fn validate(root: &Node) -> Result<Config, SchemaError> {
    if root.as_obj().is_none() {
        return Err(err(root, "$", "top level value must be an object"));
    }
    let mut cfg = Config::default();
    for (key, value) in root.as_obj().unwrap() {
        match key.as_str() {
            "logo" => parse_logo(value, &mut cfg)?,
            "display" => parse_display(value, &mut cfg)?,
            "modules" => parse_modules(value, &mut cfg)?,
            other => {
                return Err(err(
                    value,
                    &format!("$.{other}"),
                    format!(
                        "unknown config key '{other}' (expected 'logo', 'display' or 'modules')"
                    ),
                ));
            }
        }
    }
    Ok(cfg)
}

fn parse_logo(value: &Node, cfg: &mut Config) -> Result<(), SchemaError> {
    let Some(entries) = value.as_obj() else {
        return Err(err(value, "$.logo", "'logo' must be an object"));
    };
    for (key, v) in entries {
        match key.as_str() {
            "type" => {
                let s = v
                    .as_str()
                    .ok_or_else(|| err(v, "$.logo.type", "'type' must be a string"))?;
                cfg.logo.kind = match s {
                    "auto" => LogoKind::Auto,
                    "none" => LogoKind::None,
                    "builtin" => LogoKind::Builtin(String::new()), // filled by 'source'
                    "file" => LogoKind::File(PathBuf::new()),      // filled by 'source'
                    other => {
                        return Err(err(
                            v,
                            "$.logo.type",
                            format!(
                                "unknown logo type '{other}' (expected auto|builtin|file|none)"
                            ),
                        ));
                    }
                };
            }
            "source" => {
                let s = v
                    .as_str()
                    .ok_or_else(|| err(v, "$.logo.source", "'source' must be a string"))?;
                match &mut cfg.logo.kind {
                    LogoKind::Builtin(name) => *name = s.to_string(),
                    LogoKind::File(path) => *path = PathBuf::from(s),
                    _ => {}
                }
            }
            "color" => {
                let Some(colors) = v.as_obj() else {
                    return Err(err(
                        v,
                        "$.logo.color",
                        "'color' must be an object with keys \"1\"..\"9\"",
                    ));
                };
                for (k, cv) in colors {
                    let Ok(slot) = k.parse::<u8>() else {
                        return Err(err(
                            cv,
                            "$.logo.color",
                            format!("colour key '{k}' must be \"1\"..\"9\""),
                        ));
                    };
                    if !(1..=9).contains(&slot) {
                        return Err(err(
                            cv,
                            "$.logo.color",
                            format!("colour key '{k}' out of range 1..9"),
                        ));
                    }
                    let text = cv.as_str().ok_or_else(|| {
                        err(
                            cv,
                            "$.logo.color",
                            format!("colour '{k}' must be a colour name or #hex"),
                        )
                    })?;
                    let color = Color::parse(text).ok_or_else(|| {
                        err(cv, "$.logo.color", format!("invalid colour '{text}'"))
                    })?;
                    cfg.logo.colors.push((slot, color));
                }
            }
            other => {
                return Err(err(
                    v,
                    &format!("$.logo.{other}"),
                    format!("unknown logo key '{other}'"),
                ));
            }
        }
    }
    Ok(())
}

fn parse_display(value: &Node, cfg: &mut Config) -> Result<(), SchemaError> {
    let Some(entries) = value.as_obj() else {
        return Err(err(value, "$.display", "'display' must be an object"));
    };
    for (key, v) in entries {
        match key.as_str() {
            "separator" => {
                let s = v
                    .as_str()
                    .ok_or_else(|| err(v, "$.display.separator", "'separator' must be a string"))?;
                cfg.display.separator = s.to_string();
            }
            "color" => {
                let Some(colors) = v.as_obj() else {
                    return Err(err(v, "$.display.color", "'color' must be an object"));
                };
                for (k, cv) in colors {
                    let text = cv.as_str().ok_or_else(|| {
                        err(cv, "$.display.color", "colour values must be strings")
                    })?;
                    let color = Color::parse(text).ok_or_else(|| {
                        err(cv, "$.display.color", format!("invalid colour '{text}'"))
                    })?;
                    match k.as_str() {
                        "keys" => cfg.display.key_color = Some(color),
                        "title" => cfg.display.title_color = Some(color),
                        other => {
                            return Err(err(
                                cv,
                                "$.display.color",
                                format!(
                                    "unknown colour key '{other}' (expected 'keys' or 'title')"
                                ),
                            ));
                        }
                    }
                }
            }
            other => {
                return Err(err(
                    v,
                    &format!("$.display.{other}"),
                    format!("unknown display key '{other}'"),
                ));
            }
        }
    }
    Ok(())
}

fn parse_modules(value: &Node, cfg: &mut Config) -> Result<(), SchemaError> {
    let Some(items) = value.as_arr() else {
        return Err(err(value, "$.modules", "'modules' must be an array"));
    };
    let check_module = |node: &Node, path: &str, name: &str| -> Result<(), SchemaError> {
        if crate::modules::find(name).is_none() {
            let known: Vec<&str> = crate::modules::MODULES.iter().map(|m| m.name).collect();
            return Err(err(
                node,
                path,
                format!(
                    "unknown module '{name}' (known modules: {})",
                    known.join(", ")
                ),
            ));
        }
        Ok(())
    };
    for (idx, item) in items.iter().enumerate() {
        let path = format!("$.modules[{idx}]");
        match &item.val {
            crate::config::jsonc::JVal::Str(name) => {
                check_module(item, &path, name)?;
                cfg.modules.push(ModuleCfg {
                    kind: name.clone(),
                    key: None,
                    key_color: None,
                    format: None,
                });
            }
            crate::config::jsonc::JVal::Obj(entries) => {
                let mut module = ModuleCfg {
                    kind: String::new(),
                    key: None,
                    key_color: None,
                    format: None,
                };
                for (k, v) in entries {
                    match k.as_str() {
                        "type" => {
                            let s = v.as_str().ok_or_else(|| {
                                err(v, &format!("{path}.type"), "'type' must be a string")
                            })?;
                            module.kind = s.to_string();
                        }
                        "key" => {
                            let s = v.as_str().ok_or_else(|| {
                                err(v, &format!("{path}.key"), "'key' must be a string")
                            })?;
                            module.key = Some(s.to_string());
                        }
                        "keyColor" => {
                            let s = v.as_str().ok_or_else(|| {
                                err(
                                    v,
                                    &format!("{path}.keyColor"),
                                    "'keyColor' must be a colour string",
                                )
                            })?;
                            let color = Color::parse(s).ok_or_else(|| {
                                err(
                                    v,
                                    &format!("{path}.keyColor"),
                                    format!("invalid colour '{s}'"),
                                )
                            })?;
                            module.key_color = Some(color);
                        }
                        "format" => {
                            let s = v.as_str().ok_or_else(|| {
                                err(v, &format!("{path}.format"), "'format' must be a string")
                            })?;
                            module.format = Some(s.to_string());
                        }
                        other => {
                            return Err(err(
                                v,
                                &format!("{path}.{other}"),
                                format!("unknown module key '{other}'"),
                            ));
                        }
                    }
                }
                if module.kind.is_empty() {
                    return Err(err(item, &path, "module object is missing 'type'"));
                }
                check_module(item, &format!("{path}.type"), &module.kind)?;
                cfg.modules.push(module);
            }
            _ => {
                return Err(err(
                    item,
                    &path,
                    "module must be a string or an object with 'type'",
                ));
            }
        }
    }
    Ok(())
}
