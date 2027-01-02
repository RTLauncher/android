//! Starexx's stick mode per server ([`ServerStick`]) when the player asked the game to remember
//! it: stored in `config/servers.json` under `"input_modes"` (`{"input_modes": {"host": "mode"}}`),
//! preserving all other keys. Reads legacy `servers.txt` as a read-only fallback.
use crate::gamepad::ServerStick;
use std::path::Path;

pub const FILE: &str = "config/servers.json";
const LEGACY_FILE: &str = "servers.txt";
const INPUT_MODES_KEY: &str = "input_modes";

fn key(address: &str) -> String {
    address.trim().to_ascii_lowercase()
}

fn read_root(dir: &Path) -> serde_json::Map<String, serde_json::Value> {
    let path = crate::logging::servers_file(dir);
    std::fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .and_then(|val| match val {
            serde_json::Value::Object(map) => Some(map),
            _ => None,
        })
        .unwrap_or_default()
}

fn legacy_entries(dir: &Path) -> Vec<(String, ServerStick)> {
    let home = crate::logging::home_of(dir);
    let legacy_path = home.join(LEGACY_FILE);
    std::fs::read_to_string(legacy_path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let (address, mode) = line.rsplit_once('=')?;
            Some((key(address), ServerStick::parse(mode)))
        })
        .collect()
}

fn entries(dir: &Path) -> Vec<(String, ServerStick)> {
    let root = read_root(dir);
    if let Some(serde_json::Value::Object(modes)) = root.get(INPUT_MODES_KEY) {
        return modes
            .iter()
            .filter_map(|(addr, val)| {
                let mode = val.as_str()?;
                Some((key(addr), ServerStick::parse(mode)))
            })
            .collect();
    }
    legacy_entries(dir)
}

/// The mode remembered for `address`.
pub fn get(dir: &Path, address: &str) -> Option<ServerStick> {
    let address = key(address);
    entries(dir)
        .into_iter()
        .find(|(a, _)| *a == address)
        .map(|(_, mode)| mode)
}

/// Remember `mode` for `address` (in place of an earlier choice) inside `config/servers.json`.
pub fn set(dir: &Path, address: &str, mode: ServerStick) {
    let address = key(address);
    let mut root = read_root(dir);
    let mut modes = match root.remove(INPUT_MODES_KEY) {
        Some(serde_json::Value::Object(map)) => map,
        _ => {
            let mut migrated = serde_json::Map::new();
            for (addr, m) in legacy_entries(dir) {
                migrated.insert(addr, serde_json::Value::String(m.name().to_owned()));
            }
            migrated
        }
    };
    modes.insert(address, serde_json::Value::String(mode.name().to_owned()));
    root.insert(INPUT_MODES_KEY.into(), serde_json::Value::Object(modes));

    let path = crate::logging::servers_file(dir);
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
        && let Err(e) = std::fs::create_dir_all(parent)
    {
        log::warn!("Horizon: {FILE} folder not created: {e}");
        return;
    }
    let text = match serde_json::to_string_pretty(&serde_json::Value::Object(root)) {
        Ok(text) => text + "\n",
        Err(e) => {
            log::warn!("Horizon: {FILE} not serialized: {e}");
            return;
        }
    };
    let tmp = path.with_extension("json.tmp");
    if let Err(e) = std::fs::write(&tmp, text).and_then(|()| std::fs::rename(&tmp, &path)) {
        let _ = std::fs::remove_file(&tmp);
        log::warn!("Horizon: {FILE} not written: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_keeps_its_own_mode() {
        let dir = std::env::temp_dir().join(format!("starexx-sticks-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(get(&dir, "pika-network.net"), None);
        set(&dir, "Pika-Network.net", ServerStick::Free);
        set(&dir, "play.example.org:25570", ServerStick::Keys);
        set(&dir, "pika-network.net", ServerStick::Keys);
        assert_eq!(get(&dir, "pika-network.net"), Some(ServerStick::Keys));
        assert_eq!(get(&dir, "PLAY.example.org:25570"), Some(ServerStick::Keys));
        assert!(dir.join(FILE).is_file());
        assert!(!dir.join(LEGACY_FILE).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn migrates_legacy_servers_txt_and_preserves_other_keys() {
        let dir = std::env::temp_dir().join(format!("starexx-sticks-mig-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("config")).unwrap();
        std::fs::write(dir.join(LEGACY_FILE), "legacy.example.net=free\n").unwrap();
        std::fs::write(dir.join(FILE), r#"{"servers":[{"ip":"a.example"}]}"#).unwrap();
        assert_eq!(get(&dir, "legacy.example.net"), Some(ServerStick::Free));
        set(&dir, "new.example.net", ServerStick::Keys);
        let parsed: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join(FILE)).unwrap()).unwrap();
        assert!(parsed.get("servers").is_some());
        assert_eq!(parsed["input_modes"]["legacy.example.net"], "free");
        assert_eq!(parsed["input_modes"]["new.example.net"], "keys");
        let _ = std::fs::remove_dir_all(dir);
    }
}
