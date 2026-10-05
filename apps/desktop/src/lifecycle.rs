use crate::SettingsWindow;
use crate::platform::{self, SystemAppearance};
use crate::startup;
use kadivox_storage::{Preferences, WindowFrame, load_preferences, save_preferences};
use slint::winit_030::{WinitWindowAccessor, winit};
use slint::{CloseRequestResponse, ComponentHandle, SharedString, Timer, TimerMode};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

struct SearchEntry {
    id: &'static str,
    page: &'static str,
    keywords: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SettingsPage {
    General,
    Appearance,
    Presence,
    Activity,
    Agents,
    Notifications,
    Wellness,
    Attention,
    PrivacySecurity,
    Feedback,
    About,
}

impl SettingsPage {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "General" => Some(Self::General),
            "Appearance" => Some(Self::Appearance),
            "Presence" => Some(Self::Presence),
            "Activity" => Some(Self::Activity),
            "Agents" => Some(Self::Agents),
            "Notifications" => Some(Self::Notifications),
            "Wellness" => Some(Self::Wellness),
            "Attention" => Some(Self::Attention),
            "Privacy" | "PrivacySecurity" | "Privacy & Security" => Some(Self::PrivacySecurity),
            "Feedback" => Some(Self::Feedback),
            "About" => Some(Self::About),
            _ => None,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Appearance => "Appearance",
            Self::Presence => "Presence",
            Self::Activity => "Activity",
            Self::Agents => "Agents",
            Self::Notifications => "Notifications",
            Self::Wellness => "Wellness",
            Self::Attention => "Attention",
            Self::PrivacySecurity => "PrivacySecurity",
            Self::Feedback => "Feedback",
            Self::About => "About",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ShortcutAction {
    Search,
    General,
}

fn shortcut_action(is_macos: bool, control: bool, meta: bool, key: &str) -> Option<ShortcutAction> {
    let primary_modifier = if is_macos { meta } else { control };
    if !primary_modifier {
        return None;
    }
    match key.to_ascii_lowercase().as_str() {
        "f" => Some(ShortcutAction::Search),
        "," => Some(ShortcutAction::General),
        _ => None,
    }
}

const SEARCH_ENTRIES: &[SearchEntry] = &[
    SearchEntry {
        id: "launch-at-login",
        page: "General",
        keywords: "launch at login startup app start boot general manually session",
    },
    SearchEntry {
        id: "theme",
        page: "Appearance",
        keywords: "theme appearance system light dark color",
    },
    SearchEntry {
        id: "reduce-motion",
        page: "Appearance",
        keywords: "reduce motion animation transition movement",
    },
    SearchEntry {
        id: "presence",
        page: "Presence",
        keywords: "presence desktop automatic minimal hidden capsule",
    },
    SearchEntry {
        id: "Activity",
        page: "Activity",
        keywords: "activity active time session idle longest continuous work analytics",
    },
    SearchEntry {
        id: "Feedback",
        page: "Feedback",
        keywords: "feedback bug idea design message contact rating",
    },
    SearchEntry {
        id: "Agents",
        page: "Agents",
        keywords: "agents connections claude codex gemini antigravity opencode",
    },
    SearchEntry {
        id: "Notifications",
        page: "Notifications",
        keywords: "notifications approvals completion errors reminders",
    },
    SearchEntry {
        id: "Wellness",
        page: "Wellness",
        keywords: "wellness breaks long sessions",
    },
    SearchEntry {
        id: "Attention",
        page: "Attention",
        keywords: "attention camera gaze tracking",
    },
    SearchEntry {
        id: "PrivacySecurity",
        page: "PrivacySecurity",
        keywords: "privacy security local telemetry permissions data",
    },
    SearchEntry {
        id: "About",
        page: "About",
        keywords: "about version proprietary kadivox",
    },
];

pub(crate) fn run() -> Result<(), Box<dyn std::error::Error>> {
    let settings = SettingsWindow::new()?;
    let mut initial_preferences = load_preferences().unwrap_or_default();
    let login_enabled = startup::is_launch_at_login_enabled();
    initial_preferences.launch_at_login = login_enabled;
    let preferences = Rc::new(RefCell::new(initial_preferences));

    apply_preferences(&settings, &preferences.borrow());
    install_preference_handlers(&settings, &preferences);
    install_window_events(&settings, &preferences);
    let settings_weak_for_appearance = settings.as_weak();
    platform::watch_appearance(move |appearance| {
        let settings_weak = settings_weak_for_appearance.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(settings) = settings_weak.upgrade() {
                let native_theme = settings
                    .window()
                    .with_winit_window(|window| window.theme())
                    .flatten();
                let appearance = if appearance == SystemAppearance::Unknown {
                    match native_theme {
                        Some(winit::window::Theme::Light) => SystemAppearance::Light,
                        Some(winit::window::Theme::Dark) => SystemAppearance::Dark,
                        None => SystemAppearance::Unknown,
                    }
                } else {
                    appearance
                };
                settings.set_system_appearance(appearance.as_str().into());
            }
        });
    });

    if let Some(frame) = &preferences.borrow().window_frame {
        settings.window().set_size(slint::PhysicalSize::new(
            frame.width.clamp(760, 2400),
            frame.height.clamp(520, 1800),
        ));
    }
    let settings_weak = settings.as_weak();
    let preferences_for_restore = Rc::clone(&preferences);
    Timer::single_shot(Duration::from_millis(0), move || {
        if let Some(settings) = settings_weak.upgrade() {
            restore_window_geometry(&settings, &preferences_for_restore.borrow());
            save_window_frame(&settings, &preferences_for_restore);
        }
    });
    settings.show()?;
    slint::run_event_loop_until_quit()?;
    Ok(())
}

fn apply_preferences(settings: &SettingsWindow, preferences: &Preferences) {
    settings.set_selected_page(
        valid_page(&preferences.selected_page)
            .unwrap_or("General")
            .into(),
    );
    settings.set_theme_mode(valid_theme(&preferences.theme).unwrap_or("system").into());
    settings.set_reduce_motion(preferences.reduce_motion);
    settings.set_presence_mode(
        valid_presence(&preferences.desktop_presence)
            .unwrap_or("automatic")
            .into(),
    );
    settings.set_launch_at_login(preferences.launch_at_login);
    settings.set_platform_label(platform_label().into());
    let native_theme = settings
        .window()
        .with_winit_window(|window| window.theme())
        .flatten();
    let appearance = platform::current_appearance(native_theme);
    settings.set_system_appearance(appearance.as_str().into());
    settings.set_build_channel(
        option_env!("KADIVOX_BUILD_CHANNEL")
            .unwrap_or("Development")
            .into(),
    );
    settings.set_feedback_endpoint_configured(configured_feedback_endpoint().is_some());
}

fn install_preference_handlers(settings: &SettingsWindow, preferences: &Rc<RefCell<Preferences>>) {
    let settings_weak = settings.as_weak();
    let preferences_for_navigation = Rc::clone(preferences);
    let settings_weak_for_navigation = settings_weak.clone();
    settings.on_navigate(move |page| {
        if let Some(page) = valid_page(page.as_str()) {
            let mut preferences = preferences_for_navigation.borrow_mut();
            let previous_page = preferences.selected_page.clone();
            preferences.selected_page = page.into();
            if save_preferences(&preferences).is_err() {
                preferences.selected_page = previous_page.clone();
                if let Some(settings) = settings_weak_for_navigation.upgrade() {
                    settings.set_selected_page(previous_page.into());
                }
            }
        }
    });

    let settings_weak_for_search = settings_weak.clone();
    settings.on_search_changed(move |query| {
        if let Some(settings) = settings_weak_for_search.upgrade() {
            set_search_results(&settings, query.as_str());
        }
    });

    let settings_weak_for_result = settings_weak.clone();
    let preferences_for_result = Rc::clone(preferences);
    settings.on_select_search_result(move |result| {
        if let Some(entry) = SEARCH_ENTRIES
            .iter()
            .find(|entry| entry.id == result.as_str())
        {
            {
                let mut preferences = preferences_for_result.borrow_mut();
                preferences.selected_page = entry.page.into();
                let _ = save_preferences(&preferences);
            }
            if let Some(settings) = settings_weak_for_result.upgrade() {
                settings.set_search_query("".into());
                settings.set_search_results((&[] as &[SharedString]).into());
                settings.set_selected_page(entry.page.into());
            }
        }
    });

    let preferences_for_theme = Rc::clone(preferences);
    let settings_weak_for_theme = settings_weak.clone();
    settings.on_set_theme(move |theme| {
        if let Some(theme) = valid_theme(theme.as_str()) {
            let mut preferences = preferences_for_theme.borrow_mut();
            let previous_theme = preferences.theme.clone();
            preferences.theme = theme.into();
            if save_preferences(&preferences).is_err() {
                preferences.theme = previous_theme.clone();
                if let Some(settings) = settings_weak_for_theme.upgrade() {
                    settings.set_theme_mode(previous_theme.into());
                }
            }
        }
    });

    let preferences_for_motion = Rc::clone(preferences);
    let settings_weak_for_motion = settings_weak.clone();
    settings.on_set_reduce_motion(move |enabled| {
        let mut preferences = preferences_for_motion.borrow_mut();
        let previous = preferences.reduce_motion;
        preferences.reduce_motion = enabled;
        if save_preferences(&preferences).is_err() {
            preferences.reduce_motion = previous;
            if let Some(settings) = settings_weak_for_motion.upgrade() {
                settings.set_reduce_motion(previous);
            }
        }
    });

    let preferences_for_presence = Rc::clone(preferences);
    let settings_weak_for_presence = settings_weak.clone();
    settings.on_set_presence(move |mode| {
        if let Some(mode) = valid_presence(mode.as_str()) {
            let mut preferences = preferences_for_presence.borrow_mut();
            let previous = preferences.desktop_presence.clone();
            preferences.desktop_presence = mode.into();
            if save_preferences(&preferences).is_err() {
                preferences.desktop_presence = previous.clone();
                if let Some(settings) = settings_weak_for_presence.upgrade() {
                    settings.set_presence_mode(previous.into());
                }
            }
        }
    });

    let settings_weak_for_login = settings_weak.clone();
    let preferences_for_login = Rc::clone(preferences);
    settings.on_set_launch_at_login(move |enabled| {
        if startup::set_launch_at_login(enabled).is_ok() {
            let mut preferences = preferences_for_login.borrow_mut();
            preferences.launch_at_login = enabled;
            let _ = save_preferences(&preferences);
        } else if let Some(settings) = settings_weak_for_login.upgrade() {
            settings.set_launch_at_login(startup::is_launch_at_login_enabled());
        }
    });

    let settings_weak_for_feedback = settings_weak.clone();
    settings.on_send_feedback(move |rating, category, message, email| {
        let Some(endpoint) = configured_feedback_endpoint() else {
            if let Some(settings) = settings_weak_for_feedback.upgrade() {
                settings.set_feedback_status("Feedback is not connected in this build.".into());
            }
            return;
        };

        let Some(category) = (match category.as_str() {
            "bug" => Some("bug"),
            "idea" => Some("idea"),
            "design" => Some("design"),
            "other" => Some("other"),
            _ => None,
        }) else {
            return;
        };
        let platform = if cfg!(target_os = "linux") {
            "linux"
        } else if cfg!(target_os = "windows") {
            "windows"
        } else if cfg!(target_os = "macos") {
            "macos"
        } else {
            "other"
        };
        let payload = serde_json::json!({
            "rating": rating,
            "category": category,
            "message": message.as_str(),
            "email_optional": if email.is_empty() { None } else { Some(email.as_str()) },
            "app_version": env!("CARGO_PKG_VERSION"),
            "platform": platform,
        });
        if let Some(settings) = settings_weak_for_feedback.upgrade() {
            settings.set_feedback_sending(true);
            settings.set_feedback_status("Sending feedback...".into());
        }
        let settings_weak = settings_weak_for_feedback.clone();
        std::thread::spawn(move || {
            let sent = ureq::post(&endpoint)
                .set("Content-Type", "application/json")
                .timeout(Duration::from_secs(8))
                .send_json(payload)
                .is_ok();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(settings) = settings_weak.upgrade() {
                    settings.set_feedback_sending(false);
                    settings.set_feedback_status(if sent {
                        "Thank you. Your feedback was sent.".into()
                    } else {
                        "Could not send feedback. Your message is still here.".into()
                    });
                    if sent {
                        settings.set_feedback_rating(0);
                        settings.set_feedback_message("".into());
                        settings.set_feedback_email("".into());
                    }
                }
            });
        });
    });

    let settings_weak_for_close = settings_weak.clone();
    let preferences_for_close = Rc::clone(preferences);
    settings.on_close_settings(move || {
        if let Some(settings) = settings_weak_for_close.upgrade() {
            save_window_frame(&settings, &preferences_for_close);
            settings.window().hide().ok();
        }
        slint::quit_event_loop().ok();
    });

    let settings_weak_for_native_close = settings.as_weak();
    let preferences_for_native_close = Rc::clone(preferences);
    settings.window().on_close_requested(move || {
        eprintln!("Kadivox Settings: native close requested");
        if let Some(settings) = settings_weak_for_native_close.upgrade() {
            save_window_frame(&settings, &preferences_for_native_close);
        }
        slint::quit_event_loop().ok();
        CloseRequestResponse::HideWindow
    });
}

fn set_search_results(settings: &SettingsWindow, query: &str) {
    let query = query.trim().to_lowercase();
    let results = if query.is_empty() {
        Vec::new()
    } else {
        SEARCH_ENTRIES
            .iter()
            .filter(|entry| {
                entry.id.to_lowercase().contains(&query)
                    || entry.page.to_lowercase().contains(&query)
                    || entry.keywords.contains(&query)
                    || query
                        .split_whitespace()
                        .all(|word| entry.keywords.contains(word))
            })
            .map(|entry| SharedString::from(entry.id))
            .collect::<Vec<_>>()
    };
    settings.set_search_results(results.as_slice().into());
}

fn valid_theme(value: &str) -> Option<&'static str> {
    match value {
        "system" => Some("system"),
        "light" => Some("light"),
        "dark" => Some("dark"),
        _ => None,
    }
}

fn valid_presence(value: &str) -> Option<&'static str> {
    match value {
        "automatic" => Some("automatic"),
        "minimal" => Some("minimal"),
        "hidden" => Some("hidden"),
        _ => None,
    }
}

fn valid_page(value: &str) -> Option<&'static str> {
    SettingsPage::parse(value).map(SettingsPage::as_str)
}

fn configured_feedback_endpoint() -> Option<String> {
    let endpoint = std::env::var("KADIVOX_FEEDBACK_ENDPOINT").ok()?;
    let local_http = endpoint.starts_with("http://localhost:")
        || endpoint.starts_with("http://127.0.0.1:")
        || endpoint.starts_with("http://[::1]:");
    if (endpoint.starts_with("https://") || local_http) && endpoint.ends_with("/v1/feedback") {
        Some(endpoint)
    } else {
        None
    }
}

fn platform_label() -> &'static str {
    if cfg!(target_os = "linux") {
        let is_gnome = std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|desktop| {
            desktop
                .split(':')
                .any(|name| name.eq_ignore_ascii_case("gnome"))
        });
        let is_wayland = std::env::var("XDG_SESSION_TYPE")
            .is_ok_and(|session| session.eq_ignore_ascii_case("wayland"));
        if is_gnome && is_wayland {
            "Linux GNOME + Wayland"
        } else {
            "Linux (integration unavailable)"
        }
    } else if cfg!(target_os = "windows") {
        "Windows"
    } else if cfg!(target_os = "macos") {
        "macOS"
    } else {
        "Unsupported platform"
    }
}

fn install_window_events(settings: &SettingsWindow, preferences: &Rc<RefCell<Preferences>>) {
    let settings_weak = settings.as_weak();
    let modifiers = Rc::new(Cell::new(winit::keyboard::ModifiersState::empty()));
    let modifiers_for_events = Rc::clone(&modifiers);
    let preferences_for_events = Rc::clone(preferences);
    let geometry_timer = Rc::new(Timer::default());
    let timer_for_events = Rc::clone(&geometry_timer);
    let preferences_for_geometry = Rc::clone(preferences);
    settings.window().on_winit_window_event(move |_, event| {
        match event {
            winit::event::WindowEvent::ModifiersChanged(modifiers) => {
                modifiers_for_events.set(modifiers.state());
            }
            winit::event::WindowEvent::ThemeChanged(theme) => {
                if let Some(settings) = settings_weak.upgrade() {
                    let appearance = match theme {
                        winit::window::Theme::Light => SystemAppearance::Light,
                        winit::window::Theme::Dark => SystemAppearance::Dark,
                    };
                    if !cfg!(target_os = "linux") || settings.get_system_appearance() == "unknown" {
                        settings.set_system_appearance(appearance.as_str().into());
                    }
                }
            }
            winit::event::WindowEvent::Moved(_) | winit::event::WindowEvent::Resized(_) => {
                let settings_weak = settings_weak.clone();
                let preferences = Rc::clone(&preferences_for_geometry);
                timer_for_events.start(
                    TimerMode::SingleShot,
                    Duration::from_millis(450),
                    move || {
                        if let Some(settings) = settings_weak.upgrade() {
                            save_window_frame(&settings, &preferences);
                        }
                    },
                );
            }
            winit::event::WindowEvent::KeyboardInput { event, .. }
                if event.state == winit::event::ElementState::Pressed && !event.repeat =>
            {
                let modifier_state = modifiers_for_events.get();
                let key = match event.physical_key {
                    winit::keyboard::PhysicalKey::Code(winit::keyboard::KeyCode::KeyF) => "f",
                    winit::keyboard::PhysicalKey::Code(winit::keyboard::KeyCode::Comma) => ",",
                    _ => "",
                };
                let action = shortcut_action(
                    cfg!(target_os = "macos"),
                    modifier_state.control_key(),
                    modifier_state.super_key(),
                    key,
                );
                let Some(action) = action else {
                    return slint::winit_030::EventResult::Propagate;
                };
                if let Some(settings) = settings_weak.upgrade() {
                    match action {
                        ShortcutAction::Search => {
                            settings.set_focus_search_request(!settings.get_focus_search_request());
                            return slint::winit_030::EventResult::PreventDefault;
                        }
                        ShortcutAction::General => {
                            settings.set_search_query("".into());
                            settings.set_selected_page("General".into());
                            settings.set_focus_search_request(false);
                            let mut preferences = preferences_for_events.borrow_mut();
                            preferences.selected_page = "General".into();
                            let _ = save_preferences(&preferences);
                            return slint::winit_030::EventResult::PreventDefault;
                        }
                    }
                }
            }
            _ => {}
        }
        slint::winit_030::EventResult::Propagate
    });
}

fn monitor_identity(monitor: &winit::monitor::MonitorHandle) -> String {
    let position = monitor.position();
    let size = monitor.size();
    format!(
        "{}:{}:{}:{}:{}",
        monitor.name().unwrap_or_default(),
        position.x,
        position.y,
        size.width,
        size.height
    )
}

fn restore_window_geometry(settings: &SettingsWindow, preferences: &Preferences) {
    settings.window().with_winit_window(|window| {
        let monitors = window.available_monitors().collect::<Vec<_>>();
        let restored_monitor = preferences.window_frame.as_ref().and_then(|frame| {
            monitors
                .iter()
                .find(|monitor| monitor_identity(monitor) == frame.monitor_id)
                .cloned()
        });
        let monitor = restored_monitor
            .or_else(|| window.current_monitor())
            .or_else(|| window.primary_monitor());
        let Some(monitor) = monitor else {
            return;
        };
        let origin = monitor.position();
        let bounds = monitor.size();
        let saved = preferences
            .window_frame
            .as_ref()
            .filter(|frame| monitor_identity(&monitor) == frame.monitor_id);
        let width = saved
            .map_or(960, |frame| frame.width)
            .clamp(1, bounds.width.max(1));
        let height = saved
            .map_or(680, |frame| frame.height)
            .clamp(1, bounds.height.max(1));
        let x = saved
            .map_or(
                origin.x + bounds.width.saturating_sub(width) as i32 / 2,
                |frame| frame.x,
            )
            .clamp(
                origin.x,
                origin.x + bounds.width.saturating_sub(width) as i32,
            );
        let y = saved
            .map_or(
                origin.y + bounds.height.saturating_sub(height) as i32 / 2,
                |frame| frame.y,
            )
            .clamp(
                origin.y,
                origin.y + bounds.height.saturating_sub(height) as i32,
            );
        settings
            .window()
            .set_size(slint::PhysicalSize::new(width, height));
        let wayland = cfg!(target_os = "linux")
            && std::env::var("XDG_SESSION_TYPE").is_ok_and(|session| session == "wayland");
        if !wayland {
            settings
                .window()
                .set_position(slint::PhysicalPosition::new(x, y));
        }
    });
}

fn save_window_frame(settings: &SettingsWindow, preferences: &Rc<RefCell<Preferences>>) {
    let frame = settings
        .window()
        .with_winit_window(|window| {
            let monitor = window.current_monitor()?;
            let position = window
                .outer_position()
                .unwrap_or_else(|_| monitor.position());
            let size = window.inner_size();
            Some(WindowFrame {
                x: position.x,
                y: position.y,
                width: size.width,
                height: size.height,
                monitor_id: monitor_identity(&monitor),
            })
        })
        .flatten();
    if let Some(frame) = frame {
        let mut preferences = preferences.borrow_mut();
        preferences.window_frame = Some(frame);
        let _ = save_preferences(&preferences);
    }
}

#[cfg(test)]
mod tests {
    use super::{SettingsPage, ShortcutAction, shortcut_action, valid_page};

    #[test]
    fn page_model_has_one_canonical_key_for_each_settings_page() {
        assert_eq!(valid_page("General"), Some("General"));
        assert_eq!(valid_page("Appearance"), Some("Appearance"));
        assert_eq!(valid_page("Activity"), Some("Activity"));
        assert_eq!(valid_page("Privacy"), Some("PrivacySecurity"));
        assert_eq!(valid_page("Privacy & Security"), Some("PrivacySecurity"));
        assert_eq!(valid_page("Feedback"), Some("Feedback"));
        assert_eq!(valid_page("unknown"), None);
        assert_eq!(SettingsPage::parse("About"), Some(SettingsPage::About));
    }

    #[test]
    fn macos_uses_command_shortcuts() {
        assert_eq!(
            shortcut_action(true, false, true, "f"),
            Some(ShortcutAction::Search)
        );
        assert_eq!(
            shortcut_action(true, false, true, ","),
            Some(ShortcutAction::General)
        );
        assert_eq!(shortcut_action(true, true, false, "f"), None);
    }

    #[test]
    fn linux_and_windows_use_control_shortcuts() {
        assert_eq!(
            shortcut_action(false, true, false, "f"),
            Some(ShortcutAction::Search)
        );
        assert_eq!(
            shortcut_action(false, true, false, ","),
            Some(ShortcutAction::General)
        );
        assert_eq!(shortcut_action(false, false, true, "f"), None);
    }
}
