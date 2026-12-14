use gpui::{
    AnyElement, App, AppContext, BorrowAppContext, Context, Entity, Window, div, prelude::*, px,
    rgb,
};
use kith_core::{AvatarChange, OwnProfile, Presence, ProfileCommand};

use crate::{
    files,
    input::TextInput,
    settings::controls::{block, group, note, row, titled},
    theme,
    ui::{ButtonKind, button, choice},
};

use super::{ProfileStore, card, time};

const FIELD_WIDTH: f32 = 220.0;
const GAP: f32 = 8.0;
const MIN_FORM_WIDTH: f32 = 420.0;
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
    filled: bool,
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
        Self {
            name: input("Display name", cx),
            pronouns: input("they/them", cx),
            time_zone: input("Europe/Rome", cx),
            status: input("What are you up to?", cx),
            filled: false,
        }
    }

    pub fn fill(&mut self, own: &OwnProfile, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.filled, true) {
            return;
        }
        let zone = own
            .time_zone
            .as_deref()
            .map(str::to_owned)
            .or_else(time::system_zone)
            .unwrap_or_default();
        let values = [
            (&self.name, own.name.as_deref().unwrap_or_default()),
            (&self.pronouns, own.pronouns.as_deref().unwrap_or_default()),
            (&self.time_zone, zone.as_str()),
            (&self.status, own.status.as_deref().unwrap_or_default()),
        ];
        for (input, value) in values {
            input.update(cx, |input, cx| input.set_text(value, window, cx));
        }
    }

    fn send(&self, command: ProfileCommand, cx: &mut Context<Self>) {
        cx.update_global::<ProfileStore, _>(|store, _| {
            store.status = Some("Saving...".into());
            store.client.profile(command);
        });
        cx.notify();
    }

    fn report(&self, status: &'static str, cx: &mut Context<Self>) {
        cx.update_global::<ProfileStore, _>(|store, _| store.status = Some(status.into()));
        cx.notify();
    }

    fn text(input: &Entity<TextInput>, cx: &App) -> String {
        input.read(cx).text().trim().to_owned()
    }

    fn save_time_zone(&mut self, cx: &mut Context<Self>) {
        let zone = Self::text(&self.time_zone, cx);
        if time::is_valid_zone(&zone) {
            self.send(ProfileCommand::SetTimeZone(Some(zone)), cx);
        } else {
            self.report(
                "That time zone isn't known. Use a name like Europe/Rome.",
                cx,
            );
        }
    }

    fn pick_avatar(&mut self, cx: &mut Context<Self>) {
        files::pick_one("Choose", cx, |this, path, cx| {
            this.send(ProfileCommand::SetAvatar(AvatarChange::Set(path)), cx)
        });
    }

    fn set_presence(&mut self, presence: Presence, status: Option<String>, cx: &mut Context<Self>) {
        self.send(ProfileCommand::SetPresence { presence, status }, cx);
    }

    fn field(input: &Entity<TextInput>) -> AnyElement {
        div()
            .w(px(FIELD_WIDTH))
            .child(input.clone())
            .into_any_element()
    }

    fn controls(children: impl IntoIterator<Item = AnyElement>) -> AnyElement {
        div()
            .flex()
            .items_center()
            .gap(px(GAP))
            .children(children)
            .into_any_element()
    }
}

impl Render for ProfileEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let store = cx.global::<ProfileStore>();
        let support = store.support;
        let status = store.status.clone();
        let chosen = store.own.as_ref().map(|own| own.presence);
        let preview = match &store.preview {
            Some((view, presence)) => {
                card::body(view, None, presence.as_ref(), &store.avatars).into_any_element()
            }
            None => block(vec![note("Loading your profile.")]),
        };
        let mut profile = Vec::new();
        if support.display_name {
            profile.push(row(
                "Display name",
                "Shown everywhere unless you set a space profile.",
                Self::controls([
                    Self::field(&self.name),
                    button("save-name", "Save", ButtonKind::Plain)
                        .on_click(cx.listener(|this, _, _, cx| {
                            let name = Self::text(&this.name, cx);
                            this.send(ProfileCommand::SetName(name), cx);
                        }))
                        .into_any_element(),
                ]),
            ));
        }
        if support.avatar {
            profile.push(row(
                "Picture",
                "A square image works best.",
                Self::controls([
                    button("change-avatar", "Change", ButtonKind::Plain)
                        .on_click(cx.listener(|this, _, _, cx| this.pick_avatar(cx)))
                        .into_any_element(),
                    button("remove-avatar", "Remove", ButtonKind::Plain)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.send(ProfileCommand::SetAvatar(AvatarChange::Remove), cx)
                        }))
                        .into_any_element(),
                ]),
            ));
        }
        if support.pronouns {
            profile.push(row(
                "Pronouns",
                "Leave empty to hide them.",
                Self::controls([
                    Self::field(&self.pronouns),
                    button("save-pronouns", "Save", ButtonKind::Plain)
                        .on_click(cx.listener(|this, _, _, cx| {
                            let pronouns = Self::text(&this.pronouns, cx);
                            let value = (!pronouns.is_empty()).then_some(pronouns);
                            this.send(ProfileCommand::SetPronouns(value), cx);
                        }))
                        .into_any_element(),
                ]),
            ));
        }
        if support.time_zone {
            profile.push(row(
                "Time zone",
                "Others see your local time on your profile.",
                Self::controls([
                    Self::field(&self.time_zone),
                    button("save-zone", "Save", ButtonKind::Plain)
                        .on_click(cx.listener(|this, _, _, cx| this.save_time_zone(cx)))
                        .into_any_element(),
                    button("remove-zone", "Hide", ButtonKind::Plain)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.send(ProfileCommand::SetTimeZone(None), cx)
                        }))
                        .into_any_element(),
                ]),
            ));
        }
        if profile.is_empty() {
            profile.push(note(
                "Your homeserver does not let you change your profile.",
            ));
        }
        let mut groups = vec![group("Profile", profile)];
        if support.presence {
            let choices = PRESENCE_CHOICES.iter().map(|(presence, label)| {
                let presence = *presence;
                choice(*label, *label, chosen == Some(presence))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let status = Self::text(&this.status, cx);
                        this.set_presence(presence, Some(status), cx);
                    }))
                    .into_any_element()
            });
            groups.push(group(
                "Status",
                vec![
                    row(
                        "Show me as",
                        "Invisible looks offline to everyone else.",
                        Self::controls(choices.collect::<Vec<_>>()),
                    ),
                    row(
                        "Status message",
                        "A short note next to your status.",
                        Self::controls([
                            Self::field(&self.status),
                            button("save-status", "Save", ButtonKind::Plain)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let status = Self::text(&this.status, cx);
                                    this.set_presence(
                                        chosen.unwrap_or(Presence::Online),
                                        Some(status),
                                        cx,
                                    );
                                }))
                                .into_any_element(),
                            button("clear-status", "Clear", ButtonKind::Quiet)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.status.update(cx, |input, cx| input.clear(window, cx));
                                    this.set_presence(chosen.unwrap_or(Presence::Online), None, cx);
                                }))
                                .into_any_element(),
                        ]),
                    ),
                ],
            ));
        }
        div()
            .flex()
            .flex_wrap()
            .items_start()
            .gap(px(GAP * 3.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(MIN_FORM_WIDTH))
                    .children(status.map(|status| {
                        div()
                            .mt(px(GAP * 2.0))
                            .px(px(GAP * 2.0))
                            .py(px(GAP))
                            .rounded(px(theme::RADIUS))
                            .bg(rgb(theme::FIELD))
                            .whitespace_normal()
                            .text_color(rgb(theme::TEXT_SECONDARY))
                            .child(status)
                    }))
                    .children(groups),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(card::WIDTH))
                    .child(titled("Preview", preview)),
            )
    }
}
