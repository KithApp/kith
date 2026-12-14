use gpui::{
    AnyElement, Context, Entity, Focusable, SharedString, Subscription, Window, div, prelude::*, px,
};
use kith_core::{MAX_POLL_ANSWERS, MIN_POLL_ANSWERS, MessageId, PollCommand, ThreadCommand};

use crate::{
    icons,
    input::{Submitted, TextInput},
    ui::switch,
};

use super::{ChatView, dialog, server::form};

const ANSWER_GAP: f32 = 8.0;
const QUESTION_PLACEHOLDER: &str = "What do you want to ask?";
const ANSWER_PLACEHOLDER: &str = "An answer";

pub struct PollDialog {
    question: Entity<TextInput>,
    answers: Vec<Entity<TextInput>>,
    several: bool,
    hidden: bool,
    editing: Option<MessageId>,
    _subscriptions: Vec<Subscription>,
}

impl ChatView {
    pub fn open_poll_dialog(
        &mut self,
        question: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = poll_input(QUESTION_PLACEHOLDER, cx);
        input.update(cx, |input, cx| input.set_text(question, window, cx));
        let mut dialog = PollDialog {
            question: input.clone(),
            answers: Vec::new(),
            several: false,
            hidden: false,
            editing: None,
            _subscriptions: Vec::new(),
        };
        self.watch_poll_input(&mut dialog, &input, window, cx);
        for _ in 0..MIN_POLL_ANSWERS {
            self.push_poll_answer(&mut dialog, window, cx);
        }
        let focus = if question.is_empty() {
            dialog.question.focus_handle(cx)
        } else {
            dialog.answers[0].focus_handle(cx)
        };
        window.focus(&focus, cx);
        self.poll_dialog = Some(dialog);
        cx.notify();
    }

    pub fn edit_poll(
        &mut self,
        id: MessageId,
        question: &str,
        answers: &[SharedString],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_poll_dialog(question, window, cx);
        let Some(mut dialog) = self.poll_dialog.take() else {
            return;
        };
        while dialog.answers.len() < answers.len() {
            self.push_poll_answer(&mut dialog, window, cx);
        }
        for (input, answer) in dialog.answers.iter().zip(answers) {
            input.update(cx, |input, cx| input.set_text(answer, window, cx));
        }
        dialog.editing = Some(id);
        self.poll_dialog = Some(dialog);
        cx.notify();
    }

    fn watch_poll_input(
        &self,
        dialog: &mut PollDialog,
        input: &Entity<TextInput>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        dialog
            ._subscriptions
            .push(cx.observe(input, |_, _, cx| cx.notify()));
        dialog._subscriptions.push(cx.subscribe_in(
            input,
            window,
            |this, _, _: &Submitted, _, cx| this.submit_poll(cx),
        ));
    }

    fn push_poll_answer(
        &self,
        dialog: &mut PollDialog,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = poll_input(ANSWER_PLACEHOLDER, cx);
        self.watch_poll_input(dialog, &input, window, cx);
        dialog.answers.push(input);
    }

    fn add_poll_answer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut dialog) = self.poll_dialog.take() else {
            return;
        };
        if dialog.answers.len() < MAX_POLL_ANSWERS {
            self.push_poll_answer(&mut dialog, window, cx);
            if let Some(last) = dialog.answers.last() {
                let focus = last.focus_handle(cx);
                window.focus(&focus, cx);
            }
        }
        self.poll_dialog = Some(dialog);
    }

    fn submit_poll(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = &self.poll_dialog else {
            return;
        };
        let Some((question, answers)) = poll_content(dialog, cx) else {
            return;
        };
        if let Some(id) = dialog.editing.clone() {
            self.client.poll(PollCommand::Edit {
                id,
                question,
                answers,
            });
            self.poll_dialog = None;
            self.refocus_composer = true;
            cx.notify();
            return;
        }
        let command = PollCommand::Create {
            question,
            max_choices: if dialog.several {
                u32::try_from(answers.len()).unwrap_or(1)
            } else {
                1
            },
            answers,
            hidden_until_end: dialog.hidden,
        };
        if self.composing_in_thread() {
            self.client.thread(ThreadCommand::Poll(command));
        } else {
            self.client.poll(command);
        }
        self.poll_dialog = None;
        self.refocus_composer = true;
        cx.notify();
    }

    pub fn render_poll_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let dialog = self.poll_dialog.as_ref()?;
        let create = dialog.editing.is_none();
        let hint = if create {
            "Everyone in the room can vote and change their vote until you end the poll."
        } else {
            "Votes that are already in can get lost when you change the answers."
        };
        let ready = poll_content(dialog, cx).is_some();
        let removable = dialog.answers.len() > MIN_POLL_ANSWERS;
        let answers = div()
            .flex()
            .flex_col()
            .gap(px(ANSWER_GAP))
            .child(form::label("Answers"))
            .children(dialog.answers.iter().enumerate().map(|(index, input)| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(ANSWER_GAP))
                    .child(div().flex_1().min_w_0().child(input.clone()))
                    .when(removable, |this| {
                        this.child(form::icon_button(
                            ("remove-answer", index),
                            icons::CLOSE,
                            "Remove this answer",
                            true,
                            Box::new(move |this, _, _| {
                                if let Some(dialog) = &mut this.poll_dialog {
                                    dialog.answers.remove(index);
                                }
                            }),
                            cx,
                        ))
                    })
            }))
            .into_any_element();
        let body = form::body(vec![
            Some(form::field("Question", &dialog.question)),
            Some(answers),
            create.then(|| {
                option_row(
                    "poll-several",
                    "People can choose several answers",
                    dialog.several,
                    |dialog| &mut dialog.several,
                    cx,
                )
            }),
            create.then(|| {
                option_row(
                    "poll-hidden",
                    "Hide the results until the poll ends",
                    dialog.hidden,
                    |dialog| &mut dialog.hidden,
                    cx,
                )
            }),
            Some(form::actions(vec![
                form::button(
                    "poll-add-answer",
                    "Add answer",
                    false,
                    dialog.answers.len() < MAX_POLL_ANSWERS,
                    Box::new(|this, window, cx| this.add_poll_answer(window, cx)),
                    cx,
                ),
                form::cancel("poll-cancel", "Cancel", cx),
                form::button(
                    "poll-create",
                    if create { "Create poll" } else { "Save" },
                    true,
                    ready,
                    Box::new(|this, _, cx| this.submit_poll(cx)),
                    cx,
                ),
            ])),
        ]);
        Some(dialog::render(
            if create {
                "Create a poll"
            } else {
                "Edit the poll"
            },
            body,
            hint.into(),
            cx,
        ))
    }
}

fn option_row(
    id: &'static str,
    label: &'static str,
    on: bool,
    field: fn(&mut PollDialog) -> &mut bool,
    cx: &mut Context<ChatView>,
) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(ANSWER_GAP))
        .child(div().flex_1().min_w_0().child(label))
        .child(switch(id, on).on_click(cx.listener(move |this, _, _, cx| {
            if let Some(dialog) = &mut this.poll_dialog {
                *field(dialog) = !on;
                cx.notify();
            }
        })))
        .into_any_element()
}

fn poll_input(placeholder: &'static str, cx: &mut Context<ChatView>) -> Entity<TextInput> {
    cx.new(|cx| TextInput::new(placeholder, false, cx))
}

fn poll_content(dialog: &PollDialog, cx: &gpui::App) -> Option<(String, Vec<String>)> {
    let question = dialog.question.read(cx).text().trim().to_string();
    let answers: Vec<String> = dialog
        .answers
        .iter()
        .map(|input| input.read(cx).text().trim().to_string())
        .filter(|answer| !answer.is_empty())
        .collect();
    (!question.is_empty() && answers.len() >= MIN_POLL_ANSWERS).then_some((question, answers))
}
