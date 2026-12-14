use std::sync::Arc;

use gpui::{
    Context, Div, Pixels, Point, SharedString, Stateful, Window, div, prelude::*, px, relative, rgb,
};
use kith_core::{Channel, ChannelKind, Place};
use rustc_hash::FxHashSet;

use crate::{icons, theme};

use super::{
    super::{
        ChatView,
        menu::{Entry, Item, MenuAction},
    },
    ServerAction,
};

const BEFORE_ZONE: f32 = 0.35;
const PREVIEW_PADDING_X: f32 = 8.0;
const PREVIEW_PADDING_Y: f32 = 4.0;
const PREVIEW_MAX_WIDTH: f32 = 200.0;

pub struct DraggedServer {
    id: Arc<str>,
    name: SharedString,
}

pub struct DraggedCategory(DraggedChannel);

pub struct DraggedChannel {
    space_id: Arc<str>,
    room_id: Arc<str>,
    name: SharedString,
}

struct DragPreview(SharedString);

impl Render for DragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .max_w(px(PREVIEW_MAX_WIDTH))
            .px(px(PREVIEW_PADDING_X))
            .py(px(PREVIEW_PADDING_Y))
            .bg(rgb(theme::SURFACE))
            .border_1()
            .border_color(rgb(theme::POPOVER_LINE))
            .rounded(px(theme::RADIUS))
            .font_family(theme::TEXT_FONT)
            .text_size(px(theme::TEXT_SIZE))
            .text_color(rgb(theme::TEXT_BRIGHT))
            .truncate()
            .child(self.0.clone())
    }
}

pub fn draggable_server(
    element: Stateful<Div>,
    id: Arc<str>,
    name: SharedString,
    cx: &mut Context<ChatView>,
) -> Stateful<Div> {
    let target = id.clone();
    element
        .on_drag(DraggedServer { id, name }, |dragged, _, _, cx| {
            cx.new(|_| DragPreview(dragged.name.clone()))
        })
        .drag_over::<DraggedServer>(|style, _, _, _| style.bg(rgb(theme::FIELD)))
        .on_drop(cx.listener(move |this, dragged: &DraggedServer, _, _| {
            if dragged.id != target {
                this.move_server(dragged.id.clone(), Place::At(target.clone()));
            }
        }))
}

pub fn draggable_channel(
    element: Stateful<Div>,
    space_id: Arc<str>,
    room_id: Arc<str>,
    name: SharedString,
    cx: &mut Context<ChatView>,
) -> Stateful<Div> {
    let target = room_id.clone();
    let dragged = DraggedChannel {
        space_id,
        room_id,
        name,
    };
    element
        .on_drag(dragged, |dragged, _, _, cx| {
            cx.new(|_| DragPreview(dragged.name.clone()))
        })
        .drag_over::<DraggedChannel>(|style, _, _, _| style.bg(rgb(theme::FIELD)))
        .on_drop(cx.listener(move |this, dragged: &DraggedChannel, _, _| {
            this.drop_into(dragged, &target, &Place::At(target.clone()))
        }))
}

pub fn draggable_category(
    element: Stateful<Div>,
    space_id: Arc<str>,
    category_id: Arc<str>,
    name: SharedString,
    cx: &mut Context<ChatView>,
) -> Stateful<Div> {
    let dragged = DraggedCategory(DraggedChannel {
        space_id: space_id.clone(),
        room_id: category_id.clone(),
        name,
    });
    let into = Place::Into(category_id.clone());
    let zone = || div().absolute().left_0().w_full();
    element
        .relative()
        .on_drag(dragged, |dragged, _, _, cx| {
            cx.new(|_| DragPreview(dragged.0.name.clone()))
        })
        .drag_over::<DraggedChannel>(|style, _, _, _| style.bg(rgb(theme::FIELD)))
        .on_drop(cx.listener({
            let (category, place) = (category_id.clone(), into.clone());
            move |this, dragged: &DraggedChannel, _, _| this.drop_into(dragged, &category, &place)
        }))
        .child(
            zone()
                .top_0()
                .h(relative(BEFORE_ZONE))
                .drag_over::<DraggedCategory>(|style, _, _, _| {
                    style.border_t_2().border_color(rgb(theme::TEXT_SECONDARY))
                })
                .on_drop(cx.listener({
                    let (category, place) = (category_id.clone(), Place::At(category_id.clone()));
                    move |this, dragged: &DraggedCategory, _, _| {
                        this.drop_into(&dragged.0, &category, &place)
                    }
                })),
        )
        .child(
            zone()
                .bottom_0()
                .h(relative(1.0 - BEFORE_ZONE))
                .drag_over::<DraggedCategory>(|style, _, _, _| style.bg(rgb(theme::FIELD)))
                .on_drop(cx.listener(move |this, dragged: &DraggedCategory, _, _| {
                    this.drop_into(&dragged.0, &category_id, &into)
                })),
        )
}

fn inside<'a>(channels: &'a [Channel], category: &'a str) -> FxHashSet<&'a str> {
    let mut inside = FxHashSet::from_iter([category]);
    for channel in channels {
        if inside.contains(&*channel.parent) {
            inside.insert(&channel.id);
        }
    }
    inside
}

fn path(channels: &[Channel], category: &Channel) -> String {
    let mut path = category.name.to_string();
    let mut parent = &category.parent;
    while let Some(above) = channels.iter().find(|channel| channel.id == *parent) {
        path = format!("{} / {path}", above.name);
        parent = &above.parent;
    }
    path
}

impl ChatView {
    fn drop_into(&mut self, dragged: &DraggedChannel, target: &Arc<str>, place: &Place) {
        if dragged.room_id != *target && self.selected_space.as_ref() == Some(&dragged.space_id) {
            self.move_channel(
                dragged.space_id.clone(),
                dragged.room_id.clone(),
                place.clone(),
            );
        }
    }

    pub fn open_move_menu(
        &mut self,
        space_id: Arc<str>,
        room_id: Arc<str>,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let current = self
            .channels
            .iter()
            .find(|channel| channel.id == room_id)
            .map_or(&space_id, |channel| &channel.parent);
        let inside = inside(&self.channels, &room_id);
        let item = |category: &Arc<str>, label: SharedString| {
            Entry::Item(
                Item::new(
                    icons::FOLDER_MOVE,
                    label,
                    MenuAction::Server(ServerAction::MoveToCategory {
                        space_id: space_id.clone(),
                        room_id: room_id.clone(),
                        category: category.clone(),
                    }),
                )
                .checked(category == current)
                .enabled(category != current),
            )
        };
        let mut entries = vec![item(&space_id, "No category".into())];
        entries.extend(
            self.channels
                .iter()
                .filter(|channel| channel.kind == ChannelKind::Category)
                .filter(|channel| !inside.contains(&*channel.id))
                .map(|channel| item(&channel.id, path(&self.channels, channel).into())),
        );
        self.open_menu(position, entries, window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn channel(id: &str, kind: ChannelKind) -> Channel {
        Channel {
            id: id.into(),
            name: id.into(),
            kind,
            is_voice: false,
            parent: "space".into(),
            depth: 0,
        }
    }

    #[test]
    fn a_category_can_go_anywhere_but_into_itself() {
        let nested = |id: &str, kind, parent: &str| Channel {
            parent: parent.into(),
            ..channel(id, kind)
        };
        let channels = [
            channel("projects", ChannelKind::Category),
            nested("rust", ChannelKind::Category, "projects"),
            nested("help", ChannelKind::Room, "rust"),
            channel("games", ChannelKind::Category),
        ];
        let mut found: Vec<&str> = inside(&channels, "projects").into_iter().collect();
        found.sort_unstable();
        assert_eq!(found, ["help", "projects", "rust"]);
        assert_eq!(path(&channels, &channels[1]), "projects / rust");
        assert_eq!(path(&channels, &channels[3]), "games");
    }
}
