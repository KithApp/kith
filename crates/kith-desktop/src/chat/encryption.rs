use std::sync::Arc;

use gpui::{
    AnyElement, ClipboardItem, Context, Entity, SharedString, Subscription, Window, div,
    prelude::*, px, rgb,
};
use kith_core::{RecoveryStatus, SecurityCommand, SecurityEvent};

use crate::{
    errors, icons,
    input::{Submitted, TextInput},
    theme,
    ui::{ButtonKind, button},
};

use super::{
    ChatView,
    dialog::{self, Status},
    menu::{Confirm, ConfirmAction},
};

const PADDING: f32 = 8.0;

const UNVERIFIED: &str = "Another device holds the keys of this account, and there is no recovery key yet. Confirm this device from the other one. If you lost it, reset encryption as a last resort.";
const RESET_WARNING: &str = "Only do this if you have no other device and no recovery key. Messages you can't read now stay unreadable for good, and people you talk to need to verify you again.";

pub enum EncryptionDialog {
    Unlock {
        input: Entity<TextInput>,
        status: Status,
        _subscription: Subscription,
    },
    ShowKey(SharedString),
    NoKey,
    Unverified,
}

impl ChatView {
    pub fn recovery(&self) -> RecoveryStatus {
        self.recovery
    }

    pub fn recovery_changed(&mut self, status: RecoveryStatus, cx: &mut Context<Self>) {
        if self.recovery == RecoveryStatus::Enabled && status == RecoveryStatus::Incomplete {
            return;
        }
        self.recovery = status;
        if status == RecoveryStatus::Enabled
            && matches!(
                self.encryption_dialog,
                Some(EncryptionDialog::Unlock { .. })
            )
        {
            self.encryption_dialog = None;
        }
        cx.notify();
    }

    pub fn recovered(&mut self, error: Option<SharedString>, cx: &mut Context<Self>) {
        match error {
            None => {
                self.recovery = RecoveryStatus::Enabled;
                if matches!(
                    self.encryption_dialog,
                    Some(EncryptionDialog::Unlock { .. })
                ) {
                    self.encryption_dialog = None;
                    self.refocus_composer = true;
                }
            }
            Some(message) => {
                if let Some(EncryptionDialog::Unlock { status, .. }) =
                    self.encryption_dialog.as_mut()
                {
                    *status = Status::Failed(
                        format!("That key didn't work. Check it and try again. ({message})").into(),
                    );
                }
            }
        }
        cx.notify();
    }

    pub fn recovery_key(&mut self, key: Arc<str>, cx: &mut Context<Self>) {
        self.encryption_dialog = Some(EncryptionDialog::ShowKey(key.into()));
        cx.notify();
    }

    fn saved_key(&mut self, key: Option<Arc<str>>, cx: &mut Context<Self>) {
        match key {
            Some(key) => self.recovery_key(key, cx),
            None => {
                self.encryption_dialog = Some(EncryptionDialog::NoKey);
                cx.notify();
            }
        }
    }

    pub fn security_event(
        &mut self,
        event: SecurityEvent,
        cx: &mut Context<Self>,
    ) -> Option<SharedString> {
        match event {
            SecurityEvent::SavedKey(key) => self.saved_key(key, cx),
            SecurityEvent::Verification(verification) => {
                self.verification_changed(verification, cx)
            }
            SecurityEvent::Failed(error) => {
                let message = errors::sentence(&error);
                if !self.verification_failed(&message, cx) {
                    return Some(message);
                }
            }
            SecurityEvent::ScanFrame(frame) => self.scan_frame(&frame, cx),
            SecurityEvent::SignedOut(_)
            | SecurityEvent::Devices(_)
            | SecurityEvent::Keys { .. }
            | SecurityEvent::QrLoginOffered(_)
            | SecurityEvent::KeysExported
            | SecurityEvent::KeysImported { .. } => {}
        }
        None
    }

    pub fn open_encryption(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.recovery {
            RecoveryStatus::Disabled => self.client.enable_recovery(),
            RecoveryStatus::Unverified => {
                self.encryption_dialog = Some(EncryptionDialog::Unverified);
                cx.notify();
            }
            RecoveryStatus::Incomplete => {
                let input = cx.new(|cx| TextInput::new("Recovery key", true, cx));
                let subscription =
                    cx.subscribe_in(&input, window, |this, input, _: &Submitted, _, cx| {
                        let key = input.read(cx).text().to_string();
                        if let Some(EncryptionDialog::Unlock { status, .. }) =
                            this.encryption_dialog.as_mut()
                            && !key.trim().is_empty()
                            && !matches!(status, Status::Working(_))
                        {
                            *status = Status::Working("Unlocking encrypted messages".into());
                            this.client.recover(key);
                            cx.notify();
                        }
                    });
                let focus = gpui::Focusable::focus_handle(input.read(cx), cx);
                window.focus(&focus, cx);
                self.encryption_dialog = Some(EncryptionDialog::Unlock {
                    input,
                    status: Status::Idle,
                    _subscription: subscription,
                });
                cx.notify();
            }
            RecoveryStatus::Enabled | RecoveryStatus::Unfinished | RecoveryStatus::Unknown => {}
        }
    }

    fn verify_this_device(&mut self, cx: &mut Context<Self>) {
        self.encryption_dialog = None;
        self.client.security(SecurityCommand::VerifyOwnDevice(None));
        cx.notify();
    }

    pub fn close_dialogs(&mut self, cx: &mut Context<Self>) -> bool {
        if self.reason.take().is_some()
            || self.confirm.take().is_some()
            || self.peek.take().is_some()
        {
            self.refocus_composer = self.server.dialog.is_none();
            cx.notify();
            return true;
        }
        if self.close_space_question() {
            cx.notify();
            return true;
        }
        let open = self.join_dialog.take().is_some()
            | self.details.take().is_some()
            | self.card.take().is_some()
            | self.location.take().is_some()
            | self.poll_dialog.take().is_some()
            | self.encryption_dialog.take().is_some()
            | self.close_verification()
            | self.server.close()
            | self.close_explore(cx);
        if open {
            self.refocus_composer = true;
            cx.notify();
        }
        open
    }

    fn ask_reset(&mut self, cx: &mut Context<Self>) {
        self.encryption_dialog = None;
        self.confirm = Some(Confirm {
            title: "Reset encryption?".into(),
            hint: RESET_WARNING,
            button: "Reset encryption",
            action: ConfirmAction::ResetEncryption,
        });
        cx.notify();
    }

    pub fn render_encryption_prompt(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (icon, label) = match self.recovery {
            RecoveryStatus::Incomplete => (icons::KEY, "Unlock encrypted messages"),
            RecoveryStatus::Disabled => (icons::SHIELD_LOCK, "Set up recovery"),
            RecoveryStatus::Unverified => (icons::SHIELD_ALERT, "Verify this device"),
            RecoveryStatus::Enabled | RecoveryStatus::Unfinished | RecoveryStatus::Unknown => {
                return None;
            }
        };
        Some(
            div()
                .id("encryption-prompt")
                .flex()
                .items_center()
                .gap(px(PADDING))
                .px(px(PADDING * 1.5))
                .py(px(PADDING))
                .border_t_1()
                .border_color(rgb(theme::LINE))
                .text_size(px(theme::SMALL_TEXT_SIZE))
                .text_color(rgb(theme::TEXT_SECONDARY))
                .cursor_pointer()
                .hover(|style| style.text_color(rgb(theme::TEXT_BRIGHT)))
                .on_click(cx.listener(|this, _, window, cx| this.open_encryption(window, cx)))
                .child(div().flex_none().child(icon))
                .child(div().flex_1().min_w_0().truncate().child(label))
                .into_any_element(),
        )
    }

    fn render_recovery_options(&self, new_key: bool, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_wrap()
            .gap(px(PADDING))
            .when(new_key, |this| {
                this.child(
                    button("new-key", "Make a new key", ButtonKind::Primary).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.encryption_dialog = None;
                            this.client.security(SecurityCommand::ChangeRecoveryKey);
                            cx.notify();
                        },
                    )),
                )
            })
            .child(
                button(
                    "verify-device",
                    "Verify with another device",
                    ButtonKind::Plain,
                )
                .on_click(cx.listener(|this, _, _, cx| this.verify_this_device(cx))),
            )
            .child(
                button("reset-encryption", "Reset encryption", ButtonKind::Danger)
                    .on_click(cx.listener(|this, _, _, cx| this.ask_reset(cx))),
            )
            .into_any_element()
    }

    pub fn render_encryption_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        match self.encryption_dialog.as_ref()? {
            EncryptionDialog::Unlock { input, status, .. } => Some(dialog::render(
                "Unlock encrypted messages",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(PADDING * 2.0))
                    .child(dialog::with_status(input.clone().into_any_element(), status))
                    .child(div().text_color(rgb(theme::TEXT_SECONDARY)).child("Lost your key? You can also confirm this device from another device where you are signed in, or reset encryption as a last resort."))
                    .child(self.render_recovery_options(false, cx))
                    .into_any_element(),
                "Enter the recovery key you saved when you set up encryption, then press Enter."
                    .into(),
                cx,
            )),
            EncryptionDialog::Unverified => Some(dialog::render(
                "Verify this device",
                self.render_recovery_options(false, cx),
                UNVERIFIED.into(),
                cx,
            )),
            EncryptionDialog::NoKey => Some(dialog::render(
                "No saved recovery key",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(PADDING * 2.0))
                    .child(div().w_full().whitespace_normal().text_color(rgb(theme::TEXT)).child("There is no recovery key saved in your system keyring for this account."))
                    .child(self.render_recovery_options(
                        matches!(self.recovery, RecoveryStatus::Enabled | RecoveryStatus::Unfinished),
                        cx,
                    ))
                    .into_any_element(),
                "A new key replaces the old one, and the old one stops working. Verifying with another device unlocks your messages without a key."
                    .into(),
                cx,
            )),
            EncryptionDialog::ShowKey(key) => {
                let copied = key.clone();
                Some(dialog::render(
                    "Save your recovery key",
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(PADDING))
                        .child(
                            div()
                                .w_full()
                                .whitespace_normal()
                                .p(px(PADDING))
                                .rounded(px(theme::RADIUS))
                                .bg(rgb(theme::FIELD))
                                .font_family(theme::CODE_FONT)
                                .text_color(rgb(theme::TEXT_BRIGHT))
                                .child(key.clone()),
                        )
                        .child(
                            div()
                                .flex()
                                .justify_end()
                                .gap(px(PADDING))
                                .child(
                                    button("copy-key", "Copy", ButtonKind::Plain)
                                    .on_click(move |_, _, cx| {
                                        cx.write_to_clipboard(ClipboardItem::new_string(
                                            copied.to_string(),
                                        ))
                                    }),
                                )
                                .child(
                                    button("key-done", "Done", ButtonKind::Primary)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.close_dialogs(cx);
                                        })),
                                ),
                        )
                        .into_any_element(),
                    "You need this key to read encrypted messages on a new device. Keep it somewhere safe."
                        .into(),
                    cx,
                ))
            }
        }
    }
}
