use std::sync::Arc;

use gpui::{
    AnyElement, ClipboardItem, Context, Div, MouseButton, Pixels, Point, SharedString, Stateful,
    anchored, deferred, div, prelude::*, px, rgb,
};
use kith_core::MembershipChange;

use crate::{
    avatar::Avatars,
    chat::ChatView,
    icons::{self, Icon},
    motion, people,
    settings::EditProfile,
    theme,
    ui::{ButtonKind, button, popover, tooltip},
};

use super::{CONTEXT, CloseProfile, ProfileStore, card, nickname, server, shared_rooms};

const LAYER: usize = 3;
const WINDOW_MARGIN: f32 = 8.0;
const GAP: f32 = 8.0;
const BUTTON_SIZE: f32 = 32.0;

pub fn render_overlay(avatars: &Avatars, cx: &mut Context<ChatView>) -> Option<AnyElement> {
    let store = cx.global::<ProfileStore>();
    if store.server.is_some() {
        return server::render(cx);
    }
    let card = store.card.as_ref()?;
    let own = store.user_id == card.user_id;
    let (user_id, name, position) = (card.user_id.clone(), card.view.name.clone(), card.position);
    let personal = people::nickname(&card.user_id, cx).cloned();
    let copy_id = card.user_id.to_string();
    let id_row = card::copyable_id(&card.view.user_id, card.copied).on_click(cx.listener(
        move |_, _, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(copy_id.clone()));
            cx.update_global::<ProfileStore, _>(|store, _| {
                if let Some(card) = &mut store.card {
                    card.copied = true;
                }
            });
            cx.notify();
        },
    ));
    let body = card::body(
        &card.view,
        id_row,
        personal.as_ref(),
        card.presence.as_ref(),
        avatars,
        card.view
            .banner
            .as_ref()
            .and_then(|banner| store.banners.render(banner)),
        card.view.avatar.media().cloned().map(|media| {
            Box::new(cx.listener(move |this, _, _, cx| {
                this.close_profile(cx);
                this.open_viewer(media.clone(), None, None, cx);
            })) as card::AvatarClick
        }),
    )
    .w(px(card::WIDTH));
    let shared = shared_rooms::render(&card.view.mutual_rooms.clone(), avatars, cx);
    let footer = match nickname::render(cx) {
        Some(field) => field,
        None => render_buttons(user_id, name, own, personal.is_some(), cx).into_any_element(),
    };
    Some(beside(
        "profile-card",
        position,
        body.children(shared).child(footer),
        cx,
    ))
}

pub fn beside(
    id: &'static str,
    position: Point<Pixels>,
    content: Div,
    cx: &mut Context<ChatView>,
) -> AnyElement {
    let focus = cx.global::<ProfileStore>().focus.clone();
    let panel = popover(id)
        .key_context(CONTEXT)
        .track_focus(&focus)
        .on_action(cx.listener(|this, _: &CloseProfile, window, cx| {
            if !nickname::close(window, cx) {
                this.close_profile(cx);
            }
        }))
        .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_profile(cx)))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(content);
    deferred(
        anchored()
            .position(position)
            .snap_to_window_with_margin(px(WINDOW_MARGIN))
            .child(motion::appear(panel, (id, 0usize), cx)),
    )
    .with_priority(LAYER)
    .into_any_element()
}

fn render_buttons(
    user_id: Arc<str>,
    name: SharedString,
    own: bool,
    nicknamed: bool,
    cx: &mut Context<ChatView>,
) -> Div {
    let (message_id, mention_id, nickname_id) = (user_id.clone(), user_id.clone(), user_id);
    let mention = cx.listener(move |this, _, window, cx| {
        this.close_profile(cx);
        this.mention_user(&mention_id, &name, window, cx);
    });
    let row = div().flex().gap(px(GAP)).pt(px(GAP));
    if own {
        return row
            .child(wide(button("profile-mention", "Mention", ButtonKind::Plain)).on_click(mention))
            .child(
                wide(button("profile-edit", "Edit profile", ButtonKind::Plain)).on_click(
                    cx.listener(|this, _, window, cx| {
                        this.close_profile(cx);
                        window.dispatch_action(Box::new(EditProfile), cx);
                    }),
                ),
            );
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
        .on_click(
            cx.listener(move |_, _, window, cx| nickname::edit(nickname_id.clone(), window, cx)),
        ),
    )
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
