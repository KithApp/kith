use std::sync::Arc;

use matrix_sdk::{
    Client,
    ruma::{
        OwnedUserId, UserId,
        api::client::admin::{
            get_user_info, is_user_locked, is_user_suspended, lock_user, suspend_user,
        },
    },
};
use tokio::sync::mpsc::UnboundedSender;

use crate::{Error, Event, working};

const LOAD_ACTION: &str = "load the account";
const LOCK_ACTION: &str = "change the lock";
const SUSPEND_ACTION: &str = "change the suspension";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdminConnection {
    pub device_id: Arc<str>,
    pub ip: Option<Arc<str>>,
    pub last_seen_ms: Option<u64>,
    pub user_agent: Option<Arc<str>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdminUser {
    pub user_id: Arc<str>,
    pub locked: Option<bool>,
    pub suspended: Option<bool>,
    pub connections: Vec<AdminConnection>,
}

#[derive(Debug)]
pub enum AdminCommand {
    Load(Arc<str>),
    SetLocked { user_id: Arc<str>, locked: bool },
    SetSuspended { user_id: Arc<str>, suspended: bool },
}

#[derive(Debug)]
pub enum AdminEvent {
    User(AdminUser),
    Failed(Error),
}

pub(crate) fn spawn(client: Client, command: AdminCommand, events: UnboundedSender<Event>) {
    let working = working::start(&command, &events);
    tokio::spawn(async move {
        let _working = working;
        let event = match run(&client, command).await {
            Ok(user) => AdminEvent::User(user),
            Err(error) => AdminEvent::Failed(error),
        };
        let _ = events.send(Event::Admin(event));
    });
}

async fn run(client: &Client, command: AdminCommand) -> Result<AdminUser, Error> {
    match command {
        AdminCommand::Load(user_id) => load(client, parse(&user_id, LOAD_ACTION)?).await,
        AdminCommand::SetLocked { user_id, locked } => {
            let user = parse(&user_id, LOCK_ACTION)?;
            client
                .send(lock_user::v1::Request::new(user.clone(), locked))
                .await
                .map_err(|error| Error::matrix(LOCK_ACTION)(&error))?;
            load(client, user).await
        }
        AdminCommand::SetSuspended { user_id, suspended } => {
            let user = parse(&user_id, SUSPEND_ACTION)?;
            client
                .send(suspend_user::v1::Request::new(user.clone(), suspended))
                .await
                .map_err(|error| Error::matrix(SUSPEND_ACTION)(&error))?;
            load(client, user).await
        }
    }
}

fn parse(user_id: &str, action: &'static str) -> Result<OwnedUserId, Error> {
    UserId::parse(user_id).map_err(|error| Error::matrix(action)(&error))
}

async fn load(client: &Client, user: OwnedUserId) -> Result<AdminUser, Error> {
    let info = client
        .send(get_user_info::v3::Request::new(user.clone()))
        .await
        .map_err(|error| Error::matrix(LOAD_ACTION)(&error))?;
    let locked = client
        .send(is_user_locked::v1::Request::new(user.clone()))
        .await;
    let suspended = client
        .send(is_user_suspended::v1::Request::new(user.clone()))
        .await;
    let mut connections: Vec<AdminConnection> = info
        .devices
        .into_iter()
        .flat_map(|(device_id, device)| {
            let device_id: Arc<str> = device_id.into();
            device
                .sessions
                .into_iter()
                .flat_map(|session| session.connections)
                .map(move |connection| AdminConnection {
                    device_id: device_id.clone(),
                    ip: connection.ip.map(Arc::from),
                    last_seen_ms: connection.last_seen.map(|seen| seen.get().into()),
                    user_agent: connection.user_agent.map(Arc::from),
                })
        })
        .collect();
    connections.sort_by_key(|connection| std::cmp::Reverse(connection.last_seen_ms));
    Ok(AdminUser {
        user_id: user.as_str().into(),
        locked: locked.ok().map(|response| response.locked),
        suspended: suspended.ok().map(|response| response.suspended),
        connections,
    })
}
