#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
#[path = "../desktop.rs"]
mod desktop;
#[cfg(windows)]
fn main() {
    if let Err(e) = desktop::start() {
        rfd::MessageDialog::new()
            .set_title(ramzes::TITLE)
            .set_description(format!("{e}\nCheck Microsoft Edge WebView2 Runtime."))
            .set_level(rfd::MessageLevel::Error)
            .show();
    }
}
#[cfg(not(windows))]
fn main() {
    eprintln!("The desktop app requires Windows x64. Use ramzes-cli for Linux tests.");
    std::process::exit(2);
}
