use super::*;

choice! {
    in IdentityCommand {
        Load,
        Enter(value: String),
        Accept,
        Disconnect,
        InviteEmail { room_id: String, email: String },
        Publish(value: Contact),
        PublishPhone { contact: Contact, country: String },
        Unpublish(value: Contact),
    }
}

choice! {
    out IdentityEvent {
        Server(value: IdentityServer),
        EmailInvited { room_id: String, email: String },
        Published(value: Contact),
        Unpublished(value: Contact),
        Failed(value: Problem),
    }
}

record! {
    out IdentityServer {
        address: Option<String>,
        policies: Vec<Policy>,
        accepted: bool,
    }
}
