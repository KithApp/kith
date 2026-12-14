use std::io;

use tokio::sync::watch::Sender;
use wayland_client::{
    Connection, Dispatch, QueueHandle, delegate_noop,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{wl_registry::WlRegistry, wl_seat::WlSeat},
};
use wayland_protocols::ext::idle_notify::v1::client::{
    ext_idle_notification_v1::{Event, ExtIdleNotificationV1},
    ext_idle_notifier_v1::ExtIdleNotifierV1,
};

use super::AWAY_AFTER;

struct State {
    away: Sender<bool>,
}

pub fn run(connection: &Connection, away: Sender<bool>) -> io::Result<()> {
    let (globals, mut queue) =
        registry_queue_init::<State>(connection).map_err(io::Error::other)?;
    let handle = queue.handle();
    let seat: WlSeat = globals.bind(&handle, 1..=1, ()).map_err(io::Error::other)?;
    let notifier: ExtIdleNotifierV1 = globals.bind(&handle, 1..=1, ()).map_err(io::Error::other)?;
    notifier.get_idle_notification(AWAY_AFTER.as_millis() as u32, &seat, &handle, ());
    let mut state = State { away };
    loop {
        queue
            .blocking_dispatch(&mut state)
            .map_err(io::Error::other)?;
    }
}

impl Dispatch<ExtIdleNotificationV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &ExtIdleNotificationV1,
        event: Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            Event::Idled => state.away.send_replace(true),
            Event::Resumed => state.away.send_replace(false),
            _ => return,
        };
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: <WlRegistry as wayland_client::Proxy>::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(State: ignore WlSeat);
delegate_noop!(State: ExtIdleNotifierV1);
