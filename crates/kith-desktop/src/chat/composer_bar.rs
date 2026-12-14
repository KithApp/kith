use std::sync::Arc;

use gpui::{
    AnyElement, Context, Div, MouseButton, MouseDownEvent, SharedString, Stateful, div, prelude::*,
    px, rgb,
};

use crate::{
    emoji::{COMPLETE_CONTEXT, CompleteAccept, CompleteDismiss, CompleteNext, CompletePrevious},
    icons::{self, Icon},
    input, theme,
    ui::{icon_button, menu_row, menu_rows, popover, tooltip},
};

use super::{ChatView, compose::Compose, header::closes};

const MARGIN: f32 = 20.0;
const BOTTOM: f32 = 18.0;
const HEIGHT: f32 = 44.0;
const PADDING: f32 = 6.0;
const GAP: f32 = 6.0;
const ADD_ICON_SIZE: f32 = 20.0;
const MENU_WIDTH: f32 = 232.0;
const MENU_ROW_HEIGHT: f32 = 34.0;
const MENU_GAP: f32 = 12.0;
const MENU_ICON_SIZE: f32 = 18.0;
const LABEL_HEIGHT: f32 = 30.0;
const LABEL_PADDING: f32 = 12.0;

type Handler = fn(&mut ChatView, &mut gpui::Window, &mut Context<ChatView>);

const ADD_ROWS: [(&str, Icon, &str, Handler); 4] = [
    ("add-file", icons::FILE, "Upload a file", |view, _, cx| {
        view.attach(cx)
    }),
    (
        "add-voice",
        icons::MICROPHONE,
        "Voice message",
        ChatView::start_recording,
    ),
    (
        "add-poll",
        icons::POLL,
        "Start a poll",
        |view, window, cx| view.open_poll_dialog("", window, cx),
    ),
    (
        "add-location",
        icons::MAP_MARKER,
        "Share a location",
        ChatView::open_location,
    ),
];

impl ChatView {
    pub fn toggle_add_menu(&mut self, cx: &mut Context<Self>) {
        self.add_menu = !self.add_menu;
        cx.notify();
    }

    pub fn close_add_menu(&mut self, cx: &mut Context<Self>) -> bool {
        let open = std::mem::take(&mut self.add_menu);
        if open {
            cx.notify();
        }
        open
    }

    pub fn render_composer(&self, active: bool, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .flex_none()
            .px(px(MARGIN))
            .children(self.render_pending(cx))
            .children(self.render_completion(cx))
            .children(self.render_target(cx))
            .children(self.render_recording(cx))
            .when(self.recording.is_none(), |this| {
                this.child(self.render_bar(active, cx))
            })
            .child(self.render_activity())
            .into_any_element()
    }

    fn render_activity(&self) -> Div {
        let (text, color) = match &self.composer_error {
            Some(error) => (error.clone(), theme::ERROR),
            None => (typing_label(&self.typing), theme::MUTED),
        };
        div()
            .h(px(BOTTOM))
            .truncate()
            .text_size(px(theme::SMALL_TEXT_SIZE))
            .line_height(px(BOTTOM))
            .text_color(rgb(color))
            .child(text)
    }

    fn render_target(&self, cx: &mut Context<Self>) -> Option<Div> {
        let (icon, label) = match &self.compose {
            Compose::New => return None,
            Compose::Reply { label, .. } => (
                icons::REPLY,
                label.clone().unwrap_or("Replying to a message".into()),
            ),
            Compose::Edit { .. } => (icons::EDIT, "Editing message".into()),
        };
        Some(
            div()
                .flex()
                .items_center()
                .gap(px(GAP))
                .h(px(LABEL_HEIGHT))
                .px(px(LABEL_PADDING))
                .text_size(px(theme::SMALL_TEXT_SIZE))
                .text_color(rgb(theme::TEXT_SECONDARY))
                .child(icon)
                .child(div().flex_1().min_w_0().truncate().child(label))
                .child(
                    div()
                        .id("cancel-compose")
                        .flex_none()
                        .cursor_pointer()
                        .text_color(rgb(theme::MUTED))
                        .hover(|style| style.text_color(rgb(theme::TEXT)))
                        .tooltip(tooltip("Cancel (Esc)"))
                        .on_click(
                            cx.listener(|this, _, window, cx| this.cancel_compose(window, cx)),
                        )
                        .child(icons::CLOSE),
                ),
        )
    }

    fn render_bar(&self, active: bool, cx: &mut Context<Self>) -> Div {
        let menu_open = self.add_menu && active;
        div()
            .relative()
            .flex()
            .items_end()
            .min_h(px(HEIGHT))
            .px(px(PADDING))
            .gap(px(GAP))
            .rounded(px(theme::PANEL_RADIUS))
            .bg(rgb(theme::FIELD))
            .child(
                slot().child(
                    icon_button("add", icons::ADD, "Add")
                        .text_size(px(ADD_ICON_SIZE))
                        .when(menu_open, |this| closes(this, Self::toggle_add_menu, cx))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.toggle_add_menu(cx)
                            }),
                        ),
                ),
            )
            .child(self.render_input(cx))
            .child(
                slot().child(
                    quiet_button("gif", "GIFs")
                        .text_size(px(theme::SMALL_TEXT_SIZE))
                        .on_click(cx.listener(|this, _, window, cx| {
                            let composer = this.composer.clone();
                            this.gifs
                                .update(cx, |gifs, cx| gifs.open(composer, window, cx))
                        }))
                        .child("GIF"),
                ),
            )
            .child(
                slot().child(icon_button("emoji", icons::EMOJI, "Emoji").on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        this.open_emoji_picker(event.position, window, cx)
                    }),
                )),
            )
            .when(menu_open, |this| this.child(render_add_menu(cx)))
    }

    fn render_input(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .items_center()
            .flex_1()
            .min_w_0()
            .min_h(px(HEIGHT))
            .when(self.completion.is_some(), |this| {
                this.key_context(COMPLETE_CONTEXT)
            })
            .capture_action(cx.listener(|this, _: &input::Up, window, cx| {
                if this.completion.is_none() && this.edit_last(window, cx) {
                    cx.stop_propagation();
                }
            }))
            .on_action(cx.listener(|this, _: &CompleteNext, _, cx| this.step_completion(true, cx)))
            .on_action(
                cx.listener(|this, _: &CompletePrevious, _, cx| this.step_completion(false, cx)),
            )
            .on_action(cx.listener(|this, _: &CompleteAccept, window, cx| {
                this.accept_completion(None, window, cx)
            }))
            .on_action(cx.listener(|this, _: &CompleteDismiss, _, cx| this.dismiss_completion(cx)))
            .child(self.composer.clone())
    }
}

fn slot() -> Div {
    div().flex().flex_none().items_center().h(px(HEIGHT))
}

fn quiet_button(id: &'static str, label: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(GAP))
        .text_color(rgb(theme::TEXT_SECONDARY))
        .cursor_pointer()
        .hover(|style| style.text_color(rgb(theme::TEXT_BRIGHT)))
        .tooltip(tooltip(label))
}

fn render_add_menu(cx: &mut Context<ChatView>) -> AnyElement {
    let rows = ADD_ROWS.map(|(id, icon, label, handler)| {
        menu_row(id, false, theme::TEXT_SECONDARY)
            .h(px(MENU_ROW_HEIGHT))
            .gap(px(MENU_GAP))
            .child(icon.size(MENU_ICON_SIZE))
            .child(label)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.close_add_menu(cx);
                handler(this, window, cx)
            }))
    });
    popover("add-menu")
        .absolute()
        .left_0()
        .bottom(px(HEIGHT + GAP))
        .w(px(MENU_WIDTH))
        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
            this.close_add_menu(cx);
        }))
        .child(menu_rows().children(rows))
        .into_any_element()
}

fn typing_label(names: &[Arc<str>]) -> SharedString {
    match names {
        [] => SharedString::default(),
        [one] => format!("{one} is typing").into(),
        [one, two] => format!("{one} and {two} are typing").into(),
        _ => "Several people are typing".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_label_names_up_to_two_people() {
        let names: Vec<Arc<str>> = vec!["alice".into(), "bob".into(), "carol".into()];
        assert_eq!(typing_label(&names[..0]).as_ref(), "");
        assert_eq!(typing_label(&names[..1]).as_ref(), "alice is typing");
        assert_eq!(
            typing_label(&names[..2]).as_ref(),
            "alice and bob are typing"
        );
        assert_eq!(typing_label(&names).as_ref(), "Several people are typing");
    }
}
