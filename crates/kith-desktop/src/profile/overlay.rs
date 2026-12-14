use std::sync::Arc;

use gpui::{
    AnyElement, ClipboardItem, Context, Div, MouseButton, SharedString, Stateful, anchored,
    deferred, div, prelude::*, px, rgb,
};
use kith_core::MembershipChange;

use crate::{
    avatar::Avatars,
    chat::ChatView,
    icons::{self, Icon},
    people, theme,
    ui::{ButtonKind, button, tooltip},
};

use super::{CONTEXT, CloseProfile, ProfileStore, card, nickname, server};

const LAYER: usize = 3;
const WINDOW_MARGIN: f32 = 8.0;
const PADDING: f32 = 16.0;
const GAP: f32 = 8.0;
const BUTTON_SIZE: f32 = 32.0;

pub fn render_overlay(avatars: &Avatars, cx: &mut Context<ChatView>) -> Option<AnyElement> {
    let store = cx.global::<ProfileStore>();
    if store.server.is_some() {
        return server::render(cx);
    }
    if store.nickname.is_some() {
        return nickname::render(cx);
    }
    let card = store.card.as_ref()?;
    let own = store.user_id == card.user_id;
    let (user_id, name, position) = (card.user_id.clone(), card.view.name.clone(), card.position);
    let personal = people::nickname(&card.user_id, cx).cloned();
    let body = card::body(
        &card.view,
        personal.as_ref(),
        card.presence.as_ref(),
        avatars,
    );
    let focus = store.focus.clone();
    let buttons = render_buttons(user_id, name, own, personal.is_some(), cx);
    Some(
        deferred(
            anchored()
                .position(position)
                .snap_to_window_with_margin(px(WINDOW_MARGIN))
                .child(
                    div()
                        .id("profile-card")
                        .key_context(CONTEXT)
                        .track_focus(&focus)
                        .occlude()
                        .on_action(
                            cx.listener(|this, _: &CloseProfile, _, cx| this.close_profile(cx)),
                        )
                        .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_profile(cx)))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(
                            body.border_1()
                                .rounded(px(theme::PANEL_RADIUS))
                                .border_color(rgb(theme::POPOVER_LINE))
                                .child(buttons),
                        ),
                ),
        )
        .with_priority(LAYER)
        .into_any_element(),
    )
}

fn render_buttons(
    user_id: Arc<str>,
    name: SharedString,
    own: bool,
    nicknamed: bool,
    cx: &mut Context<ChatView>,
) -> Div {
    let (message_id, mention_id, nickname_id, copy_id) =
        (user_id.clone(), user_id.clone(), user_id.clone(), user_id);
    let nickname_name = name.clone();
    let mention = cx.listener(move |this, _, window, cx| {
        this.close_profile(cx);
        this.mention_user(&mention_id, &name, window, cx);
    });
    let copy = cx.listener(move |this, _, _, cx| {
        cx.write_to_clipboard(ClipboardItem::new_string(copy_id.to_string()));
        this.close_profile(cx);
    });
    let row = div().flex().gap(px(GAP)).pt(px(GAP));
    if own {
        return row
            .child(wide(button("profile-mention", "Mention", ButtonKind::Plain)).on_click(mention))
            .child(wide(button("profile-copy", "Copy user ID", ButtonKind::Plain)).on_click(copy));
    }
    row.child(
        wide(button("profile-message", "Message", ButtonKind::Primary)).on_click(cx.listener(
            move |this, _, _, cx| {
                cx.global::<ProfileStore>()
                    .client
                    .change_membership(MembershipChange::StartDirect(message_id.to_string()));
                this.close_profile(cx);
            },
        )),
    )
    .child(square("profile-mention", icons::MENTION, "Mention").on_click(mention))
    .child(
        square(
            "profile-nickname",
            icons::ACCOUNT_EDIT,
            if nicknamed {
                "Change nickname"
            } else {
                "Set nickname"
            },
        )
        .on_click(cx.listener(move |_, _, window, cx| {
            nickname::open(nickname_id.clone(), nickname_name.clone(), window, cx)
        })),
    )
    .child(square("profile-copy", icons::COPY, "Copy user ID").on_click(copy))
}

fn wide(button: Stateful<Div>) -> Stateful<Div> {
    button.flex_1().h(px(BUTTON_SIZE)).justify_center()
}

fn square(id: &'static str, icon: Icon, label: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(BUTTON_SIZE))
        .rounded(px(theme::RADIUS))
        .bg(rgb(theme::SELECTED))
        .text_color(rgb(theme::TEXT_SECONDARY))
        .cursor_pointer()
        .hover(|style| {
            style
                .bg(rgb(theme::POPOVER_LINE))
                .text_color(rgb(theme::TEXT_BRIGHT))
        })
        .tooltip(tooltip(label))
        .child(icon)
}

pub fn modal(id: &'static str, content: Div, cx: &mut Context<ChatView>) -> AnyElement {
    let focus = cx.global::<ProfileStore>().focus.clone();
    div()
        .id(id)
        .occlude()
        .key_context(CONTEXT)
        .track_focus(&focus)
        .on_action(cx.listener(|this, _: &CloseProfile, _, cx| this.close_profile(cx)))
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .on_click(cx.listener(|this, _, _, cx| this.close_profile(cx)))
        .child(
            div()
                .id("profile-modal")
                .on_click(|_, _, cx| cx.stop_propagation())
                .p(px(PADDING))
                .bg(rgb(theme::SURFACE))
                .border_1()
                .border_color(rgb(theme::POPOVER_LINE))
                .rounded(px(theme::PANEL_RADIUS))
                .child(content),
        )
        .into_any_element()
}
