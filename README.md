# Rattleboard

A split-flap message board for your Mac, PC or Linux desktop, or for any browser from a container on your home server. Rattleboard sits in your macOS menu bar or your Windows or Linux system tray. When a message arrives, the board flips into view (with the clatter, if you like) and then tucks away again. Pin it to the desktop, or run a spare computer full screen as a dedicated board.

Compose messages and sequences and send them to every board you own. Scripts can post to its built-in API, AI agents like Claude Code, Cursor and Codex can post to it as a tool call ([MCP](#agents-mcp)), and it can mirror another Rattleboard, or a [Vestaboard](https://www.vestaboard.com) if you have one.

[Rattleboard Web](#rattleboard-web-docker) runs the board in a container and shows it in any browser: a wall tablet, a TV, a Home Assistant dashboard.

Free and open source under the MIT license. Rattleboard for Android and Android TV is [on Google Play](https://play.google.com/store/apps/details?id=com.iokig.rattleboard), and for iPhone, iPad and Apple TV [on the App Store](https://apps.apple.com/app/rattleboard/id6824192040). Project page: [iokig.com/rattleboard](https://www.iokig.com/rattleboard).

Vestaboard is a trademark of Vestaboard, Inc. Rattleboard is not affiliated with or endorsed by Vestaboard.

<p align="center">
  <img src="docs/rattleboard-standard.gif" alt="Rattleboard Standard board (6 × 22) flipping between messages" width="760"><br>
  <sub>Standard (6 × 22)</sub>
</p>
<p align="center">
  <img src="docs/rattleboard-compact.gif" alt="Rattleboard Compact board (3 × 15) flipping between messages" width="560"><br>
  <sub>Compact (3 × 15)</sub>
</p>

## Features

- **Real split-flap motion.** The flaps spin through a full drum: blank, A–Z, 0–9, punctuation, then the colour chips, in black or white finish.
- **Or flip dots.** Turn the same board into 132 × 48 flip dots that sweep over with a patter, in one colour or many, with a moving clock and animated weather. See [Flip dots](#flip-dots).
- **Any message size.** By default the board shows each message at the size it was sent at, from 1 × 1 up to 12 × 40, and the pop-up or widget resizes to fit. Or fix it at Standard (6 × 22), Compact (3 × 15), Large (8 × 30) or a custom size. See [Board sizes](#board-sizes).
- **Transitions.** Messages can flip in all at once, or in a wave: by column, reverse column, from the edges to the centre, by row, diagonally or at random. See [Transitions](#transitions).
- **Flap sound.** Optional **Classic** and **Departure board** sounds, synthesized live while the flaps turn. It's off until you choose **Big changes only** (a new message taking over the board, but not a clock's minutes or a score) or **Every change**, **Quiet** or **Normal**, under **Settings → Behavior**.
- **Three ways to show it.**
  - **Pop-up:** a toast that flips into view in the corner of your choice whenever the message changes, then hides after a countdown. The countdown pauses while your pointer is over the board. Drag it toward another corner and it snaps there.
  - **Pinned widget:** stays on screen wherever you drop it, either on the desktop below your windows or above them. Rattleboard remembers its spot.
  - **Full screen:** the board fills a whole display, for a spare computer used as a board. See [Use a spare computer as a board](#use-a-spare-computer-as-a-board).
- **Any size.** Hover over the board and drag its corner handle, or use Settings → Display → Size. The size is remembered.
- **Any display.** With more than one display, pick the board's display in Settings → Display → Display, or just drag the board there. The pop-up, the pinned widget and full screen all stay on it. If it's unplugged, the board waits on the main display and goes back when it returns.
- **Local API or Cloud API.** Read the board directly over your Wi-Fi, or through `cloud.vestaboard.com` from anywhere.
- **Built-in API server.** Your own apps and scripts send Rattleboard messages over your network, and it also accepts the Vestaboard Local API request format. See [API server](#api-server).
- **Compose and Send.** Write a message as text or paint it tile by tile, preview it in flaps, then show it here or send it to a TV or computer running Rattleboard, or to a real Vestaboard: one board, a group of them, or all at once. See [Compose](#compose).
- **Works with AI agents.** Claude Code, opencode, Cursor, Codex, Gemini CLI, Claude Desktop and VS Code can post to the board as a tool call (MCP), for example when a long task finishes or they need your input. Set it up from Settings → Agents. See [Agents (MCP)](#agents-mcp).
- **Sequences.** Play several messages in turn, each held for a while once its flaps settle, once or on a loop.
- **Pair a phone.** Show a QR code that the Rattleboard phone app scans to add this board.
- **A screen saver** for macOS and Windows: your board, live, or the time and date when Rattleboard isn't running, with burn-in care for OLED screens. Install it from Settings. See [Screen saver](#screen-saver-macos-and-windows).
- **Respects Focus, Do Not Disturb and your meetings.** While a Focus (macOS) or Do Not Disturb (Windows, GNOME, KDE) is on, or you're in a call (Teams, a Slack huddle, Zoom, Meet) or presenting, the board keeps updating but holds its pop-ups and sound, then tells you how many messages came. You can also [pause pop-ups](#pausing-pop-ups) from the tray for an hour, two, or until you resume. See [Focus and Do Not Disturb](#focus-and-do-not-disturb).
- **Notification forwarding (Windows).** Put notifications from the apps you choose on a board. See [Notification forwarding](#notification-forwarding-windows).
- **Demo mode.** No board yet? It flips through sample messages so you can try everything.
- **Sources.** Left to itself, the board takes turns showing a clock, the weather, countdowns, news feeds, your calendar, a quote of the day or anything a plugin fetches, calmly, and it can drive your other boards too. See [Sources and plugins](#sources-and-plugins).
- **Follow other boards.** Keep your own rotation and still see what's sent to the kitchen Vestaboard or a friend's Rattleboard: it pops up here when it changes. Follow as many as you like. See [Following other boards](#following-other-boards).
- **Message history.** Shows recent changes. **Flip again** replays any of them here, **Send to** sends that exact layout to a saved board, and **Edit** opens it in Compose.

## Install

On macOS, install with [Homebrew](https://brew.sh):

```sh
brew tap slastrina/tap
brew trust --tap slastrina/tap   # Homebrew 7+ only loads casks from taps you trust
brew install --cask rattleboard
```

Or download the latest installer from [Releases](https://github.com/slastrina/rattleboard/releases).

| Platform | File | First launch |
| --- | --- | --- |
| macOS 11+ (Apple Silicon and Intel) | `Rattleboard_x.y.z_universal.dmg` | Signed and notarized; just open it |
| Windows 10/11 | `Rattleboard_x.y.z_x64-setup.exe` or `.msi` | If SmartScreen appears, choose **More info → Run anyway** |
| Linux x86_64 (Debian 12, Ubuntu 22.04+) | `Rattleboard_x.y.z_amd64.deb` | `sudo apt install ./Rattleboard_x.y.z_amd64.deb`; see [Linux](#linux) |
| Linux x86_64 (other distributions) | `Rattleboard_x.y.z_amd64.AppImage` | `chmod +x` it, then run it; see [Linux](#linux) |
| Raspberry Pi 4/5 and other arm64 Linux (64-bit Raspberry Pi OS Bookworm, Debian 12, Ubuntu 22.04+) | `Rattleboard_x.y.z_arm64.deb` or `Rattleboard_x.y.z_aarch64.AppImage` | `sudo apt install ./Rattleboard_x.y.z_arm64.deb`; see [Raspberry Pi](#raspberry-pi) |

For a server or a NAS, [Rattleboard Web](#rattleboard-web-docker) runs as a container: `docker run -p 7070:7070 -v rattleboard:/data slastrina/rattleboard-web`.

### Updates

Rattleboard checks GitHub for a newer release once a day. When there is one, **Update available** appears at the top of the menu-bar / tray menu; **Check for updates…** in the menu (and in **Settings → Behavior**) checks on demand. Either opens a window with what's new in every release since yours, and **Update and restart**: Rattleboard downloads the new version, checks its signature against the key built into the app, replaces itself and restarts. Nothing is downloaded until you choose it. A copy installed with Homebrew shows `brew upgrade --cask rattleboard` instead, and a Linux `.deb` links to the new installer (the AppImage updates itself). Turn **Check for updates automatically** off in **Settings → Behavior** to stop the daily check.

Releases carry a `latest.json` (each platform's bundle and signature) for the updater. Debug builds don't update themselves unless `RATTLEBOARD_UPDATE_TEST=1`, for trying it with a test key and a local `latest.json` (`npx tauri build --debug --bundles app --config <file setting plugins.updater>`); `RATTLEBOARD_UPDATE_FAKE_LATEST=9.9.9` makes the window show an update without one.

### Phones, tablets and TVs

Rattleboard for Android and Android TV is [on Google Play](https://play.google.com/store/apps/details?id=com.iokig.rattleboard), and for iPhone, iPad and Apple TV [on the App Store](https://apps.apple.com/app/rattleboard/id6824192040) (one purchase covers all three). Each is a one-off purchase with no subscription.

| Platform | Where | Setting it up |
| --- | --- | --- |
| iPhone and iPad (iOS 16+) | [App Store](https://apps.apple.com/app/rattleboard/id6824192040) | Install it, open it, and choose a board to show or send to. To pair with a Rattleboard, scan the QR code from its **Settings → API server → Pair a phone** (on a TV, from its menu). Add the home-screen widget to see the board at a glance |
| Apple TV (tvOS 16+) | [App Store](https://apps.apple.com/app/rattleboard/id6824192040), included with the iPhone and iPad purchase | Install it from the TV's App Store. It opens as a full-screen board with its own API server and Sources; pair your phone from its menu to send to it and set up its rotation |
| Android phones and tablets (Android 8+) | [Google Play](https://play.google.com/store/apps/details?id=com.iokig.rattleboard) | Install it, open it, and pair by scanning a board's QR code. Optional: notification forwarding, which sends the notifications of the apps you choose to a board |
| Android TV and Google TV (Android 8+) | [Google Play](https://play.google.com/store/apps/details?id=com.iokig.rattleboard) on the TV | Install it from the TV's Play Store. It opens as a full-screen board with its own API server and Sources; pair a phone from its menu, and use ◀ ▶ on the remote to skip to the next card |

## Connecting your board

The first launch opens a short setup:

- **Standalone board** (recommended). Needs nothing: this computer is the board. Setup asks what it should do: **Show sources** (a rotation of clocks, countdowns, weather, news and quotes; pick a few starters, change them later in **Settings → Sources**) and **Accept messages** (turns on the [API server](#api-server), shows the address, a `curl` example and the phone pairing code). In **Settings → Connection** this is **Read from: Virtual board**.
- **Mirror another board.** Mirror another Rattleboard on your Wi-Fi: a TV, desktop or phone. Setup lists the Rattleboards it finds on your network; you need the other board's address (for example `192.168.1.20:7070`) and its API key, from its **Settings → API server**. Rattleboard calls `GET http://<address>/local-api/message`.
  - This also works with a Vestaboard's Local API: enter its IP address (port 7000 is assumed) and the **Local API key** Vestaboard issues when you enable the Local API for your board.
- **Cloud.** For a Vestaboard through the cloud. Needs a **Cloud API token**; see [Vestaboard's API docs](https://docs.vestaboard.com) for how to get one. Rattleboard calls `GET https://cloud.vestaboard.com/`.
- **Demo.** Needs nothing.

You can change the source any time in **Settings → Connection**. A mirrored board takes the size of the board it reads.

## Give an old screen a second life

That old laptop in a drawer is a split-flap display. Computers, tablets and phones that are too slow for everyday use are still good at showing a board full screen. Running Rattleboard on one keeps a working screen in use instead of sending it to e-waste.

Prop one on a shelf, mount it by the front door, or plug an old mini PC into a spare monitor. Each one can be a board of its own, a mirror of another board, or part of a group you send to all at once.

| Device | Needs | Status |
| --- | --- | --- |
| Old Mac (MacBook, iMac, Mac mini) | macOS 11 or later | **Available now:** [Releases](https://github.com/slastrina/rattleboard/releases/latest) or Homebrew |
| Windows laptop, NUC or mini PC | Windows 10 or 11 | **Available now:** [Releases](https://github.com/slastrina/rattleboard/releases/latest) |
| Raspberry Pi 4 or 5 | 64-bit Raspberry Pi OS (Bookworm) with desktop | **Available now:** [Releases](https://github.com/slastrina/rattleboard/releases/latest); see [Raspberry Pi](#raspberry-pi) |
| Android phone, tablet, TV or TV box | Android 8 or later | **Available now:** [Google Play](https://play.google.com/store/apps/details?id=com.iokig.rattleboard) |
| Apple TV | tvOS 16 or later | **Available now:** [App Store](https://apps.apple.com/app/rattleboard/id6824192040) |
| iPhone or iPad | iOS 16 or later | **Available now:** [App Store](https://apps.apple.com/app/rattleboard/id6824192040) |

To set up a spare computer as a board, see [full screen](#use-a-spare-computer-as-a-board): turn on full screen, **Open in full screen at launch** and **Start Rattleboard when I log in**, and it comes back on its own after a restart.

### How they connect

**A board of its own.** The old device is the board. Scripts, smart-home automations and your phone send it messages over your network.

```mermaid
flowchart LR
  S["Scripts and apps<br/><small>curl · cron · CI</small>"] -->|HTTP API + key| L["Old laptop<br/><small>full screen</small>"]
  H["Home Assistant<br/><small>doorbell · weather</small>"] -->|HTTP API + key| L
  P["Your phone<br/><small>Compose · paired by QR</small>"] -->|HTTP API + key| L
```

**A mirror.** Every screen shows the same board. Mirror a Rattleboard on your Wi-Fi, or a Vestaboard through its Local or Cloud API.

```mermaid
flowchart LR
  B["Rattleboard or Vestaboard<br/><small>the board being mirrored</small>"] -->|Local network / Cloud API| M["Old Mac<br/><small>kitchen</small>"]
  B --> T["Old tablet<br/><small>by the door</small>"]
  B --> V["TV<br/><small>living room</small>"]
```

**One message, every screen.** Compose once and send it to a group or to every board you own. Each board lays the message out to fit its own size.

```mermaid
flowchart LR
  C["Your phone or computer<br/><small>Compose · sequences</small>"] -->|Group / All boards| TV["TV<br/><small>Standard 6 × 22</small>"]
  C --> LP["Old laptop<br/><small>Large 8 × 30</small>"]
  C --> PH["Old phone<br/><small>Compact 3 × 15</small>"]
  C -.->|optional| VB["Vestaboard"]
```

**Notifications on the wall.** An Android phone forwards notifications from the apps you pick, such as a doorbell or a delivery, then the board goes back to what it was showing. On desktop, Windows can do the same.

```mermaid
flowchart LR
  A["Android phone<br/><small>apps you choose</small>"] -->|Local network| AB["Any board<br/><small>alert, then back</small>"]
```

## Use a spare computer as a board

An old Mac, a Windows laptop or a NUC behind a TV makes a good split-flap board. Full screen covers a whole display, menu bar, Dock and taskbar included, with the board centred on a solid background (near-black for the black finish, light for the white one) and scaled to fit with a comfortable margin. Every board size works; with **Match each message**, the tiles rescale whenever a message of another size arrives.

- **Turn it on** in **Settings → Display → Show as → Full screen**, with **Full screen** in the tray menu, or with F11 (and Control-Command-F on macOS). Esc leaves full screen, back to the pop-up or widget you had before.
- **Pick the display** under **Settings → Display → Display** when there's more than one (or drag the board there before going full screen). The same setting places the pop-up and the pinned widget. Rattleboard remembers it by name, and by position to tell two of the same model apart. If it's unplugged, the board moves to the main display and goes back when it's plugged in again, and it re-fits when the resolution changes.
- **Controls:** move the mouse or tap the screen for a small bar with the source and status, **Exit full screen**, **Replay**, **Pair a phone** and **Settings**. The bar and the pointer hide again after 3 seconds without movement.
- **Keep-awake:** while the board is full screen, the display doesn't sleep and the computer doesn't idle to sleep. It never hides, and the pop-up countdown doesn't apply. On macOS, `pmset -g assertions` lists it as "Rattleboard is showing the board full screen".
- **Running unattended:** in **Settings → Behavior**, turn on **Start at login** and **Full screen at launch**. The computer then starts straight into the board after a restart or a power cut. Without **Full screen at launch**, full screen lasts until Rattleboard quits.
- **Pairing phones:** **Pair a phone** shows the pairing QR code on the board's own screen (see [Pairing a phone](#pairing-a-phone)), so a phone can add the board without anyone touching the computer. It offers to turn on the API server and **Other devices** if they're off.
- The free desktop app shows a small "iokig.com" in the corner of the screen in full screen.

Everything else keeps working in full screen: the API server, sequences, Compose, Message History and the tray menu. Settings and Compose open above the board.

## Screen saver (macOS and Windows)

Rattleboard comes with a screen saver. While Rattleboard is running, it shows what your board shows, live, with your Sources rotation, messages and agents' notes. When Rattleboard isn't running, it shows the time and date on the board instead.

- **Install it** from **Settings → Display → Screen saver → Install screen saver**.
  - On macOS it goes into `~/Library/Screen Savers`, and System Settings → Screen Saver opens so you can choose **Rattleboard**.
  - On Windows it goes into `%LOCALAPPDATA%\Rattleboard`, becomes your screen saver, and the screen saver settings open so you can set when it starts.
- **Updates:** it follows the app. When Rattleboard updates, the installed screen saver is replaced with the new version's the next time Rattleboard starts. **Remove** takes it out again.
- **It looks like your board:** split flaps or [flip dots](#flip-dots), in the same colours and finish, whichever Rattleboard is set to.
- **Burn-in care** (OLED screens especially):
  - The board and its credit drift a few pixels every minute.
  - Every five minutes every flap turns over: a wave of colour sweeps the board, then the flaps carry on round their drums back to what was there, so every letter, number and colour flap gets its turn.
- **Multiple displays:** on Windows it covers every display. On macOS, macOS runs one per display.
- **How it reads the board:** while the screen saver is installed, Rattleboard serves a read-only copy of the board on `127.0.0.1:7171` (`GET /rattleboard/saver`).
  - Only programs on this computer can reach it.
  - It refuses web pages: any request carrying an `Origin` or `Sec-Fetch-*` header, and any `Host` other than this address. It never sends CORS headers.
  - It can't change anything, and it stops when you remove the screen saver.
- Linux has no screen saver; on a spare Linux computer, use [full screen](#use-a-spare-computer-as-a-board).

## Rattleboard Web (Docker)

Rattleboard Web is a Rattleboard that runs in a container on a home server, a NAS or a Raspberry Pi, and shows the board in any browser: a wall tablet, a TV's browser, a Home Assistant dashboard. It has the same API as every Rattleboard, so scripts, the phone apps and the desktop's **Send to** all talk to it the same way, and it runs [Sources](#sources-and-plugins) by itself on the server. Click **Flap sound** on the board page to go from off to big changes only to every change, for that viewer.

```sh
docker run -d --name rattleboard --restart unless-stopped \
  -p 7070:7070 -v rattleboard:/data slastrina/rattleboard-web
```

Open `http://<server>:7070/` in a browser for the board. The image is small (about 15 MB, a static binary on a distroless base) and built for amd64 and arm64, and from the release after 0.4.0 also for 32-bit arm (arm/v7). On a Raspberry Pi, see [Raspberry Pi](#raspberry-pi). It is on Docker Hub as `slastrina/rattleboard-web` and on GitHub as `ghcr.io/slastrina/rattleboard-web`; both are the same image.

- **The board page** fills the window with the board, fitted to whatever size and shape the screen is, on a dark background (light for the white finish). Tap or click once for full screen. The pointer hides after 3 seconds without movement, and the page keeps the screen awake with the browser's Wake Lock, which browsers only allow on `https://` addresses or `localhost` (on plain `http://` from another device, set the tablet or kiosk browser itself to stay awake). The small "iokig.com" credit stays in the corner, as in the desktop's full screen.
- **Live on every screen.** Each browser gets every change pushed to it as it happens (Server-Sent Events), so any number of screens can watch one board and flip together. A screen that loses the connection shows a small red dot and reconnects by itself.
- **Read-only.** The board page can't change anything and never holds the API key. Writes go through the [API](#api-server) with the key.
- **Command plugins are refused** (`403`), as on the phones: a container has no business running programs for a manifest. Every other plugin kind and every [built-in source](#built-in-sources) works, running on the server.

Get the API key, generated into `/data` on first start:

```sh
docker exec rattleboard rattleboard-web key
curl -X POST http://<server>:7070/local-api/message \
  -H "X-Vestaboard-Local-Api-Key: <key>" -d '{"text": "Hello from the server {66}"}'
```

### Rattleboard Web settings

Everything is set with environment variables (`-e NAME=value`):

| Variable | Default | What it does |
| --- | --- | --- |
| `RATTLEBOARD_KEY` | generated into `/data/api-key` | The API key for writes (16 characters or more) |
| `RATTLEBOARD_NAME` | `Rattleboard Web` | The board's name, as apps and `/rattleboard/info` show it |
| `RATTLEBOARD_SIZE` | `standard` | `standard` (6 × 22), `compact` (3 × 15), `large` (8 × 30) or `custom` |
| `RATTLEBOARD_ROWS`, `RATTLEBOARD_COLS` | | The custom size: 2–12 rows, 8–40 columns |
| `RATTLEBOARD_ADAPTIVE` | `false` | `true` shows each message at its own size, like **Match each message** |
| `RATTLEBOARD_FINISH` | `black` | `black` or `white` |
| `RATTLEBOARD_DISPLAY` | `flap` | `flap` or `dots`: split flaps or [flip dots](#flip-dots) |
| `RATTLEBOARD_DOT_COLOR` | `yellow` | The dots' colour: `yellow`, `white`, `green`, `orange`, `red` or `blue` |
| `RATTLEBOARD_DOT_MULTI` | `false` | `true` shows pictures and colour tiles in their own colours |
| `RATTLEBOARD_VIEWERS` | `open` | Who may watch the board page: `open` or `token` (see below) |
| `RATTLEBOARD_VIEWER_TOKEN` | generated into `/data/viewer-token` | The viewer token, when viewers need one (setting it turns `token` on) |
| `RATTLEBOARD_URL` | | This board's address as phones reach it, e.g. `http://192.168.1.20:7070`, for pairing from the command line |
| `RATTLEBOARD_MDNS` | `false` | `true` announces the board on the network so other Rattleboards find it; needs `--network host` |
| `RATTLEBOARD_PORT` | `7070` | The port inside the container |
| `RATTLEBOARD_UPDATE_CHECK` | `on` | `off` skips the startup check that logs a line when a newer release is out |
| `TZ` | `UTC` | The time zone for clocks, calendars, countdowns and quiet hours, e.g. `Europe/London` |

### Who can watch, and who can write

- **Viewers, open** (the default): anyone who can reach the port can watch the board. That suits a home network.
- **Viewers, token:** with `-e RATTLEBOARD_VIEWERS=token`, the board page needs a viewer link that ends in `#v=<token>`. `docker exec rattleboard rattleboard-web viewer-url` prints it. The token sits in the URL fragment, which browsers never send to the server or put in its logs; the page hands it on to the live stream. It only lets a screen watch, never write.
- **Writes** always need the API key, in any of the [usual forms](#api-server). The key never appears in a page.
- **Secrets** that sources need (a feed token, a private calendar address) are kept in `/data/secrets.json`, readable only by the container's user (mode 0600). A container has no OS keychain, so protect the volume (and its backups) as you would the key itself. The API key and viewer token files are 0600 too.

Put the board behind your reverse proxy (Caddy, nginx, Traefik) for `https://`, which also lets the Wake Lock work from other devices. The live stream sends `X-Accel-Buffering: no`, so nginx passes it straight through.

### Pairing a phone with Rattleboard Web

Open `http://<server>:7070/pair` in a browser and enter the API key: it shows the pairing QR code (the same v2 `rattleboard://pair?v=2&url=…&key=…&name=…&rows=…&cols=…` link as the desktop's), using the address the browser reached the board at, and hides it after two minutes. Or print it in the terminal:

```sh
docker exec -e RATTLEBOARD_URL=http://192.168.1.20:7070 rattleboard rattleboard-web pair
```

Inside a container the server can't see the address your network uses for it, so set `RATTLEBOARD_URL` (on the container or on the command) for links printed this way.

### The data folder

`/data` holds `api-key`, `viewer-token`, `secrets.json`, `sources.json` (the rotation), `plugins.json` (installed plugins), `seen.json` (feed items already shown) and `board.json` (the last message, shown again after a restart). The image runs as an unprivileged user (uid 65532); a bind mount (`-v /srv/rattleboard:/data`) needs to be writable by it.

### Home Assistant

Show the board on a dashboard with a **Webpage** card:

```yaml
type: iframe
url: http://192.168.1.20:7070/
aspect_ratio: 40%
```

With viewer tokens on, use the viewer link (`…/#v=<token>`). A dashboard served over `https://` can only show an `https://` page, so in that case put the board behind your reverse proxy too.

Put the API key in `secrets.yaml`:

```yaml
rattleboard_key: "<the key from rattleboard-web key>"
```

and add a `rest_command` to `configuration.yaml`, so automations can post to the board:

```yaml
rest_command:
  rattleboard_message:
    url: "http://192.168.1.20:7070/local-api/message"
    method: post
    headers:
      X-Vestaboard-Local-Api-Key: !secret rattleboard_key
    content_type: "application/json"
    payload: '{{ {"text": message, "strategy": strategy | default("classic")} | to_json }}'
```

A doorbell automation:

```yaml
automation:
  - alias: "Doorbell on the board"
    triggers:
      - trigger: state
        entity_id: binary_sensor.front_doorbell
        to: "on"
    actions:
      - action: rest_command.rattleboard_message
        data:
          message: "{66} Someone's at the front door"
          strategy: edges-to-center
```

The same `rest_command` works with a desktop Rattleboard; point it at that computer's address and key instead.

## Linux

Rattleboard runs on Linux desktops, x86_64 and arm64 (including the [Raspberry Pi](#raspberry-pi)). Download the `.deb` (Debian 12, Ubuntu 22.04 and later; `_amd64` or `_arm64`) or the `.AppImage` (most other distributions; `_amd64` or `_aarch64`, and `chmod +x` it first) from [Releases](https://github.com/slastrina/rattleboard/releases).

- **Tray icon.** Rattleboard puts its icon in the tray through libayatana-appindicator (`libayatana-appindicator3-1`; the `.deb` installs it, and with the AppImage install it from your distribution if the icon is missing). Clicking it opens the menu. KDE Plasma, Xfce, Cinnamon, MATE and Ubuntu's own GNOME show it as they are. Stock GNOME (Fedora, Debian) hides tray icons until you install the [AppIndicator and KStatusNotifierItem Support](https://extensions.gnome.org/extension/615/appindicator-support/) extension (package `gnome-shell-extension-appindicator`).
- **No tray?** Rattleboard checks at launch. Without one it opens Settings as a normal window instead, with a **Quit Rattleboard** button under Behavior; the board still pops up for messages after the window closes, and opening Rattleboard again from your app menu brings Settings back.
- **Keys** go in the Secret Service keyring: GNOME Keyring or KWallet, unlocked when you log in. Without one, saving a key fails with an error that says so. Rattleboard never falls back to writing keys to a file.
- **Pop-up placement.** On X11 the pop-up sits in the corner you choose and a pinned widget stays where you put it. Wayland doesn't let apps place their own windows, so Rattleboard runs through XWayland when it's there (as most Wayland desktops include), which keeps placement working. Without XWayland, or with `RATTLEBOARD_NATIVE_WAYLAND=1` (or a `GDK_BACKEND` of your own), it runs on Wayland directly and the compositor decides where the pop-up and widget appear, usually the middle of the screen. Full screen works either way.
- **Full screen keep-awake** asks the desktop over D-Bus to stop the screen blanking (`org.freedesktop.ScreenSaver`, or the desktop portal's inhibit), and lets go when full screen ends or Rattleboard quits.
- **Start at login** adds a `.desktop` file to `~/.config/autostart` (for the AppImage it points at the AppImage file, so keep that where it is).
- **Notification forwarding** isn't available on Linux yet.

## Raspberry Pi

A Raspberry Pi behind a TV or a small HDMI screen makes a good dedicated board. Run the desktop app full screen, or run [Rattleboard Web](#rattleboard-web-docker) in Docker and show it in Chromium in kiosk mode.

**What you need:** a Raspberry Pi 4 or 5 with 2 GB of memory or more, a display, and **Raspberry Pi OS (64-bit), Bookworm, with desktop** ("Raspberry Pi OS (64-bit)" in Raspberry Pi Imager; not Lite, which has no desktop to show the board on).

### The desktop app

1. Download `Rattleboard_x.y.z_arm64.deb` from [Releases](https://github.com/slastrina/rattleboard/releases/latest) and install it:

   ```sh
   sudo apt install ./Rattleboard_x.y.z_arm64.deb
   ```

   apt pulls in what it needs from Raspberry Pi OS (WebKitGTK, libayatana-appindicator, and GNOME Keyring for keys). The `_aarch64.AppImage` works too.
2. Open Rattleboard from the applications menu and finish the first-run setup.
3. In **Settings → Display → Show as**, choose **Full screen**. In **Settings → Behavior**, turn on **Start at login** and **Full screen at launch**. After a restart or a power cut, the Pi then comes straight back to the board.
4. Turn screen blanking off: `sudo raspi-config`, then **Display Options → Screen Blanking → No**, and reboot. Rattleboard asks the desktop to keep the screen awake while it's full screen, but don't rely on every Raspberry Pi OS desktop honouring that.

The [API server](#api-server) works as on any computer: turn it on with **Other devices** and scripts on your network post to `http://<pi>:7070/local-api/message`. If the taskbar shows no Rattleboard icon, Rattleboard opens Settings as a window instead (see [Linux](#linux)). Raspberry Pi OS uses Wayland on a Pi 4 or 5, so Rattleboard runs through XWayland; full screen works either way.

### Rattleboard Web and a Chromium kiosk

Instead of the desktop app, run the board as a container and show it in Chromium, which Raspberry Pi OS already has. This also suits a Pi with no screen of its own that serves the board to tablets and TVs elsewhere.

```sh
curl -fsSL https://get.docker.com | sh
sudo docker run -d --name rattleboard --restart unless-stopped \
  -p 7070:7070 -v rattleboard:/data slastrina/rattleboard-web
```

To open the board full screen at login, create `~/.config/autostart/rattleboard-kiosk.desktop`:

```ini
[Desktop Entry]
Type=Application
Name=Rattleboard kiosk
Exec=sh -c 'sleep 5; chromium-browser --kiosk --noerrdialogs --no-first-run http://localhost:7070'
```

On Raspberry Pi OS releases where the command is `chromium`, use that instead. The pause gives the container a moment to start after boot. Turn screen blanking off as above; on `localhost` the page also keeps the screen awake itself. Post messages with the key from `sudo docker exec rattleboard rattleboard-web key`.

### Older and smaller Pis

- **32-bit Raspberry Pi OS:** the desktop app is 64-bit only (there's no armhf build). Rattleboard Web runs on 32-bit Raspberry Pi OS (arm/v7) from the release after 0.4.0; until then, use 64-bit Raspberry Pi OS.
- **Raspberry Pi 3 and Zero 2 W** can run 64-bit Raspberry Pi OS and the arm64 builds, but they aren't tested, and with 1 GB or 512 MB of memory a WebKit or Chromium window showing the board may struggle. Rattleboard Web itself is light, so they suit serving the board to tablets and TVs elsewhere.
- **Raspberry Pi Zero, Zero W and Pi 1** (ARMv6) aren't supported.

## Flip dots

**Settings → Display → Board** changes the board from split flaps to **flip dots**: small discs, dark on one side and coloured on the other, like the signs on old buses. Every character is a 6 × 8 cell of dots, so a Standard board is 132 × 48. Everything works as it does on flaps: messages, transitions, sequences, sources, plugins, agents, the API and [Rattleboard Web](#rattleboard-web-docker). The [screen saver](#screen-saver-macos-and-windows) uses the same look.

- **Colour:** yellow, white, green, orange, red or blue on black. The colour tiles become textures, so they can still be told apart. **Many colours** shows colour tiles and pictures in their own colours, with letters in the colour you picked.
- **Sound:** a dry patter as the dots turn over, with the same choices as flaps. A moving picture is silent.
- **See it first:** choosing **Split flaps** or **Flip dots** in Settings plays a short demo on the board.
- **Movement:** the clock's **Analog** and **Orbit** styles run every second, the weather has a moving sky, and community plugins marked **Flip dots** (Snake, Game of Life, Tiny aquarium and others) draw pictures and animations of up to 15 frames a second. On flaps, the same plugins show their usual cards.
- **Other boards:** any message can still go to any board. Pictures go only to Rattleboards that take them; a Vestaboard, or an older Rattleboard, gets the characters that come with every picture. Following a flip-dot Rattleboard from another one brings its pictures too.

### Pictures over the API

A message, notification or sequence frame can carry `dots` beside its `text` or `characters`. Boards of flaps show the characters; boards of flip dots show the picture, in the middle of the board.

```json
{ "text": "HELLO", "dots": { "width": 132, "height": 48, "frames": ["…", "…"], "fps": 10, "loop": true, "sync": false } }
```

| Field | |
| --- | --- |
| `width`, `height` | In dots: up to 240 × 96. A picture larger than the board isn't used; the characters show instead. |
| `frames` | 1 to 120 frames, at most 384 KB together. Each is its dots row by row, in runs of 1 to 16, one byte a run (the length less one in the high four bits, the colour in the low four), then base64. Colours: 0 off, 1 lit in the board's colour, 2 red, 3 orange, 4 yellow, 5 green, 6 blue, 7 violet, 8 white. On a board of one colour, anything but 0 is lit. |
| `fps` | 0.1 to 15, default 10 |
| `loop` | Default `true`; `false` stops on the last frame |
| `sync` | `true` picks the frame by the clock (`floor(unix time × fps) mod frames`), so a second hand is right on every board |

`"dots"` in the `features` of `/rattleboard/info` says a board takes pictures, and `"display"` is what it shows now: `flap` or `dots`. A message with a picture can be up to 512 KB.

## Board sizes

**Settings → Display → Size** chooses how big the board is:

- **Match each message** (the default): every message shows at its own size, and the pop-up or widget resizes to fit before the flaps turn. A pop-up stays in its corner; a pinned widget keeps its top-left corner. Text that doesn't ask for a size, and the demo, use the size picked below it.
- **Fixed:** Standard (6 × 22), Compact (3 × 15), Large (8 × 30), or a custom size from 2 × 8 to 12 × 40. A message of another size is centred on the board, padded with blanks or cropped from the middle.

**Tile size** (or the board's corner handle) sets how big each tile is, so a Compact message makes a smaller board at the same tile size.

### Where your keys go

Keys and tokens are stored only in your operating system's credential store: the macOS Keychain, the Windows Credential Manager, or the Secret Service keyring (GNOME Keyring, KWallet) on Linux. [Rattleboard Web](#who-can-watch-and-who-can-write) has no keychain and keeps them in 0600 files in its data volume instead. That includes the key of every saved board in **Settings → Boards**, each under its own entry. They are never written to a file, logged, or sent anywhere except the board they belong to. The same goes for each source's secrets (a feed token, a private calendar address), one entry per source and secret. Non-secret files live in the app's config folder: `settings.json` (finish, size, corner and so on), `boards.json` (saved boards' names, addresses and sizes), `groups.json`, `drafts.json` (Compose drafts), `sources.json` (the rotation and how sources run) and `plugins.json` (installed plugin manifests); `history.json`, `recent.json` (messages sent from Compose) and `seen.json` (feed items already shown) sit in the app's data folder.

## API server

Turn it on in **Settings → API server**. Rattleboard then listens on port `7070` by default. A real board uses 7000, but AirPlay receivers on Macs and many TVs already hold that port. It accepts the request formats of all three Vestaboard APIs, so most existing Vestaboard clients work once you point them at Rattleboard's address and give them its key.

- By default only apps on this computer can connect. Turn on **Other devices** to accept requests from your network, for example from the Rattleboard phone apps.
- Rattleboard creates a random key the first time the server starts. It's kept in the OS credential store, and **New key** replaces it.
- Every request needs that key, in any one of these forms:
  - `X-Vestaboard-Local-Api-Key: <key>`
  - `X-Vestaboard-Read-Write-Key: <key>`
  - `X-Vestaboard-Token: <key>`
  - `Authorization: Bearer <key>`

| Request | Body | Response |
| --- | --- | --- |
| `GET /local-api/message` | — | The current layout: `[[0,8,5,…], …]` |
| `POST /local-api/message` | A layout array, `{"characters": [[…]]}` or `{"text": "…"}` | `201 {"status":"ok","id":"…"}` |
| `GET /` | — | `{"currentMessage": {"layout": "<JSON string>", "id": "…", "link": "https://…"}}` (Read/Write and Cloud API style; `link` is `null` when the message has none) |
| `POST /` | Same bodies as above | `201 {"status":"ok","id":"…"}` |

- **Layouts** use Vestaboard character codes: 0 is blank, 1–26 are A–Z, 27–36 are 1–9 and 0, 37–62 are punctuation, 63–70 are the colour chips and 71 is a filled tile. A layout can be any rectangle from 1 × 1 to 12 rows × 40 columns. With **Match each message** it shows at its own size; a fixed-size board centres it.
- **`text`** is upper-cased, word-wrapped and centred. Put `{63}` in the text to insert a raw character code. It may ask for a size with `"rows"` (2–12) and `"cols"` (8–40): `{"text": "Hi", "rows": 3, "cols": 15}`. Rattleboard follows that with **Match each message**, and otherwise uses its own size.
- **Transitions:** the object forms also take `strategy`, `step_interval_ms` and `step_size`, as a Vestaboard's Local API does. See [Transitions](#transitions).
- **Links:** the object forms also take `"link": "https://…"`, the page clicking the board opens while the message is up (see [Click to open links](#click-to-open-links)). Only `http://` and `https://` addresses; anything else is refused with `400`. `GET /` reports it; the plain-array `GET /local-api/message` can't carry it.
- **Browsers:** CORS is open, so pages running in a browser can call the server too. They still need the key.

```sh
curl -X POST http://127.0.0.1:7070/local-api/message \
  -H "X-Vestaboard-Local-Api-Key: $RATTLEBOARD_KEY" \
  -d '{"text": "Build passed {66}"}'
```

```sh
# Flip it in column by column, two columns every 80 ms
curl -X POST http://127.0.0.1:7070/local-api/message \
  -H "X-Vestaboard-Local-Api-Key: $RATTLEBOARD_KEY" \
  -d '{"text": "Doors open", "strategy": "column", "step_interval_ms": 80, "step_size": 2}'
```

While Rattleboard is mirroring a real board or the demo, a message posted to the API shows up right away. The mirrored board's next change replaces it. To use Rattleboard purely as a virtual board, set **Connection → Read from** to **Virtual board**.

### Rattleboard endpoints

Rattleboards also answer a few requests of their own under `/rattleboard/`. They take the same key.

| Request | Body | Response |
| --- | --- | --- |
| `GET /rattleboard/info` | — | `{"app":"rattleboard","protocol":3,"version":"0.9.1","platform":"macos","name":"…","board":{"rows":6,"cols":22},"display":"flap","adaptive":true,"features":["sequence","strategy","notify","dots","sources"]}` |
| `POST /rattleboard/notify` | `{"text":"…" or "characters":[[…]],"seconds":15,"source":"Build bot","link":"https://…","priority":"alert"}` | `201 {"status":"ok","id":"note-…","seconds":15}`; a [notification](#notifications), shown once |
| `POST /rattleboard/sequence` | `{"name":"…","loop":true,"frames":[…]}` (up to 2 MB) | `201 {"status":"ok","id":"seq-…","frames":2}` |
| `GET /rattleboard/sequence` | — | `{"running":true,"id":"seq-…","name":"Morning","frame":2,"frames":5,"loop":true}` or `{"running":false}` |
| `DELETE /rattleboard/sequence` | — | `204`; the current frame stays on the board |
| `GET /rattleboard/dots` | — | `{"characters":[[…]],"key":"…","dots":{…} or null}`: what's up, with its [picture](#pictures-over-the-api). `?have=<key>` answers `{"characters":[[…]],"key":"…","same":true}` while it hasn't changed |
| `GET /rattleboard/boards` | — | `{"boards":[{"target":"this","name":"This board","kind":"this","rows":6,"cols":22,…}],"groups":[…]}` (desktop) |
| `POST /rattleboard/send` | `{"target":"<board id>" or "group:<id>" or "all","message":{…}}` | `{"deliveries":[{"name","status","error"}]}`, sent as Compose sends it (desktop) |
| `POST /mcp` | JSON-RPC (MCP) | See [Agents (MCP)](#agents-mcp) |

`platform` is `macos`, `windows`, `linux` or `web` ([Rattleboard Web](#rattleboard-web-docker)). A real Vestaboard answers `404` or `401` to these, which is how apps tell the two apart. The `/rattleboard/sources` endpoints are under [Sources and plugins](#sources-api).

A sequence has 1–100 frames. Each frame is `characters` or `text` (with an optional size hint), as in a normal post, with `hold` (1–3600 seconds), an optional transition and an optional `link`. With **Match each message**, each frame can have its own size. A frame is held for `hold` seconds after its flaps finish, so it's never cut off mid-flip. Without `"loop": true`, the last frame stays up. Starting a sequence replaces the one playing; any normal message stops it.

```sh
curl -X POST http://127.0.0.1:7070/rattleboard/sequence \
  -H "X-Vestaboard-Local-Api-Key: $RATTLEBOARD_KEY" \
  -d '{"name": "Morning", "loop": true, "frames": [
        {"text": "Good morning", "hold": 8, "strategy": "edges-to-center"},
        {"text": "Coffee is ready {66}", "hold": 5}
      ]}'

curl http://127.0.0.1:7070/rattleboard/sequence -H "X-Vestaboard-Local-Api-Key: $RATTLEBOARD_KEY"
curl -X DELETE http://127.0.0.1:7070/rattleboard/sequence -H "X-Vestaboard-Local-Api-Key: $RATTLEBOARD_KEY"
```

The tray menu shows a playing sequence ("Playing ‘Morning’ 2/5") with a **Stop** button.

### Notifications

`POST /rattleboard/notify` shows something once. It's what [agents](#agents-mcp) and `--notify` use, and it suits anything else that wants to tell you something without taking the board over.

- **With `seconds`** (3–3600, counted from when the flaps finish), it interrupts like a source's [alert](#priorities). When the time is up the board goes back to whatever it would otherwise show: the previous message, or the Sources rotation if it's running. It doesn't hold the rotation, and what comes back isn't a new message: no pop-up, no Message History entry, nothing that could show it again later. Another notification while one is up replaces it and still goes back to what was there before the first. Anything else posted meanwhile replaces it for good.
- **Without `seconds`**, it stays like any posted message (and holds the rotation as one does).
- It goes in **Message History** once, labelled with `source` (up to 40 characters; "API notification" if there's none). `link`, an http or https address, is kept with it, and History shows its host.
- `priority` is `"normal"` (the default) or `"alert"`. An alert still pops up, with sound, while a [Focus or Do Not Disturb](#focus-and-do-not-disturb) holds other pop-ups, if **Let alerts through** is on. Keep it for things that need you now. A plain message post (`POST /local-api/message` or `/`) takes `priority` too.
- The body is otherwise a normal post: `text` (with an optional size hint) or `characters`, and an optional transition. It stops a sequence that's playing.

```sh
curl -X POST http://127.0.0.1:7070/rattleboard/notify \
  -H "X-Vestaboard-Local-Api-Key: $RATTLEBOARD_KEY" \
  -d '{"text": "Backup done {66}", "seconds": 20, "source": "Backup"}'
```

Rattleboard 0.6.1 and earlier answer `404` here, so check `features` in `/rattleboard/info` for `"notify"`.

### Pairing a phone

**Settings → API server → Show pairing code** shows a QR code that the Rattleboard phone app (or the phone's camera) scans to add this board. It needs **Other devices** turned on, and offers to turn it on. The code holds this computer's name and network address, the board's size and the API key, so it's shown only when you ask and disappears after two minutes. **Copy link** copies the same `rattleboard://pair?…` link, which another Rattleboard desktop can paste under **Settings → Boards → Pair link**.

With **Other devices** on, Rattleboard also announces itself on your network (as `Rattleboard (<computer name>)`, an `_http._tcp` service) so other Rattleboards can find it.

## Agents (MCP)

AI agent apps can put things on your board as tool calls. Claude Code, opencode, Claude Desktop, Cursor, Codex CLI, Gemini CLI and VS Code are supported. Rattleboard speaks the [Model Context Protocol](https://modelcontextprotocol.io) (MCP), so an agent can post "Tests passed" when a long run finishes, "Need your input" when it's stuck, or a status that goes away by itself.

### Quick start

1. Open **Settings → Agents** and click **Connect** next to your agent app. Rattleboard shows you exactly what it will change in that app's settings file, and makes the change only when you click **Confirm**.
2. Start a new session in the agent app and ask it:

   > When you finish, put DONE on my Rattleboard.

To set it up by hand instead, add Rattleboard as a stdio MCP server. Here it is for Claude Code (`~/.claude.json`, or run `claude mcp add --scope user rattleboard -- /Applications/Rattleboard.app/Contents/MacOS/rattleboard --mcp`):

```json
{
  "mcpServers": {
    "rattleboard": {
      "type": "stdio",
      "command": "/Applications/Rattleboard.app/Contents/MacOS/rattleboard",
      "args": ["--mcp"]
    }
  }
}
```

That path is for macOS. On Windows and Linux, use the path shown at the bottom of **Settings → Agents**. Rattleboard has to be running, with **Settings → API server** on. **Connect** turns the server on for you, for this computer only.

An agent app keeps its connection when Rattleboard restarts or updates. A call made while Rattleboard is restarting waits up to 10 seconds for it to come back. After an update (**Update and restart**, or `brew upgrade`), the running `--mcp` switches itself to the new version on macOS and Linux, so the agent app doesn't need to reconnect. Before 0.10.6, an update left `--mcp` saying Rattleboard wasn't reachable until the agent app reconnected; connections started before 0.10.6 still need that one reconnect after installing it. On Windows the installer closes `--mcp`, so reconnect there after an update.

### Settings → Agents

The tab lists the agent apps it finds on this computer. For each one you get:

- **Connect** adds the Rattleboard MCP server to the app's config. Where the app supports skills, it also installs the [Rattleboard skill](skills/rattleboard/SKILL.md), which teaches the agent when to post and how to keep it short.
- **Alert me when the agent finishes or needs input** (off by default) adds the app's hooks, so the board shows "Claude Code is done" or "Claude Code needs you" without the agent having to remember to post. The name of the project the agent is working in goes on the line below.
- **Disconnect** removes exactly what Connect added and nothing else.

Every change follows the same rules:

- You see a before/after preview first, and nothing changes until you click **Confirm**.
- A timestamped backup of each file you already had is saved next to it (`settings.json.rattleboard-backup-20261019-101500`).
- Everything else in the file stays as it was, including comments, key order, indentation and trailing commas, in the JSON-with-comments files of VS Code, opencode and Gemini CLI and in Codex's TOML.
- Connecting twice changes nothing. If the file changed since the preview, nothing is written and you're asked to review it again.

| App | MCP server | Alerts | Skill |
| --- | --- | --- | --- |
| Claude Code | `~/.claude.json` → `mcpServers` | `Stop` and `Notification` hooks in `~/.claude/settings.json` | `~/.claude/skills/rattleboard/` |
| opencode | `~/.config/opencode/opencode.json` (or `.jsonc`) → `mcp` | a small plugin, `~/.config/opencode/plugins/rattleboard.js` | `~/.config/opencode/skills/rattleboard/` |
| Claude Desktop | `claude_desktop_config.json` → `mcpServers` | — | — |
| Cursor | `~/.cursor/mcp.json` → `mcpServers` | `stop` hook in `~/.cursor/hooks.json` | `~/.cursor/skills/rattleboard/` |
| Codex CLI | `~/.codex/config.toml` → `[mcp_servers.rattleboard]` | `notify` in the same file, unless another program already uses it | `~/.agents/skills/rattleboard/` |
| Gemini CLI | `~/.gemini/settings.json` → `mcpServers` | `AfterAgent` and `Notification` hooks in the same file | `~/.gemini/skills/rattleboard/` |
| VS Code | user `mcp.json` → `servers` | `Stop` hook in `~/.copilot/hooks/rattleboard.json` (a preview feature) | `~/.copilot/skills/rattleboard/` |

Claude Desktop's file is in `~/Library/Application Support/Claude/` on macOS, `%APPDATA%\Claude\` on Windows and `~/.config/Claude/` on Linux. VS Code's `mcp.json` is in `~/Library/Application Support/Code/User/`, `%APPDATA%\Code\User\` or `~/.config/Code/User/`. On Windows, `~` is your user folder. `CODEX_HOME`, `CLAUDE_CONFIG_DIR` and `XDG_CONFIG_HOME` are honoured. Restart the agent app, or start a new session, after connecting.

### Setting it up by hand

Replace `RATTLEBOARD` below with the path from **Settings → Agents**. On macOS that's `/Applications/Rattleboard.app/Contents/MacOS/rattleboard`.

**Claude Code**: the snippet in the [quick start](#quick-start), or `claude mcp add --scope user rattleboard -- RATTLEBOARD --mcp`.

**opencode** (`~/.config/opencode/opencode.json`):

```json
{ "mcp": { "rattleboard": { "type": "local", "command": ["RATTLEBOARD", "--mcp"], "enabled": true } } }
```

**Claude Desktop** (`claude_desktop_config.json`) and **Gemini CLI** (`~/.gemini/settings.json`):

```json
{ "mcpServers": { "rattleboard": { "command": "RATTLEBOARD", "args": ["--mcp"] } } }
```

**Cursor** (`~/.cursor/mcp.json`):

```json
{ "mcpServers": { "rattleboard": { "type": "stdio", "command": "RATTLEBOARD", "args": ["--mcp"] } } }
```

**VS Code** (run **MCP: Open User Configuration**):

```json
{ "servers": { "rattleboard": { "type": "stdio", "command": "RATTLEBOARD", "args": ["--mcp"] } } }
```

**Codex CLI** (`~/.codex/config.toml`):

```toml
[mcp_servers.rattleboard]
command = "RATTLEBOARD"
args = ["--mcp"]
```

For alerts by hand, have a hook run `RATTLEBOARD --notify "Claude Code is done" --color green --source "Claude Code" --hook`. `--notify` posts one [notification](#notifications) using the key from your keychain, so the key never goes into a hook file. It stays until something replaces it; `--seconds 20` makes it a status that goes away again. `--source` names the agent app in Message History ("Claude Code via hook"). `--hook` reads the hook's JSON from stdin to add the project name, and never fails the hook. Codex's `notify = ["RATTLEBOARD", "--notify", "Codex is done", "--color", "green"]` works as is, because the JSON that Codex appends is understood.

### Remote boards

An agent can write to a board on another device, such as a TV, another computer, a [Rattleboard Web](#rattleboard-web-docker) container or a real board. There are three ways to set that up.

**1. Through the Rattleboard on this computer (the default).** Save the other board in **Settings → Boards**, and agents can reach it: `list_boards` shows your saved boards and groups, and `send_message` and `send_layout` take `board: "Kitchen TV"` (or a group's name, or `"all"`). They go out through the same path as Compose's **Send**, so this works for TVs and computers running Rattleboard, for Rattleboard Web, and for real boards on their Local or Cloud API. In **Settings → Agents**, **Sends to** sets each agent app's default board. It is written into that app's config as `--mcp --target <board>`, and into its alert hooks too, so calls that don't name a board go there. `show_status`, `play_sequence` and `get_board` always use this computer's board.

**2. Straight to another Rattleboard, with no app running here.** This suits a server, or a computer that isn't running Rattleboard itself:

```sh
rattleboard --mcp --url http://192.168.1.20:7070
rattleboard --notify "Backup done" --url http://192.168.1.20:7070
```

All six tools then act on that board. `--url` takes `http://` or `https://` and an address, with no path. The key is found like this:

1. If a board saved in **Settings → Boards** on this computer has that address, its key comes from the keychain. This is the way to do it: nothing secret is written anywhere.
2. Otherwise the key comes from the `RATTLEBOARD_KEY` environment variable. Putting it in an agent's config (`"env": {"RATTLEBOARD_KEY": "…"}`) stores the key **in plain text** in that file, so save the board in Settings → Boards instead if you can.

The key is never printed. `--target` works here too, to reach that Rattleboard's own saved boards.

**3. Rattleboard Web's HTTP endpoint**, for agent apps that support remote (HTTP) MCP servers. It's `POST /mcp` with `Authorization: Bearer <key>`, where the key comes from `docker exec rattleboard rattleboard-web key`. Each of these stores the key in that app's config file, in plain text unless the app says otherwise:

```sh
# Claude Code
claude mcp add --transport http --scope user rattleboard http://<server>:7070/mcp --header "Authorization: Bearer <key>"
```

```jsonc
// Cursor (~/.cursor/mcp.json)
{ "mcpServers": { "rattleboard": { "url": "http://<server>:7070/mcp", "headers": { "Authorization": "Bearer <key>" } } } }

// VS Code (mcp.json): asks for the key once and keeps it in VS Code's secret storage
{
  "inputs": [{ "type": "promptString", "id": "rattleboard-key", "description": "Rattleboard API key", "password": true }],
  "servers": { "rattleboard": { "type": "http", "url": "http://<server>:7070/mcp", "headers": { "Authorization": "Bearer ${input:rattleboard-key}" } } }
}

// opencode (~/.config/opencode/opencode.json)
{ "mcp": { "rattleboard": { "type": "remote", "url": "http://<server>:7070/mcp", "headers": { "Authorization": "Bearer <key>" } } } }

// Gemini CLI (~/.gemini/settings.json)
{ "mcpServers": { "rattleboard": { "httpUrl": "http://<server>:7070/mcp", "headers": { "Authorization": "Bearer <key>" } } } }
```

```toml
# Codex CLI (~/.codex/config.toml): the key is read from the environment, not the file
[mcp_servers.rattleboard]
url = "http://<server>:7070/mcp"
bearer_token_env_var = "RATTLEBOARD_KEY"
```

Claude Desktop only adds remote servers through its Connectors settings, and those need a public HTTPS address. Use option 2 (`--mcp --url`) there instead. A desktop Rattleboard answers `/mcp` too, on its own API server.

### Tools

| Tool | What it does |
| --- | --- |
| `send_message` | `{text, color?, size?, strategy?, link?, priority?, board?}`: text that stays until something replaces it, shown once and never repeated (it holds the rotation like any message). `link` (http or https) is opened by clicking the board. `color` adds a chip (red, orange, yellow, green, blue, violet, white or black), and `size` is standard, compact or large. `board` is "this" (the default), a saved board or group by name from **Settings → Boards**, or "all". |
| `show_status` | `{text, seconds?, color?, link?, priority?}`: a temporary status (15 s by default), as a timed [notification](#notifications): afterwards the board goes back to the previous message or the Sources rotation, without holding the rotation and without showing anything again as new. Starting it stops any sequence that was playing. |

In `text`, a line break starts a new row. A typed `\n` (a backslash and n, which agents sometimes send) counts as one too. `/n` doesn't, since `/` is a character on the board.

`priority` is `normal` (the default) or `alert`: an alert gets through a [Focus or Do Not Disturb](#focus-and-do-not-disturb) that holds pop-ups (if the user lets alerts through). It applies on this computer's board; saved boards get the message alone.
| `send_layout` | `{characters, board?}`: an exact grid of character codes 0–71, up to 12 × 40. |
| `draw` | `{text, shapes, duration?, loop?, fps?, seconds?, preview_only?, size?, link?, priority?, board?}`: a picture or animation on [flip dots](#flip-dots) (0.14.0). See [Pictures and animations from agents](#pictures-and-animations-from-agents). |
| `list_boards` | This board, your saved boards and groups, with their kinds and sizes, and which have flip dots. |
| `play_sequence` | `{frames: [{text or characters, hold}], loop?}`: 1–100 frames, as in `POST /rattleboard/sequence`. |
| `get_board` | What the board shows now, as text and as codes. |

#### Pictures and animations from agents

With `draw`, an agent describes a picture as a list of shapes and Rattleboard draws it on the dots, so Claude, ChatGPT's Codex, Gemini or any other model can show a chart, a score, an icon or a short animation without working out thousands of dots:

```json
{
  "text": "Tests passed",
  "seconds": 20,
  "duration": 2,
  "loop": false,
  "shapes": [
    { "type": "text", "text": "412 OK", "scale": 3, "y": 8, "color": "green" },
    { "type": "rect", "x": 6, "y": 38, "w": [0, 120], "h": 4 }
  ]
}
```

- **Shapes:** `text`, `rect`, `line`, `circle` and `pixels` (a picture as strings, one character a dot), up to 100, later ones on top. (0,0) is the top left; text and pixels without `x` or `y` are centred.
- **Movement:** any position or size can be a list of numbers to move through over `duration` (up to 60 seconds). `ease` is linear, smooth or step, `from` and `until` say when a shape shows, and `frames` flips through pictures.
- **It sees what it drew.** The answer includes a picture (four moments of an animation), so the model can fix its own mistakes, and `preview_only` shows it to the model alone.
- **Every board gets something.** `text` is what a board of split flaps, and the history, show. A saved board gets a picture drawn at its own size.
- `seconds` takes it down again, like `show_status`.

What agents send to this board goes in **Message History** once, labelled with the agent app: "Claude Code via MCP" (from the name the app gives when it connects over `--mcp`; "Agent via MCP" when it doesn't say, as over `POST /mcp`), "Claude Code via hook" for `--notify`, and "Sequence · …" for each frame of `play_sequence`. In 0.6.1 and earlier, `show_status` was a two-frame sequence: the message it covered came back as a new message labelled "Sequence", popping the board up as if it had been sent again, and holding the Sources rotation for another 30 minutes.

The tool descriptions tell the model the board's limits: 6 rows of 22 characters unless it's set otherwise, the characters it can show, and the character codes. A message that doesn't fit is still sent, and the tool's answer says it was cut off.

The same tools are served over HTTP at `POST /mcp` on the API server and on [Rattleboard Web](#rattleboard-web-docker). That endpoint uses MCP's Streamable HTTP transport with JSON answers and needs the API key as `Authorization: Bearer <key>`. Requests from web pages on other sites are refused. Both transports accept the `initialize` handshake (protocol versions 2024-11-05 to 2025-11-25) and the stateless 2026-07-28 version with `server/discover`.

### Security

- **Local by default.** `rattleboard --mcp` talks only to the API server on `127.0.0.1`, and agents don't need **Other devices** on. Other boards are reached through the app's Send, or with `--url` only when you set that up ([Remote boards](#remote-boards)).
- **The key stays in your keychain.** `--mcp` and `--notify` read the API key from the OS credential store each time, the same way the app does. Settings → Agents never writes it into an agent's config, a hook or a skill, and never appears in a tool's answer or a log. After **New key**, connected agents pick up the new key on their own.
- **Write-only to the board.** The tools can show messages and read what the board shows. They can't change settings, sources, plugins or keys, and can't read your other boards' keys.
- **Nothing hidden.** Every edit to an agent's files is previewed, backed up and reversible with **Disconnect**.

## Sources and plugins

When nothing else is going on, Rattleboard can run a **rotation** of sources: each takes its turn on the board, then the next comes round. Set it up in **Settings → Sources**.

- **Built in:** a clock, countdowns, the weather, RSS and Atom feeds, a calendar (iCal address), any JSON API, a message of the day, a quote of the day, and other boards to follow. See [Built-in sources](#built-in-sources).
- **Plugins:** a `.rattleboard-plugin.json` file adds a source of your own: a feed, a JSON API, a text card, a sandboxed script, or (on this computer, once you allow it) a program's output. See [Plugin manifests](#plugin-manifests).
- **Community plugins:** browse plugins other people made, from the [rattleboard-plugins](https://github.com/slastrina/rattleboard-plugins) repository, and install one in two clicks. See [Community plugins](#community-plugins).
- Everything runs on this computer. There's no cloud service, and nothing is sent anywhere but the sources' own addresses.

### The rotation

- Each source in the rotation has an on/off switch, a **weight** (1–10: how often it comes round, relative to the others), how long it **shows for**, how long its card **pops up for** (the board's own time, a few seconds, or never), a colour chip, and an optional **schedule** (for example the clock only overnight, news 7–9 am on weekdays). Drag ⋮⋮ to reorder. You can add the same plugin more than once, say a countdown each for two birthdays.
- **In turn** shows them in order, spreading out the heavier ones; **Shuffle** picks at random, never the same twice running.
- **Next** moves on at once and restarts that card's time: in Settings, in the tray menu, on the board's hover bar, in full screen's controls, or with the → key on the board.
- **Up next** lists the coming hour, and why each card comes up: "Ambient", "after the held message", "after quiet hours", "Alert · Standup starts at 9:30".
- The **preview** shows any source's card in real flaps, as it would look right now.

### Priorities

- **Ambient:** the rotation. Each new card pops the board up for its source's **Pops up for** time (a clock ticking over to the next minute doesn't); a pinned or full-screen board simply changes. Its cards don't fill Message History.
- **Message:** anything else put on the board (Compose, the API, a sequence, a forwarded notification) holds the rotation for 30 minutes by default (**Hold messages for**), then it carries on. With the hold **Off**, a message stays up for the board's pop-up time and then the rotation carries on; messages that keep coming (an agent at work) still let the rotation's next card in every so often (after twice the pop-up time, 20 seconds at least). A card that has just popped up keeps the board for its pop-up time: a message from the API or an agent arriving meanwhile waits for it, and only the latest one goes up.
- **Alert:** a feed item mentioning one of your alert words, an event starting in 10 minutes, a countdown's day, a board you follow changing, or a command plugin asking for it. It interrupts for 15 seconds (**Alerts stay up**), then the board goes back to whatever it showed before, a held message included.
- A timed [notification](#notifications) (an agent's `show_status`, `--notify --seconds`, a forwarded notification that goes back) works like an alert: nothing replaces it while it's up, it doesn't hold the rotation, and the card it covered gets the time it lost. Notifications that keep coming still let the rotation's next card in every so often, the same way.

### Calm by default

- Feed items show **once**. Rattleboard remembers what it has shown (`seen.json`), so nothing flips up twice, even after a restart. A newly added feed shows its newest item and remembers the rest.
- A **burst** of more than three new items becomes one digest card: "5 NEW - HACKER NEWS" with the newest headline.
- At most 30 **card changes an hour** (adjustable); a clock ticking over to the next minute doesn't count, and neither does pressing Next.
- **Quiet hours** stop anything new going up overnight. Feed alerts that come in then are let go; a celebration or the day's quote waits until morning.
- Each feed source can keep only items **with** some words, **skip** items with others, and **alert** on others.
- While this board **mirrors** another board (or the demo), sources are paused, unless **Show sources while mirroring** is on. A **Virtual board** with a source turned on runs its rotation by itself, forever.

### Click to open links

A card that comes from a page (an RSS or Atom story, a calendar event with a URL, a JSON item with `pick.link`, or a message sent with a `"link"`) carries its web address. While it's on the board, the board shows a small ↗ in its corner and the pointer becomes a hand: click the board (a click, not the end of a drag or a resize) and the page opens in your browser. The hover bar and full screen's controls get **Open ↗**, Message History shows ↗ beside entries that had a link, and the tray menu has **Open current link ↗**. Only `http://` and `https://` addresses are ever kept or opened. Turn it off in **Settings → Behavior → Click to open links** (for a kiosk, say).

### Built-in sources

| Source | What it shows |
| --- | --- |
| **Clock** | Eight styles. **Colour** (the default for new clocks): big digits over a bar along the bottom that fills as the hour goes by, in the hour's colour (red, orange, yellow, green, blue, violet, round again). **Time of day**: big digits framed in the time of day's colours: orange and red at dawn (5–8), yellow and blue by day, violet, orange and red at dusk (17–20), blue and violet at night. **Playful**: each digit a different colour, stepping one colour along the rainbow every minute. **Big time** (digits made of tiles, time and date below), **Time and date**, or a **World clock** of up to 3 cities (looked up by name, or given as a time zone like `Europe/London`). Two are for [flip dots](#flip-dots): **Analog**, a clock face with a moving second hand, and **Orbit**, big digits with the seconds running round the edge of the board (on flaps they show the Colour clock). Re-drawn as the minute changes, once a minute at most, and that never counts as a card change. |
| **Countdown** | "12 DAYS TO SAM'S BIRTHDAY" over a progress bar that fills towards the day (a rainbow, red to violet): over the year since last time for a yearly one, over the last 30 days for a one-off. On the last day hours, and in the last hour a minute ticker if you like. One-off or every year, or a preset: New Year's Eve, Christmas, Halloween. On the day: a celebration card ("HAPPY BIRTHDAY SAM" between rainbow bands, with confetti), once as an alert that plays three frames, then in the rotation for the rest of the day, a new frame each minute. |
| **Weather** | Now, today's high and low, rain and wind for a city, from [Open-Meteo](https://open-meteo.com) (no key needed). °C or °F. The corner chip is the weather's colour (sun yellow, rain blue, cloud and snow white, storms violet), and a tile before the temperature shows how warm it is: violet at 0 °C or below, then blue, green (10°), yellow (18°), orange (25°) and red from 32 °C. On [flip dots](#flip-dots), a moving sky: sun, cloud, fog, rain, snow or a storm. |
| **RSS or Atom feed** | New stories from any feed address. |
| **Calendar (iCal)** | Your next event (recurring events included), and an alert 10 minutes before it starts. Use the "secret address in iCal format" from Google Calendar, iCloud or Outlook; it's kept in the credential store like a password. |
| **JSON URL** | Any JSON API, no code: the address, an optional path to a list of items, paths to the title and body, and an optional card template. |
| **Message of the day** | Your own list of messages, a different one each day, with two corner tiles in the day's colour. |
| **Follow a board** | What another Rattleboard or a Vestaboard shows, when it changes. See [Following other boards](#following-other-boards). |
| **Quote of the day** | One of 600+ public-domain quotes (authors who died before 1955), the same on every board each day, picked from those that fit the board with their "- AUTHOR" line. Choose any, work, calm, funny or wisdom; in the rotation, or once a day at a set time as a message; and add your own ("text - author", one per line), mixed in or on their own. The list is `data/quotes.json`. Two corner tiles in the quote's colour: work blue, calm green, funny orange, wisdom violet (your own quotes take the day's colour). |

Each of these, except Follow a board, has a **Colour** setting: **Playful** (the default, as described above), **Accent** (every colour tile in the source's one chip colour, as earlier versions looked) or **Off** (no colour tiles at all: bars and digits in plain filled tiles, the rest left out).

### Following other boards

**Follow a board** keeps an eye on another board and shows what it shows, alongside your own sources. Add it once for each board you want to follow: the kitchen Vestaboard, the TV in the lounge, a friend's Rattleboard Web.

- **Board:** another Rattleboard (desktop, TV, phone, Rattleboard Web or a Pi), with its address and API key from its **Settings → API server** (with **Other devices** on); a Vestaboard on its Local API, with its address and Local API key; or a Vestaboard on the Cloud API, with its token. Keys go in the credential store like any other.
- **Show:** **Pop up when it changes** (the default): a change interrupts as an alert for 15 seconds, then this board goes back to what it was showing. Or **In the rotation**: the other board's message is a card that takes its turn like the rest.
- **Follow** (another Rattleboard): **Messages sent to it** (the default) leaves out its own rotation, so its clock doesn't pop up here every minute. **Everything** follows that too.
- **Check every** 15 s, 30 s (the default), a minute or 5 minutes. A Vestaboard can't tell anyone when it changes, so following it is never quite instant; the Cloud API allows a check every 15 s at most.
- The first look at a board only notes what's there, and a blank board never pops up.
- **Two boards can follow each other.** A Rattleboard marks what it's showing from a board it follows, and a follower ignores that, as well as anything that's just what it showed itself in the last hour. A message posted to one shows on the other once, and never comes back.
- To make another board show this one's sources instead, use [Show sources on](#showing-sources-on-other-boards): that pushes, and is instant.

A Rattleboard's `GET /local-api/message` (and `GET /`) adds `X-Rattleboard-Mirrored: 1` when what's up comes from a board it follows, and `X-Rattleboard-Rotation: 1` when it's its own rotation's card.

### Showing sources on other boards

**Show sources on** picks where the cards go: this board (the default) and any saved boards or groups, including real Vestaboards on the Local or Cloud API. A desktop running Rattleboard then works as a **hub**.

- Every board gets each card laid out for its own size: a Compact board gets the Compact layout, and a quote that fits it.
- A real Vestaboard gets a card at most every 5 s on its Local API and 15 s on the Cloud, as Vestaboard's limits require; a card that a newer one replaces while it waits is dropped. Other Rattleboards take cards as fast as they come.
- The hourly cap applies to each board.
- A board that's offline is retried later (30 s, then 1, 2, 4 minutes and so on, up to 10) and never holds up the rotation or the other boards.

```mermaid
flowchart LR
  P["Plugins<br/><small>feeds · weather · calendar</small>"] --> H["Hub<br/><small>a desktop or TV running Sources</small>"]
  H --> T["This board"]
  H --> R["Another Rattleboard<br/><small>a TV, an old laptop</small>"]
  H -.->|"≥ 5 s Local, ≥ 15 s Cloud"| V["Vestaboard"]
```

### Plugin manifests

A plugin is one JSON file, `*.rattleboard-plugin.json`:

```json
{
  "format": 1,
  "id": "com.example.hn",
  "name": "Hacker News",
  "description": "Top stories",
  "kind": "rss",
  "fetch": { "url": "https://hnrss.org/frontpage", "every": "15m" },
  "card": { "chip": "orange", "pages": 2 },
  "alertWhen": ["keyword:launch", "keyword:outage"],
  "maxItems": 5,
  "dwell": "30s",
  "schedule": { "days": ["mon", "tue", "wed", "thu", "fri"], "from": "07:00", "to": "10:00" },
  "settings": [{ "key": "city", "label": "City", "type": "text", "default": "Melbourne" }],
  "secrets": [{ "key": "token", "label": "API token" }]
}
```

| Field | |
| --- | --- |
| `format` | `1` |
| `id` | 3–100 letters, digits, dots, dashes or underscores, like `com.example.news`. Installing a manifest with the same id updates it. `rattleboard.` is kept for the built-ins. |
| `name`, `description` | Shown in Settings → Sources |
| `kind` | `rss` (RSS and Atom), `json`, `ical`, `text`, `script` (since 0.8.0, see [Script plugins](#script-plugins)) or `command` (this computer only) |
| `fetch` | `url`, optional `method` (`GET` or `POST`) and `headers`, `every` (at least `1m`, default `15m`), and since 0.7.0 `sign` (`{"type": "hmac-sha1", "key": "{{secret.key}}"}`: an HMAC of the path and query added as `&signature=`, as PTV's API wants). For `rss`, `json` and `ical`. The address must be `https://`, or `http://` to a host on your own network (a private IP address, `localhost`, `*.local`, `*.lan`, `*.home.arpa` or a single-word name). Each fetch has 10 s, and the answer may be up to 2 MB. |
| `pick` | For `json`: JSONPath for `items` (optional: without it the whole document is one card), and for each item's `id`, `title`, `body`, `time` and (since 0.7.0) `link`, its web address. The supported subset is `$`, `.key`, `['key']`, `[n]` and `[*]`. RSS, Atom and iCal need no `pick`. Since 0.7.0 also `fields` (more values, as `{{field.name}}`), `where` (conditions like `{"path": "$.alt", "op": ">", "value": 300}`), `sort` (`{"path": "$.alt", "order": "asc"}`) and `as: "status"` (the list as one card, with `card.row` for `{{rows}}` and `card.empty`). See the community repository's [contributor guide](https://github.com/slastrina/rattleboard-plugins/blob/main/CONTRIBUTING.md#lists-filter-sort-and-status-cards-070-and-later). |
| `card` | `template` (laid out over the whole board with the standard text layout; colour codes like `{r}` or `{63}` work), `chip` (a colour: red, orange, yellow, green, blue, violet, white or black), `align` (`center` or `left`) and `pages` (1–3: long text continues on more cards rather than being cut; words are never split). Without a template, the card has the source's name and the time across the top and the item below. |
| `priority` | `ambient` (default) or `alert`: every new item interrupts |
| `alertWhen` | `["keyword:launch"]`: new items mentioning one of these interrupt |
| `maxItems` | 1–50 items per fetch (default 10), after `pick.where` and `pick.sort` |
| `dwell` | How long its card shows, `10s` to `1h`; each source in the rotation can override it |
| `newEachTime` | Since 0.10.7, for `script`, `json` and `command`: `true` runs it again as soon as its card has been shown, so it's different the next time it comes round (a joke, a quote), and never changes while it's up. At most once a minute, and its `every` still applies when it isn't shown. Older versions ignore it. |
| `schedule` | Days (`mon`…`sun`; none means every day) and `from`/`to` (HH:MM, may run past midnight) |
| `settings` | Fields shown in Settings → Sources: `key`, `label`, `type` (`text`, `number`, `toggle`, `select` with `options`, `date`, `time` or `lines`) and `default` |
| `secrets` | Fields kept in the credential store: `key` and `label` |
| `run` | For `command`: `path` (the program's full path), `args`, `every` (at least `10s`, default `5m`) and `timeout` (1–60 s, default 10 s) |

Unknown fields are ignored, so a newer manifest still loads; anything invalid is refused with a message saying what's wrong.

**Placeholders** can go in `fetch.url`, `fetch.headers` and `card.template`:

| Placeholder | |
| --- | --- |
| `{{settings.city}}` | A setting's value (URL-encoded inside a URL) |
| `{{secret.token}}` | A secret, from the credential store. Only in `fetch.url` and `fetch.headers`: never in a template, never logged, and never sent back over the API. |
| `{{name}}`, `{{title}}`, `{{body}}` | The source's name, and the item's title and body |
| `{{time}}`, `{{time:HH:mm}}` | The item's time (for an event, its start) |
| `{{now}}`, `{{now:ddd d MMM}}` | The time now. Formats use `yyyy yy MMMM MMM MM M dddd ddd dd d HH H hh h mm ss tt`; `[text]` is literal. Since 0.7.0 also `{{now:epoch}}` (seconds since 1970), `{{now:epochms}}` and offsets like `{{now-2h:epoch}}`. |
| `{{x\|filter}}` | Since 0.7.0, filters: `upper`, `lower`, `trim`, `num` (3,200), `round` / `round:2`, `default:text`, `pad:8` / `pad:-3` (line columns up), `time` / `time:HH:mm` (a time field in local time) and `mins` (minutes until it) |

**Kinds:**

- **`rss`, `json`, `ical`** fetch `fetch.url`. Feed items (RSS, or JSON with an items path) show once each; a JSON value without items, and a calendar's next event, show as they are now.
- **`text`** fetches nothing: its card is its template, re-drawn every `every` (at least `10s`), for example `"{{now:dddd}}\nTAKE THE BINS OUT"`.
- **`command`** runs a program on this computer and puts what it prints on the board: plain text, or JSON `{"text": "…", "priority": "alert", "id": "…"}` or `{"characters": [[…]]}`. There's no shell; it gets no input, and only the first 64 KB of its output is read. It's stopped at its timeout. **It never runs until you allow it here**: Settings shows the full path and arguments first, and changing the file in any way needs allowing again. Importing a command plugin never turns it on, and the API and plugin links refuse command plugins.

### Script plugins

Since 0.8.0 a plugin can be a small JavaScript module (`"kind": "script"`) for cards a feed and a template can't make: combining requests, working things out, colours that depend on the data, or a layout drawn tile by tile. It runs the same on the desktop and Rattleboard Web (and later the phone and TV apps).

```json
{ "format": 1, "id": "com.example.joke", "name": "Dad joke", "kind": "script", "script": "script.js",
  "hosts": ["icanhazdadjoke.com"], "every": "1h", "card": { "chip": "orange", "pages": 3 } }
```

```js
export default async function (ctx) {
  const r = await ctx.fetch("https://icanhazdadjoke.com/", { headers: { Accept: "application/json" } });
  const j = await r.json();
  return { text: j.joke, id: j.id };
}
```

- **`hosts`** (required) lists every host the script may fetch from (`api.example.com`, or `*.example.com` for subdomains; `[]` for none). Rattleboard shows them before installing, and refuses any other address.
- **`ctx`**: `settings`, `board` (`{rows, cols, dots}`; `dots` is the board's size in dots, or `null` on flaps), `now` and `local` (the time; `Date` is frozen at it), `fetch(url, {method, headers, body})` → `{status, ok, headers, text(), json()}`, `secret("token")` (a stand-in Rattleboard fills in only in a fetch's URL or headers: the script never sees the value), `hasSecret`, `hmac(algo, key, data)`, `store` (16 KB of JSON kept between runs), and `log`.
- **It returns** text (laid out like a template, with colour codes), a card (`{text}`, `{characters: [[…]]}` or `{pages: [...]}`, with `color`, `align`, `link`, `priority`, `id`, `dwell`), `{items: [...]}` (shown like a feed: each new item once), or `null`. Since 0.13.0 a card can carry `dots`, a picture or clip for flip-dot boards drawn with `ctx.canvas()` and `ctx.clip()`; the manifest then says `"displays": ["flap", "dots"]`.
- **The sandbox:** a fresh QuickJS runtime each run, 16 MB of memory, 250 ms of JavaScript (waiting for the network doesn't count), 15 s in all, at most 5 fetches of up to 2 MB, `https://` (or `http://` on your own network), no cookies. No `import`, `eval`, timers, files, environment or other plugins' data. Errors show in the source's settings and preview, with the last run's time and log.
- `script` is the file next to the manifest: Import both files together (or drop both). A plugin link or the community directory fetches it from beside the manifest. A single-file plugin can carry its code in `"scriptInline"` instead.
- Script plugins need no approval (unlike command plugins), and can be installed over the API. The 32-bit ARM image of Rattleboard Web doesn't run them; `/rattleboard/info` lists `"scripts"` in `features` where they run.

The community repository's [contributor guide](https://github.com/slastrina/rattleboard-plugins/blob/main/CONTRIBUTING.md#script-plugins-080-and-later) has the whole API, the limits, six examples and how to test one with `plugin_card`.

### Sharing plugins

- **Import:** drop a `.rattleboard-plugin.json` file on Settings → Sources, or choose it with **Import…**. In **Add source…**, a `rattleboard://plugin?url=https://…` link shows what the plugin is and asks before installing it (command plugins are refused from links).
- **Export:** a plugin's manifest, or one source with its settings (never its secrets), saved to your Downloads folder.
- Examples in [`plugins/examples`](plugins/examples): [Hacker News](plugins/examples/hacker-news.rattleboard-plugin.json) (RSS), [ISS position](plugins/examples/iss-position.rattleboard-plugin.json) (a keyless JSON API) and [git status](plugins/examples/git-status.rattleboard-plugin.json) (a command; change the folder in `args` to your repository's).

### Community plugins

**Settings → Sources → Community plugins** is a directory of plugins from [github.com/slastrina/rattleboard-plugins](https://github.com/slastrina/rattleboard-plugins), each one reviewed before it's listed.

- Search by name, description or tag, or pick a tag. Each plugin shows who made it, what kind it is, whether it needs a key, and **Installed** or **Update available** if you have it already.
- Open one to see its version and license, the addresses it contacts, the settings and secrets it asks for, its README and a sample card on a board the size of yours. **Install** fetches its manifest and asks first, the same as a plugin link; then **Add to rotation** puts it on the board.
- The list is kept for a day; **Refresh** fetches it again. Rattleboard only ever reads from (and opens) addresses in that repository, and the directory never carries command plugins.
- **Plugin updates.** Once a day (and whenever you open Community plugins) Rattleboard compares the plugins you installed from the directory with the directory's versions. When some are newer, **Plugin updates (N)…** appears under the app's own update item in the menu-bar / tray menu, and **Settings → Sources** shows *N plugin updates available · Review*. **Review** lists each one: the version you have and the new one, what changes against the installed plugin (addresses added or removed, new or removed settings and secrets, a change of kind, whether its script changed) and a link to its README on GitHub. **Update** asks first, the same as installing, then installs it in place: your sources keep their settings and keys, and the new manifest is checked again. **Skip this version** stops asking until a newer one comes out. **Update all** is only offered when no update reaches new addresses or asks for new secrets; those are confirmed one at a time. An update that needs a newer Rattleboard says so (*Needs Rattleboard X or later*) and isn't offered. Nothing is ever updated without you saying so, and plugins installed from a link or a file aren't checked. Turn **Plugin updates** off in **Settings → Behavior** to stop the checks.
- To share a plugin of your own, see the repository's [contributor guide](https://github.com/slastrina/rattleboard-plugins/blob/main/CONTRIBUTING.md).

### Sources API

Rattleboards with sources (protocol 3, `"sources"` in `features`) can be set up remotely, from the phone apps for example. Every request needs the API key, and CORS is open as for the other endpoints.

| Request | Body | Response |
| --- | --- | --- |
| `GET /rattleboard/sources` | — | `{"plugins": [...], "rotation": [...], "quietHours": {...}, "holdMinutes": 30, "flipsPerHour": 30, "alertSeconds": 60, "shuffle": false, "showWhileMirroring": false, "clock24": false, "targets": ["this"], "status": {...}}`. Each source's secrets appear only as `{"token": {"set": true}}`. |
| `PUT /rattleboard/sources/rotation` | `{"rotation": [...]}` and/or any of the settings above | `200` and the same as `GET`; `400` with what's wrong. Command sources can't be added or turned on here (`403`). |
| `POST /rattleboard/sources/plugins` | A manifest | `201 {"status":"ok","id":"…"}`; `400` if invalid; `403` for a command plugin |
| `DELETE /rattleboard/sources/plugins/{id}` | — | `204`, along with its sources and their secrets; `400` for a built-in |
| `PUT /rattleboard/sources/instances/{id}/secrets` | `{"token": "…"}` (`""` clears one) | `204`. The value goes to the credential store and is never sent back. |
| `GET /rattleboard/sources/preview/{id}` | — | `{"characters": [[…]], "pages": [...], "reason": "…"}`: what it would show now, at this board's size. `?refresh=1` fetches its feed or API again first (not more than once every 5 s) |
| `GET /rattleboard/sources/upnext` | — | `[{"at": 1792323882607, "instanceId": "…", "title": "Weather", "reason": "Ambient"}, …]` |
| `POST /rattleboard/sources/next` | — | `{"status":"ok"}`: moves the rotation on now |

A source in the rotation looks like this (`plugin` is a plugin's id; the rest is optional):

```json
{"id": "weather", "plugin": "rattleboard.weather", "name": "Weather", "enabled": true, "weight": 1, "dwell": "5m",
 "schedule": {"days": ["sat", "sun"], "from": "07:00", "to": "12:00"}, "settings": {"city": "Melbourne", "units": "celsius"},
 "chip": "yellow", "include": [], "exclude": [], "alertWords": [], "popup": 5}
```

`popup` is how many seconds its card pops the board up for (0 to 600; 0 never pops it up, and leaving it out uses the board's own time).

```sh
# A clock, the weather and a countdown, with quiet hours
curl -X PUT http://127.0.0.1:7070/rattleboard/sources/rotation \
  -H "X-Vestaboard-Local-Api-Key: $RATTLEBOARD_KEY" \
  -d '{"rotation": [
        {"plugin": "rattleboard.clock", "dwell": "2m"},
        {"plugin": "rattleboard.weather", "settings": {"city": "Melbourne"}},
        {"plugin": "rattleboard.countdown", "settings": {"title": "Sam'"'"'s birthday", "date": "1990-10-30", "yearly": true}}
      ], "quietHours": {"enabled": true, "from": "22:00", "to": "07:00"}}'

curl http://127.0.0.1:7070/rattleboard/sources/upnext -H "X-Vestaboard-Local-Api-Key: $RATTLEBOARD_KEY"
curl -X POST http://127.0.0.1:7070/rattleboard/sources/next -H "X-Vestaboard-Local-Api-Key: $RATTLEBOARD_KEY"
```

## Transitions

| `strategy` | Flaps start |
| --- | --- |
| `classic` (default) | all together |
| `column` | left to right, a column per step |
| `reverse-column` | right to left |
| `edges-to-center` | from the outer columns in to the middle |
| `row` | top to bottom |
| `diagonal` | from the top-left corner, along diagonals |
| `random` | in a random order of tiles |

`step_size` (1–40, default 1) is how many columns, rows, diagonals or tiles start together, and `step_interval_ms` (1–5000, default 120) is the time between steps. An unknown strategy, or a value out of range, is a `400`.

## Compose

Open **Compose…** from the tray menu or **Settings → Boards**.

- **Text** lays out what you type exactly as a board lays out posted text, and previews it in flaps as you type. `{r}` `{o}` `{y}` `{g}` `{b}` `{v}` `{w}` `{k}` (or `{63}`–`{70}`) add colour chips.
- **Grid** lets you paint tiles: pick a letter, symbol or colour chip and click or drag across the board, or click a tile and type.
- **Transition** picks how the message flips in, and **Replay** shows it again.
- **Sequence:** **Add frame** turns the message into a list of frames. Each frame has its own hold and transition, and frames can be reordered, duplicated and deleted. **Preview** plays the sequence in Compose without sending anything.
- **Drafts** are saved in `drafts.json`, never with keys.
- **Recent** lists the last 50 messages sent from Compose. Each can be sent again, to the last board used or another, or edited. The tray menu also offers **Send this to <board>** for the board you sent to last.
- A layout is always sent exactly as drawn. If it was made for a board of another size, Compose says so; the receiving board centres it.

**Send to** picks **This board**, **All boards**, a group or one saved board, and the editor takes the board's size. For boards that match each message (this one, by default, and other Rattleboard desktops), **Message size** picks the size to send at; Compose remembers it.

- **This board** shows the message here, like a message sent to the API server.
- **Another Rattleboard** gets the message on its API, and a sequence is handed to it to play by itself.
- **A real Vestaboard** gets each message through its Local API or the Cloud API, at least 5 s apart on the Local API and 15 s apart on the Cloud, as Vestaboard's limits require; a message sent sooner waits its turn. For a sequence, this computer sends frame after frame.
- **A group, or all boards:** every board gets the message at once, each laid out for its own size: text is laid out per board, and a grid is centred on fixed-size boards of another size. Compose lists how each board took it (sent, queued, rate-limited or failed, with **Retry**), and one board failing never holds up the others. A sequence plays on all of them, with one status line and **Stop all**.

### Saved boards

**Settings → Boards** lists the boards you can send to. Add one in any of these ways:

- **Nearby:** Rattleboards that announce themselves on your network (TVs, other computers). Pick one and enter its key.
- **By address:** a Rattleboard's address and API key, or a Vestaboard's IP address and Local API key. Rattleboard asks `GET /rattleboard/info` to tell which it is.
- **Pair link:** paste a `rattleboard://pair?…` link from another Rattleboard. Rattleboard shows which board it is and asks before adding it.
- **Cloud:** a Vestaboard's Cloud API token.

Each board can be renamed or removed. Removing it deletes its key from the credential store.

**Groups** are named sets of boards, such as "Downstairs", to send to at once. A board can be in any number of groups. They're kept in `groups.json` (just names and board ids).

## Focus and Do Not Disturb

**Settings → Behavior → During a Focus or call** (Do Not Disturb on Windows and Linux) decides what a new message does while you don't want to be interrupted:

- **Hold pop-ups** (the default): the board still changes, and a pinned widget shows each message as usual, but the pop-up stays hidden, the flaps make no sound, and the tray icon shows its dot. The tray menu says "Focus on — holding pop-ups". When the Focus ends, one pop-up shows the latest message with "3 messages while you were focused"; click that line for Message history.
- **Mute sound only**: pops up as usual, without the flap sound.
- **Ignore Focus**: nothing changes.

**Calls and slideshows** (on by default) counts a call or a presentation as a Focus: while another app is using the microphone or the camera (a Teams or Zoom meeting, a Slack huddle, Meet in a browser, FaceTime), or a Keynote or PowerPoint slideshow fills a display (macOS). The tray menu then says, for example, "In a call (Microsoft Teams) — holding pop-ups", and afterwards "3 messages while you were busy". A call counts for 20 seconds after the microphone and camera go quiet, so rejoining or switching headsets doesn't let a pop-up through. Rattleboard only asks whether a device is in use, never what it hears or sees, and needs no permission for it:

- **macOS:** Core Audio's list of the processes taking input (macOS 14 and later; Siri, dictation, Voice Control and screen recordings don't count; before 14, any running microphone does), Core Media IO for cameras, and the window list for a slideshow covering a display.
- **Windows:** the privacy settings' record of which apps are using the microphone or camera (`CapabilityAccessManager\ConsentStore`). PowerPoint's slideshow is a full-screen app, which Windows reports already.
- **Linux:** PulseAudio or PipeWire recording streams (`pactl list source-outputs`), other than level meters and output monitors.

**Let alerts through** (on by default) lets Sources [alerts](#priorities) and messages sent with `"priority": "alert"` ([API](#notifications), or an agent's `send_message` and `show_status`) pop up anyway. A **full-screen** board ignores Focus, as a kiosk should, unless **Full screen too** is on.

How Rattleboard knows:

- **macOS 12 and later:** the Focus status API. macOS asks once whether Rattleboard may see your Focus status, and only reports a Focus whose **Share Focus Status** is on (System Settings → Focus → Focus Status). The release build is signed with the Communication Notifications entitlement that macOS requires for this; builds without it (from source, for example) only go by calls and slideshows.
- **Windows:** full-screen apps and games, presentation mode, quiet time, and Windows 11 Focus sessions, through documented APIs (`SHQueryUserNotificationState`, `FocusSessionManager`). Rattleboard's own full screen doesn't count. Windows may not report Do Not Disturb switched on by hand.
- **Linux:** GNOME's Do Not Disturb (`org.gnome.desktop.notifications show-banners`) and KDE Plasma's (the notification server's `Inhibited` property). Other desktops don't report it.

Rattleboard checks every 5 seconds, so a Focus or a call can take that long to take effect.

### Pausing pop-ups

To hold pop-ups whenever you like, choose **Pause pop-ups** in the tray menu: **For 1 hour**, **For 2 hours** or **Until I resume**. While paused, Rattleboard still takes every message, from the API, agents (MCP), Sources and notifications, and keeps it in Message history. A pinned or full-screen board still shows each message, silently, but nothing pops up or makes a sound, alerts included. A pop-up already on screen goes away when you pause.

The top of the tray menu says "Pop-ups paused until 3:40 PM" and how many messages are waiting; click it to resume. When the pause ends, one pop-up shows the latest message with "3 messages while paused". A pause carries on through a restart, and if a Focus is still holding pop-ups when it ends, you get one summary once both are over.

## Notification forwarding (Windows)

On Windows, **Settings → Notifications** puts notifications from the apps you choose on this board or a saved one.

- **Allow access…** asks Windows for permission to read notifications. You can change this later in Windows Settings → Privacy & security → Notifications.
- Apps show up in the list once they've sent a notification; tick the ones to forward. **Show on** can be this board, a saved board, a group or all boards.
- **Hide content** shows only which app it's from. **Quiet hours** pauses forwarding, for example overnight.
- **Go back after** puts the previous message back after a while, but only if the board still shows the notification. On this board it's a timed [notification](#notifications), so what comes back isn't counted as a new message.

macOS has no supported way for apps to read other apps' notifications, so this setting doesn't appear there.

## Building from source

Prerequisites: [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) 18+, and the [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your platform (on Windows, WebView2 and the MSVC build tools; on Debian or Ubuntu, `sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libdbus-1-dev libxdo-dev`).

```sh
npm install
npm run dev      # run with hot reload
npm run build    # produce installers in target/release/bundle
cargo test --workspace
```

The Rust code is a Cargo workspace: the desktop app in `src-tauri`, the board engine it shares with Rattleboard Web in `crates/rattleboard-core`, the Rattleboard Web server in `crates/rattleboard-web`, and the Windows screen saver in `crates/rattleboard-saver`.

The screen saver is built while bundling (`node scripts/build-saver.mjs`, Tauri's `beforeBundleCommand`):
- **macOS:** `saver/macos/RattleboardSaver.swift` becomes `Rattleboard.saver`, which goes into the app's Resources. It draws the board natively with Core Animation: inside macOS's screen saver host a web view counts as hidden, and WebKit suspends it.
- **Windows:** `crates/rattleboard-saver` becomes `Rattleboard.scr`, which shows `src/saver.html` in WebView2.

To try it without installing: on macOS, `node scripts/build-saver.mjs`, then load the bundle from `target/saver`. Anywhere, `cargo run -p rattleboard-saver -- /s` opens it in a window. Debug builds run the feed without installing with `RATTLEBOARD_PROFILE=<name> RATTLEBOARD_SAVER_FEED=1`. To build and run Rattleboard Web locally:

```sh
docker build -f crates/rattleboard-web/Dockerfile -t rattleboard-web .
docker run --rm -p 7070:7070 -v rattleboard:/data rattleboard-web
# or without Docker
RATTLEBOARD_DATA=./web-data cargo run -p rattleboard-web
```

To try changes without touching your own settings and keys, run a debug build with `RATTLEBOARD_PROFILE=<name>`: it uses config and data folders of its own (`…rattleboard.<name>`) and keeps its keys in a `secrets.json` there instead of the credential store. Profiles can run side by side (give each its own API port), and `RATTLEBOARD_OPEN=settings/sources` opens a window at launch. `RATTLEBOARD_FAKE_FOCUS=on` (or `off`, or `call` for a call, or the path of a file holding one of those, read every second) stands in for the system's [Focus](#focus-and-do-not-disturb) state, to try holding pop-ups without touching yours. Release builds ignore all three. `cargo test -p rattleboard live_focus -- --ignored --nocapture` prints what this computer reports (`live_calls` for calls).

The UI is plain HTML, CSS and JavaScript in `src/`, with no bundler. The desktop's Rust side, in `src-tauri/src/`, handles polling, the tray icon and window placement; the engine in `crates/rattleboard-core/src/` does everything that doesn't touch a window.

| Path | What it is |
| --- | --- |
| `src/demo.js` | The demo played when you choose a kind of board in Settings |
| `src/shared/split-flap.js` | The `<split-flap-board>` web component: flap animation and sound |
| `src/board.*` | The floating board window |
| `src/tray.*` | The menu-bar / tray popover |
| `src/panel.*` | Settings, Message History and first-run setup |
| `src/compose.js` | Compose: the editor, sequences and drafts |
| `src/sources.js` | Settings → Sources |
| `crates/rattleboard-core/src/vestaboard.rs` | Local and Cloud API clients, text layout, transitions, plus demo messages |
| `crates/rattleboard-core/src/server.rs` | The built-in Vestaboard-compatible API server and the `/rattleboard/` endpoints |
| `crates/rattleboard-core/src/sequence.rs` | Sequence validation |
| `crates/rattleboard-core/src/boards.rs` | Saved boards, pair links, network discovery |
| `crates/rattleboard-core/src/send.rs` | Groups, and sending to several boards at once |
| `crates/rattleboard-core/src/sources.rs` | The sources engine: rotation, priorities, calm rules, Up next |
| `crates/rattleboard-core/src/plugins.rs` | Plugin manifests, placeholders, fetching, feed and calendar parsing, commands |
| `crates/rattleboard-core/src/script.rs`, `script_prelude.js` | Script plugins: the QuickJS sandbox, its limits, fetch and secrets, checking results (tests in `tests/script_conformance.rs` run the shared vectors) |
| `crates/rattleboard-core/src/builtins.rs` | Clock, countdowns, weather, message and quote of the day |
| `crates/rattleboard-core/src/cards.rs` | Laying cards out for any board size |
| `data/quotes.json` | The public-domain quotes, shared with the phone and TV apps |
| `plugins/examples/` | Example plugins |
| `src-tauri/src/notify.rs` | Notification forwarding (Windows) |
| `src-tauri/src/fullscreen.rs` | Full screen: picking the display, keep-awake, hiding the pointer |
| `crates/rattleboard-core/src/secrets.rs` | OS credential store (or a 0600 file, for Rattleboard Web) |
| `crates/rattleboard-core/src/settings.rs` | The desktop's settings, board size presets |
| `crates/rattleboard-web/` | Rattleboard Web: the headless server, its board page (`web/`) and Dockerfile |

### Releasing

Pushing a version tag builds the macOS (universal), Windows and Linux x86_64 and arm64 (`.deb`, AppImage) installers in GitHub Actions and attaches them to a GitHub Release, and publishes the Rattleboard Web image to Docker Hub (`slastrina/rattleboard-web`, when the `DOCKERHUB_TOKEN` secret and `DOCKERHUB_USERNAME` variable are set) and to `ghcr.io/slastrina/rattleboard-web`, for amd64, arm64 and arm/v7. The macOS build is signed and notarized when the Developer ID secrets listed in `.github/workflows/release.yml` are set on the repository.

```sh
git tag v0.9.1 && git push origin v0.9.1
```

## Support Rattleboard

Rattleboard is free and open source. If it's earned a spot on your desk or your wall, you can [buy me a coffee on Ko-fi](https://ko-fi.com/slastrina). Settings and the tray menu link there too, next to [iokig.com/rattleboard](https://www.iokig.com/rattleboard).

## Credits

- Flap typeface: [Barlow Semi Condensed](https://github.com/jpt/barlow) by Jeremy Tribby, SIL Open Font License 1.1 (`src/fonts/OFL.txt`)
- Built with [Tauri](https://tauri.app)

## License

[MIT](LICENSE)
