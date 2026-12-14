use std::{collections::hash_map::Entry, ops::Range, sync::Arc};

use gpui::{
    AnyElement, Context, FontWeight, Image, ImageSource, ObjectFit, SharedString, div, prelude::*,
    px, rgb,
};
use kith_core::{Embed, GifCommand, LinkPreview, MediaRef};

use crate::{settings::Settings, theme};

use super::{
    ChatView, media,
    media_cache::{self, MediaState},
    timeline::{MessageRow, Row},
};

const CARD_WIDTH: f32 = 420.0;
const CARD_PADDING: f32 = 10.0;
const CARD_GAP: f32 = 4.0;
const DESCRIPTION_LINES: usize = 3;
const SPACING: f32 = 4.0;

pub enum EmbedState {
    Loading,
    Ready(Box<Ready>),
    Missing,
}

pub struct Ready {
    url: SharedString,
    site: Option<SharedString>,
    title: Option<SharedString>,
    description: Option<SharedString>,
    image: Option<Arc<Image>>,
    media: Option<MediaRef>,
    image_url: Option<Arc<str>>,
    link: Arc<str>,
    size: Option<(u32, u32)>,
    media_only: bool,
}

impl ChatView {
    pub fn request_embeds(&mut self, range: Range<usize>, cx: &mut Context<Self>) {
        if !cx.global::<Settings>().link_previews {
            return;
        }
        for index in range {
            let Some(Row::Message(message)) = self.row_at(index) else {
                continue;
            };
            let Some(url) = message.embed_url.clone() else {
                continue;
            };
            if !self.embeds.contains_key(&url) && kith_core::parse_link(&url).is_none() {
                self.embeds.insert(url.clone(), EmbedState::Loading);
                self.client
                    .gifs(GifCommand::LoadEmbed(Arc::from(url.as_ref())));
            }
        }
    }

    pub fn embed_loaded(&mut self, url: Arc<str>, embed: Option<Embed>, cx: &mut Context<Self>) {
        let Some(embed) = embed else {
            let encrypted = self.open_room.as_ref().is_some_and(|room| room.encrypted);
            if !encrypted || cx.global::<Settings>().encrypted_link_previews {
                self.client.preview_link(url);
            } else {
                self.embeds
                    .insert(SharedString::from(url), EmbedState::Missing);
            }
            return;
        };
        self.embed_ready(url, Some(ready(embed)), cx);
    }

    pub fn link_previewed(
        &mut self,
        url: Arc<str>,
        preview: Option<Arc<LinkPreview>>,
        cx: &mut Context<Self>,
    ) {
        if !self.embeds.contains_key(&*url) {
            return;
        }
        let card = preview
            .filter(|preview| preview.title.is_some() || preview.image.is_some())
            .map(|preview| preview_card(&url, &preview));
        if let Some(media) = card.as_ref().and_then(|card| card.media.clone())
            && let Entry::Vacant(entry) = self.media.entries.entry((media.key.clone(), true))
        {
            entry.insert(MediaState::Loading);
            self.client.load_media(media, true);
        }
        self.embed_ready(url, card, cx);
    }

    fn embed_ready(&mut self, url: Arc<str>, card: Option<Ready>, cx: &mut Context<Self>) {
        let state = match card {
            Some(card) => EmbedState::Ready(Box::new(card)),
            None => EmbedState::Missing,
        };
        self.embeds.insert(SharedString::from(url), state);
        self.list_state.remeasure();
        cx.notify();
    }
}

fn preview_card(url: &Arc<str>, preview: &LinkPreview) -> Ready {
    Ready {
        url: url.clone().into(),
        site: preview.site.clone().map(Into::into),
        title: preview.title.clone().map(Into::into),
        description: preview.description.clone().map(Into::into),
        image: None,
        media: preview.image.clone(),
        image_url: None,
        link: url.clone(),
        size: preview.width.zip(preview.height),
        media_only: false,
    }
}

fn ready(embed: Embed) -> Ready {
    let image = embed.image.and_then(|bytes| {
        media_cache::image_format(&bytes)
            .map(|format| Arc::new(Image::from_bytes(format, bytes.to_vec())))
    });
    Ready {
        link: embed.url.clone(),
        url: embed.url.into(),
        site: embed.site.map(Into::into),
        title: embed.title.map(Into::into),
        description: embed.description.map(Into::into),
        size: (embed.width > 0 && embed.height > 0).then_some((embed.width, embed.height)),
        media_only: embed.media_only && image.is_some(),
        image_url: embed.image_url,
        image,
        media: None,
    }
}

fn state<'a>(view: &'a ChatView, row: &MessageRow) -> Option<&'a Ready> {
    match view.embeds.get(row.embed_url.as_ref()?)? {
        EmbedState::Ready(ready) => Some(ready),
        EmbedState::Loading | EmbedState::Missing => None,
    }
}

pub fn hides_text(view: &ChatView, row: &MessageRow) -> bool {
    state(view, row).is_some_and(|ready| ready.media_only && row.plain.trim() == ready.url.as_ref())
}

pub fn render(
    view: &ChatView,
    row: &MessageRow,
    index: usize,
    cx: &mut Context<ChatView>,
) -> Option<AnyElement> {
    if !cx.global::<Settings>().link_previews {
        return None;
    }
    let ready = state(view, row)?;
    let animate = cx.global::<Settings>().animate_gifs;
    let star = ready
        .image_url
        .clone()
        .filter(|_| ready.media_only)
        .map(|src| {
            let link = ready.link.clone();
            let favorited = view.gifs.read(cx).is_favorite(&link);
            let (width, height) = ready.size.unwrap_or_default();
            let gif = kith_core::Gif {
                url: link,
                src,
                width,
                height,
                klipy_slug: None,
                unavailable: false,
                encrypted: None,
            };
            let gifs = view.gifs.clone();
            media::favorite_star(favorited, false, move |cx| {
                gifs.update(cx, |gifs, _| gifs.set_favorite(gif.clone(), !favorited))
            })
        });
    let source = match (&ready.image, &ready.media) {
        (Some(image), _) => Some(ImageSource::Image(image.clone())),
        (None, Some(media)) => view.media.best(&media.key),
        (None, None) => None,
    };
    let image = source.map(|image| {
        let (width, height) = media::fit(ready.size, media::max_width(index));
        let picture = crate::ui::picture(image, ObjectFit::Contain);
        let url = ready.url.clone();
        div()
            .id("embed-image")
            .group(media::GIF_GROUP)
            .relative()
            .flex_none()
            .overflow_hidden()
            .max_w_full()
            .w(px(width))
            .h(px(height))
            .mt(px(SPACING))
            .cursor_pointer()
            .on_click(move |_, _, cx| cx.open_url(&url))
            .child(if animate {
                picture.id("embed-animation").into_any_element()
            } else {
                picture.into_any_element()
            })
            .children(star)
    });
    if ready.media_only {
        return image.map(IntoElement::into_any_element);
    }
    let url = ready.url.clone();
    Some(
        div()
            .flex()
            .flex_col()
            .gap(px(CARD_GAP))
            .mt(px(SPACING))
            .max_w(px(CARD_WIDTH))
            .p(px(CARD_PADDING))
            .rounded(px(theme::RADIUS))
            .bg(rgb(theme::FIELD))
            .when_some(ready.site.clone(), |this, site| {
                this.child(
                    div()
                        .truncate()
                        .text_size(px(theme::SMALL_TEXT_SIZE))
                        .text_color(rgb(theme::MUTED))
                        .child(site),
                )
            })
            .when_some(ready.title.clone(), |this, title| {
                this.child(
                    div()
                        .id("embed-title")
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_BRIGHT))
                        .cursor_pointer()
                        .hover(|style| style.underline())
                        .on_click(move |_, _, cx| cx.open_url(&url))
                        .child(title),
                )
            })
            .when_some(ready.description.clone(), |this, description| {
                this.child(
                    div()
                        .w_full()
                        .line_clamp(DESCRIPTION_LINES)
                        .text_size(px(theme::SMALL_TEXT_SIZE))
                        .text_color(rgb(theme::TEXT_SECONDARY))
                        .child(description),
                )
            })
            .children(image)
            .into_any_element(),
    )
}
