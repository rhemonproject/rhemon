<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import { resolveHelpEntryPath } from './links.ts';

	import type { HelpEntry } from './types.ts';

	interface Props {
		entries: HelpEntry[];
	}

	let { entries }: Props = $props();
</script>

<ol class="first-steps">
	{#each entries as entry (entry.slug)}
		<li>
			<a href={resolveHelpEntryPath(entry)}>
				<span class="title">{entry.title}</span>
				<span class="summary">{entry.summary}</span>
			</a>
		</li>
	{/each}
</ol>

<style>
	.first-steps {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr));
		gap: var(--space-3);
		padding: 0;
		list-style: none;
		counter-reset: step;
	}

	li {
		counter-increment: step;
	}

	a {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr);
		align-content: start;
		gap: var(--space-1) var(--space-3);
		block-size: 100%;
		padding: var(--space-4);
		border: var(--border-width-thin) solid var(--color-border);
		border-radius: var(--radius-lg);
		background: var(--color-surface);
		color: var(--color-text);
		text-decoration: none;
		overflow-wrap: anywhere;
		transition:
			border-color var(--duration-fast) var(--easing-standard),
			background-color var(--duration-fast) var(--easing-standard);
	}

	a::before {
		content: counter(step);
		display: grid;
		grid-row: span 2;
		place-items: center;
		inline-size: var(--size-control-sm);
		block-size: var(--size-control-sm);
		border-radius: var(--radius-full);
		background: color-mix(in srgb, var(--color-place) 14%, transparent);
		color: var(--color-brand-text);
		font-size: var(--font-size-sm);
		font-weight: var(--font-weight-semibold);
	}

	a:hover {
		border-color: var(--color-control-border);
		background: var(--color-surface-muted);
	}

	a:hover .title {
		color: var(--color-accent);
		text-decoration: underline;
	}

	.title {
		font-weight: var(--font-weight-semibold);
		line-height: var(--line-height-snug);
	}

	.summary {
		display: -webkit-box;
		overflow: hidden;
		-webkit-box-orient: vertical;
		-webkit-line-clamp: 3;
		line-clamp: 3;
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
		line-height: var(--line-height-snug);
	}

	@media (prefers-reduced-motion: reduce) {
		a {
			transition: none;
		}
	}

	@media (forced-colors: active) {
		a::before {
			border: var(--border-width-thin) solid CanvasText;
		}
	}
</style>
