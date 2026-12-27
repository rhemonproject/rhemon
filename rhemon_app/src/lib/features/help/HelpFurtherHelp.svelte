<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import LifeBuoy from '@lucide/svelte/icons/life-buoy';
	import { resolve } from '$app/paths';
	import { m } from '#lib/paraglide/messages.js';
	import { resolveHelpEntryPath } from './links.ts';

	import type { HelpEntry } from './types.ts';

	interface Props {
		feedback: HelpEntry | null;
	}

	let { feedback }: Props = $props();
</script>

<aside class="further-help" aria-labelledby="further-help-heading">
	<LifeBuoy class="further-help-icon" aria-hidden="true" />
	<div class="text">
		<h2 id="further-help-heading">{m.help_still_stuck_title()}</h2>
		<p>{m.help_still_stuck_text()}</p>
	</div>
	<div class="links">
		{#if feedback}
			<a class="primary" href={resolveHelpEntryPath(feedback)}>{feedback.title}</a>
		{/if}
		<a class="secondary" href={resolve('/report')}>{m.footer_report()}</a>
	</div>
</aside>

<style>
	.further-help {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-4) var(--space-5);
		padding: var(--space-5);
		border-radius: var(--radius-lg);
		background: var(--color-surface-muted);
	}

	.further-help :global(.further-help-icon) {
		flex: none;
		inline-size: var(--size-control-sm);
		block-size: var(--size-control-sm);
		color: var(--color-brand-text);
	}

	.text {
		display: grid;
		flex: 1 1 20rem;
		gap: var(--space-1);
	}

	h2 {
		font-size: var(--font-size-md);
	}

	p {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}

	.links {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-2);
	}

	a {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-block-size: var(--size-control-sm);
		padding-inline: var(--space-3);
		border: var(--border-width-thin) solid transparent;
		border-radius: var(--radius-md);
		font-size: var(--font-size-sm);
		font-weight: var(--font-weight-medium);
		text-decoration: none;
		transition: background-color var(--duration-fast) var(--easing-standard);
	}

	.primary {
		background-color: var(--color-action);
		color: var(--color-on-action);
	}

	.primary:hover {
		background-color: var(--color-action-hover);
	}

	.secondary {
		border-color: var(--color-control-border);
		background-color: var(--color-surface);
		color: var(--color-text);
	}

	.secondary:hover {
		background-color: var(--color-surface-muted);
	}

	@media (prefers-reduced-motion: reduce) {
		a {
			transition: none;
		}
	}

	@media (forced-colors: active) {
		a {
			border-color: LinkText;
		}
	}
</style>
