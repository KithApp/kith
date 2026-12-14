use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::run::random_id;

const VERSION: &str = "1";
const METADATA: &str = "sdp_stream_metadata";
pub(super) const USER_MEDIA: &str = "m.usermedia";
pub(super) const SCREEN_SHARE: &str = "m.screenshare";
pub(super) const SCREEN_STREAM_ID: &str = "kith-screen";
pub(super) const STREAM_ID: &str = "kith";
pub(super) const EVENT_PREFIX: &str = "m.call.";
pub(super) const INVITE_LIFETIME_MS: u64 = 60_000;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub(super) struct Description {
    #[serde(rename = "type")]
    pub kind: String,
    pub sdp: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Candidate {
    pub candidate: String,
    #[serde(default)]
    pub sdp_mid: String,
    #[serde(default, rename = "sdpMLineIndex")]
    pub sdp_m_line_index: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Body {
    Invite {
        offer: Description,
        lifetime_ms: u64,
        invitee: Option<String>,
    },
    Candidates(Vec<Candidate>),
    Answer(Description),
    SelectAnswer(String),
    Negotiate(Description),
    Streams,
    Reject,
    Hangup,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Signal {
    pub sender: String,
    pub call_id: String,
    pub party_id: Option<String>,
    pub sent_ms: u64,
    pub(super) body: Body,
    pub(super) streams: Option<Streams>,
}

pub(super) type Streams = BTreeMap<String, StreamInfo>;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub(super) struct StreamInfo {
    pub purpose: String,
    #[serde(default)]
    pub audio_muted: bool,
    #[serde(default)]
    pub video_muted: bool,
}

#[derive(Deserialize)]
struct Event {
    #[serde(rename = "type")]
    event_type: String,
    sender: String,
    #[serde(default)]
    origin_server_ts: u64,
    content: Content,
}

#[derive(Deserialize)]
struct Content {
    call_id: String,
    party_id: Option<String>,
    offer: Option<Description>,
    answer: Option<Description>,
    description: Option<Description>,
    lifetime: Option<u64>,
    invitee: Option<String>,
    candidates: Option<Vec<Candidate>>,
    selected_party_id: Option<String>,
    #[serde(alias = "org.matrix.msc3077.sdp_stream_metadata")]
    sdp_stream_metadata: Option<Streams>,
}

impl Signal {
    pub fn parse(event: &str) -> Option<Self> {
        let event: Event = serde_json::from_str(event).ok()?;
        let content = event.content;
        let body = match event.event_type.strip_prefix(EVENT_PREFIX)? {
            "invite" => Body::Invite {
                offer: content.offer?,
                lifetime_ms: content.lifetime.unwrap_or(INVITE_LIFETIME_MS),
                invitee: content.invitee,
            },
            "candidates" => Body::Candidates(content.candidates?),
            "answer" => Body::Answer(content.answer?),
            "select_answer" => Body::SelectAnswer(content.selected_party_id?),
            "negotiate" => Body::Negotiate(content.description?),
            "sdp_stream_metadata_changed" => Body::Streams,
            "reject" => Body::Reject,
            "hangup" => Body::Hangup,
            _ => return None,
        };
        Some(Self {
            sender: event.sender,
            call_id: content.call_id,
            party_id: content.party_id,
            sent_ms: event.origin_server_ts,
            body,
            streams: content.sdp_stream_metadata,
        })
    }

    pub fn is_live(&self, now_ms: u64) -> bool {
        match self.body {
            Body::Invite { lifetime_ms, .. } => self.sent_ms.saturating_add(lifetime_ms) > now_ms,
            _ => true,
        }
    }

    pub fn has_video(&self) -> bool {
        matches!(&self.body, Body::Invite { offer, .. } if offer.sdp.contains("\nm=video"))
    }
}

#[derive(Clone, Debug)]
pub(super) struct Party {
    pub call_id: String,
    pub party_id: String,
}

impl Party {
    pub fn new(call_id: String) -> Self {
        Self {
            call_id,
            party_id: random_id(),
        }
    }

    pub fn invite(
        &self,
        offer: &Description,
        invitee: Option<&str>,
        streams: &Streams,
    ) -> (&'static str, Value) {
        let mut content = json!({
            "offer": offer,
            "lifetime": INVITE_LIFETIME_MS,
            METADATA: streams,
        });
        if let Some(invitee) = invitee {
            content["invitee"] = invitee.into();
        }
        self.event("m.call.invite", content)
    }

    pub fn answer(&self, answer: &Description, streams: &Streams) -> (&'static str, Value) {
        self.event(
            "m.call.answer",
            json!({ "answer": answer, METADATA: streams }),
        )
    }

    pub fn candidates(&self, candidates: &[Candidate]) -> (&'static str, Value) {
        self.event("m.call.candidates", json!({ "candidates": candidates }))
    }

    pub fn select_answer(&self, party_id: &str) -> (&'static str, Value) {
        self.event(
            "m.call.select_answer",
            json!({ "selected_party_id": party_id }),
        )
    }

    pub fn negotiate(&self, description: &Description, streams: &Streams) -> (&'static str, Value) {
        self.event(
            "m.call.negotiate",
            json!({
                "description": description,
                "lifetime": INVITE_LIFETIME_MS,
                METADATA: streams,
            }),
        )
    }

    pub fn changed(&self, streams: &Streams) -> (&'static str, Value) {
        self.event(
            "m.call.sdp_stream_metadata_changed",
            json!({ METADATA: streams }),
        )
    }

    pub fn reject(&self) -> (&'static str, Value) {
        self.event("m.call.reject", json!({}))
    }

    pub fn hangup(&self, reason: &str) -> (&'static str, Value) {
        self.event("m.call.hangup", json!({ "reason": reason }))
    }

    fn event(&self, event_type: &'static str, content: Value) -> (&'static str, Value) {
        let mut fields = match content {
            Value::Object(fields) => fields,
            _ => Map::new(),
        };
        fields.insert("call_id".into(), self.call_id.as_str().into());
        fields.insert("party_id".into(), self.party_id.as_str().into());
        fields.insert("version".into(), VERSION.into());
        (event_type, Value::Object(fields))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn party() -> Party {
        Party {
            call_id: "call".into(),
            party_id: "party".into(),
        }
    }

    fn received((event_type, content): (&str, Value)) -> Signal {
        let event = json!({
            "type": event_type,
            "sender": "@bob:localhost",
            "origin_server_ts": 1000,
            "content": content,
        });
        Signal::parse(&event.to_string()).unwrap()
    }

    #[test]
    fn sent_events_parse_back() {
        let description = Description {
            kind: "offer".into(),
            sdp: "v=0\r\nm=audio 9\r\nm=video 9\r\n".into(),
        };
        let invite =
            received(party().invite(&description, Some("@eve:localhost"), &Streams::new()));
        assert_eq!(invite.party_id.as_deref(), Some("party"));
        assert!(invite.has_video());
        assert!(invite.is_live(1000 + INVITE_LIFETIME_MS - 1));
        assert!(!invite.is_live(1000 + INVITE_LIFETIME_MS));
        let candidate = Candidate {
            candidate: "candidate:1".into(),
            sdp_mid: "0".into(),
            sdp_m_line_index: 1,
        };
        let (_, content) = party().candidates(std::slice::from_ref(&candidate));
        assert_eq!(content["candidates"][0]["sdpMLineIndex"], 1);
        assert_eq!(content["version"], "1");
        assert_eq!(
            received(party().candidates(std::slice::from_ref(&candidate))).body,
            Body::Candidates(vec![candidate])
        );
        assert_eq!(received(party().reject()).body, Body::Reject);
        let streams = Streams::from([(
            STREAM_ID.to_owned(),
            StreamInfo {
                purpose: USER_MEDIA.into(),
                audio_muted: true,
                video_muted: false,
            },
        )]);
        let changed = received(party().changed(&streams));
        assert_eq!(changed.body, Body::Streams);
        assert_eq!(changed.streams, Some(streams));
        assert_eq!(
            received(party().select_answer("other")).body,
            Body::SelectAnswer("other".into())
        );
    }

    #[test]
    fn version_zero_calls_have_no_party() {
        let event = json!({
            "type": "m.call.hangup",
            "sender": "@bob:localhost",
            "content": { "call_id": "old", "version": 0 },
        });
        let signal = Signal::parse(&event.to_string()).unwrap();
        assert_eq!((signal.party_id, signal.body), (None, Body::Hangup));
        assert!(Signal::parse(&event.to_string().replace("hangup", "member")).is_none());
    }
}
