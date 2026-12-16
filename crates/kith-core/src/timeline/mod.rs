mod edits;
mod reading;
mod sending;

use std::{future::Future, pin::pin, sync::Arc};

use futures_util::{Stream, future};
use matrix_sdk::{
    Room,
    event_handler::EventHandlerDropGuard,
    ruma::{
        EventId, OwnedEventId, OwnedUserId,
        events::{AnySyncTimelineEvent, StateEventType},
        room_version_rules::RoomVersionRules,
    },
};
use matrix_sdk_ui::{
    eyeball_im::VectorDiff,
    timeline::{
        RoomExt, Timeline, TimelineEventFocusThreadMode, TimelineEventItemId, TimelineFocus,
        TimelineItem as SdkTimelineItem, default_event_filter,
    },
};
use tokio::{
    sync::{Notify, mpsc::UnboundedSender, watch},
    task::JoinHandle,
};

use crate::{
    Error, Event, ListChange, MessageCommand, MessageId, TimelineItem,
    emoji::PackLoader,
    members::SyncedMembers,
    message_command,
    outbox::Outbox,
    pins::{self, Pins},
    read_marker, steady,
    threads::{self, ThreadCommand, Threads},
    timeline_item,
};

pub(crate) use edits::find;
pub use reading::Reading;
pub(crate) use reading::send_receipts;
use reading::{fetch_members_once, forward_typing, receipt_tracking};
pub(crate) use sending::{send_message, upload};

pub(crate) const SEND_ACTION: &str = "send the message";
pub(crate) const UPLOAD_ACTION: &str = "upload the file";
const HISTORY_PAGE_EVENTS: u16 = 50;
const CONTEXT_EVENTS: u16 = 30;

pub(crate) struct OpenRoom {
    reading: watch::Sender<Reading>,
    pub room_id: Arc<str>,
    pub event_id: Option<Arc<str>>,
    timeline: Arc<Timeline>,
    packs: PackLoader,
    forward_task: JoinHandle<()>,
    typing_task: JoinHandle<()>,
    _typing_guard: EventHandlerDropGuard,
    pins: Pins,
    threads: Threads,
    outbox: Outbox,
}

impl OpenRoom {
    pub async fn open(
        room: &Room,
        room_id: Arc<str>,
        event_id: Option<Arc<str>>,
        packs: PackLoader,
        synced_members: SyncedMembers,
        events: &UnboundedSender<Event>,
    ) -> Result<Self, Error> {
        let focus = match event_id.as_deref() {
            Some(event_id) => TimelineFocus::Event {
                target: EventId::parse(event_id)
                    .map_err(|error| Error::matrix("open the message")(&error))?,
                num_context_events: CONTEXT_EVENTS,
                thread_mode: TimelineEventFocusThreadMode::Automatic {
                    hide_threaded_events: true,
                },
            },
            None => TimelineFocus::Live {
                hide_threaded_events: true,
            },
        };
        let timeline = Arc::new(
            room.timeline_builder()
                .with_focus(focus)
                .track_read_marker_and_receipts(receipt_tracking(room))
                .event_filter(shows_event)
                .build()
                .await
                .map_err(|error| Error::matrix("open the room")(&error))?,
        );
        let own_user = room.own_user_id().to_owned();
        let (initial, stream) = timeline.subscribe().await;
        let _ = events.send(Event::TimelineFocus {
            room_id: room_id.clone(),
            event_id: event_id.clone(),
        });
        let items: Vec<TimelineItem> = initial
            .iter()
            .map(|item| timeline_item::convert(item, &own_user))
            .collect();
        let shown = steady::keys(&items);
        let enough = event_id.is_none() && items.len() >= usize::from(HISTORY_PAGE_EVENTS);
        let _ = events.send(Event::Timeline {
            room_id: room_id.clone(),
            changes: vec![ListChange::Reset(items)],
        });
        read_marker::send_unread_start(room, room_id.clone(), events).await;
        let pins = Pins::watch(room, room_id.clone(), events);
        let (typing_guard, typing) = room.subscribe_to_typing_notifications();
        let typing_task = tokio::spawn(forward_typing(
            room.clone(),
            room_id.clone(),
            typing,
            events.clone(),
        ));
        let reading = watch::Sender::new(if event_id.is_some() {
            Reading::Paused
        } else {
            Reading::Newest
        });
        let forward_task = tokio::spawn(forward(
            timeline.clone(),
            synced_members,
            room_id.clone(),
            (own_user, shown),
            stream,
            events.clone(),
            reading.subscribe(),
        ));
        if enough {
            let _ = events.send(Event::HistoryLoaded {
                room_id: room_id.clone(),
                reached_start: false,
            });
        } else {
            load_history(timeline.clone(), room_id.clone(), events.clone());
        }
        let outbox = Outbox::new();
        Ok(Self {
            reading,
            event_id,
            room_id,
            timeline,
            packs,
            forward_task,
            typing_task,
            _typing_guard: typing_guard,
            pins,
            threads: Threads::new(outbox.clone()),
            outbox,
        })
    }

    pub fn thread(&self, command: ThreadCommand, events: &UnboundedSender<Event>) {
        self.threads.handle(
            self.timeline.room(),
            &self.room_id,
            &self.packs,
            command,
            &self.reading,
            events,
        );
    }

    pub fn show_pins(&self, show: bool, events: &UnboundedSender<Event>) {
        self.pins
            .show(self.timeline.room(), self.room_id.clone(), show, events);
    }

    pub fn pin(&self, id: MessageId, pinned: bool, events: &UnboundedSender<Event>) {
        let Some(event_id) = event_id(id) else {
            return;
        };
        pins::pin(self.timeline.room().clone(), event_id, pinned, events);
    }

    pub fn load_newer(&self, events: &UnboundedSender<Event>) {
        let (timeline, events) = (self.timeline.clone(), events.clone());
        let room_id = self.room_id.clone();
        tokio::spawn(async move {
            let reached_end = match timeline.paginate_forwards(HISTORY_PAGE_EVENTS).await {
                Ok(reached_end) => reached_end,
                Err(error) => {
                    let _ =
                        events.send(Event::Failed(Error::matrix("load newer messages")(&error)));
                    false
                }
            };
            let _ = events.send(Event::NewerLoaded {
                room_id,
                reached_end,
            });
        });
    }

    pub fn load_older(&self, events: &UnboundedSender<Event>) {
        load_history(self.timeline.clone(), self.room_id.clone(), events.clone());
    }

    pub fn message(&self, command: MessageCommand, events: &UnboundedSender<Event>) {
        let thread = self.threads.timeline();
        let (timeline, events) = (self.timeline.clone(), events.clone());
        tokio::spawn(async move {
            let timeline = match command.message() {
                Some(id) => threads::owner(timeline, thread, id).await,
                None => timeline,
            };
            if let Err(error) = message_command::run(timeline, command, &events).await {
                let _ = events.send(Event::Failed(error));
            }
        });
    }

    fn spawn<F, E>(
        &self,
        action: &'static str,
        events: &UnboundedSender<Event>,
        work: impl FnOnce(Arc<Timeline>) -> F,
    ) where
        F: Future<Output = Result<(), E>> + Send + 'static,
        E: std::error::Error + 'static,
    {
        spawn(work(self.timeline.clone()), action, events);
    }
}

pub(crate) fn spawn<F, E>(future: F, action: &'static str, events: &UnboundedSender<Event>)
where
    F: Future<Output = Result<(), E>> + Send + 'static,
    E: std::error::Error + 'static,
{
    tokio::spawn(report(future, action, events.clone()));
}

pub(crate) async fn report<F, E>(future: F, action: &'static str, events: UnboundedSender<Event>)
where
    F: Future<Output = Result<(), E>>,
    E: std::error::Error + 'static,
{
    if let Err(error) = future.await {
        let _ = events.send(Event::Failed(Error::matrix(action)(&error)));
    }
}

impl Drop for OpenRoom {
    fn drop(&mut self) {
        self.forward_task.abort();
        self.typing_task.abort();
    }
}

fn shows_event(event: &AnySyncTimelineEvent, rules: &RoomVersionRules) -> bool {
    let shown = match event {
        AnySyncTimelineEvent::State(state) => matches!(
            state.event_type(),
            StateEventType::RoomMember
                | StateEventType::RoomName
                | StateEventType::RoomTopic
                | StateEventType::RoomAvatar
                | StateEventType::RoomEncryption
                | StateEventType::RoomPinnedEvents
                | StateEventType::RoomCreate
                | StateEventType::RoomPowerLevels
                | StateEventType::RoomJoinRules
                | StateEventType::RoomHistoryVisibility
                | StateEventType::RoomCanonicalAlias
                | StateEventType::RoomGuestAccess
                | StateEventType::RoomServerAcl
                | StateEventType::RoomTombstone
        ),
        AnySyncTimelineEvent::MessageLike(_) => true,
    };
    shown && default_event_filter(event, rules)
}

fn event_id(id: MessageId) -> Option<OwnedEventId> {
    match id.0 {
        TimelineEventItemId::EventId(event_id) => Some(event_id),
        TimelineEventItemId::TransactionId(_) => None,
    }
}

fn load_history(timeline: Arc<Timeline>, room_id: Arc<str>, events: UnboundedSender<Event>) {
    tokio::spawn(async move {
        let reached_start = match timeline.paginate_backwards(HISTORY_PAGE_EVENTS).await {
            Ok(reached_start) => reached_start,
            Err(error) => {
                let _ = events.send(Event::Failed(Error::matrix("load older messages")(&error)));
                false
            }
        };
        let _ = events.send(Event::HistoryLoaded {
            room_id,
            reached_start,
        });
    });
}

async fn forward(
    timeline: Arc<Timeline>,
    synced_members: SyncedMembers,
    room_id: Arc<str>,
    (own_user, shown): (OwnedUserId, Vec<u64>),
    stream: impl Stream<Item = Vec<VectorDiff<Arc<SdkTimelineItem>>>>,
    events: UnboundedSender<Event>,
    reading: watch::Receiver<Reading>,
) {
    let read = Notify::new();
    let send = |changes| {
        let room_id = room_id.clone();
        events.send(Event::Timeline { room_id, changes }).is_ok()
    };
    let diffs = steady::forward(&timeline, own_user, stream, &read, shown, send);
    let loaded = future::join(fetch_members_once(&timeline, &synced_members), diffs);
    future::select(pin!(send_receipts(&timeline, &read, reading)), pin!(loaded)).await;
}
