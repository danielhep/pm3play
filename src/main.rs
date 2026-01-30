use std::rc::Rc;
use std::time::Duration;

mod config;
mod graphql;
mod otp_client;

use config::Config;
use graphql::Stoptime;
use otp_client::OtpClient;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    #[cfg(feature = "embedded")]
    {
        eprintln!("Initializing Linux Framebuffer backend...");
        slint_backend_linuxfb::init().map_err(|e| format!("LinuxFB Init failed: {}", e))?;
    }

    // Load configuration
    let config = match Config::load() {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("Failed to load configuration: {}", e);
            eprintln!("Please create a config.toml file with the required settings.");
            eprintln!("See config.toml.example for reference.");
            std::process::exit(1);
        }
    };

    let app = App::new()?;

    // Set initial loading state
    app.set_stop_name("Loading...".into());
    app.set_is_loading(true);

    // Create the OTP client
    let client = Rc::new(OtpClient::new(config.api_url.clone()));

    // Store config values we need for the timers
    let stop_id = config.stop_id.clone();
    let num_departures = config.num_departures;
    let refresh_interval = config.refresh_interval;
    let timezone_offset = config.timezone_offset;

    // Initial data fetch
    {
        let app_clone = app.as_weak();
        let client_clone = client.clone();
        let stop_id_clone = stop_id.clone();

        // Perform initial fetch
        refresh_departures(
            &app_clone.upgrade().unwrap(),
            &client_clone,
            &stop_id_clone,
            num_departures,
            timezone_offset,
        );
    }

    // Set up clock timer (every 1 second)
    let app_weak = app.as_weak();
    let clock_timer = slint::Timer::default();
    let tz_offset = timezone_offset;
    clock_timer.start(
        slint::TimerMode::Repeated,
        Duration::from_secs(1),
        move || {
            if let Some(app) = app_weak.upgrade() {
                update_clock(&app, tz_offset);
            }
        },
    );

    // Set up data refresh timer
    let app_weak = app.as_weak();
    let refresh_timer = slint::Timer::default();
    let client_for_timer = client.clone();
    let stop_id_for_timer = stop_id.clone();
    refresh_timer.start(
        slint::TimerMode::Repeated,
        Duration::from_secs(refresh_interval),
        move || {
            if let Some(app) = app_weak.upgrade() {
                refresh_departures(
                    &app,
                    &client_for_timer,
                    &stop_id_for_timer,
                    num_departures,
                    timezone_offset,
                );
            }
        },
    );

    // Set initial clock
    update_clock(&app, timezone_offset);

    app.run()
}

/// Update the clock display
fn update_clock(app: &App, timezone_offset: i32) {
    let now = std::time::SystemTime::now();
    let duration = now
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();

    let total_secs = duration.as_secs() as i64;

    // Apply timezone offset (in hours)
    let adjusted_secs = total_secs + (timezone_offset as i64 * 3600);

    let hours = ((adjusted_secs / 3600) % 24 + 24) % 24; // Handle negative values
    let minutes = (adjusted_secs / 60) % 60;
    let seconds = adjusted_secs % 60;

    let time_str = format!("{:02}:{:02}:{:02}", hours, minutes.abs(), seconds.abs());
    app.set_current_time(time_str.into());
}

/// Refresh departure data from the OTP API
fn refresh_departures(
    app: &App,
    client: &OtpClient,
    stop_id: &str,
    num_departures: i32,
    timezone_offset: i32,
) {
    app.set_is_loading(true);

    match client.fetch_departures(stop_id, num_departures) {
        Ok(data) => {
            // Clear any previous error
            app.set_error_message("".into());

            if let Some(stop) = data.stop {
                // Update stop name
                app.set_stop_name(stop.name.into());

                // Convert stoptimes to DepartureData
                if let Some(stoptimes) = stop.stoptimes_without_patterns {
                    let departures = convert_stoptimes(&stoptimes, timezone_offset);
                    app.set_departures(departures);
                } else {
                    app.set_departures(slint::ModelRc::default());
                }
            } else {
                app.set_error_message(format!("Stop '{}' not found", stop_id).into());
            }
        }
        Err(e) => {
            eprintln!("Failed to fetch departures: {}", e);
            app.set_error_message(format!("Failed to load: {}", e).into());
        }
    }

    app.set_is_loading(false);
}

/// Convert OTP stoptimes to Slint DepartureData
fn convert_stoptimes(
    stoptimes: &[Option<Stoptime>],
    timezone_offset: i32,
) -> slint::ModelRc<DepartureData> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;

    let departures: Vec<DepartureData> = stoptimes
        .iter()
        .filter_map(|st_opt| {
            let st = st_opt.as_ref()?;

            // Get the service day timestamp
            let service_day = st.service_day.as_ref()?.0;

            // Get departure time (prefer realtime, fall back to scheduled)
            let departure_offset = st.realtime_departure.or(st.scheduled_departure)? as i64;

            // Calculate absolute departure time (service_day is already in local time)
            let departure_time = service_day + departure_offset;

            // Calculate minutes until departure
            // Note: service_day from OTP is in local time, so we need to adjust 'now' to local time
            let local_now = now + (timezone_offset as i64 * 3600);
            let seconds_until = departure_time - local_now;
            let minutes_until = (seconds_until / 60) as i32;

            // Get route info
            let route = st.trip.as_ref()?.route.as_ref()?;
            let line_name = route.short_name.clone().unwrap_or_default();
            let color = parse_hex_color(route.color.as_deref().unwrap_or("888888"));

            // Get headsign
            let destination = st.headsign.clone().unwrap_or_default();

            Some(DepartureData {
                line_name: line_name.into(),
                line_color: color,
                destination: destination.into(),
                minutes: if minutes_until <= 0 {
                    -1
                } else {
                    minutes_until
                },
            })
        })
        .collect();

    Rc::new(slint::VecModel::from(departures)).into()
}

/// Parse a hex color string (without #) to a Slint Color
fn parse_hex_color(hex: &str) -> slint::Color {
    // Remove leading # if present
    let hex = hex.trim_start_matches('#');

    // Parse RGB values
    let r = u8::from_str_radix(&hex.get(0..2).unwrap_or("88"), 16).unwrap_or(136);
    let g = u8::from_str_radix(&hex.get(2..4).unwrap_or("88"), 16).unwrap_or(136);
    let b = u8::from_str_radix(&hex.get(4..6).unwrap_or("88"), 16).unwrap_or(136);

    slint::Color::from_rgb_u8(r, g, b)
}
