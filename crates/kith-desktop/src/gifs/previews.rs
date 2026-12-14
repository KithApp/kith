use std::sync::Arc;

use gpui::RenderImage;
use rustc_hash::FxHashMap;

use super::decode::Decoded;

const BUDGET_BYTES: usize = 32 * 1024 * 1024;
const CLOSED_BUDGET_BYTES: usize = 8 * 1024 * 1024;
const STALE_FRAMES: u64 = 2;

pub enum Preview {
    Loading,
    Ready(Arc<RenderImage>),
    Failed,
}

struct Entry {
    preview: Preview,
    bytes: usize,
    used: u64,
}

#[derive(Default)]
pub struct Previews {
    entries: FxHashMap<Arc<str>, Entry>,
    frame: u64,
    bytes: usize,
}

impl Previews {
    pub fn begin_frame(&mut self) {
        self.frame += 1;
    }

    pub fn get(&mut self, src: &str) -> Option<&Preview> {
        let entry = self.entries.get_mut(src)?;
        entry.used = self.frame;
        Some(&entry.preview)
    }

    pub fn request(&mut self, src: &Arc<str>) -> bool {
        if let Some(entry) = self.entries.get_mut(src) {
            entry.used = self.frame;
            return false;
        }
        self.entries.insert(
            src.clone(),
            Entry {
                preview: Preview::Loading,
                bytes: 0,
                used: self.frame,
            },
        );
        true
    }

    pub fn is_wanted(&self, src: &str) -> bool {
        self.entries.get(src).is_some_and(|entry| {
            matches!(entry.preview, Preview::Loading) && entry.used + STALE_FRAMES >= self.frame
        })
    }

    pub fn forget(&mut self, src: &str) {
        if self
            .entries
            .get(src)
            .is_some_and(|entry| matches!(entry.preview, Preview::Loading))
        {
            self.entries.remove(src);
        }
    }

    pub fn insert(&mut self, src: &str, decoded: Option<Decoded>) -> Vec<Arc<RenderImage>> {
        let Some(entry) = self
            .entries
            .get_mut(src)
            .filter(|entry| matches!(entry.preview, Preview::Loading))
        else {
            return decoded.map(|decoded| decoded.image).into_iter().collect();
        };
        self.bytes -= entry.bytes;
        match decoded {
            Some(decoded) => {
                entry.bytes = decoded.bytes;
                entry.preview = Preview::Ready(decoded.image);
            }
            None => {
                entry.bytes = 0;
                entry.preview = Preview::Failed;
            }
        }
        self.bytes += entry.bytes;
        self.evict(BUDGET_BYTES)
    }

    pub fn shrink(&mut self) -> Vec<Arc<RenderImage>> {
        self.entries
            .retain(|_, entry| matches!(entry.preview, Preview::Ready(_)));
        self.begin_frame();
        self.evict(CLOSED_BUDGET_BYTES)
    }

    fn evict(&mut self, budget: usize) -> Vec<Arc<RenderImage>> {
        if self.bytes <= budget {
            return Vec::new();
        }
        let mut candidates: Vec<(u64, Arc<str>)> = self
            .entries
            .iter()
            .filter(|(_, entry)| entry.used < self.frame && entry.bytes > 0)
            .map(|(src, entry)| (entry.used, src.clone()))
            .collect();
        candidates.sort_unstable_by_key(|(used, _)| *used);
        let mut released = Vec::new();
        for (_, src) in candidates {
            if self.bytes <= budget {
                break;
            }
            if let Some(entry) = self.entries.remove(&src) {
                self.bytes -= entry.bytes;
                if let Preview::Ready(image) = entry.preview {
                    released.push(image);
                }
            }
        }
        released
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Frame, RgbaImage};

    fn decoded(bytes: usize) -> Decoded {
        Decoded {
            image: Arc::new(RenderImage::new(vec![Frame::new(RgbaImage::new(1, 1))])),
            bytes,
        }
    }

    #[test]
    fn least_recently_used_previews_are_released_past_the_budget() {
        let mut previews = Previews::default();
        let half = BUDGET_BYTES / 2 + 1;
        for src in ["a", "b", "c"] {
            previews.begin_frame();
            let src: Arc<str> = src.into();
            assert!(previews.request(&src));
            assert!(previews.is_wanted(&src));
            let released = previews.insert(&src, Some(decoded(half)));
            assert_eq!(released.len(), usize::from(&*src != "a"));
        }
        assert!(previews.get("a").is_none());
        assert!(previews.get("b").is_none());
        assert!(matches!(previews.get("c"), Some(Preview::Ready(_))));
        previews.begin_frame();
        previews.begin_frame();
        previews.begin_frame();
        let stale: Arc<str> = "d".into();
        previews.request(&stale);
        previews.frame += STALE_FRAMES + 1;
        assert!(!previews.is_wanted(&stale));
        assert_eq!(previews.shrink().len(), 1);
        let small: Arc<str> = "e".into();
        previews.request(&small);
        previews.insert(&small, Some(decoded(CLOSED_BUDGET_BYTES)));
        assert!(previews.shrink().is_empty());
        assert!(previews.get("e").is_some());
    }
}
