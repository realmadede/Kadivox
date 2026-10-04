use crate::MainWindow;
use slint::ComponentHandle;

pub(crate) fn run() -> Result<(), slint::PlatformError> {
    let window = MainWindow::new()?;
    let status = kadivox_core::FoundationStatus::running();
    window.set_status_text(format!("{} is running", status.product_name).into());
    window.run()?;
    super::shutdown::finish(window);
    Ok(())
}
