use std::sync::Arc;

use gpui::{AnyElement, Context, FontWeight, SharedString, div, prelude::*, px, rgb};
use kith_core::{Error, PeekPage, RoomCommand, TimelineItem};

use crate::{
    errors,
    settings::Settings,
    skeleton, theme, toast,
    ui::{ButtonKind, button},
};

use super::{
    ChatView, dialog,
    timeline::{Row, preview},
};

const GAP: f32 = 8.0;
const HEIGHT: f32 = 380.0;
const TIME_WIDTH: f32 = 44.0;

pub struct Peek {
    room_id: Arc<str>,
    name: SharedString,
    lines: Vec<Line>,
    older: Option<Arc<str>>,
    loading: bool,
}

struct Line {
    sender: SharedString,
    color: u32,
    text: SharedString,
    time: SharedString,
}

impl ChatView {
    pub fn open_peek(&mut self, room_id: Arc<str>, name: SharedString, cx: &mut Context<Self>) {
        self.client.room(RoomCommand::Peek {
            room_id: room_id.clone(),
            from: None,
        });
        self.peek = Some(Peek {
            room_id,
            name,
            lines: Vec::new(),
            older: None,
            loading: true,
        });
        cx.notify();
    }

    fn peek_older(&mut self, cx: &mut Context<Self>) {
        let Some(peek) = self.peek.as_mut().filter(|peek| !peek.loading) else {
            return;
        };
        let Some(from) = peek.older.take() else {
            return;
        };
        peek.loading = true;
        self.client.room(RoomCommand::Peek {
            room_id: peek.room_id.clone(),
            from: Some(from),
        });
        cx.notify();
    }

    pub fn peeked(&mut self, room_id: &str, page: Result<PeekPage, Error>, cx: &mut Context<Self>) {
        let page = match page {
            Ok(page) => page,
            Err(error) => {
                self.peek = None;
                toast::report(errors::sentence(&error), cx);
                cx.notify();
                return;
            }
        };
        let clock_24h = cx.global::<Settings>().clock_24h;
        let nicknames = crate::people::map(cx);
        let mut lines: Vec<(u64, Line)> = page
            .messages
            .into_iter()
            .filter_map(|message| {
                let sent = message.timestamp_ms;
                let item = TimelineItem::Message(Box::new(message));
                match Row::new(item, &self.zone, clock_24h, &nicknames) {
                    Row::Message(row) => Some((
                        sent,
                        Line {
                            sender: row.sender_name.clone(),
                            color: theme::sender_color(&row.sender_id),
                            text: preview(&row),
                            time: row.shown_time(),
                        },
                    )),
                    _ => None,
                }
            })
            .collect();
        lines.sort_by_key(|(sent, _)| *sent);
        let Some(peek) = self.peek.as_mut().filter(|peek| &*peek.room_id == room_id) else {
            return;
        };
        peek.lines
            .splice(0..0, lines.into_iter().map(|(_, line)| line));
        peek.older = page.older;
        peek.loading = false;
        cx.notify();
    }

    pub fn render_peek(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let peek = self.peek.as_ref()?;
        let list = div()
            .id("peek-list")
            .flex()
            .flex_col()
            .gap(px(GAP / 2.0))
            .h(px(HEIGHT))
            .overflow_y_scroll()
            .when(peek.older.is_some(), |this| {
                this.child(
                    button("peek-older", "Older messages", ButtonKind::Quiet)
                        .on_click(cx.listener(|this, _, _, cx| this.peek_older(cx))),
                )
            })
            .when(peek.loading, |this| this.child(skeleton::dots()))
            .when(!peek.loading && peek.lines.is_empty(), |this| {
                this.child(
                    div()
                        .text_color(rgb(theme::MUTED))
                        .child("There are no messages to show."),
                )
            })
            .children(peek.lines.iter().map(render_line));
        let body = div()
            .flex()
            .flex_col()
            .gap(px(GAP * 2.0))
            .child(list)
            .child(div().flex().justify_end().child(
                button("peek-close", "Back", ButtonKind::Quiet).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.peek = None;
                        cx.notify();
                    },
                )),
            ))
            .into_any_element();
        Some(dialog::render(
            peek.name.clone(),
            body,
            "The latest messages. You can read them without joining.".into(),
            cx,
        ))
    }
}

fn render_line(line: &Line) -> AnyElement {
    div()
        .flex()
        .flex_none()
        .gap(px(GAP))
        .child(
            div()
                .flex_none()
                .w(px(TIME_WIDTH))
                .text_size(px(theme::SMALL_TEXT_SIZE))
                .text_color(rgb(theme::DIM))
                .child(line.time.clone()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(line.color))
                        .child(line.sender.clone()),
                )
                .child(div().whitespace_normal().child(line.text.clone())),
        )
        .into_any_element()
}
