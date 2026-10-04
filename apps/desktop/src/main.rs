mod bootstrap;
mod lifecycle;
mod shutdown;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    bootstrap::run()
}
