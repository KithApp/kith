use gpui::{Context, div, prelude::*, px, rgb};

use crate::theme;

use super::{
    MAX_TEXT_SIZE, MIN_TEXT_SIZE, Settings,
    controls::{Page, button, group, page, row},
    pages::{FIELD_WIDTH, toggle},
    view::SettingsView,
};

const GAP: f32 = 8.0;
const TEXT_SIZE_STEP: f32 = 1.0;
const VALUE_WIDTH: f32 = 48.0;

impl SettingsView {
    pub(super) fn render_appearance(&self, settings: &Settings, cx: &mut Context<Self>) -> Page {
        page(
            "Appearance",
            "Text, layout and what shows in the sidebar.",
            vec![
                group(
                    "Text",
                    vec![
                        row(
                            "Message text size",
                            "Size of message text and most labels.",
                            div()
                                .flex()
                                .items_center()
                                .gap(px(GAP))
                                .child(button(
                                    "smaller",
                                    "-",
                                    false,
                                    Box::new(|this, _, _, cx| {
                                        this.update(
                                            |settings| {
                                                settings.text_size = (settings.text_size
                                                    - TEXT_SIZE_STEP)
                                                    .max(MIN_TEXT_SIZE)
                                            },
                                            cx,
                                        )
                                    }),
                                    cx,
                                ))
                                .child(
                                    div()
                                        .w(px(VALUE_WIDTH))
                                        .flex()
                                        .justify_center()
                                        .text_color(rgb(theme::TEXT))
                                        .child(format!("{} px", settings.text_size)),
                                )
                                .child(button(
                                    "larger",
                                    "+",
                                    false,
                                    Box::new(|this, _, _, cx| {
                                        this.update(
                                            |settings| {
                                                settings.text_size = (settings.text_size
                                                    + TEXT_SIZE_STEP)
                                                    .min(MAX_TEXT_SIZE)
                                            },
                                            cx,
                                        )
                                    }),
                                    cx,
                                ))
                                .into_any_element(),
                        ),
                        row(
                            "Font",
                            "Any installed font family, or IBM Plex Sans.",
                            div()
                                .flex()
                                .items_center()
                                .gap(px(GAP))
                                .child(div().w(px(FIELD_WIDTH)).child(self.font.clone()))
                                .child(button(
                                    "apply-font",
                                    "Apply",
                                    true,
                                    Box::new(|this, _, _, cx| {
                                        let family = this.font.read(cx).text().trim().to_string();
                                        if !family.is_empty() {
                                            this.update(
                                                |settings| settings.font_family = family,
                                                cx,
                                            );
                                        }
                                    }),
                                    cx,
                                ))
                                .into_any_element(),
                        ),
                    ],
                ),
                group(
                    "Messages",
                    vec![
                        toggle(
                            "clock",
                            "24-hour clock",
                            "Show times like 14:05 instead of 2:05 PM.",
                            settings.clock_24h,
                            |s| &mut s.clock_24h,
                            cx,
                        ),
                        toggle(
                            "compact",
                            "Compact mode",
                            "Less space between message groups.",
                            settings.compact,
                            |s| &mut s.compact,
                            cx,
                        ),
                        toggle(
                            "avatars",
                            "Show avatars",
                            "Profile pictures next to messages.",
                            settings.show_avatars,
                            |s| &mut s.show_avatars,
                            cx,
                        ),
                        toggle(
                            "round-avatars",
                            "Round profile pictures",
                            "Show people and rooms as circles instead of rounded squares.",
                            settings.round_avatars,
                            |s| &mut s.round_avatars,
                            cx,
                        ),
                        toggle(
                            "room-changes",
                            "Show room changes",
                            "Lines like who joined or left, and which settings of the room changed.",
                            settings.show_room_changes,
                            |s| &mut s.show_room_changes,
                            cx,
                        ),
                        toggle(
                            "animate",
                            "Animate GIFs",
                            "Play GIFs in the chat. When off they show their first frame.",
                            settings.animate_gifs,
                            |s| &mut s.animate_gifs,
                            cx,
                        ),
                    ],
                ),
                group(
                    "Spaces",
                    vec![toggle(
                        "unjoined",
                        "Show rooms you have not joined",
                        "List every room of a space, dimmed until you join it.",
                        settings.show_unjoined_channels,
                        |s| &mut s.show_unjoined_channels,
                        cx,
                    )],
                ),
            ],
        )
    }
}
