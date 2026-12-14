use gpui::{AnyElement, Context, Div, div, img, prelude::*, px, rgb};
use kith_core::{Access, AvatarChange, History, RoomSettings};

use crate::{
    avatar::Avatar,
    theme,
    ui::{self, ButtonKind, radio, section_label},
};

use super::{
    super::{
        ChatView,
        menu::{Confirm, ConfirmAction},
    },
    form,
    panel::{ServerPanel, panel},
    shell::CONTENT_WIDTH,
};

const UPGRADE_HINT: &str =
    "The old one closes and stays readable. People follow with one click, and you can't go back.";
const IMAGE_SIZE: f32 = 88.0;
const IMAGE_GAP: f32 = 20.0;
const FIELD_GAP: f32 = 20.0;
const TOPIC_HEIGHT: f32 = 76.0;
const OPTION_GAP: f32 = 6.0;
const OPTION_PADDING_X: f32 = 12.0;
const OPTION_PADDING_Y: f32 = 10.0;
const RADIO_TOP: f32 = 2.0;
const BAR_HEIGHT: f32 = 48.0;
const BAR_BOTTOM: f32 = 28.0;
const BAR_PADDING: f32 = 16.0;
const ACCESS: [(Access, &str, &str); 4] = [
    (
        Access::InviteOnly,
        "Invite only",
        "People need an invite from an admin or moderator.",
    ),
    (
        Access::Public,
        "Anyone with the link",
        "Anyone on any homeserver can join, no invite needed.",
    ),
    (
        Access::Knock,
        "Ask to join",
        "Anyone can ask, and an admin or moderator lets them in.",
    ),
    (
        Access::ServerMembers,
        "Members of another space",
        "People in a space you pick can join without an invite.",
    ),
];
const HISTORY: [(History, &str); 4] = [
    (History::Anyone, "Anyone"),
    (History::Members, "Members"),
    (History::SinceInvited, "Since invited"),
    (History::SinceJoined, "Since joined"),
];

impl ServerPanel {
    pub fn render_overview(&self, view: &ChatView, cx: &mut Context<ChatView>) -> AnyElement {
        let overview = &self.overview;
        let Some(settings) = &overview.settings else {
            return form::help("Loading the settings.");
        };
        let editable = settings.can_edit && !self.status.busy;
        let mut access = div()
            .flex()
            .flex_col()
            .gap(px(OPTION_GAP))
            .child(form::label("Who can join"));
        for (index, (option, title, help)) in ACCESS.into_iter().enumerate() {
            let selected =
                overview.access == option || option == Access::ServerMembers && overview.by_space();
            access = access.child(option_row(
                index, title, help, selected, editable, option, cx,
            ));
        }
        if overview.by_space() {
            access = access.child(self.render_allowed(view, editable, cx));
        }
        let content = div()
            .id("overview-content")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(FIELD_GAP))
                    .w(px(CONTENT_WIDTH))
                    .max_w_full()
                    .pb(px(FIELD_GAP))
                    .child(self.render_image(view, settings, editable, cx))
                    .child(form::field(
                        if settings.is_space {
                            "Space name"
                        } else {
                            "Room name"
                        },
                        &overview.name,
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(OPTION_GAP))
                            .child(form::label("Topic"))
                            .child(
                                div()
                                    .min_h(px(TOPIC_HEIGHT))
                                    .rounded(px(theme::RADIUS))
                                    .bg(rgb(theme::FIELD))
                                    .child(overview.topic.clone()),
                            ),
                    )
                    .child(access)
                    .child(form::choices(
                        "settings-history",
                        "Who can read old messages",
                        &HISTORY,
                        overview.history,
                        editable,
                        |this, history| {
                            if let Some(panel) = panel(this) {
                                panel.overview.history = history;
                            }
                        },
                        cx,
                    ))
                    .child(form::toggle(
                        "settings-guests",
                        "Guests can join without an account",
                        overview.guests,
                        editable,
                        |this| {
                            if let Some(panel) = panel(this) {
                                panel.overview.guests = !panel.overview.guests;
                            }
                        },
                        cx,
                    ))
                    .when(!settings.is_space, |this| {
                        this.child(
                            div()
                                .child(form::toggle(
                                    "settings-encrypted",
                                    "End-to-end encryption",
                                    overview.encrypted,
                                    editable && !settings.encrypted,
                                    |this| {
                                        if let Some(panel) = panel(this) {
                                            panel.overview.encrypted = !panel.overview.encrypted;
                                        }
                                    },
                                    cx,
                                ))
                                .child(form::help("It can't be turned off once it is on.")),
                        )
                    })
                    .child(self.render_version(settings, cx))
                    .when(!settings.can_edit, |this| {
                        this.child(form::help("You need a higher role to change this."))
                    }),
            );
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(content)
            .when(settings.can_edit && overview.changed(cx), |this| {
                this.child(render_save_bar(self.status.busy, cx))
            })
            .into_any_element()
    }

    fn render_image(
        &self,
        view: &ChatView,
        settings: &RoomSettings,
        editable: bool,
        cx: &mut Context<ChatView>,
    ) -> Div {
        let avatar = |media| {
            view.avatars
                .render(&Avatar::new(&self.room_id, media), IMAGE_SIZE)
        };
        let chosen = match (&self.overview.avatar, &self.overview.uploaded) {
            (AvatarChange::Keep, Some(path)) => AvatarChange::Set(path.clone()),
            (change, _) => change.clone(),
        };
        let (image, removable) = match chosen {
            AvatarChange::Keep => (avatar(settings.avatar.clone()), settings.avatar.is_some()),
            AvatarChange::Remove => (avatar(None), false),
            AvatarChange::Set(path) => (
                img(path)
                    .size(px(IMAGE_SIZE))
                    .flex_none()
                    .rounded(px(theme::PANEL_RADIUS))
                    .object_fit(gpui::ObjectFit::Cover)
                    .into_any_element(),
                true,
            ),
        };
        div()
            .flex()
            .items_center()
            .gap(px(IMAGE_GAP))
            .child(image)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(px(OPTION_GAP))
                    .child(form::button(
                        "upload-image",
                        "Upload image",
                        false,
                        editable,
                        Box::new(|this, _, cx| this.pick_avatar(cx)),
                        cx,
                    ))
                    .when(removable && editable, |this| {
                        this.child(
                            ui::button("remove-image", "Remove image", ButtonKind::Quiet)
                                .h(px(FIELD_GAP))
                                .px_0()
                                .text_size(px(theme::LABEL_TEXT_SIZE))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(panel) = panel(this) {
                                        panel.overview.avatar = AvatarChange::Remove;
                                    }
                                    cx.notify();
                                })),
                        )
                    }),
            )
    }

    fn render_version(&self, settings: &RoomSettings, cx: &mut Context<ChatView>) -> Div {
        let newer = settings
            .newest_version
            .clone()
            .filter(|_| settings.can_upgrade);
        let room_id = self.room_id.clone();
        let title = self.title.clone();
        div()
            .flex()
            .items_center()
            .gap(px(OPTION_PADDING_X))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(format!("Version {}", settings.version))
                    .child(form::help(if newer.is_some() {
                        "A newer version is available. An upgrade makes a new one and moves people over."
                    } else {
                        "This is how the homeserver handles it. Nothing to do here."
                    })),
            )
            .children(newer.map(|version| {
                form::button(
                    "upgrade-room",
                    "Upgrade",
                    false,
                    !self.status.busy,
                    Box::new(move |this, _, _| {
                        this.confirm = Some(Confirm {
                            title: format!("Upgrade {title}?").into(),
                            hint: UPGRADE_HINT,
                            button: "Upgrade",
                            action: ConfirmAction::Upgrade {
                                room_id: room_id.clone(),
                                version: version.to_string(),
                            },
                        });
                    }),
                    cx,
                )
            }))
    }

    fn render_allowed(
        &self,
        view: &ChatView,
        editable: bool,
        cx: &mut Context<ChatView>,
    ) -> AnyElement {
        let spaces: Vec<AnyElement> = view
            .spaces
            .iter()
            .filter(|space| space.id != self.room_id)
            .enumerate()
            .map(|(index, space)| {
                let picked = self.overview.allowed.contains(&space.id);
                let id = space.id.clone();
                div()
                    .flex()
                    .items_center()
                    .gap(px(OPTION_PADDING_X))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(space.name.to_string()),
                    )
                    .child(form::enable(
                        ui::switch(("allowed-space", index), picked),
                        editable,
                        Box::new(move |this, _, _| {
                            if let Some(panel) = panel(this) {
                                let allowed = &mut panel.overview.allowed;
                                if picked {
                                    allowed.retain(|space| *space != id);
                                } else {
                                    allowed.push(id.clone());
                                }
                            }
                        }),
                        cx,
                    ))
                    .into_any_element()
            })
            .collect();
        if spaces.is_empty() {
            return form::help("You are in no other space yet.");
        }
        div()
            .flex()
            .flex_col()
            .gap(px(OPTION_PADDING_Y))
            .pt(px(OPTION_GAP))
            .child(section_label().child("Spaces whose members can join"))
            .children(spaces)
            .child(form::toggle(
                "access-others-ask",
                "Other people can ask to join",
                self.overview.access == Access::KnockOrServerMembers,
                editable,
                |this| {
                    if let Some(panel) = panel(this) {
                        let access = &mut panel.overview.access;
                        *access = if *access == Access::KnockOrServerMembers {
                            Access::ServerMembers
                        } else {
                            Access::KnockOrServerMembers
                        };
                    }
                },
                cx,
            ))
            .into_any_element()
    }
}

pub(super) fn option_row(
    index: usize,
    title: &'static str,
    help: &'static str,
    selected: bool,
    editable: bool,
    access: Access,
    cx: &mut Context<ChatView>,
) -> AnyElement {
    div()
        .id(("access", index))
        .flex()
        .items_start()
        .gap(px(OPTION_PADDING_X))
        .px(px(OPTION_PADDING_X))
        .py(px(OPTION_PADDING_Y))
        .rounded(px(theme::RADIUS))
        .bg(rgb(theme::FIELD))
        .when(editable, |this| {
            this.cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(panel) = panel(this) {
                        panel.overview.access = access;
                    }
                    cx.notify();
                }))
        })
        .child(radio(selected).mt(px(RADIO_TOP)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().text_color(rgb(theme::TEXT_BRIGHT)).child(title))
                .child(form::help(help)),
        )
        .into_any_element()
}

fn render_save_bar(busy: bool, cx: &mut Context<ChatView>) -> AnyElement {
    div()
        .flex()
        .flex_none()
        .mt(px(BAR_PADDING / 2.0))
        .mb(px(BAR_BOTTOM))
        .items_center()
        .gap(px(OPTION_PADDING_X))
        .w(px(CONTENT_WIDTH))
        .max_w_full()
        .h(px(BAR_HEIGHT))
        .pl(px(BAR_PADDING))
        .pr(px(BAR_PADDING / 2.0))
        .rounded(px(theme::PANEL_RADIUS))
        .bg(rgb(theme::FIELD))
        .child(div().flex_1().child("You have unsaved changes"))
        .child(
            ui::button("settings-reset", "Reset", ButtonKind::Quiet).on_click(cx.listener(
                |this, _, window, cx| {
                    if let Some(panel) = panel(this) {
                        panel.overview.reset(window, cx);
                    }
                    cx.notify();
                },
            )),
        )
        .child(form::button(
            "settings-save",
            if busy { "Saving" } else { "Save changes" },
            true,
            !busy,
            Box::new(|this, _, cx| this.save_settings(cx)),
            cx,
        ))
        .into_any_element()
}
