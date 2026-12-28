<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import { getStudioSession } from '../session/studio-session.svelte.ts';
	import type { StudioIcon } from '../ui/icon.ts';
	import IconButton from '../ui/IconButton.svelte';
	import type { TooltipPlacement } from '../ui/tooltip.ts';

	interface Props {
		id: string;
		icon: StudioIcon;
		label?: string;
		toggle?: boolean;
		size?: 'md' | 'sm';
		placement?: TooltipPlacement;
	}

	let { id, icon, label, toggle = false, size = 'md', placement = 'bottom' }: Props = $props();

	const { commands } = getStudioSession();

	const command = $derived(commands.get(id));
	const available = $derived(command?.isAvailable() ?? false);
</script>

{#if command}
	<IconButton
		{icon}
		label={label ?? command.label}
		shortcut={commands.shortcut(id)}
		pressed={toggle ? (command.isActive?.() ?? false) : undefined}
		disabled={!available}
		reason={available ? undefined : command.unavailableReason?.()}
		{size}
		{placement}
		onclick={() => commands.run(id)}
		data-command={id}
	/>
{/if}
