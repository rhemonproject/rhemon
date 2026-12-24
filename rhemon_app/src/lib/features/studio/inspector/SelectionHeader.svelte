<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import { m } from '#lib/paraglide/messages.js';
	import Boxes from '@lucide/svelte/icons/boxes';
	import Lock from '@lucide/svelte/icons/lock';
	import { MAX_NODE_NAME_LENGTH } from '#lib/features/documents/limits.ts';
	import { carriesLayerFields } from '../canvas/locks.ts';
	import { resolveElement } from '../elements/registry.ts';
	import { commitLayerName, describeLayer } from '../panels/entries.ts';
	import { getStudioSession } from '../session/studio-session.svelte.ts';
	import CommandButton from '../shell/CommandButton.svelte';
	import { tooltip } from '../ui/tooltip.ts';

	const session = getStudioSession();
	const { editor } = session;

	let draft = $state<string | undefined>();

	const ids = $derived(editor.selectedIds);
	const subject = $derived(
		ids.length === 1 ? ids[0] : ids.length === 0 ? editor.tree.root : undefined
	);
	const layer = $derived(
		subject === undefined ? undefined : describeLayer(editor.document, editor.tree, subject)
	);
	const renamable = $derived(
		ids.length === 1 && !editor.readerPreview && carriesLayerFields(editor.document.nodes[ids[0]])
	);
	const definitions = $derived(ids.map((id) => resolveElement(editor.document.nodes[id])));
	const sharedType = $derived(
		definitions.every((definition) => definition === definitions[0])
			? definitions[0]?.label
			: m.studio_selection_mixed_types()
	);
	const Icon = $derived(layer?.icon ?? Boxes);
	const name = $derived(layer?.label ?? m.studio_selection_elements({ count: ids.length }));
	const type = $derived(layer?.typeLabel ?? sharedType);

	function commit() {
		const id = ids[0];
		if (draft === undefined || !renamable || id === undefined) return;
		commitLayerName(editor, id, draft);
		draft = undefined;
	}

	function handleKeydown(event: KeyboardEvent & { currentTarget: HTMLInputElement }) {
		if (event.key === 'Enter') {
			event.preventDefault();
			event.currentTarget.blur();
		} else if (event.key === 'Escape') {
			event.preventDefault();
			draft = undefined;
			event.currentTarget.blur();
		}
	}
</script>

<header class="inspector-header">
	<span class="icon"><Icon class="studio-icon" aria-hidden="true" /></span>
	<div class="text">
		{#if renamable}
			<input
				class="name"
				type="text"
				value={draft ?? name}
				maxlength={MAX_NODE_NAME_LENGTH}
				spellcheck="false"
				aria-label={m.studio_layers_rename_label()}
				{@attach tooltip({
					label: m.studio_layers_rename_label(),
					detail: m.studio_layers_rename_hint()
				})}
				oninput={(event) => (draft = event.currentTarget.value)}
				onblur={commit}
				onkeydown={handleKeydown}
			/>
		{:else}
			<h2 class="name static">{name}</h2>
		{/if}
		{#if type !== name}
			<p class="type">{type}</p>
		{/if}
	</div>
	{#if ids.length > 0}
		<CommandButton id="toggle-lock" icon={Lock} toggle size="sm" placement="left" />
	{/if}
</header>

<style>
	.inspector-header {
		display: flex;
		align-items: center;
		gap: var(--studio-gap-4);
		padding-block: var(--studio-gap-4);
		padding-inline: var(--studio-section-padding) var(--studio-gap-4);
		border-block-end: 1px solid var(--studio-border);
	}

	.icon {
		display: grid;
		flex: none;
		place-items: center;
		inline-size: var(--studio-control-height);
		block-size: var(--studio-control-height);
		border-radius: var(--studio-radius);
		background-color: var(--studio-raised);
		color: var(--studio-text-muted);
	}

	.icon :global(.studio-icon) {
		inline-size: var(--studio-icon-size-sm);
		block-size: var(--studio-icon-size-sm);
	}

	.text {
		display: grid;
		flex: 1;
		min-inline-size: 0;
	}

	.name {
		min-inline-size: 0;
		margin-inline-start: calc(-1 * var(--studio-gap-2));
		padding-inline: var(--studio-gap-2);
		border: 1px solid transparent;
		border-radius: var(--studio-radius);
		background: none;
		font-size: var(--studio-font-size);
		font-weight: var(--font-weight-semibold);
		line-height: var(--studio-line-height);
		text-overflow: ellipsis;
		white-space: nowrap;
		overflow: hidden;
		outline: none;
		transition:
			background-color var(--studio-duration) var(--studio-easing),
			border-color var(--studio-duration) var(--studio-easing);
	}

	input.name:hover {
		background-color: var(--studio-hover);
	}

	input.name:focus {
		border-color: var(--studio-interaction);
		background-color: var(--studio-field);
	}

	.type {
		overflow: hidden;
		color: var(--studio-text-subtle);
		font-size: var(--studio-font-size-sm);
		text-overflow: ellipsis;
		white-space: nowrap;
	}
</style>
