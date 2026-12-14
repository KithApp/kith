use std::sync::Arc;

use matrix_sdk::{
    Client,
    media::{MediaFormat, MediaThumbnailSettings},
    ruma::{
        MxcUri, OwnedMxcUri, UInt, api::client::media::get_content_thumbnail::v3::Method,
        events::room::MediaSource,
    },
};
use tokio::sync::mpsc::UnboundedSender;

use crate::one_line::line;
use crate::{Event, MediaRef, heic, media, svg};

const OWN_NAME_KEY: &[u8] = b"dev.kith.own_name";
pub(crate) fn media_ref(uri: Option<&MxcUri>) -> Option<MediaRef> {
    uri.map(|uri| MediaRef::new(&MediaSource::Plain(uri.to_owned())))
}

pub(crate) fn load(client: Client, media: MediaRef, size: u32, events: UnboundedSender<Event>) {
    tokio::spawn(async move {
        let bytes = thumbnail(&client, &media, size).await;
        let _ = events.send(Event::AvatarLoaded {
            key: media.key,
            size,
            bytes,
        });
    });
}

pub(crate) async fn thumbnail(client: &Client, media: &MediaRef, size: u32) -> Option<Arc<[u8]>> {
    let settings =
        MediaThumbnailSettings::with_method(Method::Crop, UInt::from(size), UInt::from(size));
    picture(client, media, settings).await.map(Arc::from)
}

pub(crate) async fn picture(
    client: &Client,
    media: &MediaRef,
    settings: MediaThumbnailSettings,
) -> Option<Vec<u8>> {
    let size = u32::try_from(u64::from(settings.width)).ok()?;
    let thumbnail = media::fetch(client, media, MediaFormat::Thumbnail(settings)).await;
    let bytes = match thumbnail {
        Ok(bytes) => bytes,
        Err(_) => media::fetch(client, media, MediaFormat::File).await.ok()?,
    };
    if svg::is_svg(&bytes) {
        return svg::to_png(bytes, size).await;
    }
    if !heic::is_heic(&bytes) {
        return Some(bytes);
    }
    tokio::task::spawn_blocking(move || heic::to_png(&bytes, size))
        .await
        .ok()?
}

pub(crate) async fn send_profile(client: Client, events: UnboundedSender<Event>) {
    let account = client.account();
    let store = client.state_store();
    let send = |name: Option<String>, avatar: Option<OwnedMxcUri>| {
        let _ = events.send(Event::Profile {
            name: name.as_deref().and_then(line),
            avatar: media_ref(avatar.as_deref()),
        });
    };
    let known_name = store
        .get_custom_value(OWN_NAME_KEY)
        .await
        .ok()
        .flatten()
        .and_then(|bytes| String::from_utf8(bytes).ok());
    let known_avatar = account.get_cached_avatar_url().await.ok().flatten();
    if known_name.is_some() || known_avatar.is_some() {
        send(known_name.clone(), known_avatar.clone());
    }
    let name = match account.get_display_name().await {
        Ok(name) => {
            let known = name.clone().unwrap_or_default().into_bytes();
            let _ = store.set_custom_value(OWN_NAME_KEY, known).await;
            name
        }
        Err(_) => known_name,
    };
    let avatar = account.get_avatar_url().await.unwrap_or(known_avatar);
    send(name, avatar);
}
