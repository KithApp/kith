use std::{
    panic::Location,
    path::{Path, PathBuf},
    time::Duration,
};

use livekit::webrtc::session_description::SdpType;
use matrix_sdk::Client;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use super::{
    ACTION, TransferStage,
    actor::Message,
    flow::{self, Problem},
    hides_address,
    link::Link,
    signal::{EVENT_TYPE, Signal, Step},
};
use crate::{
    device_messages::{self, Sender},
    reports::report,
};

const DESCRIBING: Duration = Duration::from_secs(30);
const PART_SUFFIX: &str = ".part";

pub(super) enum Role {
    Send,
    Receive,
}

pub(super) struct Run {
    pub client: Client,
    pub id: String,
    pub peer: Sender,
    pub path: PathBuf,
    pub size: u64,
    pub steps: UnboundedReceiver<Step>,
    pub inbox: UnboundedSender<Message>,
}

impl Run {
    pub async fn start(mut self, role: Role) {
        let result = match role {
            Role::Send => self.send().await,
            Role::Receive => self.receive().await,
        };
        let stage = match result {
            Ok(()) => TransferStage::Finished {
                path: self.path.clone(),
            },
            Err(problem) => {
                self.signal(Step::End).await;
                report(
                    "send a file directly",
                    format!("{problem:?}"),
                    sentence(problem),
                    Location::caller(),
                );
                TransferStage::Failed(sentence(problem).into())
            }
        };
        let _ = self.inbox.send(Message::Stage(self.id, stage));
    }

    async fn send(&mut self) -> Result<(), Problem> {
        let mut link = Link::new(&self.client, hides_address()).await?;
        let offer = link.call().await?;
        self.signal(Step::Call(offer)).await;
        let Step::Answer(answer) = self.step().await? else {
            return Err(Problem::NoConnection);
        };
        link.accept(&answer, SdpType::Answer).await?;
        let pipe = link.open().await?;
        flow::send(pipe, &self.path, self.size, self.progress()).await
    }

    async fn receive(&mut self) -> Result<(), Problem> {
        self.signal(Step::Accept).await;
        let Step::Call(offer) = self.step().await? else {
            return Err(Problem::NoConnection);
        };
        let mut link = Link::new(&self.client, hides_address()).await?;
        let answer = link.answer(&offer).await?;
        self.signal(Step::Answer(answer)).await;
        let pipe = link.open().await?;
        let part = part_path(&self.path);
        flow::receive(pipe, &part, &self.path, self.size, self.progress()).await
    }

    async fn step(&mut self) -> Result<Step, Problem> {
        tokio::time::timeout(DESCRIBING, self.steps.recv())
            .await
            .ok()
            .flatten()
            .ok_or(Problem::NoConnection)
    }

    fn progress(&self) -> impl Fn(u64) + Send + use<> {
        let (inbox, id) = (self.inbox.clone(), self.id.clone());
        move |done| {
            let _ = inbox.send(Message::Stage(id.clone(), TransferStage::Running { done }));
        }
    }

    async fn signal(&self, step: Step) {
        let signal = Signal {
            id: self.id.clone(),
            step,
        };
        let devices = vec![self.peer.device_id.clone()];
        let _ = device_messages::send(
            &self.client,
            EVENT_TYPE,
            &self.peer.user_id,
            devices,
            &signal,
            ACTION,
        )
        .await;
    }
}

pub(super) fn part_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(PART_SUFFIX);
    path.with_file_name(name)
}

fn sentence(problem: Problem) -> &'static str {
    match problem {
        Problem::NoConnection => {
            "Couldn't connect the two devices. Send the file in the chat instead."
        }
        Problem::NoRelay => {
            "Your homeserver has no relay, so your IP address can't be hidden. Change this in the privacy settings or send the file in the chat."
        }
        Problem::Lost => "The connection was lost. Send the file again.",
        Problem::Damaged => "The file arrived damaged and was deleted. Send it again.",
        Problem::CantRead => "Couldn't read the file.",
        Problem::CantWrite => "Couldn't save the file. Check your disk space.",
        Problem::Changed => "The file changed after it was offered. Send it again.",
    }
}
