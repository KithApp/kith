use std::sync::Arc;

use gpui::{
    AnyElement, Context, FontWeight, Pixels, SharedString, Window, div, prelude::*, px, rgb,
};
use rustc_hash::FxHashSet;

use crate::{
    icons,
    settings::Settings,
    theme,
    ui::{icon_button, is_compact},
};

use super::{ChatView, compose::Compose, header, server::group_digits};

pub const MEMBERS_WIDTH: f32 = 236.0;
const MESSAGES_WIDTH: f32 = 360.0;
const NARROW_WINDOW: f32 = 900.0;
const PADDING: f32 = 14.0;
const GAP: f32 = 8.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SideView {
    Members,
    Pins,
    Threads,
    Thread,
    Search,
    Sounds,
}

#[derive(Default)]
pub struct Side {
    height: Pixels,
    narrow: bool,
    compact: bool,
    rooms_over: bool,
    members_over: bool,
    sounds: bool,
    direct: FxHashSet<Arc<str>>,
}

impl SideView {
    pub fn width(self) -> f32 {
        match self {
            Self::Members => MEMBERS_WIDTH,
            _ => MESSAGES_WIDTH,
        }
    }
}

impl ChatView {
    pub fn side_view(&self) -> Option<SideView> {
        let room = self.open_room.as_ref()?;
        if self.side.sounds {
            Some(SideView::Sounds)
        } else if self.thread.is_some() {
            Some(SideView::Thread)
        } else if self.search.is_open() {
            Some(SideView::Search)
        } else if self.pins.is_open() {
            Some(SideView::Pins)
        } else if self.thread_list.is_open() {
            Some(SideView::Threads)
        } else {
            let wanted = if self.side.narrow {
                self.side.members_over
            } else if room.direct_user.is_some() {
                self.side.direct.contains(&room.id)
            } else {
                self.members_wanted
            };
            wanted.then_some(SideView::Members)
        }
    }

    pub fn fit_side(&mut self, window: &Window) {
        let narrow = window.viewport_size().width < px(NARROW_WINDOW);
        if narrow != self.side.narrow {
            self.side.narrow = narrow;
            self.side.members_over = false;
        }
        self.side.height = window.viewport_size().height;
        let compact = is_compact(window);
        if compact != self.side.compact {
            self.side.compact = compact;
            self.side.rooms_over = false;
        }
    }

    pub fn window_height(&self) -> Pixels {
        self.side.height
    }

    pub fn shows_rooms(&self) -> bool {
        !self.side.compact || self.side.rooms_over
    }

    pub fn is_compact(&self) -> bool {
        self.side.compact
    }

    pub fn set_rooms_over(&mut self, over: bool, cx: &mut Context<Self>) {
        if self.side.rooms_over != over {
            self.side.rooms_over = over;
            cx.notify();
        }
    }

    fn close_rooms_over(&mut self, cx: &mut Context<Self>) {
        if self.popover.is_none() {
            self.set_rooms_over(false, cx);
        }
    }

    pub fn render_rooms_column(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let columns = || {
            div()
                .flex()
                .flex_none()
                .h_full()
                .child(self.panes.rail())
                .child(self.panes.sidebar())
        };
        if !self.side.compact {
            return Some(columns().into_any_element());
        }
        self.side.rooms_over.then(|| {
            columns()
                .absolute()
                .top_0()
                .left_0()
                .occlude()
                .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_rooms_over(cx)))
                .into_any_element()
        })
    }

    pub fn toggle_members(&mut self, cx: &mut Context<Self>) {
        if self.side_view() == Some(SideView::Members) {
            self.close_side(cx);
            return;
        }
        self.leave_side(cx);
        self.want_members(true, cx);
        self.side_changed(cx);
    }

    pub fn toggle_pins(&mut self, cx: &mut Context<Self>) {
        self.toggle_side(SideView::Pins, Self::open_pins, cx);
    }

    pub fn toggle_thread_list(&mut self, cx: &mut Context<Self>) {
        let listed = self.thread.is_some() && self.thread_list.is_open();
        if listed {
            self.close_side(cx);
        } else {
            self.toggle_side(SideView::Threads, Self::open_thread_list, cx);
        }
    }

    pub fn toggle_sounds(&mut self, cx: &mut Context<Self>) {
        if self.side.sounds {
            self.close_side(cx);
            return;
        }
        self.leave_side(cx);
        self.side.sounds = true;
        self.call.update(cx, |call, cx| {
            call.set_sounds_open(true, cx);
            call.soundboard.read(cx).load();
        });
        self.side_changed(cx);
    }

    fn close_sounds(&mut self, cx: &mut Context<Self>) -> bool {
        let open = std::mem::take(&mut self.side.sounds);
        if open {
            self.call.update(cx, |call, cx| {
                call.set_sounds_open(false, cx);
                call.soundboard
                    .update(cx, |board, cx| board.close_editor(cx));
            });
        }
        open
    }

    pub fn call_ended(&mut self, cx: &mut Context<Self>) {
        if self.close_sounds(cx) {
            self.side_changed(cx);
        }
    }

    fn toggle_side(&mut self, view: SideView, open: fn(&mut Self), cx: &mut Context<Self>) {
        if self.side_view() == Some(view) {
            self.close_side(cx);
        } else {
            self.leave_side(cx);
            open(self);
            self.side_changed(cx);
        }
    }

    pub fn leave_side(&mut self, cx: &mut Context<Self>) -> bool {
        let thread = self.thread.is_some();
        self.close_thread(cx);
        self.close_sounds(cx)
            | thread
            | self.close_search()
            | self.close_pins()
            | self.close_thread_list()
    }

    pub fn close_side(&mut self, cx: &mut Context<Self>) {
        if !self.leave_side(cx) {
            self.want_members(false, cx);
        }
        self.side.members_over = false;
        self.refocus_composer = true;
        self.side_changed(cx);
    }

    pub fn side_escape(&mut self, cx: &mut Context<Self>) -> bool {
        let temporary = !matches!(self.side_view(), None | Some(SideView::Members));
        let busy = self.thread.is_some() && !matches!(self.compose, Compose::New);
        if busy || !temporary && !self.side.members_over {
            return false;
        }
        self.close_side(cx);
        true
    }

    pub fn jumped_from_side(&mut self, cx: &mut Context<Self>) {
        if self.side.narrow {
            self.close_side(cx);
        }
    }

    fn want_members(&mut self, wanted: bool, cx: &mut Context<Self>) {
        let direct = self
            .open_room
            .as_ref()
            .filter(|room| room.direct_user.is_some())
            .map(|room| room.id.clone());
        if self.side.narrow {
            self.side.members_over = wanted;
        } else if let Some(room_id) = direct {
            if wanted {
                self.side.direct.insert(room_id);
            } else {
                self.side.direct.remove(&room_id);
            }
        } else {
            self.members_wanted = wanted;
            self.change_settings(|settings: &mut Settings| settings.show_members = wanted, cx);
        }
    }

    pub fn side_changed(&mut self, cx: &mut Context<Self>) {
        if self.side_view() != Some(SideView::Members) {
            self.crowd.close();
        }
        self.watch_presence(cx);
        cx.notify();
    }

    pub fn render_side_column(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let panel = self.panes.side(self.side_view()?.width());
        if !self.side.narrow {
            return Some(panel.into_any_element());
        }
        Some(
            div()
                .absolute()
                .top_0()
                .right_0()
                .h_full()
                .max_w_full()
                .occlude()
                .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_side(cx)))
                .child(panel)
                .into_any_element(),
        )
    }

    pub fn render_side(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(view) = self.side_view() else {
            return div().into_any_element();
        };
        let editing = self.call.read(cx).soundboard.read(cx).editor_title();
        let editing = editing.filter(|_| view == SideView::Sounds);
        let (title, count): (&'static str, usize) = match view {
            SideView::Members => ("Members", self.member_count()),
            SideView::Pins => ("Pinned messages", self.pins.count()),
            SideView::Threads => ("Threads", 0),
            SideView::Thread => ("Thread", 0),
            SideView::Search => ("Search results", 0),
            SideView::Sounds => (editing.unwrap_or("Soundboard"), 0),
        };
        let count: Option<SharedString> = (count > 0).then(|| group_digits(count).into());
        let threads = view == SideView::Thread && self.thread_list.is_open();
        let back = threads || editing.is_some();
        let back_label = if threads {
            "Back to the threads"
        } else {
            "Back to the soundboard"
        };
        let body = match view {
            SideView::Members => self.render_members(cx),
            SideView::Pins => self.render_pins(cx),
            SideView::Threads => self.render_thread_list(cx),
            SideView::Thread => self.render_thread(cx),
            SideView::Search => self.render_search(cx),
            SideView::Sounds => self.call.read(cx).soundboard.clone().into_any_element(),
        };
        div()
            .id("side-panel")
            .flex()
            .flex_col()
            .size_full()
            .overflow_hidden()
            .bg(rgb(theme::SURFACE))
            .border_l_1()
            .border_color(rgb(theme::LINE))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(GAP))
                    .h(px(header::HEIGHT))
                    .pl(px(if back { GAP } else { PADDING }))
                    .pr(px(GAP))
                    .border_b_1()
                    .border_color(rgb(theme::LINE))
                    .when(back, |this| {
                        this.child(
                            icon_button("side-back", icons::CHEVRON_LEFT, back_label).on_click(
                                cx.listener(|this, _, _, cx| {
                                    if this.side.sounds {
                                        let board = this.call.read(cx).soundboard.clone();
                                        board.update(cx, |board, cx| board.close_editor(cx));
                                    } else {
                                        this.close_thread(cx);
                                    }
                                    this.side_changed(cx);
                                }),
                            ),
                        )
                    })
                    .child(
                        div()
                            .flex_none()
                            .text_size(px(theme::TITLE_TEXT_SIZE))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme::TEXT_BRIGHT))
                            .child(title),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(theme::SMALL_TEXT_SIZE))
                            .text_color(rgb(theme::MUTED))
                            .children(count),
                    )
                    .child(
                        icon_button("side-close", icons::CLOSE, "Close")
                            .on_click(cx.listener(|this, _, _, cx| this.close_side(cx))),
                    ),
            )
            .child(body)
            .into_any_element()
    }
}
