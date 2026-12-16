mod account;
mod account_data;
mod admin;
mod attachment;
mod auth;
mod avatar;
mod awake;
mod browser;
mod calls;
mod client;
mod clock;
mod composer;
mod device_login;
mod device_messages;
mod downloads;
mod drafts;
mod emoji;
mod encryption;
mod engine;
mod error;
mod event;
mod explore;
mod folders;
mod forward;
mod gifs;
mod heic;
mod identity;
mod idle;
mod ignored;
mod inbox;
mod link_preview;
mod linkify;
mod links;
mod list_change;
mod login;
mod login_methods;
mod media;
mod members;
mod membership;
mod mentions;
mod message_command;
mod message_state;
mod networks;
mod new_version;
mod nicknames;
mod notice;
mod notification_settings;
mod notifications;
mod one_line;
mod originals;
mod outbox;
mod people;
mod pins;
mod policy;
mod polls;
mod privacy;
mod profile;
mod protection;
#[cfg(feature = "mobile")]
mod push;
mod qr_login;
mod quiet;
mod read_marker;
mod reports;
mod revisions;
mod rich_text;
mod room;
mod room_state;
mod rooms;
mod search;
mod secrets;
mod security;
mod server;
mod session;
mod soundboard;
mod spaces;
mod steady;
mod storage;
mod svg;
mod sync;
mod thread_mentions;
mod threads;
mod timeline;
mod timeline_item;
mod transfers;
mod unread;
mod vault;
mod word_changes;
mod working;

pub use account::{
    AccountCommand, AccountDetails, AccountEvent, AccountPage, Contact, ContactKind, ServerContact,
    ServerSupport,
};
pub use admin::{AdminCommand, AdminConnection, AdminEvent, AdminUser};
pub use attachment::decode_blurhash;
pub use auth::{AuthAnswer, AuthPrompt, AuthStage, Policy};
#[cfg(any(target_os = "android", target_os = "ios"))]
pub use calls::phone;
pub use calls::{
    AudioApp, BITRATE_720P, BITRATE_1080P, BITRATE_1440P, BITRATE_SOURCE, CallConnection,
    CallElsewhere, CallMember, CallParticipant, CallState, CameraResolution, DEFAULT_VOLUME,
    DeviceChoice, IncomingCall, MAX_VOLUME, MediaDevice, MediaDevices, MediaEncryption,
    PersonVolume, ScreenShare, ShareAudio, ShareFrameRate, ShareOptions, ShareResolution,
    ShareSettings, ShareSource, VideoFeed, VideoFrame,
};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub use calls::{Chime, set_rings};
pub use client::Client;
pub use composer::{
    CommandAction, Composed, SUGGESTION_LIMIT, SlashCommand, Suggestion, command_query,
    finished_shortcode, matching_commands, mention_query, parse_command, shortcode_query,
    suggest_people, suggest_rooms,
};
pub use downloads::{MediaCommand, MediaEvent};
pub use drafts::{Draft, DraftTarget};
pub use emoji::{
    EditReport, Emoji, EmojiCategory, EmojiCommand, EmojiEvent, EmojiPack, EmojiSettings,
    ExistingImage, MAX_IMAGE_BYTES, MAX_QUICK_REACTIONS, ManagedPack, PackEdit, PackEntry,
    PackLibrary, PackRef, PackRoom, PackUsage, RoomPacks, SKIN_TONES, ShortcodeProblem, Sticker,
    StickerPack, expand_shortcodes, is_image_file, is_jumbo, search as search_emoji,
    shortcode_from_file_name, shortcode_problem, tone_sample, unicode_shortcode, unique_shortcode,
};
pub use encryption::RecoveryStatus;
pub use error::Error;
pub use event::{
    AccountInfo, Audio, Block, BlockKind, Channel, ChannelKind, Event, File, Fold, Image, Member,
    MemberListing, Message, MessageBody, MessageId, ParentSpace, Reaction, Reply, RichText,
    RoomSummary, SendState, SpaceSummary, Span, SpanStyle, TimelineItem, Token, TokenKind, Video,
};
pub use explore::{DirectoryPage, DirectoryQuery, ExploreCommand, ExploreEvent, PublicRoom};
pub use folders::data_directory;
#[cfg(feature = "mobile")]
pub use folders::set as set_folders;
pub use forward::Forwarded;
pub use gifs::{
    Collection, Embed, EncryptedGif, Favorite, Gif, GifCommand, GifError, GifEvent, GifLibrary,
    ImportFailure, ImportReport, KlipyCategory, KlipyPage, MAX_TILE_SIZE, MIN_TILE_SIZE,
    first_link,
};
pub use heic::{decode_heic, is_heic};
pub use identity::{IdentityCommand, IdentityEvent, IdentityServer};
pub use inbox::{InboxEntry, InboxPage, InboxRequest};
pub use link_preview::LinkPreview;
pub use links::{LinkTarget, parse_link};
pub use list_change::ListChange;
pub use login_methods::{LoginMethods, LoginProvider};
pub use media::{MediaDetails, MediaRef, UploadSource, VideoThumbnail};
pub use membership::MembershipChange;
pub use mentions::Mention;
pub use message_command::{MessageCommand, MessageEvent};
pub use message_state::{Deletion, MessageWarning, Place as MapPlace, UndecryptableReason};
pub use networks::{Network, NetworkField};
pub use new_version::{NewVersion, UpdateChannel};
pub use nicknames::NicknameMap;
pub use notice::{Notice, RoleChange, StateChange, Verb};
pub use notification_settings::{NotificationCommand, NotificationMode, NotificationRules};
pub use one_line::one_line;
pub use people::Person;
pub use policy::{Policies, PolicyCommand, PolicyKind, PolicyList, PolicyRule};
pub use polls::{MAX_POLL_ANSWERS, MIN_POLL_ANSWERS, Poll, PollAnswer, PollCommand};
pub use profile::{
    AvatarChange, OwnProfile, Presence, PresenceInfo, ProfileCommand, ProfileEvent, ProfileSupport,
    UserCard,
};
pub use qr_login::{QrLoginCommand, QrLoginEvent};
pub use reports::{
    Crash, Handled, report_crash, report_error, set_crash_reports, set_system_details,
    watch_for_crashes,
};
pub use revisions::Revision;
pub use rich_text::without_small_marks;
pub use room::{
    Addresses, JoinMode, PeekPage, Places, ReportTarget, RoomCommand, RoomEvent, RoomPlace,
    RoomPreview, RoomRelation, RoomVersion, ServerAccess,
};
pub use search::{SearchHit, SearchHitKind, SearchPage, SearchRequest};
#[cfg(feature = "mobile")]
pub use secrets::{SecretStore, set_store as set_secret_store};
pub use security::{
    Device, QrImage, SasEmoji, ScanFrame, SecurityCommand, SecurityEvent, Verification,
    VerificationId, VerificationStage, decode_qr_code,
};
pub use server::{
    Access, CustomRole, EventLevels, History, LeftOut, LeftOutReason, LevelSlot, Membership,
    Moderation, Permission, Place, Role, Roles, RoomSettings, ServerCommand, ServerEvent,
    ServerMember, SettingsUpdate, SpaceChange, SpacePermission, SpaceReport,
};
pub use soundboard::{
    MAX_SOUND_SECONDS, Sound, SoundCommand, SoundDraft, SoundEvent, SoundPack, SoundPlace,
    Soundboard,
};
pub use storage::StorageProtection;
pub use sync::Connection;
pub use threads::{ThreadCommand, ThreadEntry, ThreadEvent, ThreadPreview, ThreadSummary};
pub use timeline::Reading;
pub use transfers::{Transfer, TransferCommand, TransferStage};
pub use working::Work;

pub const COMMIT: &str = env!("KITH_COMMIT");
