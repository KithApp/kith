use std::sync::Arc;

use matrix_sdk::{
    Room, RoomMemberships,
    deserialized_responses::RawAnySyncOrStrippedState,
    ruma::{OwnedRoomId, OwnedUserId, UserId, events::StateEventType},
};
use matrix_sdk_ui::room_list_service::RoomListItem;
use rustc_hash::FxHashMap;

use super::{
    membership::{
        MemberEvent, Membership, STICKY_MEMBER_EVENT_TYPE, StickyMemberEvent, livekit_identity,
        member_id,
    },
    state::{CallMember, LiveMember},
};
use crate::one_line::member_name;
use crate::{MediaRef, avatar, clock::now_ms};

pub(crate) async fn members_by_room(
    rooms: &[&RoomListItem],
) -> FxHashMap<OwnedRoomId, Vec<CallMember>> {
    let mut members = FxHashMap::default();
    for room in rooms {
        let in_call = call_members(room).await;
        if !in_call.is_empty() {
            members.insert(room.room_id().to_owned(), in_call);
        }
    }
    members
}

async fn call_members(room: &Room) -> Vec<CallMember> {
    let mut members: Vec<CallMember> = Vec::new();
    let sticky = sticky_memberships(room)
        .filter_map(|membership| OwnedUserId::try_from(membership.user_id).ok());
    for user_id in room
        .active_room_call_participants()
        .into_iter()
        .chain(sticky)
    {
        if members.iter().all(|member| *member.user_id != *user_id) {
            let (name, avatar) = profile(room, &user_id).await;
            members.push(CallMember {
                user_id: user_id.as_str().into(),
                name,
                avatar,
            });
        }
    }
    members
}

pub(crate) async fn memberships(room: &Room) -> Vec<Membership> {
    let now = now_ms();
    let mut memberships: Vec<Membership> = room
        .get_state_events(StateEventType::CallMember)
        .await
        .unwrap_or_default()
        .into_iter()
        .filter_map(|event| match event {
            RawAnySyncOrStrippedState::Sync(raw) => raw
                .deserialize_as_unchecked::<MemberEvent>()
                .ok()
                .and_then(|event| event.into_membership(now)),
            RawAnySyncOrStrippedState::Stripped(_) => None,
        })
        .chain(sticky_memberships(room))
        .collect();
    memberships.sort_unstable();
    memberships
}

fn sticky_memberships(room: &Room) -> impl Iterator<Item = Membership> {
    room.sticky_events()
        .live()
        .into_iter()
        .filter(|event| event.key.event_type.to_string() == STICKY_MEMBER_EVENT_TYPE)
        .filter_map(|event| {
            event
                .raw()
                .deserialize_as_unchecked::<StickyMemberEvent>()
                .ok()?
                .into_membership()
        })
}

pub(crate) async fn members_by_identity(
    room: &Room,
    memberships: &[Membership],
) -> FxHashMap<String, LiveMember> {
    let mut members = FxHashMap::default();
    let client = room.client();
    if let (Some(user_id), Some(device_id)) = (client.user_id(), client.device_id()) {
        members.insert(
            livekit_identity(
                user_id.as_str(),
                &member_id(user_id.as_str(), device_id.as_str()),
            ),
            live_member(room, user_id).await,
        );
    }
    for membership in memberships {
        let Ok(user_id) = UserId::parse(&membership.user_id) else {
            continue;
        };
        members.insert(membership.identity(), live_member(room, &user_id).await);
    }
    members
}

pub(super) async fn live_member(room: &Room, user_id: &UserId) -> LiveMember {
    let (name, avatar) = profile(room, user_id).await;
    LiveMember {
        user_id: user_id.as_str().into(),
        name,
        avatar,
    }
}

async fn profile(room: &Room, user_id: &UserId) -> (Arc<str>, Option<MediaRef>) {
    match room.get_member_no_sync(user_id).await {
        Ok(Some(member)) => (member_name(&member), avatar::media_ref(member.avatar_url())),
        _ => (user_id.localpart().into(), None),
    }
}

pub(super) async fn other_member(room: &Room) -> Option<OwnedUserId> {
    room.members_no_sync(RoomMemberships::ACTIVE)
        .await
        .ok()?
        .into_iter()
        .map(|member| member.user_id().to_owned())
        .find(|user_id| user_id != room.own_user_id())
}
