import assert from "node:assert/strict";

let positioning;
try {
  positioning = await import("../src/lib/components/messaging/message/context-menu-position.ts");
} catch (error) {
  if (error?.code !== "ERR_MODULE_NOT_FOUND") throw error;
  positioning = {};
}

assert.equal(typeof positioning.getMessageContextMenuLayout, "function",
  "message context menu positioning is based on measured overlay dimensions");
assert.equal(typeof positioning.getMessageContextMenuRow, "function",
  "image context-menu events resolve the enclosing message row for overlay measurements");

const messageRow = { id: "message-row" };
const image = { closest: (selector) => selector === ".message-row" ? messageRow : null };
assert.equal(positioning.getMessageContextMenuRow(image, image), messageRow,
  "right-clicking an image measures the menu and reaction bar in its enclosing message row");

const layout = positioning.getMessageContextMenuLayout;
const normal = {
  pointer: { x: 500, y: 500 },
  viewport: { width: 1280, height: 800 },
  actionMenu: { width: 176, height: 220, replyRowHeight: 30 },
  reactionBar: { width: 250, height: 40 },
};

const normalLayout = layout(normal);
assert.deepEqual(normalLayout, {
  actionMenu: { x: 502, y: 485 },
  reactionBar: { x: 465, y: 441 },
}, "the menu opens just to the right of the pointer, with reactions directly above");
assert.equal(normalLayout.actionMenu.x - normal.pointer.x, 2,
  "the pointer stays outside the menu with a 2px gap beside its left border");

assert.deepEqual(layout({ ...normal, pointer: { x: 500, y: 10 } }), {
  actionMenu: { x: 502, y: 52 },
  reactionBar: { x: 465, y: 8 },
}, "the reaction bar and action menu stay within the top viewport inset");

assert.deepEqual(layout({ ...normal, pointer: { x: 500, y: 790 } }), {
  actionMenu: { x: 502, y: 572 },
  reactionBar: { x: 465, y: 528 },
}, "the full measured menu stays within the bottom viewport inset");

assert.deepEqual(layout({ ...normal, pointer: { x: 5, y: 500 } }), {
  actionMenu: { x: 8, y: 485 },
  reactionBar: { x: 8, y: 441 },
}, "both overlays stay within the left viewport inset");

assert.deepEqual(layout({ ...normal, pointer: { x: 1275, y: 500 } }), {
  actionMenu: { x: 1096, y: 485 },
  reactionBar: { x: 1022, y: 441 },
}, "both overlays stay within the right viewport inset");

console.log("Message context menu positioning tests passed (9 assertions).");
