const VIEWPORT_INSET = 8;
const OVERLAY_GAP = 4;
const POINTER_MENU_GAP = 2;

interface Point {
  x: number;
  y: number;
}

interface Size {
  width: number;
  height: number;
}

interface MessageContextMenuLayoutInput {
  pointer: Point;
  viewport: Size;
  actionMenu: Size & { replyRowHeight: number };
  reactionBar: Size;
}

interface MessageContextMenuLayout {
  actionMenu: Point;
  reactionBar: Point;
}

export function getMessageContextMenuRow(target: Element | null, currentTarget: HTMLElement): HTMLElement {
  return (target?.closest(".message-row") as HTMLElement | null) ?? currentTarget;
}

function clamp(value: number, min: number, max: number): number {
  return Math.min(Math.max(value, min), Math.max(min, max));
}

export function getMessageContextMenuLayout({
  pointer,
  viewport,
  actionMenu,
  reactionBar,
}: MessageContextMenuLayoutInput): MessageContextMenuLayout {
  const actionMenuX = clamp(
    pointer.x + POINTER_MENU_GAP,
    VIEWPORT_INSET,
    viewport.width - actionMenu.width - VIEWPORT_INSET,
  );
  const maxActionMenuY = Math.max(
    VIEWPORT_INSET,
    viewport.height - actionMenu.height - VIEWPORT_INSET,
  );
  const minActionMenuY = Math.min(
    maxActionMenuY,
    VIEWPORT_INSET + reactionBar.height + OVERLAY_GAP,
  );
  const actionMenuY = clamp(
    pointer.y - actionMenu.replyRowHeight / 2,
    minActionMenuY,
    maxActionMenuY,
  );
  const maxReactionBarX = Math.max(
    VIEWPORT_INSET,
    viewport.width - reactionBar.width - VIEWPORT_INSET,
  );

  return {
    actionMenu: { x: actionMenuX, y: actionMenuY },
    reactionBar: {
      x: clamp(
        actionMenuX + (actionMenu.width - reactionBar.width) / 2,
        VIEWPORT_INSET,
        maxReactionBarX,
      ),
      y: Math.max(
        VIEWPORT_INSET,
        actionMenuY - reactionBar.height - OVERLAY_GAP,
      ),
    },
  };
}
