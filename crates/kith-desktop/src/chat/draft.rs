use std::time::Duration;

use gpui::{Context, SharedString, Window};
use kith_core::{Draft, DraftTarget, MessageId};

use crate::people;

use super::{ChatView, compose::Compose, timeline::Row};

const SAVE_DELAY: Duration = Duration::from_secs(1);

impl ChatView {
    fn draft(&self, cx: &Context<Self>) -> Draft {
        let text = self.composer.read(cx).text().to_string();
        Draft {
            target: match &self.compose {
                _ if text.is_empty() => DraftTarget::New,
                Compose::New => DraftTarget::New,
                Compose::Reply { id, .. } => DraftTarget::Reply(id.clone()),
                Compose::Edit { id } => DraftTarget::Edit(id.clone()),
            },
            text,
        }
    }

    pub fn schedule_draft(&mut self, cx: &mut Context<Self>) {
        self.draft_saving = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SAVE_DELAY).await;
            let _ = this.update(cx, |this, cx| this.store_draft(cx));
        }));
    }

    pub fn store_draft(&mut self, cx: &mut Context<Self>) {
        self.draft_saving = None;
        let Some(room) = &self.open_room else {
            return;
        };
        let draft = self.draft(cx);
        if draft == self.saved_draft {
            return;
        }
        self.saved_draft = draft.clone();
        self.client
            .save_draft(room.id.clone(), self.active_thread(), draft);
    }

    pub fn draft_loaded(
        &mut self,
        room_id: &str,
        thread_id: Option<&str>,
        draft: Draft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.is_open(room_id)
            || self.active_thread().as_deref() != thread_id
            || !matches!(self.compose, Compose::New)
            || !self.composer.read(cx).text().is_empty()
        {
            return;
        }
        self.compose = match &draft.target {
            DraftTarget::New => Compose::New,
            DraftTarget::Reply(id) => Compose::Reply {
                label: self.reply_label(id, cx),
                id: id.clone(),
            },
            DraftTarget::Edit(id) => Compose::Edit { id: id.clone() },
        };
        self.composer.update(cx, |composer, cx| {
            composer.set_text(&draft.text, window, cx)
        });
        self.saved_draft = draft;
        cx.notify();
    }

    pub fn reply_label(&self, id: &MessageId, cx: &Context<Self>) -> Option<SharedString> {
        let Row::Message(row) = self.row_at(self.row_index(id)?)? else {
            return None;
        };
        let name = people::name(&row.sender_id, &row.sender_name, cx);
        Some(format!("Replying to {name}").into())
    }

    pub fn find_reply_label(&mut self, cx: &Context<Self>) {
        if let Compose::Reply { id, label: None } = &self.compose {
            let label = self.reply_label(&id.clone(), cx);
            if let Compose::Reply { label: shown, .. } = &mut self.compose {
                *shown = label;
            }
        }
    }

    pub fn is_restored_draft(&self, text: &str) -> bool {
        !text.is_empty() && text == self.saved_draft.text
    }
}
