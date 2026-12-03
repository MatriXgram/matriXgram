<script lang="ts">
	import { onMount } from "svelte";
	import { isTauri } from "@tauri-apps/api/core";
	import { get } from "svelte/store";

	import { matrixTriggerRoomUpdate } from "$lib/chats/api";
	import {
		matrixGetBackgroundMode,
		matrixIsDesktop,
		matrixSetBackgroundMode,
	} from "$lib/settings/api";
	import { toggleBackgroundMode } from "$lib/settings/background-mode";
	import {
		logout as logoutSession,
		refreshRecoveryState,
		shellErrorMessage,
		shellRecoveryState,
		shellRefreshing,
		shellSelectedRoomId,
	} from "$lib/chats/shell";
	import ThemeSettings from "$lib/components/settings/ThemeSettings.svelte";
	import { recoveryStateLabel } from "$lib/components/verification/helpers";
	import { watchSystemTheme } from "$lib/theme";

	let loggingOut = $state(false);
	let settingsMessage = $state("");
	let isDesktopApp = $state(false);
	let backgroundModeEnabled = $state<boolean | null>(null);
	let backgroundModeLoading = $state(false);
	let backgroundModeSaving = $state(false);
	let backgroundModeError = $state("");

	onMount(() => {
		watchSystemTheme();
		if (isTauri()) void detectDesktopApp();
	});

	async function detectDesktopApp() {
		try {
			isDesktopApp = await matrixIsDesktop();
			if (isDesktopApp) await loadBackgroundMode();
		} catch {
			isDesktopApp = false;
		}
	}

	async function loadBackgroundMode() {
		backgroundModeLoading = true;
		backgroundModeError = "";
		try {
			backgroundModeEnabled = await matrixGetBackgroundMode();
		} catch (error) {
			backgroundModeError = error instanceof Error ? error.message : "Failed to load background setting.";
		} finally {
			backgroundModeLoading = false;
		}
	}

	async function toggleBackgroundModeSetting() {
		if (backgroundModeEnabled === null || backgroundModeSaving) return;
		backgroundModeSaving = true;
		backgroundModeError = "";
		try {
			backgroundModeEnabled = await toggleBackgroundMode(
				backgroundModeEnabled,
				matrixSetBackgroundMode,
			);
		} catch (error) {
			backgroundModeError = error instanceof Error ? error.message : "Failed to save background setting.";
		} finally {
			backgroundModeSaving = false;
		}
	}

	async function refreshRooms() {
		if (get(shellRefreshing)) {
			return;
		}

		shellRefreshing.set(true);
		settingsMessage = "";
		shellErrorMessage.set("");

		try {
			await matrixTriggerRoomUpdate({
				selectedRoomId: get(shellSelectedRoomId) || null,
				includeSelectedMessages: false,
			});

			await refreshRecoveryState();

			settingsMessage = "Refresh requested.";
		} catch (error) {
			shellErrorMessage.set(error instanceof Error ? error.message : "Failed to trigger room refresh");
		} finally {
			shellRefreshing.set(false);
		}
	}

	async function logout() {
		loggingOut = true;
		settingsMessage = "";
		shellErrorMessage.set("");

		try {
			const error = await logoutSession();
			if (error) {
				shellErrorMessage.set(error);
			}
		} finally {
			loggingOut = false;
		}
	}
</script>

<section class="space-y-4">
	<header>
		<p class="text-xs font-bold uppercase tracking-[0.2em] text-accent">Settings</p>
		<h2 class="h5">Account and Security</h2>
		<p class="text-xs text-secondary">{recoveryStateLabel($shellRecoveryState)}</p>
	</header>

	{#if $shellErrorMessage}
		<p class="card p-2 text-sm preset-filled-error-500">{$shellErrorMessage}</p>
	{/if}

	{#if settingsMessage}
		<p class="text-xs text-secondary">{settingsMessage}</p>
	{/if}

	<ThemeSettings />

	{#if isDesktopApp}
		<section class="card space-y-2 border border-hairline bg-panel p-3">
			<h3 class="h6">Application</h3>
			<div class="flex items-center justify-between gap-4">
				<div class="min-w-0">
					<p class="text-sm font-medium">Run in background</p>
					<p class="text-xs text-secondary">
						When enabled, closing the window keeps Matrixgram running in the system tray.
					</p>
				</div>
				<button
					type="button"
					role="switch"
					aria-label="Run in background"
					aria-checked={backgroundModeEnabled === true}
					class={`relative inline-flex h-6 w-11 shrink-0 items-center rounded-full transition-colors ${backgroundModeEnabled ? "bg-accent" : "bg-panel-alt"}`}
					onclick={toggleBackgroundModeSetting}
					disabled={backgroundModeLoading || backgroundModeSaving || backgroundModeEnabled === null}
				>
					<span
						class={`inline-block size-4 rounded-full bg-white shadow transition-transform ${backgroundModeEnabled ? "translate-x-6" : "translate-x-1"}`}
					></span>
				</button>
			</div>
			{#if backgroundModeLoading}
				<p class="text-xs text-secondary" role="status">Loading background setting…</p>
			{/if}
			{#if backgroundModeSaving}
				<p class="text-xs text-secondary" role="status">Saving…</p>
			{/if}
			{#if backgroundModeError}
				<p class="text-xs text-danger" role="alert">{backgroundModeError}</p>
			{/if}
		</section>
	{/if}

	<section class="card space-y-2 border border-hairline bg-panel p-3">
		<h3 class="h6">Sync</h3>
		<p class="text-xs text-secondary">Request a room refresh from the server.</p>
		<button
			type="button"
			class="btn preset-tonal"
			onclick={refreshRooms}
			disabled={$shellRefreshing}
		>
			{#if $shellRefreshing}Refreshing...{:else}Refresh{/if}
		</button>
	</section>

	<section class="card space-y-2 border border-hairline bg-panel p-3">
		<h3 class="h6">Session</h3>
		<p class="text-xs text-secondary">Sign out from the current account on this device.</p>
		<button
			type="button"
			class="btn preset-filled-error-500"
			onclick={logout}
			disabled={loggingOut}
		>
			{#if loggingOut}Logging out...{:else}Logout{/if}
		</button>
	</section>
</section>
