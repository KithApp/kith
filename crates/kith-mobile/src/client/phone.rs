use super::Client;

#[uniffi::export]
impl Client {
    pub fn set_awake(&self, awake: bool) {
        self.0.set_awake(awake);
    }

    pub fn reconnect(&self) {
        self.0.reconnect();
    }

    pub fn register_push(&self, token: String) {
        self.0.register_push(token);
    }

    pub async fn pushed(&self, room_id: String, event_id: String) -> bool {
        self.0.pushed(room_id, event_id).await
    }

    pub async fn newer_version(&self) -> Option<String> {
        self.0
            .newer_version()
            .await
            .map(|version| version.to_string())
    }

    pub fn browser_returned(&self, url: String) -> bool {
        self.0.browser_returned(&url)
    }
}
