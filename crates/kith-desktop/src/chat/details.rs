use gpui::{AnyElement, ClipboardItem, Context, SharedString, div, prelude::*, px, rgb};
use kith_core::{MessageCommand, MessageEvent, MessageId};

use crate::{
    settings::Settings,
    theme,
    ui::{ButtonKind, button},
};

use super::{ChatView, dialog, timeline};

const GAP: f32 = 8.0;
const LIST_HEIGHT: f32 = 360.0;
const TIME_FORMAT_24: &str = "%-d %B, %H:%M";
const TIME_FORMAT_12: &str = "%-d %B, %-I:%M %p";

pub struct Details {
    id: MessageId,
    content: Option<Content>,
}

enum Content {
    Edits(Vec<(SharedString, SharedString)>),
    Source(SharedString),
}

impl ChatView {
    pub fn show_edits(&mut self, id: MessageId, cx: &mut Context<Self>) {
        self.load_details(id.clone(), MessageCommand::LoadEdits(id), cx);
    }

    pub fn show_source(&mut self, id: MessageId, cx: &mut Context<Self>) {
        self.load_details(id.clone(), MessageCommand::LoadSource(id), cx);
    }

    fn load_details(&mut self, id: MessageId, command: MessageCommand, cx: &mut Context<Self>) {
        self.details = Some(Details { id, content: None });
        self.client.message(command);
        cx.notify();
    }

    pub fn message_event(&mut self, event: MessageEvent, cx: &mut Context<Self>) {
        let (id, content) = match event {
            MessageEvent::Edits { id, revisions } => {
                let format = if cx.global::<Settings>().clock_24h {
                    TIME_FORMAT_24
                } else {
                    TIME_FORMAT_12
                };
                let revisions = revisions
                    .into_iter()
                    .map(|revision| {
                        (
                            timeline::format_time(revision.timestamp_ms, format, &self.zone),
                            revision.text.into(),
                        )
                    })
                    .collect();
                (id, Content::Edits(revisions))
            }
            MessageEvent::Source { id, json } => (id, Content::Source(json.into())),
        };
        if let Some(details) = self.details.as_mut().filter(|details| details.id == id) {
            details.content = Some(content);
            cx.notify();
        }
    }

    pub fn render_details(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let details = self.details.as_ref()?;
        let content = details.content.as_ref()?;
        let list = div()
            .id("details")
            .flex()
            .flex_col()
            .gap(px(GAP * 1.5))
            .max_h(px(LIST_HEIGHT))
            .overflow_y_scroll();
        let (title, hint, list, copy) = match content {
            Content::Edits(revisions) => (
                "Edit history",
                "Every version of this message, the first one on top.",
                list.children(revisions.iter().map(|(time, text)| {
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_size(px(theme::SMALL_TEXT_SIZE))
                                .text_color(rgb(theme::MUTED))
                                .child(time.clone()),
                        )
                        .child(div().w_full().whitespace_normal().child(text.clone()))
                })),
                None,
            ),
            Content::Source(json) => (
                "Message source",
                "The event as your homeserver sent it, after decryption.",
                list.p(px(GAP))
                    .rounded(px(theme::RADIUS))
                    .bg(rgb(theme::FIELD))
                    .font_family(theme::CODE_FONT)
                    .text_size(px(theme::SMALL_TEXT_SIZE))
                    .child(div().w_full().whitespace_normal().child(json.clone())),
                Some(json.clone()),
            ),
        };
        let body = div()
            .flex()
            .flex_col()
            .gap(px(GAP * 2.0))
            .child(list)
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(GAP))
                    .children(copy.map(|text| {
                        button("details-copy", "Copy", ButtonKind::Plain).on_click(
                            move |_, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()))
                            },
                        )
                    }))
                    .child(
                        button("details-close", "Close", ButtonKind::Plain).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.close_dialogs(cx);
                            },
                        )),
                    ),
            )
            .into_any_element();
        Some(dialog::render(title, body, hint.into(), cx))
    }
}
