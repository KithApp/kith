use std::{io::Cursor, sync::Arc};

use gpui::RenderImage;
use image::{
    AnimationDecoder, Delay, Frame, ImageFormat, RgbaImage,
    codecs::{gif::GifDecoder, webp::WebPDecoder},
    imageops::{self, FilterType},
};

const FRAME_BUDGET_BYTES: usize = 3 * 1024 * 1024;
const BYTES_PER_PIXEL: usize = 4;
const MIN_FRAME_DELAY_MS: u32 = 20;
const DEFAULT_FRAME_DELAY_MS: u32 = 100;

pub struct Decoded {
    pub image: Arc<RenderImage>,
    pub bytes: usize,
}

struct Frames {
    frames: Vec<(RgbaImage, u32)>,
    bytes: usize,
    step: usize,
    seen: usize,
    width: u32,
}

impl Frames {
    fn push(&mut self, image: RgbaImage, delay_ms: u32) {
        let delay_ms = if delay_ms < MIN_FRAME_DELAY_MS {
            DEFAULT_FRAME_DELAY_MS
        } else {
            delay_ms
        };
        let keep = self.seen.is_multiple_of(self.step);
        self.seen += 1;
        if !keep {
            if let Some((_, last)) = self.frames.last_mut() {
                *last += delay_ms;
            }
            return;
        }
        let image = scale(image, self.width);
        self.bytes += image.len();
        self.frames.push((image, delay_ms));
        if self.bytes > FRAME_BUDGET_BYTES && self.frames.len() > 1 {
            halve(&mut self.frames);
            self.bytes = self.frames.iter().map(|(image, _)| image.len()).sum();
            self.step *= 2;
        }
    }
}

pub fn decode(bytes: &[u8], width: u32) -> Option<Decoded> {
    let mut frames = Frames {
        frames: Vec::new(),
        bytes: 0,
        step: 1,
        seen: 0,
        width: width.max(1),
    };
    match image::guess_format(bytes).ok()? {
        ImageFormat::Gif => animate(GifDecoder::new(Cursor::new(bytes)).ok()?, &mut frames)?,
        ImageFormat::WebP => {
            let decoder = WebPDecoder::new(Cursor::new(bytes)).ok()?;
            if decoder.has_animation() {
                animate(decoder, &mut frames)?;
            } else {
                frames.push(image::load_from_memory(bytes).ok()?.into_rgba8(), 0);
            }
        }
        _ => frames.push(image::load_from_memory(bytes).ok()?.into_rgba8(), 0),
    }
    if frames.frames.is_empty() {
        return None;
    }
    let bytes = frames.bytes;
    let frames: Vec<Frame> = frames
        .frames
        .into_iter()
        .map(|(mut image, delay_ms)| {
            for pixel in image.as_chunks_mut::<BYTES_PER_PIXEL>().0 {
                pixel.swap(0, 2);
            }
            Frame::from_parts(image, 0, 0, Delay::from_numer_denom_ms(delay_ms, 1))
        })
        .collect();
    Some(Decoded {
        image: Arc::new(RenderImage::new(frames)),
        bytes,
    })
}

fn animate<'a>(decoder: impl AnimationDecoder<'a>, frames: &mut Frames) -> Option<()> {
    for frame in decoder.into_frames() {
        let frame = frame.ok()?;
        let (numerator, denominator) = frame.delay().numer_denom_ms();
        let delay_ms = numerator.checked_div(denominator).unwrap_or(0);
        frames.push(frame.into_buffer(), delay_ms);
    }
    Some(())
}

fn scale(image: RgbaImage, width: u32) -> RgbaImage {
    if image.width() <= width {
        return image;
    }
    let height =
        ((image.height() as f32 * width as f32 / image.width() as f32).round() as u32).max(1);
    imageops::resize(&image, width, height, FilterType::Triangle)
}

fn halve(frames: &mut Vec<(RgbaImage, u32)>) {
    let mut kept: Vec<(RgbaImage, u32)> = Vec::with_capacity(frames.len().div_ceil(2));
    for (index, (image, delay_ms)) in frames.drain(..).enumerate() {
        if index % 2 == 0 {
            kept.push((image, delay_ms));
        } else if let Some((_, last)) = kept.last_mut() {
            *last += delay_ms;
        }
    }
    *frames = kept;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halving_frames_keeps_the_total_duration() {
        let mut frames: Vec<(RgbaImage, u32)> = (0..5)
            .map(|index| (RgbaImage::new(1, 1), 10 * (index + 1)))
            .collect();
        halve(&mut frames);
        let delays: Vec<u32> = frames.iter().map(|(_, delay)| *delay).collect();
        assert_eq!(delays, [30, 70, 50]);
    }

    #[test]
    fn large_frames_shrink_to_the_tile_width_and_keep_their_ratio() {
        let scaled = scale(RgbaImage::new(400, 200), 100);
        assert_eq!(scaled.dimensions(), (100, 50));
        assert_eq!(scale(RgbaImage::new(80, 40), 100).dimensions(), (80, 40));
    }

    #[test]
    fn long_animations_drop_frames_to_stay_in_budget() {
        let side = 512;
        let mut frames = Frames {
            frames: Vec::new(),
            bytes: 0,
            step: 1,
            seen: 0,
            width: side,
        };
        for _ in 0..40 {
            frames.push(RgbaImage::new(side, side), 50);
        }
        assert!(frames.bytes <= FRAME_BUDGET_BYTES);
        let total: u32 = frames.frames.iter().map(|(_, delay)| *delay).sum();
        assert_eq!(total, 40 * 50);
    }
}
