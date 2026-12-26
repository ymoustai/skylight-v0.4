<div align="center">

<img src="crates/skylight/assets/logo.svg" alt="" width="96">

# Windows Island

**A lightweight, native island for the top of your Windows 11 desktop.**

[![Latest release](https://img.shields.io/github/v/release/ymoustai/skylight-v0.4?label=release)](https://github.com/ymoustai/skylight-v0.4/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
![System](https://img.shields.io/badge/runs%20on-Windows%2011-informational)

[Download](#download) · [Install](#install) · [Documentation](#documentation) · [Privacy](#privacy) · [Build](#build) · [Contributing](#contributing)

<a href="https://www.producthunt.com/products/skylight-5?embed=true&utm_source=badge-top-post-badge&utm_medium=badge&utm_campaign=badge-skylight-5"><img src="https://api.producthunt.com/widgets/embed-image/v1/top-post-badge.svg?post_id=1379889&theme=neutral&period=daily" alt="Skylight, #3 Product of the Day on Product Hunt" width="250" height="54"></a>

<img src="docs/images/desktop.jpg" alt="A desktop with the open island at the top, showing a song, its controls and the volume" width="820">

</div>

One bar shows your music with a live waveform, and your AI usage limits. It opens for the rest
when you point at it, and gets out of the way of your windows.

## Features

- **Music:** controls, synced lyrics, every player in one place, and a volume for each app.
- **AI tools:** usage limits, sessions and replies. Answer questions and permission requests from the island.
- **Builds and tests:** put `sky` in front of a command to see when it passes or fails.
- **Calls:** time, volume and mute while your microphone is in use, and who is talking.
- **Alerts:** battery, low memory, Bluetooth devices that move as they connect, with the battery of each earbud and the case, and notifications from the apps you pick.
- **Focus timer:** work and break rounds, which can pause your music.
- **To-do:** a short list for today, with tasks that come back every day.
- **Plugins:** browse cards that others made, or [make your own](docs/plugins.md) in any language.
- **Your bar:** add the time, date, battery, tasks left and your own emoji or picture.
- **Your look:** sixteen themes, among them Ribbon, Angel, Christmas, a snow globe with a tree and lights, and Edgerunners, Spider-Man and
  Hunter x Hunter, each with a picture of its own. Choose a floating island or a notch, round or cut corners,
  the colour and width of the outline, and your own picture, zoomed and placed as you like.
- **A pet:** choose one of eleven pixel animals, among them a capybara, a fox and a red panda, to live on the bar. It
  dances to your music, cheers or sulks after a build, naps when nothing happens, and now and then plays a game
  that only it knows: the capybara takes a bath, the otter juggles. Off until you choose one.
- **Out of the way:** it can hide while an app window is where it sits, and comes back when that is gone.

| Edgerunners | Spider-Man | Hunter x Hunter |
|:---:|:---:|:---:|
| <img src="docs/images/theme-edgerunners.png" alt="The open island in the Edgerunners theme, yellow with cut corners" width="260"> | <img src="docs/images/theme-spider.png" alt="The open island in the Spider-Man theme, red with two cut corners" width="260"> | <img src="docs/images/theme-hunter.png" alt="The open island in the Hunter x Hunter theme, green with cut corners" width="260"> |

It is written in Rust and small: about 5 MB of memory at rest on Windows, and 10 to 20 MB while you use it.

## Download

| | Windows |
|---|---|
| **Installer** | [SkylightSetup.exe][exe] |
| **Portable** | [skylight.zip][zip], with scripts |
| **Needs** | Windows 11 |
| **Processor** | Intel or AMD, 64-bit |
| **Guide** | [Windows guide](docs/windows.md) |

[All releases](https://github.com/ymoustai/skylight-v0.4/releases) · [Checksums][sums]

## Install

### Windows

Open [SkylightSetup.exe][exe]. No administrator rights needed. Windows may warn you, because the
programs are not signed.

[Full Windows guide](docs/windows.md): scripts, updating, removing, problems

> [!NOTE]
> Skylight asks before connecting to an AI tool for the first time. If you choose **Connect**,
> it saves a copy of the tool's settings, then adds a few entries.
> [What it adds, and how to turn it off](docs/ai-tools.md#connecting).

## First steps

| Do this | To |
|---|---|
| Hover | Open it. Move away to close |
| Scroll sideways, or drag it, while it is open | Switch activity |
| Click the gear beside the open island | All settings |
| Right-click | Quick settings, and quit |
| Rest the pointer on the middle of the top edge | Call it back while it is hidden |
| Ctrl+Alt+I | Open or close it from anywhere |

The [user guide](docs/guide.md) has the rest.

<div align="center">
<img src="docs/images/settings.png" alt="The settings window with fourteen themes and colour sliders" width="640">
</div>

## Documentation

| Your system | |
|---|---|
| [Windows](docs/windows.md) | Install, update, remove, files, problems |

| Using it | |
|---|---|
| [User guide](docs/guide.md) | Gestures, look, music, lyrics, alerts, focus timer, shortcuts, `sky` |
| [AI tools](docs/ai-tools.md) | Usage, answering from the island, connecting |
| [Plugins](docs/plugins.md) | Adding cards, and making your own |
| [Calls](docs/calls.md) | Mute and volume, who is talking, setting up Discord |

| Working on it | |
|---|---|
| [Building](docs/building.md) | Windows tools, folders, packing a release |
| [Contributing](CONTRIBUTING.md) | How to help, and what matters here |
| [Security](SECURITY.md) | Reporting a problem privately |

## Privacy

**AI tools.** Replies of finished sessions, questions, and commands waiting for your permission, go from the
tool to the island on this PC only. What you write back goes only to the tool you answer. All of it
is kept in memory, never saved. Prompts and account tokens are never passed on. Settings can turn reply text off, or hide
the island from screen sharing.

**Voice chat.** The voice chat app tells the island who is in your channel and who is talking. This is
never saved, and the island does not hear or record the call. Pictures come from the
chat service. The sign-in is kept encrypted for your Windows account until you turn this off or uninstall.

While the second step of its setup guide is open, coming back to the settings window looks at the
clipboard once for an app ID, which is a long number. Anything else is ignored and never kept.

**Glass.** The island looks at the part of the screen behind it. That picture is blurred, kept
in memory only, and replaced many times a second.

**Chat messages.** The text of a chat message is dropped as its notification is read, and is neither shown nor saved.
The photo of who wrote comes from a file of the chat app on this PC, which the list of
notifications that Windows keeps points to. Nothing is sent anywhere.

**To-do.** Tasks are saved in a plain file on this computer and never sent anywhere.

**Plugins.** These are programs made by others, which can read your files and use the internet. None runs
until you turn it on. [What to know before you do](docs/plugins.md#is-it-safe)

**Browsing plugins.** When you open "Browse plugins", Skylight gets the public list, the logos, and what you install
from GitHub. While something from the list is installed and on, it gets the list once a day to look for new versions. Turn that off
in the settings. As with any download, GitHub sees your internet address. Nothing else is sent.

**Lyrics.** Synced lyrics send the song title, artist and length to an online lyrics
service. Turn them off in settings. Titles from a web
browser are not sent unless you made the browser your favourite player.

**Updates.** The island asks GitHub after it opens, and then once a day, which release is the newest. The request
says nothing about you or your version. A new version is only downloaded and installed when you click
**Update**. Turn the question off with **Check for updates**, under **General** in the settings.

## Build

You need [Rust](https://rustup.rs), and:

| Windows |
|---|
| The MSVC toolchain and the Windows 11 SDK |

```sh
git clone https://github.com/ymoustai/skylight-v0.4.git
cd skylight-v0.4
cargo build --release --workspace
```

The programs are then in `target/release`. [Building](docs/building.md) tells how to install your
build, where things are, and how a release is made.

## Contributing

Bug reports, ideas and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) tells how.
[Report a bug or share an idea](https://github.com/ymoustai/skylight-v0.4/issues/new/choose), but report
security problems privately, as [SECURITY.md](SECURITY.md) describes.

## License

[MIT](LICENSE). The fonts, Inter and Noto Sans Khmer, are under the SIL Open Font License, whose text is
beside them in `crates/skylight/assets`.

The pictures of the Edgerunners, Spider-Man and Hunter x Hunter themes, in `crates/skylight/assets/themes` and
shown in `docs/images`, are not under the MIT License. They belong to their owners.

Names and marks of other products belong to their owners. Skylight is not made or endorsed by them.

[exe]: https://github.com/ymoustai/skylight-v0.4/releases/latest/download/SkylightSetup.exe
[zip]: https://github.com/ymoustai/skylight-v0.4/releases/latest/download/skylight.zip
[sums]: https://github.com/ymoustai/skylight-v0.4/releases/latest/download/SHA256SUMS.txt
