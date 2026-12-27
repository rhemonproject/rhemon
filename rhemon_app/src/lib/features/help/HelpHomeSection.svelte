<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import type { Snippet } from 'svelte';

	interface Props {
		id: string;
		title: string;
		lead?: string;
		children: Snippet;
	}

	let { id, title, lead, children }: Props = $props();
</script>

<section class="help-home-section" aria-labelledby="{id}-heading">
	<div class="heading">
		<h2 id="{id}-heading">{title}</h2>
		{#if lead}<p>{lead}</p>{/if}
	</div>
	{@render children()}
</section>

<style>
	.help-home-section {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-4);
	}

	.heading {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: var(--space-1) var(--space-3);
		padding-block-start: var(--space-3);
		border-block-start: var(--border-width-thin) solid var(--color-rule);
	}

	h2 {
		font-size: var(--font-size-section);
		line-height: var(--line-height-snug);
	}

	p {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
	}
</style>
