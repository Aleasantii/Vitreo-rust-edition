slint::include_modules!();
pub fn create_window() -> Result<MainWindow, slint::PlatformError> { MainWindow::new() }
