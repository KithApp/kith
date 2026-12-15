use std::sync::atomic::{AtomicBool, Ordering};

use livekit::webrtc::{
    audio_source::native::NativeAudioSource,
    ice_candidate::IceCandidate,
    media_stream::MediaStream,
    media_stream_track::MediaStreamTrack,
    peer_connection::{AnswerOptions, OfferOptions, PeerConnection, PeerConnectionState},
    peer_connection_factory::{
        ContinualGatheringPolicy, IceServer, IceTransportsType, PeerConnectionFactory,
        RtcConfiguration, native::PeerConnectionFactoryExt,
    },
    rtp_sender::RtpSender,
    session_description::{SdpType, SessionDescription},
    video_source::native::NativeVideoSource,
};
use matrix_sdk::{
    Client, HttpError,
    ruma::api::{client::voip::get_turn_server_info, error::FromHttpResponseError},
};
use tokio::sync::mpsc::{self, UnboundedReceiver};

use super::signal::{Candidate, Description, STREAM_ID};
use crate::Error;

const ACTION: &str = "set up the call";
static HIDES_ADDRESS: AtomicBool = AtomicBool::new(false);
const AUDIO_TRACK: &str = "microphone";
const NO_RELAY: &str = "your homeserver has no relay, so your IP address can't be hidden";

pub(super) enum PeerEvent {
    Candidate(Candidate),
    Track {
        track: MediaStreamTrack,
        stream: String,
    },
    State(PeerConnectionState),
}

pub(super) struct Peer {
    connection: PeerConnection,
    factory: PeerConnectionFactory,
    waiting: Vec<Candidate>,
    ready: bool,
}

#[track_caller]
fn failed(error: &dyn std::fmt::Display) -> Error {
    Error::text(ACTION, error)
}

impl Peer {
    pub async fn new(
        client: &Client,
        microphone: NativeAudioSource,
    ) -> Result<(Self, UnboundedReceiver<PeerEvent>), Error> {
        let factory = PeerConnectionFactory::default();
        let mut configuration = RtcConfiguration::default();
        configuration.ice_servers = ice_servers(client).await;
        if HIDES_ADDRESS.load(Ordering::Relaxed) {
            if !offers_hiding(&configuration.ice_servers) {
                return Err(failed(&NO_RELAY));
            }
            configuration.ice_transport_type = IceTransportsType::Relay;
        }
        configuration.continual_gathering_policy = ContinualGatheringPolicy::GatherOnce;
        let connection = factory
            .create_peer_connection(configuration)
            .map_err(|error| failed(&error))?;
        let (sender, events) = mpsc::unbounded_channel();
        let candidates = sender.clone();
        connection.on_ice_candidate(Some(Box::new(move |candidate| {
            let _ = candidates.send(PeerEvent::Candidate(Candidate {
                candidate: candidate.candidate(),
                sdp_mid: candidate.sdp_mid(),
                sdp_m_line_index: candidate.sdp_mline_index(),
            }));
        })));
        let tracks = sender.clone();
        connection.on_track(Some(Box::new(move |event| {
            let _ = tracks.send(PeerEvent::Track {
                stream: event
                    .streams
                    .first()
                    .map(MediaStream::id)
                    .unwrap_or_default(),
                track: event.track,
            });
        })));
        connection.on_connection_state_change(Some(Box::new(move |state| {
            let _ = sender.send(PeerEvent::State(state));
        })));
        let peer = Self {
            connection,
            factory,
            waiting: Vec::new(),
            ready: false,
        };
        peer.add_audio(AUDIO_TRACK, STREAM_ID, microphone)?;
        Ok((peer, events))
    }

    pub fn add_audio(
        &self,
        name: &str,
        stream: &str,
        source: NativeAudioSource,
    ) -> Result<RtpSender, Error> {
        let track = self.factory.create_audio_track(name, source);
        self.connection
            .add_track(MediaStreamTrack::Audio(track), &[stream])
            .map_err(|error| failed(&error))
    }

    pub fn add_video(
        &self,
        name: &str,
        stream: &str,
        source: NativeVideoSource,
    ) -> Result<RtpSender, Error> {
        let track = self.factory.create_video_track(name, source);
        self.connection
            .add_track(MediaStreamTrack::Video(track), &[stream])
            .map_err(|error| failed(&error))
    }

    pub fn remove(&self, sender: RtpSender) -> Result<(), Error> {
        self.connection
            .remove_track(sender)
            .map_err(|error| failed(&error))
    }

    pub async fn offer(&self) -> Result<Description, Error> {
        let offer = self
            .connection
            .create_offer(OfferOptions {
                offer_to_receive_audio: None,
                offer_to_receive_video: None,
                ..OfferOptions::default()
            })
            .await
            .map_err(|error| failed(&error))?;
        self.describe(offer).await
    }

    pub async fn answer(&mut self, offer: &Description) -> Result<Description, Error> {
        self.accept(offer).await?;
        let answer = self
            .connection
            .create_answer(AnswerOptions::default())
            .await
            .map_err(|error| failed(&error))?;
        self.describe(answer).await
    }

    pub async fn accept(&mut self, description: &Description) -> Result<(), Error> {
        let kind: SdpType = description.kind.parse().map_err(|error| failed(&error))?;
        let parsed =
            SessionDescription::parse(&description.sdp, kind).map_err(|error| failed(&error))?;
        self.connection
            .set_remote_description(parsed)
            .await
            .map_err(|error| failed(&error))?;
        self.ready = true;
        let waiting = std::mem::take(&mut self.waiting);
        self.add_candidates(waiting).await;
        Ok(())
    }

    pub async fn add_candidates(&mut self, candidates: Vec<Candidate>) {
        if !self.ready {
            self.waiting.extend(candidates);
            return;
        }
        for candidate in candidates {
            if candidate.candidate.is_empty() {
                continue;
            }
            if let Ok(candidate) = IceCandidate::parse(
                &candidate.sdp_mid,
                candidate.sdp_m_line_index,
                &candidate.candidate,
            ) {
                let _ = self.connection.add_ice_candidate(candidate).await;
            }
        }
    }

    pub fn close(&self) {
        self.connection.close();
    }

    async fn describe(&self, description: SessionDescription) -> Result<Description, Error> {
        let described = Description {
            kind: description.sdp_type().to_string(),
            sdp: description.to_string(),
        };
        self.connection
            .set_local_description(description)
            .await
            .map_err(|error| failed(&error))?;
        Ok(described)
    }
}

pub(crate) fn set_hides_address(hides: bool) {
    HIDES_ADDRESS.store(hides, Ordering::Relaxed);
}

pub(crate) async fn offers_relay(client: &Client) -> Option<bool> {
    let request = get_turn_server_info::v3::Request::new();
    match client.send(request).await {
        Ok(servers) => Some(has_relay(&servers.uris)),
        Err(HttpError::Api(error))
            if matches!(*error, FromHttpResponseError::Deserialization(_)) =>
        {
            Some(false)
        }
        Err(error) if error.as_client_api_error().is_some_and(is_unsupported) => Some(false),
        Err(_) => None,
    }
}

fn is_unsupported(error: &matrix_sdk::ruma::api::error::Error) -> bool {
    matches!(error.status_code.as_u16(), 400..=499) && error.status_code.as_u16() != 429
}

pub(crate) fn offers_hiding(servers: &[IceServer]) -> bool {
    servers.iter().any(|server| has_relay(&server.urls))
}

fn has_relay(urls: &[String]) -> bool {
    urls.iter()
        .any(|url| url.starts_with("turn:") || url.starts_with("turns:"))
}

pub(crate) async fn ice_servers(client: &Client) -> Vec<IceServer> {
    let request = get_turn_server_info::v3::Request::new();
    match client.send(request).await {
        Ok(servers) if !servers.uris.is_empty() => vec![IceServer {
            urls: servers.uris,
            username: servers.username,
            password: servers.password,
        }],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_turn_servers_count_as_a_relay() {
        let urls = |url: &str| [url.to_owned()];
        assert!(has_relay(&urls("turns:relay.example.org:5349")));
        assert!(!has_relay(&urls("stun:relay.example.org")));
        assert!(!has_relay(&[]));
    }
}
