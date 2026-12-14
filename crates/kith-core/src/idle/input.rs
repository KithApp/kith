use std::{thread, time::Duration};

use tokio::sync::watch::Sender;

use super::AWAY_AFTER;

const RETURN_CHECK: Duration = Duration::from_secs(5);

pub fn run(away: &Sender<bool>) {
    while let Some(idle) = since_last_input() {
        let left = AWAY_AFTER.saturating_sub(idle);
        away.send_if_modified(|away| {
            let changed = *away != left.is_zero();
            *away = left.is_zero();
            changed
        });
        thread::sleep(left.max(RETURN_CHECK));
    }
    away.send_replace(false);
}

#[cfg(target_os = "windows")]
fn since_last_input() -> Option<Duration> {
    let last = winsafe::GetLastInputInfo().ok()?.dwTime;
    let now = winsafe::GetTickCount64() as u32;
    Some(Duration::from_millis(now.wrapping_sub(last).into()))
}

#[cfg(target_os = "macos")]
fn since_last_input() -> Option<Duration> {
    use objc2_core_graphics::{CGEventSource, CGEventSourceStateID, CGEventType};

    const ANY_INPUT: CGEventType = CGEventType(u32::MAX);

    let seconds = CGEventSource::seconds_since_last_event_type(
        CGEventSourceStateID::CombinedSessionState,
        ANY_INPUT,
    );
    Duration::try_from_secs_f64(seconds).ok()
}
