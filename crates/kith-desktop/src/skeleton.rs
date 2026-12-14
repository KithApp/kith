use std::{borrow::Cow, ops::Range, time::Duration};

use gpui::{
    AnyElement, AssetSource, Easing, Result, SharedString, Svg, TimedTransformation,
    Transformation, div, prelude::*, px, rgb, svg,
};

use crate::theme;

const PERIOD: Duration = Duration::from_millis(1800);
const MAX_FPS: f32 = 20.0;
const FADED: f32 = 0.35;
const MESSAGE_WIDTH: f32 = 360.0;
const MESSAGE_HEIGHT: f32 = 40.0;
const MESSAGE_PADDING: f32 = 20.0;
const MESSAGE_GAP: f32 = 14.0;
const MESSAGE_ROWS: usize = 12;
const MEMBER_WIDTH: f32 = 160.0;
const MEMBER_HEIGHT: f32 = 24.0;
const MEMBER_PADDING: f32 = 12.0;
const MEMBER_GAP: f32 = 8.0;
const MEMBER_ROWS: usize = 12;
const DOTS_WIDTH: f32 = 40.0;
const DOTS_HEIGHT: f32 = 8.0;

const SHAPES: [(&str, &[u8]); 7] = [
    (
        "skeleton/message-1.svg",
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 360 40"><rect width="36" height="36" rx="2"/><rect x="48" y="2" width="88" height="10"/><rect x="48" y="20" width="280" height="8"/><rect x="48" y="32" width="184" height="8"/></svg>"#,
    ),
    (
        "skeleton/message-2.svg",
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 360 40"><rect width="36" height="36" rx="2"/><rect x="48" y="2" width="64" height="10"/><rect x="48" y="20" width="224" height="8"/></svg>"#,
    ),
    (
        "skeleton/message-3.svg",
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 360 40"><rect width="36" height="36" rx="2"/><rect x="48" y="2" width="112" height="10"/><rect x="48" y="20" width="304" height="8"/><rect x="48" y="32" width="120" height="8"/></svg>"#,
    ),
    (
        "skeleton/member-1.svg",
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 160 24"><rect width="24" height="24" rx="2"/><rect x="32" y="8" width="72" height="8"/></svg>"#,
    ),
    (
        "skeleton/member-2.svg",
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 160 24"><rect width="24" height="24" rx="2"/><rect x="32" y="8" width="104" height="8"/></svg>"#,
    ),
    (
        "skeleton/member-3.svg",
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 160 24"><rect width="24" height="24" rx="2"/><rect x="32" y="8" width="56" height="8"/></svg>"#,
    ),
    (
        "skeleton/dots.svg",
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 8"><rect width="8" height="8"/><rect x="16" width="8" height="8"/><rect x="32" width="8" height="8"/></svg>"#,
    ),
];
const MESSAGES: Range<usize> = 0..3;
const MEMBERS: Range<usize> = 3..6;
const DOTS: usize = 6;

const SVG_TEXT_FONT: &str = "fonts/ibm-plex-sans/IBMPlexSans-Regular.ttf";

pub struct Shapes;

impl AssetSource for Shapes {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == SVG_TEXT_FONT {
            return Ok(Some(Cow::Borrowed(theme::TEXT_FONT_FILE)));
        }
        Ok(SHAPES
            .iter()
            .find(|(name, _)| *name == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, _: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

fn pulse(shape: usize, color: u32) -> Svg {
    svg()
        .path(SHAPES[shape].0)
        .flex_none()
        .text_color(rgb(color))
        .with_timed_transformation(
            TimedTransformation::new(PERIOD)
                .from(Transformation::alpha(FADED))
                .to(Transformation::alpha(1.0))
                .with_alpha_easing(Easing::EaseInOut)
                .alternate()
                .with_max_fps(MAX_FPS),
        )
}

pub fn messages() -> AnyElement {
    div()
        .flex()
        .flex_col()
        .justify_end()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .gap(px(MESSAGE_GAP))
        .p(px(MESSAGE_PADDING))
        .children(MESSAGES.cycle().take(MESSAGE_ROWS).map(|shape| {
            pulse(shape, theme::SELECTED)
                .w(px(MESSAGE_WIDTH))
                .h(px(MESSAGE_HEIGHT))
        }))
        .into_any_element()
}

pub fn members() -> AnyElement {
    div()
        .flex()
        .flex_col()
        .overflow_hidden()
        .gap(px(MEMBER_GAP))
        .p(px(MEMBER_PADDING))
        .children(MEMBERS.cycle().take(MEMBER_ROWS).map(|shape| {
            pulse(shape, theme::SELECTED)
                .w(px(MEMBER_WIDTH))
                .h(px(MEMBER_HEIGHT))
        }))
        .into_any_element()
}

pub fn member_row(avatar: f32, height: f32) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(MEMBER_GAP))
        .h(px(height))
        .px(px(MEMBER_GAP))
        .child(
            div()
                .size(px(avatar))
                .rounded(px(theme::RADIUS))
                .bg(rgb(theme::FIELD)),
        )
        .child(
            div()
                .w(px(MEMBER_WIDTH / 2.0))
                .h(px(DOTS_HEIGHT))
                .bg(rgb(theme::FIELD)),
        )
        .into_any_element()
}

pub fn dots() -> Svg {
    pulse(DOTS, theme::MUTED)
        .w(px(DOTS_WIDTH))
        .h(px(DOTS_HEIGHT))
}
