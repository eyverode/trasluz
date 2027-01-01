#[cfg(target_os = "linux")]
mod app;
#[cfg(target_os = "linux")]
mod converter;
#[cfg(all(target_os = "linux", feature = "test-driver"))]
mod driver;

#[cfg(target_os = "linux")]
fn main() -> glib::ExitCode {
    converter::asked().unwrap_or_else(app::run)
}
#[cfg(not(target_os = "linux"))]
fn main() {}
