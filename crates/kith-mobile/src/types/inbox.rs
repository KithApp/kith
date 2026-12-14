use super::*;

record! {
    out InboxEntry {
        room_id: String,
        room_name: String,
        event_id: String,
        thread_id: Option<String>,
        sender_id: String,
        sender_name: String,
        sender_avatar: Option<MediaRef>,
        text: String,
        timestamp_ms: u64,
        mention: bool,
        read: bool,
    }
}

record! {
    out InboxPage {
        entries: Vec<InboxEntry>,
        next: Option<String>,
    }
}

record! {
    in InboxRequest {
        id: u64,
        mentions_only: bool,
        from: Option<String>,
    }
}
