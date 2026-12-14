use futures_util::StreamExt;
use tokio::sync::watch::Sender;
use zbus::{Connection, MatchRule, MessageStream, message::Type};

use super::AWAY_AFTER;

const SERVICE: &str = "org.gnome.Mutter.IdleMonitor";
const PATH: &str = "/org/gnome/Mutter/IdleMonitor/Core";
const WATCH_FIRED: &str = "WatchFired";

pub async fn run(away: &Sender<bool>) -> zbus::Result<()> {
    let connection = Connection::session().await?;
    let rule = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(SERVICE)
        .path(PATH)
        .interface(SERVICE)
        .member(WATCH_FIRED)
        .build()?;
    let mut fired = MessageStream::for_match_rule(rule, &connection, None).await?;
    let idle: u32 = connection
        .call_method(
            Some(SERVICE),
            PATH,
            Some(SERVICE),
            "AddIdleWatch",
            &(AWAY_AFTER.as_millis() as u64),
        )
        .await?
        .body()
        .deserialize()?;
    while let Some(message) = fired.next().await {
        let is_idle = message?.body().deserialize::<u32>()? == idle;
        away.send_replace(is_idle);
        if is_idle {
            connection
                .call_method(
                    Some(SERVICE),
                    PATH,
                    Some(SERVICE),
                    "AddUserActiveWatch",
                    &(),
                )
                .await?;
        }
    }
    Ok(())
}
