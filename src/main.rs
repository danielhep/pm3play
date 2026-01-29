slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    // Initialize the Linux Framebuffer backend
    // This will try to open /dev/fb0 and set up input from /dev/input/*
    #[cfg(target_os = "linux")]
    if std::env::var("DISPLAY").is_err() {
        // Only use linuxfb if we are likely on the device (no X11/Wayland)
        // or strictly requested.
        // For the PM3, we definitely want this.
        eprintln!("Initializing Linux Framebuffer backend...");
        slint_backend_linuxfb::init().map_err(|e| format!("LinuxFB Init failed: {}", e))?;
    }

    let app = App::new()?;

    app.run()
}
