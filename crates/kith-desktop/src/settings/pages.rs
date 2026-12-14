use gpui::{AnyElement, ClipboardItem, Context, SharedString, div, prelude::*, px, rgb};

use crate::{autostart, theme};

use super::{
    Settings,
    controls::{Page, button, danger_button, group, note, page, row, switch},
    view::{Section, SettingsView},
};

const GAP: f32 = 8.0;
pub(super) const FIELD_WIDTH: f32 = 180.0;
const KEY_PADDING: f32 = 6.0;
const SHORTCUTS: [(&str, &[(&str, &str)]); 4] = [
    (
        "Navigation",
        &[
            ("Ctrl+K", "Find a room, direct message, space or person"),
            ("Ctrl+N", "Join a room or message someone"),
            ("Alt+Up / Alt+Down", "Previous or next room"),
            ("Alt+Shift+Up / Alt+Shift+Down", "Previous or next space"),
            ("Ctrl+U", "Show who is in the room"),
            ("Shift+Escape", "Mark the open space as read"),
        ],
    ),
    (
        "Messages",
        &[
            ("Enter", "Send the message"),
            ("Shift+Enter", "New line"),
            (
                "Up / Ctrl+Up",
                "Edit your last message, from an empty message box",
            ),
            ("Ctrl+V", "Paste text, images or files"),
            ("Ctrl+Shift+G", "Open the GIF browser"),
            ("Escape", "Cancel a reply or edit, close a dialog"),
        ],
    ),
    (
        "Calls",
        &[
            ("Ctrl+Shift+M", "Mute or unmute"),
            ("Ctrl+Shift+D", "Deafen or undeafen"),
            ("Ctrl+Shift+C", "Turn the camera on or off"),
            ("Ctrl+Shift+S", "Share your screen or stop sharing"),
            ("Ctrl+Shift+H", "Leave the call"),
            ("Escape", "Close the screen share dialog"),
        ],
    ),
    ("App", &[("Ctrl+,", "Open settings"), ("Ctrl+Q", "Quit")]),
];

type Toggle = fn(&mut Settings) -> &mut bool;

impl SettingsView {
    fn toggle_autostart(&mut self, cx: &mut Context<Self>) {
        self.status = autostart::set(!self.autostart)
            .err()
            .map(|error| format!("Couldn't change the startup setting: {error}").into());
        self.autostart = autostart::is_enabled();
        cx.notify();
    }

    pub(super) fn render_section(&self, cx: &mut Context<Self>) -> Page {
        let settings = cx.global::<Settings>().clone();
        match self.section {
            Section::Accounts => self.render_accounts(cx),
            Section::Profile => page(
                "Profile",
                "How other people see you. Your name and picture are public on your homeserver.",
                crate::profile::settings_section(cx).into_iter().collect(),
            ),
            Section::Account => self.render_account_page(cx),
            Section::Sessions => self.render_sessions_page(cx),
            Section::Identity => self.render_identity(cx),
            Section::BlockLists => self.render_block_lists(cx),
            Section::Appearance => self.render_appearance(&settings, cx),
            Section::Notifications => self.render_notifications(&settings, cx),
            Section::Voice => self.render_voice(&settings, cx),
            Section::Privacy => page(
                "Privacy",
                "Control what other people can see about your activity.",
                vec![
                    group(
                        "What others see",
                        vec![
                            toggle(
                                "receipts",
                                "Send read receipts",
                                "Others see how far you have read.",
                                settings.read_receipts,
                                |s| &mut s.read_receipts,
                                cx,
                            ),
                            toggle(
                                "typing",
                                "Send typing notices",
                                "Others see when you are typing.",
                                settings.typing_notices,
                                |s| &mut s.typing_notices,
                                cx,
                            ),
                        ],
                    ),
                    self.render_ignored(cx),
                    group(
                        "Links",
                        vec![
                            toggle(
                                "previews",
                                "Show link previews and GIFs",
                                "GIF links load from the GIF site. Other previews come from your homeserver, so the linked site never sees you.",
                                settings.link_previews,
                                |s| &mut s.link_previews,
                                cx,
                            ),
                            toggle(
                                "encrypted-link-previews",
                                "Preview links in encrypted rooms",
                                "Your homeserver sees the link when it makes the preview. The rest of the message stays private.",
                                settings.encrypted_link_previews,
                                |s| &mut s.encrypted_link_previews,
                                cx,
                            ),
                        ],
                    ),
                ],
            ),
            Section::Gifs => page(
                "GIFs",
                "Search and send GIFs from Klipy, and keep your own library.",
                vec![group(
                    "Klipy",
                    vec![
                        row(
                            "API key",
                            "Needed for Klipy search and trending. Get a free key at partner.klipy.com. It is kept in your system keyring.",
                            div()
                                .flex()
                                .items_center()
                                .gap(px(GAP))
                                .child(div().w(px(FIELD_WIDTH)).child(self.klipy.clone()))
                                .child(button(
                                    "save-klipy",
                                    "Save",
                                    true,
                                    Box::new(|this, _, window, cx| {
                                        let key = this.klipy.read(cx).text().trim().to_string();
                                        if key.is_empty() {
                                            this.status =
                                                Some("Paste a Klipy API key first.".into());
                                        } else {
                                            this.client.set_klipy_key(Some(key));
                                            this.klipy
                                                .update(cx, |input, cx| input.clear(window, cx));
                                            this.status = Some("Klipy key saved.".into());
                                        }
                                        cx.notify();
                                    }),
                                    cx,
                                ))
                                .into_any_element(),
                        ),
                        row(
                            "Remove the key",
                            "Klipy search stops working until you add a key again. Your GIF library stays.",
                            danger_button(
                                "remove-klipy",
                                "Remove",
                                Box::new(|this, _, _, cx| {
                                    this.client.set_klipy_key(None);
                                    this.status = Some("Klipy key removed.".into());
                                    cx.notify();
                                }),
                                cx,
                            ),
                        ),
                    ],
                )],
            ),
            Section::Emoji => self.render_emoji_section(cx),
            Section::Encryption => self.render_encryption(cx),
            Section::Shortcuts => page(
                "Keyboard shortcuts",
                "Everything you can do without the mouse.",
                SHORTCUTS
                    .iter()
                    .map(|(title, shortcuts)| {
                        group(
                            title,
                            shortcuts
                                .iter()
                                .map(|(keys, action)| row(*action, "", keycaps(keys)))
                                .collect(),
                        )
                    })
                    .collect(),
            ),
            Section::About => self.render_about(cx),
            Section::Advanced => page(
                "Advanced",
                "Settings you rarely need to change.",
                vec![
                    self.render_updates(cx),
                    group(
                        "Startup",
                        vec![row(
                            "Open Kith when you log in",
                            "Kith starts in the background. Open its window from the tray icon.",
                            switch("autostart", self.autostart, Self::toggle_autostart, cx),
                        )],
                    ),
                    group(
                        "Graphics",
                        vec![toggle(
                            "integrated-gpu",
                            "Use the integrated GPU only",
                            "On laptops with two GPUs, render on the integrated one so the other stays asleep. Takes effect after a restart.",
                            settings.integrated_gpu,
                            |s| &mut s.integrated_gpu,
                            cx,
                        )],
                    ),
                    self.render_admin(cx),
                    group(
                        "Files",
                        vec![row(
                            "Settings file",
                            format!(
                                "{}. Plain text, safe to edit while the app is closed.",
                                super::path()
                                    .map(|path| path.display().to_string())
                                    .unwrap_or_else(|| "No config folder found".into())
                            ),
                            button(
                                "copy-path",
                                "Copy path",
                                false,
                                Box::new(|this, _, _, cx| {
                                    if let Some(path) = super::path() {
                                        cx.write_to_clipboard(ClipboardItem::new_string(
                                            path.display().to_string(),
                                        ));
                                        this.status = Some("Copied the settings file path.".into());
                                        cx.notify();
                                    }
                                }),
                                cx,
                            ),
                        )],
                    ),
                ],
            ),
        }
    }

    fn render_ignored(&self, cx: &mut Context<Self>) -> AnyElement {
        let ignored = crate::people::ignored(cx);
        if ignored.is_empty() {
            return group(
                "Ignored people",
                vec![note(
                    "You aren't ignoring anyone. Right-click a person to ignore them, and their messages and invites are hidden.",
                )],
            );
        }
        group(
            "Ignored people",
            ignored
                .iter()
                .enumerate()
                .map(|(index, user_id)| {
                    let id = user_id.clone();
                    let name = self
                        .ignored
                        .iter()
                        .find(|person| person.user_id == *user_id)
                        .map_or_else(|| user_id.clone(), |person| person.name.clone());
                    row(
                        crate::people::name(user_id, SharedString::from(name), cx),
                        user_id.to_string(),
                        button(
                            ("unignore", index),
                            "Stop ignoring",
                            false,
                            Box::new(move |this, _, _, _| {
                                this.client.set_ignored(id.clone(), false)
                            }),
                            cx,
                        ),
                    )
                })
                .collect(),
        )
    }
}

pub(super) fn toggle(
    id: &'static str,
    label: &'static str,
    description: &'static str,
    on: bool,
    field: Toggle,
    cx: &mut Context<SettingsView>,
) -> AnyElement {
    row(
        label,
        description,
        switch(
            id,
            on,
            move |this, cx| {
                this.update(
                    |settings| {
                        let value = field(settings);
                        *value = !*value;
                    },
                    cx,
                )
            },
            cx,
        ),
    )
}

fn keycaps(keys: &'static str) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(GAP / 2.0))
        .children(keys.split(' ').map(|part| {
            if part == "/" {
                return div()
                    .text_color(rgb(theme::DIM))
                    .child("or")
                    .into_any_element();
            }
            div()
                .px(px(KEY_PADDING))
                .rounded(px(theme::RADIUS))
                .bg(rgb(theme::FIELD))
                .text_size(px(theme::SMALL_TEXT_SIZE))
                .text_color(rgb(theme::TEXT_SECONDARY))
                .child(part)
                .into_any_element()
        }))
        .into_any_element()
}
