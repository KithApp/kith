use gpui::{AnyElement, Context, FontWeight, SharedString, div, prelude::*, px, rgb};
use kith_core::{EmojiCommand, ManagedPack, MediaRef, PackEdit, PackRef, PackUsage};

use crate::{
    emoji::render_image,
    icons, theme,
    ui::{ButtonKind, tooltip},
};

use super::{Confirm, EmojiManager, GAP, PADDING, View, button};

const LIST_WIDTH: f32 = 200.0;
const LIST_AVATAR: f32 = 24.0;
const HEADER_AVATAR: f32 = 40.0;
const ROW_PADDING: f32 = 6.0;

impl EmojiManager {
    pub(super) fn render_list(&self, cx: &mut Context<Self>) -> AnyElement {
        let can_create = self
            .library
            .as_ref()
            .is_some_and(|library| !library.rooms.is_empty());
        let rows: Vec<AnyElement> = self
            .library_packs()
            .iter()
            .enumerate()
            .map(|(index, pack)| self.render_list_row(index, pack, cx))
            .collect();
        div()
            .w(px(LIST_WIDTH))
            .flex_none()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("emoji-pack-rows")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .py(px(GAP / 2.0))
                    .children(rows),
            )
            .when(can_create, |this| {
                this.child(div().flex_none().pt(px(GAP)).child(button(
                    "emoji-new-pack",
                    "New pack",
                    ButtonKind::Plain,
                    true,
                    cx,
                    |this, window, cx| {
                        this.view = View::Create;
                        this.create_room = 0;
                        this.status = None;
                        this.start_naming("", window, cx);
                    },
                )))
            })
            .into_any_element()
    }

    fn render_list_row(
        &self,
        index: usize,
        pack: &ManagedPack,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let selected = Some(&pack.pack) == self.pack.as_ref() && !matches!(self.view, View::Create);
        let target = pack.pack.clone();
        div()
            .id(("emoji-pack", index))
            .flex()
            .items_center()
            .gap(px(GAP))
            .px(px(GAP))
            .py(px(ROW_PADDING))
            .rounded(px(theme::RADIUS))
            .when(selected, |this| this.bg(rgb(theme::SELECTED)))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(theme::FIELD)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.view = View::Grid;
                this.status = None;
                this.show_pack(Some(target.clone()));
                cx.notify();
            }))
            .child(pack_avatar(pack.avatar.as_ref(), LIST_AVATAR, cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .text_color(rgb(if selected {
                                theme::TEXT_BRIGHT
                            } else {
                                theme::TEXT_SECONDARY
                            }))
                            .child(pack_name(pack)),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(theme::SMALL_TEXT_SIZE))
                            .text_color(rgb(theme::MUTED))
                            .child(format!("{} emoji", pack.entries.len())),
                    ),
            )
            .when(!pack.editable, |this| {
                this.child(
                    div()
                        .flex_none()
                        .text_color(rgb(theme::DIM))
                        .child(icons::LOCK),
                )
            })
            .into_any_element()
    }

    pub(super) fn render_pack(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(pack) = self.current() else {
            return div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_color(rgb(theme::MUTED))
                .child("No emoji packs here yet.")
                .into_any_element();
        };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(self.render_header(pack, cx))
            .child(self.render_toolbar(pack, cx))
            .child(self.render_grid(pack, cx))
            .children(self.render_editor(pack, cx))
            .into_any_element()
    }

    fn render_header(&self, pack: &ManagedPack, cx: &mut Context<Self>) -> AnyElement {
        let editable = pack.editable;
        let avatar = div()
            .id("emoji-pack-avatar")
            .flex_none()
            .child(pack_avatar(pack.avatar.as_ref(), HEADER_AVATAR, cx))
            .when(editable, |this| {
                this.cursor_pointer()
                    .tooltip(tooltip("Change picture"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.pick_image(
                            |this, path, cx| this.edit(vec![PackEdit::SetAvatar(path)], cx),
                            cx,
                        )
                    }))
            });
        let title = if self.renaming {
            div()
                .flex()
                .items_center()
                .gap(px(GAP))
                .child(div().flex_1().min_w_0().child(self.name.clone()))
                .child(button(
                    "emoji-name-save",
                    "Save",
                    ButtonKind::Primary,
                    true,
                    cx,
                    |this, _, cx| this.submit_name(cx),
                ))
                .child(button(
                    "emoji-name-cancel",
                    "Cancel",
                    ButtonKind::Plain,
                    true,
                    cx,
                    |this, _, cx| {
                        this.renaming = false;
                        cx.notify();
                    },
                ))
                .into_any_element()
        } else {
            let current = pack.name.as_deref().unwrap_or_default().to_string();
            div()
                .flex()
                .items_center()
                .gap(px(GAP))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_size(px(theme::TITLE_TEXT_SIZE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_BRIGHT))
                        .child(pack_name(pack)),
                )
                .when(editable, |this| {
                    this.child(button(
                        "emoji-rename-pack",
                        "Rename",
                        ButtonKind::Plain,
                        true,
                        cx,
                        move |this, window, cx| this.start_naming(&current, window, cx),
                    ))
                })
                .into_any_element()
        };
        let subtitle: SharedString = match (&pack.pack, &pack.room_name) {
            (PackRef::Personal, _) => "Your personal pack, in every room".into(),
            (_, Some(room)) if pack.enabled_globally => {
                format!("In {room}, turned on for you everywhere").into()
            }
            (_, Some(room)) => format!("In {room}").into(),
            _ => SharedString::default(),
        };
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(GAP))
            .p(px(PADDING))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(PADDING))
                    .child(avatar)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child(title)
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(theme::SMALL_TEXT_SIZE))
                                    .text_color(rgb(theme::MUTED))
                                    .child(subtitle),
                            ),
                    ),
            )
            .child(self.render_controls(pack, cx))
            .into_any_element()
    }

    fn render_controls(&self, pack: &ManagedPack, cx: &mut Context<Self>) -> AnyElement {
        let usage = pack.usage;
        let room_pack = matches!(pack.pack, PackRef::Room { .. });
        let enabled = pack.enabled_globally;
        let toggle = pack.pack.clone();
        if self.confirm == Some(Confirm::Pack) {
            return div()
                .flex()
                .items_center()
                .gap(px(GAP))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .whitespace_normal()
                        .text_color(rgb(theme::ERROR))
                        .child("Delete this pack and all its emoji for everyone?"),
                )
                .child(button(
                    "emoji-pack-delete-yes",
                    "Delete",
                    ButtonKind::Danger,
                    true,
                    cx,
                    |this, _, cx| this.edit(vec![PackEdit::Delete], cx),
                ))
                .child(button(
                    "emoji-pack-delete-no",
                    "Cancel",
                    ButtonKind::Plain,
                    true,
                    cx,
                    |this, _, cx| {
                        this.confirm = None;
                        cx.notify();
                    },
                ))
                .into_any_element();
        }
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(GAP))
            .child(button(
                "emoji-pack-usage",
                format!("Use as: {}", usage_label(usage)),
                ButtonKind::Plain,
                pack.editable,
                cx,
                move |this, _, cx| this.edit(vec![PackEdit::SetUsage(next_usage(usage))], cx),
            ))
            .when(room_pack, |this| {
                this.child(button(
                    "emoji-pack-everywhere",
                    if enabled {
                        "Used in every room"
                    } else {
                        "Use in every room"
                    },
                    ButtonKind::Plain,
                    true,
                    cx,
                    move |_, _, cx| {
                        cx.global::<crate::emoji::EmojiStore>()
                            .command(EmojiCommand::EnablePack {
                                pack: toggle.clone(),
                                on: !enabled,
                            });
                    },
                ))
            })
            .when(room_pack && pack.editable, |this| {
                this.child(button(
                    "emoji-pack-delete",
                    "Delete pack",
                    ButtonKind::Danger,
                    true,
                    cx,
                    |this, _, cx| {
                        this.confirm = Some(Confirm::Pack);
                        cx.notify();
                    },
                ))
            })
            .into_any_element()
    }

    pub(super) fn render_create(&self, cx: &mut Context<Self>) -> AnyElement {
        let rooms = self
            .library
            .as_ref()
            .map(|library| library.rooms.as_slice())
            .unwrap_or_default();
        let room: SharedString = rooms
            .get(self.create_room)
            .map(|room| room.name.clone())
            .unwrap_or_default()
            .into();
        let count = rooms.len();
        let ready = !self.name.read(cx).text().trim().is_empty() && !self.waiting;
        div()
            .flex()
            .flex_col()
            .flex_1()
            .gap(px(PADDING))
            .p(px(PADDING))
            .child(
                div()
                    .text_size(px(theme::TITLE_TEXT_SIZE))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_BRIGHT))
                    .child("New pack"),
            )
            .child(
                div()
                    .whitespace_normal()
                    .text_color(rgb(theme::MUTED))
                    .child("A pack lives in a room or space. Everyone there can use its emoji, and people can turn it on for every room."),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(GAP))
                    .child(div().text_color(rgb(theme::TEXT_SECONDARY)).child("In"))
                    .child(button("emoji-create-room", room, ButtonKind::Plain, count > 1, cx, move |this, _, cx| {
                        this.create_room = (this.create_room + 1) % count.max(1);
                        cx.notify();
                    })),
            )
            .child(self.name.clone())
            .child(
                div()
                    .flex()
                    .gap(px(GAP))
                    .child(button("emoji-create", "Create", ButtonKind::Primary, ready, cx, |this, _, cx| {
                        this.create(cx)
                    }))
                    .child(button("emoji-create-cancel", "Cancel", ButtonKind::Plain, true, cx, |this, _, cx| {
                        this.view = View::Grid;
                        this.renaming = false;
                        cx.notify();
                    })),
            )
            .into_any_element()
    }
}

pub fn pack_name(pack: &ManagedPack) -> SharedString {
    match (&pack.name, &pack.pack, &pack.room_name) {
        (Some(name), _, _) => name.clone().into(),
        (None, PackRef::Personal, _) => "Your emoji".into(),
        (None, _, Some(room)) => room.clone().into(),
        (None, _, None) => "Emoji pack".into(),
    }
}

fn pack_avatar(avatar: Option<&MediaRef>, size: f32, cx: &mut Context<EmojiManager>) -> AnyElement {
    match avatar {
        Some(avatar) => render_image(avatar, size, cx),
        None => div()
            .flex_none()
            .size(px(size))
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(theme::SELECTED))
            .text_color(rgb(theme::MUTED))
            .child(icons::PACKAGE)
            .into_any_element(),
    }
}

fn usage_label(usage: PackUsage) -> &'static str {
    match usage {
        PackUsage::Emoticon => "emoji",
        PackUsage::Sticker => "stickers",
        PackUsage::Both => "emoji and stickers",
    }
}

fn next_usage(usage: PackUsage) -> PackUsage {
    match usage {
        PackUsage::Both => PackUsage::Emoticon,
        PackUsage::Emoticon => PackUsage::Sticker,
        PackUsage::Sticker => PackUsage::Both,
    }
}
