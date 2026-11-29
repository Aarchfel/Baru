mod clock;
mod overview;
mod window;

slint::include_modules!();

pub fn run() -> Result<(), slint::PlatformError> {
    let main_window = MainWindow::new()?;

    // Set xdg app id
    slint::set_xdg_app_id("com.github.Aarchfel.Baru")?;

    window::bind(&main_window);
    overview::bind(&main_window);

    let _clock = clock::start(&main_window);

    main_window.run()
}
