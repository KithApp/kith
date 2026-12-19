use std::{cell::Cell, collections::hash_map::Entry, rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, Bounds, ContentMask, Context, DevicePixels, ImageSource, ObjectFit, Pixels,
    RenderImage, Size, Window, canvas, div, img, prelude::*, px, rgb, size,
};
use kith_core::MediaRef;

use crate::{
    motion::{Glide, PICTURE_CLOSES, PICTURE_OPENS, between},
    skeleton, theme,
    ui::page_close,
};

use super::{ChatView, media_cache::MediaState, player::Spot};

const PADDING: f32 = 48.0;
const SAME_SHAPE: f32 = 0.02;

type PixelSize = Size<DevicePixels>;

#[derive(Clone, Copy)]
struct Thumbnail {
    bounds: Bounds<Pixels>,
    visible: Bounds<Pixels>,
}

pub struct Viewer {
    key: Arc<str>,
    size: Option<(u32, u32)>,
    spot: Option<Spot>,
    thumbnail: Rc<Cell<Option<Thumbnail>>>,
    open: Glide,
}

impl Viewer {
    fn is_closing(&self) -> bool {
        self.open.target() == 0.0
    }

    pub fn thumbnail_at(&self, spot: &Spot) -> Option<AnyElement> {
        if self.spot.as_ref() != Some(spot) {
            return None;
        }
        let thumbnail = self.thumbnail.clone();
        let probe = canvas(
            move |bounds, window, _| {
                let visible = bounds.intersect(&window.content_mask().bounds);
                let shown = visible.size.width > px(0.0) && visible.size.height > px(0.0);
                thumbnail.set(shown.then_some(Thumbnail { bounds, visible }));
            },
            |_, _, _, _| {},
        );
        Some(probe.size_full().into_any_element())
    }
}

impl ChatView {
    pub fn open_viewer(
        &mut self,
        media: MediaRef,
        size: Option<(u32, u32)>,
        spot: Option<Spot>,
        cx: &mut Context<Self>,
    ) {
        for thumbnail in [true, false] {
            if let Some(state) = self.media.entries.get_mut(&(media.key.clone(), thumbnail))
                && matches!(state, MediaState::Failed)
            {
                *state = MediaState::Loading;
                self.client.load_media(media, thumbnail);
                cx.notify();
                return;
            }
        }
        if let Entry::Vacant(entry) = self.media.entries.entry((media.key.clone(), false)) {
            entry.insert(MediaState::Loading);
            self.client.load_media(media.clone(), false);
        }
        self.viewer = Some(Viewer {
            key: media.key,
            size,
            spot,
            thumbnail: Rc::default(),
            open: Glide::new(0.0, 1.0, PICTURE_OPENS, cx),
        });
        cx.notify();
    }

    pub fn is_viewing(&self) -> bool {
        self.viewer
            .as_ref()
            .is_some_and(|viewer| !viewer.is_closing())
    }

    pub fn close_viewer(&mut self, cx: &mut Context<Self>) {
        let Some(viewer) = &mut self.viewer else {
            return;
        };
        if viewer.thumbnail.get().is_some() {
            viewer.open.aim(0.0, PICTURE_CLOSES, cx);
        } else {
            self.viewer = None;
        }
        cx.notify();
    }

    pub fn advance_viewer(&mut self, window: &Window) {
        let Some(viewer) = &self.viewer else {
            return;
        };
        if viewer.open.is_moving() {
            window.request_animation_frame();
        } else if viewer.is_closing() {
            self.viewer = None;
            return;
        }
        viewer.thumbnail.set(None);
    }

    pub fn render_viewer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let viewer = self.viewer.as_ref()?;
        let open = viewer.open.value();
        let images = self.media.ready(&viewer.key).collect::<Vec<_>>();
        let content = if images.is_empty() {
            skeleton::spinner(cx).into_any_element()
        } else {
            render_picture(images, viewer.size, viewer.thumbnail.clone(), open)
        };
        Some(
            div()
                .id("viewer")
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(rgb(theme::BACKGROUND).alpha(open))
                .when(!viewer.is_closing(), |this| {
                    this.occlude()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| this.close_viewer(cx)))
                })
                .child(content)
                .child(
                    page_close("viewer-close")
                        .opacity(open)
                        .on_click(cx.listener(|this, _, _, cx| this.close_viewer(cx))),
                )
                .into_any_element(),
        )
    }
}

fn render_picture(
    images: Vec<(bool, ImageSource)>,
    announced: Option<(u32, u32)>,
    thumbnail: Rc<Cell<Option<Thumbnail>>>,
    open: f32,
) -> AnyElement {
    canvas(
        move |area, window, cx| {
            let (small, image) = images
                .into_iter()
                .find_map(|(small, image)| Some((small, decoded(image, window, cx)?)))?;
            let own = image.size(0);
            let size = match announced {
                Some(announced) if small => full_size(own, announced),
                _ => own,
            };
            let place = ObjectFit::ScaleDown.get_bounds(area.dilate(px(-PADDING)), size);
            let (bounds, visible) = match thumbnail.get() {
                Some(from) => (
                    between(
                        ObjectFit::Contain.get_bounds(from.bounds, size),
                        place,
                        open,
                    ),
                    between(from.visible, place, open),
                ),
                None => (place, place),
            };
            let mask = Some(ContentMask { bounds: visible });
            let mut picture = img(image)
                .id("viewer-image")
                .w(bounds.size.width)
                .h(bounds.size.height)
                .object_fit(ObjectFit::Contain)
                .into_any_element();
            window.with_content_mask(mask, |window| {
                picture.layout_as_root(bounds.size.into(), window, cx);
                picture.prepaint_at(bounds.origin, window, cx);
            });
            Some((picture, mask))
        },
        |_, shown, window, cx| {
            if let Some((mut picture, mask)) = shown {
                window.with_content_mask(mask, |window| picture.paint(window, cx));
            }
        },
    )
    .absolute()
    .size_full()
    .into_any_element()
}

fn decoded(image: ImageSource, window: &mut Window, cx: &mut App) -> Option<Arc<RenderImage>> {
    match image {
        ImageSource::Image(image) => image.use_render_image(window, cx),
        ImageSource::Render(image) => Some(image),
        ImageSource::Resource(_) | ImageSource::Custom(_) => None,
    }
}

fn full_size(thumbnail: PixelSize, (width, height): (u32, u32)) -> PixelSize {
    let (Ok(width), Ok(height)) = (i32::try_from(width), i32::try_from(height)) else {
        return thumbnail;
    };
    let shape = |width: i32, height: i32| width as f32 / height as f32;
    let expected = shape(thumbnail.width.0, thumbnail.height.0);
    if width < thumbnail.width.0
        || height < thumbnail.height.0
        || (shape(width, height) / expected - 1.0).abs() > SAME_SHAPE
    {
        return thumbnail;
    }
    size(DevicePixels(width), DevicePixels(height))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_announced_size_counts_only_when_it_fits_the_thumbnail() {
        let pixels = |width, height| size(DevicePixels(width), DevicePixels(height));
        let thumbnail = pixels(800, 500);
        assert_eq!(full_size(thumbnail, (1600, 1001)), pixels(1600, 1001));
        for wrong in [(1600, 1600), (80, 50), (0, 0), (u32::MAX, u32::MAX)] {
            assert_eq!(full_size(thumbnail, wrong), thumbnail, "{wrong:?}");
        }
    }
}
