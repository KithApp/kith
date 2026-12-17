use super::*;

choice! {
    in AvatarChange {
        Keep,
        Set(value: String),
        Remove,
    }
}

record! {
    out OwnProfile {
        user_id: String,
        name: Option<String>,
        avatar: Option<MediaRef>,
        time_zone: Option<String>,
        pronouns: Option<String>,
        banner: Option<MediaRef>,
        presence: Presence,
        status: Option<String>,
    }
}

choice! {
    both Presence {
        Online,
        Idle,
        DoNotDisturb,
        Offline,
    }
}

record! {
    out PresenceInfo {
        presence: Presence,
        last_active_ms: Option<u64>,
        status: Option<String>,
    }
}

choice! {
    in ProfileCommand {
        LoadCard { user_id: String, room_id: Option<String>, server_id: Option<String> },
        WatchPresence(value: Vec<String>),
        PausePresence(value: bool),
        LoadOwn,
        SetName(value: String),
        SetAvatar(value: AvatarChange),
        SetTimeZone(value: Option<String>),
        SetPronouns(value: Option<String>),
        SetBanner(value: Option<String>),
        SetPresence { presence: Presence, status: Option<String> },
        SetServerProfile { space_id: String, name: Option<String>, avatar: AvatarChange },
    }
}

choice! {
    out ProfileEvent {
        Support(value: ProfileSupport),
        Card(value: UserCard),
        Presence(value: Vec<UserPresence>),
        Own(value: OwnProfile),
        OwnStatus { presence: Presence, status: Option<String> },
        Saved,
        Failed(value: Problem),
    }
}

record! {
    out ProfileSupport {
        display_name: bool,
        avatar: bool,
        time_zone: bool,
        pronouns: bool,
        banner: bool,
        presence: bool,
    }
}

record! {
    out UserCard {
        user_id: String,
        name: Option<String>,
        avatar: Option<MediaRef>,
        room_name: Option<String>,
        room_avatar: Option<MediaRef>,
        time_zone: Option<String>,
        pronouns: Option<String>,
        banner: Option<MediaRef>,
        power_level: Option<i64>,
        custom_role: Option<String>,
        member_since_ms: Option<u64>,
        mutual_servers: Vec<String>,
        mutual_direct: Vec<String>,
        mutual_rooms: Option<Vec<MutualRoom>>,
    }
}

record! {
    out MutualRoom {
        id: String,
        name: String,
        avatar: Option<MediaRef>,
    }
}
