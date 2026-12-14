use std::sync::Arc;

use gpui::{
    AnyElement, BorrowAppContext, Context, Entity, Focusable, FontWeight, SharedString,
    Subscription, Window, div, prelude::*, px, rgb,
};

use crate::{
    chat::ChatView,
    input::{Submitted, TextInput},
    people, theme,
    ui::{ButtonKind, button},
};

use super::{ProfileStore, overlay::modal};

const WIDTH: f32 = 400.0;
const GAP: f32 = 10.0;

pub struct NicknameDialog {
    user_id: Arc<str>,
    title: SharedString,
    input: Entity<TextInput>,
    existing: bool,
    _submit: Subscription,
}

pub fn open(
    user_id: Arc<str>,
    name: SharedString,
    window: &mut Window,
    cx: &mut Context<ChatView>,
) {
    let current = people::nickname(&user_id, cx).cloned();
    let input = cx.new(|cx| TextInput::new("Nickname", false, cx));
    if let Some(current) = &current {
        input.update(cx, |input, cx| input.set_text(current, window, cx));
    }
    let submit = cx.subscribe_in(&input, window, |this, _, _: &Submitted, _, cx| {
        save(cx);
        this.close_profile(cx);
    });
    let focus = input.read(cx).focus_handle(cx);
    cx.update_global::<ProfileStore, _>(|store, _| {
        store.card = None;
        store.server = None;
        store.status = None;
        store.nickname = Some(NicknameDialog {
            title: format!("Nickname for {name}").into(),
            existing: current.is_some(),
            user_id,
            input,
            _submit: submit,
        });
    });
    window.focus(&focus, cx);
    cx.notify();
}

fn save(cx: &mut Context<ChatView>) {
    let store = cx.global::<ProfileStore>();
    let Some(dialog) = &store.nickname else {
        return;
    };
    let nickname = dialog.input.read(cx).text().trim().to_owned();
    store.client.set_nickname(
        dialog.user_id.clone(),
        (!nickname.is_empty()).then_some(nickname),
    );
}

fn remove(cx: &mut Context<ChatView>) {
    let store = cx.global::<ProfileStore>();
    if let Some(dialog) = &store.nickname {
        store.client.set_nickname(dialog.user_id.clone(), None);
    }
}

pub fn render(cx: &mut Context<ChatView>) -> Option<AnyElement> {
    let dialog = cx.global::<ProfileStore>().nickname.as_ref()?;
    let (title, input, existing) = (dialog.title.clone(), dialog.input.clone(), dialog.existing);
    let content = div()
        .flex()
        .flex_col()
        .gap(px(GAP))
        .w(px(WIDTH))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::TEXT_BRIGHT))
                .child(title),
        )
        .child(
            div()
                .whitespace_normal()
                .text_size(px(theme::SMALL_TEXT_SIZE))
                .text_color(rgb(theme::MUTED))
                .child("Only you see this nickname. It shows instead of their name everywhere and syncs to your other devices. Press Enter to save, Escape to cancel."),
        )
        .child(input)
        .child(
            div()
                .flex()
                .justify_end()
                .gap(px(GAP))
                .when(existing, |this| {
                    this.child(
                        button("nickname-remove", "Remove", ButtonKind::Plain).on_click(cx.listener(
                            |this, _, _, cx| {
                                remove(cx);
                                this.close_profile(cx);
                            },
                        )),
                    )
                })
                .child(
                    button("nickname-cancel", "Cancel", ButtonKind::Quiet)
                        .on_click(cx.listener(|this, _, _, cx| this.close_profile(cx))),
                )
                .child(
                    button("nickname-save", "Save", ButtonKind::Primary).on_click(cx.listener(
                        |this, _, _, cx| {
                            save(cx);
                            this.close_profile(cx);
                        },
                    )),
                ),
        );
    Some(modal("nickname", content, cx))
}
