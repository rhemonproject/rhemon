<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import { m } from '#lib/paraglide/messages.js';
	import FilePlus from '@lucide/svelte/icons/file-plus';
	import FolderOpen from '@lucide/svelte/icons/folder-open';
	import Languages from '@lucide/svelte/icons/languages';
	import UserRound from '@lucide/svelte/icons/user-round';
	import { resolve } from '$app/paths';
	import type { StudioIcon } from '../ui/icon.ts';

	interface Props {
		onopenarticle: () => void;
		ontranslate: () => void;
	}

	let { onopenarticle, ontranslate }: Props = $props();

	interface Card {
		id: string;
		label: string;
		detail: string;
		icon: StudioIcon;
		href?: string;
		onclick?: () => void;
	}

	const CARDS: readonly Card[] = [
		{
			id: 'blank',
			label: m.studio_start_blank(),
			detail: m.studio_start_blank_detail(),
			icon: FilePlus,
			href: resolve('/studio/drafts/new')
		},
		{
			id: 'profile',
			label: m.studio_document_kind_profile(),
			detail: m.studio_start_profile_detail(),
			icon: UserRound,
			href: resolve('/studio/drafts/profile')
		},
		{
			id: 'open',
			label: m.studio_command_open_article(),
			detail: m.studio_start_open_detail(),
			icon: FolderOpen,
			onclick: () => onopenarticle()
		},
		{
			id: 'translate',
			label: m.studio_start_translate(),
			detail: m.studio_start_translate_detail(),
			icon: Languages,
			onclick: () => ontranslate()
		}
	];
</script>

<ul class="cards">
	{#each CARDS as card (card.id)}
		<li>
			{#if card.href}
				<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
				<a class="card" href={card.href}>{@render content(card)}</a>
			{:else}
				<button type="button" class="card" aria-haspopup="dialog" onclick={card.onclick}>
					{@render content(card)}
				</button>
			{/if}
		</li>
	{/each}
</ul>

{#snippet content(card: Card)}
	<span class={['preview', card.id]} aria-hidden="true">
		<card.icon class="studio-icon" />
	</span>
	<span class="label">{card.label}</span>
	<span class="detail">{card.detail}</span>
{/snippet}

<style>
	.cards {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(var(--studio-start-card-width), 1fr));
		gap: var(--studio-gap-5);
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.card {
		display: flex;
		flex-direction: column;
		gap: var(--studio-gap-2);
		inline-size: 100%;
		block-size: 100%;
		padding: var(--studio-gap-3) var(--studio-gap-3) var(--studio-gap-5);
		border-radius: var(--studio-radius-lg);
		color: var(--studio-text);
		text-align: start;
		text-decoration: none;
		transition: background-color var(--studio-duration) var(--studio-easing);
	}

	.card:hover {
		background-color: var(--studio-hover);
	}

	.preview {
		display: grid;
		place-items: center;
		aspect-ratio: 4 / 3;
		margin-block-end: var(--studio-gap-3);
		border: 1px solid var(--studio-border);
		border-radius: var(--studio-radius);
		background-color: var(--studio-workspace);
		color: var(--studio-text-subtle);
	}

	.preview.blank {
		background-color: var(--studio-raised);
	}

	.preview :global(.studio-icon) {
		inline-size: var(--studio-start-card-icon-size);
		block-size: var(--studio-start-card-icon-size);
		stroke-width: var(--studio-icon-stroke);
	}

	.card:hover .preview {
		border-color: var(--studio-border-strong);
		color: var(--studio-text-muted);
	}

	.label {
		font-weight: var(--font-weight-semibold);
	}

	.detail {
		color: var(--studio-text-muted);
		font-size: var(--studio-font-size-sm);
		line-height: var(--line-height-snug);
	}
</style>
