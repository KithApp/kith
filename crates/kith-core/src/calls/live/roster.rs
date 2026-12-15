use std::iter;

use livekit::prelude::{ParticipantIdentity, RemoteParticipant};
use tokio::sync::mpsc::{self, UnboundedReceiver};

use crate::{
    Event,
    calls::{
        deafened,
        legacy::Legacy,
        members::{live_member, members_by_identity, memberships, other_member},
        membership::Membership,
        state::{LiveMember, LiveParticipant, Media, MediaEncryption, participants},
    },
};

use super::{KEY_RETRIES, Live, Timer};

fn media(participant: &RemoteParticipant) -> Media {
    Media::of(
        participant
            .track_publications()
            .values()
            .map(|publication| (publication.source(), publication.is_muted())),
    )
}

impl Live {
    pub(super) async fn announce_again(&self) {
        if let Err(error) = self.joined.announcement.join().await {
            let _ = self.events.send(Event::Failed(error));
        }
    }

    pub(super) async fn refresh_members(&mut self) {
        let leave = self.joined.announcement.latest_leave().await;
        let removed = leave.is_some() && leave != self.known_leave;
        self.known_leave = leave;
        if removed {
            self.announce_again().await;
        }
        let memberships = memberships(&self.joined.room).await;
        if memberships == self.memberships {
            return;
        }
        let listed = |memberships: &[Membership]| {
            memberships
                .iter()
                .any(|member| self.joined.announcement.is_own(member))
        };
        if !removed && listed(&self.memberships) && !listed(&memberships) {
            self.announce_again().await;
        }
        self.members = members_by_identity(&self.joined.room, &memberships).await;
        self.apply_volumes();
        self.memberships = memberships;
        self.key_retries = KEY_RETRIES;
        self.distribute_keys().await;
        self.follow_move().await;
        self.emit();
    }

    pub(super) fn schedule_refresh(&self) {
        self.schedule(
            self.joined.announcement.refresh_after(),
            Timer::RefreshMembership,
        );
    }

    pub(super) async fn tell_deafened(&self, receivers: Vec<ParticipantIdentity>) {
        let _ = self
            .joined
            .livekit
            .local_participant()
            .publish_data(deafened::message(self.state.deafened, receivers))
            .await;
    }

    pub(super) fn is_alone(&self) -> bool {
        self.memberships
            .iter()
            .all(|member| self.joined.announcement.is_own(member))
    }

    pub(super) async fn ring(&self, legacy: &Legacy) -> UnboundedReceiver<()> {
        if self.is_alone() {
            legacy
                .ring_room(&self.joined.room, &self.joined.membership)
                .await
        } else {
            mpsc::unbounded_channel().1
        }
    }

    pub(super) async fn declined(&self) {
        let room = &self.joined.room;
        if let Some(user_id) = other_member(room).await {
            let LiveMember { user_id, name, .. } = live_member(room, &user_id).await;
            let _ = self.events.send(Event::CallDeclined { user_id, name });
        }
    }

    pub(crate) fn emit(&mut self) {
        self.copy_moved_sound();
        let encryption = self.joined.encryption.as_ref();
        let waiting = if encryption.is_some() {
            MediaEncryption::Waiting
        } else {
            MediaEncryption::Off
        };
        let local = self.joined.livekit.local_participant().identity();
        let remote: Vec<(ParticipantIdentity, Media, bool)> = self
            .joined
            .livekit
            .remote_participants()
            .values()
            .map(|participant| {
                (
                    participant.identity(),
                    media(participant),
                    self.deafened.contains(participant.identity().as_str()),
                )
            })
            .collect();
        self.watched.retain(|device| {
            remote
                .iter()
                .any(|(identity, media, _)| identity.as_str() == device && media.screen_share)
        });
        let own = LiveParticipant {
            identity: local.as_str(),
            media: Media {
                muted: self.state.muted || self.state.deafened,
                camera: self.state.camera,
                screen_share: self.state.screen_share.is_some(),
            },
            deafened: self.state.deafened,
            encryption: self.encryption_state(local.as_str(), MediaEncryption::Working),
            key_index: encryption.map(|encryption| encryption.own_index()),
            own: true,
            sound: self.sounding.get(local.as_str()).cloned(),
        };
        let live = iter::once(own).chain(remote.iter().map(|(identity, media, deafened)| {
            LiveParticipant {
                identity: identity.as_str(),
                media: *media,
                deafened: *deafened,
                encryption: self.encryption_state(identity.as_str(), waiting),
                key_index: encryption
                    .and_then(|encryption| encryption.received_index(identity.as_str())),
                own: false,
                sound: self.sounding.get(identity.as_str()).cloned(),
            }
        }));
        let participants = participants(live, &self.members, &self.speaking, &self.unknown_name);
        self.state.participants = participants;
        self.state.key_index = encryption.map(|encryption| encryption.own_index());
        self.state.videos = self
            .camera
            .iter()
            .map(|camera| camera.preview.feed.clone())
            .chain(
                self.screen
                    .iter()
                    .map(|sharing| sharing.preview.feed.clone()),
            )
            .chain(
                self.videos
                    .iter()
                    .filter(|video| self.is_watched(video))
                    .map(|video| video.shown.feed.clone()),
            )
            .collect();
        if self.sent.as_ref() != Some(&self.state) {
            self.sent = Some(self.state.clone());
            let _ = self.events.send(Event::Call(self.sent.clone()));
        }
    }
}
