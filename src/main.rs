use std::time::Duration;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    #[cfg(feature = "embedded")]
    {
        eprintln!("Initializing Linux Framebuffer backend...");
        slint_backend_linuxfb::init().map_err(|e| format!("LinuxFB Init failed: {}", e))?;
    }

    let app = App::new()?;

    // Set the stop name
    app.set_stop_name("University District".into());

    // Create mock departure data with different line colors
    let departures = create_mock_departures();
    app.set_departures(departures);

    // Set initial time
    update_clock(&app);

    // Set up timer for live clock updates
    let app_weak = app.as_weak();
    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_secs(1),
        move || {
            if let Some(app) = app_weak.upgrade() {
                update_clock(&app);
            }
        },
    );

    app.run()
}

fn update_clock(app: &App) {
    let now = std::time::SystemTime::now();
    let duration = now
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();

    // Calculate hours, minutes, seconds from unix timestamp
    // This is a simple approach - for production you'd use chrono
    let total_secs = duration.as_secs();
    let hours = (total_secs / 3600) % 24;
    let minutes = (total_secs / 60) % 60;
    let seconds = total_secs % 60;

    // Adjust for Pacific Time (UTC-8, simplified - doesn't handle DST)
    let hours_adjusted = (hours + 24 - 8) % 24;

    let time_str = format!("{:02}:{:02}:{:02}", hours_adjusted, minutes, seconds);
    app.set_current_time(time_str.into());
}

fn create_mock_departures() -> slint::ModelRc<DepartureData> {
    // Define line colors
    let green = slint::Color::from_rgb_u8(76, 175, 80); // Line 1 - Green
    let blue = slint::Color::from_rgb_u8(33, 150, 243); // Line 2 - Blue
    let orange = slint::Color::from_rgb_u8(255, 152, 0); // Line 3 - Orange

    // Limit to 6 departures for the small display
    let departures = vec![
        DepartureData {
            line_name: "1".into(),
            line_color: green,
            destination: "Lynnwood".into(),
            minutes: -1, // Now
        },
        DepartureData {
            line_name: "1".into(),
            line_color: green,
            destination: "Federal Way".into(),
            minutes: -1, // Now
        },
        DepartureData {
            line_name: "1".into(),
            line_color: green,
            destination: "Lynnwood".into(),
            minutes: 3,
        },
        DepartureData {
            line_name: "2".into(),
            line_color: blue,
            destination: "Capitol Hill".into(),
            minutes: 5,
        },
        DepartureData {
            line_name: "1".into(),
            line_color: green,
            destination: "Federal Way".into(),
            minutes: 10,
        },
        DepartureData {
            line_name: "3".into(),
            line_color: orange,
            destination: "Bellevue".into(),
            minutes: 11,
        },
    ];

    std::rc::Rc::new(slint::VecModel::from(departures)).into()
}
