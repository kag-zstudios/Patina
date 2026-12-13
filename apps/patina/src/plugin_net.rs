//! plugins that talk to services other than Discord (USRBG, DeArrow,
//! ReviewDB, Decor, Last.fm / ListenBrainz). Each is contacted only while its
//! plugin is on, never with Discord's token, and as little as it can be:
//! answers are kept, and anything drawn per frame only asks once.
//!
//! Drawing code (which only has `&Patina`) notes what it wants in
//! [`PluginNet`]; [`Patina::plugin_net_tick`] sends the requests once a
//! frame, and their answers come back as `Event::PluginHttp`.

use crate::app::Patina;
use crate::backend::Command;
use discord::model::{Embed, Id};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::time::Duration;

/// The longest answer read (USRBG's whole database is well under this).
const MAX_ANSWER: usize = 16 << 20;

/// A request to a plugin's service.
#[derive(Debug)]
pub struct Request {
    pub method: reqwest::Method,
    pub url: String,
    /// Extra headers. Discord's token is never one of them.
    pub headers: Vec<(&'static str, String)>,
    /// A JSON body.
    pub body: Option<String>,
    /// A form body (multipart), as Decor takes.
    pub form: Option<Vec<(&'static str, String)>>,
}

impl Request {
    pub fn get(url: impl Into<String>) -> Self {
        Self { method: reqwest::Method::GET, url: url.into(), headers: Vec::new(), body: None, form: None }
    }
}

fn client() -> Result<&'static reqwest::Client, String> {
    static CLIENT: std::sync::OnceLock<Result<reqwest::Client, String>> = std::sync::OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::Client::builder()
                .timeout(Duration::from_secs(20))
                .user_agent(concat!("Patina/", env!("CARGO_PKG_VERSION")))
                // A redirect may only go on to another https address.
                .redirect(reqwest::redirect::Policy::custom(|a| if a.url().scheme() == "https" && a.previous().len() < 5 { a.follow() } else { a.stop() }))
                .build()
                .map_err(|e| e.to_string())
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// Send a plugin's request: (status, body). Errors leave the address out, so
/// a key in a query string never reaches the log.
pub async fn send(req: Request) -> Result<(u16, String), String> {
    let client = client()?;
    let mut b = client.request(req.method, &req.url);
    for (name, value) in req.headers {
        b = b.header(name, value);
    }
    if let Some(fields) = req.form {
        let form = fields.into_iter().fold(reqwest::multipart::Form::new(), |f, (k, v)| f.text(k, v));
        b = b.multipart(form);
    }
    if let Some(body) = req.body {
        b = b.header("Content-Type", "application/json").body(body);
    }
    let mut resp = b.send().await.map_err(|e| e.without_url().to_string())?;
    let status = resp.status().as_u16();
    if resp.content_length().is_some_and(|n| n > MAX_ANSWER as u64) {
        return Err("the answer is too long".into());
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|e| e.without_url().to_string())? {
        if bytes.len() + chunk.len() > MAX_ANSWER {
            return Err("the answer is too long".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok((status, String::from_utf8_lossy(&bytes).into_owned()))
}

/// A ReviewDB call, with ReviewDB's token (its own, never Discord's).
fn rdb_request(call: &plugins::plugins::review_db::Call, token: &str) -> Request {
    let method = reqwest::Method::from_bytes(call.method.as_bytes()).unwrap_or(reqwest::Method::GET);
    Request {
        method,
        url: format!("{}{}", plugins::plugins::review_db::API_URL, call.path),
        headers: vec![("Accept", "application/json".into()), ("Authorization", token.to_string())],
        body: call.body.clone(),
        form: None,
    }
}

/// Plugins' credentials (`SettingKind::Secret`) live in the OS credential
/// store, as the Discord login does, one entry per plugin and setting.
fn secret_entry(plugin: &str, key: &str) -> Option<keyring::Entry> {
    // (The names from before the rename, RustCord and its plugin system Rencord,
    // so plugin credentials saved then are found; they're never shown.)
    keyring::Entry::new("RustCord", &format!("rencord:{plugin}:{key}")).ok()
}

/// Fill in the plugins' credentials from the OS credential store (at start).
pub fn load_secrets(plugins: &mut plugins::Plugins) {
    let wanted: Vec<(usize, &'static str, &'static str)> = plugins
        .entries()
        .iter()
        .enumerate()
        .flat_map(|(i, e)| e.settings.defs().iter().filter(|d| matches!(d.kind, plugins::SettingKind::Secret { .. })).map(move |d| (i, e.meta.id, d.key)))
        .collect();
    for (i, plugin, key) in wanted {
        if let Some(value) = secret_entry(plugin, key).and_then(|e| e.get_password().ok()) {
            plugins.set_secret(i, key, value);
        }
    }
}

/// Keep (or, empty, forget) a plugin's credential. Only the setting's name
/// is ever logged.
pub fn store_secret(plugin: &str, key: &str, value: &str) {
    let Some(entry) = secret_entry(plugin, key) else { return };
    let result = if value.is_empty() {
        match entry.delete_credential() {
            Err(keyring::Error::NoEntry) => Ok(()),
            r => r,
        }
    } else {
        entry.set_password(value)
    };
    if result.is_err() {
        log::warn!("plugins: couldn't keep {plugin}'s {key} in the OS credential store");
    }
}

/// The XSOverlay plugin: hand XSOverlay (on this PC) a notification. Nothing
/// is read back; a failure (XSOverlay isn't running) is only logged.
pub async fn xsoverlay_send(transport: plugins::plugins::xs_overlay::Transport, mut notification: serde_json::Value, avatar: Option<String>) {
    use base64::Engine;
    use plugins::plugins::xs_overlay::{wire, Transport};
    if let (Some(url), Ok(client)) = (avatar.filter(|u| u.starts_with("https://cdn.discordapp.com/")), client()) {
        let bytes = async { client.get(&url).send().await?.error_for_status()?.bytes().await }.await;
        if let Ok(b) = bytes.as_ref().map_err(|_| ()).and_then(|b| (b.len() < 1 << 20).then_some(b).ok_or(())) {
            notification["useBase64Icon"] = true.into();
            notification["icon"] = base64::engine::general_purpose::STANDARD.encode(b).into();
        }
    }
    let payload = wire(transport, notification);
    let sent = match transport {
        Transport::Udp(port) => async {
            let socket = tokio::net::UdpSocket::bind(("127.0.0.1", 0)).await?;
            socket.send_to(payload.as_bytes(), ("127.0.0.1", port)).await.map(drop)
        }
        .await,
        Transport::WebSocket(port) => tokio::time::timeout(Duration::from_secs(3), ws_send(port, &payload))
            .await
            .unwrap_or_else(|_| Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "timed out"))),
    };
    if let Err(e) = sent {
        log::warn!("xsoverlay: couldn't reach XSOverlay: {e}");
    }
}

/// One text message to a WebSocket server on this PC (XSOverlay's API): the
/// handshake, the message, and a close.
async fn ws_send(port: u16, text: &str) -> std::io::Result<()> {
    use base64::Engine;
    use rand::RngCore;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port)).await?;
    let mut key = [0u8; 16];
    rand::rngs::OsRng.fill_bytes(&mut key);
    let key = base64::engine::general_purpose::STANDARD.encode(key);
    let hello = format!(
        "GET /?client=Patina HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
    );
    stream.write_all(hello.as_bytes()).await?;
    let mut answer = Vec::new();
    let mut buf = [0u8; 1024];
    while !answer.windows(4).any(|w| w == b"\r\n\r\n") {
        let n = stream.read(&mut buf).await?;
        if n == 0 || answer.len() > 16 * 1024 {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "no WebSocket handshake"));
        }
        answer.extend_from_slice(&buf[..n]);
    }
    if !answer.starts_with(b"HTTP/1.1 101") {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "the WebSocket handshake was refused"));
    }
    stream.write_all(&ws_frame(0x1, text.as_bytes())).await?;
    stream.write_all(&ws_frame(0x8, &1000u16.to_be_bytes())).await?;
    stream.flush().await
}

/// A masked client frame (RFC 6455) with opcode `op`.
fn ws_frame(op: u8, payload: &[u8]) -> Vec<u8> {
    use rand::RngCore;
    let mut out = vec![0x80 | op];
    match payload.len() {
        n @ 0..=125 => out.push(0x80 | n as u8),
        n @ 126..=0xFFFF => {
            out.push(0x80 | 126);
            out.extend_from_slice(&(n as u16).to_be_bytes());
        }
        n => {
            out.push(0x80 | 127);
            out.extend_from_slice(&(n as u64).to_be_bytes());
        }
    }
    let mut mask = [0u8; 4];
    rand::rngs::OsRng.fill_bytes(&mut mask);
    out.extend_from_slice(&mask);
    out.extend(payload.iter().enumerate().map(|(i, b)| b ^ mask[i % 4]));
    out
}

/// What the plugins fetched, and what drawing asked for.
#[derive(Default)]
pub struct PluginNet {
    /// USRBG's database, once it has answered; whether it was asked.
    usrbg: Option<plugins::plugins::usrbg::Database>,
    usrbg_asked: bool,
    /// DeArrow's branding by video (None: nothing to replace, or no answer;
    /// absent: not asked yet), the videos drawn this frame, and the embeds
    /// (message, index) whose button was pressed.
    dearrow: HashMap<String, Option<plugins::plugins::dearrow::Branding>>,
    dearrow_wanted: RefCell<Vec<String>>,
    dearrow_flipped: RefCell<HashSet<(Id, usize)>>,
    /// MusicRichPresence: when the scrobbler is asked next.
    music_next: Option<std::time::Instant>,
    /// ReviewDB: each profile's reviews (or why not), profiles drawn this
    /// frame and when each was last asked about, what you did on a profile
    /// (sent next frame), what you're writing, the review a Delete / Report
    /// waits on a second click for, and you as ReviewDB knows you (for the
    /// token it was asked with).
    pub(crate) rdb: HashMap<Id, Result<plugins::plugins::review_db::Reviews, String>>,
    pub(crate) rdb_wanted: RefCell<Vec<Id>>,
    rdb_asked: HashMap<Id, std::time::Instant>,
    pub(crate) rdb_actions: RefCell<Vec<(Id, plugins::plugins::review_db::Call)>>,
    pub(crate) rdb_drafts: RefCell<HashMap<Id, String>>,
    pub(crate) rdb_armed: RefCell<Option<(i64, &'static str)>>,
    pub(crate) rdb_me: Option<plugins::plugins::review_db::Me>,
    rdb_me_for: Option<String>,
    /// Decor's picker (your own profile): your decorations and the presets
    /// (asked for when it's first drawn, per token), whether it was drawn,
    /// and the decoration picked (Some(None): none).
    pub(crate) decor_mine: Option<Vec<plugins::plugins::decor::Decoration>>,
    pub(crate) decor_presets: Option<Vec<plugins::plugins::decor::Preset>>,
    decor_lists_for: Option<String>,
    pub(crate) decor_picker_drawn: std::cell::Cell<bool>,
    pub(crate) decor_pick: RefCell<Option<Option<String>>>,
}

/// Decor's decorations, for drawing avatars anywhere (`ui::decoration_uri`
/// is a free function): whether the plugin is on, each user's asset with when
/// it was asked, and the users drawn without one known.
#[derive(Default)]
struct DecorShared {
    on: bool,
    assets: HashMap<Id, (Option<String>, std::time::Instant)>,
    wanted: HashSet<Id>,
    /// When Decor was last asked (asked at most every 2 seconds, so the
    /// avatars that come into view together go in one request).
    last: Option<std::time::Instant>,
}

fn decor_shared() -> std::sync::MutexGuard<'static, DecorShared> {
    static SHARED: std::sync::OnceLock<std::sync::Mutex<DecorShared>> = std::sync::OnceLock::new();
    SHARED.get_or_init(Default::default).lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The Decor plugin: `user`'s decoration, when the plugin is on and Decor has
/// one for them (looked up on first sight, again every 4 hours).
pub fn decor_asset(user: Id) -> Option<String> {
    let mut d = decor_shared();
    if !d.on || user.0 == 0 {
        return None;
    }
    let cooldown = Duration::from_secs(plugins::plugins::decor::FETCH_COOLDOWN_SECS);
    match d.assets.get(&user) {
        Some((asset, at)) => {
            let asset = asset.clone();
            if at.elapsed() >= cooldown {
                d.wanted.insert(user);
            }
            asset
        }
        None => {
            d.wanted.insert(user);
            None
        }
    }
}

/// How long a profile's reviews are kept before they're asked for again.
const RDB_FRESH: Duration = Duration::from_secs(300);

/// Where MusicRichPresence's activity sits among the local Rich Presence
/// apps' (`Patina::rpc_activities`, keyed by socket): a key no socket has.
const MUSIC_SOCKET: u64 = u64::MAX;

/// Videos DeArrow is asked about at most per session (the oldest answers are
/// forgotten beyond this).
const DEARROW_KEEP: usize = 2000;

impl Patina {
    /// Send what the plugins want (once a frame), and forget what switched-off
    /// plugins kept.
    pub fn plugin_net_tick(&mut self) {
        if self.demo {
            return;
        }
        self.usrbg_tick();
        self.dearrow_tick();
        self.music_tick();
        self.rdb_tick();
        self.decor_tick();
    }

    /// A plugin service answered.
    pub fn plugin_http_answer(&mut self, tag: &str, result: Result<(u16, String), String>) {
        let ok = |result: Result<(u16, String), String>| match result {
            Ok((status, body)) if (200..300).contains(&status) => Ok(body),
            Ok((status, _)) => Err(format!("answered {status}")),
            Err(e) => Err(e),
        };
        if tag == "usrbg" {
            self.usrbg_answer(ok(result));
        } else if let Some(video) = tag.strip_prefix("dearrow:") {
            self.dearrow_answer(video, ok(result));
        } else if tag == "music" {
            self.music_answer(ok(result));
        } else if let Some(rest) = tag.strip_prefix("rdb:") {
            self.rdb_answer(rest, result);
        } else if let Some(rest) = tag.strip_prefix("decor:") {
            self.decor_answer(rest, result);
        }
    }

    // ---- ReviewDB ---------------------------------------------------------------

    fn rdb_tick(&mut self) {
        use plugins::plugins::review_db as rdb;
        let net = &mut self.plugin_net;
        let Some(e) = self.plugins.enabled(rdb::ID) else {
            net.rdb.clear();
            net.rdb_asked.clear();
            net.rdb_wanted.borrow_mut().clear();
            net.rdb_actions.borrow_mut().clear();
            net.rdb_me = None;
            net.rdb_me_for = None;
            return;
        };
        let now = std::time::Instant::now();
        let mut wanted = std::mem::take(&mut *net.rdb_wanted.borrow_mut());
        wanted.sort_unstable();
        wanted.dedup();
        wanted.retain(|u| !net.rdb_asked.get(u).is_some_and(|at| now.duration_since(*at) < RDB_FRESH));
        let token = rdb::token(&e.settings);
        let mut sends = Vec::new();
        for user in wanted {
            net.rdb_asked.insert(user, now);
            sends.push((format!("rdb:get:{user}"), Request::get(rdb::reviews_url(&e.settings, user))));
        }
        let actions = std::mem::take(&mut *net.rdb_actions.borrow_mut());
        let mut need_token = false;
        for (user, call) in actions {
            match &token {
                Some(t) => sends.push((format!("rdb:do:{user}"), rdb_request(&call, t))),
                None => need_token = true,
            }
        }
        // You as ReviewDB knows you: once per token.
        if token.is_some() && net.rdb_me_for != token {
            net.rdb_me_for = token.clone();
            if let Some(t) = &token {
                sends.push(("rdb:me".into(), rdb_request(&rdb::me(), t)));
            }
        }
        for (tag, req) in sends {
            self.plugin_request(tag, req);
        }
        if need_token {
            self.toast("Authorise with ReviewDB first: Settings → Plugins → ReviewDB.", true);
        }
    }

    fn rdb_answer(&mut self, tag: &str, result: Result<(u16, String), String>) {
        use plugins::plugins::review_db as rdb;
        let Some(e) = self.plugins.enabled(rdb::ID) else { return };
        let notify = e.settings.bool("notifyReviews");
        let token = rdb::token(&e.settings);
        let failed = |result: &Result<(u16, String), String>| match result {
            Ok((s, _)) if (200..300).contains(s) => None,
            Ok((429, _)) => Some("You are sending requests too fast. Wait a few seconds and try again.".to_string()),
            Ok((s, body)) => Some(rdb::message(body).unwrap_or_else(|| format!("ReviewDB: Request failed with status {s}"))),
            Err(e) => Some(format!("Network error: Failed to connect to ReviewDB ({e}).")),
        };
        if let Some(user) = tag.strip_prefix("get:").and_then(|u| u.parse().ok()).map(Id) {
            let got = match (failed(&result), result) {
                (Some(why), _) => Err(why),
                (None, Ok((_, body))) => rdb::parse_reviews(&body).ok_or_else(|| "ReviewDB sent something unreadable.".to_string()),
                (None, Err(e)) => Err(e),
            };
            self.plugin_net.rdb.insert(user, got);
        } else if let Some(user) = tag.strip_prefix("do:").and_then(|u| u.parse().ok()).map(Id) {
            match (failed(&result), result) {
                (Some(why), _) => self.toast(why, true),
                (None, Ok((_, body))) => {
                    if let Some(m) = rdb::message(&body) {
                        self.toast(m, false);
                    }
                    self.plugin_net.rdb_drafts.borrow_mut().remove(&user);
                }
                (None, Err(_)) => {}
            }
            // Asked again on the next frame that draws the profile.
            self.plugin_net.rdb_asked.remove(&user);
        } else if tag == "me" {
            let me = match (failed(&result), result) {
                (None, Ok((_, body))) => rdb::parse_me(&body),
                (Some(why), _) => {
                    log::warn!("reviewdb: couldn't read your account: {why}");
                    None
                }
                _ => None,
            };
            let Some(me) = me else { return };
            // "You have new reviews": against the newest one seen before (kept on disk).
            let seen_file = crate::paths::config_dir().map(|d| d.join("reviewdb-last-review"));
            let seen: Option<i64> = seen_file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|s| s.trim().parse().ok());
            if seen != Some(me.last_review_id) {
                if let Some(f) = &seen_file {
                    let _ = std::fs::write(f, me.last_review_id.to_string());
                }
                if notify && seen.is_some_and(|s| s < me.last_review_id) && me.last_review_id != 0 {
                    self.toast("You have new reviews on your profile!", false);
                }
            }
            if let (Some(n), Some(t)) = (&me.notification, &token) {
                self.toast(format!("{}: {}", n.title, n.content), false);
                self.plugin_request("rdb:read", rdb_request(&rdb::read_notification(n.id), t));
            }
            self.plugin_net.rdb_me = Some(me);
        }
    }

    /// ReviewDB's reviews of `user` (asked for when not known or stale).
    pub fn rdb_reviews(&self, user: Id) -> Option<&Result<plugins::plugins::review_db::Reviews, String>> {
        let fresh = self.plugin_net.rdb_asked.get(&user).is_some_and(|at| at.elapsed() < RDB_FRESH);
        if !fresh {
            self.plugin_net.rdb_wanted.borrow_mut().push(user);
        }
        self.plugin_net.rdb.get(&user)
    }

    // ---- MusicRichPresence ------------------------------------------------------

    fn music_tick(&mut self) {
        use plugins::plugins::music_rich_presence as music;
        let url = self.plugins.enabled(music::ID).and_then(|e| music::request_url(&e.settings));
        let Some(url) = url.filter(|_| self.store.me_id().is_some()) else {
            self.plugin_net.music_next = None;
            self.set_music(None);
            return;
        };
        let now = std::time::Instant::now();
        if self.plugin_net.music_next.is_some_and(|next| now < next) {
            return;
        }
        self.plugin_net.music_next = Some(now + Duration::from_secs(music::EVERY_SECS));
        self.plugin_request("music", Request::get(url));
    }

    fn music_answer(&mut self, body: Result<String, String>) {
        use plugins::plugins::music_rich_presence as music;
        let Some(e) = self.plugins.enabled(music::ID) else { return };
        let track = match body {
            Ok(b) => music::parse(&e.settings, &b),
            Err(err) => {
                log::warn!("music: the scrobbler didn't answer: {err}");
                None
            }
        };
        // Your other activities (not this one, nor the custom status).
        let others: Vec<&discord::model::Activity> = self
            .store
            .my_activities
            .iter()
            .filter(|a| a.kind != 4 && a.application_id.map(|id| id.to_string()).as_deref() != Some(music::APP_ID))
            .collect();
        let hidden = (e.settings.bool("hideWithActivity") && (!others.is_empty() || self.rpc_activities.keys().any(|k| *k != MUSIC_SOCKET)))
            || (e.settings.bool("hideWithSpotify") && others.iter().any(|a| a.kind == 2));
        let activity = track.filter(|_| !hidden).and_then(|t| music::activity(&e.settings, &t));
        self.set_music(activity);
    }

    /// Put MusicRichPresence's activity in your presence, or take it out.
    fn set_music(&mut self, activity: Option<serde_json::Value>) {
        use plugins::plugins::music_rich_presence as music;
        let current = self.rpc_activities.get(&MUSIC_SOCKET).map(|(_, a)| a);
        if current == activity.as_ref() {
            return;
        }
        match activity {
            Some(a) => drop(self.rpc_activities.insert(MUSIC_SOCKET, (music::APP_ID.to_string(), a))),
            None => drop(self.rpc_activities.remove(&MUSIC_SOCKET)),
        }
        self.sync_rpc_presence();
    }

    pub(crate) fn plugin_request(&self, tag: impl Into<String>, req: Request) {
        self.backend.send(Command::PluginHttp { tag: tag.into(), req });
    }

    // ---- USRBG ------------------------------------------------------------------

    fn usrbg_tick(&mut self) {
        let on = self.plugins.enabled(plugins::plugins::usrbg::ID).is_some();
        if !on {
            // (Asked again when it's switched back on, as Vencord's start does.)
            self.plugin_net.usrbg = None;
            self.plugin_net.usrbg_asked = false;
        } else if !self.plugin_net.usrbg_asked {
            self.plugin_net.usrbg_asked = true;
            self.plugin_request("usrbg", Request::get(plugins::plugins::usrbg::API_URL));
        }
    }

    fn usrbg_answer(&mut self, body: Result<String, String>) {
        if self.plugins.enabled(plugins::plugins::usrbg::ID).is_none() {
            return;
        }
        match body.map(|b| plugins::plugins::usrbg::Database::parse(&b)) {
            Ok(Some(db)) => {
                log::info!("usrbg: {} banners", db.len());
                self.plugin_net.usrbg = Some(db);
            }
            Ok(None) => log::warn!("usrbg: the database was unreadable"),
            Err(e) => log::warn!("usrbg: couldn't get the database: {e}"),
        }
    }

    /// The banner a profile shows, given its own (`nitro`): USRBG's when the
    /// plugin is on and has one for `user`.
    pub fn profile_banner(&self, user: Id, nitro: Option<String>) -> Option<String> {
        let Some(e) = self.plugins.enabled(plugins::plugins::usrbg::ID) else { return nitro };
        let usrbg = self.plugin_net.usrbg.as_ref().and_then(|db| db.banner(user));
        plugins::plugins::usrbg::pick(&e.settings, nitro, usrbg)
    }

    // ---- XSOverlay --------------------------------------------------------------

    /// The XSOverlay plugin: a message that alerts (a DM, a mention) goes to
    /// XSOverlay too, unless the channel is muted, they're blocked or you're
    /// on Do Not Disturb.
    pub fn xsoverlay_message(&self, msg: &discord::model::Message) {
        use plugins::plugins::xs_overlay as xs;
        let Some(p) = self.plugins.enabled(xs::ID) else { return };
        let channel = msg.channel_id;
        let guild = msg.guild_id.or_else(|| self.store.channels.get(&channel).and_then(|c| c.guild_id));
        let muted = self.store.channel_muted(channel) || guild.is_some_and(|g| self.store.guild_muted(g));
        let blocked = self.store.relationships.get(&msg.author.id).is_some_and(|r| r.kind == 2 || r.user_ignored);
        if muted || blocked || self.store.my_status == "dnd" || Some(msg.author.id) == self.store.me_id() {
            return;
        }
        let kind = self.store.channels.get(&channel).map_or(0, |c| c.kind);
        if !xs::allowed(&p.settings, kind, msg.author.bot) {
            return;
        }
        let name = msg.author.username.trim();
        let mut title = match (kind, guild.and_then(|g| self.store.guilds.get(&g))) {
            (1, _) => name.to_string(),
            (3, _) => format!("{name} ({})", self.store.channel_name(channel)),
            (_, Some(g)) => format!("{name} ({}, #{})", g.guild.name, self.store.channel_name(channel)),
            _ => name.to_string(),
        };
        if msg.referenced_message.is_some() {
            title.push_str(" (reply)");
        }
        let user = |id: Id| msg.mentions.iter().find(|u| u.id == id).or_else(|| self.store.users.get(&id)).map(|u| u.username.clone());
        let channel_name = |id: Id| self.store.channels.contains_key(&id).then(|| self.store.channel_name(id));
        let role = |id: Id| {
            let g = self.store.guilds.get(&guild?)?;
            let r = g.guild.roles.iter().find(|r| r.id == id)?;
            Some((r.name.clone(), (r.color != 0).then(|| format!("#{:06x}", r.color))))
        };
        let content = xs::content(&p.settings, msg, &xs::Names { user: &user, channel: &channel_name, role: &role });
        let notification = xs::notification(&p.settings, &title, &content);
        self.backend.send(Command::XsOverlay { transport: xs::transport(&p.settings), notification, avatar: Some(msg.author.avatar_or_default(128)) });
    }

    /// The XSOverlay plugin: someone started ringing you.
    pub fn xsoverlay_call(&self, channel: Id) {
        use plugins::plugins::xs_overlay as xs;
        let Some(p) = self.plugins.enabled(xs::ID).filter(|p| p.settings.bool("callNotifications")) else { return };
        // (Vencord's: the title says who, the text "Incoming call".)
        let title = format!("{} is calling you...", self.store.channel_name(channel));
        let notification = xs::notification(&p.settings, &title, "Incoming call");
        self.backend.send(Command::XsOverlay { transport: xs::transport(&p.settings), notification, avatar: None });
    }

    // ---- Dearrow ----------------------------------------------------------------

    fn dearrow_tick(&mut self) {
        let mut wanted = std::mem::take(&mut *self.plugin_net.dearrow_wanted.borrow_mut());
        if self.plugins.enabled(plugins::plugins::dearrow::ID).is_none() {
            self.plugin_net.dearrow.clear();
            self.plugin_net.dearrow_flipped.borrow_mut().clear();
            return;
        }
        wanted.sort_unstable();
        wanted.dedup();
        for video in wanted {
            if self.plugin_net.dearrow.contains_key(&video) {
                continue;
            }
            if self.plugin_net.dearrow.len() >= DEARROW_KEEP {
                self.plugin_net.dearrow.clear();
            }
            // (Marked asked now, so it's asked once, answered or not.)
            self.plugin_net.dearrow.insert(video.clone(), None);
            let url = plugins::plugins::dearrow::branding_url(&video);
            self.plugin_request(format!("dearrow:{video}"), Request::get(url));
        }
    }

    fn dearrow_answer(&mut self, video: &str, body: Result<String, String>) {
        let Some(e) = self.plugins.enabled(plugins::plugins::dearrow::ID) else { return };
        let branding = match body {
            Ok(b) => plugins::plugins::dearrow::parse(&e.settings, video, &b),
            // (404: DeArrow has nothing on it.)
            Err(_) => None,
        };
        if let Some(slot) = self.plugin_net.dearrow.get_mut(video) {
            *slot = branding;
        }
    }

    /// The Dearrow plugin: the embed to draw for message `msg`'s embed `idx`,
    /// and whether DeArrow's version is the one shown (None: nothing to
    /// toggle). The first time a video is drawn, DeArrow is asked about it.
    pub fn dearrow_embed(&self, msg: Id, idx: usize, e: &Embed) -> Option<(Option<Embed>, bool)> {
        let p = self.plugins.enabled(plugins::plugins::dearrow::ID)?;
        let video = plugins::plugins::dearrow::video_id(e)?;
        let Some(known) = self.plugin_net.dearrow.get(&video) else {
            self.plugin_net.dearrow_wanted.borrow_mut().push(video);
            return None;
        };
        let branding = known.as_ref()?;
        let on = p.settings.bool("dearrowByDefault") != self.plugin_net.dearrow_flipped.borrow().contains(&(msg, idx));
        Some((on.then(|| plugins::plugins::dearrow::apply(e, branding)), on))
    }

    /// The Dearrow button under an embed was pressed.
    pub fn dearrow_flip(&self, msg: Id, idx: usize) {
        let mut flipped = self.plugin_net.dearrow_flipped.borrow_mut();
        if !flipped.remove(&(msg, idx)) {
            flipped.insert((msg, idx));
        }
    }
}

// ---- Decor ----------------------------------------------------------------------

impl Patina {
    fn decor_tick(&mut self) {
        use plugins::plugins::decor;
        let Some(e) = self.plugins.enabled(decor::ID) else {
            let mut d = decor_shared();
            if d.on || !d.assets.is_empty() {
                *d = DecorShared::default();
            }
            drop(d);
            self.plugin_net.decor_mine = None;
            self.plugin_net.decor_presets = None;
            self.plugin_net.decor_lists_for = None;
            self.plugin_net.decor_pick.borrow_mut().take();
            return;
        };
        let token = decor::token(&e.settings);
        let mut sends = Vec::new();
        {
            let mut d = decor_shared();
            d.on = true;
            let now = std::time::Instant::now();
            if !d.wanted.is_empty() && d.last.is_none_or(|l| now.duration_since(l) >= Duration::from_secs(2)) {
                d.last = Some(now);
                let mut wanted: Vec<Id> = d.wanted.drain().collect();
                wanted.sort_unstable();
                for batch in wanted.chunks(decor::MAX_BATCH) {
                    for user in batch {
                        // (Kept as asked, so each is asked once per cooldown, answered or not.)
                        let known = d.assets.get(user).and_then(|(a, _)| a.clone());
                        d.assets.insert(*user, (known, now));
                    }
                    sends.push(("decor:users".to_string(), Request::get(decor::users_url(batch))));
                }
            }
        }
        // The picker's lists: once per token, when it's drawn.
        if self.plugin_net.decor_picker_drawn.take() && token.is_some() && self.plugin_net.decor_lists_for != token {
            self.plugin_net.decor_lists_for = token.clone();
            if let Some(t) = &token {
                sends.push(("decor:presets".into(), Request::get(format!("{}/decorations/presets", decor::API_URL))));
                sends.push(("decor:mine".into(), decor_request(reqwest::Method::GET, "/users/@me/decorations", t, None)));
            }
        }
        if let (Some(pick), Some(t)) = (self.plugin_net.decor_pick.borrow_mut().take(), &token) {
            let hash = pick.unwrap_or_else(|| "null".into());
            sends.push(("decor:set".into(), decor_request(reqwest::Method::PUT, "/users/@me/decoration", t, Some(vec![("hash", hash)]))));
        }
        for (tag, req) in sends {
            self.plugin_request(tag, req);
        }
    }

    /// Decor answered (`decor:…` tags).
    pub(crate) fn decor_answer(&mut self, tag: &str, result: Result<(u16, String), String>) {
        use plugins::plugins::decor;
        if self.plugins.enabled(decor::ID).is_none() {
            return;
        }
        let body = match result {
            Ok((s, body)) if (200..300).contains(&s) => body,
            Ok((s, body)) => {
                log::warn!("decor: {tag} answered {s}");
                if tag == "set" {
                    let why = body.trim();
                    self.toast(if why.is_empty() || why.len() > 200 { format!("Decor answered {s}.") } else { format!("Decor: {why}") }, true);
                }
                return;
            }
            Err(e) => {
                log::warn!("decor: {tag} failed: {e}");
                return;
            }
        };
        match tag {
            "users" => {
                if let Some(found) = decor::parse_users(&body) {
                    let now = std::time::Instant::now();
                    let mut d = decor_shared();
                    for (user, asset) in found {
                        d.assets.insert(user, (asset, now));
                    }
                }
            }
            "presets" => self.plugin_net.decor_presets = decor::parse_presets(&body),
            "mine" => self.plugin_net.decor_mine = decor::parse_decorations(&body),
            "set" => {
                // Your own is looked up again at once.
                if let Some(me) = self.store.me_id() {
                    let mut d = decor_shared();
                    d.assets.remove(&me);
                    d.wanted.insert(me);
                }
                self.toast("Decoration changed.", false);
            }
            _ => {}
        }
    }
}

/// A Decor call with Decor's token (never Discord's).
fn decor_request(method: reqwest::Method, path: &str, token: &str, form: Option<Vec<(&'static str, String)>>) -> Request {
    Request {
        method,
        url: format!("{}{path}", plugins::plugins::decor::API_URL),
        headers: vec![("Authorization", format!("Bearer {token}"))],
        body: None,
        form,
    }
}
