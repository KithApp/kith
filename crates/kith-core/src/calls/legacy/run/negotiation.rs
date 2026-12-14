use matrix_sdk::{Room, room::MessagesOptions, ruma::uint};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::{
    Error, Event,
    calls::{
        CallState,
        audio::CallAudio,
        devices::Direction,
        legacy::{
            peer::{Peer, PeerEvent},
            signal::{Body, Description, Party, Signal, Streams},
        },
        local_video::CaptureEnded,
        members::{live_member, other_member},
    },
};

use super::{ACTION, LegacyCall};

pub(crate) enum Start {
    Invite,
    Answer(Box<Signal>),
}

async fn missed(room: &Room, invite: &Signal) -> Vec<Signal> {
    let mut options = MessagesOptions::backward();
    options.limit = uint!(50);
    let Ok(messages) = room.messages(options).await else {
        return Vec::new();
    };
    let mut signals: Vec<Signal> = messages
        .chunk
        .iter()
        .filter_map(|event| Signal::parse(event.raw().json().get()))
        .filter(|signal| signal.call_id == invite.call_id && signal.sender == invite.sender)
        .filter(|signal| !matches!(signal.body, Body::Invite { .. }))
        .collect();
    signals.reverse();
    signals
}

impl LegacyCall {
    pub(super) async fn open(
        room: Room,
        party: Party,
        mut audio: CallAudio,
        flush: UnboundedSender<()>,
        captures_ended: UnboundedSender<CaptureEnded>,
        events: &UnboundedSender<Event>,
    ) -> Result<(Self, UnboundedReceiver<PeerEvent>), Error> {
        let client = room.client();
        let own_id = client.user_id().expect("session is logged in").to_owned();
        let other_id = other_member(&room).await.ok_or_else(|| Error::Matrix {
            action: ACTION,
            message: "there is nobody else in this room".into(),
        })?;
        for direction in [Direction::Output, Direction::Input] {
            if let Err(error) = audio.open(direction).await {
                let _ = events.send(Event::Failed(error));
            }
        }
        let (peer, peer_events) = Peer::new(&client, audio.source()).await?;
        let mut state = CallState::connecting(room.room_id().as_str().into());
        state.muted = !audio.has_input();
        Ok((
            Self {
                own: live_member(&room, &own_id).await,
                other: live_member(&room, &other_id).await,
                room,
                party,
                remote_party: None,
                calling: false,
                ended: false,
                remote_ended: false,
                offering: false,
                offer_again: false,
                audio,
                peer,
                state,
                sent: None,
                other_muted: false,
                batch: Vec::new(),
                remote_streams: Streams::new(),
                remote_videos: Vec::new(),
                watching: false,
                camera: None,
                screen: None,
                screen_sound: None,
                show_video: true,
                captures_ended,
                flush,
                events: events.clone(),
            },
            peer_events,
        ))
    }

    pub(super) async fn begin(&mut self, start: Start) -> Result<(), Error> {
        match start {
            Start::Invite => {
                self.calling = true;
                let offer = self.peer.offer().await?;
                let invite = self
                    .party
                    .invite(&offer, Some(&self.other.user_id), &self.streams());
                self.send(invite).await
            }
            Start::Answer(invite) => {
                let Body::Invite { offer, .. } = &invite.body else {
                    return Ok(());
                };
                self.remote_party = Some(invite.party_id.clone());
                self.remote_streams = invite.streams.clone().unwrap_or_default();
                let answer = self.peer.answer(offer).await?;
                self.send(self.party.answer(&answer, &self.streams()))
                    .await?;
                for signal in missed(&self.room, &invite).await {
                    self.receive(signal).await;
                }
                Ok(())
            }
        }
    }

    pub(super) async fn receive(&mut self, signal: Signal) {
        if self
            .remote_party
            .as_ref()
            .is_some_and(|party| party != &signal.party_id)
        {
            return;
        }
        if let Some(streams) = signal.streams {
            self.remote_streams_changed(streams);
        }
        match signal.body {
            Body::Answer(answer) if self.calling && self.remote_party.is_none() => {
                if let Err(error) = self.peer.accept(&answer).await {
                    let _ = self.events.send(Event::Failed(error));
                    self.ended = true;
                    return;
                }
                if let Some(party_id) = &signal.party_id {
                    let selected = self.party.select_answer(party_id);
                    self.report(selected).await;
                }
                self.remote_party = Some(signal.party_id);
                self.offer_if_needed().await;
            }
            Body::Candidates(candidates) => self.peer.add_candidates(candidates).await,
            Body::Negotiate(description) => self.negotiate(&description).await,
            Body::SelectAnswer(party_id) if !self.calling => {
                self.remote_ended |= party_id != self.party.party_id;
            }
            Body::Reject => {
                let _ = self.events.send(Event::CallDeclined {
                    user_id: self.other.user_id.clone(),
                    name: self.other.name.clone(),
                });
                self.remote_ended = true;
            }
            Body::Hangup => self.remote_ended = true,
            _ => {}
        }
    }

    async fn negotiate(&mut self, description: &Description) {
        let offered = description.kind == "offer";
        if offered && self.offering && self.calling {
            return;
        }
        if offered {
            self.offer_again |= self.offering;
        }
        self.offering = false;
        let result = if offered {
            self.peer.answer(description).await.map(Some)
        } else {
            self.peer.accept(description).await.map(|()| None)
        };
        match result {
            Ok(Some(answer)) => {
                let answer = self.party.negotiate(&answer, &self.streams());
                self.report(answer).await;
            }
            Ok(None) => {}
            Err(error) => {
                let _ = self.events.send(Event::Failed(error));
            }
        }
        self.offer_if_needed().await;
    }

    async fn offer_if_needed(&mut self) {
        if std::mem::take(&mut self.offer_again) {
            self.renegotiate().await;
        }
    }

    pub(crate) async fn renegotiate(&mut self) {
        if self.offering || self.remote_party.is_none() {
            self.offer_again = true;
            return;
        }
        match self.peer.offer().await {
            Ok(offer) => {
                self.offering = true;
                let offer = self.party.negotiate(&offer, &self.streams());
                self.report(offer).await;
            }
            Err(error) => {
                let _ = self.events.send(Event::Failed(error));
            }
        }
    }

    pub(super) async fn send_candidates(&mut self) {
        let batch = std::mem::take(&mut self.batch);
        if !batch.is_empty() {
            let candidates = self.party.candidates(&batch);
            self.report(candidates).await;
        }
    }

    pub(super) async fn send(
        &self,
        (event_type, content): (&str, serde_json::Value),
    ) -> Result<(), Error> {
        self.room
            .send_raw(event_type, content)
            .await
            .map(drop)
            .map_err(|error| Error::matrix(ACTION)(&error))
    }

    pub(super) async fn report(&self, event: (&str, serde_json::Value)) {
        if let Err(error) = self.send(event).await {
            let _ = self.events.send(Event::Failed(error));
        }
    }
}
