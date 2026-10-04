use std::fs;
use std::io;
use std::path::PathBuf;

#[cfg(target_os = "linux")]
pub(crate) fn set_launch_at_login(enabled: bool) -> io::Result<()> {
    let config_dir = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "user config directory is unavailable",
            )
        })?;
    let entry_path = config_dir.join("autostart").join("kadivox.desktop");

    if enabled {
        let executable = std::env::current_exe()?;
        let executable = executable
            .to_string_lossy()
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('$', "\\$")
            .replace('`', "\\`");
        let contents = format!(
            "[Desktop Entry]\nType=Application\nName=Kadivox\nComment=Open Kadivox settings; sessions start manually\nExec=\"{executable}\"\nTerminal=false\nX-GNOME-Autostart-enabled=true\n"
        );
        fs::create_dir_all(entry_path.parent().expect("autostart path has a parent"))?;
        fs::write(entry_path, contents)
    } else {
        match fs::remove_file(entry_path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn set_launch_at_login(_enabled: bool) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "launch at login is not implemented for this platform",
    ))
}

pub(crate) fn is_launch_at_login_enabled() -> bool {
    #[cfg(target_os = "linux")]
    {
        let path = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
            .map(|config| config.join("autostart/kadivox.desktop"));
        path.is_some_and(|path| path.is_file())
    }
    #[cfg(not(target_os = "linux"))]
    false
}
