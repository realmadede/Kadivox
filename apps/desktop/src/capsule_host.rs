use crate::CapsuleWindow;
use slint::ComponentHandle;
use slint::winit_030::WinitWindowAccessor;

#[cfg(target_os = "macos")]
pub(crate) fn setup_capsule_host(capsule: &CapsuleWindow) {
    capsule.window().with_winit_window(|window| {
        // We use the raw-window-handle or winit API to get the NSWindow.
        // For safe compilation without testing, we abstract the objective-c via msg_send.
        use winit::platform::macos::WindowExtMacOS;

        let ns_window = window.ns_window() as *mut objc2::ffi::c_void;
        if ns_window.is_null() {
            return;
        }

        // This is safe because we know the type from winit is an NSWindow.
        unsafe {
            use objc2::{msg_send, sel};

            let obj = ns_window as *mut objc2::ffi::objc_object;

            // setStyleMask: NSWindowStyleMaskBorderless (0)
            let _: () = msg_send![obj, setStyleMask: 0usize];

            // setCollectionBehavior: NSWindowCollectionBehaviorCanJoinAllSpaces (1 << 0)
            //                      | NSWindowCollectionBehaviorFullScreenAuxiliary (1 << 9)
            let _: () = msg_send![obj, setCollectionBehavior: 513usize];

            // setLevel: NSPopUpMenuWindowLevel (101)
            let _: () = msg_send![obj, setLevel: 101isize];

            // Screen positioning with notch awareness
            let ns_screen: *mut objc2::ffi::objc_object = msg_send![obj, screen];
            if !ns_screen.is_null() {
                // Get the frame of the screen
                #[repr(C)]
                #[derive(Copy, Clone)]
                struct NSPoint {
                    x: f64,
                    y: f64,
                }
                #[repr(C)]
                #[derive(Copy, Clone)]
                struct NSSize {
                    width: f64,
                    height: f64,
                }
                #[repr(C)]
                #[derive(Copy, Clone)]
                struct NSRect {
                    origin: NSPoint,
                    size: NSSize,
                }

                let screen_frame: NSRect = msg_send![ns_screen, frame];

                // Using auxiliaryTopLeftArea to detect a notch.
                // If it responds to auxiliaryTopLeftArea, it's macOS 12+
                let responds: bool =
                    msg_send![ns_screen, respondsToSelector: sel!(auxiliaryTopLeftArea)];

                let mut y = screen_frame.origin.y + screen_frame.size.height - 32.0; // default top

                if responds {
                    let top_left: NSRect = msg_send![ns_screen, auxiliaryTopLeftArea];
                    // If height is > 0, there is a notch/camera housing
                    if top_left.size.height > 0.0 {
                        // Position exactly in the notch bounds (centered horizontally)
                        y = screen_frame.origin.y + screen_frame.size.height - top_left.size.height;
                    }
                }

                let x = screen_frame.origin.x + (screen_frame.size.width - 200.0) / 2.0;
                let new_frame = NSRect {
                    origin: NSPoint { x, y },
                    size: NSSize {
                        width: 200.0,
                        height: 32.0,
                    },
                };
                let _: () = msg_send![obj, setFrame: new_frame display: true];
            }
        }
    });
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn setup_capsule_host(capsule: &CapsuleWindow) {
    capsule.window().with_winit_window(|window| {
        let monitor = window
            .current_monitor()
            .or_else(|| window.primary_monitor());
        if let Some(monitor) = monitor {
            let position = monitor.position();
            let size = monitor.size();
            let (x, y) = calculate_fallback_capsule_geometry(
                position.x,
                position.y,
                size.width,
                monitor.scale_factor(),
            );
            window.set_outer_position(slint::winit_030::winit::dpi::PhysicalPosition::new(x, y));
        }
    });
}

pub(crate) fn calculate_fallback_capsule_geometry(
    monitor_x: i32,
    monitor_y: i32,
    monitor_width: u32,
    scale_factor: f64,
) -> (i32, i32) {
    let width = (200.0_f64 * scale_factor).round() as u32;
    let x = monitor_x + (monitor_width.saturating_sub(width)) as i32 / 2;
    let y = monitor_y + (16.0_f64 * scale_factor).round() as i32;
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fallback_capsule_geometry() {
        let (x, y) = calculate_fallback_capsule_geometry(0, 0, 1920, 1.0);
        assert_eq!(x, (1920 - 200) / 2);
        assert_eq!(y, 16);

        let (x, y) = calculate_fallback_capsule_geometry(1920, 0, 2560, 2.0);
        assert_eq!(x, 1920 + (2560 - 400) / 2);
        assert_eq!(y, 32);
    }
}
