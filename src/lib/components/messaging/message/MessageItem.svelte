<script lang="ts">
  import { tick } from "svelte";
  import { openUserProfile } from "$lib/chats/user-profile";
  import { matrixCopyImageToClipboard } from "$lib/chats/api";
  import type { PickerCustomEmoji } from "$lib/emoji/picker";
  import type {
    JumpToMessageHandler,
    ReplyToMessageHandler,
    RetryMessageHandler,
    TimelineMessage,
    ToggleReactionHandler,
  } from "../shared";
  import { toClockTime } from "../shared";
  import {
    MessageActionMenu,
    MessageAvatar,
    MessageBody,
    MessageEncryptionState,
    MessageHeader,
    MessageReactions,
    MessageSendState,
    ReactionQuickBar,
    ReplyQuote,
  } from ".";
  import { EmojiPickerPopover } from "../composer-emoji";
  import { getMessageContextMenuLayout, getMessageContextMenuRow } from "./context-menu-position";
  import ThreadParticipantAvatar from "./ThreadParticipantAvatar.svelte";

  interface Props {
    message: TimelineMessage;
    imageMessages: TimelineMessage[];
    roomId: string;
    onRetry?: RetryMessageHandler;
    onRemoveFailedMessage?: RetryMessageHandler;
    onToggleReaction?: ToggleReactionHandler;
    onReplyToMessage?: ReplyToMessageHandler;
    onForward?: (message: TimelineMessage) => void;
    onDeleteMessage?: (message: TimelineMessage) => void;
    isPinned?: boolean;
    onTogglePinned?: (message: TimelineMessage, pinned: boolean) => void;
    onCopy?: (message: TimelineMessage) => void;
    onJumpToMessage?: JumpToMessageHandler;
    onOpenThread?: (message: TimelineMessage) => void;
    repliedMessage?: TimelineMessage;
    currentUserId?: string | null;
    pickerCustomEmoji?: PickerCustomEmoji[];
    isSending?: boolean;
    /// The sender name is omitted when continuing a sender group.
    grouped?: boolean;
    /// The last message in a sender group gets the small incoming bubble tail.
    groupEnd?: boolean;
    /// Show the sender name at the top of the bubble (group chats).
    showSenderName?: boolean;
    /// Show the sender avatar for incoming messages (used in thread views).
    showAvatar?: boolean;
  }

  let {
    message,
    imageMessages,
    roomId,
    onRetry,
    onRemoveFailedMessage,
    onToggleReaction,
    onReplyToMessage,
    onForward,
    onDeleteMessage,
    isPinned = false,
    onTogglePinned,
    onCopy,
    onJumpToMessage,
    onOpenThread,
    repliedMessage,
    currentUserId = null,
    pickerCustomEmoji = [],
    isSending = false,
    grouped = false,
    groupEnd = false,
    showSenderName = false,
    showAvatar = false,
  }: Props = $props();

  let optionsButtonElement: HTMLButtonElement | null = $state(null);

  /// The quick reaction bar, shown on a right click.
  let reactionBarPosition = $state<{ x: number; y: number } | null>(null);
  let reactionPickerOpen = $state(false);
  let reactionPickerAnchor = $state<{ x: number; y: number } | null>(null);

  /// The action list (reply, forward, copy) below the reaction bar. Its
  /// position is the single source of truth for "the menu is open": the
  /// outside click handler and the button toggle both go through it.
  let actionMenuPosition = $state<{ x: number; y: number; originX?: "left" | "right"; originY?: "top" | "bottom" } | null>(null);
  let menuLayoutGeneration = 0;

  function showProfile(avatarUrl?: string | null) { openUserProfile({ roomId, userId: message.sender, displayName: message.senderDisplayName, avatarUrl }); }

  const isOwn = $derived(Boolean(currentUserId) && message.sender === currentUserId);
  $effect(() => {
    if (!actionMenuPosition && !reactionBarPosition) {
      return;
    }

    const onWindowPointerDown = (event: PointerEvent) => {
      const target = event.target;
      if (!(target instanceof Node)) {
        return;
      }

      // Keep popups mounted until their click handlers have run.
      if (
        optionsButtonElement?.contains(target) ||
        (target instanceof Element &&
          target.closest("[data-action-menu], [data-reaction-bar]"))
      ) {
        return;
      }

      closeOptionsMenu();
    };

    const onWindowKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape") {
        return;
      }

      closeOptionsMenu();
    };

    window.addEventListener("pointerdown", onWindowPointerDown, true);
    window.addEventListener("keydown", onWindowKeyDown);

    return () => {
      window.removeEventListener("pointerdown", onWindowPointerDown, true);
      window.removeEventListener("keydown", onWindowKeyDown);
    };
  });

  function closeOptionsMenu() {
    menuLayoutGeneration += 1;
    actionMenuPosition = null;
    reactionBarPosition = null;
    reactionPickerOpen = false;
  }


  /// A right click opens the quick reaction bar and the action list below it,
  /// the way Telegram does.
  async function openReactionBar(event: MouseEvent) {
    event.preventDefault();
    event.stopPropagation();

    reactionPickerOpen = false;
    reactionPickerAnchor = null;
    const row = getMessageContextMenuRow(event.target as Element | null, event.currentTarget as HTMLElement);
    const pointer = { x: event.clientX, y: event.clientY };
    const menuWidth = 176;
    const menuX = Math.max(8, Math.min(pointer.x - 12, window.innerWidth - menuWidth - 8));
    const menuY = Math.max(8, pointer.y - 15);
    const generation = ++menuLayoutGeneration;

    // Set an immediate position; after Svelte mounts both overlays, replace
    // the estimate with a layout based on their actual dimensions.
    actionMenuPosition = { x: menuX, y: menuY, originX: "left", originY: "top" };
    reactionBarPosition = {
      x: Math.max(8, Math.min(menuX - 37, window.innerWidth - 258)),
      y: Math.max(8, menuY - 48),
    };

    await tick();
    if (generation !== menuLayoutGeneration) return;

    const menuElement = row.querySelector<HTMLElement>("[data-action-menu]");
    const replyElement = menuElement?.querySelector<HTMLElement>('[role="menuitem"]');
    const reactionBarElement = row.querySelector<HTMLElement>("[data-reaction-bar]");
    if (!menuElement || !replyElement || !reactionBarElement) return;

    const layout = getMessageContextMenuLayout({
      pointer,
      viewport: { width: window.innerWidth, height: window.innerHeight },
      actionMenu: {
        width: menuElement.offsetWidth,
        height: menuElement.offsetHeight,
        replyRowHeight: replyElement.offsetHeight,
      },
      reactionBar: {
        width: reactionBarElement.offsetWidth,
        height: reactionBarElement.offsetHeight,
      },
    });
    if (generation !== menuLayoutGeneration) return;

    actionMenuPosition = { ...layout.actionMenu, originX: "left", originY: "top" };
    reactionBarPosition = layout.reactionBar;
  }

  /// The "..." button opens the same action list, anchored under the button.
  function toggleActionMenu(event: MouseEvent) {
    event.stopPropagation();
    menuLayoutGeneration += 1;

    const button = optionsButtonElement;
    const rect = button?.getBoundingClientRect();

    reactionBarPosition = null;
    reactionPickerOpen = false;

    actionMenuPosition = actionMenuPosition
      ? null
      : {
          x: Math.max(8, (rect?.right ?? 0) - 176),
          y: Math.max(8, (rect?.bottom ?? 0) + 6),
          originX: "right",
          originY: "top",
        };

  }

  function openFullReactionPicker() {
    menuLayoutGeneration += 1;
    const position = reactionBarPosition ?? { x: 120, y: 120 };
    actionMenuPosition = null;
    reactionBarPosition = null;
    reactionPickerAnchor = { x: position.x, y: position.y };
    reactionPickerOpen = true;
  }

  function toggleReactionFromBar(_message: TimelineMessage, key: string) {
    if (!message.eventId) {
      return;
    }

    onToggleReaction?.(message, key);
  }

  /// A right click on the image itself opens the same bar and action list.
  function openImageOptionsMenuFromContext(event: MouseEvent) {
    openReactionBar(event);
  }

  async function copyImageToClipboard() {
    if (!message.imageUrl) {
      return;
    }

    try {
      await matrixCopyImageToClipboard({ imageUrl: message.imageUrl });
    } catch (error) {
      console.warn("Failed to copy image", error);
    }
  }

  /// Put the plain text of a message on the clipboard.
  async function copyText(target: TimelineMessage) {
    if (!target.body) {
      return;
    }

    try {
      await navigator.clipboard.writeText(target.body);
    } catch (error) {
      console.warn("Failed to copy text", error);
    }
  }
</script>

<li
  class="message-row group relative flex w-full items-end gap-2 px-3 py-[1px]"
  class:justify-end={isOwn}
  data-message-event-id={message.eventId ?? undefined}
  oncontextmenu={openReactionBar}
>

  {#if showAvatar && !isOwn}
    <MessageAvatar
      {roomId}
      sender={message.sender}
      displayName={message.senderDisplayName}
      onOpenProfile={(avatarUrl) => showProfile(avatarUrl)}
    />
  {/if}

  <div class="flex min-w-0 max-w-[78%] flex-col" class:items-end={isOwn}>
    <div
      class="bubble {isOwn ? 'bubble-out' : 'bubble-in'}"
      class:bubble-media={message.messageType === "m.image"}
      class:message-tail-in={groupEnd && !isOwn}
      class:message-tail-out={groupEnd && isOwn}
      class:message-mention={message.mentionsMe}
    >
  <button
    type="button"
    class="message-options absolute top-1.5 z-10 rounded px-1.5 py-0.5 text-xs text-secondary opacity-0 transition hover:bg-hover hover:text-primary focus-visible:opacity-100 group-hover:opacity-100"
    aria-label="Open message options"
    title="Message options"
    bind:this={optionsButtonElement}
    onclick={toggleActionMenu}
  >
    ...
  </button>

      <MessageHeader {message} onOpenProfile={() => showProfile()} show={showSenderName && !isOwn && !grouped} />

      {#if message.isDeleted}
        <p class="px-2 py-1 text-[13px] italic opacity-70">This message was deleted</p>
      {:else}
        <ReplyQuote {message} {roomId} {repliedMessage} {currentUserId} {onJumpToMessage} />
        <MessageBody
          {message}
          {imageMessages}
          {roomId}
          hasSenderHeader={showSenderName && !isOwn && !grouped}
          onImageContextMenu={openImageOptionsMenuFromContext}
        />
      {/if}

      <div
        class="message-meta mt-1 flex min-w-0 flex-nowrap items-center justify-between gap-2 pb-1 text-[10px] leading-tight"
      >
        {#if !message.isDeleted}<MessageReactions {roomId} {message} {currentUserId} {pickerCustomEmoji} onToggleReaction={onToggleReaction} />{/if}
        <div class="flex min-w-0 shrink flex-nowrap items-center justify-end gap-1 opacity-70" class:opacity-100={isOwn}>
          {#if message.editedAt && !message.isDeleted}
            <span class="italic">edited</span>
          {/if}
          <span class="shrink-0 whitespace-nowrap">{toClockTime(message.timestamp)}</span>
          <MessageEncryptionState {message} />
          {#if message.sendState === "sending"}
            <svg
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              stroke-width="2"
              stroke-linecap="round"
              stroke-linejoin="round"
              class="size-3"
              aria-label="Sending"
            >
              <title>Sending</title>
              <circle cx="12" cy="12" r="10" />
              <polyline points="12 6 16 14" />
            </svg>
          {:else if isOwn}
            <span aria-label={message.isRead ? "Read" : "Sent"} class="inline-flex shrink-0 text-accent">
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" class="size-3.5" aria-hidden="true">
                <path d="m4 12 4 4L19 5"/>
                {#if message.isRead}<path d="m12 16 9-9"/>{/if}
              </svg>
            </span>
          {/if}
        </div>
      </div>
      {#if message.threadReplyCount > 0 && message.eventId && onOpenThread}
        <button
          type="button"
          class="thread-footer mt-1 flex w-full cursor-pointer items-center gap-2 border-t px-1 pt-2 text-left text-[13px] transition hover:bg-accent/10 focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
          aria-label={`Open thread with ${message.threadReplyCount} replies`}
          onclick={() => onOpenThread?.(message)}
        >
          <span class="flex shrink-0 -space-x-1.5">
            {#each message.threadParticipants.slice(0, 3) as participant (participant)}
              <ThreadParticipantAvatar {roomId} userId={participant} bubbleColor={isOwn ? "var(--tg-bubble-out)" : "var(--tg-bubble-in)"} />
            {/each}
            {#if message.threadParticipants.length === 0}
              <span class="grid size-5 place-items-center rounded-full border text-[10px] font-bold" style={`background:${isOwn ? "var(--tg-bubble-out)" : "var(--tg-bubble-in)"}; border-color:color-mix(in srgb, currentColor 12%, transparent)`} aria-hidden="true">↳</span>
            {/if}
          </span>
          <span class="font-semibold text-accent">{message.threadReplyCount} {message.threadReplyCount === 1 ? "reply" : "replies"}</span>
          <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" class="ml-auto size-4 shrink-0 text-accent" aria-hidden="true"><path d="m6 3 5 5-5 5"/></svg>
        </button>
      {/if}
    </div>

    <MessageSendState {message} {isSending} onRetry={onRetry} onRemove={message.messageType && message.messageType !== "m.text" ? onRemoveFailedMessage : undefined} />
  </div>



  <ReactionQuickBar
    {message}
    position={reactionBarPosition}
    onToggleReaction={toggleReactionFromBar}
    onExpand={openFullReactionPicker}
    onClose={() => (reactionBarPosition = null)}
  />

  <MessageActionMenu
    {message}
    position={actionMenuPosition}
    onReply={onReplyToMessage}
    onOpenThread={onOpenThread}
    onForward={onForward}
    onDelete={isOwn && !message.isDeleted && message.sendState !== "sending" && message.eventId ? onDeleteMessage : undefined}
    {isPinned}
    onTogglePinned={onTogglePinned}
    onCopy={(target) => (onCopy ? onCopy(target) : copyText(target))}
    onCopyImage={message.imageUrl ? copyImageToClipboard : undefined}
    onClose={() => (actionMenuPosition = null)}
  />

  <EmojiPickerPopover
    bind:open={reactionPickerOpen}
    hideButton
    anchor={reactionPickerAnchor}
    {pickerCustomEmoji}
    onSelect={(token) => toggleReactionFromBar(message, token)}
  />
</li>

<style>
  .thread-footer {
    width: calc(100% + 1.3rem);
    margin-inline: -0.65rem;
    padding-inline: 0.65rem;
    border-color: color-mix(in srgb, currentColor 12%, transparent);
    border-radius: 0 0 12px 12px;
  }
</style>
