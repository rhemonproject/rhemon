<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import { m } from '#lib/paraglide/messages.js';
	import Plus from '@lucide/svelte/icons/plus';
	import type { NodeId } from '#lib/features/documents/types.ts';
	import { getStudioSession } from '../../session/studio-session.svelte.ts';
	import { showNode } from '../../shell/show-node.ts';
	import { listSourceOverviews } from '../../sources/source-usage.ts';
	import { canAddSource, describeSourceLimit } from '../../sources/studio-sources.svelte.ts';
	import IconButton from '../../ui/IconButton.svelte';
	import PanelSection from '../../ui/PanelSection.svelte';
	import SourceRow from '../assets/SourceRow.svelte';

	const session = getStudioSession();
	const { editor } = session;

	const sources = $derived(listSourceOverviews(editor.document, editor.tree));
	const addable = $derived(canAddSource(editor.document));
</script>

<div class="sources-panel">
	<PanelSection title={m.studio_field_sources()}>
		{#snippet actions()}
			<span class="count">{sources.length}</span>
			<IconButton
				icon={Plus}
				label={m.studio_assets_add_source()}
				size="sm"
				disabled={!addable}
				reason={describeSourceLimit()}
				onclick={() => session.sources.openSource()}
			/>
		{/snippet}
		{#if sources.length === 0}
			<p class="empty">{m.studio_assets_no_sources()}</p>
		{:else}
			<ul class="list">
				{#each sources as source (source.id)}
					<SourceRow
						{source}
						onedit={() => session.sources.openSource(source.id)}
						onremove={() => session.sources.openRemoval(source.id)}
						onshow={(id: NodeId) => void showNode(session, id)}
					/>
				{/each}
			</ul>
		{/if}
	</PanelSection>
</div>

<style>
	.sources-panel {
		block-size: 100%;
		min-block-size: 0;
		overflow-y: auto;
		scrollbar-width: thin;
	}

	.count {
		align-self: center;
		min-inline-size: var(--studio-icon-size-sm);
		color: var(--studio-text-subtle);
		font-size: var(--studio-font-size-sm);
		font-variant-numeric: tabular-nums;
		text-align: end;
	}

	.list {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		margin: 0 calc(var(--studio-gap-2) - var(--studio-gap-5));
		padding: 0;
		list-style: none;
	}

	.empty {
		padding-inline: var(--studio-gap-4);
		color: var(--studio-text-subtle);
		font-size: var(--studio-font-size-sm);
	}
</style>
