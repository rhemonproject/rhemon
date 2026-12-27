<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import { m } from '#lib/paraglide/messages.js';
	import { resolveHelpEntryPath } from './links.ts';

	import type { HelpEntry } from './types.ts';

	interface Props {
		entries: HelpEntry[];
	}

	let { entries }: Props = $props();
</script>

{#if entries.length > 0}
	<nav class="common-questions" aria-labelledby="common-questions-heading">
		<h2 id="common-questions-heading">{m.help_common_questions()}</h2>
		<ul>
			{#each entries as entry (entry.slug)}
				<li><a href={resolveHelpEntryPath(entry)}>{entry.title}</a></li>
			{/each}
		</ul>
	</nav>
{/if}

<style>
	.common-questions {
		display: grid;
		justify-items: center;
		gap: var(--space-2);
	}

	h2 {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
		font-weight: var(--font-weight-regular);
	}

	ul {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: var(--space-2);
		padding: 0;
		list-style: none;
	}

	a {
		display: inline-flex;
		align-items: center;
		min-block-size: var(--size-control-sm);
		padding-inline: var(--space-3);
		border: var(--border-width-thin) solid var(--color-border);
		border-radius: var(--radius-full);
		background: var(--color-surface);
		color: var(--color-text);
		font-size: var(--font-size-sm);
		text-decoration: none;
		overflow-wrap: anywhere;
		transition:
			border-color var(--duration-fast) var(--easing-standard),
			color var(--duration-fast) var(--easing-standard);
	}

	a:hover {
		border-color: var(--color-accent);
		color: var(--color-accent);
	}

	@container help-page (width < 40rem) {
		.common-questions {
			justify-items: start;
		}

		ul {
			justify-content: flex-start;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		a {
			transition: none;
		}
	}
</style>
