use std::{
    pin::pin,
    sync::Arc,
    time::{Duration, Instant},
};

use futures_util::{Stream, StreamExt};
use matrix_sdk::{
    Room, RoomDisplayName, RoomState,
    deserialized_responses::{MemberEvent, SyncOrStrippedState},
    ruma::{
        OwnedRoomId,
        events::{
            SyncStateEvent, room::member::MembershipState, space::parent::SpaceParentEventContent,
            tag::TagName,
        },
    },
};
use matrix_sdk_ui::{
    eyeball_im::VectorDiff,
    room_list_service::{
        RoomListItem, RoomListLoadingState, RoomListService, filters::new_filter_non_left,
    },
};
use rustc_hash::{FxHashMap, FxHashSet};
use tokio::sync::mpsc::UnboundedSender;

use crate::{
    CallMember, Error, Event, ListChange, MediaRef, ParentSpace, RoomPlace, RoomSummary, avatar,
    calls, inbox,
    one_line::{UNNAMED_ROOM, one_line},
    unread::{self, Missed, Unread},
};

const ROOM_LIMIT: usize = 10_000;
const REMEMBER_INTERVAL: Duration = Duration::from_secs(60);
const EMPTY_ROOM: &str = "Empty room";

pub(crate) async fn forward(service: Arc<RoomListService>, events: UnboundedSender<Event>) {
    let list = match service.all_rooms().await {
        Ok(list) => list,
        Err(error) => {
            let _ = events.send(Event::Failed(Error::matrix("load the room list")(&error)));
            return;
        }
    };
    tokio::spawn(send_loaded(list.loading_state(), events.clone()));
    let (stream, controller) = list.entries_with_dynamic_adapters(ROOM_LIMIT);
    controller.set_filter(Box::new(new_filter_non_left()));
    let mut stream = pin!(stream);
    let mut checked = FxHashSet::default();
    let mut elsewhere = None;
    let mut missed = None;
    let mut remembered = Instant::now();
    while let Some(diffs) = stream.next().await {
        let changed = changed_rooms(&diffs);
        repair_direct(&changed, &mut checked).await;
        let calls = calls::members_by_room(&changed).await;
        let moved = calls::find_elsewhere(&changed, &mut elsewhere).await;
        let invites = pending_invites(&changed).await;
        let parents = parent_spaces(&changed).await;
        let notices = notice_rooms(&changed).await;
        if missed.is_none()
            && let Some(room) = changed.iter().find(|room| unread::is_unknown(room))
        {
            missed = Some(unread::load_missed(&room.client()).await);
        }
        let client = changed.first().map(|room| room.client());
        let changes = diffs
            .into_iter()
            .map(|diff| {
                ListChange::from_diff(diff, |item| {
                    summary(item, &calls, &invites, &parents, &notices, missed.as_ref())
                })
            })
            .collect();
        if remembered.elapsed() > REMEMBER_INTERVAL
            && let Some(client) = &client
        {
            remembered = Instant::now();
            inbox::remember_online(client).await;
        }
        if events.send(Event::Rooms(changes)).is_err() {
            return;
        }
        if let Some(moved) = moved {
            let _ = events.send(moved);
        }
    }
}

async fn send_loaded(
    loading: impl Stream<Item = RoomListLoadingState>,
    events: UnboundedSender<Event>,
) {
    let mut loading = pin!(loading);
    while let Some(state) = loading.next().await {
        if matches!(state, RoomListLoadingState::Loaded { .. }) {
            let _ = events.send(Event::RoomsLoaded);
            return;
        }
    }
}

fn changed_rooms(diffs: &[VectorDiff<RoomListItem>]) -> Vec<&RoomListItem> {
    let mut rooms = Vec::new();
    for diff in diffs {
        match diff {
            VectorDiff::Append { values } | VectorDiff::Reset { values } => rooms.extend(values),
            VectorDiff::PushFront { value }
            | VectorDiff::PushBack { value }
            | VectorDiff::Insert { value, .. }
            | VectorDiff::Set { value, .. } => rooms.push(value),
            _ => {}
        }
    }
    rooms
}

async fn repair_direct(rooms: &[&RoomListItem], checked: &mut FxHashSet<OwnedRoomId>) {
    for room in rooms {
        if room.state() != RoomState::Joined
            || room.direct_targets_length() > 0
            || !checked.insert(room.room_id().to_owned())
        {
            continue;
        }
        if joined_from_direct_invite(room).await {
            let room = Room::clone(room);
            tokio::spawn(async move {
                let _ = room.set_is_direct(true).await;
            });
        }
    }
}

async fn joined_from_direct_invite(room: &Room) -> bool {
    let Ok(Some(member)) = room.get_member_no_sync(room.own_user_id()).await else {
        return false;
    };
    let MemberEvent::Sync(event) = member.event().as_ref() else {
        return false;
    };
    event
        .as_original()
        .and_then(|event| event.prev_content())
        .is_some_and(|previous| {
            previous.membership == MembershipState::Invite && previous.is_direct == Some(true)
        })
}

struct Invite {
    from: Arc<str>,
    direct: bool,
}

async fn pending_invites(rooms: &[&RoomListItem]) -> FxHashMap<OwnedRoomId, Invite> {
    let mut invites = FxHashMap::default();
    for room in rooms {
        if room.state() != RoomState::Invited {
            continue;
        }
        if let Ok(invite) = room.invite_details().await {
            invites.insert(
                room.room_id().to_owned(),
                Invite {
                    from: invite.inviter_id.as_str().into(),
                    direct: room.is_direct().await.unwrap_or(false),
                },
            );
        }
    }
    invites
}

async fn notice_rooms(rooms: &[&RoomListItem]) -> FxHashSet<OwnedRoomId> {
    let mut notices = FxHashSet::default();
    for room in rooms {
        if let Ok(Some(tags)) = room.tags().await
            && tags.contains_key(&TagName::ServerNotice)
        {
            notices.insert(room.room_id().to_owned());
        }
    }
    notices
}

async fn parent_spaces(rooms: &[&RoomListItem]) -> FxHashMap<OwnedRoomId, ParentSpace> {
    let mut parents = FxHashMap::default();
    for room in rooms {
        if room.is_space() || room.direct_targets_length() > 0 {
            continue;
        }
        let Ok(events) = room
            .get_state_events_static::<SpaceParentEventContent>()
            .await
        else {
            continue;
        };
        let mut found: Option<(ParentSpace, bool)> = None;
        for event in events.iter().filter_map(|raw| raw.deserialize().ok()) {
            let SyncOrStrippedState::Sync(SyncStateEvent::Original(event)) = event else {
                continue;
            };
            let content = event.content;
            if content.via.is_empty() || found.as_ref().is_some_and(|(_, canonical)| *canonical) {
                continue;
            }
            let parent = ParentSpace {
                id: event.state_key.as_str().into(),
                via: content
                    .via
                    .iter()
                    .map(|server| server.as_str().into())
                    .collect(),
            };
            found = Some((parent, content.canonical));
        }
        if let Some((parent, _)) = found {
            parents.insert(room.room_id().to_owned(), parent);
        }
    }
    parents
}

fn summary(
    item: RoomListItem,
    calls: &FxHashMap<OwnedRoomId, Vec<CallMember>>,
    invites: &FxHashMap<OwnedRoomId, Invite>,
    parents: &FxHashMap<OwnedRoomId, ParentSpace>,
    notices: &FxHashSet<OwnedRoomId>,
    missed: Option<&Missed>,
) -> RoomSummary {
    let invite = invites.get(item.room_id());
    let inviter = invite
        .filter(|invite| invite.direct)
        .map(|invite| invite.from.clone());
    let id: Arc<str> = item.room_id().as_str().into();
    let name = item
        .cached_display_name()
        .map(display_name)
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| UNNAMED_ROOM.into());
    let unread = Unread::of(&item, missed);
    RoomSummary {
        id,
        name,
        is_direct: item.direct_targets_length() > 0 || inviter.is_some(),
        is_space: item.is_space(),
        is_voice: calls::is_voice(item.room_type().as_ref()),
        encrypted: item.encryption_state().is_encrypted(),
        unread_messages: unread.messages,
        unread_mentions: unread.mentions,
        unread_is_estimate: unread.estimate,
        invited: item.state() == RoomState::Invited,
        invited_by: invite.map(|invite| invite.from.clone()),
        knocked: item.state() == RoomState::Knocked,
        marked_unread: item.is_marked_unread(),
        place: if item.is_favourite() {
            RoomPlace::Favourite
        } else if item.is_low_priority() {
            RoomPlace::LowPriority
        } else {
            RoomPlace::Normal
        },
        replaced_by: item
            .successor_room()
            .map(|successor| successor.room_id.as_str().into()),
        replaces: item
            .predecessor_room()
            .map(|predecessor| predecessor.room_id.as_str().into()),
        server_notices: notices.contains(item.room_id()),
        avatar: room_avatar(&item),
        call_members: calls.get(item.room_id()).cloned().unwrap_or_default(),
        direct_user: direct_user(&item).or(inviter),
        topic: one_line(&item.topic().unwrap_or_default()).into(),
        address: item.canonical_alias().map(|alias| alias.as_str().into()),
        joined_members: item.joined_members_count(),
        parent_space: parents.get(item.room_id()).cloned(),
    }
}

fn display_name(name: RoomDisplayName) -> Arc<str> {
    match name {
        RoomDisplayName::Empty => EMPTY_ROOM.into(),
        RoomDisplayName::EmptyWas(previous) => format!("{} (left)", one_line(&previous)).into(),
        other => one_line(&other.to_string()).into(),
    }
}

fn direct_user(item: &RoomListItem) -> Option<Arc<str>> {
    let targets = item.direct_targets();
    let mut users = targets.iter().filter_map(|target| target.as_user_id());
    match (users.next(), users.next()) {
        (Some(user), None) => Some(user.as_str().into()),
        _ => None,
    }
}

fn room_avatar(item: &RoomListItem) -> Option<MediaRef> {
    let uri = item.avatar_url().or_else(|| {
        (item.direct_targets_length() > 0)
            .then(|| item.clone_info().heroes().first()?.avatar_url.clone())
            .flatten()
    });
    avatar::media_ref(uri.as_deref())
}
