import assert from "node:assert/strict";

const backgroundMode = await import("../src/lib/settings/background-mode.ts").catch(() => ({}));
assert.equal(typeof backgroundMode.toggleBackgroundMode, "function", "background mode toggle helper is exported");

let requestedValue;
const disabled = await backgroundMode.toggleBackgroundMode(true, async (enabled) => {
  requestedValue = enabled;
  return enabled;
});
assert.equal(requestedValue, false, "turning background mode off persists false");
assert.equal(disabled, false, "the UI receives the saved disabled value");

const persistedValue = await backgroundMode.toggleBackgroundMode(false, async () => false);
assert.equal(persistedValue, false, "the server's persisted value remains authoritative");

console.log("Background mode tests passed (4 assertions).");
