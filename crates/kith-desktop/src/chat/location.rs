use gpui::{
    AnyElement, Context, Entity, Focusable, SharedString, Subscription, Window, div, prelude::*, px,
};
use kith_core::{MapPlace, MessageCommand, ThreadCommand};

use crate::input::{Submitted, TextInput};

use super::{
    ChatView,
    dialog::{self, Status},
    server::form,
};

const GAP: f32 = 16.0;
const INVALID: &str =
    "That is not a place. Paste a map link, or coordinates like 52.5163, 13.3777.";
const MAX_LATITUDE: f64 = 90.0;
const MAX_LONGITUDE: f64 = 180.0;

pub struct LocationDialog {
    place: Entity<TextInput>,
    name: Entity<TextInput>,
    status: Status,
    _subscriptions: [Subscription; 2],
}

impl ChatView {
    pub fn open_location(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let place = cx.new(|cx| TextInput::new("Map link or coordinates", false, cx));
        let name = cx.new(|cx| TextInput::new("What is there", false, cx));
        let focus = place.focus_handle(cx);
        window.focus(&focus, cx);
        let subscriptions = [&place, &name]
            .map(|input| cx.subscribe(input, |this, _, _: &Submitted, cx| this.share_location(cx)));
        self.location = Some(LocationDialog {
            place,
            name,
            status: Status::Idle,
            _subscriptions: subscriptions,
        });
        cx.notify();
    }

    fn share_location(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = &mut self.location else {
            return;
        };
        let source = dialog.place.read(cx).text().trim().to_owned();
        let Some(place) = parse_place(&source) else {
            dialog.status = Status::Failed(INVALID.into());
            cx.notify();
            return;
        };
        let name = dialog.name.read(cx).text().trim().to_owned();
        let text = if name.is_empty() {
            format!("{}, {}", place.latitude, place.longitude)
        } else {
            name
        };
        if self.composing_in_thread() {
            self.client
                .thread(ThreadCommand::ShareLocation { place, text });
        } else {
            self.client
                .message(MessageCommand::ShareLocation { place, text });
        }
        self.close_dialogs(cx);
    }

    pub fn render_location_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let dialog = self.location.as_ref()?;
        let body = div()
            .flex()
            .flex_col()
            .gap(px(GAP))
            .child(dialog::with_status(
                form::field("Place", &dialog.place),
                &dialog.status,
            ))
            .child(form::field("Name, if you want to give one", &dialog.name))
            .child(form::actions(vec![
                form::cancel("location-cancel", "Cancel", cx),
                form::button(
                    "location-share",
                    "Share",
                    true,
                    true,
                    Box::new(|this, _, cx| this.share_location(cx)),
                    cx,
                ),
            ]))
            .into_any_element();
        Some(dialog::render(
            "Share a location",
            body,
            SharedString::from("Kith never reads where you are. Copy a link from any map."),
            cx,
        ))
    }
}

fn parse_place(source: &str) -> Option<MapPlace> {
    let after = |mark: &str| source.split_once(mark).map(|(_, rest)| rest);
    let pair = if let (Some(latitude), Some(longitude)) = (after("mlat="), after("mlon=")) {
        Some((number(latitude)?, number(longitude)?))
    } else if let Some(map) = after("#map=") {
        let mut parts = map.split('/').skip(1);
        Some((number(parts.next()?)?, number(parts.next()?)?))
    } else {
        let text = after("geo:").or_else(|| after("/@")).unwrap_or(source);
        let (latitude, longitude) = text.split_once(',')?;
        Some((number(latitude)?, number(longitude)?))
    };
    pair.filter(|(latitude, longitude)| {
        latitude.abs() <= MAX_LATITUDE && longitude.abs() <= MAX_LONGITUDE
    })
    .map(|(latitude, longitude)| MapPlace {
        latitude,
        longitude,
    })
}

fn number(text: &str) -> Option<f64> {
    let text = text.trim();
    let end = text
        .find(|letter: char| !letter.is_ascii_digit() && !matches!(letter, '.' | '-' | '+'))
        .unwrap_or(text.len());
    text[..end].parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_come_from_coordinates_and_map_links() {
        let place = Some(MapPlace {
            latitude: 52.5,
            longitude: -13.25,
        });
        for source in [
            "52.5, -13.25",
            "geo:52.5,-13.25;u=35",
            "https://www.openstreetmap.org/?mlat=52.5&mlon=-13.25#map=16/1/1",
            "https://www.openstreetmap.org/#map=17/52.5/-13.25",
            "https://www.google.com/maps/@52.5,-13.25,15z",
        ] {
            assert_eq!(parse_place(source), place, "{source}");
        }
        for source in ["Berlin", "95, 10", "https://example.org/a,b"] {
            assert_eq!(parse_place(source), None, "{source}");
        }
    }
}
