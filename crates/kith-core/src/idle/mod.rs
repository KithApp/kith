#[cfg(any(target_os = "windows", target_os = "macos"))]
mod input;
#[cfg(target_os = "linux")]
mod mutter;
#[cfg(target_os = "linux")]
mod wayland;
#[cfg(target_os = "linux")]
mod x11;

use std::sync::OnceLock;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
use std::time::Duration;

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
use tokio::runtime::Handle;
use tokio::sync::watch::{self, Receiver, Sender};

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
const AWAY_AFTER: Duration = Duration::from_mins(10);

static AWAY: OnceLock<Sender<bool>> = OnceLock::new();

pub(crate) fn watch_away() -> Receiver<bool> {
    AWAY.get_or_init(|| {
        let (away, _) = watch::channel(false);
        #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
        std::thread::spawn({
            let away = away.clone();
            let runtime = Handle::current();
            move || run(&away, &runtime)
        });
        away
    })
    .subscribe()
}

#[cfg(target_os = "linux")]
fn run(away: &Sender<bool>, runtime: &Handle) {
    match wayland_client::Connection::connect_to_env() {
        Ok(connection) => {
            if wayland::run(&connection, away.clone()).is_err() {
                let _ = runtime.block_on(mutter::run(away));
            }
        }
        Err(_) => {
            let _ = x11::run(away);
        }
    }
    away.send_replace(false);
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
fn run(away: &Sender<bool>, _: &Handle) {
    input::run(away);
}
