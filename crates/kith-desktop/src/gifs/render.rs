use gpui::{App, Context, KeyBinding, Window, actions, div, prelude::*, px, rgb};

use crate::{
    theme,
    ui::{choice, is_compact},
};

use super::{CHAT_CONTEXT, CONTEXT, GifBrowser, SEARCH_CONTEXT, VIEWS, layout::Direction};

const VIEW_GAP: f32 = 8.0;
const VIEW_PADDING: f32 = 12.0;

actions!(
    gifs,
    [
        ToggleGifs,
        CloseGifs,
        NextView,
        PreviousView,
        MoveUp,
        MoveDown,
        MoveLeft,
        MoveRight,
        SendGif,
        SendGifKeepOpen,
        InsertGif,
        ToggleFavorite,
        TagGif
    ]
);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("ctrl-shift-g", ToggleGifs, Some(CHAT_CONTEXT)),
        KeyBinding::new("escape", CloseGifs, Some(CONTEXT)),
        KeyBinding::new("tab", NextView, Some(CONTEXT)),
        KeyBinding::new("shift-tab", PreviousView, Some(CONTEXT)),
        KeyBinding::new("ctrl-s", ToggleFavorite, Some(CONTEXT)),
        KeyBinding::new("ctrl-t", TagGif, Some(CONTEXT)),
    ]);
    let search = format!("{SEARCH_CONTEXT} > TextInput");
    for context in [CONTEXT, search.as_str()] {
        cx.bind_keys([
            KeyBinding::new("up", MoveUp, Some(context)),
            KeyBinding::new("down", MoveDown, Some(context)),
            KeyBinding::new("left", MoveLeft, Some(context)),
            KeyBinding::new("right", MoveRight, Some(context)),
            KeyBinding::new("enter", SendGif, Some(context)),
            KeyBinding::new("ctrl-enter", SendGifKeepOpen, Some(context)),
            KeyBinding::new("shift-enter", InsertGif, Some(context)),
        ]);
    }
}

impl GifBrowser {
    fn render_views(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_none()
            .gap(px(VIEW_GAP))
            .p(px(VIEW_PADDING))
            .children(VIEWS.map(|view| {
                choice(view.label(), view.label(), self.view == view).on_click(
                    cx.listener(move |this, _, window, cx| this.set_view(view, window, cx)),
                )
            }))
    }
}

impl Render for GifBrowser {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.open {
            return div().into_any_element();
        }
        let compact = is_compact(window);
        let sidebar = self.render_sidebar(cx);
        let header = self.render_header(cx);
        let chips = self.render_chips(cx);
        let grid = self.render_grid(cx);
        let tagging = self.render_tagging(cx);
        let panel = self.render_panel(cx);
        div()
            .id("gif-browser")
            .key_context(CONTEXT)
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|this, _: &CloseGifs, window, cx| this.escape(window, cx)))
            .on_action(cx.listener(|this, _: &NextView, window, cx| this.step_view(1, window, cx)))
            .on_action(cx.listener(|this, _: &PreviousView, window, cx| {
                this.step_view(VIEWS.len() - 1, window, cx)
            }))
            .on_action(cx.listener(|this, _: &MoveUp, _, cx| this.step(Direction::Up, cx)))
            .on_action(cx.listener(|this, _: &MoveDown, _, cx| this.step(Direction::Down, cx)))
            .on_action(cx.listener(|this, _: &MoveLeft, _, cx| this.step(Direction::Left, cx)))
            .on_action(cx.listener(|this, _: &MoveRight, _, cx| this.step(Direction::Right, cx)))
            .on_action(cx.listener(|this, _: &SendGif, window, cx| {
                this.activate_focused(false, false, window, cx)
            }))
            .on_action(cx.listener(|this, _: &SendGifKeepOpen, window, cx| {
                this.activate_focused(false, true, window, cx)
            }))
            .on_action(cx.listener(|this, _: &InsertGif, window, cx| {
                this.activate_focused(true, false, window, cx)
            }))
            .on_action(cx.listener(|this, _: &ToggleFavorite, _, cx| {
                if let Some(gif) = this
                    .focused
                    .and_then(|index| this.items.get(index))
                    .cloned()
                {
                    this.toggle_favorite(gif);
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &TagGif, window, cx| {
                if let Some(gif) = this
                    .focused
                    .and_then(|index| this.items.get(index))
                    .cloned()
                {
                    this.open_tagging(vec![gif], window, cx);
                }
            }))
            .occlude()
            .absolute()
            .inset_0()
            .flex()
            .bg(rgb(theme::BACKGROUND))
            .when(!compact, |this| this.child(sidebar))
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(header)
                    .when(compact, |this| this.child(self.render_views(cx)))
                    .children(chips)
                    .children(self.render_status())
                    .child(grid)
                    .when(!compact, |this| this.child(self.render_footer()))
                    .children(tagging)
                    .children(panel),
            )
            .into_any_element()
    }
}
