use gpui::{AnyElement, ClickEvent, ClipboardItem, Context, div, prelude::*, px, rgb};
use kith_core::GifCommand;

use crate::{
    theme,
    ui::{ButtonKind, button, dialog, dialog_layer},
};

use super::GifBrowser;

const GAP: f32 = 16.0;
const STEP_GAP: f32 = 8.0;
const NUMBER_WIDTH: f32 = 16.0;
const EXPORT_SCRIPT: &str = include_str!("discord-export.js");
const IMPORT_STEPS: [&str; 5] = [
    "Open Discord with Vencord installed and press Ctrl+Shift+I, then open the Console tab.",
    "Click Copy export script, paste it into the console and press Enter. If the console blocks pasting, type allow pasting first.",
    "Save discord-gifs.json when Discord asks. If no file appears, the export is on your clipboard, so save it as discord-gifs.json yourself.",
    "Click Choose file and pick discord-gifs.json within a day, before the Discord links in it expire.",
    "Wait for the import to finish. Each GIF is uploaded once and shared by every account on this computer.",
];
const DELETE_WARNING: &str = "This removes all favorites, tags and recent GIFs from every account on this computer and from your other devices. GIFs you uploaded stay on your homeserver, because Matrix can't delete media from a client.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    ImportGuide,
    DeleteAll,
}

impl GifBrowser {
    pub(super) fn render_panel(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (title, body, actions) = match self.panel? {
            Panel::ImportGuide => (
                "Import GIFs from Discord",
                div().flex().flex_col().gap(px(STEP_GAP)).children(
                    IMPORT_STEPS.iter().enumerate().map(|(index, step)| {
                        div()
                            .flex()
                            .gap(px(STEP_GAP))
                            .child(
                                div()
                                    .flex_none()
                                    .w(px(NUMBER_WIDTH))
                                    .text_color(rgb(theme::MUTED))
                                    .child(format!("{}.", index + 1)),
                            )
                            .child(div().flex_1().min_w_0().child(*step))
                    }),
                ),
                vec![
                    button("gif-copy-script", "Copy export script", ButtonKind::Plain)
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(EXPORT_SCRIPT.into()));
                            this.status = Some("Copied the export script.".into());
                            cx.notify();
                        }))
                        .into_any_element(),
                    button("gif-choose-file", "Choose file", ButtonKind::Primary)
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.panel = None;
                            this.import(cx);
                        }))
                        .into_any_element(),
                ],
            ),
            Panel::DeleteAll => (
                "Delete all GIFs",
                div().child(DELETE_WARNING),
                vec![
                    button("gif-delete-all-cancel", "Cancel", ButtonKind::Quiet)
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.panel = None;
                            cx.notify();
                        }))
                        .into_any_element(),
                    button("gif-delete-all-confirm", "Delete all", ButtonKind::Danger)
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.panel = None;
                            this.active_tags.clear();
                            this.client.gifs(GifCommand::DeleteAll);
                            this.status = Some("Deleted all GIFs.".into());
                            cx.notify();
                        }))
                        .into_any_element(),
                ],
            ),
        };
        let body = div()
            .flex()
            .flex_col()
            .gap(px(GAP))
            .whitespace_normal()
            .text_color(rgb(theme::TEXT))
            .child(body)
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(STEP_GAP))
                    .children(actions),
            )
            .into_any_element();
        Some(
            dialog_layer("gif-panel")
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.panel = None;
                    cx.notify();
                }))
                .child(dialog(title, "", body))
                .into_any_element(),
        )
    }

    pub(super) fn open_panel(&mut self, panel: Panel, cx: &mut Context<Self>) {
        self.tagging = None;
        self.tag_editor = None;
        self.panel = (self.panel != Some(panel)).then_some(panel);
        cx.notify();
    }
}
