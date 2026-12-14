use std::{ops::Range, sync::Arc};

use gpui::{
    AnyElement, Context, MouseButton, MouseDownEvent, canvas, div, prelude::*, px, relative, rgb,
    uniform_list,
};
use kith_core::{EmojiCommand, ManagedPack, PackEdit};

use crate::{
    emoji::{CopySource, render_emoji},
    theme,
    ui::{ButtonKind, check_box},
};

use super::{Confirm, EmojiManager, GAP, PADDING, button, packs::pack_name};

const CELL_WIDTH: f32 = 176.0;
const CELL_HEIGHT: f32 = 44.0;
const CELL_EMOJI: f32 = 32.0;
const SELECTION_HEIGHT: f32 = 24.0;

impl EmojiManager {
    pub(super) fn render_toolbar(&self, pack: &ManagedPack, cx: &mut Context<Self>) -> AnyElement {
        let editable = pack.editable;
        let selected = self.checked.len();
        let targets = self.targets();
        let target_name = targets
            .get(self.target)
            .map(|target| pack_name(target))
            .unwrap_or_default();
        let target_count = targets.len();
        let has_targets = target_count > 0;
        let selection = div()
            .h(px(SELECTION_HEIGHT))
            .flex()
            .items_center()
            .gap(px(GAP))
            .child(
                div()
                    .text_size(px(theme::SMALL_TEXT_SIZE))
                    .text_color(rgb(theme::TEXT_SECONDARY))
                    .child(format!("{selected} selected")),
            )
            .child(button(
                "emoji-clear-selection",
                "Clear",
                ButtonKind::Plain,
                true,
                cx,
                |this, _, cx| {
                    this.checked.clear();
                    this.confirm = None;
                    cx.notify();
                },
            ))
            .when(editable, |this| {
                this.child(if self.confirm == Some(Confirm::Selected) {
                    button(
                        "emoji-delete-selected",
                        format!("Confirm delete of {selected}"),
                        ButtonKind::Danger,
                        true,
                        cx,
                        |this, _, cx| {
                            let codes: Vec<Arc<str>> = this.checked.drain().collect();
                            this.edit(vec![PackEdit::Remove(codes)], cx)
                        },
                    )
                } else {
                    button(
                        "emoji-delete-selected",
                        "Delete",
                        ButtonKind::Danger,
                        true,
                        cx,
                        |this, _, cx| {
                            this.confirm = Some(Confirm::Selected);
                            cx.notify();
                        },
                    )
                })
            })
            .when(has_targets, |this| {
                this.child(button(
                    "emoji-target",
                    format!("To: {target_name}"),
                    ButtonKind::Plain,
                    target_count > 1,
                    cx,
                    move |this, _, cx| {
                        this.target = (this.target + 1) % target_count;
                        cx.notify();
                    },
                ))
                .child(button(
                    "emoji-copy",
                    "Copy",
                    ButtonKind::Plain,
                    true,
                    cx,
                    |this, _, cx| this.transfer(true, cx),
                ))
                .when(editable, |this| {
                    this.child(button(
                        "emoji-move",
                        "Move",
                        ButtonKind::Plain,
                        true,
                        cx,
                        |this, _, cx| this.transfer(false, cx),
                    ))
                })
            });
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(GAP))
            .px(px(PADDING))
            .py(px(GAP))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(GAP))
                    .child(div().flex_1().min_w_0().child(self.search.clone()))
                    .child(button(
                        "emoji-select-all",
                        "Select all",
                        ButtonKind::Plain,
                        !self.filtered.is_empty(),
                        cx,
                        |this, _, cx| {
                            let codes: Vec<Arc<str>> = this
                                .current()
                                .map(|pack| {
                                    this.filtered
                                        .iter()
                                        .map(|index| pack.entries[*index].shortcode.clone())
                                        .collect()
                                })
                                .unwrap_or_default();
                            this.checked.extend(codes);
                            cx.notify();
                        },
                    ))
                    .when(editable, |this| {
                        this.child(button(
                            "emoji-add-images",
                            "Add images",
                            ButtonKind::Primary,
                            true,
                            cx,
                            |this, _, cx| this.choose_files(false, cx),
                        ))
                        .child(button(
                            "emoji-add-folder",
                            "Add folder",
                            ButtonKind::Plain,
                            true,
                            cx,
                            |this, _, cx| this.choose_files(true, cx),
                        ))
                    }),
            )
            .child(if selected > 0 {
                selection.into_any_element()
            } else {
                div()
                    .h(px(SELECTION_HEIGHT))
                    .flex()
                    .items_center()
                    .text_size(px(theme::SMALL_TEXT_SIZE))
                    .text_color(rgb(theme::MUTED))
                    .child(if editable {
                        "Click an emoji to edit it. Tick several to delete, copy or move them together."
                    } else {
                        "You can't edit this pack. Tick the ones you want to copy into your own."
                    })
                    .into_any_element()
            })
            .into_any_element()
    }

    pub(super) fn render_grid(&self, pack: &ManagedPack, cx: &mut Context<Self>) -> AnyElement {
        if self.filtered.is_empty() {
            let text = if !self.query.is_empty() {
                "No emoji match."
            } else if pack.editable {
                "No emoji yet. Add images or a whole folder."
            } else {
                "This pack is empty."
            };
            return div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_color(rgb(theme::MUTED))
                .child(text)
                .into_any_element();
        }
        let entity = cx.entity().downgrade();
        let known = self.grid_width;
        let probe = canvas(
            move |bounds, _, cx| {
                let width = f32::from(bounds.size.width);
                if width != known {
                    cx.defer(move |cx| {
                        let _ = entity.update(cx, |this, cx| {
                            this.grid_width = width;
                            cx.notify();
                        });
                    });
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();
        let columns = self.columns();
        div()
            .relative()
            .flex_1()
            .flex()
            .flex_col()
            .child(probe)
            .child(
                uniform_list(
                    "emoji-manager-grid",
                    self.filtered.len().div_ceil(columns),
                    cx.processor(|this, range: Range<usize>, _, cx| this.render_rows(range, cx)),
                )
                .track_scroll(&self.scroll)
                .flex_1()
                .px(px(GAP)),
            )
            .into_any_element()
    }

    fn columns(&self) -> usize {
        ((self.grid_width - 2.0 * GAP) / CELL_WIDTH).max(1.0) as usize
    }

    fn render_rows(&mut self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(pack) = self.current().cloned() else {
            return Vec::new();
        };
        range
            .map(|row| {
                let columns = self.columns();
                let start = row * columns;
                let end = (start + columns).min(self.filtered.len());
                div()
                    .w_full()
                    .h(px(CELL_HEIGHT))
                    .flex()
                    .children(
                        self.filtered[start..end]
                            .iter()
                            .map(|index| self.render_cell(&pack, *index, cx)),
                    )
                    .into_any_element()
            })
            .collect()
    }

    fn render_cell(&self, pack: &ManagedPack, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let entry = &pack.entries[index];
        let checked = self.checked.contains(&entry.shortcode);
        let focused = self.focused.as_ref() == Some(&entry.shortcode);
        let pointed = CopySource {
            emoji: entry.emoji.clone(),
            image: entry.image.clone(),
        };
        let (toggle, focus) = (entry.shortcode.clone(), entry.shortcode.clone());
        div()
            .id(("emoji-entry", index))
            .w(relative(1.0 / self.columns() as f32))
            .min_w_0()
            .h_full()
            .flex()
            .items_center()
            .gap(px(GAP / 2.0))
            .px(px(GAP / 2.0))
            .rounded(px(theme::RADIUS))
            .when(focused, |this| this.bg(rgb(theme::SELECTED)))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(theme::FIELD)))
            .on_click(
                cx.listener(move |this, _, window, cx| this.focus_emoji(focus.clone(), window, cx)),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |_, event: &MouseDownEvent, window, cx| {
                    crate::emoji::open_menu(pointed.clone(), false, event.position, window, cx)
                }),
            )
            .child(
                div()
                    .id(("emoji-check", index))
                    .flex_none()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        if !this.checked.remove(&toggle) {
                            this.checked.insert(toggle.clone());
                        }
                        this.confirm = None;
                        cx.notify();
                    }))
                    .child(check_box(checked)),
            )
            .child(render_emoji(&entry.emoji, CELL_EMOJI, cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(theme::SMALL_TEXT_SIZE))
                    .text_color(rgb(theme::TEXT_SECONDARY))
                    .children(self.labels.get(index).cloned()),
            )
            .into_any_element()
    }

    fn transfer(&mut self, keep: bool, cx: &mut Context<Self>) {
        let Some(from) = self.pack.clone() else {
            return;
        };
        let Some(to) = self
            .targets()
            .get(self.target)
            .map(|target| target.pack.clone())
        else {
            return;
        };
        let shortcodes: Vec<Arc<str>> = if keep {
            self.checked.iter().cloned().collect()
        } else {
            self.checked.drain().collect()
        };
        if shortcodes.is_empty() {
            return;
        }
        self.send(
            EmojiCommand::CopyEmoji {
                from,
                to,
                shortcodes,
                keep,
            },
            cx,
        );
    }
}
