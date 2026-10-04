use crate::{MainWindow, SettingsWindow};
use slint::{CloseRequestResponse, ComponentHandle, Weak};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
struct PrototypeState {
    app_state: String,
    capsule_state: String,
    presence_mode: String,
    theme_mode: String,
    system_dark: bool,
    reduce_motion: bool,
    settings_open: bool,
    expanded: bool,
    explicitly_open: bool,
    dismissed_for_session: bool,
    capsule_visible_before_settings: bool,
}

impl Default for PrototypeState {
    fn default() -> Self {
        Self {
            app_state: "ready".into(),
            capsule_state: "idle".into(),
            presence_mode: "automatic".into(),
            theme_mode: "system".into(),
            system_dark: false,
            reduce_motion: false,
            settings_open: true,
            expanded: false,
            explicitly_open: false,
            dismissed_for_session: false,
            capsule_visible_before_settings: false,
        }
    }
}

pub(crate) fn run() -> Result<(), Box<dyn std::error::Error>> {
    let capsule = MainWindow::new()?;
    let settings = SettingsWindow::new()?;
    let state = Rc::new(RefCell::new(PrototypeState {
        system_dark: settings.get_system_dark(),
        ..PrototypeState::default()
    }));
    let capsule_weak = capsule.as_weak();
    let settings_weak = settings.as_weak();

    sync_properties(&capsule, &settings, &state.borrow());
    install_event_handlers(&capsule, &settings, &capsule_weak, &settings_weak, &state);

    settings.window().show()?;
    request_capsule_position(&capsule);
    slint::run_event_loop_until_quit()?;
    super::shutdown::finish(capsule);
    Ok(())
}

fn install_event_handlers(
    capsule: &MainWindow,
    settings: &SettingsWindow,
    capsule_weak: &Weak<MainWindow>,
    settings_weak: &Weak<SettingsWindow>,
    state: &Rc<RefCell<PrototypeState>>,
) {
    let capsule_weak_for_settings = capsule_weak.clone();
    let settings_weak_for_settings = settings_weak.clone();
    let state_for_settings = Rc::clone(state);
    capsule.on_open_settings(move || {
        let mut state = state_for_settings.borrow_mut();
        state.capsule_visible_before_settings = capsule_weak_for_settings
            .upgrade()
            .is_some_and(|capsule| capsule.window().is_visible());
        state.settings_open = true;
        state.expanded = false;
        drop(state);
        if let Some(settings) = settings_weak_for_settings.upgrade() {
            if !settings.window().is_visible() {
                let _ = settings.window().show();
            }
        }
        refresh(
            &capsule_weak_for_settings,
            &settings_weak_for_settings,
            &state_for_settings,
        );
    });

    let capsule_weak_for_toggle = capsule_weak.clone();
    let settings_weak_for_toggle = settings_weak.clone();
    let state_for_toggle = Rc::clone(state);
    capsule.on_toggle_expanded(move || {
        let mut state = state_for_toggle.borrow_mut();
        state.expanded = !state.expanded;
        drop(state);
        refresh(
            &capsule_weak_for_toggle,
            &settings_weak_for_toggle,
            &state_for_toggle,
        );
    });

    let capsule_weak_for_dismiss = capsule_weak.clone();
    let settings_weak_for_dismiss = settings_weak.clone();
    let state_for_dismiss = Rc::clone(state);
    capsule.on_dismiss(move || {
        let mut state = state_for_dismiss.borrow_mut();
        state.explicitly_open = false;
        state.dismissed_for_session = true;
        state.expanded = false;
        drop(state);
        refresh(
            &capsule_weak_for_dismiss,
            &settings_weak_for_dismiss,
            &state_for_dismiss,
        );
    });

    let capsule_weak_for_state = capsule_weak.clone();
    let settings_weak_for_state = settings_weak.clone();
    let state_for_state = Rc::clone(state);
    settings.on_set_state(move |next_state| {
        if !matches!(next_state.as_str(), "off" | "ready" | "active" | "paused") {
            return;
        }
        let mut state = state_for_state.borrow_mut();
        if next_state == "active" {
            state.dismissed_for_session = false;
        }
        state.app_state = next_state.to_string();
        state.capsule_state = match next_state.as_str() {
            "active" if state.capsule_state == "idle" || state.capsule_state == "paused" => {
                "working".into()
            }
            "paused" => "paused".into(),
            "off" | "ready" => "idle".into(),
            _ => state.capsule_state.clone(),
        };
        drop(state);
        refresh(
            &capsule_weak_for_state,
            &settings_weak_for_state,
            &state_for_state,
        );
    });

    let capsule_weak_for_capsule_state = capsule_weak.clone();
    let settings_weak_for_capsule_state = settings_weak.clone();
    let state_for_capsule_state = Rc::clone(state);
    settings.on_set_capsule_state(move |next_state| {
        if !matches!(
            next_state.as_str(),
            "idle" | "working" | "waiting" | "success" | "error" | "paused" | "wellness"
        ) {
            return;
        }
        state_for_capsule_state.borrow_mut().capsule_state = next_state.to_string();
        state_for_capsule_state.borrow_mut().dismissed_for_session = false;
        refresh(
            &capsule_weak_for_capsule_state,
            &settings_weak_for_capsule_state,
            &state_for_capsule_state,
        );
    });

    let capsule_weak_for_presence = capsule_weak.clone();
    let settings_weak_for_presence = settings_weak.clone();
    let state_for_presence = Rc::clone(state);
    settings.on_set_presence(move |mode| {
        if matches!(mode.as_str(), "automatic" | "minimal" | "hidden") {
            state_for_presence.borrow_mut().presence_mode = mode.to_string();
            refresh(
                &capsule_weak_for_presence,
                &settings_weak_for_presence,
                &state_for_presence,
            );
        }
    });

    let capsule_weak_for_theme = capsule_weak.clone();
    let settings_weak_for_theme = settings_weak.clone();
    let state_for_theme = Rc::clone(state);
    settings.on_set_theme(move |mode| {
        if matches!(mode.as_str(), "system" | "light" | "dark") {
            state_for_theme.borrow_mut().theme_mode = mode.to_string();
            refresh(
                &capsule_weak_for_theme,
                &settings_weak_for_theme,
                &state_for_theme,
            );
        }
    });

    let capsule_weak_for_motion = capsule_weak.clone();
    let settings_weak_for_motion = settings_weak.clone();
    let state_for_motion = Rc::clone(state);
    settings.on_set_reduce_motion(move |reduce| {
        state_for_motion.borrow_mut().reduce_motion = reduce;
        refresh(
            &capsule_weak_for_motion,
            &settings_weak_for_motion,
            &state_for_motion,
        );
    });

    let capsule_weak_for_open = capsule_weak.clone();
    let settings_weak_for_open = settings_weak.clone();
    let state_for_open = Rc::clone(state);
    settings.on_set_capsule_open(move |open| {
        state_for_open.borrow_mut().explicitly_open = open;
        refresh(
            &capsule_weak_for_open,
            &settings_weak_for_open,
            &state_for_open,
        );
    });

    let capsule_weak_for_close = capsule_weak.clone();
    let settings_weak_for_close = settings_weak.clone();
    let state_for_close = Rc::clone(state);
    settings.on_close_settings(move || {
        close_settings(
            &settings_weak_for_close,
            &capsule_weak_for_close,
            &state_for_close,
        );
    });

    let capsule_weak_for_window_close = capsule_weak.clone();
    let settings_weak_for_window_close = settings_weak.clone();
    let state_for_window_close = Rc::clone(state);
    settings.window().on_close_requested(move || {
        {
            let mut state = state_for_window_close.borrow_mut();
            state.settings_open = false;
            state.capsule_visible_before_settings = false;
        }
        refresh(
            &capsule_weak_for_window_close,
            &settings_weak_for_window_close,
            &state_for_window_close,
        );
        CloseRequestResponse::HideWindow
    });

    let capsule_weak_for_capsule_close = capsule_weak.clone();
    let settings_weak_for_capsule_close = settings_weak.clone();
    let state_for_capsule_close = Rc::clone(state);
    capsule.window().on_close_requested(move || {
        let mut state = state_for_capsule_close.borrow_mut();
        state.explicitly_open = false;
        state.dismissed_for_session = true;
        state.expanded = false;
        drop(state);
        refresh(
            &capsule_weak_for_capsule_close,
            &settings_weak_for_capsule_close,
            &state_for_capsule_close,
        );
        CloseRequestResponse::HideWindow
    });
}

fn close_settings(
    settings_weak: &Weak<SettingsWindow>,
    capsule_weak: &Weak<MainWindow>,
    state: &Rc<RefCell<PrototypeState>>,
) {
    {
        let mut state = state.borrow_mut();
        state.settings_open = false;
        state.capsule_visible_before_settings = false;
    }
    if let Some(settings) = settings_weak.upgrade() {
        if settings.window().is_visible() {
            let _ = settings.window().hide();
        }
    }
    refresh(capsule_weak, settings_weak, state);
}

fn refresh(
    capsule_weak: &Weak<MainWindow>,
    settings_weak: &Weak<SettingsWindow>,
    state: &Rc<RefCell<PrototypeState>>,
) {
    let (Some(capsule), Some(settings)) = (capsule_weak.upgrade(), settings_weak.upgrade()) else {
        return;
    };
    let state = state.borrow();
    sync_properties(&capsule, &settings, &state);

    let should_show = should_show_capsule(&state);

    if should_show && !capsule.window().is_visible() {
        if capsule.window().show().is_ok() {
            request_capsule_position(&capsule);
        }
    } else if !should_show && capsule.window().is_visible() {
        let _ = capsule.window().hide();
    }
}

fn should_show_capsule(state: &PrototypeState) -> bool {
    let policy_allows_presence = state.explicitly_open
        || match state.presence_mode.as_str() {
            "minimal" => matches!(state.app_state.as_str(), "active" | "paused"),
            "automatic" => {
                state.app_state == "active"
                    && state.capsule_state != "idle"
                    && !state.dismissed_for_session
            }
            _ => false,
        };

    policy_allows_presence
        && (!state.settings_open || state.capsule_visible_before_settings || state.explicitly_open)
}

fn sync_properties(capsule: &MainWindow, settings: &SettingsWindow, state: &PrototypeState) {
    let system_dark = state.system_dark;
    capsule.set_app_state(state.app_state.clone().into());
    capsule.set_capsule_state(state.capsule_state.clone().into());
    capsule.set_presence_mode(state.presence_mode.clone().into());
    capsule.set_theme_mode(state.theme_mode.clone().into());
    capsule.set_system_dark(system_dark);
    capsule.set_reduce_motion(state.reduce_motion);
    capsule.set_settings_open(state.settings_open);
    capsule.set_expanded(state.expanded);
    capsule.set_explicitly_open(state.explicitly_open);

    settings.set_app_state(state.app_state.clone().into());
    settings.set_capsule_state(state.capsule_state.clone().into());
    settings.set_presence_mode(state.presence_mode.clone().into());
    settings.set_theme_mode(state.theme_mode.clone().into());
    settings.set_system_dark(system_dark);
    settings.set_reduce_motion(state.reduce_motion);
    settings.set_capsule_explicitly_open(state.explicitly_open);
}

fn request_capsule_position(capsule: &MainWindow) {
    if let Some(work_area) = super::placement::primary_safe_work_area() {
        let scale = capsule.window().scale_factor().max(1.0);
        let logical_width = capsule.window().size().width as f32 / scale;
        capsule
            .window()
            .set_position(super::placement::capsule_position(work_area, logical_width));
    }
}

#[cfg(test)]
mod tests {
    use super::{PrototypeState, should_show_capsule};

    #[test]
    fn automatic_presence_is_active_and_useful_only() {
        let mut state = PrototypeState {
            settings_open: false,
            ..PrototypeState::default()
        };
        assert!(!should_show_capsule(&state));

        state.app_state = "active".into();
        state.capsule_state = "working".into();
        assert!(should_show_capsule(&state));

        state.capsule_state = "idle".into();
        assert!(!should_show_capsule(&state));

        state.app_state = "paused".into();
        state.capsule_state = "paused".into();
        assert!(!should_show_capsule(&state));
    }

    #[test]
    fn minimal_presence_stays_visible_only_for_active_or_paused_sessions() {
        let mut state = PrototypeState {
            settings_open: false,
            presence_mode: "minimal".into(),
            ..PrototypeState::default()
        };
        assert!(!should_show_capsule(&state));

        state.app_state = "active".into();
        assert!(should_show_capsule(&state));

        state.app_state = "paused".into();
        assert!(should_show_capsule(&state));
    }

    #[test]
    fn hidden_presence_requires_explicit_open_and_settings_quiets_it() {
        let mut state = PrototypeState {
            presence_mode: "hidden".into(),
            settings_open: false,
            ..PrototypeState::default()
        };
        assert!(!should_show_capsule(&state));

        state.explicitly_open = true;
        assert!(should_show_capsule(&state));

        state.settings_open = true;
        state.capsule_visible_before_settings = false;
        assert!(should_show_capsule(&state));

        state.explicitly_open = false;
        assert!(!should_show_capsule(&state));

        state.presence_mode = "minimal".into();
        state.app_state = "active".into();
        state.capsule_visible_before_settings = true;
        assert!(should_show_capsule(&state));
    }

    #[test]
    fn dismissing_automatic_presence_waits_for_the_next_useful_state() {
        let mut state = PrototypeState {
            settings_open: false,
            app_state: "active".into(),
            capsule_state: "working".into(),
            dismissed_for_session: true,
            ..PrototypeState::default()
        };
        assert!(!should_show_capsule(&state));

        state.dismissed_for_session = false;
        assert!(should_show_capsule(&state));
    }
}
