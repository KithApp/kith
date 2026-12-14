use gpui::{AnyElement, Context, Empty, prelude::*};

use crate::updates::{self, State};

use super::{
    Settings,
    controls::{button, group, row},
    pages::toggle,
    view::{SettingsView, VERSION},
};

impl SettingsView {
    pub(super) fn render_updates(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(state) = updates::state(cx) else {
            return group(
                "Updates",
                vec![toggle(
                    "version-notices",
                    "Tell me about new versions",
                    "Kith asks GitHub once a day, which sees your IP address.",
                    cx.global::<Settings>().version_notices,
                    |settings| &mut settings.version_notices,
                    cx,
                )],
            );
        };
        let can_restart = updates::can_restart(cx);
        let description = match &state {
            State::Idle => "Kith looks for updates once a day.".to_owned(),
            State::Checking => "Looking for updates.".to_owned(),
            State::Newest => "This is the newest version.".to_owned(),
            State::Ready(version) if can_restart => {
                format!("Kith {version} is ready. It installs the next time Kith starts.")
            }
            State::Ready(version) => {
                format!("Kith {version} is ready. Leave the call to install it now.")
            }
            State::Failed(reason) => format!("Couldn't check for updates. {reason}"),
        };
        let control = match state {
            State::Ready(_) if can_restart => button(
                "restart-to-update",
                "Restart to update",
                true,
                Box::new(|_, _, _, cx| updates::restart(cx)),
                cx,
            ),
            State::Checking | State::Ready(_) => Empty.into_any_element(),
            State::Idle | State::Newest | State::Failed(_) => button(
                "check-for-updates",
                "Check for updates",
                false,
                Box::new(|_, _, _, cx| updates::check(cx)),
                cx,
            ),
        };
        group("Updates", vec![row(VERSION, description, control)])
    }
}
