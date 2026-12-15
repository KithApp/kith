use std::{path::PathBuf, sync::Arc};

use gpui::{
    AnyElement, BorrowAppContext, Context, Pixels, Point, SharedString, Window, div, prelude::*,
    px, rgb,
};
use kith_core::{Transfer, TransferCommand};

use crate::{
    avatar::Avatar,
    icons, people,
    settings::Settings,
    theme,
    transfers::{self, Person, Transfers},
    ui::{ButtonKind, button},
};

use super::{
    ChatView,
    invites::Page,
    menu::{Entry, Item, MenuAction},
    navigation::RailPlace,
    timeline::{self, Row},
};

const PADDING: f32 = 20.0;
const BAR_PADDING: f32 = 18.0;
const THIS_DEVICE: &str = "This device";
const OTHER_DEVICE: &str = "Your other device";
const EMPTY: &str = "Files you send here go straight to your other device.";

impl ChatView {
    pub fn transfer(&self, command: TransferCommand) {
        self.client.transfer(command);
    }

    pub fn transfers_changed(&mut self, cx: &mut Context<Self>) {
        let shape = cx.global::<Transfers>().shape();
        if shape != self.transfers_shape {
            self.transfers_shape = shape;
            self.offers = self
                .rooms
                .iter()
                .filter(|room| {
                    let user_id = room.direct_user.as_deref();
                    user_id.is_some_and(|user_id| cx.global::<Transfers>().waits(user_id))
                })
                .map(|room| room.id.clone())
                .collect();
            self.rebuild_navigation();
            if let Some(room) = self
                .open_room
                .as_ref()
                .filter(|room| self.offers.contains(&room.id))
            {
                let room_id = room.id.clone();
                self.call
                    .update(cx, |call, cx| call.show_chat(&room_id, cx));
            }
            self.list_state.remeasure();
        }
        cx.notify();
    }

    pub(super) fn transfers_after(
        &self,
        rows: &[Row],
        index: usize,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let Some(user_id) = self
            .open_room
            .as_ref()
            .and_then(|room| room.direct_user.clone())
        else {
            return Vec::new();
        };
        let Some(sent) = timeline::sent_at(&rows[index]) else {
            return Vec::new();
        };
        let first = rows[..index]
            .iter()
            .all(|row| timeline::sent_at(row).is_none());
        let from = if first && self.reached_start { 0 } else { sent };
        let next = rows[index + 1..].iter().find_map(timeline::sent_at);
        let found = cx
            .global::<Transfers>()
            .between(&user_id, from, next.unwrap_or(u64::MAX));
        self.render_transfers(&found, cx)
    }

    pub(super) fn all_transfers(&self, user_id: &str, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let found: Vec<Transfer> = cx.global::<Transfers>().with(user_id).cloned().collect();
        self.render_transfers(&found, cx)
    }

    fn render_transfers(&self, found: &[Transfer], cx: &mut Context<Self>) -> Vec<AnyElement> {
        let clock_24h = cx.global::<Settings>().clock_24h;
        found
            .iter()
            .map(|transfer| {
                let (own, other) = self.people_of(transfer, cx);
                let sender = if transfer.incoming { &other } else { &own };
                let time = timeline::time_label(transfer.at_ms, &self.zone, clock_24h);
                transfers::render(transfer, sender, &other.name, time, cx)
            })
            .collect()
    }

    fn people_of(&self, transfer: &Transfer, cx: &Context<Self>) -> (Person, Person) {
        let to_self = transfers::is_own(&transfer.user_id, cx);
        let person = |name: SharedString, avatar: Avatar, user_id: &str| Person {
            name,
            avatar,
            color: theme::sender_color(user_id),
        };
        let own_name = if to_self {
            THIS_DEVICE.into()
        } else {
            self.display_name.clone()
        };
        let own = person(own_name, self.profile.clone(), &self.user_id);
        let other = if to_self {
            person(OTHER_DEVICE.into(), self.profile.clone(), &self.user_id)
        } else {
            let user_id = &transfer.user_id;
            let room = self
                .rooms
                .iter()
                .find(|room| room.direct_user.as_ref() == Some(user_id));
            let known = room.map_or_else(
                || people::local_part(user_id),
                |room| SharedString::from(room.name.clone()),
            );
            let picture = room.and_then(|room| room.avatar.clone());
            person(
                people::name(user_id, known, cx),
                Avatar::new(user_id, picture),
                user_id,
            )
        };
        (own, other)
    }

    pub fn show_devices(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.switch_place(RailPlace::Direct, false, window, cx);
        self.close_room();
        self.page = Some(Page::Devices);
        cx.notify();
    }

    pub fn send_to_devices(&self, paths: &[PathBuf], cx: &Context<Self>) {
        for path in paths {
            if let Some(user_id) = people::own_id(cx) {
                let path = path.clone();
                self.transfer(TransferCommand::Send { user_id, path });
            }
        }
    }

    pub(super) fn render_devices(&self, cx: &mut Context<Self>) -> AnyElement {
        let own_id: Arc<str> = people::own_id(cx).unwrap_or_default();
        let rows = self.all_transfers(&own_id, cx);
        let empty = rows.is_empty();
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .id("my-devices")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .justify_end()
                    .pb(px(PADDING))
                    .overflow_y_scroll()
                    .when(empty, |this| {
                        this.items_center().justify_center().child(
                            div()
                                .text_color(rgb(theme::MUTED))
                                .px(px(PADDING))
                                .child(EMPTY),
                        )
                    })
                    .children(rows),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .px(px(PADDING))
                    .py(px(BAR_PADDING))
                    .child(
                        button("send-to-devices", "Send a file", ButtonKind::Primary).on_click(
                            cx.listener(move |this, _, _, cx| {
                                transfers::send(this.client.clone(), own_id.clone(), cx);
                            }),
                        ),
                    ),
            )
            .into_any_element()
    }

    pub fn open_transfer_menu(
        &mut self,
        id: Arc<str>,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let item = Item::new(
            icons::DELETE,
            "Remove from this device",
            MenuAction::ForgetTransfer(id),
        );
        self.open_menu(position, vec![Entry::Item(item)], window, cx);
    }

    pub(super) fn forget_transfer(&mut self, id: Arc<str>, cx: &mut Context<Self>) {
        cx.update_global::<Transfers, _>(|transfers, _| transfers.forget(&id));
        self.transfer(TransferCommand::Forget(id));
    }

    pub(super) fn room_transfers(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let user_id = self
            .open_room
            .as_ref()
            .and_then(|room| room.direct_user.clone());
        match user_id {
            Some(user_id) => self.all_transfers(&user_id, cx),
            None => Vec::new(),
        }
    }
}
