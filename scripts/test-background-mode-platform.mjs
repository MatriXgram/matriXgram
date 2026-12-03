import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const tauriLib = await readFile(new URL("../src-tauri/src/lib.rs", import.meta.url), "utf8");
const settingsCommands = await readFile(
  new URL("../src-tauri/src/commands/settings.rs", import.meta.url),
  "utf8",
);
const settingsPage = await readFile(
  new URL("../src/routes/(app)/settings/+page.svelte", import.meta.url),
  "utf8",
);

assert.match(tauriLib, /#\[cfg\(desktop\)\]\s+mod background;/, "tray module is desktop-only");
assert.match(
  tauriLib,
  /#\[cfg\(desktop\)\]\s+let background_mode = background::BackgroundModeState::load/,
  "tray state is initialized only for desktop builds",
);
assert.match(
  tauriLib,
  /#\[cfg\(desktop\)\]\s+app\.manage\(background_mode\);/,
  "tray state is managed only for desktop builds",
);
assert.match(
  tauriLib,
  /\.on_window_event\([\s\S]*?#\[cfg\(desktop\)\]\s*\{\s*if let WindowEvent::CloseRequested/,
  "close-to-hide handling is desktop-only",
);
assert.match(
  tauriLib,
  /#\[cfg\(desktop\)\]\s+commands::settings::matrix_get_background_mode,/,
  "background preference command is registered only on desktop",
);
assert.match(
  tauriLib,
  /#\[cfg\(desktop\)\]\s+commands::settings::matrix_set_background_mode,/,
  "background update command is registered only on desktop",
);
assert.match(
  settingsCommands,
  /#\[cfg\(desktop\)\]\s+use crate::background::BackgroundModeState;/,
  "settings command module imports tray state only on desktop",
);
assert.match(
  tauriLib,
  /commands::settings::matrix_is_desktop,/,
  "platform detection remains registered on desktop and mobile",
);
assert.match(
  settingsPage,
  /isDesktopApp = await matrixIsDesktop\(\);\s*if \(isDesktopApp\) await loadBackgroundMode\(\);/,
  "mobile Tauri builds do not show or load the desktop-only setting",
);

console.log("Background mode platform guards passed (8 assertions).");
