use std::sync::Arc;

use matrix_sdk::{
    Client, Room, RoomState,
    ruma::{
        OwnedEventId, OwnedMxcUri, OwnedUserId, UInt, UserId,
        api::client::push::get_notifications::v3::{Notification, Request},
        events::{AnySyncTimelineEvent, room::encrypted::OriginalSyncRoomEncryptedEvent},
        push::Action,
        serde::Raw,
    },
    serde_helpers::extract_thread_root,
};
use rustc_hash::FxHashMap;
use tokio::sync::mpsc::UnboundedSender;

use crate::one_line::{member_name, name_or, room_name};
use crate::{
    Error, Event, MediaRef, avatar, clock, notifications, thread_mentions::ThreadMentions,
};

const ACTION: &str = "load your notifications";
const PAGE_SIZE: u32 = 30;
const MISSED_LIMIT: u32 = 200;
const ONLY_MENTIONS: &str = "highlight";
const ENCRYPTED_TYPE: &str = "m.room.encrypted";
const LAST_ONLINE_KEY: &[u8] = b"dev.kith.last_online";

type People = FxHashMap<OwnedUserId, (Arc<str>, Option<MediaRef>)>;

#[derive(Debug)]
pub struct InboxRequest {
    pub id: u64,
    pub mentions_only: bool,
    pub from: Option<Arc<str>>,
}

#[derive(Clone, Debug)]
pub struct InboxEntry {
    pub room_id: Arc<str>,
    pub room_name: Arc<str>,
    pub event_id: Arc<str>,
    pub thread_id: Option<Arc<str>>,
    pub sender_id: Arc<str>,
    pub sender_name: Arc<str>,
    pub sender_avatar: Option<MediaRef>,
    pub text: Arc<str>,
    pub timestamp_ms: u64,
    pub mention: bool,
    pub read: bool,
}

#[derive(Clone, Debug)]
pub struct InboxPage {
    pub entries: Vec<InboxEntry>,
    pub next: Option<Arc<str>>,
}

pub(crate) fn spawn(client: Client, request: InboxRequest, events: UnboundedSender<Event>) {
    tokio::spawn(async move {
        let _ = events.send(Event::Inbox {
            id: request.id,
            page: load(&client, &request).await,
        });
    });
}

async fn load(client: &Client, request: &InboxRequest) -> Result<InboxPage, Error> {
    let mut query = Request::new();
    query.limit = Some(UInt::from(PAGE_SIZE));
    query.from = request.from.as_deref().map(str::to_owned);
    query.only = request.mentions_only.then(|| ONLY_MENTIONS.to_owned());
    let response = client
        .send(query)
        .await
        .map_err(|error| Error::matrix(ACTION)(&error))?;
    let mut entries = Vec::with_capacity(response.notifications.len());
    let mut people = People::default();
    for notification in &response.notifications {
        entries.extend(entry(client, notification, &mut people).await);
    }
    Ok(InboxPage {
        entries,
        next: response.next_token.map(Arc::from),
    })
}

async fn entry(
    client: &Client,
    notification: &Notification,
    people: &mut People,
) -> Option<InboxEntry> {
    let room = client
        .get_room(&notification.room_id)
        .filter(|room| room.state() == RoomState::Joined)?;
    let event_id: OwnedEventId = notification.event.get_field("event_id").ok()??;
    let sender: OwnedUserId = notification.event.get_field("sender").ok()??;
    let (name, avatar) = person(&room, &sender, people).await;
    Some(InboxEntry {
        room_id: room.room_id().as_str().into(),
        room_name: room_name(&room),
        event_id: event_id.as_str().into(),
        thread_id: extract_thread_root(&notification.event).map(|root| root.as_str().into()),
        sender_id: sender.as_str().into(),
        sender_name: name,
        sender_avatar: avatar,
        text: text(&room, &notification.event).await?,
        timestamp_ms: notification.ts.get().into(),
        mention: notification.actions.iter().any(Action::is_highlight),
        read: notification.read,
    })
}

async fn person(room: &Room, user: &UserId, people: &mut People) -> (Arc<str>, Option<MediaRef>) {
    if let Ok(Some(member)) = room.get_member_no_sync(user).await {
        return (member_name(&member), avatar::media_ref(member.avatar_url()));
    }
    if let Some(known) = people.get(user) {
        return known.clone();
    }
    let profile = room
        .client()
        .account()
        .fetch_user_profile_of(user)
        .await
        .ok();
    let text = |key: &str| {
        profile
            .as_ref()
            .and_then(|profile| profile.get(key)?.as_str().map(str::to_owned))
    };
    let name = name_or(&text("displayname").unwrap_or_default(), user.as_str());
    let avatar = text("avatar_url").map(OwnedMxcUri::from);
    let person = (name, avatar::media_ref(avatar.as_deref()));
    people.insert(user.to_owned(), person.clone());
    person
}

async fn text(room: &Room, raw: &Raw<AnySyncTimelineEvent>) -> Option<Arc<str>> {
    if raw.get_field::<&str>("type").ok().flatten() == Some(ENCRYPTED_TYPE) {
        let encrypted: &Raw<OriginalSyncRoomEncryptedEvent> = raw.cast_ref_unchecked();
        let decrypted = room.decrypt_event(encrypted, None).await.ok();
        return match decrypted.filter(|event| !event.kind.is_utd()) {
            Some(event) => notifications::text(&event.into_raw().deserialize().ok()?),
            None => Some(notifications::ENCRYPTED_BODY.into()),
        };
    }
    notifications::text(&raw.deserialize().ok()?)
}

pub(crate) async fn remember_online(client: &Client) {
    let now = clock::now_ms().to_be_bytes().to_vec();
    let _ = client
        .state_store()
        .set_custom_value(LAST_ONLINE_KEY, now)
        .await;
}

pub(crate) async fn send_missed(
    client: Client,
    mentions: ThreadMentions,
    events: UnboundedSender<Event>,
) {
    let last_online: Option<u64> = client
        .state_store()
        .get_custom_value(LAST_ONLINE_KEY)
        .await
        .ok()
        .flatten()
        .and_then(|bytes| bytes.try_into().ok())
        .map(u64::from_be_bytes);
    let mut request = Request::new();
    request.limit = Some(UInt::from(MISSED_LIMIT));
    let Ok(response) = client.send(request).await else {
        return;
    };
    let mut rooms: FxHashMap<Arc<str>, u32> = FxHashMap::default();
    for notification in &response.notifications {
        let joined = client
            .get_room(&notification.room_id)
            .is_some_and(|room| room.state() == RoomState::Joined);
        if !joined || notification.read {
            continue;
        }
        if notification.actions.iter().any(Action::is_highlight)
            && let Some(root) = extract_thread_root(&notification.event)
            && let Ok(Some(event_id)) = notification.event.get_field("event_id")
        {
            let room_id = notification.room_id.clone();
            mentions.add(room_id, root, event_id, notification.ts);
        }
        if last_online.is_some_and(|last| u64::from(notification.ts.get()) > last) {
            *rooms
                .entry(notification.room_id.as_str().into())
                .or_default() += 1;
        }
    }
    remember_online(&client).await;
    if !rooms.is_empty() {
        let _ = events.send(Event::Missed(rooms.into_iter().collect()));
    }
}
