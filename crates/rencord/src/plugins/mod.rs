//! Built-in Rencord plugins. To add one: implement [`crate::Plugin`] in a new
//! module and register it in [`builtin`].

pub mod always_animate;
pub mod always_expand_roles;
mod always_trust;
mod anonymise_file_names;
pub mod better_folders;
pub mod better_sessions;
pub mod bigger_stream_preview;
pub mod blur_nsfw;
pub mod better_gif_alt_text;
mod better_nsfw_tag;
pub mod character_counter;
pub mod client_theme;
mod clear_urls;
pub mod copy_file_contents;
pub mod crash_handler;
pub mod custom_idle;
pub mod dont_round_my_timestamps;
pub mod copy_emoji_markdown;
pub mod copy_user_urls;
pub mod force_owner_crown;
mod game_activity_toggle;
pub mod ignore_activities;
pub mod image_link;
pub mod fix_images_quality;
mod hide_media;
pub mod image_filename;
mod member_count;
pub mod message_click_actions;
pub mod mention_avatars;
mod message_logger;
pub mod mutual_group_dms;
pub mod more_quick_reactions;
pub mod message_select;
mod no_blocked_messages;
pub mod no_pending_count;
mod no_reply_mention;
pub mod no_track;
pub mod no_typing_animation;
pub mod one_ping_per_dm;
pub mod permissions_viewer;
pub mod plain_folder_icon;
mod platform_indicators;
pub mod preview_message;
pub mod quick_mention;
pub mod quick_reply;
pub mod reply_timestamp;
pub mod reveal_all_spoilers;
pub mod replace_google_search;
mod reverse_image_search;
pub mod role_color_everywhere;
mod send_timestamps;
pub mod server_info;
pub mod server_list_indicators;
pub mod show_connections;
pub mod show_hidden_channels;
pub mod spotify_share_commands;
mod silent_message_toggle;
mod silent_typing;
pub mod streamer_mode_on_stream;
pub mod super_reaction_tweaks;
mod text_replace;
mod translate;
pub mod typing_tweaks;
pub mod ui_plugins;
pub mod user_voice_show;
pub mod unlocked_avatar_zoom;
mod unindent;
pub mod vc_narrator;
pub mod voice_chat_double_click;
pub mod volume_booster;
pub mod who_reacted;
pub mod sort_friend_requests;
pub mod override_forum_defaults;
pub mod color_sighted;
pub mod better_role_dot;
pub mod better_role_context;
pub mod relationship_notifier;
pub mod account_panel_server_profile;
pub mod implicit_relationships;
pub mod picture_in_picture;
pub mod shiki_codeblocks;
pub mod full_search_context;
pub mod message_link_embeds;
pub mod custom_commands;
pub mod voice_download;
pub mod oneko;
pub mod petpet;
pub mod expression_manager;
pub mod voice_messages;
pub mod direct_file_download;
pub mod valid_user;
pub mod gif_paste;
pub mod better_gif_picker;
pub mod favorite_emoji_first;
pub mod no_server_emojis;
pub mod irc_colors;
pub mod message_latency;
pub mod view_raw;
pub mod better_upload_button;
pub mod user_messages_pronouns;
pub mod auto_dnd_while_playing;
pub mod pause_invites_forever;
pub mod new_guild_settings;
pub mod spotify_crack;
pub mod experiments;
pub mod permission_free_will;
pub mod fake_profile_themes;
pub mod fake_nitro;
pub mod unsuppress_embeds;
pub mod valid_reply;
pub mod sticker_paste;
pub mod add_attachments;
pub mod show_timeout_duration;
pub mod jump_to_top;
pub mod open_in_app;
pub mod secret_ring_tone_enabler;
pub mod custom_rpc;
pub mod fix_spotify_embeds;
pub mod better_youtube_embeds;
pub mod friend_invites;
pub mod greet_sticker_picker;
pub mod show_hidden_things;
pub mod edit_users;
pub mod usrbg;
pub mod dearrow;
pub mod xs_overlay;
pub mod music_rich_presence;
pub mod review_db;
pub mod decor;

pub use always_animate::AlwaysAnimate;
pub mod view_icons;
pub use always_expand_roles::AlwaysExpandRoles;
pub use always_trust::AlwaysTrust;
pub use anonymise_file_names::AnonymiseFileNames;
pub use better_folders::BetterFolders;
pub use better_gif_alt_text::BetterGifAltText;
pub use better_nsfw_tag::BetterNsfwTag;
pub use better_sessions::BetterSessions;
pub use bigger_stream_preview::BiggerStreamPreview;
pub use character_counter::CharacterCounter;
pub use blur_nsfw::BlurNsfw;
pub use clear_urls::ClearUrls;
pub use copy_file_contents::CopyFileContents;
pub use client_theme::ClientTheme;
pub use crash_handler::CrashHandler;
pub use custom_idle::CustomIdle;
pub use dont_round_my_timestamps::DontRoundMyTimestamps;
pub use copy_emoji_markdown::CopyEmojiMarkdown;
pub use copy_user_urls::CopyUserUrls;
pub use force_owner_crown::ForceOwnerCrown;
pub use game_activity_toggle::GameActivityToggle;
pub use ignore_activities::IgnoreActivities;
pub use image_link::ImageLink;
pub use fix_images_quality::FixImagesQuality;
pub use hide_media::HideMedia;
pub use image_filename::ImageFilename;
pub use member_count::MemberCount;
pub use message_click_actions::MessageClickActions;
pub use mention_avatars::MentionAvatars;
pub use message_logger::MessageLogger;
pub use message_select::MessageSelect;
pub use mutual_group_dms::MutualGroupDms;
pub use more_quick_reactions::MoreQuickReactions;
pub use no_blocked_messages::NoBlockedMessages;
pub use no_pending_count::NoPendingCount;
pub use no_reply_mention::NoReplyMention;
pub use no_track::NoTrack;
pub use no_typing_animation::NoTypingAnimation;
pub use one_ping_per_dm::OnePingPerDm;
pub use permissions_viewer::PermissionsViewer;
pub use plain_folder_icon::PlainFolderIcon;
pub use platform_indicators::PlatformIndicators;
pub use preview_message::PreviewMessage;
pub use quick_mention::QuickMention;
pub use quick_reply::QuickReply;
pub use reply_timestamp::ReplyTimestamp;
pub use reveal_all_spoilers::RevealAllSpoilers;
pub use replace_google_search::ReplaceGoogleSearch;
pub use reverse_image_search::ReverseImageSearch;
pub use role_color_everywhere::RoleColorEverywhere;
pub use send_timestamps::SendTimestamps;
pub use server_info::ServerInfo;
pub use server_list_indicators::ServerListIndicators;
pub use show_connections::ShowConnections;
pub use show_hidden_channels::ShowHiddenChannels;
pub use silent_message_toggle::SilentMessageToggle;
pub use silent_typing::SilentTyping;
pub use spotify_share_commands::SpotifyShareCommands;
pub use streamer_mode_on_stream::StreamerModeOnStream;
pub use super_reaction_tweaks::SuperReactionTweaks;
pub use text_replace::TextReplace;
pub use translate::Translate;
pub use typing_tweaks::TypingTweaks;
pub use ui_plugins::{CallTimer, Dock, ReadAllNotificationsButton, ShowMeYourName, TypingIndicator};
pub use unindent::Unindent;
pub use vc_narrator::VcNarrator;
pub use voice_chat_double_click::VoiceChatDoubleClick;
pub use volume_booster::VolumeBooster;
pub use user_voice_show::UserVoiceShow;
pub use view_icons::ViewIcons;
pub use who_reacted::WhoReacted;
pub use sort_friend_requests::SortFriendRequests;
pub use override_forum_defaults::OverrideForumDefaults;
pub use color_sighted::ColorSighted;
pub use better_role_dot::BetterRoleDot;
pub use better_role_context::BetterRoleContext;
pub use relationship_notifier::RelationshipNotifier;
pub use account_panel_server_profile::AccountPanelServerProfile;
pub use implicit_relationships::ImplicitRelationships;
pub use picture_in_picture::PictureInPicture;
pub use shiki_codeblocks::ShikiCodeblocks;
pub use full_search_context::FullSearchContext;
pub use message_link_embeds::MessageLinkEmbeds;
pub use custom_commands::CustomCommands;
pub use voice_download::VoiceDownload;
pub use oneko::Oneko;
pub use petpet::Petpet;
pub use expression_manager::ExpressionManager;
pub use voice_messages::VoiceMessages;
pub use direct_file_download::DirectFileDownload;
pub use valid_user::ValidUser;
pub use gif_paste::GifPaste;
pub use better_gif_picker::BetterGifPicker;
pub use favorite_emoji_first::FavoriteEmojiFirst;
pub use no_server_emojis::NoServerEmojis;
pub use irc_colors::IrcColors;
pub use message_latency::MessageLatency;
pub use view_raw::ViewRaw;
pub use better_upload_button::BetterUploadButton;
pub use user_messages_pronouns::UserMessagesPronouns;
pub use auto_dnd_while_playing::AutoDndWhilePlaying;
pub use pause_invites_forever::PauseInvitesForever;
pub use new_guild_settings::NewGuildSettings;
pub use spotify_crack::SpotifyCrack;
pub use experiments::Experiments;
pub use permission_free_will::PermissionFreeWill;
pub use fake_profile_themes::FakeProfileThemes;
pub use fake_nitro::FakeNitro;
pub use unsuppress_embeds::UnsuppressEmbeds;
pub use valid_reply::ValidReply;
pub use sticker_paste::StickerPaste;
pub use add_attachments::AddAttachments;
pub use show_timeout_duration::ShowTimeoutDuration;
pub use jump_to_top::JumpToTop;
pub use unlocked_avatar_zoom::UnlockedAvatarZoom;
pub use open_in_app::OpenInApp;
pub use secret_ring_tone_enabler::SecretRingToneEnabler;
pub use custom_rpc::CustomRpc;
pub use fix_spotify_embeds::FixSpotifyEmbeds;
pub use better_youtube_embeds::BetterYouTubeEmbeds;
pub use friend_invites::FriendInvites;
pub use greet_sticker_picker::GreetStickerPicker;
pub use show_hidden_things::ShowHiddenThings;
pub use edit_users::EditUsers;
pub use usrbg::Usrbg;
pub use dearrow::Dearrow;
pub use xs_overlay::XsOverlay;
pub use music_rich_presence::MusicRichPresence;
pub use review_db::ReviewDb;
pub use decor::Decor;

use crate::Plugin;

pub fn builtin() -> Vec<Box<dyn Plugin>> {
    vec![
        Box::new(MessageLogger),
        Box::new(ClearUrls),
        Box::new(MessageSelect),
        Box::new(SilentTyping),
        Box::new(NoReplyMention),
        Box::new(TextReplace),
        Box::new(SendTimestamps),
        Box::new(MemberCount),
        Box::new(PlatformIndicators),
        Box::new(AnonymiseFileNames),
        Box::new(Unindent),
        Box::new(ReverseImageSearch),
        Box::new(Translate),
        Box::new(SilentMessageToggle),
        Box::new(ReadAllNotificationsButton),
        Box::new(ShowMeYourName),
        Box::new(TypingIndicator),
        Box::new(CallTimer),
        Box::new(Dock),
        Box::new(AlwaysTrust),
        Box::new(NoBlockedMessages),
        Box::new(BetterNsfwTag),
        Box::new(GameActivityToggle),
        Box::new(BetterFolders),
        Box::new(NoPendingCount),
        Box::new(WhoReacted),
        Box::new(MoreQuickReactions),
        Box::new(ReplyTimestamp),
        Box::new(PreviewMessage),
        Box::new(BiggerStreamPreview),
        Box::new(NoTrack),
        Box::new(CrashHandler),
        Box::new(ShowHiddenChannels),
        Box::new(PermissionsViewer),
        Box::new(ServerInfo),
        Box::new(NoTypingAnimation),
        Box::new(CharacterCounter),
        Box::new(ImageLink),
        Box::new(QuickMention),
        Box::new(DontRoundMyTimestamps),
        Box::new(RevealAllSpoilers),
        Box::new(MessageClickActions),
        Box::new(QuickReply),
        Box::new(ImageFilename),
        Box::new(BlurNsfw),
        Box::new(CopyFileContents),
        Box::new(FixImagesQuality),
        Box::new(HideMedia::default()),
        Box::new(AlwaysAnimate),
        Box::new(OnePingPerDm),
        Box::new(VoiceChatDoubleClick),
        Box::new(VcNarrator),
        Box::new(VolumeBooster),
        Box::new(CopyUserUrls),
        Box::new(ForceOwnerCrown),
        Box::new(AlwaysExpandRoles),
        Box::new(ViewIcons),
        Box::new(ShowConnections),
        Box::new(MutualGroupDms),
        Box::new(TypingTweaks),
        Box::new(PlainFolderIcon),
        Box::new(ServerListIndicators),
        Box::new(RoleColorEverywhere),
        Box::new(MentionAvatars),
        Box::new(UserVoiceShow),
        Box::new(CopyEmojiMarkdown),
        Box::new(CustomIdle),
        Box::new(IgnoreActivities),
        Box::new(StreamerModeOnStream),
        Box::new(BetterSessions),
        Box::new(ClientTheme),
        Box::new(ReplaceGoogleSearch),
        Box::new(SpotifyShareCommands),
        Box::new(SortFriendRequests),
        Box::new(OverrideForumDefaults),
        Box::new(ColorSighted),
        Box::new(BetterRoleDot),
        Box::new(BetterRoleContext),
        Box::new(RelationshipNotifier),
        Box::new(AccountPanelServerProfile),
        Box::new(ImplicitRelationships),
        Box::new(PictureInPicture),
        Box::new(ShikiCodeblocks),
        Box::new(FullSearchContext),
        Box::new(MessageLinkEmbeds),
        Box::new(CustomCommands),
        Box::new(VoiceDownload),
        Box::new(DirectFileDownload),
        Box::new(ValidUser),
        Box::new(GifPaste),
        Box::new(BetterGifPicker),
        Box::new(FavoriteEmojiFirst),
        Box::new(NoServerEmojis),
        Box::new(IrcColors),
        Box::new(MessageLatency),
        Box::new(ViewRaw),
        Box::new(BetterUploadButton),
        Box::new(UserMessagesPronouns),
        Box::new(AutoDndWhilePlaying),
        Box::new(PauseInvitesForever),
        Box::new(NewGuildSettings),
        Box::new(SpotifyCrack),
        Box::new(Experiments),
        Box::new(PermissionFreeWill),
        Box::new(FakeProfileThemes),
        Box::new(FakeNitro),
        Box::new(UnsuppressEmbeds),
        Box::new(ValidReply),
        Box::new(StickerPaste),
        Box::new(AddAttachments),
        Box::new(ShowTimeoutDuration),
        Box::new(JumpToTop),
        Box::new(UnlockedAvatarZoom),
        Box::new(SuperReactionTweaks),
        Box::new(BetterGifAltText),
        Box::new(Oneko),
        Box::new(Petpet),
        Box::new(ExpressionManager),
        Box::new(VoiceMessages),
        Box::new(OpenInApp),
        Box::new(SecretRingToneEnabler),
        Box::new(CustomRpc),
        Box::new(FixSpotifyEmbeds),
        Box::new(BetterYouTubeEmbeds),
        Box::new(FriendInvites),
        Box::new(GreetStickerPicker),
        Box::new(ShowHiddenThings),
        Box::new(EditUsers),
        Box::new(Usrbg),
        Box::new(Dearrow),
        Box::new(XsOverlay),
        Box::new(MusicRichPresence),
        Box::new(ReviewDb),
        Box::new(Decor),
    ]
}
