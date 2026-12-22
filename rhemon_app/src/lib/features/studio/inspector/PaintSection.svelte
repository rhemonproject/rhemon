<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts" generics="Key">
	import { m } from '#lib/paraglide/messages.js';
	import { toInlineLabel } from '../inline-label.ts';
	import Minus from '@lucide/svelte/icons/minus';
	import Plus from '@lucide/svelte/icons/plus';
	import type { Snippet } from 'svelte';
	import IconButton from '../ui/IconButton.svelte';
	import PanelSection from '../ui/PanelSection.svelte';
	import PaintFields from './PaintFields.svelte';

	interface Props {
		title: string;
		paints: ReadonlyMap<Key, string | undefined>;
		removable?: boolean;
		initial?: string;
		disabled?: boolean;
		reason?: string;
		children?: Snippet;
		variant?: 'panel' | 'toolbar';
		onpreview: (paints: Map<Key, string>) => void;
		oncancel: () => void;
		oncommit: (paints: Map<Key, string | undefined>) => void;
	}

	let {
		title,
		paints,
		removable = false,
		initial = '#000000',
		disabled = false,
		reason,
		children,
		variant = 'panel',
		onpreview,
		oncancel,
		oncommit
	}: Props = $props();

	const empty = $derived(removable && [...paints.values()].every((paint) => paint === undefined));

	function setAll(paint: string | undefined) {
		oncommit(new Map([...paints.keys()].map((key) => [key, paint])));
	}
</script>

{#snippet toggle()}
	<IconButton
		icon={empty ? Plus : Minus}
		label={empty
			? m.studio_paint_add({ title: toInlineLabel(title) })
			: m.studio_paint_remove({ title: toInlineLabel(title) })}
		size="sm"
		{disabled}
		{reason}
		onclick={() => setAll(empty ? initial : undefined)}
	/>
{/snippet}

{#snippet fields()}
	<PaintFields
		label={title}
		{paints}
		{initial}
		{disabled}
		{reason}
		{onpreview}
		{oncancel}
		{oncommit}
	/>
{/snippet}

{#if variant === 'toolbar'}
	<div class="toolbar-group" role="group" aria-label={title}>
		<span class="toolbar-label" aria-hidden="true">{title}</span>
		{#if empty}
			{@render toggle()}
		{:else}
			<div class="toolbar-paint">{@render fields()}</div>
		{/if}
	</div>
{:else}
	<PanelSection {title} actions={removable ? toggle : undefined}>
		{#if !empty}
			{@render fields()}
			{@render children?.()}
		{/if}
	</PanelSection>
{/if}
