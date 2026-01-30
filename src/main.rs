slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    #[cfg(feature = "embedded")]
    {
        eprintln!("Initializing Linux Framebuffer backend...");
        slint_backend_linuxfb::init().map_err(|e| format!("LinuxFB Init failed: {}", e))?;
    }

    let app = App::new()?;
    app.run()
}
