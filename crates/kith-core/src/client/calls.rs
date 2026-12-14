use std::sync::Arc;

use crate::{ShareSettings, calls::CallCommand};

use super::{Client, command::Command};

impl Client {
    pub fn join_call(&self, room_id: Arc<str>) {
        self.command(Command::JoinCall(room_id));
    }

    pub fn answer_call(&self) {
        self.command(Command::AnswerCall);
    }

    pub fn decline_call(&self) {
        self.command(Command::DeclineCall);
    }

    pub fn leave_call(&self) {
        self.command(Command::Call(CallCommand::Leave));
    }

    pub fn set_muted(&self, muted: bool) {
        self.command(Command::Call(CallCommand::SetMuted(muted)));
    }

    pub fn set_deafened(&self, deafened: bool) {
        self.command(Command::Call(CallCommand::SetDeafened(deafened)));
    }

    pub fn set_camera(&self, on: bool) {
        self.command(Command::Call(CallCommand::SetCamera(on)));
    }

    pub fn set_screen_share(&self, settings: Option<ShareSettings>) {
        self.command(Command::Call(CallCommand::SetScreenShare(settings)));
    }

    pub fn load_call_devices(&self) {
        self.command(Command::LoadCallDevices);
    }

    pub fn set_call_devices(&self, choice: crate::DeviceChoice) {
        self.command(Command::SetCallDevices(choice));
    }

    pub fn set_person_volumes(&self, people: Vec<(Arc<str>, crate::PersonVolume)>) {
        self.command(Command::SetPersonVolumes(people));
    }

    pub fn load_share_options(&self) {
        self.command(Command::Call(CallCommand::LoadShareOptions));
    }

    pub fn watch_stream(&self, device: Arc<str>, watch: bool) {
        self.command(Command::Call(CallCommand::WatchStream { device, watch }));
    }

    pub fn show_video(&self, show: bool) {
        self.command(Command::Call(CallCommand::ShowVideo(show)));
    }
}
