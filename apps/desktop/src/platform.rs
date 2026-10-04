use std::sync::Arc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SystemAppearance {
    Unknown,
    Light,
    Dark,
}

impl SystemAppearance {
    pub(crate) fn is_dark(self) -> bool {
        self == Self::Dark
    }

    pub(crate) fn is_dark_with_native_fallback(
        self,
        native_theme: Option<slint::winit_030::winit::window::Theme>,
    ) -> bool {
        match self {
            Self::Unknown => from_native_theme(native_theme).is_dark(),
            Self::Light => false,
            Self::Dark => true,
        }
    }
}

pub(crate) fn current_appearance(
    native_theme: Option<slint::winit_030::winit::window::Theme>,
) -> SystemAppearance {
    #[cfg(target_os = "linux")]
    {
        linux::read_appearance()
            .filter(|appearance| *appearance != SystemAppearance::Unknown)
            .unwrap_or_else(|| from_native_theme(native_theme))
    }
    #[cfg(not(target_os = "linux"))]
    {
        from_native_theme(native_theme)
    }
}

fn from_native_theme(theme: Option<slint::winit_030::winit::window::Theme>) -> SystemAppearance {
    match theme {
        Some(slint::winit_030::winit::window::Theme::Light) => SystemAppearance::Light,
        Some(slint::winit_030::winit::window::Theme::Dark) => SystemAppearance::Dark,
        None => SystemAppearance::Unknown,
    }
}

pub(crate) fn watch_appearance(callback: impl Fn(SystemAppearance) + Send + Sync + 'static) {
    #[cfg(target_os = "linux")]
    linux::watch_appearance(Arc::new(callback));

    #[cfg(not(target_os = "linux"))]
    let _ = callback;
}

#[cfg(target_os = "linux")]
mod linux {
    use super::{Arc, SystemAppearance};
    use std::thread;
    use zbus::blocking::{Connection, Proxy};
    use zbus::zvariant::OwnedValue;

    const PORTAL_NAME: &str = "org.freedesktop.portal.Desktop";
    const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
    const PORTAL_INTERFACE: &str = "org.freedesktop.portal.Settings";
    const APPEARANCE_NAMESPACE: &str = "org.freedesktop.appearance";

    fn is_supported_desktop() -> bool {
        let gnome = std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|desktop| {
            desktop
                .split(':')
                .any(|name| name.eq_ignore_ascii_case("gnome"))
        });
        let wayland = std::env::var("XDG_SESSION_TYPE")
            .is_ok_and(|session| session.eq_ignore_ascii_case("wayland"));
        gnome && wayland
    }

    fn portal_proxy(connection: &Connection) -> zbus::Result<Proxy<'_>> {
        Proxy::new(connection, PORTAL_NAME, PORTAL_PATH, PORTAL_INTERFACE)
    }

    fn read_color_scheme(proxy: &Proxy<'_>) -> zbus::Result<SystemAppearance> {
        let (value,): (OwnedValue,) =
            proxy.call("Read", &(APPEARANCE_NAMESPACE, "color-scheme"))?;
        let scheme = u32::try_from(value).map_err(|_| {
            zbus::Error::Failure("portal returned a non-integer color-scheme".into())
        })?;
        Ok(appearance_from_portal_scheme(scheme))
    }

    fn appearance_from_portal_scheme(scheme: u32) -> SystemAppearance {
        match scheme {
            1 => SystemAppearance::Dark,
            2 => SystemAppearance::Light,
            _ => SystemAppearance::Unknown,
        }
    }

    pub(super) fn read_appearance() -> Option<SystemAppearance> {
        if !is_supported_desktop() {
            return None;
        }
        let connection = Connection::session().ok()?;
        let proxy = portal_proxy(&connection).ok()?;
        read_color_scheme(&proxy).ok()
    }

    pub(super) fn watch_appearance(
        callback: Arc<impl Fn(SystemAppearance) + Send + Sync + 'static>,
    ) {
        if !is_supported_desktop() {
            return;
        }
        thread::spawn(move || {
            loop {
                if let Ok(connection) = Connection::session() {
                    if let Ok(proxy) = portal_proxy(&connection) {
                        if let Ok(signals) = proxy.receive_signal("SettingChanged") {
                            for message in signals {
                                let Ok((namespace, key, value)) =
                                    message.body().deserialize::<(String, String, OwnedValue)>()
                                else {
                                    continue;
                                };
                                if namespace == APPEARANCE_NAMESPACE && key == "color-scheme" {
                                    if let Ok(scheme) = u32::try_from(value) {
                                        callback(appearance_from_portal_scheme(scheme));
                                    }
                                }
                            }
                        }
                    }
                }
                thread::sleep(std::time::Duration::from_secs(2));
            }
        });
    }

    #[cfg(test)]
    mod tests {
        use super::{SystemAppearance, appearance_from_portal_scheme};

        #[test]
        fn portal_color_scheme_maps_standard_values() {
            assert_eq!(appearance_from_portal_scheme(0), SystemAppearance::Unknown);
            assert_eq!(appearance_from_portal_scheme(1), SystemAppearance::Dark);
            assert_eq!(appearance_from_portal_scheme(2), SystemAppearance::Light);
        }
    }
}
