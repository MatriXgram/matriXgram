export function toggleBackgroundMode(
	currentEnabled: boolean,
	save: (enabled: boolean) => Promise<boolean>,
): Promise<boolean> {
	return save(!currentEnabled);
}
