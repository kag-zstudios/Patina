# dev - handoff notes (2026-12-13)

Where this worktree is, what it holds beyond upstream RustCord, what is proven and
what is not, and the exact steps to rebuild and reinstall on this PC. Written so
another agent (or person) can pick this up without re-reading the whole day.

Repo: https://github.com/VRonGitHub/RustCord (upstream remote, HTTPS)
Fork: git@github.com:kag-zstudios/Patina.git (origin, SSH; key
`id_ed25519_kag_zstudios`, wired in `~/.ssh/config` for github.com)

## Renamed: RustCord → Patina (2026-12-13)

This fork is now **Patina** (repo `kag-zstudios/Patina`), maintained apart from
upstream RustCord. The app is `apps/patina` (`patina.exe`, `PatinaSetup-<v>.exe`);
the plugin system lost its own name: the crate is `crates/plugins` and the UI says
"Plugins". Kept on purpose, for compatibility:

- the OS credential store entries keep the old names (service `RustCord`, plugin
  secrets `rencord:<plugin>:<key>`), so saved logins and plugin keys are found;
- on first start Patina copies `%APPDATA%\RustCord\RustCord\config` into its own
  config folder (`rencord.json` becomes `plugins.json`); RustCord's is left alone;
- LICENSE keeps RustCord's Required Notice verbatim (PolyForm Noncommercial).

## The branch

- Worktree: `Z:\RustCord-wt\merge7`, branch `dev` — one baseline commit on top
  of upstream main, clean tree.
- `upstream/main` (`f77a6f9`, "README: install commands in copyable blocks… (#365)")
  is this branch's base.
- `dev` is pushed to `origin/main` (kag-zstudios/Patina); the other branches were deleted.
- merge7 (the detailed history this branch was built from) stays local on this
  worktree; don't push it unless asked.
- Other checkouts on this PC: `Z:\RustCord` (main checkout, on `rencord-plugins`
  `5f63deb`), `Z:\RustCord-wt\*` (batch worktrees). The old opencode worktree
  (`…\7c6ead\proud-rocket`) was deleted after the move here.

## What this branch adds beyond upstream main

### 1. Client compatibility of requests (PR #366, open)

Fresh logins were once ended shortly after the login page signed them in, while
saved logins stayed connected. The login page runs Discord's own code, so its
requests carry fields RustCord's did not; matching them keeps new logins
healthy.

What this branch sends that upstream does not, on **every** request (REST
`X-Super-Properties` and the gateway IDENTIFY `properties`, both from
`discord::client_profile::properties()`):

- the fields Discord's own web client computes for itself at startup
  (`launch_signature`, `client_launch_id`), reproduced the way the web client
  computes them and checked against the module discord.com serves;
- `has_client_mods` — `false`, as the web client reports in a plain browser;
- both ids computed once per run and kept for the session, as the web client
  does per page load (the startup log shows them: `client: uuid <uuid>`);
- on Windows, RustCord names the login page's real browser everywhere: its
  user agent, its client hints, `browser: Edge` in the super properties, and
  its TLS/HTTP2 profile.

**Do not remove these fields** — logins depend on them.

Also on the branch: a test fix for VolumeBooster's mixer expectation
(`pop_with_volumes`' per-user cap is 1000%, hard-limited).

**Not proven:** a real fresh login surviving. Saved-login runs on this build
are stable. Per #153's guidance: one secondary account that can be lost, log
in **once**, no retries, attach that try's `patina.log`.

If a fresh login is still ended, the remaining known differences, in suspicion
order:

1. **TLS**: the login page runs in WebView2 (Edge 158 here); RustCord's
   wreq-util profile is Edge 148. A newer profile would need a custom
   ClientHello.
2. **IDENTIFY properties**: the web client's identify adds `client_app_state`,
   `is_fast_connect: false`, `gateway_connect_reasons` (and sometimes
   `installation_id`) on top of the super properties; RustCord sends the super
   properties only.
3. **Analytics telemetry** (`client_heartbeat_session_id`, `client_app_state`):
   deliberately still not imitated (see `client_profile.rs`'s header comment).
4. PR **#336** ("Discord's cookies kept as a browser keeps them", head
   `fix/keep-discord-cookies`, open) is a separate open approach — check its
   state before duplicating work.

### 2. Rencord plugins (~115)

`crates/plugins/src/plugins/` — the plugin registry and its plugins, off by
default, settings in `%APPDATA%` (`plugins.json`). Built through the `batch1-*`
… `batch6-plugins` branches, merged via `merge6` into `rencord-plugins`, then
into merge7 (twice: `f700cc2` and `02a61d9`). Names (from the plugins folder):

account_panel_server_profile, add_attachments, always_animate, always_expand_roles,
always_trust, anonymise_file_names, auto_dnd_while_playing, better_folders,
better_gif_alt_text, better_gif_picker, better_nsfw_tag, better_role_context,
better_role_dot, better_sessions, better_upload_button, better_youtube_embeds,
bigger_stream_preview, blur_nsfw, character_counter, clear_urls, client_theme,
color_sighted, copy_emoji_markdown, copy_file_contents, copy_user_urls,
crash_handler, custom_commands, custom_idle, custom_rpc, dearrow, decor,
direct_file_download, dont_round_my_timestamps, edit_users, experiments,
expression_manager, fake_nitro, fake_profile_themes, favorite_emoji_first,
fix_images_quality, fix_spotify_embeds, force_owner_crown, friend_invites,
full_search_context, game_activity_toggle, gif_paste, greet_sticker_picker,
hide_media, ignore_activities, image_filename, image_link,
implicit_relationships, irc_colors, jump_to_top, member_count, mention_avatars,
message_click_actions, message_latency, message_link_embeds, message_logger,
message_select, mod, more_quick_reactions, music_rich_presence,
mutual_group_dms, new_guild_settings, no_blocked_messages, no_pending_count,
no_reply_mention, no_server_emojis, no_track, no_typing_animation, oneko,
one_ping_per_dm, open_in_app, override_forum_defaults, pause_invites_forever,
permissions_viewer, permission_free_will, petpet, picture_in_picture,
plain_folder_icon, platform_indicators, preview_message, quick_mention,
quick_reply, relationship_notifier, replace_google_search, reply_timestamp,
reveal_all_spoilers, reverse_image_search, review_db, role_color_everywhere,
secret_ring_tone_enabler, send_timestamps, server_info, server_list_indicators,
shiki_codeblocks, show_connections, show_hidden_channels, show_hidden_things,
show_timeout_duration, silent_message_toggle, silent_typing,
sort_friend_requests, spotify_crack, spotify_share_commands, sticker_paste,
streamer_mode_on_stream, super_reaction_tweaks, text_replace, translate,
typing_tweaks, ui_plugins, unindent, unlocked_avatar_zoom, unsuppress_embeds,
user_messages_pronouns, user_voice_show, usrbg, valid_reply, valid_user,
vc_narrator, view_icons, view_raw, voice_chat_double_click, voice_download,
voice_messages, volume_booster, who_reacted, xs_overlay

### 3. native-reactions-crop-alt (super reactions, alt text, Edit Image)

- Super reactions: burst pills in Discord's burst colours, animation, the
  `super_reaction_tweaks` plugin hooks (super-react-by-default, playing limit).
- Alt text: pictures and GIFs get Discord's labels for screen readers.
- Edit Image dialog: choosing an avatar/banner opens Discord's crop dialog first
  (drag, zoom slider, rotate, Skip/Cancel/Apply/Reset), with the
  `unlocked_avatar_zoom` plugin hook for the zoom cap.

Note: this work exists **twice** in the history — once in the rencord-plugins
lineage (the batch branches, older) and once as `native-reactions-crop-alt`
(newer, rebased on 2e811a8). The merge kept the newer versions: e.g.
`ui/image_crop.rs` was an add/add conflict resolved to the 431-line rotate-capable
one, and `reaction_chip` keeps the WhoReacted signature (`avatars` parameter,
returns `(Response, Option<usize>)`).

### 4. Other features on the branch

- `emoji-default-presentation` (`8e5118f`): warning signs and other symbols show
  as emoji, as in Discord.
- `forward-jump` (`044f150`): a forwarded message's footer jumps to the original.
- `inline-code-select` (`100d018`): inline code can be selected and copied with
  the text around it.
- `260c789`: DM rows put the server tag after the platform icons.
- `ab3dcee`: PlatformIndicators shows your own platforms from your sessions.
- `177026d`: demo mode answers member requests.
- `cbc7d03`: invites are made again through a captcha Discord demanded (same
  mechanism as friend requests); the real error shows in the modal and the
  default expiry is 7 days, as Discord's current invite screen shows.
- `7fa4914`: the member list shows in forums, as in Discord's (the forum main
  view was excluded because `is_text` excludes kind 15; the condition is now
  `in_guild_members`).
- `5192ff8`: forum posts get Discord's context menu (submenus: Edit Tags,
  Mute, Notification Settings). Deferred there: Add to Favorites, Edit Post
  dialog, Unpin Post (uncertain endpoints).
- `c9eb65d`: videos get a download button in their overlay's top-right corner,
  and saved clips keep a video's name and extension (`.mp4` / `.webm`,
  recognised from the bytes: an MP4's `ftyp` box, a WebM's EBML header).
- `626cee9`: several pictures are laid out as Discord's mosaic (its CSS
  `twoByTwoGrid`, `threeByThreeGrid`, a row): 4 px apart, 8 px rounded, each
  picture cropped to its cell; two stacked keep their own shape.
- `ee27740`: reaction pills show the reactors' avatars without being hovered
  (four of them, then a "+N" badge): WhoReacted is on by default and asks for
  every reaction on screen, once each.
- `fe67325`: the message menu is in Discord's order (reactions first, then
  what the message can do, then the middle, then the red rows, then Copy
  Message ID); the media's link rows are Discord's "Copy Media Link" and
  "Open Media Link".
- `c28c757`: a forwarded message's footer names its origin server (icon and
  name), keeps the jump on the text and adds Discord's chevron.
- `8b1df0b`: "Remove Reactions" is Discord's submenu — one row per emoji
  reaction, each behind its own question — and "Remove All Reactions" stays
  beside it; taking one's own reaction back stays on the pill itself.
- `c1f26c7`: text attachments get Discord's expandable preview: the card's
  disclosure opens the file's contents under it, in its language's colours,
  scrollable, at most 350 px tall.
- `e94205e`: the file card's "…" menu: Download and Wrap Text (the preview
  wraps while it is on, runs long while it is off).
- `941258f`: channel links render as Discord's chip (the server and the
  channel with their icons); the file card's "…" menu gains "View whole
  file", its contents in a dialog of their own.
- `f8d3724`: the role badge gets Discord's hover card (icon or colour,
  name, and for a custom icon its Server Boosting sentence with Learn
  more).
- `a47a2bd`: the member list's rows get Discord's hover card (banner,
  picture, name, mutual servers, roles' colours).
- `0ba59d8`: the message menu gains Discord's last rows: the Apps submenu
  (the server's apps), Report Message (its menu endpoint's reasons and
  its submit), and the Stats for Nerds checkbox (the clip's state over
  the video while it is on).
- `eb3d4ed`: the channel list gets Discord's "New Unreads" pill when the
  server has something unread: red when mentioned, its own dark otherwise,
  white text either way; clicking opens the first unread channel.
- Remaining backlog, catalogued from the 24 captures the user re-sent on
  2026-12-13 (kept in this handoff so they need not be asked for again) —
  **all of it is now built**; what follows is what each needed and what is
  still uncertain in it:
  - **Message link chips** (`941258f`): done — the chip reads the server
    and the channel from RustCord's own store, as Discord's does.
  - **Full-screen file viewer** (`941258f`): done — "View whole file" on
    the file card's "…" menu.
  - **Role hover card** (`f8d3724`): done — the card's "Learn more" opens
    the server's boosts page, Discord's own help article address not being
    in the fetched bundle.
  - **Member hover card** (`a47a2bd`): done — banner, picture, name,
    mutual servers, roles' colours; the captures' editable tags row is not
    in RustCord's data, so it is left out.
  - **Message menu's last rows** (`0ba59d8`): the Apps submenu lists the
    server's apps (Discord's submenu contents are not in the fetched
    bundle); Report Message reads its reasons off whatever objects the menu
    endpoint names and points at, its shape not being in the bundle; the
    Stats for Nerds checkbox puts what RustCord knows of a clip over it.
- `1341274`: the message menu gains Discord's Bookmark Message / Remove
  Bookmark and Create Reminder / Edit Reminder (a popover of Discord's
  durations, 30 minutes to a week), plus Remove Reactions (yours) and Remove
  All Reactions (everyone's, behind Discord's confirmation card). Endpoints
  read from the web bundle: `PUT/DELETE
  /users/@me/saved-messages/{channel}/{message}` — a save with a `due_at` is
  a reminder, one without is a bookmark — and `DELETE
  /channels/{channel}/messages/{message}/reactions`. The saved-messages list
  is fetched the first time a menu opens and kept for the session. The client
  also tags a save with a `source` analytics enum whose values are not in the
  bundle Discord served; it is left out.

## State of this PC (as of 2026-12-12 ~20:15 local)

- **Installed**: `%LOCALAPPDATA%\Programs\Patina\patina.exe` — byte-identical
  to `target\release\patina.exe` of this worktree (SHA256 checked), built
  from this branch's tip. Start Menu shortcut, desktop shortcut, "Installed
  apps" entry, uninstaller — all in place. The app was running with a saved
  login, stable, log showing `client: uuid …`.
- **Data kept**: `%APPDATA%\Patina\Patina\config` (accounts, prefs,
  `plugins.json`, logs) survived the reinstall untouched. A backup of it was
  taken at `%TEMP%\opencode\rustcord-appdata-backup` (disposable).
- **Installer**: `dist\PatinaSetup-0.4.48.exe`, SHA256
  `ef5869dcd2c9a3ff7642bcde288a6376ffb511d3e6b4b54cafaade5d5b109f12`. Unsigned
  (no update key at `~\.patina-release\update-key` on this PC): fine to run by
  hand; installed copies only auto-update to *signed* installers.
- **Registry**: no `registry-url.local` here, so builds say "Registry: none".
- **Toolchain**: NASM (`%LOCALAPPDATA%\bin\NASM`), LLVM libclang
  (`C:\Program Files\LLVM\bin`), CMake — all found by `build-installer.cmd`.
- **gh CLI is not installed**; PRs here are made through the web UI.

## Rebuild and reinstall (exact steps)

```
# from Z:\RustCord-wt\merge7
cargo test --workspace          # was green at 2a8464e for discord (70/70) and
                                # voice; rerun the full workspace before a release
cmd /c build-installer.cmd      # → dist\PatinaSetup-0.4.48.exe (+ .sha256)

# reinstall keeping the user's data (settings, saved logins):
%LOCALAPPDATA%\Programs\Patina\patina-uninstall.exe /S
#   (closes a running RustCord first; removal finishes a moment after it returns —
#    wait until the folder's exe is gone; --delete-data would also wipe the data
#    and log every saved account out at Discord)
dist\PatinaSetup-0.4.48.exe /S --no-launch
#   (interactive alternative: double-click the setup exe)
```

To check after installing: one account that can be lost, log in **once**, no
retries; then read
`%APPDATA%\Patina\Patina\config\patina.log` — it starts with the client
profile lines (`client: uuid <uuid>`), and a killed login shows as 4003/401/4004
right after READY.

## Links

- Issue: https://github.com/VRonGitHub/RustCord/issues/153
- PR #366 (client compatibility of requests): open —
  https://github.com/VRonGitHub/RustCord/pull/366
- PR #336 (cookies): open.

## History

This branch's history is one baseline commit on top of upstream main; merge7
(the user's branch) keeps the detailed per-commit history.
