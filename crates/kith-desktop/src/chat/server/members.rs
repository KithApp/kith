use std::ops::Range;

use gpui::{
    AnyElement, Context, MouseButton, MouseDownEvent, SharedString, anchored, deferred, div,
    prelude::*, px, rgb, uniform_list,
};
use kith_core::{Membership, Moderation, Role, Roles};

use crate::{
    icons, people, skeleton, theme,
    ui::{menu_row, popover, tooltip},
};

use super::{
    super::ChatView,
    ServerAction,
    directory::{Directory, MemberRow, RoleMenu, role_name, role_options},
    form,
    panel::{Section, panel},
    shell::CONTENT_WIDTH,
};

const ROW_HEIGHT: f32 = 44.0;
const AVATAR_SIZE: f32 = 28.0;
const GAP: f32 = 8.0;
const ROLE_WIDTH: f32 = 120.0;
const ROLE_HEIGHT: f32 = 28.0;
const MENU_WIDTH: f32 = 200.0;
const MENU_PADDING: f32 = 6.0;
const SEARCH_WIDTH: f32 = 280.0;
const PAGE_RIGHT: f32 = 88.0;
const DISABLED_OPACITY: f32 = 0.45;

impl Directory {
    pub fn render_members(&self, roles: Option<&Roles>, cx: &mut Context<ChatView>) -> AnyElement {
        let mut filters: Vec<(Option<Role>, SharedString)> = vec![
            (None, "All".into()),
            (Some(Role::Admin), "Admins".into()),
            (Some(Role::Moderator), "Moderators".into()),
        ];
        if let Some(roles) = roles {
            filters.extend(
                roles
                    .custom
                    .iter()
                    .map(|role| (Some(Role::Custom(role.level)), role.name.clone().into())),
            );
        }
        filters.push((Some(Role::Member), "Members".into()));
        let list = uniform_list(
            "server-members",
            self.joined_count(),
            cx.processor(|this, range: Range<usize>, _, cx| {
                let client = this.client.clone();
                if let Some(panel) = panel(this) {
                    panel.directory.show(&range, &client);
                }
                render_rows(this, range, Section::Members, cx)
            }),
        )
        .flex_1();
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap(px(GAP))
            .mr(px(PAGE_RIGHT))
            .max_w(px(CONTENT_WIDTH))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(GAP * 2.0))
                    .child(
                        div()
                            .w(px(SEARCH_WIDTH))
                            .flex_none()
                            .child(self.search.clone()),
                    )
                    .child(div().flex_1())
                    .child(invite_button(cx)),
            )
            .child(form::choices(
                "member-filter",
                "",
                &filters,
                self.filter,
                true,
                |this, filter| {
                    if let Some(panel) = panel(this) {
                        panel.directory.filter = filter;
                        panel.directory.refilter();
                    }
                },
                cx,
            ))
            .child(div().flex().flex_col().flex_1().min_h_0().child(list))
            .into_any_element()
    }

    pub fn render_moderation(&self, section: Section, cx: &mut Context<ChatView>) -> AnyElement {
        let (count, empty) = match section {
            Section::Bans => (self.banned.len(), "No one is banned."),
            _ => (self.invited.len(), "No pending invites."),
        };
        let content = if count == 0 {
            div()
                .py(px(GAP))
                .text_color(rgb(theme::MUTED))
                .child(if self.loading {
                    "Loading members."
                } else {
                    empty
                })
                .into_any_element()
        } else {
            uniform_list(
                "server-moderation",
                count,
                cx.processor(move |this, range: Range<usize>, _, cx| {
                    render_rows(this, range, section, cx)
                }),
            )
            .flex_1()
            .into_any_element()
        };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap(px(GAP))
            .mr(px(PAGE_RIGHT))
            .max_w(px(CONTENT_WIDTH))
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .w(px(SEARCH_WIDTH))
                            .flex_none()
                            .child(self.search.clone()),
                    )
                    .child(div().flex_1())
                    .when(section == Section::Invites, |this| {
                        this.child(invite_button(cx))
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .when(count > 0, |this| this.flex_1())
                    .min_h_0()
                    .child(content),
            )
            .into_any_element()
    }

    pub fn render_role_menu(
        &self,
        roles: Option<&Roles>,
        cx: &mut Context<ChatView>,
    ) -> Option<AnyElement> {
        let menu = self.menu.as_ref()?;
        let roles = roles?;
        let items =
            role_options(Some(roles))
                .into_iter()
                .enumerate()
                .map(|(index, (level, name))| {
                    let allowed =
                        level != menu.level && roles.can_set_level(menu.level, menu.own, level);
                    let user_id = menu.user_id.clone();
                    menu_row(
                        ("role-option", index),
                        level == menu.level,
                        theme::TEXT_SECONDARY,
                    )
                    .when(!allowed && level != menu.level, |this| {
                        this.opacity(DISABLED_OPACITY).cursor_default()
                    })
                    .when(allowed, |this| {
                        this.on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(panel) = panel(this) {
                                panel.directory.menu = None;
                            }
                            this.set_member_level(user_id.clone(), level);
                            cx.notify();
                        }))
                    })
                    .child(name)
                });
        Some(
            deferred(
                anchored().position(menu.position).child(
                    popover("role-menu")
                        .w(px(MENU_WIDTH))
                        .p(px(MENU_PADDING))
                        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                            if let Some(panel) = panel(this) {
                                panel.directory.menu = None;
                            }
                            cx.notify();
                        }))
                        .children(items),
                ),
            )
            .into_any_element(),
        )
    }
}

fn render_rows(
    view: &mut ChatView,
    range: Range<usize>,
    section: Section,
    cx: &mut Context<ChatView>,
) -> Vec<AnyElement> {
    let Some(panel) = view.server.panel() else {
        return Vec::new();
    };
    let directory = &panel.directory;
    let roles = panel.roles.as_ref();
    let own_user = view.user_id.clone();
    let row_at = |position: usize| match section {
        Section::Bans => Some(&directory.rows[*directory.banned.get(position)?]),
        Section::Invites => Some(&directory.rows[*directory.invited.get(position)?]),
        _ => directory.joined_row(position),
    };
    let busy = panel.status.busy;
    range
        .map(|position| {
            let Some(row) = row_at(position) else {
                return skeleton::member_row(AVATAR_SIZE, ROW_HEIGHT);
            };
            let own = row.user_id == own_user;
            let actions = match section {
                Section::Bans => vec![unban_button(position, row, roles, busy, cx)],
                Section::Invites if row.member.membership == Membership::Knocking => {
                    answer_buttons(position, row, roles, busy, cx)
                }
                Section::Invites => vec![revoke_button(position, row, roles, busy, cx)],
                _ => member_actions(position, row, roles, own, busy, cx),
            };
            let detail: SharedString = match (section, &row.member.reason) {
                (Section::Bans, Some(reason)) => reason.clone().into(),
                (Section::Bans, None) => "No reason given".into(),
                (Section::Invites, reason) => match (row.member.membership, reason) {
                    (Membership::Knocking, Some(reason)) => {
                        format!("Asks to join: {reason}").into()
                    }
                    (Membership::Knocking, None) => "Asks to join".into(),
                    _ => row.user_id.clone(),
                },
                _ => row.user_id.clone(),
            };
            div()
                .id(("server-member", position))
                .w_full()
                .flex()
                .items_center()
                .gap(px(GAP))
                .h(px(ROW_HEIGHT))
                .px(px(GAP))
                .rounded(px(theme::RADIUS))
                .hover(|style| style.bg(rgb(theme::SURFACE)))
                .child(view.avatars.render(row.avatar(), AVATAR_SIZE))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(GAP))
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .flex_none()
                                .max_w_1_2()
                                .truncate()
                                .text_color(rgb(theme::TEXT))
                                .child(people::name(&row.member.user_id, row.name().clone(), cx)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(px(theme::SMALL_TEXT_SIZE))
                                .text_color(rgb(theme::MUTED))
                                .child(detail),
                        ),
                )
                .children(actions)
                .into_any_element()
        })
        .collect()
}

fn member_actions(
    position: usize,
    row: &MemberRow,
    roles: Option<&Roles>,
    own: bool,
    busy: bool,
    cx: &mut Context<ChatView>,
) -> Vec<AnyElement> {
    let level = row.member.power_level;
    let can_change = roles.is_some_and(|roles| {
        role_options(Some(roles))
            .iter()
            .any(|(option, _)| *option != level && roles.can_set_level(level, own, *option))
    }) && !busy;
    let can_kick = !own && !busy && roles.is_some_and(|roles| roles.can_kick(level));
    let can_ban = !own && !busy && roles.is_some_and(|roles| roles.can_ban(level));
    let user_id = row.member.user_id.clone();
    let role = div()
        .id(("member-role", position))
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .gap(px(GAP / 2.0))
        .w(px(ROLE_WIDTH))
        .px(px(GAP))
        .h(px(ROLE_HEIGHT))
        .rounded(px(theme::RADIUS))
        .bg(rgb(theme::FIELD))
        .text_size(px(theme::LABEL_TEXT_SIZE))
        .text_color(rgb(if can_change {
            theme::TEXT_SECONDARY
        } else {
            theme::DIM
        }))
        .tooltip(tooltip(if can_change {
            "Change role"
        } else {
            "You can't change this role"
        }))
        .when(can_change, |this| {
            let user_id = user_id.clone();
            this.cursor_pointer()
                .hover(|style| style.bg(rgb(theme::SELECTED)))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        if let Some(panel) = panel(this) {
                            panel.directory.menu = Some(RoleMenu {
                                user_id: user_id.clone(),
                                level,
                                own,
                                position: event.position,
                            });
                        }
                        cx.notify();
                    }),
                )
        })
        .child(div().min_w_0().truncate().child(role_name(level, roles)))
        .child(div().flex_none().child(icons::CHEVRON_DOWN))
        .into_any_element();
    let kick_user = user_id.clone();
    let name = people::name(&user_id, row.name().clone(), cx);
    let kick_name = name.clone();
    vec![
        role,
        form::icon_button(
            ("kick", position),
            icons::ACCOUNT_REMOVE,
            if can_kick {
                "Remove"
            } else {
                "You can't remove this person"
            },
            can_kick,
            Box::new(move |this, window, cx| {
                this.ask_in_panel(
                    kick_user.clone(),
                    kick_name.clone(),
                    Moderation::Kick,
                    window,
                    cx,
                )
            }),
            cx,
        ),
        form::icon_button(
            ("ban", position),
            icons::BAN,
            if can_ban {
                "Ban"
            } else {
                "You can't ban this person"
            },
            can_ban,
            Box::new(move |this, window, cx| {
                this.ask_in_panel(user_id.clone(), name.clone(), Moderation::Ban, window, cx)
            }),
            cx,
        ),
    ]
}

fn unban_button(
    position: usize,
    row: &MemberRow,
    roles: Option<&Roles>,
    busy: bool,
    cx: &mut Context<ChatView>,
) -> AnyElement {
    let allowed = !busy && roles.is_some_and(|roles| roles.own_level >= roles.ban);
    let user_id = row.member.user_id.clone();
    form::button(
        ("unban", position),
        "Unban",
        false,
        allowed,
        Box::new(move |this, _, _| this.moderate(user_id.clone(), Moderation::Unban)),
        cx,
    )
}

fn answer_buttons(
    position: usize,
    row: &MemberRow,
    roles: Option<&Roles>,
    busy: bool,
    cx: &mut Context<ChatView>,
) -> Vec<AnyElement> {
    let allowed = !busy && roles.is_some_and(|roles| roles.own_level >= roles.kick);
    let user_id = row.member.user_id.clone();
    vec![
        form::button(
            ("accept", position),
            "Let in",
            false,
            !busy,
            Box::new(move |this, _, _| this.let_in(user_id.clone())),
            cx,
        ),
        {
            let user_id = row.member.user_id.clone();
            form::button(
                ("decline", position),
                "Decline",
                false,
                allowed,
                Box::new(move |this, _, _| this.moderate(user_id.clone(), Moderation::Kick)),
                cx,
            )
        },
    ]
}

fn revoke_button(
    position: usize,
    row: &MemberRow,
    roles: Option<&Roles>,
    busy: bool,
    cx: &mut Context<ChatView>,
) -> AnyElement {
    let allowed = !busy
        && roles.is_some_and(|roles| {
            roles.own_level >= roles.kick && row.member.power_level < roles.own_level
        });
    let user_id = row.member.user_id.clone();
    form::button(
        ("revoke", position),
        "Withdraw",
        false,
        allowed,
        Box::new(move |this, _, _| this.moderate(user_id.clone(), Moderation::Kick)),
        cx,
    )
}

fn invite_button(cx: &mut Context<ChatView>) -> AnyElement {
    form::button(
        "panel-invite",
        "Invite people",
        false,
        true,
        Box::new(|this, window, cx| {
            if let Some(room_id) = panel(this).map(|panel| panel.room_id.clone()) {
                this.server_action(ServerAction::Invite { room_id }, window, cx)
            }
        }),
        cx,
    )
}
