use tokio::sync::watch::Sender;
use x11rb::{
    connection::Connection,
    protocol::{
        Event,
        sync::{self, ConnectionExt, CreateAlarmAux, Int64, TESTTYPE, VALUETYPE},
    },
};

use super::AWAY_AFTER;

const IDLE_COUNTER: &[u8] = b"IDLETIME";
const SYNC_VERSION: (u8, u8) = (3, 1);

pub fn run(away: &Sender<bool>) -> Option<()> {
    let (connection, _) = x11rb::connect(None).ok()?;
    connection
        .sync_initialize(SYNC_VERSION.0, SYNC_VERSION.1)
        .ok()?
        .reply()
        .ok()?;
    let counters = connection
        .sync_list_system_counters()
        .ok()?
        .reply()
        .ok()?
        .counters;
    let idle = counters
        .into_iter()
        .find(|counter| counter.name == IDLE_COUNTER)?;
    let left = alarm(&connection, idle.counter, TESTTYPE::POSITIVE_TRANSITION)?;
    let returned = alarm(&connection, idle.counter, TESTTYPE::NEGATIVE_TRANSITION)?;
    loop {
        if let Event::SyncAlarmNotify(notify) = connection.wait_for_event().ok()? {
            if notify.alarm == left {
                away.send_replace(true);
            } else if notify.alarm == returned {
                away.send_replace(false);
            }
        }
    }
}

fn alarm(
    connection: &impl Connection,
    counter: sync::Counter,
    test: TESTTYPE,
) -> Option<sync::Alarm> {
    let id = connection.generate_id().ok()?;
    let settings = CreateAlarmAux::new()
        .counter(counter)
        .value_type(VALUETYPE::ABSOLUTE)
        .value(Int64 {
            hi: 0,
            lo: AWAY_AFTER.as_millis() as u32,
        })
        .test_type(test)
        .delta(Int64 { hi: 0, lo: 0 })
        .events(1);
    connection
        .sync_create_alarm(id, &settings)
        .ok()?
        .check()
        .ok()?;
    Some(id)
}
