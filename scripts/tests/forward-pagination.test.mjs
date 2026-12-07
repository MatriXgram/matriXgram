import assert from "node:assert/strict";
import test from "node:test";

const { shouldLoadNewer = () => false } = await import("../../src/lib/chats/forward-pagination.js")
  .catch(() => ({}));
const { shouldContinueViewportFill = () => false } = await import("../../src/lib/chats/forward-pagination.js")
  .catch(() => ({}));

const eligibleViewport = {
  hasMoreNewer: true,
  loadingNewer: false,
  initialPositionPending: false,
  scrollHeight: 1_500,
  clientHeight: 500,
  distanceToBottom: 0,
};

test("loads newer messages when the context is too short to scroll", () => {
  assert.equal(shouldLoadNewer({
    ...eligibleViewport,
    scrollHeight: 420,
    clientHeight: 500,
    distanceToBottom: 0,
  }), true);
});

test("loads newer messages near the bottom edge", () => {
  assert.equal(shouldLoadNewer({
    ...eligibleViewport,
    distanceToBottom: 700,
  }), true);
});

test("does not load while the reader is far from the bottom", () => {
  assert.equal(shouldLoadNewer({
    ...eligibleViewport,
    distanceToBottom: 800,
  }), false);
});

test("does not load without a newer-page cursor", () => {
  assert.equal(shouldLoadNewer({ ...eligibleViewport, hasMoreNewer: false }), false);
});

test("does not start another newer request while one is active", () => {
  assert.equal(shouldLoadNewer({ ...eligibleViewport, loadingNewer: true }), false);
});

test("does not load before initial timeline positioning is complete", () => {
  assert.equal(shouldLoadNewer({ ...eligibleViewport, initialPositionPending: true }), false);
});

test("does not request forward pages before the timeline has a measurable viewport", () => {
  assert.equal(shouldLoadNewer({
    ...eligibleViewport,
    scrollHeight: 0,
    clientHeight: 0,
    distanceToBottom: 0,
  }), false);
});

test("continues bounded filling while the timeline still cannot scroll", () => {
  assert.equal(shouldContinueViewportFill({
    fillViewport: true,
    pagesLoaded: 1,
    hasMoreNewer: true,
    scrollHeight: 420,
    clientHeight: 500,
  }), true);
});

test("stops bounded filling when the viewport overflows or the cursor ends", () => {
  const base = {
    fillViewport: true,
    pagesLoaded: 1,
    hasMoreNewer: true,
    scrollHeight: 600,
    clientHeight: 500,
  };
  assert.equal(shouldContinueViewportFill(base), false);
  assert.equal(shouldContinueViewportFill({ ...base, scrollHeight: 420, hasMoreNewer: false }), false);
});

test("stops bounded filling after three pages", () => {
  assert.equal(shouldContinueViewportFill({
    fillViewport: true,
    pagesLoaded: 3,
    hasMoreNewer: true,
    scrollHeight: 420,
    clientHeight: 500,
  }), false);
});
