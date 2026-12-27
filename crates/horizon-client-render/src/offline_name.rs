//! The offline player name, when neither `--name`, `HORIZON_PLAYER_NAME` nor a
//! signed-in account gives one. Vanilla's client defaults `--username` to
//! `"Player" + System.currentTimeMillis() % 1000` (net.minecraft.client.main.Main)
//! and the official launcher always passes the account's name, so two players
//! rarely share one. Horizon used plain `Player` for everyone, which is also
//! the LAN host's own profile: every guest got the host's offline UUID and was
//! refused with "You logged in from another location". The generated name is
//! kept in `horizon-player.txt` next to `options.txt` so the same player gets
//! the same offline UUID (and inventory on a friend's world) every time.
//!
//! The player may choose the name instead (Options > Skin Customization): the file then marks it
//! chosen, and worlds open with it even while an account is signed in. The file also keeps the
//! player's own skin (`own_skin`). One `key:value` per line.
use std::{fs, path::Path};

pub const FILE: &str = "config/player.json";
const LEGACY_FILE: &str = "horizon-player.txt";
const NAME: &str = "name";
/// Marks the name as the player's choice, not a generated one.
const CHOSEN: &str = "chosen";

/// StringUtil.isValidPlayerName, plus not empty (the login screen sends at least one character):
/// the LAN host's check too (horizon-client's `lan::conn::valid_name`).
pub fn is_valid(name: &str) -> bool {
    (1..=16).contains(&name.len()) && name.chars().all(|c| c as u32 > 32 && (c as u32) < 127)
}

/// A name the player may choose: 3 to 16 of `A-Z`, `a-z`, `0-9` and `_`, the names Mojang gives
/// profiles, which every server takes.
pub fn is_valid_choice(name: &str) -> bool {
    (3..=16).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Keep `name` as the player's chosen name; refused, the file as it was, unless
/// [`is_valid_choice`].
pub fn choose(dir: &Path, name: &str) -> Result<(), String> {
    if !is_valid_choice(name) {
        return Err(format!(
            "\"{name}\" is not a name: 3 to 16 letters, digits or _"
        ));
    }
    set_values(dir, &[(NAME, Some(name)), (CHOSEN, Some("true"))])
        .map_err(|e| format!("could not keep the name: {e}"))
}

/// The name the player chose, if they chose one.
pub fn chosen(dir: &Path) -> Option<String> {
    if value(dir, CHOSEN).as_deref() != Some("true") {
        return None;
    }
    value(dir, NAME).filter(|name| is_valid(name))
}

/// The name single player's worlds open with: the chosen one, else the signed-in account's, else
/// the kept offline name.
pub fn for_worlds(dir: &Path) -> String {
    match crate::auth::current() {
        Some(account) => chosen(dir).unwrap_or_else(|| account.name.clone()),
        None => load_or_create(dir),
    }
}

fn player_json_path(dir: &Path) -> std::path::PathBuf {
    crate::logging::player_file(dir)
}

fn read_map(dir: &Path) -> serde_json::Map<String, serde_json::Value> {
    let path = player_json_path(dir);
    if let Ok(text) = fs::read_to_string(&path)
        && let Ok(serde_json::Value::Object(map)) = serde_json::from_str(&text)
    {
        return map;
    }
    let legacy = crate::logging::home_of(dir).join(LEGACY_FILE);
    let mut map = serde_json::Map::new();
    if let Ok(text) = fs::read_to_string(legacy) {
        for line in text.lines().map(|l| l.trim_end_matches('\r')) {
            if let Some((k, v)) = line.split_once(':') {
                map.insert(k.to_owned(), serde_json::Value::String(v.to_owned()));
            }
        }
    }
    map
}

/// `key`'s value in `dir`'s `config/player.json`.
pub fn value(dir: &Path, key: &str) -> Option<String> {
    match read_map(dir).get(key)? {
        serde_json::Value::String(s) => Some(s.clone()),
        serde_json::Value::Bool(b) => Some(b.to_string()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// Set these keys in `dir`'s `config/player.json` (None removes one).
pub fn set_values(dir: &Path, values: &[(&str, Option<&str>)]) -> std::io::Result<()> {
    let path = player_json_path(dir);
    let mut map = read_map(dir);
    for (k, v) in values {
        match v {
            Some(val) => {
                map.insert(
                    (*k).to_owned(),
                    serde_json::Value::String((*val).to_owned()),
                );
            }
            None => {
                map.remove(*k);
            }
        }
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(&serde_json::Value::Object(map))
        .map_err(std::io::Error::other)?;
    fs::write(&path, text + "\n")
}

/// `Player` and five digits (vanilla's default has three: one shared name in a
/// thousand pairs is too many for a game that keeps it).
pub fn generate(seed: u64) -> String {
    format!("Player{:05}", seed % 100_000)
}

/// The name kept in `dir`, created on first use. A file that can't be written
/// still yields a name for this run.
pub fn load_or_create(dir: &Path) -> String {
    if let Some(name) = value(dir, NAME).filter(|name| is_valid(name)) {
        return name;
    }
    let name = generate(seed());
    if let Err(e) = set_values(dir, &[(NAME, Some(&name)), (CHOSEN, None)]) {
        log::warn!(
            "Horizon: could not keep the player name in {}: {e}",
            dir.join(FILE).display()
        );
    }
    name
}

fn seed() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    // Two players starting the game in the same millisecond still differ.
    let mut x = nanos ^ u64::from(std::process::id()).rotate_left(32);
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^ (x >> 33)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!(
            "horizon-offline-name-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn generated_names_are_valid_and_never_the_hosts_profile() {
        for seed in [0, 7, 99_999, 100_000, u64::MAX] {
            let name = generate(seed);
            assert!(is_valid(&name), "{name}");
            // The LAN host's own profile (game/chat.rs PLAYER_NAME).
            assert_ne!(name, "Player");
            assert_eq!(name.len(), 11);
        }
        assert_eq!(generate(42), "Player00042");
    }

    #[test]
    fn the_name_is_kept_and_reused() {
        let d = dir("kept");
        let first = load_or_create(&d);
        assert_eq!(value(&d, NAME).as_deref(), Some(first.as_str()));
        assert_eq!(load_or_create(&d), first);
        // An edited JSON name is used as it is.
        fs::create_dir_all(d.join("config")).unwrap();
        fs::write(d.join(FILE), "{\"name\":\"Alex_2\"}\n").unwrap();
        assert_eq!(load_or_create(&d), "Alex_2");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn invalid_names_are_replaced() {
        for text in [
            "",
            "{}",
            "{\"name\":\"\"}",
            "{\"name\":\"has space\"}",
            "{\"name\":\"ThisNameIsTooLong17\"}",
            "{\"name\":\"été\"}",
        ] {
            let d = dir("invalid");
            fs::create_dir_all(d.join("config")).unwrap();
            fs::write(d.join(FILE), text).unwrap();
            let name = load_or_create(&d);
            assert!(
                name.starts_with("Player") && is_valid(&name),
                "{text:?} -> {name}"
            );
            assert_eq!(load_or_create(&d), name);
            let _ = fs::remove_dir_all(&d);
        }
    }

    #[test]
    fn a_chosen_name_is_three_to_sixteen_letters_digits_or_underscores() {
        for good in [
            "Abc",
            "Notch",
            "jeb_",
            "Player00042",
            "A_b_C_1234567890",
            "___",
        ] {
            assert!(is_valid_choice(good), "{good}");
        }
        for bad in [
            "",
            "ab",
            "ThisNameIsTooLong",
            "has space",
            "dash-name",
            "été",
            "Ünder",
            "dot.name",
            "tab\tname",
        ] {
            assert!(!is_valid_choice(bad), "{bad:?}");
        }
    }

    #[test]
    fn a_chosen_name_is_kept_beside_the_other_lines() {
        let d = dir("chosen");
        let generated = load_or_create(&d);
        assert_eq!(chosen(&d), None);
        set_values(
            &d,
            &[
                (NAME, Some(&generated)),
                ("skin", Some("alex.png")),
                ("model", Some("slim")),
            ],
        )
        .unwrap();
        assert!(choose(&d, "no").is_err());
        assert!(choose(&d, "bad name").is_err());
        assert_eq!(chosen(&d), None);
        assert_eq!(load_or_create(&d), generated);
        choose(&d, "Steve_2").unwrap();
        assert_eq!(chosen(&d).as_deref(), Some("Steve_2"));
        assert_eq!(load_or_create(&d), "Steve_2");
        // A name replaced by a generated one is no longer the player's choice; the rest stays.
        set_values(&d, &[(NAME, Some("bad name"))]).unwrap();
        let again = load_or_create(&d);
        assert!(again.starts_with("Player"), "{again}");
        assert_eq!(chosen(&d), None);
        assert_eq!(value(&d, "skin").as_deref(), Some("alex.png"));
        assert_eq!(value(&d, "model").as_deref(), Some("slim"));
        let _ = fs::remove_dir_all(&d);
    }
}
