# MatriXgram

<img width="590" height="128" alt="MatriXgram" src="https://github.com/user-attachments/assets/319e05b6-7e59-4b30-911d-1f87ec128475" />

[Tiếng Việt](README.vi.md)

A desktop client for [Matrix](https://matrix.org/) with a Telegram-inspired interface, built with Tauri 2, Rust, and SvelteKit.

## Features

- Sign in with a password or OAuth/SSO and connect to your chosen homeserver.
- Chat in direct conversations, rooms, and spaces; discover public rooms.
- Send replies, reactions, mentions, edits, formatted text, images, videos, and files. Preview media and zoom in on images.
- Follow unread markers, load message history, view pinned messages, and jump to a message.
- Explore room and member details, user profiles, and membership notices.
- Verify devices, customize themes and notifications, manage local cache, and choose whether the app stays in the system tray when its window closes.

## Current limitations

Thread relations are parsed, but thread views and replies are not available yet. Stickers, voice messages, and calls are not implemented.

## Getting started

You need Node.js 22 or later, npm, stable Rust, and the [Tauri v2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your operating system. On Windows, install Visual Studio Build Tools with the **Desktop development with C++** workload.

```bash
npm ci
npm run tauri -- dev
```

Build a local release package with:

```bash
npm run tauri -- build
```

## Development checks

Run the frontend checks from the project root:

```bash
npm run check
```

Run Rust formatting and lint checks from `src-tauri`:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

## Releases

Push a version tag (for example, `v0.1.1`) to run the release workflow. It runs the checks above, builds Windows installers and Linux DEB, RPM, and Flatpak packages, then publishes a GitHub Release with generated release notes. Installer assets are removed from older releases; release pages, notes, and source archives remain available.

## Attribution and license

MatriXgram is a fork of [Singularity](https://github.com/Luxuride/singularity) by Luxuride and is licensed under **GNU GPL v3 or later**. See [LICENSE](LICENSE) for the full terms. Third-party components retain their respective licenses.

The Matrix name and logo are trademarks of The Matrix.org Foundation. MatriXgram is an independent project and is not endorsed by or affiliated with the Foundation.
