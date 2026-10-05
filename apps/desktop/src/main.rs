mod bootstrap;
mod capsule_host;
#[cfg(test)]
mod headless_tests;
mod lifecycle;
mod platform;
mod startup;

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .select()?;
    bootstrap::run()
}
