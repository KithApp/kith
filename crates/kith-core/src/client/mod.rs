mod accounts;
mod calls;
mod command;
#[cfg(feature = "mobile")]
mod phone;
mod rooms;

use std::{path::PathBuf, sync::Arc, time::Duration};

use tokio::{
    runtime::{Builder, Runtime},
    sync::{
        mpsc::{self, UnboundedReceiver, UnboundedSender},
        oneshot,
    },
};

use crate::{Error, Event, GifCommand, MediaRef, engine, new_version, storage::Storage};

pub(crate) use command::Command;

const WORKER_THREADS: usize = 2;
const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(3);

pub struct Client {
    runtime: Runtime,
    commands: UnboundedSender<Command>,
}

impl Client {
    pub fn start() -> Result<(Self, UnboundedReceiver<Event>), Error> {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let storage = Storage::new()?;
        let runtime = Builder::new_multi_thread()
            .worker_threads(WORKER_THREADS)
            .thread_name("matrix")
            .enable_all()
            .build()
            .map_err(Error::Runtime)?;
        let (commands, command_receiver) = mpsc::unbounded_channel();
        let (events, event_receiver) = mpsc::unbounded_channel();
        runtime.spawn(engine::run(storage, command_receiver, events));
        Ok((Self { runtime, commands }, event_receiver))
    }

    pub fn newer_version(&self) -> impl Future<Output = Option<Arc<str>>> + Send + use<> {
        let (found, answer) = oneshot::channel();
        self.runtime.spawn(async move {
            let _ = found.send(new_version::find().await);
        });
        async move { answer.await.ok().flatten() }
    }

    pub fn set_klipy_key(&self, key: Option<String>) {
        self.command(Command::SetKlipyKey(key));
    }

    pub fn set_privacy(&self, read_receipts: bool, typing: bool) {
        self.command(Command::SetPrivacy {
            read_receipts,
            typing,
        });
    }

    pub fn set_ignored(&self, user_id: Arc<str>, ignored: bool) {
        self.command(Command::SetIgnored { user_id, ignored });
    }

    pub fn load_media(&self, media: MediaRef, thumbnail: bool) {
        self.command(Command::LoadMedia { media, thumbnail });
    }

    pub fn load_avatar(&self, media: MediaRef, size: u32) {
        self.command(Command::LoadAvatar { media, size });
    }

    pub fn media(&self, command: crate::MediaCommand) {
        self.command(Command::Media(command));
    }

    pub fn load_inbox(&self, request: crate::InboxRequest) {
        self.command(Command::Inbox(request));
    }

    pub fn policy(&self, command: crate::PolicyCommand) {
        self.command(Command::Policy(command));
    }

    pub fn preview_link(&self, url: Arc<str>) {
        self.command(Command::PreviewLink(url));
    }

    pub fn save_media(&self, media: MediaRef, path: PathBuf) {
        self.media(crate::MediaCommand::Save { media, path });
    }

    pub fn emoji(&self, command: crate::EmojiCommand) {
        self.command(Command::Emoji(command));
    }

    pub fn gifs(&self, command: GifCommand) {
        self.command(Command::Gifs(command));
    }

    pub fn profile(&self, command: crate::ProfileCommand) {
        self.command(Command::Profile(command));
    }

    pub fn set_nickname(&self, user_id: Arc<str>, nickname: Option<String>) {
        self.command(Command::SetNickname { user_id, nickname });
    }

    pub fn load_people(&self) {
        self.command(Command::LoadPeople);
    }

    pub fn notifications(&self, command: crate::NotificationCommand) {
        self.command(Command::Notifications(command));
    }

    pub fn search(&self, request: crate::SearchRequest) {
        self.command(Command::Search(Some(request)));
    }

    pub fn search_more(&self) {
        self.command(Command::SearchMore);
    }

    pub fn explore(&self, command: crate::ExploreCommand) {
        self.command(Command::Explore(command));
    }

    pub fn stop_search(&self) {
        self.command(Command::Search(None));
    }

    pub fn shutdown(&self) {
        let (done, finished) = oneshot::channel();
        self.command(Command::Shutdown(done));
        let _ = self
            .runtime
            .block_on(async { tokio::time::timeout(SHUTDOWN_TIMEOUT, finished).await });
    }

    fn command(&self, command: Command) {
        let _ = self.commands.send(command);
    }
}
