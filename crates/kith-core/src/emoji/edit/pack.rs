use matrix_sdk::{
    Client,
    ruma::{
        OwnedRoomId, RoomId,
        api::{client::state::get_state_event_for_key, error::ErrorKind},
        events::StateEventType,
    },
};
use serde_json::{Value, json};

use crate::{
    Error, account_data,
    emoji::{
        PackRef,
        batch::object_entry,
        packs::{ENABLED_TYPES, ROOM_TYPES, USER_TYPES},
    },
};

pub(crate) async fn set_enabled(
    client: &Client,
    room_id: &str,
    state_key: &str,
    on: bool,
) -> Result<(), Error> {
    let action = "change where the emoji pack is used";
    for kind in ENABLED_TYPES {
        let mut content = fetch_account_data(client, kind, action).await?;
        let rooms = object_entry(&mut content, "rooms");
        let keys = object_entry(rooms, room_id);
        let keys = keys.as_object_mut().expect("entry is an object");
        if on {
            keys.insert(state_key.to_string(), json!({}));
        } else {
            keys.remove(state_key);
        }
        if keys.is_empty() {
            rooms
                .as_object_mut()
                .expect("entry is an object")
                .remove(room_id);
        }
        account_data::write(client, kind, &content, action).await?;
    }
    Ok(())
}

pub(super) fn parse_room(room_id: &str, action: &'static str) -> Result<OwnedRoomId, Error> {
    OwnedRoomId::try_from(room_id).map_err(|error| Error::matrix(action)(&error))
}

pub(super) async fn read(client: &Client, pack: &PackRef) -> Result<Value, Error> {
    let action = "read the emoji pack";
    match pack {
        PackRef::Personal => fetch_account_data(client, USER_TYPES[0], action).await,
        PackRef::Room { room_id, state_key } => {
            let room_id = parse_room(room_id, action)?;
            for kind in ROOM_TYPES {
                if let Some(content) =
                    fetch_room_pack(client, &room_id, kind, state_key, action).await?
                {
                    return Ok(content);
                }
            }
            Ok(json!({}))
        }
    }
}

pub(super) async fn write(client: &Client, pack: &PackRef, content: &Value) -> Result<(), Error> {
    let action = "save the emoji pack";
    match pack {
        PackRef::Personal => account_data::write(client, USER_TYPES[0], content, action).await,
        PackRef::Room { room_id, state_key } => {
            let parsed = parse_room(room_id, action)?;
            let room = client.get_room(&parsed).ok_or_else(|| Error::Matrix {
                action,
                message: format!("{room_id} is not a known room"),
            })?;
            room.send_state_event_raw(ROOM_TYPES[0], state_key, content.clone())
                .await
                .map_err(|error| Error::matrix(action)(&error))?;
            let _ = room
                .send_state_event_raw(ROOM_TYPES[1], state_key, content.clone())
                .await;
            Ok(())
        }
    }
}

async fn fetch_room_pack(
    client: &Client,
    room_id: &RoomId,
    kind: &str,
    state_key: &str,
    action: &'static str,
) -> Result<Option<Value>, Error> {
    let request = get_state_event_for_key::v3::Request::new(
        room_id.to_owned(),
        StateEventType::from(kind),
        state_key.to_string(),
    );
    match client.send(request).await {
        Ok(response) => Ok(serde_json::from_str(response.event_or_content.get()).ok()),
        Err(error) if matches!(error.client_api_error_kind(), Some(ErrorKind::NotFound)) => {
            Ok(None)
        }
        Err(error) => Err(Error::matrix(action)(&error)),
    }
}

async fn fetch_account_data(
    client: &Client,
    kind: &str,
    action: &'static str,
) -> Result<Value, Error> {
    let raw = client
        .account()
        .fetch_account_data(kind.into())
        .await
        .map_err(|error| Error::matrix(action)(&error))?;
    Ok(raw
        .and_then(|raw| raw.deserialize_as_unchecked::<Value>().ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({})))
}
