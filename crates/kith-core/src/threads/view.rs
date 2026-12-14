use std::{pin::pin, sync::Arc};

use futures_util::future;
use matrix_sdk::{Room, ruma::OwnedEventId};
use matrix_sdk_ui::timeline::{RoomExt, Timeline, TimelineFocus, TimelineReadReceiptTracking};
use tokio::{
    sync::{Notify, mpsc::UnboundedSender, watch},
    task::JoinHandle,
};

use crate::{Error, Event, ListChange, Reading, TimelineItem, steady, timeline, timeline_item};

use super::{ThreadEvent, ThreadTimeline};

const HISTORY_PAGE_EVENTS: u16 = 50;
const OPEN_ACTION: &str = "open the thread";

pub(super) struct OpenThread {
    pub root_id: Arc<str>,
    pub timeline: ThreadTimeline,
    task: JoinHandle<()>,
}

impl OpenThread {
    pub fn open(
        room: &Room,
        root_id: Arc<str>,
        reading: watch::Receiver<Reading>,
        events: &UnboundedSender<Event>,
    ) -> Option<Self> {
        let thread_id = match OwnedEventId::try_from(&*root_id) {
            Ok(thread_id) => thread_id,
            Err(error) => {
                let _ = events.send(Event::Failed(Error::matrix(OPEN_ACTION)(&error)));
                return None;
            }
        };
        let (sender, timeline) = watch::channel(None);
        let task = tokio::spawn(run(
            room.clone(),
            thread_id,
            root_id.clone(),
            sender,
            reading,
            events.clone(),
        ));
        Some(Self {
            root_id,
            timeline,
            task,
        })
    }

    pub fn load_older(&self, events: &UnboundedSender<Event>) {
        tokio::spawn(load_older(
            self.timeline.clone(),
            self.root_id.clone(),
            events.clone(),
        ));
    }
}

impl Drop for OpenThread {
    fn drop(&mut self) {
        self.task.abort();
    }
}

pub(super) async fn ready(mut timeline: ThreadTimeline) -> Option<Arc<Timeline>> {
    timeline.wait_for(Option::is_some).await.ok()?.clone()
}

async fn run(
    room: Room,
    thread_id: OwnedEventId,
    root_id: Arc<str>,
    sender: watch::Sender<Option<Arc<Timeline>>>,
    reading: watch::Receiver<Reading>,
    events: UnboundedSender<Event>,
) {
    let built = room
        .timeline_builder()
        .with_focus(TimelineFocus::Thread { thread_id })
        .track_read_marker_and_receipts(TimelineReadReceiptTracking::MessageLikeEvents)
        .build()
        .await;
    let timeline = match built {
        Ok(timeline) => Arc::new(timeline),
        Err(error) => {
            let _ = events.send(Event::Failed(Error::matrix(OPEN_ACTION)(&error)));
            return;
        }
    };
    let own_user = room.own_user_id().to_owned();
    let (initial, stream) = timeline.subscribe().await;
    let items: Vec<TimelineItem> = initial
        .iter()
        .map(|item| timeline_item::convert(item, &own_user))
        .collect();
    let shown = steady::keys(&items);
    if !send(&events, &root_id, vec![ListChange::Reset(items)]) {
        return;
    }
    sender.send_replace(Some(timeline.clone()));
    let read = Notify::new();
    let loaded = load_older(sender.subscribe(), root_id.clone(), events.clone());
    read.notify_one();
    let diffs = future::join(
        loaded,
        steady::forward(&timeline, own_user, stream, &read, shown, |changes| {
            send(&events, &root_id, changes)
        }),
    );
    let receipts = timeline::send_receipts(&timeline, &read, reading);
    future::select(pin!(receipts), pin!(diffs)).await;
}

async fn load_older(timeline: ThreadTimeline, root_id: Arc<str>, events: UnboundedSender<Event>) {
    let Some(timeline) = ready(timeline).await else {
        return;
    };
    let reached_start = match timeline.paginate_backwards(HISTORY_PAGE_EVENTS).await {
        Ok(reached_start) => reached_start,
        Err(error) => {
            let _ = events.send(Event::Failed(Error::matrix("load older replies")(&error)));
            false
        }
    };
    let _ = events.send(Event::Thread(ThreadEvent::HistoryLoaded {
        root_id,
        reached_start,
    }));
}

fn send(
    events: &UnboundedSender<Event>,
    root_id: &Arc<str>,
    changes: Vec<ListChange<TimelineItem>>,
) -> bool {
    events
        .send(Event::Thread(ThreadEvent::Timeline {
            root_id: root_id.clone(),
            changes,
        }))
        .is_ok()
}
