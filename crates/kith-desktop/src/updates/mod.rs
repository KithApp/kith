#[cfg_attr(not(target_os = "windows"), path = "not_installed.rs")]
mod installer;
mod notice;

use std::{rc::Rc, sync::Arc, time::Duration};

use gpui::{App, FutureExt, Global, SharedString};

use kith_core::Client;

use crate::{BACKGROUND_FLAG, settings::Settings};

use installer::Installer;

pub use installer::run_hooks;
pub use notice::render as render_notice;

const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
const FETCH_LIMIT: Duration = Duration::from_secs(30 * 60);
const TOO_SLOW: &str = "The download took too long. Try again later.";

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Idle,
    Checking,
    Newest,
    Ready(SharedString),
    Failed(SharedString),
}

pub struct Updates {
    installer: Option<Arc<Installer>>,
    state: State,
    newer: Option<SharedString>,
    running: bool,
    in_call: bool,
}

impl Global for Updates {}

pub fn install_waiting(background: bool) -> bool {
    let arguments: &[&str] = if background { &[BACKGROUND_FLAG] } else { &[] };
    Installer::find().is_some_and(|installer| installer.install(arguments) == Ok(true))
}

pub fn start(client: Rc<Client>, cx: &mut App) {
    let installer = Installer::find().map(Arc::new);
    let installed = installer.is_some();
    cx.set_global(Updates {
        installer,
        state: State::Idle,
        newer: None,
        running: false,
        in_call: false,
    });
    cx.spawn(async move |cx| {
        loop {
            if installed {
                cx.update(fetch);
            } else if cx.update(|cx| cx.global::<Settings>().version_notices)
                && let Some(version) = client.newer_version().await
            {
                cx.update(|cx| cx.global_mut::<Updates>().newer = Some(version.into()));
            }
            cx.background_executor().timer(CHECK_INTERVAL).await;
        }
    })
    .detach();
}

pub fn state(cx: &App) -> Option<State> {
    let updates = cx.global::<Updates>();
    updates.installer.as_ref().map(|_| updates.state.clone())
}

pub fn can_restart(cx: &App) -> bool {
    !cx.global::<Updates>().in_call
}

pub fn set_in_call(in_call: bool, cx: &mut App) {
    if cx.global::<Updates>().in_call != in_call {
        cx.global_mut::<Updates>().in_call = in_call;
    }
}

pub fn check(cx: &mut App) {
    cx.global_mut::<Updates>().state = State::Checking;
    fetch(cx);
}

pub fn restart(cx: &mut App) {
    let updates = cx.global::<Updates>();
    let Some(installer) = updates.installer.as_ref().filter(|_| !updates.in_call) else {
        return;
    };
    match installer.install(&[]) {
        Ok(true) => cx.quit(),
        Ok(false) => check(cx),
        Err(error) => cx.global_mut::<Updates>().state = State::Failed(error.into()),
    }
}

fn fetch(cx: &mut App) {
    let updates = cx.global::<Updates>();
    let Some(installer) = updates.installer.clone().filter(|_| !updates.running) else {
        return;
    };
    cx.global_mut::<Updates>().running = true;
    let fetched = cx
        .background_executor()
        .spawn(async move { installer.fetch() })
        .with_timeout(FETCH_LIMIT, cx.background_executor());
    cx.spawn(async move |cx| {
        let fetched = fetched.await.unwrap_or_else(|_| Err(TOO_SLOW.into()));
        cx.update(|cx| {
            let updates = cx.global_mut::<Updates>();
            updates.running = false;
            updates.state = after(updates.state.clone(), fetched);
        });
    })
    .detach();
}

fn after(before: State, fetched: Result<Option<String>, String>) -> State {
    match fetched {
        Ok(Some(version)) => State::Ready(version.into()),
        Ok(None) if before == State::Checking => State::Newest,
        Err(error) if before == State::Checking => State::Failed(error.into()),
        Ok(None) | Err(_) => before,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_check_by_hand_reports_that_nothing_was_found() {
        let ready = State::Ready("0.2.0".into());
        let failed = || Err("offline".to_owned());
        assert_eq!(after(State::Idle, Ok(Some("0.2.0".into()))), ready);
        assert_eq!(after(State::Idle, failed()), State::Idle);
        assert_eq!(after(ready.clone(), failed()), ready);
        assert_eq!(
            after(State::Checking, failed()),
            State::Failed("offline".into())
        );
        assert_eq!(after(State::Checking, Ok(None)), State::Newest);
    }
}
