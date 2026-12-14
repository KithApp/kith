use std::time::Duration;

use matrix_sdk::{
    Client, Room, deserialized_responses::RawAnySyncOrStrippedState, ruma::events::StateEventType,
};
use serde_json::Value;

use super::membership::{
    MEMBER_EVENT_TYPE, Membership, STATE_EXPIRES_MS, STICKY_MEMBER_EVENT_TYPE, join_content,
    leave_content, state_key, sticky_join_content, sticky_leave_content,
};
use crate::{Error, clock::now_ms};

const ACTION: &str = "join the call";
const DELAYED_LEAVE: Duration = Duration::from_secs(8);
const STICKY_DURATION: Duration = Duration::from_secs(60 * 60);
const STICKY_REFRESH: Duration = Duration::from_secs(50 * 60);
const STATE_REFRESH: Duration = Duration::from_secs(3 * 60 * 60);

pub(crate) struct Announcement {
    room: Room,
    user_id: String,
    device_id: String,
    member: String,
    url: String,
    started_ms: u64,
    sticky: bool,
}

impl Announcement {
    pub async fn new(
        room: Room,
        device_id: String,
        member: String,
        url: String,
    ) -> Result<Self, Error> {
        let client = room.client();
        let user_id = client.user_id().expect("session is logged in");
        let allowed = room
            .power_levels()
            .await
            .map_err(|error| Error::matrix(ACTION)(&error))?
            .user_can_send_state(user_id, StateEventType::CallMember);
        let sticky = !allowed && supports_sticky(&client).await;
        if !allowed && !sticky {
            return Err(Error::Matrix {
                action: ACTION,
                message: "members can't join calls in this room yet, an admin can allow it in the room settings".into(),
            });
        }
        Ok(Self {
            user_id: user_id.to_string(),
            room,
            device_id,
            member,
            url,
            started_ms: now_ms(),
            sticky,
        })
    }

    pub fn is_own(&self, member: &Membership) -> bool {
        member.user_id == self.user_id && member.device_id == self.device_id
    }

    pub async fn latest_leave(&self) -> Option<String> {
        let event = self
            .room
            .get_state_event(StateEventType::CallMember, &self.state_key())
            .await
            .ok()??;
        let RawAnySyncOrStrippedState::Sync(raw) = event else {
            return None;
        };
        let content: Value = raw.get_field("content").ok()??;
        if content != leave_content() {
            return None;
        }
        raw.get_field("event_id").ok()?
    }

    pub fn refresh_after(&self) -> Duration {
        if self.sticky {
            STICKY_REFRESH
        } else {
            STATE_REFRESH
        }
    }

    pub async fn join(&self) -> Result<String, Error> {
        if self.sticky {
            let content =
                sticky_join_content(&self.user_id, &self.device_id, &self.member, &self.url);
            return self.send_sticky(content, ACTION).await;
        }
        let elapsed = now_ms().saturating_sub(self.started_ms);
        let content = join_content(
            &self.device_id,
            &self.member,
            &self.url,
            self.started_ms,
            elapsed + STATE_EXPIRES_MS,
        );
        self.send_state(content, ACTION).await
    }

    pub async fn leave(&self) -> Result<(), Error> {
        const LEAVE: &str = "leave the call";
        if self.sticky {
            self.send_sticky(sticky_leave_content(&self.member), LEAVE)
                .await
                .map(drop)
        } else {
            self.send_state(leave_content(), LEAVE).await.map(drop)
        }
    }

    pub async fn schedule_leave(&self) -> Result<String, Error> {
        if self.sticky {
            return self
                .room
                .send_raw(STICKY_MEMBER_EVENT_TYPE, sticky_leave_content(&self.member))
                .with_sticky_duration(STICKY_DURATION)
                .into_delayed(DELAYED_LEAVE)
                .await
                .map(|sent| sent.delay_id)
                .map_err(|error| Error::matrix(ACTION)(&error));
        }
        self.room
            .send_state_event_raw(MEMBER_EVENT_TYPE, &self.state_key(), leave_content())
            .into_delayed(DELAYED_LEAVE)
            .await
            .map(|sent| sent.delay_id)
            .map_err(|error| Error::matrix(ACTION)(&error))
    }

    async fn send_sticky(&self, content: Value, action: &'static str) -> Result<String, Error> {
        self.room
            .send_raw(STICKY_MEMBER_EVENT_TYPE, content)
            .with_sticky_duration(STICKY_DURATION)
            .await
            .map(|sent| sent.response.event_id.to_string())
            .map_err(|error| Error::matrix(action)(&error))
    }

    async fn send_state(&self, content: Value, action: &'static str) -> Result<String, Error> {
        self.room
            .send_state_event_raw(MEMBER_EVENT_TYPE, &self.state_key(), content)
            .await
            .map(|sent| sent.event_id.to_string())
            .map_err(|error| Error::matrix(action)(&error))
    }

    fn state_key(&self) -> String {
        state_key(&self.user_id, &self.device_id)
    }
}

async fn supports_sticky(client: &Client) -> bool {
    client.supports_sticky_events().await.unwrap_or(false)
}
