use crate::platform::{self, SystemAppearance};
use crate::startup;
use crate::{ActivityMetric, NavState, SearchHit, SettingsWindow};
use kadivox_storage::{Preferences, WindowFrame, load_preferences, save_preferences};
use slint::winit_030::{WinitWindowAccessor, winit};
use slint::{CloseRequestResponse, ComponentHandle, ModelRc, SharedString, Timer, TimerMode};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

struct SearchEntry {
    id: &'static str,
    title: &'static str,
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
        title: "Launch at login",
        page: "General",
        keywords: "launch kadivox at login startup start boot sign in general",
    },
    SearchEntry {
        id: "session-behavior",
        title: "Session behavior",
        page: "General",
        keywords: "session behavior launching does not start a session manual deliberate",
    },
    SearchEntry {
        id: "theme",
        title: "Theme",
        page: "Appearance",
        keywords: "theme appearance system light dark color mode look",
    },
    SearchEntry {
        id: "reduce-motion",
        title: "Reduce Motion",
        page: "Appearance",
        keywords: "reduce motion animation transition movement simpler",
    },
    SearchEntry {
        id: "presence",
        title: "Desktop Presence",
        page: "Presence",
        keywords: "presence desktop visibility automatic minimal hidden capsule",
    },
    SearchEntry {
        id: "Activity",
        title: "Activity",
        page: "Activity",
        keywords: "activity active time current session idle longest continuous work analytics history trends",
    },
    SearchEntry {
        id: "Agents",
        title: "Agents",
        page: "Agents",
        keywords: "agents coding connections detected claude codex gemini antigravity opencode",
    },
    SearchEntry {
        id: "Notifications",
        title: "Notifications",
        page: "Notifications",
        keywords: "notifications approvals completion errors alerts reminders",
    },
    SearchEntry {
        id: "Wellness",
        title: "Wellness",
        page: "Wellness",
        keywords: "wellness breaks standing rhythm resume long sessions health",
    },
    SearchEntry {
        id: "Attention",
        title: "Attention",
        page: "Attention",
        keywords: "attention presence display camera gaze focus",
    },
    SearchEntry {
        id: "PrivacySecurity",
        title: "Privacy & Security",
        page: "PrivacySecurity",
        keywords: "privacy security local first account permissions camera telemetry data",
    },
    SearchEntry {
        id: "Feedback",
        title: "Feedback",
        page: "Feedback",
        keywords: "feedback bug idea design other message contact rating email",
    },
    SearchEntry {
        id: "About",
        title: "About",
        page: "About",
        keywords: "about version platform build channel license proprietary kadivox",
    },
];

fn search_entries(query: &str) -> Vec<&'static SearchEntry> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }
    SEARCH_ENTRIES
        .iter()
        .filter(|entry| {
            let haystack = format!(
                "{} {} {} {}",
                entry.id, entry.title, entry.page, entry.keywords
            )
            .to_lowercase();
            query.split_whitespace().all(|word| haystack.contains(word))
        })
        .collect()
}

// Activity events do not exist yet; every metric stays unavailable until a real source records them.
fn activity_metrics() -> Vec<ActivityMetric> {
    [
        ("Active time", "Today"),
        ("Current session", "Since it began"),
        ("Idle time", "Today"),
        ("Longest session", "This week"),
        ("Agent sessions", "Today"),
        ("Completions", "Today"),
        ("Approvals", "Today"),
        ("Errors", "Today"),
        ("Breaks", "Today"),
    ]
    .into_iter()
    .map(|(title, note)| ActivityMetric {
        title: title.into(),
        value: SharedString::new(),
        note: note.into(),
        available: false,
    })
    .collect()
}

pub(crate) fn run() -> Result<(), Box<dyn std::error::Error>> {
    let settings = SettingsWindow::new()?;
    let capsule = crate::CapsuleWindow::new()?;

    let mut initial_preferences = load_preferences().unwrap_or_default();
    let login_enabled = startup::is_launch_at_login_enabled();
    initial_preferences.launch_at_login = login_enabled;
    let preferences = Rc::new(RefCell::new(initial_preferences));

    apply_preferences(&settings, &preferences.borrow());
    install_preference_handlers(&settings, &capsule, &preferences);
    install_window_events(&settings, &preferences);

    capsule.set_state("off".into());
    capsule.set_reduce_motion(preferences.borrow().reduce_motion);
    capsule.set_theme_mode(preferences.borrow().theme.clone().into());

    let capsule_weak_start = capsule.as_weak();
    capsule.on_action_start(move || {
        if let Some(capsule) = capsule_weak_start.upgrade() {
            capsule.set_state("ready".into());

            let capsule_weak = capsule.as_weak();
            Timer::single_shot(Duration::from_millis(600), move || {
                if let Some(capsule) = capsule_weak.upgrade() {
                    capsule.set_state("active".into());
                }
            });
        }
    });

    let capsule_weak_pause = capsule.as_weak();
    capsule.on_action_pause(move || {
        if let Some(capsule) = capsule_weak_pause.upgrade() {
            capsule.set_state("paused".into());
        }
    });

    let capsule_weak_resume = capsule.as_weak();
    capsule.on_action_resume(move || {
        if let Some(capsule) = capsule_weak_resume.upgrade() {
            capsule.set_state("active".into());
        }
    });

    let settings_weak_from_capsule = settings.as_weak();
    capsule.on_action_settings(move || {
        if let Some(settings) = settings_weak_from_capsule.upgrade() {
            settings.show().ok();
        }
    });

    capsule.on_action_exit(move || {
        let _ = slint::quit_event_loop();
    });

    let settings_weak_for_appearance = settings.as_weak();
    let capsule_weak_for_appearance = capsule.as_weak();
    platform::watch_appearance(move |appearance| {
        let settings_weak = settings_weak_for_appearance.clone();
        let capsule_weak = capsule_weak_for_appearance.clone();
        let _ = slint::invoke_from_event_loop(move || {
            let mut appearance_str = appearance.as_str();
            let native_theme = if let Some(settings) = settings_weak.upgrade() {
                settings
                    .window()
                    .with_winit_window(|window| window.theme())
                    .flatten()
            } else {
                None
            };

            if appearance == SystemAppearance::Unknown {
                appearance_str = match native_theme {
                    Some(winit::window::Theme::Light) => "light",
                    Some(winit::window::Theme::Dark) => "dark",
                    None => "unknown",
                };
            }

            if let Some(settings) = settings_weak.upgrade() {
                settings.set_system_appearance(appearance_str.into());
            }
            if let Some(capsule) = capsule_weak.upgrade() {
                capsule.set_system_appearance(appearance_str.into());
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
    let capsule_weak_for_position = capsule.as_weak();
    Timer::single_shot(Duration::from_millis(0), move || {
        if let Some(settings) = settings_weak.upgrade() {
            restore_window_geometry(&settings, &preferences_for_restore.borrow());
            save_window_frame(&settings, &preferences_for_restore);
        }
        if let Some(capsule) = capsule_weak_for_position.upgrade() {
            position_capsule_top_center(&capsule);
        }
    });

    capsule.show()?;

    slint::run_event_loop_until_quit()?;
    Ok(())
}

pub(crate) fn apply_preferences(settings: &SettingsWindow, preferences: &Preferences) {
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
    settings.set_app_version(env!("CARGO_PKG_VERSION").into());
    settings.set_activity_metrics(activity_metrics().as_slice().into());
    settings.set_activity_has_data(false);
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

fn install_preference_handlers(
    settings: &SettingsWindow,
    capsule: &crate::CapsuleWindow,
    preferences: &Rc<RefCell<Preferences>>,
) {
    let settings_weak = settings.as_weak();
    let capsule_weak = capsule.as_weak();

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
                settings.set_search_results(ModelRc::default());
                settings.set_selected_page(entry.page.into());
            }
        }
    });

    let preferences_for_theme = Rc::clone(preferences);
    let settings_weak_for_theme = settings_weak.clone();
    let capsule_weak_for_theme = capsule_weak.clone();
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
            } else if let Some(capsule) = capsule_weak_for_theme.upgrade() {
                capsule.set_theme_mode(preferences.theme.clone().into());
            }
        }
    });

    let preferences_for_motion = Rc::clone(preferences);
    let settings_weak_for_motion = settings_weak.clone();
    let capsule_weak_for_motion = capsule_weak.clone();
    settings.on_set_reduce_motion(move |enabled| {
        let mut preferences = preferences_for_motion.borrow_mut();
        let previous = preferences.reduce_motion;
        preferences.reduce_motion = enabled;
        if save_preferences(&preferences).is_err() {
            preferences.reduce_motion = previous;
            if let Some(settings) = settings_weak_for_motion.upgrade() {
                settings.set_reduce_motion(previous);
            }
        } else if let Some(capsule) = capsule_weak_for_motion.upgrade() {
            capsule.set_reduce_motion(enabled);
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
        let Some(settings) = settings_weak_for_feedback.upgrade() else {
            return;
        };
        let endpoint = configured_feedback_endpoint();
        let Some(category) = prepare_feedback(
            &settings,
            rating,
            category.as_str(),
            message.as_str(),
            email.as_str(),
            endpoint.is_some(),
        ) else {
            return;
        };
        let Some(endpoint) = endpoint else {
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
        settings.set_feedback_sending(true);
        set_feedback_status(&settings, "Sending feedback...", "info", "");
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
                    if sent {
                        settings.set_feedback_rating(0);
                        settings.set_feedback_message("".into());
                        settings.set_feedback_email("".into());
                        set_feedback_status(
                            &settings,
                            "Thank you. Your feedback was sent.",
                            "success",
                            "",
                        );
                    } else {
                        set_feedback_status(
                            &settings,
                            "Could not send feedback. Your message is still here.",
                            "error",
                            "",
                        );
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

pub(crate) fn set_search_results(settings: &SettingsWindow, query: &str) {
    let hits = search_entries(query)
        .into_iter()
        .map(|entry| SearchHit {
            id: entry.id.into(),
            title: entry.title.into(),
            page: entry.page.into(),
        })
        .collect::<Vec<_>>();
    settings.set_search_results(hits.as_slice().into());
}

fn set_feedback_status(settings: &SettingsWindow, text: &str, kind: &str, field: &str) {
    settings.set_feedback_status(text.into());
    settings.set_feedback_status_kind(kind.into());
    settings.set_feedback_error_field(field.into());
}

// Returns the category only when the feedback is valid and a service can receive it.
pub(crate) fn prepare_feedback(
    settings: &SettingsWindow,
    rating: i32,
    category: &str,
    message: &str,
    email: &str,
    service_available: bool,
) -> Option<&'static str> {
    match validate_feedback(rating, category, message, email) {
        Err((field, text)) => {
            set_feedback_status(settings, text, "error", field);
            None
        }
        Ok(_) if !service_available => {
            set_feedback_status(
                settings,
                "Your feedback looks complete, but no feedback service is connected in this build. Nothing was sent.",
                "info",
                "",
            );
            None
        }
        Ok(category) => Some(category),
    }
}

fn validate_feedback(
    rating: i32,
    category: &str,
    message: &str,
    email: &str,
) -> Result<&'static str, (&'static str, &'static str)> {
    if !(1..=5).contains(&rating) {
        return Err(("rating", "Choose a rating from 1 to 5."));
    }
    let category = match category {
        "bug" => "bug",
        "idea" => "idea",
        "design" => "design",
        "other" => "other",
        _ => return Err(("category", "Choose a category.")),
    };
    if message.trim().chars().count() > 2000 {
        return Err(("message", "Keep your message under 2,000 characters."));
    }
    let email = email.trim();
    if !email.is_empty() && !is_plausible_email(email) {
        return Err(("email", "Enter a valid email address, or leave it blank."));
    }
    Ok(category)
}

fn is_plausible_email(email: &str) -> bool {
    if email.len() > 254 || email.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains("..")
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
                            settings.global::<NavState>().set_keyboard(false);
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

#[derive(Debug, Eq, PartialEq)]
struct Placement {
    width: u32,
    height: u32,
    x: i32,
    y: i32,
}

// Sizes are logical; saved frames are already physical pixels.
fn compute_placement(
    origin: (i32, i32),
    bounds: (u32, u32),
    scale: f64,
    saved: Option<&WindowFrame>,
) -> Placement {
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let physical = |logical: f64| (logical * scale).round() as u32;
    let (width, height) = saved.map_or((physical(960.0), physical(680.0)), |frame| {
        (frame.width, frame.height)
    });
    let width = width.max(physical(760.0)).min(bounds.0.max(1));
    let height = height.max(physical(520.0)).min(bounds.1.max(1));
    let slack_x = bounds.0.saturating_sub(width) as i32;
    let slack_y = bounds.1.saturating_sub(height) as i32;
    let x = saved
        .map_or(origin.0 + slack_x / 2, |frame| frame.x)
        .clamp(origin.0, origin.0 + slack_x);
    let y = saved
        .map_or(origin.1 + slack_y / 2, |frame| frame.y)
        .clamp(origin.1, origin.1 + slack_y);
    Placement {
        width,
        height,
        x,
        y,
    }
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
        // winit offers no safe pointer position before the window is mapped.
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
        let placement = compute_placement(
            (origin.x, origin.y),
            (bounds.width, bounds.height),
            monitor.scale_factor(),
            saved,
        );
        settings
            .window()
            .set_size(slint::PhysicalSize::new(placement.width, placement.height));
        let wayland = cfg!(target_os = "linux")
            && std::env::var("XDG_SESSION_TYPE").is_ok_and(|session| session == "wayland");
        if !wayland {
            settings
                .window()
                .set_position(slint::PhysicalPosition::new(placement.x, placement.y));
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


fn position_capsule_top_center(capsule: &crate::CapsuleWindow) {
    capsule.window().with_winit_window(|window| {
        let monitor = window
            .current_monitor()
            .or_else(|| window.primary_monitor());
        if let Some(monitor) = monitor {
            let position = monitor.position();
            let size = monitor.size();
            let width = (200.0_f64 * monitor.scale_factor()).round() as u32;
            let x = position.x + (size.width.saturating_sub(width)) as i32 / 2;
            let y = position.y + (16.0_f64 * monitor.scale_factor()).round() as i32;
            window.set_outer_position(slint::winit_030::winit::dpi::PhysicalPosition::new(x, y));
        }
    });
}
#[cfg(test)]
mod tests {
    use super::{
        Placement, SettingsPage, ShortcutAction, activity_metrics, compute_placement,
        search_entries, shortcut_action, valid_page, validate_feedback,
    };
    use kadivox_storage::WindowFrame;

    fn first_page(query: &str) -> Option<&'static str> {
        search_entries(query).first().map(|entry| entry.page)
    }

    #[test]
    fn search_routes_common_words_to_the_right_page() {
        for (query, page) in [
            ("dark", "Appearance"),
            ("theme", "Appearance"),
            ("motion", "Appearance"),
            ("startup", "General"),
            ("agent", "Agents"),
            ("feedback", "Feedback"),
            ("activity", "Activity"),
            ("idle time", "Activity"),
            ("privacy", "PrivacySecurity"),
            ("  Version  ", "About"),
        ] {
            assert_eq!(first_page(query), Some(page), "{query}");
        }
        assert!(search_entries("").is_empty());
        assert!(search_entries("zzzz-nothing").is_empty());
    }

    #[test]
    fn every_search_entry_targets_a_known_page() {
        for query in ["a", "e", "i", "o"] {
            for entry in search_entries(query) {
                assert!(valid_page(entry.page).is_some(), "{}", entry.id);
            }
        }
    }

    #[test]
    fn feedback_validation_rejects_bad_input_and_accepts_good_input() {
        assert_eq!(validate_feedback(0, "bug", "", "").unwrap_err().0, "rating");
        assert_eq!(validate_feedback(6, "bug", "", "").unwrap_err().0, "rating");
        assert_eq!(
            validate_feedback(3, "nope", "", "").unwrap_err().0,
            "category"
        );
        assert_eq!(
            validate_feedback(3, "idea", &"x".repeat(2001), "")
                .unwrap_err()
                .0,
            "message"
        );
        for email in [
            "plain", "a@b", "@b.co", "a@@b.co", "a b@c.co", "a@.co", "a@b..co", "a@b.",
        ] {
            assert_eq!(
                validate_feedback(4, "bug", "", email).unwrap_err().0,
                "email",
                "{email}"
            );
        }
        assert_eq!(validate_feedback(5, "design", "Lovely", ""), Ok("design"));
        assert_eq!(
            validate_feedback(1, "other", "", " me@example.com "),
            Ok("other")
        );
    }

    #[test]
    fn activity_never_reports_invented_numbers() {
        let metrics = activity_metrics();
        assert!(metrics.len() >= 9);
        assert!(metrics.iter().all(|metric| !metric.available));
        assert!(metrics.iter().all(|metric| metric.value.is_empty()));
    }

    fn frame(x: i32, y: i32, width: u32, height: u32) -> WindowFrame {
        WindowFrame {
            x,
            y,
            width,
            height,
            monitor_id: String::new(),
        }
    }

    #[test]
    fn placement_centers_on_the_chosen_monitor() {
        let centered = |origin, bounds, scale| compute_placement(origin, bounds, scale, None);
        assert_eq!(
            centered((0, 0), (1366, 768), 1.0),
            Placement {
                width: 960,
                height: 680,
                x: 203,
                y: 44
            }
        );
        assert_eq!(
            centered((0, 0), (1920, 1080), 1.0),
            Placement {
                width: 960,
                height: 680,
                x: 480,
                y: 200
            }
        );
        assert_eq!(
            centered((-1920, 0), (1920, 1080), 1.0),
            Placement {
                width: 960,
                height: 680,
                x: -1440,
                y: 200
            }
        );
        assert_eq!(
            centered((0, 0), (3840, 2160), 2.0),
            Placement {
                width: 1920,
                height: 1360,
                x: 960,
                y: 400
            }
        );
        assert_eq!(
            centered((0, 0), (2560, 1440), 1.0),
            Placement {
                width: 960,
                height: 680,
                x: 800,
                y: 380
            }
        );
    }

    #[test]
    fn placement_keeps_settings_within_the_monitor_and_above_minimum() {
        let small = compute_placement((0, 0), (800, 600), 1.0, None);
        assert_eq!(
            (small.width, small.height, small.x, small.y),
            (800, 600, 0, 0)
        );

        let tiny_saved = frame(10, 10, 100, 100);
        let restored = compute_placement((0, 0), (1920, 1080), 1.0, Some(&tiny_saved));
        assert_eq!((restored.width, restored.height), (760, 520));

        let off_screen = frame(5000, -300, 960, 680);
        let recovered = compute_placement((0, 0), (1920, 1080), 1.0, Some(&off_screen));
        assert_eq!((recovered.x, recovered.y), (960, 0));
    }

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
