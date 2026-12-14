use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use matrix_sdk::{
    Client,
    attachment::{
        AttachmentInfo, BaseAudioInfo, BaseFileInfo, BaseImageInfo, BaseVideoInfo, Thumbnail,
    },
    media::{MediaFormat, MediaRequestParameters, MediaThumbnailSettings},
    ruma::{
        UInt,
        events::{
            Mentions,
            room::{MediaSource, message::TextMessageEventContent},
        },
    },
};
use matrix_sdk_ui::timeline::{AttachmentConfig, AttachmentSource, Timeline};

use crate::{Error, svg};

const THUMBNAIL_WIDTH: u32 = 800;
const THUMBNAIL_HEIGHT: u32 = 600;
const FULL_SIDE: u32 = 2048;
const OCTET_STREAM: &str = "application/octet-stream";
const EXTENSION_TYPES: [(&str, &str); 19] = [
    ("svg", "image/svg+xml"),
    ("png", "image/png"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("gif", "image/gif"),
    ("webp", "image/webp"),
    ("avif", "image/avif"),
    ("heic", "image/heic"),
    ("heif", "image/heif"),
    ("mp4", "video/mp4"),
    ("webm", "video/webm"),
    ("mkv", "video/x-matroska"),
    ("mov", "video/quicktime"),
    ("mp3", "audio/mpeg"),
    ("ogg", "audio/ogg"),
    ("opus", "audio/ogg"),
    ("wav", "audio/wav"),
    ("pdf", "application/pdf"),
    ("txt", "text/plain"),
];

#[derive(Clone, Debug)]
pub struct MediaRef {
    pub key: Arc<str>,
    pub(crate) source: MediaSource,
}

impl PartialEq for MediaRef {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl Eq for MediaRef {}

impl MediaRef {
    pub fn is_encrypted(&self) -> bool {
        matches!(self.source, MediaSource::Encrypted(_))
    }

    #[cfg(feature = "mobile")]
    pub fn encryption(&self) -> Option<String> {
        match &self.source {
            MediaSource::Plain(_) => None,
            MediaSource::Encrypted(file) => serde_json::to_string(file).ok(),
        }
    }

    #[cfg(feature = "mobile")]
    pub fn from_parts(key: &str, encryption: Option<&str>) -> Self {
        let source = encryption
            .and_then(|encryption| serde_json::from_str(encryption).ok())
            .map_or_else(|| MediaSource::Plain(key.into()), MediaSource::Encrypted);
        Self::new(&source)
    }

    pub(crate) fn new(source: &MediaSource) -> Self {
        let key = match source {
            MediaSource::Plain(uri) => uri.as_str(),
            MediaSource::Encrypted(file) => file.url.as_str(),
        };
        Self {
            key: key.into(),
            source: source.clone(),
        }
    }
}

pub(crate) async fn load(
    client: &Client,
    media: &MediaRef,
    thumbnail: bool,
) -> Result<Vec<u8>, Error> {
    if thumbnail {
        let format = MediaFormat::Thumbnail(MediaThumbnailSettings::new(
            UInt::from(THUMBNAIL_WIDTH),
            UInt::from(THUMBNAIL_HEIGHT),
        ));
        if let Ok(bytes) = fetch(client, media, format).await {
            return draw(bytes, THUMBNAIL_WIDTH).await;
        }
    }
    let bytes = fetch(client, media, MediaFormat::File).await?;
    draw(
        bytes,
        if thumbnail {
            THUMBNAIL_WIDTH
        } else {
            FULL_SIDE
        },
    )
    .await
}

async fn draw(bytes: Vec<u8>, size: u32) -> Result<Vec<u8>, Error> {
    if !svg::is_svg(&bytes) {
        return Ok(bytes);
    }
    svg::to_png(bytes, size).await.ok_or(Error::Refused {
        action: "show the picture",
        reason: "This drawing is broken or too large to show safely.",
    })
}

pub(crate) async fn fetch(
    client: &Client,
    media: &MediaRef,
    format: MediaFormat,
) -> Result<Vec<u8>, Error> {
    let request = MediaRequestParameters {
        source: media.source.clone(),
        format,
    };
    client
        .media()
        .get_media_content(&request, true)
        .await
        .map_err(|error| Error::matrix("download the file")(&error))
}

#[derive(Debug)]
pub enum UploadSource {
    Path(PathBuf),
    Data { bytes: Vec<u8>, name: String },
}

#[derive(Debug)]
pub enum MediaDetails {
    Video {
        width: u32,
        height: u32,
        duration_ms: u64,
        thumbnail: Option<VideoThumbnail>,
    },
    Voice {
        duration_ms: u64,
        waveform: Vec<f32>,
    },
}

#[derive(Debug)]
pub struct VideoThumbnail {
    pub jpeg: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

pub(crate) async fn upload(
    timeline: &Timeline,
    source: UploadSource,
    caption: Option<(TextMessageEventContent, Mentions)>,
    details: Option<MediaDetails>,
) -> Result<(), Error> {
    let (mime_type, attachment) = match source {
        UploadSource::Path(path) => (mime_type(&path), AttachmentSource::from(path)),
        UploadSource::Data { bytes, name } => (
            mime_type(Path::new(&name)),
            AttachmentSource::Data {
                bytes,
                filename: name,
            },
        ),
    };
    let (caption, mentions) = caption.unzip();
    let mut config = AttachmentConfig {
        mentions,
        caption,
        ..AttachmentConfig::default()
    };
    if mime_type.type_() == mime::IMAGE {
        let bytes = match &attachment {
            AttachmentSource::Data { bytes, .. } => Some(bytes.clone()),
            AttachmentSource::File(path) => tokio::fs::read(path).await.ok(),
        };
        if let Some(bytes) = bytes {
            let image_type = mime_type.clone();
            let details = tokio::task::spawn_blocking(move || {
                crate::attachment::image_details(&bytes, &image_type)
            })
            .await
            .unwrap_or_default();
            config.info = details.info;
            config.thumbnail = details.thumbnail;
        }
    }
    let size = match &attachment {
        AttachmentSource::Data { bytes, .. } => Some(bytes.len() as u64),
        AttachmentSource::File(path) => tokio::fs::metadata(path).await.ok().map(|meta| meta.len()),
    }
    .and_then(UInt::new);
    match details {
        Some(MediaDetails::Video {
            width,
            height,
            duration_ms,
            thumbnail,
        }) => {
            let blurhash = thumbnail
                .as_ref()
                .and_then(|thumbnail| image::load_from_memory(&thumbnail.jpeg).ok())
                .as_ref()
                .and_then(crate::attachment::blurhash);
            config.info = Some(AttachmentInfo::Video(BaseVideoInfo {
                duration: Some(Duration::from_millis(duration_ms)),
                width: Some(UInt::from(width)),
                height: Some(UInt::from(height)),
                size,
                blurhash,
            }));
            config.thumbnail = thumbnail.and_then(|thumbnail| {
                Some(Thumbnail {
                    size: UInt::new(thumbnail.jpeg.len() as u64)?,
                    width: UInt::from(thumbnail.width),
                    height: UInt::from(thumbnail.height),
                    content_type: mime::IMAGE_JPEG,
                    data: thumbnail.jpeg,
                })
            });
        }
        Some(MediaDetails::Voice {
            duration_ms,
            waveform,
        }) => {
            config.info = Some(AttachmentInfo::Voice(BaseAudioInfo {
                duration: Some(Duration::from_millis(duration_ms)),
                size,
                waveform: Some(waveform),
            }));
        }
        None if config.info.is_none() => config.info = Some(plain_info(&mime_type, size)),
        None => {}
    }
    timeline
        .send_attachment(attachment, mime_type, config)
        .use_send_queue()
        .await
        .map_err(|error| Error::matrix("upload the file")(&error))
}

fn plain_info(mime_type: &mime::Mime, size: Option<UInt>) -> AttachmentInfo {
    match mime_type.type_() {
        mime::IMAGE => AttachmentInfo::Image(BaseImageInfo {
            size,
            ..BaseImageInfo::default()
        }),
        mime::VIDEO => AttachmentInfo::Video(BaseVideoInfo {
            size,
            ..BaseVideoInfo::default()
        }),
        mime::AUDIO => AttachmentInfo::Audio(BaseAudioInfo {
            size,
            ..BaseAudioInfo::default()
        }),
        _ => AttachmentInfo::File(BaseFileInfo { size }),
    }
}

pub(crate) fn mime_type(path: &Path) -> mime::Mime {
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    EXTENSION_TYPES
        .iter()
        .find(|(known, _)| *known == extension)
        .map_or(OCTET_STREAM, |(_, mime_type)| mime_type)
        .parse()
        .expect("mime table holds valid types")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extensions_map_to_mime_types_case_insensitively() {
        assert_eq!(mime_type(Path::new("cat.GIF")).essence_str(), "image/gif");
        assert_eq!(
            mime_type(Path::new("notes.txt")).essence_str(),
            "text/plain"
        );
        assert_eq!(
            mime_type(Path::new("archive.zst")).essence_str(),
            OCTET_STREAM
        );
        assert_eq!(mime_type(Path::new("README")).essence_str(), OCTET_STREAM);
        assert_eq!(
            mime_type(Path::new("IMG_1.HEIC")).essence_str(),
            "image/heic"
        );
    }
}
