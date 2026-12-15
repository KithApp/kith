mod row;
mod store;

use std::{path::PathBuf, rc::Rc, sync::Arc};

use gpui::{App, Context};
use kith_core::{Client, Transfer, TransferCommand, TransferStage};

use crate::{files, people};

pub use row::{Person, render};
pub use store::Transfers;

pub fn offer(transfer: &Transfer, cx: &App) -> Option<String> {
    (transfer.incoming && transfer.stage == TransferStage::Offered).then(|| {
        if is_own(&transfer.user_id, cx) {
            return format!("{} from your other device", transfer.name);
        }
        let name = people::name(&transfer.user_id, people::local_part(&transfer.user_id), cx);
        format!("{name} wants to send you {}", transfer.name)
    })
}

pub fn send<T: 'static>(client: Rc<Client>, user_id: Arc<str>, cx: &mut Context<T>) {
    files::pick_one("Send", cx, move |_, path, _| {
        client.transfer(TransferCommand::Send { user_id, path });
    });
}

pub fn is_own(user_id: &str, cx: &App) -> bool {
    people::own_id(cx).is_some_and(|own_id| *own_id == *user_id)
}

fn downloads() -> PathBuf {
    dirs::download_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_default()
}
