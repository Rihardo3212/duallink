<p align="center"><img src="assets/logo.png" width="96" alt="DualLink icon"></p>

<h1 align="center">DualLink</h1>
<p align="center">Download over your <b>Ethernet</b> and your <b>phone hotspot</b> at the same time - in qBittorrent, Free Download Manager, JDownloader, IDM, Firefox and other apps.</p>

<p align="center"><img src="docs/screenshot.png" width="680" alt="DualLink window: Ethernet and hotspot flow into one combined speed, which flows on to the apps"></p>

## How it works

Downloads use many connections at once: a torrent talks to dozens of peers, and Free Download Manager
splits a file into pieces that download in parallel. DualLink runs a small proxy on your PC; your download
app sends its connections through it, and DualLink sends each one out over either Ethernet or the hotspot.
A single torrent or a single file therefore uses both internet connections.

- **Picks the faster connection automatically.** DualLink measures the download speed per connection
  on each link every few seconds and sends more new peers to the faster one. The slower link always keeps
  at least 15%, so it is still measured. A link that hasn't carried data yet counts as "unknown", not "slow".
- **Moves idle peers.** Peers that have been idle for 90 s on the slower link are reconnected and
  land on the faster one.
- **Sets up qBittorrent for you.** When DualLink is turned on, it points qBittorrent at the proxy
  and reconnects running downloads. When it is turned off, your original qBittorrent settings are restored.
  If qBittorrent starts later than DualLink, it is picked up within seconds.
- **Mobile data limit.** Optionally stop using the hotspot after a set amount of data. The rest
  continues over Ethernet.
- **Follows your connections.** Adapters are remembered by name, so if your phone reconnects with a new
  IP, is unplugged, or comes back (even on another USB port), DualLink adapts within seconds. You can turn
  it on before plugging in the phone, and the hotspot joins automatically.
- **More than two connections.** Add up to two extra connections (Wi-Fi, a second phone, ...) in
  **Settings › Connections**; DualLink balances across all of them.
- **See where your download goes.** The Overview draws your connections flowing together and on to your apps.
  A thicker line means more: more speed on the left, more connections on the right. Apps that have worked
  before are remembered, so you can see a setup is right without testing.
- **Turns on by itself.** When your phone's hotspot connects, DualLink switches on (optional: also when it starts).
- **Speed test** (under **Tests**). Measures each connection on its own, and DualLink uses the result to favour the faster one.
- **Remembers which link is faster** between sessions, so balancing is right from the first second.
- **In-app updates.** When a new release is published, DualLink shows what's new and updates itself with one
  click: it downloads and checks the new version, switches off safely, installs it and starts again.
- **Traffic check** (under **Tests**). Shows which programs are connected through DualLink, which ones connect directly
  around it, and how much traffic Windows sees on each connection compared with what DualLink carries, and how many
  connection attempts worked on each one.
- **IPv4 and IPv6.** Apps that hand DualLink an IPv6 address are split over both links too.
- **Light or dark** like the rest of Windows, and usable with only the keyboard.
- **Light on your PC.** While DualLink sits in the tray only its small engine runs (about 12 MB of memory).
  The window is a separate process (about 30 MB) that exists only while it's open; closing it gives that
  memory back. At ~14 MiB/s over 80 connections the proxy uses about 10 % of one CPU core and can relay over
  1 GiB/s, and network information comes straight from Windows (no helper programs started in the background).
- Runs in the system tray, shows a live speed graph, and can start with Windows.

## Apps

DualLink starts with no apps. Add the ones you use with **+ Add an app** on the Overview; each one shows its setup
steps. An app's switch pauses it. Click the app to see its steps again, or to remove it.

| App | Setup |
|---|---|
| **qBittorrent** | Automatic once added. DualLink applies the proxy when you turn it on and restores your settings when you turn it off. Needs qBittorrent's Web UI: click qBittorrent on the Overview for the steps and a connection test. |
| **Free Download Manager** | Click FDM on the Overview for the steps. Once: in FDM open **☰ › Settings › Network**, choose manual proxy configuration, type **SOCKS5**, address `127.0.0.1`, port `1080`. Leave it like that. While DualLink is off it passes FDM's downloads through over your normal connection, and when it's on, each file's pieces are spread over both links. Keep DualLink running (tray / Start with Windows); if it's closed, FDM can't download. |

**JDownloader, Internet Download Manager, Firefox** and **any other app with a SOCKS5 proxy setting** work the
same way as FDM - add them with **+ Add an app**, which shows the steps for each.

## Install

1. Download **`DualLink-Setup-x.y.z.exe`** from the [Releases](../../releases) page and run it. It installs for your user
   only (no administrator prompt) with a Start menu entry, an optional desktop shortcut and an uninstaller.
   Updating from 1.x works from inside DualLink; your settings are kept.
2. **If you use qBittorrent:** add it in DualLink with **+ Add an app**, then (once) in qBittorrent open **Tools › Options › Web UI**, tick
   **Web User Interface (Remote control)** (port 8080), tick
   **Bypass authentication for clients on localhost**, and click OK.
3. Connect Ethernet and your phone hotspot (USB tethering or Wi-Fi), start DualLink, and press **Turn on**.

> Windows may show a SmartScreen warning because the .exe isn't code-signed. Click
> **More info › Run anyway**, or build it yourself from source (below).

## Good to know

- **Mobile data:** if your hotspot is the faster link, most of the download goes over it. On a capped plan,
  set a limit in Settings (off by default). Turning DualLink off also ends the downloads still running over
  the hotspot, so no more mobile data is used; most apps continue them over Ethernet by themselves.
- **TCP peers:** peer downloads use TCP so they can be balanced across both links. uTP is turned off while
  DualLink is on.
  Other peers also can't connect in to you (outgoing connections work as normal).
- **DHT and UDP trackers work through DualLink.** This small, low-bandwidth traffic is kept on
  Ethernet (or the hotspot if Ethernet is unavailable), so qBittorrent finds as many peers as without DualLink.
- More peers means a better split: DualLink raises qBittorrent's connection limits to at least 500 / 200 per torrent.
- **FDM and websites:** a file is only spread over both links if the server allows split downloads. Some file
  hosts tie a download link to one IP address and may refuse the hotspot's pieces; for those, switch DualLink off.

## Troubleshooting

| Problem | Fix |
|---|---|
| qBittorrent says "Not set up yet" | Turn on qBittorrent's Web UI (Install, step 2), then click qBittorrent on the Overview and press **Test connection**. |
| qBittorrent says "Needs its Web UI password" | Click it, open *Using a different port, or a Web UI password?* and enter the username and password, or tick *Bypass authentication for clients on localhost*. |
| Hotspot shows connections but stays at 0 B/s | In an admin PowerShell run `netsh interface ipv4 set interface "<hotspot adapter name>" weakhostsend=enabled`, then turn DualLink off and on. |
| qBittorrent still can't be reached although the Web UI is ticked | qBittorrent's **IP address** field must be just `127.0.0.1` (or `*`), not a full `http://...` address. |
| A download uses only one link | DualLink splits *connections*, and one connection can only use one link. Run **Check traffic** under Tests to see how many connections the app opened. In FDM, pause and resume the download, and check *Maximum number of connections per server* in Settings › Traffic Limits for the mode you're using. Some servers allow only one connection per file. |
| Numbers don't match Task Manager | Run **Check traffic** under Tests: it lists programs that go around DualLink. |
| FDM downloads fail | Make sure DualLink is running (tray icon). If you changed DualLink's proxy port, change it in FDM too. |
| "Could not listen on port 1080" | Another program uses that port. Pick a different proxy port in Settings. |
| Hotspot not in the list | Connect the phone first, then press **Refresh the list** in Settings. A remembered but unplugged connection shows as *(not connected)*. |

## Build from source

Requires Windows 10/11 and [Rust](https://rustup.rs) (which asks for Visual Studio's *Desktop development with
C++* build tools). Inno Setup is only needed for the installer.

```bat
git clone https://github.com/<you>/DualLink.git
cd DualLink
build.bat                 :: run the tests, build DualLink and its window (and the installer, with Inno Setup)
cargo run -p duallink-engine      :: or run the engine straight away - it opens the window built next to it
```

Every push to GitHub runs the tests on Windows and builds the installer `DualLink-Setup-x.y.z.exe`
(made with [Inno Setup](https://jrsoftware.org/isinfo.php) from `installer/DualLink.iss`). You can find them under
**Actions › latest run › Artifacts**. To publish a release, set the version in `Cargo.toml` and push a tag:

```bash
git tag v2.0.0
git push origin v2.0.0
```

## How it's put together

DualLink is written in Rust and runs as two programs:

- **The engine** (`DualLink.exe`; `--minimized` when it starts with Windows) does all the work: the
  proxy, balancing, qBittorrent set-up, notifications and the tray icon.
- **The window** (`DualLinkWindow.exe`, made with [Slint](https://slint.dev)) is started by the engine when you
  open DualLink and ends when you close it. It asks the engine for everything over a small local API
  (`127.0.0.1` only, with a random port and a secret token written to `%APPDATA%\DualLink\engine.json`;
  requests from web pages are refused).

```
common/                    shared by both programs: single instance, clipboard, paths
engine/src/main.rs         entry point (engine, --cleanup)
engine/src/service.rs      wires everything together, opens/closes the window, answers the window's requests
engine/src/api.rs          the local control API the window talks to
engine/src/tray.rs         tray icon straight from the Windows API
engine/src/proxy.rs        SOCKS5 proxy + automatic balancing
engine/src/controller.rs   settings, on/off, statistics, traffic check
engine/src/qbt.rs          qBittorrent Web UI setup/restore
engine/src/speedtest.rs    per-link speed test
engine/src/updates.rs      update check against GitHub Releases
engine/src/diag.rs         which programs use DualLink, and which go around it
engine/src/net.rs          adapters, TCP connections and program names straight from Windows
window/ui/                 what the window looks like (Slint): a file per page, plus dialogs.slint and widgets.slint
window/src/                what the window does; demo.rs is the made-up data for --demo
assets/                    icons and the font
installer/DualLink.iss     Windows installer script
```

Tests live next to the code (`cargo test --workspace`; they run on Windows in CI).

Every build on GitHub also starts the built app, measures the memory of the engine and the window, takes
screenshots and writes the numbers to the run's summary page. The window can photograph all of its own
screens: `DualLinkWindow.exe --demo --screenshots shots` (made-up data) or `--screenshots shots` (your running
DualLink, read-only). `--theme light` or `--theme dark` forces a theme.

Settings are stored in `%APPDATA%\DualLink\config.json`. That includes the qBittorrent Web UI password,
if you enter one, in plain text. Nothing leaves your PC: the proxy only listens on 127.0.0.1.

## License

MIT. The window uses [Slint](https://slint.dev) under its royalty-free desktop license, which is why
Settings has a small "Made with Slint" note. The font is
[Barlow](https://github.com/jpt/barlow), under the SIL Open Font License (`assets/fonts/Barlow-OFL.txt`).
