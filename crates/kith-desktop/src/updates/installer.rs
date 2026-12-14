use velopack::{
    Error, UpdateCheck, UpdateManager, VelopackApp, VelopackAsset,
    sources::{GithubSource, HttpSource},
};

use crate::{APP_ID, autostart};

const REPOSITORY: &str = "https://github.com/alessiodam/kith";
const HTTP_STATUS: &str = "http status: ";
const NOT_FOUND: &str = "http status: 404";
const TEST_SOURCE: Option<&str> = option_env!("KITH_TEST_UPDATE_SOURCE");

pub struct Installer(UpdateManager);

pub fn run_hooks() -> bool {
    let mut restarted = false;
    VelopackApp::build()
        .set_auto_apply_on_startup(false)
        .set_app_user_model_id(APP_ID)
        .on_before_uninstall_fast_callback(|_| autostart::forget_this_copy())
        .on_restarted(|_| restarted = true)
        .run();
    restarted
}

impl Installer {
    pub fn find() -> Option<Self> {
        let manager = match TEST_SOURCE {
            Some(url) => UpdateManager::new(HttpSource::new(url), None, None),
            None => UpdateManager::new(GithubSource::new(REPOSITORY, None, false), None, None),
        }
        .ok()?;
        (!manager.get_is_portable()).then_some(Self(manager))
    }

    pub fn fetch(&self) -> Result<Option<String>, String> {
        match self.0.check_for_updates().map_err(describe)? {
            UpdateCheck::UpdateAvailable(update) => {
                self.0.download_updates(&update, None).map_err(describe)?;
                Ok(Some(update.TargetFullRelease.Version))
            }
            UpdateCheck::NoUpdateAvailable | UpdateCheck::RemoteIsEmpty => Ok(None),
        }
    }

    pub fn install(&self, arguments: &[&str]) -> Result<bool, String> {
        let Some(update): Option<VelopackAsset> = self.0.get_update_pending_restart() else {
            return Ok(false);
        };
        self.0
            .wait_exit_then_apply_updates(&update, true, true, arguments)
            .map(|()| true)
            .map_err(|error| error.to_string())
    }
}

fn describe(error: Error) -> String {
    let Error::Network(error) = error else {
        return format!("The update could not be saved: {error}.");
    };
    let error = error.to_string();
    if error.contains(NOT_FOUND) {
        "There is no release to download yet.".into()
    } else if error.contains(HTTP_STATUS) {
        "The download page answered with an error. Try again later.".into()
    } else {
        "Check your connection and try again.".into()
    }
}
