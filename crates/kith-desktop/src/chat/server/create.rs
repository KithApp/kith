use std::{path::PathBuf, sync::Arc};

use gpui::{AnyElement, Context, Entity, SharedString, Subscription, Window, div, prelude::*, px};
use kith_core::{Access, ChannelKind, RoomSettings, ServerCommand, one_line};

use crate::{
    icons,
    input::{Submitted, TextInput},
    theme,
};

use super::{
    super::{ChatView, dialog},
    ServerDialog, Status,
    create_advanced::Advanced,
    form, text_input,
};

const AVATAR_GAP: f32 = 8.0;
const ACCESS_OPTIONS: [(bool, &str); 2] = [(true, "Public"), (false, "Invite only")];

struct ChannelTarget {
    space_id: Arc<str>,
    kind: ChannelKind,
    parent: Option<Arc<str>>,
}

pub struct CreateDialog {
    target: Option<ChannelTarget>,
    name: Entity<TextInput>,
    topic: Entity<TextInput>,
    pub avatar: Option<PathBuf>,
    public: bool,
    encrypted: bool,
    voice: bool,
    encryption_chosen: bool,
    allowed: Option<bool>,
    pub advanced: Advanced,
    pub status: Status,
    _subscriptions: [Subscription; 2],
}

impl CreateDialog {
    pub fn server(window: &mut Window, cx: &mut Context<ChatView>) -> ServerDialog {
        Self::build(None, "Space name", window, cx)
    }

    pub fn channel(
        space_id: Arc<str>,
        kind: ChannelKind,
        parent: Option<Arc<str>>,
        window: &mut Window,
        cx: &mut Context<ChatView>,
    ) -> ServerDialog {
        let placeholder = match kind {
            ChannelKind::Room => "new-room",
            ChannelKind::Category => "Category name",
        };
        let target = ChannelTarget {
            space_id,
            kind,
            parent,
        };
        Self::build(Some(target), placeholder, window, cx)
    }

    fn build(
        target: Option<ChannelTarget>,
        placeholder: &'static str,
        window: &mut Window,
        cx: &mut Context<ChatView>,
    ) -> ServerDialog {
        let name = text_input(placeholder, true, window, cx);
        let subscription = cx.subscribe_in(&name, window, |this, _, _: &Submitted, _, cx| {
            this.submit_create(cx)
        });
        let observer = cx.observe(&name, |_, _, cx| cx.notify());
        ServerDialog::Create(Box::new(Self {
            target,
            name,
            topic: text_input("What this room is about", false, window, cx),
            avatar: None,
            public: false,
            encrypted: true,
            voice: false,
            encryption_chosen: false,
            allowed: None,
            advanced: Advanced::new(window, cx),
            status: Status::idle(),
            _subscriptions: [subscription, observer],
        }))
    }

    pub fn creates(&self) -> Option<ChannelKind> {
        self.target.as_ref().map(|target| target.kind)
    }

    pub fn space_loaded(&mut self, space_id: &str, settings: &RoomSettings) {
        let Some(target) = &self.target else {
            return;
        };
        if &*target.space_id != space_id {
            return;
        }
        self.allowed = Some(settings.can_manage_channels);
        if !self.encryption_chosen {
            self.encrypted = settings.access != Access::Public;
        }
    }

    pub fn render(&self, cx: &mut Context<ChatView>) -> AnyElement {
        let ready = !self.status.busy
            && self.allowed != Some(false)
            && !self.name.read(cx).text().trim().is_empty();
        let (title, hint) = match &self.target {
            None => (
                "Create a space",
                "A space groups rooms together. It starts with a general room.",
            ),
            Some(target) if target.kind == ChannelKind::Category => (
                "Create a category",
                "Categories group rooms in the sidebar.",
            ),
            Some(_) => (
                "Create a room",
                "Encryption can be turned on later, but never turned off.",
            ),
        };
        let denied = self.target.is_some() && self.allowed == Some(false);
        let mut children = vec![
            denied.then(|| {
                form::notice(
                    icons::ALERT_CIRCLE,
                    "You need a higher role to add rooms to this space. Ask an admin or moderator.",
                    theme::ERROR,
                )
            }),
            Some(form::field("Name", &self.name)),
        ];
        match &self.target {
            None => {
                children.push(Some(avatar_row(self.avatar.as_ref(), cx)));
                children.push(Some(form::choices(
                    "server-access",
                    "Who can join",
                    &ACCESS_OPTIONS,
                    self.public,
                    !self.status.busy,
                    |this, public| {
                        if let Some(dialog) = create_dialog(this) {
                            dialog.public = public;
                        }
                    },
                    cx,
                )));
            }
            Some(target) if target.kind == ChannelKind::Room => {
                children.push(Some(form::field("Topic", &self.topic)));
                children.push(Some(form::toggle(
                    "channel-voice",
                    "Voice room",
                    self.voice,
                    !self.status.busy,
                    |this| {
                        if let Some(dialog) = create_dialog(this) {
                            dialog.voice = !dialog.voice;
                        }
                    },
                    cx,
                )));
                children.push(Some(form::toggle(
                    "channel-encrypted",
                    "Encrypt messages",
                    self.encrypted,
                    !self.status.busy,
                    |this| {
                        if let Some(dialog) = create_dialog(this) {
                            dialog.encrypted = !dialog.encrypted;
                            dialog.encryption_chosen = true;
                        }
                    },
                    cx,
                )));
            }
            Some(_) => {}
        }
        if self.creates() == Some(ChannelKind::Room) {
            children.push(Some(self.advanced.render(!self.status.busy, cx)));
        }
        children.push(form::error(self.status.error.as_ref()));
        children.push(Some(form::actions(vec![
            form::cancel("create-cancel", "Cancel", cx),
            form::button(
                "create-submit",
                if self.status.busy {
                    "Creating"
                } else {
                    "Create"
                },
                true,
                ready,
                Box::new(|this, _, cx| this.submit_create(cx)),
                cx,
            ),
        ])));
        dialog::render(title, form::body(children), SharedString::from(hint), cx)
    }
}

pub fn avatar_row(avatar: Option<&PathBuf>, cx: &mut Context<ChatView>) -> AnyElement {
    let name: SharedString = avatar.and_then(|path| path.file_name()).map_or_else(
        || "No picture".into(),
        |name| one_line(&name.to_string_lossy()).into(),
    );
    div()
        .flex()
        .items_center()
        .gap(px(AVATAR_GAP))
        .child(form::button(
            "pick-avatar",
            "Choose picture",
            false,
            true,
            Box::new(|this, _, cx| this.pick_avatar(cx)),
            cx,
        ))
        .child(div().flex_1().min_w_0().child(form::label(name)))
        .into_any_element()
}

pub(super) fn create_dialog(view: &mut ChatView) -> Option<&mut CreateDialog> {
    match &mut view.server.dialog {
        Some(ServerDialog::Create(dialog)) => Some(dialog),
        _ => None,
    }
}

impl ChatView {
    fn submit_create(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = create_dialog(self) else {
            return;
        };
        let name = dialog.name.read(cx).text().trim().to_string();
        if name.is_empty() || dialog.status.busy {
            return;
        }
        let creators = match dialog.advanced.creators(cx) {
            Ok(creators) => creators,
            Err(problem) => {
                dialog.status.error = Some(problem);
                cx.notify();
                return;
            }
        };
        let command = match &dialog.target {
            None => ServerCommand::CreateServer {
                name,
                avatar: dialog.avatar.clone(),
                public: dialog.public,
            },
            Some(target) => ServerCommand::CreateChannel {
                space_id: target.space_id.clone(),
                parent: target.parent.clone(),
                name,
                topic: dialog.topic.read(cx).text().to_string(),
                kind: target.kind,
                encrypted: dialog.encrypted,
                voice: dialog.voice,
                version: dialog.advanced.version(),
                creators,
            },
        };
        self.send_server(command);
        cx.notify();
    }
}
