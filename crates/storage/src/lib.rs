//! Local persistence boundary for user-selected Kadivox preferences.

use atomicwrites::{AllowOverwrite, AtomicFile};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const SETTINGS_FILE: &str = "settings.conf";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowFrame {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub monitor_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preferences {
    pub theme: String,
    pub reduce_motion: bool,
    pub desktop_presence: String,
    pub selected_page: String,
    pub launch_at_login: bool,
    pub window_frame: Option<WindowFrame>,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            theme: "system".into(),
            reduce_motion: false,
            desktop_presence: "automatic".into(),
            selected_page: "General".into(),
            launch_at_login: false,
            window_frame: None,
        }
    }
}

pub fn settings_path() -> io::Result<PathBuf> {
    let base = if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
    }
    .ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "user configuration directory is unavailable",
        )
    })?;

    Ok(base.join("Kadivox").join(SETTINGS_FILE))
}

pub fn load_preferences() -> io::Result<Preferences> {
    let path = settings_path()?;
    match fs::read_to_string(path) {
        Ok(contents) => Ok(parse_preferences(&contents)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Preferences::default()),
        Err(error) => Err(error),
    }
}

pub fn save_preferences(preferences: &Preferences) -> io::Result<()> {
    let path = settings_path()?;
    write_preferences(&path, preferences)
}

fn write_preferences(path: &Path, preferences: &Preferences) -> io::Result<()> {
    let parent = path.parent().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "settings path has no parent")
    })?;
    fs::create_dir_all(parent)?;

    AtomicFile::new(path, AllowOverwrite)
        .write(|file| file.write_all(serialize_preferences(preferences).as_bytes()))
        .map_err(io::Error::from)
}

fn serialize_preferences(preferences: &Preferences) -> String {
    let mut contents = format!(
        "version=1\ntheme={}\nreduce_motion={}\ndesktop_presence={}\nselected_page={}\nlaunch_at_login={}\n",
        safe_value(&preferences.theme),
        preferences.reduce_motion,
        safe_value(&preferences.desktop_presence),
        safe_value(&preferences.selected_page),
        preferences.launch_at_login,
    );

    if let Some(frame) = &preferences.window_frame {
        contents.push_str(&format!(
            "window_x={}\nwindow_y={}\nwindow_width={}\nwindow_height={}\nwindow_monitor={}\n",
            frame.x,
            frame.y,
            frame.width,
            frame.height,
            encode_hex(frame.monitor_id.as_bytes()),
        ));
    }

    contents
}

fn parse_preferences(contents: &str) -> Preferences {
    let mut preferences = Preferences::default();
    let mut x = None;
    let mut y = None;
    let mut width = None;
    let mut height = None;
    let mut monitor_id = String::new();

    for line in contents.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key {
            "theme" if matches!(value, "system" | "light" | "dark") => {
                preferences.theme = value.into()
            }
            "reduce_motion" => preferences.reduce_motion = value == "true",
            "desktop_presence" if matches!(value, "automatic" | "minimal" | "hidden") => {
                preferences.desktop_presence = value.into();
            }
            "selected_page" if value == "Privacy" => {
                preferences.selected_page = "PrivacySecurity".into()
            }
            "selected_page" if is_known_page(value) => preferences.selected_page = value.into(),
            "launch_at_login" => preferences.launch_at_login = value == "true",
            "window_x" => x = value.parse().ok(),
            "window_y" => y = value.parse().ok(),
            "window_width" => width = value.parse().ok(),
            "window_height" => height = value.parse().ok(),
            "window_monitor" => monitor_id = decode_hex(value).unwrap_or_default(),
            _ => {}
        }
    }

    if let (Some(x), Some(y), Some(width), Some(height)) = (x, y, width, height) {
        if (760..=2400).contains(&width) && (520..=1800).contains(&height) {
            preferences.window_frame = Some(WindowFrame {
                x,
                y,
                width,
                height,
                monitor_id,
            });
        }
    }

    preferences
}

fn safe_value(value: &str) -> String {
    value
        .chars()
        .filter(|character| !character.is_control() && *character != '=')
        .collect()
}

fn is_known_page(page: &str) -> bool {
    matches!(
        page,
        "General"
            | "Appearance"
            | "Presence"
            | "Activity"
            | "Agents"
            | "Notifications"
            | "Wellness"
            | "Attention"
            | "Privacy"
            | "PrivacySecurity"
            | "Privacy & Security"
            | "Feedback"
            | "About"
    )
}

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        encoded.push(HEX[(byte >> 4) as usize] as char);
        encoded.push(HEX[(byte & 0x0f) as usize] as char);
    }
    encoded
}

fn decode_hex(encoded: &str) -> Option<String> {
    if encoded.len() % 2 != 0 {
        return None;
    }
    let bytes = encoded
        .as_bytes()
        .chunks_exact(2)
        .map(|chunk| u8::from_str_radix(std::str::from_utf8(chunk).ok()?, 16).ok())
        .collect::<Option<Vec<_>>>()?;
    String::from_utf8(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::{
        Preferences, WindowFrame, parse_preferences, serialize_preferences, write_preferences,
    };
    use atomicwrites::{AllowOverwrite, AtomicFile};
    use std::fs;
    use std::io::{self, Write};

    #[test]
    fn preferences_round_trip_with_window_geometry() {
        let preferences = Preferences {
            theme: "dark".into(),
            reduce_motion: true,
            desktop_presence: "hidden".into(),
            selected_page: "Privacy & Security".into(),
            launch_at_login: true,
            window_frame: Some(WindowFrame {
                x: -1280,
                y: 40,
                width: 960,
                height: 680,
                monitor_id: "Studio Display".into(),
            }),
        };

        assert_eq!(
            parse_preferences(&serialize_preferences(&preferences)),
            preferences
        );
    }

    #[test]
    fn every_settings_page_and_choice_survives_a_restart() {
        for page in [
            "General",
            "Appearance",
            "Presence",
            "Activity",
            "Agents",
            "Notifications",
            "Wellness",
            "Attention",
            "PrivacySecurity",
            "Feedback",
            "About",
        ] {
            for (theme, presence, reduce_motion) in [
                ("system", "automatic", false),
                ("light", "minimal", true),
                ("dark", "hidden", false),
            ] {
                let preferences = Preferences {
                    theme: theme.into(),
                    reduce_motion,
                    desktop_presence: presence.into(),
                    selected_page: page.into(),
                    ..Preferences::default()
                };
                assert_eq!(
                    parse_preferences(&serialize_preferences(&preferences)),
                    preferences,
                    "{page} {theme} {presence}"
                );
            }
        }
    }

    #[test]
    fn invalid_preferences_fall_back_to_defaults() {
        let preferences = parse_preferences(
            "theme=neon\nreduce_motion=yes\ndesktop_presence=always\nselected_page=Unknown\nwindow_width=200\nwindow_height=100\n",
        );

        assert_eq!(preferences, Preferences::default());
    }

    #[test]
    fn malformed_unicode_monitor_id_is_ignored_without_panicking() {
        let preferences = parse_preferences(
            "window_x=0\nwindow_y=0\nwindow_width=960\nwindow_height=680\nwindow_monitor=éé\nselected_page=Privacy\n",
        );

        assert_eq!(preferences.selected_page, "PrivacySecurity");
        assert_eq!(preferences.window_frame.unwrap().monitor_id, "");
    }

    #[test]
    fn preferences_write_and_reload_from_one_settings_file() {
        let path =
            std::env::temp_dir().join(format!("kadivox-settings-test-{}.conf", std::process::id()));
        let preferences = Preferences {
            theme: "light".into(),
            selected_page: "Appearance".into(),
            ..Preferences::default()
        };

        write_preferences(&path, &preferences).expect("write preferences");
        let restored = parse_preferences(&fs::read_to_string(&path).expect("read preferences"));
        fs::remove_file(&path).expect("remove test preferences");

        assert_eq!(restored, preferences);
    }

    #[test]
    fn failed_atomic_write_preserves_existing_preferences() {
        let path = std::env::temp_dir().join(format!(
            "kadivox-settings-atomic-failure-{}.conf",
            std::process::id()
        ));
        let original = Preferences {
            theme: "dark".into(),
            ..Preferences::default()
        };
        write_preferences(&path, &original).expect("write initial preferences");

        let result: Result<(), atomicwrites::Error<io::Error>> =
            AtomicFile::new(&path, AllowOverwrite).write(|file| {
                file.write_all(b"incomplete")?;
                Err(io::Error::other("simulated write failure"))
            });

        assert!(result.is_err());
        let restored = parse_preferences(&fs::read_to_string(&path).expect("read preserved file"));
        fs::remove_file(&path).expect("remove test preferences");
        assert_eq!(restored, original);
    }
}
