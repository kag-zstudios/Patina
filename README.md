<div align="center">

<img src="apps/rustcord/assets/rustcord.svg" width="128" alt="RustCord logo">

# RustCord

**A lightweight, native Discord client for Windows, Linux and macOS, written in Rust.**<br>
No Electron, no browser engine: one small program that looks and feels like Discord.

<a href="#downloads">📦 Downloads</a> •
<a href="#highlights">⚡ Highlights</a> •
<a href="#showcase">✨ Showcase</a> •
<a href="#benchmarks">📊 Benchmarks</a> •
<a href="#quick-start">🛠️ Quick Start</a> •
<a href="#features">📋 Features</a> •
<a href="#rencord">🧩 Rencord</a> •
<a href="#architecture">🏗️ Architecture</a> •
<a href="#faq">❓ FAQ</a>

[![Release](https://img.shields.io/github/v/release/VRonGitHub/RustCord?label=release&color=5865F2)](https://github.com/VRonGitHub/RustCord/releases)
[![Downloads](https://img.shields.io/github/downloads/VRonGitHub/RustCord/total?color=3ba55c)](https://github.com/VRonGitHub/RustCord/releases)
[![Stars](https://img.shields.io/github/stars/VRonGitHub/RustCord?color=f0b232)](https://github.com/VRonGitHub/RustCord/stargazers)
![Rust](https://img.shields.io/badge/rust-1.98%2B-dea584?logo=rust)
![UI](https://img.shields.io/badge/ui-egui%20%2F%20OpenGL-e67e22)
![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS%20(experimental)-0078d6)
[![License](https://img.shields.io/badge/license-PolyForm%20Noncommercial-ed4245)](LICENSE)

<img src="docs/screenshots/chat.png" width="900" alt="RustCord showing a server's chat, channel list and member list">

</div>

> [!WARNING]
> RustCord is unofficial and not made or endorsed by Discord. Third-party clients are against
> Discord's Terms of Service and could get your account flagged. Use it at your own risk.

<a id="downloads"></a>
## 📦 Downloads

Everything is on the [Releases](https://github.com/VRonGitHub/RustCord/releases) page.
Only download RustCord from there.

Releases from 0.4.48 on can't be changed once published and come with GitHub's release
attestation, so with the [GitHub CLI](https://cli.github.com) you can check that a file is
exactly the one published here:

```sh
gh release verify-asset v<version> <file> -R VRonGitHub/RustCord
```

### 🪟 Windows

Windows 10 (1903 or newer) or Windows 11. No administrator rights needed.

#### Option 1 — The installer

Download **`RustCordSetup-<version>.exe`** from
[Releases](https://github.com/VRonGitHub/RustCord/releases/latest) and run it.

- The installer isn't code-signed, so SmartScreen may warn the first time: **More info → Run anyway**.
- RustCord then keeps itself up to date (turn that off in **Settings → About**). Running a newer
  installer updates it too, and your settings and login stay.
- To check your download against its `.sha256` file, in PowerShell:

  ```powershell
  (Get-FileHash -Algorithm SHA256 .\RustCordSetup-<version>.exe).Hash
  ```

#### Option 2 — Scoop

With [Scoop](https://scoop.sh), in PowerShell:

```powershell
scoop bucket add rustcord https://github.com/VRonGitHub/RustCord
scoop install rustcord/rustcord
```

Scoop keeps that copy up to date, with `scoop update rustcord`.

### 🐧 Linux (experimental)

Needs a 64-bit distribution from 2022 or newer (Ubuntu 22.04+, Debian 12+, Fedora 36+, Arch…).

#### Step 1 — Install WebKitGTK 4.1

The login page needs it:

```sh
sudo apt install libwebkit2gtk-4.1-0   # Ubuntu / Debian
sudo dnf install webkit2gtk4.1         # Fedora
sudo pacman -S webkit2gtk-4.1          # Arch
```

#### Step 2 — Install RustCord

Download **`RustCord-<version>-linux-x86_64.tar.gz`** from
[Releases](https://github.com/VRonGitHub/RustCord/releases/latest), unpack it and run
`install.sh`. It installs RustCord for your account only (no root) and adds it to your app menu:

```sh
tar -xzf RustCord-<version>-linux-x86_64.tar.gz
cd RustCord-<version>-linux-x86_64
./install.sh
```

- RustCord installed this way keeps itself up to date (turn that off in **Settings → About**).
- `./install.sh --uninstall` removes it again.
- To check your download first:

  ```sh
  sha256sum -c RustCord-<version>-linux-x86_64.tar.gz.sha256
  ```

#### On Arch: the AUR instead

Instead of steps 1 and 2, you can install
[`rustcord-bin`](https://aur.archlinux.org/packages/rustcord-bin), which a member of the
community packs from this download, with your AUR helper (it brings WebKitGTK along):

```sh
yay -S rustcord-bin
```

A copy from a package manager is updated by the package manager instead of by RustCord.

#### Good to know

- **Your login** is kept in your desktop's keyring (GNOME Keyring or KDE Wallet). Some desktops,
  such as Lubuntu's, don't run one: `install.sh` says so, and without one RustCord asks you to
  log in at every start. On Ubuntu/Debian this fixes it, after logging out and back in:

  ```sh
  sudo apt install gnome-keyring libpam-gnome-keyring
  ```

- **What works:** chat, voice calls, Go Live and everything else, except the camera for now. On
  a Wayland desktop RustCord runs through XWayland.
- **Go Live** asks your desktop which screen or window to share (its screen-sharing portal, with
  PipeWire) and needs GStreamer's PipeWire plugin:

  ```sh
  sudo apt install gstreamer1.0-pipewire   # Ubuntu / Debian
  sudo dnf install pipewire-gstreamer      # Fedora
  sudo pacman -S gst-plugin-pipewire       # Arch
  ```

  It encodes on NVIDIA (NVENC) and Intel or AMD (VA-API) graphics when GStreamer's plugins for
  them are installed (`gstreamer1.0-plugins-bad` on Ubuntu/Debian), and on the processor
  otherwise. On an X11 desktop it can also share a whole screen directly, with GStreamer's Good
  plugins. The stream's sound comes from your other applications through PulseAudio's client
  library (`libpulse0`, `pulseaudio-libs` or `libpulse`, which desktops install anyway, also with
  PipeWire); RustCord starts without it, and a share then has no sound. Options → Stream Audio
  in the Go Live window limits the sound to the applications you choose, also while you're live.
- **The tray icon:** RustCord has a notification-area icon, and closing the window leaves it
  running there, as Discord does (turn that off in System → General → Minimize RustCord to
  System Tray). KDE, XFCE and Cinnamon show the icon out of the box; on GNOME, install the
  AppIndicator extension first.
- Linux support is still new, so please [report problems](https://github.com/VRonGitHub/RustCord/issues).

### 🍎 macOS (experimental)

One app for Apple Silicon and Intel Macs, macOS 11 or newer.

#### Step 1 — Install RustCord

Download **`RustCord-<version>-macos-universal.dmg`** from
[Releases](https://github.com/VRonGitHub/RustCord/releases/latest), open it and drag RustCord
into Applications.

- RustCord in Applications keeps itself up to date (turn that off in **Settings → About**). One
  started straight from the disk image doesn't.
- To check your download first:

  ```sh
  shasum -a 256 -c RustCord-<version>-macos-universal.dmg.sha256
  ```

#### Step 2 — Allow the first start

RustCord isn't notarized by Apple, so macOS blocks the first start: try to open it once, then
choose **System Settings → Privacy & Security → Open Anyway**. Or in Terminal:

```sh
xattr -dr com.apple.quarantine /Applications/RustCord.app
```

#### Good to know

- After an update macOS may ask whether RustCord can use its saved login in your Keychain:
  **Always Allow**. It asks for the microphone in your first call.
- **What works:** chat, voice calls, Rich Presence and the unread badge on the Dock icon. Go Live
  screen sharing, video attachments, desktop notifications and spell checking aren't on macOS
  yet. The camera is experimental on macOS: turn it on in **Settings → Experimental → Cameras on
  macOS** (macOS asks for camera access the first time).
- macOS support is still new, so please [report problems](https://github.com/VRonGitHub/RustCord/issues).

<a id="highlights"></a>
## ⚡ Highlights

- 🪶 **Light:** one native process, idling around 50 MB of RAM in the background and well under 1% CPU.
- 🚀 **Fast:** your servers are on screen about a third of a second after you start it.
- 🎨 **Looks like Discord:** Discord's layout, icons, font, colours, Nitro gradient themes and menus, rebuilt natively.
- 🎙️ **Voice, video and Go Live:** calls with noise suppression and echo cancellation, camera, screen sharing up to 60 fps, soundboard.
- 🧩 **Rencord:** a built-in mod system with ports of popular Vencord plugins, plus Vencord/BetterDiscord themes.
- 🔒 **Private:** no telemetry, no tracking calls, your token stays in your system's credential store.
- 🖥️ **Windows, Linux and macOS:** a Windows installer (or Scoop), and experimental Linux and macOS builds.

<a id="showcase"></a>
## ✨ Showcase

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/themes.png" alt="The same chat in four Nitro colour themes"><br><sub><b>Every Nitro colour theme</b>: Chroma Glow, Neon Nights, Hexagon, Sunset and more</sub></td>
    <td width="50%"><img src="docs/screenshots/process-viewer.png" alt="The Process Viewer"><br><sub><b>Process Viewer:</b> see exactly what RustCord uses</sub></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/emoji-picker.png" alt="The emoji picker"><br><sub><b>Emoji, GIF and sticker pickers</b> with search and favourites</sub></td>
    <td>
      <img src="docs/screenshots/profile.png" width="48%" alt="A profile card">
      <img src="docs/screenshots/message-menu.png" width="40%" alt="The message menu"><br>
      <sub><b>Profile cards and message menus</b> laid out like Discord's</sub>
    </td>
  </tr>
</table>

<sub>Screenshots are from demo mode (`--demo`), which runs with simulated servers and no account.</sub>

<a id="benchmarks"></a>
## 📊 Benchmarks

Measured with RustCord 0.4.36 (release build) on Windows 11, logged in to a real account:

| | RustCord |
| --- | --- |
| Processes | **1** (plus WebView2 only while you log in) |
| RAM, idle in the background | **~50 MB** working set, ~250 MB private |
| CPU, idle | **0.2–1 %** of one core |
| Account on screen after start | **~0.35 s** |
| Installer download | **~18 MB** |

The official app and Electron-based clients run a full Chromium browser with several processes.
Compare them yourself in Task Manager, or open RustCord's **Settings → Performance → Process Viewer**, which
shows what RustCord uses, live.

<a id="quick-start"></a>
## 🛠️ Quick Start (build from source)

RustCord builds on Windows with Rust 1.98 or newer and the MSVC toolchain (Rust's default there).

### Step 1 — Install the tools

Once, in PowerShell:

```powershell
winget install -e --id Rustlang.Rustup
winget install -e --id Git.Git
winget install -e --id Kitware.CMake
winget install -e --id LLVM.LLVM
winget install -e --id NASM.NASM
winget install -e --id Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

- [Rust](https://rustup.rs). Already have it? Run `rustup update`.
- [Git](https://git-scm.com), to get the code.
- [CMake](https://cmake.org), which builds Opus, the voice codec, and BoringSSL. The copy that
  comes with the Build Tools isn't enough: the build only finds the one in a full Visual Studio.
- [LLVM](https://llvm.org) and [NASM](https://nasm.us), for BoringSSL: the TLS library that
  RustCord's connection to Discord is made with, so that it looks like the browser it names. LLVM
  gives its Rust bindings (libclang), NASM its assembly.
- The [Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
  with the "Desktop development with C++" workload: Rust links with them, and they compile Opus
  and OpenH264. Visual Studio with that workload works too.

NASM's installer doesn't add it to PATH, so add it (it installs for your user, in
`%LOCALAPPDATA%\bin\NASM`; older versions in `%ProgramFiles%\NASM`):

```powershell
[Environment]::SetEnvironmentVariable("Path", [Environment]::GetEnvironmentVariable("Path", "User") + ";$env:LOCALAPPDATA\bin\NASM", "User")
```

Then open a new terminal, so it finds them. These should all answer:

```powershell
cargo --version
cmake --version
nasm -v
```

NASM also gives OpenH264, the software video codec for Go Live and cameras, its fast assembly.

### Step 2 — Get the code and run it

```powershell
git clone https://github.com/VRonGitHub/RustCord.git
cd RustCord
cargo run --release -- --demo   # demo with simulated servers, no account needed
cargo run --release             # log in with your Discord account
```

The first build compiles about 490 crates: 7 minutes on a 6-core Intel i5-8400, and about 2 GB
in `target`. Later ones only rebuild what changed. The program ends up in
`target\release\rustcord.exe`, which you can run directly from then on.

### Step 3 — Build the installer (optional)

`build-installer.cmd` builds everything in release mode and writes
`dist\RustCordSetup-<version>.exe` with its `.sha256`:

```powershell
.\build-installer.cmd
```

<details>
<summary><b>Building on Linux</b></summary>

Install Rust with [rustup](https://rustup.rs) (distributions' own Rust packages are often older
than 1.98), Git and the development libraries:

```sh
# Ubuntu 22.04+ / Debian 12+
sudo apt install build-essential pkg-config cmake nasm clang libclang-dev libwebkit2gtk-4.1-dev libgtk-3-dev \
  libasound2-dev libdbus-1-dev libxdo-dev libpulse-dev libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev
# Fedora
sudo dnf install gcc gcc-c++ pkgconf-pkg-config cmake nasm clang-devel webkit2gtk4.1-devel gtk3-devel \
  alsa-lib-devel dbus-devel libxdo-devel pulseaudio-libs-devel gstreamer1-devel gstreamer1-plugins-base-devel
# Arch
sudo pacman -S --needed base-devel cmake nasm clang webkit2gtk-4.1 gtk3 alsa-lib dbus xdotool libpulse \
  gstreamer gst-plugins-base
```

Then build it, and pack it if you like:

```sh
cargo run --release -- --demo         # try it straight away
cargo build --release                 # the program: target/release/rustcord
sh packaging/linux/package.sh         # dist/RustCord-<version>-linux-x86_64.tar.gz
```

`.github/workflows/linux.yml` is the exact recipe GitHub uses for the releases, on Ubuntu 22.04.

</details>

<details>
<summary><b>Building on macOS</b></summary>

Install Rust with [rustup](https://rustup.rs), Git, the Xcode Command Line Tools and CMake (on
an Intel Mac optionally NASM too, for OpenH264's fast assembly):

```sh
xcode-select --install
brew install cmake
brew install nasm   # optional, Intel Macs only
```

Then build it:

```sh
cargo run --release -- --demo         # try it straight away
cargo build --release                 # the program: target/release/rustcord
```

`packaging/macos/package.sh` turns an Apple Silicon and an Intel build into
`dist/RustCord-<version>-macos-universal.dmg`; `.github/workflows/macos.yml` is the exact recipe
GitHub uses for the releases, and starts the app on a Mac to check it.

</details>

<details>
<summary><b>Good to know</b></summary>

- `cargo test --workspace` runs about 500 unit tests.
- `cargo run` and `cargo build` at the root are about RustCord itself; the Windows installer is
  built only by `build-installer.cmd` (or `-p rustcord-setup`).
- A build from source has no RustCord badge registry unless you give it one: set
  `RUSTCORD_REGISTRY_URL` to its address before building (`server/README.md` explains how to run
  your own). Everything else works the same.
- Debug builds (`cargo run` without `--release`) work but are slower, and they enable the
  developer switches (`RUSTCORD_DEV_*`, `RUSTCORD_DUMP_*`); release builds compile those out
  unless you pass `--features dev-hooks`.

</details>

<a id="build-problems"></a>
<details>
<summary><b>If the build fails</b></summary>

- **"is `cmake` not installed?"**: CMake is missing, or the terminal was open before it was
  installed. Install it (step 1) and open a new terminal.
- **"linker `link.exe` not found"**: the Build Tools are missing the "Desktop development with
  C++" workload. Add it in the Visual Studio Installer (**Modify**).
- **A package "requires rustc 1.98"** (or newer): your Rust is older. Run `rustup update`.
- **btls-sys: "Unable to find libclang"** or **"No CMAKE_ASM_NASM_COMPILER could be found"**:
  LLVM or NASM is missing (step 1), or the terminal was open before they were installed. On
  Windows, NASM must be on PATH (step 1's last line); `LIBCLANG_PATH` can point at LLVM's `bin`
  folder if it lives somewhere else.
- **Windows, with a `-gnu` toolchain** (`rustup show` lists `x86_64-pc-windows-gnu`): RustCord is
  built with MSVC. `rustup default stable-msvc` switches to it.
- **Linux, "The system library `…` required by crate `…` was not found"**: one of the development
  libraries above is missing; the message names it (`webkit2gtk-4.1`, `gtk+-3.0`, `alsa`…).
- **NASM installed after a first build**: OpenH264 isn't rebuilt by itself. Run
  `cargo clean --release -p openh264-sys2` once.
- **Out of disk space**: the build fills `target` (about 2 GB for a release build; debug builds and tests add their own). `cargo clean`
  empties it.

Still stuck? [Report it](https://github.com/VRonGitHub/RustCord/issues/new?template=bug_report.yml)
(area "Building from source") with the end of the build's output.

</details>

<a id="features"></a>
## 📋 Features

<details open>
<summary><b>💬 Chat</b></summary>

- Live messages with resume and reconnect; history loads as you scroll up and keeps your place
- Sending, replies (with a ping toggle), editing (↑ edits your last message), deleting, typing indicators
- Discord markdown: bold, italics, underline, strike, spoilers, quotes, lists, headings, subtext,
  masked links, mentions, custom emoji, `<t:…>` timestamps, and code blocks highlighted in
  Discord's colours (Rust, JS/TS, Python, the C family, Lua, shell, SQL, JSON/YAML/TOML, CSS, diff, HTML)
- Images, files, embeds, stickers, forwarded messages, polls, and an audio player for attachments
- Emoji (Twemoji, jumbo emoji), reactions, and emoji, GIF and sticker pickers
- Uploads by button, drag and drop or paste (screenshots, copied pictures and files)
- Discord's message menu and hover toolbar, the red NEW line and the "new messages since…" bar
- Forum channels, threads and the Threads list

</details>

<details>
<summary><b>🏠 Servers, DMs and friends</b></summary>

- Servers with folders, categories and per-channel permission checks, so hidden channels stay hidden
- DMs and group DMs, unread state and mention badges synced with Discord
- Friends page (online, all, pending, blocked), quick switcher, invites, muting and notification levels
- Remembers where you were in every server and chat, also after a restart
- Desktop notifications, and a tray icon: closing the window leaves RustCord running there, as in
  Discord (System → General → Minimize RustCord to System Tray)
- Opens on the monitor, at the place and size it was closed at (Windows)

</details>

<details>
<summary><b>🎙️ Voice and video</b></summary>

- Voice channels and calls: mute, deafen, devices, volumes, Voice Isolation (noise suppression),
  echo cancellation (WebRTC's AEC3), ping stats and automatic rejoin
- Per-person volume (0–200 %) and local mute, plus server mute, deafen and disconnect with permissions
- Camera video in calls
- Go Live: share a screen or window at 720p, 1080p or source quality, 15–60 fps, with audio
  (Windows 10 version 2004 or newer, or Linux with PulseAudio or PipeWire); watch other people's
  streams, up to four at once, each playing in its tile, or one on the stage with the call below it
- Soundboard: every server's sounds and Discord's, and you hear the ones others play
- End-to-end encrypted calls (Discord's DAVE protocol)

</details>

<details>
<summary><b>👤 Profiles and presence</b></summary>

- Profile cards and full profiles: banners, badges, pronouns, bios, roles, mutual friends and servers, connections
- Names in role colours, role icons, server tags, avatar decorations, nameplates
- Statuses, custom statuses and activities; set your own from the account menu
- Rich Presence: games that support Discord's RPC show up as your activity
- Spotify: see what friends are playing, a Spotify controller and Listen Along

</details>

<details>
<summary><b>🎨 Look and feel</b></summary>

- Discord's Dark, Ash and Onyx themes, your account's Nitro client theme and every Nitro gradient preset
- Discord's font (gg sans), icons and layout sizes, including a resizable sidebar
- Vencord and BetterDiscord themes through [Rencord](#rencord)

</details>

Not yet: Activities, and bookmarks, reminders and apps (no public API for them).

<a id="rencord"></a>
## 🧩 Rencord

Rencord is RustCord's own client-mod system, inspired by Vencord. Vencord plugins patch Discord's
web code, which RustCord doesn't have, so they can't run as they are. Rencord gives plugins
native hooks at the same points instead, and popular plugins are ported to them by hand.

| Plugin | Vencord equivalent | What it does |
| --- | --- | --- |
| MessageLogger | MessageLogger | Keeps deleted messages (red text or overlay) and shows edit history. Ignore lists for users, channels and servers. |
| ClearURLs | ClearURLs | Strips tracking parameters (`utm_*`, `fbclid`, `si`, Amazon `/ref=`, …) from links before they're sent. Custom rules supported. |
| MessageSelect | (none) | Hold Ctrl + Shift to select several messages at once. |
| SilentTyping | SilentTyping | Others don't see "is typing…" from you. |
| NoReplyMention | NoReplyMention | Replies start with "@" off, so they don't ping the author unless you turn it on. Ignore list for channels. |
| TextReplace | TextReplace | Your own `find => replace` rules, run on your messages before they're sent (and edits, if you like). |
| SendTimestamps | SendTimestamps | Write `HH:MM` in a message and it becomes a live Discord timestamp for today, or tomorrow if the time has passed. |
| MemberCount | MemberCount | How many people a server has, and how many are online, in its server-list tooltip and at the top of the member list. |
| PlatformIndicators | PlatformIndicators | Which devices people are on (desktop, mobile, web or console), beside their names in the member list, DMs and chat. |
| AnonymiseFileNames | AnonymiseFileNames | Files you upload get a new name (random letters, one you choose, or the time), keeping the extension and spoiler mark. |
| Unindent | Unindent | Code blocks you send or edit lose the indentation every line shares. |
| ReverseImageSearch | ReverseImageSearch | "Reverse Image Search" in a picture's message menu opens it in Google Lens, Yandex, TinEye, Bing, SauceNAO or IQDB. |
| Translate | Translate | "Translate" in a message's menu opens its text in Google Translate, in your language. RustCord itself sends nothing. |
| SilentMessageToggle | SilentMessageToggle | While it's on, your messages go out silently, like `@silent`. |
| ReadAllNotificationsButton | ReadAllNotificationsButton | "Read All" under Home marks every server as read. |
| ShowMeYourName | ShowMeYourName | Usernames beside (or instead of) nicknames in chat. |
| TypingIndicator | TypingIndicator | Dots after a channel's name while someone types in it; who, in the tooltip. |
| CallTimer | CallTimer | "Connected for 1:02:03" in the Voice Connected panel. |
| Dock | (none) | The server list magnifies under the pointer like macOS's Dock, in any UI theme (the macOS UI theme has it on already). |
| AlwaysTrust | AlwaysTrust | Links to other sites open without the "Leaving RustCord" prompt. Off unless you switch it on. |
| NoBlockedMessages | NoBlockedMessages | Messages from people you've blocked (and, if you like, ignored) aren't shown, and don't count as missed. |
| BetterNsfwTag | (none) | An NSFW badge after the name of age-restricted channels. |
| GameActivityToggle | GameActivityToggle | A button beside Mute and Deafen that turns "Share my activity" on and off. |
| BetterFolders | BetterFolders | An open folder's servers get a column of their own beside the server list, plus rules for when folders open and close. |
| NoPendingCount | NoPendingCount | No count badges for incoming friend requests and message requests (each can be kept). |
| WhoReacted | WhoReacted | Avatars of who reacted beside each reaction's count, once you've hovered it (RustCord asks Discord no more than Discord web does). |
| MoreQuickReactions | MoreQuickReactions | More frequently used emoji in a message's hover bar than Discord's 3 (5 by default, up to 10). |
| ReplyTimestamp | ReplyTimestamp | When the replied-to message was sent, at the start of a reply's preview line (the full date in its tooltip). |
| PreviewMessage | PreviewMessage | An eye in the message box shows what you've written (and its pictures) as a message only you can see. Nothing is sent. |
| BiggerStreamPreview | BiggerStreamPreview | A bigger picture in the "Streaming Now" card (you pick the size), and "View Stream Preview" in a streamer's menu opens it at full size. |
| NoTrack | NoTrack | RustCord sends no tracking anyway. This also answers Discord's login page's tracking requests (analytics, metrics, Sentry) on your PC instead of failing them. |
| CrashHandler | CrashHandler | If drawing the window crashes, RustCord closes its menus and dialogs, goes to Direct Messages (optional) and carries on instead of closing. A crash that comes straight back still closes it. |
| ShowHiddenChannels | ShowHiddenChannels | Channels you can't see stay in the channel list with a lock; opening one shows what's known of it (who's in a voice channel, and who may see it where Discord still says) instead of its messages. |
| PermissionsViewer | PermissionsViewer | "View Permissions" in a member's, a channel's and a server's menu, the server header and a member's roles in their profile: what someone may do there, and which roles or channel overrides let them. |
| ServerInfo | ServerInfo | "Server Info" in a server's menu and header: its owner, age, boosts, member, channel, role and emoji counts, verification level and features, and which of your friends, blocked and ignored users are in it. |
| NoTypingAnimation | NoTypingAnimation | The "… is typing…" dots stand still instead of bouncing, so the window doesn't keep redrawing while someone types. |
| CharacterCounter | CharacterCounter | How many characters the message you're writing has, out of Discord's limit, under the message box (amber near the limit, red close to it). |
| ImageLink | ImageLink | A message that's only a link to a picture or GIF still shows the link above it (Discord hides it). |
| QuickMention | QuickMention | An "@" in a message's hover bar adds a mention of its author to the message box. |
| DontRoundMyTimestamps | DontRoundMyTimestamps | Relative times count down to whole units, so 7.6 years shows "7 years ago", not "8 years ago". |
| RevealAllSpoilers | RevealAllSpoilers | Ctrl + click on a spoiler reveals every spoiler in its message; Ctrl + Shift + click, every spoiler in the chat. |
| MessageClickActions | MessageClickActions | Hold Backspace and click a message to delete it (yours, or anyone's where you have Manage Messages); double-click one to edit it (yours) or reply to it. |
| QuickReply | QuickReply | Ctrl + Up / Down replies to the message before / after the one you're replying to, and Ctrl + Shift + Up / Down edits your messages the same way (past the newest, it stops). |
| ImageFilename | ImageFilename | A picture's file name (or, if you like, its whole link) in its tooltip. |
| BlurNSFW | BlurNSFW | Pictures and videos in age-restricted channels (or everywhere, if you like) stay blurred until you hover over them. |
| CopyFileContents | CopyFileContents | A copy button on text file attachments (up to 1 MB) puts what's in them on the clipboard. |
| FixImagesQuality | FixImagesQuality | Pictures in chat load losslessly and as sharp as a scaled screen can show them (up to their original resolution). |
| HideMedia | HideMedia | "Hide Media" in a message's menu hides its attachments and embeds on your PC until you choose "Show Media" (or RustCord restarts). |
| AlwaysAnimate | AlwaysAnimate | Animated avatars and avatar decorations play all the time, not only on hover (still never with Reduced Motion on or while RustCord isn't focused). |
| OnePingPerDM | OnePingPerDM | Several messages in an unread direct message play the message sound once; reading it resets that. @mentions and @everyone can still play every time. |
| VoiceChatDoubleClick | VoiceChatDoubleClick | Voice channels join on a double click instead of a single one (the one you're in still opens on a single click). |
| VcNarrator | VcNarrator | Your system's text-to-speech says when someone joins or leaves your voice channel (your own words, if you like). Quiet in channels of more than 25 people. |
| VolumeBooster | VolumeBooster | "User Volume" and "Stream Volume" go past 200 % (to 400 % by default, up to 1000 %). |
| CopyUserURLs | CopyUserURLs | "Copy User URL" in a member's and a friend's menu copies their profile link. |
| ForceOwnerCrown | ForceOwnerCrown | The owner's crown in the member list even where Discord leaves it out (a hoisted role with Administrator). |
| AlwaysExpandRoles | AlwaysExpandRoles | A profile card lists all of someone's roles instead of three and "+N". |
| ViewIcons | ViewIcons | Profile banners open full size when clicked; "View Avatar" in a member's menu and "View Icon" / "View Banner" in a server's (you pick the size). |
| ShowConnections | ShowConnections | Someone's connected accounts in their profile popout, as in their full profile. |
| MutualGroupDMs | MutualGroupDMs | A "Mutual Groups" tab in someone's full profile: the group DMs you're both in. |
| TypingTweaks | TypingTweaks | Avatars and role colours in "… is typing…", and names instead of "Several people are typing…". |
| PlainFolderIcon | PlainFolderIcon | A closed server folder shows a folder in its colour instead of its servers' small icons. |
| ServerListIndicators | ServerListIndicators | How many friends are online and how many servers you're in, under Home in the server list. |
| RoleColorEverywhere | RoleColorEverywhere | People's top role colour on their @mentions and their names in voice channels, and each role's colour on its member list heading (each can be turned off). |
| MentionAvatars | MentionAvatars | People's avatars inside their @mentions in chat. |
| UserVoiceShow | UserVoiceShow | A speaker beside the names of people in a voice channel, in the member list and on their messages: hover it for the channel, click it on a message to open it. |
| CopyEmojiMarkdown | CopyEmojiMarkdown | Right-click a custom emoji in a message for "Copy Emoji Markdown" (`<:name:id>`) in the message menu. |
| CustomIdle | CustomIdle | How many minutes away before you show as Idle (Discord's 10), or never. |
| IgnoreActivities | IgnoreActivities | Games, Rich Presence or Spotify you pick (by type, application ID or name) stay off your status. RustCord still detects them. |
| StreamerModeOnStream | StreamerModeOnStream | Streamer Mode turns on when you go live in a call and off when your stream ends. |
| BetterSessions | BetterSessions | The exact time each logged-in device was last used, under Settings → My Account. |
| ClientTheme | ClientTheme | Tints RustCord with any colour you pick, the way Discord's colour themes do (a light colour gives a light theme). Nothing is saved to your account. |
| ReplaceGoogleSearch | ReplaceGoogleSearch | "Search with …" in the message box's right-click menu opens the selected text on the search engine you pick (DuckDuckGo, Brave, Wikipedia, your own…). RustCord itself sends nothing. |
| SpotifyShareCommands | SpotifyShareCommands | `/track`, `/album` and `/artist` send a link to what you're listening to on Spotify (on any of your devices). |
| SortFriendRequests | SortFriendRequests | Pending lists the newest friend requests first, and can show when each arrived. |
| OverrideForumDefaults | OverrideForumDefaults | Forums open in the layout (List or Gallery) and sort order you pick instead of the server's; a forum's own Sort & View choice still wins. |
| ColorSighted | ColorSighted | Status dots are plain dots again, without the shapes Discord adds for colour blindness (Idle's crescent, Do Not Disturb's bar, Offline's hole). |
| BetterRoleDot | BetterRoleDot | Clicking the role dot beside a name (Accessibility → Role Colours) copies the role's colour, and names can keep their colour beside the dot. Optionally the dots on a profile's roles copy too. |
| BetterRoleContext | BetterRoleContext | Right-clicking a role in a profile offers Copy colour, Edit Role (where you may manage roles) and View Role Icon. |
| RelationshipNotifier | RelationshipNotifier | A notice (and, while RustCord isn't in front, a desktop notification) when a friend removes you, a friend request to you is withdrawn, or a server or group removes you. Removals you make aren't reported. |
| AccountPanelServerProfile | AccountPanelServerProfile | Right-clicking your account panel (bottom left) shows your profile as the open server sees it; it can take the left click instead. |
| ImplicitRelationships | ImplicitRelationships | An Implicit tab on the Friends page: people Discord reckons you talk to (its user affinities) who aren't on your friend list, closest first. |
| ValidUser | ValidUser | Hovering an "@unknown-user" mention asks Discord for that person's profile (as hovering a name does ahead of a click), then shows their name and opens their profile. |
| DirectFileDownload | DirectFileDownload | Clicking a file attachment's name asks where to save it and downloads it there, instead of opening it in the browser. |
| VoiceDownload | VoiceDownload | A download button beside each voice message, which asks where to save it. |
| CustomCommands | CustomCommands | Your own `name => text` commands, listed with the built-in ones when a message starts with "/"; picking one puts its text in the message box. |
| MessageLinkEmbeds | MessageLinkEmbeds | A link to another message shows a preview of it (author, text, attachments; click where and when to jump there), for messages RustCord has already loaded: like Discord, it doesn't ask for one just to preview a link. Server, channel or user IDs can be blacklisted or whitelisted. |
| FullSearchContext | FullSearchContext | Right-clicking a search result opens the message's menu. For a channel RustCord hasn't loaded, it offers what works from the message alone (copy, pin, delete). |
| ShikiCodeblocks | ShikiCodeblocks | Code blocks in VS Code's Dark+ or Light+ colours (RustCord's own highlighter, no JavaScript), with the language's name above the code, a Copy button and a background opacity setting. |
| PictureInPicture | PictureInPicture | A button in a video's controls moves it into a small window over everything, which you can drag and which keeps playing as you move between channels. |
| BetterGifPicker | BetterGifPicker | The GIF picker opens on your Favourites instead of its home page. |
| GifPaste | GifPaste | Picking a GIF puts its link in the message box instead of sending it at once. |
| FavoriteEmojiFirst | FavoriteEmojiFirst | Your favourite emoji come first in the ":name" suggestions in the message box. |
| NoServerEmojis | NoServerEmojis | The ":name" suggestions in the message box leave out server emoji (or all but this server's). The emoji picker still has them. |
| IrcColors | IrcColors | Everyone's name gets a colour of its own, worked out from their user ID (the same colours as Vencord's), in chat and optionally the member list. |
| MessageLatency | MessageLatency | A clock after the time of a message that took a few seconds or more to send (worked out from its nonce), with the delay in its tooltip. |
| ViewRaw | ViewRaw | "View Raw" in a message's menu shows its text as written and its data as JSON, each with a copy button. |
| BetterUploadButton | BetterUploadButton | A click on the message box's "+" picks files to upload straight away; a right-click opens its menu. |
| UserMessagesPronouns | UserMessagesPronouns | People's pronouns after their name on their messages, once RustCord has their profile (it asks Discord for none just for this). |
| AutoDNDWhilePlaying | AutoDNDWhilePlaying | Risky (off by default): while game detection finds a game running, your status changes to Do Not Disturb (or the one you pick) and back when it closes. |
| PauseInvitesForever | PauseInvitesForever | Risky (off by default): "Pause Indefinitely" in a server's Security Actions pauses its invites with no end date (Discord's web client stops at 24 hours). |
| NewGuildSettings | NewGuildSettings | Risky (off by default): a server you join from RustCord gets the notification settings you pick (muted, @everyone and role mentions suppressed, Show All Channels…) in one request; "Apply NewGuildSettings" in a server's menu does it for any server. |
| SpotifyCrack | SpotifyCrack | Risky (off by default): can keep "Listening to Spotify" in your status while you're idle, which Discord's clients (and RustCord) remove. RustCord never auto-pauses Spotify in voice. Vencord's free listen-along isn't included, since it fakes Spotify Premium. |
| Experiments | Experiments | Risky (off by default): a read-only Experiments page (Settings → RustCord) listing the Discord experiments READY assigns your account (by hash) and your bucket in each. Nothing that pretends to be Discord staff. |
| PermissionFreeWill | PermissionFreeWill | Risky (off by default): saves channel permission changes that would lock you out of the channel (no View Channel or Manage Permissions left), which RustCord, like Discord's web client, otherwise refuses. |
| FakeProfileThemes | FakeProfileThemes | Risky (off by default): profiles take the colours hidden in their bio as invisible text (Vencord's 3y3), and Profile Theme in the profile editor can write your colours into your bio (with "Write Colours into Bio", saved with your profile), no Nitro needed. |
| FakeNitro | FakeNitro | Risky (off by default): emoji and stickers you can't use without Nitro (or without permission) can be picked and go out as links to their pictures (size and masked-link text configurable; APNG stickers as their still picture), and Go Live offers Nitro's resolutions and frame rates. |
| UnsuppressEmbeds | UnsuppressEmbeds | "Unsuppress Embeds" (or "Suppress Embeds") in the message menu, on your own messages or where you may manage messages. Discord's own client never unsuppresses. |
| ValidReply | ValidReply | Hovering a reply's "Original message was deleted" asks Discord for that one message (once, which Discord doesn't) and shows it if it's still there. |
| StickerPaste | StickerPaste | Picking a sticker puts it in the message box (up to three; click one to take it out), and it's sent with your next message. |
| AddAttachments | AddAttachments | "+ Add files" under the edit box adds new files to a message you're editing; they're uploaded with the edit and its attachments stay (Discord's own client can't do this). |
| ShowTimeoutDuration | ShowTimeoutDuration | A timeout icon after the names of people timed out in a server, with how long is left beside it or in its tooltip (from the member objects Discord already sends). |
| JumpToTop | JumpToTop | "Jump to first message" in a channel's or DM's menu opens it at its very first message; newer pages load as you scroll down, and Jump To Present goes back. |
| UnlockedAvatarZoom | UnlockedAvatarZoom | The Edit Image dialog for a new avatar or banner zooms further in than Discord's 2× (4× unless you choose). |
| SuperReactionTweaks | SuperReactionTweaks | The reaction picker starts on Super Reaction, and up to 20 (or any number of) super reaction bursts play at once. |
| BetterGifAltText | BetterGifAltText | Screen readers name a GIF by its tags or file name ("cat dance GIF") instead of just "GIF". |
| oneko | oneko | A cat that chases the pointer around the window, and naps or scratches when it catches it (oneko.js' sprites, downloaded once). |
| petpet | petpet | `/petpet` makes a head-pat GIF of a picture (a file, a link, or someone's avatar) and adds it to your message as an upload. Delay and size can be set. |
| ExpressionManager | ExpressionManager | Right-clicking a custom emoji or a sticker (in a message or the picker) offers Clone, which copies it into a server where you may create expressions, plus Copy and Save. Rename and Delete for those of servers you manage, and Copy / Open Sticker Link, can be turned off. |
| VoiceMessages | VoiceMessages | "Send Voice Message" in the message box's "+" menu records from your microphone (or takes an audio file), lets you play it back with its waveform, and sends it as a voice message, the way Discord's phone app does. Optional noise suppression. |
| OpenInApp | OpenInApp | Spotify, Steam, Epic Games, Tidal and Apple Music links open in their apps (each can be turned off); RustCord hands the system only those apps' link schemes. Short links still open in the browser. |
| SecretRingToneEnabler | SecretRingToneEnabler | Incoming calls always ring with one of Discord's secret ringtones (or only the Snow Halation theme). Each is fetched once from Discord's asset host and kept. |
| CustomRPC | CustomRPC | A Rich Presence of your own (name, details, state, pictures by asset key or URL, timestamps, buttons, party, type) in your status, sent like a game's. Picture URLs go to Discord to become external assets, as for games. |
| FixSpotifyEmbeds | FixSpotifyEmbeds | Spotify's embedded player plays at the volume you choose (10 % unless you change it) instead of full blast. |
| BetterYouTubeEmbeds | BetterYouTubeEmbeds | YouTube's embedded player without ads, and videos blocked from playing in Discord (for example by UMG) played through YouTube's privacy-enhanced embed host (youtube-nocookie.com). |
| FriendInvites | FriendInvites | `/create friend invite`, `/view friend invites` and `/revoke friend invites` through Discord's friend invite endpoints; the answer is shown to you only, with a copy button. |
| GreetStickerPicker | GreetStickerPicker | Right-click "Wave to …" in a new DM to pick any of Discord's greet stickers, sent as a greeting or (Greet mode: Normal Message) as a sticker message. |
| ShowHiddenThings | ShowHiddenThings | A member's timeout (from the member objects Discord sends everyone) on the member list and their messages, and a server's paused invites, discovery, onboarding and Community in Server Info (with ServerInfo on). |
| EditUsers | EditUsers | "Edit User" in a member's menu: a name, avatar and banner of your choosing for someone, shown on this computer only, and their nicknames ignored if you like. |
| USRBG | USRBG | Banners from USRBG's database on profiles without one (or instead of theirs, if you pick). Downloads USRBG's list once when switched on. |
| Dearrow | Dearrow | YouTube embeds show the titles and thumbnails DeArrow's community voted for, with a "DeArrow: on/off" button under the embed to see the original. Each video is looked up once a session. |
| XSOverlay | XSOverlay | The notifications RustCord would give you (DMs, mentions, incoming calls; per kind, bots off by default) also go to XSOverlay on this PC, for reading in VR. |
| MusicRichPresence | MusicRichPresence | What you're scrobbling on Last.fm (with your API key, kept in the OS credential store) or ListenBrainz (or a self-hosted instance) shows as an activity in your presence. Last.fm without a key isn't supported (Vencord reads Last.fm's web page then). |
| ReviewDB | ReviewDB | "User Reviews" on profiles from ReviewDB: read them, write one, delete your own and report others'. Writing needs ReviewDB's token: "Authorise with ReviewDB" opens Discord's authorisation page in your browser, and you paste the token ReviewDB shows into the plugin's settings (kept in the OS credential store). |
| Decor | Decor | Custom avatar decorations from Decor on everyone who has one. Your own profile gets a Decor picker (your decorations and the presets) once you paste Decor's token from its browser authorisation; making new decorations isn't supported. |

Plugins are switched on and configured in **⚙ → Rencord Plugins**. A plugin that crashes is
turned off instead of taking RustCord down.

**Themes:** ⚙ → **Themes** takes a Vencord/BetterDiscord theme URL or a local `.css` file, plus
QuickCSS. Rencord resolves the theme's CSS variables and maps its colours onto RustCord. The font
a theme names (`font-family` on `*`, `body` or `:root`, or `--font-primary` / `--font-code`) is
used when it's installed on the PC; layout rules and background images don't carry over.

<details>
<summary><b>Writing a plugin</b></summary>

Implement `rencord::Plugin` in `crates/rencord/src/plugins/` and register it in
`plugins::builtin()`. Every hook has a no-op default:

```rust
pub struct NoReplyMention;

impl Plugin for NoReplyMention {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "NoReplyMention",
            name: "NoReplyMention",
            description: "Don't ping people when replying.",
            authors: &["you"],
            vencord_equivalent: Some("NoReplyMention"),
            default_enabled: false,
        }
    }

    fn before_send(&mut self, _cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        if msg.message_reference.is_some() {
            msg.allowed_mentions = Some(AllowedMentions {
                parse: vec!["users".into(), "roles".into(), "everyone".into()],
                replied_user: false,
            });
        }
        true // return false to cancel sending
    }
}
```

Hooks: `before_send`, `before_edit`, `message_create`, `message_update`, `message_delete`,
`typing`, `message_actions` / `run_message_action` (context menu), `start` and `stop`. Settings
are declared with `SettingDef::{bool, text, select}` and RustCord draws their UI.

</details>

<a id="privacy"></a>
## 🔒 Privacy and security

- **Logging in** happens on Discord's own login page (password, 2FA, captcha, QR code, passkey),
  shown in an embedded browser (WebView2 on Windows, WebKitGTK on Linux, WebKit on macOS) and
  closed as soon as you're in. RustCord only receives the session token, keeps it in Windows
  Credential Manager, your Linux desktop's keyring or the macOS Keychain, and only ever sends it
  to discord.com.
- **No telemetry:** RustCord sends none and doesn't call Discord's tracking endpoints.
- **Blending in:** it presents itself to Discord as Discord's own web client, and paces its
  requests like it, because clients that stand out risk being flagged by Discord's anti-spam.
  That includes your PC's language and time zone, which Discord's login page sends anyway: a
  login that changes them a second after sign-in is one Discord ends.
- **Local data:** so your account opens instantly, a snapshot of it (servers, channels, DMs,
  friends, read states; never the token) and the newest messages of recently opened channels
  are kept in `%LOCALAPPDATA%\RustCord`, encrypted for your Windows account, and deleted when
  you log out. On Linux they're in `~/.cache/rustcord`, on macOS in
  `~/Library/Caches/dev.RustCord.RustCord`, in a folder only your user can open, but not
  encrypted there yet.

<details>
<summary><b>Everything RustCord connects to</b></summary>

- discord.com and Discord's CDN
- jsDelivr, for the Twemoji images (it sees your IP address and which emoji are drawn)
- the hosts of images, link previews and media players in messages (YouTube, Spotify, Twitch,
  Tenor and so on), as Discord's own client does, and hCaptcha when Discord asks for a captcha
- any theme URL you enter
- any avatar or banner URL you enter in Rencord's EditUsers (fetched like any picture, without your login)
- Spotify's Web API, for the Spotify controller and Listen Along, with the Spotify token
  Discord keeps for your connected account
- the RustCord registry, **only if you turn on** Settings → Data & Privacy → **Show that I use
  RustCord** (off by default). RustCord then says hello every few minutes with a SHA-256 of
  your user ID, which is what the RustCord badge is made from, and asks about the profiles you
  open in the same form. The registry stores no IDs, but anyone who already knows an ID can ask
  whether that person uses RustCord and when they were last seen.
- GitHub (api.github.com and its release downloads), for automatic updates: an installed
  RustCord (from the Windows installer, Linux's `install.sh`, or in Applications on a Mac) asks
  for the latest release a minute after it starts and every 6 hours, unless you turn them off in
  Settings → About. It sends nothing about you or your account.
- **Only while the Rencord plugin that needs it is on** (all are off by default), never with your
  Discord token:
  - usrbg.is-hardly.online (USRBG): its list of banners, downloaded once when the plugin starts,
    and the banner pictures (from the storage that list names) of profiles you open that have
    one. Nothing is sent about you.
  - sponsor.ajay.app and dearrow-thumb.ajay.app (DeArrow): the ID of each YouTube video whose
    embed is drawn (once a session per video), for its title, and its thumbnail picture.
  - XSOverlay on this PC (127.0.0.1, its WebSocket port 42070 or UDP 42069): each notification's
    title, text and the sender's avatar, so it shows in VR. Nothing leaves the PC.
  - ws.audioscrobbler.com (Last.fm) or api.listenbrainz.org (ListenBrainz, or the instance you
    enter), every 16 seconds: your scrobbler username (and, for Last.fm, your API key), to learn
    what you're playing. The album art's address goes to Discord, which fetches it, as for
    games' Rich Presence.
  - manti.vendicated.dev (ReviewDB): the ID of each profile you open (at most every 5 minutes
    per person), for its reviews; with the ReviewDB token you paste (never your Discord token),
    the reviews you write, delete or report, and once per start a request for your ReviewDB
    account (new reviews of you, people you blocked there).
  - decor.fieryflames.dev and ugc.decor.fieryflames.dev (Decor): the IDs of the people whose
    avatars are drawn (in batches, each at most every 4 hours), for their decorations, and the
    decoration pictures; with the Decor token you paste (never your Discord token), your
    decorations, the presets and the one you pick.
  - raw.githubusercontent.com (GitHub), once: oneko's sprite sheet (from adryd325/oneko.js) and
    petpet's ten hand frames (from VenPlugs/petpet), the files Vencord uses. They are kept in the
    cache folder, and GitHub gets nothing about you or your account. A `/petpet` link is
    downloaded from wherever it points, without your login.

</details>

<details>
<summary><b>💾 What the installer does</b></summary>

It installs for your Windows account only, without administrator rights, into
`%LOCALAPPDATA%\Programs\RustCord`, with a Start menu shortcut, an optional desktop shortcut and
an entry in **Settings → Apps → Installed apps**. A newer installer updates RustCord in place
and keeps your settings and login; it warns before replacing a newer version with an older one.

Its last page asks whether to **keep RustCord up to date automatically** (ticked by default; also
under **Settings → About**). An installed RustCord then looks for a new release on GitHub a minute
after it starts and every 6 hours, downloads its installer, checks it against the published
SHA-256 and installs it silently for the next start; a green **Update Ready!** button in the title
bar restarts into it.

Uninstalling removes the program, its shortcuts and its Installed apps entry. Your settings and
login stay unless you tick **Also delete my settings, cache and saved login**.

For scripts, these install and uninstall silently:

```powershell
RustCordSetup.exe /S [--dir <folder>] [--no-desktop] [--no-launch] [--auto-update | --no-auto-update]
rustcord-uninstall.exe /S [--delete-data]
```

</details>

<a id="architecture"></a>
## 🏗️ Architecture

| Folder | What's in it |
| --- | --- |
| `apps/rustcord` | The desktop app: UI (egui), account store, background network thread, demo mode |
| `apps/setup` | The Windows installer and uninstaller |
| `packaging/linux` | The Linux package: desktop entry, install script, packing script |
| `packaging/macos` | The macOS app bundle and .dmg, and the smoke test GitHub runs on it |
| `packaging/winget`, `bucket` | The winget manifests and the Scoop bucket, which `package-managers.yml` brings up to date for every release |
| `crates/discord` | Discord's data models, REST client with rate-limit pacing, gateway |
| `crates/voice` | Voice calls, camera and Go Live, with end-to-end encryption |
| `crates/rencord` | Plugin API, built-in plugins and the theme translator |
| `crates/vendor` | egui's window loop, renderer and text engine, patched so text looks as it does in Chrome and a frame that changes nothing isn't drawn |
| `server` | The optional registry behind the RustCord badge (a Cloudflare Worker) |

<a id="faq"></a>
## ❓ FAQ

<details>
<summary><b>Can I get banned for using RustCord?</b></summary>

Any third-party client is against Discord's Terms of Service, so it's possible. RustCord does
what it can to look like Discord's own web client: the same identity, the same request pacing
and no automation. It can't make guarantees, though.

</details>

<details>
<summary><b>Is my token safe?</b></summary>

You log in on Discord's own page. RustCord stores the token in Windows Credential Manager (on
Linux, your desktop's keyring; on macOS, the Keychain), sends
it only to discord.com, never writes it to its logs or cache, and has no server of its own that
ever sees it.

</details>

<details>
<summary><b>Does it run on macOS or Linux?</b></summary>

Both, as experimental builds (see [Downloads](#downloads)), macOS on Apple Silicon and Intel.
Everything but the camera, and on macOS Go Live screen sharing; on macOS also no video
attachments, desktop notifications or spell checking yet. On macOS the camera can be tried as an
experiment (Settings → Experimental → Cameras on macOS).

</details>

<details>
<summary><b>There's a black bar at the top and clicks land below the pointer</b></summary>

Some older graphics drivers (often Intel HD Graphics on Windows) draw a window without Windows'
frame in the wrong place. RustCord checks for this when it starts and switches to Windows' own
title bar by itself; you can also switch it in Settings → System → Use Windows' Title Bar.

</details>

<details>
<summary><b>Can I use my Vencord plugins?</b></summary>

Not directly. Vencord plugins patch Discord's web code, which RustCord doesn't have. Popular
ones are ported to [Rencord](#rencord) by hand, and Vencord/BetterDiscord themes work for colours.

</details>

<details>
<summary><b>Why does it look exactly like Discord?</b></summary>

That's the point: the same Discord you know, without the browser underneath. Sizes, colours,
icons and behaviour are taken from Discord's web client and rebuilt natively.

</details>

## 🤝 Contributing

Bug reports, ideas and pull requests are welcome: open an
[issue](https://github.com/VRonGitHub/RustCord/issues) to start. Before a pull request, please run:

```sh
cargo test --workspace
cargo clippy --workspace
```

By contributing you agree that your contribution is released under the project's licence.

Found a security problem? Please [report it privately](https://github.com/VRonGitHub/RustCord/security/advisories/new)
instead of opening an issue (see [SECURITY.md](SECURITY.md)).

## ⭐ Star History

<a href="https://star-history.com/#VRonGitHub/RustCord&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=VRonGitHub/RustCord&type=Date&theme=dark">
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=VRonGitHub/RustCord&type=Date">
    <img alt="Star history of RustCord" src="https://api.star-history.com/svg?repos=VRonGitHub/RustCord&type=Date">
  </picture>
</a>

## 📜 License

RustCord is released under the [PolyForm Noncommercial License 1.0.0](LICENSE):

- ✅ Use it, change it and share it for free, for anything noncommercial.
- ✅ Credit is required: every copy and every project built on RustCord's code must keep this line:
  `Required Notice: Copyright (c) 2026 VRonGitHub (https://github.com/VRonGitHub/RustCord)`
- ❌ No commercial use: you may not sell RustCord or a version of it, or use it to make money.

The voice crate (`crates/voice`) is adapted from an MIT-licensed project and stays under
MIT OR Apache-2.0 (see its [NOTICE](crates/voice/NOTICE.md)). Third-party code and assets keep
their own licences: see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Discord's name, logo,
artwork and fonts belong to Discord Inc. and its licensors and aren't covered by RustCord's licence.

<div align="center">
<sub>Made with 🦀 and Rust. Not affiliated with Discord Inc.</sub>
</div>
