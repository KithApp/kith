use gpui::{
    AnyElement, App, AppContext, BorrowAppContext, Context, Entity, SharedString, Subscription,
    Window, div, prelude::*, px, rgb, rgba,
};
use kith_core::{AvatarChange, OwnProfile, Presence, ProfileCommand};

use crate::{
    avatar::{self, Avatar},
    files,
    input::{Submitted, TextInput},
    theme,
    ui::{ButtonKind, button, choice, switch},
};

use super::{ProfileStore, banner, card, presence, time};

const GAP: f32 = 8.0;
const PADDING: f32 = 16.0;
const AVATAR_SIZE: f32 = 88.0;
const DOT_SIZE: f32 = 8.0;
const FOOTER_HEIGHT: f32 = 32.0;
const AVATAR_GROUP: &str = "own-avatar";
const SHADE: u32 = 0x000000b3;
const UNKNOWN_ZONE: &str = "That time zone isn't known. Use a name like Europe/Rome.";
const PRESENCE_CHOICES: [(Presence, &str); 4] = [
    (Presence::Online, "Online"),
    (Presence::Idle, "Idle"),
    (Presence::DoNotDisturb, "Do not disturb"),
    (Presence::Offline, "Invisible"),
];

pub struct ProfileEditor {
    name: Entity<TextInput>,
    pronouns: Entity<TextInput>,
    time_zone: Entity<TextInput>,
    status: Entity<TextInput>,
    shows_time: bool,
    known: Option<OwnProfile>,
    _subscriptions: Vec<Subscription>,
}

pub fn settings_section(cx: &mut App) -> Vec<AnyElement> {
    let editor = match cx.global::<ProfileStore>().editor.clone() {
        Some(editor) => editor,
        None => {
            let editor = cx.new(ProfileEditor::new);
            cx.update_global::<ProfileStore, _>(|store, _| {
                store.editor = Some(editor.clone());
                store.client.profile(ProfileCommand::LoadOwn);
            });
            editor
        }
    };
    vec![editor.into_any_element()]
}

impl ProfileEditor {
    fn new(cx: &mut Context<Self>) -> Self {
        let input = |placeholder: &'static str, cx: &mut Context<Self>| {
            cx.new(|cx| TextInput::new(placeholder, false, cx))
        };
        let name = input("Display name", cx);
        let pronouns = input("Pronouns, like they/them", cx);
        let time_zone = input("Europe/Rome", cx);
        let status = input("What are you up to?", cx);
        let subscriptions = [&name, &pronouns, &time_zone, &status]
            .into_iter()
            .flat_map(|input| {
                [
                    cx.observe(input, |_, _, cx| cx.notify()),
                    cx.subscribe(input, |this, _, _: &Submitted, cx| this.save(cx)),
                ]
            })
            .collect();
        Self {
            name,
            pronouns,
            time_zone,
            status,
            shows_time: false,
            known: None,
            _subscriptions: subscriptions,
        }
    }

    pub fn fill(&mut self, own: &OwnProfile, window: &mut Window, cx: &mut Context<Self>) {
        let before = self.known.replace(own.clone());
        let (old, new) = (before.as_ref().map(texts), texts(own));
        let inputs = [&self.name, &self.pronouns, &self.status, &self.time_zone];
        for (index, input) in inputs.into_iter().enumerate() {
            let untouched = old
                .as_ref()
                .is_none_or(|old| input.read(cx).text().trim() == old[index]);
            if untouched {
                input.update(cx, |input, cx| input.set_text(&new[index], window, cx));
            }
        }
        if before.is_none_or(|before| before.time_zone.is_some() == self.shows_time) {
            self.shows_time = own.time_zone.is_some();
        }
        cx.notify();
    }

    fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(own) = self.known.take() {
            self.fill(&own, window, cx);
        }
    }

    fn send(command: ProfileCommand, cx: &mut Context<Self>) {
        cx.update_global::<ProfileStore, _>(|store, _| {
            store.status = Some("Saving...".into());
            store.client.profile(command);
        });
        cx.notify();
    }

    fn changes(&self, cx: &App) -> Vec<ProfileCommand> {
        let Some(own) = &self.known else {
            return Vec::new();
        };
        let text = |input: &Entity<TextInput>| input.read(cx).text().trim().to_owned();
        let known = |value: &Option<std::sync::Arc<str>>| value.as_deref().map(str::to_owned);
        let given = |value: String| Some(value).filter(|value| !value.is_empty());
        let (name, pronouns) = (text(&self.name), given(text(&self.pronouns)));
        let status = given(text(&self.status));
        let zone = self
            .shows_time
            .then(|| given(text(&self.time_zone)))
            .flatten();
        let mut changes = Vec::new();
        if name != own.name.as_deref().unwrap_or_default() {
            changes.push(ProfileCommand::SetName(name));
        }
        if pronouns != known(&own.pronouns) {
            changes.push(ProfileCommand::SetPronouns(pronouns));
        }
        if zone != known(&own.time_zone) {
            changes.push(ProfileCommand::SetTimeZone(zone));
        }
        if status != known(&own.status) {
            let presence = own.presence;
            changes.push(ProfileCommand::SetPresence { presence, status });
        }
        changes
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let zone = self.time_zone.read(cx).text().trim().to_owned();
        if self.shows_time && !time::is_valid_zone(&zone) {
            cx.update_global::<ProfileStore, _>(|store, _| {
                store.status = Some(UNKNOWN_ZONE.into());
            });
            cx.notify();
            return;
        }
        for change in self.changes(cx) {
            Self::send(change, cx);
        }
    }

    fn pick_avatar(cx: &mut Context<Self>) {
        files::pick_one("Choose", cx, |_, path, cx| {
            Self::send(ProfileCommand::SetAvatar(AvatarChange::Set(path)), cx)
        });
    }

    fn render_avatar(own: &OwnProfile, editable: bool, cx: &mut Context<Self>) -> AnyElement {
        let avatar = Avatar::new(&own.user_id, own.avatar.clone());
        let picture = cx
            .global::<ProfileStore>()
            .avatars
            .render(&avatar, AVATAR_SIZE);
        let removable = editable && own.avatar.is_some();
        div()
            .flex()
            .flex_col()
            .flex_none()
            .items_center()
            .gap(px(GAP))
            .child(
                div()
                    .id("change-avatar")
                    .group(AVATAR_GROUP)
                    .relative()
                    .child(picture)
                    .when(editable, |this| {
                        this.cursor_pointer()
                            .on_click(cx.listener(|_, _, _, cx| Self::pick_avatar(cx)))
                            .child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(avatar::radius(AVATAR_SIZE)))
                                    .bg(rgba(SHADE))
                                    .text_color(rgb(theme::TEXT_BRIGHT))
                                    .invisible()
                                    .group_hover(AVATAR_GROUP, |style| style.visible())
                                    .child("Change"),
                            )
                    }),
            )
            .when(removable, |this| {
                this.child(
                    div()
                        .id("remove-avatar")
                        .text_size(px(theme::SMALL_TEXT_SIZE))
                        .text_color(rgb(theme::MUTED))
                        .cursor_pointer()
                        .hover(|style| style.text_color(rgb(theme::ERROR)))
                        .on_click(cx.listener(|_, _, _, cx| {
                            Self::send(ProfileCommand::SetAvatar(AvatarChange::Remove), cx)
                        }))
                        .child("Remove"),
                )
            })
            .into_any_element()
    }

    fn pick_banner(cx: &mut Context<Self>) {
        files::pick_one("Choose", cx, |_, path, cx| {
            Self::send(ProfileCommand::SetBanner(Some(path)), cx)
        });
    }

    fn render_banner(own: &OwnProfile, cx: &mut Context<Self>) -> AnyElement {
        let preview = own.banner.as_ref().map(|media| {
            let picture = cx.global::<ProfileStore>().banners.render(media);
            div()
                .relative()
                .flex_none()
                .w(px(card::WIDTH))
                .h(px(banner::HEIGHT))
                .rounded(px(theme::RADIUS))
                .bg(rgb(theme::FIELD))
                .children(picture.map(|picture| picture.rounded(px(theme::RADIUS))))
        });
        let change = if preview.is_some() { "Change" } else { "Add" };
        let remove = preview.is_some().then(|| {
            button("remove-banner", "Remove", ButtonKind::Quiet)
                .tab_index(0)
                .focus_visible(|style| style.underline())
                .on_click(cx.listener(|_, _, _, cx| {
                    Self::send(ProfileCommand::SetBanner(None), cx);
                }))
        });
        div()
            .flex()
            .flex_col()
            .gap(px(GAP))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(GAP))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child("Banner")
                            .child(hint("A wide picture at the top of your profile.")),
                    )
                    .children(remove)
                    .child(
                        button("change-banner", change, ButtonKind::Plain)
                            .tab_index(0)
                            .focus_visible(|style| style.underline())
                            .on_click(cx.listener(|_, _, _, cx| Self::pick_banner(cx))),
                    ),
            )
            .children(preview)
            .into_any_element()
    }

    fn render_presence(&self, chosen: Presence, cx: &mut Context<Self>) -> AnyElement {
        let choices: Vec<AnyElement> = PRESENCE_CHOICES
            .iter()
            .map(|(presence, label)| {
                let presence = *presence;
                let color = presence::color(presence).unwrap_or(theme::DIM);
                choice(*label, *label, presence == chosen)
                    .flex_row_reverse()
                    .gap(px(GAP))
                    .child(
                        div()
                            .flex_none()
                            .size(px(DOT_SIZE))
                            .rounded_full()
                            .bg(rgb(color)),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let status = this.known.as_ref().and_then(|own| own.status.clone());
                        let status = status.map(|status| status.to_string());
                        Self::send(ProfileCommand::SetPresence { presence, status }, cx);
                    }))
                    .into_any_element()
            })
            .collect();
        div()
            .flex()
            .flex_col()
            .gap(px(GAP))
            .child(div().flex().flex_wrap().gap(px(GAP)).children(choices))
            .when(chosen == Presence::Offline, |this| {
                this.child(hint("You look offline to everyone else."))
            })
            .child(self.status.clone())
            .into_any_element()
    }

    fn render_time(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .items_center()
            .gap(px(GAP * 2.0))
            .min_h(px(FOOTER_HEIGHT))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child("Show my local time")
                    .child(hint("People see what time it is for you.")),
            )
            .when(self.shows_time, |this| {
                this.child(div().flex_1().min_w_0().child(self.time_zone.clone()))
            })
            .child(
                switch("show-time", self.shows_time).on_click(cx.listener(|this, _, _, cx| {
                    this.shows_time = !this.shows_time;
                    cx.notify();
                })),
            )
            .into_any_element()
    }

    fn render_footer(
        &self,
        status: Option<SharedString>,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let changed = !self.changes(cx).is_empty();
        let text = status.or_else(|| changed.then(|| "You have unsaved changes.".into()))?;
        Some(
            div()
                .flex()
                .items_center()
                .gap(px(GAP))
                .h(px(FOOTER_HEIGHT))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(rgb(theme::TEXT_SECONDARY))
                        .child(text),
                )
                .when(changed, |this| {
                    this.child(
                        button("reset-profile", "Reset", ButtonKind::Quiet)
                            .on_click(cx.listener(|this, _, window, cx| this.reset(window, cx))),
                    )
                    .child(
                        button("save-profile", "Save", ButtonKind::Primary)
                            .on_click(cx.listener(|this, _, _, cx| this.save(cx))),
                    )
                })
                .into_any_element(),
        )
    }
}

fn texts(own: &OwnProfile) -> [String; 4] {
    let text = |value: &Option<std::sync::Arc<str>>| {
        value.as_deref().map(str::to_owned).unwrap_or_default()
    };
    let zone = own.time_zone.as_deref().map(str::to_owned);
    [
        text(&own.name),
        text(&own.pronouns),
        text(&own.status),
        zone.or_else(time::system_zone).unwrap_or_default(),
    ]
}

fn hint(text: &'static str) -> AnyElement {
    div()
        .whitespace_normal()
        .text_size(px(theme::SMALL_TEXT_SIZE))
        .text_color(rgb(theme::MUTED))
        .child(text)
        .into_any_element()
}

fn line() -> AnyElement {
    div().h(px(1.0)).bg(rgb(theme::LINE)).into_any_element()
}

impl Render for ProfileEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let store = cx.global::<ProfileStore>();
        let (support, status) = (store.support, store.status.clone());
        let Some(own) = store.own.clone() else {
            return hint("Loading your profile.");
        };
        let fields = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(GAP))
            .map(|this| {
                if support.display_name {
                    this.child(self.name.clone())
                } else {
                    this.child(own.name.clone().map(SharedString::from).unwrap_or_default())
                }
            })
            .when(support.pronouns, |this| this.child(self.pronouns.clone()))
            .child(
                div()
                    .truncate()
                    .text_size(px(theme::SMALL_TEXT_SIZE))
                    .text_color(rgb(theme::MUTED))
                    .child(SharedString::from(own.user_id.clone())),
            );
        let banner = support.banner.then(|| Self::render_banner(&own, cx));
        let presence = support
            .presence
            .then(|| self.render_presence(own.presence, cx));
        let time = support.time_zone.then(|| self.render_time(cx));
        div()
            .flex()
            .flex_col()
            .gap(px(PADDING))
            .p(px(PADDING))
            .rounded(px(theme::PANEL_RADIUS))
            .bg(rgb(theme::SURFACE))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(PADDING))
                    .child(Self::render_avatar(&own, support.avatar, cx))
                    .child(fields),
            )
            .children(banner.map(|banner| [line(), banner]).into_iter().flatten())
            .children(
                presence
                    .map(|presence| [line(), presence])
                    .into_iter()
                    .flatten(),
            )
            .children(time.map(|time| [line(), time]).into_iter().flatten())
            .children(
                self.render_footer(status, cx)
                    .map(|footer| [line(), footer])
                    .into_iter()
                    .flatten(),
            )
            .into_any_element()
    }
}
