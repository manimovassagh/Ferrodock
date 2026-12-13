//! The two keys in the Docker CLI's `config.json` that make `docker` use
//! Ferrodock's engine: `currentContext` (the `ferrodock` context) and
//! `cliPluginsExtraDirs` (where Compose and buildx are). Every other key
//! is kept as it was.

use std::path::Path;

use serde_json::{Map, Value};

const CURRENT: &str = "currentContext";
const PLUGINS: &str = "cliPluginsExtraDirs";

fn read(dir: &Path) -> Map<String, Value> {
    std::fs::read_to_string(dir.join("config.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn write(dir: &Path, config: &Map<String, Value>) -> Result<(), String> {
    let file = dir.join("config.json");
    let text = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(dir)
        .and_then(|()| std::fs::write(&file, text + "\n"))
        .map_err(|e| format!("{}: {e}", file.display()))
}

/// The current context, when one is set.
pub fn current(dir: &Path) -> Option<String> {
    read(dir)
        .get(CURRENT)
        .and_then(Value::as_str)
        .map(str::to_owned)
}

/// Makes `context` current and adds `plugins` to the plugin folders.
/// Another context that's current stays so unless `replace`.
pub fn use_context(dir: &Path, context: &str, plugins: &Path, replace: bool) -> Result<(), String> {
    let mut config = read(dir);
    let before = config.clone();
    let current = config.get(CURRENT).and_then(Value::as_str);
    if replace || matches!(current, None | Some("default")) {
        config.insert(CURRENT.into(), context.into());
    }
    let plugins = Value::from(plugins.display().to_string());
    let dirs = config
        .entry(PLUGINS)
        .or_insert_with(|| Value::Array(Vec::new()));
    if let Value::Array(list) = dirs
        && !list.contains(&plugins)
    {
        list.push(plugins);
    }
    if config == before {
        return Ok(());
    }
    write(dir, &config)
}

/// Undoes [`use_context`]: back to the default context if `context` is
/// current, and `plugins` out of the plugin folders.
pub fn stop_using(dir: &Path, context: &str, plugins: &Path) -> Result<(), String> {
    let mut config = read(dir);
    let before = config.clone();
    if config.get(CURRENT).and_then(Value::as_str) == Some(context) {
        config.remove(CURRENT);
    }
    let plugins = Value::from(plugins.display().to_string());
    if let Some(Value::Array(list)) = config.get_mut(PLUGINS) {
        list.retain(|d| *d != plugins);
        if list.is_empty() {
            config.remove(PLUGINS);
        }
    }
    if config == before {
        return Ok(());
    }
    write(dir, &config)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("ferrodock-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn json(dir: &Path) -> Value {
        serde_json::from_str(&std::fs::read_to_string(dir.join("config.json")).unwrap()).unwrap()
    }

    #[test]
    fn switches_and_switches_back_keeping_the_rest() {
        let dir = scratch("config-switch");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("config.json"),
            r#"{"auths": {"ghcr.io": {"auth": "eA=="}}, "currentContext": "default"}"#,
        )
        .unwrap();
        let plugins = Path::new("/Users/me/.ferrodock/bin");
        use_context(&dir, "ferrodock", plugins, false).unwrap();
        let config = json(&dir);
        assert_eq!(config["currentContext"], "ferrodock");
        assert_eq!(config["cliPluginsExtraDirs"][0], "/Users/me/.ferrodock/bin");
        assert_eq!(config["auths"]["ghcr.io"]["auth"], "eA==");
        // Twice: still one plugin folder.
        use_context(&dir, "ferrodock", plugins, false).unwrap();
        assert_eq!(
            json(&dir)["cliPluginsExtraDirs"].as_array().unwrap().len(),
            1
        );
        assert_eq!(current(&dir).as_deref(), Some("ferrodock"));

        stop_using(&dir, "ferrodock", plugins).unwrap();
        let config = json(&dir);
        assert!(config.get("currentContext").is_none());
        assert!(config.get("cliPluginsExtraDirs").is_none());
        assert_eq!(config["auths"]["ghcr.io"]["auth"], "eA==");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn leaves_another_engines_context_unless_asked() {
        let dir = scratch("config-other");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("config.json"), r#"{"currentContext": "colima"}"#).unwrap();
        let plugins = Path::new("/p");
        use_context(&dir, "ferrodock", plugins, false).unwrap();
        assert_eq!(current(&dir).as_deref(), Some("colima"));
        use_context(&dir, "ferrodock", plugins, true).unwrap();
        assert_eq!(current(&dir).as_deref(), Some("ferrodock"));
        // Turning it off doesn't touch a context that isn't ours.
        std::fs::write(dir.join("config.json"), r#"{"currentContext": "colima"}"#).unwrap();
        stop_using(&dir, "ferrodock", plugins).unwrap();
        assert_eq!(current(&dir).as_deref(), Some("colima"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn writes_a_config_where_there_was_none() {
        let dir = scratch("config-new");
        use_context(&dir, "ferrodock", Path::new("/p"), false).unwrap();
        assert_eq!(current(&dir).as_deref(), Some("ferrodock"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
