use std::{
    pin::pin,
    sync::{Arc, Mutex},
};

use futures_util::{StreamExt, future, stream};
use matrix_sdk::{
    Room,
    ruma::{
        OwnedEventId,
        events::{StateEventType, room::power_levels::SyncRoomPowerLevelsEvent},
    },
};
use matrix_sdk_ui::timeline::{RoomExt, TimelineFocus};
use tokio::{
    sync::mpsc::{self, UnboundedSender},
    task::JoinHandle,
};

use crate::{Error, Event, ListChange, timeline_item};

const LOAD_ACTION: &str = "load the pinned messages";
const PIN_ACTION: &str = "pin the message";
const UNPIN_ACTION: &str = "unpin the message";

pub(crate) struct Pins {
    watch: JoinHandle<()>,
    panel: Mutex<Option<JoinHandle<()>>>,
}

impl Pins {
    pub fn watch(room: &Room, room_id: Arc<str>, events: &UnboundedSender<Event>) -> Self {
        Self {
            watch: tokio::spawn(watch(room.clone(), room_id, events.clone())),
            panel: Mutex::default(),
        }
    }

    pub fn show(
        &self,
        room: &Room,
        room_id: Arc<str>,
        show: bool,
        events: &UnboundedSender<Event>,
    ) {
        let mut panel = self.panel.lock().expect("pins lock is not poisoned");
        if let Some(task) = panel.take() {
            task.abort();
        }
        if show {
            *panel = Some(tokio::spawn(forward(room.clone(), room_id, events.clone())));
        }
    }
}

impl Drop for Pins {
    fn drop(&mut self) {
        self.watch.abort();
        if let Ok(panel) = self.panel.get_mut()
            && let Some(task) = panel.take()
        {
            task.abort();
        }
    }
}

pub(crate) fn pin(
    room: Room,
    event_id: OwnedEventId,
    pinned: bool,
    events: &UnboundedSender<Event>,
) {
    let events = events.clone();
    tokio::spawn(async move {
        let (result, action) = if pinned {
            (room.pin_event(&event_id).await, PIN_ACTION)
        } else {
            (room.unpin_event(&event_id).await, UNPIN_ACTION)
        };
        if let Err(error) = result {
            let _ = events.send(Event::Failed(Error::matrix(action)(&error)));
        }
    });
}

async fn watch(room: Room, room_id: Arc<str>, events: UnboundedSender<Event>) {
    let own_user = room.own_user_id().to_owned();
    let (changed, mut levels) = mpsc::unbounded_channel();
    let handler = room.add_event_handler(move |_: SyncRoomPowerLevelsEvent| {
        let _ = changed.send(());
        async {}
    });
    let _guard = room.client().event_handler_drop_guard(handler);
    let current = room.pinned_event_ids().unwrap_or_default();
    let mut updates =
        pin!(stream::once(future::ready(current)).chain(room.pinned_event_ids_stream()));
    let mut event_ids = Vec::new();
    let mut last = None;
    loop {
        tokio::select! {
            update = updates.next() => match update {
                Some(update) => event_ids = update,
                None => return,
            },
            _ = levels.recv() => {}
        }
        let can_pin = room.power_levels().await.is_ok_and(|levels| {
            levels.user_can_send_state(&own_user, StateEventType::RoomPinnedEvents)
        });
        let current = Some((event_ids.clone(), can_pin));
        if last == current {
            continue;
        }
        last = current;
        let event = Event::Pins {
            room_id: room_id.clone(),
            event_ids: event_ids
                .iter()
                .map(|event_id| Arc::from(event_id.as_str()))
                .collect(),
            can_pin,
        };
        if events.send(event).is_err() {
            return;
        }
    }
}

async fn forward(room: Room, room_id: Arc<str>, events: UnboundedSender<Event>) {
    let timeline = match room
        .timeline_builder()
        .with_focus(TimelineFocus::PinnedEvents)
        .build()
        .await
    {
        Ok(timeline) => timeline,
        Err(error) => {
            let _ = events.send(Event::Failed(Error::matrix(LOAD_ACTION)(&error)));
            return;
        }
    };
    let own_user = room.own_user_id().to_owned();
    let (initial, updates) = timeline.subscribe().await;
    let reset = ListChange::Reset(
        initial
            .iter()
            .map(|item| timeline_item::convert(item, &own_user))
            .collect(),
    );
    if events
        .send(Event::PinnedTimeline {
            room_id: room_id.clone(),
            changes: vec![reset],
        })
        .is_err()
    {
        return;
    }
    let mut updates = pin!(updates);
    while let Some(diffs) = updates.next().await {
        let changes = diffs
            .into_iter()
            .map(|diff| {
                ListChange::from_diff(diff, |item| timeline_item::convert(&item, &own_user))
            })
            .collect();
        let room_id = room_id.clone();
        if events
            .send(Event::PinnedTimeline { room_id, changes })
            .is_err()
        {
            return;
        }
    }
}
