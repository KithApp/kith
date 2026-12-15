#[uniffi::export]
pub fn watch_for_crashes() {
    kith_core::watch_for_crashes();
}

#[uniffi::export]
pub fn set_crash_reports(allowed: bool) {
    kith_core::set_crash_reports(allowed);
}

#[uniffi::export]
pub fn set_system_details(system: String, model: String) {
    kith_core::set_system_details([
        ("os_version".to_owned(), system),
        ("model".to_owned(), model),
    ]);
}

#[uniffi::export]
pub fn report_crash(kind: String, message: String, frames: Vec<String>) {
    kith_core::report_crash(&kith_core::Crash {
        kind,
        message,
        frames,
    });
}
