use std::{path::PathBuf, sync::Arc};

use gpui::{Context, Entity, SharedString, Window, prelude::*};
use kith_core::{Access, AvatarChange, History, RoomSettings, ServerCommand, SettingsUpdate};

use crate::{avatar::Avatar, input::TextInput};

use super::{
    super::ChatView,
    panel::{Change, panel},
    text_input,
};

pub struct Overview {
    pub(super) settings: Option<RoomSettings>,
    pub(super) name: Entity<TextInput>,
    pub(super) topic: Entity<TextInput>,
    pub avatar: AvatarChange,
    pub(super) uploaded: Option<PathBuf>,
    pub(super) access: Access,
    pub(super) allowed: Vec<Arc<str>>,
    pub(super) encrypted: bool,
    pub(super) history: History,
    pub(super) guests: bool,
}

impl Overview {
    pub fn new(window: &mut Window, cx: &mut Context<ChatView>) -> Self {
        let topic = cx.new(|cx| TextInput::multi_line("What is it about?", cx));
        Self {
            settings: None,
            name: text_input("Name", false, window, cx),
            topic,
            avatar: AvatarChange::Keep,
            uploaded: None,
            access: Access::InviteOnly,
            allowed: Vec::new(),
            encrypted: false,
            history: History::Members,
            guests: false,
        }
    }

    pub fn inputs(&self) -> [&Entity<TextInput>; 2] {
        [&self.name, &self.topic]
    }

    pub fn loaded(
        &mut self,
        settings: RoomSettings,
        window: &mut Window,
        cx: &mut Context<ChatView>,
    ) {
        self.settings = Some(settings);
        self.reset(window, cx);
    }

    pub(super) fn reset(&mut self, window: &mut Window, cx: &mut Context<ChatView>) {
        let Some(settings) = &self.settings else {
            return;
        };
        self.name
            .update(cx, |input, cx| input.set_text(&settings.name, window, cx));
        self.topic
            .update(cx, |input, cx| input.set_text(&settings.topic, window, cx));
        self.avatar = AvatarChange::Keep;
        self.access = settings.access;
        self.allowed = settings.allowed_spaces.clone();
        self.encrypted = settings.encrypted;
        self.history = settings.history;
        self.guests = settings.guests;
    }

    pub fn saved(&mut self, cx: &Context<ChatView>) {
        let Some(settings) = &mut self.settings else {
            return;
        };
        settings.name = self.name.read(cx).text().trim().into();
        settings.topic = self.topic.read(cx).text().trim().into();
        settings.access = self.access;
        settings.allowed_spaces = self.allowed.clone();
        settings.encrypted = self.encrypted;
        settings.history = self.history;
        settings.guests = self.guests;
        match std::mem::replace(&mut self.avatar, AvatarChange::Keep) {
            AvatarChange::Keep => {}
            AvatarChange::Remove => {
                settings.avatar = None;
                self.uploaded = None;
            }
            AvatarChange::Set(path) => self.uploaded = Some(path),
        }
    }

    pub fn repaired(&mut self) {
        if let Some(settings) = &mut self.settings {
            settings.weak_levels.clear();
        }
    }

    pub fn calls_allowed(&mut self) {
        if let Some(settings) = &mut self.settings {
            settings.closed_calls.clear();
        }
    }

    pub(super) fn by_space(&self) -> bool {
        matches!(
            self.access,
            Access::ServerMembers | Access::KnockOrServerMembers
        )
    }

    pub(super) fn changed(&self, cx: &Context<ChatView>) -> bool {
        self.settings.as_ref().is_some_and(|settings| {
            self.name.read(cx).text().trim() != &*settings.name
                || self.topic.read(cx).text().trim() != &*settings.topic
                || !matches!(self.avatar, AvatarChange::Keep)
                || self.access != settings.access
                || self.by_space() && self.allowed != settings.allowed_spaces
                || self.encrypted != settings.encrypted
                || self.history != settings.history
                || self.guests != settings.guests
        })
    }

    pub fn name(&self) -> Option<SharedString> {
        self.settings
            .as_ref()
            .map(|settings| settings.name.clone().into())
    }

    pub fn weak_rooms(&self) -> &[Arc<str>] {
        self.settings
            .as_ref()
            .map_or(&[], |settings| settings.weak_levels.as_slice())
    }

    pub fn rooms_without_calls(&self) -> &[Arc<str>] {
        self.settings
            .as_ref()
            .map_or(&[], |settings| settings.closed_calls.as_slice())
    }

    pub fn can_edit(&self) -> bool {
        self.settings
            .as_ref()
            .is_some_and(|settings| settings.can_edit)
    }

    pub fn can_manage_rooms(&self) -> bool {
        self.settings
            .as_ref()
            .is_some_and(|settings| settings.can_manage_channels)
    }

    pub fn picture(&self, room_id: &str) -> Option<Avatar> {
        let settings = self.settings.as_ref()?;
        Some(Avatar::new(room_id, settings.avatar.clone()))
    }
}

impl ChatView {
    pub(super) fn save_settings(&mut self, cx: &mut Context<Self>) {
        let Some(panel) = panel(self) else {
            return;
        };
        let overview = &panel.overview;
        let command = ServerCommand::SaveSettings {
            room_id: panel.room_id.clone(),
            update: SettingsUpdate {
                name: overview.name.read(cx).text().trim().to_string(),
                topic: overview.topic.read(cx).text().trim().to_string(),
                avatar: overview.avatar.clone(),
                access: overview.access,
                allowed_spaces: overview.allowed.clone(),
                encrypted: overview.encrypted,
                history: overview.history,
                guests: panel
                    .overview
                    .settings
                    .as_ref()
                    .is_some_and(|settings| settings.guests != overview.guests)
                    .then_some(overview.guests),
            },
        };
        self.panel_change(Change::Settings, command);
    }
}
