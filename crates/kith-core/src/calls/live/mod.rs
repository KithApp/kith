mod keys;
mod moving;
mod roster;
mod sounds;

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use futures_util::future;
use livekit::{
    ConnectionState, RoomEvent,
    prelude::{ParticipantIdentity, RemoteTrack, TrackKind, TrackSource},
};
use matrix_sdk::Room;
use rustc_hash::{FxHashMap, FxHashSet};
use tokio::sync::{
    broadcast::error::RecvError,
    mpsc::{self, UnboundedReceiver, UnboundedSender},
    oneshot,
};

use crate::{
    Error, Event,
    soundboard::{Files, Limits},
};

use super::{
    Arrival, Call, CallCommand,
    audio::CallAudio,
    deafened::Deafened,
    devices::Direction,
    handoff::{self, Move},
    join::{Joined, join, livekit_url},
    legacy::{self, Legacy},
    live_video::{Camera, CameraChoice, RemoteVideo},
    local_video::CaptureEnded,
    members::{members_by_identity, memberships},
    membership::Membership,
    screen,
    sharing::Sharing,
    state::{CallConnection, CallState, LiveMember, MediaEncryption},
    volumes::{self, Sound},
};

use keys::next_key;
use sounds::Loaded;

const UNKNOWN_NAME: &str = "Someone";
const KEY_RETRIES: u8 = 5;

enum Timer {
    UseKey(u8),
    RetryKeys,
    RefreshMembership,
    StopMoving,
    SoundOver(String),
    PreviewOver(u32),
}

pub(super) struct Live {
    pub joined: Joined,
    pub state: CallState,
    sent: Option<CallState>,
    pub members: FxHashMap<String, LiveMember>,
    memberships: Vec<Membership>,
    known_leave: Option<String>,
    moving: Option<Move>,
    limits: Limits,
    files: Files,
    sounding: FxHashMap<String, Arc<str>>,
    preview: u32,
    loaded: UnboundedSender<Loaded>,
    speaking: FxHashSet<String>,
    deafened: Deafened,
    encryption_states: FxHashMap<String, MediaEncryption>,
    pub videos: Vec<RemoteVideo>,
    pub watched: FxHashSet<String>,
    pub camera: Option<Camera>,
    pub camera_choice: CameraChoice,
    pub screen: Option<Sharing>,
    pub captures_ended: UnboundedSender<CaptureEnded>,
    pub show_video: bool,
    pub unknown_name: Arc<str>,
    pub events: UnboundedSender<Event>,
    timers: UnboundedSender<Timer>,
    key_retries: u8,
}

pub(crate) async fn run(
    room: Room,
    arrival: Arrival,
    previous: Option<Call>,
    legacy: Legacy,
    mut commands: UnboundedReceiver<CallCommand>,
    leave: oneshot::Receiver<()>,
    events: UnboundedSender<Event>,
) {
    if let Some(previous) = previous {
        previous.finish().await;
    }
    let quiet = arrival.is_quiet();
    let state = CallState {
        muted: quiet,
        deafened: quiet,
        moving: arrival == Arrival::Moving,
        ..CallState::connecting(room.room_id().as_str().into())
    };
    let _ = events.send(Event::Call(Some(state.clone())));
    let url = match livekit_url(&room.client()).await {
        Ok(url) => url,
        Err(_) if legacy::is_direct_call(&room) => {
            return legacy.call(room, commands, leave).await;
        }
        Err(error) => {
            let _ = events.send(Event::Failed(error));
            let _ = events.send(Event::Call(None));
            return;
        }
    };
    let (lost, mut lost_devices) = mpsc::unbounded_channel();
    let audio = CallAudio::new(lost);
    let (mut joined, mut room_events, warning) = match join(room.clone(), url, audio, quiet).await {
        Ok(joined) => joined,
        Err(error) => {
            let _ = events.send(Event::Failed(error));
            let _ = events.send(Event::Call(None));
            return;
        }
    };
    if let Some(warning) = warning {
        let _ = events.send(Event::Failed(warning));
    }
    let mut keys = joined.keys.take();
    let known_leave = joined.known_leave.take();
    let mut info = room.subscribe_info();
    let mut sticky = room.sticky_events().subscribe();
    let (captures_ended, mut ended) = mpsc::unbounded_channel();
    let (loaded, mut sounds) = mpsc::unbounded_channel();
    let (timers, mut timer_events) = mpsc::unbounded_channel();
    let memberships = memberships(&room).await;
    let mut live = Live {
        state: CallState {
            connection: CallConnection::Connected,
            connected_at: Some(Instant::now()),
            sounds: may_send_sounds(&joined),
            muted: quiet || !joined.audio.has_input(),
            ..state
        },
        joined,
        sent: None,
        members: members_by_identity(&room, &memberships).await,
        memberships,
        known_leave,
        moving: None,
        limits: Limits::default(),
        files: Files::default(),
        sounding: FxHashMap::default(),
        preview: 0,
        loaded,
        speaking: FxHashSet::default(),
        deafened: Deafened::default(),
        encryption_states: FxHashMap::default(),
        videos: Vec::new(),
        watched: FxHashSet::default(),
        camera: None,
        camera_choice: CameraChoice::default(),
        screen: None,
        captures_ended,
        show_video: true,
        unknown_name: UNKNOWN_NAME.into(),
        events,
        timers,
        key_retries: KEY_RETRIES,
    };
    until_left(
        async {
            live.schedule_refresh();
            live.refresh_members().await;
            live.distribute_keys().await;
            let mut declines = live.ring(&legacy).await;
            if arrival == Arrival::Moving {
                live.start_moving().await;
            }
            live.emit();
            loop {
                tokio::select! {
                    event = room_events.recv() => match event {
                        Some(event) => {
                            if !live.handle(event).await {
                                break;
                            }
                        }
                        None => break,
                    },
                    command = commands.recv() => match command {
                        Some(CallCommand::Leave) | None => break,
                        Some(CallCommand::MovedAway(departure)) => {
                            if live.is_departure(&departure) {
                                break;
                            }
                        }
                        Some(command) => live.apply(command).await,
                    },
                    Some(_) = info.next() => live.refresh_members().await,
                    Ok(_) | Err(RecvError::Lagged(_)) = sticky.recv() => {
                        live.refresh_members().await
                    }
                    Some((kind, error)) = ended.recv() => live.capture_ended(kind, error).await,
                    Some((sender, event)) = next_key(&mut keys) => live.receive_key(&sender, event),
                    Some(sound) = sounds.recv() => live.sound_loaded(sound),
                    Some(timer) = timer_events.recv() => live.timer(timer).await,
                    Some(direction) = lost_devices.recv() => live.reopen(direction).await,
                    Some(()) = declines.recv(), if live.is_alone() => {
                        live.declined().await;
                        break;
                    }
                }
            }
        },
        leave,
    )
    .await;
    live.finish().await;
}

fn may_send_sounds(joined: &Joined) -> bool {
    joined
        .livekit
        .local_participant()
        .permission()
        .is_some_and(|permission| permission.can_publish_data)
}

pub(super) async fn until_left(work: impl Future<Output = ()>, leave: impl Future) {
    tokio::select! {
        biased;
        _ = leave => {}
        _ = work => {}
    }
}

impl Live {
    async fn handle(&mut self, event: RoomEvent) -> bool {
        self.deafened.follow(&event);
        match event {
            RoomEvent::ParticipantActive(participant) => {
                if self.state.deafened {
                    self.tell_deafened(vec![participant.identity()]).await;
                }
                return true;
            }
            RoomEvent::Reconnected => {
                self.tell_deafened(Vec::new()).await;
                return true;
            }
            RoomEvent::ParticipantConnected(participant) => {
                if !self.members.contains_key(participant.identity().as_str()) {
                    self.refresh_members().await;
                }
            }
            RoomEvent::ParticipantDisconnected(_)
            | RoomEvent::TrackMuted { .. }
            | RoomEvent::TrackUnmuted { .. }
            | RoomEvent::TrackPublished { .. }
            | RoomEvent::TrackUnpublished { .. } => {}
            RoomEvent::DataReceived {
                payload,
                topic,
                participant,
                ..
            } => self.sound_received(topic.as_deref(), &payload, participant.as_ref()),
            RoomEvent::ActiveSpeakersChanged { speakers } => {
                self.speaking = speakers
                    .iter()
                    .map(|speaker| speaker.identity().0)
                    .collect();
            }
            RoomEvent::E2eeStateChanged { participant, state } => {
                self.encryption_states
                    .insert(participant.identity().0, state.into());
            }
            RoomEvent::LocalTrackPublished { .. } => {
                if let Some(encryption) = &self.joined.encryption {
                    encryption.apply(&self.joined.livekit);
                }
                return true;
            }
            RoomEvent::TrackSubscribed {
                track,
                publication,
                participant,
            } => match track {
                RemoteTrack::Audio(track) => {
                    let gain = self.gain(&participant.identity(), publication.source());
                    publication.set_enabled(!self.state.deafened && gain > 0.0);
                    let id = track.sid().as_str().into();
                    self.joined.audio.play(id, track.rtc_track(), gain);
                }
                RemoteTrack::Video(track) => self.add_video(track, publication, &participant),
            },
            RoomEvent::TrackUnsubscribed {
                track, publication, ..
            } => match track {
                RemoteTrack::Audio(track) => self.joined.audio.stop_playing(track.sid().as_str()),
                RemoteTrack::Video(_) => self.remove_video(&publication.sid()),
            },
            RoomEvent::ConnectionStateChanged(state) => {
                self.state.connection = match state {
                    ConnectionState::Connected => CallConnection::Connected,
                    ConnectionState::Reconnecting => CallConnection::Reconnecting,
                    ConnectionState::Disconnected => return false,
                }
            }
            RoomEvent::Disconnected { .. } => return false,
            _ => return true,
        }
        self.emit();
        true
    }

    async fn apply(&mut self, command: CallCommand) {
        match command {
            CallCommand::Leave | CallCommand::MovedAway(_) => return,
            CallCommand::PreviewSound(samples) => return self.preview_sound(samples),
            CallCommand::PlaySound(sound) => self.play_sound(&sound).await,
            CallCommand::SetMuted(muted) if self.moving.is_some() => {
                self.choose_sound(muted, false);
                return;
            }
            CallCommand::SetDeafened(deafened) if self.moving.is_some() => {
                self.choose_sound(false, deafened);
                return;
            }
            CallCommand::SetMuted(muted) => {
                self.state.muted = muted || !self.joined.audio.has_input();
                self.apply_microphone();
            }
            CallCommand::SetDeafened(deafened) => {
                self.state.deafened = deafened;
                self.apply_volumes();
                self.apply_microphone();
                self.tell_deafened(Vec::new()).await;
            }
            CallCommand::SetCamera(on) => self.set_camera(on).await,
            CallCommand::SetScreenShare(settings) => self.set_screen_share(settings).await,
            CallCommand::LoadShareOptions => {
                let events = self.events.clone();
                tokio::task::spawn_blocking(move || {
                    let _ = events.send(Event::ShareOptions(screen::options()));
                });
                return;
            }
            CallCommand::FollowDevices => {
                let opened = self.joined.audio.follow_choice().await;
                self.follow_camera().await;
                self.audio_changed(opened);
                return;
            }
            CallCommand::FollowVolumes => {
                self.apply_volumes();
                return;
            }
            CallCommand::WatchStream { device, watch } => {
                if watch {
                    self.watched.insert(device.to_string());
                } else {
                    self.watched.remove(&*device);
                }
                self.apply_videos();
                self.apply_volumes();
            }
            CallCommand::ShowVideo(show) => {
                self.show_video = show;
                self.apply_videos();
                if let Some(camera) = &self.camera {
                    camera.preview.feed.set_paused(!show);
                }
                if let Some(sharing) = &self.screen {
                    sharing.preview.feed.set_paused(!show);
                }
                return;
            }
        }
        self.emit();
    }

    fn gain(&self, identity: &ParticipantIdentity, source: TrackSource) -> f32 {
        let sound = match source {
            TrackSource::ScreenshareAudio if !self.watched.contains(identity.as_str()) => {
                return 0.0;
            }
            TrackSource::ScreenshareAudio => Sound::Stream,
            _ => Sound::Voice,
        };
        volumes::gain(&self.member(identity).user_id, sound)
    }

    pub(super) fn apply_volumes(&self) {
        self.apply_sound_volumes();
        for participant in self.joined.livekit.remote_participants().values() {
            for (sid, publication) in participant.track_publications() {
                if publication.kind() == TrackKind::Audio {
                    let gain = self.gain(&participant.identity(), publication.source());
                    self.joined.audio.set_gain(sid.as_str(), gain);
                    publication.set_enabled(!self.state.deafened && gain > 0.0);
                }
            }
        }
    }

    fn apply_microphone(&self) {
        let muted = self.state.muted || self.state.deafened;
        self.joined.audio.set_muted(muted);
        if muted {
            self.joined.microphone.mute();
        } else {
            self.joined.microphone.unmute();
        }
    }

    async fn reopen(&mut self, direction: Direction) {
        let opened = self.joined.audio.open(direction).await;
        self.audio_changed(opened);
    }

    fn audio_changed(&mut self, opened: Result<(), Error>) {
        if let Err(error) = opened {
            let _ = self.events.send(Event::Failed(error));
        }
        self.state.muted |= !self.joined.audio.has_input();
        self.apply_microphone();
        self.emit();
    }

    fn schedule(&self, delay: Duration, timer: Timer) {
        let timers = self.timers.clone();
        tokio::spawn(async move {
            tokio::time::sleep(delay).await;
            let _ = timers.send(timer);
        });
    }

    async fn timer(&mut self, timer: Timer) {
        match timer {
            Timer::UseKey(index) => {
                if let Some(encryption) = &mut self.joined.encryption {
                    encryption.use_key(&self.joined.livekit, index);
                    self.emit();
                }
            }
            Timer::RetryKeys => self.distribute_keys().await,
            Timer::PreviewOver(preview) => self.preview_over(preview),
            Timer::SoundOver(identity) => self.sound_over(identity),
            Timer::StopMoving => self.stop_moving(Some(handoff::stayed())).await,
            Timer::RefreshMembership => {
                self.announce_again().await;
                self.schedule_refresh();
            }
        }
    }

    async fn finish(mut self) {
        self.videos.clear();
        if let Some(camera) = &self.camera {
            camera.video.captured.end();
            camera.preview.feed.close();
        }
        if let Some(sharing) = &self.screen {
            sharing.end_capture();
        }
        let _ = self.events.send(Event::Call(None));
        let livekit = &self.joined.livekit;
        let (camera, screen) = (self.camera.take(), self.screen.take());
        future::join(
            async {
                if let Some(camera) = camera {
                    camera.video.stop(livekit).await;
                }
            },
            async {
                if let Some(sharing) = screen {
                    sharing.stop(livekit).await;
                }
            },
        )
        .await;
        if let Err(error) = self.joined.leave().await {
            let _ = self.events.send(Event::Failed(error));
        }
    }
}
