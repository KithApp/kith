use std::sync::Arc;

use gpui::{
    AnyElement, Context, ListAlignment, ListState, SharedString, Window, div, list, prelude::*, px,
    rgb,
};
use kith_core::{Error, InboxPage, InboxRequest, SearchHit, SearchHitKind};

use crate::{block_lists, errors, people, settings::Settings, theme, ui::choice};

use super::{
    ChatView,
    invites::Page,
    navigation::RailPlace,
    search::{ResultRow, Status},
};

const PADDING: f32 = 20.0;
const GAP: f32 = 4.0;
const ROW_INSET: f32 = 8.0;
const OVERDRAW: f32 = 400.0;
const LOAD_MORE_MARGIN: usize = 4;
const TABS: [(&str, bool); 2] = [("Mentions", true), ("All notifications", false)];

pub struct Inbox {
    id: u64,
    mentions_only: bool,
    rows: Vec<ResultRow>,
    list: ListState,
    status: Status,
    next: Option<Arc<str>>,
}

impl Inbox {
    pub fn new() -> Self {
        Self {
            id: 0,
            mentions_only: true,
            rows: Vec::new(),
            list: ListState::new(0, ListAlignment::Top, px(OVERDRAW)),
            status: Status::Ready,
            next: None,
        }
    }
}

impl ChatView {
    pub fn show_missed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.inbox.mentions_only = false;
        self.show_inbox(window, cx);
    }

    pub fn show_inbox(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.leave_pages();
        self.switch_place(RailPlace::Direct, false, window, cx);
        self.close_room();
        self.page = Some(Page::Inbox);
        let view = cx.weak_entity();
        self.inbox.list.set_scroll_handler(move |event, _, cx| {
            let end = event.visible_range.end;
            let _ = view.update(cx, |view, _| view.inbox_scrolled(end));
        });
        self.load_inbox(self.inbox.mentions_only, cx);
    }

    fn load_inbox(&mut self, mentions_only: bool, cx: &mut Context<Self>) {
        self.inbox.id += 1;
        self.inbox.mentions_only = mentions_only;
        self.inbox.rows.clear();
        self.inbox.list.reset(0);
        self.inbox.next = None;
        self.request_inbox();
        cx.notify();
    }

    fn request_inbox(&mut self) {
        self.inbox.status = Status::Loading;
        self.client.load_inbox(InboxRequest {
            id: self.inbox.id,
            mentions_only: self.inbox.mentions_only,
            from: self.inbox.next.take(),
        });
    }

    fn inbox_scrolled(&mut self, visible_end: usize) {
        if self.inbox.next.is_some()
            && matches!(self.inbox.status, Status::Ready)
            && visible_end + LOAD_MORE_MARGIN >= self.inbox.rows.len()
        {
            self.request_inbox();
        }
    }

    pub fn inbox_loaded(
        &mut self,
        id: u64,
        page: Result<InboxPage, Error>,
        cx: &mut Context<Self>,
    ) {
        if self.inbox.id != id {
            return;
        }
        cx.notify();
        let page = match page {
            Ok(page) => page,
            Err(error) => {
                self.inbox.status = Status::Failed(errors::sentence(&error));
                return;
            }
        };
        let clock_24h = cx.global::<Settings>().clock_24h;
        let start = self.inbox.rows.len();
        for entry in page.entries {
            if block_lists::person(&entry.sender_id, cx).is_some() {
                continue;
            }
            let room = self.rooms.iter().find(|room| room.id == entry.room_id);
            let room_name = room.map_or_else(
                || SharedString::from(entry.room_name.clone()),
                |room| people::room_name(room.direct_user.as_deref(), &room.name, cx),
            );
            let hit = SearchHit {
                room_id: entry.room_id,
                event_id: entry.event_id,
                sender_id: entry.sender_id,
                sender_name: entry.sender_name,
                sender_avatar: entry.sender_avatar,
                timestamp_ms: entry.timestamp_ms,
                text: entry.text,
                kind: SearchHitKind::Text,
            };
            self.inbox.rows.push(
                ResultRow::new(hit, room_name, &self.zone, clock_24h, &[])
                    .notified(!entry.read, entry.thread_id),
            );
        }
        self.inbox
            .list
            .splice(start..start, self.inbox.rows.len() - start);
        self.inbox.next = page.next;
        self.inbox.status = Status::Ready;
        if self.inbox.rows.is_empty() && self.inbox.next.is_some() {
            self.request_inbox();
        }
    }

    pub fn render_inbox(&self, cx: &mut Context<Self>) -> AnyElement {
        let inbox = &self.inbox;
        let message: Option<(SharedString, u32)> = match (&inbox.status, inbox.rows.is_empty()) {
            (Status::Failed(text), _) => Some((text.clone(), theme::ERROR)),
            (Status::Loading, _) => Some(("Loading".into(), theme::MUTED)),
            (Status::Ready, true) if inbox.mentions_only => Some((
                "Nobody mentioned you yet. Mentions from all rooms show up here.".into(),
                theme::MUTED,
            )),
            (Status::Ready, true) => Some(("No notifications yet.".into(), theme::MUTED)),
            (Status::Ready, false) => None,
        };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .flex()
                    .flex_none()
                    .gap(px(GAP))
                    .px(px(PADDING))
                    .pt(px(PADDING))
                    .pb(px(ROW_INSET))
                    .children(TABS.map(|(label, mentions_only)| {
                        choice(label, label, inbox.mentions_only == mentions_only).on_click(
                            cx.listener(move |this, _, _, cx| this.load_inbox(mentions_only, cx)),
                        )
                    })),
            )
            .child(
                list(
                    inbox.list.clone(),
                    cx.processor(
                        |this, index: usize, _, cx| match this.inbox.rows.get(index) {
                            Some(row) => this.render_result_row(row, index, cx),
                            None => div().into_any_element(),
                        },
                    ),
                )
                .flex_1()
                .min_h_0()
                .px(px(ROW_INSET)),
            )
            .children(message.map(|(text, color)| {
                div()
                    .when(!inbox.rows.is_empty(), |this| this.flex_none())
                    .when(inbox.rows.is_empty(), |this| this.h_full())
                    .px(px(PADDING))
                    .py(px(ROW_INSET))
                    .text_color(rgb(color))
                    .child(text)
            }))
            .into_any_element()
    }
}
