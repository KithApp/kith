use std::{borrow::Cow, sync::Arc};

use gpui::{Context, SharedString, Window};
use kith_core::{Channel, ExploreCommand, ListChange, RoomSummary, SpaceSummary};
use rustc_hash::FxHashMap;

use super::{
    ChatView,
    navigation::{self, Navigation, SidebarRow},
};

impl ChatView {
    pub fn apply_rooms(
        &mut self,
        changes: Vec<ListChange<RoomSummary>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for change in changes {
            change.apply(&mut self.rooms);
        }
        self.adopt_category_rooms(false);
        self.rebuild_navigation();
        self.explore_rooms_changed();
        self.watch_presence(cx);
        if let Some(open) = &mut self.open_room
            && let Some(fresh) = self.rooms.iter().find(|room| room.id == open.id)
        {
            if fresh.name != open.name {
                let name = crate::people::room_name(fresh.direct_user.as_deref(), &fresh.name, cx);
                self.composer.update(cx, |composer, cx| {
                    composer.set_placeholder(format!("Message {name}"), cx)
                });
            }
            *open = fresh.clone();
        }
        if let Some(pending) = self.pending_open.clone()
            && self
                .rooms
                .iter()
                .any(|room| room.id == pending && !room.invited)
        {
            self.pending_open = None;
            self.open_joined(pending, window, cx);
        }
        cx.notify();
    }

    pub fn apply_spaces(&mut self, spaces: Vec<SpaceSummary>, cx: &mut Context<Self>) {
        self.raw_spaces = spaces;
        self.adopt_category_rooms(true);
        match &self.selected_space {
            Some(selected) if self.spaces.iter().any(|space| &space.id == selected) => {
                self.client.load_channels(selected.clone());
            }
            Some(_) => {
                self.selected_space = None;
                self.channels.clear();
                self.sorting = None;
            }
            None => {}
        }
        self.rebuild_navigation();
        cx.notify();
    }

    pub fn apply_channels(
        &mut self,
        space_id: &str,
        channels: Vec<Channel>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.selected_space.as_deref() != Some(space_id) {
            return;
        }
        self.channels_loaded = true;
        if self.channels == channels && !self.open_on_load {
            cx.notify();
            return;
        }
        self.channels = channels;
        self.sorting = None;
        self.rebuild_navigation();
        if self.open_on_load {
            self.open_remembered(window, cx);
        }
        if self.open_on_load {
            self.close_room();
        }
        cx.notify();
    }

    pub fn rooms_loaded(&mut self, cx: &mut Context<Self>) {
        self.rooms_loaded = true;
        cx.notify();
    }

    pub fn is_loading_rooms(&self) -> bool {
        self.navigation.sidebar.is_empty()
            && match self.selected_space {
                Some(_) => !self.channels_loaded,
                None => !self.rooms_loaded,
            }
    }

    pub fn select_space(
        &mut self,
        space: Option<Arc<str>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.leave_pages() {
            cx.notify();
        }
        self.switch_space(space, true, window, cx);
    }

    pub fn switch_space(
        &mut self,
        space: Option<Arc<str>>,
        open_last: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.selected_space == space {
            return;
        }
        self.channels.clear();
        self.channels_loaded = space.is_none();
        if let Some(space) = &space {
            self.client.load_channels(space.clone());
        }
        self.selected_space = space;
        self.rebuild_navigation();
        self.watch_presence(cx);
        self.open_on_load = open_last;
        if open_last {
            self.open_remembered(window, cx);
        }
        cx.notify();
    }

    pub fn open_remembered(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let remembered = self.last_rooms.get(&self.selected_space).cloned();
        let joined = |id: &Arc<str>| {
            self.rooms
                .iter()
                .any(|room| &room.id == id && !room.invited)
        };
        let target = remembered.filter(|id| joined(id)).or_else(|| {
            self.navigation.sidebar.iter().find_map(|row| match row {
                SidebarRow::Room(room) if room.joined => Some(room.id.clone()),
                _ => None,
            })
        });
        if let Some(target) = target {
            self.open_on_load = false;
            self.open(&target, window, cx);
        }
    }

    pub fn step_space(&mut self, step: isize, window: &mut Window, cx: &mut Context<Self>) {
        let rail = &self.navigation.rail;
        let current = rail
            .iter()
            .position(|item| item.id == self.selected_space)
            .unwrap_or(0);
        let index = (current as isize + step).rem_euclid(rail.len() as isize) as usize;
        let space = rail[index].id.clone();
        self.select_space(space, window, cx);
    }

    pub fn space_title(&self) -> SharedString {
        self.selected_space
            .as_ref()
            .and_then(|selected| self.spaces.iter().find(|space| &space.id == selected))
            .map_or_else(
                || "Direct messages".into(),
                |space| space.name.clone().into(),
            )
    }

    pub fn thread_mentions_changed(
        &mut self,
        mentions: Arc<FxHashMap<Arc<str>, u32>>,
        cx: &mut Context<Self>,
    ) {
        self.thread_mentions = mentions;
        self.rebuild_navigation();
        cx.notify();
    }

    pub fn navigation_of(&self, channels: &[Channel]) -> Navigation {
        let mut counted = with_threads(&self.rooms, &self.thread_mentions);
        if !self.policies.lists.is_empty() {
            let lists = &self.policies.lists;
            counted
                .to_mut()
                .retain(|room| !lists.iter().any(|list| list.room_id == room.id));
        }
        let mut navigation = Navigation::build(
            &counted,
            &self.spaces,
            channels,
            self.selected_space.as_ref(),
            self.show_unjoined_channels,
            &self.notification_rules,
            &self.space_names,
        );
        let open = self.open_room.as_ref().map(|room| &room.id);
        navigation.mark_offers(&self.offers, open);
        if self.hide_muted_rooms {
            navigation::hide_muted(&mut navigation.sidebar);
        }
        navigation
    }

    pub fn rebuild_navigation(&mut self) {
        self.navigation = self.navigation_of(&self.channels);
        let scroll = self.sidebar_list.logical_scroll_top();
        self.sidebar_list.reset(self.navigation.sidebar.len());
        self.sidebar_list.scroll_to(scroll);
        self.arrange_sorted();
        for parent in std::mem::take(&mut self.navigation.unnamed) {
            self.space_names.insert(parent.id.clone(), None);
            self.client.explore(ExploreCommand::SpaceName {
                id: parent.id,
                via: parent.via,
            });
        }
    }
}

pub fn with_threads<'a>(
    rooms: &'a [RoomSummary],
    mentions: &FxHashMap<Arc<str>, u32>,
) -> Cow<'a, [RoomSummary]> {
    if mentions.values().all(|count| *count == 0) {
        return Cow::Borrowed(rooms);
    }
    let mut rooms = rooms.to_vec();
    for room in &mut rooms {
        let added = mentions.get(&room.id).copied().unwrap_or(0);
        room.unread_mentions = room.unread_mentions.saturating_add(added);
    }
    Cow::Owned(rooms)
}
