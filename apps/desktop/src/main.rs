mod bootstrap;
mod lifecycle;
mod placement;
mod shutdown;

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    bootstrap::run()
}
