slint::include_modules!();

pub fn run() -> Result<(), slint::PlatformError> {
    let main_window = MainWindow::new()?;

    // Set xdg app id
    slint::set_xdg_app_id("com.github.Aarchfel.Baru")?;

    main_window.run()
}
