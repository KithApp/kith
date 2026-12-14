mod controls;
pub mod incoming;
mod layout;
mod panel;
mod share;
mod sidebar;
mod stage;
mod tile;
pub mod volumes;

use std::{rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, Context, Div, ElementId, Entity, EventEmitter, KeyBinding, Pixels, Point,
    SharedString, Stateful, actions, div, prelude::*, px, rgb,
};
use kith_core::{CallState, Client, RoomSummary};

use crate::{
    avatar::Avatars,
    icons::{self, Icon},
    theme,
    ui::tooltip,
};
use stage::CallStage;

pub use sidebar::{PARTICIPANT_AVATAR_SIZE, member_row};
pub use volumes::SavedVolumes;

const BUTTON_SIZE: f32 = 28.0;
const CHAT_PANEL_WIDTH: f32 = 380.0;
const ICON_SIZE: f32 = 18.0;
const GAP: f32 = 4.0;
const MUTE_SHORTCUT: &str = "Ctrl+Shift+M";
const DEAFEN_SHORTCUT: &str = "Ctrl+Shift+D";

actions!(
    call,
    [
        ToggleMute,
        ToggleDeafen,
        ToggleCamera,
        ToggleScreenShare,
        LeaveCall,
        CloseShareDialog
    ]
);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("ctrl-shift-m", ToggleMute, None),
        KeyBinding::new("ctrl-shift-d", ToggleDeafen, None),
        KeyBinding::new("ctrl-shift-c", ToggleCamera, None),
        KeyBinding::new("ctrl-shift-s", ToggleScreenShare, None),
        KeyBinding::new("ctrl-shift-h", LeaveCall, None),
        KeyBinding::new("escape", CloseShareDialog, Some(crate::root::CONTEXT)),
    ]);
    stage::bind_keys(cx);
}

pub struct ShowCall(pub Arc<str>);

pub struct Stage {
    pub view: Entity<CallStage>,
    pub chat: bool,
    pub fullscreen: bool,
}

pub struct CallView {
    client: Rc<Client>,
    state: Option<CallState>,
    room_name: SharedString,
    stage: Entity<CallStage>,
    stage_open: bool,
    chat_open: bool,
    open_room: Option<Arc<str>>,
    video_shown: bool,
    share: Option<share::ShareDraft>,
    clock: Option<Entity<panel::CallClock>>,
    muted: bool,
    deafened: bool,
}

impl EventEmitter<ShowCall> for CallView {}

pub struct OpenVoiceMenu {
    pub user_id: Arc<str>,
    pub name: SharedString,
    pub position: Point<Pixels>,
}

impl EventEmitter<OpenVoiceMenu> for CallView {}

impl CallView {
    pub fn new(client: Rc<Client>, avatars: Rc<Avatars>, cx: &mut Context<Self>) -> Self {
        let call = cx.weak_entity();
        let stage = cx.new(|cx| CallStage::new(call, avatars, cx));
        cx.subscribe(&stage, |_, _, _: &stage::FullscreenChanged, cx| cx.notify())
            .detach();
        Self {
            client,
            state: None,
            room_name: SharedString::default(),
            stage,
            stage_open: true,
            chat_open: false,
            open_room: None,
            video_shown: true,
            share: None,
            clock: None,
            muted: false,
            deafened: false,
        }
    }

    pub fn apply(
        &mut self,
        state: Option<CallState>,
        room_name: Option<SharedString>,
        cx: &mut Context<Self>,
    ) {
        if let Some(room_name) = room_name {
            self.room_name = room_name;
        }
        let new_call = match (&self.state, &state) {
            (Some(old), Some(new)) => old.room_id != new.room_id,
            (None, Some(_)) => true,
            _ => false,
        };
        self.stage
            .update(cx, |stage, cx| stage.sync(state.as_ref(), cx));
        if new_call {
            self.clock = None;
        }
        match &state {
            None => {
                self.share = None;
                self.chat_open = false;
                self.clock = None;
            }
            Some(state) => {
                if self.clock.is_none()
                    && let Some(connected_at) = state.connected_at
                {
                    self.clock = Some(cx.new(|cx| panel::CallClock::new(connected_at, cx)));
                }
                if new_call {
                    self.restore_audio(state);
                }
            }
        }
        self.state = state;
        if new_call {
            self.video_shown = true;
        }
        self.sync_video();
        cx.notify();
    }

    pub fn shares_sound(&self, user_id: &str) -> Option<bool> {
        let devices = self
            .state
            .iter()
            .flat_map(|state| &state.participants)
            .filter(|participant| !participant.own && &*participant.user_id == user_id);
        devices
            .map(|participant| participant.screen_share)
            .reduce(|one, other| one || other)
    }

    pub fn offered_stream(&self, user_id: &str) -> Option<(Arc<str>, bool)> {
        let state = self.state.as_ref()?;
        let sharer = state.participants.iter().find(|participant| {
            !participant.own && participant.screen_share && &*participant.user_id == user_id
        })?;
        let watched = state
            .videos
            .iter()
            .any(|feed| feed.screen && feed.device == sharer.device);
        Some((sharer.device.clone(), watched))
    }

    pub fn watch_stream(&self, device: Arc<str>, watch: bool) {
        self.client.watch_stream(device, watch);
    }

    pub fn join(&mut self, room_id: Arc<str>, name: SharedString, cx: &mut Context<Self>) {
        self.room_name = name;
        self.stage_open = true;
        self.client.join_call(room_id);
        cx.notify();
    }

    pub fn leave(&mut self) {
        self.client.leave_call();
    }

    pub fn room_opened(&mut self, room_id: Arc<str>, cx: &mut Context<Self>) {
        self.open_room = Some(room_id);
        self.stage_open = true;
        self.sync_video();
        cx.notify();
    }

    fn restore_audio(&self, state: &CallState) {
        if self.deafened && !state.deafened {
            self.client.set_deafened(true);
        } else if self.muted && !state.muted {
            self.client.set_muted(true);
        }
    }

    pub fn is_muted(&self) -> bool {
        let (muted, deafened) = self.audio();
        muted || deafened
    }

    fn audio(&self) -> (bool, bool) {
        self.state
            .as_ref()
            .map_or((self.muted, self.deafened), |state| {
                (state.muted, state.deafened)
            })
    }

    pub fn is_deafened(&self) -> bool {
        self.audio().1
    }

    pub fn toggle_mute(&mut self, cx: &mut Context<Self>) {
        self.muted = !self.audio().0;
        if self.state.is_some() {
            self.client.set_muted(self.muted);
        }
        cx.notify();
    }

    pub fn toggle_deafen(&mut self, cx: &mut Context<Self>) {
        self.deafened = !self.audio().1;
        if self.state.is_some() {
            self.client.set_deafened(self.deafened);
        }
        cx.notify();
    }

    pub fn toggle_screen_share(&mut self, cx: &mut Context<Self>) {
        match &self.state {
            Some(state) if state.screen_share.is_some() => self.stop_share(cx),
            Some(_) => self.open_share(cx),
            None => {}
        }
    }

    pub fn toggle_camera(&mut self) {
        if let Some(state) = &self.state {
            self.client.set_camera(!state.camera);
        }
    }

    fn toggle_stage(&mut self, cx: &mut Context<Self>) {
        self.stage_open = !self.stage_open;
        self.sync_video();
        cx.notify();
    }

    fn toggle_chat(&mut self, cx: &mut Context<Self>) {
        self.chat_open = !self.chat_open;
        cx.notify();
    }

    fn show_call(&mut self, cx: &mut Context<Self>) {
        if let Some(state) = &self.state {
            self.stage_open = true;
            cx.emit(ShowCall(state.room_id.clone()));
            self.sync_video();
            cx.notify();
        }
    }

    fn sync_video(&mut self) {
        let Some(state) = &self.state else {
            return;
        };
        let visible = self.stage_open && self.open_room.as_ref() == Some(&state.room_id);
        if visible != self.video_shown {
            self.video_shown = visible;
            self.client.show_video(visible);
        }
    }

    fn in_room(&self, room_id: &str) -> Option<&CallState> {
        self.state
            .as_ref()
            .filter(|state| &*state.room_id == room_id)
    }

    pub fn connected_to(&self, room_id: &str) -> bool {
        self.in_room(room_id).is_some()
    }

    pub fn stage(&self, room_id: &str, cx: &App) -> Option<Stage> {
        self.in_room(room_id).filter(|_| self.stage_open)?;
        Some(Stage {
            view: self.stage.clone(),
            chat: self.chat_open,
            fullscreen: self.stage.read(cx).is_fullscreen(),
        })
    }

    pub fn voice(&self, room_id: &str, user_id: &str) -> Option<sidebar::Voice> {
        let state = self.in_room(room_id)?;
        let mut devices = state
            .participants
            .iter()
            .filter(|participant| &*participant.user_id == user_id)
            .peekable();
        devices.peek()?;
        Some(devices.fold(sidebar::Voice::SILENT, sidebar::Voice::merge))
    }
}

pub fn render_stage(stage: &Stage, chat: Option<(AnyElement, AnyElement)>) -> AnyElement {
    let Some((timeline, composer)) = chat else {
        return div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .child(stage.view.clone())
            .into_any_element();
    };
    div()
        .flex()
        .flex_1()
        .min_h_0()
        .child(div().flex_1().min_w_0().h_full().child(stage.view.clone()))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_none()
                .w(px(CHAT_PANEL_WIDTH))
                .h_full()
                .border_l_1()
                .border_color(rgb(theme::LINE))
                .child(timeline)
                .child(composer),
        )
        .into_any_element()
}

pub fn render_fullscreen(stage: Stage) -> AnyElement {
    div()
        .id("call-fullscreen-stage")
        .absolute()
        .inset_0()
        .occlude()
        .child(stage.view)
        .into_any_element()
}

pub fn header_actions(
    call: &Entity<CallView>,
    room: &RoomSummary,
    room_name: &SharedString,
    cx: &App,
) -> AnyElement {
    let view = call.read(cx);
    if view.in_room(&room.id).is_none() {
        let call = call.clone();
        let room_id = room.id.clone();
        let room_name = room_name.clone();
        let count = room.call_members.len();
        let label: SharedString = match count {
            0 => "Join voice".into(),
            1 => "Join voice, 1 person is in the call".into(),
            _ => format!("Join voice, {count} people are in the call").into(),
        };
        return div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(GAP))
            .when(count > 0, |this| this.child(voice_count(count)))
            .child(
                square(
                    "join-voice",
                    icons::PHONE,
                    if count > 0 {
                        theme::LIVE
                    } else {
                        theme::TEXT_SECONDARY
                    },
                    label,
                )
                .on_click(move |_, _, cx| {
                    call.update(cx, |call, cx| {
                        call.join(room_id.clone(), room_name.clone(), cx)
                    })
                }),
            )
            .into_any_element();
    }
    let (stage_open, chat_open) = (view.stage_open, view.chat_open);
    let toggle_stage = call.clone();
    let toggle_chat = call.clone();
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(GAP))
        .child(voice_count(room.call_members.len().max(1)))
        .child(
            square(
                "toggle-call-view",
                icons::GRID,
                if stage_open {
                    theme::TEXT_BRIGHT
                } else {
                    theme::TEXT_SECONDARY
                },
                if stage_open {
                    "Close call view"
                } else {
                    "Call view"
                },
            )
            .on_click(move |_, _, cx| toggle_stage.update(cx, |call, cx| call.toggle_stage(cx))),
        )
        .when(stage_open, |this| {
            this.child(
                square(
                    "toggle-call-chat",
                    icons::MESSAGE,
                    if chat_open {
                        theme::TEXT_BRIGHT
                    } else {
                        theme::TEXT_SECONDARY
                    },
                    if chat_open { "Hide chat" } else { "Show chat" },
                )
                .on_click(move |_, _, cx| toggle_chat.update(cx, |call, cx| call.toggle_chat(cx))),
            )
        })
        .into_any_element()
}

fn voice_count(count: usize) -> impl IntoElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(GAP))
        .text_size(px(theme::SMALL_TEXT_SIZE))
        .text_color(rgb(theme::LIVE))
        .child(icons::VOLUME)
        .child(SharedString::from(count.to_string()))
}

fn square(
    id: impl Into<ElementId>,
    icon: Icon,
    color: u32,
    label: impl Into<SharedString> + 'static,
) -> Stateful<Div> {
    button(id, icon, color, label, BUTTON_SIZE, ICON_SIZE)
}

fn button(
    id: impl Into<ElementId>,
    icon: Icon,
    color: u32,
    label: impl Into<SharedString> + 'static,
    size: f32,
    icon_size: f32,
) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(size))
        .rounded(px(theme::RADIUS))
        .text_size(px(icon_size))
        .text_color(rgb(color))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(theme::FIELD)))
        .tooltip(tooltip(label))
        .child(icon)
}

fn shortcut_label(action: &str, shortcut: &str) -> SharedString {
    format!("{action} ({shortcut})").into()
}
