# MatriXgram

<p align="center">
<img width="590" height="128" alt="MatriXgram" src="https://github.com/user-attachments/assets/319e05b6-7e59-4b30-911d-1f87ec128475" />
</p>

<p align="center">
  <a href="README.vi.md">Tiếng Việt</a>
</p>

MatriXgram is a desktop client for [Matrix](https://matrix.org/) with a Telegram-inspired interface. Built with Tauri 2, Rust, and SvelteKit, it connects to the homeserver you choose and supports password or OAuth/SSO sign-in.

Chat one-to-one or in rooms and spaces, and find public rooms in the directory. Reply to messages, react, mention people, edit what you sent, and use formatted text. Share images, videos, and files, preview media, and zoom in on images.

Keep up with unread markers and message history, check pinned messages, or jump straight to a particular message. MatriXgram also includes room and member details, user profiles, membership notices, device verification, theme and notification settings, local cache controls, and an option to keep running in the system tray when you close the window.

Threads are available in rooms: open a thread to read the conversation or send a reply. Direct chats do not support threads yet. Stickers, voice messages, and calls are not implemented.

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
