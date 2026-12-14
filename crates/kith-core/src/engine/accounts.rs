use std::sync::Arc;

use matrix_sdk::Client;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::{
    AccountInfo, Error, Event,
    client::Command,
    login::Login,
    session::Session,
    storage::{AccountStorage, SavedSession, Storage},
};

use super::Engine;

pub(super) async fn unlock(
    storage: &Storage,
    commands: &mut UnboundedReceiver<Command>,
    events: &UnboundedSender<Event>,
) -> bool {
    let mut wrong_password = false;
    while storage.is_locked() {
        let _ = events.send(Event::StorageLocked { wrong_password });
        let result = loop {
            match commands.recv().await {
                Some(Command::UnlockStorage(password)) => break storage.unlock(password).await,
                Some(Command::ForgetLockedStorage) => {
                    break storage.forget_locked().await.map(|()| true);
                }
                Some(Command::Shutdown(done)) => {
                    let _ = done.send(());
                    return false;
                }
                None => return false,
                Some(_) => {}
            }
        };
        match result {
            Ok(unlocked) => wrong_password = !unlocked,
            Err(error) => {
                let _ = events.send(Event::Failed(error));
            }
        }
    }
    true
}

impl Engine {
    pub(super) async fn close_session(&mut self) {
        if let Some(previous) = self.session.take() {
            previous.shutdown().await;
        }
    }

    pub(super) async fn start(
        &self,
        account: &AccountStorage,
        client: Client,
    ) -> Result<Session, Error> {
        Session::start(
            account,
            client,
            self.auth.clone(),
            &self.events,
            self.signals.clone(),
        )
        .await
    }

    pub(super) async fn restore(&mut self) {
        let Some(id) = self.accounts.active.clone() else {
            return self.send(Event::LoginRequired);
        };
        let account = self.storage.account(&id);
        let restored = match account.load().await {
            Ok(Some(saved)) => self.resume(&account, saved).await.map(Some),
            Ok(None) => Ok(None),
            Err(error) => Err(error),
        };
        match restored {
            Ok(Some(session)) => self.session = Some(session),
            Ok(None) => self.send(Event::LoginRequired),
            Err(error) => {
                self.send(Event::Failed(error));
                self.send(Event::LoginRequired);
            }
        }
    }

    async fn resume(
        &self,
        account: &AccountStorage,
        saved: SavedSession,
    ) -> Result<Session, Error> {
        let login = Login {
            storage: account.clone(),
            auth: self.auth.clone(),
            qr: self.qr.clone(),
            events: self.events.clone(),
        };
        let client = login.restore(saved).await?;
        self.start(account, client).await
    }

    pub(super) async fn log_out(&mut self, everywhere: bool) {
        let Some(ended) = self.session.take() else {
            return;
        };
        if let Some(id) = self.accounts.active.clone() {
            if let Err(error) = ended.logout(&self.storage.account(&id), everywhere).await {
                self.send(Event::Failed(error));
            }
            self.accounts.remove(&id);
            self.save_accounts();
        }
        self.send(Event::LoggedOut);
        self.restore().await;
    }

    pub(super) fn save_accounts(&self) {
        if let Err(error) = self.storage.save_accounts(&self.accounts) {
            self.send(Event::Failed(error));
        }
        self.send_accounts();
    }

    pub(super) fn send_accounts(&self) {
        self.send(Event::Accounts {
            accounts: self
                .accounts
                .accounts
                .iter()
                .map(|account| AccountInfo {
                    id: account.id.as_str().into(),
                    user_id: account.user_id.as_str().into(),
                    homeserver: account.homeserver.as_str().into(),
                })
                .collect(),
            active: self.accounts.active.as_deref().map(Arc::from),
        });
    }
}
