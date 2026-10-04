use crate::MainWindow;
use slint::ComponentHandle;

pub(crate) fn run() -> Result<(), slint::PlatformError> {
    let window = MainWindow::new()?;
    window.on_set_state({
        let window = window.as_weak();
        move |next_state| {
            if let Some(window) = window.upgrade() {
                let current_state = window.get_app_state();
                let valid = matches!(
                    (current_state.as_str(), next_state.as_str()),
                    ("ready", "active" | "off")
                        | ("active", "paused" | "ready" | "off")
                        | ("paused", "active" | "ready" | "off")
                        | ("off", "ready")
                );
                if valid {
                    window.set_app_state(next_state);
                }
            }
        }
    });
    window.on_set_theme({
        let window = window.as_weak();
        move |theme| {
            if matches!(theme.as_str(), "system" | "light" | "dark") {
                if let Some(window) = window.upgrade() {
                    window.set_theme_mode(theme);
                }
            }
        }
    });
    window.run()?;
    super::shutdown::finish(window);
    Ok(())
}
