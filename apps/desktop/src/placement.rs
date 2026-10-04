use slint::{LogicalPosition, PhysicalPosition};

pub(crate) fn primary_safe_work_area() -> Option<SafeWorkArea> {
    // Slint's cross-platform API does not expose work-area insets or display selection.
    // A platform provider must be added before issuing an absolute position request.
    None
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SafeWorkArea {
    pub origin_x: f32,
    pub origin_y: f32,
    pub width: f32,
    pub height: f32,
    pub scale_factor: f32,
}

pub(crate) fn capsule_position(area: SafeWorkArea, capsule_width: f32) -> PhysicalPosition {
    let offset = (area.height * 0.05).clamp(40.0, 72.0);
    let logical_position = LogicalPosition::new(
        area.origin_x + ((area.width - capsule_width) / 2.0).max(0.0),
        area.origin_y + offset,
    );
    logical_position.to_physical(area.scale_factor.max(1.0))
}

#[cfg(test)]
mod tests {
    use super::{SafeWorkArea, capsule_position};

    #[test]
    fn top_center_uses_clamped_five_percent_of_safe_work_area() {
        let position = capsule_position(
            SafeWorkArea {
                origin_x: 0.0,
                origin_y: 32.0,
                width: 1920.0,
                height: 1080.0,
                scale_factor: 1.0,
            },
            200.0,
        );

        assert_eq!(position.x, 860);
        assert_eq!(position.y, 86);
    }

    #[test]
    fn small_displays_use_minimum_offset_and_respect_scale_factor() {
        let position = capsule_position(
            SafeWorkArea {
                origin_x: 100.0,
                origin_y: 24.0,
                width: 800.0,
                height: 600.0,
                scale_factor: 2.0,
            },
            200.0,
        );

        assert_eq!(position.x, 800);
        assert_eq!(position.y, 128);
    }

    #[test]
    fn tall_displays_use_maximum_offset() {
        let position = capsule_position(
            SafeWorkArea {
                origin_x: 0.0,
                origin_y: 0.0,
                width: 2560.0,
                height: 1440.0,
                scale_factor: 1.0,
            },
            240.0,
        );

        assert_eq!(position.x, 1160);
        assert_eq!(position.y, 72);
    }
}
