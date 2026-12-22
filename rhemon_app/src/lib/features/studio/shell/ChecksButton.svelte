<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import { m } from '#lib/paraglide/messages.js';
	import ChecksPopover from '../checks/ChecksPopover.svelte';
	import { describeDiagnosticPlace } from '../checks/diagnostic-place.ts';
	import {
		countDiagnostics,
		highestSeverity,
		summarizeDiagnostics,
		type Diagnostic
	} from '../checks/diagnostics.ts';
	import { NO_ISSUES_ICON, SEVERITY_ICONS } from '../checks/severity.ts';
	import { getStudioSession } from '../session/studio-session.svelte.ts';
	import { tooltip } from '../ui/tooltip.ts';
	import { showDiagnostic as revealDiagnostic } from './show-node.ts';

	const session = getStudioSession();
	const { editor } = session;

	const POPOVER_GAP = 4;
	const popoverId = $props.id();

	let trigger: HTMLButtonElement | undefined = $state();
	let anchor = $state<{ right: number; bottom: number } | undefined>();

	const diagnostics = $derived(session.check(editor.store.committedDocument));
	const counts = $derived(countDiagnostics(diagnostics));
	const severity = $derived(highestSeverity(counts));
	const summary = $derived(summarizeDiagnostics(counts));
	const Icon = $derived(severity ? SEVERITY_ICONS[severity] : NO_ISSUES_ICON);

	function describe(diagnostic: Diagnostic): string {
		return describeDiagnosticPlace(editor.document, diagnostic);
	}

	function open() {
		const rect = trigger?.getBoundingClientRect();
		if (!rect) return;
		anchor = { right: innerWidth - rect.right, bottom: innerHeight - rect.top + POPOVER_GAP };
	}

	function close(returnFocus: boolean) {
		anchor = undefined;
		if (returnFocus) trigger?.focus();
	}

	function showDiagnostic(diagnostic: Diagnostic) {
		close(false);
		revealDiagnostic(session, diagnostic);
	}

	function handleWindowPointerDown(event: PointerEvent) {
		if (!anchor) return;
		const target = event.target;
		if (target instanceof Element && target.closest('[data-checks-root]')) return;
		close(false);
	}
</script>

<svelte:window onpointerdown={handleWindowPointerDown} onresize={() => close(false)} />

<button
	bind:this={trigger}
	type="button"
	class={['checks', severity ?? 'clear', { open: anchor !== undefined }]}
	aria-haspopup="dialog"
	aria-expanded={anchor !== undefined}
	aria-controls={anchor ? popoverId : undefined}
	data-checks-root
	{@attach tooltip(anchor ? undefined : m.studio_checks_trigger(), 'top')}
	onclick={() => (anchor ? close(false) : open())}
>
	<Icon class="studio-icon" aria-hidden="true" />
	<span>{summary}</span>
</button>

{#if anchor}
	<ChecksPopover
		id={popoverId}
		{diagnostics}
		{summary}
		right={anchor.right}
		bottom={anchor.bottom}
		{describe}
		onselect={showDiagnostic}
		onclose={close}
	/>
{/if}

<style>
	.checks {
		display: inline-flex;
		align-items: center;
		gap: var(--studio-gap-3);
		block-size: var(--studio-control-height-sm);
		padding-inline: var(--studio-gap-3) var(--studio-gap-4);
		border-radius: var(--studio-radius);
		color: var(--studio-text-muted);
	}

	.checks:hover,
	.checks.open {
		background-color: var(--studio-hover);
		color: var(--studio-text);
	}

	.checks :global(.studio-icon) {
		inline-size: var(--studio-icon-size-sm);
		block-size: var(--studio-icon-size-sm);
	}

	.clear :global(.studio-icon) {
		color: var(--studio-text-subtle);
	}

	.error :global(.studio-icon) {
		color: var(--studio-danger);
	}

	.warning :global(.studio-icon) {
		color: var(--studio-warning);
	}

	.info :global(.studio-icon) {
		color: var(--studio-info);
	}
</style>
