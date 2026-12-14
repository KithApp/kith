use matrix_sdk::{
    Client,
    event_handler::EventHandlerDropGuard,
    ruma::{
        events::{AnyGlobalAccountDataEvent, GlobalAccountDataEventType},
        serde::Raw,
    },
};
use serde_json::Value;

use crate::Error;

pub(crate) async fn read(client: &Client, kind: &str) -> Option<Value> {
    let account = client.account();
    let kind = GlobalAccountDataEventType::from(kind);
    let raw = match account.account_data_raw(kind.clone()).await.ok().flatten() {
        Some(raw) => raw,
        None => account.fetch_account_data(kind).await.ok().flatten()?,
    };
    raw.deserialize_as_unchecked().ok()
}

pub(crate) async fn write(
    client: &Client,
    kind: &str,
    content: &Value,
    action: &'static str,
) -> Result<(), Error> {
    let raw = Raw::new(content).map_err(|error| Error::matrix(action)(&error))?;
    client
        .account()
        .set_account_data_raw(kind.into(), raw.cast_unchecked())
        .await
        .map(drop)
        .map_err(|error| Error::matrix(action)(&error))
}

pub(crate) fn watch(
    client: &Client,
    kind: &'static str,
    changed: impl Fn(Value) + Clone + Send + Sync + 'static,
) -> EventHandlerDropGuard {
    let handler = client.add_event_handler(move |event: Raw<AnyGlobalAccountDataEvent>| {
        if event.get_field::<String>("type").ok().flatten().as_deref() == Some(kind)
            && let Ok(Some(content)) = event.get_field::<Value>("content")
        {
            changed(content);
        }
        async {}
    });
    client.event_handler_drop_guard(handler)
}
