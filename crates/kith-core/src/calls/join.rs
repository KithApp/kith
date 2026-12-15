use std::time::Duration;

use livekit::{
    Room as LiveKitRoom, RoomEvent, RoomOptions,
    e2ee::E2eeOptions,
    options::TrackPublishOptions,
    prelude::{LocalAudioTrack, LocalTrack, LocalTrackPublication, TrackSource},
    webrtc::audio_source::RtcAudioSource,
};
use matrix_sdk::{
    Room,
    ruma::api::client::{delayed_events::update_delayed_event::UpdateAction, rtc::RtcTransport},
};
use tokio::{sync::mpsc::UnboundedReceiver, task::JoinHandle};

use super::{
    announce::Announcement,
    audio::CallAudio,
    devices::Direction,
    encryption::{CallEncryption, IncomingKeys},
    membership::{Membership, SLOT_ID, member_id},
};
use crate::Error;

const ACTION: &str = "join the call";
const KEEPALIVE_INTERVAL: Duration = Duration::from_secs(5);
const MICROPHONE_TRACK: &str = "microphone";

pub(crate) struct Joined {
    pub room: Room,
    pub livekit: LiveKitRoom,
    pub audio: CallAudio,
    pub microphone: LocalTrackPublication,
    pub encryption: Option<CallEncryption>,
    pub keys: Option<IncomingKeys>,
    pub announcement: Announcement,
    pub membership: String,
    pub known_leave: Option<String>,
    keepalive: Option<JoinHandle<()>>,
}

pub(crate) async fn join(
    room: Room,
    url: String,
    mut audio: CallAudio,
    quiet: bool,
) -> Result<(Joined, UnboundedReceiver<RoomEvent>, Option<Error>), Error> {
    let client = room.client();
    let (Some(user_id), Some(device_id)) = (client.user_id(), client.device_id()) else {
        return Err(failure("the session has no device"));
    };
    let encryption = room
        .latest_encryption_state()
        .await
        .map_err(|error| Error::matrix(ACTION)(&error))?;
    let member = member_id(user_id.as_str(), device_id.as_str());
    let (encryption, keys) = if encryption.is_encrypted() {
        let own = Membership {
            user_id: user_id.to_string(),
            device_id: device_id.to_string(),
            member_id: member.clone(),
            since: 0,
            sticky: false,
        };
        let (encryption, keys) = CallEncryption::start(&room, own)?;
        (Some(encryption), Some(keys))
    } else {
        (None, None)
    };
    let announcement = Announcement::new(
        room.clone(),
        device_id.to_string(),
        member.clone(),
        url.clone(),
    )
    .await?;
    let delay_id = announcement.schedule_leave().await?;
    let known_leave = announcement.latest_leave().await;
    let membership = announcement.join().await?;
    let connected = connect(
        &room,
        &url,
        &member,
        encryption.as_ref().map(CallEncryption::options),
    )
    .await;
    let (livekit, events) = match connected {
        Ok(connected) => connected,
        Err(error) => {
            let _ = announcement.leave().await;
            return Err(error);
        }
    };
    let mut warning = None;
    for direction in [Direction::Output, Direction::Input] {
        warning = audio.open(direction).await.err().or(warning);
    }
    let microphone = match publish_microphone(&livekit, &audio, quiet).await {
        Ok(microphone) => microphone,
        Err(error) => {
            let _ = livekit.close().await;
            let _ = announcement.leave().await;
            return Err(error);
        }
    };
    let delegated = client
        .rtc_livekit_delegate_delayed_leave(
            url,
            room.room_id().to_owned(),
            SLOT_ID.to_owned(),
            member,
            delay_id.clone(),
        )
        .await;
    let keepalive = delegated
        .is_err()
        .then(|| tokio::spawn(keep_alive(client, delay_id)));
    Ok((
        Joined {
            room,
            livekit,
            audio,
            microphone,
            encryption,
            keys,
            announcement,
            membership,
            known_leave,
            keepalive,
        },
        events,
        warning,
    ))
}

impl Joined {
    pub(crate) async fn leave(self) -> Result<(), Error> {
        if let Some(keepalive) = &self.keepalive {
            keepalive.abort();
        }
        let _ = self.livekit.close().await;
        drop(self.audio);
        self.announcement.leave().await
    }
}

pub(crate) async fn livekit_url(client: &matrix_sdk::Client) -> Result<String, Error> {
    let transports = client
        .discover_rtc_transports()
        .await
        .map_err(|error| Error::matrix(ACTION)(&error))?
        .unwrap_or_default();
    transports
        .into_iter()
        .find_map(|transport| match transport {
            RtcTransport::LiveKit(livekit) => Some(livekit.url),
            _ => None,
        })
        .ok_or_else(|| failure("the homeserver offers no LiveKit server"))
}

async fn connect(
    room: &Room,
    url: &str,
    member: &str,
    encryption: Option<E2eeOptions>,
) -> Result<(LiveKitRoom, UnboundedReceiver<RoomEvent>), Error> {
    let token = room
        .client()
        .rtc_livekit_get_token(
            url.to_owned(),
            room.room_id().to_owned(),
            SLOT_ID.to_owned(),
            member.to_owned(),
            None,
        )
        .await
        .map_err(|error| Error::matrix(ACTION)(&error))?
        .jwt;
    let mut options = RoomOptions::default();
    options.dynacast = true;
    options.encryption = encryption;
    LiveKitRoom::connect(url, &token, options)
        .await
        .map_err(|error| Error::matrix(ACTION)(&error))
}

async fn publish_microphone(
    livekit: &LiveKitRoom,
    audio: &CallAudio,
    quiet: bool,
) -> Result<LocalTrackPublication, Error> {
    let track = LocalAudioTrack::create_audio_track(
        MICROPHONE_TRACK,
        RtcAudioSource::Native(audio.source()),
    );
    if quiet || !audio.has_input() {
        audio.set_muted(true);
        track.mute();
    }
    let options = TrackPublishOptions {
        source: TrackSource::Microphone,
        ..TrackPublishOptions::default()
    };
    livekit
        .local_participant()
        .publish_track(LocalTrack::Audio(track), options)
        .await
        .map_err(|error| Error::matrix("publish the microphone")(&error))
}

async fn keep_alive(client: matrix_sdk::Client, delay_id: String) {
    let mut interval = tokio::time::interval(KEEPALIVE_INTERVAL);
    loop {
        interval.tick().await;
        if client
            .update_delayed_event(delay_id.clone(), UpdateAction::Restart, None)
            .await
            .is_err()
        {
            return;
        }
    }
}

#[track_caller]
fn failure(message: &str) -> Error {
    Error::text(ACTION, message)
}
