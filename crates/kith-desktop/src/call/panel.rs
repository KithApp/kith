use std::time::{Duration, Instant};

use gpui::{Context, SharedString, Window, div, prelude::*, px, rgb};
use kith_core::{CallConnection, CallState, MediaEncryption};

use crate::{
    icons, theme,
    ui::{icon_button, tooltip},
};

use super::CallView;

const PADDING_X: f32 = 14.0;
const PADDING_Y: f32 = 9.0;
const GAP: f32 = 2.0;
const TICK: Duration = Duration::from_secs(1);
const SECONDS_PER_MINUTE: u64 = 60;
const SECONDS_PER_HOUR: u64 = 3600;
const UNDECRYPTABLE: &str = "End-to-end encrypted, but some media can't be decrypted yet";

pub struct CallClock {
    started: Instant,
    label: SharedString,
}

impl CallClock {
    pub fn new(started: Instant, cx: &mut Context<Self>) -> Self {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let ticked = this.update(cx, |this, cx| {
                    this.label = clock_label(this.started.elapsed());
                    cx.notify();
                });
                if ticked.is_err() {
                    return;
                }
            }
        })
        .detach();
        Self {
            started,
            label: clock_label(started.elapsed()),
        }
    }
}

impl Render for CallClock {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.label.clone()
    }
}

fn clock_label(elapsed: Duration) -> SharedString {
    let seconds = elapsed.as_secs();
    let (hours, minutes, seconds) = (
        seconds / SECONDS_PER_HOUR,
        seconds % SECONDS_PER_HOUR / SECONDS_PER_MINUTE,
        seconds % SECONDS_PER_MINUTE,
    );
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}").into()
    } else {
        format!("{minutes:02}:{seconds:02}").into()
    }
}

impl Render for CallView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(state) = &self.state else {
            return div();
        };
        let strip = self.render_strip(state, cx);
        div().child(strip).children(self.render_share(window, cx))
    }
}

impl CallView {
    fn render_strip(&self, state: &CallState, cx: &mut Context<Self>) -> impl IntoElement {
        let undecryptable = state
            .participants
            .iter()
            .any(|participant| participant.encryption == MediaEncryption::Failed);
        let status = match (state.connection, &self.clock) {
            (CallConnection::Connected, Some(clock)) => clock.clone().into_any_element(),
            (CallConnection::Reconnecting, _) => div()
                .text_color(rgb(theme::ERROR))
                .child("Reconnecting")
                .into_any_element(),
            _ => "Connecting".into_any_element(),
        };
        let (camera, camera_label) = if state.camera {
            (icons::VIDEO, "Turn off camera")
        } else {
            (icons::VIDEO_OFF, "Turn on camera")
        };
        let sharing = state.screen_share.is_some();
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(GAP))
            .pl(px(PADDING_X))
            .pr(px(PADDING_X - GAP))
            .py(px(PADDING_Y))
            .border_t_1()
            .border_color(rgb(theme::LINE))
            .child(
                div()
                    .id("open-call-view")
                    .flex_1()
                    .min_w_0()
                    .line_height(gpui::relative(1.25))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| this.show_call(cx)))
                    .child(
                        div()
                            .truncate()
                            .text_size(px(theme::LABEL_TEXT_SIZE))
                            .text_color(rgb(theme::TEXT))
                            .child(self.room_name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(theme::SMALL_TEXT_SIZE))
                            .text_color(rgb(theme::MUTED))
                            .child(status),
                    ),
            )
            .when(undecryptable, |this| {
                this.child(
                    div()
                        .id("call-undecryptable")
                        .flex_none()
                        .text_color(rgb(theme::ERROR))
                        .tooltip(tooltip(UNDECRYPTABLE))
                        .child(icons::SHIELD_ALERT),
                )
            })
            .child(
                icon_button("strip-camera", camera, camera_label)
                    .when(state.camera, |this| {
                        this.text_color(rgb(theme::TEXT_BRIGHT))
                    })
                    .on_click(cx.listener(|this, _, _, _| this.toggle_camera())),
            )
            .child(
                icon_button(
                    "strip-share",
                    icons::SCREEN_SHARE,
                    if sharing {
                        "Screen share settings"
                    } else {
                        "Share your screen"
                    },
                )
                .when(sharing, |this| {
                    this.bg(rgb(theme::SELECTED))
                        .text_color(rgb(theme::TEXT_BRIGHT))
                })
                .on_click(cx.listener(|this, _, _, cx| this.open_share(cx))),
            )
            .child(
                icon_button("strip-leave", icons::HANG_UP, "Disconnect")
                    .text_color(rgb(theme::ERROR))
                    .on_click(cx.listener(|this, _, _, _| this.leave())),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_adds_hours_only_when_needed() {
        assert_eq!(clock_label(Duration::from_secs(872)).as_ref(), "14:32");
        assert_eq!(clock_label(Duration::from_secs(3_725)).as_ref(), "1:02:05");
    }
}
