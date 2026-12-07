export const MAX_NEWER_FILL_PAGES = 3;

/**
 * @param {object} viewport
 * @param {boolean} viewport.hasMoreNewer
 * @param {boolean} viewport.loadingNewer
 * @param {boolean} viewport.initialPositionPending
 * @param {number} viewport.scrollHeight
 * @param {number} viewport.clientHeight
 * @param {number} viewport.distanceToBottom
 */
export function shouldLoadNewer({
  hasMoreNewer,
  loadingNewer,
  initialPositionPending,
  scrollHeight,
  clientHeight,
  distanceToBottom,
}) {
  if (!hasMoreNewer || loadingNewer || initialPositionPending || clientHeight <= 0) {
    return false;
  }

  return scrollHeight <= clientHeight || distanceToBottom < clientHeight * 1.5;
}

/**
 * @param {object} viewport
 * @param {boolean} viewport.fillViewport
 * @param {number} viewport.pagesLoaded
 * @param {boolean} viewport.hasMoreNewer
 * @param {number} viewport.scrollHeight
 * @param {number} viewport.clientHeight
 */
export function shouldContinueViewportFill({
  fillViewport,
  pagesLoaded,
  hasMoreNewer,
  scrollHeight,
  clientHeight,
}) {
  return fillViewport && pagesLoaded < MAX_NEWER_FILL_PAGES && hasMoreNewer && clientHeight > 0 &&
    scrollHeight <= clientHeight;
}
