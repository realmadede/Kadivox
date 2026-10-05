//! Drives the real Settings UI on a software renderer, without a display server.

use crate::SettingsWindow;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Key, Platform, PointerEventButton, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, Model, PhysicalSize, Rgb8Pixel, SharedString};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const PAGES: [&str; 11] = [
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
];

struct HeadlessPlatform {
    window: Rc<MinimalSoftwareWindow>,
}

impl Platform for HeadlessPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.window.clone())
    }
}

struct Harness {
    window: Rc<MinimalSoftwareWindow>,
    ui: SettingsWindow,
}

impl Harness {
    fn new(width: u32, height: u32) -> Self {
        let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        slint::platform::set_platform(Box::new(HeadlessPlatform {
            window: window.clone(),
        }))
        .expect("headless platform");
        window.set_size(PhysicalSize::new(width, height));
        let ui = SettingsWindow::new().expect("settings window");
        crate::lifecycle::apply_preferences(&ui, &kadivox_storage::Preferences::default());
        ui.set_system_appearance("light".into());
        ui.show().expect("show settings");
        let harness = Self { window, ui };
        harness.settle();
        harness
    }

    fn settle(&self) {
        for _ in 0..3 {
            std::thread::sleep(std::time::Duration::from_millis(15));
            slint::platform::update_timers_and_animations();
        }
    }

    fn resize(&self, width: u32, height: u32) {
        self.window.set_size(PhysicalSize::new(width, height));
        self.settle();
    }

    fn click(&self, x: f32, y: f32) {
        let position = LogicalPosition::new(x, y);
        let window = self.ui.window();
        window.dispatch_event(WindowEvent::PointerMoved { position });
        window.dispatch_event(WindowEvent::PointerPressed {
            position,
            button: PointerEventButton::Left,
        });
        window.dispatch_event(WindowEvent::PointerReleased {
            position,
            button: PointerEventButton::Left,
        });
        self.settle();
    }

    fn press(&self, key: Key) {
        let window = self.ui.window();
        window.dispatch_event(WindowEvent::KeyPressed { text: key.into() });
        window.dispatch_event(WindowEvent::KeyReleased { text: key.into() });
        self.settle();
    }

    fn type_text(&self, text: &str) {
        let window = self.ui.window();
        for character in text.chars() {
            let text = SharedString::from(character.to_string());
            window.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
            window.dispatch_event(WindowEvent::KeyReleased { text });
        }
        self.settle();
    }

    fn render(&self, path: &std::path::Path) {
        let size = self.window.size();
        let (width, height) = (size.width as usize, size.height as usize);
        let mut pixels = vec![Rgb8Pixel::default(); width * height];
        self.window.draw_if_needed(|renderer| {
            renderer.render(&mut pixels, width);
        });
        let mut data = format!("P6\n{width} {height}\n255\n").into_bytes();
        for pixel in &pixels {
            data.extend_from_slice(&[pixel.r, pixel.g, pixel.b]);
        }
        std::fs::write(path, data).expect("write render");
    }
}

// Slint allows one platform per process, so everything shares one test.
#[test]
fn navigation_search_and_keyboard_work_on_the_real_ui() {
    let harness = Harness::new(960, 680);
    let ui = &harness.ui;

    let navigations = Rc::new(Cell::new(0));
    let counter = Rc::clone(&navigations);
    ui.on_navigate(move |_| counter.set(counter.get() + 1));

    // Forward then backward traversal visits every page exactly once and wraps.
    assert_eq!(ui.get_selected_page(), "General");
    for expected in PAGES.iter().skip(1).chain(std::iter::once(&PAGES[0])) {
        ui.invoke_navigate_by_key("next".into());
        assert_eq!(ui.get_selected_page(), *expected);
    }
    for expected in PAGES.iter().rev() {
        ui.invoke_navigate_by_key("previous".into());
        assert_eq!(ui.get_selected_page(), *expected);
    }
    assert_eq!(navigations.get(), PAGES.len() as i32 * 2);

    // A real click on the first sidebar row, then real arrow keys, move one selection.
    ui.set_selected_page("About".into());
    harness.settle();
    harness.click(100.0, 106.0);
    assert_eq!(ui.get_selected_page(), "General");
    harness.press(Key::DownArrow);
    assert_eq!(ui.get_selected_page(), "Appearance");
    harness.press(Key::DownArrow);
    assert_eq!(ui.get_selected_page(), "Presence");
    harness.press(Key::UpArrow);
    assert_eq!(ui.get_selected_page(), "Appearance");
    harness.press(Key::UpArrow);
    harness.press(Key::UpArrow);
    assert_eq!(ui.get_selected_page(), "About");

    check_about_opens_feedback(&harness);
    check_feedback_validation(&harness);
    check_search(&harness);
    check_saved_preferences_are_applied(&harness);

    if let Some(directory) = std::env::var_os("KADIVOX_RENDER_DIR") {
        render_review(&harness, std::path::Path::new(&directory));
    }
}

fn check_about_opens_feedback(harness: &Harness) {
    let ui = &harness.ui;
    ui.set_selected_page("About".into());
    harness.settle();
    harness.click(860.0, 481.0);
    assert_eq!(ui.get_selected_page(), "Feedback");
}

fn check_feedback_validation(harness: &Harness) {
    let ui = &harness.ui;
    let weak = ui.as_weak();
    let submissions = Rc::new(Cell::new(0));
    let counter = Rc::clone(&submissions);
    ui.on_send_feedback(move |rating, category, message, email| {
        counter.set(counter.get() + 1);
        let ui = weak.upgrade().expect("window");
        let accepted = crate::lifecycle::prepare_feedback(
            &ui,
            rating,
            category.as_str(),
            message.as_str(),
            email.as_str(),
            false,
        );
        assert!(accepted.is_none(), "no service is available in tests");
    });
    let send = (848.0, 567.0);

    // Nothing selected yet: a rating is required.
    harness.click(send.0, send.1);
    assert_eq!(ui.get_feedback_error_field(), "rating");
    assert_eq!(ui.get_feedback_status_kind(), "error");

    // Choosing a rating clears the error and records the choice.
    harness.click(379.0, 245.0);
    assert_eq!(ui.get_feedback_rating(), 3);
    assert_eq!(ui.get_feedback_status(), "");

    // A malformed email is rejected and highlighted.
    harness.click(588.0, 505.0);
    harness.type_text("nope");
    assert_eq!(ui.get_feedback_email(), "nope");
    harness.click(send.0, send.1);
    assert_eq!(ui.get_feedback_error_field(), "email");

    // Fixing it reaches the honest not-sent state, never a success state.
    ui.set_feedback_email("".into());
    harness.click(588.0, 406.0);
    harness.type_text("Hi");
    assert_eq!(ui.get_feedback_message(), "Hi");
    harness.click(send.0, send.1);
    assert_eq!(ui.get_feedback_status_kind(), "info");
    assert!(ui.get_feedback_status().contains("Nothing was sent"));
    assert_eq!(ui.get_feedback_error_field(), "");
    assert_eq!(ui.get_feedback_rating(), 3);
    assert_eq!(submissions.get(), 3);
}

fn check_saved_preferences_are_applied(harness: &Harness) {
    let ui = &harness.ui;
    let saved = kadivox_storage::Preferences {
        theme: "dark".into(),
        reduce_motion: true,
        desktop_presence: "minimal".into(),
        selected_page: "Activity".into(),
        ..kadivox_storage::Preferences::default()
    };
    crate::lifecycle::apply_preferences(ui, &saved);
    harness.settle();
    assert_eq!(ui.get_theme_mode(), "dark");
    assert!(ui.get_reduce_motion());
    assert_eq!(ui.get_presence_mode(), "minimal");
    assert_eq!(ui.get_selected_page(), "Activity");
    ui.set_theme_mode("system".into());
    ui.set_reduce_motion(false);
    ui.set_selected_page("General".into());
    harness.settle();
}

fn check_search(harness: &Harness) {
    let ui = &harness.ui;
    let weak = ui.as_weak();
    ui.on_search_changed(move |query| {
        crate::lifecycle::set_search_results(&weak.upgrade().expect("window"), query.as_str());
    });
    let chosen = Rc::new(RefCell::new(String::new()));
    let recorded = Rc::clone(&chosen);
    ui.on_select_search_result(move |id| *recorded.borrow_mut() = id.to_string());

    harness.click(700.0, 29.0);
    harness.type_text("dark");
    assert_eq!(ui.get_search_results().row_count(), 1);
    harness.click(500.0, 183.0);
    assert_eq!(chosen.borrow().as_str(), "theme");

    // Enter opens the first match, Escape clears the query.
    ui.set_search_query("".into());
    harness.click(700.0, 29.0);
    harness.type_text("agent");
    harness.press(Key::Return);
    assert_eq!(chosen.borrow().as_str(), "Agents");
    harness.press(Key::Escape);
    assert_eq!(ui.get_search_query(), "");
    ui.set_selected_page("General".into());
    harness.settle();
}

fn render_review(harness: &Harness, directory: &std::path::Path) {
    std::fs::create_dir_all(directory).expect("render directory");
    let ui = &harness.ui;
    ui.set_reduce_motion(true);
    let only_default = std::env::var_os("KADIVOX_RENDER_QUICK").is_some();
    let sizes: &[(u32, u32)] = if only_default {
        &[(960, 680)]
    } else {
        &[
            (960, 680),
            (760, 520),
            (1366, 768),
            (1920, 1080),
            (2560, 1440),
        ]
    };
    for (theme, name) in [("light", "light"), ("dark", "dark")] {
        ui.set_theme_mode(theme.into());
        for &(width, height) in sizes {
            harness.resize(width, height);
            for page in PAGES {
                ui.set_selected_page(page.into());
                harness.settle();
                harness.render(&directory.join(format!("{name}-{width}x{height}-{page}.ppm")));
            }
        }
    }
}
