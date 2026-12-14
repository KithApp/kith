use std::sync::Arc;

use gpui::{Div, FontWeight, Pixels, Point, SharedString, div, prelude::*, px, rgb};
use jiff::{Timestamp, tz::TimeZone};
use kith_core::{OwnProfile, Role, UserCard};

use crate::{
    avatar::{Avatar, Avatars},
    theme,
};

use super::{
    presence::{self, PresenceLine},
    time,
};

pub const WIDTH: f32 = 300.0;
const AVATAR_SIZE: f32 = 64.0;
const PADDING: f32 = 16.0;
const SECTION_GAP: f32 = 12.0;
const ROW_GAP: f32 = 8.0;
const LINE_GAP: f32 = 4.0;
const LABEL_WIDTH: f32 = 112.0;
const DOT_SIZE: f32 = 8.0;
const MAX_LISTED: usize = 4;

pub struct CardView {
    pub name: SharedString,
    pub user_id: SharedString,
    avatar: Avatar,
    nickname: Option<(&'static str, SharedString)>,
    pronouns: Option<SharedString>,
    local_time: Option<SharedString>,
    role: Option<SharedString>,
    member_since: Option<SharedString>,
    mutual_servers: Option<SharedString>,
    mutual_direct: Option<SharedString>,
}

pub struct OpenCard {
    pub user_id: Arc<str>,
    pub position: Point<Pixels>,
    pub server_id: Option<Arc<str>>,
    pub view: CardView,
    pub presence: Option<PresenceLine>,
}

impl CardView {
    pub fn placeholder(user_id: &str, name: SharedString, avatar: Avatar) -> Self {
        Self {
            name,
            user_id: SharedString::from(user_id.to_owned()),
            avatar,
            nickname: None,
            pronouns: None,
            local_time: None,
            role: None,
            member_since: None,
            mutual_servers: None,
            mutual_direct: None,
        }
    }

    pub fn from_card(
        card: &UserCard,
        in_server: bool,
        zone: &TimeZone,
        clock_24h: bool,
        now: Timestamp,
    ) -> Self {
        let name: SharedString = card.name.as_ref().unwrap_or(&card.user_id).clone().into();
        let media = card.room_avatar.clone().or_else(|| card.avatar.clone());
        let nickname_label = if in_server {
            "Space nickname"
        } else {
            "Room nickname"
        };
        let avatar = Avatar::new(&card.user_id, media);
        Self {
            nickname: card
                .room_name
                .clone()
                .map(|nickname| (nickname_label, nickname.into())),
            pronouns: card.pronouns.clone().map(SharedString::from),
            local_time: card
                .time_zone
                .as_deref()
                .and_then(|zone| time::local_time(zone, now, clock_24h)),
            role: card
                .power_level
                .map(|level| role_label(level, card.custom_role.as_deref())),
            member_since: card
                .member_since_ms
                .and_then(|since| time::date(since, zone)),
            mutual_servers: listed(&card.mutual_servers),
            mutual_direct: listed(&card.mutual_direct),
            ..Self::placeholder(&card.user_id, name, avatar)
        }
    }

    pub fn own(own: &OwnProfile, clock_24h: bool, now: Timestamp) -> Self {
        let name: SharedString = own.name.as_ref().unwrap_or(&own.user_id).clone().into();
        let avatar = Avatar::new(&own.user_id, own.avatar.clone());
        Self {
            pronouns: own.pronouns.clone().map(SharedString::from),
            local_time: own
                .time_zone
                .as_deref()
                .and_then(|zone| time::local_time(zone, now, clock_24h)),
            ..Self::placeholder(&own.user_id, name, avatar)
        }
    }
}

pub fn role_label(level: i64, custom: Option<&str>) -> SharedString {
    match (custom, Role::for_level(level)) {
        (Some(name), _) => SharedString::from(name.to_owned()),
        (None, Role::Admin) => "Admin".into(),
        (None, Role::Moderator) => "Moderator".into(),
        (None, Role::Member) => "Member".into(),
        (None, Role::Custom(level)) => format!("Level {level}").into(),
    }
}

fn listed(names: &[Arc<str>]) -> Option<SharedString> {
    let shown = names.iter().take(MAX_LISTED).map(|name| &**name);
    let mut text = shown.collect::<Vec<_>>().join(", ");
    if names.len() > MAX_LISTED {
        text.push_str(&format!(" and {} more", names.len() - MAX_LISTED));
    }
    (!names.is_empty()).then(|| text.into())
}

pub fn body(
    view: &CardView,
    nickname: Option<&Arc<str>>,
    presence: Option<&PresenceLine>,
    avatars: &Avatars,
) -> Div {
    let details = [
        view.nickname
            .as_ref()
            .map(|(label, nickname)| (*label, nickname)),
        view.local_time.as_ref().map(|local| ("Local time", local)),
        view.role.as_ref().map(|role| ("Role", role)),
        view.member_since
            .as_ref()
            .map(|since| ("Member since", since)),
        view.mutual_servers
            .as_ref()
            .map(|servers| ("Mutual spaces", servers)),
        view.mutual_direct
            .as_ref()
            .map(|direct| ("Mutual DMs", direct)),
    ]
    .into_iter()
    .flatten()
    .map(|(label, value)| detail(label, value))
    .collect::<Vec<_>>();
    let status = presence.and_then(|line| line.status.clone());
    div()
        .flex()
        .flex_col()
        .gap(px(SECTION_GAP))
        .w(px(WIDTH))
        .p(px(PADDING))
        .rounded(px(theme::PANEL_RADIUS))
        .bg(rgb(theme::SURFACE))
        .text_size(px(theme::TEXT_SIZE))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(SECTION_GAP))
                .child(avatars.render(&view.avatar, AVATAR_SIZE))
                .child(identity(view, nickname, presence)),
        )
        .children(status.map(|status| {
            div()
                .whitespace_normal()
                .text_color(rgb(theme::TEXT))
                .child(status)
        }))
        .when(!details.is_empty(), |this| {
            this.child(div().h(px(1.0)).bg(rgb(theme::LINE)))
                .child(div().flex().flex_col().gap(px(ROW_GAP)).children(details))
        })
}

fn identity(view: &CardView, nickname: Option<&Arc<str>>, presence: Option<&PresenceLine>) -> Div {
    let small = |text: SharedString, color: u32| {
        div()
            .truncate()
            .text_size(px(theme::SMALL_TEXT_SIZE))
            .text_color(rgb(color))
            .child(text)
    };
    let presence = presence.map(|line| {
        div()
            .flex()
            .items_center()
            .gap(px(ROW_GAP))
            .text_size(px(theme::SMALL_TEXT_SIZE))
            .text_color(rgb(theme::TEXT_SECONDARY))
            .children(presence::color(line.presence).map(|color| {
                div()
                    .flex_none()
                    .size(px(DOT_SIZE))
                    .rounded_full()
                    .bg(rgb(color))
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .whitespace_normal()
                    .child(line.label.clone()),
            )
    });
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(LINE_GAP))
        .child(
            div()
                .truncate()
                .text_size(px(theme::TITLE_TEXT_SIZE))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::TEXT_BRIGHT))
                .child(nickname.map_or_else(|| view.name.clone(), SharedString::from)),
        )
        .when(nickname.is_some(), |this| {
            this.child(small(view.name.clone(), theme::TEXT_SECONDARY))
        })
        .child(small(view.user_id.clone(), theme::MUTED))
        .children(
            view.pronouns
                .clone()
                .map(|pronouns| small(pronouns, theme::TEXT_SECONDARY)),
        )
        .children(presence)
}

fn detail(label: &'static str, value: &SharedString) -> Div {
    div()
        .flex()
        .gap(px(ROW_GAP))
        .child(
            div()
                .flex_none()
                .w(px(LABEL_WIDTH))
                .text_color(rgb(theme::MUTED))
                .child(label),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .whitespace_normal()
                .text_color(rgb(theme::TEXT))
                .child(value.clone()),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_levels_map_to_role_names() {
        assert_eq!(role_label(100, None).as_ref(), "Admin");
        assert_eq!(role_label(50, None).as_ref(), "Moderator");
        assert_eq!(role_label(0, None).as_ref(), "Member");
        assert_eq!(role_label(25, None).as_ref(), "Level 25");
        assert_eq!(role_label(25, Some("Helper")).as_ref(), "Helper");
    }

    #[test]
    fn long_mutual_lists_are_shortened() {
        let names: Vec<Arc<str>> = ["a", "b", "c", "d", "e", "f"]
            .into_iter()
            .map(Arc::from)
            .collect();
        assert_eq!(listed(&names).as_deref(), Some("a, b, c, d and 2 more"));
        assert_eq!(listed(&names[..2]).as_deref(), Some("a, b"));
        assert_eq!(listed(&[]), None);
    }
}
